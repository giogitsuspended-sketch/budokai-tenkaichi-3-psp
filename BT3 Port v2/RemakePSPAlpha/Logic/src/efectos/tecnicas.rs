//! Ranuras de técnica de un luchador (EftShotChar / EftShotSlot, src/battle/eft_g.c y eft_h.c) y los módulos de
//! efecto de cada clase (gEftShotClass): −1 nada (EftShotNull, eft_h.c), 0 rayo / blast (EftBlast, eft_j.c) y 6, el
//! mismo con un modelo (EftPropShot); 1 en volea.rs, 2 y 9 en rush.rs, 3, 4, 5, 7 y 8 en clases.rs. Cada
//! ranura tiene su conjunto de emisores (entrada 4 del paquete `c<pers>_r<n>.bin`, EftBlastMgr_Init) y hasta 2
//! instancias (BtlTask_CreateChildList(task, 2, 0x5C0)); la línea de tiempo (EftTechEvt) es una por luchador, como
//! en el juego (EftShot_TestBits lee la del luchador).
//!
//! Orden de un paso: línea de tiempo (EftTechEvtTask_Update + Draw), y por cada instancia el PostUpdate del paso
//! anterior (lo que devolvió la pasada de golpes con `resultado`) seguido de su Update. En el juego el PostUpdate
//! va tras la pasada de golpes del mismo cuadro; como entre los dos no se crea ni se dibuja nada que dependa de él,
//! hacerlo al principio del paso siguiente da lo mismo. Las partes (`Partes::paso`) las avanza quien llama.
//!
//! Diferencias: la dirección de apuntado (EftAim_GetDir / GetDirKeep) la da quien llama en `Ctx::dir`; fijado
//! al rival = `Ctx::nodo_rival(0x11)` existe; el movimiento del rival por cuadro de EftAim_Home (BtlCharApi_
//! GetFrameMove) no se porta (0); los ratios E5C / E60 de las técnicas 0x268 / 0x2CD valen `carga`; el tinte del
//! escenario (flag 0x200, EftBlast_UpdateBlur) y el sonido de disparo no se portan; EftEmit_KillAll se hace con la
//! petición de matar de `crear_partes`.

use crate::clases::{Clases, Dibujo, Entorno, Prop, PROP0, SERIE0};
use crate::emisor::{Conjunto, Ctx, Instancia, Partes};
use crate::impacto::Peticion;
use crate::linea_tiempo::{self, LineaTiempo};
use crate::ptcl::{cruz, esc, norm, punto, res, sum, V3};
use crate::rush::{Eventos, Rush, RUSH0};
use crate::volea::Rafagas;

pub const RANURAS: usize = 5; // EFT_SHOT_SLOTS
const INSTANCIAS: usize = 2;
const REGISTROS: usize = RANURAS * INSTANCIAS;

/// EftShotParam (eft_h.h) de una ranura: lo que usan la línea de tiempo y la clase 0 (EftJDef, eft_j.h, es el mismo
/// bloque). Velocidad y giro ya en unidades del juego por paso (BtlSuper_GetShotSpeed / GetShotTurnRate).
#[derive(Clone, Copy)]
pub struct DefRanura {
    pub id: i16,
    /// 0 skill, 1 técnica, 2 Ultimate.
    pub kind: u8,
    pub sub: i8,
    /// Clase de efecto (EftShotParam.type): −1 nada, 0 rayo / blast, 1..9 (ver el comentario del módulo).
    pub clase: i8,
    pub disparos: i8,
    /// Disparos por evento FIRE de la clase 1 (EftShotParam.volley: super +0x96).
    pub rafaga: i8,
    /// Pasos (shotTime × 30; 60 en las skills, EftShot_Start).
    pub vida: f32,
    /// EftJDef.scale (+0x30: super +0x6C).
    pub escala: f32,
    /// EftJDef.speed: unidades del juego por paso.
    pub velocidad: f32,
    /// EftJDef.homing: radianes por paso.
    pub giro: f32,
    /// EftJDef.flags (+0x3C: super flagsA): 1 registros de golpe, 2 no se mueve, 0x20 sigue tras el END, 0x10000.
    pub flags: u32,
    /// EftJDef.shape (+0x08: super +0x99): 0 dos esferas, 1 dos cápsulas desde la boca.
    pub forma: i8,
    /// Nodo del modelo de cada hueco (START, FIRE, END, 0x10, 0x20, 0x40): EftShot_GetAttrKind del evento de la
    /// animación o EftOwnerParam.nodes; −1 sin nodo.
    pub nodos: [i32; 6],
    /// Segundo nodo de cada hueco (EftShot_GetAttrPair: la otra mano); −1 sin segundo.
    pub nodos2: [i32; 6],
    /// EftOwnerParam.nodes (+0x0E: super +0xA8 + k × 3 + ranura): nodos de los huecos c[] (flags & 8) o de los n[]
    /// (flags & 4); −1 sin nodo.
    pub nodos_c: [i32; 6],
    /// Fotogramas de los eventos (solo skills; −1 sin).
    pub frames: [i16; 6],
    /// EftHitDef.impactFx / groundFx (+0x40 / +0x42: super +0xA5 / +0xA2): id de la explosión sobre un luchador / en el
    /// escenario, < 0 ninguna; impactScale / groundScale (+0x50 / +0x54: super +0x84 / +0x78).
    pub impacto: i16,
    pub suelo: i16,
    pub esc_impacto: f32,
    pub esc_suelo: f32,
    /// Campos de trazos por etapa (EftShotParam.unk58 / unk60 / unk80: super +0xBA[k][i], +0xD4[k][i], +0x134[i]): tipo
    /// (< 0 ninguno), ángulo en grados y color (EftRushShot_UpdateStageFx, efectos/partes/trazos.rs).
    pub trazos: [i8; 8],
    pub trazos_ang: [f32; 8],
    pub trazo_color: i16,
    /// EftHitDef.level (+0x02: super +0x1E): el registro con más nivel gana el choque de dos disparos.
    pub nivel: i16,
    /// EftRDef.power (+0x88: super +0x3C): tamaño del rayo en el choque de rayos (combate/lucha.rs).
    pub poder: f32,
}

impl DefRanura {
    pub const VACIA: DefRanura = DefRanura { id: 0, kind: 0, sub: 0, clase: -1, disparos: 1, rafaga: 1, vida: 0.0,
        escala: 1.0, velocidad: 0.0, giro: 0.0, flags: 0, forma: 0, nodos: [-1; 6], nodos2: [-1; 6], nodos_c: [-1; 6], frames: [-1; 6], impacto: -1,
        suelo: -1, esc_impacto: 1.0, esc_suelo: 1.0, trazos: [-1; 8], trazos_ang: [0.0; 8], trazo_color: 0,
        nivel: 0, poder: 1.0 };

