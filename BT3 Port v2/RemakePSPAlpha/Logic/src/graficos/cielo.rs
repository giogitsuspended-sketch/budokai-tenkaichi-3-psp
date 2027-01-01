//! Cielo de los escenarios del juego: la cúpula (grupo de dibujo 0), el fondo lejano (grupo 1, montañas) y la franja
//! baja de la cúpula (el material del grupo 2 con la textura del cielo). Datos: assets/e<NN>_cielo.bin (mallas, "BT3C")
//! y assets/e<NN>_cielo_tex.bin (texturas, "BT3T"), de Scripts/extraccion/export_psp_cielo.py (formato en su cabecera).
//!
//! Como el juego (StgModel_Draw, src/battle/stgm_a.c): el cielo está quieto en el mundo (misma matriz de vista que el
//! escenario), se dibuja primero y sin escribir profundidad (Dma_AddZbuf(0xE0, 1)), con mezcla normal por alfa
//! (ALPHA_1 0x44), prueba de alfa >= 1 (TEST_1 0x5001B), filtro bilineal (TEX1 0x60) y textura repetida (CLAMP 0).
//!
//! Diferencias con el juego (por la PSP):
//! - La cúpula mide ~3200 unidades del port y el plano lejano del port está en 200: se acerca al ojo con una escala
//!   uniforme en espacio de vista (`k`, metida en la matriz de vista), que no cambia lo que se ve en pantalla.
//! - El GE no recorta los triángulos que cruzan el plano cercano (desaparecen enteros) ni admite vértices muy fuera de
//!   la pantalla. Versión 3 del BT3C (la normal): el exportador subdivide los triángulos hasta que ningún lado pasa de
//!   20° (visto desde el centro), así los que el GE pierde quedan siempre fuera de la pantalla, y el GE dibuja la malla
//!   tal cual está en memoria: la CPU no toca vértices (~30 µs por cuadro en vez de ~2 ms). Versiones 1 y 2, o
//!   "Dibujo del cielo: CPU" en el menú: cada vértice a espacio de vista en la CPU y recorte contra el plano cercano y
//!   una banda de guarda (4 veces la pantalla); u, v y color se interpolan exactos.
//! - Sin profundidad no hay orden entre las piezas: se dibujan en el orden cúpula, franja (también en la cúpula, más
//!   lejos que las montañas) y montañas. En el juego la franja va en el grupo 2 con prueba de profundidad: el
//!   resultado es el mismo porque las montañas quedan delante de ella.
//! - La textura del cielo mide 1024 de ancho y la PSP admite 512: el exportador la parte en dos mitades (entradas 0 y
//!   1 del BT3T; la 1 usa la paleta de la 0) y corta los triángulos por la costura.
//!
//! Nubes (BT3C versión 2, grupo 3): la capa EftStageScroll (src/battle/eft_b.c) que el juego dibuja entre el grupo 0
//! y el 1. Su malla va en las mismas coordenadas que la cúpula (matriz identidad en el juego = mundo) y sus UV se
//! escalan × tamaño y se desplazan cada paso de juego (`paso`); aquí lo hace el GE con sceGuTexScale/TexOffset.
//! Sin prueba de alfa (TEST_1 0x50000), con mezcla y sin escribir profundidad, como en EftStageScroll_Draw.

use core::ffi::c_void;
use psp::sys::{self, GuPrimitive, GuState, IoOpenFlags, ScePspFMatrix4, VertexType};

use crate::texpack::{self, Paquete};
use crate::reserva_esc::{medida, tam_archivo, tomar_en, Trozo};
use crate::Stats;

/// Cielos disponibles: (nombre en el menú, escenario del juego). El 0 es "Wasteland - Noon" (kStageNames,
/// port/vita/vita_namefont.c), el Yermo a mediodía.
pub const CIELOS_RESPALDO: [(&str, u8); 1] = [("Yermo (mediodia)", 0)];

static mut CIELOS_IX: [(&str, u8); crate::indices::MAX_ESC] = [("", 0); crate::indices::MAX_ESC];
static mut NCIELOS: usize = 0;

/// Cielos elegibles: los escenarios del índice con cielo (bit0 de assets/escenarios.bin) o, sin índice, el
/// respaldo. Llamar después de `escenario::cargar_indice`.
pub unsafe fn cargar_indice() {
    unsafe {
        let l = &mut *(&raw mut CIELOS_IX);
        let mut n = 0;
        let mut i = 0;
        while let Some(e) = crate::escenario::entrada(i) {
            if e.banderas & 1 != 0 && n < l.len() {
                l[n] = (crate::escenario::escenarios()[i].0, e.esc);
                n += 1;
            }
            i += 1;
        }
        NCIELOS = n;
    }
}

