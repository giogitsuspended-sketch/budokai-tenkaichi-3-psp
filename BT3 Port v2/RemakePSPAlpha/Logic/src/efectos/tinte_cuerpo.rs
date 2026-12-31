//! Tinte del cuerpo del peleador: los destellos (amarillo al recibir un golpe, blanco con la carga completa) y el rojo
//! del Kaioken.
//!
//! Fuente: BtlObjFlash (graficos/destello.rs), que el juego suma a las paletas, y el fundido del Kaioken (±0.1 por cuadro
//! de 30 Hz hasta 1) que las lleva hacia (255, 68, 102) con 70 / 128.
//!
//! Lógica pura (la prueba el simulador); las paletas las tiñe graficos/modelo.rs al cargarlas.

use crate::destello::{Destello, Peticion};

const ROJO: [i32; 3] = [255, 68, 102];
const ROJO_ALFA: f32 = 70.0;

/// The colour the fast moves (request 4: Dragon Dash, circling dash, fast rise and fall, rush attacks) add to the palettes, by aura kind:
/// BtlObj_SetColorPreset (bobj_a.c:2395) and the flag 0x400000 of the palette pass (gfxm_d_c.c:443). First the table of the plain models, then the one
/// of those with the flag 0x1000000 (`SEGUNDA`). Always at 40 / 128.
const MOVIMIENTO: [[[i32; 3]; 11]; 2] = [
    [[63, 63, 255], [255, 63, 255], [142, 142, 25], [255, 63, 63], [63, 255, 63], [63, 100, 255], [255, 63, 63], [128, 63, 255], [142, 255, 25],
        [142, 255, 25], [142, 255, 25]],
    [[63, 63, 255], [255, 63, 255], [142, 142, 25], [255, 63, 63], [0, 171, 0], [63, 100, 255], [255, 63, 63], [128, 63, 255], [142, 142, 32],
        [142, 142, 32], [142, 142, 32]],
];
const MOVIMIENTO_ALFA: i32 = 40;
/// Characters whose model has the flag 0x1000000 (byte +0x0F of the model file; the same in all their costumes).
const SEGUNDA: [u8; 50] = [2, 4, 5, 6, 8, 9, 10, 12, 15, 16, 18, 19, 30, 32, 33, 35, 36, 37, 38, 40, 42, 43, 45, 47, 49, 50, 52, 53, 54, 72, 74, 76, 78, 81,
    95, 108, 119, 122, 128, 130, 132, 133, 136, 139, 142, 143, 145, 147, 151, 160];

/// What a fast move adds to the colours of the character `chara` with the aura `aura`.
pub fn movimiento(chara: u32, aura: i32) -> [i32; 3] {
    let tabla = SEGUNDA.iter().any(|&c| c as u32 == chara) as usize;
    MOVIMIENTO[tabla][aura.clamp(0, 10) as usize].map(|x| x * MOVIMIENTO_ALFA / 128)
}

/// Lo que hay que aplicar a cada color de una paleta RGBA 8888.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tinte {
    /// Suma del destello a cada color.
    suma: [i32; 3],
    /// Peso del rojo del Kaioken, de 0 a 128.
    rojo: i32,
}

impl Tinte {
    /// Color RGBA (R en el byte bajo); el alfa no cambia.
    pub fn aplicar(&self, c: u32) -> u32 {
        let mut r = c & 0xff00_0000;
        for k in 0..3 {
            let v = ((c >> (k * 8)) & 0xff) as i32;
            let v = v + ((ROJO[k] - v) * self.rojo) / 128;
            let v = (v + self.suma[k]).min(255);
            r |= (v as u32) << (k * 8);
        }
        r
    }
}

/// Estado de un peleador.
#[derive(Clone, Copy)]
pub struct Cuerpo {
    destello: Destello,
    /// Destellos pedidos desde el último paso de 30 Hz.
    pide: Peticion,
    kaioken: f32,
    /// The Kaioken is asked for (colour mode 2 of the object, flag 0x40000): while it is, the tint and the weight of the fast moves do not apply.
    rojo: bool,
}

impl Cuerpo {
    pub const fn nuevo() -> Cuerpo {
        Cuerpo { destello: Destello::nuevo(), pide: Peticion { amarillo: false, blanco: false, fuerte: false }, kaioken: 0.0, rojo: false }
    }

    /// Petición 0x1D: ha recibido un golpe.
    pub fn golpe(&mut self) {
        self.pide.amarillo = true;
    }

