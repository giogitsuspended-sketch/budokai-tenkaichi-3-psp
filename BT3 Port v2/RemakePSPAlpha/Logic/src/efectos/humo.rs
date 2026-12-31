//! El humo, los géiseres y la tormenta de los escenarios:
//! - las columnas de humo (EftSmoke, src/battle/eft_g.c) de los escenarios 6, 9, 28, 29 y 30;
//! - los géiseres (EftGeyser, eft_b.c y eft_c.c) del 3, cada uno con su humo;
//! - la tormenta (EftStorm, eft_g.c) del 15: cuatro relámpagos en el horizonte y 64 gotas delante de la cámara.
//!
//! Datos: e<NN>_humo.bin (Scripts/extraccion/export_psp_humo.py). Lógica pura en coordenadas del juego, G = (10x, -10y, -10z), a 30 pasos por
//! segundo. Lo dibuja efectos/dibujo/humo.rs. Solo es dibujo: nada de esto toca el combate, y su azar es suyo.
//! Escrito por Claude para mofazz.

use crate::aire::Vista;
use crate::ptcl::{cruz, esc, norm, punto, res, sum, Azar, V3};

/// EFT_SMOKE_PARTS.
const NUBES: usize = 40;
pub const MAX_HUMOS: usize = 16;
const MAX_GEISERES: usize = 12;
/// EFT_STORM_BOLTS y EFT_STORM_DROPS.
const RAYOS: usize = 4;
const GOTAS: usize = 64;
/// Desvanecimiento de una nube al final.
const FUNDE: f32 = 50.0;

#[derive(Clone, Copy)]
struct Nube {
    pos: V3,
    vel: V3,
    vida: u16,
}

#[derive(Clone, Copy)]
struct Humo {
    pos: V3,
    roza: f32,
    tam: f32,
    vel: f32,
    vida: u32,
    cada: u32,
    fondo: V3,
    luz: V3,
    alfa: f32,
    nubes: [Nube; NUBES],
}

const SIN_HUMO: Humo = Humo { pos: [0.0; 3], roza: 1.0, tam: 0.0, vel: 0.0, vida: 1, cada: 1, fondo: [0.0; 3], luz: [0.0; 3], alfa: 0.0,
    nubes: [Nube { pos: [0.0; 3], vel: [0.0; 3], vida: 0 }; NUBES] };

impl Humo {
    /// EftSmoke_Update.
    fn paso(&mut self, azar: &mut Azar) {
        if azar.u() % self.cada.max(1) == 0 {
            if let Some(n) = self.nubes.iter_mut().find(|n| n.vida == 0) {
                n.pos = self.pos;
                n.vel = esc(norm([azar.f() * 100.0 - 50.0, -100.0, azar.f() * 100.0 - 50.0]), self.vel);
                n.vida = (self.vida + azar.u() % 30) as u16;
            }
        }
        for n in self.nubes.iter_mut().filter(|n| n.vida != 0) {
            n.pos = sum(n.pos, n.vel);
            n.vel[0] *= self.roza;
            n.vel[2] *= self.roza;
            n.vida -= 1;
        }
    }
}

#[derive(Clone, Copy)]
struct Geiser {
    pos: V3,
    ancho: f32,
    alto: f32,
    pasa: f32,
    aguanta: i32,
    sube: f32,
    espera: i32,
    color: [f32; 4],
    // lo de ahora
    fase: u8,
    cuenta: i32,
    base: f32,
    alfa: f32,
    v: f32,
}

const SIN_GEISER: Geiser = Geiser { pos: [0.0; 3], ancho: 0.0, alto: 0.0, pasa: 0.0, aguanta: 0, sube: 1.0, espera: 0, color: [0.0; 4], fase: 0, cuenta: 0,
    base: 0.0, alfa: 0.0, v: 0.0 };

