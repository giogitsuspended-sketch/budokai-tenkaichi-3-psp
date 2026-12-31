//! Brillo del sol (glare): la pasada del GE (la lógica y los datos están en `glare.rs`).
//!
//! Original: StgGlare_Draw + GfxPost_DrawGlow (sys/gfxm_a.c). El cuadro (con el peso del alfa de la CLUT de
//! profundidad) se reduce a 256, 128 y 64 px, se difumina con 10 pasadas sobre la página de 64 x 64 y se suma al cuadro
//! teñido con el nivel del brillo (ALPHA 0x68, FIX 0x80: cuadro + brillo × nivel / 0x80).
//!
//! En la PSP, con dos páginas pequeñas de 16 bits (5650) en la VRAM libre:
//!   1. el cuadro (480 x 272) se reduce a 120 x 68 en la página A, con el peso `ALFA` (bilineal entre los 4 texels
//!      del centro de cada bloque de 4 x 4);
//!   2. A se reduce a 60 x 34 en la página B (bilineal: la media de cada bloque de 2 x 2);
//!   3. B se difumina sobre A (60 x 34): 4 muestras desplazadas un texel en diagonal, cada una × 1/4;
//!   4. A se estira a toda la pantalla (bilineal) y se suma al cuadro × nivel / 0x80, sin tocar su alfa.
//! Simplificaciones: el peso es `ALFA` en todo el cuadro (el juego da 0x80 al byte de profundidad 0xFF, el fondo más
//! lejano) y el difuminado es una pasada de 4 muestras en lugar de 10 pasadas.

use core::ffi::c_void;
use psp::sys::{
    self, BlendFactor, BlendOp, DisplayPixelFormat, GuPrimitive, GuState, MipmapLevel, TextureColorComponent,
    TextureEffect, TextureFilter, TextureMapMode, TexturePixelFormat, VertexType,
};

/// Página A (128 x 128, 5650): 120 x 68 tras la primera reducción y 60 x 34 tras el difuminado.
pub const A_ANCHO: i32 = 128;
/// Página B (64 x 64, 5650): 60 x 34.
pub const B_ANCHO: i32 = 64;

