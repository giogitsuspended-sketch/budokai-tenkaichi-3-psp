//! Cel shading de los peleadores (Docs/port/CELSHADING_DISENO.md): lógica pura, probada en el simulador.
//! - Sombra: segunda pasada de cada lote con la rampa restada (GS ALPHA 0x8000000062 = Cd - Cs, ObjDraw_SetLight de
//!   sys/gfxm_d_c.c), u = 0.5 + 0.5 * N.(-L) (Mtx_MakeNormalLight niega la luz, sys/vu0_a_c_c.c; ObjSeam_TransformVtx).
//! - Luz: ObjDraw_SetLight (sys/gfxm_d_c.c:635): en batalla (flag 0x400000) hacia la cámara desde la pelvis (nodo 3)
//!   desviada 0.7 a la derecha de la cámara; fija (flag 0x10000) la de BtlObjLight_Init (battle/btl_obj.c).
//! - Contorno: número de objeto en el alfa del cuadro; tabla de ObjOutline_BuildClut (sys/gfxm_a.c) y resta de 0x64
//!   donde el valor propio supera al de un vecino (ObjOutline_Draw; port/src/gs/shaders/outline.frag del port de Vita).
//! - Archivo "BT3S" (Scripts/extraccion/export_psp_sombra.py): vértices con normales, paletas y rampa.
//! Escrito por Claude (equipo de escenarios), petición del usuario del 2026-12-10.

/// Oscurecido del contorno por canal (ObjOutline_Draw).
pub const OSCURO: u8 = 0x64;
/// Alto de pantalla (px) por debajo del cual un peleador solo lleva silueta: las líneas de dentro serían una mancha.
pub const ALTO_COMPLETO: i32 = 56;
/// Luz fija sin normalizar (BtlObjLight_Init).
pub const LUZ_FIJA: [f32; 3] = [0.34, -0.006, 0.941];

/// Valor de la tabla del contorno para el número de objeto `id` (ObjOutline_BuildClut): (id << 3) & 0xFF, el 0 pasa a
/// 0x80 y el 255 (nada) a 0. Fija el orden de `alfa_objeto` (prueba `alfa_ordena_como_la_tabla`).
#[cfg_attr(not(test), allow(dead_code))]
pub fn tabla_contorno(id: u8) -> u8 {
    if id == 255 {
        return 0;
    }
    match id.wrapping_shl(3) {
        0 => 0x80,
        v => v,
    }
}

/// Alfa del cuadro donde no hay peleador (escenario, cielo: el 255 "nada" del original).
pub const ALFA_NADA: u8 = 0;

/// Alfa que deja en el cuadro el peleador del lado `lado` (0 = jugador, 1 = rival). El port compara el alfa del vecino
/// con el propio directamente (prueba de alfa del GE), así que los valores se eligen para ordenarse como la tabla del
/// original con los números nada = 255, jugador = 1, rival = 2 (tabla 0 < 8 < 16): el borde va del lado del mayor.
/// La pasada suma 1 a cada píxel ya oscurecido (no se resta dos veces) sin cambiar el orden.
pub fn alfa_objeto(lado: usize) -> u8 {
    0x40 << lado.min(1)
}

/// Color (ABGR de la PSP) con que GfxAlphaKey_Draw tiñe al peleador en silueta (cámara dentro de su cuerpo,
/// modelo::CERCA): la entrada 0xF4 + `i` de la CLUT de GfxAlphaKey_BuildClut (sys/gfxm_b.c:761), con `i` = byte 3 del
/// bloque de parámetros del personaje (ObjDraw_GetDimAlpha; el port usa 0). Alfa 0x30 del PS2 (0x80 = 1) = 0x60.
/// Fuera de las 11 entradas, transparente.
pub fn color_silueta(i: usize) -> u32 {
    const RGB: [[u8; 3]; 11] = [
        [0x3F, 0x3F, 0xFF], [0x80, 0x00, 0xFF], [0xFF, 0xFF, 0x20], [0xFF, 0x00, 0x00], [0x00, 0xFF, 0x00],
        [0x54, 0xFD, 0xFF], [0xFF, 0x00, 0xFF], [0x40, 0x00, 0xFF], [0xFF, 0xFF, 0x20], [0xFF, 0xFF, 0x2A],
        [0xFF, 0xFF, 0x34],
    ];
    match RGB.get(i) {
        Some(c) => 0x6000_0000 | (c[2] as u32) << 16 | (c[1] as u32) << 8 | c[0] as u32,
        None => 0,
    }
}

/// ¿Se dibuja el peleador como silueta (modelo::CERCA)? BtlObj_UpdateView (battle/btl_obj.c:817) solo mira la caja
/// del cuerpo × 2.2 si el objeto tiene BTL_OBJ_FLAG_CHECK_NEAR, y BtlFx_UpdateOccludedFlag (btl_char_fx.c:1253) solo
/// la pone cuando la cámara del luchador choca con el escenario (cam->hit de BtlCam_TraceStage en ChrCam_Update,
/// btl_char_cam_modes.c:532) y no tiene la bandera 0x12D (BtlSuper_SetRushFlags en la secuencia del rush, el remate y
/// el atrapado, btl_act_f.c:223; la transformación, BtlAct_TransformC / D en btl_act_h_b.c:867 y 982).
pub fn silueta(camara_dentro: bool, camara_choca: bool, bandera_12d: bool) -> bool {
    camara_dentro && camara_choca && !bandera_12d
}

/// Rectángulo de pantalla `[x0, y0, x1, y1)` de la pasada del contorno con el vecino desplazado `(dx, dy)`: deja fuera
/// la fila / columna cuyo vecino caería fuera de los 480 x 272 visibles (la fila 272 es ya otro búfer de la VRAM y las
/// columnas 480..511 no se limpian; la prueba de alfa vería un vecino "menor" y pintaría una línea en el borde).
pub fn rect_contorno(dx: i32, dy: i32) -> [i32; 4] {
    [(-dx).max(0), (-dy).max(0), 480 - dx.max(0), 272 - dy.max(0)]
}

