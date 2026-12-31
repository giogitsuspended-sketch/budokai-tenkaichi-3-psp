//! Sprites: tipo 16 de los paquetes de efectos (módulo EftBill, src/battle/eft_z.c, el mismo módulo que EftLine en
//! la primera mitad del archivo; tipos en include/battle/eft_z.h y eft_y.h). Un cuadro con textura en el punto del
//! emisor: forma 0 de cara a la cámara (EftGfx_DrawSprite / EftPrim_DrawQuadDepth), forma 1 a lo largo de su
//! dirección (EftLine_DrawSprite / DrawClipped). Lo crea EftEmit_SpawnType16 (efectos/emisor.rs). 40 sprites
//! (EftBillMgr_Init).
//!
//! Cada sprite lleva sus dos bloques de definición: `def` (EftBillDef = EftLineDef: flags, mezcla, forma, hoja de
//! fotogramas, fundidos, giro, tamaño y pulsos por clave) y `def2` (EftLineDef2: color y pulso de color por clave).
//! EftLine_SetKey escribe la clave con los nombres de EftLineCur sobre EftBillKey: u / v / q son el pulso de color,
//! `scroll` su periodo, `width` / `length` el ancho y el alto, b / c los pulsos de ancho y de alto.
//!
//! Se simula en coordenadas del juego, 30 pasos por segundo; el dibujo está en efectos/dibujo/sprite.rs.
//! Diferencias: generador aleatorio propio para el ángulo y el giro iniciales (el juego usa rand() de libc);
//! BtlScene_IsEffectStopped / IsEffectHidden no se portan (siempre activos).

use crate::ptcl::{cruz, esc, norm, res, sum, Blk, V3};

pub const MAX_SPRITES: usize = 40;
const PI: f32 = 3.14159265;

// EFT_BILL_* (eft_z.h)
const F_ALIVE: u32 = 0x1;
const F_ENDING: u32 = 0x2;
const F_DEAD: u32 = 0x4;
const F_VISIBLE: u32 = 0x8;
const F_NO_LIFE: u32 = 0x10;
pub(crate) const F_FRONT: u32 = 0x20;
const F_FADED_IN: u32 = 0x40;
const F_FADED_OUT: u32 = 0x80;
const F_W_DOWN: u32 = 0x100;
const F_H_DOWN: u32 = 0x200;
const F_COL_DOWN: u32 = 0x400;

/// EftBillDef / EftLineDef (bloque a de la definición).
#[allow(dead_code)]
pub mod df {
    pub const FLAGS: usize = 0x00; // 1 claves animadas, 2 cuadro con profundidad, 4 pulso de tamaño, 8 hoja de fotogramas, 0x10 pulso de color
    pub const BLEND: usize = 0x04;
    pub const SHAPE: usize = 0x05;
    pub const COLS: usize = 0x06;
    pub const ROWS: usize = 0x07;
    pub const FRAME_TIME: usize = 0x08;
    pub const FADE_IN: usize = 0x0C;
    pub const FADE_OUT: usize = 0x10;
    pub const KEY_TIME: usize = 0x14;
    pub const KEY_SPLIT: usize = 0x18;
    pub const SPIN: usize = 0x1C;
    pub const WIDTH: usize = 0x28;
    pub const LENGTH: usize = 0x34;
    pub const B0: usize = 0x40;
    pub const B1: usize = 0x4C;
    pub const B_TIME: usize = 0x58;
    pub const C0: usize = 0x64;
    pub const C1: usize = 0x70;
    pub const C_TIME: usize = 0x7C;
    pub const SPIN_RANGE: usize = 0x88;
    pub const ANGLE_RANGE: usize = 0x8C;
}
/// EftLineDef2 (bloque b).
mod d2 {
    pub const COLOR: usize = 0x00;
    pub const U: usize = 0x30;
    pub const V: usize = 0x48;
    pub const Q: usize = 0x60;
    pub const SCROLL: usize = 0x78;
}

