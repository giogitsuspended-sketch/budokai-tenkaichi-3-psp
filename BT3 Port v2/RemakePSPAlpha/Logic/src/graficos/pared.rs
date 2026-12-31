//! Pared de mosaico del límite del escenario (EftBound, src/battle/eft_g.c:1093-1475): por cada luchador, una malla
//! de 6 x 4 vértices sobre el cilindro del escenario centrada en su rumbo, que se ve solo cuando se acerca al borde.
//! Aquí el estado y la geometría (en coordenadas del juego: 10 = 1 m, y del juego = −y del port); el dibujo en el GE
//! está en graficos/pared_ge.rs. Datos: e<NN>_pared.bin (Scripts/extraccion/export_psp_pared.py).

use crate::batalla::{atan2, cos, sin};

pub const COLS: usize = 6;
pub const FILAS: usize = 4;
pub const QUADS: usize = (COLS - 1) * (FILAS - 1);
/// desplazamiento del paquete BT3T dentro de e<NN>_pared.bin
pub const TEX: usize = 96;

/// EftBoundParam (include/battle/eft_g.h:215) y el color de la entrada 22, en unidades del juego.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prm {
    pub range: f32,
    pub height: f32,
    pub radius_add: f32,
    pub alpha: f32,
    pub fade_dist: f32,
    pub arc: f32,
    pub tex_arc: f32,
    pub tex_height: f32,
    pub scroll_s: f32,
    pub scroll_t: f32,
    pub phase_rate: f32,
    pub color: [f32; 4],
}

impl Prm {
    /// Lee la cabecera de e<NN>_pared.bin ("PARD", versión 1). None si no es un archivo de pared.
    pub fn leer(b: &[u8]) -> Option<Prm> {
        if b.len() < TEX || &b[0..4] != b"PARD" || b[4..8] != 1u32.to_le_bytes() {
            return None;
        }
        let f = |o: usize| f32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
        let w = |i: usize| f(16 + i * 4);
        Some(Prm { range: w(0), height: w(1), radius_add: w(3), alpha: w(5), fade_dist: w(6), arc: w(7),
            tex_arc: w(8), tex_height: w(9), scroll_s: w(11), scroll_t: w(12), phase_rate: w(13),
            color: [f(80), f(84), f(88), f(92)] })
    }
}

#[derive(Clone, Copy, Default)]
pub struct Vtx {
    /// posición en coordenadas del juego
    pub pos: [f32; 3],
    pub st: [f32; 2],
    /// alfa del GS (0x80 = 1), ya recortado a 255
    pub a: f32,
}

/// EftBoundMesh de un luchador (`wall`; la segunda malla, unk850, no se construye en el juego).
#[derive(Clone, Copy)]
pub struct Malla {
    pub activa: bool,
    pub fase: f32,
    pub scroll: [f32; 2],
    pub vtx: [Vtx; COLS * FILAS],
    pub quads: [[usize; 4]; QUADS],
    pub normal: [[f32; 3]; QUADS],
}

impl Malla {
    pub const fn nueva() -> Malla {
        Malla { activa: false, fase: 0.0, scroll: [0.0; 2], vtx: [Vtx { pos: [0.0; 3], st: [0.0; 2], a: 0.0 }; COLS * FILAS],
            quads: [[0; 4]; QUADS], normal: [[0.0; 3]; QUADS] }
    }

