//! Lectura de los bancos de voz de los luchadores sin tenerlos enteros en memoria. Un banco (archivo 0xC7B + personaje; en japonés, 0xBDA)
//! pesa de 124 a 591 KB; los dos del combate, con el común (540 KB), pasaban de 1 MB casi siempre, y el sonido entero tiene
//! que caber en 1 MB. En memoria queda el primer KB de cada muestra (`CABEZA`: 112 ms a 16 kHz) y el resto se lee del Memory
//! Stick mientras suena, a trozos de 2 KB y siempre uno por delante. Los marcos salen tal cual: no cambia el sonido.
//! Sin dependencias de la PSP (lo prueba el simulador con los bancos del disco).

use super::vag::BYTES_MARCO;

/// Bytes de cada muestra que se quedan en memoria.
pub const CABEZA: usize = 1024;
/// Muestras de un banco de voz: 57 en los 156 del disco (SndHd_GetVagMax + 1).
pub const MUESTRAS: usize = 57;
pub const TROZO: usize = 2048;

/// Lo que ha leído una voz del resto de su muestra: el trozo `k` va a la mitad `k & 1`.
pub struct Sitio {
    /// Trozo de cada mitad, −1 sin leer.
    trozo: [i32; 2],
    buf: [[u8; TROZO]; 2],
}

/// Trozo del resto en el que está el byte `rel` de la muestra (`rel` >= CABEZA).
fn trozo_de(rel: usize) -> usize {
    (rel - CABEZA) / TROZO
}

impl Sitio {
    pub const LIBRE: Sitio = Sitio { trozo: [-1; 2], buf: [[0; TROZO]; 2] };

    pub fn vaciar(&mut self) {
        self.trozo = [-1; 2];
    }

    fn leer_trozo(&mut self, k: usize, largo: usize, leer: &mut dyn FnMut(usize, &mut [u8]) -> bool) -> bool {
        let ini = CABEZA + k * TROZO;
        let n = TROZO.min(largo.saturating_sub(ini));
        let m = k & 1;
        self.trozo[m] = -1;
        if n == 0 || !leer(ini, &mut self.buf[m][..n]) {
            return false;
        }
        self.trozo[m] = k as i32;
        true
    }

    /// El marco que empieza en el byte `rel` de una muestra de `largo` bytes, leído ahora si hiciera falta. `leer` llena
    /// el búfer desde un byte de la muestra.
    pub fn marco(&mut self, rel: usize, largo: usize, leer: &mut dyn FnMut(usize, &mut [u8]) -> bool)
        -> Option<[u8; BYTES_MARCO]> {
        if rel < CABEZA || rel + BYTES_MARCO > largo {
            return None;
        }
        let k = trozo_de(rel);
        if self.trozo[k & 1] != k as i32 && !self.leer_trozo(k, largo, leer) {
            return None;
        }
        let o = rel - CABEZA - k * TROZO;
        self.buf[k & 1].get(o..o + BYTES_MARCO)?.try_into().ok()
    }

    /// Lee por adelantado un trozo como mucho: el de `rel` o, si está, el siguiente. Devuelve si leyó.
    pub fn adelantar(&mut self, rel: usize, largo: usize, leer: &mut dyn FnMut(usize, &mut [u8]) -> bool) -> bool {
        let k = if rel < CABEZA { 0 } else { trozo_de(rel) };
        for k in [k, k + 1] {
            if CABEZA + k * TROZO < largo && self.trozo[k & 1] != k as i32 {
                self.leer_trozo(k, largo, leer);
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Todos los marcos de una muestra salen iguales que en el archivo, con y sin lectura por adelantado, y leyendo
    /// por adelantado ninguno espera al Memory Stick.
    #[test]
    fn la_muestra_sale_igual_que_en_el_archivo() {
        for largo in [16usize, 1008, 1024, 1040, 3072, 3088, 5120, 28352] {
            let datos: Vec<u8> = (0..largo).map(|i| (i * 7 + i / 251) as u8).collect();
            for adelanta in [false, true] {
                let mut s = Sitio::LIBRE;
                let mut leidos = 0;
                let mut rel = 0;
                while rel < largo {
                    if adelanta && rel % 0x100 == 0 {
                        s.adelantar(rel, largo, &mut |o, b| {
                            b.copy_from_slice(&datos[o..o + b.len()]);
                            true
                        });
                    }
                    if rel >= CABEZA {
                        let m = s.marco(rel, largo, &mut |o, b| {
                            leidos += 1;
                            b.copy_from_slice(&datos[o..o + b.len()]);
                            true
                        });
                        assert_eq!(m.unwrap(), datos[rel..rel + 16], "{largo} {rel}");
                    }
                    rel += 16;
                }
                assert!(!adelanta || leidos == 0, "{largo}: {leidos} lecturas a destiempo");
                assert!(s.marco(largo, largo, &mut |_, _| true).is_none());
            }
        }
    }

    /// Sin poder leer, la voz se calla en vez de tocar lo que hubiera.
    #[test]
    fn si_no_se_puede_leer_no_suena() {
        let mut s = Sitio::LIBRE;
        assert!(s.marco(CABEZA, 8192, &mut |_, _| false).is_none());
    }
}
