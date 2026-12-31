//! Los dos anuncios del final del combate, con la hoja de `hud_aviso.rs` (`assets/hud_aviso_tex.bin`):
//! - "Winner!" (HudNotice_Show(6): HudNotice_UpdateTrail / DrawTrail, src/battle/hud_d_b.c): ocho copias de la palabra
//!   que llegan encogiéndose una detrás de otra, el rayo que la cruza y la palabra que se hincha y se apaga;
//! - "Loser" (HudNotice_Show(7): HudNotice_UpdateBanner / DrawBanner, src/battle/hud_e.c): la palabra que cae, rebota y
//!   se encoge al apagarse.
//! - "Ringout!" (HudNotice_Show(4): HudNotice_UpdateSpinA / DrawSpin, hud_d_b.c), en (256, 224): la palabra que llega
//!   girando, espera y se hincha al apagarse. Lo pone BtlSeqFinish_Enter;
//! - "Time Up" (HudNotice_Show(5): HudNotice_UpdateSpinB), el mismo con la fila de debajo de su textura.
//! Los otros los pone BtlSeqWinTalk_Setup (btl_seq.c) al empezar la pose del ganador o del que pierde. El nodo, en (256, 352); lo
//! demás, como en `hud_aviso.rs` (pantalla centrada, y el rayo sumado donde la palabra no es transparente).

use crate::Stats;
use crate::aviso_boton::{Ramp, Spr, pintar, pintar_girado, preparar};
use crate::texpack::Paquete;
use psp::sys::{self, BlendFactor, BlendOp, GuState, StencilFunc, StencilOperation};

const NODO: (i32, i32) = (256, 352);
const NODO_RING: (i32, i32) = (256, 224);
const T_RING: usize = 4;
const T_GANA: usize = 5;
const T_PIERDE: usize = 6;
const T_RAYO: usize = 7;
const PI: f32 = 3.14159265;

pub struct AvisoFinal {
    gana: bool,
    /// Es el de fuera del ring o el del tiempo, la fila de su palabra y el giro de su nodo.
    ring: bool,
    fila: i32,
    giro: f32,
    /// -1: nada.
    estado: i32,
    rampa: Ramp,
    estela: [f32; 8],
    rayo_fot: i32,
    azar: u32,
    /// La palabra, sus copias y el rayo de esta actualización (alfa 0: ocultos).
    palabra: Spr,
    copias: [Spr; 8],
    rayo: Spr,
}

fn cubo(v: f32) -> f32 {
    v * v * v
}

impl AvisoFinal {
    pub const fn nuevo() -> AvisoFinal {
        AvisoFinal {
            gana: false,
            ring: false,
            fila: 0,
            giro: 0.0,
            estado: -1,
            rampa: Ramp::CERO,
            estela: [1.0; 8],
            rayo_fot: 0,
            azar: 0x2545_F491,
            palabra: Spr::NADA,
            copias: [Spr::NADA; 8],
            rayo: Spr::NADA,
        }
    }

    /// HudNotice_Show(6) si gana el jugador, HudNotice_Show(7) si pierde.
    pub fn mostrar(&mut self, gana: bool) {
        *self = AvisoFinal { gana, estado: 0, azar: self.azar, ..Self::nuevo() };
    }

    /// HudNotice_Show(4).
    pub fn mostrar_ring(&mut self) {
        *self = AvisoFinal { ring: true, estado: 0, azar: self.azar, ..Self::nuevo() };
    }

    /// HudNotice_Show(5).
    pub fn mostrar_tiempo(&mut self) {
        *self = AvisoFinal { ring: true, fila: 64, estado: 0, azar: self.azar, ..Self::nuevo() };
    }

    /// El de fuera del ring o el del tiempo está a la vista (con el HUD aún puesto).
    pub fn en_ring(&self) -> bool {
        self.ring && self.estado >= 0
    }

