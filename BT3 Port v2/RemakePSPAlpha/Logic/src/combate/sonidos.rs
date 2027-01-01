//! Los sonidos del combate (src/battle/btl_char_flag_snd.c, btl_char_get.c y las llamadas de los manejadores de acción).
//!
//! En el juego ningún luchador toca un sonido: lo pide (posición, distancia cerca / lejos, id, dueño y clase) en una
//! lista de CUATRO por actualización que se vacía al empezarla (BtlCharSnd_ClearRequests) y se toca al final
//! (BtlCharSnd_PlayRequests); la quinta petición se pierde. Aquí igual, pero sin tocar los manejadores del port: el
//! bucle principal da una `Vista` de cada luchador al acabar cada actualización de 30 Hz y este módulo saca de su
//! acción, su animación y sus eventos lo que piden en el juego BtlAct_*Handler, BtlFx_UpdateAll, BtlFx_UpdateAfterHits y
//! BtlChar_UpdateLate. Los golpes, los disparos y los choques los pide quien los resuelve (`Fase::Golpe`..`Efectos`).
//!
//! Las fases son el orden del juego dentro de la actualización (btl_char_mgr.c:25), porque decide cuáles son las
//! cuatro primeras.
//!
//! La acción anterior (BtlAct_GetPrev, `chr->prevAction`: la copia BtlChar_BeginFrame, btl_char_mgr.c:1014) decide
//! varias voces: la persecución tras un golpe cargado, el golpe desvanecido y el dash hacia el rival (medido en t3 y t4).
//!
//! Sin dependencias de la PSP: `Salida` es el mezclador (o la lista de las pruebas del simulador).

/// Clase de la petición (BtlFlagSndParam.kind): el banco de muestras o el reproductor en streaming.
pub const COMUN: u8 = 0;
pub const ESCENARIO: u8 = 1;
/// 2 + lado: el banco del luchador.
pub const PROPIO: u8 = 2;
pub const EN_CINTA: u8 = 4;
/// 5 + lado: una frase del luchador.
pub const FRASE: u8 = 5;

/// gBtlSndBankMask.
pub const MASCARA: [u32; 4] = [4, 8, 0x10, 0x20];

pub const VOCES: usize = 57;
const MAX: usize = 4;

/// Dónde cae la petición dentro de la actualización del juego.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Fase {
    /// BtlChar_UpdateMotion: el manejador de la acción.
    Accion,
    /// BtlFx_UpdateAll: ki blasts, impactos, silbidos y eventos de la animación.
    Animacion,
    /// BtlChars_UpdateCollision: las voces de los golpes.
    Golpe,
    /// BtlFx_UpdateAfterHits: el sonido del golpe.
    TrasGolpe,
    /// BtlClash_Update.
    Choque,
    /// La escena de efectos: disparos y técnicas.
    Efectos,
    /// BtlChar_UpdateLate: los sonidos y frases de las técnicas.
    Final,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Peticion {
    pub fase: Fase,
    /// 0 / 1, o −1 sin dueño (BtlCharSnd_RequestAt; al tocarlo cuenta como del 0).
    pub dueno: i8,
    pub clase: u8,
    pub id: i32,
    pub pos: [f32; 3],
    /// Distancia a la que suena entero y a la que deja de oírse, en unidades del juego.
    pub cerca: f32,
    pub lejos: f32,
}

/// Lo que toca los sonidos: el mezclador en la PSP.
pub trait Salida {
    /// Snd_PlaySeEx: el asa, o −1.
    fn tocar(&mut self, mascara: u32, id: i32, vol: i32, pan: i32) -> i32;
    /// Snd_StopHandle.
    fn parar(&mut self, asa: i32);
    /// Snd_IsLoopSe.
    fn es_bucle(&self, mascara: u32, id: i32) -> bool;
    /// StreamSe_Play.
    fn cinta(&mut self, reproductor: usize, archivo: i32, vol: i32, pan: i32);
    /// Voice_PlayCharaEx.
    fn frase(&mut self, lado: usize, frase: i32, vol: i32, pan: i32);
    /// Voice_Stop.
    fn callar(&mut self, lado: usize);
}

/// La cámara de la batalla en el mundo del port: posición y hacia dónde mira.
#[derive(Clone, Copy)]
pub struct Oido {
    pub pos: [f32; 3],
    pub frente: [f32; 3],
}

/// Un luchador al acabar una actualización de 30 Hz.
#[derive(Clone, Copy, Default, Debug)]
pub struct Vista {
    /// Acción del juego y cuántas veces ha entrado en una (cambia aunque repita la misma).
    pub id: u16,
    pub entradas: u32,
    pub anim: u16,
    /// Animaciones puestas (cambia aunque repita la misma) y avance 0..1 antes y después de la actualización.
    pub anim_n: u32,
    /// chr->form.kind del cambio de forma en curso.
    pub cambio: u8,
    pub antes: f32,
    pub avance: f32,
    /// Atributos de los eventos de la animación que han saltado en esta actualización (64 bits).
    pub eventos: u64,
    /// Flag 0xE.
    pub vuelo: bool,
    /// Flags 0x11 y 0x12: hundido en el agua, en su superficie; y el 0x24, que calla la salpicadura.
    pub agua: crate::agua::Agua,
    pub recolocado: bool,
    /// Flags 5 y 0x13: objetivo fijado y rival cerca.
    pub fijado: bool,
    pub cerca: bool,
    /// No mira hacia donde mira el rival (BtlOpp_GetTargetRot): lo tiene de cara.
    pub de_cara: bool,
    /// Parado por el golpe (BtlChar_IsFrozen): no pide nada.
    pub congelado: bool,
    pub muerto: bool,
    /// BtlParam_GetUnk0, GetFlags y GetUnk2.
    pub unk0: u32,
    pub flags: u32,
    pub tamano: i8,
    /// Registro del ataque en curso: +0x24 (nivel del silbido) y +0x25 (voz).
    pub silbido: u8,
    /// Flag 0x60 sin el 0x5C al acabar la actualización anterior: el golpe ya llegó y el silbido calla.
    pub ya_toco: bool,
    pub voz: u8,
    /// Carga del golpe 0..1 (unkD7C).
    pub carga: f32,
    /// Flag 0x84: golpe cargado que sale desvanecido.
    pub desvanecido: bool,
    /// BtlAct_GetCurrentClass: ranura de la técnica en curso, o −1.
    pub ranura: i8,
    /// BtlSuper_GetFlags de esa ranura, y si es la forma rápida (flag 0xA4).
    pub flags_tec: u32,
    pub rapida: bool,
    /// BtlCharApi_IsInRushSequence y BtlCharApi_HasWeaponOut.
    pub secuencia: bool,
    pub arma: bool,
    /// Su animación es de recibir golpes (BtlAnim_GetFlags & 0x10).
    pub recibe: bool,
    /// Flag 0x9C: la técnica con la carga entera (condición 0x6F).
    pub tec_cargada: bool,
    /// Atrapado por una técnica en bucle (0x133..0x135 con thr.unk44).
    pub en_bucle: bool,
    /// Lleva la ropa rota (BtlMemberGauge +0x20).
    pub rota: bool,
    /// Carga 0..1 de una técnica cargable (0x10F..0x111, BtlAct_SuperChargeHandler).
    pub carga_tec: f32,
    /// Posando (una entrada o una escena de la historia): carga ki en esta actualización, y suelta el estallido.
    pub posa_carga: bool,
    pub posa_estallido: bool,
    /// Tipo del ki blast en curso (BtlKiBlast_GetType), o −1.
    pub ki_blast: i8,
    /// Choque 0xFC: ha pulsado el botón pedido (+0xE58 >= 0).
    pub acierto: bool,
    /// Flag 0x13B (el choque de golpes 0xFA y los agarres con el flag 0x400): su impacto no hace hablar al otro.
    pub mudo: bool,
    /// Nodos 3 y 0x30 (la cabeza) en el mundo del port.
    pub cuerpo: [f32; 3],
    pub cabeza: [f32; 3],
}

