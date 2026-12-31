//! Cinta: tipo 17 de los paquetes de efectos (módulo EftRibbon, src/battle/eft_ab_c.c, las dos partes: la antigua
//! eft_ab y la antigua eft_ac; tipos en include/battle/eft_ab.h y eft_ac.h). Es el cuerpo de los rayos: una tira de
//! cuadros de cara a la cámara por una lista de nodos, repartidos entre dos puntos (clase 0, EftRibbon_PlaceStrip) o
//! arrastrando la historia del segundo punto (clases 1 y 2, EftRibbon_PlaceTrail1 / 2). La crea
//! EftEmit_SpawnType17 (efectos/emisor.rs).
//!
//! Cada cinta lleva sus dos bloques de definición: `prm` (EftRbnPrm: flags, mezcla, clase, fundidos, anchura por
//! clave) y `anim` (EftRbnAnim: color y pulso de escala por clave). 40 cintas (EftRibbonMgr_Init) y una reserva
//! común de 500 nodos (EFT_RBN_NODES, EftRibbon_AllocNode por turno).
//!
//! Se simula en coordenadas del juego, 30 pasos por segundo; el dibujo está en efectos/dibujo/cinta.rs.
//! Diferencias: generador aleatorio propio para el espejo (el juego usa rand() de libc); BtlScene_IsEffectStopped /
//! IsEffectHidden no se portan (siempre activas); EftRibbon_UpdateKeys se traduce de su versión no idéntica del C
//! (misma fórmula; el divisor de la segunda mitad se guarda: con unk14 = 1 el original divide por cero).

use crate::ptcl::{Blk, V3};

pub const MAX_CINTAS: usize = 40;
pub const MAX_NODOS: usize = 500; // EFT_RBN_NODES
const NIL: u16 = u16::MAX;

// EFT_RIBBON_* (eft_ac.h)
const F_ALIVE: u32 = 0x0001;
const F_STOP: u32 = 0x0002;
const F_DEAD: u32 = 0x0004;
const F_VISIBLE: u32 = 0x0008;
const F_NO_LIFE: u32 = 0x0010;
pub(crate) const F_SCROLL: u32 = 0x0020;
pub(crate) const F_MIRROR: u32 = 0x0040;
const F_FADED_IN: u32 = 0x0080;
const F_FADED_OUT: u32 = 0x0100;
const F_WIDTH_DN: u32 = 0x0200;
const F_PULSE_DN: u32 = 0x0400;
const F_TIMED_OUT: u32 = 0x1000;

/// EftRbnPrm (bloque a de la definición).
#[allow(dead_code)]
pub mod pr {
    pub const FLAGS: usize = 0x00; // 1 claves animadas, 2 espejo al azar, 4 segunda capa con desplazamiento, 8 pulso de anchura, 0x10 pulso de escala
    pub const BLEND: usize = 0x04;
    pub const KIND: usize = 0x05;
    pub const FADE_IN: usize = 0x08;
    pub const FADE_OUT: usize = 0x0C;
    pub const ANIM_TIME: usize = 0x10;
    pub const ANIM_SPLIT: usize = 0x14;
    pub const WIDTH: usize = 0x18;
    pub const WIDTH_LO: usize = 0x24;
    pub const WIDTH_HI: usize = 0x30;
    pub const WIDTH_TIME: usize = 0x3C;
    pub const ALPHA: usize = 0x48;
    pub const SCROLL: usize = 0x54;
}
/// EftRbnAnim (bloque b de la definición).
mod an {
    pub const COLOR: usize = 0x00;
    pub const PULSE_R: usize = 0x60;
    pub const PULSE_G: usize = 0x78;
    pub const PULSE_B: usize = 0x90;
    pub const PULSE_TIME: usize = 0xA8;
}

