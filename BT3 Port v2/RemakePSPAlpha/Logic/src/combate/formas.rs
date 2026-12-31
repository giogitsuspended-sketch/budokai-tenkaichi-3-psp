//! Los cambios de forma: las cinco transformaciones (0xEC..0xF0) y las dos fusiones (0xF1 el baile, 0xF2 los pendientes).
//! src/battle/btl_act_h_b.c (BtlAct_TransformA..E y BtlAct_Fusion), btl_act_j.c (BtlAct_CanTransform, CheckTransformInput,
//! CanFuse, CheckFusionInput) y btl_tech_a.c:1349 (los datos de cada personaje, BtlParam +0x98..+0xC5). Es parte de `Batalla`:
//! aquí van las fases, los sitios, los cortes y lo que se pide al bucle principal; él cambia el modelo, las animaciones, los
//! parámetros y las barras (BtlChar_OnModelLoaded) al recibir `Evento::Transformar`.
//!
//! Cada cambio de estado, en la actualización de 30 Hz; el movimiento, en los pasos de 60 Hz (`integrar`).
//!
//! Diferencias: el objeto o el compañero se lee de la tarjeta en el momento (el juego lo espera en 0x20 / 0x17E), y sin los
//! archivos de export_psp_fusion.py la escena dura lo mismo sin sus animaciones ni sus cámaras.

use super::*;

/// Acciones de este archivo.
pub const TR_A: u16 = 0xEC;
pub const TR_B: u16 = 0xED;
pub const TR_C: u16 = 0xEE;
pub const TR_D: u16 = 0xEF;
pub const TR_E: u16 = 0xF0;
pub const BAILE: u16 = 0xF1;
pub const PENDIENTES: u16 = 0xF2;

/// Lo que duran las animaciones de modelo sin su archivo (las de Goku: 385 y 550 fotogramas; la del final, 180).
const LARGO_ESCENA: [f32; 2] = [385.0, 550.0];

/// Una transformación o una fusión que puede pedir el luchador, sin mirar las barras de Blast.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Cambio {
    /// La forma nueva, en las del personaje (`modelo::personajes`).
    pub forma: u8,
    /// Su número en el juego (BtlParam_GetSlotId): con él la pide el guion de la historia.
    pub destino: u8,
    /// BtlParam_GetSlotCost / GetCostAE (× 100000).
    pub coste: i32,
    /// La acción: 0xEC..0xF2 (BtlParam_GetSlotA0 / GetUnkB1).
    pub accion: u16,
    /// Tipo de efecto (chr->form.kind): +0xA4, o 5 en una fusión.
    pub tipo: u8,
    /// El objeto que trae la escena (0xEF, 0xF1, 0xF2) y su traje.
    pub objeto: Option<(u8, u8)>,
    /// BtlParam_TestUnkADBit: el traje roto vuelve a estar entero.
    pub entero: bool,
    /// El miembro del equipo con el que se fusiona (chr->form.partner).
    pub socio: Option<u8>,
}

/// Lo que puede pedir ahora: por ranura de transformación (← ↑ → ↓) y de fusión (← ↑ →).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Cambios {
    pub tr: [Option<Cambio>; 4],
    /// BtlParam_GetUnkAC: la de R3 sin dirección (−1, ninguna).
    pub defecto: i8,
    /// BtlParam_CountSlots.
    pub ranuras: u8,
    pub fu: [Option<Cambio>; 3],
}

/// Un miembro del equipo, para las fusiones: su personaje de ahora, su traje y si vive; `None`, ya no está (o es el que pelea).
pub type Socio = Option<(u32, u8, bool)>;

