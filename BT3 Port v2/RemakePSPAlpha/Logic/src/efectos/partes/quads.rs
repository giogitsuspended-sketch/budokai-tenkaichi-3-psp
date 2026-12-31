//! Quads: tipo 9 de los paquetes de efectos (módulo EftQuad: emisor en src/battle/eft_x_c.c, quads, claves y dibujo
//! en src/battle/eft_y.c; tipos en include/battle/eft_y.h, que es la referencia de los nombres). Un emisor suelta
//! cada `interval` actualizaciones `count` cuadros con textura que viven por su cuenta: crecen, giran, se mueven,
//! cambian de color y se funden. Es lo que dibuja los halos circulares semitransparentes de la transformación. Lo
//! crea EftEmit_SpawnType9 (eft_i.c; efectos/emisor.rs). 200 quads compartidos por 30 emisores (EftQuadMgr).
//!
//! Cada emisor lleva sus dos bloques de definición: `def` (EftQuadDef: 3 claves de cada parámetro, tiempos, fundidos,
//! tamaño y velocidad base, flags, intervalo / cantidad, capa, hoja de fotogramas) y `def2` (EftQuadDef2: colores,
//! rampa de color y pulso de color por clave). Los valores actuales (`cur`) son la clave 2 o, con la flag 0x10 de la
//! definición, la interpolación de las tres claves en el tiempo (EftQuad_CalcKeyDeltas / EftQuad_Animate).
//!
//! Se simula en coordenadas del juego, 30 pasos por segundo; el dibujo está en efectos/dibujo/quads.rs.
//! Diferencias: generador aleatorio propio en lugar de Rand_FloatRange (VU0) y rand() de libc;
//! BtlScene_IsEffectStopped / IsEffectHidden no se portan (siempre activos); el
//! intervalo y el paso de fotogramas 0 (división entera por cero en el original) cuentan como 1.

use crate::ptcl::{aplicar, asin, envolver, esc, norm, rot_x, rot_y, rot_z, sum, Azar, Blk, IDENT, V3};

pub const MAX_QUADS: usize = 200; // EFT_QUAD_MAX
pub const MAX_EMISORES: usize = 30;
const PI: f32 = 3.14159265;
const NIL: u8 = u8::MAX;

// EFT_QUADEM_* (eft_y.h): flags del emisor
const E_ALIVE: u32 = 0x1;
const E_STOPPED: u32 = 0x2;
const E_FADING: u32 = 0x4; // espera de parada (stopDelay)
const E_STOP_REQ: u32 = 0x8; // fundido de parada (fade)
const E_DEAD: u32 = 0x10;
const E_KILL: u32 = 0x20;
pub(crate) const E_VIEW_ONLY: u32 = 0x80;
const E_OWN_ORIGIN: u32 = 0x100;
const E_SHEET: u32 = 0x400;
const E_ANIM: u32 = 0x2000;
const E_LEG2: u32 = 0x4000;

// EFT_QUAD_* (eft_y.h): flags de un quad
const Q_USED: u32 = 0x1;
const Q_DEAD: u32 = 0x2;
const Q_STATIC_COLOR: u32 = 0x40;
const Q_VISIBLE: u32 = 0x200;
const Q_SIZE_OSC: u32 = 0x800;
const Q_SIZE_DOWN: u32 = 0x1000;
const Q_COLOR_RAMP: u32 = 0x8000;
const Q_OSC_R: u32 = 0x10000;
const Q_OSC_G: u32 = 0x20000;
const Q_OSC_B: u32 = 0x40000;
const Q_OSC_DOWN: u32 = 0x80000;

// EFT_QUADDEF_* (flags de la definición, 0x234)
const D_ROTZ_NEG: u32 = 0x1;
const D_ROTZ_COIN: u32 = 0x2;
const D_UV_FLIP: u32 = 0x4;
const D_SIZE_OSC: u32 = 0x8;
const D_ANIM: u32 = 0x10;
/// De cara (EftQuad_DrawAllFacing) o tira de la tabla de orden (DrawAllSprite): en el GE se dibujan igual.
#[allow(dead_code)]
pub(crate) const D_FACING: u32 = 0x20;
pub(crate) const D_CROSS: u32 = 0x40;
const D_COLOR_OSC: u32 = 0x80;
const D_RX_COIN: u32 = 0x100;
const D_RY_COIN: u32 = 0x200;
const D_RZ_COIN: u32 = 0x400;

/// EftQuadDef (bloque a): lo que no está en la tabla de claves.
#[allow(dead_code)]
pub mod df {
    pub const TIME: usize = 0x210;
    pub const SPLIT: usize = 0x214;
    pub const FADE_IN_END: usize = 0x218;
    pub const FADE_OUT_START: usize = 0x21C;
    pub const SPEED_SPLIT: usize = 0x220;
    pub const SIZE: usize = 0x224;
    pub const SIZE_RANGE: usize = 0x228;
    pub const SPEED: usize = 0x22C;
    pub const SPEED_RANGE: usize = 0x230;
    pub const FLAGS: usize = 0x234;
    pub const INTERVAL: usize = 0x238;
    pub const COUNT: usize = 0x23B;
    pub const LAYER: usize = 0x23E;
    pub const COLS: usize = 0x23F;
    pub const ROWS: usize = 0x240;
    pub const FRAME_STEP: usize = 0x241;
    pub const STATIC_COLOR: usize = 0x242;
}

