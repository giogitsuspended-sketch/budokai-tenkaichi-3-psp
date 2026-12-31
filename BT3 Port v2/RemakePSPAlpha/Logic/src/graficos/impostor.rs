//! Qué vista enseña un impostor de objeto rompible y el fundido al cambiar (no es del juego; petición del usuario,
//! 24-12-2026). Las 4 vistas del atlas (Scripts/extraccion/objetos_mapa.py) llevan sombreados distintos: al pasar de una
//! a otra, la nueva aparece encima de la vieja y luego la vieja se desvanece por debajo, así nunca se ve a través.
//! Con la cámara en alto entran las vistas desde arriba (4..7): la imagen va en un rectángulo inclinado CABECEO.

/// Seno y coseno de la inclinación de las vistas desde arriba (objetos_mapa.CABECEO = 40 grados).
const SEN: f32 = 0.642_787_6;
const COS: f32 = 0.766_044_4;
/// Tangente de la altura de la cámara sobre el objeto con la que entra la vista desde arriba, con la que se va y con la que
/// se elige al empezar: 23, 18 y 20 grados.
const SUBE: f32 = 0.424;
const BAJA: f32 = 0.325;
const EMPIEZA: f32 = 0.364;

/// Duración del cambio (µs).
pub const FUNDIDO: u32 = 500_000;
/// Sin dibujarse como impostor este tiempo (µs), al volver empieza directamente con la vista que toca.
const OLVIDO: u32 = 150_000;
/// La vista nueva tiene que ganar por este tanto a la de ahora: girando justo en la diagonal no va y viene. Con 4 vistas y con 8.
const VENTAJA: f32 = 1.15;
const VENTAJA_8: f32 = 1.067;

/// Hacia dónde mira cada vista: (sen, cos) de k x 45 grados.
const RUMBOS: [[f32; 2]; 8] = {
    const M: f32 = core::f32::consts::FRAC_1_SQRT_2;
    [[0.0, 1.0], [M, M], [1.0, 0.0], [M, -M], [0.0, -1.0], [-M, -M], [-1.0, 0.0], [-M, M]]
};

/// Las vistas de un impostor: cuántas hay alrededor (1, 4 u 8; otras tantas desde arriba) y seno y coseno de lo que está girado el
/// objeto respecto al de la textura.
#[derive(Clone, Copy)]
pub struct Vistas {
    pub n: u8,
    pub giro: [f32; 2],
}

impl Vistas {
    pub const UNA: Vistas = Vistas { n: 1, giro: [0.0, 1.0] };
    pub const CUATRO: Vistas = Vistas { n: 4, giro: [0.0, 1.0] };
    /// La última palabra de una parte (export_psp_arboles_giro.py): 0, las cuatro de siempre; si no, 8 | giro << 16.
    pub fn de(palabra: u32) -> Vistas {
        if palabra & 0xff != 8 {
            return Vistas::CUATRO;
        }
        let a = (palabra >> 16) as f32 * (core::f32::consts::TAU / 65536.0);
        Vistas { n: 8, giro: unsafe { [psp::math::sinf(a), psp::math::cosf(a)] } }
    }
    /// Dónde está la vista `j` en la textura: columna, fila y cuántas hay de cada.
    pub fn sitio(&self, j: u8) -> [f32; 4] {
        let (cols, filas) = if self.n == 8 { (4u8, 4u8) } else { (2, 4) };
        [(j % cols) as f32, (j / cols) as f32, cols as f32, filas as f32]
    }
}

#[derive(Clone, Copy)]
pub struct Vista {
    ahora: u8,
    antes: u8,
    /// vistas desde arriba
    alto: bool,
    inicio: u32,
    fundiendo: bool,
    /// último dibujo; `viva` = hubo alguno
    visto: u32,
    viva: bool,
}

/// Lo que se dibuja, en este orden: (vista, opacidad 0..1).
pub type Capas = [Option<(u8, f32)>; 2];

