//! Cadenas: tipo 18 de los paquetes de efectos (EftChain / EftArc, src/battle/eft_s.c, las dos mitades; tipos en
//! include/battle/eft_s.h y eft_t.h). Cada parte lanza ráfagas de hasta 16 tiras de nodos (relámpagos): cada tira
//! sale del punto de la parte con radios aleatorios, gira un paso por nodo, tiembla, crece, encoge, cambia de color
//! y se funde; la clase 1 repta (cada nodo toma el sitio del siguiente). Se dibuja como una cinta de cara a la
//! cámara. Lo crea EftEmit_SpawnType18 (efectos/emisor.rs). 10 partes (EftChainMgr_Init) y una reserva común de
//! 500 nodos que se reparte por turno (EftChain_AllocNodes).
//!
//! Se simula en coordenadas del juego, 30 pasos por segundo; el dibujo está en efectos/dibujo/cadena.rs.
//! Diferencias: generador aleatorio propio (el juego usa rand() de libc); BtlScene_IsEffectStopped /
//! IsEffectHidden no se portan; los divisores que vienen de datos (vida, tiempo de clave, pulsos) se
//! guardan. EftChain_BlendKeys se traduce con sus rarezas (filas 2, 4 y 6 con la diferencia de la fila anterior, la
//! 20 con la de la 9, los ángulos de paso y de reptado sin multiplicar por pi).

use crate::ptcl::{self, cruz, esc, norm, res, sum, Azar, Blk, M3, V3};

pub const MAX_CADENAS: usize = 10;
const TIRAS: usize = 16; // EFT_ARC_CHAINS
const NODOS: usize = 500; // EFT_ARC_NODES
const NIL: i16 = -1;
const PI: f32 = 3.14159265;

// EFT_ARCCH_*
const T_ON: u32 = 0x1;
const T_GROWN: u32 = 0x2;
const T_SHRUNK: u32 = 0x4;
const T_DEAD: u32 = 0x8;
const T_FADED_IN: u32 = 0x10;
const T_FADED_OUT: u32 = 0x20;
const T_F40: u32 = 0x40;
const T_ENDING: u32 = 0x80;
const T_DRIFT: u32 = 0x100;
const T_MUL_DOWN: u32 = 0x200;
const T_PULSE_DOWN: u32 = 0x400;
const T_VISIBLE: u32 = 0x800;
// EFT_ARC_* / EFT_CHAIN_*
const F_ON: u32 = 0x1;
const F_ENDING: u32 = 0x2;
const F_DEAD: u32 = 0x4;
const F_ENDLESS: u32 = 0x8;
const F_FRONT: u32 = 0x10; // EFT_ARC_WHITE = EFT_CHAIN_VIEW_ONLY
const F_ORIENTED: u32 = 0x20;

/// EftArcParam (definición a): cabecera y 39 filas de 3 valores (uno por clave) desde 0x14.
mod pa {
    pub const FLAGS: usize = 0x00;
    pub const KIND: usize = 0x04;
    pub const OFFSET_MODE: usize = 0x05;
    pub const LAYER: usize = 0x06;
    pub const COUNT_BASE: usize = 0x08;
    pub const COUNT_RANGE: usize = 0x09;
    pub const KEY_TIME: usize = 0x0C;
    pub const KEY_MID: usize = 0x10;
}

/// Lo que EftEmit_SpawnType18 le pasa a EftChain_Create (EftChainArg).
pub struct Arg {
    pub pos: V3,
    pub dir: V3,
    /// Textura del recurso (EftSetDef.unk2).
    pub tex: usize,
    /// Segundos; <= 0: hasta que lo paren.
    pub life: f32,
    pub size: f32,
    pub param: Blk,
    pub keys: Blk,
    /// Hoja de texturas: `(id del conjunto << 16) | entrada`.
    pub hoja: usize,
}

/// EftArcKey: los parámetros en vigor.
#[derive(Clone, Copy, Default)]
struct Clave {
    col_base: [f32; 4],
    col_range: [f32; 4],
    col2_base: [f32; 4],
    col2_range: [f32; 4],
    mul_base: [f32; 3],
    mul_range: [f32; 3],
    mul_time: f32,
    spawn_wait: f32,
    f60: f32,
    f64: f32,
    f68: f32,
    f6c: f32,
    f70: f32,
    f74: f32,
    node_count: f32,
    grow_rate: f32,
    shrink_rate: f32,
    life_base: f32,
    life_range: f32,
    f8c: f32,
    width_base: f32,
    width_range: f32,
    pulse_base: f32,
    pulse_range: f32,
    pulse_time: f32,
    fa4: f32,
    end_width: f32,
    end_alpha: f32,
    rad_base: f32,
    rad_range: f32,
    rad2_base: f32,
    rad2_range: f32,
    jitter: f32,
    turn_base: f32,
    turn_range: f32,
    step_x_base: f32,
    step_x_range: f32,
    step_y_base: f32,
    step_y_range: f32,
    crawl_x_base: f32,
    crawl_x_range: f32,
    crawl_y_base: f32,
    crawl_y_range: f32,
    fade_in: f32,
    fade_out: f32,
}

