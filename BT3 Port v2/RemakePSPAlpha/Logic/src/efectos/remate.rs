//! El efecto del remate de golpes seguidos (acción 0x66: □□□△ en la mayoría; EftRushBurst, src/battle/eft_q.c): el conjunto de
//! emisores de la entrada 7 del paquete de efectos del personaje, en la mano o el pie que golpea. Hay ocho distintos para los
//! 161 personajes (`assets/remate_<k>.bin` y `assets/remates.bin`, Scripts/extraccion/export_psp_remate.py).
//!
//! Empieza en la animación 0x19A (petición 0x28), pasa a su segunda parte con los golpes, en la 0x19B (0x29), y acaba al dejar
//! la acción (0x2A). Claude para mofazz.

use crate::emisor::{Conjunto, Ctx, Instancia, Partes};
use crate::ptcl::V3;

/// Peticiones 0x28, 0x29 y 0x2A (BtlFx, btl_char_fx.c:1055).
pub const EMPIEZA: u8 = 1;
pub const GOLPES: u8 = 2;
pub const ACABA: u8 = 4;

/// Bytes del mayor (58 032).
pub const LARGO: usize = 58 * 1024;

pub struct Remate {
    pub conj: Option<Conjunto>,
    /// Qué archivo es `conj` (0xFF, ninguno).
    pub cual: u8,
    pide: u8,
    activa: bool,
    /// Ya hizo su primera actualización (EFT_RUSHBURST_POSTED), y se acaba (EFT_RUSHBURST_END).
    hecha: bool,
    acaba: bool,
    t: f32,
    vida: f32,
    nodo: i32,
    pos: V3,
    dir: V3,
    inst: Instancia,
}

impl Remate {
    pub const fn nuevo() -> Remate {
        Remate { conj: None, cual: 0xFF, pide: 0, activa: false, hecha: false, acaba: false, t: 0.0, vida: 0.0, nodo: 0x15,
            pos: [0.0; 3], dir: [0.0; 3], inst: Instancia::nuevo() }
    }

    /// Sin tarea ni peticiones.
    pub fn reiniciar(&mut self) {
        (self.activa, self.pide) = (false, 0);
    }

    /// `que`: EMPIEZA | GOLPES | ACABA; `dir`, la del registro de ataque 0x86, y `nodo` (`nodo_de_golpe`), para EMPIEZA.
    pub fn pedir(&mut self, que: u8, dir: V3, nodo: i32) {
        self.pide |= que;
        if que & EMPIEZA != 0 {
            (self.dir, self.nodo) = (dir, nodo);
        }
    }

    /// EftRushBurst_Update y PostUpdate, a 30 Hz. No avanza las partes: lo hace quien lleve la reserva.
    pub fn paso(&mut self, p: &mut Partes, nodo: &dyn Fn(i32) -> Option<V3>) {
        let pide = core::mem::take(&mut self.pide);
        let Some(c) = self.conj.as_ref() else { return };
        if pide & EMPIEZA != 0 {
            (self.activa, self.hecha, self.acaba, self.t) = (true, false, false, 0.0);
            self.pos = nodo(self.nodo).unwrap_or([0.0; 3]);
            self.inst.iniciar(c);
            self.inst.mask = 1;
            self.inst.fijar_nodo(0, self.nodo);
            self.vida = c.end_frames();
        }
        if !self.activa {
            return;
        }
        if pide & GOLPES != 0 {
            self.inst.mask |= 2;
            self.inst.fijar_nodo(1, self.nodo);
        }
        self.acaba |= pide & ACABA != 0;
        self.pos = nodo(self.nodo).unwrap_or(self.pos);
        let sin_rival = |_: i32| None;
        let ctx = Ctx { nodo, nodo_rival: &sin_rival, escala: 1.0, cuerpo: [1.0; 2], rival_sin_ki: false, dir: self.dir, pos: self.pos };
        self.inst.refrescar_nodos(&ctx);
        self.inst.crear_partes(c, p, &ctx, self.acaba, false, u32::MAX);
        if self.acaba {
            self.t += 1.0;
            self.activa = self.t < self.vida;
        }
        if self.hecha {
            self.inst.mask = 0;
        }
        self.hecha = true;
    }
}

/// BtlAct_StartSub19B: el nodo del que sale, por el lado (BtlObj_GetNodeSide) del primero que golpea; `arg`, el argumento del
/// primer evento de golpe de la animación 0x19B.
pub fn nodo_de_golpe(arg: u32) -> i32 {
    for i in 0..19 {
        if arg & (1 << i) != 0 {
            match crate::anim::mascara_a_nodo(1 << i) {
                0xC..=0xF | 0x20..=0x2D => return 0x2D,
                8..=0xB | 0x12..=0x1F => return 0x1F,
                _ => {}
            }
        }
    }
    0x15
}
