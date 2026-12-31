//! El camino rápido de la mezcla: lleva a 44 100 Hz (interpolación lineal, como siempre) las muestras ya descodificadas de una voz o de un
//! flujo, por tramos en vez de muestra a muestra. En la PSP real el sonido se llevaba 4 de los 25 ms de cada cuadro. Da lo mismo bit a bit:
//! lo prueba `por_tramos_sale_igual`. Sin dependencias de la PSP. Claude para mofazz.

/// Por dónde va: la muestra anterior y la actual, y la fracción y el paso en 16.16.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Punto<const C: usize> {
    pub s0: [i32; C],
    pub s1: [i32; C],
    pub frac: u32,
    pub paso: u32,
}

/// Suma a `mezcla` (estéreo) muestras de salida mientras las que piden estén en `de[..][*idx..hasta]`; devuelve cuántas. La siguiente, que
/// necesita descodificar o acaba, la hace quien llama con el camino de siempre. `g`: ganancia por lado, y `baja` lo que se desplaza.
#[inline(always)]
fn tramo<const C: usize>(mezcla: &mut [i32], p: &mut Punto<C>, de: [&[i16]; C], idx: &mut usize, hasta: usize, g: [i32; 2], baja: u32) -> usize {
    let hasta = de.iter().fold(hasta, |h, d| h.min(d.len()));
    let (mut frac, paso, mut i) = (p.frac, p.paso, *idx);
    let (mut s0, mut s1) = (p.s0, p.s1);
    let mut n = 0;
    for m in mezcla.chunks_exact_mut(2) {
        let f = frac + paso;
        if i + (f >> 16) as usize > hasta {
            break;
        }
        for _ in 0..f >> 16 {
            s0 = s1;
            for c in 0..C {
                s1[c] = de[c][i] as i32;
            }
            i += 1;
        }
        frac = f & 0xFFFF;
        // la diferencia cabe en 17 bits y la fracción en 15: el producto, en 32 con signo
        let t = (frac >> 1) as i32;
        for l in 0..2 {
            let c = l % C;
            let x = s0[c] + ((s1[c] - s0[c]) * t >> 15);
            m[l] += if baja == 15 { x * g[l] >> 15 } else { ((x as i64 * g[l] as i64) >> baja) as i32 };
        }
        n += 1;
    }
    (p.s0, p.s1, p.frac, *idx) = (s0, s1, frac, i);
    n
}

/// Una voz de un banco: una señal, con la ganancia en 1.15.
#[inline(never)]
pub fn voz(mezcla: &mut [i32], p: &mut Punto<1>, de: &[i16], idx: &mut usize, hasta: usize, g: [i32; 2]) -> usize {
    tramo(mezcla, p, [de], idx, hasta, g, 15)
}

/// Un flujo (música, voces, fondo): dos señales, con la ganancia en 1/65536.
#[inline(never)]
pub fn flujo(mezcla: &mut [i32], p: &mut Punto<2>, de: [&[i16]; 2], idx: &mut usize, hasta: usize, g: [i32; 2]) -> usize {
    tramo(mezcla, p, de, idx, hasta, g, 16)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// El de antes: muestra a muestra. Falso al quedarse sin muestras.
    fn una<const C: usize>(m: &mut [i32], p: &mut Punto<C>, de: &[Vec<i16>; C], i: &mut usize, g: [i32; 2], baja: u32) -> bool {
        p.frac += p.paso;
        while p.frac >= 1 << 16 {
            p.frac -= 1 << 16;
            p.s0 = p.s1;
            if *i >= de[0].len() {
                return false;
            }
            p.s1 = core::array::from_fn(|c| de[c][*i] as i32);
            *i += 1;
        }
        for l in 0..2 {
            let c = l % C;
            let x = p.s0[c] + (((p.s1[c] - p.s0[c]) as i64 * (p.frac >> 1) as i64) >> 15) as i32;
            m[l] += ((x as i64 * g[l] as i64) >> baja) as i32;
        }
        true
    }

    fn igual<const C: usize>(bloque: usize, baja: u32) {
        let mut z = 1u32;
        let mut azar = || {
            z = z.wrapping_mul(1_103_515_245).wrapping_add(12345);
            z >> 8
        };
        for vuelta in 0..200 {
            let paso = [35661, 65536, 1, 23777, 131072, 90000][vuelta % 6] + azar() % 3;
            let de: [Vec<i16>; C] = core::array::from_fn(|_| (0..3000).map(|_| match azar() % 5 { 0 => i16::MIN, 1 => i16::MAX, _ => azar() as i16 }).collect());
            let g = if baja == 15 { [azar() as i32 % 32767, 32766] } else { [65536, azar() as i32 % 65537] };
            let p0 = Punto { s0: [0; C], s1: [0; C], frac: 0, paso };
            let (mut a, mut b) = (vec![0i32; 2048], vec![0i32; 2048]);
            let (mut pa, mut pb, mut ia, mut ib) = (p0, p0, 0, 0);
            for m in a.chunks_exact_mut(2) {
                if !una(m, &mut pa, &de, &mut ia, g, baja) {
                    break;
                }
            }
            let mut k = 0;
            while k < 1024 {
                let hasta = ((ib / bloque + 1) * bloque).min(3000);
                k += tramo(&mut b[2 * k..], &mut pb, core::array::from_fn(|c| &de[c][..]), &mut ib, hasta, g, baja);
                if k == 1024 || !una(&mut b[2 * k..2 * k + 2], &mut pb, &de, &mut ib, g, baja) {
                    break;
                }
                k += 1;
            }
            assert_eq!((a, pa, ia), (b, pb, ib), "vuelta {vuelta} paso {paso}");
        }
    }

    #[test]
    fn por_tramos_sale_igual() {
        igual::<1>(28, 15);
        igual::<2>(32, 16);
    }
}