    /// La técnica de la ranura 2..4 desde BtlSuperData (`c<pers>_param.bin` +0x600, include/battle/btl_tech_b.h);
    /// clase de efecto en +0x138 y sub en +0x13B (los que lee la línea de tiempo de la tarea 3).
    pub fn de_super(b: &[u8], ranura: u8) -> Option<DefRanura> {
        if !(2..=4).contains(&ranura) {
            return None;
        }
        let i = (ranura - 2) as usize;
        let s = b.get(0x600..)?;
        let f = |o: usize| -> f32 {
            s.get(o..o + 4).map(|x| f32::from_le_bytes([x[0], x[1], x[2], x[3]])).unwrap_or(0.0)
        };
        let i8_ = |o: usize| s.get(o).map(|&x| x as i8).unwrap_or(0);
        let flags = s.get(i * 4..i * 4 + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]))?;
        let id = s.get(0x18 + i * 2..0x1A + i * 2).map(|x| i16::from_le_bytes([x[0], x[1]]))?;
        Some(DefRanura {
            id,
            kind: if ranura == 4 { 2 } else { 1 },
            sub: i8_(0x13B + i),
            clase: i8_(0x138 + i),
            disparos: i8_(0x93 + i),
            rafaga: i8_(0x96 + i),
            vida: f(0x24 + i * 4) * 30.0,
            escala: f(0x6C + i * 4),
            // BtlSuper_GetShotSpeed: shotSpeed × 10 × BTL_KMH_PER_FRAME
            velocidad: f(0x54 + i * 4) * 10.0 * 1000.0 / 3600.0 / 30.0,
            // BtlSuper_GetShotTurnRate: grados / s → radianes por paso
            giro: f(0x60 + i * 4) * 3.14159265 / 180.0 * (1.0 / 30.0),
            flags,
            forma: i8_(0x99 + i),
            // flags & 4: los huecos n[] toman EftOwnerParam.nodes (EftEmit_UpdateNodes, eft_i.c:1172)
            nodos: if flags & 4 != 0 { core::array::from_fn(|k| i8_(0xA8 + k * 3 + i) as i32) } else { [-1; 6] },
            nodos2: [-1; 6],
            nodos_c: core::array::from_fn(|k| i8_(0xA8 + k * 3 + i) as i32),
            frames: [-1; 6],
            // EftShot_BuildParam: unk40 = (s8) unkA5, unk42 = (s8) unkA2, unk50 = unk84, unk54 = unk78
            impacto: i8_(0xA5 + i) as i16,
            suelo: i8_(0xA2 + i) as i16,
            esc_impacto: f(0x84 + i * 4),
            esc_suelo: f(0x78 + i * 4),
            trazos: core::array::from_fn(|k| i8_(0xBA + k * 3 + i)),
            trazos_ang: core::array::from_fn(|k| f(0xD4 + (k * 3 + i) * 4)),
            // EftShot_BuildParam: unk80 = (s8) unk134[n]
            trazo_color: i8_(0x134 + i) as i16,
            nivel: s.get(0x1E + i * 2..0x20 + i * 2).map(|x| i16::from_le_bytes([x[0], x[1]])).unwrap_or(0),
            poder: f(0x3C + i * 4),
        })
    }

    /// La habilidad de la ranura 0 / 1 desde BtlSkillData (`c<pers>_param.bin` +0x880), como EftShot_BuildParam
    /// (eft_h.c:182) con slot < 2: los eventos salen en fotogramas fijos (+0x54).
    pub fn de_skill(b: &[u8], ranura: u8) -> Option<DefRanura> {
        let i = ranura as usize;
        if i > 1 {
            return None;
        }
        let s = b.get(0x880..0x980)?;
        let f = |o: usize| f32::from_le_bytes([s[o], s[o + 1], s[o + 2], s[o + 3]]);
        let i8_ = |o: usize| s[o + i] as i8;
        let nodos = core::array::from_fn(|k| i8_(0x48 + k * 2) as i32);
        let flags = u32::from_le_bytes([s[i * 4], s[i * 4 + 1], s[i * 4 + 2], s[i * 4 + 3]]);
        Some(DefRanura {
            id: i16::from_le_bytes([s[0x10 + i * 2], s[0x11 + i * 2]]),
            kind: 0,
            sub: i8_(0x62),
            clase: i8_(0x60),
            disparos: i8_(0x3A),
            rafaga: i8_(0x3C),
            vida: f(0x18 + i * 4) * 30.0,
            escala: f(0x30 + i * 4),
            velocidad: f(0x20 + i * 4) * 10.0 * 1000.0 / 3600.0 / 30.0,
            giro: f(0x28 + i * 4) * 3.14159265 / 180.0 * (1.0 / 30.0),
            flags,
            forma: i8_(0x3E),
            nodos: if flags & 4 != 0 { nodos } else { [-1; 6] },
            nodos_c: nodos,
            frames: core::array::from_fn(|k| i8_(0x54 + k * 2) as i16),
            impacto: i8_(0x46) as i16,
            suelo: i8_(0x44) as i16,
            nivel: i16::from_le_bytes([s[0x14 + i * 2], s[0x15 + i * 2]]),
            ..DefRanura::VACIA
        })
    }

    /// Lo que la línea de tiempo necesita (EftShot_Start: life = time × 30, 60 en las skills).
    pub fn linea(&self) -> linea_tiempo::Def {
        linea_tiempo::Def { id: self.id, kind: self.kind, sub: self.sub,
            vida: if self.kind == 0 { 60.0 } else { self.vida }, frames: self.frames }
    }
}

/// Un registro de golpe del paso (EftBlast_AddHit): forma entre la cabeza y la cola (rayo: cápsulas desde la boca).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Registro {
    pub ranura: u8,
    pub cabeza: V3,
    pub cola: V3,
    pub boca: V3,
    pub radio: f32,
    pub rayo: bool,
    /// EftBlast.origin: la boca al disparar (rec->unk10; el punto de salida del choque de rayos).
    pub origen: V3,
    /// Bits EFT_TASK_* que la tarea lleva (no se borran): 1 golpeó, 4 escenario, 8 perdió un choque, 0x100 choque de
    /// rayos.
    pub tocado: u32,
}

/// Lo que la pasada de golpes devuelve a una ranura (EftJTask.unk4 / hit / pos, leídos en EftBlast_PostUpdate).
#[derive(Clone, Copy, Debug)]
pub enum Resultado {
    /// Golpeó a un luchador; la cabeza queda en el punto.
    Golpe(V3),
    /// Chocó con el escenario; la cabeza queda en el punto.
    Escenario(V3),
    /// Que acabe (hit & 4).
    Parar,
    /// Choque de rayos (EFT_TASK_STRUGGLE: resultado 3): la cabeza va al punto y el rayo sigue.
    Lucha(V3),
}

/// EftBlast (eft_j.h) y su tarea.
#[derive(Clone, Copy)]
struct Blast {
    vivo: bool,
    estado: u8,
    flags: u32,
    speed: f32,
    scale: f32,
    draw_scale: f32,
    radius: f32,
    ratio: f32,
    timer: f32,
    life: f32,
    dir: V3,
    origin: V3,
    head: V3,
    tail: V3,
    vel: V3,
    emit: Instancia,
    // EftEmitNodes.flags: bit i hueco i ligado; congelado (0x1000)
    ligado: u32,
    congelado: bool,
    // EftEmitState: trailWidth / trailTime, width2 / time2
    trail_w: f32,
    trail_t: f32,
    w2: f32,
    t2: f32,
    // EftJTask.unk4 / hit / pos de la pasada de golpes
    unk4: u32,
    hit: u16,
    hit_pos: V3,
    // EFT_TASK_IMPACT_DONE: el impacto de la tarea ya salió (EftHit_SpawnImpacts, una vez por tarea)
    impactado: bool,
    // clase 6: el objeto
    prop: Prop,
    // 0x19A: pide la flag 0xA8 antes de acabar (EftPropShot_Update)
    avisa: bool,
    // los EFT_TASK_* de `Registro::tocado`
    tocado: u32,
}

