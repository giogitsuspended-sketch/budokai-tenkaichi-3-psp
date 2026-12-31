//! Estela del orbe: la bola del color del aura que un luchador lleva entre las manos en las técnicas de golpes (módulo
//! EftOrbTail, src/battle/eft_ab.c; tipos en include/battle/eft_ab.h). Una cadena de nodos sigue al punto medio de los
//! nodos 10 y 14 y por ella corren cuadros de cara a la cámara; al salir, tres emisores de partículas (graficos/ptcl.rs).
//! La crea y la mueve EftShotTech_UpdateAuraBall (efectos/rush.rs) entre los eventos 0x100 y 0x200 del luchador.
//!
//! Datos: `assets/orbe_eft.bin` (Scripts/extraccion/export_psp_orbe.py): BT3C con la numeración del archivo común 3.
//! Coordenadas del juego (y hacia abajo), 30 pasos por segundo. El dibujo está en efectos/dibujo/orbe.rs.
//!
//! Diferencias: una estela por luchador con su propia reserva (96 nodos y 64 cuadros, en lugar de 128 y 200 para todos);
//! generador aleatorio propio; EftOrbTail_End no se porta (en el juego nadie la llama).

use crate::emisor::{Archivo, Partes};
use crate::ptcl::{esc, norm, punto, res, sum, Arg, Azar, Blk, V3};

const NODOS: usize = 96;
const CUADROS: usize = 64;
pub const ENT_TEX: usize = 0x259;
const ENT_COLOR: usize = 0x25A;
const ENT_PRM: usize = 0x25B;
const HOJAS: [usize; 3] = [0x25C, 0x25E, 0x25E];
const DEFS: [usize; 3] = [0x25D, 0x25F, 0x260];
const ENT_COLORES: usize = 0x261;

// EftOrbTailParam (los tres primeros son [f32; 3]; la amplitud va detrás)
mod d {
    pub const SPEED: usize = 0x00;
    pub const SIZE: usize = 0x18;
    pub const TURN: usize = 0x30;
    pub const LIFE: usize = 0x34;
    pub const HEAD: usize = 0x3C;
    pub const FADE_IN: usize = 0x40;
    pub const FADE_OUT: usize = 0x48;
    pub const TAIL_FADE: usize = 0x50;
    pub const NODE_LEN: usize = 0x54;
    pub const STIFF: usize = 0x58;
    pub const BURST_SIZE: usize = 0x5C;
    pub const BURST_LIFE: usize = 0x68;
    pub const NODES: usize = 0x74;
    pub const PERIOD: usize = 0x76;
    pub const COUNT: usize = 0x77;
}

const C_USADO: u8 = 1;
const C_APAGA: u8 = 2;
const C_MUERE: u8 = 8;
pub(crate) const C_SE_VE: u8 = 0x10;

#[derive(Clone, Copy)]
struct Nodo {
    pos: V3,
    /// La z de su matriz: hacia el nodo siguiente.
    eje: V3,
    largo: f32,
}
const NODO0: Nodo = Nodo { pos: [0.0; 3], eje: [0.0, 0.0, 1.0], largo: 0.0 };

/// EftOrbTailStreak.
#[derive(Clone, Copy)]
pub struct Cuadro {
    pub pos: V3,
    /// Alfa del paso (0x80 = opaco).
    pub a: f32,
    pub tam: f32,
    pub giro: f32,
    pub flags: u8,
    nodo: u8,
    z: f32,
    vel: f32,
    alfa: f32,
    pasos: [[f32; 2]; 3], // velocidad, tamaño y alfa: antes y después del giro
    edad: f32,
    vida: f32,
    dist: f32,
    entra: [f32; 2],
    sale: [f32; 2],
}
const CUADRO0: Cuadro = Cuadro { pos: [0.0; 3], a: 0.0, tam: 0.0, giro: 0.0, flags: 0, nodo: 0, z: 0.0, vel: 0.0, alfa: 0.0,
    pasos: [[0.0; 2]; 3], edad: 0.0, vida: 1.0, dist: 0.0, entra: [0.0; 2], sale: [0.0; 2] };

/// EftOrbTail de un luchador.
pub struct Orbe {
    pub vivo: bool,
    /// Grupo de color (EftOrbTail_Init: el tipo de aura, con el 7 como 1 y el 8, el 9 y el 10 como 2).
    pub grupo: usize,
    puesto: bool,
    estalla: bool,
    pos: V3,
    antes: V3,
    escala: f32,
    crecido: [f32; 2],
    crece: f32,
    cadena: f32,
    paso: u32,
    max: usize,
    nodos: [Nodo; NODOS],
    n: usize,
    cuadros: [Cuadro; CUADROS],
    m: usize,
    emisores: [Option<usize>; 3],
}