/// Los parámetros con tres claves (EftQuadCur): (bloque 0 = def / 1 = def2, base, paso entre claves, componentes).
/// El orden fija el índice en `cur` (constantes de abajo).
const PARAMS: [(u8, u16, u16, u8); 33] = [
    (0, 0x000, 12, 3), // a: tamaño (curva de sizeMul), mínimo
    (0, 0x024, 12, 3), // b: su rango
    (0, 0x048, 12, 3), // c: velocidad (curva de speedMul), mínimo
    (0, 0x06C, 12, 3), // d: su rango
    (0, 0x090, 12, 3), // e: giro inicial mínimo (vueltas)
    (0, 0x0B4, 12, 3), // f: su rango
    (0, 0x0D8, 12, 3), // g: giro del emisor por quad (medias vueltas)
    (0, 0x120, 12, 3), // i: velocidad de giro mínima (medias vueltas por paso)
    (0, 0x144, 12, 3), // j: su rango
    (0, 0x168, 8, 2),  // k: pulso de tamaño, base y final
    (0, 0x180, 4, 1),  // l: periodo del pulso de tamaño (s)
    (0, 0x18C, 4, 1),  // m: arco de la dirección (medias vueltas)
    (0, 0x198, 4, 1),  // n: su rango
    (0, 0x1A4, 4, 1),  // o: desplazamiento x
    (0, 0x1B0, 4, 1),  // p: su rango
    (0, 0x1BC, 4, 1),  // q: desplazamiento y
    (0, 0x1C8, 4, 1),  // r: su rango
    (0, 0x1D4, 4, 1),  // s: desplazamiento z
    (0, 0x1E0, 4, 1),  // t: su rango
    (0, 0x1EC, 4, 1),  // u: vida mínima (s)
    (0, 0x1F8, 4, 1),  // v: su rango
    (0, 0x204, 4, 1),  // w: velocidad del emisor
    (1, 0x000, 16, 4), // v0: color mínimo (alfa en w)
    (1, 0x030, 16, 4), // v1: su rango
    (1, 0x060, 16, 4), // v2: color final mínimo
    (1, 0x090, 16, 4), // v3: su rango
    (1, 0x0C0, 4, 1),  // c0: inicio de la rampa de color (fracción de la vida)
    (1, 0x0CC, 4, 1),  // c1: final de la rampa
    (1, 0x0D8, 8, 2),  // p0: pulso de color rojo, inicio y final
    (1, 0x0F0, 8, 2),  // p1: verde
    (1, 0x108, 8, 2),  // p2: azul
    (1, 0x120, 4, 1),  // e2: periodo del pulso de color (s)
    (0, 0x000, 0, 0),  // relleno
];
const A: usize = 0;
const B: usize = 3;
const C: usize = 6;
const D: usize = 9;
const E: usize = 12;
const F: usize = 15;
const G: usize = 18;
const I: usize = 21;
const J: usize = 24;
const K: usize = 27;
const L: usize = 29;
const M: usize = 30;
const N: usize = 31;
const O: usize = 32;
const P: usize = 33;
const Q: usize = 34;
const R: usize = 35;
const S: usize = 36;
const T: usize = 37;
const U: usize = 38;
const V: usize = 39;
const W: usize = 40;
const V0: usize = 41;
const V1: usize = 45;
const V2: usize = 49;
const V3_: usize = 53;
const C0: usize = 57;
const C1: usize = 58;
const P0: usize = 59;
const E2: usize = 65;
const NCUR: usize = 66;

/// Lo que EftEmit_SpawnType9 le pasa a EftQuad_Create (EftQuadArg).
pub struct Arg {
    pub pos: V3,
    pub dir: V3,
    /// Textura de la hoja (EftSetDef.unk2, EftQuad_SetTexPair).
    pub tex: usize,
    /// Segundos; <= 0: hasta que lo paren.
    pub life: f32,
    pub size: f32,
    /// Hoja de texturas: `(id del conjunto << 16) | entrada`.
    pub hoja: usize,
    pub def: Blk,
    pub def2: Blk,
}

