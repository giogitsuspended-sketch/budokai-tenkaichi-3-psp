//! Clase de efecto 1 de las técnicas: la ráfaga de disparos (EftVolley, src/battle/eft_h.c:462-900), sus
//! proyectiles (EftBlastObj, eft_o_b.c) y el apuntado de cada disparo (EftVolleyAim_*, eft_det_a.c:262-651). La usan
//! 61 técnicas del plantel (p. ej. la 0x180 de Vegeta y varias de Gohan y Krilin).
//!
//! Una ráfaga (instancia de la ranura) sigue los eventos de la técnica del luchador: apunta en el START, dispara en
//! cada evento cuya fase tiene emisores en el paquete (cabecera +0x27) y crea proyectiles: en la fase 1 (FIRE)
//! `rafaga` de ellos (EftShotParam.volley) que vuelan y golpean; en las demás, uno quieto y sin golpe en el nodo del
//! evento (la bola que se forma en la mano). Los disparos de la fase 1 los mueve la ráfaga (EftVolleyAim_Steer:
//! persiguen al nodo 0x11 del rival girando como mucho `giro` por paso) tras abrirlos en abanico
//! (EftVolleyAim_Spread, tipo de apuntado de la cabecera +0x06); el proyectil solo copia la posición (PLACED). Cada
//! proyectil deja un registro de golpe por paso (dos esferas o dos cápsulas desde su salida, radio = escala × anchura
//! de estela) que la batalla prueba (`batalla::EfeTec::vol_reg`) y le devuelve (`resultado`).
//!
//! Reservas: 2 ráfagas y 30 proyectiles por luchador (el juego: 2 instancias por ranura y una lista de 60 proyectiles
//! para los dos luchadores). Los proyectiles se identifican por número de serie (el juego, por el puntero de la tarea).
//!
//! Diferencias: no se portan los modelos (flag 0x20000, EftBlastObj_CreateWithModel / UpdateModel: las técnicas
//! 0x26E / 0x26F quedan quietas y sin golpe porque sus pasos de animación son los que las sueltan), EftBlastObj_SetSel
//! (solo 0x26E / 0x26F), el movimiento del rival por cuadro en la persecución (0, como `tecnicas::perseguir`), y
//! BtlCharApi_ObjQuery24D610 (¿quedan eventos FIRE en la animación?): el último disparo es el que completa
//! `disparos`. Los guiones de apuntado de los tipos 7 / 8 (gEftVolleyAimScripts, 0x2C46B0 -> 0x2C4620 y 0x2C4660) salen
//! de la memoria del juego en marcha: el volcado de datos de la descompilación los trae a cero. Sin el rival fijado (el port no da su
//! nodo 0x11) el disparo sigue recto.

use crate::emisor::{p, Conjunto, Ctx, Instancia, Partes};
use crate::impacto::Peticion;
use crate::linea_tiempo::{LineaTiempo, ABORT};
use crate::ptcl::{cruz, esc, norm, punto, res, sum, Azar, Blk, V3};
use crate::tecnicas::{perseguir, rampa, DefRanura, Resultado};

pub const VOLEAS: usize = 2;
pub const DISPAROS: usize = 30;
pub const OBJETOS: usize = 30;

// EftVolleyWork.flags (include/battle/eft_h.h)
const V_ENDING: u32 = 0x1;
const V_DEAD: u32 = 0x2;
const V_4: u32 = 0x4;
const V_8: u32 = 0x8;
const V_AIMED2: u32 = 0x10;
const V_AIMED: u32 = 0x40;
const V_FIRED: u32 = 0x100;
const V_1C6: u32 = 0x200;
const V_800: u32 = 0x800;
const V_1000: u32 = 0x1000;

// EftBlastObj.flags (include/battle/eft_o.h)
const O_ALIVE: u32 = 0x1;
const O_STOP: u32 = 0x2;
const O_DYING: u32 = 0x4;
const O_STUCK: u32 = 0x20;
const O_FROZEN: u32 = 0x40;
const O_NO_HIT: u32 = 0x80;
const O_HELD: u32 = 0x100;
const O_PLACED: u32 = 0x200;
const O_TIMED: u32 = 0x400;
const O_LAST: u32 = 0x800;
const O_ANIM: u32 = 0x2000;

const PI: f32 = 3.14159265;
fn grados(x: f32) -> f32 {
    x * PI / 180.0
}
fn largo(v: V3) -> f32 {
    crate::sqrt(punto(v, v))
}
fn sin(a: f32) -> f32 {
    unsafe { psp::math::sinf(a) }
}
fn cos(a: f32) -> f32 {
    unsafe { psp::math::cosf(a) }
}
fn acos(d: f32) -> f32 {
    let d = d.clamp(-1.0, 1.0);
    crate::batalla::atan2(crate::sqrt(1.0 - d * d), d)
}
fn asin(d: f32) -> f32 {
    let d = d.clamp(-1.0, 1.0);
    crate::batalla::atan2(d, crate::sqrt(1.0 - d * d))
}
/// EftMath_WrapAngle: a −π..π.
fn envolver(mut a: f32) -> f32 {
    while a > PI {
        a -= 2.0 * PI;
    }
    while a < -PI {
        a += 2.0 * PI;
    }
    a
}
/// BtlScene_RandRangeF.
fn azar(az: &mut Azar, a: f32, b: f32) -> f32 {
    a + (b - a) * az.f()
}
/// EftMath_RotateAboutAxis (Rodrigues).
fn girar_eje(v: V3, eje: V3, a: f32) -> V3 {
    let (c, s) = (cos(a), sin(a));
    sum(sum(esc(v, c), esc(cruz(eje, v), s)), esc(eje, punto(eje, v) * (1.0 - c)))
}
/// Mtx_RotateX(pitch) + Mtx_RotateY(yaw) aplicados a (0, 0, 1): la dirección de cabeceo `pitch` (asin(−y)) y rumbo
/// `yaw` (atan2(x, z)).
fn dir_de(pitch: f32, yaw: f32) -> V3 {
    let cp = cos(pitch);
    [cp * sin(yaw), -sin(pitch), cp * cos(yaw)]
}

