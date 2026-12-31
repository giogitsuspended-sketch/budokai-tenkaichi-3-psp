//! Lo último que se le hace al sonido antes de darlo por el altavoz: un reverb ligero para los golpes y las voces, y un limitador. Ninguno de
//! los dos es del juego (la PS2 recorta en seco lo que se pasa y no se ha visto que active el reverb de la SPU2): los pidió el usuario el
//! 2026-12-24. Solo enteros y memoria fija. Sin dependencias de la PSP (lo prueba el simulador).

/// Muestras estéreo de cada trozo del limitador, que son también las que mira por delante: 1,5 ms.
pub const TROZO: usize = 64;
/// Lo más alto que sale (de 32768): −1 dB.
const TOPE: i32 = 29204;
const UNO: i32 = 1 << 15;

/// Limitador: si un trozo se pasa del tope, la ganancia baja en línea recta durante el trozo anterior y vuelve despacio (la mitad de lo que
/// le falta cada 50 ms). Sin picos no toca nada. Retrasa el sonido un trozo.
pub struct Limitador {
    antes: [i32; TROZO * 2],
    /// Ganancia al final del último trozo, y la que pide el que está esperando (1.15).
    gana: i32,
    pide: i32,
}

impl Limitador {
    pub const fn nuevo() -> Limitador {
        Limitador { antes: [0; TROZO * 2], gana: UNO, pide: UNO }
    }

    fn pedida(t: &[i32]) -> i32 {
        let pico = t.iter().fold(0, |p: i32, m| p.max(m.abs()));
        if pico <= TOPE { UNO } else { ((TOPE as i64) << 15).div_euclid(pico as i64) as i32 }
    }

    /// Pasa `mezcla` (estéreo, un número entero de trozos) a `sal`.
    pub fn paso(&mut self, mezcla: &[i32], sal: &mut [i16]) {
        for (t, s) in mezcla.chunks_exact(TROZO * 2).zip(sal.chunks_exact_mut(TROZO * 2)) {
            let sig = Self::pedida(t);
            // al acabar este trozo hay que estar ya en lo que pide el siguiente, y en este no pasarse de lo suyo
            let sube = self.gana + (UNO - self.gana) / 50 + 1;
            let hasta = sube.min(UNO).min(self.pide).min(sig);
            if self.gana == UNO && hasta == UNO {
                for (o, m) in s.iter_mut().zip(&self.antes) {
                    *o = (*m).clamp(-32768, 32767) as i16;
                }
            } else {
                for (k, (o, m)) in s.chunks_exact_mut(2).zip(self.antes.chunks_exact(2)).enumerate() {
                    let g = self.gana + (hasta - self.gana) * (k as i32 + 1) / TROZO as i32;
                    for c in 0..2 {
                        o[c] = ((m[c] as i64 * g as i64) >> 15).clamp(-32768, 32767) as i16;
                    }
                }
            }
            self.gana = hasta;
            self.pide = sig;
            self.antes.copy_from_slice(t);
        }
    }
}

/// Cuatro ecos con los agudos apagados y dos difusores (Schroeder), a la mitad de la frecuencia de salida. Largos en muestras de 22050 Hz.
const ECOS: [usize; 4] = [557, 641, 733, 829];
const DIFUSORES: [usize; 2] = [113, 173];
const MAYOR: usize = 829;
/// Lo que vuelve de cada eco (1.15): se apaga en medio segundo.
const VUELTA: [i32; 4] = [23100, 21900, 20700, 19400];
/// Cuánto reverb se oye en cada nivel del menú (1.15).
const NIVELES: [i32; 3] = [0, 4600, 9200];

pub struct Reverb {
    eco: [[i16; MAYOR]; 4],
    grave: [i32; 4],
    dif: [[i16; 173]; 2],
    i: [u16; 4],
    j: [u16; 2],
    /// La última salida de cada lado, para rellenar la muestra de en medio.
    antes: [i32; 2],
    /// Bloques que quedan de cola: con todo apagado no se calcula nada.
    cola: u16,
}

fn corto(x: i32) -> i16 {
    x.clamp(-32768, 32767) as i16
}

impl Reverb {
    pub const fn nuevo() -> Reverb {
        Reverb { eco: [[0; MAYOR]; 4], grave: [0; 4], dif: [[0; 173]; 2], i: [0; 4], j: [0; 2], antes: [0; 2], cola: 0 }
    }

