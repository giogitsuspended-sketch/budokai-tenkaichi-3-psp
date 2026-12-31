//! Sombra de los peleadores en el suelo (Errores actuales/1.png, "Sombra").
//!
//! En el juego (sys/gfxm_e_b.c, ObjShadow_*): el modelo se dibuja visto desde arriba en una página de 256 x 256
//! (ObjShadow_BeginRender / ObjShadow_LoadProg: aplastado sobre el plano del suelo a lo largo del vector medio de la
//! luz, ObjShadow_MakePlaneMtx) y esa imagen se proyecta sobre los triángulos del escenario que miran hacia arriba bajo
//! el peleador (StgShadow_Collect, ObjShadow_Draw). El color es el de la luz del escenario (BtlObjLight_GetColor:
//! bytes 8..11 de la lista de colores de StgDataA +0x7C) con el alfa por la fuerza según la altura
//! (StgShadow_CalcAlpha); la mezcla ALPHA 0x44 da suelo × (1 - a) + color × a. Por la página, cada píxel se oscurece
//! una sola vez aunque el modelo se solape.
//!
//! En la PSP, lo mismo con una página de 128 x 128: la silueta del modelo aplastado vista desde arriba queda en el alfa
//! de la página, y la página se proyecta en vertical sobre los triángulos del suelo (`colision::triangulos_sombra`, la
//! malla de colisión es la del terreno dibujado), cortados al cuadrado de la página. Sin colisiones, sobre un plano.
//! El stencil marca los píxeles oscurecidos hasta que están las sombras de los dos peleadores: donde se cruzan no se
//! suman, queda la más oscura (el juego sí las suma; pedido del usuario del 16-12-2026).

/// Luz del escenario 0 tal como la guarda el archivo (PZS3US1.AFS id 0x171, StgDataA +0x1C, segundo vector, el de
/// BtlStage_GetLightVecB). El archivo tiene y y z cambiadas de signo respecto al juego (BtlStage_BindData las cambia
/// al cargar), así que es ya la dirección en el mundo del port.
pub const LUZ_E00: [f32; 3] = [-0.286_964_48, 0.094_386_96, -0.953_279_85];

/// Color de la sombra del escenario 0 (bytes 8..11 de StgDataA +0x7C: R, G, B, A con 0x80 = 1).
pub const COLOR_E00: [u8; 4] = [0, 0, 32, 32];

/// Lado de la página de la silueta en píxeles (la página A del brillo del sol, libre mientras se dibujan los peleadores).
pub const LADO: i32 = 128;
/// Píxeles vacíos en cada borde de la página: fuera del cuadrado cortado no se lee nada.
const BORDE: f32 = 2.0;

/// Hacia dónde cae la sombra en cada escenario (grados, de x a z del port) y su largo (cm por metro de alto): lo que da `medio` con la luz de cada
/// archivo (AFS 0x171 + N, StgDataA +0x1C, segundo vector). En los que tienen sombras propias del port (5, 9, 29 y 30) es el rumbo y el largo de
/// esas, medidos en las del juego (Scripts/extraccion/export_psp_sombras.py, LUCES): así las del peleador caen paralelas a ellas.
const CAIDA: [(i16, u8); 35] = [
    (73, 59), (5, 58), (45, 50), (43, 51), (21, 51), (-17, 68), (27, 61), (-118, 45), (-90, 60),
    (110, 81), (152, 28), (45, 60), (50, 54), (47, 48), (47, 57), (116, 53), (167, 47), (21, 49),
    (-41, 53), (-90, 44), (-41, 53), (-26, 51), (141, 50), (73, 59), (78, 51), (5, 58), (5, 58),
    (21, 51), (27, 61), (110, 81), (110, 81), (-84, 51), (-88, 56), (152, 28), (47, 48),
];

