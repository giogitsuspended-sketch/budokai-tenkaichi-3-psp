//! Pruebas de colisión del juego (punto 3 de `Docs/port/VOLUMENES_GOLPE.md`): caja contra caja (`ColBox_Overlaps`),
//! esfera contra caja orientada (`ColSphere_ContactObb`) y caja orientada contra caja orientada (`ColObb_Overlaps`),
//! más lo que las prepara (`ColObb_Init` / `ColObb_Update`, `ColBounds_OfSphere` / `ColBounds_OfObb`) y las usa
//! (`BtlBodyHit_TestVolumes`, `BtlBodyHit_Test`). Fuente: src/battle/col_a.c, src/battle/col_b.c y
//! src/battle/eft_det_a.c del decomp (Tenkaichi3Decomp-psp-build); disposición y contratos en include/battle/col_a.h
//! y col_b.h.
//!
//! Geometría pura: sin estado, sin azar, sin entrada. Se usa en las unidades y el espacio que se le den (el juego las
//! llama en unidades del juego, -Y arriba). Todavía no está enganchada al combate (punto 4: `paso` sigue con `ALCANCE`).
//!
//! Orden de las operaciones: el del juego, para dar el mismo resultado en coma flotante.
//! - Los productos escalares de `ColObb_Overlaps` son `Vec3_Dot` de la VU0: (x·x' + y·y') + z·z'.
//! - `Mtx_MulVec4` (esquinas de la caja): ((m0·x + m1·y) + m2·z) + m3·w, por componente.
//! - Los de `ColSphere_ContactObb` están escritos en C con el mismo orden.
//! - Todas las comparaciones son `<` / `>` sin tolerancia y las pruebas son cerradas (tocar cuenta); un NaN nunca
//!   separa (las negaciones se conservan tal cual).

pub type V3 = [f32; 3];

/// Caja alineada con los ejes (ColBox / CpBox). Vacía: min = +1e10, max = -1e10 (StgAabb_SetEmpty, 0x230B10).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caja {
    pub min: V3,
    pub max: V3,
}

impl Caja {
    pub const VACIA: Caja = Caja { min: [1e10; 3], max: [-1e10; 3] };

    /// ColBox_AddPoint / ColBox_AddPointKeepW: crece hasta contener el punto.
    pub fn anadir(&mut self, p: V3) {
        for i in 0..3 {
            if p[i] < self.min[i] {
                self.min[i] = p[i];
            }
            if self.max[i] < p[i] {
                self.max[i] = p[i];
            }
        }
    }

    /// BtlObj_UpdateView (battle/btl_obj.c:818): ¿está la cámara dentro de la caja del cuerpo (body->box) con los
    /// semiejes × 2.2? El peleador se dibuja entonces en la tercera pasada como silueta (BTL_OBJ_FLAG_PASS2). Mismo
    /// centro, borde incluido (ColBox_ContainsPoint).
    pub fn camara_dentro(&self, p: V3) -> bool {
        (0..3).all(|i| {
            let c = (self.min[i] + self.max[i]) * 0.5;
            let h = (self.max[i] - self.min[i]) * 0.5 * 2.2;
            !(c + h < p[i]) && !(p[i] < c - h)
        })
    }
}

/// Esfera (CpSphere, ColSphere_Set). El juego guarda también radio², que estas pruebas no leen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Esfera {
    pub pos: V3,
    pub radio: f32,
}

/// Caja orientada (ColObb / CpObb, 0x190 bytes), ya colocada por ColObb_Update.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obb {
    /// Fila 3 de la matriz.
    pub centro: V3,
    /// Semiejes (ColObb_Init).
    pub semi: V3,
    /// Ejes en el mundo: filas 0..2 de la matriz.
    pub ejes: [V3; 3],
    /// Esquinas en el mundo (matriz × esquina local). Esquina n: x negativa con el bit 0 de n, y con el 1, z con el 2.
    pub esquinas: [V3; 8],
}

