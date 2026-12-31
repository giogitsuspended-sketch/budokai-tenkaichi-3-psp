//! Posición de un nodo del esqueleto en el espacio del modelo sin calcular la pose entera: solo la cadena de sus
//! antepasados, con la misma composición que `anim::huesos` (filas, Mundo[k] = Local[k] × Mundo[padre], traslación en
//! la fila 3). La usa la sujeción de la secuencia de un rush (BtlChars_UpdateHold) para leer el nodo 0x34 del atacante
//! y el nodo de sujeción de la víctima en el fotograma de este paso, no en el del último dibujo (que va a 30 Hz).
//! Escrito por Claude, petición del usuario del 2026-12-11.

pub type M4 = [[f32; 4]; 4];

/// Máximo de antepasados de un nodo (los esqueletos del juego tienen menos de 20 niveles).
const MAX_PROF: usize = 32;

fn mul(a: &M4, b: &M4) -> M4 {
    let mut r = [[0f32; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            r[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j] + a[i][3] * b[3][j];
        }
    }
    r
}

/// Origen (fila 3 de la matriz de mundo) del nodo `k` en el espacio del modelo. `padres[i]` = índice del padre de i
/// (< i; −1 en la raíz); `local(i)` = matriz local del nodo i. Solo se calculan los antepasados de `k`.
pub fn origen_nodo(padres: &[i32], k: usize, local: impl Fn(usize) -> M4) -> [f32; 3] {
    let mut cadena = [0usize; MAX_PROF];
    let mut n = 0;
    let mut i = k as i32;
    while i >= 0 && (i as usize) < padres.len() && n < MAX_PROF {
        cadena[n] = i as usize;
        n += 1;
        let p = padres[i as usize];
        i = if p < i { p } else { -1 };
    }
    let mut m = local(cadena[n - 1]);
    for j in (0..n - 1).rev() {
        m = mul(&local(cadena[j]), &m);
    }
    [m[3][0], m[3][1], m[3][2]]
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn tr(x: f32, y: f32, z: f32) -> M4 {
        [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [x, y, z, 1.0]]
    }

    /// Raíz girada 90° en y con la traslación (1, 0, 0); hijo a (0, 2, 3); nieto a (0, 0, 1). En filas, el punto
    /// local p del nieto en el modelo es p × L2 × L1 × L0.
    #[test]
    fn origen_del_nodo_por_su_cadena() {
        let rot_y: M4 = [[0.0, 0.0, -1.0, 0.0], [0.0, 1.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 1.0]];
        let padres = [-1, 0, 1, 0];
        let locales = [rot_y, tr(0.0, 2.0, 3.0), tr(0.0, 0.0, 1.0), tr(5.0, 5.0, 5.0)];
        let p = origen_nodo(&padres, 2, |k| locales[k]);
        // (0,0,0)+(0,0,1)+(0,2,3) = (0,2,4) en el espacio de la raíz; girado: (4, 2, 0); + (1, 0, 0)
        let e = [5.0, 2.0, 0.0];
        assert!((0..3).all(|i| (p[i] - e[i]).abs() < 1e-5), "{:?}", p);
        // la raíz sola es su traslación
        assert_eq!(origen_nodo(&padres, 0, |k| locales[k]), [1.0, 0.0, 0.0]);
    }
}