/// Rectángulo de pantalla `[x0, y0, x1, y1)` (dentro de 480 x 272) que cubre las esferas `(centro, radio)` del
/// peleador, con `mvp` (proyección · vista · modelo, por columnas) y el foco en píxeles (`fx` = proyección[0][0] · 240,
/// `fy` = proyección[1][1] · 136). Así la pasada del contorno solo recorre el trozo de pantalla del peleador y no los
/// 480 x 272 enteros. None = no se ve; toda la pantalla si alguna esfera cruza el plano cercano (w < 0.2). Las que quedan enteras detrás de
/// la cámara no cuentan: con un peleador a la espalda (la presentación) se repasaba la pantalla entera por cada textura suya.
pub fn rect_pantalla(mvp: &[[f32; 4]; 4], fx: f32, fy: f32, esferas: impl Iterator<Item = ([f32; 3], f32)>)
    -> Option<[i32; 4]> {
    // 2 px de margen: el redondeo del GE y la línea de 1 px del borde
    const MARGEN: f32 = 2.0;
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for (c, r) in esferas {
        let clip = |i: usize| mvp[0][i] * c[0] + mvp[1][i] * c[1] + mvp[2][i] * c[2] + mvp[3][i];
        let w = clip(3);
        if w + r < 0.2 {
            continue;
        }
        crate::profundidad::mira(w - r);
        if w - r < 0.2 {
            return Some([0, 0, 480, 272]);
        }
        let (sx, sy) = (240.0 + 240.0 * clip(0) / w, 136.0 - 136.0 * clip(1) / w);
        let (rx, ry) = (r * fx.abs() / w + MARGEN, r * fy.abs() / w + MARGEN);
        x0 = x0.min(sx - rx);
        x1 = x1.max(sx + rx);
        y0 = y0.min(sy - ry);
        y1 = y1.max(sy + ry);
    }
    let r = [x0.max(0.0) as i32, y0.max(0.0) as i32, (x1.max(-1.0) as i32 + 1).min(480), (y1.max(-1.0) as i32 + 1).min(272)];
    (r[0] < r[2] && r[1] < r[3]).then_some(r)
}

/// Filas x, y, w de proyección · vista · modelo · hueso (columnas de sceGum).
pub fn filas(mvp: &[[f32; 4]; 4], h: &[[f32; 4]; 4]) -> [[f32; 4]; 3] {
    [0, 1, 3].map(|i| core::array::from_fn(|j| mvp[0][i] * h[j][0] + mvp[1][i] * h[j][1] + mvp[2][i] * h[j][2]
        + if j == 3 { mvp[3][i] } else { 0.0 }))
}

/// La caja entera detrás de la cámara: no ocupa nada (unida a otra, no la cambia).
pub const DETRAS: [f32; 4] = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];

/// Trozo de pantalla [x0, y0, x1, y1] que cubre la caja de centro `c` y mitades `h` con las `filas` de su hueso; None si llega
/// a la cámara (vacío, `DETRAS`, si está entera detrás). Nunca se queda corto: x / w = xc / wc + (x - w · xc / wc) / w, y el segundo sumando se acota con la menor w.
pub fn caja_pantalla(f: &[[f32; 4]; 3], c: [f32; 3], h: [f32; 3]) -> Option<[f32; 4]> {
    let en = |r: &[f32; 4]| r[0] * c[0] + r[1] * c[1] + r[2] * c[2] + r[3];
    let [x, y, w] = f;
    let wc = en(w);
    let fondo = w[0].abs() * h[0] + w[1].abs() * h[1] + w[2].abs() * h[2];
    if wc + fondo < 0.2 {
        return Some(DETRAS);
    }
    let cerca = wc - fondo;
    if cerca < 0.2 {
        return None;
    }
    let (i, k) = (1.0 / wc, 1.0 / cerca);
    let eje = |r: &[f32; 4], lado: f32| {
        let s = en(r) * i;
        let e = (0..3).map(|j| (r[j] - s * w[j]).abs() * h[j]).sum::<f32>();
        (lado + s * lado, e * k * lado)
    };
    let ((x, ex), (y, ey)) = (eje(x, 240.0), eje(y, 136.0));
    let y = 272.0 - y;
    Some([x - ex, y - ey, x + ex, y + ey])
}

/// El rectángulo en píxeles de `caja_pantalla`, con margen y dentro de `dentro`.
pub fn caja_a_rect(c: [f32; 4], dentro: [i32; 4]) -> Option<[i32; 4]> {
    let e = |v: f32| v.clamp(-1000.0, 1000.0) as i32;
    let r = [(e(c[0]) - 2).max(dentro[0]), (e(c[1]) - 2).max(dentro[1]), (e(c[2]) + 3).min(dentro[2]), (e(c[3]) + 3).min(dentro[3])];
    (r[0] < r[2] && r[1] < r[3]).then_some(r)
}

/// Con la cámara cerca, repasar el contorno de cada textura es lo que más le cuesta al GE (5,8 ms en la PSP real): ahí el cuerpo se queda con
/// la silueta, y las líneas de dentro solo van en la cara y el pelo.
pub struct Cercania {
    /// 0 = todas las líneas; `PASOS` = las del cuerpo, quitadas.
    paso: u8,
    cerca: bool,
    antes: i32,
}

impl Cercania {
    /// Cuadros que tarda en cambiar.
    pub const PASOS: u8 = 8;
    /// Píxeles que repasan todas las texturas (las cuatro pasadas) para quitarlas y para volver a ponerlas.
    const QUITA: i32 = 260_000;
    const PONE: i32 = 200_000;

    pub const fn nueva() -> Cercania {
        Cercania { paso: 0, cerca: false, antes: 0 }
    }
    /// Un cuadro en el que harían falta `px` píxeles; devuelve el paso. Un corte de cámara cambia de golpe.
    pub fn cuadro(&mut self, px: i32) -> u8 {
        self.cerca = px > if self.cerca { Self::PONE } else { Self::QUITA };
        let corte = px > self.antes / 2 * 3 || px < self.antes / 3 * 2;
        self.antes = px;
        self.paso = match (self.cerca, corte) {
            (true, true) => Self::PASOS,
            (false, true) => 0,
            (true, _) => (self.paso + 1).min(Self::PASOS),
            (false, _) => self.paso.saturating_sub(1),
        };
        self.paso
    }
    /// Lo que oscurecen las líneas del cuerpo en el paso `p`.
    pub fn oscuro(p: u8) -> u8 {
        (OSCURO as u32 * (Self::PASOS - p.min(Self::PASOS)) as u32 / Self::PASOS as u32) as u8
    }
}

