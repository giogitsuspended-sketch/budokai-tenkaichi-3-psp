//! Brillo del sol (glare) del escenario (Errores actuales/1.png: "el bloom brilla más o menos según hacia dónde mira la
//! cámara respecto al sol").
//!
//! En el juego (sys/gfxm_a.c, StgGlare_*; lo llama StgFx_DrawPre en battle/stg_c.c, después del escenario y antes de
//! los peleadores, battle/battle.c Battle_Draw): el cuadro se reduce a una página pequeña con el peso del alfa de una
//! CLUT de profundidad (StgGlare_BuildClut: `alpha` del escenario, 0x80 para el byte de profundidad 0xFF), se
//! difumina (GfxPost_DrawGlow: 512 -> 256 -> 128 -> 64, 10 pasadas de difuminado) y se suma al cuadro teñido con el
//! nivel (`level` en R, G y B, 0x80 = 1; ALPHA 0x68 con FIX 0x80: cuadro + brillo). StgGlare_Update mueve el nivel cada
//! cuadro: sube `step` mientras el punto de la luz (BtlStage_GetLightVecA) cae dentro de la pantalla hasta `max`, desde
//! ahí baja `step` hasta `hold` mientras siga dentro, y fuera de la pantalla baja 1 por cuadro hasta `min`.
//!
//! Este archivo: los datos de e00 y la lógica del nivel y de la prueba "el sol está en pantalla" (sin el GE, con
//! pruebas). La pasada del GE está en `glare_ge.rs`.

/// Parámetros del brillo del escenario 0 (PZS3US1.AFS id 0x171, StgDataA +0x48 / +0x4C, StgGlareParam): flags 3
/// (activo y con seguimiento de la luz), step 3, max 120, hold 65, min 10, alpha 90.
pub const PASO: i32 = 3;
pub const MAX: i32 = 120;
pub const MANTIENE: i32 = 65;
pub const MIN: i32 = 10;
/// Alfa de la CLUT de profundidad (peso del cuadro en el brillo, 0x80 = 1).
pub const ALFA: u8 = 90;

/// Punto de la luz del escenario 0 (StgDataA +0x1C, primer vector de la entrada, BtlStage_GetLightVecA), en metros del
/// port (unidades del juego × 0.1). El archivo ya tiene y y z cambiadas de signo, como `sombra_suelo::LUZ_E00`.
pub const SOL_E00: [f32; 3] = [-288.306_9, 94.828_5, -957.739_3];

/// tan(55° / 2): la perspectiva de batalla de main.rs (`sceGumPerspective(55.0, 16 / 9, ..)`).
pub const TAN_27_5: f32 = 0.520_567_6;

/// Estado de StgGlare (nivel y fase).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glare {
    /// Nivel del brillo (0x80 = cuadro × 1).
    pub nivel: i32,
    /// 0 fuera de pantalla, 1 subiendo, 2 ya llegó a `MAX` (baja hasta `MANTIENE`).
    estado: u8,
}

impl Glare {
    /// StgGlare_Init + StgGlare_Reset (el brillo empieza apagado al iniciarse: nivel = step).
    pub const fn nuevo() -> Self {
        Glare { nivel: PASO, estado: 0 }
    }

    /// Un cuadro de StgGlare_Update (rama con seguimiento de la luz) con `visible` = el punto de la luz en pantalla.
    pub fn paso(&mut self, visible: bool) {
        if visible {
            if self.estado < 2 {
                self.estado = 1;
                self.nivel += PASO;
                if self.nivel > MAX {
                    self.nivel = MAX;
                    self.estado = 2;
                }
            } else {
                self.nivel -= PASO;
                if self.nivel < MANTIENE {
                    self.nivel = MANTIENE;
                }
            }
        } else {
            self.nivel -= 1;
            self.estado = 0;
            if self.nivel < MIN {
                self.nivel = MIN;
            }
        }
    }
}

