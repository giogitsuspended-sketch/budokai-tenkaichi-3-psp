//! El ring del Torneo (escenarios 4 y 27, BtlChar_IsStage4Or27): fuera de él, el que puede moverse se queda flotando a
//! un metro del suelo (BtlMove_ClampToStage, flag 0x17) y el que no, si toca el suelo de fuera o la pared de las gradas,
//! pierde (BtlColl_UpdateGround, flag 7: Ring Out).
//!
//! Escrito por Claude (sesión de combate y sonido).

use core::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// Límite de fuera del ring: y = −10 del juego, 1 m (el ring está a 1.20).
pub const BORDE: f32 = 1.0;
/// Flags de los polígonos: el ring (0x80) y la pared alta (0x40), que no eliminan.
pub const RING: u32 = 0x80;
const SIN_CAIDA: u32 = 0xC0;

static EN_USO: AtomicBool = AtomicBool::new(false);

/// El escenario puesto (None: sin colisiones), como `agua::poner`.
pub fn poner(esc: Option<u32>) {
    EN_USO.store(matches!(esc, Some(4 | 27)), Relaxed);
}

/// BtlChar_IsStage4Or27.
pub fn en_uso() -> bool {
    #[cfg(test)]
    if !crate::colision::MIA.get() {
        return false;
    }
    EN_USO.load(Relaxed)
}

/// Un luchador en el Torneo.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Ring {
    /// Flag 0x17: sujeto al límite de fuera del ring.
    pub borde: bool,
    /// Flag 7: cayó fuera. No se baja en todo el combate.
    pub fuera: bool,
}

impl Ring {
    /// BtlMove_ClampToStage, al acabar una actualización: la altura en la que se queda, si lo sujeta. `libre`:
    /// BtlChar_IsFree; `suelto`: flag 0x2A (saliendo volando o paralizado).
    pub fn sujetar(&mut self, y: f32, suelo: f32, libre: bool, suelto: bool) -> Option<f32> {
        let sujeto = en_uso() && libre && !suelto && !self.fuera && y < BORDE;
        self.borde = sujeto && suelo <= BORDE;
        sujeto.then_some(BORDE)
    }

    /// BtlColl_UpdateGround: `piso` son los flags del suelo si ha aterrizado en él, y `pared` los de lo último que
    /// empujó la esfera del cuerpo.
    pub fn mirar(&mut self, piso: Option<u32>, pared: Option<u32>) {
        if en_uso() && [piso, pared].into_iter().flatten().any(|f| f & SIN_CAIDA == 0) {
            self.fuera = true;
        }
    }
}

/// Lo que duran y corren el retroceso 0xD4 y el salir volando en el Torneo: más cuanta menos vida queda (`vida` 0..1).
pub fn tiempo(t: i32, vida: f32) -> i32 {
    if en_uso() { (t as f32 * (1.0 - vida)) as i32 } else { t }
}
