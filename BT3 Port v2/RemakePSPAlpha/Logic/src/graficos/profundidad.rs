//! El plano cercano de la cámara, lo más lejos que se puede en cada cuadro. No es del juego.
//!
//! La profundidad del GE tiene 16 bits y se reparte según 1 / distancia: a `d` metros, dos superficies a menos de d² / (cerca · 65535)
//! se confunden. Con el plano fijo a 0,2 m son 3 m a 200 m de distancia, y las paredes, tejados y sombras lejanas parpadeaban en la PSP real
//! (vídeo del usuario del 2026-12-25, City Ruins). El doble de plano cercano es el doble de precisión, sin coste para el GE.
//!
//! Mientras se dibuja se apunta la menor profundidad de lo que cae en pantalla (`mira`, `mira_triangulo`): los triángulos del escenario
//! que pasan por la CPU, los lotes que van enteros, los peleadores y los trazos largos de los efectos (`ptcl::acerca_el_plano`). El cuadro siguiente la usa con margen; si la cámara salta o gira
//! mucho, vuelve a `MINIMO`. Escrito por Claude, petición del usuario.

pub const MINIMO: f32 = 0.2;
/// En la pelea: los efectos pequeños (polvo, chispas) no se apuntan, y con más se cortarían los que pasan junto a la cámara.
pub const TOPE_PELEA: f32 = 1.0;
/// En las vistas del escenario y las poses.
pub const TOPE_VISTA: f32 = 3.0;
/// A saltos, para que el plano no cambie en cada cuadro.
const ESCALONES: [f32; 9] = [MINIMO, 0.3, 0.45, 0.7, TOPE_PELEA, 1.4, 1.9, 2.4, TOPE_VISTA];
/// Cuadros seguidos con sitio de sobra antes de alejarlo.
const ESPERA: u8 = 12;
const TRAS_CORTE: u8 = 2;

pub struct Plano {
    menor: f32,
    ojo: [f32; 3],
    frente: [f32; 3],
    escalon: usize,
    libres: u8,
}

impl Plano {
    pub const fn nuevo() -> Plano {
        Plano { menor: 0.0, ojo: [f32::MAX; 3], frente: [0.0; 3], escalon: 0, libres: 0 }
    }
    /// Algo a la vista con su punto más cercano a la profundidad `w`.
    pub fn mira(&mut self, w: f32) {
        self.menor = self.menor.min(w);
    }
    /// El plano de este cuadro, con lo apuntado en el anterior. `frente`: hacia dónde mira la cámara, de largo 1.
    pub fn paso(&mut self, ojo: [f32; 3], frente: [f32; 3], tope: f32) -> f32 {
        let d = [0, 1, 2].map(|i| ojo[i] - self.ojo[i]);
        let anda = crate::sqrt(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]);
        let gira = 1.0 - (0..3).map(|i| frente[i] * self.frente[i]).sum::<f32>();
        // un plano, o más de unos 8 grados de giro: puede haber entrado cualquier cosa
        let salta = !(anda < 2.0 && gira < 0.01);
        let cabe = if !salta { (self.menor * 0.7 - anda).min(tope) } else { MINIMO };
        (self.menor, self.ojo, self.frente) = (f32::MAX, ojo, frente);
        let e = ESCALONES.iter().rposition(|&x| x <= cabe).unwrap_or(0);
        if e <= self.escalon {
            (self.escalon, self.libres) = (e, 0);
        } else {
            self.libres += 1;
            if self.libres >= ESPERA {
                (self.escalon, self.libres) = (e, 0);
            }
        }
        if salta {
            self.libres = ESPERA - TRAS_CORTE; // tras un corte, lo del cuadro siguiente ya es de esta vista
        }
        ESCALONES[self.escalon]
    }
}

/// La profundidad de 16 bits (65535 en el plano cercano `n`, 0 en el lejano `f`) de lo que está a `d` metros.
pub fn de_16_bits(n: f32, f: f32, d: f32) -> f32 {
    65535.0 * n * (f - d) / (d * (f - n))
}

