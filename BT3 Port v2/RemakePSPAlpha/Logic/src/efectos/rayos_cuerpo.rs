//! Rayos del cuerpo (EftBolt, battle/eft_n.c y eft_o.c): los relámpagos que recorren al Super Saiyan 2 y a las demás
//! formas cuyo parámetro +0x00 tiene el bit 4 u 8. Hasta 10 rayos en zigzag entre dos nodos del modelo y 20 destellos en
//! su arranque, por luchador. EftBolt_Shape y EftBolt_Draw, que la descompilación deja sin cuadrar, están comprobadas con
//! el ensamblador (0x165858 y 0x166340).
//!
//! Se simula en coordenadas del juego, 30 pasos por segundo. Datos: assets/rayos_cuerpo.bin (export_psp_rayos_cuerpo.py).
//! Diferencias: generador aleatorio propio, y cada rayo tiene sus 10 nudos en vez de una reserva de 100 por luchador (el
//! juego no puede quedarse sin ellos: 10 rayos de 10). El dibujo está en efectos/dibujo/rayos_cuerpo.rs.

use crate::ptcl::{Azar, Blk, IDENT, V3, aplicar, asin, cruz, envolver, esc, norm, punto, res, rot_x, rot_y, rot_z, sum};

const PI: f32 = core::f32::consts::PI;
pub const RAYOS: usize = 10;
pub const NUDOS: usize = 10;
pub const DESTELLOS: usize = 20;
/// Color de los rayos y de los destellos de tipo 0 (0x80 = 1).
pub const COLOR: [u32; 3] = [50, 30, 150];
const ALFA: f32 = 150.0 / 255.0;

/// ¿Tiene rayos la forma? (EftAura_UpdateLightning, parámetro +0x00).
pub fn con_rayos(flags0: u32) -> bool {
    flags0 & 0xC != 0
}

/// EftBoltSeg.
#[derive(Clone, Copy, Default)]
pub struct Nudo {
    flags: u32,
    pub ancho: [f32; 2],
    pub pos: V3,
    pub alfa: f32,
}

impl Nudo {
    pub fn visible(&self) -> bool {
        self.flags & 2 != 0
    }
}

/// EftBolt.
#[derive(Clone, Copy)]
pub struct Rayo {
    flags: u32,
    /// Fila de la tabla de pares de nodos.
    tipo: usize,
    nodos: [i32; 2],
    avance: f32,
    vida: f32,
    vistos: i32,
    pub n: usize,
    pub nudos: [Nudo; NUDOS],
    pos: V3,
    inicio: V3,
    dir: V3,
    normal: V3,
}

impl Rayo {
    pub fn vivo(&self) -> bool {
        self.flags & 1 != 0
    }
    /// Punto del que cuelgan los nudos.
    pub fn origen(&self) -> V3 {
        sum(self.pos, self.inicio)
    }
}

/// EftBoltFlash.
#[derive(Clone, Copy)]
pub struct Destello {
    vivo: bool,
    nodos: [i32; 2],
    avance: f32,
    vel: V3,
    vida: f32,
    cuadro: u32,
    dt: f32,
    da: f32,
    pub tam: f32,
    pub rot: f32,
    pub alfa: f32,
    pub pos: V3,
    pub uv: [f32; 2],
}

impl Destello {
    pub fn vivo(&self) -> bool {
        self.vivo
    }
}

const N0: Nudo = Nudo { flags: 0, ancho: [0.0; 2], pos: [0.0; 3], alfa: 0.0 };
const R0: Rayo = Rayo { flags: 0, tipo: 0, nodos: [0; 2], avance: 0.0, vida: 0.0, vistos: 0, n: 0, nudos: [N0; NUDOS],
    pos: [0.0; 3], inicio: [0.0; 3], dir: [0.0; 3], normal: [0.0; 3] };
const D0: Destello = Destello { vivo: false, nodos: [0; 2], avance: 0.0, vel: [0.0; 3], vida: 0.0, cuadro: 0, dt: 0.0,
    da: 0.0, tam: 0.0, rot: 0.0, alfa: 0.0, pos: [0.0; 3], uv: [0.0; 2] };

