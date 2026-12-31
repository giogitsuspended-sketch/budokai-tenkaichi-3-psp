//! Velocidad de la CPU: 333 MHz, o la de los ajustes de la PSP del menú («Clock»: 222, 333 o 443). Claude para mofazz.
//!
//! 443 es del firmware ARK-5, que sube el PLL por encima de lo que da scePower; aquí solo se le pide (sctrlHENSetSpeed). En otro
//! firmware se queda en 333. ARK no baja de ahí hasta salir del programa, y no lo quita al dormirse la consola, que se puede apagar
//! de golpe: por encima de 333 no se la deja dormir (también si la velocidad la ha puesto el propio ARK).

use core::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use psp::sys;

static MHZ: AtomicI32 = AtomicI32::new(333);
static PASADO: AtomicBool = AtomicBool::new(false);

/// sctrlHENSetSpeed y sctrlHENGetSpeed, si las hay (las importa traspaso.rs, en la copia que se abre desde el menú).
pub type Ark = (unsafe extern "C" fn(i32, i32), unsafe extern "C" fn() -> i32);
static mut ARK: Option<Ark> = None;

/// Por encima de 333: no se duerme ni se toca la velocidad.
pub fn pasado() -> bool {
    PASADO.load(Ordering::Relaxed)
}

/// La de los ajustes; antes de esto y sin menú, 333.
#[allow(dead_code)]
pub fn elegir(mhz: i32, ark: Option<Ark>) {
    MHZ.store(mhz, Ordering::Relaxed);
    unsafe { ARK = ark };
    poner();
    let (mut a, mut b) = ([0u8; 24], [0u8; 24]);
    let hay = unsafe { velocidad() };
    crate::registro::linea(&[b"reloj: pedidos ", crate::registro::num(mhz as i64, &mut a), b" MHz, hay ", crate::registro::num(hay as i64, &mut b),
        if pasado() { b" (la consola no se duerme)" } else { b"" }]);
}

unsafe fn velocidad() -> i32 {
    unsafe {
        let s = sys::scePowerGetCpuClockFrequencyInt();
        (*(&raw const ARK)).map_or(s, |a| Some((a.1)()).filter(|v| (0..1000).contains(v)).unwrap_or(0).max(s))
    }
}

/// Al arrancar y al despertar.
pub fn poner() {
    unsafe {
        let mhz = MHZ.load(Ordering::Relaxed);
        if mhz == 222 {
            sys::scePowerSetClockFrequency(222, 222, 111);
        } else {
            sys::scePowerSetClockFrequency(333, 333, 166);
        }
        if let Some(a) = (*(&raw const ARK)).filter(|_| mhz > 333 && velocidad() <= 333) {
            (a.0)(mhz, mhz / 2);
        }
        if velocidad() > 340 && !PASADO.swap(true, Ordering::Relaxed) {
            sys::scePowerLock(0);
        }
    }
}
