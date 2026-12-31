//! Clases de efecto 3, 4, 5, 7 y 8 de las técnicas y el objeto de la clase 6 (src/battle del juego):
//!
//! - 3 `EftSweep` (eft_i.c:1330): el rayo que barre: su punta recorre un arco alrededor de la boca y deja marcas en el
//!   escenario que estallan 10 pasos después;
//! - 4 `EftRingShot` (eft_l_b.c): disparos que esperan en un anillo alrededor del rival (0x26D) o del luchador (0x18D) y
//!   salen todos a la vez; una bola que sube y se reparte en lluvia (0x156, 0x1DC, 0x2EC); un estallido clavado en el
//!   rival (0x197, 0x198, 0x200, 0x2A4). Sus disparos son los EftBlastObj de efectos/volea.rs;
//! - 5 `EftMulti` (eft_j.c:227) y sus discos `EftDisc` (eft_o_c.c, eft_p.c);
//! - 6 `EftPropShot` (eft_j.c:640): el rayo de la clase 0 (tecnicas.rs `Blast`) con un modelo en la mano y en la cabeza
//!   del disparo; aquí solo el modelo (`Prop`);
//! - 7 `EftFollow` (eft_i.c:1760): los emisores sobre el cuerpo durante la carga corporal. El golpe es el de la carrera
//!   (batalla.rs), que avisa con `EfeTec::golpe_cuerpo`;
//! - 8 `EftObjTech` (eft_k.c:1063): el objeto que se queda en el rival (modelo o anillos).
//!
//! Los registros de golpe salen con los de las ráfagas (`batalla::EfeTec::vol_reg`), con número de serie desde
//! `SERIE0`. Los modelos y mallas los dibuja graficos/objetos_tec.rs con lo que deja `Clases::dibujos`. Todo en
//! coordenadas del juego. Los nodos del rival se piden a `Ctx::nodo_rival` con el bit `RIVAL` (siempre, sin mirar si
//! está fijado).
//!
//! Diferencias: no se portan el tinte del escenario de la flag 0x200 (como en las demás clases), la destrucción de
//! objetos del escenario al barrer (BtlStage_DestroyObj).

use crate::emisor::{p, Conjunto, Ctx, Instancia, Partes};
use crate::impacto::Peticion;
use crate::linea_tiempo::{LineaTiempo, ABORT};
use crate::ptcl::{aplicar, asin, cruz, envolver, esc, norm, punto, res, rot_x, rot_y, rot_z, sum, Azar, IDENT, M3, V3};
use crate::tecnicas::{perseguir, rampa, DefRanura, Resultado};
use crate::volea::{diferido, ligar_nodos, Rafagas, RegDisparo, NO_ESCENARIO, NO_LUCHADOR, VARIOS};

const PI: f32 = 3.14159265;
/// Los números de serie de estos registros (los de las ráfagas no llegan).
pub const SERIE0: u16 = 0x8000;
/// Bit que se suma al nodo del rival en `Ctx::nodo_rival`: el nodo de su modelo, esté fijado o no.
pub const RIVAL: i32 = 0x100;
const OBRAS: usize = 2;
const DISCOS: usize = 10;
const ANILLOS: usize = 3;
const TIROS: usize = 20;
const MARCAS: usize = 15;
const REGS: usize = OBRAS + DISCOS;

fn sin(a: f32) -> f32 {
    unsafe { psp::math::sinf(a) }
}
fn cos(a: f32) -> f32 {
    unsafe { psp::math::cosf(a) }
}
fn atan2(y: f32, x: f32) -> f32 {
    crate::batalla::atan2(y, x)
}
fn largo(v: V3) -> f32 {
    crate::sqrt(punto(v, v))
}
fn uni(v: V3) -> V3 {
    [v[0].clamp(-1.0, 1.0), v[1].clamp(-1.0, 1.0), v[2].clamp(-1.0, 1.0)]
}
fn escalar(m: &M3, k: V3) -> M3 {
    [esc(m[0], k[0]), esc(m[1], k[1]), esc(m[2], k[2])]
}

/// Qué se dibuja en un `Dibujo`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Que {
    /// El modelo de la ranura (p<pers>_r<n>.bin).
    Modelo,
    /// El disco común A (clase 5 en la mano) con la paleta indicada, o el B (con las texturas de la ranura si `propia`).
    DiscoA(u8),
    DiscoB { propia: bool },
    /// El anillo de la ranura (p<pers>_m<n>.bin).
    Anillo,
}

/// Un modelo o malla en su sitio: matriz de vector fila (ya con la escala), posición y alfa (0x80 = 1.0).
#[derive(Clone, Copy, Debug)]
pub struct Dibujo {
    pub ranura: u8,
    pub que: Que,
    pub m: M3,
    pub pos: V3,
    pub alfa: f32,
}

// ---- clase 6: el objeto del disparo ----------------------------------------------------------------------------

/// EftProp (eft_j.c, EftPropShot_InitProp).
#[derive(Clone, Copy)]
pub struct Prop {
    pub flags: u32,
    scale: f32,
    fly: f32,
    bob: f32,
    bob_step: f32,
    bob_amp: f32,
    off_y: f32,
    pos: V3,
    /// Matriz del último paso (nada si aún no se colocó).
    pub m: Option<M3>,
    /// 0x19A: la mano del luchador es el objeto (EftPropShot.flags 0x800); espera a que vuelva (0x1000).
    pub mano: bool,
    pub espera: bool,
    /// BtlCharApi_ObjSetFlag100: la mano del luchador, escondida.
    pub esconde: bool,
}
pub const PROP0: Prop = Prop { flags: 0, scale: 1.0, fly: 1.0, bob: 0.0, bob_step: 0.0, bob_amp: 0.0, off_y: 0.0,
    pos: [0.0; 3], m: None, mano: false, espera: false, esconde: false };

impl Prop {
    /// EftPropShot_InitProp.
    pub fn iniciar(id: i16, az: &mut Azar) -> Prop {
        let mut q = PROP0;
        (q.scale, q.fly, q.flags) = match id {
            0x165 => {
                q.bob_step = (az.f() * 0.1 + 0.05) * PI;
                q.bob_amp = az.f() * 0.4 + 0.4;
                (0.4, 1.0, 0x30)
            }
            0x166 => (0.6, 1.0, 0x10),
            0x19A => (1.0, 1.0, 8),
            0x1F7 => (1.0, 1.0, 0x10),
            0x1F8 => (3.0, 1.0, 8),
            0x1F9 => (2.0, 1.0, 8),
            0x2C1 => (1.0, 5.0, 0x18),
            _ => (0.0, 0.0, 0),
        };
        q.mano = id == 0x19A;
        q
    }

    /// EftPropShot_UpdateProp: en la mano mientras carga, en la cabeza del disparo al salir. `fin`: el disparo acaba.
    pub fn paso(&mut self, ev: u32, fin: bool, mano: V3, cabeza: V3, dir: V3) {
        if ev & 2 != 0 {
            if self.flags & 0x10 != 0 {
                self.flags |= 0x40;
            }
            self.pos = mano;
            self.flags |= 1;
        }
        if ev & 4 != 0 {
            if self.flags & 0x10 == 0 {
                self.flags |= 0x40;
            }
            self.flags = (self.flags & !1) | 2;
        }
        if fin {
            self.flags &= !0x40;
        }
        if self.flags & 1 != 0 {
            if self.flags & 0x10 != 0 {
                self.pos = mano;
            }
            if self.flags & 0x20 != 0 {
                self.bob += self.bob_step;
                self.off_y += envolver(cos(self.bob)) * self.bob_amp;
            }
        }
        if self.flags & 2 != 0 {
            self.pos = cabeza;
            self.scale = self.fly;
        }
        self.m = None;
        if self.flags & 0x40 != 0 {
            let mut m = escalar(&IDENT, [self.scale; 3]);
            if self.flags & 8 != 0 {
                m = rot_y(&m, PI);
            }
            self.m = Some(rot_y(&rot_x(&m, asin(-dir[1])), atan2(dir[0], dir[2])));
        }
    }

    pub fn dibujo(&self, ranura: u8) -> Option<Dibujo> {
        self.m.map(|m| Dibujo { ranura, que: Que::Modelo, m, pos: sum(self.pos, [0.0, self.off_y, 0.0]), alfa: 128.0 })
    }
}

// ---- clase 5: discos -------------------------------------------------------------------------------------------

const D_ALIVE: u32 = 0x1;
const D_END: u32 = 0x2;
const D_DEAD: u32 = 0x4;
const D_HELD: u32 = 0x8;
const D_FLYING: u32 = 0x20;
const D_SHOWN: u32 = 0x40;
const D_KILL: u32 = 0x200;
const D_MOVED: u32 = 0x2000;

