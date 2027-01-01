//! Rival del test de batalla: el mismo personaje que el jugador (combate espejo: comparte modelo y animaciones) con las
//! reacciones del juego a los golpes, sin IA todavía. Fuentes: src/battle/btl_act_a.c (BtlAct_HitStaggerHandler
//! 0xBD / 0xC0..0xCA, BtlAct_ActionCBtoCC 0xCB / 0xCC, BtlAct_GroundBounceHandler 0xCD, BtlAct_LaunchedHandler 0xCE,
//! BtlAct_ActionCFtoD1, BtlAct_KnockBackHandler 0xD4, BtlAct_BlowAwayHandler 0xD5 / 0xD6 / 0xDF, BtlAct_LieDownHandler
//! 0xD8, BtlAct_FallHandler 0xD9, BtlActB_PickDownAnim, BtlActB_UpdateMashRate), btl_act_c.c (BtlAct_DownHandler
//! 0xDA..0xDE, BtlAct_GetUpHandler 0xE1..0xE5), btl_act_j.c (BtlAct_QueueReaction: reacción -> acción),
//! btl_char_hit.c (BtlHit_ApplyHit: reacción según el estado, empuje, espalda, sacudida; BtlHit_CheckGuard /
//! BtlHit_ApplyGuard y BtlColl_GetGuardKind: la guardia), btl_act_c.c (BtlAct_GuardHandler 0x38), btl_act_f.c
//! (BtlAct_SuperRushSequenceHandler, lado de la víctima). Tiempo como batalla.rs: la velocidad y los contadores
//! cambian cada dos cuadros, la posición avanza la mitad de la velocidad en cada cuadro.

use crate::objetos::Objetos;
use crate::batalla::{Defensor, Esquiva, Golpe, KiBlastGolpe, Params, Tec, Victima, atan2};

const PI: f32 = core::f32::consts::PI;
/// Vida del rival. El juego la saca de la tabla de personajes (gauge healthMax, no exportada): 10000 por barra;
/// aquí 5 barras (aproximación).
pub const SALUD_MAX: i32 = 50000;
/// chr + 0xFC8, "fuerza de la reacción" 0..1 (btl_act_b.h, inferido): escala la subida de 0xCE, el tiempo de 0xD4 y
/// cuánto ayuda machacar botones. Parece la escala de la reacción de BtlHit_ApplyHit (react.scale: 1.0 en los
/// agarres, atacante + 0xD78 × BtlParam_GetHitReactScale en el resto), que no está exportada: 1.0.
const FUERZA_REACCION: f32 = 1.0; // sin la carga del atacante (`Golpe::carga`)

fn kmh(v: f32) -> f32 {
    v * 1000.0 / 3600.0 / 30.0 * 0.1
}
fn acercar(cur: f32, obj: f32, paso: f32) -> f32 {
    if cur + paso < obj {
        cur + paso
    } else if cur - paso > obj {
        cur - paso
    } else {
        obj
    }
}
fn ang(a: f32) -> f32 {
    let mut a = a;
    while a > PI {
        a -= 2.0 * PI;
    }
    while a < -PI {
        a += 2.0 * PI;
    }
    a
}
fn grados(g: f32) -> f32 {
    g * PI / 180.0
}
fn sin(a: f32) -> f32 {
    unsafe { psp::math::sinf(a) }
}
fn cos(a: f32) -> f32 {
    unsafe { psp::math::cosf(a) }
}

/// El mando de un luchador que reacciona (BlowAwayHandler / LieDownHandler lo miran), juntado por actualización.
#[derive(Clone, Copy, Debug, Default)]
pub struct MandoVictima {
    /// Un botón de cara pulsado (BTLB_ANY_FACE: □ △ ○ X).
    pub cara_p: bool,
    /// Direcciones pulsadas / mantenidas (bits `MANDO_IZQ` / `MANDO_DER` / `MANDO_ARRIBA` / `MANDO_ABAJO`).
    pub dir_p: u8,
    pub dir_h: u8,
}

pub const MANDO_IZQ: u8 = 1;
pub const MANDO_DER: u8 = 2;
pub const MANDO_ARRIBA: u8 = 4;
pub const MANDO_ABAJO: u8 = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RAccion {
    /// 0xB: de pie (anim 0), mirando al jugador
    Neutral,
    /// 0xBD, 0xC0..0xCA: tambaleo en el sitio, una animación
    Tambaleo,
    /// 0xD4: retroceso a 700 km/h (0xBD inicio, 0xBE bucle, 0xBF final) -> tumbado
    Retroceso,
    /// 0xCF / 0xD0: empujado hacia atrás a 500 km/h (0xBB / 0xC5) fuera del vuelo -> tumbado
    Empujado,
    /// 0xD5 / 0xD6: sale volando en vuelo 50 / 15 actualizaciones a 1000 / 2000 km/h (0xC3 en bucle) -> caída 0xD9
    Volando,
    /// 0xD7 (BtlAct_BlowRecoverHandler): se recupera en el aire tras machacar botones saliendo volando: 0x18D (0x18E
    /// en el aire), la velocidad a la mitad y frenando 50 km/h -> 0xB.
    Recupera,
    /// 0x25 / 0x27 / 0x28 (BtlAct_RecoverHandler, btl_act_e.c): al llegar al suelo saliendo volando con ↓ (0x27; 0x25
    /// sin vuelo) o ↑ con el objetivo fijado (0x28) mantenidos: anims 0xFE / 0xFF / 0x101, gasta el ki de +0x48 -> 0xB
    /// (0x28 y 0x2A -> 0x19: `sigue`).
    RecuperaSuelo,
    /// 0xE8 / 0xE9 (BtlAct_ActionE8E9): saliendo volando, libre, contra el límite del escenario (0xE8: se gira y sale
    /// a 700 km/h) o contra el rival (0xE9: parado): anim 0xD0 / 0xD1 (aire) -> 0xB.
    Choque,
    /// 0xE7 (BtlAct_ActionE7): choca contra una pared saliendo volando: anim 0xC8 / 0xC9 -> 0xDB / 0xD9.
    Pared,
    /// 0xD9: cae sin control (0xC6) hasta el suelo -> 0xDC
    Cayendo,
    /// 0xE6 (BtlAct_ActionE6, btl_act_c.c:329): se recupera en el aire (anim 0xEA, 0xEB de espaldas) de cara al rival,
    /// en vuelo y frenando 50 km/h; pasado el 40 % ya decide (el port lo suelta a neutral con algo en el mando) -> 0xB.
    RecuperaAire,
    /// 0xCB / 0xCC: aturdido largo (0xAE) al ritmo de machacar botones; 0xCC se inclina hacia atrás -> neutral
    Aturdido,
    /// 0xD3 / 0xE0 (BtlAct_StunHandler / BtlAct_AirStunHandler): paralizado (0xB7 de pie; 0xD2 / 0xD3 en el suelo)
    /// hasta
    /// que se acaba la cuenta `paralisis`, que baja antes machacando -> 0xB / tumbado
    Paralizado,
    /// 0xCD: contra el suelo (0xDC, luego 0xDD) deslizando a 50 km/h -> 0xDB
    Rebote,
    /// 0xCE: lanzado hacia arriba a 1200 km/h (0xDA subiendo, 0xDB cayendo) a 1000 km/h -> al tocar el suelo 0xDC
    Lanzado,
    /// 0xDA..0xDD: en el suelo tras un derribo (0xB9 / 0xCA / 0xCC / 0xCE) -> 0xDB -> tumbado
    Suelo,
    /// 0xD8: tumbado (0xD2 rápido / 0xD5), 90 actualizaciones -> levantarse
    Tumbado,
    /// 0xE1: levantarse (0xE2)
    Levantarse,
    /// 0x139..0x13B: víctima de la secuencia de un rush (animaciones +0x1C.. del bloque de la técnica)
    Victima,
    /// 0x38: guardia (0xEF; retroceso 0xF0 con el flag 0x66, rotura 0xF5 con el 0x67), con `guardia` puesto
    Guardia,
    /// 0xB8: agarrado y lanzado (anim 0x97) delante del jugador que lanza (0xB7); al acabar, la reacción del registro
    /// (+0x20, BtlAct_QueueReaction(react.unk4)) en la dirección del lanzamiento (BtlAct_Thrown)
    Agarrado,
    /// 0x133..0x135 (BtlAct_SuperRushCaughtHandler): atrapado por una técnica sin secuencia (`empezar_captura`).
    Capturado,
    /// 0xEA: sin ki (flag 0xBE, BtlDecide_Common máscara 4): anim 0xD4 en bucle hasta recuperar el ki
    SinKi,
    /// 0xBF (BtlAct_DraggedDown, src/battle/btl_act_h_b.c): arrastrado hacia abajo por el jugador (en 0xBE), pegado a
    /// él (0xC3, o 0xC4 en el aire, en bucle); al tocar el suelo o una pared, 500 de daño, sacudida y 0xDE
    Arrastrado,
    /// Modo agresivo: lo mueve la batalla del oponente con IA (cpu.rs, la misma `Batalla` que el jugador); el rival
    /// solo copia su posición y su animación (`luchar`) hasta que un golpe lo saca de ahí
    Luchando,
}

/// El flag 0x8000 de una animación (BtlAnim_GetFlags): las de quien recibió el golpe por la espalda. Sin la tabla
/// (`comun_animflags.bin`), las que lo llevan en los datos.
fn anim_de_espaldas(anim: usize) -> bool {
    if crate::anim::hay_flags_anim() {
        return crate::anim::flags_anim(anim) & 0x8000 != 0;
    }
    matches!(anim, 0xA2..=0xA5 | 0xAA..=0xAD | 0xAF | 0xB1 | 0xBA | 0xBC | 0xC0..=0xC2 | 0xC4 | 0xC7 | 0xC8 | 0xCB | 0xCD
        | 0xCF | 0xD1 | 0xD3 | 0xD6 | 0xD8 | 0xD9 | 0xE9 | 0xEB | 0x17D | 0x184 | 0x18E)
}

impl RAccion {
    pub fn nombre(self) -> &'static str {
        match self {
            RAccion::Neutral => "neutral",
            RAccion::Tambaleo => "tambaleo",
            RAccion::Retroceso => "retroceso",
            RAccion::Empujado => "empujado",
            RAccion::Volando => "sale volando",
            RAccion::Recupera => "se recupera en el aire",
            RAccion::RecuperaAire => "recuperacion en el aire (0xE6)",
            RAccion::RecuperaSuelo => "se recupera al llegar al suelo",
            RAccion::Pared => "choca contra la pared",
            RAccion::Choque => "rebota",
            RAccion::Cayendo => "cayendo",
            RAccion::Aturdido => "aturdido",
            RAccion::Paralizado => "paralizado",
            RAccion::Rebote => "contra el suelo",
            RAccion::Lanzado => "lanzado arriba",
            RAccion::Suelo => "derribado",
            RAccion::Tumbado => "tumbado",
            RAccion::Levantarse => "levantandose",
            RAccion::Victima => "secuencia",
            RAccion::Guardia => "guardia",
            RAccion::Agarrado => "agarrado",
            RAccion::Capturado => "atrapado",
            RAccion::SinKi => "sin ki",
            RAccion::Luchando => "luchando (IA)",
            RAccion::Arrastrado => "arrastrado",
        }
    }
}

/// Lo que le están drenando (cola de daño de quien lo sujeta, chr + 0xDAC..0xDC4).
#[derive(Clone, Copy, Default)]
struct Drenaje {
    vida: i32,
    vida_paso: i32,
    ki: i32,
    ki_paso: i32,
    desde: f32,
    hasta: f32,
}

/// Lo que `empujar_fuera` guarda del primer paso de la actualización: de dónde salió cada uno, lo que anduvo y lo puesto.
#[derive(Clone, Copy)]
struct SepMedio {
    ini: [f32; 2],
    jug: [f32; 2],
    mov: [f32; 2],
    mov_j: [f32; 2],
    hecho: [f32; 2],
}

pub struct Rival {
    pub pos: [f32; 3],
    pub yaw: f32,
    pub anim: usize,
    pub f: f32,
    /// El empujón del golpe (pose +0x70, m por actualización), aparte de la velocidad: BtlMove_SetImpulse lo pone si es
    /// mayor que el que queda y BtlMove_ApplyImpulse lo suma a la posición y le quita 2000 km/h / 30 cada vez.
    impulso: [f32; 2],
    /// La suma de los radios de los dos (como `Batalla::radio_par`).
    pub radio_par: f32,
    /// La altura del jugador si lleva el flag 0x1A (salto, dash): entonces solo se empujan a la misma altura.
    pub jugador_encima: Option<f32>,
    /// Flag 0x42 solo (principio de un paso, acción 0x40): los golpes no lo tocan, los ki blasts sí.
    pub sin_golpes: bool,
    /// `batalla::radio_esfera` de su personaje.
    pub radio_esfera: f32,
    /// Flag 0xF de la última actualización: el escenario lo tuvo en el suelo en alguno de sus dos pasos.
    piso: bool,
    /// Normal del contacto de la esfera del cuerpo con el escenario en la última actualización.
    normal_pared: Option<[f32; 3]>,
    /// Flag 0x20 (BtlColl_UpdateGround): despedido, ha roto un objeto del escenario en esta actualización.
    rompio: bool,
    /// Centro de esa esfera al acabar el paso anterior.
    centro_ant: [f32; 3],
    /// Posición de este paso antes de separar a los dos luchadores (la instantánea 1 del juego).
    libre: [f32; 3],
    sep_medio: Option<SepMedio>,
    /// Lo que se ha movido por su propia acción en la última actualización (pose +0x30) y su primer paso.
    propio: [f32; 3],
    propio_1: [f32; 3],
    /// Reacción recién puesta por un golpe: su acción empieza en la actualización siguiente (`paso`).
    recien: bool,
    /// Lo que anduvo en el primer paso de la actualización (con la raíz): lo que le falta si un golpe la corta.
    mov_medio: [f32; 3],
    /// El segundo paso de la actualización del golpe: la reacción sigue sin empezar.
    espera_golpe: bool,
    /// Golpe parado en guardia (flags 0x66 / 0x67, `true` la rotura): su retroceso empieza en el `paso` siguiente.
    guardia_pend: Option<bool>,
    /// Nivel de dureza de BtlHit_ApplyHit sin la penetración del ataque (`dureza`): con ella por encima de 0 y el flag
    /// 4 del ataque (0x10 en los ki blasts), no se inmuta (reacción 2).
    pub dureza: i32,
    /// Luchando, su acción es una técnica (0x105..0x132): los ki blasts no le hacen nada (`impacto_ki`).
    pub en_tecnica: bool,
    /// La de los ki blasts: la misma cuenta con la habilidad 0x45 en vez de la 0x46.
    pub dureza_kb: i32,
    /// +0xE18 (`Puestas::firme`): ningún golpe que no lo lance lo inmuta.
    pub firme: bool,
    /// Una habilidad lo tiene aguantando (+0xE14 o +0xE18): sin la pose de poca vida.
    pub aguanta: bool,
    /// Sus objetos Z y los del que le pega.
    pub objetos: Objetos,
    pub atacante: Objetos,
    /// Su maldad es cero: la 0x2D5 no le hace nada (btl_char_coll_b.c:509).
    pub sin_maldad: bool,
    /// Con los objetos, el ki que toca en este segundo, y si la habilidad 0x18 le está gastando el ki (flag 0x98).
    pub drenando_ki: bool,
    /// BtlParam_GetFlags & 4 (los cuerpos duros): no inmutarse les cuesta 2000 de ki.
    pub cuerpo_duro: bool,
    /// Con `guardia_pend`: la animación de retroceso de una guardia a tiempo (0 = la de la pose).
    guardia_forzada: usize,
    /// Flag 0x40 (el combo 0x44) del luchador que copia `luchar`.
    pub flag_40: bool,
    /// Golpe de combo parado con el flag 0x40: el empuje para la batalla, que sigue con su acción.
    pub parado_combo: Option<[f32; 2]>,
    /// BtlChar_IsFrozen en esta actualización (combate/parada.rs): no hace nada de ella.
    pub congelado: bool,
    /// La parada que pide el golpe que acaba de recibir (la recoge el bucle principal).
    pub pide_parada: Option<crate::parada::DeGolpe>,
    /// El fotograma con el que acabó el paso anterior: una animación termina al empezar una actualización del juego.
    f_ant: f32,
    /// Dónde estaba al empezar la actualización del juego anterior a esta (`pos_tick`, la de esta): lo que se ha movido
    /// desde ahí es `moved` (pose +0x30).
    pos_act: [f32; 3],
    pos_tick: [f32; 3],
    /// BtlActB_PickDownAnim pidió otra animación en la actualización anterior.
    tumbado_pide: Option<usize>,
    /// El último ki blast que le dio no lo movió (BTL_REACT_NOFLINCH): sin quejido.
    pub ni_se_inmuta: bool,
    /// Actualizaciones que lleva la animación de tumbado.
    tumbado_n: u16,
    /// Longitud de `anim`: la pone el bucle principal al abrir el movimiento.
    pub largo: f32,
    pub bucle: bool,
    pub accion: RAccion,
    pub salud: i32,
    /// Vida máxima de su personaje (`Params::vida_max`).
    pub salud_max: i32,
    pub fusionado: bool,
    /// Golpes seguidos (se reinicia al volver a neutral).
    pub combo: u32,
    v: f32,
    mdir: [f32; 2],
    vy: f32,
    /// Suelo, flags 0xF / 0x1F y esfera del cuerpo contra el escenario (colision.rs); lo actualiza `colisionar`.
    pub cuerpo: crate::colision::Cuerpo,
    /// Flags 0x17 y 7: el ring del Torneo.
    pub ring: crate::torneo::Ring,
    /// Flags 0x11 / 0x12: el agua del escenario; lo actualiza `colisionar`.
    pub agua: crate::agua::Agua,
    cont: i32,
    /// BtlActB_NextVariant de 0xC0, 0xC1 (cuatro) y 0xC6 (dos)
    pub variante: [u32; 3],
    /// reactCount: veces que ha recibido cada reacción (BtlAct_QueueReaction); se borra al volver a neutral
    cuenta: [u8; 50],
    /// velocidad del vuelo (0xD5 / 0xD6 / 0xDF)
    v_vuelo: f32,
    tick: bool,
    /// Fotogramas de animación por cuadro de 60 Hz (BtlAnim_SetStep / 2: el paso normal es 2 por actualización).
    paso_anim: f32,
    /// work[6] de 0xCB..0xCD: ritmo de machacar (BtlActB_UpdateMashRate), de 1 a 4, empieza en 2.
    tasa: f32,
    /// chr + 0xFE0: actualizaciones que le quedan paralizado (reacciones 23..28).
    paralisis: i32,
    /// chr + 0x1000: pulsaciones que debe antes de levantarse con poca vida (4), y la animación anterior (la cuenta no
    /// empieza hasta la segunda de las de estar derribado, flag 0x800).
    debe: i32,
    anim_prev: usize,
    /// La que había al llegar el último golpe (para la traza).
    anim_golpe: usize,
    /// Medidor + 0x28 (BtlChar_PostScene, btl_char_mgr.c:1222): menos de una barra de vida, sin Max Power ni el bit
    /// 0x80
    /// de +0x00 de sus parámetros (los androides). Para levantarse hay que machacar.
    poca_vida: bool,
    /// En Max Power (flag 6): lo pone cpu.rs.
    pub max_power: bool,
    /// 0xCB (ritmo escalado por la fuerza de la reacción) / 0xCC (se inclina).
    escalado: bool,
    inclina: bool,
    /// Acción del juego en `Suelo` (0xDA..0xDD) y en `Empujado` (0xCF..0xD1).
    sub: u16,
    /// Acción que pide la recuperación al acabar, en vez de 0xB: 0x19 (el dash contra el rival) o 0xF (`tomar_sigue`).
    sigue: u8,
    /// Inclinación hacia delante del modelo (BtlMove_SetLeanX, pose + 0xA0; negativo = hacia atrás).
    pub inclinacion: f32,
    /// Rumbo fijado al entrar en la guardia (BtlAct_GuardHandler, fase 0).
    yaw_guardia: Option<f32>,
    /// Sacudida de la cámara del jugador que pide el último golpe (flag de ataque 0x800: ChrCam_AddShake(atk, …)):
    /// (fuerza, segundos). La lee y la borra el bucle principal.
    pub temblor: Option<(f32, f32)>,
    /// `temblor` va también a la cámara del que pega (flag de ataque 0x800).
    pub temblor_dos: bool,
    /// BtlCharApi_ShakeCamsNear: las cámaras cercanas (la recoge el bucle principal).
    pub temblor_cerca: Option<crate::camara_juego::Cerca>,
    /// Altura de su modelo (BtlCharApi_GetHeight, para el techo de BtlMove_ClampToStage); la pone el bucle principal.
    pub altura: f32,
    /// Flags de contacto del paso anterior: 0x14 (BtlMove_ClampToStage: tocó el cilindro del escenario) y 0x5E
    /// (BtlMove_PushOut: el empuje entre los dos lo movió).
    limite: bool,
    /// Flag 0x16: lo paró el fondo del escenario (BtlMove_ClampToStage).
    en_fondo: bool,
    empujado: bool,
    /// Muñeco de entrenamiento que se queda en guardia (opción del menú de test: el rival aún no tiene IA).
    pub guardia: bool,
    /// El último golpe lo paró la guardia (para el aviso en pantalla).
    pub bloqueado: bool,
    /// La guardia repelió al atacante (resultados 6 / 7: flag 0x6F en el atacante -> 0xCA). Lo lee el bucle principal.
    pub repele: bool,
    /// Actualizaciones tumbado sin vida (K.O.).
    ko_t: i32,
    /// Cómo acaba la secuencia de rush en curso: el bloque de lanzamiento (thr) que BtlColl_StartThrow copia a la
    /// víctima: (+0x14D aterrizaje, flags de la técnica).
    fin_secuencia: (i8, u32),
    /// `Tec::salida` de esa técnica.
    salida: [f32; 2],
    /// La cola lleva el daño de la secuencia de un rush: BtlMember_Damage con 0x180 (ni la mitad ni la escala del
    /// combo).
    cola_rush: bool,
    drena: Drenaje,
    /// Animaciones empezadas (flag 0x2B, BTL_ANIM_FLAG_NEW) y raíz del cuadro anterior con su animación y cuenta
    /// (pose->rootPos): el movimiento de raíz (`mover_raiz`).
    anim_n: u32,
    raiz_prev: Option<(usize, u32, [f32; 3])>,
    /// Colocación común de la secuencia de un rush (batalla::Victima::origen): la víctima sale de ahí con su raíz.
    vic_origen: [f32; 3],
    /// Dónde lo dejó `sujetar` en el segundo paso de la actualización (la instantánea 1) y si lo hizo.
    pos_sujeto: [f32; 3],
    sujeto_ya: bool,
    /// Lo que el suelo o las paredes lo movieron estando sujeto: para el que lo sostiene (`Batalla::empujon`).
    pub empuje_sosten: [f32; 3],
    /// Ya salió de la secuencia y el atacante sigue en ella.
    pub vic_suelta: bool,
    /// Altura de la raíz (port) que `mover_raiz` puso en `pos` en la secuencia y en 0xFF;
    /// el dibujo la resta (`pos_dibujo`).
    raiz_y: f32,
    /// Agarrado: reacción que sigue al lanzamiento y hacia dónde mira el que lanza (lo pone el bucle principal).
    pendiente: i32,
    pub yaw_jugador: f32,
    /// Es la copia del jugador (`Cpu::jug`): sus decisiones en 0xE6 las toma su batalla.
    es_jugador: bool,
    /// Agarrado: el que lanza aún lo sostiene (flag 0x8B; `Batalla::sostiene`). Lo pone el bucle principal.
    pub sostenido: bool,
    /// Agarrado: el giro en y de la raíz de su animación en este fotograma (`anim::yaw_raiz`, radianes del juego).
    pub giro_raiz: f32,
    /// Agarrado: actualizaciones sostenido (las del fundido de 0.3 s lo acercan poco a poco).
    n_sosten: i32,
    /// Agarrado y ya sin sostener: actualizaciones, y el cabeceo con el que avanza (BtlActThrow_SetReleaseHeading).
    n_suelto: i32,
    cabeceo_suelta: f32,
    /// Barras del rival (BtlMemberGauge): ki y blast, como las del jugador; las mueve `barras` (BtlAct_UpdateGauges) y
    /// las gastan la guardia (resultado 5: coste de guardia del registro) y el rush parado (−20000).
    pub ki: f32,
    pub blast: i32,
    /// Flag 0xBE: sin ki (lo pone quedarse a 0 al gastar en la guardia); recupera con BtlParam_GetKiRecoverRate hasta
    /// BtlParam_GetGaugeB y mientras tanto pasa a 0xEA en vez de neutral.
    pub sin_ki: bool,
    /// Held flag 0xE (vuelo): lo pone el golpe con el flag 0x40 del registro (BtlHit_ApplyHit,
    /// src/battle/btl_char_hit.c); con él BtlMove_ApplyGravity frena la vertical en vez de caer (tambaleos 0xBD /
    /// 0xC0..0xCA, aturdido 0xCB / 0xCC, neutral en el aire). Lo bajan el retroceso 0xD4, el empujado 0xCF..0xD1, el
    /// lanzado 0xCE, la caída 0xD9 y el tumbado (BtlChar_ClearFlag(chr, 0xE) en sus manejadores de
    /// src/battle/btl_act_a.c)
    pub vuelo: bool,
    /// Tipo de movimiento guardado al recibir el golpe (chr + 0xFBC, BtlAct_IsAirMotion(chr, 1)): aire si la animación
    /// del rival tenía el flag 0x8000; elige las variantes de aire de los tambaleos y del aturdido
    aire: bool,
    /// Ángulos A / B (radianes) del registro del agarre: hacia dónde sale al soltarlo.
    suelta: (f32, f32),
    /// Rumbo (port) del lanzado al agarrarlo y, ya girado por la raíz de 0x97 / 0x189 (BtlAct_Thrown fase 0,
    /// BtlActThrow_TurnByRootYaw), el `facing` desde el que sale (BtlActThrow_SetReleaseHeading).
    rumbo_agarre: f32,
    rumbo_suelta: Option<f32>,
    /// Daño del lanzamiento por aplicar (la cola de daño del que lanza, chr + 0xD94, BtlActThrow_SetupDamage,
    /// btl_act_f.c:3217): sin eventos de golpe en la animación, todo al acabar el lanzamiento (flag 0x8C,
    /// BtlMembers_UpdateQueuedDamage, btl_char_member.c:838), que es cuando se suelta al lanzado.
    dano_lanz: i32,
    /// La cola del que lanza la lleva el bucle principal (`preparar_cola_lanz` / `evento_lanz`): golpes que quedan y
    /// daño por golpe. Sin ella (el que lanza es la IA) todo llega al soltarlo.
    cola_externa: bool,
    /// Un golpe de técnica lo atrapó (reacciones 0x1D: Some(false), 0x1E: Some(true)): lo recoge quien llama.
    pub captura: Option<bool>,
    /// Flag 0xAF: el oponente sigue en una técnica. Lo pone quien llama en cada paso.
    pub captor: bool,
    /// BtlParam_GetUnk2 = 4 (gigante).
    pub gigante: bool,
    cola_golpes: i32,
    cola_por: i32,
    /// Pasos de 60 Hz que la animación sigue quieta en el fotograma 0 (BtlAnim_Advance(chr, 1) mientras dura el
    /// fundido de 0.3 s de BtlAct_Thrown).
    retener: u8,
    /// gBtlChars->frame (lo pone el bucle principal), para BtlChar_FrameMod.
    pub cuadro: u32,
    /// thr.unk34: BtlChar_FrameMod(2) al empezar la secuencia (con el flag 0x400 de la técnica acaba en neutral).
    sale_neutral: bool,
    /// Resultado de la última guardia (BtlHit_ApplyGuard): el 5 suma 50000 al medidor +0xD80 del atacante.
    pub resultado_guardia: i32,
    /// Lo que hizo el último golpe recibido para su chispa (combate/chispa.rs): BtlHit_ApplyHit (`Golpe`) o
    /// BtlHit_ApplyGuard con su resultado (`Guardia`); None si no llegó a ninguno de los dos (no golpeable, parado
    /// sin efectos).
    pub efecto_golpe: Option<crate::chispa::Resultado>,
    /// La reacción del último golpe, para su voz (None con el flag de ataque 0x400: callado).
    pub voz_golpe: Option<i32>,
    /// Veces que ha empezado una acción o una reacción (combate/sonidos.rs).
    entradas: u32,
    /// Flag 0x70: el último golpe dio el resultado 7 de la guardia (contra la postura 0x67..0x69, `guardia_e` a 4).
    pub contra: bool,
    /// Flag 0x7F del atacante: el último golpe dio la reacción 49 y el rival pasó a 0xBF; el que golpea pasa a 0xBE
    /// (BtlHit_ApplyHit -> BtlAct_CheckForced). Lo lee y lo baja el bucle principal.
    pub arrastre: bool,
    /// El que lo arrastra sigue en 0xBE (BtlOpp_GetSeenAction): mientras tanto lo sigue pegado. Lo pone el bucle
    /// principal antes de `paso`.
    pub arrastrador_sigue: bool,
    /// Agarrado por el lanzamiento en picado (0xBC, BtlAct_SlamThrown; reacción 37) en vez del normal (0xB8).
    pub estampa: bool,
    /// Lo que ve del que lanza en picado (lo pone el bucle principal antes de `paso`): sigue en 0xBB
    /// (BtlOpp_GetSeenAction) y lo sostiene (su flag 0x8B, en 0x96 / 0x99: BtlChars_UpdateHold lo deja pegado y le
    /// pone el flag 0x23).
    pub estampa_sigue: bool,
    pub estampa_sostiene: bool,
    /// Lo que pidió la fase 2 de BtlAct_SlamThrown en 0x9A para la actualización siguiente (0x9B, 0xE6 o 0).
    estampa_pide: u16,
    /// Flag 0x42 (sin contacto posible) del oponente con IA en este paso (lo pone cpu.rs: acción 0x40, pasos de
    /// desvanecimiento); con él no es golpeable.
    pub intocable: bool,
    /// El mando del luchador mientras reacciona (solo la copia del jugador en cpu.rs; el rival y la IA no tienen):
    /// lo que pulsó / mantiene en la actualización en curso.
    pub mando: MandoVictima,
    /// flags2 de su parámetro (+0x14), BtlParam_GetRecoverKiCost (+0x48) y si tiene el objetivo fijado (flag 5).
    pub flags2: u32,
    pub coste_recuperar: f32,
    /// Su parámetro no lo deja volar (BtlParam_CanFly): se recupera con 0x25 en vez de 0x27.
    pub no_vuela: bool,
    pub fijado: bool,
    /// actionFrame de BlowAwayHandler.
    vol_t: i32,
    /// BlowAwayHandler: pulsaciones machacadas (work[3]).
    machaque: i32,
    /// Cabeceo del rumbo con el que sale volando o retrocede (0 = horizontal; positivo hacia arriba): el flag 0x94 de
    /// un ataque con el flag 0x100 (BtlHit_ApplyHit: turnPitch = −ángulo B) que BtlAct_ApplyFlag94 pone en el rumbo, y
    /// BtlMove_Step con el modo de dirección 5 (atrás con el cabeceo) de 0xD4 / 0xD5 / 0xD6 / 0xDF.
    cabeceo_vuelo: f32,
    /// Quejas pedidas (bit = tipo de voz 0..4, BtlChar_PlayVoice): las recoge el bucle principal para la cara.
    pub voces: u8,
    /// react.silent: el lanzamiento en curso no lleva queja (flag de ataque 0x400).
    pub silencio: bool,
    /// Parámetro +0x7C del personaje (BtlParam_GetDamageTakenScale): lo copia `barras` de los parámetros.
    pub escala_dano: f32,
    /// La curva 7 de sus estadísticas (BtlStat_GetScale7): se trunca aparte.
    pub escala_defensa: f32,
    /// Le han dado mientras atacaba (el bit 2 de los flags de su animación): flag 0x71 del que le pega, «Counter!».
    pub contragolpe: bool,
    /// `Params::escala_reaccion` de este luchador (la pone el bucle principal) y la fuerza de la reacción en curso
    /// (chr + 0xFC8, btl_char_hit.c:1233: 1 en el agarre, la carga sola con el flag 0x2000000 del ataque, si no la
    /// carga × la escala).
    pub escala_reaccion: f32,
    fuerza: f32,
    /// chr->actionFrame: actualizaciones desde que entró en la acción en curso.
    t_acc: i32,
    /// Dónde estaba el oponente en el último paso (para mirarlo: BtlMove_TurnYaw modo 2).
    oponente: [f32; 3],
}

