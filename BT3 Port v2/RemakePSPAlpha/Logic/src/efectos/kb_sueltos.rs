//! Los ki blasts que no son una bola de emisores (BtlFx_FireKiBlast, src/battle/btl_char_fx.c:1480): el objeto lanzado
//! (tipo 2: EftKiObj, eft_r.c y eft_s.c), las bombas (tipo 3: EftKiBomb, eft_r.c, dos por disparo) y los discos (tipo 4:
//! el que crece en la mano mientras se carga; tipo 5: el que sale del nodo; EftDisc, eft_o_c.c y eft_p.c).
//!
//! Los llevan kiblast.rs (que les pasa los disparos y lo que devuelve la pasada de golpes) y graficos/objetos_tec.rs (que
//! los dibuja: Scripts/extraccion/export_psp_clases.py saca el modelo del objeto y el de la bomba, p<pers>_k2.bin y _k3.bin,
//! y la textura de los trozos, p<pers>_k2t.bin; los discos son los de disco_eft.bin). Sin el modelo de un tipo, ese tipo
//! sale como antes, con los emisores de la lista 2.
//!
//! Orden de un paso, como en kiblast.rs: el PostUpdate de lo que devolvió la pasada de golpes y luego el Update.
//! Unidades del juego y pasos de 1/30 s. Lógica pura: la prueba el simulador.

use crate::clases::{guiar_disco, Dibujo, Que, RIVAL};
use crate::emisor::Ctx;
use crate::impacto::Peticion;
use crate::kiblast::{Lanzamiento, RegistroKb};
use crate::ptcl::{asin, envolver, esc, norm, punto, res, rot_x, rot_y, rot_z, sum, Azar, IDENT, M3, V3};

pub const OBJETO: u8 = 2;
pub const BOMBA: u8 = 3;
pub const DISCO_MANO: u8 = 4;
pub const DISCO_NODO: u8 = 5;

/// `Dibujo::ranura` de los modelos de los tipos 2 y 3 (las técnicas usan 2..4).
pub const RANURA: u8 = 10;

/// Como mucho 4 en vuelo (los huecos de la batalla) y los trozos de los que acaban de romperse.
const TOTAL: usize = 8;
pub const TROZOS: usize = 5;
const PI: f32 = core::f32::consts::PI;
const NO_MAS: u8 = 0xFF;

// EFT_KIBOMB_* / EFT_KIPROP_* / EFT_ODISC_*
const MOVIDO: u16 = 0x0001;
const VISIBLE: u16 = 0x0002;
const GOLPEA: u16 = 0x0004;
const DESVIADO: u16 = 0x0008;
const REPOSO: u16 = 0x0010;
const EXPLOTA: u16 = 0x0020;
const EXPLOTADA: u16 = 0x0040;
const ROTO: u16 = 0x0080;
const FIN: u16 = 0x0100;
const EN_MANO: u16 = 0x0200;
const VUELA: u16 = 0x0400;
/// El disco no se lanzó con la mano (tipo 1 del disco): vuela en cuanto acaba de crecer.
const SOLO: u16 = 0x0800;

/// Lo que devolvió la pasada de golpes (EftRTask.hit y pos).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Resultado {
    /// EFT_TASK_HIT_CHAR o GUARDED.
    Luchador,
    /// EFT_TASK_HIT_STAGE con la normal del triángulo.
    Escenario(V3),
    /// EFT_TASK_OUT: se salía del escenario.
    Fuera,
    /// EFT_TASK_LOST_CLASH.
    Choque,
    /// EFT_TASK_DEFLECTED o REFLECTED (true) hacia esta dirección.
    Girado(V3, bool),
}

#[derive(Clone, Copy, Debug)]
pub struct Trozo {
    pub pos: V3,
    vel: V3,
    /// Semilado del cuadro en unidades del juego.
    pub lado: f32,
}
const TROZO0: Trozo = Trozo { pos: [0.0; 3], vel: [0.0; 3], lado: 0.0 };