/// Lo que EftEmit_SpawnType16 le pasa a EftBill_Create (EftEmitArgA) y los rand() de EftBill_Init.
pub struct Arg {
    pub pos: V3,
    pub dir: V3,
    /// Textura de la hoja (EftSetDef.unk2).
    pub tex: usize,
    /// Segundos; <= 0: hasta que lo paren.
    pub life: f32,
    pub size: f32,
    /// Hoja de texturas: `(id del conjunto << 16) | entrada`.
    pub hoja: usize,
    pub def: Blk,
    pub def2: Blk,
    /// Los dos RANDF() (0..1) de EftBill_Init: ángulo y giro iniciales.
    pub angulo: f32,
    pub giro: f32,
}

/// EftBillKey: los valores animados de la clave actual.
#[derive(Clone, Copy)]
struct Clave {
    color: [f32; 4],
    pulse_col: [f32; 3],
    pulse_col_amp: [f32; 3],
    pulse_col_time: f32,
    spin: f32,
    w: f32,
    h: f32,
    pulse_w: f32,
    pulse_w_amp: f32,
    pulse_w_time: f32,
    pulse_h: f32,
    pulse_h_amp: f32,
    pulse_h_time: f32,
}
const CLAVE0: Clave = Clave { color: [0.0; 4], pulse_col: [0.0; 3], pulse_col_amp: [0.0; 3], pulse_col_time: 0.0,
    spin: 0.0, w: 0.0, h: 0.0, pulse_w: 0.0, pulse_w_amp: 0.0, pulse_w_time: 0.0, pulse_h: 0.0, pulse_h_amp: 0.0,
    pulse_h_time: 0.0 };

/// EftBill.
#[derive(Clone, Copy)]
pub(crate) struct Sprite {
    pub(crate) flags: u32,
    pub(crate) pos: V3,
    pub(crate) dir: V3,
    pub(crate) tex: usize,
    size: f32,
    pub(crate) hoja: usize,
    pub(crate) def: Blk,
    def2: Blk,
    key: Clave,
    pub(crate) color: [f32; 4],
    pub(crate) u0: f32,
    pub(crate) u1: f32,
    pub(crate) v0: f32,
    pub(crate) v1: f32,
    frame: i32,
    frame_count: i32,
    pub(crate) du: f32,
    pub(crate) dv: f32,
    frame_timer: f32,
    frame_time: f32,
    life: f32,
    delay: f32,
    end_delay: f32,
    key_timer: f32,
    key_time: f32,
    key_split: f32,
    pub(crate) angle: f32,
    spin: f32,
    pub(crate) w: f32,
    pub(crate) h: f32,
    pulse_w_timer: f32,
    pulse_h_timer: f32,
    pulse_col_timer: f32,
    fade_in: f32,
    fade_out: f32,
    fade_in_len: f32,
    fade_out_len: f32,
}
const SPRITE0: Sprite = Sprite { flags: 0, pos: [0.0; 3], dir: [0.0; 3], tex: 0, size: 0.0, hoja: 0, def: Blk(&[]),
    def2: Blk(&[]), key: CLAVE0, color: [0.0; 4], u0: 0.0, u1: 0.0, v0: 0.0, v1: 0.0, frame: 0, frame_count: 0,
    du: 0.0, dv: 0.0, frame_timer: 0.0, frame_time: 0.0, life: 0.0, delay: 0.0, end_delay: 0.0, key_timer: 0.0,
    key_time: 0.0, key_split: 0.0, angle: 0.0, spin: 0.0, w: 0.0, h: 0.0, pulse_w_timer: 0.0, pulse_h_timer: 0.0,
    pulse_col_timer: 0.0, fade_in: 0.0, fade_out: 0.0, fade_in_len: 0.0, fade_out_len: 0.0 };

impl Sprite {
    pub(crate) fn vivo(&self) -> bool {
        self.flags & F_ALIVE != 0
    }
    pub(crate) fn visible(&self) -> bool {
        self.flags & F_VISIBLE != 0
    }
}

