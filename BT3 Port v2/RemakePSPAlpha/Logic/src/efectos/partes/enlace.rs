//! Enlace: tipo 15 de los paquetes de efectos (EftLink: src/battle/eft_v_c.c y eft_w.c; tipos en include/battle/eft_v.h y eft_w.h).
//! Una fila de cuadros entre dos puntos, uno cada `spacing` unidades: el disparo de boca de los Great Ape, el Special Beam Cannon de
//! Piccolo, el de Janemba... Cada cuadro nace donde le toca de la fila, gira, crece, cambia de color y se apaga, y otro ocupa su puesto
//! mientras el emisor siga. Lo crea EftEmit_SpawnType15 (eft_i.c:454; efectos/emisor.rs).
//!
//! Los dos bloques de definición son como los de los anillos (partes/anillos.rs): tres claves de cada valor, en `def` (EftLinkDef) y los
//! colores en `def2` (EftLinkDef2). Coordenadas del juego, 30 pasos por segundo; el dibujo, en efectos/dibujo/enlace.rs.
//! Diferencias: azar propio y BtlScene_IsEffectStopped, que lleva quien llama.

use crate::ptcl::{aplicar, asin, envolver, esc, norm, punto, res, rot_x, rot_y, rot_z, sum, Azar, Blk, IDENT, M3, V3};

/// EftLinkMgr_Init: seis filas y 200 cuadros entre todas.
pub const MAX_EMISORES: usize = 6;
pub const MAX_NODOS: usize = 200;
const PI: f32 = core::f32::consts::PI;
const NIL: u8 = u8::MAX;

// EFT_LINK_*
const E_VIVO: u16 = 0x0001;
const E_ACABADO: u16 = 0x0002;
const E_PARADO: u16 = 0x0004;
const E_PARANDO: u16 = 0x0008;
const E_MUERTO: u16 = 0x0010;
const E_FUNDE: u16 = 0x0020;
const E_CLAVE2: u16 = 0x0040;
const E_PARAR: u16 = 0x1000;
const E_CRECE: u16 = 0x2000;
const E_CLAVES: u16 = 0x4000;

// flags de un cuadro
const N_PUESTO: u8 = 0x01;
const N_VISIBLE: u8 = 0x02;
/// Sigue en la fila en este paso (0x400).
const N_EN_FILA: u8 = 0x04;
/// Rampa de color (0x800).
const N_RAMPA: u8 = 0x08;
const N_PULSO_BAJA: u8 = 0x10;
const N_MUL_BAJA: u8 = 0x20;
const N_ESPEJO: u8 = 0x40;

/// EftLinkDef.
pub(crate) mod d {
    pub const ROT_X: usize = 0x000;
    pub const ROT_X_RANGE: usize = 0x00C;
    pub const ROT_Z: usize = 0x018;
    pub const ROT_Z_RANGE: usize = 0x024;
    pub const DIR: usize = 0x030;
    pub const DIR_RANGE: usize = 0x03C;
    pub const SPIN: usize = 0x048;
    pub const SPIN_RANGE: usize = 0x054;
    pub const TWIST: usize = 0x060;
    pub const OFS_X: usize = 0x06C;
    pub const OFS_Y: usize = 0x078;
    pub const EMPUJE0: usize = 0x084;
    pub const EMPUJE1: usize = 0x090;
    pub const DIST: usize = 0x09C;
    pub const DIST_RANGE: usize = 0x0A8;
    pub const DIST_BASE: usize = 0x0B4;
    pub const SIZE: usize = 0x0C0; // [3 claves][3]
    pub const SIZE_RANGE: usize = 0x0E4;
    pub const LIFE: usize = 0x108;
    pub const LIFE_RANGE: usize = 0x114;
    pub const WAIT: usize = 0x120;
    pub const WAIT_RANGE: usize = 0x12C;
    pub const PULSE: usize = 0x138; // [3][2]
    pub const PULSE_TIME: usize = 0x150;
    pub const KEY_TIME: usize = 0x15C;
    pub const KEY_SPLIT: usize = 0x160;
    pub const FADE_IN: usize = 0x164;
    pub const FADE_OUT: usize = 0x168;
    pub const SIZE_SPLIT: usize = 0x16C;
    pub const GROW_SPLIT: usize = 0x170;
    pub const GROW_TIME: usize = 0x174;
    pub const SPACING: usize = 0x178;
    pub const SCALE: usize = 0x184;
    pub const SCALE_RANGE: usize = 0x190;
    pub const COLS: usize = 0x19C;
    pub const ROWS: usize = 0x19D;
    pub const TEX_STEP: usize = 0x19E;
    pub const LAYER: usize = 0x19F;
    pub const FLAGS: usize = 0x1A0;
}

