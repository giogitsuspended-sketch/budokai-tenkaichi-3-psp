//! Las repeticiones: BtlReplay_* (src/battle/btl_replay.c) y BattleReplay_* (battle_load.c).
//!
//! Como en el juego, no se graba la pelea sino los botones, y al verla se vuelve a pelear con ellos. El juego guarda los de los dos
//! lados en cada actualización; aquí, los del luchador 1 en cada paso de 60 Hz: al rival lo lleva la consola y, con el mismo azar,
//! decide otra vez lo mismo. Con ellos va lo único que depende de la máquina: en qué paso estaba leído el modelo que se había pedido
//! (una forma, un compañero, la ropa rota). Al verla no se adelanta: si aún no está leído, la pelea espera (`espera`).
//!
//! El bloque ocupa lo mismo que BtlReplayData (0x1A5F0) y viaja en su sitio: el menú lo guarda y lo carga con el código original sin
//! mirar dentro. Los pasos seguidos iguales van juntos. Cada 32 pasos se apunta una suma de los dos luchadores: si al verla no sale la
//! misma, la pelea ya no es la que se grabó y queda en el registro.
//!
//! Escrito por Claude para mofazz.

use crate::batalla::Entrada;
use crate::red::protocolo::Suma;
use crate::registro;

pub const TAM: usize = 0x1A5F0;
const VERSION: u32 = 1;
/// Cabecera: "BT3V", versión, programa, semilla, pasos, bytes usados, banderas y suma de todo lo de detrás.
const SUMAS: usize = 0x20;
const CADA: u32 = 32;
const N_SUMAS: usize = 1024;
const DATOS: usize = SUMAS + 2 * N_SUMAS;
const MAX_PASOS: u32 = CADA * N_SUMAS as u32;

/// Lo que acompaña a los botones en cada paso.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Lectura {
    /// La forma o el compañero pedidos están leídos (`tr_listo` y `relevo.listo`).
    pub modelo: bool,
    /// Y la ropa rota (`ropa_lista`).
    pub ropa: bool,
}

/// Un paso: los botones (24 bits, `bit::*` y las dos lecturas) y la palanca.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Cuadro {
    bits: u32,
    s: [i8; 2],
}

const LEIDO: u32 = 1 << 20;
const VESTIDO: u32 = 1 << 21;
const NADA: Cuadro = Cuadro { bits: 0, s: [0; 2] };

fn cuadro(e: &Entrada, l: Lectura) -> Cuadro {
    let b = [e.dash, e.guardia, e.carga, e.subir, e.bajar, e.rush, e.blast, e.blast_p, e.fijar_p, e.transformar_p, e.fusion_p, e.relevo_p,
        e.miembro > 0, e.miembro < 0, e.camara_p];
    let bits = b.iter().enumerate().fold(0, |a, (i, &x)| a | (x as u32) << i);
    let q = |x: f32| {
        let v = x * 127.0;
        (if v < 0.0 { v - 0.5 } else { v + 0.5 }) as i32 as i8
    };
    Cuadro { bits: bits | if l.modelo { LEIDO } else { 0 } | if l.ropa { VESTIDO } else { 0 }, s: [q(e.sx.clamp(-1.0, 1.0)), q(e.sy.clamp(-1.0, 1.0))] }
}

fn entrada(c: Cuadro) -> (Entrada, Lectura) {
    let b = |i: u32| c.bits >> i & 1 != 0;
    (Entrada { sx: c.s[0] as f32 / 127.0, sy: c.s[1] as f32 / 127.0, dash: b(0), guardia: b(1), carga: b(2), subir: b(3), bajar: b(4), rush: b(5),
        blast: b(6), blast_p: b(7), fijar_p: b(8), transformar_p: b(9), fusion_p: b(10), relevo_p: b(11), miembro: b(12) as i8 - b(13) as i8,
        camara_p: b(14) },
        Lectura { modelo: c.bits & LEIDO != 0, ropa: c.bits & VESTIDO != 0 })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modo {
    /// Esta pelea no se graba.
    Nada,
    Graba,
    /// BattleReplay_IsActive.
    Ve,
}

pub struct Repeticion {
    pub modo: Modo,
    /// Lo que hará la pelea que empiece ahora.
    pide: Modo,
    /// La trajo el menú (BattleReplay_IsLoaded).
    pub cargada: bool,
    /// Hay una pelea entera en el bloque.
    entera: bool,
    /// BtlReplayViewer.side: el lado desde el que se mira.
    pub lado: i32,
    /// gBtlReplayHudMode: 0 solo el rótulo, 1 todo y la marca, 2 nada. No vuelve a 0 de una a otra.
    hud: i32,
    pub n: u32,
    total: u32,
    pos: usize,
    /// El paso que se repite y cuántas veces más.
    c: Cuadro,
    quedan: u32,
    separada: bool,
    b: [u8; TAM],
}

static mut R: Repeticion = Repeticion::NUEVA;

pub fn rep() -> &'static mut Repeticion {
    unsafe { &mut *(&raw mut R) }
}

