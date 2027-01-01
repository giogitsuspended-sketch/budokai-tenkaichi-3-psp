//! Dibujo de las cintas (EftRibbon_Draw y sus tres clases: EftRibbon_DrawStrip, DrawKind1, DrawKind2,
//! src/battle/eft_ab_c.c) en el GE; la simulación está en efectos/partes/cinta.rs. Solo en la PSP.
//!
//! Cada tramo entre dos nodos es un cuadro de cara a la cámara (el lado es el producto vectorial del tramo y la
//! dirección desde el ojo, por la anchura) que empieza en las esquinas finales del anterior. Los tramos de la misma
//! textura de una cinta van en un solo dibujo.
//!
//! Diferencias: los sprites de pantalla de la clase 2 (EftGfx_DrawSprite, en los codos) se dibujan como cuadros de
//! cara a la cámara del mismo tamaño en el mundo, como las formas 1 / 2 de las partículas; la mezcla `blend` (capa de
//! la tabla de orden) se aproxima como en las partículas: impar aditiva, par normal; el recorte de triángulos de
//! ClipVtx_Set lo hace el GE; una cinta sin anchura o sin alfa (EFT_RIBBON_VISIBLE apagada) no se manda (el juego la
//! manda, pero no pinta nada); la textura se repite en u (la segunda capa desplaza la u).

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, GuPrimitive, GuState, TextureColorComponent, TextureEffect, TextureFilter,
    VertexType};

use super::*;
use crate::ptcl::{cruz, esc, norm, punto, res, sum};
use crate::texpack::Paquete;
use crate::Stats;

/// Un cuadro a dibujar: esquinas (tira 0 1 2 3), uv, color por esquina (ya el del vértice del GE) y
/// textura (0..3 desde la primera de la cinta).
#[derive(Clone, Copy)]
struct Cuadro {
    q: [V3; 4],
    uv: [[f32; 2]; 4],
    col: [u32; 4],
    tex: u8,
}
const MAX_CUADROS: usize = 512;
/// En `static` (pila de 256 KB): 50 KB.
static mut CUADROS: [Cuadro; MAX_CUADROS] =
    [Cuadro { q: [[0.0; 3]; 4], uv: [[0.0; 2]; 4], col: [0; 4], tex: 0 }; MAX_CUADROS];

// texturas de EftRibbon_DrawStrip (uvA / uvB, x = u, y = v)
const UV0: [[f32; 2]; 4] = [[0.02, 0.0], [0.02, 0.98], [0.98, 0.0], [0.98, 0.98]];
const UV0_ESPEJO: [[f32; 2]; 4] = [[0.02, 0.98], [0.02, 0.0], [0.98, 0.98], [0.98, 0.0]];
// EftRibbon_DrawKind1 (la u se escribe en cada tramo)
const UV1: [[f32; 2]; 4] = [[1.0, 0.0], [1.0, 1.0], [0.0, 0.0], [0.0, 1.0]];
const UV1_ESPEJO: [[f32; 2]; 4] = [[1.0, 1.0], [1.0, 0.0], [0.0, 1.0], [0.0, 0.0]];
// EftRibbon_DrawKind2
const UV2: [[f32; 2]; 4] = [[0.98, 0.0], [0.98, 0.98], [0.02, 0.0], [0.02, 0.98]];
const UV2_ESPEJO: [[f32; 2]; 4] = [[0.98, 0.98], [0.98, 0.0], [0.02, 0.98], [0.02, 0.0]];

/// Vec4_ToInt del color (0x80 = neutro / opaco); con Fragment2X el RGB va tal cual y el alfa se dobla.
fn color(p: [f32; 4]) -> u32 {
    let (aditiva, segunda, escala) = unsafe { PASADA };
    let c8 = |x: f32| (x.max(0.0) as u32).min(255);
    let cols = crate::ptcl::colores(aditiva, p, escala);
    // (a transparent vertex keeps its colour)
    c8(p[0]) | c8(p[1]) << 8 | c8(p[2]) << 16 | cols[segunda as usize] & 0xff00_0000
}

/// How `color` packs the alpha: additive, its second pass, and what divides it (`ptcl::refuerza`).
static mut PASADA: (bool, bool, f32) = (false, false, 1.0);

struct Lista {
    n: usize,
}
impl Lista {
    fn poner(&mut self, c: Cuadro) {
        if self.n < MAX_CUADROS && c.q.iter().all(|v| v.iter().all(|x| x.is_finite())) {
            unsafe { (*(&raw mut CUADROS))[self.n] = c };
            self.n += 1;
        }
    }
}

/// Lado del tramo de `a` a `b` visto desde `ojo` (Vec3_Cross(b - a, a - ojo), normalizado).
fn lado(a: V3, b: V3, ojo: V3) -> V3 {
    norm(cruz(res(b, a), res(a, ojo)))
}