/// EftLinkDef2.
mod d2 {
    pub const COL0: usize = 0x000;
    pub const COL0_RANGE: usize = 0x030;
    pub const COL1: usize = 0x060;
    pub const COL1_RANGE: usize = 0x090;
    pub const MUL: [usize; 3] = [0x0C0, 0x0D8, 0x0F0]; // [3][2]
    pub const MUL_TIME: usize = 0x108;
    pub const FADE0: usize = 0x114;
    pub const FADE1: usize = 0x120;
}

/// EftLinkArg.
pub struct Arg {
    pub pos: V3,
    pub pos2: V3,
    pub tex: usize,
    pub life: f32,
    pub size: f32,
    pub hoja: usize,
    pub def: Blk,
    pub def2: Blk,
}

#[derive(Clone, Copy)]
pub(crate) struct Nodo {
    ofs: [f32; 2],
    dir: [f32; 2],
    origen: V3,
    col0: [f32; 4],
    col_d: [f32; 3],
    pub col: [f32; 4],
    rot_x: f32,
    rot_z: f32,
    twist: f32,
    spin: f32,
    size: f32,
    size_v: [f32; 2],
    fade_in: f32,
    fade_out: f32,
    age: f32,
    life: f32,
    escala: f32,
    pulse: [f32; 4], // t, duración, valor 0 y diferencia
    mul_t: f32,
    mul_time: f32,
    mul0: [f32; 3],
    mul_d: [f32; 3],
    fade_t: f32,
    fade_time: f32,
    tex_frame: f32,
    espera: f32,
    /// Casilla de la hoja que se ve.
    casilla: u8,
    flags: u8,
    next: u8,
}
const N0: Nodo = Nodo { ofs: [0.0; 2], dir: [0.0; 2], origen: [0.0; 3], col0: [0.0; 4], col_d: [0.0; 3], col: [0.0; 4], rot_x: 0.0,
    rot_z: 0.0, twist: 0.0, spin: 0.0, size: 0.0, size_v: [0.0; 2], fade_in: 0.0, fade_out: 0.0, age: 0.0, life: 0.0, escala: 1.0,
    pulse: [0.0; 4], mul_t: 0.0, mul_time: 0.0, mul0: [0.0; 3], mul_d: [0.0; 3], fade_t: 0.0, fade_time: 0.0, tex_frame: 0.0,
    espera: 0.0, casilla: 0, flags: 0, next: NIL };

#[derive(Clone, Copy)]
pub(crate) struct Emisor {
    pub def: Blk,
    def2: Blk,
    pub hoja: usize,
    pub tex: usize,
    pos: V3,
    pos2: V3,
    size: f32,
    life: f32,
    age: f32,
    key_time: f32,
    key_mid: f32,
    delay: f32,
    para: f32,
    fade: f32,
    fade_max: f32,
    grow: [f32; 2], // t y duración
    escala: f32,
    escala_d: [f32; 2],
    hueco: f32,
    hueco_d: [f32; 2],
    dir: V3,
    pitch: f32,
    yaw: f32,
    casillas: f32,
    flags: u16,
    head: u8,
}
const E0: Emisor = Emisor { def: Blk(&[]), def2: Blk(&[]), hoja: 0, tex: 0, pos: [0.0; 3], pos2: [0.0; 3], size: 1.0, life: 0.0, age: 0.0,
    key_time: 0.0, key_mid: 0.0, delay: 0.0, para: 0.0, fade: 0.0, fade_max: 0.0, grow: [0.0; 2], escala: 1.0, escala_d: [0.0; 2],
    hueco: 1.0, hueco_d: [0.0; 2], dir: [0.0, 0.0, 1.0], pitch: 0.0, yaw: 0.0, casillas: 1.0, flags: 0, head: NIL };

fn rango(az: &mut Azar, a: f32, b: f32) -> f32 {
    a + (b - a) * az.f()
}

fn div(a: f32, b: f32) -> f32 {
    if b != 0.0 { a / b } else { 0.0 }
}

