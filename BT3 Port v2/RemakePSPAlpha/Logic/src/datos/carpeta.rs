//! La carpeta del programa para los hilos creados. En la PSP real cada hilo tiene su carpeta actual y uno nuevo no tiene ninguna:
//! no puede abrir rutas relativas. El arranque de rust-psp se la pone solo al principal, con la ruta del EBOOT que recibe como
//! argumento, y no la deja en ningún sitio: el sistema la copia en lo alto de la pila del hilo principal, y de ahí se saca.
//!
//! Con ella los hilos abren sus archivos (unos 125 ms cada uno en `assets/`) sin parar la imagen.

use core::mem::MaybeUninit;
use core::sync::atomic::{AtomicBool, Ordering};
use psp::sys;

const LARGO: usize = 256;
static mut RUTA: [u8; LARGO] = [0; LARGO];
static HAY: AtomicBool = AtomicBool::new(false);

/// En el hilo principal, al arrancar.
#[inline(never)]
pub unsafe fn buscar() {
    unsafe {
        let mut i: sys::SceKernelThreadInfo = MaybeUninit::zeroed().assume_init();
        i.size = core::mem::size_of::<sys::SceKernelThreadInfo>();
        if sys::sceKernelReferThreadStatus(sys::SceUid(sys::sceKernelGetThreadId()), &mut i) < 0 || i.stack.is_null() {
            return;
        }
        const ALTO: usize = 1024;
        let fin = i.stack as usize + i.stack_size as usize;
        // copia: la pila está en uso
        let mut b = [0u8; ALTO];
        for (k, x) in b.iter_mut().enumerate() {
            *x = core::ptr::read_volatile((fin - ALTO + k) as *const u8);
        }
        if let Some(r) = carpeta_de(&b) {
            let ruta = &mut *(&raw mut RUTA);
            ruta[..r.len()].copy_from_slice(r);
        }
    }
}

/// La carpeta (con su barra) de la primera ruta absoluta de `b`: `ms0:/.../EBOOT.PBP` y un 0.
fn carpeta_de(b: &[u8]) -> Option<&[u8]> {
    let dos = b.windows(2).position(|w| w == b":/")?;
    let ini = b[..dos].iter().rposition(|c| !c.is_ascii_alphanumeric()).map_or(0, |k| k + 1);
    let fin = dos + b[dos..].iter().position(|&c| c == 0)?;
    let barra = b[..fin].iter().rposition(|&c| c == b'/')?;
    let r = &b[ini..=barra];
    (ini < dos && r.len() < LARGO).then_some(r)
}

/// En cada hilo creado, antes de abrir nada. Falso si no se puede; se comprueba abriendo un archivo que siempre está.
pub unsafe fn poner() -> bool {
    unsafe {
        if (*(&raw const RUTA))[0] == 0 || sys::sceIoChdir(&raw const RUTA as *const u8) < 0 {
            return false;
        }
        let fd = crate::mods::abrir(b"assets/roster.bin\0".as_ptr(), sys::IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return false;
        }
        sys::sceIoClose(fd);
        HAY.store(true, Ordering::Release);
        true
    }
}

/// En un hilo creado: solo entra en la carpeta, sin comprobarlo abriendo nada.
pub unsafe fn ir() {
    unsafe {
        if (*(&raw const RUTA))[0] != 0 {
            sys::sceIoChdir(&raw const RUTA as *const u8);
        }
    }
}

/// ¿Pueden abrir archivos los hilos?
pub fn hay() -> bool {
    HAY.load(Ordering::Acquire)
}
