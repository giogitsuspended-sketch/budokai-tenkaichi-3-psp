//! El principio y el final del combate (BtlSeq, src/battle/btl_seq.c): las tres vistas del escenario (estado 0), las
//! entradas de los dos luchadores (1), la espera del K.O. (4), la pose de victoria o derrota (5) y el resultado (6). El
//! Ready / Fight (2) y el combate (3) siguen en main.rs.
//!
//! Mientras alguien posa el juego no mueve a nadie (BATTLE_FLAG_DEMO y el hit-stop 0x125): el bucle principal no pasa
//! las batallas, coloca las animaciones que dice este módulo y pone la cámara de demostración del escenario o del
//! personaje (`assets/comun_camesc.bin` y `assets/comun_camposes.bin`). Aquí solo hay estado y tiempos, sin dibujo ni
//! archivos.
//!
//! Tiempos en pasos de 60 Hz, como la batalla: una actualización del juego son dos, y las animaciones (también las de
//! cámara, DemoCam_Update: +2 por actualización) avanzan un fotograma por paso. Cada uno dice su frase
//! (combate/charlas.rs), y se pasa al siguiente cuando su pose está en el bucle y se ha callado. START salta las vistas,
//! las dos entradas o la pose (BtlPause_CheckStart, la `poll` de los estados 0, 1 y 5 de gBtlSeqTblDefault).

/// Animaciones de las poses (btl_char_action.c, BtlAct_Action01..03): entrada, victoria (las dos acaban en bucle) y
/// derrota (se queda en el último fotograma).
pub const ENTRADA: [usize; 2] = [0x180, 0x181];
pub const VICTORIA: [usize; 2] = [0x182, 0x183];
pub const DERROTA: usize = 0x184;
/// Animación de cámara de cada una (DemoCam_PlayObjAnim).
const CAM_ENTRADA: usize = 0;
const CAM_VICTORIA: usize = 1;
const CAM_DERROTA: usize = 2;
/// Motivos (include/battle/battle.h:108).
pub const KO: u32 = 1;
pub const TIEMPO: u32 = 2;
pub const RING: u32 = 4;
/// Vistas del escenario (BtlSeqStageIntro_PreUpdate).
const VISTAS: usize = 3;

/// Espera tras el K.O. (Ramp de 3.5 s, BtlSeqFinish_Enter), la de después de la frase del ganador (1.5 s) y el tope de
/// una frase (10 s).
const ESPERA_KO: u32 = 210;
const ESPERA_POSE: u32 = 90;
const TOPE_FRASE: u32 = 600;
/// Sin voces en el port, lo que dura una frase corta: el juego espera a que se calle (Voice_IsStopped).
const FRASE: u32 = 150;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Estado {
    /// La vista `n` del escenario (0..3).
    Vistas,
    /// Posa el luchador `n` (0 el jugador y después 1).
    Entrada,
    /// El Ready / Fight y el combate.
    Combate,
    /// Se acabó: 3.5 s sin mando.
    Ko,
    /// La pose del ganador si gana el jugador; si no, la de derrota del jugador.
    Pose,
    /// Fin de la pose: 1.5 s y la elección, pelear otra vez o salir.
    Resultado,
    /// Una escena del guion de la historia (combate/guia.rs): él pone las animaciones, la cámara y cuándo acaba.
    Guion,
}

/// Lo que el bucle principal tiene que hacer al acabar un paso.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cambio {
    Nada,
    /// Empieza la vista `n` del escenario.
    Vista(usize),
    /// Empieza la pose de `lado` con su cámara `cam`.
    Posa { lado: usize, cam: usize },
    /// Acaban las entradas: los dos a neutral y empieza el Ready.
    Empieza,
}

/// Animación que lleva un luchador mientras se posa.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub anim: usize,
    pub f: f32,
    /// Cambia cuando empieza otra animación (para los fundidos).
    pub n: u32,
}

