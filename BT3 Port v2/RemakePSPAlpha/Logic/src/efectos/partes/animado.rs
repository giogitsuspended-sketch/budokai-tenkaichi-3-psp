//! Partes animadas: tipo 14 de los paquetes de efectos (EftAnimPart, src/battle/eft_aa.c) y su objeto, la animación
//! de sprites por claves de un paquete "V000" (EftSprAnim / EftSprPack, src/battle/eft_ae.c; tipos en
//! include/battle/eft_ae.h y eft_aa.h). Cada capa del paquete es un cuadro de 10 x 10 con textura de la hoja del
//! conjunto, interpolado entre claves (posición, giro, escala, color), de cara a la cámara o a lo largo de la
//! dirección del objeto, con rejilla de fotogramas, parpadeo, temblor y giro acumulado. Lo crea
//! EftEmit_SpawnType14 (efectos/emisor.rs). 32 partes (EftAnimPartMgr_Init, la reserva gEftSprAnimPool).
//!
//! Se simula en coordenadas del juego, 30 pasos por segundo; el dibujo está en efectos/dibujo/animado.rs.
//! Diferencias: generador aleatorio propio (el juego usa rand() de libc: dos por capa y paso); la base de la vista
//! de las capas de cara a la cámara sale del ojo (como los sprites) y no de la matriz de la cámara;
//! Mtx_RotateXYZ se aplica X, luego Y, luego Z (los paquetes vistos solo giran en Z); BtlScene_IsEffectStopped /
//! IsEffectHidden / IsCharInView no se portan (siempre activos; la vista, `ptcl::a_la_vista`).

use crate::ptcl::{cruz, norm, sum, Azar, Blk, V3};

pub const MAX_ANIMADOS: usize = 32;
const MAX_CAPAS: usize = 16;

// EFT_ANIMPART_* (eft_aa.h)
const F_VALID: u32 = 1;
const F_STARTED: u32 = 2;
const F_ENDING: u32 = 4;
const F_DEAD: u32 = 8;
const F_TIMED: u32 = 0x10;

// EFT_SPR_LAYER_* (eft_ae.h)
const L_LOOP: u32 = 0x1;
const L_SLOT_MODE: u32 = 0x2;
const L_BILLBOARD: u32 = 0x4;
const L_SUBDIV: u32 = 0x8;
const L_GRID: u32 = 0x10;
const L_GRID_RAND: u32 = 0x20;
const L_SPIN: u32 = 0x40;
const L_BLINK: u32 = 0x80;
const L_JIT_XY: u32 = 0x100;
const L_JIT_X: u32 = 0x200;
const L_JIT_Y: u32 = 0x400;

// EFT_SPR_DRAW_*
const D_BILLBOARD: u32 = 0x1;
const D_ORIENTED: u32 = 0x2;
const D_MODE1: u32 = 0x4;
const D_MODE0: u32 = 0x8;
const D_MODE2: u32 = 0x10;

/// Celdas de las rejillas (gEftSprGridUv2x2 / 4x2 / 4x4 / 3x3, 0x2C4390 de SLUS_216.78): columnas, filas y paso
/// (el 3x3 usa 0,33 y no 1/3).
fn rejilla(grid: i8) -> Option<(usize, usize, f32, f32)> {
    match grid {
        0 => Some((2, 2, 0.5, 0.5)),
        1 => Some((4, 2, 0.25, 0.5)),
        2 => Some((4, 4, 0.25, 0.25)),
        3 => Some((3, 3, 0.33, 0.33)),
        _ => None,
    }
}

/// Lo que EftEmit_SpawnType14 le pasa a EftAnimPart_Create (EftAnimPartArg).
pub struct Arg {
    pub pos: V3,
    pub dir: V3,
    /// EftSetDef.unk4: capa de dibujo (0..9).
    pub modo: u8,
    /// Segundos; <= 0: hasta que lo paren.
    pub life: f32,
    pub size: f32,
    /// El paquete V000 (definición a del emisor).
    pub pack: Blk,
    /// Hoja de texturas (el conjunto de 32 del recurso): `(id del conjunto << 16) | entrada`.
    pub hoja: usize,
}