/// EftDisc de una técnica (tipos 2, en la mano, y 4, lanzado desde el nodo).
#[derive(Clone, Copy)]
struct Disco {
    vivo: bool,
    /// EftJPiece.flags & 2: ya se soltó.
    suelto: bool,
    serie: u16,
    flags: u32,
    kind: u8,
    paleta: u8,
    mano: bool,
    ultimo: bool,
    inst: Instancia,
    trail_w: f32,
    trail_t: f32,
    pos: V3,
    prev: V3,
    dir: V3,
    scale: f32,
    size: f32,
    speed: f32,
    turn: f32,
    timer: f32,
    grow: f32,
    grown: f32,
    alpha: f32,
    age: f32,
    life: f32,
    fade: f32,
    fade_left: f32,
    roll: f32,
    bank: f32,
    spin: f32,
    rot_x: f32,
    rot_y: f32,
    m: M3,
    impactado: bool,
}
const DISCO0: Disco = Disco { vivo: false, suelto: false, serie: 0, flags: 0, kind: 0, paleta: 0, mano: false,
    ultimo: false, inst: Instancia::nuevo(), trail_w: 0.0, trail_t: 0.0, pos: [0.0; 3], prev: [0.0; 3],
    dir: [0.0, 0.0, 1.0], scale: 1.0, size: 1.0, speed: 0.0, turn: 0.0, timer: 0.0, grow: 0.0, grown: 0.0, alpha: 0.0,
    age: 0.0, life: 0.0, fade: 1.0, fade_left: 0.0, roll: 0.0, bank: 0.0, spin: 0.0, rot_x: 0.0, rot_y: 0.0, m: IDENT,
    impactado: false };

/// EftDisc_Home (eft_p.c): `perseguir` con el giro reducido por el alabeo (|cur.y × to.z − cur.z × to.y| × `bank`: 3.5
/// en las técnicas, 1.5 o 0 en los ki blasts).
pub fn guiar_disco(pos: V3, dir: V3, speed: f32, turn: f32, bank: f32, ctx: &Ctx) -> V3 {
    let cur = norm(dir);
    let Some(obj) = (ctx.nodo_rival)(0x11) else { return cur };
    let cuadros = if speed != 0.0 { largo(res(obj, pos)) / speed } else { 0.0 };
    let mov = (ctx.nodo_rival)(crate::emisor::MOV_RIVAL).unwrap_or([0.0; 3]);
    let to = norm(res(sum(obj, esc(mov, cuadros.min(15.0) * 0.5)), pos));
    let k = ((cur[1] * to[2] - cur[2] * to[1]) * bank).clamp(-1.0, 1.0);
    // `perseguir` acota el ángulo pedido con `max`; el juego acota y después multiplica por 1 − |k|
    let d = punto(to, cur).min(1.0);
    if d <= 0.0 {
        return cur;
    }
    let mut ang = atan2(crate::sqrt(1.0 - d * d), d);
    if cuadros > 2.0 {
        ang /= cuadros * 0.5;
    }
    let giro = turn.min(ang) * (1.0 - k.abs());
    let eje = norm(cruz(cur, to));
    let (c, s) = (cos(giro), sin(giro));
    norm(sum(sum(esc(cur, c), esc(cruz(eje, cur), s)), esc(eje, punto(eje, cur) * (1.0 - c))))
}

impl Disco {
    /// EftDisc_Update y EftDisc_SpawnParts. Devuelve el registro de golpe del paso.
    fn paso(&mut self, c: &Conjunto, def: &DefRanura, ranura: u8, ev: u32, ctx: &Ctx, ps: &mut Partes)
        -> Option<RegDisparo> {
        let mut reg = None;
        if def.flags & 2 == 0 {
            let mut pitch = 0.0;
            if self.flags & D_HELD != 0 {
                if self.timer < self.grow {
                    self.grown = (self.timer / self.grow).clamp(0.0, 1.0);
                    self.alpha = self.grown * 127.0;
                } else {
                    self.grown = 1.0;
                    self.alpha = 127.0;
                }
                let (a, b) = if self.mano { (0x14, 0x15) } else { (0x22, 0x23) };
                let (a, b) = ((ctx.nodo)(a).unwrap_or(ctx.pos), (ctx.nodo)(b).unwrap_or(ctx.pos));
                self.pos = sum(b, esc(norm(res(b, a)), self.size * 3.0));
                self.pos[1] += cos(envolver(self.timer * 0.04 * PI));
            }
            if self.flags & D_FLYING != 0 {
                self.dir = guiar_disco(self.pos, self.dir, self.speed, self.turn, 3.5, ctx);
                self.prev = if self.flags & D_MOVED != 0 { self.pos } else { (ctx.nodo)(0x11).unwrap_or(self.pos) };
                self.pos = sum(self.pos, esc(self.dir, self.speed));
                pitch = asin(-self.dir[1]);
                if self.kind == 4 {
                    self.alpha = if self.timer < self.grow { (self.timer / self.grow).clamp(0.0, 1.0) * 127.0 } else { 127.0 };
                }
                if self.life - self.fade <= self.age || self.flags & D_END != 0 {
                    self.alpha = (self.fade_left / self.fade.max(1e-3)).clamp(0.0, 1.0) * 127.0;
                    self.fade_left -= 1.0;
                }
                if self.kind == 2 {
                    if let Some(o) = (ctx.nodo_rival)(0x11).and_then(|_| (ctx.nodo_rival)(3 | RIVAL)) {
                        let v = norm(res(o, self.pos));
                        if punto(self.dir, v) >= 0.0 {
                            let lado = self.dir[2] * v[0] - self.dir[0] * v[2];
                            self.bank = (lado * PI * 1.2).clamp(-PI / 4.0, PI / 4.0);
                        }
                    }
                }
                self.age += 1.0;
                if self.life <= self.age {
                    self.flags |= D_DEAD;
                }
                self.flags |= D_MOVED;
            }
            if self.grown <= 0.0 || self.alpha <= 0.0 {
                self.flags &= !D_SHOWN;
            } else {
                self.flags |= D_SHOWN;
            }
            if self.kind < 3 {
                self.rot_y = envolver(-(self.rot_y + self.spin));
            } else {
                self.rot_x = envolver(self.rot_x + self.spin);
            }
            let m = escalar(&IDENT, [self.scale * self.size * self.grown; 3]);
            let m = rot_z(&rot_x(&rot_y(&m, self.rot_y), self.rot_x), envolver(self.bank + self.roll));
            self.m = rot_y(&rot_x(&m, envolver(pitch)), atan2(self.dir[0], self.dir[2]));
            if self.flags & D_END != 0 && self.flags & D_SHOWN == 0 {
                self.flags |= D_DEAD;
            }
            // EftDisc_SpawnParts: los emisores del nodo 5 que no son de la fase 1 (en la mano) o de la 0 (volando)
            let (held, vuela) = (self.flags & D_HELD != 0, self.flags & D_FLYING != 0);
            let ctx2 = Ctx { escala: self.scale, dir: self.dir, pos: self.pos, ..*ctx };
            self.inst.mask = (ev >> 1) & 0x3F;
            self.inst.crear_partes_si(c, ps, &ctx2, self.flags & (D_END | D_DEAD) != 0, self.flags & D_KILL != 0, &|q| {
                let f = q.b(p::PHASE);
                q.b(p::NODE) == 5 && (held && f != 1 || vuela && f != 0)
            });
            estela(c, &mut self.trail_w, &mut self.trail_t);
            if vuela && self.flags & (D_END | D_DEAD) == 0 && def.flags & 1 != 0 {
                reg = Some(RegDisparo { serie: self.serie, ranura, pos: self.pos, prev: self.prev,
                    vel: esc(self.dir, self.speed), start: self.pos,
                    radio: self.trail_w * 3.0, capsulas: false, ultimo: self.ultimo, modo: 0 });
            }
            self.timer += 1.0;
        }
        if self.flags & D_DEAD != 0 {
            self.vivo = false;
        }
        reg
    }
}

/// EftEmit_UpdateTrailWidth.
fn estela(c: &Conjunto, w: &mut f32, t: &mut f32) {
    let h = c.cabecera();
    rampa(w, t, (h.f(0x08), h.f(0x0C), h.f(0x10), h.f(0x14), h.f(0x18), h.f(0x1C)), true);
}

// ---- las tareas -------------------------------------------------------------------------------------------------