pub fn cielos() -> &'static [(&'static str, u8)] {
    unsafe { if NCIELOS > 0 { &(&*(&raw const CIELOS_IX))[..NCIELOS] } else { &CIELOS_RESPALDO } }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
struct V {
    u: f32,
    v: f32,
    color: u32,
    x: f32,
    y: f32,
    z: f32,
}

const V0: V = V { u: 0.0, v: 0.0, color: 0, x: 0.0, y: 0.0, z: 0.0 };

/// Mallas (e00_cielo.bin: 85760 bytes, versión 3) y texturas (e00_cielo_tex.bin: 461904 bytes). Con la versión 3 el
/// GE lee los vértices directamente de MALLAS.
static mut MALLAS: Trozo = Trozo::VACIO;
static mut TEXTURAS: Trozo = Trozo::VACIO;
/// Lote de la capa de nubes que se desplaza en el BT3C (no es un grupo del modelo del escenario).
const GRUPO_NUBES: u8 = 3;
/// Vértices de este cuadro ya en espacio de vista y recortados (el GE los lee mientras la CPU arma el cuadro siguiente).
const MAX_SALIDA: usize = 6144;
/// Dos copias, una por paridad de cuadro (crate::par): el GE dibuja el cuadro anterior mientras la CPU arma este. Solo hacen
/// falta con el cielo recortado en la CPU: su memoria (288 KB) se pide al elegirlo (`pedir_cpu`); nulo = no la hay.
static mut SALIDA: *mut [[V; MAX_SALIDA]; 2] = core::ptr::null_mut();
static mut UID_SALIDA: i32 = -1;
/// Lo último pedido a `pedir_cpu` (aunque no hubiera memoria: no se insiste en cada cuadro).
static mut CPU_PEDIDA: bool = false;

/// ¿Hay que llamar a `pedir_cpu` porque ha cambiado quién recorta el cielo?
#[inline]
pub fn cambia_cpu(si: bool) -> bool {
    unsafe { CPU_PEDIDA != si }
}

/// Pide (o devuelve) la memoria del recorte en la CPU. El GE tiene que estar parado (main.rs, esperar_ge): puede estar leyéndola.
/// Falso si no la hay: el cielo lo dibuja el GE.
pub unsafe fn pedir_cpu(si: bool) -> bool {
    unsafe {
        CPU_PEDIDA = si;
        if si && SALIDA.is_null() {
            let uid = sys::sceKernelAllocPartitionMemory(sys::SceSysMemPartitionId::SceKernelPrimaryUserPartition,
                b"cielo_cpu\0".as_ptr(), sys::SceSysMemBlockTypes::Low,
                (core::mem::size_of::<[[V; MAX_SALIDA]; 2]>() + 64) as u32, core::ptr::null_mut());
            if uid.0 < 0 {
                return false;
            }
            UID_SALIDA = uid.0;
            SALIDA = ((sys::sceKernelGetBlockHeadAddr(uid) as usize + 63) & !63) as *mut _;
        } else if !si && !SALIDA.is_null() && sys::sceKernelFreePartitionMemory(sys::SceUid(UID_SALIDA)) >= 0 {
            (SALIDA, UID_SALIDA) = (core::ptr::null_mut(), -1);
        }
        true
    }
}

const MAX_LOTES: usize = 16;
/// Metros. El exportador parte los triángulos hasta que ningún lado pasa de 20° visto desde el centro del mapa, y eso solo vale para lo que está lejos: las
/// nubes de la Hyperbolic Time Chamber van 10 m por debajo del suelo, que es transparente, y el GE descartaba enteras las que cruzaban el plano cercano o se
/// salían de su banda de guarda. Las más bajas de los demás escenarios están a 127 m.
const BAJO: f32 = 60.0;

#[derive(Clone, Copy)]
struct Lote {
    grupo: u8,
    entrada: u8,
    n: usize,
    off: usize,
    /// Sus cubos (CUBOS[c0..c0 + nc]); nc = 0: se dibuja entero.
    c0: usize,
    nc: usize,
    /// Pasa a menos de `BAJO` del centro del mapa: el GE no puede con él (`recortar_bajo`).
    bajo: bool,
    /// Todos sus vértices y los colores de su paleta con alfa 255: la mezcla y la prueba de alfa no cambian nada.
    opaco: bool,
}

/// Cubos del cielo (no es del juego): al cargar, los triángulos de la cúpula, la franja y las nubes se reordenan por
/// la dirección de su centro vista desde el centro de la cúpula (NA sectores de rumbo x NE bandas de altura) y cada
/// cubo se dibuja solo si su esfera toca la pirámide de la vista. Sin profundidad, el orden solo importa entre
/// triángulos que se tapan, y una misma capa (la cúpula, la franja o las nubes) no se tapa a sí misma. Las montañas
/// (grupo 1) sí se tapan entre ellas: van enteras y en su orden.
const NA: usize = 12;
const NE: usize = 6;
/// Para 7 lotes fuera del grupo 1 (e05, el que más tiene): 504. Uno que no quepa se dibuja entero (`ordenar`).
const MAX_CUBOS: usize = 7 * NA * NE;

#[derive(Clone, Copy)]
struct Cubo {
    c: [f32; 3],
    r: f32,
    /// desplazamiento en MALLAS (bytes) y vértices
    off: usize,
    n: usize,
}

static mut CUBOS: [Cubo; MAX_CUBOS] = [Cubo { c: [0.0; 3], r: 0.0, off: 0, n: 0 }; MAX_CUBOS];

/// Margen de la pirámide de recorte sobre los bordes de la pantalla (como escenario.rs).
const MARGEN_CULL: f32 = 1.05;

/// Cubo (banda de altura x NA + sector) de la dirección `c` desde el centro de la cúpula. El rumbo va por un
/// pseudoángulo (z / (|x| + |z|), creciente con el ángulo, sin atan2).
fn cubo_de(c: [f32; 3]) -> usize {
    let l = crate::sqrt(c[0] * c[0] + c[1] * c[1] + c[2] * c[2]);
    if !(l > 0.0) {
        return 0;
    }
    let ke = (((c[1] / l + 1.0) * 0.5 * NE as f32) as usize).min(NE - 1);
    let s = c[0].abs() + c[2].abs();
    let p = if s > 0.0 { c[2] / s } else { 0.0 };
    let a = if c[0] >= 0.0 { 1.0 - p } else { 3.0 + p }; // 0..4
    let ka = ((a * (NA as f32 / 4.0)) as usize).min(NA - 1);
    ke * NA + ka
}

/// Reordena por cubos los triángulos del lote `l` (en MALLAS) y llena sus cubos desde CUBOS[*nc]. Quita los
/// triángulos de las nubes con los tres alfas a 0 (con la mezcla no cambian nada). Usa de paso la SALIDA[0] de escenario.rs
/// (al cargar, con el GE parado). Si no cabe, deja el lote como está (entero, sin cubos).
unsafe fn ordenar(buf: &mut [u8], l: &mut Lote, nc: &mut usize) {
    unsafe {
        const _: () = assert!(core::mem::size_of::<V>() == core::mem::size_of::<crate::escenario::V>()
            && core::mem::align_of::<V>() <= core::mem::align_of::<crate::escenario::V>());
        let tmp = crate::escenario::salida_prestada();
        let tmp = core::slice::from_raw_parts_mut(tmp.as_mut_ptr() as *mut V, tmp.len());
        if l.n > tmp.len() || *nc + NA * NE > MAX_CUBOS {
            return;
        }
        let vs = core::slice::from_raw_parts_mut(buf.as_mut_ptr().add(l.off) as *mut V, l.n);
        let centro = |t: &[V]| [(t[0].x + t[1].x + t[2].x) / 3.0, (t[0].y + t[1].y + t[2].y) / 3.0, (t[0].z + t[1].z + t[2].z) / 3.0];
        let quitar = |t: &[V]| l.grupo == GRUPO_NUBES && t.iter().all(|v| v.color >> 24 == 0);
        let mut cuenta = [0usize; NA * NE + 1];
        for t in vs.chunks_exact(3) {
            if !quitar(t) {
                cuenta[cubo_de(centro(t)) + 1] += 3;
            }
        }
        for k in 0..NA * NE {
            cuenta[k + 1] += cuenta[k];
        }
        let total = cuenta[NA * NE];
        let mut pos = cuenta;
        for t in vs.chunks_exact(3) {
            if !quitar(t) {
                let k = cubo_de(centro(t));
                tmp[pos[k]..pos[k] + 3].copy_from_slice(t);
                pos[k] += 3;
            }
        }
        vs[..total].copy_from_slice(&tmp[..total]);
        l.n = total;
        l.c0 = *nc;
        for k in 0..NA * NE {
            let (a, b) = (cuenta[k], cuenta[k + 1]);
            if a == b {
                continue;
            }
            let mut lo = [f32::MAX; 3];
            let mut hi = [f32::MIN; 3];
            for v in &vs[a..b] {
                for (i, x) in [v.x, v.y, v.z].into_iter().enumerate() {
                    lo[i] = lo[i].min(x);
                    hi[i] = hi[i].max(x);
                }
            }
            let c = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5, (lo[2] + hi[2]) * 0.5];
            let mut r2 = 0.0f32;
            for v in &vs[a..b] {
                let (dx, dy, dz) = (v.x - c[0], v.y - c[1], v.z - c[2]);
                r2 = r2.max(dx * dx + dy * dy + dz * dz);
            }
            (*(&raw mut CUBOS))[*nc] = Cubo { c, r: crate::sqrt(r2) * 1.001 + 0.01, off: l.off + a * 24, n: b - a };
            *nc += 1;
        }
        l.nc = *nc - l.c0;
    }
}

