//! Emisor de partículas del juego: tipo 5 de los paquetes de efectos (módulo EftPtcl, src/battle/eft_u_b.c).
//! Lo crean los conjuntos de emisores (graficos/carga.rs, EftEmit_SpawnType5). Cada emisor lleva sus dos bloques de
//! definición (EftUPtclDef / EftUPtclDef2, include/battle/eft_u.h) y una textura de la hoja de su grupo; las
//! partículas salen de una reserva común de 500 (EftPtcl_AllocPtcl).
//!
//! Se simula en coordenadas del juego (y hacia abajo; G = (10 x, -10 y, -10 z) del mundo del port), 30 pasos por
//! segundo. Matrices de vector fila como libvu0 (Mtx_RotateX/Y/Z(dst, src, a) = src x R).
//!
//! Diferencias: generador aleatorio propio (el juego usa rand() de libc); las formas 1 y 2 (sprites en pantalla,
//! EftGfx_DrawSprite / EftPrim_DrawQuadDepth) se dibujan como cuadros orientados a la cámara del mismo tamaño en el
//! mundo; las capas 2 / 3 (contexto 2 del GS: resta / Cd · (1 + As)) se aproximan como mezcla normal / aditiva; sin
//! ordenar por profundidad. BtlScene_IsEffectStopped / IsEffectHidden no se portan (siempre activos); sí
//! BtlScene_IsCharInView (`a_la_vista`): lo que lleva la flag FRONT solo sale en la vista de su dueño.

pub type V3 = [f32; 3];

/// BtlScene_IsCharInView de cada luchador (0 jugador, 1 rival), con una pantalla: BtlCharApi_IsCamShown
/// (btl_char_api.c:641). Lo pone el bucle principal en cada cuadro con `poner_vista`.
static mut A_LA_VISTA: [bool; 2] = [true, false];
/// BtlCharApi_IsInClashA de cada uno (choque de rayos) y EftCam_IsActive (la animación de cámara de una técnica).
static mut EN_CHOQUE: bool = false;
static mut CAMARA_TEC: bool = false;

/// Qué cámara se ve. `choque_a`: choque de rayos; `choque_bc`: 0xFA / 0xFC; `demo`: animación de cámara de una técnica;
/// `prioridad`: BtlCharApi_HasCamPriority de cada lado.
pub fn poner_vista(choque_a: bool, choque_bc: bool, demo: bool, prioridad: [bool; 2]) {
    let v = if choque_a || choque_bc { [false; 2] } else if demo { [true; 2] } else { match prioridad {
        [true, false] => [true, false],
        [false, true] => [false, true],
        // sin prioridad de ninguno (o de los dos), la vista es la del jugador (BtlCam_GetDefaultView)
        _ => [true, false],
    } };
    unsafe { (A_LA_VISTA, EN_CHOQUE, CAMARA_TEC) = (v, choque_a, demo) }
}

/// El lado dueño de un conjunto de emisores (los CONJ_* de main.rs: 30 en adelante y 24, los del rival).
pub fn lado_de(conj: usize) -> usize {
    (conj >= 30 || conj == 24) as usize
}

/// BtlScene_IsCharInView del dueño de una parte, por su `hoja` ((conjunto << 16) | entrada).
pub fn a_la_vista(hoja: usize) -> bool {
    let v = unsafe { A_LA_VISTA };
    match hoja >> 16 {
        // las chispas y la transformación valen para los dos lados: con que se vea alguno
        20 | 21 => v[0] || v[1],
        c => v[lado_de(c)],
    }
}

pub fn en_choque() -> bool {
    unsafe { EN_CHOQUE }
}

pub fn camara_tec() -> bool {
    unsafe { CAMARA_TEC }
}
const PI: f32 = core::f32::consts::PI;
pub const MAX_PTCL: usize = 500;
pub const MAX_EMISORES: usize = 60;
const NIL: u16 = u16::MAX;

