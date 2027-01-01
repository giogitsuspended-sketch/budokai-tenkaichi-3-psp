//! Lectura de los archivos de los personajes: dónde están y su lectura por adelantado. Las funciones `abrir`, `leer`,
//! `mover` y `cerrar` son las de siempre (sceIoOpen, sceIoRead, sceIoLseek32 y sceIoClose) con dos añadidos:
//!
//! 1. **Los archivos en carpetas** (datos/orden.rs). El sistema de archivos de la Memory Stick recorre la lista entera de la
//!    carpeta en cada apertura, y `assets/` tiene más de 5000 archivos. Cada uno se busca antes en su carpeta; si no está ahí,
//!    suelto en `assets/`. Los ordenan `generar_todo.sh juntar` y, en la tarjeta, `Logic/herramientas/ordenar_assets.bat`.
//!
//! 2. **Lectura en segundo plano** (BtlChange_RequestChara / BtlChange_IsLoadedFor): el juego lee el personaje nuevo de
//!    una transformación mientras dura el bucle de la animación (0x178 / 0x190) y sigue cuando está en memoria.
//!    `pedir` dice de quién, `paso` abre un archivo por cuadro (los hilos creados no tienen carpeta actual y no pueden
//!    abrir rutas relativas) y un hilo los lee a memoria de la partición de usuario; cuando `paso` devuelve true el
//!    bucle principal carga la forma como siempre y las lecturas salen de esa memoria. `soltar` la devuelve. Lo que no
//!    quepa se lee de la tarjeta al cargarlo, como antes.
//!
//! 3. **Read ahead** (`adelantar`, not from the game): with the memory of a PSP-2000 or later, the next form of each fighter is read before
//!    anyone asks for it, in the poses before the fight, and the files that every form needs stay in memory. There are two places (`JUEGOS`)
//!    for forms; `ACT` says which one is being used. When a form is read, the same thread builds its model (`modelo::preparar`), which
//!    used to stop the fight for a quarter of a second.

use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU32, Ordering};
use crate::{carpeta, orden};
use psp::sys::{self, IoOpenFlags, IoWhence, SceSysMemBlockTypes, SceSysMemPartitionId, SceUid};

/// Estados de una ranura.
const LIBRE: u8 = 0;
/// Falta abrirla (hilo principal).
const POR_ABRIR: u8 = 1;
/// Abierta y con memoria: la lee el hilo.
const POR_LEER: u8 = 2;
const LISTA: u8 = 3;
/// El archivo no existe: abrirlo falla sin volver a buscarlo.
const NO_EXISTE: u8 = 4;
/// No cabe o no se pudo leer: se lee de la tarjeta.
const FALLO: u8 = 5;
/// No cabe todavía: se vuelve a probar cuando el modelo esté montado y sus archivos se hayan soltado.
const ESPERA: u8 = 6;
/// Del modelo ya montado: leído, usado y soltado. Quien lo abra otra vez lo lee de la tarjeta.
const USADO: u8 = 7;

const RUTA: usize = 40;
/// Los archivos de cada personaje, y si llevan el traje en el nombre. Primero los del modelo, que se monta mientras llegan los demás; luego las
/// animaciones, que piden casi 1 MB seguido y detrás de los pequeños ya no lo encontraban.
const SUFIJOS: [(&[u8], bool); 20] = [(b".bin", true), (b"_sombra.bin", true), (b"_boca.bin", true), (b"_suelo.bin", true), (b"_anim.bin", false), (b"_abs.bin", false), (b"_param.bin", false), (b"_camtec.bin", false), (b"_cuerpo.bin", false),
        (b"_cara.bin", false), (b"_lugar.bin", false), (b"_ia.bin", false), (b"_kb.bin", false), (b"_carga.bin", false),
        (b"_r0.bin", false), (b"_r1.bin", false), (b"_r2.bin", false), (b"_r3.bin", false), (b"_r4.bin", false),
        (b"_pmov.bin", true)];
/// Los del modelo son los primeros de una forma y de un traje.
const DEL_MODELO: usize = 4;
/// Los comunes que se leen con ellos.
const COMUNES: [&[u8]; 8] = [b"assets/comun_ataques.bin", b"assets/comun_vida.bin", b"assets/escenarios_lugar.bin", b"assets/cadenas.bin",
    b"assets/labios.bin", b"assets/formas.bin", b"assets/brillos.bin", b"assets/casillas.bin"];
