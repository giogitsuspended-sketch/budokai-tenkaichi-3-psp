//! El relevo de un equipo: las acciones 0xF3..0xF8 (src/battle/btl_act_h_b.c; BtlAct_SwitchLeave, SwitchArriveWait y
//! SwitchArriveLand cuando lo pide el jugador o la consola; BtlAct_KoSwitchLoad, KoSwitchEnterWait y KoSwitchFlyIn cuando
//! cae uno). Es parte de `Batalla`: el que manda sus fases es el luchador que se va, y a partir de la 0xF4 / 0xF7 ya es el
//! otro, porque el bucle principal ha cambiado modelo, animaciones, parámetros y barras con `Evento::Relevo`.
//!
//! Cada cambio de estado, en la actualización de 30 Hz (`tick`); el movimiento, en los pasos de 60 Hz (`integrar`).

use super::*;
use crate::camara_juego::CorteDef;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FaseRelevo {
    /// 0xF3: cae (0xEE), sube a 1000 km/h (0x2F), desaparece y espera los archivos.
    Sale,
    /// 0xF4: la primera actualización del nuevo, oculto.
    Espera,
    /// 0xF5: aparece (0x2D) y se queda de pie.
    Llega,
    /// 0xF6: el caído, en el suelo, mientras se cargan los archivos del siguiente.
    KoCarga,
    /// 0xF7: el siguiente, oculto, en su punto de entrada.
    KoEspera,
    /// 0xF8: entra volando, cae de pie y a la segunda pide la colocación del principio (flag 0xF9).
    KoVuela,
}

/// Lo que se le pide al bucle principal: bits de efecto (BtlChar_SetFxBit), sonidos comunes y voces de esta actualización.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Pide {
    /// Bit 1: la estela y el aura del dash (4, 0x3A); 2: el polvo al caer (0x35).
    pub fx: u8,
    /// Sonido común (0, ninguno).
    pub comun: u8,
    /// Frase de `BtlChar_PlayVoice`: 0x10 al irse, 0xF al llegar.
    pub voz: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct Relevo {
    pub fase: FaseRelevo,
    /// work[2] y actionFrame.
    t: i32,
    n: i32,
    /// BtlChar_SavePlacement: posición, rumbo y vuelo de antes.
    guardado: ([f32; 3], f32, bool),
    /// BtlChange_IsLoadedFor: lo pone el bucle principal cuando tiene los archivos.
    pub listo: bool,
    /// BtlStage_GetPlace (posición y rumbo) y BtlStage_GetStartPlace de este lado y del otro, del escenario puesto.
    pub centro: ([f32; 3], f32),
    pub inicio: [([f32; 3], f32); 2],
    /// Flag 0xF9: todos a su sitio del principio.
    pub reinicia: bool,
    pub pide: Pide,
}

impl Relevo {
    pub const NADA: Relevo = Relevo {
        fase: FaseRelevo::Sale,
        t: 0,
        n: 0,
        guardado: ([0.0; 3], 0.0, false),
        listo: false,
        centro: ([0.0; 3], 0.0),
        inicio: [([0.0, 0.0, 3.0], PI), ([0.0, 0.0, -3.0], 0.0)],
        reinicia: false,
        pide: Pide { fx: 0, comun: 0, voz: 0 },
    };
}

/// BtlActSwitch_SaveEntryPlacement: el punto de entrada del siguiente, desde el sitio del principio 40 grados hacia arriba y
/// alejándose del otro, hasta el techo del escenario o 30 m, y dentro de su radio. En metros del port (+Y arriba).
pub fn entrada(propio: [f32; 3], otro: [f32; 3], techo: f32, radio: f32) -> ([f32; 3], f32) {
    let (dx, dz) = (propio[0] - otro[0], propio[2] - otro[2]);
    let h = crate::sqrt(dx * dx + dz * dz);
    let g = grados(40.0);
    let d = if h < 0.0001 {
        [0.0, sin(grados(20.0)), -cos(grados(20.0))]
    } else {
        [dx / h * cos(g), sin(g), dz / h * cos(g)]
    };
    let t = ((techo - propio[1]) / d[1]).clamp(0.0, 30.0);
    let mut p = [propio[0] + d[0] * t, propio[1] + d[1] * t, propio[2] + d[2] * t];
    let l = crate::sqrt(p[0] * p[0] + p[2] * p[2]);
    if l > radio {
        p[0] *= radio / l;
        p[2] *= radio / l;
    }
    (p, atan2(d[0], d[2]))
}