/// Un tramo de dibujo: vértices contiguos de un lote.
#[derive(Clone, Copy)]
struct Tramo {
    vs: *const V,
    n: usize,
    entrada: u8,
    grupo: u8,
    opaco: bool,
}

const MAX_TRAMOS: usize = 64;

/// La capa de nubes que se desplaza (EftStageScroll, src/battle/eft_b.c): sus UV se dibujan × `tam` más `off`
/// (EftMesh_SetUvScale / SetUvOfs), y `off` avanza `dir × vel` en cada actualización de 30 Hz.
struct Nubes {
    tam: f32,
    vel: f32,
    dir: [f32; 2],
    off: [f32; 2],
}

pub struct Cielo {
    tex: Paquete,
    lotes: [Lote; MAX_LOTES],
    nl: usize,
    /// Escala uniforme hacia el ojo: lleva el vértice más lejano a ~150 (dentro del plano lejano, 200).
    k: f32,
    nubes: Option<Nubes>,
    /// BT3C versión 3: ningún lado de triángulo pasa de 20° (subdividir de export_psp_cielo.py) y el GE puede
    /// dibujarlo sin recorte en la CPU.
    subdividido: bool,
}

/// Número al azar en 0..1 (para el ángulo de las nubes cuando el escenario lo pide al azar: EFTB_RAND01). El juego
/// usa su generador; aquí basta el reloj del sistema, que cambia en cada carga.
fn azar01() -> f32 {
    let t = unsafe { sys::sceKernelGetSystemTimeLow() };
    let x = t.wrapping_mul(1_103_515_245).wrapping_add(12345);
    ((x >> 8) & 0xffff) as f32 / 65536.0
}

fn rd32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

unsafe fn leer(ruta: &[u8], buf: &mut [u8]) -> usize {
    unsafe {
        let fd = crate::mods::abrir(ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return 0;
        }
        let n = sys::sceIoRead(fd, buf.as_mut_ptr() as *mut c_void, buf.len() as u32);
        sys::sceIoClose(fd);
        n.max(0) as usize
    }
}

