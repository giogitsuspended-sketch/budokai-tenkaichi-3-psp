//! Índices de la Memory Stick (Docs/port/EXPORTAR_TODO_DISENO.md §6.3; formato en Scripts/extraccion/indices_psp.py):
//! `assets/roster.bin` ("BT3R" v1) y `assets/escenarios.bin` ("BT3E" v1). Este módulo solo valida y copia (puro, lo
//! prueban las pruebas del simulador); `modelo.rs`, `escenario.rs` y `cielo.rs` arman sus listas con lo leído y, si
//! un índice falta o no es válido, usan sus listas de respaldo.

pub const MAX_PERS: usize = 192;
pub const MAX_FORMAS: usize = 256;
pub const MAX_ESC: usize = 40;
const REG: usize = 48;

#[derive(Clone, Copy)]
pub struct FormaR {
    pub nombre: [u8; 44],
    pub chara: u32,
    /// Bit n = existe c<chara>_n<n>.bin (0..3 trajes, 4..7 sus variantes dañadas).
    pub trajes: u8,
    pub stocks: u8,
}

#[derive(Clone, Copy)]
pub struct PersonajeR {
    pub nombre: [u8; 44],
    pub forma0: u16,
    pub nformas: u8,
}

#[derive(Clone, Copy)]
pub struct EscenarioR {
    pub nombre: [u8; 40],
    pub esc: u8,
    /// bit0 cielo, bit1 terreno, bit2 colisión.
    pub banderas: u8,
    pub bytes: u32,
}

pub const FORMA0: FormaR = FormaR { nombre: [0; 44], chara: 0, trajes: 0, stocks: 0 };
pub const PERS0: PersonajeR = PersonajeR { nombre: [0; 44], forma0: 0, nformas: 0 };
pub const ESC0: EscenarioR = EscenarioR { nombre: [0; 40], esc: 0, banderas: 0, bytes: 0 };

fn rd32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

/// Texto de un nombre terminado en 0 ("?" si no es ASCII).
pub fn nombre(b: &[u8]) -> &str {
    let n = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    match core::str::from_utf8(&b[..n]) {
        Ok(s) if s.is_ascii() => s,
        _ => "?",
    }
}

/// Valida `roster.bin` y lo copia; devuelve (personajes, formas). None = no válido (no se toca nada útil).
pub fn leer_roster(b: &[u8], pers: &mut [PersonajeR], formas: &mut [FormaR]) -> Option<(usize, usize)> {
    if b.len() < 16 || &b[0..4] != b"BT3R" || rd32(b, 4) != 1 {
        return None;
    }
    let (np, nf) = (rd32(b, 8) as usize, rd32(b, 12) as usize);
    if np == 0 || np > pers.len() || nf > formas.len() || b.len() != 16 + REG * (np + nf) {
        return None;
    }
    // todo se comprueba antes de copiar nada
    for i in 0..np {
        let o = 16 + REG * i;
        let (f0, n) = (u16::from_le_bytes([b[o], b[o + 1]]) as usize, b[o + 2] as usize);
        if n == 0 || f0 + n > nf || !b[o + 4..o + REG].contains(&0) {
            return None;
        }
    }
    let base = 16 + REG * np;
    if (0..nf).any(|i| !b[base + REG * i + 4..base + REG * (i + 1)].contains(&0)) {
        return None;
    }
    for (i, p) in pers.iter_mut().enumerate().take(np) {
        let o = 16 + REG * i;
        p.forma0 = u16::from_le_bytes([b[o], b[o + 1]]);
        p.nformas = b[o + 2];
        p.nombre.copy_from_slice(&b[o + 4..o + REG]);
    }
    for (i, f) in formas.iter_mut().enumerate().take(nf) {
        let o = base + REG * i;
        f.chara = u16::from_le_bytes([b[o], b[o + 1]]) as u32;
        f.trajes = b[o + 2];
        f.stocks = b[o + 3];
        f.nombre.copy_from_slice(&b[o + 4..o + REG]);
    }
    Some((np, nf))
}

