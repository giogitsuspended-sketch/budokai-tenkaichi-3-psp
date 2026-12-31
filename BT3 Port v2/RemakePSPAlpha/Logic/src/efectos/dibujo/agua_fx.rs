//! Dibujo de los efectos del agua (EftWater_DrawBillboard, DrawGroundQuad y DrawSprayQuad, src/battle/eft_e.c:2603) en el GE; la lógica
//! está en efectos/agua_fx.rs. Con Fragment2X el color va tal cual (0x80 = 1) y el alfa se dobla, también el de la prueba.

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, GuPrimitive, GuState, TextureColorComponent, TextureEffect, TextureFilter, VertexType};

use crate::agua_fx::{ejes_rocio, AguaFx, SUBE, VIVA};
use crate::ptcl::{cruz, ejes_pantalla, esc, proy_vista, proyectable, recortar_cuadro, sum, V3};
use crate::texpack::Paquete;
use crate::Stats;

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
const UV: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
const TRIS: [[usize; 3]; 2] = [[0, 1, 2], [1, 2, 3]];

unsafe fn triangulos(n: usize, v: impl Iterator<Item = (V3, [f32; 2])>, color: u32, ref_alfa: i32, st: &mut Stats) {
    unsafe {
        let vt = sys::sceGuGetMemory((n * core::mem::size_of::<Vt>()) as i32) as *mut Vt;
        if vt.is_null() || n == 0 {
            return;
        }
        for (k, (p, uv)) in v.enumerate() {
            *vt.add(k) = Vt { u: uv[0], v: uv[1], color, x: p[0] * 0.1, y: -p[1] * 0.1, z: -p[2] * 0.1 };
        }
        sys::sceGuAlphaFunc(sys::AlphaFunc::Greater, ref_alfa.min(255), 0xff);
        sys::sceGumDrawArray(GuPrimitive::Triangles, VertexType::TEXTURE_32BITF | VertexType::COLOR_8888 | VertexType::VERTEX_32BITF
            | VertexType::TRANSFORM_3D, n as i32, core::ptr::null_mut(), vt as *const c_void);
        st.llamadas += 1;
        st.triangulos += n as u32 / 3;
    }
}

/// Todo lo vivo, por texturas. EftWater_Draw: la prueba de profundidad sí, escribirla no.
#[inline(never)]
pub unsafe fn dibujar(a: &AguaFx, tex: &Paquete, st: &mut Stats) {
    if !a.hay() {
        return;
    }
    let color = |gris: u8, alfa: u32| gris as u32 * 0x01_0101 | alfa.min(255) << 24;
    unsafe {
        let pv = proy_vista();
        let [ex, ey] = ejes_pantalla(&pv);
        let cam = cruz(ex, ey);
        sys::sceGuDisable(GuState::Lighting);
        sys::sceGuEnable(GuState::Texture2D);
        sys::sceGuEnable(GuState::Blend);
        sys::sceGuEnable(GuState::DepthTest);
        sys::sceGuDepthMask(1);
        sys::sceGuEnable(GuState::Fragment2X);
        sys::sceGuEnable(GuState::AlphaTest);
        sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
        sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
        sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
        sys::sceGuTexScale(1.0, 1.0);
        sys::sceGuTexOffset(0.0, 0.0);
        sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
        sys::sceGumMatrixMode(sys::MatrixMode::Model);
        sys::sceGumLoadIdentity();
        for t in 0..5usize {
            let mut puesta = false;
            let mut poner = || {
                puesta = puesta || tex.usar(t, t);
                puesta
            };
            for r in a.anillos.iter().filter(|r| r.flags & VIVA != 0 && r.tex as usize == t && r.alfa >= 1.0) {
                let m = r.tam * 0.5;
                let q: [V3; 4] = core::array::from_fn(|i| sum(r.pos, [if i & 1 == 0 { -m } else { m }, 0.0, if i < 2 { -m } else { m }]));
                let mut out = [([0.0; 3], [0.0; 2]); 36];
                let n = recortar_cuadro(&pv, &q, &UV, TRIS, &mut out);
                if n > 0 && poner() {
                    triangulos(n, out[..n].iter().copied(), color(r.gris, r.alfa as u32 * 2), 0, st);
                }
            }
            for (es_gota, r) in a.rociones.iter().map(|r| (false, r)).chain(a.gotas.iter().map(|r| (true, r))) {
                if r.flags & VIVA == 0 || r.tex as usize != t || r.tam <= 0.0 {
                    continue;
                }
                use crate::batalla::{cos, sin};
                let (c, s) = (cos(r.giro), sin(r.giro));
                let q: [V3; 4] = core::array::from_fn(|i| {
                    let (dx, dy) = (if i & 1 == 0 { -0.5 } else { 0.5 }, if i < 2 { -0.5 } else { 0.5 });
                    if es_gota {
                        let (x, y) = ((dx * c - dy * s) * r.tam, (dx * s + dy * c) * r.tam);
                        sum(r.pos, sum(esc(ex, x), esc(ey, y)))
                    } else {
                        // a lo largo de z, de `cerca` a 0, girado alrededor del medio
                        let (e, z) = ejes_rocio(r, cam);
                        let (x, y) = (dx * r.ancho * r.tam, -dy * r.cerca * r.tam);
                        let (x, y) = (x * c - y * s, x * s + y * c + r.cerca * 0.5 * r.tam);
                        sum(r.pos, sum(esc(e, x), esc(z, y)))
                    }
                });
                if !q.iter().all(|v| proyectable(&pv, v)) || !poner() {
                    continue;
                }
                // la gota que sube y el rocío: alfa fijo (0x60 y 0x40), y la prueba los deshace
                let (alfa, prueba) = match (es_gota, r.flags & SUBE != 0) {
                    (true, false) => (r.alfa as u32 * 2, 0),
                    (true, true) => (0xC0, r.alfa as i32 * 2),
                    _ => (0x80, r.alfa as i32 * 2),
                };
                triangulos(6, TRIS.into_iter().flatten().map(|i| (q[i], UV[i])), color(r.gris, alfa), prueba, st);
            }
        }
        sys::sceGuDepthMask(0);
        sys::sceGuDisable(GuState::Fragment2X);
        sys::sceGuDisable(GuState::AlphaTest);
        sys::sceGuDisable(GuState::Texture2D);
        sys::sceGuDisable(GuState::Blend);
        sys::sceGuTexFunc(TextureEffect::Replace, TextureColorComponent::Rgba);
    }
}
