//! Adaptación de un movimiento hecho para otro esqueleto (BtlObjAnim_Retarget, src/battle/bobj_a.c:109).
//!
//! La víctima de la secuencia de un rush reproduce las animaciones del archivo del atacante (BtlAnim_Play con el flag
//! 0x20000000 -> BtlObjAnim_PlayFrom, btl_char_status_anim.c:96 / bobj_a.c:769). Al cargarlas, el juego mueve las
//! claves de traslación de cada nodo del esqueleto del atacante al de la víctima: resta el reposo de origen, escala y
//! por la proporción de alturas y suma el reposo del nodo de la víctima. Aquí la rama `useTable = 0, useOwn = 0`
//! (origen = el otro objeto, BtlObj_FindBound) y, con el bit 0x10000 de la técnica (`unkEE4`), la de `useTable = 1`
//! (origen = la tabla de referencia `REFERENCIA`, escala = altura de la víctima): ver `origen_y_escala`.
//! Módulo puro: lo compila también el simulador.

/// BOBJ_NODE_MAX: ids de nodo 0..70 animables.
pub const NODOS: usize = 71;

/// D_002F2420 (0x2F2420 de SLUS_216.78, 71 × xyz): traslación de referencia por nodo con la que se hicieron los
/// movimientos; el origen de BtlObjAnim_Retarget con `useTable` (extract_battle_data.py, `referenceSkeleton`).
pub const REFERENCIA: [[f32; 3]; NODOS] = [
    [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, -10.08685, -0.60813],
    [0.0, 0.0, 0.0], [0.0, 0.285, 1.52], [0.0, 0.0, 5.3675],
    [0.0, 0.0, 2.432], [0.0, 0.0, 4.90201], [-0.6169, -0.14137, 0.16965],
    [-0.33193, 0.34392, -0.09979], [-0.5166, 4.06553, 0.41704], [-0.5336, 4.74802, 0.4946],
    [0.6169, -0.14137, 0.16965], [0.33193, 0.34392, -0.09979], [0.5166, 4.06553, 0.41704],
    [0.5336, 4.74802, 0.4946], [0.0, -1.35717, 0.08482], [0.0, -1.69646, 0.08482],
    [-0.32881, -1.79592, 0.08709], [-2.1538, 0.36994, 0.63504], [-2.52089, 0.11969, -0.05149],
    [-2.37008, -0.09385, 0.0315], [-0.81595, 0.31483, -0.64792], [-0.9173, -0.35204, -0.32596],
    [-0.54921, 0.06292, -0.003], [-0.96015, -0.35313, -0.05626], [-0.57048, 0.11644, 0.0],
    [-0.91382, -0.35788, 0.24096], [-0.53977, 0.098, 0.0], [-0.92588, -0.31416, 0.51172],
    [-0.38615, 0.1045, 0.0105], [-0.64, -0.05, 0.0], [0.32881, -1.79592, 0.08709],
    [2.1538, 0.36994, 0.63504], [2.52089, 0.11969, -0.05149], [2.37008, -0.09385, 0.0315],
    [0.81595, 0.31483, -0.64792], [0.9173, -0.35204, -0.32596], [0.54921, 0.06292, -0.003],
    [0.96015, -0.35313, -0.05626], [0.57048, 0.11644, 0.0], [0.91382, -0.35788, 0.24096],
    [0.53977, 0.098, 0.0], [0.92588, -0.31416, 0.51172], [0.38615, 0.1045, 0.0105],
    [0.64, -0.05, 0.0], [0.0, -2.13459, 0.56915], [0.0, -0.9791, -0.26935],
    [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, -1.78, 0.05],
    [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0],
    [0.0, 0.0, 0.0], [0.0, -2.44, -0.46], [0.0, -0.14, 2.28],
    [0.0, 1.32, 2.68], [0.0, 5.12, 1.02], [0.0, 0.0, 0.0],
    [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0],
    [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0],
    [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0],
    [0.0, 0.0, 0.0], [0.0, 0.0, 0.0],
];