impl Emisor {
    pub fn vivo(&self) -> bool {
        self.flags & E_VIVO != 0
    }
    pub fn dflags(&self) -> u32 {
        self.def.u32(d::FLAGS)
    }
    /// EftLink_UpdateKeys: (tramo, fracción); None, la clave 2.
    fn tramo(&self) -> Option<(usize, f32)> {
        if self.flags & E_CLAVES == 0 {
            return None;
        }
        Some(if self.flags & E_CLAVE2 == 0 {
            (0, div(self.age, self.key_mid).clamp(0.0, 1.0))
        } else {
            (1, div(self.age - self.key_mid, self.key_time - self.key_mid).clamp(0.0, 1.0))
        })
    }
    fn clave(&self, b: &Blk, o: usize, paso: usize) -> f32 {
        match self.tramo() {
            None => b.f(o + 2 * paso),
            Some((s, t)) => {
                let a = b.f(o + s * paso);
                a + (b.f(o + (s + 1) * paso) - a) * t
            }
        }
    }
    fn k(&self, o: usize) -> f32 {
        self.clave(&self.def, o, 4)
    }
    fn azar(&self, az: &mut Azar, o: usize, ancho: usize) -> f32 {
        let a = self.k(o);
        rango(az, a, a + self.k(ancho))
    }
    /// Como en los anillos: Vec4_Scale solo toca el rgb, y el alfa es el de la clave del tramo.
    fn color(&self, o: usize) -> [f32; 4] {
        let s = self.tramo().map_or(2, |t| t.0);
        core::array::from_fn(|c| if c == 3 { self.def2.f(o + s * 16 + 12) } else { self.clave(&self.def2, o + c * 4, 16) })
    }
    /// Los uv de un cuadro: (0, 0), (0, 1), (1, 0), (1, 1) de su esquina; en una hoja de casillas, el juego los pone girados.
    pub fn uv(&self, n: &Nodo) -> [[f32; 2]; 4] {
        let (cols, rows) = (self.def.b(d::COLS), self.def.b(d::ROWS));
        if cols >= 2 || rows >= 2 {
            let (cols, rows) = (cols.max(1), rows.max(1));
            let (du, dv) = (1.0 / cols as f32, 1.0 / rows as f32);
            let (u, v) = ((n.casilla % cols) as f32 * du, (n.casilla / cols) as f32 * dv);
            if self.dflags() & 0x10 != 0 {
                return [[u, v], [u, v + dv], [u + du, v], [u + du, v + dv]];
            }
            return [[u, v], [u + du, v], [u, v + dv], [u + du, v + dv]];
        }
        let (a, b) = (0.015625, 0.984375);
        if n.flags & N_ESPEJO != 0 { [[b, a], [a, a], [b, b], [a, b]] } else { [[a, a], [a, b], [b, a], [b, b]] }
    }