/// Lo que EftEmit_SpawnType17 le pasa a EftRibbon_Create (EftEmitArg17).
pub struct Arg {
    pub pos: V3,
    /// EftRibbonArg.dir: la cinta no lo usa.
    #[allow(dead_code)]
    pub dir: V3,
    /// Primera textura de la hoja (EftSetDef.unk2 = EftRbnArg.texBase).
    pub tex: usize,
    /// Segundos; <= 0: hasta que la paren.
    pub life: f32,
    pub size: f32,
    /// Hoja de texturas: `(id del conjunto << 16) | entrada` (efectos/emisor.rs).
    pub hoja: usize,
    pub prm: Blk,
    pub anim: Blk,
    /// Resultado del rand() de EftRibbon_InitNodes cuando la definición pide espejo al azar (prm flag 2).
    pub espejo: bool,
}

/// EftRibbonCur: valores animados de la clave actual.
#[derive(Clone, Copy)]
struct Cur {
    color: [f32; 4],
    pulse: [f32; 3],
    pulse_amp: [f32; 3],
    pulse_time: f32,
    width: f32,
    width_base: f32,
    width_amp: f32,
    width_time: f32,
    alpha: f32,
    scroll: f32,
}
const CUR0: Cur = Cur { color: [0.0; 4], pulse: [0.0; 3], pulse_amp: [0.0; 3], pulse_time: 0.0, width: 0.0,
    width_base: 0.0, width_amp: 0.0, width_time: 0.0, alpha: 0.0, scroll: 0.0 };

/// EftRbnNode.
#[derive(Clone, Copy)]
pub(crate) struct Nodo {
    usado: bool,
    pub(crate) tex: u8,
    pub(crate) pos: V3,
    pub(crate) color: [f32; 4],
    pub(crate) color2: [f32; 4],
    pub(crate) next: u16,
}

/// EftRibbon / EftRbn (la tarea).
#[derive(Clone, Copy)]
pub(crate) struct Cinta {
    pub(crate) flags: u32,
    pub(crate) kind: u8,
    pub(crate) head: u16,
    tail: u16,
    pos: V3,
    pub(crate) tex: usize,
    size: f32,
    pub(crate) hoja: usize,
    pub(crate) prm: Blk,
    anim: Blk,
    cur: Cur,
    end: V3,
    /// EftRibbon.scaleA / EftRbn.color: color de la clave con el pulso.
    pub(crate) color: [f32; 4],
    /// scaleB / color2: el de la segunda capa.
    pub(crate) color2: [f32; 4],
    max_nodes: i32,
    want_nodes: i32,
    pub(crate) num_nodes: i32,
    life: f32,
    delay: f32,
    fade_delay: f32,
    fade_time: f32,
    anim_frame: f32,
    anim_time: f32,
    anim_split: f32,
    pub(crate) width: f32,
    width_frame: f32,
    pulse_frame: f32,
    fade_in_frame: f32,
    fade_out_frame: f32,
    fade_in_time: f32,
    fade_out_time: f32,
    pub(crate) alpha: f32,
    scroll: f32,
    pub(crate) scroll_pos: f32,
    num_tex: i32,
}

impl Cinta {
    pub(crate) fn viva(&self) -> bool {
        self.flags & F_ALIVE != 0
    }
    pub(crate) fn visible(&self) -> bool {
        self.flags & F_VISIBLE != 0
    }
}

const CINTA0: Cinta = Cinta { flags: 0, kind: 0, head: NIL, tail: NIL, pos: [0.0; 3], tex: 0, size: 0.0,
    hoja: 0, prm: Blk(&[]), anim: Blk(&[]), cur: CUR0, end: [0.0; 3], color: [0.0; 4], color2: [0.0; 4],
    max_nodes: 0, want_nodes: 0, num_nodes: 0, life: 0.0, delay: 0.0, fade_delay: 0.0, fade_time: 0.0,
    anim_frame: 0.0, anim_time: 0.0, anim_split: 0.0, width: 0.0, width_frame: 0.0, pulse_frame: 0.0,
    fade_in_frame: 0.0, fade_out_frame: 0.0, fade_in_time: 0.0, fade_out_time: 0.0, alpha: 0.0, scroll: 0.0,
    scroll_pos: 0.0, num_tex: 0 };