/// A la pelea la ha traído el menú, que es quien sabe guardarlas.
static mut CON_MENU: bool = false;

pub fn con_menu() -> bool {
    unsafe { CON_MENU }
}

pub fn hay_menu() {
    unsafe { CON_MENU = true }
}

/// Se está viendo una.
pub fn viendo() -> bool {
    unsafe { (*(&raw const R)).modo == Modo::Ve }
}

impl Repeticion {
    const NUEVA: Repeticion = Repeticion { modo: Modo::Nada, pide: Modo::Graba, cargada: false, entera: false, lado: 0, hud: 0, n: 0, total: 0, pos: DATOS,
        c: NADA, quedan: 0, separada: false, b: [0; TAM] };

    fn rd(&self, o: usize) -> u32 {
        u32::from_le_bytes([self.b[o], self.b[o + 1], self.b[o + 2], self.b[o + 3]])
    }

    fn wr(&mut self, o: usize, v: u32) {
        self.b[o..o + 4].copy_from_slice(&v.to_le_bytes());
    }

    fn comprobacion(&self) -> u32 {
        self.b[SUMAS..].chunks_exact(4).fold(Suma::NUEVA, |s, c| s.mas(u32::from_le_bytes([c[0], c[1], c[2], c[3]]))).0
    }

    /// El bloque que ha dejado el menú: la próxima pelea lo reproduce. Falso si no es de los de aquí.
    pub fn de_archivo(&mut self) -> bool {
        let (total, usados) = (self.rd(0x10), self.rd(0x14) as usize);
        let vale = &self.b[..4] == b"BT3V" && self.rd(4) == VERSION && total > 0 && total <= MAX_PASOS && (DATOS..=TAM).contains(&usados)
            && self.comprobacion() == self.rd(0x1C);
        (self.entera, self.cargada) = (vale, vale);
        self.pide = if vale { Modo::Ve } else { Modo::Graba };
        vale
    }

    /// La grabó este mismo programa: con otro, los mismos botones dan otra pelea.
    pub fn es_de(&self, programa: u32) -> bool {
        self.rd(8) == programa
    }

    /// BattleReplay_SetActive: qué hace la pelea que viene.
    pub fn pedir(&mut self, ver: bool) {
        self.pide = if ver && self.entera { Modo::Ve } else { Modo::Graba };
    }

    /// Se puede ver y guardar la pelea que acaba de terminar.
    pub fn hay(&self) -> bool {
        self.entera
    }

    pub fn bloque(&self) -> &[u8] {
        &self.b
    }

    pub fn bloque_mut(&mut self) -> &mut [u8] {
        &mut self.b
    }

    /// BtlReplay_Rewind: empieza una pelea. `cabe`: es de las que tienen repetición (modo 0, BTL_MODE_VERSUS). Devuelve su semilla.
    pub fn empezar(&mut self, cabe: bool, programa: u32, azar: u32) -> u32 {
        self.modo = if cabe { self.pide } else { Modo::Nada };
        (self.n, self.pos, self.c, self.quedan, self.separada, self.lado) = (0, DATOS, NADA, 0, false, 0);
        match self.modo {
            Modo::Ve => {
                self.total = self.rd(0x10);
                self.rd(0xC)
            }
            Modo::Graba => {
                (self.entera, self.cargada, self.total) = (false, false, 0);
                self.b[..DATOS].fill(0);
                self.b[..4].copy_from_slice(b"BT3V");
                (self.wr(4, VERSION), self.wr(8, programa), self.wr(0xC, azar));
                azar
            }
            Modo::Nada => azar,
        }
    }

    /// BtlReplay_UpdateViewer.
    pub fn mirar(&mut self, lado: i32, hud: i32) {
        self.lado = (self.lado + lado).rem_euclid(2);
        self.hud = (self.hud + hud).rem_euclid(3);
    }

    pub fn sin_hud(&self) -> bool {
        self.modo == Modo::Ve && self.hud != 1
    }

    /// El modo del HUD que enseña solo el logotipo del juego (Hud_Draw, replayMode 0).
    pub fn con_rotulo(&self) -> bool {
        self.modo == Modo::Ve && self.hud == 0
    }