/// Vector de `aplastar` para el escenario `esc` (sin escenario, el 0).
pub fn direccion(esc: Option<usize>) -> [f32; 3] {
    let (g, cm) = CAIDA[esc.filter(|&e| e < CAIDA.len()).unwrap_or(0)];
    let a = g as f32 * (core::f32::consts::PI / 180.0);
    let l = cm as f32 * 0.01;
    let (s, c) = unsafe { (psp::math::sinf(a), psp::math::cosf(a)) };
    normalizar([-c * l, 1.0, -s * l])
}

fn normalizar(v: [f32; 3]) -> [f32; 3] {
    let l = crate::sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]);
    if l > 0.0 { [v[0] / l, v[1] / l, v[2] / l] } else { [0.0, 1.0, 0.0] }
}

/// Dirección en la que se aplasta el modelo (mundo del port) para la luz `luz` del archivo: el vector medio de
/// BtlObjLight_SetDir, normalizar(dir + (0, -1.6, 0)) en el juego (y hacia abajo), llevado al port (x, -y, -z).
pub fn medio(luz: [f32; 3]) -> [f32; 3] {
    let l = normalizar([luz[0], -luz[1], -luz[2]]);
    let h = normalizar([l[0], l[1] - 1.6, l[2]]);
    [h[0], -h[1], -h[2]]
}

/// Fuerza de la sombra (0..1) a `altura` metros del suelo: StgShadow_CalcAlpha, 1 hasta 20 unidades del juego (2 m),
/// baja hasta 0 en 50 (5 m).
pub fn fuerza(altura: f32) -> f32 {
    let u = altura / 0.1;
    if u <= 20.0 {
        1.0
    } else if u >= 50.0 {
        0.0
    } else {
        1.0 - (u - 20.0) / 30.0
    }
}

/// Matriz (por columnas, como ScePspFMatrix4: x, y, z = ejes, w = traslación) que lleva un punto del mundo a su sombra
/// sobre el plano y = `suelo` a lo largo de `h` (ObjShadow_MakePlaneMtx): p - h · (p.y - suelo) / h.y.
pub fn aplastar(suelo: f32, h: [f32; 3]) -> [[f32; 4]; 4] {
    let hy = if h[1].abs() < 1e-3 { 1e-3 } else { h[1] };
    let (kx, kz) = (h[0] / hy, h[2] / hy);
    [
        [1.0, 0.0, 0.0, 0.0],
        [-kx, 0.0, -kz, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [kx * suelo, suelo, kz * suelo, 1.0],
    ]
}

/// `a` · `b` por columnas.
pub fn mul(a: &[[f32; 4]; 4], b: &[[f32; 4]; 4]) -> [[f32; 4]; 4] {
    core::array::from_fn(|j| core::array::from_fn(|i| (0..4).map(|k| a[k][i] * b[j][k]).sum()))
}

/// Factores fijos de la mezcla (ABGR de la PSP) para sceGuBlendFunc(Add, Fix, Fix, fuente, destino) con el fragmento
/// blanco: el resultado del juego, suelo × (1 - a) + color × a, con a = alfa del color (0x80 = 1) × `fuerza`.
pub fn mezcla(color: [u8; 4], fuerza: f32) -> (u32, u32) {
    let a = (color[3] as f32 / 128.0 * fuerza).clamp(0.0, 1.0);
    let c = |v: u8| ((v as f32 * a) + 0.5) as u32;
    let d = ((1.0 - a) * 255.0 + 0.5) as u32;
    (c(color[2]) << 16 | c(color[1]) << 8 | c(color[0]), d << 16 | d << 8 | d)
}

/// Mezcla para llevar a la fuerza `nueva` un píxel que ya tiene la sombra de fuerza `previa` (menor): el resultado es
/// el mismo que si solo se hubiera aplicado `nueva`. Con r = s·(1 - a) + c·a, s·(1 - b) + c·b = r·k + c·(b - a·k),
/// k = (1 - b) / (1 - a).
pub fn mezcla_encima(color: [u8; 4], previa: f32, nueva: f32) -> (u32, u32) {
    let alfa = |f: f32| (color[3] as f32 / 128.0 * f).clamp(0.0, 0.99);
    let (a, b) = (alfa(previa), alfa(nueva));
    let k = (1.0 - b) / (1.0 - a);
    let c = |v: u8| ((v as f32 * (b - a * k)).max(0.0) + 0.5) as u32;
    let d = (k.min(1.0) * 255.0 + 0.5) as u32;
    (c(color[2]) << 16 | c(color[1]) << 8 | c(color[0]), d << 16 | d << 8 | d)
}

/// Cuadrado del suelo (x, z del mundo) que cubre la página: centro y medio lado en metros.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zona {
    pub x: f32,
    pub z: f32,
    pub medio: f32,
}

