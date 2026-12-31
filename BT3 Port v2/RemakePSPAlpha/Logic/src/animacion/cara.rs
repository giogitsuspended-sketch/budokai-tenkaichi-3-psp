//! Cara de los peleadores: parpadeo, bocas y mandíbula (BobjFace, `src/battle/bobj_a.c:1527-1775` y 1919-2260). Lógica
//! pura; las mallas y texturas alternativas son de `c<N>_n<T>_boca.bin` (export_psp_boca.py) y las dibuja
//! `graficos/modelo.rs`. Los dibujos de boca al hablar y los giros de la mandíbula son las tablas del ejecutable
//! (`assets/caras.bin`, export_psp_caras.py); sin el archivo la boca no se mueve al hablar.
//!
//! Quién mueve la boca: los eventos 56..60 de la animación (BtlFxObj_HandleSubStateEvents, btl_char_fx_c.c:414), las
//! frases de las técnicas con su pista de labios (BtlCharSnd_PlayTechSounds, btl_char_flag_snd.c:332), la queja de los
//! eventos de impacto (voz 1 de BtlFx_HandleImpactEvents, btl_char_fx_c.c:92: modo 4) y de cada golpe (combate/rival.rs)
//! y el flag 0x96 (BtlFx_UpdateSubStateFlag96, btl_char_fx.c: modo 5, la forma 1 fija). El flag 0x137 cierra los ojos
//! (BtlFx_UpdateObjCmdFlag137).
//!
//! Las pistas de labios son las del segundo idioma de voces (`assets/labios.bin`, export_psp_labios.py), el de la
//! partida con la que se comparó; sin ese archivo, las del primero, que van en `_boca.bin`.
//!
//! La espera entre dos quejas del mismo tipo (BtlCharVoice.timer) sale de `assets/voces.bin` (export_psp_voces.py); sin
//! el archivo no hay espera.

/// Frases de las técnicas con pista de labios: 0x53..0x5C.
pub const FRASES: usize = 10;
/// Frase de la voz 0x22 (la del cierre de una transformación), detrás de las de las técnicas: `assets/formas.bin`.
pub const FRASE_FORMA: usize = FRASES;
/// La frase de la entrada o del final del combate: su pista está en `CHARLAS` (combate/charlas.rs).
pub const FRASE_CHARLA: usize = FRASES + 1;
pub static mut CHARLAS: [crate::charlas::Pista; 2] = [crate::charlas::Pista::NINGUNA; 2];

/// La clave `i` de la charla del lado.
pub fn clave_charla(lado: usize, i: usize) -> Option<(f32, bool)> {
    unsafe { (&(*(&raw const CHARLAS))[lado & 1]).clave(i) }
}
/// Giro de la mandíbula abierta (rad): modo 10 del juego.
const ABIERTA: f32 = 0.3665191;
/// Lo más que la boca espera a la voz (30 = 1 s): si no llega, o no hay archivo de voces, se mueve igual.
const AGUARDA: u8 = 30;
/// Fotogramas por actualización (BobjFace.step).
const PASO: f32 = 2.0;

// Modos de la boca (BOBJ_MOUTH_*, include/battle/bobj_b.h) que usa el port.
const REPOSO: u8 = 0;
const CERRADA: u8 = 1;
const LABIOS: u8 = 2;
const HABLA: u8 = 3;
const HABLA_UNA: u8 = 4;
const FORMA_1: u8 = 5;
/// 9..12: formas 5..8 fijas; solo salen con el modo 0 (BtlObjFace_CanStart).
const FIJA_5: u8 = 9;
const FIJA_ABIERTA: u8 = 10;
const FIJA_7: u8 = 11;
const FIJA_8: u8 = 12;

/// Tamaño de `caras.bin`: "BT3F", versión 1 y el bloque D_002C6C20..0x2C6E58 del ejecutable tal cual.
pub const TAM_TABLAS: usize = 8 + 0x238;
/// Los dos patrones de habla dentro del bloque, {s16 fotograma, s16 forma}: (desplazamiento, claves).
const PATRONES: [(usize, usize); 2] = [(0, 7), (0x20, 5)];
/// Las ocho pistas de la mandíbula, {f32 x, y, z, u32 fotograma}, 0x40 B cada una; las cuatro últimas, flag 0x400000.
const MANDIBULA: usize = 0x38;

