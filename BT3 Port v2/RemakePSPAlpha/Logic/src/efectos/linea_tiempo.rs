//! Línea de tiempo de una técnica (EftTechEvt, src/battle/eft_k.c) con los temporizadores que arranca EftShot_Start
//! (src/battle/eft_h.c): convierte los atributos de la animación del luchador (o la tabla de fotogramas de la
//! definición) en los eventos de cada paso que leen todos los módulos de efectos (START, FIRE, END…), y pone la flag
//! 0xA7 del luchador (fin de la carga) cuando acaba el adelanto.
//!
//! Diferencia con el original: el juego avanza los dos temporizadores en el callback de DIBUJO de la tarea
//! (EftTechEvtTask_Draw, una vez por cuadro); aquí se avanzan en el mismo `paso`, después de los eventos, una vez por
//! paso de 30 Hz (mismo orden: actualización y luego dibujo). Las técnicas de golpes (EftTechEvtTask_UpdateRush) van
//! en su tarea (clase 9).

// EFT_TECH_EVT_* (eft_k.h)
pub const START: u32 = 0x2;
pub const FIRE: u32 = 0x4;
pub const END: u32 = 0x8;
pub const ABORT: u32 = 0x400;
// EFT_TECH_REQ_*
const REQ_STOP: u32 = 0x1;
const REQ_RESTART: u32 = 0x2;
const REQ_EXPIRE: u32 = 0x4;
// EftTechEvtTask.flags
const F_FIRE_TIMER: u32 = 0x2;
const F_END_TIMER: u32 = 0x4;
const F_FIRED_SKILL: u32 = 0x20;
/// EftTechEvtTask flag 8: el rush ya conectó (EftTechEvtTask_UpdateRush).
const F_CONECTADO: u32 = 0x8;

/// Lo que la línea de tiempo necesita de la ranura (EftShotParam, eft_h.h).
#[derive(Clone, Copy)]
pub struct Def {
    /// Id de la técnica.
    pub id: i16,
    /// 0 skill, 1 técnica, 2 Ultimate.
    pub kind: u8,
    /// EftShotParam.unk5 (super +0x13B[i] / skill +0x62[i]): 5 acorta el adelanto.
    pub sub: i8,
    /// Vida del efecto en pasos (tiempo de la petición × 30; 60 en las skills).
    pub vida: f32,
    /// Fotogramas de START, FIRE, END, 0x10, 0x20, 0x40 (EftShotParam.unk16; -1 = sin; solo skills).
    pub frames: [i16; 6],
}

/// EftShot_GetLeadTime: pasos entre el START y la flag 0xA7, convertidos a entero como al pasarlos a
/// EftTechEvt_Start (s32 flagTime). La FPU de la PS2 trunca en vez de redondear: 1.3 × 30 da 38 y 0.7 × 30 da 20
/// (t13/09: la Genkidama sale a los 38).
pub fn adelanto(d: &Def) -> i32 {
    let mut t = 0.85f32 * 30.0f32;
    match d.kind {
        1 => {
            if d.sub == 5 {
                t = 0.8f32 * 30.0f32;
            }
        }
        2 => {
            t = 0.8f32 * 30.0f32;
            if d.sub != 5 {
                t = 38.0;
            }
            if d.id == 0x268 {
                t = 20.0;
            }
            if d.id == 0x290 {
                t = 0.0;
            }
        }
        _ => {}
    }
    t as i32
}

/// BtlObjAnim_UpdateEvents (bobj_a.c): OR de los atributos (palabra baja) de los eventos con fotograma en
/// (anterior, actual], con los fotogramas truncados tras sumar 1/60; si no cambia, (actual - 1, actual].
pub fn atributos_entre(eventos: impl Iterator<Item = (u32, u16)>, f0: f32, f1: f32) -> u32 {
    let cur = (f1 + 1.0 / 60.0) as i32;
    let mut prev = (f0 + 1.0 / 60.0) as i32;
    if cur == prev {
        prev -= 1;
    }
    eventos.filter(|&(_, f)| prev < f as i32 && f as i32 <= cur).fold(0, |a, (at, _)| a | at)
}

