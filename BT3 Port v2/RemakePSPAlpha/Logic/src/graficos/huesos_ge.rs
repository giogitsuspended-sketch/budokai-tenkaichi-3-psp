//! Órdenes del GE con las dos matrices de hueso de un lote (optimización del port): se escriben una vez por cuadro y las
//! llaman las tres pasadas del peleador (sombra en el suelo, base y sombra cel). Antes cada pasada las escribía enteras.
//! Escrito por Claude, petición del usuario del 22-12-2026.

/// Matriz por columnas (x, y, z, w = traslación), como ScePspFMatrix4.
pub type Mtx = [[f32; 4]; 4];
/// Palabras de cada bloque.
pub const N: usize = 27;

/// BONEMATRIXNUMBER / BONEMATRIXDATA de los huesos 0 (`a`) y 1 (`b`) con los ejes por `k` (la escala de la posición del lote,
/// vertices16), y RET.
#[inline]
pub fn ordenes(a: &Mtx, b: &Mtx, k: f32) -> [u32; N] {
    let mut o = [0u32; N];
    for (h, m) in [a, b].into_iter().enumerate() {
        let d = &mut o[h * 13..h * 13 + 13];
        d[0] = 0x2A00_0000 | h as u32 * 12;
        for c in 0..4 {
            let e = if c < 3 { k } else { 1.0 };
            for f in 0..3 {
                d[1 + c * 3 + f] = 0x2B00_0000 | (m[c][f] * e).to_bits() >> 8;
            }
        }
    }
    o[N - 1] = 0x0B00_0000;
    o
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn las_dos_matrices_con_la_escala_y_la_vuelta() {
        let m = |b: f32| -> Mtx { core::array::from_fn(|c| core::array::from_fn(|f| b + (c * 4 + f) as f32)) };
        let o = ordenes(&m(1.0), &m(100.0), 2.0);
        let f = |x: f32| 0x2B00_0000 | x.to_bits() >> 8;
        // BONEMATRIXNUMBER 0 y 12 (0x2A), RET (0x0B)
        assert_eq!((o[0], o[13], o[26]), (0x2A00_0000, 0x2A00_000C, 0x0B00_0000));
        // las tres primeras columnas por la escala; la traslación no; la cuarta fila no va
        assert_eq!(o[1..13], [2.0, 4.0, 6.0, 10.0, 12.0, 14.0, 18.0, 20.0, 22.0, 13.0, 14.0, 15.0].map(f));
        assert_eq!((o[14], o[23], o[25]), (f(200.0), f(112.0), f(114.0)));
    }
}