impl Geiser {
    /// EftGeyser_Update: espera, brota, aguanta, se hunde (2 por paso) y vuelta a esperar.
    fn paso(&mut self) {
        let da = self.color[3] / self.sube.max(1.0);
        match self.fase {
            0 | 3 => {
                self.cuenta -= 1;
                if self.cuenta <= 0 {
                    (self.fase, self.cuenta, self.base, self.alfa) = (1, self.aguanta, self.pos[1], 0.0);
                }
            }
            1 => {
                self.alfa = (self.alfa + da).min(self.color[3]);
                self.cuenta -= 1;
                if self.cuenta <= 0 {
                    self.fase = 2;
                }
            }
            _ => {
                self.alfa -= da;
                self.base += 2.0;
                if self.alfa <= 0.0 {
                    (self.alfa, self.fase, self.cuenta) = (0.0, 3, self.espera);
                }
            }
        }
        self.v -= self.pasa;
        if self.v < 0.0 {
            self.v += 1.0;
        }
    }
}

#[derive(Clone, Copy)]
struct Rayo {
    pos: V3,
    vida: i32,
    total: i32,
    tex: (u8, u8),
    espera: bool,
    solo: bool,
}

/// Un cuadro del humo o de un relámpago: sus esquinas, por los ejes de la cámara, y el color (0x80 = 1).
#[derive(Clone, Copy)]
pub struct Hoja {
    pub pos: V3,
    /// izquierda, arriba, derecha y abajo.
    pub caja: [f32; 4],
    pub color: [f32; 4],
    pub tex: u8,
}

/// Un tramo de un géiser: dos esquinas abajo y dos arriba, con su v y su alfa.
#[derive(Clone, Copy)]
pub struct Tramo {
    pub p: [V3; 4],
    pub v: [f32; 2],
    pub color: V3,
    pub alfa: [f32; 2],
}

pub struct Estado {
    humos: [Humo; MAX_HUMOS],
    nh: usize,
    geiseres: [Geiser; MAX_GEISERES],
    ng: usize,
    tormenta: bool,
    rayos: [Rayo; RAYOS],
    gotas: [V3; GOTAS],
    luz: V3,
    azar: Azar,
    antes: V3,
    /// Hacia dónde se inclinan las gotas, por lo que se mueve la cámara.
    raya: V3,
}

impl Estado {
    pub const fn nuevo() -> Estado {
        Estado { humos: [SIN_HUMO; MAX_HUMOS], nh: 0, geiseres: [SIN_GEISER; MAX_GEISERES], ng: 0, tormenta: false,
            rayos: [Rayo { pos: [0.0; 3], vida: 0, total: 1, tex: (0, 3), espera: false, solo: false }; RAYOS], gotas: [[0.0; 3]; GOTAS], luz: [0.0; 3],
            azar: Azar(1), antes: [0.0; 3], raya: [0.0, 20.0, 0.0] }
    }

    pub fn vaciar(&mut self) {
        (self.nh, self.ng, self.tormenta) = (0, 0, false);
    }