/// EftQuad (0x180 bytes en el juego): lo que el dibujo necesita y su estado.
#[derive(Clone, Copy)]
pub(crate) struct Quad {
    flags: u32,
    next: u8,
    prev: u8,
    pos: V3,
    origin: V3,
    vel: V3,
    accel: V3,
    rot: V3,
    rot_vel: V3,
    pub(crate) color: [f32; 4],
    color_ramp: [f32; 3],
    color_base: [f32; 3],
    alpha_base: f32,
    pub(crate) uv: [[f32; 2]; 4],
    pub(crate) corner: [V3; 4],
    life: f32,
    age: f32,
    fade_in: f32,
    fade_out: f32,
    frame: f32,
    size: f32,
    size_mul: f32,
    size_step: [f32; 2],
    speed: f32,
    speed_mul: f32,
    speed_step: [f32; 2],
    size_osc_base: f32,
    size_osc_amp: f32,
    size_osc_time: f32,
    size_osc_period: f32,
    color_mul: [f32; 3],
    color_osc_amp: [f32; 3],
    color_osc_time: f32,
    color_osc_period: f32,
    ramp_start: f32,
    ramp_end: f32,
    ramp_time: f32,
    ramp_len: f32,
    half_size: f32,
}
const QUAD0: Quad = Quad { flags: 0, next: NIL, prev: NIL, pos: [0.0; 3], origin: [0.0; 3], vel: [0.0; 3],
    accel: [0.0; 3], rot: [0.0; 3], rot_vel: [0.0; 3], color: [0.0; 4], color_ramp: [0.0; 3], color_base: [0.0; 3],
    alpha_base: 0.0, uv: [[0.0; 2]; 4], corner: [[0.0; 3]; 4], life: 0.0, age: 0.0, fade_in: 0.0, fade_out: 0.0,
    frame: 0.0, size: 0.0, size_mul: 0.0, size_step: [0.0; 2], speed: 0.0, speed_mul: 0.0, speed_step: [0.0; 2],
    size_osc_base: 0.0, size_osc_amp: 0.0, size_osc_time: 0.0, size_osc_period: 0.0, color_mul: [0.0; 3],
    color_osc_amp: [0.0; 3], color_osc_time: 0.0, color_osc_period: 0.0, ramp_start: 0.0, ramp_end: 0.0,
    ramp_time: 0.0, ramp_len: 0.0, half_size: 0.0 };

impl Quad {
    pub(crate) fn visible(&self) -> bool {
        self.flags & Q_VISIBLE != 0
    }
}

/// EftQuadWork (EftPart9 en eft_x.h): el emisor.
#[derive(Clone, Copy)]
pub(crate) struct Emisor {
    pub(crate) flags: u32,
    pos: V3,
    dir: V3,
    size: f32,
    pub(crate) tex: usize,
    pub(crate) hoja: usize,
    pub(crate) def: Blk,
    def2: Blk,
    pub(crate) head: u8,
    tail: u8,
    cur: [f32; NCUR],
    delta: [f32; NCUR],
    interval: f32,
    count: f32,
    d_interval: f32,
    d_count: f32,
    angle: V3,
    life: f32,
    age: f32,
    delay: f32,
    stop_delay: f32,
    fade: f32,
    fade_left: f32,
    anim_end: f32,
    anim_split: f32,
    frames: u8,
    uv: [[f32; 4]; 16],
}
const EMISOR0: Emisor = Emisor { flags: 0, pos: [0.0; 3], dir: [0.0; 3], size: 0.0, tex: 0, hoja: 0, def: Blk(&[]),
    def2: Blk(&[]), head: NIL, tail: NIL, cur: [0.0; NCUR], delta: [0.0; NCUR], interval: 0.0, count: 0.0,
    d_interval: 0.0, d_count: 0.0, angle: [0.0; 3], life: 0.0, age: 0.0, delay: 0.0, stop_delay: 0.0, fade: 0.0,
    fade_left: 0.0, anim_end: 0.0, anim_split: 0.0, frames: 0, uv: [[0.0; 4]; 16] };

impl Emisor {
    pub(crate) fn vivo(&self) -> bool {
        self.flags & E_ALIVE != 0
    }
    fn dflags(&self) -> u32 {
        self.def.u32(df::FLAGS)
    }
    /// Valor de la clave `k` del componente `j` del parámetro `n` de la tabla.
    fn clave(&self, n: usize, k: usize, j: usize) -> f32 {
        let (src, base, paso, _) = PARAMS[n];
        let b = if src == 0 { &self.def } else { &self.def2 };
        b.f(base as usize + k * paso as usize + j * 4)
    }
    /// EftQuad_SetLastKey: todos los valores actuales a la clave 2 (el intervalo y la cantidad no).
    fn ultima_clave(&mut self) {
        let mut x = 0;
        for n in 0..PARAMS.len() {
            for j in 0..PARAMS[n].3 as usize {
                self.cur[x] = self.clave(n, 2, j);
                x += 1;
            }
        }
    }
    /// EftQuad_CalcKeyDeltas: a la edad 0 fija los dos tramos y toma clave 1 − clave 0; al pasar el primer tramo
    /// (una vez) clave 2 − clave 1.
    fn deltas(&mut self) {
        let mut k = 0;
        if self.age <= 0.0 {
            k = 1;
            self.anim_end = self.def.f(df::TIME) * 30.0;
            self.anim_split = self.anim_end * self.def.f(df::SPLIT);
        }
        if self.anim_split <= self.age && self.flags & E_LEG2 == 0 {
            self.flags |= E_LEG2;
            k = 2;
        }
        if k == 0 {
            return;
        }
        let mut x = 0;
        for n in 0..PARAMS.len() {
            for j in 0..PARAMS[n].3 as usize {
                self.delta[x] = self.clave(n, k, j) - self.clave(n, k - 1, j);
                x += 1;
            }
        }
        self.d_interval = self.def.b(df::INTERVAL + k) as f32 - self.def.b(df::INTERVAL + k - 1) as f32;
        self.d_count = self.def.b(df::COUNT + k) as f32 - self.def.b(df::COUNT + k - 1) as f32;
    }
    /// EftQuad_Animate: clave del tramo más su diferencia por el avance. Error del original que se mantiene: las
    /// componentes y y z de `d` avanzan con la diferencia de la x.
    fn animar(&mut self) {
        let (k, t) = if self.flags & E_LEG2 == 0 {
            (0, self.age / self.anim_split)
        } else {
            (1, (self.age - self.anim_split) / (self.anim_end - self.anim_split))
        };
        let mut x = 0;
        for n in 0..PARAMS.len() {
            for j in 0..PARAMS[n].3 as usize {
                let d = if x == D + 1 || x == D + 2 { self.delta[D] } else { self.delta[x] };
                self.cur[x] = self.clave(n, k, j) + d * t;
                x += 1;
            }
        }
        self.count = self.def.b(df::COUNT + k) as f32 + self.d_count * t;
        self.interval = self.def.b(df::INTERVAL + k) as f32 + self.d_interval * t;
    }
}