/// EftLine_SetKey sobre EftBillKey (ver el comentario del módulo).
fn cargar_clave(k: &mut Clave, def: &Blk, def2: &Blk, n: usize) {
    for j in 0..4 {
        k.color[j] = def2.f(d2::COLOR + n * 16 + j * 4);
    }
    for (j, o) in [d2::U, d2::V, d2::Q].iter().enumerate() {
        let (a, b) = (def2.f(o + n * 8), def2.f(o + n * 8 + 4));
        k.pulse_col[j] = a;
        k.pulse_col_amp[j] = b - a;
    }
    k.pulse_col_time = def2.f(d2::SCROLL + n * 4) * 30.0;
    k.spin = def.f(df::SPIN + n * 4) * PI;
    k.w = def.f(df::WIDTH + n * 4);
    k.h = def.f(df::LENGTH + n * 4);
    let (b0, b1) = (def.f(df::B0 + n * 4), def.f(df::B1 + n * 4));
    k.pulse_w = b0;
    k.pulse_w_amp = b1 - b0;
    k.pulse_w_time = def.f(df::B_TIME + n * 4) * 30.0;
    let (c0, c1) = (def.f(df::C0 + n * 4), def.f(df::C1 + n * 4));
    k.pulse_h = c0;
    k.pulse_h_amp = c1 - c0;
    k.pulse_h_time = def.f(df::C_TIME + n * 4) * 30.0;
}

/// EftLine_Animate: entre las claves 0 y 1 antes del reparto, entre 1 y 2 después (el divisor de la segunda mitad
/// se guarda: con un reparto de 1 el original divide por cero).
fn mezclar_claves(s: &mut Sprite) {
    let (def, def2) = (s.def, s.def2);
    let (t, k0, k1) = if s.key_timer < s.key_split {
        (s.key_timer / s.key_split, 0usize, 1usize)
    } else {
        let d = s.key_time - s.key_split;
        (if d > 0.0 { (s.key_timer - s.key_split) / d } else { 1.0 }, 1, 2)
    };
    let l = |b: &Blk, o: usize, st: usize| b.f(o + k0 * st) + (b.f(o + k1 * st) - b.f(o + k0 * st)) * t;
    let k = &mut s.key;
    for j in 0..4 {
        k.color[j] = l(&def2, d2::COLOR + j * 4, 16);
    }
    for (j, o) in [d2::U, d2::V, d2::Q].iter().enumerate() {
        let a = l(&def2, *o, 8);
        let b = l(&def2, o + 4, 8);
        k.pulse_col[j] = a;
        k.pulse_col_amp[j] = b - a;
    }
    k.pulse_col_time = l(&def2, d2::SCROLL, 4) * 30.0;
    k.spin = l(&def, df::SPIN, 4) * PI;
    k.w = l(&def, df::WIDTH, 4);
    k.h = l(&def, df::LENGTH, 4);
    let (b0, b1) = (l(&def, df::B0, 4), l(&def, df::B1, 4));
    k.pulse_w = b0;
    k.pulse_w_amp = b1 - b0;
    k.pulse_w_time = l(&def, df::B_TIME, 4) * 30.0;
    let (c0, c1) = (l(&def, df::C0, 4), l(&def, df::C1, 4));
    k.pulse_h = c0;
    k.pulse_h_amp = c1 - c0;
    k.pulse_h_time = l(&def, df::C_TIME, 4) * 30.0;
}

/// Pulso de ida y vuelta (los de tamaño y de color de EftBill_Update): factor del paso y avance del contador.
fn pulso(timer: &mut f32, flags: &mut u32, bajando: u32, base: f32, amp: f32, tiempo: f32) -> f32 {
    let k = base + amp * (*timer / tiempo);
    if *flags & bajando == 0 {
        *timer += 1.0;
        if tiempo <= *timer {
            *timer = tiempo;
            *flags |= bajando;
        }
    } else {
        *timer -= 1.0;
        if *timer <= 0.0 {
            *timer = 0.0;
            *flags &= !bajando;
        }
    }
    k
}

/// El módulo: los 40 sprites (gEftBillList).
pub struct Modulo {
    pub(crate) sprites: [Sprite; MAX_SPRITES],
}

impl Modulo {
    pub const fn nuevo() -> Modulo {
        Modulo { sprites: [SPRITE0; MAX_SPRITES] }
    }

