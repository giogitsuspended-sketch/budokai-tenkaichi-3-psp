//! Ki blasts con los efectos del juego (EftKiBlast, src/battle/eft_r.c): dos listas por luchador, la 1 (ki blast de
//! tipo 0, 20 tareas, conjunto r5[3]) y la 2 (los demás tipos, 10 tareas, r5[4]); el archivo `c<pers>_kb.bin` trae
//! los dos conjuntos anidados con la cabecera en su entrada 1 (EftKiBlastMgr_Init). Cada ki blast es una instancia
//! del conjunto que vuela desde el nodo del evento de disparo, publica cada paso su registro de golpe (dos esferas:
//! la posición y la anterior) y, cuando la pasada de golpes le dice que acabó, se para en el punto y corre su final.
//!
//! Orden de un paso (como tecnicas.rs): el PostUpdate de lo que devolvió la pasada de golpes del paso anterior y
//! luego el Update.
//!
//! Diferencias: fijado al lanzar = `Ctx::nodo_rival(0x11)` existe (BtlCharApi_IsLockedOn); la persecución es la de
//! tecnicas.rs (EftAim_Home sin el movimiento del rival); el desvío y el reflejo (EftKiBlast_Turn) los pide la batalla
//! con su dirección (`Batalla::dir_desvio`); EftEmit_UpdateAlive no se porta (solo limpia asas muertas, que
//! el port ya trata como libres); BtlChar_TestMemberUnk70 (cambia el tipo por el nivel) no se porta.
//!
//! Los tipos 2 a 5 (objeto, bombas y discos) van aparte: kb_sueltos.rs. Aquí está también el brillo de la mano al cargar
//! un ki blast (EftBlastCharge, eft_r.c), que usa los emisores de la fase 0 del conjunto de la lista 2.

use crate::absorber::Absorber;
use crate::batalla::ResKb;
use crate::kb_sueltos::{self, Sueltos};
use crate::emisor::{Conjunto, Ctx, Instancia, Partes};
use crate::impacto::Peticion;
use crate::ptcl::{esc, sum, V3};

const LISTA1: usize = 20;
const LISTA2: usize = 10;
const TOTAL: usize = LISTA1 + LISTA2;

// EFT_KIBLAST_* (include/battle/eft_r.h)
const STARTED: u32 = 0x0001;
const MOVED: u32 = 0x0002;
const HOMING: u32 = 0x0004;
const DEFLECTED: u32 = 0x0008;
const ENDING: u32 = 0x0010;
const ENDED: u32 = 0x0020;
const KILL: u32 = 0x0040;
const STOPPED: u32 = 0x0100;
const WIDTH2: u32 = 0x0800;

/// El bloque de lanzamiento (EftRArg de BtlFx_FireKiBlast, 0x50 bytes) en lo que usa el efecto. Unidades del juego
/// por paso de 1/30 s.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lanzamiento {
    /// Dirección (sin normalizar aquí, como EftKiBlast_Init).
    pub dir: V3,
    /// Nodo del modelo del evento de disparo (BtlObjAnim_MaskToNode del argumento del evento 4).
    pub nodo: i32,
    /// Tipo del registro de ki blast (BtlKiBlastData +0x02): 0 a la lista 1, los demás a la 2.
    pub tipo: u8,
    /// Vida en pasos (BtlKiBlast_GetFrames).
    pub vida: i32,
    /// Unidades por paso (BtlKiBlast_GetSpeed) y giro por paso (BtlKiBlast_GetTurnRate).
    pub velocidad: f32,
    pub giro: f32,
    /// BtlKiBlastData +0x28.
    pub radio: f32,
    /// Hueco del disparo en la batalla (`Batalla::proyectiles`) y su número de serie: el registro y el resultado
    /// se emparejan con el proyectil por los dos.
    pub hueco: u8,
    pub serie: u16,
    /// EftRArg.canHit (1 en BtlFx_FireKiBlast).
    pub golpea: bool,
    /// EftRArg.level (BtlKiBlast_GetCurrentKind): con el que choca contra otro ki blast (combate/lucha.rs).
    pub nivel: u8,
    /// BtlKiBlastData +0x03: el color de un disco.
    pub paleta: u8,
}