/// EftSprLayer: estado de una capa.
#[derive(Clone, Copy)]
struct Capa {
    def: usize,
    keys: usize,
    loop_start: f32,
    frame: f32,
    time: f32,
    last_frame: f32,
    fade_len: f32,
    fade_left: f32,
    speed: f32,
    loops: i32,
    rand1: i32,
    rand2: i32,
    fin: bool,
    alpha: f32,
    rot: V3,
    spin: V3,
}
const CAPA0: Capa = Capa { def: 0, keys: 0, loop_start: 0.0, frame: 0.0, time: 0.0, last_frame: 0.0, fade_len: 0.0,
    fade_left: 0.0, speed: 0.0, loops: 0, rand1: 0, rand2: 0, fin: false, alpha: 0.0, rot: [0.0; 3], spin: [0.0; 3] };

/// EftAnimPart (con su EftSprAnim y su hueco de la reserva).
#[derive(Clone, Copy)]
pub(crate) struct Animado {
    pub(crate) flags: u32,
    pos: V3,
    dir: V3,
    escala: f32,
    color: [f32; 4],
    pack: Blk,
    pub(crate) hoja: usize,
    modo: u8,
    delay: f32,
    hold: f32,
    fade_time: f32,
    fade: f32,
    life: f32,
    n: usize,
    capas: [Capa; MAX_CAPAS],
}
const ANIMADO0: Animado = Animado { flags: 0, pos: [0.0; 3], dir: [0.0, 0.0, -1.0], escala: 1.0, color: [1.0; 4],
    pack: Blk(&[]), hoja: 0, modo: 0, delay: 0.0, hold: 0.0, fade_time: 0.0, fade: 0.0, life: 0.0, n: 0,
    capas: [CAPA0; MAX_CAPAS] };

/// Una capa lista para dibujar (EftSprAnim_DrawLayerAt): esquinas en coordenadas del juego en el orden de
/// EftSprAnim_DrawQuad (0 (-5, -5), 1 (5, -5), 2 (-5, 5), 3 (5, 5)), uv, color 0..255 (0x80 = 1) y lo que elige el
/// dibujo.
#[derive(Clone, Copy)]
pub struct Cuadro {
    pub esq: [V3; 4],
    pub uv: [[f32; 2]; 4],
    pub color: [f32; 4],
    /// Textura del conjunto (EftSprLayerDef.tex).
    pub tex: usize,
    /// Capa de la tabla de orden (EftSprLayerDef.otLayer).
    pub ot: u8,
    /// Modo de dibujo: 0 con profundidad, 1 / 2 delante de todo.
    pub modo: u8,
    /// Cuatro cuartos con la textura en espejo (EftSprAnim_DrawQuadSubdiv).
    pub subdiv: bool,
    #[allow(dead_code)]
    pub frame: i32,
    #[allow(dead_code)]
    pub escala: V3,
    #[allow(dead_code)]
    pub celda: usize,
}

/// gEftAnimPartList y gEftSprAnimPool.
pub struct Modulo {
    pub(crate) partes: [Animado; MAX_ANIMADOS],
    pub azar: Azar,
}

// Lectura del paquete V000
fn capa_def(l: usize) -> usize {
    0x20 + l * 0x20
}
fn key_frame(pk: &Blk, k: usize) -> i32 {
    pk.u32(k + 0x34) as i32
}
fn v3(pk: &Blk, o: usize) -> V3 {
    [pk.f(o), pk.f(o + 4), pk.f(o + 8)]
}
fn lerp3(a: V3, b: V3, t: f32) -> V3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// EftSprPack_IsValid + EftSprPack_Bind: el desplazamiento de las claves de cada capa; None si el paquete no cabe.
fn enlazar(pk: &Blk, keys: &mut [usize; MAX_CAPAS]) -> Option<usize> {
    let d = pk.0;
    if d.len() < 0x20 || &d[0..4] != b"V000" {
        return None;
    }
    let n = pk.b(4) as usize;
    if n > MAX_CAPAS || 0x20 + n * 0x20 > d.len() {
        return None;
    }
    let mut k = pk.u32(8) as usize;
    for (l, slot) in keys.iter_mut().enumerate().take(n) {
        let o = capa_def(l);
        let kc = pk.b(o + 4) as usize;
        if kc == 0 || pk.b(o + 5) as usize >= kc || pk.b(o + 6) as usize >= kc || k + kc * 0x40 > d.len() {
            return None;
        }
        *slot = k;
        k += kc * 0x40;
    }
    Some(n)
}

