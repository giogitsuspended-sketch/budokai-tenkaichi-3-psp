//! El texto del juego en el combate: el módulo Font (src/battle/col_c.c) y los dibujos de botones entre las letras
//! (src/battle/col_c_b.c), con la letra y los dibujos originales de `assets/menu_batalla.bin`
//! (Scripts/extraccion/export_psp_menu_batalla.py).
//!
//! Lo usan el menú de pausa y el del resultado (`menu_batalla.rs`) y los nombres de las técnicas (`hud_combo.rs`). La
//! pantalla es la del HUD: 512 × 448 sin estirar. Se dibuja en `letra_ge.rs`.
//!
//! Sin portar: los modos de sombra 1 y 3, `<PADS=…>`, `<COL=…>` y `<UB0>`, que no salen en estos textos.

pub const SX: f32 = 272.0 / 448.0 * (4.0 / 3.0) / (512.0 / 448.0);
pub const SY: f32 = 272.0 / 448.0;
/// La esquina de la pantalla de 512 a la que va pegado lo que se dibuja.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pegado {
    Izquierda,
    Centro,
    Derecha,
}

impl Pegado {
    pub fn x(self, x: f32) -> f32 {
        match self {
            Pegado::Izquierda => x * SX,
            Pegado::Centro => 240.0 + (x - 256.0) * SX,
            Pegado::Derecha => 480.0 - (512.0 - x) * SX,
        }
    }
}

/// FontGlyph.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Glifo {
    pub u: i16,
    pub v: i16,
    pub w: i32,
    pub h: i32,
    pub pal: usize,
    /// 0, la del juego; 1 y 2, las de `EXTRAS`.
    pub hoja: usize,
}

/// FontIconDef con sus caracteres.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Boton {
    /// Caracteres que ocupa en el texto.
    pub letras: usize,
    pub tex: usize,
    pub celda: i32,
    pub avance: i32,
    fotogramas: i32,
    cuentas: [i32; 2],
}

/// FontStyle: lo que usan estos textos.
#[derive(Clone, Copy)]
pub struct Estilo {
    pub esc: (f32, f32),
    /// Lo que se deja tras cada letra (spacingX), sin escalar.
    pub sep: i32,
    /// Con 0x80 de alfa, opaco.
    pub color: [u8; 4],
    /// Las ocho copias de detrás (FONT_SHADOW_OUTLINE8), a (1, 2).
    pub sombra: [u8; 4],
}

pub fn r16(b: &[u8], o: usize) -> u16 {
    if o + 2 > b.len() { 0 } else { u16::from_le_bytes([b[o], b[o + 1]]) }
}

pub fn r32(b: &[u8], o: usize) -> usize {
    r16(b, o) as usize | (r16(b, o + 2) as usize) << 16
}

/// Los glifos que añade el idioma, por orden de letra como los del juego: los de siempre y los de la pelea de la historia (letra_ge.rs, cargar_extra).
pub static mut EXTRAS: [&[u8]; 2] = [&[]; 2];

fn buscar(t: &[u8], c: u32, hoja: usize) -> Option<Glifo> {
    let (mut a, mut z) = (0, t.len() / 6);
    while a < z {
        let m = (a + z) / 2;
        match (r16(t, 6 * m) as u32).cmp(&c) {
            core::cmp::Ordering::Less => a = m + 1,
            core::cmp::Ordering::Greater => z = m,
            core::cmp::Ordering::Equal => {
                let (u, v) = (r16(t, 6 * m + 2) as i32, r16(t, 6 * m + 4) as i32);
                return Some(Glifo {
                    u: (u & 0x3FF) as i16,
                    v: (v & 0x3FF) as i16,
                    w: u >> 10 & 0x1F,
                    h: v >> 10 & 0x1F,
                    pal: ((v >> 15) << 1 | u >> 15) as usize,
                    hoja,
                });
            }
        }
    }
    None
}

/// `menu_batalla.bin` ya leído.
pub struct Letra {
    b: &'static [u8],
    /// Glifos, botones, menús y textos, y el final.
    p: [usize; 5],
    n: usize,
    /// Font_GetGlyphHeight.
    pub alto: i32,
}

impl Letra {
    /// Las partes del archivo; None si no es uno entero.
    pub fn de(b: &'static [u8]) -> Option<Letra> {
        if b.len() < 32 || &b[..4] != b"MBAT" || r32(b, 4) != 1 {
            return None;
        }
        let p: [usize; 5] = core::array::from_fn(|i| r32(b, 12 + 4 * i));
        if p[4] > b.len() || p.windows(2).any(|w| w[0] >= w[1]) {
            return None;
        }
        Some(Letra { b, p, n: r16(b, p[0]) as usize, alto: r16(b, p[0] + 2) as i32 })
    }