/// ¿El punto `p` (mundo) cae delante de la cámara y dentro de la pantalla? `vista` por columnas (x, y, z, w), como
/// `ScePspFMatrix4`; `tan_mitad` = tan(fovy / 2) y `aspecto` los de `sceGumPerspective` del cuadro. Es la prueba de
/// StgGlare_Update (Mtx_ProjectInt: z > 0 y X / Y dentro del recorte de la vista).
pub fn en_pantalla(vista: &[[f32; 4]; 4], p: [f32; 3], tan_mitad: f32, aspecto: f32) -> bool {
    let v = |i: usize| vista[0][i] * p[0] + vista[1][i] * p[1] + vista[2][i] * p[2] + vista[3][i];
    let (x, y, z) = (v(0), v(1), v(2));
    // la cámara mira hacia -z de la vista
    if z >= 0.0 {
        return false;
    }
    let nx = x / -z / tan_mitad / aspecto;
    let ny = y / -z / tan_mitad;
    nx.abs() <= 1.0 && ny.abs() <= 1.0
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Vista de una cámara en el origen mirando hacia -z (identidad).
    const IDENT: [[f32; 4]; 4] = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

    #[test]
    fn el_nivel_sube_hasta_max_y_baja_a_mantiene() {
        let mut g = Glare::nuevo();
        assert_eq!(g.nivel, 3);
        g.paso(true);
        assert_eq!(g.nivel, 6);
        for _ in 0..100 {
            g.paso(true);
        }
        // llegó a 120 y luego bajó de 3 en 3 hasta 65
        assert_eq!(g.nivel, MANTIENE);
        let mut h = Glare::nuevo();
        let mut pico = 0;
        for _ in 0..60 {
            h.paso(true);
            pico = pico.max(h.nivel);
        }
        assert_eq!(pico, MAX);
    }

    #[test]
    fn fuera_de_pantalla_baja_de_uno_en_uno_hasta_min_y_vuelve_a_subir() {
        let mut g = Glare::nuevo();
        for _ in 0..100 {
            g.paso(true);
        }
        g.paso(false);
        assert_eq!(g.nivel, MANTIENE - 1);
        for _ in 0..200 {
            g.paso(false);
        }
        assert_eq!(g.nivel, MIN);
        // al volver a verse sube otra vez hasta MAX (el estado se reinició)
        g.paso(true);
        assert_eq!(g.nivel, MIN + PASO);
    }

    #[test]
    fn el_sol_delante_esta_en_pantalla_y_detras_no() {
        assert!(en_pantalla(&IDENT, [0.0, 0.0, -100.0], TAN_27_5, 16.0 / 9.0));
        assert!(!en_pantalla(&IDENT, [0.0, 0.0, 100.0], TAN_27_5, 16.0 / 9.0));
        // fuera del ángulo vertical (55°: tan 27.5° = 0.52) pero dentro del horizontal
        assert!(!en_pantalla(&IDENT, [0.0, 60.0, -100.0], TAN_27_5, 16.0 / 9.0));
        assert!(en_pantalla(&IDENT, [80.0, 0.0, -100.0], TAN_27_5, 16.0 / 9.0));
        assert!(!en_pantalla(&IDENT, [100.0, 0.0, -100.0], TAN_27_5, 16.0 / 9.0));
    }

    #[test]
    fn la_vista_traslada_el_sol() {
        // cámara en (0, 0, 10) mirando a -z: el sol en (0, 0, 5) queda delante; con la cámara en (0, 0, 0) detrás
        let mut v = IDENT;
        v[3][2] = -10.0;
        assert!(en_pantalla(&v, [0.0, 0.0, 5.0], TAN_27_5, 16.0 / 9.0));
        assert!(!en_pantalla(&IDENT, [0.0, 0.0, 5.0], TAN_27_5, 16.0 / 9.0));
    }
}