/// Valida `escenarios.bin` y lo copia; devuelve cuántos. None = no válido.
pub fn leer_escenarios(b: &[u8], out: &mut [EscenarioR]) -> Option<usize> {
    if b.len() < 16 || &b[0..4] != b"BT3E" || rd32(b, 4) != 1 {
        return None;
    }
    let n = rd32(b, 8) as usize;
    if n == 0 || n > out.len() || b.len() != 16 + REG * n
        || (0..n).any(|i| b[16 + REG * i] > 99 || !b[16 + REG * i + 8..16 + REG * (i + 1)].contains(&0)) {
        return None;
    }
    for (i, e) in out.iter_mut().enumerate().take(n) {
        let o = 16 + REG * i;
        e.esc = b[o];
        e.banderas = b[o + 1];
        e.bytes = rd32(b, o + 4);
        e.nombre.copy_from_slice(&b[o + 8..o + REG]);
    }
    Some(n)
}

// ---- Páginas de las listas largas del menú (Items tiene 32 huecos) ----

/// Elementos de la lista por página.
pub const POR_PAGINA: usize = 26;

/// Qué es la línea `cur` de una página: un elemento de la lista (índice global), "< Anterior", "Siguiente >" o una
/// de las líneas fijas que van detrás (Volver, Sin cielo...).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Linea {
    Elemento(usize),
    Anterior,
    Siguiente,
    Fija(usize),
}

/// (primer elemento, fin, hay "< Anterior", hay "Siguiente >") de la página `pag` de una lista de `total`.
pub fn pagina(total: usize, pag: usize) -> (usize, usize, bool, bool) {
    let ultima = total.saturating_sub(1) / POR_PAGINA;
    let pag = pag.min(ultima);
    let ini = pag * POR_PAGINA;
    let fin = (ini + POR_PAGINA).min(total);
    (ini, fin, pag > 0, fin < total)
}

