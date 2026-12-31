//! Pistas de los movimientos descomprimidos: la rotación y la traslación de un nodo en un fotograma (BtlObjAnim_SamplePose, Quat_Unpack,
//! Quat_Slerp). El formato, en la cabecera de anim.rs.
//!
//! El resultado es el mismo, bit a bit, que recorriendo las claves una a una y abriendo los dos cuaterniones en cada llamada (`prueba::vieja`):
//!  - las claves se siguen mirando desde la primera: 608 pistas del juego no las tienen en orden y buscando por mitades salían otras poses
//!    (Scripts/efectos_rendimiento/comprobar_pistas.sh). Son 3,7 de media: no es lo que cuesta;
//!  - `Tramo` guarda, de cada nodo, los dos últimos cuaterniones ya abiertos y su ángulo. Dos poses seguidas casi siempre caen entre las mismas
//!    dos claves (96 %). Se reconoce por los propios datos empaquetados, así que no hay que vaciarlo al cambiar de movimiento.
//! Escrito por Claude, petición del usuario del 2026-12-29.

fn u16en(b: &[u8], o: usize) -> u16 {
    let b: &[u8; 2] = b[o..o + 2].try_into().unwrap();
    u16::from_le_bytes(*b)
}
fn u32en(b: &[u8], o: usize) -> u32 {
    let b: &[u8; 4] = b[o..o + 4].try_into().unwrap();
    u32::from_le_bytes(*b)
}
fn f32en(b: &[u8], o: usize) -> f32 {
    f32::from_bits(u32en(b, o))
}

/// Quat_Unpack: tres componentes de 20 bits, la mayor (índice en los bits 60..63) se reconstruye. `p` = palabras baja y alta.
pub fn quat(p: [u32; 2]) -> [f32; 4] {
    // con enteros de 32 bits: pasar uno de 64 a coma flotante es una llamada por software en la PSP
    let c = |v: u32| (v as i32 as f32 * (1.0 / 1048575.0) - 0.5) * 1.41421356;
    let a = c(p[0] & 0xFFFFF);
    let b = c((p[0] >> 20) | (p[1] & 0xFF) << 12);
    let d = c((p[1] >> 8) & 0xFFFFF);
    let w = crate::sqrt(1.0 - (a * a + b * b + d * d));
    match (p[1] >> 28) & 3 {
        0 => [w, a, b, d],
        1 => [a, w, b, d],
        2 => [a, b, w, d],
        _ => [a, b, d, w],
    }
}

/// Lo ya calculado entre las claves `k` − 1 y `k` de una pista (k = 0: nada). Una línea de la caché de datos.
#[repr(C, align(64))]
#[derive(Clone, Copy)]
pub struct Tramo {
    crudo: [u32; 4],
    a: [f32; 4],
    /// La de la clave `k`, ya con el signo del camino corto.
    b: [f32; 4],
    ang: f32,
    seno: f32,
    k: u32,
}

impl Tramo {
    pub const NO: Tramo = Tramo { crudo: [0; 4], a: [0.0; 4], b: [0.0; 4], ang: 0.0, seno: 0.0, k: 0 };

    #[cfg(test)]
    pub fn sirve(&self, k: usize) -> bool {
        self.k == k as u32
    }

    /// Lo que Quat_Slerp (src/sys/math3d.c) calcula sin mirar `t`: camino corto y ángulo entre las dos claves.
    fn poner(&mut self, k: usize, crudo: [u32; 4]) {
        let a = quat([crudo[0], crudo[1]]);
        let mut b = quat([crudo[2], crudo[3]]);
        let mut c = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
        if c < 0.0 {
            b = [-b[0], -b[1], -b[2], -b[3]];
            c = -c;
        }
        if c > 1.0 {
            c = 1.0;
        }
        let ang = crate::batalla::atan2(crate::sqrt(1.0 - c * c), c);
        *self = Tramo { crudo, a, b, ang, seno: unsafe { psp::math::sinf(ang) }, k: k as u32 };
    }

    /// El resto de Quat_Slerp: velocidad angular constante entre claves.
    fn en(&self, t: f32) -> [f32; 4] {
        let (a, b, s) = (&self.a, &self.b, self.seno);
        if s < 0.000001 {
            return *a;
        }
        let (ka, kb) = unsafe { (psp::math::sinf(self.ang * (1.0 - t)) / s, psp::math::sinf(self.ang * t) / s) };
        [a[0] * ka + b[0] * kb, a[1] * ka + b[1] * kb, a[2] * ka + b[2] * kb, a[3] * ka + b[3] * kb]
    }
}

/// Dónde están las claves de una pista: el fotograma de la 0 y su cuaternión, y lo que hay de una a otra.
struct Claves {
    n: usize,
    fr: usize,
    paso_fr: usize,
    q: usize,
    paso_q: usize,
    completa: bool,
}

