//! Disparos contra disparos y choque de rayos (el "beam struggle"), con los efectos del juego.
//!
//! - `Lucha::pasada` es EftDet_ClashPass (src/battle/eft_det_a.c:1136): cada registro de golpe del jugador contra cada
//!   uno del oponente (rayos, proyectiles de ráfaga y ki blasts) con las reglas de EftHit_Clash y EftHit_ClashTech
//!   (eft_a.c:332..:405): una técnica borra un ki blast; entre iguales gana el nivel mayor y con el mismo caen los dos;
//!   dos técnicas de un solo disparo (kind 0..2 u 8, sin el bit 0x100) que van de frente empiezan el choque de rayos.
//! - `Lucha::paso` es EftStruggle_Step (eft_r.c:533): el punto donde se tocan los rayos va de una salida a la otra con
//!   el reparto del choque (BtlCharApi_GetClashBias) y cada cabeza se queda a poder × escala × 13 del punto, hacia la
//!   salida de su rayo; en el punto, la chispa EftClashSpark (`assets/lucha_eft.bin`, export_psp_lucha.py).
//! - `orbita` y `medio` son las cámaras de la secuencia (BtlClash_SetOrbitCut y BtlClash_SetMidCut,
//!   btl_char_flag_clash.c:124 y :186); la secuencia (quién gana y cuándo) la lleva `choque::Choque`.
//!
//! Orden de un paso de 30 Hz (main.rs): `paso` antes de las técnicas (en el juego la tarea EftStruggle deja la posición
//! en las tareas de los rayos y su PostUpdate la lee en el mismo cuadro) y `pasada` después, con los registros nuevos.
//!
//! Coordenadas del juego en los efectos; las cámaras, en las del mundo del port.

use crate::batalla::EfeTec;
use crate::emisor::{Archivo, Conjunto, Ctx, Instancia, Partes};
use crate::kiblast::KiBlasts;
use crate::ptcl::{esc, norm, punto, res, sum, V3};
use crate::tecnicas::{Ranuras, Resultado};

/// Registros por luchador que mira la pasada (el juego: 64 entre los dos, EFT_HIT_MAX).
const MAX: usize = 32;
/// EftClashSparkMgr_Init: la cabecera del conjunto en el archivo común 3.
const CABECERA: usize = 0x268;

/// De quién es un registro.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Quien {
    /// Rayo de la ranura.
    Tec(u8),
    /// Disparo de clase 9 de la ranura (EftRushShot: el Kamehameha definitivo de Teen Gohan, por ejemplo).
    Bola(u8),
    /// Proyectil de una ráfaga (su serie).
    Vol(u16),
    /// Ki blast (hueco y serie).
    Kb(u8, u16),
    /// Ki blast del otro luchador que este desvió o devolvió.
    KbAjeno(u8, u16),
}

/// Lo que EftHit_ClashTech mira de la definición de una técnica (EftHitDef: cls, kind, flags, unk9) y lo que EftStruggle
/// lee de ella (power y unk30).
#[derive(Clone, Copy)]
struct DefT {
    cls: u8,
    kind: i8,
    flags: u32,
    disparos: i8,
    poder: f32,
    escala: f32,
}

/// Un registro de golpe (EftHitRec) en lo que usa la pasada: la esfera que barre (EftDet_PrepareSpheres /
/// PrepareCapsule) y los puntos pos / prevPos / unk10.
#[derive(Clone, Copy)]
struct Reg {
    quien: Quien,
    ini: V3,
    mov: V3,
    radio: f32,
    pos: V3,
    prev: V3,
    origen: V3,
    nivel: i32,
    /// EftHit_CanHit(rec, 2).
    vale: bool,
    def: Option<DefT>,
}

const REG0: Reg = Reg { quien: Quien::Tec(0), ini: [0.0; 3], mov: [0.0; 3], radio: 0.0, pos: [0.0; 3], prev: [0.0; 3],
    origen: [0.0; 3], nivel: 0, vale: false, def: None };