pub struct Asalto {
    pub estado: Estado,
    pub gana_jugador: bool,
    /// BTL_RESULT_DRAW: se acabó el tiempo con la misma vida. Sin pose: del final se pasa al resultado.
    pub empate: bool,
    /// Por qué acabó (BTL_REASON_*): 1 K.O., 2 el tiempo, 4 fuera del ring.
    pub motivo: u32,
    /// Se ha salido con el menú (BTL_RESULT_ABORT): el BTL_REASON_* de la opción, o 0.
    pub abandona: u32,
    /// None: se queda como estaba (hit-stop 0x125).
    pub pose: [Option<Pose>; 2],
    /// Pasos desde que empezó el estado, la vista o la pose.
    pub t: u32,
    /// Pasos desde que empezó la animación de cámara que se ve. No vuelve a 0 al cambiar de estado, sino al empezar la
    /// siguiente: entre una y otra hay un paso, y con `t` la cámara volvía en él al primer fotograma de la que acaba
    /// (y ese cuadro era el que se fundía durante 1 s con el plano nuevo).
    pub t_cam: u32,
    /// Quién entra primero (BtlSeqTalkCtx.side).
    pub orden: [usize; 2],
    /// Las voces están: se espera a que acaben (Voice_IsStopped); si no, un tiempo fijo.
    pub con_voz: bool,
    /// Actualizaciones de más esperando a la frase, con la pose ya en el bucle.
    espera: u32,
    /// Opción del resultado: 0 pelear otra vez, 1 salir.
    pub opcion: usize,
    /// La pelea la lleva un guion: ni entradas, ni pose del final, ni menú del resultado.
    pub guion: bool,
    /// La animación del guion ha llegado al final, y si repite.
    pub acabada: [bool; 2],
    repite: [bool; 2],
    n: usize,
    empezada: bool,
    planos: u32,
    /// La raíz de la animación del que posa en el paso anterior (`Pose::n`, traslación): para `avance`.
    raiz: Option<(u32, [f32; 3])>,
}

impl Asalto {
    /// `vistas`: con las del escenario (si están); `entradas`: con las de los luchadores. Sin nada, directo al Ready.
    pub fn nuevo(vistas: bool, entradas: bool) -> Self {
        Asalto {
            estado: match (vistas, entradas) {
                (true, true) => Estado::Vistas,
                (_, true) => Estado::Entrada,
                _ => Estado::Combate,
            },
            gana_jugador: false,
            empate: false,
            motivo: 0,
            abandona: 0,
            pose: [None; 2],
            t: 0,
            t_cam: 0,
            orden: [0, 1],
            con_voz: false,
            espera: 0,
            opcion: 0,
            guion: false,
            acabada: [false; 2],
            repite: [true; 2],
            n: 0,
            empezada: false,
            planos: 0,
            raiz: None,
        }
    }

    /// Una pelea de la historia: empieza en su escena.
    pub fn historia() -> Self {
        let mut a = Asalto { guion: true, ..Asalto::nuevo(false, false) };
        a.guiar();
        a.posar(0, 0, true);
        a.posar(1, 0, true);
        a
    }

    pub fn guiar(&mut self) {
        self.estado = Estado::Guion;
        self.t = 0;
    }

    /// Acaba la escena y se pelea.
    pub fn soltar(&mut self) {
        self.estado = Estado::Combate;
        self.pose = [None; 2];
    }

    /// El guion ha terminado: se sale con quien ha ganado.
    pub fn cerrar(&mut self) {
        self.estado = Estado::Resultado;
        self.t = 0;
    }

    /// 901: la animación `anim` de un lado; sin repetir, se queda en su último fotograma.
    pub fn posar(&mut self, lado: usize, anim: usize, repite: bool) {
        self.poner(lado & 1, anim);
        (self.acabada[lado & 1], self.repite[lado & 1]) = (false, repite);
    }

    /// La pose del final, o el resultado con ella puesta: el que posa (siempre el jugador) está donde lo coloca BtlChar_PlaceRestart.
    pub fn final_con_pose(&self) -> bool {
        !self.guion && matches!(self.estado, Estado::Pose | Estado::Resultado) && !self.empate && self.pose[0].is_some_and(|p| p.anim >= VICTORIA[0])
    }

    /// Lo que anda en este paso el que posa al final, en el mundo (x, z): su animación también lo mueve (BtlChar_UpdateMotion, como
    /// `Rival::mover_raiz`). `r`: la traslación de su raíz (`anim::raiz_tabla`). El que pierde avanza 1,7 m antes de caer.
    pub fn avance(&mut self, r: [f32; 3], yaw: f32) -> [f32; 2] {
        let Some(p) = self.pose[0] else { return [0.0; 2] };
        let d = match self.raiz {
            Some((n, a)) if n == p.n => [r[0] - a[0], r[2] - a[2]],
            _ => [r[0], r[2]],
        };
        self.raiz = Some((p.n, r));
        // (x, -y, -z) × 0.1 girado por el rumbo
        let (x, z) = (d[0] * 0.1, -d[1] * 0.1);
        let (s, c) = (crate::batalla::sin(yaw), crate::batalla::cos(yaw));
        [x * c + z * s, -x * s + z * c]
    }