const ORBE0: Orbe = Orbe { vivo: false, grupo: 0, puesto: false, estalla: false, pos: [0.0; 3], antes: [0.0; 3], escala: 1.0,
    crecido: [0.0; 2], crece: 0.0, cadena: 0.0, paso: 0, max: 0, nodos: [NODO0; NODOS], n: 0, cuadros: [CUADRO0; CUADROS], m: 0,
    emisores: [None; 3] };

pub struct Orbes {
    pub arch: Option<Archivo>,
    pub de: [Orbe; 2],
    /// BtlCharApi_GetAuraType de cada luchador: lo pone el bucle principal.
    pub tipo: [i32; 2],
    /// El conjunto de las hojas de cada lado (ver `hoja_efecto` de main.rs).
    conj: [usize; 2],
    azar: Azar,
}

fn largo(v: V3) -> f32 {
    crate::sqrt(punto(v, v))
}

impl Orbes {
    pub const fn nuevo() -> Orbes {
        Orbes { arch: None, de: [ORBE0; 2], tipo: [0; 2], conj: [0; 2], azar: Azar(0x51C7) }
    }

    /// EftOrbTailMgr_Init; `conj`: los conjuntos de los dos lados. Falso si faltan datos.
    pub fn cargar(&mut self, arch: Option<Archivo>, conj: [u8; 2]) -> bool {
        self.vaciar();
        self.conj = conj.map(|c| c as usize);
        self.arch = arch.filter(|a| {
            let hay = |i: usize, n: usize| a.entrada(i).is_some_and(|(b, _)| b.len() >= n);
            hay(ENT_PRM, 0x7C) && hay(ENT_COLOR, 0x7C) && DEFS.iter().all(|&i| hay(i, 0x2C0))
                && (0..7).all(|k| hay(ENT_COLORES + k, 0x100)) && a.hoja(ENT_TEX).is_some()
        });
        self.arch.is_some()
    }

    /// Sin estelas (los emisores se van con las partes).
    pub fn vaciar(&mut self) {
        for o in self.de.iter_mut() {
            (o.vivo, o.n, o.m, o.emisores) = (false, 0, 0, [None; 3]);
        }
    }

    fn blk(&self, i: usize) -> Option<Blk> {
        self.arch?.entrada(i).map(|(b, _)| Blk(b))
    }

    /// Color del grupo `g` (r, g, b, a en 0..255).
    pub fn color(&self, g: usize) -> [f32; 4] {
        self.blk(ENT_COLOR).map(|c| core::array::from_fn(|k| c.f(g * 16 + k * 4))).unwrap_or([128.0; 4])
    }

    /// EftOrbTail_Create + EftOrbTail_Burst. `escala`: altura / 19.35.
    pub fn empezar(&mut self, lado: usize, escala: f32) -> bool {
        let Some(q) = self.blk(ENT_PRM) else { return false };
        let n = q.b(d::NODES) as f32 + self.azar.f() * q.b(d::NODES + 1) as f32;
        let o = &mut self.de[lado];
        (o.n, o.m, o.emisores) = (0, 0, [None; 3]);
        o.grupo = match self.tipo[lado] {
            7 => 1,
            8..=10 => 2,
            t => t.clamp(0, 6) as usize,
        };
        o.escala = escala;
        o.max = ((n as u32 as f32 * escala) as usize).min(NODOS);
        let v = |k: usize| q.f(d::SPEED + k * 4) + q.f(d::SPEED + 12 + k * 4);
        o.crecido = [0.0, (v(0) + v(1) + v(2)) * 0.5];
        (o.crece, o.cadena, o.paso) = (0.0, 0.0, 0);
        (o.vivo, o.puesto, o.estalla) = (true, false, true);
        true
    }

    /// EftOrbTail_Burst + EftOrbTail_Kill: se va en el acto y sus emisores dejan de soltar.
    pub fn matar(&mut self, lado: usize, p: &mut Partes) {
        let o = &mut self.de[lado];
        if o.vivo {
            for e in o.emisores.iter_mut().filter_map(|e| e.take()) {
                p.ptcl.parar(e);
            }
            (o.vivo, o.n, o.m) = (false, 0, 0);
        }
    }