#[derive(Clone, Copy)]
struct Suelto {
    vivo: bool,
    nuevo: bool,
    tipo: u8,
    nivel: u8,
    hueco: u8,
    serie: u16,
    flags: u16,
    ajeno: bool,
    pos: V3,
    prev: V3,
    /// Objeto y bomba: la velocidad. Disco: la dirección.
    vel: V3,
    speed: f32,
    turn: f32,
    gravedad: f32,
    radio: f32,
    escala: f32,
    frame: i32,
    vida: f32,
    vida0: f32,
    giro: f32,
    ang: f32,
    // bomba
    max_vida: i32,
    explosion: i32,
    botes: u8,
    // objeto roto
    t_trozos: i32,
    trozos: [Trozo; TROZOS],
    // disco
    paleta: u8,
    mano: bool,
    tam: f32,
    t: f32,
    crece: f32,
    crecido: f32,
    alfa: f32,
    edad: f32,
    apaga: f32,
    apaga_queda: f32,
    alabeo: f32,
    ladeo: f32,
    rot: f32,
    m: M3,
    res: Option<(V3, Resultado)>,
}
const S0: Suelto = Suelto { vivo: false, nuevo: false, tipo: 0, nivel: 0, hueco: NO_MAS, serie: 0, flags: 0, ajeno: false,
    pos: [0.0; 3], prev: [0.0; 3], vel: [0.0; 3], speed: 0.0, turn: 0.0, gravedad: 0.0, radio: 0.0, escala: 1.0, frame: 0,
    vida: 0.0, vida0: 0.0, giro: 0.0, ang: 0.0, max_vida: 0, explosion: 0, botes: 0, t_trozos: 0, trozos: [TROZO0; TROZOS],
    paleta: 0, mano: false, tam: 1.0, t: 0.0, crece: 0.0, crecido: 0.0, alfa: 0.0, edad: 0.0, apaga: 1.0, apaga_queda: 0.0,
    alabeo: 0.0, ladeo: 0.0, rot: 0.0, m: IDENT, res: None };

/// Lo que el paso deja para otros: explosiones (impacto.rs y su sonido) y polvo del suelo (EftGndDust_SpawnImpact).
#[derive(Clone, Copy)]
pub enum Aviso {
    /// EftImpact_SpawnBlast de la bomba y BtlCharApi_PlaySoundAt(0x1B o 0x11).
    Explosion(Peticion),
    /// El impacto de un disco, o del objeto que pierde un choque (EftHit_SpawnBlastImpact); su sonido, el de todos.
    Impacto(Peticion),
    Polvo(V3),
}

pub struct Sueltos {
    s: [Suelto; TOTAL],
    /// Tipos con su modelo cargado (bit = tipo).
    hay: u8,
    azar: Azar,
    avisos: [Option<Aviso>; TOTAL],
    /// BtlCharApi_GetPos del rival, para la bomba que explota al acercarse.
    pub rival: Option<V3>,
}

fn uno(a: &mut Azar) -> f32 {
    a.f() * 2.0 - 1.0
}

fn largo(a: V3) -> f32 {
    crate::sqrt(punto(a, a))
}

/// EftKiBomb_Launch / EftKiObj_Launch: de 27 a 37 grados por paso, en un sentido o en el otro.
fn giro(a: &mut Azar) -> f32 {
    let g = a.f() * 10.0 - 5.0 + 32.0;
    if a.f() < 0.5 { g } else { -g }
}

/// (f32)(frame * (s32)giro % 360) en radianes.
fn angulo(frame: i32, giro: f32) -> f32 {
    envolver((frame * giro as i32 % 360) as f32 * PI / 180.0)
}

/// EftKiBomb_Reflect.
fn reflejar(v: V3, n: V3) -> V3 {
    norm(res(v, esc(n, 2.0 * punto(v, n))))
}