/// BtlColl_GetGuardKind (src/battle/btl_char_hit.c): tipo de guardia de la animación (0 = ninguna).
/// El nivel de dureza de BtlHit_ApplyHit (btl_char_hit.c:1163) y BtlColl_HitByBlast (btl_char_coll_b.c:606) del
/// defensor `d` contra el atacante `a` (`mp`: en Max Power): flags 4 / 8 de cada personaje, y las habilidades de Max
/// Power (BtlAct_TestPoweredSkill) 0x40 del defensor (Power Guard) y 0x100 del atacante, la habilidad de Blast 1 del defensor
/// (`dura`, +0xE14) y los objetos Z de los dos.
pub fn dureza(d: &Params, d_mp: bool, dura: bool, a: &Params, a_mp: bool, ki_blast: bool) -> i32 {
    let bit = |f: u32, b: u32| (f & b != 0) as i32;
    bit(d.flags, 4) - bit(d.flags, 8) - bit(a.flags, 4) + bit(a.flags, 8)
        + (d_mp && d.flags3 & 0x40 != 0) as i32 - (a_mp && a.flags3 & 0x100 != 0) as i32
        + dura as i32 + d.objetos.aguante(ki_blast, &a.objetos, a_mp)
}

fn tipo_guardia(anim: usize) -> u8 {
    match anim {
        0xEF | 0xF0 => 1,
        0xF1 | 0xF2 => 2,
        0xF3 | 0xF4 => 3,
        0xEC | 0xF5 => 4,
        0xF7 => 5,
        _ => 0,
    }
}

/// BtlHit_GetVoiceKind (btl_char_hit.c:158): tipo de queja de una reacción.
fn voz_reaccion(reaccion: i32) -> u8 {
    match reaccion {
        5..=10 | 29 | 30 | 35 | 36 | 42 | 47 | 48 => 1,
        15..=17 | 19 => 2,
        18 | 40 | 41 => 3,
        12 | 13 | 23..=28 | 38 | 39 => 4,
        _ => 0,
    }
}

/// Tras un K.O. el juego cierra el asalto (BtlActB_TickMemberChange -> 0xF6, cambio de miembro o fin del combate; sin
/// portar). En el test el rival se recupera con la vida llena pasados estos segundos tumbado.
const KO_SEGUNDOS_TEST: i32 = 5;

impl Rival {
    #[inline(never)]
    /// La copia del jugador (`Cpu::jug`).
    pub fn del_jugador() -> Self {
        let mut r = Self::nuevo();
        r.es_jugador = true;
        r
    }

    #[inline(never)]
    pub fn nuevo() -> Self {
        Rival {
            pos: [0.0, 0.0, -3.0],
            yaw: 0.0,
            anim: 0,
            f: 0.0,
            f_ant: 0.0,
            pos_act: [0.0; 3],
            pos_tick: [0.0; 3],
            tumbado_pide: None,
            ni_se_inmuta: false,
            tumbado_n: 0,
            recien: false,
            mov_medio: [0.0; 3],
            espera_golpe: false,
            guardia_pend: None,
            dureza: 0,
            dureza_kb: 0,
            en_tecnica: false,
            firme: false,
            aguanta: false,
            objetos: Objetos::NADA,
            atacante: Objetos::NADA,
            sin_maldad: false,
            drenando_ki: false,
            cuerpo_duro: false,
            guardia_forzada: 0,
            flag_40: false,
            parado_combo: None,
            congelado: false,
            pide_parada: None,
            impulso: [0.0; 2],
            piso: false,
            radio_esfera: crate::colision::RADIO_CUERPO,
            normal_pared: None,
            rompio: false,
            centro_ant: [0.0; 3],
            libre: [0.0; 3],
            sep_medio: None,
            propio: [0.0; 3],
            propio_1: [0.0; 3],
            radio_par: 0.9,
            jugador_encima: None,
            sin_golpes: false,
            largo: 1.0,
            bucle: true,
            accion: RAccion::Neutral,
            salud: SALUD_MAX,
            salud_max: SALUD_MAX,
            fusionado: false,
            combo: 0,
            v: 0.0,
            mdir: [0.0, 1.0],
            vy: 0.0,
            cuerpo: crate::colision::Cuerpo::nuevo(),
            agua: Default::default(),
            cont: 0,
            variante: [0; 3],
            cuenta: [0; 50],
            v_vuelo: 0.0,
            tick: false,
            paso_anim: 1.0,
            tasa: 2.0,
            paralisis: 0,
            debe: 0,
            anim_prev: 0,
            anim_golpe: 0,
            poca_vida: false,
            max_power: false,
            escalado: false,
            inclina: false,
            sub: 0,
            sigue: 0,
            inclinacion: 0.0,
            yaw_guardia: None,
            temblor: None,
            temblor_dos: false,
            temblor_cerca: None,
            altura: 1.8,
            limite: false,
            en_fondo: false,
            empujado: false,
            guardia: false,
            bloqueado: false,
            repele: false,
            ko_t: 0,
            fin_secuencia: (0, 0),
            salida: [0.0; 2],
            cola_rush: false,
            drena: Drenaje::default(),
            anim_n: 0,
            raiz_prev: None,
            vic_origen: [0.0; 3],
            pos_sujeto: [0.0; 3],
            sujeto_ya: false,
            empuje_sosten: [0.0; 3],
            vic_suelta: false,
            raiz_y: 0.0,
            pendiente: 0,
            yaw_jugador: 0.0,
            es_jugador: false,
            sostenido: false,
            giro_raiz: 0.0,
            n_sosten: 0,
            n_suelto: 0,
            cabeceo_suelta: 0.0,
            // como el jugador (`Batalla::nuevo`): 40000 de ki y un stock al empezar
            ki: 40000.0,
            blast: 100000,
            sin_ki: false,
            vuelo: false,
            aire: false,
            suelta: (0.0, 0.0),
            dano_lanz: 0,
            cola_externa: false,
            captura: None,
            captor: false,
            gigante: false,
            cola_golpes: 0,
            cola_por: 0,
            retener: 0,
            cuadro: 0,
            sale_neutral: false,
            rumbo_agarre: 0.0,
            rumbo_suelta: None,
            resultado_guardia: 0,
            efecto_golpe: None,
            voz_golpe: None,
            entradas: 0,
            contra: false,
            intocable: false,
            mando: MandoVictima::default(),
            flags2: 0,
            machaque: 0,
            coste_recuperar: 20000.0,
            no_vuela: false,
            ring: Default::default(),
            fijado: true,
            vol_t: 0,
            cabeceo_vuelo: 0.0,
            arrastre: false,
            arrastrador_sigue: false,
            estampa: false,
            estampa_sigue: false,
            estampa_sostiene: false,
            voces: 0,
            silencio: false,
            estampa_pide: 0,
            escala_dano: 1.0,
            escala_defensa: 1.0,
            contragolpe: false,
            escala_reaccion: 1.0,
            fuerza: FUERZA_REACCION,
            t_acc: 0,
            oponente: [0.0; 3],
        }
    }

    /// Se le puede golpear. En el juego ninguna acción de daño, derribo, tumbado o levantarse pone el flag 0x42 (el que
    /// anula los golpes en BtlHit_IsVoid): un luchador en el suelo o cayendo recibe golpes, con la reacción B de los
    /// registros (sus animaciones llevan el flag 0x800; en los datos, 14 = derribo 0xDA). Solo la víctima de una
    /// secuencia de rush queda fuera (la secuencia la mueve).
    /// Contacto con el escenario tras moverse en este paso (como `Batalla::colisionar`). El muñeco no tiene nodos:
    /// el pecho (nodo 0x11) a 0.6 de su altura de 1.8 m.
    #[inline(never)]
    pub fn colisionar(&mut self) {
        if self.congelado {
            return;
        }
        // el centro va a la altura del nodo 0x11 de su pose (BtlObjBody_UpdateSphere): tumbado o volando, casi a ras
        let nodo = crate::anim::nodo_pos_rival(0x11).map(|p| -p[1] * 0.1).unwrap_or(1.8 * 0.6);
        self.colisionar_nodo(nodo);
    }

    /// `colisionar` con la altura del nodo 0x11 sobre los pies ya sabida (la del jugador, desde cpu.rs).
    pub fn colisionar_nodo(&mut self, nodo: f32) {
        let r = self.radio_esfera;
        let nodo = if self.accion == RAccion::RecuperaSuelo { nodo - self.raiz_y } else { nodo };
        let alto = crate::colision::alto_centro(nodo, r);
        let mut cu = self.cuerpo;
        let p = self.pos;
        crate::colision::tomar_tocados();
        self.rompio &= !self.tick;
        cu.segundo = !self.tick;
        // sujeto no se pega al suelo: el held flag 0xE de 0xB8 (BtlAct_Thrown) y el 0x58 de la secuencia
        let sujeto = matches!(self.accion, RAccion::Agarrado | RAccion::Victima);
        let despedido = self.despedido();
        crate::colision::fijar_rompibles(crate::destructibles::rompibles(false, despedido));
        cu.paso(&mut self.pos, &mut self.vy, r, alto, self.vuelo || sujeto);
        crate::colision::fijar_rompibles(0);
        // StgCol_FighterBreakObj: despedido contra un objeto rompible lo atraviesa (BtlColl_UpdateGround: sin flag 0xF y
        // con el daño del objeto)
        let avance = [self.pos[0] - self.centro_ant[0], self.pos[1] + alto - self.centro_ant[1], self.pos[2] - self.centro_ant[2]];
        if let Some(d) = crate::destructibles::luchador(crate::colision::tomar_tocados(), false, despedido, avance.map(|x| x * 2.0)) {
            cu.en_suelo = false;
            self.rompio = true;
            self.dano_choque(d);
        }
        self.cuerpo = cu;
        // BtlColl_UpdateGround, al acabar la actualización: los flags 0x11 / 0x12, y al hundirse la caída a la mitad
        if !self.tick && self.agua.mirar(crate::agua::del_escenario(), self.pos[1], cu.suelo, self.altura, self.vy) {
            self.vy *= 0.5;
        }
        // el ring del Torneo: BtlMove_ClampToStage (etapa 8) y los flags de BtlColl_UpdateGround
        if !self.tick && crate::torneo::en_uso() {
            let suelto = self.accion == RAccion::Volando || self.accion == RAccion::Paralizado && self.sub == 0xE0;
            if let Some(y) = self.ring.sujetar(self.pos[1], self.cuerpo.suelo, self.libre(), suelto) {
                self.pos[1] = y;
                self.cuerpo.en_suelo = false;
            }
            self.ring.mirar(self.cuerpo.en_suelo.then_some(self.cuerpo.suelo_flags), self.cuerpo.pared_flags);
        }
        // BtlChar_PostScene: lo que el escenario movió al sujeto desde que lo pegaron a la mano (instantáneas 1 a 4)
        // empuja al que lo sostiene en la actualización siguiente (chr + 0xF30)
        if !self.tick {
            self.empuje_sosten = if core::mem::take(&mut self.sujeto_ya) {
                core::array::from_fn(|k| self.pos[k] - self.pos_sujeto[k])
            } else {
                [0.0; 3]
            };
        }
        // hit->normal (flag 0x1F, work + 0x18070): la del último triángulo que empujó la esfera (StgCol_PushCb)
        // rompiendo un objeto (flag 0x20) ese contacto no cuenta: sigue volando sin 0xE7 ni 0xE8 (BtlMove_TestContact)
        // (el flag dura la actualización: los dos pasos)
        self.normal_pared = cu.normal.filter(|_| !self.rompio);
        // flag 0xF (BtlColl_UpdateGround): solo aterriza si el avance vertical del cuadro es hacia abajo. Saliendo
        // volando (held flag 0xE, sin caer) a ras de una ladera que sube, el empuje lo sube y el juego no pone 0xF
        // (t3/02: sin 0xF de 80 a 84); el port lo daba en el suelo y su normal decidía el choque contra el suelo 0xDD
        let baja = p[1] < self.centro_ant[1] - alto - 1e-4;
        let en_suelo = cu.en_suelo && !(self.accion == RAccion::Volando && self.vuelo && !baja);
        self.centro_ant = [self.pos[0], self.pos[1] + alto, self.pos[2]];
        self.piso = en_suelo || (!self.tick && self.piso);
    }

    /// Flag 0xA (BtlAct_BlowAwayHandler, BtlAct_Thrown, BtlAct_SlamThrown, BtlAct_DraggedDown).
    pub fn despedido(&self) -> bool {
        matches!(self.accion, RAccion::Volando | RAccion::Agarrado | RAccion::Arrastrado)
    }

    /// BtlAct_GetHeight: altura sobre el suelo de la última sonda.
    pub fn altura_sobre_suelo(&self) -> f32 {
        self.pos[1] - self.cuerpo.suelo
    }

    /// Modo agresivo (cpu.rs): en este paso lo mueve la batalla del oponente con IA; copia su posición, rumbo,
    /// animación (`nueva`: empezada otra vez) y barras, y queda en `Luchando` o, si esa batalla está en guardia
    /// (BtlAct_GuardHandler), en `Guardia` con `guardia` puesto (para `parar` y `guarda_de_frente`). Como al volver a
    /// neutral, borra el combo y las cuentas de reacciones.
    #[allow(clippy::too_many_arguments)]
    pub fn luchar(&mut self, pos: [f32; 3], yaw: f32, anim: usize, f: f32, bucle: bool, nueva: bool, guardia: bool,
                  ki: f32, blast: i32) {
        self.tick = !self.tick;
        self.accion = if guardia { RAccion::Guardia } else { RAccion::Luchando };
        self.guardia = guardia;
        self.v = 0.0;
        if nueva || anim != self.anim {
            self.anim_n = self.anim_n.wrapping_add(1);
        }
        self.pos = pos;
        self.yaw = yaw;
        self.anim = anim;
        self.f = f;
        self.bucle = bucle;
        self.v = 0.0;
        self.vy = 0.0;
        self.paso_anim = 1.0;
        self.inclinacion = 0.0;
        self.combo = 0;
        self.cuenta = [0; 50];
        self.raiz_prev = None;
        self.ki = ki;
        self.blast = blast;
        self.bloqueado = false;
        self.repele = false;
        self.contra = false;
    }

    /// Animaciones empezadas (flag 0x2B): cambia cuando una reacción pone una animación (para cpu.rs).
    pub fn cuenta_anim(&self) -> u32 {
        self.anim_n
    }

    /// Peticiones de efectos de la reacción de este paso (efectos/combate_fx.rs). El polvo del choque del cuerpo contra
    /// el suelo (0xDC) es una deducción: en lo descompilado la petición 0x35 solo se ha encontrado en las llegadas en
    /// picado, no en BtlAct_GroundBounceHandler.
    pub fn fx(&self) -> crate::combate_fx::Pide {
        use crate::combate_fx::{Pide, ARRASTRA, CHOCA, PIES};
        let suelo = self.altura_sobre_suelo() < 0.1;
        let bits = match (self.accion, self.anim) {
            (RAccion::Retroceso | RAccion::Empujado, _) if suelo && self.v > kmh(200.0) => PIES,
            (RAccion::Rebote | RAccion::Suelo, 0xDC) => CHOCA,
            (RAccion::Tumbado, 0xD2 | 0xD3) if suelo && self.v > kmh(300.0) => ARRASTRA,
            _ => 0,
        };
        Pide { bits, n: self.anim_n, kaioken: false }
    }

    pub fn golpeable(&self) -> bool {
        !matches!(self.accion, RAccion::Victima | RAccion::Agarrado | RAccion::Arrastrado | RAccion::Capturado)
            && !self.intocable
    }

    /// Lo mismo para un golpe de técnica: atrapado con la reacción 0x1E no lleva el flag 0x46 (BtlColl_HitByRush).
    pub fn golpeable_tecnica(&self) -> bool {
        self.golpeable() || self.accion == RAccion::Capturado && self.bucle
    }

    /// Para las pruebas: una reacción de la tabla.
    #[cfg(test)]
    pub fn probar_reaccion(&mut self, reaccion: i32) {
        self.aplicar_reaccion(reaccion);
        self.recien = false;
    }

    /// BtlAnim_GetFlags de la animación actual (`comun_animflags.bin`); None sin la tabla.
    fn flags_anim(&self) -> Option<u32> {
        if crate::anim::hay_flags_anim() { Some(crate::anim::flags_anim(self.anim)) } else { None }
    }

    /// BtlAct_IsAirMotion(chr, 0) (btl_char_action.c:423): la animación actual tiene el flag 0x8000: el juego de
    /// animaciones del golpe recibido por la espalda (boca abajo), no del aire, pese al nombre. Los flags 0x35 / 0x36
    /// que la fuerzan no están.
    fn anim_aire(&self) -> bool {
        anim_de_espaldas(self.anim)
    }

    /// La variante de una animación según `anim_aire`: (`frente`, `espalda`).
    fn var(&self, frente: usize, espalda: usize) -> usize {
        if self.anim_aire() { espalda } else { frente }
    }

    /// Cayendo sin control (0xD9), para las pruebas del simulador.
    #[cfg(test)]
    pub fn lanzar_abajo_de_prueba(&mut self) {
        self.caer();
    }

    /// BtlMember_GetHealthRatio.
    pub fn vida(&self) -> f32 {
        if self.salud_max > 0 { self.salud as f32 / self.salud_max as f32 } else { 1.0 }
    }

    /// Cabeceo con el que avanza: el del lanzamiento en las acciones cuya dirección lo conserva (0xD4, 0xD5 / 0xD6 /
    /// 0xDF y 0xD7 con los modos 3 / 5; la caída 0xD9 con el 7); en las demás (modo 6) la dirección es horizontal.
    fn cabeceo(&self) -> f32 {
        if matches!(self.accion, RAccion::Retroceso | RAccion::Volando | RAccion::Cayendo | RAccion::Recupera) {
            self.cabeceo_vuelo
        } else {
            0.0
        }
    }

    /// 0xD9 (BtlAct_FallHandler): cae sin control, 0xC6 o 0xC7 de espaldas al golpe.
    /// Baja el held flag 0xE al entrar: la gravedad cuenta desde su primera actualización.
    fn caer(&mut self) {
        self.vuelo = false;
        let a = self.var(0xC6, 0xC7);
        self.poner(RAccion::Cayendo, a, true);
    }

    /// BtlAct_GroundBounceHandler fase 2 al acabar 0xDD (btl_act_a.c:2794): en vuelo, 0xE6 (libre) o 0xD9; en el suelo
    /// y libre, con ↑ / ↓ mantenido 0x25 (0xFE, cuesta ki) y con ← / → 0xE2 / 0xE3; si no, 0xDB (t17/02).
    fn acabar_rebote(&mut self) {
        let d = self.mando.dir_h;
        if self.vuelo {
            if self.libre() { self.recuperar_aire() } else { self.caer() }
        } else if self.libre() && d != 0 {
            let lado = d & (MANDO_IZQ | MANDO_DER);
            if self.aire {
                self.yaw = ang(self.yaw + PI);
            }
            if lado != 0 {
                let a = if lado & MANDO_DER != 0 { self.var(0xE6, 0xE7) } else { self.var(0xE4, 0xE5) };
                self.poner(RAccion::Levantarse, a, false);
            } else {
                self.pagar_ki(self.coste_recuperar);
                self.poner(RAccion::RecuperaSuelo, 0xFE, false);
                self.sub = 0x25;
            }
        } else {
            self.suelo(0xDB);
        }
    }

    /// 0xE1 (BtlAct_GetUpHandler): se levanta, 0xE2 boca arriba o 0xE3 boca abajo.
    fn levantar(&mut self) {
        let a = self.var(0xE2, 0xE3);
        self.poner(RAccion::Levantarse, a, false);
    }

    /// BtlMove_TestContact (btl_char_move.c:162): el rumbo del vuelo (`mdir` con `cabeceo_vuelo`) contra la normal del
    /// suelo que pisa: Some(true) = suelo (normal a menos de 45° de la vertical), Some(false) = ladera que cuenta como
    /// pared, y a menos de 70° de ir derecho hacia ella; None si no lo toca o no va hacia él. Mira los dos contactos:
    /// el
    /// suelo que pisa y el de la esfera del cuerpo; el suelo va antes que la pared.
    fn contra_suelo(&self) -> Option<bool> {
        self.contacto_hacia(cos(grados(70.0)))
    }

    /// El último triángulo que empujó la esfera del cuerpo es de una pared elástica (flag 0x40).
    fn pared_elastica(&self) -> bool {
        self.cuerpo.pared_flags.is_some_and(|f| f & 0x40 != 0)
    }

    /// BtlMove_TestContact con el coseno `tope` (menos de −1: hacia cualquier lado, el ángulo −2π del juego).
    fn contacto_hacia(&self, tope: f32) -> Option<bool> {
        let c = cos(self.cabeceo_vuelo);
        let hacia = |n: &[f32; 3]| {
            -(n[0] * self.mdir[0] * c + n[1] * sin(self.cabeceo_vuelo) + n[2] * self.mdir[1] * c) > tope
        };
        // saliendo volando solo cuenta el flag 0xF (`colisionar`): a ras de suelo la altura es 0 sin haber aterrizado
        let volando = self.accion == RAccion::Volando && self.vuelo;
        let pisa = self.piso || (!volando && self.altura_sobre_suelo() <= 0.0);
        let toca = [if pisa { Some(self.normal_suelo()) } else { None }, self.normal_pared];
        let mut r = None;
        for n in toca.iter().flatten().filter(|n| hacia(n)) {
            r = Some(r == Some(true) || n[1] >= 0.707);
        }
        r
    }

    /// Normal del suelo bajo el luchador (pose + 0xC0).
    fn normal_suelo(&self) -> [f32; 3] {
        crate::colision::suelo(self.pos[0], self.pos[2], self.pos[1] + 1.0).map(|s| s.1).unwrap_or([0.0, 1.0, 0.0])
    }

    /// Lo mismo para la animación `anim` estando en el aire (pruebas).
    #[cfg(test)]
    fn anim_aire_de(&self, anim: usize) -> bool {
        anim_de_espaldas(anim)
    }

    /// The heading it leaves with. Some animations turn the body around with their root (0xEB, 0xE0, 0xE1, 0x100 and 0x102, about half a turn), and
    /// their actions raise the flag 0x33 when they end: BtlChar_ApplyRootYaw (btl_char_ctl_d.c:132) passes that turn to the heading.
    pub fn rumbo_al_salir(&self) -> f32 {
        if self.gira() { ang(self.yaw - self.giro_raiz) } else { self.yaw }
    }

    /// Whether `giro_raiz` has to follow the animation that is playing.
    pub fn gira(&self) -> bool {
        matches!((self.accion, self.anim), (RAccion::RecuperaAire, 0xEB) | (RAccion::Tambaleo, 0xE0 | 0xE1) | (RAccion::RecuperaSuelo, 0x100 | 0x102))
    }

    fn poner(&mut self, a: RAccion, anim: usize, bucle: bool) {
        self.yaw = self.rumbo_al_salir();
        self.giro_raiz = 0.0;
        if self.accion != a {
            self.entradas = self.entradas.wrapping_add(1);
            self.t_acc = 0;
            self.paso_anim = 1.0;
            self.inclinacion = 0.0;
        }
        if a != RAccion::Guardia || !matches!(anim, 0xEF | 0xF1 | 0xF3) {
            self.yaw_guardia = None; // al volver a entrar (o tras parar un golpe) se fija otra vez
        }
        self.accion = a;
        if self.anim != anim {
            self.anim_prev = self.anim;
        }
        if self.anim != anim || !bucle {
            self.f = 0.0;
            self.f_ant = 0.0;
            self.anim_n = self.anim_n.wrapping_add(1); // BtlAnim_Play: flag 0x2B
        }
        self.anim = anim;
        self.bucle = bucle;
    }

    /// `termino` se cumplirá tras avanzar la animación en este paso.
    fn acaba_ahora(&self) -> bool {
        !self.bucle && self.tick && self.f >= self.largo - 0.1
    }

    fn termino(&self) -> bool {
        !self.bucle && self.tick && self.f_ant >= self.largo - 0.1
    }

    /// BtlAnim_GetProgress.
    /// Para las pruebas: pone una acción y animación (con su `sub`), la velocidad vertical y el progreso.
    #[cfg(test)]
    pub fn probar_estado(&mut self, a: RAccion, anim: usize, vy: f32, progreso: f32) {
        self.poner(a, anim, true);
        self.sub = anim as u16;
        self.cont = 1000;
        self.vy = vy;
        self.largo = 10.0;
        self.f = progreso * 10.0;
    }
    #[cfg(test)]
    pub fn probar_vy(&self) -> f32 {
        self.vy
    }

    fn progreso(&self) -> f32 {
        if self.largo > 0.0 { (self.f / self.largo).min(1.0) } else { 1.0 }
    }

    /// BtlActB_PickDownAnim: deslizando a más de 300 km/h 0xD2, si no 0xD5.
    fn anim_tumbado(&self) -> usize {
        let m = [self.pos[0] - self.pos_act[0], self.pos[1] - self.pos_act[1], self.pos[2] - self.pos_act[2]];
        if self.agua.hundido {
            self.var(0xD7, 0xD8) // flotando
        } else if crate::sqrt(m[0] * m[0] + m[1] * m[1] + m[2] * m[2]) > kmh(300.0) {
            self.var(0xD2, 0xD3)
        } else {
            self.var(0xD5, 0xD6)
        }
    }

    /// Acción tumbado 0xD8 (BtlAct_GetDownAction, BtlAct_LieDownHandler) con la animación de BtlActB_PickDownAnim, en
    /// bucle (BtlAnim_AdvanceLoop). Se levanta pasadas 90 actualizaciones si está libre (vivo).
    fn tumbar(&mut self) {
        if self.paralisis > 0 && !self.ko() {
            // BtlAct_GetDownAction: 0xE0 mientras dure la parálisis
            let a = self.var(0xD2, 0xD3);
            self.poner(RAccion::Paralizado, a, true);
            self.sub = 0xE0;
            return;
        }
        let a = self.anim_tumbado();
        self.poner(RAccion::Tumbado, a, true);
        (self.tumbado_pide, self.tumbado_n) = (None, 1);
        self.cont = 91; // actionFrame > 90
        self.ko_t = 0;
    }

