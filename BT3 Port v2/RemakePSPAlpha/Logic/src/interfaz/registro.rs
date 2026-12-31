//! Registro de diagnóstico: añade líneas a `registro.txt` junto al EBOOT (abre, escribe y cierra en cada línea para
//! que lo escrito quede en la tarjeta aunque la PSP se apague justo después). Sirve para saber en qué paso estaba el
//! programa cuando se cuelga en una consola de verdad.

use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, Ordering};
use psp::sys::{self, IoOpenFlags};

/// Borra el registro anterior (al arrancar).
pub fn empezar() {
    unsafe {
        let fd = sys::sceIoOpen(b"registro.txt\0".as_ptr(), IoOpenFlags::WR_ONLY | IoOpenFlags::CREAT | IoOpenFlags::TRUNC, 0o777);
        if fd.0 >= 0 {
            sys::sceIoClose(fd);
        }
    }
}

/// Líneas agrupadas (`agrupar`): su texto y si se está agrupando.
static mut GRUPO: ([u8; 4096], usize, bool) = ([0; 4096], 0, false);

/// Mientras carga el combate (`carga`), y cuándo se escribió por última vez.
static mut CARGA: (bool, i64) = (false, 0);

/// Desde `true`, las líneas se escriben juntas, a lo sumo una vez por segundo: la carga registra unas noventa, y abrir y cerrar el
/// archivo en cada una costaba un segundo entero. Si algo se cuelga ahí, falta lo del último segundo.
pub fn carga(si: bool) {
    unsafe {
        if (*(&raw const CARGA)).0 != si {
            CARGA = (si, sys::sceKernelGetSystemTimeWide());
            agrupar(false);
        }
    }
}

/// Desde `true` las líneas se guardan en memoria, y con `false` se escriben todas de una vez. Para la carga de una
/// forma en pleno combate: son unas 25 líneas, y abrir y cerrar el archivo en cada una alargaba el parón. Lo que se
/// registrara justo antes de un cuelgue ahí dentro se perdería: en los menús se sigue escribiendo línea a línea.
pub fn agrupar(si: bool) {
    unsafe {
        let g = &mut *(&raw mut GRUPO);
        g.2 = si;
        if !si && g.1 > 0 {
            let n = core::mem::take(&mut g.1);
            if !a_la_cola(&[&g.0[..n]], b"") {
                escribir(&[&g.0[..n]], b"");
            }
        }
    }
}

/// Durante la pelea las líneas van a memoria y las escribe un hilo: en la PSP real abrir, escribir y cerrar el archivo paraba el juego de 20 a
/// 40 ms en cada una. Al salir con HOME se pierde, como mucho, lo del último cuadro.
const COLA: usize = 4096;
struct Pelea {
    si: bool,
    cola: [u8; COLA],
    n: usize,
    /// Lo que escribe el hilo: es suyo mientras `OCUPADO`.
    suyo: [u8; COLA],
    ns: usize,
    /// El hilo: -1, sin crear; 0, no se pudo.
    hilo: i32,
}
static mut PELEA: Pelea = Pelea { si: false, cola: [0; COLA], n: 0, suyo: [0; COLA], ns: 0, hilo: -1 };
/// Cierto también hasta que el hilo tiene su carpeta (datos/carpeta.rs).
static OCUPADO: AtomicBool = AtomicBool::new(false);

unsafe extern "C" fn hilo_registro(_n: usize, _p: *mut c_void) -> i32 {
    unsafe {
        crate::carpeta::ir();
        loop {
            OCUPADO.store(false, Ordering::Release);
            sys::sceKernelSleepThread();
            // al empezar una pelea la consola suele tener ya sus 10 archivos abiertos: se insiste hasta que quede sitio
            while OCUPADO.load(Ordering::Acquire) {
                let p = &*(&raw const PELEA);
                if escribir(&[&p.suyo[..p.ns]], b"") {
                    break;
                }
                sys::sceKernelDelayThread(500_000);
            }
        }
    }
}