#[derive(Clone, Copy)]
struct Asa {
    asa: i32,
    clase: u8,
    id: i32,
}

const SIN_ASA: Asa = Asa { asa: -1, clase: 0xFF, id: 0xFF };

/// BtlFlagSoundSet.
#[derive(Clone, Copy)]
struct Asas {
    a: [Asa; 4],
    sig: usize,
}

const SIN_ASAS: Asas = Asas { a: [SIN_ASA; 4], sig: 0 };

/// Entrada de la tabla de voces (BtlVoiceEntry).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voz {
    pub primera: i16,
    pub cuantas: i16,
    pub espera: f32,
}

/// ¿Se miran los sonidos en este paso de 60 Hz? Una vez por actualización de 30 Hz, al acabarla. En las escenas y las poses los luchadores no
/// avanzan y su fase se queda como estaba: en las que empiezan a media pelea, en `en_tick`, y no sonaba nada de ellos. Ahí manda `paso_juego`.
#[inline(never)]
pub fn toca_mirar(posando: bool, paso_juego: bool, en_tick: bool) -> bool {
    if posando { paso_juego } else { !en_tick }
}

pub struct Sonidos {
    /// gBtlChars->frame, lo que decide las variantes (BtlChar_FrameMod).
    pub cuadro: u32,
    /// Modo 1 (Battle_GetMode), la historia, y si hay texto suyo en pantalla (BtlScript_IsTextShown).
    pub historia: bool,
    pub texto: bool,
    lista: [Option<Peticion>; 16],
    n: usize,
    tabla: Option<[Voz; VOCES]>,
    ultima: [[i16; VOCES]; 2],
    espera: [[i16; VOCES]; 2],
    antes: [Vista; 2],
    /// BtlFlagRoster.sounds y loopSounds.
    sueltos: [Asas; 2],
    bucles: [Asas; 2],
    /// Frases dichas en esta actualización por cada lado, para la boca (BtlObj_SetSubState 2 y 4).
    pub boca: [Option<Boca>; 2],
    choque_ant: u8,
    /// Ya se quejó de la ropa rota al levantarse (BtlMemberGauge +0x2C).
    quejado: [bool; 2],
    /// Las peticiones tocadas en la última actualización (para la traza de `guion.rs`).
    pub tocadas: [Option<Peticion>; MAX],
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Boca {
    /// Subestado 4: un grito corto del banco propio.
    Grito,
    /// Subestado 2 con la frase: sus labios.
    Frase(i32),
}

const CERCA: f32 = 200.0;
const LEJOS: f32 = 1500.0;

impl Sonidos {
    pub const fn nuevo() -> Sonidos {
        const V: Vista = Vista {
            id: 0xB, entradas: 0, anim: 0, anim_n: 0, cambio: 0, antes: 0.0, avance: 0.0, eventos: 0, vuelo: false,
            agua: crate::agua::Agua { hundido: false, superficie: false }, recolocado: false, fijado: false,
            cerca: false, de_cara: false, congelado: false, muerto: false, unk0: 0, flags: 0, tamano: 0, silbido: 0, ya_toco: false, voz: 0,
            carga: 0.0, desvanecido: false, ranura: -1, flags_tec: 0, rapida: false, secuencia: false,
            arma: false, recibe: false, tec_cargada: false, en_bucle: false, rota: false, carga_tec: 0.0, posa_carga: false, posa_estallido: false, ki_blast: -1, acierto: false, mudo: false, cuerpo: [0.0; 3], cabeza: [0.0; 3],
        };
        Sonidos {
            cuadro: 0, historia: false, texto: false, lista: [None; 16], n: 0, tabla: None, ultima: [[0; VOCES]; 2], espera: [[0; VOCES]; 2],
            antes: [V; 2], sueltos: [SIN_ASAS; 2], bucles: [SIN_ASAS; 2], boca: [None; 2], choque_ant: 0, quejado: [false; 2], tocadas: [None; MAX],
        }
    }

    /// La tabla de voces (assets/comun_voces.bin, 57 entradas de 8 bytes).
    pub fn poner_tabla(&mut self, b: &[u8]) -> bool {
        if b.len() < VOCES * 8 {
            return false;
        }
        let mut t = [Voz { primera: 0, cuantas: 0, espera: 0.0 }; VOCES];
        for (i, v) in t.iter_mut().enumerate() {
            let e = &b[i * 8..];
            v.primera = i16::from_le_bytes([e[0], e[1]]);
            v.cuantas = i16::from_le_bytes([e[2], e[3]]);
            v.espera = f32::from_le_bytes([e[4], e[5], e[6], e[7]]);
        }
        self.tabla = Some(t);
        true
    }

    /// BtlCharSnd_Init: un combate nuevo.
    pub fn empezar(&mut self) {
        let t = self.tabla;
        *self = Sonidos::nuevo();
        self.tabla = t;
    }

    /// BtlChar_FrameMod.
    pub fn modulo(&self, n: u32) -> i32 {
        (self.cuadro % n.max(1)) as i32
    }

    pub fn pedir(&mut self, p: Peticion) {
        if self.n < self.lista.len() {
            self.lista[self.n] = Some(p);
            self.n += 1;
        }
    }

    /// BtlCharSnd_RequestAt con 200 / 1500: un sonido sin dueño en un punto del mundo del port.
    pub fn en(&mut self, fase: Fase, pos: [f32; 3], clase: u8, id: i32) {
        self.pedir(Peticion { fase, dueno: -1, clase, id, pos, cerca: CERCA, lejos: LEJOS });
    }

    /// BtlCharSnd_PlayCommon / PlayBank8 / PlayStream del luchador `l` (nodo 3).
    pub fn de(&mut self, fase: Fase, l: usize, clase: u8, id: i32) {
        let pos = self.antes[l].cuerpo;
        self.pedir(Peticion { fase, dueno: l as i8, clase, id, pos, cerca: CERCA, lejos: LEJOS });
    }

    /// BtlCharSnd_PlayOwn (nodo 0x30).
    pub fn propio(&mut self, fase: Fase, l: usize, id: i32) {
        let pos = self.antes[l].cabeza;
        self.pedir(Peticion { fase, dueno: l as i8, clase: PROPIO + l as u8, id, pos, cerca: CERCA, lejos: LEJOS });
    }

    /// BtlCharSnd_PlayVoice.
    pub fn frase(&mut self, fase: Fase, l: usize, frase: i32) {
        let pos = self.antes[l].cabeza;
        self.pedir(Peticion { fase, dueno: l as i8, clase: FRASE + l as u8, id: frase, pos, cerca: CERCA, lejos: LEJOS });
        self.boca[l] = Some(Boca::Frase(frase));
    }

    /// BtlPartner_HandleEvents: la frase de la técnica de `l` que dice su compañero en escena (el Goku de la Genkidama). Suena por el reproductor de
    /// `l`; la boca que se mueve es la del compañero, no la suya.
    pub fn frase_de_companero(&mut self, l: usize, frase: i32) {
        let pos = self.antes[l].cabeza;
        self.pedir(Peticion { fase: Fase::Final, dueno: l as i8, clase: FRASE + l as u8, id: frase, pos, cerca: CERCA, lejos: LEJOS });
    }