/// El número de la paleta de un disco según el nivel del registro (BtlKiBlastData +0x03).
fn paleta(nivel: u8) -> u8 {
    match nivel { 2 => 1, 4 => 2, 6 => 3, _ => 0 }
}

impl Suelto {
    /// EftDisc_Init de los tipos 0 (`suelto` false) y 1.
    fn disco(&mut self, nodo: i32, nivel: u8, altura: f32, solo: bool, azar: &mut Azar) {
        self.paleta = paleta(nivel);
        self.mano = !matches!(nodo, 0xC..=0xF | 0x20..=0x2D); // BtlObj_GetNodeSide: esos son los del otro lado
        self.giro = (azar.f() * 0.01 + 0.1) * PI;
        self.tam = altura / 19.35 * 1.5;
        self.flags |= EN_MANO | if solo { SOLO } else { 0 };
        self.crece = if solo { 0.0 } else { 0.3 * 30.0 };
        self.escala = 1.0;
    }

    fn sostener(&mut self, ctx: &Ctx) {
        let (a, b) = if self.mano { (0x14, 0x15) } else { (0x22, 0x23) };
        let (a, b) = ((ctx.nodo)(a).unwrap_or(ctx.pos), (ctx.nodo)(b).unwrap_or(ctx.pos));
        self.pos = sum(b, esc(norm(res(b, a)), self.tam * 3.0));
        self.pos[1] += crate::batalla::cos(envolver(self.t * 0.04 * PI));
    }

    /// EftKiObj_Break.
    fn romper(&mut self, azar: &mut Azar) {
        for t in self.trozos.iter_mut() {
            let v = esc(norm([uno(azar), -azar.f(), uno(azar)]), 4.0);
            // EftSpr_DrawRot con un cuadro de 64 x 64 y tamaño escala × 0.4 × factor: el semilado es 64 / 16 de eso
            *t = Trozo { pos: self.pos, vel: [v[0], v[1] * 1.3, v[2]],
                lado: self.escala * 0.4 * (azar.f() * 0.5 + 0.5) * 4.0 };
        }
        self.flags = (self.flags | ROTO) & !(VISIBLE | GOLPEA);
    }

    /// EftKiObj_PostUpdate, EftKiBomb_HandleHits y EftDisc_PostUpdate.
    fn post(&mut self, azar: &mut Azar, avisar: &mut dyn FnMut(Aviso)) {
        let Some((q, r)) = self.res.take() else { return };
        let subida = match r { Resultado::Luchador => 0.2, Resultado::Escenario(_) => 1.0, _ => 0.5 };
        let impacto = Aviso::Impacto(Peticion { grupo: 1, id: 0, pos: q, dir: res(self.pos, self.prev), escala: 1.0, subida });
        match self.tipo {
            OBJETO => match r {
                Resultado::Girado(dir, devuelto) => {
                    if self.flags & DESVIADO == 0 && self.flags & ROTO == 0 {
                        // la dirección nueva, de largo 1, es la velocidad: cae casi a plomo
                        (self.vel, self.pos) = (dir, q);
                        self.ajeno = !self.ajeno;
                        if !devuelto {
                            self.flags |= DESVIADO;
                        }
                    }
                }
                _ if self.flags & ROTO == 0 => {
                    self.pos = q;
                    match r {
                        Resultado::Fuera => {}
                        Resultado::Choque => avisar(impacto),
                        _ => avisar(Aviso::Polvo(q)), // EFT_HIT_FLAG_GROUND
                    }
                    self.romper(azar);
                }
                _ => {}
            },
            BOMBA => match r {
                Resultado::Luchador => {
                    self.pos = q;
                    self.flags |= EXPLOTA;
                }
                Resultado::Escenario(_) | Resultado::Fuera => self.botar(q, r, azar, avisar),
                _ => {}
            },
            _ => if !matches!(r, Resultado::Girado(..)) {
                self.flags |= FIN;
                if r != Resultado::Fuera {
                    avisar(impacto);
                }
            },
        }
    }