/// Tamaño de `voces.bin`: "BT3V", versión 1 y las 57 entradas {s16 línea, s16 líneas, f32 espera en segundos}.
pub const TAM_VOCES: usize = 8 + 57 * 8;
pub static mut VOCES: [u8; TAM_VOCES] = [0; TAM_VOCES];
/// Tipos de voz de queja al recibir un golpe: 0..4 (BtlHit_GetVoiceKind).
pub const QUEJAS: usize = 5;

/// Espera de un tipo de voz en actualizaciones de 30 Hz (BtlVoiceEntry.interval).
fn espera_voz(tipo: usize) -> u16 {
    let v = unsafe { &*(&raw const VOCES) };
    if v[..8] != *b"BT3V\x01\0\0\0" {
        return 0;
    }
    let o = 8 + tipo * 8 + 4;
    (f32::from_le_bytes([v[o], v[o + 1], v[o + 2], v[o + 3]]) * 30.0) as u16
}

pub static mut TABLAS: [u8; TAM_TABLAS] = [0; TAM_TABLAS];

fn tabla(o: usize, n: usize) -> Option<&'static [u8]> {
    let t = unsafe { &*(&raw const TABLAS) };
    if t[..8] != *b"BT3F\x01\0\0\0" {
        return None;
    }
    t.get(8 + o..8 + o + n)
}
/// Clave `i` del patrón de habla `p`: (fotograma, forma).
fn clave_habla(p: usize, i: usize) -> Option<(f32, u8)> {
    let b = tabla(PATRONES[p].0 + i * 4, 4)?;
    Some((i16::from_le_bytes([b[0], b[1]]) as f32, b[2]))
}
/// Clave `i` de la pista de mandíbula `p` (el juego la recorre con el número de claves del patrón de habla y puede
/// seguir en la pista siguiente): (fotograma, giro x). Las tablas del juego solo giran en x.
fn clave_mandibula(p: usize, i: usize) -> Option<(f32, f32)> {
    let b = tabla(MANDIBULA + p * 0x40 + i * 16, 16)?;
    Some((u32::from_le_bytes([b[12], b[13], b[14], b[15]]) as f32, f32::from_le_bytes([b[0], b[1], b[2], b[3]])))
}

#[derive(Clone, Copy)]
pub struct Cara {
    /// La boca es un hueso (flags 0xC00000 del modelo).
    pub hueso: bool,
    /// Flag 0x400000 del modelo: el segundo juego de pistas de la mandíbula.
    pub hueso_b: bool,
    /// Hay algo que mover: sin el archivo del modelo, la cara queda quieta.
    pub activa: bool,
    /// Bit `f` = el modelo tiene malla para la forma `f` + 1 (BtlObjMdl_HasMouthSet).
    pub mallas: u8,
    modo: u8,
    /// Forma de la boca, 1..8; 0 = la del modelo.
    forma: u8,
    giro: f32,
    /// Patrón de habla, su número de claves (0 = ninguno), su tiempo y la pista de la mandíbula.
    patron: u8,
    claves: u8,
    t: f32,
    pista: u8,
    /// Pista de labios en curso y su tiempo (sigue por debajo de los modos 1 y 3).
    labios: Option<(u8, f32)>,
    /// Frase pedida, que empieza en el paso siguiente si el modelo tiene su pista.
    pedida: Option<u8>,
    /// Su voz ya sale por el altavoz (lo pone main.rs antes de cada paso). La boca la espera, hasta `AGUARDA` actualizaciones: con la tarjeta de la
    /// PSP la voz tarda en llegar, y la boca iba por delante.
    pub suena: bool,
    aguarda: u8,
    ojo_fijo: u8,
    espera: i32,
    cierre: i32,
    azar: u32,
    /// Actualizaciones que faltan para poder repetir cada tipo de queja.
    calla: [u16; QUEJAS],
    /// chr + 0xFE4: actualizaciones de flag 0x96 que quedan tras un golpe de la cola de daño.
    dolor_t: u8,
}