    /// Al llegar al menú del resultado: el bloque queda entero.
    #[inline(never)]
    pub fn cerrar(&mut self) {
        if self.modo == Modo::Graba && !self.entera && self.n > 0 {
            self.soltar();
            self.total = self.n;
            let fin = self.pos;
            self.b[fin..].fill(0);
            (self.wr(0x10, self.n), self.wr(0x14, fin as u32));
            let s = self.comprobacion();
            self.wr(0x1C, s);
            self.entera = true;
            let mut n = [[0u8; 24]; 2];
            let [a, b] = &mut n;
            registro::linea(&[b"repeticion: ", registro::num(self.total as i64, a), b" pasos, ", registro::num(fin as i64, b), b" bytes"]);
        }
    }

    /// Escribe lo que se venía repitiendo: un octeto con cuántas veces (6 bits) y si lleva botones (3 octetos) y palanca (2).
    fn soltar(&mut self) {
        if self.quedan == 0 {
            return;
        }
        let c = self.c;
        let p = self.pos;
        self.b[p] = (self.quedan - 1) as u8 | if c.bits != 0 { 0x40 } else { 0 } | if c.s != [0; 2] { 0x80 } else { 0 };
        self.pos += 1;
        if c.bits != 0 {
            let q = self.pos;
            self.b[q..q + 3].copy_from_slice(&c.bits.to_le_bytes()[..3]);
            self.pos += 3;
        }
        if c.s != [0; 2] {
            let q = self.pos;
            (self.b[q], self.b[q + 1]) = (c.s[0] as u8, c.s[1] as u8);
            self.pos += 2;
        }
        self.quedan = 0;
    }

    fn siguiente(&mut self) -> Option<Cuadro> {
        if self.n >= self.total {
            return None;
        }
        if self.quedan == 0 {
            let x = *self.b.get(self.pos)?;
            self.quedan = (x & 0x3F) as u32 + 1;
            self.c = NADA;
            self.pos += 1;
            if x & 0x40 != 0 {
                let d = self.b.get(self.pos..self.pos + 3)?;
                self.c.bits = u32::from_le_bytes([d[0], d[1], d[2], 0]);
                self.pos += 3;
            }
            if x & 0x80 != 0 {
                let d = self.b.get(self.pos..self.pos + 2)?;
                self.c.s = [d[0] as i8, d[1] as i8];
                self.pos += 2;
            }
        }
        Some(self.c)
    }

    /// Los próximos `pasos` ya tenían leído el modelo: quien la ve tiene que tenerlo también antes de darlos.
    #[inline(never)]
    pub fn espera(&self, pasos: u32) -> bool {
        if self.modo != Modo::Ve {
            return false;
        }
        let (mut pos, mut quedan, mut c, mut n) = (self.pos, self.quedan, self.c, self.n);
        for _ in 0..pasos {
            if n >= self.total {
                return false;
            }
            if quedan == 0 {
                let Some(&x) = self.b.get(pos) else { return false };
                quedan = (x & 0x3F) as u32 + 1;
                c.bits = if x & 0x40 != 0 { self.b.get(pos + 1..pos + 4).map_or(0, |d| u32::from_le_bytes([d[0], d[1], d[2], 0])) } else { 0 };
                pos += 1 + if x & 0x40 != 0 { 3 } else { 0 } + if x & 0x80 != 0 { 2 } else { 0 };
            }
            if c.bits & LEIDO != 0 {
                return true;
            }
            (quedan, n) = (quedan - 1, n + 1);
        }
        false
    }

    /// BtlReplay_Record o BtlReplay_Play: un paso de los luchadores. `suma`: cómo están antes de darlo. None: la repetición se ha
    /// acabado (BTL_REPLAY_END).
    pub fn paso(&mut self, e: Entrada, l: Lectura, suma: impl FnOnce() -> u32) -> Option<(Entrada, Lectura)> {
        if self.modo == Modo::Nada || self.modo == Modo::Graba && self.entera {
            return Some((e, l));
        }
        let o = SUMAS + 2 * (self.n / CADA) as usize;
        let toca = self.n % CADA == 0 && o < DATOS;
        let r = match self.modo {
            Modo::Ve => {
                let c = self.siguiente()?;
                self.quedan -= 1;
                if toca && !self.separada {
                    let s = suma();
                    if (s ^ s >> 16) as u16 != u16::from_le_bytes([self.b[o], self.b[o + 1]]) {
                        self.separada = true;
                        let mut n = [0u8; 24];
                        registro::linea(&[b"repeticion: SE SEPARA en el paso ", registro::num(self.n as i64, &mut n)]);
                    }
                }
                entrada(c)
            }
            _ => {
                let c = cuadro(&e, l);
                // sin sitio: hasta aquí llega (el juego levanta BTL_REPLAY_END)
                if self.n >= MAX_PASOS || self.pos + 12 > TAM {
                    self.cerrar();
                    return Some((e, l));
                }
                if self.quedan == 64 || c != self.c {
                    self.soltar();
                }
                (self.c, self.quedan) = (c, self.quedan + 1);
                if toca {
                    let s = suma();
                    self.b[o..o + 2].copy_from_slice(&((s ^ s >> 16) as u16).to_le_bytes());
                }
                // lo que se usa es lo que se ha guardado, con la palanca a su resolución
                entrada(c)
            }
        };
        self.n += 1;
        Some(r)
    }