    /// EftLink_InitNode en el punto `origen`, el cuadro `i` de la fila.
    fn nuevo_nodo(&self, origen: V3, i: f32, az: &mut Azar) -> Nodo {
        let (def, fl) = (self.def, self.dflags());
        let mut p = Nodo { origen, flags: N_PUESTO, ..N0 };
        p.ofs = [self.k(d::OFS_X), self.k(d::OFS_Y)];
        p.rot_x = envolver(self.azar(az, d::ROT_X, d::ROT_X_RANGE) * 2.0 * PI);
        p.rot_z = envolver(self.azar(az, d::ROT_Z, d::ROT_Z_RANGE) * 2.0 * PI);
        p.twist = envolver(self.k(d::TWIST) * 2.0 * PI * i);
        p.spin = envolver(self.azar(az, d::SPIN, d::SPIN_RANGE) * PI);
        if fl & 0x100 != 0 {
            let (a, b) = (self.k(d::SPIN), self.k(d::SPIN) + self.k(d::SPIN_RANGE));
            if !(a < 0.0 && b > 0.0 || a > 0.0 && b < 0.0) && az.u() & 1 == 0 {
                p.spin = -p.spin;
            }
        }
        let a = envolver(self.azar(az, d::DIR, d::DIR_RANGE) * 2.0 * PI);
        let r = self.k(d::DIST_BASE) + self.azar(az, d::DIST, d::DIST_RANGE);
        p.dir = [crate::batalla::cos(a) * r, crate::batalla::sin(a) * r];
        if fl & 8 != 0 && p.spin < 0.0 {
            p.flags |= N_ESPEJO;
        }
        if fl & 0x80 != 0 {
            p.tex_frame = ((self.casillas - 1.0) * az.f()) as i32 as f32;
        }
        p.life = self.azar(az, d::LIFE, d::LIFE_RANGE) * 30.0;
        p.espera = self.azar(az, d::WAIT, d::WAIT_RANGE) * 30.0;
        p.fade_in = p.life * def.f(d::FADE_IN);
        p.fade_out = p.life * (1.0 - def.f(d::FADE_OUT));
        if fl & 0x20 == 0 || fl & 0x40 != 0 && az.u() & 1 == 0 {
            p.flags |= N_RAMPA;
        }
        p.fade_time = p.life * (self.clave(&self.def2, d2::FADE1, 4) - self.clave(&self.def2, d2::FADE0, 4));
        let (c, cr, f, fr) = (self.color(d2::COL0), self.color(d2::COL0_RANGE), self.color(d2::COL1), self.color(d2::COL1_RANGE));
        p.col0 = core::array::from_fn(|k| rango(az, c[k], c[k] + cr[k]).clamp(0.0, 255.0));
        p.col_d = core::array::from_fn(|k| rango(az, f[k], f[k] + fr[k]).clamp(0.0, 255.0) - p.col0[k]);
        p.col = p.col0;
        let s: V3 = core::array::from_fn(|k| {
            let a = self.clave(&def, d::SIZE + k * 4, 12);
            rango(az, a, a + self.clave(&def, d::SIZE_RANGE + k * 4, 12))
        });
        let mid = def.f(d::SIZE_SPLIT);
        p.size_v = [div(s[1] - s[0], p.life * mid), div(s[2] - s[1], p.life * (1.0 - mid))];
        p.size = s[0];
        if fl & 0x800 != 0 {
            let (a, b) = (self.clave(&def, d::PULSE, 8), self.clave(&def, d::PULSE + 4, 8));
            p.pulse = [0.0, self.k(d::PULSE_TIME) * 30.0, a, b - a];
            p.escala = a;
        }
        if fl & 0x1000 != 0 {
            p.mul_time = self.clave(&self.def2, d2::MUL_TIME, 4) * 30.0;
            for (k, o) in d2::MUL.into_iter().enumerate() {
                p.mul0[k] = self.clave(&self.def2, o, 8);
                p.mul_d[k] = self.clave(&self.def2, o + 4, 8) - p.mul0[k];
            }
        }
        p
    }

    /// EftLink_InitGrow.
    fn empezar_a_crecer(&mut self, az: &mut Azar) {
        let def = self.def;
        let (dur, corte) = (def.f(d::GROW_TIME) * 30.0, def.f(d::GROW_SPLIT));
        self.grow = [0.0, dur];
        let s: V3 = core::array::from_fn(|k| {
            let a = def.f(d::SCALE + k * 4);
            rango(az, a, a + def.f(d::SCALE_RANGE + k * 4))
        });
        let h: V3 = core::array::from_fn(|k| def.f(d::SPACING + k * 4));
        let tramo = [dur * corte, dur * (1.0 - corte)];
        self.escala_d = [div(s[1] - s[0], tramo[0]), div(s[2] - s[1], tramo[1])];
        self.hueco_d = [div(h[1] - h[0], tramo[0]), div(h[2] - h[1], tramo[1])];
        (self.escala, self.hueco) = (s[0], h[0]);
        self.flags |= E_CRECE;
    }

    /// La fila mira hacia el segundo punto: lo que gira cada cuadro con ella.
    fn orientacion(&self, m: &M3) -> M3 {
        rot_y(&rot_x(m, self.pitch), self.yaw)
    }

    /// Un cuadro de cara a la cámara (flag 0x10 de la definición): su centro, su semilado, su desplazamiento y su giro.
    pub fn cartel(&self, p: &Nodo) -> (V3, f32, [f32; 2], f32) {
        let k = if self.dflags() & 0x2000 != 0 { 1.0 } else { self.size * self.escala };
        let v = aplicar(&self.orientacion(&IDENT), [p.dir[0] * k, p.dir[1] * k, 0.0]);
        (sum(v, p.origen), p.size * self.size * self.escala * p.escala * 0.5, p.ofs, envolver(p.rot_z + p.twist))
    }