impl Batalla {
    /// Un relevo en curso (BtlCtrl_IsSwitching: 0xF3..0xF8).
    pub fn en_relevo(&self) -> bool {
        self.accion == Accion::Relevo
    }

    /// El relevo ha pedido los archivos del siguiente (BtlChange_RequestChara) y los espera.
    pub fn relevo_pide(&self) -> bool {
        self.en_relevo() && matches!(self.relevo.fase, FaseRelevo::Sale | FaseRelevo::KoCarga) && self.relevo.n > 0
    }

    fn entrar_relevo(&mut self, fase: FaseRelevo, anim: usize, bucle: bool) {
        self.cam.terminar_corte();
        self.accion = Accion::Relevo;
        (self.relevo.fase, self.relevo.t, self.relevo.n) = (fase, 0, 0);
        self.fundido(0.0);
        self.reiniciar_anim(anim);
        self.bucle = bucle;
        (self.v, self.vy) = (0.0, 0.0);
    }

    /// BtlChar_Place: en un sitio, parado, con la cámara a su espalda.
    pub(super) fn colocar_relevo(&mut self, (pos, yaw): ([f32; 3], f32), vuelo: bool) {
        (self.pos, self.yaw, self.rumbo, self.vuelo) = (pos, yaw, yaw, vuelo);
        (self.pos_ini, self.libre) = (pos, pos);
        (self.recorte, self.hecho, self.impulso) = ([0.0; 2], [0.0; 2], [0.0; 2]);
        self.mdir = [sin(yaw), cos(yaw)];
        self.cabeceo = 0.0;
        self.raiz_prev = None;
        self.cuerpo.reiniciar();
        self.cuerpo_ant = None;
        self.teletransporte = true;
        self.cam.recolocar(yaw);
    }

    /// 0xF3 (BtlAct_QueueSwitch): lo ha pedido el jugador, o la consola.
    pub fn empezar_relevo(&mut self) {
        self.relevo.guardado = (self.pos, self.yaw, self.vuelo);
        self.relevo.listo = false;
        self.entrar_relevo(FaseRelevo::Sale, 0xEE, false);
        self.colocar_relevo(self.relevo.centro, self.vuelo);
        if let Some(c) = crate::camara_juego::corte_comun(2) {
            self.cam.corte(c, 0.0, None);
        }
        self.linea(&[b"relevo 0xF3"]);
    }

    /// 0xF6: ha caído, y queda alguien (BtlActB_TickMemberChange). `pos` / `yaw`: donde está tumbado.
    pub fn empezar_relevo_ko(&mut self, pos: [f32; 3], yaw: f32, hundido: bool) {
        self.empezar_reaccion();
        self.relevo.listo = false;
        self.entrar_relevo(FaseRelevo::KoCarga, if hundido { 0xD8 } else { 0xD6 }, true);
        self.colocar_relevo((pos, yaw), false);
        // BtlActSwitch_SetLeaveCut: un cuarto de vuelta por encima de él en dos segundos, desde el rumbo 0 del mundo
        // (`CorteDef`: grados, rumbo respecto al suyo y distancias en alturas)
        self.cam.corte(CorteDef { na: 3, na2: 3, nc: 3, nc2: 3, yaw: yaw * 180.0 / PI, dyaw: 90.0, pitch: -0.9 * 180.0 / PI,
            dpitch: -0.4 * 180.0 / PI, dist: 1.5, ddist: 0.5, segundos: 2.0, fcorte: 0xC5, fdef: 0x15 }, 0.0, None);
        self.linea(&[b"relevo 0xF6: ha caido uno"]);
    }

    pub fn de_pie(&mut self, pos: [f32; 3], yaw: f32) {
        // BtlAct_Action04, al salir de la escena: a menos de 0,5 m del suelo, en él; más arriba, en vuelo
        let suelo = crate::colision::suelo(pos[0], pos[2], pos[1] + 1.0).map(|s| s.0);
        let vuelo = suelo.is_some_and(|s| pos[1] - s >= 0.5);
        self.colocar_relevo((pos, yaw), vuelo);
        if let Some(s) = suelo {
            self.cuerpo.suelo = s;
            self.pos[1] = if vuelo { pos[1] } else { s };
            (self.pos_ini, self.libre) = (self.pos, self.pos);
        }
        self.fijado = true;
        let a = self.reposo();
        self.poner(Accion::Neutral, a, true);
    }