/// Cuadro de cara a la cámara de semilado `s` en el mundo.
fn sprite(l: &mut Lista, p: V3, s: f32, col: [f32; 4], ojo: V3) {
    let vista = norm(res(p, ojo));
    let arriba0 = if vista[1].abs() > 0.99 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
    let x = esc(norm(cruz(arriba0, vista)), s);
    let y = esc(cruz(vista, norm(cruz(arriba0, vista))), s);
    l.poner(Cuadro { q: [res(res(p, x), y), res(sum(p, x), y), sum(res(p, x), y), sum(sum(p, x), y)],
        uv: [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]], col: [color(col); 4], tex: 3 });
}

impl Modulo {
    /// Los tramos de cada clase (traducción de la geometría de los tres dibujos del juego).
    fn cuadros(&self, w: &Cinta, ojo: V3, l: &mut Lista) {
        let espejo = w.flags & F_MIRROR != 0;
        let nd = |i: u16| &self.nodos[i as usize];
        let mut prev = [[0.0f32; 3]; 2];
        let mut prev_lado = [0.0f32; 3];
        let mut primero = true;
        let mut idx = 0i32;
        match w.kind {
            0 => {
                let uv = if espejo { UV0_ESPEJO } else { UV0 };
                let mut uv2 = uv;
                for t in uv2.iter_mut() {
                    t[0] += w.scroll_pos;
                }
                let mut i = w.head;
                while i != NIL {
                    let n = nd(i);
                    if n.next != NIL {
                        let m = nd(n.next);
                        let half = esc(lado(n.pos, m.pos, ojo), w.width);
                        let (q0, q1) = if primero { (res(n.pos, half), sum(n.pos, half)) } else { (prev[0], prev[1]) };
                        let (q2, q3) = (res(m.pos, half), sum(m.pos, half));
                        prev = [q2, q3];
                        primero = false;
                        let q = [q0, q1, q2, q3];
                        let (a, b) = (color(n.color), color(m.color));
                        l.poner(Cuadro { q, uv, col: [a, a, b, b], tex: n.tex });
                        if w.flags & F_SCROLL != 0 {
                            // segunda capa: mismas esquinas (ver EftRibbon_DrawStrip), cuarta textura
                            let (a, b) = (color(n.color2), color(m.color2));
                            l.poner(Cuadro { q, uv: uv2, col: [a, a, b, b], tex: 3 });
                        }
                    }
                    i = n.next;
                }
            }
            1 => {
                if w.num_nodes <= 0 {
                    return;
                }
                let base = if espejo { UV1_ESPEJO } else { UV1 };
                let du = -1.0 / w.num_nodes as f32;
                let mut u = 1.0f32;
                let mut u2 = du + u;
                let mut i = w.head;
                while i != NIL {
                    let n = nd(i);
                    if n.next != NIL {
                        let m = nd(n.next);
                        let mut s = lado(n.pos, m.pos, ojo);
                        let mut half = esc(s, w.width);
                        let (q0, q1) = if primero {
                            primero = false;
                            (sum(n.pos, half), res(n.pos, half))
                        } else {
                            if punto(s, prev_lado) < 0.0 {
                                half = esc(half, -1.0);
                                s = esc(s, -1.0);
                            }
                            (prev[0], prev[1])
                        };
                        let (q2, q3) = (sum(m.pos, half), res(m.pos, half));
                        prev = [q2, q3];
                        prev_lado = s;
                        let mut uv = base;
                        uv[0][0] = u;
                        uv[1][0] = u;
                        uv[2][0] = u2;
                        uv[3][0] = u2;
                        l.poner(Cuadro { q: [q0, q1, q2, q3], uv, col: [color(w.color); 4], tex: n.tex });
                    }
                    u += du;
                    u2 += du;
                    if idx >= w.num_nodes - 2 {
                        u2 = 0.0;
                    }
                    idx += 1;
                    i = n.next;
                }
            }
            _ => {
                if w.num_nodes <= 0 {
                    return;
                }
                let uv = if espejo { UV2_ESPEJO } else { UV2 };
                let size = w.width * 9.5;
                let mut i = w.head;
                while i != NIL {
                    let n = nd(i);
                    if n.next != NIL {
                        let m = nd(n.next);
                        let mut s = lado(n.pos, m.pos, ojo);
                        let mut half = esc(s, w.width);
                        let mut codo = false;
                        let (q0, q1) = if primero {
                            (res(n.pos, half), sum(n.pos, half))
                        } else {
                            if punto(s, prev_lado) < 0.0 {
                                half = esc(half, -1.0);
                                s = esc(s, -1.0);
                            }
                            let d = res(n.pos, m.pos);
                            if punto(s, prev_lado) < 0.82 && crate::sqrt(punto(d, d)) > 0.8 {
                                codo = true;
                                let mid = esc(sum(n.pos, m.pos), 0.5);
                                // a = idx / numNodes es una división entera en el juego (0 mientras idx < numNodes)
                                let a = 1.0 - (idx / w.num_nodes) as f32;
                                let s2 = size * a;
                                let mut col = n.color;
                                col[3] *= a;
                                // EftGfx_DrawSprite pasa el tamaño a 1/16 de píxel: semilado s2 / 16 en el mundo
                                for p in [n.pos, mid, m.pos] {
                                    sprite(l, p, s2 * 0.0625, col, ojo);
                                }
                            }
                            (prev[0], prev[1])
                        };
                        primero = false;
                        let (q2, q3) = (res(m.pos, half), sum(m.pos, half));
                        prev = [q2, q3];
                        prev_lado = s;
                        if !codo {
                            let (a, b) = (color(n.color), color(m.color));
                            l.poner(Cuadro { q: [q0, q1, q2, q3], uv, col: [a, a, b, b], tex: n.tex });
                        }
                    }
                    idx += 1;
                    i = n.next;
                }
            }
        }
    }

