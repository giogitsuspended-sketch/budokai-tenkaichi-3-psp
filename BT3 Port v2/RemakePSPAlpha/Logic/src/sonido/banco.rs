//! Archivo de banco de sonido del juego (src/sys/snd.c, include/sys/snd.h: SndBankFile, SndVagInfoChunk): cinco
//! palabras little-endian `{?, bodyOfs, hdOfs, seqOfs, endOfs}` y tres secciones: el cuerpo con las muestras
//! PS-ADPCM (lo que el juego sube a la SPU2), la cabecera HD de Sony y una tercera sección que el juego no mira. Del HD
//! el juego solo lee el bloque de información de las VAG (SndHd_GetVagInfo: su desplazamiento está en la palabra 0xC
//! de la sección): el número más alto y, tras la tabla de desplazamientos, un SndVagParam por muestra
//! {u32 desplazamiento en el cuerpo, u16 frecuencia, u8 bucle, u8 relleno}. El id de un sonido es el índice de la
//! muestra en su banco (0..255). Sin dependencias de la PSP (lo prueba el simulador).

pub const MUESTRAS_MAX: usize = 256;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Muestra {
    /// Byte del cuerpo donde empieza y donde acaba como mucho (el inicio de la siguiente o el fin del cuerpo; la
    /// muestra acaba antes por el flag de fin de su marco).
    pub ini: u32,
    pub fin: u32,
    pub frecuencia: u16,
    /// SndVagParam.loop (Snd_IsLoopSe: el juego lo usa para saber qué sonidos hay que parar).
    pub bucle: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Banco {
    /// Cuerpo: [cuerpo, cuerpo + tam_cuerpo) dentro del archivo.
    pub cuerpo: usize,
    pub tam_cuerpo: usize,
    /// Muestras 0..=max (SndHd_GetVagMax).
    pub n: usize,
    pub muestras: [Muestra; MUESTRAS_MAX],
}

fn le32(b: &[u8], o: usize) -> Option<u32> {
    b.get(o..o + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn le16(b: &[u8], o: usize) -> Option<u16> {
    b.get(o..o + 2).map(|s| u16::from_le_bytes([s[0], s[1]]))
}

/// VOLL y VOLR (0..0x3FFF) con los que SOUNDS.IRX toca un sonido de la ranura `r` con este volumen (0..0x7F) y este
/// panorama (0..0x7F, 0x40 el centro). Desensamblado de modhsyn (0x8EFD4, 0x8F488) y comprobado con los 48 registros de la
/// SPU2 en mitad de un combate: volumen de nota × 100 (el del timbre) × volumen >> 8, y el lado contrario baja en 63 pasos.
/// El volumen de nota es 124 en los bancos del combate (2) y de voces (4 y 5) y 62 en los de menús (0 y 1) y escenario (3).
pub fn volumen(r: usize, vol: i32, pan: i32) -> (i32, i32) {
    let nota = if matches!(r, 2 | 4 | 5) { 124 } else { 62 };
    let a = nota * 100 * vol >> 8;
    let p = pan - 0x40;
    let lado = |p: i32| if p <= 0 { 128 } else if p >= 63 { 0 } else { (63 - p) * 128 / 63 };
    (a * lado(p) >> 7, a * lado(-p) >> 7)
}

/// Lee el banco. None si las secciones o el bloque de las VAG no caben en el archivo.
pub fn leer(b: &[u8]) -> Option<Banco> {
    let (cuerpo, hd, seq) = secciones(b, b.len())?;
    leer_hd(cuerpo, hd - cuerpo, &b[hd..seq])
}

/// Dónde empiezan el cuerpo, la HD y la tercera sección, con los 16 primeros bytes de un archivo de `largo` bytes.
pub fn secciones(b: &[u8], largo: usize) -> Option<(usize, usize, usize)> {
    let cuerpo = le32(b, 4)? as usize;
    let hd = le32(b, 8)? as usize;
    let seq = le32(b, 0xC)? as usize;
    (cuerpo <= hd && hd <= seq && seq <= largo).then_some((cuerpo, hd, seq))
}

/// El banco con su sección HD (`b`) y el sitio y el tamaño de su cuerpo.
pub fn leer_hd(cuerpo: usize, tam_cuerpo: usize, b: &[u8]) -> Option<Banco> {
    // SndHd_GetVagInfo: head + head[0xC] / 4 (desplazamiento en bytes desde el inicio de la sección)
    let vagi = le32(b, 0x30)? as usize;
    let max = le32(b, vagi + 0xC)? as usize;
    if max >= MUESTRAS_MAX {
        return None;
    }
    let n = max + 1;
    // SndHd_GetLoopFlags: los parámetros van justo detrás de los n desplazamientos
    let params = vagi + 0x10 + n * 4;
    let mut muestras = [Muestra::default(); MUESTRAS_MAX];
    for i in 0..n {
        let p = params + i * 8;
        let ini = le32(b, p)?;
        muestras[i] = Muestra { ini, fin: tam_cuerpo as u32, frecuencia: le16(b, p + 4)?, bucle: *b.get(p + 6)? != 0 };
    }
    // fin: el inicio más cercano por encima (el orden de las muestras en el cuerpo no tiene por qué ser el de los ids)
    for i in 0..n {
        let ini = muestras[i].ini;
        let mut fin = tam_cuerpo as u32;
        for j in 0..n {
            let otro = muestras[j].ini;
            if otro > ini && otro < fin {
                fin = otro;
            }
        }
        muestras[i].fin = fin.max(ini);
    }
    Some(Banco { cuerpo, tam_cuerpo, n, muestras })
}

#[cfg(test)]
mod pruebas {
    use super::volumen;

    /// Registros de la SPU2 leídos en un combate (PCSX2): ranura, volumen, panorama, VOLL, VOLR.
    #[test]
    fn el_volumen_es_el_de_la_spu2() {
        for (r, v, p, l, d) in [(2, 127, 76, 4949, 6151), (2, 127, 49, 6151, 4661), (2, 127, 3, 6151, 192),
            (2, 127, 1, 6151, 0), (2, 127, 112, 1441, 6151), (2, 119, 43, 5764, 3827), (4, 127, 65, 6006, 6151),
            (5, 120, 43, 5812, 3859), (2, 115, 85, 3698, 5570), (3, 127, 82, 2186, 3075), (3, 127, 45, 3075, 2138),
            (0, 108, 64, 2615, 2615), (1, 112, 64, 2712, 2712)] {
            assert_eq!(volumen(r, v, p), (l, d), "ranura {r} vol {v} pan {p}");
        }
    }
}
