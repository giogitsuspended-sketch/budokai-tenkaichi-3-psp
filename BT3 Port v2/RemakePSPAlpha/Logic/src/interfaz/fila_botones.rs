//! La fila de botones de una técnica: lo que hay que hacer para el «BOOST!» (HudPrompt, nodo 26; src/battle/hud_e_b.c,
//! HudPrompt_SetCommand / ClearCommand / AcceptCommand / UpdateCommand / DrawCommand, con lo que pide Hud_PreUpdate,
//! src/battle/hud_a.c). Las texturas, las de `aviso_boton.rs` (`assets/hud_boton_tex.bin`).
//!
//! Con el mando analógico (estado 0, el de `aviso_boton.rs`): la dirección, un «+» y RUSH; en las cargables, △
//! mantenido con la mano encima; en las de disparos repetidos, △ que se hunde y se suelta. Solo el lado 0: el rival
//! con IA lleva la entrada inyectada y su aviso no sale (BtlCtrl_GetSwitchPrompt).

use crate::Stats;
use crate::aviso_boton::{Ramp, Spr, pintar, preparar};
use crate::batalla::AvisoTec;
use crate::texpack::Paquete;

const NODO: (i32, i32) = (60, 400);
/// Entradas del paquete: la mano, □, △ y, detrás de los cuatro botones, ↑ ↓ ← → y «+».
const T_MANO: usize = 7;
const T_RUSH: usize = 10;
const T_BLAST: usize = 11;
const T_FLECHAS: usize = 13;
const T_MAS: usize = 17;

/// HudPromptIcon: textura, ancho de la celda (HudPromptIconDef.width + 1) y modo (3 suelto, 2 toda la animación, 1
/// pulsado y con la mano).
#[derive(Clone, Copy, PartialEq)]
struct Icono {
    tex: usize,
    ancho: i32,
    modo: u8,
}

const NADA: Icono = Icono { tex: 0, ancho: 0, modo: 3 };

/// Los iconos que pide Hud_PreUpdate: BtlCtrl_GetSwitchPrompt los da de uno en uno y los reparte con el icono 0x20.
fn pedidos(a: AvisoTec) -> ([Icono; 3], usize) {
    match a {
        AvisoTec::Direccion(d) => ([
            Icono { tex: T_FLECHAS + (d & 3) as usize, ancho: 17, modo: 3 },
            Icono { tex: T_MAS, ancho: 20, modo: 3 },
            Icono { tex: T_RUSH, ancho: 24, modo: 3 },
        ], 3),
        AvisoTec::Soltar => ([Icono { tex: T_BLAST, ancho: 24, modo: 1 }, NADA, NADA], 1),
        AvisoTec::Blast => ([Icono { tex: T_BLAST, ancho: 24, modo: 2 }, NADA, NADA], 1),
    }
}

pub struct Fila {
    iconos: [Icono; 3],
    n: usize,
    /// cmd.on y cmd.state (-1, nada).
    puesta: bool,
    estado: i32,
    /// cmdRamp y cmdBlink.
    rampa: Ramp,
    latido: Ramp,
    /// Actualizaciones a la vista, para el botón que se hunde (tres cuentas suelto y tres pulsado).
    reloj: i32,
    /// Icono y mano de cada uno, y sus copias que crecen al aceptarla.
    spr: [Spr; 12],
}

impl Fila {
    pub const fn nueva() -> Fila {
        Fila { iconos: [NADA; 3], n: 0, puesta: false, estado: -1, rampa: Ramp::CERO, latido: Ramp::CERO, reloj: 0,
            spr: [Spr::NADA; 12] }
    }

    pub fn visible(&self) -> bool {
        self.estado >= 0
    }

    /// Una actualización de 30 Hz: AcceptCommand si se acaba de responder; si no, SetCommand o ClearCommand; y
    /// UpdateCommand.
    pub fn paso(&mut self, pide: Option<AvisoTec>, acepta: bool) {
        if acepta {
            if core::mem::take(&mut self.puesta) {
                self.estado = 5;
            }
        } else if let Some(a) = pide {
            let (iconos, n) = pedidos(a);
            if !self.puesta || n != self.n || iconos != self.iconos {
                if !self.puesta {
                    self.estado = 0;
                }
                (self.iconos, self.n, self.puesta, self.reloj) = (iconos, n, true, 0);
            }
        } else if core::mem::take(&mut self.puesta) {
            self.estado = 3;
        }
        self.actualizar();
    }

    fn actualizar(&mut self) {
        self.spr = [Spr::NADA; 12];
        if self.estado == 0 {
            self.rampa.empezar(0.1, 0.0, 1.0);
            self.latido.empezar(1.5, 1.0, 0.0);
            self.reloj = 0;
            self.estado = 1;
        }
        match self.estado {
            1 => self.estado += self.rampa.avanzar() as i32,
            2 => {
                if self.latido.avanzar() {
                    self.latido.empezar(1.5, 1.0, 0.0);
                }
                self.reloj += 1;
            }
            3 => {
                self.rampa.empezar(0.3, 1.0, 0.0);
                self.estado = if self.rampa.avanzar() { 9 } else { 4 };
            }
            5 | 6 => {
                if self.estado == 5 {
                    self.latido.empezar(0.8, 1.0, 0.0);
                    self.estado = 6;
                }
                if self.latido.avanzar() {
                    self.rampa.empezar(0.5, 1.0, 0.0);
                    self.estado = 7;
                }
            }
            4 | 7 => {
                if self.rampa.avanzar() {
                    self.estado = 9;
                }
            }
            _ => {
                self.estado = -1;
                return;
            }
        }
        let alfa = (self.rampa.valor * 128.0) as u8;
        let mut x = 0;
        for (i, k) in self.iconos[..self.n].iter().enumerate() {
            let f = match k.modo {
                1 => 1,
                2 => self.reloj / 3 % 2,
                _ => 0,
            };
            let mut icono = Spr::nuevo(k.tex, f * 32, 0, k.ancho, 32);
            let mut mano = Spr::nuevo(T_MANO, 0, 0, 32, 32).mover(0, -22);
            mano.alfa = if k.modo == 1 { alfa } else { 0 };
            if self.estado == 6 {
                let s = (1.0 - self.latido.valor) * 1.5 + 1.0;
                let a = (self.latido.valor * 128.0) as u8;
                let (mut copia, mut copia_mano) = (icono.escalar(s).mover(x, 0), mano.escalar(s).mover(x, 0));
                copia.alfa = a;
                copia_mano.alfa = if k.modo == 1 { a } else { 0 };
                self.spr[i * 4 + 2] = copia;
                self.spr[i * 4 + 3] = copia_mano;
            }
            icono.alfa = alfa;
            self.spr[i * 4] = icono.mover(x, 0);
            self.spr[i * 4 + 1] = mano.mover(x, 0);
            x += k.ancho;
        }
    }

    /// HudPrompt_DrawCommand, fuera del bucle de pasos.
    pub unsafe fn dibujar(&self, tex: &Paquete, st: &mut Stats) {
        if !self.visible() {
            return;
        }
        unsafe {
            preparar();
            for s in &self.spr {
                pintar(tex, s, NODO, false, st);
            }
            psp::sys::sceGuDisable(psp::sys::GuState::Texture2D);
        }
    }
}