/// El registro de un ki blast.
fn reg_kb(quien: Quien, g: &crate::kiblast::RegistroKb) -> Reg {
    Reg { quien, ini: g.prev, mov: res(g.pos, g.prev), radio: g.radio, pos: g.pos, prev: g.prev, origen: g.prev,
        nivel: g.nivel as i32, vale: true, def: None }
}

/// Los registros de un luchador en el paso.
fn reunir(r: &Ranuras, kb: &KiBlasts, kb_otro: &KiBlasts, sal: &mut [Reg; MAX]) -> usize {
    let mut n = 0;
    let mut poner = |x: Reg| {
        if n < MAX {
            sal[n] = x;
            n += 1;
        }
    };
    let def = |ranura: u8| {
        r.def(ranura).map(|d| (d.nivel as i32, DefT { cls: d.kind, kind: d.sub, flags: d.flags, disparos: d.disparos,
            poder: d.poder, escala: d.escala })).unwrap_or((0, DefT { cls: 0, kind: -1, flags: 0, disparos: 1,
            poder: 1.0, escala: 1.0 }))
    };
    for g in r.registros() {
        // EftBlast_AddHit (eft_j.c:1122): forma 1, la cápsula de la boca a la cabeza; forma 0, de la cola a la cabeza
        let ini = if g.rayo { g.boca } else { g.cola };
        let (nivel, d) = def(g.ranura);
        poner(Reg { quien: Quien::Tec(g.ranura), ini, mov: res(g.cabeza, ini), radio: g.radio, pos: g.cabeza,
            prev: g.cola, origen: g.origen, nivel, vale: g.tocado & 0x10D == 0, def: Some(d) });
    }
    for g in r.bolas() {
        let (nivel, d) = def(g.ranura);
        poner(Reg { quien: Quien::Bola(g.ranura), ini: g.cola, mov: res(g.cabeza, g.cola), radio: g.radio, pos: g.cabeza,
            prev: g.cola, origen: g.origen, nivel, vale: g.tocado & 0x10D == 0, def: Some(d) });
    }
    for g in r.rafagas.registros() {
        let ini = if g.capsulas { g.start } else { g.prev };
        let (nivel, d) = def(g.ranura);
        poner(Reg { quien: Quien::Vol(g.serie), ini, mov: res(g.pos, ini), radio: g.radio, pos: g.pos, prev: g.prev,
            origen: g.start, nivel, vale: true, def: Some(d) });
    }
    for g in kb.registros() {
        if !g.ajeno && !g.explota {
            poner(reg_kb(Quien::Kb(g.hueco, g.serie), &g));
        }
    }
    // los que este luchador desvió o devolvió ya son suyos (rec->objId)
    for g in kb_otro.registros() {
        if g.ajeno && !g.explota {
            poner(reg_kb(Quien::KbAjeno(g.hueco, g.serie), &g));
        }
    }
    n
}

/// ColSphere_SweepSphere (col_b.c:637) + ColSphere_SeparateSphere (:672) como los usan EftDet_SpheresVsSpheres,
/// CapsuleVsCapsule y CapsuleVsSpheres (eft_det_a.c:994..:1126): dos esferas que se mueven en el cuadro; donde se tocan,
/// el centro de cada una.
fn barrer(a: &Reg, b: &Reg) -> Option<(V3, V3)> {
    let d = res(b.ini, a.ini);
    let v = res(b.mov, a.mov);
    let r = a.radio + b.radio;
    let qc = punto(d, d) - r * r;
    let t = if qc < 0.0 {
        0.0
    } else {
        let qa = punto(v, v);
        let qb = punto(v, d);
        if qa < 1.175_494_4e-36 || qb >= 0.0 {
            return None;
        }
        let disc = qb * qb - qa * qc;
        if disc < 0.0 {
            return None;
        }
        (-qb - crate::sqrt(disc)) / qa
    };
    if t <= 0.000001 || t >= 1.0 {
        // separadas medio solape + 0.001, si se tocan (o les falta menos de 0.001)
        let dist = crate::sqrt(punto(d, d));
        if dist > r + 0.001 {
            return None;
        }
        let n = if dist != 0.0 { esc(d, 1.0 / dist) } else { [1.0, 0.0, 0.0] };
        let e = (r - dist) * 0.5 + 0.001;
        return Some((res(a.ini, esc(n, e)), sum(b.ini, esc(n, e))));
    }
    Some((sum(a.ini, esc(a.mov, t)), sum(b.ini, esc(b.mov, t))))
}

