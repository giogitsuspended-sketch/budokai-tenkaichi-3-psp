//! Dibujo de las ráfagas de rayos (EftRay_Draw, src/battle/eft_s.c) en el GE, con la textura de assets/rayos.bin (archivo
//! común 3, entrada 10). Solo en la PSP. Cada rayo es un cuadro en el plano de la cámara: de `largo` de alto hacia fuera,
//! girado su ángulo; suma (mezcla aditiva). Las de pantalla van en píxeles de 512 x 448, pasados a 480 x 272.

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, GuPrimitive, GuState, TextureColorComponent, TextureEffect, TextureFilter,
    VertexType};

use super::*;
use crate::ptcl::{cruz, esc, norm, punto, res, sum};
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

impl Modulo {
    /// Cámara en coordenadas del juego. `rival`: la pelvis del rival, centro de las de pantalla (no se ven si está
    /// detrás de la cámara).
    #[inline(never)]
    pub unsafe fn dibujar(&self, tex: &Paquete, ojo: V3, mira: V3, arriba: V3, rival: V3, st: &mut Stats) {
        if self.visibles().next().is_none() || !unsafe { tex.usar(0, 0) } {
            return;
        }
        unsafe {
            sys::sceGuDisable(GuState::Lighting);
            sys::sceGuEnable(GuState::Texture2D);
            sys::sceGuEnable(GuState::Blend);
            sys::sceGuDepthMask(1);
            sys::sceGuEnable(GuState::Fragment2X);
            sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
            sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
            sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
            sys::sceGuTexScale(1.0, 1.0);
            sys::sceGuTexOffset(0.0, 0.0);
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::Fix, 0, 0xffff_ffff);
            sys::sceGumMatrixMode(sys::MatrixMode::Model);
            sys::sceGumLoadIdentity();
            let pv = crate::ptcl::proy_vista();
            // EftRay_DrawClipped y EftRay_DrawQuad2D: la z de todos los vértices es la más cercana; ni el suelo ni las rocas las cortan
            sys::sceGuDisable(GuState::DepthTest);
            let fwd = norm(res(mira, ojo));
            let der = norm(cruz(arriba, fwd));
            let arr = norm(cruz(fwd, der));
            for (a, f, rayos) in self.visibles() {
                // EftRay_DrawRays: ni en un choque de rayos ni, sin cámara de técnica, en la vista del otro
                if crate::ptcl::en_choque() || !crate::ptcl::camara_tec() && !crate::ptcl::a_la_vista(a.conj << 16) {
                    continue;
                }
                // centro y ejes: del mundo (metros del port) o de la pantalla (píxeles)
                let port = |v: V3| [v[0] * 0.1, -v[1] * 0.1, -v[2] * 0.1];
                let (c, x, y) = if a.pantalla {
                    // proyección de 55 grados: 136 / tan(27.5) píxeles por unidad a distancia 1
                    let d = res(rival, ojo);
                    let z = punto(d, fwd);
                    if z <= 1.0 {
                        continue;
                    }
                    const K: f32 = 136.0 / 0.520_567;
                    // `der` y `arr` siguen el signo del juego (y hacia abajo): se llevan al port para saber su sentido
                    let (dp, fp, up) = (port(d), port(fwd), port(arriba));
                    let lado = norm(cruz(fp, up));
                    let alto = norm(cruz(lado, fp));
                    ([240.0 + punto(dp, lado) * 10.0 / z * K, 136.0 - punto(dp, alto) * 10.0 / z * K, 0.0],
                        [480.0 / 512.0, 0.0, 0.0], [0.0, 272.0 / 448.0, 0.0])
                } else {
                    (port(a.pos), port(der), port(arr))
                };
                let n = rayos.len();
                let vt = sys::sceGuGetMemory((n * 6 * core::mem::size_of::<Vt>()) as i32) as *mut Vt;
                if vt.is_null() {
                    break;
                }
                let k = |v: f32| v.clamp(0.0, 255.0) as u32;
                let rgb = k(a.color[0]) | k(a.color[1]) << 8 | k(a.color[2]) << 16;
                let mut nr = 0;
                for r in rayos.iter() {
                    let (s, co) = (psp::math::sinf(r.ang), psp::math::cosf(r.ang));
                    let ancho = sum(esc(x, co), esc(y, s));
                    let fuera = sum(esc(x, s), esc(y, -co));
                    let cerca = a.dentro + r.desde;
                    let color = rgb | k(r.alfa * f * 2.0) << 24;
                    if !a.pantalla {
                        const UV: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
                        let q = UV.map(|[u, v]| {
                            let p = sum(c, sum(esc(ancho, (u * 2.0 - 1.0) * r.ancho), esc(fuera, cerca + v * r.largo)));
                            [p[0] * 10.0, p[1] * -10.0, p[2] * -10.0]
                        });
                        if crate::ptcl::si_no_cabe(&pv, &q, &UV, [[0, 1, 2], [2, 1, 3]], [color; 2], st) {
                            continue;
                        }
                    }
                    for (j, (u, v)) in [(0.0f32, 0.0f32), (1.0, 0.0), (0.0, 1.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)]
                        .into_iter().enumerate()
                    {
                        let p = sum(c, sum(esc(ancho, (u * 2.0 - 1.0) * r.ancho), esc(fuera, cerca + v * r.largo)));
                        *vt.add(nr * 6 + j) = Vt { u, v, color, x: p[0], y: p[1], z: p[2] };
                    }
                    nr += 1;
                }
                let n = nr;
                if n == 0 {
                    continue;
                }
                let formato = VertexType::TEXTURE_32BITF | VertexType::COLOR_8888 | VertexType::VERTEX_32BITF;
                if a.pantalla {
                    // en 2D las coordenadas de textura van en texels (32 x 32)
                    for i in 0..n * 6 {
                        (*vt.add(i)).u *= 32.0;
                        (*vt.add(i)).v *= 32.0;
                    }
                    sys::sceGuDrawArray(GuPrimitive::Triangles, formato | VertexType::TRANSFORM_2D, (n * 6) as i32,
                        core::ptr::null_mut(), vt as *const c_void);
                } else {
                    sys::sceGumDrawArray(GuPrimitive::Triangles, formato | VertexType::TRANSFORM_3D, (n * 6) as i32,
                        core::ptr::null_mut(), vt as *const c_void);
                }
                st.llamadas += 1;
                st.triangulos += n as u32 * 2;
            }
            sys::sceGuEnable(GuState::DepthTest);
            sys::sceGuDepthMask(0);
            sys::sceGuDisable(GuState::Fragment2X);
            sys::sceGuDisable(GuState::Texture2D);
            sys::sceGuDisable(GuState::Blend);
        }
    }
}