    /// Las fases. `sonido_dash`: BtlParam_GetDashSound.
    pub(super) fn ejecutar_relevo(&mut self, sonido_dash: u8) {
        self.relevo.pide.fx = 0; // los sonidos y la voz se quedan hasta que `sonidos_combate` los recoja
        self.v = 0.0;
        self.vy_obj = Some((0.0, kmh(100.0)));
        let r = &mut self.relevo;
        r.n += self.tick as i32;
        match r.fase {
            FaseRelevo::Sale => {
                if self.tick && r.n == 1 {
                    r.pide.voz = 0x10;
                }
                if self.anim == 0xEE {
                    self.vy_obj = None; // BtlMove_Fall
                    if self.termino() {
                        self.relevo.pide.comun = sonido_dash;
                        // flag 0x33 (BtlChar_ApplyRootYaw): la media vuelta que da 0xEE pasa al rumbo, y sube de espaldas (el
                        // rumbo del port va al revés que el del juego)
                        self.yaw = ang(self.yaw - self.giro_raiz);
                        self.rumbo = self.yaw;
                        self.fundido(0.15);
                        self.anim(0x2F, true);
                    }
                    return;
                }
                if self.tick {
                    r.t += 1;
                    if r.t == 15 {
                        self.pide_desv |= crate::lineas_desv::DESAPARECE;
                        r.pide.comun = 0x20;
                    }
                }
                r.pide.fx |= if r.t < 16 { 2 } else { 0 };
                if r.t < 15 {
                    self.vuelo = true;
                    self.vy_obj = Some((kmh(1000.0), 10000.0));
                }
                self.oculto = r.t >= 16;
                if self.tick && r.t >= 46 && r.listo {
                    self.evento = Some(Evento::Relevo);
                    self.entrar_relevo(FaseRelevo::Espera, 0, false);
                    self.oculto = true;
                }
            }
            FaseRelevo::Espera => {
                self.oculto = true;
                if self.tick {
                    self.entrar_relevo(FaseRelevo::Llega, 0x2D, false);
                    self.colocar_relevo(self.relevo.centro, true);
                    self.oculto = true;
                    if let Some(c) = crate::camara_juego::corte_comun(3) {
                        self.cam.corte(c, 0.0, None);
                    }
                }
            }
            FaseRelevo::Llega => {
                if self.anim == 0x2D {
                    r.t += self.tick as i32;
                    if r.t < 8 {
                        self.f = 0.0;
                    }
                    self.oculto = self.progreso() < 0.5;
                    if self.relevo.t >= 8 && self.termino() {
                        self.relevo.pide = Pide { fx: 0, comun: 0x20, voz: 0xF };
                        self.pide_desv |= crate::lineas_desv::APARECE;
                        self.fundido(0.15);
                        self.anim(0, true);
                    }
                } else if self.tick && self.progreso() > 0.2 {
                    // BtlActChange_Finish; al salir, donde estaba el que se fue (flag 0xF5)
                    let (pos, yaw, vuelo) = self.relevo.guardado;
                    self.cam.terminar_corte();
                    self.colocar_relevo((pos, yaw), vuelo);
                    self.poner(Accion::Neutral, self.reposo(), true);
                    self.linea(&[b"relevo: fin"]);
                }
            }
            FaseRelevo::KoCarga => {
                if self.tick && r.n >= 2 && r.listo {
                    let techo = self.techo_lim();
                    let (mio, otro) = (self.relevo.inicio[0].0, self.relevo.inicio[1].0);
                    let sitio = entrada(mio, otro, techo, self.radio_lim());
                    self.evento = Some(Evento::Relevo);
                    self.entrar_relevo(FaseRelevo::KoEspera, 0, false);
                    self.colocar_relevo(sitio, true);
                    self.oculto = true;
                }
            }
            FaseRelevo::KoEspera => {
                self.oculto = true;
                if self.tick {
                    self.entrar_relevo(FaseRelevo::KoVuela, 0x19, true);
                    self.relevo.pide.comun = sonido_dash;
                    let a = self.relevo.inicio[0].0;
                    let d = [a[0] - self.pos[0], a[1] - self.pos[1], a[2] - self.pos[2]];
                    self.rumbo = atan2(d[0], d[2]);
                    self.yaw = self.rumbo;
                    self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                    self.cabeceo = atan2(d[1], crate::sqrt(d[0] * d[0] + d[2] * d[2]));
                    self.oculto = false;
                }
            }
            FaseRelevo::KoVuela => self.volar_relevo(),
        }
    }

