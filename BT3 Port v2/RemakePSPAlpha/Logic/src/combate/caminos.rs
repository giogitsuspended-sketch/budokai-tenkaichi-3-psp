//! Los caminos del escenario (BtlStage_GetPath, src/battle/stg_a_b.c:586), de `assets/escenarios_caminos.bin`
//! (Scripts/extraccion/export_psp_caminos.py): para el choque de golpes seguidos (0xFC). El punto 0 de cada uno es la cámara
//! (BtlClash_SetPathCut) y los demás, donde aparece la pareja (BtlChar_PlaceOnPath). Claude para mofazz.

/// Lo que ocupa la cabecera del archivo, y el escenario con más datos.
pub const CABECERA: usize = 16;
pub const LARGO: usize = 2048;
const CAMINOS: usize = 8;

#[derive(Clone, Copy)]
struct Camino {
    primero: u32,
    fin: u32,
    puntos: usize,
}

pub struct Caminos {
    b: [u8; LARGO],
    n: usize,
    c: [Camino; CAMINOS],
}

fn u(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?))
}

impl Caminos {
    pub const fn nuevos() -> Caminos {
        Caminos { b: [0; LARGO], n: 0, c: [Camino { primero: 0, fin: 0, puntos: 0 }; CAMINOS] }
    }

    /// Pone los de un escenario: `n` y sus bytes, o ninguno.
    pub fn poner(&mut self, n: usize, leer: &mut dyn FnMut(&mut [u8]) -> bool) {
        self.n = 0;
        self.b = [0; LARGO];
        if n == 0 || !leer(&mut self.b) {
            return;
        }
        let mut o = 0;
        for i in 0..n.min(CAMINOS) {
            let (Some(primero), Some(fin)) = (u(&self.b, o), u(&self.b, o + 4)) else { return };
            let puntos = o + 8;
            o = puntos + fin as usize * 20;
            if o > LARGO || primero >= fin {
                return;
            }
            self.c[i] = Camino { primero, fin, puntos };
            self.n = i + 1;
        }
    }

    /// BtlStage_GetPathCount.
    pub fn cuantos(&self) -> usize {
        self.n
    }

    /// El primer punto en el que se puede aparecer y uno más allá del último.
    pub fn rango(&self, camino: usize) -> (u32, u32) {
        self.c.get(camino).filter(|_| camino < self.n).map_or((0, 1), |c| (c.primero, c.fin))
    }

    /// Un punto en el mundo del port, con su cabeceo y su rumbo tal cual.
    fn punto(&self, camino: usize, k: u32) -> [f32; 5] {
        let c = &self.c[camino];
        let f = |i: usize| f32::from_bits(u(&self.b, c.puntos + k as usize * 20 + i * 4).unwrap_or(0));
        [f(0) * 0.1, -f(1) * 0.1, -f(2) * 0.1, f(3), f(4)]
    }

    /// BtlClash_SetPathCut: la cámara (ojo, mira).
    pub fn camara(&self, camino: usize) -> Option<([f32; 3], [f32; 3])> {
        if camino >= self.n {
            return None;
        }
        use crate::batalla::{cos, sin};
        let [x, y, z, rx, ry] = self.punto(camino, 0);
        // mira a una unidad del juego: (sin ry, −sin rx, cos ry), con la y y la z al revés que aquí
        Some(([x, y, z], [x + sin(ry) * 0.1, y + sin(rx) * 0.1, z - cos(ry) * 0.1]))
    }

    /// BtlChar_PlaceOnPath: el punto y el lado (unitario) hacia el que se pone el segundo luchador. None, si el juego no los mueve.
    pub fn sitio(&self, camino: usize, punto: u32) -> Option<([f32; 3], [f32; 2])> {
        if camino >= self.n {
            return None;
        }
        let (primero, fin) = self.rango(camino);
        let (p, c) = (self.punto(camino, punto % (fin - primero) + primero), self.punto(camino, 0));
        // side = (delta.z, 0, −delta.x) del juego, con delta desde la cámara: siempre se les ve de lado
        let s = [-(p[2] - c[2]), p[0] - c[0]];
        let l = crate::sqrt(s[0] * s[0] + s[1] * s[1]);
        (l >= 0.0001).then(|| ([p[0], p[1], p[2]], [s[0] / l, s[1] / l]))
    }
}

/// Los del escenario puesto.
static mut CAMINOS_ESC: Caminos = Caminos::nuevos();

pub fn caminos() -> &'static mut Caminos {
    unsafe { &mut *(&raw mut CAMINOS_ESC) }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_pareja_de_lado_y_la_camara_mirando_al_punto() {
        // un camino como los del juego: la cámara en (0, -10, 0) mirando a +z y la pareja a 80 por delante
        let mut c = Caminos::nuevos();
        c.poner(1, &mut |b| {
            b[..8].copy_from_slice(&[1, 0, 0, 0, 2, 0, 0, 0]);
            for (i, v) in [0.0f32, -10.0, 0.0, 0.0, 0.0, 0.0, -10.0, 80.0, 0.0, 0.0].iter().enumerate() {
                b[8 + i * 4..12 + i * 4].copy_from_slice(&v.to_le_bytes());
            }
            true
        });
        let (ojo, mira) = c.camara(0).unwrap();
        let (p, lado) = c.sitio(0, 5).unwrap();
        assert_eq!((ojo, p), ([0.0, 1.0, 0.0], [0.0, 1.0, -8.0]));
        assert!(mira[2] < 0.0 && lado[1].abs() < 1e-6 && lado[0] > 0.99, "{mira:?} {lado:?}");
        assert!(c.camara(1).is_none());
    }
}