pub fn sum(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn res(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn esc(a: V3, k: f32) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn punto(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cruz(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
/// Alfa del vértice (escala del GS: 0x80 = 1) de una partícula aditiva, repartido en dos pasadas de 0..255.
/// En el GS el alfa de la mezcla es alfa de la textura × alfa del vértice / 128 y, con la mezcla aditiva
/// (Cs × As + Cd), un vértice por encima de 0x80 da más de 1× la textura (hasta casi 2×). El GE recorta el alfa a
/// 1, así que la parte por encima de 0x80 va en una segunda pasada: la suma de las dos es la misma que en el PS2.
pub fn alfa_aditiva(a: f32) -> (u32, u32) {
    let a = if a > 0.0 { a as u32 } else { 0 };
    ((a * 2).min(255), (a.saturating_sub(128) * 2).min(255))
}
/// Capa 3 de la tabla de orden: ALPHA_2 = 0x49, Cd × (1 + As), con As = alfa de la textura × `a` / 128, recortado a 255,
/// entre 128. El GE hace Cd × (1 + Cs) con el color de la fuente, que no pasa de 1: se dibuja con una paleta gris.
/// Devuelve las pasadas (una si As no pasa de 1 en `a_max`, el mayor alfa de la paleta; si no, dos iguales, cuyo
/// producto es 1 + As) y el gris de un color de alfa `a_tex`.
pub fn pasadas_multiplica(a: f32, a_max: u32) -> usize {
    if a <= 0.0 || a_max == 0 { 0 } else if a * a_max as f32 <= 16384.0 { 1 } else { 2 }
}
pub fn gris_multiplica(a: f32, a_tex: u32, pasadas: usize) -> u32 {
    let s = (a.max(0.0) * a_tex as f32 / 128.0).min(255.0) / 128.0;
    ((if pasadas == 2 { crate::sqrt(1.0 + s) - 1.0 } else { s }) * 255.0 + 0.5).min(255.0) as u32
}
/// Capa 3 en un dibujo con el alfa por vértice (partículas y sprites): el gris de la paleta para el alfa 0x80, con el alfa
/// de la textura `t` como lo guarda BT3T (0..255, el doble que en el GS); el vértice lo escala (`color_capa`).
pub fn gris_capa3(t: u32) -> u32 {
    (t * 255 + 128) / 256
}

/// El color de un vértice (rgb ya empaquetado, alfa `a` con 0x80 = 1) según su capa, en una o dos pasadas (0 = sin ella).
/// Capas 1 y 2: `alfa_aditiva`. Capa 3: gris `a`, que con el doble del GE es a / 128; el GE recorta As a 1.
pub fn color_capa(capa: u8, rgb: u32, a: f32) -> [u32; 2] {
    let c8 = (a.max(0.0) as u32).min(255);
    match capa {
        3 => [if c8 == 0 { 0 } else { 0xff00_0000 | c8 * 0x01_0101 }, 0],
        1 | 2 => {
            let (a1, a2) = alfa_aditiva(a);
            [a1, a2].map(|x| if x == 0 { 0 } else { rgb | x << 24 })
        }
        _ => [if c8 == 0 { 0 } else { rgb | (c8 * 2).min(255) << 24 }, 0],
    }
}

/// Un vértice en coordenadas del juego con el producto proyección × vista del port (columnas): coordenadas de recorte.
pub fn a_recorte(pv: &[[f32; 4]; 4], g: &V3) -> [f32; 4] {
    let v = [g[0] * 0.1, -g[1] * 0.1, -g[2] * 0.1];
    core::array::from_fn(|f| pv[0][f] * v[0] + pv[1][f] * v[1] + pv[2][f] * v[2] + pv[3][f])
}

/// La prueba de Vu0Cur_ProjectPoints para un vértice en coordenadas del juego: delante de la cámara y dentro de la
/// banda de guarda (±2048 píxeles del centro, la mitad de los 4096 del GS con la pantalla centrada en 2048).
pub fn proyectable(pv: &[[f32; 4]; 4], g: &V3) -> bool {
    let c = a_recorte(pv, g);
    c[3] > 0.0 && (c[0] / c[3] * 240.0).abs() < 2048.0 && (c[1] / c[3] * 136.0).abs() < 2048.0
}

/// Lo que el GE dibuja sin recortar: `proyectable` y más allá del plano cercano. El GS no tiene plano cercano: un vértice entre el ojo y
/// ese plano pasa la prueba del juego, pero el GE quita el triángulo entero y del cuadro quedaba la otra mitad, con un borde recto.
pub fn cabe_en_el_ge(pv: &[[f32; 4]; 4], g: &V3) -> bool {
    let c = a_recorte(pv, g);
    c[2] > -c[3] && c[3] > 0.0 && c[0].abs() * 240.0 < 2048.0 * c[3] && c[1].abs() * 136.0 < 2048.0 * c[3]
}

/// Los planos de `cabe_en_el_ge`: (normal, distancia, largo de la normal), en coordenadas del juego. Dentro: positivo.
pub struct Cabida([(V3, f32, f32); 6]);

impl Cabida {
    pub fn de(pv: &[[f32; 4]; 4]) -> Cabida {
        // fila de recorte `f` por `a` más la de w por `b`
        let plano = |f: usize, a: f32, b: f32| {
            let k = |c: usize| pv[c][f] * a + pv[c][3] * b;
            let n = [k(0) * 0.1, k(1) * -0.1, k(2) * -0.1];
            // un pelo más larga: lo que se redondea nunca da por dentro algo que está fuera
            (n, k(3), crate::sqrt(punto(n, n)) * 1.001)
        };
        Cabida([plano(2, 1.0, 1.0), plano(3, 0.0, 1.0), plano(0, 240.0, 2048.0), plano(0, -240.0, 2048.0), plano(1, 136.0, 2048.0),
            plano(1, -136.0, 2048.0)])
    }
    /// ¿Cumple `cabe_en_el_ge` todo lo que está a menos de `r` de `c`? Si dice que no, hay que mirar punto por punto.
    #[inline]
    pub fn esfera(&self, c: &V3, r: f32) -> bool {
        let r = r + 0.01;
        self.0.iter().all(|(n, d, l)| punto(*n, *c) + d > l * r + d.abs() * 1e-4)
    }
}

/// Los ejes x (derecha) e y (abajo) de la pantalla en coordenadas del juego, de proyección × vista. EftGfx_DrawSprite
/// (eft_a.c) y EftPrim_DrawQuadDepth (eft_b.c) dibujan el cuadro paralelo a la pantalla, no perpendicular a la línea
/// del ojo a su centro: de cerca y descentrado, así inclinado, una esquina acababa detrás de la cámara.
pub fn ejes_pantalla(pv: &[[f32; 4]; 4]) -> [V3; 2] {
    let fila = |f: usize| norm([pv[0][f], -pv[1][f], -pv[2][f]]);
    [fila(0), esc(fila(1), -1.0)]
}

/// Ventana de `recortar_cuadro`, en veces la pantalla (la banda de guarda del GE llega a unas 7).
pub const MARGEN_RECORTE: f32 = 2.0;

/// EftGfx_DrawPolyScaledZ (eft_a.c): los triángulos `tris` de un cuadro recortados contra los cinco planos de la vista
/// (arriba, abajo, izquierda, derecha y cerca; ClipPoly_ClipPlane, vu0_b_c.c) y repartidos en abanico. El GE no lo hace:
/// descarta el triángulo que se sale de su banda de guarda. Devuelve los vértices escritos (posición del juego y uv;
/// de 3 en 3, hasta 36: cinco planos dejan 8 esquinas por triángulo). Los cuatro planos laterales van a `MARGEN_RECORTE`
/// veces la pantalla: la lista de los efectos se repite en el cuadro siguiente con la cámara ya movida (30 FPS de los
/// efectos) y un corte en el borde justo asomaba como una línea recta.
pub fn recortar_cuadro(pv: &[[f32; 4]; 4], q: &[V3; 4], uv: &[[f32; 2]; 4], tris: [[usize; 3]; 2],
    out: &mut [(V3, [f32; 2]); 36]) -> usize {
    let dist = |plano: usize, c: &[f32; 4]| match plano {
        0 => c[3] * MARGEN_RECORTE - c[1],
        1 => c[3] * MARGEN_RECORTE + c[1],
        2 => c[3] * MARGEN_RECORTE + c[0],
        3 => c[3] * MARGEN_RECORTE - c[0],
        _ => c[3] + c[2],
    };
    let r: [[f32; 4]; 4] = core::array::from_fn(|j| a_recorte(pv, &q[j]));
    // los planos que cortan algo: los demás dejan el polígono como está
    let mut cortan = 0u8;
    for plano in 0..5 {
        if !r.iter().all(|c| dist(plano, c) >= 0.0) {
            cortan |= 1 << plano;
        }
    }
    let mut listas = [[([0.0f32; 3], [0.0f32; 2], [0.0f32; 4]); 8]; 2];
    let mut n = 0;
    for t in tris {
        for (k, &j) in t.iter().enumerate() {
            listas[0][k] = (q[j], uv[j], r[j]);
        }
        let (mut na, mut cual) = (3, 0);
        for plano in (0..5).filter(|p| cortan & 1 << p != 0) {
            let (x, y) = listas.split_at_mut(1);
            let (a, b) = if cual == 0 { (&x[0], &mut y[0]) } else { (&y[0], &mut x[0]) };
            let mut nb = 0;
            for k in 0..na {
                let (x, y) = (&a[k], &a[if k + 1 == na { 0 } else { k + 1 }]);
                let (dx, dy) = (dist(plano, &x.2), dist(plano, &y.2));
                if dx >= 0.0 && nb < 8 {
                    b[nb] = *x;
                    nb += 1;
                }
                if (dx >= 0.0) != (dy >= 0.0) && nb < 8 {
                    let f = dx / (dx - dy);
                    b[nb] = (core::array::from_fn(|i| x.0[i] + (y.0[i] - x.0[i]) * f),
                        core::array::from_fn(|i| x.1[i] + (y.1[i] - x.1[i]) * f),
                        core::array::from_fn(|i| x.2[i] + (y.2[i] - x.2[i]) * f));
                    nb += 1;
                }
            }
            cual ^= 1;
            na = nb;
            if na < 3 {
                break;
            }
        }
        let a = &listas[cual];
        for k in 2..na.max(2) {
            for v in [&a[0], &a[k - 1], &a[k]] {
                out[n] = (v.0, v.1);
                n += 1;
            }
        }
    }
    n
}

/// Vec3_Normalize: un vector nulo da nulo (como en el PS2).
pub fn norm(a: V3) -> V3 {
    let l = crate::sqrt(punto(a, a));
    if l < 1e-20 { [0.0; 3] } else { esc(a, 1.0 / l) }
}

/// Matriz 3 x 3 de vector fila (v' = v x M).
pub type M3 = [[f32; 3]; 3];
pub const IDENT: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
fn sc(a: f32) -> (f32, f32) {
    unsafe { (psp::math::sinf(a), psp::math::cosf(a)) }
}
fn mul(m: &M3, r: &M3) -> M3 {
    let mut o = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            o[i][j] = m[i][0] * r[0][j] + m[i][1] * r[1][j] + m[i][2] * r[2][j];
        }
    }
    o
}
/// Mtx_RotateX(dst, m, a) = m x Rx.
pub fn rot_x(m: &M3, a: f32) -> M3 {
    let (s, c) = sc(a);
    mul(m, &[[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]])
}
pub fn rot_y(m: &M3, a: f32) -> M3 {
    let (s, c) = sc(a);
    mul(m, &[[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]])
}
pub fn rot_z(m: &M3, a: f32) -> M3 {
    let (s, c) = sc(a);
    mul(m, &[[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]])
}
/// Mtx_MulVec4 (sin traslación): v x M.
pub fn aplicar(m: &M3, v: V3) -> V3 {
    [v[0] * m[0][0] + v[1] * m[1][0] + v[2] * m[2][0], v[0] * m[0][1] + v[1] * m[1][1] + v[2] * m[2][1],
     v[0] * m[0][2] + v[1] * m[1][2] + v[2] * m[2][2]]
}
/// EftMath_WrapAngle: a -pi..pi.
pub fn envolver(mut a: f32) -> f32 {
    if !a.is_finite() {
        return 0.0;
    }
    while a > PI {
        a -= 2.0 * PI;
    }
    while a < -PI {
        a += 2.0 * PI;
    }
    a
}
pub fn asin(x: f32) -> f32 {
    let x = x.clamp(-1.0, 1.0);
    crate::batalla::atan2(x, crate::sqrt(1.0 - x * x))
}

/// Generador propio (el juego usa rand() de libc).
pub struct Azar(pub u32);
impl Azar {
    pub fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1103515245).wrapping_add(12345);
        ((self.0 >> 8) & 0xFFFF) as f32 / 65535.0
    }
    pub fn u(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1103515245).wrapping_add(12345);
        (self.0 >> 8) & 0x7FFF
    }
}