    /// EftOrbTail_SetPos y EftOrbTail_Update, en la secuencia de un rush. `eje`: los nodos 0x2E y 3 del luchador.
    pub fn paso(&mut self, lado: usize, pos: V3, eje: [V3; 2], p: &mut Partes) {
        let (Some(q), Some(col)) = (self.blk(ENT_PRM), self.blk(ENT_COLOR)) else { return };
        let conj = self.conj[lado];
        let datos: [Option<Blk>; 3] = DEFS.map(|i| self.blk(i));
        let colores = self.blk(ENT_COLORES + self.de[lado].grupo);
        let (o, az) = (&mut self.de[lado], &mut self.azar);
        if !o.vivo {
            return;
        }
        o.antes = if o.puesto { o.pos } else { sum(pos, norm(res(eje[1], eje[0]))) };
        (o.pos, o.puesto) = (pos, true);
        let dir = res(o.pos, o.antes);
        let largo_max = q.f(d::NODE_LEN) * o.max as f32;
        if o.crecido[0] <= largo_max {
            o.crece = (o.crecido[0] / largo_max.max(1e-6)).clamp(0.0, 1.0);
            o.crecido[0] += o.crecido[1];
        }
        let mueve = largo(dir) > 0.0;
        let dir = norm(dir);
        let e = o.escala;
        let cabeza = sum(o.pos, esc(dir, q.f(d::HEAD) * e));
        if mueve {
            // EftOrbTail_AddNode: la cadena entera de una vez, recta detrás del orbe
            while o.n < o.max {
                let p = if o.n > 0 { sum(o.nodos[o.n - 1].pos, esc(dir, -q.f(d::NODE_LEN) * e)) } else { cabeza };
                o.nodos[o.n] = Nodo { pos: p, ..NODO0 };
                o.n += 1;
            }
            if o.n > 1 && o.paso % (q.b(d::PERIOD) as u32).max(1) == 0 {
                for _ in 0..q.b(d::COUNT) {
                    if o.m < CUADROS {
                        o.cuadros[o.m] = nuevo(&q, &col, e, az);
                        o.m += 1;
                    }
                }
            }
        }
        if core::mem::take(&mut o.estalla) {
            // EftOrbTail_StartBurst
            if let Some(cb) = colores {
                for i in 0..3 {
                    let Some(def) = datos[i] else { continue };
                    o.emisores[i] = p.ptcl.crear(&Arg { pos: cabeza, dir, tex_idx: 0, life: q.f(d::BURST_LIFE + i * 4) * e,
                        size: q.f(d::BURST_SIZE + i * 4) * e, hoja: conj << 16 | HOJAS[i], def, def2: cb });
                }
            }
        }
        for e in o.emisores.iter_mut() {
            // EftOrbTail_PollBurst: el que ya acabó deja su sitio a otro emisor
            if e.is_some_and(|h| !p.ptcl.vivo(h)) {
                *e = None;
            }
        }
        o.mover_nodos(&q, cabeza);
        o.mover_cuadros(&q, &col, mueve);
        o.paso += 1;
    }
}

/// EftOrbTail_InitStreak.
fn nuevo(q: &Blk, col: &Blk, e: f32, az: &mut Azar) -> Cuadro {
    let mut s = CUADRO0;
    s.flags = C_USADO;
    let mut r = |o: usize, amplitud: usize| q.f(o) + q.f(o + amplitud) * az.f();
    s.vida = (r(d::LIFE, 4) * 30.0 * e).max(1.0);
    let giro = q.f(d::TURN);
    let rampas = |k: [f32; 3], giro: f32| [(k[1] - k[0]) / (s.vida * giro).max(1e-3), (k[2] - k[1]) / (s.vida * (1.0 - giro)).max(1e-3)];
    let v: [f32; 3] = core::array::from_fn(|k| r(d::SPEED + k * 4, 12) * e);
    let t: [f32; 3] = core::array::from_fn(|k| r(d::SIZE + k * 4, 12) * e);
    let (a, c) = (col.f(0x70), col.f(0x74));
    let pasos = [rampas(v, giro), rampas(t, giro), rampas([a, (a + c) * 0.5, c], col.f(0x78))];
    (s.vel, s.tam, s.alfa) = (v[0], t[0], a);
    s.pasos = pasos;
    s.entra = [0.0, r(d::FADE_IN, 4) * 30.0 * e];
    let sale = r(d::FADE_OUT, 4) * 30.0 * e;
    s.sale = [sale, sale];
    s.giro = (az.f() * 2.0 - 1.0) * core::f32::consts::PI;
    s
}

impl Orbe {
    /// EftOrbTail_UpdateNodes.
    fn mover_nodos(&mut self, q: &Blk, cabeza: V3) {
        let n = self.n;
        if n == 0 {
            return;
        }
        let (tramo, dureza) = (q.f(d::NODE_LEN) * self.escala, q.f(d::STIFF) * self.escala);
        self.nodos[0].pos = cabeza;
        for i in 0..n - 1 {
            let (a, b) = (self.nodos[i].pos, self.nodos[i + 1].pos);
            let v = res(b, a);
            let l = largo(v);
            let t = if l > tramo { sum(a, esc(v, tramo / l)) } else { b };
            self.nodos[i + 1].pos = sum(t, esc(res(t, b), -dureza));
        }
        self.cadena = 0.0;
        for i in 0..n {
            let v = if i + 1 < n { res(self.nodos[i + 1].pos, self.nodos[i].pos) }
                else if i > 0 { res(self.nodos[i].pos, self.nodos[i - 1].pos) } else { [0.0; 3] };
            let l = largo(v);
            self.cadena += l;
            self.nodos[i].largo = l;
            if l > 0.0 {
                self.nodos[i].eje = esc(v, 1.0 / l);
            } else if i > 0 {
                self.nodos[i].eje = self.nodos[i - 1].eje;
            }
        }
    }