impl Vista {
    pub const NUEVA: Vista = Vista { ahora: 0, antes: 0, alto: false, inicio: 0, fundiendo: false, visto: 0, viva: false };

    /// `d`: del centro del objeto al ojo (ejes del port); `us`: el reloj.
    pub fn paso(&mut self, d: [f32; 3], v: Vistas, us: u32) -> Capas {
        let [s, c] = v.giro;
        let (dx, dz) = if v.n > 1 { (d[0] * c - d[2] * s, d[2] * c + d[0] * s) } else { (0.0, 1.0) };
        let llano = crate::sqrt(d[0] * d[0] + d[2] * d[2]);
        // la vista j mira desde el ángulo j x 90 (o 45) grados: el ojo en (sen, cos)
        let n = v.n.max(4);
        let lado = |j: u8| {
            let r = RUMBOS[(j * (8 / n)) as usize & 7];
            r[0] * dx + r[1] * dz
        };
        let mejor = (1..n).fold(0, |m, j| if lado(j) > lado(m) { j } else { m });
        if !self.viva || us.wrapping_sub(self.visto) > OLVIDO {
            let alto = d[1] > llano * EMPIEZA;
            *self = Vista { ahora: mejor + n * alto as u8, alto, viva: true, ..Vista::NUEVA };
        }
        self.visto = us;
        if self.fundiendo && us.wrapping_sub(self.inicio) >= FUNDIDO {
            self.fundiendo = false;
        }
        if !self.fundiendo {
            self.alto = d[1] > llano * if self.alto { BAJA } else { SUBE };
            let suyo = self.ahora & (n - 1);
            let gana = lado(mejor) > lado(suyo) * if n == 8 { VENTAJA_8 } else { VENTAJA };
            let nueva = if gana { mejor } else { suyo } + n * self.alto as u8;
            if nueva != self.ahora {
                (self.antes, self.ahora, self.inicio, self.fundiendo) = (self.ahora, nueva, us, true);
            }
        }
        if !self.fundiendo {
            return [Some((self.ahora, 1.0)), None];
        }
        let t = us.wrapping_sub(self.inicio) as f32 / FUNDIDO as f32 * 2.0;
        if t < 1.0 {
            [Some((self.antes, 1.0)), Some((self.ahora, t))]
        } else {
            [Some((self.antes, 2.0 - t)), Some((self.ahora, 1.0))]
        }
    }
}

/// Qué objeto de cada tipo va con el modelo del juego (petición del usuario, 25-12-2026): entre la distancia mínima (siempre el del juego) y
/// la máxima (nunca), solo el más cercano de los que se ven.
pub struct Cercanos {
    /// (tipo, objeto, distancia) de este cuadro
    ahora: [(u32, u16, f32); MAX_TIPOS],
    n: usize,
    /// (tipo, objeto) del anterior
    antes: [(u32, u16); MAX_TIPOS],
    na: usize,
}
pub const MAX_TIPOS: usize = 32;
/// El que lo tiene cuenta como si estuviera más cerca: para quitárselo, otro tiene que ganar por un 15 %. Así dos casi a la misma
/// distancia no se turnan.
const SUYO: f32 = 0.85;

impl Cercanos {
    pub const NUEVOS: Cercanos = Cercanos { ahora: [(0, 0, 0.0); MAX_TIPOS], n: 0, antes: [(0, 0); MAX_TIPOS], na: 0 };

    /// Al empezar el cuadro.
    pub fn empieza(&mut self) {
        for (a, b) in self.antes.iter_mut().zip(&self.ahora[..self.n]) {
            *a = (b.0, b.1);
        }
        (self.na, self.n) = (self.n, 0);
    }

    /// Un candidato: entero, a la vista y a menos de su distancia máxima.
    pub fn mira(&mut self, tipo: u32, objeto: u16, d: f32) {
        let d = if self.antes[..self.na].contains(&(tipo, objeto)) { d * SUYO } else { d };
        if let Some(a) = self.ahora[..self.n].iter_mut().find(|a| a.0 == tipo) {
            if d < a.2 {
                *a = (tipo, objeto, d);
            }
        } else if self.n < MAX_TIPOS {
            self.ahora[self.n] = (tipo, objeto, d);
            self.n += 1;
        }
    }