/// La menor profundidad de la parte del triángulo (en la vista, la cámara mira hacia -z) que cae en pantalla: `fx`, `fy` = foco. None si
/// ninguna.
pub fn en_pantalla(t: [[f32; 3]; 3], fx: f32, fy: f32) -> Option<f32> {
    let dist = |p: usize, v: &[f32; 3]| {
        let w = -v[2];
        match p {
            0 => w - 0.05,
            1 => w - v[0] * fx,
            2 => w + v[0] * fx,
            3 => w - v[1] * fy,
            _ => w + v[1] * fy,
        }
    };
    let (mut a, mut n) = ([[0.0f32; 3]; 9], 3);
    a[..3].copy_from_slice(&t);
    for p in 0..5 {
        // entero dentro de este plano: no lo cambia
        if a[..n].iter().all(|v| dist(p, v) >= 0.0) {
            continue;
        }
        let (mut b, mut m) = ([[0.0f32; 3]; 9], 0);
        for i in 0..n {
            let (s, e) = (a[i], a[if i + 1 == n { 0 } else { i + 1 }]);
            let (ds, de) = (dist(p, &s), dist(p, &e));
            if ds >= 0.0 && m < 9 {
                b[m] = s;
                m += 1;
            }
            if (ds >= 0.0) != (de >= 0.0) && m < 9 {
                let k = ds / (ds - de);
                b[m] = [0, 1, 2].map(|j| s[j] + (e[j] - s[j]) * k);
                m += 1;
            }
        }
        if m < 3 {
            return None;
        }
        (a, n) = (b, m);
    }
    a[..n].iter().map(|v| -v[2]).reduce(f32::min)
}

static mut PLANO: Plano = Plano::nuevo();
static mut CERCA: f32 = MINIMO;

pub fn mira(w: f32) {
    unsafe { (*(&raw mut PLANO)).mira(w) }
}

/// ¿Puede algo cuyo punto más cercano está a la profundidad `w` acercar lo apuntado? Con el margen, lo que queda a más de 5 m no baja del tope.
pub fn puede_acercar(w: f32) -> bool {
    w < 5.0 && w < unsafe { (*(&raw const PLANO)).menor }
}

/// Un triángulo del escenario, en la vista. Solo se recorta si puede cambiar algo: lo que se vea de él no está más cerca que su vértice más cercano,
/// y casi siempre ya se ha apuntado algo más cercano.
pub fn mira_triangulo(t: [[f32; 3]; 3], fx: f32, fy: f32) {
    if puede_acercar((-t[0][2]).min(-t[1][2]).min(-t[2][2])) {
        if let Some(w) = en_pantalla(t, fx, fy) {
            mira(w);
        }
    }
}

/// Un lote del escenario que va entero al GE: su esfera, en la vista. La esquina de la pantalla está a 46 grados del eje.
pub fn mira_esfera(c: [f32; 3], r: f32) {
    let (d2, l) = (c[0] * c[0] + c[1] * c[1] + c[2] * c[2], r + 7.0);
    if d2 < l * l {
        mira((crate::sqrt(d2) - r) * 0.69);
    }
}

/// De los tantos `e` por los que encoger algo pegado a otra superficie, el menor que se nota a la profundidad `w`: tres pasos de los
/// 65535 del GE. El último si no basta ninguno.
pub fn separa(w: f32, e: &[f32]) -> usize {
    let hace_falta = 3.0 * w / (unsafe { CERCA } * 65535.0);
    e.iter().position(|x| 1.0 - x >= hace_falta).unwrap_or(e.len() - 1)
}

/// Al empezar el cuadro: el plano que toca.
pub fn paso(ojo: [f32; 3], frente: [f32; 3], tope: f32) -> f32 {
    unsafe {
        CERCA = (*(&raw mut PLANO)).paso(ojo, frente, tope);
        CERCA
    }
}

/// Otra cámara (el visor): el de siempre.
pub fn fijo() -> f32 {
    unsafe { CERCA = MINIMO };
    MINIMO
}

/// Una cámara a ras de suelo: más cerca que `MINIMO`, para no cortar el suelo de delante.
pub fn rasante() -> f32 {
    unsafe { CERCA = 0.05 };
    0.05
}