const BLAST0: Blast = Blast { vivo: false, estado: 0, flags: 0, speed: 0.0, scale: 0.0, draw_scale: 0.0, radius: 0.0,
    ratio: 0.0, timer: 0.0, life: 0.0, dir: [0.0, 0.0, 1.0], origin: [0.0; 3], head: [0.0; 3], tail: [0.0; 3],
    vel: [0.0; 3], emit: Instancia::nuevo(), ligado: 0, congelado: false, trail_w: 0.0, trail_t: 0.0, w2: 0.0, t2: 0.0,
    unk4: 0, hit: 0, hit_pos: [0.0; 3], impactado: false, prop: PROP0, avisa: false, tocado: 0 };

#[derive(Clone, Copy)]
struct Ranura {
    conj: Option<Conjunto>,
    def: DefRanura,
    blasts: [Blast; INSTANCIAS],
    /// Clases 2 y 9 (efectos/rush.rs).
    rush: [Rush; INSTANCIAS],
}

/// Las 5 ranuras de un luchador y su línea de tiempo.
pub struct Ranuras {
    ranuras: [Ranura; RANURAS],
    /// Luchador dueño (0 jugador, 1 rival): los trazos de sus rush (efectos/partes/trazos.rs).
    pub lado: u8,
    pub linea: LineaTiempo,
    /// Ratio de carga del luchador (BtlCharApi_GetUnkE44): el tamaño del rayo sigue la carga.
    pub carga: f32,
    a8: bool,
    regs: [Option<Registro>; REGISTROS],
    // impacto pedido por la pasada de golpes, para quien tiene los impactos
    imp: Option<Peticion>,
    /// La secuencia de un rush en marcha y los atributos de la animación de la víctima en el paso: lo pone quien llama
    /// antes de `paso`.
    /// La animación de su dueño es de recibir un golpe (BtlCharApi_TestAnimFlag10): lo pone quien llama antes de cada paso.
    pub golpeado: bool,
    pub conectado: bool,
    pub atr_victima: u32,
    conectado_antes: bool,
    son_hab: Option<u8>,
    destello: bool,
    ev_victima: u32,
    /// Pasos desde el último golpe final de la víctima (EftDelaySe_Start) y cuántas veces toca su sonido (0x47) en este.
    son_golpe: u8,
    pub suenan: u8,
    /// El polvo que levanta la víctima en este paso (EftShotTech_UpdateTargetBurst): punto y tamaño.
    pub polvo: Option<(V3, f32)>,
    /// Clase 1: ráfagas y proyectiles (efectos/volea.rs).
    pub rafagas: Rafagas,
    /// Clases 3, 4, 5, 7 y 8 (efectos/clases.rs).
    pub clases: Clases,
    /// BtlCharApi_ObjHasFlags42: el luchador tiene encendida la parte 3 (la mano que lanza la 0x19A, fuera).
    pub parte3: bool,
    azar: crate::ptcl::Azar,
}

fn div(a: f32, b: f32) -> f32 {
    if b != 0.0 { a / b } else { 0.0 }
}
fn largo(v: V3) -> f32 {
    crate::sqrt(punto(v, v))
}
fn acos(d: f32) -> f32 {
    let d = d.clamp(-1.0, 1.0);
    crate::batalla::atan2(crate::sqrt(1.0 - d * d), d)
}

/// Rampa de tres claves o paso con tope (EftEmit_UpdateTrailWidth / UpdateWidth2): (w0, w1, w2, tiempo s, reparto,
/// paso).
pub(crate) fn rampa(w: &mut f32, t: &mut f32, k: (f32, f32, f32, f32, f32, f32), con_paso: bool) {
    let (w0, w1, w2, tiempo, split, step) = k;
    if tiempo > 0.0 {
        let total = tiempo * 30.0;
        let first = total * split;
        *t += 1.0;
        // t < first implica first > 0; first <= t < total implica total - first > 0
        if *t < first {
            *w = (w0 + (w1 - w0) * (*t / first)).max(0.0);
        } else if *t < total {
            *w = (w1 + (w2 - w1) * ((*t - first) / (total - first))).max(0.0);
        } else {
            *w = w2;
        }
    } else if con_paso {
        *w += step;
        if 0.0 < w2 && w2 < *w {
            *w = w2;
        }
    }
}

/// EftMath_RotateAboutAxis (Rodrigues).
fn girar_eje(v: V3, eje: V3, a: f32) -> V3 {
    let (c, s) = unsafe { (psp::math::cosf(a), psp::math::sinf(a)) };
    sum(sum(esc(v, c), esc(cruz(eje, v), s)), esc(eje, punto(eje, v) * (1.0 - c)))
}

/// EftAim_Home: gira `dir` hacia el nodo 0x11 del rival como mucho `max` radianes.
pub(crate) fn perseguir(pos: V3, dir: V3, ctx: &Ctx, speed: f32, max: f32) -> V3 {
    let dir = norm(dir);
    let Some(obj) = (ctx.nodo_rival)(0x11) else { return dir };
    let frames = div(largo(res(obj, pos)), speed);
    // lead = movimiento del rival por cuadro × min(frames, 15) × 0.5
    let mov = (ctx.nodo_rival)(crate::emisor::MOV_RIVAL).unwrap_or([0.0; 3]);
    let to = norm(res(sum(obj, esc(mov, frames.min(15.0) * 0.5)), pos));
    let cur = norm(dir);
    let d = punto(to, cur);
    let nd = if d > 0.0 {
        let mut ang = acos(d.min(1.0));
        if frames > 2.0 {
            ang /= frames * 0.5;
        }
        let t = if max < ang { max } else { ang };
        let eje = norm(cruz(cur, to));
        norm(girar_eje(cur, eje, t))
    } else {
        cur
    };
    norm(nd)
}

impl Blast {
    /// EftBlast_Init.
    fn iniciar(c: &Conjunto, def: &DefRanura, carga: f32, az: &mut crate::ptcl::Azar) -> Blast {
        let mut w = BLAST0;
        w.vivo = true;
        w.speed = def.velocidad;
        w.scale = def.escala;
        if def.id == 0x268 {
            w.ratio = carga; // BtlCharApi_GetUnkE5CRatio
            w.scale += w.ratio * 0.3;
            w.flags |= 0x1800;
        }
        if def.id == 0x2CD {
            w.ratio = carga; // BtlCharApi_GetUnkE60Ratio
            w.flags |= 0x800;
            w.scale = w.scale * 0.8 + w.ratio.min(0.7);
        }
        w.draw_scale = w.scale;
        w.radius = w.scale;
        if def.id == 0x14B {
            w.flags |= 0x800;
        }
        if def.clase == 6 {
            // EftPropShot_Init: sin el ratio de carga
            w.flags |= 0x800;
            w.prop = Prop::iniciar(def.id, az);
        }
        w.emit.iniciar(c);
        // EftEmit_InitState: trailWidth = width0, width2 = b0
        let h = c.cabecera();
        w.trail_w = h.f(0x08);
        w.w2 = h.f(0x2C);
        if h.b(0x21) & 4 != 0 {
            w.speed = if def.clase == 6 { w.w2 } else { w.w2 * def.escala };
            w.flags |= 0x200;
        }
        w.life = c.end_frames();
        w
    }

