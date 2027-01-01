//! El dibujo de `letra.rs` con el GE, y la carga de `assets/menu_batalla.bin`.

use crate::Stats;
use crate::letra::{Estilo, Letra, Pegado, SY, r32};
use crate::texpack::{self, Paquete};
use core::ffi::c_void;
use psp::Align16;
use psp::sys::{self, GuPrimitive, IoOpenFlags, VertexType};

/// Entrada de la letra en el paquete (y de su primera paleta; las otras tres, detrás).
const T_LETRA: usize = 47;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V {
    pub u: i16,
    pub v: i16,
    pub color: u32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

const TIPO: VertexType = VertexType::from_bits_truncate(VertexType::TEXTURE_16BIT.bits() | VertexType::COLOR_8888.bits()
    | VertexType::VERTEX_32BITF.bits() | VertexType::TRANSFORM_2D.bits());

/// 0x80 es opaco.
fn rgba(c: [u8; 4]) -> u32 {
    c[0] as u32 | (c[1] as u32) << 8 | (c[2] as u32) << 16 | (c[3] as u32 * 2).min(255) << 24
}

/// Las ocho copias de FONT_SHADOW_OUTLINE8, en su orden.
const COPIAS: [(f32, f32); 8] =
    [(1.0, 2.0), (-1.0, 2.0), (1.0, -2.0), (-1.0, -2.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 2.0), (0.0, -2.0)];

/// Un sprite de esquinas (x0, y0)..(x1, y1) en la pantalla de 512 × 448; con las esquinas al revés sale en espejo.
/// El neutro del PS2 (0x80) es blanco.
#[allow(clippy::too_many_arguments)]
pub unsafe fn sprite(tex: &Paquete, img: usize, pal: usize, en: Pegado, r: [i32; 4], uv: [i32; 4], color: u32,
    st: &mut Stats) {
    unsafe {
        if !tex.usar(img, pal) {
            return;
        }
        let v = sys::sceGuGetMemory(2 * core::mem::size_of::<V>() as i32) as *mut V;
        // el GE quiere la primera esquina arriba a la izquierda: el espejo va en los texeles
        let (a, b) = ((r[0] > r[2]) as usize * 2, (r[1] > r[3]) as usize * 2);
        for k in [0, 2usize] {
            *v.add(k / 2) = V {
                u: uv[a ^ k] as i16,
                v: uv[(b ^ k) + 1] as i16,
                color,
                x: en.x(r[a ^ k] as f32),
                y: r[(b ^ k) + 1] as f32 * SY,
                z: 0.0,
            };
        }
        sys::sceGuDrawArray(GuPrimitive::Sprites, TIPO, 2, core::ptr::null(), v as *const c_void);
        st.llamadas += 1;
    }
}

impl Letra {
    /// Font_Print de una línea con `<PAD=…>`: devuelve la x en la que acaba. `x` es donde empieza.
    pub unsafe fn escribir(&self, tex: &Paquete, en: Pegado, x: i32, y: i32, e: &Estilo, s: &str, reloj: i32, st: &mut Stats)
        -> i32 {
        let (mut x, mut s) = (x, s);
        while !s.is_empty() {
            let (letras, resto) = s.split_at(s.find("<PAD=").unwrap_or(s.len()));
            x = unsafe { self.tramo(tex, en, x, y, e, letras, st) };
            s = resto;
            if let Some(r) = s.strip_prefix("<PAD=") {
                let (arg, fin) = r.split_at(r.find('>').unwrap_or(r.len()));
                x = unsafe { self.botones(tex, en, x, y, arg, e.color[3], reloj, st) };
                s = fin.strip_prefix('>').unwrap_or("");
            }
        }
        x
    }

    /// FontTag_Pad.
    #[allow(clippy::too_many_arguments)]
    unsafe fn botones(&self, tex: &Paquete, en: Pegado, x: i32, y: i32, arg: &str, alfa: u8, reloj: i32, st: &mut Stats)
        -> i32 {
        let (mut x, mut s) = (x, arg);
        while let Some(b) = self.boton(s) {
            let f = b.fotograma(reloj);
            let porfila = tex.entrada(b.tex).map_or(1, |t| (t.w / b.celda).max(1));
            let (u, v) = (f % porfila * b.celda, f / porfila * b.celda);
            unsafe {
                sprite(tex, b.tex, b.tex, en, [x, y - 6, x + b.celda, y - 6 + b.celda], [u, v, u + b.celda, v + b.celda],
                    0xFF_FFFF | (alfa as u32 * 2).min(255) << 24, st);
            }
            x += b.avance;
            s = s.char_indices().nth(b.letras).map_or("", |(i, _)| &s[i..]);
        }
        x
    }

    /// Las letras seguidas de una línea, con sus sombras: una llamada por paleta.
    #[allow(clippy::too_many_arguments)]
    unsafe fn tramo(&self, tex: &Paquete, en: Pegado, x: i32, y: i32, e: &Estilo, s: &str, st: &mut Stats) -> i32 {
        let copias = if e.sombra[3] == 0 { 0 } else { COPIAS.len() };
        let (mut x, mut resto) = (x, s);
        while let Some((hoja, pal)) = resto.chars().find_map(|c| self.glifo(c)).map(|g| (g.hoja, g.pal)) {
            let fin = resto.char_indices().find(|&(_, c)| self.glifo(c).is_some_and(|g| (g.hoja, g.pal) != (hoja, pal)))
                .map_or(resto.len(), |(i, _)| i);
            let (ya, sigue) = resto.split_at(fin);
            resto = sigue;
            let n = ya.chars().filter(|&c| self.glifo(c).is_some()).count() * (copias + 1) * 2;
            unsafe {
                let puesta = match hoja {
                    0 => tex.usar(T_LETRA, T_LETRA + pal),
                    _ => (*(&raw const HOJAS))[hoja - 1].as_ref().is_some_and(|t| t.usar(0, pal)),
                };
                if !puesta {
                    return x;
                }
                let v = sys::sceGuGetMemory((n * core::mem::size_of::<V>()) as i32) as *mut V;
                let mut k = 0;
                for g in ya.chars().filter_map(|c| self.glifo(c)) {
                    let (w, h) = ((g.w as f32 * e.esc.0) as i32, (g.h as f32 * e.esc.1) as i32);
                    for i in 0..=copias {
                        let ((dx, dy), color) = if i < copias { (COPIAS[i], e.sombra) } else { ((0.0, 0.0), e.color) };
                        for (cx, cy) in [(0, 0), (1, 1)] {
                            *v.add(k) = V {
                                u: g.u + cx * g.w as i16,
                                v: g.v + cy * g.h as i16,
                                color: rgba(color),
                                x: en.x((x + cx as i32 * w) as f32 + dx),
                                y: ((y + cy as i32 * h) as f32 + dy) * SY,
                                z: 0.0,
                            };
                            k += 1;
                        }
                    }
                    x += w + e.sep;
                }
                sys::sceGuDrawArray(GuPrimitive::Sprites, TIPO, n as i32, core::ptr::null(), v as *const c_void);
                st.llamadas += 1;
            }
        }
        x
    }
}

/// Las hojas de `EXTRAS`.
static mut HOJAS: [Option<Paquete>; 2] = [None, None];

/// Las letras del idioma que no tiene la del juego: `letra_idioma.bin` en `k` 0 y `letra_historia_<n>.bin` en `k` 1 (MenuPSP/Scripts/letras_idioma.py: "FNT1",
/// u32 bytes, u32 glifos, u32 dónde; un paquete BT3T ya reordenado, y los glifos). Si no está el archivo, no hay más letras. Se quedan en memoria.
pub unsafe fn cargar_extra(k: usize, ruta: &[u8]) {
    unsafe {
        let mut c = [0u8; 16];
        if !crate::leer_trozo(ruta, 0, &mut c) || &c[..4] != b"FNT1" {
            return;
        }
        let (tam, n, o) = (r32(&c, 4), r32(&c, 8), r32(&c, 12));
        if tam > 256 * 1024 || o < 32 || o + 6 * n > tam {
            return;
        }
        let uid = sys::sceKernelAllocPartitionMemory(sys::SceSysMemPartitionId::SceKernelPrimaryUserPartition, b"letra\0".as_ptr(), sys::SceSysMemBlockTypes::High,
            tam as u32, core::ptr::null_mut());
        if uid.0 < 0 {
            crate::registro::linea(&[b"letra del idioma: sin memoria"]);
            return;
        }
        let b: &'static mut [u8] = core::slice::from_raw_parts_mut(sys::sceKernelGetBlockHeadAddr(uid) as *mut u8, tam);
        let t = if crate::leer_trozo(ruta, 0, b) { texpack::desde_memoria(&b[16..o]) } else { None };
        let Some(t) = t else {
            sys::sceKernelFreePartitionMemory(uid);
            return;
        };
        sys::sceKernelDcacheWritebackRange(b.as_ptr() as *const c_void, tam as u32);
        (*(&raw mut HOJAS))[k & 1] = Some(t);
        (*(&raw mut crate::letra::EXTRAS))[k & 1] = &b[o..o + 6 * n];
    }
}

/// `menu_batalla.bin`, 127200 bytes.
static mut DATOS: Align16<[u8; 125 * 1024]> = Align16([0; 125 * 1024]);

/// Lee el archivo una vez, al arrancar. None: sin él, el combate va con los avisos de texto de siempre.
pub unsafe fn cargar() -> Option<(Letra, Paquete)> {
    unsafe {
        let b: &'static mut [u8] = &mut (*(&raw mut DATOS)).0;
        let fd = crate::lector::abrir(b"assets/menu_batalla.bin\0".as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return None;
        }
        let n = crate::lector::leer(fd, b.as_mut_ptr() as *mut c_void, b.len() as u32).max(0) as usize;
        crate::lector::cerrar(fd);
        let b = &mut b[..n];
        if n < 32 || &b[..4] != b"MBAT" {
            return None;
        }
        cargar_extra(0, b"assets/letra_idioma.bin\0");
        let (a, z) = (r32(b, 8), r32(b, 12));
        if a >= z || z > n {
            return None;
        }
        texpack::desde_memoria(&b[a..z])?;
        texpack::swizzlear(&mut b[a..z]);
        sys::sceKernelDcacheWritebackRange(b.as_ptr() as *const c_void, n as u32);
        let b: &'static [u8] = b;
        Some((Letra::de(b)?, texpack::desde_memoria(&b[a..z])?))
    }
}