impl Cara {
    pub const fn nueva(semilla: u32) -> Cara {
        Cara { hueso: false, hueso_b: false, activa: false, mallas: 0, modo: REPOSO, forma: 0, giro: 0.0, patron: 0,
            claves: 0, t: 0.0, pista: 0, labios: None, pedida: None, suena: true, aguarda: 0, ojo_fijo: 0, espera: 0, cierre: 0, azar: semilla,
            calla: [0; QUEJAS], dolor_t: 0 }
    }
    fn rand(&mut self) -> u32 {
        self.azar = self.azar.wrapping_mul(1103515245).wrapping_add(12345);
        (self.azar >> 16) & 0x7FFF
    }
    /// BtlObjFace_Reset(face, 0).
    fn reposo(&mut self) {
        (self.modo, self.forma, self.giro, self.claves, self.t, self.labios) = (REPOSO, 0, 0.0, 0, 0.0, None);
    }
    /// Cara de un objeto recién creado (BtlObj_CreateFace, todo a 0: el primer parpadeo sale enseguida).
    pub fn vaciar(&mut self) {
        self.reposo();
        (self.pedida, self.ojo_fijo, self.espera, self.cierre) = (None, 0, 0, 0);
        (self.calla, self.dolor_t) = ([0; QUEJAS], 0);
    }
    fn fija(&self) -> bool {
        (FIJA_5..=FIJA_8).contains(&self.modo)
    }

    /// BtlAnim_Play (btl_char_status_anim.c:96): una animación nueva suelta la boca fija y los ojos.
    pub fn animacion(&mut self) {
        self.soltar_boca();
        self.ojo_fijo = 0;
    }

    /// BtlPartner_PlayAnim (btl_char_fx_c.c:757): suelta la boca fija (modos 9..12); los ojos siguen.
    pub fn soltar_boca(&mut self) {
        if self.fija() {
            self.reposo();
        }
    }

    /// Palabra alta de los atributos de la animación en un paso: bits 24..28 = eventos 56..60.
    pub fn eventos(&mut self, alto: u32) {
        for (bit, modo) in [(24, FIJA_5), (25, FIJA_ABIERTA), (26, FIJA_7)] {
            if alto >> bit & 1 != 0 {
                self.reposo();
                (self.modo, self.forma) = (modo, modo - 4);
                self.giro = if modo == FIJA_ABIERTA { ABIERTA } else { 0.0 };
            }
        }
        if alto >> 27 & 1 != 0 {
            self.ojo_fijo = 2;
        }
        if alto >> 28 & 1 != 0 {
            self.animacion();
        }
    }

    /// La frase `n` (0 = 0x53) de una técnica: sigue su pista de labios. Una boca fija no cede (BtlObjFace_CanStart).
    pub fn frase(&mut self, n: usize) {
        self.pedida = Some(n as u8);
        self.aguarda = 0;
    }
    /// BtlSeq_StopTalk: BtlObj_SetSubState(0, -1).
    pub fn callar(&mut self) {
        self.pedida = None;
        self.reposo();
    }
    /// La voz 0xE (BtlAct_TransformA, un tipo menor que 15): un patrón de habla y reposo. No tiene espera en la tabla.
    pub fn grito(&mut self) {
        if !self.fija() {
            self.empezar_habla(HABLA_UNA);
        }
    }
    /// Una queja del tipo 0..4: un patrón de habla y reposo (BtlChar_PlayVoice de una voz corta, modo 4), si ese tipo no
    /// está en su espera. Quien la pide mira antes que el luchador esté vivo.
    pub fn queja(&mut self, tipo: usize) {
        if self.calla[tipo] > 0 {
            return;
        }
        self.calla[tipo] = espera_voz(tipo);
        if !self.fija() {
            self.empezar_habla(HABLA_UNA);
        }
    }
    /// BtlFx_UpdateSubStateFlag96: con el flag 0x96 (acción de daño) la boca en reposo o quejándose queda en la forma 1;
    /// sin él, vuelve a reposo.
    /// `parado`: congelado por la secuencia del otro (BtlChar_IsFrozen); la cuenta de la cola espera a que acabe.
    pub fn dolor(&mut self, flag: bool, parado: bool) {
        let cola = self.dolor_t > 0 && !parado;
        self.dolor_t = self.dolor_t.saturating_sub(cola as u8);
        if flag || cola {
            if matches!(self.modo, REPOSO | HABLA_UNA) {
                (self.modo, self.forma) = (FORMA_1, 1);
            }
        } else if self.modo == FORMA_1 {
            self.reposo();
        }
    }