/// Lector de un bloque de definición del juego (bytes tal cual del paquete).
#[derive(Clone, Copy)]
pub struct Blk(pub &'static [u8]);
impl Blk {
    pub fn f(&self, o: usize) -> f32 {
        if o + 4 > self.0.len() {
            return 0.0;
        }
        f32::from_le_bytes([self.0[o], self.0[o + 1], self.0[o + 2], self.0[o + 3]])
    }
    pub fn b(&self, o: usize) -> u8 {
        self.0.get(o).copied().unwrap_or(0)
    }
    pub fn i16(&self, o: usize) -> i16 {
        if o + 2 > self.0.len() {
            return 0;
        }
        i16::from_le_bytes([self.0[o], self.0[o + 1]])
    }
    pub fn u32(&self, o: usize) -> u32 {
        if o + 4 > self.0.len() {
            return 0;
        }
        u32::from_le_bytes([self.0[o], self.0[o + 1], self.0[o + 2], self.0[o + 3]])
    }
}

/// EftUPtclCur: los valores actuales del emisor (una clave o dos mezcladas). Tiempos en cuadros, ángulos en radianes.
#[derive(Clone, Copy, Default)]
struct Cur {
    color: [f32; 4],
    color_range: [f32; 4],
    color_end: [f32; 4],
    color_end_range: [f32; 4],
    pulse_lo: [f32; 3],
    pulse_range: [f32; 3],
    pulse_time: f32,
    count: f32,
    count_range: f32,
    interval: f32,
    life: f32,
    life_range: f32,
    split: f32,
    speed: [f32; 3],
    speed_range: [f32; 3],
    width: [f32; 3],
    width_range: [f32; 3],
    height: [f32; 3],
    height_range: [f32; 3],
    width_pulse_lo: f32,
    width_pulse_range: f32,
    width_pulse_time: f32,
    height_pulse_lo: f32,
    height_pulse_range: f32,
    height_pulse_time: f32,
    drift: f32,
    gravity: f32,
    radius: f32,
    radius_range: f32,
    ring: f32,
    ring_range: f32,
    along: f32,
    cone_a: f32,
    cone_b: f32,
    roll: f32,
    roll_range: f32,
    start_dist: f32,
    start_dist_range: f32,
    flatten: f32,
    fade_in: f32,
    fade_out: f32,
    rot: f32,
    rot_range: f32,
    spin: f32,
    spin_range: f32,
    spin2: f32,
    spin2_range: f32,
    /// 1/pulse_time, 1/width_pulse_time, 1/height_pulse_time (se recalculan en `mezclar`, no en cada partícula).
    inv_pulse_time: f32,
    inv_width_pulse_time: f32,
    inv_height_pulse_time: f32,
}

/// Una partícula (EftUPtcl). Lo que lee el dibujo va delante y seguido: así son una o dos líneas de la caché, y no las cinco que ocupa.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Ptcl {
    flags: u32,
    next: u16,
    prev: u16,
    pos: V3,
    axis: V3,
    color: [f32; 4],
    u0: f32,
    v0: f32,
    width: f32,
    height: f32,
    rot: f32,
    age: f32,
    life: f32,
    split: f32,
    travel: V3,
    origin: V3,
    rel: V3,
    accel: V3,
    color_start: [f32; 4],
    color_delta: [f32; 4],
    fade_out_at: f32,
    fade_in: f32,
    fade_in_t: f32,
    fade_out: f32,
    fade_out_t: f32,
    /// Inversos precalculados al crearla (1/life, 1/split, 1/(life - split), 1/fade_in, 1/fade_out): mover_ptcls
    /// multiplica en vez de dividir en cada paso (la división de la FPU de la PSP cuesta mucho más que el producto).
    inv_life: f32,
    inv_split: f32,
    inv_resto: f32,
    inv_fade_in: f32,
    inv_fade_out: f32,
    spin: f32,
    speed_key: [f32; 3],
    width_key: [f32; 3],
    height_key: [f32; 3],
    speed: f32,
    width_pulse_t: f32,
    height_pulse_t: f32,
    color_pulse_t: f32,
    anim_t: f32,
}

// EftUPtcl.flags
const P_ALIVE: u32 = 0x1;
const P_FADED_IN: u32 = 0x2;
const P_FADED_OUT: u32 = 0x4;
const P_STAGE2: u32 = 0x8;
const P_WIDTH_DOWN: u32 = 0x10;
const P_HEIGHT_DOWN: u32 = 0x20;
const P_COLOR_DOWN: u32 = 0x40;
const P_REVERSE_SPIN: u32 = 0x80;
const P_DETACHED: u32 = 0x100;
const P_VISIBLE: u32 = 0x400;

// EftPtclWork.flags
const E_ALIVE: u32 = 0x1;
const E_STOPPING: u32 = 0x2;
const E_DEAD: u32 = 0x4;
const E_ENDLESS: u32 = 0x8;
const E_FRONT: u32 = 0x10;
const E_SHEET: u32 = 0x20;
const E_FLAG40: u32 = 0x40;
const E_LINGER: u32 = 0x100;
const E_FLIP: u32 = 0x200;

/// Argumento de EftPtcl_Create (EftEmitArgA).
pub struct Arg {
    pub pos: V3,
    pub dir: V3,
    pub tex_idx: usize,
    pub life: f32,
    pub size: f32,
    /// Hoja de texturas del grupo (índice de la entrada del conjunto) y los dos bloques de definición.
    pub hoja: usize,
    pub def: Blk,
    pub def2: Blk,
}

/// Un emisor (EftPtclWork).
#[derive(Clone, Copy)]
struct Emisor {
    flags: u32,
    pos: V3,
    dir: V3,
    tex_idx: usize,
    size: f32,
    hoja: usize,
    def: Blk,
    def2: Blk,
    cur: Cur,
    mtx: M3,
    ang: V3,
    spin: V3,
    head: u16,
    tail: u16,
    count: i32,
    frames: i32,
    du: f32,
    dv: f32,
    anim_frames: f32,
    inv_anim_frames: f32,
    life: f32,
    emit_timer: f32,
    start_delay: f32,
    stop_delay: f32,
    linger: f32,
    linger_init: f32,
    key_time: f32,
    key_dur: f32,
    key_split: f32,
    roll: f32,
}

static VACIO: [u8; 0] = [];

impl Emisor {
    const NUEVO: Emisor = Emisor {
        flags: 0, pos: [0.0; 3], dir: [0.0; 3], tex_idx: 0, size: 0.0, hoja: 0, def: Blk(&VACIO), def2: Blk(&VACIO),
        cur: Cur {
            color: [0.0; 4], color_range: [0.0; 4], color_end: [0.0; 4], color_end_range: [0.0; 4], pulse_lo: [0.0; 3],
            pulse_range: [0.0; 3], pulse_time: 0.0, count: 0.0, count_range: 0.0, interval: 0.0, life: 0.0,
            life_range: 0.0, split: 0.0, speed: [0.0; 3], speed_range: [0.0; 3], width: [0.0; 3], width_range: [0.0; 3],
            height: [0.0; 3], height_range: [0.0; 3], width_pulse_lo: 0.0, width_pulse_range: 0.0,
            width_pulse_time: 0.0, height_pulse_lo: 0.0, height_pulse_range: 0.0, height_pulse_time: 0.0, drift: 0.0,
            gravity: 0.0, radius: 0.0, radius_range: 0.0, ring: 0.0, ring_range: 0.0, along: 0.0, cone_a: 0.0,
            cone_b: 0.0, roll: 0.0, roll_range: 0.0, start_dist: 0.0, start_dist_range: 0.0, flatten: 0.0,
            fade_in: 0.0, fade_out: 0.0, rot: 0.0, rot_range: 0.0, spin: 0.0, spin_range: 0.0, spin2: 0.0,
            spin2_range: 0.0, inv_pulse_time: 0.0, inv_width_pulse_time: 0.0, inv_height_pulse_time: 0.0,
        },
        mtx: IDENT, ang: [0.0; 3], spin: [0.0; 3], head: NIL, tail: NIL, count: 0, frames: 0, du: 1.0, dv: 1.0,
        anim_frames: 0.0, inv_anim_frames: 0.0, life: 0.0, emit_timer: 0.0, start_delay: 0.0, stop_delay: 0.0, linger: 0.0,
        linger_init: 0.0, key_time: 0.0, key_dur: 0.0, key_split: 0.0, roll: 0.0,
    };

