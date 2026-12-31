//! El rótulo de la demostración de la pantalla de título y de las repeticiones: la parte HudCaption del HUD (src/battle/hud_a_c.c), con las
//! texturas originales (`assets/hud_rotulo_tex.bin`; Scripts/extraccion/export_psp_hud_rotulo.py): el logotipo arriba a la derecha y, solo
//! en la demostración, «Press START button» abajo, que late una vez por segundo.
//!
//! La demostración (modo de batalla 7) no enseña nada más del HUD; una repetición lo enseña en el modo 0 de los tres (Hud_Draw,
//! src/battle/hud_a.c). La pantalla, como en los demás avisos: 512 × 448 sin estirar; el logotipo, pegado a la derecha. Claude para mofazz.

use crate::Stats;
use crate::aviso_boton::{pintar, preparar, Ramp, Spr};
use crate::texpack::Paquete;

/// El centro del logotipo: 256 × 128 en (240, 19), más lo que la pantalla de la PSP es más ancha que 512 (480 / SX − 512).
const LOGO: (i32, i32) = (240 + 128 + 166, 19 + 64);
/// El del texto: 512 × 32 en (0, 386).
const TEXTO: (i32, i32) = (256, 386 + 16);

pub struct Rotulo {
    latido: Ramp,
}

impl Rotulo {
    pub const fn nuevo() -> Rotulo {
        Rotulo { latido: Ramp::CERO }
    }

    /// HudCaption_Update, a 30 Hz: también en pausa.
    pub fn paso(&mut self) {
        if self.latido.avanzar() {
            self.latido.empezar(1.0, 0.0, 1.0);
        }
    }

    fn alfa(&self) -> u8 {
        ((crate::batalla::sin(self.latido.valor * 3.14159265 * 2.0) + 1.0) * 0.5 * 64.0 + 64.0) as u8
    }

    /// HudCaption_Draw. `texto`: también «Press START button».
    pub unsafe fn dibujar(&self, tex: &Paquete, texto: bool, st: &mut Stats) {
        unsafe {
            preparar();
            if texto {
                let mut s = Spr::nuevo(1, 0, 0, 512, 32);
                s.alfa = self.alfa();
                pintar(tex, &s, TEXTO, true, st);
            }
            let mut s = Spr::nuevo(0, 0, 0, 256, 128);
            s.alfa = 0x80;
            pintar(tex, &s, LOGO, false, st);
        }
    }
}