    /// Los luchadores no se mueven: el bucle principal llama a `paso` en vez de a las batallas.
    pub fn posando(&self) -> bool {
        !matches!(self.estado, Estado::Combate | Estado::Ko)
    }

    /// Sin el mando ni la IA (BATTLE_FLAG_DEMO).
    pub fn sin_mando(&self) -> bool {
        self.estado != Estado::Combate
    }

    /// El HUD, escondido hasta el Ready (Hud_ShowAll en BtlSeqReady_Enter) y desde la pose final (BtlSeqWinTalk_Enter).
    pub fn sin_hud(&self) -> bool {
        self.posando() && !self.empate
    }

    /// El último cambio de plano lleva fundido (ScrXfade_Start de 1 s): todos menos el primero del combate, que viene
    /// del menú.
    pub fn funde(&self) -> bool {
        self.planos > 1
    }

    /// BtlSeq_CheckBattleEnd: a alguien no le queda vida. Los dos a la vez con la misma vida es a suertes (`azar`).
    pub fn ko(&mut self, jugador: bool, rival: bool, azar: bool) {
        if jugador || rival {
            self.acaba(Some((if jugador && rival { !azar } else { jugador }) as usize), KO);
        }
    }

    /// Acaba el combate: gana el lado `gana`, o nadie, por `motivo`.
    pub fn acaba(&mut self, gana: Option<usize>, motivo: u32) {
        if self.estado == Estado::Combate {
            self.estado = Estado::Ko;
            self.gana_jugador = gana == Some(0);
            self.empate = gana.is_none();
            self.motivo = motivo;
            self.t = 0;
        }
    }

    /// Acaba de terminar en este paso (antes de `paso_ko`).
    pub fn recien_acabado(&self) -> bool {
        self.estado == Estado::Ko && self.t == 0
    }

    /// Un paso de la espera del K.O., con el combate en marcha y sin mando.
    pub fn paso_ko(&mut self) {
        if self.estado == Estado::Ko {
            self.t += 1;
            if self.t >= ESPERA_KO && self.empate {
                // BtlSeqFinish_Update: sin ganador, al resultado (estado 6), con los dos en neutral
                self.ir(Estado::Resultado, 0);
                (self.poner(0, 0), self.poner(1, 0));
                self.t = ESPERA_POSE;
            } else if self.t >= ESPERA_KO && self.guion {
                self.guiar();
            } else if self.t >= ESPERA_KO {
                self.ir(Estado::Pose, 0);
            }
        }
    }

    fn ir(&mut self, e: Estado, n: usize) {
        (self.estado, self.n, self.t, self.empezada) = (e, n, 0, false);
    }

    fn poner(&mut self, lado: usize, anim: usize) {
        let n = self.pose[lado].map_or(1, |p| p.n + 1);
        self.pose[lado] = Some(Pose { anim, f: 0.0, n });
    }

    /// Lo que empieza con el estado (los `preUpdate`).
    fn empezar(&mut self) -> Cambio {
        self.empezada = true;
        (self.t, self.espera) = (0, 0);
        self.planos += 1;
        // en las vistas y mientras posa el otro, los que esperan siguen en neutral
        if self.estado != Estado::Pose {
            for i in 0..2 {
                if self.pose[i].is_none() {
                    self.poner(i, 0);
                }
            }
        }
        self.t_cam = 0;
        match self.estado {
            Estado::Vistas => Cambio::Vista(self.n),
            Estado::Entrada => {
                let lado = self.orden[self.n & 1];
                self.poner(lado, ENTRADA[0]);
                Cambio::Posa { lado, cam: CAM_ENTRADA }
            }
            Estado::Pose => {
                self.planos = self.planos.max(2);
                let (anim, cam) = if self.gana_jugador { (VICTORIA[0], CAM_VICTORIA) } else { (DERROTA, CAM_DERROTA) };
                self.poner(0, anim);
                Cambio::Posa { lado: 0, cam }
            }
            _ => Cambio::Nada,
        }
    }