/// EftHit_Clash (eft_a.c:384): 1 gana b, 2 gana a, 3 caen los dos, 4 choque de rayos.
fn choca(a: &Reg, b: &Reg) -> u8 {
    let nivel = || match a.nivel.cmp(&b.nivel) {
        core::cmp::Ordering::Greater => 2,
        core::cmp::Ordering::Less => 1,
        core::cmp::Ordering::Equal => 3,
    };
    match (&a.def, &b.def) {
        (None, None) => nivel(),
        (None, Some(_)) => 1, // el ki blast contra la técnica
        (Some(_), None) => 2,
        (Some(da), Some(db)) => match choca_tec(a, da, b, db) {
            3 => nivel(),
            r => r,
        },
    }
}

/// EftHit_ClashTech (eft_a.c:332).
fn choca_tec(a: &Reg, da: &DefT, b: &Reg, db: &DefT) -> u8 {
    if da.cls == 0 || db.cls == 0 || !((0..=2).contains(&da.kind) || da.kind == 8) {
        return 3;
    }
    if da.flags & 0x100 != 0 || db.flags & 0x100 != 0 || da.disparos >= 2 || db.disparos >= 2 {
        return 3;
    }
    let (ma, mb) = (res(a.pos, a.prev), res(b.pos, b.prev));
    if punto(ma, res(b.prev, a.prev)) > 0.0 && punto(ma, mb) < 0.0 {
        return 4;
    }
    let ta = punto(norm(res(a.pos, b.pos)), norm(ma));
    let tb = punto(norm(res(b.pos, a.pos)), norm(mb));
    if ta < tb { 2 } else { 1 }
}

/// Lo que pasó en la pasada.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pasada {
    Nada,
    /// Algún disparo perdió su choque.
    Choque,
    /// Dos rayos de frente se tocan: held flag 0xAA en los dos luchadores (BtlCharApi_SetHeldFlagAA) y EftStruggle.
    Rayos,
}

/// EftStruggle y su EftClashSpark.
pub struct Lucha {
    conj: Option<Conjunto>,
    activa: bool,
    ranura: [u8; 2],
    /// rec->pose.start de cada rayo y poder × escala × 13.
    origen: [V3; 2],
    alcance: [f32; 2],
    /// gEftStruggle->side[].power (las distancias de las cámaras).
    pub poder: [f32; 2],
    pub punto: V3,
    // EftClashSpark: su punto, dirección, emisores y las flags EFT_CSPARK_END / KILL
    chispa: Instancia,
    viva: bool,
    chispa_pos: V3,
    chispa_dir: V3,
    fin: bool,
    matar: bool,
    t: f32,
    posted: bool,
}

/// Registros de los dos luchadores en la pasada (fuera de la pila del hilo principal).
static mut REGS: [[Reg; MAX]; 2] = [[REG0; MAX]; 2];

impl Default for Lucha {
    fn default() -> Self {
        Self::nueva()
    }
}

impl Lucha {
    pub const fn nueva() -> Lucha {
        Lucha { conj: None, activa: false, ranura: [2; 2], origen: [[0.0; 3]; 2], alcance: [13.0; 2], poder: [1.0; 2],
            punto: [0.0; 3], chispa: Instancia::nuevo(), viva: false, chispa_pos: [0.0; 3], chispa_dir: [0.0, 0.0, 1.0],
            fin: false, matar: false, t: 0.0, posted: false }
    }