/// Ruta "assets/e<NN><resto>" terminada en 0.
fn ruta(out: &mut [u8; 40], esc: u8, resto: &[u8]) {
    let ini = b"assets/e";
    let mut n = 0;
    for &b in ini.iter().chain([b'0' + esc / 10, b'0' + esc % 10].iter()).chain(resto.iter()) {
        out[n] = b;
        n += 1;
    }
    out[n] = 0;
}

/// Bytes de los trozos del cielo (texturas, mallas) en la reserva del escenario: el archivo + 16.
unsafe fn tamanos(esc: u8) -> (usize, usize) {
    unsafe {
        let mut r = [0u8; 40];
        ruta(&mut r, esc, b"_cielo_tex.bin");
        let t = tam_archivo(&r) + 16;
        ruta(&mut r, esc, b"_cielo.bin");
        (t, tam_archivo(&r) + 16)
    }
}

/// Lo que pide el cielo de `esc` a reserva_esc::reservar.
pub unsafe fn bytes(esc: u8) -> usize {
    unsafe {
        let (t, m) = tamanos(esc);
        medida(t) + medida(m)
    }
}

/// Suelta los trozos de la reserva: antes de `reserva_esc::liberar`, para que nada apunte a memoria liberada.
pub unsafe fn vaciar() {
    unsafe {
        *(&raw mut MALLAS) = Trozo::VACIO;
        *(&raw mut TEXTURAS) = Trozo::VACIO;
    }
}

/// Carga el cielo del escenario `esc`. None si faltan los archivos o no son válidos (se comprueba que cada lote y
/// cada entrada de textura caben en lo leído).
pub unsafe fn cargar(esc: u8) -> Option<Cielo> {
    unsafe {
        let mut r = [0u8; 40];
        // trozos de la reserva del escenario (reserva_esc), que quien llama pidió antes con `bytes`
        let (t, m) = tamanos(esc);
        if !(tomar_en(crate::reserva_esc::Parte::Fijo, &raw mut TEXTURAS, t) && tomar_en(crate::reserva_esc::Parte::Fijo, &raw mut MALLAS, m)) {
            return None;
        }
        ruta(&mut r, esc, b"_cielo_tex.bin");
        let tex = texpack::cargar(&r, crate::reserva_esc::ver(&raw const TEXTURAS))?;
        ruta(&mut r, esc, b"_cielo.bin");
        let buf = crate::reserva_esc::ver(&raw const MALLAS);
        let len = leer(&r, buf);
        let version = if len >= 16 { rd32(buf, 4) } else { 0 };
        if len < 16 || &buf[0..4] != b"BT3C" || !(1..=3).contains(&version) {
            return None;
        }
        // versión 2 y 3: parámetros de la capa de nubes (EftStageScroll_Load: tamaño, sin uso, velocidad, ángulo)
        let prm = if version >= 2 { rd32(buf, 12) as usize } else { 0 };
        let nubes = if prm != 0 && prm % 4 == 0 && prm + 16 <= len {
            let tam = rd32(buf, prm) as i32 as f32;
            let vel = rd32(buf, prm + 8) as i32 as f32 * 0.00001 * tam;
            let ang = rd32(buf, prm + 12) as i32 as f32;
            // ángulo < 0: al azar (EFTB_RAND01() × 360); EftMath_WrapAngle no cambia el seno ni el coseno
            let grados = if ang < 0.0 { azar01() * 360.0 } else { ang };
            let a = grados * core::f32::consts::PI / 180.0;
            let (s, c) = (psp::math::sinf(a), psp::math::cosf(a));
            Some(Nubes { tam, vel, dir: [c, s], off: [0.0, 0.0] })
        } else {
            None
        };
        let nl = rd32(buf, 8) as usize;
        if nl > MAX_LOTES || 16 + nl * 16 > len {
            return None;
        }
        let mut lotes = [Lote { grupo: 0, entrada: 0, n: 0, off: 0, c0: 0, nc: 0, bajo: false, opaco: false }; MAX_LOTES];
        let mut rmax = 1.0f32;
        for i in 0..nl {
            let o = 16 + i * 16;
            let mut l = Lote { grupo: buf[o], entrada: buf[o + 1], n: rd32(buf, o + 4) as usize, off: rd32(buf, o + 8) as usize,
                               c0: 0, nc: 0, bajo: false, opaco: false };
            if l.n % 3 != 0 || l.off % 4 != 0 || l.off + l.n * 24 > len || tex.entrada(l.entrada as usize).is_none() {
                return None;
            }
            let vs = core::slice::from_raw_parts(buf.as_ptr().add(l.off) as *const V, l.n);
            for v in vs {
                if !(v.x.is_finite() && v.y.is_finite() && v.z.is_finite()) {
                    return None;
                }
                let d = crate::sqrt(v.x * v.x + v.y * v.y + v.z * v.z);
                if d > rmax {
                    rmax = d;
                }
                l.bajo |= d < BAJO;
            }
            // la segunda mitad de la textura partida no lleva paleta: la de la entrada 0 (como en dibujar_tramos)
            let pal = match tex.entrada(l.entrada as usize) {
                Some(x) if x.colores != 0 => l.entrada as usize,
                _ => 0,
            };
            l.opaco = vs.iter().all(|v| v.color >> 24 == 0xff) && tex.paleta_opaca(pal);
            lotes[i] = l;
        }
        // versión 3 (el GE dibuja tal cual): cubos para no mandar lo que cae fuera de la vista
        if version >= 3 {
            let mut nc = 0;
            for l in lotes[..nl].iter_mut().filter(|l| l.grupo != 1) {
                ordenar(buf, l, &mut nc);
            }
        }
        // el GE lee MALLAS por DMA: lo leído no puede quedarse solo en la caché de datos
        sys::sceKernelDcacheWritebackRange(buf.as_ptr() as *const c_void, len as u32);
        Some(Cielo { tex, lotes, nl, k: 150.0 / (rmax + 50.0), nubes, subdividido: version >= 3 })
    }
}

