//! Brillo de los peleadores (ObjGlow_Draw y GfxPost_DrawGlow, sys/gfxm_a.c): el resplandor dorado del Super Saiyan. Cada
//! textura del modelo tiene un peso (assets/brillos.bin, export_psp_brillos.py); el cuadro por ese peso (0x80 = 1), solo
//! en los píxeles del peleador, se reduce, se difumina y se suma al cuadro. Va tras el contorno y antes de los efectos
//! (BtlObj_BeginDraw, battle/btl_obj.c).
//!
//! En el juego el número de cada píxel (casilla + fila × 15) está en el alfa del cuadro. Aquí el alfa lleva de qué peleador es
//! (`celshading::alfa_objeto`, bits 6 y 7), el código de su textura (bits 1 a 5) y la marca de la línea ya oscurecida (bit 0). Las
//! texturas del mismo peso tienen códigos seguidos con el principio común, así una prueba de alfa con máscara las coge
//! todas; las de casillas distintas, códigos distintos, y entre ellas va una línea del contorno completo
//! (`celshading_ge::contorno`). La pasada del GE está en `brillo_ge.rs`.

/// Texturas por traje de brillos.bin.
pub const TEX: usize = 32;
/// Bits del alfa que dicen de qué peleador es el píxel, y los que además dicen que el contorno no lo ha tocado.
pub const MASCARA_OBJETO: i32 = 0xC0;
pub const MASCARA_SIN_NIVEL: i32 = 0xC1;
/// Códigos de textura por peleador (5 bits). El traje que más pide necesita 24.
pub const CODIGOS: usize = 32;
/// Peso de todas las texturas con el resplandor del movimiento rápido (petición 4, BTL_OBJ_FLAG_COLOR_C: BtlObjState.unkDC, el quinto valor
/// de BtlObj_SetColorPreset, igual en todas sus filas).
pub const RESPLANDOR: u8 = 65;

/// Las texturas de un modelo por casilla y por peso (assets/casillas.bin y brillos.bin), hecho al cargarlo.
#[derive(Clone, Copy)]
pub struct Texturas {
    /// Orden de la casilla de cada textura entre las de su peso, y entre todas.
    en_peso: [u8; TEX],
    en_todo: [u8; TEX],
    /// (peso, casillas distintas), y las distintas en total.
    cuentas: [(u8, u8); 8],
    total: u8,
}

impl Texturas {
    pub fn nuevas(casillas: &[u8; TEX], pesos: &[u8; TEX], ntex: usize) -> Texturas {
        let n = ntex.min(TEX);
        let mut t = Texturas { en_peso: [0; TEX], en_todo: [0; TEX], cuentas: [(0, 0); 8], total: 0 };
        for i in 0..n {
            // la casilla vista antes repite su orden
            if let Some(j) = (0..i).find(|&j| casillas[j] == casillas[i]) {
                (t.en_peso[i], t.en_todo[i]) = (t.en_peso[j], t.en_todo[j]);
                continue;
            }
            t.en_todo[i] = t.total;
            t.total += 1;
            if let Some(c) = t.cuentas.iter_mut().find(|c| c.1 == 0 || c.0 == pesos[i]) {
                c.0 = pesos[i];
                t.en_peso[i] = c.1;
                c.1 += 1;
            }
        }
        t
    }
}

/// Códigos `base..base + tam` (potencia de 2, `base` múltiplo de `tam`) de las texturas con el mismo peso.
#[derive(Clone, Copy)]
struct Grupo {
    peso: u8,
    base: u8,
    tam: u8,
}

/// Los códigos que usa un peleador (y su partner) en este cuadro. El peso 0 es "sin brillo".
#[derive(Clone, Copy)]
pub struct Niveles {
    g: [Grupo; 8],
    n: usize,
    libre: usize,
}

impl Niveles {
    pub const fn nuevo() -> Niveles {
        Niveles { g: [Grupo { peso: 0, base: 0, tam: 0 }; 8], n: 0, libre: 0 }
    }
    /// Sitio para `cuantas` casillas de peso `peso`; con menos si no cabe.
    fn poner(&mut self, peso: u8, cuantas: usize) {
        let mut tam = cuantas.clamp(1, CODIGOS).next_power_of_two();
        while tam > 0 {
            let base = self.libre.next_multiple_of(tam);
            if base + tam <= CODIGOS && self.n < self.g.len() {
                self.g[self.n] = Grupo { peso, base: base as u8, tam: tam as u8 };
                self.n += 1;
                self.libre = base + tam;
                return;
            }
            tam /= 2;
        }
    }
    /// Los códigos de un modelo entero; `un_peso`: todas sus texturas con ese peso. Solo para el primero que se dibuja: el
    /// partner usa los que queden (`codigo`).
    pub fn reservar(&mut self, t: &Texturas, un_peso: Option<u8>) {
        if self.n > 0 {
            return;
        }
        if let Some(p) = un_peso {
            self.poner(p, t.total as usize);
            return;
        }
        // de más a menos: así no quedan huecos
        for tam in (0..6).rev().map(|k| 1usize << k) {
            for c in t.cuentas.iter().filter(|c| c.1 > 0 && (c.1 as usize).next_power_of_two() == tam) {
                self.poner(c.0, c.1 as usize);
            }
        }
    }
    /// Código (0..31) de la textura `i` con el peso `peso`. `un_peso` como en `reservar`.
    pub fn codigo(&mut self, t: &Texturas, i: usize, peso: u8, un_peso: bool) -> u8 {
        if !self.g[..self.n].iter().any(|g| g.peso == peso) {
            self.poner(peso, 1);
        }
        let orden = if un_peso { &t.en_todo } else { &t.en_peso }.get(i).copied().unwrap_or(0);
        // sin sitio para su peso, el del más parecido
        self.g[..self.n].iter().min_by_key(|g| g.peso.abs_diff(peso)).map_or(0, |g| g.base + orden % g.tam)
    }
    /// (primer código, máscara del alfa, peso) de cada peso con brillo.
    pub fn usados(&self) -> impl Iterator<Item = (u8, i32, u8)> + '_ {
        self.g[..self.n].iter().filter(|g| g.peso != 0)
            .map(|g| (g.base, MASCARA_OBJETO | ((CODIGOS as i32 - g.tam as i32) << 1), g.peso))
    }
    pub fn hay(&self) -> bool {
        self.usados().next().is_some()
    }
}

/// Alfa (stencil) de un píxel del peleador `lado` con el código `c`.
pub fn alfa(lado: usize, c: u8) -> u8 {
    crate::celshading::alfa_objeto(lado) | (c & 31) << 1
}

/// Color de vértice que deja `peso` / 0x80 de la textura repartido en `n` muestras.
pub fn gris(peso: u8, n: u32) -> u32 {
    let c = (peso as u32 * 255 + 64 * n) / (128 * n);
    0xff00_0000 | c.min(255) * 0x01_0101
}

/// Rectángulo de pantalla del resplandor de los de `rects`: su unión con `margen` px más, dentro de la pantalla.
pub fn zona(rects: impl Iterator<Item = [i32; 4]>, margen: i32) -> Option<[i32; 4]> {
    let r = rects.reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])?;
    let r = [(r[0] - margen).max(0), (r[1] - margen).max(0), (r[2] + margen).min(480), (r[3] + margen).min(272)];
    (r[0] < r[2] && r[1] < r[3]).then_some(r)
}