    /// Un golpe de la cola de daño del atacante (BtlMembers_UpdateQueuedDamage): un segundo de flag 0x96.
    pub fn golpe_cola(&mut self) {
        self.dolor_t = 30;
    }
    /// BtlFx_UpdateObjCmdFlag137: con el flag 0x137 los ojos quedan cerrados; sin él se sueltan.
    pub fn ojos_cerrados(&mut self, flag: bool) {
        if flag {
            self.ojo_fijo = 1;
        } else if self.ojo_fijo == 1 {
            self.ojo_fijo = 0;
        }
    }

    /// Uno de los dos patrones de habla al azar.
    fn elegir_patron(&mut self) {
        self.patron = (self.rand() & 1 == 0) as u8;
        self.claves = PATRONES[self.patron as usize].1 as u8;
        self.t = 0.0;
    }
    /// BtlObjFace_PickJawKeys.
    fn elegir_pista(&mut self) {
        if self.hueso {
            self.pista = (self.rand() % 4) as u8 + if self.hueso_b { 4 } else { 0 };
        }
    }
    /// BtlObj_SetSubState, modos 3 y 4.
    fn empezar_habla(&mut self, modo: u8) {
        self.modo = modo;
        self.elegir_patron();
        self.elegir_pista();
    }

    /// BtlObjFace_StepBlink: cierra los ojos 3..5 pasos cada 90..179; parado con los ojos fijos.
    fn paso_ojos(&mut self) {
        if self.ojo_fijo > 0 {
            return;
        }
        if self.cierre > 0 {
            self.cierre -= 1;
        }
        self.espera -= 1;
        if self.espera < -1 {
            self.cierre = (self.rand() % 3 + 3) as i32;
            self.espera = (self.rand() % 90 + 90) as i32;
        }
    }

    /// BObjFace_StepLipData: abre o cierra la boca con la clave vigente; se acaba tras la última.
    fn paso_labios(&mut self, labios: &dyn Fn(usize, usize) -> Option<(f32, bool)>) {
        let Some((n, t)) = self.labios else { return };
        let mut habla = None;
        let mut i = 0;
        while let (Some(a), Some(b)) = (labios(n as usize, i), labios(n as usize, i + 1)) {
            if a.0 <= t && t < b.0 {
                habla = Some(a.1);
                break;
            }
            i += 1;
        }
        match habla {
            None => return self.reposo(),
            Some(true) => {
                if self.modo != HABLA {
                    self.empezar_habla(HABLA);
                }
            }
            // BtlObjFace_Reset(face, 1): la mandíbula se queda donde estaba
            Some(false) => (self.modo, self.forma, self.claves, self.t) = (CERRADA, 0, 0, 0.0),
        }
        self.labios = Some((n, t + PASO));
    }