    /// Lo que hay antes de las texturas de e<NN>_humo.bin. None si no vale; si no, dónde empiezan las texturas.
    pub fn cargar(&mut self, b: &[u8], semilla: u32) -> Option<usize> {
        self.vaciar();
        let u = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
        let f = |o: usize| f32::from_bits(u(o));
        let v = |o: usize| [f(o), f(o + 4), f(o + 8)];
        if b.len() < 32 || &b[..4] != b"HUMO" {
            return None;
        }
        let (ng, nh, fin) = (u(4) as usize, u(8) as usize, u(16) as usize);
        if ng > MAX_GEISERES || nh > MAX_HUMOS || fin != 32 + (ng + nh) * 48 || b.len() < fin {
            return None;
        }
        self.azar = Azar(semilla | 1);
        self.luz = norm(v(20));
        for i in 0..ng {
            let o = 32 + i * 48;
            self.geiseres[i] = Geiser { pos: v(o), ancho: f(o + 12), alto: f(o + 16), pasa: f(o + 20), aguanta: f(o + 24) as i32, sube: f(o + 28),
                espera: f(o + 32) as i32, color: core::array::from_fn(|k| b[o + 36 + k] as f32), cuenta: (self.azar.u() % 180) as i32, ..SIN_GEISER };
        }
        for i in 0..nh {
            let o = 32 + (ng + i) * 48;
            let c = |k: usize| core::array::from_fn(|j| b[o + k + j] as f32);
            self.humos[i] = Humo { pos: v(o), roza: f(o + 12), tam: f(o + 16), vel: f(o + 20), vida: f(o + 24) as u32, cada: f(o + 28) as u32, fondo: c(32),
                luz: c(36), alfa: b[o + 35] as f32, ..SIN_HUMO };
        }
        (self.ng, self.nh) = (ng, nh);
        // EftGeyser_StartSmoke: el humo de cada géiser, con los colores del primero de la lista
        if nh > 0 {
            let (fondo, luz) = (self.humos[0].fondo, self.humos[0].luz);
            for i in 0..ng.min(MAX_HUMOS - nh) {
                let g = self.geiseres[i];
                let vel = g.alto / 150.0 + self.azar.f() * 5.0 - 2.5;
                self.humos[nh + i] = Humo { pos: g.pos, roza: 0.985, tam: g.ancho / 10.0 * 2.0, vel: if vel < 0.0 { -vel } else { vel },
                    vida: (g.alto / 150.0 + 90.0) as u32, cada: self.azar.u() % 2 + 2, fondo, luz, alfa: 64.0, ..SIN_HUMO };
                self.nh += 1;
            }
        }
        // EftSmoke_Init: ya lleva un rato saliendo
        for i in 0..self.nh {
            for _ in 0..self.azar.u() % 30 + 60 {
                self.humos[i].paso(&mut self.azar);
            }
        }
        self.tormenta = u(12) != 0;
        if self.tormenta {
            for i in 0..RAYOS {
                self.rayo(i);
            }
            for i in 0..GOTAS {
                self.gotas[i] = core::array::from_fn(|_| (self.azar.u() & 0x3FF) as f32 - 511.0);
            }
        }
        Some(fin)
    }

    pub fn hay(&self) -> bool {
        self.nh + self.ng > 0 || self.tormenta
    }

    /// EftStorm_SpawnBolt.
    fn rayo(&mut self, i: usize) {
        let z = &mut self.azar;
        let lejos = (z.u() & 0x3FF) as f32 - 511.0 + 5000.0;
        let mut d = [(z.u() & 0x1FF) as f32 - 255.0, 0.0, (z.u() & 0xFF) as f32 - 31.0];
        if d[0] == 0.0 && d[2] == 0.0 {
            d[0] = 1.0;
        }
        let mut pos = esc(norm(d), lejos);
        pos[1] = -700.0;
        let total = ((z.u() & 0x1F) + 0x20) as i32 >> 1;
        let tex = ((z.u() % 3) as u8, (z.u() & 1) as u8 + (z.u() & 1) as u8 + 3);
        let solo = lejos < 5000.0 || z.u() & 1 != 0;
        let junto = self.rayos.iter().enumerate().any(|(k, o)| {
            let d = res(o.pos, pos);
            k != i && o.vida != 0 && punto(d, d) < 490_000.0
        });
        self.rayos[i] = Rayo { pos, vida: if junto { 0 } else { total }, total, tex, espera: true, solo };
    }

    /// Un paso de 30 Hz.
    pub fn paso(&mut self, c: &Vista) {
        for h in self.humos[..self.nh].iter_mut() {
            h.paso(&mut self.azar);
        }
        for g in self.geiseres[..self.ng].iter_mut() {
            g.paso();
        }
        if !self.tormenta {
            return;
        }
        for i in 0..RAYOS {
            let r = &mut self.rayos[i];
            if r.espera {
                r.espera = false;
            } else if r.vida != 0 {
                r.vida -= 1;
            } else {
                self.rayo(i);
            }
        }
        // EftStorm_MoveRain, EftStorm_WrapRain y EftStorm_DrawRain
        let centro = sum(c.ojo, esc(c.ejes[2], 150.0));
        for g in self.gotas.iter_mut() {
            g[1] += 19.6;
            for k in [0, 2] {
                // (el juego quita 200 una vez por cuadro: solo cambia al empezar y si la cámara salta)
                let d = g[k] - centro[k];
                if !(-100.0..=100.0).contains(&d) {
                    g[k] -= (d / 200.0 + if d > 0.0 { 0.5 } else { -0.5 }) as i32 as f32 * 200.0;
                }
            }
            let d = g[1] - centro[1];
            if !(-100.0..=100.0).contains(&d) {
                g[1] -= (d / 200.0 + if d > 0.0 { 0.5 } else { -0.5 }) as i32 as f32 * 200.0;
                for k in [0, 2] {
                    g[k] = centro[k] + ((self.azar.u() & 0x3FF) as f32 - 511.0) * 0.25;
                }
            }
        }
        self.raya = esc(norm(sum([0.0, 100.0, 0.0], res(self.antes, c.ojo))), 20.0);
        self.antes = c.ojo;
    }

