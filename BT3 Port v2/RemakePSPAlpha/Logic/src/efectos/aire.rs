//! Lo que flota en algunos escenarios:
//! - el tiempo (EftWeather, src/battle/eft_c.c): la nieve del Glacier, la Muscle Tower y la Habitación del Tiempo y el polvo de la
//!   Rocky Area, el Kami's Lookout y el Desert, hasta 30 cuadros grandes en una caja de 80 unidades delante de la cámara;
//! - las burbujas bajo el agua (EftBubble, src/battle/eft_b.c), solo en el Mount Paozu, que es el único que trae sus texturas:
//!   delante de la cámara hundida, en el cuerpo del jugador hundido y un golpe de ellas al zambullirse.
//!
//! Datos: e<NN>_aire.bin (Scripts/extraccion/export_psp_aire.py). Lógica pura en coordenadas del juego, G = (10x, -10y, -10z), a 30
//! pasos por segundo. La dibuja efectos/dibujo/aire.rs. Solo es dibujo: nada de esto toca el combate, y su azar es suyo.

use crate::ptcl::{envolver, esc, norm, punto, res, sum, Azar, V3};

/// EFT_WEATHER_PTCL_MAX.
const MOTAS: usize = 30;
/// EFT_BUBBLE_MAX.
const BURBUJAS: usize = 100;
const TAU: f32 = core::f32::consts::TAU;

fn largo(a: V3) -> f32 {
    crate::sqrt(punto(a, a))
}

/// La cámara: dónde está y sus ejes (a la derecha, hacia abajo y hacia donde mira).
#[derive(Clone, Copy)]
pub struct Vista {
    pub ojo: V3,
    pub ejes: [V3; 3],
}

/// Un cuadro de cara a la cámara.
#[derive(Clone, Copy)]
pub struct Cuadro {
    pub pos: V3,
    /// Semilado.
    pub lado: f32,
    pub giro: f32,
    pub gris: f32,
    /// 0..128.
    pub alfa: f32,
    pub tex: u8,
}

// ---- el tiempo

/// StgWeatherRec.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Registro {
    pub viento: V3,
    pub tam: f32,
    /// Bit 0: se borra cerca de y = 0 (el agua); bit 1: por encima del suelo.
    pub flags: u16,
    pub n: u16,
}

impl Registro {
    /// Los 24 bytes del bloque de parámetros del escenario. None si está apagado.
    pub fn leer(b: &[u8]) -> Option<Registro> {
        let f = |o: usize| f32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
        // BtlStage_BindData: la y y la z, al revés
        (b.len() >= 24 && b[16] & 1 != 0).then(|| Registro { viento: [f(0), -f(4), -f(8)], tam: f(12),
            flags: u16::from_le_bytes([b[20], b[21]]), n: u16::from_le_bytes([b[22], b[23]]) })
    }
}

#[derive(Clone, Copy)]
struct Mota {
    pos: V3,
    vel: V3,
    alfa: f32,
    vuelta: u8,
    tex: u8,
}

pub struct Tiempo {
    reg: Registro,
    motas: [Mota; MOTAS],
    angulo: i32,
    antes: V3,
    mueve: i32,
    gris: f32,
}

impl Tiempo {
    /// EftWeather_Init y EftWeatherPtcl_Reset.
    fn nuevo(reg: Registro, ntex: u32, azar: &mut Azar) -> Tiempo {
        let mut t = Tiempo { reg, motas: [Mota { pos: [0.0; 3], vel: [0.0; 3], alfa: 0.0, vuelta: 0, tex: 0 }; MOTAS], angulo: 0,
            antes: [0.0; 3], mueve: 0, gris: 128.0 };
        for m in t.motas.iter_mut() {
            m.pos = core::array::from_fn(|_| ((azar.u() & 0x3FF) as f32 - 511.0) * 0.1);
            m.tex = (azar.u() % ntex.max(1)) as u8;
        }
        t
    }

    fn vivas(&self) -> usize {
        (self.reg.n as usize).min(MOTAS)
    }

