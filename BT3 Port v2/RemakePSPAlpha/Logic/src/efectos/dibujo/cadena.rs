//! Dibujo de las cadenas (EftChain_DrawStrands → EftChain_DrawStrand / DrawStrandClipped, src/battle/eft_s.c) en
//! el GE; la simulación y la geometría (`Modulo::tramos`) están en efectos/partes/cadena.rs. Solo en la PSP.
//!
//! Diferencias: la capa de la tabla de orden (EftArcParam.layer) se aproxima como en las partículas: impar aditiva,
//! par normal; EFT_ARC_WHITE (z 0xFFFFFF, delante de todo) es sin prueba de profundidad; las dos variantes (tira
//! de 4 vértices o recortada en triángulos) se dibujan igual, recortadas en la CPU (`ptcl::si_no_cabe`). uv (0,0) (0,1) (1,0) (1,1)
//! como el paquete; color del nodo en las dos esquinas de su lado. Con la capa aditiva el alfa por encima de 0x80
//! (el GS lo deja pasar de 1×) se reparte en una segunda pasada del tramo (`alfas_tramo`, como las partículas).

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, GuPrimitive, GuState, TextureColorComponent, TextureEffect, TextureFilter,
    VertexType};

use super::*;
use crate::texpack::Paquete;
use crate::Stats;

impl Modulo {
    /// EftChain_DrawStrands de todas las partes. `hojas`: la hoja de texturas por su referencia; `ojo`, en
    /// coordenadas del juego.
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
        const UV: [[f32; 2]; 4] = [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]];
        let c8 = |x: f32| (x.max(0.0) as u32).min(255);
        let rgb = |p: [f32; 4]| c8(p[0]) | c8(p[1]) << 8 | c8(p[2]) << 16;
        let mut hay = false;
        let mut pv = [[0.0f32; 4]; 4];
        for (h, w) in self.cadenas.iter().enumerate() {
            if w.flags & F_ON == 0 || w.flags & F_FRONT != 0 && !crate::ptcl::a_la_vista(w.hoja) {
                continue;
            }
            let Some(tex) = hojas(w.hoja) else { continue };
            let mut listo = false;
            let mut ok = false;
            let aditiva = w.param.b(pa::LAYER) % 2 == 1;
            // las dos pasadas del alfa de un vértice: (1×, sobrebrillo)
            let mut escala = 1.0f32;
            if !aditiva {
                let mut alfa = 0.0f32;
                for ti in 0..TIRAS {
                    self.tramos(h, ti, ojo, &mut |q: Tramo| alfa = alfa.max(q.col_a[3]).max(q.col_b[3]));
                }
                escala = alfa.clamp(128.0, 255.0) / 128.0;
            }
            let alfas = |a: f32| alfas_tramo(aditiva, a / escala);
            for ti in 0..TIRAS {
                self.tramos(h, ti, ojo, &mut |q: Tramo| {
                    if !q.esq.iter().all(|v| v.iter().all(|x| x.is_finite())) {
                        return;
                    }
                    if q.col_a[3] <= 0.0 && q.col_b[3] <= 0.0 {
                        return;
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
                            sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
                            sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
                            sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
                            sys::sceGuTexScale(1.0, 1.0);
                            sys::sceGuTexOffset(0.0, 0.0);
                            sys::sceGumMatrixMode(sys::MatrixMode::Model);
                            sys::sceGumLoadIdentity();
                            pv = crate::ptcl::proy_vista();
                        }
                        if !listo {
                            listo = true;
                            ok = tex.usar(w.tex, w.tex);
                            // (up to 130 it does nothing: then the scale is 1.01 at most)
                            crate::ptcl::refuerza(&tex, w.tex, escala * 128.0);
                            if aditiva {
                                sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::Fix, 0,
                                    0xffff_ffff);
                            } else {
                                sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha,
                                    BlendFactor::OneMinusSrcAlpha, 0, 0);
                            }
                            if w.flags & F_FRONT != 0 {
                                sys::sceGuDisable(GuState::DepthTest);
                            } else {
                                sys::sceGuEnable(GuState::DepthTest);
                            }
                        }
                        if !ok {
                            return;
                        }
                    }
                    let (ra, rb) = (rgb(q.col_a), rgb(q.col_b));
                    let (aa, ab) = (alfas(q.col_a[3]), alfas(q.col_b[3]));
                    for (pa_, pb_) in [(aa.0, ab.0), (aa.1, ab.1)] {
                        if pa_ == 0 && pb_ == 0 {
                            continue;
                        }
                        let (ca, cb) = (ra | pa_ << 24, rb | pb_ << 24);
                        if unsafe { crate::ptcl::si_no_cabe(&pv, &q.esq, &UV, [[0, 1, 2], [1, 2, 3]], [ca, cb], st) } {
                            continue;
                        }
                        let vt = unsafe { sys::sceGuGetMemory((6 * core::mem::size_of::<Vt>()) as i32) as *mut Vt };
                        for (k, j) in [0usize, 1, 2, 1, 2, 3].into_iter().enumerate() {
                            let e = q.esq[j];
                            unsafe {
                                *vt.add(k) = Vt { u: UV[j][0], v: UV[j][1], color: if j < 2 { ca } else { cb },
                                    x: e[0] * 0.1, y: -e[1] * 0.1, z: -e[2] * 0.1 };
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
                });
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
