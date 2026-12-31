//! Polvo del suelo (EftGndDust: src/battle/eft_z.c, eft_z_b.c, eft_z_c.c): al deslizarse a velocidad por el suelo, al
//! aterrizar, al frenar con los pies y al arrastrarse o chocar contra el suelo.
//!
//! Coordenadas del juego G = (10x, -10y, -10z) (y hacia abajo), 30 pasos por segundo. Los dos colores son los de la luz del
//! escenario (combate_fx.bin). No portado: las variantes bajo el agua (el port no tiene agua).
//!
//! Lógica pura (la prueba el simulador); el dibujo está en efectos/dibujo/combate_ge.rs.

use crate::ptcl::{cruz, esc, norm, punto, res, sum, Azar, V3};

/// Reserva de EftGndDust: 63 piezas para los dos peleadores.
pub const MAX_PIEZAS: usize = 63;
const PI: f32 = core::f32::consts::PI;
const ARRIBA: V3 = [0.0, -1.0, 0.0];

const VIVA: u8 = 2;
const APAGANDO: u8 = 4;
/// La base sigue al peleador / la dirección es la contraria a la que mira / cuadro orientado (no sprite).
const SIGUE: u8 = 0x10;
const GIRA: u8 = 0x20;
const ORIENTADA: u8 = 0x40;

#[derive(Clone, Copy)]
struct Pieza {
    flags: u8,
    dueno: u8,
    base: V3,
    pos: V3,
    vel: V3,
    acel: V3,
    dir: V3,
    rapidez: f32,
    freno: f32,
    tam: [f32; 2],
    crece: [f32; 2],
    crece_freno: f32,
    ang: f32,
    giro: f32,
    vida: i32,
    vida_max: i32,
    apaga: i32,
    apaga_max: i32,
    escala: f32,
}

const NADA: Pieza = Pieza { flags: 0, dueno: 0, base: [0.0; 3], pos: [0.0; 3], vel: [0.0; 3], acel: [0.0; 3],
    dir: ARRIBA, rapidez: 0.0, freno: 1.0, tam: [1.0; 2], crece: [0.0; 2], crece_freno: 1.0, ang: 0.0, giro: 0.0, vida: 1,
    vida_max: 1, apaga: 1, apaga_max: 1, escala: 1.0 };

/// Lo que hay que dibujar de una pieza.
#[derive(Clone, Copy)]
pub struct Cuadro {
    pub pos: V3,
    /// Lados: en un sprite, ya con la escala del juego (mitad = tamaño / 16); en un cuadro orientado, en unidades.
    pub tam: [f32; 2],
    pub ang: f32,
    /// Some = cuadro orientado a lo largo de esta dirección (hoja 2); None = sprite (hoja 0).
    pub dir: Option<V3>,
    /// RGBA 0..255 en escala del GS (0x80 = 1).
    pub color: [f32; 4],
}

/// Emisor continuo de un peleador (deslizarse o ser arrastrado).
#[derive(Clone, Copy, Default)]
struct Emisor {
    activo: bool,
    t: u32,
    mov: V3,
}

/// Lo que hace falta de un peleador en este paso.
#[derive(Clone, Copy)]
pub struct Pie {
    pub pos: V3,
    pub mov: V3,
    /// Hacia donde mira, horizontal y unitaria.
    pub frente: V3,
    pub desliza: bool,
    pub arrastra: bool,
    /// BtlScene_GetCharScale (altura / 19.35).
    pub escala: f32,
}

pub struct Polvo {
    p: [Pieza; MAX_PIEZAS],
    desliza: [Emisor; 2],
    arrastra: [Emisor; 2],
    color: [[f32; 4]; 2],
    azar: Azar,
}

impl Polvo {
    pub const fn nuevo() -> Polvo {
        const E: Emisor = Emisor { activo: false, t: 0, mov: [0.0; 3] };
        Polvo { p: [NADA; MAX_PIEZAS], desliza: [E; 2], arrastra: [E; 2], color: [[128.0; 4]; 2], azar: Azar(0x0F1E_2D3C) }
    }

    pub fn vaciar(&mut self) {
        self.p = [NADA; MAX_PIEZAS];
        self.desliza = [Emisor::default(); 2];
        self.arrastra = [Emisor::default(); 2];
    }

    /// Colores de la luz del escenario: los 8 bytes de combate_fx.bin; el juego suma 8 al alfa de cada uno.
    pub fn poner_luz(&mut self, b: [u8; 8]) {
        for k in 0..2 {
            for j in 0..4 {
                self.color[k][j] = b[k * 4 + j] as f32 + if j == 3 { 8.0 } else { 0.0 };
            }
        }
    }