/// El registro de golpe de un ki blast en un paso (EftKiBlast_AddHitRecord): esferas en `pos` y `prev`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegistroKb {
    pub hueco: u8,
    pub serie: u16,
    pub pos: V3,
    pub prev: V3,
    pub radio: f32,
    pub nivel: u8,
    /// Desviado o devuelto: es del rival de quien lo disparó (EftRArg.objId cambiado).
    pub ajeno: bool,
    /// Una bomba que ya explotó (rec->unk54): solo cuenta contra los luchadores.
    pub explota: bool,
}

/// EftBlastCharge: el brillo del nodo por el que saldrá el ki blast que se está cargando.
#[derive(Clone, Copy)]
struct Brillo {
    vivo: bool,
    nuevo: bool,
    acaba: bool,
    nodo: i32,
    pos: V3,
    escala: f32,
    emit: Instancia,
}

/// EftKiBlast (eft_r.h) y su tarea.
#[derive(Clone, Copy)]
struct Kb {
    vivo: bool,
    lista: u8,
    flags: u32,
    pos: V3,
    prev: V3,
    dir: V3,
    radius: f32,
    life: i32,
    speed: f32,
    turn: f32,
    golpea: bool,
    end_timer: f32,
    end_frames: f32,
    emit: Instancia,
    // EftEmitState.trailWidth: el ki blast no la avanza (sigue en width0 de la cabecera)
    trail_w: f32,
    hueco: u8,
    serie: u16,
    // EftRTask.hit / pos de la pasada de golpes (solo los finales: EFT_R_HIT_END)
    fin: Option<V3>,
    // creada en este paso: su primer Update va antes de cualquier PostUpdate (que borra la máscara 2 de Init)
    nuevo: bool,
    // EftRArg.type (el registro de golpe lo lleva en atk->unk1A: elige el impacto)
    tipo: u8,
    nivel: u8,
    // EftRArg.life y objId ^ srcId; lo que pidió el luchador que lo desvía o lo devuelve (EFT_R_HIT_TURN): el punto,
    // la dirección y si es devuelto (EFT_R_HIT_REFLECT)
    vida0: i32,
    ajeno: bool,
    giro: Option<(V3, V3, bool)>,
}

const KB0: Kb = Kb { vivo: false, lista: 1, flags: 0, pos: [0.0; 3], prev: [0.0; 3], dir: [0.0, 0.0, 1.0], radius: 0.0,
    life: 0, speed: 0.0, turn: 0.0, golpea: false, end_timer: 0.0, end_frames: 0.0, emit: Instancia::nuevo(),
    trail_w: 0.0, hueco: 0, serie: 0, fin: None, nuevo: false, tipo: 0, nivel: 0, vida0: 0,
    ajeno: false, giro: None };

/// Los ki blasts de un luchador (las dos listas de EftKiBlastMgr y sus conjuntos).
pub struct KiBlasts {
    conj: [Option<Conjunto>; 2],
    kb: [Kb; TOTAL],
    regs: [Option<RegistroKb>; TOTAL],
    // impactos pedidos por la pasada de golpes (EftHit_SpawnImpacts), para quien tiene los impactos
    imp: [Option<Peticion>; TOTAL],
    /// Los de los tipos 2 a 5.
    pub sueltos: Sueltos,
    brillo: Brillo,
    /// El brillo de absorber (absorber.rs); `fuego`: la animación de este luchador pasó por un evento 0x400.
    pub absorber: Absorber,
    pub fuego: bool,
}

