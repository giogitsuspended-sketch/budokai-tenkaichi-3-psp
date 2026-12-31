//! PS-ADPCM (VAG), el formato de las muestras de los bancos de sonido (el cuerpo que el juego sube a la SPU2,
//! src/sys/snd.c): marcos de 16 bytes con 28 muestras. Sin dependencias de la PSP (lo prueba el simulador contra las
//! decodificaciones de ffmpeg).
//!
//! Marco: byte 0 = filtro (nibble alto, 0..4) y desplazamiento (nibble bajo), byte 1 = flags (bit 0 fin, bit 1
//! repetir, bit 2 inicio del bucle; 7 = marco mudo), 14 bytes con 28 nibbles con signo (el bajo primero).
//! Decodificación (la de ffmpeg, adpcm_psx en libavcodec/adpcm.c, que el test reproduce bit a bit):
//! `m = ((d << 12) >> despl) + (s1 · f0 + s2 · f1) / 64` (división de C), recortada a 16 bits al escribirla; la
//! historia guarda la muestra sin recortar.

pub const MUESTRAS_MARCO: usize = 28;
pub const BYTES_MARCO: usize = 16;

/// Flags del byte 1 de un marco.
pub const FIN: u8 = 1;
pub const REPETIR: u8 = 2;
pub const INICIO_BUCLE: u8 = 4;

const FILTROS: [[i32; 2]; 5] = [[0, 0], [60, 0], [115, -52], [98, -55], [122, -60]];

#[derive(Clone, Copy, Default, Debug)]
pub struct Historia {
    pub s1: i32,
    pub s2: i32,
}

/// Decodifica un marco de 16 bytes en 28 muestras y devuelve sus flags (byte 1 & 7). Un filtro fuera de la tabla
/// (dato roto) da silencio, como un marco mudo.
pub fn marco(h: &mut Historia, b: &[u8], salida: &mut [i16; MUESTRAS_MARCO]) -> u8 {
    let despl = (b[0] & 0xF) as i32;
    let filtro = (b[0] >> 4) as usize;
    let flags = b[1] & 7;
    let (f0, f1) = if filtro < FILTROS.len() { (FILTROS[filtro][0], FILTROS[filtro][1]) } else { (0, 0) };
    let mudo = flags == 7 || filtro >= FILTROS.len();
    let mut byte = 0u8;
    for i in 0..MUESTRAS_MARCO {
        let d = if i & 1 == 1 {
            ((byte >> 4) as i32) << 28 >> 28
        } else {
            byte = b[2 + i / 2];
            ((byte & 0xF) as i32) << 28 >> 28
        };
        let m = if mudo { 0 } else { ((d * (1 << 12)) >> despl) + (h.s1 * f0 + h.s2 * f1) / 64 };
        salida[i] = m.clamp(-32768, 32767) as i16;
        h.s2 = h.s1;
        h.s1 = m;
    }
    flags
}