impl Obb {
    /// ColObb_Init (semiejes y esquinas locales) + ColObb_Update (matriz fila a fila: ejes en 0..2, centro en 3).
    /// El centro que recibe ColObb_Init lo pisa ColObb_Update, así que solo cuenta la fila 3 de `mtx`:
    /// BtlObjHit_BuildVolumes la rellena con el centro del volumen antes de llamarla.
    pub fn nueva(semi: V3, mtx: &[[f32; 4]; 4]) -> Obb {
        let mut esquinas = [[0.0f32; 3]; 8];
        for (n, e) in esquinas.iter_mut().enumerate() {
            let l = [
                if n & 1 != 0 { -semi[0] } else { semi[0] },
                if n & 2 != 0 { -semi[1] } else { semi[1] },
                if n & 4 != 0 { -semi[2] } else { semi[2] },
            ];
            // Mtx_MulVec4 con w = 1
            for j in 0..3 {
                e[j] = ((mtx[0][j] * l[0] + mtx[1][j] * l[1]) + mtx[2][j] * l[2]) + mtx[3][j] * 1.0;
            }
        }
        Obb {
            centro: [mtx[3][0], mtx[3][1], mtx[3][2]],
            semi,
            ejes: [
                [mtx[0][0], mtx[0][1], mtx[0][2]],
                [mtx[1][0], mtx[1][1], mtx[1][2]],
                [mtx[2][0], mtx[2][1], mtx[2][2]],
            ],
            esquinas,
        }
    }
}

/// Contacto de `esfera_contacto_obb`: normal, punto de la superficie de la esfera que mira a la caja y profundidad.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contacto {
    pub normal: V3,
    pub punto: V3,
    pub prof: f32,
}

/// Vec3_Dot (VU0): (x·x' + y·y') + z·z'.
#[inline]
fn dot(a: &V3, b: &V3) -> f32 {
    (a[0] * b[0] + a[1] * b[1]) + a[2] * b[2]
}

#[inline]
fn abs(x: f32) -> f32 {
    if x < 0.0 { -x } else { x }
}

/// ColBox_Overlaps (col_a.c, 0x231148): las cajas se solapan o se tocan.
pub fn caja_solapa(a: &Caja, b: &Caja) -> bool {
    !(a.min[0] > b.max[0])
        && !(a.max[0] < b.min[0])
        && !(a.min[1] > b.max[1])
        && !(a.max[1] < b.min[1])
        && !(a.min[2] > b.max[2])
        && !(a.max[2] < b.min[2])
}

/// ColBounds_OfSphere (col_b.c): caja de la esfera (centro ± radio en los tres ejes).
pub fn caja_de_esfera(s: &Esfera) -> Caja {
    let mut c = Caja::VACIA;
    c.anadir([s.pos[0] + s.radio, s.pos[1] + s.radio, s.pos[2] + s.radio]);
    c.anadir([s.pos[0] - s.radio, s.pos[1] - s.radio, s.pos[2] - s.radio]);
    c
}

/// ColBounds_OfObb (col_b.c): caja de las ocho esquinas.
pub fn caja_de_obb(o: &Obb) -> Caja {
    let mut c = Caja::VACIA;
    for e in &o.esquinas {
        c.anadir(*e);
    }
    c
}

