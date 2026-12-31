//! Guiones de prueba (herramienta de depuración del port, no existe en el juego): si hay un `guion.txt` junto al EBOOT,
//! el combate se juega con sus entradas, actualización a actualización, y en `traza.txt` queda el estado de los dos
//! luchadores en cada una. Es la mitad del port del banco de pruebas de `Scripts/laboratorio_ps2` (la otra mitad mete
//! los mismos guiones en un savestate del juego original en PCSX2 y saca la misma traza), para compararlos.
//!
//! `guion.txt`, una orden por línea, todo en enteros:
//! - `P lado x y z yaw`: coloca al luchador (0 / 1) al empezar, en milímetros y décimas de grado (ejes del port);
//! - `J de a botones sx sy`: del cuadro `de` (incluido) al `a` (excluido), los botones (suma de `X`, ...) y la palanca
//!   (-100..100);
//! - `K de a botones sx sy`: lo mismo para el rival (modo agresivo: en vez de su IA);
//! - `G lado ki`: su ki al empezar;
//! - `B lado blast`: sus barras de Blast al empezar (100000 cada una);
//! - `V lado salud`: su vida al empezar (0 el jugador, solo en modo agresivo);
//! - `Y n lado salud`: cada n actualizaciones, su vida, si sigue en pie (para llegar pronto al final de una pelea larga);
//! - `I 1`: al jugador también lo lleva la IA (para recorrer un torneo entero sin nadie al mando);
//! - `O 1`: en la historia, la bola de dragón sale del primer objeto que la pueda esconder, y no una vez de cada ocho;
//! - `M lado`: empieza en Max Power con la barra llena;
//! - `F lado v`: con (1) o sin (0) el objetivo fijado al empezar;
//! - `C lado yaw s`: rumbo de su cámara al empezar, en décimas de grado (sin él, hacia el rival), y si s no es 0, en qué lado
//!   está (signo de cam->side en el port);
//! - `Q lado n valor`: el parámetro n (1 flags, 2 flags2, 3 flags3: BtlParam +0x10 / +0x14 / +0x18) de un lado;
//! - `S lado a b c`: por qué variante va cada tambaleo (`Rival::variante`: 0x9E / 0xA2, 0xA6 / 0xAA y 0xB5). El juego
//!   no las reinicia entre combates, y la postura decide si el siguiente golpe llega antes o después.
//! - `A n`: semilla del azar de los dos (la dispersión de los ki blasts y de las voleas) y de las IA: el juego reparte esos
//!   disparos al azar, y así se busca si alguna tirada da los mismos golpes que la grabada;
//! - `T n`: el contador de cuadros del combate al empezar (gBtlChars->frame, `# f` en la traza de la PS2): decide las
//!   variantes de los sonidos;
//! - `W a b`: actualizaciones que dura el bucle de la primera y la segunda transformación (en la PS2, lo que tarda el
//!   disco);
//! - `H n mixto`: en el cuadro n, fuerza el choque de los dos: el de golpes (0, acción 0xFA) o el de golpes seguidos (1, 0xFB, que
//!   en el juego solo piden los guiones de la historia: BtlFacade_ForceBoth111);
//! - `Z n`: en el cuadro n, como si la consola se durmiera un segundo (datos/dormir.rs);
//! - `N n`: cuadros que se registran.
//!
//! Un cuadro es una actualización del juego (30 Hz: dos pasos de la lógica).

use crate::batalla::Entrada;

pub const X: u32 = 1;
pub const O: u32 = 2;
pub const T: u32 = 4;
pub const S: u32 = 8;
pub const IZQUIERDA: u32 = 0x1000;
pub const DERECHA: u32 = 0x2000;
pub const L: u32 = 0x10;
pub const SUBIR: u32 = 0x20;
pub const BAJAR: u32 = 0x40;
pub const R: u32 = 0x80;
pub const SELECT: u32 = 0x100;

const MAX: usize = 64;

