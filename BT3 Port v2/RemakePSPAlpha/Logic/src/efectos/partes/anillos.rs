//! Anillos: tipo 10 de los paquetes de efectos (EftPart10: emisor, anillos y paso en src/battle/eft_w.c; partículas,
//! claves, giro y API en src/battle/eft_x.c; tipos en include/battle/eft_x.h, la referencia de los desplazamientos:
//! eft_w.h nombra distinto los mismos campos). Un emisor mantiene llenos (count + 1) × count huecos de anillo entre las
//! fracciones ringFrom / ringTo: en cada hueco vacío suelta una partícula en la esfera unidad a los ángulos del hueco
//! más un azar, que se aleja `dist`, gira, crece, cambia de color y se funde. En la Ultimate 0x2E8 de Goku (End) son
//! los círculos blancos (c3_r4.bin, partes 0 y 1 del grupo 10). Lo crea EftEmit_SpawnType10 (eft_i.c:393;
//! efectos/emisor.rs). 12 emisores, 150 anillos y 150 partículas compartidos (EftPart10Mgr).
//!
//! Cada emisor lleva sus dos bloques de definición: `def` (EftPart10Def, 0x210: 3 claves de cada valor, giro del
//! emisor, tiempos, flags, rejilla de textura, capa, banda de anillos, modo de dibujo) y `def2` (EftPart10Def2: colores
//! y estiramiento por clave). Los valores actuales son la clave 2 o, con la flag 0x200 de la definición, la
//! interpolación de las tres claves en el tiempo (EftPart10_StartKeys / UpdateKeys; aquí se calcula al pedirla).
//!
//! Se simula en coordenadas del juego, 30 pasos por segundo; el dibujo está en efectos/dibujo/anillos.rs.
//! Diferencias: generador aleatorio propio en lugar de Rand_FloatRange (VU0) y rand() de libc;
//! BtlScene_IsEffectStopped no se porta (siempre activos); el paso de la textura animada (EftVram_AddImage) no.

use crate::ptcl::{aplicar, asin, envolver, norm, rot_x, rot_y, rot_z, Azar, Blk, IDENT, V3};

pub const MAX_EMISORES: usize = 12;
pub const MAX_GRUPOS: usize = 150; // EFT_PART10_GRPS
pub const MAX_PTCL: usize = 150; // EFT_PART10_MAX
const PI: f32 = 3.14159265;
const NIL: u8 = u8::MAX;

// EFT_PART10_* (eft_x.h): flags del emisor
const E_ALIVE: u32 = 0x00001;
const E_DONE: u32 = 0x00002;
const E_NOEMIT: u32 = 0x00004;
const E_HOLD: u32 = 0x00008;
const E_FADE: u32 = 0x00010;
const E_KILL: u32 = 0x00020;
const E_TEXGRID: u32 = 0x00100;
pub(crate) const E_NODEPTH: u32 = 0x00400;
const E_KEY2: u32 = 0x20000;
const E_KEYANIM: u32 = 0x40000;
const E_STOPPED: u32 = 0x80000;

// EFT_PART10_P_*: flags de una partícula
const P_ALIVE: u32 = 0x0001;
pub(crate) const P_DRAW: u32 = 0x0040;
const P_RAMP: u32 = 0x0080;
const P_MIRROR: u32 = 0x0200;
const P_PULSE_DOWN: u32 = 0x1000;
const P_SCALEX: u32 = 0x2000;
const P_SCALEY: u32 = 0x4000;
const P_SCALEZ: u32 = 0x8000;
const P_MUL_DOWN: u32 = 0x10000;

/// EftPart10Def (eft_x.h; eft_w.h en los comentarios).
pub(crate) mod d {
    pub const SIZE: usize = 0x000; // [3 claves][3]
    pub const SIZE_RANGE: usize = 0x024;
    pub const ANGLE: usize = 0x048;
    pub const ANGLE_RANGE: usize = 0x054;
    pub const VEL_A: usize = 0x060; // unkC0, giro x por paso (medias vueltas)
    pub const VEL_A_RANGE: usize = 0x06C; // unkC8
    pub const VEL_B: usize = 0x078; // unkD0
    pub const VEL_B_RANGE: usize = 0x084; // unkD8
    pub const SPIN: usize = 0x090;
    pub const SPIN_RANGE: usize = 0x09C;
    pub const ANG_A: usize = 0x0A8; // unkF0: azar del ángulo del anillo (eft_w angA)
    pub const ANG_A_RANGE: usize = 0x0B4; // unkF8
    pub const ANG_B: usize = 0x0C0; // unk100
    pub const ANG_B_RANGE: usize = 0x0CC; // unk108
    pub const SPEED: usize = 0x0D8; // distancia inicial (eft_w dist)
    pub const SPEED_RANGE: usize = 0x0E4;
    pub const SPEED_BASE: usize = 0x0F0;
    pub const DIST_VEL: usize = 0x0FC; // unk128
    pub const DIST_VEL_RANGE: usize = 0x108; // unk130
    pub const SCALE_X: usize = 0x114; // desplazamiento del cuadro (eft_w unk20)
    pub const SCALE_Y: usize = 0x120;
    pub const LIFE: usize = 0x12C;
    pub const LIFE_RANGE: usize = 0x138;
    pub const DELAY: usize = 0x144; // unk158
    pub const DELAY_RANGE: usize = 0x150; // unk160
    pub const PULSE: usize = 0x15C; // unk168 [3][2]
    pub const PULSE_TIME: usize = 0x174; // unk178
    pub const TWIST: usize = 0x180;
    pub const SPIN_A: usize = 0x184;
    // (cada pista de giro y escala del emisor: 3 claves y sus 3 rangos 12 bytes después)
    pub const SPIN_B: usize = 0x19C;
    pub const SCALE: usize = 0x1B4;
    pub const COUNT: usize = 0x1CC;
    pub const SPIN_TIME: usize = 0x1D8;
    pub const SPIN_MID: usize = 0x1DC;
    pub const KEY_TIME: usize = 0x1E0;
    pub const KEY_MID: usize = 0x1E4;
    pub const FADE_IN: usize = 0x1E8;
    pub const FADE_OUT: usize = 0x1EC;
    pub const SIZE_MID: usize = 0x1F0;
    pub const FLAGS: usize = 0x1F4;
    pub const COLS: usize = 0x1F8;
    pub const ROWS: usize = 0x1F9;
    pub const TEX_STEP: usize = 0x1FA;
    pub const LAYER: usize = 0x1FB;
    pub const RING_FROM: usize = 0x1FC;
    pub const RING_TO: usize = 0x200;
    pub const YAW: usize = 0x204;
    pub const PITCH: usize = 0x208;
    pub const MODE: usize = 0x20C;
    pub const RAMP_MODE: usize = 0x20D;
}