    pub fn hay(&self) -> bool {
        self.p.iter().any(|p| p.flags & VIVA != 0)
    }

    fn poner(&mut self, mut q: Pieza) {
        q.flags |= VIVA;
        q.dir = norm(q.dir);
        q.vel = esc(q.dir, q.rapidez);
        (q.vida_max, q.apaga_max) = (q.vida.max(1), q.apaga.max(1));
        if self.azar.u() & 1 != 0 {
            q.giro = -q.giro;
        }
        if let Some(x) = self.p.iter_mut().find(|x| x.flags & VIVA == 0) {
            *x = q;
        }
    }

    /// Petición 0x30: una pieza baja que sigue al peleador y una esquirla orientada contra el avance.
    fn pieza_desliza(&mut self, dueno: u8, pie: &Pie, esquirla: bool) {
        let atras = esc(pie.frente, -1.0);
        let escala = pie.escala.clamp(0.8, 2.3);
        self.poner(Pieza { flags: SIGUE | GIRA, dueno, base: pie.pos, dir: atras, rapidez: 1.1, crece: [0.1; 2], vida: 15,
            apaga: 10, escala: 50.0 * escala, ..NADA });
        if esquirla {
            // EftGndDust_SpawnChip
            let d = norm([atras[0], 0.0, atras[2]]);
            let lejos = self.azar.f() * 5.0 + 4.0;
            let pos = [d[0] * lejos, 7.0, d[2] * lejos];
            let dir = sum(esc(ARRIBA, 0.5), esc(d, 0.5));
            self.poner(Pieza { flags: SIGUE | ORIENTADA, dueno, base: pie.pos, pos, dir, tam: [0.8, 1.0],
                crece: [0.0, 0.2], vida: 5, apaga: 10, escala: 10.0 * escala, ..NADA });
        }
    }

    /// Petición 0x33: nube que gira y sube despacio.
    fn pieza_arrastra(&mut self, dueno: u8, pie: &Pie) {
        let (ang, r) = (self.azar.f() * PI, self.azar.f());
        let escala = pie.escala.clamp(0.8, 2.3);
        self.poner(Pieza { flags: SIGUE, dueno, base: pie.pos, dir: esc(pie.frente, -1.0), rapidez: 1.1 + 0.01 * r,
            acel: esc(ARRIBA, 0.005 * escala + 0.01), crece: [0.05; 2], ang, giro: 0.2, vida: 25, apaga: 10, escala: 100.0 * escala,
            ..NADA });
    }

    /// Petición 0x35 (EftGndDust_SpawnLanding) sobre el suelo en `p`: tres nubes bajas, ocho piezas en círculo y una en
    /// el centro.
    pub fn aterrizaje(&mut self, p: V3) {
        self.aterrizaje_de(p, 1.0);
    }

    /// EftGndDust_SpawnLandingScaled.
    pub fn aterrizaje_de(&mut self, p: V3, talla: f32) {
        let ini = self.azar.f() * 2.0 * PI;
        for i in 0..3 {
            let a = ini + 2.0944 * i as f32;
            let d = [crate::batalla::sin(a), 0.0, crate::batalla::cos(a)];
            let t = self.azar.f() * 0.2 + 0.6;
            let dir = sum(esc(ARRIBA, 1.0 - t), esc(d, t));
            self.poner(Pieza { flags: ORIENTADA, base: sum(p, esc(d, 2.0)), dir, tam: [5.0, 6.0], crece: [0.0, 1.0],
                crece_freno: 0.7, vida: 30, apaga: 10, escala: 10.0 * talla, ..NADA });
        }
        for i in 0..9 {
            let a = ini + 0.7854 * i as f32;
            let d = [crate::batalla::sin(a), 0.0, crate::batalla::cos(a)];
            let centro = i == 8;
            let mut base = if centro { p } else { sum(p, esc(d, 2.0)) };
            base[1] -= 3.0;
            let sube = self.azar.f() * 0.01 + if centro { 0.03 } else { 0.07 };
            let (vida, apaga) = (30 + (self.azar.u() % 10) as i32, 10 + (self.azar.u() % 5) as i32);
            let ang = self.azar.f() * 2.0 * PI;
            self.poner(Pieza { base, dir: if centro { ARRIBA } else { d }, rapidez: if centro { 0.8 } else { 7.8 } * talla,
                freno: 0.8, acel: [0.0, -sube * talla, 0.0], crece_freno: 0.7, ang, giro: 0.3, vida, apaga, escala: 350.0 * talla,
                ..NADA });
        }
    }