/// EftVolleyAim_GetNodeSide.
fn lado_nodo(n: i32) -> i32 {
    if (0x20..=0x2D).contains(&n) { 1 } else { 0 }
}

/// EftVolleyAim_Spread: gira `dir` un rumbo / cabeceo que dependen del tipo de apuntado, del número del disparo y del
/// azar. `dist2`: distancia al cuadrado entre los luchadores; `altitud`: la del luchador (unidades del juego).
/// Devuelve el guion de dirección (0 / 1 en los tipos 7 / 8, si no −1).
#[allow(clippy::too_many_arguments)]
fn abrir(dir: &mut V3, kind: i32, side: i32, index: i32, count: i32, dist2: f32, altitud: f32, az: &mut Azar) -> i32 {
    let mut jit_v = grados(1.0);
    let mut jit_h = jit_v;
    let mut script = -1;
    let mut spr_h = grados(12.5);
    let mut spr_v = grados(10.0);
    if kind == 9 {
        return -1;
    }
    if kind == 7 || kind == 8 {
        spr_h = grados(12.5) * 0.5;
        jit_h = grados(1.0) * 0.5;
    } else if kind == 10 {
        spr_h = grados(12.5) * 0.02;
        jit_h = grados(1.0) * 0.02;
        spr_v = grados(10.0) * 0.05;
        jit_v = grados(1.0) * 0.05;
    } else if kind == 12 {
        jit_h = grados(1.0) * 0.05;
        spr_h = grados(12.5) * 0.05;
        spr_v = grados(10.0) * 0.05;
        jit_v = grados(1.0) * 0.05;
    } else if index == 0 {
        spr_h = grados(12.5) * 0.1;
        spr_v = grados(10.0) * 0.1;
    } else if dist2 < 250000.0 {
        let t = if 10000.0 < dist2 { 0.5 + (1.0 - 0.5) * ((dist2 - 10000.0) / 240000.0) } else { 0.5 };
        spr_h *= t;
        spr_v *= t;
    }
    let cuenta = count.max(1) as f32;
    let (yaw, mut pitch) = match kind {
        0 => (azar(az, -spr_h - jit_h, spr_h + jit_h), azar(az, -spr_v - jit_v, spr_v + jit_v)),
        1 => (spr_h * 2.0 / cuenta * index as f32 - spr_h + azar(az, -jit_h, jit_h),
            azar(az, (-spr_v - jit_v) * 0.5, (spr_v + jit_v) * 0.5)),
        2 => {
            if index >= 4 {
                let mut t = 1.0;
                for _ in 0..index / 4 {
                    t *= 0.5;
                }
                spr_h *= t;
                spr_v *= t;
            }
            let mut yaw = spr_h + azar(az, -jit_h, jit_h);
            if index % 2 != side {
                yaw = -yaw;
            }
            (yaw, azar(az, -spr_v - jit_v, spr_v + jit_v))
        }
        3 => {
            let a = azar(az, -PI, PI);
            (spr_h * sin(a) + azar(az, -jit_h, jit_h), spr_v * cos(a) + azar(az, -jit_v, jit_v))
        }
        4 => {
            let mut a = PI * 2.0 / (count + 2) as f32;
            let half = index / 2;
            a = if index % 2 == side { a * (half + 1) as f32 + -PI / 2.0 } else { envolver(-PI / 2.0 - a * (half + 1) as f32) };
            (spr_h * cos(a) + azar(az, -jit_h, jit_h), spr_v * sin(a) + azar(az, -jit_v, jit_v))
        }
        5 | 6 => {
            // count − 1 == 0 da π / 0 en el juego (una sola bala en estos tipos no existe en los datos): sin dividir
            let mut a = if count > 1 { PI / (count - 1) as f32 } else { 0.0 };
            let half = index / 2;
            a = if index % 2 == side { a * half as f32 } else { PI - a * half as f32 };
            if kind == 6 && half % 2 == 1 {
                spr_h *= 0.5;
                spr_v *= 0.5;
            }
            (spr_h * cos(a) + azar(az, -jit_h, jit_h), spr_v * sin(a) + azar(az, -jit_v, jit_v))
        }
        7 | 8 => {
            script = kind - 7;
            dir[1] = 0.0;
            let yaw = azar(az, -spr_h - jit_h, spr_h + jit_h);
            (yaw, if kind == 7 { PI / 2.0 } else { PI / 4.0 })
        }
        10 => {
            let mut yaw = spr_h + jit_h;
            let pitch = azar(az, -spr_v - jit_v, spr_v + jit_v);
            if index & 1 != 0 {
                yaw = -yaw;
            }
            (yaw, pitch)
        }
        11 => (spr_h - spr_h * 2.0 / cuenta * index as f32 + azar(az, -jit_h, jit_h),
            azar(az, (-spr_v - jit_v) * 0.5, (spr_v + jit_v) * 0.5)),
        12 => {
            let yaw = if index == 0 {
                0.0
            } else if index & 1 != 0 {
                (index / 2) as f32 * spr_h + spr_h + azar(az, 0.0, jit_h)
            } else {
                -((index / 2) as f32 * spr_h + spr_h + azar(az, 0.0, jit_h))
            };
            (yaw, azar(az, -spr_v - jit_v, spr_v + jit_v))
        }
        _ => (0.0, 0.0),
    };
    if !(kind == 7 || kind == 8) && altitud < 30.0 && pitch < 0.0 {
        pitch *= 0.4;
    }
    let d = [dir[0].clamp(-1.0, 1.0), dir[1].clamp(-1.0, 1.0), dir[2].clamp(-1.0, 1.0)];
    let rx = envolver(asin(-d[1]) + pitch);
    let ry = envolver(crate::batalla::atan2(d[0], d[2]) + yaw);
    *dir = dir_de(rx, ry);
    script
}