// flags comunes (EFT_SWEEP_*, EftMulti.flags, EFT_RINGSHOT_*, EftObjTech.flags llevados a un solo juego)
const ENDING: u32 = 0x1;
const DEAD: u32 = 0x2;
const NOW: u32 = 0x4;
const STOP_SEEN: u32 = 0x8;
const TRAIL: u32 = 0x10;
const STARTED: u32 = 0x20;
const PREV_OK: u32 = 0x40;
const MOVIDO: u32 = 0x80;
// clase 4
const R_SHOT: u32 = 0x100;
const R_LAUNCHED: u32 = 0x200;
const R_DONE: u32 = 0x400;
const R_PATH: u32 = 0x800;
// clase 5
const M_EN_MANO: u32 = 0x1000;
const M_TODOS: u32 = 0x2000;
// clase 8 (los números de EftObjTech.flags desplazados)
const T_CUERPO: u32 = 0x1_0000; // 1: acaban los emisores del cuerpo
const T_CLAVADO: u32 = 0x2_0000; // 0x400
const T_CLAVADO2: u32 = 0x4_0000; // 0x800
const T_COGIDO: u32 = 0x8_0000; // 0x1000
const T_SUELTO: u32 = 0x10_0000; // 0x2000
const T_VISTO: u32 = 0x20_0000; // 0x4000
const T_VISTO_INICIO: u32 = 0x40_0000; // 0x8000
const T_VUELA: u32 = 0x80_0000; // 0x10000
const T_APRIETA: u32 = 0x100_0000; // 0x20000
const T_ANCHO2: u32 = 0x200_0000; // 0x200

/// Un disparo de la clase 4 (EftRingShotOne).
#[derive(Clone, Copy)]
struct Tiro {
    obj: Option<(u8, u16)>,
    creado: bool,
    llegado: bool,
    index: i32,
    home: V3,
    from: V3,
    slide: f32,
    time: f32,
    fase: f32,
}
const TIRO0: Tiro = Tiro { obj: None, creado: false, llegado: false, index: 0, home: [0.0; 3], from: [0.0; 3],
    slide: 1.0, time: 0.0, fase: 0.0 };

#[derive(Clone, Copy)]
struct Obra {
    vivo: bool,
    ranura: u8,
    serie: u16,
    estado: u8,
    /// Modo de la clase 8 / tipo de la clase 4.
    modo: u8,
    flags: u32,
    inst: Instancia,
    ligado: u32,
    congelado: bool,
    speed: f32,
    scale: f32,
    time: f32,
    life: f32,
    dir: V3,
    start: V3,
    pos: V3,
    prev: V3,
    vel: V3,
    /// Clase 8: el cuerpo clavado o cogido (EftObjTech.held). Clase 5: nodo 0x15 en los dos eventos.
    held_pos: V3,
    held_prev: V3,
    held_vel: V3,
    trail_w: f32,
    trail_t: f32,
    w2: f32,
    t2: f32,
    // lo que dejó la pasada de golpes (task->flags y hitPos)
    tarea: u32,
    punto: V3,
    impactado: bool,
    // clase 3
    angulo: f32,
    marcas: [Option<(V3, f32)>; MARCAS],
    // clase 4
    fired: i32,
    tiros: [Tiro; TIROS],
    camino: [V3; 3],
    camino_t: f32,
    // clase 5
    escala_suelta: f32,
    // clase 8
    n_anillos: u8,
    roll: f32,
    paso_an: f32,
    crece: f32,
    m: Option<(M3, V3)>,
    anillos: [Option<(M3, V3)>; ANILLOS],
}
const OBRA0: Obra = Obra { vivo: false, ranura: 0, serie: 0, estado: 0, modo: 0, flags: 0, inst: Instancia::nuevo(),
    ligado: 0, congelado: false, speed: 0.0, scale: 1.0, time: 0.0, life: 0.0, dir: [0.0, 0.0, 1.0], start: [0.0; 3],
    pos: [0.0; 3], prev: [0.0; 3], vel: [0.0; 3], held_pos: [0.0; 3], held_prev: [0.0; 3], held_vel: [0.0; 3],
    trail_w: 0.0, trail_t: 0.0, w2: 0.0, t2: 0.0, tarea: 0, punto: [0.0; 3], impactado: false, angulo: 0.0,
    marcas: [None; MARCAS], fired: 0, tiros: [TIRO0; TIROS], camino: [[0.0; 3]; 3], camino_t: 0.0, escala_suelta: 1.0,
    n_anillos: 0, roll: 0.0, paso_an: 0.0, crece: 0.0, m: None, anillos: [None; ANILLOS] };

const GOLPE: u32 = 1; // EFT_TASK_HIT_CHAR
const GUARDIA: u32 = 2; // EFT_TASK_GUARDED
const ESCENARIO: u32 = 4; // EFT_TASK_HIT_STAGE
const FIN: u32 = 8; // resultado 4: el último de varios golpes

/// Lo que un paso necesita además del contexto.
pub struct Entorno<'a> {
    pub ev: u32,
    pub linea: &'a mut LineaTiempo,
    pub rafagas: &'a mut Rafagas,
}

pub struct Clases {
    obras: [Obra; OBRAS],
    discos: [Disco; DISCOS],
    regs: [Option<RegDisparo>; REGS],
    serie: u16,
    imp: [Option<Peticion>; 4],
    /// Flags 0xA8 / 0xA9 del luchador.
    a8: bool,
    a9: bool,
    /// BtlScene_GetCharScale del luchador y del rival (altura / 19.35): las pone quien llama.
    pub escala: f32,
    pub escala_rival: f32,
}

impl Clases {
    pub const fn nuevo() -> Clases {
        Clases { obras: [OBRA0; OBRAS], discos: [DISCO0; DISCOS], regs: [None; REGS], serie: 0, imp: [None; 4], a8: false,
            a9: false, escala: 1.0, escala_rival: 1.0 }
    }

    /// Los disparos vivos se acaban como en su Term: su dueño ve 0xA8 y 0xA9 y no se queda esperándolos.
    pub fn vaciar(&mut self) {
        let vivo = self.obras.iter().any(|o| o.vivo);
        for o in self.obras.iter_mut() {
            o.vivo = false;
        }
        for d in self.discos.iter_mut() {
            d.vivo = false;
        }
        self.regs = [None; REGS];
        self.imp = [None; 4];
        self.a8 |= vivo;
        self.a9 |= vivo;
    }

    /// Los flags de un disparo acabado.
    pub fn acabar(&mut self) {
        (self.a8, self.a9) = (true, true);
    }

    /// Las clases que lleva este módulo (la 6, en tecnicas.rs).
    pub fn lleva(clase: i8) -> bool {
        matches!(clase, 3 | 4 | 5 | 7 | 8)
    }

    fn nueva_serie(serie: &mut u16) -> u16 {
        *serie = (*serie + 1) & 0x7FFF;
        SERIE0 | *serie
    }

    /// EftSweep_Init / EftRingShot_Init / EftMulti_Init / EftFollow_Init / EftObjTech_Init.
    pub fn empezar(&mut self, ranura: u8, c: &Conjunto, def: &DefRanura) {
        let serie = Self::nueva_serie(&mut self.serie);
        let Some(w) = self.obras.iter_mut().find(|w| !w.vivo) else { return };
        *w = OBRA0;
        w.vivo = true;
        w.serie = serie;
        w.ranura = ranura;
        w.speed = def.velocidad;
        w.scale = def.escala;
        w.inst.iniciar(c);
        w.life = c.end_frames();
        let h = c.cabecera();
        w.trail_w = h.f(0x08);
        w.w2 = h.f(0x2C);
        match def.clase {
            3 => w.angulo = PI * 2.0 * 0.003 * -11.0, // EFT_SWEEP_START
            4 => {
                w.modo = match def.id {
                    0x26D => 0,
                    0x18D => 1,
                    0x156 | 0x1DC | 0x2EC => 2,
                    _ => 3,
                }
            }
            5 => {
                if def.flags & 0x8000 != 0 {
                    w.flags |= M_EN_MANO;
                }
            }
            8 => {
                if h.b(0x21) & 4 != 0 {
                    w.speed = w.w2 * def.escala;
                    w.flags |= T_ANCHO2;
                }
                match def.id {
                    0x2A8 => w.modo = 1,
                    0x162 => w.modo = 2,
                    0x167 => {
                        (w.modo, w.n_anillos) = (3, 1);
                        w.flags |= T_VISTO_INICIO;
                    }
                    0x168 => {
                        (w.modo, w.n_anillos) = (3, 3);
                        (w.roll, w.paso_an, w.crece) = (-PI / 2.0, -20.0, 0.3);
                    }
                    _ => w.modo = 0,
                }
            }
            _ => {}
        }
    }