    /// Petición 0x1E: la carga del golpe está completa.
    pub fn brillo(&mut self) {
        self.pide.blanco = true;
    }

    /// Fuerza del Kaioken, 0..1.
    pub fn kaioken(&self) -> f32 {
        self.kaioken
    }

    /// Un paso de 30 Hz. `kaioken`: la técnica o la habilidad lo pide en este paso.
    pub fn paso(&mut self, kaioken: bool) {
        self.destello.paso(core::mem::take(&mut self.pide));
        self.rojo = kaioken;
        self.kaioken = (self.kaioken + if kaioken { 0.1 } else { -0.1 }).clamp(0.0, 1.0);
    }

    /// `mueve`: what the fast move under way adds (`movimiento`). BtlObj_SetColorMode: the Kaioken comes before it.
    pub fn tinte(&self, mueve: Option<[i32; 3]>) -> Option<Tinte> {
        let suma = match (self.destello.suma(), mueve.filter(|_| !self.rojo)) {
            (Some(a), Some(b)) => Some([a[0] + b[0], a[1] + b[1], a[2] + b[2]]),
            (a, b) => a.or(b),
        };
        let rojo = (self.kaioken * ROJO_ALFA) as i32;
        (suma.is_some() || rojo > 0).then_some(Tinte { suma: suma.unwrap_or([0; 3]), rojo })
    }
}

/// Weight of the whole body in the fighters' glow (graficos/brillo.rs; the alpha row of btl_obj.c:995 to 1006), None = the one of each texture: the
/// strength of the red with the Kaioken, and always the same in a fast move.
pub fn peso(cuerpo: &Cuerpo, mueve: bool) -> Option<u8> {
    if cuerpo.rojo { Some((cuerpo.kaioken * 128.0) as u8) } else { mueve.then_some(crate::brillo::RESPLANDOR) }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn destello_dura_seis_pasos() {
        let mut c = Cuerpo::nuevo();
        assert_eq!(c.tinte(None), None);
        c.golpe();
        c.paso(false);
        // amarillo: 255 * 26 / 128 en rojo y verde, nada en azul
        assert_eq!(c.tinte(None).unwrap().aplicar(0x80_00_00_00), 0x80_00_33_33);
        for _ in 0..4 {
            c.paso(false);
            assert!(c.tinte(None).is_some());
        }
        c.paso(false);
        assert_eq!(c.tinte(None), None);
    }

    #[test]
    fn brillo_de_la_carga_blanco_y_sobre_el_kaioken() {
        let mut c = Cuerpo::nuevo();
        c.brillo();
        c.paso(false);
        assert_eq!(c.tinte(None).unwrap().aplicar(0xff00_0000), 0xff33_3333);
        c.kaioken = 1.0;
        // primero el rojo y luego la suma
        assert_eq!(c.tinte(None).unwrap().aplicar(0xff00_0000), 0xff00_0000 | (55 + 51) << 16 | (37 + 51) << 8 | (139 + 51));
    }

    #[test]
    fn fast_moves_tint_the_body() {
        // Goku (aura 5): his orange turns pink, as in the PS2 recordings of the Dragon Dash
        assert_eq!(movimiento(0, 5), [19, 31, 79]);
        assert_eq!(movimiento(133, 4), [0, 53, 0]);
        assert_eq!(movimiento(0, 4), [19, 79, 19]);
        let mut c = Cuerpo::nuevo();
        assert_eq!(c.tinte(Some([19, 31, 79])).unwrap().aplicar(0xff_20_50_f0), 0xff_6f_6f_ff);
        assert_eq!(peso(&c, true), Some(65));
        assert_eq!(peso(&c, false), None);
        // the Kaioken comes first
        c.paso(true);
        assert_eq!(c.tinte(Some([19, 31, 79])), c.tinte(None));
        assert_eq!(peso(&c, true), Some(12));
    }

    #[test]
    fn kaioken_sube_y_baja() {
        let mut c = Cuerpo::nuevo();
        for _ in 0..20 {
            c.paso(true);
        }
        assert_eq!(c.kaioken(), 1.0);
        // negro hacia (255, 68, 102) con 70 / 128; el alfa se conserva
        assert_eq!(c.tinte(None).unwrap().aplicar(0xff00_0000), 0xff00_0000 | 55 << 16 | 37 << 8 | 139);
        for _ in 0..11 {
            c.paso(false);
        }
        assert_eq!(c.tinte(None), None);
    }
}
