//! Volúmenes del golpe cuerpo a cuerpo colocados en el mundo, cada cuadro, para las pruebas de `colision_golpe.rs`
//! (punto 4 de `Docs/port/VOLUMENES_GOLPE.md`): las partes del cuerpo del defensor (BtlObjBody_UpdateParts) y los
//! volúmenes de ataque del atacante (BtlObjHit_BuildVolumes, ya leídos por `anim::volumenes_ataque`), los dos en el
//! mismo espacio, y la prueba BtlBodyHit_Test entre ellos.
//!
//! Espacio común: el mundo del port × 10, es decir, unidades del juego. Cada luchador pasa de su modelo (unidades del
//! juego, -Y arriba, la pose de `anim::huesos`) a ese espacio como lo dibuja `main.rs`: F = (x, -y, -z) · 0.1, la
//! inclinación (sceGumRotateX), el rumbo (sceGumRotateY) y la posición, todo × 10. Es una transformación rígida (F es
//! un giro de 180° en x), así que las pruebas dan lo mismo que en el mundo del juego salvo el redondeo.
//!
//! Lee las matrices de la última pose de cada modelo: llamar después de dibujar los dos luchadores del cuadro (en el
//! juego, BtlObjHit_BuildVolumes va al final de la fase 4 de cada luchador, después de su pose, y BtlBodyHit_Update
//! después de todos).

use crate::anim::{self, Movimiento, VolAtaque};
use crate::colision_golpe::{self as colision, Caja, Esfera, Obb};
use crate::cuerpo;

/// Cómo está dibujado un luchador en el mundo del port.
#[derive(Clone, Copy)]
pub struct Colocacion {
    /// Posición del modelo en el mundo del port (la de sceGumTranslate).
    pub pos: [f32; 3],
    /// Rumbo (sceGumRotateY).
    pub yaw: f32,
    /// Inclinación (sceGumRotateX después del rumbo; el rival en 0xCC). 0 si no se inclina.
    pub inclinacion: f32,
}

type M4 = [[f32; 4]; 4];

/// Modelo -> espacio común, como matriz de filas (vector fila por la izquierda, como el juego).
fn matriz(c: &Colocacion) -> M4 {
    let (sy, cy, sx, cx) = unsafe {
        (psp::math::sinf(c.yaw), psp::math::cosf(c.yaw), psp::math::sinf(c.inclinacion), psp::math::cosf(c.inclinacion))
    };
    // dirección del modelo -> mundo del port × 10 (las columnas de las rotaciones del GU, rust-psp gum.rs)
    let lineal = |q: [f32; 3]| {
        let l = [q[0], -q[1], -q[2]]; // F (× 0.1 × 10)
        let l = [l[0], cx * l[1] - sx * l[2], sx * l[1] + cx * l[2]]; // RotateX: y -> (0, c, s), z -> (0, -s, c)
        [l[0] * cy + l[2] * sy, l[1], -l[0] * sy + l[2] * cy] // RotateY: x -> (c, 0, -s), z -> (s, 0, c)
    };
    let fila = |q: [f32; 3], w: f32| {
        let v = lineal(q);
        [v[0], v[1], v[2], w]
    };
    [
        fila([1.0, 0.0, 0.0], 0.0),
        fila([0.0, 1.0, 0.0], 0.0),
        fila([0.0, 0.0, 1.0], 0.0),
        [c.pos[0] * 10.0, c.pos[1] * 10.0, c.pos[2] * 10.0, 1.0],
    ]
}

/// a × b (filas).
fn mul(a: &M4, b: &M4) -> M4 {
    let mut r = [[0.0f32; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            r[i][j] = ((a[i][0] * b[0][j] + a[i][1] * b[1][j]) + a[i][2] * b[2][j]) + a[i][3] * b[3][j];
        }
    }
    r
}

/// Mtx_MulVec4: ((m0·x + m1·y) + m2·z) + m3·w.
fn mul_vec(m: &M4, v: [f32; 3], w: f32) -> [f32; 3] {
    let mut r = [0.0f32; 3];
    for j in 0..3 {
        r[j] = ((m[0][j] * v[0] + m[1][j] * v[1]) + m[2][j] * v[2]) + m[3][j] * w;
    }
    r
}

