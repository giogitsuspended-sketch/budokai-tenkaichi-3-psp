//! El agua de los escenarios (BtlColl_UpdateGround, src/battle/btl_char_coll_b.c:1627): los flags 0x11 (hundido) y 0x12
//! (en la superficie) de un luchador. Hundido no cae ni salta (nada, con el held flag 0xE), va a las velocidades
//! impares de su parámetro (BtlMoveParam_GetSpeed, tipos 1, 3 y 5) y carga menos ki.
//!
//! Escrito por Claude (sesión de combate y sonido).
//! La salpicadura y la estela, en efectos/agua_fx.rs. No portado: las burbujas (EftBubble).

use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// StgEnv.waterY de los escenarios con agua (flag 2 de StgEnv, archivo 0x171 + escenario), en las unidades del juego y
/// con la y hacia abajo.
pub fn nivel_juego(esc: u32) -> Option<f32> {
    match esc {
        2 | 11 | 14 => Some(30.0),
        10 | 33 => Some(200.0),
        12 => Some(3.0),
        22 => Some(210.0),
        _ => None,
    }
}

/// Lo mismo en el mundo del port (m, y hacia arriba).
pub fn nivel(esc: u32) -> Option<f32> {
    nivel_juego(esc).map(|y| y * -0.1)
}

static EN_USO: AtomicU32 = AtomicU32::new(u32::MAX);

/// El escenario puesto (None: sin escenario), como `colision::cargar`.
pub fn poner(esc: Option<u32>) {
    EN_USO.store(esc.unwrap_or(u32::MAX), Relaxed);
}

/// Su número (BtlStage_GetId).
pub fn escenario() -> u32 {
    EN_USO.load(Relaxed)
}

/// BtlStage_GetWaterLevel del escenario puesto.
pub fn del_escenario() -> Option<f32> {
    #[cfg(test)]
    if !crate::colision::MIA.get() {
        return None;
    }
    nivel(EN_USO.load(Relaxed))
}

/// Un luchador y el agua.
#[derive(Clone, Copy, Default, Debug)]
pub struct Agua {
    /// Flag 0x11.
    pub hundido: bool,
    /// Flag 0x12.
    pub superficie: bool,
}

impl Agua {
    /// Una actualización con el agua a `nivel`, con sus pies en `y`, el `suelo` que tiene debajo, su `altura` y su velocidad vertical `vy`.
    /// Devuelve si se acaba de hundir (su velocidad vertical se queda en la mitad).
    pub fn mirar(&mut self, nivel: Option<f32>, y: f32, suelo: f32, altura: f32, vy: f32) -> bool {
        let antes = self.hundido;
        (self.hundido, self.superficie) = match nivel.filter(|n| *n > suelo) {
            Some(n) => (n > y + altura * 0.5, n < y + altura && n > y + vy * 0.6),
            None => (false, false),
        };
        self.hundido && !antes
    }

    /// El tipo de velocidad `t` (0, 2 o 4), o el siguiente dentro del agua.
    pub fn tipo(&self, t: usize) -> usize {
        t + self.hundido as usize
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn hundido_y_en_la_superficie() {
        let (mut a, n) = (Agua::default(), nivel(2));
        assert_eq!(n, Some(-3.0));
        assert!(!a.mirar(n, 0.0, -8.0, 1.8, 0.0) && !a.hundido && !a.superficie); // por encima
        assert!(!a.mirar(n, -3.5, -8.0, 1.8, 0.0) && !a.hundido && a.superficie); // con el agua por las rodillas
        assert!(a.mirar(n, -4.2, -8.0, 1.8, 0.0) && a.hundido && a.superficie); // se hunde
        assert!(!a.mirar(n, -7.0, -8.0, 1.8, 0.0) && a.hundido && !a.superficie);
        assert_eq!((a.tipo(0), a.tipo(4)), (1, 5));
        assert!(!a.mirar(n, -3.5, -2.9, 1.8, 0.0) && !a.hundido); // en la orilla no hay agua debajo
    }
}
