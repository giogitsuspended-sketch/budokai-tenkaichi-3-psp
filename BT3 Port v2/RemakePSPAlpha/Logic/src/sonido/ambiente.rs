//! El sonido de fondo de cada escenario (StgAmb, src/battle/stg_b.c:535..960): un ADX en bucle por escenario, el archivo
//! 0x10BA4 + escenario (assets/bgm_142.adx + escenario), con un volumen que en algunos depende de la cámara (cerca del
//! agua, cerca del río del 10) y truenos al azar en el 3, el 4, el 10, el 15 y el 27.
//!
//! Escrito por Claude (sesión de combate y sonido). Coordenadas: las del juego, con la y hacia abajo.

/// Pista de assets/bgm_NNN.adx del escenario 0 (0x10BA4 − 0x10B16).
pub const PISTA: usize = 0x10BA4 - 0x10B16;

/// StgAmb_Falloff: 1 hasta `cerca` y de ahí a 0 en `lejos`.
fn caida(x: f32, cerca: f32, lejos: f32) -> f32 {
    if lejos < x {
        0.0
    } else if cerca < x {
        1.0 - (x - cerca) / (lejos - cerca)
    } else {
        1.0
    }
}

/// El río del escenario 10 (StgAmb_Update10).
const RIO: [[f32; 2]; 8] = [[-986.8, -199.5], [-652.5, -100.6], [-412.8, 174.4], [-84.31, 308.1], [284.91, 305.2],
    [549.46, 98.8], [793.67, -139.5], [1017.5, -331.4]];

/// Un trueno (StgAmb_PlaySe(8, 10, vol, pan, 0)).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Trueno {
    pub vol: i32,
    pub pan: i32,
}

pub struct Ambiente {
    esc: u32,
    /// Actualizaciones hasta el trueno siguiente.
    cuenta: i32,
    azar: u32,
}

impl Ambiente {
    pub const fn nuevo() -> Self {
        Ambiente { esc: 0, cuenta: 0, azar: 1 }
    }

    /// StgAmb_Start.
    pub fn empezar(&mut self, esc: u32, semilla: u32) {
        *self = Ambiente { esc, cuenta: 0, azar: semilla | 1 };
    }

    /// Rand_IntRange(de, a).
    fn entre(&mut self, de: i32, a: i32) -> i32 {
        self.azar ^= self.azar << 13;
        self.azar ^= self.azar >> 17;
        self.azar ^= self.azar << 5;
        de + (self.azar >> 8) as i32 % (a - de + 1)
    }

    fn trueno(&mut self, vol: (i32, i32), baja: u32) -> Option<Trueno> {
        if self.cuenta == 0 {
            self.cuenta = self.entre(0, 0xFFFF) % 90 + 90;
        }
        self.cuenta -= 1;
        if self.cuenta > 0 {
            return None;
        }
        self.cuenta = self.entre(0, 0xFFFF) % 90 + 90;
        let vol = self.entre(vol.0, vol.1) >> baja;
        Some(Trueno { vol, pan: self.entre(-15, 15) })
    }

    /// StgAmb_Update, una actualización con la cámara en `cam`: el volumen (0..0x80) y el trueno de este momento.
    pub fn paso(&mut self, cam: [f32; 3]) -> (i32, Option<Trueno>) {
        // por encima del agua (la y va hacia abajo) y distancia a su nivel
        let agua = crate::agua::nivel_juego(self.esc).unwrap_or(0.0); // BtlStage_GetWaterLevel: 0 sin agua
        let (encima, d) = (cam[1] < agua, (agua - cam[1]).max(cam[1] - agua));
        let v = match self.esc {
            0 | 1 | 5 | 6 | 8 | 23..=26 | 28 => 0x50,
            2 => {
                (if encima { caida(d, 20.0, 180.0) * 128.0 } else { caida(d, 20.0, 250.0) * 96.0 }) as i32
            }
            3 => return ((caida(d, 0.0, 700.0) * 128.0) as i32, self.trueno((0x3F, 0x7F), 0)),
            4 | 27 => return (0x3F, self.trueno((0x3F, 0x7F), 2)),
            7 => 0x40,
            9 | 29 | 30 => 0x80,
            10 => {
                let k = if encima { caida(d, 20.0, 180.0) } else { caida(d, 20.0, 250.0) };
                let cerca = RIO.iter().map(|p| (p[0] - cam[0]) * (p[0] - cam[0]) + (p[1] - cam[2]) * (p[1] - cam[2]))
                    .fold(f32::MAX, f32::min);
                let v = (k * caida(raiz(cerca), 280.0, 550.0) * 80.0) as i32;
                return (v, self.trueno((0x3F, 0x7F), 2));
            }
            11 => (caida(d, 20.0, 150.0) * 128.0) as i32,
            12 => (caida(d, 20.0, 300.0) * 96.0) as i32,
            14 => (caida(d, 20.0, 1200.0) * 96.0) as i32,
            15 => return (0x60, self.trueno((0x5F, 0x7F), 0)),
            16..=22 => 0x7F,
            _ => 0, // 13 y los que no tienen manejador (31..34)
        };
        (v, None)
    }
}

#[cfg(target_os = "psp")]
fn raiz(x: f32) -> f32 {
    unsafe { psp::math::sqrtf(x) }
}
#[cfg(not(target_os = "psp"))]
fn raiz(x: f32) -> f32 {
    x.sqrt()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_volumen_de_cada_escenario() {
        let mut a = Ambiente::nuevo();
        for (esc, cam, v) in [(0, [0.0; 3], 0x50), (9, [0.0; 3], 0x80), (13, [0.0; 3], 0), (31, [0.0; 3], 0),
            (2, [0.0, 20.0, 0.0], 128), (2, [0.0, -70.0, 0.0], 64), (2, [0.0, 280.0, 0.0], 0),
            (10, [-84.31, 200.0, 308.1], 80), (10, [-84.31, 200.0, 1308.1], 0)] {
            a.empezar(esc, 7);
            assert_eq!(a.paso(cam).0, v, "escenario {} cámara {:?}", esc, cam);
        }
    }

    #[test]
    fn truenos_cada_tres_a_seis_segundos() {
        let mut a = Ambiente::nuevo();
        a.empezar(4, 12345);
        let (mut t, mut n) = (0, 0);
        for _ in 0..3000 {
            t += 1;
            if let Some(q) = a.paso([0.0; 3]).1 {
                assert!((90..180).contains(&t), "a los {}", t);
                assert!((0x3F >> 2..=0x7F >> 2).contains(&q.vol) && (-15..=15).contains(&q.pan));
                t = 0;
                n += 1;
            }
        }
        assert!(n > 15);
    }
}