/// Rand_FloatRange(a, b).
fn rango(az: &mut Azar, a: f32, b: f32) -> f32 {
    a + (b - a) * az.f()
}
fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

/// EftQuad_BuildCorners con la matriz que prepara su llamador (escala del emisor): cuadro de semilado `h` en z = 0,
/// girado por `rot` (Z, X, Y), llevado a `qpos` · `size`, girado a la dirección del emisor (pitch en X, yaw en Y) y
/// llevado a `pos`. Esquinas (−h, −h), (h, −h), (−h, h), (h, h).
pub fn esquinas_de(size: f32, h: f32, rot: V3, qpos: V3, pitch: f32, yaw: f32, pos: V3) -> [V3; 4] {
    let giro = rot_y(&rot_x(&rot_z(&IDENT, rot[2]), rot[0]), rot[1]);
    let dir = rot_y(&rot_x(&IDENT, pitch), yaw);
    let t = esc(qpos, size);
    let mut c = [[-h, -h, 0.0], [h, -h, 0.0], [-h, h, 0.0], [h, h, 0.0]];
    for v in c.iter_mut() {
        *v = sum(aplicar(&dir, sum(aplicar(&giro, esc(*v, size)), t)), pos);
    }
    c
}

/// EftQuadMgr: los 200 quads y los 30 emisores.
pub struct Modulo {
    pub(crate) quads: [Quad; MAX_QUADS],
    pub(crate) emisores: [Emisor; MAX_EMISORES],
    next: usize,
}

impl Modulo {
    pub const fn nuevo() -> Modulo {
        Modulo { quads: [QUAD0; MAX_QUADS], emisores: [EMISOR0; MAX_EMISORES], next: 0 }
    }

    /// Borra todo (cambio de personaje, salida del test). Elemento a elemento, como los otros módulos: un
    /// `*self = Modulo::nuevo()` crea en la pila un temporal de todo el módulo (~125 KB), que desborda la pila del
    /// hilo principal en la PSP real (se apagaba al arrancar; PPSSPP no lo nota).
    pub fn vaciar(&mut self) {
        for q in self.quads.iter_mut() {
            *q = QUAD0;
        }
        for e in self.emisores.iter_mut() {
            *e = EMISOR0;
        }
        self.next = 0;
    }

    /// Vacía solo los emisores que no son del conjunto `conj` (`hoja >> 16`) y sus quads.
    pub fn vaciar_salvo(&mut self, conj: usize) {
        for h in 0..MAX_EMISORES {
            if self.emisores[h].flags != 0 && self.emisores[h].hoja >> 16 != conj {
                self.terminar(h);
            }
        }
    }

    /// EftQuad_Term: suelta los quads del emisor y lo libera.
    fn terminar(&mut self, h: usize) {
        let mut i = self.emisores[h].head;
        while i != NIL {
            let q = &mut self.quads[i as usize];
            i = q.next;
            *q = QUAD0;
        }
        self.emisores[h] = EMISOR0;
    }

    /// EftQuad_Create + EftQuad_Init. None con los 30 ocupados.
    pub fn crear(&mut self, a: &Arg) -> Option<usize> {
        let h = self.emisores.iter().position(|e| e.flags == 0)?;
        let e = &mut self.emisores[h];
        *e = EMISOR0;
        e.def = a.def;
        e.def2 = a.def2;
        e.pos = a.pos;
        e.dir = norm(a.dir);
        e.size = a.size;
        e.interval = a.def.b(df::INTERVAL + 2) as f32;
        e.count = a.def.b(df::COUNT + 2) as f32;
        e.life = a.life * 30.0;
        let (cols, rows) = (a.def.b(df::COLS), a.def.b(df::ROWS));
        if cols >= 2 || rows >= 2 {
            // EftQuad_SetSheet: columnas y filas de 1 a 4, fotogramas fila a fila
            let (cols, rows) = (cols.clamp(1, 4), rows.clamp(1, 4));
            let (du, dv) = (1.0 / cols as f32, 1.0 / rows as f32);
            e.frames = cols * rows;
            let mut n = 0;
            for j in 0..rows {
                for i in 0..cols {
                    e.uv[n] = [du * i as f32, dv * j as f32, du * i as f32 + du, dv * j as f32 + dv];
                    n += 1;
                }
            }
            e.flags |= E_SHEET;
        }
        e.tex = a.tex;
        e.hoja = a.hoja;
        e.flags |= E_ALIVE;
        if e.dflags() & D_ANIM != 0 {
            e.deltas();
            e.flags |= E_ANIM;
        } else {
            e.ultima_clave();
            e.angle = [0.0; 3];
        }
        Some(h)
    }