/// BtlAct_CanTransform y BtlAct_CanFuse menos las barras. `charas`, las formas del personaje (BattleSide_IsCharaUsable);
/// `luna`, BtlStage_HasMoon.
pub fn cambios_de(p: &Params, charas: &[u32], luna: bool, socios: &[Socio]) -> Cambios {
    let forma = |c: u8| charas.iter().position(|&x| x == c as u32).filter(|_| c != 0xFF).map(|i| i as u8);
    let mut r = Cambios { defecto: p.tr_def, ranuras: p.tr_destino.iter().filter(|&&d| d != 0xFF).count() as u8, ..Default::default() };
    for i in 0..4 {
        let Some(f) = forma(p.tr_destino[i]).filter(|_| p.tr_tipo[i] != 3 || luna) else { continue };
        r.tr[i] = Some(Cambio {
            forma: f,
            destino: p.tr_destino[i],
            coste: p.tr_coste[i] as i32 * 100000,
            accion: match p.tr_seq[i] {
                1 => TR_B,
                2 => TR_C,
                3 => TR_D,
                4 => TR_E,
                _ => TR_A,
            },
            tipo: p.tr_tipo[i],
            // (BtlAct_QueueTransform: el traje 2 si el que se transforma es el 0x6A)
            objeto: (p.tr_objeto[i] != 0xFF).then_some((p.tr_objeto[i], if p.chara == 0x6A { 2 } else { 0 })),
            entero: p.tr_ad & 0x10 << i != 0,
            socio: None,
        });
    }
    for i in 0..3 {
        let Some(f) = forma(p.fu_destino[i]) else { continue };
        let accion = match p.fu_seq[i] {
            1 => BAILE,
            2 => PENDIENTES,
            _ => continue,
        };
        // el primero de los cuatro que esté en el equipo; si ha caído, no se busca otro
        let quien = p.fu_socios[i].iter().filter(|&&c| c != 0xFF)
            .find_map(|&c| socios.iter().position(|s| s.is_some_and(|s| s.0 == c as u32)));
        let Some((n, s)) = quien.and_then(|n| socios[n].map(|s| (n, s))).filter(|x| x.1.2) else { continue };
        r.fu[i] = Some(Cambio {
            forma: f,
            destino: p.fu_destino[i],
            coste: p.fu_coste[i] as i32 * 100000,
            accion,
            tipo: 5,
            objeto: (p.fu_objeto[i] != 0xFF).then_some((p.fu_objeto[i], s.1)),
            entero: false,
            socio: Some(n as u8),
        });
    }
    r
}

impl Cambios {
    /// BtlAct_CheckTransformInput: R3 con el stick en (`sx`, `sy`).
    pub fn transformacion(&self, sx: f32, sy: f32) -> Option<Cambio> {
        let mut i = if sy > 0.5 {
            3
        } else if sx < -0.5 {
            0
        } else if sy < -0.5 {
            1
        } else if sx > 0.5 {
            2
        } else {
            self.defecto
        };
        if self.ranuras == 1 && self.defecto >= 0 {
            i = self.defecto;
        }
        *self.tr.get(usize::try_from(i).ok()?)?
    }

    /// La que lleva a ese personaje (BtlCtrl_Transform y BtlCtrl_Fuse).
    pub fn hacia(&self, chara: i32) -> Option<Cambio> {
        self.tr.iter().chain(&self.fu).flatten().find(|c| c.destino as i32 == chara).copied()
    }

    /// BtlAct_CheckFusionInput: R3 mantenido doce actualizaciones con ←, ↑ o →.
    pub fn fusion(&self, sx: f32, sy: f32) -> Option<Cambio> {
        let i = if sx < -0.5 {
            0
        } else if sy < -0.5 {
            1
        } else if sx > 0.5 {
            2
        } else {
            return None;
        };
        self.fu[i]
    }
}

/// El cambio en curso.
#[derive(Clone, Copy, Debug)]
pub struct EnCambio {
    pub c: Cambio,
    /// chr->actionFrame y work[2], en actualizaciones.
    n: i32,
    t: i32,
    /// Primera actualización con la animación (BtlAnim_IsNew).
    nueva: bool,
    /// Ya se ha pedido el modelo nuevo.
    hecho: bool,
    /// BtlChar_SavePlacement: posición, rumbo y vuelo de antes.
    guardado: ([f32; 3], f32, bool),
    /// El objeto: 1 pedido, 2 en memoria. Su animación (anim − 0x19E) y su fotograma.
    objeto: u8,
    objeto_anim: Option<(usize, f32)>,
    /// DemoCam_PlayCharAnim0..2: cuál y su tiempo.
    camara: Option<(u8, f32)>,
    /// Donde está el objeto del luchador (sin la raíz de la animación) desde la última colocación.
    base: ([f32; 3], f32),
}