/// Los atributos de la animación de la víctima como eventos (EftTechEvtTask_UpdateRush, eft_k.c:907).
pub fn eventos_de(a: u32) -> u32 {
    [(0x200u32, START), (0x400, FIRE), (0x1000, 0x10), (0x2000, 0x20), (0x4000, 0x40), (0x200000, 0x80), (0x400000, 0x100),
        (0x800000, 0x200)].into_iter().fold(0, |r, (b, e)| if a & b != 0 { r | e } else { r })
}

/// La entrada de un luchador (EftTechEvtEntry) y su tarea de línea de tiempo (EftTechEvtTask).
pub struct LineaTiempo {
    activa: bool,
    def: Def,
    eventos: u32,
    pedidos: u32,
    flags: u32,
    frame: i32,
    usar_frames: bool,
    fire_timer: i32,
    end_timer: i32,
    end_time: i32,
    a7: bool,
}

impl LineaTiempo {
    pub const fn nuevo() -> LineaTiempo {
        LineaTiempo { activa: false, def: Def { id: 0, kind: 0, sub: 0, vida: 0.0, frames: [-1; 6] }, eventos: 0,
            pedidos: 0, flags: 0, frame: 0, usar_frames: false, fire_timer: 0, end_timer: 0, end_time: 0, a7: false }
    }

    /// EftTechEvt_Start + EftTechEvtTask_Init.
    pub fn empezar(&mut self, d: &Def) {
        self.def = *d;
        self.activa = true;
        self.flags = 0;
        self.frame = 0;
        self.fire_timer = adelanto(d);
        // EftTechEvt_Start(src, lead, life): endTimer = endTime = life - 1 (s32)
        self.end_time = d.vida as i32 - 1;
        self.end_timer = self.end_time;
        self.usar_frames = d.kind == 0 && d.frames.iter().any(|&f| f != -1);
        self.pedidos = 0;
        self.a7 = false;
    }

    /// Un paso de 30 Hz: EftTechEvt_Update (borra los eventos), EftTechEvtTask_Update y EftTechEvtTask_Draw.
    /// `atributos`: los de la animación del luchador en este paso (`atributos_entre`); `interrumpido`: la animación
    /// tiene la flag 0x10 (BtlCharApi_TestAnimFlag10); `en_accion`: sigue en la técnica (o en la skill, kind 0);
    /// `parado`: tiempo parado para el luchador (pausa, hit-stop: BtlScene_IsCharStopped).
    pub fn paso(&mut self, atributos: u32, interrumpido: bool, en_accion: bool, parado: bool) -> u32 {
        self.eventos = 0;
        if !self.activa || parado {
            return 0;
        }
        self.actualizar(atributos, interrumpido, en_accion);
        if self.activa {
            self.dibujo();
        }
        self.eventos
    }

    /// EftTechEvt_IsRushTech (eft_k.c:985): técnica (kind != 0) con sub 5 o el luchador en la secuencia del rush.
    pub fn es_rush(&self, en_secuencia: bool) -> bool {
        self.def.kind != 0 && (self.def.sub == 5 || en_secuencia)
    }

    /// EftTechEvtTask_Update con una técnica de rush: EftTechEvtTask_UpdateRush (eft_k.c:907) y el dibujo. Sin
    /// temporizador de fin: los eventos de la animación del luchador (`atributos`) salen hasta su END (0x800) o hasta
    /// dejar la técnica (`en_accion`) o, ya conectado, la secuencia (`en_secuencia`). Los de la víctima (su propia
    /// entrada en el juego) los lleva quien llama.
    pub fn paso_rush(&mut self, atributos: u32, en_accion: bool, en_secuencia: bool, parado: bool) -> u32 {
        self.eventos = 0;
        if !self.activa || parado {
            return 0;
        }
        if en_secuencia {
            self.flags |= F_CONECTADO;
        }
        if self.flags & F_CONECTADO != 0 {
            self.frame += 1;
        }
        if !en_accion || (self.flags & F_CONECTADO != 0 && !en_secuencia) {
            self.eventos |= ABORT;
            self.activa = false;
            return self.eventos;
        }
        if atributos & 0x800 != 0 {
            self.eventos |= END;
            self.activa = false;
            return self.eventos;
        }
        if atributos & 0x200 != 0 {
            self.eventos |= START;
            self.flags |= F_FIRE_TIMER;
        }
        if atributos & 0x400 != 0 {
            self.eventos |= FIRE;
            self.flags |= F_END_TIMER;
        }
        self.eventos |= eventos_de(atributos) & !(START | FIRE);
        self.dibujo();
        self.eventos
    }