/// EftArcNode.
#[derive(Clone, Copy)]
struct Nodo {
    pos: V3,
    jit: V3,
    world: V3,
    color: [f32; 4],
    flags: u8,
    wa: f32,
    wb: f32,
    radius: f32,
    amp: f32,
    next: i16,
}
const NODO0: Nodo = Nodo { pos: [0.0; 3], jit: [0.0; 3], world: [0.0; 3], color: [0.0; 4], flags: 0, wa: 0.0, wb: 0.0,
    radius: 0.0, amp: 0.0, next: NIL };

/// EftArcChain.
#[derive(Clone, Copy)]
struct Tira {
    pos: V3,
    drift: V3,
    color: [f32; 4],
    col_a: [f32; 4],
    col_b: [f32; 4],
    head: i16,
    count: i32,
    flags: u32,
    shown: f32,
    time: f32,
    life: f32,
    shrink_at: f32,
    f7c: f32,
    end_at: f32,
    fade_at: f32,
    rot_x: f32,
    rot_y: f32,
    rot_z: f32,
    step_x: f32,
    step_y: f32,
    crawl_x: f32,
    crawl_y: f32,
    width: f32,
    alpha: f32,
    fade_in_t: f32,
    fade_out_t: f32,
    fade_in: f32,
    fade_out: f32,
    pulse_t: f32,
    mul_t: f32,
}
const TIRA0: Tira = Tira { pos: [0.0; 3], drift: [0.0; 3], color: [0.0; 4], col_a: [0.0; 4], col_b: [0.0; 4],
    head: NIL, count: 0, flags: 0, shown: 0.0, time: 0.0, life: 0.0, shrink_at: 0.0, f7c: 0.0, end_at: 0.0,
    fade_at: 0.0, rot_x: 0.0, rot_y: 0.0, rot_z: 0.0, step_x: 0.0, step_y: 0.0, crawl_x: 0.0, crawl_y: 0.0, width: 0.0,
    alpha: 0.0, fade_in_t: 0.0, fade_out_t: 0.0, fade_in: 0.0, fade_out: 0.0, pulse_t: 0.0, mul_t: 0.0 };

/// EftArc / EftChainWork.
#[derive(Clone, Copy)]
pub(crate) struct Cadena {
    pub(crate) flags: u32,
    pos: V3,
    dir: V3,
    scale: f32,
    pub(crate) tex: usize,
    pub(crate) hoja: usize,
    param: Blk,
    keys: Blk,
    cur: Clave,
    tiras: [Tira; TIRAS],
    mtx: M3,
    slot: usize,
    node_count: i32,
    time: f32,
    life: f32,
    spawn_wait: f32,
    delay: f32,
    end_wait: f32,
    key_t: f32,
    key_end: f32,
    key_mid: f32,
    rot_x: [f32; 4],
    rot_y: [f32; 4],
    rot_z: f32,
}
const CLAVE0: Clave = Clave { col_base: [0.0; 4], col_range: [0.0; 4], col2_base: [0.0; 4], col2_range: [0.0; 4],
    mul_base: [0.0; 3], mul_range: [0.0; 3], mul_time: 0.0, spawn_wait: 0.0, f60: 0.0, f64: 0.0, f68: 0.0, f6c: 0.0,
    f70: 0.0, f74: 0.0, node_count: 0.0, grow_rate: 0.0, shrink_rate: 0.0, life_base: 0.0, life_range: 0.0, f8c: 0.0,
    width_base: 0.0, width_range: 0.0, pulse_base: 0.0, pulse_range: 0.0, pulse_time: 0.0, fa4: 0.0, end_width: 0.0,
    end_alpha: 0.0, rad_base: 0.0, rad_range: 0.0, rad2_base: 0.0, rad2_range: 0.0, jitter: 0.0, turn_base: 0.0,
    turn_range: 0.0, step_x_base: 0.0, step_x_range: 0.0, step_y_base: 0.0, step_y_range: 0.0, crawl_x_base: 0.0,
    crawl_x_range: 0.0, crawl_y_base: 0.0, crawl_y_range: 0.0, fade_in: 0.0, fade_out: 0.0 };
const CADENA0: Cadena = Cadena { flags: 0, pos: [0.0; 3], dir: [0.0, 0.0, 1.0], scale: 1.0, tex: 0, hoja: 0,
    param: Blk(&[]), keys: Blk(&[]), cur: CLAVE0, tiras: [TIRA0; TIRAS], mtx: ptcl::IDENT, slot: 0, node_count: 0,
    time: 0.0, life: 0.0, spawn_wait: 0.0, delay: 0.0, end_wait: 0.0, key_t: 0.0, key_end: 0.0, key_mid: 0.0,
    rot_x: [0.0; 4], rot_y: [0.0; 4], rot_z: 0.0 };

/// Un tramo de cinta listo para dibujar (EftChain_DrawStrand): esquinas 0 / 1 en el nodo `a`, 2 / 3 en el
/// siguiente `b`, uv, colores 0..255 (0x80 = 1) de los dos nodos.
#[derive(Clone, Copy)]
#[allow(dead_code)]
pub struct Tramo {
    pub esq: [V3; 4],
    pub a: V3,
    pub b: V3,
    pub col_a: [f32; 4],
    pub col_b: [f32; 4],
}