    /// Al acabar de verla, para el registro.
    pub fn fin(&self) {
        let mut n = [[0u8; 24]; 2];
        let [a, b] = &mut n;
        registro::linea(&[b"repeticion: vista, paso ", registro::num(self.n as i64, a), b" de ", registro::num(self.total as i64, b),
            if self.separada { b", SEPARADA" } else { b", igual" }]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate std;
    use std::boxed::Box;
    use std::vec::Vec;

    fn nueva() -> Box<Repeticion> {
        let mut v = Box::new(Repeticion::NUEVA);
        v.pedir(false);
        v
    }

    /// Una pelea de botones al azar, con ratos quietos y la palanca moviéndose.
    fn pelea(n: usize) -> Vec<(Entrada, Lectura)> {
        let mut s = 77u32;
        let mut az = || {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            s
        };
        let mut c = NADA;
        (0..n).map(|_| {
            if az() % 9 == 0 {
                c = Cuadro { bits: az() & 0x3FFF & !(3 << 12) | (az() % 3) << 12, s: [az() as i8 / 2, az() as i8 / 2] };
            } else if az() % 5 == 0 {
                c.s[0] = az() as i8 / 2;
            } else if az() % 40 == 0 {
                c = NADA;
            }
            c.bits = c.bits & 0x3FFF | (az() % 50 == 0) as u32 * LEIDO | VESTIDO;
            entrada(c)
        }).collect()
    }

    #[test]
    fn ida_y_vuelta() {
        let p = pelea(9000);
        let mut r = nueva();
        assert_eq!(r.empezar(true, 5, 0xABCD), 0xABCD);
        for (i, (e, l)) in p.iter().enumerate() {
            let (a, m) = r.paso(*e, *l, || i as u32 * 7).unwrap();
            assert_eq!((cuadro(&a, m), a.sx), (cuadro(e, *l), e.sx));
        }
        r.cerrar();
        assert!(r.hay() && r.pos < TAM);
        // por el menú: solo el bloque
        let mut v = nueva();
        v.bloque_mut().copy_from_slice(r.bloque());
        assert!(v.de_archivo() && v.cargada);
        assert_eq!(v.empezar(true, 5, 1), 0xABCD);
        for (i, (e, l)) in p.iter().enumerate() {
            let hay = p[i..(i + 2).min(p.len())].iter().any(|x| x.1.modelo);
            assert_eq!(v.espera(2), hay, "{i}");
            let (a, m) = v.paso(Entrada::default(), Lectura::default(), || i as u32 * 7).unwrap();
            assert_eq!((cuadro(&a, m), a.sy), (cuadro(e, *l), e.sy), "{i}");
        }
        assert!(!v.separada && v.paso(Entrada::default(), Lectura::default(), || 0).is_none());
        // otra vez, y con una pelea que no es la misma
        v.pedir(true);
        v.empezar(true, 5, 1);
        for i in 0..40 {
            v.paso(Entrada::default(), Lectura::default(), || if i < 20 { 0 } else { 1 });
        }
        assert!(v.separada);
    }

    #[test]
    fn estropeada_y_llena() {
        let mut r = nueva();
        r.empezar(true, 0, 1);
        assert!(!r.hay());
        // la palanca sin parar quieta: 6 octetos por paso, y se cierra sola al llenarse
        for i in 0..40000u32 {
            let c = Cuadro { bits: 1 + (i & 1), s: [(i % 100) as i8, 3] };
            let (e, l) = entrada(c);
            assert!(r.paso(e, l, || 0).is_some());
        }
        assert!(r.hay() && r.n > 17000 && r.pos <= TAM);
        r.b[DATOS + 50] ^= 1;
        assert!(!r.de_archivo() && !r.hay());
        r.pedir(true);
        r.empezar(true, 0, 9);
        assert_eq!(r.modo, Modo::Graba);
        r.empezar(false, 0, 9);
        assert_eq!(r.modo, Modo::Nada);
    }
}