/// One per file, and one more for the finisher of its rushes (`remate_<n>.bin`).
const RANURAS: usize = SUFIJOS.len() + 1;
/// Places for a form.
const JUEGOS: usize = 2;
/// The place of the common files in the thread's round, after the forms.
const COMUN: usize = JUEGOS;
/// Free memory that has to be left after reading something ahead: this is only for the consoles with 64 MB.
const SOBRA: usize = 9 * 1024 * 1024;
/// Descriptores de los archivos que están en memoria.
const VIRTUAL: i32 = 0x4000_0000;
/// El hilo lee a trozos: suelta la tarjeta entre uno y otro (la música también la usa) y puede dejarlo a medias.
const TROZO: usize = 64 * 1024;
/// Memoria que tiene que quedar libre después de pedir la de un archivo.
const MARGEN: usize = 256 * 1024;

struct Ranura {
    estado: AtomicU8,
    ruta: [u8; RUTA],
    fd: i32,
    bloque: i32,
    base: *mut u8,
    tam: usize,
    pos: usize,
}

const RANURA0: Ranura = Ranura {
    estado: AtomicU8::new(LIBRE),
    ruta: [0; RUTA],
    fd: -1,
    bloque: -1,
    base: core::ptr::null_mut(),
    tam: 0,
    pos: 0,
};
static mut R: [[Ranura; RANURAS]; JUEGOS] = [const { [RANURA0; RANURAS] }; JUEGOS];
static mut RC: [Ranura; COMUNES.len()] = [RANURA0; COMUNES.len()];
/// Personaje y archivo de modelo de cada sitio (-1: nadie).
static mut CLAVES: [(i32, i32); JUEGOS] = [(-1, -1); JUEGOS];
/// El sitio de la forma pedida (-1: ninguna).
static ACT: AtomicI32 = AtomicI32::new(-1);
/// Sumado al modelo en `CLAVES`: `pedir_traje`.
const SOLO_TRAJE: i32 = 100;
/// ¿Existe cada carpeta de `orden::CARPETAS`?
static mut CARPETAS: [bool; 4] = [false; 4];
static HILO: AtomicI32 = AtomicI32::new(-1);
/// The thread that builds the model.
static OBRERO: AtomicI32 = AtomicI32::new(-1);
/// Where the thread is working (a place, `COMUN`, or -1), and the places it has to leave.
static EN: AtomicI32 = AtomicI32::new(-1);
static PARA: [AtomicBool; JUEGOS + 1] = [const { AtomicBool::new(false) }; JUEGOS + 1];
/// The thread may open and read each place.
static PUEDE: [AtomicBool; JUEGOS + 1] = [const { AtomicBool::new(false) }; JUEGOS + 1];
/// The model of the form asked for: 0 nobody asked, 1 to be built by the thread `obrero`, 3 being built, 2 done or not possible.
static MODELO: AtomicU8 = AtomicU8::new(0);
/// The model of the form asked for can be built while the rest is being read: whoever doesn't fit waits for it.
static TEMPRANO: AtomicBool = AtomicBool::new(false);
/// Cuadros seguidos con una forma leída que nadie pide.
static mut SIN_DUENO: u32 = 0;
/// Something is being read ahead now (the mixer keeps more sound ready meanwhile).
static ADELANTANDO: AtomicBool = AtomicBool::new(false);
/// A line in registro.txt when what's being read ahead is all there.
static mut AVISA: [bool; JUEGOS] = [false; JUEGOS];
/// The common files stay in memory.
static mut CONSERVA: bool = false;
/// Microsegundos desde la petición hasta tenerlo todo (0: sin acabar), para el registro.
static mut T0: i64 = 0;
/// Gaps in the sound before it, likewise.
static mut HUECOS0: u32 = 0;
/// What the thread has spent opening, reading and giving way to the sound, and building models (us).
static GASTO: [AtomicU32; 4] = [const { AtomicU32::new(0) }; 4];
/// The slots of a place (`COMUN`: the common files).
fn sitio(j: usize) -> &'static mut [Ranura] {
    unsafe { if j < JUEGOS { &mut (&mut *(&raw mut R))[j] } else { &mut *(&raw mut RC) } }
}

fn act() -> Option<usize> {
    usize::try_from(ACT.load(Ordering::Acquire)).ok()
}

fn clave(j: usize) -> (i32, i32) {
    unsafe { (*(&raw const CLAVES))[j] }
}

/// ¿Está en marcha el hilo?
pub fn hay_hilo() -> bool {
    HILO.load(Ordering::Acquire) >= 0
}

pub fn despierta() {
    let h = HILO.load(Ordering::Acquire);
    if h >= 0 {
        unsafe { sys::sceKernelWakeupThread(SceUid(h)) };
    }
}