// ---- recorte en espacio de vista (la cámara mira hacia -z)

/// Proyección del port (main.rs: sceGumPerspective(55, 16/9, ...)): f = 1 / tan(27.5°), fx = f / aspecto.
const F_Y: f32 = 1.920_982_1;
const F_X: f32 = F_Y * 9.0 / 16.0;
/// Banda de guarda: hasta 4 veces la pantalla a cada lado (el GE admite ~8,5 en horizontal).
const GUARDA: f32 = 4.0;
/// Algo más allá del plano cercano del port (0.2).
const CERCA: f32 = 0.25;

/// Distancia con signo al plano p (>= 0: dentro).
#[inline]
fn dist(p: usize, v: &V) -> f32 {
    let w = -v.z;
    match p {
        0 => w - CERCA,
        1 => GUARDA * w - v.x * F_X,
        2 => GUARDA * w + v.x * F_X,
        3 => GUARDA * w - v.y * F_Y,
        _ => GUARDA * w + v.y * F_Y,
    }
}

fn mezcla(a: &V, b: &V, t: f32) -> V {
    let c = |s: u32| {
        let (x, y) = (((a.color >> s) & 0xff) as f32, ((b.color >> s) & 0xff) as f32);
        ((x + (y - x) * t + 0.5) as u32).min(255) << s
    };
    V {
        u: a.u + (b.u - a.u) * t,
        v: a.v + (b.v - a.v) * t,
        color: c(0) | c(8) | c(16) | c(24),
        x: a.x + (b.x - a.x) * t,
        y: a.y + (b.y - a.y) * t,
        z: a.z + (b.z - a.z) * t,
    }
}

/// Vértices que junta `recortar_bajo` antes de pasarlos a la lista del GE: un tramo por cada tanda.
const TANDA: usize = 144;

/// Un cubo de un lote que pasa cerca de la cámara (`Lote::bajo`) y que el GE no puede dibujar tal cual: lo que se ve de cada triángulo, recortado si cruza el
/// plano cercano o la banda de guarda, en coordenadas del mundo. `m`: la vista; `k`: la escala hacia el ojo. Devuelve los tramos usados.
unsafe fn recortar_bajo(m: &ScePspFMatrix4, k: f32, vs: &[V], modelo: Tramo, tramos: &mut [Tramo; MAX_TRAMOS], mut nt: usize) -> usize {
    use crate::escenario::{recortar as recorta, GUARDA as BANDA, P, V as Ve, V0 as V0E};
    unsafe {
        let mut junta = [V0E; TANDA];
        let mut n = 0;
        let cerca = crate::profundidad::recorte();
        let mut suelta = |junta: &[Ve; TANDA], n: &mut usize, nt: &mut usize| {
            if *n > 0 && *nt < MAX_TRAMOS {
                let p = sys::sceGuGetMemory((*n * core::mem::size_of::<V>()) as i32) as *mut Ve;
                if !p.is_null() {
                    core::ptr::copy_nonoverlapping(junta.as_ptr(), p, *n);
                    tramos[*nt] = Tramo { vs: p as *const V, n: *n, ..modelo };
                    *nt += 1;
                }
            }
            *n = 0;
        };
        for t in vs.chunks_exact(3) {
            let mut vis = [[0.0f32; 3]; 3];
            // fuera de la pantalla (todos del mismo lado) y planos que hay que recortar (los de escenario::recortar)
            let (mut fuera, mut planos) = (0x1fu8, 0u8);
            for (v, q) in t.iter().zip(vis.iter_mut()) {
                let x = (m.x.x * v.x + m.y.x * v.y + m.z.x * v.z + m.w.x) * k;
                let y = (m.x.y * v.x + m.y.y * v.y + m.z.y * v.z + m.w.y) * k;
                let z = (m.x.z * v.x + m.y.z * v.y + m.z.z * v.z + m.w.z) * k;
                *q = [x, y, z];
                let (w, gx, gy) = (-z, x * F_X, y * F_Y);
                let (s, g) = (w * MARGEN_CULL, w * BANDA);
                fuera &= (w < 0.0) as u8 | ((gx > s) as u8) << 1 | ((-gx > s) as u8) << 2 | ((gy > s) as u8) << 3 | ((-gy > s) as u8) << 4;
                planos |= (w < cerca) as u8 | ((gx > g) as u8) << 1 | ((-gx > g) as u8) << 2 | ((gy > g) as u8) << 3 | ((-gy > g) as u8) << 4;
            }
            if fuera != 0 {
                continue;
            }
            // un triángulo recortado por cinco planos: seis como mucho
            if n + 18 > TANDA {
                suelta(&junta, &mut n, &mut nt);
            }
            let ve = |v: &V| Ve { u: v.u, v: v.v, color: v.color, x: v.x, y: v.y, z: v.z };
            if planos == 0 {
                for v in t {
                    junta[n] = ve(v);
                    n += 1;
                }
            } else {
                n = recorta(core::array::from_fn(|i| P { vis: vis[i], v: ve(&t[i]) }), planos, &mut junta, n);
            }
        }
        suelta(&junta, &mut n, &mut nt);
        nt
    }
}