/// Un guion leído.
pub struct Guion {
    /// Posición (m) y rumbo (rad) de cada lado al empezar.
    pub pos: [Option<([f32; 3], f32)>; 2],
    ent: [[(i32, i32, u32, f32, f32); MAX]; 2],
    n_ent: [usize; 2],
    pub ki: [Option<i32>; 2],
    pub blast: [Option<i32>; 2],
    pub salud: [Option<i32>; 2],
    /// (cada cuántas actualizaciones, cuánta).
    pub vida: [Option<(i32, i32)>; 2],
    pub max_power: [bool; 2],
    pub piloto: bool,
    pub bola: bool,
    pub fijado: [Option<bool>; 2],
    /// Rumbo (rad) de la cámara de cada lado al empezar (`C lado grados×10`), del que salen las direcciones del stick.
    pub camara: [Option<f32>; 2],
    /// Signo del lado de la cámara al empezar (0: el que tenga).
    pub lado_camara: [i32; 2],
    /// Held flag 0xE (en vuelo) de cada lado al empezar (`E lado 0/1`); sin la orden, por la altura.
    pub vuelo: [Option<bool>; 2],
    pub semilla: Option<u32>,
    pub cuadro: Option<u32>,
    pub esperas: [u16; 2],
    pub variantes: [Option<[u32; 3]>; 2],
    pub flags: [[Option<u32>; 3]; 2],
    pub choque: Option<(i32, bool)>,
    pub duerme: Option<i32>,
    pub largo: i32,
    /// Cuadro (actualización) en curso; -1 antes de empezar.
    pub t: i32,
    antes: [u32; 2],
    /// Actualizaciones que lleva R3 pulsado.
    r3: [i32; 2],
}

impl Guion {
    /// Interpreta el texto; None si no trae cuadros.
    #[inline(never)]
    pub fn leer(txt: &[u8]) -> Option<Guion> {
        let mut g = Guion { pos: [None; 2], ent: [[(0, 0, 0, 0.0, 0.0); MAX]; 2], n_ent: [0; 2],
            ki: [None; 2], blast: [None; 2], salud: [None; 2], vida: [None; 2], max_power: [false; 2], piloto: false, bola: false, fijado: [None; 2],
            camara: [None; 2], lado_camara: [0; 2], vuelo: [None; 2], semilla: None, cuadro: None, esperas: [0; 2], variantes: [None; 2],
            flags: [[None; 3]; 2], choque: None, duerme: None, largo: 0, t: -1, antes: [0; 2], r3: [0; 2] };
        for l in txt.split(|c| *c == b'\n') {
            let mut v = [0i32; 5];
            let mut p = l.split(|c| matches!(*c, b' ' | b'\r' | b'\t')).filter(|x| !x.is_empty());
            let Some(orden) = p.next() else { continue };
            for (k, w) in p.take(5).enumerate() {
                v[k] = entero(w);
            }
            match orden {
                b"P" => {
                    let m = |x: i32| x as f32 * 0.001;
                    g.pos[(v[0] & 1) as usize] =
                        Some(([m(v[1]), m(v[2]), m(v[3])], (v[4] as f32 * 0.1) * core::f32::consts::PI / 180.0));
                }
                b"J" | b"K" => {
                    let l = (orden == b"K") as usize;
                    if g.n_ent[l] < MAX {
                        g.ent[l][g.n_ent[l]] = (v[0], v[1], v[2] as u32, v[3] as f32 * 0.01, v[4] as f32 * 0.01);
                        g.n_ent[l] += 1;
                    }
                }
                b"G" => g.ki[(v[0] & 1) as usize] = Some(v[1]),
                b"B" => g.blast[(v[0] & 1) as usize] = Some(v[1]),
                b"V" => g.salud[(v[0] & 1) as usize] = Some(v[1]),
                b"Y" => g.vida[(v[1] & 1) as usize] = Some((v[0].max(1), v[2].max(1))),
                b"I" => g.piloto = v[0] != 0,
                b"O" => g.bola = v[0] != 0,
                b"M" => g.max_power[(v[0] & 1) as usize] = true,
                b"F" => g.fijado[(v[0] & 1) as usize] = Some(v[1] != 0),
                b"C" => {
                    g.camara[(v[0] & 1) as usize] = Some((v[1] as f32 * 0.1) * core::f32::consts::PI / 180.0);
                    g.lado_camara[(v[0] & 1) as usize] = v[2] as i32;
                }
                b"E" => g.vuelo[(v[0] & 1) as usize] = Some(v[1] != 0),
                b"Q" => g.flags[(v[0] & 1) as usize][(v[1] - 1).clamp(0, 2) as usize] = Some(v[2] as u32),
                b"S" => {
                    g.variantes[(v[0] & 1) as usize] = Some([v[1] as u32 & 3, v[2] as u32 & 3, v[3] as u32 & 1])
                }
                b"A" => g.semilla = Some(v[0] as u32),
                b"T" => g.cuadro = Some(v[0] as u32),
                b"W" => g.esperas = [v[0] as u16, v[1] as u16],
                b"H" => g.choque = Some((v[0], v[1] != 0)),
                b"Z" => g.duerme = Some(v[0]),
                b"N" => g.largo = v[0],
                _ => {}
            }
        }
        if g.largo > 0 { Some(g) } else { None }
    }

    /// ¿Lleva entradas del jugador? Sin ninguna `J`, manda el mando y el guion solo deja la traza: así prueba PPSSPP con sus botones.
    pub fn con_jugador(&self) -> bool {
        self.n_ent[0] > 0
    }