    /// BtlChar_PlayVoice: una de las frases de la clase `k`, sin repetir la última, si el luchador vive y la clase no
    /// está en espera. Las 15 primeras clases son gritos de su banco; las demás, frases en streaming.
    pub fn voz(&mut self, fase: Fase, l: usize, k: i32) {
        let Some(t) = self.tabla else { return };
        if !(0..VOCES as i32).contains(&k) || self.antes[l].muerto {
            return;
        }
        // en la historia callan estas (btl_char_get.c)
        if self.historia && matches!(k, 14..=16 | 34) {
            return;
        }
        let k = k as usize;
        if self.espera[l][k] > 0 {
            return;
        }
        let v = t[k];
        let mut n = v.primera;
        if v.cuantas >= 2 {
            n += self.modulo(v.cuantas as u32 - 1) as i16;
            if n >= self.ultima[l][k] {
                n += 1;
            }
        }
        if k < 15 {
            self.propio(fase, l, n as i32);
            // las quejas (0..4) y el grito de la transformación (0xE) ya mueven la boca en `Rival::voces` y `tr_voz`
            if (5..14).contains(&k) {
                self.boca[l] = Some(Boca::Grito);
            }
        } else {
            self.frase(fase, l, n as i32);
            if k == 0x22 {
                self.boca[l] = None; // la frase del cierre de la transformación: `tr_voz`
            }
        }
        self.ultima[l][k] = n;
        self.espera[l][k] = (v.espera * 30.0) as i16;
    }

    /// BtlAct_PlayPickedVoice: la del registro del ataque (+0x25: 1, 2, 3 -> 5, 6, 7).
    fn voz_ataque(&mut self, l: usize, v: &Vista) {
        if (1..=3).contains(&v.voz) {
            self.voz(Fase::Accion, l, v.voz as i32 + 4);
        }
    }

    /// BtlParam_GetDashSound.
    fn dash(&mut self, l: usize, v: &Vista) {
        self.de(Fase::Accion, l, COMUN, if v.flags & 0x10 != 0 { 0x1D } else { 0x1C });
    }

    /// BtlParam_GetChargeStartSound / GetChargeLoopSound / GetMaxPowerSound: con el bit 0x100 suenan dos, el segundo
    /// (el de siempre) después.
    fn aura(&mut self, l: usize, v: &Vista, n: i32) {
        if v.unk0 & 0x100 != 0 {
            self.de(Fase::Accion, l, COMUN, 0x3E + n);
        }
        self.de(Fase::Accion, l, COMUN, 0x15 + n);
    }

    /// Una actualización de un luchador: lo que piden su acción, su animación y sus eventos.
    pub fn mirar(&mut self, l: usize, mut v: Vista) {
        let p = self.antes[l];
        // el que lanzan al suelo (0xBA y 0xBC) acaba en 0xDE, que el port junta con 0xDB (btl_act_h_b.c:350 y 482)
        if v.id == 0xDB && (matches!(p.id, 0xBA | 0xBC) || p.id == 0xDE && v.anim_n == p.anim_n) {
            v.id = 0xDE;
        }
        self.antes[l] = v;
        // BtlAct_Action01 (las entradas) y la acción de las escenas (flags 0x101 y 0x102): piden el sonido ellas, sin pasar por la 0x37
        if v.posa_carga {
            self.aura(l, &v, 1);
        }
        if v.posa_estallido {
            self.aura(l, &v, 2);
        }
        if v.congelado {
            return;
        }
        let entra = v.id != p.id || v.entradas != p.entradas;
        if entra {
            self.salir(l, &p, v.id);
            self.entrar(l, &v, p.id);
        }
        if entra || v.anim != p.anim || v.anim_n != p.anim_n {
            self.anim_nueva(l, &v);
        }
        self.durante(l, &v, &p);
        self.animacion(l, &v);
        self.final_(l, &v);
        // BtlFx_UpdateWaterFx: la salpicadura al hundirse y al salir
        if v.agua.hundido != p.agua.hundido && !v.recolocado {
            self.de(Fase::Animacion, l, COMUN, if v.agua.hundido { 0x3A } else { 0x3B });
        }
    }

    /// Fase 3 de la acción que acaba (y lo que piden al acabar su animación).
    fn salir(&mut self, l: usize, p: &Vista, nueva: u16) {
        match p.id {
            // BtlAct_ChargeHandler: BtlChar_PlayVoiceSingle(0xD) corta el grito de la carga
            0x37 => {
                if let Some(t) = self.tabla {
                    if t[0xD].cuantas < 2 {
                        self.cortar(l, PROPIO + l as u8, t[0xD].primera as i32);
                    }
                }
            }
            // BtlAct_BlowAwayHandler: con work[0] & 1 (siempre en 0xD5)
            0xD5 => self.cortar(l, COMUN, 0x48),
            // BtlAct_Thrown, al acabar la animación: voz 2
            0xB8 | 0xBA if p.avance > 0.9 => self.voz(Fase::Accion, l, 2),
            // BtlAct_KnockBackHandler, al acabar 0xBF / 0xC2 (pide BtlAct_GetDownAction; un golpe que la corta, no: t70)
            0xD4 if matches!(p.anim, 0xBF | 0xC2) && matches!(nueva, 0xD8 | 0xE0) => {
                self.de(Fase::Accion, l, ESCENARIO, 2);
            }
            _ => {}
        }
    }