enum Sitio {
    Una(usize),
    /// Entre las claves k − 1 y k, con el peso de la segunda.
    Entre(usize, f32),
}

impl Claves {
    fn de(m: &[u8], off: usize) -> Claves {
        let n = u16en(m, off + 2) as usize;
        if u16en(m, off) & 1 != 0 {
            Claves { n, fr: off + 4 + n * 8, paso_fr: 2, q: off + 4, paso_q: 8, completa: false }
        } else {
            Claves { n, fr: off + 16, paso_fr: 0x18, q: off + 20, paso_q: 0x18, completa: true }
        }
    }
    fn fotograma(&self, m: &[u8], k: usize) -> f32 {
        let o = self.fr + k * self.paso_fr;
        if self.completa { u32en(m, o) as f32 } else { u16en(m, o) as f32 }
    }
    fn crudo(&self, m: &[u8], k: usize) -> [u32; 2] {
        let o = self.q + k * self.paso_q;
        [u32en(m, o), u32en(m, o + 4)]
    }
    fn pos(&self, m: &[u8], k: usize) -> [f32; 3] {
        let o = self.q - 16 + k * self.paso_q;
        [f32en(m, o), f32en(m, o + 4), f32en(m, o + 8)]
    }
    /// La primera clave k >= 1 con f <= fotograma(k).
    fn buscar(&self, m: &[u8], f: f32) -> Sitio {
        let n = self.n;
        if n == 1 || f <= self.fotograma(m, 0) {
            return Sitio::Una(0);
        }
        let mut a = self.fotograma(m, 0);
        for k in 1..n {
            let b = self.fotograma(m, k);
            if f <= b {
                return Sitio::Entre(k, (f - a) / (b - a).max(1e-6));
            }
            a = b;
        }
        Sitio::Una(n - 1)
    }
    fn traslacion(&self, m: &[u8], s: &Sitio) -> Option<[f32; 3]> {
        self.completa.then(|| match *s {
            Sitio::Una(k) => self.pos(m, k),
            Sitio::Entre(k, t) => {
                let (a, b) = (self.pos(m, k - 1), self.pos(m, k));
                [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
            }
        })
    }
}

/// (traslación si la pista es completa, rotación) de la pista de un nodo en un fotograma. `tramo`: el del nodo; cualquiera vale, solo
/// cambia lo que tarda.
pub fn muestrear(m: &[u8], off: usize, f: f32, tramo: &mut Tramo) -> (Option<[f32; 3]>, [f32; 4]) {
    let c = Claves::de(m, off);
    let s = c.buscar(m, f);
    let q = match s {
        Sitio::Una(k) => quat(c.crudo(m, k)),
        Sitio::Entre(k, t) => {
            let ([a, b], [d, e]) = (c.crudo(m, k - 1), c.crudo(m, k));
            if tramo.k == 0 || tramo.crudo != [a, b, d, e] {
                tramo.poner(k, [a, b, d, e]);
            }
            tramo.k = k as u32;
            tramo.en(t)
        }
    };
    (c.traslacion(m, &s), q)
}

/// Solo la traslación de `muestrear`.
pub fn traslacion(m: &[u8], off: usize, f: f32) -> Option<[f32; 3]> {
    let c = Claves::de(m, off);
    if !c.completa {
        return None;
    }
    c.traslacion(m, &c.buscar(m, f))
}

#[cfg(test)]
pub mod prueba {
    use super::*;

