//! Dibujo de los trazos (EftStreak_Draw / DrawWorld, src/battle/eft_t_b.c) en el GE; la simulación está en
//! efectos/partes/trazos.rs. Solo en la PSP.
//!
//! El marco del campo es el giro de la cámara en un punto a `dist` delante de ella (30 unidades del juego, o la distancia
//! del dueño más media altura con EFT_STREAK_AT_CHAR). Cada trazo es un cuadro de `ancho` × `largo` en (pos, desplaz),
//! todo el campo girado `angulo` sobre el eje de la vista (Mtx_RotateZ tras las traslaciones; vista del juego: x a la
//! derecha, y hacia abajo, z hacia delante: la franja de −25° de la 0x2E8 sube hacia la derecha, como en el juego).
//! Dos triángulos 0-1-2 / 1-2-3 con la textura 0 de la hoja y la paleta del índice de color.
//!
//! Diferencias: la capa (`blend`) se aproxima como en los quads (impar aditiva, par normal); sin la prueba de
//! profundidad cuando el original la quita (campo en el mundo sin AT_CHAR); los campos sobre la pantalla (space 2 / 3,
//! EftStreak_DrawScreen) no se dibujan todavía (ningún tipo enganchado los usa: el 3 de la 0x2E8 es space 1).

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, GuPrimitive, GuState, TextureColorComponent, TextureEffect, TextureFilter,
    VertexType};

use super::*;
use crate::Stats;

type V3 = [f32; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cruz(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn largo(a: V3) -> f32 {
    psp::math::sqrtf(a[0] * a[0] + a[1] * a[1] + a[2] * a[2])
}
fn norm(a: V3) -> V3 {
    let l = largo(a).max(1e-6);
    [a[0] / l, a[1] / l, a[2] / l]
}

impl Trazos {
    /// EftStreak_Draw de todos los campos vivos. Cámara del port (`ojo`, `mira`, `arriba`); `nodo3[lado]`: el nodo 3
    /// (pelvis) de cada luchador en el mundo del port; `altura[lado]`: su altura (unidades del port).
    #[inline(never)]
    pub unsafe fn dibujar(&self, ojo: V3, mira: V3, arriba: V3, nodo3: [Option<V3>; 2], altura: [f32; 2], st: &mut Stats) {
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
        if !self.campos.iter().any(|c| c.flags & F_WORLD != 0) {
            return;
        }
        let Some(tex) = self.hoja() else { return };
        // la base de la vista en el mundo del port: adelante, derecha (adelante × arriba, como main.rs) y abajo
        let f = norm(sub(mira, ojo));
        let der = norm(cruz(f, arriba));
        let abajo = norm(cruz(f, der)); // la y de la vista del juego (hacia abajo en pantalla, como el GS)
        let mut hay = false;
        let mut pv = [[0.0f32; 4]; 4];
        for (h, c) in self.campos.iter().enumerate() {
            if c.flags & F_WORLD == 0 || c.flags & F_ALIVE == 0 {
                continue;
            }
            // el centro: 30 delante de la cámara o la distancia al dueño más media altura (game / 10 = port)
            let dist = match (c.flags & F_AT_CHAR != 0, nodo3.get(c.lado as usize).copied().flatten()) {
                (true, Some(n)) => largo(sub(n, ojo)) + altura[c.lado as usize & 1] * 0.5,
                _ => 3.0,
            };
            let centro = [ojo[0] + f[0] * dist, ojo[1] + f[1] * dist, ojo[2] + f[2] * dist];
            let sin_prof = c.flags & F_AT_CHAR == 0;
            let (sa, ca) = unsafe { (psp::math::sinf(c.angulo), psp::math::cosf(c.angulo)) };
            let capa = self.capa(h);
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
                // EftStreak_StepTexture: la imagen de la textura 0 con la paleta del índice de color
                if !tex.usar(0, c.color as usize) {
                    continue;
                }
                if capa % 2 == 1 {
                    sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::Fix, 0, 0xffff_ffff);
                } else {
                    sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
                }
                if sin_prof {
                    sys::sceGuDisable(GuState::DepthTest);
                } else {
                    sys::sceGuEnable(GuState::DepthTest);
                }
            }
            let n = self.de(h).filter(|s| s.flags & I_DRAWN != 0).count();
            if n == 0 {
                continue;
            }
            let aditiva = capa % 2 == 1;
            let alfa = self.de(h).filter(|s| s.flags & I_DRAWN != 0).fold(0.0f32, |a, s| a.max(s.color[3]));
            let escala = if aditiva { 1.0 } else { unsafe { crate::ptcl::refuerza(&tex, c.color as usize, alfa) } };
            let vt = unsafe { sys::sceGuGetMemory((if aditiva { 12 } else { 6 } * n * core::mem::size_of::<Vt>()) as i32) as *mut Vt };
            if vt.is_null() {
                continue;
            }
            const BASE: [[f32; 2]; 4] = [[-0.5, -0.5], [-0.5, 0.5], [0.5, -0.5], [0.5, 0.5]];
            const UV: [[f32; 2]; 4] = [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]];
            let mut k = 0;
            for s in self.de(h).filter(|s| s.flags & I_DRAWN != 0) {
                let cols = crate::ptcl::colores(aditiva, s.color, escala);
                let mut p = [[0f32; 3]; 4];
                for (j, b) in BASE.iter().enumerate() {
                    // Rz(v + (pos, desplaz)) en la vista del juego y al mundo del port (× 0.1)
                    let (x, y) = (b[0] * s.ancho + s.pos, b[1] * s.largo + s.desplaz);
                    let (vx, vy) = ((x * ca - y * sa) * 0.1, (x * sa + y * ca) * 0.1);
                    p[j] = [centro[0] + der[0] * vx + abajo[0] * vy, centro[1] + der[1] * vx + abajo[1] * vy,
                        centro[2] + der[2] * vx + abajo[2] * vy];
                }
                let q = p.map(|v| [v[0] * 10.0, v[1] * -10.0, v[2] * -10.0]);
                if !q.iter().all(|v| crate::ptcl::cabe_en_el_ge(&pv, v)) {
                    for col in cols.into_iter().filter(|c| *c != 0) {
                        unsafe { crate::ptcl::dibujar_recortado(&pv, &q, &UV, [[0, 1, 2], [1, 2, 3]], col, st) };
                    }
                    continue;
                }
                for (col, j) in cols.into_iter().filter(|c| *c != 0).flat_map(|c| [0usize, 1, 2, 1, 2, 3].map(|j| (c, j))) {
                    unsafe {
                        *vt.add(k) = Vt { u: UV[j][0], v: UV[j][1], color: col, x: p[j][0], y: p[j][1], z: p[j][2] };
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
