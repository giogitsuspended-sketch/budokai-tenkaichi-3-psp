//! El reloj del combate: la parte HudTimer del HUD (src/battle/hud_e_c.c), en (256, 37) de la pantalla de 512 × 448, con el
//! marco y las cifras de la hoja 0 (`assets/hud_tex.bin`). Sin límite de tiempo enseña el infinito, como el juego; por
//! debajo de 10 segundos cambia de color y por debajo de 4, además, late a cada segundo.
//!
//! En Survival y los circuitos de Disc Fusion enseña los rivales que van cayendo (HudTimer_SetCount), con su marco y su letrero.
//! En Dragon History, la bola de dragón encontrada en la pelea (HudTimer_ShowMark).
//!
//! Sin portar: la entrada y salida por arriba (HudTimer_SlideOut).

use crate::Stats;
use crate::aviso_boton::{Ramp, Spr, pintar, preparar};
use crate::texpack::Paquete;

const NODO: (i32, i32) = (256, 37);
/// Entradas de la hoja: las cifras (sus otras dos paletas, detrás) y el marco.
const T_CIFRAS: usize = 0;
const T_MARCO: usize = 3;
const T_LETRERO: usize = 4;
const T_BOLA: usize = 5;

pub struct RelojHud {
    antes: i32,
    latido: Ramp,
    /// El marco; de derecha a izquierda, las tres cifras; el letrero de la cuenta y la bola (alfa 0: ocultos).
    spr: [Spr; 6],
    /// HudTimer_ShowMark: se ha encontrado la bola de dragón.
    pub bola: bool,
}

/// La celda de 32 × 32 de la cifra `d`, cuatro por fila, con su esquina de abajo a la izquierda en `x`.
fn celda(d: i32, x: i32) -> Spr {
    Spr::nuevo(T_CIFRAS, d % 4 * 32, d / 4 * 32, 32, 32).mover(16 + x, -16)
}

impl RelojHud {
    pub const fn nuevo() -> RelojHud {
        RelojHud { antes: 0, latido: Ramp::CERO, spr: [Spr::NADA; 6], bola: false }
    }

    /// HudTimer_SetTime y HudTimer_UpdateDigits: una actualización de 30 Hz, con los segundos que quedan (-1: sin límite).
    pub fn paso(&mut self, valor: i32) {
        self.poner(valor, true);
    }

    /// HudTimer_SetCount: los rivales que han caído.
    pub fn contar(&mut self, caidos: i32) {
        self.antes = caidos;
        self.poner(caidos, false);
    }

    fn poner(&mut self, valor: i32, tiempo: bool) {
        let antes = core::mem::replace(&mut self.antes, valor);
        self.spr = [Spr::NADA; 6];
        if self.bola {
            self.spr[5] = visible(Spr::nuevo(T_BOLA, 0, 0, 32, 32)).mover(0, 16);
        }
        if tiempo {
            self.spr[0] = visible(Spr::nuevo(T_MARCO, 0, 0, 64, 30)).mover(0, -7);
        } else {
            self.spr[0] = visible(Spr::nuevo(T_MARCO, 0, 32, 64, 32)).mover(0, -6);
            self.spr[4] = visible(Spr::nuevo(T_LETRERO, 0, 0, 64, 64)).mover(0, 26);
        }
        let mut x = 0;
        if valor < 0 {
            // las dos mitades del infinito: texeles (96, 64) y (64, 64)
            self.spr[1] = visible(celda(11, 1));
            self.spr[2] = visible(celda(10, -31));
        } else {
            let v = valor.min(999);
            if v >= 100 {
                self.spr[3] = visible(celda(v / 100, 0));
                x = 11;
            }
            if x != 0 || v % 100 / 10 != 0 {
                self.spr[2] = visible(celda(v % 100 / 10, x));
                x += 11;
            }
            self.spr[1] = visible(celda(v % 10, x));
            let w = -(x + 32) / 2;
            for s in &mut self.spr[1..4] {
                *s = s.mover(w, 0);
            }
            if v < 4 && tiempo {
                if valor != antes {
                    self.latido.empezar(0.5, 1.0, 0.0);
                }
                let k = self.latido.valor + 1.0;
                for s in &mut self.spr[1..4] {
                    *s = s.mover(0, 16).escalar(k).mover(0, -16).paleta(T_CIFRAS + 2);
                }
                self.latido.avanzar();
            } else if v < 10 && tiempo {
                for s in &mut self.spr[1..4] {
                    *s = s.paleta(T_CIFRAS + 1);
                }
            }
        }
        for s in &mut self.spr[1..4] {
            *s = s.mover(-2, 4);
        }
    }

    /// HudTimer_Draw. `dy`: lo que baja el HUD con los datos de depuración.
    pub unsafe fn dibujar(&self, tex: &Paquete, dy: f32, st: &mut Stats) {
        unsafe {
            preparar();
            let nodo = (NODO.0, NODO.1 + (dy * 448.0 / 272.0) as i32);
            for s in &self.spr {
                pintar(tex, s, nodo, true, st);
            }
            psp::sys::sceGuDisable(psp::sys::GuState::Texture2D);
        }
    }
}

fn visible(mut s: Spr) -> Spr {
    s.alfa = 0x80;
    s
}
