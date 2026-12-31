//! Dibujo de los sprites (EftBill_Draw, src/battle/eft_z.c) en el GE; la simulación y la geometría
//! (`Modulo::esquinas`) están en efectos/partes/sprite.rs. Solo en la PSP.
//!
//! Diferencias: la mezcla `blend` (capa de la tabla de orden) se aproxima como en las partículas: impar aditiva, par
//! normal (las capas 2 / 3 del contexto 2 del GS no existen en la PSP); "delante" (z forzada a la más cercana) es sin
//! prueba de profundidad; sin el tope de 2 píxeles de EftGfx_DrawSprite. Un cuadro con una esquina fuera de lo que admite
//! el GS se descarta entero (EftPrim_IsOffScreen / Vu0Cur_ProjectPoints) o, con la flag 2 de la definición, se recorta
//! (ClipVtx_Set): el GE quita triángulos sueltos y dejaba medio cuadro a la vista.

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, GuPrimitive, GuState, TextureColorComponent, TextureEffect, TextureFilter,
    VertexType};

use super::*;
use crate::texpack::Paquete;
use crate::Stats;
use crate::aura_media;

impl Modulo {
    /// EftBill_Draw de todos los sprites. `hojas`: la hoja de texturas por su referencia; `ojo`, en coordenadas del
    /// juego.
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
        // recogiendo el aura a baja resolución (graficos/aura_media.rs): solo sus cuadros, sin tocar el GE
        let graba = aura_media::grabando();
        if self.vivos() == 0 {
            return;
        }
        let pv = unsafe { crate::ptcl::proy_vista() };
        let ejes = crate::ptcl::ejes_pantalla(&pv);
        let mut hay = false;
        for (h, s) in self.sprites.iter().enumerate() {
            if !s.vivo() || !s.visible() || s.flags & F_FRONT != 0 && !crate::ptcl::a_la_vista(s.hoja) {
                continue;
            }
            let aditiva = s.def.b(df::BLEND) == 1;
            if if graba { !aura_media::emisor(s.hoja, s.tex, aditiva) } else { aura_media::aparte(s.hoja, aditiva, || false) } {
                continue;
            }
            let Some((q, uv)) = self.esquinas(h, ojo, Some(ejes)) else { continue };
            if !q.iter().all(|v| v.iter().all(|x| x.is_finite())) {
                continue;
            }
            let entero = q.iter().all(|v| crate::ptcl::cabe_en_el_ge(&pv, v));
            if !entero && s.def.u32(df::FLAGS) & 2 == 0 && !q.iter().all(|v| crate::ptcl::proyectable(&pv, v)) {
                continue;
            }
            let tex = if graba { None } else { hojas(s.hoja) };
            if tex.is_none() && !graba {
                continue;
            }
            if let Some(tex) = tex.as_ref() {
                unsafe {
                if !hay {
                    hay = true;
                    sys::sceGuDisable(GuState::Lighting);
                    sys::sceGuEnable(GuState::Texture2D);
                    sys::sceGuEnable(GuState::Blend);
                    sys::sceGuDepthMask(1);
                    sys::sceGuEnable(GuState::Fragment2X);
                    sys::sceGuEnable(GuState::AlphaTest);
                    sys::sceGuAlphaFunc(sys::AlphaFunc::Greater, 4, 0xff);
                    sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
                    sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
                    sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
                    sys::sceGuTexScale(1.0, 1.0);
                    sys::sceGuTexOffset(0.0, 0.0);
                    sys::sceGumMatrixMode(sys::MatrixMode::Model);
                    sys::sceGumLoadIdentity();
                }
                if !tex.usar(s.tex, s.tex) {
                    continue;
                }
                if !crate::ptcl::capa_ge(tex, s.tex, s.def.b(df::BLEND)) {
                    continue;
                }
                if s.flags & F_FRONT != 0 {
                    sys::sceGuDisable(GuState::DepthTest);
                } else {
                    sys::sceGuEnable(GuState::DepthTest);
                }
                }
            }
            // Vec4_ToInt del color (0x80 = neutro / opaco); con Fragment2X el RGB va tal cual y el alfa se dobla
            let c8 = |x: f32| (x.max(0.0) as u32).min(255);
            let p = s.color;
            let rgb = c8(p[0]) | c8(p[1]) << 8 | c8(p[2]) << 16;
            let capa = s.def.b(df::BLEND);
            let escala = match tex.as_ref() {
                Some(t) if !matches!(capa, 1..=3) => unsafe { crate::ptcl::refuerza(t, s.tex, p[3]) },
                _ => 1.0,
            };
            let cols = crate::ptcl::color_capa(capa, rgb, p[3] / escala);
            let n = cols.iter().filter(|c| **c != 0).count();
            if n == 0 {
                continue;
            }
            if graba {
                for color in cols.into_iter().filter(|c| *c != 0) {
                    aura_media::emitir(&pv, &q, &uv, color, true);
                }
                continue;
            }
            if !entero {
                for color in cols.into_iter().filter(|c| *c != 0) {
                    unsafe { crate::ptcl::dibujar_recortado(&pv, &q, &uv, [[0, 1, 2], [2, 1, 3]], color, st) };
                }
                continue;
            }
            let vt = unsafe { sys::sceGuGetMemory((6 * n * core::mem::size_of::<Vt>()) as i32) as *mut Vt };
            for (i, color) in cols.into_iter().filter(|c| *c != 0).enumerate() {
                for (k, j) in [0usize, 1, 2, 2, 1, 3].into_iter().enumerate() {
                    unsafe {
                        *vt.add(i * 6 + k) = Vt { u: uv[j][0], v: uv[j][1], color, x: q[j][0] * 0.1, y: -q[j][1] * 0.1,
                            z: -q[j][2] * 0.1 };
                    }
                }
            }
            unsafe {
                sys::sceGumDrawArray(GuPrimitive::Triangles,
                    VertexType::TEXTURE_32BITF | VertexType::COLOR_8888 | VertexType::VERTEX_32BITF
                        | VertexType::TRANSFORM_3D,
                    6 * n as i32, core::ptr::null_mut(), vt as *const c_void);
            }
            st.llamadas += 1;
            st.triangulos += 2 * n as u32;
        }
        if hay {
            unsafe {
                sys::sceGuEnable(GuState::DepthTest);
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
