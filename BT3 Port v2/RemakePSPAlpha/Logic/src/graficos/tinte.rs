//! Oscurecimiento del escenario durante las técnicas: ranura 0 de StgTint (battle/stg_c.c).
//!
//! `BtlFx_UpdateStageFx` (battle/btl_char_fx_c.c:533) llama a `StgTint_Start(0, 0, 0.2)` cuando algún peleador
//! levanta el bit de efecto 0x12 y a `StgTint_Start(0, 1, 0.2)` cuando ya ninguno lo tiene. La ranura 0 va del color
//! 0 (negro, alfa 0) al 1 (negro, alfa 100 de 128) salvo que el escenario traiga su sección de tinte
//! (`BtlStage_GetList80`, no exportada en el port). `Ramp_Start` (sys/ramp.c) es lineal y dura segundos × 30 pasos
//! (6 actualizaciones de 30 Hz); al darse la vuelta a medio camino vuelve a empezar desde el color actual con la
//! duración entera. `StgTint_Update` no avanza la ranura 0 con la batalla en pausa. `StgTint_DrawBack`
//! (StgFx_DrawPre, battle/battle.c:252) pinta el rectángulo tras el escenario y antes de los peleadores
//! (`GfxPost_DrawTintRect`, sys/gfxm_b.c:261: mezcla normal con el alfa / 128, sin escribir profundidad).

/// Pasos de 30 Hz de la rampa (0.2 s × 30).
const PASOS: u32 = 6;
/// Alfa de la ranura 0 encendida, sobre 128 (GS).
const ALFA_GS: f32 = 100.0;

pub struct Tinte {
    desde: f32,
    hacia: f32,
    paso: u32,
}

impl Tinte {
    pub const fn nuevo() -> Self {
        Tinte { desde: 0.0, hacia: 0.0, paso: PASOS }
    }

    /// Valor de la rampa: 0 = sin tinte, 1 = color encendido.
    pub fn valor(&self) -> f32 {
        self.desde + (self.hacia - self.desde) * (self.paso as f32 / PASOS as f32)
    }

    /// Una actualización de 30 Hz con el bit 0x12 de este cuadro (`pedido`).
    pub fn paso(&mut self, pedido: bool, pausa: bool) {
        if pausa {
            return;
        }
        let hacia = if pedido { 1.0 } else { 0.0 };
        if hacia != self.hacia {
            // StgTint_Start: la rampa nueva sale del color actual
            self.desde = self.valor();
            self.hacia = hacia;
            self.paso = 0;
        }
        if self.paso < PASOS {
            self.paso += 1;
        }
    }

    /// Color ABGR del rectángulo (negro con el alfa de la rampa); 0 si no se ve.
    pub fn color(&self) -> u32 {
        let a = (self.valor() * ALFA_GS / 128.0 * 255.0 + 0.5) as u32;
        a.min(255) << 24
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_rampa_llega_en_seis_pasos_y_vuelve() {
        let mut t = Tinte::nuevo();
        assert_eq!(t.color(), 0);
        for _ in 0..3 {
            t.paso(true, false);
        }
        assert!((t.valor() - 0.5).abs() < 1e-4);
        for _ in 0..3 {
            t.paso(true, false);
        }
        assert_eq!(t.valor(), 1.0);
        // 100 / 128 × 255 = 199
        assert_eq!(t.color(), 0xC700_0000);
        for _ in 0..6 {
            t.paso(false, false);
        }
        assert_eq!(t.valor(), 0.0);
        assert_eq!(t.color(), 0);
    }

    #[test]
    fn al_darse_la_vuelta_empieza_desde_el_valor_actual_con_la_duracion_entera() {
        let mut t = Tinte::nuevo();
        for _ in 0..3 {
            t.paso(true, false);
        }
        t.paso(false, false);
        // de 0.5 a 0 en 6 pasos: 0.5 - 0.5 / 6
        assert!((t.valor() - (0.5 - 0.5 / 6.0)).abs() < 1e-4);
    }

    #[test]
    fn en_pausa_no_avanza() {
        let mut t = Tinte::nuevo();
        t.paso(true, true);
        t.paso(true, true);
        assert_eq!(t.valor(), 0.0);
    }
}
