//! Efectos de las técnicas de golpes: clase 2 (EftShotTech, src/battle/eft_j.c y eft_k.c:290-614; casi todas las
//! combinaciones y técnicas de contacto, como la Meteor Combination) y clase 9 (EftRushShot, eft_k.c:1935-2493; las que
//! lanzan un proyectil y siguen en una secuencia). Mueven un punto y una dirección y llevan a ellos los emisores del
//! paquete de la técnica: el estallido de ki, los rayos y las chispas de cada evento de la animación.
//!
//! En la secuencia cada luchador tiene sus propios eventos (EftTechEvtTask_UpdateRush, eft_k.c:907): `propio` son los del
//! atacante y `victima` los de la víctima.
//!
//! Las siete técnicas de la clase 2 con disparos sueltos (EftShotTech_UpdateShots) los crean en efectos/volea.rs: no golpean.
//!
//! En la secuencia llevan además los trazos del escenario (efectos/partes/trazos.rs), la estela del orbe del aura
//! (efectos/partes/orbe.rs) y, la 0x290, un modelo en la mano (`Rush::modelo`).
//!
//! Diferencias: no se portan los registros de golpe de la clase 9, que en el port pone la batalla. El destello blanco y el desenfoque que piden
//! los eventos de la víctima están en efectos/pantalla.rs.

use crate::emisor::{Conjunto, Ctx, Instancia, Partes};
use crate::linea_tiempo::ABORT;
use crate::ptcl::{asin, esc, norm, punto, res, rot_x, rot_y, sum, IDENT, M3, V3};
use crate::tecnicas::{perseguir, rampa, DefRanura};
use crate::volea::{diferido, Rafagas};

// EftShotTech.flags / EftRushShot.flags que hacen falta aquí
const FIN: u8 = 1;
const ACABADA: u8 = 2;
const MUERE: u8 = 4;
const CRECE: u8 = 8;
const PROPIO: u8 = 0x10;
const CON_MODELO: u8 = 0x20;

/// Los eventos de un paso y el estado de la secuencia.
#[derive(Clone, Copy, Default)]
pub struct Eventos {
    pub propio: u32,
    pub victima: u32,
    /// BtlCharApi_IsRushConnected: la secuencia está en marcha.
    pub conectado: bool,
    /// Luchador dueño (0 jugador, 1 rival): el de los trazos (efectos/partes/trazos.rs).
    pub lado: u8,
}

#[derive(Clone, Copy)]
pub struct Rush {
    pub vivo: bool,
    clase: i8,
    flags: u8,
    /// 0 sin empezar, 1 a la espera del disparo, 2 en marcha, 3 acabada.
    estado: u8,
    fase: u8,
    unido: bool,
    escala: f32,
    pos: V3,
    inicio: V3,
    /// Dónde estaba al empezar el paso, y el radio con el que choca con otros disparos (el ancho de su estela, como EftBlast).
    antes: V3,
    radio: f32,
    /// En un choque de rayos (EFT_TASK_STRUGGLE): la cabeza la lleva EftStruggle (combate/lucha.rs). Se pide en cada paso: 2 al
    /// pedirlo, y a 0 sigue su vuelo.
    sujeta: u8,
    dir: V3,
    vel: V3,
    /// Clase 9: lo que avanza la bola por paso (EftRushShotWork.speed), y la rampa de la cabecera si la lleva (EftEmit_UpdateWidth2).
    rapidez: f32,
    w2: f32,
    t2: f32,
    timer: f32,
    emit: Instancia,
    ligado: u32,
    congelado: bool,
    /// EftRushShot.stage / stageFx: etapa de los trazos y el campo de cada una (identificador de trazos::Trazos).
    etapa: u8,
    trazos: [Option<u16>; 8],
    con_trazo: bool,
    /// EftShotTech.shots: cada disparo suelto, los pasos que lleva y si ya se paró; cuántos se han hecho.
    disparos: [Option<((u8, u16), f32, bool)>; 14],
    /// muzzlePos y muzzleDir: el nodo 0x36 en el evento 0x20.
    boca: (V3, V3),
    /// EftGndDust_SpawnLandingScaled que pide el paso: punto y tamaño.
    pub polvo: Option<(V3, f32)>,
    /// El modelo de la técnica (EftShotTech.model): matriz y sitio, desde que se ve.
    pub modelo: Option<(M3, V3)>,
}