/// Un disparo de la ráfaga (EftVolleyShot con su EftVolleyAimShot).
#[derive(Clone, Copy)]
struct Disparo {
    pos: V3,
    dir: V3,
    script: i32,
    /// Lo que se aparta del blanco (EftVolleyShot.unk30).
    off: V3,
    speed: f32,
    max_turn: f32,
    /// 1 disparado, 2 último, 4 lo mueve la ráfaga.
    flags: u8,
    time: f32,
    /// Proyectil: índice en la reserva y número de serie.
    obj: Option<(u8, u16)>,
}
const DISPARO0: Disparo =
    Disparo { pos: [0.0; 3], dir: [0.0; 3], script: -1, off: [0.0; 3], speed: 0.0, max_turn: 0.0, flags: 0, time: 0.0, obj: None };

/// gEftVolleyAimScripts: (EFT_VOLLEY_OP_*, t0, t1, v0, v1). Suben, se frenan y caen sobre el blanco (0: el Genocide Blast) o
/// pasan de largo por encima y vuelven (1).
const GUIONES: [&[(u8, u8, u8, u8, u8)]; 2] = [
    &[(2, 14, 24, 10, 5), (2, 25, 35, 6, 10), (1, 0, 10, 3, 10), (1, 11, 20, 10, 100), (1, 21, 50, 110, 100),
        (1, 51, 60, 100, 50), (3, 0, 0, 50, 6)],
    &[(2, 14, 24, 10, 5), (2, 25, 35, 6, 10), (1, 0, 2, 20, 0), (1, 8, 16, 0, 10), (1, 16, 20, 10, 100),
        (1, 29, 33, 100, 10), (4, 4, 4, 0, 0), (3, 16, 16, 60, 3), (6, 32, 32, 1, 0)],
];

impl Disparo {
    /// EftVolleyAim_Update (eft_det_a.c:565) y EftVolleyAim_Steer. `vel` / `giro`: los de la ráfaga.
    fn guiar(&mut self, ctx: &Ctx, vel: f32, giro: f32, az: &mut Azar) {
        let mut de_frente = false;
        // EftVolleyAim_GetToOpponent, sin la altura
        let hacia = |l: f32| match ((ctx.nodo)(0x11), (ctx.nodo_rival)(0x11)) {
            (Some(a), Some(b)) if largo([b[0] - a[0], 0.0, b[2] - a[2]]) > 1e-3 => esc(norm([b[0] - a[0], 0.0, b[2] - a[2]]), l),
            _ => [0.0; 3],
        };
        let t = self.time;
        for &(op, t0, t1, v0, v1) in GUIONES.get(self.script as usize).copied().unwrap_or(&[]) {
            let (t0, t1, v0, v1) = (t0 as f32, t1 as f32, v0 as f32, v1 as f32);
            if t < t0 || t > t1 {
                continue;
            }
            let k = if t != t0 { (t - t0) / (t1 - t0) } else { 1.0 };
            let entre = (v0 + (v1 - v0) * k) * 0.1;
            match op {
                1 => self.max_turn = giro * entre,
                2 => self.speed = vel * entre,
                3 => {
                    // BtlScene_RandRange(0, n) == 0: una vez de cada n + 1
                    let uno_de = |az: &mut Azar, n: f32| azar(az, 0.0, n + 1.0) < 1.0;
                    let r;
                    if uno_de(az, v1) || self.flags & 2 != 0 {
                        (self.off, r) = ([0.0; 3], v0 * 0.04);
                    } else if uno_de(az, (v1 * 0.5) as i32 as f32) {
                        (self.off, r) = ([0.0; 3], v0 * 0.4);
                    } else {
                        let d = match ((ctx.nodo)(0x11), (ctx.nodo_rival)(0x11)) {
                            (Some(a), Some(b)) => largo(res(b, a)),
                            _ => v0,
                        };
                        (self.off, r) = (hacia(d.min(v0) * -0.5), v0);
                    }
                    self.off = [self.off[0] + azar(az, -r, r), 0.0, self.off[2] + azar(az, -r, r)];
                }
                4 => self.off = hacia(-1000.0),
                5 => {
                    let c = if largo([self.pos[0], 0.0, self.pos[2]]) > 1e-3 { norm(self.pos) } else { [0.0; 3] };
                    let h = hacia(-1000.0);
                    self.off = [h[0] - c[0] * 400.0, -1000.0, h[2] - c[2] * 400.0];
                }
                6 => de_frente = v0 != 0.0,
                _ => {}
            }
        }
        if let Some(obj) = (ctx.nodo_rival)(0x11).map(|o| sum(o, self.off)) {
            // t = distancia / velocidad (tope 15): adelanta el movimiento del rival por cuadro × t × 0.5
            let t = (largo(res(obj, self.pos)) / self.speed.max(1e-3)).min(15.0);
            let mov = (ctx.nodo_rival)(crate::emisor::MOV_RIVAL).unwrap_or([0.0; 3]);
            let d = norm(res(sum(obj, esc(mov, t * 0.5)), self.pos));
            self.dir = norm(self.dir);
            let c = punto(d, self.dir);
            let t = acos(c.clamp(0.0, 1.0)).min(self.max_turn);
            let eje = cruz(self.dir, d);
            if (!de_frente || c > 0.0) && t > 0.0 && largo(eje) > 1e-6 {
                self.dir = norm(girar_eje(self.dir, norm(eje), t));
            }
        }
        self.pos = sum(self.pos, esc(self.dir, self.speed));
    }
}

