//! Colocación de cada paso de la secuencia de un rush (etapa 2, `Docs/port/SECUENCIA_RUSH_DISENO.md` §11).
//!
//! En el juego, al empezar cada paso con nivel != 0 o `thr.unk50` (flag 0x800 de la técnica,
//! `btl_char_coll_b.c:210`), `BtlChar_RequestPlaceRelative` lee la tabla del atacante
//! (`BtlSuper_GetStagePlacement`, `btl_tech_b.c:1462`) y `BtlChar_PlaceRelative` (`btl_char_ctl_d.c:212`) la suma al
//! punto del escenario (`BtlStage_GetPlace`, `stg_a_b.c:849`): pos = punto caído al suelo + (x, y, z) sin girar,
//! rot.y = rumbo del punto hacia su target (`Stg_CalcYaw`) + rumbo° en radianes, envuelto.

use crate::batalla::{atan2, ang};

/// Colocación del port para un paso.
/// - `punto`, `target`: primer `StgPlace` del escenario tal cual de `escenarios_lugar.bin` (coordenadas del archivo:
///   ya con y, z cambiadas de signo respecto al juego, así que el port es × 0.1).
/// - `suelo_y`: altura del suelo del port bajo el punto (la sonda de `BtlStage_GetPlace`).
/// - `rec`: {x, y, z, rumbo°} de la tabla del personaje, en coordenadas del juego (port = (x, −y, −z) × 0.1).
///
/// Devuelve (posición, rumbo) del port. El port gira al revés que el juego (z invertida) y mira al lado contrario con
/// rumbo 0: rumbo del port = π − rumbo del juego (ps2_trazas t12/04, Wasteland: rumbo 64 con el atacante en
/// (-118, -160, -59); con −rumbo la secuencia salía girada media vuelta).
pub fn colocacion(punto: [f32; 3], target: [f32; 3], suelo_y: f32, rec: [f32; 4]) -> ([f32; 3], f32) {
    // Stg_CalcYaw(pos, target) en coordenadas del juego (z del juego = −z del archivo): atan2(d.x, d.z) − π con
    // d = pos − target, envuelto a (−π, π]
    let (dx, dz) = (punto[0] - target[0], -(punto[2] - target[2]));
    let yaw_juego = atan2(dx, dz) - core::f32::consts::PI + rec[3] * core::f32::consts::PI / 180.0;
    let pos = [(punto[0] + rec[0]) * 0.1, suelo_y - rec[1] * 0.1, punto[2] * 0.1 - rec[2] * 0.1];
    (pos, ang(core::f32::consts::PI - yaw_juego))
}

/// Tabla de un personaje (`c<pers>_lugar.bin`, "LUGR" v1): registros {x, y, z, rumbo°} por ranura 2..4, escenario y paso.
pub struct Tabla<'a> {
    bytes: &'a [u8],
    mascara: u32,
}

const CAB_LUGR: usize = 20;
const N_ESC: usize = 36;
/// Mayor valor creíble de un registro (unidades del juego o grados). Las tablas buenas no pasan de 160.
const MAX_REG: f32 = 10000.0;