    /// BtlChar_IsDead (vida del miembro activo a 0): ni se defiende ni se levanta (BtlChar_IsFree es falso).
    /// La acción del juego que corresponde al estado del rival (lo que ve el jugador con BtlOpp_GetSeenAction; los
    /// tipos 1..8 de la tabla de ataques del roster la piden: 0xD4, 0xD5, 0xD0, 0xCD, 0xCB, 0xC6, 0xC7 / 0xC8, 0xCE).
    /// Los tambaleos salen de su animación (BtlAct_QueueReaction); la víctima de una secuencia da 0x139 (la primera).
    #[inline(never)]
    pub fn id_juego(&self) -> u16 {
        match self.accion {
            RAccion::Neutral => 0xB,
            RAccion::Guardia => 0x38,
            RAccion::SinKi => 0xEA,
            RAccion::Luchando => 0xB,
            RAccion::Arrastrado => 0xBF,
            RAccion::Agarrado => if self.estampa { 0xBC } else { 0xB8 },
            RAccion::Victima => 0x139,
            RAccion::Capturado => 0x133,
            RAccion::Tambaleo => match self.anim {
                0xA6..=0xA9 => 0xC1,
                0xB3 => 0xC2,
                0xB4 => 0xC3,
                0xB0 => 0xC4,
                0xB2 => 0xC5,
                0xB5 | 0xB6 => 0xC6,
                0xE0 => 0xC7,
                0xE1 => 0xC8,
                _ => 0xC0,
            },
            RAccion::Retroceso => 0xD4,
            RAccion::Empujado => self.sub,
            // 0xD5 a 1000 km/h, 0xD6 a 2000 km/h y 0xDF con la animación 0xC6
            RAccion::Volando => {
                if matches!(self.anim, 0xC6 | 0xC7) {
                    0xDF
                } else if self.v_vuelo > kmh(1500.0) {
                    0xD6
                } else {
                    0xD5
                }
            }
            RAccion::Cayendo => 0xD9,
            RAccion::Recupera => 0xD7,
            RAccion::RecuperaAire => 0xE6,
            RAccion::RecuperaSuelo => self.sub,
            RAccion::Pared => 0xE7,
            RAccion::Choque => self.sub,
            RAccion::Aturdido => if self.inclina { 0xCC } else { 0xCB },
            RAccion::Paralizado => self.sub,
            RAccion::Rebote => 0xCD,
            RAccion::Lanzado => 0xCE,
            RAccion::Suelo => 0xDA,
            RAccion::Tumbado => 0xD8,
            RAccion::Levantarse => 0xE1,
        }
    }

    /// Lo que los sonidos miran de este luchador mientras reacciona (combate/sonidos.rs). Un golpe recién recibido
    /// todavía es la acción de antes: None.
    #[inline(never)]
    pub fn vista_sonido(&self) -> Option<crate::sonidos::Vista> {
        if self.anim_antes().is_some() {
            return None;
        }
        // las acciones que `id_juego` junta para la traza, por su animación
        let id = match self.accion {
            RAccion::Suelo => match self.anim {
                0xB9 | 0xBA => 0xDA,
                0xCC | 0xCD => 0xDC,
                0xCE | 0xCF => 0xDD,
                _ => 0xDB,
            },
            RAccion::Levantarse => match self.anim {
                0xE4 | 0xE5 => 0xE2,
                0xE6 | 0xE7 => 0xE3,
                0xFE => 0xE4,
                _ => 0xE1,
            },
            RAccion::Pared => if matches!(self.anim, 0xD0 | 0xD1) { 0xE8 } else { 0xE7 },
            _ => self.id_juego(),
        };
        Some(crate::sonidos::Vista {
            id,
            entradas: self.entradas,
            anim: self.anim as u16,
            anim_n: self.anim_n,
            vuelo: self.vuelo,
            congelado: self.congelado,
            agua: self.agua,
            en_bucle: self.bucle,
            ranura: -1,
            ki_blast: -1,
            ..Default::default()
        })
    }

    /// Flag 0x96 de las acciones de daño (boca de dolor, animacion/cara.rs): BtlActB_SetReactionFlags (btl_act_a.c:2535)
    /// en 0xBD..0xDF, 0xDA..0xDD, 0xE7..0xEA, y los lanzados 0xB8 / 0xBC / 0xBF (btl_act_h_b.c). No lo ponen la víctima
    /// de una secuencia (0x139), levantarse (0xE1) ni las recuperaciones; con poca vida (`baja`, `Params::poca_vida`)
    /// también tumbado (0xD8, btl_act_a.c:3433) y en neutral (0xB, btl_act_d.c:418).
    pub fn flag_dolor(&self, baja: bool) -> bool {
        use RAccion as R;
        if baja && matches!(self.accion, R::Tumbado | R::Neutral) {
            return true;
        }
        matches!(self.accion, R::Tambaleo | R::Retroceso | R::Empujado | R::Volando | R::Choque | R::Pared | R::Cayendo
            | R::Aturdido | R::Rebote | R::Lanzado | R::Suelo | R::Agarrado | R::SinKi | R::Arrastrado)
    }

    /// Flag 0x137 (ojos cerrados): tumbado sin vida (BtlAct_LieDownHandler) y en neutral con poca vida si el personaje
    /// tiene el bit 0x10000 de sus flags (BtlAct_NeutralHandler).
    pub fn flag_ojos(&self, baja: bool, p: &Params) -> bool {
        self.accion == RAccion::Tumbado && self.ko()
            || self.accion == RAccion::Neutral && baja && p.flags & 0x10000 != 0
    }

    /// BtlChar_PlayVoice de una queja: nada sin vida.
    fn quejarse(&mut self, tipo: u8) {
        if !self.ko() {
            self.voces |= 1 << tipo;
        }
    }

    /// Velocidad y velocidad vertical (para la traza de `guion.rs`).
    pub fn velocidad_traza(&self) -> (f32, f32) {
        (self.v, self.vy)
    }

    /// Empieza el combate con la vida y el ki de su personaje y sin Blast (BtlMember_LoadParams con init).
    pub fn empezar(&mut self, p: &Params) {
        self.salud_max = p.vida_max;
        self.salud = p.vida_max;
        self.ki = p.ki_inicial;
        self.blast = 0;
    }

    /// Cambia de forma: la vida máxima nueva con la misma proporción (btl_char_mgr.c:398).
    pub fn cambiar_vida_max(&mut self, max: i32) {
        // (la de una fusión no cambia: BtlMember_LoadParams con gauge.fused)
        if max != self.salud_max && self.salud_max > 0 && !self.fusionado {
            let r = self.salud as f32 / self.salud_max as f32;
            self.salud = if self.salud > 0 { ((max as f32 * r + 0.5) as i32).clamp(1, max) } else { 0 };
            self.salud_max = max;
        }
    }

    /// BtlActB_TickMemberChange: actualizaciones que lleva tumbado sin vida.
    pub fn lleva_ko(&self) -> i32 {
        if self.accion == RAccion::Tumbado && self.ko() { self.ko_t } else { 0 }
    }

    /// La acción que ha pedido la recuperación que acaba de terminar (0: ninguna).
    pub fn tomar_sigue(&mut self) -> u8 {
        core::mem::take(&mut self.sigue)
    }

    pub fn ko(&self) -> bool {
        self.salud == 0
    }

    /// BtlAct_DownHandler (0xDA..0xDD): 0xDA 0xB9, 0xDB 0xCA, 0xDC 0xCC, 0xDD 0xCE.
    fn suelo(&mut self, id: u16) {
        let a = match id {
            0xDA => self.var(0xB9, 0xBA),
            0xDC => self.var(0xCC, 0xCD),
            0xDD => self.var(0xCE, 0xCF),
            _ => self.var(0xCA, 0xCB),
        };
        if id != 0xDA {
            self.vuelo = false; // BtlAct_DownHandler: todas menos 0xDA bajan el held flag 0xE
        }
        self.poner(RAccion::Suelo, a, false);
        self.sub = id;
        match id {
            0xDC => self.quejarse(0),
            0xDD | 0xDE => self.quejarse(1),
            _ => {}
        }
    }

    /// BtlActB_UpdateMashRate: cada botón de cara pulsado suma `add` al ritmo de la animación (entre 1 y 4), que vuelve
    /// hacia 2 × add a 4 por segundo; add es 1, o con `escalado` pasado el 20 % de la animación 0.5 + 0.5 ×
    /// (1 − fuerza). Una vez por actualización.
    fn ritmo_machacar(&mut self, escalado: bool) {
        let add = if escalado && self.progreso() > 0.2 { (1.0 - self.fuerza) * 0.5 + 0.5 } else { 1.0 };
        if self.libre() && self.mando.cara_p {
            self.tasa += add;
        }
        self.tasa = self.tasa.clamp(1.0, 4.0);
        self.paso_anim = self.tasa / 2.0;
        self.tasa = acercar(self.tasa, add * 2.0, 4.0 / 30.0);
    }

    /// Reacción del juego (BtlAct_QueueReaction) a la acción de reacción y su animación (BtlAct_HitStaggerHandler).
    fn reaccionar(&mut self, reaccion: i32) {
        // reactCount; las reacciones 5..13, 35, 36, 42, 45..47 por segunda vez o más se vuelven la 0x10 (empujado)
        let mut reaccion = reaccion;
        if (0..50).contains(&reaccion) {
            let c = &mut self.cuenta[reaccion as usize];
            *c = c.saturating_add(1).min(100);
            if *c >= 2 && matches!(reaccion, 5..=13 | 35 | 36 | 42 | 45..=47) {
                reaccion = 0x10;
            }
        }
        // sin vida, las reacciones leves se vuelven la 0xF (empujado)
        if self.salud == 0 && matches!(reaccion, 2..=9 | 23..=25 | 42..=48) {
            reaccion = 0xF;
        }
        self.aplicar_reaccion(reaccion);
    }

    /// La acción de daño de una reacción (la tabla de BtlAct_QueueReaction), sin sus reglas.
    fn aplicar_reaccion(&mut self, reaccion: i32) {
        self.recien = true;
        self.entradas = self.entradas.wrapping_add(1);
        self.anim_golpe = self.anim;
        // btl_act_a.c:2662: parado en seco (speed = fallSpeed = 0), también si venía volando (t55: el rayo del remate)
        let tambaleo = |s: &mut Rival, anim: usize| {
            s.poner(RAccion::Tambaleo, anim, false);
            s.v = 0.0;
            s.vy = 0.0;
        };
        match reaccion {
            // BtlAct_HitStaggerHandler: con el tipo guardado de aire, 0xC0 0xA2.., 0xC1 0xAA.., 0xC2..0xC6 0xB1
            4 => {
                let v = self.variante[1];
                self.variante[1] = (v + 1) % 4;
                let base = if self.aire { 0xAA } else { 0xA6 };
                tambaleo(self, base + v as usize); // 0xC1
            }
            5 => tambaleo(self, if self.aire { 0xB1 } else { 0xB3 }), // 0xC2
            6 => tambaleo(self, if self.aire { 0xB1 } else { 0xB4 }), // 0xC3
            7 | 43 | 46 => tambaleo(self, if self.aire { 0xB1 } else { 0xB0 }), // 0xC4
            8 | 44 => tambaleo(self, if self.aire { 0xB1 } else { 0xB2 }), // 0xC5
            9 | 42 | 45 | 47 | 48 => {
                if self.aire {
                    tambaleo(self, 0xB1); // 0xC6
                } else {
                    let v = self.variante[2];
                    self.variante[2] = (v + 1) % 2;
                    tambaleo(self, 0xB5 + v as usize); // 0xC6
                }
            }
            35 => tambaleo(self, 0xE0), // 0xC7
            36 => tambaleo(self, 0xE1), // 0xC8
            // 15 / 16: empujado 0xCF (0xBB) / 0xD0 (0xC5) a 500 km/h fuera del vuelo; 38: 0xD1 (0x17C) en el sitio
            15 | 16 | 38 => {
                let (a, id) = match reaccion {
                    15 => (if self.aire { 0xBC } else { 0xBB }, 0xCF),
                    16 => {
                        // BtlAct_ActionCFtoD1: 0xD0 por la espalda da antes media vuelta (la animación es de frente)
                        if self.aire {
                            self.yaw = ang(self.yaw + PI);
                        }
                        (0xC5, 0xD0)
                    }
                    _ => (if self.aire { 0x17D } else { 0x17C }, 0xD1),
                };
                self.poner(RAccion::Empujado, a, false);
                self.sub = id;
            }
            // 17 / 18 / 40: sale volando 0xD5 (50 actualizaciones a 1000 km/h, 0xC3) / 0xD6 (15 a 2000 km/h, 0xC3) /
            // 0xDF (32 a 2000 km/h, 0xC6), en bucle, sin caer (held flag 0xE, fallSpeed = 0)
            17 | 18 | 40 => {
                let (a, t, v) = match reaccion {
                    17 => (if self.aire { 0xC4 } else { 0xC3 }, 50, 1000.0),
                    18 => (if self.aire { 0xC4 } else { 0xC3 }, 15, 2000.0),
                    _ => (if self.aire { 0xC7 } else { 0xC6 }, 32, 2000.0),
                };
                self.poner(RAccion::Volando, a, true);
                self.reempezar(); // BtlAnim_Play: un golpe en pleno vuelo la empieza otra vez
                self.bucle = true;
                self.machaque = 0;
                self.vol_t = 0;
                self.cont = crate::torneo::tiempo(t, self.vida());
                self.v_vuelo = kmh(v);
                self.vy = 0.0;
                self.vuelo = true; // BtlAct_BlowAwayHandler: BtlChar_SetHeldFlag(chr, 0xE)
            }
            // 10: lanzado hacia arriba 0xCE: fallSpeed = (fuerza × 0.3 + 0.7) × −1200 km/h (hacia arriba)
            10 => {
                self.poner(RAccion::Lanzado, 0xDA, true);
                self.vy = (self.fuerza * 0.3 + 0.7) * kmh(1200.0);
            }
            // 11: contra el suelo 0xCD (0xDC -> 0xDD)
            11 => {
                self.poner(RAccion::Rebote, 0xDC, false);
                self.tasa = 2.0;
            }
            // 12 / 39: 0xCB y 13: 0xCC, aturdido largo (0xAE) parado (speed = fallSpeed = 0)
            12 | 13 | 39 => {
                // aire: 0xAF (BtlAct_ActionCBtoCC)
                self.poner(RAccion::Aturdido, if self.aire { 0xAF } else { 0xAE }, false);
                self.escalado = reaccion != 13;
                self.inclina = reaccion == 13;
                self.tasa = 2.0;
                self.v = 0.0;
                self.vy = 0.0;
            }
            // 23..25: paralizado 0xD3 (0xB7), 26..28: 0xE0 (0xD2 / 0xD3), 15 / 30 / 45 actualizaciones si no lo estaba
            // ya
            // (btl_act_j.c:903)
            23..=28 => {
                let suelo = reaccion >= 26;
                let a = if !suelo { 0xB7 } else if self.aire { 0xD3 } else { 0xD2 };
                if self.anim == a {
                    // BtlAnim_Play: cada golpe la empieza otra vez
                    self.f = 0.0;
                    self.f_ant = 0.0;
                    self.anim_n = self.anim_n.wrapping_add(1);
                }
                self.poner(RAccion::Paralizado, a, true);
                self.sub = if suelo { 0xE0 } else { 0xD3 };
                if self.paralisis <= 0 {
                    self.paralisis = 15 * ((reaccion - 23) % 3 + 1);
                }
            }
            // 14 / 31 / 32 / 33: al suelo 0xDA / 0xDB / 0xDC / 0xDD
            14 => self.suelo(0xDA),
            31 => self.suelo(0xDB),
            32 => self.suelo(0xDC),
            33 => self.suelo(0xDD),
            // 49: arrastrado 0xBF (BtlAct_DraggedDown fase 0: 0xC4 en el aire —tipo de movimiento guardado o viniendo
            // de 0xD5; sin la prueba del cabeceo < 10°—, si no 0xC3; sin velocidad) y el flag 0x7F para el atacante
            49 => {
                let aire = self.aire || self.accion == RAccion::Volando;
                self.poner(RAccion::Arrastrado, if aire { 0xC4 } else { 0xC3 }, true);
                self.v = 0.0;
                self.vy = 0.0;
                self.cont = 0;
                self.arrastre = true;
            }
            // 19 retroceso 0xD4 (los agarres 20 / 22 / 37 entran por `golpe` como Agarrado; aquí solo si llegan como
            // reacción pendiente, que los datos no tienen)
            19 | 20 | 22 | 37 => {
                self.poner(RAccion::Retroceso, if self.aire { 0xC0 } else { 0xBD }, false);
                // chr + 0xFC8 × 15 actualizaciones
                self.cont = crate::torneo::tiempo((self.fuerza * 15.0) as i32, self.vida());
                self.vy = 0.0;
            }
            _ => {
                // 2, 3, 21 y el resto: 0xC0 con cuatro variantes (aire: 0xA2..0xA5)
                let v = self.variante[0];
                self.variante[0] = (v + 1) % 4;
                let base = if self.aire { 0xA2 } else { 0x9E };
                tambaleo(self, base + v as usize);
            }
        }
    }

    /// BtlDecide_Main(0x10000000) (btl_act_h_b.c:2170) en las reacciones que lo miran (btl_act_a.c: 0xB9..0xCE, 0xD4..
    /// 0xD6): libre y con 5000 de vida. El tambaleo pide además el rival cerca (flag 0x13): aquí siempre, porque el
    /// golpe acaba de llegar.
    pub fn puede_onda(&self) -> bool {
        self.libre() && self.salud >= 5000
            && matches!(self.accion, RAccion::Tambaleo | RAccion::Aturdido | RAccion::Rebote | RAccion::Lanzado
                | RAccion::Empujado | RAccion::Retroceso | RAccion::Volando)
    }

    /// Lo que la IA de este luchador sabe que puede hacer mientras reacciona (fighter + 0x1288, BtlColl_AddActionBit):
    /// BtlAct_ActionCFtoD1 (btl_act_a.c:2991), 0x25 y 0x26; BtlAct_BlowAwayHandler (:3263 y :3275), pasados 8 cuadros y
    /// con el ki de +0x48, 0x25 y 0x2A, y con flags2 & 0x40, 0xD7. Falta la de la caída (:3538, 0x25 en la actualización en
    /// que toca el suelo) y la onda 0x42 (el oponente del port no la hace desde una reacción).
    pub fn marcas_ia(&self) -> u64 {
        const M25: u64 = 0x200_0000_0000;
        if !self.libre() {
            return 0;
        }
        match self.accion {
            RAccion::Empujado => M25 | 0x400_0000_0000,
            RAccion::Volando => {
                let r = if self.vol_t > 8 && self.ki >= self.coste_recuperar { M25 | 0x800_0000_0000 } else { 0 };
                r | if self.flags2 & 0x40 != 0 { 0x1000_0000_0000 } else { 0 }
            }
            _ => 0,
        }
    }

    /// BtlChar_IsFree: con vida, sin el flag 0xBE (sin ki) y sin la cuenta de parálisis +0xFE0.
    pub fn libre(&self) -> bool {
        !self.ko() && self.accion != RAccion::SinKi && self.paralisis <= 0
    }

    /// Flag 0xE7: el juego enseña el icono del botón (○; BtlCtrl_GetChangePrompt) porque machacando sale antes. Vale
    /// cualquiera de los cuatro botones de cara. Lo levantan BtlActB_UpdateMashRate (0xCB..0xCD),
    /// BtlAct_BlowAwayHandler
    /// (0xD5 / 0xD6 / 0xDF con flags2 & 0x40), los derribados con poca vida (0xD8, 0xD9, 0xDA..0xDE), la parálisis y
    /// quedarse sin ki (btl_char_action.c:862 / 1018, con el flag de animación 0x10000).
    pub fn pide_machacar(&self) -> bool {
        let quieto = crate::anim::flags_anim(self.anim) & 0x10000 != 0;
        if self.ko() {
            return false;
        }
        if (self.paralisis > 0 || self.sin_ki) && quieto {
            return true;
        }
        self.libre() && match self.accion {
            RAccion::Aturdido | RAccion::Rebote => true,
            RAccion::Volando => self.flags2 & 0x40 != 0,
            RAccion::Tumbado | RAccion::Cayendo | RAccion::Suelo => self.poca_vida,
            _ => false,
        }
    }

    /// BtlHit_CheckDodge (src/battle/btl_char_hit.c:499) + BtlHit_CheckArmor con este luchador de defensor (`d`: lo que
    /// se mira de su batalla), antes de la guardia y de la reacción (BtlHit_TestHit). Libre, sin el flag 0x5A y con
    /// una animación de flags 0xB1 (movimiento, reacciones de golpe, guardia): con la ventana +0x1068 abierta (menos 1
    /// con el flag de ataque 0x4000000), un ataque con el flag 1 y el primer golpe de su animación, esquiva (flag
    /// 0x12C); con el flag de ataque 0x100000 y 20000 de ki, la pagada (0x7C); si no, el paso de desvanecimiento por la
    /// dirección mantenida (← 0x74, → 0x75, ↓ 0x76, lo último gana; sin dirección, BtlChar_FrameMod(3), o (2) sin el
    /// paso atrás con el flag 0x800000) y el flag 0x78 con el 0x1000000. Si no: con el flag 0x4E (`vaiven_4e`), los
    /// flags2 & 0x80 del defensor, el atacante con +0x02 != 4, de frente y un golpe del combo (registro < 11), el
    /// Sonic Sway. Sin la ventana abierta, las esquivas de sus habilidades y objetos (`Puestas::librar`). También esquiva con una
    /// animación de flag 0x200000 que ya ha dado sus golpes. Luego, si no es la armadura, la primera prueba de
    /// BtlHit_CheckGuard: el Z Counter (ventana +0x1070, guardia 8). Sin registros de ataque, nada. `pa`: los
    /// parámetros del atacante (sus registros de ataque y su byte +0x02), `pd`: los del defensor (flags y flags2).
    #[inline(never)]
    pub fn esquiva(&self, g: &Golpe, pa: &Params, pd: &Params, d: &Defensor) -> Option<Esquiva> {
        let r = pa.registro(g.id)?;
        if !self.golpeable() || self.sin_golpes {
            return None;
        }
        let st = self.flags_anim().unwrap_or(0);
        if self.libre() && (st & 0xB1 != 0 || st & 0x20_0000 != 0 && d.golpes_dados) {
            let lvl = d.t1068 - if r.flags & 0x4000000 != 0 { 1 } else { 0 };
            let a_tiempo = lvl > 0 && r.flags & 1 != 0 && g.n_golpe == 0;
            let mut puestas = d.puestas;
            let sola = if a_tiempo { None } else { puestas.librar(d.siempre[(st & 0x800 != 0) as usize]) };
            if a_tiempo || sola.is_some() {
                if a_tiempo && r.flags & 0x100000 != 0 && d.ki >= 20000.0 {
                    return Some(Esquiva::Pagada);
                }
                let mut dir = if r.flags & 0x800000 != 0 { d.cuadro % 2 } else { d.cuadro % 3 };
                if d.izq {
                    dir = 0;
                }
                if d.der {
                    dir = 1;
                }
                if r.flags & 0x800000 == 0 && d.abajo {
                    dir = 2;
                }
                let id = match dir {
                    0 => 0x21,
                    1 => 0x22,
                    _ => 0x20,
                };
                let sin_seguir = r.flags & 0x1000000 != 0;
                return Some(match sola {
                    Some(l) => Esquiva::Sola { id, sin_seguir, ataca: l.ataca },
                    None => Esquiva::Paso { id, sin_seguir },
                });
            }
        }
        if d.vaiven_4e && pd.flags2 & 0x80 != 0 && pa.unk2 != 4 && !self.por_la_espalda(g.yaw) && g.id < 0xB {
            return Some(Esquiva::Vaiven);
        }
        // BtlHit_CheckGuard, primera prueba (tras CheckArmor; sin CheckRepel): libre, primer golpe, animación de flags
        // 0x31 y la ventana +0x1070 abierta: guardia 8, el Z Counter
        if self.libre() && g.n_golpe == 0 && st & 0x31 != 0 && d.t1070 > 0 && !self.armadura(g, pa) {
            return Some(Esquiva::ZCounter);
        }
        // BtlHit_CheckThrowBreak (btl_char_hit.c:763), tras la guardia, solo con el agarre (0x55): inmune por +0x02 =
        // 4 o los flags 0x4000 de parámetro y ataque; libre, animación de flags 0x31 sin 0x800, de frente y con
        // +0x1078 abierta, lo rompe
        if g.id == 0x55 {
            if self.inmune_al_agarre(g, pa, pd) {
                return Some(Esquiva::AgarreFallido);
            }
            if self.libre() && st & 0x31 != 0 && st & 0x800 == 0 && !self.por_la_espalda(g.yaw) && d.t1078 > 0 {
                return Some(Esquiva::AgarreRoto);
            }
        }
        None
    }

    /// Los flags de su animación.
    pub fn st(&self) -> u32 {
        self.flags_anim().unwrap_or(0)
    }

    /// Las dos primeras pruebas de BtlHit_CheckThrowBreak: el agarre (0x55) no hace nada a un gigante (+0x02 = 4) ni
    /// con el flag 0x4000 en los parámetros del defensor y en el ataque. No depende de lo que haga el defensor: vale
    /// también con el rival pasivo (t33/09, un muñeco gigante quieto; antes lo agarraba y lo lanzaba).
    #[inline(never)]
    pub fn inmune_al_agarre(&self, g: &Golpe, pa: &Params, pd: &Params) -> bool {
        g.id == 0x55 && pa.registro(g.id).is_some_and(|r| {
            pd.unk2 == 4 || (pd.flags & 0x4000 != 0 && r.flags & 0x4000 != 0)
        })
    }

    /// ChrCam_AddShake: la cámara del que recibe siempre (btl_char_hit.c:301 y 1274), la del que pega solo con `dos`.
    fn sacudir(&mut self, fuerza: f32, segundos: f32, dos: bool) {
        self.temblor = Some((fuerza, segundos));
        self.temblor_dos = dos;
    }

    /// BtlCharApi_ShakeCamsNear desde aquí, entera hasta 100.
    fn sacudir_cerca(&mut self, lejos: f32, fuerza: f32, segundos: f32) {
        self.temblor_cerca = Some(crate::camara_juego::Cerca { pos: self.pos, cerca: 100.0, lejos, fuerza, segundos });
    }

    /// BtlHit_CheckArmor: animación del defensor con el flag 0x200 y ataque con el flag 2: el golpe no hace nada.
    pub fn armadura(&self, g: &Golpe, p: &Params) -> bool {
        let st = self.flags_anim().unwrap_or(0);
        st & 0x200 != 0 && p.registro(g.id).is_some_and(|r| r.flags & 2 != 0)
    }

    /// BtlHit_IsFromBehind: el rumbo del atacante a menos de 90° del modelo del defensor (los dos miran igual).
    pub fn por_la_espalda(&self, yaw_atacante: f32) -> bool {
        let d = ang(self.yaw - yaw_atacante);
        d < PI / 2.0 && d > -PI / 2.0
    }

    /// BtlHit_CheckGuard + BtlHit_ApplyGuard para el rival en guardia (sin las guardias a tiempo 0x40 / 0x41, que
    /// necesitan su mando). Guardia según la animación (BtlColl_GetGuardKind, `tipo_guardia`: 0xEF / 0xF0 -> 1, 0xF1 /
    /// 0xF2 -> 2, 0xF3 / 0xF4 -> 3, 0xEC / 0xF5 -> 4, la postura 0xF7 -> 5) en un luchador libre (`Guardia`, o
    /// `Luchando` con la animación del oponente con IA o del jugador); el resultado del registro (A, B, C, el mejor de
    /// los tres, E +0x2A; sin registros, 0) decide: 3 = el golpe entra; 0 guardia normal, 1 -> resultado 5 (empuje a la
    /// mitad y flag 0x6D: el defensor pasa a 0xC9, la guardia rota), 2 -> 6 (empuje a la mitad, +50000 de blast al
    /// defensor) y 4 -> 7 (flag 0x70 en el defensor: `contra`); 6 y 7, flag 0x6F en el atacante (`repele`, 0xCA).
    /// Empuje de guardia del registro hacia donde mira el atacante, flag 0x66 / 0x67 (retroceso 0xF0 / rotura 0xF5,
    /// que la postura no mira), daño a la guardia (BtlHit_TestHit: BtlMember_Damage(…, BtlAtk_GetGuardDamage, 0xC)) y
    /// sacudida B en la cámara del atacante con el flag 0x800. Devuelve Some(daño) si la guardia paró el golpe.
    fn parar(&mut self, g: &Golpe, p: &Params) -> Option<i32> {
        // BtlHit_CheckGuard: solo un luchador libre (vivo) para golpes
        if let Some(d) = self.parar_a_tiempo(g, p) {
            return Some(d);
        }
        let tipo = tipo_guardia(self.anim);
        if tipo == 0 || !matches!(self.accion, RAccion::Guardia | RAccion::Luchando) || self.ko()
            || self.por_la_espalda(g.yaw)
        {
            return None;
        }
        let rec = p.registro(g.id);
        let res = match rec {
            Some(r) => match tipo {
                1 => self.objetos.guardia(r.guardia_a, g.id, true),
                2 => self.objetos.guardia(r.guardia_b, g.id, false),
                3 => self.objetos.guardia(r.guardia_c, g.id, false),
                4 => crate::batalla::AtkRec {
                    guardia_a: self.objetos.guardia(r.guardia_a, g.id, true),
                    guardia_b: self.objetos.guardia(r.guardia_b, g.id, false),
                    guardia_c: self.objetos.guardia(r.guardia_c, g.id, false),
                    ..r
                }.guardia_mejor(),
                _ => r.guardia_e,
            },
            None => 0,
        };
        if res == 3 {
            return None;
        }
        self.bloqueado = true;
        // flags 0x66 / 0x67: BtlAct_GuardHandler los convierte en el retroceso; la postura (BtlAct_Action67to69) no
        let postura = tipo == 5;
        let Some(r) = rec else {
            if !postura {
                self.retroceso_guardia(false);
            }
            return Some(0);
        };
        let resultado = match res {
            0 => 0,
            1 => 5,
            2 => 6,
            4 => 7,
            _ => return Some(0), // BtlHit_CheckGuard: parado sin efectos
        };
        let escala = if matches!(resultado, 5 | 6) { 0.5 } else { 1.0 };
        self.mdir = [sin(g.yaw), cos(g.yaw)];
        self.empujar(r.empuje_guardia as f32 * kmh(10.0) * escala);
        if !postura {
            self.retroceso_guardia(r.guardia_sel == 1);
        }
        self.sacudir(r.sacudida_b as f32, r.sacudida_b_t as f32 * 0.1, r.flags & 0x800 != 0);
        // BtlAtk_GetGuardDamage: −30 % para los registros 0..10 con la habilidad potenciada 0x10 del atacante
        let mut dg = r.dano_guardia as i32;
        if g.violento && g.id < 0xB {
            dg -= dg * 3 / 10;
        }
        let d = self.dano_parada(dg / g.partes.max(1) as i32);
        self.resultado_guardia = resultado;
        self.efecto_golpe = Some(crate::chispa::Resultado::Guardia(resultado));
        if resultado == 5 {
            // BtlMember_SpendKi(def, BtlAtk_GetGuardKiCost(atk), 0): +0x08 del registro (× la curva de la estadística
            // 5, a 1 en el test); sin ki, flag 0xBE
            self.gastar_ki(r.guardia_ki as f32);
        }
        if resultado == 5 {
            // flag 0x6D -> acción 0xC9 (BtlAct_CheckForced): tambaleo 0xB8, la guardia se rompe
            self.poner(RAccion::Tambaleo, 0xB8, false);
        }
        if resultado == 6 {
            // BtlMember_AddBlast(def, 50000), con el tope de los stocks
            self.blast = (self.blast + 50000).min(p.stocks * 100000);
        }
        // resultado 7: flag 0x70 en el defensor (el contraataque de la postura) y voz 0x12 (sin sonido)
        self.contra = resultado == 7;
        // resultados 6 / 7: flag 0x6F en el atacante (repelido, 0xCA)
        self.repele = matches!(resultado, 6 | 7);
        if resultado == 7 {
            self.pide_parada = Some(crate::parada::GUARDIA_A_TIEMPO);
        }
        Some(d)
    }

