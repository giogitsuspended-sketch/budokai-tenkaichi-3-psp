//! Dibujo de las partes animadas (EftAnimPart_Draw → EftSprAnim_Draw / DrawLayerAt / DrawQuad / DrawQuadSubdiv,
//! src/battle/eft_aa.c y eft_ae.c) en el GE; la simulación y la geometría (`Modulo::cuadro`) están en
//! efectos/partes/animado.rs. Solo en la PSP.
//!
//! Capas de la tabla de orden (sys/gfx_ot.c): 0 normal, 1 aditiva, 2 = Cd - Cs × As, 3 = Cd × (1 + As). El recorte
//! contra los cinco planos de la vista es el del juego (ptcl.rs: recortar_cuadro) cuando el GE descartaría el cuadro.
//! Diferencias: los modos 1 y 2 (z 0xFFFFFF, delante de todo) son sin prueba de profundidad. Textura con CLAMP en s y t
//! como el paquete del juego.

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, GuPrimitive, GuState, TextureColorComponent, TextureEffect, TextureFilter,
    VertexType};

use super::*;
use crate::texpack::Paquete;
use crate::Stats;

/// gEftSprSubdivCorner (0x2C4590 de SLUS_216.78): la uv de cada esquina en cada cuarto.
const SUBDIV: [[usize; 4]; 4] = [[0, 1, 2, 3], [1, 0, 3, 2], [2, 3, 0, 1], [3, 2, 1, 0]];