/// EftPart10Def2.
mod d2 {
    pub const COLOR: usize = 0x000; // [3] Vec4
    pub const COLOR_RANGE: usize = 0x030;
    pub const END_COLOR: usize = 0x060;
    pub const END_COLOR_RANGE: usize = 0x090;
    pub const STRETCH_X: usize = 0x0C0; // [3][2]
    pub const STRETCH_Y: usize = 0x0D8;
    pub const STRETCH_Z: usize = 0x0F0;
    pub const STRETCH_TIME: usize = 0x108;
    pub const FADE0: usize = 0x114; // unk248
    pub const FADE1: usize = 0x120; // unk250
}

/// Argumento de EftPart10_Create (EftArg10 de EftEmit_SpawnType10).
pub struct Arg {
    pub pos: V3,
    pub dir: V3,
    /// Textura de la hoja (EftSetDef.unk2).
    pub tex: usize,
    /// Segundos de vida del emisor (EftSetDef.rate); <= 0: hasta que lo paren.
    pub life: f32,
    pub size: f32,
    /// Hoja de texturas: `(id del conjunto << 16) | entrada`.
    pub hoja: usize,
    pub def: Blk,
    pub def2: Blk,
}

/// EftPart10Ptcl (0x150 bytes en el juego).
#[derive(Clone, Copy)]
pub(crate) struct Ptcl {
    pub pos: V3,
    base: V3,
    pub off: [f32; 2],
    col0: [f32; 4],
    col_d: [f32; 3],
    pub col: [f32; 4],
    pub corner: [V3; 4],
    pub uv: [[f32; 2]; 4],
    dist: f32,
    dist_vel: f32,
    pub ang: [f32; 3],
    ang_vel: [f32; 3],
    pub size: f32,
    size_v: [f32; 2],
    fade_in: f32,
    fade_out: f32,
    pub scale: f32,
    pulse0: f32,
    pulse_t: f32,
    pulse_time: f32,
    pulse_d: f32,
    mul_d: [f32; 3],
    mul0: [f32; 3],
    mul_t: f32,
    mul_time: f32,
    fade_t: f32,
    fade_time: f32,
    tex_frame: f32,
    delay: f32,
    life: f32,
    age: f32,
    pub flags: u32,
    pub next: u8,
    prev: u8,
}

const PTCL0: Ptcl = Ptcl { pos: [0.0; 3], base: [0.0; 3], off: [0.0; 2], col0: [0.0; 4], col_d: [0.0; 3], col: [0.0; 4],
    corner: [[0.0; 3]; 4], uv: [[0.0; 2]; 4], dist: 0.0, dist_vel: 0.0, ang: [0.0; 3], ang_vel: [0.0; 3], size: 0.0,
    size_v: [0.0; 2], fade_in: 0.0, fade_out: 0.0, scale: 1.0, pulse0: 0.0, pulse_t: 0.0, pulse_time: 0.0,
    pulse_d: 0.0, mul_d: [0.0; 3], mul0: [0.0; 3], mul_t: 0.0, mul_time: 0.0, fade_t: 0.0, fade_time: 0.0,
    tex_frame: 0.0, delay: 0.0, life: 0.0, age: 0.0, flags: 0, next: NIL, prev: NIL };

/// EftPart10Grp: las partículas de un hueco de anillo.
#[derive(Clone, Copy)]
pub(crate) struct Grupo {
    flags: u32,
    pub head: u8,
    tail: u8,
    pub next: u8,
    prev: u8,
}

const GRUPO0: Grupo = Grupo { flags: 0, head: NIL, tail: NIL, next: NIL, prev: NIL };

/// EftPart10 (0x3D0 bytes en el juego).
#[derive(Clone, Copy)]
pub(crate) struct Emisor {
    pub def: Blk,
    def2: Blk,
    pub hoja: usize,
    pub tex: usize,
    pub pos: V3,
    dir: V3,
    pub size: f32,
    life: f32,
    pub scale: f32,
    count: f32,
    spin: [f32; 2],
    rot: [f32; 2],
    d_spin: [[f32; 2]; 2],
    d_scale: [f32; 2],
    d_count: [f32; 2],
    spin_time: f32,
    spin_mid: f32,
    key_time: f32,
    key_mid: f32,
    twist: f32,
    yaw: f32,
    pitch: f32,
    uv: [[f32; 4]; 16],
    tex_frames: f32,
    age: f32,
    delay: f32,
    hold: f32,
    fade: f32,
    fade_time: f32,
    pub flags: u32,
    pub grp_head: u8,
    grp_tail: u8,
}