    pub fn es(&self, tipo: u32, objeto: u16) -> bool {
        self.ahora[..self.n].iter().any(|a| a.0 == tipo && a.1 == objeto)
    }
}

/// ¿Cabe entera en las coordenadas del GE una esfera (centro `p` en la vista, radio `r`)? `k`: píxeles por metro a 1 m. Su espacio va de 0 a
/// 4096 con el centro en 2048, y descarta el triángulo que se sale; dentro, aunque sea grande, lo dibuja bien y no hace falta la CPU. Se dejan
/// 500 píxeles de margen.
pub fn cabe(p: [f32; 3], r: f32, k: f32) -> bool {
    let w = -p[2] - r;
    w > 1.0 && (p[0].abs().max(p[1].abs()) + r) * k < 1548.0 * w
}

/// Lo que tarda en desvanecerse el trozo de un objeto roto en un modelo sencillo (µs).
pub const CAIDA: u32 = 700_000;

/// Cuándo se rompió cada objeto.
pub struct Caidas {
    rotos: u64,
    /// los que aún se están desvaneciendo
    vivas: u64,
    inicio: [u32; crate::destructibles::MAX_OBJ],
}

impl Caidas {
    pub const NUEVAS: Caidas = Caidas { rotos: 0, vivas: 0, inicio: [0; crate::destructibles::MAX_OBJ] };

    /// Una vez por cuadro. `rotos`: destructibles::rotos; al empezar otro combate vuelve a 0.
    pub fn paso(&mut self, rotos: u64, us: u32) {
        let mut nuevos = rotos & !self.rotos;
        self.rotos = rotos;
        self.vivas = (self.vivas | nuevos) & rotos;
        while nuevos != 0 {
            self.inicio[nuevos.trailing_zeros() as usize] = us;
            nuevos &= nuevos - 1;
        }
        let mut v = self.vivas;
        while v != 0 {
            let k = v.trailing_zeros() as usize;
            if us.wrapping_sub(self.inicio[k]) >= CAIDA {
                self.vivas &= !(1 << k);
            }
            v &= v - 1;
        }
    }

    /// Opacidad (0..1) del trozo del objeto `k`.
    pub fn opacidad(&self, k: usize, us: u32) -> f32 {
        if (self.rotos >> k) & 1 == 0 {
            1.0
        } else if (self.vivas >> k) & 1 == 0 {
            0.0
        } else {
            1.0 - us.wrapping_sub(self.inicio[k]).min(CAIDA) as f32 / CAIDA as f32
        }
    }
}

/// Opacidad del lote `j` de un modelo sencillo cuyo primer objeto es `primero`. Lotes: 0..3, los objetos `primero`..+3; 4, lo que no
/// se rompe; 5, el interior que queda; 6, el interior que cae con el primer objeto. Los dos interiores solo se ven con algo roto (`rotos`,
/// los de su grupo).
pub fn trozo(j: usize, primero: u16, rotos: u64, c: &Caidas, us: u32) -> f32 {
    match j {
        0..=3 => c.opacidad(primero as usize + j, us),
        4 => 1.0,
        _ if rotos == 0 => 0.0,
        5 => 1.0,
        _ => c.opacidad(primero as usize, us),
    }
}

/// Los tres huesos de un objeto que se mece (export_psp_mecidos.py): una cadena vertical que gira en el plano x-y.
#[derive(Clone, Copy)]
pub struct Vaiven {
    /// altura de sus pivotes sobre el pie
    pub alto: [f32; 3],
    /// giro máximo de cada uno, sobre el anterior (radianes)
    pub giro: [f32; 3],
    /// pasos de 30 Hz de una ida y vuelta (StgModel_UpdateAnims avanza 2 cuadros en cada uno)
    pub pasos: f32,
}