/// Alfa de un vértice del tramo para el GE (EftChain_DrawStrand pasa Vec4_ToInt del color del nodo; 0x80 = 1 en el
/// GS): (primera pasada, segunda pasada). Con la capa aditiva el GS no recorta el alfa a 1 y el sobrebrillo va en la
/// segunda pasada (`ptcl::alfa_aditiva`); con la normal, el alfa x2 recortado y sin segunda pasada.
pub fn alfas_tramo(aditiva: bool, a: f32) -> (u32, u32) {
    if aditiva { ptcl::alfa_aditiva(a) } else { (((a.max(0.0) as u32).min(255) * 2).min(255), 0) }
}

/// gEftChainList y la reserva de nodos de gEftChain.
pub struct Modulo {
    pub(crate) cadenas: [Cadena; MAX_CADENAS],
    nodos: [Nodo; NODOS],
    cursor: usize,
    pub azar: Azar,
}

fn div(a: f32, b: f32) -> f32 {
    if b != 0.0 { a / b } else { 0.0 }
}
fn fila(p: &Blk, n: usize, k: usize) -> f32 {
    p.f(0x14 + n * 12 + k * 4)
}
fn v4(b: &Blk, o: usize) -> [f32; 4] {
    [b.f(o), b.f(o + 4), b.f(o + 8), b.f(o + 12)]
}
fn mtx_dir(dir: V3) -> M3 {
    let d = [dir[0].clamp(-1.0, 1.0), dir[1].clamp(-1.0, 1.0), dir[2].clamp(-1.0, 1.0)];
    let pitch = ptcl::asin(-d[1]);
    let yaw = crate::batalla::atan2(d[0], d[2]);
    ptcl::rot_y(&ptcl::rot_x(&ptcl::IDENT, pitch), yaw)
}

impl Cadena {
    /// EftChain_SetKey.
    fn poner_clave(&mut self, k: usize) {
        let (p, ks) = (self.param, self.keys);
        let o = &mut self.cur;
        o.col_base = v4(&ks, k * 16);
        o.col_range = v4(&ks, 0x30 + k * 16);
        o.col2_base = v4(&ks, 0x60 + k * 16);
        o.col2_range = v4(&ks, 0x90 + k * 16);
        for (j, base) in [0xC0usize, 0xD8, 0xF0].into_iter().enumerate() {
            let (a, b) = (ks.f(base + k * 8), ks.f(base + k * 8 + 4));
            o.mul_base[j] = a;
            o.mul_range[j] = b - a;
        }
        o.mul_time = ks.f(0x108 + k * 4) * 30.0;
        let r = |n: usize| fila(&p, n, k);
        o.spawn_wait = r(0) * 30.0;
        o.f60 = r(1) * PI;
        o.f64 = r(2) * PI;
        o.f68 = r(3) * PI;
        o.f6c = r(4) * PI;
        o.f70 = r(5) * PI;
        o.f74 = r(6) * PI;
        o.node_count = r(7);
        o.grow_rate = r(8);
        o.shrink_rate = r(9);
        o.life_base = r(10) * 30.0;
        o.life_range = r(11) * 30.0;
        o.f8c = r(12);
        o.width_base = r(13);
        o.width_range = r(14);
        o.pulse_base = r(15);
        o.pulse_range = r(16) - r(15);
        o.pulse_time = r(17) * 30.0;
        o.fa4 = r(18);
        o.end_width = r(19);
        o.end_alpha = r(20);
        o.rad_base = r(21);
        o.rad_range = r(22);
        o.rad2_base = r(23);
        o.rad2_range = r(24);
        o.jitter = r(25);
        o.turn_base = r(27);
        o.turn_range = r(28);
        o.step_x_base = r(29) * PI;
        o.step_x_range = r(30) * PI;
        o.step_y_base = r(31) * PI;
        o.step_y_range = r(32) * PI;
        o.crawl_x_base = r(33) * PI;
        o.crawl_x_range = r(34) * PI;
        o.crawl_y_base = r(35) * PI;
        o.crawl_y_range = r(36) * PI;
        o.fade_in = r(37) * 30.0;
        o.fade_out = r(38) * 30.0;
    }

