//! Rayos: tipo 2 de los paquetes de efectos (EftRays, src/battle/eft_o.c; tipos en include/battle/eft_o.h). Hasta
//! 10 rayos por parte (EftRaysDef: claves de alto / ancho / color, parpadeo de longitud, pulso de color, giro,
//! retraso de aparición), cada uno un cuadro en el plano de la cámara que sale del punto de la parte, girado su
//! ángulo. Lo crea EftEmit_SpawnType2 (efectos/emisor.rs). 3 partes y 20 rayos en total (EftRaysMgr_Init).
//!
//! Se simula en coordenadas del juego, 30 pasos por segundo; el dibujo está en efectos/dibujo/rayos.rs.
//! Diferencias: generador aleatorio propio (el juego usa rand() de libc); la base de la vista sale del ojo (como los
//! sprites) y no de la matriz de la cámara; BtlScene_IsEffectStopped / IsEffectHidden no se portan; los divisores
//! que vienen de datos (tiempos de clave, de parpadeo y de pulso, altura de referencia) se guardan.

use crate::ptcl::{cruz, esc, norm, sum, Azar, Blk, V3};

pub const MAX_PARTES: usize = 3;
const MAX_RAYOS_PARTE: usize = 10;
const MAX_RAYOS: usize = 20;

// EFT_RAYS_* (eft_o.h)
const F_ALIVE: u32 = 0x01;
const F_TIMED: u32 = 0x04;
const F_STOP: u32 = 0x08;
const F_DEAD: u32 = 0x10;

/// EftRaysRayDef (0x78 bytes por rayo) y EftRaysDef.
mod rd {
    pub const TAM: usize = 0x78;
    pub const LEN: usize = 0x30;
    pub const FLICK_TIME: usize = 0x40;
    pub const COL_A: usize = 0x44;
    pub const COL_B: usize = 0x50;
    pub const ANGLE: usize = 0x60;
    pub const SPIN: usize = 0x64;
    pub const KEY_TIME: usize = 0x68;
    pub const KEY_SPLIT: usize = 0x6C;
    pub const DELAY: usize = 0x70;
    pub const BLEND: usize = 0x72;
    pub const COUNT: usize = 0x4B0;
    pub const FLAGS: usize = 0x4B4;
}

/// Lo que EftEmit_SpawnType2 le pasa a EftRays_Create (EftRaysArg) y los setters que llama después.
pub struct Arg {
    pub pos: V3,
    /// Textura del recurso (EftSetDef.unk2).
    pub tex: usize,
    /// Segundos; <= 0: hasta que lo paren.
    pub life: f32,
    pub size: f32,
    /// EftRaysDef (definición a del emisor).
    pub def: Blk,
    /// Hoja de texturas: `(id del conjunto << 16) | entrada`.
    pub hoja: usize,
}

/// EftRay.
#[derive(Clone, Copy)]
struct Rayo {
    idx: usize,
    color: [u8; 4],
    width: f32,
    height: f32,
    refh: f32,
    time: f32,
    total: f32,
    split: f32,
    rot: f32,
    len: f32,
    flick_t: f32,
    flick_time: f32,
    len_a: f32,
    len_b: f32,
    flick_dir: bool,
    col: [f32; 3],
    pulse_t: f32,
    pulse_time: f32,
    pulse_dir: bool,
    delay: i16,
    visible: bool,
}
const RAYO0: Rayo = Rayo { idx: 0, color: [0; 4], width: 0.0, height: 0.0, refh: 0.0, time: 0.0, total: 0.0,
    split: 0.0, rot: 0.0, len: 1.0, flick_t: 0.0, flick_time: 0.0, len_a: 0.0, len_b: 0.0, flick_dir: false,
    col: [1.0; 3], pulse_t: 0.0, pulse_time: 0.0, pulse_dir: false, delay: 0, visible: false };

/// EftRays.
#[derive(Clone, Copy)]
pub(crate) struct Rayos {
    flags: u32,
    pos: V3,
    tex: usize,
    pub(crate) hoja: usize,
    def: Blk,
    delay: f32,
    hold: f32,
    fade_time: f32,
    fade: f32,
    life: f32,
    alpha: f32,
    size: f32,
    n: usize,
    rayos: [Rayo; MAX_RAYOS_PARTE],
}
const RAYOS0: Rayos = Rayos { flags: 0, pos: [0.0; 3], tex: 0, hoja: 0, def: Blk(&[]), delay: 0.0, hold: 0.0,
    fade_time: 0.0, fade: 0.0, life: 0.0, alpha: 1.0, size: 1.0, n: 0, rayos: [RAYO0; MAX_RAYOS_PARTE] };