    /// EftLink_BuildCorners.
    pub fn esquinas(&self, p: &Nodo) -> [V3; 4] {
        let k = self.size * self.escala * p.escala;
        let m = rot_z(&rot_x(&rot_z(&IDENT, p.rot_z), p.rot_x), p.twist);
        let l = if self.dflags() & 0x2000 != 0 { 1.0 } else { self.escala };
        let (o, s) = (self.orientacion(&IDENT), p.size * 0.5);
        [[-s, -s], [-s, s], [s, -s], [s, s]].map(|c| {
            let v = aplicar(&m, [(c[0] + p.ofs[0]) * k, (c[1] + p.ofs[1]) * k, 0.0]);
            sum(aplicar(&o, [v[0] + p.dir[0] * l, v[1] + p.dir[1] * l, v[2]]), p.origen)
        })
    }
}

pub struct Modulo {
    pub(crate) emisores: [Emisor; MAX_EMISORES],
    nodos: [Nodo; MAX_NODOS],
    turno: usize,
}

impl Modulo {
    pub const fn nuevo() -> Modulo {
        Modulo { emisores: [E0; MAX_EMISORES], nodos: [N0; MAX_NODOS], turno: 0 }
    }

    pub fn vaciar(&mut self) {
        for e in self.emisores.iter_mut() {
            *e = E0;
        }
        for n in self.nodos.iter_mut() {
            *n = N0;
        }
        self.turno = 0;
    }

    /// Vacía los que no son del conjunto `conj` (`hoja >> 16`).
    pub fn vaciar_salvo(&mut self, conj: usize) {
        for h in 0..MAX_EMISORES {
            if self.emisores[h].flags != 0 && self.emisores[h].hoja >> 16 != conj {
                self.terminar(h);
            }
        }
    }

    /// EftLink_Term.
    fn terminar(&mut self, h: usize) {
        let mut i = self.emisores[h].head;
        while i != NIL {
            let n = &mut self.nodos[i as usize];
            i = n.next;
            *n = N0;
        }
        self.emisores[h] = E0;
    }

    /// EftLink_Create y EftLink_Init. None con las seis ocupadas.
    pub fn crear(&mut self, a: &Arg, az: &mut Azar) -> Option<usize> {
        let h = self.emisores.iter().position(|e| e.flags == 0)?;
        let mut e = Emisor { def: a.def, def2: a.def2, hoja: a.hoja, tex: a.tex, pos: a.pos, pos2: a.pos2, size: a.size, life: a.life, ..E0 };
        let fl = e.dflags();
        if fl & 0x200 != 0 {
            e.empezar_a_crecer(az);
        } else {
            e.hueco = a.def.f(d::SPACING);
        }
        if fl & 0x400 != 0 {
            e.key_time = a.def.f(d::KEY_TIME) * 30.0;
            e.key_mid = e.key_time * a.def.f(d::KEY_SPLIT);
            e.flags |= E_CLAVES;
        }
        e.casillas = (a.def.b(d::COLS).max(1) as u32 * a.def.b(d::ROWS).max(1) as u32) as f32;
        e.flags |= E_VIVO;
        self.emisores[h] = e;
        Some(h)
    }

    fn e(&mut self, h: usize) -> Option<&mut Emisor> {
        self.emisores.get_mut(h).filter(|e| e.vivo())
    }
    pub fn vivo(&self, h: usize) -> bool {
        self.emisores.get(h).is_some_and(|e| e.vivo())
    }
    /// EftLink_SetDelay (que lo pasa a segundos y luego lo cuenta en pasos), SetStopDelay y SetFade.
    pub fn retrasos(&mut self, h: usize, inicio: f32, para: f32, funde: f32) {
        if let Some(e) = self.e(h) {
            (e.delay, e.para, e.fade, e.fade_max) = (inicio / 30.0, para, funde, funde);
        }
    }
    pub fn poner_espera(&mut self, h: usize, pasos: f32) {
        if let Some(e) = self.e(h) {
            e.para = pasos;
        }
    }
    pub fn poner_pos(&mut self, h: usize, p: V3) {
        if let Some(e) = self.e(h) {
            e.pos = p;
        }
    }
    pub fn poner_pos2(&mut self, h: usize, p: V3) {
        if let Some(e) = self.e(h) {
            e.pos2 = p;
        }
    }
    pub fn poner_tamano(&mut self, h: usize, t: f32) {
        if let Some(e) = self.e(h) {
            e.size = t;
        }
    }
    /// EftLink_Stop.
    pub fn parar(&mut self, h: usize) {
        if let Some(e) = self.e(h).filter(|e| e.flags & E_PARAR == 0) {
            let mut ya = true;
            if e.para > 0.0 {
                e.flags |= E_PARANDO;
                ya = false;
            }
            if e.fade_max > 0.0 {
                e.flags |= E_FUNDE;
                ya = false;
            }
            if ya {
                e.flags |= E_PARADO;
            }
            e.flags |= E_PARAR;
        }
    }
    /// EftLink_Kill.
    pub fn matar(&mut self, h: usize) {
        if let Some(e) = self.e(h) {
            e.flags |= E_MUERTO | E_PARADO;
        }
    }