    /// EftGndDust_SpawnDebris con la plantilla de EftGndDust_InitTemplate: una nube donde sale un trozo de un objeto roto.
    /// No portado: el registro de polvo propio del escenario (BtlStage_GetList68); el color es el de su luz.
    pub fn escombro(&mut self, p: V3, brillo: f32) {
        let a = self.azar.f() * 2.0 * PI;
        let lejos = 17.0 + 23.0 * self.azar.f();
        let d = [crate::batalla::sin(a) * lejos, 0.0, crate::batalla::cos(a) * lejos];
        self.poner(Pieza { base: p, pos: d, dir: ARRIBA, rapidez: 0.5, freno: 0.9, crece: [0.01; 2], ang: a, vida: 30, apaga: 30,
            escala: 500.0 * brillo, ..NADA });
    }

    /// Petición 0x32 (EftGndDust_SpawnImpact): dos motas en cada pie, en el suelo. `talla`: BtlScene_GetCharScale del luchador.
    pub fn pies(&mut self, pies: [Option<V3>; 2], suelo: f32, talla: f32) {
        let talla = talla.max(0.8);
        for q in pies.into_iter().flatten() {
            let ini = self.azar.f() * 2.0 * PI;
            for i in 0..2 {
                let a = ini + 2.0944 * i as f32;
                let d = [crate::batalla::sin(a), 0.0, crate::batalla::cos(a)];
                let base = [q[0] + d[0] * 2.0, suelo - self.azar.f() * 3.0, q[2] + d[2] * 2.0];
                let (vida, apaga) = (15 + (self.azar.u() % 5) as i32, 5 + (self.azar.u() % 5) as i32);
                let escala = (25.0 + (self.azar.u() % 10) as f32) * talla;
                let (ang, sube) = (self.azar.f() * 2.0 * PI, self.azar.f() * 0.005 + 0.005);
                self.poner(Pieza { base, dir: d, rapidez: 0.3 * talla, freno: 0.8, acel: [0.0, -sube * talla, 0.0], crece: [0.05; 2], ang,
                    giro: 0.3, vida, apaga, escala, ..NADA });
            }
        }
    }

    /// Un paso de 30 Hz: emisores de los dos peleadores y piezas.
    pub fn paso(&mut self, pies: &[Pie; 2]) {
        for (k, pie) in pies.iter().enumerate() {
            for arrastra in [false, true] {
                let quiere = if arrastra { pie.arrastra } else { pie.desliza };
                let mut e = if arrastra { self.arrastra[k] } else { self.desliza[k] };
                // al parar o dar la vuelta, lo ya soltado se queda donde está
                if e.activo && (!quiere || punto(e.mov, pie.mov) < 0.0) {
                    let marca = if arrastra { 0 } else { GIRA | ORIENTADA };
                    for p in self.p.iter_mut().filter(|p| p.flags & SIGUE != 0 && p.dueno == k as u8) {
                        if (p.flags & (GIRA | ORIENTADA) != 0) == (marca != 0) {
                            p.flags &= !SIGUE;
                        }
                    }
                }
                if quiere {
                    let nuevo = !e.activo;
                    e.t = if nuevo { 0 } else { e.t + 1 };
                    if arrastra {
                        if e.t % 6 == 0 {
                            self.pieza_arrastra(k as u8, pie);
                        }
                    } else if e.t % 5 == 0 {
                        self.pieza_desliza(k as u8, pie, !nuevo);
                    }
                }
                (e.activo, e.mov) = (quiere, pie.mov);
                if arrastra {
                    self.arrastra[k] = e;
                } else {
                    self.desliza[k] = e;
                }
            }
        }
        for p in self.p.iter_mut().filter(|p| p.flags & VIVA != 0) {
            if p.flags & APAGANDO == 0 {
                p.vida -= 1;
                if p.vida <= 0 {
                    p.flags |= APAGANDO;
                }
            }
            let pie = &pies[(p.dueno as usize).min(1)];
            if p.flags & SIGUE != 0 {
                p.base = pie.pos;
                if p.flags & GIRA != 0 {
                    p.dir = esc(pie.frente, -1.0);
                    p.vel = esc(p.dir, p.rapidez);
                }
            }
            for j in 0..2 {
                p.tam[j] += p.crece[j];
                p.crece[j] *= p.crece_freno;
            }
            p.ang += p.giro * PI / 180.0;
            p.vel = sum(esc(p.vel, p.freno), p.acel);
            p.pos = sum(p.pos, p.vel);
            if p.flags & APAGANDO != 0 {
                p.apaga -= 1;
                if p.apaga <= 0 {
                    p.flags = 0;
                }
            }
        }
    }