impl Kb {
    /// EftKiBlast_Init.
    fn iniciar(c: &Conjunto, l: &Lanzamiento, lista: u8, ctx: &Ctx) -> Kb {
        let mut w = KB0;
        w.vivo = true;
        w.lista = lista;
        w.nuevo = true;
        let o = (ctx.nodo)(l.nodo).unwrap_or(ctx.pos);
        w.pos = o;
        w.prev = (ctx.nodo)(0x11).unwrap_or(o);
        w.dir = l.dir;
        w.radius = l.radio;
        w.life = l.vida;
        w.vida0 = l.vida;
        w.speed = l.velocidad;
        w.turn = l.giro;
        w.golpea = l.golpea;
        w.hueco = l.hueco;
        w.serie = l.serie;
        w.tipo = l.tipo;
        w.nivel = l.nivel;
        let h = c.cabecera();
        if h.b(0x21) & 4 != 0 {
            // EftEmit_HasWidth2: la velocidad pasa a width2 del estado, que aún vale 0 (se inicia después)
            w.speed = 0.0;
            w.flags |= WIDTH2;
        }
        w.emit.iniciar(c);
        w.trail_w = h.f(0x08); // EftEmit_InitState: trailWidth = width0
        w.emit.mask |= 2;
        w.emit.fijar_nodo(1, l.nodo); // EftEmit_SetNode(&nodes, 1, arg->node)
        w.end_frames = c.end_frames();
        if (ctx.nodo_rival)(0x11).is_some() {
            w.flags |= HOMING; // BtlCharApi_IsLockedOn
        }
        w
    }

    fn ctx_propio<'a>(&self, ctx: &Ctx<'a>) -> Ctx<'a> {
        // EftEmit_Spawn(..., &pose.pos, &pose.dir, ..., radius)
        Ctx { escala: self.radius, dir: self.dir, pos: self.pos, ..*ctx }
    }

    /// EftKiBlast_PostUpdate con lo que dejó la pasada de golpes del paso anterior: EFT_R_HIT_END o EFT_R_HIT_TURN
    /// (EftKiBlast_Turn: otra dirección y otro dueño; el desviado deja de perseguir y no se vuelve a girar, el devuelto
    /// empieza otra vez su vida).
    fn post(&mut self, c: &Conjunto, ctx: &Ctx, p: &mut Partes) {
        self.emit.mask = 0;
        if let Some(q) = self.fin.take() {
            self.life = 0;
            self.flags |= ENDING;
            if self.flags & STOPPED == 0 {
                self.pos = q;
            }
            let cx = self.ctx_propio(ctx);
            self.emit.refrescar_nodos(&cx);
            self.emit.crear_partes_reinicio(c, p, &cx);
            if self.flags & STOPPED == 0 {
                self.emit.acabar_estela(c);
            }
            self.flags |= STOPPED;
        } else if let Some((q, dir, devuelto)) = self.giro.take() {
            if self.flags & DEFLECTED == 0 {
                self.pos = q;
                self.dir = dir;
                self.ajeno = !self.ajeno;
                if devuelto {
                    self.life = self.vida0;
                } else {
                    self.flags = (self.flags & !HOMING) | DEFLECTED;
                }
                let cx = self.ctx_propio(ctx);
                self.emit.refrescar_nodos(&cx);
                self.emit.crear_partes_reinicio(c, p, &cx);
                self.emit.acabar_estela(c);
            }
        }
    }

    /// EftKiBlast_Update; devuelve el registro de golpe del paso. `parado`: BtlScene_IsEffectStopped.
    fn actualizar(&mut self, c: &Conjunto, parado: bool, ctx: &Ctx, p: &mut Partes) -> Option<RegistroKb> {
        let mut reg = None;
        if !parado {
            if self.flags & STOPPED == 0 {
                if self.flags & HOMING != 0 {
                    self.dir = if self.ajeno {
                        // EftAim_Home(arg->objId): al rival del nuevo dueño, el que lo disparó (sin lo que se mueve)
                        let blanco = |n: i32| if n == crate::emisor::MOV_RIVAL { None } else { (ctx.nodo)(n) };
                        let cx = Ctx { nodo_rival: &blanco, ..*ctx };
                        crate::tecnicas::perseguir(self.pos, self.dir, &cx, self.speed, self.turn)
                    } else {
                        crate::tecnicas::perseguir(self.pos, self.dir, ctx, self.speed, self.turn)
                    };
                }
                if self.flags & STARTED != 0 {
                    if self.flags & MOVED != 0 {
                        self.prev = self.pos;
                    }
                    if self.flags & ENDING == 0 {
                        self.pos = sum(self.pos, esc(self.dir, self.speed));
                    }
                    self.flags |= MOVED;
                }
                self.flags |= STARTED;
            }
            self.life -= 1;
            if self.life <= 0 {
                self.flags |= ENDING;
            }
            // EftKiBlast_SpawnParts (reset 0): GetFlagsFromMask con el final y la máscara de la tarea
            let cx = self.ctx_propio(ctx);
            self.emit.refrescar_nodos(&cx);
            self.emit.crear_partes(c, p, &cx, self.flags & ENDING != 0, false, u32::MAX);
            if self.flags & ENDED != 0 {
                self.flags |= KILL;
            } else if self.flags & ENDING != 0 {
                if self.end_timer >= self.end_frames {
                    self.flags |= ENDED;
                }
                self.end_timer += 1.0;
            } else if self.golpea {
                reg = Some(RegistroKb { hueco: self.hueco, serie: self.serie, pos: self.pos, prev: self.prev,
                    radio: self.radius * self.trail_w, nivel: self.nivel, ajeno: self.ajeno, explota: false });
            }
        }
        if self.flags & KILL != 0 {
            self.vivo = false;
        }
        reg
    }
}