#[cfg(test)]
mod pruebas_cercania {
    use super::*;

    #[test]
    fn se_funde_con_margen_y_corta_con_la_camara() {
        let mut c = Cercania::nueva();
        assert_eq!(c.cuadro(150_000), 0);
        assert_eq!(c.cuadro(210_000), 0);
        let v: Vec<u8> = (0..10).map(|_| c.cuadro(261_000)).collect();
        assert_eq!(v, [1, 2, 3, 4, 5, 6, 7, 8, 8, 8]);
        assert_eq!(c.cuadro(201_000), 8, "entre los dos topes no cambia");
        assert_eq!(c.cuadro(199_000), 7);
        assert_eq!(c.cuadro(600_000), 8);
        assert_eq!(c.cuadro(90_000), 0);
        assert_eq!((Cercania::oscuro(0), Cercania::oscuro(4), Cercania::oscuro(8)), (OSCURO, OSCURO / 2, 0));
    }
}

/// Casillas de 16 x 16 px de la pantalla que pisa algo (un bit por columna): el contorno repasa solo esas, y no el rectángulo que
/// lo encierra todo (los dos guantes y el hueco entre ellos).
#[derive(Clone, Copy)]
pub struct Casillas([u32; 17]);

impl Casillas {
    pub const VACIAS: Casillas = Casillas([0; 17]);
    /// Las que toca un rectángulo de `caja_pantalla`, con el margen de `caja_a_rect`.
    pub fn marcar(&mut self, c: [f32; 4]) {
        if let Some(r) = caja_a_rect(c, [0, 0, 480, 272]) {
            let m = (1u32 << (((r[2] - 1) >> 4) + 1)) - (1u32 << (r[0] >> 4));
            self.0[(r[1] >> 4) as usize..=((r[3] - 1) >> 4) as usize].iter_mut().for_each(|f| *f |= m);
        }
    }
    pub fn juntar(&mut self, o: &Casillas) {
        self.0.iter_mut().zip(o.0).for_each(|(a, b)| *a |= b);
    }
    /// Las marcadas, juntas en rectángulos que no se pisan y recortadas a `dentro`.
    pub fn trozos(&self, dentro: [i32; 4], mut f: impl FnMut([i32; 4])) {
        let mut j = 0;
        while j < 17 {
            let (m, y) = (self.0[j], j);
            while j < 17 && self.0[j] == m {
                j += 1;
            }
            let mut x = 0;
            while x < 30 && m >> x != 0 {
                x += (m >> x).trailing_zeros();
                let n = (m >> x).trailing_ones();
                let r = [((x * 16) as i32).max(dentro[0]), (y as i32 * 16).max(dentro[1]),
                    (((x + n) * 16) as i32).min(dentro[2]), (j as i32 * 16).min(dentro[3])];
                if r[0] < r[2] && r[1] < r[3] {
                    f(r);
                }
                x += n;
            }
        }
    }
    /// Píxeles de `trozos`.
    pub fn area(&self, dentro: [i32; 4]) -> i32 {
        let mut a = 0;
        self.trozos(dentro, |r| a += (r[2] - r[0]) * (r[3] - r[1]));
        a
    }
}

#[cfg(test)]
mod pruebas_casillas {
    use super::*;

    #[test]
    fn cubren_las_cajas_una_vez_y_nada_fuera() {
        let mut s = 7u32;
        let mut azar = |n: i32| {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            (s >> 16) as i32 % n
        };
        for _ in 0..400 {
            let mut c = Casillas::VACIAS;
            let cajas: Vec<[f32; 4]> = (0..1 + azar(6)).map(|_| {
                let (x, y) = (azar(560) - 40, azar(340) - 34);
                [x as f32, y as f32, (x + azar(120)) as f32, (y + azar(90)) as f32]
            }).collect();
            cajas.iter().for_each(|&k| c.marcar(k));
            let dentro = [azar(100), azar(60), 300 + azar(181), 150 + azar(123)];
            let mut px = vec![0u8; 480 * 272];
            c.trozos(dentro, |r| (r[1]..r[3]).for_each(|y| (r[0]..r[2]).for_each(|x| px[(y * 480 + x) as usize] += 1)));
            assert!(px.iter().all(|&n| n <= 1));
            assert_eq!(px.iter().map(|&n| n as i32).sum::<i32>(), c.area(dentro));
            for r in cajas.iter().filter_map(|&k| caja_a_rect(k, dentro)) {
                assert!((r[1]..r[3]).all(|y| (r[0]..r[2]).all(|x| px[(y * 480 + x) as usize] == 1)));
            }
        }
    }
}

fn normalizar(v: [f32; 3]) -> [f32; 3] {
    let l = crate::sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]);
    if l > 0.0 {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        [0.0, 0.0, 1.0]
    }
}

/// La luz fija, normalizada.
pub fn luz_fija() -> [f32; 3] {
    normalizar(LUZ_FIJA)
}

/// Luz de batalla (flag 0x400000): d = normalizar(ojo - pelvis); d.x += 0.7 * derecha.x; d.y = derecha.y;
/// d.z += 0.7 * derecha.z; normalizada (Vec3_Normalize en Mtx_MakeNormalLight). `derecha`: eje x de la cámara.
pub fn luz_batalla(ojo: [f32; 3], pelvis: [f32; 3], derecha: [f32; 3]) -> [f32; 3] {
    let d = normalizar([ojo[0] - pelvis[0], ojo[1] - pelvis[1], ojo[2] - pelvis[2]]);
    normalizar([d[0] + derecha[0] * 0.7, derecha[1], d[2] + derecha[2] * 0.7])
}

/// Luz de los modelos con el flag 0x1000000 (cabecera del pmdl +0x0C, ObjDrawModel.flags; los SSJ, por ejemplo):
/// en batalla (flag 0x400000 de la vista) ObjDraw_SetLight (sys/gfxm_d_c.c) toma la columna 2 de world2view2, el eje
/// z de la vista = hacia donde mira la cámara (view2clip +[2][2] positivo; "fwd" de btl_char_flag_snd.c). Lo de cara
/// a la cámara queda en u = 1 (índice 0 de la rampa) y el borde en u = 0.5: sus paletas solo restan en los índices
/// bajos, así que oscurecen el centro y dejan el borde claro.
pub fn luz_camara(ojo: [f32; 3], mira: [f32; 3]) -> [f32; 3] {
    normalizar([mira[0] - ojo[0], mira[1] - ojo[1], mira[2] - ojo[2]])
}