impl EnCambio {
    pub const NADA: EnCambio = EnCambio {
        c: Cambio { forma: 0, destino: 0, coste: 0, accion: TR_A, tipo: 0, objeto: None, entero: false, socio: None },
        n: 0,
        t: 0,
        nueva: false,
        hecho: false,
        guardado: ([0.0; 3], 0.0, false),
        objeto: 0,
        objeto_anim: None,
        camara: None,
        base: ([0.0; 3], 0.0),
    };
}

impl Batalla {
    /// La acción en curso, 0xEC..0xF2.
    pub fn accion_cambio(&self) -> Option<u16> {
        (self.accion == Accion::Transformacion).then_some(self.cambio.c.accion)
    }

    /// La forma a la que está cambiando, mientras el juego espera su modelo (BtlChange_RequestChara hasta SetReady): el bucle
    /// principal la lee en segundo plano y pone `tr_listo`.
    ///
    /// En las escenas, desde que están en su sitio.
    pub fn forma_pedida(&self) -> Option<usize> {
        self.accion_cambio().filter(|&a| !self.cambio.hecho && (matches!(a, TR_A | TR_B | TR_E) || self.cambio.camara.is_some())).map(|_| self.cambio.c.forma as usize)
    }

    /// El de donde está el luchador, sin escena en el centro.
    pub(super) fn cambio_en_su_sitio(&self) -> bool {
        matches!(self.accion_cambio(), Some(TR_A | TR_B | TR_E))
    }

    /// El cambio que se ha pedido, para `Evento::Transformar`.
    pub fn cambio_pedido(&self) -> Cambio {
        self.cambio.c
    }

    /// El reloj se para desde que se pide el modelo hasta BtlChange_SetDone.
    pub fn reloj_parado(&self) -> bool {
        let c = &self.cambio;
        match self.accion_cambio() {
            Some(TR_D | BAILE | PENDIENTES) => c.n >= 2,
            Some(_) => c.n >= 2 && (!c.hecho || c.nueva),
            None => self.relevo_pide(),
        }
    }

    /// Bit de efecto 0x14: BtlFx_UpdateAura pone el nivel 0 y mata el aura. En las que suben, no mientras suben.
    pub fn aura_apagada(&self) -> bool {
        self.accion_cambio().is_some() && !matches!(self.anim, 0x1F | 0x20 | 0x2B | 0x1A4)
    }

    /// BtlActChange_PushBack: 0xEC empuja el pelo y la ropa hacia atrás en el arranque y el bucle.
    pub fn tr_empuja(&self) -> bool {
        self.accion_cambio() == Some(TR_A) && !self.cambio.hecho
    }

    /// BtlFx_UpdateStageFxRequest: 0xEC pide el bit 0x10 en cada actualización (el tinte del escenario) y 0xEE el 0x11 en el
    /// arranque, que cuenta desde una animación con el atributo 0x200.
    pub fn cambio_oscurece(&self) -> bool {
        match self.accion_cambio() {
            Some(TR_A) => true,
            Some(TR_C) => self.anim == 0x177 && crate::anim::flags_anim(self.anim) & 0x200 != 0,
            _ => false,
        }
    }

    /// El objeto o el compañero que pide la escena, si falta por leer (BtlChange_RequestObject).
    pub fn cambio_objeto(&self) -> Option<(u8, u8)> {
        self.accion_cambio()?;
        self.cambio.c.objeto.filter(|_| self.cambio.objeto == 1)
    }

    pub fn cambio_objeto_listo(&mut self) {
        self.cambio.objeto = 2;
    }

    /// La animación de modelo del objeto (0..7) y su fotograma.
    pub fn cambio_objeto_anim(&self) -> Option<(usize, f32)> {
        self.accion_cambio().and(self.cambio.objeto_anim)
    }

    /// La cámara de la escena (0..2 del archivo de cámaras del personaje) y su tiempo.
    pub fn cambio_camara(&self) -> Option<(u8, f32)> {
        self.accion_cambio().and(self.cambio.camara)
    }

    /// El objeto del luchador (obj->pos y rot.y): el punto de la cámara y del compañero.
    pub fn cambio_base(&self) -> ([f32; 3], f32) {
        self.cambio.base
    }