impl Animado {
    fn vivo(&self) -> bool {
        self.flags & F_VALID != 0
    }

    /// EftSprAnim_Start (`inicio`) / EftSprAnim_Restart.
    fn empezar(&mut self, inicio: bool) {
        let pk = self.pack;
        for l in 0..self.n {
            let c = &mut self.capas[l];
            let o = c.def;
            let fl = pk.u32(o + 0x10);
            c.loop_start = 0.0;
            c.last_frame = (pk.i16(o + 8) - 1) as f32;
            c.fade_len = pk.u32(o + 0x18) as i32 as f32;
            c.fade_left = c.fade_len;
            c.frame = 0.0;
            c.alpha = 1.0;
            if inicio {
                c.time = 0.0;
            }
            c.speed = pk.b(o + 3) as f32;
            c.fin = false;
            c.loops = 0;
            if fl & L_LOOP != 0 {
                c.loop_start = key_frame(&pk, c.keys + pk.b(o + 6) as usize * 0x40) as f32;
                c.last_frame = key_frame(&pk, c.keys + pk.b(o + 5) as usize * 0x40) as f32;
                c.loops = pk.b(o + 7) as i8 as i32;
            }
            if inicio && fl & L_SPIN != 0 {
                c.rot = [0.0; 3];
                c.spin = v3(&pk, c.keys + 0x10);
            }
        }
    }

    /// EftSprAnim_IsPlaying.
    fn sonando(&self) -> bool {
        self.capas[..self.n].iter().any(|c| !c.fin)
    }

    /// EftSprAnim_Step.
    fn avanzar(&mut self, az: &mut Azar) {
        for l in 0..self.n {
            let c = &mut self.capas[l];
            c.frame += c.speed + c.speed;
            c.time += c.speed + c.speed;
            c.rand1 = az.u() as i32;
            c.rand2 = az.u() as i32;
            c.rot = sum(c.rot, c.spin);
            for a in c.rot.iter_mut() {
                if *a > 360.0 {
                    *a -= 360.0;
                }
                if *a < 0.0 {
                    *a += 360.0;
                }
            }
            if c.frame >= c.last_frame {
                if c.loops > 0 || c.loops == -1 {
                    c.frame = c.loop_start;
                    if c.loops != -1 {
                        c.loops -= 1;
                    }
                } else {
                    c.frame = c.last_frame;
                    if c.fade_left > 0.0 {
                        c.fade_left -= 1.0;
                        c.alpha = if c.fade_len != 0.0 { c.fade_left / c.fade_len } else { 0.0 };
                        if c.fade_left <= 0.0 {
                            c.alpha = 0.0;
                        }
                    }
                    if c.fade_left <= 0.0 {
                        c.fin = true;
                    }
                }
            }
        }
        if self.pack.b(5) != 0 && !self.sonando() {
            self.empezar(false);
        }
    }

    /// EftAnimPart_Update.
    fn actualizar(&mut self, az: &mut Azar) {
        if self.delay <= 0.0 {
            self.avanzar(az);
            self.flags |= F_STARTED;
            if self.flags & F_TIMED != 0 {
                self.life -= 1.0;
                if self.life <= 0.0 {
                    self.flags |= F_ENDING;
                }
            }
            if !self.sonando() {
                self.flags &= !F_STARTED;
                self.flags |= F_ENDING;
            }
        } else {
            self.delay -= 1.0;
        }
        if self.flags & F_ENDING != 0 {
            if self.hold > 0.0 {
                self.hold -= 1.0;
            } else {
                let mut a = 0.0;
                if self.fade_time > 0.0 {
                    a = self.fade / self.fade_time;
                    self.fade -= 1.0;
                }
                if self.fade <= 0.0 {
                    self.flags |= F_DEAD;
                    self.flags &= !F_VALID;
                    a = 0.0;
                }
                self.color = [1.0, 1.0, 1.0, a];
            }
        }
        if self.flags & F_DEAD != 0 {
            self.flags = 0;
        }
    }

