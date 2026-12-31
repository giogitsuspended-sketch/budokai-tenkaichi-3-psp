//! Dibujo del resplandor del movimiento rápido (EftGlow_DrawParts, battle/eft_p_b.c) en el GE. Solo en la PSP. Las llamas van
//! en la capa 0 de la tabla de orden (mezcla normal), de lejos a cerca, y después las parejas, que suman (capa 1); en el
//! dash circular suman todas.

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, GuPrimitive, GuState, TextureColorComponent, TextureEffect, TextureFilter,
    VertexType};

use super::*;
use crate::Stats;
use crate::ptcl::{alfa_aditiva, proy_vista, proyectable};
use crate::texpack::Paquete;

impl Resplandor {
    /// `hojas`: llamas y parejas. `vista`: eje de la cámara y `ojo`, en coordenadas del juego. `opaco`: 1, o 0.3 con la cámara
    /// dentro del luchador. `suma`: dash circular.
    #[inline(never)]
    pub unsafe fn dibujar(&self, cfg: &Cfg, hojas: &[Paquete; 2], vista: V3, ojo: V3, opaco: f32, suma: bool,
        st: &mut Stats) {
        if !self.activo() || self.alfa <= 0.0 {
            return;
        }
        let vista = norm(vista);
        // (distancia, índice) de los visibles, de lejos a cerca
        let mut orden = [(0.0f32, 0u8); CUADROS];
        let mut n = 0;
        for (i, p) in self.cuadros.iter().enumerate() {
            if p.vivo && p.color[3] > 0.0 && p.ancho > 0.0 && p.largo > 0.0 {
                let d = punto(res(p.pos, ojo), vista);
                let mut j = n;
                while j > 0 && orden[j - 1].0 < d {
                    orden[j] = orden[j - 1];
                    j -= 1;
                }
                orden[j] = (d, i as u8);
                n += 1;
            }
        }
        if n == 0 {
            return;
        }
        unsafe {
            let v = sys::sceGuGetMemory((n * 12 * 24) as i32) as *mut [u32; 6];
            if v.is_null() {
                return;
            }
            let pv = proy_vista();
            sys::sceGuDisable(GuState::Lighting);
            sys::sceGuEnable(GuState::Texture2D);
            sys::sceGuEnable(GuState::Blend);
            sys::sceGuDepthMask(1);
            sys::sceGuEnable(GuState::DepthTest);
            sys::sceGuEnable(GuState::Fragment2X);
            // prueba de alfa (no es del juego), como la del aura: fuera lo que no se ve
            sys::sceGuEnable(GuState::AlphaTest);
            sys::sceGuAlphaFunc(sys::AlphaFunc::Greater, 4, 0xff);
            sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
            sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
            sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
            sys::sceGuTexScale(1.0, 1.0);
            sys::sceGuTexOffset(0.0, 0.0);
            sys::sceGumMatrixMode(sys::MatrixMode::Model);
            sys::sceGumLoadIdentity();
            let mut nv = 0usize;
            for pareja in [false, true] {
                let aditiva = pareja || suma;
                sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha,
                    if aditiva { BlendFactor::Fix } else { BlendFactor::OneMinusSrcAlpha }, 0, 0xffff_ffff);
                // tramos seguidos con la misma textura, en un solo dibujo
                let (mut puesta, mut ini) = (usize::MAX, nv);
                let mut soltar = |ini: usize, nv: usize| {
                    if nv > ini {
                        sys::sceGumDrawArray(GuPrimitive::Triangles, VertexType::TEXTURE_32BITF | VertexType::COLOR_8888
                            | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_3D, (nv - ini) as i32,
                            core::ptr::null_mut(), v.add(ini) as *const c_void);
                        st.llamadas += 1;
                        st.triangulos += ((nv - ini) / 3) as u32;
                    }
                };
                for &(_, i) in &orden[..n] {
                    let p = &self.cuadros[i as usize];
                    if p.pareja != pareja {
                        continue;
                    }
                    let q = self.esquinas(cfg, p, vista);
                    if !q.iter().all(|e| e.iter().all(|x| x.is_finite()) && proyectable(&pv, e)) {
                        continue;
                    }
                    let (img, pal) = if pareja {
                        (0, 0)
                    } else if self.tipo >= 8 {
                        (8, 8 + p.tex as usize)
                    } else {
                        (0, self.tipo as usize)
                    };
                    if pal != puesta {
                        soltar(ini, nv);
                        ini = nv;
                        if !hojas[pareja as usize].usar(img, pal) {
                            break;
                        }
                        puesta = pal;
                    }
                    let c8 = |x: f32| (x * 255.0) as u32 & 0xff;
                    let rgb = c8(p.color[0]) | c8(p.color[1]) << 8 | c8(p.color[2]) << 16;
                    let a = p.color[3] * 255.0 * self.alfa * opaco;
                    let (a1, a2) = if aditiva { alfa_aditiva(a) } else { ((a as u32 * 2).min(255), 0) };
                    for a in [a1, a2] {
                        if a == 0 {
                            continue;
                        }
                        for j in [0usize, 1, 2, 2, 1, 3] {
                            let t = cfg.uv(pareja, p.volteo as usize, p.fotograma as usize, j);
                            *v.add(nv) = [t[0].to_bits(), t[1].to_bits(), rgb | a << 24, (q[j][0] * 0.1).to_bits(),
                                (-q[j][1] * 0.1).to_bits(), (-q[j][2] * 0.1).to_bits()];
                            nv += 1;
                        }
                    }
                }
                soltar(ini, nv);
            }
            sys::sceGuDisable(GuState::AlphaTest);
            sys::sceGuDepthMask(0);
            sys::sceGuDisable(GuState::Fragment2X);
            sys::sceGuDisable(GuState::Texture2D);
            sys::sceGuDisable(GuState::Blend);
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
        }
    }
}