/// Recorta el triángulo contra los 5 planos y lo añade a `out` como abanico. Devuelve los vértices añadidos.
fn recortar(tri: [V; 3], out: &mut [V], mut n: usize) -> usize {
    // aceptado o descartado entero (lo habitual)
    let mut fuera_todos = false;
    let mut dentro_todos = true;
    for p in 0..5 {
        let (a, b, c) = (dist(p, &tri[0]), dist(p, &tri[1]), dist(p, &tri[2]));
        if a < 0.0 && b < 0.0 && c < 0.0 {
            fuera_todos = true;
            break;
        }
        if a < 0.0 || b < 0.0 || c < 0.0 {
            dentro_todos = false;
        }
    }
    if fuera_todos {
        return n;
    }
    if dentro_todos {
        if n + 3 <= out.len() {
            out[n..n + 3].copy_from_slice(&tri);
            n += 3;
        }
        return n;
    }
    let mut a = [V0; 9];
    let mut b = [V0; 9];
    a[..3].copy_from_slice(&tri);
    let mut na = 3;
    for p in 0..5 {
        let mut nb = 0;
        for i in 0..na {
            let (s, e) = (&a[i], &a[(i + 1) % na]);
            let (ds, de) = (dist(p, s), dist(p, e));
            if ds >= 0.0 {
                b[nb] = *s;
                nb += 1;
            }
            if (ds >= 0.0) != (de >= 0.0) && nb < 9 {
                b[nb] = mezcla(s, e, ds / (ds - de));
                nb += 1;
            }
        }
        if nb < 3 {
            return n;
        }
        a = b;
        na = nb.min(9);
    }
    for i in 1..na - 1 {
        if n + 3 > out.len() {
            break;
        }
        out[n] = a[0];
        out[n + 1] = a[i];
        out[n + 2] = a[i + 1];
        n += 3;
    }
    n
}

impl Cielo {
    /// Un paso de juego (30 por segundo) de la capa de nubes. EftStageScroll_Update (src/battle/eft_b.c):
    /// off += dir × vel en cada eje y, al pasar de ±tam, vuelve una vuelta (la textura se repite).
    pub fn paso(&mut self) {
        if let Some(nb) = self.nubes.as_mut() {
            for i in 0..2 {
                nb.off[i] += nb.dir[i] * nb.vel;
                if nb.off[i] > nb.tam {
                    nb.off[i] -= nb.tam;
                } else if nb.off[i] < -nb.tam {
                    nb.off[i] += nb.tam;
                }
            }
        }
    }

    /// ¿El archivo (versión 1 o 2) necesita el recorte en la CPU?
    pub fn pide_cpu(&self) -> bool {
        !self.subdividido
    }