    /// EftTechEvtTask_CollectEvents.
    fn recoger(&self, a: u32) -> u32 {
        let mut ev = 0;
        if !self.usar_frames {
            ev |= a & (0x200 | 0x400 | 0x800 | 0x1000 | 0x2000 | 0x4000);
        } else {
            for (k, bit) in [0x200u32, 0x400, 0x800, 0x1000, 0x2000, 0x4000].iter().enumerate() {
                if self.frame == self.def.frames[k] as i32 {
                    ev |= bit;
                }
            }
        }
        ev | (a & (0x200000 | 0x400000 | 0x800000))
    }

    /// EftTechEvtTask_UpdateNormal.
    fn actualizar(&mut self, a: u32, interrumpido: bool, en_accion: bool) {
        let ev = self.recoger(a);
        self.frame += 1;
        if ev & 0x200 != 0 {
            self.eventos |= START;
            self.flags |= F_FIRE_TIMER;
        }
        if ev & 0x400 != 0 {
            self.eventos |= FIRE;
            if self.def.kind != 0 {
                self.flags |= F_END_TIMER;
            } else {
                self.flags |= F_FIRED_SKILL;
            }
        }
        if ev & 0x800 != 0 {
            self.eventos |= END;
            self.activa = false;
            return;
        }
        if self.def.kind == 0 {
            if interrumpido {
                self.eventos |= ABORT;
                self.activa = false;
                return;
            }
            if !en_accion {
                self.eventos |= if self.flags & F_FIRED_SKILL != 0 { END } else { ABORT };
                self.activa = false;
                return;
            }
        } else if !en_accion || interrumpido {
            self.eventos |= ABORT;
            self.activa = false;
            return;
        }
        for (bit, e) in [(0x1000u32, 0x10u32), (0x2000, 0x20), (0x4000, 0x40), (0x200000, 0x80), (0x400000, 0x100),
            (0x800000, 0x200)] {
            if ev & bit != 0 {
                self.eventos |= e;
            }
        }
        if self.end_timer <= 0 {
            self.eventos |= END;
        }
    }

    /// EftTechEvtTask_Draw: peticiones y temporizadores.
    fn dibujo(&mut self) {
        if self.pedidos & REQ_STOP != 0 {
            return;
        }
        if self.pedidos & REQ_RESTART != 0 {
            self.end_timer = self.end_time;
            self.pedidos &= !REQ_RESTART;
        }
        if self.pedidos & REQ_EXPIRE != 0 {
            self.end_timer = 0;
            self.pedidos &= !REQ_EXPIRE;
        }
        if self.flags & F_FIRE_TIMER != 0 {
            self.fire_timer -= 1;
            if self.fire_timer <= 0 {
                self.a7 = true; // BtlCharApi_SetHeldFlagA7
                self.flags &= !F_FIRE_TIMER;
            }
        }
        if self.flags & F_END_TIMER != 0 {
            self.end_timer -= 1;
            if self.end_timer <= 0 {
                self.end_timer = 0;
                self.flags &= !F_END_TIMER;
            }
        }
    }

    /// Eventos del último paso (EftTechEvt_GetEvents).
    pub fn eventos(&self) -> u32 {
        self.eventos
    }
    pub fn activa(&self) -> bool {
        self.activa
    }
    /// La flag 0xA7 del luchador (fin de la carga), desde que se pone hasta el siguiente `empezar`.
    pub fn a7(&self) -> bool {
        self.a7
    }
    /// EftTechEvt_RequestStop: los temporizadores se paran para siempre; se retira un END pendiente.
    pub fn parar(&mut self) {
        self.pedidos |= REQ_STOP;
        self.eventos &= !END;
    }
    /// EftTechEvt_RequestRestart: el temporizador de fin vuelve a empezar (si el END no salió ya).
    pub fn reanudar(&mut self) {
        if self.eventos & END == 0 {
            self.pedidos |= REQ_RESTART;
        }
    }
    /// EftTechEvt_RequestExpire: el temporizador de fin se acaba (si el END no salió ya).
    pub fn expirar(&mut self) {
        if self.eventos & END == 0 {
            self.pedidos |= REQ_EXPIRE;
        }
    }
}
