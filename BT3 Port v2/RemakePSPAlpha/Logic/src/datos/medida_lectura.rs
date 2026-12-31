//! Medida temporal (Docs/port/DECORADO_TRANSFORMACION_PLAN.md, tarea 1): cuánto tarda la Memory Stick en leer los archivos
//! que se soltarían de un mapa, con un combate y la música en marcha. Clave `medir_lectura = si` de pruebas.txt; el resultado,
//! en registro.txt y medida_lectura.txt.
//!
//! El bucle principal abre cada archivo (un hilo creado no tiene carpeta actual y no puede abrir rutas relativas) y un hilo con la
//! prioridad del lector de formas lo lee a trozos de 64 KB en un búfer que nadie usa.

use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};
use psp::sys::{self, IoOpenFlags, SceUid};

use crate::registro::{self, num};

const TROZO: usize = 64 * 1024;
/// El mapa que menos soltaría (Ruined Earth) y el que más (World Tournament).
const MAPAS: [u8; 2] = [15, 4];
const VUELTAS: usize = 3;
const PARTES: [&[u8]; 7] = [b"_mapa_tex.bin", b"_mapa_tex2.bin", b"_mapa.bin", b"_arboles.bin", b"_obj.bin", b"_sup.bin", b"_sup_tex.bin"];
/// Cuadros de combate antes de empezar.
const ASIENTA: u32 = 180;

/// El búfer de lectura, alineado a 64 (0: sin pedir). Se pide al medir: fijo, quitaba 64 KB a todos los combates.
static BUF: AtomicU32 = AtomicU32::new(0);

unsafe fn bufer() -> u32 {
    let b = BUF.load(Ordering::Relaxed);
    if b != 0 {
        return b;
    }
    let uid = unsafe {
        sys::sceKernelAllocPartitionMemory(sys::SceSysMemPartitionId::SceKernelPrimaryUserPartition, b"medida\0".as_ptr(),
            sys::SceSysMemBlockTypes::High, TROZO as u32 + 64, core::ptr::null_mut())
    };
    if uid.0 < 0 {
        return 0;
    }
    let b = (unsafe { sys::sceKernelGetBlockHeadAddr(uid) } as u32 + 63) & !63;
    BUF.store(b, Ordering::Relaxed);
    b
}

/// Archivo que lee el hilo (-1: nada que leer; lo pone a -1 al acabar y cerrar).
static FD: AtomicI32 = AtomicI32::new(-1);
static ERROR: AtomicBool = AtomicBool::new(false);
static BYTES: AtomicU32 = AtomicU32::new(0);
static TROZO_PEOR: AtomicU32 = AtomicU32::new(0);

struct Estado {
    hilo: i32,
    espera: u32,
    vuelta: usize,
    parte: usize,
    empezada: bool,
    t0: i64,
    /// microsegundos abriendo archivos
    abrir: i64,
    /// momento del cuadro anterior y el cuadro más largo
    antes: i64,
    cuadro: i64,
    fin: bool,
}
static mut E: Estado = Estado { hilo: -1, espera: 0, vuelta: 0, parte: 0, empezada: false, t0: 0, abrir: 0, antes: 0, cuadro: 0, fin: false };

unsafe extern "C" fn hilo(_n: usize, _p: *mut c_void) -> i32 {
    loop {
        unsafe {
            let fd = FD.load(Ordering::Acquire);
            if fd < 0 {
                sys::sceKernelSleepThread();
                continue;
            }
            let buf = bufer();
            loop {
                if buf == 0 {
                    ERROR.store(true, Ordering::Relaxed);
                    break;
                }
                let t = sys::sceKernelGetSystemTimeWide();
                let n = sys::sceIoRead(SceUid(fd), buf as *mut c_void, TROZO as u32);
                TROZO_PEOR.fetch_max((sys::sceKernelGetSystemTimeWide() - t) as u32, Ordering::Relaxed);
                if n < 0 {
                    ERROR.store(true, Ordering::Relaxed);
                }
                if n <= 0 {
                    break;
                }
                BYTES.fetch_add(n as u32, Ordering::Relaxed);
            }
            sys::sceIoClose(SceUid(fd));
            FD.store(-1, Ordering::Release);
        }
    }
}

