//! La consola se duerme y despierta en mitad del combate. Sin esto, el hilo de audio seguía leyendo la tarjeta y sacando sonido mientras
//! el sistema se apagaba, con la música y las voces abiertas, y al volver esos archivos ya no valen (hay que abrirlos otra vez).
//!
//! El aviso del sistema (scePowerRegisterCallback) solo pone una marca; con ella el hilo de audio y los de lectura se paran donde
//! están, y el principal, en `atender` (una vez por cuadro, y en las esperas de la carga), espera a que despierte, vuelve a poner el
//! reloj a 333 MHz y reabre los archivos del sonido. Como el menú (MenuPSP/Logic/psp/sistema.c, al_dormir). Claude para mofazz.

use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use psp::sys;

/// scePowerCallback: botón, dormirse (o la pantalla apagada) y despertar.
const BOTON: u32 = 0x8000_0000;
const DUERME: u32 = 0x0001_0000 | 0x0008_0000;
const DESPIERTA: u32 = 0x0002_0000 | 0x0004_0000;

/// Hay que estarse quieto: la pone el aviso y la quita `atender`.
static QUIETO: AtomicBool = AtomicBool::new(false);
static DORMIDA: AtomicBool = AtomicBool::new(false);
static VUELVE: AtomicBool = AtomicBool::new(false);
/// Pruebas en PPSSPP, que no duerme: centésimas que faltan para «despertar».
static SIMULA: AtomicI32 = AtomicI32::new(0);

pub fn quieto() -> bool {
    QUIETO.load(Ordering::Acquire)
}

/// Un hilo de lectura, entre dos trozos: espera a que la consola haya vuelto.
pub fn esperar() {
    while quieto() {
        unsafe { sys::sceKernelDelayThread(10_000) };
    }
}

unsafe extern "C" fn aviso(_veces: i32, estado: i32, _p: *mut c_void) -> i32 {
    let e = estado as u32;
    if e & DUERME != 0 {
        VUELVE.store(false, Ordering::Release);
        DORMIDA.store(true, Ordering::Release);
        QUIETO.store(true, Ordering::Release);
    } else if e & DESPIERTA != 0 {
        VUELVE.store(true, Ordering::Release);
    } else if e & BOTON != 0 && !crate::velocidad::pasado() {
        QUIETO.store(true, Ordering::Release);
    }
    0
}

unsafe extern "C" fn hilo(_n: usize, _p: *mut c_void) -> i32 {
    unsafe {
        let c = sys::sceKernelCreateCallback(b"dormir\0".as_ptr(), aviso, core::ptr::null_mut());
        if c.0 >= 0 {
            sys::scePowerRegisterCallback(-1, c);
        }
        sys::sceKernelSleepThreadCB();
    }
    0
}

pub fn iniciar() {
    unsafe {
        let id = sys::sceKernelCreateThread(b"dormir\0".as_ptr(), hilo, 0x11, 0x1000, sys::ThreadAttributes::USER, core::ptr::null_mut());
        if id.0 >= 0 {
            sys::sceKernelStartThread(id, 0, core::ptr::null_mut());
        }
    }
}

/// Hilo principal, sin nada pendiente en el GE. Vuelve cuando se puede seguir; true si la consola ha dormido.
pub fn atender() -> bool {
    if !quieto() {
        return false;
    }
    let mut durmio = false;
    unsafe {
        // a la velocidad normal, por si el firmware la tenía más alta: así se duerme como cualquier programa
        if !crate::velocidad::pasado() {
            sys::scePowerSetClockFrequency(222, 222, 111);
        }
        let mut esperado = 0;
        loop {
            sys::sceKernelDelayThread(10_000);
            esperado += 1;
            if SIMULA.load(Ordering::Relaxed) > 0 && SIMULA.fetch_sub(1, Ordering::Relaxed) == 1 {
                VUELVE.store(true, Ordering::Release);
            }
            durmio |= DORMIDA.load(Ordering::Acquire);
            if durmio {
                if VUELVE.swap(false, Ordering::AcqRel) {
                    break;
                }
            } else if esperado >= 100 {
                break; // se tocó el botón y no se durmió
            }
        }
        DORMIDA.store(false, Ordering::Release);
        crate::velocidad::poner();
        if durmio {
            // la tarjeta tarda en estar lista
            sys::sceKernelDelayThread(300_000);
            let (habia, abiertos) = crate::mezclador::reabrir();
            let (mut a, mut b) = ([0u8; 24], [0u8; 24]);
            crate::registro::linea(&[b"la consola se ha dormido y ha despertado: archivos del sonido ",
                crate::registro::num(abiertos as i64, &mut a), b" de ", crate::registro::num(habia as i64, &mut b)]);
        }
    }
    // si entretanto ha vuelto a dormirse, otra vuelta
    if DORMIDA.load(Ordering::Acquire) {
        return atender();
    }
    QUIETO.store(false, Ordering::Release);
    durmio
}

/// Guion de prueba (`Z n`): como si se durmiera un segundo, sin que valga ningún archivo del sonido.
pub fn simular() {
    SIMULA.store(100, Ordering::Relaxed);
    DORMIDA.store(true, Ordering::Release);
    QUIETO.store(true, Ordering::Release);
}