    fn botar(&mut self, q: V3, r: Resultado, azar: &mut Azar, avisar: &mut dyn FnMut(Aviso)) {
        let v = norm(self.vel);
        let n = match r {
            Resultado::Escenario(n) => {
                avisar(Aviso::Polvo(res(q, esc(v, self.radio))));
                n
            }
            _ => norm(esc(self.pos, -1.0)),
        };
        if self.botes < 3 {
            self.giro *= 0.5;
            self.speed *= 0.5;
            self.pos = sum(q, esc(n, self.radio + 1.0));
            self.vel = esc(reflejar(v, n), self.speed);
            self.botes += 1;
        } else {
            (self.vel, self.gravedad, self.giro) = ([0.0; 3], 0.0, 0.0);
            self.pos = sum(q, esc(n, self.radio));
            if self.flags & REPOSO == 0 {
                self.ang = envolver([0.0f32, 90.0, 270.0][azar.u() as usize % 3] * PI / 180.0);
            }
            self.flags |= REPOSO;
        }
    }

    /// EftKiObj_Step.
    fn paso_objeto(&mut self) {
        self.frame += 1;
        if self.flags & ROTO == 0 {
            if self.flags & MOVIDO != 0 {
                self.prev = self.pos;
            }
            self.flags |= MOVIDO;
            self.pos = sum(self.pos, self.vel);
            self.vel[1] += self.gravedad;
            // sin suelo debajo el juego no lo borra nunca; aquí, al pasar del fondo del escenario
            if crate::colision::fondo().is_some_and(|f| -f * 10.0 < self.pos[1]) {
                self.vivo = false;
            }
        }
        self.ang = angulo(self.frame, self.giro);
        if self.flags & ROTO != 0 {
            if self.t_trozos <= 1 {
                self.vivo = false;
                return;
            }
            self.t_trozos -= 1;
            for t in self.trozos.iter_mut() {
                t.pos = sum(t.pos, t.vel);
                t.vel[1] += self.gravedad;
            }
        }
    }

    /// EftKiBomb_Move; true en el paso en que explota.
    fn paso_bomba(&mut self, rival: Option<V3>) -> bool {
        self.frame += 1;
        if self.flags & MOVIDO != 0 {
            self.prev = self.pos;
        }
        self.flags |= MOVIDO;
        self.pos = sum(self.pos, self.vel);
        self.vel[1] += self.gravedad;
        self.max_vida -= 1;
        if self.max_vida <= 0 || crate::colision::fondo().is_some_and(|f| -f * 10.0 < self.pos[1])
            || rival.is_some_and(|r| largo(res(r, self.pos)) < 28.0)
        {
            self.flags |= EXPLOTA;
        }
        if self.flags & REPOSO == 0 {
            self.ang = angulo(self.frame, self.giro);
        } else {
            self.vida -= 1.0;
        }
        let mut estalla = false;
        if self.flags & EXPLOTADA == 0 && (self.vida <= 0.0 || self.flags & EXPLOTA != 0) {
            self.radio = 28.0;
            self.flags = (self.flags & !VISIBLE) | EXPLOTADA;
            estalla = true;
        }
        if self.flags & EXPLOTADA != 0 {
            self.explosion -= 1;
            if self.explosion <= 0 {
                self.vivo = false;
            }
        }
        estalla
    }

