//! La pasada del GE del brillo de los peleadores (la explicación está en `brillo.rs`).
//!
//! Original (GfxPost_DrawGlow): 512 x 448 -> 256 -> 128 -> 64 x 64, 10 pasadas de media de 2 x 2 (medio texel cada una,
//! unos 1,6 texels de 64 de desviación) y suma al cuadro. En la PSP, con páginas 8888 en la VRAM de otras pasadas:
//!   1. los píxeles de cada peso (prueba de alfa exacta sobre el cuadro, 4 muestras por bloque de 4 x 4) a 120 x 68;
//!   2. media de 2 x 2 a 60 x 34;
//!   3. 4 pasadas de medio texel en x y 2 en y: la misma desviación en pantalla;
//!   4. suma al cuadro, solo alrededor de los peleadores.

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, DisplayPixelFormat, GuPrimitive, GuState, MipmapLevel, TextureColorComponent,
    TextureEffect, TextureFilter, TextureMapMode, TexturePixelFormat, VertexType};

use crate::brillo::{Niveles, alfa, gris, zona};

/// Lado de la página A (120 x 68) y de las dos B (60 x 34), 8888.
const LADO_A: i32 = 128;
const LADO_B: i32 = 64;
/// Bytes de una página B: la segunda va detrás de la primera.
const TAM_B: usize = (LADO_B * LADO_B * 4) as usize;
/// Alcance del difuminado en píxeles de pantalla.
const MARGEN: i32 = 32;

/// Una página: dirección para dibujar en ella (desde 0 de la VRAM) y para leerla.
pub type Pagina = (*mut c_void, *const c_void);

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

/// Sprites de `d` = [x0, y0, x1, y1) con la textura a escala `k` y cada desplazamiento de `des`, en tiras de `tira` px.
unsafe fn sprites(d: [f32; 4], k: f32, des: &[[f32; 2]], tira: f32, color: u32) {
    unsafe {
        let mut n = ((d[2] - d[0]) / tira) as usize;
        if (n as f32) * tira < d[2] - d[0] {
            n += 1;
        }
        let v = sys::sceGuGetMemory((2 * n * des.len() * core::mem::size_of::<V>()) as i32) as *mut V;
        if v.is_null() {
            return;
        }
        let mut j = 0;
        for o in des {
            for i in 0..n {
                let (x0, x1) = (d[0] + i as f32 * tira, (d[0] + (i + 1) as f32 * tira).min(d[2]));
                for (x, y) in [(x0, d[1]), (x1, d[3])] {
                    *v.add(j) = V { u: x * k + o[0], v: y * k + o[1], color, x, y, z: 0.0 };
                    j += 1;
                }
            }
        }
        sys::sceGuDrawArray(GuPrimitive::Sprites, VertexType::TEXTURE_32BITF | VertexType::COLOR_8888
            | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_2D, j as i32, core::ptr::null_mut(), v as *const c_void);
    }
}

unsafe fn textura(lado: i32, p: *const c_void) {
    unsafe {
        sys::sceGuTexMode(TexturePixelFormat::Psm8888, 0, 0, 0);
        sys::sceGuTexImage(MipmapLevel::None, lado, lado, lado, p);
        sys::sceGuTexFlush();
    }
}