    fn vivo(&self) -> bool {
        self.flags & E_ALIVE != 0
    }
}

// Desplazamientos de EftUPtclDef / EftUPtclDef2 (include/battle/eft_u.h).
mod d {
    pub const FLAGS: usize = 0x000;
    pub const REVERSE: usize = 0x004;
    pub const SHAPE: usize = 0x005;
    pub const FLIP: usize = 0x006;
    pub const CENTRED: usize = 0x007;
    pub const ORIGIN: usize = 0x008;
    pub const ACCEL: usize = 0x009;
    pub const LAYER: usize = 0x00A;
    pub const COLS: usize = 0x00E;
    pub const ROWS: usize = 0x00F;
    pub const ANIM_TIME: usize = 0x010;
    pub const KEY_TIME: usize = 0x014;
    pub const KEY_SPLIT: usize = 0x018;
    pub const COUNT: usize = 0x01C; // s16[3]
    pub const COUNT_RANGE: usize = 0x022;
    pub const INTERVAL: usize = 0x028;
    pub const LIFE: usize = 0x034;
    pub const LIFE_RANGE: usize = 0x040;
    pub const SPLIT: usize = 0x04C;
    pub const SPEED: usize = 0x058; // [key][stage]
    pub const SPEED_RANGE: usize = 0x07C;
    pub const WIDTH: usize = 0x0A0;
    pub const WIDTH_RANGE: usize = 0x0C4;
    pub const HEIGHT: usize = 0x0E8;
    pub const HEIGHT_RANGE: usize = 0x10C;
    pub const WPULSE_LO: usize = 0x130;
    pub const WPULSE_HI: usize = 0x13C;
    pub const WPULSE_TIME: usize = 0x148;
    pub const HPULSE_LO: usize = 0x154;
    pub const HPULSE_HI: usize = 0x160;
    pub const HPULSE_TIME: usize = 0x16C;
    pub const DRIFT: usize = 0x178;
    pub const GRAVITY: usize = 0x184;
    pub const RADIUS: usize = 0x190;
    pub const RADIUS_RANGE: usize = 0x19C;
    pub const RING: usize = 0x1A8;
    pub const RING_RANGE: usize = 0x1B4;
    pub const ALONG: usize = 0x1C0;
    pub const CONE_A: usize = 0x1CC;
    pub const CONE_B: usize = 0x1D8;
    pub const ROLL: usize = 0x1E4;
    pub const ROLL_RANGE: usize = 0x1F0;
    pub const START_DIST: usize = 0x1FC;
    pub const START_DIST_RANGE: usize = 0x208;
    pub const FLATTEN: usize = 0x214;
    pub const FADE_IN: usize = 0x220;
    pub const FADE_OUT: usize = 0x22C;
    pub const ROT: usize = 0x238;
    pub const ROT_RANGE: usize = 0x244;
    pub const SPIN: usize = 0x250;
    pub const SPIN_RANGE: usize = 0x25C;
    pub const SPIN2: usize = 0x268;
    pub const SPIN2_RANGE: usize = 0x274;
    pub const ANG: usize = 0x280; // angX, angXRange, spinX, spinXRange, angY..., angZ...
    // EftUPtclDef2
    pub const D2_COLOR: usize = 0x00; // Vec4[3]
    pub const D2_COLOR_RANGE: usize = 0x30;
    pub const D2_COLOR_END: usize = 0x60;
    pub const D2_COLOR_END_RANGE: usize = 0x90;
    pub const D2_PULSE_R: usize = 0xC0; // [key][2]
    pub const D2_PULSE_G: usize = 0xD8;
    pub const D2_PULSE_B: usize = 0xF0;
    pub const D2_PULSE_TIME: usize = 0x108;
}

/// El módulo: emisores y la reserva de partículas (gEftPtcl + gEftPtclList).
pub struct Modulo {
    emisores: [Emisor; MAX_EMISORES],
    pool: [Ptcl; MAX_PTCL],
    next: usize,
    used: i32,
    pub azar: Azar,
}

impl Modulo {
    pub const fn nuevo() -> Modulo {
        const P: Ptcl = Ptcl {
            flags: 0, next: NIL, prev: NIL, travel: [0.0; 3], origin: [0.0; 3], rel: [0.0; 3], pos: [0.0; 3], axis: [0.0; 3],
            accel: [0.0; 3], u0: 0.0, v0: 0.0, color: [0.0; 4], color_start: [0.0; 4], color_delta: [0.0; 4],
            age: 0.0, life: 0.0, split: 0.0, fade_out_at: 0.0, fade_in: 0.0, fade_in_t: 0.0, fade_out: 0.0,
            fade_out_t: 0.0, inv_life: 0.0, inv_split: 0.0, inv_resto: 0.0, inv_fade_in: 0.0, inv_fade_out: 0.0,
            rot: 0.0, spin: 0.0, speed_key: [0.0; 3], width_key: [0.0; 3], height_key: [0.0; 3],
            speed: 0.0, width: 0.0, height: 0.0, width_pulse_t: 0.0, height_pulse_t: 0.0, color_pulse_t: 0.0,
            anim_t: 0.0,
        };
        Modulo { emisores: [Emisor::NUEVO; MAX_EMISORES], pool: [P; MAX_PTCL], next: 0, used: 0, azar: Azar(0x1357_9BDF) }
    }

    /// Emisores vivos (pruebas).
    #[allow(dead_code)]
    pub fn emisores_vivos(&self) -> usize {
        self.emisores.iter().filter(|e| e.flags & E_ALIVE != 0).count()
    }

    /// Resumen de las partículas vivas (pruebas): (cuántas, suma de las coordenadas, suma de anchos y altos).
    #[allow(dead_code)]
    pub fn resumen(&self) -> (u32, f32, f32) {
        let (mut n, mut p, mut t) = (0u32, 0.0f32, 0.0f32);
        for q in self.pool.iter().filter(|q| q.flags & P_ALIVE != 0) {
            n += 1;
            p += q.pos[0] + q.pos[1] + q.pos[2];
            t += q.width + q.height;
        }
        (n, p, t)
    }

    /// Borra todo (cambio de personaje, salida del test).
    pub fn vaciar(&mut self) {
        for e in self.emisores.iter_mut() {
            e.flags = 0;
            e.head = NIL;
            e.tail = NIL;
        }
        for p in self.pool.iter_mut() {
            p.flags = 0;
        }
        self.used = 0;
        self.next = 0;
    }

    /// Vacía solo lo que no es del conjunto `conj` (`hoja >> 16`): al cambiar de forma se recargan los archivos de la
    /// carga y de las técnicas, no el de la transformación (main.rs: cargar_carga / cargar_tecnicas).
    pub fn vaciar_salvo(&mut self, conj: usize) {
        for k in 0..self.emisores.len() {
            if self.emisores[k].flags != 0 && self.emisores[k].hoja >> 16 != conj {
                self.liberar_todas(k);
                self.emisores[k].flags = 0;
            }
        }
    }

    // ------------------------------------------------------------ claves (EftPtcl_SetKey / EftPtcl_BlendKeys)

    fn poner_clave(e: &mut Emisor, k: usize) {
        Self::mezclar(e, k, k, 0.0);
    }