    /// Suma a `mezcla` (estéreo) el reverb de lo que lleva en este momento. `nivel`: 0 no, 1 ligero, 2 medio.
    pub fn paso(&mut self, mezcla: &mut [i32], nivel: usize) {
        let g = NIVELES[nivel.min(2)];
        if mezcla.iter().any(|m| *m != 0) {
            self.cola = 40;
        }
        if g == 0 || self.cola == 0 {
            if self.antes != [0; 2] || self.cola > 0 {
                *self = Reverb::nuevo();
            }
            return;
        }
        self.cola -= 1;
        for m in mezcla.chunks_exact_mut(4) {
            let mut x = corto((m[0] + m[1] + m[2] + m[3]) >> 3) as i32;
            for d in 0..2 {
                let k = self.j[d] as usize;
                let v = self.dif[d][k] as i32;
                let y = v - (x >> 1);
                self.dif[d][k] = corto(x + (y >> 1));
                self.j[d] = if k + 1 == DIFUSORES[d] { 0 } else { k as u16 + 1 };
                x = y;
            }
            let mut e = [0i32; 4];
            for n in 0..4 {
                let k = self.i[n] as usize;
                e[n] = self.eco[n][k] as i32;
                self.grave[n] += (e[n] - self.grave[n]) * 5 >> 3;
                self.eco[n][k] = corto(x + (self.grave[n] * VUELTA[n] >> 15));
                self.i[n] = if k + 1 == ECOS[n] { 0 } else { k as u16 + 1 };
            }
            // cada lado oye dos ecos del derecho y dos del revés: suena ancho sin mover lo que está en el centro
            let lados = [e[0] - e[1] + e[2] - e[3], e[0] + e[1] - e[2] - e[3]];
            for c in 0..2 {
                let v = ((lados[c] as i64 * g as i64) >> 15) as i32;
                m[c] += (self.antes[c] + v) >> 1;
                m[2 + c] += v;
                self.antes[c] = v;
            }
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn pasar(e: &[i32]) -> Vec<i16> {
        let mut s = vec![0i16; e.len()];
        let mut l = Limitador::nuevo();
        for (a, b) in e.chunks(2048).zip(s.chunks_mut(2048)) {
            l.paso(a, b);
        }
        s
    }

    #[test]
    fn sin_picos_solo_se_retrasa() {
        let e: Vec<i32> = (0..8192).map(|k| (k * 37 % 50000) - 25000).collect();
        let s = pasar(&e);
        assert!(s[TROZO * 2..].iter().zip(&e).all(|(a, b)| *a as i32 == *b));
    }

    #[test]
    fn los_picos_no_pasan_del_tope_ni_dan_saltos() {
        // un seno de 200 Hz que sube de golpe a más del doble del máximo
        let e: Vec<i32> = (0..40960).map(|k| {
            let a = if (8000..16000).contains(&k) { 75000.0 } else { 9000.0 };
            ((k / 2) as f32 * 0.0285).sin().mul_add(a, 0.0) as i32
        }).collect();
        let s = pasar(&e);
        assert!(s.iter().all(|m| (*m as i32).abs() <= TOPE + 2));
        // vuelve a su volumen
        let fin = &s[39000..];
        assert!(fin.iter().map(|m| m.abs()).max().unwrap() > 8700);
    }

    #[test]
    fn el_reverb_se_apaga_y_apagado_no_toca_nada() {
        let mut r = Reverb::nuevo();
        let mut b = vec![0i32; 2048];
        (b[0], b[1]) = (30000, 30000);
        let seco = b.clone();
        r.paso(&mut b, 0);
        assert_eq!(b, seco);
        r.paso(&mut b, 1);
        let energia = |b: &[i32]| b.iter().map(|m| (*m as i64).pow(2)).sum::<i64>();
        let mut e = vec![];
        for _ in 0..60 {
            let mut v = vec![0i32; 2048];
            r.paso(&mut v, 1);
            e.push(energia(&v));
        }
        assert!(e[0] > 0 && e[20] < e[0] / 1000, "{:?}", &e[..25]);
        assert_eq!(e[59], 0);
    }

    #[test]
    fn el_reverb_no_crece() {
        let mut r = Reverb::nuevo();
        for n in 0..400 {
            let mut v: Vec<i32> = (0..2048).map(|k| if (k / 2 + n * 1024) / 50 % 2 == 0 { 20000 } else { -20000 }).collect();
            r.paso(&mut v, 2);
            assert!(v.iter().all(|m| m.abs() < 60000));
        }
    }
}