    /// EftDisc_Update de los tipos 0, 1 y 3 (el alabeo de EftDisc_Home es 1.5 en los dos primeros y 0 en el otro).
    fn paso_disco(&mut self, cargando: bool, ctx: &Ctx) {
        let nodo = self.tipo == DISCO_NODO;
        if self.flags & (EN_MANO | SOLO) == EN_MANO && !cargando {
            self.vivo = false; // dejó de cargarlo sin lanzarlo
            return;
        }
        if self.flags & EN_MANO != 0 {
            let r = if self.t < self.crece { self.t / self.crece } else { 1.0 };
            (self.crecido, self.alfa) = (r, r * 127.0);
            self.sostener(ctx);
            if self.flags & SOLO != 0 && self.t >= self.crece {
                self.flags = (self.flags & !EN_MANO) | VUELA;
            }
        }
        let mut cabeceo = 0.0;
        if self.flags & VUELA != 0 {
            self.vel = guiar_disco(self.pos, self.vel, self.speed, self.turn, if nodo { 0.0 } else { 1.5 }, ctx);
            self.prev = if self.flags & MOVIDO != 0 { self.pos } else { (ctx.nodo)(0x11).unwrap_or(self.pos) };
            self.pos = sum(self.pos, esc(self.vel, self.speed));
            cabeceo = envolver(asin(-self.vel[1]));
            if nodo {
                self.alfa = if self.t < self.crece { self.t / self.crece * 127.0 } else { 127.0 };
            }
            if self.vida - self.apaga <= self.edad {
                self.alfa = (self.apaga_queda / self.apaga.max(1e-3)).clamp(0.0, 1.0) * 127.0;
                self.apaga_queda -= 1.0;
            }
            if !nodo {
                if let Some(o) = (ctx.nodo_rival)(0x11).and_then(|_| (ctx.nodo_rival)(3 | RIVAL)) {
                    let v = norm(res(o, self.pos));
                    if punto(self.vel, v) >= 0.0 {
                        let lado = self.vel[2] * v[0] - self.vel[0] * v[2];
                        self.alabeo = (lado * PI * 1.2).clamp(-PI / 4.0, PI / 4.0);
                    }
                }
            }
            self.edad += 1.0;
            if self.vida <= self.edad {
                self.flags |= FIN;
            }
            self.flags |= MOVIDO;
        }
        let e = self.escala * self.tam * self.crecido;
        let mut m = IDENT;
        for (k, f) in m.iter_mut().enumerate() {
            f[k] = e;
        }
        if nodo {
            m = rot_y(&m, PI);
        } else {
            self.rot = envolver(-(self.rot + self.giro));
            m = rot_y(&m, self.rot);
        }
        m = rot_z(&m, envolver(self.alabeo + self.ladeo));
        self.m = rot_y(&rot_x(&m, cabeceo), crate::batalla::atan2(self.vel[0], self.vel[2]));
        if self.flags & FIN != 0 {
            self.vivo = false;
        }
        self.t += 1.0;
    }
}

impl Sueltos {
    pub const fn nuevo() -> Sueltos {
        Sueltos { s: [S0; TOTAL], hay: 0, azar: Azar(0x5EED_0B0B), avisos: [None; TOTAL], rival: None }
    }

    /// Los tipos que se pueden dibujar (bit = tipo).
    pub fn poner(&mut self, tipos: u8) {
        self.hay = tipos & 0x3C;
    }

    pub fn tipos(&self) -> u8 {
        self.hay
    }

    pub fn hay(&self, tipo: u8) -> bool {
        tipo < 8 && self.hay >> tipo & 1 != 0
    }

    /// Al empezar un combate o cambiar de personaje. El azar vuelve al principio: las dos consolas de una sala y las
    /// repeticiones tienen que sacar lo mismo.
    pub fn vaciar(&mut self) {
        self.s = [S0; TOTAL];
        self.avisos = [None; TOTAL];
        self.azar = Azar(0x5EED_0B0B);
    }