    /// Valores de las claves k0 y k1 mezclados con t (SetKey es k0 = k1).
    fn mezclar(e: &mut Emisor, k0: usize, k1: usize, t: f32) {
        let (df, d2) = (e.def, e.def2);
        let l = |b: &Blk, o: usize, k0: usize, k1: usize| {
            let (a, c) = (b.f(o + k0 * 4), b.f(o + k1 * 4));
            a + (c - a) * t
        };
        let v4 = |o: usize| {
            let mut r = [0.0; 4];
            for (c, x) in r.iter_mut().enumerate() {
                let (a, b) = (d2.f(o + k0 * 16 + c * 4), d2.f(o + k1 * 16 + c * 4));
                *x = a + (b - a) * t;
            }
            r
        };
        let c = &mut e.cur;
        c.color = v4(d::D2_COLOR);
        c.color_range = v4(d::D2_COLOR_RANGE);
        c.color_end = v4(d::D2_COLOR_END);
        c.color_end_range = v4(d::D2_COLOR_END_RANGE);
        for (i, o) in [d::D2_PULSE_R, d::D2_PULSE_G, d::D2_PULSE_B].into_iter().enumerate() {
            let lo = l(&d2, o, k0 * 2, k1 * 2);
            let hi = l(&d2, o + 4, k0 * 2, k1 * 2);
            c.pulse_lo[i] = lo;
            c.pulse_range[i] = hi - lo;
        }
        c.pulse_time = l(&d2, d::D2_PULSE_TIME, k0, k1) * 30.0;
        let s16 = |o: usize| {
            let (a, b) = (df.i16(o + k0 * 2) as f32, df.i16(o + k1 * 2) as f32);
            a + (b - a) * t
        };
        c.count = s16(d::COUNT);
        c.count_range = s16(d::COUNT_RANGE);
        c.interval = l(&df, d::INTERVAL, k0, k1) * 30.0;
        c.life = l(&df, d::LIFE, k0, k1) * 30.0;
        c.life_range = l(&df, d::LIFE_RANGE, k0, k1) * 30.0;
        c.split = l(&df, d::SPLIT, k0, k1);
        for i in 0..3 {
            c.speed[i] = l(&df, d::SPEED + i * 4, k0 * 3, k1 * 3);
            c.speed_range[i] = l(&df, d::SPEED_RANGE + i * 4, k0 * 3, k1 * 3);
            c.width[i] = l(&df, d::WIDTH + i * 4, k0 * 3, k1 * 3);
            c.width_range[i] = l(&df, d::WIDTH_RANGE + i * 4, k0 * 3, k1 * 3);
            c.height[i] = l(&df, d::HEIGHT + i * 4, k0 * 3, k1 * 3);
            c.height_range[i] = l(&df, d::HEIGHT_RANGE + i * 4, k0 * 3, k1 * 3);
        }
        let (lo, hi) = (l(&df, d::WPULSE_LO, k0, k1), l(&df, d::WPULSE_HI, k0, k1));
        c.width_pulse_lo = lo;
        c.width_pulse_range = hi - lo;
        c.width_pulse_time = l(&df, d::WPULSE_TIME, k0, k1) * 30.0;
        let (lo, hi) = (l(&df, d::HPULSE_LO, k0, k1), l(&df, d::HPULSE_HI, k0, k1));
        c.height_pulse_lo = lo;
        c.height_pulse_range = hi - lo;
        c.height_pulse_time = l(&df, d::HPULSE_TIME, k0, k1) * 30.0;
        c.fade_in = l(&df, d::FADE_IN, k0, k1) * 30.0;
        c.fade_out = l(&df, d::FADE_OUT, k0, k1) * 30.0;
        c.drift = l(&df, d::DRIFT, k0, k1);
        c.gravity = l(&df, d::GRAVITY, k0, k1);
        c.radius = l(&df, d::RADIUS, k0, k1);
        c.radius_range = l(&df, d::RADIUS_RANGE, k0, k1);
        c.ring = l(&df, d::RING, k0, k1);
        c.ring_range = l(&df, d::RING_RANGE, k0, k1);
        c.along = l(&df, d::ALONG, k0, k1);
        c.cone_a = l(&df, d::CONE_A, k0, k1) * PI;
        c.cone_b = l(&df, d::CONE_B, k0, k1) * PI;
        c.roll = l(&df, d::ROLL, k0, k1) * PI;
        c.roll_range = l(&df, d::ROLL_RANGE, k0, k1) * PI;
        c.start_dist = l(&df, d::START_DIST, k0, k1);
        c.start_dist_range = l(&df, d::START_DIST_RANGE, k0, k1);
        c.flatten = l(&df, d::FLATTEN, k0, k1);
        c.rot = l(&df, d::ROT, k0, k1) * PI;
        c.rot_range = l(&df, d::ROT_RANGE, k0, k1) * PI;
        c.spin = l(&df, d::SPIN, k0, k1) * PI;
        c.spin_range = l(&df, d::SPIN_RANGE, k0, k1) * PI;
        c.spin2 = l(&df, d::SPIN2, k0, k1) * PI;
        c.spin2_range = l(&df, d::SPIN2_RANGE, k0, k1) * PI;
        c.inv_pulse_time = 1.0 / c.pulse_time;
        c.inv_width_pulse_time = 1.0 / c.width_pulse_time;
        c.inv_height_pulse_time = 1.0 / c.height_pulse_time;
    }

    // ------------------------------------------------------------ creación y mandos (EftPtcl_Create, Set*, Stop, Kill)

    /// EftPtcl_Create + EftPtcl_Init. None si no queda sitio (la lista del juego tiene 60).
    pub fn crear(&mut self, a: &Arg) -> Option<usize> {
        let k = self.emisores.iter().position(|e| !e.vivo())?;
        let mut e = Emisor::NUEVO;
        e.flags = E_ALIVE;
        e.pos = a.pos;
        e.dir = a.dir;
        e.tex_idx = a.tex_idx;
        e.size = a.size;
        e.hoja = a.hoja;
        e.def = a.def;
        e.def2 = a.def2;
        let df = a.def;
        match df.b(d::FLIP) {
            0 => e.flags |= E_FLIP,
            1 => {
                if self.azar.u() & 1 == 0 {
                    e.flags |= E_FLIP;
                }
            }
            _ => {}
        }
        if a.life <= 0.0 {
            e.flags |= E_ENDLESS;
        } else {
            e.life = a.life * 30.0;
        }
        if df.u32(d::FLAGS) & 1 != 0 {
            e.key_dur = df.f(d::KEY_TIME) * 30.0;
            e.key_split = e.key_dur * df.f(d::KEY_SPLIT);
            Self::poner_clave(&mut e, 0);
        } else {
            Self::poner_clave(&mut e, 2);
        }
        let dir = [a.dir[0].clamp(-1.0, 1.0), a.dir[1].clamp(-1.0, 1.0), a.dir[2].clamp(-1.0, 1.0)];
        e.dir = dir;
        e.mtx = rot_y(&rot_x(&IDENT, asin(-dir[1])), crate::batalla::atan2(dir[0], dir[2]));
        e.roll = envolver(e.cur.roll + e.cur.roll_range * self.azar.f());
        let ang = |m: &mut Modulo, k: usize| envolver((df.f(d::ANG + k * 8) + df.f(d::ANG + k * 8 + 4) * m.azar.f()) * PI);
        e.ang[0] = ang(self, 0);
        e.spin[0] = ang(self, 1);
        e.ang[1] = ang(self, 2);
        e.spin[1] = ang(self, 3);
        e.ang[2] = ang(self, 4);
        e.spin[2] = ang(self, 5);
        let (cols, rows) = (df.b(d::COLS) as i32, df.b(d::ROWS) as i32);
        if df.u32(d::FLAGS) & 4 != 0 {
            e.frames = cols * rows;
        }
        if e.frames >= 2 {
            e.flags |= E_SHEET;
            e.du = 1.0 / cols as f32;
            e.dv = 1.0 / rows as f32;
            e.anim_frames = (df.f(d::ANIM_TIME) * e.frames as f32 * 30.0).max(e.frames as f32);
            e.inv_anim_frames = 1.0 / e.anim_frames;
        }
        self.emisores[k] = e;
        Some(k)
    }