/// Un rayo listo para dibujar (EftRays_DrawRay): esquinas en coordenadas del juego, uv, color 0..255 (0x80 = 1) y
/// la capa de mezcla (EftRaysRayDef.blend).
#[derive(Clone, Copy)]
pub struct Cuadro {
    pub esq: [V3; 4],
    pub uv: [[f32; 2]; 4],
    pub color: [f32; 4],
    pub blend: i8,
    pub tex: usize,
}

/// gEftRays: las 3 partes y la reserva de 20 rayos.
pub struct Modulo {
    pub(crate) partes: [Rayos; MAX_PARTES],
    pub azar: Azar,
}

fn div(a: f32, b: f32) -> f32 {
    if b != 0.0 { a / b } else { 0.0 }
}

impl Rayo {
    /// EftRays_SetKey.
    fn poner_clave(&mut self, def: &Blk, key: usize) {
        let o = self.idx * rd::TAM;
        self.time = 0.0;
        self.total = def.f(o + rd::KEY_TIME) * 30.0;
        self.split = self.total * def.f(o + rd::KEY_SPLIT);
        let k = o + key * 16;
        self.color = [def.b(k + 12), def.b(k + 13), def.b(k + 14), def.b(k + 15)];
        self.width = def.f(k + 4);
        self.height = def.f(k);
        self.refh = def.f(o + 2 * 16);
    }

    /// EftRays_LerpKey.
    fn interpolar(&mut self, def: &Blk) {
        self.time += 1.0;
        if self.total < self.time {
            self.time = self.total;
        }
        let (ka, kb, t) = if self.time < self.split {
            (0, 1, div(self.time, self.split))
        } else {
            (1, 2, div(self.time - self.split, self.total - self.split))
        };
        let o = self.idx * rd::TAM;
        let (a, b) = (o + ka * 16, o + kb * 16);
        for j in 0..3 {
            let (ca, cb) = (def.b(a + 12 + j) as i32, def.b(b + 12 + j) as i32);
            self.color[j] = (ca + ((cb - ca) as f32 * t) as i32) as u8;
        }
        self.width = def.f(a + 4) + (def.f(b + 4) - def.f(a + 4)) * t;
        self.height = def.f(a) + (def.f(b) - def.f(a)) * t;
    }

    fn azar_len(&mut self, def: &Blk, az: &mut Azar) {
        let o = self.idx * rd::TAM + rd::LEN;
        self.len_a = def.f(o) + def.f(o + 4) * az.f();
        self.len_b = def.f(o + 8) + def.f(o + 12) * az.f();
    }
}

impl Rayos {
    fn vivo(&self) -> bool {
        self.flags & F_ALIVE != 0
    }

    /// EftRays_Step.
    fn avanzar(&mut self, az: &mut Azar) {
        let def = self.def;
        let fl = def.u32(rd::FLAGS);
        for r in self.rayos[..self.n].iter_mut() {
            let o = r.idx * rd::TAM;
            r.delay = r.delay.wrapping_sub(1);
            if r.delay <= 0 {
                r.delay = 0;
                r.visible = true;
            }
            if !r.visible {
                continue;
            }
            if fl & 1 != 0 {
                r.interpolar(&def);
            }
            if fl & 2 != 0 {
                r.flick_t += if r.flick_dir { -1.0 } else { 1.0 };
                if r.flick_t >= r.flick_time {
                    r.flick_t = r.flick_time;
                    r.azar_len(&def, az);
                    r.flick_dir = !r.flick_dir;
                } else if r.flick_t <= 0.0 {
                    r.flick_t = 0.0;
                    r.azar_len(&def, az);
                    r.flick_dir = !r.flick_dir;
                }
                let t = div(r.flick_t, r.flick_time);
                r.len = r.len_a + (r.len_b - r.len_a) * t;
            }
            if fl & 4 != 0 {
                r.pulse_t += if r.pulse_dir { -1.0 } else { 1.0 };
                if r.pulse_t >= r.pulse_time {
                    r.pulse_t = r.pulse_time;
                    r.pulse_dir = !r.pulse_dir;
                } else if r.pulse_t <= 0.0 {
                    r.pulse_t = 0.0;
                    r.pulse_dir = !r.pulse_dir;
                }
                let t = div(r.pulse_t, r.pulse_time);
                for j in 0..3 {
                    let a = def.f(o + rd::COL_A + 4 * j);
                    r.col[j] = a + (def.f(o + rd::COL_B + 4 * j) - a) * t;
                }
            }
            r.rot = crate::ptcl::envolver(r.rot + def.f(o + rd::SPIN));
        }
    }

