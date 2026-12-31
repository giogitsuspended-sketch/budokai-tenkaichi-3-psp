//! En qué carpeta de `assets/` va cada archivo. Para abrir un archivo, la PSP recorre la lista de su carpeta y la de todas las
//! carpetas de su ruta: con más de 5000 archivos juntos en `assets/`, cada apertura cuesta unos 125 ms. Repartidos, ninguna lista
//! pasa de unos cientos de nombres:
//!
//! - `p/<N>/` (personaje): `c<N>_*.bin`, `voces_c<N>.bin`, `snd_voz_c<N>.bin`.
//! - `e/<NN>/` (escenario): `e<NN>_*.bin`, `snd_e<NN>.bin`.
//! - `m/` (música): `bgm_<NNN>.adx`.
//! - `o/` (objetos de las técnicas): `o<N>*.bin`, `p<N>_*.bin`.
//! - El resto se queda en `assets/`.
//!
//! El mismo reparto está en `Scripts/exportar_psp/ordenar_assets.py` y `Logic/herramientas/ordenar_assets.bat`: van a la vez.

pub const LARGO: usize = 48;
/// Las carpetas, en el orden de `Orden::grupo`.
pub const CARPETAS: [&[u8]; 4] = [b"assets/p\0", b"assets/e\0", b"assets/m\0", b"assets/o\0"];

pub struct Orden {
    pub grupo: usize,
    /// Terminada en 0.
    pub ruta: [u8; LARGO],
}

/// `assets/<nombre>` (sin el 0) -> su sitio en las carpetas; None si va suelto en `assets/`.
pub fn sitio(ruta: &[u8]) -> Option<Orden> {
    let nombre = ruta.strip_prefix(b"assets/")?;
    let ini = nombre.iter().position(|c| c.is_ascii_digit())?;
    let fin = ini + nombre[ini..].iter().position(|c| !c.is_ascii_digit())?;
    let (num, sigue) = (&nombre[ini..fin], nombre[fin]);
    let (grupo, con_numero) = match (&nombre[..ini], sigue) {
        (b"c", b'_') | (b"voces_c" | b"snd_voz_c", b'.') => (0, true),
        (b"e", b'_') | (b"snd_e", b'.') => (1, true),
        (b"bgm_", b'.') => (2, false),
        (b"o" | b"p", b'_' | b'.') => (3, false),
        _ => return None,
    };
    let carpeta = CARPETAS[grupo];
    let mut o = Orden { grupo, ruta: [0; LARGO] };
    let mut k = 0;
    let (num, barra): (&[u8], &[u8]) = if con_numero { (num, b"/") } else { (b"", b"") };
    for t in [&carpeta[..carpeta.len() - 1], b"/", num, barra, nombre] {
        o.ruta.get_mut(k..k + t.len())?.copy_from_slice(t);
        k += t.len();
    }
    (k < LARGO).then_some(o)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn de(r: &str) -> String {
        match sitio(r.as_bytes()) {
            Some(o) => String::from_utf8(o.ruta.iter().copied().take_while(|&c| c != 0).collect()).unwrap(),
            None => r.to_string(),
        }
    }

    #[test]
    fn cada_archivo_en_su_carpeta() {
        for (r, s) in [
            ("assets/c103_n1_boca.bin", "assets/p/103/c103_n1_boca.bin"),
            ("assets/voces_c7.bin", "assets/p/7/voces_c7.bin"),
            ("assets/snd_voz_c160.bin", "assets/p/160/snd_voz_c160.bin"),
            ("assets/e04_mapa_tex2.bin", "assets/e/04/e04_mapa_tex2.bin"),
            ("assets/snd_e34.bin", "assets/e/34/snd_e34.bin"),
            ("assets/bgm_142.adx", "assets/m/bgm_142.adx"),
            ("assets/o12.bin", "assets/o/o12.bin"),
            ("assets/p52_r0_sombra.bin", "assets/o/p52_r0_sombra.bin"),
            ("assets/snd_14b.bin", "assets/snd_14b.bin"),
            ("assets/comun_eft.bin", "assets/comun_eft.bin"),
            ("assets/escenarios.bin", "assets/escenarios.bin"),
            ("registro.txt", "registro.txt"),
        ] {
            assert_eq!(de(r), s);
        }
    }
}