    /// Fase 0 de los manejadores.
    fn entrar(&mut self, l: usize, v: &Vista, antes: u16) {
        const A: Fase = Fase::Accion;
        let mut c = |s: &mut Sonidos, id: i32| s.de(A, l, COMUN, id);
        match v.id {
            5 | 6 => self.voz(A, l, 0x24),
            0xD if v.agua.hundido => c(self, 0x38),
            // BtlAct_DashMoveHandler
            0xF if !matches!(antes, 0x3E | 0xB0 | 0xB1) => {
                c(self, if v.agua.superficie { 0x23 } else if v.agua.hundido { 0x39 } else { 0x1E })
            }
            0x10 | 0x12 => c(self, 0x31),
            // subir / bajar desde un salto (0x2E / 0x1F), el saltito, los pasos adelante, el salto atrás
            0x14 if v.anim == 0x2E => c(self, 0x1F),
            0x15 if v.anim == 0x1F => c(self, 0x1F),
            0x16 | 0x1E | 0x1F | 0x32 | 0x3D | 0x40 | 0x41 => c(self, 0x1F),
            // BtlAct_HomingDashHandler: según de dónde viene
            0x19 => match antes {
                0x47..=0x52 => self.voz(A, l, 0x1C),
                0x70..=0xAD | 0x53..=0x57 | 0x5A..=0x5D | 0x6B..=0x6F | 0x1A | 0x28 | 0x2A | 0xD7 | 0x17 | 0x18 => {}
                _ => self.voz(A, l, 0x24),
            },
            // BtlAct_StepHandler
            0x1B => {
                c(self, 0x1F);
                self.voz(A, l, 9);
            }
            0x1C | 0x1D => {
                if v.vuelo {
                    c(self, 0x1F);
                } else {
                    self.de(A, l, ESCENARIO, 1);
                }
                self.voz(A, l, 8);
            }
            // BtlAct_VanishStepHandler: a los lados, cerca y con el rival de cara, la voz 0x1D
            0x21 | 0x22 => {
                c(self, 0x20);
                if v.cerca && v.de_cara {
                    self.voz(A, l, 0x1D);
                }
            }
            0x20 | 0x23 | 0x2B | 0x2C | 0x35 | 0xFB => c(self, 0x20),
            0x24 => {
                c(self, 0x20);
                self.voz(A, l, 0x1D);
            }
            0x25..=0x2A | 0xE6 => c(self, 0x21),
            0x31 => self.dash(l, v),
            0x33 | 0x3C | 0x3E | 0x3F | 0x67..=0x69 => self.voz(A, l, 5),
            // BtlAct_RushDashHandler
            0x34 => c(self, if v.flags >> 20 & 1 != 0 { 0x20 } else { 0x31 }),
            0x3A if v.fijado && v.cerca => self.voz(A, l, 0x1E),
            0x42 => {
                c(self, 0x24);
                self.voz(A, l, 6);
            }
            0x43 => self.voz(A, l, 0x23),
            // BtlAct_RushRapidHandler
            0x46 if antes != 0x46 => {
                self.dash(l, v);
                self.voz(A, l, 7);
            }
            0x47..=0x4C | 0x53..=0x59 | 0x5E..=0x62 | 0x64..=0x66 | 0xAF | 0xB1 | 0xB3 => c(self, 0x2E),
            0x4D..=0x52 | 0xB7 | 0xB9 | 0xBB => self.voz(A, l, 7),
            0x5A..=0x5D => {
                self.voz(A, l, if matches!(antes, 0x47..=0x4C) { 0x1D } else { 5 });
                c(self, 0x20);
            }
            0x63 => self.voz_ataque(l, v),
            // BtlAct_AttackDashHandler, el ki blast en ráfaga y BtlAct_AttackHandler
            0x92 | 0x9B | 0xAB => {
                self.voz_ataque(l, v);
                self.dash(l, v);
            }
            0x95 => self.voz(A, l, 0x14),
            0x70..=0xAD => self.voz_ataque(l, v),
            0xAE | 0xB0 | 0xB2 => self.voz(A, l, 0xC),
            0xD5 => c(self, 0x48),
            0xD7 => c(self, 0x1F),
            // BtlAct_DownHandler: voz, sonido común y sonido del suelo
            0xDB => self.de(A, l, ESCENARIO, 2),
            0xDC => {
                self.voz(A, l, 0);
                self.de(A, l, ESCENARIO, 3);
            }
            0xDD | 0xDE => {
                self.voz(A, l, 1);
                c(self, 0x25);
            }
            0xE2..=0xE5 => c(self, 0x1F),
            0xE7 => {
                self.voz(A, l, 0);
                c(self, 0x32);
            }
            0xE8 | 0xE9 => {
                self.voz(A, l, 0);
                self.de(A, l, ESCENARIO, 9);
            }
            // transformaciones, fusión y cambio de miembro (en el juego, en su actualización 1)
            0xEC => {
                c(self, 0x54);
                self.voz(A, l, 0xE);
            }
            0xED | 0xEE => c(self, 0x54),
            0x133..=0x135 if v.en_bucle => c(self, 0x12), // BtlAct_SuperRushCaughtHandler (t41/06)
            // BtlAct_GetUpHandler: la primera vez que se levanta con la ropa rota (t12/05 y 06)
            0xE1 if v.rota && !self.quejado[l] => {
                self.quejado[l] = true;
                self.voz(A, l, if self.modulo(2) != 0 { 0x20 } else { 0x21 });
            }
            0xEF => c(self, 0x18),
            0xF0 => self.voz(A, l, 0xE),
            0xF1 | 0xF2 => c(self, 0x31),
            0xF3 => self.voz(A, l, 0x10),
            _ => {}
        }
    }

    /// Lo que piden al empezar una animación (BtlAnim_IsNew) o al pasar a ella (BtlAnim_AdvanceThen).
    fn anim_nueva(&mut self, l: usize, v: &Vista) {
        const A: Fase = Fase::Accion;
        let c = |s: &mut Sonidos, id: i32| s.de(A, l, COMUN, id);
        // BtlSuper_PlayStartSound: la primera animación de una técnica de las ranuras 2 y 3, y la 0x16B de la Ultimate
        // (la forma rápida, 0x115..0x11A, no lo pide)
        if matches!(v.anim, 0x105 | 0x127 | 0x16B) && !v.rapida {
            c(self, 0x2B);
        }
        match (v.id, v.anim) {
            (0x14, 0x2B) => c(self, 0x18),
            (0x15, 0x2C) => c(self, 0x1A),
            (0x15, 0x2D) => self.aterrizar(l, v, true),
            (0x17, 0x2F) | (0x18, 0x32) | (5 | 6 | 0x19 | 0x1A | 0x33 | 0x99, 0x19) => self.dash(l, v),
            (0xBB, 0x99) => {
                self.dash(l, v);
                self.voz(A, l, 7);
            }
            // BtlAct_ChargeHandler
            (0x37, 0x35) => {
                self.aura(l, v, 0);
                self.voz(A, l, 0xD);
            }
            (0x37, 0x36) => {
                self.aura(l, v, 2);
                self.voz(A, l, 0x13);
            }
            // BtlAct_GuardHandler: el golpe parado sin quedarse atrás
            (0x38, 0xF5) => self.voz(A, l, 0x1B),
            // BtlAct_SmashChargeHandler, DashSmash, FlyingKick, LiftStrike y RushFinish: al soltar
            (0x47..=0x4C, 0x4C | 0x4F | 0x52 | 0x55 | 0x58 | 0x5B) => {
                if v.carga > 0.99 {
                    c(self, 0x2F);
                }
                self.voz_ataque(l, v);
            }
            (0x4D..=0x52, 0x4C | 0x4F | 0x52 | 0x55 | 0x58 | 0x5B) => c(self, 0x2F),
            (0x53..=0x57, 0x5E | 0x61 | 0x64 | 0x67 | 0x6A) => self.voz_ataque(l, v),
            (0x58, 0x6D) | (0x59, 0x70) => {
                // soltado antes de llegar al tope, sin él (t3/08)
                if v.carga > 0.99 {
                    c(self, 0x2F);
                }
                self.voz_ataque(l, v);
            }
            (0x5E..=0x62 | 0x64..=0x66, 0x43 | 0x46 | 0x49 | 0x58 | 0x5B | 0x92 | 0x19B) => self.voz_ataque(l, v),
            // los ki blasts cargados, al soltar
            (0xAF, 0x7D) | (0xB1, 0x86 | 0x89 | 0x8C) | (0xB3, 0x8F) => self.voz(A, l, 0x25),
            // el final de las transformaciones
            (0xEC, 0x179) => {
                self.voz(A, l, 0x22);
                c(self, if v.flags & 0x40000 != 0 { 0x4C } else { 0x53 });
            }
            (0xED, 0x191) => {
                self.de(A, l, EN_CINTA, 0x8D34);
                self.voz(A, l, 0x22);
            }
            (0xEE, 0x179) => {
                self.voz(A, l, 0x22);
                self.de(A, l, EN_CINTA, 0x8D36);
            }
            (0xEF, 0x17E) => self.voz(A, l, 0x26),
            (0xEF, 0x179) | (0xF1, 0x1A4) => self.de(A, l, EN_CINTA, 0x8D36),
            (0xF0, 0x179) => self.voz(A, l, 0x22),
            (0xF2, 0x1A4) => self.de(A, l, EN_CINTA, 0x8D38),
            _ => {}
        }
    }

