//! Reproducción de animaciones del juego en PSP, con el formato y el algoritmo originales
//! (include/battle/bobj_a.h, src/battle/bobj_a.c, src/sys/math3d.c, src/sys/bpe.c):
//!  - archivo `assets/c<pers>_anim.bin` = archivo 0x590 + pers*10 + 8 tal cual: contenedor, miembro i = movimiento i,
//!    comprimido BPE;
//!  - movimiento: u8, u8 eventos, u16 longitud, u16, u16 pista[71] (offset / 4); pista: u16 flags (bit 0 = solo
//!    rotación), u16 n, claves (cuaternión empaquetado de 64 bits; completa: x, y, z, u32 fotograma, cuaternión);
//!  - pose (BtlObjAnim_SamplePose): pista completa -> traslación y rotación; solo rotación o sin pista -> reposo;
//!  - mundo = local * mundo(padre) con vectores fila (Quat_ToMtx).
//! Entre claves, como el juego: posición lineal y slerp con t lineal (no hay curvas de easing en el código; la
//! aceleración de cada movimiento está en el espaciado de sus claves). Diferencia aceptada: la raíz (nodo 0) no se desplaza en x / z para que el personaje se quede en su sitio
//! (lo mismo que hace BtlObjAnim_ZeroRootAxes en muchas acciones).

use core::ffi::c_void;
use crate::pista::{Tramo, muestrear, quat, traslacion};
use crate::reparto::{self, Reparto};
use psp::Align16;
use psp::sys::{self, IoOpenFlags, ScePspFMatrix4, ScePspFVector4};

pub const ANIM_MAX: usize = 0x19E;
const NODOS_ANIM: usize = 71;
pub const ARENA_ANIM: usize = 1200 * 1024;
/// Lo que puede pasar de la arena un archivo: va a bloques aparte (`COLA`). Solo cinco personajes lo necesitan (c69, c70, c139, c154 y
/// c158, 208 KB el mayor): con la arena de su tamaño perderían 424 KB todos los combates, y en el World Tournament Stage no cabría
/// el banco de sonidos.
#[allow(dead_code)] // la mira el exportador (limites_psp.py)
pub const COLA_ANIM: usize = 212 * 1024;
/// Archivos de animaciones: 0 el del jugador, 1 el del rival (combate espejo: el rival sigue con el de su forma
/// cuando el jugador se transforma).
/// Cada uno, en un bloque de su tamaño (datos/a_medida.rs), con sitio para uno solo de los grupos que se leen al usarlos (reparto.rs).
static mut ARCHIVO: [crate::a_medida::Bloque; 2] = [const { crate::a_medida::Bloque::VACIO }; 2];
/// Lo que se aparta como poco para cada lado: la mayor de las formas que puede tomar, para no pedir otro bloque al transformarse.
static mut PREVISTO: [usize; 2] = [0; 2];
static mut REPARTO: [Reparto; 2] = [Reparto::NO; 2];
/// El personaje de cada archivo, y el grupo encargado al hilo (datos/especial.rs).
static mut DE_QUIEN: [u32; 2] = [0; 2];
static mut ENCARGADO: [usize; 2] = [usize::MAX; 2];
/// Lo que mide como poco el hueco libre que se deja al no caber uno entero.
const MARGEN: usize = 256 * 1024;

pub fn prever(arch: usize, bytes: usize) {
    unsafe { PREVISTO[arch & 1] = bytes }
}

/// Bytes reservados para los archivos.
pub fn reservado() -> usize {
    unsafe { (*(&raw const ARCHIVO)).iter().map(|b| b.tam()).sum() }
}
/// Un trozo del final del archivo que no cabe en la arena: bloque, dirección y los puntos del archivo entre los que está (empieza y acaba
/// en un movimiento).
#[derive(Clone, Copy)]
struct Pieza {
    uid: i32,
    base: usize,
    de: usize,
    a: usize,
}
const SIN_PIEZA: Pieza = Pieza { uid: -1, base: 0, de: 0, a: 0 };
/// En trozos pequeños y no en uno: así llenan los huecos sueltos de la memoria y queda entero el sitio del banco de sonidos (528 KB).
const PIEZA: usize = 32 * 1024;
static mut COLA: [[Pieza; 40]; 2] = [[SIN_PIEZA; 40]; 2];
/// Búferes de los movimientos descomprimidos: capa 0 y capa 1 (0xC000 cada uno, como el juego).
/// Búferes de reproducción: 0 movimiento principal del jugador, 1 su capa lateral, 2 el rival.
static mut MOV: Align16<[[u8; 0xC000]; 3]> = Align16([[0; 0xC000]; 3]);

/// Caché de movimientos ya descomprimidos (solo del port: el juego descomprime en cada BtlAnim_Play, pero en la PSP
/// el BPE byte a byte de un movimiento cuesta varios milisegundos, y en la secuencia de un rush cambian el atacante y
/// la víctima en el mismo cuadro). Páginas de 1 KB (542 KB, cache_anim.rs), se reemplaza el usado hace más tiempo; se
/// vacía al cargar otro archivo de animaciones. Abrir un movimiento de la caché solo copia sus bytes al búfer de
/// reproducción.
const CACHE_BYTES: usize = crate::cache_anim::PAGINAS * crate::cache_anim::PAGINA;
/// Bytes reservados por los búferes de reproducción (3) y la caché, para la línea de memoria del HUD.
pub const BUFERES_BYTES: usize = 0xC000 * 3 + CACHE_BYTES;
static mut CACHE: Align16<[u8; CACHE_BYTES]> = Align16([0; CACHE_BYTES]);
static mut CACHE_TABLA: crate::cache_anim::Cache = crate::cache_anim::Cache::nueva();
/// Microsegundos abriendo movimientos (descomprimir o copiar de la caché) desde la última llamada a `tomar_desc`.
static mut DESC_US: u32 = 0;

/// Tiempo de apertura de movimientos acumulado (para el HUD de rendimiento) y lo pone a 0.
pub fn tomar_desc() -> u32 {
    unsafe { core::mem::take(&mut *(&raw mut DESC_US)) }
}
pub static mut ANIM_USADA: usize = 0;
/// Bytes leídos del archivo del rival.
pub static mut ANIM_USADA_RIVAL: usize = 0;

