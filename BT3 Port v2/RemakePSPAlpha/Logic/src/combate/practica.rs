//! El entrenamiento: los modos de batalla 5 (la práctica de una lección) y 6 (el libre). Son peleas contra la consola en las que nadie muere
//! y las barras se llenan solas. Lo que cambia está repartido por el juego con `Battle_GetMode() == 5 || Battle_GetMode() == 6`; aquí,
//! los números y en qué modo se está.

use core::sync::atomic::{AtomicU8, Ordering::Relaxed};

/// Lo que se suma en cada actualización de 30 Hz (BtlAct_UpdateGauges, btl_char_action.c:874, 896 y 921), además de lo de siempre.
pub const KI: f32 = 1000.0;
pub const BLAST: i32 = 0xD05;
/// Con el flag 0x95 bajado: ni en las reacciones a un golpe ni agarrado.
pub const VIDA: i32 = 200;

static MODO: AtomicU8 = AtomicU8::new(0);

/// `m`: 5, 6 o, en cualquier otra pelea, 0.
pub fn poner(m: u8) {
    MODO.store(if matches!(m, 5 | 6) { m } else { 0 }, Relaxed);
}

pub fn activa() -> bool {
    MODO.load(Relaxed) != 0
}

/// La acción de una lección que se ve en la pelea (BtlCtrl_TestProgressFrameBit, btl_tech_a.c:296: el bit `leccion` de los que levanta
/// BtlChar_RaiseEvents). Las demás lecciones no enseñan ningún aviso, tampoco en el juego.
#[derive(Clone, Copy, Default)]
pub struct Hecho {
    /// El ataque que acaba de dar (BtlAtk_GetId con el flag 0x5B).
    pub golpe: Option<usize>,
    /// Y si iba en un combo (+0xD70 en los cargados, +0xD68 en los agarres).
    pub en_combo: bool,
    /// Flag 0x84: el golpe cargado perfecto.
    pub perfecto: bool,
    /// Flag 0xA4: una técnica rápida.
    pub rapida: bool,
    /// Flag 0xC1: gana el choque de rayos.
    pub rayos: bool,
    /// Acción 0x3F con los flags 0x74 a 0x76 (btl_act_e.c:488): el desvanecimiento que responde a un golpe.
    pub desvanece: bool,
}

pub fn cumple(leccion: u8, h: &Hecho) -> bool {
    let g = h.golpe.unwrap_or(usize::MAX);
    match leccion {
        5 => (0x3E..=0x46).contains(&g),
        15 => h.desvanece,
        19 => g == 0x53,
        20 => (0x3E..=0x46).contains(&g) && h.en_combo,
        23 => h.rayos,
        24 => h.rapida,
        25 => (0x75..=0x78).contains(&g),
        26 => h.perfecto,
        _ => false,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cada_leccion_mira_lo_suyo() {
        let cargado = Hecho { golpe: Some(0x40), ..Hecho::default() };
        assert!(cumple(5, &cargado) && !cumple(20, &cargado) && !cumple(19, &cargado));
        assert!(cumple(20, &Hecho { en_combo: true, ..cargado }));
        assert!(cumple(19, &Hecho { golpe: Some(0x53), ..Hecho::default() }));
        assert!(cumple(25, &Hecho { golpe: Some(0x78), ..Hecho::default() }) && !cumple(25, &Hecho { golpe: Some(0x79), ..Hecho::default() }));
        assert!((0..38).all(|n| !cumple(n, &Hecho::default())));
    }
}