    /// EftEmit_UpdateNodesReq: liga cada hueco la primera vez que sale su evento y lee sus nodos.
    fn nodos(&mut self, def: &DefRanura, ev: u32, ctx: &Ctx) {
        const BITS: [u32; 6] = [2, 4, 8, 0x10, 0x20, 0x40];
        if ev & linea_tiempo::ABORT != 0 {
            self.congelado = true;
        }
        if self.congelado {
            return;
        }
        for i in 0..6 {
            if self.ligado & (1 << i) == 0 {
                if ev & BITS[i] != 0 {
                    self.ligado |= 1 << i;
                    if def.nodos[i] >= 0 {
                        self.emit.fijar_nodo(i, def.nodos[i]);
                        self.emit.fijar_nodo2(i, def.nodos2[i]);
                    }
                } else if self.ligado & 1 != 0 && def.nodos[0] >= 0 {
                    // sin ligar: el nodo del hueco 0
                    self.emit.fijar_nodo(i, def.nodos[0]);
                }
            }
        }
        self.emit.ligar_c(def.flags, &def.nodos_c, ev);
        self.emit.refrescar_nodos(ctx);
    }

    /// EftBlast_PostUpdate con lo que dejó la pasada de golpes del paso anterior.
    fn post(&mut self, c: &Conjunto, def: &DefRanura) {
        if self.unk4 & 1 != 0 {
            if def.clase == 6 {
                self.emit.marcar_fase6(c);
            }
            if def.flags & 0x10000 != 0 {
                self.flags &= !0x10;
            }
            self.flags |= 0x2000;
        } else if self.unk4 & 4 != 0 {
            self.flags |= 0x4000;
        }
        if self.hit & 1 != 0 {
            let d = res(self.hit_pos, self.head);
            self.head = self.hit_pos;
            self.tail = sum(self.tail, d);
            self.flags |= 0x20;
        } else {
            self.flags &= !0x20;
        }
        if self.hit & 4 != 0 {
            self.flags |= 1;
        }
        self.unk4 = 0;
        self.hit = 0;
    }

    /// EftBlast_Update. Devuelve el registro de golpe del paso; `muere` = la tarea acaba (EftBlast_Term).
    #[allow(clippy::too_many_arguments)]
    fn actualizar(&mut self, c: &Conjunto, def: &DefRanura, ev: u32, carga: f32, parte3: bool, ctx: &Ctx, p: &mut Partes)
        -> (Option<(V3, V3, V3, f32)>, bool) {
        let t = |b: u32| ev & b != 0;
        self.nodos(def, ev, ctx);
        let muzzle = self.emit.pos_hueco(1);
        let mut advance = false;
        if self.flags & 0x40 == 0 {
            if t(2) {
                self.dir = norm(ctx.dir); // EftAim_GetDir(&dir, &hand)
                self.estado = 0;
                self.flags |= 0x40;
            } else if t(4) {
                self.estado = 0;
                self.flags |= 0x40;
            }
        }
        if self.flags & 0x40 != 0 {
            match self.estado {
                0 => {
                    if self.flags & 0x800 == 0 {
                        self.ratio = carga;
                        self.draw_scale = self.scale * (self.ratio * 0.5 + 1.0);
                        self.radius = self.scale * (self.ratio * 0.0 + 1.0);
                    }
                    if t(4) {
                        self.flags |= 0x10;
                        self.origin = muzzle;
                        self.head = self.origin;
                        self.tail = (ctx.nodo)(0x11).unwrap_or(muzzle);
                        self.dir = norm(ctx.dir); // EftAim_GetDirKeep
                        self.vel = esc(self.dir, self.speed);
                        if self.flags & 0x1000 != 0 && self.ratio > 0.0 {
                            self.scale = def.escala + self.ratio * 0.3 * 4.0;
                        }
                        self.estado = 1;
                    }
                }
                1 => advance = true,
                2 => {
                    if self.flags & 0x1000 != 0 && self.ratio > 0.0 && self.draw_scale < self.scale {
                        self.draw_scale = (self.draw_scale + 0.1).min(self.scale);
                    }
                    if self.flags & 0x20 == 0 {
                        self.tail = self.head;
                    }
                    if def.flags & 2 == 0 {
                        if self.flags & 0x20 == 0 {
                            if def.giro > 0.0 {
                                self.dir = perseguir(self.head, self.dir, ctx, self.speed, def.giro);
                                self.vel = esc(self.dir, self.speed);
                            }
                            self.head = sum(self.head, self.vel);
                        }
                        // con 0x20 la cabeza ya está en el punto del golpe (PostUpdate)
                    }
                    if t(8) {
                        self.flags |= 9;
                        self.estado = 3;
                    }
                }
                _ => {
                    if def.flags & 0x20 != 0 {
                        self.head = sum(self.head, self.vel);
                    }
                }
            }
        }
        // una habilidad que se deja justo al salir: el END llega una sola vez y arriba solo se mira en el estado 2. Sin esto el efecto se quedaba
        // encendido hasta usarla otra vez
        if def.kind == 0 && t(8) && self.flags & 1 == 0 {
            self.flags |= 9;
            self.estado = 3;
            advance = false;
        }
        if t(linea_tiempo::ABORT) {
            if self.flags & 8 == 0 {
                self.flags |= 4;
            }
            self.flags |= 1;
        }
        // EftBlast_UpdateParts (modo 0): GetFlagsFromReq + SpawnOwn con la cabeza, la dirección y drawScale
        let ctx2 = Ctx { escala: self.draw_scale, dir: self.dir,
            pos: self.head, ..*ctx };
        self.emit.mask = (ev >> 1) & 0x3F;
        let kill = self.flags & 0x80 != 0 || self.flags & 4 != 0;
        self.emit.crear_partes(c, p, &ctx2, self.flags & 1 != 0, kill, u32::MAX);
        if def.clase == 6 {
            self.prop.paso(ev, self.flags & 5 != 0, self.emit.pos_hueco(0), self.head, self.dir);
            self.prop.esconde |= self.prop.mano && self.flags & 0x10 != 0;
        } else if self.flags & 0x10 != 0 && self.flags & 0x200 != 0 {
            let h = c.cabecera();
            rampa(&mut self.w2, &mut self.t2, (h.f(0x2C), h.f(0x30), h.f(0x34), h.f(0x38), h.f(0x3C), 0.0), false);
            self.speed = self.w2 * def.escala;
            self.vel = esc(self.dir, self.speed);
        }
        if advance {
            self.estado += 1;
        }
        if self.flags & 1 != 0 {
            self.timer += 1.0;
        }
        if self.prop.mano && self.flags & 3 == 1 && (self.timer >= self.life || self.flags & 4 != 0) {
            // la mano: el luchador puede seguir (0xA8), pero sigue escondida hasta que su animación la recoge
            if !self.prop.espera {
                self.prop.espera = true;
                self.avisa = true;
            } else if !parte3 {
                self.prop.espera = false;
            }
        }
        let mut reg = None;
        if self.flags & 2 != 0 {
            return (None, true);
        } else if self.flags & 1 != 0 {
            if !self.prop.espera && (self.flags & 4 != 0 || self.timer >= self.life) {
                self.flags |= 2;
            }
        } else if def.flags & 1 != 0 && self.flags & 0x10 != 0 {
            let h = c.cabecera();
            rampa(&mut self.trail_w, &mut self.trail_t, (h.f(0x08), h.f(0x0C), h.f(0x10), h.f(0x14), h.f(0x18),
                h.f(0x1C)), true);
            if def.forma == 0 || def.forma == 1 {
                reg = Some((self.head, self.tail, muzzle, self.radius * self.trail_w));
            }
        }
        (reg, false)
    }
}