fn anotar(t: &[&[u8]]) {
    registro::linea(t);
    registro::anadir_a(b"medida_lectura.txt\0", t);
}

/// Un cuadro de la medida. Devuelve la vuelta en curso (de 1 a `TOTAL`), o None cuando ha acabado.
pub const TOTAL: usize = MAPAS.len() * VUELTAS;
pub unsafe fn paso() -> Option<usize> {
    unsafe {
        let e = &mut *(&raw mut E);
        if e.fin {
            return None;
        }
        let ahora = sys::sceKernelGetSystemTimeWide();
        if e.espera < ASIENTA {
            e.espera += 1;
            e.antes = ahora;
            return Some(1);
        }
        if e.hilo < 0 {
            let id = sys::sceKernelCreateThread(b"medida\0".as_ptr(), hilo, 0x28, 0x2000, sys::ThreadAttributes::USER, core::ptr::null_mut());
            if id.0 < 0 || sys::sceKernelStartThread(id, 0, core::ptr::null_mut()) < 0 {
                anotar(&[b"lectura: no se pudo crear el hilo"]);
                e.fin = true;
                return None;
            }
            e.hilo = id.0;
        }
        if e.empezada {
            e.cuadro = e.cuadro.max(ahora - e.antes);
        }
        e.antes = ahora;
        if FD.load(Ordering::Acquire) >= 0 {
            return Some(e.vuelta + 1);
        }
        if !e.empezada {
            (e.empezada, e.parte, e.t0, e.abrir, e.cuadro) = (true, 0, ahora, 0, 0);
            BYTES.store(0, Ordering::Relaxed);
            TROZO_PEOR.store(0, Ordering::Relaxed);
            ERROR.store(false, Ordering::Relaxed);
        }
        let esc = MAPAS[e.vuelta % MAPAS.len()];
        if e.parte < PARTES.len() {
            let mut r = [0u8; 40];
            crate::escenario::ruta(&mut r, esc, PARTES[e.parte]);
            e.parte += 1;
            let t = sys::sceKernelGetSystemTimeWide();
            let fd = crate::mods::abrir(r.as_ptr(), IoOpenFlags::RD_ONLY, 0);
            e.abrir += sys::sceKernelGetSystemTimeWide() - t;
            if fd.0 >= 0 {
                FD.store(fd.0, Ordering::Release);
                sys::sceKernelWakeupThread(SceUid(e.hilo));
            }
            return Some(e.vuelta + 1);
        }
        let us = (ahora - e.t0).max(1);
        let kb = BYTES.load(Ordering::Relaxed) as i64 / 1024;
        let mut b = [[0u8; 24]; 8];
        let [b0, b1, b2, b3, b4, b5, b6, b7] = &mut b;
        anotar(&[b"lectura e", num(esc as i64, b0), b" vuelta ", num((e.vuelta / MAPAS.len() + 1) as i64, b1), b": ", num(kb, b2),
            b" KB en ", num(us / 1000, b3), b" ms, ", num(kb * 1_000_000 / us, b4), b" KB/s, abrir ", num(e.abrir / 1000, b5),
            b" ms, trozo peor ", num(TROZO_PEOR.load(Ordering::Relaxed) as i64 / 1000, b6), b" ms, cuadro peor ",
            num(e.cuadro / 1000, b7), if ERROR.load(Ordering::Relaxed) { b" ms, CON ERRORES" as &[u8] } else { b" ms" }]);
        e.vuelta += 1;
        e.empezada = false;
        if e.vuelta == TOTAL {
            anotar(&[b"lectura: fin"]);
            e.fin = true;
            return None;
        }
        Some(e.vuelta + 1)
    }
}