/// El brillo de los dos peleadores sobre el cuadro `fb`, con el alfa que dejó modelo.rs. `rects`: su rectángulo de
/// pantalla; `a`: página de 64 KB; `b`: página de 32 KB. Deja la máscara de píxel a 0, como el contorno.
#[inline(never)]
pub unsafe fn dibujar(fb: Pagina, rects: [Option<[i32; 4]>; 2], niveles: &[Niveles; 2], a: Pagina, b: Pagina) {
    let con = |l: usize| rects[l].filter(|_| niveles[l].hay());
    let Some(z) = zona((0..2).filter_map(con), MARGEN) else { return };
    unsafe {
        sys::sceGuDisable(GuState::DepthTest);
        sys::sceGuDepthMask(1);
        sys::sceGuDisable(GuState::Lighting);
        sys::sceGuDisable(GuState::StencilTest);
        sys::sceGuDisable(GuState::AlphaTest);
        sys::sceGuDisable(GuState::Blend);
        sys::sceGuDisable(GuState::Texture2D);
        sys::sceGuPixelMask(0);
        // 1. cada peso, de los píxeles que lo llevan en el alfa
        sys::sceGuDrawBufferList(DisplayPixelFormat::Psm8888, a.0, LADO_A);
        sprites([0.0, 0.0, 128.0, 72.0], 1.0, &[[0.0; 2]], 128.0, 0);
        sys::sceGuEnable(GuState::Texture2D);
        sys::sceGuTexMapMode(TextureMapMode::TextureCoords, 0, 0);
        sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
        sys::sceGuTexFilter(TextureFilter::Nearest, TextureFilter::Nearest);
        sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
        textura(512, fb.1);
        sys::sceGuEnable(GuState::AlphaTest);
        sys::sceGuEnable(GuState::Blend);
        sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::Fix, BlendFactor::Fix, 0xff_ffff, 0xff_ffff);
        for l in 0..2 {
            let Some(r) = con(l) else { continue };
            let d = [(r[0] / 4) as f32, (r[1] / 4) as f32, ((r[2] + 3) / 4) as f32, ((r[3] + 3) / 4) as f32];
            for (c, mascara, peso) in niveles[l].usados() {
                sys::sceGuAlphaFunc(sys::AlphaFunc::Equal, alfa(l, c) as i32, mascara);
                sprites(d, 4.0, &[[-1.5, -1.5], [1.5, -1.5], [-1.5, 1.5], [1.5, 1.5]], 16.0, gris(peso, 4));
            }
        }
        sys::sceGuDisable(GuState::AlphaTest);
        sys::sceGuDisable(GuState::Blend);
        // 2. a 60 x 34 (la media de cada bloque de 2 x 2) y 3. difuminado entre las dos páginas
        sys::sceGuTexFunc(TextureEffect::Replace, TextureColorComponent::Rgb);
        sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
        let mut p = [b, ((b.0 as usize + TAM_B) as *mut c_void, (b.1 as usize + TAM_B) as *const c_void)];
        let pagina = [0.0, 0.0, 62.0, 36.0];
        sys::sceGuDrawBufferList(DisplayPixelFormat::Psm8888, p[0].0, LADO_B);
        textura(LADO_A, a.1);
        sprites(pagina, 2.0, &[[0.0; 2]], 62.0, 0xffff_ffff);
        for o in [[0.5, 0.5], [-0.5, -0.5], [0.5, 0.0], [-0.5, 0.0]] {
            sys::sceGuDrawBufferList(DisplayPixelFormat::Psm8888, p[1].0, LADO_B);
            textura(LADO_B, p[0].1);
            sprites(pagina, 1.0, &[o], 62.0, 0xffff_ffff);
            p.swap(0, 1);
        }
        // 4. cuadro + brillo, sin tocar su alfa
        sys::sceGuDrawBufferList(DisplayPixelFormat::Psm8888, fb.0, 512);
        textura(LADO_B, p[0].1);
        sys::sceGuEnable(GuState::Blend);
        sys::sceGuPixelMask(0xff00_0000);
        sprites(z.map(|x| x as f32), 0.125, &[[0.0; 2]], 64.0, 0xffff_ffff);
        // lo que había (como celshading_ge::contorno al acabar)
        sys::sceGuPixelMask(0);
        sys::sceGuDisable(GuState::Blend);
        sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
        sys::sceGuAlphaFunc(sys::AlphaFunc::Greater, 0x20, 0xff);
        sys::sceGuDisable(GuState::Texture2D);
        sys::sceGuTexFunc(TextureEffect::Replace, TextureColorComponent::Rgba);
        sys::sceGuTexWrap(sys::GuTexWrapMode::Repeat, sys::GuTexWrapMode::Repeat);
        sys::sceGuDepthMask(0);
        sys::sceGuEnable(GuState::DepthTest);
    }
}
