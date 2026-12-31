//! Bloque de cuerpo del personaje (`assets/c<pers>_cuerpo.bin`, export_psp_cuerpo.py): las partes con las que el
//! juego comprueba si un golpe toca el cuerpo (BobjBodyData / BobjBodyPart, include/battle/bobj_a.h; BtlObjBody_Init,
//! BtlObjBody_UpdateParts, BtlBodyHit_TestVolumes). Solo se cargan y se leen: el combate todavía no las usa (ver
//! Docs/port/VOLUMENES_GOLPE.md).

use core::ffi::c_void;
use psp::sys::{self, IoOpenFlags};

/// Partes como mucho (Goku y Gohan tienen 22, Goku (Early) 21).
pub const MAX_PARTES: usize = 32;
const REG: usize = 0x1D0;

/// Una parte del cuerpo, en unidades del juego (-Y arriba), tal como la deja el modelo.
#[derive(Clone, Copy, Default)]
#[allow(dead_code)] // los campos los leerá el combate (volúmenes de golpe)
pub struct Parte {
    /// Nodo del modelo al que va pegada (+0x04).
    pub nodo: u32,
    /// Centro en el espacio del modelo (+0x10); menos el origen del hueso es el centro en el espacio del nodo.
    pub centro: [f32; 3],
    /// Componente w del centro (+0x1C): Vec3_Sub la conserva y Mtx_MulVec4 la usa para la traslación del nodo
    /// (BtlObjBody_UpdateParts). 1 en todas las partes de los datos.
    pub centro_w: f32,
    /// Radio de la esfera de la parte (+0x30; su cuadrado en +0x34): la que prueban los disparos
    /// (EftDet_SpheresVsFighter).
    pub radio: f32,
    /// Semiejes de la caja orientada (de sus esquinas locales, BobjObb.local en +0x40 + 0x90).
    pub semiejes: [f32; 3],
}

/// Las partes de cada lado (0 el jugador, 1 el rival): cada luchador se golpea en su propio cuerpo.
static mut PARTES: [[Parte; MAX_PARTES]; 2] =
    [[Parte { nodo: 0, centro: [0.0; 3], centro_w: 0.0, radio: 0.0, semiejes: [0.0; 3] }; MAX_PARTES]; 2];
static mut N: [usize; 2] = [0; 2];
/// Búfer de lectura (estático: 15 KB no caben con holgura en la pila).
static mut BUF: [u8; 0x10 + REG * MAX_PARTES] = [0; 0x10 + REG * MAX_PARTES];
/// Cabecera +0x04 del bloque (f32; BtlObjBody_Init la copia en body->unkA0).
static mut CABECERA_04: [f32; 2] = [0.0; 2];

fn u32le(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
fn f32le(b: &[u8], o: usize) -> f32 {
    f32::from_bits(u32le(b, o))
}

/// Lee `assets/c<pers>_cuerpo.bin`. Devuelve cuántas partes leyó (0 sin el archivo o si no tiene la forma esperada).
pub unsafe fn cargar(lado: usize, chara: u32) -> usize {
    unsafe {
        let lado = lado.min(1);
        N[lado] = 0;
        CABECERA_04[lado] = 0.0;
        let mut ruta = [0u8; 32];
        crate::modelo::ruta_txt(&mut ruta, chara, b"_cuerpo.bin");
        let fd = crate::lector::abrir(ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return 0;
        }
        let b = &mut *(&raw mut BUF);
        let n = crate::lector::leer(fd, b.as_mut_ptr() as *mut c_void, b.len() as u32);
        crate::lector::cerrar(fd);
        if n <= 0 {
            return 0;
        }
        let n = n as usize;
        let t = &mut (*(&raw mut PARTES))[lado];
        let mut o = 0x10;
        let mut k = 0;
        while o + REG <= n && k < MAX_PARTES {
            let flags = u32le(b, o);
            let mut semiejes = [0.0f32; 3];
            for e in 0..8 {
                let q = o + 0x40 + 0x90 + e * 16;
                for a in 0..3 {
                    let v = f32le(b, q + a * 4);
                    let v = if v < 0.0 { -v } else { v };
                    if v > semiejes[a] {
                        semiejes[a] = v;
                    }
                }
            }
            t[k] = Parte {
                nodo: u32le(b, o + 4),
                centro: [f32le(b, o + 0x10), f32le(b, o + 0x14), f32le(b, o + 0x18)],
                centro_w: f32le(b, o + 0x1C),
                radio: f32le(b, o + 0x30),
                semiejes,
            };
            k += 1;
            if flags & 1 != 0 {
                N[lado] = k;
                CABECERA_04[lado] = f32le(b, 4);
                return k;
            }
            o += REG;
        }
        0 // sin la parte final: el archivo no tiene la forma esperada
    }
}

/// BtlCharApi_GetRadius (src/battle/btl_capi_a.c:879) en metros: el radio del personaje (+0xC de sus parámetros
/// generales, `c<pers>_param.bin`) o, si no es positivo, 1.8 × el +0x04 del bloque de cuerpo. Es el que separa a los
/// dos
/// luchadores (BtlMove_PushOut) y el de los teletransportes junto al rival. Sin los archivos, 0.45.
pub fn radio(lado: usize, param: f32) -> f32 {
    let c = cabecera_04(lado);
    if param > 0.0 {
        param * 0.1
    } else if c > 0.0 {
        c * 0.18
    } else {
        0.45
    }
}

/// Las partes del lado `lado` leídas por `cargar`.
#[allow(dead_code)] // las usará el combate (volúmenes de golpe)
pub fn partes(lado: usize) -> &'static [Parte] {
    unsafe {
        let t = &(*(&raw const PARTES))[lado.min(1)];
        &t[..N[lado.min(1)]]
    }
}

/// Cabecera +0x04 del bloque.
#[allow(dead_code)]
pub fn cabecera_04(lado: usize) -> f32 {
    unsafe { CABECERA_04[lado.min(1)] }
}