    /// Un paso posando. `largo`: longitud de la animación que lleva cada lado; `cam`: la de la cámara puesta (0 sin
    /// ella); `habla`: la voz de cada lado sigue sonando; `salta`: START.
    #[inline(never)]
    pub fn paso(&mut self, largo: [f32; 2], cam: f32, habla: [bool; 2], salta: bool) -> Cambio {
        if self.guion {
            self.t += 1;
            for i in 0..2 {
                let Some(p) = self.pose[i].as_mut() else { continue };
                p.f += 1.0;
                if largo[i] > 0.0 && p.f >= largo[i] - 0.1 {
                    self.acabada[i] = true;
                    p.f = if self.repite[i] { 0.0 } else { largo[i] };
                }
            }
            return Cambio::Nada;
        }
        if !self.empezada && self.estado != Estado::Resultado {
            return self.empezar();
        }
        self.t += 1;
        self.t_cam += 1;
        for i in 0..2 {
            let Some(p) = self.pose[i].as_mut() else { continue };
            p.f += 1.0;
            if largo[i] > 0.0 && p.f >= largo[i] - 0.1 {
                match p.anim {
                    // BtlAnim_AdvanceThen sin fundido
                    0x180 | 0x182 => {
                        let a = p.anim + 1;
                        self.poner(i, a);
                    }
                    DERROTA => p.f = largo[i],
                    _ => p.f = 0.0, // BtlAnim_AdvanceLoop
                }
            }
        }
        // BtlCtrl_IsPoseReached (btl_capi_b.c:1220): en el bucle, o la derrota acabada
        let lado = if self.estado == Estado::Entrada { self.orden[self.n & 1] } else { 0 };
        let llega = self.pose[lado].is_some_and(|p| {
            matches!(p.anim, 0x181 | 0x183) || (p.anim == DERROTA && p.f >= largo[lado])
        });
        let frase = if self.con_voz {
            // BtlSeqIntroTalk_Update: con la pose en el bucle, cuando se calla o a los 10 s
            self.espera += llega as u32;
            llega && (!habla[lado] || self.espera >= TOPE_FRASE)
        } else {
            self.t >= TOPE_FRASE || (llega && self.t >= FRASE && self.t as f32 >= cam)
        };
        match self.estado {
            // DemoCam_StartAutoOnce: la vista acaba con su animación
            Estado::Vistas if salta => self.ir(Estado::Entrada, 0),
            Estado::Vistas if self.t as f32 > cam => {
                if self.n + 1 < VISTAS { self.ir(Estado::Vistas, self.n + 1) } else { self.ir(Estado::Entrada, 0) }
            }
            Estado::Entrada if frase && self.n == 0 && !salta => self.ir(Estado::Entrada, 1),
            Estado::Entrada if frase || salta => {
                self.ir(Estado::Combate, 0);
                self.pose = [None; 2];
                self.planos += 1;
                return Cambio::Empieza;
            }
            Estado::Pose if frase || salta => {
                self.ir(Estado::Resultado, 0);
                self.t = if salta { ESPERA_POSE } else { 0 };
            }
            Estado::Resultado if salta => self.t = self.t.max(ESPERA_POSE),
            _ => {}
        }
        Cambio::Nada
    }