    /// EftChain_BlendKeys (con las rarezas del original, ver el comentario del módulo).
    fn mezclar_claves(&mut self) {
        let (p, ks) = (self.param, self.keys);
        let (mut t, mid) = (self.key_t, self.key_mid);
        let (k0, k1) = if t < mid {
            t = div(t, mid);
            (0, 1)
        } else {
            t = div(t - mid, self.key_end - mid);
            (1, 2)
        };
        let o = &mut self.cur;
        let l4 = |base: usize| -> [f32; 4] {
            let (a, b) = (v4(&ks, base + k0 * 16), v4(&ks, base + k1 * 16));
            [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t, a[3] + (b[3] - a[3]) * t]
        };
        o.col_base = l4(0);
        o.col_range = l4(0x30);
        o.col2_base = l4(0x60);
        o.col2_range = l4(0x90);
        for (j, base) in [0xC0usize, 0xD8, 0xF0].into_iter().enumerate() {
            let l = |i: usize| {
                let (a, b) = (ks.f(base + k0 * 8 + i * 4), ks.f(base + k1 * 8 + i * 4));
                a + (b - a) * t
            };
            o.mul_base[j] = l(0);
            o.mul_range[j] = l(1) - l(0);
        }
        let (m0, m1) = (ks.f(0x108 + k0 * 4), ks.f(0x108 + k1 * 4));
        o.mul_time = (m0 + (m1 - m0) * t) * 30.0;
        let r0 = |n: usize| fila(&p, n, k0);
        let d = |n: usize| fila(&p, n, k1) - fila(&p, n, k0);
        let l = |n: usize| r0(n) + d(n) * t;
        o.spawn_wait = l(0) * 30.0;
        o.f60 = l(1) * PI;
        o.f64 = (r0(2) + d(1) * t) * PI;
        o.f68 = l(3) * PI;
        o.f6c = (r0(4) + d(3) * t) * PI;
        o.f70 = l(5) * PI;
        o.f74 = (r0(6) + d(5) * t) * PI;
        o.node_count = l(7);
        o.grow_rate = l(8);
        o.shrink_rate = l(9);
        o.life_base = l(10) * 30.0;
        o.life_range = l(11) * 30.0;
        o.f8c = l(12);
        o.width_base = l(13);
        o.width_range = l(14);
        o.pulse_base = l(15);
        o.pulse_range = l(16) - l(15);
        o.pulse_time = l(17) * 30.0;
        o.fa4 = l(18);
        o.end_width = l(19);
        o.end_alpha = r0(20) + d(9) * t;
        o.rad_base = l(21);
        o.rad_range = l(22);
        o.rad2_base = l(23);
        o.rad2_range = l(24);
        o.jitter = l(25);
        o.turn_base = l(27);
        o.turn_range = l(28);
        o.step_x_base = l(29);
        o.step_x_range = l(30);
        o.step_y_base = l(31);
        o.step_y_range = l(32);
        o.crawl_x_base = l(33);
        o.crawl_x_range = l(34);
        o.crawl_y_base = l(35);
        o.crawl_y_range = l(36);
        o.fade_in = l(37) * 30.0;
        o.fade_out = l(38) * 30.0;
    }
}

/// La reserva de nodos y su cursor (lo que las funciones de una tira necesitan además de la parte).
struct Reserva<'a> {
    nodos: &'a mut [Nodo; NODOS],
    cursor: &'a mut usize,
    az: &'a mut Azar,
}