    /// Como estaba en anim.rs hasta el 29-12-2026: la referencia.
    pub mod vieja {
        fn u16le(b: &[u8], o: usize) -> u16 {
            u16::from_le_bytes([b[o], b[o + 1]])
        }
        fn u32le(b: &[u8], o: usize) -> u32 {
            u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
        }
        fn f32le(b: &[u8], o: usize) -> f32 {
            f32::from_bits(u32le(b, o))
        }
        /// Quat_Unpack: tres componentes de 20 bits, la mayor (índice en los bits 60..63) se reconstruye.
        fn quat(p: u64) -> [f32; 4] {
            let largest = ((p >> 60) & 3) as usize;
            let mut v = [0f32; 4];
            let mut s = 0.0;
            for i in 0..3 {
                let c = (((p >> (i * 20)) & 0xFFFFF) as f32 * (1.0 / 1048575.0) - 0.5) * 1.41421356;
                v[i] = c;
                s += c * c;
            }
            let w = crate::sqrt(1.0 - s);
            let mut i = 3;
            while i > largest {
                v[i] = v[i - 1];
                i -= 1;
            }
            v[largest] = w;
            v
        }
        /// Quat_Slerp (src/sys/math3d.c): camino corto, velocidad angular constante entre claves.
        fn slerp(a: [f32; 4], mut b: [f32; 4], t: f32) -> [f32; 4] {
            let mut c = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
            if c < 0.0 {
                for v in b.iter_mut() {
                    *v = -*v;
                }
                c = -c;
            }
            if c > 1.0 {
                c = 1.0;
            }
            let ang = crate::batalla::atan2(crate::sqrt(1.0 - c * c), c);
            let s = unsafe { psp::math::sinf(ang) };
            if s < 0.000001 {
                return a;
            }
            let (ka, kb) = unsafe { (psp::math::sinf(ang * (1.0 - t)) / s, psp::math::sinf(ang * t) / s) };
            [a[0] * ka + b[0] * kb, a[1] * ka + b[1] * kb, a[2] * ka + b[2] * kb, a[3] * ka + b[3] * kb]
        }
        /// (traslación si la pista es completa, rotación) de la pista de un nodo en un fotograma.
        pub fn muestrear(m: &[u8], off: usize, f: f32) -> (Option<[f32; 3]>, [f32; 4]) {
            let flags = u16le(m, off);
            let n = u16le(m, off + 2) as usize;
            let q64 = |o: usize| u32le(m, o) as u64 | (u32le(m, o + 4) as u64) << 32;
            if flags & 1 != 0 {
                let fr = |k: usize| u16le(m, off + 4 + n * 8 + k * 2) as f32;
                let q = |k: usize| quat(q64(off + 4 + k * 8));
                if n == 1 || f <= fr(0) {
                    return (None, q(0));
                }
                for k in 1..n {
                    if f <= fr(k) {
                        let t = (f - fr(k - 1)) / (fr(k) - fr(k - 1)).max(1e-6);
                        return (None, slerp(q(k - 1), q(k), t));
                    }
                }
                (None, q(n - 1))
            } else {
                let key = |k: usize| off + 4 + k * 0x18;
                let fr = |k: usize| u32le(m, key(k) + 12) as f32;
                let p = |k: usize| [f32le(m, key(k)), f32le(m, key(k) + 4), f32le(m, key(k) + 8)];
                let q = |k: usize| quat(q64(key(k) + 16));
                if n == 1 || f <= fr(0) {
                    return (Some(p(0)), q(0));
                }
                for k in 1..n {
                    if f <= fr(k) {
                        let t = (f - fr(k - 1)) / (fr(k) - fr(k - 1)).max(1e-6);
                        let (a, b) = (p(k - 1), p(k));
                        return (Some([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]),
                                slerp(q(k - 1), q(k), t));
                    }
                }
                (Some(p(n - 1)), q(n - 1))
            }
        }
    }

    pub fn bits((t, q): (Option<[f32; 3]>, [f32; 4])) -> (Option<[u32; 3]>, [u32; 4]) {
        (t.map(|t| t.map(f32::to_bits)), q.map(f32::to_bits))
    }

    fn pista(solo_rot: bool, n: usize, semilla: &mut u32) -> Vec<u8> {
        let mut azar = || {
            *semilla = semilla.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            *semilla >> 4 ^ *semilla << 9
        };
        let mut v = vec![solo_rot as u8, 0, n as u8, 0];
        let mut fr = 0;
        let mut frs = Vec::new();
        for _ in 0..n {
            frs.push(fr);
            fr = (fr + azar() % 5).saturating_sub(if azar() % 9 == 0 { 6 } else { 0 });
        }
        for k in 0..n {
            if !solo_rot {
                (0..3).for_each(|_| v.extend(((azar() % 2000) as f32 * 0.01 - 10.0).to_le_bytes()));
                v.extend(frs[k].to_le_bytes());
            }
            v.extend(azar().to_le_bytes());
            v.extend(azar().to_le_bytes());
        }
        if solo_rot {
            frs.iter().for_each(|f| v.extend((*f as u16).to_le_bytes()));
        }
        v
    }

    #[test]
    fn la_pista_da_lo_mismo_que_recorriendola_entera() {
        let mut s = 7;
        // el mismo tramo para todas las pistas: lo de otra no puede colarse
        let mut tramo = Tramo::NO;
        for i in 0..400 {
            let m = pista(i % 2 == 0, 1 + i % 23, &mut s);
            for paso in 0..220 {
                let f = if i % 3 == 0 { (220 - paso) as f32 * 0.5 } else { paso as f32 * 0.5 } - 1.0;
                let v = vieja::muestrear(&m, 0, f);
                assert_eq!(bits(muestrear(&m, 0, f, &mut tramo)), bits(v), "pista {i} fotograma {f}");
                assert_eq!(traslacion(&m, 0, f).map(|t| t.map(f32::to_bits)), bits(v).0);
            }
        }
    }

    #[test]
    fn un_tramo_ocupa_una_linea_de_cache() {
        assert_eq!(core::mem::size_of::<Tramo>(), 64);
    }
}