impl Zona {
    /// La que contiene [x0, x1] x [z0, z1]. El tamaño va a saltos de 0,25 m y el centro a saltos de un píxel de la
    /// página, para que el borde de la sombra no tiemble cuando la pose cambia.
    pub fn de(min: [f32; 2], max: [f32; 2]) -> Zona {
        let m = ((max[0] - min[0]).max(max[1] - min[1]) * 0.5 + 0.05).clamp(0.25, 50.0);
        let medio = ((m * 4.0) as i32 + 1) as f32 * 0.25;
        let px = 2.0 * medio / (LADO as f32 - 2.0 * BORDE);
        let salto = |v: f32| {
            let t = v / px;
            (if t < 0.0 { t - 0.5 } else { t + 0.5 }) as i32 as f32 * px
        };
        Zona { x: salto((min[0] + max[0]) * 0.5), z: salto((min[1] + max[1]) * 0.5), medio }
    }

    /// Píxeles de la página por metro.
    fn escala(&self) -> f32 {
        (LADO as f32 * 0.5 - BORDE) / self.medio
    }

    /// Coordenada de textura (0..1) de un punto del mundo.
    pub fn uv(&self, p: [f32; 3]) -> [f32; 2] {
        let e = self.escala();
        [0.5 + (p[0] - self.x) * e / LADO as f32, 0.5 + (p[2] - self.z) * e / LADO as f32]
    }

