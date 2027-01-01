//! La vista desde debajo del agua (GfxWater_Draw, src/sys/gfxm_b.c, 0x108920 y 0x109324): con la cámara por debajo del nivel, la pantalla se
//! vuelve a dibujar en una rejilla de 10 x 6 vértices que ondula, teñida con el color del escenario. Es lo que oscurece a los luchadores.
//! Va sobre toda la escena y bajo el HUD. Fuera del agua no cuesta nada.
//!
//! Escrito por Claude a petición del usuario.
//!
//! El juego copia la pantalla a una página de 512 x 224. Aquí la copia va a la memoria de la profundidad, que a esas alturas del cuadro ya no
//! hace falta, a 480 x 272: la imagen no pierde nitidez y no se gasta más VRAM. Se deja borrada para lo que venga detrás.
//! No portado: el tinte según la distancia (StgDepthTint_Draw, lista 0x40 del escenario), que solo toca el fondo.

use core::ffi::c_void;
use psp::sys::{self, ClearBuffer, DisplayPixelFormat, GuPrimitive, GuState, MipmapLevel, TextureColorComponent, TextureEffect, TextureFilter,
    TextureMapMode, TexturePixelFormat, VertexType};

const COLS: usize = 10;
const FILAS: usize = 6;
/// La página del juego.
const W: f32 = 512.0;
const H: f32 = 224.0;

/// Color de la lista 0x90 del escenario (BtlStage_GetList90; archivo 0x171 + escenario), 0x80 = igual. Los mismos siete que `agua::nivel_juego`.
fn color(esc: u32) -> Option<[u32; 3]> {
    Some(match esc {
        2 => [0x78, 0xA3, 0xA6],
        10 => [0x50, 0x64, 0x6E],
        11 => [0x50, 0x5F, 0x7D],
        12 => [0x73, 0x82, 0x8E],
        14 => [0x64, 0x87, 0x8C],
        22 => [0x77, 0x84, 0x78],
        33 => [0x5A, 0x6E, 0xAA],
        _ => return None,
    })
}

/// GfxWaterLayer: las fases de las dos ondas.
pub struct Onda {
    f: [f32; 2],
}

impl Onda {
    pub const fn nueva() -> Onda {
        Onda { f: [0.0; 2] }
    }

    /// Una actualización de 30 Hz con la cámara bajo el agua.
    fn paso(&mut self) {
        for (f, v) in self.f.iter_mut().zip([0.06, 0.04]) {
            *f += v;
            if *f > core::f32::consts::PI {
                *f -= 2.0 * core::f32::consts::PI;
            }
        }
    }