/// Is this one of the threads of this file? (they don't write in registro.txt)
pub fn soy_el_hilo() -> bool {
    let yo = unsafe { sys::sceKernelGetThreadId() };
    [&HILO, &OBRERO].iter().any(|h| h.load(Ordering::Acquire) == yo)
}

/// Asks the thread for the model.
fn encargar_modelo() {
    MODELO.store(1, Ordering::Release);
    unsafe { sys::sceKernelWakeupThread(SceUid(OBRERO.load(Ordering::Acquire))) };
}

/// Nobody wants the model any more: it isn't started, or it's waited for (it reads what is about to be thrown away).
fn dejar_modelo() {
    let _ = MODELO.compare_exchange(1, 2, Ordering::AcqRel, Ordering::Acquire);
    while MODELO.load(Ordering::Acquire) == 3 {
        unsafe { sys::sceKernelDelayThread(500) };
    }
}

/// Copies with the DMA what's big: the CPU takes three or four times longer, and it's what stops the fight when the form changes. Both ends of
/// `d` that share a cache line with something else, with the CPU.
unsafe fn copiar(o: *const u8, d: *mut u8, n: usize) {
    unsafe {
        let antes = d.align_offset(64).min(n);
        let medio = (n - antes) & !63;
        if medio < 16 * 1024 {
            return core::ptr::copy_nonoverlapping(o, d, n);
        }
        core::ptr::copy_nonoverlapping(o, d, antes);
        let (om, dm) = (o.add(antes), d.add(antes));
        sys::sceKernelDcacheWritebackRange(om as *const c_void, medio as u32);
        sys::sceKernelDcacheWritebackInvalidateRange(dm as *const c_void, medio as u32);
        if sys::sceDmacMemcpy(dm as *mut c_void, om as *const c_void, medio as u32) < 0 {
            core::ptr::copy_nonoverlapping(om, dm, medio);
        }
        core::ptr::copy_nonoverlapping(om.add(medio), dm.add(medio), n - antes - medio);
    }
}

/// Al arrancar: ¿están los archivos en sus carpetas?
pub fn iniciar() -> bool {
    unsafe {
        let mut s: sys::SceIoStat = core::mem::zeroed();
        CARPETAS = if crate::mods::en_data() { [false; 4] } else { orden::CARPETAS.map(|c| sys::sceIoGetstat(c.as_ptr(), &mut s) >= 0) };
        // el hilo se crea ya: hecho en la primera transformación, con el escenario cargado, su pila quedaba junto al bloque
        // del escenario y al cambiar de mapa la memoria libre salía partida en dos
        arrancar_hilo();
        (*(&raw const CARPETAS)).iter().all(|&c| c)
    }
}

fn largo(p: *const u8) -> usize {
    (0..RUTA).find(|&i| unsafe { *p.add(i) } == 0).unwrap_or(RUTA)
}

/// sceIoOpen de un archivo de `assets/` en la carpeta del reparto de antes de `data/` (`orden::sitio`) o, si no está ahí, suelto. Es lo último que
/// prueba `mods::abrir`, que es con lo que se abre todo.
pub unsafe fn abrir_en_assets(p: *const u8, f: IoOpenFlags, m: i32) -> SceUid {
    unsafe {
        if let Some(o) = orden::sitio(core::slice::from_raw_parts(p, largo(p))) {
            if (*(&raw const CARPETAS))[o.grupo] {
                let fd = sys::sceIoOpen(o.ruta.as_ptr(), IoOpenFlags::RD_ONLY, m);
                if fd.0 >= 0 {
                    return fd;
                }
            }
        }
        sys::sceIoOpen(p, f, m)
    }
}

/// sceIoOpen.
pub unsafe fn abrir(p: *const u8, f: IoOpenFlags, m: i32) -> SceUid {
    unsafe {
        let ruta = core::slice::from_raw_parts(p, largo(p));
        for j in act().into_iter().chain([COMUN]) {
            for (i, r) in sitio(j).iter_mut().enumerate() {
                let e = r.estado.load(Ordering::Acquire);
                if matches!(e, LISTA | NO_EXISTE) && r.ruta[..ruta.len()] == *ruta && r.ruta[ruta.len()] == 0 {
                    match e {
                        LISTA => {
                            r.pos = 0;
                            return SceUid(VIRTUAL + (j * 64 + i) as i32);
                        }
                        NO_EXISTE => return SceUid(-1),
                        _ => {}
                    }
                }
            }
        }
        if crate::registro::crono_en_marcha() {
            crate::registro::linea(&[b"  from the card: ", ruta]);
        }
        crate::mods::abrir(p, f, m)
    }
}