    /// Un paso de 1/30 s (EftLink_Update de todas).
    pub fn paso(&mut self, az: &mut Azar) {
        for h in 0..MAX_EMISORES {
            if self.emisores[h].flags != 0 {
                self.actualizar(h, az);
            }
        }
    }

    fn actualizar(&mut self, h: usize, az: &mut Azar) {
        let e = &mut self.emisores[h];
        if e.delay > 0.0 {
            e.delay -= 1.0;
            return;
        }
        let mut alfa = 1.0;
        if e.flags & E_FUNDE != 0 && e.flags & E_PARANDO == 0 {
            alfa = div(e.fade, e.fade_max).clamp(0.0, 1.0);
            e.fade -= 1.0;
            if e.fade < 0.0 {
                e.flags = e.flags & !E_VIVO | E_MUERTO;
            }
        }
        if e.flags & E_CRECE != 0 {
            let k = (e.grow[0] / e.grow[1].max(1e-3) >= e.def.f(d::GROW_SPLIT)) as usize;
            e.escala += e.escala_d[k];
            e.hueco += e.hueco_d[k];
            e.grow[0] += 1.0;
            if e.grow[1] <= e.grow[0] {
                e.flags &= !E_CRECE;
            }
        }
        if e.flags & E_PARADO == 0 {
            self.colocar(h, az);
        }
        self.avanzar(h, alfa);
        let e = &mut self.emisores[h];
        e.age += 1.0;
        if e.flags & E_CLAVES != 0 {
            if e.key_mid <= e.age {
                e.flags |= E_CLAVE2;
            }
            if e.age >= e.key_time {
                e.flags &= !E_CLAVES;
            }
        }
        if e.life * 30.0 <= e.age && e.life > 0.0 {
            e.flags |= if e.fade_max > 0.0 { E_PARAR | E_FUNDE } else { E_PARADO };
        }
        if e.flags & E_PARANDO != 0 {
            e.para -= 1.0;
            if e.para <= 0.0 {
                e.flags &= !E_PARANDO;
                if e.flags & E_FUNDE == 0 {
                    e.flags |= E_PARADO;
                }
            }
        }
        if e.flags & E_PARADO != 0 && e.head == NIL {
            e.flags |= E_ACABADO;
        }
        if e.flags & (E_MUERTO | E_ACABADO) != 0 {
            self.terminar(h);
        }
    }

    /// EftLink_Place: un cuadro cada `hueco` desde el primer punto hasta el segundo, empujado al azar a lo largo de la fila. Los que ya
    /// están se quedan donde nacieron; los que acabaron su vida nacen otra vez en su puesto.
    fn colocar(&mut self, h: usize, az: &mut Azar) {
        let e = &mut self.emisores[h];
        let d = res(e.pos2, e.pos);
        let l = crate::sqrt(punto(d, d));
        if l <= 0.0 || e.hueco <= 0.0 {
            return;
        }
        e.dir = norm(d);
        e.pitch = envolver(asin(-e.dir[1]));
        e.yaw = envolver(crate::batalla::atan2(e.dir[0], e.dir[2]));
        let e = *e;
        let cuantos = l / e.hueco;
        let (a, b) = (e.k(d::EMPUJE0), e.k(d::EMPUJE1));
        let (mut n, mut ultimo) = (e.head, NIL);
        for i in 0..(cuantos as usize).min(MAX_NODOS) {
            let fi = i as f32;
            let p = sum(e.pos, esc(e.dir, l * (fi / cuantos) + rango(az, a, b)));
            if n == NIL {
                let Some(j) = self.libre() else { break };
                self.nodos[j as usize] = e.nuevo_nodo(p, fi, az);
                if ultimo == NIL {
                    self.emisores[h].head = j;
                } else {
                    self.nodos[ultimo as usize].next = j;
                }
                n = j;
            } else if self.nodos[n as usize].flags & N_PUESTO == 0 {
                let sig = self.nodos[n as usize].next;
                self.nodos[n as usize] = Nodo { next: sig, ..e.nuevo_nodo(p, fi, az) };
            }
            let q = &mut self.nodos[n as usize];
            q.flags |= N_EN_FILA;
            (ultimo, n) = (n, q.next);
        }
    }