/// Coordenada u de la rampa: 0.5 + 0.5 * N.(-L), sujeta a 0..1 (v = 0). En la PSP la calcula el GE (mapeo de entorno
/// de modelo.rs, también para la seam); queda como referencia probada de la fórmula.
#[cfg_attr(not(test), allow(dead_code))]
pub fn u_sombra(n: [f32; 3], l: [f32; 3]) -> f32 {
    (0.5 - 0.5 * (n[0] * l[0] + n[1] * l[1] + n[2] * l[2])).clamp(0.0, 1.0)
}

/// Normal de un vértice seam con las rotaciones de sus dos huesos (matrices por columnas, sin la traslación):
/// w * R_a n + (1 - w) * R_c n (ObjSeam_TransformVtx: n = lerp(lightB * normal, lightA * normal, pos.w)).
pub fn piel_normal(a: &[[f32; 4]; 4], c: &[[f32; 4]; 4], w: f32, n: [f32; 3]) -> [f32; 3] {
    let mut r = [0.0; 3];
    for (i, ri) in r.iter_mut().enumerate() {
        let ra = a[0][i] * n[0] + a[1][i] * n[1] + a[2][i] * n[2];
        let rc = c[0][i] * n[0] + c[1][i] * n[1] + c[2][i] * n[2];
        *ri = w * ra + (1.0 - w) * rc;
    }
    r
}