fn virtual_de(fd: SceUid) -> Option<&'static mut Ranura> {
    let k = fd.0.checked_sub(VIRTUAL).filter(|&k| k >= 0)? as usize;
    if k / 64 > COMUN { None } else { sitio(k / 64).get_mut(k % 64) }
}

/// sceIoRead.
pub unsafe fn leer(fd: SceUid, d: *mut c_void, n: u32) -> i32 {
    unsafe {
        match virtual_de(fd) {
            Some(r) => {
                let k = (n as usize).min(r.tam - r.pos);
                copiar(r.base.add(r.pos), d as *mut u8, k);
                r.pos += k;
                k as i32
            }
            None => crate::paquetes::leer(fd, d, n),
        }
    }
}

/// sceIoLseek32 desde el principio (IoWhence::Set).
pub unsafe fn mover(fd: SceUid, pos: i32, w: IoWhence) -> i32 {
    match virtual_de(fd) {
        Some(r) => {
            r.pos = (pos.max(0) as usize).min(r.tam);
            r.pos as i32
        }
        None => unsafe { crate::paquetes::mover(fd, pos, w) },
    }
}

/// Lo que mide el archivo; lo deja al principio.
pub unsafe fn tamano(fd: SceUid) -> usize {
    if let Some(r) = virtual_de(fd) {
        r.pos = 0;
        return r.tam;
    }
    unsafe {
        let n = crate::paquetes::mover(fd, 0, IoWhence::End);
        crate::paquetes::mover(fd, 0, IoWhence::Set);
        n.max(0) as usize
    }
}

/// sceIoClose.
pub unsafe fn cerrar(fd: SceUid) -> i32 {
    if virtual_de(fd).is_some() { 0 } else { unsafe { crate::paquetes::cerrar(fd) } }
}

/// BtlChange_RequestChara: los archivos de `chara` con el modelo `n` (y los comunes que se leen con ellos). Los nombres
/// son los que abre la carga de una forma en main.rs. Si ya estaba pedido, nada.
pub fn pedir(chara: u32, n: u32) {
    pedir_con(chara, n, false);
}

/// Solo lo que cambia con el traje: el modelo `n` del personaje que ya está cargado (la ropa rota).
pub fn pedir_traje(chara: u32, n: u32) {
    pedir_con(chara, n, true);
}

/// Lo pedido es solo un traje.
pub fn de_traje() -> bool {
    act().is_some_and(|j| clave(j).1 >= SOLO_TRAJE)
}

/// Writes the paths of a form in the place `j`, that is empty.
fn llenar(j: usize, clave: (i32, i32)) {
    let (n, traje_solo) = (clave.1 % SOLO_TRAJE, clave.1 >= SOLO_TRAJE);
    let traje = [b'_', b'n', b'0' + (n % 10) as u8];
    let mut k = 0;
    let mut poner = |trozos: &[&[u8]]| {
        let r = &mut sitio(j)[k];
        poner_ruta(r, trozos);
        k += 1;
    };
    let mut num = [0u8; 24];
    let num = crate::registro::num(clave.0 as i64, &mut num);
    for (s, con_traje) in SUFIJOS.into_iter().filter(|x| x.1 || !traje_solo) {
        poner(&[b"assets/c", num, if con_traje { &traje[..] } else { b"" }, s]);
    }
    if let Some(d) = crate::remate_de(clave.0 as u32).filter(|_| !traje_solo) {
        poner(&[b"assets/remate_", &[b'0' + d], b".bin"]);
    }
    unsafe { CLAVES[j] = clave };
}

fn poner_ruta(r: &mut Ranura, trozos: &[&[u8]]) {
    let mut j = 0;
    r.ruta = [0; RUTA];
    for t in trozos {
        r.ruta[j..j + t.len()].copy_from_slice(t);
        j += t.len();
    }
    r.estado.store(POR_ABRIR, Ordering::Release);
}

/// The common files, if they aren't there or on their way.
fn llenar_comunes() {
    for (r, c) in sitio(COMUN).iter_mut().zip(COMUNES) {
        if r.estado.load(Ordering::Acquire) == LIBRE {
            poner_ruta(r, &[c]);
        }
    }
}