    /// Un cuadro libre, por turno (EftLink_NewNode). Uno en su sitio pero sin vida (flags a 0 salvo la fila) no está libre.
    fn libre(&mut self) -> Option<u8> {
        for k in 0..MAX_NODOS {
            let j = (self.turno + k) % MAX_NODOS;
            if self.nodos[j].life == 0.0 && self.nodos[j].flags == 0 {
                self.turno = (j + 1) % MAX_NODOS;
                return Some(j as u8);
            }
        }
        None
    }

    /// EftLink_StepNodes.
    fn avanzar(&mut self, h: usize, alfa: f32) {
        let e = self.emisores[h];
        let fl = e.dflags();
        let (corte, entra, sale) = (e.def.f(d::SIZE_SPLIT), e.def.f(d::FADE_IN), e.def.f(d::FADE_OUT));
        let (fade0, fade1) = (e.clave(&e.def2, d2::FADE0, 4), e.clave(&e.def2, d2::FADE1, 4));
        let (mut i, mut antes) = (e.head, NIL);
        while i != NIL {
            let p = &mut self.nodos[i as usize];
            let sig = p.next;
            if p.espera > 0.0 {
                p.espera -= 1.0;
                (antes, i) = (i, sig);
                continue;
            }
            let t = if p.life > 0.0 { (p.age / p.life).clamp(0.0, 1.0) } else { 1.0 };
            // ida y vuelta: el valor en la fracción de ahora y el temporizador al paso siguiente
            let vaiven = |t: &mut f32, dur: f32, flags: &mut u8, baja: u8| {
                let u = if dur > 0.0 { (*t / dur).clamp(0.0, 1.0) } else { 0.0 };
                *t += if *flags & baja != 0 { -1.0 } else { 1.0 };
                if *t < 0.0 || dur <= *t {
                    *flags ^= baja;
                    *t = t.clamp(0.0, dur.max(0.0));
                }
                u
            };
            if fl & 0x800 != 0 {
                let dur = p.pulse[1];
                let u = vaiven(&mut p.pulse[0], dur, &mut p.flags, N_PULSO_BAJA);
                p.escala = p.pulse[2] + p.pulse[3] * u;
            }
            let mut mul = [1.0f32; 3];
            if fl & 0x1000 != 0 {
                let u = vaiven(&mut p.mul_t, p.mul_time, &mut p.flags, N_MUL_BAJA);
                mul = core::array::from_fn(|k| p.mul0[k] + p.mul_d[k] * u);
            }
            p.size += p.size_v[(t >= corte) as usize];
            p.rot_z = envolver(p.rot_z + p.spin);
            let mut a = if t < entra && p.fade_in > 0.0 { p.age / p.fade_in } else { 1.0 };
            if sale <= t && p.fade_out > 0.0 {
                a = 1.0 - (p.age - (p.life - p.fade_out)) / p.fade_out;
            }
            let u = if p.flags & N_RAMPA != 0 {
                let u = if p.fade_time > 0.0 { (p.fade_t / p.fade_time).clamp(0.0, 1.0) } else { 0.0 };
                if fade0 <= t && t < fade1 {
                    p.fade_t += 1.0;
                }
                u
            } else {
                0.0
            };
            for k in 0..3 {
                p.col[k] = ((p.col0[k] + p.col_d[k] * u) * mul[k]).clamp(0.0, 255.0);
            }
            p.col[3] = (p.col0[3] * a * alfa).clamp(0.0, 255.0);
            if e.casillas > 1.0 {
                p.casilla = p.tex_frame.clamp(0.0, e.casillas - 1.0) as u8;
                if e.casillas as i32 % (e.def.b(d::TEX_STEP).max(1) as i32) == 0 {
                    p.tex_frame += 1.0;
                    if e.casillas <= p.tex_frame {
                        p.tex_frame = 0.0;
                    }
                }
            }
            if p.col[3] > 0.0 && p.size > 0.0 { p.flags |= N_VISIBLE } else { p.flags &= !N_VISIBLE }
            p.age += 1.0;
            let fila = p.flags & N_EN_FILA != 0;
            if p.life <= p.age {
                p.flags &= !(N_PUESTO | N_VISIBLE);
                if e.flags & E_PARADO != 0 || !fila {
                    *p = N0;
                    if antes == NIL {
                        self.emisores[h].head = sig;
                    } else {
                        self.nodos[antes as usize].next = sig;
                    }
                    i = sig;
                    continue;
                }
            }
            p.flags &= !N_EN_FILA;
            (antes, i) = (i, sig);
        }
    }