impl Ranuras {
    pub const fn nuevo() -> Ranuras {
        const R0: Ranura = Ranura { conj: None, def: DefRanura::VACIA, blasts: [BLAST0; INSTANCIAS],
            rush: [RUSH0; INSTANCIAS] };
        Ranuras { ranuras: [R0; RANURAS], linea: LineaTiempo::nuevo(), carga: 0.0, a8: false,
            lado: 0, regs: [None; REGISTROS], imp: None, conectado: false, atr_victima: 0, conectado_antes: false, son_hab: None,
            destello: false, golpeado: false, ev_victima: 0, son_golpe: u8::MAX, suenan: 0, polvo: None, rafagas: Rafagas::nuevo(), clases: Clases::nuevo(), parte3: false,
            azar: crate::ptcl::Azar(0x1F7_0166) }
    }

    /// Al empezar la pelea, como `Partes::sembrar`.
    pub fn sembrar(&mut self, s: u32) {
        self.azar.0 = s.wrapping_mul(0x1F7_0167);
    }

    /// EftShot_InitSlot: el conjunto de emisores de la ranura (None sin paquete) y su definición.
    #[inline(never)]
    pub fn cargar(&mut self, ranura: u8, conj: Option<Conjunto>, def: &DefRanura) {
        if let Some(r) = self.ranuras.get_mut(ranura as usize) {
            r.conj = conj;
            r.def = *def;
            r.blasts = [BLAST0; INSTANCIAS];
            r.rush = [RUSH0; INSTANCIAS];
        }
    }

    /// Mata todo (EftShot_DestroyChar): sin instancias, sin línea de tiempo.
    /// Su dueño ve acabados los disparos que había (0xA8 y 0xA9): en el juego seguirían su vida hasta acabar.
    #[inline(never)]
    pub fn vaciar(&mut self) {
        let vivo = self.rafagas.activas() > 0 || self.ranuras.iter().any(|r| r.blasts.iter().any(|b| b.vivo));
        for r in self.ranuras.iter_mut() {
            r.blasts = [BLAST0; INSTANCIAS];
            r.rush = [RUSH0; INSTANCIAS];
        }
        (self.conectado, self.conectado_antes, self.destello, self.ev_victima) = (false, false, false, 0);
        self.son_golpe = u8::MAX;
        self.linea = LineaTiempo::nuevo();
        self.a8 |= vivo; // (un relevo vacía varias veces antes del paso que los lee)
        self.regs = [None; REGISTROS];
        self.imp = None;
        self.rafagas.vaciar();
        self.clases.vaciar();
        if vivo {
            self.clases.acabar();
        }
    }

    /// EftShot_Start: la petición de la ranura (`def` = la definición con la vida y la velocidad de la petición).
    /// Sin paquete no hace nada; la clase −1 solo arranca la línea de tiempo (EftShotNull muere en su primer paso).
    #[inline(never)]
    pub fn empezar(&mut self, ranura: u8, def: &DefRanura) {
        let carga = self.carga;
        let Some(r) = self.ranuras.get_mut(ranura as usize) else { return };
        let Some(c) = r.conj else { return };
        r.def = *def;
        self.linea.empezar(&def.linea());
        if matches!(def.clase, 0 | 6) {
            if let Some(b) = r.blasts.iter_mut().find(|b| !b.vivo) {
                *b = Blast::iniciar(&c, def, carga, &mut self.azar);
            }
        } else if Clases::lleva(def.clase) {
            self.clases.empezar(ranura, &c, def);
        } else if def.clase == 1 {
            self.rafagas.empezar(ranura, &c, def);
        } else if matches!(def.clase, 2 | 9) {
            if let Some(b) = r.rush.iter_mut().find(|b| !b.vivo) {
                *b = Rush::iniciar(&c, def);
            }
        }
    }

    /// Un paso de 30 Hz. `atributos`: los de la animación del luchador en el paso; `abortado`: el luchador ya no
    /// está en la técnica; con `golpeado` (su animación tiene la flag 0x10) el efecto se corta aunque ya hubiera salido; `parado`: pausa o hit-stop (no avanza nada).
    pub fn paso(&mut self, atributos: u32, abortado: bool, parado: bool, ctx: &Ctx, p: &mut Partes) {
        self.regs = [None; REGISTROS];
        // conectado el rush, sus temporizadores ya no cuentan (EftTechEvtTask_Draw / EftTechEvt_IsRushTech)
        if self.conectado && !self.conectado_antes && self.ranuras.iter().any(|r| r.rush.iter().any(|b| b.vivo)) {
            self.linea.parar();
        }
        self.conectado_antes = self.conectado;
        self.ev_victima = 0;
        // EftTechEvtTask_Update: UpdateRush con una técnica de rush (EftTechEvt_IsRushTech), si no UpdateNormal
        let ev = if self.linea.es_rush(self.conectado) {
            self.linea.paso_rush(atributos, !abortado, self.conectado, parado)
        } else {
            self.linea.paso(atributos, self.golpeado, !abortado, parado)
        };
        if parado {
            return;
        }
        let carga = self.carga;
        let mut nr = 0;
        let er = Eventos { propio: ev, conectado: self.conectado, lado: self.lado,
            victima: if self.conectado { linea_tiempo::eventos_de(self.atr_victima) } else { 0 } };
        // EftDelaySe_Update: el sonido 0x47 en los pasos 0, 3, 10, 14 y 21
        if self.son_golpe < 21 {
            self.son_golpe += 1;
            self.suenan += matches!(self.son_golpe, 1 | 3 | 10 | 14 | 21) as u8;
        }
        let mut con_rush = false;
        for (ri, r) in self.ranuras.iter_mut().enumerate() {
            let Some(c) = r.conj else { continue };
            let def = r.def;
            for b in r.rush.iter_mut().filter(|b| b.vivo) {
                con_rush |= b.paso(&c, &def, ri as u8, &er, ctx, p, &mut self.rafagas);
                // EftShotTech_UpdateNodeFx / EftRushShot_UpdateSparks
                if er.victima & 0x40 != 0 {
                    self.son_golpe = 0;
                }
                self.polvo = b.polvo.take().or(self.polvo);
                // EftShotTech_UpdateFlash: el evento 0x40 de la víctima, salvo con el bit 0x400000 de la definición; el
                // desenfoque (0x10 / 0x20), solo con el bit 0x200
                self.destello |= er.victima & 0x40 != 0 && def.flags & 0x400000 == 0;
                if def.flags & 0x200 != 0 {
                    self.ev_victima |= er.victima;
                }
            }
            for b in r.blasts.iter_mut().filter(|b| b.vivo) {
                // EftShot_PlayFireSound: el sonido de una habilidad, el último que toque (con la 0x27, sin el de la carga)
                if def.kind == 0 {
                    for (si, n) in [(ev & linea_tiempo::START != 0 && def.id != 0x27, 0),
                        (ev & linea_tiempo::FIRE != 0, 1), (atributos & 0x4_0000 != 0, 2)] {
                        if si {
                            self.son_hab = Some(n);
                        }
                    }
                }
                b.post(&c, &def);
                let (reg, muere) = b.actualizar(&c, &def, ev, carga, self.parte3, ctx, p);
                if core::mem::take(&mut b.avisa) {
                    self.a8 = true;
                }
                if muere {
                    // EftBlast_Term
                    b.vivo = false;
                    if def.kind != 0 && !b.prop.mano {
                        self.a8 = true;
                    }
                }
                if let Some((cabeza, cola, boca, radio)) = reg {
                    if nr < REGISTROS {
                        self.regs[nr] = Some(Registro { ranura: ri as u8, cabeza, cola, boca, radio,
                            rayo: def.forma == 1, origen: b.origin, tocado: b.tocado });
                        nr += 1;
                    }
                }
            }
        }
        // EftShotTech_Term: sin técnica de golpes no queda estela del orbe
        if !con_rush {
            unsafe { (*(&raw mut crate::orbe::ORBES)).matar(self.lado as usize & 1, p) };
        }
        // clases 3, 4, 5, 7 y 8, y la 1 (EftVolley) con los EftBlastObj de la 1 y la 4
        if self.rafagas.activas() + self.clases.activas() > 0 {
            let mut conjs = [None; RANURAS];
            let mut defs = [DefRanura::VACIA; RANURAS];
            for (i, r) in self.ranuras.iter().enumerate() {
                conjs[i] = r.conj;
                defs[i] = r.def;
            }
            self.clases.paso(&conjs, &defs, &mut Entorno { ev, linea: &mut self.linea, rafagas: &mut self.rafagas }, ctx, p);
            self.a8 |= self.clases.tomar_a8();
            if self.rafagas.paso(&conjs, &defs, ev, &mut self.linea, ctx, p) {
                self.a8 = true;
            }
        }
    }