pub const RUSH0: Rush = Rush { vivo: false, clase: 0, flags: 0, estado: 0, fase: 0, unido: false, escala: 1.0,
    pos: [0.0; 3], inicio: [0.0; 3], antes: [0.0; 3], radio: 0.0, sujeta: 0, dir: [0.0, 0.0, 1.0], vel: [0.0; 3], rapidez: 0.0, w2: 0.0, t2: 0.0, timer: 0.0, emit: Instancia::nuevo(), ligado: 0,
    congelado: false, etapa: 0, trazos: [None; 8], con_trazo: false, disparos: [None; 14], boca: ([0.0; 3], [0.0, 0.0, 1.0]), polvo: None, modelo: None };

impl Rush {
    /// EftRushShot enganchado a la secuencia (EFT_RUSHSHOT_ATTACHED): mantiene el escenario oscuro (StgTint_Start(0, 0, 0.2)
    /// al conectar, eft_k.c:2317; StgTint_Start(0, 1, 0.2) en su Term, eft_k.c:2292).
    pub fn oscurece(&self) -> bool {
        self.vivo && self.clase == 9 && self.unido
    }

    /// EftShotTech_Init / EftRushShot_Init.
    pub fn iniciar(c: &Conjunto, def: &DefRanura) -> Rush {
        let mut w = RUSH0;
        (w.vivo, w.clase, w.escala) = (true, def.clase, def.escala);
        w.emit.iniciar(c);
        // EftRushShot_Init: la velocidad de la técnica; la de la cabecera (+0x2C) solo con su bit 4 (EftEmit_HasWidth2)
        let h = c.cabecera();
        w.w2 = h.f(0x2C);
        w.radio = def.escala * h.f(0x08);
        w.rapidez = if h.b(0x21) & 4 != 0 { w.w2 * def.escala } else { def.velocidad };
        w
    }

    /// Para las pruebas.
    #[cfg(test)]
    pub fn en_vuelo(antes: V3, pos: V3, radio: f32) -> Rush {
        Rush { vivo: true, clase: 9, estado: 2, pos, antes, inicio: antes, radio, ..RUSH0 }
    }

    /// La bola de la clase 9 va por el aire, sin haber alcanzado a nadie.
    pub fn vuela(&self) -> bool {
        self.vivo && self.clase == 9 && self.estado == 2 && !self.unido && self.flags & FIN == 0
    }

    /// Su dirección y dónde está.
    pub fn sitio(&self) -> (V3, V3) {
        (self.dir, self.pos)
    }

    /// Su registro para los disparos del otro (EftDet_ClashPass): dónde está, dónde estaba, de dónde salió, el radio y si ya está en un
    /// choque de rayos. None si no va por el aire.
    pub fn registro(&self) -> Option<(V3, V3, V3, f32, bool)> {
        self.vuela().then_some((self.pos, self.antes, self.inicio, self.radio, self.sujeta > 0))
    }

    /// EftStruggle la deja en `q` durante este paso.
    pub fn sujetar(&mut self, q: V3) {
        (self.pos, self.sujeta) = (q, 2);
    }

    /// EftRushShot_PostUpdate con el disparo acabado: se queda en `q` (o donde estaba) y se apaga.
    pub fn choca(&mut self, q: Option<V3>) {
        self.pos = q.unwrap_or(self.pos);
        self.flags |= FIN;
        self.estado = 3;
    }

    /// EftEmit_UpdateNodesReq: cada hueco se liga a su nodo la primera vez que sale su evento.
    fn nodos(&mut self, def: &DefRanura, ev: u32, ctx: &Ctx) {
        self.congelado |= ev & ABORT != 0;
        if self.congelado {
            return;
        }
        for i in 0..6 {
            if self.ligado & (1 << i) != 0 {
                continue;
            }
            if ev & (2 << i) != 0 {
                self.ligado |= 1 << i;
                if def.nodos[i] >= 0 {
                    self.emit.fijar_nodo(i, def.nodos[i]);
                    self.emit.fijar_nodo2(i, def.nodos2[i]);
                }
            } else if self.ligado & 1 != 0 && def.nodos[0] >= 0 {
                self.emit.fijar_nodo(i, def.nodos[0]);
            }
        }
        self.emit.ligar_c(def.flags, &def.nodos_c, ev);
        self.emit.refrescar_nodos(ctx);
    }

