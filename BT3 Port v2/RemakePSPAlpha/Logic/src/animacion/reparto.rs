//! Qué movimientos de un archivo de animaciones están siempre en memoria y cuáles se leen de la tarjeta al usarlos: los de cada especial
//! (`0x105 + (ranura - 2) * 0x22`), menos los dos primeros, y las entradas, victorias y derrota (combate/asalto.rs). Comparten un hueco del
//! tamaño del mayor. Los dos primeros de un especial se quedan para que empiece sin esperar: el resto llega mientras se ven (datos/especial.rs).
//! Escrito por Claude, a petición del usuario (29-12-2026).

/// Los grupos que se leen al usarlos, por id. Igual en Scripts/extraccion/export_psp_tamanos.py.
pub const GRUPOS: [(usize, usize); 4] = [(0x107, 0x127), (0x129, 0x149), (0x14B, 0x16B), (0x180, 0x185)];
/// Palabras de la tabla que se leen para repartirlo; el archivo del juego tiene 0x19E.
pub const TABLA: usize = 0x1C0;

fn u32le(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

/// Cómo está repartido el archivo en el bloque: los puntos del archivo entre los que va cada grupo, dónde está el hueco y qué grupo tiene.
#[derive(Clone, Copy, Debug)]
pub struct Reparto {
    pub g: [(usize, usize); 4],
    pub hueco: usize,
    pub cual: usize,
}

impl Reparto {
    /// El archivo entero, seguido.
    pub const NO: Reparto = Reparto { g: [(0, 0); 4], hueco: 0, cual: usize::MAX };

    /// El de un archivo de `fin` bytes con la tabla `t` (contenedor: u32 n, u32 punto[n]). None si sus movimientos no van en orden.
    pub fn de(t: &[u8], fin: usize) -> Option<Reparto> {
        let n = u32le(t, 0) as usize;
        if n >= TABLA || t.len() < 4 + n * 4 {
            return None;
        }
        let p = |i: usize| u32le(t, 4 + i * 4) as usize;
        let mut antes = 4 + n * 4;
        for x in (0..n).map(p).filter(|&x| x != 0) {
            if x < antes || x > fin {
                return None;
            }
            antes = x;
        }
        let punto = |i: usize| (i..n).map(p).find(|&x| x != 0).unwrap_or(fin);
        let g = GRUPOS.map(|(a, z)| (punto(a), punto(z)));
        Some(Reparto { g, hueco: (fin - g.iter().map(|x| x.1 - x.0).sum::<usize>()).next_multiple_of(64), cual: usize::MAX })
    }
    pub fn entero(&self) -> bool {
        self.hueco == 0
    }
    fn mayor(&self) -> usize {
        self.g.iter().map(|x| x.1 - x.0).max().unwrap_or(0)
    }
    /// Bytes que ocupa repartido.
    pub fn bytes(&self) -> usize {
        self.hueco + self.mayor()
    }
    /// El grupo del punto `o` del archivo; None si está siempre.
    pub fn grupo(&self, o: usize) -> Option<usize> {
        if self.entero() { None } else { self.g.iter().position(|x| (x.0..x.1).contains(&o)) }
    }
    /// Dónde está en el bloque el punto `o` y hasta dónde sigue seguido. None: su grupo no es el del hueco.
    pub fn sitio(&self, o: usize) -> Option<(usize, usize)> {
        if self.entero() {
            return Some((o, usize::MAX));
        }
        if let Some(k) = self.grupo(o) {
            return (k == self.cual).then(|| (self.hueco + o - self.g[k].0, self.g[k].1 - o));
        }
        let antes: usize = self.g.iter().filter(|x| x.1 <= o).map(|x| x.1 - x.0).sum();
        let sigue = self.g.iter().filter(|x| x.0 > o && x.1 > x.0).map(|x| x.0).min().unwrap_or(usize::MAX);
        Some((o - antes, sigue - o))
    }
    /// Los trozos que están siempre: (punto del archivo, sitio en el bloque, bytes).
    pub fn fijos(&self, fin: usize) -> [(usize, usize, usize); 5] {
        let (mut de, mut d) = (0, 0);
        let mut r = [(0, 0, 0); 5];
        for (x, (a, z)) in r.iter_mut().zip(self.g.into_iter().chain([(fin, fin)])) {
            *x = (de, d, a - de);
            (de, d) = (z, d + a - de);
        }
        r
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Con los archivos de verdad: cada movimiento sale igual que del archivo entero, esté siempre o en el hueco.
    #[test]
    fn cada_movimiento_igual_que_en_el_archivo_entero() {
        let (mut hechos, mut antes, mut ahora) = (0, 0, 0);
        for c in 0..256 {
            let Ok(b) = std::fs::read(format!("{}c{}_anim.bin", crate::pruebas_efectos::ASSETS, c)) else { continue };
            let mut r = Reparto::de(&b[..4 + TABLA * 4], b.len()).expect("repartido");
            let mut m = vec![0u8; r.bytes()];
            for (o, d, n) in r.fijos(b.len()) {
                m[d..d + n].copy_from_slice(&b[o..o + n]);
            }
            let n = u32le(&b, 0) as usize;
            let mide = |o: usize| 8 + u32le(&b, o + 4) as usize;
            for k in [usize::MAX, 2, 0, 3, 1] {
                r.cual = k;
                if let Some(&(a, z)) = r.g.get(k) {
                    m[r.hueco..r.hueco + z - a].copy_from_slice(&b[a..z]);
                }
                for i in 0..n {
                    let o = u32le(&b, 4 + i * 4) as usize;
                    let suyo = GRUPOS.iter().position(|g| (g.0..g.1).contains(&i));
                    if o == 0 || suyo.is_some_and(|s| s != k) {
                        assert!(o == 0 || r.sitio(o).is_none(), "c{} movimiento {:#x}", c, i);
                        continue;
                    }
                    let (p, sigue) = r.sitio(o).unwrap();
                    let l = mide(o).min(b.len() - o);
                    assert!(l <= sigue && m[p..p + l] == b[o..o + l], "c{} movimiento {:#x}", c, i);
                }
            }
            (hechos, antes, ahora) = (hechos + 1, antes + b.len(), ahora + r.bytes());
        }
        if hechos > 0 {
            println!("animaciones: {} archivos, {} KB de media enteros y {} repartidos", hechos, antes / hechos / 1024, ahora / hechos / 1024);
        }
    }

    #[test]
    fn desordenado_no_se_reparte() {
        let mut t = vec![0u8; 4 + TABLA * 4];
        t[0] = 3;
        for (i, x) in [100u32, 90, 200].iter().enumerate() {
            t[4 + i * 4..8 + i * 4].copy_from_slice(&x.to_le_bytes());
        }
        assert!(Reparto::de(&t, 300).is_none());
    }
}