const EMISOR0: Emisor = Emisor { def: Blk(&[]), def2: Blk(&[]), hoja: 0, tex: 0, pos: [0.0; 3], dir: [0.0, 0.0, 1.0],
    size: 1.0, life: 0.0, scale: 1.0, count: 0.0, spin: [0.0; 2], rot: [0.0; 2], d_spin: [[0.0; 2]; 2],
    d_scale: [0.0; 2], d_count: [0.0; 2], spin_time: 0.0, spin_mid: 0.0, key_time: 0.0, key_mid: 0.0, twist: 0.0,
    yaw: 0.0, pitch: 0.0, uv: [[0.0; 4]; 16], tex_frames: 0.0, age: 0.0, delay: 0.0, hold: 0.0, fade: 0.0,
    fade_time: 0.0, flags: 0, grp_head: NIL, grp_tail: NIL };

impl Emisor {
    pub fn vivo(&self) -> bool {
        self.flags & E_ALIVE != 0
    }
    pub fn dflags(&self) -> u32 {
        self.def.u32(d::FLAGS)
    }
    /// Factor de las claves: (segmento, t) con la animación de claves; None = la clave 2.
    fn tramo(&self) -> Option<(usize, f32)> {
        if self.flags & E_KEYANIM == 0 {
            return None;
        }
        let (seg, t) = if self.flags & E_KEY2 == 0 {
            (0, if self.key_mid != 0.0 { self.age / self.key_mid } else { 1.0 })
        } else {
            let l = self.key_time - self.key_mid;
            (1, if l != 0.0 { (self.age - self.key_mid) / l } else { 1.0 })
        };
        Some((seg, t.clamp(0.0, 1.0)))
    }
    /// Valor actual de una pista de 3 claves de `b` en `o` con paso `paso` bytes entre claves (EftPart10_UpdateKeys /
    /// SetKey(2)).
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
    /// Valor actual de una pista de colores (Vec4 por clave): el rgb interpolado y el alfa de la clave del tramo
    /// (UpdateKeys escala solo el rgb de la diferencia).
    fn k_color(&self, o: usize) -> [f32; 4] {
        let b = &self.def2;
        let (s, t) = match self.tramo() {
            None => (2, 0.0),
            Some(x) => x,
        };
        let a = |c: usize| b.f(o + s * 16 + c * 4);
        let n = |c: usize| if s < 2 { b.f(o + (s + 1) * 16 + c * 4) } else { a(c) };
        [a(0) + (n(0) - a(0)) * t, a(1) + (n(1) - a(1)) * t, a(2) + (n(2) - a(2)) * t, a(3)]
    }
    /// Pareja (a, b) de una pista de 3 claves de 2 valores.
    fn k2(&self, b: &Blk, o: usize) -> (f32, f32) {
        (self.clave(b, o, 8), self.clave(b, o + 4, 8))
    }
}

/// EftPart10Mgr: los emisores y los depósitos de anillos y partículas.
pub struct Modulo {
    pub(crate) emisores: [Emisor; MAX_EMISORES],
    pub(crate) grupos: [Grupo; MAX_GRUPOS],
    pub(crate) ptcl: [Ptcl; MAX_PTCL],
    grp_next: usize,
    ptcl_next: usize,
}

fn rango(az: &mut Azar, a: f32, b: f32) -> f32 {
    a + (b - a) * az.f()
}

impl Modulo {
    pub const fn nuevo() -> Modulo {
        Modulo { emisores: [EMISOR0; MAX_EMISORES], grupos: [GRUPO0; MAX_GRUPOS], ptcl: [PTCL0; MAX_PTCL], grp_next: 0,
            ptcl_next: 0 }
    }

    /// Borra todo (elemento a elemento: un temporal del módulo entero desborda la pila de la PSP).
    pub fn vaciar(&mut self) {
        for e in self.emisores.iter_mut() {
            *e = EMISOR0;
        }
        for g in self.grupos.iter_mut() {
            *g = GRUPO0;
        }
        for p in self.ptcl.iter_mut() {
            *p = PTCL0;
        }
        self.grp_next = 0;
        self.ptcl_next = 0;
    }

    /// Vacía solo los emisores que no son del conjunto `conj` (`hoja >> 16`).
    pub fn vaciar_salvo(&mut self, conj: usize) {
        for h in 0..MAX_EMISORES {
            if self.emisores[h].flags != 0 && self.emisores[h].hoja >> 16 != conj {
                self.terminar(h);
            }
        }
    }

    /// EftPart10_Term: devuelve partículas y anillos y libera el emisor.
    fn terminar(&mut self, h: usize) {
        let mut g = self.emisores[h].grp_head;
        while g != NIL {
            let mut i = self.grupos[g as usize].head;
            while i != NIL {
                let n = self.ptcl[i as usize].next;
                self.ptcl[i as usize] = PTCL0;
                i = n;
            }
            let n = self.grupos[g as usize].next;
            self.grupos[g as usize] = GRUPO0;
            g = n;
        }
        self.emisores[h] = EMISOR0;
    }