    /// EftWeather_Update y EftWeather_Move. `oscuro`: lo que oscurecen el escenario las técnicas (StgTint, 0..1).
    fn paso(&mut self, v: &Vista, oscuro: f32, azar: &mut Azar) {
        let s = crate::batalla::sin(envolver(self.angulo as f32 * TAU / 360.0)) * 0.3;
        let viento = sum(self.reg.viento, [s, 0.0, s]);
        self.angulo = (self.angulo + (azar.u() & 3) as i32) % 360;
        // EftWeather_TrackCam
        let d = largo(res(v.ojo, self.antes));
        self.antes = v.ojo;
        let mut mueve = 0;
        if d > 15.0 {
            (mueve, self.mueve) = (2, 0);
        } else if d > 4.0 {
            (mueve, self.mueve) = (1, (self.mueve + 1).min(15));
        } else if self.mueve != 0 {
            (mueve, self.mueve) = (1, self.mueve - 1);
        }
        // StgTint_IsOn: el gris baja lo mismo que el tinte sube (100 de 128) y el alfa se apaga con él
        self.gris = 128.0 - 100.0 * oscuro;
        let n = self.vivas();
        for m in self.motas[..n].iter_mut() {
            for x in m.vel.iter_mut() {
                *x = (*x + ((azar.u() & 0x1FF) as f32 - 255.0) / 255.0 * 0.02).clamp(-0.4, 0.4);
            }
            // en la vista, con la caja de 80 centrada 55 por delante
            let w = res(sum(sum(m.pos, viento), m.vel), v.ojo);
            let mut q: V3 = core::array::from_fn(|k| punto(w, v.ejes[k]));
            q[2] -= 55.0;
            for x in q.iter_mut() {
                if !(-40.0..=40.0).contains(x) {
                    m.vuelta = 3;
                    // (el juego para a las 64 vueltas: solo pasa al empezar, lejos del centro)
                    *x -= (*x / 80.0 + if *x > 0.0 { 0.5 } else { -0.5 }) as i32 as f32 * 80.0;
                }
            }
            if mueve == 2 {
                m.vuelta = 0;
            }
            q[2] += 55.0;
            m.pos = sum(v.ojo, sum(sum(esc(v.ejes[0], q[0]), esc(v.ejes[1], q[1])), esc(v.ejes[2], q[2])));
            let mut y = m.pos[1];
            if self.reg.flags & 2 != 0 && y >= 0.0 {
                y = -150.0;
            }
            let alto = 1.0 - y.max(-500.0) / -500.0;
            let lejos = largo(q) / 110.0;
            let mut a = if lejos > 1.0 || lejos <= 0.1 {
                0.0
            } else if lejos < 0.5 {
                (lejos - 0.1) * 2.5
            } else {
                1.0 - (lejos - 0.5) * 2.0
            };
            if m.vuelta != 0 {
                a *= (3 - m.vuelta) as f32 / 3.0;
                m.vuelta -= 1;
            }
            if mueve == 1 {
                a *= (30 - self.mueve) as f32 / 30.0;
            }
            a *= alto;
            if self.reg.flags & 1 != 0 && m.pos[1] + self.reg.tam + 4.0 > 0.0 {
                a *= (-(m.pos[1] + self.reg.tam) * 0.25).max(0.0);
            }
            m.alfa = a * 128.0 * (1.0 - oscuro);
        }
    }
}

// ---- las burbujas

#[derive(Clone, Copy)]
struct Burbuja {
    viva: bool,
    /// Se borra si la cámara sale del agua (EftBubble.view distinto de -1).
    camara: bool,
    pos: V3,
    vel: V3,
    freno: f32,
    tam: f32,
    giro: f32,
    alfa: f32,
    paso: f32,
    sube: f32,
    acelera: f32,
    fase: f32,
    amp: f32,
    fase_paso: f32,
    tex: u8,
}
const B0: Burbuja = Burbuja { viva: false, camara: false, pos: [0.0; 3], vel: [0.0; 3], freno: 0.0, tam: 0.0, giro: 0.0, alfa: 128.0,
    paso: 0.0, sube: 0.0, acelera: 0.0, fase: 0.0, amp: 0.0, fase_paso: 0.25, tex: 0 };

/// Un luchador en este paso, para las burbujas.
#[derive(Clone, Copy)]
pub struct Buzo<'a> {
    pub nodo: &'a dyn Fn(i32) -> Option<V3>,
    pub pos: V3,
    /// Hacia dónde mira.
    pub dir: V3,
    pub altura: f32,
    pub hundido: bool,
}