    /// Las banderas de dibujo de EftAnimPart_Draw según el modo.
    fn banderas_dibujo(&self) -> u32 {
        match self.modo {
            1 | 3 => 5,
            6 if crate::ptcl::camara_tec() || crate::ptcl::a_la_vista(self.hoja) => 5,
            4 => 10,
            5 => 6,
            0 | 2 | 6 => 9,
            8 => 0x11,
            9 => 0x12,
            _ => 0,
        }
    }

    /// EftSprAnim_Draw + EftSprAnim_DrawLayerAt de la capa `l`; None si no se dibuja este paso.
    fn cuadro(&self, l: usize, ojo: V3) -> Option<Cuadro> {
        if l >= self.n {
            return None;
        }
        let pk = self.pack;
        let c = &self.capas[l];
        let o = c.def;
        let fl = pk.u32(o + 0x10);
        let df = self.banderas_dibujo();
        let mut billboard = fl & L_BILLBOARD != 0;
        let mut modo = if fl & L_SLOT_MODE != 0 { 1 } else { 0 }; // slot->flag es 1 desde la creación
        if df & D_BILLBOARD != 0 {
            billboard = true;
        }
        if df & D_ORIENTED != 0 {
            billboard = false;
        }
        if df & D_MODE1 != 0 {
            modo = 1;
        }
        if df & D_MODE0 != 0 {
            modo = 0;
        }
        if df & D_MODE2 != 0 {
            modo = 2;
        }
        let frame = c.frame as i32;
        let time = c.time as i32;
        // EftSprPack_FindKey / GetKeyT
        let kc = pk.b(o + 4) as usize;
        let key = (0..kc.saturating_sub(1)).find(|&i| {
            frame >= key_frame(&pk, c.keys + i * 0x40) && frame <= key_frame(&pk, c.keys + (i + 1) * 0x40)
        })?;
        let (k0, k1) = (c.keys + key * 0x40, c.keys + (key + 1) * 0x40);
        let f0 = key_frame(&pk, k0);
        let span = (key_frame(&pk, k1) - f0) as f32;
        let t = if span != 0.0 { (frame - f0) as f32 / span } else { 1.0 };
        let pos = lerp3(v3(&pk, k0), v3(&pk, k1), t);
        let mut rot = lerp3(v3(&pk, k0 + 0x10), v3(&pk, k1 + 0x10), t);
        let mut escala = lerp3(v3(&pk, k0 + 0x20), v3(&pk, k1 + 0x20), t);
        let mut color = [0.0f32; 4];
        for (j, x) in color.iter_mut().enumerate() {
            let (a, b) = (pk.b(k0 + 0x30 + j) as f32, pk.b(k1 + 0x30 + j) as f32);
            *x = (a + (b - a) * t) * self.color[j];
        }
        color[3] *= c.alpha;
        // EftSprAnim_Jitter
        if fl & (L_JIT_XY | L_JIT_X | L_JIT_Y) != 0 {
            let per = pk.i16(o + 0xA) as i32;
            let on = per > 0 && frame % per == 0;
            let (jx, jy) = (pk.i16(o + 0x1C) as i32, pk.i16(o + 0x1E) as i32);
            if fl & L_JIT_XY != 0 && jx > 0 && on {
                let d = (c.rand1 % jx) as f32 * 0.001;
                escala[0] += d;
                escala[1] += d;
            }
            if fl & L_JIT_X != 0 && jx > 0 && on {
                escala[0] += (c.rand1 % jx) as f32 * 0.001;
            }
            if fl & L_JIT_Y != 0 && jy > 0 && on {
                escala[1] += (c.rand2 % jy) as f32 * 0.001;
            }
        }
        if fl & L_SPIN != 0 {
            rot = c.rot;
        }
        // rejilla de fotogramas o parpadeo
        let mut uv = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
        let mut celda = 0usize;
        let (on, off, step) = (pk.b(o + 0xD) as i8 as i32, pk.b(o + 0xE) as i8 as i32, pk.b(o + 0xF) as i8 as i32);
        if fl & L_GRID != 0 {
            if on + off != 0 && (time >> 1) % (on + off) >= on {
                return None;
            }
            if let Some((cols, filas, du, dv)) = rejilla(pk.b(o + 0xC) as i8) {
                let n = (cols * filas) as i32;
                let cel = if fl & L_GRID_RAND != 0 {
                    c.rand1 % n
                } else if step != 0 {
                    (time >> 1) / step % n
                } else {
                    0
                };
                celda = cel.max(0) as usize;
                let (u0, v0) = ((celda % cols) as f32 * du, (celda / cols) as f32 * dv);
                uv = [[u0, v0], [u0 + du, v0], [u0, v0 + dv], [u0 + du, v0 + dv]];
            }
        } else if fl & L_BLINK != 0 && step > 0 {
            let on = on + c.rand1 % step;
            let off = off + c.rand2 % step;
            if on + off != 0 && (frame >> 1) % (on + off) >= on {
                return None;
            }
        }
        // marcos: orientado (EftSprAnim_BuildDirMtx · escala) y de cara a la cámara (vista inversa · escala)
        let s = self.escala;
        let (ox, oy, oz) = ejes_dir(self.dir);
        let (ex, ey, ez) = if billboard { ejes_vista(self.pos, ojo) } else { (ox, oy, oz) };
        let gira = |mut v: V3| -> V3 {
            let r = |g: f32| g * 3.14159265 / 180.0;
            let (sx, cx) = sc(r(rot[0]));
            v = [v[0], cx * v[1] - sx * v[2], sx * v[1] + cx * v[2]];
            let (sy, cy) = sc(r(rot[1]));
            v = [cy * v[0] + sy * v[2], v[1], -sy * v[0] + cy * v[2]];
            let (sz, cz) = sc(r(rot[2]));
            [cz * v[0] - sz * v[1], sz * v[0] + cz * v[1], v[2]]
        };
        let en = |e: (V3, V3, V3), v: V3| -> V3 {
            let (a, b, c) = e;
            [
                (a[0] * v[0] + b[0] * v[1] + c[0] * v[2]) * s,
                (a[1] * v[0] + b[1] * v[1] + c[1] * v[2]) * s,
                (a[2] * v[0] + b[2] * v[1] + c[2] * v[2]) * s,
            ]
        };
        let centro = sum(en((ox, oy, oz), pos), self.pos);
        let mut esq = [[0.0f32; 3]; 4];
        for (q, (x, y)) in esq.iter_mut().zip([(-5.0, -5.0), (5.0, -5.0), (-5.0, 5.0), (5.0, 5.0)]) {
            let v = gira([x * escala[0], y * escala[1], 0.0]);
            *q = sum(en((ex, ey, ez), v), centro);
        }
        Some(Cuadro { esq, uv, color, tex: pk.b(o) as usize, ot: pk.b(o + 2), modo, subdiv: fl & L_SUBDIV != 0, frame,
            escala, celda })
    }
}