    /// EftRays_Update.
    fn actualizar(&mut self, az: &mut Azar) {
        if self.delay <= 0.0 {
            self.avanzar(az);
            if self.flags & F_TIMED != 0 {
                self.life -= 1.0;
                if self.life <= 0.0 {
                    self.flags |= F_STOP;
                }
            }
        } else {
            self.delay -= 1.0;
        }
        if self.flags & F_STOP != 0 {
            if 0.0 < self.hold {
                self.hold -= 1.0;
            } else {
                let mut a = 0.0;
                if 0.0 < self.fade_time {
                    a = self.fade / self.fade_time;
                    self.fade -= 1.0;
                }
                if self.fade <= 0.0 {
                    self.flags |= F_DEAD;
                    self.flags &= !F_ALIVE;
                    a = 0.0;
                }
                self.alpha = a;
            }
        }
        if self.flags & F_DEAD != 0 {
            self.flags = 0;
        }
    }

    /// EftRays_DrawRay del rayo `r`.
    fn cuadro(&self, r: usize, ojo: V3) -> Option<Cuadro> {
        let ry = self.rayos[..self.n].get(r).filter(|r| r.visible)?;
        let def = self.def;
        let corner = [[-1.0, -1.0, 1.0], [1.0, -1.0, 1.0], [-1.0, 0.01, 0.0], [1.0, 0.01, 0.0]];
        let uv = [[0.0, 0.05], [1.0, 0.05], [0.0, 1.0], [1.0, 1.0]];
        let ratio = div(ry.height, ry.refh);
        let s = [ry.width * ry.len * self.size, ry.height * self.size, ratio * -10.0 * self.size];
        let (sn, cs) = unsafe { (psp::math::sinf(ry.rot), psp::math::cosf(ry.rot)) };
        let (x, y, z) = ejes_vista(self.pos, ojo);
        let mut esq = [[0.0f32; 3]; 4];
        for (e, c) in esq.iter_mut().zip(corner) {
            let (px, py, pz) = (c[0] * s[0], c[1] * s[1], c[2] * s[2]);
            let (qx, qy) = (cs * px - sn * py, sn * px + cs * py);
            *e = sum(sum(sum(esc(x, qx), esc(y, qy)), esc(z, pz)), self.pos);
        }
        let cl = |v: f32| v.clamp(0.0, 255.0);
        let color = [cl(ry.color[0] as f32 * ry.col[0]), cl(ry.color[1] as f32 * ry.col[1]),
            cl(ry.color[2] as f32 * ry.col[2]), cl(ry.color[3] as f32 * self.alpha)];
        Some(Cuadro { esq, uv, color, blend: def.b(ry.idx * rd::TAM + rd::BLEND) as i8, tex: self.tex })
    }
}

/// La base de la vista (x a la derecha de la pantalla, y hacia abajo, z del ojo al punto), como los sprites.
fn ejes_vista(pos: V3, ojo: V3) -> (V3, V3, V3) {
    let d = [pos[0] - ojo[0], pos[1] - ojo[1], pos[2] - ojo[2]];
    let vista = if d == [0.0; 3] { [0.0, 0.0, 1.0] } else { norm(d) };
    let arriba0 = if vista[1].abs() > 0.99 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
    let x = norm(cruz(arriba0, vista));
    let y = cruz(vista, x);
    (x, y, vista)
}

impl Modulo {
    pub const fn nuevo() -> Modulo {
        Modulo { partes: [RAYOS0; MAX_PARTES], azar: Azar(0x7A3D_1F05) }
    }

    pub fn vaciar(&mut self) {
        for r in self.partes.iter_mut() {
            *r = RAYOS0;
        }
    }

    /// Vacía solo lo que no es del conjunto `conj` (`hoja >> 16`): al cambiar de forma se recargan los archivos de la
    /// carga y de las técnicas, no el de la transformación (main.rs: cargar_carga / cargar_tecnicas).
    pub fn vaciar_salvo(&mut self, conj: usize) {
        for r in self.partes.iter_mut().filter(|r| r.flags != 0 && r.hoja >> 16 != conj) {
            *r = RAYOS0;
        }
    }

    fn r(&mut self, h: usize) -> Option<&mut Rayos> {
        self.partes.get_mut(h).filter(|r| r.vivo())
    }