impl Reserva<'_> {
    /// EftChain_AllocNodes: hasta `n` nodos libres por turno desde el cursor, enlazados.
    fn tomar(&mut self, t: &mut Tira, n: i32) {
        let mut cuenta = 0;
        let mut prev = NIL;
        let mut idx = *self.cursor;
        for _ in 0..NODOS {
            if self.nodos[idx].flags == 0 {
                self.nodos[idx] = NODO0;
                if prev == NIL {
                    t.head = idx as i16;
                } else {
                    self.nodos[prev as usize].next = idx as i16;
                }
                *self.cursor = idx + 1;
                prev = idx as i16;
                if *self.cursor >= NODOS {
                    *self.cursor = 0;
                }
                cuenta += 1;
                if cuenta >= n {
                    break;
                }
            }
            idx += 1;
            if idx >= NODOS {
                idx = 0;
            }
        }
        t.count = cuenta;
    }

    /// EftChain_FreeNodes.
    fn soltar(&mut self, t: &mut Tira) {
        let mut i = t.head;
        while i != NIL {
            let n = &mut self.nodos[i as usize];
            i = n.next;
            n.flags = 0;
        }
        t.head = NIL;
    }

    fn randf(&mut self) -> f32 {
        self.az.f()
    }

    /// EftChain_InitStrand.
    fn colocar(&mut self, w: &Cadena, t: &mut Tira) {
        let k = &w.cur;
        let mut r = k.rad_base + k.rad_range * self.randf();
        let step = k.rad2_base + k.rad2_range * self.randf();
        let step = div(step - r, t.count as f32);
        r *= w.scale;
        let step = step * w.scale;
        let mut prev = [0.0f32; 3];
        let mut d = [0.0f32; 3];
        let mut i = 0;
        let mut ni = t.head;
        while ni != NIL {
            let m = ptcl::rot_z(&ptcl::rot_y(&ptcl::rot_x(&ptcl::IDENT, t.rot_x), t.rot_y), t.rot_z);
            let mut dir = ptcl::aplicar(&m, [0.0, 0.0, 1.0]);
            if w.flags & F_ORIENTED != 0 {
                dir = ptcl::aplicar(&w.mtx, dir);
            }
            let (a, b, c) = (self.randf(), self.randf(), self.randf());
            let (e, f, g) = (self.randf(), self.randf(), self.randf());
            let n = &mut self.nodos[ni as usize];
            n.flags |= 1;
            n.radius = r;
            n.pos = esc(dir, r);
            if i == 0 {
                n.jit = [0.0; 3];
                n.amp = 0.0;
            } else {
                d = res(n.pos, prev);
                n.amp = crate::sqrt(ptcl::punto(d, d)) * k.jitter;
                n.jit = [n.amp * (a - b), n.amp * (c - e), n.amp * (f - g)];
            }
            prev = n.pos;
            let last = n.next == NIL;
            let (wa, wb) = (self.az.f(), self.az.f());
            let n = &mut self.nodos[ni as usize];
            n.wa = k.width_base + k.width_range * wa;
            n.wb = k.width_base + k.width_range * wb;
            if i == 0 || last {
                n.wa *= 0.2;
                n.wb *= 0.2;
            }
            n.color = t.color;
            r += step;
            i += 1;
            t.rot_x = ptcl::envolver(t.rot_x + t.step_x);
            t.rot_y = ptcl::envolver(t.rot_y + t.step_y);
            ni = n.next;
        }
        t.drift = d;
    }

    /// EftChain_UpdateStrand.
    fn mover(&mut self, w: &Cadena, t: &mut Tira) {
        let kind = w.param.b(pa::KIND);
        let jitter = w.cur.jitter;
        let mut i = 0;
        let mut ni = t.head;
        while ni != NIL {
            let fi = i as f32;
            let next = self.nodos[ni as usize].next;
            {
                let n = &mut self.nodos[ni as usize];
                if fi < t.shown {
                    n.flags |= 2;
                } else {
                    n.flags &= !2;
                }
            }
            if t.flags & T_GROWN != 0 {
                if kind == 1 {
                    if next != NIL {
                        let (p, j) = (self.nodos[next as usize].pos, self.nodos[next as usize].jit);
                        let n = &mut self.nodos[ni as usize];
                        n.pos = p;
                        n.jit = j;
                    } else {
                        let m = ptcl::rot_y(&ptcl::rot_x(&ptcl::IDENT, t.rot_x), t.rot_y);
                        let dir = ptcl::aplicar(&m, [0.0, 0.0, 1.0]);
                        let r6 = [self.randf(), self.randf(), self.randf(), self.randf(), self.randf(), self.randf()];
                        let n = &mut self.nodos[ni as usize];
                        let old = n.pos;
                        n.pos = esc(dir, n.radius);
                        let d = res(old, n.pos);
                        n.amp = crate::sqrt(ptcl::punto(d, d)) * jitter;
                        n.jit = [n.amp * (r6[0] - r6[1]), n.amp * (r6[2] - r6[3]), n.amp * (r6[4] - r6[5])];
                        t.rot_x += t.crawl_x;
                        t.rot_y = ptcl::envolver(ptcl::envolver(t.rot_x) + t.crawl_y);
                    }
                } else {
                    let r6 = [self.randf(), self.randf(), self.randf(), self.randf(), self.randf(), self.randf()];
                    let n = &mut self.nodos[ni as usize];
                    n.pos = sum(n.pos, t.drift);
                    n.jit = [n.amp * (r6[0] - r6[1]), n.amp * (r6[2] - r6[3]), n.amp * (r6[4] - r6[5])];
                }
            }
            let n = &mut self.nodos[ni as usize];
            n.world = sum(sum(sum(w.pos, t.pos), n.pos), n.jit);
            n.color = t.color;
            n.color[3] *= t.alpha;
            if n.color[3] > 255.0 {
                n.color[3] = 255.0;
            }
            if kind == 0 || kind == 2 {
                if t.shown - 1.0 <= fi {
                    n.color[3] *= 0.0;
                } else if t.shown - 2.0 <= fi {
                    n.color[3] *= 0.5;
                }
            }
            i += 1;
            ni = next;
        }
    }

    /// EftChain_StartStrand. false si no hay 3 nodos.
    fn empezar(&mut self, w: &mut Cadena, ti: usize) -> bool {
        let mut t = w.tiras[ti];
        t.head = NIL;
        self.tomar(&mut t, w.node_count);
        if t.count < 3 {
            self.soltar(&mut t);
            w.tiras[ti] = t;
            return false;
        }
        let k = w.cur;
        t.flags |= T_ON;
        let life = k.life_base + k.life_range * self.randf();
        t.time = 0.0;
        t.life = life;
        t.f7c = life * k.f8c;
        t.end_at = life * k.fa4;
        t.fade_at = life - k.fade_out;
        if k.shrink_rate <= t.time {
            t.flags |= T_SHRUNK;
        } else {
            t.shrink_at = life - t.count as f32 / k.shrink_rate;
        }
        t.shown = 0.0;
        t.width = 1.0;
        let r = self.randf();
        for j in 0..4 {
            t.col_a[j] = k.col_base[j] + k.col_range[j] * r;
        }
        let r = self.randf();
        for j in 0..4 {
            t.col_b[j] = k.col2_base[j] + k.col2_range[j] * r - t.col_a[j];
        }
        t.color = t.col_a;
        if w.param.b(pa::KIND) == 2 {
            let a = k.f60 + k.f64 * self.randf();
            let b = k.f70 + k.f74 * self.randf();
            t.rot_x = ptcl::envolver(a);
            t.rot_y = 0.0;
            t.rot_z = w.rot_z;
            w.rot_z = ptcl::envolver(w.rot_z + b);
        } else {
            t.rot_x = w.rot_x[w.slot];
            t.rot_y = w.rot_y[w.slot];
            t.rot_z = w.rot_z;
        }
        let impar = w.slot & 1 != 0;
        let sx = k.step_x_base + k.step_x_range * self.randf();
        let sy = k.step_y_base + k.step_y_range * self.randf();
        t.step_x = if impar { -sx } else { sx };
        t.step_y = if impar { -sy } else { sy };
        self.colocar(w, &mut t);
        let cx = k.crawl_x_base + k.crawl_x_range * self.randf();
        let cy = k.crawl_y_base + k.crawl_y_range * self.randf();
        t.crawl_x = if impar { -cx } else { cx };
        t.crawl_y = if impar { -cy } else { cy };
        let r = k.turn_base + k.turn_range * self.randf();
        t.crawl_x *= r;
        t.crawl_y *= r;
        t.drift = esc(t.drift, r);
        match w.param.b(pa::OFFSET_MODE) {
            0 => t.flags |= T_DRIFT,
            1 => {
                if self.az.u() & 1 == 0 {
                    t.flags |= T_DRIFT;
                }
            }
            _ => {}
        }
        t.fade_in = k.fade_in;
        if t.fade_in <= 0.0 {
            t.flags |= T_FADED_IN;
        }
        t.fade_out = k.fade_out;
        if t.fade_out <= 0.0 {
            t.flags |= T_FADED_OUT;
        } else {
            t.fade_out_t = t.fade_out;
        }
        w.tiras[ti] = t;
        true
    }

    /// EftChain_UpdateStrands.
    fn actualizar_tiras(&mut self, w: &mut Cadena) {
        let pf = w.param.u32(pa::FLAGS);
        let k = w.cur;
        for ti in 0..TIRAS {
            let mut t = w.tiras[ti];
            if t.flags & T_ON == 0 {
                continue;
            }
            if t.flags & T_DEAD != 0 {
                self.soltar(&mut t);
                t.flags = 0;
                w.tiras[ti] = t;
                continue;
            }
            let tt = if t.life > 0.0 { (t.time / t.life).min(1.0) } else { 1.0 };
            if t.flags & T_F40 == 0 && t.f7c <= t.time {
                t.flags |= T_F40;
            }
            if t.flags & T_GROWN == 0 {
                t.shown += k.grow_rate;
                if t.count as f32 <= t.shown {
                    t.shown = t.count as f32;
                    t.flags |= T_GROWN;
                }
            }
            if t.flags & T_SHRUNK == 0 && t.shrink_at <= t.time {
                t.shown -= k.shrink_rate;
                if t.shown <= 0.0 {
                    t.shown = 0.0;
                    t.flags |= T_SHRUNK;
                }
            }
            if t.flags & T_ENDING == 0 {
                if t.end_at <= t.time {
                    t.width = k.end_width;
                    t.alpha = k.end_alpha;
                    t.flags |= T_ENDING;
                }
            } else {
                t.width = 1.0;
                t.alpha = 1.0;
            }
            if pf & 4 != 0 && k.pulse_time > 0.0 {
                let u = t.pulse_t / k.pulse_time;
                t.width *= k.pulse_base + k.pulse_range * u;
                if t.flags & T_PULSE_DOWN == 0 {
                    t.pulse_t += 1.0;
                    if k.pulse_time <= t.pulse_t {
                        t.pulse_t = k.pulse_time;
                        t.flags |= T_PULSE_DOWN;
                    }
                } else {
                    t.pulse_t -= 1.0;
                    if t.pulse_t <= 0.0 {
                        t.pulse_t = 0.0;
                        t.flags &= !T_PULSE_DOWN;
                    }
                }
            }
            if t.flags & T_DRIFT != 0 {
                for j in 0..4 {
                    t.color[j] = t.col_b[j] * tt + t.col_a[j];
                }
            } else {
                t.color = t.col_a;
            }
            for c in t.color.iter_mut() {
                *c = c.clamp(0.0, 255.0);
            }
            if t.flags & T_FADED_IN == 0 {
                let u = div(t.fade_in_t, t.fade_in);
                t.fade_in_t += 1.0;
                if t.fade_in <= t.fade_in_t {
                    t.flags |= T_FADED_IN;
                } else {
                    t.color[3] *= u;
                }
            }
            if t.time >= t.fade_at {
                if t.flags & T_FADED_OUT == 0 {
                    let u = div(t.fade_out_t, t.fade_out);
                    t.fade_out_t -= 1.0;
                    if t.fade_out_t > 0.0 {
                        t.color[3] *= u;
                    } else {
                        t.color[3] = 0.0;
                        t.flags |= T_FADED_OUT;
                    }
                } else {
                    t.color[3] = 0.0;
                }
            }
            if pf & 8 != 0 && k.mul_time > 0.0 {
                let u = t.mul_t / k.mul_time;
                for j in 0..3 {
                    t.color[j] *= k.mul_base[j] + k.mul_range[j] * u;
                }
                if t.flags & T_MUL_DOWN == 0 {
                    t.mul_t += 1.0;
                    if k.mul_time <= t.mul_t {
                        t.mul_t = k.mul_time;
                        t.flags |= T_MUL_DOWN;
                    }
                } else {
                    t.mul_t -= 1.0;
                    if t.mul_t <= 0.0 {
                        t.mul_t = 0.0;
                        t.flags &= !T_MUL_DOWN;
                    }
                }
            }
            if t.color[3] <= 0.0 || t.width <= 0.0 || t.alpha <= 0.0 {
                t.flags &= !T_VISIBLE;
            } else {
                t.flags |= T_VISIBLE;
            }
            self.mover(w, &mut t);
            t.time += 1.0;
            if t.life <= t.time && t.color[3] <= 0.0 {
                t.flags |= T_DEAD;
            }
            w.tiras[ti] = t;
        }
    }

    /// EftChain_Spawn.
    fn lanzar(&mut self, w: &mut Cadena) {
        if w.spawn_wait > 0.0 {
            return;
        }
        let (cb, cr) = (w.param.b(pa::COUNT_BASE) as i32, w.param.b(pa::COUNT_RANGE) as i32);
        let mut lleno = false;
        // spawnWait <= 0 sin avance (dato 0) no puede atascar el bucle: una ráfaga por paso como máximo de más
        let mut vueltas = 0;
        loop {
            let mut n = cb;
            if cr >= 2 {
                n += (self.az.u() % cr as u32) as i32;
            }
            while n > 0 {
                lleno = true;
                let mut libre = None;
                for i in 0..TIRAS {
                    if w.tiras[i].flags == 0 {
                        w.tiras[i] = TIRA0;
                        libre = Some(i);
                        lleno = false;
                        break;
                    }
                }
                let Some(ti) = libre else { break };
                if !self.empezar(w, ti) {
                    break;
                }
                let k = w.cur;
                let a = k.f60 + k.f64 * self.randf();
                let b = k.f68 + k.f6c * self.randf();
                let s = w.slot;
                if s & 1 == 0 {
                    w.rot_x[s] += a;
                    w.rot_y[s] += b;
                } else {
                    w.rot_x[s] -= a;
                    w.rot_y[s] -= b;
                }
                w.rot_x[s] = ptcl::envolver(w.rot_x[s]);
                w.rot_y[s] = ptcl::envolver(w.rot_y[s]);
                w.slot = (s + 1) % 4;
                n -= 1;
            }
            w.spawn_wait += w.cur.spawn_wait;
            vueltas += 1;
            if lleno || w.spawn_wait > 0.0 || vueltas >= TIRAS {
                break;
            }
        }
    }

    /// EftChain_Update.
    fn actualizar(&mut self, w: &mut Cadena) {
        if w.delay <= 0.0 {
            if w.flags & F_ENDING == 0 || w.end_wait > 0.0 {
                if w.spawn_wait <= 0.0 {
                    self.lanzar(w);
                } else {
                    w.spawn_wait -= 1.0;
                }
            }
            self.actualizar_tiras(w);
            if w.param.u32(pa::FLAGS) & 1 != 0 && w.key_t <= w.key_end {
                w.mezclar_claves();
                w.key_t += 1.0;
                if w.key_end <= w.key_t {
                    w.poner_clave(2);
                }
            }
            if w.flags & F_ENDLESS == 0 {
                w.time += 1.0;
                if w.life <= w.time {
                    w.flags |= F_ENDING;
                }
            }
        } else {
            w.delay -= 1.0;
        }
        if w.flags & F_ENDING != 0 {
            if w.end_wait > 0.0 {
                w.end_wait -= 1.0;
            }
            if w.end_wait <= 0.0 && w.tiras.iter().all(|t| t.flags == 0) {
                w.flags |= F_DEAD;
            }
        }
        if w.flags & F_DEAD != 0 {
            for t in w.tiras.iter_mut() {
                self.soltar(t);
                t.flags = 0;
            }
            w.flags = 0;
        }
    }
}