    /// EftRibbon_Draw de todas las cintas. `hojas`: la hoja de texturas por su referencia; `ojo`, en coordenadas
    /// del juego.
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
        for w in self.cintas.iter() {
            if !w.viva() || !w.visible() || w.head == NIL {
                continue;
            }
            let Some(tex) = hojas(w.hoja) else { continue };
            let aditiva = w.prm.b(pr::BLEND) % 2 == 1;
            let mut alfa = w.color[3];
            let mut i = w.head;
            while i != NIL {
                let n = &self.nodos[i as usize];
                alfa = alfa.max(n.color[3]).max(n.color2[3]);
                i = n.next;
            }
            let fuerte = alfa.clamp(128.0, 255.0);
            for segunda in [false, true] {
            if segunda && !(aditiva && alfa >= 129.0) {
                break;
            }
            let mut l = Lista { n: 0 };
            unsafe { PASADA = (aditiva, segunda, if aditiva || fuerte <= 130.0 { 1.0 } else { fuerte / 128.0 }) };
            self.cuadros(w, ojo, &mut l);
            if l.n == 0 {
                continue;
            }
            unsafe {
                if !hay {
                    hay = true;
                    sys::sceGuDisable(GuState::Lighting);
                    sys::sceGuEnable(GuState::Texture2D);
                    sys::sceGuEnable(GuState::Blend);
                    sys::sceGuEnable(GuState::DepthTest);
                    sys::sceGuDepthMask(1);
                    sys::sceGuEnable(GuState::Fragment2X);
                    sys::sceGuEnable(GuState::AlphaTest);
                    sys::sceGuAlphaFunc(sys::AlphaFunc::Greater, 4, 0xff);
                    sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
                    sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
                    sys::sceGuTexWrap(sys::GuTexWrapMode::Repeat, sys::GuTexWrapMode::Clamp);
                    sys::sceGuTexScale(1.0, 1.0);
                    sys::sceGuTexOffset(0.0, 0.0);
                    sys::sceGumMatrixMode(sys::MatrixMode::Model);
                    sys::sceGumLoadIdentity();
                    pv = crate::ptcl::proy_vista();
                }
                if w.prm.b(pr::BLEND) % 2 == 1 {
                    sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::Fix, 0, 0xffff_ffff);
                } else {
                    sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
                }
            }
            let todos: &[Cuadro; MAX_CUADROS] = unsafe { &*(&raw const CUADROS) };
            let cuadros = &todos[..l.n];
            for t in 0u8..4 {
                let cuantos = cuadros.iter().filter(|c| c.tex == t).count();
                if cuantos == 0 || !unsafe { tex.usar(w.tex + t as usize, w.tex + t as usize) } {
                    continue;
                }
                if !aditiva {
                    unsafe { crate::ptcl::refuerza(&tex, w.tex + t as usize, fuerte) };
                }
                let vt = unsafe { sys::sceGuGetMemory((cuantos * 6 * core::mem::size_of::<Vt>()) as i32) as *mut Vt };
                let mut nv = 0usize;
                for c in cuadros.iter().filter(|c| c.tex == t) {
                    if unsafe { crate::ptcl::si_no_cabe(&pv, &c.q, &c.uv, [[0, 1, 2], [2, 1, 3]], [c.col[0], c.col[2]], st) } {
                        continue;
                    }
                    for j in [0usize, 1, 2, 2, 1, 3] {
                        unsafe {
                            *vt.add(nv) = Vt { u: c.uv[j][0], v: c.uv[j][1], color: c.col[j], x: c.q[j][0] * 0.1,
                                y: -c.q[j][1] * 0.1, z: -c.q[j][2] * 0.1 };
                        }
                        nv += 1;
                    }
                }
                if nv == 0 {
                    continue;
                }
                unsafe {
                    sys::sceGumDrawArray(GuPrimitive::Triangles,
                        VertexType::TEXTURE_32BITF | VertexType::COLOR_8888 | VertexType::VERTEX_32BITF
                            | VertexType::TRANSFORM_3D,
                        nv as i32, core::ptr::null_mut(), vt as *const c_void);
                }
                st.llamadas += 1;
                st.triangulos += (nv / 3) as u32;
            }
            }
        }
        if hay {
            unsafe {
                sys::sceGuDepthMask(0);
                sys::sceGuDisable(GuState::Fragment2X);
                sys::sceGuDisable(GuState::AlphaTest);
                sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
                sys::sceGuDisable(GuState::Texture2D);
                sys::sceGuDisable(GuState::Blend);
                sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
            }
        }
    }
}