pub struct Burbujas {
    b: [Burbuja; BURBUJAS],
    /// EftBubbleChr.burst de cada uno.
    golpe: [f32; 2],
    hundido: [Option<(bool, V3)>; 2],
    reloj: f32,
}

/// Los tramos del cuerpo (EftBubble_EmitBody): de un nodo a otro, o un punto.
const HUESOS: [(i32, i32); 20] = [(0x0B, 0x0A), (0x0A, 0x09), (0x09, 0x08), (0x08, -1), (0x0F, 0x0E), (0x0E, 0x0D), (0x0D, 0x0C),
    (0x0C, -1), (0x12, 0x13), (0x13, 0x14), (0x14, 0x15), (0x15, -1), (0x20, 0x21), (0x21, 0x22), (0x22, 0x23), (0x23, -1),
    (0x03, 0x10), (0x10, 0x11), (0x11, 0x30), (0x30, -1)];

impl Burbujas {
    const fn nuevas() -> Burbujas {
        Burbujas { b: [B0; BURBUJAS], golpe: [0.0; 2], hundido: [None; 2], reloj: 0.0 }
    }

    fn poner(&mut self, b: Burbuja) {
        if let Some(x) = self.b.iter_mut().find(|x| !x.viva) {
            *x = Burbuja { viva: true, ..b };
        }
    }

    /// EftBubble_EmitCamera.
    fn de_camara(&mut self, v: &Vista, a: &mut Azar) {
        let d = |a: &mut Azar| ((a.u() % 2001) as f32 - 1000.0) * 0.015;
        let mut pos = sum(v.ojo, esc(v.ejes[2], 10.0));
        pos[1] += 20.0;
        let (x, y) = (d(a), d(a));
        pos = sum(pos, sum(esc(v.ejes[0], x), esc(v.ejes[1], y)));
        let (tex, tam) = if a.u() % 6 != 0 { (0, a.f() * 0.15 + 0.15) } else { (1, a.f() * 1.5 + 1.5) };
        self.poner(Burbuja { camara: true, pos, tam, tex, sube: -0.3, fase: a.f() * 0.5 * TAU, amp: 0.1, ..B0 });
    }

    /// EftBubble_EmitBody: cada punto del cuerpo, una de cada 120 veces.
    fn del_cuerpo(&mut self, l: &Buzo, a: &mut Azar) {
        let cada = (l.altura * 0.25).max(6.0);
        let h = l.altura * 0.05;
        for (de, hasta) in HUESOS {
            let Some(p) = (l.nodo)(de) else { continue };
            let (mut paso, mut n) = ([0.0; 3], 1);
            if let Some(q) = (hasta >= 0).then(|| (l.nodo)(hasta)).flatten() {
                let d = res(q, p);
                let m = largo(d);
                if cada < m {
                    n = (m / cada + 1.0) as i32;
                    paso = esc(d, 1.0 / n as f32);
                }
            }
            for j in 0..n {
                if a.u() % 120 != 0 {
                    continue;
                }
                let (tam, amp) = ((a.f() * 0.4 + 0.4) * h, (a.f() * 0.2 + 0.1) * h);
                let (sube, vida) = ((a.f() * -0.05 - 0.05) * h, a.f() * 0.4 + 0.6);
                self.poner(Burbuja { camara: true, pos: sum(p, esc(paso, j as f32)), vel: esc(l.dir, a.f() * 0.3 + 0.7),
                    freno: -1.0 / 8.0, tam, giro: a.f() * TAU, paso: -128.0 / (vida * 30.0), sube, acelera: 1.0 / 6.0,
                    fase: a.f() * 0.5 * TAU, amp, ..B0 });
            }
        }
    }