impl Modulo {
    pub const fn nuevo() -> Modulo {
        Modulo { cadenas: [CADENA0; MAX_CADENAS], nodos: [NODO0; NODOS], cursor: 0, azar: Azar(0x5EED_C4A1) }
    }

    pub fn vaciar(&mut self) {
        for c in self.cadenas.iter_mut() {
            *c = CADENA0;
        }
        for n in self.nodos.iter_mut() {
            *n = NODO0;
        }
        self.cursor = 0;
    }

    /// Vacía solo lo que no es del conjunto `conj` (`hoja >> 16`): al cambiar de forma se recargan los archivos de la
    /// carga y de las técnicas, no el de la transformación (main.rs: cargar_carga / cargar_tecnicas).
    pub fn vaciar_salvo(&mut self, conj: usize) {
        for h in 0..self.cadenas.len() {
            if self.cadenas[h].flags != 0 && self.cadenas[h].hoja >> 16 != conj {
                let mut w = self.cadenas[h];
                let mut r = Reserva { nodos: &mut self.nodos, cursor: &mut self.cursor, az: &mut self.azar };
                for t in w.tiras.iter_mut() {
                    r.soltar(t);
                }
                self.cadenas[h] = CADENA0;
            }
        }
    }

    fn c(&mut self, h: usize) -> Option<&mut Cadena> {
        self.cadenas.get_mut(h).filter(|c| c.flags & F_ON != 0)
    }