    /// Los cuadros visibles desde `ojo` (DrawPiece). Las piezas orientadas se apagan cerca de la cámara.
    pub fn cuadros(&self, ojo: V3) -> impl Iterator<Item = Cuadro> + '_ {
        self.p.iter().filter(|p| p.flags & VIVA != 0).filter_map(move |p| {
            let t = (p.vida.max(0) as f32 / p.vida_max as f32).min(1.0);
            let mut c = [0.0; 4];
            for (j, x) in c.iter_mut().enumerate() {
                *x = self.color[0][j] * t + self.color[1][j] * (1.0 - t);
            }
            c[3] *= p.apaga as f32 / p.apaga_max as f32;
            let pos = sum(p.base, p.pos);
            let orientada = p.flags & ORIENTADA != 0;
            if orientada {
                let d = res(pos, ojo);
                c[3] *= ((punto(d, d) - 6400.0) / 16100.0).clamp(0.0, 1.0);
            }
            (c[3] >= 1.0).then_some(Cuadro { pos, tam: [p.escala * p.tam[0], p.escala * p.tam[1]], ang: p.ang,
                dir: orientada.then_some(p.dir), color: c })
        })
    }
}

/// Ejes del cuadro orientado (MakeFacingMtx, eft_aa.c): (x, z) con z a lo largo de `dir`, inclinado hacia el plano de la
/// cámara. `fwd`: hacia donde mira la cámara, unitaria. Esquinas: x · ±ancho / 2 + z · alto (v = 0) o + 0 (v = 1).
pub fn ejes_orientados(dir: V3, fwd: V3) -> (V3, V3) {
    let d = punto(fwd, dir);
    let v = if d < 0.0 { esc(fwd, -1.0) } else { fwd };
    let v = esc(norm(res(dir, v)), d.abs() * 0.5);
    let z = norm(sum(dir, v));
    let mut x = norm(cruz(fwd, z));
    if x == [0.0; 3] {
        x = [1.0, 0.0, 0.0];
    }
    (x, z)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn pie(x: f32, mov: f32, desliza: bool) -> Pie {
        Pie { pos: [x, 0.0, 0.0], mov: [mov, 0.0, 0.0], frente: [1.0, 0.0, 0.0], desliza, arrastra: false, escala: 1.0 }
    }

    #[test]
    fn el_polvo_sigue_y_se_queda_al_parar() {
        let mut p = Polvo::nuevo();
        let lejos = [0.0, -50.0, 900.0];
        let q = pie(0.0, 0.0, false);
        for i in 0..20 {
            p.paso(&[pie(i as f32 * 30.0, 30.0, true), q]);
        }
        assert!(p.cuadros(lejos).any(|c| c.pos[0] > 500.0));
        p.paso(&[pie(600.0, 30.0, false), q]);
        let antes = p.cuadros(lejos).map(|c| c.pos[0]).fold(0.0, f32::max);
        p.paso(&[pie(2000.0, 30.0, false), q]);
        assert!(p.cuadros(lejos).map(|c| c.pos[0]).fold(0.0, f32::max) < antes + 5.0);
        for _ in 0..40 {
            p.paso(&[q, q]);
        }
        assert!(!p.hay());
    }

    #[test]
    fn aterrizajes_caben_en_la_reserva() {
        let mut p = Polvo::nuevo();
        p.aterrizaje([0.0; 3]);
        let q = pie(0.0, 0.0, false);
        p.paso(&[q, q]);
        assert_eq!(p.cuadros([0.0, -50.0, 900.0]).count(), 12);
        // cerca de la cámara las tres nubes orientadas no se ven
        assert_eq!(p.cuadros([0.0, 0.0, 30.0]).filter(|c| c.dir.is_some()).count(), 0);
        for _ in 0..10 {
            p.aterrizaje([0.0; 3]);
            p.pies([Some([0.0; 3]), None], 0.0, 1.0);
        }
        for _ in 0..60 {
            p.paso(&[q, q]);
        }
        assert!(!p.hay());
    }

    #[test]
    fn ejes_sin_nan() {
        for d in [[0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [0.6, -0.8, 0.0]] {
            let (x, z) = ejes_orientados(d, [0.0, 0.0, 1.0]);
            assert!(x.iter().chain(&z).all(|v| v.is_finite()));
            assert!((punto(x, x) - 1.0).abs() < 1e-3);
        }
    }
}