    /// EftClashSparkMgr_Init con `lucha_eft.bin` (None: el choque va sin chispa). `id`: identificador de dibujo.
    pub fn cargar(&mut self, arch: Option<Archivo>, id: u8) -> bool {
        self.conj = arch.and_then(|a| Conjunto::leer(a, CABECERA, id));
        self.vaciar();
        self.conj.is_some()
    }

    pub fn conjunto(&self) -> Option<&Conjunto> {
        self.conj.as_ref()
    }

    /// Sin choque ni chispa (BtlScene_Reset; las partes las vacía quien las tiene).
    pub fn vaciar(&mut self) {
        self.activa = false;
        self.viva = false;
    }

    /// EftStruggle_IsActive.
    pub fn activa(&self) -> bool {
        self.activa
    }

    /// EftDet_ClashPass sobre los registros del paso. `tapada`: BtlCharApi_IsSightBlocked (el escenario corta la línea
    /// entre los dos), que solo se mira si dos rayos se tocan: barrer el escenario es caro; `acabado`: BtlSeq_GetState() >= 4 (ya no hay combate). `efe`: la salida de los efectos de cada
    /// uno, de donde se quita el registro del que perdió (la prueba contra los luchadores va después y ya no lo mira:
    /// EftHit_CanHit).
    #[allow(clippy::too_many_arguments)]
    #[inline(never)]
    pub fn pasada(&mut self, r: [&mut Ranuras; 2], kb: [&mut KiBlasts; 2], efe: [&mut EfeTec; 2], tapada: &dyn Fn() -> bool,
        acabado: bool) -> Pasada {
        let [r0, r1] = r;
        let [k0, k1] = kb;
        let [e0, e1] = efe;
        let regs = unsafe { &mut *(&raw mut REGS) };
        let [ra, rb] = regs;
        let na = reunir(r0, k0, k1, ra);
        let nb = if na > 0 { reunir(r1, k1, k0, rb) } else { 0 };
        let mut sal = Pasada::Nada;
        for i in 0..na {
            if !ra[i].vale {
                continue; // (EftHit_CanHit de i, una vez, antes de su vuelta)
            }
            for j in 0..nb {
                if !rb[j].vale {
                    continue;
                }
                let que = choca(&ra[i], &rb[j]);
                if que == 4 {
                    // EftHit_ClashTech pide parar los temporizadores de los dos aunque todavía no se toquen
                    r0.linea.parar();
                    r1.linea.parar();
                }
                let Some((pa, pb)) = barrer(&ra[i], &rb[j]) else { continue };
                if que == 4 && !acabado && !tapada() {
                    if !self.activa {
                        self.empezar(&ra[i], &rb[j]);
                    }
                    ra[i].vale = false;
                    rb[j].vale = false;
                    e0.rayo = None;
                    e1.rayo = None;
                    sal = Pasada::Rayos;
                    continue;
                }
                if sal == Pasada::Nada {
                    sal = Pasada::Choque;
                }
                if que & 1 != 0 || que == 4 {
                    match ra[i].quien {
                        Quien::KbAjeno(h, s) => perder(Quien::Kb(h, s), pa, r1, k1, e1),
                        q => perder(q, pa, r0, k0, e0),
                    }
                    ra[i].vale = false;
                }
                if que & 2 != 0 || que == 4 {
                    match rb[j].quien {
                        Quien::KbAjeno(h, s) => perder(Quien::Kb(h, s), pb, r0, k0, e0),
                        q => perder(q, pb, r1, k1, e1),
                    }
                    rb[j].vale = false;
                }
            }
        }
        sal
    }