    /// El golpe que esquivó no deja chispa ni sonido, salvo con el Z Counter (BtlHit_ApplyGuard, resultado 8).
    pub fn anotar_esquiva(&mut self, r: crate::batalla::Esquiva) {
        self.efecto_golpe =
            (r == crate::batalla::Esquiva::ZCounter).then_some(crate::chispa::Resultado::Guardia(8));
    }

    /// Las guardias de BtlHit_CheckGuard que no piden la acción 0x38, de frente y libre:
    /// - flag 0x40 (`flag_40`: en el combo 0x44, hasta el evento 2 en 0x3B / 0x40) contra un golpe de combo (ids
    ///   0..0xA): resultado 1, solo el empuje; el combo sigue (`parado_combo`; t4/04);
    /// - flag 0x41 (tambaleos, aturdido, contra el suelo, levantarse, 0xE6 y el retroceso de la guardia) con GUARD
    ///   mantenido contra un golpe con el flag 0x10: resultados 2 / 3 / 4 con ↑ / ↓ / nada si la guardia B / C / A del
    ///   registro es 0 o 2; flags 0x68 / 0x69 / 0x6A -> 0x38 desde su retroceso 0xF2 / 0xF4 / 0xF0.
    fn parar_a_tiempo(&mut self, g: &Golpe, p: &Params) -> Option<i32> {
        if !self.libre() || self.por_la_espalda(g.yaw) {
            return None;
        }
        let r = p.registro(g.id)?;
        let resultado = if self.flag_40 && self.accion == RAccion::Luchando && g.id < 0xB {
            1
        } else if self.flag_41() && r.flags & 0x10 != 0 && self.guardia {
            let (res, tipo) = if self.mando.dir_h & MANDO_ARRIBA != 0 {
                (2, r.guardia_b)
            } else if self.mando.dir_h & MANDO_ABAJO != 0 {
                (3, r.guardia_c)
            } else {
                (4, r.guardia_a)
            };
            if !matches!(tipo, 0 | 2) {
                return None;
            }
            res
        } else {
            return None;
        };
        self.bloqueado = true;
        self.resultado_guardia = resultado;
        self.efecto_golpe = Some(crate::chispa::Resultado::Guardia(resultado));
        let v = r.empuje_guardia as f32 * kmh(10.0);
        if resultado == 1 {
            self.parado_combo = Some([sin(g.yaw) * v, cos(g.yaw) * v]);
        } else {
            self.mdir = [sin(g.yaw), cos(g.yaw)];
            self.empujar(v);
            self.retroceso_guardia(false);
            self.guardia_forzada = match resultado {
                2 => 0xF2,
                3 => 0xF4,
                _ => 0xF0,
            };
        }
        self.sacudir(r.sacudida_b as f32, r.sacudida_b_t as f32 * 0.1, r.flags & 0x800 != 0);
        let mut dg = r.dano_guardia as i32;
        if g.violento && g.id < 0xB {
            dg -= dg * 3 / 10;
        }
        Some(self.dano_parada(dg / g.partes.max(1) as i32))
    }

    /// BtlColl_TryDeflect sin los flags 0x50 / 0x51: libre y con el flag 0x41 (falta la ventana +0x1074 abierta).
    pub fn desvio_a_tiempo(&self) -> bool {
        self.libre() && self.flag_41()
    }

    /// BtlColl_TryAbsorb sin el flag 0x54 (falta la ventana +0x1074 abierta y BtlParam_GetFlags & 2): libre, con el flag
    /// 0x41, de frente y un ki blast que se absorbe. Entra su ki.
    pub fn absorbe_a_tiempo(&mut self, p: &Params, k: u8, yaw_golpe: f32) -> bool {
        if !self.desvio_a_tiempo() || self.por_la_espalda(yaw_golpe) {
            return false;
        }
        let Some(n) = p.ki_absorbido(k) else { return false };
        self.ki = (self.ki + n).min(crate::batalla::KI_MAX);
        true
    }

    /// Flag 0x41 de la acción en curso.
    fn flag_41(&self) -> bool {
        matches!(self.accion, RAccion::Tambaleo | RAccion::Aturdido | RAccion::Rebote | RAccion::Levantarse
            | RAccion::RecuperaAire)
            || (self.accion == RAccion::Guardia && matches!(self.anim, 0xF0 | 0xF2 | 0xF4 | 0xF5))
    }

    /// En guardia y de cara al atacante (BtlColl_IsGuarding y no BtlHit_IsFromBehind): para la prueba del rush.
    pub fn guarda_de_frente(&self, yaw_atacante: f32) -> bool {
        self.accion == RAccion::Guardia && !self.ko() && !self.por_la_espalda(yaw_atacante)
    }

    /// BtlHit_CheckRush contra la guardia: flag 0x6D -> 0xC9 (tambaleo 0xB8) y BtlMember_SpendKi(20000); sin ki, flag
    /// 0xBE.
    pub fn guardia_aplastada(&mut self) {
        self.bloqueado = true;
        self.gastar_ki(20000.0);
        self.poner(RAccion::Tambaleo, 0xB8, false);
    }

    /// BtlMember_SpendKi (0x1CEC40) sin forzar: en Max Power no gasta nada. Devuelve si ha gastado.
    fn pagar_ki(&mut self, c: f32) -> bool {
        if !self.max_power {
            self.ki = (self.ki - c).max(0.0);
        }
        !self.max_power
    }

    /// Lo mismo y, sin ki, BtlChar_SetHeldFlag(0xBE).
    fn gastar_ki(&mut self, c: f32) {
        if self.pagar_ki(c) && self.ki <= 0.0 {
            self.sin_ki = true;
        }
    }

    /// Si en este paso corren los medidores de su batalla (`Batalla::medidores`), como `barras`.
    pub fn medidores_corren(&self) -> bool {
        !self.congelado && !self.ko() && self.accion != RAccion::Victima
    }

    /// BtlAct_UpdateGauges del rival, por actualización (lo llama el bucle principal tras `paso`): sin vida, nada; con
    /// el
    /// flag de animación 0x10000, sin ki recupera +0x3C / 30 hasta +0x2C (fin del flag 0xBE), si no regenera +0x38 / 30
    /// mientras esté por debajo de +0x28; con el 0x20000, la barra de blast a +0x44 / 30 (tope stocks × 100000). Al
    /// morir, ki y blast a 0 (BtlMember_Damage).
    #[inline(never)]
    pub fn barras(&mut self, p: &Params) {
        self.escala_dano = p.dano_recibido;
        if self.congelado {
            return;
        }
        if self.ko() {
            self.ki = 0.0;
            self.blast = 0;
            self.sin_ki = false;
            self.paralisis = 0;
            self.poca_vida = false;
            return;
        }
        if !self.tick || self.accion == RAccion::Victima {
            return;
        }
        let fl = crate::anim::flags_anim(self.anim);
        self.poca_vida = self.salud < 10000 && p.unk0 & 0x80 == 0 && !self.max_power && !self.aguanta;
        // las pulsaciones que debe (btl_char_action.c:1138): 4 hasta que empieza la segunda animación de derribado, y
        // desde ahí una menos por botón (BtlAct_DownHandler, BtlAct_LieDownHandler, BtlAct_FallHandler)
        if fl & 0x800 == 0 || !self.poca_vida {
            self.debe = 0;
        } else if crate::anim::flags_anim(self.anim_prev) & 0x800 == 0 {
            self.debe = 4;
        } else if self.mando.cara_p && self.libre()
            && matches!(self.accion, RAccion::Tumbado | RAccion::Cayendo | RAccion::Suelo)
        {
            self.debe -= 1;
        }
        // la parálisis: una menos por actualización y tres más por botón (btl_char_action.c:1013)
        if self.paralisis > 0 && fl & 0x10000 != 0 {
            self.paralisis = (self.paralisis - if self.mando.cara_p { 4 } else { 1 }).max(0);
        }
        if fl & 0x10000 != 0 {
            if self.sin_ki {
                // (cuatro veces más con un botón pulsado, btl_char_action.c:861)
                let k = if self.mando.cara_p { 4 } else { 1 };
                self.ki = (self.ki + (p.ki_recup / 30 * k) as f32).min(100000.0);
                if self.ki >= p.ki_recup_meta as f32 {
                    self.sin_ki = false;
                }
            } else if !self.drenando_ki {
                if (self.ki as i32) < p.ki_regen_lim {
                    self.ki = (self.ki + (p.ki_regen / 30) as f32).min(100000.0);
                }
                if crate::practica::activa() {
                    self.ki = (self.ki + crate::practica::KI).min(100000.0);
                }
            }
        }
        if fl & 0x20000 != 0 {
            let practica = if crate::practica::activa() { crate::practica::BLAST } else { 0 };
            self.blast = (self.blast + p.blast_seg / 30 + practica).min(p.stocks * 100000);
        }
    }

    /// BtlAct_GuardHandler, fase de decisión: flag 0x66 -> retroceso (0xEF -> 0xF0, 0xF0 otra vez, 0xF5 -> 0xF0);
    /// flag 0x67 -> 0xF5.
    fn retroceso_guardia(&mut self, rotura: bool) {
        // el flag 0x66 / 0x67 lo lee la actualización siguiente: hasta entonces se ve la pose de antes
        self.guardia_pend = Some(rotura);
        self.recien = true;
    }

    fn reempezar(&mut self) {
        self.f = 0.0;
        self.f_ant = 0.0;
        self.anim_n = self.anim_n.wrapping_add(1);
        self.bucle = false;
    }

    fn aplicar_retroceso(&mut self, rotura: bool) {
        // (cada postura con el suyo: 0xEF -> 0xF0, 0xF1 -> 0xF2, 0xF3 -> 0xF4)
        self.anim = match self.anim {
            _ if rotura => 0xF5,
            0xF1 | 0xF2 => 0xF2,
            0xF3 | 0xF4 => 0xF4,
            _ => 0xF0,
        };
        self.f = 0.0;
        self.anim_n = self.anim_n.wrapping_add(1);
        self.bucle = false;
    }

    /// BtlAct_GuardHandler fase 0 (BtlMove_TurnYaw(2, π)): el rumbo de la guardia lo fija su entrada, también si la
    /// parada llega más tarde.
    pub fn fijar_rumbo_guardia(&mut self, rumbo: f32) {
        self.yaw_guardia = Some(rumbo);
    }

    /// La pose con la que empieza la guardia (BtlAct_GuardHandler fase 0, btl_act_c.c:791): con ↑ la 0xF1, con ↓ la
    /// 0xF3 (entradas 36 y 37), si no la 0xEF (t19/06, t21/03).
    fn pose_guardia(&self) -> usize {
        match self.mando.dir_h & (MANDO_ARRIBA | MANDO_ABAJO) {
            MANDO_ARRIBA => 0xF1,
            MANDO_ABAJO => 0xF3,
            _ => 0xEF,
        }
    }

    /// Quieto en una pose de guardia (0xEF / 0xF1 / 0xF3), sin un retroceso pendiente.
    pub fn guardia_quieta(&self) -> bool {
        self.accion == RAccion::Guardia && self.guardia_pend.is_none() && matches!(self.anim, 0xEF | 0xF1 | 0xF3)
    }

    /// La animación de antes de un golpe recién recibido, cuya reacción empieza en la actualización siguiente (la que
    /// anota el juego en ese cuadro; para la traza).
    pub fn anim_antes(&self) -> Option<usize> {
        ((self.recien || self.espera_golpe) && self.guardia_pend.is_none() && self.f == 0.0).then_some(self.anim_golpe)
    }

    /// Recién agarrado cuando lo movía la IA: su máquina no corre en ese paso, así que espera uno menos (t13/02).
    pub fn ajustar_agarre(&mut self) {
        if self.accion == RAccion::Agarrado {
            self.retener = self.retener.saturating_sub(1).max(1);
        }
    }

    pub fn rumbo_guardia(&self) -> f32 {
        self.yaw_guardia.unwrap_or(self.yaw)
    }

    /// Un golpe cuerpo a cuerpo del jugador (BtlHit_ApplyHit): con los registros de ataque, la reacción según el estado
    /// del rival (G contra 0xAE / 0xAF, C en la acción 0xDF; las que dependen de los flags de animación, sin exportar,
    /// usan la normal), 1 = el golpe no hace nada, 2 = daño sin reacción, empuje del registro hacia donde mira el
    /// atacante (o hacia el rival con el flag 0x10000000) salvo en los lanzamientos, +20 % de daño por la espalda (sin
    /// el flag 0x8000000) y la sacudida de la cámara del atacante con el flag 0x800. Sin registros, una aproximación
    /// por
    /// tipo de golpe. Devuelve el daño.
    #[inline(never)]
    pub fn recibir(&mut self, g: &Golpe, p: &Params) -> i32 {
        self.arrastre = false;
        self.bloqueado = false;
        self.repele = false;
        self.contra = false;
        self.resultado_guardia = 0;
        self.efecto_golpe = None;
        if !self.golpeable() || self.sin_golpes {
            return 0;
        }
        if let Some(d) = self.parar(g, p) {
            return d;
        }
        self.efecto_golpe = Some(crate::chispa::Resultado::Golpe);
        let (reaccion, mut dano, empuje, rumbo_empuje) = match p.registro(g.id) {
            Some(r) => {
                // BtlHit_IsFromBehind: el rumbo del atacante a menos de 90° del modelo del defensor
                let espalda = self.por_la_espalda(g.yaw);
                // la reacción según los flags de la animación del defensor, en el orden de BtlHit_ApplyHit; sin la
                // tabla de flags, solo lo que se sabe por la acción (0xDF -> C, 0xAE / 0xAF -> G)
                let st = self.flags_anim().unwrap_or(0);
                if r.flags & 0x40 != 0 { // held flag 0xE
                    self.vuelo = true;
                }
                let en_df = self.accion == RAccion::Volando && matches!(self.anim, 0xC6 | 0xC7);
                let reaccion = if st & 0x1000 != 0 {
                    r.reaccion_col(r.react_d)
                } else if st & 0x2000 != 0 {
                    r.reaccion_col(r.react_e)
                } else if st & 0x4000 != 0 || en_df {
                    r.reaccion_c()
                } else if matches!(self.anim, 0xAE | 0xAF) || st & 0x200 != 0 {
                    r.reaccion_g()
                } else if self.dureza - r.armadura as i32 > 0 && r.flags & 4 != 0 {
                    // nivel de armadura: la dureza de los dos personajes (`dureza`) menos la penetración del ataque
                    // (armorIgnore); si es positivo y el ataque tiene el flag 4, no se inmuta
                    if self.cuerpo_duro {
                        self.gastar_ki(2000.0);
                    }
                    2
                } else if st & 0x800 != 0 {
                    r.reaccion_col(r.react_b)
                } else if st & 0x100 != 0 {
                    // de frente F; por la espalda (o con el rival en su ventana de golpe, que no ataca) la normal
                    if espalda { r.react } else { r.reaccion_col(r.react_f) }
                } else {
                    r.react
                } as i32;
                // el agarre de un atacante con el flag 0x200 del parámetro es el lanzamiento en picado
                // (btl_char_hit.c:1218; t20/08). Lo llevan cinco personajes: 82, 83, 87, 119 y 160
                let reaccion = if reaccion == 20 && p.flags & 0x200 != 0 { 37 } else { reaccion };
                // +0xE18: ninguna que no sea un lanzamiento
                let reaccion = if self.firme && !matches!(reaccion, 1 | 20 | 21 | 22 | 37 | 49) { 2 } else { reaccion };
                // react.back (HitReact está en +0xFB0, así que +0xFBC es este campo): elige las animaciones de
                // espaldas. En los lanzamientos no es de dónde viene el golpe, sino el flag 0x1000 del ataque
                // (btl_char_hit.c:1296)
                // la 2 (no se inmuta) no dice nada (t40/03..05)
                self.voz_golpe = (r.flags & 0x400 == 0 && reaccion != 2).then_some(reaccion);
                let espalda =
                    if matches!(reaccion, 20 | 21 | 22 | 37 | 49) { r.flags & 0x1000 != 0 } else { espalda };
                self.aire = espalda;
                self.fuerza = match g.carga {
                    None => FUERZA_REACCION,
                    Some(_) if reaccion == 20 => 1.0,
                    Some(c) if r.flags & 0x200_0000 != 0 => c,
                    Some(c) => c * self.escala_reaccion,
                };
                self.contragolpe |= st & 2 != 0; // btl_char_hit.c:1291
                // (repartido entre los golpes de la animación, BtlAtk_GetDamage)
                let mut dano = r.dano as i32 / g.partes.max(1) as i32;
                if (0x75..=0x78).contains(&g.id) {
                    // los contraataques de la esquiva (0x89..0x8C): un 20 % más por cada esquiva seguida de los dos
                    // después de la primera, hasta el doble, y nada por la espalda (btl_char_hit.c:1366)
                    dano += dano * (g.evasiones as i32 - 1).clamp(0, 5) / 5;
                } else if espalda && r.flags & 0x8000000 == 0 && st & 0x800 == 0 && !matches!(reaccion, 20 | 22 | 37) {
                    // +20 % por la espalda, salvo con el flag 0x8000000 del ataque o el 0x800 de la animación del
                    // defensor; los agarres (0x14, 0x16, 0x25) llevan el daño del registro
                    dano += dano / 5;
                }
                self.sacudir(r.sacudida as f32, r.sacudida_t as f32 * 0.1, r.flags & 0x800 != 0);
                // agarre (20): BtlColl_StartThrow -> el rival pasa a 0xB8 (lanzado) y al acabar, la reacción +0x20
                // 22: lanzamiento gigante -> 0xBA (anim 0x189); 37: lanzamiento en picado -> 0xBC (anim 0x97,
                // BtlAct_SlamThrown; BtlAct_QueueReaction, src/battle/btl_act_j.c)
                // BtlHit_ApplyHit: la queja de la reacción, antes del daño, salvo con el flag 0x400 (react.silent)
                if reaccion != 1 && reaccion != 2 {
                    self.silencio = r.flags & 0x400 != 0;
                    if !self.silencio {
                        self.quejarse(voz_reaccion(reaccion));
                    }
                }
                if reaccion == 20 || reaccion == 22 || reaccion == 37 {
                    // el daño no entra al agarrar: va a la cola del que lanza (BtlActThrow_SetupDamage) y llega al
                    // soltarlo (`soltar_dano`)
                    self.dano_lanz = dano.max(0);
                    self.cola_externa = false;
                    self.rumbo_agarre = self.yaw;
                    self.n_sosten = 0;
                    self.n_suelto = 0;
                    self.cabeceo_suelta = 0.0;
                    self.rumbo_suelta = None;
                    // BtlAct_Thrown fase 0: BtlAnim_Play(0x97 / 0x189, 0.3) y fase 1 BtlAnim_Advance(chr, 1): quieto
                    // mientras dura el fundido (1 / 9 por actualización desde 1 − 1 / 9: 7 actualizaciones). El agarre
                    // entra aquí un paso antes de que el que lanza empiece 0x96 (en el juego los dos en la misma
                    // actualización, BtlAct_Throw): un paso más. Medido en PCSX2: fotograma 2 en la actualización 34
                    self.retener = 15;
                    if g.id == 0x55 && p.flags & 0x80000 != 0 {
                        // react.unk10 (btl_char_hit.c:1347): el agarre de un atacante con ese flag empieza sin fundido
                        // (personajes 55, 119 y 139)
                        self.retener = 1;
                        self.n_sosten = 8;
                    }
                    let d = 0;
                    self.pendiente = if r.react_sub >= 2 { r.react_sub as i32 } else { 19 };
                    self.poner(RAccion::Agarrado, if reaccion == 22 { 0x189 } else { 0x97 }, false);
                    self.estampa = reaccion == 37;
                    // BtlHit_ApplyHit (lanzamiento): los ángulos A / B de salida
                    self.suelta = ((r.lanz_a as f32).to_radians(), (r.lanz_b as f32).to_radians());
                    self.cabeceo_vuelo = 0.0;
                    self.v = 0.0;
                    self.vy = 0.0;
                    return d;
                }
                let mut rumbo = if r.flags & 0x10000000 != 0 { g.rumbo } else { g.yaw };
                // BtlHit_ApplyHit con el flag 0x100 (btl_char_hit.c:1329): flag 0x94 y BtlAct_ApplyFlag94 pone el rumbo
                // del cuerpo: de frente, rumbo + A + 180° con cabeceo −B y sale hacia atrás (modo de dirección 5);
                // por la espalda, rumbo + A con cabeceo B y sale hacia delante (modo 3). Las dos veces va hacia
                // rumbo + A subiendo B grados. El yaw del port es π − el del juego: +A es −A. Medido en el juego
                // (PCSX2): el cargado con ← (A = −45) sale 45° a la izquierda de donde mira el atacante
                self.cabeceo_vuelo = 0.0;
                if r.flags & 0x100 != 0 && !matches!(reaccion, 21 | 49) {
                    rumbo = ang(rumbo - (r.lanz_a as f32).to_radians());
                    self.cabeceo_vuelo = (r.lanz_b as f32).to_radians();
                    if reaccion > 2 {
                        self.yaw = if espalda { rumbo } else { ang(rumbo + PI) };
                    }
                }
                (reaccion, dano, r.empuje as f32, rumbo)
            }
            None => {
                let (a, b, c) = if g.fuerte { (19, 800, 0.0) } else { (3, 300, 10.0) };
                (a, b, c, g.rumbo)
            }
        };
        if reaccion == 1 {
            // el atacante recibe el held flag 0x5C y nada más: ni chispa ni sonido (t20/05, el agarre fuerte a un gigante)
            self.efecto_golpe = None;
            return 0;
        }
        if dano < 0 {
            dano = 0;
        }
        dano = self.dano_golpe(dano);
        // BtlMove_SetImpulseYaw(def, yaw, BtlAtk_GetPushOnHit): empuje en unidades de 10 km/h; los lanzamientos
        // (0x14, 0x15, 0x16, 0x25, 0x31) no empujan
        self.mdir = [sin(rumbo_empuje), cos(rumbo_empuje)];
        if !matches!(reaccion, 0x14 | 0x15 | 0x16 | 0x25 | 0x31) {
            self.empujar(empuje * kmh(10.0));
        }
        // 0 / 2: daño sin reacción (BtlAct_QueueReaction no pone acción por debajo de 2, ni con la 2 a un luchador
        // vivo)
        if reaccion > 2 || (reaccion == 2 && self.salud == 0) {
            self.reaccionar(reaccion);
        }
        dano
    }

    /// En una técnica, los ki blasts no le hacen nada.
    pub fn inmune_ki(&self) -> bool {
        self.accion == RAccion::Luchando && self.en_tecnica
    }

    /// Ki blast del jugador (BtlColl_GuardBlast y BtlColl_HitByBlast, btl_char_coll_b.c), con el registro del ki blast
    /// (`k`), el daño que lleva el disparo (+0x04 de su registro) y la dirección del disparo (`yaw_golpe`).
    /// - Guardia: en guardia, de frente (no BtlColl_IsFacing) y sin el flag 1 del registro: retroceso 0xF0 (flag 0x66),
    ///   daño a la guardia +0x08 y empuje contra la guardia +0x20 en la dirección del disparo.
    /// - Golpe: según los flags de la animación del rival, +0x26 (0x4000 o la acción 0xDF), +0x25 (0x800: cayendo o en
    ///   el suelo), +0x27 (0x200), 2 = no se inmuta (0x100 con el flag 0x10 del disparo, el rival no está en su ventana
    ///   de golpe), si no +0x24 (0 en las variantes: la normal); el rival no se gira (react.faceYaw = 0 sin el flag
    ///   0x94) y el disparo lo empuja (+0x1C) en su dirección. Daño +0x04 (repartido entre +0x30 golpes si son 2 o
    ///   más). La prueba de dureza (flag 0x10): `dureza`.
    #[inline(never)]
    pub fn impacto_ki(&mut self, k: &KiBlastGolpe, dano: i32, yaw_golpe: f32) {
        self.fuerza = 0.0; // react.unk18: en los disparos el derribo no alarga su bucle (t41/04)
        self.cabeceo_vuelo = 0.0;
        self.bloqueado = false;
        self.repele = false;
        self.ni_se_inmuta = false;
        if !self.golpeable() {
            return;
        }
        // BtlColl_HitByBlast (0x1CB6A0): BtlAct_IsTechniqueId de la acción del que lo recibe -> sale sin daño, reacción
        // ni destello, y el disparo se gasta igual
        if self.inmune_ki() {
            self.ni_se_inmuta = true;
            return;
        }
        let golpes = if k.golpes >= 2 { k.golpes as i32 } else { 1 };
        let d = ang(self.yaw - yaw_golpe);
        let detras = d < PI / 2.0 && d > -PI / 2.0;
        if self.accion == RAccion::Guardia && !self.ko() && !detras && k.flags & 1 == 0 {
            self.bloqueado = true;
            self.retroceso_guardia(false);
            self.dano_parada(k.dano_guardia / golpes);
            self.sacudir(3.0, 0.1, false); // BtlColl_GuardBlast
            self.mdir = [sin(yaw_golpe), cos(yaw_golpe)];
            self.empujar(k.empuje_guardia * kmh(10.0));
            return;
        }
        let variante = |r: i8| if r != 0 { r } else { k.react };
        // BtlColl_HitByBlast: flags de la animación del defensor (sin la tabla: 0xDF -> S4000, 0xAE / 0xAF -> S200)
        let st = self.flags_anim();
        let f = st.unwrap_or(0);
        let reaccion = if self.firme {
            2
        } else if f & 0x4000 != 0 || (self.accion == RAccion::Volando && matches!(self.anim, 0xC6 | 0xC7)) {
            variante(k.react_s4000)
        } else if f & 0x800 != 0 {
            variante(k.react_s800)
        } else if f & 0x200 != 0 || (st.is_none() && matches!(self.anim, 0xAE | 0xAF)) {
            variante(k.react_s200)
        } else if self.dureza_kb > 0 && k.flags & 0x10 != 0 {
            2
        } else if f & 0x100 != 0 && k.flags & 0x10 != 0 {
            // defensor con el flag 0x100 fuera de su ventana de golpe (el rival no ataca): no se inmuta
            2
        } else {
            k.react
        } as i32;
        self.ni_se_inmuta = reaccion == 2;
        if reaccion != 2 {
            self.quejarse(0); // BtlColl_HitByBlast
        }
        self.dano_golpe(dano / golpes);
        self.sacudir(3.0, 0.1, false); // BtlColl_HitByBlast, también sin inmutarse
        if reaccion == 2 {
            if self.ko() {
                self.reaccionar(2);
            }
            return;
        }
        self.aire = detras; // react.back
        self.mdir = [sin(yaw_golpe), cos(yaw_golpe)];
        self.empujar(k.empuje * kmh(10.0));
        self.reaccionar(reaccion);
    }