    /// Matriz (por columnas) del mundo a la pantalla normalizada del GE (480 x 272 px, y hacia arriba), con la página en
    /// su esquina: el mismo píxel que lee `uv`.
    pub fn matriz(&self) -> [[f32; 4]; 4] {
        let e = self.escala();
        let c = LADO as f32 * 0.5;
        [
            [e / 240.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
            [0.0, -e / 136.0, 0.0, 0.0],
            [(c - self.x * e - 240.0) / 240.0, (136.0 - c + self.z * e) / 136.0, 0.0, 1.0],
        ]
    }
}

/// Vértices como mucho de un triángulo cortado por los 5 planos de `cortar`.
pub const MAX_CORTE: usize = 8;

/// El triángulo `t` cortado al cuadrado `z` y al trozo a más de `cerca` metros del ojo según `adelante` (el GE descarta
/// los triángulos que pasan por detrás de la cámara). Devuelve el polígono convexo y su número de vértices (0 = nada).
pub fn cortar(t: [[f32; 3]; 3], z: &Zona, ojo: [f32; 3], adelante: [f32; 3], cerca: f32) -> ([[f32; 3]; MAX_CORTE], usize) {
    let mut p = [[0.0f32; 3]; MAX_CORTE];
    p[..3].copy_from_slice(&t);
    let mut n = 3;
    for plano in 0..5 {
        // distancia con signo al plano: >= 0 se queda
        let d = |v: &[f32; 3]| match plano {
            0 => v[0] - (z.x - z.medio),
            1 => z.x + z.medio - v[0],
            2 => v[2] - (z.z - z.medio),
            3 => z.z + z.medio - v[2],
            _ => (0..3).map(|i| (v[i] - ojo[i]) * adelante[i]).sum::<f32>() - cerca,
        };
        let mut q = [[0.0f32; 3]; MAX_CORTE];
        let mut m = 0;
        let mut pon = |v: [f32; 3]| {
            if m < MAX_CORTE {
                q[m] = v;
                m += 1;
            }
        };
        for i in 0..n {
            let (a, b) = (p[i], p[(i + 1) % n]);
            let (da, db) = (d(&a), d(&b));
            if da >= 0.0 {
                pon(a);
            }
            if (da >= 0.0) != (db >= 0.0) {
                let s = da / (da - db);
                pon(core::array::from_fn(|k| a[k] + (b[k] - a[k]) * s));
            }
        }
        (p, n) = (q, m);
        if n < 3 {
            return (p, 0);
        }
    }
    (p, n)
}

/// Parte de la distancia al ojo que se acerca cada vértice de la sombra para que el suelo no la tape: no se mueve en
/// pantalla, solo en profundidad. Crece con la distancia `d` como el paso de la profundidad de 16 bits.
pub fn acercar(d: f32) -> f32 {
    (0.004 + 2.0e-4 * d).min(0.05)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_pagina_y_la_proyeccion_usan_el_mismo_pixel() {
        let z = Zona::de([3.0, -7.0], [4.5, -5.2]);
        assert!(z.x - z.medio <= 3.0 && z.x + z.medio >= 4.5 && z.z - z.medio <= -7.0 && z.z + z.medio >= -5.2, "{:?}", z);
        let m = z.matriz();
        for p in [[3.0f32, 9.0, -7.0], [4.5, -2.0, -5.2], [3.7, 0.0, -6.0]] {
            let c: [f32; 2] = core::array::from_fn(|i| m[0][i] * p[0] + m[1][i] * p[1] + m[2][i] * p[2] + m[3][i]);
            let px = [240.0 + 240.0 * c[0], 136.0 - 136.0 * c[1]];
            let uv = z.uv(p);
            assert!((px[0] - uv[0] * 128.0).abs() < 0.01 && (px[1] - uv[1] * 128.0).abs() < 0.01, "{:?} {:?}", px, uv);
            assert!(px[0] >= BORDE && px[0] <= 126.0 && px[1] >= BORDE && px[1] <= 126.0);
        }
    }

    #[test]
    fn cortar_deja_el_trozo_de_la_zona_en_el_plano_del_triangulo() {
        let z = Zona { x: 0.0, z: 0.0, medio: 1.0 };
        // pendiente y = x / 2 que cubre toda la zona
        let t = [[-50.0, -25.0, -50.0], [-50.0, -25.0, 50.0], [80.0, 40.0, 0.0]];
        let (p, n) = cortar(t, &z, [0.0, 0.0, -10.0], [0.0, 0.0, 1.0], 0.3);
        assert_eq!(n, 4);
        for v in &p[..n] {
            assert!(v[0].abs() < 1.001 && v[2].abs() < 1.001 && (v[1] - v[0] * 0.5).abs() < 1e-3, "{:?}", v);
        }
        // fuera de la zona, o detrás de la cámara: nada
        assert_eq!(cortar([[5.0, 0.0, 5.0], [6.0, 0.0, 5.0], [5.0, 0.0, 6.0]], &z, [0.0, 0.0, -10.0], [0.0, 0.0, 1.0], 0.3).1, 0);
        assert_eq!(cortar(t, &z, [0.0, 0.0, 10.0], [0.0, 0.0, 1.0], 0.3).1, 0);
    }

    #[test]
    fn mezcla_encima_da_lo_mismo_que_solo_la_mas_oscura() {
        let ap = |(f, d): (u32, u32), s: f32, i: u32| ((f >> (i * 8)) & 0xff) as f32 + s * ((d >> (i * 8)) & 0xff) as f32 / 255.0;
        for (a, b) in [(0.0, 1.0), (0.3, 0.8), (0.5, 0.5)] {
            for i in 0..3 {
                let dos = ap(mezcla_encima(COLOR_E00, a, b), ap(mezcla(COLOR_E00, a), 180.0, i), i);
                assert!((dos - ap(mezcla(COLOR_E00, b), 180.0, i)).abs() < 2.0, "{} {} {}", a, b, dos);
            }
        }
    }

    fn cerca(a: f32, b: f32) -> bool {
        (a - b).abs() < 2e-3
    }

    #[test]
    fn fuerza_por_altura_como_stg_shadow_calc_alpha() {
        assert_eq!(fuerza(-1.0), 1.0);
        assert_eq!(fuerza(0.0), 1.0);
        assert_eq!(fuerza(2.0), 1.0);
        assert!(cerca(fuerza(3.5), 0.5));
        assert_eq!(fuerza(5.0), 0.0);
        assert_eq!(fuerza(9.0), 0.0);
    }

    #[test]
    fn medio_de_la_luz_de_e00() {
        // juego: dir (-0.287, -0.094, 0.953) + (0, -1.6, 0) = (-0.287, -1.694, 0.953) / 1.965
        let h = medio(LUZ_E00);
        assert!(cerca(h[0], -0.146) && cerca(h[1], 0.862) && cerca(h[2], -0.485), "{:?}", h);
    }

    #[test]
    fn la_direccion_de_cada_escenario() {
        // la del 0 es la de su luz
        let (d, h) = (direccion(Some(0)), medio(LUZ_E00));
        assert!((0..3).all(|i| (d[i] - h[i]).abs() < 0.02), "{d:?} {h:?}");
        assert_eq!(direccion(None), d);
        // City Ruins: 1 m de alto, 0,81 m de sombra hacia 110 grados
        let m = aplastar(0.0, direccion(Some(29)));
        assert!((m[1][0] - 0.81 * 110f32.to_radians().cos()).abs() < 1e-3 && (m[1][2] - 0.81 * 110f32.to_radians().sin()).abs() < 1e-3);
    }

    #[test]
    fn aplastar_lleva_al_plano_a_lo_largo_de_la_luz() {
        let h = medio(LUZ_E00);
        let m = aplastar(0.5, h);
        let ap = |p: [f32; 3]| core::array::from_fn::<f32, 3, _>(|i| m[0][i] * p[0] + m[1][i] * p[1] + m[2][i] * p[2] + m[3][i]);
        // un punto del suelo se queda donde está
        let q = ap([1.0, 0.5, 2.0]);
        assert!(cerca(q[0], 1.0) && cerca(q[1], 0.5) && cerca(q[2], 2.0), "{:?}", q);
        // la cabeza (1.8 m por encima) cae en el suelo, desplazada en contra de h en x y z
        let q = ap([0.0, 2.3, 0.0]);
        assert!(cerca(q[1], 0.5));
        assert!(cerca(q[0], -h[0] / h[1] * 1.8) && cerca(q[2], -h[2] / h[1] * 1.8), "{:?}", q);
        // y el punto sombra está en la recta del punto con dirección h
        assert!(q[2] > 0.9);
    }

    #[test]
    fn mul_por_columnas() {
        let t = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [5.0, 6.0, 7.0, 1.0]];
        let m = mul(&aplastar(0.0, [0.0, 1.0, 0.0]), &t);
        assert_eq!(m[3], [5.0, 0.0, 7.0, 1.0]);
    }

    #[test]
    fn mezcla_del_juego() {
        // a = 32 / 128 = 0.25: azul 32 · 0.25 = 8, destino 0.75 · 255 = 191
        assert_eq!(mezcla(COLOR_E00, 1.0), (0x08_0000, 0xBF_BFBF));
        // sin fuerza, el suelo queda igual
        assert_eq!(mezcla(COLOR_E00, 0.0), (0, 0xFF_FFFF));
    }
}
