//! Dibujo de la estela del orbe (EftOrbTail_DrawStreaks, src/battle/eft_ab.c) en el GE; la simulación está en
//! efectos/partes/orbe.rs. Solo en la PSP. Cada cuadro mira a la cámara, girado `giro`, con la textura 0 de la hoja y la
//! paleta de su grupo de color. La capa del juego (otZ = 1) es aditiva; sin su empuje de profundidad.

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, GuPrimitive, GuState, TextureColorComponent, TextureEffect, TextureFilter,
    VertexType};

use super::*;
use crate::Stats;

fn cruz(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

impl Orbes {
    /// `ojo`, `mira`, `arriba`: la cámara del port.
    #[inline(never)]
    pub unsafe fn dibujar(&self, ojo: V3, mira: V3, arriba: V3, st: &mut Stats) {
        #[repr(C, align(4))]
        #[derive(Clone, Copy)]
        struct Vt {
            u: f32,
            v: f32,
            color: u32,
            x: f32,
            y: f32,
            z: f32,
        }
        if self.de.iter().all(|o| o.visibles().next().is_none()) {
            return;
        }
        let Some(tex) = self.arch.and_then(|a| a.hoja(ENT_TEX)) else { return };
        let f = norm(res(mira, ojo));
        let der = norm(cruz(f, arriba));
        let abajo = norm(cruz(f, der));
        unsafe {
            sys::sceGuDisable(GuState::Lighting);
            sys::sceGuDisable(GuState::CullFace);
            sys::sceGuEnable(GuState::Texture2D);
            sys::sceGuEnable(GuState::Blend);
            sys::sceGuEnable(GuState::DepthTest);
            sys::sceGuDepthMask(1);
            sys::sceGuEnable(GuState::Fragment2X);
            sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
            sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
            sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
            sys::sceGuTexScale(1.0, 1.0);
            sys::sceGuTexOffset(0.0, 0.0);
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::Fix, 0, 0xffff_ffff);
            sys::sceGumMatrixMode(sys::MatrixMode::Model);
            sys::sceGumLoadIdentity();
        }
        let pv = unsafe { crate::ptcl::proy_vista() };
        for o in self.de.iter() {
            let n = o.visibles().count();
            if n == 0 || !unsafe { tex.usar(0, o.grupo) } {
                continue;
            }
            let vt = unsafe { sys::sceGuGetMemory((6 * n * core::mem::size_of::<Vt>()) as i32) as *mut Vt };
            if vt.is_null() {
                continue;
            }
            let c = self.color(o.grupo);
            let c8 = |x: f32| (x.max(0.0) as u32).min(255);
            let rgb = c8(c[0]) | c8(c[1]) << 8 | c8(c[2]) << 16;
            let mut k = 0;
            for s in o.visibles() {
                let (sa, ca) = unsafe { (psp::math::sinf(s.giro), psp::math::cosf(s.giro)) };
                let color = rgb | (c8(s.a) * 2).min(255) << 24;
                let h = s.tam * 0.1; // EftPrim_DrawQuadDepthScaled: el tamaño es medio lado
                // esquinas en coordenadas del juego, por si hay que recortarlo
                let q: [V3; 4] = [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)].map(|(x, y)| {
                    let (a, b) = ((x * ca - y * sa) * s.tam, (x * sa + y * ca) * s.tam);
                    [s.pos[0] + der[0] * a + abajo[0] * b, s.pos[1] - der[1] * a - abajo[1] * b, s.pos[2] - der[2] * a - abajo[2] * b]
                });
                if unsafe { crate::ptcl::si_no_cabe(&pv, &q, &[[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]], [[0, 1, 2], [1, 2, 3]], [color; 2], st) } {
                    continue;
                }
                for (x, y) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                    let (a, b) = ((x * ca - y * sa) * h, (x * sa + y * ca) * h);
                    unsafe {
                        *vt.add(k) = Vt { u: (x + 1.0) * 0.5, v: (y + 1.0) * 0.5, color,
                            x: s.pos[0] * 0.1 + der[0] * a + abajo[0] * b,
                            y: -s.pos[1] * 0.1 + der[1] * a + abajo[1] * b,
                            z: -s.pos[2] * 0.1 + der[2] * a + abajo[2] * b };
                    }
                    k += 1;
                }
            }
            if k == 0 {
                continue;
            }
            unsafe {
                sys::sceGumDrawArray(GuPrimitive::Triangles, VertexType::TEXTURE_32BITF | VertexType::COLOR_8888
                    | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_3D, k as i32, core::ptr::null_mut(), vt as *const c_void);
            }
            st.llamadas += 1;
            st.triangulos += (k / 3) as u32;
        }
        unsafe {
            sys::sceGuDepthMask(0);
            sys::sceGuDisable(GuState::Fragment2X);
            sys::sceGuDisable(GuState::Texture2D);
            sys::sceGuDisable(GuState::Blend);
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
        }
    }
}