    /// Las nubes que `ve` acepta (centro y medio lado), un bit por hueco de cada humo, y cuántas son. Antes que `hojas`: el color de cada una
    /// lleva una raíz, y la mayoría cae fuera de la pantalla.
    pub fn visibles(&self, ve: &mut dyn FnMut(V3, f32) -> bool) -> ([u64; MAX_HUMOS], usize) {
        let (mut r, mut k) = ([0u64; MAX_HUMOS], 0);
        for (h, r) in self.humos[..self.nh].iter().zip(r.iter_mut()) {
            for (i, n) in h.nubes.iter().enumerate() {
                if n.vida != 0 && ve(n.pos, h.tam * 8.0) {
                    *r |= 1 << i;
                    k += 1;
                }
            }
        }
        (r, k)
    }

    /// EftSmoke_Draw (solo las de `ver`) y EftStorm_DrawBolts. `brillo`: lo que dejan de luz al escenario las técnicas (0..1).
    pub fn hojas(&self, brillo: f32, ver: &[u64; MAX_HUMOS], f: &mut dyn FnMut(&Hoja)) {
        for (h, ver) in self.humos[..self.nh].iter().zip(ver) {
            let base = sum(h.pos, [0.0, -50.0, 0.0]);
            for (_, n) in h.nubes.iter().enumerate().filter(|(i, _)| ver >> i & 1 != 0) {
                let mut d = res(n.pos, base);
                d[1] *= 0.8;
                let l = punto(norm(d), self.luz).max(0.0);
                let c = |k: usize| (h.fondo[k] + h.luz[k] * l).min(255.0) * brillo;
                let s = h.tam * 8.0;
                f(&Hoja { pos: n.pos, caja: [-s, -s, s, s], color: [c(0), c(1), c(2), h.alfa * (n.vida as f32 / FUNDE).min(1.0)], tex: 2 });
            }
        }
        if self.tormenta {
            let c = 128.0 * brillo;
            for r in self.rayos.iter().filter(|r| r.vida != 0 && !r.espera) {
                let a = (r.vida << 7) as f32 / r.total as f32;
                if !r.solo {
                    f(&Hoja { pos: r.pos, caja: [-600.0, -225.0, 600.0, 1200.0], color: [c, c, c, a], tex: r.tex.0 });
                }
                f(&Hoja { pos: r.pos, caja: [-1200.0, -450.0, 1200.0, 0.0], color: [c, c, c, a], tex: r.tex.1 });
            }
        }
    }

    /// EftGeyser_DrawColumn: tres tramos de cara a la cámara.
    pub fn tramos(&self, ojo: V3, brillo: f32, f: &mut dyn FnMut(&Tramo)) {
        for g in self.geiseres[..self.ng].iter().filter(|g| g.alfa > 0.0) {
            let p = |i: usize| [g.pos[0], g.base - g.alto * 0.25 * i as f32, g.pos[2]];
            let lado = |i: usize| esc(norm(cruz(res(p(i + 1), p(i)), res(p(i), ojo))), g.ancho);
            let mut antes = lado(0);
            for i in 0..3 {
                let l = lado(i);
                let (a, b) = (p(i), p(i + 1));
                let v = i as f32 / 3.0 + g.v;
                f(&Tramo { p: [sum(a, antes), res(a, antes), sum(b, l), res(b, l)], v: [v, v + 1.0 / 3.0],
                    color: core::array::from_fn(|k| g.color[k] * brillo), alfa: [g.alfa, if i == 2 { 0.0 } else { g.alfa }] });
                antes = l;
            }
        }
    }

