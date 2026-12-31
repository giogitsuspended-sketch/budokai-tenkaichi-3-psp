//! Desenfoque radial de la pantalla (StgBlur_Draw, src/battle/stg_c.c:1020-1213) en el GE: la distorsión del dash y de
//! los golpes de las secuencias. El cuadro se reduce a una página de trabajo, se mezcla tres veces consigo mismo algo
//! ampliado (2, 4 y 8 texels de una página de 256) y vuelve al cuadro en dos anillos alrededor del punto nítido: alfa 8
//! de 128 en el centro, 32 a medio camino y 128 en las esquinas, por la fuerza del efecto.
//!
//! Simplificación: las páginas de trabajo son de 120 x 68 (la A del brillo del sol, libre a estas alturas del cuadro, y
//! otra igual) en vez de 256 x 224: cabe en la VRAM y cada pasada pinta 8 160 píxeles.

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, DisplayPixelFormat, GuPrimitive, GuState, MipmapLevel, TextureColorComponent,
    TextureEffect, TextureFilter, TextureMapMode, TexturePixelFormat, VertexType};

/// Lado de las páginas (5650).
pub const LADO: i32 = 128;
const W: f32 = 120.0;
const H: f32 = 68.0;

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

/// Sprites en tiras verticales (la caché de texturas del GE) con las coordenadas `t` = [u0, v0, u1, v1].
unsafe fn estirar(d: [f32; 4], t: [f32; 4], tiras: usize, color: u32) {
    unsafe {
        let v = sys::sceGuGetMemory((2 * tiras * core::mem::size_of::<V>()) as i32) as *mut V;
        if v.is_null() {
            return;
        }
        for i in 0..tiras {
            for j in 0..2 {
                let f = (i + j) as f32 / tiras as f32;
                *v.add(i * 2 + j) = V { u: t[0] + (t[2] - t[0]) * f, v: t[1 + j * 2], color, x: d[0] + (d[2] - d[0]) * f,
                    y: d[1 + j * 2], z: 0.0 };
            }
        }
        sys::sceGuDrawArray(GuPrimitive::Sprites, FORMATO, 2 * tiras as i32, core::ptr::null_mut(), v as *const c_void);
    }
}

unsafe fn textura(psm: TexturePixelFormat, lado: i32, p: *const c_void) {
    unsafe {
        sys::sceGuTexMode(psm, 0, 0, 0);
        sys::sceGuTexImage(MipmapLevel::None, lado, lado, lado, p);
        sys::sceGuTexFlush();
    }
}

/// `a` y `b`: las dos páginas (dirección para dibujar y para leer). `fuerza` 0..1. `centro`: x e y de la dirección nítida
/// en la vista (−1..1, y hacia abajo). `mascara` = la máscara de píxel que había.
#[inline(never)]
pub unsafe fn dibujar(fb_dib: *mut c_void, fb_tex: *const c_void, a: (*mut c_void, *const c_void),
    b: (*mut c_void, *const c_void), fuerza: f32, centro: [f32; 2], mascara: u32) {
    if fuerza <= 0.0 {
        return;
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
        sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
        sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
        sys::sceGuPixelMask(0);
        let pantalla = [0.0, 0.0, 480.0, 272.0];
        let pagina = [0.0, 0.0, W, H];
        sys::sceGuDrawBufferList(DisplayPixelFormat::Psm5650, a.0, LADO);
        textura(TexturePixelFormat::Psm8888, 512, fb_tex);
        estirar(pagina, pantalla, 8, 0xffff_ffff);
        let mut pags = [a, b];
        for f in [1.0f32, 2.0, 4.0] {
            // grow = f * 2 texels por lado y el desplazamiento hacia el centro (shift 2), de 256 x 224 a 120 x 68
            let (kx, ky) = (f * 2.0 * W / 256.0, f * 2.0 * H / 224.0);
            let (dx, dy) = (centro[0] * kx, centro[1] * ky);
            sys::sceGuDrawBufferList(DisplayPixelFormat::Psm5650, pags[1].0, LADO);
            textura(TexturePixelFormat::Psm5650, LADO, pags[0].1);
            sys::sceGuDisable(GuState::Blend);
            estirar(pagina, pagina, 2, 0xffff_ffff);
            // color3: alfa 0x40 de 0x80, la mitad
            sys::sceGuEnable(GuState::Blend);
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::Fix, BlendFactor::Fix, 0x80_8080, 0x7f_7f7f);
            estirar(pagina, [kx + dx.max(0.0), ky + dy.max(0.0), W - kx + dx.min(0.0), H - ky + dy.min(0.0)], 2,
                0xffff_ffff);
            pags.swap(0, 1);
        }
        // de vuelta al cuadro: dos anillos de color interpolado, sin tocar su alfa (estarcido)
        sys::sceGuDrawBufferList(DisplayPixelFormat::Psm8888, fb_dib, 512);
        textura(TexturePixelFormat::Psm5650, LADO, pags[0].1);
        sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
        sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
        sys::sceGuPixelMask(0xff00_0000);
        let v = sys::sceGuGetMemory((20 * core::mem::size_of::<V>()) as i32) as *mut V;
        if !v.is_null() {
            let alfa = |x: f32| ((fuerza * x * 2.0).min(255.0) as u32) << 24 | 0xff_ffff;
            let (c0, c1, c2) = (alfa(8.0), alfa(32.0), alfa(128.0));
            let (cx, cy) = ((centro[0] * 0.5 + 0.5) * 480.0, (centro[1] * 0.5 + 0.5) * 272.0);
            let vt = |x: f32, y: f32, color: u32| V { u: x * 0.25, v: y * 0.25, color, x, y, z: 0.0 };
            for i in 0..5 {
                let (x, y) = [(0.0, 0.0), (480.0, 0.0), (480.0, 272.0), (0.0, 272.0)][i % 4];
                let (mx, my) = ((cx + x) * 0.5, (cy + y) * 0.5);
                *v.add(i * 2) = vt(cx, cy, c0);
                *v.add(i * 2 + 1) = vt(mx, my, c1);
                *v.add(10 + i * 2) = vt(mx, my, c1);
                *v.add(10 + i * 2 + 1) = vt(x, y, c2);
            }
            for k in 0..2 {
                sys::sceGuDrawArray(GuPrimitive::TriangleStrip, FORMATO, 10, core::ptr::null_mut(),
                    v.add(k * 10) as *const c_void);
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