    /// EftPart10_Create + EftPart10_Init. None con los 12 ocupados.
    pub fn crear(&mut self, a: &Arg, az: &mut Azar) -> Option<usize> {
        let h = self.emisores.iter().position(|e| e.flags == 0)?;
        let mut e = EMISOR0;
        e.def = a.def;
        e.def2 = a.def2;
        e.hoja = a.hoja;
        e.tex = a.tex;
        e.pos = a.pos;
        e.dir = a.dir;
        e.size = a.size;
        e.life = a.life;
        let def = a.def;
        let fl = def.u32(d::FLAGS);
        if fl & 0x40 != 0 {
            Self::iniciar_giro(&mut e, az);
        } else {
            e.spin = [0.0; 2];
            e.scale = 1.0;
            e.count = def.f(d::COUNT);
        }
        if fl & 0x200 != 0 {
            // EftPart10_StartKeys con la edad 0: los tiempos de las claves
            e.key_time = def.f(d::KEY_TIME) * 30.0;
            e.key_mid = e.key_time * def.f(d::KEY_MID);
            e.flags |= E_KEYANIM;
        }
        let (cols, rows) = (def.b(d::COLS), def.b(d::ROWS));
        if cols >= 2 || rows >= 2 {
            e.tex_frames = (cols as f32) * (rows as f32);
            let (du, dv) = (1.0 / cols.max(1) as f32, 1.0 / rows.max(1) as f32);
            let mut n = 0;
            for j in 0..rows {
                for i in 0..cols {
                    if n < 16 {
                        e.uv[n] = [du * i as f32, dv * j as f32, du * i as f32 + du, dv * j as f32 + dv];
                    }
                    n += 1;
                }
            }
            e.flags |= E_TEXGRID;
        }
        e.pitch = envolver(def.f(d::PITCH) * PI);
        e.yaw = envolver(def.f(d::YAW) * PI);
        e.flags |= 0x41; // ALIVE | 0x40 (eft_w: w->flags |= 0x41)
        self.emisores[h] = e;
        Some(h)
    }

    /// EftPart10_InitSpin: giro y escala del emisor (flag 0x40); con la flag 0x20 un valor al azar de cada uno.
    fn iniciar_giro(e: &mut Emisor, az: &mut Azar) {
        let def = e.def;
        let r = |az: &mut Azar, o: usize, k: usize| {
            let a = def.f(o + k * 4);
            rango(az, a, a + def.f(o + 12 + k * 4))
        };
        if def.u32(d::FLAGS) & 0x20 != 0 {
            e.spin = [r(az, d::SPIN_A, 0) * 2.0 * PI, r(az, d::SPIN_B, 0) * 2.0 * PI];
            e.scale = r(az, d::SCALE, 0);
            e.count = def.f(d::COUNT);
            return;
        }
        e.spin_time = def.f(d::SPIN_TIME) * 30.0;
        e.spin_mid = e.spin_time * def.f(d::SPIN_MID);
        let (m, l) = (e.spin_mid, e.spin_time - e.spin_mid);
        let div = |x: f32, y: f32| if y != 0.0 { x / y } else { 0.0 };
        for (s, o) in [d::SPIN_A, d::SPIN_B].into_iter().enumerate() {
            let k = [r(az, o, 0) * 2.0 * PI, r(az, o, 1) * 2.0 * PI, r(az, o, 2) * 2.0 * PI];
            e.d_spin[s] = [div(k[1] - k[0], m), div(k[2] - k[1], l)];
            e.spin[s] = k[0];
        }
        let k = [r(az, d::SCALE, 0), r(az, d::SCALE, 1), r(az, d::SCALE, 2)];
        e.d_scale = [div(k[1] - k[0], m), div(k[2] - k[1], l)];
        e.scale = k[0];
        let c = [def.f(d::COUNT), def.f(d::COUNT + 4), def.f(d::COUNT + 8)];
        e.d_count = [div(c[1] - c[0], m), div(c[2] - c[1], l)];
        e.count = c[0];
    }

    fn e(&mut self, h: usize) -> Option<&mut Emisor> {
        self.emisores.get_mut(h).filter(|e| e.vivo())
    }
    pub fn vivo(&self, h: usize) -> bool {
        self.emisores.get(h).map(|e| e.vivo()).unwrap_or(false)
    }
    /// EftPart10_SetDelay / SetHold (EftSetDef.unk5 / unk6, en pasos).
    pub fn retrasos(&mut self, h: usize, inicio: f32, espera: f32) {
        if let Some(e) = self.e(h) {
            e.delay = inicio;
            e.hold = espera;
        }
    }
    pub fn poner_espera(&mut self, h: usize, f: f32) {
        if let Some(e) = self.e(h) {
            e.hold = f;
        }
    }
    /// EftPart10_SetFade (EftSetDef.unk7, en pasos): solo antes de pararlo.
    pub fn fundido(&mut self, h: usize, pasos: f32) {
        if let Some(e) = self.e(h).filter(|e| e.flags & E_STOPPED == 0) {
            e.fade_time = pasos;
            e.fade = pasos;
        }
    }
    /// EftPart10_SetNoDepth: sin prueba de profundidad.
    pub fn sin_profundidad(&mut self, h: usize) {
        if let Some(e) = self.e(h) {
            e.flags |= E_NODEPTH;
        }
    }
    pub fn poner_pos(&mut self, h: usize, p: V3) {
        if let Some(e) = self.e(h) {
            e.pos = p;
        }
    }
    /// EftPart10_Warp: mueve el emisor y traslada las esquinas de sus partículas por la posición nueva.
    pub fn saltar(&mut self, h: usize, p: V3) {
        let Some(e) = self.e(h) else { return };
        e.pos = p;
        let mut g = e.grp_head;
        while g != NIL {
            let mut i = self.grupos[g as usize].head;
            while i != NIL {
                let q = &mut self.ptcl[i as usize];
                for c in q.corner.iter_mut() {
                    *c = [c[0] + p[0], c[1] + p[1], c[2] + p[2]];
                }
                i = q.next;
            }
            g = self.grupos[g as usize].next;
        }
    }
    pub fn poner_dir(&mut self, h: usize, d: V3) {
        if let Some(e) = self.e(h) {
            e.dir = d;
        }
    }
    pub fn poner_tamano(&mut self, h: usize, t: f32) {
        if let Some(e) = self.e(h) {
            e.size = t;
        }
    }
    /// EftPart10_Stop: sigue emitiendo durante la espera, se funde y deja de emitir.
    pub fn parar(&mut self, h: usize) {
        if let Some(e) = self.e(h) {
            if e.flags & E_STOPPED != 0 {
                return;
            }
            let mut ya = true;
            if e.hold > 0.0 {
                e.flags |= E_HOLD;
                ya = false;
            }
            if e.fade_time > 0.0 {
                e.flags |= E_FADE;
                ya = false;
            }
            if ya {
                e.flags |= E_NOEMIT;
            }
            e.flags |= E_STOPPED;
        }
    }
    /// EftPart10_Kill: desaparece en la siguiente actualización.
    pub fn matar(&mut self, h: usize) {
        if let Some(e) = self.e(h) {
            e.flags |= E_KILL;
        }
    }