const NODO0: Nodo = Nodo { usado: false, tex: 0, pos: [0.0; 3], color: [0.0; 4], color2: [0.0; 4], next: NIL };

/// EftRibbon_LoadKey: los valores animados de una clave.
fn cargar_clave(cur: &mut Cur, prm: &Blk, anim: &Blk, k: usize) {
    for j in 0..4 {
        cur.color[j] = anim.f(an::COLOR + k * 16 + j * 4);
    }
    for (j, o) in [an::PULSE_R, an::PULSE_G, an::PULSE_B].iter().enumerate() {
        let (lo, hi) = (anim.f(o + k * 8), anim.f(o + k * 8 + 4));
        cur.pulse[j] = lo;
        cur.pulse_amp[j] = hi - lo;
    }
    cur.pulse_time = anim.f(an::PULSE_TIME + k * 4) * 30.0;
    cur.width = prm.f(pr::WIDTH + k * 4);
    let (lo, hi) = (prm.f(pr::WIDTH_LO + k * 4), prm.f(pr::WIDTH_HI + k * 4));
    cur.width_base = lo;
    cur.width_amp = hi - lo;
    cur.width_time = prm.f(pr::WIDTH_TIME + k * 4) * 30.0;
    if prm.u32(pr::FLAGS) & 4 != 0 {
        cur.alpha = prm.f(pr::ALPHA + k * 4);
        cur.scroll = prm.f(pr::SCROLL + k * 4);
    }
}

/// EftRibbon_UpdateKeys: entre las claves 0 y 1 antes de `anim_split`, entre 1 y 2 después.
fn mezclar_claves(w: &mut Cinta) {
    let (prm, anim) = (w.prm, w.anim);
    let (t, k0, k1) = if w.anim_frame < w.anim_split {
        (w.anim_frame / w.anim_split, 0usize, 1usize) // anim_frame >= 0, así que anim_split > 0
    } else {
        let d = w.anim_time - w.anim_split;
        (if d > 0.0 { (w.anim_frame - w.anim_split) / d } else { 1.0 }, 1, 2)
    };
    let l = |a: f32, b: f32| a + (b - a) * t;
    let cur = &mut w.cur;
    for j in 0..4 {
        cur.color[j] = l(anim.f(an::COLOR + k0 * 16 + j * 4), anim.f(an::COLOR + k1 * 16 + j * 4));
    }
    for (j, o) in [an::PULSE_R, an::PULSE_G, an::PULSE_B].iter().enumerate() {
        let lo = l(anim.f(o + k0 * 8), anim.f(o + k1 * 8));
        let hi = l(anim.f(o + k0 * 8 + 4), anim.f(o + k1 * 8 + 4));
        cur.pulse[j] = lo;
        cur.pulse_amp[j] = hi - lo;
    }
    cur.pulse_time = l(anim.f(an::PULSE_TIME + k0 * 4), anim.f(an::PULSE_TIME + k1 * 4)) * 30.0;
    cur.width = l(prm.f(pr::WIDTH + k0 * 4), prm.f(pr::WIDTH + k1 * 4));
    let lo = l(prm.f(pr::WIDTH_LO + k0 * 4), prm.f(pr::WIDTH_LO + k1 * 4));
    let hi = l(prm.f(pr::WIDTH_HI + k0 * 4), prm.f(pr::WIDTH_HI + k1 * 4));
    cur.width_base = lo;
    cur.width_amp = hi - lo;
    cur.width_time = l(prm.f(pr::WIDTH_TIME + k0 * 4), prm.f(pr::WIDTH_TIME + k1 * 4)) * 30.0;
    if prm.u32(pr::FLAGS) & 4 != 0 {
        cur.alpha = l(prm.f(pr::ALPHA + k0 * 4), prm.f(pr::ALPHA + k1 * 4));
        cur.scroll = l(prm.f(pr::SCROLL + k0 * 4), prm.f(pr::SCROLL + k1 * 4));
    }
}

/// El módulo: las 40 cintas y la reserva de nodos (gEftRibbonTasks + gEftRibbonMgr).
pub struct Modulo {
    pub(crate) cintas: [Cinta; MAX_CINTAS],
    pub(crate) nodos: [Nodo; MAX_NODOS],
    next: usize,
}