    /// EftStruggle_Start + EftStruggle_Init (eft_r.c:171 / :437): el primer cuadro deja el punto en el reparto actual
    /// (0: en medio de las dos salidas) y crea la chispa en él.
    fn empezar(&mut self, a: &Reg, b: &Reg) {
        for (k, x) in [a, b].into_iter().enumerate() {
            let d = x.def.unwrap_or(DefT { cls: 1, kind: 0, flags: 0, disparos: 1, poder: 1.0, escala: 1.0 });
            self.origen[k] = x.origen;
            self.poder[k] = d.poder;
            self.alcance[k] = d.poder * d.escala * 13.0;
            self.ranura[k] = if let Quien::Tec(r) | Quien::Bola(r) = x.quien { r } else { 2 };
        }
        self.activa = true;
        self.punto = mezcla(self.origen[1], self.origen[0], 0.5);
        self.chispa_pos = self.punto;
        self.chispa_dir = norm(res(a.pos, a.prev));
        self.viva = false;
        if let Some(c) = &self.conj {
            self.viva = true;
            self.chispa.iniciar(c);
            self.chispa.poner_hueco(0, self.punto);
            self.chispa.mask = 1; // EftClashSpark_GetNodeMask: el hueco 0
            self.fin = false;
            self.matar = false;
            self.t = 0.0;
            self.posted = false;
        }
    }

    /// EftStruggle_Step: `reparto` = BtlCharApi_GetClashBias (-0.8..0.8, > 0 gana el jugador); `siguen`: los dos en las
    /// acciones 0x130..0x132. Deja la cabeza de cada rayo para su PostUpdate.
    pub fn paso(&mut self, reparto: f32, siguen: bool, r: [&mut Ranuras; 2]) {
        if !self.activa {
            return;
        }
        if !siguen {
            self.acabar();
            return;
        }
        let [r0, r1] = r;
        self.chispa_pos = self.punto; // EftClashSpark_SetPos: el punto del cuadro anterior
        let t = ((reparto + 1.0) * 0.5).clamp(0.0, 1.0);
        self.punto = mezcla(self.origen[1], self.origen[0], t);
        let cabeza = |k: usize| sum(self.punto, esc(norm(res(self.origen[k], self.punto)), self.alcance[k]));
        let (c0, c1) = (cabeza(0), cabeza(1));
        r0.resultado(self.ranura[0], Resultado::Lucha(c0));
        r1.resultado(self.ranura[1], Resultado::Lucha(c1));
    }

    /// EftStruggle_End y EftStruggle_Term: el choque acaba y la chispa termina sola.
    pub fn acabar(&mut self) {
        self.activa = false;
        self.fin = true;
    }

    /// EftClashSpark_Update + PostUpdate, un paso de 30 Hz. `parado`: BtlScene_IsEffectStopped(objId, 2) (la pausa).
    pub fn paso_chispa(&mut self, parado: bool, ctx: &Ctx, p: &mut Partes) {
        if !self.viva || parado {
            return;
        }
        let Some(c) = &self.conj else { return };
        self.chispa.poner_hueco(0, self.chispa_pos);
        let cx = Ctx { escala: 1.0, dir: self.chispa_dir,
            pos: self.chispa_pos, ..*ctx };
        self.chispa.crear_partes(c, p, &cx, self.fin, false, u32::MAX);
        if self.fin {
            self.t += 1.0;
        }
        if self.matar {
            self.viva = false;
            return;
        }
        if self.fin && self.t >= c.end_frames() {
            self.matar = true;
        }
        if self.posted {
            self.chispa.vivas(c, p);
            self.chispa.mask = 0;
        }
        self.posted = true;
    }
}

/// Vec3_Lerp del juego: a × t + b × (1 − t).
fn mezcla(a: V3, b: V3, t: f32) -> V3 {
    sum(esc(a, t), esc(b, 1.0 - t))
}

/// EFT_TASK_LOST_CLASH: el disparo acaba en `q`.
fn perder(quien: Quien, q: V3, r: &mut Ranuras, kb: &mut KiBlasts, efe: &mut EfeTec) {
    match quien {
        Quien::Tec(ranura) => {
            r.resultado(ranura, Resultado::Parar);
            efe.rayo = None;
        }
        Quien::Bola(ranura) => {
            r.resultado(ranura, Resultado::Parar);
            efe.bola_cae = true;
        }
        Quien::Vol(serie) => {
            r.resultado_disparo(serie, Resultado::Parar, false, false);
            for x in efe.vol_reg.iter_mut() {
                if x.is_some_and(|x| x.serie == serie) {
                    *x = None;
                }
            }
        }
        Quien::Kb(hueco, serie) | Quien::KbAjeno(hueco, serie) => {
            if kb.choco(hueco, serie, q) {
                efe.kb_choco |= 1 << (hueco & 7);
            } else if let Some(x) = efe.kb_reg.get_mut(hueco as usize) {
                *x = None;
            }
        }
    }
}