impl<'a> Tabla<'a> {
    pub fn leer(bytes: &'a [u8]) -> Option<Tabla<'a>> {
        if bytes.len() < CAB_LUGR + 3 * N_ESC * 5 * 16 || &bytes[0..4] != b"LUGR" || u32le(bytes, 4) != 1
            || u32le(bytes, 8) != 3 || u32le(bytes, 12) != N_ESC as u32
        {
            return None;
        }
        Some(Tabla { bytes, mascara: u32le(bytes, 16) })
    }

    /// Registro de `ranura` (2..4), `escenario` (0..35) y `paso` (0..4); None si la ranura no tiene tabla.
    /// Las ranuras cuya técnica no es un rush llevan otros datos en ese sitio del archivo (el juego nunca los lee como
    /// tabla): un registro con valores imposibles también es None.
    pub fn registro(&self, ranura: usize, escenario: usize, paso: usize) -> Option<[f32; 4]> {
        if !(2..=4).contains(&ranura) || escenario >= N_ESC || paso >= 5 || self.mascara & (1 << (ranura - 2)) == 0 {
            return None;
        }
        let o = CAB_LUGR + ((ranura - 2) * N_ESC * 5 + escenario * 5 + paso) * 16;
        let r = [f32le(self.bytes, o), f32le(self.bytes, o + 4), f32le(self.bytes, o + 8), f32le(self.bytes, o + 12)];
        // así también se descarta NaN
        r.iter().all(|v| *v >= -MAX_REG && *v <= MAX_REG).then_some(r)
    }
}

/// Punto del escenario `escenario` de `escenarios_lugar.bin` ("ESLG" v1): (pos, target) del archivo; None sin él.
pub fn punto_escenario(bytes: &[u8], escenario: usize) -> Option<([f32; 3], [f32; 3])> {
    if bytes.len() < 20 + N_ESC * 24 || &bytes[0..4] != b"ESLG" || u32le(bytes, 4) != 1 || escenario >= N_ESC {
        return None;
    }
    let m = u32le(bytes, 12) as u64 | (u32le(bytes, 16) as u64) << 32;
    if m & (1 << escenario) == 0 {
        return None;
    }
    let o = 20 + escenario * 24;
    let f = |i: usize| f32le(bytes, o + i * 4);
    Some(([f(0), f(1), f(2)], [f(3), f(4), f(5)]))
}

/// Posiciones iniciales del combate en el escenario `escenario` de `escenarios_inicio.bin` ("ESIN" v1,
/// export_psp_inicio.py): (pos, target) de cada lado, en metros del port; None sin ellas.
pub fn inicio(bytes: &[u8], escenario: usize) -> Option<[([f32; 3], [f32; 3]); 2]> {
    if bytes.len() < 20 + N_ESC * 48 || &bytes[0..4] != b"ESIN" || u32le(bytes, 4) != 1 || escenario >= N_ESC {
        return None;
    }
    let m = u32le(bytes, 12) as u64 | (u32le(bytes, 16) as u64) << 32;
    if m & (1 << escenario) == 0 {
        return None;
    }
    let v = |lado: usize, i: usize| {
        let o = 20 + escenario * 48 + lado * 24 + i * 12;
        [f32le(bytes, o) * 0.1, f32le(bytes, o + 4) * 0.1, f32le(bytes, o + 8) * 0.1]
    };
    Some([(v(0, 0), v(0, 1)), (v(1, 0), v(1, 1))])
}

/// Rumbo del port que mira de `pos` a `target` (los dos en metros del port): el frente es (sin, cos), como en
/// `Cpu::empezar`.
pub fn rumbo_inicio(pos: [f32; 3], target: [f32; 3]) -> f32 {
    atan2(target[0] - pos[0], target[2] - pos[2])
}

fn u32le(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

fn f32le(b: &[u8], o: usize) -> f32 {
    f32::from_bits(u32le(b, o))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// punto (100, −700, 200) → target (100, −700, 300) en el archivo: en el juego z −200 → −300, Stg_CalcYaw = −π;
    /// + 90° → −π/2 del juego → −π/2 del port (π − rumbo). Posición: x (100 + 10) × 0.1, suelo 0, z 200 × 0.1.
    #[test]
    fn colocacion_suma_desplazamiento_y_rumbo() {
        let (p, yaw) = colocacion([100.0, -700.0, 200.0], [100.0, -700.0, 300.0], 0.0, [10.0, 0.0, 0.0, 90.0]);
        assert!((p[0] - 11.0).abs() < 1e-4 && p[1].abs() < 1e-4 && (p[2] - 20.0).abs() < 1e-4, "{:?}", p);
        assert!((yaw + core::f32::consts::FRAC_PI_2).abs() < 1e-4, "{}", yaw);
    }

    /// y del juego −160 (hacia arriba) = 16 m sobre el suelo del port; z del juego +80 = −8 m en el port.
    #[test]
    fn colocacion_convierte_y_z_del_juego() {
        let (p, _) = colocacion([0.0; 3], [0.0, 0.0, 10.0], 2.0, [0.0, -160.0, 80.0, 0.0]);
        assert!((p[1] - 18.0).abs() < 1e-4 && (p[2] + 8.0).abs() < 1e-4, "{:?}", p);
    }

    /// El rumbo del port apunta del punto al target: avanzar por él (sin, cos, como `Batalla`) acerca al target.
    #[test]
    fn rumbo_mira_al_target() {
        let (_, yaw) = colocacion([0.0; 3], [100.0, 0.0, 0.0], 0.0, [0.0; 4]);
        assert!(crate::batalla::sin(yaw) > 0.99, "{}", yaw);
    }

    /// La colocación medida en la PS2 (Wasteland, ps2_trazas t12/04 en el paso 1): rumbo del juego 64 grados.
    #[test]
    fn rumbo_de_wasteland_como_la_ps2() {
        let (_, yaw) = colocacion([1.0, 0.0, 1.0], [65.0, 0.0, -30.0], 0.0, [0.0; 4]);
        assert!((ang(core::f32::consts::PI - yaw).to_degrees() - 64.2).abs() < 0.5, "{}", yaw.to_degrees());
    }

    /// Los dos lados se miran: avanzar por el rumbo acerca al target, en cualquier dirección.
    #[test]
    fn inicio_mira_al_target() {
        for t in [[5.1f32, 0.0, 6.1], [-5.0, 0.0, 2.0], [1.0, 0.0, -8.0], [-3.0, 0.0, -4.0]] {
            let yaw = rumbo_inicio([0.0; 3], t);
            let l = (t[0] * t[0] + t[2] * t[2]).sqrt();
            let f = [yaw.sin(), yaw.cos()];
            assert!((f[0] * t[0] + f[1] * t[2]) / l > 0.999, "{f:?} {t:?}");
        }
    }

    #[test]
    fn lee_inicio() {
        let mut e = b"ESIN".to_vec();
        for w in [1u32, 36, 1 << 5, 0] {
            e.extend_from_slice(&w.to_le_bytes());
        }
        e.resize(20 + 36 * 48, 0);
        let o = 20 + 5 * 48 + 24 + 12 + 8; // lado 1, target z
        e[o..o + 4].copy_from_slice(&7.0f32.to_le_bytes());
        assert_eq!(inicio(&e, 5).unwrap()[1], ([0.0; 3], [0.0, 0.0, 7.0f32 * 0.1]));
        assert!(inicio(&e, 4).is_none());
    }

    /// Registro real de Goku en City Ruins - Evening (ranura 2, escenario 29): no es una tabla de colocación. Con él
    /// `ang` no terminaba nunca y el juego se quedaba colgado al cargar el mapa.
    #[test]
    fn registro_imposible_se_descarta() {
        for malo in [-1.694_739_5e38f32, f32::NAN, f32::INFINITY, 1.0e9] {
            let mut t = b"LUGR".to_vec();
            for w in [1u32, 3, 36, 0b001] {
                t.extend_from_slice(&w.to_le_bytes());
            }
            t.resize(CAB_LUGR + 3 * 36 * 5 * 16, 0);
            let o = CAB_LUGR + 29 * 5 * 16;
            t[o + 12..o + 16].copy_from_slice(&malo.to_le_bytes());
            let tab = Tabla::leer(&t).unwrap();
            assert_eq!(tab.registro(2, 29, 0), None);
            assert_eq!(tab.registro(2, 29, 1), Some([0.0; 4]));
            assert!(ang(malo).abs() <= 3.1416); // termina y da un ángulo
        }
    }

    #[test]
    fn lee_tabla_y_punto() {
        let mut t = b"LUGR".to_vec();
        for w in [1u32, 3, 36, 0b010] {
            t.extend_from_slice(&w.to_le_bytes());
        }
        t.resize(CAB_LUGR + 3 * 36 * 5 * 16, 0);
        let o = CAB_LUGR + (36 * 5 + 2 * 5 + 4) * 16; // ranura 3, escenario 2, paso 4
        t[o + 4..o + 8].copy_from_slice(&(-160.0f32).to_le_bytes());
        let tab = Tabla::leer(&t).unwrap();
        assert_eq!(tab.registro(3, 2, 4), Some([0.0, -160.0, 0.0, 0.0]));
        assert_eq!(tab.registro(2, 2, 4), None);
        let mut e = b"ESLG".to_vec();
        for w in [1u32, 36, 1 << 5, 0] {
            e.extend_from_slice(&w.to_le_bytes());
        }
        e.resize(20 + 36 * 24, 0);
        e[20 + 5 * 24 + 20..20 + 5 * 24 + 24].copy_from_slice(&10.0f32.to_le_bytes());
        assert_eq!(punto_escenario(&e, 5), Some(([0.0; 3], [0.0, 0.0, 10.0])));
        assert_eq!(punto_escenario(&e, 4), None);
    }
}