    /// Borra todo (cambio de personaje, salida del test).
    pub fn vaciar(&mut self) {
        for s in self.sprites.iter_mut() {
            *s = SPRITE0;
        }
    }

    /// Vacía solo lo que no es del conjunto `conj` (`hoja >> 16`): al cambiar de forma se recargan los archivos de la
    /// carga y de las técnicas, no el de la transformación (main.rs: cargar_carga / cargar_tecnicas).
    pub fn vaciar_salvo(&mut self, conj: usize) {
        for s in self.sprites.iter_mut().filter(|s| s.flags != 0 && s.hoja >> 16 != conj) {
            *s = SPRITE0;
        }
    }

    /// EftBill_Create + EftBill_Init. None con los 40 ocupados.
    pub fn crear(&mut self, a: &Arg) -> Option<usize> {
        let h = self.sprites.iter().position(|s| s.flags == 0)?;
        let s = &mut self.sprites[h];
        *s = SPRITE0;
        let def = a.def;
        s.pos = a.pos;
        s.dir = a.dir;
        s.tex = a.tex;
        s.size = a.size;
        s.hoja = a.hoja;
        s.def = def;
        s.def2 = a.def2;
        s.flags |= F_ALIVE;
        if a.life <= 0.0 {
            s.flags |= F_NO_LIFE;
        } else {
            s.life = a.life * 30.0;
        }
        let fl = def.u32(df::FLAGS);
        if fl & 1 != 0 {
            s.key_time = def.f(df::KEY_TIME) * 30.0;
            s.key_split = s.key_time * def.f(df::KEY_SPLIT);
            cargar_clave(&mut s.key, &def, &a.def2, 0);
        } else {
            cargar_clave(&mut s.key, &def, &a.def2, 2);
        }
        s.angle = def.f(df::ANGLE_RANGE) * a.angulo * PI;
        s.spin = def.f(df::SPIN_RANGE) * a.giro * PI;
        s.w = s.key.w;
        s.h = s.key.h;
        s.color = [s.key.color[0], s.key.color[1], s.key.color[2], 0.0];
        s.fade_in_len = def.f(df::FADE_IN) * 30.0;
        if s.fade_in_len <= 0.0 {
            s.flags |= F_FADED_IN;
        }
        s.fade_out_len = def.f(df::FADE_OUT) * 30.0;
        if s.fade_out_len <= 0.0 {
            s.flags |= F_FADED_OUT;
        } else {
            s.fade_out = s.fade_out_len;
        }
        if fl & 8 != 0 {
            // columnas / filas 0 dividirían por cero (en el original, trampa del MIPS): una
            let (cols, rows) = (def.b(df::COLS).max(1), def.b(df::ROWS).max(1));
            s.frame_count = cols as i32 * rows as i32;
            s.frame_time = def.f(df::FRAME_TIME) * 30.0;
            s.du = 1.0 / cols as f32;
            s.dv = 1.0 / rows as f32;
        } else {
            s.u0 = 0.0;
            s.v0 = 0.0;
            s.u1 = 1.0;
            s.v1 = 1.0;
            s.du = 1.0;
            s.dv = 1.0;
        }
        Some(h)
    }

