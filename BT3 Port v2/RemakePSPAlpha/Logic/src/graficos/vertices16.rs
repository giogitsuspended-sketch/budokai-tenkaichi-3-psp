//! Vértices de los peleadores a 16 bits al cargar (optimización del port, no del juego: el VU1 de PS2 lee los floats
//! del pmdl). La medición en la PSP real ("Diag GE: Peleadores recortados") dio ~3.6 ms del GE en leer y transformar
//! los vértices de los dos peleadores; con 16 bits el GE lee la mitad de bytes en la pasada base y en la sombra.
//!
//! Formatos de entrada (`export_psp_model.py`, BT3S de `celshading.rs`):
//! - base, 28 B: pesos f32 ×2, uv f32 ×2, posición f32 ×3.
//! - sombra, 32 B: pesos f32 ×2, normal f32 ×3, posición f32 ×3.
//!
//! Formatos de salida (los del GE con TRANSFORM_3D: pesos y uv u16 con 0x8000 = 1.0, normal y posición s16 con
//! 0x8000 = 1.0):
//! - base, 14 B: pesos u16 ×2, uv u16 ×2, posición s16 ×3.
//! - sombra, 16 B: pesos u16 ×2, normal s16 ×3, posición s16 ×3.
//!
//! Cada lote lleva sus parámetros (`TAM_PARAMS` B, 5 f32) justo tras sus vértices de 14 B, en el sitio que deja libre
//! la conversión: `k` (escala de la posición: se multiplica en las dos matrices de hueso del lote, así la piel da
//! `M·(k·q)` = la posición original) y la escala y el desplazamiento del uv (`sceGuTexScale` / `sceGuTexOffset`, que
//! hacen falta porque los uv del disco van de -1 a 3 y el u16 solo cubre [0, 2)). La normal de la sombra se guarda
//! dividida por `k`: con las matrices escaladas vuelve a la original, normalice el GE o no.

/// Bytes de un vértice de la pasada base a 16 bits.
pub const TAM_BASE: usize = 14;
/// Bytes de un vértice de la sombra a 16 bits.
pub const TAM_SOMBRA: usize = 16;
/// Bytes de los parámetros del lote: k, escala u, escala v, desplazamiento u, desplazamiento v.
pub const TAM_PARAMS: usize = 20;

/// Desplazamiento de los parámetros del lote de `nv` vértices desde el primer vértice (alineado a 4).
pub fn pos_params(nv: usize) -> usize {
    (nv * TAM_BASE + 3) & !3
}

fn f(v: &[u8], o: usize) -> f32 {
    f32::from_le_bytes([v[o], v[o + 1], v[o + 2], v[o + 3]])
}

fn poner(v: &mut [u8], o: usize, x: u16) {
    v[o..o + 2].copy_from_slice(&x.to_le_bytes());
}

/// u16 con 0x8000 = 1.0 (pesos y uv).
fn q_u(x: f32) -> u16 {
    (x * 32768.0 + 0.5).clamp(0.0, 65535.0) as u16
}

/// s16 con 0x8000 = 1.0 (normal y posición ya divididas por k).
fn q_s(x: f32) -> u16 {
    let r = x * 32768.0;
    (if r < 0.0 { r - 0.5 } else { r + 0.5 }).clamp(-32768.0, 32767.0) as i16 as u16
}

/// Escala y desplazamiento de un rango [min, max] de uv en u16 (de 0 a 65535).
fn rango_uv(min: f32, max: f32) -> (f32, f32) {
    if max > min { ((max - min) * 32768.0 / 65535.0, min) } else { (1.0, min) }
}