/// Una ráfaga (EftVolleyWork).
#[derive(Clone, Copy)]
struct Volea {
    vivo: bool,
    ranura: u8,
    estado: u8,
    flags: u32,
    inst: Instancia,
    ligado: u32,
    congelado: bool,
    speed: f32,
    turn: f32,
    scale: f32,
    end_time: f32,
    end_limit: f32,
    aim: V3,
    dir: V3,
    unk60: V3,
    fired: i32,
    volleys: i32,
    side: i32,
    disparos: [Disparo; DISPAROS],
}
const VOLEA0: Volea = Volea { vivo: false, ranura: 0, estado: 0, flags: 0, inst: Instancia::nuevo(), ligado: 0,
    congelado: false, speed: 0.0, turn: 0.0, scale: 1.0, end_time: 0.0, end_limit: 0.0, aim: [0.0, 0.0, 1.0],
    dir: [0.0, 0.0, 1.0], unk60: [0.0; 3], fired: 0, volleys: 0, side: 0, disparos: [DISPARO0; DISPAROS] };

/// Un proyectil (EftBlastObj).
#[derive(Clone, Copy)]
struct Objeto {
    vivo: bool,
    serie: u16,
    ranura: u8,
    flags: u32,
    /// sel[0]: fase y nodo de los emisores que mueve.
    sel_kind: u8,
    sel_node: u8,
    inst: Instancia,
    ligado: u32,
    congelado: bool,
    start: V3,
    pos: V3,
    prev: V3,
    vel: V3,
    dir: V3,
    target: V3,
    scale: f32,
    speed: f32,
    life_left: f32,
    delay: f32,
    trail_w: f32,
    trail_t: f32,
    /// Lo que dejó la pasada de golpes (task->result: bit 0 posición, bit 2 parar) y el punto.
    res: u8,
    res_pos: V3,
    impactado: bool,
}
const OBJETO0: Objeto = Objeto { vivo: false, serie: 0, ranura: 0, flags: 0, sel_kind: 0, sel_node: 0,
    inst: Instancia::nuevo(), ligado: 0, congelado: false, start: [0.0; 3], pos: [0.0; 3], prev: [0.0; 3],
    vel: [0.0; 3], dir: [0.0, 0.0, 1.0], target: [0.0; 3], scale: 1.0, speed: 0.0, life_left: 0.0, delay: 0.0,
    trail_w: 0.0, trail_t: 0.0, res: 0, res_pos: [0.0; 3], impactado: false };

/// Registro de golpe de un proyectil en el paso (EftBlastObj_AddHit), coordenadas del juego.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegDisparo {
    pub serie: u16,
    pub ranura: u8,
    pub pos: V3,
    pub prev: V3,
    /// pose.vel: la de su creación mientras lo lleva la ráfaga (EftBlastObj_SetDir no la recalcula). Es la que da el
    /// rumbo del golpe (BtlColl_GetHitDir).
    pub vel: V3,
    /// Salida (forma 1: dos cápsulas desde aquí hasta pos y prev).
    pub start: V3,
    pub radio: f32,
    pub capsulas: bool,
    /// EFT_HIT_FLAG_LAST: el último golpe de la técnica.
    pub ultimo: bool,
    /// `NO_ESCENARIO` | `NO_LUCHADOR` | `VARIOS`.
    pub modo: u8,
}
/// EFT_HIT_FLAG_NEVER: no se prueba contra el escenario.
pub const NO_ESCENARIO: u8 = 1;
/// EFT_HIT_FLAG_NO_MODE1: no golpea a un luchador.
pub const NO_LUCHADOR: u8 = 2;
/// Técnica de varios golpes (EFT_TASK_MULTI): sigue tocando y golpea cada cierto número de pasos.
pub const VARIOS: u8 = 4;

/// EftEmit_UpdateNodesReq (como `tecnicas::Blast::nodos`): liga cada hueco la primera vez que sale su evento.
pub(crate) fn ligar_nodos(inst: &mut Instancia, ligado: &mut u32, congelado: &mut bool, def: &DefRanura, ev: u32, ctx: &Ctx) {
    const BITS: [u32; 6] = [2, 4, 8, 0x10, 0x20, 0x40];
    if ev & ABORT != 0 {
        *congelado = true;
    }
    if *congelado {
        return;
    }
    for i in 0..6 {
        if *ligado & (1 << i) == 0 {
            if ev & BITS[i] != 0 {
                *ligado |= 1 << i;
                if def.nodos[i] >= 0 {
                    inst.fijar_nodo(i, def.nodos[i]);
                    inst.fijar_nodo2(i, def.nodos2[i]);
                }
            } else if *ligado & 1 != 0 && def.nodos[0] >= 0 {
                inst.fijar_nodo(i, def.nodos[0]);
            }
        }
    }
    inst.ligar_c(def.flags, &def.nodos_c, ev);
    inst.refrescar_nodos(ctx);
}

/// EftEmit_IsPartDeferred: los emisores de una fase que el paquete dispara como proyectiles, con su nodo (unkA) de
/// esa fase o el 5, no los mueve la ráfaga.
pub(crate) fn diferido(c: &Conjunto, part: &Blk) -> bool {
    let (phase, a) = (part.b(p::PHASE), part.b(p::NODE));
    if (c.cabecera().b(0x27) >> phase.min(7)) & 1 == 0 {
        return false;
    }
    a == 5 || matches!((phase, a), (0, 0) | (1, 1) | (3, 2) | (4, 3) | (5, 4))
}

/// Las ráfagas y los proyectiles de un luchador.
pub struct Rafagas {
    voleas: [Volea; VOLEAS],
    objetos: [Objeto; OBJETOS],
    serie: u16,
    regs: [Option<RegDisparo>; OBJETOS],
    /// Altitud del luchador en unidades del juego (BtlCharApi_GetAltitude): la pone quien llama.
    pub altitud: f32,
}

impl Rafagas {
    pub const fn nuevo() -> Rafagas {
        Rafagas { voleas: [VOLEA0; VOLEAS], objetos: [OBJETO0; OBJETOS], serie: 0, regs: [None; OBJETOS], altitud: 0.0 }
    }

