//! Aura del luchador: las llamas de src/battle/eft_m.c (EftAura_SpawnFlame(s), StepFlames, UpdateState) y su dibujo
//! de eft_n.c (EftAura_DrawFlames, EftAura_BuildFlameMtx, EftAura_GetNodeFade), con la textura, las paletas y los
//! parámetros originales (`assets/aura_tex.bin`, `assets/aura_prm.bin`; Scripts/extraccion/export_psp_interfaz.py).
//! Cuándo se enciende y con qué fuerza: BtlFx_UpdateAura (btl_char_fx.c): nivel = ki / kiMax, 0 por debajo de la
//! mitad; ráfaga al cargar ki (petición 7).
//!
//! Se simula en coordenadas del juego (y hacia abajo): G = (10 x, -10 y, -10 z) del mundo del port, a 30 pasos por
//! segundo (el juego avanza los efectos 1/30 s por actualización).
//!
//! No incluido (Docs/habilidades/KI_REPRESENTACION_VISUAL.md): las chispas (el juego las mueve pero nunca las
//! dibuja), la ordenación por profundidad de la tabla de orden del GS y el pico de ráfaga (petición
//! 8, sin identificar). El reparto de la reserva de llamas sigue el índice, no la lista enlazada del juego (solo
//! cambia el orden de los números aleatorios).

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, GuPrimitive, GuState, TextureColorComponent, TextureEffect, TextureFilter,
    VertexType};

use crate::Stats;
use crate::texpack::Paquete;

const PARTES: usize = 10;
const LLAMAS: usize = 50; // gPool->flameMax: 50 por personaje

type V3 = [f32; 3];

