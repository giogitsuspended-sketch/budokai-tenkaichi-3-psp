//! Las líneas negras de desvanecerse (EftShotFx, src/battle/eft_t_c.c): rayas verticales sobre el cuerpo y en una columna
//! a su alrededor, al desaparecer (petición 0xC), al reaparecer (0xD) y al salir en un dash desvanecido (0xE).
//!
//! Coordenadas del juego G = (10x, -10y, -10z), 30 pasos por segundo; `h` = altura × 0.05. Las tablas gEftShotFxSegs
//! (0x2ECEC0) y gEftShotFxRows (0x2ED0E8) son del ejecutable; la textura, la de las líneas de velocidad (archivo común 3,
//! entrada 0x237). Lógica pura; la dibuja efectos/dibujo/combate_ge.rs. Claude para mofazz.

use crate::ptcl::{cruz, esc, norm, res, sum, Azar, V3};

/// Clases de petición (EftShotFx_Start): 0xC, 0xD y 0xE.
pub const DESAPARECE: u8 = 1;
pub const APARECE: u8 = 2;
pub const RAFAGA: u8 = 4;

const MAX: usize = 200;
const DOS_PI: f32 = 2.0 * core::f32::consts::PI;
const ARRIBA: V3 = [0.0, -1.0, 0.0];

/// (nodo, nodo final o -1, largo base, radio base, líneas por anillo); un anillo cada 5 unidades (4 en 10 y 14). El juego
/// deja de leer en el nodo 4: las tres filas de detrás no se usan.
const CUERPO: [(i32, i32, f32, f32, u8); 20] = [(11, 10, 3.0, 1.0, 2), (10, 9, 3.0, 1.0, 2), (9, 8, 3.0, 1.0, 2),
    (8, -1, 3.0, 1.0, 1), (15, 14, 3.0, 1.0, 2), (14, 13, 3.0, 1.0, 2), (13, 12, 3.0, 1.0, 2), (12, -1, 3.0, 1.0, 1),
    (18, 19, 3.0, 1.0, 1), (19, 20, 2.5, 1.0, 1), (20, 21, 2.0, 1.0, 1), (21, -1, 1.5, 0.5, 2), (32, 33, 3.0, 1.0, 1),
    (33, 34, 2.5, 1.0, 1), (34, 35, 2.0, 1.0, 1), (35, -1, 1.5, 0.5, 2), (3, 16, 3.0, 1.0, 1), (16, 17, 3.0, 1.0, 1),
    (17, 48, 3.0, 1.0, 1), (48, -1, 3.0, 1.0, 2)];
/// (desde, hasta o -1, radio base, líneas por anillo); un anillo cada 5 unidades, largo base 3.
const COLUMNA: [(f32, f32, f32, u8); 6] =
    [(0.0, 0.2, 0.5, 1), (0.2, 0.4, 1.0, 3), (0.4, 0.6, 1.5, 5), (0.6, 0.8, 1.5, 5), (0.8, 1.0, 1.0, 3), (1.0, -1.0, 0.5, 1)];

#[derive(Clone, Copy)]
pub struct Raya {
    pos: V3,
    /// Desplazamiento en el plano de la cámara.
    lado: [f32; 2],
    /// Cuánto se acerca a la cámara.
    hacia: f32,
    largo: f32,
    /// Lo que crece (o, negativo, mengua) por actualización, y la parte de sí mismo que cambia eso.
    crece: f32,
    acel: f32,
    pub alfa: f32,
    /// Lo que cambia el alfa por actualización: al reaparecer sube, y si no baja.
    paso: f32,
    vida: i8,
    espera: i8,
}

const NADA: Raya = Raya { pos: [0.0; 3], lado: [0.0; 2], hacia: 0.0, largo: 0.0, crece: 0.0, acel: 0.0, alfa: 0.0, paso: 0.0,
    vida: 0, espera: 0 };

/// EftShotFxReq: hay dos, y si están ocupadas la petición se pierde.
#[derive(Clone, Copy)]
struct Turno {
    clase: u8,
    dueno: u8,
    n: u8,
}

pub struct Desv {
    rayas: [Raya; MAX],
    turnos: [Turno; 2],
    azar: Azar,
}

/// De quién salen: sus nodos y su altura (G).
pub struct Dueno<'a> {
    pub nodo: &'a dyn Fn(i32) -> Option<V3>,
    pub altura: f32,
}