    /// BtlObjFace_Step: avanza el patrón de habla y pone la forma o el giro de la mandíbula.
    fn paso_boca(&mut self) {
        if !matches!(self.modo, HABLA | HABLA_UNA) {
            return;
        }
        self.t += PASO;
        let fin = clave_habla(self.patron as usize, self.claves as usize - 1).map_or(0.0, |k| k.0);
        if fin <= self.t {
            if self.modo == HABLA_UNA {
                return self.reposo();
            }
            self.elegir_patron();
        }
        let (p, t) = (self.patron as usize, self.t);
        if self.hueso {
            self.forma = 0;
            for i in 1..self.claves as usize {
                let (Some(a), Some(b)) = (clave_mandibula(self.pista as usize, i - 1),
                    clave_mandibula(self.pista as usize, i)) else { return };
                if a.0 == t {
                    self.giro = a.1;
                    return;
                }
                if a.0 < t && t < b.0 {
                    self.giro = a.1 + (b.1 - a.1) * (t - a.0) / (b.0 - a.0);
                    return;
                }
                if b.0 == t {
                    self.giro = b.1;
                    return;
                }
            }
        } else {
            for i in 1..self.claves as usize {
                let (Some(a), Some(b)) = (clave_habla(p, i - 1), clave_habla(p, i)) else {
                    self.forma = 0;
                    return;
                };
                if a.0 <= t && t <= b.0 {
                    self.forma = a.1;
                    return;
                }
            }
        }
    }

    /// Un paso de 30 Hz (BtlObj_UpdateFace). `labios(frase, clave)`: (fotograma, habla).
    pub fn paso(&mut self, labios: &dyn Fn(usize, usize) -> Option<(f32, bool)>) {
        self.paso_ojos();
        for c in self.calla.iter_mut() {
            *c = c.saturating_sub(1); // BtlChar_TickVoiceTimers
        }
        // BtlObj_SetSubState(2): sin pista (BtlObjMdl_HasLipTrack) o con la boca fija no cambia nada
        let espera = self.pedida.is_some() && !self.suena && self.aguarda < AGUARDA;
        self.aguarda += espera as u8;
        if let Some(n) = if espera { None } else { self.pedida.take() } {
            if !self.fija() && labios(n as usize, 0).is_some() {
                self.modo = LABIOS;
                self.labios = Some((n, 0.0));
                self.elegir_pista();
            }
        }
        self.paso_labios(labios);
        self.paso_boca();
    }

    /// Malla de la boca, 0..7 (formas 1..8).
    pub fn forma(&self) -> Option<usize> {
        (self.activa && self.forma > 0).then(|| self.forma as usize - 1)
    }
    /// Textura de la cara (BtlObj_GetFaceTexture): 0 y 1 los ojos, 2..5 las formas 5..8 (solo con su malla).
    pub fn textura(&self) -> Option<usize> {
        if !self.activa {
            None
        } else if self.forma >= 5 && self.mallas >> (self.forma - 1) & 1 != 0 {
            Some(self.forma as usize - 3)
        } else if self.ojo_fijo > 0 {
            Some(self.ojo_fijo as usize - 1)
        } else {
            (self.cierre > 0).then_some(0)
        }
    }
    /// Giro x del nodo 0x31 si la boca se mueve (BtlObj_IsJawActive).
    pub fn mandibula(&self) -> Option<f32> {
        (self.activa && self.hueso && self.modo != REPOSO).then_some(self.giro)
    }
}

static mut CARAS: [Cara; 3] = [Cara::nueva(0x1234), Cara::nueva(0x9876), Cara::nueva(0x5555)];