    /// Un paso de 30 Hz. Devuelve false cuando la tarea acaba.
    pub fn paso(&mut self, c: &Conjunto, def: &DefRanura, ranura: u8, ev: &Eventos, ctx: &Ctx, p: &mut Partes, sueltos: &mut Rafagas) -> bool {
        self.polvo = None;
        self.nodos(def, ev.propio, ctx);
        let con_disparos = self.clase == 2 && c.cabecera().b(0x26) & 0x20 != 0;
        let vuelan = con_disparos && self.disparos_sueltos(c, def, ranura, ev, ctx, sueltos);
        if self.flags & ACABADA != 0 && !vuelan {
            // EftShotTech_Term / EftRushShot_Term: los trazos que sigan se apagan
            let tz = unsafe { &mut *(&raw mut crate::trazos::TRAZOS) };
            self.trazos.iter_mut().filter_map(|t| t.take()).for_each(|id| tz.parar(id));
            self.vivo = false;
            return false;
        }
        if self.clase == 9 { self.mover9(c, def, ev, ctx) } else { self.mover2(c, def, ev, ctx, p) }
        let acaba = ev.propio & 8 != 0;
        if ev.propio & ABORT != 0 {
            if self.flags & FIN == 0 && !acaba {
                self.flags |= MUERE;
            }
            self.flags |= FIN;
        }
        // EftShotTech_UpdateParts corre siempre: los eventos que llegan antes del 2 o el 4 (el agarre de Dr. Gero) también encienden
        let ctx2 = Ctx { escala: self.escala, dir: self.dir, pos: self.pos, ..*ctx };
        let (fin, muere) = (self.flags & FIN != 0, self.flags & MUERE != 0);
        self.emit.mask = (ev.propio >> 1) & 0x3F;
        if self.clase == 2 && c.cabecera().b(0x26) & 0x21 != 0 {
            // los de la fase 4, en la boca (opción 1), y los que son un disparo suelto (0x20), no
            let boca = c.cabecera().b(0x26) & 1 != 0;
            let en_boca = Ctx { dir: self.boca.1, pos: self.boca.0, ..ctx2 };
            let mask = self.emit.mask;
            self.emit.crear_partes_si(c, p, &ctx2, fin, muere,
                &|q| !(con_disparos && diferido(c, q)) && !(boca && q.b(crate::emisor::p::PHASE) == 4));
            if boca {
                self.emit.mask = mask;
                self.emit.crear_partes_si(c, p, &en_boca, fin, muere,
                    &|q| !(con_disparos && diferido(c, q)) && q.b(crate::emisor::p::PHASE) == 4);
            }
        } else {
            self.emit.crear_partes(c, p, &ctx2, fin, muere, u32::MAX);
        }
        if self.flags & FIN != 0 {
            // la clase 9 sigue los pasos de la cabecera (+0x20) tras el final
            self.timer += 1.0;
            if (self.clase != 9 && !vuelan) || self.flags & MUERE != 0 || self.timer >= c.end_frames() {
                self.flags |= ACABADA;
            }
        }
        true
    }

    /// EftShotTech_Start: el punto, en el nodo del evento; la dirección, la de apuntado.
    fn empezar(&mut self, c: &Conjunto, def: &DefRanura, hueco: usize, ctx: &Ctx) {
        let n = if self.flags & PROPIO != 0 { 0x15 } else { def.nodos[hueco] };
        self.inicio = (ctx.nodo)(n).unwrap_or(ctx.pos);
        self.pos = self.inicio;
        self.dir = if self.clase == 2 { self.apuntar(c, ctx) } else { norm(ctx.dir) };
        self.vel = esc(self.dir, def.velocidad);
    }

    /// EftShotTech_CalcDir: la dirección según la cabecera (+0x25).
    fn apuntar(&self, c: &Conjunto, ctx: &Ctx) -> V3 {
        let entre = |a: i32, b: i32| Some(res((ctx.nodo)(b)?, (ctx.nodo)(a)?));
        norm(match c.cabecera().b(0x25) {
            0 => (ctx.nodo_rival)(3).map(|q| res(q, self.pos)),
            1 => entre(0x2E, 3),
            3 => entre(0x22, 0x23),
            4 => entre(0x14, 0x15),
            5 => entre(0x36, 0x36 | crate::emisor::EJE),
            _ => None,
        }.filter(|d| punto(*d, *d) > 1e-6).unwrap_or(ctx.dir))
    }

