//! Dibujo de los quads (EftQuad_Draw / DrawAllFacing / DrawAllSprite / DrawFacing / DrawSprite, src/battle/eft_y.c y
//! eft_x_c.c) en el GE; la simulación y las esquinas están en efectos/partes/quads.rs. Solo en la PSP.
//!
//! Cada quad visible son dos triángulos (esquinas 0-1-2 y 1-2-3); con la flag 0x40 de la definición (cruz) son cuatro
//! cuadros de medio tamaño movidos media diagonal hacia cada esquina, con la textura en espejo para que se junten en
//! el centro.
//!
//! Diferencias: la capa (`layer`, 0x23E) se aproxima como en los sprites: impar aditiva, par normal (las capas 2 / 3
//! del contexto 2 del GS no existen en la PSP); "solo en la vista" (z forzada a la más cercana) es sin prueba de
//! profundidad; la escala de z 2,0 de EftGfx_DrawPolyScaledZ (orden de la tabla) no hace falta con el búfer de
//! profundidad. El recorte de ClipVtx_Set es `ptcl::recortar_cuadro` cuando una esquina se sale de lo que admite el GE, que quita el
//! triángulo entero: el fogonazo del golpe cargado salía cortado por la diagonal de sus cuadros.

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, GuPrimitive, GuState, TextureColorComponent, TextureEffect, TextureFilter,
    VertexType};

use super::*;
use crate::texpack::Paquete;
use crate::Stats;
use crate::aura_media;

impl Modulo {
    /// EftQuad_Draw de todos los emisores. `hojas`: la hoja de texturas por su referencia.
    pub unsafe fn dibujar(&self, hojas: &dyn Fn(usize) -> Option<Paquete>, _ojo: V3, st: &mut Stats) {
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
        const TBL: [[usize; 4]; 4] = [[0, 1, 2, 3], [1, 0, 3, 2], [2, 3, 0, 1], [3, 2, 1, 0]];
        // recogiendo el aura a baja resolución (graficos/aura_media.rs): solo sus cuadros, sin tocar el GE
        let graba = aura_media::grabando();
        let mut pv = if graba { unsafe { crate::ptcl::proy_vista() } } else { [[0.0; 4]; 4] };
        let mut hay = false;
        for (h, e) in self.emisores.iter().enumerate() {
            if !e.vivo() || e.head == NIL || e.flags & E_VIEW_ONLY != 0 && !crate::ptcl::a_la_vista(e.hoja) {
                continue;
            }
            let aditiva = e.def.b(df::LAYER) % 2 == 1;
            if if graba { !aura_media::emisor(e.hoja, e.tex, aditiva) } else { aura_media::aparte(e.hoja, aditiva, || false) } {
                continue;
            }
            let tex = if graba { None } else { hojas(e.hoja) };
            if tex.is_none() && !graba {
                continue;
            }
            let cross = e.def.u32(df::FLAGS) & D_CROSS != 0;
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
                    pv = crate::ptcl::proy_vista();
                }
                if !tex.usar(e.tex, e.tex) {
                    continue;
                }
                if e.def.b(df::LAYER) % 2 == 1 {
                    sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::Fix, 0, 0xffff_ffff);
                } else {
                    sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
                }
                if e.flags & E_VIEW_ONLY != 0 {
                    sys::sceGuDisable(GuState::DepthTest);
                } else {
                    sys::sceGuEnable(GuState::DepthTest);
                }
                }
            }
            let alfa = self.de(h).filter(|q| q.visible()).fold(0.0f32, |a, q| a.max(q.color[3]));
            let escala = match tex.as_ref() {
                Some(t) if !aditiva => unsafe { crate::ptcl::refuerza(t, e.tex, alfa) },
                _ => 1.0,
            };
            for q in self.de(h) {
                if !q.visible() || !q.corner.iter().all(|v| v.iter().all(|x| x.is_finite())) {
                    continue;
                }
                // Vec4_ToInt del color (0x80 = neutro / opaco); con Fragment2X el RGB va tal cual y el alfa se dobla
                let n = if cross { 4 } else { 1 };
                let fuera = !graba && !(0..n).all(|s| {
                    let d = if cross { esc(crate::ptcl::res(q.corner[s], q.corner[3 - s]), 0.5) } else { [0.0; 3] };
                    q.corner.iter().all(|v| crate::ptcl::cabe_en_el_ge(&pv, &sum(*v, d)))
                });
                for col in crate::ptcl::colores(aditiva, q.color, escala).into_iter().filter(|c| *c != 0) {
                let vt = if graba || fuera { core::ptr::null_mut() } else { unsafe { sys::sceGuGetMemory((6 * n * core::mem::size_of::<Vt>()) as i32) as *mut Vt } };
                for s in 0..n {
                    let (c, uv) = if cross {
                        let d = crate::ptcl::res(q.corner[s], q.corner[3 - s]);
                        let mut c = q.corner;
                        for v in c.iter_mut() {
                            *v = sum(*v, esc(d, 0.5));
                        }
                        (c, [q.uv[TBL[s][0]], q.uv[TBL[s][1]], q.uv[TBL[s][2]], q.uv[TBL[s][3]]])
                    } else {
                        (q.corner, q.uv)
                    };
                    if graba {
                        aura_media::emitir(&pv, &c, &uv, col, false);
                        continue;
                    }
                    if fuera {
                        unsafe { crate::ptcl::dibujar_recortado(&pv, &c, &uv, [[0, 1, 2], [1, 2, 3]], col, st) };
                        continue;
                    }
                    for (k, j) in [0usize, 1, 2, 1, 2, 3].into_iter().enumerate() {
                        unsafe {
                            *vt.add(s * 6 + k) = Vt { u: uv[j][0], v: uv[j][1], color: col, x: c[j][0] * 0.1,
                                y: -c[j][1] * 0.1, z: -c[j][2] * 0.1 };
                        }
                    }
                }
                if graba || fuera {
                    continue;
                }
                unsafe {
                    sys::sceGumDrawArray(GuPrimitive::Triangles,
                        VertexType::TEXTURE_32BITF | VertexType::COLOR_8888 | VertexType::VERTEX_32BITF
                            | VertexType::TRANSFORM_3D,
                        (6 * n) as i32, core::ptr::null_mut(), vt as *const c_void);
                }
                st.llamadas += 1;
                st.triangulos += 2 * n as u32;
                }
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
