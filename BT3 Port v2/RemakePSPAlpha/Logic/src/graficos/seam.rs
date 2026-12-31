//! Piel de los vértices "seam" de un modelo BT3M v3 (Scripts/extraccion/export_psp_model.py).
//!
//! Juego: `ObjSeam_Transform` + la rutina VU0 `ObjSeam_TransformVtx` (Source/repo/src/sys/gfxm_d_c.c, cabecera):
//! p = lerp(M1 · (pos − ofs1), M0 · (pos − ofs0), pos.w). Cada vértice lleva su propio par de nodos (un triángulo
//! puede mezclar nodos), así que no cabe en un lote del GE con dos matrices de hueso: se hace en la CPU (12..120
//! vértices por modelo) con las mismas matrices de hueso que los lotes (`modelo::HUESOS`, que ya incluyen el origen
//! del nodo), y se dibuja sin piel. Sin la pasada de la rampa de sombreado: el port dibuja el cuerpo sin luz.
//! Puro (sin llamadas a la PSP): lo prueban las pruebas del simulador (`cargo test -p sim`).

/// Bytes por vértice seam en el archivo: i16 nodo, i16 padre, f32 peso, u, v, x, y, z, 4 bytes 0.
pub const TAM_V: usize = 32;
/// Tope de vértices seam por modelo (el disco tiene 12..120).
pub const MAX_V: usize = 256;

/// Vértice de salida para `TEXTURE_32BITF | VERTEX_32BITF`.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct VSalida {
    pub u: f32,
    pub v: f32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// Matriz por columnas como `ScePspFMatrix4` (x, y, z, w = traslación).
pub type Mtx = [[f32; 4]; 4];

fn f(b: &[u8], o: usize) -> f32 {
    f32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

fn i16_(b: &[u8], o: usize) -> usize {
    i16::from_le_bytes([b[o], b[o + 1]]).max(0) as usize
}

fn por(m: &Mtx, p: [f32; 3]) -> [f32; 3] {
    let mut r = [0.0; 3];
    for (i, ri) in r.iter_mut().enumerate() {
        *ri = m[0][i] * p[0] + m[1][i] * p[1] + m[2][i] * p[2] + m[3][i];
    }
    r
}

/// Pasa `n` vértices de `src` (bloque seam del archivo) a `out` con las matrices de hueso `huesos`.
pub fn piel(huesos: &[Mtx], src: &[u8], n: usize, out: &mut [VSalida]) {
    let ult = huesos.len().saturating_sub(1);
    for (k, o) in out.iter_mut().enumerate().take(n) {
        let b = k * TAM_V;
        let (nodo, padre) = (i16_(src, b).min(ult), i16_(src, b + 2).min(ult));
        let w = f(src, b + 4);
        let p = [f(src, b + 16), f(src, b + 20), f(src, b + 24)];
        let (a, c) = (por(&huesos[nodo], p), por(&huesos[padre], p));
        *o = VSalida {
            u: f(src, b + 8),
            v: f(src, b + 12),
            x: w * a[0] + (1.0 - w) * c[0],
            y: w * a[1] + (1.0 - w) * c[1],
            z: w * a[2] + (1.0 - w) * c[2],
        };
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const ID: Mtx = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

    fn tras(x: f32, y: f32, z: f32) -> Mtx {
        let mut m = ID;
        m[3] = [x, y, z, 1.0];
        m
    }

    fn vert(nodo: i16, padre: i16, w: f32, uv: [f32; 2], p: [f32; 3]) -> [u8; TAM_V] {
        let mut b = [0u8; TAM_V];
        b[0..2].copy_from_slice(&nodo.to_le_bytes());
        b[2..4].copy_from_slice(&padre.to_le_bytes());
        for (i, v) in [w, uv[0], uv[1], p[0], p[1], p[2]].iter().enumerate() {
            b[4 + 4 * i..8 + 4 * i].copy_from_slice(&v.to_le_bytes());
        }
        b
    }

    #[test]
    fn identidad_deja_la_posicion() {
        let src = vert(0, 0, 0.5, [0.25, 0.75], [1.0, 2.0, 3.0]);
        let mut out = [VSalida::default(); 1];
        piel(&[ID], &src, 1, &mut out);
        assert_eq!(out[0], VSalida { u: 0.25, v: 0.75, x: 1.0, y: 2.0, z: 3.0 });
    }

    #[test]
    fn peso_uno_sigue_al_nodo() {
        let src = vert(1, 0, 1.0, [0.0, 0.0], [1.0, 0.0, 0.0]);
        let mut out = [VSalida::default(); 1];
        piel(&[ID, tras(10.0, 0.0, 0.0)], &src, 1, &mut out);
        assert_eq!((out[0].x, out[0].y, out[0].z), (11.0, 0.0, 0.0));
    }

    #[test]
    fn mezcla_nodo_y_padre() {
        let src = vert(1, 0, 0.25, [0.0, 0.0], [0.0, 0.0, 0.0]);
        let mut out = [VSalida::default(); 1];
        piel(&[tras(0.0, 8.0, 0.0), tras(4.0, 0.0, 0.0)], &src, 1, &mut out);
        assert_eq!((out[0].x, out[0].y, out[0].z), (1.0, 6.0, 0.0));
    }

    #[test]
    fn rotacion_por_columnas() {
        // 90° alrededor de z: columna x = (0, 1, 0), columna y = (-1, 0, 0)
        let m: Mtx = [[0.0, 1.0, 0.0, 0.0], [-1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
        let src = vert(0, 0, 1.0, [0.0, 0.0], [1.0, 0.0, 0.0]);
        let mut out = [VSalida::default(); 1];
        piel(&[m], &src, 1, &mut out);
        assert_eq!((out[0].x, out[0].y), (0.0, 1.0));
    }

    #[test]
    fn nodo_fuera_se_recorta() {
        let src = vert(99, -1, 1.0, [0.0, 0.0], [0.0, 0.0, 0.0]);
        let mut out = [VSalida::default(); 1];
        piel(&[tras(5.0, 0.0, 0.0)], &src, 1, &mut out);
        assert_eq!(out[0].x, 5.0);
    }
}