fn pedir_con(chara: u32, n: u32, traje_solo: bool) {
    let cl = (chara as i32, n as i32 + if traje_solo { SOLO_TRAJE } else { 0 });
    unsafe {
        if act().is_some_and(|j| clave(j) == cl) {
            return;
        }
        soltar();
        // read ahead (all of it or a part), an empty place, or the one of the other's
        let j = (0..JUEGOS).find(|&j| clave(j) == cl).or_else(|| (0..JUEGOS).find(|&j| clave(j).0 < 0)).unwrap_or(0);
        if clave(j) != cl {
            vaciar(j);
            llenar(j, cl);
        }
        llenar_comunes();
        MODELO.store(0, Ordering::Release);
        GASTO.iter().for_each(|g| g.store(0, Ordering::Relaxed));
        ACT.store(j as i32, Ordering::Release);
        T0 = sys::sceKernelGetSystemTimeWide();
        HUECOS0 = crate::mezclador::HUECOS.load(Ordering::Relaxed);
    }
}

/// The fight goes on: what's being read ahead waits where it is.
pub fn descansar() {
    if ADELANTANDO.swap(false, Ordering::AcqRel) && act().is_none() {
        PUEDE.iter().for_each(|p| p.store(false, Ordering::Release));
    }
}

/// Reads ahead the forms `cuales`, one after another; what's in memory and isn't in the list is dropped. Only with memory to spare. Once
/// per frame, while nobody moves.
pub fn adelantar(cuales: [Option<(u32, u32)>; JUEGOS]) {
    let quiere = |cl: (i32, i32)| cuales.iter().flatten().any(|c| (c.0 as i32, c.1 as i32) == cl);
    if act().is_some() || !carpeta::hay() {
        return ADELANTANDO.store(false, Ordering::Release);
    }
    for j in 0..JUEGOS {
        if clave(j).0 >= 0 && !quiere(clave(j)) {
            unsafe { vaciar(j) };
        }
    }
    let leyendo_uno = (0..=COMUN).any(leyendo);
    if !leyendo_uno && unsafe { sys::sceKernelMaxFreeMemSize() } as usize > SOBRA {
        if sitio(COMUN)[0].estado.load(Ordering::Acquire) == LIBRE {
            unsafe { CONSERVA = true };
            llenar_comunes();
        } else if let Some(c) = cuales.into_iter().flatten().find(|c| (0..JUEGOS).all(|j| clave(j) != (c.0 as i32, c.1 as i32))) {
            if let Some(j) = (0..JUEGOS).find(|&j| clave(j).0 < 0) {
                llenar(j, (c.0 as i32, c.1 as i32));
                unsafe { AVISA[j] = true };
            }
        }
    }
    for j in 0..JUEGOS {
        if unsafe { AVISA[j] } && clave(j).0 >= 0 && !leyendo(j) {
            unsafe { AVISA[j] = false };
            let kb = sitio(j).iter().map(|r| r.tam).sum::<usize>() / 1024;
            crate::registro::linea(&[b"read ahead: c", crate::registro::num(clave(j).0 as i64, &mut [0u8; 24]), b", ",
                crate::registro::num(kb as i64, &mut [0u8; 24]), b" KB, free ",
                crate::registro::num(unsafe { sys::sceKernelTotalFreeMemSize() } as i64 / 1024, &mut [0u8; 24]), b" KB"]);
        }
    }
    let seguir = (0..=COMUN).any(leyendo);
    ADELANTANDO.store(seguir, Ordering::Release);
    let mut nuevo = false;
    for p in PUEDE.iter() {
        nuevo |= p.swap(seguir, Ordering::AcqRel) != seguir && seguir;
    }
    if nuevo || seguir && EN.load(Ordering::Acquire) < 0 {
        despierta();
    }
}

/// Something is being read: the mixer keeps more sound ready.
pub fn ocupa_la_tarjeta() -> bool {
    activo() || ADELANTANDO.load(Ordering::Acquire) || crate::especial::activo()
}

/// ¿Hay una forma pedida, con su memoria?
pub fn activo() -> bool {
    act().is_some()
}