/// Los tres huesos en un paso (`Vaiven::huesos`).
pub type Postura = [[f32; 4]; 3];
pub const MAX_POSTURAS: usize = 75;

impl Vaiven {
    /// Por hueso, seno y coseno de su giro y su traslación en x e y: el punto (x, y) del modelo en reposo va a
    /// (x cos - y sen + tx, x sen + y cos + ty). `fase`: 0..1.
    pub fn huesos(&self, fase: f32) -> Postura {
        let k = unsafe { psp::math::cosf(fase * core::f32::consts::TAU) };
        let h = self.alto;
        let (mut a, mut p) = (0.0f32, [0.0, h[0]]);
        let mut sc = [0.0f32, 1.0];
        core::array::from_fn(|i| {
            if i > 0 {
                // el pivote, llevado por el hueso anterior
                let l = h[i] - h[i - 1];
                p = [p[0] - l * sc[0], p[1] + l * sc[1]];
            }
            a += self.giro[i] * k;
            sc = unsafe { [psp::math::sinf(a), psp::math::cosf(a)] };
            [sc[0], sc[1], p[0] + h[i] * sc[0], p[1] - h[i] * sc[1]]
        })
    }

    /// Las posturas de un vaivén entero, una por paso: se calculan al cargar.
    pub fn posturas(&self, t: &mut [Postura; MAX_POSTURAS]) {
        let n = self.n();
        for (i, p) in t.iter_mut().enumerate().take(n) {
            *p = self.huesos(i as f32 / n as f32);
        }
    }

    fn n(&self) -> usize {
        (self.pasos.max(1.0) as usize).min(MAX_POSTURAS)
    }

    /// La postura de un objeto: donde empieza (el juego lo elige al azar, StgModel_ResetAnims) más lo que lleva.
    pub fn cual(&self, objeto: u16, pasos: u32) -> usize {
        let n = self.n() as u32;
        ((pasos % n + objeto as u32 * 29) % n) as usize
    }
}