    /// Lo que piden en cada actualización o al pasar por un punto de la animación (BtlAnim_PassedRatio).
    fn durante(&mut self, l: usize, v: &Vista, p: &Vista) {
        const A: Fase = Fase::Accion;
        let paso = |r: f32| v.antes < r && v.avance >= r;
        let c = |s: &mut Sonidos, id: i32| s.de(A, l, COMUN, id);
        match (v.id, v.anim) {
            (0x37, 0x35) => self.aura(l, v, 1),
            // el golpe cargado llega al tope: una vez (no el que sale desvanecido, que pide el 0x20 al empezar)
            (0x47..=0x4C | 0x53..=0x57, _) if v.carga >= 1.0 && p.carga < 1.0 && !v.desvanecido => {
                c(self, 0x13);
                c(self, 0xF);
            }
            // BtlAct_SkillTeleport (btl_act_h_b.c:2059): la teletransportación, al 80 % de su animación
            (0xFF | 0x100, _) if paso(0.8) => c(self, 0x20),
            // BtlAct_JumpAirHandler: el aterrizaje (BtlAct_PlayLandFx)
            (0x11 | 0x13, 0x22) if paso(0.1) => self.aterrizar(l, v, false),
            (0xFA..=0xFC, 0x176) if paso(0.5) => self.voz(A, l, 0x1A),
            // BtlAct_ClashExchangeHandler: cada cruce, una vez por los dos, y el acierto del botón (audible desde lejos)
            (0xFC, 0x3B | 0x40 | 0x4C | 0x4F) => {
                if l == 0 && paso(0.1) {
                    c(self, 0x4F);
                    c(self, 0x4B);
                }
                if v.acierto && !p.acierto {
                    let pos = v.cuerpo;
                    self.pedir(Peticion { fase: A, dueno: l as i8, clase: COMUN, id: 0x14, pos, cerca: 1e5, lejos: 1e5 });
                }
            }
            (0xEF | 0xF1 | 0xF2, 0x179 | 0x1A4) if paso(0.3) => self.voz(A, l, 0x22),
            (0xF0, 0x177) => {
                for (r, id) in [(0.4, 0x44), (0.5, 0x22), (0.8, 0x18)] {
                    if paso(r) {
                        c(self, id);
                    }
                }
            }
            (0xF0, 0x179) => {
                for (r, id) in [(0.12, 0x25), (0.35, 0x14), (0.63, 0x45), (0.75, 0x2C)] {
                    if paso(r) && (id != 0x25 || !v.vuelo) {
                        c(self, id);
                    }
                }
            }
            _ => {}
        }
        // BtlInput_TestAction(0x6F): la técnica con la carga entera (flag 0x9C recién levantado); las cargables, al
        // llenarse la carga (chargeFull == 0; t12/09)
        if v.tec_cargada && !p.tec_cargada || v.carga_tec >= 1.0 && p.carga_tec < 1.0 {
            for id in [0x14, 0x15, 0x1C] {
                c(self, id);
            }
        }
    }

    /// BtlAct_PlayLandFx.
    fn aterrizar(&mut self, l: usize, v: &Vista, fuerte: bool) {
        let id = if v.tamano == 4 {
            0x25
        } else if v.flags & 0x8000 != 0 {
            0xB
        } else if fuerte {
            0x30
        } else {
            0x33
        };
        self.de(Fase::Accion, l, COMUN, id);
    }

    /// BtlFx_UpdateAll: el ki blast (evento 4), los impactos (0x100 / 0x80), el silbido (2), los eventos que son sonidos
    /// y los destellos (0x1000000).
    fn animacion(&mut self, l: usize, v: &Vista) {
        const F: Fase = Fase::Animacion;
        let e = |b: u64| v.eventos & b != 0;
        // BtlFx_FireKiBlast
        if e(4) && v.ki_blast >= 0 {
            let id = if matches!(v.ki_blast, 2 | 3) { 1 } else { self.modulo(2) + 0xF };
            self.de(F, l, COMUN, id);
        }
        // BtlFx_HandleImpactEvents
        if e(0x180) {
            let (mut id, arma) = if e(0x80) { (0x49, 0x36) } else { (self.modulo(2) + 2, 0x4D) };
            if !v.secuencia && v.arma {
                id = arma;
            }
            self.de(F, l, COMUN, id);
            // se queja el rival o, en una animación de recibir golpes (flag 0x10: las de las secuencias), él mismo
            if v.recibe {
                if !self.antes[1 - l].mudo {
                    self.voz(F, l, 1);
                }
            } else if !v.mudo && !self.antes[1 - l].congelado {
                self.voz(F, 1 - l, 1);
            }
        }
        // BtlFx_PlaySwingSound
        if e(2) && !v.ya_toco {
            let id = match v.silbido {
                1..=4 => self.modulo(2),
                5 | 9..=12 => self.modulo(3) + 6,
                6..=8 => 0x22 + v.silbido as i32,
                _ => -1,
            };
            if id >= 0 {
                self.de(F, l, COMUN, id);
            }
        }
        self.eventos_de_objeto(v.cuerpo, v.eventos, v.flags);
        // BtlFx_SpawnPartFlashes
        if e(0x100_0000) {
            self.de(F, l, COMUN, 0x4B);
        }
    }

    /// BtlFxObj_PlayEventSounds (btl_char_fx_c.c:343): lo que suena de los atributos de la animación de un luchador o de su compañero.
    pub fn eventos_de_objeto(&mut self, pos: [f32; 3], eventos: u64, flags: u32) {
        let (m2, m3) = (self.modulo(2), self.modulo(3));
        let lista: [(u64, u8, i32); 19] = [
            (0x10, COMUN, m3 + 0x28),
            (0x1000_0000, COMUN, 0x1E),
            (0x2000_0000, COMUN, m2),
            (0x4000_0000, COMUN, m3 + 6),
            (0x8_0000_0000, COMUN, 0x20),
            (0x10_0000_0000, COMUN, 0x4D),
            (0x20_0000_0000, COMUN, 0x25),
            (0x40_0000_0000, COMUN, if flags & 0x8000 != 0 { 0xB } else { 0x33 }),
            (0x100_0000_0000, COMUN, 0x30),
            (0x200_0000_0000, EN_CINTA, 0x8D3B),
            (0x80_0000_0000_0000, EN_CINTA, 0x8D3D),
            (0x8000_0000_0000, COMUN, 0x48),
            (0x1_0000_0000_0000, COMUN, 0x12),
            (0x2_0000_0000_0000, COMUN, 0x18),
            (0x4_0000_0000_0000, COMUN, 0x2C),
            (0x8_0000_0000_0000, COMUN, 0x1F),
            (0x10_0000_0000_0000, COMUN, 0x31),
            (0x20_0000_0000_0000, COMUN, m2 + 4),
            (0x8000_0000, ESCENARIO, m2),
        ];
        for (bit, clase, id) in lista {
            if eventos & bit != 0 {
                self.en(Fase::Efectos, pos, clase, id);
            }
        }
    }

    /// BtlMove_UpdateAnimVoice (btl_char_move.c:99): lo que piden los atributos de las animaciones de los cambios de forma con
    /// escena, con los flags 0x12F..0x133.
    fn escena(&mut self, l: usize, v: &Vista) {
        const F: Fase = Fase::Final;
        let e = |b: u64| v.eventos & b != 0;
        let mut clase = None;
        match (v.id, v.anim) {
            (0xEE | 0xEF, 0x177) if e(0x8000) => clase = Some(0xE),
            (0xF1, 0x1A2) => {
                for (b, k) in [(0x8000, 0x34), (0x80_0000_0000, 0x35), (0x2_0000, 0x36)] {
                    if e(b) {
                        clase = Some(k);
                    }
                }
                if e(0x4_0000) {
                    self.de(F, l, EN_CINTA, 0x8D35);
                }
            }
            (0xF2, 0x1A3) => {
                if e(0x80_0000_8000) {
                    clase = Some(0x37);
                }
                if e(0x4_0000) {
                    self.de(F, l, EN_CINTA, 0x8D37);
                }
            }
            _ => {}
        }
        if v.id == 0xEE && e(0x1_0000) && matches!(v.cambio, 3 | 4) {
            self.de(F, l, EN_CINTA, if v.cambio == 4 { 0x8D42 } else { 0x8D41 });
        }
        if let Some(k) = clase {
            self.voz(F, l, k);
        }
    }

