//! Destello de color del peleador (BtlObjFlash, src/battle/bobj_a.c:1431): el brillo blanco de la carga de un golpe
//! cargado y el destello amarillo de quien recibe un golpe.
//!
//! BtlObjFlash_Start(obj, kind) pone 0.2 s y un color (0 amarillo 255,255,0 fuerza 32; 1 blanco 255,255,255 fuerza 32;
//! 2 blanco fuerte, fuerza 96); BtlObjFlash_Step resta 1/30 por actualización; BtlObjFlash_GetColor da la fuerza
//! `tiempo / 0.2 · fuerza / 128`. Lo piden los bits de efecto del peleador (btl_char_fx.c:1201-1238): 0x1D una vez
//! (kind 0: BtlHit_ApplyHit con el registro +0x23 distinto de 0 levanta 0x1D en el defensor, btl_char_hit.c:1266),
//! 0x1E (kind 1) y 0x1F (kind 2) cada 4 actualizaciones mientras siguen levantados (BtlAct_SmashChargeHandler levanta
//! 0x1E en cada actualización con la carga completa, btl_act_a.c:705).
//!
//! Dibujo (ObjDraw, sys/gfxm_d_c.c:470): un sprite con ALPHA 0x68 (Cs · FIX + Cd, FIX = fuerza · 128, tope 0x80) sobre
//! la paleta del modelo, sin tocar el alfa (FBMSK 0xFF000000): cada color de la paleta + color · FIX / 128. En el GE de
//! la PSP lo suma efectos/tinte_cuerpo.rs a una copia de la paleta de cada textura (`modelo::TINTE`), junto al rojo del
//! Kaioken.

/// Estado del destello de un peleador; avanza con las actualizaciones de 30 Hz.
#[derive(Clone, Copy)]
pub struct Destello {
    tiempo: f32,
    color: [f32; 4],
    /// chr->trigger1E / trigger1F: cuenta 0..3 mientras el bit sigue levantado.
    pulso_1e: u8,
    pulso_1f: u8,
}

/// Bits de efecto de una actualización que piden un destello.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Peticion {
    /// 0x1D: amarillo, una vez.
    pub amarillo: bool,
    /// 0x1E: blanco, cada 4 actualizaciones.
    pub blanco: bool,
    /// 0x1F: blanco fuerte, cada 4 actualizaciones.
    pub fuerte: bool,
}

impl Destello {
    pub const fn nuevo() -> Self {
        Destello { tiempo: 0.0, color: [0.0; 4], pulso_1e: 0, pulso_1f: 0 }
    }

    /// BtlObjFlash_Start.
    pub fn empezar(&mut self, kind: u8) {
        self.tiempo = 0.2;
        self.color = match kind {
            1 => [255.0, 255.0, 255.0, 32.0],
            2 => [255.0, 255.0, 255.0, 96.0],
            _ => [255.0, 255.0, 0.0, 32.0],
        };
    }

    /// Una actualización de 30 Hz: BtlFx_TriggerObjReq1D / 1E / 1F con los bits de la actualización y BtlObjFlash_Step.
    pub fn paso(&mut self, q: Peticion) {
        if q.amarillo {
            self.empezar(0);
        }
        if q.blanco {
            if self.pulso_1e == 0 {
                self.empezar(1);
            }
            self.pulso_1e = (self.pulso_1e + 1) % 4;
        } else {
            self.pulso_1e = 0;
        }
        if q.fuerte {
            if self.pulso_1f == 0 {
                self.empezar(2);
            }
            self.pulso_1f = (self.pulso_1f + 1) % 4;
        } else {
            self.pulso_1f = 0;
        }
        self.tiempo = (self.tiempo - 1.0 / 30.0).max(0.0);
    }

    /// Lo que se suma a cada color de la paleta (R, G, B); None sin destello.
    pub fn suma(&self) -> Option<[i32; 3]> {
        // BtlObjFlash_GetColor da 0 con el tiempo a 0, aunque la fuerza se calcule igual
        if self.tiempo <= 0.0 {
            return None;
        }
        let a = ((self.tiempo / 0.2 * self.color[3] * (1.0 / 128.0)) * 128.0) as i32;
        if a <= 0 {
            return None;
        }
        let a = a.min(0x80) as f32;
        Some(core::array::from_fn(|k| ((self.color[k] * a / 128.0) as i32).min(255)))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_blanco_late_cada_cuatro_actualizaciones() {
        let mut d = Destello::nuevo();
        let q = Peticion { blanco: true, ..Default::default() };
        d.paso(q);
        // 0.2 − 1/30 de 0.2 · 32 → 26 de 128: 255 · 26 / 128
        assert_eq!(d.suma(), Some([51; 3]));
        for _ in 0..3 {
            d.paso(q);
        }
        let antes = d.suma().unwrap()[0];
        d.paso(q); // quinta: vuelve a empezar
        assert!(d.suma().unwrap()[0] > antes);
    }

    #[test]
    fn el_amarillo_se_apaga_en_seis_actualizaciones() {
        let mut d = Destello::nuevo();
        d.paso(Peticion { amarillo: true, ..Default::default() });
        assert_eq!(d.suma().map(|c| c[2]), Some(0)); // sin azul
        for _ in 0..4 {
            d.paso(Peticion::default());
            assert!(d.suma().is_some());
        }
        d.paso(Peticion::default());
        assert_eq!(d.suma(), None);
    }

    #[test]
    fn el_fuerte_suma_mas() {
        let mut a = Destello::nuevo();
        let mut b = Destello::nuevo();
        a.paso(Peticion { blanco: true, ..Default::default() });
        b.paso(Peticion { fuerte: true, ..Default::default() });
        assert!(b.suma().unwrap()[0] > a.suma().unwrap()[0]);
    }
}