    /// Fase 0 de las siete.
    pub fn empezar_cambio(&mut self, c: Cambio) {
        self.cambio = EnCambio { c, guardado: (self.pos, self.yaw, self.vuelo), objeto: c.objeto.is_some() as u8, ..EnCambio::NADA };
        // BtlAct_Update termina el corte de la acción anterior al cambiar de acción (ChrCam_EndCut)
        self.cam.terminar_corte();
        self.accion = Accion::Transformacion;
        self.fundido(0.0); // BtlAnim_Play(chr, …, 0.0)
        let anim = match c.accion {
            TR_B => 0x18F,
            TR_D => 0x2B,
            BAILE | PENDIENTES => 0x1F,
            _ => 0x177,
        };
        self.reiniciar_anim(anim);
        self.bucle = false;
        (self.v, self.vy) = (0.0, 0.0);
        // BtlMove_SetHeading(chr, pose->rot.y, 0.0): el rumbo pasa a ser el del modelo; un giro en curso se corta ahí y no se
        // reanuda después
        self.rumbo = self.yaw;
        self.cabeceo = 0.0;
        self.mdir = [sin(self.rumbo), cos(self.rumbo)];
        match c.accion {
            TR_A | TR_E | TR_D => self.corte_propio(4),
            TR_B => self.corte_comun(0),
            BAILE | PENDIENTES => self.corte_comun(1),
            // 0xEE: al centro del escenario, con su cámara
            _ => self.a_escena(self.relevo.centro, false, 0),
        }
        self.linea(&[match c.accion {
            TR_A => b"transformacion 0xEC: inicio" as &[u8],
            TR_B => b"transformacion 0xED: inicio",
            TR_C => b"transformacion 0xEE: inicio",
            TR_D => b"transformacion 0xEF: inicio",
            TR_E => b"transformacion 0xF0: inicio",
            BAILE => b"fusion 0xF1: inicio",
            _ => b"fusion 0xF2: inicio",
        }]);
    }

    /// ChrCam_RequestCut(chr, 0, n): de la tabla del personaje (la de la forma cargada).
    fn corte_propio(&mut self, n: usize) {
        self.corte_tr = Some(n as u8);
    }

    /// ChrCam_RequestCut(chr, 1, n): de la tabla común.
    fn corte_comun(&mut self, n: usize) {
        if let Some(c) = crate::camara_juego::corte_comun(n) {
            self.cam.corte(c, 0.0, None);
        }
    }

    /// Flag 0xF4 / 0xF7 (BtlChar_Place) y la cámara de la escena.
    fn a_escena(&mut self, sitio: ([f32; 3], f32), vuelo: bool, camara: u8) {
        self.colocar_relevo(sitio, vuelo);
        self.cambio.base = sitio;
        self.cambio.camara = Some((camara, 0.0));
        self.cam.terminar_corte();
    }

    /// Flag 0xF5 (BtlChar_PlaceSaved): donde estaba.
    fn a_su_sitio(&mut self) {
        let (pos, yaw, vuelo) = self.cambio.guardado;
        self.colocar_relevo((pos, yaw), vuelo);
    }

    /// BtlChange_IsLoadedFor del modelo nuevo.
    fn forma_leida(&self) -> bool {
        // lo que tardó el disco en esa grabación (laboratorio); sin ella, en cuanto está leída
        let t = match self.tr_esperas[0] {
            0 => true, // el juego esperaba al disco (71 actualizaciones); el usuario las quiere lo más cortas posible (29-12-2026)
            n => self.cambio.t >= n as i32,
        };
        t && self.tr_listo
    }

    /// BtlAnim_Request(chr, `cierre`, 0.0), BtlMember_SubBlast(form.cost) y BtlChange_SetReady.
    fn cambiar_modelo(&mut self, cierre: usize) {
        self.tr_esperas = [self.tr_esperas[1], 0];
        self.blast = (self.blast - self.cambio.c.coste).max(0);
        self.evento = Some(Evento::Transformar(Some(self.cambio.c.forma)));
        self.cambio.hecho = true;
        self.pasar_a(cierre, false);
        self.cambio.t = 0;
    }

    fn pasar_a(&mut self, anim: usize, bucle: bool) {
        self.fundido(0.0);
        self.reiniciar_anim(anim);
        self.bucle = bucle;
        self.cambio.nueva = true;
    }