    /// Golpe de una técnica del jugador (rayo, disparo o dash que golpea al pasar), con la tabla de la técnica:
    /// BtlColl_GuardRush y BtlColl_HitByRush / BtlColl_ApplyRushHit (btl_char_coll_b.c).
    /// - Guardia: en guardia, de frente (no BtlColl_IsFacing: el golpe no va en la dirección en que mira) y sin el bit
    ///   1 de la técnica (imparable): +0x150 0 -> retroceso 0xF0, 1 -> rotura 0xF5; daño a la guardia +0x190.
    /// - Golpe: con el hit flag 0x10 (`fuerte`: el último golpe de la técnica, EftHit_MarkLastHit) la reacción +0x144
    ///   (BtlSuper_GetReactAlt) y el empuje +0x16C en la dirección del golpe (BtlMove_SetImpulseDir, solo con ese
    ///   flag); sin él la reacción +0x141 (BtlSuper_GetReact). 0 -> 0xF, 1 = nada, 2 = solo daño. Se gira hacia el
    ///   golpe (react.faceYaw: de frente el rumbo del golpe + 180°, por detrás el del golpe). Las reacciones de agarre
    ///   (0x1D, 0x1E, 0x22) no están portadas y se quedan en el retroceso 0xD4.
    /// `dano` / `dano_guardia`: los de un golpe (`Batalla::dano_tecnica`); se aplican `veces` veces seguidas (cada una
    /// por BtlMember_Damage con la escala del combo y el redondeo) y la reacción se pide una vez. Los rayos con efecto
    /// mandan un golpe por evento (repartidos en el tiempo, como EftDet_HitFighterMulti); los disparos sin efecto y el
    /// dash, todos (`t.golpes`) a la vez.
    /// Devuelve el daño aplicado en total.
    #[inline(never)]
    pub fn impacto_tecnica(&mut self, t: &Tec, dano: i32, dano_guardia: i32, yaw_golpe: f32, veces: i32, fuerte: bool)
        -> i32 {
        self.bloqueado = false;
        self.repele = false;
        if !self.golpeable_tecnica() {
            return 0;
        }
        let mut total = 0;
        // BtlColl_GuardRush: a un gigante las que atrapan solo le suenan, sin el bit 0x8000000
        if self.gigante && matches!(t.react, 0x1D | 0x1E | 0x22) && t.flags & 0x800_0000 == 0 {
            return 0;
        }
        // BtlColl_IsFacing(chr, yaw): el modelo mira hacia donde va el golpe (es decir, viene de atrás)
        let d = ang(self.yaw - yaw_golpe);
        let detras = d < PI / 2.0 && d > -PI / 2.0;
        if self.accion == RAccion::Guardia && !self.ko() && !detras && t.flags & 1 == 0 {
            self.bloqueado = true;
            match t.guardia {
                0 => self.retroceso_guardia(false),
                1 => self.retroceso_guardia(true),
                _ => {}
            }
            self.sacudir(5.0, 0.3, false); // BtlColl_GuardRush
            for _ in 0..veces.max(1) {
                total += self.dano_parada(dano_guardia);
            }
            return total;
        }
        // golpe fuerte (flag 0x10): contra un rival con el flag de animación 0x800 (cayendo, en el suelo) la columna
        // S800 (BtlSuper_GetReactAltS800), si no la normal (BtlSuper_GetReactAlt)
        let s800 = self.flags_anim().unwrap_or(0) & 0x800 != 0;
        let mut reaccion = match (s800, fuerte) {
            (true, true) => if t.react_alt_s800 > 0 { t.react_alt_s800 } else { t.react_s800 },
            (true, false) => t.react_s800,
            (false, true) => if t.react_alt > 0 { t.react_alt } else { t.react },
            (false, false) => t.react,
        } as i32;
        if reaccion == 0 {
            reaccion = 0xF;
        }
        if reaccion == 1 || t.id == crate::batalla::MALDAD && self.sin_maldad {
            return 0;
        }
        if matches!(reaccion, 0x1D | 0x1E) {
            // BtlColl_StartRushCatch: sin daño; quien llama la empieza (`empezar_captura`)
            self.captura = Some(reaccion == 0x1E);
            return 0;
        }
        if self.firme {
            reaccion = 2; // BtlColl_ApplyRushNoFlinch
        }
        // BtlColl_PlayHitSound: el sonido de golpe de la técnica elige la queja
        match t.sonido_golpe[fuerte as usize] {
            0 | 1 => self.quejarse(0),
            2 => self.quejarse(1),
            3 | 4 => self.quejarse(3),
            _ => {}
        }
        for _ in 0..veces.max(1) {
            total += self.dano_con(dano, false, false, true);
        }
        self.sacudir_cerca(1500.0, 5.0, 0.3); // BtlColl_ApplyRushHit / ApplyRushNoFlinch (btl_char_coll_b.c:833 y 903)
        self.aire = detras; // react.back: con el golpe por la espalda, las animaciones 0xA2.. (t41/02)
        self.fuerza = 0.0; // react.unk18
        if reaccion == 2 {
            // BtlColl_ApplyRushNoFlinch: daño sin reacción (sin vida, la regla de "sin vida" la vuelve 0xF)
            if self.ko() {
                self.reaccionar(2);
            }
            return total;
        }
        if reaccion == 0x22 {
            reaccion = 19;
        }
        // react.faceYaw (BtlColl_ApplyRushHit) y la dirección del empuje de la reacción
        self.yaw = if detras { ang(yaw_golpe) } else { ang(yaw_golpe + PI) };
        self.mdir = [sin(yaw_golpe), cos(yaw_golpe)];
        if fuerte && !matches!(reaccion, 0x14 | 0x15 | 0x16 | 0x25 | 0x31) {
            self.empujar(t.empuje * kmh(10.0));
        }
        self.reaccionar(reaccion);
        total
    }

    /// 0x133..0x135 (BtlAct_SuperRushCaughtHandler): atrapado por una técnica sin secuencia, con su animación +0x16
    /// (del que lo atrapa), una vez (reacción 0x1D) o en bucle hasta que el otro acaba la suya (0x1E). El daño va por
    /// la cola, como en las secuencias.
    #[inline(never)]
    pub fn empezar_captura(&mut self, t: &Tec, dano: i32, ranura: usize, bucle: bool) {
        self.bloqueado = false;
        self.dano_lanz = dano.max(0);
        self.cola_externa = true;
        (self.cola_golpes, self.cola_por) = (0, 0);
        self.fin_secuencia = (t.aterrizaje, t.flags & !0x400);
        self.salida = t.salida;
        self.aire = t.flags & 0x1000_0000 != 0; // react.back
        (self.v, self.vy) = (0.0, 0.0);
        self.captor = true;
        self.fuerza = 0.0; // react.unk18
        self.poner(RAccion::Capturado, 0x105 + (ranura.clamp(2, 4) - 2) * 0x22 + 0x16, bucle);
        if t.flags & 0x80_0000 != 0 {
            // thr.unk3C: BtlMove_TurnYaw(2, π), de cara al otro
            let (dx, dz) = (self.oponente[0] - self.pos[0], self.oponente[2] - self.pos[2]);
            if dx * dx + dz * dz > 1e-6 {
                self.yaw = atan2(dx, dz);
            }
        }
    }

    /// Empieza a ser la víctima de la secuencia de un rush (BtlColl_StartThrow copia el bloque de lanzamiento a la
    /// víctima). El daño en el juego lo reparte la cola de daño en los eventos de golpe de las animaciones
    /// (BtlSuper_SetupRushDamage: total de BtlSuper_GetDamage entre los eventos medidos de la cadena); el port aplica
    /// el
    /// total (`Batalla::dano_tecnica` con `total`) entero al empezar, como un golpe.
    /// En el mismo paso pasa a la acción de la secuencia con la animación del paso 0 de la víctima (+0x1C del bloque de
    /// la ranura, BtlAct_SuperRushSequenceHandler) y la cuenta de animaciones sube (BtlAnim_Play): con «Oponente
    /// agresivo», `cpu::Cpu::vigilar` ve el cambio y suelta al rival.
    pub fn empezar_victima(&mut self, t: &Tec, dano: i32, ranura: usize) {
        self.bloqueado = false;
        // (el daño va por partes: `preparar_cola_rush`)
        self.dano_lanz = dano.max(0);
        self.cola_externa = true;
        self.cola_golpes = 0;
        self.cola_por = 0;
        self.fin_secuencia = (t.aterrizaje, t.flags);
        self.salida = t.salida;
        // react.back (btl_char_coll_b.c:169)
        self.aire = t.flags & 0x1000_0000 != 0;
        self.v = 0.0;
        self.vy = 0.0;
        self.sale_neutral = self.cuadro % 2 != 0;
        self.poner(RAccion::Victima, 0x105 + (ranura.clamp(2, 4) - 2) * 0x22 + 0x1C, false);
    }

    /// Fin de la secuencia para la víctima (BtlAct_SuperRushSequenceHandler, decisión): con el flag 0x400 de la técnica
    /// y la mitad de las veces (BtlChar_FrameMod(2), thr.unk34) vuelve a neutral; si no, la acción de aterrizaje
    /// (BtlAct_GetLandingAction con +0x14D), pedida directamente (sin las reglas de BtlAct_QueueReaction). Se aleja del
    /// atacante. No portado: el giro con throwAngleA / B (flag 0x400000; el port no inclina al rival) y la acción 0xEB
    /// de una víctima muerta con flagsA 0x2000000.
    fn terminar_secuencia(&mut self) {
        let (aterrizaje, flags) = self.fin_secuencia;
        self.fin_secuencia = (0, 0);
        // sujeto no caía, y sin avance hacia abajo BtlColl_UpdateGround no lo da por aterrizado (sin 0xF): sube desde el
        // suelo (t41/07)
        self.cuerpo.despegar();
        self.v = 0.0;
        self.vy = 0.0;
        // alejarse del jugador: el rival mira al atacante (yaw) y las acciones de daño lo mueven hacia atrás
        self.mdir = [-sin(self.yaw), -cos(self.yaw)];
        self.cabeceo_vuelo = 0.0;
        if flags & 0x40_0000 != 0 {
            // flag 0x94: sale hacia su rumbo + A subiendo B (de frente, dándole la espalda; el +A del juego es −A aquí)
            // el atrapado, desde el rumbo del que lo atrapa (BtlOpp_GetTargetYaw; t41/07); en la secuencia, desde el suyo
            let base = if self.accion == RAccion::Capturado { self.yaw_jugador } else { self.yaw };
            let y = ang(base - self.salida[0].to_radians());
            self.mdir = [sin(y), cos(y)];
            self.cabeceo_vuelo = self.salida[1].to_radians();
            self.yaw = if self.aire { y } else { ang(y + PI) };
        } else if self.aire {
            self.yaw = ang(self.yaw + PI);
        }
        if flags & 0x400 != 0 && self.sale_neutral {
            self.poner(RAccion::Neutral, 0, true);
            return;
        }
        match aterrizaje {
            0 => self.tumbar(),
            1 => self.caer(),
            3 => self.aplicar_reaccion(16), // 0xD0
            4 => self.aplicar_reaccion(17), // 0xD5
            6 => self.aplicar_reaccion(19), // 0xD4
            7 => self.suelo(0xDB),
            _ => self.aplicar_reaccion(15), // 2 y el resto: 0xCF
        }
    }

    /// BtlMember_Damage (btl_char_member.c), lo que el test tiene, en este orden:
    /// - mitad si la animación del rival lleva el flag 0x800 (salvo BTL_DMG_NO_HALVE);
    /// - escala del combo: con n = golpes del combo antes de este − 4 > 0, × max(100 − 3n, 50) / 100;
    /// - defensa: × el parámetro +0x7C (BtlParam_GetDamageTakenScale; 1.0 / 1.1 en los datos) y × la curva 7 de sus
    ///   estadísticas, al menos 1 cada vez (`defensa`);
    /// - redondeo hacia arriba a múltiplo de 10 (salvo BTL_DMG_EXACT);
    /// - `parada` = flags 0xC de las guardias (BtlColl_GuardBlast / GuardStrike / GuardRush, BtlHit_ApplyGuard): no
    ///   cuenta como golpe del combo y no puede matar (BTL_DMG_DRAIN: deja 1 de vida); si no, cuenta el golpe.
    /// Devuelve el daño aplicado.
    fn dano_juego(&mut self, d: i32, parada: bool) -> i32 {
        self.dano_con(d, parada, true, false)
    }

    /// Las dos escalas de la defensa (BtlMember_Damage): el parámetro del personaje y la curva de su estadística; cada
    /// una deja al menos 1.
    /// `tecnica`: la de un golpe de técnica (BTL_DMG_GUARD_MASK), que con la habilidad 0x4C del otro no mira la segunda.
    fn defensa(&self, d: i32, tecnica: bool) -> i32 {
        let segunda = if tecnica && self.atacante.tiene(0x4C) { 1.0 } else { self.escala_defensa };
        [self.escala_dano, segunda].iter().fold(d, |d, e| {
            let v = (d as f32 * e) as i32;
            if v <= 0 && d > 0 { 1 } else { v }
        })
    }

    /// `escala`: falso con BTL_DMG_NO_SCALING (0x100), el de las técnicas (BtlColl_HitByRush, btl_char_coll_b.c:816):
    /// sin la rebaja por los golpes del combo.
    fn dano_con(&mut self, d: i32, parada: bool, escala: bool, tecnica: bool) -> i32 {
        // fuera del ring ya no pelea (flag 3 bajado): BtlMember_Damage no quita nada (t49/06)
        if self.ring.fuera && crate::torneo::en_uso() {
            return 0;
        }
        let mut d = d;
        if self.flags_anim().unwrap_or(0) & 0x800 != 0 {
            d /= 2;
        }
        if escala {
            d = d * Objetos::combo(&self.atacante, self.combo as i32) / 100;
        }
        d = self.defensa(d, tecnica);
        if parada {
            d = self.objetos.drenaje(d); // BTL_DMG_DRAIN
        }
        // con la habilidad 0x76 no pierde nada, pero el golpe cuenta (BTL_DMG_FORCE)
        let nada = self.objetos.tiene(0x76);
        if nada {
            d = 0;
        }
        if d <= 0 && !nada {
            return 0;
        }
        if d >= 10 && d % 10 != 0 {
            d = d - d % 10 + 10;
        }
        if crate::practica::activa() {
            d = d.min(self.salud - 1).max(0); // modos 5 y 6 (btl_char_member.c:424)
        }
        if parada {
            d = d.min(self.salud - 1).max(0);
        } else {
            self.combo += 1;
        }
        self.salud = (self.salud - d).max(0);
        d
    }

    /// El golpe de una habilidad (BtlColl_HitByStrike, btl_char_coll_b.c:695; parando, BtlColl_GuardStrike, 435): daño
    /// con la rebaja del combo, empuje siempre y, en las paralizantes (0x17..0x1C), el tiempo de la habilidad. Las
    /// habilidades 0x3A / 0x3B lo acortan o alargan.
    #[inline(never)]
    pub fn impacto_habilidad(&mut self, h: &crate::batalla::Hab, yaw_golpe: f32) -> i32 {
        self.bloqueado = false;
        self.repele = false;
        if !self.golpeable() {
            return 0;
        }
        let d = ang(self.yaw - yaw_golpe);
        let detras = d.abs() < PI / 2.0;
        self.mdir = [sin(yaw_golpe), cos(yaw_golpe)];
        if self.accion == RAccion::Guardia && !self.ko() && !detras && h.flags & 0x200000 == 0 {
            self.bloqueado = true;
            self.retroceso_guardia(false);
            self.empujar(h.empuje_guardia * kmh(10.0));
            self.sacudir(3.0, 0.2, false); // BtlColl_GuardStrike
            return self.dano_parada(h.dano_guardia);
        }
        let s800 = self.flags_anim().unwrap_or(0) & 0x800 != 0;
        let reaccion = match if s800 && h.react_s800 > 0 { h.react_s800 } else { h.react } {
            0 => 3,
            1 => return 0,
            _ if self.firme => 2,
            r => r as i32,
        };
        let total = self.dano_golpe(h.dano);
        self.sacudir(3.0, 0.2, false); // BtlColl_HitByStrike
        self.aire = detras; // react.back
        self.fuerza = 0.0; // react.unk18
        self.yaw = if detras { ang(yaw_golpe) } else { ang(yaw_golpe + PI) };
        self.empujar(h.empuje * kmh(10.0));
        if (0x17..=0x1C).contains(&reaccion) {
            // react.stun (+0xFE0) en cada golpe, también si ya lo estaba (btl_char_coll_b.c:755; t15/05)
            self.paralisis = self.objetos.paralisis(&self.atacante, (h.tiempo * 30.0) as i32);
        }
        self.reaccionar(reaccion);
        total
    }

    /// BtlHit_CheckGrab con el flag 0x4C / 0x4D (el final de la habilidad de id 1): tambaleo 9 (0xE con el flag de
    /// animación 0x800) sin daño, y pierde el objetivo. No vale por la espalda (con 0x800, con el flag 0x8000).
    /// Devuelve si lo asusta. No portado: la forma con su bit de inmunidad (0x1000000 << forma).
    pub fn asustar(&mut self, yaw_golpe: f32) -> bool {
        let fl = self.flags_anim().unwrap_or(0);
        let s800 = fl & 0x800 != 0;
        let falla = if s800 { fl & 0x8000 != 0 } else { ang(self.yaw - yaw_golpe).abs() < PI / 2.0 };
        if falla || !self.golpeable() {
            return false;
        }
        self.bloqueado = false;
        self.reaccionar(if s800 { 0xE } else { 9 });
        self.fijado = false;
        true
    }

    /// Daño del perdedor de un choque (BtlMember_Damage(…, 8), btl_act_e.c:1433 / 1613): BTL_DMG_NO_HIT, no cuenta
    /// como golpe del combo (el resto de las reglas de `dano_juego` sí). Devuelve el daño aplicado.
    pub fn dano_choque(&mut self, d: i32) -> i32 {
        let combo = self.combo;
        let r = self.dano_juego(d, false);
        self.combo = combo;
        r
    }

    /// El perdedor de un choque acaba su 0x176 y pide 0xD5 (BtlAct_Request, btl_act_e.c:1430 / 1610): sale volando
    /// hacia atrás de su rumbo (`rumbo`: el del choque lleva el desvío de 0.5 rad), sin el cabeceo del flag 0x94 y sin
    /// pasar por BtlAct_QueueReaction.
    pub fn salir_volando_choque(&mut self, rumbo: f32) {
        self.yaw = rumbo;
        self.bloqueado = false;
        self.guardia = false;
        self.cabeceo_vuelo = 0.0;
        self.mdir = [-sin(self.yaw), -cos(self.yaw)];
        self.v = 0.0;
        self.aplicar_reaccion(17);
    }

    /// Daño del choque de rayos (BtlMember_Damage con 0x800000 << ranura, btl_char_flag_clash.c:357): como un golpe.
    pub fn dano_rayos(&mut self, d: i32) -> i32 {
        self.dano_con(d, false, true, true)
    }

    /// La carrera de su técnica rebota en un gigante (flag 0x64): BtlAct_Request(0xCF).
    pub fn rebota_en_gigante(&mut self) {
        self.bloqueado = false;
        self.guardia = false;
        self.cabeceo_vuelo = 0.0;
        (self.v, self.vy) = (0.0, 0.0);
        self.mdir = [-sin(self.yaw), -cos(self.yaw)];
        self.anim_golpe = self.anim;
        self.aplicar_reaccion(15);
        self.recien = true;
    }

    /// El perdedor de un choque de rayos acaba su 0x104 (BtlAct_ClashLostHandler, btl_act_f.c:3127: held flags 0x1D y
    /// 0x1E y BtlAct_Request(0xD9)): cae sin control, quieto.
    pub fn caer_choque(&mut self) {
        self.bloqueado = false;
        self.guardia = false;
        self.cabeceo_vuelo = 0.0;
        self.v = 0.0;
        self.vy = 0.0;
        self.recien = true;
        self.anim_golpe = self.anim;
        self.caer();
    }

    /// BtlActThrow_SetReleaseHeading (btl_act_h.c:32): rumbo del cuerpo + A (−A en el port), y media vuelta con
    /// react.back; el cabeceo (el del modo de dirección 3, positivo hacia arriba) es B con react.back y −B sin él, por
    /// el coseno del giro de la raíz.
    fn rumbo_de_salida(&mut self) {
        let (a, b) = self.suelta;
        let (vuelta, b) = if self.aire { (PI, b) } else { (0.0, -b) };
        self.yaw = ang(self.yaw - a + vuelta);
        self.cabeceo_suelta = b * cos(self.giro_raiz);
    }

    /// BtlMove_TurnModelYaw(36°, 0.3) hacia el rumbo del que lanza (BtlOpp_GetTargetRot), una vez por actualización.
    fn girar_con_el_que_lanza(&mut self) {
        if self.tick {
            let tope = (36.0f32).to_radians();
            self.yaw = ang(self.yaw + (ang(self.yaw_jugador - self.yaw) * 0.3).clamp(-tope, tope));
        }
    }

    /// BtlActThrow_TurnByRootYaw al empezar 0x97 / 0x189: el rumbo se gira menos `yaw` (la y de la primera clave de
    /// rotación de su raíz, `anim::yaw_raiz_inicial`, en radianes del juego); el rumbo del port es π − el del juego,
    /// así que aquí se suma.
    pub fn girar_por_raiz(&mut self, yaw: f32) {
        if self.accion == RAccion::Agarrado && self.rumbo_suelta.is_none() {
            let y = ang(self.rumbo_agarre + yaw);
            self.rumbo_suelta = Some(y);
            self.yaw = y; // BtlMove_SetHeading: también rot.y
        }
    }

    /// BtlActThrow_SetupDamage (btl_act_f.c:3217) al abrir el que lanza 0x96 / 0x188: `golpes` = eventos 0x200000000 de
    /// esa animación (+ 1 en el picado); daño por golpe = total / (golpes + 5), subido a la decena si no se pasa.
    pub fn preparar_cola_lanz(&mut self, golpes: i32) {
        let total = self.dano_lanz;
        let mut por = total / (golpes + 5);
        let r = por % 10;
        if r != 0 && (por - r + 10) * golpes < total {
            por = por - r + 10;
        }
        self.cola_externa = true;
        self.cola_rush = false;
        self.cola_golpes = golpes;
        self.cola_por = por;
    }

    /// BtlSuper_SetupRushDamage (btl_act_f.c:451): el daño de la secuencia de un rush, repartido entre los `golpes`
    /// eventos 0x200000000 de todos sus pasos (total / (golpes + 5), no más de 15000 y a la decena de arriba); el
    /// último se lleva el resto. Con el bit 0x400 de la técnica los golpes no quitan nada y el total llega al final.
    pub fn preparar_cola_rush(&mut self, golpes: i32) {
        let por = (self.dano_lanz / (golpes + 5)).min(15000);
        self.cola_golpes = golpes;
        self.cola_por = if self.fin_secuencia.1 & 0x400 != 0 { 0 } else { (por + 9) / 10 * 10 };
        self.cola_rush = true;
    }

    /// La parte de BtlActThrow_SetupDamage y BtlSuper_SetupRushDamage que drena: `vida` y `ki` entre los fotogramas
    /// `desde` y `hasta` del que lo hace (los eventos 0x20000 y 0x40000), un poco por actualización.
    pub fn preparar_drenaje(&mut self, vida: i32, ki: i32, desde: f32, hasta: f32) {
        let tramo = (((hasta - desde) as i32) / 2).max(1);
        self.drena = Drenaje { vida, vida_paso: vida / tramo + 1, ki, ki_paso: ki / tramo + 1, desde, hasta };
    }

    /// Los fotogramas entre los que se drena, si queda alguno abierto.
    pub fn drenando(&self) -> Option<(f32, f32)> {
        (self.drena.vida_paso > 0).then_some((self.drena.desde, self.drena.hasta))
    }

    /// BtlMembers_UpdateQueuedDamage (btl_char_member.c:797), una actualización con el que drena en el fotograma `f`:
    /// la vida (BTL_DMG_NO_DEFENSE y BTL_DMG_EXACT) y el ki que ha perdido.
    pub fn paso_drenaje(&mut self, f: f32) -> (i32, f32) {
        if self.drena.desde >= f {
            return (0, 0.0);
        }
        let mut d = self.drena.vida_paso.min(self.drena.vida);
        self.drena.vida -= d;
        if d > 0 && !self.cola_rush {
            // el de un lanzamiento lleva la rebaja del combo (sin BTL_DMG_NO_SCALING)
            d = d * Objetos::combo(&self.atacante, self.combo as i32) / 100;
        }
        if self.objetos.tiene(0x76) {
            d = 0;
        }
        let d = d.min(self.salud).max(0);
        self.salud -= d;
        if d > 0 && self.combo == 0 {
            self.combo = 1;
        }
        let k = self.drena.ki_paso.min(self.drena.ki);
        self.drena.ki -= k;
        let k = (k as f32).min(self.ki).max(0.0);
        self.ki -= k;
        (d, k)
    }

    /// Un evento 0x200000000 en la animación del que lanza (BtlMembers_UpdateQueuedDamage, btl_char_member.c:766):
    /// con 2 golpes o más en la cola, su parte; si no, todo lo que queda. Devuelve el daño aplicado.
    pub fn evento_lanz(&mut self) -> i32 {
        let d = if self.cola_golpes >= 2 { self.cola_por.min(self.dano_lanz) } else { self.dano_lanz };
        self.dano_lanz -= d;
        self.cola_golpes -= 1;
        self.dano_cola(d)
    }

    /// Al llegar al suelo cayendo (0xCE / 0xD9): BtlAct_Request(0xDC) y, libre, sin el flag 0x1E y con una dirección
    /// mantenida (BtlInput_IsHeld(0xF0)), 0x27 (0x25 sin vuelo: los seis exportados vuelan): anim 0xFF y el ki de +0x48
    /// (BtlAct_RecoverHandler fase 0).
    fn aterrizar(&mut self) {
        if self.libre() && self.mando.dir_h != 0 {
            self.pagar_ki(self.coste_recuperar);
            let (id, a) = if self.no_vuela { (0x25, 0xFE) } else { (0x27, 0xFF) };
            self.poner(RAccion::RecuperaSuelo, a, false);
            self.sub = id;
        } else {
            self.suelo(0xDC);
        }
    }

    /// 0xE6: en la actualización siguiente BtlAnim_GetProgress pasa del 40 % y la acción ya decide (fase 2).
    pub fn e6_puede_decidir(&self) -> bool {
        self.accion == RAccion::RecuperaAire && (self.f + 2.0 * self.paso_anim) / self.largo.max(1.0) > 0.4
    }

    /// Entra en 0xE6 (BtlAct_ActionE6 fase 0): 0xEA, o 0xEB con el movimiento de espaldas (BtlAct_IsAirMotion), held
    /// flag 0xE y de cara al rival (con el objetivo fijado: el muñeco siempre lo mira).
    fn recuperar_aire(&mut self) {
        let a = if self.aire { 0xEB } else { 0xEA };
        self.poner(RAccion::RecuperaAire, a, false);
        self.vuelo = true;
        // (la velocidad vertical sigue y la frena ApplyGravity en vuelo: t14/07 sube aún 2.0, 1.1 y 0.2)
        // BtlMove_TurnYaw(2, 2π): de cara al oponente al instante; (3, 2π) with the flag 0x8000 of the 0xEB (btl_act_c.c:346): his back to it, because
        // that animation turns him around by itself
        let (dx, dz) = (self.oponente[0] - self.pos[0], self.oponente[2] - self.pos[2]);
        if dx * dx + dz * dz > 1e-6 {
            self.yaw = ang(atan2(dx, dz) + if anim_de_espaldas(a) { PI } else { 0.0 });
        }
    }

    /// El daño del lanzamiento que quedaba en la cola del que lanza (flag 0x8C al acabar el lanzamiento,
    /// btl_char_member.c:838). Devuelve el daño aplicado.
    pub fn soltar_dano(&mut self) -> i32 {
        self.drena = Drenaje::default();
        let d = core::mem::take(&mut self.dano_lanz);
        let q = self.dano_cola(d);
        self.cola_rush = false;
        q
    }

    fn dano_cola(&mut self, d: i32) -> i32 {
        if d <= 0 {
            return 0;
        }
        if !self.cola_rush {
            return self.dano_golpe(d);
        }
        if self.objetos.tiene(0x76) {
            self.combo += 1;
            return 0;
        }
        let d = self.defensa(d, true).max(1);
        let d = if d >= 10 { (d + 9) / 10 * 10 } else { d };
        self.combo += 1;
        self.salud = (self.salud - d).max(0);
        d
    }

    /// Daño de un golpe (BtlMember_Damage con flags 0: cuenta en el combo).
    fn dano_golpe(&mut self, d: i32) -> i32 {
        self.dano_juego(d, false)
    }

    /// Daño a la guardia (flags 0xC: sin contar el golpe y sin poder matar).
    fn dano_parada(&mut self, d: i32) -> i32 {
        self.dano_juego(d, true)
    }

    /// Movimiento de raíz de la animación (BtlChar_UpdateMotion, igual que el del jugador en `Batalla::mover_raiz`):
    /// BtlChar_PoseToObj resta la raíz del cuadro anterior girada (salvo con la flag 0x2B de una animación nueva) y
    /// BtlChar_ObjToPose lee la nueva: la posición avanza R × (raíz ahora − raíz antes). `raiz`: (id abierto, raíz con
    /// las flags de la tabla, `anim::raiz_tabla`); None sin la tabla de flags o sin animaciones. Casi todas las
    /// reacciones están rebasadas (0x80000000: tambaleos 0xA0..0xBA, aterrizajes, levantarse) y se mueven con ella;
    /// 0xBB..0xC2, 0xC5, 0xCA y 0xCB la tienen a cero. Como en el bucle del juego (BtlAnim_AdvanceLoop), dar la vuelta
    /// a
    /// una animación en bucle no es una animación nueva. Aproximaciones: solo x / z, solo el rumbo, separación del port
    /// (0.9) con el jugador y el radio del escenario. En la secuencia de un rush (`Victima`): colocación común + raíz
    /// entera (ver dentro).
    /// Origen del modelo: `pos` sin la altura de la raíz que la secuencia le sumó (el dibujo conserva la traslación
    /// vertical del nodo 0; como el jugador en main.rs). Fuera de la secuencia, `pos`.
    pub fn pos_dibujo(&self) -> [f32; 3] {
        [self.pos[0], self.pos[1] - self.raiz_y, self.pos[2]]
    }

