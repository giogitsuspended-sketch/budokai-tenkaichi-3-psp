//! La barra de «Debug Info» de los ajustes de la PSP: `FPS 060 (14.2 ms)  RAM 22.5/24.0 MB  HEAP 3.40/7.90 MB` en una línea arriba a la
//! izquierda, como la de ps2rc (medida en su captura): 11 píxeles de alto, negro al 69 % y la letra msx de pspsdk desde (2, 2). Los milisegundos son lo que tarda el cuadro (lo mayor de CPU y GE: trabajan a la vez); RAM, toda la del
//! usuario; HEAP, lo pedido al sistema de lo que quedaba libre al arrancar. La misma del menú (MenuPSP/Logic/psp/depura.c).
//! Cada número ocupa siempre lo mismo, tres cifras (`tres`): si no, al perder una se corría todo lo de su derecha.
//! Claude para mofazz.

/// Milésimas con tres cifras y siempre cuatro letras: `1.68`, `16.8`, ` 168`. Con microsegundos salen milisegundos.
pub fn tres(milesimas: u32) -> [u8; 4] {
    let d = |x: u32| b'0' + (x % 10) as u8;
    match milesimas {
        0..=9_994 => {
            let x = (milesimas + 5) / 10;
            [d(x / 100), b'.', d(x / 10), d(x)]
        }
        9_995..=99_949 => {
            let x = (milesimas + 50) / 100;
            [d(x / 100), d(x / 10), b'.', d(x)]
        }
        _ => {
            let x = (milesimas / 1000).min(999);
            [b' ', d(x / 100), d(x / 10), d(x)]
        }
    }
}

/// Una cuenta con tres cifras y ceros delante (999 como mucho).
pub fn cuenta(x: u32) -> [u8; 3] {
    let x = x.min(999);
    [b'0' + (x / 100) as u8, b'0' + (x / 10 % 10) as u8, b'0' + (x % 10) as u8]
}

/// KB a milésimas de MB, para `tres`.
pub fn mb(kb: u32) -> u32 {
    (kb as u64 * 1000 / 1024) as u32
}

/// Una fila de los contadores de pruebas (main.rs), terminada en 0: caben 59 letras de 8 píxeles.
pub struct Fila {
    pub letras: [u8; 60],
    n: usize,
}

impl Fila {
    pub const fn nueva() -> Fila {
        Fila { letras: [0; 60], n: 0 }
    }
    pub fn mas(&mut self, s: &[u8]) -> &mut Fila {
        for &c in s {
            if self.n < self.letras.len() - 1 {
                self.letras[self.n] = c;
                self.n += 1;
            }
        }
        self
    }
    /// Nombre y microsegundos, en milisegundos.
    pub fn ms(&mut self, s: &[u8], us: u32) -> &mut Fila {
        self.mas(s).mas(&tres(us))
    }
    /// Nombre y KB, en MB.
    pub fn mb(&mut self, s: &[u8], kb: u32) -> &mut Fila {
        self.mas(s).mas(&tres(mb(kb)))
    }
    pub fn cuenta(&mut self, s: &[u8], x: u32) -> &mut Fila {
        self.mas(s).mas(&cuenta(x))
    }
}

/// Un trozo de la línea y su color (ABGR).
pub struct Trozo {
    pub letras: [u8; 24],
    pub n: usize,
    pub color: u32,
}

impl Trozo {
    fn nuevo(color: u32) -> Trozo {
        Trozo { letras: [0; 24], n: 0, color }
    }
    fn letra(&mut self, c: u8) {
        if self.n < self.letras.len() {
            self.letras[self.n] = c;
            self.n += 1;
        }
    }
    fn texto(&mut self, s: &[u8]) {
        for &c in s {
            self.letra(c);
        }
    }
}