/// Pasa en su sitio los `nv` vértices de 28 B de `v` a 14 B y escribe los parámetros tras ellos. None (sin tocar
/// nada) si el lote no tiene sitio para los parámetros (menos de 2 vértices) o `v` es corto.
pub fn base_a_16(v: &mut [u8], nv: usize) -> Option<[f32; 5]> {
    if pos_params(nv) + TAM_PARAMS > nv * 28 || v.len() < nv * 28 {
        return None;
    }
    let (mut k, mut u0, mut u1, mut v0, mut v1) = (1.0f32, f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for i in 0..nv {
        let o = i * 28;
        let (u, w) = (f(v, o + 8), f(v, o + 12));
        (u0, u1, v0, v1) = (u0.min(u), u1.max(u), v0.min(w), v1.max(w));
        for c in 0..3 {
            k = k.max(f(v, o + 16 + c * 4).abs());
        }
    }
    let ((su, ou), (sv, ov)) = (rango_uv(u0, u1), rango_uv(v0, v1));
    // de delante a atrás: el vértice i (14 B) cae en o antes del i (28 B), y se lee entero antes de escribir
    for i in 0..nv {
        let o = i * 28;
        let x: [f32; 7] = core::array::from_fn(|c| f(v, o + c * 4));
        let d = i * TAM_BASE;
        poner(v, d, q_u(x[0]));
        poner(v, d + 2, q_u(x[1]));
        poner(v, d + 4, q_u((x[2] - ou) / su));
        poner(v, d + 6, q_u((x[3] - ov) / sv));
        for c in 0..3 {
            poner(v, d + 8 + c * 2, q_s(x[4 + c] / k));
        }
    }
    let p = [k, su, sv, ou, ov];
    let po = pos_params(nv);
    for (c, x) in p.iter().enumerate() {
        v[po + c * 4..po + c * 4 + 4].copy_from_slice(&x.to_le_bytes());
    }
    Some(p)
}

/// Parámetros del lote de `nv` vértices ya convertido (`base_a_16`).
pub fn params(v: &[u8], nv: usize) -> [f32; 5] {
    let po = pos_params(nv);
    core::array::from_fn(|c| f(v, po + c * 4))
}

/// Pasa en su sitio los `nv` vértices de 32 B de la sombra a 16 B con la escala `k` del lote (`base_a_16`). false si
/// `v` es corto.
pub fn sombra_a_16(v: &mut [u8], nv: usize, k: f32) -> bool {
    if v.len() < nv * 32 {
        return false;
    }
    for i in 0..nv {
        let o = i * 32;
        let x: [f32; 8] = core::array::from_fn(|c| f(v, o + c * 4));
        let d = i * TAM_SOMBRA;
        poner(v, d, q_u(x[0]));
        poner(v, d + 2, q_u(x[1]));
        for c in 0..6 {
            poner(v, d + 4 + c * 2, q_s(x[2 + c] / k));
        }
    }
    true
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn base(vs: &[[f32; 7]]) -> Vec<u8> {
        vs.iter().flat_map(|v| v.iter().flat_map(|x| x.to_le_bytes())).collect()
    }
    fn u(v: &[u8], o: usize) -> f32 {
        u16::from_le_bytes([v[o], v[o + 1]]) as f32 / 32768.0
    }
    fn s(v: &[u8], o: usize) -> f32 {
        i16::from_le_bytes([v[o], v[o + 1]]) as f32 / 32768.0
    }

    /// Lo que lee el GE: pesos, uv con TexScale/TexOffset, posición por k.
    fn leer_base(v: &[u8], i: usize, p: [f32; 5]) -> [f32; 7] {
        let o = i * TAM_BASE;
        [u(v, o), u(v, o + 2), u(v, o + 4) * p[1] + p[3], u(v, o + 6) * p[2] + p[4], s(v, o + 8) * p[0],
         s(v, o + 10) * p[0], s(v, o + 12) * p[0]]
    }

    fn cerca(a: [f32; 7], b: [f32; 7], p: [f32; 5]) {
        let tol = [1.0 / 32768.0, 1.0 / 32768.0, p[1] / 32768.0, p[2] / 32768.0, p[0] / 32768.0, p[0] / 32768.0,
                   p[0] / 32768.0];
        for i in 0..7 {
            assert!((a[i] - b[i]).abs() <= tol[i] * 1.01 + 1e-7, "componente {i}: {} vs {}", a[i], b[i]);
        }
    }

    const VS: [[f32; 7]; 4] = [
        [1.0, 0.0, -0.75, 2.9, 10.5, -3.25, 0.0],
        [0.25, 0.75, 3.0, -1.0, -20.0, 7.0, 19.9],
        [0.5, 0.5, 0.0, 0.5, 0.001, 0.0, -0.5],
        [0.0, 1.0, 1.5, 1.5, 3.0, 4.0, 5.0],
    ];

    #[test]
    fn base_ida_y_vuelta() {
        let mut v = base(&VS);
        let p = base_a_16(&mut v, VS.len()).unwrap();
        assert_eq!(params(&v, VS.len()), p);
        assert!((p[0] - 20.0).abs() < 0.01, "k = la posición más lejana: {}", p[0]);
        for (i, e) in VS.iter().enumerate() {
            cerca(leer_base(&v, i, p), *e, p);
        }
    }

    #[test]
    fn uv_sin_rango_y_lote_pequeño() {
        let vs = [[1.0, 0.0, 0.5, 0.5, 0.1, 0.2, 0.3]; 2];
        let mut v = base(&vs);
        let p = base_a_16(&mut v, 2).unwrap();
        assert_eq!(p[0], 1.0, "k nunca baja de 1 (la normal / k cabe en s16)");
        for i in 0..2 {
            cerca(leer_base(&v, i, p), vs[i], p);
        }
    }

    #[test]
    fn sin_sitio_no_toca() {
        let mut v = base(&VS[..1]);
        let antes = v.clone();
        assert_eq!(base_a_16(&mut v, 1), None);
        assert_eq!(v, antes);
        let mut corto = base(&VS);
        assert_eq!(base_a_16(&mut corto[..100], 4), None);
        assert!(!sombra_a_16(&mut [0u8; 40], 2, 1.0));
    }

    #[test]
    fn sombra_ida_y_vuelta() {
        let vs: [[f32; 8]; 3] = [
            [1.0, 0.0, 0.0, 0.0, 1.0, 10.5, -3.25, 0.0],
            [0.25, 0.75, 0.6, -0.8, 0.0, -20.0, 7.0, 19.9],
            [0.5, 0.5, -0.577, 0.577, -0.577, 0.001, 0.0, -0.5],
        ];
        let mut v: Vec<u8> = vs.iter().flat_map(|v| v.iter().flat_map(|x| x.to_le_bytes())).collect();
        let k = 20.0;
        assert!(sombra_a_16(&mut v, 3, k));
        for (i, e) in vs.iter().enumerate() {
            let o = i * TAM_SOMBRA;
            let g = [u(&v, o), u(&v, o + 2), s(&v, o + 4) * k, s(&v, o + 6) * k, s(&v, o + 8) * k,
                     s(&v, o + 10) * k, s(&v, o + 12) * k, s(&v, o + 14) * k];
            for c in 0..8 {
                let tol = if c < 2 { 1.0 / 32768.0 } else { k / 32768.0 };
                assert!((g[c] - e[c]).abs() <= tol * 1.01, "vértice {i} componente {c}: {} vs {}", g[c], e[c]);
            }
        }
    }
}
