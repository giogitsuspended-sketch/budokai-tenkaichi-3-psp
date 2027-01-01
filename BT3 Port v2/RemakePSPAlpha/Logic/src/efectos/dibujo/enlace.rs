//! Dibujo de los enlaces (EftLink_Draw: DrawQuad, DrawQuadClipped, DrawBillboard y DrawBillboardClipped, src/battle/eft_v_c.c y eft_w.c)
//! en el GE; la simulación está en efectos/partes/enlace.rs. Con las mismas aproximaciones que los anillos: capa impar aditiva, "sin
//! profundidad" sin la prueba, y `ptcl::recortar_cuadro` para lo que el GE no admite.

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, GuPrimitive, GuState, TextureColorComponent, TextureEffect, TextureFilter, VertexType};

use super::*;
use crate::ptcl::ejes_pantalla;
use crate::texpack::Paquete;
use crate::Stats;

impl Modulo {
    #[inline(never)]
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
        let mut hay = false;
        let mut pv = [[0.0f32; 4]; 4];
        let mut ejes = [[0.0f32; 3]; 2];
        for (h, e) in self.emisores.iter().enumerate() {
            let n = self.de(h).count();
            if n == 0 {
                continue;
            }
            let Some(tex) = hojas(e.hoja) else { continue };
            unsafe {
                if !hay {
                    hay = true;
                    sys::sceGuDisable(GuState::Lighting);
                    sys::sceGuDisable(GuState::CullFace);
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
                    ejes = ejes_pantalla(&pv);
                }
                // EftLink_SelectTex(textura, 0): su imagen con la paleta de la primera
                if !tex.usar(e.tex, 0) {
                    continue;
                }
                if e.def.b(d::LAYER) % 2 == 1 {
                    sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::Fix, 0, 0xffff_ffff);
                } else {
                    sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
                }
                if e.dflags() & 2 != 0 {
                    sys::sceGuDisable(GuState::DepthTest);
                } else {
                    sys::sceGuEnable(GuState::DepthTest);
                }
            }
            let aditiva = e.def.b(d::LAYER) % 2 == 1;
            let alfa = self.de(h).take(n).fold(0.0f32, |a, p| a.max(p.col[3]));
            let escala = if aditiva { 1.0 } else { unsafe { crate::ptcl::refuerza(&tex, 0, alfa) } };
            let vt = unsafe { sys::sceGuGetMemory((if aditiva { 12 } else { 6 } * n * core::mem::size_of::<Vt>()) as i32) as *mut Vt };
            if vt.is_null() {
                continue;
            }
            let cara = e.dflags() & 0x10 != 0;
            let mut k = 0;
            for p in self.de(h).take(n) {
                let cols = crate::ptcl::colores(aditiva, p.col, escala);
                let uv = e.uv(p);
                let c = if cara {
                    let (o, s, ofs, giro) = e.cartel(p);
                    let (sn, co) = unsafe { (psp::math::sinf(giro), psp::math::cosf(giro)) };
                    [[-s, -s], [-s, s], [s, -s], [s, s]].map(|c| {
                        let (x, y) = (c[0] + ofs[0], c[1] + ofs[1]);
                        sum(o, sum(esc(ejes[0], x * co - y * sn), esc(ejes[1], x * sn + y * co)))
                    })
                } else {
                    e.esquinas(p)
                };
                if !c.iter().all(|v| v.iter().all(|x| x.is_finite())) {
                    continue;
                }
                crate::ptcl::acerca_el_plano(&pv, &c);
                if !c.iter().all(|v| crate::ptcl::cabe_en_el_ge(&pv, v)) {
                    for col in cols.into_iter().filter(|c| *c != 0) {
                        unsafe { crate::ptcl::dibujar_recortado(&pv, &c, &uv, [[0, 1, 2], [1, 2, 3]], col, st) };
                    }
                    continue;
                }
                for (col, j) in cols.into_iter().filter(|c| *c != 0).flat_map(|c| [0usize, 1, 2, 1, 2, 3].map(|j| (c, j))) {
                    unsafe {
                        *vt.add(k) = Vt { u: uv[j][0], v: uv[j][1], color: col, x: c[j][0] * 0.1, y: -c[j][1] * 0.1, z: -c[j][2] * 0.1 };
                    }
                    k += 1;
                }
            }
            if k > 0 {
                unsafe {
                    sys::sceGumDrawArray(GuPrimitive::Triangles, VertexType::TEXTURE_32BITF | VertexType::COLOR_8888
                        | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_3D, k as i32, core::ptr::null_mut(), vt as *const c_void);
                }
                st.llamadas += 1;
                st.triangulos += (k / 3) as u32;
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