    /// Cuánto se mueve la textura en (u, v), en texels de 512 x 224: una onda alrededor de cada centro, de 3 texels.
    fn mueve(&self, u: f32, v: f32) -> [f32; 2] {
        let mut d = [0.0; 2];
        for (f, c) in self.f.iter().zip([[W * 0.2, H * 0.2], [W * 0.8, H * 0.8]]) {
            let (x, y) = (u - c[0], v - c[1]);
            let r = crate::sqrt(x * x + y * y).max(1e-3);
            let s = unsafe { psp::math::sinf(f + r * 0.2) } * 3.0 / r;
            d[0] += s * x;
            d[1] += s * y;
        }
        d
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct V {
    u: f32,
    v: f32,
    color: u32,
    x: f32,
    y: f32,
    z: f32,
}

const FORMATO: VertexType = VertexType::from_bits_truncate(VertexType::TEXTURE_32BITF.bits()
    | VertexType::COLOR_8888.bits() | VertexType::VERTEX_32BITF.bits() | VertexType::TRANSFORM_2D.bits());

/// `hondo`: metros de la cámara bajo el nivel (negativo, fuera). `pagina`: la profundidad, para dibujar y para leer. `avanza`: toca actualización.
#[inline(never)]
pub unsafe fn dibujar(onda: &mut Onda, esc: u32, hondo: f32, avanza: bool, fb_dib: *mut c_void, fb_tex: *const c_void,
    pagina: (*mut c_void, *const c_void), mascara: u32) {
    if hondo <= 0.0 {
        return;
    }
    let Some(c) = color(esc) else { return };
    if avanza {
        onda.paso();
    }
    unsafe {
        sys::sceGuDisable(GuState::DepthTest);
        sys::sceGuDepthMask(1);
        sys::sceGuDisable(GuState::Lighting);
        sys::sceGuDisable(GuState::AlphaTest);
        sys::sceGuDisable(GuState::StencilTest);
        sys::sceGuDisable(GuState::Blend);
        sys::sceGuEnable(GuState::Texture2D);
        sys::sceGuTexMapMode(TextureMapMode::TextureCoords, 0, 0);
        sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgb);
        sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
        // la copia, en tiras de 32 (la caché de texturas del GE)
        sys::sceGuTexFilter(TextureFilter::Nearest, TextureFilter::Nearest);
        sys::sceGuPixelMask(0);
        sys::sceGuDrawBufferList(DisplayPixelFormat::Psm5650, pagina.0, 512);
        sys::sceGuTexMode(TexturePixelFormat::Psm8888, 0, 0, 0);
        sys::sceGuTexImage(MipmapLevel::None, 512, 512, 512, fb_tex);
        sys::sceGuTexFlush();
        const TIRAS: usize = 15;
        let v = sys::sceGuGetMemory((2 * TIRAS * core::mem::size_of::<V>()) as i32) as *mut V;
        for i in 0..TIRAS {
            for j in 0..2 {
                let (x, y) = (32.0 * (i + j) as f32, 272.0 * j as f32);
                *v.add(i * 2 + j) = V { u: x, v: y, color: 0xffff_ffff, x, y, z: 0.0 };
            }
        }
        sys::sceGuDrawArray(GuPrimitive::Sprites, FORMATO, 2 * TIRAS as i32, core::ptr::null_mut(), v as *const c_void);
        // la rejilla, sin tocar el alfa del cuadro. El color va al doble (0x80 = 1), como en el GS
        sys::sceGuDrawBufferList(DisplayPixelFormat::Psm8888, fb_dib, 512);
        sys::sceGuTexMode(TexturePixelFormat::Psm5650, 0, 0, 0);
        sys::sceGuTexImage(MipmapLevel::None, 512, 512, 512, pagina.1);
        sys::sceGuTexFlush();
        sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
        sys::sceGuEnable(GuState::Fragment2X);
        sys::sceGuPixelMask(0xff00_0000);
        let tinte = 0xff00_0000 | c[2] << 16 | c[1] << 8 | c[0];
        let (ku, kv) = (480.0 / W, 272.0 / H);
        let fila = |j: usize, i: usize| {
            let (u, v) = (W * i as f32 / (COLS - 1) as f32, H * j as f32 / (FILAS - 1) as f32);
            // la primera fila no ondula; los bordes no salen de la pantalla
            let d = if j == 0 { [0.0; 2] } else { onda.mueve(u, v) };
            V { u: ((u + d[0]) * ku).clamp(0.5, 479.5), v: ((v + d[1]) * kv).clamp(0.5, 271.5), color: tinte, x: u * ku, y: v * kv, z: 0.0 }
        };
        for j in 0..FILAS - 1 {
            let v = sys::sceGuGetMemory((2 * COLS * core::mem::size_of::<V>()) as i32) as *mut V;
            for i in 0..COLS {
                *v.add(i * 2) = fila(j, i);
                *v.add(i * 2 + 1) = fila(j + 1, i);
            }
            sys::sceGuDrawArray(GuPrimitive::TriangleStrip, FORMATO, 2 * COLS as i32, core::ptr::null_mut(), v as *const c_void);
        }
        sys::sceGuDisable(GuState::Fragment2X);
        sys::sceGuPixelMask(mascara);
        sys::sceGuDisable(GuState::Texture2D);
        sys::sceGuTexFunc(TextureEffect::Replace, TextureColorComponent::Rgba);
        sys::sceGuTexWrap(sys::GuTexWrapMode::Repeat, sys::GuTexWrapMode::Repeat);
        sys::sceGuDepthMask(0);
        sys::sceGuClearDepth(0);
        sys::sceGuClear(ClearBuffer::DEPTH_BUFFER_BIT);
        sys::sceGuEnable(GuState::DepthTest);
    }
}