    /// EftChain_Create + EftChain_Init. None con las 10 ocupadas.
    pub fn crear(&mut self, a: &Arg) -> Option<usize> {
        let h = self.cadenas.iter().position(|c| c.flags == 0)?;
        let mut w = CADENA0;
        w.param = a.param;
        w.keys = a.keys;
        w.pos = a.pos;
        w.dir = a.dir;
        w.scale = a.size;
        w.tex = a.tex;
        w.hoja = a.hoja;
        w.flags = F_ON;
        let pf = a.param.u32(pa::FLAGS);
        if a.param.b(pa::KIND) == 2 || pf & 0x10 != 0 {
            w.flags |= F_ORIENTED;
        }
        if a.life <= 0.0 {
            w.flags |= F_ENDLESS;
        } else {
            w.life = a.life * 30.0;
        }
        w.mtx = mtx_dir(a.dir);
        w.rot_x = [0.0, PI, 0.0, PI];
        w.rot_y = [0.0, 0.0, PI, PI];
        if pf & 1 != 0 {
            w.key_end = a.param.f(pa::KEY_TIME) * 30.0;
            w.key_mid = w.key_end * a.param.f(pa::KEY_MID);
            w.poner_clave(0);
        } else {
            w.poner_clave(2);
        }
        w.node_count = w.cur.node_count as i32;
        self.cadenas[h] = w;
        Some(h)
    }