    fn s(&mut self, h: usize) -> Option<&mut Sprite> {
        self.sprites.get_mut(h).filter(|s| s.vivo())
    }
    pub fn vivo(&self, h: usize) -> bool {
        self.sprites.get(h).map(|s| s.vivo()).unwrap_or(false)
    }
    /// Sprites vivos (OSD).
    #[allow(dead_code)]
    pub fn vivos(&self) -> usize {
        self.sprites.iter().filter(|s| s.vivo()).count()
    }
    /// Posición del sprite (pruebas).
    #[allow(dead_code)]
    pub fn pos(&self, h: usize) -> V3 {
        self.sprites.get(h).map(|s| s.pos).unwrap_or([0.0; 3])
    }
    /// EftBill_SetDelay / SetEndDelay (EftSetDef.unk5 / unk6, en pasos).
    pub fn retrasos(&mut self, h: usize, inicio: f32, fin: f32) {
        if let Some(s) = self.s(h) {
            s.delay = inicio;
            s.end_delay = fin;
        }
    }
    pub fn poner_retraso_fin(&mut self, h: usize, f: f32) {
        if let Some(s) = self.s(h) {
            s.end_delay = f;
        }
    }
    /// EftBill_SetFront: delante de todo.
    pub fn delante(&mut self, h: usize) {
        if let Some(s) = self.s(h) {
            s.flags |= F_FRONT;
        }
    }
    pub fn poner_pos(&mut self, h: usize, p: V3) {
        if let Some(s) = self.s(h) {
            s.pos = p;
        }
    }
    /// EftBill_SetDir (normalizada).
    pub fn poner_dir(&mut self, h: usize, d: V3) {
        if let Some(s) = self.s(h) {
            s.dir = norm(d);
        }
    }
    pub fn poner_tamano(&mut self, h: usize, t: f32) {
        if let Some(s) = self.s(h) {
            s.size = t;
        }
    }
    /// EftBill_Stop: empieza el final.
    pub fn parar(&mut self, h: usize) {
        if let Some(s) = self.s(h) {
            s.flags |= F_ENDING;
        }
    }
    /// EftBill_Kill: la siguiente actualización lo quita.
    pub fn matar(&mut self, h: usize) {
        if let Some(s) = self.s(h) {
            s.flags |= F_DEAD;
        }
    }

    /// Esquinas en el mundo (tira 0 1 2 3) y sus uv del sprite visto desde `ojo` (lo que dibuja EftBill_Draw):
    /// forma 0, cuadro de semilados w / 16 × h / 16 en el plano de la vista girado `angle` (EftGfx_DrawSprite pasa el
    /// tamaño a 1/16 de píxel, EftPrim_DrawQuadDepth recibe w · 0,0625); forma 1, de pos ± lado · w a lo largo de
    /// dir · h (EftLine_DrawSprite / DrawClipped).
    /// `ejes`: los de la pantalla (`ptcl::ejes_pantalla`) para la forma 0; None = de cara al ojo.
    pub fn esquinas(&self, h: usize, ojo: V3, ejes: Option<[V3; 2]>) -> Option<([V3; 4], [[f32; 2]; 4])> {
        let s = self.sprites.get(h).filter(|s| s.vivo())?;
        let r = if s.def.b(df::SHAPE) == 1 {
            let lado = esc(norm(cruz(s.dir, res(s.pos, ojo))), s.w);
            let largo = esc(s.dir, s.h);
            let (p0, p1) = (sum(s.pos, lado), res(s.pos, lado));
            let uv = [[s.u0, s.v0], [s.du + s.u0, s.v0], [s.u0, s.dv + s.v0], [s.du + s.u0, s.dv + s.v0]];
            ([p0, p1, sum(p0, largo), sum(p1, largo)], uv)
        } else {
            let [x, y] = ejes.unwrap_or_else(|| {
                let vista = norm(res(s.pos, ojo));
                let arriba0 = if vista[1].abs() > 0.99 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
                let x = norm(cruz(arriba0, vista));
                [x, cruz(vista, x)]
            });
            let (sn, cs) = unsafe { (psp::math::sinf(s.angle), psp::math::cosf(s.angle)) };
            let (w, hh) = (s.w * 0.0625, s.h * 0.0625);
            let ax = sum(esc(x, cs * w), esc(y, sn * w));
            let ay = sum(esc(x, -sn * hh), esc(y, cs * hh));
            let q = [res(res(s.pos, ax), ay), res(sum(s.pos, ax), ay), sum(res(s.pos, ax), ay),
                sum(sum(s.pos, ax), ay)];
            (q, [[s.u0, s.v0], [s.u1, s.v0], [s.u0, s.v1], [s.u1, s.v1]])
        };
        Some(r)
    }

    /// Un paso de 1/30 s de todos los sprites (EftBill_Update).
    pub fn paso(&mut self) {
        for s in self.sprites.iter_mut() {
            if s.vivo() {
                actualizar(s);
            }
        }
    }
}

