//! Lo que dicen los luchadores en su entrada y al final del combate (BtlSeqIntroTalk_Setup y BtlSeqWinTalk_Setup, src/battle/btl_seq.c):
//! cada pareja puede tener su propio diálogo, y si no, una frase al azar. `assets/charlas.bin` (export_psp_charlas.py) trae la tabla de cada
//! personaje y las pistas de labios de sus 100 frases.
//!
//! Aquí solo hay lógica: el archivo se lee en main.rs.

/// Personajes de la tabla.
pub const PERSONAJES: usize = 161;
/// Sin frase especial en la tabla.
const NADA: u8 = 0xFF;
/// Claves de la pista de labios más larga (61 en los datos).
pub const CLAVES: usize = 64;
/// Principio de las pistas dentro de lo de un personaje.
const TABLA: usize = PERSONAJES * 4;

/// La entrada de la tabla de un luchador para su rival: frase de la entrada, si habla el segundo, frase de la victoria.
pub type Entrada = [u8; 4];
pub const SIN_TABLA: Entrada = [NADA; 4];

/// Quién habla primero en las entradas y qué dice cada uno, por turno.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Entradas {
    pub lado: [usize; 2],
    pub frase: [u8; 2],
}

/// BtlSeqIntroTalk_Setup. `t`: la entrada de cada lado para el otro; `azar`: dos bits. Mira solo la del lado 0 para saber si hay
/// diálogo, como el juego.
pub fn entradas(t: [Entrada; 2], azar: u32) -> Entradas {
    if t[0][0] == NADA {
        return Entradas { lado: [0, 1], frase: [(azar & 1) as u8, (azar >> 1 & 1) as u8] };
    }
    let lado = if t[0][1] == 0 { [0, 1] } else { [1, 0] };
    Entradas { lado, frase: lado.map(|l| t[l][0].wrapping_add(6)) }
}

/// BtlSeqWinTalk_Setup: la frase del jugador al ganar (`t`: su entrada para el que ha perdido) o al perder.
pub fn final_del_combate(gana: bool, t: Entrada, azar: u32) -> u8 {
    match gana {
        false => 0x2A,
        true if t[2] != NADA => t[2].wrapping_add(0x1E),
        true => (azar & 1) as u8 + 3,
    }
}

/// Una pista de labios (BObjLip): u16 fotograma, y el bit alto si habla.
#[derive(Clone, Copy)]
pub struct Pista {
    pub claves: [u16; CLAVES],
    pub n: usize,
}

impl Pista {
    pub const NINGUNA: Pista = Pista { claves: [0; CLAVES], n: 0 };

    pub fn clave(&self, i: usize) -> Option<(f32, bool)> {
        self.claves[..self.n].get(i).map(|k| ((k & 0x7FFF) as f32, k & 0x8000 != 0))
    }
}

/// Lee del archivo (`leer`: desplazamiento y destino) la entrada de `chara` para `otro`.
pub fn leer_entrada(leer: &mut dyn FnMut(usize, &mut [u8]) -> bool, chara: u32, otro: u32) -> Option<Entrada> {
    let ini = principio(leer, chara)?;
    let mut e = SIN_TABLA;
    ((otro as usize) < PERSONAJES && leer(ini + otro as usize * 4, &mut e)).then_some(e)
}

/// La pista de labios de la frase `frase` de `chara`.
pub fn leer_pista(leer: &mut dyn FnMut(usize, &mut [u8]) -> bool, chara: u32, frase: u8, japones: bool) -> Option<Pista> {
    let mut ini = principio(leer, chara)? + TABLA;
    let mut b = [0u8; 4];
    if !japones {
        // detrás de las del japonés
        leer(ini + 200, &mut b[..2]).then_some(())?;
        ini += 202 + u16::from_le_bytes([b[0], b[1]]) as usize * 2;
    }
    (frase < 100 && leer(ini + frase as usize * 2, &mut b)).then_some(())?;
    let (a, z) = (u16::from_le_bytes([b[0], b[1]]) as usize, u16::from_le_bytes([b[2], b[3]]) as usize);
    let n = z.checked_sub(a)?.min(CLAVES);
    let mut p = Pista { n, ..Pista::NINGUNA };
    let mut c = [0u8; CLAVES * 2];
    leer(ini + 202 + a * 2, &mut c[..n * 2]).then_some(())?;
    for (k, x) in p.claves[..n].iter_mut().zip(c.chunks_exact(2)) {
        *k = u16::from_le_bytes([x[0], x[1]]);
    }
    Some(p)
}

/// Lo que ocupan como mucho las pistas de un personaje en un idioma (1910 bytes en los datos).
const BLOQUE: usize = 2048;

/// Las pistas de las 100 frases de un luchador en el idioma en que habla, para las del combate: se leen al cargar sus voces, porque
/// abrir un archivo en mitad de la pelea la para.
pub struct Labios {
    b: [u8; BLOQUE],
    vale: bool,
}
/// Uno por lado.
pub static mut LABIOS: [Labios; 2] = [const { Labios::nuevo() }; 2];

impl Labios {
    pub const fn nuevo() -> Labios {
        Labios { b: [0; BLOQUE], vale: false }
    }