    /// La vida que toca poner a `lado` en esta actualización (`Y`).
    pub fn vida_ahora(&self, lado: usize) -> Option<i32> {
        self.vida[lado].filter(|(n, _)| self.t % n == 0).map(|(_, s)| s)
    }

    /// ¿Lleva entradas del rival?
    pub fn con_rival(&self) -> bool {
        self.n_ent[1] > 0
    }

    /// La entrada de `lado` en este paso de la lógica. `primero`: es el primero de los dos de la actualización `t`.
    #[inline(never)]
    pub fn entrada(&mut self, lado: usize, primero: bool) -> Entrada {
        let (mut b, mut sx, mut sy) = (0u32, 0.0f32, 0.0f32);
        for e in &self.ent[lado][..self.n_ent[lado]] {
            if self.t >= e.0 && self.t < e.1 {
                b |= e.2;
                if e.3 != 0.0 {
                    sx = e.3;
                }
                if e.4 != 0.0 {
                    sy = e.4;
                }
            }
        }
        let r3 = self.r3[lado];
        let p = if primero { b & !self.antes[lado] } else { 0 };
        let soltado = if primero { self.antes[lado] & !b } else { 0 };
        self.antes[lado] = b;
        if primero {
            self.r3[lado] = if b & SELECT != 0 && b & L == 0 { self.r3[lado] + 1 } else { 0 };
        }
        Entrada {
            sx,
            sy,
            dash: b & X != 0,
            guardia: b & O != 0,
            carga: b & L != 0,
            subir: b & SUBIR != 0,
            bajar: b & BAJAR != 0,
            rush: b & S != 0,
            blast: b & T != 0,
            blast_p: p & T != 0,
            fijar_p: p & R != 0,
            camara_p: false,
            transformar_p: soltado & SELECT != 0 && b & L == 0 && r3 < 13,
            fusion_p: primero && self.r3[lado] == 13,
            relevo_p: p & SELECT != 0 && b & L != 0,
            miembro: (p & DERECHA != 0) as i8 - (p & IZQUIERDA != 0) as i8,
        }
    }
}

/// Lee `guion.txt` y vacía `traza.txt`; None si no está (lo normal).
#[cfg(target_os = "psp")]
pub fn abrir() -> Option<Guion> {
    let mut buf = [0u8; 4096];
    let n = crate::pruebas::leer(b"guion.txt\0", &mut buf)?;
    let g = Guion::leer(&buf[..n])?;
    crate::registro::archivo(b"traza.txt\0", &[b"# port"]);
    crate::registro::linea(&[b"guion: guion.txt cargado"]);
    Some(g)
}

/// Una línea de `traza.txt` por luchador: cuadro, lado, acción (hex), animación, fotograma ×10, largo, posición en mm,
/// rumbo ×10 (grados), v y vy (mm por actualización), salud y ki, y el nombre de la acción. La reacción a un golpe de
/// esta actualización empieza en la siguiente: se anota la animación de antes (`antes`, la del jugador), como en la PS2.
#[cfg(target_os = "psp")]
#[inline(never)]
pub fn trazar(t: i32, b: &crate::batalla::Batalla, r: &crate::rival::Rival, salud: i32, antes: Option<usize>) {
    let (id, v, vy) = b.estado_traza();
    let g = |y: f32| (y * 1800.0 / core::f32::consts::PI) as i64;
    let m = |x: f32| (x * 1000.0) as i64;
    let a = antes.unwrap_or(b.anim) as i64;
    let j = [t as i64, 0, id as i64, a, (b.f * 10.0) as i64, b.largo as i64, m(b.pos[0]), m(b.pos[1]),
        m(b.pos[2]), g(b.rumbo), m(v), m(vy), salud as i64, b.ki as i64];
    linea(&j, b.accion.nombre());
    // la cámara del jugador: # c cuadro ojo x y z en mm, rumbo, cabeceo y lado en décimas de grado
    let (o, y, p, l) = b.cam.traza();
    comentario(b"# c ", &[t as i64, m(o[0]), m(o[1]), m(o[2]), g(y), g(p), g(l)]);
    // los ki blasts del jugador en vuelo (comentario: comparar.py se los salta): # kb cuadro cabeza x y z en mm
    for q in b.proyectiles.iter().flatten() {
        let mut buf = [0u8; 96];
        let mut n = 0;
        for x in [t as i64, m(q.cabeza[0]), m(q.cabeza[1]), m(q.cabeza[2])] {
            let mut d = [0u8; 24];
            for c in crate::registro::num(x, &mut d).iter().chain(b" ") {
                if n < buf.len() {
                    buf[n] = *c;
                    n += 1;
                }
            }
        }
        crate::registro::anadir_a(b"traza.txt\0", &[b"# kb ", &buf[..n]]);
    }
    let (v, vy) = r.velocidad_traza();
    let a = r.anim_antes().unwrap_or(r.anim) as i64;
    let j = [t as i64, 1, r.id_juego() as i64, a, (r.f * 10.0) as i64, r.largo as i64, m(r.pos[0]),
        m(r.pos[1]), m(r.pos[2]), g(r.yaw), m(v), m(vy), r.salud as i64, r.ki as i64];
    linea(&j, r.accion.nombre());
}