/// Lo que se lee del luchador en cada paso.
pub struct Ctx<'a> {
    /// BtlCharApi_GetNodePos.
    pub nodo: &'a dyn Fn(i32) -> Option<V3>,
    /// La forma tiene rayos (`con_rayos`).
    pub activo: bool,
    /// BtlCharApi_GetHeight.
    pub altura: f32,
    /// EftAura_IsVisible y EftAura_IsBurstRising.
    pub aura: bool,
    pub rafaga: bool,
    /// EftGlow_IsActive: el resplandor del movimiento rápido.
    pub resplandor: bool,
    /// Flag 8 del parámetro: aparecen más a menudo.
    pub mas: bool,
}

/// EftBoltWork de un luchador.
pub struct Cuerpo {
    pub rayos: [Rayo; RAYOS],
    pub destellos: [Destello; DESTELLOS],
    lado: usize,
    vivos: i32,
    turno: usize,
    orden: [usize; 4],
    ang: [f32; 2],
    escala: f32,
}

impl Cuerpo {
    pub const fn nuevo() -> Cuerpo {
        Cuerpo { rayos: [R0; RAYOS], destellos: [D0; DESTELLOS], lado: 0, vivos: 0, turno: 0, orden: [0; 4],
            ang: [0.0; 2], escala: 1.0 }
    }
    pub fn vaciar(&mut self) {
        *self = Cuerpo::nuevo();
    }
    pub fn hay(&self) -> bool {
        self.rayos.iter().any(|r| r.vivo()) || self.destellos.iter().any(|d| d.vivo)
    }

    /// EftBoltTask_Update: un paso de 30 Hz. `pares`: la tabla EftBoltPair.
    #[inline(never)]
    pub fn paso(&mut self, pares: Blk, c: &Ctx, az: &mut Azar) {
        if c.activo {
            self.escala = c.altura / 19.35;
            self.aparecer(pares, c, az);
        }
        self.mover(c, az);
        self.mover_destellos(c);
    }

    /// EftBolt_Spawn.
    fn aparecer(&mut self, pares: Blk, c: &Ctx, az: &mut Azar) {
        let ninguno = self.vivos <= 0;
        let mut salen = if c.aura {
            c.rafaga || ninguno || az.u() % 12 == 0
        } else if c.resplandor {
            ninguno || az.u() % 6 == 0
        } else {
            ninguno || az.u() % 18 == 0
        };
        if c.mas && az.u() % 20 == 0 {
            salen = true;
        }
        if !salen {
            return;
        }
        let mut lado = self.lado;
        self.lado ^= 1;
        if self.turno == 0 {
            // una permutación al azar de 0..3
            let mut quedan = [0usize, 1, 2, 3];
            for k in 0..4 {
                let n = az.u() as usize % (4 - k);
                self.orden[k] = quedan[n];
                quedan.copy_within(n + 1..4, n);
            }
        }
        let tipos = [self.orden[self.turno], if lado != 0 { 5 } else { 4 }, if lado != 0 { 6 } else { 7 }];
        for tipo in tipos {
            let Some(i) = self.rayos.iter().position(|r| r.flags == 0) else { break };
            let s = if lado == 0 { -1.0 } else { 1.0 };
            let da = s * (az.f() * 0.35 + 0.05) * PI;
            let giro = s * (az.f() * 36.0 + 90.0) / 180.0 * PI;
            let o = tipo * 0x14;
            let nodos = [pares.u32(o) as i32, pares.u32(o + 4) as i32];
            let avance = pares.f(o + 0xC) + pares.f(o + 0x10) * az.f();
            let gordo = if c.resplandor { 1.4 } else { 1.0 };
            let largo = pares.f(o + 8) * gordo * self.escala;
            let az_z = if tipo < 4 { az.f() * 0.3 - 0.9 } else { az.f() * 0.1 - 0.6 };
            let mut ang = envolver(self.ang[lado] + da);
            let dir_a = aplicar(&rot_z(&IDENT, ang), norm([0.0, 1.0, az_z]));
            let bz = if tipo < 4 { 0.4 - az.f() * 0.25 } else { 0.5 - az.f() * 0.2 };
            ang = envolver(ang + giro);
            let dir_b = aplicar(&rot_z(&IDENT, ang), norm([0.0, 1.0, bz]));
            // del eje z al del par de nodos
            let (Some(pa), Some(pb)) = ((c.nodo)(nodos[0]), (c.nodo)(nodos[1])) else { break };
            let d = norm(res(pa, pb));
            let m = rot_y(&rot_x(&IDENT, asin(d[1])), envolver(crate::batalla::atan2(d[0], d[2]) + PI));
            let (dir_a, dir_b) = (norm(aplicar(&m, dir_a)), norm(aplicar(&m, dir_b)));
            self.rayos[i] = empezar(tipo, nodos, [pa, pb], [dir_a, dir_b], largo, avance, self.escala, az);
            self.vivos += 1;
            // EftBolt_AddFlash, tipo 0
            let tam = (az.f() * 0.25 + 0.7) * 0.42 * self.escala * gordo;
            if let Some(f) = self.destellos.iter_mut().find(|f| !f.vivo) {
                *f = Destello { vivo: true, nodos, avance, vel: esc(dir_a, largo * 0.8), vida: 6.0, tam,
                    dt: -(tam * 0.2) / 6.0, alfa: ALFA, da: -ALFA / 7.0, cuadro: az.u() % 4,
                    rot: envolver(az.f() * 2.0 * PI), ..D0 };
            }
            self.ang[lado] = ang;
            lado ^= 1;
        }
        self.turno = (self.turno + 1) % 4;
    }