/// Donde recorta la CPU: algo más allá del plano, para que las piezas no caigan detrás por redondeo.
#[inline]
pub fn recorte() -> f32 {
    unsafe { CERCA * 1.25 }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// sceGumPerspective y sceGuDepthRange(65535, 0): el desenfoque de lo lejano (lejania_ge.rs) corta a los metros que dice.
    #[test]
    fn los_16_bits_son_los_de_la_proyeccion() {
        let f = 2000.0f32;
        for n in ESCALONES {
            assert!((de_16_bits(n, f, n) - 65535.0).abs() < 1.0 && de_16_bits(n, f, f) == 0.0);
            for d in [35.0f32, 80.0, 300.0] {
                let ndc = (f + n) / (f - n) - 2.0 * f * n / ((f - n) * d);
                assert!((de_16_bits(n, f, d) - 32767.5 * (1.0 - ndc)).abs() < 1.0, "{n} {d}");
            }
        }
    }

    const F: [f32; 3] = [0.0, 0.0, -1.0];

    #[test]
    fn se_aleja_con_espera_y_se_acerca_al_momento() {
        let mut p = Plano::nuevo();
        // recién cortado, enseguida
        assert_eq!(p.paso([0.0; 3], F, TOPE_VISTA), MINIMO);
        for _ in 0..TRAS_CORTE {
            p.mira(50.0);
            p.paso([0.0; 3], F, TOPE_VISTA);
        }
        p.mira(0.1);
        assert_eq!(p.paso([0.0; 3], F, TOPE_VISTA), MINIMO);
        for _ in 0..ESPERA as usize - 1 {
            p.mira(50.0);
            assert_eq!(p.paso([0.0; 3], F, TOPE_VISTA), MINIMO);
        }
        p.mira(50.0);
        assert_eq!(p.paso([0.0; 3], F, TOPE_VISTA), TOPE_VISTA);
        // en la pelea, su tope
        p.mira(50.0);
        assert_eq!(p.paso([0.0; 3], F, TOPE_PELEA), TOPE_PELEA);
        // algo a 1 m: el plano queda delante de él
        p.mira(1.0);
        let c = p.paso([0.0; 3], F, TOPE_VISTA);
        assert!(c <= 0.7 && c > MINIMO);
    }

    #[test]
    fn las_sombras_se_separan_mas_de_lejos() {
        const E: [f32; 4] = [0.997, 0.994, 0.99, 0.985];
        fijo();
        assert_eq!(separa(10.0, &E), 0);
        assert_eq!(separa(20.0, &E), 1);
        assert_eq!(separa(500.0, &E), 3);
    }

    /// Saltarse los que no pueden acercarla deja apuntada la misma profundidad.
    #[test]
    fn saltarse_triangulos_no_cambia_lo_apuntado() {
        let mut s = 5u32;
        let mut azar = |a: f32| {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((s >> 8) as f32 / 8_388_608.0 - 1.0) * a
        };
        for _ in 0..300 {
            let mut todo = f32::MAX;
            unsafe { (*(&raw mut PLANO)).menor = f32::MAX };
            for _ in 0..40 {
                let c = [azar(6.0), azar(4.0), azar(7.0) - 4.0];
                let t = [0, 1, 2].map(|_| c.map(|x| x + azar(3.0)));
                if t.iter().any(|v| -v[2] < 5.0) {
                    todo = en_pantalla(t, 1.0805, 1.921).map_or(todo, |w| todo.min(w));
                }
                mira_triangulo(t, 1.0805, 1.921);
            }
            let m = unsafe { (*(&raw const PLANO)).menor };
            assert!((m - todo).abs() <= todo.abs() * 1e-6, "{m} {todo}");
        }
    }

    #[test]
    fn un_salto_o_un_giro_vuelven_al_minimo() {
        for (ojo, f) in [([10.0, 0.0, 0.0], F), ([0.0; 3], [1.0, 0.0, 0.0])] {
            let mut p = Plano::nuevo();
            for _ in 0..30 {
                p.mira(50.0);
                p.paso([0.0; 3], F, TOPE_VISTA);
            }
            p.mira(50.0);
            assert_eq!(p.paso(ojo, f, TOPE_VISTA), MINIMO);
        }
    }

    #[test]
    fn el_suelo_bajo_la_camara_cuenta_por_lo_que_se_ve() {
        // un suelo enorme 1 m por debajo de una cámara horizontal: se ve desde 1 / tan(27,5 grados)
        let t = [[-500.0, -1.0, 500.0], [500.0, -1.0, 500.0], [0.0, -1.0, -900.0]];
        let w = en_pantalla(t, 1.0805, 1.921).unwrap();
        assert!((w - 1.921).abs() < 0.01, "{w}");
        // detrás de la cámara o fuera por un lado, nada
        assert_eq!(en_pantalla([[0.0, 0.0, 5.0], [1.0, 0.0, 5.0], [0.0, 1.0, 5.0]], 1.0805, 1.921), None);
        assert_eq!(en_pantalla([[9.0, 0.0, -1.0], [10.0, 0.0, -1.0], [9.0, 1.0, -1.0]], 1.0805, 1.921), None);
    }
}
