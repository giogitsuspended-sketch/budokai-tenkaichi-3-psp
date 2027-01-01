//! Dibujo de los rayos (EftRays_Draw → EftRays_DrawRay, src/battle/eft_o.c) en el GE; la simulación y la geometría
//! (`Modulo::cuadro`) están en efectos/partes/rayos.rs. Solo en la PSP.
//!
//! Diferencias: la capa de la tabla de orden (EftRaysRayDef.blend, el arg1 de EftGfx_DrawPolyAvgZFront) se aproxima
//! como en las partículas: impar aditiva, par normal; con prueba de profundidad (front 0); el recorte contra los
//! cinco planos, en la CPU (`ptcl::si_no_cabe`): el GE no recorta. Textura con CLAMP.

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, GuPrimitive, GuState, TextureColorComponent, TextureEffect, TextureFilter,
    VertexType};

use super::*;
use crate::texpack::Paquete;
use crate::Stats;

impl Modulo {
    /// EftRays_Draw de todas las partes. `hojas`: la hoja de texturas por su referencia; `ojo`, en coordenadas del
    /// juego.
    #[inline(never)]
    pub unsafe fn dibujar(&self, hojas: &dyn Fn(usize) -> Option<Paquete>, ojo: V3, st: &mut Stats) {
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
        let mut hay = false;
        let mut pv = [[0.0f32; 4]; 4];
        for (h, a) in self.partes.iter().enumerate() {
            if a.flags == 0 {
                continue;
            }
            let Some(tex) = hojas(a.hoja) else { continue };
            for r in 0..self.rayos(h) {
                let Some(q) = self.cuadro(h, r, ojo) else { continue };
                if !q.esq.iter().all(|v| v.iter().all(|x| x.is_finite())) {
                    continue;
                }
                let p = q.color;
                if p[3] <= 0.0 {
                    continue; // EftPrim_DrawTriangle descarta los triángulos de alfa 0
                }
                unsafe {
                    if !hay {
                        hay = true;
                        sys::sceGuDisable(GuState::Lighting);
                        sys::sceGuEnable(GuState::Texture2D);
                        sys::sceGuEnable(GuState::Blend);
                        sys::sceGuDepthMask(1);
                        sys::sceGuEnable(GuState::Fragment2X);
                        sys::sceGuEnable(GuState::AlphaTest);
                        sys::sceGuAlphaFunc(sys::AlphaFunc::Greater, 0, 0xff);
                        sys::sceGuEnable(GuState::DepthTest);
                        sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
                        sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
                        sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
                        sys::sceGuTexScale(1.0, 1.0);
                        sys::sceGuTexOffset(0.0, 0.0);
                        sys::sceGumMatrixMode(sys::MatrixMode::Model);
                        sys::sceGumLoadIdentity();
                        pv = crate::ptcl::proy_vista();
                    }
                    if !tex.usar(q.tex, q.tex) {
                        continue;
                    }
                    if q.blend.rem_euclid(2) == 1 {
                        sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::Fix, 0, 0xffff_ffff);
                    } else {
                        sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
                    }
                }
                let aditiva = q.blend.rem_euclid(2) == 1;
                let cols = crate::ptcl::colores(aditiva, p, if aditiva { 1.0 } else { unsafe { crate::ptcl::refuerza(&tex, q.tex, p[3]) } });
                for col in cols.into_iter().filter(|c| *c != 0) {
                // EftRays_DrawRay: (0, 1, 2) y (1, 2, 3)
                if unsafe { crate::ptcl::si_no_cabe(&pv, &q.esq, &q.uv, [[0, 1, 2], [1, 2, 3]], [col; 2], st) } {
                    continue;
                }
                let vt = unsafe { sys::sceGuGetMemory((6 * core::mem::size_of::<Vt>()) as i32) as *mut Vt };
                for (k, j) in [0usize, 1, 2, 1, 2, 3].into_iter().enumerate() {
                    unsafe {
                        *vt.add(k) = Vt { u: q.uv[j][0], v: q.uv[j][1], color: col, x: q.esq[j][0] * 0.1,
                            y: -q.esq[j][1] * 0.1, z: -q.esq[j][2] * 0.1 };
                    }
                }
                unsafe {
                    sys::sceGumDrawArray(GuPrimitive::Triangles,
                        VertexType::TEXTURE_32BITF | VertexType::COLOR_8888 | VertexType::VERTEX_32BITF
                            | VertexType::TRANSFORM_3D,
                        6, core::ptr::null_mut(), vt as *const c_void);
                }
                st.llamadas += 1;
                st.triangulos += 2;
                }
            }
        }
        if hay {
            unsafe {
                sys::sceGuDepthMask(0);
                sys::sceGuDisable(GuState::Fragment2X);
                sys::sceGuDisable(GuState::AlphaTest);
                sys::sceGuDisable(GuState::Texture2D);
                sys::sceGuDisable(GuState::Blend);
                sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
            }
        }
    }
}