impl Modulo {
    pub const fn nuevo() -> Modulo {
        Modulo { cintas: [CINTA0; MAX_CINTAS], nodos: [NODO0; MAX_NODOS], next: 0 }
    }

    /// Borra todo (cambio de personaje, salida del test).
    pub fn vaciar(&mut self) {
        for w in self.cintas.iter_mut() {
            *w = CINTA0;
        }
        for n in self.nodos.iter_mut() {
            n.usado = false;
        }
        self.next = 0;
    }

    /// Vacía solo lo que no es del conjunto `conj` (`hoja >> 16`): al cambiar de forma se recargan los archivos de la
    /// carga y de las técnicas, no el de la transformación (main.rs: cargar_carga / cargar_tecnicas).
    pub fn vaciar_salvo(&mut self, conj: usize) {
        for h in 0..self.cintas.len() {
            if self.cintas[h].flags != 0 && self.cintas[h].hoja >> 16 != conj {
                self.soltar_nodos(h);
                self.cintas[h] = CINTA0;
            }
        }
    }

    /// EftRibbon_Create + EftRibbon_Init + EftRibbon_InitNodes. None con las 40 ocupadas.
    pub fn crear(&mut self, a: &Arg) -> Option<usize> {
        let h = self.cintas.iter().position(|w| w.flags == 0)?;
        let w = &mut self.cintas[h];
        *w = CINTA0;
        let prm = a.prm;
        w.pos = a.pos;
        w.tex = a.tex;
        w.size = a.size;
        w.hoja = a.hoja;
        w.prm = prm;
        w.anim = a.anim;
        w.flags |= F_ALIVE;
        w.kind = prm.b(pr::KIND);
        if a.life <= 0.0 {
            w.flags |= F_NO_LIFE;
        } else {
            w.life = a.life * 30.0;
        }
        let pf = prm.u32(pr::FLAGS);
        if pf & 1 != 0 {
            w.anim_time = prm.f(pr::ANIM_TIME) * 30.0;
            w.anim_split = w.anim_time * prm.f(pr::ANIM_SPLIT);
            cargar_clave(&mut w.cur, &prm, &a.anim, 0);
        } else {
            cargar_clave(&mut w.cur, &prm, &a.anim, 2);
        }
        // EftRibbon_InitNodes
        if pf & 4 != 0 {
            w.flags |= F_SCROLL;
        }
        if pf & 2 != 0 && a.espejo {
            w.flags |= F_MIRROR;
        }
        w.end = a.pos;
        w.width = w.cur.width;
        w.color = [w.cur.color[0], w.cur.color[1], w.cur.color[2], 0.0];
        w.fade_in_time = prm.f(pr::FADE_IN) * 30.0;
        if w.fade_in_time <= 0.0 {
            w.flags |= F_FADED_IN;
        }
        w.fade_out_time = prm.f(pr::FADE_OUT) * 30.0;
        if w.fade_out_time <= 0.0 {
            w.flags |= F_FADED_OUT;
        } else {
            w.fade_out_frame = w.fade_out_time;
        }
        if w.flags & F_SCROLL != 0 {
            w.alpha = w.cur.alpha;
            w.scroll = w.cur.scroll;
        }
        (w.num_tex, w.max_nodes) = match w.kind {
            0 => (if w.flags & F_SCROLL != 0 { 4 } else { 3 }, 0x20),
            1 => (1, 0x10),
            _ => (4, 0x14),
        };
        Some(h)
    }