    /// Dibuja el cielo con la vista `vista` (la misma del escenario). Va antes que el mapa: no escribe profundidad.
    /// `montanas`: también el fondo lejano (grupo 1). `cpu`: recortar en la CPU aunque el archivo venga subdividido
    /// (para comparar; con un archivo de versión 1 o 2 siempre se recorta en la CPU, `pide_cpu`); sin su memoria (`pedir_cpu`),
    /// el GE. `encuadre`: desplazamiento de la
    /// imagen tras la proyección (main.rs, ENCUADRE_X en el menú; 0 en batalla), para el recorte por cubos.
    #[inline(never)]
    pub unsafe fn dibujar(&self, vista: &ScePspFMatrix4, encuadre: f32, montanas: bool, cpu: bool, st: &mut Stats) {
        unsafe {
            let mallas = crate::reserva_esc::ver(&raw const MALLAS);
            let k = self.k;
            let mut tramos = [Tramo { vs: core::ptr::null(), n: 0, entrada: 0, grupo: 0, opaco: false }; MAX_TRAMOS];
            let mut nt = 0;
            // orden del juego: cúpula, nubes (EftStageScroll_Draw), montañas y la franja (estas dos con profundidad:
            // la franja queda detrás de las montañas). Sin profundidad, la franja va antes que las montañas.
            let orden = [0u8, GRUPO_NUBES, 2, 1];
            let por_ge = self.subdividido && !cpu || SALIDA.is_null();
            // matriz de vista que carga el GE: la del escenario × k (la escala hacia el ojo, en espacio de vista:
            // multiplicar x, y, z de la vista no cambia la proyección) o, si la CPU ya lo hizo, la identidad
            let mut vista_ge: ScePspFMatrix4 = core::mem::zeroed();
            if por_ge {
                // malla subdividida (versión 3): el GE transforma los vértices tal cual están en memoria; los
                // triángulos que pierde (detrás del plano cercano o fuera de la banda de guarda) quedan fuera de la
                // pantalla. La CPU no toca ningún vértice.
                vista_ge = *vista;
                for c in [&mut vista_ge.x, &mut vista_ge.y, &mut vista_ge.z, &mut vista_ge.w] {
                    c.x *= k;
                    c.y *= k;
                    c.z *= k;
                }
                // pirámide de la vista (como escenario.rs, Piramide): cada plano pasa por el ojo; la escala k no la cambia
                let (k_der, k_izq) = (MARGEN_CULL * (1.0 - encuadre), MARGEN_CULL * (1.0 + encuadre));
                let inv_der = 1.0 / crate::sqrt(F_X * F_X + k_der * k_der);
                let inv_izq = 1.0 / crate::sqrt(F_X * F_X + k_izq * k_izq);
                let inv_y = 1.0 / crate::sqrt(F_Y * F_Y + MARGEN_CULL * MARGEN_CULL);
                let m = vista;
                let cubos = &(*(&raw const CUBOS));
                for grupo in orden {
                    if grupo == 1 && !montanas {
                        continue;
                    }
                    for l in self.lotes[..self.nl].iter().filter(|l| l.grupo == grupo) {
                        let base = mallas.as_ptr();
                        let nuevo = Tramo { vs: base.add(l.off) as *const V, n: l.n, entrada: l.entrada, grupo, opaco: l.opaco };
                        if l.nc == 0 {
                            if l.n > 0 && nt < MAX_TRAMOS {
                                tramos[nt] = nuevo;
                                nt += 1;
                            }
                            continue;
                        }
                        // el primer tramo de este lote (los anteriores son de otros lotes)
                        let ini = nt;
                        for cb in &cubos[l.c0..l.c0 + l.nc] {
                            let (x, y, z) = (cb.c[0], cb.c[1], cb.c[2]);
                            let px = m.x.x * x + m.y.x * y + m.z.x * z + m.w.x;
                            let py = m.x.y * x + m.y.y * y + m.z.y * z + m.w.y;
                            let w = -(m.x.z * x + m.y.z * y + m.z.z * z + m.w.z);
                            let fuera = w + cb.r < 0.0
                                || (F_X * px - k_der * w) * inv_der > cb.r
                                || (-F_X * px - k_izq * w) * inv_izq > cb.r
                                || (F_Y * py.abs() - MARGEN_CULL * w) * inv_y > cb.r;
                            if fuera {
                                continue;
                            }
                            let vs = base.add(cb.off) as *const V;
                            // entero entre el plano cercano y la banda de guarda, el GE puede con él
                            let banda = crate::escenario::GUARDA;
                            if l.bajo && ((w - cb.r) * k < crate::profundidad::recorte() || banda * w - F_X * px.abs() < 6.0966 * cb.r
                                || banda * w - F_Y * py.abs() < 6.3001 * cb.r) {
                                nt = recortar_bajo(vista, k, core::slice::from_raw_parts(vs, cb.n), nuevo, &mut tramos, nt);
                                continue;
                            }
                            if nt > ini {
                                let t = &mut tramos[nt - 1];
                                // contiguo al anterior, o no quedan tramos: se alarga (dibuja también lo de en medio)
                                if t.vs.add(t.n) == vs || nt == MAX_TRAMOS && !l.bajo {
                                    t.n = (vs.offset_from(t.vs) as usize) + cb.n;
                                    continue;
                                }
                            }
                            if nt < MAX_TRAMOS {
                                tramos[nt] = Tramo { vs, n: cb.n, ..nuevo };
                                nt += 1;
                            }
                        }
                    }
                }
            } else {
                vista_ge.x.x = 1.0;
                vista_ge.y.y = 1.0;
                vista_ge.z.z = 1.0;
                vista_ge.w.w = 1.0;
                nt = self.recortar_en_cpu(vista, montanas, &orden, &mut tramos);
            }
            if nt == 0 {
                return;
            }

            sys::sceGumMatrixMode(sys::MatrixMode::View);
            sys::sceGumPushMatrix();
            sys::sceGumLoadMatrix(&vista_ge);
            sys::sceGumMatrixMode(sys::MatrixMode::Model);
            sys::sceGumPushMatrix();
            sys::sceGumLoadIdentity();
            self.dibujar_tramos(&tramos[..nt], st);
            sys::sceGumMatrixMode(sys::MatrixMode::Model);
            sys::sceGumPopMatrix();
            sys::sceGumMatrixMode(sys::MatrixMode::View);
            sys::sceGumPopMatrix();
            sys::sceGumMatrixMode(sys::MatrixMode::Model);
        }
    }

    /// El camino anterior (versiones 1 y 2): cada vértice a espacio de vista y × k en la CPU, y recorte contra el
    /// plano cercano y la banda de guarda. Deja los trozos en SALIDA y devuelve cuántos tramos llenó.
    unsafe fn recortar_en_cpu(&self, vista: &ScePspFMatrix4, montanas: bool, orden: &[u8; 4],
                              tramos: &mut [Tramo; MAX_TRAMOS]) -> usize {
        unsafe {
            let mallas = crate::reserva_esc::ver(&raw const MALLAS);
            let salida = &mut (*SALIDA)[crate::par()];
            let m = vista;
            let k = self.k;
            let mut n = 0usize;
            let mut nt = 0;
            for &grupo in orden {
                if grupo == 1 && !montanas {
                    continue;
                }
                for l in self.lotes[..self.nl].iter().filter(|l| l.grupo == grupo) {
                    let vs = core::slice::from_raw_parts(mallas.as_ptr().add(l.off) as *const V, l.n);
                    let ini = n;
                    for t in vs.chunks_exact(3) {
                        let mut tri = [V0; 3];
                        for (j, p) in t.iter().enumerate() {
                            // vista (por columnas, como sceGumLoadMatrix) y la escala hacia el ojo
                            tri[j] = V {
                                u: p.u,
                                v: p.v,
                                color: p.color,
                                x: (m.x.x * p.x + m.y.x * p.y + m.z.x * p.z + m.w.x) * k,
                                y: (m.x.y * p.x + m.y.y * p.y + m.z.y * p.z + m.w.y) * k,
                                z: (m.x.z * p.x + m.y.z * p.y + m.z.z * p.z + m.w.z) * k,
                            };
                        }
                        n = recortar(tri, salida, n);
                    }
                    if n > ini && nt < MAX_TRAMOS {
                        tramos[nt] = Tramo { vs: salida.as_ptr().add(ini), n: n - ini, entrada: l.entrada, grupo, opaco: l.opaco };
                        nt += 1;
                    }
                }
            }
            sys::sceKernelDcacheWritebackRange(salida.as_ptr() as *const c_void, (n * core::mem::size_of::<V>()) as u32);
            nt
        }
    }