    pub fn vaciar(&mut self) {
        self.voleas = [VOLEA0; VOLEAS];
        self.objetos = [OBJETO0; OBJETOS];
        self.regs = [None; OBJETOS];
    }

    /// EftVolley_Init: una ráfaga nueva de la ranura (nada si no queda ninguna libre).
    pub fn empezar(&mut self, ranura: u8, c: &Conjunto, def: &DefRanura) {
        let Some(w) = self.voleas.iter_mut().find(|w| !w.vivo) else { return };
        *w = VOLEA0;
        w.vivo = true;
        w.ranura = ranura;
        w.speed = def.velocidad;
        w.turn = def.giro;
        w.scale = def.escala;
        w.inst.iniciar(c);
        w.end_limit = c.end_frames();
        if def.id == 0x1C6 {
            w.flags |= V_1C6;
        }
        if (def.id as u16).wrapping_sub(0x26E) < 2 {
            w.flags |= V_800 | V_1000;
        }
    }

    /// ¿Alguna ráfaga o proyectil vivo?
    pub fn activas(&self) -> usize {
        self.voleas.iter().filter(|w| w.vivo).count() + self.objetos.iter().filter(|o| o.vivo).count()
    }

    /// Los registros de golpe del último paso.
    pub fn registros(&self) -> impl Iterator<Item = RegDisparo> + '_ {
        self.regs.iter().flatten().copied()
    }

    /// Lo que la pasada de golpes devuelve al proyectil `serie` (EftBlastObj_PostUpdate en el paso siguiente): golpe a
    /// un luchador = parar (resultado 4); escenario = queda clavado en el punto y para (resultado 5, EftHit_CalcResult,
    /// eft_a.c:657). Pide su impacto una vez
    /// (EftHit_SpawnTechImpact, como `Ranuras::resultado`).
    pub fn resultado(&mut self, serie: u16, r: Resultado, defs: &[DefRanura], imp: &mut Option<Peticion>) {
        let Some(o) = self.objetos.iter_mut().find(|o| o.vivo && o.serie == serie) else { return };
        let def = defs.get(o.ranura as usize).copied().unwrap_or(DefRanura::VACIA);
        let dir = norm(res(o.prev, o.pos));
        let pedido = match r {
            Resultado::Golpe(q) => {
                o.res |= 4;
                o.res_pos = q;
                (def.impacto >= 0).then_some((def.impacto, def.esc_impacto, 0.5, q))
            }
            Resultado::Escenario(q) => {
                o.res |= 5;
                o.res_pos = q;
                (def.suelo >= 0).then_some((def.suelo, def.esc_suelo, 1.0, q))
            }
            Resultado::Parar => {
                o.res |= 4;
                None
            }
            Resultado::Lucha(_) => None, // una ráfaga (dos disparos o más) no entra en el choque de rayos
        };
        if let Some((id, escala, subida, pos)) = pedido {
            if !o.impactado {
                o.impactado = true;
                *imp = Some(Peticion { grupo: 1, id: id as i32, pos, dir, escala, subida });
            }
        }
    }

    fn vivo(&self, h: Option<(u8, u16)>) -> bool {
        h.and_then(|(i, s)| self.objetos.get(i as usize).map(|o| o.vivo && o.serie == s && o.flags & O_ALIVE != 0))
            .unwrap_or(false)
    }

    /// Un paso de 30 Hz de las ráfagas y los proyectiles. `ev`: eventos de la técnica del luchador (línea de tiempo);
    /// `conjs` / `defs`: los de las 5 ranuras. Devuelve si alguna ráfaga de técnica acabó (flag 0xA8).
    #[allow(clippy::too_many_arguments)]
    pub fn paso(&mut self, conjs: &[Option<Conjunto>; 5], defs: &[DefRanura; 5], ev: u32, linea: &mut LineaTiempo,
        ctx: &Ctx, p: &mut Partes) -> bool {
        self.regs = [None; OBJETOS];
        let mut a8 = false;
        // EftBlastObj_PostUpdate del paso anterior
        for o in self.objetos.iter_mut().filter(|o| o.vivo) {
            if o.res & 1 != 0 {
                o.pos = o.res_pos;
                o.flags |= O_STUCK;
            }
            if o.res & 4 != 0 {
                o.flags |= O_STOP;
            }
            o.res = 0;
        }
        for k in 0..VOLEAS {
            if !self.voleas[k].vivo {
                continue;
            }
            let r = self.voleas[k].ranura as usize;
            let (Some(c), Some(def)) = (conjs.get(r).copied().flatten(), defs.get(r).copied()) else {
                self.voleas[k].vivo = false;
                continue;
            };
            if self.actualizar_volea(k, &c, &def, ev, linea, ctx, p) {
                // EftVolley_Term: con técnica, flag 0xA8
                self.voleas[k].vivo = false;
                if def.kind != 0 {
                    a8 = true;
                }
            }
        }
        let mut nr = 0;
        for o in self.objetos.iter_mut().filter(|o| o.vivo) {
            let r = o.ranura as usize;
            let (Some(c), Some(def)) = (conjs.get(r).copied().flatten(), defs.get(r).copied()) else {
                o.vivo = false;
                continue;
            };
            if let Some(reg) = o.actualizar(&c, &def, ev, ctx, p) {
                if nr < OBJETOS {
                    self.regs[nr] = Some(reg);
                    nr += 1;
                }
            }
        }
        a8
    }

    /// EftVolley_Update. Devuelve si la ráfaga muere.
    #[allow(clippy::too_many_arguments)]
    fn actualizar_volea(&mut self, k: usize, c: &Conjunto, def: &DefRanura, ev: u32, linea: &mut LineaTiempo,
        ctx: &Ctx, p: &mut Partes) -> bool {
        let t = |b: u32| ev & b != 0;
        let kind = c.cabecera().b(6) as i32;
        let mut next = false;
        {
            let w = &mut self.voleas[k];
            ligar_nodos(&mut w.inst, &mut w.ligado, &mut w.congelado, def, ev, ctx);
            if w.flags & V_AIMED == 0 {
                if t(2) {
                    w.apuntar(kind, ctx);
                    w.estado = 0;
                    w.flags |= V_AIMED;
                } else if t(4) {
                    w.estado = 0;
                    w.flags |= V_AIMED;
                }
            }
            if w.flags & V_AIMED != 0 {
                match w.estado {
                    0 => {
                        if t(4) {
                            w.flags |= V_AIMED2;
                            w.unk60 = w.inst.pos_hueco(1);
                            w.apuntar(kind, ctx);
                            w.estado = 1;
                        }
                    }
                    1 | 3 => next = true,
                    2 => {
                        if t(4) && def.flags & 0x800 != 0 {
                            w.unk60 = w.inst.pos_hueco(1);
                            w.apuntar(kind, ctx);
                        }
                        if t(8) {
                            w.flags |= V_ENDING | V_8;
                            w.estado = 3;
                        }
                    }
                    _ => {}
                }
            }
        }
        let alive = self.actualizar_disparos(k, c, def, ev, linea, ctx, p);
        let w = &mut self.voleas[k];
        if !alive && w.flags & V_FIRED != 0 && w.volleys >= def.disparos as i32 {
            w.flags |= V_ENDING;
        }
        if t(ABORT) {
            if w.flags & V_8 == 0 {
                w.flags |= V_4;
            }
            w.flags |= V_ENDING;
        }
        // EftVolley_UpdateParts: los emisores propios (no los diferidos; con 0x800, tampoco los de fase 5)
        let ctx2 = Ctx { escala: w.scale, dir: w.dir, pos: w.unk60, ..*ctx };
        w.inst.mask = (ev >> 1) & 0x3F;
        let solo_800 = w.flags & V_800 != 0;
        w.inst.crear_partes_si(c, p, &ctx2, w.flags & V_ENDING != 0, w.flags & V_4 != 0,
            &|part| !diferido(c, part) && !(solo_800 && part.b(p::PHASE) == 5));
        if next {
            w.estado += 1;
        }
        if w.flags & V_ENDING != 0 {
            w.end_time += 1.0;
        }
        if !alive && w.flags & V_DEAD != 0 {
            return true;
        } else if w.flags & V_ENDING != 0 && (w.flags & V_4 != 0 || w.end_time >= w.end_limit) {
            w.flags |= V_DEAD;
        }
        false
    }

    /// EftVolley_UpdateShots + EftVolley_PruneShots: dispara con el evento del paso y guía los disparos vivos.
    #[allow(clippy::too_many_arguments)]
    fn actualizar_disparos(&mut self, k: usize, c: &Conjunto, def: &DefRanura, ev: u32, linea: &mut LineaTiempo,
        ctx: &Ctx, p: &mut Partes) -> bool {
        let (phase, sub) = if ev & 2 != 0 {
            (0, 0)
        } else if ev & 4 != 0 {
            linea.reanudar(); // EftTechEvt_RequestRestart
            (1, 1)
        } else if ev & 0x10 != 0 {
            (3, 2)
        } else if ev & 0x20 != 0 {
            (4, 3)
        } else if ev & 0x40 != 0 {
            (5, 4)
        } else {
            (-1, 0)
        };
        if phase >= 0 && (c.cabecera().b(0x27) >> phase) & 1 != 0 {
            self.disparar(k, c, def, phase, sub, ctx, p);
        }
        let ending = self.voleas[k].flags & V_ENDING != 0;
        let mut alive = false;
        let (vel, giro) = (self.voleas[k].speed, self.voleas[k].turn);
        for i in 0..DISPAROS {
            let h = self.voleas[k].disparos[i].obj;
            if !self.vivo(h) {
                self.voleas[k].disparos[i].obj = None;
                continue;
            }
            alive = true;
            let s = &mut self.voleas[k].disparos[i];
            if s.flags & 4 != 0 {
                s.guiar(ctx, vel, giro, &mut p.azar_tiro);
                // EftBlastObj_SetTarget(handle, 1, shot): el proyectil toma la posición del disparo
                if let Some((oi, _)) = h {
                    let o = &mut self.objetos[oi as usize];
                    o.flags |= O_PLACED;
                    o.target = s.pos;
                }
            }
            if ending {
                if let Some((oi, _)) = h {
                    self.objetos[oi as usize].flags |= O_STOP; // EftBlastObj_Stop
                }
            }
            s.time += 1.0;
        }
        alive
    }

    /// EftVolley_Fire: crea los proyectiles del evento en el nodo de disparo.
    #[allow(clippy::too_many_arguments)]
    fn disparar(&mut self, k: usize, c: &Conjunto, def: &DefRanura, phase: i32, sub: i32, ctx: &Ctx, p: &mut Partes) {
        let n = if phase == 1 { (def.rafaga as i32).max(1) } else { 1 };
        let count = def.disparos as i32;
        let kind = c.cabecera().b(6) as i32;
        let altitud = self.altitud;
        // EftVolleyAim_GetFighterDistSq (unidades del juego): sin el rival fijado, lejos
        let dist2 = match ((ctx.nodo)(0x11), (ctx.nodo_rival)(0x11)) {
            (Some(a), Some(b)) => punto(res(a, b), res(a, b)),
            _ => 1.0e9,
        };
        for i in 0..n {
            // EftVolley_AllocShot: el último libre
            let Some(si) = (0..DISPAROS).rev().find(|&j| self.voleas[k].disparos[j].obj.is_none()) else { break };
            let Some(oi) = self.objetos.iter().position(|o| !o.vivo) else { break };
            let w = &mut self.voleas[k];
            let mut s = DISPARO0;
            let nodo;
            if w.flags & V_1C6 != 0 {
                s.flags |= 2;
                nodo = if i == 0 { 0x1F } else { 0x2D };
            } else {
                // BtlCharApi_ObjQuery24D610(objId, 0x400, 4) <= 0 (no quedan FIRE): el que completa los disparos
                if phase == 1 && w.volleys + 1 >= count {
                    s.flags |= 2;
                }
                nodo = w.inst.nodo_hueco(1).unwrap_or(-1);
            }
            if w.flags & V_1000 != 0 {
                s.pos = (ctx.nodo)(0x36).unwrap_or(ctx.pos);
                s.dir = w.aim;
                abrir(&mut s.dir, 0xB, 1, w.fired, count, dist2, altitud, &mut p.azar_tiro);
            } else {
                s.pos = (if nodo >= 0 { (ctx.nodo)(nodo) } else { None }).unwrap_or_else(|| w.inst.pos_hueco(1));
                s.dir = w.aim;
            }
            let mut vida = 0.0;
            if phase == 1 {
                vida = def.vida / 30.0;
                if w.flags & V_1C6 == 0 {
                    if s.flags & 4 == 0 {
                        w.side = lado_nodo(w.inst.nodo_hueco(1).unwrap_or(-1));
                    }
                    s.flags |= 4;
                    // EftVolleyAim_InitShot
                    s.script = abrir(&mut s.dir, kind, w.side, w.fired, count, dist2, altitud, &mut p.azar_tiro);
                    s.speed = w.speed;
                    s.max_turn = w.turn;
                }
            }
            let (ranura, scale, speed) = (w.ranura, w.scale, w.speed);
            let inst = w.inst;
            let (ligado, congelado) = (w.ligado, w.congelado);
            let mut o = self.nuevo_objeto(c, def, ranura, &inst, ligado, congelado, (phase as u8, sub as u8), s.pos, s.dir,
                vida, scale, speed, ctx);
            let serie = o.serie;
            let w = &mut self.voleas[k];
            if w.flags & V_1000 != 0 {
                o.flags |= O_ANIM;
                if w.fired >= count - 1 {
                    o.flags |= O_LAST;
                }
            }
            if phase == 1 {
                if s.flags & 2 != 0 {
                    o.flags |= O_LAST;
                }
            } else {
                o.flags |= O_NO_HIT | O_FROZEN;
            }
            s.flags |= 1;
            s.obj = Some((oi as u8, serie));
            w.disparos[si] = s;
            w.flags |= V_FIRED;
            w.fired += 1;
            if phase == 1 {
                w.volleys += 1;
            }
            self.objetos[oi] = o;
        }
    }
}