    fn e(&mut self, h: usize) -> Option<&mut Emisor> {
        self.emisores.get_mut(h).filter(|e| e.vivo())
    }
    pub fn vivo(&self, h: usize) -> bool {
        self.emisores.get(h).map(|e| e.vivo()).unwrap_or(false)
    }
    /// Quads vivos de todos los emisores (OSD).
    #[allow(dead_code)]
    pub fn vivos(&self) -> usize {
        self.quads.iter().filter(|q| q.flags != 0).count()
    }
    /// Quads de un emisor (pruebas).
    #[allow(dead_code)]
    pub fn cuantos(&self, h: usize) -> usize {
        let Some(e) = self.emisores.get(h).filter(|e| e.vivo()) else { return 0 };
        let (mut n, mut i) = (0, e.head);
        while i != NIL {
            n += 1;
            i = self.quads[i as usize].next;
        }
        n
    }
    /// EftQuad_SetDelay / SetStopDelay (EftSetDef.unk5 / unk6, en pasos).
    pub fn retrasos(&mut self, h: usize, inicio: f32, fin: f32) {
        if let Some(e) = self.e(h) {
            e.delay = inicio;
            e.stop_delay = fin;
        }
    }
    pub fn poner_retraso_parada(&mut self, h: usize, f: f32) {
        if let Some(e) = self.e(h) {
            e.stop_delay = f;
        }
    }
    /// EftQuad_SetFade (EftSetDef.unk7, en pasos).
    pub fn fundido(&mut self, h: usize, pasos: f32) {
        if let Some(e) = self.e(h) {
            e.fade = pasos;
            e.fade_left = pasos;
        }
    }
    /// EftQuad_SetViewOnly: solo en la vista del luchador, delante de todo.
    pub fn solo_vista(&mut self, h: usize) {
        if let Some(e) = self.e(h) {
            e.flags |= E_VIEW_ONLY;
        }
    }
    /// EftQuad_SetOwnOrigin: cada quad se queda en el punto del emisor donde nació.
    pub fn origen_propio(&mut self, h: usize) {
        if let Some(e) = self.e(h) {
            e.flags |= E_OWN_ORIGIN;
        }
    }
    pub fn poner_pos(&mut self, h: usize, p: V3) {
        if let Some(e) = self.e(h) {
            e.pos = p;
        }
    }
    /// EftQuad_Warp: mueve el emisor y rehace en el acto las esquinas de sus quads.
    pub fn saltar(&mut self, h: usize, p: V3) {
        let Some(e) = self.e(h) else { return };
        e.pos = p;
        let e = *e;
        let (pitch, yaw) = orientacion(e.dir);
        let cross = e.dflags() & D_CROSS != 0;
        let mut i = e.head;
        while i != NIL {
            let q = &mut self.quads[i as usize];
            construir(q, &e, cross, pitch, yaw);
            i = q.next;
        }
    }
    /// EftQuad_SetDir (normalizada).
    pub fn poner_dir(&mut self, h: usize, d: V3) {
        if let Some(e) = self.e(h) {
            e.dir = norm(d);
        }
    }
    pub fn poner_tamano(&mut self, h: usize, t: f32) {
        if let Some(e) = self.e(h) {
            e.size = t;
        }
    }
    /// EftQuad_Stop: deja de emitir en el acto, tras su espera o con su fundido.
    pub fn parar(&mut self, h: usize) {
        if let Some(e) = self.e(h) {
            let mut ya = true;
            if e.stop_delay > 0.0 {
                e.flags |= E_FADING;
                ya = false;
            }
            if e.fade > 0.0 {
                e.flags |= E_STOP_REQ;
                ya = false;
            }
            if ya {
                e.flags |= E_STOPPED;
            }
        }
    }
    /// EftQuad_Kill: para el emisor y quita todos sus quads en el siguiente paso.
    pub fn matar(&mut self, h: usize) {
        if let Some(e) = self.e(h) {
            e.flags |= E_KILL | E_STOPPED;
        }
    }

    /// Un paso de 1/30 s de todos los emisores (EftQuad_Update).
    pub fn paso(&mut self, az: &mut Azar) {
        for h in 0..MAX_EMISORES {
            if self.emisores[h].vivo() {
                self.actualizar(h, az);
            }
        }
    }