    /// Estado de dibujo (StgModel_SetDrawEnv y EftStageScroll_Draw) y una llamada por tramo.
    unsafe fn dibujar_tramos(&self, tramos: &[Tramo], st: &mut Stats) {
        unsafe {
            sys::sceGuDisable(GuState::DepthTest);
            sys::sceGuDepthMask(1);
            sys::sceGuDisable(GuState::Lighting);
            sys::sceGuEnable(GuState::Texture2D);
            sys::sceGuEnable(GuState::Blend);
            sys::sceGuBlendFunc(sys::BlendOp::Add, sys::BlendFactor::SrcAlpha, sys::BlendFactor::OneMinusSrcAlpha, 0, 0);
            // TEST_1 0x5001B: alfa >= 1 de 128 (en la PSP, con el alfa x 2: > 1)
            sys::sceGuEnable(GuState::AlphaTest);
            sys::sceGuAlphaFunc(sys::AlphaFunc::Greater, 1, 0xff);
            sys::sceGuTexFunc(sys::TextureEffect::Modulate, sys::TextureColorComponent::Rgba);
            sys::sceGuTexFilter(sys::TextureFilter::Linear, sys::TextureFilter::Linear);
            sys::sceGuTexWrap(sys::GuTexWrapMode::Repeat, sys::GuTexWrapMode::Repeat);
            sys::sceGuTexScale(1.0, 1.0);
            sys::sceGuTexOffset(0.0, 0.0);
            // misma (entrada, paleta) que el tramo anterior: el GE ya la tiene puesta y no se vuelve a cargar ni a vaciar
            // la caché de texturas (optimización del port, Docs/port/RELLENO_PLAN.md)
            let mut tex_puesta = crate::estado_ge::Cache::nueva();
            for &Tramo { vs, n: cant, entrada: e, grupo, opaco } in tramos.iter() {
                // la segunda mitad de la textura partida no lleva paleta: la de la entrada 0
                let pal = match self.tex.entrada(e as usize) {
                    Some(x) if x.colores != 0 => e as usize,
                    _ => 0,
                };
                if tex_puesta.cambia((e as usize, pal, 0)) && !self.tex.usar(e as usize, pal) {
                    // no se cargó: el GE sigue con la anterior, así que la caché no puede darla por puesta
                    tex_puesta.olvidar();
                    continue;
                }
                match (grupo, self.nubes.as_ref()) {
                    (GRUPO_NUBES, Some(nb)) => {
                        // EftStageScroll_Draw: TEST_1 0x50000 (sin prueba de alfa), mezcla (DrawNow con abe 1),
                        // textura repetida (CLAMP 0) y UV × tamaño + desplazamiento (el GE hace lo mismo en el modo UV).
                        // Port: prueba de alfa > 0 en lugar de ninguna (Docs/port/RELLENO_PLAN.md): con la mezcla
                        // SrcAlpha / 1 - SrcAlpha un texel de alfa 0 no cambia el píxel (y el alfa de la pantalla no se
                        // escribe, PixelMask de main.rs), así que la imagen es la misma y el GE se ahorra esos píxeles
                        sys::sceGuEnable(GuState::AlphaTest);
                        sys::sceGuAlphaFunc(sys::AlphaFunc::Greater, 0, 0xff);
                        sys::sceGuTexScale(nb.tam, nb.tam);
                        sys::sceGuTexOffset(nb.off[0], nb.off[1]);
                    }
                    _ => {
                        sys::sceGuAlphaFunc(sys::AlphaFunc::Greater, 1, 0xff);
                        sys::sceGuTexScale(1.0, 1.0);
                        sys::sceGuTexOffset(0.0, 0.0);
                    }
                }
                // opaco (la cúpula y la franja): la mezcla y la prueba de alfa darían lo mismo; sin ellas el GE no
                // lee lo que ya hay en pantalla (casi toda la pantalla es cielo)
                if opaco {
                    sys::sceGuDisable(GuState::Blend);
                    sys::sceGuDisable(GuState::AlphaTest);
                } else {
                    sys::sceGuEnable(GuState::Blend);
                    sys::sceGuEnable(GuState::AlphaTest);
                }
                sys::sceGumDrawArray(GuPrimitive::Triangles,
                    VertexType::TEXTURE_32BITF | VertexType::COLOR_8888 | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_3D,
                    cant as i32, core::ptr::null_mut(), vs as *const c_void);
                st.llamadas += 1;
                st.triangulos += (cant / 3) as u32;
            }
            sys::sceGuDisable(GuState::AlphaTest);
            sys::sceGuDisable(GuState::Blend);
            sys::sceGuDisable(GuState::Texture2D);
            sys::sceGuDepthMask(0);
            sys::sceGuEnable(GuState::DepthTest);
            sys::sceGuTexScale(1.0, 1.0);
            sys::sceGuTexOffset(0.0, 0.0);
        }
    }
}