    /// EftShotTech_UpdateShots y FireShots: con cada evento que el paquete dispara, un proyectil suelto (o la ráfaga de la
    /// definición con el 4) que vive `vida` pasos. Devuelve si queda alguno.
    fn disparos_sueltos(&mut self, c: &Conjunto, def: &DefRanura, ranura: u8, ev: &Eventos, ctx: &Ctx, r: &mut Rafagas) -> bool {
        let (h, yo) = (c.cabecera(), ev.propio);
        // (evento, fase, orden del nodo, hueco)
        const FASES: [(u32, u8, u8, usize); 5] = [(2, 0, 0, 0), (4, 1, 1, 1), (0x10, 3, 2, 3), (0x20, 4, 3, 4), (0x40, 5, 4, 5)];
        if let Some(&(_, fase, orden, hueco)) = FASES.iter().find(|f| yo & f.0 != 0) {
            if h.b(0x27) >> fase & 1 != 0 {
                let (mut escala, mut rapidez) = (self.escala, def.velocidad);
                if fase == 1 && yo & 0x40 != 0 {
                    (escala, rapidez) = (escala * 1.2, rapidez * 0.8);
                }
                let boca = h.b(0x26) & 1 != 0 && fase == 4;
                let dir = self.apuntar(c, ctx);
                for _ in 0..if fase == 1 { def.rafaga.max(1) } else { 1 } {
                    let Some(j) = self.disparos.iter().position(|d| d.is_none()) else { break };
                    let pos = (ctx.nodo)(def.nodos[hueco]).unwrap_or(self.pos);
                    let (pos, dir) = if boca { self.boca } else { (pos, dir) };
                    let o = r.crear_suelto(c, def, ranura, &self.emit, self.ligado, self.congelado, (fase, orden), pos, dir, 0.0, escala, rapidez,
                        false, ctx);
                    if let Some(o) = o {
                        r.sin_golpe(o, boca);
                        self.disparos[j] = Some((o, 0.0, false));
                    }
                }
            }
        }
        let mut quedan = false;
        for d in self.disparos.iter_mut() {
            let Some((o, t, parado)) = d.as_mut().filter(|d| r.sigue(d.0)) else {
                *d = None;
                continue;
            };
            quedan = true;
            if !*parado {
                if h.b(0x26) & 0x10 != 0 {
                    r.llevar(*o, Some(self.pos));
                }
                if *t >= def.vida {
                    *parado = true;
                    r.parar(*o);
                }
                *t += 1.0;
            }
            if self.flags & FIN != 0 {
                r.parar(*o);
            }
        }
        quedan
    }