    /// Los cuadros que se ven de una fila.
    pub(crate) fn de(&self, h: usize) -> impl Iterator<Item = &Nodo> {
        let mut i = self.emisores[h].head;
        core::iter::from_fn(move || {
            let p = self.nodos.get(i as usize)?;
            i = p.next;
            Some(p)
        })
        .filter(|p| p.flags & N_VISIBLE != 0)
    }

    pub fn vivos(&self) -> usize {
        self.emisores.iter().filter(|e| e.vivo()).count()
    }
}

#[cfg(target_os = "psp")]
#[path = "../dibujo/enlace.rs"]
mod dibujo;

#[cfg(test)]
mod pruebas {
    use super::*;

    fn def() -> (&'static [u8], &'static [u8]) {
        let mut a = vec![0u8; 0x1A4];
        let mut b = vec![0u8; 0x12C];
        let f = |b: &mut Vec<u8>, o: usize, x: f32| b[o..o + 4].copy_from_slice(&x.to_le_bytes());
        for k in 0..3 {
            f(&mut a, d::SPACING + k * 4, 10.0);
            f(&mut a, d::LIFE + k * 4, 0.2);
            for j in 0..3 {
                f(&mut a, d::SIZE + k * 12 + j * 4, 8.0);
            }
            for c in 0..4 {
                f(&mut b, d2::COL0 + k * 16 + c * 4, 128.0);
            }
        }
        f(&mut a, d::FADE_OUT, 0.9);
        f(&mut a, d::SIZE_SPLIT, 0.5);
        (Vec::leak(a), Vec::leak(b))
    }

    #[test]
    fn una_fila_entre_dos_puntos() {
        let mut m = Box::new(Modulo::nuevo());
        let mut az = Azar(1);
        let (a, b) = def();
        let arg = Arg { pos: [0.0; 3], pos2: [0.0, 0.0, 95.0], tex: 0, life: 0.0, size: 1.0, hoja: 0, def: Blk(a), def2: Blk(b) };
        let h = m.crear(&arg, &mut az).unwrap();
        for _ in 0..20 {
            m.paso(&mut az);
        }
        assert_eq!(m.nodos.iter().filter(|n| n.life > 0.0).count(), 9, "95 / 10");
        let v: Vec<f32> = m.de(h).map(|n| n.origen[2]).collect();
        assert!(v.len() == 9 && v.windows(2).all(|w| w[1] > w[0] + 9.0), "{v:?}");
        // al acortarla se van los que sobran, y al pararla, todos
        m.poner_pos2(h, [0.0, 0.0, 35.0]);
        for _ in 0..10 {
            m.paso(&mut az);
        }
        assert_eq!(m.nodos.iter().filter(|n| n.life > 0.0).count(), 3);
        m.parar(h);
        for _ in 0..10 {
            m.paso(&mut az);
        }
        assert!(!m.vivo(h) && m.nodos.iter().all(|n| n.life == 0.0 && n.flags == 0));
        // el cuadro mira a lo largo de la fila
        let h = m.crear(&arg, &mut az).unwrap();
        m.paso(&mut az);
        let q = m.emisores[h].esquinas(m.de(h).next().unwrap());
        assert!(q.iter().all(|v| v[2].abs() < 1e-3 && (v[0].abs() - 4.0).abs() < 1e-3), "{q:?}");
    }
}