    fn em(&mut self, h: usize) -> Option<&mut Emisor> {
        self.emisores.get_mut(h).filter(|e| e.vivo())
    }
    pub fn vivo(&self, h: usize) -> bool {
        self.emisores.get(h).map(|e| e.vivo()).unwrap_or(false)
    }
    pub fn poner_pos(&mut self, h: usize, p: V3) {
        if let Some(e) = self.em(h) {
            e.pos = p;
        }
    }
    /// EftPtcl_Warp: mueve el emisor y recoloca las partículas que ya ha soltado.
    pub fn saltar(&mut self, h: usize, p: V3) {
        let Some(e) = self.em(h) else { return };
        e.pos = p;
        let mut i = e.head;
        while i != NIL {
            let q = &mut self.pool[i as usize];
            if q.flags & P_DETACHED == 0 {
                q.rel = sum(q.travel, q.origin);
                q.pos = sum(q.rel, p);
            } else {
                q.pos = sum(sum(q.travel, q.origin), q.rel);
            }
            i = q.next;
        }
    }
    pub fn poner_dir(&mut self, h: usize, dir: V3) {
        if let Some(e) = self.em(h) {
            let d = norm(dir);
            e.dir = d;
            e.mtx = rot_y(&rot_x(&IDENT, asin(-d[1])), crate::batalla::atan2(d[0], d[2]));
        }
    }
    pub fn poner_tamano(&mut self, h: usize, s: f32) {
        if let Some(e) = self.em(h) {
            e.size = s;
        }
    }
    pub fn retrasos(&mut self, h: usize, inicio: f32, parada: f32, resto: f32) {
        if let Some(e) = self.em(h) {
            e.start_delay = inicio;
            e.stop_delay = parada;
            e.linger = resto;
            e.linger_init = resto;
        }
    }
    pub fn poner_retraso_parada(&mut self, h: usize, f: f32) {
        if let Some(e) = self.em(h) {
            e.stop_delay = f;
        }
    }
    pub fn delante(&mut self, h: usize) {
        if let Some(e) = self.em(h) {
            e.flags |= E_FRONT;
        }
    }
    pub fn flag40(&mut self, h: usize, on: bool) {
        if let Some(e) = self.em(h) {
            if on { e.flags |= E_FLAG40 } else { e.flags &= !E_FLAG40 }
        }
    }
    /// EftPtcl_Stop.
    pub fn parar(&mut self, h: usize) {
        if let Some(e) = self.em(h) {
            e.flags |= E_STOPPING;
            if e.linger_init > 0.0 {
                e.flags |= E_LINGER;
            }
        }
    }
    /// EftPtcl_Kill.
    pub fn matar(&mut self, h: usize) {
        if let Some(e) = self.em(h) {
            e.flags |= E_DEAD;
        }
    }

    // ------------------------------------------------------------ partículas

    /// EftPtcl_AllocPtcl: una partícula libre enlazada al final de la lista del emisor.
    fn sacar(&mut self, k: usize) -> Option<usize> {
        let mut i = self.next;
        for _ in 0..MAX_PTCL {
            if self.pool[i].flags == 0 {
                self.pool[i] = Ptcl { prev: NIL, next: NIL, ..Ptcl::default() };
                self.next = if i + 1 >= MAX_PTCL { 0 } else { i + 1 };
                self.used += 1;
                let e = &mut self.emisores[k];
                if e.head == NIL {
                    e.head = i as u16;
                }
                if e.tail == NIL {
                    e.tail = i as u16;
                } else {
                    let t = e.tail;
                    self.pool[i].prev = t;
                    self.pool[t as usize].next = i as u16;
                    self.emisores[k].tail = i as u16;
                }
                return Some(i);
            }
            i = if i + 1 >= MAX_PTCL { 0 } else { i + 1 };
        }
        None
    }

    fn soltar(&mut self, k: usize, i: usize) {
        let (pv, nx) = (self.pool[i].prev, self.pool[i].next);
        if pv != NIL {
            self.pool[pv as usize].next = nx;
        } else {
            self.emisores[k].head = nx;
        }
        if nx != NIL {
            self.pool[nx as usize].prev = pv;
        } else {
            self.emisores[k].tail = pv;
        }
        self.used -= 1;
    }

    fn liberar_todas(&mut self, k: usize) {
        let mut i = self.emisores[k].head;
        while i != NIL {
            let n = self.pool[i as usize].next;
            self.pool[i as usize].flags = 0;
            self.used -= 1;
            i = n;
        }
        self.emisores[k].head = NIL;
        self.emisores[k].tail = NIL;
    }

    /// EftPtcl_Spawn: `n` partículas con los valores actuales del emisor.
    fn crear_ptcls(&mut self, k: usize, mut n: i32) -> bool {
        while n > 0 {
            let Some(i) = self.sacar(k) else { return false };
            // en su sitio: el emisor son unos 600 bytes y se copiaba entero por cada partícula
            let azar = &mut self.azar;
            let e = &self.emisores[k];
            let c = &e.cur;
            let df = e.def;
            let fl = df.u32(d::FLAGS);
            let p = &mut self.pool[i];
            p.flags |= P_ALIVE;
            p.age = 0.0;
            p.life = c.life + c.life_range * azar.f();
            p.split = p.life * c.split;
            p.inv_life = 1.0 / p.life;
            p.inv_split = 1.0 / p.split;
            p.inv_resto = 1.0 / (p.life - p.split);
            p.fade_out_at = (p.life - c.fade_out).max(p.age);
            if fl & 0x40 != 0 && azar.u() & 1 == 0 {
                p.flags |= P_REVERSE_SPIN;
            }
            p.rot = envolver(c.rot + c.rot_range * azar.f());
            p.spin = envolver(c.spin + c.spin_range * azar.f());
            if p.flags & P_REVERSE_SPIN != 0 {
                p.spin = -p.spin;
            }
            if fl & 8 != 0 {
                p.width_pulse_t = 0.0;
                if fl & 0x10 != 0 {
                    p.width_pulse_t = c.width_pulse_time * azar.f();
                }
                p.height_pulse_t = 0.0;
                if fl & 0x10 != 0 {
                    p.height_pulse_t = c.height_pulse_time * azar.f();
                }
            }
            for s in 0..3 {
                p.speed_key[s] = c.speed[s] + c.speed_range[s] * azar.f();
                p.width_key[s] = c.width[s] + c.width_range[s] * azar.f();
                p.height_key[s] = c.height[s] + c.height_range[s] * azar.f();
            }
            p.speed = p.speed_key[0];
            p.width = p.width_key[0];
            p.height = p.height_key[0];
            if fl & 0x100 != 0 {
                p.axis = norm([0.0, c.gravity, 0.0]);
            } else {
                let a = envolver((c.cone_a - c.cone_b) * azar.f() + c.cone_b);
                let m = rot_z(&rot_x(&IDENT, a), e.roll);
                let mut ax = aplicar(&m, [0.0, 0.0, 1.0]);
                ax[0] *= c.flatten + 1.0;
                p.axis = aplicar(&e.mtx, norm(ax));
            }
            let a = c.start_dist + c.start_dist_range * azar.f();
            p.travel = esc(p.axis, a * e.size);
            let r1 = azar.f();
            let r2 = azar.f();
            let r3 = azar.f();
            let mut a = (c.radius + c.radius_range * r1) * r2;
            a += c.ring + c.ring_range * r3;
            a *= e.size;
            p.origin = match df.b(d::ORIGIN) {
                0 => aplicar(&rot_y(&rot_x(&IDENT, e.ang[0]), e.ang[1]), [0.0, 0.0, a]),
                1 => aplicar(&rot_y(&IDENT, e.ang[1]), [0.0, 0.0, a]),
                2 => {
                    let o = aplicar(&rot_z(&rot_y(&IDENT, e.ang[1]), e.ang[2]), [0.0, a, 0.0]);
                    let o = aplicar(&e.mtx, o);
                    sum(o, esc(e.dir, c.along * azar.f()))
                }
                _ => [0.0; 3],
            };
            let tirar = match df.b(d::ACCEL) {
                0 => Some(p.axis),
                1 => Some(norm(p.origin)),
                2 => Some(norm(sum(norm(p.origin), p.axis))),
                _ => None,
            };
            if let Some(t) = tirar {
                p.accel = esc(norm(res(e.dir, t)), c.drift);
            }
            p.accel[1] += c.gravity;
            p.u0 = 0.0;
            p.v0 = 0.0;
            for j in 0..4 {
                p.color_start[j] = c.color[j] + c.color_range[j] * azar.f();
            }
            for j in 0..4 {
                p.color_delta[j] = c.color_end[j] + c.color_end_range[j] * azar.f() - p.color_start[j];
            }
            p.color = p.color_start;
            p.color_pulse_t = 0.0;
            p.fade_in = c.fade_in;
            p.inv_fade_in = 1.0 / c.fade_in;
            p.inv_fade_out = 1.0 / c.fade_out;
            if p.fade_in <= 0.0 {
                p.flags |= P_FADED_IN;
            }
            p.fade_out = c.fade_out;
            if p.fade_out <= 0.0 {
                p.flags |= P_FADED_OUT;
            } else {
                p.fade_out_t = p.fade_out;
            }
            if df.b(d::REVERSE) == 1 {
                // empieza al final de su camino y lo recorre al revés
                let mut spd = 0.0;
                let dd = p.life - p.split;
                let mut t = 0.0;
                while t < p.life {
                    p.travel = sum(p.travel, esc(p.axis, spd));
                    spd = if t >= p.split {
                        let k2 = (t - p.split) / dd;
                        p.speed_key[1] + (p.speed_key[2] - p.speed_key[1]) * k2
                    } else {
                        let k2 = t / p.split;
                        p.speed_key[0] + (p.speed_key[1] - p.speed_key[0]) * k2
                    };
                    spd *= e.size;
                    t += 1.0;
                }
                p.axis = esc(p.axis, -1.0);
            }
            let r = self.azar.f();
            let em = &mut self.emisores[k];
            em.roll = envolver(em.roll + em.cur.roll + em.cur.roll_range * r);
            em.ang = [envolver(em.ang[0] + em.spin[0]), envolver(em.ang[1] + em.spin[1]),
                envolver(em.ang[2] + em.spin[2])];
            em.count += 1;
            n -= 1;
        }
        true
    }

