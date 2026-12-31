//! La luna de cerca de los monos gigantes (EftStage_DrawSprite, src/battle/eft_c.c:969): un cuadro de 16 unidades de cara a la
//! cámara, con la textura del escenario (`assets/comun_luna.bin`, la misma en todos: export_psp_fusion.py). La pide la
//! transformación de tipo 5 en el nodo 0x36 del luchador (efectos/transformacion.rs, `luna`).
//!
//! Escrito por Claude para mofazz.

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, GuPrimitive, GuState, TextureColorComponent, TextureEffect, VertexType};
use psp::Align16;

use crate::texpack::{self, Paquete};

static mut TEX: Align16<[u8; 18 * 1024]> = Align16([0; 18 * 1024]);

#[repr(C)]
struct V {
    u: f32,
    v: f32,
    x: f32,
    y: f32,
    z: f32,
}

pub unsafe fn cargar() -> Option<Paquete> {
    unsafe { texpack::cargar(b"assets/comun_luna.bin\0", &mut (*(&raw mut TEX)).0) }
}

/// En `p` (mundo del port), con la cámara en `ojo` mirando a `mira` y `arriba` su vertical. La vista ya está cargada.
#[inline(never)]
pub unsafe fn dibujar(t: &Paquete, p: [f32; 3], ojo: [f32; 3], mira: [f32; 3], arriba: [f32; 3]) {
    let cruz = |a: [f32; 3], b: [f32; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let uno = |a: [f32; 3]| {
        let l = crate::sqrt(a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).max(1e-6);
        [a[0] / l, a[1] / l, a[2] / l]
    };
    let frente = uno([mira[0] - ojo[0], mira[1] - ojo[1], mira[2] - ojo[2]]);
    let der = uno(cruz(frente, arriba));
    let alto = cruz(der, frente);
    unsafe {
        let v = sys::sceGuGetMemory(4 * core::mem::size_of::<V>() as i32) as *mut V;
        if v.is_null() || !t.usar(0, 0) {
            return;
        }
        for (i, (a, b)) in [(-0.8f32, 0.8f32), (0.8, 0.8), (-0.8, -0.8), (0.8, -0.8)].into_iter().enumerate() {
            let q: [f32; 3] = core::array::from_fn(|k| p[k] + der[k] * a + alto[k] * b);
            v.add(i).write(V { u: (i % 2) as f32, v: (i / 2) as f32, x: q[0], y: q[1], z: q[2] });
        }
        sys::sceGumUpdateMatrix();
        sys::sceGuDisable(GuState::Lighting);
        sys::sceGuDisable(GuState::CullFace);
        sys::sceGuEnable(GuState::Texture2D);
        sys::sceGuEnable(GuState::Blend);
        sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
        sys::sceGuTexFunc(TextureEffect::Replace, TextureColorComponent::Rgba);
        sys::sceGuTexFilter(sys::TextureFilter::Linear, sys::TextureFilter::Linear);
        sys::sceGuTexScale(1.0, 1.0);
        sys::sceGuTexOffset(0.0, 0.0);
        sys::sceGuDrawArray(GuPrimitive::TriangleStrip, VertexType::TEXTURE_32BITF | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_3D, 4,
            core::ptr::null(), v as *const c_void);
        sys::sceGuDisable(GuState::Blend);
        sys::sceGuDisable(GuState::Texture2D);
    }
}