    /// BtlCharSnd_PlayTechSounds: los sonidos (banco propio) y las frases de la técnica en curso, en sus eventos.
    fn final_(&mut self, l: usize, v: &Vista) {
        const F: Fase = Fase::Final;
        self.escena(l, v);
        if !(0..=4).contains(&v.ranura) {
            return;
        }
        let r = v.ranura as i32;
        let e = |b: u64| v.eventos & b != 0;
        if r >= 2 {
            let se = 0x2D + (r - 2) * 4;
            // contra los que llevan el bit 0x80 (los androides, sin energía que robar) callan estos dos con los flags
            // 0x20 / 0x40 de la técnica (BtlOpp_GetParamWord0: el rival; t47/03 y 05)
            let otro = self.antes[1 - l].unk0;
            let calla = |b: u32| otro & 0x80 != 0 && v.flags_tec & b != 0;
            for (k, ok) in [(0, true), (1, !calla(0x20)), (2, !calla(0x40)), (3, true)] {
                if e(0x1_0000 << k) && ok {
                    self.propio(F, l, se + k);
                }
            }
        }
        let frase = 0x53 + r * 2;
        if e(0x8000) {
            self.frase(F, l, frase);
        }
        if e(0x80_0000_0000) {
            self.frase(F, l, frase + 1);
        }
    }

    /// EftShot_PlayFireSound → BtlCharApi_PlayTechniqueSound: el sonido `n` (0..2) de la habilidad de la ranura 0 / 1.
    pub fn habilidad(&mut self, l: usize, ranura: usize, n: u8) {
        if ranura < 2 {
            self.propio(Fase::Efectos, l, 0x25 + ranura as i32 * 4 + n as i32);
        }
    }

    /// BtlClash_Update visto al acabar la actualización: choque de rayos (2, 3) y de golpes (7), con su contador ya
    /// sumado y quién va ganando.
    pub fn choque(&mut self, estado: u8, t: i32, ventaja: i32) {
        const F: Fase = Fase::Choque;
        let antes = core::mem::replace(&mut self.choque_ant, estado);
        match (estado, t) {
            (2, 0) if antes != 2 => self.de(F, 0, EN_CINTA, 0x8D30),
            (2, 1) => self.voz(F, 0, 0x14),
            (2, 0x1F) => self.voz(F, 1, 0x14),
            (3, 1) => self.voz(F, (ventaja <= 0) as usize, 0x15),
            (7, 1) => self.voz(F, 0, 0x18),
            (7, 0x10) => self.voz(F, 1, 0x18),
            _ => {}
        }
    }

    /// El final de un choque: de rayos (la voz del que pierde y su sonido) o de golpes (la del que gana).
    pub fn acaba_choque(&mut self, gana: usize, rayos: bool) {
        if rayos {
            self.voz(Fase::Choque, 1 - gana, 0x16);
            self.de(Fase::Choque, 1 - gana, EN_CINTA, 0x8D31);
        } else {
            self.voz(Fase::Choque, gana, 0x19);
        }
    }

    /// BtlHit_CheckClash: los dos se topan.
    pub fn topan(&mut self) {
        self.de(Fase::Golpe, 0, COMUN, 0x4F);
        self.de(Fase::Golpe, 1, COMUN, 0x4B);
    }

    /// BtlHit_CheckThrowBreak: `roto`, el defensor rompe el agarre; si no, no le hace nada.
    pub fn agarre_roto(&mut self, atacante: usize, roto: bool) {
        self.de(Fase::Golpe, 1 - atacante, COMUN, 0x44);
        self.voz(Fase::Golpe, atacante, 0);
        if roto {
            self.voz(Fase::Golpe, 1 - atacante, 0x11);
        }
    }

    /// BtlHit_CheckRush: el rush de una técnica contra una guardia (sonido 0x42 del atacante, bit 0x20 -> 0x46).
    pub fn rush_parado(&mut self, atacante: usize) {
        self.de(Fase::Golpe, atacante, COMUN, 0x42);
        self.guardia_rota(1 - atacante);
    }

    /// Petición 0x20 (BtlFx_SpawnFlashReq20, btl_char_fx.c:543): la guardia de `defensor` se rompe.
    pub fn guardia_rota(&mut self, defensor: usize) {
        self.de(Fase::TrasGolpe, defensor, COMUN, 0x46);
    }

    /// Un golpe cuerpo a cuerpo: la voz del que lo recibe (None: parado o callado) y el sonido del golpe, que lo pone el
    /// atacante (`chispa::sonido`).
    pub fn golpe(&mut self, atacante: usize, reaccion: Option<i32>, sonido: i32) {
        if let Some(r) = reaccion {
            self.voz(Fase::Golpe, 1 - atacante, Self::voz_de_reaccion(r));
        }
        if sonido >= 0 {
            self.de(Fase::TrasGolpe, atacante, COMUN, sonido);
        }
    }

    /// El sonido de un ki blast que toca algo (BtlColl_HitByBlast, y BtlColl_GuardBlast con `guardia`).
    pub fn toca_ki_blast(&mut self, pos: [f32; 3], tipo: u8, guardia: bool) {
        let id = match tipo {
            2 => 0x42,
            3 if guardia => self.segundo(0xC, 0xD),
            _ => self.segundo(0x1B, 0x11),
        };
        self.en(Fase::Efectos, pos, COMUN, id);
    }

    /// BtlChar_FrameMod(2) ? a : b.
    fn segundo(&self, a: i32, b: i32) -> i32 {
        if self.modulo(2) != 0 { a } else { b }
    }

    /// BtlColl_TryDeflect / TryReflect: un ki blast desviado (`devuelto`: con el flag 0x52, hacia el que lo tiró).
    pub fn desvia(&mut self, l: usize, tipo: u8, devuelto: bool, habla: bool) {
        let id = match tipo {
            2 | 3 => self.segundo(0xC, 0xD),
            _ => if devuelto { 0x14 } else { 0x13 },
        };
        self.de(Fase::Efectos, l, COMUN, id);
        if habla {
            self.voz(Fase::Efectos, l, 0xB);
        }
    }

    /// BtlColl_PlayHitSound: el golpe de una técnica en `pos`, y la voz de la víctima (None: parada o en la pared).
    pub fn toca_tecnica(&mut self, pos: Option<[f32; 3]>, clase: u8, victima: Option<usize>) {
        let (id, voz) = match clase {
            0 => (-1, 0),
            1 => (self.segundo(0x1B, 0x11), 0),
            2 => (0x47, 1),
            3 => (0x4A, 3),
            4 => (0x12, 3),
            _ => return,
        };
        if let (Some(p), true) = (pos, id >= 0) {
            self.en(Fase::Efectos, p, COMUN, id);
        }
        if let Some(l) = victima {
            self.voz(Fase::Efectos, l, voz);
        }
    }

    /// BtlHit_GetVoiceKind: la voz del que recibe un golpe con esta reacción.
    pub fn voz_de_reaccion(reaccion: i32) -> i32 {
        match reaccion {
            5..=10 | 29 | 30 | 35 | 36 | 42 | 47 | 48 => 1,
            15..=17 | 19 => 2,
            18 | 40 | 41 => 3,
            12 | 13 | 23..=28 | 38 | 39 => 4,
            _ => 0,
        }
    }