/// Lo que piensa la CPU de un lado (`Ia::traza`): # ia cuadro lado ...
#[cfg(target_os = "psp")]
#[inline(never)]
pub fn trazar_ia(t: i32, lado: usize, ia: &crate::ia::Ia) {
    let mut v = [0i64; 28];
    (v[0], v[1]) = (t as i64, lado as i64);
    v[2..].copy_from_slice(&ia.traza());
    comentario(b"# ia ", &v);
}

/// Una línea de comentario de `traza.txt` (comparar.py se la salta) con esos números.
#[cfg(target_os = "psp")]
fn comentario(titulo: &[u8], v: &[i64]) {
    let mut buf = [0u8; 224];
    let mut n = 0;
    for x in v {
        let mut d = [0u8; 24];
        for c in crate::registro::num(*x, &mut d).iter().chain(b" ") {
            if n < buf.len() {
                buf[n] = *c;
                n += 1;
            }
        }
    }
    crate::registro::anadir_a(b"traza.txt\0", &[titulo, &buf[..n]]);
}

/// Los sonidos pedidos en la actualización `t` (comentario: comparar.py se los salta): # s cuadro y, por cada uno,
/// dueño clase id, como la lista del juego (roster + 0xB0, lab.py).
#[cfg(target_os = "psp")]
#[inline(never)]
pub fn trazar_sonidos(t: i32, lista: &[Option<crate::sonidos::Peticion>; 4]) {
    if lista[0].is_none() {
        return;
    }
    let mut v = [0i64; 13];
    let mut n = 1;
    v[0] = t as i64;
    for p in lista.iter().flatten() {
        (v[n], v[n + 1], v[n + 2]) = (p.dueno as i64, p.clase as i64, p.id as i64);
        n += 3;
    }
    let mut buf = [0u8; 128];
    let mut k = 0;
    for x in &v[..n] {
        let mut d = [0u8; 24];
        for c in crate::registro::num(*x, &mut d).iter().chain(b" ") {
            if k < buf.len() {
                buf[k] = *c;
                k += 1;
            }
        }
    }
    crate::registro::anadir_a(b"traza.txt\0", &[b"# s ", &buf[..k]]);
}

#[cfg(target_os = "psp")]
fn linea(v: &[i64; 14], nombre: &str) {
    let mut buf = [0u8; 160];
    let mut n = 0;
    let mut pon = |b: &[u8]| {
        for c in b {
            if n < buf.len() {
                buf[n] = *c;
                n += 1;
            }
        }
        n
    };
    let mut fin = 0;
    for x in v {
        let mut b = [0u8; 24];
        pon(crate::registro::num(*x, &mut b));
        fin = pon(b" ");
    }
    crate::registro::anadir_a(b"traza.txt\0", &[&buf[..fin], nombre.as_bytes()]);
}

fn entero(w: &[u8]) -> i32 {
    let (neg, w) = match w.first() {
        Some(b'-') => (true, &w[1..]),
        _ => (false, w),
    };
    let n = w.iter().filter(|c| c.is_ascii_digit()).fold(0i32, |a, c| a.wrapping_mul(10).wrapping_add((c - b'0') as i32));
    if neg { -n } else { n }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lee_ordenes_y_reparte_las_entradas() {
        let mut g = Guion::leer(b"# nada\r\nP 1 -5142 44 -61 1400\r\nJ 5 7 9 -100 0\nJ 6 8 4 0 100\nN 20\n").unwrap();
        assert_eq!(g.largo, 20);
        let (p, y) = g.pos[1].unwrap();
        assert!((p[0] + 5.142).abs() < 1e-4 && (y - 140f32.to_radians()).abs() < 1e-4);
        g.t = 5;
        let e = g.entrada(0, true);
        assert!(e.dash && e.rush && !e.blast && e.sx == -1.0 && e.sy == 0.0);
        g.t = 6;
        let e = g.entrada(0, true);
        assert!(e.blast && e.blast_p && e.sy == 1.0);
        assert!(!g.entrada(0, false).blast_p, "pulsado solo en el primer paso");
        g.t = 8;
        assert!(!g.entrada(0, true).blast);
        assert!(Guion::leer(b"J 1 2 3 0 0").is_none());
    }
}