    fn w(&mut self, h: usize) -> Option<&mut Cinta> {
        self.cintas.get_mut(h).filter(|w| w.viva())
    }
    pub fn vivo(&self, h: usize) -> bool {
        self.cintas.get(h).map(|w| w.viva()).unwrap_or(false)
    }
    /// Cintas vivas (pruebas y OSD).
    #[allow(dead_code)]
    pub fn vivas(&self) -> usize {
        self.cintas.iter().filter(|w| w.viva()).count()
    }
    /// La primera cinta viva (pruebas).
    #[allow(dead_code)]
    pub fn primera_viva(&self) -> Option<usize> {
        self.cintas.iter().position(|w| w.viva())
    }
    /// Los puntos de la cinta en orden (pruebas).
    #[allow(dead_code)]
    pub fn puntos(&self, h: usize, f: &mut dyn FnMut(V3)) {
        let Some(w) = self.cintas.get(h) else { return };
        let mut i = w.head;
        while i != NIL {
            f(self.nodos[i as usize].pos);
            i = self.nodos[i as usize].next;
        }
    }

    /// EftRibbon_SetDelay, SetFadeDelay y SetFadeTime (EftSetDef.unk5 / unk6 / unk7, en pasos).
    pub fn retrasos(&mut self, h: usize, inicio: f32, parada: f32, fundido: f32) {
        let Some(w) = self.w(h) else { return };
        w.delay = inicio;
        w.fade_delay = parada;
        w.fade_time = fundido;
        if fundido > 0.0 {
            w.fade_out_time = fundido;
            w.fade_out_frame = fundido;
        }
    }
    /// EftRibbon_SetMaxNodes (3 como mínimo).
    pub fn max_nodos(&mut self, h: usize, n: i32) {
        if n < 3 {
            return;
        }
        if let Some(w) = self.w(h) {
            w.max_nodes = n;
        }
    }
    /// EftRibbon_SetPos: el primer punto.
    pub fn poner_pos(&mut self, h: usize, p: V3) {
        if let Some(w) = self.w(h) {
            w.pos = p;
        }
    }
    /// EftRibbon_SetEnd: el segundo punto; con `colocar`, una cinta de clase 0 reparte sus nodos en el acto.
    pub fn poner_fin(&mut self, h: usize, p: V3, colocar: bool) {
        let Some(w) = self.w(h) else { return };
        w.end = p;
        if colocar && w.kind == 0 {
            let w = self.cintas[h];
            colocar_tira(&w, &mut self.nodos);
        }
    }
    pub fn poner_tamano(&mut self, h: usize, s: f32) {
        if let Some(w) = self.w(h) {
            w.size = s;
        }
    }
    /// EftRibbon_Stop.
    pub fn parar(&mut self, h: usize) {
        if let Some(w) = self.w(h) {
            w.flags |= F_STOP;
        }
    }
    /// EftRibbon_Kill: la siguiente actualización la quita.
    pub fn matar(&mut self, h: usize) {
        if let Some(w) = self.w(h) {
            w.flags |= F_DEAD;
        }
    }

    /// EftRibbon_AllocNode + EftRibbon_AddNode: un nodo de la reserva (por turno) al final de la lista. El juego
    /// copia la posición del último nodo, que ya es el nuevo (puesto a cero): queda en el origen hasta colocarlo.
    fn anadir_nodo(&mut self, h: usize) -> bool {
        let mut i = self.next;
        for _ in 0..MAX_NODOS {
            if !self.nodos[i].usado {
                self.nodos[i] = Nodo { usado: true, ..NODO0 };
                self.next = if i + 1 >= MAX_NODOS { 0 } else { i + 1 };
                let w = &mut self.cintas[h];
                if w.head == NIL {
                    w.head = i as u16;
                }
                if w.tail != NIL {
                    self.nodos[w.tail as usize].next = i as u16;
                }
                w.tail = i as u16;
                return true;
            }
            i = if i + 1 >= MAX_NODOS { 0 } else { i + 1 };
        }
        false
    }

    /// EftRibbon_FreeNodes.
    fn soltar_nodos(&mut self, h: usize) {
        let w = &mut self.cintas[h];
        let mut i = w.head;
        while i != NIL {
            self.nodos[i as usize].usado = false;
            i = self.nodos[i as usize].next;
        }
        w.head = NIL;
        w.tail = NIL;
    }