    /// Lo que la pasada de golpes devuelve al proyectil `serie` de una ráfaga (clase 1) o al registro de una tarea de
    /// efectos/clases.rs; `guardia`: el rival lo paró; `varios`: la técnica es de varios golpes.
    pub fn resultado_disparo(&mut self, serie: u16, r: Resultado, guardia: bool, varios: bool) {
        let mut defs = [DefRanura::VACIA; RANURAS];
        for (i, s) in self.ranuras.iter().enumerate() {
            defs[i] = s.def;
        }
        if serie & SERIE0 != 0 {
            self.clases.resultado(serie, r, guardia, &defs, varios);
        } else {
            self.rafagas.resultado(serie, r, &defs, &mut self.imp);
        }
    }

    /// Los disparos de clase 9 en vuelo (EftRushShot) para la pasada contra los disparos del otro; a los luchadores los prueba la batalla.
    /// `tocado` lleva 0x100 si ya está en un choque de rayos.
    pub fn bolas(&self) -> impl Iterator<Item = Registro> + '_ {
        self.ranuras.iter().enumerate().flat_map(|(ri, r)| r.rush.iter().filter_map(move |b| {
            let (cabeza, cola, origen, radio, sujeta) = b.registro()?;
            Some(Registro { ranura: ri as u8, cabeza, cola, boca: origen, radio, rayo: false, origen, tocado: if sujeta { 0x100 } else { 0 } })
        }))
    }

    /// Los registros de golpe del último paso (uno por instancia que dispara).
    pub fn registros(&self) -> impl Iterator<Item = Registro> + '_ {
        self.regs.iter().flatten().copied()
    }

    /// Lo que la pasada de golpes devuelve a la instancia que disparó en la ranura (la primera viva con disparo). Pide
    /// una vez por instancia su impacto como EftHit_SpawnTechImpact: sobre un luchador la explosión impactFx con
    /// impactScale y subida 0.5, en el escenario groundFx con groundScale y subida 1.0; en el punto del golpe y con la
    /// dirección de la cabeza a la cola. Sin portar: el golpe de rush (nodo 0x11 del rival) y BtlCharApi_TestFlagA4.
    #[inline(never)]
    pub fn resultado(&mut self, ranura: u8, r: Resultado) {
        let Some(s) = self.ranuras.get_mut(ranura as usize) else { return };
        let def = s.def;
        if let Some(b) = s.rush.iter_mut().find(|b| b.vuela()) {
            // clase 9: acaba donde da (EftHit_CalcResult: 4 o 5), con su impacto
            let (q, id, escala, subida) = match r {
                Resultado::Golpe(q) => (q, def.impacto, def.esc_impacto, 0.5),
                Resultado::Escenario(q) => (q, def.suelo, def.esc_suelo, 1.0),
                // EFT_TASK_LOST_CLASH y EFT_TASK_STRUGGLE, como en los rayos
                Resultado::Parar => return b.choca(None),
                Resultado::Lucha(q) => return b.sujetar(q),
            };
            let dir = b.sitio().0;
            b.choca(Some(q));
            if id >= 0 {
                self.imp = Some(Peticion { grupo: 1, id: id as i32, pos: q, dir, escala, subida });
            }
            return;
        }
        let Some(b) = s.blasts.iter_mut().find(|b| b.vivo && b.flags & 0x10 != 0) else { return };
        let dir = norm(res(b.tail, b.head));
        let imp = match r {
            Resultado::Golpe(q) => {
                // EftHit_CalcResult: la clase 0 se queda en el punto; la 6 (un golpe) acaba: 4
                b.unk4 |= 1;
                b.tocado |= 1;
                b.hit |= if def.clase == 6 { 4 } else { 1 };
                b.hit_pos = q;
                (def.impacto >= 0).then_some((def.impacto, def.esc_impacto, 0.5, q))
            }
            Resultado::Escenario(q) => {
                b.tocado |= 4;
                b.hit |= if def.clase == 6 { 5 } else { 1 };
                b.hit_pos = q;
                (def.suelo >= 0).then_some((def.suelo, def.esc_suelo, 1.0, q))
            }
            Resultado::Parar => {
                b.tocado |= 8;
                b.hit |= 4;
                None
            }
            Resultado::Lucha(q) => {
                b.tocado |= 0x100;
                b.hit |= 1;
                b.hit_pos = q;
                None
            }
        };
        if let Some((id, escala, subida, pos)) = imp {
            if !b.impactado {
                b.impactado = true;
                self.imp = Some(Peticion { grupo: 1, id: id as i32, pos, dir, escala, subida });
            }
        }
    }

    /// BtlScene_Reset(2 / 3) de la capa del luchador al acabar un choque de rayos (EftStruggle_End, eft_r.c:202): los
    /// rayos vivos sueltan sus emisores (EftBlast_Reset -> EftEmit_KillAll) y mueren, y la línea de tiempo acaba.
    pub fn matar(&mut self) {
        for r in self.ranuras.iter_mut() {
            for b in r.blasts.iter_mut().filter(|b| b.vivo) {
                b.flags |= 0x80 | 4 | 1;
            }
            for b in r.rush.iter_mut().filter(|b| b.vuela()) {
                b.choca(None);
            }
        }
        self.linea = LineaTiempo::nuevo();
        self.regs = [None; REGISTROS];
        self.rafagas.vaciar();
    }

    /// ¿Pidió el destello blanco (EftFlash) desde la última vez?
    pub fn tomar_destello(&mut self) -> bool {
        core::mem::replace(&mut self.destello, false)
    }
    /// Eventos de la víctima del último paso que mueven el desenfoque.
    pub fn eventos_desenfoque(&self) -> u32 {
        self.ev_victima
    }

    /// El impacto pedido (para `impacto::Impactos::lanzar`).
    #[inline(never)]
    pub fn tomar_impacto(&mut self) -> Option<Peticion> {
        self.imp.take().or_else(|| self.clases.tomar_impacto())
    }

    /// La flag 0xA7 del luchador (fin de la carga).
    pub fn a7(&self) -> bool {
        self.linea.a7()
    }
    /// La flag 0xA8 (fin del rayo: EftShot_SetHeldFlagA8 en EftBlast_Term); se consume al leerla.
    pub fn a8(&mut self) -> bool {
        core::mem::replace(&mut self.a8, false)
    }

    /// El conjunto de emisores de la ranura (las hojas de texturas para el dibujo).
    pub fn conjunto(&self, ranura: u8) -> Option<&Conjunto> {
        self.ranuras.get(ranura as usize)?.conj.as_ref()
    }
    /// La definición de la ranura (para `empezar` con la petición del luchador).
    pub fn def(&self, ranura: u8) -> Option<DefRanura> {
        self.ranuras.get(ranura as usize).map(|r| r.def)
    }

    /// Ranuras con un efecto cargado que lleva el disparo (`batalla::EfeTec::hay`: la carga y el bucle de
    /// disparo siguen las flags 0xA7 / 0xA8 del efecto).
    pub fn hay(&self) -> [bool; RANURAS] {
        let mut h = [false; RANURAS];
        for (i, r) in self.ranuras.iter().enumerate() {
            h[i] = r.conj.is_some() && matches!(r.def.clase, 0 | 1 | 3 | 4 | 5 | 6 | 8);
        }
        h
    }

    /// Ranuras con efecto de clase 9 cargado (EftRushShot, efectos/rush.rs: el efecto lleva el proyectil;
    /// `batalla::EfeTec::proyectil`). La clase 2 no: sus disparos sueltos (EftShotTech_FireShots) no se portan.
    pub fn hay_proyectil(&self) -> [bool; RANURAS] {
        let mut h = [false; RANURAS];
        for (i, r) in self.ranuras.iter().enumerate() {
            h[i] = r.conj.is_some() && r.def.clase == 9;
        }
        h
    }

    /// Para las pruebas: dónde va la bola de clase 9 de la ranura y si sigue en el aire.
    #[cfg(test)]
    pub fn bola(&self, ranura: u8) -> Option<(V3, bool)> {
        self.ranuras[ranura as usize].rush.iter().find(|b| b.vivo).map(|b| (b.sitio().1, b.vuela()))
    }

    /// Para las pruebas: una bola de clase 9 y subtipo 8 en vuelo.
    #[cfg(test)]
    pub fn probar_bola(&mut self, ranura: u8, antes: V3, pos: V3, radio: f32) {
        let r = &mut self.ranuras[ranura as usize];
        (r.def.clase, r.def.sub, r.def.disparos, r.def.flags, r.def.kind) = (9, 8, 1, 0x0600_0219, 2);
        r.rush[0] = Rush::en_vuelo(antes, pos, radio);
    }

    /// Algún EftRushShot enganchado a la secuencia (`Rush::oscurece`): el tinte 0 del escenario (graficos/tinte.rs).
    pub fn oscurece(&self) -> bool {
        self.ranuras.iter().any(|r| r.rush.iter().any(|b| b.oscurece()))
    }

    /// Ranuras con efecto de clase 1, 3, 4, 5 u 8 cargado (la ráfaga crea y mueve sus proyectiles: `batalla::EfeTec::rafaga`).
    pub fn hay_rafaga(&self) -> [bool; RANURAS] {
        let mut h = [false; RANURAS];
        for (i, r) in self.ranuras.iter().enumerate() {
            h[i] = r.conj.is_some() && matches!(r.def.clase, 1 | 3 | 4 | 5 | 8);
        }
        h
    }

    /// Los modelos y mallas del último paso (graficos/objetos_tec.rs).
    #[inline(never)]
    pub fn dibujos(&self, f: &mut dyn FnMut(&Dibujo)) {
        for (i, r) in self.ranuras.iter().enumerate() {
            for b in r.blasts.iter().filter(|b| b.vivo) {
                if let Some(d) = b.prop.dibujo(i as u8) {
                    f(&d);
                }
            }
            for (m, pos) in r.rush.iter().filter(|b| b.vivo).filter_map(|b| b.modelo) {
                f(&Dibujo { ranura: i as u8, que: crate::clases::Que::Modelo, m, pos, alfa: 128.0 });
            }
        }
        self.clases.dibujos(&|i| self.ranuras.get(i).map(|r| r.def).unwrap_or(DefRanura::VACIA), f);
    }

    /// La mano del luchador es el disparo de la 0x19A y no se ve en su sitio (BtlCharApi_ObjSetFlag100).
    pub fn esconde_mano(&self) -> bool {
        self.ranuras.iter().any(|r| r.blasts.iter().any(|b| b.vivo && b.prop.esconde))
    }

    /// Nodo del hueco a partir del argumento sin convertir del evento (`arg`, máscara de nodos) como lo eligen
    /// EftEmit_UpdateNodesReq (eft_i.c:1194) y EftShot_GetAttrKind (eft_g.c:1529): con dos de los bits 0x10000 /
    /// 0x20000 / 0x40000, el par de EftShot_GetAttrPair (eft_g.c:1584: 0x2D y 0x1F; con 0x40000, 0x36 en el lugar del que
    /// falta, y en los dos si están los tres); con la flag 0x2000 de la definición, 0x36; si no, BtlObjAnim_MaskToNode. Devuelve
    /// los dos nodos (el segundo −1 si el evento solo tiene uno).
    pub fn nodo_evento(&self, ranura: u8, arg: u32) -> (i32, i32) {
        let dos = [0x10000u32, 0x20000, 0x40000].iter().filter(|&&b| arg & b != 0).count() >= 2;
        if dos {
            let (a, b, c) = (arg & 0x20000 != 0, arg & 0x10000 != 0, arg & 0x40000 != 0);
            return (if c && b { 0x36 } else { 0x2D }, if c && a { 0x36 } else { 0x1F });
        }
        let flags = self.ranuras.get(ranura as usize).map(|r| r.def.flags).unwrap_or(0);
        if flags & 0x2000 != 0 {
            return (0x36, -1);
        }
        (crate::anim::mascara_a_nodo(arg) as i32, -1)
    }

    /// EftShot_GetAttrKind: el nodo del evento de la animación de la técnica para el hueco `hueco` de la ranura (se
    /// usa la primera vez que sale su evento).
    pub fn poner_nodo(&mut self, ranura: u8, hueco: usize, nodo: (i32, i32)) {
        if let Some(r) = self.ranuras.get_mut(ranura as usize) {
            if hueco < 6 && r.def.flags & 4 == 0 {
                (r.def.nodos[hueco], r.def.nodos2[hueco]) = nodo;
            }
        }
    }

    /// Cambio de personaje o de forma (EftShot_DestroyChar + recarga): sin instancias, sin paquetes, sin partes salvo
    /// las del conjunto `conservar` (la transformación, que sigue durante el cambio de modelo).
    pub fn cambiar_personaje(&mut self, p: &mut Partes, conservar: u8) {
        self.vaciar();
        for r in self.ranuras.iter_mut() {
            r.conj = None;
            r.def = DefRanura::VACIA;
        }
        p.vaciar_salvo(conservar);
    }

    /// Un paso de 30 Hz unido a la técnica en curso (main.rs y el simulador): devuelve a la ranura lo que dio la
    /// pasada de golpes, avanza y deja en `efe` las flags 0xA7 / 0xA8 y el registro de golpe de la ranura, en
    /// coordenadas del port ((x, −y, −z) × 0.1).
    #[inline(never)] // fuera del bucle principal, que roza el tamaño máximo de una función en MIPS
    pub fn paso_con_batalla(&mut self, efe: &mut crate::batalla::EfeTec, ranura: u8, atributos: u32, abortado: bool,
        parado: bool, ctx: &Ctx, p: &mut Partes) {
        let juego = |q: V3| [q[0] * 10.0, -q[1] * 10.0, -q[2] * 10.0];
        let port = |q: V3| [q[0] * 0.1, -q[1] * 0.1, -q[2] * 0.1];
        if !parado {
            if let Some((golpe, q)) = efe.resultado.take() {
                self.resultado(ranura, if golpe { Resultado::Golpe(juego(q)) } else { Resultado::Escenario(juego(q)) });
            }
            for r in efe.vol_res.iter_mut() {
                if let Some((serie, q, que)) = r.take() {
                    self.resultado_disparo(serie,
                        if que != 0 { Resultado::Golpe(juego(q)) } else { Resultado::Escenario(juego(q)) }, que == 2, efe.varios);
                }
            }
            if core::mem::take(&mut efe.golpe_cuerpo) {
                let defs = core::array::from_fn::<_, RANURAS, _>(|i| self.ranuras[i].def);
                self.clases.golpe_cuerpo(&defs);
            }
        }
        if !parado && core::mem::take(&mut efe.fin) {
            // EftJTask.hit & 4 (EftBlast_PostUpdate: flag 1, el disparo empieza su final)
            if let Some(b) = self.ranuras.get_mut(ranura as usize)
                .and_then(|s| s.blasts.iter_mut().find(|b| b.vivo && b.flags & 0x10 != 0)) {
                b.hit |= 4;
            }
            if let Some(b) = self.ranuras.get_mut(ranura as usize).and_then(|s| s.rush.iter_mut().find(|b| b.vuela())) {
                b.choca(None);
            }
            self.clases.fin();
        }
        self.paso(atributos, abortado, parado, ctx, p);
        if parado {
            return;
        }
        efe.son_hab = self.son_hab.take();
        efe.hay = self.hay();
        efe.cuenta = core::array::from_fn(|i| self.ranuras[i].conj.is_some() && self.ranuras[i].def.sub != 5);
        if !self.a7() {
            (efe.a7, efe.espera[0]) = (false, 0);
        } else if !efe.a7 && efe.espera[0] == 0 {
            efe.espera[0] = 2;
        }
        if self.a8() {
            efe.espera[1] = 2;
        }
        if self.clases.tomar_a9() {
            efe.espera[2] = 2;
        }
        let reg = self.registros().find(|g| g.ranura == ranura);
        efe.sigue = self.ranuras.get(ranura as usize).is_some_and(|s| s.def.flags & 0x20 != 0);
        efe.boca = reg.filter(|g| g.rayo).map(|g| port(g.boca));
        efe.rayo = reg.map(|g| (port(g.cabeza), port(g.cola), g.radio * 0.1));
        efe.rafaga = self.hay_rafaga();
        let d = self.ranuras.get(ranura as usize).map(|s| s.def).unwrap_or(DefRanura::VACIA);
        efe.desde_atacante = d.kind != 0 && d.sub == 3;
        efe.proyectil = self.hay_proyectil();
        efe.calla = core::array::from_fn(|i| self.ranuras.get(i).map_or(0, |r| match r.def.clase { 3 => 3, 4 => 2, _ => 0 }));
        efe.vol_reg = [None; crate::volea::OBJETOS];
        for (i, g) in self.clases.registros().chain(self.rafagas.registros()).enumerate().take(crate::volea::OBJETOS) {
            // la variante 3 del anillo no tiene velocidad: empuja desde el volumen hacia el nodo 3 del rival
            let vel = if g.modo & crate::volea::VARIOS == 0 { port(g.vel) } else {
                match (ctx.nodo_rival)(3 | crate::clases::RIVAL) {
                    Some(n) => {
                        let v = port(res(n, g.pos));
                        // justo encima, el rumbo 0 del juego
                        if v[0].abs() > 1e-4 || v[2].abs() > 1e-4 { v } else { [0.0, 0.0, -1.0] }
                    }
                    None => [0.0; 3],
                }
            };
            efe.vol_reg[i] = Some(crate::batalla::RegVol { serie: g.serie, pos: port(g.pos), prev: port(g.prev), vel,
                radio: g.radio * 0.1, ultimo: g.ultimo, capsulas: g.capsulas,
                boca: (g.capsulas && g.serie & SERIE0 != 0).then(|| port(g.start)), modo: g.modo });
        }
    }

    /// Alguna instancia viva.
    pub fn activas(&self) -> usize {
        self.ranuras.iter()
            .map(|r| r.blasts.iter().filter(|b| b.vivo).count() + r.rush.iter().filter(|b| b.vivo).count())
            .sum::<usize>()
            + self.rafagas.activas() + self.clases.activas()
    }
    /// La cabeza de la primera instancia viva de la ranura (pruebas y dibujo de depuración).
    pub fn cabeza(&self, ranura: u8) -> Option<V3> {
        self.ranuras.get(ranura as usize)?.blasts.iter().find(|b| b.vivo).map(|b| b.head)
    }
    /// Factor de anchura de estela de la primera instancia viva (EftEmit_GetTrailWidth).
    pub fn anchura_estela(&self, ranura: u8) -> Option<f32> {
        self.ranuras.get(ranura as usize)?.blasts.iter().find(|b| b.vivo).map(|b| b.trail_w)
    }
    /// Radio del objeto de la primera instancia viva (EftBlast.radius).
    pub fn radio_objeto(&self, ranura: u8) -> Option<f32> {
        self.ranuras.get(ranura as usize)?.blasts.iter().find(|b| b.vivo).map(|b| b.radius)
    }
    /// Temporizador de final de la primera instancia viva.
    pub fn temporizador(&self, ranura: u8) -> Option<f32> {
        self.ranuras.get(ranura as usize)?.blasts.iter().find(|b| b.vivo).map(|b| b.timer)
    }
}
