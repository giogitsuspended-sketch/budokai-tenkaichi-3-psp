//! Dibujo de los rayos del cuerpo (EftBolt_Draw y EftBolt_DrawFlashes, battle/eft_n.c) en el GE. Solo en la PSP. Todo va en
//! la capa 1 de la tabla de orden (suma), con prueba de profundidad.

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, GuPrimitive, GuState, TextureColorComponent, TextureEffect, TextureFilter,
    VertexType};

use super::*;
use crate::Stats;
use crate::ptcl::{alfa_aditiva, proy_vista, proyectable};
use crate::texpack::Paquete;

/// Cuadros por luchador: 9 tramos por rayo y dos pasadas (alfa por encima de 0x80), y los destellos.
const MAX: usize = RAYOS * (NUDOS - 1) * 2 + DESTELLOS * 2;

struct Lista {
    v: *mut [u32; 6],
    n: usize,
}

impl Lista {
    /// Un cuadro (tira 0 1 2 3) con el alfa de cada esquina (0..255 del GS).
    fn poner(&mut self, pv: &[[f32; 4]; 4], q: &[V3; 4], uv: &[[f32; 2]; 4], alfa: [f32; 4]) {
        if !q.iter().all(|p| p.iter().all(|x| x.is_finite()) && proyectable(pv, p)) {
            return;
        }
        let a = alfa.map(alfa_aditiva);
        for pasada in 0..2 {
            let a = a.map(|x| if pasada == 0 { x.0 } else { x.1 });
            if a == [0; 4] || self.n + 6 > MAX * 6 {
                continue;
            }
            for j in [0usize, 1, 2, 2, 1, 3] {
                let color = COLOR[0] | COLOR[1] << 8 | COLOR[2] << 16 | a[j] << 24;
                let p = [(q[j][0] * 0.1).to_bits(), (-q[j][1] * 0.1).to_bits(), (-q[j][2] * 0.1).to_bits()];
                unsafe { *self.v.add(self.n) = [uv[j][0].to_bits(), uv[j][1].to_bits(), color, p[0], p[1], p[2]] };
                self.n += 1;
            }
        }
    }
    unsafe fn soltar(&self, desde: usize, st: &mut Stats) {
        if self.n > desde {
            unsafe {
                sys::sceGumDrawArray(GuPrimitive::Triangles, VertexType::TEXTURE_32BITF | VertexType::COLOR_8888
                    | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_3D, (self.n - desde) as i32, core::ptr::null_mut(),
                    self.v.add(desde) as *const c_void);
            }
            st.llamadas += 1;
            st.triangulos += ((self.n - desde) / 3) as u32;
        }
    }
}

impl Cuerpo {
    /// `hojas`: la textura del rayo y la de los destellos. Cámara en coordenadas del juego. `opaco`: 1, o 0.3 con la cámara
    /// dentro del luchador.
    #[inline(never)]
    pub unsafe fn dibujar(&self, hojas: &[Paquete; 2], ojo: V3, mira: V3, arriba: V3, opaco: f32, st: &mut Stats) {
        if !self.hay() {
            return;
        }
        unsafe {
            let v = sys::sceGuGetMemory((MAX * 6 * 24) as i32) as *mut [u32; 6];
            if v.is_null() {
                return;
            }
            let mut l = Lista { v, n: 0 };
            let pv = proy_vista();
            sys::sceGuDisable(GuState::Lighting);
            sys::sceGuEnable(GuState::Texture2D);
            sys::sceGuEnable(GuState::Blend);
            sys::sceGuDepthMask(1);
            sys::sceGuEnable(GuState::DepthTest);
            sys::sceGuEnable(GuState::Fragment2X);
            sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
            sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
            sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
            sys::sceGuTexScale(1.0, 1.0);
            sys::sceGuTexOffset(0.0, 0.0);
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::Fix, 0, 0xffff_ffff);
            sys::sceGumMatrixMode(sys::MatrixMode::Model);
            sys::sceGumLoadIdentity();
            for r in self.rayos.iter().filter(|r| r.vivo()) {
                let o = r.origen();
                let mut borde: Option<[V3; 2]> = None;
                let mut k = 0usize;
                for i in 0..r.n.saturating_sub(1) {
                    let (n, s) = (&r.nudos[i], &r.nudos[i + 1]);
                    if !n.visible() {
                        continue;
                    }
                    let p = sum(o, n.pos);
                    let lado = norm(cruz(res(s.pos, n.pos), res(p, ojo)));
                    let a = borde.unwrap_or([sum(p, esc(lado, n.ancho[1])), sum(p, esc(lado, -n.ancho[0]))]);
                    // peculiaridad original: el borde lejano también sale de este nudo, con el ancho del siguiente
                    let b = [sum(p, esc(lado, s.ancho[1])), sum(p, esc(lado, -s.ancho[0]))];
                    borde = Some(b);
                    let (u, w) = ((k % 2) as f32, ((k + 1) % 2) as f32);
                    let (an, asg) = (n.alfa * 255.0 * opaco, s.alfa * 255.0 * opaco);
                    l.poner(&pv, &[a[0], a[1], b[0], b[1]], &[[u, w], [u, u], [w, w], [w, u]], [an, an, asg, asg]);
                    k += 1;
                }
            }
            if l.n > 0 && hojas[0].usar(0, 0) {
                l.soltar(0, st);
            }
            // EftSpr_DrawRot de 0x40 x 0x40: medio lado de 4 × tamaño en el mundo, girado en el plano de la cámara
            let desde = l.n;
            let fwd = norm(res(mira, ojo));
            let der = norm(cruz(arriba, fwd));
            let arr = cruz(fwd, der);
            for f in self.destellos.iter().filter(|f| f.vivo()) {
                let (s, c) = (psp::math::sinf(f.rot) * f.tam * 4.0, psp::math::cosf(f.rot) * f.tam * 4.0);
                let (x, y) = (sum(esc(der, c), esc(arr, s)), sum(esc(der, -s), esc(arr, c)));
                let q = [res(res(f.pos, x), y), sum(res(f.pos, x), y), res(sum(f.pos, x), y), sum(sum(f.pos, x), y)];
                let [u, v] = f.uv;
                l.poner(&pv, &q, &[[u, v], [u, v + 0.5], [u + 0.5, v], [u + 0.5, v + 0.5]], [f.alfa * 255.0 * opaco; 4]);
            }
            if l.n > desde && hojas[1].usar(0, 0) {
                l.soltar(desde, st);
            }
            sys::sceGuDepthMask(0);
            sys::sceGuDisable(GuState::Fragment2X);
            sys::sceGuDisable(GuState::Texture2D);
            sys::sceGuDisable(GuState::Blend);
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
        }
    }
}
