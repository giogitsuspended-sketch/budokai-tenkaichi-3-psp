//! Archivos de lo que se dibuja del mapa, abiertos una vez mientras se carga. Abrir un archivo de `assets/` cuesta unos 125 ms en la PSP real,
//! y no puede haber más de 10 abiertos en todo el programa.

use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, Ordering};
use psp::sys::{self, IoOpenFlags, IoWhence, SceUid};

pub const TEX: usize = 0;
pub const TEX2: usize = 1;
pub const MAPA: usize = 2;
pub const ARBOLES: usize = 3;
pub const OBJETOS: usize = 4;
pub const SUP: usize = 5;
pub const SUP_TEX: usize = 6;
const NOMBRES: [&[u8]; 7] = [b"_mapa_tex.bin", b"_mapa_tex2.bin", b"_mapa.bin", b"_arboles.bin", b"_obj.bin", b"_sup.bin", b"_sup_tex.bin"];

/// (descriptor, bytes) de cada archivo; -1 y 0 si no está.
static mut ARCHIVOS: [(i32, usize); 7] = [(-1, 0); 7];
/// Escenario abierto (-1: ninguno).
static mut ESC: i32 = -1;

/// «Map quality: Low» del menú: las texturas y la malla de `data/stages_low/` (Scripts/mapas_ligeros), que ocupan menos. Solo cambia lo que se
/// ve: las colisiones, los objetos y los caminos son los de siempre, y en una pelea entre dos consolas cada una puede llevar la suya.
static LIGEROS: AtomicBool = AtomicBool::new(false);

/// Antes de cargar ningún mapa.
#[allow(dead_code)]
pub fn poner_ligeros(si: bool) {
    LIGEROS.store(si, Ordering::Relaxed);
}

/// `assets/e04_mapa.bin` -> `data/stages_low/e04/e04_mapa.bin`, con su 0. None si ese archivo no tiene versión ligera.
fn ligera(ruta: &[u8]) -> Option<[u8; 64]> {
    let n = ruta.strip_prefix(b"assets/")?;
    let n = &n[..n.iter().position(|&c| c == 0).unwrap_or(n.len())];
    if n.len() < 4 || !NOMBRES[..=MAPA].contains(&&n[3..]) {
        return None;
    }
    let mut r = [0u8; 64];
    let mut k = 0;
    for t in [&b"data/stages_low/"[..], &n[..3], b"/", n] {
        r.get_mut(k..k + t.len())?.copy_from_slice(t);
        k += t.len();
    }
    (k < r.len()).then_some(r)
}

unsafe fn abrir_disco(esc: u8, nombre: &[u8]) -> SceUid {
    unsafe {
        let mut r = [0u8; 40];
        crate::escenario::ruta(&mut r, esc, nombre);
        // (un mod del jugador que cambie este mapa va por delante; si falta el ligero, el de siempre: los números de las texturas son los mismos)
        if let Some(l) = ligera(&r).filter(|_| LIGEROS.load(Ordering::Relaxed) && !crate::mods::de_otro(&r)) {
            let fd = crate::paquetes::abrir_suelto(l.as_ptr(), 0);
            if fd.0 >= 0 {
                return fd;
            }
        }
        crate::mods::abrir(r.as_ptr(), IoOpenFlags::RD_ONLY, 0)
    }
}

/// Abre los archivos de `esc` para cargarlo (nada si ya están). `cerrar` en cuanto acabe la carga.
pub unsafe fn abrir(esc: u8) {
    unsafe {
        if ESC == esc as i32 {
            return;
        }
        cerrar();
        for (a, n) in (*(&raw mut ARCHIVOS)).iter_mut().zip(NOMBRES) {
            let fd = abrir_disco(esc, n);
            *a = (fd.0.max(-1), if fd.0 >= 0 { sys::sceIoLseek32(fd, 0, IoWhence::End).max(0) as usize } else { 0 });
        }
        ESC = esc as i32;
    }
}

/// Los cierra; `tam` sigue valiendo.
pub unsafe fn cerrar() {
    unsafe {
        for a in (*(&raw mut ARCHIVOS)).iter_mut() {
            if a.0 >= 0 {
                sys::sceIoClose(SceUid(a.0));
            }
            a.0 = -1;
        }
        ESC = -1;
    }
}

pub fn tam(k: usize) -> usize {
    unsafe { (*(&raw const ARCHIVOS))[k].1 }
}

pub fn fd(k: usize) -> SceUid {
    SceUid(unsafe { (*(&raw const ARCHIVOS))[k].0 })
}

/// Lee el archivo `k` desde el principio en `buf`, a trozos: suelta la tarjeta entre uno y otro (la música también la usa). Los
/// bytes leídos.
pub unsafe fn leer(k: usize, buf: &mut [u8]) -> usize {
    const TROZO: usize = 64 * 1024;
    unsafe {
        if fd(k).0 < 0 || sys::sceIoLseek32(fd(k), 0, IoWhence::Set) != 0 {
            return 0;
        }
        let mut n = 0;
        while n < buf.len() {
            let l = sys::sceIoRead(fd(k), buf.as_mut_ptr().add(n) as *mut c_void, (buf.len() - n).min(TROZO) as u32);
            if l <= 0 {
                break;
            }
            n += l as usize;
        }
        n
    }
}

