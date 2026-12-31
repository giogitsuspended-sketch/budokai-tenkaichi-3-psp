//! Piezas puras para ahorrar trabajo al GE sin cambiar la imagen (optimización del port, no del juego;
//! `Docs/port/RELLENO_PLAN.md`): la caché de la textura / paleta puesta, el reordenado "swizzle" de una imagen y la
//! caja de pantalla del HUD.

/// Última textura / paleta que se puso en el GE en esta pasada: con la misma clave no hace falta volver a cargar la
/// paleta ni vaciar la caché de texturas (`sceGuTexFlush`).
#[derive(Clone, Copy)]
pub struct Cache {
    ultima: Option<(usize, usize, usize)>,
}

impl Cache {
    pub const fn nueva() -> Cache {
        Cache { ultima: None }
    }

    /// true (y la guarda) si `clave` no es la última puesta.
    pub fn cambia(&mut self, clave: (usize, usize, usize)) -> bool {
        if self.ultima == Some(clave) {
            return false;
        }
        self.ultima = Some(clave);
        true
    }

    /// Tras un estado puesto por otro (o una carga fallida): la siguiente clave siempre cambia.
    pub fn olvidar(&mut self) {
        self.ultima = None;
    }
}

/// ¿Se puede reordenar una imagen de w × h a `bits` bits? Mismas reglas que `texpack::reordenable`: fila múltiplo de
/// 16 bytes y de 512 como mucho, alto múltiplo de 8.
pub fn reordenable(w: usize, h: usize, bits: usize) -> bool {
    let fila = w * bits / 8;
    fila % 16 == 0 && h % 8 == 0 && fila <= 512 && fila > 0 && h > 0
}

/// Imagen lineal de `fila` bytes × `h` filas → bloques de 16 bytes × 8 filas seguidos (como `texpack::reordenar`, que
/// es privado). `banda` = al menos `fila * 8` bytes de trabajo.
pub fn reordenar(img: &mut [u8], fila: usize, h: usize, banda: &mut [u8]) {
    for by in 0..h / 8 {
        let ini = by * fila * 8;
        let trozo = &mut img[ini..ini + fila * 8];
        banda[..fila * 8].copy_from_slice(trozo);
        for bx in 0..fila / 16 {
            for j in 0..8 {
                let src = j * fila + bx * 16;
                let dst = bx * 128 + j * 16;
                trozo[dst..dst + 16].copy_from_slice(&banda[src..src + 16]);
            }
        }
    }
}

/// Qué texturas de 4 bits (`tex[t]` = (w, h, desplazamiento de los píxeles)) se pueden reordenar en su sitio: las
/// `reordenable` cuyos píxeles no se solapan con los de otra textura, salvo entradas que repiten exactamente la misma
/// imagen (mismo desplazamiento y tamaño), que van juntas. Bit `t` = sí (256 texturas como máximo).
pub fn reordenables(tex: &[(usize, usize, usize)]) -> [u64; 4] {
    let mut bits = [0u64; 4];
    let n = tex.len().min(256);
    for t in 0..n {
        let (w, h, px) = tex[t];
        if !reordenable(w, h, 4) {
            continue;
        }
        let fin = px + w * h / 2;
        let solapa = (0..tex.len()).any(|u| {
            let (wu, hu, pu) = tex[u];
            u != t && tex[u] != tex[t] && pu < fin && px < pu + wu * hu / 2
        });
        if !solapa {
            bits[t / 64] |= 1 << (t % 64);
        }
    }
    bits
}

/// Rectángulo de pantalla que cubren los sprites de un lado del HUD en un cuadro, sin el desplazamiento vertical `dy`.
#[derive(Clone, Copy)]
pub struct Caja {
    r: Option<[f32; 4]>,
}

impl Caja {
    pub const fn vacia() -> Caja {
        Caja { r: None }
    }

    pub fn sumar(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        self.r = Some(match self.r {
            None => [x0, y0, x1, y1],
            Some(r) => [r[0].min(x0), r[1].min(y0), r[2].max(x1), r[3].max(y1)],
        });
    }

    /// `[x0, y0, x1, y1)` en píxeles con `dy` sumado y `margen` alrededor, recortado a 480 × 272. None si vacía.
    pub fn borrado(&self, dy: f32, margen: i32) -> Option<[i32; 4]> {
        let r = self.r?;
        // sin floor / ceil de libm (no_std): truncar y corregir
        let abajo = |x: f32| { let t = x as i32; if (t as f32) > x { t - 1 } else { t } };
        let arriba = |x: f32| { let t = x as i32; if (t as f32) < x { t + 1 } else { t } };
        Some([(abajo(r[0]) - margen).clamp(0, 480), (abajo(r[1] + dy) - margen).clamp(0, 272),
              (arriba(r[2]) + margen).clamp(0, 480), (arriba(r[3] + dy) + margen).clamp(0, 272)])
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cache_solo_cambia_la_primera_vez() {
        let mut c = Cache::nueva();
        assert!(c.cambia((1, 2, 3)));
        assert!(!c.cambia((1, 2, 3)));
        assert!(c.cambia((1, 2, 4)));
        c.olvidar();
        assert!(c.cambia((1, 2, 4)));
    }

    #[test]
    fn reordenar_bloques() {
        let mut img: Vec<u8> = (0..32 * 8).map(|i| i as u8).collect();
        let mut banda = [0u8; 256];
        reordenar(&mut img, 32, 8, &mut banda);
        assert_eq!(&img[0..16], &(0..16).collect::<Vec<u8>>()[..]);
        assert_eq!(&img[16..32], &(32..48).collect::<Vec<u8>>()[..]);
        assert_eq!(&img[128..144], &(16..32).collect::<Vec<u8>>()[..]);
    }

    #[test]
    fn reordenable_reglas() {
        assert!(reordenable(32, 8, 4));
        assert!(!reordenable(16, 8, 4));
        assert!(!reordenable(32, 4, 4));
        assert!(!reordenable(2048, 8, 4));
    }

    #[test]
    fn reordenables_solapes() {
        // 0: sola; 1 y 2: la misma imagen; 3 y 4: mismo sitio, otro tamaño; 5 y 6: se solapan (128 B cada una);
        // 7: fila de 8 B, no reordenable
        let t = [(32, 8, 0), (32, 8, 1000), (32, 8, 1000), (32, 8, 2000), (32, 16, 2000), (32, 8, 3000),
                 (32, 8, 3064), (16, 8, 4000)];
        let b = reordenables(&t)[0];
        assert_eq!(b, 0b0000_0111);
    }

    #[test]
    fn caja_con_dy_y_margen() {
        let mut c = Caja::vacia();
        c.sumar(10.0, 5.0, 100.0, 40.0);
        c.sumar(90.0, 0.0, 120.0, 20.0);
        assert_eq!(c.borrado(3.0, 8), Some([2, 0, 128, 51]));
        assert_eq!(Caja::vacia().borrado(0.0, 8), None);
        let mut d = Caja::vacia();
        d.sumar(470.0, 100.0, 500.0, 300.0);
        assert_eq!(d.borrado(0.0, 8), Some([462, 92, 480, 272]));
    }
}