    /// ¿Se elige ya? (el menú del resultado, 1.5 s después de la frase)
    pub fn resultado(&self) -> bool {
        self.estado == Estado::Resultado && self.t >= ESPERA_POSE && !self.guion
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// La raíz de la pose mueve al que posa lo que avanza en cada paso, y otra animación empieza de cero.
    #[test]
    fn la_pose_de_derrota_avanza_con_su_raiz() {
        let mut a = Asalto::nuevo(false, false);
        a.pose[0] = Some(Pose { anim: DERROTA, f: 0.0, n: 1 });
        let mut p = [0.0f32; 2];
        for k in 0..=10 {
            let d = a.avance([0.0, -9.0, -k as f32], core::f32::consts::FRAC_PI_2);
            (p[0], p[1]) = (p[0] + d[0], p[1] + d[1]);
        }
        assert!((p[0] - 1.0).abs() < 1e-5 && p[1].abs() < 1e-5, "{p:?}");
        a.pose[0] = Some(Pose { anim: DERROTA, f: 0.0, n: 2 });
        assert_eq!(a.avance([0.0; 3], 0.0), [0.0; 2]);
    }

    #[test]
    fn el_empate_no_tiene_pose() {
        let mut a = Asalto::nuevo(false, false);
        a.acaba(None, TIEMPO);
        assert!(a.sin_mando() && !a.posando());
        for _ in 0..ESPERA_KO {
            a.paso_ko();
        }
        assert!(a.resultado() && a.posando() && !a.sin_hud());
        assert_eq!(a.pose.map(|p| p.unwrap().anim), [0, 0]);
        a.acaba(Some(0), KO); // ya había acabado
        assert!(a.empate && a.motivo == TIEMPO);
    }

    fn hasta(a: &mut Asalto, largo: f32, cam: f32, tope: u32) -> (Cambio, u32) {
        for n in 1..=tope {
            let c = a.paso([largo; 2], cam, [false; 2], false);
            if c != Cambio::Nada {
                return (c, n);
            }
        }
        (Cambio::Nada, tope)
    }

    #[test]
    fn vistas_entradas_ko_y_pose() {
        let mut a = Asalto::nuevo(true, true);
        assert!(a.posando() && a.sin_mando());
        assert_eq!(hasta(&mut a, 60.0, 0.0, 1), (Cambio::Vista(0), 1));
        assert!(!a.funde()); // viene del menú
        // 199 fotogramas de cámara: 200 pasos y empieza la siguiente
        assert_eq!(hasta(&mut a, 60.0, 199.0, 300), (Cambio::Vista(1), 201));
        assert!(a.funde());
        // al acabar la vista, el paso de en medio sigue con la cámara en el final
        let mut antes = 0;
        while a.t_cam > 0 || antes == 0 {
            antes = a.t_cam.max(1);
            if a.paso([60.0; 2], 199.0, [false; 2], false) != Cambio::Nada {
                break;
            }
            assert!(a.t_cam >= antes.min(200), "{} -> {}", antes, a.t_cam);
        }
        assert_eq!((antes, a.t_cam), (200, 0)); // y la tercera empieza en 0
        assert_eq!(hasta(&mut a, 60.0, 199.0, 300).0, Cambio::Posa { lado: 0, cam: CAM_ENTRADA });
        assert_eq!(a.pose.map(|p| p.unwrap().anim), [0x180, 0]);
        assert_eq!(hasta(&mut a, 60.0, 120.0, 700).0, Cambio::Posa { lado: 1, cam: CAM_ENTRADA });
        assert_eq!(a.pose.map(|p| p.unwrap().anim), [0x181, 0x180]);
        assert_eq!(hasta(&mut a, 60.0, 120.0, 700).0, Cambio::Empieza);
        assert_eq!(a.estado, Estado::Combate);
        a.ko(false, false, true);
        assert_eq!(a.estado, Estado::Combate);
        a.ko(false, true, false);
        assert!(a.gana_jugador && a.sin_mando() && !a.posando());
        for _ in 0..ESPERA_KO {
            a.paso_ko();
        }
        assert_eq!(a.paso([80.0; 2], 181.0, [false; 2], false), Cambio::Posa { lado: 0, cam: CAM_VICTORIA });
        assert!(a.pose[1].is_none() && a.funde()); // el que perdió se queda como estaba
        for _ in 0..100 {
            a.paso([80.0; 2], 181.0, [false; 2], false);
        }
        assert_eq!(a.pose[0].map(|p| p.anim), Some(0x183));
        for _ in 0..200 {
            a.paso([80.0; 2], 181.0, [false; 2], false);
        }
        assert!(a.resultado());
    }

    #[test]
    fn saltar_y_derrota() {
        let mut a = Asalto::nuevo(true, true);
        a.paso([60.0; 2], 0.0, [false; 2], false);
        assert_eq!(a.paso([60.0; 2], 199.0, [false; 2], true), Cambio::Nada);
        assert_eq!(a.paso([60.0; 2], 199.0, [false; 2], false), Cambio::Posa { lado: 0, cam: CAM_ENTRADA });
        assert_eq!(a.paso([60.0; 2], 120.0, [false; 2], true), Cambio::Empieza); // START salta las dos entradas
        a.ko(true, false, true);
        for _ in 0..ESPERA_KO {
            a.paso_ko();
        }
        assert_eq!(a.paso([300.0; 2], 300.0, [false; 2], false), Cambio::Posa { lado: 0, cam: CAM_DERROTA });
        for _ in 0..400 {
            a.paso([300.0; 2], 300.0, [false; 2], false);
        }
        assert_eq!(a.pose[0].map(|p| (p.anim, p.f)), Some((DERROTA, 300.0)));
        assert!(Asalto::nuevo(false, false).estado == Estado::Combate && !Asalto::nuevo(true, false).posando());
    }
}