/// Un punto del modelo (unidades del juego, como `anim::nodo_pos`) en el mundo del port, como lo dibuja `main.rs`.
pub fn al_mundo(col: &Colocacion, q: [f32; 3]) -> [f32; 3] {
    let p = mul_vec(&matriz(col), q, 1.0);
    [p[0] * 0.1, p[1] * 0.1, p[2] * 0.1]
}

/// Cuerpo de un luchador en el espacio común: las cajas de sus partes y la caja que las contiene (body->box).
pub struct Cuerpo {
    pub partes: [Obb; cuerpo::MAX_PARTES],
    pub n: usize,
    pub caja: Caja,
}

/// BtlObjBody_UpdateParts con la pose de `rival` (el modelo secundario) o del jugador: por parte, centro = matriz del
/// nodo × (desplazamiento − origen del hueso, w del desplazamiento), la caja con la matriz del nodo y ese centro, y
/// la caja de todas sus esquinas. `None` sin partes cargadas o sin la pose de algún nodo.
pub fn cuerpo_de(rival: bool, col: &Colocacion) -> Option<Cuerpo> {
    let partes = cuerpo::partes(rival as usize);
    if partes.is_empty() {
        return None;
    }
    let t = matriz(col);
    let mut c = Cuerpo { partes: [Obb::nueva([0.0; 3], &[[0.0; 4]; 4]); cuerpo::MAX_PARTES], n: 0, caja: Caja::VACIA };
    for p in partes {
        let (mut m, o) = anim::nodo_mtx(p.nodo, rival)?;
        let local = [p.centro[0] - o[0], p.centro[1] - o[1], p.centro[2] - o[2]];
        let centro = mul_vec(&m, local, p.centro_w);
        m[3] = [centro[0], centro[1], centro[2], 1.0];
        let obb = Obb::nueva(p.semiejes, &mul(&m, &t));
        for e in &obb.esquinas {
            c.caja.anadir(*e);
        }
        c.partes[c.n] = obb;
        c.n += 1;
    }
    Some(c)
}

/// ¿Está `ojo` dentro de la caja del cuerpo con los semiejes × 2.2? Lo mismo que `cuerpo_de(..).caja.camara_dentro(ojo)` y casi siempre mucho más
/// barato: de lejos basta una esfera, y si no, la caja sale del centro y los ejes de cada parte, sin sus ocho esquinas. Solo si queda justo en el
/// borde, donde el redondeo podría cambiar la respuesta, se coloca el cuerpo entero.
pub fn camara_dentro(rival: bool, col: &Colocacion, ojo: [f32; 3]) -> bool {
    let t = matriz(col);
    let (mut a, mut b) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
    let mut crecer = |i: usize, c: f32, r: f32| {
        if c - r < a[i] {
            a[i] = c - r;
        }
        if c + r > b[i] {
            b[i] = c + r;
        }
    };
    let partes = cuerpo::partes(rival as usize);
    if partes.is_empty() {
        return false;
    }
    for p in partes {
        let Some((m, o)) = anim::nodo_ref(p.nodo, rival) else { return false };
        let c = mul_vec(&t, mul_vec(m, [p.centro[0] - o[0], p.centro[1] - o[1], p.centro[2] - o[2]], p.centro_w), 1.0);
        for i in 0..3 {
            // lo que alarga la caja en el eje i del mundo cada semieje de la parte
            let l = |e: usize| (m[e][0] * t[0][i] + m[e][1] * t[1][i] + m[e][2] * t[2][i]).abs() * p.semiejes[e].abs();
            crecer(i, c[i], l(0) + l(1) + l(2));
        }
    }
    let (mut seguro, mut borde) = (true, false);
    for i in 0..3 {
        let (c, h) = ((a[i] + b[i]) * 0.5, (b[i] - a[i]) * 0.5 * 2.2);
        let d = (ojo[i] - c).abs() - h;
        let e = 0.01 + (c.abs() + h) * 1e-4;
        if d > e {
            return false;
        }
        seguro &= d < -e;
        borde |= d >= -e;
    }
    if seguro && !borde {
        return true;
    }
    cuerpo_de(rival, col).is_some_and(|c| c.caja.camara_dentro(ojo))
}

