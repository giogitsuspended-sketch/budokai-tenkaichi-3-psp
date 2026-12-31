//! Dibujo de las ondas de la pantalla (ScrWarp_BeginPacket + ScrWarp_Draw, src/battle/stg_b.c:1192-1453) en el GE: el
//! cuadro se copia reducido a una página y cada onda lo vuelve a pintar en dos tiras de 21 pares de vértices, con la
//! textura desplazada en la fila del medio. La lógica está en efectos/onda_pantalla.rs. Sin ondas no cuesta nada.
//!
//! Diferencia: la página es de 256 x 128 (la del juego, de 256 x 224): 64 KB, lo que queda libre en la VRAM. El cuadro
//! ocupa la página entera, así que el recorte de la textura repite sus cuatro bordes, como el GS_CLAMP_1 del juego.

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, DisplayPixelFormat, GuPrimitive, GuState, MipmapLevel, TextureColorComponent,
    TextureEffect, TextureFilter, TextureMapMode, TexturePixelFormat, VertexType};

use crate::onda_pantalla::{Ondas, DIRS, MAX};

pub const ANCHO: i32 = 256;
pub const ALTO: i32 = 128;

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

/// `pagina`: dirección para dibujar y para leer. `mascara` = la máscara de píxel que había.
#[inline(never)]
pub unsafe fn dibujar(ondas: &Ondas, fb_dib: *mut c_void, fb_tex: *const c_void, pagina: (*mut c_void, *const c_void),
    mascara: u32) {
    if !ondas.activas() {
        return;
    }
    let (ku, kv) = (ANCHO as f32 / 480.0, ALTO as f32 / 272.0);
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
        sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
        sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
        // la copia del cuadro
        sys::sceGuPixelMask(0);
        sys::sceGuDrawBufferList(DisplayPixelFormat::Psm5650, pagina.0, ANCHO);
        sys::sceGuTexMode(TexturePixelFormat::Psm8888, 0, 0, 0);
        sys::sceGuTexImage(MipmapLevel::None, 512, 512, 512, fb_tex);
        sys::sceGuTexFlush();
        const TIRAS: usize = 8;
        let v = sys::sceGuGetMemory((2 * TIRAS * core::mem::size_of::<V>()) as i32) as *mut V;
        for i in 0..TIRAS {
            for j in 0..2 {
                let x = 480.0 * (i + j) as f32 / TIRAS as f32;
                let y = 272.0 * j as f32;
                *v.add(i * 2 + j) = V { u: x, v: y, color: 0xffff_ffff, x: x * ku, y: y * kv, z: 0.0 };
            }
        }
        sys::sceGuDrawArray(GuPrimitive::Sprites, FORMATO, 2 * TIRAS as i32, core::ptr::null_mut(), v as *const c_void);
        // las ondas, sin tocar el alfa del cuadro (estarcido)
        sys::sceGuDrawBufferList(DisplayPixelFormat::Psm8888, fb_dib, 512);
        sys::sceGuTexMode(TexturePixelFormat::Psm5650, 0, 0, 0);
        sys::sceGuTexImage(MipmapLevel::None, ANCHO, ALTO, ANCHO, pagina.1);
        sys::sceGuTexFlush();
        sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
        sys::sceGuEnable(GuState::Blend);
        sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
        sys::sceGuPixelMask(0xff00_0000);
        const N: usize = (DIRS + 1) * 2;
        for i in 0..MAX {
            let Some(m) = ondas.malla(i) else { continue };
            let v = sys::sceGuGetMemory((2 * N * core::mem::size_of::<V>()) as i32) as *mut V;
            for j in 0..2 {
                for k in 0..=DIRS {
                    for l in 0..2 {
                        let (p, t) = (m.xy[k % DIRS][j + l], m.uv[k % DIRS][j + l]);
                        // alfa del GS (0x80 = 1); el color 0x80 deja la textura igual
                        let color = (m.alfa[j + l] * 2).min(255) << 24 | 0xff_ffff;
                        *v.add(j * N + k * 2 + l) = V { u: t[0] * ku, v: t[1] * kv, color, x: p[0], y: p[1], z: 0.0 };
                    }
                }
                sys::sceGuDrawArray(GuPrimitive::TriangleStrip, FORMATO, N as i32, core::ptr::null_mut(),
                    v.add(j * N) as *const c_void);
            }
        }
        sys::sceGuPixelMask(mascara);
        sys::sceGuDisable(GuState::Blend);
        sys::sceGuDisable(GuState::Texture2D);
        sys::sceGuTexFunc(TextureEffect::Replace, TextureColorComponent::Rgba);
        sys::sceGuTexWrap(sys::GuTexWrapMode::Repeat, sys::GuTexWrapMode::Repeat);
        sys::sceGuDepthMask(0);
        sys::sceGuEnable(GuState::DepthTest);
    }
}