impl Rafagas {
    /// EftBlastObj_Create + EftBlastObj_Init: un proyectil que mueve los emisores de la fase y el nodo `sel`, con los
    /// huecos de nodos de quien lo crea; `vida` en segundos (0 = hasta que lo paren).
    #[allow(clippy::too_many_arguments)]
    fn nuevo_objeto(&mut self, c: &Conjunto, def: &DefRanura, ranura: u8, inst: &Instancia, ligado: u32, congelado: bool,
        sel: (u8, u8), pos: V3, dir: V3, vida: f32, scale: f32, speed: f32, ctx: &Ctx) -> Objeto {
        // la mitad alta es de los registros de efectos/clases.rs
        self.serie = self.serie.wrapping_add(1) & 0x7FFF;
        let mut o = OBJETO0;
        o.vivo = true;
        o.serie = self.serie;
        o.ranura = ranura;
        (o.sel_kind, o.sel_node) = sel;
        o.inst.iniciar(c);
        o.inst.copiar_nodos(inst);
        o.ligado = ligado;
        o.congelado = congelado;
        const HUECO: [i32; 7] = [0, 1, 3, 4, 5, -1, -1];
        let hueco = HUECO[(sel.1 as usize).min(6)];
        if hueco >= 0 && def.nodos[hueco as usize] >= 0 {
            o.inst.fijar_nodo(hueco as usize, def.nodos[hueco as usize]);
            o.inst.refrescar_nodos(ctx);
        }
        o.flags = O_ALIVE;
        if vida > 0.0 {
            o.flags |= O_TIMED;
            o.life_left = vida * 30.0;
        }
        o.scale = scale;
        o.speed = speed;
        o.start = pos;
        o.pos = pos;
        o.dir = dir;
        o.prev = (ctx.nodo)(0x11).unwrap_or(pos);
        o.vel = esc(dir, speed);
        o.delay = 1.0;
        o.trail_w = c.cabecera().f(0x08); // EftEmit_InitState: trailWidth = width0
        o
    }