    // ------------------------------------------------------------ BtlCharSnd_PlayRequests

    /// BtlCharSnd_CalcVolPan: volumen 0..0x80 y panorama −0x40..0x40 para la cámara de la batalla.
    pub fn volumen(o: &Oido, pos: [f32; 3], cerca: f32, lejos: f32) -> (i32, i32) {
        // al espacio del juego (×10; el giro de 180° en x no cambia la distancia ni el signo de la derecha con z negada)
        let d = [(pos[0] - o.pos[0]) * 10.0, (pos[1] - o.pos[1]) * 10.0, (pos[2] - o.pos[2]) * 10.0];
        let dist = raiz(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]);
        let f = o.frente;
        let nulo = |x: f32, z: f32| x.abs() < 0.001 && z.abs() < 0.001;
        // sen(ang(d) − ang(frente)) sin arcotangentes: el producto cruzado de los dos en el plano
        let seno = if nulo(d[0], d[2]) || nulo(f[0], f[2]) {
            0.0
        } else {
            let n = raiz((d[0] * d[0] + d[2] * d[2]) * (f[0] * f[0] + f[2] * f[2]));
            // en el juego z va al revés: sen(θd − θf) = (dx·fz − dz·fx) con z negada en los dos
            -(d[0] * f[2] - d[2] * f[0]) / n
        };
        let v = if lejos == cerca {
            // PlayCommonFar: (dist − cerca) / 0 = −inf
            0x80
        } else {
            (((1.0 - (dist - cerca) / (lejos - cerca)) * 128.0) as i32).clamp(0, 0x80)
        };
        (v, ((seno * 64.0) as i32).clamp(-0x40, 0x40))
    }

    /// Las cuatro primeras peticiones en el orden del juego (las demás se pierden). Vacía la lista.
    pub fn tomar(&mut self) -> [Option<Peticion>; MAX] {
        let n = core::mem::take(&mut self.n);
        // por fase y, dentro de ella, en el orden de llegada
        let mut l = core::mem::replace(&mut self.lista, [None; 16]);
        for i in 1..n {
            let mut j = i;
            while j > 0 && l[j - 1].map(|p| p.fase) > l[j].map(|p| p.fase) {
                l.swap(j - 1, j);
                j -= 1;
            }
        }
        [l[0], l[1], l[2], l[3]]
    }

    /// El final de la actualización: toca las peticiones y para los bucles que nadie ha vuelto a pedir.
    pub fn tocar<S: Salida>(&mut self, s: &mut S, o: &Oido) {
        let lista = self.tomar();
        self.tocadas = lista;
        for p in lista.iter().flatten() {
            let l = p.dueno.max(0) as usize;
            let (mut vol, pan) = Self::volumen(o, p.pos, p.cerca, p.lejos);
            if self.historia && self.texto {
                vol = (vol - 0x20).max(0); // BtlCharSnd_CalcVolPan
            }
            match p.clase {
                EN_CINTA => s.cinta(l, p.id, vol, pan),
                5 | 6 => s.frase(l, p.id, vol, pan),
                k @ 0..=3 => {
                    // Snd_PlaySeEx rechaza lo que no cabe en 0..0x7F / −0x40..0x3F
                    vol = vol.min(0x7F);
                    let pan = pan.min(0x3F);
                    let m = MASCARA[k as usize];
                    let bucle = s.es_bucle(m, p.id);
                    if bucle && self.bucles[l].a.iter().any(|a| a.asa >= 0 && a.id == p.id && a.clase == k) {
                        continue;
                    }
                    let asa = s.tocar(m, p.id, vol, pan);
                    let j = if bucle { &mut self.bucles[l] } else { &mut self.sueltos[l] };
                    // BtlCharSnd_StoreHandle: la primera ranura libre desde la siguiente; los sueltos, siempre esa
                    for i in 0..4 {
                        let n = (j.sig + i) % 4;
                        if j.a[n].asa < 0 || !bucle {
                            j.a[n] = Asa { asa, clase: k, id: p.id };
                            j.sig = (j.sig + 1) % 4;
                            break;
                        }
                    }
                }
                _ => {}
            }
        }
        // BtlCharSnd_StopUnrequestedLoops
        for l in 0..2 {
            for a in self.bucles[l].a.iter_mut().filter(|a| a.asa >= 0) {
                if !lista.iter().flatten().any(|p| p.dueno == l as i8 && p.clase == a.clase && p.id == a.id) {
                    s.parar(a.asa);
                    a.asa = -1;
                }
            }
            for a in self.cortes(l) {
                s.parar(a);
            }
            for t in self.espera[l].iter_mut() {
                *t = (*t - 1).max(0);
            }
        }
    }

    /// BtlCharSnd_Stop: corta el sonido suelto (clase, id) del luchador; el asa sale en el siguiente `tocar`.
    fn cortar(&mut self, l: usize, clase: u8, id: i32) {
        for a in self.sueltos[l].a.iter_mut() {
            if a.asa >= 0 && a.clase == clase && a.id == id {
                a.clase = 0xFE; // pendiente de parar
            }
        }
    }

    fn cortes(&mut self, l: usize) -> [i32; 4] {
        let mut r = [-1; 4];
        for (k, a) in self.sueltos[l].a.iter_mut().enumerate() {
            if a.clase == 0xFE {
                r[k] = a.asa;
                *a = SIN_ASA;
            }
        }
        r
    }

    /// Sale del combate: para los bucles.
    pub fn callar<S: Salida>(&mut self, s: &mut S) {
        for l in 0..2 {
            for a in self.bucles[l].a.iter_mut().filter(|a| a.asa >= 0) {
                s.parar(a.asa);
                a.asa = -1;
            }
            s.callar(l);
        }
        self.n = 0;
        self.lista = [None; 16];
    }
}