    /// Lee las de `chara`. Falso sin el archivo: entonces cada frase es un gesto corto, y las de las técnicas, las de `labios.bin`.
    pub fn cargar(&mut self, leer: &mut dyn FnMut(usize, &mut [u8]) -> bool, chara: u32, japones: bool) -> bool {
        self.vale = false;
        let Some(mut ini) = principio(leer, chara).map(|p| p + TABLA) else { return false };
        let mut c = [0u8; 2];
        if !japones {
            // detrás de las del japonés
            if !leer(ini + 200, &mut c) {
                return false;
            }
            ini += 202 + u16::from_le_bytes(c) as usize * 2;
        }
        if !leer(ini + 200, &mut c) {
            return false;
        }
        let n = 202 + u16::from_le_bytes(c) as usize * 2;
        self.vale = n <= BLOQUE && leer(ini, &mut self.b[..n]);
        self.vale
    }

    pub fn vale(&self) -> bool {
        self.vale
    }

    fn u16(&self, o: usize) -> usize {
        self.b.get(o..o + 2).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]) as usize)
    }

    /// La pista de la frase `frase`; vacía si no tiene.
    pub fn pista(&self, frase: usize) -> Pista {
        let mut p = Pista::NINGUNA;
        if self.vale && frase < 100 {
            let (a, z) = (self.u16(frase * 2), self.u16(frase * 2 + 2));
            p.n = z.saturating_sub(a).min(CLAVES);
            for i in 0..p.n {
                p.claves[i] = self.u16(202 + (a + i) * 2) as u16;
            }
        }
        p
    }

    /// La clave `i` de la frase `frase`: (fotograma, habla).
    pub fn clave(&self, frase: usize, i: usize) -> Option<(f32, bool)> {
        if !self.vale || frase >= 100 {
            return None;
        }
        let (a, z) = (self.u16(frase * 2), self.u16(frase * 2 + 2));
        (a + i < z).then(|| self.u16(202 + (a + i) * 2)).map(|k| ((k & 0x7FFF) as f32, k & 0x8000 != 0))
    }
}

fn principio(leer: &mut dyn FnMut(usize, &mut [u8]) -> bool, chara: u32) -> Option<usize> {
    let mut b = [0u8; 12];
    let bien = leer(0, &mut b) && &b[..4] == b"BT3C" && b[4] == 1 && chara < u32::from_le_bytes([b[8], b[9], b[10], b[11]]);
    (bien && leer(16 + 4 * chara as usize, &mut b[..4])).then(|| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn quien_habla_y_que_dice() {
        let e = entradas([SIN_TABLA, [3, 0, 1, 0]], 0b10);
        assert_eq!((e.lado, e.frase), ([0, 1], [0, 1]));
        // con diálogo propio; el segundo byte dice que habla antes el otro
        let e = entradas([[2, 0, NADA, 0], [5, 1, 4, 0]], 0);
        assert_eq!((e.lado, e.frase), ([0, 1], [8, 11]));
        let e = entradas([[2, 1, NADA, 0], [5, 0, 4, 0]], 0);
        assert_eq!((e.lado, e.frase), ([1, 0], [11, 8]));
        assert_eq!(final_del_combate(false, [0; 4], 1), 0x2A);
        assert_eq!(final_del_combate(true, [2, 0, NADA, 0], 1), 4);
        assert_eq!(final_del_combate(true, [2, 0, 4, 0], 1), 0x22);
    }

    #[test]
    fn el_archivo() {
        // dos personajes; el segundo, con una pista de dos claves en la frase 1 en japonés y otra de tres en la 2 en inglés
        let mut b = b"BT3C\x01\0\0\0\x02\0\0\0\x3d\0\0\0".to_vec();
        let mut uno = vec![0xFFu8; TABLA];
        uno[8..12].copy_from_slice(&[7, 1, 2, 0]);
        for (frase, claves) in [(1, vec![0u16, 0x8010]), (2, vec![0x8000, 5, 9])] {
            for f in 0..=100 {
                uno.extend((if f > frase { claves.len() as u16 } else { 0 }).to_le_bytes());
            }
            claves.iter().for_each(|c| uno.extend(c.to_le_bytes()));
        }
        for o in [28u32, 28, 28 + uno.len() as u32] {
            b.extend(o.to_le_bytes());
        }
        b.extend(uno);
        let mut leer = |o: usize, d: &mut [u8]| b.get(o..o + d.len()).map(|x| d.copy_from_slice(x)).is_some();
        assert_eq!(leer_entrada(&mut leer, 1, 2), Some([7, 1, 2, 0]));
        assert_eq!(leer_entrada(&mut leer, 2, 2), None);
        let p = leer_pista(&mut leer, 1, 1, true).unwrap();
        assert_eq!((p.n, p.clave(0), p.clave(1), p.clave(2)), (2, Some((0.0, false)), Some((16.0, true)), None));
        let p = leer_pista(&mut leer, 1, 2, false).unwrap();
        assert_eq!((p.n, p.clave(0), p.clave(2)), (3, Some((0.0, true)), Some((9.0, false))));
        assert_eq!(leer_pista(&mut leer, 1, 1, false).unwrap().n, 0);
        // las del combate, cargadas de una vez, dicen lo mismo en los dos idiomas
        let mut l = Labios::nuevo();
        assert!(l.clave(1, 0).is_none() && l.pista(1).n == 0);
        for japones in [true, false] {
            assert!(l.cargar(&mut leer, 1, japones));
            for frase in 0..100usize {
                let p = leer_pista(&mut leer, 1, frase as u8, japones).unwrap();
                assert_eq!(l.pista(frase).n, p.n);
                for i in 0..4 {
                    assert_eq!((l.clave(frase, i), l.pista(frase).clave(i)), (p.clave(i), p.clave(i)), "{japones} {frase} {i}");
                }
            }
        }
        assert!(!l.cargar(&mut leer, 2, false) && l.clave(2, 0).is_none(), "un personaje que no está");
    }
}