    /// EftBound_UpdateAngle + EftBound_BuildWall, una vez por actualización del juego. `pos`: nodo 3 del luchador
    /// (coordenadas del juego); `radio`: BtlStage_GetInnerRadius (radio del escenario − 100); `radio_luchador`:
    /// BtlCharApi_GetRadius; `apagada`: en una técnica o con un rush conectado; `parado`: el tiempo detenido.
    pub fn construir(&mut self, p: &Prm, pos: [f32; 3], radio: f32, radio_luchador: f32, apagada: bool,
                     parado: bool) {
        // EftBound_UpdateAngle: rumbo del nodo 3 desde el eje del escenario
        let ang = atan2(pos[0], pos[2]);
        let r = radio + p.radius_add;
        let centro = [sin(ang) * r, pos[1], cos(ang) * r];
        let (dx, dz) = (centro[0] - pos[0], centro[2] - pos[2]);
        let dist = (crate::sqrt(dx * dx + dz * dz) - radio_luchador).max(0.0);
        let mut fade = ((p.range - dist) / p.range).max(0.0);
        if !parado {
            self.scroll[0] += p.scroll_s;
            if self.scroll[0] > 1.0 {
                self.scroll[0] -= 1.0;
            }
            self.scroll[1] += p.scroll_t;
            if self.scroll[1] > 1.0 {
                self.scroll[1] -= 1.0;
            }
            self.fase = envolver(self.fase + p.phase_rate * 6.2831853);
        }
        if apagada {
            fade = 0.0;
        }
        if !(fade > 0.0) {
            self.activa = false;
            return;
        }
        self.activa = true;
        let y0 = pos[1] - p.height * 0.5;
        let pulso = cos(self.fase).abs();
        for j in 0..FILAS {
            for i in 0..COLS {
                let a = ang - p.arc * 0.5 + p.arc * (i as f32 / (COLS - 1) as f32);
                let y = y0 + j as f32 / (FILAS - 1) as f32 * p.height;
                let v = [sin(a) * r, y, cos(a) * r];
                let d = [v[0] - centro[0], v[1] - centro[1], v[2] - centro[2]];
                let len = crate::sqrt(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]);
                let k = ((p.fade_dist - len) / p.fade_dist).clamp(0.0, 1.0);
                let alfa = p.alpha * fade * k;
                self.vtx[j * COLS + i] = Vtx { pos: v, st: [self.scroll[0] + a / p.tex_arc,
                    self.scroll[1] + y / p.tex_height], a: (alfa + alfa * pulso).min(255.0) };
            }
        }
        // los quads recorren la rejilla fila a fila: (0, 1, 6, 7), (1, 2, 7, 8)... saltando la última columna
        let mut idx = [0, 1, COLS, COLS + 1];
        let mut col = 0;
        for n in 0..QUADS {
            self.quads[n] = idx;
            col = (col + 1) % (COLS - 1);
            for x in idx.iter_mut() {
                *x += if col == 0 { 2 } else { 1 };
            }
        }
        // normal = (v2 − v1) x (v1 − v0), normalizada
        for n in 0..QUADS {
            let q = self.quads[n];
            let (v0, v1, v2) = (self.vtx[q[0]].pos, self.vtx[q[1]].pos, self.vtx[q[2]].pos);
            let e1 = [v1[0] - v0[0], v1[1] - v0[1], v1[2] - v0[2]];
            let e2 = [v2[0] - v1[0], v2[1] - v1[1], v2[2] - v1[2]];
            let c = [e2[1] * e1[2] - e2[2] * e1[1], e2[2] * e1[0] - e2[0] * e1[2], e2[0] * e1[1] - e2[1] * e1[0]];
            let l = crate::sqrt(c[0] * c[0] + c[1] * c[1] + c[2] * c[2]);
            self.normal[n] = if l > 1e-20 { [c[0] / l, c[1] / l, c[2] / l] } else { [0.0; 3] };
        }
    }

    /// EftBound_DrawMeshCulled: los quads que miran a la cámara (`ojo`, coordenadas del juego).
    pub fn de_cara(&self, q: usize, ojo: [f32; 3]) -> bool {
        let v = self.vtx[self.quads[q][1]].pos;
        let n = self.normal[q];
        // Vec3_Normalize de (v1 − cámara) no cambia el signo del producto
        (n[0] * (v[0] - ojo[0]) + n[1] * (v[1] - ojo[1]) + n[2] * (v[2] - ojo[2])) < 0.0
    }
}