    fn actualizar(&mut self, h: usize, az: &mut Azar) {
        let e = &mut self.emisores[h];
        if 0.0 < e.delay {
            e.delay -= 1.0;
            return;
        }
        if e.flags & E_STOP_REQ != 0 && e.flags & E_FADING == 0 {
            e.fade_left -= 1.0;
            if e.fade_left < 0.0 {
                e.flags |= E_DEAD;
            }
        }
        if e.flags & E_ANIM != 0 {
            e.animar();
        }
        if e.flags & E_STOPPED == 0 {
            let iv = (e.interval as i32).max(1);
            if (e.age as i32) % iv == 0 {
                for _ in 0..e.count as i32 {
                    let e = &mut self.emisores[h];
                    for j in 0..3 {
                        e.angle[j] = envolver(e.angle[j] + e.cur[G + j] * PI);
                    }
                    self.emitir(h, az);
                }
            }
        }
        self.paso_quads(h);
        let e = &mut self.emisores[h];
        if 0.0 < e.life {
            e.life -= 1.0;
            if e.life <= 0.0 {
                e.life = 0.0;
                if 0.0 < e.fade {
                    e.flags |= E_STOP_REQ;
                } else {
                    e.flags |= E_STOPPED;
                }
            }
        }
        if e.flags & E_FADING != 0 {
            e.stop_delay -= 1.0;
            if e.stop_delay < 0.0 {
                e.flags &= !E_FADING;
                if e.flags & E_STOP_REQ == 0 {
                    e.flags |= E_STOPPED;
                }
            }
        }
        e.age += 1.0;
        if e.head == NIL && e.flags & E_STOPPED != 0 {
            e.flags |= E_DEAD;
        }
        if e.flags & E_DEAD != 0 {
            // BtlTask_SetDead + EftQuad_Term
            self.terminar(h);
            return;
        }
        if e.flags & E_ANIM != 0 {
            e.deltas();
            if e.age >= e.anim_end {
                e.ultima_clave();
                e.count = e.def.b(df::COUNT + 2) as f32;
                e.interval = e.def.b(df::INTERVAL + 2) as f32;
                e.flags &= !E_ANIM;
            }
        }
    }

    /// EftQuad_Emit: busca un quad libre desde el último que se dio, lo inicia y lo enlaza al final del emisor.
    fn emitir(&mut self, h: usize, az: &mut Azar) -> bool {
        if self.next >= MAX_QUADS {
            self.next = 0;
        }
        let inicio = self.next;
        let mut i = inicio;
        loop {
            let k = i;
            i += 1;
            if i >= MAX_QUADS {
                i = 0;
            }
            if self.quads[k].flags == 0 && iniciar_quad(&mut self.quads[k], &self.emisores[h], az) {
                self.quads[k].flags |= Q_USED;
                let e = &mut self.emisores[h];
                if e.head == NIL {
                    e.head = k as u8;
                } else {
                    self.quads[k].prev = e.tail;
                    self.quads[e.tail as usize].next = k as u8;
                }
                e.tail = k as u8;
                self.next = i;
                return true;
            }
            if i == inicio {
                return false;
            }
        }
    }