const BRILLO0: Brillo = Brillo { vivo: false, nuevo: false, acaba: false, nodo: 0, pos: [0.0; 3], escala: 1.0,
    emit: Instancia::nuevo() };

impl KiBlasts {
    pub const fn nuevo() -> KiBlasts {
        KiBlasts { conj: [None, None], kb: [KB0; TOTAL], regs: [None; TOTAL], imp: [None; TOTAL],
            sueltos: Sueltos::nuevo(), brillo: BRILLO0, absorber: Absorber::nuevo(), fuego: false }
    }

    /// EftKiBlastMgr_Init de la lista 1 o 2 (None sin paquete: sin ki blasts de efectos).
    #[inline(never)]
    pub fn cargar(&mut self, lista: usize, c: Option<Conjunto>) {
        if (1..=2).contains(&lista) {
            self.conj[lista - 1] = c;
        }
    }

    /// Mata todos (BtlScene_Reset / cambio de personaje); los conjuntos se quedan.
    #[inline(never)]
    pub fn vaciar(&mut self) {
        self.kb = [KB0; TOTAL];
        self.regs = [None; TOTAL];
        self.imp = [None; TOTAL];
        self.sueltos.vaciar();
        self.brillo = BRILLO0;
        self.absorber.vaciar();
    }

    /// ¿Hay conjunto para el tipo de ki blast `tipo`? (lista 1 el tipo 0, la 2 los demás).
    pub fn hay(&self, tipo: u8) -> bool {
        self.conj[if tipo == 0 { 0 } else { 1 }].is_some()
    }

    /// EftKiBlast_Fire + EftKiBlast_Init: false si no hay conjunto o la lista está llena (el juego no hace nada).
    pub fn disparar(&mut self, l: &Lanzamiento, ctx: &Ctx) -> bool {
        let lista = if l.tipo == 0 { 1u8 } else { 2 };
        let Some(c) = self.conj[lista as usize - 1] else { return false };
        let rango = if lista == 1 { 0..LISTA1 } else { LISTA1..TOTAL };
        let Some(w) = self.kb[rango].iter_mut().find(|w| !w.vivo) else { return false };
        *w = Kb::iniciar(&c, l, lista, ctx);
        true
    }

