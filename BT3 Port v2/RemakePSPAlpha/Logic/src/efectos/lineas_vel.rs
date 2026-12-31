//! Líneas de velocidad (EftSpdLine: src/battle/eft_m.c y eft_l_d.c): estelas blancas del cuerpo al moverse rápido y
//! rachas negras alrededor de la parte que golpea o esquiva (evento 8 de la animación).
//!
//! Coordenadas del juego G = (10x, -10y, -10z) (y hacia abajo), 30 pasos por segundo. `h` = altura × 0.05, como el juego.
//! Simplificado: el tamaño propio de la parte (BtlCharApi_GetPartUnk5C) no está en los datos del port y se usa siempre
//! el de reserva del juego (altura × 0.04).
//!
//! Lógica pura (la prueba el simulador); el dibujo está en efectos/dibujo/combate_ge.rs.

use crate::ptcl::{cruz, esc, norm, res, sum, Azar, V3};

pub const MAX_ESTELAS: usize = 30;
pub const MAX_RACHAS: usize = 40;
const MAX: usize = MAX_ESTELAS + MAX_RACHAS;
const DOS_PI: f32 = 2.0 * core::f32::consts::PI;
const ARRIBA: V3 = [0.0, -1.0, 0.0];

/// EftSpdLine_SpawnBodyTrails, sNodes: (nodo, nodo siguiente o -1).
const NODOS: [(i32, i32); 11] = [(0x0A, 0x08), (0x08, -1), (0x0E, 0x0C), (0x0C, -1), (0x13, 0x14), (0x14, 0x15),
    (0x21, 0x22), (0x22, 0x23), (0x10, 0x11), (0x11, 0x30), (0x30, -1)];

#[derive(Clone, Copy)]
pub struct Linea {
    pub viva: bool,
    dueno: u8,
    pub pos: V3,
    pub cola: V3,
    /// Dirección de la línea (para el ancho) y, en las rachas, de su avance.
    pub dir: V3,
    vel: f32,
    /// Medio ancho en los extremos.
    pub ancho: f32,
    /// 0..128 (escala del GS).
    pub alfa: f32,
    baja: f32,
    vida: f32,
}

const NADA: Linea = Linea { viva: false, dueno: 0, pos: [0.0; 3], cola: [0.0; 3], dir: [0.0; 3], vel: 0.0, ancho: 0.0,
    alfa: 0.0, baja: 0.0, vida: 0.0 };

pub struct Lineas {
    /// Estelas en 0..MAX_ESTELAS, rachas detrás.
    t: [Linea; MAX],
    azar: Azar,
}

/// Los dos ejes perpendiculares a `atras` (side = atras × arriba, up2 = atras × side). Con la dirección vertical el
/// juego normaliza un vector nulo; aquí se usa el eje x.
fn ejes(atras: V3) -> (V3, V3) {
    let mut lado = norm(cruz(atras, ARRIBA));
    if lado == [0.0; 3] {
        lado = [1.0, 0.0, 0.0];
    }
    (lado, norm(cruz(atras, lado)))
}

impl Lineas {
    pub const fn nuevas() -> Lineas {
        Lineas { t: [NADA; MAX], azar: Azar(0x2468_ACE1) }
    }

    pub fn vaciar(&mut self) {
        self.t = [NADA; MAX];
    }

    pub fn estelas(&self) -> &[Linea] {
        &self.t[..MAX_ESTELAS]
    }

    pub fn rachas(&self) -> &[Linea] {
        &self.t[MAX_ESTELAS..]
    }

    fn poner(&mut self, racha: bool, l: Linea) {
        let r = if racha { MAX_ESTELAS..MAX } else { 0..MAX_ESTELAS };
        if let Some(x) = self.t[r].iter_mut().find(|x| !x.viva) {
            *x = l;
        }
    }