/// Línea `cur` de la página `pag`.
pub fn linea(total: usize, pag: usize, cur: usize) -> Linea {
    let (ini, fin, ant, sig) = pagina(total, pag);
    let n = fin - ini;
    if cur < n {
        return Linea::Elemento(ini + cur);
    }
    let mut r = cur - n;
    if ant {
        if r == 0 {
            return Linea::Anterior;
        }
        r -= 1;
    }
    if sig {
        if r == 0 {
            return Linea::Siguiente;
        }
        r -= 1;
    }
    Linea::Fija(r)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lista_corta_sin_paginas() {
        assert_eq!(pagina(3, 0), (0, 3, false, false));
        assert_eq!(linea(3, 0, 2), Linea::Elemento(2));
        assert_eq!(linea(3, 0, 3), Linea::Fija(0));
    }

    #[test]
    fn primera_pagina_de_97() {
        assert_eq!(pagina(97, 0), (0, 26, false, true));
        assert_eq!(linea(97, 0, 25), Linea::Elemento(25));
        assert_eq!(linea(97, 0, 26), Linea::Siguiente);
        assert_eq!(linea(97, 0, 27), Linea::Fija(0));
    }

    #[test]
    fn pagina_central_y_ultima() {
        assert_eq!(pagina(97, 1), (26, 52, true, true));
        assert_eq!(linea(97, 1, 0), Linea::Elemento(26));
        assert_eq!(linea(97, 1, 26), Linea::Anterior);
        assert_eq!(linea(97, 1, 27), Linea::Siguiente);
        assert_eq!(linea(97, 1, 28), Linea::Fija(0));
        assert_eq!(pagina(97, 3), (78, 97, true, false));
        assert_eq!(linea(97, 3, 18), Linea::Elemento(96));
        assert_eq!(linea(97, 3, 19), Linea::Anterior);
        assert_eq!(linea(97, 3, 21), Linea::Fija(1));
    }

    #[test]
    fn pagina_fuera_se_recorta() {
        assert_eq!(pagina(97, 9), (78, 97, true, false));
        assert_eq!(pagina(0, 0), (0, 0, false, false));
    }

    fn reg(cab: [u8; 4], nombre: &str, largo: usize) -> Vec<u8> {
        let mut v = cab.to_vec();
        let mut n = nombre.as_bytes().to_vec();
        n.resize(largo, 0);
        v.extend(n);
        v
    }

    fn roster(version: u32) -> Vec<u8> {
        let mut v = b"BT3R".to_vec();
        for x in [version, 2, 3] {
            v.extend(x.to_le_bytes());
        }
        v.extend(reg([0, 0, 2, 0], "Goku (Mid)", 44));
        v.extend(reg([2, 0, 1, 0], "Goku (Early)", 44));
        v.extend(reg([1, 0, 0xFF, 0], "Goku (Mid)", 44));
        v.extend(reg([2, 0, 0xFF, 1], "Super Saiyan", 44));
        v.extend(reg([0, 0, 0x0F, 0], "Goku (Early)", 44));
        v
    }

    fn escenarios() -> Vec<u8> {
        let mut v = b"BT3E".to_vec();
        for x in [1u32, 1, 0] {
            v.extend(x.to_le_bytes());
        }
        let mut r = vec![0u8, 7, 0, 0];
        r.extend(2_500_000u32.to_le_bytes());
        v.extend(reg([r[0], r[1], r[2], r[3]], "", 0));
        v.extend(&r[4..]);
        let mut n = b"Yermo".to_vec();
        n.resize(40, 0);
        v.extend(n);
        v
    }

    #[test]
    fn valida_roster_bueno() {
        let (mut p, mut f) = ([PERS0; 4], [FORMA0; 4]);
        assert_eq!(leer_roster(&roster(1), &mut p, &mut f), Some((2, 3)));
        assert_eq!(nombre(&p[0].nombre), "Goku (Mid)");
        assert_eq!((p[0].forma0, p[0].nformas), (0, 2));
        assert_eq!((f[1].chara, f[1].trajes, f[1].stocks), (2, 0xFF, 1));
        assert_eq!(nombre(&f[1].nombre), "Super Saiyan");
    }

    #[test]
    fn rechaza_version_2() {
        let (mut p, mut f) = ([PERS0; 4], [FORMA0; 4]);
        assert_eq!(leer_roster(&roster(2), &mut p, &mut f), None);
    }

    #[test]
    fn rechaza_truncado() {
        let (mut p, mut f) = ([PERS0; 4], [FORMA0; 4]);
        let b = roster(1);
        assert_eq!(leer_roster(&b[..b.len() - 1], &mut p, &mut f), None);
        assert_eq!(leer_roster(&b[..10], &mut p, &mut f), None);
    }

    #[test]
    fn rechaza_forma_fuera() {
        let (mut p, mut f) = ([PERS0; 4], [FORMA0; 4]);
        let mut b = roster(1);
        b[16 + 48 + 2] = 5; // Goku (Early): forma0 2 + 5 formas > 3
        assert_eq!(leer_roster(&b, &mut p, &mut f), None);
    }

    #[test]
    fn rechaza_nombre_sin_cero() {
        let (mut p, mut f) = ([PERS0; 4], [FORMA0; 4]);
        let mut b = roster(1);
        for x in &mut b[16 + 4..16 + 48] {
            *x = b'A';
        }
        assert_eq!(leer_roster(&b, &mut p, &mut f), None);
    }

    #[test]
    fn rechaza_si_no_cabe() {
        let (mut p, mut f) = ([PERS0; 1], [FORMA0; 4]);
        assert_eq!(leer_roster(&roster(1), &mut p, &mut f), None);
    }

    #[test]
    fn escenarios_bueno_y_corrupto() {
        let mut e = [ESC0; 2];
        assert_eq!(leer_escenarios(&escenarios(), &mut e), Some(1));
        assert_eq!((e[0].esc, e[0].banderas, e[0].bytes), (0, 7, 2_500_000));
        assert_eq!(nombre(&e[0].nombre), "Yermo");
        let mut b = escenarios();
        b[0] = b'X';
        assert_eq!(leer_escenarios(&b, &mut e), None);
    }
}