/// EftMath_WrapAngle: el ángulo en (−π, π].
fn envolver(a: f32) -> f32 {
    use core::f32::consts::{PI, TAU};
    let mut a = a;
    while a > PI {
        a -= TAU;
    }
    while a <= -PI {
        a += TAU;
    }
    a
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Wasteland (escenario 0, entrada 23 / 22 del paquete 0x171).
    fn yermo() -> Prm {
        Prm { range: 150.0, height: 130.0, radius_add: 0.0, alpha: 80.0, fade_dist: 60.0, arc: 0.25, tex_arc: 0.018,
            tex_height: 20.0, scroll_s: 0.0, scroll_t: 0.0, phase_rate: 0.007, color: [155.0, 155.0, 155.0, 128.0] }
    }

    #[test]
    fn leer_cabecera() {
        let mut b = [0u8; 96];
        b[0..4].copy_from_slice(b"PARD");
        b[4] = 1;
        let p = yermo();
        let f = [p.range, p.height, 130.0, p.radius_add, 30.0, p.alpha, p.fade_dist, p.arc, p.tex_arc, p.tex_height,
            136.0, p.scroll_s, p.scroll_t, p.phase_rate];
        for (i, x) in f.iter().enumerate() {
            b[16 + i * 4..20 + i * 4].copy_from_slice(&x.to_le_bytes());
        }
        for (i, x) in p.color.iter().enumerate() {
            b[80 + i * 4..84 + i * 4].copy_from_slice(&x.to_le_bytes());
        }
        assert_eq!(Prm::leer(&b), Some(p));
        b[0] = b'X';
        assert_eq!(Prm::leer(&b), None);
    }

    /// Lejos del borde (más de `range` del cilindro) la malla no se ve.
    #[test]
    fn lejos_apagada() {
        let mut m = Malla::nueva();
        m.construir(&yermo(), [0.0, -10.0, 500.0], 1100.0, 9.0, false, false);
        assert!(!m.activa);
    }

    /// En el borde: vértices sobre el cilindro, centrados en el rumbo del luchador; el alfa crece hacia el centro de
    /// la malla y es 0 en las esquinas (fadeDist 60).
    #[test]
    fn en_el_borde() {
        let mut m = Malla::nueva();
        m.construir(&yermo(), [0.0, -10.0, 1090.0], 1100.0, 9.0, false, false);
        assert!(m.activa);
        for v in &m.vtx {
            let r = (v.pos[0] * v.pos[0] + v.pos[2] * v.pos[2]).sqrt();
            assert!((r - 1100.0).abs() < 0.5, "{:?}", v.pos);
        }
        let medio = (m.vtx[2].pos[0] + m.vtx[3].pos[0]) * 0.5;
        assert!(medio.abs() < 1.0, "{}", medio);
        assert!((m.vtx[0].pos[1] - (-10.0 - 65.0)).abs() < 1e-3);
        assert!((m.vtx[COLS * FILAS - 1].pos[1] - (-10.0 + 65.0)).abs() < 1e-3);
        assert_eq!(m.vtx[0].a, 0.0);
        assert!(m.vtx[COLS + 2].a > 20.0, "{}", m.vtx[COLS + 2].a);
        assert_eq!(m.quads[0], [0, 1, COLS, COLS + 1]);
        assert_eq!(m.quads[COLS - 1], [COLS, COLS + 1, 2 * COLS, 2 * COLS + 1]);
    }

    /// En una técnica o con un rush conectado no se ve.
    #[test]
    fn apagada_en_tecnica() {
        let mut m = Malla::nueva();
        m.construir(&yermo(), [0.0, -10.0, 1090.0], 1100.0, 9.0, true, false);
        assert!(!m.activa);
    }

    /// La fase del pulso avanza phaseRate·2π por actualización, salvo con el tiempo detenido.
    #[test]
    fn fase_del_pulso() {
        let mut m = Malla::nueva();
        m.construir(&yermo(), [0.0, -10.0, 1090.0], 1100.0, 9.0, false, false);
        assert!((m.fase - 0.007 * core::f32::consts::TAU).abs() < 1e-5);
        m.construir(&yermo(), [0.0, -10.0, 1090.0], 1100.0, 9.0, false, true);
        assert!((m.fase - 0.007 * core::f32::consts::TAU).abs() < 1e-5);
    }

    /// Desde dentro del escenario se ven los quads; desde fuera, no.
    #[test]
    fn cara_hacia_dentro() {
        let mut m = Malla::nueva();
        m.construir(&yermo(), [0.0, -10.0, 1090.0], 1100.0, 9.0, false, false);
        assert!((0..QUADS).all(|q| m.de_cara(q, [0.0, -20.0, 900.0])));
        assert!((0..QUADS).all(|q| !m.de_cara(q, [0.0, -20.0, 1300.0])));
    }
}