    /// Lo que quedaría de la animación: `termino`, o el largo de `sin_archivo` si no está.
    fn acaba(&self) -> bool {
        self.termino()
    }

    /// Fases 1 y 2, en cada paso.
    pub(super) fn ejecutar_cambio(&mut self, p: &Params) {
        let a = self.cambio.c.accion;
        self.v = 0.0;
        // BtlMove_BrakeVertical
        self.vy_obj = Some((0.0, 1000.0));
        if self.tick {
            self.cambio.n += 1;
            self.cambio.t += 1;
            // DemoCam_Update: 2 por actualización, y al final se queda en el último; BtlPartner_StepAnim
            if let Some(c) = self.cambio.camara.as_mut() {
                c.1 += 2.0;
            }
            if let Some(o) = self.cambio.objeto_anim.as_mut() {
                o.1 += 2.0;
            }
        }
        let nueva = self.tick && core::mem::take(&mut self.cambio.nueva);
        let primera = self.tick && self.cambio.n == 1;
        match a {
            TR_A | TR_B | TR_E => self.cambio_en_el_sitio(a, primera, nueva),
            TR_C => self.cambio_en_el_centro(primera, nueva),
            TR_D => self.cambio_con_objeto(primera, nueva),
            _ => self.fusion(a, nueva),
        }
        if let Some(n) = self.corte_tr.take() {
            self.cam.corte(p.cortes[n as usize], 0.0, None);
        }
    }

    /// BtlActChange_Finish y la fase 3 de cada una: a neutral. El cambio de acción termina el corte (HOLD: se sostenía en su
    /// último encuadre); con SNAP_END la cámara vuelve a la normal sin interpolar (ChrCam_EndCut).
    fn acabar_cambio(&mut self, vuelve: bool) {
        self.linea(&[b"transformacion: ", crate::registro::num(self.cambio.n as i64 * 100 / 3, &mut [0u8; 24]), b" ms de juego"]);
        self.cam.terminar_corte();
        if vuelve {
            self.a_su_sitio();
        }
        self.cambio.camara = None;
        self.cambio.objeto_anim = None;
        self.poner(Accion::Neutral, self.reposo(), true);
    }

    /// 0xEC, 0xED y 0xF0: donde está.
    fn cambio_en_el_sitio(&mut self, a: u16, primera: bool, nueva: bool) {
        let (bucle, cierre) = if a == TR_B { (0x190, 0x191) } else { (0x178, 0x179) };
        if primera && a != TR_B {
            self.tr_fx |= 1; // BtlChar_SetFxBit(chr, 0)
            self.tr_voz |= 1; // BtlChar_PlayVoice(chr, 0xE)
        }
        if !self.cambio.hecho {
            if self.anim != bucle {
                if self.termino() && self.tr_esperas[0] == 0 && self.forma_leida() {
                    self.cambiar_modelo(cierre); // ya está leída: sin pasar por la espera
                } else if self.termino() {
                    self.pasar_a(bucle, true); // BtlAnim_RequestSubToMain: sin fundido
                    self.cambio.t = 0;
                }
            } else if self.tick && (self.tr_esperas[0] == 0 || self.cambio.t as f32 * 2.0 >= (self.largo / RITMO).max(1.0)) && self.forma_leida() {
                self.cambiar_modelo(cierre);
            }
            if a != TR_B && !self.cambio.hecho && !self.cam.corte_activo() && self.corte_tr.is_none() {
                self.corte_propio(5);
            }
            return;
        }
        if nueva {
            self.tr_voz |= 2; // BtlChar_PlayVoice(chr, 0x22)
            // flag 0xF5: BtlChar_Place lo deja donde empezó, con cam->yaw en su rumbo y el flag 0xCD: la cámara salta al corte 6
            // aunque su tabla no tenga SNAP
            self.a_su_sitio();
            if a != TR_B {
                self.tr_fx |= 2;
                self.corte_propio(6);
            }
        } else if self.tick {
            if a == TR_A && self.cambio.t == 2 {
                self.cam.temblor(5.0, 0.4); // BtlAnim_WasNew
            }
            if a == TR_E {
                // BtlAnim_PassedRatio: temblores al 12 % (si toca el suelo), al 35 % y al 63 %
                let (f0, f1) = (self.f_ant / self.largo.max(1.0), self.f / self.largo.max(1.0));
                for (r, s) in [(0.12, 0.2), (0.35, 0.2), (0.63, 0.1)] {
                    if f0 < r && f1 >= r && (r > 0.2 || !self.vuelo) {
                        self.cam.temblor(5.0, s);
                    }
                }
            }
            if self.anim == cierre && self.termino() {
                if a != TR_B {
                    self.tr_fx |= 4; // BtlChar_SetFxBit(chr, 2)
                }
                self.acabar_cambio(false);
            }
        }
    }