    /// Un proyectil suelto para la clase 4 (EftRingShot_Fire, efectos/clases.rs), que lo gobierna con las funciones de
    /// abajo; None sin sitio.
    #[allow(clippy::too_many_arguments)]
    pub fn crear_suelto(&mut self, c: &Conjunto, def: &DefRanura, ranura: u8, inst: &Instancia, ligado: u32,
        congelado: bool, sel: (u8, u8), pos: V3, dir: V3, vida: f32, scale: f32, speed: f32, ultimo: bool, ctx: &Ctx)
        -> Option<(u8, u16)> {
        let i = self.objetos.iter().position(|o| !o.vivo)?;
        let mut o = self.nuevo_objeto(c, def, ranura, inst, ligado, congelado, sel, pos, dir, vida, scale, speed, ctx);
        if ultimo {
            o.flags |= O_LAST; // EftBlastObj_MarkLast
        }
        let h = (i as u8, o.serie);
        self.objetos[i] = o;
        Some(h)
    }
    fn suelto(&mut self, h: (u8, u16)) -> Option<&mut Objeto> {
        self.objetos.get_mut(h.0 as usize).filter(|o| o.vivo && o.serie == h.1)
    }
    /// EftBlastObj_SetNoHit y, con `quieto`, SetFrozen: los de las secuencias (EftShotTech_FireShots) no golpean.
    pub fn sin_golpe(&mut self, h: (u8, u16), quieto: bool) {
        if let Some(o) = self.suelto(h) {
            o.flags |= if quieto { O_NO_HIT | O_FROZEN } else { O_NO_HIT };
        }
    }
    /// EftBlastObj_Stop.
    pub fn parar(&mut self, h: (u8, u16)) {
        if let Some(o) = self.suelto(h) {
            o.flags |= O_STOP;
        }
    }
    /// EftBlastObj_IsAlive.
    pub fn sigue(&self, h: (u8, u16)) -> bool {
        self.vivo(Some(h))
    }
    /// EftBlastObj_SetHeld: sus registros no golpean a un luchador.
    pub fn retener(&mut self, h: (u8, u16), on: bool) {
        if let Some(o) = self.suelto(h) {
            o.flags = if on { o.flags | O_HELD } else { o.flags & !O_HELD };
        }
    }
    /// EftBlastObj_SetTarget: la posición la pone quien lo creó (None: vuelve a volar solo).
    pub fn llevar(&mut self, h: (u8, u16), pos: Option<V3>) {
        if let Some(o) = self.suelto(h) {
            o.flags &= !O_PLACED;
            if let Some(q) = pos {
                o.flags |= O_PLACED;
                o.target = q;
            }
        }
    }
    /// EftBlastObj_SetDir.
    pub fn apuntar(&mut self, h: (u8, u16), dir: V3) {
        if let Some(o) = self.suelto(h) {
            o.dir = dir;
            o.vel = esc(dir, o.speed);
        }
    }
    /// EftBlastObj_SetDelay: pasos quieto antes de moverse.
    pub fn retrasar(&mut self, h: (u8, u16), pasos: f32) {
        if let Some(o) = self.suelto(h) {
            o.delay = pasos;
        }
    }
    /// EftBlastObj_SetPrevPos.
    pub fn poner_previa(&mut self, h: (u8, u16), pos: V3) {
        if let Some(o) = self.suelto(h) {
            o.prev = pos;
        }
    }
}

