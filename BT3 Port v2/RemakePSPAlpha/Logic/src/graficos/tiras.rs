//! Lotes de los peleadores en tiras de triángulos (Docs/port/TIRAS_DISENO.md, etapa 1): el PS2 guarda cada peleador en
//! tiras y el exportador (Scripts/extraccion/export_psp_model.py, líneas 116-127) las desenrolla en triángulos sueltos
//! (3 vértices por triángulo). Aquí se rehacen al cargar: mismos triángulos con ~1 vértice por triángulo para el GE.
//! Lógica pura, probada en el simulador. Escrito por Claude (equipo de escenarios), pedido del usuario del 2026-12-10.

/// Índices (en `idx[..k]`) de una tira única con los mismos triángulos que la lista `v` (`n` vértices de `tam` bytes,
/// `n % 3 == 0`), en el orden de la lista. Como el peleador se dibuja con el culling apagado (modelo::dibujar), el
/// sentido de giro no importa y un triángulo sigue la tira si contiene sus dos últimos vértices (se añade el tercero).
/// Si no, se une: si contiene el último vértice (el PS2 une así sus tiras, con un vértice repetido; el exportador quita
/// esos degenerados) se repite ese vértice y van los otros dos (+0); si no, se repite el último y el primero del
/// triángulo (+2), con los vértices que comparte el triángulo siguiente al final. Las uniones dan triángulos
/// degenerados (dos vértices iguales), que el GE no pinta. `Some(k)` solo si `k < n` y cabe en `idx`; None si no gana,
/// si `n > 65535` o si no cabe.
pub fn de_lista(v: &[u8], tam: usize, idx: &mut [u16]) -> Option<usize> {
    if tam == 0 || v.len() % tam != 0 {
        return None;
    }
    let n = v.len() / tam;
    if n % 3 != 0 || n > 65535 {
        return None;
    }
    let ig = |i: usize, j: usize| v[i * tam..(i + 1) * tam] == v[j * tam..(j + 1) * tam];
    // la tira tiene que salir más corta que la lista y caber
    fn poner(idx: &mut [u16], n: usize, i: usize, k: &mut usize) -> Option<()> {
        if *k + 1 >= n || *k >= idx.len() {
            return None;
        }
        idx[*k] = i as u16;
        *k += 1;
        Some(())
    }
    // ¿el triángulo `m` existe y tiene el vértice `i`?
    let en = |i: usize, m: usize| m < n / 3 && (3 * m..3 * m + 3).any(|w| ig(i, w));
    // el par que comparte el triángulo siguiente (j + 1) va al final, y de los dos el último es el que sigue en el de
    // después (j + 2): al añadir el tercero de j + 1 quedan (último, tercero)
    let par = |p: usize, q: usize, j: usize| if en(p, j + 2) && !en(q, j + 2) { [q, p] } else { [p, q] };
    let mut k = 0;
    for j in 0..n / 3 {
        let t = [3 * j, 3 * j + 1, 3 * j + 2];
        if k >= 2 {
            let (x, y) = (idx[k - 2] as usize, idx[k - 1] as usize);
            let px = t.iter().position(|&i| ig(i, x));
            let py = t.iter().position(|&i| ig(i, y));
            match (px, py) {
                (Some(px), Some(py)) if px != py => {
                    poner(idx, n, t[3 - px - py], &mut k)?;
                    continue;
                }
                (_, Some(py)) => {
                    let [p, q] = par(t[(py + 1) % 3], t[(py + 2) % 3], j);
                    for i in [t[py], p, q] {
                        poner(idx, n, i, &mut k)?;
                    }
                    continue;
                }
                _ => {}
            }
        }
        // tira nueva: los vértices que comparte el triángulo siguiente, al final (para que lo pueda seguir)
        let orden = match (en(t[0], j + 1), en(t[1], j + 1), en(t[2], j + 1)) {
            (true, false, _) => [t[1], t[2], t[0]],
            (true, true, false) => [t[2], t[0], t[1]],
            _ => t,
        };
        let [p, q] = par(orden[1], orden[2], j);
        let orden = [orden[0], p, q];
        if k > 0 {
            let ultimo = idx[k - 1] as usize;
            poner(idx, n, ultimo, &mut k)?;
            poner(idx, n, orden[0], &mut k)?;
        }
        for i in orden {
            poner(idx, n, i, &mut k)?;
        }
    }
    (k < n).then_some(k)
}