    /// La altura de la raíz que ya lleva `pos`: de víctima de una secuencia (`mover_raiz`) o, con el oponente de
    /// atacante de la suya, la que pone main.rs (`poner_raiz_y`).
    pub fn raiz_y(&self) -> f32 {
        self.raiz_y
    }

    pub fn poner_raiz_y(&mut self, y: f32) {
        self.raiz_y = y;
    }

    /// Agarrado y en el fundido de 0.3 s: lo que queda de él (unkC84) en el `sujetar` de este paso. BtlCharApi_GetNodePos lee la pose
    /// mezclada, y los dos empiezan el fundido a la vez (0x96 y 0x97): con la pose final, la pelvis tendida quedaba lejos de las
    /// manos y el suelo empujaba al agarrado, que subía al que agarra (chr + 0xF30).
    pub fn mezcla_sujecion(&self) -> Option<f32> {
        let n = self.n_sosten + !self.tick as i32;
        (self.accion == RAccion::Agarrado && n < 8).then(|| 1.0 - (n + 1) as f32 / 9.0)
    }

    /// BtlChars_UpdateHold (btl_char_ctl_d.c:372), llamado entre BtlChar_UpdateStage6 y el contacto con el escenario
    /// (btl_char_mgr.c:1462): en la secuencia de un rush el atacante lleva el flag 0x8B y la víctima el 0x97
    /// (btl_act_f.c:2353 / 2370), y la víctima se desplaza para que su nodo `holdNode` (el del evento BOBJ_EV_NODE de
    /// su
    /// animación; 3 al empezarla) coincida con el nodo 0x34 del atacante. `punto` = nodo 0x34 del atacante en el mundo;
    /// `local` = el nodo de la víctima en el espacio de su modelo (metros del port, sin girar). Sin el flag 0x9B del
    /// atacante (el que se mueve entonces es él) ni el flag 0x34 de la víctima (acerca solo 1 − unkC84).
    /// `empezado`: el que agarra ya está en el lanzamiento (su flag 0x8B, solo en 0x96 / 0x99 / 0x188). El port enseña 0x97 una
    /// actualización antes, y tirando ya en ella el agarrado llegaba a las manos antes de tiempo.
    #[inline(never)]
    pub fn sujetar(&mut self, punto: [f32; 3], local: [f32; 3], empezado: bool) {
        let mut k = 1.0;
        if self.accion == RAccion::Agarrado {
            // con el flag 0x34 (el fundido de 0.3 s de 0x97): 1 − unkC84, que baja 1 / 9 por actualización desde 8 / 9
            if !self.sostenido || !empezado {
                return;
            }
            if !self.tick {
                self.n_sosten += 1;
            }
            if self.n_sosten < 8 {
                if self.tick {
                    return;
                }
                k = (self.n_sosten + 1) as f32 / 9.0;
                // BtlAct_Thrown también lo hace avanzar hacia donde mira el que lanza (BtlMove_Step(9, 6, 3), hasta 1000 km/h y 100 más por
                // actualización) antes de que BtlChars_UpdateHold tire de él; con el tirón entero (k = 1) ya no se nota
                let v = kmh(100.0) * self.n_sosten as f32;
                self.pos[0] += sin(self.yaw_jugador) * v;
                self.pos[2] += cos(self.yaw_jugador) * v;
            }
        } else if self.accion != RAccion::Victima {
            return;
        }
        let (s, c) = (sin(self.yaw), cos(self.yaw));
        let o = self.pos_dibujo();
        self.sujeto_ya = !self.tick;
        let n = [o[0] + local[0] * c + local[2] * s, o[1] + local[1], o[2] - local[0] * s + local[2] * c];
        for i in 0..3 {
            self.pos[i] += (punto[i] - n[i]) * k;
        }
        self.pos_sujeto = self.pos;
        // en el Torneo, BtlMove_ClampToStage va después (etapa 8): no baja del borde del ring
        if crate::torneo::en_uso() && self.libre() && !self.ring.fuera {
            self.pos[1] = self.pos[1].max(crate::torneo::BORDE);
        }
    }

    #[inline(never)]
    pub fn mover_raiz(&mut self, raiz: Option<(usize, Option<[f32; 3]>)>, jugador: [f32; 3], radio_escenario: f32) {
        if self.congelado {
            return;
        }
        if !matches!(self.accion, RAccion::Victima | RAccion::RecuperaSuelo) {
            self.raiz_y = 0.0;
        }
        let Some((id, Some(r))) = raiz else {
            self.raiz_prev = None;
            return;
        };
        if self.accion == RAccion::Victima {
            // BtlChar_PlaceRelative + BtlChar_ObjToPose con el flag 0x40 (sin ZeroRootAxes ni RebaseRoot): posición =
            // colocación + raíz entera girada, (x, -y, -z) × 0.1 como `Batalla::colocar_secuencia`; sin la separación
            // del port ni el radio del escenario; no baja de su suelo
            self.raiz_prev = None;
            if id == self.anim {
                let (x, y, z) = (r[0] * 0.1, -r[1] * 0.1, -r[2] * 0.1);
                let (s, c) = (sin(self.yaw), cos(self.yaw));
                let o = self.vic_origen;
                self.pos = [o[0] + x * c + z * s, (o[1] + y).max(self.cuerpo.suelo), o[2] - x * s + z * c];
                self.raiz_y = y;
            }
            return;
        }
        if id != self.anim {
            return; // la animación aún no está abierta
        }
        // nueva: otra animación u otra cuenta (empezada otra vez con BtlAnim_Play)
        let d = match self.raiz_prev {
            Some((a, n, ant)) if a == self.anim && n == self.anim_n => [r[0] - ant[0], r[1] - ant[1], r[2] - ant[2]],
            _ => r,
        };
        self.raiz_prev = Some((self.anim, self.anim_n, r));
        if self.accion == RAccion::RecuperaSuelo {
            // 0xFF sube unos 2 m con su raíz: la altura pasa a `pos` y el dibujo la resta (t12/08; antes se quedaba a
            // ras del suelo y al acabar perdía el vuelo)
            self.pos[1] -= d[1] * 0.1;
            self.raiz_y = -r[1] * 0.1;
        }
        // (x, -y, -z) × 0.1 girado por el rumbo, como el jugador
        let (x, z) = (d[0] * 0.1, -d[2] * 0.1);
        if x == 0.0 && z == 0.0 {
            return;
        }
        let (s, c) = (sin(self.yaw), cos(self.yaw));
        self.pos[0] += x * c + z * s;
        self.pos[2] += -x * s + z * c;
        if self.tick {
            self.mov_medio[0] += x * c + z * s;
            self.mov_medio[2] += -x * s + z * c;
        }
        // (la separación con el jugador, después: `empujar_fuera`)
        let _ = jugador;
        let rr = crate::sqrt(self.pos[0] * self.pos[0] + self.pos[2] * self.pos[2]);
        if rr > radio_escenario {
            self.pos[0] *= radio_escenario / rr;
            self.pos[2] *= radio_escenario / rr;
        }
    }

    /// Un cuadro de 60 Hz. `jugador`: posición del jugador; `victima`: animación y fotograma de la secuencia de un
    /// rush del jugador (batalla::Batalla::victima).
    /// BtlMove_PushOut del rival (src/battle/btl_char_move.c), después de su paso: el plano vertical entre los dos
    /// con la normal de las posiciones al empezar el cuadro (del rival al jugador, en horizontal), puesto a los dos
    /// radios del jugador: de donde empezó el jugador si se acercaba al rival (oppMove · n < 0), si no de donde
    /// está; la profundidad se reparte según lo que se acercó cada uno (h0 el rival, h1 el jugador desde esa base).
    /// Como un luchador de la CPU, con el objetivo fijado (flag 5): sin la prueba de alturas. Sin empuje con el flag
    /// 0x3F propio (víctima de una secuencia, agarrado) o el 0xAE (el jugador tiene el 0x3F: `jugador_sin_empuje`).
    ///
    /// Una vez por actualización, con los movimientos enteros: el primer paso echa la cuenta con el doble de lo andado
    /// y pone la mitad; el segundo la rehace con lo de verdad. Con medio movimiento cada vez, el que se aparta de lado
    /// empujaba al rival quieto (t48/04).
    #[inline(never)]
    pub fn empujar_fuera(&mut self, ini: [f32; 3], jugador: [f32; 3], jugador_ini: [f32; 3], jugador_sin_empuje: bool) {
        self.libre = self.pos;
        let previo = if self.tick { None } else { self.sep_medio.take() };
        self.sep_medio = None;
        if self.congelado {
            return;
        }
        // flag 0xAD: el jugador salta o va en un dash que mira las alturas (`Batalla::pasa_por_encima`)
        if let Some(alto) = self.jugador_encima {
            let dy = ini[1] - jugador_ini[1]; // +Y del juego hacia abajo
            if dy < -self.altura || alto < dy {
                return;
            }
        }
        let q = [self.pos[0] - ini[0], self.pos[1] - ini[1], self.pos[2] - ini[2]];
        if self.tick {
            self.propio_1 = q;
        } else {
            let a = self.propio_1;
            self.propio = [a[0] + q[0], a[1] + q[1], a[2] + q[2]];
        }
        if matches!(self.accion, RAccion::Victima | RAccion::Agarrado | RAccion::Arrastrado) || jugador_sin_empuje {
            return;
        }
        let mov_j = [jugador[0] - jugador_ini[0], jugador[2] - jugador_ini[2]];
        // el principio de la actualización, lo que anda cada uno en ella y lo que ya puso el primer paso
        let m = match previo {
            Some(a) => SepMedio {
                mov: [a.mov[0] + q[0], a.mov[1] + q[2]],
                mov_j: [a.mov_j[0] + mov_j[0], a.mov_j[1] + mov_j[1]],
                ..a
            },
            None => {
                let k = if self.tick { 2.0 } else { 1.0 };
                SepMedio {
                    ini: [ini[0], ini[2]],
                    jug: [jugador_ini[0], jugador_ini[2]],
                    mov: [q[0] * k, q[2] * k],
                    mov_j: [mov_j[0] * k, mov_j[1] * k],
                    hecho: [0.0; 2],
                }
            }
        };
        let d = [m.jug[0] - m.ini[0], m.jug[1] - m.ini[1]];
        let l = crate::sqrt(d[0] * d[0] + d[1] * d[1]);
        if l < 0.001 {
            return;
        }
        let n = [d[0] / l, d[1] / l];
        let hacia_j = m.mov_j[0] * n[0] + m.mov_j[1] * n[1];
        // la base: de donde empezó el jugador si se acercaba, si no donde está
        let base = if hacia_j < 0.0 { m.jug } else { [m.jug[0] + m.mov_j[0], m.jug[1] + m.mov_j[1]] };
        let fin = [m.ini[0] + m.mov[0], m.ini[1] + m.mov[1]];
        let h0 = (n[0] * m.mov[0] + n[1] * m.mov[1]).max(0.0);
        let h1 = (-hacia_j).max(0.0);
        let ratio = if h0 + h1 < 0.001 { 0.5 } else { h0 / (h0 + h1) };
        let lado = (base[0] - fin[0]) * n[0] + (base[1] - fin[1]) * n[1] - self.radio_par;
        let prof = ((lado + h0) * ratio - h0).min(0.0);
        self.empujado = prof < 0.0;
        let k = if self.tick { 0.5 } else { 1.0 };
        let hecho = [n[0] * prof * k, n[1] * prof * k];
        self.pos[0] += hecho[0] - m.hecho[0];
        self.pos[2] += hecho[1] - m.hecho[1];
        if self.tick {
            self.sep_medio = Some(SepMedio { mov: [q[0], q[2]], mov_j, hecho, ..m });
        }
    }

    /// Dónde ha llegado en este paso sin la separación (para `Batalla::separar`).
    pub fn sin_separar(&self) -> [f32; 3] {
        self.libre
    }

    /// Lo que se movió por su propia acción en la última actualización (`Batalla::rival_propio`).
    pub fn propio(&self) -> [f32; 3] {
        self.propio
    }

    /// BtlAct_ActionE8E9 fase 0: anim 0xD1 en el aire (0xD0 en tierra); 0xE8 gira del todo hacia el centro del
    /// escenario (BtlMove_TurnYaw 7; en el aire, 8: de espaldas a él) y sale hacia donde mira (BtlMove_SetDirection
    /// 2) a 700 km/h; 0xE9 se queda parado. Vuelo (held 0xE).
    fn rebotar(&mut self, id: u16, aire: bool) {
        self.poner(RAccion::Choque, if aire { 0xD1 } else { 0xD0 }, false);
        self.quejarse(0);
        self.sub = id;
        self.vuelo = true;
        if id == 0xE8 {
            self.yaw = if aire { atan2(self.pos[0], self.pos[2]) } else { atan2(-self.pos[0], -self.pos[2]) };
            self.mdir = [sin(self.yaw), cos(self.yaw)];
            self.v = kmh(700.0);
        } else {
            self.v = 0.0;
        }
    }

    /// BtlMove_SetImpulseYaw (btl_char_move.c:1488) en la dirección `mdir`; la velocidad propia no se toca.
    fn empujar(&mut self, v: f32) {
        if v * v > self.impulso[0] * self.impulso[0] + self.impulso[1] * self.impulso[1] {
            self.impulso = [self.mdir[0] * v, self.mdir[1] * v];
        }
    }

    /// BtlMove_ApplyImpulse (btl_char_move.c:1558), la mitad en cada paso de 60 Hz.
    fn aplicar_impulso(&mut self) {
        self.pos[0] += self.impulso[0] * 0.5;
        self.pos[2] += self.impulso[1] * 0.5;
        if !self.tick {
            let l = crate::sqrt(self.impulso[0] * self.impulso[0] + self.impulso[1] * self.impulso[1]);
            let k = if l < kmh(2000.0) / 30.0 { 0.0 } else { (l - kmh(2000.0) / 30.0) / l };
            self.impulso = [self.impulso[0] * k, self.impulso[1] * k];
        }
    }

    /// La fase del paso que viene, la del jugador (como `Batalla::poner_fase`): los dos en el mismo cuadro del juego.
    pub fn poner_fase(&mut self, este_paso: bool) {
        self.tick = !este_paso;
    }

    /// El siguiente `paso` es una actualización de 30 Hz (la que consume `mando`).
    pub fn tick_siguiente(&self) -> bool {
        !self.tick
    }

    /// Un paso de 60 Hz. BtlHit_ApplyHit va al final de la actualización y la acción de la reacción entra en la
    /// siguiente: si el golpe llegó en el segundo paso, este no la mueve todavía.
    #[inline(never)]
    pub fn paso(&mut self, jugador: [f32; 3], victima: Option<&Victima>) {
        if self.congelado {
            self.tick = !self.tick;
            return;
        }
        if core::mem::take(&mut self.recien) && self.tick && victima.is_none() {
            self.tick = false;
            self.espera_golpe = true;
            // el golpe es lo último de la actualización, después de moverse: lo que le quedaba por andar con lo que
            // hacía antes (lo mismo que en el primer paso)
            let m = core::mem::replace(&mut self.mov_medio, [0.0; 3]);
            for i in 0..3 {
                self.pos[i] += m[i];
            }
            return;
        }
        self.espera_golpe = false;
        if let Some(rotura) = self.guardia_pend.take() {
            let forzada = core::mem::take(&mut self.guardia_forzada);
            if forzada != 0 {
                // flags 0x68..0x6A: la 0x38 empieza en su retroceso, de cara al rival (fase 0)
                self.poner(RAccion::Guardia, forzada, false);
                self.anim = forzada;
                self.reempezar();
                let (dx, dz) = (jugador[0] - self.pos[0], jugador[2] - self.pos[2]);
                self.yaw_guardia = Some(atan2(dx, dz));
            } else if matches!(self.accion, RAccion::Guardia | RAccion::Luchando) {
                self.accion = RAccion::Guardia; // flags 0x68..0x6A: la 0x38 forzada desde otra acción
                self.aplicar_retroceso(rotura);
            }
        }
        if self.tick {
            self.t_acc += 1;
        }
        let p0 = self.pos;
        self.paso_accion(jugador, victima);
        self.mov_medio = if self.tick && !matches!(self.accion, RAccion::Victima | RAccion::Agarrado) {
            [self.pos[0] - p0[0], self.pos[1] - p0[1], self.pos[2] - p0[2]]
        } else {
            [0.0; 3]
        };
        self.recien = false;
    }