/// ColSphere_ContactObb (col_b.c, 0x236B10): esfera contra caja orientada. `None` si no se tocan.
///
/// Fallos del juego que se conservan (col_b.c, cabecera): frente a una cara z la normal es
/// (eje2.x, eje2.x, eje2.x) × signo(z), y frente a una cara y (eje1.x, eje1.x, eje1.x) × signo(z): componentes
/// equivocadas y, en la y, el signo equivocado. Solo la cara x está bien. Para saber si toca da igual (el combate
/// solo mira el sí / no, BtlBodyHit_TestVolumes), pero la normal y el punto salen como en el juego.
pub fn esfera_contacto_obb(s: &Esfera, o: &Obb) -> Option<Contacto> {
    let d = [s.pos[0] - o.centro[0], s.pos[1] - o.centro[1], s.pos[2] - o.centro[2]];
    let loc = [
        d[0] * o.ejes[0][0] + d[1] * o.ejes[0][1] + d[2] * o.ejes[0][2],
        d[0] * o.ejes[1][0] + d[1] * o.ejes[1][1] + d[2] * o.ejes[1][2],
        d[0] * o.ejes[2][0] + d[1] * o.ejes[2][1] + d[2] * o.ejes[2][2],
    ];
    let (mut sx, mut sy, mut sz) = (1.0f32, 1.0f32, 1.0f32);
    let mut p = loc;
    if p[0] < 0.0 {
        p[0] = -p[0];
        sx = -1.0;
    }
    if p[1] < 0.0 {
        p[1] = -p[1];
        sy = -1.0;
    }
    if p[2] < 0.0 {
        p[2] = -p[2];
        sz = -1.0;
    }
    p[0] -= o.semi[0];
    p[1] -= o.semi[1];
    p[2] -= o.semi[2];
    let r = s.radio;
    if p[0] > r || p[1] > r || p[2] > r {
        return None;
    }
    let contacto = |n: V3, prof: f32| Contacto {
        normal: n,
        punto: [s.pos[0] - n[0] * r, s.pos[1] - n[1] * r, s.pos[2] - n[2] * r],
        prof,
    };
    let e = &o.ejes;
    if p[0] < 0.0 {
        if p[1] < 0.0 {
            // cara z (fallo del juego: eje2.x en las tres)
            let v = e[2][0] * sz;
            return Some(contacto([v, v, v], r - p[2]));
        } else if p[2] < 0.0 {
            // cara y (fallo del juego: eje1.x en las tres, con el signo de z)
            let v = e[1][0] * sz;
            return Some(contacto([v, v, v], r - p[1]));
        } else {
            // arista paralela a x
            let dd = p[1] * p[1] + p[2] * p[2];
            if dd <= r * r {
                let dist = crate::sqrt(dd);
                let l = [0.0f32, sy * p[1] / dist, sz * p[2] / dist];
                let n = [
                    e[0][0] * l[0] + l[1] * e[1][0] + l[2] * e[2][0],
                    e[0][1] * l[0] + l[1] * e[1][1] + l[2] * e[2][1],
                    e[0][2] * l[0] + l[1] * e[1][2] + l[2] * e[2][2],
                ];
                return Some(contacto(n, r - dist));
            }
        }
    } else if p[1] < 0.0 {
        if p[2] < 0.0 {
            // cara x
            return Some(contacto([e[0][0] * sx, e[0][1] * sx, e[0][2] * sx], r - p[0]));
        } else {
            // arista paralela a y
            let dd = p[0] * p[0] + p[2] * p[2];
            if dd <= r * r {
                let dist = crate::sqrt(dd);
                let l = [sx * p[0] / dist, 0.0f32, sz * p[2] / dist];
                let n = [
                    l[0] * e[0][0] + e[1][0] * l[1] + l[2] * e[2][0],
                    l[0] * e[0][1] + e[1][1] * l[1] + l[2] * e[2][1],
                    l[0] * e[0][2] + e[1][2] * l[1] + l[2] * e[2][2],
                ];
                return Some(contacto(n, r - dist));
            }
        }
    } else if p[2] < 0.0 {
        // arista paralela a z
        let dd = p[0] * p[0] + p[1] * p[1];
        if dd <= r * r {
            let dist = crate::sqrt(dd);
            let l = [sx * p[0] / dist, sy * p[1] / dist, 0.0f32];
            let n = [
                l[0] * e[0][0] + l[1] * e[1][0] + e[2][0] * l[2],
                l[0] * e[0][1] + l[1] * e[1][1] + e[2][1] * l[2],
                l[0] * e[0][2] + l[1] * e[1][2] + e[2][2] * l[2],
            ];
            return Some(contacto(n, r - dist));
        }
    } else {
        // esquina
        let dd = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
        if dd <= r * r {
            let dist = crate::sqrt(dd);
            let l = [sx * p[0] / dist, sy * p[1] / dist, sz * p[2] / dist];
            let n = [
                l[0] * e[0][0] + l[1] * e[1][0] + l[2] * e[2][0],
                l[0] * e[0][1] + l[1] * e[1][1] + l[2] * e[2][1],
                l[0] * e[0][2] + l[1] * e[1][2] + l[2] * e[2][2],
            ];
            return Some(contacto(n, r - dist));
        }
    }
    None
}