/// Reordena en su sitio los vértices de `v` (de `tam` bytes): el vértice `k` pasa a ser el `idx[k]` de antes (los
/// `idx.len()` primeros; el resto queda sin usar). `tmp` es el búfer de trabajo (`tmp.len() >= v.len()`).
pub fn aplicar(v: &mut [u8], tam: usize, idx: &[u16], tmp: &mut [u8]) {
    let n = v.len();
    tmp[..n].copy_from_slice(v);
    for (k, &i) in idx.iter().enumerate() {
        let i = i as usize;
        v[k * tam..(k + 1) * tam].copy_from_slice(&tmp[i * tam..(i + 1) * tam]);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn vertices(ids: &[u32]) -> Vec<u8> {
        ids.iter().flat_map(|i| i.to_le_bytes()).collect()
    }

    /// Lo que hace el exportador con una tira: triángulo i = (v[i], v[i+1], v[i+2]), los dos primeros cambiados si i es
    /// impar (contando desde 1 si `inicio_impar`), sin los que repiten vértice.
    fn desenrollar(tira: &[u32], inicio_impar: bool) -> Vec<u32> {
        let mut out = Vec::new();
        for i in 0..tira.len().saturating_sub(2) {
            let mut t = [tira[i], tira[i + 1], tira[i + 2]];
            if t[0] == t[1] || t[1] == t[2] || t[0] == t[2] {
                continue;
            }
            if (i + inicio_impar as usize) % 2 == 1 {
                t.swap(0, 1);
            }
            out.extend_from_slice(&t);
        }
        out
    }

    /// Multiconjunto de triángulos (tríos ordenados de ids), sin degenerados.
    fn conjunto(tris: impl Iterator<Item = [u32; 3]>) -> Vec<[u32; 3]> {
        let mut v: Vec<[u32; 3]> = tris
            .filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2])
            .map(|mut t| {
                t.sort();
                t
            })
            .collect();
        v.sort();
        v
    }

    fn de_lista_ids(lista: &[u32]) -> Vec<[u32; 3]> {
        conjunto(lista.chunks(3).map(|t| [t[0], t[1], t[2]]))
    }

    fn de_tira_ids(lista: &[u32], idx: &[u16]) -> Vec<[u32; 3]> {
        let ids: Vec<u32> = idx.iter().map(|&i| lista[i as usize]).collect();
        conjunto(ids.windows(3).map(|w| [w[0], w[1], w[2]]))
    }

    /// Convierte y comprueba que el conjunto de triángulos no cambia; devuelve k.
    fn probar(lista: &[u32]) -> Option<usize> {
        let mut idx = vec![0u16; lista.len()];
        let k = de_lista(&vertices(lista), 4, &mut idx)?;
        assert!(k < lista.len());
        assert_eq!(de_tira_ids(lista, &idx[..k]), de_lista_ids(lista), "lista {lista:?} idx {:?}", &idx[..k]);
        Some(k)
    }

    #[test]
    fn una_tira() {
        let l = desenrollar(&[1, 2, 3, 4, 5, 6], false);
        assert_eq!(l.len(), 12);
        assert_eq!(probar(&l), Some(6));
    }

    #[test]
    fn tira_impar() {
        let l = desenrollar(&[1, 2, 3, 4, 5, 6], true);
        assert_eq!(probar(&l), Some(6));
    }

    #[test]
    fn dos_tiras_unidas() {
        let mut l = desenrollar(&[1, 2, 3, 4, 5], false);
        l.extend(desenrollar(&[11, 12, 13, 14], false));
        assert_eq!(probar(&l), Some(5 + 4 + 2));
    }

    /// El PS2 une tiras repitiendo un vértice (triángulos degenerados que el exportador quita): la tira siguiente
    /// empieza por el último vértice de la anterior y se une con 1 vértice repetido en vez de 2.
    #[test]
    fn union_por_vertice_compartido() {
        let mut l = desenrollar(&[1, 2, 3, 4], false);
        l.extend(desenrollar(&[4, 5, 6, 7], false));
        assert_eq!(probar(&l), Some(8));
    }

    #[test]
    fn sueltos_no_ganan() {
        assert_eq!(probar(&[1, 2, 3, 4, 5, 6, 7, 8, 9]), None);
    }

    #[test]
    fn vertice_repetido_lejos() {
        let mut l = desenrollar(&[1, 2, 3, 4], false);
        l.extend(desenrollar(&[3, 9, 8, 7], false));
        assert!(probar(&l).is_some());
    }

    #[test]
    fn azar_mismo_conjunto() {
        let mut s: u32 = 12345;
        let mut azar = |n: u32| {
            s = s.wrapping_mul(1_103_515_245).wrapping_add(12345);
            (s >> 16) % n
        };
        for _ in 0..200 {
            let mut l = Vec::new();
            for _ in 0..1 + azar(6) {
                let largo = 3 + azar(10) as usize;
                let tira: Vec<u32> = (0..largo).map(|_| 1 + azar(20)).collect();
                l.extend(desenrollar(&tira, azar(2) == 1));
            }
            if l.is_empty() {
                continue;
            }
            // probar ya exige mismo conjunto y k < n
            let _ = probar(&l);
        }
    }

    #[test]
    fn limites() {
        let mut idx = [0u16; 2];
        let l = desenrollar(&[1, 2, 3, 4, 5, 6], false);
        assert_eq!(de_lista(&vertices(&l), 4, &mut idx), None);
        let grande = vec![0u8; 65538 * 4];
        let mut idx = vec![0u16; 65538];
        assert_eq!(de_lista(&grande, 4, &mut idx), None);
    }

    #[test]
    fn aplicar_reordena() {
        let mut v = vertices(&[10, 20, 30]);
        let mut tmp = [0u8; 12];
        aplicar(&mut v, 4, &[2, 0, 1], &mut tmp);
        assert_eq!(v, vertices(&[30, 10, 20]));
    }
}