    /// 0xF8, con la cámara de BtlActSwitch_SetEnterCut: quieta delante del sitio del principio, mirando al que llega.
    fn volar_relevo(&mut self) {
        match self.anim {
            0x19 => {
                self.vuelo = true;
                self.relevo.pide.fx |= 2;
                self.v = kmh(2500.0) * cos(self.cabeceo);
                self.vy_obj = Some((kmh(2500.0) * sin(self.cabeceo), 10000.0));
                // flag 0xF, o la pared 0x1F; sin colisiones, a la altura del sitio
                let cu = self.cuerpo;
                let suelo = self.relevo.inicio[0].0[1].max(cu.suelo);
                if self.tick && (cu.en_suelo || cu.contra_pared || self.pos[1] <= suelo + 0.05) {
                    self.vuelo = false;
                    (self.v, self.vy, self.cabeceo) = (0.0, 0.0, 0.0);
                    self.fundido(0.15);
                    self.anim(0x2D, false);
                    self.relevo.pide = Pide { fx: 4, comun: 0x25, voz: 0xF };
                    self.cam.temblor(3.0, 0.7);
                }
            }
            0x2D => {
                self.vy_obj = None;
                if self.termino() {
                    self.fundido(0.15);
                    self.anim(0, true);
                }
            }
            _ => {
                self.vy_obj = None;
                if self.tick {
                    self.relevo.t += 1;
                    self.relevo.reinicia = self.relevo.t > 30;
                }
            }
        }
        let a = self.relevo.inicio[0].0;
        let h = self.altura;
        let t = (self.relevo.n as f32 / 15.0).min(1.0);
        let c = self.centro_cuerpo();
        let base = [a[0], a[1] + h * 0.8, a[2]];
        let mira = core::array::from_fn(|k| base[k] + (c[k] - base[k]) * t);
        let d = h + 0.5;
        let ojo = [a[0] + sin(self.rumbo) * d, a[1] + h * 0.3, a[2] + cos(self.rumbo) * d];
        self.cam.corte_directo(ojo, mira, base);
    }

    /// BtlChar_ResetRound: a su sitio del principio, de pie y en neutral.
    pub fn volver_al_principio(&mut self) {
        self.relevo.reinicia = false;
        // nada de lo que había en el aire pasa a la escena (sus efectos los vacía main.rs con `Guia::limpia`)
        self.proyectiles = Default::default();
        self.enfriamiento = 0.0;
        self.cam.terminar_corte();
        self.colocar_relevo(self.relevo.inicio[0], false);
        self.fijado = true;
        self.poner(Accion::Neutral, 0, true);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn entra_desde_arriba_y_por_detras() {
        // el otro, al sur: entra desde el norte, 40 grados hacia arriba, hasta el techo
        let (p, yaw) = entrada([0.0, 0.0, 5.0], [0.0, 0.0, -5.0], 12.0, 100.0);
        assert!((p[1] - 12.0).abs() < 1e-3 && (p[2] - 5.0 - 12.0 / 40f32.to_radians().tan()).abs() < 1e-2, "{p:?}");
        assert!(yaw.abs() < 1e-3);
        // como mucho 30 m, y dentro del radio
        let (p, _) = entrada([0.0, 0.0, 5.0], [0.0, 0.0, -5.0], 90.0, 100.0);
        assert!((p[1] - 30.0 * 40f32.to_radians().sin()).abs() < 1e-3);
        let (p, _) = entrada([0.0, 0.0, 5.0], [0.0, 0.0, -5.0], 90.0, 20.0);
        assert!((p[2] - 20.0).abs() < 1e-3);
        // los dos en el mismo punto: hacia un lado fijo
        assert!(entrada([0.0; 3], [0.0; 3], 12.0, 100.0).0[1] > 9.0);
    }
}
