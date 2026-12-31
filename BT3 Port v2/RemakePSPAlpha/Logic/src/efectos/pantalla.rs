//! Efectos de pantalla de la batalla: el destello blanco de las técnicas (EftFlash, src/battle/eft_q.c:965-1250) y la
//! fuerza del desenfoque radial (StgBlur: BtlFx_UpdateScreenFilter, btl_char_fx.c:714, y EftShotTech_UpdateBlur,
//! eft_j.c). Lógica pura a 30 Hz; el desenfoque se dibuja en graficos/desenfoque_ge.rs y el destello en main.rs, sobre
//! todo lo demás y bajo el HUD.

/// Destello: sube `entra` pasos hasta tapar la pantalla de blanco y baja en `sale`.
#[derive(Clone, Copy)]
pub struct Destello {
    entra: f32,
    sale: f32,
    t: f32,
    activo: bool,
}

impl Destello {
    pub const fn nuevo() -> Destello {
        Destello { entra: 0.0, sale: 0.0, t: 0.0, activo: false }
    }
    /// EftFlash_Create; la lista es de uno: con uno en marcha no sale otro. Tiempos en segundos.
    pub fn empezar(&mut self, entra: f32, sale: f32) {
        if !self.activo {
            *self = Destello { entra: entra * 30.0, sale: sale * 30.0, t: 0.0, activo: true };
        }
    }
    pub fn paso(&mut self) {
        if self.activo {
            self.t += 1.0;
            self.activo = self.t < self.entra + self.sale;
        }
    }
    /// Opacidad, 0..1.
    pub fn valor(&self) -> f32 {
        if !self.activo {
            0.0
        } else if self.t < self.entra {
            self.t / self.entra
        } else {
            1.0 - (self.t - self.entra) / self.sale
        }
    }
    /// Color ABGR del rectángulo; 0 si no se ve.
    pub fn color(&self) -> u32 {
        let a = (self.valor() * 255.0 + 0.5) as u32;
        if a == 0 { 0 } else { a.min(255) << 24 | 0xff_ffff }
    }
}

/// Desenfoque radial: `valor` 0..1 y la dirección del mundo (juego) que queda nítida.
#[derive(Clone, Copy)]
pub struct Desenfoque {
    filtro: f32,
    rush: f32,
    rush_activo: bool,
    dir: [f32; 3],
    dir_rush: [f32; 3],
}

impl Desenfoque {
    pub const fn nuevo() -> Desenfoque {
        Desenfoque { filtro: 0.0, rush: 0.0, rush_activo: false, dir: [0.0, 0.0, 1.0], dir_rush: [0.0, 0.0, 1.0] }
    }
    /// BtlFx_UpdateScreenFilter: `pide` = petición 9 (dash), con la dirección en la que se mueve el luchador.
    /// `(_, true)` = petición 0xA (el siguiente de un equipo que entra volando): de golpe.
    pub fn filtro(&mut self, pide: Option<([f32; 3], bool)>) {
        self.filtro = match pide {
            Some((_, true)) => 1.0,
            Some(_) => self.filtro + 1.0 / 6.0,
            None => self.filtro - 1.0 / 3.0,
        }.clamp(0.0, 1.0);
        if let Some((dir, _)) = pide {
            self.dir = dir;
        }
    }
    /// EftShotTech_UpdateBlur: entre los eventos 0x10 y 0x20 de la víctima. `en_rush` falso lo quita.
    pub fn rush(&mut self, en_rush: bool, victima: u32, dir: [f32; 3]) {
        if victima & 0x10 != 0 {
            self.rush_activo = true;
            self.dir_rush = dir;
        }
        if victima & 0x20 != 0 || !en_rush {
            (self.rush_activo, self.rush) = (false, 0.0);
        }
        if self.rush_activo {
            self.rush = (self.rush + 0.1).min(1.0);
        }
    }
    pub fn valor(&self) -> (f32, [f32; 3]) {
        if self.rush > 0.0 { (self.rush, self.dir_rush) } else { (self.filtro, self.dir) }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_destello_tapa_la_pantalla_a_medio_segundo_y_dura_segundo_y_medio() {
        let mut d = Destello::nuevo();
        assert_eq!(d.color(), 0);
        d.empezar(0.5, 1.0);
        let v: std::vec::Vec<f32> = (0..50).map(|_| { d.paso(); d.valor() }).collect();
        assert_eq!(v[14], 1.0);
        assert!(v[13] < 1.0 && v[15] < 1.0 && v[0] > 0.0);
        assert!(v[43] > 0.0 && v[44] == 0.0 && v[49] == 0.0);
    }

    #[test]
    fn el_desenfoque_sube_en_seis_pasos_y_baja_en_tres() {
        let mut b = Desenfoque::nuevo();
        for _ in 0..6 {
            b.filtro(Some(([1.0, 0.0, 0.0], false)));
        }
        assert!(b.valor().0 > 0.999 && b.valor().1 == [1.0, 0.0, 0.0]);
        for _ in 0..3 {
            b.filtro(None);
        }
        assert!(b.valor().0 < 1e-5);
        b.rush(true, 0x10, [0.0, 0.0, -1.0]);
        for _ in 0..10 {
            b.rush(true, 0, [0.0; 3]);
        }
        assert_eq!(b.valor(), (1.0, [0.0, 0.0, -1.0]));
        b.rush(true, 0x20, [0.0; 3]);
        assert_eq!(b.valor().0 as i32, 0);
    }
}