    fn paso_accion(&mut self, jugador: [f32; 3], victima: Option<&Victima>) {
        self.oponente = jugador;
        self.tick = !self.tick;
        if self.tick {
            self.pos_act = core::mem::replace(&mut self.pos_tick, self.pos);
            // BtlAct_UpdateTimers (btl_char_action.c:993): el combo se borra en cuanto la acción no levanta el flag
            // 0x95. De las reacciones, no lo levantan tumbado (0xD8), al levantarse (0xE1) ni al recuperarse (0xD7)
            // (los flags de todas las ps2_trazas): los ki blasts a uno tumbado no se rebajan (t5/04, 130 cada uno)
            if matches!(self.accion, RAccion::Tumbado | RAccion::Levantarse | RAccion::Recupera) {
                self.combo = 0;
                self.cuenta = [0; 50];
            }
        }
        let (dx, dz) = (jugador[0] - self.pos[0], jugador[2] - self.pos[2]);
        let hacia = atan2(dx, dz);
        // flag 0x31 de cada uno: en el último paso la víctima acaba con su animación, aunque la del atacante dure más
        // (Androide 19, 413 y 424: t47/03); los golpes que queden en la cola esperan al atacante (su flag 0x8C)
        let victima = match victima {
            None if core::mem::take(&mut self.vic_suelta) => {
                self.soltar_dano();
                None
            }
            Some(v) if self.vic_suelta || v.libre && self.accion == RAccion::Victima && self.anim == v.anim && self.tick
                && self.f >= self.largo - 0.1 => {
                if !core::mem::replace(&mut self.vic_suelta, true) {
                    self.terminar_secuencia();
                }
                None
            }
            v => v,
        };
        if let Some(v) = victima {
            // la víctima sigue la cadena del atacante paso a paso (BtlAct_SuperRushSequenceHandler, lado de la
            // víctima): misma colocación y rumbo que el atacante (BtlChar_RequestPlaceRelative con la tabla del
            // atacante, BtlChar_PlaceRelative); su raíz la separa (`mover_raiz`)
            // la suya se para en su último fotograma aunque la del atacante siga (t47/03)
            let f = if self.accion == RAccion::Victima && self.anim == v.anim { v.f.min(self.largo) } else { v.f };
            self.accion = RAccion::Victima;
            self.anim = v.anim;
            self.f = f;
            self.bucle = false;
            self.v = 0.0;
            self.vy = 0.0;
            self.yaw = v.yaw;
            self.vic_origen = v.origen;
            return;
        }
        if self.accion == RAccion::Capturado {
            // fase 2: la 0x1E, sin el flag 0xAF (el otro ya no está en una técnica); la 0x1D, al acabar su animación.
            // Lo que quede en la cola, con el flag 0x8C del otro (`soltar_dano`)
            (self.v, self.vy) = (0.0, 0.0);
            if if self.bucle { !self.captor } else { self.termino() } {
                if self.bucle {
                    self.soltar_dano();
                }
                self.terminar_secuencia(); // sigue: la acción nueva se mueve ya en esta actualización
            } else {
                self.f_ant = self.f;
                self.f += self.paso_anim;
                if self.bucle && !self.tick && self.largo > 0.0 && self.f >= self.largo - 0.1 {
                    self.f = 0.0;
                }
                return;
            }
        }
        if self.accion == RAccion::Victima {
            self.soltar_dano(); // flag 0x8C del atacante: lo que quede en la cola
            self.terminar_secuencia();
        }
        if self.accion == RAccion::Agarrado && self.estampa {
            // BtlAct_SlamThrown fase 1: 0x97 -> 0x9A (AdvanceThen sin fundido) en bucle con el flag 0x97 (sostenido);
            // en 0x9A, MoveVertical(1500 km/h hacia abajo, 10000) con el flag 0xA; 0x9B con la gravedad y al acabar,
            // fase 2: sacudida de las cámaras cercanas (3, 0.4 s) y 0xDE. Fase 2 en 0x9A: en el suelo (flag 0xF) sin
            // el flag 0x23 (ya no lo sostienen) -> 0x9B (sin fundido); el que lanza ya no está en 0xBB -> 0xE6.
            // En el Torneo, también en el borde del ring (0x17). Sin el fondo del escenario (0x16) ni el flag 0x8C
            // (la fase 2 pide la animación y entra en la actualización siguiente: 0x9A se ve al menos una, t20/08)
            if self.anim == 0x97 && self.termino() {
                self.poner(RAccion::Agarrado, 0x9A, true);
                self.estampa_pide = 0;
            } else if self.anim == 0x9A && self.tick && self.estampa_pide == 0x9B {
                self.poner(RAccion::Agarrado, 0x9B, false);
            } else if self.anim == 0x9A && self.tick && self.estampa_pide == 0xE6 {
                self.estampa = false;
                self.recuperar_aire();
            } else if self.anim == 0x9B && self.termino() {
                if !self.cola_externa {
                    self.soltar_dano();
                }
                self.estampa = false;
                self.sacudir_cerca(1000.0, 3.0, 0.4);
                self.vy = 0.0;
                self.suelo(0xDE);
            }
            if self.anim == 0x9A && !self.tick {
                // (en el segundo paso: la fase 1 ya lo ha bajado)
                self.estampa_pide = if !self.estampa_sigue || self.ring.borde {
                    0xE6
                } else if !self.estampa_sostiene && self.altura_sobre_suelo() <= 0.0 {
                    0x9B
                } else {
                    0
                };
            }
            if self.accion == RAccion::Agarrado && (self.estampa_sostiene || self.anim == 0x97) {
                // BtlChars_UpdateHold: pegado a las manos del que lanza (como el agarre normal). En 0x97 siempre: el
                // que lanza puede ir un paso por detrás (pasa a 0xBB al ver al rival agarrado)
                self.girar_con_el_que_lanza();
                self.vy = 0.0;
                self.f_ant = self.f;
                if self.retener > 0 {
                    self.retener -= 1;
                } else {
                    self.f += self.paso_anim;
                }
                if self.bucle && !self.tick && self.largo > 0.0 && self.f >= self.largo - 0.1 {
                    self.f = 0.0;
                }
                return;
            }
        }
        if self.accion == RAccion::Agarrado && !self.estampa {
            // BtlAct_Thrown (btl_act_h_b.c): el rumbo es el del que lanza (BtlMove_TurnYaw modo 9) y el modelo lo sigue.
            // Mientras lo sostienen, `sujetar` (BtlChars_UpdateHold) pone su nodo de sujeción en el 0x34 del que lanza;
            // en cuanto lo suelta (0x96 acaba antes que 0x97) avanza a 1000 km/h hacia donde mira el que lanza, aún
            // en 0x97 (t2/08: siete actualizaciones a 9.26)
            if !self.acaba_ahora() {
                self.girar_con_el_que_lanza();
            }
            // En la segunda actualización suelto (el flag 0x23 cayó en la anterior) BtlActThrow_SetReleaseHeading le
            // pone el rumbo de salida: el modelo salta A grados (y media vuelta con react.back) y el cabeceo queda en
            // ±B × cos(giro de la raíz); desde la siguiente BtlMove_Step(9, 6, 3) vuelve a girar el modelo hacia el que
            // lanza y avanza con ese cabeceo (t31/04: A = 45° y una actualización de vuelta, sale a 31.5°)
            if self.tick && !self.sostenido {
                self.n_suelto += 1;
            }
            if !self.sostenido && !self.acaba_ahora() {
                let b = self.cabeceo_suelta;
                let v = kmh(1000.0) * 0.5;
                self.pos[0] += sin(self.yaw_jugador) * cos(b) * v;
                self.pos[1] += sin(b) * v;
                self.pos[2] += cos(self.yaw_jugador) * cos(b) * v;
            }
            if !self.tick && !self.sostenido && self.n_suelto == 2 {
                self.rumbo_de_salida();
            }
            self.f_ant = self.f;
            if self.retener > 0 {
                self.retener -= 1;
            } else {
                self.f += self.paso_anim;
            }
            if self.termino() {
                if !self.cola_externa {
                    self.soltar_dano();
                }
                // Fase 3: BtlActThrow_SetReleaseHeading (btl_act_h.c:32) si nadie lo soltó antes, y el flag 0x33
                // (BtlChar_ApplyRootYaw, btl_char_ctl_d.c:132): el giro de la raíz de 0x97 pasa a su rumbo (en el
                // port, restado); sale hacia atrás (modo 5) o, con react.back, hacia delante (modo 3)
                if self.n_suelto < 2 {
                    self.rumbo_de_salida();
                }
                self.yaw = ang(self.yaw - self.giro_raiz);
                let y = if self.aire { self.yaw } else { self.yaw + PI };
                self.mdir = [sin(y), cos(y)];
                // BtlChar_ApplyRootYaw también gira el cabeceo: por el coseno del mismo giro (t44/08: B = 35° con la raíz a
                // 180° sale subiendo; t45/08: B = −30°, bajando)
                let c = self.cabeceo_suelta * cos(self.giro_raiz);
                self.cabeceo_vuelo = if self.aire { c } else { -c };
                let r = self.pendiente;
                if !self.silencio {
                    self.quejarse(2); // BtlAct_Thrown, fin de la animación
                }
                self.aplicar_reaccion(r);
                // la reacción pedida ya se mueve en esta actualización
            } else {
                return;
            }
        }
        self.f_ant = self.f;
        self.f += self.paso_anim;
        if self.bucle && !self.tick && self.largo > 0.0 && self.f >= self.largo - 0.1 {
            self.f = 0.0;
        }
        let anim_n0 = self.anim_n;
        let volaba = self.accion == RAccion::Volando;
        let caia = self.accion == RAccion::Suelo;
        let recuperaba = self.accion == RAccion::RecuperaAire;
        let salia = matches!(self.accion, RAccion::Tambaleo | RAccion::Aturdido | RAccion::Levantarse
            | RAccion::RecuperaAire | RAccion::Paralizado);
        let mut obj_v = 0.0;
        let mut acel = kmh(100.0);
        let mut frenar_vertical = false;
        // BtlMove_MoveVertical (objetivo, aceleración) en vez de la gravedad
        let mut vertical: Option<(f32, f32)> = None;
        // el ring del Torneo: sujeto a su borde (flag 0x17), derribado, tumbado, cayendo o lanzado, 0xE6
        let en_torneo = crate::torneo::en_uso();
        if en_torneo && self.tick && self.ring.borde && self.libre()
            && (matches!(self.accion, RAccion::Suelo | RAccion::Tumbado | RAccion::Cayendo)
                || self.accion == RAccion::Lanzado && self.anim == 0xDB)
        {
            self.recuperar_aire();
        }
        // en el fondo del escenario, quien sale volando o cae se recupera en el aire (btl_act_a.c:2904 y 3559), y a quien estampan lo
        // sueltan (btl_act_h_b.c:330)
        if self.tick && self.en_fondo {
            if matches!(self.accion, RAccion::Volando | RAccion::Cayendo) && self.libre() {
                self.recuperar_aire();
            } else if self.accion == RAccion::Agarrado && self.estampa && self.anim == 0x9A {
                self.estampa_pide = 0xE6;
            }
        }
        match self.accion {
            RAccion::Neutral => {
                // con el held flag 0xE y lejos del suelo, flotando (anim 0x26, frena la vertical, como el neutral en
                // vuelo del jugador); a menos de 50 km/h de él, aterriza y lo baja
                if self.vuelo && self.altura_sobre_suelo() >= kmh(50.0) {
                    self.anim = 0x26;
                    frenar_vertical = true;
                } else {
                    self.vuelo = false;
                    self.anim = 0;
                }
                self.bucle = true;
                self.combo = 0;
                self.cuenta = [0; 50];
                self.inclinacion = 0.0;
                // conserva su rumbo: BtlAct_NeutralHandler (btl_act_d.c:381) llama a BtlMove_Step(6, 6, 7), que no gira
                // hacia el oponente; solo lo sigue la cabeza (BtlChar_SetLookEnabled, animacion/vivo.rs)
                if self.ko() {
                    // sin vida de pie (p. ej. por el daño a la guardia): al suelo, K.O.
                    self.tumbar();
                } else if self.paralisis > 0 {
                    // BtlDecide_Common máscara 8: paralizado -> 0xD3
                    self.poner(RAccion::Paralizado, 0xB7, true);
                    self.sub = 0xD3;
                } else if self.sin_ki {
                    // BtlDecide_Common máscara 4: flag 0xBE -> 0xEA (BtlAct_Action0xEA: 0xD4 con fundido 0.15)
                    self.poner(RAccion::SinKi, 0xD4, true);
                } else if self.guardia {
                    self.poner(RAccion::Guardia, self.pose_guardia(), true);
                }
            }
            RAccion::Guardia => {
                // BtlAct_GuardHandler: pose 0xEF en bucle; 0xF0 / 0xF5 vuelven a 0xEF al acabar (AdvanceThen);
                // Step(6, 5, 2, 0, 100 km/h): frena. El rumbo se fija hacia el jugador al entrar (fase 0,
                // BtlMove_TurnYaw(2, π), btl_act_c.c:774) y el modelo gira hasta él (36°, 0.3)
                let d = ang(*self.yaw_guardia.get_or_insert(hacia) - self.yaw);
                let paso = (if d < 0.0 { -d } else { d }) * 0.163;
                let paso = paso.max(0.0157).min(0.314);
                self.yaw = ang(self.yaw + d.clamp(-paso, paso));
                self.combo = 0;
                if matches!(self.anim, 0xF0 | 0xF2 | 0xF4 | 0xF5) && self.termino() {
                    let a = if self.anim == 0xF5 { 0xEF } else { self.anim - 1 };
                    self.poner(RAccion::Guardia, a, true);
                    self.bucle = true;
                }
                if self.ko() {
                    // sin vida no está libre: deja la guardia y cae (como en neutral)
                    self.tumbar();
                } else if !self.guardia && matches!(self.anim, 0xEF | 0xF1 | 0xF3) {
                    self.poner(RAccion::Neutral, 0, true); // condición 34 (soltar la guardia) -> 0xB
                }
            }
            RAccion::Tambaleo => {
                // BtlMove_ApplyGravity: con el held flag 0xE frena la vertical; sin él, cae
                frenar_vertical = self.vuelo;
                if self.termino() {
                    self.poner(RAccion::Neutral, 0, true);
                }
            }
            RAccion::Retroceso => {
                self.vuelo = false; // BtlAct_KnockBackHandler: BtlChar_ClearFlag(chr, 0xE)
                // (en el Torneo, de la mitad a entera según la vida que le falta: btl_act_a.c:3083)
                obj_v = kmh(700.0) * if en_torneo { (1.0 - self.vida()) * 0.5 + 0.5 } else { 1.0 };
                acel = 10000.0;
                frenar_vertical = true;
                match self.anim {
                    0xBD | 0xC0 => {
                        if self.termino() {
                            self.poner(RAccion::Retroceso, self.anim + 1, true);
                        }
                    }
                    0xBE | 0xC1 => {
                        if self.tick {
                            self.cont -= 1;
                        }
                        // con la cuenta a 0, BtlAnim_AdvanceThen: el bucle acaba su vuelta y después 0xBF / 0xC2
                        // (btl_act_a.c:3093)
                        if self.cont <= 0 {
                            self.bucle = false;
                            if self.termino() {
                                // libre, sin el flag 0x1D y con una dirección mantenida: 0xE6 (btl_act_a.c:3097)
                                if self.libre() && (self.mando.dir_h != 0 || en_torneo) {
                                    self.recuperar_aire();
                                } else {
                                    self.poner(RAccion::Retroceso, self.anim + 1, false);
                                }
                            }
                        }
                    }
                    _ => {
                        if self.termino() {
                            self.tumbar();
                        }
                        // btl_act_a.c:3115: más alto sobre el suelo que el muñeco (1.8 m) y pasado el 60 %, cae (0xD9)
                        if self.accion == RAccion::Retroceso && self.altura_sobre_suelo() > 1.8
                            && self.tick && self.progreso() > 0.6 {
                            self.caer();
                        }
                    }
                }
            }
            RAccion::Empujado => {
                // 0xCF / 0xD0 a 500 km/h (acel. 100 km/h), 0xD1 parado; acaba al terminar la animación (flag 0x31) o,
                // en el aire, pasado el 70 %: en el suelo 0xDB, si no cae (0xD9)
                self.vuelo = false; // BtlAct_ActionCFtoD1: BtlChar_ClearFlag(chr, 0xE)
                obj_v = if self.sub == 0xD1 { 0.0 } else { kmh(500.0) };
                // btl_act_a.c:2980: a más de 10 unidades (1 m) del suelo frena la vertical; si no, cae
                frenar_vertical = self.altura_sobre_suelo() > 1.0;
                let en_aire = (self.pos[1] - self.cuerpo.suelo) > 0.0;
                if self.termino() || (en_aire && self.tick && self.progreso() > 0.7) {
                    if en_aire && en_torneo && self.libre() {
                        self.recuperar_aire(); // btl_act_a.c:3009
                    } else if en_aire {
                        self.caer();
                    } else {
                        self.suelo(0xDB);
                    }
                    // btl_act_a.c:3015: libre y sin el flag 0x1E, ↑ -> 0x26 (anim 0xFE, en vuelo; el juego sigue al
                    // dash
                    // 0xF pasado el 40 %: `sigue`); ↓ -> 0x25 en el suelo (0xFE), 0xE6 en el aire
                    let m = self.mando;
                    if self.libre() && m.dir_h & MANDO_ARRIBA != 0 {
                        self.pagar_ki(self.coste_recuperar);
                        self.poner(RAccion::RecuperaSuelo, 0xFE, false);
                        self.sub = 0x26;
                        self.vuelo = true;
                    } else if self.libre() && m.dir_h & MANDO_ABAJO != 0 {
                        if en_aire {
                            self.recuperar_aire();
                        } else {
                            self.pagar_ki(self.coste_recuperar);
                            self.poner(RAccion::RecuperaSuelo, 0xFE, false);
                            self.sub = 0x25;
                        }
                    }
                }
            }
            RAccion::Paralizado => {
                // BtlMove_Step(6, 6, 7, 0, 100 km/h): frena; 0xD3 con la gravedad (BtlMove_ApplyGravity), 0xE0 cae
                frenar_vertical = self.vuelo && self.sub == 0xD3;
                if self.tick && self.paralisis <= 0 {
                    if self.sub == 0xD3 {
                        self.poner(RAccion::Neutral, 0, true);
                    } else {
                        self.tumbar();
                    }
                }
            }
            RAccion::Aturdido => {
                // BtlAct_ActionCBtoCC: ritmo de machacar (0xCB escalado), parado, al acabar neutral; 0xCC se inclina
                // (1 − progreso) × −90° y se endereza. BtlMove_ApplyGravity: con el held flag 0xE frena la vertical
                frenar_vertical = self.vuelo;
                if self.tick {
                    let e = self.escalado;
                    self.ritmo_machacar(e);
                }
                if self.inclina {
                    // (45° hacia delante si lo golpearon por la espalda)
                    let g = if self.anim_aire() { 45.0 } else { -90.0 };
                    self.inclinacion = (1.0 - self.progreso()) * grados(g);
                }
                if self.termino() {
                    self.poner(RAccion::Neutral, 0, true);
                }
            }
            RAccion::Rebote => {
                // BtlAct_GroundBounceHandler: 0xDC -> 0xDD al ritmo de machacar (escalado), desliza a 50 km/h hacia
                // atrás; al acabar 0xDD (`acabar_rebote`), 0xDB o una recuperación. En vuelo (0xE) flota (ApplyGravity)
                if self.tick {
                    self.ritmo_machacar(true);
                }
                obj_v = kmh(50.0);
                frenar_vertical = self.vuelo;
                if self.termino() {
                    if self.anim == 0xDC {
                        let t = self.paso_anim;
                        self.poner(RAccion::Rebote, 0xDD, false);
                        self.paso_anim = t;
                    } else {
                        self.acabar_rebote();
                    }
                }
            }
            RAccion::Lanzado => {
                // BtlAct_LaunchedHandler: cae con la gravedad (BtlMove_Fall), avanza hacia atrás a 1000 km/h; 0xDA
                // mientras sube y 0xDB al empezar a caer; con 0xDB, a menos de dos actualizaciones del suelo, 0xDC
                self.vuelo = false; // BtlAct_LaunchedHandler: BtlChar_ClearFlag(chr, 0xE)
                obj_v = kmh(1000.0);
                if self.anim == 0xDA && self.vy < 0.0 {
                    self.poner(RAccion::Lanzado, 0xDB, true); // BtlAnim_Request(0xDB, 0.4)
                }
                if self.anim == 0xDB && (self.pos[1] - self.cuerpo.suelo) + self.vy * 2.0 <= 0.0
                    && (!en_torneo || self.ring.fuera || self.cuerpo.suelo > crate::torneo::BORDE)
                {
                    self.aterrizar(); // 0xDC, o 0x27 con una dirección (btl_act_a.c:2860)
                }
                // btl_act_a.c:2878: cayendo contra una pared (cualquier dirección): la elástica, 0xE8 / 0xE7; de
                // espaldas, 0xDC como en el suelo; si no 0xE7, o 0x29 con una dirección
                if self.accion == RAccion::Lanzado && self.tick && self.anim == 0xDB
                    && self.normal_pared.is_some_and(|n| n[1] < 0.707)
                {
                    let aire = self.anim_aire();
                    if self.pared_elastica() && self.libre() {
                        self.rebotar(0xE8, aire);
                    } else if !self.pared_elastica() && self.aire {
                        self.aterrizar();
                    } else if !self.pared_elastica() && self.libre() && self.mando.dir_h != 0 {
                        self.yaw = ang(self.yaw + PI);
                        self.v = 0.0;
                        self.poner(RAccion::RecuperaSuelo, 0x100, false);
                        self.sub = 0x29;
                    } else {
                        self.v = 0.0;
                        self.poner(RAccion::Pared, if aire { 0xC9 } else { 0xC8 }, false);
                        self.quejarse(0); // BtlAct_ActionE7
                    }
                }
                if self.tick && self.agua.hundido {
                    self.tumbar(); // btl_act_a.c:2901
                }
                // btl_act_a.c:2917: pasados 8 cuadros de la acción y libre, la entrada 47 (↓ mantenido y un botón de
                // cara pulsado) -> 0xE6 (la 48, ↑ + cara -> postura 0x68 en vuelo, no está)
                if self.accion == RAccion::Lanzado && self.tick && self.t_acc > 8 && self.libre()
                    && self.mando.dir_h & MANDO_ABAJO != 0 && self.mando.cara_p
                {
                    self.recuperar_aire();
                }
            }
            RAccion::Suelo => {
                // BtlAct_DownHandler: frena (50 km/h ÷ 3 por actualización); 0xDC / 0xDD -> 0xDB; 0xDA / 0xDB ->
                // tumbado (0xD8)
                acel = kmh(50.0) / 3.0;
                if self.termino() {
                    match self.sub {
                        0xDC | 0xDD => self.suelo(0xDB),
                        _ => {
                            self.tumbar();
                            // la 0xD8 frena ya en su primera actualización; aún deslizando (0xD2 / 0xD3), como hasta ahora
                            if !matches!(self.anim, 0xD2 | 0xD3) {
                                acel = kmh(100.0);
                            }
                        }
                    }
                }
            }
            RAccion::Volando => {
                obj_v = if en_torneo { self.v_vuelo.min(kmh(1000.0)) } else { self.v_vuelo };
                acel = 10000.0;
                frenar_vertical = true;
                if self.tick {
                    self.cont -= 1;
                    self.vol_t += 1;
                    // BtlAct_BlowAwayHandler fase 2, libre y con flags2 & 0x40: cada botón de cara pulsado
                    // (BTLB_ANY_FACE) suma y con (1 − vida) × 12 + 4 pulsaciones, 0xD7. Sin los flags 0x1D / 0x1E
                    // ni BtlDecide_Main(0x10000000)
                    let m = self.mando;
                    if self.libre() {
                        if self.flags2 & 0x40 != 0 && m.cara_p {
                            self.machaque += 1;
                            let vida = self.salud.max(0) as f32 / self.salud_max as f32;
                            if self.machaque >= ((1.0 - vida) * 12.0) as i32 + 4 {
                                let a = self.var(0x18D, 0x18E);
                                self.poner(RAccion::Recupera, a, false);
                                self.v_vuelo *= 0.5;
                                self.v *= 0.5;
                            }
                        }
                    }
                }
                // BtlMove_IsHeadingIntoFloor(70°): en el suelo y moviéndose hacia él más de 20° por debajo de la
                // horizontal. Con ↓ (entrada 40 → flag 0x21) o ↑ (41 → 0x22) mantenidos, libre, pasados 8 cuadros y
                // con el ki de +0x48: BtlAct_QueueFlag21Action (0x27, 0x25 sin vuelo; 0x28 con ↑ y el objetivo
                // fijado; 0x27 con ↑ sin fijar). Si no, 500 de daño, sacudida y 0xDD.
                // Si no, BtlMove_IsHeadingIntoWall(70°) (flag 0x1F y moviéndose contra ella): ↓ → 0x29, ↑ fijado →
                // 0x2A (BtlAct_QueueFlag21ActionB); si no, 500 de daño, sacudida y 0xE7. Sin los objetos rompibles
                // (unk18060 & 0x40 -> 0xE8 / 0xE7), que el port aún no tiene
                // La primera actualización vuela y al final de ella se mira (vol_t > 1): en el juego el rival estampado
                // contra el suelo está una actualización en 0xD5
                let vh = self.v * cos(self.cabeceo_vuelo);
                let v2 = self.v * self.v;
                let toca = if self.vol_t > 1 { self.contra_suelo() } else { None };
                let suelo = toca == Some(true);
                let pared = toca == Some(false)
                    || (!suelo && self.cuerpo.contra_pared && self.normal_pared.is_none() && !self.rompio
                        && vh * vh > 0.117 * v2);
                // una pared elástica (flag 0x40 del triángulo, work + 0x18060; la del ring y pocas más): 0xE8 libre o
                // 0xE7, sin los 500 de daño de las demás
                if self.accion == RAccion::Volando && self.tick && pared && self.pared_elastica() {
                    let aire = self.anim_aire();
                    if self.libre() {
                        self.rebotar(0xE8, aire);
                    } else {
                        self.v = 0.0;
                        self.poner(RAccion::Pared, if aire { 0xC9 } else { 0xC8 }, false);
                        self.quejarse(0); // BtlAct_ActionE7
                    }
                } else if self.accion == RAccion::Volando && self.tick && (suelo || pared) {
                    let m = self.mando;
                    let puede = self.libre() && self.vol_t > 8 && self.ki >= self.coste_recuperar;
                    let arriba = m.dir_h & MANDO_ARRIBA != 0;
                    let id = if !puede || (m.dir_h & MANDO_ABAJO == 0 && !arriba) {
                        None
                    } else if suelo {
                        Some(if m.dir_h & MANDO_ABAJO == 0 && self.fijado {
                            0x28
                        } else if self.no_vuela {
                            0x25
                        } else {
                            0x27
                        })
                    } else {
                        Some(if m.dir_h & MANDO_ABAJO == 0 && self.fijado { 0x2A } else { 0x29 })
                    };
                    if let Some(id) = id {
                        // BtlAct_RecoverHandler fase 0: anim por acción; 0x29 / 0x2A dan media vuelta y paran
                        self.pagar_ki(self.coste_recuperar);
                        let anim = match id {
                            0x25 => 0xFE,
                            0x28 => 0x101,
                            0x29 => 0x100,
                            0x2A => 0x102,
                            _ => 0xFF,
                        };
                        if id >= 0x29 {
                            self.yaw = ang(self.yaw + PI);
                            self.v = 0.0;
                        }
                        self.poner(RAccion::RecuperaSuelo, anim, false);
                        self.sub = id;
                    } else {
                        self.dano_juego(500, false);
                        self.sacudir_cerca(1000.0, 3.0, 0.4);
                        self.empujado = false;
                        if suelo {
                            self.suelo(0xDD);
                        } else {
                            // BtlAct_ActionE7: anim 0xC9 (0xC8 en tierra), sin vuelo y parado
                            self.v = 0.0;
                            let aire = self.anim_aire();
                            self.poner(RAccion::Pared, if aire { 0xC9 } else { 0xC8 }, false);
                            self.quejarse(0); // BtlAct_ActionE7
                        }
                    }
                }
                // Sin suelo ni pared: el límite del escenario (flag 0x14) moviéndose hacia fuera (posición · rumbo >
                // 0.7, los dos en 3D) -> 0xE8 libre, si no 0xE7; y sin tocar el límite, BtlMove_IsBlockedByOpponent (empujado por el rival y
                // las alturas solapadas) con el rival delante si es una animación del aire (detrás si no) -> 0xE9
                // libre, si no 0xE7. Los dos sin daño (BtlAct_BlowAwayHandler, btl_act_a.c:3313-3330)
                if self.accion == RAccion::Volando && self.tick {
                    let rr = crate::sqrt(escalar3(self.pos, self.pos)).max(0.001);
                    let (sc, cc) = (sin(self.cabeceo_vuelo), cos(self.cabeceo_vuelo));
                    let fuera = escalar3(self.pos, [self.mdir[0] * cc, sc, self.mdir[1] * cc]) / rr;
                    // BtlAct_IsAirMotion(chr, 0): la animación del vuelo (flag 0x8000), no la altura: un rival
                    // lanzado a ras de suelo va en una animación del aire y no choca con quien tiene detrás
                    let aire = self.anim_aire();
                    let dy = jugador[1] - self.pos[1];
                    let bloqueado = self.empujado && if dy > 0.0 { dy < 0.9 } else { -dy < 0.9 };
                    let delante = ang(hacia - self.yaw).abs() < PI * 0.5;
                    let choque = if self.limite {
                        if fuera > 0.7 { Some(0xE8) } else { None }
                    } else if bloqueado && delante == aire {
                        Some(0xE9)
                    } else {
                        None
                    };
                    if let Some(id) = choque {
                        if self.libre() {
                            self.rebotar(id, aire);
                        } else {
                            self.v = 0.0;
                            self.poner(RAccion::Pared, if aire { 0xC9 } else { 0xC8 }, false);
                            self.quejarse(0); // BtlAct_ActionE7
                        }
                    }
                }
                // (la pide la actualización 51 y entra en la siguiente)
                if self.accion == RAccion::Volando && self.cont < -1 {
                    if en_torneo && self.libre() {
                        self.recuperar_aire(); // btl_act_a.c:3202
                    } else {
                        self.caer(); // 0xD9
                    }
                }
                if !matches!(self.accion, RAccion::Volando | RAccion::Cayendo) {
                    // la acción nueva ya puso su velocidad: este paso no vuelve a la del vuelo
                    obj_v = self.v;
                    acel = 0.0;
                    vertical = None;
                }
            }
            RAccion::Choque => {
                // BtlAct_ActionE8E9 fase 1: BtlMove_Step(6, 5, 2, 0, 100 km/h) frenando y gravedad -> 0xB
                obj_v = 0.0;
                acel = kmh(100.0);
                // BtlMove_ApplyGravity con el held flag 0xE (en vuelo): no cae, frena la vertical
                frenar_vertical = self.vuelo;
                if self.termino() {
                    self.poner(RAccion::Neutral, 0, false);
                }
            }
            RAccion::Pared => {
                // BtlAct_ActionE7 fase 1: BtlMove_Step(6, 5, 6, 0, 100 km/h) y gravedad; al acabar, 0xDB en el
                // suelo, si no 0xD9 (cae)
                self.vuelo = false;
                obj_v = 0.0;
                acel = kmh(100.0);
                if self.termino() {
                    if self.piso || self.altura_sobre_suelo() <= 0.0 { // flag 0xF (en una cuesta, t15/09)
                        self.suelo(0xDB);
                    } else {
                        self.caer();
                    }
                }
            }
            RAccion::RecuperaSuelo => {
                // BtlAct_RecoverHandler fase 1: BtlMove_Step(6, 6, 7, 0, 100 km/h) frenando, en vuelo (held 0xE)
                frenar_vertical = true;
                obj_v = 0.0;
                acel = kmh(100.0);
                self.vuelo = true;
                if self.termino() || (self.sub == 0x26 && self.tick && self.progreso() > 0.4) {
                    self.sigue = match self.sub {
                        0x28 | 0x2A => 0x19,
                        0x26 => 0xF,
                        _ => 0,
                    };
                    self.poner(RAccion::Neutral, 0, false);
                }
            }
            RAccion::RecuperaAire => {
                // BtlAct_ActionE6 fase 1: BtlMove_Step(6, 5, 7, 0, 50 km/h), en vuelo; al acabar, neutral. Fase 2:
                // pasado el 40 % decide (BtlDecide_Main 0x81C68, Attack 0xF, Common 6; sin andar: mantener una
                // dirección
                // no la corta, medido en PCSX2 t7/07): con un botón de cara, neutral ya, y la batalla lo hace en la
                // actualización siguiente
                obj_v = 0.0;
                acel = kmh(50.0);
                frenar_vertical = true;
                self.vuelo = true;
                let m = self.mando;
                if self.termino() || (!self.es_jugador && self.tick && self.progreso() > 0.4 && m.cara_p) {
                    self.poner(RAccion::Neutral, 0x26, true);
                }
            }
            RAccion::Recupera => {
                // BtlAct_BlowRecoverHandler: BtlMove_Step(6, 6, …, 0, 50 km/h) frenando, en vuelo (held flag 0xE);
                // al acabar la animación 0xB (0x19, el dash contra el rival, con ↑ mantenida: BtlInput_IsHeld(0x10))
                obj_v = 0.0;
                acel = kmh(50.0);
                frenar_vertical = true;
                if self.termino() {
                    self.sigue = if self.mando.dir_h & MANDO_ARRIBA != 0 { 0x19 } else { 0 };
                    self.poner(RAccion::Neutral, 0, false);
                }
            }
            RAccion::Cayendo => {
                // BtlAct_FallHandler: cae (BtlMove_Fall) frenando 500 km/h ÷ 30 por actualización; a menos de dos
                // actualizaciones del suelo (BtlAct_GetFramesToGround < 2: altura + 2 × vy ≤ 0), en él o contra una
                // pared (flag 0x1F), 0xDC (btl_act_a.c:3531)
                self.vuelo = false; // BtlAct_FallHandler: BtlChar_ClearFlag(chr, 0xE)
                acel = kmh(500.0) / 30.0;
                let h = self.altura_sobre_suelo();
                let baja = self.vy + self.v * sin(self.cabeceo());
                // (fase 2: al empezar una actualización, con lo que dejó la anterior)
                if self.tick && self.t_acc == 0 {
                    // recién pedida: la fase 2 decide después de su primera actualización
                } else if self.tick && if en_torneo {
                    self.cuerpo.en_suelo
                } else {
                    h <= 0.0 || h + baja * 2.0 <= 0.0 || self.cuerpo.contra_pared
                } {
                    self.aterrizar(); // 0xDC, o 0x27 con una dirección (btl_act_a.c:3531)
                } else if self.tick && self.libre() && self.mando.cara_p {
                    // btl_act_a.c:3564: un botón de cara (BTLB_ANY_FACE), libre y sin el flag 0x1D -> 0xE6
                    self.recuperar_aire();
                } else if self.tick && self.agua.hundido {
                    self.tumbar(); // btl_act_a.c:3556
                }
            }
            RAccion::Tumbado => {
                // BtlAct_LieDownHandler: animación en bucle, que cambia con BtlActB_PickDownAnim (0xD2 deslizando ->
                // 0xD5 parado; Request con fundido 0.15); 0xD2 frena 500 km/h ÷ 30 por actualización, 0xD5 100 km/h;
                // cae con la gravedad. Libre y pasadas 90 actualizaciones, levantarse (0xE1). Al entrar baja el held
                // flag 0xE; en el agua lo levanta, y con 0xD7 / 0xD8 se hunde a 30 km/h
                self.vuelo = self.agua.hundido;
                if matches!(self.anim, 0xD7 | 0xD8) {
                    vertical = Some((-kmh(30.0), kmh(100.0)));
                }
                if self.tick {
                    // BtlAnim_Request: lo pedido en una actualización empieza en la siguiente. La velocidad que mira es
                    // la distancia recorrida en la última actualización (`moved`), con la caída
                    // Solo sin el flag 0x34: el fundido de 0,15 s de la que empieza dura tres (btl_act_a.c:3402; t74/02)
                    self.tumbado_n += 1;
                    let a = self.anim_tumbado();
                    if let Some(a) = self.tumbado_pide.take() {
                        self.poner(RAccion::Tumbado, a, true);
                        self.tumbado_n = 1;
                    } else if self.tumbado_n >= 4 && a != self.anim {
                        self.tumbado_pide = Some(a);
                    }
                }
                acel = if matches!(self.anim, 0xD2 | 0xD3) { kmh(500.0) / 30.0 } else { kmh(100.0) };
                // btl_act_a.c:3454: sin suelo en este paso ni en el anterior (flag 0xF), sin pared (0x1F) y a más de
                // 0.3 alturas del muñeco (0.54 m) sobre el suelo: cae (0xD9), p. ej. deslizando por un borde
                let cu = self.cuerpo;
                if !cu.en_suelo && !cu.en_suelo_antes && !cu.contra_pared && !self.agua.hundido
                    && self.altura_sobre_suelo() > 1.8 * 0.3
                {
                    self.caer();
                } else if self.tick {
                    self.cont -= 1;
                    if self.ko() {
                        self.ko_t += 1;
                    }
                }
                if self.accion != RAccion::Tumbado {
                } else if self.ko() {
                    if self.ko_t >= KO_SEGUNDOS_TEST * 30 {
                        self.salud = self.salud_max; // test: vuelve con la vida llena (y las barras del principio)
                        self.ki = 40000.0;
                        self.blast = 100000;
                        self.levantar();
                    }
                } else if self.cont <= 0 {
                    if self.agua.hundido {
                        self.recuperar_aire(); // btl_act_a.c:3461
                    } else {
                        self.levantar();
                    }
                } else if self.tick && self.libre() && (!self.poca_vida || self.debe <= 0) {
                    // BtlAct_LieDownHandler + BtlAct_CheckRecoveryInput (btl_act_j.c:1043), solo con mando (el
                    // jugador): una dirección pulsada -> 0xE2 / 0xE3 (←/→) o 0xE5 / 0xE4 (↑/↓), cambiadas si el
                    // modelo no mira a menos de 90° del rumbo de la cámara (el port lo toma hacia el rival: la cámara
                    // del jugador lo mira); un botón de cara solo -> 0xE1, y con él las direcciones cuentan
                    // mantenidas. Con poca vida, después de las pulsaciones que debe. En el agua, cualquiera -> 0xE6
                    let m = self.mando;
                    let dirs = if m.cara_p { m.dir_h } else { m.dir_p };
                    let cam = atan2(jugador[0] - self.pos[0], jugador[2] - self.pos[2]);
                    let frente = ang(self.yaw - cam).abs() < core::f32::consts::FRAC_PI_2;
                    let id = if dirs & MANDO_IZQ != 0 {
                        Some(if frente { 0xE2 } else { 0xE3 })
                    } else if dirs & MANDO_DER != 0 {
                        Some(if frente { 0xE3 } else { 0xE2 })
                    } else if dirs & MANDO_ARRIBA != 0 {
                        Some(if frente { 0xE5 } else { 0xE4 })
                    } else if dirs & MANDO_ABAJO != 0 {
                        Some(if frente { 0xE4 } else { 0xE5 })
                    } else if m.cara_p {
                        Some(0xE1)
                    } else {
                        None
                    };
                    if self.agua.hundido && id.is_some() {
                        self.recuperar_aire();
                    } else if let Some(id) = id {
                        // BtlAct_GetUpHandler fase 0: 0xE1 -> 0xE2, 0xE2 -> 0xE4, 0xE3 -> 0xE6 (en el aire + 1),
                        // 0xE4 / 0xE5 -> 0xFE (0xE5 da media vuelta)
                        let a = match id {
                            0xE1 => self.var(0xE2, 0xE3),
                            0xE2 => self.var(0xE4, 0xE5),
                            0xE3 => self.var(0xE6, 0xE7),
                            _ => 0xFE,
                        };
                        if id == 0xE5 {
                            self.yaw = ang(self.yaw + core::f32::consts::PI);
                        }
                        self.poner(RAccion::Levantarse, a, false);
                    }
                }
            }
            RAccion::Levantarse => {
                acel = kmh(50.0);
                if self.termino() {
                    self.poner(RAccion::Neutral, 0, true);
                }
            }
            RAccion::Arrastrado => {
                // BtlAct_DraggedDown fase 1: bucle; BtlMove_Step(6, 6, 7, 0, 100 km/h) y MoveVertical(2000 km/h hacia
                // abajo); con el atacante aún en 0xBE (o en su primera actualización), pegado a él: su posición (ya
                // movida en este paso) + 0.3 de su altura (1.8 en el port; sin el desplazamiento nodo 0 − nodo 0x10 del
                // modelo). Fase 2: suelo (flag 0xF) o pared (0x1F) -> 0xDE, 500 de daño (BtlMember_Damage(500, 0)) y
                // sacudida de las cámaras cercanas (5, 0.5 s). Sin los límites del escenario (0x16 / 0xB6 -> 0xE6)
                vertical = Some((-kmh(2000.0), 10000.0));
                // fase 2 con el contacto del cuadro anterior (la posición tras moverse y chocar con el escenario)
                if self.cont > 0 && (self.altura_sobre_suelo() <= 0.0 || self.cuerpo.contra_pared) {
                    self.dano_juego(500, false);
                    self.sacudir_cerca(1000.0, 5.0, 0.5);
                    self.vy = 0.0;
                    self.suelo(0xDE);
                } else {
                    if self.arrastrador_sigue || self.cont == 0 {
                        self.pos = [jugador[0], jugador[1] + 1.8 * 0.3, jugador[2]];
                    }
                    if self.tick {
                        self.cont += 1;
                    }
                }
            }
            RAccion::Agarrado => {
                // lanzamiento en picado sin sostener (arriba): 0x9A cae a 1500 km/h, 0x9B con la gravedad;
                // BtlMove_Step(9, 6, 3, 0, 100 km/h) frena la horizontal
                if self.anim == 0x9A {
                    vertical = Some((-kmh(1500.0), 10000.0));
                }
            }
            // Luchando: no llega aquí (el bucle principal llama a `luchar` en vez de `paso`)
            RAccion::Victima | RAccion::Luchando | RAccion::Capturado => {}
            RAccion::SinKi => {
                // 0xEA: 0xD4 en bucle, BtlMove_Step(6, 6, 7, 0, 100 km/h) (frena) y gravedad; sin el flag 0xBE, a 0xB
                if !self.sin_ki {
                    self.poner(RAccion::Neutral, 0, true);
                }
            }
        }
        if volaba && self.accion != RAccion::Volando {
            // lo que pide la fase 2 de 0xD5 entra en la misma actualización: ya frena como su acción nueva
            (obj_v, vertical) = (0.0, None);
            acel = if matches!(self.accion, RAccion::Suelo | RAccion::Cayendo) { kmh(50.0) / 3.0 } else { kmh(100.0) };
            frenar_vertical = self.vuelo;
        }
        if !volaba && !caia && self.accion == RAccion::Suelo {
            // y 0xDA..0xDD: BtlAct_DownHandler ya frena en la primera (t74/02: el empujado resbalaba 2 unidades de más)
            (obj_v, acel) = (0.0, kmh(50.0) / 3.0);
        }
        if !recuperaba && self.accion == RAccion::RecuperaAire {
            // 0xE6 frena ya en la actualización en que empieza (BtlMove_Step(6, 5, 7, 0, 50 km/h) y ApplyGravity)
            (obj_v, acel, vertical, frenar_vertical) = (0.0, kmh(50.0), None, true);
        }
        if salia && self.accion == RAccion::Neutral && self.guardia && !self.sin_ki && !self.ko() {
            // BtlAct_GetIdleFollowUp (btl_act_j.c:1251): BtlDecide_Main(0x80000), con la entrada 34 mantenida sale
            // directamente a la guardia, sin pasar por neutral (t14/04)
            self.poner(RAccion::Guardia, self.pose_guardia(), true);
            self.yaw_guardia = Some(hacia);
        }
        if self.anim_n != anim_n0 && self.f == 0.0 {
            // la animación nueva ya avanza en la actualización en que empieza
            self.f = self.paso_anim;
        }
        // BtlMove_DeflectAtStageLimit (btl_char_move.c:1516; fase 1 del retroceso 0xD4 y de sale volando 0xD5 / 0xD6 /
        // 0xDF, con actionFrame > 0 y el flag 0x14 que dejó BtlMove_ClampToStage): el rumbo pasa a la tangente del
        // círculo en el sentido en que se movía (signo del producto vectorial de la posición y el movimiento), así que
        // sigue deslizando por el borde. Es ya la actualización siguiente al tope: en la del tope la fase 2 de 0xD5
        // todavía ve el rumbo hacia fuera y pide 0xE8 / 0xE7 (t31/02: antes se giraba en el mismo tope, nunca chocaba
        // con el límite y acababa contra una roca)
        // La 0xD4 solo mientras corre su bucle (0xBE / 0xC1)
        if self.agua.hundido && !matches!(self.accion, RAccion::Neutral | RAccion::Luchando) {
            self.vuelo = true; // BtlActB_SetReactionFlags: hundido, el held flag 0xE en cada actualización
        }
        let desvia = match self.accion {
            RAccion::Volando => true,
            RAccion::Retroceso => matches!(self.anim, 0xBE | 0xC1),
            _ => false,
        };
        if self.tick && self.limite && desvia && self.t_acc > 0 {
            let r = crate::sqrt(self.pos[0] * self.pos[0] + self.pos[2] * self.pos[2]).max(0.001);
            let t = [self.pos[2] / r, -self.pos[0] / r];
            let s = if t[0] * self.mdir[0] + t[1] * self.mdir[1] >= 0.0 { 1.0 } else { -1.0 };
            self.mdir = [t[0] * s, t[1] * s];
        }
        if self.tick {
            self.v = acercar(self.v, obj_v, acel);
            if let Some((obj, a)) = vertical {
                self.vy = acercar(self.vy, obj, a);
            } else if frenar_vertical {
                self.vy = acercar(self.vy, 0.0, kmh(100.0));
            } else if (self.pos[1] - self.cuerpo.suelo) > 0.0 || self.vy > 0.0 || crate::colision::activa() {
                // (BtlMove_ApplyGravity, también en el suelo: ver `colision::Cuerpo::paso`)
                self.vy = (self.vy - kmh(50.0)).max(-kmh(3000.0));
            }
        }
        // BtlMove_Advance: pos += dir × speed, con el cabeceo del rumbo en las acciones que lo conservan (`cabeceo`), y
        // la velocidad de caída aparte. En las demás la dirección se aplana (modo 6) y la velocidad entera pasa a ser
        // horizontal: medido en el juego, estampado contra el suelo a 30° sigue a 9.10 por actualización, no a 9.1 ×
        // cos
        let cab = self.cabeceo();
        let vh = self.v * cos(cab);
        self.pos[0] += self.mdir[0] * vh * 0.5;
        self.pos[2] += self.mdir[1] * vh * 0.5;
        self.aplicar_impulso();
        self.pos[1] += (self.vy + self.v * sin(cab)) * 0.5;
        // con colisiones lo para la sonda de donde ha llegado (`colisionar`), no el suelo de donde estaba: cuesta abajo
        // ese dejaba al que cae sin tocar nunca el suelo (0xF; t15/09, tras chocar contra la pared en una cuesta)
        if !crate::colision::activa() {
            self.pos[1] = self.pos[1].max(self.cuerpo.suelo);
            if self.pos[1] <= self.cuerpo.suelo && self.vy < 0.0 {
                self.vy = 0.0;
            }
        }
        // BtlMove_ClampToStage (btl_char_move.c): el techo del escenario + media altura (+Y abajo), como el del jugador
        // (`Batalla::techo_lim`; sin colisiones, 12 m). Antes el rival no tenía techo: lanzado hacia arriba subía por
        // encima del que para al jugador, y el dash del jugador se quedaba siempre debajo de él
        let techo = crate::colision::limites().map(|(_, t)| t - self.altura * 0.5).unwrap_or(12.0);
        if self.pos[1] > techo {
            self.pos[1] = techo;
            // BtlMove_DeflectAtStageLimit (flag 0x15): tocando el techo deja de subir y sigue en horizontal
            if matches!(self.accion, RAccion::Retroceso | RAccion::Volando) {
                self.cabeceo_vuelo = self.cabeceo_vuelo.min(0.0);
            }
        }
        // el fondo (flag 0x16), que no para a los caídos
        let fondo = crate::colision::fondo().filter(|_| !self.ko()).map_or(f32::MIN, |y| y - self.altura * 0.5);
        self.en_fondo = self.pos[1] < fondo;
        if self.en_fondo {
            self.pos[1] = fondo;
            if matches!(self.accion, RAccion::Retroceso | RAccion::Volando) {
                self.cabeceo_vuelo = self.cabeceo_vuelo.max(0.0);
            }
        }
        // el cilindro del escenario, el mismo que el del jugador (`batalla::radio_limite`)
        let lim = crate::batalla::radio_limite(self.radio_esfera);
        let r = crate::sqrt(self.pos[0] * self.pos[0] + self.pos[2] * self.pos[2]);
        self.limite = r > lim;
        if r > lim {
            self.pos[0] *= lim / r;
            self.pos[2] *= lim / r;
        }
    }
}