    pub fn activas(&self) -> usize {
        self.obras.iter().filter(|w| w.vivo).count() + self.discos.iter().filter(|d| d.vivo).count()
    }
    pub fn registros(&self) -> impl Iterator<Item = RegDisparo> + '_ {
        self.regs.iter().flatten().copied()
    }
    pub fn tomar_impacto(&mut self) -> Option<Peticion> {
        self.imp.iter_mut().find(|x| x.is_some())?.take()
    }
    pub fn tomar_a8(&mut self) -> bool {
        core::mem::replace(&mut self.a8, false)
    }
    pub fn tomar_a9(&mut self) -> bool {
        core::mem::replace(&mut self.a9, false)
    }

    fn pedir(imp: &mut [Option<Peticion>; 4], q: Peticion) {
        if let Some(x) = imp.iter_mut().find(|x| x.is_none()) {
            *x = Some(q);
        }
    }

    /// Lo que la pasada de golpes devuelve al registro `serie` (EftHit_SetTaskFlag) y su impacto, una vez por tarea
    /// salvo las de varios golpes (EftHit_SpawnImpacts, EftHit_RearmImpact).
    pub fn resultado(&mut self, serie: u16, r: Resultado, guardia: bool, defs: &[DefRanura], varios: bool) {
        let (q, bits) = match r {
            Resultado::Golpe(q) => (q, if guardia { GUARDIA } else { GOLPE }),
            Resultado::Escenario(q) => (q, ESCENARIO),
            Resultado::Parar | Resultado::Lucha(_) => return,
        };
        let (ranura, dir, hecho) = if let Some(o) = self.obras.iter_mut().find(|o| o.vivo && o.serie == serie) {
            o.tarea |= bits;
            o.punto = q;
            (o.ranura, norm(res(o.pos, o.prev)), core::mem::replace(&mut o.impactado, !varios))
        } else if let Some(d) = self.discos.iter_mut().find(|d| d.vivo && d.serie == serie) {
            d.flags |= D_DEAD; // EftDisc_PostUpdate: cualquier resultado lo acaba
            let r = self.obras.iter().find(|o| o.vivo).map(|o| o.ranura).unwrap_or(2);
            (r, d.dir, core::mem::replace(&mut d.impactado, true))
        } else {
            return;
        };
        if hecho {
            return;
        }
        let def = defs.get(ranura as usize).copied().unwrap_or(DefRanura::VACIA);
        let (id, escala, subida) = if bits == ESCENARIO { (def.suelo, def.esc_suelo, 1.0) }
            else { (def.impacto, def.esc_impacto, 0.5) };
        if id >= 0 {
            Self::pedir(&mut self.imp, Peticion { grupo: 1, id: id as i32, pos: q, dir, escala, subida });
        }
    }

    /// El último de los varios golpes del estallido fijo de la clase 4 (EftRingShot_PostUpdate, task->hit & 4): t41/02.
    pub fn fin(&mut self) {
        for o in self.obras.iter_mut().filter(|o| o.vivo && o.modo == 3 && o.flags & R_DONE != 0) {
            o.tarea |= FIN;
        }
    }

    /// La carrera de la clase 7 tocó al rival (el resultado 1 de EftFollow_PostUpdate).
    pub fn golpe_cuerpo(&mut self, defs: &[DefRanura]) {
        for o in self.obras.iter_mut().filter(|o| o.vivo) {
            if defs.get(o.ranura as usize).is_some_and(|d| d.clase == 7) {
                o.tarea |= GOLPE;
            }
        }
    }

    /// Los modelos y las mallas del último paso.
    pub fn dibujos(&self, defs: &dyn Fn(usize) -> DefRanura, f: &mut dyn FnMut(&Dibujo)) {
        for o in self.obras.iter().filter(|o| o.vivo) {
            if let Some((m, pos)) = o.m {
                f(&Dibujo { ranura: o.ranura, que: Que::Modelo, m, pos, alfa: 128.0 });
            }
            for (m, pos) in o.anillos.iter().flatten() {
                f(&Dibujo { ranura: o.ranura, que: Que::Anillo, m: *m, pos: *pos, alfa: 128.0 });
            }
        }
        let ranura = self.obras.iter().find(|o| o.vivo).map(|o| o.ranura).unwrap_or(2);
        for d in self.discos.iter().filter(|d| d.vivo && d.flags & D_SHOWN != 0) {
            let que = if d.kind == 2 { Que::DiscoA(d.paleta) }
                else { Que::DiscoB { propia: matches!(defs(ranura as usize).id, 0x158 | 0x202) } };
            f(&Dibujo { ranura, que, m: d.m, pos: d.pos, alfa: d.alpha });
        }
    }

    /// Un paso de 30 Hz (antes que el de las ráfagas, que mueven los disparos de la clase 4).
    pub fn paso(&mut self, conjs: &[Option<Conjunto>; 5], defs: &[DefRanura; 5], e: &mut Entorno, ctx: &Ctx,
        ps: &mut Partes) {
        self.regs = [None; REGS];
        for k in 0..OBRAS {
            if !self.obras[k].vivo {
                continue;
            }
            let r = self.obras[k].ranura as usize;
            let (Some(c), Some(def)) = (conjs.get(r).copied().flatten(), defs.get(r).copied()) else {
                self.obras[k].vivo = false;
                continue;
            };
            let ev = e.ev;
            {
                let w = &mut self.obras[k];
                ligar_nodos(&mut w.inst, &mut w.ligado, &mut w.congelado, &def, ev, ctx);
            }
            let muere = match def.clase {
                3 => self.barrido(k, &c, &def, ev, ctx, ps),
                4 => self.anillo(k, &c, &def, e, ctx, ps),
                5 => self.multi(k, &c, &def, ev, ctx, ps),
                7 => self.cuerpo(k, &c, ev, ctx, ps),
                _ => self.objeto(k, &c, &def, e, ctx, ps),
            };
            if muere {
                let w = &mut self.obras[k];
                w.vivo = false;
                match def.clase {
                    4 => {
                        // EftRingShot_Term
                        self.a8 |= w.flags & R_DONE == 0;
                        self.a9 |= def.kind != 0;
                    }
                    _ => self.a8 |= def.kind != 0,
                }
            }
        }
    }

    /// Emisores de la tarea (EftSweep_Emit y las demás): fase, final y muerte con la escala, el punto y la dirección.
    fn emitir(w: &mut Obra, c: &Conjunto, ev: u32, ctx: &Ctx, ps: &mut Partes, filtro: &dyn Fn(&crate::ptcl::Blk) -> bool) {
        let ctx2 = Ctx { escala: w.scale, dir: w.dir, pos: w.pos, ..*ctx };
        w.inst.mask = (ev >> 1) & 0x3F;
        w.inst.crear_partes_si(c, ps, &ctx2, w.flags & ENDING != 0, w.flags & NOW != 0, filtro);
    }

    /// El evento ABORT: acaba ya si no había salido el END.
    fn abortar(w: &mut Obra, ev: u32) {
        if ev & ABORT != 0 {
            if w.flags & STOP_SEEN == 0 {
                w.flags |= NOW;
            }
            w.flags |= ENDING;
        }
    }

    fn registro(w: &Obra, c_forma: i8, boca: V3, radio: f32, ultimo: bool, modo: u8) -> Option<RegDisparo> {
        (c_forma == 0 || c_forma == 1).then_some(RegDisparo { serie: w.serie, ranura: w.ranura, pos: w.pos, prev: w.prev,
            vel: res(w.pos, w.prev), start: boca, radio, capsulas: c_forma == 1, ultimo, modo })
    }

    /// EftSweep_PostUpdate + EftSweep_Update.
    fn barrido(&mut self, k: usize, c: &Conjunto, def: &DefRanura, ev: u32, ctx: &Ctx, ps: &mut Partes) -> bool {
        let w = &mut self.obras[k];
        if core::mem::take(&mut w.tarea) & (GOLPE | GUARDIA) != 0 {
            w.flags &= !TRAIL;
        }
        let boca = w.inst.pos_hueco(1);
        let mut sigue = false;
        if w.flags & STARTED == 0 && ev & 6 != 0 {
            if ev & 2 != 0 {
                w.dir = norm(ctx.dir);
            }
            w.estado = 0;
            w.flags |= STARTED;
        }
        if w.flags & STARTED != 0 {
            match w.estado {
                0 if ev & 4 != 0 => {
                    w.flags |= TRAIL;
                    w.start = boca;
                    w.pos = boca;
                    w.prev = (ctx.nodo)(0x11).unwrap_or(boca);
                    w.dir = norm(ctx.dir);
                    w.estado = 1;
                }
                2 => {
                    w.prev = w.pos;
                    w.start = boca;
                    // EftSweep_Move: el arco de radio = distancia entre los nodos 3 de los dos + 50 (tope 800)
                    let (a, b) = ((ctx.nodo)(3).unwrap_or(ctx.pos), (ctx.nodo_rival)(3 | RIVAL));
                    let radio = b.map_or(800.0, |b| largo(res(b, a)) + 50.0).min(800.0);
                    // el ángulo va dos veces: el original gira la punta con la primera matriz y luego con la de las
                    // tres, que se hizo encima de ella (medido: t41/08)
                    let m = rot_y(&rot_x(&rot_y(&IDENT, w.angulo * 2.0), asin(-w.dir[1])), atan2(w.dir[0], w.dir[2]));
                    let punta = sum(aplicar(&m, [0.0, 0.0, radio]), w.start);
                    if w.flags & PREV_OK == 0 {
                        w.prev = punta;
                        w.flags |= PREV_OK;
                    }
                    w.pos = punta;
                    w.angulo += PI * 2.0 * 0.003; // EFT_SWEEP_STEP
                    if w.angulo > PI {
                        w.angulo -= PI * 2.0;
                    }
                    // StgCol_TraceSegment y EftSweep_AddMark
                    let port = |q: V3| [q[0] * 0.1, -q[1] * 0.1, -q[2] * 0.1];
                    if let Some((f, _)) = crate::colision::barrer_disparo(port(w.start), port(w.pos), 0.008,
                        crate::destructibles::DANO_TECNICA) {
                        if let Some(l) = w.marcas.iter_mut().find(|x| x.is_none()) {
                            let q = sum(w.start, esc(res(w.pos, w.start), f));
                            let q = sum(q, esc(norm(res(w.start, q)), def.escala * w.trail_w * 0.5));
                            *l = Some((q, 10.0));
                            w.pos = q;
                        }
                    }
                    if ev & 8 != 0 {
                        w.flags |= STOP_SEEN | ENDING;
                        w.estado = 3;
                    }
                }
                1 | 3 => sigue = true,
                _ => {}
            }
        }
        Self::abortar(w, ev);
        Self::emitir(w, c, ev, ctx, ps, &|_| true);
        if sigue {
            w.estado += 1;
        }
        // EftSweep_UpdateMarks
        let mut quedan = false;
        let dir = norm(res(w.pos, w.start));
        for x in w.marcas.iter_mut() {
            let Some((q, t)) = x.as_mut() else { continue };
            if *t <= 0.0 {
                if def.suelo >= 0 {
                    Self::pedir(&mut self.imp, Peticion { grupo: 1, id: def.suelo as i32, pos: *q, dir,
                        escala: def.esc_suelo, subida: 1.0 });
                }
                *x = None;
            } else {
                *t -= 1.0;
                quedan = true;
            }
        }
        if w.flags & ENDING != 0 {
            w.time += 1.0;
        }
        if !quedan && w.flags & DEAD != 0 {
            return true;
        }
        if w.flags & ENDING != 0 {
            if w.flags & NOW != 0 || w.time >= w.life {
                w.flags |= DEAD;
            }
        } else if def.flags & 1 != 0 && w.flags & TRAIL != 0 {
            estela(c, &mut w.trail_w, &mut w.trail_t);
            self.regs[k] = Self::registro(w, def.forma, boca, def.escala * w.trail_w, true, NO_ESCENARIO);
        }
        false
    }

    /// EftFollow_PostUpdate + EftFollow_Update.
    fn cuerpo(&mut self, k: usize, c: &Conjunto, ev: u32, ctx: &Ctx, ps: &mut Partes) -> bool {
        let w = &mut self.obras[k];
        if core::mem::take(&mut w.tarea) & GOLPE != 0 {
            w.inst.marcar_fase6(c);
        }
        if w.flags & STARTED == 0 && ev & 6 != 0 {
            w.estado = 0;
            w.flags |= STARTED;
        }
        let mut sigue = false;
        if w.flags & STARTED != 0 {
            match w.estado {
                0 if ev & 4 != 0 => w.estado = 1,
                1 | 3 => sigue = true,
                2 if ev & 8 != 0 => {
                    w.flags |= STOP_SEEN | ENDING;
                    w.estado = 3;
                }
                _ => {}
            }
        }
        Self::abortar(w, ev);
        let centro = (ctx.nodo)(3).unwrap_or(ctx.pos);
        w.dir = norm(res(centro, (ctx.nodo)(0x2E).unwrap_or(centro)));
        w.prev = w.pos;
        w.pos = centro;
        Self::emitir(w, c, ev, ctx, ps, &|_| true);
        if sigue {
            w.estado += 1;
        }
        if w.flags & ENDING != 0 {
            w.time += 1.0;
        }
        if w.flags & DEAD != 0 {
            return true;
        }
        if w.flags & ENDING != 0 && (w.flags & NOW != 0 || w.time >= w.life) {
            w.flags |= DEAD;
        }
        false
    }

    // ---- clase 5

    /// EftMulti_FirePiece + EftDisc_Create + EftDisc_Init.
    fn disco(&mut self, k: usize, c: &Conjunto, def: &DefRanura, ctx: &Ctx, az: &mut Azar) {
        let Some(i) = self.discos.iter().position(|d| !d.vivo) else { return };
        let serie = Self::nueva_serie(&mut self.serie);
        let w = &mut self.obras[k];
        let mut d = DISCO0;
        d.vivo = true;
        d.serie = serie;
        d.flags = D_ALIVE;
        d.dir = w.dir;
        d.scale = def.escala;
        d.speed = def.velocidad;
        d.turn = def.giro;
        // life = pasos / 30 s y se funde en el último 10 % (fade 0.9)
        d.life = def.vida;
        d.fade = def.vida * (1.0 - 0.9);
        d.fade_left = d.fade;
        d.size = self.escala;
        d.inst.iniciar(c);
        d.trail_w = c.cabecera().f(0x08);
        let mut grow = 0.1;
        if w.flags & M_EN_MANO != 0 {
            d.kind = 2;
            d.flags |= D_HELD;
            d.spin = (az.f() * 0.01 + 0.1) * PI;
            match def.id {
                0x157 => {
                    d.paleta = 1;
                    grow = if w.fired == 0 { 0.25 } else { 0.04 };
                    d.mano = w.fired < 2 || w.fired & 1 != 0;
                    w.escala_suelta = 4.0;
                }
                0x193 => {
                    d.paleta = 2;
                    d.mano = w.fired % 2 == 0;
                    w.escala_suelta = 1.0;
                }
                0x194 => {
                    d.paleta = 3;
                    grow = if w.fired == 0 { 0.2 } else { 0.04 };
                    d.mano = w.fired % 2 == 0;
                    w.escala_suelta = 5.0;
                }
                0x188 => {
                    grow = 0.35;
                    d.mano = w.fired & 1 != 0;
                    w.escala_suelta = 5.0;
                }
                _ => {}
            }
        } else {
            d.kind = 4;
            d.flags |= D_FLYING;
            d.rot_y = PI;
            d.grown = 1.0;
            grow = 0.0;
            // el alabeo sale de cómo se movió la mano (nodo 0x15) entre los eventos 2 / 0x40 y el 4
            // en el espacio del luchador, que mira hacia donde dispara
            let v = norm(aplicar(&rot_y(&IDENT, -atan2(w.dir[0], w.dir[2])), res(w.held_pos, w.held_prev)));
            d.roll = envolver(atan2(v[0], -v[1]));
            match def.id {
                0x1A3 => d.ultimo = true,
                0x202 => {
                    d.roll = 0.0;
                    d.spin = (az.f() * 0.01 + 0.13) * -PI;
                }
                _ => {}
            }
        }
        d.grow = grow * 30.0;
        d.pos = (ctx.nodo)(if d.mano { 0x15 } else { 0x23 }).unwrap_or(ctx.pos);
        d.prev = (ctx.nodo)(0x11).unwrap_or(d.pos);
        w.fired += 1;
        if w.fired >= def.disparos as i32 {
            d.ultimo |= def.disparos >= 2;
            w.flags |= M_TODOS;
        }
        self.discos[i] = d;
    }

    /// EftMulti_Update con EftMulti_UpdatePieces y los discos.
    fn multi(&mut self, k: usize, c: &Conjunto, def: &DefRanura, ev: u32, ctx: &Ctx, ps: &mut Partes) -> bool {
        let mut sigue = false;
        {
            let w = &mut self.obras[k];
            w.tarea = 0;
            let boca = w.inst.pos_hueco(1);
            if w.flags & STARTED == 0 && ev & 6 != 0 {
                w.estado = if ev & 2 != 0 { 0 } else { 2 };
                w.flags |= STARTED;
            }
            if w.flags & STARTED != 0 {
                match w.estado {
                    0 if ev & 2 != 0 => {
                        w.dir = norm(ctx.dir);
                        w.estado = 1;
                    }
                    2 if ev & 4 != 0 => {
                        w.start = boca;
                        w.pos = boca;
                        w.prev = (ctx.nodo)(0x11).unwrap_or(boca);
                        w.dir = norm(ctx.dir);
                        w.estado = 3;
                    }
                    4 if ev & 8 != 0 => {
                        w.flags |= STOP_SEEN | ENDING;
                        w.estado = 5;
                    }
                    1 | 3 | 5 => sigue = true,
                    _ => {}
                }
            }
        }
        // EftMulti_UpdatePieces
        let suelta = ev & 2 == 0 && ev & 4 != 0;
        let dispara = ev & 2 != 0 || ev & 0x34 == 0 && ev & 0x40 != 0;
        if self.obras[k].flags & M_EN_MANO != 0 {
            if dispara {
                self.disco(k, c, def, ctx, &mut ps.azar_tiro);
            }
            if suelta {
                let escala = self.obras[k].escala_suelta;
                if let Some(d) = self.discos.iter_mut().find(|d| d.vivo && !d.suelto) {
                    // EftDisc_Release + EftDisc_SetScale
                    if d.grown <= 0.0 || d.alpha <= 0.0 {
                        (d.grown, d.alpha) = (1.0, 127.0);
                        d.flags |= D_SHOWN;
                    }
                    d.dir = norm(ctx.dir);
                    d.flags = (d.flags | D_FLYING) & !D_HELD;
                    d.scale = escala;
                    d.suelto = true;
                }
            }
        } else {
            if dispara {
                self.obras[k].held_pos = (ctx.nodo)(0x15).unwrap_or(ctx.pos);
            }
            if suelta {
                self.obras[k].held_prev = (ctx.nodo)(0x15).unwrap_or(ctx.pos);
                self.disco(k, c, def, ctx, &mut ps.azar_tiro);
            }
        }
        let fl = self.obras[k].flags;
        let mut vivos = false;
        for d in self.discos.iter_mut().filter(|d| d.vivo) {
            if fl & NOW != 0 {
                d.flags |= D_KILL;
            }
            if fl & ENDING != 0 {
                d.flags |= D_DEAD;
            }
            vivos = true;
        }
        let w = &mut self.obras[k];
        if !vivos && w.flags & M_TODOS != 0 {
            w.flags |= ENDING;
        }
        Self::abortar(w, ev);
        // los emisores del nodo 5 los llevan los discos
        Self::emitir(w, c, ev, ctx, ps, &|q| q.b(p::NODE) != 5);
        if sigue {
            w.estado += 1;
        }
        if w.flags & ENDING != 0 {
            w.time += 1.0;
        }
        let muere = !vivos && w.flags & DEAD != 0;
        if !muere && w.flags & ENDING != 0 && (w.flags & NOW != 0 || w.time >= w.life) {
            w.flags |= DEAD;
        }
        let ranura = w.ranura;
        for (i, d) in self.discos.iter_mut().enumerate().filter(|(_, d)| d.vivo) {
            self.regs[OBRAS + i] = d.paso(c, def, ranura, ev, ctx, ps);
        }
        muere
    }

    // ---- clase 4

    /// EftRingShot_Fire: los disparos de una tanda.
    #[allow(clippy::too_many_arguments)]
    fn tanda(&mut self, k: usize, c: &Conjunto, def: &DefRanura, fase: u8, sub: u8, tanda: bool, e: &mut Entorno, ctx: &Ctx,
        az: &mut Azar) {
        let count = if tanda { (def.rafaga as i32).max(1) } else { 1 };
        let total = (def.disparos as i32 * def.rafaga as i32).max(1);
        let rival = (ctx.nodo_rival)(0x11 | RIVAL).unwrap_or(ctx.pos);
        let (escala, escala_rival) = (self.escala.max(0.7), self.escala_rival.max(0.7));
        let w = &mut self.obras[k];
        for i in 0..count {
            let Some(ti) = w.tiros.iter().position(|t| t.obj.is_none()) else { continue };
            let mut t = TIRO0;
            t.index = w.fired;
            let mut dir = w.dir;
            let mut ultimo = false;
            let mut vida = 0.0;
            let pos;
            if w.modo < 2 {
                pos = w.inst.nodo_hueco(1).and_then(|n| (ctx.nodo)(n)).unwrap_or(w.pos);
                ultimo = w.fired == 0;
                // sitio de espera: dos coronas arriba y dos abajo (la interior con el 40 % de cada mitad)
                let mitad = total / 2;
                let dentro = ((mitad as f32 * 0.4) as i32).max(1);
                let fuera = (mitad - dentro).max(1);
                let vuelta = |n: i32, de: i32| n as f32 / de as f32 * PI * 2.0;
                let f = w.fired;
                let r_dentro = if w.modo == 0 { 0.5 } else if dentro >= 2 { 0.5 } else { 0.0 };
                let h_fuera = if w.modo == 0 { 0.7 } else { 1.0 };
                let (h, r, ang) = if f < mitad {
                    if f < dentro { (2.0, r_dentro, vuelta(f, dentro)) } else { (h_fuera, 1.0, vuelta(f - dentro, fuera)) }
                } else if f - mitad < dentro {
                    (-2.0, r_dentro, vuelta(f - mitad + 1, dentro))
                } else {
                    (-h_fuera, 1.0, vuelta(f - (mitad + dentro) + 1, fuera))
                };
                let (centro, s, radio, alto) = if w.modo == 0 { (rival, escala_rival, 70.0, 35.0) }
                    else { ((ctx.nodo)(0x11).unwrap_or(ctx.pos), escala, 30.0, 15.0) };
                let d = res(centro, w.start);
                let mut v = aplicar(&rot_y(&IDENT, envolver(ang)), [0.0, 0.0, -1.0]);
                v = aplicar(&rot_y(&IDENT, atan2(d[0], d[2])), v);
                t.home = sum(centro, [v[0] * s * radio * r, v[1] - s * alto * h, v[2] * s * radio * r]);
                t.fase = az.f() * PI;
                t.from = res(sum(t.home, [0.0, sin(t.fase) * 10.0, 0.0]), w.start);
                let minimo = if w.modo == 0 { 10.0 } else { 1.0 };
                t.slide = (largo(t.from) / def.velocidad.max(1e-3)).max(minimo);
            } else {
                vida = def.vida / 30.0;
                pos = w.pos;
                ultimo |= i + 1 >= count;
                let abre = az.f() * 0.35 + 0.15;
                dir = norm(res(rival, pos));
                if i + 1 < count && i % 3 != 0 {
                    let v = aplicar(&rot_z(&IDENT, envolver(i as f32 / count as f32 * PI * 2.0)), [0.0, abre, 1.0 - abre]);
                    let d = uni(dir);
                    dir = norm(aplicar(&rot_y(&rot_x(&IDENT, asin(-d[1])), atan2(d[0], d[2])), v));
                }
            }
            t.obj = e.rafagas.crear_suelto(c, def, w.ranura, &w.inst, w.ligado, w.congelado, (fase, sub), pos, dir, vida,
                w.scale, w.speed, ultimo, ctx);
            t.creado = true;
            if let Some(h) = t.obj {
                if w.modo < 2 {
                    e.rafagas.retener(h, true);
                } else {
                    e.rafagas.retrasar(h, i as f32 * 3.0);
                    e.rafagas.poner_previa(h, pos);
                }
            }
            w.tiros[ti] = t;
            w.flags |= R_SHOT;
            w.fired += 1;
        }
    }

    /// EftRingShot_BobShot.
    fn flotar(t: &mut Tiro, r: &mut Rafagas) {
        let q = sum(t.home, [0.0, sin(t.fase) * 10.0, 0.0]);
        t.fase += 10.8 / 180.0 * PI;
        if t.fase >= PI {
            t.fase -= PI * 2.0;
        }
        if let Some(h) = t.obj {
            r.llevar(h, Some(q));
        }
    }

    /// EftRingShot_UpdateShots: la variante y EftRingShot_ReapShots.
    fn tiros(&mut self, k: usize, c: &Conjunto, def: &DefRanura, e: &mut Entorno, ctx: &Ctx, az: &mut Azar) -> bool {
        let ev = e.ev;
        let modo = self.obras[k].modo;
        let hecho = self.obras[k].flags & R_DONE != 0;
        match modo {
            0 | 1 if !hecho => {
                // EftRingShot_UpdateRing: salen con el evento 4, se deslizan a su sitio y esperan
                if ev & 4 != 0 && c.cabecera().b(0x27) >> 1 & 1 != 0 {
                    self.tanda(k, c, def, 1, 1, true, e, ctx, az);
                    e.linea.reanudar();
                }
                let w = &mut self.obras[k];
                for t in w.tiros.iter_mut() {
                    let Some(h) = t.obj.filter(|&h| e.rafagas.sigue(h)) else {
                        t.llegado |= t.creado;
                        continue;
                    };
                    if t.time > t.slide {
                        t.llegado = true;
                    }
                    if t.llegado {
                        Self::flotar(t, e.rafagas);
                    } else {
                        e.rafagas.llevar(h, Some(sum(w.start, esc(t.from, (t.time / t.slide).min(1.0)))));
                    }
                    t.time += 1.0;
                }
                if w.fired >= (def.disparos as i32 * def.rafaga as i32).min(TIROS as i32)
                    && w.tiros.iter().all(|t| t.obj.is_none() || t.llegado) {
                    for t in w.tiros.iter() {
                        if let Some(h) = t.obj {
                            e.rafagas.retener(h, false);
                        }
                    }
                    self.a8 = true;
                    w.flags |= R_DONE;
                }
            }
            0 | 1 => {
                let w = &mut self.obras[k];
                if w.flags & R_LAUNCHED == 0 {
                    for t in w.tiros.iter_mut() {
                        Self::flotar(t, e.rafagas);
                    }
                }
                if ev & 0x40 != 0 {
                    let rival = (ctx.nodo_rival)(0x11 | RIVAL).unwrap_or(ctx.pos);
                    for t in w.tiros.iter() {
                        if let Some(h) = t.obj {
                            e.rafagas.llevar(h, None);
                            e.rafagas.apuntar(h, norm(res(rival, t.home)));
                            e.rafagas.retrasar(h, (TIROS as i32 - t.index) as f32 * 0.75);
                        }
                    }
                    w.flags |= R_LAUNCHED;
                }
            }
            2 if !hecho => {
                // EftRingShot_UpdatePath: la bola sube en 20 pasos por un arco hasta encima del rival
                let s = self.escala_rival.max(0.6);
                let w = &mut self.obras[k];
                if ev & 4 != 0 {
                    let rival = (ctx.nodo_rival)(0x11 | RIVAL).unwrap_or(ctx.pos);
                    let mut medio = sum(esc(res(rival, w.start), 0.5), w.start);
                    medio[1] -= s * 10.0 + 40.0;
                    w.camino = [w.start, medio, [rival[0], rival[1] - (s * 25.0 + 145.0), rival[2]]];
                    w.flags |= R_PATH;
                }
                if w.flags & R_PATH != 0 {
                    // EftMath_Spline3: la cuadrática que pasa por los tres puntos en 0, 1 y 2
                    let curva = |a: V3, b: V3, c: V3, t: f32| {
                        sum(sum(esc(a, (t * t - 3.0 * t + 2.0) * 0.5), esc(b, 2.0 * t - t * t)), esc(c, (t * t - t) * 0.5))
                    };
                    let t = w.camino_t.min(18.0);
                    let [a, b, d] = w.camino;
                    w.pos = if t < 9.0 { curva(a, b, d, t / 9.0) } else { curva(b, d, d, ((t - 9.0) / 9.0).min(1.0)) };
                    w.camino_t += 1.0;
                    if w.camino_t >= 20.0 {
                        self.a8 = true;
                        w.flags |= R_DONE;
                    }
                }
            }
            2 => {
                if self.obras[k].flags & R_SHOT == 0 && ev & 0x10 != 0 {
                    self.tanda(k, c, def, 3, 3, true, e, ctx, az);
                    e.linea.reanudar();
                }
            }
            _ => {
                // EftRingShot_UpdateFixed: el estallido en el nodo 3 del rival
                if !hecho && ev & 0x10 != 0 {
                    let w = &mut self.obras[k];
                    w.pos = (ctx.nodo_rival)(3 | RIVAL).unwrap_or(ctx.pos);
                    w.prev = w.pos;
                    self.a8 = true;
                    w.flags |= R_DONE;
                }
            }
        }
        let mut vivos = false;
        for t in self.obras[k].tiros.iter_mut() {
            if t.obj.is_some_and(|h| e.rafagas.sigue(h)) {
                vivos = true;
            } else {
                t.obj = None;
            }
        }
        vivos
    }

    /// EftRingShot_PostUpdate + EftRingShot_Update.
    fn anillo(&mut self, k: usize, c: &Conjunto, def: &DefRanura, e: &mut Entorno, ctx: &Ctx, ps: &mut Partes) -> bool {
        let ev = e.ev;
        let boca = self.obras[k].inst.pos_hueco(1);
        let mut sigue = false;
        {
            let w = &mut self.obras[k];
            let tarea = core::mem::take(&mut w.tarea);
            if tarea & ESCENARIO != 0 {
                // resultado 5: el volumen se queda en el punto y la tarea acaba
                w.prev = sum(w.prev, res(w.punto, w.pos));
                w.pos = w.punto;
                w.flags |= MOVIDO | ENDING;
            } else {
                w.flags &= !MOVIDO;
            }
            if tarea & FIN != 0 {
                w.flags |= ENDING;
            }
            if w.flags & STARTED == 0 && ev & 6 != 0 {
                if ev & 2 != 0 {
                    w.dir = norm(ctx.dir);
                }
                w.estado = 0;
                w.flags |= STARTED;
            }
            if w.flags & STARTED != 0 {
                match w.estado {
                    0 if ev & 4 != 0 => {
                        w.flags |= TRAIL;
                        if w.modo < 3 {
                            let pecho = (ctx.nodo)(0x11).unwrap_or(boca);
                            w.start = if w.modo == 2 { boca } else { pecho };
                            w.pos = w.start;
                            w.prev = pecho;
                            w.dir = norm(ctx.dir);
                        }
                        w.estado = 1;
                    }
                    2 => {
                        if w.flags & MOVIDO == 0 {
                            w.prev = w.pos;
                        }
                        if ev & 8 != 0 {
                            w.flags |= STOP_SEEN | ENDING;
                            w.estado = 3;
                        }
                    }
                    1 | 3 => sigue = true,
                    _ => {}
                }
            }
        }
        let vivos = self.tiros(k, c, def, e, ctx, &mut ps.azar_tiro);
        let w = &mut self.obras[k];
        if !vivos && w.flags & R_SHOT != 0 {
            w.flags |= ENDING;
        }
        Self::abortar(w, ev);
        Self::emitir(w, c, ev, ctx, ps, &|q| !diferido(c, q));
        if sigue {
            w.estado += 1;
        }
        if w.flags & ENDING != 0 {
            w.time += 1.0;
        }
        if !vivos && w.flags & DEAD != 0 {
            return true;
        } else if w.flags & ENDING != 0 {
            if w.flags & NOW != 0 || w.time >= w.life {
                w.flags |= DEAD;
            }
        } else if def.flags & 1 != 0 && w.flags & TRAIL != 0 {
            estela(c, &mut w.trail_w, &mut w.trail_t);
            let modo = match w.modo {
                2 if w.flags & R_DONE == 0 => Some(NO_LUCHADOR),
                3 => Some(VARIOS),
                _ => None,
            };
            if let Some(m) = modo {
                self.regs[k] = Self::registro(w, def.forma, boca, def.escala * w.trail_w, false, m);
            }
        }
        false
    }

    // ---- clase 8

    /// EftObjTech_UpdateMotion: el modelo o los anillos según el modo.
    fn mover_objeto(&mut self, k: usize, def: &DefRanura, ev: u32, ctx: &Ctx) {
        let escala_rival = self.escala_rival;
        let w = &mut self.obras[k];
        let modelo = def.flags & 0x20000 != 0;
        w.m = None;
        match w.modo {
            0 => {
                let nodo = w.inst.nodo_hueco(3).and_then(|n| (ctx.nodo)(n)).unwrap_or(w.held_pos);
                if ev & 0x10 != 0 {
                    w.held_pos = nodo;
                    w.dir = norm(ctx.dir);
                    w.held_vel = esc(w.dir, w.speed);
                    w.flags |= T_COGIDO;
                }
                if ev & 0x20 != 0 {
                    w.speed = def.velocidad;
                    w.dir = norm(ctx.dir);
                    w.held_vel = esc(w.dir, w.speed);
                    w.flags |= TRAIL | T_SUELTO;
                    w.impactado = false;
                }
                w.held_prev = w.held_pos;
                if w.flags & T_SUELTO != 0 {
                    w.held_pos = sum(w.held_pos, w.held_vel);
                } else if w.flags & T_COGIDO != 0 {
                    w.held_pos = nodo;
                }
                if modelo && w.flags & T_COGIDO != 0 {
                    let d = uni(w.dir);
                    let m = rot_x(&escalar(&IDENT, [w.scale; 3]), envolver(asin(d[1])));
                    w.m = Some((rot_y(&m, envolver(atan2(d[0], d[2]) + PI)), w.held_pos));
                }
            }
            1 => {
                if w.flags & T_CLAVADO != 0 {
                    w.held_pos = (ctx.nodo_rival)(3 | RIVAL).unwrap_or(w.held_pos);
                }
            }
            2 => {
                if ev & 4 != 0 {
                    w.flags |= T_VISTO;
                }
                if w.flags & T_VISTO != 0 {
                    let en_rival = w.flags & T_CLAVADO != 0;
                    let n = |n: i32| if en_rival { (ctx.nodo_rival)(n | RIVAL) } else { (ctx.nodo)(n) };
                    let q = n(0x1F).unwrap_or(ctx.pos);
                    if en_rival { w.held_pos = q } else { w.pos = q }
                    if let (true, Some(a), Some(b)) = (modelo, n(0x15), n(0x19)) {
                        // Mtx_AxisZToEuler: solo cuenta el eje z, de la mano al antebrazo
                        let z = norm(res(b, a));
                        let m = rot_x(&escalar(&IDENT, [w.scale; 3]), asin(-z[1]));
                        w.m = Some((rot_y(&m, atan2(z[0], z[2])), q));
                    }
                }
            }
            _ => {
                if w.flags & T_CLAVADO != 0 {
                    w.held_pos = (ctx.nodo_rival)(0x11 | RIVAL).unwrap_or(w.held_pos);
                    w.dir = [0.0, -1.0, 0.0];
                    if w.flags & T_CLAVADO2 == 0 && w.n_anillos > 0 {
                        // EftObjTech_SetRingParams
                        (w.roll, w.crece) = (0.0, 0.0);
                        w.paso_an = if def.id == 0x168 { escala_rival * -4.0 } else { 0.0 };
                    }
                }
                if ev & 2 != 0 && w.flags & T_VISTO_INICIO != 0 {
                    w.flags |= T_VISTO;
                }
                if ev & 4 != 0 {
                    w.flags |= T_VISTO | T_VUELA;
                }
                if ev & 0x10 != 0 {
                    w.flags |= T_APRIETA;
                }
                w.anillos = [None; ANILLOS];
                if def.flags & 0x40000 != 0 && w.flags & T_VISTO != 0 {
                    let (mut alto, mut ancho) = (w.scale * 2.0, w.scale * 1.5);
                    let (mut pos, mut yaw) = (w.held_pos, 0.0);
                    if w.flags & T_CLAVADO != 0 {
                        let k = escala_rival * if w.flags & T_APRIETA == 0 { 0.8 } else { 0.5 };
                        ancho *= k;
                        alto *= k;
                    } else {
                        yaw = atan2(w.dir[0], w.dir[2]);
                        if w.flags & T_VUELA == 0 {
                            pos = w.inst.pos_hueco(0);
                        } else {
                            ancho *= 2.0;
                            alto *= 2.0;
                            pos = w.pos;
                        }
                    }
                    // EftObjTech_PlaceRings
                    for i in 0..(w.n_anillos as usize).min(ANILLOS) {
                        let g = 1.0 + w.crece * i as f32;
                        let m = escalar(&IDENT, [ancho * g, alto, ancho * g]);
                        w.anillos[i] = Some((rot_y(&rot_x(&m, envolver(w.roll)), envolver(yaw)),
                            sum(pos, esc(w.dir, w.paso_an * i as f32))));
                    }
                }
            }
        }
    }

    /// EftObjTech_PostUpdate + EftObjTech_Update.
    fn objeto(&mut self, k: usize, c: &Conjunto, def: &DefRanura, e: &mut Entorno, ctx: &Ctx, ps: &mut Partes) -> bool {
        let ev = e.ev;
        let mut sigue = false;
        let boca = self.obras[k].inst.pos_hueco(1);
        {
            let w = &mut self.obras[k];
            match core::mem::take(&mut w.tarea) {
                0 => {}
                t if t & GOLPE != 0 => {
                    // resultado 4: clavado en el rival; la línea de tiempo se para
                    e.linea.parar();
                    w.flags = (w.flags & !TRAIL) | T_CLAVADO | T_CUERPO;
                    w.inst.marcar_fase6(c);
                }
                _ => {
                    // guardia o escenario (resultado 5): el cuerpo queda en el punto y acaba
                    w.prev = sum(w.prev, res(w.punto, w.pos));
                    w.pos = w.punto;
                    w.flags = (w.flags | MOVIDO | ENDING | T_CUERPO) & !TRAIL;
                }
            }
            if w.flags & STARTED == 0 && ev & 6 != 0 {
                if ev & 2 != 0 {
                    w.dir = norm(ctx.dir);
                }
                w.estado = 0;
                w.flags |= STARTED;
            }
            if w.flags & STARTED != 0 {
                match w.estado {
                    0 if ev & 4 != 0 => {
                        w.flags |= TRAIL;
                        w.start = boca;
                        w.pos = boca;
                        w.prev = (ctx.nodo)(0x11).unwrap_or(boca);
                        w.dir = norm(ctx.dir);
                        w.vel = esc(w.dir, w.speed);
                        w.estado = 1;
                    }
                    2 => {
                        if w.flags & (T_CLAVADO | MOVIDO) == 0 {
                            w.prev = w.pos;
                            if def.flags & 2 == 0 {
                                if def.giro > 0.0 {
                                    w.dir = perseguir(w.pos, w.dir, ctx, w.speed, def.giro);
                                    w.vel = esc(w.dir, w.speed);
                                }
                                w.pos = sum(w.pos, w.vel);
                            }
                        }
                        if ev & 8 != 0 {
                            w.flags |= STOP_SEEN | ENDING | T_CUERPO;
                            w.estado = 3;
                        }
                    }
                    1 | 3 => sigue = true,
                    _ => {}
                }
            }
        }
        self.mover_objeto(k, def, ev, ctx);
        let w = &mut self.obras[k];
        Self::abortar(w, ev);
        // EftObjTech_UpdateEmitters
        {
            let (mut pos, mut fin, rapido) = (w.pos, w.flags & T_CUERPO != 0, w.flags & NOW != 0);
            let mut clavado = false;
            if w.flags & T_CLAVADO != 0 {
                if w.flags & T_CLAVADO2 == 0 {
                    w.flags |= T_CLAVADO2;
                } else {
                    (pos, fin, clavado) = (w.held_pos, w.flags & ENDING != 0, true);
                }
            }
            let ctx2 = Ctx { escala: w.scale, dir: w.dir, pos, ..*ctx };
            w.inst.mask = (ev >> 1) & 0x3F;
            // clavado, una parte con vida propia y sin fase final se deja acabar sola
            let suelta = |q: &crate::ptcl::Blk| clavado && q.b(p::END_PHASE) == 0 && q.f(p::RATE) > 0.0;
            w.inst.crear_partes_si(c, ps, &ctx2, fin, rapido, &|q| !suelta(q));
            if clavado {
                w.inst.crear_partes_si(c, ps, &ctx2, false, false, &suelta);
            }
        }
        if w.flags & TRAIL != 0 && w.flags & T_ANCHO2 != 0 {
            let h = c.cabecera();
            rampa(&mut w.w2, &mut w.t2, (h.f(0x2C), h.f(0x30), h.f(0x34), h.f(0x38), h.f(0x3C), 0.0), false);
            w.speed = w.w2 * def.escala;
            w.vel = esc(w.dir, w.speed);
        }
        if sigue {
            w.estado += 1;
        }
        if w.flags & T_CUERPO != 0 {
            w.time += 1.0;
        }
        if w.flags & DEAD != 0 {
            return true;
        } else if w.flags & ENDING != 0 {
            if w.flags & NOW != 0 || w.time >= w.life {
                w.flags |= DEAD;
            }
        } else if def.flags & 1 != 0 && w.flags & TRAIL != 0 {
            estela(c, &mut w.trail_w, &mut w.trail_t);
            // clavado, el volumen es el del cuerpo cogido y su golpe el último
            let clavado = w.flags & T_CLAVADO2 != 0;
            let mut reg = Self::registro(w, def.forma, boca, def.escala * w.trail_w, clavado || w.modo != 0, 0);
            if let Some(g) = reg.as_mut().filter(|_| clavado) {
                (g.pos, g.prev, g.vel) = (w.held_pos, w.held_prev, w.held_vel);
            }
            self.regs[k] = reg;
        }
        false
    }

    /// Estado de la primera tarea viva (pruebas): (estado, flags, punta, anterior).
    #[allow(dead_code)]
    pub fn estado(&self) -> Option<(u8, u32, V3, V3)> {
        self.obras.iter().find(|o| o.vivo).map(|o| (o.estado, o.flags, o.pos, o.prev))
    }
    /// Discos vivos (pruebas).
    #[allow(dead_code)]
    pub fn discos_vivos(&self) -> usize {
        self.discos.iter().filter(|d| d.vivo).count()
    }
}