fn u32_en(b: &[u8], at: usize) -> Option<u32> {
    b.get(at..at + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// Archivo BT3S validado contra el BT3M cargado (mismos lotes, mismo número de vértices seam).
pub struct Sombra<'a> {
    b: &'a [u8],
    nlotes: usize,
    seam: usize,
    pal: usize,
    npal: usize,
    rampa: usize,
    ancho: u16,
    alto: u16,
    psm: u32,
    /// Bytes de cada vértice de los lotes: 32 en el archivo, 16 ya cargado (`preparar`).
    tam_v: usize,
}

/// Palabra +0x2C de la cabecera, 0 en el archivo: en memoria, dónde están las normales seam (`preparar`).
const SEAM: usize = 44;

/// Al cargar un BT3S válido de `nlotes` lotes, antes de tocarlo: apunta en su cabecera dónde están las normales seam
/// (tras los vértices del archivo). `modelo::a_tiras` cambia el número de vértices y ya no se pueden deducir. Desde aquí
/// `Sombra::leer` cuenta con los vértices de 16 B que deja `modelo::a_16`.
pub fn preparar(b: &mut [u8], nlotes: usize) {
    let mut fin = (48 + nlotes * 12 + 15) & !15;
    for i in 0..nlotes {
        let at = 48 + i * 12;
        let (n, o) = (u32_en(b, at + 4).unwrap_or(0) as usize, u32_en(b, at + 8).unwrap_or(0) as usize);
        fin = fin.max(o + n * 32);
    }
    b[SEAM..SEAM + 4].copy_from_slice(&(fin as u32).to_le_bytes());
}

impl<'a> Sombra<'a> {
    /// `None` si no es un BT3S v1, si no tiene `nlotes` lotes con `nvert(i)` vértices cada uno y `nseam_v` normales
    /// seam, o si algo sale del búfer.
    pub fn leer(b: &'a [u8], nlotes: usize, nvert: &dyn Fn(usize) -> usize, nseam_v: usize) -> Option<Sombra<'a>> {
        if b.len() < 48 || &b[0..4] != b"BT3S" || u32_en(b, 4)? != 1 || u32_en(b, 8)? as usize != nlotes {
            return None;
        }
        let npal = u32_en(b, 12)? as usize;
        let nseam = u32_en(b, 16)? as usize;
        let pseam = u32_en(b, 20)? as usize;
        let ancho = u16::from_le_bytes([b[24], b[25]]);
        let alto = u16::from_le_bytes([b[26], b[27]]);
        let psm = u32_en(b, 28)?;
        let rampa = u32_en(b, 32)? as usize;
        let pal = u32_en(b, 36)? as usize;
        if npal == 0 || nseam != nseam_v || (nseam > 0 && pseam >= npal) || ancho == 0 || alto == 0 || psm > 1 {
            return None;
        }
        let seam = u32_en(b, SEAM)? as usize;
        let tam_v = if seam != 0 { 16 } else { 32 };
        let mut fin = (48 + nlotes * 12 + 15) & !15;
        for i in 0..nlotes {
            let at = 48 + i * 12;
            let (p, n, o) = (u32_en(b, at)? as usize, u32_en(b, at + 4)? as usize, u32_en(b, at + 8)? as usize);
            if p >= npal || n != nvert(i) || o % 16 != 0 || o.checked_add(n.checked_mul(tam_v)?)? > b.len() {
                return None;
            }
            fin = fin.max(o + n * tam_v);
        }
        if seam != 0 {
            fin = seam;
        }
        let px = (ancho as usize * alto as usize) >> (1 - psm as usize);
        if fin.checked_add(nseam.checked_mul(12)?)? > b.len()
            || pal % 16 != 0
            || pal.checked_add(npal.checked_mul(1024)?)? > b.len()
            || rampa % 16 != 0
            || rampa.checked_add(px)? > b.len()
        {
            return None;
        }
        Some(Sombra { b, nlotes, seam: fin, pal, npal, rampa, ancho, alto, psm, tam_v })
    }

    /// (paleta, vértices de `tam_v` B) del lote `i`.
    pub fn lote(&self, i: usize) -> (usize, &'a [u8]) {
        debug_assert!(i < self.nlotes);
        let at = 48 + i * 12;
        let p = u32_en(self.b, at).unwrap_or(0) as usize;
        let n = u32_en(self.b, at + 4).unwrap_or(0) as usize;
        let o = u32_en(self.b, at + 8).unwrap_or(0) as usize;
        (p, &self.b[o..o + n * self.tam_v])
    }

    /// Bytes de cada vértice de `lote`.
    pub fn tam_v(&self) -> usize {
        self.tam_v
    }

    /// Flag 0x1000000 del modelo (u32 en +0x28 de la cabecera: flags del pmdl +0x0C; 0 en archivos antiguos): en
    /// batalla la luz es la de la cámara (`luz_camara`).
    pub fn luz_camara(&self) -> bool {
        u32_en(self.b, 40).unwrap_or(0) & 0x100_0000 != 0
    }

    /// Paleta de la seam.
    pub fn paleta_seam(&self) -> usize {
        u32_en(self.b, 20).unwrap_or(0) as usize
    }

    /// Normal del vértice seam `i` (coordenadas del juego).
    pub fn normal_seam(&self, i: usize) -> [f32; 3] {
        let at = self.seam + i * 12;
        let f = |k: usize| f32::from_le_bytes([self.b[at + k], self.b[at + k + 1], self.b[at + k + 2], self.b[at + k + 3]]);
        [f(0), f(4), f(8)]
    }

    /// Paleta `i`: 256 x ABGR8888.
    pub fn paleta(&self, i: usize) -> &'a [u8] {
        let i = i.min(self.npal - 1);
        &self.b[self.pal + i * 1024..self.pal + (i + 1) * 1024]
    }

    /// (ancho, alto, psm 0 = T4 / 1 = T8, píxeles) de la rampa.
    pub fn rampa(&self) -> (u16, u16, u32, &'a [u8]) {
        let px = (self.ancho as usize * self.alto as usize) >> (1 - self.psm as usize);
        (self.ancho, self.alto, self.psm, &self.b[self.rampa..self.rampa + px])
    }
}

/// Quita de un modelo recién cargado lo que ya no se lee (modelo.rs `cargar_en`): el sitio de los vértices de 28 y 32 B
/// que dejan libre `a_tiras`, `a_16` y `a_ligera`. Los trozos que se usan (`tramos`) pasan seguidos y en el mismo orden a
/// la arena del luchador, cada uno en la misma posición módulo 16, y los desplazamientos se reescriben.
#[cfg_attr(not(target_os = "psp"), allow(dead_code))]
pub mod compactar {
    /// Bytes [de, hasta) de la zona de trabajo que van a `a` en el destino; todos múltiplos de 16.
    #[derive(Clone, Copy, Default, Debug, PartialEq)]
    #[repr(C)]
    pub struct Tramo {
        de: u32,
        hasta: u32,
        a: u32,
    }

    /// Cabecera del BT3M (modelo.rs `CABECERA`).
    const CAB: usize = 48;

    fn r32(b: &[u8], o: usize) -> usize {
        u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as usize
    }
    fn r16(b: &[u8], o: usize) -> usize {
        u16::from_le_bytes([b[o], b[o + 1]]) as usize
    }
    fn w32(b: &mut [u8], o: usize, v: usize) {
        b[o..o + 4].copy_from_slice(&(v as u32).to_le_bytes());
    }

    /// Fin de los vértices del lote de `nv` en `vo`: los de 16 bits, sus parámetros y la malla ligera con su cuenta.
    fn fin_lote(a: &[u8], vo: usize, nv: usize) -> usize {
        let p = crate::vertices16::pos_params(nv) + crate::vertices16::TAM_PARAMS;
        if p + 4 > nv * 28 { vo + p } else { vo + p + 4 + crate::sombra_simple::bytes(r32(a, vo + p) as u32) }
    }

    /// Los trozos que se leen del modelo de `a` (BT3M validado, tras `a_ligera`), de su sombra (`sombra`, `sombra_len`; 0 =
    /// no hay) y de su cara (`boca`: principio y fin), en `t`: (cuántos, bytes que ocupan juntos). None si no caben en `t`.
    pub fn tramos(a: &[u8], sombra: usize, sombra_len: usize, boca: (usize, usize), t: &mut [Tramo])
        -> Option<(usize, usize)> {
        let mut n = 0;
        let mut poner = |de: usize, hasta: usize| {
            if hasta > de {
                *t.get_mut(n)? = Tramo { de: (de & !15) as u32, hasta: ((hasta + 15) & !15) as u32, a: 0 };
                n += 1;
            }
            Some(())
        };
        let (ntex, nlotes) = (r32(a, 8), r32(a, 12));
        let lotes = CAB + ntex * 16;
        poner(0, lotes + nlotes * 16)?;
        poner(r32(a, 24), r32(a, 24) + r32(a, 20) * 32)?;
        for i in 0..ntex {
            let o = CAB + i * 16;
            let (pal, px) = (r32(a, o + 4), r32(a, o + 8));
            poner(pal, pal + 64)?;
            poner(px, px + r16(a, o) * r16(a, o + 2) / 2)?;
        }
        for l in 0..nlotes {
            let (nv, vo) = (r32(a, lotes + l * 16 + 4), r32(a, lotes + l * 16 + 8));
            if nv > 0 {
                poner(vo, fin_lote(a, vo, nv))?;
            }
        }
        if r32(a, 4) == 3 {
            // vértices seam, índices y, alineada a 16, su textura (u32)
            let so = r32(a, 0x2C);
            poner(so, ((so + r32(a, 0x24) * crate::seam::TAM_V + r32(a, 0x28) * 6 + 15) & !15) + 4)?;
        }
        if sombra_len > 0 {
            let s = &a[sombra..];
            poner(sombra, sombra + 48 + nlotes * 12)?;
            for l in 0..nlotes {
                let (nv, o) = (r32(s, 48 + l * 12 + 4), r32(s, 48 + l * 12 + 8));
                poner(sombra + o, sombra + o + nv * crate::vertices16::TAM_SOMBRA)?;
            }
            let (seam, rampa, pal) = (r32(s, super::SEAM), r32(s, 32), r32(s, 36));
            poner(sombra + seam, sombra + seam + r32(s, 16) * 12)?;
            poner(sombra + rampa, sombra + rampa + ((r16(s, 24) * r16(s, 26)) >> (1 - r32(s, 28).min(1))))?;
            poner(sombra + pal, sombra + pal + r32(s, 12) * 1024)?;
        }
        poner(boca.0, boca.1)?;
        t[..n].sort_unstable_by_key(|x| x.de);
        // se juntan los que se tocan y se reparten seguidos
        let (mut k, mut total) = (0, 0);
        for i in 0..n {
            let x = t[i];
            if k > 0 && x.de <= t[k - 1].hasta {
                t[k - 1].hasta = t[k - 1].hasta.max(x.hasta);
            } else {
                t[k] = x;
                k += 1;
            }
        }
        for x in t[..k].iter_mut() {
            x.a = total;
            total += x.hasta - x.de;
        }
        Some((k, total as usize))
    }

    /// Dónde queda el byte `p` de la zona de trabajo; el de un hueco, donde empieza el trozo siguiente.
    pub fn nuevo(t: &[Tramo], p: usize) -> usize {
        let i = t.partition_point(|x| x.hasta as usize <= p);
        match (t.get(i), t.last()) {
            (Some(x), _) => x.a as usize + p.saturating_sub(x.de as usize),
            (None, Some(x)) => (x.a + x.hasta - x.de) as usize,
            _ => 0,
        }
    }

    /// Reescribe los desplazamientos del modelo y de su sombra (que son desde el principio de la sombra). Un lote sin
    /// vértices no se lee: queda en 0.
    pub fn reescribir(a: &mut [u8], sombra: usize, sombra_len: usize, t: &[Tramo]) {
        let (ntex, nlotes) = (r32(a, 8), r32(a, 12));
        let lotes = CAB + ntex * 16;
        let mut cambiar = |o: usize, base: usize, vale: bool| {
            let v = if vale { nuevo(t, base + r32(a, o)) - nuevo(t, base) } else { 0 };
            w32(a, o, v);
        };
        cambiar(24, 0, true);
        for i in 0..ntex {
            cambiar(CAB + i * 16 + 4, 0, true);
            cambiar(CAB + i * 16 + 8, 0, true);
        }
        if sombra_len > 0 {
            for o in [super::SEAM, 32, 36] {
                cambiar(sombra + o, sombra, true);
            }
        }
        for l in 0..nlotes {
            let hay = r32(a, lotes + l * 16 + 4) > 0;
            let v = if hay { nuevo(t, r32(a, lotes + l * 16 + 8)) } else { 0 };
            w32(a, lotes + l * 16 + 8, v);
            if sombra_len > 0 {
                let o = sombra + 48 + l * 12 + 8;
                let v = if hay { nuevo(t, sombra + r32(a, o)) - nuevo(t, sombra) } else { 0 };
                w32(a, o, v);
            }
        }
        if r32(a, 4) == 3 {
            let v = nuevo(t, r32(a, 0x2C));
            w32(a, 0x2C, v);
        }
    }

    /// Copia los trozos a `d`.
    pub fn copiar(a: &[u8], d: &mut [u8], t: &[Tramo]) {
        for x in t {
            let (de, hasta, n) = (x.de as usize, x.hasta as usize, x.a as usize);
            d[n..n + hasta - de].copy_from_slice(&a[de..hasta]);
        }
    }

    #[cfg(test)]
    mod pruebas {
        use super::*;

        /// BT3M v3 con una textura 32x16, dos lotes (el segundo sin vértices), seam y su BT3S, con huecos entre todo.
        fn modelo() -> (Vec<u8>, usize, usize) {
            let mut a: Vec<u8> = (0..8192).map(|i| (i * 13 + i / 256) as u8).collect();
            for (o, v) in [(4, 3), (8, 1), (12, 2), (20, 2), (24, 128), (0x24, 2), (0x28, 1), (0x2C, 2048),
                (48, 32 | 16 << 16), (52, 256), (56, 512), (64, 0), (68, 10), (72, 1028), (76, 0), (80, 0), (84, 0), (88, 1500)] {
                w32(&mut a, o, v);
            }
            // el lote: 10 vértices, parámetros en 140 y malla ligera de 3 vértices en 160
            w32(&mut a, 1028 + 160, 3);
            let s = 4096;
            for (o, v) in [(8, 2), (12, 1), (16, 2), (20, 0), (24, 256 | 1 << 16), (28, 1), (32, 1024), (36, 1536), (44, 800),
                (48, 0), (52, 10), (56, 96), (60, 0), (64, 0), (68, 640)] {
                w32(&mut a, s + o, v);
            }
            (a, s, 2560)
        }

        #[test]
        fn se_lee_lo_mismo_con_los_desplazamientos_nuevos() {
            let (a, s, sl) = modelo();
            let mut t = [Tramo::default(); 32];
            let (k, total) = tramos(&a, s, sl, (7008, 7100), &mut t).unwrap();
            let t = &t[..k];
            assert!(total < 5000 && total % 16 == 0);
            let (mut b, mut d) = (a.clone(), vec![0u8; total]);
            reescribir(&mut b, s, sl, t);
            copiar(&b, &mut d, t);
            let igual = |v: usize, n: usize, largo: usize| {
                assert_eq!(v % 16, n % 16);
                assert!(a[v..v + largo] == d[n..n + largo], "{v} -> {n}");
            };
            igual(128, r32(&d, 24), 64);
            igual(256, r32(&d, 52), 64);
            igual(512, r32(&d, 56), 256);
            igual(1028, r32(&d, 72), 164 + 30);
            assert_eq!((r32(&d, 84), r32(&d, 88)), (0, 0));
            igual(2048, r32(&d, 0x2C), 2 * crate::seam::TAM_V + 6);
            let z = nuevo(t, s);
            igual(s + 1024, z + r32(&d, z + 32), 256);
            igual(s + 1536, z + r32(&d, z + 36), 1024);
            igual(s + 800, z + r32(&d, z + 44), 24);
            igual(s + 96, z + r32(&d, z + 56), 160);
            igual(7008, nuevo(t, 7008), 92);
            assert_eq!(nuevo(t, 7104), total);
        }

        #[test]
        fn sin_sitio_en_la_lista_none() {
            let (a, s, sl) = modelo();
            assert_eq!(tramos(&a, s, sl, (0, 0), &mut [Tramo::default(); 4]), None);
            // sin sombra ni boca ocupa menos
            let mut t = [Tramo::default(); 32];
            let con = tramos(&a, s, sl, (7008, 7100), &mut t).unwrap().1;
            assert!(tramos(&a, 0, 0, (0, 0), &mut t).unwrap().1 < con);
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn las_normales_seam_no_dependen_de_las_tiras() {
        let mut b = bt3s(2, 6);
        // dos normales tras los vértices: se hace sitio delante de la paleta
        let fin = ((48 + 2 * 12 + 15) & !15) + 2 * 6 * 32;
        b.splice(fin..fin, [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 0.0, 0.0].iter().flat_map(|x| x.to_le_bytes()));
        for (o, v) in [(16, 2u32), (32, fin as u32 + 32 + 1024), (36, fin as u32 + 32)] {
            b[o..o + 4].copy_from_slice(&v.to_le_bytes());
        }
        assert_eq!(Sombra::leer(&b, 2, &|_| 6, 2).expect("archivo").normal_seam(1), [4.0, 5.0, 6.0]);
        preparar(&mut b, 2);
        // a_tiras: el último lote pasa de 6 a 4 vértices
        b[48 + 12 + 4..48 + 12 + 8].copy_from_slice(&4u32.to_le_bytes());
        let s = Sombra::leer(&b, 2, &|i| [6, 4][i], 2).expect("en memoria");
        assert_eq!((s.normal_seam(0), s.normal_seam(1)), ([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]));
        assert_eq!((s.lote(1).1.len(), s.tam_v()), (4 * 16, 16));
    }

    #[test]
    fn color_de_la_silueta_de_gfxalphakey() {
        // entrada 0xF4 (param[3] = 0): 3F 3F FF con alfa 0x30 del PS2 = 0x60 en la PSP; ABGR
        assert_eq!(color_silueta(0), 0x60FF_3F3F);
        // entrada 0xF7: FF 00 00
        assert_eq!(color_silueta(3), 0x6000_00FF);
        // fuera de la tabla (0xFF y más): transparente
        assert_eq!(color_silueta(11), 0);
    }

    #[test]
    fn silueta_solo_con_la_camara_chocando_y_sin_la_bandera_12d() {
        // cámara dentro de la caja × 2.2 pero sin choque con el escenario: el original no pone CHECK_NEAR
        assert!(!silueta(true, false, false));
        // dentro y con choque: silueta
        assert!(silueta(true, true, false));
        // fuera de la caja: nunca
        assert!(!silueta(false, true, false));
        // con la bandera 0x12D (cinemática del rush, transformación): nunca
        assert!(!silueta(true, true, true));
    }

    fn cerca(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    #[test]
    fn tabla_como_el_original() {
        assert_eq!(tabla_contorno(0), 0x80);
        assert_eq!(tabla_contorno(1), 8);
        assert_eq!(tabla_contorno(3), 24);
        assert_eq!(tabla_contorno(32), 0x80);
        assert_eq!(tabla_contorno(255), 0);
    }

    #[test]
    fn alfa_ordena_como_la_tabla() {
        // números del original: nada 255, jugador 1, rival 2; el alfa del port debe ordenarse igual que su tabla
        let pares = [(ALFA_NADA, 255u8), (alfa_objeto(0), 1), (alfa_objeto(1), 2)];
        for &(a, ia) in pares.iter() {
            for &(b, ib) in pares.iter() {
                let borde = tabla_contorno(ia) > tabla_contorno(ib);
                assert_eq!(a > b, borde);
                // un píxel ya oscurecido (alfa + 1) sigue ordenado igual como vecino
                if a != b {
                    assert_eq!(a > b + 1, borde);
                }
            }
        }
        assert_eq!(ALFA_NADA, 0); // el HUD espera el alfa a 0 (interfaz/hud.rs)
    }

    // proyección sencilla para las pruebas: clip = (x, y, z, z) (w = distancia), foco 240 / 136 px
    fn mvp_simple() -> [[f32; 4]; 4] {
        [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 1.0], [0.0, 0.0, 0.0, 0.0]]
    }

    #[test]
    fn rect_pantalla_rodea_la_esfera() {
        // esfera de radio 0.5 a 5 m en el centro: 0.5 / 5 · 240 = 24 px a cada lado en x, 13.6 en y (más 2 de margen)
        let r = rect_pantalla(&mvp_simple(), 240.0, 136.0, [([0.0, 0.0, 5.0], 0.5)].into_iter()).unwrap();
        assert!(r[0] <= 240 - 24 && r[2] >= 240 + 24, "{r:?}");
        assert!(r[1] <= 136 - 13 && r[3] >= 136 + 14, "{r:?}");
        assert!(r[2] - r[0] < 70 && r[3] - r[1] < 45, "{r:?}");
    }

    #[test]
    fn rect_pantalla_fuera_y_cercano() {
        // a un lado, fuera de la pantalla: nada
        assert_eq!(rect_pantalla(&mvp_simple(), 240.0, 136.0, [([50.0, 0.0, 5.0], 0.5)].into_iter()), None);
        // cruza el plano cercano: toda la pantalla
        assert_eq!(rect_pantalla(&mvp_simple(), 240.0, 136.0, [([0.0, 0.0, 0.3], 0.5)].into_iter()),
                   Some([0, 0, 480, 272]));
        // sin esferas: nada
        assert_eq!(rect_pantalla(&mvp_simple(), 240.0, 136.0, core::iter::empty()), None);
        // recortado a la pantalla
        let r = rect_pantalla(&mvp_simple(), 240.0, 136.0, [([5.0, 0.0, 5.0], 1.0)].into_iter()).unwrap();
        assert_eq!(r[2], 480);
    }

    #[test]
    fn lo_de_detras_de_la_camara_no_ocupa_pantalla() {
        let m = mvp_simple();
        let w = |z: f32| m[2][3] * z + m[3][3];
        // a 10 m a la espalda
        let z = [10.0f32, -10.0].into_iter().find(|&z| w(z) < -5.0).unwrap();
        assert_eq!(rect_pantalla(&m, 1.08, 1.92, [([0.0, 0.0, z], 1.0)].into_iter()), None);
        let delante = rect_pantalla(&m, 1.08, 1.92, [([0.0, 0.0, -z], 1.0)].into_iter());
        assert!(delante.is_some_and(|r| r != [0, 0, 480, 272]));
        // con algo delante, solo cuenta eso
        assert_eq!(rect_pantalla(&m, 1.08, 1.92, [([0.0, 0.0, -z], 1.0), ([0.0, 0.0, z], 1.0)].into_iter()), delante);
        let una = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
        let f = filas(&m, &una);
        let r = caja_pantalla(&f, [0.0, 0.0, z], [1.0; 3]).unwrap();
        assert_eq!(caja_a_rect(r, [0, 0, 480, 272]), None);
        // la que toca la cámara sigue siendo toda la pantalla
        assert_eq!(caja_pantalla(&f, [0.0; 3], [1.0; 3]), None);
    }

    #[test]
    fn rect_contorno_lee_solo_dentro_de_la_pantalla() {
        // el vecino (x + dx, y + dy) de las esquinas del rectángulo cae dentro de 480 x 272: fuera hay otro búfer
        // (fila 272) o columnas 480..511 sin limpiar
        for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let [x0, y0, x1, y1] = rect_contorno(dx, dy);
            assert!(x0 + dx >= 0 && x1 - 1 + dx <= 479, "dx {dx}");
            assert!(y0 + dy >= 0 && y1 - 1 + dy <= 271, "dy {dy}");
            // y cubre el resto de la pantalla
            assert_eq!(x1 - x0, 480 - dx.abs());
            assert_eq!(y1 - y0, 272 - dy.abs());
        }
    }

    #[test]
    fn luz_batalla_lado_de_la_camara() {
        let l = luz_batalla([0.0, 1.6, 5.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]);
        assert!(cerca(l[0], 0.5762) && cerca(l[1], 0.0) && cerca(l[2], 0.8173), "{:?}", l);
    }

    #[test]
    fn luz_fija_unitaria() {
        let l = luz_fija();
        assert!(cerca(l[0] * l[0] + l[1] * l[1] + l[2] * l[2], 1.0));
        assert!(l[2] > 0.9);
    }

    #[test]
    fn u_sombra_extremos() {
        // la luz se niega (Mtx_MakeNormalLight): de cara a la luz, u = 0 (rampa 255 - x: índice 255, nada que restar)
        assert_eq!(u_sombra([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]), 0.0);
        assert_eq!(u_sombra([0.0, 0.0, -1.0], [0.0, 0.0, 1.0]), 1.0);
        assert_eq!(u_sombra([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]), 0.5);
    }

    /// BT3S sintético: `nl` lotes de `nv` vértices, 1 paleta, sin seam.
    fn bt3s(nl: usize, nv: usize) -> std::vec::Vec<u8> {
        let tab = (48 + nl * 12 + 15) & !15;
        let opal = tab + nl * nv * 32;
        let orampa = opal + 1024;
        let mut b = std::vec![0u8; orampa + 256];
        b[0..4].copy_from_slice(b"BT3S");
        let w = |b: &mut [u8], at: usize, v: u32| b[at..at + 4].copy_from_slice(&v.to_le_bytes());
        w(&mut b, 4, 1);
        w(&mut b, 8, nl as u32);
        w(&mut b, 12, 1);
        b[24..26].copy_from_slice(&256u16.to_le_bytes());
        b[26..28].copy_from_slice(&1u16.to_le_bytes());
        w(&mut b, 28, 1);
        w(&mut b, 32, orampa as u32);
        w(&mut b, 36, opal as u32);
        for i in 0..nl {
            w(&mut b, 48 + i * 12, 0);
            w(&mut b, 48 + i * 12 + 4, nv as u32);
            w(&mut b, 48 + i * 12 + 8, (tab + i * nv * 32) as u32);
        }
        b[orampa] = 255;
        b
    }

    #[test]
    fn leer_rechaza_lotes_distintos() {
        let b = bt3s(2, 3);
        assert!(Sombra::leer(&b, 3, &|_| 3, 0).is_none());
        assert!(Sombra::leer(&b, 2, &|i| if i == 1 { 6 } else { 3 }, 0).is_none());
        assert!(Sombra::leer(&b, 2, &|_| 3, 4).is_none());
        let mut c = b.clone();
        c[48 + 12 + 8..48 + 12 + 12].copy_from_slice(&(b.len() as u32).to_le_bytes());
        assert!(Sombra::leer(&c, 2, &|_| 3, 0).is_none());
        let mut d = b.clone();
        d[36..40].copy_from_slice(&(b.len() as u32 - 100).to_le_bytes());
        assert!(Sombra::leer(&d, 2, &|_| 3, 0).is_none());
        assert!(Sombra::leer(&b[..40], 2, &|_| 3, 0).is_none());
    }

    #[test]
    fn piel_normal_mezcla_la_rotacion_sin_traslacion() {
        let id = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [5.0, 6.0, 7.0, 1.0]];
        // giro de 90 grados en y (columnas): x -> -z
        let gy = [[0.0, 0.0, -1.0, 0.0], [0.0, 1.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0], [9.0, 9.0, 9.0, 1.0]];
        assert_eq!(piel_normal(&id, &gy, 1.0, [1.0, 0.0, 0.0]), [1.0, 0.0, 0.0]);
        assert_eq!(piel_normal(&id, &gy, 0.0, [1.0, 0.0, 0.0]), [0.0, 0.0, -1.0]);
        assert_eq!(piel_normal(&id, &gy, 0.5, [1.0, 0.0, 0.0]), [0.5, 0.0, -0.5]);
    }

    #[test]
    fn luz_camara_es_el_adelante_de_la_camara() {
        // desde la cámara hacia donde mira, normalizada (lo contrario de luz_batalla, que va hacia la cámara)
        assert_eq!(luz_camara([0.0, 1.0, 5.0], [0.0, 1.0, 1.0]), [0.0, 0.0, -1.0]);
        assert_eq!(luz_camara([3.0, 0.0, 0.0], [0.0, 0.0, 0.0]), [-1.0, 0.0, 0.0]);
    }

    #[test]
    fn flag_luz_camara_del_bt3s() {
        let mut b = bt3s(1, 3);
        assert!(!Sombra::leer(&b, 1, &|_| 3, 0).expect("bueno").luz_camara());
        b[40..44].copy_from_slice(&0x0100_0000u32.to_le_bytes());
        assert!(Sombra::leer(&b, 1, &|_| 3, 0).expect("bueno").luz_camara());
        b[40..44].copy_from_slice(&0x0080_0000u32.to_le_bytes());
        assert!(!Sombra::leer(&b, 1, &|_| 3, 0).expect("bueno").luz_camara());
    }

    #[test]
    fn leer_acepta_el_bueno() {
        let b = bt3s(2, 3);
        let s = Sombra::leer(&b, 2, &|_| 3, 0).expect("bueno");
        assert_eq!(s.lote(1).0, 0);
        assert_eq!(s.lote(1).1.len(), 3 * 32);
        assert_eq!(s.paleta(0).len(), 1024);
        let (an, al, psm, px) = s.rampa();
        assert_eq!((an, al, psm, px.len(), px[0]), (256, 1, 1, 256, 255));
    }
}