    /// EftRays_Create + EftRays_Init + SetSize / SetPos. None con las 3 ocupadas.
    pub fn crear(&mut self, a: &Arg) -> Option<usize> {
        let usados: usize = self.partes.iter().filter(|r| r.flags != 0).map(|r| r.n).sum();
        let h = self.partes.iter().position(|r| r.flags == 0)?;
        let def = a.def;
        let mut w = RAYOS0;
        w.flags = F_ALIVE;
        if a.life > 0.0 {
            w.life = a.life * 30.0;
            w.flags |= F_TIMED;
        }
        w.def = def;
        w.tex = a.tex;
        w.hoja = a.hoja;
        w.pos = a.pos;
        w.size = a.size;
        let count = (def.u32(rd::COUNT) as i32).clamp(0, MAX_RAYOS_PARTE as i32) as usize;
        // EftRays_AllocRay: la reserva de 20 se acaba en silencio
        let n = count.min(MAX_RAYOS.saturating_sub(usados));
        for i in 0..n {
            let o = i * rd::TAM;
            let r = &mut w.rayos[i];
            *r = RAYO0;
            r.idx = i;
            r.rot = def.f(o + rd::ANGLE) * 3.14159265 / 180.0;
            r.delay = u16::from_le_bytes([def.b(o + rd::DELAY), def.b(o + rd::DELAY + 1)]) as i16;
            r.flick_time = def.f(o + rd::FLICK_TIME) * 30.0;
            r.azar_len(&def, &mut self.azar);
            r.pulse_time = def.f(o + rd::COL_B + 12) * 30.0;
            r.poner_clave(&def, if def.u32(rd::FLAGS) & 1 != 0 { 0 } else { 2 });
        }
        w.n = n;
        self.partes[h] = w;
        Some(h)
    }

    pub fn vivo(&self, h: usize) -> bool {
        self.partes.get(h).map(|r| r.vivo()).unwrap_or(false)
    }
    #[allow(dead_code)]
    pub fn vivos(&self) -> usize {
        self.partes.iter().filter(|r| r.vivo()).count()
    }
    #[allow(dead_code)]
    pub fn pos(&self, h: usize) -> V3 {
        self.partes.get(h).map(|r| r.pos).unwrap_or([0.0; 3])
    }
    /// Factor de longitud del rayo `r` (pruebas).
    #[allow(dead_code)]
    pub fn largo(&self, h: usize, r: usize) -> f32 {
        self.partes.get(h).and_then(|p| p.rayos[..p.n].get(r)).map(|r| r.len).unwrap_or(0.0)
    }
    /// Número de rayos de la parte.
    pub fn rayos(&self, h: usize) -> usize {
        self.partes.get(h).filter(|r| r.flags != 0).map(|r| r.n).unwrap_or(0)
    }
    /// El rayo `r` listo para dibujar (None si aún no aparece).
    pub fn cuadro(&self, h: usize, r: usize, ojo: V3) -> Option<Cuadro> {
        self.partes.get(h).filter(|p| p.flags != 0)?.cuadro(r, ojo)
    }
    /// EftRays_SetDelay / SetHold / SetFade (EftSetDef.unk5 / unk6 / unk7, en pasos).
    pub fn retrasos(&mut self, h: usize, delay: f32, hold: f32, fade: f32) {
        if let Some(r) = self.r(h) {
            r.delay = delay;
            r.hold = hold;
            r.fade = fade;
            r.fade_time = fade;
        }
    }
    pub fn poner_pos(&mut self, h: usize, p: V3) {
        if let Some(r) = self.r(h) {
            r.pos = p;
        }
    }
    pub fn poner_tamano(&mut self, h: usize, s: f32) {
        if let Some(r) = self.r(h) {
            r.size = s;
        }
    }
    /// EftRays_Stop: espera y funde.
    pub fn parar(&mut self, h: usize) {
        if let Some(r) = self.r(h) {
            r.flags |= F_STOP;
        }
    }
    /// EftRays_Kill: muere en su siguiente actualización.
    pub fn matar(&mut self, h: usize) {
        if let Some(r) = self.r(h) {
            r.flags |= F_DEAD;
        }
    }

    /// Un paso de 1/30 s de todas las partes (EftRays_Update).
    pub fn paso(&mut self) {
        let az = &mut self.azar;
        for r in self.partes.iter_mut() {
            if r.flags != 0 {
                r.actualizar(az);
            }
        }
    }
}

#[cfg(target_os = "psp")]
#[path = "../dibujo/rayos.rs"]
mod dibujo;