    /// Un paso de 1/30 s de todos los emisores (EftPart10_Update).
    pub fn paso(&mut self, az: &mut Azar) {
        for h in 0..MAX_EMISORES {
            if self.emisores[h].vivo() {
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
        if e.flags & E_FADE != 0 && e.flags & E_HOLD == 0 {
            alfa = if e.fade_time != 0.0 { e.fade / e.fade_time } else { 0.0 };
            if e.fade >= 0.0 {
                e.fade -= 1.0;
            } else {
                e.flags = (e.flags & !E_ALIVE) | E_DONE;
            }
        }
        if e.dflags() & 0x40 != 0 {
            Self::girar(e);
        }
        if self.emisores[h].flags & E_NOEMIT == 0 {
            self.emitir_anillos(h, az);
        }
        self.avanzar(h, alfa);
        let e = &mut self.emisores[h];
        e.age += 1.0;
        if e.flags & E_KEYANIM != 0 {
            if e.key_mid <= e.age && e.flags & E_KEY2 == 0 {
                e.flags |= E_KEY2;
            }
            if e.age >= e.key_time {
                e.flags &= !E_KEYANIM; // EftPart10_SetKey(2)
            }
        }
        if e.life * 30.0 <= e.age && e.life > 0.0 {
            if e.fade_time > 0.0 {
                e.flags |= E_STOPPED | E_FADE;
            } else {
                e.flags |= E_NOEMIT;
            }
        }
        if e.flags & E_HOLD != 0 {
            if e.hold > 0.0 {
                e.hold -= 1.0;
            } else {
                e.flags &= !E_HOLD;
                if e.flags & E_FADE == 0 {
                    e.flags |= E_NOEMIT;
                }
            }
        }
        if e.grp_head == NIL && e.flags & E_NOEMIT != 0 {
            e.flags |= E_DONE;
        }
        if e.flags & (E_KILL | E_DONE) != 0 {
            self.terminar(h);
        }
    }

    /// EftPart10_UpdateSpin: giro, escala y cantidad del emisor por sus claves; gira el emisor.
    fn girar(e: &mut Emisor) {
        if e.dflags() & 0x20 == 0 {
            let k = if e.age < e.spin_mid { Some(0) } else if e.age < e.spin_time { Some(1) } else { None };
            if let Some(k) = k {
                e.spin[0] += e.d_spin[0][k];
                e.spin[1] += e.d_spin[1][k];
                e.scale += e.d_scale[k];
                e.count += e.d_count[k];
            }
        }
        e.rot = [envolver(e.rot[0] + e.spin[0]), envolver(e.rot[1] + e.spin[1])];
    }

    /// EftPart10_EmitRings: llena los huecos de anillo vacíos entre ringFrom y ringTo.
    fn emitir_anillos(&mut self, h: usize, az: &mut Azar) {
        let e = self.emisores[h];
        let count = e.count as i32;
        if count <= 0 {
            return;
        }
        let paso = 1.0 / e.count * 2.0 * PI;
        let lim = [(e.count * e.def.f(d::RING_FROM)) as i32, (e.count * e.def.f(d::RING_TO)) as i32];
        let (aa, aar, ab, abr) = (e.k(d::ANG_A), e.k(d::ANG_A_RANGE), e.k(d::ANG_B), e.k(d::ANG_B_RANGE));
        let twist_paso = e.def.f(d::TWIST) * PI;
        self.emisores[h].twist = 0.0;
        let mut g = e.grp_head;
        for i in 0..count + 1 {
            if i < lim[0] || i > lim[1] {
                continue;
            }
            for j in 0..count {
                if g == NIL {
                    match self.grupo_nuevo(h) {
                        Some(n) => g = n,
                        None => continue,
                    }
                }
                if self.grupos[g as usize].head == NIL {
                    self.emisores[h].twist += twist_paso;
                    let a = envolver(paso * i as f32 + rango(az, aa, aa + aar) * PI);
                    let b = envolver(paso * j as f32 + rango(az, ab, ab + abr) * PI);
                    self.emitir(h, g, a, b, az);
                }
                self.grupos[g as usize].flags |= 0x800;
                g = self.grupos[g as usize].next;
            }
        }
    }

    /// EftPart10_NewGroup: un anillo libre del depósito (por turno), unido al emisor.
    fn grupo_nuevo(&mut self, h: usize) -> Option<u8> {
        if self.grp_next >= MAX_GRUPOS {
            self.grp_next = 0;
        }
        let inicio = self.grp_next;
        let mut i = inicio;
        loop {
            let j = i;
            i = (i + 1) % MAX_GRUPOS;
            if self.grupos[j].flags == 0 {
                self.grupos[j] = Grupo { flags: 1, ..GRUPO0 };
                let e = &mut self.emisores[h];
                if e.grp_head == NIL {
                    e.grp_head = j as u8;
                } else {
                    self.grupos[j].prev = e.grp_tail;
                    self.grupos[e.grp_tail as usize].next = j as u8;
                }
                e.grp_tail = j as u8;
                self.grp_next = i;
                return Some(j as u8);
            }
            if i == inicio {
                return None;
            }
        }
    }

    /// EftPart10_Emit: una partícula libre empezada en la esfera unidad a (yaw, pitch), unida al anillo.
    fn emitir(&mut self, h: usize, g: u8, yaw: f32, pitch: f32, az: &mut Azar) {
        if self.ptcl_next >= MAX_PTCL {
            self.ptcl_next = 0;
        }
        let inicio = self.ptcl_next;
        let mut i = inicio;
        loop {
            let j = i;
            i = (i + 1) % MAX_PTCL;
            if self.ptcl[j].flags == 0 {
                if let Some(mut p) = Self::iniciar_ptcl(&self.emisores[h], az) {
                    let (sy, cy) = unsafe { (psp::math::sinf(yaw), psp::math::cosf(yaw)) };
                    let (sp, cp) = unsafe { (psp::math::sinf(pitch), psp::math::cosf(pitch)) };
                    p.base = [sp * cy, cp * cy, sy];
                    p.pos = p.base;
                    p.flags |= P_ALIVE;
                    let gr = &mut self.grupos[g as usize];
                    p.prev = gr.tail;
                    p.next = NIL;
                    if gr.head == NIL {
                        gr.head = j as u8;
                    } else {
                        let t = gr.tail as usize;
                        self.ptcl[t].next = j as u8;
                    }
                    self.grupos[g as usize].tail = j as u8;
                    self.ptcl[j] = p;
                    self.ptcl_next = i;
                    return;
                }
            }
            if i == inicio {
                return;
            }
        }
    }

    /// EftPart10_InitPtcl: una partícula con los valores actuales de las claves del emisor; None si su vida es 0.
    fn iniciar_ptcl(e: &Emisor, az: &mut Azar) -> Option<Ptcl> {
        let def = e.def;
        let fl = e.dflags();
        let mut p = PTCL0;
        let r = |az: &mut Azar, o: usize, ro: usize| {
            let a = e.k(o);
            rango(az, a, a + e.k(ro))
        };
        p.off = [e.k(d::SCALE_X), e.k(d::SCALE_Y)];
        p.dist = e.k(d::SPEED_BASE) + r(az, d::SPEED, d::SPEED_RANGE);
        p.dist_vel = r(az, d::DIST_VEL, d::DIST_VEL_RANGE) * e.size;
        let life = r(az, d::LIFE, d::LIFE_RANGE) * 30.0;
        if life <= 0.0 {
            return None;
        }
        p.life = life;
        p.delay = r(az, d::DELAY, d::DELAY_RANGE) * 30.0;
        p.ang = [0.0, 0.0, (r(az, d::ANGLE, d::ANGLE_RANGE) + e.twist) * 2.0 * PI];
        p.ang_vel = [r(az, d::VEL_A, d::VEL_A_RANGE) * PI, r(az, d::VEL_B, d::VEL_B_RANGE) * PI,
            r(az, d::SPIN, d::SPIN_RANGE) * PI];
        if fl & 4 != 0 && az.u() & 1 == 0 {
            p.ang_vel[2] = -p.ang_vel[2];
        }
        // uv de las esquinas 0..3 (uv0 = esquinas 0 y 1, uv1 = 2 y 3); en espejo con la flag 2 y el giro negativo
        let (lo, hi) = (0.015625, 0.984375);
        if fl & 2 != 0 && p.ang_vel[2] < 0.0 {
            p.uv = [[hi, lo], [hi, hi], [lo, lo], [lo, hi]];
            p.flags |= P_MIRROR;
        } else {
            p.uv = [[lo, lo], [lo, hi], [hi, lo], [hi, hi]];
        }
        p.tex_frame = if fl & 0x10 != 0 { ((e.tex_frames - 1.0).max(0.0) * az.f()) as i32 as f32 } else { 0.0 };
        let mut s = [0.0f32; 3];
        for (k, x) in s.iter_mut().enumerate() {
            // size[clave][k]: la pista k de las tres de tamaño (nacer / medio / morir)
            let v = e.clave(&def, d::SIZE + k * 4, 12);
            let rv = e.clave(&def, d::SIZE_RANGE + k * 4, 12);
            *x = rango(az, v, v + rv);
        }
        let mid = def.f(d::SIZE_MID);
        p.size_v = [
            if p.life * mid != 0.0 { (s[1] - s[0]) / (p.life * mid) } else { 0.0 },
            if p.life * (1.0 - mid) != 0.0 { (s[2] - s[1]) / (p.life * (1.0 - mid)) } else { 0.0 },
        ];
        p.size = s[0];
        if fl & 0x80 != 0 {
            let (a, b) = e.k2(&def, d::PULSE);
            p.pulse_time = e.k(d::PULSE_TIME) * 30.0;
            p.pulse_t = 0.0;
            p.pulse_d = b - a;
            p.pulse0 = a;
            p.scale = a;
        } else {
            p.scale = 1.0;
        }
        match def.b(d::RAMP_MODE) {
            1 => {}
            2 => {
                if az.u() & 1 == 0 {
                    p.flags |= P_RAMP;
                }
            }
            _ => p.flags |= P_RAMP,
        }
        p.fade_time = p.life * (e.clave(&e.def2, d2::FADE1, 4) - e.clave(&e.def2, d2::FADE0, 4));
        p.fade_t = 0.0;
        if p.fade_time <= 0.0 {
            p.fade_time = p.life;
        }
        let (c, cr, ec, ecr) =
            (e.k_color(d2::COLOR), e.k_color(d2::COLOR_RANGE), e.k_color(d2::END_COLOR), e.k_color(d2::END_COLOR_RANGE));
        for k in 0..4 {
            p.col0[k] = rango(az, c[k], c[k] + cr[k]).clamp(0.0, 255.0);
        }
        let mut fin = [0.0f32; 3];
        for k in 0..3 {
            fin[k] = rango(az, ec[k], ec[k] + ecr[k]).clamp(0.0, 255.0);
        }
        p.col = [p.col0[0], p.col0[1], p.col0[2], 0.0];
        p.col_d = [fin[0] - p.col[0], fin[1] - p.col[1], fin[2] - p.col[2]];
        p.fade_in = p.life * def.f(d::FADE_IN);
        p.fade_out = p.life * (1.0 - def.f(d::FADE_OUT));
        if fl & 0x100 != 0 {
            p.mul_time = e.clave(&e.def2, d2::STRETCH_TIME, 4) * 30.0;
            p.mul_t = 0.0;
            for (k, o) in [d2::STRETCH_X, d2::STRETCH_Y, d2::STRETCH_Z].into_iter().enumerate() {
                let (a, b) = e.k2(&e.def2, o);
                p.mul_d[k] = b - a;
                p.mul0[k] = a;
            }
            for (k, f) in [P_SCALEX, P_SCALEY, P_SCALEZ].into_iter().enumerate() {
                if p.mul_d[k] != 0.0 {
                    p.flags |= f;
                }
            }
        }
        Some(p)
    }

    /// EftPart10_Step: cada partícula de cada anillo un paso; suelta las caducadas y los anillos sin rellenar.
    fn avanzar(&mut self, h: usize, alfa: f32) {
        let e = self.emisores[h];
        let fl = e.dflags();
        let (mut pitch, mut yaw) = (0.0, 0.0);
        if fl & 1 != 0 {
            pitch = envolver(asin(-e.dir[1]));
            yaw = envolver(crate::batalla::atan2(e.dir[0], e.dir[2]));
        }
        let (fade0, fade1) = (e.clave(&e.def2, d2::FADE0, 4), e.clave(&e.def2, d2::FADE1, 4));
        let size_split = e.def.f(d::SIZE_MID);
        let (fade_in_t, fade_out_t) = (e.def.f(d::FADE_IN), e.def.f(d::FADE_OUT));
        let tex_step = e.def.b(d::TEX_STEP).max(1) as i32;
        let mut g = e.grp_head;
        while g != NIL {
            let mut i = self.grupos[g as usize].head;
            while i != NIL {
                let p = &mut self.ptcl[i as usize];
                let sig = p.next;
                if p.delay > 0.0 {
                    p.delay -= 1.0;
                    i = sig;
                    continue;
                }
                let t = if p.life != 0.0 { p.age / p.life } else { 1.0 };
                let mut mul = [1.0f32; 3];
                if fl & 0x100 != 0 {
                    let u = if p.mul_time > 0.0 { (p.mul_t / p.mul_time).clamp(0.0, 1.0) } else { 1.0 };
                    for (k, f) in [P_SCALEX, P_SCALEY, P_SCALEZ].into_iter().enumerate() {
                        if p.flags & f != 0 {
                            mul[k] = p.mul0[k] + p.mul_d[k] * u;
                        }
                    }
                    p.mul_t += if p.flags & P_MUL_DOWN != 0 { -1.0 } else { 1.0 };
                    if p.mul_t >= p.mul_time || p.mul_t <= 0.0 {
                        p.flags ^= P_MUL_DOWN;
                        p.mul_t = p.mul_t.clamp(0.0, p.mul_time.max(0.0));
                    }
                }
                if fl & 0x80 != 0 {
                    let u2 = if p.pulse_time > 0.0 { (p.pulse_t / p.pulse_time).clamp(0.0, 1.0) } else { 1.0 };
                    p.scale = p.pulse0 + p.pulse_d * u2;
                    p.pulse_t += if p.flags & P_PULSE_DOWN != 0 { -1.0 } else { 1.0 };
                    if p.pulse_time <= p.pulse_t || p.pulse_t <= 0.0 {
                        p.flags ^= P_PULSE_DOWN;
                        // fallo del original (verificado): se acota el temporizador del multiplicador, no el del pulso
                        p.mul_t = p.mul_t.clamp(0.0, p.mul_time.max(0.0));
                    }
                }
                p.dist += p.dist_vel;
                for k in 0..3 {
                    p.ang[k] = envolver(p.ang[k] + p.ang_vel[k]);
                }
                let s = p.dist * e.size * e.scale;
                let v = [p.base[0] * s, p.base[1] * s, p.base[2] * s];
                let m = rot_x(&IDENT, e.yaw);
                let m = rot_y(&m, e.pitch);
                let m = rot_x(&m, envolver(p.ang[0] + e.rot[0] + pitch));
                let m = rot_y(&m, envolver(p.ang[1] + e.rot[1] + yaw));
                p.pos = aplicar(&m, v);
                p.size += if t < size_split { p.size_v[0] } else { p.size_v[1] };
                if p.flags & P_RAMP != 0 {
                    let u = if p.fade_time != 0.0 { (p.fade_t / p.fade_time).clamp(0.0, 1.0) } else { 1.0 };
                    for k in 0..3 {
                        p.col[k] = (p.col0[k] + p.col_d[k] * u) * mul[k];
                    }
                    if fade0 <= t && t < fade1 {
                        p.fade_t += 1.0;
                    }
                } else {
                    for k in 0..3 {
                        p.col[k] = p.col0[k] * mul[k];
                    }
                }
                let mut a = if t <= fade_in_t && p.fade_in > 0.0 { p.age / p.fade_in } else { 1.0 };
                if fade_out_t < t && p.fade_out > 0.0 {
                    a = 1.0 - (p.age - (p.life - p.fade_out)) / p.fade_out;
                }
                p.col[3] = p.col0[3] * a.clamp(0.0, 1.0) * alfa;
                for c in p.col.iter_mut() {
                    *c = c.clamp(0.0, 255.0);
                }
                if e.flags & E_TEXGRID != 0 {
                    let f = (p.tex_frame as usize).min(15);
                    let u = e.uv[f];
                    p.uv = if p.flags & P_MIRROR != 0 {
                        [[u[2], u[1]], [u[2], u[3]], [u[0], u[1]], [u[0], u[3]]]
                    } else {
                        [[u[0], u[1]], [u[0], u[3]], [u[2], u[1]], [u[2], u[3]]]
                    };
                    if (p.age as i32) % tex_step == 0 {
                        p.tex_frame += 1.0;
                        if e.tex_frames <= p.tex_frame {
                            p.tex_frame = 0.0;
                        }
                    }
                }
                if p.col[3] > 0.0 && p.size > 0.0 {
                    if e.def.b(d::MODE) != 1 {
                        Self::esquinas(p, &e);
                    }
                    p.flags |= P_DRAW;
                } else {
                    p.flags &= !P_DRAW;
                }
                p.age += 1.0;
                if p.life <= p.age || e.flags & E_KILL != 0 {
                    self.quitar_ptcl(g, i);
                }
                i = sig;
            }
            let sig_g = self.grupos[g as usize].next;
            let gr = self.grupos[g as usize];
            if gr.head == NIL && gr.flags & 0x800 == 0 {
                self.quitar_grupo(h, g);
            } else {
                self.grupos[g as usize].flags &= !0x800;
            }
            g = sig_g;
        }
    }

    /// EftPart10_BuildCorners: un cuadrado del tamaño de la partícula, escalado, movido a su desplazamiento, girado
    /// (z por su ángulo, y luego mirando desde el centro del emisor) y puesto en el emisor.
    fn esquinas(p: &mut Ptcl, e: &Emisor) {
        let k = e.size * e.scale * p.scale;
        let n = norm(p.pos);
        let pitch = envolver(asin(-n[1]));
        let yaw = envolver(crate::batalla::atan2(n[0], n[2]));
        let m = rot_z(&IDENT, p.ang[2]);
        let m = rot_x(&m, pitch);
        let m = rot_y(&m, yaw);
        let s = p.size * 0.5;
        for (j, b) in [[-s, -s], [-s, s], [s, -s], [s, s]].iter().enumerate() {
            let v = aplicar(&m, [b[0] * k + p.off[0], b[1] * k + p.off[1], 0.0]);
            p.corner[j] = [v[0] + p.pos[0] + e.pos[0], v[1] + p.pos[1] + e.pos[1], v[2] + p.pos[2] + e.pos[2]];
        }
    }

    fn quitar_ptcl(&mut self, g: u8, i: u8) {
        let (prev, next) = (self.ptcl[i as usize].prev, self.ptcl[i as usize].next);
        let gr = &mut self.grupos[g as usize];
        if prev == NIL {
            gr.head = next;
        } else {
            self.ptcl[prev as usize].next = next;
        }
        if next == NIL {
            self.grupos[g as usize].tail = prev;
        } else {
            self.ptcl[next as usize].prev = prev;
        }
        self.ptcl[i as usize] = PTCL0;
    }

    fn quitar_grupo(&mut self, h: usize, g: u8) {
        let (prev, next) = (self.grupos[g as usize].prev, self.grupos[g as usize].next);
        let e = &mut self.emisores[h];
        if prev == NIL {
            e.grp_head = next;
        } else {
            self.grupos[prev as usize].next = next;
        }
        if next == NIL {
            self.emisores[h].grp_tail = prev;
        } else {
            self.grupos[next as usize].prev = prev;
        }
        self.grupos[g as usize] = GRUPO0;
    }

    /// Partículas visibles de un emisor (dibujo).
    pub(crate) fn de(&self, h: usize) -> impl Iterator<Item = &Ptcl> {
        let mut g = self.emisores[h].grp_head;
        let mut i = NIL;
        core::iter::from_fn(move || loop {
            if i != NIL {
                let p = &self.ptcl[i as usize];
                i = p.next;
                return Some(p);
            }
            if g == NIL {
                return None;
            }
            i = self.grupos[g as usize].head;
            g = self.grupos[g as usize].next;
        })
        .filter(|p| p.flags & P_DRAW != 0)
    }
}

#[cfg(target_os = "psp")]
#[path = "../dibujo/anillos.rs"]
mod dibujo;