/// Las esquinas (abajo izquierda, abajo derecha, arriba izquierda, arriba derecha) del rectángulo de una vista, de cara al ojo en
/// horizontal. Desde arriba, inclinado CABECEO y con todo el cilindro del objeto dentro (objetos_mapa._pintar); como su
/// borde de abajo quedaría bajo el suelo, se acerca al ojo en línea recta, que no cambia lo que se ve. None con el ojo justo encima.
pub fn esquinas(pie: [f32; 3], ancho: f32, alto: f32, ojo: [f32; 3], arriba: bool) -> Option<[[f32; 3]; 4]> {
    let (dx, dz) = (ojo[0] - pie[0], ojo[2] - pie[2]);
    let l2 = dx * dx + dz * dz;
    if l2 < 1e-6 {
        return None;
    }
    let l = crate::sqrt(l2);
    let (hx, hz) = (dx / l, dz / l);
    let r = ancho * 0.5;
    if !arriba {
        let p = |s: f32, y: f32| [pie[0] + hz * r * s, pie[1] + y, pie[2] - hx * r * s];
        return Some([p(-1.0, 0.0), p(1.0, 0.0), p(-1.0, alto), p(1.0, alto)]);
    }
    let semi = alto * 0.5 * COS + r * SEN;
    let p = |s: f32, b: f32| [pie[0] + hz * r * s - hx * b * SEN, pie[1] + alto * 0.5 + b * COS, pie[2] - hx * r * s - hz * b * SEN];
    let mut q = [p(-1.0, -semi), p(1.0, -semi), p(-1.0, semi), p(1.0, semi)];
    let falta = pie[1] + 0.05 - q[0][1];
    let sube = ojo[1] - q[0][1];
    if falta > 0.0 && sube > falta {
        let t = falta / sube;
        for v in q.iter_mut() {
            for k in 0..3 {
                v[k] += (ojo[k] - v[k]) * t;
            }
        }
    }
    Some(q)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_vaiven_no_separa_los_huesos() {
        let v = Vaiven { alto: [0.5, 3.4, 7.3], giro: [0.01, 0.05, 0.11], pasos: 75.0 };
        let lleva = |h: [f32; 4], x: f32, y: f32| [x * h[1] - y * h[0] + h[2], x * h[0] + y * h[1] + h[3]];
        let mut t = [[[0.0f32; 4]; 3]; MAX_POSTURAS];
        v.posturas(&mut t);
        for i in 0..75 {
            let h = t[v.cual(36, i)];
            assert!(lleva(h[0], 0.0, 0.5).iter().zip([0.0, 0.5]).all(|(x, y)| (x - y).abs() < 1e-5));
            for (k, y) in [(1, 3.4), (2, 7.3)] {
                let (a, b) = (lleva(h[k - 1], 0.0, y), lleva(h[k], 0.0, y));
                assert!((a[0] - b[0]).abs() < 1e-4 && (a[1] - b[1]).abs() < 1e-4, "{a:?} {b:?}");
            }
        }
        // en el extremo, los giros sumados; a la mitad, recto
        assert!((v.huesos(0.0)[2][0] - 0.17f32.sin()).abs() < 1e-5 && v.huesos(0.25)[2][0].abs() < 1e-5);
        assert_eq!(v.cual(36, 0), v.cual(36, 75));
        assert!(v.cual(36, 0) != v.cual(37, 0) && (v.cual(36, 1) + 75 - v.cual(36, 0)) % 75 == 1);
    }

    #[test]
    fn ocho_vistas_y_el_giro_de_cada_objeto() {
        let grados = |v: Vistas, a: f32, y: f32| {
            let r = a.to_radians();
            Vista::NUEVA.paso([r.sin() * 10.0, y, r.cos() * 10.0], v, 0)[0].unwrap().0
        };
        let v = Vistas::de(8);
        for k in 0..8u8 {
            for a in [-20.0f32, 0.0, 20.0] {
                assert_eq!(grados(v, k as f32 * 45.0 + a, 0.0), k);
                assert_eq!(grados(v, k as f32 * 45.0 + a, 9.0), k + 8);
            }
        }
        // un objeto girado 90 grados enseña a la cámara lo que el de la textura enseña 90 grados antes
        let g = Vistas::de(8 | 16384 << 16);
        assert_eq!((grados(g, 90.0, 0.0), grados(g, 135.0, 0.0), grados(g, 0.0, 0.0)), (0, 1, 6));
        // las cuatro de siempre
        let q = Vistas::de(0);
        assert_eq!([0.0, 90.0, 180.0, 270.0].map(|a| grados(q, a, 0.0)), [0, 1, 2, 3]);
        assert_eq!((v.sitio(13), q.sitio(5)), ([1.0, 3.0, 4.0, 4.0], [1.0, 2.0, 2.0, 4.0]));
        // entre dos vistas no va y viene
        let mut w = Vista::NUEVA;
        let en = |w: &mut Vista, a: f32, us: u32| w.paso([a.to_radians().sin(), 0.0, a.to_radians().cos()], v, us);
        en(&mut w, 0.0, 0);
        assert_eq!((en(&mut w, 24.0, 10)[1], en(&mut w, 21.0, 20)[1]), (None, None));
        assert_eq!(en(&mut w, 30.0, 30)[1].map(|c| c.0), Some(1));
    }

    #[test]
    fn el_mas_cercano_de_cada_tipo_sin_turnarse() {
        let mut c = Cercanos::NUEVOS;
        let cuadro = |c: &mut Cercanos, v: &[(u32, u16, f32)]| {
            c.empieza();
            v.iter().for_each(|x| c.mira(x.0, x.1, x.2));
            (0..40).filter(|&o| v.iter().any(|x| x.1 == o && c.es(x.0, o))).collect::<Vec<u16>>()
        };
        assert_eq!(cuadro(&mut c, &[(1, 5, 20.0), (1, 6, 18.0), (2, 7, 30.0)]), [6, 7]);
        // el 5 se acerca un poco: sigue el 6; claramente más cerca, pasa al 5 y ya no vuelve por poco
        assert_eq!(cuadro(&mut c, &[(1, 5, 17.0), (1, 6, 18.0)]), [6]);
        assert_eq!(cuadro(&mut c, &[(1, 5, 15.0), (1, 6, 18.0)]), [5]);
        assert_eq!(cuadro(&mut c, &[(1, 5, 18.0), (1, 6, 17.0)]), [5]);
        // si deja de verse o se rompe, el siguiente
        assert_eq!(cuadro(&mut c, &[(1, 6, 25.0)]), [6]);
        assert!(cuadro(&mut c, &[]).is_empty());
        // más tipos de los que caben: los que sobran, ninguno
        let v: Vec<_> = (0..39u32).map(|t| (t, t as u16, 5.0)).collect();
        assert_eq!(cuadro(&mut c, &v).len(), MAX_TIPOS);
    }

    #[test]
    fn la_esfera_que_cabe_no_se_sale_del_ge() {
        let k = 260.0;
        // delante, de lado, y la cámara dentro o al lado
        assert!(cabe([0.0, 0.0, -30.0], 11.0, k) && cabe([18.0, 0.0, -21.0], 11.0, k));
        assert!(!cabe([0.0, 0.0, -10.0], 11.0, k) && !cabe([20.0, 0.0, -13.0], 11.0, k) && !cabe([0.0, 0.0, 30.0], 11.0, k));
        for a in 0..360 {
            for d in [12.0f32, 20.0, 40.0] {
                let c = [(a as f32).to_radians().sin() * d, 2.0, -(a as f32).to_radians().cos() * d];
                if cabe(c, 11.0, k) {
                    for b in 0..360 {
                        let q = [c[0] + 11.0 * (b as f32).to_radians().sin(), c[2] + 11.0 * (b as f32).to_radians().cos()];
                        assert!(q[1] < -0.5 && (q[0] / -q[1] * k).abs() < 2048.0);
                    }
                }
            }
        }
    }

    #[test]
    fn el_trozo_roto_se_desvanece_y_deja_ver_el_interior() {
        let mut c = Caidas::NUEVAS;
        let ver = |c: &Caidas, r: u64, us: u32| -> Vec<f32> { (0..7).map(|j| trozo(j, 0, r, c, us)).collect() };
        c.paso(0, 5);
        assert_eq!(ver(&c, 0, 5), [1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0]);
        // se rompe el 1, con el reloj a punto de dar la vuelta
        let t = u32::MAX - 100;
        c.paso(2, t);
        assert_eq!(ver(&c, 2, t), [1.0; 7]);
        let m = t.wrapping_add(CAIDA / 2);
        c.paso(2, m);
        assert!((ver(&c, 2, m)[1] - 0.5).abs() < 1e-3);
        c.paso(2, t.wrapping_add(CAIDA));
        // acabado, ya no vuelve aunque el reloj dé vueltas
        for us in [t.wrapping_add(CAIDA), t, m] {
            assert_eq!(ver(&c, 2, us), [1.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0]);
        }
        // el cuerpo se lleva su interior
        c.paso(3, 0);
        c.paso(3, CAIDA);
        assert_eq!(ver(&c, 3, CAIDA), [0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 0.0]);
        // otro combate
        c.paso(0, CAIDA + 1);
        assert_eq!(ver(&c, 0, CAIDA + 1), [1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0]);
    }

    #[test]
    fn sube_y_baja_sin_ir_y_venir() {
        let mut v = Vista::NUEVA;
        assert_eq!(v.paso([0.0, 1.0, 10.0], Vistas::CUATRO, 0), [Some((0, 1.0)), None]);
        v.paso([0.0, 3.8, 10.0], Vistas::CUATRO, 10); // 21 grados: todavía no
        assert_eq!(v.paso([0.0, 3.8, 10.0], Vistas::CUATRO, 20)[1], None);
        assert_eq!(v.paso([0.0, 5.0, 10.0], Vistas::CUATRO, 30)[0], Some((0, 1.0)));
        for i in 0..40 {
            v.paso([0.0, 5.0, 10.0], Vistas::CUATRO, 30 + i * 16_667);
        }
        assert_eq!(v.paso([0.0, 3.8, 10.0], Vistas::CUATRO, 700_000), [Some((4, 1.0)), None]); // bajando, sigue la de arriba
        assert!(v.paso([0.0, 3.0, 10.0], Vistas::CUATRO, 710_000)[0] == Some((4, 1.0)) && v.fundiendo);
        // una sola vista alrededor
        assert_eq!(Vista::NUEVA.paso([9.0, 9.0, 1.0], Vistas::UNA, 0), [Some((4, 1.0)), None]);
    }

    #[test]
    fn el_rectangulo_inclinado_no_se_hunde_ni_cambia_lo_que_se_ve() {
        let ojo = [30.0, 28.0, 40.0];
        let (pie, ancho, alto) = ([1.0, 2.0, 3.0], 12.0, 6.0);
        let q = esquinas(pie, ancho, alto, ojo, true).unwrap();
        assert!(q.iter().all(|p| p[1] >= pie[1] + 0.049));
        // sin acercarlo: el centro del rectángulo cae en el rayo del ojo al centro del objeto
        let c: [f32; 3] = core::array::from_fn(|k| (q[0][k] + q[3][k]) * 0.5 - ojo[k]);
        let e = [pie[0] - ojo[0], pie[1] + alto * 0.5 - ojo[1], pie[2] - ojo[2]];
        let n = |v: [f32; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        let cos = (c[0] * e[0] + c[1] * e[1] + c[2] * e[2]) / (n(c) * n(e));
        assert!(cos > 0.99999, "{cos}");
        let recto = esquinas(pie, ancho, alto, ojo, false).unwrap();
        assert!(recto[0][1] == 2.0 && recto[2][1] == 8.0);
    }

    #[test]
    fn cada_vista_desde_su_lado() {
        for (j, (x, z)) in [(0.0, 9.0), (9.0, 0.0), (0.0, -9.0), (-9.0, 0.0)].into_iter().enumerate() {
            assert_eq!(Vista::NUEVA.paso([x, 0.0, z], Vistas::CUATRO, 5), [Some((j as u8, 1.0)), None]);
        }
    }

    #[test]
    fn el_cambio_es_continuo_y_siempre_hay_una_opaca() {
        let mut v = Vista::NUEVA;
        v.paso([0.0, 0.0, 9.0], Vistas::CUATRO, 0);
        let (mut a0, mut a1) = (1.0f32, 0.0f32);
        for us in (0..=FUNDIDO + 40_000).step_by(16_667) {
            let c = v.paso([9.0, 0.0, 1.0], Vistas::CUATRO, us + 100);
            assert!(c.iter().flatten().any(|x| x.1 == 1.0));
            let op = |j: u8| c.iter().flatten().find(|x| x.0 == j).map_or(0.0, |x| x.1);
            assert!((op(0) - a0).abs() < 0.08 && (op(1) - a1).abs() < 0.08, "salto a los {us} µs");
            (a0, a1) = (op(0), op(1));
        }
        assert_eq!((a0, a1), (0.0, 1.0));
    }

    #[test]
    fn en_la_diagonal_no_va_y_viene() {
        let mut v = Vista::NUEVA;
        v.paso([0.0, 0.0, 9.0], Vistas::CUATRO, 0);
        for i in 0..200u32 {
            let e = if i & 1 == 0 { 0.3 } else { -0.3 };
            assert_eq!(v.paso([6.0 + e, 0.0, 6.0 - e], Vistas::CUATRO, i * 16_667), [Some((0, 1.0)), None]);
        }
    }

    #[test]
    fn al_volver_a_verse_no_funde() {
        let mut v = Vista::NUEVA;
        v.paso([0.0, 0.0, 9.0], Vistas::CUATRO, 0);
        assert_eq!(v.paso([9.0, 0.0, 0.0], Vistas::CUATRO, 400_000), [Some((1, 1.0)), None]);
    }
}