    pub fn menus(&self) -> &'static [u8] {
        &self.b[self.p[2]..self.p[3]]
    }

    /// BtlMenu_GetItemText.
    pub fn texto(&self, n: usize) -> &'static str {
        let t = &self.b[self.p[3]..self.p[4]];
        if n >= r16(t, 0) as usize {
            return "";
        }
        let r = &t[(r16(t, 4 + 2 * n) as usize).min(t.len())..];
        let fin = r.iter().position(|&c| c == 0).unwrap_or(0);
        core::str::from_utf8(&r[..fin]).unwrap_or("")
    }

    /// Font_FindGlyph.
    pub fn glifo(&self, c: char) -> Option<Glifo> {
        // el espacio que no separa es un espacio
        let c = if c == '\u{A0}' { ' ' } else { c } as u32;
        let t = self.p[0] + 4;
        buscar(&self.b[t..(t + 6 * self.n).min(self.b.len())], c, 0)
            .or_else(|| unsafe { *(&raw const EXTRAS) }.iter().enumerate().find_map(|(k, e)| buscar(e, c, k + 1)))
    }

    /// Font_MeasureLine: cada letra se trunca por separado.
    pub fn ancho(&self, s: &str, esc: f32) -> i32 {
        s.chars().filter_map(|c| self.glifo(c)).map(|g| (g.w as f32 * esc) as i32).sum()
    }

    /// Font_FitScale: la primera escala, de 0.01 en 0.01 hacia abajo, con la que cabe en `tope`.
    pub fn encaja(&self, s: &str, tope: i32) -> f32 {
        let mut e = 1.0f32;
        while e > 0.01 && self.ancho(s, e) >= tope {
            e -= 0.01;
        }
        e
    }

    /// FontIcon_Find: el botón con el que empieza `s`, el de más letras.
    pub fn boton(&self, s: &str) -> Option<Boton> {
        let t = self.p[1];
        let mut mejor: Option<Boton> = None;
        for i in 0..r16(self.b, t) as usize {
            let o = t + 4 + 12 * i;
            let nombre = [r16(self.b, o), r16(self.b, o + 2), r16(self.b, o + 4)];
            let n = nombre.iter().position(|&c| c == 0).unwrap_or(3);
            let es = s.chars().chain("\0\0\0".chars()).zip(&nombre[..n]).all(|(a, &b)| a as u32 == b as u32);
            if es && mejor.is_none_or(|m| m.letras < n) {
                let q = |k: usize| self.b[o + 6 + k] as i32;
                mejor = Some(Boton { letras: n, tex: q(0) as usize, celda: q(1), avance: q(2), fotogramas: q(3).max(1),
                    cuentas: [q(4), q(5)] });
            }
        }
        mejor
    }
}

impl Boton {
    /// FontIcon_GetFrame: `reloj`, en actualizaciones de 30 Hz.
    pub fn fotograma(&self, reloj: i32) -> i32 {
        if self.fotogramas < 2 {
            return 0;
        }
        (reloj % (self.cuentas[0] + self.cuentas[1]).max(1) >= self.cuentas[0]) as i32
    }
}

/// Un archivo pequeño para las pruebas: las letras A y B (10 de ancho), la C con otra paleta (7), el espacio (9), y los
/// botones ○ y «Ｌ２»; un texto, y los menús que se le den.
#[cfg(test)]
pub fn de_prueba(menus: &[u8]) -> Letra {
    let w = |v: &mut Vec<u8>, l: &[u16]| l.iter().for_each(|x| v.extend(x.to_le_bytes()));
    let (mut g, mut b, mut t) = (vec![], vec![], vec![]);
    w(&mut g, &[4, 20, 32, 9 << 10, 0, 65, 20 | 10 << 10, 17 << 10, 66, 40 | 10 << 10, 17 << 10, 67, 7 << 10 | 1 << 15, 17 << 10]);
    w(&mut b, &[2, 0, 0x25CB, 0, 0]);
    b.extend([61, 32, 20, 2, 3, 3]);
    w(&mut b, &[0xFF2C, 0xFF12, 0]);
    b.extend([66, 32, 29, 1, 0, 0]);
    w(&mut t, &[1, 0, 6]);
    t.extend(b"AB CA\0");
    let mut s = b"MBAT\x01\0\0\0\x20\0\0\0".to_vec();
    let mut pos = 32u32;
    for p in [&g[..], &b[..], menus, &t[..]] {
        s.extend(pos.to_le_bytes());
        pos += p.len() as u32;
    }
    s.extend(pos.to_le_bytes());
    s.resize(32, 0);
    for p in [&g[..], &b[..], menus, &t[..]] {
        s.extend(p);
    }
    Letra::de(Box::leak(s.into_boxed_slice())).unwrap()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn letras_y_botones() {
        let l = de_prueba(&[0, 0]);
        assert_eq!((l.alto, l.texto(0), l.texto(1)), (20, "AB CA", ""));
        assert_eq!(l.glifo('C'), Some(Glifo { u: 0, v: 0, w: 7, h: 17, pal: 1, hoja: 0 }));
        assert_eq!(l.glifo('\u{A0}'), l.glifo(' '));
        assert_eq!(buscar(&[0x3F, 4, 3, 4 | 0x80, 5, 0x50], 0x43F, 2), Some(Glifo { u: 3, v: 5, w: 1, h: 20, pal: 1, hoja: 2 }));
        assert_eq!((l.glifo('?'), l.ancho("AB CA", 1.0), l.ancho("AB CA", 0.95)), (None, 46, 41));
        assert_eq!(l.encaja("AB CA", 47), 1.0);
        assert!((l.encaja("AB CA", 42) - 0.99).abs() < 0.001); // 9 + 9 + 8 + 6 + 9
        let b = l.boton("Ｌ２＋○").unwrap();
        assert_eq!((b.letras, b.avance, b.fotograma(9)), (2, 29, 0));
        let c = l.boton("○").unwrap();
        assert_eq!([0, 2, 3, 5, 6].map(|t| c.fotograma(t)), [0, 0, 1, 1, 0]);
        assert_eq!(l.boton("Ｌ"), None);
    }
}