    /// Las gotas: de un punto a otro.
    pub fn gotas(&self, f: &mut dyn FnMut(V3, V3)) {
        if self.tormenta {
            for g in &self.gotas {
                f(*g, sum(*g, self.raya));
            }
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn archivo(ng: u32, nh: u32, tormenta: u32) -> Vec<u8> {
        let mut b = b"HUMO".to_vec();
        for x in [ng, nh, tormenta, 32 + (ng + nh) * 48] {
            b.extend(x.to_le_bytes());
        }
        let mut fl = |l: &[f32]| l.iter().for_each(|x| b.extend(x.to_le_bytes()));
        fl(&[0.0, -1.0, 0.0]);
        for _ in 0..ng {
            fl(&[100.0, -5.0, 200.0, 100.0, 1000.0, 0.1, 70.0, 35.0, 10.0]);
            fl(&[f32::from_bits(0x8080_8080), 0.0, 0.0]);
        }
        for _ in 0..nh {
            fl(&[0.0, -10.0, 0.0, 0.985, 6.0, 2.0, 220.0, 3.0]);
            fl(&[f32::from_bits(0x3250_4B46), f32::from_bits(0x32A0_9187), 0.0, 0.0]);
        }
        b
    }

    const V: Vista = Vista { ojo: [0.0, -20.0, -300.0], ejes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] };

    #[test]
    fn el_humo_sube_y_se_apaga() {
        let mut e = Estado::nuevo();
        assert_eq!(e.cargar(&archivo(0, 2, 0), 7), Some(128));
        let mut n = 0;
        let (todas, cuantas) = e.visibles(&mut |_, s| s == 48.0);
        assert_eq!(e.visibles(&mut |_, _| false), ([0; MAX_HUMOS], 0));
        e.hojas(1.0, &todas, &mut |h| {
            n += 1;
            assert!(h.pos[1] <= -10.0 && h.color[3] <= 50.0 && h.tex == 2 && h.caja[2] == 48.0);
        });
        assert!(n > 20 && n == cuantas, "ya sale al empezar: {n}");
        for _ in 0..2000 {
            e.paso(&V);
        }
        let mut alto = 0.0f32;
        let todas = e.visibles(&mut |_, _| true).0;
        e.hojas(1.0, &todas, &mut |h| alto = alto.min(h.pos[1]));
        assert!(alto < -350.0 && alto > -520.0, "{alto}");
    }

    #[test]
    fn el_geiser_brota_aguanta_y_se_hunde() {
        let mut e = Estado::nuevo();
        e.cargar(&archivo(1, 1, 0), 3).unwrap();
        assert_eq!(e.nh, 2, "con su humo");
        let (mut pasos, mut veces, mut antes) = (0, 0, false);
        for _ in 0..900 {
            e.paso(&V);
            let mut k = 0;
            e.tramos(V.ojo, 1.0, &mut |t| {
                k += 1;
                assert!((k > 1 || t.p[0][1] >= -5.0) && t.alfa[0] <= 128.0);
            });
            assert!(k == 0 || k == 3);
            veces += (k > 0 && !antes) as i32;
            antes = k > 0;
            pasos += (k > 0) as i32;
        }
        assert!(veces >= 5 && pasos > 500, "{veces} {pasos}");
    }

    #[test]
    fn la_tormenta_lleva_la_lluvia_delante_de_la_camara() {
        let mut e = Estado::nuevo();
        e.cargar(&archivo(0, 0, 1), 5).unwrap();
        let mut visto = 0;
        for _ in 0..200 {
            e.paso(&V);
            e.hojas(1.0, &[0; MAX_HUMOS], &mut |_| visto += 1);
            e.gotas(&mut |a, b| {
                assert!((a[2] + 150.0).abs() <= 128.0 && a[0].abs() <= 128.0 && b[1] > a[1]);
            });
        }
        assert!(visto > 200);
        assert!(e.cargar(b"HUMO", 1).is_none() && !e.hay());
    }
}
