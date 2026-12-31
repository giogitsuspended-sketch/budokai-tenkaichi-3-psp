//! Desenfoque de lo lejano en el combate. No es del juego (petición del usuario); escrito por Claude.
//!
//! Va tras el escenario y antes de los peleadores: ellos, sus sombras, los efectos y el HUD se dibujan después y quedan nítidos, sin
//! cerco. El cuadro se reduce a la mitad en la VRAM y vuelve con un rectángulo puesto a la profundidad de `DESDE`: la prueba de profundidad del GE deja pasar solo lo que está más lejos. Sin mezcla (salvo con `LEVE`), sin geometría y sin trabajo de CPU.

use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, Ordering};
use psp::sys::{self, BlendFactor, BlendOp, DisplayPixelFormat, GuPrimitive, GuState, MipmapLevel, TextureColorComponent, TextureEffect, TextureFilter,
    TextureMapMode, TexturePixelFormat, VertexType};

/// Metros (en profundidad de la vista) desde los que se ve borroso.
const DESDE: f32 = 35.0;
/// La página (5650).
const ANCHO: i32 = 256;
const ALTO: i32 = 136;
/// Dónde empieza dentro de la página del aura: al final. Lejos de la del brillo del sol (glare_ge.rs), que lee un texel fuera de lo suyo,
/// y con otra dirección que la del aura: con la misma y el mismo ancho, PPSSPP las confundía en el primer cuadro de una carga.
const AQUI: usize = 0xF000;
const _: () = assert!(AQUI + (ANCHO * ALTO * 2) as usize <= crate::aura_media::BYTES);

/// «Blur» de los ajustes de la PSP (MenuPSP/Logic/combate/traspaso.rs).
static PEDIDO: AtomicBool = AtomicBool::new(true);
#[allow(dead_code)]
pub fn pedir(si: bool) {
    PEDIDO.store(si, Ordering::Relaxed);
}
/// «Blur: Low», el de «Preset: Fidelity»: casi no se nota. Lo borroso se mezcla a 0,1 con lo nítido (lo eligió el usuario).
static LEVE: AtomicBool = AtomicBool::new(false);
const FUERZA_LEVE: u32 = 0x1A;      // 0,1 de 255
#[allow(dead_code)]
pub fn pedir_leve() {
    LEVE.store(true, Ordering::Relaxed);
    pedir(true);
}
pub fn pedido() -> bool {
    PEDIDO.load(Ordering::Relaxed)
}

#[repr(C)]
#[derive(Clone, Copy)]
struct V {
    u: f32,
    v: f32,
    x: f32,
    y: f32,
    z: f32,
}

const FORMATO: VertexType = VertexType::from_bits_truncate(VertexType::TEXTURE_32BITF.bits() | VertexType::VERTEX_32BITF.bits()
    | VertexType::TRANSFORM_2D.bits());

/// Rectángulo de `w` x `h` con la textura de `tw` x `th`, en tiras verticales (la caché de texturas del GE).
unsafe fn estirar(w: f32, h: f32, tw: f32, th: f32, tiras: usize, z: f32) {
    unsafe {
        let v = sys::sceGuGetMemory((2 * tiras * core::mem::size_of::<V>()) as i32) as *mut V;
        if v.is_null() {
            return;
        }
        for i in 0..tiras {
            for j in 0..2 {
                let k = (i + j) as f32 / tiras as f32;
                *v.add(i * 2 + j) = V { u: tw * k, v: th * j as f32, x: w * k, y: h * j as f32, z };
            }
        }
        sys::sceGuDrawArray(GuPrimitive::Sprites, FORMATO, 2 * tiras as i32, core::ptr::null_mut(), v as *const c_void);
    }
}

unsafe fn textura(psm: TexturePixelFormat, w: i32, h: i32, p: *const c_void) {
    unsafe {
        sys::sceGuTexMode(psm, 0, 0, 0);
        sys::sceGuTexImage(MipmapLevel::None, w, h, w, p);
        sys::sceGuTexFlush();
    }
}

/// `pag`: la página de graficos/aura_media.rs, libre a estas alturas del cuadro (dirección para dibujar y para leer). `n` y `f`: los planos de la cámara de este cuadro. `mascara` = la
/// máscara de píxel que había: el alfa del cuadro es el estarcido de los peleadores y no se toca.
#[inline(never)]
pub unsafe fn dibujar(fb_dib: *mut c_void, fb_tex: *const c_void, pag: (*mut c_void, *const c_void), n: f32, f: f32, mascara: u32) {
    unsafe {
        let pag = ((pag.0 as usize + AQUI) as *mut c_void, (pag.1 as usize + AQUI) as *const c_void);
        sys::sceGuDisable(GuState::DepthTest);
        sys::sceGuDepthMask(1);
        sys::sceGuDisable(GuState::Lighting);
        sys::sceGuDisable(GuState::AlphaTest);
        sys::sceGuDisable(GuState::StencilTest);
        sys::sceGuDisable(GuState::Blend);
        sys::sceGuEnable(GuState::Texture2D);
        sys::sceGuTexMapMode(TextureMapMode::TextureCoords, 0, 0);
        sys::sceGuTexFunc(TextureEffect::Replace, TextureColorComponent::Rgb);
        sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
        sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
        sys::sceGuPixelMask(0);
        // a la mitad justa el filtro lineal da la media exacta de cada 2 x 2: lo reducido no baila al mover la cámara
        sys::sceGuDrawBufferList(DisplayPixelFormat::Psm5650, pag.0, ANCHO);
        textura(TexturePixelFormat::Psm8888, 512, 512, fb_tex);
        estirar(240.0, 136.0, 480.0, 272.0, 8, 0.0);
        // de vuelta al cuadro, solo donde el escenario está detrás del rectángulo; un cuarto de texel menos, para que el último píxel no
        // mezcle lo que haya en la página más allá de los 240 x 136
        sys::sceGuDrawBufferList(DisplayPixelFormat::Psm8888, fb_dib, 512);
        sys::sceGuPixelMask(mascara | 0xff00_0000);
        sys::sceGuEnable(GuState::DepthTest);
        textura(TexturePixelFormat::Psm5650, ANCHO, 256, pag.1);
        let leve = LEVE.load(Ordering::Relaxed);
        if leve {
            sys::sceGuEnable(GuState::Blend);
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::Fix, BlendFactor::Fix, FUERZA_LEVE * 0x01_0101, (0xFF - FUERZA_LEVE) * 0x01_0101);
        }
        estirar(480.0, 272.0, 239.75, 135.75, 8, crate::profundidad::de_16_bits(n, f, DESDE));
        if leve {
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
            sys::sceGuDisable(GuState::Blend);
        }
        // lo que había antes (main.rs: sin mezcla, prueba de profundidad, sin textura)
        sys::sceGuPixelMask(mascara);
        sys::sceGuDisable(GuState::Texture2D);
        sys::sceGuTexFunc(TextureEffect::Replace, TextureColorComponent::Rgba);
        sys::sceGuTexWrap(sys::GuTexWrapMode::Repeat, sys::GuTexWrapMode::Repeat);
        sys::sceGuDepthMask(0);
    }
}
