//! Dónde está cada archivo de datos. El código los nombra siempre `assets/<archivo>`; en la tarjeta están ordenados por carpetas dentro
//! de `data/` (`data/characters/c0/c0_param.bin`). Con todos juntos en `assets/` abrir uno costaba unos 125 ms en la PSP: la tarjeta
//! busca el nombre recorriendo la carpeta, que tenía más de cinco mil. Sin `data/` (una instalación antigua) se abren en `assets/`.
//!
//! La misma regla está en `Scripts/organizar_datos.py`, que mueve los archivos, y en `MenuPSP/Logic/psp/rutas.c`: van a la vez.
//! Claude para mofazz.

pub const LARGO: usize = 160;

/// La carpeta de `data/` de cada cosa (sin el personaje o el escenario, que va aparte).
fn carpeta(n: &[u8]) -> (&'static [u8], &[u8]) {
    let nada: &[u8] = b"";
    // `c12_` / `e03_` -> `c12` / `e03`
    let numero = |l: u8| {
        let d = n.iter().skip(1).take_while(|c| c.is_ascii_digit()).count();
        (n.first() == Some(&l) && d > 0 && n.get(1 + d) == Some(&b'_')).then(|| &n[..1 + d])
    };
    let sombra = n.ends_with(b"_sombra.bin");
    if let Some(c) = numero(b'c') {
        return (if sombra { b"shaders/" } else { b"characters/" }, c);
    }
    if let Some(e) = numero(b'e') {
        return (b"stages/", e);
    }
    let objeto = (n.first() == Some(&b'o') || numero(b'p').is_some()) && n.get(1).is_some_and(|c| c.is_ascii_digit());
    let empieza = |l: &[&[u8]]| l.iter().any(|p| n.starts_with(p));
    let c: &'static [u8] = if objeto {
        if sombra { b"shaders/objects/" } else { b"objects/" }
    } else if n.ends_with(b".adx") {
        b"music/"
    } else if empieza(&[b"snd_voz_", b"voces_c", b"voces_h", b"vocesj_h"]) {
        b"voices/"
    } else if empieza(&[b"snd_", b"voces.", b"se_"]) {
        b"sound/"
    } else if empieza(&[b"escenarios"]) {
        b"stages/"
    } else if empieza(&[b"hud_", b"menu_batalla", b"caras_equipo"]) {
        b"hud/"
    } else if n.ends_with(b"_eft.bin") || empieza(&[b"rayos", b"resplandor", b"aura_", b"brillos", b"remate", b"combate_fx"]) {
        b"effects/"
    } else {
        b"common/"
    };
    (c, nada)
}

/// `assets/x` -> `data/<carpeta>/x`, con un 0 al final. None si no es de `assets/` o no cabe. (Los del menú los abre el menú.)
pub fn nueva(ruta: &[u8]) -> Option<[u8; LARGO]> {
    let n = ruta.strip_prefix(b"assets/")?;
    if n.contains(&b'/') {
        return None;
    }
    let (c, quien) = carpeta(n);
    let mut r = [0u8; LARGO];
    let mut k = 0;
    let barra: &[u8] = if quien.is_empty() { b"" } else { b"/" };
    for t in [&b"data/"[..], c, quien, barra, n] {
        r.get_mut(k..k + t.len())?.copy_from_slice(t);
        k += t.len();
    }
    (k < LARGO).then_some(r)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cada_cosa_en_su_carpeta() {
        for (a, b) in [
            ("c0_param.bin", "characters/c0/c0_param.bin"),
            ("c112_n3_sombra.bin", "shaders/c112/c112_n3_sombra.bin"),
            ("e07_mapa_tex2.bin", "stages/e07/e07_mapa_tex2.bin"),
            ("escenarios.bin", "stages/escenarios.bin"),
            ("bgm_012.adx", "music/bgm_012.adx"),
            ("snd_voz_c4.bin", "voices/snd_voz_c4.bin"),
            ("voces_c4.bin", "voices/voces_c4.bin"),
            ("voces.bin", "sound/voces.bin"),
            ("snd_e07.bin", "sound/snd_e07.bin"),
            ("snd_14a.bin", "sound/snd_14a.bin"),
            ("o12.bin", "objects/o12.bin"),
            ("o12_sombra.bin", "shaders/objects/o12_sombra.bin"),
            ("p3_r2t1_sombra.bin", "shaders/objects/p3_r2t1_sombra.bin"),
            ("p3_m0.bin", "objects/p3_m0.bin"),
            ("hud_tex.bin", "hud/hud_tex.bin"),
            ("tr_eft.bin", "effects/tr_eft.bin"),
            ("remate_3.bin", "effects/remate_3.bin"),
            ("comun_eft.bin", "effects/comun_eft.bin"),
            ("comun_cortes.bin", "common/comun_cortes.bin"),
            ("cadenas.bin", "common/cadenas.bin"),
            ("roster.bin", "common/roster.bin"),
        ] {
            let r = nueva(format!("assets/{a}").as_bytes()).unwrap();
            let n = r.iter().position(|&c| c == 0).unwrap();
            assert_eq!(core::str::from_utf8(&r[..n]).unwrap(), format!("data/{b}"));
        }
        assert!(nueva(b"registro.txt").is_none() && nueva(b"assets/menu/a0004.bin").is_none());
    }
}