/// Las esferas de las partes del cuerpo (BobjBodyPart.center) en el mundo del port, en metros: contra lo que prueban
/// los
/// disparos (EftDet_SpheresVsFighter / CapsuleVsFighter, eft_det_a.c:785). Cuántas hay; 0 sin partes o sin pose.
pub fn esferas_cuerpo(rival: bool, col: &Colocacion, sal: &mut [[f32; 4]; cuerpo::MAX_PARTES]) -> usize {
    let t = matriz(col);
    let mut n = 0;
    for p in cuerpo::partes(rival as usize) {
        let Some((m, o)) = anim::nodo_mtx(p.nodo, rival) else { return 0 };
        let local = [p.centro[0] - o[0], p.centro[1] - o[1], p.centro[2] - o[2]];
        let c = mul_vec(&t, mul_vec(&m, local, p.centro_w), 1.0);
        sal[n] = [c[0] * 0.1, c[1] * 0.1, c[2] * 0.1, p.radio * 0.1];
        n += 1;
    }
    n
}

/// Volúmenes de ataque de un cuadro en el espacio común.
pub struct Ataques {
    pub esferas: [Esfera; 19],
    pub n_esferas: usize,
    pub cajas: [Obb; 19],
    pub n_cajas: usize,
    /// La caja que los contiene (work->atkBox).
    pub caja: Caja,
}

/// BtlObjHit_BuildVolumes del jugador (o del rival): los volúmenes de la ventana de golpe abierta
/// (`anim::volumenes_ataque` con
/// el fotograma `f` y el anterior `f_anterior`) en el espacio común. `None` sin ventana abierta.
/// `escala`: `Batalla::escala_volumen`, multiplica los radios (no el centro).
#[inline(never)]
pub fn ataques(mov: &Movimiento, f: f32, f_anterior: f32, col: &Colocacion, rival: bool, escala: f32) -> Option<Ataques> {
    let mut v = [VolAtaque::default(); 19];
    let n = anim::volumenes_ataque(mov, f, f_anterior, &mut v, rival);
    if n == 0 {
        return None;
    }
    for x in &mut v[..n] {
        x.r = x.r.map(|r| r * escala);
    }
    let t = matriz(col);
    let mut a = Ataques {
        esferas: [Esfera { pos: [0.0; 3], radio: 0.0 }; 19],
        n_esferas: 0,
        cajas: [Obb::nueva([0.0; 3], &[[0.0; 4]; 4]); 19],
        n_cajas: 0,
        caja: Caja::VACIA,
    };
    for v in &v[..n] {
        let b = if v.esfera {
            // ColSphere_Set + ColBounds_OfSphere
            let s = Esfera { pos: mul_vec(&t, v.centro, 1.0), radio: v.r[0] };
            a.esferas[a.n_esferas] = s;
            a.n_esferas += 1;
            colision::caja_de_esfera(&s)
        } else {
            // matriz del nodo con el centro en la fila 3, ColObb_Init + ColObb_Update + ColBounds_OfObb
            let e = v.ejes;
            let m = [
                [e[0][0], e[0][1], e[0][2], 0.0],
                [e[1][0], e[1][1], e[1][2], 0.0],
                [e[2][0], e[2][1], e[2][2], 0.0],
                [v.centro[0], v.centro[1], v.centro[2], 1.0],
            ];
            let o = Obb::nueva(v.r, &mul(&m, &t));
            a.cajas[a.n_cajas] = o;
            a.n_cajas += 1;
            colision::caja_de_obb(&o)
        };
        // ColBox_AddPointKeepW con el mínimo y el máximo de la caja del volumen
        a.caja.anadir(b.min);
        a.caja.anadir(b.max);
    }
    Some(a)
}

/// BtlBodyHit_Test (sin las flags): los ataques tocan el cuerpo.
pub fn toca(a: &Ataques, c: &Cuerpo) -> bool {
    colision::golpe_toca(&a.caja, &a.esferas[..a.n_esferas], &a.cajas[..a.n_cajas], &c.caja, &c.partes[..c.n])
}