/// Una vez por cuadro, en el hilo principal. `si`: se está peleando.
pub fn cuadro(si: bool) {
    unsafe {
        let p = &mut *(&raw mut PELEA);
        if si && p.hilo < 0 {
            OCUPADO.store(true, Ordering::Release);
            let id = sys::sceKernelCreateThread(b"registro\0".as_ptr(), hilo_registro, 0x30, 0x2000, sys::ThreadAttributes::USER, core::ptr::null_mut());
            p.hilo = id.0.max(0);
            if id.0 <= 0 || sys::sceKernelStartThread(id, 0, core::ptr::null_mut()) < 0 {
                p.hilo = 0;
                OCUPADO.store(false, Ordering::Release);
            }
        }
        let si = si && core::ptr::read_volatile(&raw const p.hilo) > 0;
        if p.si && !si {
            vaciar_cola();
        }
        p.si = si;
        if p.si && p.n > 0 && !OCUPADO.load(Ordering::Acquire) {
            p.suyo[..p.n].copy_from_slice(&p.cola[..p.n]);
            p.ns = core::mem::take(&mut p.n);
            OCUPADO.store(true, Ordering::Release);
            sys::sceKernelWakeupThread(sys::SceUid(p.hilo));
        }
    }
}

/// Lo de la cola, ya, detrás de lo que esté escribiendo el hilo (como mucho se le espera medio segundo).
unsafe fn vaciar_cola() {
    unsafe {
        let p = &mut *(&raw mut PELEA);
        if p.n == 0 {
            return;
        }
        for _ in 0..500 {
            if !OCUPADO.load(Ordering::Acquire) {
                break;
            }
            sys::sceKernelDelayThread(1000);
        }
        let n = core::mem::take(&mut p.n);
        escribir(&[&p.cola[..n]], b"");
    }
}

/// A la cola, si se está peleando. Falso: no va por ahí.
unsafe fn a_la_cola(trozos: &[&[u8]], fin: &[u8]) -> bool {
    unsafe {
        let largo = trozos.iter().map(|t| t.len()).sum::<usize>() + fin.len();
        if !(*(&raw const PELEA)).si || largo > COLA {
            return false;
        }
        if (*(&raw const PELEA)).n + largo > COLA {
            vaciar_cola();
        }
        let p = &mut *(&raw mut PELEA);
        for t in trozos.iter().copied().chain([fin]) {
            p.cola[p.n..p.n + t.len()].copy_from_slice(t);
            p.n += t.len();
        }
        true
    }
}

/// Stopwatch of the change of form (`crono`): the last mark, and the text so far. 0 = not running.
static mut CRONO: (i64, [u8; 400], usize) = (0, [0; 400], 0);

pub fn crono_empieza() {
    unsafe { CRONO = (sys::sceKernelGetSystemTimeWide(), [0; 400], 0) }
}

/// Notes what went since the last mark, in tenths of ms, if the stopwatch is running (steps under 0.3 ms are left out).
pub fn crono(paso: &[u8]) {
    unsafe {
        let c = &mut *(&raw mut CRONO);
        if c.0 == 0 {
            return;
        }
        let t = sys::sceKernelGetSystemTimeWide();
        let d = (t - core::mem::replace(&mut c.0, t)) / 100;
        let mut b = [0u8; 24];
        if d >= 3 {
            for x in [paso, b" ", num(d, &mut b), b", "] {
                let n = x.len().min(c.1.len() - c.2);
                c.1[c.2..c.2 + n].copy_from_slice(&x[..n]);
                c.2 += n;
            }
        }
    }
}

/// Is it running? (the files read meanwhile are noted, datos/lector.rs)
pub fn crono_en_marcha() -> bool {
    unsafe { CRONO.0 != 0 }
}

pub fn crono_acaba() {
    unsafe {
        let c = &mut *(&raw mut CRONO);
        c.0 = 0;
        linea(&[b"  steps (tenths of ms): ", &c.1[..c.2]]);
    }
}