/// ColObb_Overlaps (col_a.c, 0x231930): las cajas orientadas se solapan o se tocan. Los quince ejes separadores en el
/// orden del juego (los tres de `a`, los tres de `b` y los nueve productos cruzados), sin tolerancia.
pub fn obb_solapa(a: &Obb, b: &Obb) -> bool {
    let ha = a.semi;
    let hb = b.semi;
    // Vec4_Sub(diff, a.center, b.center)
    let diff = [a.centro[0] - b.centro[0], a.centro[1] - b.centro[1], a.centro[2] - b.centro[2]];
    let mut r = [[0.0f32; 3]; 3];
    let mut ar = [[0.0f32; 3]; 3];
    let mut d = [0.0f32; 3];
    // ejes de a, calculando la fila de R de cada uno justo antes (como el juego)
    for i in 0..3 {
        for j in 0..3 {
            r[i][j] = dot(&a.ejes[i], &b.ejes[j]);
        }
        d[i] = dot(&a.ejes[i], &diff);
        for j in 0..3 {
            ar[i][j] = abs(r[i][j]);
        }
        let t = abs(d[i]);
        let rb = hb[0] * ar[i][0] + hb[1] * ar[i][1] + hb[2] * ar[i][2];
        if t > ha[i] + rb {
            return false;
        }
    }
    // ejes de b
    for j in 0..3 {
        let t = abs(dot(&b.ejes[j], &diff));
        let ra = ha[0] * ar[0][j] + ha[1] * ar[1][j] + ha[2] * ar[2][j];
        if t > ra + hb[j] {
            return false;
        }
    }
    // a0 × b0..b2
    let cruz: [(f32, f32, f32); 9] = [
        (
            abs(d[2] * r[1][0] - d[1] * r[2][0]),
            ha[1] * ar[2][0] + ha[2] * ar[1][0],
            hb[1] * ar[0][2] + hb[2] * ar[0][1],
        ),
        (
            abs(d[2] * r[1][1] - d[1] * r[2][1]),
            ha[1] * ar[2][1] + ha[2] * ar[1][1],
            hb[0] * ar[0][2] + hb[2] * ar[0][0],
        ),
        (
            abs(d[2] * r[1][2] - d[1] * r[2][2]),
            ha[1] * ar[2][2] + ha[2] * ar[1][2],
            hb[0] * ar[0][1] + hb[1] * ar[0][0],
        ),
        // a1 × b0..b2
        (
            abs(d[0] * r[2][0] - d[2] * r[0][0]),
            ha[0] * ar[2][0] + ha[2] * ar[0][0],
            hb[1] * ar[1][2] + hb[2] * ar[1][1],
        ),
        (
            abs(d[0] * r[2][1] - d[2] * r[0][1]),
            ha[0] * ar[2][1] + ha[2] * ar[0][1],
            hb[0] * ar[1][2] + hb[2] * ar[1][0],
        ),
        (
            abs(d[0] * r[2][2] - d[2] * r[0][2]),
            ha[0] * ar[2][2] + ha[2] * ar[0][2],
            hb[0] * ar[1][1] + hb[1] * ar[1][0],
        ),
        // a2 × b0..b2
        (
            abs(d[1] * r[0][0] - d[0] * r[1][0]),
            ha[0] * ar[1][0] + ha[1] * ar[0][0],
            hb[1] * ar[2][2] + hb[2] * ar[2][1],
        ),
        (
            abs(d[1] * r[0][1] - d[0] * r[1][1]),
            ha[0] * ar[1][1] + ha[1] * ar[0][1],
            hb[0] * ar[2][2] + hb[2] * ar[2][0],
        ),
        (
            abs(d[1] * r[0][2] - d[0] * r[1][2]),
            ha[0] * ar[1][2] + ha[1] * ar[0][2],
            hb[0] * ar[2][1] + hb[1] * ar[2][0],
        ),
    ];
    for (t, ra, rb) in cruz {
        if t > ra + rb {
            return false;
        }
    }
    true
}

/// BtlBodyHit_TestVolumes (eft_det_a.c): algún volumen de ataque toca alguna parte del cuerpo. Primero todas las
/// esferas contra todas las partes, luego todas las cajas (el juego recorre las partes hasta la que lleva el flag 1:
/// aquí, el slice entero).
pub fn volumenes_tocan(esferas: &[Esfera], cajas: &[Obb], partes: &[Obb]) -> bool {
    esferas.iter().any(|s| partes.iter().any(|p| esfera_contacto_obb(s, p).is_some()))
        || cajas.iter().any(|c| partes.iter().any(|p| obb_solapa(c, p)))
}