    /// EftSpdLine_SpawnBodyTrails + AddTrail: una estela por nodo y las que caben cada 6 unidades hasta el siguiente.
    /// `frente`: hacia donde mira.
    pub fn crear_estelas(&mut self, dueno: u8, nodo: &dyn Fn(i32) -> Option<V3>, frente: V3, altura: f32) {
        let h = altura * 0.05;
        let atras = norm(esc(frente, -1.0));
        let (lado, up2) = ejes(atras);
        // el juego no lo pone a cero entre nodos
        let mut extra = 0usize;
        for (n, n2) in NODOS {
            let Some(p0) = nodo(n) else { continue };
            if let Some(p1) = nodo(n2) {
                let d = res(p1, p0);
                let l = crate::sqrt(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]);
                if l > 6.0 {
                    extra = (l / 6.0) as usize;
                }
            }
            for _ in 0..1 + extra.min(MAX_ESTELAS) {
                let a = self.azar.f() * DOS_PI;
                let r = self.azar.f() * h;
                let pos = sum(p0, sum(esc(lado, crate::batalla::cos(a) * r), esc(up2, crate::batalla::sin(a) * r)));
                let pos = sum(pos, esc(atras, (self.azar.f() * 5.0 + 1.5) * h));
                let ancho = (self.azar.f() * 0.1 + 0.05) * h;
                self.poner(false, Linea { viva: true, dueno, pos, cola: pos, dir: atras, ancho, alfa: 64.0, vida: 2.0,
                    ..NADA });
            }
        }
    }

    /// EftSpdLine_SpawnPartStreaks: 15 rachas alrededor de `parte` (posición del nodo), contra la velocidad `vel` de ese
    /// nodo.
    pub fn crear_rachas(&mut self, dueno: u8, parte: V3, vel: V3, altura: f32) {
        let h = altura * 0.05;
        let tam = h * 0.8;
        let atras = norm(esc(vel, -1.0));
        if atras == [0.0; 3] {
            return;
        }
        let (lado, up2) = ejes(atras);
        for _ in 0..15 {
            let a = self.azar.f() * DOS_PI;
            let radio = (self.azar.f() * 1.8 + 0.1) * tam;
            let avance = (self.azar.f() * 2.0 + 1.5) * tam;
            let pos = sum(parte, sum(esc(lado, crate::batalla::cos(a) * radio), esc(up2, crate::batalla::sin(a) * radio)));
            let pos = res(pos, esc(atras, avance));
            let cola = sum(pos, esc(atras, (self.azar.f() * 3.0 + 3.0) * tam));
            let v = (self.azar.f() * 2.0 + 1.0) * h;
            let vida = self.azar.f() * 0.09 + 0.06;
            // AddStreak: ancho 0.2 y medio en cada lado al dibujar
            self.poner(true, Linea { viva: true, dueno, pos, cola, dir: atras, vel: v, ancho: 0.1, alfa: 160.0,
                baja: 160.0 / (vida * 30.0), vida: 1.0 });
        }
    }

    /// Un paso de 30 Hz (StepTrail, StepStreak). `mov`: lo que se ha movido cada peleador desde el anterior, y su altura.
    pub fn paso(&mut self, mov: [V3; 2], altura: [f32; 2]) {
        let az = &mut self.azar;
        for (k, l) in self.t.iter_mut().enumerate().filter(|(_, l)| l.viva) {
            if k < MAX_ESTELAS {
                let d = (l.dueno as usize).min(1);
                let h = altura[d] * 0.05;
                l.pos = sum(l.pos, esc(mov[d], h * 0.2));
                l.cola = res(l.pos, esc(mov[d], (az.f() * 0.8 + 0.8) * h));
                l.vida -= 1.0;
                l.viva = l.vida > 0.0;
            } else {
                let m = esc(l.dir, l.vel);
                l.pos = sum(l.pos, m);
                l.cola = sum(l.cola, m);
                l.alfa -= l.baja;
                l.viva = l.alfa > 0.0;
            }
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn estela_dura_un_cuadro_y_mira_atras() {
        let mut l = Lineas::nuevas();
        let nodo = |n: i32| (n >= 0).then_some([0.0, -10.0, 0.0]);
        l.crear_estelas(0, &nodo, [0.0, 0.0, -1.0], 17.0);
        assert_eq!(l.estelas().iter().filter(|x| x.viva).count(), 11);
        let mov = [0.0, 0.0, -40.0];
        l.paso([mov, [0.0; 3]], [17.0; 2]);
        for x in l.estelas().iter().filter(|x| x.viva) {
            assert!(x.cola[2] > x.pos[2], "la cola queda detrás del que avanza hacia -z");
        }
        assert!(l.estelas().iter().any(|x| x.viva));
        l.paso([mov, [0.0; 3]], [17.0; 2]);
        assert!(l.estelas().iter().all(|x| !x.viva));
    }

    #[test]
    fn rachas_caben_en_la_reserva_y_se_apagan() {
        let mut l = Lineas::nuevas();
        for _ in 0..5 {
            l.crear_rachas(1, [0.0, -15.0, 0.0], [0.0, 0.0, 3.0], 17.0);
        }
        assert_eq!(l.rachas().iter().filter(|x| x.viva).count(), MAX_RACHAS);
        for _ in 0..5 {
            l.paso([[0.0; 3]; 2], [17.0; 2]);
        }
        assert!(l.rachas().iter().all(|x| !x.viva)); // como mucho 0.15 s
        // un golpe en vertical o sin velocidad no da NaN
        l.crear_rachas(0, [0.0; 3], [0.0, 5.0, 0.0], 17.0);
        l.crear_rachas(0, [0.0; 3], [0.0; 3], 17.0);
        assert!(l.rachas().iter().filter(|x| x.viva).all(|x| x.pos.iter().chain(&x.cola).all(|v| v.is_finite())));
    }
}