    /// Un paso de 30 Hz (EftKiBlastMgr_Update + las tareas). `parado`: pausa o hit-stop. Las partes las avanza
    /// quien llama.
    pub fn paso(&mut self, parado: bool, ctx: &Ctx, p: &mut Partes) {
        self.regs = [None; TOTAL];
        let mut nr = 0;
        for w in self.kb.iter_mut().filter(|w| w.vivo) {
            let Some(c) = self.conj[w.lista as usize - 1] else {
                w.vivo = false;
                continue;
            };
            if !parado {
                if w.nuevo {
                    w.nuevo = false;
                } else {
                    w.post(&c, ctx, p);
                }
            }
            if let Some(r) = w.actualizar(&c, parado, ctx, p) {
                self.regs[nr] = Some(r);
                nr += 1;
            }
        }
    }

    /// EftBlastCharge_Init: `escala`, la del cuerpo (al menos 0.5).
    fn brillar(&mut self, nodo: i32, escala: f32) {
        if let Some(c) = &self.conj[1] {
            let b = &mut self.brillo;
            *b = Brillo { vivo: true, nuevo: true, nodo, escala: escala.max(0.5), ..BRILLO0 };
            b.emit.iniciar(c);
            b.emit.mask |= 1;
            b.emit.fijar_nodo(0, nodo);
        }
    }

    /// EftBlastCharge_Update y PostUpdate: en el nodo mientras cargue; al dejarlo, el final y se acabó.
    fn paso_brillo(&mut self, cargando: bool, ctx: &Ctx, p: &mut Partes) {
        let b = &mut self.brillo;
        let Some(c) = self.conj[1].as_ref().filter(|_| b.vivo) else {
            b.vivo = false;
            return;
        };
        if !core::mem::take(&mut b.nuevo) {
            b.emit.mask = 0;
        }
        b.pos = (ctx.nodo)(b.nodo).unwrap_or(b.pos);
        let cx = Ctx { escala: b.escala, dir: ctx.dir, pos: b.pos, ..*ctx };
        b.emit.refrescar_nodos(&cx);
        b.emit.crear_partes(c, p, &cx, b.acaba, false, u32::MAX);
        if !cargando {
            b.emit.crear_partes(c, p, &cx, true, false, u32::MAX);
            b.vivo = false;
        }
    }