    /// EftOrbTail_UpdateStreaks.
    fn mover_cuadros(&mut self, q: &Blk, col: &Blk, mueve: bool) {
        let (giro, giro_a) = (q.f(d::TURN), col.f(0x78));
        let base = col.f(self.grupo * 16 + 12);
        let cola = self.cadena * q.f(d::TAIL_FADE) * self.crece;
        let (nodos, n) = (&self.nodos, self.n);
        for s in self.cuadros[..self.m].iter_mut() {
            let t = s.edad / s.vida;
            s.edad += 1.0;
            let k = (t >= giro) as usize;
            s.tam += s.pasos[1][k];
            s.vel += s.pasos[0][k];
            s.alfa += s.pasos[2][(t >= giro_a) as usize];
            s.z += s.vel;
            let mut i = s.nodo as usize;
            if nodos[i].largo <= s.z && i + 1 < n {
                let mut resto = s.z - nodos[i].largo;
                if nodos[i + 1].largo <= resto {
                    loop {
                        i += 1;
                        s.dist += nodos[i].largo;
                        if i + 2 == n {
                            s.flags |= C_APAGA;
                        }
                        if nodos[i].largo > resto {
                            break;
                        }
                        resto -= nodos[i].largo;
                        if i + 1 >= n {
                            break;
                        }
                    }
                } else {
                    i += 1;
                    s.dist += nodos[i].largo;
                }
                s.dist += resto;
                (s.z, s.nodo) = (resto, i as u8);
            }
            s.pos = sum(nodos[i].pos, esc(nodos[i].eje, s.z));
            let f_cola = if cola > 0.0 { 1.0 - (s.dist / cola).clamp(0.0, 1.0) } else { 0.0 };
            if !mueve || i + 2 >= n {
                s.flags |= C_APAGA;
            }
            let razon = |v: [f32; 2], si_no: f32| if v[1] > 0.0 { (v[0] / v[1]).clamp(0.0, 1.0) } else { si_no };
            let f_entra = razon(s.entra, 1.0);
            let mut f_sale = 1.0;
            if s.flags & C_APAGA != 0 {
                f_sale = razon(s.sale, 0.0);
                s.sale[0] -= (s.sale[0] > 0.0) as u8 as f32;
            } else if s.entra[0] < s.entra[1] {
                s.entra[0] += 1.0;
            }
            s.a = base * s.alfa * (1.0 - t) * f_entra * f_sale * f_cola;
            if s.a <= 0.0 || s.tam <= 0.0 {
                s.flags &= !C_SE_VE;
                if f_entra > 0.0 {
                    s.flags |= C_APAGA;
                }
            } else {
                s.flags |= C_SE_VE;
            }
            if s.flags & (C_APAGA | C_SE_VE) == C_APAGA || s.edad >= s.vida {
                s.flags |= C_MUERE;
            }
        }
        // los que siguen, en su orden
        let mut m = 0;
        for i in 0..self.m {
            if self.cuadros[i].flags & C_MUERE == 0 {
                self.cuadros[m] = self.cuadros[i];
                m += 1;
            }
        }
        self.m = m;
        // un hueco mayor que un cuadro y medio corta la estela: lo que queda detrás se apaga
        let mut hueco = false;
        for i in (0..m).rev() {
            if self.cuadros[i].flags & C_APAGA == 0 {
                hueco |= i > 0 && largo(res(self.cuadros[i].pos, self.cuadros[i - 1].pos)) > self.cuadros[i].tam * 1.5;
                if hueco {
                    self.cuadros[i].flags |= C_APAGA;
                }
            }
        }
    }

    /// Los cuadros que se ven, para el dibujo.
    pub fn visibles(&self) -> impl Iterator<Item = &Cuadro> {
        self.cuadros[..if self.vivo { self.m } else { 0 }].iter().filter(|s| s.flags & C_SE_VE != 0)
    }
}

/// gEftOrbTail: la de cada luchador.
pub static mut ORBES: Orbes = Orbes::nuevo();

#[cfg(target_os = "psp")]
#[path = "../dibujo/orbe.rs"]
mod dibujo;
