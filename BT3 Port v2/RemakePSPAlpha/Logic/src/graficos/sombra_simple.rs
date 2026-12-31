//! Malla ligera de un peleador para su sombra en el suelo (graficos/sombra_suelo.rs; optimización del port, no del juego:
//! la silueta se dibuja en 128 x 128 y no necesita cada triángulo). Cada vértice va al centro de su celda, con los pesos
//! del primero que cayó en ella; los triángulos aplastados o repetidos sobran. Las celdas son las mismas para todos los
//! lotes, así las juntas entre partes del cuerpo no se abren. Se hace al cargar.
//! Escrito por Claude, petición del usuario del 22-12-2026 (Docs/port/GE_OPTIMIZACION_FASE2_PLAN.md).

/// Lado de la celda en unidades del modelo (10 = 1 m).
pub const CELDA: f32 = 0.8;
/// Bytes de un vértice: pesos u16 x 2 y posición s16 x 3, como en `vertices16`.
pub const TAM: usize = 10;
/// Vértices de un lote como mucho (los que pasen siguen enteros).
pub const MAX_V: usize = 2048;

/// La malla ligera (lista de triángulos) de los `nv` vértices de 14 B de `v` (vertices16; `tira` = tira de triángulos; `k` = la
/// escala del lote) en `out`: cuántos vértices, o None si no cabe.
pub fn simplificar(v: &[u8], nv: usize, tira: bool, k: f32, out: &mut [u8]) -> Option<usize> {
    if nv > MAX_V || v.len() < nv * 14 {
        return None;
    }
    let rd = |o: usize| i16::from_le_bytes([v[o], v[o + 1]]);
    let mut celda = [[0i16; 3]; MAX_V];
    let mut primero = [0u16; MAX_V];
    let a_celda = k / 32768.0 / CELDA;
    for i in 0..nv {
        celda[i] = core::array::from_fn(|c| {
            let x = rd(i * 14 + 8 + c * 2) as f32 * a_celda;
            let t = x as i16;
            if x < t as f32 { t - 1 } else { t }
        });
        primero[i] = (0..i).find(|&j| celda[j] == celda[i]).unwrap_or(i) as u16;
    }
    let centro = |x: i16| {
        let q = (x as f32 + 0.5) * CELDA / k * 32768.0;
        (if q < 0.0 { q - 0.5 } else { q + 0.5 }).clamp(-32767.0, 32767.0) as i16
    };
    let mut n = 0usize;
    for i in (0..nv.saturating_sub(2)).step_by(if tira { 1 } else { 3 }) {
        let t = [primero[i], primero[i + 1], primero[i + 2]];
        if t[0] == t[1] || t[1] == t[2] || t[0] == t[2] {
            continue;
        }
        let vs = t.map(|j| {
            let o = j as usize * 14;
            let mut b = [0u8; TAM];
            b[..4].copy_from_slice(&v[o..o + 4]);
            for c in 0..3 {
                b[4 + c * 2..6 + c * 2].copy_from_slice(&centro(celda[j as usize][c]).to_le_bytes());
            }
            b
        });
        if out[..n * TAM].chunks_exact(3 * TAM).any(|p| vs.iter().all(|x| p.chunks_exact(TAM).any(|y| y == x))) {
            continue;
        }
        let d = out.get_mut(n * TAM..(n + 3) * TAM)?;
        d.chunks_exact_mut(TAM).zip(&vs).for_each(|(d, x)| d.copy_from_slice(x));
        n += 3;
    }
    Some(n)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Vértice de 14 B de vertices16 con peso `w` y posición `p` (k = 1 unidad... `K`).
    const K: f32 = 16.0;
    fn vert(w: u16, p: [f32; 3]) -> Vec<u8> {
        let q = p.map(|x| (x / K * 32768.0) as i16);
        [w.to_le_bytes(), [0, 0], [7, 7], [7, 7], q[0].to_le_bytes(), q[1].to_le_bytes(), q[2].to_le_bytes()].concat()
    }
    fn pos(b: &[u8], i: usize) -> [f32; 3] {
        core::array::from_fn(|k| i16::from_le_bytes([b[i * TAM + 4 + k * 2], b[i * TAM + 5 + k * 2]]) as f32 / 32768.0 * K)
    }
    const A: [f32; 3] = [0.1, 0.1, 0.1];
    const B: [f32; 3] = [2.0, 0.1, 0.1];
    const C: [f32; 3] = [0.1, 2.0, 0.1];

    #[test]
    fn une_los_vertices_de_una_celda() {
        // el segundo triángulo cabe en una celda: desaparece
        let v: Vec<u8> = [vert(1, A), vert(2, B), vert(3, C), vert(4, A), vert(5, [0.2; 3]), vert(6, [0.3; 3])].concat();
        let mut out = [0u8; 60];
        assert_eq!(simplificar(&v, 6, false, K, &mut out), Some(3));
        for (i, c) in [[0.4, 0.4, 0.4], [2.0, 0.4, 0.4], [0.4, 2.0, 0.4]].iter().enumerate() {
            let p = pos(&out, i);
            assert!((0..3).all(|k| (p[k] - c[k]).abs() < 0.002), "{p:?} {c:?}");
        }
    }

    #[test]
    fn quita_los_repetidos() {
        let v: Vec<u8> = [vert(1, A), vert(2, B), vert(3, C), vert(3, C), vert(2, B), vert(1, A)].concat();
        assert_eq!(simplificar(&v, 6, false, K, &mut [0u8; 60]), Some(3));
    }

    #[test]
    fn conserva_los_pesos() {
        let v: Vec<u8> = [vert(100, A), vert(200, B), vert(300, C)].concat();
        let mut out = [0u8; 30];
        assert_eq!(simplificar(&v, 3, false, K, &mut out), Some(3));
        assert_eq!([0, 1, 2].map(|i| u16::from_le_bytes([out[i * TAM], out[i * TAM + 1]])), [100, 200, 300]);
    }

    #[test]
    fn la_tira_da_los_mismos_triangulos() {
        let d = [2.0, 2.0, 0.1];
        let tira: Vec<u8> = [vert(1, A), vert(2, B), vert(3, C), vert(4, d)].concat();
        let lista: Vec<u8> = [vert(1, A), vert(2, B), vert(3, C), vert(2, B), vert(3, C), vert(4, d)].concat();
        let (mut a, mut b) = ([0u8; 60], [0u8; 60]);
        assert_eq!(simplificar(&tira, 4, true, K, &mut a), Some(6));
        assert_eq!(simplificar(&lista, 6, false, K, &mut b), Some(6));
        assert_eq!(a, b);
    }

    #[test]
    fn si_no_cabe_none() {
        let v: Vec<u8> = [vert(1, A), vert(2, B), vert(3, C)].concat();
        assert_eq!(simplificar(&v, 3, false, K, &mut [0u8; 29]), None);
        // demasiados vértices para la tabla de trabajo
        assert_eq!(simplificar(&vec![0; (MAX_V + 3) * 14], MAX_V + 3, false, K, &mut [0u8; 60]), None);
    }
}