// ---- cámaras de la secuencia A, en el mundo del port (y arriba; rumbo 0 = +z) ----

/// Lo que la cámara necesita de un luchador: posición de un nodo en el mundo, rumbo, altura (unidades del juego) y
/// posición de los pies.
pub struct Visto<'a> {
    pub nodo: &'a dyn Fn(i32) -> Option<[f32; 3]>,
    pub rumbo: f32,
    pub altura: f32,
    pub pos: [f32; 3],
}

impl Visto<'_> {
    /// El nodo o, sin él, un punto a esa parte de la altura.
    fn punto(&self, n: i32) -> [f32; 3] {
        let k = match n {
            0x30 => 0.9,
            0x11 => 0.7,
            _ => 0.5,
        };
        (self.nodo)(n).unwrap_or([self.pos[0], self.pos[1] + self.altura * 0.1 * k, self.pos[2]])
    }
    fn centro(&self) -> [f32; 3] {
        [self.pos[0], self.pos[1] + self.altura * 0.05, self.pos[2]]
    }
}

/// Ojo, punto mirado y punto seguido (vecB del corte: el centro del luchador) de un corte directo.
pub type Vista = ([f32; 3], [f32; 3], [f32; 3]);

/// ChrCam_CalcCut: el ojo a `dist` (unidades del juego) por detrás de `a` en la dirección (yaw, pitch); el valB del
/// juego positivo mira hacia arriba.
fn ojo(a: [f32; 3], yaw: f32, pitch: f32, dist: f32) -> [f32; 3] {
    use crate::batalla::{cos, sin};
    let d = dist * 0.1;
    [a[0] - cos(pitch) * sin(yaw) * d, a[1] - sin(pitch) * d, a[2] - cos(pitch) * cos(yaw) * d]
}

fn asin(x: f32) -> f32 {
    let x = x.clamp(-1.0, 1.0);
    crate::batalla::atan2(x, crate::sqrt((1.0 - x * x).max(0.0)))
}

/// Dirección (unitaria, mundo del port) de un luchador al otro.
fn hacia(a: &Visto, b: &Visto) -> [f32; 3] {
    norm([b.pos[0] - a.pos[0], b.pos[1] - a.pos[1], b.pos[2] - a.pos[2]])
}

/// BtlClash_SetOrbitCut (btl_char_flag_clash.c:124): alrededor del luchador `lado` (`yo`), tipo 0 lejos, 1 de lado y 2
/// cerca de la cara (nodo 0x30). `poder`: el de su rayo.
pub fn orbita(lado: usize, tipo: u8, yo: &Visto, otro: &Visto, poder: f32) -> Vista {
    let pi = core::f32::consts::PI;
    let s = if lado == 0 { 1.0 } else { -1.0 };
    // el yaw del juego es π − el del port: restar allí es sumar aquí
    let (na, nc, yaw, pitch, dist) = match tipo {
        // EftStruggle_GetCamDist(modo 0): (20 + poder × 5) × BtlScene_GetCharScale (altura / 19.35), con el poder al
        // menos a 0.5. Antes la escala era 1 y a Gohan (niño) se le veía de lejos (t64c/03)
        0 => (3, 0x11, yo.rumbo + 2.4 * s, 0.0, yo.altura + (20.0 + poder.max(0.5) * 5.0) * yo.altura / 19.35),
        1 => (3, 0x11, yo.rumbo + 0.5 * s, 0.0, yo.altura),
        _ => (0x30, 0x30, yo.rumbo + pi, -asin(hacia(yo, otro)[1]) - 0.2, yo.altura * 0.4),
    };
    (ojo(yo.punto(na), yaw, pitch, dist), yo.punto(nc), yo.centro())
}