/// Producto escalar.
fn escalar3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::batalla::Victima;

    /// BtlAct_BlowAwayHandler contra el suelo: saliendo volando hacia abajo, con ↓ mantenido (y el ki) se recupera
    /// (0x27, anim 0xFF, gasta el ki); sin mando, 500 de daño y 0xDD.
    /// Reacciones 0x1D / 0x1E de una técnica (BtlColl_StartRushCatch y BtlAct_SuperRushCaughtHandler): sin daño al
    /// tocar; en bucle hasta que el otro acaba, y entonces lo que quede de la cola y el aterrizaje.
    #[test]
    fn atrapado_hasta_que_acaba_el_otro() {
        let mut r = Rival::nuevo();
        let t = Tec { react: 0x1E, react_alt: 0xF, react_s800: 1, aterrizaje: 3, ..Default::default() };
        let v = r.salud;
        assert_eq!(r.impacto_tecnica(&t, 9000, 0, 0.0, 1, false), 0);
        assert_eq!((r.captura.take(), r.salud), (Some(true), v));
        r.empezar_captura(&t, 6000, 3, true);
        r.preparar_cola_rush(0);
        r.captor = true;
        for _ in 0..120 {
            r.paso([0.0; 3], None);
            assert_eq!(r.accion, RAccion::Capturado);
        }
        assert!(!r.golpeable() && r.golpeable_tecnica());
        r.captor = false;
        for _ in 0..2 {
            r.paso([0.0; 3], None);
        }
        assert_ne!(r.accion, RAccion::Capturado);
        assert!(r.salud < v);
    }

    #[test]
    fn recuperarse_al_llegar_al_suelo() {
        let prueba = |m: MandoVictima| {
            let mut r = Rival::nuevo();
            r.pos = [0.0, 0.0, 0.0];
            r.poner(RAccion::Volando, 0xC3, true);
            r.cont = 40;
            r.vol_t = 20;
            r.ki = 100000.0;
            r.v = 0.2;
            r.cabeceo_vuelo = -grados(30.0); // el registro del cargado hacia abajo (B = −30)
            r.v_vuelo = kmh(1000.0);
            r.mando = m;
            if !r.tick_siguiente() {
                r.tick = false;
            }
            let salud = r.salud;
            r.paso([0.0, 0.0, 5.0], None);
            (r.accion, r.anim, r.ki, salud - r.salud)
        };
        let (a, an, ki, d) = prueba(MandoVictima { dir_h: MANDO_ABAJO, ..Default::default() });
        assert_eq!((a, an, d), (RAccion::RecuperaSuelo, 0xFF, 0));
        assert_eq!(ki, 80000.0);
        let (a, _, _, d) = prueba(MandoVictima::default());
        assert_eq!(a, RAccion::Suelo);
        assert!(d > 0, "sin daño");
    }

    /// BtlMove_ClampToStage: lanzado hacia arriba no pasa del techo (sin colisiones, 12 m menos nada: el del jugador
    /// es el mismo), así que el dash del jugador puede alcanzarlo.
    #[test]
    fn el_techo_para_al_rival_lanzado() {
        let _g = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        let mut r = Rival::nuevo();
        r.pos = [0.0, 11.0, 0.0];
        r.poner(RAccion::Volando, 0xC3, true);
        r.cont = 60;
        for _ in 0..60 {
            r.vy = 0.5;
            r.paso([0.0, 0.0, 5.0], None);
            assert!(r.pos[1] <= 12.0 + 1e-4, "por encima del techo: {}", r.pos[1]);
        }
    }

    /// BtlMove_ClampToStage pone el flag 0x14 y BtlMove_DeflectAtStageLimit no gira el rumbo hasta la actualización
    /// siguiente (fase 1): lanzado contra el límite, la fase 2 de 0xD5 ve el rumbo hacia fuera y pide 0xE8 (t31/02).
    #[test]
    fn lanzado_contra_el_limite_rebota() {
        let lim = crate::batalla::radio_limite(crate::colision::RADIO_CUERPO);
        let mut r = Rival::nuevo();
        r.pos = [1.0, 3.0, lim - 1.2];
        r.poner(RAccion::Volando, 0xC3, true);
        r.cont = 40;
        r.vol_t = 5;
        r.t_acc = 5;
        r.mdir = [sin(0.15), cos(0.15)];
        r.v_vuelo = kmh(1000.0);
        r.v = kmh(1000.0);
        for _ in 0..12 {
            r.paso([0.0, 3.0, 0.0], None);
            if r.accion != RAccion::Volando {
                break;
            }
        }
        assert_eq!((r.accion, r.sub), (RAccion::Choque, 0xE8));
    }

    /// Saliendo volando contra el límite del escenario: libre, 0xE8 (anim 0xD1 en el aire, de espaldas al centro y a
    /// 700 km/h); con el rival encima y empujado, 0xE9 parado.
    #[test]
    fn chocar_contra_el_limite_y_el_rival() {
        let lim = crate::batalla::radio_limite(crate::colision::RADIO_CUERPO);
        let mut r = Rival::nuevo();
        r.pos = [0.0, 3.0, lim - 0.1];
        r.poner(RAccion::Volando, 0xC3, true);
        r.cont = 40;
        r.vol_t = 20;
        for _ in 0..4 {
            r.mdir = [0.0, 1.0];
            r.v = 0.5;
            r.vy = 0.0;
            r.paso([0.0, 3.0, 0.0], None);
            if r.accion != RAccion::Volando {
                break;
            }
        }
        // BtlAct_IsAirMotion: con los flags de las animaciones del juego, la 0xC3 (sale volando) no es del aire
        // (0xD0, de cara al centro); sin ellos, por la altura (0xD1, de espaldas al centro)
        let aire = r.anim_aire_de(0xC3);
        assert_eq!((r.accion, r.anim, r.sub), (RAccion::Choque, if aire { 0xD1 } else { 0xD0 }, 0xE8));
        assert!(r.v > 0.0 && r.mdir[1] * if aire { 1.0 } else { -1.0 } > 0.99, "{:?} {}", r.mdir, r.v);
        let mut r = Rival::nuevo();
        r.pos = [0.0, 3.0, 0.0];
        r.yaw = 0.0;
        r.poner(RAccion::Volando, 0xC3, true);
        r.cont = 40;
        r.vol_t = 20;
        for _ in 0..4 {
            r.mdir = [0.0, 1.0];
            r.v = 0.05;
            r.vy = 0.0;
            r.empujado = true;
            // el rival que lo para: delante en una animación del aire, detrás si no (BtlOpp_GetYawFromFacing)
            r.paso([0.0, 3.3, if aire { 0.8 } else { -0.8 }], None);
            if r.accion != RAccion::Volando {
                break;
            }
        }
        assert_eq!((r.accion, r.sub, r.v), (RAccion::Choque, 0xE9, 0.0));
    }

    /// Contra una pared saliendo volando: ↓ → 0x29 (anim 0x100, media vuelta); sin mando, 500 de daño y 0xE7.
    #[test]
    fn chocar_contra_la_pared() {
        let prueba = |m: MandoVictima| {
            let mut r = Rival::nuevo();
            r.pos = [0.0, 3.0, 0.0];
            r.poner(RAccion::Volando, 0xC3, true);
            r.cont = 40;
            r.vol_t = 20;
            r.ki = 100000.0;
            r.mando = m;
            for _ in 0..2 {
                r.v = 0.5;
                r.vy = 0.0;
                r.cuerpo.contra_pared = true;
                r.paso([0.0, 3.0, 5.0], None);
                if r.accion != RAccion::Volando {
                    break;
                }
            }
            (r.accion, r.anim, r.sub)
        };
        let (a, an, s) = prueba(MandoVictima { dir_h: MANDO_ABAJO, ..Default::default() });
        assert_eq!((a, an, s), (RAccion::RecuperaSuelo, 0x100, 0x29));
        let (a, an, _) = prueba(MandoVictima::default());
        let aire = Rival::nuevo().anim_aire_de(0xC3);
        assert_eq!((a, an), (RAccion::Pared, if aire { 0xC9 } else { 0xC8 }));
    }

    /// BtlAct_CheckRecoveryInput: tumbado de frente a la cámara (mirando al rival), ← pulsado -> 0xE2 (anim 0xE4), ↑ ->
    /// 0xE5 (anim 0xFE y media vuelta), un botón de cara solo -> 0xE1 (anim 0xE2); sin mando sigue tumbado.
    #[test]
    fn levantarse_rapido_con_el_mando() {
        let prueba = |m: MandoVictima| {
            let mut r = Rival::nuevo();
            r.pos = [0.0, 0.0, 0.0];
            r.yaw = 0.0; // mira hacia +Z, donde está el rival
            r.poner(RAccion::Tumbado, 0xD5, false);
            r.cont = 60;
            r.mando = m;
            // la actualización de 30 Hz (sin animaciones cargadas, Levantarse acabaría en el paso siguiente)
            if !r.tick_siguiente() {
                r.paso([0.0, 0.0, 5.0], None);
            }
            r.paso([0.0, 0.0, 5.0], None);
            (r.accion, r.anim, r.yaw)
        };
        let (a, an, _) = prueba(MandoVictima { dir_p: MANDO_IZQ, dir_h: MANDO_IZQ, ..Default::default() });
        assert_eq!((a, an), (RAccion::Levantarse, 0xE4));
        let (a, an, y) = prueba(MandoVictima { dir_p: MANDO_ARRIBA, dir_h: MANDO_ARRIBA, ..Default::default() });
        assert_eq!((a, an), (RAccion::Levantarse, 0xFE));
        assert!((y.abs() - core::f32::consts::PI).abs() < 1e-3, "media vuelta: {}", y);
        let (a, an, _) = prueba(MandoVictima { cara_p: true, ..Default::default() });
        assert_eq!((a, an), (RAccion::Levantarse, 0xE2));
        let (a, _, _) = prueba(MandoVictima::default());
        assert_eq!(a, RAccion::Tumbado);
    }

    /// Boca de dolor y ojos cerrados: tumbado, la boca solo con poca vida y los ojos solo sin vida; en neutral, los ojos
    /// con el bit 0x10000 de los flags del personaje (medido en PCSX2: 0xD2 / 0xD5 y neutral con menos de 10000).
    #[test]
    fn cara_por_estado() {
        let mut p = Params::por_defecto();
        assert!(p.poca_vida(9999, false) && !p.poca_vida(10000, false) && !p.poca_vida(9999, true));
        p.unk0 = 0x80;
        assert!(!p.poca_vida(1, false));
        let mut r = Rival::nuevo();
        r.poner(RAccion::Tumbado, 0xD5, false);
        assert_eq!((r.flag_dolor(false), r.flag_dolor(true), r.flag_ojos(true, &p)), (false, true, false));
        r.salud = 0;
        assert!(r.flag_ojos(true, &p));
        let mut r = Rival::nuevo();
        r.poner(RAccion::Neutral, 0, true);
        assert_eq!((r.flag_dolor(false), r.flag_dolor(true), r.flag_ojos(true, &p)), (false, true, false));
        p.flags |= 0x10000;
        assert_eq!((r.flag_ojos(true, &p), r.flag_ojos(false, &p)), (true, false));
        r.poner(RAccion::Levantarse, 0xFE, false);
        assert!(!r.flag_dolor(true) && !r.flag_ojos(true, &p));
    }

    /// En el último paso la víctima acaba con su animación y no vuelve a la secuencia aunque el atacante siga (t47/03).
    #[test]
    fn la_victima_acaba_con_su_animacion() {
        for libre in [false, true] {
            let mut r = Rival::nuevo();
            r.accion = RAccion::Victima;
            (r.anim, r.largo) = (0x165, 40.0);
            let mut fuera = None;
            for k in 0..60 {
                let v = Victima { anim: 0x165, f: k as f32, origen: [0.0; 3], yaw: 0.0, tabla: false, libre };
                r.paso([0.0; 3], Some(&v));
                r.largo = if r.accion == RAccion::Victima { 40.0 } else { 1000.0 };
                if r.accion != RAccion::Victima {
                    fuera.get_or_insert(k);
                } else {
                    assert!(fuera.is_none(), "vuelve en {k}");
                }
            }
            assert_eq!(fuera.is_some(), libre);
            assert!(!libre || (40..=42).contains(&fuera.unwrap()), "{fuera:?}");
        }
    }

    /// Quejas sin evento de impacto: el suelo (0xDC tipo 0, 0xDD tipo 1, 0xDA y 0xDB ninguna), los rebotes (tipo 0) y la
    /// técnica por su sonido de golpe; sin vida, ninguna.
    #[test]
    fn quejas_de_los_golpes() {
        let voces = |f: &dyn Fn(&mut Rival)| {
            let mut r = Rival::nuevo();
            f(&mut r);
            r.voces
        };
        for (id, v) in [(0xDA, 0), (0xDB, 0), (0xDC, 1), (0xDD, 2)] {
            assert_eq!(voces(&|r| r.suelo(id)), v, "{:X}", id);
        }
        assert_eq!(voces(&|r| r.rebotar(0xE8, true)), 1);
        assert_eq!(voces(&|r| { r.salud = 0; r.suelo(0xDD) }), 0);
        for (s, v) in [(0, 1), (1, 1), (2, 2), (3, 8), (4, 8), (5, 0)] {
            let t = super::super::batalla::Tec { sonido_golpe: [s, 0], react: 4, ..Default::default() };
            assert_eq!(voces(&|r| { r.impacto_tecnica(&t, 100, 0, 0.0, 1, false); }), v, "sonido {}", s);
        }
        assert_eq!([4, 5, 15, 18, 12, 49].map(voz_reaccion), [0, 1, 2, 3, 4, 0]);
    }

    fn cerca(a: [f32; 3], b: [f32; 3]) -> bool {
        (0..3).all(|k| (a[k] - b[k]).abs() < 1e-4)
    }

    /// La víctima de la secuencia de un rush en `origen` / `yaw` con la raíz `raiz` (coordenadas del juego) en un paso.
    fn colocar(r: &mut Rival, jugador: [f32; 3], v: &Victima, raiz: [f32; 3], radio: f32) {
        r.paso(jugador, Some(v));
        r.mover_raiz(Some((v.anim, Some(raiz))), jugador, radio);
    }

    /// BtlChar_PlaceRelative pone a los dos en la misma colocación (BtlStage_GetPlace + rec): la víctima sale de ese
    /// origen con su raíz girada por el rumbo común, no mira al jugador.
    #[test]
    fn victima_comparte_origen_y_rumbo() {
        let mut r = Rival::nuevo();
        let v = Victima { anim: 0x143, f: 0.0, origen: [2.0, 0.0, 3.0], yaw: core::f32::consts::FRAC_PI_2, tabla: false, libre: false };
        colocar(&mut r, [9.0, 0.0, 9.0], &v, [10.0, 0.0, 0.0], 100.0);
        assert!(cerca(r.pos, [2.0, 0.0, 2.0]), "{:?}", r.pos);
        assert_eq!(r.yaw, core::f32::consts::FRAC_PI_2);
        assert_eq!(r.accion, RAccion::Victima);
    }

    /// Las animaciones con el flag 0x40 separan a la pareja con su raíz: ni la separación de 0.9 del port ni el radio
    /// del escenario durante la secuencia.
    #[test]
    fn victima_sin_separacion_minima() {
        let mut r = Rival::nuevo();
        let v = Victima { anim: 0x143, f: 0.0, origen: [0.0; 3], yaw: 0.0, tabla: false, libre: false };
        colocar(&mut r, [0.0; 3], &v, [2.0, 0.0, 0.0], 0.1);
        assert!(cerca(r.pos, [0.2, 0.0, 0.0]), "{:?}", r.pos);
    }

    /// El tirón del agarre (0x97): nada hasta que el otro lanza, y luego 2/9, 3/9... de lo que falta en cada actualización, con la
    /// mezcla de la pose que le corresponde (PCSX2: los 0.3 s del fundido).
    #[test]
    fn el_agarrado_llega_a_las_manos_con_el_fundido() {
        let mut r = Rival::nuevo();
        r.accion = RAccion::Agarrado;
        r.sostenido = true;
        r.pos = [0.0; 3];
        r.yaw = 0.0;
        r.yaw_jugador = 0.0;
        r.tick = false;
        r.sujetar([9.0, 0.0, 0.0], [0.0; 3], false);
        assert_eq!(r.pos[0], 0.0, "antes del lanzamiento");
        let (mut x, mut z) = (0.0, 0.0);
        for n in 1..=8 {
            r.tick = true;
            r.sujetar([9.0, 0.0, 0.0], [0.0; 3], true);
            r.tick = false;
            let b = r.mezcla_sujecion();
            let k = (n + 1) as f32 / 9.0;
            assert!((b.unwrap_or(0.0) - (1.0 - k)).abs() < 1e-5, "{n}: {b:?}");
            r.sujetar([9.0, 0.0, 0.0], [0.0; 3], true);
            if n < 8 {
                z += kmh(100.0) * n as f32; // avanza hacia donde mira el que lanza...
            }
            x += (9.0 - x) * k;
            z -= z * k; // ... y las manos tiran de él
            assert!((r.pos[2] - z).abs() < 1e-4, "{n}: z {} {z}", r.pos[2]);
            assert!((r.pos[0] - x).abs() < 1e-4, "{n}: {} {x}", r.pos[0]);
        }
        assert_eq!(r.mezcla_sujecion(), None);
    }

    /// La raíz no baja a la víctima de su suelo.
    #[test]
    fn victima_respeta_su_suelo() {
        let mut r = Rival::nuevo();
        r.cuerpo.suelo = 1.0;
        let v = Victima { anim: 0x143, f: 0.0, origen: [0.0; 3], yaw: 0.0, tabla: false, libre: false };
        colocar(&mut r, [0.0; 3], &v, [0.0, 5.0, 0.0], 100.0);
        assert_eq!(r.pos[1], 1.0);
    }

    /// Al acabar la secuencia la víctima sigue donde la dejó la raíz (no vuelve a donde conectó el rush). Fuera del
    /// radio del escenario (`batalla::radio_limite`), su primer paso normal lo trae al borde, como siempre.
    #[test]
    fn sale_donde_la_dejo_la_raiz() {
        let mut r = Rival::nuevo();
        let v = Victima { anim: 0x143, f: 0.0, origen: [0.0; 3], yaw: 0.0, tabla: false, libre: false };
        colocar(&mut r, [0.0; 3], &v, [0.0, 0.0, -100.0], 100.0);
        let fin = r.pos;
        assert!(cerca(fin, [0.0, 0.0, 10.0]), "{:?}", fin);
        r.paso([0.0; 3], None);
        assert_ne!(r.accion, RAccion::Victima);
        let d = ((r.pos[0] - fin[0]).powi(2) + (r.pos[2] - fin[2]).powi(2)).sqrt();
        assert!(d < 0.5, "{:?} -> {:?}", fin, r.pos);
    }

    /// BtlMove_ClampToStage: el rival tiene el mismo cilindro que el jugador (radio del escenario − 10 m − su radio;
    /// sin colisiones, `batalla::RADIO_ESCENARIO`), no un círculo propio más pequeño.
    #[test]
    fn rival_con_el_limite_del_escenario() {
        let mut r = Rival::nuevo();
        r.pos = [0.0, 0.0, 40.0];
        r.paso([0.0; 3], None);
        assert!((r.pos[2] - 40.0).abs() < 0.5, "{:?}", r.pos);
        r.pos = [0.0, 0.0, 80.0];
        r.paso([0.0; 3], None);
        assert!((r.pos[2] - crate::batalla::radio_limite(r.radio_esfera)).abs() < 0.5, "{:?}", r.pos);
    }

    /// BtlChars_UpdateHold: la víctima (flag 0x97) se mueve para que su nodo de sujeción caiga en el punto del que la
    /// sujeta (nodo 0x34 del atacante); el resultado no depende de dónde estaba. Fuera de la secuencia no se mueve.
    #[test]
    fn sujetar_lleva_el_nodo_de_la_victima_al_del_atacante() {
        let mut r = Rival::nuevo();
        r.accion = RAccion::Victima;
        r.yaw = core::f32::consts::FRAC_PI_2;
        r.pos = [1.0, 0.0, 2.0];
        // local (x, y, z) girado 90°: (z, y, -x)
        r.sujetar([3.0, 4.0, 5.0], [0.0, 1.0, 0.5], true);
        let e = [2.5, 3.0, 5.0];
        assert!((0..3).all(|i| (r.pos[i] - e[i]).abs() < 1e-5), "{:?}", r.pos);
        r.sujetar([3.0, 4.0, 5.0], [0.0, 1.0, 0.5], true);
        assert!((0..3).all(|i| (r.pos[i] - e[i]).abs() < 1e-5), "{:?}", r.pos);
        let mut q = Rival::nuevo();
        q.pos = [1.0, 0.0, 2.0];
        q.sujetar([3.0, 4.0, 5.0], [0.0, 1.0, 0.5], true);
        assert_eq!(q.pos, [1.0, 0.0, 2.0]);
    }

    /// Víctima de una secuencia: `mover_raiz` pone la altura de la raíz en `pos` y el dibujo conserva la traslación
    /// vertical del nodo 0, así que el modelo se dibuja desde `pos_dibujo` (sin esa altura), como el atacante.
    #[test]
    fn victima_se_dibuja_sin_la_altura_de_la_raiz_dos_veces() {
        let mut r = Rival::nuevo();
        r.accion = RAccion::Victima;
        r.anim = 0x143;
        r.yaw = 0.0;
        r.vic_origen = [1.0, 0.0, 2.0];
        // raíz del juego y = -100 (arriba) = +10 m en el port
        r.mover_raiz(Some((0x143, Some([0.0, -100.0, 0.0]))), [0.0; 3], 55.0);
        assert!((r.pos[1] - 10.0).abs() < 1e-4, "{:?}", r.pos);
        assert_eq!(r.pos_dibujo(), [1.0, 0.0, 2.0]);
        // fuera de la secuencia, el dibujo es la posición
        let mut q = Rival::nuevo();
        q.pos = [3.0, 4.0, 5.0];
        assert_eq!(q.pos_dibujo(), [3.0, 4.0, 5.0]);
    }

    /// BtlColl_HitByStrike: las paralizantes duran lo que la habilidad; BtlHit_CheckGrab (id 1) no quita vida, quita el
    /// objetivo y no vale por la espalda.
    #[test]
    fn golpe_y_susto_de_una_habilidad() {
        let h = crate::batalla::Hab { react: 25, dano: 500, tiempo: 3.0, ..Default::default() };
        let mut r = Rival::nuevo();
        r.yaw = PI; // de cara a un golpe que viene hacia +z
        let vida = r.salud;
        assert_eq!(r.impacto_habilidad(&h, 0.0), 500);
        assert_eq!((r.salud, r.accion, r.paralisis), (vida - 500, RAccion::Paralizado, 90));
        let mut q = Rival::nuevo();
        (q.yaw, q.fijado) = (0.0, true);
        assert!(!q.asustar(0.0) && q.fijado);
        q.yaw = PI;
        assert!(q.asustar(0.0) && !q.fijado && q.salud == vida);
    }
}