fn largo(v: V3) -> f32 {
    crate::sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2])
}

impl Desv {
    pub const fn nuevo() -> Desv {
        Desv { rayas: [NADA; MAX], turnos: [Turno { clase: 0, dueno: 0, n: 0 }; 2], azar: Azar(0x1357_9BDF) }
    }

    pub fn vaciar(&mut self) {
        self.rayas = [NADA; MAX];
        self.turnos = [Turno { clase: 0, dueno: 0, n: 0 }; 2];
    }

    /// EftShotFx_Start; `clases`: DESAPARECE | APARECE | RAFAGA.
    pub fn pedir(&mut self, dueno: u8, clases: u8) {
        for clase in [DESAPARECE, APARECE, RAFAGA] {
            if clases & clase != 0 {
                if let Some(t) = self.turnos.iter_mut().find(|t| t.clase == 0) {
                    *t = Turno { clase, dueno, n: 0 };
                }
            }
        }
    }

    pub fn vivas(&self) -> impl Iterator<Item = &Raya> {
        self.rayas.iter().filter(|r| r.vida > 0 && r.espera == 0)
    }

    /// Un anillo de `n` rayas en `pos` (el cuerpo común de los tres EftShotFx_Spawn*). `base`: lo que no cambia de una a
    /// otra; `base.largo` es el factor del largo (2 o 10) y `ancho`, el del radio.
    fn anillo(&mut self, pos: V3, n: u8, largo: f32, radio: f32, h: f32, ancho: f32, sube: bool, base: &Raya) {
        let a0 = self.azar.f() * DOS_PI;
        for k in 0..n {
            let l = (self.azar.f() + largo) * h;
            let r = (self.azar.f() * 0.5 + radio) * h * ancho;
            let a = a0 + DOS_PI / n as f32 * k as f32;
            let alfa = (0x60 - (self.azar.u() % 16) as i32) as f32;
            let paso = alfa / if base.vida == 4 { 3.6 } else { 3.0 };
            let raya = Raya {
                pos,
                lado: [crate::batalla::sin(a) * r, crate::batalla::cos(a) * r],
                largo: l * base.largo,
                alfa: if sube { 0.0 } else { alfa },
                paso: if sube { paso } else { -paso },
                ..*base
            };
            if let Some(x) = self.rayas.iter_mut().find(|x| x.vida <= 0) {
                *x = raya;
            }
        }
    }

    /// Los anillos de `a` a `b` (o uno solo, en `a`).
    fn tramo(a: V3, b: Option<V3>, cada: f32) -> (usize, V3) {
        let Some(b) = b else { return (1, [0.0; 3]) };
        let d = res(b, a);
        let l = largo(d);
        if l <= cada {
            return (1, [0.0; 3]);
        }
        let n = (l / cada + 1.0) as usize;
        (n, esc(d, 1.0 / n as f32))
    }

    /// EftShotFx_SpawnBodyLines, con 0.1 s de vida.
    fn cuerpo(&mut self, d: &Dueno, espera: i8) {
        let h = d.altura * 0.05;
        let base = Raya { hacia: h * 5.0, largo: 2.0, vida: 3, espera, ..NADA };
        for (n, fin, l, r, cuantas) in CUERPO {
            let Some(a) = (d.nodo)(n) else { continue };
            let b = if fin >= 0 { (d.nodo)(fin) } else { None };
            let (veces, paso) = Self::tramo(a, b, if matches!(n, 10 | 14) { 4.0 } else { 5.0 });
            for j in 0..veces {
                self.anillo(sum(a, esc(paso, j as f32)), cuantas, l, r, h, 1.5, false, &base);
            }
        }
    }

    /// EftShotFx_SpawnVanishColumn (0.12 s, crece un 10 % menos cada vez) y EftShotFx_SpawnAppearColumn (`aparece`: 0.1 s,
    /// cinco veces más larga, mengua un 12,5 % menos cada vez y se va viendo): media altura en torno al nodo 3.
    fn columna(&mut self, d: &Dueno, aparece: bool) {
        let Some(centro) = (d.nodo)(3) else { return };
        let h = d.altura * 0.05;
        let alto = d.altura * 0.5;
        // de arriba abajo: la y del juego crece hacia abajo
        let y = |t: f32| [centro[0], centro[1] + (t - 0.5) * alto, centro[2]];
        let base = if aparece {
            Raya { hacia: h * 5.0, largo: 10.0, crece: -h * 7.0, acel: -1.0 / 8.0, vida: 3, ..NADA }
        } else {
            // 0.12 × 30 = 3.6: se acaba en la cuarta
            Raya { hacia: h * 5.0, largo: 2.0, crece: h * 7.0, acel: -1.0 / 10.0, vida: 4, ..NADA }
        };
        for (a, b, r, cuantas) in COLUMNA {
            let (veces, paso) = Self::tramo(y(a), (b >= 0.0).then(|| y(b)), 5.0);
            for j in 0..veces {
                self.anillo(sum(y(a), esc(paso, j as f32)), cuantas, 3.0, r, h, 1.2, aparece, &base);
            }
        }
    }