/// BtlBodyHit_Test (eft_det_a.c) sin las flags: la caja de los ataques (`caja_ataques`, la suma de `caja_de_esfera` /
/// `caja_de_obb` de cada volumen, BtlObjHit_BuildVolumes) contra la del cuerpo del defensor y, si se solapan, los
/// volúmenes contra las partes. El juego, si toca, marca `hitFlags |= 1 << (0x18 + defensor)` en el atacante y
/// `1 << (0x1C + atacante)` en el defensor (work + 0x18020): eso lo hará el combate.
pub fn golpe_toca(caja_ataques: &Caja, esferas: &[Esfera], cajas: &[Obb], caja_cuerpo: &Caja, partes: &[Obb]) -> bool {
    caja_solapa(caja_ataques, caja_cuerpo) && volumenes_tocan(esferas, cajas, partes)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const ID: [[f32; 4]; 4] = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

    #[test]
    fn camara_cerca_con_la_caja_ampliada() {
        // caja de 2 x 4 x 2 centrada en (0, 2, 0): semiejes 1, 2, 1 -> × 2.2 = 2.2, 4.4, 2.2
        let c = Caja { min: [-1.0, 0.0, -1.0], max: [1.0, 4.0, 1.0] };
        assert!(c.camara_dentro([0.0, 2.0, 0.0]));
        assert!(c.camara_dentro([2.1, 2.0, 0.0]));
        assert!(c.camara_dentro([2.2, 2.0, 0.0])); // el borde cuenta (ColBox_ContainsPoint)
        assert!(!c.camara_dentro([2.3, 2.0, 0.0]));
        assert!(c.camara_dentro([0.0, 6.3, 0.0]));
        assert!(!c.camara_dentro([0.0, -2.5, 0.0]));
        assert!(!Caja::VACIA.camara_dentro([0.0; 3]));
    }

    fn mtx(ejes: [V3; 3], c: V3) -> [[f32; 4]; 4] {
        [
            [ejes[0][0], ejes[0][1], ejes[0][2], 0.0],
            [ejes[1][0], ejes[1][1], ejes[1][2], 0.0],
            [ejes[2][0], ejes[2][1], ejes[2][2], 0.0],
            [c[0], c[1], c[2], 1.0],
        ]
    }

    /// Giro de `ang` radianes alrededor de y (filas = ejes).
    fn giro_y(ang: f32, c: V3) -> [[f32; 4]; 4] {
        let (s, co) = (ang.sin(), ang.cos());
        mtx([[co, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, co]], c)
    }

    fn caja(min: V3, max: V3) -> Caja {
        Caja { min, max }
    }

    #[test]
    fn cajas() {
        let a = caja([0.0; 3], [1.0; 3]);
        assert!(caja_solapa(&a, &caja([0.5; 3], [2.0; 3])));
        // tocar cuenta
        assert!(caja_solapa(&a, &caja([1.0, 0.0, 0.0], [2.0, 1.0, 1.0])));
        // separadas en cada eje
        assert!(!caja_solapa(&a, &caja([1.01, 0.0, 0.0], [2.0, 1.0, 1.0])));
        assert!(!caja_solapa(&a, &caja([0.0, -2.0, 0.0], [1.0, -0.01, 1.0])));
        assert!(!caja_solapa(&a, &caja([0.0, 0.0, 1.5], [1.0, 1.0, 2.0])));
        // la vacía no toca nada; un NaN no separa
        assert!(!caja_solapa(&a, &Caja::VACIA));
        assert!(caja_solapa(&a, &caja([f32::NAN; 3], [f32::NAN; 3])));
    }

    #[test]
    fn cajas_de_volumenes() {
        let s = Esfera { pos: [1.0, 2.0, 3.0], radio: 0.5 };
        assert_eq!(caja_de_esfera(&s), caja([0.5, 1.5, 2.5], [1.5, 2.5, 3.5]));
        let o = Obb::nueva([1.0, 2.0, 3.0], &mtx([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], [10.0, 0.0, 0.0]));
        assert_eq!(caja_de_obb(&o), caja([9.0, -2.0, -3.0], [11.0, 2.0, 3.0]));
        // esquina 5 = bits 0 y 2: x y z negativas
        assert_eq!(o.esquinas[5], [9.0, 2.0, -3.0]);
        // girada 90° en y: los semiejes x / z se cambian
        let g = Obb::nueva([1.0, 2.0, 3.0], &giro_y(core::f32::consts::FRAC_PI_2, [0.0; 3]));
        let c = caja_de_obb(&g);
        assert!((c.max[0] - 3.0).abs() < 1e-5 && (c.max[2] - 1.0).abs() < 1e-5);
    }

    #[test]
    fn esfera_y_caja() {
        let o = Obb::nueva([1.0, 1.0, 1.0], &ID);
        // lejos
        assert!(esfera_contacto_obb(&Esfera { pos: [3.0, 0.0, 0.0], radio: 0.5 }, &o).is_none());
        // frente a la cara x: la única con la normal bien
        let c = esfera_contacto_obb(&Esfera { pos: [-1.25, 0.0, 0.0], radio: 0.5 }, &o).unwrap();
        assert_eq!(c.normal, [-1.0, 0.0, 0.0]);
        assert_eq!(c.punto, [-0.75, 0.0, 0.0]);
        assert_eq!(c.prof, 0.25);
        // frente a la cara z: (eje2.x, eje2.x, eje2.x) × signo(z) = 0 con la identidad (fallo del juego)
        let c = esfera_contacto_obb(&Esfera { pos: [0.0, 0.0, 1.25], radio: 0.5 }, &o).unwrap();
        assert_eq!(c.normal, [0.0, 0.0, 0.0]);
        assert_eq!(c.prof, 0.25);
        // frente a la cara y: eje1.x con el signo de z (fallo del juego)
        let c = esfera_contacto_obb(&Esfera { pos: [0.0, 1.25, 0.0], radio: 0.5 }, &o).unwrap();
        assert_eq!(c.normal, [0.0, 0.0, 0.0]);
        assert_eq!(c.prof, 0.25);
        // arista y esquina: dentro del cubo de lado r pero fuera de la esfera -> no toca
        assert!(esfera_contacto_obb(&Esfera { pos: [1.4, 1.4, 0.0], radio: 0.5 }, &o).is_none());
        assert!(esfera_contacto_obb(&Esfera { pos: [1.3, 1.3, 1.3], radio: 0.5 }, &o).is_none());
        let c = esfera_contacto_obb(&Esfera { pos: [1.3, 1.4, 0.0], radio: 0.5 }, &o).unwrap();
        assert!((c.normal[0] - 0.6).abs() < 1e-5 && (c.normal[1] - 0.8).abs() < 1e-5 && c.normal[2] == 0.0);
        assert!(c.prof.abs() < 1e-5);
        let c = esfera_contacto_obb(&Esfera { pos: [-1.2, -1.2, -1.2], radio: 0.5 }, &o).unwrap();
        assert!(c.normal.iter().all(|n| (n + 0.57735).abs() < 1e-4));
        // caja girada 45° en y: la esquina en x llega a √2
        let g = Obb::nueva([1.0, 1.0, 1.0], &giro_y(core::f32::consts::FRAC_PI_4, [0.0; 3]));
        assert!(esfera_contacto_obb(&Esfera { pos: [1.8, 0.0, 0.0], radio: 0.5 }, &g).is_some());
        assert!(esfera_contacto_obb(&Esfera { pos: [2.0, 0.0, 0.0], radio: 0.5 }, &g).is_none());
    }

    #[test]
    fn cajas_orientadas() {
        let a = Obb::nueva([1.0, 1.0, 1.0], &ID);
        let cerca = Obb::nueva([1.0, 1.0, 1.0], &mtx(ID3, [1.9, 0.0, 0.0]));
        let toca = Obb::nueva([1.0, 1.0, 1.0], &mtx(ID3, [2.0, 0.0, 0.0]));
        let lejos = Obb::nueva([1.0, 1.0, 1.0], &mtx(ID3, [2.1, 0.0, 0.0]));
        assert!(obb_solapa(&a, &cerca) && obb_solapa(&a, &toca) && !obb_solapa(&a, &lejos));
        // girada 45° en y: llega a 1 + √2 ≈ 2.414 en x
        let g = |x: f32| Obb::nueva([1.0, 1.0, 1.0], &giro_y(core::f32::consts::FRAC_PI_4, [x, 0.0, 0.0]));
        assert!(obb_solapa(&a, &g(2.3)) && !obb_solapa(&a, &g(2.5)));
        assert_eq!(obb_solapa(&a, &g(2.3)), obb_solapa(&g(2.3), &a));
        // dos barras finas que se cruzan en planta: separadas en y, o tocándose
        let b1 = Obb::nueva([2.0, 0.1, 0.1], &giro_y(core::f32::consts::FRAC_PI_4, [0.0, 0.0, 0.0]));
        let b2 = Obb::nueva([2.0, 0.1, 0.1], &giro_y(-core::f32::consts::FRAC_PI_4, [0.0, 0.3, 0.0]));
        assert!(!obb_solapa(&b1, &b2));
        let b3 = Obb::nueva([2.0, 0.1, 0.1], &giro_y(-core::f32::consts::FRAC_PI_4, [0.0, 0.15, 0.0]));
        assert!(obb_solapa(&b1, &b3));
    }

    const ID3: [V3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

    #[test]
    fn cuerpo() {
        let partes = [
            Obb::nueva([0.5, 1.0, 0.5], &mtx(ID3, [0.0, 0.0, 0.0])),
            Obb::nueva([0.5, 0.5, 0.5], &mtx(ID3, [0.0, -2.0, 0.0])),
        ];
        let mut cc = Caja::VACIA;
        for p in &partes {
            let b = caja_de_obb(p);
            cc.anadir(b.min);
            cc.anadir(b.max);
        }
        let puño = Esfera { pos: [0.0, -2.0, 0.8], radio: 0.4 };
        let ca = caja_de_esfera(&puño);
        assert!(golpe_toca(&ca, &[puño], &[], &cc, &partes));
        let fallo = Esfera { pos: [0.0, -2.0, 1.0], radio: 0.4 };
        assert!(!golpe_toca(&caja_de_esfera(&fallo), &[fallo], &[], &cc, &partes));
        let patada = Obb::nueva([0.2, 0.2, 0.5], &mtx(ID3, [0.0, 0.5, 0.9]));
        assert!(golpe_toca(&caja_de_obb(&patada), &[], &[patada], &cc, &partes));
        // sin la caja de los ataques solapando, ni se mira el resto
        assert!(!golpe_toca(&Caja::VACIA, &[puño], &[], &cc, &partes));
    }
}

#[cfg(test)]
mod pruebas_camara {
    use super::*;

    /// La caja de unas cajas orientadas sale igual del centro y los ejes que de las ocho esquinas (contacto::camara_dentro).
    #[test]
    fn la_caja_por_los_ejes_es_la_de_las_esquinas() {
        let mut s = 3u32;
        let mut a = |k: f32| {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((s >> 8) as f32 / 8_388_608.0 - 1.0) * k
        };
        for _ in 0..3000 {
            let q = [a(1.0), a(1.0), a(1.0), a(1.0)];
            let l = q.iter().map(|x| x * x).sum::<f32>().sqrt().max(0.01);
            let [x, y, z, w] = q.map(|x| x / l);
            let m = [[1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z), 2.0 * (x * z - w * y), 0.0],
                [2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + w * x), 0.0],
                [2.0 * (x * z + w * y), 2.0 * (y * z - w * x), 1.0 - 2.0 * (x * x + y * y), 0.0], [a(300.0), a(300.0), a(300.0), 1.0]];
            let semi = [a(9.0), a(9.0), a(9.0)];
            let mut c = Caja::VACIA;
            Obb::nueva(semi, &m).esquinas.iter().for_each(|e| c.anadir(*e));
            for i in 0..3 {
                let h: f32 = (0..3).map(|e| m[e][i].abs() * semi[e].abs()).sum();
                assert!((c.min[i] - (m[3][i] - h)).abs() < 1e-3 && (c.max[i] - (m[3][i] + h)).abs() < 1e-3);
            }
        }
    }
}