/// La cara de un peleador (0 jugador, 1 rival) o del partner de las técnicas (2, graficos/partner.rs).
pub fn cara(lado: usize) -> &'static mut Cara {
    unsafe { &mut (*(&raw mut CARAS))[lado.min(2)] }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Tablas inventadas con la forma de las del juego: patrones 0 3 6 .. y 0 5 .., mandíbula 0 -> 0.2 -> 0.
    fn nueva() -> Cara {
        static UNA: std::sync::Once = std::sync::Once::new();
        UNA.call_once(|| {
            let t = unsafe { &mut *(&raw mut TABLAS) };
            t[..8].copy_from_slice(b"BT3F\x01\0\0\0");
            let pone = |t: &mut [u8; TAM_TABLAS], o: usize, k: &[(i16, i16)]| {
                for (i, (f, s)) in k.iter().enumerate() {
                    t[8 + o + i * 4..][..2].copy_from_slice(&f.to_le_bytes());
                    t[8 + o + i * 4 + 2..][..2].copy_from_slice(&s.to_le_bytes());
                }
            };
            pone(t, PATRONES[0].0, &[(0, 0), (4, 2), (8, 3), (10, 4), (12, 3), (16, 2), (20, 0)]);
            pone(t, PATRONES[1].0, &[(0, 0), (4, 2), (8, 4), (14, 2), (20, 0)]);
            // espera de cada queja: 0.5 s
            let v = unsafe { &mut *(&raw mut VOCES) };
            v[..8].copy_from_slice(b"BT3V\x01\0\0\0");
            for k in 0..57 {
                v[8 + k * 8 + 4..][..4].copy_from_slice(&0.5f32.to_le_bytes());
            }
            for p in 0..8 {
                for (i, (f, x)) in [(0u32, 0.0f32), (10, 0.2), (12, 0.2), (30, 0.0)].iter().enumerate() {
                    let o = 8 + MANDIBULA + p * 0x40 + i * 16;
                    t[o..o + 4].copy_from_slice(&x.to_le_bytes());
                    t[o + 12..o + 16].copy_from_slice(&f.to_le_bytes());
                }
            }
        });
        let mut c = Cara::nueva(1);
        (c.activa, c.mallas) = (true, 0x1F);
        c
    }
    const NADA: &dyn Fn(usize, usize) -> Option<(f32, bool)> = &|_, _| None;

    #[test]
    fn la_boca_espera_a_la_voz() {
        let habla: &dyn Fn(usize, usize) -> Option<(f32, bool)> = &|_, i| [(0.0, true), (200.0, false)].get(i).copied();
        let mut c = nueva();
        c.suena = false;
        c.frase(0);
        (0..5).for_each(|_| c.paso(habla));
        assert_eq!(c.modo, REPOSO, "la voz aún no suena");
        c.suena = true;
        c.paso(habla);
        assert_eq!(c.modo, HABLA);
        // sin voz, al segundo
        let mut c = nueva();
        c.suena = false;
        c.frase(0);
        (0..AGUARDA).for_each(|_| c.paso(habla));
        assert_eq!(c.modo, REPOSO);
        c.paso(habla);
        assert_eq!(c.modo, HABLA);
    }

    #[test]
    fn parpadea() {
        let mut c = nueva();
        // objeto recién creado: el primer parpadeo sale en el segundo paso
        c.paso(NADA);
        assert_eq!(c.textura(), None);
        c.paso(NADA);
        assert_eq!(c.textura(), Some(0));
        let (mut cerrados, mut veces, mut antes) = (1, 1, true);
        for _ in 0..1800 {
            c.paso(NADA);
            let x = c.textura() == Some(0);
            cerrados += x as i32;
            veces += (x && !antes) as i32;
            antes = x;
        }
        assert!((10..=21).contains(&veces), "{veces}");
        assert!((veces * 3 - 4..=veces * 5).contains(&cerrados), "{cerrados} en {veces}");
        // con los ojos fijos la cuenta se para
        c.eventos(1 << 27);
        let e = c.espera;
        for _ in 0..200 {
            c.paso(NADA);
        }
        assert!(c.espera == e && c.textura() == Some(1));
    }

    #[test]
    fn eventos_y_animacion_nueva() {
        let mut c = nueva();
        c.hueso = true;
        c.eventos(1 << 24);
        assert!(c.forma() == Some(4) && c.textura() == Some(2) && c.mandibula() == Some(0.0));
        // una boca fija no cede a una frase, a una queja ni al flag 0x96
        c.frase(0);
        c.queja(0);
        c.dolor(true, false);
        c.paso(&|_, i| [(0.0, true), (90.0, false)].get(i).copied());
        assert_eq!(c.forma(), Some(4));
        c.dolor(false, false);
        assert_eq!(c.forma(), Some(4));
        c.eventos(1 << 25);
        assert_eq!(c.mandibula(), Some(ABIERTA));
        c.animacion();
        assert!(c.forma().is_none() && c.mandibula().is_none() && c.textura().is_none());
        c.eventos(1 << 27);
        assert_eq!(c.textura(), Some(1));
        c.eventos(1 << 28);
        assert_eq!(c.textura(), None);
        // una forma 5..8 sin malla no cambia la textura
        c.eventos(1 << 26);
        assert_eq!(c.textura(), None);
    }

    #[test]
    fn sigue_la_pista_de_labios() {
        let mut c = nueva();
        // calla 0..10, habla 10..60 y acaba
        let pista = |n: usize, i: usize| {
            if n == 4 { [(0.0, false), (10.0, true), (60.0, false)].get(i).copied() } else { None }
        };
        c.frase(4);
        let v: std::vec::Vec<u8> = (0..32).map(|_| { c.paso(&pista); c.forma }).collect();
        assert!(v[..5].iter().all(|&x| x == 0) && v[30..].iter().all(|&x| x == 0), "{v:?}");
        // cada patrón empieza y acaba con la boca del modelo, y al hablar no sale la forma 1 (dientes apretados)
        assert!(v[5] == 0 && v[14] == 0 && v[7..13].iter().all(|&x| (2..=4).contains(&x)), "{v:?}");
        assert!(v.iter().all(|&x| x != 1) && v.contains(&4), "{v:?}");
        assert_eq!(c.modo, REPOSO);
        // una frase sin pista no cambia nada
        c.frase(3);
        c.paso(&pista);
        assert_eq!(c.modo, REPOSO);
    }

    #[test]
    fn queja_y_dolor() {
        let mut c = nueva();
        c.queja(0);
        for _ in 0..9 {
            c.paso(NADA);
            assert_eq!(c.modo, HABLA_UNA);
        }
        c.paso(NADA);
        assert!(c.modo == REPOSO && c.forma().is_none());
        // la misma queja calla 15 actualizaciones; otro tipo, no
        c.queja(0);
        assert_eq!(c.modo, REPOSO);
        c.queja(1);
        assert_eq!(c.modo, HABLA_UNA);
        for _ in 0..10 {
            c.paso(NADA);
        }
        // flag 0x96: la forma 1, también en mitad de una queja; al soltarlo, reposo
        c.queja(0);
        c.dolor(true, false);
        c.paso(NADA);
        assert_eq!(c.forma(), Some(0));
        c.animacion();
        assert_eq!(c.forma(), Some(0));
        c.dolor(false, false);
        assert_eq!(c.forma(), None);
        // sin archivo no se mueve nada
        c.activa = false;
        c.dolor(true, false);
        assert!(c.forma().is_none() && c.textura().is_none());
    }

    #[test]
    fn ojos_cerrados_y_golpe_de_la_cola() {
        let mut c = nueva();
        c.ojos_cerrados(true);
        for _ in 0..50 {
            c.paso(NADA);
            assert_eq!(c.textura(), Some(0));
        }
        c.ojos_cerrados(false);
        assert_eq!(c.textura(), None);
        // los ojos que fija una animación no los suelta el flag bajado
        c.eventos(1 << 27);
        c.ojos_cerrados(false);
        assert_eq!(c.textura(), Some(1));
        // un golpe de la cola: 30 actualizaciones de boca de dolor, que esperan al final de la secuencia
        c.golpe_cola();
        for _ in 0..40 {
            c.dolor(false, true);
            c.paso(NADA);
            assert_ne!(c.forma(), Some(0));
        }
        let n = (0..60).filter(|_| { c.dolor(false, false); c.paso(NADA); c.forma() == Some(0) }).count();
        assert_eq!(n, 30);
    }

    #[test]
    fn mandibula_interpolada() {
        let mut c = nueva();
        c.hueso = true;
        c.queja(0);
        c.paso(NADA);
        assert!((c.mandibula().unwrap() - 0.04).abs() < 1e-5 && c.forma().is_none());
        for _ in 0..4 {
            c.paso(NADA);
        }
        assert!((c.mandibula().unwrap() - 0.2).abs() < 1e-5);
    }
}