impl Modulo {
    /// EftAnimPart_Draw de todas las partes. `hojas`: la hoja de texturas por su referencia; `ojo`, en coordenadas
    /// del juego.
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
        let pv = unsafe { crate::ptcl::proy_vista() };
        let mut hay = false;
        for (h, a) in self.partes.iter().enumerate() {
            // EftAnimPart_Draw: los modos 1, 3 y 8, solo con el dueño a la vista (o con la cámara de una técnica)
            if !self.visible(h)
                || matches!(a.modo, 1 | 3 | 8) && !crate::ptcl::camara_tec() && !crate::ptcl::a_la_vista(a.hoja)
            {
                continue;
            }
            let Some(tex) = hojas(a.hoja) else { continue };
            for l in 0..self.capas(h) {
                let Some(q) = self.cuadro(h, l, ojo) else { continue };
                if !q.esq.iter().all(|v| v.iter().all(|x| x.is_finite())) {
                    continue;
                }
                let mut pasadas = 0;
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
                        sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
                        sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
                        sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
                        sys::sceGuTexScale(1.0, 1.0);
                        sys::sceGuTexOffset(0.0, 0.0);
                        sys::sceGumMatrixMode(sys::MatrixMode::Model);
                        sys::sceGumLoadIdentity();
                    }
                    if !tex.usar(q.tex, q.tex) {
                        continue;
                    }
                    if q.ot == 3 {
                        // Cd × (1 + As): la textura en gris con su alfa (paleta propia) y Cs × Cd + Cd. BT3T guarda el
                        // alfa doblado (0..255): la mitad es el del GS
                        let Some(pal) = tex.paleta(q.tex) else { continue };
                        let a_max = pal.chunks_exact(4).map(|c| c[3] as u32 / 2).max().unwrap_or(0);
                        pasadas = crate::ptcl::pasadas_multiplica(q.color[3], a_max);
                        let m = sys::sceGuGetMemory(pal.len() as i32 + 16) as usize;
                        let gris = ((m + 15) & !15) as *mut u32;
                        for (k, c) in pal.chunks_exact(4).enumerate() {
                            let g = crate::ptcl::gris_multiplica(q.color[3], c[3] as u32 / 2, pasadas);
                            *gris.add(k) = 0xff00_0000 | g * 0x01_0101;
                        }
                        sys::sceGuClutLoad(pal.len() as i32 / 32, gris as *const c_void);
                        sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::Color, BlendFactor::Fix, 0, 0xffff_ffff);
                    } else if q.ot == 2 {
                        // ALPHA_2 = 0x42: Cd - Cs × As
                        sys::sceGuBlendFunc(BlendOp::ReverseSubtract, BlendFactor::SrcAlpha, BlendFactor::Fix, 0,
                            0xffff_ffff);
                    } else if q.ot % 2 == 1 {
                        sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::Fix, 0, 0xffff_ffff);
                    } else {
                        sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
                    }
                    if q.modo != 0 {
                        sys::sceGuDisable(GuState::DepthTest);
                    } else {
                        sys::sceGuEnable(GuState::DepthTest);
                    }
                }
                // bytes como el paquete del GS (0x80 = 1); con Fragment2X el RGB va tal cual y el alfa se dobla
                let c8 = |x: f32| (x.max(0.0) as u32).min(255);
                let p = q.color;
                if p[3] <= 0.0 {
                    continue; // EftSprAnim_QueueTri descarta los triángulos de alfa 0
                }
                let rgb = c8(p[0]) | c8(p[1]) << 8 | c8(p[2]) << 16;
                // una o dos pasadas: el GS deja pasar el alfa de 1 en las capas aditivas y en la que multiplica
                let cols = match q.ot {
                    // el color ya va en la paleta: vértice neutro (0x80 con el doble del GE)
                    3 => [0, 1].map(|k| if k < pasadas { 0xff80_8080 } else { 0 }),
                    1 | 2 => {
                        let (a1, a2) = crate::ptcl::alfa_aditiva(p[3]);
                        [a1, a2].map(|a| if a == 0 { 0 } else { rgb | a << 24 })
                    }
                    _ => crate::ptcl::color_capa(0, rgb, p[3] / unsafe { crate::ptcl::refuerza(&tex, q.tex, p[3]) }),
                };
                // DrawQuad: (0, 1, 2) y (1, 2, 3); DrawQuadSubdiv: lo mismo en cada cuarto
                let mut quads = [([[0.0f32; 3]; 4], [[0.0f32; 2]; 4]); 4];
                let nq = if q.subdiv {
                    let c0 = q.esq[0];
                    let mitad = |k: usize| -> V3 {
                        [(c0[0] + q.esq[k][0]) * 0.5, (c0[1] + q.esq[k][1]) * 0.5, (c0[2] + q.esq[k][2]) * 0.5]
                    };
                    let cuarto = [c0, mitad(1), mitad(2), mitad(3)];
                    for (qi, (esq, uv)) in quads.iter_mut().enumerate() {
                        let off = [cuarto[qi][0] - c0[0], cuarto[qi][1] - c0[1], cuarto[qi][2] - c0[2]];
                        for k in 0..4 {
                            esq[k] = sum(cuarto[k], off);
                            uv[k] = q.uv[SUBDIV[qi][k]];
                        }
                    }
                    4
                } else {
                    quads[0] = (q.esq, q.uv);
                    1
                };
                if !quads.iter().take(nq).all(|(e, _)| e.iter().all(|v| crate::ptcl::cabe_en_el_ge(&pv, v))) {
                    for color in cols.into_iter().filter(|c| *c != 0) {
                        for (esq, uv) in quads.iter().take(nq) {
                            unsafe {
                                crate::ptcl::dibujar_recortado(&pv, esq, uv, [[0, 1, 2], [1, 2, 3]], color, st);
                            }
                        }
                    }
                    continue;
                }
                let nv = nq * 6 * cols.iter().filter(|c| **c != 0).count();
                if nv == 0 {
                    continue;
                }
                let vt = unsafe { sys::sceGuGetMemory((nv * core::mem::size_of::<Vt>()) as i32) as *mut Vt };
                let mut k = 0;
                for color in cols.into_iter().filter(|c| *c != 0) {
                    for (esq, uv) in quads.iter().take(nq) {
                        for j in [0usize, 1, 2, 1, 2, 3] {
                            unsafe {
                                *vt.add(k) = Vt { u: uv[j][0], v: uv[j][1], color, x: esq[j][0] * 0.1,
                                    y: -esq[j][1] * 0.1, z: -esq[j][2] * 0.1 };
                            }
                            k += 1;
                        }
                    }
                }
                unsafe {
                    sys::sceGumDrawArray(GuPrimitive::Triangles,
                        VertexType::TEXTURE_32BITF | VertexType::COLOR_8888 | VertexType::VERTEX_32BITF
                            | VertexType::TRANSFORM_3D,
                        nv as i32, core::ptr::null_mut(), vt as *const c_void);
                }
                st.llamadas += 1;
                st.triangulos += nq as u32 * 2;
            }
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