    /// 0xEE: los monos gigantes, en el centro del escenario.
    fn cambio_en_el_centro(&mut self, primera: bool, nueva: bool) {
        self.vy_obj = None; // BtlMove_ApplyGravity
        if primera {
            self.tr_fx |= 1;
        }
        if !self.cambio.hecho {
            // el arranque espera en su último fotograma
            if self.acaba() && self.forma_leida() {
                self.cambiar_modelo(0x179);
            }
        } else if nueva {
            self.tr_fx |= 2;
            self.tr_voz |= 2;
            self.cambio.camara = Some((2, 0.0));
        } else if self.anim == 0x179 && self.termino() {
            self.tr_fx |= 4;
            self.acabar_cambio(true);
        }
    }

    /// 0xEF: Cell. Sube a 800 km/h (0x2B), espera arriba al menos 61 actualizaciones (0x17E) y en el centro absorbe al objeto.
    fn cambio_con_objeto(&mut self, _primera: bool, nueva: bool) {
        match self.anim {
            0x2B => {
                self.vuelo = true;
                self.vy_obj = Some((kmh(800.0), kmh(100.0)));
                if self.termino() {
                    self.pasar_a(0x17E, true);
                    self.cambio.t = 0;
                }
            }
            0x17E => {
                if nueva {
                    self.corte_propio(5);
                    let (c, yaw) = self.relevo.centro;
                    let techo = crate::colision::limites().map_or(12.0, |l| l.1);
                    self.colocar_relevo(([c[0], techo - self.altura * 0.5, c[2]], yaw), true);
                }
                if self.tick && self.cambio.t > 60 && self.cambio.objeto != 1 {
                    self.pasar_a(0x177, false);
                    self.cambio.t = 0;
                }
            }
            0x177 => {
                if nueva {
                    self.a_escena(self.relevo.centro, self.vuelo, 0);
                    self.cambio.objeto_anim = Some((4, 2.0)); // BtlPartner_PlayAnim(chr, 0x1A2) y StepAnim
                    self.tr_fx |= 1;
                }
                if self.acaba() && self.forma_leida() {
                    self.cambiar_modelo(0x179);
                }
            }
            _ => self.cerrar_escena(nueva),
        }
    }

    /// 0xF1 y 0xF2. Sube a 1000 km/h desde la mitad de 0x1F; 0x20 espera en su último fotograma al compañero; luego, los dos en el
    /// centro del escenario.
    fn fusion(&mut self, a: u16, nueva: bool) {
        let sube = Some((kmh(1000.0), 10000.0));
        let escena = if a == BAILE { 0x1A2 } else { 0x1A3 };
        match self.anim {
            0x1F => {
                self.vuelo = true;
                self.vy_obj = if self.progreso() < 0.5 { Some((0.0, 10000.0)) } else { sube };
                if self.termino() {
                    self.pasar_a(0x20, false);
                }
            }
            0x20 => {
                self.vuelo = true;
                if self.f_ant < self.largo - 0.1 {
                    self.vy_obj = sube;
                } else {
                    self.vy_obj = Some((0.0, 10000.0));
                    if self.tick && self.cambio.objeto != 1 {
                        self.pasar_a(escena, false);
                        self.oculto = true; // flag 0xB
                        self.cambio.t = 0;
                    }
                }
            }
            0x1A2 | 0x1A3 => {
                if nueva {
                    self.a_escena(self.relevo.centro, self.vuelo, (a != BAILE) as u8);
                    self.cambio.objeto_anim = Some((escena - 0x19E, 2.0));
                    self.tr_fx |= 1;
                }
                self.oculto = self.cambio.nueva;
                let largo = if self.largo > 1.0 { self.largo } else { LARGO_ESCENA[(a != BAILE) as usize] };
                if self.tick && self.cambio.t as f32 * 2.0 >= largo && self.forma_leida() {
                    self.cambiar_modelo(0x1A4);
                }
            }
            _ => self.cerrar_escena(nueva),
        }
    }