    /// Petición 0x17 con un ki blast de tipo 4 (EftDisc_SpawnHeld): el disco crece en la mano del nodo.
    pub fn sostener(&mut self, nodo: i32, nivel: u8, altura: f32, ctx: &Ctx) {
        let Some(w) = self.s.iter_mut().find(|w| !w.vivo) else { return };
        *w = Suelto { vivo: true, nuevo: true, tipo: DISCO_MANO, vida: 30.0, ..S0 };
        w.disco(nodo, nivel, altura, false, &mut self.azar);
        w.sostener(ctx);
    }

    /// EftKiObj_Create, EftKiBomb_Fire (una de las dos), EftDisc_Throw y EftDisc_SpawnFromNode.
    pub fn disparar(&mut self, l: &Lanzamiento, altura: f32, ctx: &Ctx) -> bool {
        let comun = |w: &mut Suelto| {
            (w.hueco, w.serie, w.nivel) = (l.hueco, l.serie, l.nivel);
            (w.speed, w.turn) = (l.velocidad, l.giro);
            (w.vida, w.vida0) = (l.vida as f32, l.vida as f32);
            w.radio = l.radio * 4.5;
            w.apaga = l.vida as f32 * 0.3;
            w.apaga_queda = w.apaga;
        };
        if l.tipo == DISCO_MANO {
            // el que tiene en la mano sale de donde está, con su giro
            if let Some(w) = self.s.iter_mut().find(|w| w.vivo && w.flags & (EN_MANO | SOLO) == EN_MANO) {
                comun(w);
                w.vel = norm(l.dir);
                w.edad = 0.0;
                w.flags = (w.flags & !EN_MANO) | VUELA;
                return true;
            }
        }
        let Some(w) = self.s.iter_mut().find(|w| !w.vivo) else { return false };
        *w = Suelto { vivo: true, nuevo: true, tipo: l.tipo, ..S0 };
        comun(w);
        w.pos = (ctx.nodo)(l.nodo).unwrap_or(ctx.pos);
        w.prev = (ctx.nodo)(0x11).unwrap_or(w.pos);
        w.vel = norm(l.dir);
        let az = &mut self.azar;
        match l.tipo {
            OBJETO | BOMBA => {
                w.flags = VISIBLE | GOLPEA;
                w.gravedad = 0.5;
                w.escala = l.radio;
                if l.tipo == BOMBA {
                    let d = [w.vel[0] + uno(az) * 0.2, w.vel[1] - az.f() * 0.3, w.vel[2] + uno(az) * 0.2];
                    w.vel = norm(d);
                    (w.radio, w.max_vida, w.explosion) = (5.0, 300, 15);
                } else {
                    (w.radio, w.t_trozos) = (5.0 * l.radio, 15);
                }
                w.vel = esc(w.vel, w.speed);
                w.giro = giro(az);
            }
            DISCO_NODO => {
                // el juego le pasa los pasos como si fueran segundos: en la práctica no se acaba solo
                w.vida *= 30.0;
                w.apaga = w.vida * 0.3;
                w.apaga_queda = w.apaga;
                w.crece = 0.05 * 30.0;
                w.crecido = 1.0;
                w.tam = altura / 19.35;
                w.escala = l.radio;
                w.ladeo = envolver(-0.42 * 2.0 * PI);
                w.flags = VUELA;
            }
            _ => {
                w.disco(l.nodo, l.paleta, altura, true, az);
                w.sostener(ctx);
            }
        }
        true
    }

