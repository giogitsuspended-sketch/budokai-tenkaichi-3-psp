//! Filtros de pantalla de los ajustes de la PSP («Filter»: CRT y PS2). No son del juego: van encima de todo, con el cuadro ya acabado.
//! La misma imagen que en el menú (MenuPSP/Logic/psp/filtro.c). Claude para mofazz.
//!
//! - CRT: una trama de 2 x 2 píxeles (una línea clara y otra oscura; una columna tira a magenta y la otra a verde, como la rejilla de
//!   un tubo) multiplica el cuadro por dos, así que las líneas claras suben un poco lo que bajan las oscuras. El color de los vértices
//!   oscurece las esquinas. Una pasada.
//! - PS2: el cuadro se mezcla consigo mismo corrido medio píxel (lo blando de una tele por vídeo compuesto) y lleva la trama muy suave.

use core::ffi::c_void;
use core::sync::atomic::{AtomicU8, Ordering};
use psp::sys::{self, BlendFactor, BlendOp, GuPrimitive, GuState, MipmapLevel, TextureColorComponent, TextureEffect, TextureFilter,
    TextureMapMode, TexturePixelFormat, VertexType};

pub const CRT: u8 = 1;
pub const PS2: u8 = 2;
static CUAL: AtomicU8 = AtomicU8::new(0);

/// 0 (ninguno), `CRT` o `PS2`.
pub fn elegir(n: u8) {
    CUAL.store(if n <= PS2 { n } else { 0 }, Ordering::Relaxed);
}

#[repr(C, align(16))]
struct Trama([u32; 16]);

/// 4 x 4 (lo menos que admite el GE en 8888): filas pares claras, impares oscuras. 0x80 deja el color como está.
const fn trama(clara: u32, oscura: u32, tinte: u32) -> Trama {
    let mut t = [0u32; 16];
    let mut i = 0;
    while i < 16 {
        let v = if i / 4 % 2 == 0 { clara } else { oscura };
        // columna magenta: menos verde; columna verde: menos rojo y azul
        let (rb, g) = if i % 2 == 0 { (v + tinte, v - tinte) } else { (v - tinte, v + tinte) };
        t[i] = 0xff00_0000 | rb << 16 | g << 8 | rb;
        i += 1;
    }
    Trama(t)
}
static TRAMA_CRT: Trama = trama(0x98, 0x5c, 9);
static TRAMA_PS2: Trama = trama(0x84, 0x76, 2);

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
const FORMATO: VertexType = VertexType::from_bits_truncate(VertexType::TEXTURE_32BITF.bits() | VertexType::COLOR_8888.bits()
    | VertexType::VERTEX_32BITF.bits() | VertexType::TRANSFORM_2D.bits());
const ANCHO: f32 = 480.0;
const ALTO: f32 = 272.0;

/// Lo último del cuadro. `fb_tex`: el cuadro en dibujo, como textura (512 de ancho, 8888).
#[inline(never)]
pub unsafe fn dibujar(fb_tex: *const c_void) {
    let cual = CUAL.load(Ordering::Relaxed);
    if cual == 0 {
        return;
    }
    const APAGA: [GuState; 5] = [GuState::DepthTest, GuState::AlphaTest, GuState::StencilTest, GuState::CullFace, GuState::Lighting];
    unsafe {
        let antes = APAGA.map(|e| sys::sceGuGetStatus(e));
        for e in APAGA {
            sys::sceGuDisable(e);
        }
        sys::sceGuDepthMask(1);
        sys::sceGuPixelMask(0xff00_0000);
        sys::sceGuEnable(GuState::Texture2D);
        sys::sceGuEnable(GuState::Blend);
        sys::sceGuTexMapMode(TextureMapMode::TextureCoords, 0, 0);
        sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgb);
        sys::sceGuTexMode(TexturePixelFormat::Psm8888, 0, 0, 0);
        if cual == PS2 {
            sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
            sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
            sys::sceGuTexImage(MipmapLevel::None, 512, 512, 512, fb_tex);
            sys::sceGuTexFlush();
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::Fix, BlendFactor::Fix, 0x9e_9e9e, 0x61_6161);
            // en tiras, por la caché de texturas (como glare_ge.rs)
            const TIRAS: i32 = 15;
            let v = sys::sceGuGetMemory(TIRAS * 4 * core::mem::size_of::<V>() as i32) as *mut V;
            if !v.is_null() {
                for i in 0..TIRAS as usize {
                    let (a, b) = (i as f32 * 32.0, (i + 1) as f32 * 32.0);
                    let u = if b < ANCHO { b + 0.5 } else { ANCHO }; // sin leer fuera del cuadro
                    *v.add(i * 4) = V { u: a + 0.5, v: 0.5, color: !0, x: a, y: 0.0, z: 0.0 };
                    *v.add(i * 4 + 1) = V { u, v: ALTO - 15.5, color: !0, x: b, y: ALTO - 16.0, z: 0.0 };
                    *v.add(i * 4 + 2) = V { u: a + 0.5, v: ALTO - 15.5, color: !0, x: a, y: ALTO - 16.0, z: 0.0 };
                    *v.add(i * 4 + 3) = V { u, v: ALTO, color: !0, x: b, y: ALTO, z: 0.0 };
                }
                sys::sceGuDrawArray(GuPrimitive::Sprites, FORMATO, TIRAS * 4, core::ptr::null(), v as *const c_void);
            }
        }
        // la trama: cuadro x trama x 2
        let t = if cual == CRT { &TRAMA_CRT } else { &TRAMA_PS2 };
        sys::sceGuTexFilter(TextureFilter::Nearest, TextureFilter::Nearest);
        sys::sceGuTexWrap(sys::GuTexWrapMode::Repeat, sys::GuTexWrapMode::Repeat);
        sys::sceGuTexImage(MipmapLevel::None, 4, 4, 4, t.0.as_ptr() as *const c_void);
        sys::sceGuTexFlush();
        sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::Color, BlendFactor::Color, 0, 0);
        const NX: usize = 12;
        const NY: usize = 8;
        for j in 0..NY {
            let v = sys::sceGuGetMemory(((NX + 1) * 2 * core::mem::size_of::<V>()) as i32) as *mut V;
            if v.is_null() {
                break;
            }
            for i in 0..=NX {
                for k in 0..2 {
                    let (x, y) = (i as f32 / NX as f32, (j + k) as f32 / NY as f32);
                    let (dx, dy) = (x * 2.0 - 1.0, y * 2.0 - 1.0);
                    let r = (dx * dx + dy * dy) * 0.5;
                    let l = (255.0 * (1.0 - r * r * r * if cual == CRT { 0.55 } else { 0.12 })) as u32;
                    *v.add(i * 2 + k) = V { u: x * ANCHO, v: y * ALTO, color: 0xff00_0000 | l * 0x01_0101, x: x * ANCHO, y: y * ALTO, z: 0.0 };
                }
            }
            sys::sceGuDrawArray(GuPrimitive::TriangleStrip, FORMATO, (NX as i32 + 1) * 2, core::ptr::null(), v as *const c_void);
        }
        for (e, a) in APAGA.into_iter().zip(antes) {
            if a {
                sys::sceGuEnable(e);
            }
        }
        sys::sceGuDepthMask(0);
        sys::sceGuPixelMask(0);
        sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
        sys::sceGuDisable(GuState::Blend);
        sys::sceGuDisable(GuState::Texture2D);
        sys::sceGuTexFunc(TextureEffect::Replace, TextureColorComponent::Rgba);
    }
}