    /// EftBolt_UpdateAll.
    fn mover(&mut self, c: &Ctx, az: &mut Azar) {
        for r in self.rayos.iter_mut().filter(|r| r.flags & 1 != 0) {
            if r.flags & 4 != 0 {
                r.flags = 0;
                self.vivos -= 1;
                continue;
            }
            r.pos = entre(c, r.nodos, r.avance).unwrap_or(r.pos);
            if mover_nudos(r, self.escala, az) {
                r.flags |= 4;
            }
            let n = r.n as i32;
            if r.flags & 2 == 0 && r.vistos < n {
                r.vistos = n;
                r.flags |= 2;
            }
            if r.flags & 2 != 0 && r.vistos > 0 {
                r.vistos = (r.vistos - (az.u() % 2) as i32 - 2).max(0);
            }
            r.vida -= 1.0;
            if r.vida <= 0.0 {
                r.flags |= 4;
            }
        }
    }

    /// EftBolt_UpdateFlashes.
    fn mover_destellos(&mut self, c: &Ctx) {
        for f in self.destellos.iter_mut().filter(|f| f.vivo) {
            f.pos = sum(entre(c, f.nodos, f.avance).unwrap_or(f.pos), f.vel);
            f.alfa = (f.alfa + f.da).max(0.0);
            f.tam += f.dt;
            f.uv = [(f.cuadro % 2) as f32 * 0.5, (f.cuadro / 2) as f32 * 0.5];
            f.cuadro = (f.cuadro + 1) % 4;
            f.vida -= 1.0;
            f.vivo = f.vida >= 0.0;
        }
    }
}

/// Punto a `k` del camino entre dos nodos.
fn entre(c: &Ctx, nodos: [i32; 2], k: f32) -> Option<V3> {
    let (a, b) = ((c.nodo)(nodos[0])?, (c.nodo)(nodos[1])?);
    Some(sum(a, esc(res(b, a), k)))
}

/// EftBolt_Start.
#[allow(clippy::too_many_arguments)]
fn empezar(tipo: usize, nodos: [i32; 2], p: [V3; 2], dir: [V3; 2], largo: f32, avance: f32, escala: f32, az: &mut Azar) -> Rayo {
    let mut r = Rayo { flags: 1, tipo, nodos, avance, vida: 30.0, pos: p[0], ..R0 };
    // peculiaridad original: la z de los dos extremos es 1, no la de su dirección
    let ini = [dir[0][0] * largo, dir[0][1] * largo, 1.0];
    let fin = [dir[1][0] * largo, dir[1][1] * largo, 1.0];
    let base = sum(p[0], esc(res(p[1], p[0]), avance));
    let (p0, p1) = (sum(base, ini), sum(base, fin));
    let d = res(p1, p0);
    r.dir = norm(d);
    r.normal = norm(esc(sum(dir[0], dir[1]), 0.5));
    r.inicio = res(ini, esc(r.normal, escala * 0.6));
    r.n = ((crate::sqrt(punto(d, d)) / escala + 3.0) as usize).min(NUDOS);
    formar(&mut r, p0, p1, escala, az);
    r
}