    pub fn vivo(&self, h: usize) -> bool {
        self.cadenas.get(h).map(|c| c.flags & F_ON != 0).unwrap_or(false)
    }
    #[allow(dead_code)]
    pub fn vivos(&self) -> usize {
        self.cadenas.iter().filter(|c| c.flags & F_ON != 0).count()
    }
    #[allow(dead_code)]
    pub fn pos(&self, h: usize) -> V3 {
        self.cadenas.get(h).map(|c| c.pos).unwrap_or([0.0; 3])
    }
    /// EftChain_SetParam3: nodos por tira, 3..7.
    pub fn poner_nodos(&mut self, h: usize, v: i32) {
        if let Some(c) = self.c(h) {
            c.node_count = if v < 3 { 3 } else if v >= 8 { 7 } else { v };
        }
    }
    /// EftChain_SetParam5 / SetParam6: retraso de inicio y espera del final (pasos).
    pub fn retrasos(&mut self, h: usize, delay: f32, fin: f32) {
        if let Some(c) = self.c(h) {
            c.delay = delay;
            c.end_wait = fin;
        }
    }
    /// EftChain_SetParam6.
    pub fn retrasos_fin(&mut self, h: usize, fin: f32) {
        if let Some(c) = self.c(h) {
            c.end_wait = fin;
        }
    }
    /// EftChain_SetViewOnly: solo en la vista del luchador (siempre aquí) y delante de todo (EFT_ARC_WHITE).
    pub fn delante(&mut self, h: usize) {
        if let Some(c) = self.c(h) {
            c.flags |= F_FRONT;
        }
    }
    pub fn poner_pos(&mut self, h: usize, p: V3) {
        if let Some(c) = self.c(h) {
            c.pos = p;
        }
    }
    /// EftChain_Warp: mueve el origen y recoloca ya todos los nodos.
    pub fn saltar(&mut self, h: usize, p: V3) {
        let Some(c) = self.cadenas.get_mut(h).filter(|c| c.flags & F_ON != 0) else { return };
        c.pos = p;
        for t in c.tiras.iter().filter(|t| t.flags & T_ON != 0) {
            let mut i = t.head;
            while i != NIL {
                let n = &mut self.nodos[i as usize];
                n.world = sum(sum(sum(p, t.pos), n.pos), n.jit);
                i = n.next;
            }
        }
    }
    pub fn poner_dir(&mut self, h: usize, d: V3) {
        if let Some(c) = self.c(h) {
            c.dir = d;
            c.mtx = mtx_dir(d);
        }
    }
    pub fn poner_tamano(&mut self, h: usize, s: f32) {
        if let Some(c) = self.c(h) {
            c.scale = s;
        }
    }
    /// EftChain_Stop: deja de lanzar tiras tras la espera del final y muere cuando no queda ninguna.
    pub fn parar(&mut self, h: usize) {
        if let Some(c) = self.c(h) {
            c.flags |= F_ENDING;
        }
    }
    /// EftChain_Kill: muere en su siguiente actualización.
    pub fn matar(&mut self, h: usize) {
        if let Some(c) = self.c(h) {
            c.flags |= F_DEAD;
        }
    }

    /// Los tramos de la tira `ti` (EftChain_DrawStrand): uno por par de nodos con el primero mostrado; `ojo` en
    /// coordenadas del juego.
    pub fn tramos(&self, h: usize, ti: usize, ojo: V3, f: &mut dyn FnMut(Tramo)) {
        let Some(w) = self.cadenas.get(h).filter(|c| c.flags & F_ON != 0) else { return };
        let Some(t) = w.tiras.get(ti).filter(|t| t.flags & (T_VISIBLE | T_ON) != 0) else { return };
        let mut prev: Option<(V3, V3)> = None;
        let mut i = t.head;
        while i != NIL {
            let n = &self.nodos[i as usize];
            if n.next != NIL && n.flags & 2 != 0 {
                let nx = &self.nodos[n.next as usize];
                let side = norm(cruz(res(nx.world, n.world), res(n.world, ojo)));
                let (q0, q1) = match prev {
                    Some(p) => p,
                    None => (sum(n.world, esc(side, n.wa * t.width)), res(n.world, esc(side, n.wb * t.width))),
                };
                let q2 = sum(nx.world, esc(side, nx.wa * t.width));
                let q3 = res(nx.world, esc(side, nx.wb * t.width));
                prev = Some((q2, q3));
                f(Tramo { esq: [q0, q1, q2, q3], a: n.world, b: nx.world, col_a: n.color, col_b: nx.color });
            }
            i = n.next;
        }
    }

    /// Un paso de 1/30 s de todas las partes (EftChain_Update).
    pub fn paso(&mut self) {
        let mut r = Reserva { nodos: &mut self.nodos, cursor: &mut self.cursor, az: &mut self.azar };
        for c in self.cadenas.iter_mut() {
            if c.flags != 0 {
                r.actualizar(c);
            }
        }
    }
}

#[cfg(target_os = "psp")]
#[path = "../dibujo/cadena.rs"]
mod dibujo;