/// Las dos páginas: dirección para dibujar en ellas (desde 0 de la VRAM) y para leerlas como textura.
pub struct Paginas {
    pub a_dib: *mut c_void,
    pub a_tex: *const c_void,
    pub b_dib: *mut c_void,
    pub b_tex: *const c_void,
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

/// Sprite de destino `d` = [x0, y0, x1, y1) con la textura de `t` = [u0, v0, u1, v1), en tiras verticales cuyo trozo
/// de textura mide unos 64 texels (la caché de texturas del GE; ver `celshading_ge::TIRA`).
unsafe fn estirar(d: [f32; 4], t: [f32; 4], tiras: i32, color: u32) {
    unsafe {
        for i in 0..tiras {
            let (f0, f1) = (i as f32 / tiras as f32, (i + 1) as f32 / tiras as f32);
            let v = sys::sceGuGetMemory(2 * core::mem::size_of::<V>() as i32) as *mut V;
            if v.is_null() {
                return;
            }
            let x = |f: f32| d[0] + (d[2] - d[0]) * f;
            let u = |f: f32| t[0] + (t[2] - t[0]) * f;
            *v = V { u: u(f0), v: t[1], color, x: x(f0), y: d[1], z: 0.0 };
            *v.add(1) = V { u: u(f1), v: t[3], color, x: x(f1), y: d[3], z: 0.0 };
            sys::sceGuDrawArray(
                GuPrimitive::Sprites,
                VertexType::TEXTURE_32BITF | VertexType::COLOR_8888 | VertexType::VERTEX_32BITF
                    | VertexType::TRANSFORM_2D,
                2,
                core::ptr::null_mut(),
                v as *const c_void,
            );
        }
    }
}

unsafe fn textura(psm: TexturePixelFormat, lado: i32, ancho: i32, p: *const c_void) {
    unsafe {
        sys::sceGuTexMode(psm, 0, 0, 0);
        sys::sceGuTexImage(MipmapLevel::None, lado, lado, ancho, p);
        sys::sceGuTexFlush();
    }
}

/// La pasada sobre el cuadro en dibujo (`fb_dib` para dibujar, `fb_tex` como textura; 512 de ancho, 8888) con el
/// nivel `nivel` (glare::Glare) y el peso `alfa` (0x80 = 1). `mascara` = la máscara de píxel que había (la deja igual).
/// Va tras el escenario y antes de los peleadores (StgFx_DrawPre).
#[inline(never)]
pub unsafe fn dibujar(fb_dib: *mut c_void, fb_tex: *const c_void, p: &Paginas, nivel: i32, alfa: u8, mascara: u32) {
    if nivel <= 0 {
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
        // 1. cuadro -> A (120 x 68) con el peso del alfa de la CLUT (0x80 = 1 -> 255 en el color del vértice)
        let peso = (alfa as u32 * 2).min(255);
        sys::sceGuDrawBufferList(DisplayPixelFormat::Psm5650, p.a_dib, A_ANCHO);
        textura(TexturePixelFormat::Psm8888, 512, 512, fb_tex);
        estirar([0.0, 0.0, 120.0, 68.0], [0.0, 0.0, 480.0, 272.0], 8, 0xff00_0000 | peso * 0x01_0101);
        // 2. A -> B (60 x 34)
        sys::sceGuDrawBufferList(DisplayPixelFormat::Psm5650, p.b_dib, B_ANCHO);
        // el difuminado lee un texel fuera de los 60 x 34: a 0, como siempre (el aura a baja resolución usa esta memoria)
        if crate::aura_media::USADA {
            sys::sceGuDisable(GuState::Texture2D);
            crate::celshading_ge::sprites([0, 0, B_ANCHO, B_ANCHO], 0, 0, 0xff00_0000);
            sys::sceGuEnable(GuState::Texture2D);
        }
        textura(TexturePixelFormat::Psm5650, A_ANCHO, A_ANCHO, p.a_tex);
        estirar([0.0, 0.0, 60.0, 34.0], [0.0, 0.0, 120.0, 68.0], 2, 0xffff_ffff);
        // 3. B -> A (60 x 34) difuminado: 4 muestras en diagonal × 1/4, la primera sustituye y las demás suman
        sys::sceGuDrawBufferList(DisplayPixelFormat::Psm5650, p.a_dib, A_ANCHO);
        textura(TexturePixelFormat::Psm5650, B_ANCHO, B_ANCHO, p.b_tex);
        let cuarto = 0xff40_4040;
        for (i, (du, dv)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].into_iter().enumerate() {
            if i == 1 {
                sys::sceGuEnable(GuState::Blend);
                sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::Fix, BlendFactor::Fix, 0xff_ffff, 0xff_ffff);
            }
            estirar([0.0, 0.0, 60.0, 34.0], [du, dv, 60.0 + du, 34.0 + dv], 1, cuarto);
        }
        // 4. A -> cuadro (480 x 272) sumado × nivel / 0x80, sin escribir el alfa (stencil) del cuadro
        sys::sceGuDrawBufferList(DisplayPixelFormat::Psm8888, fb_dib, 512);
        textura(TexturePixelFormat::Psm5650, A_ANCHO, A_ANCHO, p.a_tex);
        let k = (nivel as u32 * 2).min(255) * 0x01_0101;
        sys::sceGuEnable(GuState::Blend);
        sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::Fix, BlendFactor::Fix, k, 0xff_ffff);
        sys::sceGuPixelMask(0xff00_0000);
        // tiras de 60 px de pantalla (7.5 texels de A): pocas y con la textura pequeña la caché no sufre
        estirar([0.0, 0.0, 480.0, 272.0], [0.0, 0.0, 60.0, 34.0], 8, 0xffff_ffff);
        // lo que había antes (main.rs: sin mezcla, prueba de profundidad, sin textura)
        sys::sceGuPixelMask(mascara);
        sys::sceGuDisable(GuState::Blend);
        sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
        sys::sceGuDisable(GuState::Texture2D);
        sys::sceGuTexFunc(TextureEffect::Replace, TextureColorComponent::Rgba);
        sys::sceGuTexWrap(sys::GuTexWrapMode::Repeat, sys::GuTexWrapMode::Repeat);
        sys::sceGuDepthMask(0);
        sys::sceGuEnable(GuState::DepthTest);
    }
}