/// Un cuadro de la petición. El hilo abre, mide y lee cada archivo; sin carpeta para los hilos (`carpeta::hay`), los abre el hilo
/// principal, uno por cuadro. Sin `puede`, nadie los lee todavía (no hay sitio). True cuando está todo leído y su modelo hecho
/// (BtlChange_IsLoadedFor) o no hay nada pedido.
pub fn paso(puede: bool, sitio_para_el_modelo: bool) -> bool {
    unsafe {
        let Some(j) = act() else { return true };
        if !puede {
            return false;
        }
        let mut nuevo = false;
        for i in [j, COMUN] {
            nuevo |= !PUEDE[i].swap(true, Ordering::AcqRel);
        }
        if !carpeta::hay() {
            if let Some(r) = [j, COMUN].into_iter().flat_map(|i| sitio(i).iter_mut()).find(|r| r.estado.load(Ordering::Acquire) == POR_ABRIR) {
                preparar(r);
                despierta();
                return false;
            }
        }
        if nuevo {
            despierta();
        }
        // con los archivos del modelo ya en memoria, se monta en el sitio del compañero mientras se leen los demás
        // (si los del modelo no caben, no hay nada que esperar)
        let con_sitio = !sitio(j)[..DEL_MODELO].iter().any(|r| matches!(r.estado.load(Ordering::Acquire), FALLO | ESPERA));
        TEMPRANO.store(matches!(MODELO.load(Ordering::Acquire), 1 | 3)
            || carpeta::hay() && sitio_para_el_modelo && con_sitio && OBRERO.load(Ordering::Acquire) >= 0, Ordering::Release);
        if MODELO.load(Ordering::Acquire) == 0 && TEMPRANO.load(Ordering::Acquire)
            && sitio(j)[..DEL_MODELO].iter().all(|r| matches!(r.estado.load(Ordering::Acquire), LISTA | NO_EXISTE))
        {
            encargar_modelo();
        }
        if leyendo(j) || leyendo(COMUN) {
            if MODELO.load(Ordering::Acquire) == 2 || !TEMPRANO.load(Ordering::Acquire) {
                despierta(); // los que esperaban sitio
            }
            return false;
        }
        if MODELO.load(Ordering::Acquire) == 0 && de_traje() && !sitio_para_el_modelo && carpeta::hay() {
            return false; // el compañero de la técnica está a la vista: la ropa rota espera a que deje su sitio, y no se monta con la pelea parada
        }
        if MODELO.load(Ordering::Acquire) == 0 {
            // everything the model needs is in memory: the thread builds it
            let cabe = carpeta::hay() && !sitio(j).iter().any(|r| r.estado.load(Ordering::Acquire) == FALLO)
                && (sitio_para_el_modelo || crate::modelo::pedir_obra());
            if cabe && OBRERO.load(Ordering::Acquire) >= 0 { encargar_modelo() } else { MODELO.store(2, Ordering::Release) }
        }
        if matches!(MODELO.load(Ordering::Acquire), 1 | 3) {
            return false;
        }
        if T0 != 0 {
            let (mut a, mut b, mut c) = ([0u8; 24], [0u8; 24], [0u8; 24]);
            let huecos = crate::mezclador::HUECOS.load(Ordering::Relaxed).wrapping_sub(HUECOS0);
            let ms = (sys::sceKernelGetSystemTimeWide() - T0) / 1000;
            let kb: usize = sitio(j).iter().map(|r| r.tam).sum::<usize>() / 1024;
            let mal = sitio(j).iter().filter(|r| r.estado.load(Ordering::Acquire) == FALLO).count();
            crate::registro::linea(&[if de_traje() { b"ropa rota leida en segundo plano: " } else { b"forma nueva leida en segundo plano: " }, crate::registro::num(kb as i64, &mut a),
                b" KB en ", crate::registro::num(ms, &mut b), if mal > 0 { b" ms (y algo sin leer)" as &[u8] } else { b" ms" }, b", sound gaps ",
                crate::registro::num(huecos as i64, &mut c)]);
            let g: [i64; 4] = core::array::from_fn(|i| GASTO[i].load(Ordering::Relaxed) as i64 / 1000);
            let mut n = [[0u8; 24]; 4];
            let [n0, n1, n2, n3] = &mut n;
            crate::registro::linea(&[b"  opening ", crate::registro::num(g[0], n0), b" ms, reading ", crate::registro::num(g[1], n1), b" ms, waiting for the sound ",
                crate::registro::num(g[2], n2), b" ms, building the model ", crate::registro::num(g[3], n3), b" ms"]);
            T0 = 0;
        }
        true
    }
}

fn leyendo(j: usize) -> bool {
    sitio(j).iter().any(|r| matches!(r.estado.load(Ordering::Acquire), POR_ABRIR | POR_LEER | ESPERA))
}