/// BtlClash_SetMidCut (btl_char_flag_clash.c:186): alrededor del punto medio, girando con el reparto.
pub fn medio(reparto: f32, a: &Visto, b: &Visto, poder: [f32; 2]) -> Vista {
    let pi = core::f32::consts::PI;
    let d = hacia(a, b);
    let (pa, pb) = (a.punto(0x11), b.punto(0x11));
    let centro = mezcla(pb, pa, reparto * 0.5 + 0.5);
    let mira = mezcla(pb, pa, reparto * 0.6 + 0.5);
    let yaw = crate::batalla::atan2(d[0], d[2]) - (reparto * pi * 0.25 - pi * 0.5);
    let pitch = asin(d[1]) * reparto;
    // EftStruggle_GetMidDist: 40 + 20 × el poder mayor; + 50
    (ojo(centro, yaw, pitch, 90.0 + 20.0 * poder[0].max(poder[1])), mira, centro)
}

/// El corte `def` de la tabla (ChrCam_StartCut / CalcCut) sobre un luchador que no es el de la cámara del port: los
/// cortes con CHRCUT_F_PRIORITY del oponente se ven en toda la pantalla (BtlCam_GetPriorityView). `yaw0`: su rumbo al
/// empezar el corte; `t`: 0..1 del corte.
pub fn corte_de(def: &crate::camara_juego::CorteDef, yo: &Visto, yaw0: f32, t: f32) -> Vista {
    let k = core::f32::consts::PI / 180.0;
    let a = mezcla(yo.punto(def.na2 as i32), yo.punto(def.na as i32), t);
    let c = mezcla(yo.punto(def.nc2 as i32), yo.punto(def.nc as i32), t);
    let yaw = yaw0 - (def.yaw + def.dyaw * t) * k;
    let pitch = (def.pitch + def.dpitch * t) * k;
    // CHRCUTDEF 0x400: la distancia va en alturas del modelo, al menos 15
    let alto = if def.fdef & 0x400 != 0 { yo.altura.max(15.0) } else { yo.altura };
    (ojo(a, yaw, pitch, (def.dist + def.ddist * t) * alto), c, yo.centro())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn tec(kind: i8, disparos: i8, flags: u32, nivel: i32, prev: V3, pos: V3) -> Reg {
        Reg { quien: Quien::Tec(2), ini: prev, mov: res(pos, prev), radio: 7.0, pos, prev, origen: prev, nivel,
            vale: true, def: Some(DefT { cls: 1, kind, flags, disparos, poder: 1.0, escala: 1.0 }) }
    }
    fn kb(nivel: i32, prev: V3, pos: V3) -> Reg {
        Reg { quien: Quien::Kb(0, 0), ini: prev, mov: res(pos, prev), radio: 1.0, pos, prev, origen: prev, nivel,
            vale: true, def: None }
    }

    #[test]
    fn reglas_de_choque() {
        let (a, b, c) = ([0.0, 0.0, 0.0], [30.0, 0.0, 0.0], [60.0, 0.0, 0.0]);
        // de frente: choque de rayos; en el mismo sentido, el que alcanza al otro; una ráfaga o el bit 0x100, por nivel
        assert_eq!(choca(&tec(0, 1, 9, 550, a, b), &tec(1, 1, 9, 900, c, b)), 4);
        assert_eq!(choca(&tec(8, 1, 9, 550, a, b), &tec(0, 1, 9, 550, c, b)), 4);
        assert_ne!(choca(&tec(0, 1, 9, 550, a, b), &tec(0, 1, 9, 550, a, [20.0, 0.0, 0.0])), 4);
        assert_eq!(choca(&tec(0, 1, 9, 550, a, b), &tec(4, 10, 0x109, 400, c, b)), 2);
        assert_eq!(choca(&tec(4, 10, 0x109, 400, a, b), &tec(0, 1, 9, 550, c, b)), 1);
        assert_eq!(choca(&tec(4, 10, 0x109, 400, a, b), &tec(4, 10, 0x109, 400, c, b)), 3);
        // técnica contra ki blast y ki blasts entre sí
        assert_eq!(choca(&tec(0, 1, 9, 550, a, b), &kb(3, c, b)), 2);
        assert_eq!(choca(&kb(3, a, b), &tec(0, 1, 9, 550, c, b)), 1);
        assert_eq!(choca(&kb(0, a, b), &kb(0, c, b)), 3);
        assert_eq!(choca(&kb(1, a, b), &kb(0, c, b)), 2);
        assert_eq!(choca(&kb(0, a, b), &kb(2, c, b)), 1);
    }

    /// El disparo de clase 9 (el Kamehameha definitivo de Teen Gohan, subtipo 8) entra en la pasada: de frente contra un rayo empieza el choque,
    /// EftStruggle lo lleva y, al soltarlo, sigue.
    #[test]
    fn la_bola_de_clase_9_choca_con_un_rayo() {
        let mut r = Ranuras::nuevo();
        r.probar_bola(4, [0.0; 3], [30.0, 0.0, 0.0], 7.0);
        let mut regs = [REG0; MAX];
        let (kb, otro) = (KiBlasts::nuevo(), KiBlasts::nuevo());
        assert_eq!(reunir(&r, &kb, &otro, &mut regs), 1);
        assert!(regs[0].quien == Quien::Bola(4) && regs[0].vale && regs[0].pos == [30.0, 0.0, 0.0]);
        assert_eq!(choca(&regs[0], &tec(0, 1, 9, 760, [60.0, 0.0, 0.0], [30.0, 0.0, 0.0])), 4);
        assert!(barrer(&regs[0], &tec(0, 1, 9, 760, [60.0, 0.0, 0.0], [30.0, 0.0, 0.0])).is_some());
        // sujeta en el punto: no vuelve a empezar otro choque
        r.resultado(4, Resultado::Lucha([45.0, 0.0, 0.0]));
        reunir(&r, &kb, &otro, &mut regs);
        assert!(!regs[0].vale && regs[0].pos == [45.0, 0.0, 0.0]);
        // acaba el choque: el rayo del que pierde se va
        r.matar();
        assert_eq!(reunir(&r, &kb, &otro, &mut regs), 0);
    }

    #[test]
    fn dos_esferas_que_se_cruzan_en_el_cuadro() {
        // se cruzan a mitad: se tocan cuando los centros están a la suma de los radios
        let (a, b) = (kb(0, [0.0; 3], [30.0, 0.0, 0.0]), kb(0, [30.0, 0.0, 0.0], [0.0; 3]));
        let (pa, pb) = barrer(&a, &b).unwrap();
        assert!((pa[0] - 14.0).abs() < 1e-3 && (pb[0] - 16.0).abs() < 1e-3, "{:?} {:?}", pa, pb);
        // pasan lejos o no llegan
        assert!(barrer(&a, &kb(0, [30.0, 5.0, 0.0], [0.0, 5.0, 0.0])).is_none());
        assert!(barrer(&a, &kb(0, [90.0, 0.0, 0.0], [60.0, 0.0, 0.0])).is_none());
        // ya solapadas: se separan medio solape + 0.001 cada una
        let (pa, pb) = barrer(&kb(0, [0.0; 3], [1.0, 0.0, 0.0]), &kb(0, [1.0, 0.0, 0.0], [2.0, 0.0, 0.0])).unwrap();
        assert!((pa[0] + 0.501).abs() < 1e-4 && (pb[0] - 1.501).abs() < 1e-4, "{:?} {:?}", pa, pb);
    }

    #[test]
    fn el_punto_va_hacia_el_que_pierde() {
        // reparto 0.8 (gana el jugador): el punto, al 90 % del camino hacia el oponente
        let p = mezcla([100.0, 0.0, 0.0], [0.0; 3], (0.8 + 1.0) * 0.5);
        assert!((p[0] - 90.0).abs() < 1e-3);
    }
}