    /// HudNotice_UpdateSpinA y UpdateSpinB.
    fn fuera_del_ring(&mut self) {
        let fila = self.fila;
        let palabra = |c: f32, k: f32| {
            let mut s = Spr::nuevo(T_RING, 0, fila, 512, 64).escalar(k);
            s.alfa = (c * 128.0).clamp(0.0, 255.0) as u8;
            s
        };
        self.giro = 0.0;
        let r = &mut self.rampa;
        match self.estado {
            0 | 1 => {
                if self.estado == 0 {
                    r.empezar(0.83, 1.0, 0.0);
                    self.estado = 1;
                }
                let hecho = r.avanzar();
                let c = cubo(r.valor);
                self.palabra = palabra(1.0 - c, c + 1.0);
                self.giro = c * 3.0 * PI;
                if hecho {
                    r.empezar(1.0, 0.0, 1.0);
                    self.giro = 0.0;
                    self.estado = 2;
                }
            }
            2 => {
                self.palabra = palabra(1.0, 1.0);
                if r.avanzar() {
                    r.empezar(0.23, 1.0, 0.0);
                    self.estado = 3;
                }
            }
            3 => {
                let hecho = r.avanzar();
                let c = cubo(r.valor);
                self.palabra = palabra(c, 2.0 - c);
                if hecho {
                    self.estado = -1;
                }
            }
            _ => self.estado = -1,
        }
    }

    fn azar16(&mut self) -> i32 {
        self.azar ^= self.azar << 13;
        self.azar ^= self.azar >> 17;
        self.azar ^= self.azar << 5;
        (self.azar % 33) as i32 - 16 // Rand_IntRange(-16, 16)
    }

    fn sprite(t: usize, alfa: f32) -> Spr {
        let mut s = Spr::nuevo(t, 0, 0, 512, 64);
        s.alfa = alfa.clamp(0.0, 255.0) as u8;
        s
    }

    /// Una actualización de 30 Hz.
    pub fn paso(&mut self) {
        if self.estado < 0 {
            return;
        }
        (self.palabra, self.copias, self.rayo) = (Spr::NADA, [Spr::NADA; 8], Spr::NADA);
        if self.ring {
            self.fuera_del_ring()
        } else if self.gana {
            self.ganador()
        } else {
            self.perdedor()
        }
    }

    /// HudNotice_UpdateTrail.
    fn ganador(&mut self) {
        let r = &mut self.rampa;
        match self.estado {
            0 | 1 => {
                if self.estado == 0 {
                    r.empezar(0.93, 1.0, 0.0);
                    self.estado = 1;
                }
                for i in (0..7).rev() {
                    self.estela[i + 1] = self.estela[i];
                }
                let hecho = r.avanzar();
                self.estela[0] = r.valor;
                for i in 0..8 {
                    if i == 0 || self.estela[0] != self.estela[i - 1] {
                        let a = 1.0 - cubo(1.0 - self.estela[i]);
                        self.copias[i] = Self::sprite(T_GANA, (1.0 - a) * 128.0).escalar(a + 1.0);
                    }
                }
                if hecho && self.estela[0] == self.estela[7] {
                    r.empezar(0.35, 0.0, 1.0);
                    self.copias = [Spr::NADA; 8];
                    self.palabra = Self::sprite(T_GANA, 128.0);
                    self.estado = 2;
                }
            }
            2..=5 => {
                self.palabra = Self::sprite(T_GANA, 128.0);
                if r.avanzar() {
                    r.empezar([0.8, 0.35, 0.3, 0.3][self.estado as usize - 2], 1.0, 0.0);
                    self.estado += 1;
                }
            }
            6 => {
                if r.avanzar() {
                    self.estado = 7;
                } else {
                    let c = cubo(r.valor);
                    self.palabra = Self::sprite(T_GANA, c * 128.0).escalar((1.0 - c) * 0.3 + 1.0);
                }
            }
            _ => self.estado = -1,
        }
        // el rayo en los estados 2..4: entra por la izquierda, tiembla y sale por la derecha apagándose
        if (2..5).contains(&self.estado) {
            let v = self.rampa.valor;
            let dx = match self.estado {
                2 => (-(1.0 - v) * 512.0) as i32,
                3 => self.azar16(),
                _ => ((1.0 - v) * 512.0) as i32,
            };
            let f = self.rayo_fot * 42;
            self.rayo = Spr::nuevo(T_RAYO, 0, f, 512, 42).mover(dx, 0);
            self.rayo.alfa = 0x80;
            let k = if self.estado == 4 { v } else { 1.0 };
            self.rayo.color = [(192.0 * k) as u8, (112.0 * k) as u8, (96.0 * k) as u8];
            self.rayo_fot = (self.rayo_fot + 1) % 3;
        }
    }

