//! Qué pesa cuando una pelea va lenta, con «Debug Info» en los ajustes de la PSP. Al bajar de 45 FPS unos cuadros seguidos, durante 24 cuadros
//! la lista del GE lleva una señal al acabar cada parte (las de medida_cpu.rs) y se apunta a qué hora llega el GE a cada una. No dibuja nada.
//! Cada muestra, unas líneas en caida_fps.txt, junto al juego. Aquí, solo cuentas; las señales y el archivo, en main.rs.
//! Escrito por Claude, petición del usuario del 28-12-2026.

use crate::medida_cpu::N;

/// Un cuadro más largo es lento (45 FPS), y cuántos seguidos hacen falta.
pub const LENTO_US: u32 = 22_222;
const SEGUIDOS: u32 = 8;
/// Cuadros que no cuentan al empezar (la lista medida es la de dos cuadros antes), los que se suman y los de descanso.
const ESPERA: u32 = 3;
pub const CUADROS: u32 = 24;
const DESCANSO: u32 = 90;
/// Señales por lista como mucho.
pub const MARCAS: usize = 40;

/// Las partes de una lista, en el orden en que el GE llega a su final.
#[derive(Clone, Copy)]
pub struct Lista {
    pub p: [u8; MARCAS],
    pub n: usize,
}

impl Lista {
    pub const VACIA: Lista = Lista { p: [0; MARCAS], n: 0 };
    /// false = no cabe: sin señal.
    pub fn anotar(&mut self, p: u8) -> bool {
        if self.n >= MARCAS {
            return false;
        }
        self.p[self.n] = p;
        self.n += 1;
        true
    }
    /// Lo que tardó cada parte: `t`, la hora de cada señal; `ini` y `fin`, las de la lista. Lo de después de la última es de `cola`.
    /// None si faltan señales.
    pub fn partes(&self, t: &[u32], ini: u32, fin: u32, cola: usize) -> Option<[u32; N]> {
        if self.n == 0 || t.len() != self.n {
            return None;
        }
        let (mut r, mut antes) = ([0u32; N], ini);
        for (p, h) in self.p[..self.n].iter().map(|&p| p as usize % N).zip(t.iter().copied()).chain([(cola, fin)]) {
            let us = h.wrapping_sub(antes);
            // una hora fuera de orden: medida rota
            if us > 1_000_000 {
                return None;
            }
            r[p] += us;
            antes = h;
        }
        Some(r)
    }
}

#[derive(Clone, Copy)]
pub struct Muestra {
    pub ge: [u32; N],
    pub cpu: [u32; N],
    pub g: u32,
    pub c: u32,
    pub fps10: u32,
}

pub struct Caida {
    lentos: u32,
    descanso: u32,
    /// Cuadros de la muestra en curso (0 = no hay).
    n: u32,
    /// Los que trajeron las señales completas.
    buenos: u32,
    ge: [u32; N],
    cpu: [u32; N],
    resto: [u32; 3],
}

impl Caida {
    pub const fn nueva() -> Caida {
        Caida { lentos: 0, descanso: 0, n: 0, buenos: 0, ge: [0; N], cpu: [0; N], resto: [0; 3] }
    }
    /// ¿Van señales en la lista que se arma ahora?
    pub fn midiendo(&self) -> bool {
        self.n > 0
    }
    /// Un cuadro de `us` µs, con el GE en `g` y la CPU en `c`; al acabar una muestra, sus medias.
    pub fn cuadro(&mut self, us: u32, g: u32, c: u32, ge: Option<[u32; N]>, cpu: &[u32; N]) -> Option<Muestra> {
        if self.n == 0 {
            self.descanso = self.descanso.saturating_sub(1);
            self.lentos = if us > LENTO_US { self.lentos + 1 } else { 0 };
            if self.lentos >= SEGUIDOS && self.descanso == 0 {
                *self = Caida { n: 1, ..Caida::nueva() };
            }
            return None;
        }
        self.n += 1;
        if self.n <= ESPERA + 1 {
            return None;
        }
        if let Some(ge) = ge {
            self.buenos += 1;
            self.ge.iter_mut().zip(ge).for_each(|(s, v)| *s += v);
            self.cpu.iter_mut().zip(cpu).for_each(|(s, v)| *s += *v);
            self.resto.iter_mut().zip([us, g, c]).for_each(|(s, v)| *s += v);
        }
        if self.n <= ESPERA + CUADROS {
            return None;
        }
        let k = self.buenos;
        let r = (k > 0).then(|| Muestra { ge: self.ge.map(|x| x / k), cpu: self.cpu.map(|x| x / k), g: self.resto[1] / k, c: self.resto[2] / k,
            fps10: 10_000_000 / (self.resto[0] / k).max(1) });
        *self = Caida { descanso: DESCANSO, ..Caida::nueva() };
        r
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn las_partes_suman_la_lista() {
        let mut l = Lista::VACIA;
        for p in [1, 3, 8, 3] {
            assert!(l.anotar(p));
        }
        let ini = u32::MAX - 50;
        let t = [100, 400, 900, 1000].map(|x| ini.wrapping_add(x));
        let r = l.partes(&t, ini, ini.wrapping_add(1200), 14).unwrap();
        assert_eq!((r[1], r[3], r[8], r[14], r.iter().sum::<u32>()), (100, 400, 500, 200, 1200));
        assert!(l.partes(&t[..3], ini, ini, 14).is_none());
        assert!(l.partes(&[5, 4, 6, 7], 0, 9, 14).is_none());
        for _ in 0..100 {
            l.anotar(2);
        }
        assert_eq!(l.n, MARCAS);
    }

    #[test]
    fn solo_mide_si_va_lento_y_descansa() {
        let mut c = Caida::nueva();
        let (ge, cpu) = ([10; N], [5; N]);
        for i in 0..200 {
            // siete lentos seguidos no bastan
            assert!(c.cuadro(if i % 8 == 7 { 16_000 } else { 30_000 }, 1, 1, None, &cpu).is_none() && !c.midiendo());
        }
        let mut m = Vec::new();
        for i in 0..400 {
            if let Some(x) = c.cuadro(25_000, 24_000, 12_000, Some(ge), &cpu) {
                assert_eq!((x.ge, x.cpu, x.g, x.c, x.fps10), (ge, cpu, 24_000, 12_000, 400));
                assert!(!c.midiendo());
                m.push(i);
            }
        }
        assert!(m.len() > 2 && m.windows(2).all(|w| w[1] - w[0] >= (DESCANSO + CUADROS) as i32));
    }
}
