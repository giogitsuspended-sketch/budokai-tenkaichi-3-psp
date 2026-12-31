//! Dibujo de las motas del tiempo (EftGfx_DrawSprite) y de las burbujas (EftBubble_DrawOne) en el GE: cuadros paralelos a la pantalla,
//! con la prueba de profundidad y sin escribirla. La lógica está en efectos/aire.rs. Una llamada por textura.

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, GuPrimitive, GuState, TextureColorComponent, TextureEffect, TextureFilter, VertexType};

use crate::aire::Estado;
use crate::ptcl::{Cabida, ejes_pantalla, esc, proy_vista, proyectable, sum, V3};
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

#[inline(never)]
pub unsafe fn dibujar(e: &Estado, tex: &Paquete, st: &mut Stats) {
    unsafe {
        let mut n = [0usize; 8];
        e.cuadros(&mut |c| n[(c.tex & 7) as usize] += 1);
        if n.iter().all(|&n| n == 0) {
            return;
        }
        let pv = proy_vista();
        let [ex, ey] = ejes_pantalla(&pv);
        let cabida = Cabida::de(&pv);
        sys::sceGuDisable(GuState::Lighting);
        sys::sceGuDisable(GuState::CullFace);
        sys::sceGuEnable(GuState::Texture2D);
        sys::sceGuEnable(GuState::Blend);
        sys::sceGuEnable(GuState::DepthTest);
        sys::sceGuDepthMask(1);
        sys::sceGuEnable(GuState::Fragment2X);
        sys::sceGuEnable(GuState::AlphaTest);
        sys::sceGuAlphaFunc(sys::AlphaFunc::Greater, 0, 0xff);
        sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
        sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
        sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
        sys::sceGuTexScale(1.0, 1.0);
        sys::sceGuTexOffset(0.0, 0.0);
        sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
        sys::sceGumMatrixMode(sys::MatrixMode::Model);
        sys::sceGumLoadIdentity();
        // un solo recorrido: cada textura tiene su tramo, uno detrás de otro
        let total: usize = n.iter().sum();
        let vt = sys::sceGuGetMemory((total * 6 * core::mem::size_of::<Vt>()) as i32) as *mut Vt;
        if !vt.is_null() {
            let (mut ini, mut suma) = ([0usize; 8], 0);
            for t in 0..8 {
                ini[t] = suma;
                suma += n[t] * 6;
            }
            let mut fin = ini;
            e.cuadros(&mut |c| {
                let (s, co) = (psp::math::sinf(c.giro), psp::math::cosf(c.giro));
                let x = esc(sum(esc(ex, co), esc(ey, s)), c.lado);
                let y = esc(sum(esc(ey, co), esc(ex, -s)), c.lado);
                let q: [V3; 4] = core::array::from_fn(|i| {
                    sum(c.pos, sum(if i & 1 == 0 { esc(x, -1.0) } else { x }, if i < 2 { esc(y, -1.0) } else { y }))
                });
                if !cabida.esfera(&c.pos, c.lado * 2.0) && !q.iter().all(|v| proyectable(&pv, v)) {
                    return;
                }
                // con Fragment2X el gris va tal cual (0x80 = 1) y el alfa se dobla
                let color = c.gris as u32 * 0x01_0101 | ((c.alfa * 2.0) as u32).min(255) << 24;
                let v: [Vt; 4] = core::array::from_fn(|i| {
                    Vt { u: (i & 1) as f32, v: (i >> 1) as f32, color, x: q[i][0] * 0.1, y: -q[i][1] * 0.1, z: -q[i][2] * 0.1 }
                });
                let k = &mut fin[(c.tex & 7) as usize];
                for i in [0usize, 1, 2, 1, 2, 3] {
                    *vt.add(*k) = v[i];
                    *k += 1;
                }
            });
            for t in 0..8usize {
                let k = fin[t] - ini[t];
                if k == 0 || !tex.usar(t, t) {
                    continue;
                }
                sys::sceGumDrawArray(GuPrimitive::Triangles, VertexType::TEXTURE_32BITF | VertexType::COLOR_8888
                    | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_3D, k as i32, core::ptr::null_mut(), vt.add(ini[t]) as *const c_void);
                st.llamadas += 1;
                st.triangulos += k as u32 / 3;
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