    /// EftQuad_StepAll de un emisor.
    fn paso_quads(&mut self, h: usize) {
        let e = &mut self.emisores[h];
        e.dir[1] = e.dir[1].clamp(-1.0, 1.0);
        let e = *e;
        let (pitch, yaw) = orientacion(e.dir);
        let def = e.def;
        let dfl = e.dflags();
        let cross = dfl & D_CROSS != 0;
        let speed_split = def.f(df::SPEED_SPLIT);
        let (fade_in_end, fade_out_start) = (def.f(df::FADE_IN_END), def.f(df::FADE_OUT_START));
        let frame_step = (def.b(df::FRAME_STEP) as i32).max(1);
        let mut i = e.head;
        while i != NIL {
            let q = &mut self.quads[i as usize];
            let t = if q.age >= q.life { 1.0 } else { q.age / q.life };
            if q.flags & Q_DEAD == 0 {
                let mut osc = 1.0;
                if q.flags & Q_SIZE_OSC != 0 {
                    let s = clamp01(q.size_osc_time / q.size_osc_period);
                    osc = q.size_osc_base + q.size_osc_amp * s;
                    q.size_osc_time += if q.flags & Q_SIZE_DOWN == 0 { 1.0 } else { -1.0 };
                    if q.size_osc_time < 0.0 || q.size_osc_period <= q.size_osc_time {
                        q.size_osc_time = q.size_osc_time.clamp(0.0, q.size_osc_period);
                        q.flags ^= Q_SIZE_DOWN;
                    }
                }
                let k = if t < speed_split { 0 } else { 1 };
                q.speed_mul = (q.speed_mul + q.speed_step[k]).max(0.0);
                q.size_mul = (q.size_mul + q.size_step[k]).max(0.0);
                q.half_size = q.size * q.size_mul * osc;
                let speed = q.speed * q.speed_mul;
                for j in 0..3 {
                    q.rot[j] = envolver(q.rot[j] + q.rot_vel[j]);
                }
                q.vel = sum(q.vel, q.accel);
                q.pos = sum(q.pos, esc(q.vel, speed));
                let mut mul = [1.0f32; 3];
                if dfl & D_COLOR_OSC != 0 {
                    let u = if 0.0 < q.color_osc_period { clamp01(q.color_osc_time / q.color_osc_period) } else { 1.0 };
                    for (j, bit) in [Q_OSC_R, Q_OSC_G, Q_OSC_B].into_iter().enumerate() {
                        let m = if q.flags & bit != 0 { q.color_mul[j] + q.color_osc_amp[j] * u } else { q.color_mul[j] };
                        mul[j] = clamp01(m);
                    }
                    if q.flags & Q_OSC_DOWN == 0 {
                        q.color_osc_time += 1.0;
                        if q.color_osc_period <= q.color_osc_time {
                            q.color_osc_time = q.color_osc_period;
                            q.flags |= Q_OSC_DOWN;
                        }
                    } else {
                        q.color_osc_time -= 1.0;
                        if q.color_osc_time <= 0.0 {
                            q.color_osc_time = 0.0;
                            q.flags &= !Q_OSC_DOWN;
                        }
                    }
                }
                if q.flags & Q_STATIC_COLOR == 0 {
                    let mut r = 0.0;
                    if q.flags & Q_COLOR_RAMP != 0 {
                        if q.ramp_start <= t && t < q.ramp_end {
                            r = q.ramp_time / q.ramp_len;
                            q.ramp_time += 1.0;
                        } else if q.ramp_end <= t {
                            r = 1.0;
                        }
                    } else {
                        r = t;
                    }
                    for j in 0..3 {
                        q.color[j] = (q.color_base[j] + q.color_ramp[j] * r) * mul[j];
                    }
                } else if dfl & D_COLOR_OSC != 0 {
                    for j in 0..3 {
                        q.color[j] = q.color_base[j] * mul[j];
                    }
                }
                let mut fade = if t < fade_in_end && 0.0 < q.fade_in { (q.age / q.fade_in).min(1.0) } else { 1.0 };
                if fade_out_start <= t && 0.0 < q.fade_out {
                    fade = (1.0 - (q.age - (q.life - q.fade_out)) / q.fade_out).max(0.0);
                }
                q.color[3] = q.alpha_base * fade;
                for c in q.color.iter_mut() {
                    *c = c.clamp(0.0, 255.0);
                }
                if e.flags & E_SHEET != 0 {
                    let mut f = q.frame as u32 as u8;
                    if f >= e.frames {
                        f = 0;
                    }
                    let uv = e.uv[f as usize & 15];
                    q.uv = if dfl & D_UV_FLIP != 0 && q.rot_vel[2] < 0.0 {
                        [[uv[2], uv[1]], [uv[0], uv[1]], [uv[2], uv[3]], [uv[0], uv[3]]]
                    } else {
                        [[uv[0], uv[1]], [uv[2], uv[1]], [uv[0], uv[3]], [uv[2], uv[3]]]
                    };
                    if (q.age as i32) % frame_step == 0 {
                        q.frame += 1.0;
                        if q.frame as u32 as u8 >= e.frames {
                            q.frame = 0.0;
                        }
                    }
                }
                q.age += 1.0;
                if q.life <= q.age {
                    q.flags |= Q_DEAD;
                }
            }
            if q.color[3] <= 0.0 || q.half_size <= 0.0 {
                q.flags &= !Q_VISIBLE;
            } else {
                construir(q, &e, cross, pitch, yaw);
                q.flags |= Q_VISIBLE;
            }
            let sig = q.next;
            if q.flags & Q_DEAD != 0 || e.flags & E_KILL != 0 {
                // EftQuad_ListRemove: sus propios enlaces se quedan, el recorrido sigue
                let (p, n) = (q.prev, q.next);
                *q = QUAD0;
                let em = &mut self.emisores[h];
                if p == NIL {
                    em.head = n;
                    if n == NIL {
                        em.tail = NIL;
                    } else {
                        self.quads[n as usize].prev = NIL;
                    }
                } else if n == NIL {
                    em.tail = p;
                    self.quads[p as usize].next = NIL;
                } else {
                    self.quads[n as usize].prev = p;
                    self.quads[p as usize].next = n;
                }
            }
            i = sig;
        }
    }

    /// Quads visibles de un emisor (dibujo y pruebas).
    pub(crate) fn de(&self, h: usize) -> QuadsDe<'_> {
        QuadsDe { m: self, i: self.emisores[h].head }
    }
}

pub(crate) struct QuadsDe<'a> {
    m: &'a Modulo,
    i: u8,
}
impl<'a> Iterator for QuadsDe<'a> {
    type Item = &'a Quad;
    fn next(&mut self) -> Option<&'a Quad> {
        if self.i == NIL {
            return None;
        }
        let q = &self.m.quads[self.i as usize];
        self.i = q.next;
        Some(q)
    }
}

/// Pitch y yaw de la dirección del emisor (StepAll / Warp).
fn orientacion(d: V3) -> (f32, f32) {
    (envolver(asin(-d[1])), envolver(crate::batalla::atan2(d[0], d[2])))
}

fn construir(q: &mut Quad, e: &Emisor, cross: bool, pitch: f32, yaw: f32) {
    let origen = if e.flags & E_OWN_ORIGIN != 0 { q.origin } else { e.pos };
    let h = if cross { q.half_size * 0.5 } else { q.half_size };
    q.corner = esquinas_de(e.size, h, q.rot, q.pos, pitch, yaw, origen);
}

