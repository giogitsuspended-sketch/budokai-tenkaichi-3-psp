//! Lo que un especial necesita y no está siempre en memoria, leído por el hilo de lector.rs mientras empieza su animación: el resto de sus
//! movimientos (animacion/reparto.rs) y las hojas de texturas de sus efectos (efectos/arena.rs). Las tablas de los efectos y los primeros
//! movimientos están siempre, así que lo que tarde la tarjeta no cambia la pelea: si un movimiento hace falta antes de llegar, se espera; si
//! falta una hoja, sus partes no se ven hasta que llega. Escrito por Claude, a petición del usuario (29-12-2026).
//!
//! Los encargos 0 y 1 son los movimientos de cada lado; 2 y 3, los efectos.

use core::ffi::c_void;
use core::sync::atomic::{AtomicU8, AtomicU32, Ordering};
use psp::sys::{self, IoOpenFlags, IoWhence};

const NADA: u8 = 0;
/// Espera a que el GE acabe la lista que aún lee lo que hay en el hueco (`tras_ge`).
const ESPERA: u8 = 1;
const PEDIDO: u8 = 2;
const LEYENDO: u8 = 3;
const BIEN: u8 = 4;
const MAL: u8 = 5;
const TROZO: usize = 64 * 1024;
pub const EFECTOS: usize = 2;

struct Encargo {
    estado: AtomicU8,
    ruta: [u8; 32],
    /// Punto del archivo, bytes y a dónde.
    de: usize,
    n: usize,
    a: *mut u8,
    t0: u32,
}

static mut E: [Encargo; 4] = [const { Encargo { estado: AtomicU8::new(NADA), ruta: [0; 32], de: 0, n: 0, a: core::ptr::null_mut(), t0: 0 } }; 4];
/// Para el registro: de los movimientos y de los efectos, cuántos y lo que más tardó uno en llegar (us); y las veces que el juego esperó, con la más larga.
static CUANTOS: [AtomicU32; 2] = [const { AtomicU32::new(0) }; 2];
static PEOR: [AtomicU32; 2] = [const { AtomicU32::new(0) }; 2];
static ESPERAS: AtomicU32 = AtomicU32::new(0);
static ESPERA_PEOR: AtomicU32 = AtomicU32::new(0);

fn e(k: usize) -> &'static mut Encargo {
    unsafe { &mut (&mut *(&raw mut E))[k & 3] }
}

fn ahora() -> u32 {
    unsafe { sys::sceKernelGetSystemTimeLow() }
}

/// Encarga `n` bytes de `ruta` desde `de`. Falso si no puede leerlos el hilo (los lee quien llama) o si el encargo aún tiene algo.
pub fn pedir(k: usize, ruta: &[u8; 32], de: usize, n: usize, a: *mut u8) -> bool {
    let x = e(k);
    if !crate::carpeta::hay() || !crate::lector::hay_hilo() || x.estado.load(Ordering::Acquire) != NADA {
        return false;
    }
    (x.ruta, x.de, x.n, x.a, x.t0) = (*ruta, de, n, a, ahora());
    x.estado.store(if k < EFECTOS { PEDIDO } else { ESPERA }, Ordering::Release);
    crate::lector::despierta();
    true
}

/// El GE acaba de terminar la última lista enviada: lo que esperaba ya se puede pisar.
pub fn tras_ge() {
    let mut alguno = false;
    for k in EFECTOS..4 {
        alguno |= e(k).estado.compare_exchange(ESPERA, PEDIDO, Ordering::AcqRel, Ordering::Acquire).is_ok();
    }
    if alguno {
        crate::lector::despierta();
    }
}

pub fn libre(k: usize) -> bool {
    e(k).estado.load(Ordering::Acquire) == NADA
}

/// Si ya ha llegado, si llegó bien; el encargo queda libre.
pub fn tomar(k: usize) -> Option<bool> {
    let x = e(k);
    let s = x.estado.load(Ordering::Acquire);
    if s < BIEN {
        return None;
    }
    x.estado.store(NADA, Ordering::Release);
    Some(s == BIEN)
}

