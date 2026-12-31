//! Dibujo de los anillos (EftPart10_Draw / DrawQuad / DrawBillboard, src/battle/eft_w.c y eft_x.c) en el GE; la
//! simulación está en efectos/partes/anillos.rs. Solo en la PSP.
//!
//! Cada partícula visible son dos triángulos por sus cuatro esquinas (0-1-2 y 1-2-3) o, en el modo 1 de la
//! definición, un cuadro de cara a la cámara de lado `size × tamaño del emisor × escala × pulso` en su punto, girado su
//! ángulo z y movido su desplazamiento.
//!
//! Diferencias: la capa (`layer`, 0x1FB) se aproxima como en los quads (impar aditiva, par normal); "sin profundidad"
//! (EFT_PART10_NODEPTH: la z más lejana en el original) es sin prueba de profundidad; el cuadro de cara a la cámara se
//! orienta hacia el ojo (el original lo dibuja en la pantalla); el recorte de ClipVtx_Set es `ptcl::recortar_cuadro` cuando una esquina se sale
//! de lo que admite el GE (quita el triángulo entero).

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, GuPrimitive, GuState, TextureColorComponent, TextureEffect, TextureFilter,
    VertexType};

use super::*;
use crate::ptcl::{cruz, esc, res, sum};
use crate::texpack::Paquete;
use crate::Stats;

impl Modulo {
    /// EftPart10_Draw de todos los emisores. `hojas`: la hoja de texturas por su referencia; `ojo`: la cámara (juego).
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
        for (h, e) in self.emisores.iter().enumerate() {
            if !e.vivo() || e.grp_head == NIL {
                continue;
            }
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
                }
                // EftPart10_SelectTex(tex, tex) + BuildTex: imagen y paleta de la misma textura
                if !tex.usar(e.tex, e.tex) {
                    continue;
                }
                if e.def.b(d::LAYER) % 2 == 1 {
                    sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::Fix, 0, 0xffff_ffff);
                } else {
                    sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
                }
                if e.flags & E_NODEPTH != 0 {
                    sys::sceGuDisable(GuState::DepthTest);
                } else {
                    sys::sceGuEnable(GuState::DepthTest);
                }
            }
            let aditiva = e.def.b(d::LAYER) % 2 == 1;
            let alfa = self.de(h).take(n).fold(0.0f32, |a, p| a.max(p.col[3]));
            let escala = if aditiva { 1.0 } else { unsafe { crate::ptcl::refuerza(&tex, e.tex, alfa) } };
            let vt = unsafe { sys::sceGuGetMemory((if aditiva { 12 } else { 6 } * n * core::mem::size_of::<Vt>()) as i32) as *mut Vt };
            if vt.is_null() {
                continue;
            }
            let cara = e.def.b(d::MODE) == 1;
            let mut k = 0;
            for p in self.de(h).take(n) {
                let cols = crate::ptcl::colores(aditiva, p.col, escala);
                let c = if cara {
                    // de cara al ojo: base derecha / arriba perpendicular a la mirada, girada el ángulo z
                    let centro = sum(p.pos, e.pos);
                    let f = norm(res(centro, ojo));
                    let up = if f[1].abs() > 0.99 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
                    let der = norm(cruz(f, up));
                    let arr = norm(cruz(der, f));
                    let (s, co) = unsafe { (psp::math::sinf(p.ang[2]), psp::math::cosf(p.ang[2])) };
                    let (dx, dy) = (sum(esc(der, co), esc(arr, s)), sum(esc(der, -s), esc(arr, co)));
                    let half = p.size * e.size * e.scale * p.scale * 0.5;
                    let o = sum(centro, sum(esc(der, p.off[0]), esc(arr, p.off[1])));
                    let q = |a: f32, b: f32| sum(o, sum(esc(dx, a * half), esc(dy, b * half)));
                    [q(-1.0, -1.0), q(-1.0, 1.0), q(1.0, -1.0), q(1.0, 1.0)]
                } else {
                    p.corner
                };
                if !c.iter().all(|v| v.iter().all(|x| x.is_finite())) {
                    continue;
                }
                if !c.iter().all(|v| crate::ptcl::cabe_en_el_ge(&pv, v)) {
                    for col in cols.into_iter().filter(|c| *c != 0) {
                        unsafe { crate::ptcl::dibujar_recortado(&pv, &c, &p.uv, [[0, 1, 2], [1, 2, 3]], col, st) };
                    }
                    continue;
                }
                for (col, j) in cols.into_iter().filter(|c| *c != 0).flat_map(|c| [0usize, 1, 2, 1, 2, 3].map(|j| (c, j))) {
                    unsafe {
                        *vt.add(k) = Vt { u: p.uv[j][0], v: p.uv[j][1], color: col, x: c[j][0] * 0.1,
                            y: -c[j][1] * 0.1, z: -c[j][2] * 0.1 };
                    }
                    k += 1;
                }
            }
            if k == 0 {
                continue;
            }
            unsafe {
                sys::sceGumDrawArray(GuPrimitive::Triangles,
                    VertexType::TEXTURE_32BITF | VertexType::COLOR_8888 | VertexType::VERTEX_32BITF
                        | VertexType::TRANSFORM_3D,
                    k as i32, core::ptr::null_mut(), vt as *const c_void);
            }
            st.llamadas += 1;
            st.triangulos += (k / 3) as u32;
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