    /// EftBubble_EmitBurst. El juego calcula una dirección al azar y la pierde (EftBubble_RandDir recibe una copia): el punto de cada
    /// una sale del de la anterior, así que cerca del luchador solo se quedan las primeras.
    fn de_golpe(&mut self, l: &Buzo, n: i32, a: &mut Azar) {
        let h = l.altura * 0.05;
        let (mut p, mut dir) = ([0.0f32; 3], l.dir);
        for _ in 0..n {
            let (tam, sube) = ((a.f() * 4.5 + 3.0) * h, (a.f() * -0.2 - 0.2) * h);
            let (amp, dist) = ((a.f() * 0.5 + 0.3) * h, a.f() * 10.0 * h);
            p = sum(esc(p, dist), l.pos);
            dir = esc(dir, a.f() * 0.3 + 0.7);
            let (giro, fase) = (a.f() * TAU, a.f() * 0.5 * TAU);
            let tex = if a.u() & 3 != 0 { 2 } else { 3 };
            if largo(p) < 20000.0 {
                self.poner(Burbuja { pos: p, vel: dir, freno: -1.0 / 8.0, tam, alfa: 112.0, giro, sube, acelera: 1.0 / 6.0, fase, amp,
                    tex, fase_paso: 0.5, ..B0 });
            }
        }
    }

    /// Un paso con el agua a `nivel`.
    fn paso(&mut self, v: &Vista, nivel: f32, l: [Buzo; 2], a: &mut Azar) {
        for (k, l) in l.iter().enumerate() {
            // BtlFx_UpdateWaterFx: al hundirse, 5 por unidad de velocidad (de 40 a 60)
            if let Some((false, antes)) = self.hundido[k].replace((l.hundido, l.pos)).filter(|_| l.hundido && self.golpe[k] <= 0.0) {
                self.golpe[k] = (largo(res(l.pos, antes)) * 5.0).clamp(40.0, 60.0);
            }
            if self.golpe[k] > 0.0 {
                self.de_golpe(l, self.golpe[k] as i32, a);
                self.golpe[k] = (self.golpe[k] - 8.0).max(0.0);
            }
        }
        // EftBubble_UpdateAmbient: con la cámara bajo el agua
        let bajo = v.ojo[1] >= nivel;
        if bajo {
            self.reloj += if a.u() & 3 != 0 { 0.05 } else { 0.1 };
            if self.reloj > 1.0 {
                self.reloj -= 1.0;
                self.de_camara(v, a);
            }
            if l[0].hundido {
                self.del_cuerpo(&l[0], a);
            }
        }
        for b in self.b.iter_mut().filter(|b| b.viva) {
            b.pos = sum(b.pos, b.vel);
            b.pos[1] += b.sube;
            b.vel = esc(b.vel, 1.0 + b.freno);
            b.sube += b.sube * b.acelera;
            b.pos[0] += crate::batalla::cos(b.fase) * b.amp;
            b.pos[2] += crate::batalla::sin(b.fase) * b.amp;
            b.fase = envolver(b.fase + b.fase_paso);
            b.alfa += b.paso;
            b.viva = b.alfa > 0.0 && b.pos[1] - b.tam * 0.5 >= nivel && (bajo || !b.camara);
        }
    }
}

// ----

/// Lo del escenario cargado.
pub enum Aire {
    Nada,
    Tiempo(Tiempo),
    Burbujas(Burbujas),
}

pub struct Estado {
    pub que: Aire,
    azar: Azar,
}

impl Estado {
    pub const fn nuevo() -> Estado {
        Estado { que: Aire::Nada, azar: Azar(0x0A1E_5EED) }
    }

    /// `b`: la cabecera de e<NN>_aire.bin: "AIRE", 1 el tiempo o 2 las burbujas, cuántas texturas, 0, y el registro del tiempo.
    pub fn cargar(&mut self, b: &[u8]) -> bool {
        self.que = Aire::Nada;
        if b.len() < TEX || &b[..4] != b"AIRE" {
            return false;
        }
        self.que = match b[4] {
            1 => match Registro::leer(&b[16..40]) {
                Some(r) => Aire::Tiempo(Tiempo::nuevo(r, b[8] as u32, &mut self.azar)),
                None => return false,
            },
            2 => Aire::Burbujas(Burbujas::nuevas()),
            _ => return false,
        };
        true
    }

    pub fn paso(&mut self, v: &Vista, oscuro: f32, nivel: Option<f32>, l: [Buzo; 2]) {
        match &mut self.que {
            Aire::Tiempo(t) => t.paso(v, oscuro, &mut self.azar),
            Aire::Burbujas(b) => b.paso(v, nivel.unwrap_or(5.0), l, &mut self.azar),
            Aire::Nada => {}
        }
    }