/// Abre un archivo, le da su memoria y queda POR_LEER.
unsafe fn preparar(r: &mut Ranura) {
    unsafe {
        let fd = crate::mods::abrir(r.ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            r.tam = 0;
            // 0x80010002: no existe. Otra cosa (por ejemplo, demasiados archivos abiertos) no lo es: se intentará al cargarla
            r.estado.store(if fd.0 as u32 == 0x8001_0002 { NO_EXISTE } else { FALLO }, Ordering::Release);
            return;
        }
        r.tam = crate::paquetes::mover(fd, 0, IoWhence::End).max(0) as usize;
        crate::paquetes::mover(fd, 0, IoWhence::Set);
        let tam = r.tam;
        if tam > 0 && tam <= sys::sceKernelMaxFreeMemSize() && tam + MARGEN <= sys::sceKernelTotalFreeMemSize() {
            let bloque = sys::sceKernelAllocPartitionMemory(SceSysMemPartitionId::SceKernelPrimaryUserPartition, b"forma\0".as_ptr(),
                SceSysMemBlockTypes::High, tam as u32, core::ptr::null_mut());
            if bloque.0 >= 0 {
                r.bloque = bloque.0;
                r.base = sys::sceKernelGetBlockHeadAddr(bloque) as *mut u8;
            }
        }
        if r.base.is_null() {
            crate::paquetes::cerrar(fd);
            if tam > 0 && TEMPRANO.load(Ordering::Acquire) && MODELO.load(Ordering::Acquire) != 2 {
                r.estado.store(ESPERA, Ordering::Release);
                return;
            }
            r.tam = 0;
            r.estado.store(FALLO, Ordering::Release);
            return;
        }
        (r.fd, r.pos) = (fd.0, 0);
        r.estado.store(POR_LEER, Ordering::Release);
    }
}

/// El hilo de lectura, con menos prioridad que el principal (0x20): lee en sus esperas.
fn arrancar_hilo() -> bool {
    if HILO.load(Ordering::Acquire) >= 0 {
        return true;
    }
    unsafe {
        let id = sys::sceKernelCreateThread(b"lector\0".as_ptr(), hilo, 0x28, 0x8000, sys::ThreadAttributes::USER,
            core::ptr::null_mut());
        if id.0 < 0 || sys::sceKernelStartThread(id, 0, core::ptr::null_mut()) < 0 {
            return false;
        }
        HILO.store(id.0, Ordering::Release);
        // con menos prioridad que el que lee: trabaja mientras aquel espera a la tarjeta
        let id = sys::sceKernelCreateThread(b"obrero\0".as_ptr(), obrero, 0x29, 0x8000, sys::ThreadAttributes::USER, core::ptr::null_mut());
        if id.0 >= 0 {
            OBRERO.store(id.0, Ordering::Release);
            if sys::sceKernelStartThread(id, 0, core::ptr::null_mut()) < 0 {
                OBRERO.store(-1, Ordering::Release);
            }
        }
    }
    true
}

/// Runs `f` and adds what it took to `GASTO[que]`.
fn medir<T>(que: usize, f: impl FnOnce() -> T) -> T {
    let t = unsafe { sys::sceKernelGetSystemTimeLow() };
    let x = f();
    GASTO[que].fetch_add(unsafe { sys::sceKernelGetSystemTimeLow() }.wrapping_sub(t), Ordering::Relaxed);
    x
}

/// One thing of the place `j`: read an open file or open one. False if there is nothing to do.
unsafe fn una_cosa(j: usize) -> bool {
    unsafe {
        if PARA[j].load(Ordering::SeqCst) || !PUEDE[j].load(Ordering::Acquire) {
            return false;
        }
        let busca = |e: u8| sitio(j).iter_mut().find(|r| r.estado.load(Ordering::Acquire) == e);
        if let Some(r) = busca(POR_LEER) {
            let mut k = 0;
            while k < r.tam && !PARA[j].load(Ordering::Acquire) {
                crate::dormir::esperar();
                crate::especial::atender(); // un especial no espera a que acabe la forma
                medir(2, crate::mezclador::ceder_tarjeta);
                let n = medir(1, || crate::paquetes::leer(SceUid(r.fd), r.base.add(k) as *mut c_void, (r.tam - k).min(TROZO) as u32));
                if n <= 0 {
                    break;
                }
                k += n as usize;
            }
            crate::paquetes::cerrar(SceUid(r.fd));
            r.fd = -1;
            r.estado.store(if k == r.tam { LISTA } else { FALLO }, Ordering::Release);
            return true;
        }
        if carpeta::hay() {
            // los que esperaban sitio, de menor a mayor: si aun así no caben todos, que falte el menor número
            let sitio_ya = MODELO.load(Ordering::Acquire) == 2 || !TEMPRANO.load(Ordering::Acquire);
            let espera = || sitio(j).iter_mut().filter(|r| r.estado.load(Ordering::Acquire) == ESPERA).min_by_key(|r| r.tam);
            if let Some(r) = busca(POR_ABRIR).or_else(|| if sitio_ya { espera() } else { None }) {
                medir(2, crate::mezclador::ceder_tarjeta); // opening one keeps the card busy too
                medir(0, || preparar(r));
                return true;
            }
        }
        false
    }
}