/// Añade una línea: los trozos se escriben seguidos y se termina con un salto de línea.
pub fn linea(trozos: &[&[u8]]) {
    if crate::lector::soy_el_hilo() {
        return; // the text being put together belongs to the main thread
    }
    unsafe {
        let g = &mut *(&raw mut GRUPO);
        let n: usize = trozos.iter().map(|t| t.len()).sum::<usize>() + 2;
        let c = &mut *(&raw mut CARGA);
        if c.0 && !g.2 {
            let t = sys::sceKernelGetSystemTimeWide();
            if g.1 + n > g.0.len() || t - c.1 > 1_000_000 {
                c.1 = t;
                agrupar(false);
            }
        }
        let g = &mut *(&raw mut GRUPO);
        if (g.2 || c.0) && g.1 + n <= g.0.len() {
            for t in trozos.iter().copied().chain([&b"\r\n"[..]]) {
                g.0[g.1..g.1 + t.len()].copy_from_slice(t);
                g.1 += t.len();
            }
            return;
        }
    }
    if !unsafe { a_la_cola(trozos, b"\r\n") } {
        escribir(trozos, b"\r\n");
    }
}

/// Falso si no se pudo abrir el archivo.
fn escribir(trozos: &[&[u8]], fin: &[u8]) -> bool {
    unsafe {
        let fd = sys::sceIoOpen(b"registro.txt\0".as_ptr(), IoOpenFlags::WR_ONLY | IoOpenFlags::CREAT | IoOpenFlags::APPEND, 0o777);
        if fd.0 < 0 {
            return false;
        }
        for t in trozos {
            sys::sceIoWrite(fd, t.as_ptr() as *const c_void, t.len());
        }
        if !fin.is_empty() {
            sys::sceIoWrite(fd, fin.as_ptr() as *const c_void, fin.len());
        }
        sys::sceIoClose(fd);
    }
    true
}

/// Número en decimal (con signo) en un búfer.
pub fn num(v: i64, b: &mut [u8; 24]) -> &[u8] {
    let mut i = b.len();
    let neg = v < 0;
    let mut u = v.unsigned_abs();
    loop {
        i -= 1;
        b[i] = b'0' + (u % 10) as u8;
        u /= 10;
        if u == 0 {
            break;
        }
    }
    if neg {
        i -= 1;
        b[i] = b'-';
    }
    &b[i..]
}

/// Escribe `trozos` (y un salto de línea) en el archivo `ruta` (terminada en 0) junto al EBOOT, borrando lo que tuviera.
/// Lo usan las pruebas rápidas para la señal de fin (`fin_prueba.txt`).
pub fn archivo(ruta: &[u8], trozos: &[&[u8]]) {
    unsafe {
        let fd = sys::sceIoOpen(ruta.as_ptr(), IoOpenFlags::WR_ONLY | IoOpenFlags::CREAT | IoOpenFlags::TRUNC, 0o777);
        if fd.0 < 0 {
            return;
        }
        for t in trozos {
            sys::sceIoWrite(fd, t.as_ptr() as *const c_void, t.len());
        }
        sys::sceIoWrite(fd, b"\r\n".as_ptr() as *const c_void, 2);
        sys::sceIoClose(fd);
    }
}

/// Borra el archivo `ruta` (terminada en 0) si existe.
pub fn borrar(ruta: &[u8]) {
    unsafe {
        sys::sceIoRemove(ruta.as_ptr());
    }
}

/// Añade una línea (`trozos` + salto de línea) al final del archivo `ruta` (terminada en 0) junto al EBOOT. Lo usa la
/// batería de habilidades para `estado_prueba.txt` (un evento por línea: quien lo lee no pierde ninguno).
pub fn anadir_a(ruta: &[u8], trozos: &[&[u8]]) {
    unsafe {
        let fd = sys::sceIoOpen(ruta.as_ptr(), IoOpenFlags::WR_ONLY | IoOpenFlags::CREAT | IoOpenFlags::APPEND, 0o777);
        if fd.0 < 0 {
            return;
        }
        for t in trozos {
            sys::sceIoWrite(fd, t.as_ptr() as *const c_void, t.len());
        }
        sys::sceIoWrite(fd, b"\r\n".as_ptr() as *const c_void, 2);
        sys::sceIoClose(fd);
    }
}