    /// Los registros de golpe del último paso.
    pub fn registros(&self) -> impl Iterator<Item = RegistroKb> + '_ {
        self.regs.iter().flatten().copied()
    }

    /// La pasada de golpes: el ki blast del disparo (`hueco`, `serie`) acabó en `pos` (`luchador`: golpe o guardia; si
    /// no, el escenario). Pide su impacto como EftHit_SpawnBlastImpact (una vez por tarea, EFT_TASK_IMPACT_DONE):
    /// explosión 0 con escala 1, o la 1 con 0.6 si el tipo del registro es 1; sube 0.2 sobre un luchador y 1.0 en el
    /// escenario; dirección = posición − anterior del último registro. EftGndDust (EFT_HIT_FLAG_GROUND) no se porta.
    #[inline(never)]
    pub fn resultado(&mut self, hueco: u8, serie: u16, pos: V3, luchador: bool) {
        // (un suelto en el escenario sin normal es que se salía de él)
        let r = if luchador { kb_sueltos::Resultado::Luchador } else { kb_sueltos::Resultado::Fuera };
        if self.sueltos.resultado(hueco, serie, pos, r) {
            return;
        }
        let Some(w) = self.kb.iter_mut().find(|w| w.vivo && w.hueco == hueco && w.serie == serie) else { return };
        if w.fin.is_none() && w.flags & STOPPED == 0 {
            let (id, escala) = if w.tipo == 1 { (1, 0.6) } else { (0, 1.0) };
            let d = [w.pos[0] - w.prev[0], w.pos[1] - w.prev[1], w.pos[2] - w.prev[2]];
            let q = Peticion { grupo: 1, id, pos, dir: d, escala, subida: if luchador { 0.2 } else { 1.0 } };
            if let Some(x) = self.imp.iter_mut().find(|x| x.is_none()) {
                *x = Some(q);
            }
        }
        w.fin = Some(pos);
    }

    /// El luchador al que llegó lo desvía o lo devuelve (EFT_R_HIT_DEFLECT / REFLECT) en `pos`: sale hacia `dir`.
    pub fn girar(&mut self, hueco: u8, serie: u16, pos: V3, dir: V3, devuelto: bool) {
        if self.sueltos.resultado(hueco, serie, pos, kb_sueltos::Resultado::Girado(dir, devuelto)) {
            return;
        }
        if let Some(w) = self.kb.iter_mut().find(|w| w.vivo && w.hueco == hueco && w.serie == serie) {
            w.giro = Some((pos, dir, devuelto));
        }
    }

    /// Perdió un choque contra otro disparo (EFT_TASK_LOST_CLASH: EftDet_ClashPass): acaba en `pos` con la explosión
    /// del último caso de EftHit_SpawnBlastImpact (escala 1, subida 0.5; el conjunto 1 si su tipo es 1).
    ///
    /// true si es una bomba: sigue su camino, pero ya no golpea a nadie.
    pub fn choco(&mut self, hueco: u8, serie: u16, pos: V3) -> bool {
        if self.sueltos.resultado(hueco, serie, pos, kb_sueltos::Resultado::Choque) {
            return self.sueltos.es_bomba(hueco, serie);
        }
        let Some(w) = self.kb.iter_mut().find(|w| w.vivo && w.hueco == hueco && w.serie == serie) else { return false };
        if w.fin.is_none() && w.flags & STOPPED == 0 {
            let d = [w.pos[0] - w.prev[0], w.pos[1] - w.prev[1], w.pos[2] - w.prev[2]];
            let q = Peticion { grupo: 1, id: (w.tipo == 1) as i32, pos, dir: d, escala: 1.0, subida: 0.5 };
            if let Some(x) = self.imp.iter_mut().find(|x| x.is_none()) {
                *x = Some(q);
            }
        }
        w.fin = Some(pos);
        false
    }

    /// Siguiente impacto pedido (para `impacto::Impactos::lanzar`).
    #[inline(never)]
    pub fn tomar_impacto(&mut self) -> Option<Peticion> {
        self.imp.iter_mut().find_map(|x| x.take())
    }

    /// Un paso de 30 Hz unido a la batalla (main.rs y el simulador): devuelve a cada ki blast lo que dio la pasada de
    /// golpes, crea los disparos del cuadro (BtlFx_FireKiBlast → EftKiBlast_Fire, aunque los efectos estén parados),
    /// avanza y deja en `efe` el registro de cada hueco en coordenadas del port ((x, −y, −z) × 0.1). Una lista llena
    /// descarta el disparo como el juego: su proyectil no tiene registro y no golpea.
    #[inline(never)] // fuera del bucle principal, que roza el tamaño máximo de una función en MIPS
    pub fn paso_con_batalla(&mut self, efe: &mut crate::batalla::EfeTec, parado: bool, ctx: &Ctx, p: &mut Partes) {
        let juego = |q: V3| [q[0] * 10.0, -q[1] * 10.0, -q[2] * 10.0];
        let port = |q: V3| [q[0] * 0.1, -q[1] * 0.1, -q[2] * 0.1];
        if !parado {
            for (i, r) in efe.kb_res.iter_mut().enumerate() {
                if let Some((serie, q, res)) = r.take() {
                    match res {
                        ResKb::Escenario => self.resultado(i as u8, serie, juego(q), false),
                        ResKb::Absorbido => {
                            let q = juego(q);
                            if self.sueltos.resultado(i as u8, serie, q, kb_sueltos::Resultado::Fuera) {
                                continue;
                            }
                            let suyo = |w: &&mut Kb| w.vivo && w.hueco == i as u8 && w.serie == serie;
                            if let Some(w) = self.kb.iter_mut().find(suyo) {
                                w.fin = Some(q);
                            }
                        }
                        ResKb::Rebote(n) => {
                            let r = kb_sueltos::Resultado::Escenario([n[0], -n[1], -n[2]]);
                            self.sueltos.resultado(i as u8, serie, juego(q), r);
                        }
                        ResKb::Luchador => self.resultado(i as u8, serie, juego(q), true),
                        ResKb::Girado(d, devuelto) => {
                            self.girar(i as u8, serie, juego(q), [d[0], -d[1], -d[2]], devuelto)
                        }
                    }
                }
            }
        }
        for (i, l) in efe.kb_lanz.iter_mut().enumerate() {
            let Some(l) = l.take() else { continue };
            let d = l.dir;
            let l = Lanzamiento {
                dir: [d[0], -d[1], -d[2]],
                nodo: l.nodo as i32,
                tipo: l.tipo,
                vida: (l.tiempo * 30.0) as i32, // BtlKiBlast_GetFrames
                // BtlKiBlast_GetSpeed: speed × 10 × BTL_KMH_PER_FRAME (sin objetos que la cambien)
                velocidad: l.vel * 10.0 * 1000.0 / 3600.0 / 30.0,
                giro: l.giro / 30.0 * 3.14159265 / 180.0, // BtlKiBlast_GetTurnRate
                radio: l.radio,
                hueco: i as u8,
                serie: l.serie,
                golpea: true, // BtlFx_FireKiBlast: unk38 = 1
                nivel: l.nivel,
                paleta: l.paleta,
            };
            if self.sueltos.hay(l.tipo) {
                self.sueltos.disparar(&l, efe.kb_altura, ctx);
            } else {
                self.disparar(&l, ctx);
            }
        }
        if let Some(c) = efe.kb_carga.take() {
            // BtlFx_SpawnHitSparkReq17: el objeto, la bomba y el disco que sale del nodo no enseñan nada al cargar
            match c.tipo {
                kb_sueltos::OBJETO | kb_sueltos::BOMBA | kb_sueltos::DISCO_NODO => {}
                kb_sueltos::DISCO_MANO if self.sueltos.hay(c.tipo) => {
                    self.sueltos.sostener(c.nodo as i32, c.paleta, efe.kb_altura, ctx);
                }
                _ => self.brillar(c.nodo as i32, efe.kb_altura / 19.35),
            }
        }
        self.paso(parado, ctx, p);
        if !parado {
            self.paso_brillo(efe.kb_cargando, ctx, p);
            self.absorber.paso(core::mem::take(&mut efe.come), core::mem::take(&mut efe.chupa), self.fuego, ctx, p);
        }
        efe.kb_hay = [self.hay(0), self.hay(1)];
        efe.kb_sueltos = self.sueltos.tipos();
        if parado {
            return;
        }
        efe.kb_explota = 0;
        self.sueltos.rival = efe.kb_rival.map(juego);
        let (regs, mut nr) = (&mut self.regs, 0);
        self.sueltos.paso(false, efe.kb_cargando, ctx, &mut |r| {
            nr = (nr..TOTAL).find(|&k| regs[k].is_none()).unwrap_or(TOTAL);
            if nr < TOTAL {
                regs[nr] = Some(r);
            }
            if r.explota {
                efe.kb_explota |= 1 << (r.hueco & 7);
            }
        });
        efe.kb_reg = [None; 4];
        for r in self.registros() {
            if let Some(x) = efe.kb_reg.get_mut(r.hueco as usize) {
                *x = Some((r.serie, port(r.pos), port(r.prev), r.radio * 0.1));
            }
        }
    }

    /// Ki blasts vivos.
    pub fn vivos(&self) -> usize {
        self.kb.iter().filter(|w| w.vivo).count()
    }

    /// Posición del ki blast del disparo (pruebas).
    pub fn pos(&self, hueco: u8, serie: u16) -> Option<V3> {
        self.kb.iter().find(|w| w.vivo && w.hueco == hueco && w.serie == serie).map(|w| w.pos)
    }

    /// El conjunto de una lista, o el de absorber (3) (hojas de texturas del dibujo).
    pub fn conjunto(&self, lista: usize) -> Option<&Conjunto> {
        if lista == 3 {
            return self.absorber.conj.as_ref();
        }
        self.conj.get(lista.wrapping_sub(1))?.as_ref()
    }
}