    /// EftShotTech_Update (clase 2): cabecera +0x21 bit 0 apunta al rival, +0x22 la forma de moverse, +0x26 opciones.
    fn mover2(&mut self, c: &Conjunto, def: &DefRanura, ev: &Eventos, ctx: &Ctx, p: &mut Partes) {
        let h = c.cabecera();
        let (apunta, tipo, op) = (h.b(0x21) & 1 != 0, h.b(0x22), h.b(0x26));
        let (yo, el) = (ev.propio, ev.victima);
        match self.estado {
            0 => {
                if apunta && tipo == 2 {
                    self.flags |= PROPIO;
                }
                if yo & 2 != 0 {
                    self.empezar(c, def, 0, ctx);
                    self.estado = 1;
                }
                if yo & 4 != 0 || (yo & 0x10 != 0 && op & 4 != 0) {
                    self.empezar(c, def, if yo & 4 != 0 { 1 } else { 3 }, ctx);
                    self.estado = 2;
                }
            }
            1 => {
                if yo & 4 != 0 {
                    self.empezar(c, def, 1, ctx);
                    self.estado = 2;
                }
            }
            2 => {
                match if apunta { tipo } else { 0xFF } {
                    // sin el bit 0 de +0x21 el punto se queda donde empezó
                    0xFF => {}
                    // EftShotTech_MoveStraight
                    0 => {
                        if self.fase == 0 {
                            self.pos = if op & 2 != 0 { (ctx.nodo_rival)(3).unwrap_or(self.pos) } else { sum(self.pos, self.vel) };
                            self.fase = (el & 0x40 != 0) as u8;
                        }
                    }
                    // EftShotTech_MoveFromTarget
                    1 => {
                        let sitio = |q: V3| {
                            let (Some(a), Some(b)) = ((ctx.nodo_rival)(0x11), (ctx.nodo)(0x11)) else { return q };
                            sum(a, esc(norm(res(b, a)), h.f(0x28)))
                        };
                        if self.fase == 0 {
                            self.pos = sum(self.pos, self.vel);
                            if op & 8 == 0 || yo & 0x10 != 0 {
                                self.pos = sitio(self.pos);
                                self.fase = 1;
                            }
                        } else if self.fase == 1 {
                            self.pos = sitio(self.pos);
                            if yo & 0x20 != 0 {
                                self.flags |= CRECE;
                            }
                            if self.flags & CRECE != 0 {
                                self.escala = (self.escala + 0.05).min(2.0);
                            }
                            self.fase += (el & 0x40 != 0) as u8;
                        }
                    }
                    // EftShotTech_MoveAimed: 30 más allá del rival; tras el evento 0x10, hacia el nodo 0x1F propio
                    _ => {
                        if yo & 0x10 != 0 {
                            self.fase = 1;
                        }
                        self.inicio = (ctx.nodo)(0x15).unwrap_or(self.inicio);
                        let hasta = if self.fase == 0 { (ctx.nodo_rival)(3) } else { (ctx.nodo)(0x1F) };
                        if let Some(q) = hasta {
                            let d = res(q, self.inicio);
                            let l = if self.fase == 0 { crate::sqrt(punto(d, d)) + 30.0 }
                                else if def.id == 0x2B4 { 18.0 } else { 30.0 };
                            self.dir = norm(d);
                            self.pos = sum(self.inicio, esc(self.dir, l));
                        }
                    }
                }
                if yo & 8 != 0 {
                    self.flags |= FIN;
                    self.estado = 3;
                }
            }
            _ => {}
        }
        if ev.conectado {
            if op & 0x10 != 0 {
                self.pos = (ctx.nodo)(0x36).unwrap_or(self.pos);
            }
            if op & 0x40 != 0 {
                self.dir = self.apuntar(c, ctx);
                self.vel = esc(self.dir, def.velocidad);
            }
            // EftShotTech_UpdateSubs: como la clase 9
            self.trazos_etapa(def, ev);
            orbe(ev, ctx, p);
            // EftShotTech_UpdateTargetBurst
            if def.flags & 0x400 != 0 && el & 4 != 0 {
                self.polvo = (ctx.nodo_rival)(3).map(|q| (q, ctx.cuerpo[1] * 19.35 * 0.03));
            }
            // EftShotTech_UpdateMuzzle
            if op & 1 != 0 && yo & 0x20 != 0 {
                if let (Some(q), Some(f)) = ((ctx.nodo)(0x36), (ctx.nodo)(0x36 | crate::emisor::EJE)) {
                    self.boca = (q, norm(res(f, q)));
                }
            }
            self.poner_modelo(def, yo, ctx);
        }
    }

    /// EftShotTech_UpdateConnected: entre los eventos 0x10 y 0x20 el modelo va en el nodo 0x36, vuelto según la dirección;
    /// después se queda donde estaba.
    fn poner_modelo(&mut self, def: &DefRanura, yo: u32, ctx: &Ctx) {
        if def.flags & 0x20000 == 0 {
            return;
        }
        if yo & 0x10 != 0 {
            self.flags |= CON_MODELO;
        }
        if yo & 0x20 != 0 {
            self.flags &= !CON_MODELO;
        }
        if let (true, Some(q)) = (self.flags & CON_MODELO != 0, (ctx.nodo)(0x36)) {
            let d = self.dir;
            let m = rot_y(&rot_x(&IDENT, asin(d[1].clamp(-1.0, 1.0))), crate::batalla::atan2(d[0], d[2]));
            self.modelo = Some((m.map(|f| esc(f, self.escala)), q));
        }
    }