/// EftBolt_Shape: un zigzag a los lados de la normal, que se abomba a lo largo de ella.
fn formar(r: &mut Rayo, p0: V3, mut p1: V3, escala: f32, az: &mut Azar) {
    let r1 = (az.f() + 1.0) * escala;
    let r2 = (az.f() + 1.0) * escala;
    let dir = norm(res(p1, p0));
    let lado = cruz(dir, r.normal);
    let alto = cruz(lado, dir);
    p1 = sum(p1, esc(alto, r1));
    let mut off = esc(alto, r2);
    let mut amp = escala;
    let (total, mut quedan) = (r.n, r.n as i32);
    let mut grueso = 1;
    for k in 0..total {
        if k == 0 {
            let t = (az.f() - az.f()) * 0.2 * escala;
            off = sum(off, esc(lado, t));
        } else {
            quedan = (quedan - 1).max(1);
            off = sum(off, esc(lado, (az.f() * 0.5 + 0.3) * amp));
            amp = -amp;
            let paso = esc(res(p1, sum(p0, off)), 1.0 / quedan as f32);
            // (quedan - 1) / total es una división entera en el juego: siempre 0
            off = sum(off, esc(paso, az.f() * 0.2 + 0.85));
        }
        r.nudos[k].pos = off;
        // también entera: solo cuenta en el primer nudo
        let t = if quedan as usize == total { 1.0 } else { 0.0 };
        off = sum(off, esc(lado, (az.f() * 0.5 + 0.3) * t * amp));
        off = sum(off, esc(alto, (az.f() * 0.4 + 0.1) * t * amp));
        off = sum(off, esc(alto, (az.f() * 0.4 + 0.6) * escala));
        let n = &mut r.nudos[k];
        (n.flags, n.alfa) = (1, 0.0);
        if k != 0 && k + 1 < total {
            grueso += 1;
            n.flags |= 0x20;
            let (a, b) = if grueso == 1 { (0.03, 0.05) } else { (0.05, 0.11) };
            n.ancho = [az.f() * a + b, az.f() * a + b];
            if grueso >= 3 {
                grueso = 0;
            }
        } else {
            n.ancho = [0.02; 2];
        }
        n.ancho = [n.ancho[0] * escala * 3.0, n.ancho[1] * escala * 3.0];
    }
}

/// EftBolt_Step: enseña los nudos, dos cuadros de fogonazo y luego se sueltan, se afinan y se apagan. true cuando se ha
/// apagado el último.
fn mover_nudos(r: &mut Rayo, escala: f32, az: &mut Azar) -> bool {
    let mut fin = false;
    for k in 0..r.n {
        let sig = (k + 1 < r.n).then(|| r.nudos[k + 1].pos);
        let n = &mut r.nudos[k];
        if r.flags & 2 != 0 {
            n.flags |= 2;
            if n.flags & 0x10 == 0 && r.n as i32 - r.vistos >= k as i32 {
                n.flags |= 0x10;
            }
        } else if r.vistos >= k as i32 {
            n.flags |= 2;
        }
        if n.flags & 8 == 0 {
            if n.flags & 2 != 0 {
                let (primero, segundo) = if r.tipo < 4 { (5.5, 0.3) } else { (2.75, 0.61) };
                let (alfa, k, f) = if n.flags & 4 == 0 { (ALFA * 0.35, primero, 4) } else { (ALFA, segundo, 8) };
                n.alfa = alfa;
                if n.flags & 0x20 != 0 {
                    n.ancho = [n.ancho[0] * k, n.ancho[1] * k];
                }
                n.flags |= f;
            }
        } else if n.flags & 0x10 != 0 {
            n.ancho = [n.ancho[0] * 0.8, n.ancho[1] * 0.8];
            let d = match sig {
                Some(s) => res(s, n.pos),
                None => {
                    let a = esc(r.dir, az.f() * 0.45);
                    let t = az.f() * 0.35 - az.f() * 0.35 - 0.3;
                    esc(norm(sum(a, esc(r.normal, t))), escala * 1.1)
                }
            };
            n.pos = sum(n.pos, d);
            n.alfa -= ALFA * 0.25;
            if n.alfa <= ALFA * 0.1 {
                n.alfa = ALFA * 0.1;
                fin |= k + 1 >= r.n;
            }
        }
    }
    fin
}

#[cfg(target_os = "psp")]
#[path = "dibujo/rayos_cuerpo.rs"]
mod dibujo;