/// Las letras de la barra y su dibujo en la fuente msx de pspsdk (src/debug/font.c, BSD), la de pspDebugScreen: un byte por fila, bit
/// 7 = píxel izquierdo. graficos/texto.rs las pone en el sitio libre de su textura, a partir de la 128.
pub const LETRAS: [u8; 25] = *b"0123456789./()FPSRAMBHEms";
#[rustfmt::skip]
pub static DIBUJOS: [[u8; 8]; 25] = [
    [0x70, 0x88, 0x98, 0xA8, 0xC8, 0x88, 0x70, 0x00], // 0
    [0x20, 0x60, 0xA0, 0x20, 0x20, 0x20, 0xF8, 0x00], // 1
    [0x70, 0x88, 0x08, 0x10, 0x60, 0x80, 0xF8, 0x00], // 2
    [0x70, 0x88, 0x08, 0x30, 0x08, 0x88, 0x70, 0x00], // 3
    [0x10, 0x30, 0x50, 0x90, 0xF8, 0x10, 0x10, 0x00], // 4
    [0xF8, 0x80, 0xE0, 0x10, 0x08, 0x10, 0xE0, 0x00], // 5
    [0x30, 0x40, 0x80, 0xF0, 0x88, 0x88, 0x70, 0x00], // 6
    [0xF8, 0x88, 0x10, 0x20, 0x20, 0x20, 0x20, 0x00], // 7
    [0x70, 0x88, 0x88, 0x70, 0x88, 0x88, 0x70, 0x00], // 8
    [0x70, 0x88, 0x88, 0x78, 0x08, 0x10, 0x60, 0x00], // 9
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x60, 0x60, 0x00], // .
    [0x00, 0x00, 0x08, 0x10, 0x20, 0x40, 0x80, 0x00], // /
    [0x10, 0x20, 0x40, 0x40, 0x40, 0x20, 0x10, 0x00], // (
    [0x40, 0x20, 0x10, 0x10, 0x10, 0x20, 0x40, 0x00], // )
    [0xF8, 0x80, 0x80, 0xF0, 0x80, 0x80, 0x80, 0x00], // F
    [0xF0, 0x88, 0x88, 0xF0, 0x80, 0x80, 0x80, 0x00], // P
    [0x70, 0x88, 0x80, 0x70, 0x08, 0x88, 0x70, 0x00], // S
    [0xF0, 0x88, 0x88, 0xF0, 0xA0, 0x90, 0x88, 0x00], // R
    [0x20, 0x50, 0x88, 0x88, 0xF8, 0x88, 0x88, 0x00], // A
    [0x88, 0xD8, 0xA8, 0xA8, 0x88, 0x88, 0x88, 0x00], // M
    [0xF0, 0x48, 0x48, 0x70, 0x48, 0x48, 0xF0, 0x00], // B
    [0x88, 0x88, 0x88, 0xF8, 0x88, 0x88, 0x88, 0x00], // H
    [0xF8, 0x80, 0x80, 0xF0, 0x80, 0x80, 0xF8, 0x00], // E
    [0x00, 0x00, 0xD0, 0xA8, 0xA8, 0xA8, 0xA8, 0x00], // m
    [0x00, 0x00, 0x78, 0x80, 0xF0, 0x08, 0xF0, 0x00], // s
];

/// La letra `c` de la línea con la fuente msx.
pub fn msx(c: u8) -> u8 {
    LETRAS.iter().position(|&l| l == c).map_or(c, |i| 128 + i as u8)
}

/// Lo normal en una pelea son 30 FPS: verde; amarillo desde 25 para abajo y rojo por debajo de 15 (0: aún no se ha medido). En el menú, que
/// va a 60, los límites son 55 y 30 (depura.c).
fn color_fps(fps: u32) -> u32 {
    match fps {
        0 | 26.. => 0xFF40FF40,
        15.. => 0xFF40FFFF,
        _ => 0xFF4040FF,
    }
}

/// `us`: microsegundos del cuadro. Lo demás, en KB.
pub fn linea(fps: u32, us: u32, ram: u32, ram_total: u32, heap: u32, heap_total: u32) -> [Trozo; 3] {
    let mut a = Trozo::nuevo(color_fps(fps));
    a.texto(b"FPS ");
    a.texto(&cuenta(fps));
    a.texto(b" (");
    a.texto(&tres(us));
    a.texto(b" ms)");
    let mut b = Trozo::nuevo(0xFFFFFFFF);
    b.texto(b"RAM ");
    b.texto(&tres(mb(ram)));
    b.letra(b'/');
    b.texto(&tres(mb(ram_total)));
    b.texto(b" MB");
    let mut c = Trozo::nuevo(0xFFFFC040);
    c.texto(b"HEAP ");
    c.texto(&tres(mb(heap)));
    c.letra(b'/');
    c.texto(&tres(mb(heap_total)));
    c.texto(b" MB");
    [a, b, c]
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn como_la_de_ps2rc() {
        let l = linea(60, 14230, 23040, 48742, 3482, 18330);
        let t: Vec<&str> = l.iter().map(|t| core::str::from_utf8(&t.letras[..t.n]).unwrap()).collect();
        assert_eq!(t, ["FPS 060 (14.2 ms)", "RAM 22.5/47.6 MB", "HEAP 3.40/17.9 MB"]);
    }

    #[test]
    fn los_numeros_no_cambian_de_ancho() {
        let t = |x| String::from_utf8(tres(x).to_vec()).unwrap();
        assert_eq!([0, 473, 1680, 9994, 9995, 16_840, 99_949, 99_950, 168_000, u32::MAX].map(t),
                   ["0.00", "0.47", "1.68", "9.99", "10.0", "16.8", "99.9", " 099", " 168", " 999"]);
        assert_eq!([0, 26, 365, 5000].map(cuenta), [*b"000", *b"026", *b"365", *b"999"]);
        let largo = |f, us, kb| linea(f, us, kb, 24576, kb, 8000).iter().map(|t| t.n).sum::<usize>();
        assert!([(5, 101_200, 900), (60, 900, 23_040), (0, 0, 0)].iter().all(|&(f, us, kb)| largo(f, us, kb) == largo(60, 14_200, 3000)));
        let mut f = Fila::nueva();
        f.mb(b"RAM", 21_324).ms(b" Car", 473).cuenta(b" Lis", 74).mas(&[b'x'; 80]);
        assert!(f.letras.starts_with(b"RAM20.8 Car0.47 Lis074xx") && f.letras[59] == 0);
    }

    #[test]
    fn el_color_avisa() {
        assert_eq!([60, 30, 26, 25, 15, 14].map(color_fps),
                   [0xFF40FF40, 0xFF40FF40, 0xFF40FF40, 0xFF40FFFF, 0xFF40FFFF, 0xFF4040FF]);
        assert!(b"FPS 60 (14.2 ms)RAM/HEAPMB".iter().all(|&c| c == b' ' || msx(c) >= 128));
    }
}