fn actualizar(s: &mut Sprite) {
    let fl = s.def.u32(df::FLAGS);
    if s.delay <= 0.0 {
        s.angle = crate::ptcl::envolver(s.angle + s.key.spin + s.spin);
        s.w = s.key.w;
        s.h = s.key.h;
        if fl & 4 != 0 {
            let k = s.key;
            if k.pulse_w_time > 0.0 {
                s.w *= pulso(&mut s.pulse_w_timer, &mut s.flags, F_W_DOWN, k.pulse_w, k.pulse_w_amp, k.pulse_w_time);
            }
            if k.pulse_h_time > 0.0 {
                s.h *= pulso(&mut s.pulse_h_timer, &mut s.flags, F_H_DOWN, k.pulse_h, k.pulse_h_amp, k.pulse_h_time);
            }
        }
        s.w *= s.size;
        s.h *= s.size;
        if fl & 8 != 0 {
            let cols = s.def.b(df::COLS).max(1) as i32;
            s.u0 = (s.frame % cols) as f32 * s.du;
            s.u1 = s.u0 + s.du;
            s.v0 = (s.frame / cols) as f32 * s.dv;
            s.v1 = s.v0 + s.dv;
            s.frame_timer += 1.0;
            if s.frame_time <= s.frame_timer {
                s.frame_timer -= s.frame_time;
                // EftBill.frame es un u8
                s.frame = (s.frame + 1) & 0xFF;
                if s.frame >= s.frame_count {
                    s.frame = 0;
                }
            }
        }
        s.color = s.key.color;
        if s.flags & F_FADED_IN == 0 {
            // sin F_FADED_IN, fade_in_len > 0
            let r = s.fade_in / s.fade_in_len;
            s.fade_in += 1.0;
            s.color[3] *= r;
            if s.fade_in_len <= s.fade_in {
                s.flags |= F_FADED_IN;
                s.color[3] = s.key.color[3];
            }
        }
        if s.flags & F_ENDING != 0 && s.end_delay <= 0.0 {
            if s.flags & F_FADED_OUT == 0 {
                // sin F_FADED_OUT, fade_out_len > 0
                let r = s.fade_out / s.fade_out_len;
                s.fade_out -= 1.0;
                s.color[3] *= r;
                if s.fade_out <= 0.0 {
                    s.color[3] = 0.0;
                    s.flags |= F_FADED_OUT;
                }
            } else {
                s.color[3] = 0.0;
            }
        }
        if fl & 0x10 != 0 && s.key.pulse_col_time > 0.0 {
            let k = s.key;
            let r = s.pulse_col_timer / k.pulse_col_time;
            for j in 0..3 {
                s.color[j] *= k.pulse_col[j] + k.pulse_col_amp[j] * r;
            }
            pulso(&mut s.pulse_col_timer, &mut s.flags, F_COL_DOWN, 0.0, 0.0, k.pulse_col_time);
        }
        if s.color[3] <= 0.0 || s.w <= 0.0 || s.h <= 0.0 {
            s.flags &= !F_VISIBLE;
        } else {
            s.flags |= F_VISIBLE;
        }
        if fl & 1 != 0 && s.key_timer <= s.key_time {
            mezclar_claves(s);
            s.key_timer += 1.0;
            if s.key_time <= s.key_timer {
                let (def, def2) = (s.def, s.def2);
                cargar_clave(&mut s.key, &def, &def2, 2);
            }
        }
        if s.flags & F_NO_LIFE == 0 {
            s.life -= 1.0;
            if s.life <= 0.0 {
                s.flags |= F_ENDING;
            }
        }
    } else {
        s.delay -= 1.0;
    }
    if s.flags & F_ENDING != 0 {
        if s.end_delay > 0.0 {
            s.end_delay -= 1.0;
        }
        if s.end_delay <= 0.0 && s.color[3] <= 0.0 {
            s.flags |= F_DEAD;
        }
    }
    if s.flags & F_DEAD != 0 {
        // BtlTask_SetDead + EftBill_Term
        s.flags = 0;
    }
}

#[cfg(target_os = "psp")]
#[path = "../dibujo/sprite.rs"]
mod dibujo;