    /// Un paso de 1/30 s de todas las cintas (EftRibbon_Update).
    pub fn paso(&mut self) {
        for h in 0..MAX_CINTAS {
            if self.cintas[h].viva() {
                self.actualizar(h);
            }
        }
    }

    fn actualizar(&mut self, h: usize) {
        let mut w = self.cintas[h];
        let pf = w.prm.u32(pr::FLAGS);
        if w.delay <= 0.0 {
            w.width = w.cur.width;
            w.alpha = w.cur.alpha;
            w.scroll = w.cur.scroll;
            if pf & 8 != 0 && w.cur.width_time > 0.0 {
                let t = w.width_frame / w.cur.width_time;
                let k = w.cur.width_base + w.cur.width_amp * t;
                w.width *= k;
                w.alpha *= k;
                if w.flags & F_WIDTH_DN == 0 {
                    w.width_frame += 1.0;
                    if w.cur.width_time <= w.width_frame {
                        w.width_frame = w.cur.width_time;
                        w.flags |= F_WIDTH_DN;
                    }
                } else {
                    w.width_frame -= 1.0;
                    if w.width_frame <= 0.0 {
                        w.width_frame = 0.0;
                        w.flags &= !F_WIDTH_DN;
                    }
                }
            }
            w.width *= w.size;
            w.alpha *= w.size;
            if w.flags & F_FADED_IN == 0 {
                // sin F_FADED_IN, fade_in_time > 0 (EftRibbon_InitNodes)
                let t = w.fade_in_frame / w.fade_in_time;
                w.fade_in_frame += 1.0;
                if w.fade_in_time <= w.fade_in_frame {
                    w.flags |= F_FADED_IN;
                } else {
                    w.width *= t;
                    w.alpha *= t;
                }
            }
            if w.flags & F_STOP != 0 && w.fade_delay <= 0.0 {
                if w.flags & F_FADED_OUT == 0 {
                    // sin F_FADED_OUT, fade_out_time > 0 (InitNodes o SetFadeTime con valor > 0)
                    let t = w.fade_out_frame / w.fade_out_time;
                    w.fade_out_frame -= 1.0;
                    w.width *= t;
                    w.alpha *= t;
                    if w.fade_out_frame <= 0.0 {
                        w.flags |= F_FADED_OUT;
                        w.width = 0.0;
                        w.alpha = 0.0;
                    }
                } else {
                    w.width = 0.0;
                    w.alpha = 0.0;
                }
            }
            w.color = w.cur.color;
            w.color2 = w.cur.color;
            if pf & 0x10 != 0 && w.cur.pulse_time > 0.0 {
                let t = w.pulse_frame / w.cur.pulse_time;
                for j in 0..3 {
                    let k = w.cur.pulse[j] + w.cur.pulse_amp[j] * t;
                    w.color[j] *= k;
                    w.color2[j] *= k;
                }
                if w.flags & F_PULSE_DN == 0 {
                    w.pulse_frame += 1.0;
                    if w.cur.pulse_time <= w.pulse_frame {
                        w.pulse_frame = w.cur.pulse_time;
                        w.flags |= F_PULSE_DN;
                    }
                } else {
                    w.pulse_frame -= 1.0;
                    if w.pulse_frame <= 0.0 {
                        w.pulse_frame = 0.0;
                        w.flags &= !F_PULSE_DN;
                    }
                }
            }
            if w.flags & F_SCROLL != 0 {
                w.scroll_pos += w.scroll;
                if 1.0 <= w.scroll_pos {
                    w.scroll_pos -= 1.0;
                } else if w.scroll_pos <= -1.0 {
                    w.scroll_pos += 1.0;
                }
            }
            if w.color[3] <= 0.0 || w.width <= 0.0 {
                w.flags &= !F_VISIBLE;
            } else {
                w.flags |= F_VISIBLE;
            }
            if w.kind == 0 {
                let d = crate::ptcl::res(w.end, w.pos);
                w.want_nodes = (crate::sqrt(crate::ptcl::punto(d, d)) / 60.0 + 4.0) as i32;
            } else {
                w.want_nodes += 1;
            }
            if w.want_nodes > w.max_nodes {
                w.want_nodes = w.max_nodes;
            }
            if w.num_nodes < w.want_nodes {
                self.cintas[h] = w;
                for _ in 0..(w.want_nodes - w.num_nodes) {
                    if self.anadir_nodo(h) {
                        self.cintas[h].num_nodes += 1;
                    } else {
                        break;
                    }
                }
                let (head, tail, n) = (self.cintas[h].head, self.cintas[h].tail, self.cintas[h].num_nodes);
                w.head = head;
                w.tail = tail;
                w.num_nodes = n;
            }
            match w.kind {
                0 => colocar_tira(&w, &mut self.nodos),
                1 => colocar_estela(&w, &mut self.nodos, false),
                _ => colocar_estela(&w, &mut self.nodos, true),
            }
            if pf & 1 != 0 && w.anim_frame <= w.anim_time {
                mezclar_claves(&mut w);
                w.anim_frame += 1.0;
                if w.anim_time <= w.anim_frame {
                    let (prm, anim) = (w.prm, w.anim);
                    cargar_clave(&mut w.cur, &prm, &anim, 2);
                }
            }
            if w.flags & F_NO_LIFE == 0 {
                w.life -= 1.0;
                if w.life <= 0.0 {
                    w.flags |= F_STOP;
                    if w.fade_time > 0.0 {
                        w.flags |= F_TIMED_OUT;
                    }
                }
            }
        } else {
            w.delay -= 1.0;
        }
        if w.flags & F_STOP != 0 {
            if w.fade_delay > 0.0 {
                w.fade_delay -= 1.0;
            }
            if w.fade_delay <= 0.0 && w.width <= 0.0 {
                w.flags |= F_DEAD;
            }
        }
        self.cintas[h] = w;
        if w.flags & F_DEAD != 0 {
            // BtlTask_SetDead + EftRibbon_Term
            self.soltar_nodos(h);
            self.cintas[h].flags = 0;
        }
    }
}

