//! Cuentas del aura de carga a baja resolución (graficos/aura_media.rs): cortes de sus cuadros, cuándo se puede usar y qué
//! peleadores la tapan. Sin llamadas a la PSP.
//! Escrito por Claude, petición del usuario del 23-12-2026.

/// Vértice: posición y uv.
pub type P = [f32; 5];

/// El polígono de un cuadro (esquinas en orden) por el lado n · p + c >= 0 de cada plano; n = 0: nada.
pub fn cortar(q: &[P; 4], planos: &[([f32; 3], f32)]) -> ([P; 12], usize) {
    // dos polígonos que se alternan, sin copiarlos
    let mut pol = [[[0.0f32; 5]; 12]; 2];
    pol[0][..4].copy_from_slice(q);
    let (mut k, mut n) = (0usize, 4usize);
    for (v, c) in planos {
        let mut d = [0.0f32; 12];
        let mut fuera = false;
        for (d, p) in d.iter_mut().zip(&pol[k][..n]) {
            *d = v[0] * p[0] + v[1] * p[1] + v[2] * p[2] + c;
            fuera |= *d < 0.0;
        }
        if !fuera {
            continue;
        }
        let (a, b) = pol.split_at_mut(1);
        let (p, o) = if k == 0 { (&a[0], &mut b[0]) } else { (&b[0], &mut a[0]) };
        let mut m = 0;
        for i in 0..n {
            let e = if i + 1 == n { 0 } else { i + 1 };
            let (da, db) = (d[i], d[e]);
            if da >= 0.0 && m < 12 {
                o[m] = p[i];
                m += 1;
            }
            if ((da > 0.0 && db < 0.0) || (da < 0.0 && db > 0.0)) && m < 12 {
                let f = da / (da - db);
                for (o, (a, b)) in o[m].iter_mut().zip(p[i].iter().zip(&p[e])) {
                    *o = a + (b - a) * f;
                }
                m += 1;
            }
        }
        (k, n) = (k ^ 1, m);
        if n < 3 {
            return (pol[k], 0);
        }
    }
    (pol[k], n)
}

/// Alcance (m) del aura alrededor del peleador y desnivel que aún se toma por llano.
pub const RADIO: f32 = 4.0;
const DESNIVEL: f32 = 0.4;

/// ¿El suelo alrededor de `centro` (x, z) es llano a la altura `suelo`? `tris`: los de la caja de RADIO m.
pub fn llano(mut tris: impl Iterator<Item = [[f32; 3]; 3]>, centro: [f32; 2], suelo: f32) -> bool {
    tris.all(|t| {
        let e = |k: usize| [t[k][0] - t[0][0], t[k][1] - t[0][1], t[k][2] - t[0][2]];
        let (a, b) = (e(1), e(2));
        let n = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        if n[1].abs() < 1e-6 {
            return true; // de canto
        }
        [[-RADIO, -RADIO], [RADIO, -RADIO], [-RADIO, RADIO], [RADIO, RADIO]].iter().all(|d| {
            let (x, z) = (centro[0] + d[0] - t[0][0], centro[1] + d[1] - t[0][2]);
            (t[0][1] - (n[0] * x + n[2] * z) / n[1] - suelo).abs() <= DESNIVEL
        })
    })
}

/// Sobre qué píxeles se suma el aura entera, según el número del peleador que hay en el alfa del cuadro.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tapa {
    /// todos menos los de este número
    Distinto(u8),
    /// ninguno de los dos peleadores
    Nadie,
}

impl Tapa {
    #[cfg(test)]
    fn pasa(self, numero: u8) -> bool {
        match self {
            Tapa::Distinto(n) => numero != n,
            Tapa::Nadie => numero == 0,
        }
    }
}

/// `otro_cerca`: el otro peleador está más cerca de la cámara que el dueño del aura (`propio`, su número).
pub fn tapa(otro_cerca: bool, propio: u8) -> Tapa {
    if otro_cerca { Tapa::Nadie } else { Tapa::Distinto(propio) }
}

/// Rectángulo de pantalla de lo dibujado.
#[derive(Clone, Copy)]
pub struct Caja([f32; 4]);

impl Caja {
    pub const VACIA: Caja = Caja([f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY]);
    pub fn sumar(&mut self, x: f32, y: f32) {
        // (f32::min y max son llamadas a función en esta plataforma)
        let c = &mut self.0;
        if x < c[0] {
            c[0] = x;
        }
        if y < c[1] {
            c[1] = y;
        }
        if x > c[2] {
            c[2] = x;
        }
        if y > c[3] {
            c[3] = y;
        }
    }
    pub fn unir(&self, o: &Caja) -> Caja {
        let mut c = *self;
        c.sumar(o.0[0], o.0[1]);
        c.sumar(o.0[2], o.0[3]);
        if o.0[0] > o.0[2] { *self } else if self.0[0] > self.0[2] { *o } else { c }
    }
    /// Con `margen` px más, dentro de la pantalla (sin el borde: el filtro leería fuera de la página). None si no se ve.
    pub fn rect(&self, margen: i32) -> Option<[i32; 4]> {
        let c = self.0;
        if !(c[0] <= c[2]) || c[2] < 0.0 || c[3] < 0.0 || c[0] > 480.0 || c[1] > 272.0 {
            return None;
        }
        let r = [(c[0].max(0.0) as i32 - margen).max(1), (c[1].max(0.0) as i32 - margen).max(1),
                 ((c[2].min(480.0) + 0.999) as i32 + margen).min(479), ((c[3].min(272.0) + 0.999) as i32 + margen).min(270)];
        (r[0] < r[2] && r[1] < r[3]).then_some(r)
    }
}