fn raiz(x: f32) -> f32 {
    #[cfg(target_os = "psp")]
    {
        crate::sqrt(x)
    }
    #[cfg(not(target_os = "psp"))]
    {
        x.max(0.0).sqrt()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[derive(Default)]
    struct Falsa {
        tocados: Vec<(u32, i32, i32, i32)>,
        frases: Vec<(usize, i32)>,
        cintas: Vec<i32>,
        parados: Vec<i32>,
        n: i32,
    }

    impl Salida for Falsa {
        fn tocar(&mut self, m: u32, id: i32, vol: i32, pan: i32) -> i32 {
            self.tocados.push((m, id, vol, pan));
            self.n += 1;
            self.n
        }
        fn parar(&mut self, a: i32) {
            if a >= 0 {
                self.parados.push(a);
            }
        }
        fn es_bucle(&self, m: u32, id: i32) -> bool {
            m == 4 && id == 0x16
        }
        fn cinta(&mut self, _r: usize, a: i32, _v: i32, _p: i32) {
            self.cintas.push(a);
        }
        fn frase(&mut self, l: usize, f: i32, _v: i32, _p: i32) {
            self.frases.push((l, f));
        }
        fn callar(&mut self, _l: usize) {}
    }

    fn tabla() -> Vec<u8> {
        // clases 0 (6 gritos desde la 0, 0.5 s), 5 (3 desde la 16) y 0xD (una, la 35); las demás, una frase (50 + clase)
        let mut b = Vec::new();
        for k in 0..VOCES as i16 {
            let (p, n, e) = match k {
                0 => (0i16, 6i16, 0.5f32),
                5 => (16, 3, 0.5),
                0xD => (35, 1, 1.0),
                _ => (50 + k, 1, 0.0),
            };
            b.extend_from_slice(&p.to_le_bytes());
            b.extend_from_slice(&n.to_le_bytes());
            b.extend_from_slice(&e.to_le_bytes());
        }
        b
    }

    fn nuevo() -> Sonidos {
        let mut s = Sonidos::nuevo();
        assert!(s.poner_tabla(&tabla()));
        s
    }

    const OIDO: Oido = Oido { pos: [0.0; 3], frente: [0.0, 0.0, 1.0] };

    #[test]
    fn solo_caben_cuatro_y_en_el_orden_del_juego() {
        let mut s = nuevo();
        s.en(Fase::Efectos, [0.0; 3], COMUN, 1);
        s.en(Fase::Golpe, [0.0; 3], COMUN, 2);
        s.en(Fase::Accion, [0.0; 3], COMUN, 3);
        s.en(Fase::Accion, [0.0; 3], COMUN, 4);
        s.en(Fase::Animacion, [0.0; 3], COMUN, 5);
        let l = s.tomar();
        assert_eq!(l.map(|p| p.unwrap().id), [3, 4, 5, 2]);
        assert_eq!(s.tomar(), [None; 4]);
    }

    #[test]
    fn el_aura_es_un_bucle_que_se_para_al_dejar_de_pedirla() {
        let mut s = nuevo();
        let mut f = Falsa::default();
        let carga = Vista { id: 0x37, entradas: 1, anim: 0x35, anim_n: 1, ranura: -1, ..Vista::default() };
        for _ in 0..5 {
            s.mirar(0, carga);
            s.tocar(&mut f, &OIDO);
        }
        // al entrar en 0x35: 0x15 y el grito de la carga; el bucle 0x16, una sola vez
        assert_eq!(f.tocados.iter().filter(|t| t.1 == 0x16).count(), 1);
        assert_eq!(f.tocados.iter().filter(|t| t.1 == 0x15).count(), 1);
        assert!(f.tocados.iter().any(|t| t.0 == 0x10 && t.1 == 35));
        assert!(f.parados.is_empty());
        s.mirar(0, Vista { id: 0xB, entradas: 2, ranura: -1, ..Vista::default() });
        s.tocar(&mut f, &OIDO);
        // se paran el bucle y el grito
        assert_eq!(f.parados.len(), 2);
    }

    #[test]
    fn cargar_ki_en_una_escena_suena_y_calla_al_acabar() {
        let mut s = nuevo();
        let mut f = Falsa::default();
        let quieto = Vista { id: 0xB, ranura: -1, ..Vista::default() };
        for _ in 0..5 {
            s.mirar(0, Vista { posa_carga: true, congelado: true, ..quieto });
            s.tocar(&mut f, &OIDO);
        }
        // el bucle 0x16, una sola vez, y sin el principio (0x15) ni el estallido (0x17)
        assert_eq!(f.tocados.iter().map(|t| t.1).collect::<Vec<_>>(), [0x16]);
        assert!(f.parados.is_empty());
        s.mirar(0, Vista { posa_estallido: true, ..quieto });
        s.tocar(&mut f, &OIDO);
        assert_eq!(f.tocados.iter().filter(|t| t.1 == 0x17).count(), 1);
        assert_eq!(f.parados.len(), 1);
    }

    #[test]
    fn en_una_escena_los_sonidos_no_dependen_de_la_fase_de_los_luchadores() {
        // la fase se queda fija en las escenas, y puede quedarse en cualquiera de las dos: una vez cada dos pasos, siempre
        for en_tick in [false, true] {
            let veces = (0..60).filter(|n| toca_mirar(true, n % 2 == 0, en_tick)).count();
            assert_eq!(veces, 30);
        }
        // peleando, al acabar la actualización de los luchadores
        assert!(toca_mirar(false, true, false) && toca_mirar(false, false, false));
        assert!(!toca_mirar(false, true, true) && !toca_mirar(false, false, true));
    }

    #[test]
    fn las_voces_no_se_repiten_y_esperan() {
        let mut s = nuevo();
        s.cuadro = 7;
        s.voz(Fase::Golpe, 1, 0);
        s.voz(Fase::Golpe, 1, 0); // en espera
        let l = s.tomar();
        assert!(l[0].is_some() && l[1].is_none());
        let a = l[0].unwrap();
        assert_eq!(a.clase, PROPIO + 1);
        let mut f = Falsa::default();
        for _ in 0..16 {
            s.tocar(&mut f, &OIDO);
        }
        s.voz(Fase::Golpe, 1, 0);
        assert_ne!(s.tomar()[0].unwrap().id, a.id);
        s.voz(Fase::Golpe, 0, 0x1D); // de 15 en adelante, una frase
        assert_eq!(s.tomar()[0].unwrap().clase, FRASE);
    }

    #[test]
    fn el_volumen_baja_con_la_distancia_y_el_panorama_sigue_a_la_camara() {
        assert_eq!(Sonidos::volumen(&OIDO, [0.0, 0.0, 10.0], 200.0, 1500.0), (128, 0));
        assert_eq!(Sonidos::volumen(&OIDO, [0.0, 0.0, 85.0], 200.0, 1500.0), (64, 0));
        assert_eq!(Sonidos::volumen(&OIDO, [0.0, 0.0, 200.0], 200.0, 1500.0).0, 0);
        assert_eq!(Sonidos::volumen(&OIDO, [0.0, 0.0, 500.0], 100000.0, 100000.0).0, 128);
        let (_, d) = Sonidos::volumen(&OIDO, [-5.0, 0.0, 0.0], 200.0, 1500.0);
        let (_, i) = Sonidos::volumen(&OIDO, [5.0, 0.0, 0.0], 200.0, 1500.0);
        assert_eq!((d, i), (-i, -d));
        assert_eq!(d.abs(), 64);
    }

    #[test]
    fn el_golpe_cargado_avisa_al_llegar_al_tope_y_al_soltar() {
        let mut s = nuevo();
        let mut v = Vista { id: 0x47, entradas: 1, anim: 0x4A, anim_n: 1, voz: 2, ranura: -1, ..Vista::default() };
        s.mirar(0, v);
        assert_eq!(s.tomar()[0].unwrap().id, 0x2E);
        v.carga = 1.0;
        s.mirar(0, v);
        assert_eq!(s.tomar().map(|p| p.map(|p| p.id)), [Some(0x13), Some(0xF), None, None]);
        (v.anim, v.anim_n) = (0x4C, 2);
        s.mirar(0, v);
        let l = s.tomar();
        assert_eq!((l[0].unwrap().id, l[1].unwrap().clase), (0x2F, PROPIO));
    }

    #[test]
    fn los_sonidos_de_la_tecnica_salen_de_sus_eventos() {
        let mut s = nuevo();
        let mut v = Vista { id: 0x103, ranura: 2, eventos: 0x1_8000, ..Vista::default() };
        s.mirar(1, v);
        let l = s.tomar();
        assert_eq!((l[0].unwrap().clase, l[0].unwrap().id), (3, 0x2D));
        assert_eq!((l[1].unwrap().clase, l[1].unwrap().id), (6, 0x57));
        // contra un androide calla el 0x20000 con el flag 0x20 de la técnica; si el androide es el que la hace, no
        (v.eventos, v.unk0, v.flags_tec) = (0x2_0000, 0x80, 0x20);
        s.mirar(1, v);
        assert_eq!(s.tomar()[0].unwrap().id, 0x2E);
        s.mirar(0, Vista { id: 0xB, ranura: -1, unk0: 0x80, ..Vista::default() });
        s.tomar();
        s.mirar(1, v);
        assert_eq!(s.tomar(), [None; 4]);
    }
}