    /// EftPtcl_Emit.
    fn emitir(&mut self, k: usize) {
        while self.emisores[k].emit_timer <= 0.0 {
            let libres = MAX_PTCL as i32 - self.used;
            let mut algo = false;
            let mut n = 0;
            if libres > 0 {
                let c = self.emisores[k].cur;
                let mut f = c.count;
                if c.count_range > 0.0 {
                    f += c.count_range * self.azar.f();
                }
                n = (f as i32).min(libres);
                algo = true;
            }
            if algo {
                self.crear_ptcls(k, n);
            }
            let iv = self.emisores[k].cur.interval;
            self.emisores[k].emit_timer += iv;
            if !algo || iv <= 0.0 {
                break;
            }
        }
    }

    /// EftPtcl_StepPtcls.
    fn mover_ptcls(&mut self, k: usize) {
        let mut i = self.emisores[k].head;
        while i != NIL {
            let idx = i as usize;
            let p = &mut self.pool[idx];
            i = p.next;
            if p.age < p.life {
                Self::mover_una(&self.emisores[k], p, &mut self.azar);
            } else {
                self.soltar(k, idx);
                self.pool[idx].flags = 0;
                self.emisores[k].count -= 1;
            }
        }
    }

    /// Un paso de una partícula viva, en su sitio: antes se copiaba entera (unos 270 bytes) a la pila y de vuelta.
    #[inline(never)]
    fn mover_una(e: &Emisor, p: &mut Ptcl, azar: &mut Azar) {
        let c = &e.cur;
        let df = e.def;
        let fl = df.u32(d::FLAGS);
        let t = (p.age * p.inv_life).min(1.0);
        if p.flags & P_STAGE2 == 0 && p.age >= p.split {
            p.flags |= P_STAGE2;
            p.spin = envolver(c.spin2 + c.spin2_range * azar.f());
            if p.flags & P_REVERSE_SPIN != 0 {
                p.spin = -p.spin;
            }
        }
        p.rot = envolver(p.rot + p.spin);
        let (a, b, k2) = if p.flags & P_STAGE2 == 0 {
            (0, 1, p.age * p.inv_split)
        } else {
            (1, 2, (p.age - p.split) * p.inv_resto)
        };
        p.speed = (p.speed_key[a] + (p.speed_key[b] - p.speed_key[a]) * k2) * e.size;
        p.width = (p.width_key[a] + (p.width_key[b] - p.width_key[a]) * k2) * e.size;
        p.height = (p.height_key[a] + (p.height_key[b] - p.height_key[a]) * k2) * e.size;
        if fl & 8 != 0 {
            if c.width_pulse_time > 0.0 {
                let s = c.width_pulse_lo + c.width_pulse_range * (p.width_pulse_t * c.inv_width_pulse_time);
                p.width *= s;
                if p.flags & P_WIDTH_DOWN == 0 {
                    p.width_pulse_t += 1.0;
                    if p.width_pulse_t >= c.width_pulse_time {
                        p.width_pulse_t = c.width_pulse_time;
                        p.flags |= P_WIDTH_DOWN;
                    }
                } else {
                    p.width_pulse_t -= 1.0;
                    if p.width_pulse_t <= 0.0 {
                        p.width_pulse_t = 0.0;
                        p.flags &= !P_WIDTH_DOWN;
                    }
                }
            }
            if c.height_pulse_time > 0.0 {
                let s = c.height_pulse_lo + c.height_pulse_range * (p.height_pulse_t * c.inv_height_pulse_time);
                p.height *= s;
                if p.flags & P_HEIGHT_DOWN == 0 {
                    p.height_pulse_t += 1.0;
                    if p.height_pulse_t >= c.height_pulse_time {
                        p.height_pulse_t = c.height_pulse_time;
                        p.flags |= P_HEIGHT_DOWN;
                    }
                } else {
                    p.height_pulse_t -= 1.0;
                    if p.height_pulse_t <= 0.0 {
                        p.height_pulse_t = 0.0;
                        p.flags &= !P_HEIGHT_DOWN;
                    }
                }
            }
        }
        p.travel = sum(p.travel, esc(p.axis, p.speed));
        if p.flags & P_DETACHED == 0 {
            p.rel = sum(p.travel, p.origin);
            p.pos = sum(p.rel, e.pos);
        } else {
            p.pos = sum(sum(p.travel, p.origin), p.rel);
        }
        p.axis = norm(sum(p.axis, p.accel));
        if e.flags & E_FLAG40 != 0 && p.flags & P_DETACHED == 0 {
            p.rel = e.pos;
            p.flags |= P_DETACHED;
        }
        if e.flags & E_SHEET != 0 {
            let k3 = p.anim_t * e.inv_anim_frames;
            let s = p.anim_t + 1.0;
            let frame = (e.frames as f32 * k3) as i32;
            let cols = (df.b(d::COLS) as i32).max(1);
            p.u0 = (frame % cols) as f32 * e.du;
            p.v0 = (frame / cols) as f32 * e.dv;
            p.anim_t = if s >= e.anim_frames { s - e.anim_frames } else { s };
        }
        if e.flags & E_FLIP != 0 {
            for j in 0..4 {
                p.color[j] = p.color_start[j] + p.color_delta[j] * t;
            }
        } else {
            p.color = p.color_start;
        }
        for j in 0..4 {
            p.color[j] = p.color[j].clamp(0.0, 255.0);
        }
        if p.flags & P_FADED_IN == 0 {
            let k3 = p.fade_in_t * p.inv_fade_in;
            p.fade_in_t += 1.0;
            if p.fade_in_t >= p.fade_in {
                p.flags |= P_FADED_IN;
            } else {
                p.color[3] *= k3;
            }
        }
        if p.age >= p.fade_out_at {
            if p.flags & P_FADED_OUT == 0 {
                let k3 = p.fade_out_t * p.inv_fade_out;
                p.fade_out_t -= 1.0;
                if p.fade_out_t <= 0.0 {
                    p.color[3] = 0.0;
                    p.flags |= P_FADED_OUT;
                } else {
                    p.color[3] *= k3;
                }
            } else {
                p.color[3] = 0.0;
            }
        }
        if fl & 0x20 != 0 && c.pulse_time > 0.0 {
            let k3 = p.color_pulse_t * c.inv_pulse_time;
            for j in 0..3 {
                p.color[j] *= c.pulse_lo[j] + c.pulse_range[j] * k3;
            }
            if p.flags & P_COLOR_DOWN == 0 {
                p.color_pulse_t += 1.0;
                if p.color_pulse_t >= c.pulse_time {
                    p.color_pulse_t = c.pulse_time;
                    p.flags |= P_COLOR_DOWN;
                }
            } else {
                p.color_pulse_t -= 1.0;
                if p.color_pulse_t <= 0.0 {
                    p.color_pulse_t = 0.0;
                    p.flags &= !P_COLOR_DOWN;
                }
            }
        }
        if p.color[3] <= 0.0 || p.width <= 0.0 || p.height <= 0.0 {
            p.flags &= !P_VISIBLE;
        } else {
            p.flags |= P_VISIBLE;
            match df.b(d::SHAPE) {
                0 => {
                    p.width *= 0.5;
                    if df.b(d::CENTRED) == 1 {
                        p.height *= 0.5;
                    }
                }
                1 | 2 => {
                    // el juego además los multiplica por 16 sin la flag 2: unidades de subpíxel del GS de
                    // EftGfx_DrawSprite; aquí se dibujan en el mundo, así que no hace falta
                    p.width *= 0.5;
                    p.height *= 0.5;
                }
                _ => {}
            }
        }
        p.age += 1.0;
    }