    /// EftShotFx_Update, a 30 Hz: los turnos (cinco actualizaciones cada uno) y luego las rayas.
    /// - desaparecer: el cuerpo en las dos primeras y la columna en la segunda;
    /// - reaparecer: la columna en la primera y el cuerpo en las tres últimas;
    /// - ráfaga: cuatro veces el cuerpo, de una en una, y sin columna.
    pub fn paso(&mut self, d: [&Dueno; 2]) {
        for i in 0..2 {
            let t = self.turnos[i];
            if t.clase == 0 {
                continue;
            }
            let q = d[t.dueno.min(1) as usize];
            match (t.clase, t.n) {
                (DESAPARECE, 0) | (APARECE, 2..=4) => self.cuerpo(q, 0),
                (DESAPARECE, 1) => {
                    self.cuerpo(q, 0);
                    self.columna(q, false);
                }
                (APARECE, 0) => self.columna(q, true),
                (RAFAGA, 0) => (0..4).for_each(|j| self.cuerpo(q, j)),
                _ => {}
            }
            self.turnos[i] = if t.n == 4 { Turno { clase: 0, ..t } } else { Turno { n: t.n + 1, ..t } };
        }
        for r in self.rayas.iter_mut().filter(|r| r.vida > 0) {
            if r.espera > 0 {
                r.espera -= 1;
            }
            if r.espera == 0 {
                r.vida -= 1;
                r.largo += r.crece;
                r.crece += r.crece * r.acel;
                r.alfa = (r.alfa + r.paso).max(0.0);
            }
        }
    }
}

impl Raya {
    /// EftShotFx_BuildQuad: las cuatro esquinas, vistas desde `ojo` con los ejes `der` y `arr` de la cámara.
    pub fn esquinas(&self, ojo: V3, der: V3, arr: V3) -> [V3; 4] {
        let m = sum(self.pos, esc(norm(res(ojo, self.pos)), self.hacia));
        let m = sum(m, sum(esc(der, self.lado[0]), esc(arr, self.lado[1])));
        let medio = esc(ARRIBA, self.largo * 0.5);
        let (a, b) = (sum(m, medio), res(m, medio));
        let ancho = |p: V3| esc(norm(cruz(ARRIBA, norm(res(ojo, p)))), 0.15);
        let (la, lb) = (ancho(a), ancho(b));
        [sum(a, la), res(a, la), sum(b, lb), res(b, lb)]
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn cuenta(clase: u8) -> [usize; 8] {
        let nodo = |n: i32| Some([0.0, -(n as f32) * 0.3, 0.0]);
        let q = Dueno { nodo: &nodo, altura: 17.0 };
        let mut d = Desv::nuevo();
        d.pedir(0, clase);
        core::array::from_fn(|_| {
            d.paso([&q, &q]);
            d.vivas().count()
        })
    }

    #[test]
    fn duran_lo_que_en_el_juego() {
        let c = cuenta(DESAPARECE);
        assert!(c[0] > 20 && c[1] > c[0] && c[5] == 0, "{c:?}");
        let c = cuenta(APARECE);
        assert!(c[0] > 0 && c[1] == c[0] && c[2] > 20 && c[4] > 40 && c[6] == 0, "{c:?}");
        let c = cuenta(RAFAGA);
        assert!(c[0] > 20 && c[7] == 0, "{c:?}");
    }

    #[test]
    fn dos_turnos_y_la_tercera_se_pierde() {
        let mut d = Desv::nuevo();
        d.pedir(0, DESAPARECE | APARECE);
        d.pedir(1, DESAPARECE);
        assert!(d.turnos.iter().all(|t| t.dueno == 0));
    }
}