fn sum(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn res(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn esc(a: V3, k: f32) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn punto(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cruz(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
/// Vec3_Normalize; un vector nulo da nulo (el juego daría NaN: no pasa con sus datos, aquí se evita).
fn norm(a: V3) -> V3 {
    let l = crate::sqrt(punto(a, a));
    if l < 1e-12 { [0.0; 3] } else { esc(a, 1.0 / l) }
}

/// La entrada 1 del común 3 (EftAuraPrm + EftAuraCfg / EftAuraData).
pub struct Prm {
    b: &'static [u8],
}

impl Prm {
    fn f(&self, o: usize) -> f32 {
        f32::from_le_bytes([self.b[o], self.b[o + 1], self.b[o + 2], self.b[o + 3]])
    }
    fn i(&self, o: usize) -> i32 {
        i32::from_le_bytes([self.b[o], self.b[o + 1], self.b[o + 2], self.b[o + 3]])
    }
    fn v4(&self, o: usize) -> [f32; 4] {
        [self.f(o), self.f(o + 4), self.f(o + 8), self.f(o + 12)]
    }
    // EftAuraPrm
    fn end_ratio(&self) -> f32 { self.f(0x0) }
    fn grow_ratio(&self) -> f32 { self.f(0x4) }
    fn start_dist(&self) -> f32 { self.f(0x8) }
    fn spark_rise(&self) -> f32 { self.f(0xC) }
    fn flame_step(&self) -> f32 { self.f(0x10) }
    fn lean(&self) -> f32 { self.f(0x14) }
    fn unk18(&self) -> f32 { self.f(0x18) }
    fn life(&self, k: usize) -> f32 { self.f(0x1C + k * 4) }
    fn fade_in(&self) -> f32 { self.f(0x2C) }
    fn fade_out(&self) -> f32 { self.f(0x30) }
    fn speed(&self, k: usize) -> f32 { self.f(0x34 + k * 4) }
    fn speed_rand(&self, k: usize, j: usize) -> f32 { self.f(0x4C + k * 8 + j * 4) }
    fn stretch(&self, k: usize) -> f32 { self.f(0x64 + k * 4) }
    fn size(&self, k: usize) -> f32 { self.f(0x74 + k * 4) }
    fn stretch_mul(&self, k: usize) -> f32 { self.f(0x84 + k * 4) }
    fn size_mul(&self, k: usize) -> f32 { self.f(0x90 + k * 4) }
    fn stretch_kind(&self, k: usize) -> f32 { self.f(0x9C + k * 4) }
    fn size_kind(&self, k: usize) -> f32 { self.f(0xAC + k * 4) }
    fn stretch_rand(&self, kind: usize, j: usize) -> f32 { self.f(0xBC + kind * 12 + j * 4) }
    fn end(&self, kind: usize, j: usize) -> f32 { self.f(0xE0 + kind * 12 + j * 4) }
    /// EftAuraPrmKind: side[2], away[2], out[2], turn, accel.
    fn kind(&self, kind: usize, j: usize) -> f32 { self.f(0x104 + kind * 0x20 + j * 4) }
    fn alpha(&self, k: usize) -> f32 { self.f(0x164 + k * 4) }
    fn alpha_mul(&self, k: usize) -> f32 { self.f(0x16C + k * 4) }
    fn spark_vel(&self) -> f32 { self.f(0x17C) }
    fn side_scale(&self) -> f32 { self.f(0x184) }
    fn drag(&self) -> f32 { self.f(0x188) }
    fn speed_ref(&self) -> f32 { self.f(0x18C) }
    fn out_rise(&self) -> f32 { self.f(0x190) }
    // EftAuraCfg
    fn fade_in_time(&self) -> f32 { self.f(0x194) }
    fn fade_out_time(&self) -> f32 { self.f(0x198) }
    fn burst_hold(&self) -> f32 { self.f(0x19C) }
    fn unk1a0(&self) -> f32 { self.f(0x1A0) }
    fn burst_speed(&self) -> f32 { self.f(0x1A4) }
    fn unk1a8(&self) -> f32 { self.f(0x1A8) }
    fn unk1ac(&self) -> f32 { self.f(0x1AC) }
    fn unk1b0(&self) -> f32 { self.f(0x1B0) }
    fn unk1b4(&self) -> f32 { self.f(0x1B4) }
    // EftAuraData
    fn corner(&self, b: bool, k: usize, i: usize) -> [f32; 4] { self.v4(if b { 0x290 } else { 0x210 } + (k * 4 + i) * 16) }
    fn uv(&self, k: usize, i: usize) -> [f32; 4] { self.v4(0x310 + (k * 4 + i) * 16) }
    /// part[i] = {node, nodeEnd, nodeRef} (cfg.flame[i].node es el mismo nodeEnd).
    fn parte(&self, p: usize, j: usize) -> i32 { self.i(0x410 + p * 12 + j * 4) }
    /// Los siete nodos del desvanecido: fadeNode[0..6] y spark[0].unk0 (EftAura_DrawFlames lee siete).
    fn nodo_fade(&self, k: usize) -> i32 { self.i(0x488 + k * 4) }
    fn color(&self, tipo: usize, k: usize) -> [f32; 4] { self.v4(0x510 + (tipo * 13 + k) * 16) }
    fn color_b(&self, fila: usize, k: usize) -> [f32; 4] { self.v4(0xC60 + (fila * 13 + k) * 16) }
}

#[derive(Clone, Copy, Default)]
struct Llama {
    vivo: bool,
    flags: u32,
    unk4: u8,
    kind: u8,
    tex: u8,
    part: u8,
    flip: u8,
    alt: u8,
    end_time: f32,
    time: f32,
    life: f32,
    scale: f32,
    size: f32,
    stretch: f32,
    size_rate: f32,
    stretch_rate: f32,
    end: f32,
    speed: f32,
    follow: f32,
    power: f32,
    offset: V3,
    pos: V3,
    color: [f32; 4],
    color_rate: [f32; 4],
    dir: V3,
    dir_start: V3,
    dir_turn: V3,
    mov: V3,
}

/// Lo que el aura lee del luchador cada paso (BtlCharApi_*), en coordenadas del juego.
pub struct Luchador<'a> {
    /// BtlCharApi_GetNodePos: posición de un nodo del modelo.
    pub nodo: &'a dyn Fn(i32) -> Option<V3>,
    /// Velocidad (por actualización) y su módulo (BtlCharApi_GetVelocity / GetSpeed).
    pub vel: V3,
    /// Dirección a la que mira (BtlCharApi_GetDir).
    pub dir: V3,
    /// Altura del modelo (BtlCharApi_GetHeight).
    pub altura: f32,
    /// Tipo de aura (BtlCharApi_GetAuraType: byte +3 del parámetro).
    pub tipo: i32,
}

pub struct Aura {
    // EftAuraWork
    activa: bool,
    flags: u32,
    alt_mask: u32,
    fade_a: i32,
    fade_b: i32,
    tipo: usize,
    color_count: i32,
    tex_first: usize,
    tex_count: i32,
    parts_started: usize,
    fade: i32,
    burst: i32,
    flame_count: i32,
    alpha: f32,
    burst_speed: f32,
    burst_time: f32,
    life_scale: f32,
    level: f32,
    burst_level: f32,
    unk50: f32,
    unk54: f32,
    unk58: f32,
    unk5c: f32,
    scale: f32,
    pos: V3,
    prev_pos: V3,
    part: [V3; PARTES],
    part_prev: [V3; PARTES],
    part_end: [V3; PARTES],
    part_ref: [V3; PARTES],
    unk310: V3,
    axis: V3,
    color_start: [f32; 4],
    color_end: [f32; 4],
    color_alt: [[f32; 4]; 4],
    llamas: [Llama; LLAMAS],
    azar: u32,
    // estado de BtlFx_UpdateAura en el port
    cargando_ant: bool,
    resplandor_ant: bool,
}

impl Aura {
    pub fn nuevo() -> Aura {
        Aura {
            activa: false, flags: 0, alt_mask: 0, fade_a: 0, fade_b: 0, tipo: 0, color_count: 1, tex_first: 0,
            tex_count: 0, parts_started: 0, fade: 0, burst: 0, flame_count: 0, alpha: 0.0, burst_speed: 0.0,
            burst_time: 0.0, life_scale: 1.0, level: 1.0, burst_level: 0.0, unk50: 1.0, unk54: 0.0, unk58: 1.0,
            unk5c: 0.0, scale: 1.0, pos: [0.0; 3], prev_pos: [0.0; 3], part: [[0.0; 3]; PARTES],
            part_prev: [[0.0; 3]; PARTES], part_end: [[0.0; 3]; PARTES], part_ref: [[0.0; 3]; PARTES],
            unk310: [0.0; 3], axis: [0.0; 3], color_start: [0.0; 4], color_end: [0.0; 4], color_alt: [[0.0; 4]; 4],
            llamas: [Llama::default(); LLAMAS], azar: 0x2468_ACE1, cargando_ant: false, resplandor_ant: false,
        }
    }

    /// RANDF: 0..1.
    fn randf(&mut self) -> f32 {
        self.azar = self.azar.wrapping_mul(1103515245).wrapping_add(12345);
        ((self.azar >> 8) & 0xFFFF) as f32 / 65535.0
    }
    fn rand(&mut self) -> u32 {
        self.azar = self.azar.wrapping_mul(1103515245).wrapping_add(12345);
        (self.azar >> 8) & 0x7FFF
    }

    /// EftAura_SetType: texturas y colores del tipo (8..10: dos texturas y la segunda tabla de colores).
    fn poner_tipo(&mut self, p: &Prm, tipo: i32) {
        let tipo = tipo.clamp(0, 10) as usize;
        self.flags &= !0x80;
        let mut alt = 0;
        if (8..=10).contains(&tipo) {
            self.flags |= 0x80;
            self.tex_count = 2;
            (self.tex_first, alt) = match tipo { 8 => (8, 0), 9 => (10, 2), _ => (12, 3) };
        }
        self.tipo = tipo.min(8);
        self.color_count = if self.flags & 0x80 != 0 { 2 } else { 1 };
        let multi = self.flags & 0x80 != 0;
        let fila = |k: usize| if multi { p.color_b(alt, k) } else { p.color(self.tipo, k) };
        let c0 = fila(0);
        self.color_start = [c0[0] / 255.0, c0[1] / 255.0, c0[2] / 255.0, c0[3] / 255.0];
        self.color_end = [c0[0] / 255.0, c0[1] / 255.0, c0[2] / 255.0, 0.0];
        for i in 0..4 {
            let j = if multi || self.tipo >= 8 { i } else { 0 };
            let c = fila(1 + j);
            self.color_alt[i] = [c[0] / 255.0, c[1] / 255.0, c[2] / 255.0, c[3] / 255.0];
        }
        self.tipo = tipo;
    }

    /// EftAura_Start.
    fn start(&mut self, reset: bool) {
        self.flags |= 1 | 0x10;
        if reset {
            self.unk5c = 0.0;
            self.burst = 0;
            self.burst_level = 0.0;
            self.fade_a = 0;
            self.unk54 = 0.0;
            self.fade_b = 0;
            self.life_scale = 1.0;
            self.unk50 = 1.0;
            self.unk58 = 1.0;
            self.fade = 1;
        }
    }

    /// EftAura_IsVisible.
    pub fn visible(&self) -> bool {
        self.activa && self.flags & 1 != 0 && self.alpha > 0.0
    }
    /// EftAura_IsBurstRising.
    pub fn rafaga_sube(&self) -> bool {
        self.visible() && self.burst == 1
    }

    /// EftAura_Request(variant 0): crea la tarea (con fundido de entrada) o reinicia la que hay.
    fn pedir(&mut self) {
        if !self.activa {
            let azar = self.azar;
            *self = Aura { azar, cargando_ant: self.cargando_ant, resplandor_ant: self.resplandor_ant, ..Aura::nuevo() };
            self.activa = true;
            self.level = 1.0;
            self.alpha = 0.0;
            self.flags |= 8;
            self.start(true);
        } else {
            self.start(false);
        }
    }

    /// EftAura_Stop(variant 0): fundido de salida final.
    fn parar(&mut self) {
        if self.activa && self.flags & 1 != 0 && self.fade != 3 && self.flags & 0x20 == 0 {
            self.fade = 3;
            self.burst = 0;
            self.burst_time = 0.0;
        }
    }

    /// BtlFx_UpdateAura + BtlFx_UpdatePowerUpLook (lo del aura) + EftAuraTask_Update: un paso del juego.
    /// `ki` / `ki_max`, `cargando` (petición 7: acción de carga de ki), `resplandor` (petición 4: el movimiento rápido, `Batalla::resplandor`).
    #[inline(never)]
    pub fn paso(&mut self, p: &Prm, l: &Luchador, ki: f32, ki_max: f32, cargando: bool, estallido: bool,
        resplandor: bool) {
        let mut nivel = if ki_max > 0.0 { ki / ki_max } else { 0.0 };
        if nivel < 0.5 {
            nivel = 0.0;
        }
        if nivel > 0.0 {
            self.pedir();
            self.level = nivel;
        } else {
            self.parar();
        }
        if self.activa {
            if cargando && !self.cargando_ant {
                // comando 2: EftAura_StartBurst
                self.burst_time = 0.0;
                self.burst = 1;
            }
            if !cargando && self.cargando_ant {
                // comando 3: EftAura_EndBurst
                self.burst_time = 0.0;
                self.burst = 4;
            }
            if estallido {
                // comando 4: EftAura_PeakBurst (petición 8, Max Power lleno)
                self.life_scale = 1.2;
                self.burst_level = 1.0;
                self.burst_time = 0.0;
                self.burst = 2;
            }
            if resplandor && !self.resplandor_ant && self.fade != 3 {
                self.fade = 2; // comando 6: EftAura_FadeOut
            }
            if !resplandor && self.resplandor_ant && self.fade != 3 {
                self.fade = 1; // comando 5: EftAura_FadeIn
            }
        }
        self.cargando_ant = cargando;
        self.resplandor_ant = resplandor;
        if !self.activa {
            return;
        }
        // EftAuraTask_Update
        self.poner_tipo(p, l.tipo);
        self.scale = (l.altura / 19.35).max(0.7);
        let nodo = |n: i32, def: V3| if n >= 0 { (l.nodo)(n).unwrap_or(def) } else { def };
        let raiz = (l.nodo)(3).unwrap_or([0.0; 3]);
        self.pos = raiz;
        self.unk310 = nodo(0x30, raiz);
        self.axis = nodo(0x11, raiz);
        for i in 0..PARTES {
            self.part[i] = nodo(p.parte(i, 0), raiz);
            self.part_end[i] = nodo(p.parte(i, 1), self.part[i]);
            self.part_ref[i] = nodo(p.parte(i, 2), self.part[i]);
        }
        if self.flags & 8 != 0 {
            self.prev_pos = self.pos;
            self.part_prev = self.part;
            self.flags &= !8;
        }
        self.actualizar_estado(p, l);
        self.prev_pos = self.pos;
        self.part_prev = self.part;
        if self.flags & 2 != 0 {
            // EftAuraTask_Term: la tarea muere con sus llamas
            self.activa = false;
            self.flags = 0;
            for f in self.llamas.iter_mut() {
                f.vivo = false;
            }
        }
    }

    // ---------------------------------------------------------------- llamas (eft_m.c)

    fn sacar_llama(&mut self) -> Option<usize> {
        self.llamas.iter().position(|f| !f.vivo)
    }

    /// EftAura_GetSparkDir: contra la velocidad, con una parte vertical al azar.
    fn dir_chispa(&mut self, p: &Prm, l: &Luchador) -> V3 {
        let v = esc(l.vel, p.spark_vel());
        let r = self.randf();
        let d = norm([-v[0], p.spark_rise() * r, -v[2]]);
        if punto(d, d) == 0.0 { [0.0, -1.0, 0.0] } else { d }
    }

    fn velocidad(l: &Luchador) -> f32 {
        crate::sqrt(punto(l.vel, l.vel))
    }

    fn flags_llama(&self, second: bool, alt: bool) -> u32 {
        let mut f = if second { 0x800 } else if alt { 0x400 } else { 0 };
        if self.flags & 0x80 != 0 {
            f |= 0x100;
        }
        if (9..=10).contains(&self.tipo) {
            f |= 0x200;
        }
        if self.burst == 1 {
            f |= 0x20;
        } else if self.burst == 2 {
            f |= 0x40;
        }
        if self.flags & 0x20 != 0 {
            f |= 0x1000;
        }
        f
    }

    fn vida_llama(&mut self, p: &Prm, flags: u32, burst: f32) -> f32 {
        let r = self.randf();
        let mut life = if flags & 0x200 != 0 { p.life(2) + p.life(2) * r } else { p.life(0) + p.life(1) * r };
        if flags & 0x20 != 0 {
            life *= 1.0 - burst * 0.15;
        } else if flags & 0x80 != 0 {
            life *= 0.85;
        }
        life
    }

    fn velocidad_llama(&mut self, p: &Prm, flags: u32, vel: f32, level: f32, burst: f32) -> f32 {
        let mut s = (vel * p.speed(2) + p.speed(0)) * level;
        if flags & 0x100 != 0 && flags & 0x800 != 0 {
            s += p.speed(3);
        }
        if flags & 0x80 != 0 {
            s += p.speed(4);
        } else if flags & 0x20 != 0 {
            s += p.speed(5) * burst;
        }
        let k = if flags & 0x800 == 0 { if flags & 0x400 != 0 { 1 } else { 0 } } else { 2 };
        let r = self.randf();
        s * (p.speed_rand(k, 0) + p.speed_rand(k, 1) * r)
    }

    fn alfa_llama(p: &Prm, flags: u32, alpha: f32) -> f32 {
        let mut a = alpha * if flags & 0x800 == 0 { p.alpha(0) } else { p.alpha(1) };
        a *= if flags & 0x80 != 0 {
            p.alpha_mul(2)
        } else if flags & 0x20 != 0 {
            p.alpha_mul(3)
        } else if flags & 0x800 == 0 {
            p.alpha_mul(0)
        } else {
            p.alpha_mul(1)
        };
        a
    }

    fn estirar(&mut self, p: &Prm, f: &Llama, vel: f32, fase: usize) -> f32 {
        let mut v = p.stretch(fase);
        if f.flags & 0x1000 != 0 {
            return 0.0;
        }
        v *= if f.flags & 0x100 != 0 {
            if f.flags & 0x800 == 0 { p.stretch_kind(2) } else { p.stretch_kind(3) }
        } else if f.flags & 0x800 == 0 {
            p.stretch_kind(0)
        } else {
            p.stretch_kind(1)
        };
        if f.flags & 0x80 != 0 {
            v *= p.stretch_mul(0);
        } else if f.flags & 0x20 != 0 {
            v *= p.stretch_mul(1);
        } else if f.flags & 0x40 != 0 {
            v *= p.stretch_mul(2);
        }
        let k = f.kind as usize;
        let r = self.randf();
        let mut q = p.stretch_rand(k, 0) + p.stretch_rand(k, 1) * r;
        q += vel * p.stretch_rand(k, 2);
        if q > 1.0 {
            q = 1.0;
        }
        v * q
    }

    fn tamano(p: &Prm, f: &Llama, fase: usize) -> f32 {
        let mut v = p.size(fase);
        if f.flags & 0x1000 != 0 {
            return 0.0;
        }
        // EftAura_GetFlameSize: con 0x100 las dos ramas usan sizeKind[2]
        v *= if f.flags & 0x100 != 0 { p.size_kind(2) } else { p.size_kind(0) };
        if f.flags & 0x80 != 0 {
            v *= p.size_mul(0);
        } else if f.flags & 0x20 != 0 {
            v *= p.size_mul(1);
        } else if f.flags & 0x40 != 0 {
            v *= p.size_mul(2);
        }
        v
    }

    fn fin_llama(&mut self, p: &Prm, f: &Llama, vel: f32) -> f32 {
        let k = f.kind as usize;
        let r = self.randf();
        let v = p.end(k, 0) + p.end(k, 1) * r - vel * p.end(k, 2);
        if f.flags & 0x800 == 0 { v.max(0.65) } else { v.max(0.9) }
    }

    /// EftAura_SpawnFlame.
    #[allow(clippy::too_many_arguments)]
    fn crear_llama(&mut self, p: &Prm, l: &Luchador, part: usize, pos: V3, offset: V3, follow: f32, alt: bool,
                   second: bool) -> bool {
        let Some(k) = self.sacar_llama() else { return false };
        let color = (self.rand() % self.color_count.max(1) as u32) as usize;
        let vel = Self::velocidad(l);
        let (life_scale, level, burst) = (self.life_scale, self.level, self.burst_level);
        let mut f = Llama { vivo: true, part: part as u8, ..Llama::default() };
        f.flags = self.flags_llama(second, alt);
        if !second {
            f.unk4 = 0;
            f.kind = if f.flags & 0x400 != 0 { 1 } else { 0 };
        } else {
            f.unk4 = 1;
            f.kind = 2;
        }
        f.life = self.vida_llama(p, f.flags, burst);
        f.time = f.life;
        f.offset = offset;
        f.follow = follow;
        f.speed = self.velocidad_llama(p, f.flags, vel, level, burst);
        f.power = life_scale * burst;
        f.scale = self.scale * level;
        f.size = Self::tamano(p, &f, 0);
        f.stretch = self.estirar(p, &f, vel, 0);
        let grow = f.life * p.grow_ratio();
        f.size_rate = (Self::tamano(p, &f, 1) - f.size) / grow;
        f.stretch_rate = (self.estirar(p, &f, vel, 1) - f.stretch) / grow;
        f.end = self.fin_llama(p, &f, vel);
        let mut dir = self.dir_chispa(p, l);
        // EftAura_GetFlameDragDir: contra el movimiento de la parte respecto a la raíz
        let ahora = res(pos, self.pos);
        let antes = res(self.part_prev[part], self.prev_pos);
        let drag = esc(norm(res(ahora, antes)), -p.drag());
        if f.flags & 0x100 != 0 {
            f.tex = (self.rand() % self.tex_count.max(1) as u32) as u8;
        }
        if f.flags & 0x800 == 0 {
            f.alt = 0;
            let r = self.randf();
            let c = esc([self.color_start[0], self.color_start[1], self.color_start[2]], r * 0.2 + 1.0);
            f.color = [c[0], c[1], c[2], 0.0];
            let d = res([self.color_end[0], self.color_end[1], self.color_end[2]], c);
            let d = esc(d, 1.0 / f.life);
            f.color_rate = [d[0], d[1], d[2], Self::alfa_llama(p, f.flags, self.color_start[3]) * level / p.fade_in()];
        } else {
            f.alt = 1;
            let ca = self.color_alt[color];
            f.color = [ca[0], ca[1], ca[2], 0.0];
            f.color_rate = [0.0, 0.0, 0.0, Self::alfa_llama(p, f.flags, ca[3]) * level / p.fade_in()];
        }
        let kd = f.kind as usize;
        let r1 = p.kind(kd, 0) + p.kind(kd, 1) * self.randf();
        let r2 = p.kind(kd, 2) + p.kind(kd, 3) * self.randf();
        let r3 = p.kind(kd, 4) + p.kind(kd, 5) * self.randf();
        // EftAura_GetFlameSideDir(away = r1, side = r2)
        let side = {
            let lado = r2 + p.unk1a0() * f.power * p.side_scale();
            let mut fd = norm([l.dir[0], 0.0, l.dir[2]]);
            let s = if self.rand() & 1 != 0 { -lado } else { lado };
            fd = esc(fd, s);
            let centro = [self.unk310[0], 0.0, self.unk310[2]];
            let o = esc(norm(res(centro, self.pos)), r1);
            [o[0] + fd[0], o[1], o[2] + fd[2]]
        };
        // EftAura_GetFlameOutDir
        let out = {
            let mut ratio = vel * p.speed_ref();
            let t = self.randf();
            let mut amount = r3 + p.unk1a0() * f.power;
            if ratio > 1.0 {
                ratio = 1.0;
            }
            amount *= 1.0 - ratio;
            let from = [self.axis[0] + (self.pos[0] - self.axis[0]) * t, self.pos[1],
                self.axis[2] + (self.pos[2] - self.axis[2]) * t];
            let d = norm(res(self.part[part], from));
            [d[0] * amount, d[1] * amount * p.out_rise(), d[2] * amount]
        };
        f.dir_turn = norm(sum(dir, drag));
        dir = norm(sum(sum(dir, side), drag));
        f.dir = norm(sum(out, dir));
        f.dir_start = f.dir;
        f.dir_turn = norm(res(f.dir, f.dir_turn));
        f.mov = esc(f.dir, p.start_dist());
        f.pos = sum(sum(pos, offset), f.mov);
        f.end_time = f.life * p.end_ratio();
        f.flip = (self.rand() % 2) as u8;
        self.llamas[k] = f;
        true
    }

    /// EftAura_SpawnFlames: las llamas de una parte (una por `flameStep` de su largo; una sola con `una`).
    fn crear_llamas(&mut self, p: &Prm, l: &Luchador, part: usize, una: bool) -> bool {
        let mut ret = false;
        let mut count = 1;
        let scale = self.scale;
        let step = p.flame_step() * scale;
        let pos = self.part[part];
        let mut delta = [0.0; 3];
        let nodo = p.parte(part, 1);
        if nodo >= 0 {
            let d = res(self.part_end[part], pos);
            let len = crate::sqrt(punto(d, d));
            delta = d;
            if step < len {
                count = (len / step + 1.0) as i32;
            }
        }
        for _ in 0..count {
            let t = if part < 2 { self.randf() * 0.4 + 0.3 } else { self.randf() };
            let _along = esc(delta, t);
            let r1 = self.randf() * 0.05 + 0.3;
            let r2 = self.randf() * 0.05 + 0.3;
            // EftAura_GetPartOffset: desde el eje (a la altura de la raíz) hacia la parte
            let from = [self.axis[0], self.pos[1], self.axis[2]];
            let d = norm(res(self.part[part], from));
            let offset = esc([d[0] * r1, d[1] * r2, d[2] * r1], scale);
            let mut alt;
            if self.alt_mask & (1 << part) != 0 {
                self.alt_mask &= !(1 << part);
                alt = true;
            } else {
                self.alt_mask |= 1 << part;
                alt = false;
            }
            if self.burst == 1 || self.burst == 2 {
                alt = part >= 6;
            }
            ret = self.crear_llama(p, l, part, pos, offset, t, alt, false);
            if ret {
                self.flame_count += 1;
                if self.flame_count < 45 && (part < 2 || self.rand() & 1 == 0)
                    && self.crear_llama(p, l, part, pos, offset, t, false, true) {
                    self.flame_count += 1;
                }
            }
            if una {
                break;
            }
        }
        ret
    }

    /// EftAura_StepFlames.
    fn mover_llamas(&mut self, p: &Prm, l: &Luchador) {
        let vel = Self::velocidad(l);
        for k in 0..LLAMAS {
            if !self.llamas[k].vivo {
                continue;
            }
            let mut f = self.llamas[k];
            if f.time > 0.0 {
                let part = f.part as usize;
                let mut pos = self.part[part];
                if p.parte(part, 1) >= 0 {
                    pos = sum(pos, esc(res(self.part_end[part], self.part[part]), f.follow));
                }
                pos = sum(pos, f.offset);
                let t = f.time / f.life;
                // EftAura_TurnFlame
                let t3 = t * t * t;
                let turn = p.kind(f.kind as usize, 6);
                let mut dir = sum(f.dir, esc(f.dir_start, (1.0 - t3) * 0.1 * turn));
                dir = sum(dir, esc(f.dir_turn, (1.0 - t) * 0.08 * turn));
                dir = sum(dir, esc(norm(res(pos, f.pos)), t3 * 0.15 * turn));
                f.dir = norm(dir);
                // EftAura_AccelFlame
                f.speed = (f.speed + p.speed(1) * (1.0 - t) * p.kind(f.kind as usize, 7)) * (t * 0.2 + 0.8);
                f.mov = sum(f.mov, esc(f.dir, f.speed + self.burst_speed));
                f.pos = sum(pos, f.mov);
                f.size = (f.size + f.size_rate).max(0.0);
                f.stretch = (f.stretch + f.stretch_rate).max(0.0);
                if f.flags & 8 == 0 && p.grow_ratio() < 1.0 - f.time / f.life {
                    f.size_rate = (Self::tamano(p, &f, 2) - f.size) / f.time;
                    f.stretch_rate = (self.estirar(p, &f, vel, 2) - f.stretch) / f.time;
                    f.flags |= 8;
                }
                if f.flags & 1 == 0 && p.fade_in() <= f.life - f.time {
                    f.color_rate[3] = 0.0;
                    f.flags |= 1;
                }
                if f.flags & 2 == 0 && f.time <= p.fade_out() {
                    f.color_rate[3] = -((f.color[3] - self.color_end[3]) * (1.0 / (f.time + 1.0)));
                    f.flags |= 2;
                }
                for c in 0..4 {
                    f.color[c] = (f.color[c] + f.color_rate[c]).clamp(0.0, 1.0);
                }
                f.time -= 1.0;
                self.llamas[k] = f;
                if f.time <= f.end_time {
                    if f.flags & 0x10 == 0 {
                        let mut g = self.llamas[k];
                        g.size_rate = (Self::tamano(p, &g, 3) - g.size) / g.time;
                        g.stretch_rate = (self.estirar(p, &g, vel, 3) - g.stretch) / g.time;
                        g.flags |= 0x10;
                        self.llamas[k] = g;
                    }
                    if self.llamas[k].flags & 4 == 0
                        && (self.llamas[k].flags & 0x800 != 0 || self.crear_llamas(p, l, part, true)) {
                        self.llamas[k].flags |= 4;
                    }
                }
            } else if f.flags & 4 == 0 {
                if self.crear_llamas(p, l, f.part as usize, true) {
                    self.llamas[k].flags |= 4;
                }
            } else {
                self.llamas[k].vivo = false;
                self.flame_count -= 1;
            }
        }
    }

    /// EftAura_UpdateState.
    fn actualizar_estado(&mut self, p: &Prm, l: &Luchador) {
        while self.parts_started < PARTES {
            let i = self.parts_started;
            self.crear_llamas(p, l, i, false);
            self.parts_started += 1;
        }
        if self.burst != 0 {
            if self.burst == 1 {
                self.burst_level += 0.15;
                self.life_scale = 1.2;
                if self.burst_level >= 1.0 {
                    self.burst_level = 1.0;
                }
            } else if self.burst == 2 {
                self.burst_level = 1.0;
                self.burst_time += 1.0;
                if p.burst_hold() <= self.burst_time {
                    self.burst = 3;
                    self.burst_time = 0.0;
                    self.fade_a = 1;
                    self.fade_b = 1;
                }
            } else {
                self.burst_level -= 0.1;
                if self.burst_level <= 0.0 {
                    self.burst_level = 0.0;
                    self.life_scale = (self.life_scale - 0.2).max(1.0);
                }
                if self.life_scale <= 1.0 && self.burst_level <= 0.0 {
                    self.burst = 0;
                }
            }
        }
        self.burst_speed = p.burst_speed() * self.burst_level;
        if self.fade_a == 1 {
            if self.unk50 > 0.0 {
                self.unk50 -= 1.0 / p.unk1b4();
                if self.unk50 <= 0.0 {
                    self.unk50 = 0.0;
                    self.unk54 = 0.0;
                    self.fade_a = 0;
                }
            }
        } else if self.unk50 < 1.0 {
            self.unk54 += 1.0 / p.unk1b0();
            self.unk50 += self.unk54;
            if self.unk50 >= 1.0 {
                self.unk50 = 1.0;
                self.unk54 = 0.0;
            }
        }
        if self.fade_b == 1 {
            if self.unk58 > 0.0 {
                self.unk58 -= 1.0 / p.unk1ac();
                if self.unk58 <= 0.0 {
                    self.unk58 = 0.0;
                    self.unk5c = 0.0;
                    self.fade_b = 0;
                }
            }
        } else if self.unk58 < 1.0 {
            self.unk5c += 1.0 / p.unk1a8();
            self.unk58 += self.unk5c;
            if self.unk58 >= 1.0 {
                self.unk58 = 1.0;
                self.unk5c = 0.0;
            }
        }
        if self.fade != 0 {
            if self.fade == 1 {
                self.alpha += 1.0 / p.fade_in_time();
                if self.alpha >= 1.0 {
                    self.alpha = 1.0;
                    self.fade = 0;
                }
            } else {
                self.alpha -= 1.0 / p.fade_out_time();
                if self.alpha <= 0.0 {
                    if self.fade == 3 {
                        self.flags |= 2;
                    }
                    self.alpha = 0.0;
                    self.fade = 0;
                }
            }
        }
        self.mover_llamas(p, l);
    }

    // ---------------------------------------------------------------- dibujo (eft_n.c)

    /// EftAura_DrawFlames. `cam_fwd`: eje de la vista (world2view2, columna 2) y `ojo`, en coordenadas del juego;
    /// `nodo`: BtlCharApi_GetNodePos. No se dibuja en técnicas, secuencias de rush ni con el resplandor
    /// del movimiento rápido (EftAuraTask_Draw; efectos/resplandor.rs), que la sustituye.
    #[inline(never)]
    pub unsafe fn dibujar(&self, p: &Prm, tex: &Paquete, nodo: &dyn Fn(i32) -> Option<V3>, cam_fwd: V3, ojo: V3,
                          st: &mut Stats) {
        if !self.activa || self.flags & 1 == 0 {
            return;
        }
        let a = self.alpha * self.unk50;
        if a <= 0.0 {
            return;
        }
        let multi = self.flags & 0x80 != 0;
        let mut nodos = [[0.0f32; 3]; 7];
        for (k, n) in nodos.iter_mut().enumerate() {
            *n = nodo(p.nodo_fade(k)).unwrap_or(self.pos);
        }
        let view = norm(cam_fwd);
        #[repr(C, align(4))]
        #[derive(Clone, Copy)]
        struct Vt {
            u: f32,
            v: f32,
            color: u32,
            x: f32,
            y: f32,
            z: f32,
        }
        // las llamas seguidas con la misma textura, en un solo dibujo (antes, uno por llama: cada dibujo suelto
        // cuesta ~1 µs de GE y ~2,5 µs de CPU en la PSP). Dos triángulos por llama, en el mismo orden.
        let vivas = self.llamas.iter().filter(|f| f.vivo && f.flags & 0x800 == 0).count();
        if vivas == 0 {
            return;
        }
        unsafe {
            sys::sceGuDisable(GuState::Lighting);
            sys::sceGuEnable(GuState::Texture2D);
            sys::sceGuEnable(GuState::Blend);
            sys::sceGuEnable(GuState::Fragment2X); // el color del GS: 0x80 = 1
            // capa 0 de la tabla de orden (ALPHA_1 0x44): mezcla normal; sin escribir profundidad
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
            sys::sceGuDepthMask(1);
            // prueba de alfa (no es del juego): fuera los fragmentos con alfa <= 4 de 255 (aportan menos del 2 %); el
            // GE no los mezcla con la pantalla, y las llamas son cuadros grandes que se tapan unos a otros
            sys::sceGuEnable(GuState::AlphaTest);
            sys::sceGuAlphaFunc(sys::AlphaFunc::Greater, 4, 0xff);
            sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
            sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
            sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
            sys::sceGuTexScale(1.0, 1.0);
            sys::sceGuTexOffset(0.0, 0.0);
            sys::sceGumMatrixMode(sys::MatrixMode::Model);
            sys::sceGumLoadIdentity();
        }
        let vt = unsafe { sys::sceGuGetMemory((vivas * 6 * core::mem::size_of::<Vt>()) as i32) as *mut Vt };
        let (mut ini, mut nv) = (0usize, 0usize);
        let soltar = |ini: usize, nv: usize, st: &mut Stats| {
            if nv > ini {
                unsafe {
                    sys::sceGumDrawArray(GuPrimitive::Triangles,
                        VertexType::TEXTURE_32BITF | VertexType::COLOR_8888 | VertexType::VERTEX_32BITF
                            | VertexType::TRANSFORM_3D,
                        (nv - ini) as i32, core::ptr::null_mut(), vt.add(ini) as *const c_void);
                }
                st.llamadas += 1;
                st.triangulos += ((nv - ini) / 3) as u32;
            }
        };
        let mut tex_actual = usize::MAX;
        for f in self.llamas.iter() {
            if !f.vivo || f.flags & 0x800 != 0 {
                continue;
            }
            let mut dir = f.dir;
            if p.parte(f.part as usize, 2) >= 0 {
                let d = punto(view, dir).abs();
                let away = norm({
                    let w = res(self.part_ref[f.part as usize], self.pos);
                    [w[0], 0.0, w[2]]
                });
                dir[0] += away[0] * d * 0.5;
                dir[2] += away[2] * d * 0.5;
            }
            let ndir = norm(dir);
            // EftAura_BuildFlameMtx: eje z a lo largo de la llama, inclinado hacia la vista
            let dv = punto(view, ndir);
            let (lean, v) = if dv < 0.0 { (-dv * p.lean(), esc(view, -1.0)) } else { (dv * p.lean(), view) };
            let z = norm(sum(ndir, esc(norm(res(ndir, v)), lean)));
            let x = norm(cruz(view, z));
            let y = norm(cruz(x, z));
            let w = f.stretch * f.scale * self.unk58;
            let h = f.size * f.scale * self.unk58;
            let mut esq = [[0.0f32; 3]; 4];
            let mut fade = [0.0f32; 4];
            let mut detras = false;
            for i in 0..4 {
                let c = p.corner(multi, f.unk4 as usize, i);
                let (cx, cy, mut cz) = (c[0] * w, c[1] * f.scale, c[2] * h);
                if i >= 2 {
                    cz *= f.end;
                }
                let q = sum(sum(sum(esc(x, cx), esc(y, cy)), esc(z, cz)), f.pos);
                if punto(res(q, ojo), view) < 2.0 {
                    detras = true;
                    break;
                }
                esq[i] = q;
                fade[i] = nodo_fade(p, q, &nodos, self.scale) * if i < 2 { 0.1 } else { 1.0 };
            }
            if detras {
                continue;
            }
            let (img, pal) = if multi { (8, self.tex_first + f.tex as usize) } else { (0, self.tipo.min(7)) };
            let clave = img * 64 + pal;
            if nv + 6 > vivas * 6 {
                break;
            }
            if clave != tex_actual {
                // lo de la textura anterior, antes de cambiarla
                soltar(ini, nv, st);
                ini = nv;
                if !unsafe { tex.usar(img, pal) } {
                    break;
                }
                tex_actual = clave;
            }
            let doble = |c: u32| (c * 2).min(255);
            // el byte del juego tal cual (con Fragment2X, 0x80 = neutro como en el GS); el alfa sí se dobla
            let rgb = |c: f32| (c * 255.0) as u32 & 0xFF;
            let col = rgb(f.color[0]) | rgb(f.color[1]) << 8 | rgb(f.color[2]) << 16;
            let uvk = f.unk4 as usize * 2 + f.flip as usize;
            // la tira 0 1 2 3 = los triángulos (0 1 2) y (2 1 3)
            let e: [Vt; 4] = core::array::from_fn(|i| {
                let al = (fade[i] * (f.color[3] * 255.0 * a)) as u32 & 0xFF;
                let uv = p.uv(uvk, i);
                // coordenadas del juego -> mundo del port
                Vt { u: uv[0], v: uv[1], color: col | doble(al) << 24, x: esq[i][0] * 0.1, y: -esq[i][1] * 0.1, z: -esq[i][2] * 0.1 }
            });
            for i in [0usize, 1, 2, 2, 1, 3] {
                unsafe { *vt.add(nv) = e[i] };
                nv += 1;
            }
        }
        soltar(ini, nv, st);
        unsafe {
            sys::sceGuDisable(GuState::AlphaTest);
            sys::sceGuDisable(GuState::Fragment2X);
            sys::sceGuDepthMask(0);
            sys::sceGuDisable(GuState::Texture2D);
            sys::sceGuDisable(GuState::Blend);
        }
    }
}

/// EftAura_GetNodeFade: 0.5..1 según la distancia de la esquina a los dos nodos más cercanos de siete.
fn nodo_fade(p: &Prm, pos: V3, nodos: &[V3; 7], scale: f32) -> f32 {
    let mut best = [-1.0f32, -1.0];
    let mut dist = 0.0;
    let mut ratio = 1.0;
    for (i, n) in nodos.iter().enumerate() {
        let d = res(pos, *n);
        let t = punto(d, d);
        // peculiaridad original: `dist` es el mínimo acumulado, no la distancia de este nodo
        if i == 0 || t < dist {
            dist = t;
        }
        if best[0] < 0.0 {
            best[0] = dist;
        } else if best[1] < 0.0 {
            if dist < best[0] {
                best[1] = best[0];
                best[0] = dist;
            } else {
                best[1] = dist;
            }
        } else if dist < best[0] {
            best[1] = best[0];
            best[0] = dist;
        } else if dist < best[1] {
            best[1] = dist;
        }
    }
    let (b0, b1) = (crate::sqrt(best[0]), crate::sqrt(best[1]));
    let d = b0 * p.unk18() + b1 * (1.0 - p.unk18());
    let limit = scale * 4.5;
    if d < limit {
        let r = d / limit;
        let r3 = r * r * r;
        ratio = r3 * r3;
    }
    ratio * 0.5 + 0.5
}

/// Carga los parámetros (`aura_prm.bin`, 0x1080 bytes) en `buf`.
pub unsafe fn cargar_prm(buf: &'static mut [u8]) -> Option<Prm> {
    unsafe {
        let fd = crate::mods::abrir(b"assets/aura_prm.bin\0".as_ptr(), sys::IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return None;
        }
        let n = sys::sceIoRead(fd, buf.as_mut_ptr() as *mut c_void, buf.len() as u32);
        sys::sceIoClose(fd);
        if n < 0x1070 {
            return None;
        }
        Some(Prm { b: buf })
    }
}