/// El modelo ya está montado en otro sitio: sus archivos, unos 930 KB, dejan hueco a los que faltan. Así cabe cualquier forma sin quitar el mapa.
unsafe fn soltar_los_del_modelo(j: usize) {
    for r in sitio(j)[..DEL_MODELO].iter_mut().filter(|r| r.estado.load(Ordering::Acquire) == LISTA && r.bloque >= 0) {
        r.estado.store(USADO, Ordering::Release);
        unsafe { sys::sceKernelFreePartitionMemory(SceUid(r.bloque)) };
        (r.bloque, r.base) = (-1, core::ptr::null_mut());
    }
}

unsafe extern "C" fn obrero(_args: usize, _argp: *mut c_void) -> i32 {
    unsafe { carpeta::poner() };
    loop {
        if MODELO.compare_exchange(1, 3, Ordering::AcqRel, Ordering::Acquire).is_ok() {
            if let Some(j) = act() {
                let (chara, n) = clave(j);
                if medir(3, || unsafe { crate::modelo::preparar(chara as u32, (n % SOLO_TRAJE) as u32) }) {
                    unsafe { soltar_los_del_modelo(j) };
                }
            }
            MODELO.store(2, Ordering::Release);
            despierta();
        } else {
            unsafe { sys::sceKernelSleepThread() };
        }
    }
}

unsafe extern "C" fn hilo(_args: usize, _argp: *mut c_void) -> i32 {
    unsafe { carpeta::poner() };
    loop {
        let mut hecho = unsafe { crate::especial::atender() };
        // the form asked for goes first, then the common files and the others
        for j in act().into_iter().chain([COMUN]).chain(0..JUEGOS) {
            if hecho {
                break;
            }
            // la marca antes de mirar PARA: `vaciar` la espera
            EN.store(j as i32, Ordering::SeqCst);
            hecho = unsafe { una_cosa(j) };
            EN.store(-1, Ordering::SeqCst);
        }
        if !hecho {
            unsafe { sys::sceKernelSleepThread() };
        }
    }
}

/// Leaves the place `j` empty, waiting for the thread if it's there.
unsafe fn vaciar(j: usize) {
    unsafe {
        PARA[j].store(true, Ordering::SeqCst);
        while EN.load(Ordering::SeqCst) == j as i32 {
            crate::dormir::atender(); // el hilo puede estar esperando a que despierte
            sys::sceKernelDelayThread(1000);
        }
        for r in sitio(j).iter_mut() {
            if r.estado.load(Ordering::Acquire) == POR_LEER {
                crate::paquetes::cerrar(SceUid(r.fd));
            }
            if r.bloque >= 0 {
                sys::sceKernelFreePartitionMemory(SceUid(r.bloque));
            }
            *r = RANURA0;
        }
        if j < JUEGOS {
            CLAVES[j] = (-1, -1);
        }
        PUEDE[j].store(false, Ordering::Release);
        PARA[j].store(false, Ordering::SeqCst);
    }
}

/// Una vez por cuadro: si en 10 seguidos nadie pide la forma que se ha leído (transformación cortada), se devuelve su memoria. La ropa rota no
/// cuenta: nadie pide una forma mientras se lee.
pub fn nadie_la_recoge(pide: bool) {
    unsafe {
        SIN_DUENO = if !pide && activo() && !de_traje() { SIN_DUENO + 1 } else { 0 };
        if SIN_DUENO > 10 {
            soltar();
        }
    }
}

/// Devuelve la memoria de la forma pedida: después de cargarla, o al dejar el combate a medias.
pub fn soltar() {
    unsafe {
        let Some(j) = act() else { return };
        dejar_modelo();
        vaciar(j);
        // the common files stay if there's room
        if !(*(&raw const CONSERVA)) {
            vaciar(COMUN);
        }
        crate::modelo::soltar_obra();
        ACT.store(-1, Ordering::Release);
        T0 = 0;
    }
}

/// Everything, also what was read ahead: the fight is over or another one is being loaded.
pub fn soltar_todo() {
    unsafe {
        soltar();
        for j in 0..=COMUN {
            if j == COMUN && sitio(COMUN)[0].estado.load(Ordering::Acquire) != LIBRE || j < JUEGOS && clave(j).0 >= 0 {
                vaciar(j);
            }
        }
        CONSERVA = false;
        ADELANTANDO.store(false, Ordering::Release);
    }
}