/// EftQuad_InitQuad: llena un quad con los rangos del emisor. false si la vida sale 0.
fn iniciar_quad(q: &mut Quad, e: &Emisor, az: &mut Azar) -> bool {
    let c = &e.cur;
    let dfl = e.dflags();
    let def = e.def;
    *q = QUAD0;
    let x = rango(az, c[O], c[O] + c[P]);
    let y = rango(az, c[Q], c[Q] + c[R]);
    q.pos = [x, y, rango(az, c[S], c[S] + c[T])];
    q.origin = e.pos;
    let a = rango(az, c[M], c[M] + c[N]) * PI;
    let (sa, ca) = unsafe { (psp::math::sinf(a), psp::math::cosf(a)) };
    let giro = rot_z(&IDENT, envolver(rango(az, 0.0, 1.0) * 6.2831853));
    q.vel = aplicar(&giro, [sa, 0.0, ca]);
    q.accel = esc(norm([-q.vel[0], -q.vel[1], 1.0 - q.vel[2]]), c[W]);
    for j in 0..3 {
        q.rot_vel[j] = rango(az, c[I + j], c[I + j] + c[J + j]) * PI;
    }
    for j in 0..3 {
        q.rot[j] = rango(az, c[E + j], c[E + j] + c[F + j]) * 6.2831853 + e.angle[j];
    }
    for (j, bit) in [D_RX_COIN, D_RY_COIN, D_RZ_COIN].into_iter().enumerate() {
        if dfl & bit != 0 && az.u() & 1 == 0 {
            q.rot[j] = -q.rot[j];
        }
    }
    if dfl & D_ROTZ_COIN != 0 && az.u() & 1 == 0 {
        q.rot_vel[2] = -q.rot_vel[2];
    }
    if dfl & D_ROTZ_NEG != 0 {
        q.rot_vel[2] = -q.rot_vel[2];
    }
    q.life = rango(az, c[U], c[U] + c[V]) * 30.0;
    q.age = 0.0;
    if q.life <= q.age {
        return false;
    }
    let (lo, hi) = (0.015625, 0.984375);
    q.uv = if dfl & D_UV_FLIP != 0 && q.rot_vel[2] < 0.0 {
        [[hi, lo], [lo, lo], [hi, hi], [lo, hi]]
    } else {
        [[lo, lo], [lo, hi], [hi, lo], [hi, hi]]
    };
    q.frame = rango(az, 0.0, e.frames as f32 - 1.0);
    if dfl & D_SIZE_OSC != 0 {
        q.size_osc_period = c[L] * 30.0;
        q.size_osc_time = 0.0;
        if 0.0 < c[L] {
            q.size_osc_amp = c[K + 1] - c[K];
            q.size_osc_base = c[K];
            q.flags |= Q_SIZE_OSC;
        }
    }
    if dfl & D_COLOR_OSC != 0 {
        q.color_osc_period = c[E2] * 30.0;
        q.color_osc_time = 0.0;
        if q.color_osc_time < q.color_osc_period {
            for (j, bit) in [Q_OSC_R, Q_OSC_G, Q_OSC_B].into_iter().enumerate() {
                let (a0, a1) = (c[P0 + j * 2], c[P0 + j * 2 + 1]);
                q.color_osc_amp[j] = a1 - a0;
                q.color_mul[j] = a0;
                if q.color_osc_amp[j] != 0.0 {
                    q.flags |= bit;
                }
            }
        }
    } else {
        q.color_mul = [1.0; 3];
    }
    let mid = def.f(df::SPEED_SPLIT);
    let mut sz = [0.0f32; 3];
    for j in 0..3 {
        sz[j] = rango(az, c[A + j], c[A + j] + c[B + j]);
    }
    q.size_mul = sz[0];
    q.size_step = [(sz[1] - sz[0]) / (q.life * mid), (sz[2] - sz[1]) / (q.life * (1.0 - mid))];
    q.size = rango(az, def.f(df::SIZE), def.f(df::SIZE) + def.f(df::SIZE_RANGE));
    for j in 0..3 {
        sz[j] = rango(az, c[C + j], c[C + j] + c[D + j]);
    }
    q.speed_mul = sz[0];
    q.speed_step = [(sz[1] - sz[0]) / (q.life * mid), (sz[2] - sz[1]) / (q.life * (1.0 - mid))];
    q.speed = rango(az, def.f(df::SPEED), def.f(df::SPEED) + def.f(df::SPEED_RANGE));
    match def.b(df::STATIC_COLOR) {
        1 => q.flags |= Q_STATIC_COLOR,
        2 if az.u() & 1 == 0 => q.flags |= Q_STATIC_COLOR,
        _ => {}
    }
    q.ramp_start = c[C0];
    q.ramp_end = c[C1];
    q.ramp_time = 0.0;
    q.ramp_len = q.life * (q.ramp_end - q.ramp_start);
    if q.ramp_len != q.life && q.ramp_time < q.ramp_len {
        q.flags |= Q_COLOR_RAMP;
    }
    let mut end = [0.0f32; 3];
    for j in 0..3 {
        q.color_base[j] = rango(az, c[V0 + j], c[V0 + j] + c[V1 + j]).clamp(0.0, 255.0);
        end[j] = rango(az, c[V2 + j], c[V2 + j] + c[V3_ + j]).clamp(0.0, 255.0);
    }
    q.color = [q.color_base[0], q.color_base[1], q.color_base[2], 0.0];
    for j in 0..3 {
        q.color_ramp[j] = end[j] - q.color_base[j];
    }
    q.alpha_base = rango(az, c[V0 + 3], c[V0 + 3] + c[V1 + 3]).clamp(0.0, 255.0);
    q.fade_in = q.life * def.f(df::FADE_IN_END);
    q.fade_out = q.life * (1.0 - def.f(df::FADE_OUT_START));
    true
}

#[cfg(target_os = "psp")]
#[path = "../dibujo/quads.rs"]
mod dibujo;