    pub fn cuadros(&self, f: &mut dyn FnMut(Cuadro)) {
        match &self.que {
            Aire::Tiempo(t) => {
                // EftGfx_DrawSprite con tamaño × 16, en dieciseisavos: el semilado es el tamaño
                for m in t.motas[..t.vivas()].iter().filter(|m| m.alfa >= 1.0) {
                    f(Cuadro { pos: m.pos, lado: t.reg.tam, giro: 0.0, gris: t.gris, alfa: m.alfa, tex: m.tex });
                }
            }
            Aire::Burbujas(b) => {
                for b in b.b.iter().filter(|b| b.viva) {
                    f(Cuadro { pos: b.pos, lado: b.tam * 0.5, giro: b.giro, gris: 128.0, alfa: b.alfa, tex: b.tex });
                }
            }
            Aire::Nada => {}
        }
    }
}

/// Dónde empiezan las texturas en el archivo.
pub const TEX: usize = 48;

/// Los ejes de la cámara que mira de `ojo` a `mira` con `arriba` (coordenadas del juego).
pub fn vista(ojo: V3, mira: V3, arriba: V3) -> Vista {
    use crate::ptcl::cruz;
    let z = norm(res(mira, ojo));
    let x = norm(cruz(arriba, z));
    Vista { ojo, ejes: [x, esc(cruz(z, x), -1.0), z] }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn cabecera(tipo: u8) -> Vec<u8> {
        let mut b = b"AIRE".to_vec();
        b.extend([tipo, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0]);
        for x in [0.4f32, 0.01, 0.4, 8.0] {
            b.extend(x.to_le_bytes());
        }
        b.extend([1, 0, 0, 0, 0, 0, 27, 0]);
        b.resize(TEX, 0);
        b
    }
    fn cam(x: f32, y: f32) -> Vista {
        vista([x, y, 0.0], [x, y, 100.0], [0.0, -1.0, 0.0])
    }
    fn buzo(nodo: &dyn Fn(i32) -> Option<V3>, y: f32) -> Buzo<'_> {
        Buzo { nodo, pos: [0.0, y, 60.0], dir: [0.0, 0.0, 1.0], altura: 18.0, hundido: y > 210.0 }
    }

    #[test]
    fn la_nieve_se_queda_delante_de_la_camara() {
        let mut e = Estado::nuevo();
        assert!(e.cargar(&cabecera(1)));
        let nodo = |_: i32| None;
        for i in 0..200 {
            let v = cam(i as f32 * 2.0, -30.0);
            e.paso(&v, 0.0, None, [buzo(&nodo, 0.0); 2]);
        }
        let (mut n, v) = (0, cam(398.0, -30.0));
        e.cuadros(&mut |c| {
            let d = res(c.pos, v.ojo);
            assert!((14.9..95.1).contains(&d[2]) && d[0].abs() <= 40.1 && d[1].abs() <= 40.1, "{d:?}");
            assert!(c.alfa <= 128.0 && c.lado == 8.0);
            n += 1;
        });
        assert!(n > 10, "{n} a la vista");
        // con el escenario oscurecido del todo no se ve ninguna
        e.paso(&v, 1.0, None, [buzo(&nodo, 0.0); 2]);
        e.cuadros(&mut |_| panic!("se ve con el tinte"));
    }

    #[test]
    fn burbujas_solo_bajo_el_agua() {
        let mut e = Estado::nuevo();
        assert!(e.cargar(&cabecera(2)));
        let nodo = |k: i32| Some([k as f32, 240.0, 60.0]);
        let cuantas = |e: &Estado| {
            let mut n = 0;
            e.cuadros(&mut |_| n += 1);
            n
        };
        for _ in 0..60 {
            e.paso(&cam(0.0, 100.0), 0.0, Some(210.0), [buzo(&nodo, 0.0); 2]);
        }
        assert_eq!(cuantas(&e), 0);
        for _ in 0..120 {
            e.paso(&cam(0.0, 260.0), 0.0, Some(210.0), [buzo(&nodo, 240.0); 2]);
        }
        assert!(cuantas(&e) > 5, "{}", cuantas(&e));
        e.cuadros(&mut |c| assert!(c.pos[1] >= 210.0));
        // al sacar la cámara del agua se van las suyas y las del cuerpo
        for _ in 0..200 {
            e.paso(&cam(0.0, 100.0), 0.0, Some(210.0), [buzo(&nodo, 240.0); 2]);
        }
        assert_eq!(cuantas(&e), 0);
    }
}
