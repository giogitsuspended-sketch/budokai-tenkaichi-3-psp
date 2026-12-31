//! CRI ADX (el audio en streaming del juego: música, voces y efectos largos; src/sys/adx.c, docs/systems/audio.md):
//! cabecera y decodificación de los bloques ADPCM de 4 bits. Sin dependencias de la PSP (lo prueba el simulador
//! contra las decodificaciones de ffmpeg).
//!
//! Formato (el de CRI, el que lee la biblioteca ADXT 9.71 del juego):
//!  - cabecera big-endian: u16 0x8000, u16 desplazamiento del copyright (los datos empiezan en él + 4), u8 tipo de
//!    codificación (3 = estándar), u8 tamaño de bloque (18), u8 bits por muestra (4), u8 canales, u32 frecuencia,
//!    u32 muestras totales, u16 frecuencia de corte del filtro de predicción, u8 versión (3 / 4), u8 flags
//!    (0x08 / 0x09 = cifrado: no soportado aquí);
//!  - bucle (si la cabecera llega): versión 3 en +0x18 (flag u32, inicio en muestras, inicio en bytes, fin en
//!    muestras, fin en bytes), versión 4 lo mismo en +0x24;
//!  - datos: por cada 32 muestras, un bloque de 18 bytes por canal, intercalados (canal 0, canal 1, ...): u16 escala
//!    y 32 nibbles con signo (el alto primero). Un bloque con el bit 15 de la escala puesto marca el final.
//!
//! Decodificación (la de ffmpeg, libavcodec/adx.c, que es la que reproduce el test bit a bit):
//! `s0 = d · escala + ((c1 · s1 + c2 · s2) >> 12)`, recortado a 16 bits, con c1 / c2 del filtro de la cabecera.

/// Muestras por bloque y bytes por bloque de un canal.
pub const MUESTRAS_BLOQUE: usize = 32;
pub const BYTES_BLOQUE: usize = 18;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cabecera {
    pub canales: usize,
    pub frecuencia: u32,
    pub muestras: u32,
    /// Byte donde empiezan los bloques.
    pub datos: usize,
    /// Coeficientes del filtro de predicción (12 bits de fracción).
    pub c1: i32,
    pub c2: i32,
    /// Bucle: (muestra de inicio, muestra de fin); el fin es exclusivo.
    pub bucle: Option<(u32, u32)>,
}

fn be16(b: &[u8], o: usize) -> u32 {
    ((b[o] as u32) << 8) | b[o + 1] as u32
}

fn be32(b: &[u8], o: usize) -> u32 {
    (be16(b, o) << 16) | be16(b, o + 2)
}

/// Lee la cabecera de los primeros bytes de un ADX (bastan los primeros 0x40 y hasta el inicio de los datos para el
/// bucle). None si no es un ADX estándar de 4 bits, o está cifrado.
pub fn cabecera(b: &[u8]) -> Option<Cabecera> {
    if b.len() < 0x14 || be16(b, 0) != 0x8000 {
        return None;
    }
    let datos = be16(b, 2) as usize + 4;
    let (tipo, bloque, bits, canales) = (b[4], b[5], b[6], b[7] as usize);
    if tipo != 3 || bloque as usize != BYTES_BLOQUE || bits != 4 || canales == 0 || canales > 2 {
        return None;
    }
    let frecuencia = be32(b, 8);
    let muestras = be32(b, 0xC);
    let corte = be16(b, 0x10);
    let version = b[0x12];
    if matches!(b[0x13], 8 | 9) || frecuencia == 0 {
        return None;
    }
    let (c1, c2) = coeficientes(corte, frecuencia);
    let base = match version {
        3 => Some(0x18),
        4 => Some(0x24),
        _ => None,
    };
    let bucle = base.and_then(|o| {
        if o + 0x14 <= datos && o + 0x14 <= b.len() && be32(b, o) != 0 {
            let (ini, fin) = (be32(b, o + 4), be32(b, o + 0xC));
            (fin > ini).then_some((ini, fin))
        } else {
            None
        }
    });
    Some(Cabecera { canales, frecuencia, muestras, datos, c1, c2, bucle })
}

/// ff_adx_calculate_coeffs (12 bits): a = √2 − cos(2π · corte / frecuencia), b = √2 − 1,
/// c = (a − √((a + b)(a − b))) / b; c1 = c · 2 · 4096, c2 = −c² · 4096, redondeados al más cercano.
pub fn coeficientes(corte: u32, frecuencia: u32) -> (i32, i32) {
    let raiz2 = 1.4142135623730951f64;
    let a = raiz2 - cos64(2.0 * core::f64::consts::PI * corte as f64 / frecuencia as f64);
    let b = raiz2 - 1.0;
    let c = (a - sqrt64((a + b) * (a - b))) / b;
    (redondear(c * 2.0 * 4096.0), redondear(-(c * c) * 4096.0))
}

/// lrintf con el modo de redondeo por defecto (al más cercano, empates al par).
fn redondear(x: f64) -> i32 {
    let x = x as f32 as f64; // lrintf recibe un float
    let f = floor64(x);
    let r = x - f;
    let n = if r > 0.5 {
        f + 1.0
    } else if r < 0.5 {
        f
    } else if (f as i64) % 2 == 0 {
        f
    } else {
        f + 1.0
    };
    n as i32
}

fn floor64(x: f64) -> f64 {
    let t = x as i64 as f64;
    if t > x { t - 1.0 } else { t }
}

/// Coseno por reducción a [−π, π] y serie de Taylor hasta x^24 (error < 1e-15 en ese intervalo).
fn cos64(x: f64) -> f64 {
    let pi = core::f64::consts::PI;
    let dos_pi = 2.0 * pi;
    let mut x = x - floor64(x / dos_pi) * dos_pi;
    if x > pi {
        x -= dos_pi;
    }
    let x2 = x * x;
    let mut termino = 1.0;
    let mut suma = 1.0;
    let mut n = 0.0;
    for _ in 0..12 {
        termino *= -x2 / ((n + 1.0) * (n + 2.0));
        suma += termino;
        n += 2.0;
    }
    suma
}

/// Raíz cuadrada por Newton (para la cabecera; x ≥ 0).
fn sqrt64(x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    let mut r = if x > 1.0 { x } else { 1.0 };
    for _ in 0..64 {
        let s = 0.5 * (r + x / r);
        if s == r {
            break;
        }
        r = s;
    }
    r
}

/// Historia del predictor de un canal.
#[derive(Clone, Copy, Default, Debug)]
pub struct Historia {
    pub s1: i32,
    pub s2: i32,
}

/// Decodifica un bloque de 18 bytes de un canal en 32 muestras. false si es el bloque del final (escala con el bit
/// 15): entonces no escribe nada.
pub fn bloque(c: &Cabecera, h: &mut Historia, b: &[u8], salida: &mut [i16; MUESTRAS_BLOQUE]) -> bool {
    let escala = be16(b, 0) as i32;
    if escala & 0x8000 != 0 {
        return false;
    }
    let (mut s1, mut s2) = (h.s1, h.s2);
    for i in 0..MUESTRAS_BLOQUE {
        let byte = b[2 + i / 2];
        let nib = if i & 1 == 0 { byte >> 4 } else { byte & 0xF } as i32;
        let d = (nib << 28) >> 28; // con signo
        let s0 = d * escala + ((c.c1 * s1 + c.c2 * s2) >> 12);
        s2 = s1;
        s1 = s0.clamp(-32768, 32767);
        salida[i] = s1 as i16;
    }
    h.s1 = s1;
    h.s2 = s2;
    true
}