/// Hace falta ya. Some: lo que dio el hilo; None: no lo había empezado (o no había nada) y tiene que leerlo quien llama.
pub fn esperar(k: usize) -> Option<bool> {
    let x = e(k);
    for s in [ESPERA, PEDIDO] {
        if x.estado.compare_exchange(s, NADA, Ordering::AcqRel, Ordering::Acquire).is_ok() {
            return None;
        }
    }
    let t = ahora();
    while x.estado.load(Ordering::Acquire) == LEYENDO {
        crate::dormir::atender(); // el hilo puede estar esperando a que despierte
        unsafe { sys::sceKernelDelayThread(300) };
    }
    apuntar_espera(t);
    tomar(k)
}

/// El juego estuvo parado desde `t`.
pub fn apuntar_espera(t: u32) {
    let us = ahora().wrapping_sub(t);
    if us > 200 {
        ESPERAS.fetch_add(1, Ordering::Relaxed);
        ESPERA_PEOR.fetch_max(us, Ordering::Relaxed);
    }
}

/// El sitio de `k` va a cambiar: lo que estuviera en marcha deja de valer.
pub fn anular(k: usize) {
    esperar(k);
}

/// ¿Hay algo que leer? El mezclador guarda más sonido mientras tanto.
pub fn activo() -> bool {
    (0..4).any(|k| matches!(e(k).estado.load(Ordering::Acquire), ESPERA | PEDIDO | LEYENDO))
}

/// En el hilo: un encargo. Falso si no hay ninguno.
pub unsafe fn atender() -> bool {
    unsafe {
        let Some(k) = (0..4).find(|&k| e(k).estado.compare_exchange(PEDIDO, LEYENDO, Ordering::AcqRel, Ordering::Acquire).is_ok()) else { return false };
        let x = e(k);
        let bien = leer(x);
        if bien && k >= EFECTOS {
            crate::emisor::preparar_hojas(core::slice::from_raw_parts_mut(x.a, x.n));
            sys::sceKernelDcacheWritebackInvalidateRange(x.a as *const c_void, x.n as u32);
        }
        CUANTOS[k / 2].fetch_add(1, Ordering::Relaxed);
        PEOR[k / 2].fetch_max(ahora().wrapping_sub(x.t0), Ordering::Relaxed);
        x.estado.store(if bien { BIEN } else { MAL }, Ordering::Release);
        true
    }
}

unsafe fn leer(x: &Encargo) -> bool {
    unsafe {
        crate::dormir::esperar();
        crate::mezclador::ceder_tarjeta();
        let fd = crate::mods::abrir(x.ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return false;
        }
        crate::paquetes::mover(fd, x.de as i32, IoWhence::Set);
        let mut hecho = 0;
        while hecho < x.n {
            crate::dormir::esperar();
            crate::mezclador::ceder_tarjeta();
            let n = crate::paquetes::leer(fd, x.a.add(hecho) as *mut c_void, (x.n - hecho).min(TROZO) as u32);
            if n <= 0 {
                break;
            }
            hecho += n as usize;
        }
        crate::paquetes::cerrar(fd);
        hecho == x.n
    }
}

/// Una línea en registro.txt con lo que ha pasado desde la anterior.
#[inline(never)]
pub fn anotar() {
    let t = |a: &AtomicU32| a.swap(0, Ordering::Relaxed) as i64;
    let v = [t(&CUANTOS[0]), t(&PEOR[0]) / 1000, t(&CUANTOS[1]), t(&PEOR[1]) / 1000, t(&ESPERAS), t(&ESPERA_PEOR) / 1000];
    if v[0] + v[2] + v[4] == 0 {
        return;
    }
    let mut b = [[0u8; 24]; 6];
    let [b0, b1, b2, b3, b4, b5] = &mut b;
    let n = |k: usize, b| crate::registro::num(v[k], b);
    crate::registro::linea(&[b"especiales: movimientos ", n(0, b0), b" (peor ", n(1, b1), b" ms), efectos ", n(2, b2), b" (peor ", n(3, b3),
        b" ms); el juego espero ", n(4, b4), b" veces (peor ", n(5, b5), b" ms)"]);
}