    /// HudNotice_UpdateBanner.
    fn perdedor(&mut self) {
        let seno = |x: f32| unsafe { psp::math::sinf(x) };
        let r = &mut self.rampa;
        match self.estado {
            0 | 1 => {
                if self.estado == 0 {
                    r.empezar(0.4, 1.0, 0.0);
                    self.estado = 1;
                }
                let hecho = r.avanzar();
                let t = seno(r.valor * PI * 0.5);
                self.palabra = Self::sprite(T_PIERDE, (1.0 - t) * 128.0).mover(0, (t * -100.0) as i32);
                if hecho {
                    r.empezar(0.36, 0.0, 1.0);
                    self.estado = 2;
                }
            }
            2 => {
                let hecho = r.avanzar();
                let t = seno(r.valor * PI) * 0.1;
                self.palabra = Self::sprite(T_PIERDE, (1.0 - t) * 128.0).mover(0, (t * -100.0) as i32);
                if hecho {
                    r.empezar(1.73, 1.0, 0.0);
                    self.estado = 3;
                }
            }
            3 => {
                self.palabra = Self::sprite(T_PIERDE, 128.0);
                if r.avanzar() {
                    r.empezar(0.4, 1.0, 0.0);
                    self.estado = 4;
                }
            }
            4 => {
                if r.avanzar() {
                    self.estado = 5;
                } else {
                    let t = cubo(r.valor);
                    self.palabra = Self::sprite(T_PIERDE, t * 128.0).escalar(t * 0.5 + 0.5);
                }
            }
            _ => self.estado = -1,
        }
    }

    /// HudNotice_DrawTrail / DrawBanner, fuera del bucle de pasos.
    pub unsafe fn dibujar(&self, tex: &Paquete, st: &mut Stats) {
        if self.estado < 0 {
            return;
        }
        unsafe {
            preparar();
            if self.ring {
                pintar_girado(tex, &self.palabra, NODO_RING, self.giro, true, st);
                sys::sceGuDisable(GuState::Texture2D);
                return;
            }
            pintar(tex, &self.palabra, NODO, true, st);
            for c in &self.copias {
                pintar(tex, c, NODO, true, st);
            }
            if self.rayo.alfa > 0 {
                // HudNotice_GsBeginAddAlpha: la palabra deja su forma (el alfa del cuadro; aquí, el stencil a 2) y el
                // rayo se suma ahí
                sys::sceGuClearStencil(0);
                sys::sceGuClear(sys::ClearBuffer::STENCIL_BUFFER_BIT);
                sys::sceGuPixelMask(0x00FF_FFFF);
                sys::sceGuEnable(GuState::AlphaTest);
                sys::sceGuAlphaFunc(sys::AlphaFunc::Greater, 0, 0xFF);
                sys::sceGuEnable(GuState::StencilTest);
                sys::sceGuStencilFunc(StencilFunc::Always, 2, 0xFF);
                sys::sceGuStencilOp(StencilOperation::Keep, StencilOperation::Keep, StencilOperation::Replace);
                pintar(tex, &self.palabra, NODO, true, st);
                sys::sceGuPixelMask(0);
                sys::sceGuDisable(GuState::AlphaTest);
                sys::sceGuStencilFunc(StencilFunc::Equal, 2, 0xFF);
                sys::sceGuStencilOp(StencilOperation::Keep, StencilOperation::Keep, StencilOperation::Keep);
                sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::Fix, BlendFactor::Fix, 0x00FF_FFFF, 0x00FF_FFFF);
                pintar(tex, &self.rayo, NODO, true, st);
                sys::sceGuDisable(GuState::StencilTest);
                sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
            }
            sys::sceGuDisable(GuState::Texture2D);
        }
    }
}