    /// EftPtcl_Update de todos los emisores (un paso del juego).
    pub fn paso(&mut self) {
        for k in 0..MAX_EMISORES {
            if !self.emisores[k].vivo() {
                continue;
            }
            let e = &mut self.emisores[k];
            if e.flags & E_STOPPING != 0 && e.stop_delay <= 0.0 {
                if e.flags & E_LINGER != 0 {
                    e.linger -= 1.0;
                    if e.linger <= 0.0 {
                        e.linger = 0.0;
                        e.flags |= E_DEAD;
                    }
                } else if e.count <= 0 {
                    e.flags |= E_DEAD;
                }
            }
            if e.start_delay <= 0.0 {
                if e.emit_timer <= 0.0 {
                    if e.flags & E_STOPPING == 0 || e.stop_delay > 0.0 || e.linger > 0.0 {
                        self.emitir(k);
                    }
                } else {
                    self.emisores[k].emit_timer -= 1.0;
                }
                self.mover_ptcls(k);
                let e = &mut self.emisores[k];
                if e.def.u32(d::FLAGS) & 1 != 0 && e.key_time <= e.key_dur {
                    let (k0, k1, t) = if e.key_time < e.key_split {
                        (0, 1, e.key_time / e.key_split)
                    } else {
                        (1, 2, (e.key_time - e.key_split) / (e.key_dur - e.key_split))
                    };
                    Self::mezclar(e, k0, k1, if t.is_finite() { t } else { 1.0 });
                    e.key_time += 1.0;
                    if e.key_dur <= e.key_time {
                        Self::poner_clave(e, 2);
                    }
                }
                if e.flags & E_ENDLESS == 0 {
                    e.life -= 1.0;
                    if e.life <= 0.0 {
                        e.flags |= E_STOPPING;
                        if e.linger_init > 0.0 {
                            e.flags |= E_LINGER;
                        }
                    }
                }
            } else {
                e.start_delay -= 1.0;
            }
            let e = &mut self.emisores[k];
            if e.flags & E_STOPPING != 0 && e.stop_delay > 0.0 {
                e.stop_delay -= 1.0;
            }
            if e.flags & E_DEAD != 0 {
                // EftPtcl_Term
                self.emisores[k].flags = 0;
                self.liberar_todas(k);
            }
        }
    }

}

#[cfg(target_os = "psp")]
#[path = "../efectos/dibujo/ptcl.rs"]
mod dibujo;
#[cfg(target_os = "psp")]
pub(crate) use dibujo::{capa_ge, colores, refuerza};
#[cfg(target_os = "psp")]
pub use dibujo::{acerca_el_plano, dibujar_recortado, si_no_cabe, profundidad, proy_vista};

#[cfg(test)]
mod pruebas_cabida {
    use super::*;

    /// `recortar_cuadro` como estaba hasta el 29-12-2026: la referencia.
    fn de_antes(pv: &[[f32; 4]; 4], q: &[V3; 4], uv: &[[f32; 2]; 4], tris: [[usize; 3]; 2],
        out: &mut [(V3, [f32; 2]); 36]) -> usize {
        let mut n = 0;
        for t in tris {
            let mut a = [([0.0f32; 3], [0.0f32; 2], [0.0f32; 4]); 8];
            for (k, &j) in t.iter().enumerate() {
                a[k] = (q[j], uv[j], a_recorte(pv, &q[j]));
            }
            let mut na = 3;
            for plano in 0..5 {
                let dist = |c: &[f32; 4]| match plano {
                    0 => c[3] * MARGEN_RECORTE - c[1],
                    1 => c[3] * MARGEN_RECORTE + c[1],
                    2 => c[3] * MARGEN_RECORTE + c[0],
                    3 => c[3] * MARGEN_RECORTE - c[0],
                    _ => c[3] + c[2],
                };
                let mut b = a;
                let mut nb = 0;
                for k in 0..na {
                    let (x, y) = (&a[k], &a[(k + 1) % na]);
                    let (dx, dy) = (dist(&x.2), dist(&y.2));
                    if dx >= 0.0 && nb < 8 {
                        b[nb] = *x;
                        nb += 1;
                    }
                    if (dx >= 0.0) != (dy >= 0.0) && nb < 8 {
                        let f = dx / (dx - dy);
                        b[nb] = (core::array::from_fn(|i| x.0[i] + (y.0[i] - x.0[i]) * f),
                            core::array::from_fn(|i| x.1[i] + (y.1[i] - x.1[i]) * f),
                            core::array::from_fn(|i| x.2[i] + (y.2[i] - x.2[i]) * f));
                        nb += 1;
                    }
                }
                a = b;
                na = nb;
                if na < 3 {
                    break;
                }
            }
            for k in 2..na.max(2) {
                for v in [&a[0], &a[k - 1], &a[k]] {
                    out[n] = (v.0, v.1);
                    n += 1;
                }
            }
        }
        n
    }

    #[test]
    fn el_recorte_da_los_mismos_vertices() {
        let mut z = Azar(5);
        let mut a = |k: f32| (z.f() * 2.0 - 1.0) * k;
        let pv = [[1.08, 0.0, 0.0, 0.0], [0.0, 1.92, 0.0, 0.0], [0.0, 0.0, -1.0008, -1.0], [0.0, 0.0, -0.4, 0.0]];
        let (mut cortados, mut nada) = (0, 0);
        for i in 0..30_000 {
            let (c, t) = ([a(60.0), a(60.0), a(120.0) + 60.0], if i % 2 == 0 { 20.0 } else { 150.0 });
            let q = [0; 4].map(|_| [c[0] + a(t), c[1] + a(t), c[2] + a(t)]);
            let uv = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
            let (mut x, mut y) = ([([0.0; 3], [0.0; 2]); 36], [([0.0; 3], [0.0; 2]); 36]);
            let tris = if i % 3 == 0 { [[0, 1, 2], [2, 1, 3]] } else { [[0, 1, 2], [1, 2, 3]] };
            let (n, m) = (recortar_cuadro(&pv, &q, &uv, tris, &mut x), de_antes(&pv, &q, &uv, tris, &mut y));
            assert_eq!(n, m);
            for (p, r) in x[..n].iter().zip(&y[..m]) {
                assert_eq!((p.0.map(f32::to_bits), p.1.map(f32::to_bits)), (r.0.map(f32::to_bits), r.1.map(f32::to_bits)));
            }
            cortados += (n > 6) as i32;
            nada += (n == 0) as i32;
        }
        assert!(cortados > 3000 && nada > 1000, "{cortados} {nada}");
    }

    /// Lo que la prueba rápida da por dentro cumple la del GE en toda la esfera; y con lo que está de sobra a la vista dice que sí.
    #[test]
    fn la_prueba_rapida_nunca_acepta_de_mas() {
        let mut z = Azar(77);
        let mut a = |k: f32| (z.f() * 2.0 - 1.0) * k;
        let (mut si, mut no) = (0, 0);
        for _ in 0..20_000 {
            // proyección de 55 grados y 16:9 con el plano cercano a 0,2..1 m, por una vista cualquiera
            let (g, h, n) = (a(3.1), a(1.4), 0.6 + a(0.4));
            let ((sg, cg), (sh, ch)) = (g.sin_cos(), h.sin_cos());
            let f = [[cg, sg * sh, sg * ch], [0.0, ch, -sh], [-sg, cg * sh, cg * ch]];
            let t = [a(30.0), a(30.0), a(30.0)];
            let (fy, fx) = (1.920_982, 1.080_552);
            let (c, d) = (-(500.0 + n) / (500.0 - n), -2.0 * 500.0 * n / (500.0 - n));
            let col = |v: [f32; 3], w: f32| [fx * v[0], fy * v[1], c * v[2] + d * w, -v[2]];
            let pv = [col(f[0], 0.0), col(f[1], 0.0), col(f[2], 0.0), col(t, 1.0)];
            let cab = Cabida::de(&pv);
            let p = [a(400.0), a(400.0), a(400.0)];
            let r = a(20.0).abs();
            if cab.esfera(&p, r) {
                si += 1;
                for _ in 0..12 {
                    let u = norm([a(1.0), a(1.0), a(1.0)]);
                    assert!(cabe_en_el_ge(&pv, &sum(p, esc(u, r))));
                }
            } else {
                no += 1;
                // tampoco dice que no por gusto: algún punto algo más lejos no cabe
                let lejos = (0..400).any(|_| !cabe_en_el_ge(&pv, &sum(p, esc(norm([a(1.0), a(1.0), a(1.0)]), r * 1.3 + 1.0))));
                no -= !lejos as i32;
            }
        }
        assert!(si > 4000 && no > 8000, "{si} {no}");
    }
}