/// Con el peleador pequeño en pantalla su aura son pocos píxeles: a resolución completa cuesta menos.
pub fn cerca(rect: Option<[i32; 4]>) -> bool {
    rect.is_some_and(|r| r[3] - r[1] >= 90)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const Q: [P; 4] = [[-1.0, -1.0, 0.0, 0.0, 0.0], [1.0, -1.0, 0.0, 1.0, 0.0], [1.0, 1.0, 0.0, 1.0, 1.0], [-1.0, 1.0, 0.0, 0.0, 1.0]];
    fn area(p: &[P]) -> f32 {
        (0..p.len()).map(|i| { let (a, b) = (p[i], p[(i + 1) % p.len()]); a[0] * b[1] - a[1] * b[0] }).sum::<f32>() * 0.5
    }

    #[test]
    fn las_dos_mitades_suman_el_cuadro() {
        let (a, na) = cortar(&Q, &[([1.0, 0.5, 0.0], -0.2)]);
        let (b, nb) = cortar(&Q, &[([-1.0, -0.5, 0.0], 0.2)]);
        assert!((area(&a[..na]) + area(&b[..nb]) - 4.0).abs() < 1e-5);
        // la uv sigue a la posición
        assert!(a[..na].iter().chain(&b[..nb]).all(|v| (v[3] - (v[0] + 1.0) / 2.0).abs() < 1e-5 && (v[4] - (v[1] + 1.0) / 2.0).abs() < 1e-5));
    }

    #[test]
    fn lo_que_queda_bajo_el_suelo_no_sale() {
        // suelo en y = 0,5, con la y hacia abajo como en el juego: se queda y <= 0,5
        let (p, n) = cortar(&Q, &[([0.0, -1.0, 0.0], 0.5)]);
        assert_eq!(n, 4);
        assert!(p[..n].iter().all(|v| v[1] <= 0.5) && (area(&p[..n]) - 3.0).abs() < 1e-5);
        assert_eq!(cortar(&Q, &[([0.0, -1.0, 0.0], -2.0)]).1, 0);
    }

    #[test]
    fn solo_en_suelo_llano() {
        let t = |h: [f32; 3]| [[-9.0, h[0], -9.0], [9.0, h[1], -9.0], [0.0, h[2], 9.0]];
        assert!(llano([t([2.0; 3])].into_iter(), [0.0, 0.0], 2.0));
        assert!(llano([t([2.0, 2.1, 2.1])].into_iter(), [0.0, 0.0], 2.0));
        // una cuesta, y un escalón de un metro al lado
        assert!(!llano([t([0.0, 4.0, 2.0])].into_iter(), [0.0, 0.0], 2.0));
        assert!(!llano([t([2.0; 3]), t([3.0; 3])].into_iter(), [0.0, 0.0], 2.0));
        // sin suelo (en el aire o fuera de la malla) no hay nada con lo que cortar
        assert!(llano([].into_iter(), [0.0, 0.0], 2.0));
    }

    #[test]
    fn a_quien_no_llega_la_suma_grande() {
        // nunca a su dueño (lleva aparte lo de delante); ni al otro si está más cerca de la cámara
        assert_eq!(tapa(false, 0x40), Tapa::Distinto(0x40));
        assert_eq!(tapa(true, 0x40), Tapa::Nadie);
    }

    /// Sumar primero delante sobre su dueño, y detrás + delante juntas sobre lo demás, da lo mismo que las dos capas una tras otra.
    #[test]
    fn juntar_las_capas_no_cambia_ningun_pixel() {
        let mas = |a: u32, b: u32| (a + b).min(255);
        for (fondo, det, del) in [(10, 20, 30), (200, 100, 90), (0, 255, 255), (250, 3, 1)] {
            for numero in [0u8, 0x40, 0x80] {
                for otro_cerca in [false, true] {
                    // antes: detrás sin el dueño (ni el otro si está cerca); delante sin el otro si está cerca
                    let otro = numero == 0x80 && otro_cerca;
                    let mut a = fondo;
                    if numero != 0x40 && !otro { a = mas(a, det) }
                    if !otro { a = mas(a, del) }
                    let mut b = fondo;
                    if numero == 0x40 { b = mas(b, del) }
                    if tapa(otro_cerca, 0x40).pasa(numero) { b = mas(b, mas(del, det)) }
                    assert_eq!(a, b, "{fondo} {det} {del} {numero:x} {otro_cerca}");
                }
            }
        }
    }

    #[test]
    fn la_union_de_dos_cajas() {
        let (mut a, mut b) = (Caja::VACIA, Caja::VACIA);
        a.sumar(10.0, 20.0);
        a.sumar(30.0, 40.0);
        assert_eq!(a.unir(&Caja::VACIA).rect(0), a.rect(0));
        b.sumar(25.0, 5.0);
        b.sumar(60.0, 30.0);
        assert_eq!(a.unir(&b).rect(0), Some([10, 5, 60, 40]));
    }

    #[test]
    fn la_caja_crece_y_no_sale_de_la_pantalla() {
        let mut c = Caja::VACIA;
        assert_eq!(c.rect(10), None);
        c.sumar(100.4, 50.0);
        c.sumar(200.0, 80.6);
        assert_eq!(c.rect(10), Some([90, 40, 210, 91]));
        c.sumar(-900.0, 900.0);
        assert_eq!(c.rect(10), Some([1, 40, 210, 270]));
        let mut f = Caja::VACIA;
        f.sumar(-50.0, 10.0);
        assert_eq!(f.rect(10), None);
    }

    #[test]
    fn de_lejos_no_compensa() {
        assert!(cerca(Some([100, 50, 200, 200])));
        assert!(!cerca(Some([100, 50, 120, 100])));
        assert!(!cerca(None));
    }
}