/// EftRibbon_PlaceStrip (clase 0): nodos repartidos por igual de `pos` a `end`; texturas 0, 1 y 2 en el primero, los
/// del medio y los dos últimos.
fn colocar_tira(w: &Cinta, nodos: &mut [Nodo; MAX_NODOS]) {
    if w.head == NIL || w.num_nodes <= 0 {
        return;
    }
    let mut pos = w.pos;
    let step = crate::ptcl::esc(crate::ptcl::res(w.end, pos), 1.0 / w.num_nodes as f32);
    let (mut i, mut n) = (0i32, w.head);
    while n != NIL {
        let nd = &mut nodos[n as usize];
        nd.pos = pos;
        nd.tex = if i == 0 { 0 } else if i < w.num_nodes - 2 { 1 } else { 2 };
        nd.color = w.color;
        if w.flags & F_SCROLL != 0 {
            nd.color2 = w.color2;
            if i == 0 || nd.next == NIL {
                nd.color2[3] = 0.0;
            }
        }
        pos = if i < w.num_nodes - 2 { crate::ptcl::sum(pos, step) } else { w.end };
        i += 1;
        n = nd.next;
    }
}

/// EftRibbon_PlaceTrail1 / 2 (clases 1 y 2): el segundo punto entra por la cabeza de la lista y cada posición baja un
/// nodo; la clase 2 pone las texturas 2, 1 y 0 y refresca el color.
fn colocar_estela(w: &Cinta, nodos: &mut [Nodo; MAX_NODOS], dos: bool) {
    let mut cur = w.end;
    let (mut i, mut n) = (0i32, w.head);
    while n != NIL {
        let nd = &mut nodos[n as usize];
        let old = nd.pos;
        nd.pos = cur;
        if dos {
            nd.tex = if i == 0 { 2 } else if i < w.num_nodes - 2 { 1 } else { 0 };
            nd.color = w.color;
        } else {
            nd.tex = 0;
        }
        cur = old;
        i += 1;
        n = nd.next;
    }
}

#[cfg(target_os = "psp")]
#[path = "../dibujo/cinta.rs"]
mod dibujo;