impl Volea {
    /// EftVolley_Aim: la dirección de apuntado (EftAim_GetDir / GetDirKeep: la da quien llama en `ctx.dir`) y la de
    /// los emisores: la misma, recta arriba (tipo 7) o levantada 45° (tipo 8).
    fn apuntar(&mut self, kind: i32, ctx: &Ctx) {
        self.aim = norm(ctx.dir);
        self.dir = self.aim;
        match kind {
            7 => self.dir = [0.0, -1.0, 0.0],
            8 => {
                let d = [self.dir[0].clamp(-1.0, 1.0), self.dir[1].clamp(-1.0, 1.0), self.dir[2].clamp(-1.0, 1.0)];
                let pitch = envolver(asin(-d[1]) + PI / 4.0);
                let yaw = envolver(crate::batalla::atan2(d[0], d[2]));
                self.dir = norm(dir_de(pitch, yaw));
            }
            _ => {}
        }
    }
}

impl Objeto {
    /// EftBlastObj_Update. Devuelve el registro de golpe del paso; muerto, `vivo` = false.
    fn actualizar(&mut self, c: &Conjunto, def: &DefRanura, ev: u32, ctx: &Ctx, p: &mut Partes) -> Option<RegDisparo> {
        ligar_nodos(&mut self.inst, &mut self.ligado, &mut self.congelado, def, ev, ctx);
        if self.delay <= 0.0 && def.flags & 2 == 0 && self.flags & (O_STUCK | O_FROZEN) == 0 {
            self.prev = self.pos;
            if self.flags & O_PLACED != 0 {
                self.pos = self.target;
            } else {
                if def.giro > 0.0 {
                    self.dir = perseguir(self.pos, self.dir, ctx, self.speed, def.giro);
                    self.vel = esc(self.dir, self.speed);
                }
                self.pos = sum(self.pos, self.vel);
            }
        }
        if self.delay > 0.0 {
            self.delay -= 1.0;
        }
        if self.flags & O_TIMED != 0 {
            self.life_left -= 1.0;
            if self.life_left <= 0.0 {
                self.flags |= O_STOP;
            }
        }
        if ev & ABORT != 0 {
            self.flags |= O_STOP;
        }
        // EftBlastObj_UpdateParts: los emisores de su fase con su nodo o el 5
        let ctx2 = Ctx { escala: self.scale, dir: self.dir, pos: self.pos, ..*ctx };
        self.inst.mask = (ev >> 1) & 0x3F;
        let (sk, sn) = (self.sel_kind, self.sel_node);
        self.inst.crear_partes_si(c, p, &ctx2, self.flags & O_STOP != 0, false,
            &|part| part.b(p::PHASE) == sk && (part.b(p::NODE) == sn || part.b(p::NODE) == 5));
        if self.flags & O_DYING != 0 {
            self.vivo = false;
            return None;
        } else if self.flags & O_STOP != 0 {
            self.flags |= O_DYING;
            return None;
        } else if self.flags & O_NO_HIT == 0 {
            let h = c.cabecera();
            rampa(&mut self.trail_w, &mut self.trail_t, (h.f(0x08), h.f(0x0C), h.f(0x10), h.f(0x14), h.f(0x18),
                h.f(0x1C)), true);
            if def.forma == 0 || def.forma == 1 {
                return Some(RegDisparo { serie: self.serie, ranura: self.ranura, pos: self.pos, prev: self.prev,
                    vel: self.vel, start: self.start, radio: self.scale * self.trail_w, capsulas: def.forma == 1,
                    ultimo: self.flags & O_LAST != 0,
                    modo: if self.flags & O_HELD != 0 { NO_LUCHADOR } else { 0 } });
            }
        }
        None
    }
}