    /// Un paso de 30 Hz. `cargando`: BtlCharApi_IsChargingKiBlast.
    pub fn paso(&mut self, parado: bool, cargando: bool, ctx: &Ctx, reg: &mut dyn FnMut(RegistroKb)) {
        if parado {
            return;
        }
        let Sueltos { s, azar, avisos, rival, .. } = self;
        for w in s.iter_mut().filter(|w| w.vivo) {
            let mut avisar = |a: Aviso| {
                if let Some(x) = avisos.iter_mut().find(|x| x.is_none()) {
                    *x = Some(a);
                }
            };
            if !core::mem::take(&mut w.nuevo) {
                w.post(azar, &mut avisar);
            }
            match w.tipo {
                OBJETO => w.paso_objeto(),
                BOMBA => if w.paso_bomba(*rival) {
                    avisar(Aviso::Explosion(Peticion { grupo: 1, id: 1, pos: w.pos, dir: [0.0, -1.0, 0.0], escala: 1.0,
                        subida: 1.0 }));
                },
                _ => w.paso_disco(cargando, ctx),
            }
            let golpea = match w.tipo { OBJETO | BOMBA => w.flags & GOLPEA != 0, _ => w.flags & VUELA != 0 };
            if w.vivo && golpea {
                reg(RegistroKb { hueco: w.hueco, serie: w.serie, pos: w.pos, prev: w.prev, radio: w.radio, nivel: w.nivel,
                    ajeno: w.ajeno, explota: w.flags & EXPLOTADA != 0 });
            }
        }
    }

    /// La pasada de golpes: lo que le pasó al del disparo (`hueco`, `serie`) en `pos`. false si no es de los de aquí.
    pub fn resultado(&mut self, hueco: u8, serie: u16, pos: V3, r: Resultado) -> bool {
        let Some(w) = self.s.iter_mut().find(|w| w.vivo && w.hueco == hueco && w.serie == serie) else { return false };
        w.res = Some((pos, r));
        true
    }

    pub fn es_bomba(&self, hueco: u8, serie: u16) -> bool {
        self.s.iter().any(|w| w.vivo && w.tipo == BOMBA && w.hueco == hueco && w.serie == serie)
    }

    pub fn tomar_aviso(&mut self) -> Option<Aviso> {
        self.avisos.iter_mut().find_map(|x| x.take())
    }

    /// Los modelos y las mallas que se ven.
    pub fn dibujos(&self, f: &mut dyn FnMut(&Dibujo)) {
        for w in self.s.iter().filter(|w| w.vivo) {
            match w.tipo {
                // EftKiObj_Draw / EftKiBomb_UpdateModel (la bomba, 1.5 por debajo de su posición)
                OBJETO | BOMBA if w.flags & VISIBLE != 0 => {
                    let bomba = w.tipo == BOMBA;
                    let e = w.escala * if bomba { 3.5 } else { 1.0 };
                    let mut m = IDENT;
                    for (k, x) in m.iter_mut().enumerate() {
                        x[k] = e;
                    }
                    let pos = [w.pos[0], w.pos[1] + if bomba { 1.5 } else { 0.0 }, w.pos[2]];
                    f(&Dibujo { ranura: RANURA + w.tipo, que: Que::Modelo, m: rot_x(&m, envolver(-w.ang)), pos, alfa: 128.0 });
                }
                DISCO_MANO | DISCO_NODO if w.crecido > 0.0 && w.alfa > 0.0 => {
                    let que = if w.tipo == DISCO_NODO { Que::DiscoB { propia: false } } else { Que::DiscoA(w.paleta) };
                    f(&Dibujo { ranura: RANURA + w.tipo, que, m: w.m, pos: w.pos, alfa: w.alfa });
                }
                _ => {}
            }
        }
    }

    /// Los trozos de los objetos rotos y su giro (EftKiObj_DrawFrags).
    pub fn trozos(&self) -> impl Iterator<Item = (Trozo, f32)> + '_ {
        self.s.iter().filter(|w| w.vivo && w.tipo == OBJETO && w.flags & ROTO != 0)
            .flat_map(|w| w.trozos.iter().map(|t| (*t, w.ang)))
    }

    /// Posición, tipo y si se ve, de los que hay (pruebas).
    pub fn estado(&self) -> impl Iterator<Item = (u8, V3, bool)> + '_ {
        self.s.iter().filter(|w| w.vivo).map(|w| (w.tipo, w.pos, w.flags & VISIBLE != 0))
    }
}