    /// EftRushShot_UpdateStageFx (eft_k.c:2104), ya enganchado: el bit 0x80 de la víctima arranca el campo de trazos de
    /// la etapa siguiente (tipo, ángulo y color de la definición) y el 0x100 para el último.
    fn trazos_etapa(&mut self, def: &DefRanura, ev: &Eventos) {
        let tz = unsafe { &mut *(&raw mut crate::trazos::TRAZOS) };
        if ev.victima & 0x80 != 0 {
            let i = self.etapa as usize;
            if i < 8 {
                let tipo = def.trazos[i] as i32;
                if tipo >= 0 {
                    // EftMath_WrapAngle: a (−π, π]
                    let mut a = def.trazos_ang[i] * 3.14159265 / 180.0;
                    while a > 3.14159265 {
                        a -= 6.2831853;
                    }
                    while a <= -3.14159265 {
                        a += 6.2831853;
                    }
                    self.trazos[i] = tz.empezar(ev.lado, tipo, def.trazo_color as i32, a);
                    self.con_trazo = true;
                }
            }
            self.etapa = self.etapa.saturating_add(1);
        }
        if ev.victima & 0x100 != 0 {
            let i = (self.etapa as usize).saturating_sub(1).min(7);
            if self.con_trazo {
                if let Some(id) = self.trazos[i].take() {
                    tz.parar(id);
                }
                self.con_trazo = false;
            }
        }
    }

    /// EftRushShot_Update (clase 9): vuela hasta que la secuencia conecta; entonces se queda en la mano (nodo 0x36).
    fn mover9(&mut self, c: &Conjunto, def: &DefRanura, ev: &Eventos, ctx: &Ctx) {
        let yo = ev.propio;
        self.sujeta = self.sujeta.saturating_sub(1);
        if self.sujeta == 0 {
            self.antes = self.pos;
        }
        if ev.conectado && !self.unido {
            self.unido = true;
            self.emit.marcar_fase6(c);
        }
        if self.unido {
            self.trazos_etapa(def, ev);
        }
        match self.estado {
            0 => {
                if yo & 6 != 0 {
                    self.empezar(c, def, if yo & 4 != 0 { 1 } else { 0 }, ctx);
                    (self.estado, self.fase) = (if yo & 4 != 0 { 2 } else { 1 }, 0);
                }
            }
            1 => {
                if yo & 4 != 0 {
                    self.empezar(c, def, 1, ctx);
                    (self.estado, self.fase) = (2, 0);
                }
            }
            2 if self.sujeta > 0 && !self.unido => {}
            2 if !self.unido => {
                // un paso quieta tras salir (EftTask.step 1), como EftBlast
                if self.fase == 0 {
                    self.fase = 1;
                } else if def.flags & 2 == 0 {
                    if def.giro > 0.0 {
                        self.dir = perseguir(self.pos, self.dir, ctx, self.rapidez, def.giro);
                    }
                    self.pos = sum(self.pos, esc(self.dir, self.rapidez));
                }
                let h = c.cabecera();
                if h.b(0x21) & 4 != 0 {
                    rampa(&mut self.w2, &mut self.t2, (h.f(0x2C), h.f(0x30), h.f(0x34), h.f(0x38), h.f(0x3C), 0.0), false);
                    self.rapidez = self.w2 * def.escala;
                }
            }
            _ => {}
        }
        if self.unido && self.estado < 3 {
            self.pos = if def.id == 0x19D { (ctx.nodo_rival)(3) } else { (ctx.nodo)(0x36) }.unwrap_or(self.pos);
        }
        if yo & 8 != 0 && self.estado < 3 {
            self.flags |= FIN;
            self.estado = 3;
        }
    }
}

/// EftShotTech_UpdateAuraBall: el evento 0x100 del luchador crea la estela del orbe entre sus manos (nodos 10 y 14) y el
/// 0x200 la quita.
fn orbe(ev: &Eventos, ctx: &Ctx, p: &mut Partes) {
    let o = unsafe { &mut *(&raw mut crate::orbe::ORBES) };
    let l = ev.lado as usize & 1;
    if ev.propio & 0x100 != 0 && !o.de[l].vivo {
        o.empezar(l, ctx.cuerpo[0]);
    }
    if ev.propio & 0x200 != 0 {
        o.matar(l, p);
    } else if o.de[l].vivo {
        let n = |k: i32| (ctx.nodo)(k).unwrap_or(ctx.pos);
        o.paso(l, esc(sum(n(10), n(14)), 0.5), [n(0x2E), n(3)], p);
    }
}