    /// El final de las escenas: 0x179 en 0xEF y 0x1A4 en las fusiones.
    fn cerrar_escena(&mut self, nueva: bool) {
        if nueva {
            self.a_escena(self.relevo.centro, self.vuelo, 2);
            self.cambio.objeto_anim = None; // BtlPartner_Release
            self.tr_fx |= 2;
        } else if self.tick {
            let largo = self.largo.max(1.0);
            // BtlAnim_PassedRatio(chr, 0.3): voz 0x22
            if self.f_ant / largo < 0.3 && self.f / largo >= 0.3 {
                self.tr_voz |= 2;
            }
            if self.termino() {
                self.tr_fx |= 4;
                self.acabar_cambio(true);
            }
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn goku() -> Params {
        // c3 (Goku, End): ↑ SSJ, → SSJ2, ← SSJ3 no son los del disco: solo la forma de la tabla
        let mut p = Params::por_defecto();
        p.tr_destino = [4, 5, 6, 0xFF];
        p.tr_coste = [1, 2, 3, 0];
        p.tr_tipo = [2, 11, 11, 0];
        p.tr_def = 0;
        p.fu_destino = [51, 52, 53];
        p.fu_coste = [3, 4, 4];
        p.fu_seq = [2, 2, 1];
        p.fu_objeto = [34; 3];
        p.fu_socios = [[34, 35, 36, 0xFF]; 3];
        p
    }

    const FORMAS: [u32; 7] = [3, 4, 5, 6, 51, 52, 53];

    #[test]
    fn la_direccion_elige_la_ranura_y_sin_ella_la_de_siempre() {
        let c = cambios_de(&goku(), &FORMAS, false, &[]);
        assert_eq!(c.transformacion(0.0, 0.0).map(|x| x.forma), Some(1));
        assert_eq!(c.transformacion(0.0, -1.0).map(|x| (x.forma, x.coste)), Some((2, 200000)));
        assert_eq!(c.transformacion(1.0, 0.0).map(|x| x.forma), Some(3));
        assert_eq!(c.transformacion(0.0, 1.0), None);
        // sin compañero no hay fusión, y nunca se llega a ella transformándose
        assert_eq!(c.fu, [None; 3]);
        assert!(c.tr.iter().flatten().all(|x| x.forma < 4));
    }

    #[test]
    fn con_una_sola_ranura_vale_cualquier_direccion() {
        let mut p = goku();
        (p.tr_destino, p.tr_def) = ([0xFF, 5, 0xFF, 0xFF], 1);
        let c = cambios_de(&p, &FORMAS, false, &[]);
        assert!([(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)].iter().all(|&(x, y)| c.transformacion(x, y).map(|x| x.forma) == Some(2)));
    }

    #[test]
    fn el_mono_gigante_necesita_la_luna() {
        let mut p = goku();
        p.tr_tipo[0] = 3;
        assert!(cambios_de(&p, &FORMAS, false, &[]).tr[0].is_none());
        assert!(cambios_de(&p, &FORMAS, true, &[]).tr[0].is_some());
    }

    #[test]
    fn la_fusion_pide_un_companero_vivo() {
        let p = goku();
        let c = cambios_de(&p, &FORMAS, false, &[None, Some((7, 0, true)), Some((35, 2, true))]);
        assert_eq!(c.fusion(1.0, 0.0).map(|x| (x.forma, x.accion, x.objeto, x.socio)), Some((6, BAILE, Some((34, 2)), Some(2))));
        assert_eq!(c.fusion(-1.0, 0.0).map(|x| (x.forma, x.accion)), Some((4, PENDIENTES)));
        assert_eq!(c.fusion(0.0, 1.0), None);
        // caído, aunque haya otro que valga detrás
        let c = cambios_de(&p, &FORMAS, false, &[None, Some((34, 0, false)), Some((35, 2, true))]);
        assert_eq!(c.fu, [None; 3]);
    }
}
