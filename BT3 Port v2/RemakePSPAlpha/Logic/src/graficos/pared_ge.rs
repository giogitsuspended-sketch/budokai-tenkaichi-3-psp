//! Dibujo de la pared de mosaico del límite (EftBound_Draw → EftBound_DrawMeshCulled → EftBound_DrawTri,
//! src/battle/eft_g.c) en el GE; el estado y la geometría están en graficos/pared.rs. Solo en la PSP.
//!
//! Como el juego: por quad que mira a la cámara, los triángulos (0, 1, 2) y (2, 1, 3); a cada triángulo se le quita
//! la parte entera de las coordenadas de textura de su primer vértice (la textura se repite). La capa de la tabla de
//! orden (EftBoundParam.otZ = 1) se aproxima como en las partículas: impar aditiva; el alfa por encima de 0x80 (el GS
//! lo deja pasar de 1×) va en una segunda pasada (`ptcl::alfa_aditiva`). Color del vértice = el de la entrada 22 del
//! escenario (0x80 = 1 en el GS; aquí con Fragment2X). Cada triángulo se recorta en la CPU (escenario::recortar): el GE descarta entero el que
//! cruza el plano cercano, y pegado a la pared se le abrían huecos.

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, GuPrimitive, GuState, ScePspFMatrix4, TextureColorComponent, TextureEffect, TextureFilter};

use crate::escenario::{a_vista, recortar, P, TIPO, V, V0};
use crate::pared::{Malla, Prm, QUADS};
use crate::texpack::Paquete;
use crate::Stats;

/// Dibuja las mallas activas. `ojo`: la cámara en coordenadas del juego. `vista`: su matriz, en las del port.
#[inline(never)]
pub unsafe fn dibujar(mallas: &[&Malla], p: &Prm, tex: &Paquete, ojo: [f32; 3], vista: &ScePspFMatrix4, st: &mut Stats) {
    unsafe {
        let c8 = |x: f32| (x.max(0.0) as u32).min(255);
        let rgb = c8(p.color[0]) | c8(p.color[1]) << 8 | c8(p.color[2]) << 16;
        let mut listo = false;
        for m in mallas.iter().filter(|m| m.activa) {
            for q in 0..QUADS {
                if !m.de_cara(q, ojo) {
                    continue;
                }
                let i = m.quads[q];
                for tri in [[i[0], i[1], i[2]], [i[2], i[1], i[3]]] {
                    let alfas = tri.map(|k| crate::ptcl::alfa_aditiva(m.vtx[k].a));
                    if alfas.iter().all(|a| a.0 == 0 && a.1 == 0) {
                        continue;
                    }
                    if !listo {
                        listo = true;
                        sys::sceGuDisable(GuState::Lighting);
                        sys::sceGuEnable(GuState::Texture2D);
                        sys::sceGuEnable(GuState::Blend);
                        sys::sceGuEnable(GuState::DepthTest);
                        sys::sceGuDepthMask(1);
                        sys::sceGuEnable(GuState::Fragment2X);
                        sys::sceGuEnable(GuState::AlphaTest);
                        sys::sceGuAlphaFunc(sys::AlphaFunc::Greater, 0, 0xff);
                        sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
                        sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
                        sys::sceGuTexWrap(sys::GuTexWrapMode::Repeat, sys::GuTexWrapMode::Repeat);
                        sys::sceGuTexScale(1.0, 1.0);
                        sys::sceGuTexOffset(0.0, 0.0);
                        sys::sceGumMatrixMode(sys::MatrixMode::Model);
                        sys::sceGumLoadIdentity();
                        if !tex.usar(0, 0) {
                            sys::sceGuDisable(GuState::Fragment2X);
                            sys::sceGuDisable(GuState::AlphaTest);
                            sys::sceGuDisable(GuState::Texture2D);
                            sys::sceGuDisable(GuState::Blend);
                            sys::sceGuDepthMask(0);
                            return;
                        }
                        sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::Fix, 0, 0xffff_ffff);
                    }
                    // EftBound_DrawTri: la parte entera de st del primer vértice fuera de los tres
                    let st0 = m.vtx[tri[0]].st;
                    let (fs, ft) = (st0[0] as i32 as f32, st0[1] as i32 as f32);
                    for pasada in 0..2 {
                        let a = alfas.map(|x| if pasada == 0 { x.0 } else { x.1 });
                        if a.iter().all(|&x| x == 0) {
                            continue;
                        }
                        let t: [P; 3] = core::array::from_fn(|n| {
                            let v = m.vtx[tri[n]];
                            let p = [v.pos[0] * 0.1, -v.pos[1] * 0.1, -v.pos[2] * 0.1];
                            P { vis: a_vista(vista, p),
                                v: V { u: v.st[0] - fs, v: v.st[1] - ft, color: rgb | a[n] << 24, x: p[0], y: p[1], z: p[2] } }
                        });
                        let mut sale = [V0; 24];
                        let n = recortar(t, 0x1f, &mut sale, 0);
                        let vt = if n > 0 { sys::sceGuGetMemory((n * core::mem::size_of::<V>()) as i32) as *mut V } else { continue };
                        if vt.is_null() {
                            continue;
                        }
                        core::ptr::copy_nonoverlapping(sale.as_ptr(), vt, n);
                        sys::sceGumDrawArray(GuPrimitive::Triangles, TIPO, n as i32, core::ptr::null_mut(), vt as *const c_void);
                        st.llamadas += 1;
                        st.triangulos += n as u32 / 3;
                    }
                }
            }
        }
        if listo {
            sys::sceGuDepthMask(0);
            sys::sceGuDisable(GuState::Fragment2X);
            sys::sceGuDisable(GuState::AlphaTest);
            sys::sceGuDisable(GuState::Texture2D);
            sys::sceGuDisable(GuState::Blend);
            sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
        }
    }
}