fn sc(a: f32) -> (f32, f32) {
    unsafe { (psp::math::sinf(a), psp::math::cosf(a)) }
}

/// EftSprAnim_BuildDirMtx: derecha, arriba (y del juego hacia abajo) y adelante = dir. Sin longitud: identidad.
fn ejes_dir(dir: V3) -> (V3, V3, V3) {
    let l2 = dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2];
    if l2 <= 0.0 || !l2.is_finite() {
        return ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    }
    let mut up = [0.0, -1.0, 0.0];
    if dir == [0.0, -1.0, 0.0] {
        up = [0.0, 0.0, 1.0];
    }
    let fwd = norm(dir);
    let right = norm(cruz(up, fwd));
    let up = norm(cruz(right, fwd));
    (right, up, fwd)
}

/// La base de la vista de cara a la cámara (la de los sprites, efectos/partes/sprite.rs): x a la derecha de la
/// pantalla, y hacia abajo, z del ojo al objeto.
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
        Modulo { partes: [ANIMADO0; MAX_ANIMADOS], azar: Azar(0x2B7E_1516) }
    }

    /// Borra todo (cambio de personaje, salida del test).
    pub fn vaciar(&mut self) {
        for a in self.partes.iter_mut() {
            *a = ANIMADO0;
        }
    }

    /// Vacía solo lo que no es del conjunto `conj` (`hoja >> 16`): al cambiar de forma se recargan los archivos de la
    /// carga y de las técnicas, no el de la transformación (main.rs: cargar_carga / cargar_tecnicas).
    pub fn vaciar_salvo(&mut self, conj: usize) {
        for a in self.partes.iter_mut().filter(|a| a.flags != 0 && a.hoja >> 16 != conj) {
            *a = ANIMADO0;
        }
    }

    fn a(&mut self, h: usize) -> Option<&mut Animado> {
        self.partes.get_mut(h).filter(|a| a.vivo())
    }

    /// EftAnimPart_Create + EftAnimPart_Init + EftSprAnim_Create. None con las 32 ocupadas o el paquete mal.
    pub fn crear(&mut self, arg: &Arg) -> Option<usize> {
        let mut keys = [0usize; MAX_CAPAS];
        let n = enlazar(&arg.pack, &mut keys)?;
        let h = self.partes.iter().position(|a| a.flags == 0)?;
        let a = &mut self.partes[h];
        *a = ANIMADO0;
        a.pack = arg.pack;
        a.n = n;
        for l in 0..n {
            a.capas[l].def = capa_def(l);
            a.capas[l].keys = keys[l];
        }
        a.empezar(true);
        a.hoja = arg.hoja;
        a.modo = arg.modo;
        a.flags = F_VALID;
        if arg.life > 0.0 {
            a.life = arg.life * 30.0;
            a.flags |= F_TIMED;
        }
        a.pos = arg.pos;
        a.dir = arg.dir;
        a.escala = arg.size;
        Some(h)
    }

    pub fn vivo(&self, h: usize) -> bool {
        self.partes.get(h).map(|a| a.vivo()).unwrap_or(false)
    }
    /// Se dibuja este paso (EFT_ANIMPART_STARTED).
    pub fn visible(&self, h: usize) -> bool {
        self.partes.get(h).map(|a| a.vivo() && a.flags & F_STARTED != 0).unwrap_or(false)
    }
    /// Partes vivas (OSD).
    #[allow(dead_code)]
    pub fn vivos(&self) -> usize {
        self.partes.iter().filter(|a| a.vivo()).count()
    }
    #[allow(dead_code)]
    pub fn pos(&self, h: usize) -> V3 {
        self.partes.get(h).map(|a| a.pos).unwrap_or([0.0; 3])
    }
    /// Número de capas del paquete.
    pub fn capas(&self, h: usize) -> usize {
        self.partes.get(h).map(|a| a.n).unwrap_or(0)
    }
    /// La capa `l` lista para dibujar (None: no se dibuja este paso). `ojo` en coordenadas del juego.
    pub fn cuadro(&self, h: usize, l: usize, ojo: V3) -> Option<Cuadro> {
        self.partes.get(h).filter(|a| a.vivo() && a.flags & F_STARTED != 0)?.cuadro(l, ojo)
    }
    /// EftAnimPart_SetDelay / SetHold / SetFade (EftSetDef.unk5 / unk6 / unk7, en pasos).
    pub fn retrasos(&mut self, h: usize, delay: f32, hold: f32, fade: f32) {
        if let Some(a) = self.a(h) {
            a.delay = delay;
            a.hold = hold;
            a.fade = fade;
            a.fade_time = fade;
        }
    }
    /// EftAnimPart_SetHold.
    pub fn poner_hold(&mut self, h: usize, v: f32) {
        if let Some(a) = self.a(h) {
            a.hold = v;
        }
    }
    pub fn poner_pos(&mut self, h: usize, p: V3) {
        if let Some(a) = self.a(h) {
            a.pos = p;
        }
    }
    pub fn poner_tamano(&mut self, h: usize, s: f32) {
        if let Some(a) = self.a(h) {
            a.escala = s;
        }
    }
    pub fn poner_dir(&mut self, h: usize, d: V3) {
        if let Some(a) = self.a(h) {
            a.dir = d;
        }
    }
    /// EftAnimPart_Stop: aguanta, funde y muere.
    pub fn parar(&mut self, h: usize) {
        if let Some(a) = self.a(h) {
            a.flags |= F_ENDING;
        }
    }
    /// EftAnimPart_Kill: muere en su siguiente actualización.
    pub fn matar(&mut self, h: usize) {
        if let Some(a) = self.a(h) {
            a.flags |= F_DEAD;
        }
    }

    /// Un paso de 1/30 s de todas las partes (EftAnimPart_Update).
    pub fn paso(&mut self) {
        let az = &mut self.azar;
        for a in self.partes.iter_mut() {
            if a.flags != 0 {
                a.actualizar(az);
            }
        }
    }
}

#[cfg(target_os = "psp")]
#[path = "../dibujo/animado.rs"]
mod dibujo;
