//! Movimiento secundario de los peleadores sobre la animación: las cadenas de huesos del pelo, la cola y la tela, y la
//! cabeza que sigue al oponente.
//!
//! Cadenas: `src/battle/bobj_b_b.c` (BtlObj_UpdateChains): tipo A (hasta 16 huesos) BObjChainA_Step, tipo B (hasta 8)
//! BObjChainB_Step, BtlObj_AddPush / AddSway / DecayPush. Parámetros BObjChainParam (`include/battle/bobj_b.h`) de
//! `assets/cadenas.bin` (export_psp_cadenas.py). Cabeza: BtlChar_UpdateLook y BtlChar_UpdateLookOffset
//! (`src/battle/btl_char_ctl_c.c`): nodos 0x2E (cabeza) y 0x2F (cuello), límites en +0x350 del mismo bloque.
//!
//! Un paso por actualización de 30 Hz del juego (constantes de 30 fps), dentro de `anim::huesos` al dibujar: cada hueso
//! de una cadena toma su rotación cuando su padre ya está puesto. Diferencias del port: la cabeza usa el giro calculado
//! en el paso anterior (el juego calcula las matrices dos veces por cuadro), el seno es un polinomio (error < 0.001) y
//! un peleador a más de `LEJOS` de la cámara conserva la última pose de sus cadenas. No cambia nada de la lógica del
//! combate: la pose de los golpes (`posar`) usa las últimas rotaciones sin avanzarlas.
//! Escrito por Claude, petición del usuario del 2026-12-16.

use crate::batalla::atan2;
use crate::sqrt;

pub type V3 = [f32; 3];
pub type Q = [f32; 4];
type M3 = [V3; 3];

const PI: f32 = core::f32::consts::PI;
const RAD: f32 = PI / 180.0;
/// Bytes de un personaje en cadenas.bin.
pub const TAM: usize = 0x358;
const CAB: usize = 16;
const N_ESC: usize = 35;
/// Distancia a la cámara (m) a partir de la cual las cadenas no avanzan (del port).
pub const LEJOS: f32 = 25.0;

fn envolver(a: f32) -> f32 {
    // BObjChain*_WrapAngle: una vuelta como mucho
    if a < -PI { a + 2.0 * PI } else if a > PI { a - 2.0 * PI } else { a }
}

/// Seno para cualquier ángulo de unas pocas vueltas (polinomio impar de grado 7 en −π/2..π/2).
fn seno(a: f32) -> f32 {
    let mut a = a;
    while a > PI {
        a -= 2.0 * PI;
    }
    while a < -PI {
        a += 2.0 * PI;
    }
    if a > PI * 0.5 {
        a = PI - a;
    } else if a < -PI * 0.5 {
        a = -PI - a;
    }
    let s = a * a;
    a * (1.0 + s * (-0.166_666_67 + s * (0.008_333_1 - s * 0.000_195_0)))
}
fn coseno(a: f32) -> f32 {
    seno(a + PI * 0.5)
}