/// Origen y escala de y de BtlObjAnim_Retarget para la víctima de una secuencia (BtlAnim_Play,
/// btl_char_status_anim.c:103: `useTable` = chr->unkEE4 = thr.unk54, bit 0x10000 de la técnica,
/// btl_char_coll_b.c:213 / 965): con `tabla`, la referencia D_002F2420 en todos los nodos y la altura de la víctima
/// (bobj_a.c:125); sin ella, el esqueleto del atacante (BtlObj_FindBound) y altura víctima / altura atacante.
pub fn origen_y_escala(tabla: bool, atacante: &[Option<[f32; 3]>; NODOS], altura_victima: f32, altura_atacante: f32)
    -> ([Option<[f32; 3]>; NODOS], f32) {
    if tabla {
        let mut o = [None; NODOS];
        for (i, r) in o.iter_mut().enumerate() {
            *r = Some(REFERENCIA[i]);
        }
        (o, altura_victima)
    } else {
        (*atacante, altura_victima / altura_atacante)
    }
}

/// BtlObjAnim_Retarget(anim, obj, other, 0, 0) sobre el movimiento descomprimido `mov` (BobjAnim: `track[id]` u16 en
/// +6 + id × 2, pista en track × 4; BobjTrack {u16 flags, u16 n, BobjKey[n]}, clave de 0x18 con x, y, z en +0/+4/+8).
/// Por cada nodo con pista de traslación (bit 0 de flags a 0) y con reposo en los dos esqueletos: clave − origen, y ×
/// `escala_y` (altura víctima / altura atacante, BobjParam +0x04), + destino. Sin reposo en alguno (BtlObj_FindBound
/// nulo), el nodo queda como está.
pub fn adaptar(mov: &mut [u8], origen: &[Option<[f32; 3]>; NODOS], destino: &[Option<[f32; 3]>; NODOS], escala_y: f32) {
    let n = mov.len();
    let u16le = |b: &[u8], o: usize| u16::from_le_bytes([b[o], b[o + 1]]) as usize;
    for id in 0..NODOS {
        let t = 6 + id * 2;
        if t + 2 > n {
            break;
        }
        let off = u16le(mov, t) * 4;
        if off == 0 || off + 4 > n {
            continue;
        }
        let (Some(o), Some(d)) = (origen[id], destino[id]) else { continue };
        if u16le(mov, off) & 1 != 0 {
            continue; // solo rotación (BOBJ_TRACK_ROT_ONLY)
        }
        let claves = u16le(mov, off + 2);
        for k in 0..claves {
            let c = off + 4 + k * 0x18;
            if c + 12 > n {
                break;
            }
            for e in 0..3 {
                let p = c + e * 4;
                let mut v = f32::from_le_bytes([mov[p], mov[p + 1], mov[p + 2], mov[p + 3]]) - o[e];
                if e == 1 {
                    v *= escala_y;
                }
                mov[p..p + 4].copy_from_slice(&(v + d[e]).to_le_bytes());
            }
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Movimiento mínimo: cabecera BobjAnim (track[] en +6) y, para cada (id, flags, claves), una pista
    /// `{u16 flags, u16 n, BobjKey[n]}` (clave de 0x18 bytes: x, y, z, fotograma, cuaternión).
    fn movimiento(pistas: &[(usize, u16, &[[f32; 3]])]) -> Vec<u8> {
        let mut b = vec![0u8; 0xA0];
        for &(id, flags, claves) in pistas {
            while b.len() % 4 != 0 {
                b.push(0);
            }
            let off = b.len();
            b[6 + id * 2..8 + id * 2].copy_from_slice(&((off / 4) as u16).to_le_bytes());
            b.extend_from_slice(&flags.to_le_bytes());
            b.extend_from_slice(&(claves.len() as u16).to_le_bytes());
            for (k, c) in claves.iter().enumerate() {
                for v in c {
                    b.extend_from_slice(&v.to_le_bytes());
                }
                b.extend_from_slice(&(k as u32).to_le_bytes());
                b.extend_from_slice(&[0u8; 8]);
            }
        }
        b
    }

    fn clave(b: &[u8], id: usize, k: usize) -> [f32; 3] {
        let off = u16::from_le_bytes([b[6 + id * 2], b[7 + id * 2]]) as usize * 4;
        let o = off + 4 + k * 0x18;
        let f = |o: usize| f32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
        [f(o), f(o + 4), f(o + 8)]
    }

    fn reposos(v: &[(usize, [f32; 3])]) -> [Option<[f32; 3]>; NODOS] {
        let mut r = [None; NODOS];
        for &(id, p) in v {
            r[id] = Some(p);
        }
        r
    }

    #[test]
    fn adapta_traslacion_con_reposos_y_escala() {
        let mut m = movimiento(&[(3, 0, &[[10.0, 20.0, 30.0]])]);
        adaptar(&mut m, &reposos(&[(3, [1.0, 2.0, 3.0])]), &reposos(&[(3, [4.0, 5.0, 6.0])]), 0.5);
        assert_eq!(clave(&m, 3, 0), [13.0, 14.0, 33.0]);
    }

    #[test]
    fn no_toca_pistas_de_solo_rotacion() {
        let mut m = movimiento(&[(3, 1, &[[10.0, 20.0, 30.0]])]);
        let antes = m.clone();
        adaptar(&mut m, &reposos(&[(3, [1.0, 2.0, 3.0])]), &reposos(&[(3, [4.0, 5.0, 6.0])]), 0.5);
        assert_eq!(m, antes);
    }

    #[test]
    fn no_toca_nodos_sin_reposo() {
        let mut m = movimiento(&[(3, 0, &[[10.0, 20.0, 30.0]]), (4, 0, &[[1.0, 1.0, 1.0]])]);
        let antes = m.clone();
        // nodo 3 sin reposo de origen, nodo 4 sin reposo de destino
        adaptar(&mut m, &reposos(&[(4, [1.0, 2.0, 3.0])]), &reposos(&[(3, [4.0, 5.0, 6.0])]), 0.5);
        assert_eq!(m, antes);
    }

    #[test]
    fn adapta_la_raiz() {
        let mut m = movimiento(&[(0, 0, &[[0.0, 0.0, 0.0], [100.0, -50.0, 8.0]])]);
        adaptar(&mut m, &reposos(&[(0, [0.0, -10.0, 0.0])]), &reposos(&[(0, [0.0, -5.0, 0.0])]), 2.0);
        assert_eq!(clave(&m, 0, 0), [0.0, 15.0, 0.0]);
        assert_eq!(clave(&m, 0, 1), [100.0, -85.0, 8.0]);
    }

    /// thr.unk54 (bit 0x10000 de la técnica, = chr->unkEE4): origen = tabla de referencia D_002F2420 y escala = altura
    /// de la víctima; sin el bit, el esqueleto del atacante y la proporción de alturas.
    #[test]
    fn origen_de_la_tabla_con_el_bit_10000() {
        let atacante = reposos(&[(2, [0.0, -9.0, 0.0])]);
        let (o, e) = origen_y_escala(true, &atacante, 1.1, 0.9);
        assert_eq!(o[2], Some([0.0, -10.08685, -0.60813]));
        assert_eq!(o[1], Some([0.0; 3]));
        assert_eq!(e, 1.1);
        let (o, e) = origen_y_escala(false, &atacante, 1.1, 0.9);
        assert_eq!(o[2], Some([0.0, -9.0, 0.0]));
        assert_eq!(o[1], None);
        assert!((e - 1.1 / 0.9).abs() < 1e-6);
    }
}