fn u16le(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn u32le(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
fn f32le(b: &[u8], o: usize) -> f32 {
    f32::from_bits(u32le(b, o))
}

/// Byte-pair decoding (Bpe_Decode): cabecera {tamaño, empaquetado}, bloques con tabla de pares.
fn bpe(src: &[u8], dst: &mut [u8]) -> Option<usize> {
    let size = u32le(src, 0) as usize;
    let end = 8 + u32le(src, 4) as usize;
    if size > dst.len() || end > src.len() {
        return None;
    }
    let mut p = 8;
    let mut o = 0;
    let mut left = [0u8; 256];
    let mut right = [0u8; 256];
    let mut pila = [0u8; 512];
    while p < end {
        for i in 0..256 {
            left[i] = i as u8;
            right[i] = 0;
        }
        let mut ch: usize = 0;
        while ch < 256 {
            let mut count = src[p] as usize;
            p += 1;
            if count > 127 {
                ch += count - 127;
                count = 0;
            }
            if ch >= 256 {
                break;
            }
            for _ in 0..=count {
                if ch >= 256 {
                    break;
                }
                left[ch] = src[p];
                p += 1;
                if ch != left[ch] as usize {
                    right[ch] = src[p];
                    p += 1;
                }
                ch += 1;
            }
        }
        let block = (src[p] as usize) << 8 | src[p + 1] as usize;
        p += 2;
        for k in 0..block {
            let mut n = 1;
            pila[0] = src[p + k];
            while n > 0 {
                n -= 1;
                let v = pila[n];
                if left[v as usize] == v {
                    if o >= dst.len() {
                        return None;
                    }
                    dst[o] = v;
                    o += 1;
                } else {
                    if n + 2 > pila.len() {
                        return None;
                    }
                    pila[n] = right[v as usize];
                    pila[n + 1] = left[v as usize];
                    n += 2;
                }
            }
        }
        p += block;
    }
    if o == size { Some(o) } else { None }
}

fn nlerp(a: [f32; 4], mut b: [f32; 4], t: f32) -> [f32; 4] {
    let d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    if d < 0.0 {
        for c in b.iter_mut() {
            *c = -*c;
        }
    }
    let mut r = [0f32; 4];
    let mut n = 0.0;
    for i in 0..4 {
        r[i] = a[i] + (b[i] - a[i]) * t;
        n += r[i] * r[i];
    }
    let l = crate::sqrt(n);
    for c in r.iter_mut() {
        *c /= l;
    }
    r
}

pub type M4 = [[f32; 4]; 4];

fn mul(a: &M4, b: &M4) -> M4 {
    let mut r = [[0f32; 4]; 4];
    for i in 0..4 {
        for j in 0..3 {
            r[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j] + a[i][3] * b[3][j];
        }
    }
    // las dos acaban en la columna (0, 0, 0, 1), y el producto también
    r[3][3] = 1.0;
    r
}

/// Quat_ToMtx (filas) con la traslación en la fila 3.
fn local(q: [f32; 4], t: [f32; 3]) -> M4 {
    let [x, y, z, w] = q;
    [
        [1.0 - 2.0 * y * y - 2.0 * z * z, 2.0 * x * y + 2.0 * w * z, 2.0 * x * z - 2.0 * w * y, 0.0],
        [2.0 * x * y - 2.0 * w * z, 1.0 - 2.0 * x * x - 2.0 * z * z, 2.0 * y * z + 2.0 * w * x, 0.0],
        [2.0 * x * z + 2.0 * w * y, 2.0 * y * z - 2.0 * w * x, 1.0 - 2.0 * x * x - 2.0 * y * y, 0.0],
        [t[0], t[1], t[2], 1.0],
    ]
}

pub struct Animaciones {
    /// archivo: 0 jugador, 1 rival
    arch: usize,
    n: usize,
    pub presentes: [bool; ANIM_MAX],
}

/// Lee el archivo de animaciones de un personaje a la arena del jugador.
pub unsafe fn cargar(chara: u32) -> Option<Animaciones> {
    unsafe {
        let a = cargar_en(0, chara);
        (*(&raw mut CACHE_TABLA)).vaciar(0);
        a
    }
}

/// Lee el archivo de animaciones de un personaje a la arena del rival.
pub unsafe fn cargar_rival(chara: u32) -> Option<Animaciones> {
    unsafe {
        let a = cargar_en(1, chara);
        (*(&raw mut CACHE_TABLA)).vaciar(1);
        a
    }
}

/// Ruta "assets/c<chara>_anim.bin" terminada en 0.
pub fn ruta_anim(chara: u32) -> [u8; 32] {
    let mut ruta = [0u8; 32];
    crate::modelo::ruta_txt(&mut ruta, chara, b"_anim.bin");
    ruta
}

unsafe fn soltar_cola(arch: usize) {
    for q in unsafe { (*(&raw mut COLA))[arch].iter_mut() } {
        if q.uid >= 0 {
            unsafe { sys::sceKernelFreePartitionMemory(sys::SceUid(q.uid)) };
        }
        *q = SIN_PIEZA;
    }
}

/// Lee a bloques aparte los movimientos que no caben enteros en la arena `a`, ya llena. Devuelve hasta qué punto del archivo hay
/// datos: si falta memoria, los movimientos de más allá no están.
unsafe fn leer_cola(fd: sys::SceUid, arch: usize, a: &[u8]) -> usize {
    unsafe {
        let cnt = (u32le(a, 0) as usize).min(ANIM_MAX);
        let puntos = || (0..cnt).map(|i| u32le(a, 4 + i * 4) as usize);
        let ultimo = puntos().max().unwrap_or(0);
        // el último acaba donde dice su cabecera
        let mut c = [0u8; 8];
        crate::lector::mover(fd, ultimo as i32, sys::IoWhence::Set);
        if crate::lector::leer(fd, c.as_mut_ptr() as *mut c_void, 8) != 8 {
            return puntos().filter(|&o| o <= a.len()).max().unwrap_or(0);
        }
        let fin = ultimo + 8 + u32le(&c, 4) as usize;
        if fin <= a.len() {
            return a.len();
        }
        // el último punto en el que se puede cortar sin pasar de `tope`
        let corte = |tope: usize| if fin <= tope { fin } else { puntos().filter(|&o| o <= tope).max().unwrap_or(0) };
        let desde = corte(a.len());
        let mut de = desde;
        crate::lector::mover(fd, de as i32, sys::IoWhence::Set);
        for q in (*(&raw mut COLA))[arch].iter_mut() {
            let mut hasta = corte(de + PIEZA);
            if hasta <= de {
                hasta = puntos().filter(|&o| o > de).min().unwrap_or(fin); // un movimiento más grande que un trozo
            }
            let uid = sys::sceKernelAllocPartitionMemory(sys::SceSysMemPartitionId::SceKernelPrimaryUserPartition, b"animaciones\0".as_ptr(),
                sys::SceSysMemBlockTypes::High, (hasta - de) as u32, core::ptr::null_mut());
            if uid.0 < 0 {
                break;
            }
            let base = sys::sceKernelGetBlockHeadAddr(uid) as usize;
            *q = Pieza { uid: uid.0, base, de, a: de };
            if crate::lector::leer(fd, base as *mut c_void, (hasta - de) as u32) != (hasta - de) as i32 {
                break;
            }
            q.a = hasta;
            de = hasta;
            if de >= fin {
                break;
            }
        }
        let (mut t, si) = ([0u8; 24], de >= fin);
        crate::registro::linea(&[b"animaciones: aparte ", crate::registro::num((de - desde) as i64, &mut t), if si { b" bytes" } else { b" bytes, faltan" }]);
        de
    }
}

/// El archivo del lado `arch` desde el punto `o`: en la arena `a` o en su bloque aparte.
unsafe fn trozo(arch: usize, a: &'static [u8], o: usize) -> Option<&'static [u8]> {
    match unsafe { (*(&raw const COLA))[arch].iter().find(|q| (q.de..q.a).contains(&o)) } {
        Some(q) => Some(unsafe { core::slice::from_raw_parts((q.base + o - q.de) as *const u8, q.a - o) }),
        None => {
            let (p, n) = unsafe { (*(&raw const REPARTO))[arch].sitio(o)? };
            a.get(p..p.saturating_add(n).min(a.len()))
        }
    }
}

/// Trae al hueco de `arch` el grupo `k`, que hace falta ya: espera al hilo si lo está leyendo y, si no, lo lee aquí.
unsafe fn traer(arch: usize, k: usize) -> bool {
    unsafe {
        recoger(arch);
        let r = &mut (*(&raw mut REPARTO))[arch];
        if r.cual == k {
            return true;
        }
        let suyo = core::mem::replace(&mut ENCARGADO[arch], usize::MAX) == k;
        r.cual = usize::MAX;
        if crate::especial::esperar(arch) == Some(true) && suyo {
            r.cual = k;
            return true;
        }
        let t0 = sys::sceKernelGetSystemTimeLow();
        let fd = crate::lector::abrir(ruta_anim(DE_QUIEN[arch]).as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return false;
        }
        let bien = leer_grupo(fd, arch, r, k);
        crate::lector::cerrar(fd);
        crate::especial::apuntar_espera(t0);
        if bien {
            r.cual = k;
        }
        bien
    }
}

unsafe fn leer_grupo(fd: sys::SceUid, arch: usize, r: &Reparto, k: usize) -> bool {
    unsafe {
        let (de, n) = (r.g[k].0, r.g[k].1 - r.g[k].0);
        let b = (*(&raw const ARCHIVO))[arch].ver();
        crate::lector::mover(fd, de as i32, sys::IoWhence::Set);
        b.len() >= r.hueco + n && crate::lector::leer(fd, b.as_mut_ptr().add(r.hueco) as *mut c_void, n as u32) == n as i32
    }
}

/// Lo que haya acabado de leer el hilo.
unsafe fn recoger(arch: usize) {
    unsafe {
        if ENCARGADO[arch] != usize::MAX {
            if let Some(bien) = crate::especial::tomar(arch) {
                (*(&raw mut REPARTO))[arch].cual = if bien { ENCARGADO[arch] } else { usize::MAX };
                ENCARGADO[arch] = usize::MAX;
            }
        }
    }
}

/// El lado hace el especial de la ranura 2 + `k`: encarga el resto de sus movimientos, si no están. En cada paso mientras dure.
pub unsafe fn encargar(arch: usize, k: usize) {
    unsafe {
        recoger(arch);
        let r = &mut (*(&raw mut REPARTO))[arch];
        if k > 2 || r.entero() || r.cual == k || ENCARGADO[arch] != usize::MAX || r.g[k].0 == r.g[k].1 {
            return;
        }
        let b = (*(&raw const ARCHIVO))[arch].ver();
        let (de, n) = (r.g[k].0, r.g[k].1 - r.g[k].0);
        if b.len() >= r.hueco + n && crate::especial::pedir(arch, &ruta_anim(DE_QUIEN[arch]), de, n, b.as_mut_ptr().add(r.hueco)) {
            (r.cual, ENCARGADO[arch]) = (usize::MAX, k);
        }
    }
}

/// Lee el archivo repartido: lo que está siempre y, de paso, cada grupo por el hueco, para saber qué movimientos tiene. Se queda el de las
/// entradas, que es lo primero que se ve. None si no se puede (queda como si no se hubiera leído nada).
unsafe fn cargar_repartido(fd: sys::SceUid, arch: usize, mide: usize) -> Option<(usize, [bool; ANIM_MAX])> {
    unsafe {
        let mut t = [0u8; 4 + reparto::TABLA * 4];
        if crate::lector::leer(fd, t.as_mut_ptr() as *mut c_void, t.len() as u32) != t.len() as i32 {
            return None;
        }
        let r = Reparto::de(&t, mide)?;
        let b = &mut (*(&raw mut ARCHIVO))[arch];
        if !b.asegurar(r.bytes().max((*(&raw const PREVISTO))[arch]), MARGEN) && !b.asegurar(r.bytes(), MARGEN) {
            return None;
        }
        let a = b.ver();
        for (de, d, n) in r.fijos(mide) {
            crate::lector::mover(fd, de as i32, sys::IoWhence::Set);
            if crate::lector::leer(fd, a.as_mut_ptr().add(d) as *mut c_void, n as u32) != n as i32 {
                return None;
            }
        }
        let cnt = (u32le(&t, 0) as usize).min(ANIM_MAX);
        let mut presentes = [false; ANIM_MAX];
        let mira = |i: usize| {
            let o = u32le(&t, 4 + i * 4) as usize;
            o != 0 && trozo(arch, (*(&raw const ARCHIVO))[arch].ver(), o).is_some_and(|m| m.len() >= 8 && u32le(m, 0) != 0)
        };
        (*(&raw mut REPARTO))[arch] = r;
        for (i, p) in presentes.iter_mut().enumerate().take(cnt) {
            *p = mira(i); // los de los grupos, luego
        }
        for (k, g) in reparto::GRUPOS.into_iter().enumerate() {
            if !leer_grupo(fd, arch, &r, k) {
                (*(&raw mut REPARTO))[arch] = Reparto::NO;
                return None;
            }
            (*(&raw mut REPARTO))[arch].cual = k;
            for i in g.0..g.1.min(cnt) {
                presentes[i] = mira(i);
            }
        }
        Some((cnt, presentes))
    }
}

unsafe fn cargar_en(arch: usize, chara: u32) -> Option<Animaciones> {
    unsafe {
        let usada = if arch == 1 {
            &raw mut ANIM_USADA_RIVAL
        } else {
            &raw mut ANIM_USADA
        };
        let ruta = ruta_anim(chara);
        let fd = crate::lector::abrir(ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            *usada = 0;
            return None;
        }
        soltar_cola(arch);
        crate::especial::anular(arch);
        ENCARGADO[arch] = usize::MAX;
        (*(&raw mut REPARTO))[arch] = Reparto::NO;
        DE_QUIEN[arch] = chara;
        let mide = crate::lector::tamano(fd);
        if let Some((n, presentes)) = cargar_repartido(fd, arch, mide) {
            crate::lector::cerrar(fd);
            *usada = (*(&raw const REPARTO))[arch].bytes();
            return Some(Animaciones { arch, n, presentes });
        }
        crate::registro::linea(&[b"animaciones: enteras"]);
        crate::lector::mover(fd, 0, sys::IoWhence::Set);
        let b = &mut (*(&raw mut ARCHIVO))[arch];
        // sin un hueco para el archivo entero, lo que quepa: el resto, en trozos (`leer_cola`)
        b.asegurar(mide, MARGEN);
        let a = b.ver();
        let n = crate::lector::leer(fd, a.as_mut_ptr() as *mut c_void, a.len() as u32);
        // hasta dónde vale lo leído
        let mut hasta = n.max(0) as usize;
        if hasta == a.len() && hasta < mide {
            hasta = leer_cola(fd, arch, a);
        }
        crate::lector::cerrar(fd);
        if n < 8 {
            return None;
        }
        *usada = hasta;
        // los movimientos de la caché de esta ranura eran del archivo anterior (los de la otra siguen): los vacía quien
        // llama (`cargar`, `cargar_rival`)
        let cnt = (u32le(a, 0) as usize).min(ANIM_MAX);
        let mut presentes = [false; ANIM_MAX];
        for (i, p) in presentes.iter_mut().enumerate().take(cnt) {
            let o = u32le(a, 4 + i * 4) as usize;
            *p = o != 0 && o + 8 <= hasta && trozo(arch, a, o).is_some_and(|b| u32le(b, 0) != 0);
        }
        Some(Animaciones { arch, n: cnt, presentes })
    }
}

/// Primera animación de modelo (BtlAnim_Play: de 0x19E a 0x1A5 salen de mdl->modelAnims, las del archivo del modelo).
pub const DE_MODELO: usize = 0x19E;
/// Personaje y archivo de modelo de cada lado, para las suyas (`c<pers>_n<archivo>_pmov.bin`, export_psp_partner.py).
static mut MODELO: [(u32, u32); 2] = [(u32::MAX, 0); 2];

pub fn poner_de_modelo(lado: usize, chara: u32, n: u32) {
    unsafe { MODELO[lado & 1] = (chara, n) }
}

/// Lee la animación de modelo `i` (0..7) del lado a `buf`; false sin el archivo o sin ella.
unsafe fn leer_de_modelo(lado: usize, i: usize, buf: &mut [u8]) -> bool {
    unsafe {
        let (chara, n) = MODELO[lado & 1];
        if chara == u32::MAX {
            return false;
        }
        let ruta = crate::modelo::con_sufijo(&crate::modelo::ruta(chara, n), b"_pmov.bin");
        let fd = crate::lector::abrir(ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return false;
        }
        let mut c = [0u8; 80];
        let mut bien = crate::lector::leer(fd, c.as_mut_ptr() as *mut c_void, 80) == 80 && &c[..4] == b"BT3P";
        let (o, l) = (u32le(&c, 16 + i * 8), u32le(&c, 20 + i * 8));
        bien &= l > 0 && l as usize <= buf.len();
        if bien {
            crate::lector::mover(fd, o as i32, psp::sys::IoWhence::Set);
            bien = crate::lector::leer(fd, buf.as_mut_ptr() as *mut c_void, l) == l as i32;
        }
        crate::lector::cerrar(fd);
        bien
    }
}

/// Movimiento descomprimido en el búfer de reproducción.
pub struct Movimiento {
    pub id: usize,
    pub longitud: f32,
    pub capa: usize,
}

/// BtlAnim_Play de una animación sin datos en el archivo: BtlObjAnim_Load da NULL y el objeto se queda con la que
/// tenía (la misma longitud y la misma pose desde el principio; el lanzado 0x9A / 0x9B, t20/08).
pub fn sigue(antes: Option<Movimiento>, id: usize) -> Option<Movimiento> {
    antes.map(|m| Movimiento { id, ..m })
}

impl Animaciones {
    /// Descomprime el movimiento `id` en la capa 0 (principal) o 1 (capa lateral mezclada).
    pub unsafe fn abrir_capa(&self, id: usize, capa: usize) -> Option<Movimiento> {
        unsafe {
            if (DE_MODELO..DE_MODELO + 8).contains(&id) {
                let capa = capa.min(2);
                let buf = &mut (*(&raw mut MOV)).0[capa];
                return leer_de_modelo(self.arch, id - DE_MODELO, buf).then(|| Movimiento { id, longitud: u16le(buf, 2) as f32, capa });
            }
            if id >= self.n || !self.presentes[id] {
                return None;
            }
            let a: &'static [u8] = (*(&raw const ARCHIVO))[self.arch].ver();
            let clave = crate::cache_anim::clave(self.arch, id);
            let o = u32le(a, 4 + id * 4) as usize;
            let capa = capa.min(2);
            let buf = &mut (*(&raw mut MOV)).0[capa];
            let t0 = sys::sceKernelGetSystemTimeLow();
            let tabla = &mut *(&raw mut CACHE_TABLA);
            let cache = &mut (*(&raw mut CACHE)).0;
            let r = if tabla.leer(clave, cache, buf).is_some() {
                Some(())
            } else if let Some(n) = (*(&raw const REPARTO))[self.arch].grupo(o).is_none_or(|k| traer(self.arch, k)).then_some(())
                .and_then(|_| trozo(self.arch, a, o)).and_then(|b| bpe(b, buf)) {
                tabla.guardar(clave, &buf[..n], cache);
                Some(())
            } else {
                None
            };
            *(&raw mut DESC_US) += sys::sceKernelGetSystemTimeLow().wrapping_sub(t0);
            r?;
            Some(Movimiento { id, longitud: u16le(buf, 2) as f32, capa })
        }
    }

    pub unsafe fn abrir(&self, id: usize) -> Option<Movimiento> {
        unsafe { self.abrir_capa(id, 0) }
    }

    /// Siguiente / anterior id con animación (dir = +1 / -1), dando la vuelta.
    pub fn otra(&self, desde: usize, dir: i32) -> usize {
        let mut i = desde as i32;
        for _ in 0..self.n {
            i = (i + dir).rem_euclid(self.n as i32);
            if self.presentes[i as usize] {
                return i as usize;
            }
        }
        desde
    }
}

/// Lo ya calculado de cada nodo en cada búfer de reproducción (animacion/pista.rs).
static mut TRAMOS: [[Tramo; NODOS_ANIM]; 3] = [[Tramo::NO; NODOS_ANIM]; 3];

/// La pista del nodo `id` del movimiento abierto en `capa`; None sin pista.
fn pista_nodo(capa: usize, id: usize, f: f32) -> Option<(Option<[f32; 3]>, [f32; 4])> {
    let m = unsafe { &(*(&raw const MOV)).0[capa] };
    let off = u16le(m, 6 + id * 2) as usize * 4;
    (off != 0).then(|| muestrear(m, off, f, unsafe { &mut (*(&raw mut TRAMOS))[capa][id] }))
}

/// Flags de animación del juego (gBtlChars->tbl[0], común 2 palabra 3; BtlAnim_GetFlags): una palabra por id,
/// `assets/comun_animflags.bin` (export_psp_animflags.py). Bits: ver la cabecera de ese script.
static mut FLAGS_ANIM: [u32; ANIM_MAX] = [0; ANIM_MAX];
static mut FLAGS_ANIM_OK: bool = false;

/// Lee `assets/comun_animflags.bin` una vez (sin el archivo, todas las flags a 0). Devuelve si lo leyó.
pub unsafe fn cargar_flags_anim() -> bool {
    unsafe {
        let mut b = [0u8; ANIM_MAX * 4];
        let fd = crate::lector::abrir(b"assets/comun_animflags.bin\0".as_ptr(), IoOpenFlags::RD_ONLY, 0);
        FLAGS_ANIM_OK = false;
        if fd.0 < 0 {
            return false;
        }
        let n = crate::lector::leer(fd, b.as_mut_ptr() as *mut c_void, b.len() as u32);
        crate::lector::cerrar(fd);
        if n as usize != b.len() {
            return false;
        }
        let t = &mut *(&raw mut FLAGS_ANIM);
        for (i, f) in t.iter_mut().enumerate() {
            *f = u32le(&b, i * 4);
        }
        FLAGS_ANIM_OK = true;
        true
    }
}

/// BtlAnim_GetFlags(id): 0 fuera de rango o sin el archivo.
/// La usa el rival para elegir la reacción (BtlHit_ApplyHit, BtlColl_HitByBlast, BtlColl_HitByRush).
pub fn flags_anim(id: usize) -> u32 {
    unsafe { if FLAGS_ANIM_OK && id < ANIM_MAX { (*(&raw const FLAGS_ANIM))[id] } else { 0 } }
}

/// ¿Se leyó la tabla de flags de animación?
pub fn hay_flags_anim() -> bool {
    unsafe { FLAGS_ANIM_OK }
}

/// Un nodo del esqueleto del modelo (tabla BT3M v2).
pub struct Nodo {
    pub id: u32,
    pub padre: i32,
    pub reposo: [f32; 3],
    pub origen: [f32; 3],
}

pub const MAX_NODOS: usize = 128;

/// Posición de cada nodo en el espacio del modelo (coordenadas del juego, -Y arriba) de la última pose calculada:
/// la usan los cortes de cámara (ChrCam_CalcCut orbita y mira nodos del modelo).
static mut NODO_POS: [(u32, [f32; 3]); MAX_NODOS] = [(u32::MAX, [0.0; 3]); MAX_NODOS];
static mut NODO_N: usize = 0;
/// La misma tabla del modelo secundario (el rival).
static mut NODO_POS2: [(u32, [f32; 3]); MAX_NODOS] = [(u32::MAX, [0.0; 3]); MAX_NODOS];
/// Matriz completa de cada nodo del jugador (filas: ejes x, y, z y traslación; espacio del modelo, unidades del juego,
/// la misma de `NODO_POS`): la usan los volúmenes de ataque (BtlObjHit_BuildVolumes multiplica por part->mtx).
static mut NODO_MTX: [[[f32; 4]; 4]; MAX_NODOS] = [[[0.0; 4]; 4]; MAX_NODOS];
static mut NODO_N2: usize = 0;
/// Las matrices del rival (como `NODO_MTX`) y el origen de cada nodo de los dos (`Nodo::origen`, el `origin` del
/// BobjBone: BtlObjBody_UpdateParts le resta el desplazamiento de la parte del cuerpo).
static mut NODO_MTX2: [[[f32; 4]; 4]; MAX_NODOS] = [[[0.0; 4]; 4]; MAX_NODOS];
static mut NODO_ORIG: [[f32; 3]; MAX_NODOS] = [[0.0; 3]; MAX_NODOS];
static mut NODO_ORIG2: [[f32; 3]; MAX_NODOS] = [[0.0; 3]; MAX_NODOS];

/// Fundido entre movimientos (BtlObjAnim_StartBlend / SamplePose): al cambiar de movimiento se guarda la última pose
/// de cada nodo y se mezcla hacia la nueva con peso w = 3b² − 2b³ (b de 1 a 0 en `FUNDIDO_SEG`; el juego pide 0.15 s
/// en casi todas las transiciones). El nodo 0 (raíz) no se funde. Entre claves el juego interpola de forma lineal.
const FUNDIDO_SEG: f32 = 0.15;
/// Uno por lado (0 el jugador, 1 el rival): cada luchador del juego tiene su BtlObjAnim.
static mut DESDE: [[([f32; 3], [f32; 4]); MAX_NODOS]; 2] = [[([0.0; 3], [0.0, 0.0, 0.0, 1.0]); MAX_NODOS]; 2];
/// La última pose calculada de cada nodo (part->pos / part->rot): BtlObjAnim_StartBlend la copia a `DESDE`, que ya no
/// cambia hasta el fundido siguiente.
static mut PREVIA: [[([f32; 3], [f32; 4]); MAX_NODOS]; 2] = [[([0.0; 3], [0.0, 0.0, 0.0, 1.0]); MAX_NODOS]; 2];
/// El fundido del lado avanza con los pasos de la lógica (`paso_fundido`, en batalla) y no con los cuadros dibujados.
static mut POR_PASOS: [bool; 2] = [false; 2];
/// La cuenta de animaciones empezadas del último `paso_fundido`.
static mut ULTIMA_N: [u32; 2] = [0; 2];
static mut ULTIMO: [usize; 2] = [usize::MAX; 2];
static mut FUNDIDO: [f32; 2] = [0.0; 2];
/// Tiempo de fundido que pide la acción para el próximo cambio (BtlAnim_Play(…, blend)); negativo = no pedido
/// (FUNDIDO_SEG). 0 es un valor válido: BtlAnim_Play(…, 0.0) no funde (`if (blend > 0.0f)` en btl_char_status_anim.c).
static mut FUNDIDO_PEDIDO: [f32; 2] = [-1.0; 2];
static mut FUNDIDO_PASO: [f32; 2] = [1.0 / (FUNDIDO_SEG * 60.0); 2];
/// El rival se funde solo mientras lo mueve la batalla del oponente con IA (que pide sus tiempos como el jugador); el
/// rival pasivo de rival.rs y la víctima de un rush (el juego la pone con 0.0) cambian en seco. Lo pone main.rs.
static mut RIVAL_FUNDE: bool = false;

/// El próximo cambio de movimiento del lado `lado` (0 el jugador, 1 el rival en la batalla del oponente con IA) se funde
/// en `seg` segundos (0 = sin fundido: cambio seco, como el juego con 0.0).
pub fn pedir_fundido_lado(lado: usize, seg: f32) {
    unsafe {
        (*(&raw mut FUNDIDO_PEDIDO))[lado.min(1)] = seg.max(0.0);
    }
}

/// Pasos de 60 Hz en los que un cambio de movimiento es seco pida lo que pida, tras un corte de plano.
static mut CORTE: [u8; 2] = [0; 2];

/// Corte de plano: la pose del lado empieza de cero, sin arrastrar la del plano anterior (del fin de una escena a la pelea, o al volver los
/// dos a su sitio).
pub fn cortar(lado: usize) {
    unsafe {
        let l = lado.min(1);
        (CORTE[l], FUNDIDO[l]) = (6, 0.0);
    }
}

/// Si el rival se funde entre movimientos (ver `RIVAL_FUNDE`).
pub fn rival_funde(si: bool) {
    unsafe {
        RIVAL_FUNDE = si;
    }
}

/// BtlObjAnim_PlayFrom -> BtlObjAnim_Retarget (bobj_a.c:769 / :109) sobre el búfer de reproducción de `mov` (nunca
/// sobre la caché: la copia de la caché sigue siendo la del archivo del atacante). Llamar una sola vez, justo después de
/// `abrir_capa`.
pub fn adaptar_capa(
    mov: &Movimiento,
    origen: &[Option<[f32; 3]>; crate::retarget::NODOS],
    destino: &[Option<[f32; 3]>; crate::retarget::NODOS],
    escala_y: f32,
) {
    let m = unsafe { &mut (*(&raw mut MOV)).0[mov.capa] };
    crate::retarget::adaptar(m, origen, destino, escala_y);
}

/// Traslación de la raíz (nodo 0) de un movimiento en el fotograma `f` (coordenadas del juego, -Y arriba), si su
/// pista es completa. El dibujo la quita en x / z (ver la cabecera); la batalla la usa como movimiento de raíz donde
/// el juego la aplica a la posición (BtlChar_PoseToObj / BtlChar_ObjToPose, btl_char_ctl_d.c).
pub fn raiz(mov: &Movimiento, f: f32) -> Option<[f32; 3]> {
    let m = unsafe { &(*(&raw const MOV)).0[mov.capa] };
    let off = u16le(m, 6) as usize * 4;
    if off == 0 {
        return None;
    }
    traslacion(m, off, f)
}

/// Traslación de la raíz como la deja el juego al cargar la animación (BtlAnim_ApplyTableFlags): con la flag
/// 0x40000000 a cero (BtlObjAnim_ZeroRootAxes(1, 1, 1)); con 0x80000000 menos la primera clave
/// (BtlObjAnim_RebaseRoot) y con 2 además sin la x. Sin pista completa, cero (el nodo 0 queda en reposo). None sin la
/// tabla de flags (`assets/comun_animflags.bin`): entonces la batalla no aplica el movimiento de raíz.
pub fn raiz_tabla(mov: &Movimiento, f: f32) -> Option<[f32; 3]> {
    if !hay_flags_anim() {
        return None;
    }
    let fl = flags_anim(mov.id);
    if fl & 0x4000_0000 != 0 {
        return Some([0.0; 3]);
    }
    let Some(mut r) = raiz(mov, f) else { return Some([0.0; 3]) };
    if fl & 0x8000_0000 != 0 {
        // primera clave de la pista completa del nodo 0: x, y, z detrás de {u16 flags, u16 n}
        let m = unsafe { &(*(&raw const MOV)).0[mov.capa] };
        let off = u16le(m, 6) as usize * 4;
        for k in 0..3 {
            r[k] -= f32le(m, off + 4 + k * 4);
        }
        if fl & 2 != 0 {
            r[0] = 0.0;
        }
    }
    Some(r)
}

/// BtlActThrow_TurnByRootYaw (btl_act_f.c:3280): la y de Quat_ToEuler (Quat_ToMtx + Mtx_ToEuler, math3d.c:325 /
/// :359) de la primera clave de rotación de la pista de la raíz, en radianes del juego. Con el bit 1 de sus flags la
/// clave es solo la rotación (palabras 0 y 1); si no, va tras x, y, z y una palabra (4 y 5). 0 sin pista o sin claves.
pub fn yaw_raiz_inicial(mov: &Movimiento) -> f32 {
    let m = unsafe { &(*(&raw const MOV)).0[mov.capa] };
    let off = u16le(m, 6) as usize * 4;
    if off == 0 || u16le(m, off + 2) == 0 {
        return 0.0;
    }
    let k = off + 4 + if u16le(m, off) & 1 != 0 { 0 } else { 16 };
    yaw_de(quat([u32le(m, k), u32le(m, k + 4)]))
}

/// pose->rootRot.y (BtlChar_ObjToPose: Quat_ToEuler de la rotación del nodo 0) en el fotograma `f`; 0 sin pista.
pub fn yaw_raiz(mov: &Movimiento, f: f32) -> f32 {
    let m = unsafe { &(*(&raw const MOV)).0[mov.capa] };
    let off = u16le(m, 6) as usize * 4;
    if off == 0 || u16le(m, off + 2) == 0 {
        return 0.0;
    }
    yaw_de(pista_nodo(mov.capa, 0, f).map_or([0.0, 0.0, 0.0, 1.0], |x| x.1))
}

/// La y de Quat_ToEuler.
fn yaw_de([x, y, z, w]: [f32; 4]) -> f32 {
    let m21 = 2.0 * y * z - 2.0 * w * x;
    let (m20, m22) = (2.0 * x * z + 2.0 * w * y, 1.0 - 2.0 * x * x - 2.0 * y * y);
    let (m10, m00) = (2.0 * x * y - 2.0 * w * z, 1.0 - 2.0 * y * y - 2.0 * z * z);
    let atan2 = crate::batalla::atan2;
    if m21 >= 0.9999 {
        -atan2(m10, m00)
    } else if m21 <= -0.9999 {
        atan2(m10, m00)
    } else {
        atan2(m20, m22)
    }
}

/// Primer evento del movimiento con algún bit de `mascara` en su atributo bajo (BobjAnimEvent desde +0x94:
/// atributo 64 bits, u16 fotograma, u16 forma, u32 argumento): (fotograma, nodo del argumento).
pub fn evento(mov: &Movimiento, mascara: u32) -> Option<(f32, u32)> {
    let m = unsafe { &(*(&raw const MOV)).0[mov.capa] };
    let n = m[1] as usize;
    (0..n).map(|k| 0x94 + k * 0x10).find(|&o| u32le(m, o) & mascara != 0)
        .map(|o| (u16le(m, o + 8) as f32, mascara_a_nodo(u32le(m, o + 12))))
}

/// Los disparos de un ki blast: el primer evento 4 posterior a `f` (o el último) y cuántos tiene la animación
/// (BtlFx_FireKiBlast lanza uno en cada uno y el daño se reparte entre todos: 0xB2 tira tres).
pub fn evento_disparo(mov: &Movimiento, f: f32) -> Option<(f32, u32, u8)> {
    let m = unsafe { &(*(&raw const MOV)).0[mov.capa] };
    let n = m[1] as usize;
    let (mut r, mut cuenta) = (None, 0u8);
    for o in (0..n).map(|k| 0x94 + k * 0x10).filter(|&o| o + 0x10 <= m.len() && u32le(m, o) & 4 != 0) {
        let fr = u16le(m, o + 8) as f32;
        cuenta += 1;
        if !r.is_some_and(|(a, _)| a > f) {
            r = Some((fr, mascara_a_nodo(u32le(m, o + 12))));
        }
    }
    r.map(|(a, b)| (a, b, cuenta))
}

/// Argumento sin convertir (máscara de nodos) del último evento con algún bit de `mascara` y fotograma <= `f`, o del
/// primero si aún no ha llegado ninguno: el obj->unkC9C de BtlObjAnim_UpdateEvents, con la reserva de
/// BtlObjAnim_QueryEvent (chispa de golpe, combate/chispa.rs).
pub fn evento_arg(mov: &Movimiento, mascara: u32, f: f32) -> Option<u32> {
    let m = unsafe { &(*(&raw const MOV)).0[mov.capa] };
    let n = m[1] as usize;
    let mut todos = (0..n).map(|k| 0x94 + k * 0x10).filter(|&o| u32le(m, o) & mascara != 0);
    let primero = todos.next()?;
    let ultimo = core::iter::once(primero).chain(todos).filter(|&o| u16le(m, o + 8) as f32 <= f).last();
    Some(u32le(m, ultimo.unwrap_or(primero) + 12))
}

/// Atributos (palabra baja) de los eventos del movimiento con fotograma en (f0, f1] (BtlObjAnim_UpdateEvents; ver
/// `linea_tiempo::atributos_entre`).
#[allow(dead_code)]
pub fn atributos(mov: &Movimiento, f0: f32, f1: f32) -> u32 {
    let m = unsafe { &(*(&raw const MOV)).0[mov.capa] };
    let n = m[1] as usize;
    crate::linea_tiempo::atributos_entre((0..n).map(|k| 0x94 + k * 0x10).map(|o| (u32le(m, o), u16le(m, o + 8))), f0, f1)
}

/// BtlObjAnim_QueryEvent(obj, mascara << 32, 0, 3): cuántos eventos del movimiento llevan algún bit de `mascara` en la
/// palabra alta de su atributo.
pub fn contar_eventos_alto(mov: &Movimiento, mascara: u32) -> u32 {
    let m = unsafe { &(*(&raw const MOV)).0[mov.capa] };
    let n = m[1] as usize;
    (0..n).map(|k| 0x94 + k * 0x10).filter(|&o| o + 0x10 <= m.len() && u32le(m, o + 4) & mascara != 0).count() as u32
}

/// BtlObjAnim_QueryEvent con `mascara` (palabra baja): el fotograma del primer evento que la lleva y el del último.
pub fn fotogramas_evento(mov: &Movimiento, mascara: u32) -> Option<(f32, f32)> {
    let m = unsafe { &(*(&raw const MOV)).0[mov.capa] };
    let n = m[1] as usize;
    let mut todos = (0..n).map(|k| 0x94 + k * 0x10).filter(|&o| o + 0x10 <= m.len() && u32le(m, o) & mascara != 0)
        .map(|o| u16le(m, o + 8) as f32);
    let a = todos.next()?;
    Some((a, todos.last().unwrap_or(a)))
}

/// Como `atributos`, la palabra alta (bits 32..63 de los atributos).
pub fn atributos_alto(mov: &Movimiento, f0: f32, f1: f32) -> u32 {
    let m = unsafe { &(*(&raw const MOV)).0[mov.capa] };
    let n = m[1] as usize;
    crate::linea_tiempo::atributos_entre((0..n).map(|k| 0x94 + k * 0x10).filter(|&o| o + 0x10 <= m.len())
        .map(|o| (u32le(m, o + 4), u16le(m, o + 8))), f0, f1)
}

/// Argumentos (máscaras de nodos, OR) de los eventos con algún bit de `mascara` en (f0, f1] (BtlObjAnim_QueryEvent).
pub fn argumentos(mov: &Movimiento, mascara: u32, f0: f32, f1: f32) -> u32 {
    let m = unsafe { &(*(&raw const MOV)).0[mov.capa] };
    let n = m[1] as usize;
    (0..n).map(|k| 0x94 + k * 0x10).filter(|&o| o + 0x10 <= m.len()).fold(0, |r, o| {
        let f = u16le(m, o + 8) as f32;
        if u32le(m, o) & mascara != 0 && f > f0 && f <= f1 { r | u32le(m, o + 12) } else { r }
    })
}

/// Inclinación de cada peleador (0 = jugador, 1 = rival), radianes, positiva = cabeza hacia atrás / hacia arriba
/// (BtlMove_SetLeanX). BtlChar_UpdateLean (btl_char_ctl_d.c) hace con ella el cuaternión de euler (-leanX, 0, leanZ) y
/// BtlObjPose_GetNodeMtx (bobj_a.c) lo multiplica por la rotación del nodo 2: gira el cuerpo entero por la pelvis, y los
/// nodos, los golpes y los efectos salen ya girados. La pone main.rs antes de posar.
pub static mut INCLINA: [f32; 2] = [0.0; 2];

/// Nodo de sujeción del movimiento en el fotograma `f` (BobjHit.node, BtlObj + 0xCB4): el del último evento
/// BOBJ_EV_NODE (atributo bit 34, palabra alta bit 2) con fotograma <= `f` (BtlObjAnim_UpdateEvents, bobj_a.c:715,
/// BtlObjAnim_MaskToNode de su argumento); 3 si aún no hay (BtlObjAnim_PlayFrom / Play lo ponen a 3).
pub fn nodo_sujecion(mov: &Movimiento, f: f32) -> u32 {
    let m = unsafe { &(*(&raw const MOV)).0[mov.capa] };
    let n = m[1] as usize;
    let mut nodo = 3;
    let mut ult = -1i32;
    for o in (0..n).map(|k| 0x94 + k * 0x10) {
        let fr = u16le(m, o + 8) as i32;
        if u32le(m, o + 4) & 4 != 0 && fr as f32 <= f && fr >= ult {
            ult = fr;
            nodo = mascara_a_nodo(u32le(m, o + 12));
        }
    }
    nodo
}

/// BtlObjAnim_MaskToNode: máscara del argumento de un evento -> id de nodo.
pub fn mascara_a_nodo(m: u32) -> u32 {
    const T: [(u32, u32); 19] = [(1, 3), (2, 4), (4, 10), (8, 11), (0x40, 0x13), (0x80, 0x14), (0x100, 0x15),
        (0x10, 0xE), (0x20, 0xF), (0x200, 0x21), (0x400, 0x22), (0x800, 0x23), (0x1000, 0x2E), (0x2000, 0x40),
        (0x4000, 0x41), (0x8000, 0), (0x10000, 0x1F), (0x20000, 0x2D), (0x40000, 0x36)];
    T.iter().find(|(b, _)| m & b != 0).map(|(_, n)| *n).unwrap_or(0)
}

/// BtlObj_GetNodeByCode (src/battle/bobj_a.c): código de nodo de ataque 0..18 (bit de la máscara de la ventana de
/// golpe) -> nodo del modelo. Ojo: no es la tabla de `mascara_a_nodo` (BtlObjAnim_MaskToNode): el código 1 es el nodo 7
/// aquí y el bit 2 allí es el 4.
pub fn codigo_a_nodo(c: u32) -> Option<u32> {
    const T: [u32; 19] = [3, 7, 0xA, 0xB, 0xE, 0xF, 0x13, 0x14, 0x15, 0x21, 0x22, 0x23, 0x2E, 0x40, 0x41, 0, 0x1F, 0x2D, 0x36];
    T.get(c as usize).copied()
}

/// Un volumen de ataque de este cuadro (BtlObjHit_BuildVolumes), en el espacio del modelo del jugador y en unidades
/// del juego (-Y arriba), como `nodo_pos`. Para pasarlo al mundo del port: (x, -y, -z) × 0.1 girado por el rumbo.
#[derive(Clone, Copy, Default)]
#[allow(dead_code)] // los campos los leerá el combate
pub struct VolAtaque {
    /// Nodo del modelo (codigo_a_nodo del bit de la máscara).
    pub nodo: u32,
    /// Centro: matriz del nodo × (x, y, z, 1) de la forma.
    pub centro: [f32; 3],
    /// Esfera (bit 32 del atributo del evento) de radio `r[0]`; si no, caja orientada de semiejes `r` y ejes `ejes`.
    pub esfera: bool,
    pub r: [f32; 3],
    /// Ejes de la caja: filas 0..2 de la matriz del nodo.
    pub ejes: [[f32; 3]; 3],
}

/// Volúmenes de ataque del jugador en este cuadro (BtlObjAnim_UpdateEvents + BtlObjHit_BuildVolumes): la primera
/// ventana de golpe abierta del movimiento (HIT_BEGIN 1 / HIT_END 2 emparejados; abierta si `actual >= inicio` y
/// `anterior < fin`, con los dos fotogramas + 1/60 y, si son iguales, el anterior − 1 como el juego), su forma
/// (BobjAnimShape en el movimiento + forma × 4: x, y, z en +0, r0..r2 en +0x10; hit->scale es siempre 1) y un volumen
/// por cada bit de la máscara (códigos 0..18). Usa las matrices de nodo del último `matrices_hueso` del jugador.
/// Devuelve cuántos volúmenes escribió en `out` (0 sin ventana abierta).
#[allow(dead_code)] // lo usará el combate (VOLUMENES_GOLPE.md)
pub fn volumenes_ataque(mov: &Movimiento, f: f32, f_anterior: f32, out: &mut [VolAtaque; 19], rival: bool) -> usize {
    let m = unsafe { &(*(&raw const MOV)).0[mov.capa] };
    let n_ev = m[1] as usize;
    // (los dos son enteros en el juego: `s32 cur = frame + 1/60`)
    let actual = (f + 1.0 / 60.0) as i32 as f32;
    let mut anterior = (f_anterior + 1.0 / 60.0) as i32 as f32;
    if actual == anterior {
        anterior -= 1.0;
    }
    let (mut inicio, mut arg, mut esfera, mut forma) = (0.0f32, 0u32, false, 0usize);
    let (mut abiertas, mut cerradas) = (0, 0);
    let mut ventana = None;
    for k in 0..n_ev {
        let o = 0x94 + k * 0x10;
        if o + 0x10 > m.len() {
            break;
        }
        let atr = u32le(m, o);
        if atr & 1 != 0 {
            inicio = u16le(m, o + 8) as f32;
            arg = u32le(m, o + 12);
            esfera = u32le(m, o + 4) & 1 != 0;
            forma = u16le(m, o + 10) as usize;
            abiertas += 1;
        }
        if atr & 2 != 0 {
            cerradas += 1;
            let fin = u16le(m, o + 8) as f32;
            if abiertas == cerradas && ventana.is_none() && !(actual < inicio) && anterior < fin {
                ventana = Some((arg, esfera, forma));
            }
        }
    }
    let Some((mascara, esfera, forma)) = ventana else { return 0 };
    let so = forma * 4;
    if so + 0x1C > m.len() {
        return 0;
    }
    let c = [f32le(m, so), f32le(m, so + 4), f32le(m, so + 8)];
    let r = [f32le(m, so + 0x10), f32le(m, so + 0x14), f32le(m, so + 0x18)];
    let mut n = 0;
    unsafe {
        let (pos, mtx, n_nodos) = if rival {
            (&*(&raw const NODO_POS2), &*(&raw const NODO_MTX2), NODO_N2)
        } else {
            (&*(&raw const NODO_POS), &*(&raw const NODO_MTX), NODO_N)
        };
        for i in 0..19u32 {
            if mascara & (1 << i) == 0 {
                continue;
            }
            let Some(nodo) = codigo_a_nodo(i) else { continue };
            let Some(k) = pos[..n_nodos].iter().position(|(id, _)| *id == nodo) else { continue };
            let w = &mtx[k];
            let mut centro = [0.0f32; 3];
            for j in 0..3 {
                centro[j] = c[0] * w[0][j] + c[1] * w[1][j] + c[2] * w[2][j] + w[3][j];
            }
            out[n] = VolAtaque {
                nodo,
                centro,
                esfera,
                r,
                ejes: [[w[0][0], w[0][1], w[0][2]], [w[1][0], w[1][1], w[1][2]], [w[2][0], w[2][1], w[2][2]]],
            };
            n += 1;
        }
    }
    n
}

/// Ventanas de golpe del movimiento (BtlObjAnim_UpdateEvents, src/battle/bobj_a.c): cada HIT_BEGIN (atributo 1) abre
/// una en su fotograma y el HIT_END (atributo 2) que deja abiertas == cerradas la cierra; el orden es el índice de la
/// ventana (`hitIndex` = cerradas − 1) y el número de ventanas es `hitCount` (BtlObj + 0xCAC). Escribe hasta 8
/// (inicio, fin) en `out` y devuelve cuántas. La forma y la máscara de nodos de cada una las da `volumenes_ataque`.
pub fn ventanas_golpe(mov: &Movimiento, out: &mut [(f32, f32); 8]) -> usize {
    let m = unsafe { &(*(&raw const MOV)).0[mov.capa] };
    let n_ev = m[1] as usize;
    let mut inicio = 0.0f32;
    let (mut abiertas, mut cerradas, mut n) = (0, 0, 0);
    for k in 0..n_ev {
        let o = 0x94 + k * 0x10;
        if o + 0x10 > m.len() {
            break;
        }
        let atr = u32le(m, o);
        if atr & 1 != 0 {
            inicio = u16le(m, o + 8) as f32;
            abiertas += 1;
        }
        if atr & 2 != 0 {
            cerradas += 1;
            if abiertas == cerradas && n < out.len() {
                out[n] = (inicio, u16le(m, o + 8) as f32);
                n += 1;
            }
        }
    }
    n
}

const EJE: u32 = crate::emisor::EJE as u32;

fn punta(id: u32, rival: bool) -> Option<[f32; 3]> {
    let (m, _) = nodo_mtx(id, rival)?;
    let p = if rival { nodo_pos_rival(id) } else { nodo_pos(id) }?;
    Some(core::array::from_fn(|k| p[k] - m[2][k]))
}

pub fn nodo_pos(id: u32) -> Option<[f32; 3]> {
    if id & EJE != 0 {
        return punta(id & !EJE, false);
    }
    unsafe {
        let t = &*(&raw const NODO_POS);
        t[..NODO_N].iter().find(|(i, _)| *i == id).map(|(_, p)| *p)
    }
}

/// Matriz del nodo `id` de la última pose (filas: ejes y traslación, espacio del modelo, unidades del juego) y su
/// origen, del jugador o del rival (`rival`). El primer registro con ese id, como BtlObj_GetNode / BtlObj_FindBound.
pub fn nodo_mtx(id: u32, rival: bool) -> Option<([[f32; 4]; 4], [f32; 3])> {
    unsafe {
        let (pos, n) = if rival { (&*(&raw const NODO_POS2), NODO_N2) } else { (&*(&raw const NODO_POS), NODO_N) };
        let k = pos[..n].iter().position(|(i, _)| *i == id)?;
        Some(if rival {
            ((*(&raw const NODO_MTX2))[k], (*(&raw const NODO_ORIG2))[k])
        } else {
            ((*(&raw const NODO_MTX))[k], (*(&raw const NODO_ORIG))[k])
        })
    }
}

/// `nodo_mtx` sin copiar la matriz.
pub fn nodo_ref(id: u32, rival: bool) -> Option<(&'static [[f32; 4]; 4], &'static [f32; 3])> {
    unsafe {
        let (pos, n) = if rival { (&*(&raw const NODO_POS2), NODO_N2) } else { (&*(&raw const NODO_POS), NODO_N) };
        let k = pos[..n].iter().position(|(i, _)| *i == id)?;
        Some(if rival { (&(&*(&raw const NODO_MTX2))[k], &(&*(&raw const NODO_ORIG2))[k]) } else { (&(&*(&raw const NODO_MTX))[k], &(&*(&raw const NODO_ORIG))[k]) })
    }
}

/// `nodo_pos` del modelo secundario (el rival).
pub fn nodo_pos_rival(id: u32) -> Option<[f32; 3]> {
    if id & EJE != 0 {
        return punta(id & !EJE, true);
    }
    unsafe {
        let t = &*(&raw const NODO_POS2);
        t[..NODO_N2].iter().find(|(i, _)| *i == id).map(|(_, p)| *p)
    }
}

/// ¿La animación `id` del jugador es nueva (aún sin dibujar) y entra sin mezcla (BtlAnim_Play con 0.0)? Entonces
/// `nodo_pos` es todavía la pose de la anterior.
pub fn entra_sin_mezcla(id: usize) -> bool {
    unsafe { (*(&raw const ULTIMO))[0] != id && (*(&raw const FUNDIDO_PEDIDO))[0] == 0.0 }
}

/// Estado del fundido entre animaciones de un lado: un paso por llamada (por cuadro dibujado). (hay mezcla, peso).
unsafe fn fundido(id_mov: usize, secundario: bool) -> (bool, f32) {
    unsafe {
        let l = secundario as usize;
        let (ult, fun, ped, paso) = (&mut (*(&raw mut ULTIMO))[l], &mut (*(&raw mut FUNDIDO))[l],
            &mut (*(&raw mut FUNDIDO_PEDIDO))[l], &mut (*(&raw mut FUNDIDO_PASO))[l]);
        let funde = !secundario || RIVAL_FUNDE;
        if POR_PASOS[l] {
            let b = *fun;
            return (b > 0.0, b * b * 3.0 - b * b * b * 2.0);
        }
        if id_mov != *ult {
            let seg = if !funde { 0.0 } else if *ped >= 0.0 { *ped } else { FUNDIDO_SEG };
            *ped = -1.0;
            *paso = if seg > 0.0 { 1.0 / (seg * 60.0) } else { 1.0 };
            *fun = if seg > 0.0 && *ult != usize::MAX && id_mov != usize::MAX { 1.0 } else { 0.0 };
            *ult = id_mov;
            (*(&raw mut DESDE))[l] = (*(&raw const PREVIA))[l];
        } else if *fun > 0.0 {
            *fun = (*fun - *paso).max(0.0); // un paso por fotograma de 60 Hz
        }
        if !funde {
            *fun = 0.0;
        }
        let b = *fun;
        (b > 0.0, b * b * 3.0 - b * b * b * 2.0)
    }
}

/// Un paso de 60 Hz del fundido de un lado, después del paso de su luchador: `id` su animación y `n` la cuenta de las
/// empezadas (BtlAnim_Play de la misma también funde). BtlAnim_ApplyBlend empieza en 1 y descuenta un paso, y
/// BtlAnim_Advance otro en cada actualización, también en la primera: acaba esa actualización en 1 − 2 pasos (1 / (seg ×
/// 30) cada uno); aquí la mitad por paso de 60 Hz. Un fundido de 1/30 s o menos no se hace (BtlObjAnim_StartBlend).
pub fn paso_fundido(lado: usize, id: usize, n: u32) {
    unsafe {
        let l = lado.min(1);
        let ult = &mut (*(&raw mut ULTIMO))[l];
        let fun = &mut (*(&raw mut FUNDIDO))[l];
        let ped = &mut (*(&raw mut FUNDIDO_PEDIDO))[l];
        let paso = &mut (*(&raw mut FUNDIDO_PASO))[l];
        let sigue = POR_PASOS[l];
        POR_PASOS[l] = true;
        let corta = CORTE[l] > 0;
        CORTE[l] = CORTE[l].saturating_sub(1);
        if id != *ult || (sigue && n != ULTIMA_N[l]) {
            let funde = l == 0 || RIVAL_FUNDE;
            let seg = if !funde || corta { 0.0 } else if *ped >= 0.0 { *ped } else { FUNDIDO_SEG };
            let hay = seg > 1.0 / 30.0 && *ult != usize::MAX;
            *paso = if hay { 1.0 / (seg * 60.0) } else { 1.0 };
            *fun = if hay { (1.0 - 3.0 * *paso).max(0.0) } else { 0.0 };
            *ult = id;
            (*(&raw mut DESDE))[l] = (*(&raw const PREVIA))[l];
        } else if *fun > 0.0 {
            *fun = (*fun - *paso).max(0.0);
        }
        // (lo pedido vale para la animación que empieza en este paso)
        *ped = -1.0;
        ULTIMA_N[l] = n;
    }
}

/// Los fundidos de los dos lados en el paso en curso, para posarlos en la prueba de golpes, que va antes de su
/// `paso_fundido`: el juego posa a los dos con el fundido ya avanzado (BtlAnim_Advance) y prueba después. Devuelve los
/// de antes, para `volver_fundidos`.
pub fn adelantar_fundidos() -> [f32; 2] {
    unsafe {
        let antes = FUNDIDO;
        for l in 0..2 {
            FUNDIDO[l] = (antes[l] - FUNDIDO_PASO[l]).max(0.0);
        }
        antes
    }
}

pub fn volver_fundidos(antes: [f32; 2]) {
    unsafe { FUNDIDO = antes }
}

/// Fuera de la batalla: los fundidos vuelven a avanzar con los cuadros dibujados.
pub fn fundido_por_cuadros() {
    unsafe {
        POR_PASOS = [false; 2];
    }
}

/// Un cuadro dibujado sin recalcular la pose de un lado (graficos/ritmo_pose.rs): el fundido avanza igual que si se
/// hubiera calculado, para que dure lo mismo.
pub unsafe fn avanzar_fundido(mov: Option<&Movimiento>) {
    unsafe {
        fundido(mov.map(|x| x.id).unwrap_or(usize::MAX), false);
    }
}

/// `avanzar_fundido` del rival.
pub unsafe fn avanzar_fundido_rival(mov: Option<&Movimiento>) {
    unsafe {
        fundido(mov.map(|x| x.id).unwrap_or(usize::MAX), true);
    }
}

/// Posición del nodo `id` en el espacio del modelo (unidades del juego, como `nodo_pos`) en el fotograma `f` de `mov`,
/// sin fundido ni segunda capa y con la x / z de la raíz anuladas, como `huesos`; solo con la cadena de sus
/// antepasados (animacion/nodo_cadena.rs). Para leer un nodo en el paso de 60 Hz sin esperar al dibujo.
pub fn nodo_en(nodos: &[Nodo], mov: &Movimiento, f: f32, id: u32) -> Option<[f32; 3]> {
    nodo_mezclado(nodos, mov, f, id, None)
}

/// `nodo_en` en medio de un fundido: `desde` = (lado, b), con lo que queda del fundido (`blend` del juego, de 1 a 0) desde la pose en
/// la que empezó la animación de ese lado (`DESDE`), como `huesos`.
pub fn nodo_mezclado(nodos: &[Nodo], mov: &Movimiento, f: f32, id: u32, desde: Option<(usize, f32)>) -> Option<[f32; 3]> {
    let n = nodos.len().min(MAX_NODOS);
    let k = nodos[..n].iter().position(|nd| nd.id == id)?;
    let mut padres = [-1i32; MAX_NODOS];
    for (i, nd) in nodos[..n].iter().enumerate() {
        padres[i] = nd.padre;
    }
    Some(crate::nodo_cadena::origen_nodo(&padres[..n], k, |i| {
        let nd = &nodos[i];
        let mut t = nd.reposo;
        let mut q = [0.0, 0.0, 0.0, 1.0];
        if (nd.id as usize) < NODOS_ANIM {
            if let Some((p, r)) = pista_nodo(mov.capa, nd.id as usize, f) {
                q = r;
                if let Some(p) = p {
                    t = p;
                }
            }
            if nd.id == 0 {
                t[0] = 0.0;
                t[2] = 0.0;
            } else if let Some((lado, b)) = desde {
                let d = unsafe { &(*(&raw const DESDE))[lado.min(1)][i] };
                let w = b * b * 3.0 - b * b * b * 2.0;
                for j in 0..3 {
                    t[j] = d.0[j] * w + t[j] * (1.0 - w);
                }
                q = nlerp(q, d.1, w);
            }
        }
        local(q, t)
    }))
}

/// Matrices de hueso para el GU: T(-origen) * Mundo * F, F = (x, -y, -z) * escala.
/// Con `mov` = None se usa la pose de enlace.
/// `capa1` = (movimiento, peso): segunda capa mezclada como en BtlObjAnim_SamplePose (posición lineal, rotación
/// interpolada con el peso; su fotograma se escala a su propia longitud).
/// `secundario` (el rival): su propio fundido (ver `RIVAL_FUNDE`) y su propia tabla de posiciones de nodos (la del
/// jugador la usan la cámara y su lógica).
pub unsafe fn huesos(nodos: &[Nodo], mov: Option<&Movimiento>, f: f32, capa1: Option<(&Movimiento, f32)>, escala: f32,
                     out: &mut [ScePspFMatrix4], secundario: bool) {
    let capa = mov.map(|x| x.capa).unwrap_or(0);
    let (m1, mix, f1) = match (mov, capa1) {
        (Some(a), Some((b, w))) if w > 0.0 => {
            let mut f1 = if a.longitud > 0.0 { f * (b.longitud / a.longitud) } else { f };
            if f1 > b.longitud {
                f1 = b.longitud;
            }
            (Some(b.capa), w, f1)
        }
        _ => (None, 0.0, 0.0),
    };
    let id_mov = mov.map(|x| x.id).unwrap_or(usize::MAX);
    let (mezcla, w) = unsafe { fundido(id_mov, secundario) };
    // las matrices se calculan ya en su tabla: otras 128 en la pila eran 8 KB que limpiar en cada pose, media caché de datos
    let mundo = unsafe { if secundario { &mut *(&raw mut NODO_MTX2) } else { &mut *(&raw mut NODO_MTX) } };
    let inclina = -unsafe { (*(&raw const INCLINA))[secundario as usize] };
    // pelo, tela y cabeza (animacion/vivo.rs)
    let vivo = crate::vivo::vivo(secundario as usize);
    let (mut pecho, mut padre_cab, mut cuello) = ([1.0, 0.0, 0.0], None, None);
    for (k, nd) in nodos.iter().enumerate().take(MAX_NODOS) {
        let mut t = nd.reposo;
        let mut q = [0.0, 0.0, 0.0, 1.0];
        if mov.is_some() && (nd.id as usize) < NODOS_ANIM {
            if let Some((p, r)) = pista_nodo(capa, nd.id as usize, f) {
                q = r;
                if let Some(p) = p {
                    t = p;
                }
            }
            if let Some(m1) = m1 {
                if let Some((p1, r1)) = pista_nodo(m1, nd.id as usize, f1) {
                    let p1 = p1.unwrap_or(nd.reposo);
                    for i in 0..3 {
                        t[i] = p1[i] * mix + t[i] * (1.0 - mix);
                    }
                    q = nlerp(q, r1, mix);
                }
            }
            if nd.id == 0 {
                t[0] = 0.0;
                t[2] = 0.0;
            }
            {
                let d = unsafe { &(*(&raw const DESDE))[secundario as usize][k] };
                if mezcla && nd.id != 0 {
                    for i in 0..3 {
                        t[i] = d.0[i] * w + t[i] * (1.0 - w);
                    }
                    q = nlerp(q, d.1, w);
                }
                unsafe { (*(&raw mut PREVIA))[secundario as usize][k] = (t, q) };
            }
        }
        if nd.id == 2 && inclina != 0.0 {
            // Quat_Mul(&q, &look->node2, &part->rot) con look->node2 = giro de `inclina` alrededor de x
            let (s, c) = unsafe { (psp::math::sinf(inclina * 0.5), psp::math::cosf(inclina * 0.5)) };
            q = [c * q[0] + s * q[3], c * q[1] - s * q[2], c * q[2] + s * q[1], c * q[3] - s * q[0]];
        }
        if nd.id >= 0x2E && vivo.activo() && (nd.id <= 0x2F || nd.id >= 0x47) {
            let padre = if nd.padre >= 0 && (nd.padre as usize) < k { Some(&mundo[nd.padre as usize]) } else { None };
            let pos = padre.map_or([t[0], t[1], t[2]], |p| {
                core::array::from_fn(|j| t[0] * p[0][j] + t[1] * p[1][j] + t[2] * p[2][j] + p[3][j])
            });
            if nd.id == 0x2E {
                padre_cab = padre.copied();
            } else if nd.id == 0x2F {
                cuello = Some(pos);
            }
            q = vivo.nodo(k, nd.id, q, padre, pos, pecho);
        }
        if nd.id == 0x31 {
            // la mandíbula (animacion/cara.rs): giro de Euler (x, 0, 0) en lugar del de la animación
            if let Some(x) = crate::cara::cara(secundario as usize).mandibula() {
                q = unsafe { [psp::math::sinf(x * 0.5), 0.0, 0.0, psp::math::cosf(x * 0.5)] };
            }
        }
        let l = local(q, t);
        // el padre ya calculado (modelo::validar exige padre < k)
        mundo[k] = if nd.padre >= 0 && (nd.padre as usize) < k { mul(&l, &mundo[nd.padre as usize]) } else { l };
        if nd.id == 3 {
            pecho = [mundo[k][0][0], mundo[k][0][1], mundo[k][0][2]];
        }
        unsafe {
            if !secundario {
                (*(&raw mut NODO_POS))[k] = (nd.id, [mundo[k][3][0], mundo[k][3][1], mundo[k][3][2]]);
                (*(&raw mut NODO_ORIG))[k] = nd.origen;
                NODO_N = k + 1;
            } else {
                (*(&raw mut NODO_POS2))[k] = (nd.id, [mundo[k][3][0], mundo[k][3][1], mundo[k][3][2]]);
                (*(&raw mut NODO_ORIG2))[k] = nd.origen;
                NODO_N2 = k + 1;
            }
        }
        let mut b = mundo[k];
        // fila 3: (-origen, 1) * Mundo
        let o = nd.origen;
        for j in 0..3 {
            b[3][j] = mundo[k][3][j] - (o[0] * mundo[k][0][j] + o[1] * mundo[k][1][j] + o[2] * mundo[k][2][j]);
        }
        // * F (columnas: x * s, y * -s, z * -s)
        let c = |r: [f32; 4], w: f32| ScePspFVector4 { x: r[0] * escala, y: -r[1] * escala, z: -r[2] * escala, w };
        out[k] = ScePspFMatrix4 { x: c(b[0], 0.0), y: c(b[1], 0.0), z: c(b[2], 0.0), w: c(b[3], 1.0) };
    }
    if let (Some(p), Some(c)) = (padre_cab, cuello) {
        vivo.cabeza(&p, c);
    }
}

/// Pose de un objeto que anima con un movimiento sin comprimir `m` (las "animaciones del modelo" del partner de una
/// técnica, graficos/partner.rs; BtlObjAnim_PlayModel + BtlObjAnim_SamplePose + BtlObjPose_CalcMatrices): como
/// `huesos`, pero sin fundidos, sin capa ni pelo y con la traslación entera de la raíz (el objeto no pasa por
/// BtlObjAnim_ZeroRootAxes). `m` vacío o corto = pose de enlace. `mandibula`: giro x del nodo 0x31 (la cara del
/// partner, animacion/cara.rs), como en `huesos`.
pub fn huesos_modelo(nodos: &[Nodo], m: &[u8], f: f32, escala: f32, mandibula: Option<f32>,
                     out: &mut [ScePspFMatrix4]) {
    let valido = m.len() >= 6 + NODOS_ANIM * 2;
    let mut mundo = [[[0f32; 4]; 4]; MAX_NODOS];
    for (k, nd) in nodos.iter().enumerate().take(MAX_NODOS.min(out.len())) {
        let mut t = nd.reposo;
        let mut q = [0.0, 0.0, 0.0, 1.0];
        if valido && (nd.id as usize) < NODOS_ANIM {
            let off = u16le(m, 6 + nd.id as usize * 2) as usize * 4;
            if off != 0 && off + 4 <= m.len() {
                let (p, r) = muestrear(m, off, f, &mut Tramo::NO.clone());
                q = r;
                if let Some(p) = p {
                    t = p;
                }
            }
        }
        if let Some(x) = mandibula.filter(|_| nd.id == 0x31) {
            q = unsafe { [psp::math::sinf(x * 0.5), 0.0, 0.0, psp::math::cosf(x * 0.5)] };
        }
        let l = local(q, t);
        mundo[k] = if nd.padre >= 0 && (nd.padre as usize) < k { mul(&l, &mundo[nd.padre as usize]) } else { l };
        let mut b = mundo[k];
        let o = nd.origen;
        for j in 0..3 {
            b[3][j] = mundo[k][3][j] - (o[0] * mundo[k][0][j] + o[1] * mundo[k][1][j] + o[2] * mundo[k][2][j]);
        }
        let c = |r: [f32; 4], w: f32| ScePspFVector4 { x: r[0] * escala, y: -r[1] * escala, z: -r[2] * escala, w };
        out[k] = ScePspFMatrix4 { x: c(b[0], 0.0), y: c(b[1], 0.0), z: c(b[2], 0.0), w: c(b[3], 1.0) };
    }
}

/// Atributos (palabra baja, palabra alta) de los eventos de un movimiento sin comprimir `m` con fotograma en (f0, f1]
/// (como `atributos` / `atributos_alto`).
pub fn atributos_bytes(m: &[u8], f0: f32, f1: f32) -> (u32, u32) {
    if m.len() < 2 {
        return (0, 0);
    }
    let n = m[1] as usize;
    let ev = |k: usize| 0x94 + k * 0x10;
    let bajo = crate::linea_tiempo::atributos_entre((0..n).map(ev).filter(|&o| o + 0x10 <= m.len())
        .map(|o| (u32le(m, o), u16le(m, o + 8))), f0, f1);
    let alto = crate::linea_tiempo::atributos_entre((0..n).map(ev).filter(|&o| o + 0x10 <= m.len())
        .map(|o| (u32le(m, o + 4), u16le(m, o + 8))), f0, f1);
    (bajo, alto)
}