fn punto(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cruz(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn suma(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn resta(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn por(a: V3, k: f32) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn largo(a: V3) -> f32 {
    sqrt(punto(a, a))
}
fn unidad(a: V3) -> V3 {
    let l = largo(a);
    if l > 1e-6 { por(a, 1.0 / l) } else { a }
}
/// v × M (vector fila).
fn aplicar(m: &M3, v: V3) -> V3 {
    [
        v[0] * m[0][0] + v[1] * m[1][0] + v[2] * m[2][0],
        v[0] * m[0][1] + v[1] * m[1][1] + v[2] * m[2][1],
        v[0] * m[0][2] + v[1] * m[1][2] + v[2] * m[2][2],
    ]
}
/// v × M⁻¹ con M una rotación.
fn aplicar_inv(m: &M3, v: V3) -> V3 {
    [punto(v, m[0]), punto(v, m[1]), punto(v, m[2])]
}

/// Vec3_RotateAxis (Rodrigues; `eje` unitario).
fn girar_eje(v: V3, eje: V3, a: f32) -> V3 {
    let (s, c) = (seno(a), coseno(a));
    suma(suma(por(v, c), por(cruz(eje, v), s)), por(eje, punto(eje, v) * (1.0 - c)))
}
fn girar_y(v: V3, a: f32) -> V3 {
    let (s, c) = (seno(a), coseno(a));
    [v[0] * c + v[2] * s, v[1], v[2] * c - v[0] * s]
}
fn girar_x(v: V3, a: f32) -> V3 {
    let (s, c) = (seno(a), coseno(a));
    [v[0], v[1] * c - v[2] * s, v[2] * c + v[1] * s]
}

const ID: Q = [0.0, 0.0, 0.0, 1.0];

/// Quat_Mul.
fn qmul(a: Q, b: Q) -> Q {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}
fn qinv(q: Q) -> Q {
    [-q[0], -q[1], -q[2], q[3]]
}
/// Quat_ConjugateBy con un vector (w = 0) o un cuaternión: r q r⁻¹ (r unitario).
fn conjugar(q: Q, r: Q) -> Q {
    qmul(r, qmul(q, qinv(r)))
}
fn rotar(v: V3, r: Q) -> V3 {
    let q = conjugar([v[0], v[1], v[2], 0.0], r);
    [q[0], q[1], q[2]]
}
/// Quat_FromAxisAngle.
fn de_eje(eje: V3, a: f32) -> Q {
    let l = largo(eje);
    if l <= 1e-6 {
        return ID;
    }
    let (s, c) = (seno(a * 0.5) / l, coseno(a * 0.5));
    [eje[0] * s, eje[1] * s, eje[2] * s, c]
}
/// Quat_Slerp. Con t = 0.5 la mezcla normalizada es la misma.
pub fn slerp(a: Q, b: Q, t: f32) -> Q {
    let mut d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    let signo = if d < 0.0 { -1.0 } else { 1.0 };
    d = (d * signo).min(1.0);
    let (ka, kb) = if t == 0.5 {
        let k = 1.0 / sqrt(2.0 * (1.0 + d));
        (k, k)
    } else {
        let ang = atan2(sqrt(1.0 - d * d), d);
        let s = seno(ang);
        if s < 1e-4 { (1.0 - t, t) } else { (seno(ang * (1.0 - t)) / s, seno(ang * t) / s) }
    };
    let kb = kb * signo;
    [a[0] * ka + b[0] * kb, a[1] * ka + b[1] * kb, a[2] * ka + b[2] * kb, a[3] * ka + b[3] * kb]
}
/// Quat_FromVectors: el giro más corto de `a` a `b` (unitarios), escalado por t.
fn de_vectores(a: V3, b: V3, t: f32) -> Q {
    let s = sqrt(((punto(a, b) + 1.0) * 2.0).max(1e-6));
    let e = por(cruz(a, b), 1.0 / s);
    let q = [e[0], e[1], e[2], s * 0.5];
    if t == 1.0 { q } else { slerp(ID, q, t) }
}
/// Quat_FromMtx (la rama de la traza; las otras, para giros de casi 180°, por el eje mayor).
fn de_matriz(m: &M3) -> Q {
    let tr = m[0][0] + m[1][1] + m[2][2] + 1.0;
    if tr > 0.0001 {
        let s = 0.5 / sqrt(tr);
        return [(m[1][2] - m[2][1]) * s, (m[2][0] - m[0][2]) * s, (m[0][1] - m[1][0]) * s, 0.25 / s];
    }
    let i = if m[0][0] > m[1][1] && m[0][0] > m[2][2] { 0 } else if m[1][1] > m[2][2] { 1 } else { 2 };
    let (j, k) = ((i + 1) % 3, (i + 2) % 3);
    let s = sqrt((m[i][i] + 1.0 - m[j][j] - m[k][k]).max(1e-6)) * 2.0;
    let mut q = [0.0; 4];
    q[i] = s * 0.25;
    q[j] = (m[j][i] + m[i][j]) / s;
    q[k] = (m[k][i] + m[i][k]) / s;
    q[3] = (m[j][k] - m[k][j]) / s;
    q
}

/// BObjLink: un hueso de una cadena.
#[derive(Clone, Copy)]
struct Eslabon {
    /// Índice del nodo en el esqueleto y ranura de sus parámetros.
    nodo: u8,
    ranura: u8,
    tipo_b: bool,
    /// Profundidad en su cadena e índice del eslabón de arriba (0xFF = raíz).
    prof: u8,
    arriba: u8,
    rot: Q,
    /// A: desfase suavizado (xyz); B: rotación del padre en el paso anterior.
    ofs: Q,
    reposo: [f32; 3],
    vaiven: [f32; 3],
    /// Posición del nodo en el espacio del modelo en el paso anterior (solo la raíz).
    antes: Option<V3>,
}
const ESL0: Eslabon = Eslabon { nodo: 0, ranura: 0, tipo_b: false, prof: 0, arriba: 0xFF, rot: ID, ofs: ID,
    reposo: [0.0; 3], vaiven: [0.0; 3], antes: None };
const MAX_ESL: usize = 24;
const NADA: u8 = 0xFF;

/// Estado de un peleador.
pub struct Vivo {
    prm: [u8; TAM],
    ok: bool,
    n: usize,
    esl: [Eslabon; MAX_ESL],
    /// Nodo -> eslabón.
    de: [u8; crate::vivo::NODOS],
    caos: f32,
    empuje: V3,
    vaiven: f32,
    empujado: bool,
    /// Viento del escenario (dirección y fuerza).
    pub viento: [f32; 4],
    // ---- lo que pone el bucle principal en cada actualización de 30 Hz
    /// Posición del luchador y su movimiento desde la actualización anterior, en el mundo del juego.
    pos: V3,
    mov: V3,
    yaw: (f32, f32),
    yaw_puerto: f32,
    con_pos: bool,
    /// Flag 5 (fijado) y look.enabled.
    fijado: bool,
    mirar: bool,
    pendiente: bool,
    avanza: bool,
    // ---- cabeza
    dir: V3,
    cuello: V3,
    siguiendo: bool,
    giro: Q,
    padre_cabeza: M3,
    peso: f32,
}

/// Nodos del esqueleto como mucho (anim::MAX_NODOS).
pub const NODOS: usize = 128;

pub const VIVO0: Vivo = Vivo { prm: [0; TAM], ok: false, n: 0, esl: [ESL0; MAX_ESL], de: [NADA; NODOS], caos: 0.5,
    empuje: [0.0; 3], vaiven: 0.0, empujado: false, viento: [0.0; 4], pos: [0.0; 3], mov: [0.0; 3], yaw: (0.0, 1.0),
    yaw_puerto: 0.0, con_pos: false, fijado: false, mirar: false, pendiente: false, avanza: false, dir: [0.0; 3],
    cuello: [0.0; 3], siguiendo: false, giro: ID,
    padre_cabeza: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], peso: 0.0 };

/// Los dos peleadores: 0 jugador, 1 rival.
pub static mut VIVOS: [Vivo; 2] = [VIVO0; 2];

pub fn vivo(lado: usize) -> &'static mut Vivo {
    unsafe { &mut (*(&raw mut VIVOS))[lado & 1] }
}

impl Vivo {
    fn f(&self, o: usize) -> f32 {
        f32::from_bits(u32::from_le_bytes([self.prm[o], self.prm[o + 1], self.prm[o + 2], self.prm[o + 3]]))
    }
    fn u(&self, o: usize) -> f32 {
        self.prm[o] as f32
    }
    fn s(&self, o: usize) -> f32 {
        self.prm[o] as i8 as f32
    }
    fn s16(&self, o: usize) -> f32 {
        i16::from_le_bytes([self.prm[o], self.prm[o + 1]]) as f32
    }

    /// Pone los parámetros (`None` = sin cadenas ni cabeza) y monta las cadenas con el esqueleto: BObjChainA_Build /
    /// BObjChainB_Build. `nodos` = (id, índice del padre o −1), el padre siempre antes.
    pub fn montar(&mut self, prm: Option<&[u8]>, nodos: impl Iterator<Item = (u32, i32)>) {
        let viento = self.viento;
        *self = VIVO0;
        self.viento = viento;
        let Some(p) = prm.filter(|p| p.len() >= TAM) else { return };
        self.prm.copy_from_slice(&p[..TAM]);
        self.ok = true;
        for (k, (id, padre)) in nodos.enumerate().take(NODOS) {
            if !(0x47..=0xFF).contains(&id) || self.n == MAX_ESL {
                continue;
            }
            let a = self.prm[..16].iter().position(|&x| x as u32 == id);
            let b = self.prm[0x2F0..0x2F8].iter().position(|&x| x as u32 == id);
            let (ranura, tipo_b) = match (a, b) {
                (Some(a), _) => (a, false),
                (_, Some(b)) => (b, true),
                _ => continue,
            };
            let arriba = if padre >= 0 { self.de[padre as usize % NODOS] } else { NADA };
            let arriba = if arriba != NADA && self.esl[arriba as usize].tipo_b == tipo_b { arriba } else { NADA };
            let prof = if arriba == NADA { 0 } else { self.esl[arriba as usize].prof + 1 };
            self.esl[self.n] = Eslabon { nodo: k as u8, ranura: ranura as u8, tipo_b, prof, arriba,
                ofs: if tipo_b { ID } else { [0.0; 4] }, ..ESL0 };
            self.de[k] = self.n as u8;
            self.n += 1;
        }
    }

    pub fn activo(&self) -> bool {
        self.ok
    }

    /// BtlObj_SetMoveVec y la pose del luchador: una vez por actualización de 30 Hz. `pos` (m) y `yaw` del port.
    pub fn poner(&mut self, pos: V3, yaw: f32, fijado: bool, mirar: bool) {
        let p = [pos[0] * 10.0, -pos[1] * 10.0, -pos[2] * 10.0];
        self.mov = if self.con_pos { resta(p, self.pos) } else { [0.0; 3] };
        self.con_pos = true;
        self.pos = p;
        self.yaw = (seno(yaw), coseno(yaw));
        self.yaw_puerto = yaw;
        self.fijado = fijado;
        self.mirar = mirar;
        self.pendiente = true;
    }

    /// BtlObj_AddPush: `v` en el mundo del juego, con tope `max` en la suma.
    pub fn empujar(&mut self, v: V3, max: f32) {
        if max <= 0.0 {
            return;
        }
        if largo(self.empuje) < max {
            self.empuje = suma(self.empuje, v);
            let l = largo(self.empuje);
            if l > max {
                self.empuje = por(self.empuje, max / l);
            }
        }
        self.empujado = true;
    }
    /// BtlObj_AddSway.
    pub fn agitar(&mut self, v: f32, max: f32) {
        if max > 0.0 {
            if self.vaiven < max {
                self.vaiven = (self.vaiven + v).min(max);
            }
            self.empujado = true;
        }
    }
    /// Hacia donde mira el luchador, en el mundo del juego.
    pub fn frente(&self) -> V3 {
        [self.yaw.0, 0.0, -self.yaw.1]
    }

    /// Antes de calcular la pose que se dibuja: ¿avanzan las cadenas en ella? `dist` a la cámara (m).
    pub fn empezar(&mut self, dist: f32) {
        self.avanza = self.pendiente && self.ok && dist < LEJOS;
        if self.pendiente && !self.avanza {
            // lejos: sin avanzar, y al volver no arrastra la velocidad acumulada
            for e in self.esl[..self.n].iter_mut() {
                e.antes = None;
            }
        }
    }

    /// Después de la pose: BtlObj_DecayPush y la cabeza.
    pub fn terminar(&mut self, otro: Option<(V3, V3)>) {
        if self.pendiente {
            self.mirada(otro);
        }
        if self.avanza {
            if self.empujado {
                self.empujado = false;
            } else {
                self.empuje = por(self.empuje, 0.85);
                self.vaiven *= 0.85;
            }
        }
        self.avanza = false;
        self.pendiente = false;
    }

    /// Posición del luchador y desfase suavizado desde su cuello (look.offset), para el oponente.
    pub fn mirado(&self) -> Option<(V3, V3)> {
        (self.ok && self.con_pos).then_some((self.pos, self.cuello))
    }

    fn al_mundo(&self, m: &[[f32; 4]; 4]) -> M3 {
        let (s, c) = self.yaw;
        let f = |r: &[f32; 4]| [r[0] * c - r[2] * s, r[1], r[0] * s + r[2] * c];
        [f(&m[0]), f(&m[1]), f(&m[2])]
    }

    fn caos(&mut self) -> f32 {
        // BtlObj_ChaosRand
        if self.caos == 0.0 {
            self.caos = 0.5;
        }
        self.caos = self.caos * 3.9999 * (1.0 - self.caos);
        self.caos
    }

    /// Rotación del nodo `k` (id `id`) si la cambia el movimiento secundario: la cabeza y el cuello mezclados con la
    /// de la animación `q`, o el eslabón de una cadena (avanzándolo si toca). `padre` = matriz del padre y `pos` la del
    /// nodo en el espacio del modelo; `pecho` = fila x del nodo 3.
    pub fn nodo(&mut self, k: usize, id: u32, q: Q, padre: Option<&[[f32; 4]; 4]>, pos: V3, pecho: V3) -> Q {
        if !self.ok {
            return q;
        }
        if id == 0x2E || id == 0x2F {
            return if self.peso > 0.001 { slerp(q, self.giro, self.peso) } else { q };
        }
        if id < 0x47 || k >= NODOS || self.de[k] == NADA {
            return q;
        }
        let e = self.de[k] as usize;
        if let (true, Some(p)) = (self.avanza, padre) {
            let p = self.al_mundo(p);
            let pecho = self.al_mundo(&[[pecho[0], pecho[1], pecho[2], 0.0], [0.0; 4], [0.0; 4], [0.0; 4]])[0];
            self.paso(e, &p, pos, pecho);
        }
        self.esl[e].rot
    }

    /// BObjChainA_Step / BObjChainB_Step: un paso del eslabón `i` con la rotación `p` de su padre en el mundo.
    fn paso(&mut self, i: usize, p: &M3, pos: V3, lado: V3) {
        let mut e = self.esl[i];
        let r = e.ranura as usize;
        let b = e.tipo_b;
        let arriba = (e.arriba != NADA).then(|| self.esl[e.arriba as usize]);
        // ---- velocidad: la del nodo raíz en el cuerpo y la del luchador
        let ritmo = if b { 0.3 } else { 0.2 };
        let mut vel = por(self.mov, ritmo);
        if arriba.is_none() {
            if let Some(a) = e.antes {
                let d = resta(pos, a);
                let (s, c) = self.yaw;
                vel = suma(vel, por([d[0] * c - d[2] * s, d[1], d[0] * s + d[2] * c], ritmo));
            }
            e.antes = Some(pos);
        }
        if largo(vel) > 1388.8888 / 30.0 {
            vel = [0.0; 3];
        }
        // ---- viento con el vaivén de reposo
        let v_fase = if b { 0.0 } else { self.s(0x190 + r) * RAD };
        let fase = if b { 0.0 } else { self.s16(0x1A0 + r * 2) * RAD };
        for (j, d) in [0.1, 0.23, 0.27].into_iter().enumerate() {
            e.reposo[j] = envolver(match arriba {
                None => e.reposo[j] + v_fase + d,
                Some(a) => a.reposo[j] - 0.9,
            });
        }
        let soplo = seno(e.reposo[0] + fase) * 0.25 + (seno(e.reposo[1] + fase) + seno(e.reposo[2] + fase)) * 0.125 + 0.5;
        let w = [self.viento[0], self.viento[1], self.viento[2]];
        let lw = largo(w);
        let mut fuerza = if lw > 0.001 { por(w, self.viento[3] * 0.2 * soplo / lw) } else { [0.0; 3] };
        fuerza = suma(resta(fuerza, por(vel, 0.5)), self.empuje);
        // ---- dirección de reposo del hueso
        let eje = if b {
            let a = self.s(0x2F8 + r) * RAD;
            [0.0, coseno(a), seno(a)]
        } else {
            unidad([self.f(0x10 + r * 4), -self.f(0x50 + r * 4), -self.f(0x90 + r * 4)])
        };
        if self.vaiven > 0.0 {
            fuerza = suma(fuerza, aplicar_inv(p, por(eje, self.vaiven)));
        }
        // ---- agitación
        let (km, kp) = if b { (2.0, 4.0) } else { (1.0, 3.0) };
        let cuanto = largo(self.mov) * km + (largo(self.empuje) + self.vaiven) * kp;
        if b || arriba.is_none() {
            let sg = if b && e.prof & 1 == 0 { -0.1 } else { 0.1 };
            for (j, c) in [0.9, 0.7, 1.3].into_iter().enumerate() {
                e.vaiven[j] = envolver(envolver(e.vaiven[j] + (cuanto * sg * (self.caos() * 0.3 + c)) % (2.0 * PI)));
            }
        } else if let Some(a) = arriba {
            for j in 0..3 {
                e.vaiven[j] = envolver(a.vaiven[j] - PI * 0.5);
            }
        }
        if cuanto > 0.01 {
            let (k, la, lb) = if b {
                (cuanto * self.f(0x320 + r * 4) * 0.5, PI / 6.0, 0.08726646)
            } else {
                let m = self.u(0x1C0 + r) * RAD;
                (cuanto * self.f(0x1D0 + r * 4) * 0.1, m, m)
            };
            let a = (seno(e.vaiven[0]) + seno(e.vaiven[1])) * 0.5 * k;
            fuerza = girar_eje(fuerza, lado, a.max(-la).min(la));
            let a = seno(e.vaiven[2]) * k;
            fuerza = girar_y(fuerza, a.max(-lb).min(lb));
        }
        let mut tira = resta(fuerza, vel);
        if b {
            tira[1] += self.f(0x300 + r * 4);
            let tira = aplicar_inv(p, tira);
            let l = largo(tira);
            let t = (l * 0.2).max(0.1).min(0.5);
            let actual = rotar(eje, e.rot);
            let meta = if l > 0.0001 { por(tira, 1.0 / l) } else { eje };
            let mut d = rotar(actual, de_vectores(actual, meta, t));
            // el giro del padre desde el paso anterior: la punta se queda atrás
            let q1 = de_matriz(p);
            d = rotar(d, qmul(qinv(q1), e.ofs));
            e.ofs = q1;
            let t = envolver(atan2(d[2], d[1]) - atan2(eje[2], eje[1]));
            let (amax, amin) = (self.s(0x340 + r) * RAD, self.s(0x348 + r) * RAD);
            if t < amax {
                d = girar_x(d, amax - t);
            }
            if amin < t {
                d = girar_x(d, amin - t);
            }
            d[0] = d[0].max(-0.099_833_4).min(0.099_833_4); // sin(±0.1)
            e.rot = de_vectores(eje, unidad(d), 1.0);
        } else {
            let am = self.f(0x150 + r * 4);
            let o = [e.ofs[0], e.ofs[1], e.ofs[2]];
            let o = suma(vel, por(resta(o, vel), am));
            e.ofs = [o[0], o[1], o[2], 0.0];
            tira = suma(tira, por(o, self.f(0x110 + r * 4)));
            tira[1] += self.f(0x2A0 + r * 4);
            let tira = suma(aplicar_inv(p, tira), por(eje, self.f(0x260 + r * 4)));
            let l = largo(tira);
            let meta = if l > 0.0001 { de_vectores(eje, por(tira, 1.0 / l), self.f(0x210 + r * 4)) } else { ID };
            let rigido = self.u(0x2E0 + r) * 0.01;
            let t = if rigido > 0.0 { ((1.0 - rigido) * 0.5 + l * 0.05 * rigido).max(0.05).min(0.5) } else { 0.5 };
            let mut q = slerp(e.rot, meta, t);
            // Quat_LimitAngle
            let lim = self.u(0x250 + r) * RAD;
            if lim < PI && q[3].abs() <= 0.999999 && coseno(lim * 0.5) >= q[3] {
                q = de_eje([q[0], q[1], q[2]], lim);
            }
            let bis = self.u(0x100 + r) * RAD;
            if bis > 0.0 {
                q = bisagra(q, eje, self.prm[0xD0 + r], self.s16(0xE0 + r * 2) * RAD, bis);
            }
            e.rot = q;
        }
        let m = e.rot[0] * e.rot[0] + e.rot[1] * e.rot[1] + e.rot[2] * e.rot[2] + e.rot[3] * e.rot[3];
        if !(m > 0.5 && m < 1.5) {
            e.rot = ID; // un dato raro no deja el hueso roto para siempre
        } else {
            let k = 1.0 / sqrt(m);
            for c in e.rot.iter_mut() {
                *c *= k;
            }
        }
        self.esl[i] = e;
    }

    /// Guarda la matriz del padre de la cabeza y la posición del cuello de la pose recién calculada.
    pub fn cabeza(&mut self, padre: &[[f32; 4]; 4], cuello: V3) {
        if !self.ok || !self.pendiente {
            return;
        }
        let (s, c) = self.yaw;
        // look.offset: del cuello al luchador, suavizado 0.2 (BtlChar_UpdateLookOffset)
        let n = [-(cuello[0] * c - cuello[2] * s), -cuello[1], -(cuello[0] * s + cuello[2] * c)];
        self.cuello = suma(self.cuello, por(resta(n, self.cuello), 0.2));
        self.padre_cabeza = self.al_mundo(padre);
    }

    /// BtlChar_UpdateLook. `otro` = `mirado()` del oponente.
    fn mirada(&mut self, otro: Option<(V3, V3)>) {
        if !self.ok {
            return;
        }
        let mut meta = 0.0;
        let activa = if !self.mirar { true } else { self.fijado };
        if let (true, Some((pos, cuello))) = (activa, otro) {
            let delta = resta(pos, self.pos);
            let blanco = unidad(resta(suma(delta, self.cuello), cuello));
            // Vec4_Lerp(target, dir, 0.3)
            self.dir = suma(blanco, por(resta(self.dir, blanco), 0.3));
            let (inc_cuello, inc_cabeza) = (self.s(0x353) * RAD, self.s(0x354) * RAD);
            let l = aplicar_inv(&self.padre_cabeza, self.dir);
            let mut l = unidad(girar_x(l, -inc_cuello)); // inversa de RotX(neckPitch) · padre
            let yaw = atan2(-l[0], -l[2]);
            let cabeceo = -asen(l[1]) + yaw.abs() * 0.2;
            let (lado, alto) = if self.siguiendo { (1.8, 1.0) } else { (1.5, 0.6) };
            if yaw.abs() < lado && cabeceo.abs() < alto {
                if !self.siguiendo {
                    let f = self.frente();
                    // a menos de 90° de su rumbo
                    self.siguiendo = delta[0] * f[0] + delta[2] * f[2] > 0.0;
                }
            } else {
                self.siguiendo = false;
            }
            if self.siguiendo {
                let (arriba, abajo, lado) = (self.u(0x351) * RAD, -self.u(0x352) * RAD, self.u(0x350) * RAD);
                let eje = unidad(cruz(l, [0.0, 1.0, 0.0]));
                let a = -asen(l[1]) - yaw.abs() * l[1] * 0.2;
                if a > arriba {
                    l = girar_eje(l, eje, a - arriba);
                }
                if a < abajo {
                    l = girar_eje(l, eje, a - abajo);
                }
                // el y del mundo en el espacio de la cabeza, y después el suyo
                let ejes = [girar_x(aplicar_inv(&self.padre_cabeza, [0.0, 1.0, 0.0]), -inc_cuello), [0.0, 1.0, 0.0]];
                for e in ejes {
                    let a = atan2(-l[0], -l[2]);
                    if a < -lado {
                        l = girar_eje(l, e, -lado - a);
                    }
                    if a > lado {
                        l = girar_eje(l, e, lado - a);
                    }
                }
                let q = de_vectores([0.0, 0.0, -1.0], unidad(l), 0.5);
                let x = [1.0, 0.0, 0.0];
                self.giro = qmul(de_eje(x, inc_cuello * 0.5), qmul(q, de_eje(x, inc_cabeza * 0.5)));
                meta = if self.mirar && self.fijado { 1.0 } else { 0.0 };
            }
        } else {
            self.siguiendo = false;
        }
        self.peso += (meta - self.peso) * 0.3;
    }
}

fn asen(x: f32) -> f32 {
    let x = x.max(-1.0).min(1.0);
    atan2(x, sqrt(1.0 - x * x))
}

/// La bisagra de BObjChainA_Step: limita el giro alrededor del propio hueso.
fn bisagra(q: Q, eje: V3, tipo: u8, ofs: f32, lim: f32) -> Q {
    let lado = match tipo {
        0 => [0.0, eje[2], -eje[1]],
        1 => [-eje[2], 0.0, eje[0]],
        2 => [eje[1], -eje[0], 0.0],
        _ => return q,
    };
    let v = [q[0], q[1], q[2]];
    if largo(v) < 1e-5 || largo(lado) < 1e-5 {
        return q;
    }
    let g = de_vectores(unidad(lado), unidad(v), 1.0);
    let mut a = 2.0 * atan2(sqrt((1.0 - g[3] * g[3]).max(0.0)), g[3]);
    if punto(eje, [g[0], g[1], g[2]]) < 0.0 {
        a = -a;
    }
    let a = envolver(a + ofs);
    let t = PI - lim;
    if t >= a.abs() {
        return q;
    }
    let a = if a > 0.0 { t } else { -t } - a;
    let k = coseno(a);
    if k > 0.0 { slerp(ID, conjugar(q, de_eje(eje, a)), k) } else { ID }
}

/// Bytes del personaje `chara` y viento de los escenarios dentro de cadenas.bin.
pub const fn despl(chara: u32) -> usize {
    CAB + N_ESC * 16 + chara as usize * TAM
}
pub const fn despl_viento(esc: usize) -> usize {
    CAB + esc * 16
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const IDENT: [[f32; 4]; 4] = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

    fn f(p: &mut [u8], o: usize, v: f32) {
        p[o..o + 4].copy_from_slice(&v.to_le_bytes());
    }

    /// Una cadena A de dos huesos que cuelga (+y del juego = abajo), ids 0x50 y 0x51, y límites de la cabeza.
    fn prm() -> Vec<u8> {
        let mut p = vec![0u8; TAM];
        (p[0], p[1]) = (0x50, 0x51);
        for r in 0..2 {
            f(&mut p, 0x50 + r * 4, -1.0); // eje = (0, 1, 0)
            f(&mut p, 0x210 + r * 4, 1.0);
            f(&mut p, 0x260 + r * 4, 1.0);
            p[0x250 + r] = 60;
        }
        (p[0x350], p[0x351], p[0x352]) = (70, 34, 6);
        p
    }

    fn correr(v: &mut Vivo, n: usize, vel: f32) -> Q {
        let mut q = ID;
        for i in 0..n {
            v.poner([0.0, 0.0, i as f32 * vel], 0.0, true, true);
            v.empezar(0.0);
            q = v.nodo(0, 0x50, ID, Some(&IDENT), [0.0; 3], [1.0, 0.0, 0.0]);
            v.nodo(1, 0x51, ID, Some(&IDENT), [0.0; 3], [1.0, 0.0, 0.0]);
            v.terminar(None);
        }
        q
    }

    #[test]
    fn quieto_cuelga_y_al_volar_se_queda_atras() {
        let mut v = VIVO0;
        v.montar(Some(&prm()), [(0x50, -1), (0x51, 0)].into_iter());
        assert_eq!((v.n, v.esl[1].arriba, v.esl[1].prof), (2, 0, 1));
        let q = correr(&mut v, 30, 0.0);
        assert!(q[3] > 0.9999, "{q:?}");
        // adelante en el port (+z) = −z del juego: la punta se va a +z
        let q = correr(&mut v, 60, 0.5);
        let d = rotar([0.0, 1.0, 0.0], q);
        assert!(d[2] > 0.3, "{d:?}");
        // nunca pasa de su límite (60°)
        assert!(2.0 * atan2(sqrt(1.0 - q[3] * q[3]), q[3]) < 61.0 * RAD);
    }

    /// El oponente a 45° a un lado: la cabeza gira hacia él; detrás (más allá del límite) vuelve a su sitio.
    #[test]
    fn la_cabeza_sigue_hasta_el_limite_y_vuelve() {
        let mut v = VIVO0;
        v.montar(Some(&prm()), core::iter::empty());
        let mut mirar = |p: V3| {
            for _ in 0..40 {
                v.poner([0.0; 3], 0.0, true, true);
                v.empezar(0.0);
                v.cabeza(&IDENT, [0.0, -15.0, 0.0]);
                v.terminar(Some((p, [0.0, 15.0, 0.0])));
            }
            (v.peso, rotar([0.0, 0.0, -1.0], v.giro))
        };
        // delante en el juego = −z; a la derecha x+
        let (p, d) = mirar([50.0, 0.0, -50.0]);
        // la mitad del giro en cada nodo: 22.5°
        assert!(p > 0.99 && (d[0] - 0.3827).abs() < 0.02, "{p} {d:?}");
        let (p, _) = mirar([50.0, 0.0, 40.0]);
        assert!(p < 0.01, "{p}");
    }

    #[test]
    fn seno_del_port() {
        for i in -700..700 {
            let a = i as f32 * 0.01;
            assert!((seno(a) - a.sin()).abs() < 0.001, "{a}");
        }
    }
}
