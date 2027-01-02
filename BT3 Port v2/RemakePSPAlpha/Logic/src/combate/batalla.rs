//! Test de batalla con oponente pasivo: control del personaje jugable según el juego original
//! (src/battle/btl_act_a.c, btl_act_c.c, btl_act_d.c, btl_act_e.c, btl_act_h.c, btl_char_move.c, btl_char_action.c,
//! btl_char_status_anim.c, btl_tech_b.c; include/battle/btl_act_i.h, btl_char_ctl.h, btl_input.h; ver
//! Docs/logica_jugador/LOGICA_JUGADOR.md y Docs/port/CONTROL_BATALLA.md). Es una versión reducida de la máquina de
//! acciones: las acciones, animaciones, capas laterales, velocidades, aceleraciones, giros y ventanas de entrada son
//! las del juego; no hay daño, reacciones del rival ni IA (el rival es un muñeco quieto).
//!
//! Tiempo: el juego actualiza a 30 Hz (Battle_Main: Gfx_EndFrame(2)) y el port a 60. Lo que el juego hace "por
//! actualización" se reparte así: la posición avanza la mitad de la velocidad cada cuadro; la velocidad, la gravedad y
//! los contadores del juego cambian cada dos cuadros (`tick`), con lo que en los cuadros pares la trayectoria es
//! exactamente la del juego; los giros del modelo se reparten con `por_cuadro` (como camara_juego.rs); los umbrales en
//! actualizaciones (pulsación < 7, mantener 6, contador de 7...) se doblan en cuadros.

use core::ffi::c_void;
use psp::sys::{self, IoOpenFlags};

#[path = "relevo.rs"]
pub mod relevo;
pub use relevo::{FaseRelevo, Relevo};
#[path = "formas.rs"]
pub mod formas;
pub use formas::{cambios_de, Cambio, Cambios, EnCambio, Socio};

use crate::camara_juego::{CamaraJuego, CorteDef, Entorno, leer_cortes};
use crate::estadisticas::Escalas;
use crate::objetos::Objetos;
use crate::puestas::{self, Libra, Puestas};

/// 10 km/h (unidad de las tablas del juego) -> unidades del mundo por actualización de 30 Hz:
/// km/h * 1000 / 3600 / 30 (BTL_KMH, metros del juego por actualización) * 0.1 (escala del port).
const K30: f32 = 10.0 * 1000.0 / 3600.0 / 30.0 * 0.1;
/// Lo mismo por cuadro de 60 Hz (disparos).
const K_VEL: f32 = K30 * 0.5;
/// Fotogramas de animación por cuadro de 60 Hz: el juego avanza 2 por actualización de 30 Hz (BtlMove_ResetAnimStep
/// pone el paso a 2 antes de cada acción; BtlAnim_Advance suma el paso), es decir 1 por cuadro de 60 Hz.
const RITMO: f32 = 1.0;
/// Distancia (mundo) dentro de la cual andar cerca reduce la velocidad (BtlAct_ScaleSpeedByApproach: 30 del juego).
const CERCA: f32 = 3.0;
/// Altura del muñeco rival (mundo): la de BtlOpp_GetHeight en BtlChar_GetSpacing.
const ALTURA_RIVAL: f32 = 1.8;
/// Veces más deprisa que en el juego que van las animaciones de las transformaciones en el sitio (0xEC, 0xED y 0xF0). En el juego, 39
/// actualizaciones de arranque, 32 esperando al disco y 51 de cierre: 4,1 s. Petición del usuario del 29-12-2026: mucho más cortas.
const RITMO_FORMA: f32 = 1.5;
/// Alcance aproximado de un golpe contra el muñeco (mundo): sustituye al volumen de golpe del evento 1 de la
/// animación, que el port aún no prueba contra el rival (aproximación).
const ALCANCE: f32 = 1.4;
pub const RADIO_ESCENARIO: f32 = 55.0; // llanura de 120 m de lado

/// Lo que se movió un luchador en su última actualización, por paso de 60 Hz (la mitad). Como pose +0x40 con el flag
/// 0x24 (los teletransportes lo levantan, BtlChar_EndFrame), un salto de más de 6 m no es velocidad.
pub fn por_paso(pos: [f32; 3], antes: [f32; 3]) -> [f32; 3] {
    let d = [pos[0] - antes[0], pos[1] - antes[1], pos[2] - antes[2]];
    if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] > 36.0 { [0.0; 3] } else { d.map(|x| x * 0.5) }
}

/// Radio del cilindro donde se quedan los luchadores (BtlMove_ClampToStage, btl_char_move.c:1171):
/// BtlStage_GetInnerRadius (radio del escenario − 100 del juego = − 10 m, stg_a.c:269) − radio del luchador. Sin
/// colisiones cargadas, `RADIO_ESCENARIO`.
pub fn radio_limite(radio: f32) -> f32 {
    crate::colision::limites().map(|(r, _)| r - 10.0 - radio).unwrap_or(RADIO_ESCENARIO)
}

/// Radio (m) de la esfera del cuerpo contra el escenario (BtlObjBody_Init, bobj_a.c:1155): el +0x08 del bloque de
/// parámetros del objeto o, si no es positivo, dos veces la medida +0x24 de la cabecera del modelo. Va de 0.47 (Gohan
/// niño) a 0.61 (Goku); sin datos, las 4.1 unidades del juego.
pub fn radio_esfera(param: f32, cabecera_24: f32) -> f32 {
    if param > 0.0 {
        param * 0.1
    } else if cabecera_24 > 0.0 {
        cabecera_24 * 0.2
    } else {
        crate::colision::RADIO_CUERPO
    }
}
pub const KI_MAX: f32 = 100000.0;
/// Prueba: sin el corte de cámara del lanzamiento (para ver la pareja desde lejos).
const SIN_CORTE_AGARRE: bool = false;
const PI: f32 = core::f32::consts::PI;

/// km/h -> mundo por actualización de 30 Hz (BTL_KMH × 0.1).
fn kmh(v: f32) -> f32 {
    v * 1000.0 / 3600.0 / 30.0 * 0.1
}
/// Grados -> radianes (BTL_DEG).
fn grados(g: f32) -> f32 {
    g * PI / 180.0
}
/// Paso proporcional por actualización de 30 Hz -> por cuadro de 60 Hz (el mismo resultado tras dos cuadros).
fn por_cuadro(f: f32) -> f32 {
    1.0 - crate::sqrt((1.0 - f).max(0.0))
}
/// BtlUtil_ApproachF: acerca `cur` a `obj` como mucho `paso`, sin pasarse.
fn acercar(cur: f32, obj: f32, paso: f32) -> f32 {
    let paso = abs(paso);
    if cur + paso < obj {
        cur + paso
    } else if cur - paso > obj {
        cur - paso
    } else {
        obj
    }
}

/// Una técnica de las ranuras 2..4 (BtlSuperData, miembro 0x17; ver Docs/habilidades/LANZAMIENTO_HABILIDADES.md).
#[derive(Clone, Copy, Default)]
pub struct Tec {
    pub id: i16,
    /// BtlSuper_GetType: 0/7 rayo, 9 rayo con teletransporte, 1 rayo en 2 fases, 2 cargable, 3 repetidos,
    /// 4/5/6/10 rush, 8 agarre.
    pub tipo: i8,
    pub ki: f32,
    pub dano: i32,
    /// Velocidad del disparo (10 km/h), persecución (°/s), vida del disparo (s), enfriamiento (s), velocidad del rush.
    pub vel: f32,
    pub giro: f32,
    pub tiempo: f32,
    pub enfr: f32,
    pub vel_rush: f32,
    /// Pasos de la secuencia de golpes de un rush (BtlSuperData +0x159, BtlSuper_GetStepCount: < 1 cuenta como 1).
    pub pasos: i32,
    /// Paso en que se recarga el modelo de la víctima con la ropa rota (+0x168, BtlSuper_GetLastStep; < 0: el último).
    pub paso_ropa: i32,
    /// BtlSuper_GetFlagsA (+0x00).
    pub flags_a: u32,
    /// BtlSuper_GetFlags (+0x0C): el bit 1 hace que un rush no se pueda parar con la guardia (BtlHit_CheckRush).
    pub flags: u32,
    /// Reacción del rival al golpe de la técnica (+0x141, BtlSuper_GetReact; BtlColl_HitByRush: 0 -> 0xF, 1 = nada,
    /// 2 = sin reacción) y la del golpe con el flag 0x10 (+0x144, BtlSuper_GetReactAlt: si no es positiva, la normal).
    /// En los datos de Goku los golpes de un rayo llevan 3 (tambaleo) y el golpe con el flag 0x10, 15 (empujado). Las
    /// variantes contra un defensor con el flag de animación 0x800 (cayendo o en el suelo) son +0x147
    /// (BtlSuper_GetReactS800, sin reserva) y +0x14A (BtlSuper_GetReactAltS800: si no es positiva, +0x147).
    pub react: i8,
    pub react_alt: i8,
    pub react_s800: i8,
    pub react_alt_s800: i8,
    /// +0x153 sonido de golpe (BtlSuper_GetHitSound), normal y con el flag 0x10: elige la queja (BtlColl_PlayHitSound).
    pub sonido_golpe: [i8; 2],
    /// +0x16C empuje del golpe con el flag 0x10 (10 km/h, BtlSuper_GetPush).
    pub empuje: f32,
    /// +0x14D (BtlSuper_GetUnk14D -> thr.unk14): cómo acaba la víctima de la secuencia de un rush
    /// (BtlAct_GetLandingAction: 0 -> 0xD8, 1 -> 0xD9, 2 -> 0xCF, 3 -> 0xD0, 4 -> 0xD5, 6 -> 0xD4, 7 -> 0xDB, si no
    /// 0xCF). En los datos: 2 en un Meteor Smash, 4 en los otros dos.
    pub aterrizaje: i8,
    /// Con el bit 0x400000 de los flags, hacia dónde sale la víctima al acabar la secuencia (thr.unk60 / unk64):
    /// +0x1E4 el desvío del rumbo y +0x1F0 lo que sube, en grados (BtlSuper_GetThrowAngleA / B).
    pub salida: [f32; 2],
    /// Contra la guardia (BtlColl_GuardRush): +0x150 0 / 1 -> flag 0x66 (retroceso) / 0x67 (rotura), +0x190 daño a la
    /// guardia (total de todos los golpes).
    pub guardia: i8,
    pub dano_guardia: i32,
    /// BtlSuper_GetHitCount: +0x93 disparos (al menos 1) × +0x96 hitsB (al menos 1) × (+0x9C hitsC + 1); un producto
    /// de 0 o menos cuenta como 1. El daño (+0x184) y el daño a la guardia (+0x190) son el total de todos los golpes.
    /// Datos: rayos de 5 a 8 golpes, 10 disparos en la ranura 3 de c14 / c16, 1 en los rush y las ultimates de tipo 7.
    /// El port dispara la técnica como un proyectil y le aplica todos los golpes al alcanzar.
    pub golpes: i32,
    /// Disparos (+0x93, BtlSuper_GetShots, al menos 1): los que puede tirar la de tipo 3 mientras le quede vida.
    pub disparos: i32,
    /// Daño a quien la usa (+0x1A8, BtlSuper_GetRecoilDamage): cada disparo del tipo 3 y el golpe del tipo 8.
    pub retroceso: i32,
    /// BtlSuper_GetDrain (+0x1B4): la vida que un rush le va quitando al rival y se queda el que lo hace.
    pub drenaje: i32,
    /// Técnicas cargables (tipo 2, acciones 0x10F..0x111): tiempo máximo de carga en segundos (+0x1CC,
    /// BtlSuper_GetChargeLimitFrames × 30) y multiplicador del daño con la carga llena (+0x1D8,
    /// BtlSuper_GetChargeScale).
    /// Datos de los seis personajes: 2 s y 1.5 en todas las ranuras; cargables, la ranura 2 de c0 y c2.
    pub carga_limite: f32,
    pub carga_escala: f32,
    /// Rayo de varios golpes (EftDet_HitFighterMulti): EftHitDef.maxHits (+0x0A = super +0x9C, EftShot_BuildParam) y
    /// el intervalo en actualizaciones de 30 Hz entre dos golpes en contacto (EftHitDef +0x0B = super +0x9F). Con
    /// maxHits > 0 golpea maxHits + 1 veces; 0 es un solo golpe. Datos: 3 / 3, 5 / 3, 5 / 10, 5 / 4, 7 / 3...
    pub max_golpes: i8,
    pub intervalo: i8,
    /// Partner de la secuencia del rush (BtlSuper_GetThrowChara, btl_tech_b.c:1282): +0x208 throwChara (None si < 0),
    /// +0x20E throwCharaAlt, +0x220 paso que espera su carga (BtlSuper_GetUnk220 -> thr.unk18). El objeto: id >= 0x100
    /// archivo 0xC1C + id, si no el personaje id (graficos/partner.rs).
    pub partner: Option<(i16, i16, i8)>,
    /// +0x1E (BtlSuper_GetUnk1E): nivel de la técnica; entre 20 es la fuerza con la que empieza el choque de rayos.
    pub nivel: i16,
    /// +0x13B (BtlSuper_GetHitDirKind): 1 = la técnica que aguanta el choque de rayos con la anim 0x16C.
    pub kind: i8,
    /// +0x48 (EftHitDef.scale, EftHit_GetScale): parte del radio del disparo que choca con el escenario (0.05).
    pub esc_escenario: f32,
    /// +0x22C / +0x238 (s → actualizaciones): cuándo empieza y acaba el corte 9 de la 0x12A (< 0 = sin él).
    pub corte_cierre: [i32; 2],
    /// BtlSuper_GetPromptRowIndex (+0x229): fila de `AVISOS_TEC`.
    pub aviso: u8,
    /// flagsA 0x800 (+0x00): apunta al rival durante todo el disparo. En los datos, ocho técnicas.
    pub sigue: bool,
}

impl Originales {
    const VACIOS: Originales = Originales { vel: [0.0; 20], atk: [[0; 4]; ATK_N], kb: [[0; 2]; KB_TIPOS],
        ki_carga: [0.0; 2], ritmos: [0; 3], mp: [0.0; 2], kb_mas: [(0.0, 0.0, 0, 0); KB_TIPOS], vida_max: 0, ki_inicial: 0.0,
        ki_regen_lim: 0, ki_67: 0, relevo_s: 0.0, kb_limite: 0, carga_a: 0.0, ki_mov: [0; 4], barras: [0; 2], tec_ki: [0.0; 3],
        flags: 0, tr_destino: [0; 4], fu_destino: [0; 3], tipo_busqueda: 0 };
}

impl Params {
    /// Guarda lo leído para poder escalarlo después. Al final de la lectura.
    fn con_originales(mut self) -> Self {
        self.originales = Originales {
            vel: self.vel,
            atk: core::array::from_fn(|i| [self.atk[i].dano, self.atk[i].dano_guardia, self.atk[i].guardia_ki, self.atk[i].ki_gana]),
            kb: core::array::from_fn(|i| [self.kb_tipos[i].dano, self.kb_tipos[i].golpe.dano_guardia]),
            ki_carga: [self.ki_carga, self.ki_carga_agua],
            ritmos: [self.ki_regen, self.ki_recup, self.blast_seg],
            mp: [self.mp_carga, self.mp_tiempo],
            kb_mas: core::array::from_fn(|i| {
                let t = &self.kb_tipos[i];
                (t.ki, t.vel, t.golpe.react, t.golpe.react_s800)
            }),
            vida_max: self.vida_max,
            ki_inicial: self.ki_inicial,
            ki_regen_lim: self.ki_regen_lim,
            ki_67: self.ki_67,
            relevo_s: self.relevo_s,
            kb_limite: self.kb_limite,
            carga_a: self.carga_a,
            ki_mov: self.ki_mov,
            barras: [self.hab[0].barras, self.hab[1].barras],
            tec_ki: [self.tec[0].ki, self.tec[1].ki, self.tec[2].ki],
            flags: self.flags,
            tr_destino: self.tr_destino,
            fu_destino: self.fu_destino,
            tipo_busqueda: self.tipo_busqueda,
        };
        self
    }

    /// Los objetos Z del luchador (combate/objetos.rs). Al leer sus parámetros, antes de usar la vida o el ki con los que empieza.
    pub fn equipar(&mut self, o: Objetos) {
        if o != self.objetos {
            self.objetos = o;
            self.recalcular();
        }
    }

    /// Los parámetros con los niveles de las estadísticas del luchador (`Estadisticas::escalas`):
    /// BtlMoveParam_GetSpeed (menos las velocidades 15 y 19, y con su tope de 4000 km/h), BtlAtk_GetDamage,
    /// GetGuardDamage y GetGuardKiCost, BtlKiBlast_GetDamage y GetGuardDamage, y los ritmos de BtlParam_Get*
    /// (btl_tech_a.c:1600). La velocidad de lanzamiento (BtlAtk_GetLaunchSpeed) la escala `lanz`.
    /// Solo trabaja cuando cambian.
    pub fn escalar(&mut self, e: Escalas) {
        if e == self.escalas {
            return;
        }
        self.escalas = e;
        self.recalcular();
    }

    fn recalcular(&mut self) {
        let (e, h) = (self.escalas, self.objetos);
        let o = self.originales;
        self.vida_max = h.vida_max(o.vida_max);
        self.ki_inicial = h.ki_inicial(o.ki_inicial);
        for (n, v) in self.vel.iter_mut().enumerate() {
            *v = if n == 15 || n == 19 { o.vel[n] } else { (o.vel[n] * e.velocidad).min(400.0) };
        }
        let por = |v: u16, k: f32| (v as f32 * k) as u16;
        for (i, (r, a)) in self.atk.iter_mut().zip(&o.atk).enumerate() {
            r.dano = h.golpe(i, por(a[0], e.golpe) as i32).min(0xFFFF) as u16;
            r.dano_guardia = h.golpe(i, por(a[1], e.golpe) as i32).min(0xFFFF) as u16;
            r.guardia_ki = h.ki_de_parar(por(a[2], e.guardia_ki) as i32).min(0xFFFF) as u16;
            r.ki_gana = h.ki_por_golpe(a[3] as i32).min(0xFFFF) as u16;
        }
        for (i, (t, a)) in self.kb_tipos.iter_mut().zip(&o.kb).enumerate() {
            t.dano = h.kb_dano((a[0] as f32 * e.ki_blast) as i32);
            t.golpe.dano_guardia = h.kb_dano((a[1] as f32 * e.ki_blast) as i32);
            let (ki, vel, r1, r2) = o.kb_mas[i];
            t.ki = h.kb_ki(ki as i32) as f32;
            t.vel = h.kb_velocidad(i, vel);
            (t.golpe.react, t.golpe.react_s800) = h.kb_reacciones(i, t.tipo).unwrap_or((r1, r2));
        }
        self.ki_blast = self.kb_tipos[0].ki;
        self.kb_golpe.dano_guardia = self.kb_tipos[0].golpe.dano_guardia;
        self.kb_limite = h.kb_limite(o.kb_limite);
        // BtlParam_GetRateA / B: por actualización, al menos 200
        [self.ki_carga, self.ki_carga_agua] = o.ki_carga.map(|k| (h.ki_carga(k as i32 / 30 + e.ki_carga).max(200) * 30) as f32);
        self.ki_regen = (o.ritmos[0] + e.ki_regen * 30).max(0);
        self.ki_regen_lim = h.ki_regen_lim(o.ki_regen_lim);
        self.ki_recup = h.ki_recup(o.ritmos[1] / 30 + e.ki_recup).max(10) * 30;
        self.blast_seg = h.blast(o.ritmos[2] / 30 + e.blast).max(20) * 30;
        self.ki_67 = if h.tiene(0x28) { o.ki_67 / 2 } else { o.ki_67 };
        self.relevo_s = h.relevo_s(o.relevo_s);
        self.carga_a = if h.tiene(0x4A) { o.carga_a * 1.2 } else { o.carga_a };
        self.ki_mov = core::array::from_fn(|n| if h == Objetos::NADA { o.ki_mov[n] } else { h.ki_de_moverse(n, o.ki_mov[n] / 30) * 30 });
        for i in 0..2 {
            self.hab[i].barras = if h.tiene(0x15) { (o.barras[i] - 1).max(1) } else { o.barras[i] };
        }
        for i in 0..3 {
            self.tec[i].ki = if h.tiene(0x2B) { (o.tec_ki[i] as i32 / 2) as f32 } else { o.tec_ki[i] };
        }
        // BtlParam_CanFly: con la 0x36 vuela cualquiera
        self.flags = if h.tiene(0x36) { o.flags & !0x1000 } else { o.flags };
        // BtlAct_CanTransform y CanFuse: con la 0x5E, a ninguna forma
        self.tr_destino = if h.tiene(0x5E) { [0xFF; 4] } else { o.tr_destino };
        self.fu_destino = if h.tiene(0x5E) { [0xFF; 3] } else { o.fu_destino };
        self.mp_carga = o.mp[0] / e.mp_carga;
        self.mp_tiempo = o.mp[1] + e.mp_tiempo;
    }

    /// BtlChar_PostScene (btl_char_mgr.c:1222): gauge.lowHealthIdle, menos de 10000 de vida sin el bit 0x80 de +0x00 ni
    /// el modo potenciado (flag 6). Sin los contadores +0xE14 / +0xE18 de las habilidades, que el port no lleva.
    pub fn poca_vida(&self, salud: i32, potenciado: bool) -> bool {
        salud < 10000 && self.unk0 & 0x80 == 0 && !potenciado
    }

    /// Lo que hace al golpear el ki blast del tipo `k` (0..11, BtlKiBlast_GetCurrentKind).
    /// Ki que da absorber un ki blast de tipo `k` de estos parámetros (BtlKiBlast_GetKiCostOfHit × 3); None: los de
    /// tipo 2 y 3 no se absorben.
    pub fn ki_absorbido(&self, k: u8) -> Option<f32> {
        let t = &self.kb_tipos[(k as usize).min(KB_TIPOS - 1)];
        (!matches!(t.tipo, 2 | 3)).then_some(t.ki * 3.0)
    }

    pub fn kb_golpe_de(&self, k: u8) -> KiBlastGolpe {
        if k == 0 { self.kb_golpe } else { self.kb_tipos[(k as usize).min(KB_TIPOS - 1)].golpe }
    }

    /// Daño de un ki blast del tipo `k`.
    pub fn dano_kb(&self, k: u8) -> i32 {
        self.kb_tipos[(k as usize).min(KB_TIPOS - 1)].dano
    }
}

impl Tec {
    /// Bit 0x10000 (thr.unk54, btl_char_coll_b.c:213 / 965): la víctima adapta las animaciones de la secuencia con la
    /// tabla de referencia D_002F2420 (BtlAnim_Play pasa chr->unkEE4 a BtlObjAnim_PlayFrom como `useTable`).
    pub fn adapta_con_tabla(&self) -> bool {
        self.flags & 0x10000 != 0
    }

    /// Las que disparan un proyectil (rayos, cargable, repetidos); el resto son de golpes (rush, agarre).
    pub fn dispara(&self) -> bool {
        matches!(self.tipo, 0 | 1 | 2 | 3 | 7 | 9)
    }

    /// Rush con secuencia de golpes (BtlAct_GetTechniqueAction: tipos 4, 5 -> 0x11B, 6 -> 0x11E recto, 10 -> 0x121
    /// golpe en el sitio).
    /// La fase 0 de su acción levanta el held flag 0xE: los rush y el vuelo del tipo 8 dejan el suelo desde el principio
    /// (BtlAct_SuperRushDashHandler, SuperRushStrikeHandler y SuperRushFlyHandler; t46/09).
    fn vuela(&self) -> bool {
        self.es_rush() || self.tipo == 8
    }

    pub fn es_rush(&self) -> bool {
        matches!(self.tipo, 4 | 5 | 6 | 10)
    }

    /// BtlSuper_IsThrow: alguna de sus cuatro reacciones es 0x22 (BTL_REACT_CAUGHT): el golpe agarra
    /// (BtlColl_StartThrow) y la técnica pasa a la secuencia. En los datos: las Ultimate de Goku (Early) y de Gohan
    /// SSJ2
    /// (tipo 7) con 0x22 en las cuatro.
    pub fn es_agarre(&self) -> bool {
        self.react == 0x22 || self.react_alt == 0x22 || self.react_s800 == 0x22 || self.react_alt_s800 == 0x22
    }

    /// BtlCharApi_CanTechniqueFinish: al dar sin guardia a quien lleva la ropa entera, lo manda a la 0x104, donde se le rompe
    /// (BtlScene_CheckStageChange). En los datos, 23 Ultimates.
    pub fn remata(&self) -> bool {
        self.dispara() && self.flags & 0x80000 != 0 && !self.es_agarre()
    }
}

/// Golpe de un ki blast (BtlKiBlastData de 0x34 bytes, `c<pers>_param.bin` +0x100 para el tipo 0). En los datos de
/// los tres Goku el normal lleva reacción 3 (tambaleo), 14 contra el flag de animación 0x800 y 2 (sin reacción) contra
/// 0x4000 / 0xDF y 0x200, empuje 20 y empuje contra la guardia 30 (×10 km/h), un golpe.
#[derive(Clone, Copy, Default)]
pub struct KiBlastGolpe {
    /// +0x00: 1 no se puede parar (salvo la guardia 6); 0x10 sin reacción contra un defensor más duro o con el flag
    /// de animación 0x100.
    pub flags: u16,
    /// +0x08 daño a la guardia (total; se reparte entre +0x30 golpes si son 2 o más). El daño +0x04
    /// (`KiBlastTipo::dano`)
    /// lo lleva el propio disparo.
    pub dano_guardia: i32,
    /// +0x1C / +0x20 empuje y empuje contra la guardia (10 km/h).
    pub empuje: f32,
    pub empuje_guardia: f32,
    /// +0x24 reacción; +0x25 contra el flag de animación 0x800, +0x26 contra 0x4000 o la acción 0xDF, +0x27 contra el
    /// flag 0x200 (0: la normal).
    pub react: i8,
    pub react_s800: i8,
    pub react_s4000: i8,
    pub react_s200: i8,
    pub golpes: i8,
}

/// Registros de ki blast que usa el port: tipos 0..11 (de los 13; el 12 es el de la acción 0x95).
pub const KB_TIPOS: usize = 12;

/// Un ki blast (BtlKiBlastData en `c<pers>_param.bin` +0x100 + tipo × 0x34; tipos de BtlKiBlast_GetCurrentKind): 0
/// normal (0xAE), 1..3 cargado (0xAF), 4 en el dash (0xB0), 5..7 cargado en el dash (0xB1), 8 en el salto (0xB2),
/// 9..11 cargado en el salto (0xB3). En los datos de los seis personajes: un golpe, dispersión +0x31 de 0 / 1 / 2 / 4,
/// reacciones 3 (normales) y 4 / 7 / 15 (cargados; 15 en los tres del salto de los Goku), 14 contra el flag 0x800.
#[derive(Clone, Copy, Default)]
pub struct KiBlastTipo {
    /// +0x0C ki que cuesta (lo paga al empezar la animación 0x7D).
    pub ki: f32,
    /// +0x10 velocidad (10 km/h), +0x14 persecución (°/s), +0x18 vida (s), +0x04 daño.
    pub vel: f32,
    pub giro: f32,
    pub tiempo: f32,
    pub dano: i32,
    /// +0x31 dispersión (BtlFx_FireKiBlast: 0 al azar, 2..6 abierto hacia un lado).
    pub disp: i8,
    /// +0x28 radio del disparo (EftRArg.radius, unidades del juego: ×0.1 en el port).
    pub radio: f32,
    /// +0x02 tipo (BtlKiBlast_GetType): elige la lista del efecto (EftKiBlast_Fire: 0 la 1, los demás la 2).
    pub tipo: u8,
    /// +0x03 (BtlKiBlast_GetUnk3): el color de un disco.
    pub paleta: u8,
    /// Lo que hace al golpear (BtlColl_HitByBlast / BtlColl_GuardBlast).
    pub golpe: KiBlastGolpe,
}

/// Un registro de la tabla de ataques del roster (BtlActAttackRec, include/battle/btl_char_action.h, 0x18 bytes).
#[derive(Clone, Copy, Default)]
pub struct AtaqueTabla {
    /// +0x00 velocidad de avance hacia el rival (10 km/h; 0 = quieto). BtlAct_PrepareAttack: unk0 × 10 km/h.
    pub vel: u8,
    /// +0x01 acciones delante del ataque (BtlDecide_QueueAttack): 0 ninguna; 1 0x2B; 2 0x2B, 0x2D; 3 0x2B, 0x2E;
    /// 4 0x21 / 0x22; 5 0x2B, 0x2F; 6 0x31; 7 0x32; 8 0x2B, 0x30; 9 0x2C, 0x2D. También es `level` (efecto 0xD si
    /// 1..3).
    pub previa: i8,
    /// +0x02 entrada que pide (1..9: condiciones 79..87; otro valor: ninguna)
    pub entrada: i8,
    /// +0x03 registro de ataque (BtlAtk_GetId) que usa la acción
    pub registro: u8,
    /// +0x04 partes (animaciones `anim` y `anim` + 2) y +0x05 tipo (0 siempre; 1..8 el rival visto en una acción)
    pub partes: i8,
    pub tipo: i8,
    /// +0x06 animación de la primera parte
    pub anim: u16,
    /// +0x08 progreso desde el que sale lo encadenado (cancelAt)
    pub corte_en: f32,
    /// +0x0C ritmo × 10 (paso de las partes que no son la última; <= 0: 1.0)
    pub ritmo: i8,
    /// +0x0D / +0x0E siguientes (índices de la tabla) y +0x0F / +0x10 en el modo potenciado si están disponibles
    pub sigue: [i8; 2],
    pub sigue_mp: [i8; 2],
    /// +0x11 / +0x12 cortes de cámara (< 0 ninguno) y +0x13 bit de habilidad (flags2 < 0x20, flags3 si no; < 0 siempre)
    pub corte: i8,
    pub corte_alt: i8,
    pub habilidad: i8,
    /// +0x14 flags (1 dash dirigido, 2 desvanecidos, 4 combo, 8 0x46, 0x10 0xDD, 0x20 corte por lado, 0x40 corte hasta
    /// el
    /// golpe, 0x80 flag 0xCD, 0x100 / 0x200 remate del combo, 0x400 acaba en 0xC)
    pub flags: u16,
}

/// Tabla de ataques del roster (gBtlChars->tbl[3], común 2 palabra 7; `assets/comun_ataques.bin`,
/// export_psp_ataques.py):
/// 62 registros de 0x18 bytes, uno por acción 0x70..0xAD; común a todos los personajes.
#[derive(Clone, Copy)]
pub struct TablaAtaques {
    pub t: [AtaqueTabla; 62],
    pub ok: bool,
    /// Lo que suma cada parte al plazo del ataque (BtlAct_PlayAttackPart, src/battle/btl_act_e.c), en actualizaciones:
    /// [0] con 2 partes, la longitud de la primera animación (BtlObj + 0xBDC = longitud de la capa 1, en sesentavos)
    /// × 30 / 60 / ritmo; [la última] el primer HIT_BEGIN más el primer HIT_END de su animación (−1 si no hay) × 0.5 ×
    /// 30 / 60. Depende de las animaciones del personaje: lo rellena el bucle principal al cargarlas, solo para las
    /// filas cuyo plazo se usa (previas 3 = 0x2B + 0x2E y 6 = 0x31). Sin animaciones (simulador), 0.
    pub plazo: [[f32; 2]; 62],
    /// El `lead` de los ataques desvanecidos 0x5C / 0x5D / 0x5A / 0x5B (animaciones 0x5F / 0x62 / 0x65 / 0x68; índice
    /// (anim − 0x5F) / 3), en actualizaciones: BtlAct_SmashVanishHandler (btl_act_a.c:1446) suma en la cuenta 1 la
    /// longitud de la capa 1 con la animación del desvanecimiento (BtlObj + 0xBDC, sesentavos) × 30 / 60 y en la 2 el
    /// primer HIT_BEGIN más el primer HIT_END de la del golpe (+2) × 0.5 × 30 / 60, y redondea. 0: sin animaciones
    /// (el port usa entonces 10).
    pub plazo_desv: [f32; 4],
    /// El nodo del que sale el efecto del remate 0x66 (`remate::nodo_de_golpe`), de la animación 0x19B.
    pub nodo_66: i32,
}

impl Default for TablaAtaques {
    fn default() -> Self {
        TablaAtaques { t: [AtaqueTabla::default(); 62], ok: false, plazo: [[0.0; 2]; 62], plazo_desv: [0.0; 4],
            nodo_66: 0x15 }
    }
}

/// Lee `assets/comun_ataques.bin` (sin el archivo, `ok` = false y el combo usa la aproximación anterior).
unsafe fn leer_ataques() -> TablaAtaques {
    unsafe {
        let mut b = [0u8; 62 * 0x18];
        let mut t = TablaAtaques::default();
        let fd = crate::lector::abrir(b"assets/comun_ataques.bin\0".as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return t;
        }
        let n = crate::lector::leer(fd, b.as_mut_ptr() as *mut c_void, b.len() as u32);
        crate::lector::cerrar(fd);
        if n as usize != b.len() {
            return t;
        }
        for (i, r) in t.t.iter_mut().enumerate() {
            let o = i * 0x18;
            *r = AtaqueTabla {
                vel: b[o],
                previa: b[o + 1] as i8,
                entrada: b[o + 2] as i8,
                registro: b[o + 3],
                partes: b[o + 4] as i8,
                tipo: b[o + 5] as i8,
                anim: u16::from_le_bytes([b[o + 6], b[o + 7]]),
                corte_en: f32::from_le_bytes([b[o + 8], b[o + 9], b[o + 10], b[o + 11]]),
                ritmo: b[o + 0xC] as i8,
                sigue: [b[o + 0xD] as i8, b[o + 0xE] as i8],
                sigue_mp: [b[o + 0xF] as i8, b[o + 0x10] as i8],
                corte: b[o + 0x11] as i8,
                corte_alt: b[o + 0x12] as i8,
                habilidad: b[o + 0x13] as i8,
                flags: u16::from_le_bytes([b[o + 0x14], b[o + 0x15]]),
            };
        }
        t.ok = true;
        t
    }
}

/// `Batalla::atk_cola` con una técnica rápida detrás de las previas en vez de un ataque de tabla: esto más su ranura.
const COLA_TECNICA: u16 = 0xFF00;

/// El ataque de tabla preparado (BtlAct_PrepareAttack -> chr->nextAttack) o en curso (BtlAct_LatchAttack ->
/// chr->attack).
#[derive(Clone, Copy, Default)]
pub struct AtaquePrep {
    anim: [usize; 2],
    partes: usize,
    flags: u16,
    /// unk0 × 10 km/h (0 = quieto)
    vel: f32,
    ritmo: f32,
    corte_en: f32,
    corte: i8,
    sigue: [i8; 2],
    registro: usize,
    /// algo encadenado desde este ataque (unk20)
    encadenado: bool,
    /// lo que suma cada parte al plazo (TablaAtaques::plazo de la fila)
    plazo: [f32; 2],
    /// plazo acumulado (unk18, a 0 en BtlAct_PrepareAttack): actualizaciones hasta la mitad de la primera ventana de
    /// golpe; lo acumulan las previas 0x2B / 0x2C / 0x31 cuadro a cuadro y lo leen 0x2E y 0x31
    plazo_t: f32,
}

/// Una habilidad (Blast 1) de las ranuras 0..1 (BtlSkillData, miembro 0x18 del archivo del personaje, objeto +0x930;
/// arrays de 2: ver extract_battle_data.py, SKILL). Se usa con L + O / L + arriba + O (entradas 113 / 114).
#[derive(Clone, Copy, Default)]
pub struct Hab {
    /// +0x10 BtlSkill_GetId (1 = Wild Sense: postura de contraataque; 0x18 llena el ki...).
    pub id: i16,
    /// +0x08 BtlSkill_GetFlags: 1 necesita objetivo fijado, 2 / 4 gira hacia el rival, 0x80 se aplica al acabar la
    /// animación, 0x200 ki lleno, 0x40000 cinemática (tiempo parado para el resto).
    pub flags: u32,
    /// +0x64 BtlSkill_GetSequence: 0 normal (acción 0xFD + ranura), 1 teletransporte (0xFF + ranura), 2 sin animación
    /// (0x101 + ranura). BtlAct_GetSkillAction.
    pub secuencia: i8,
    /// +0x94 coste en barras de Blast (BtlSkill_GetBlastCost: `coste_habilidad`).
    pub barras: i8,
    /// +0xA0 duración en segundos (BtlSkill_GetFrames: × 30 actualizaciones).
    pub tiempo: f32,
    /// +0xB0 cambio de ki (BtlSkill_GetKiChange: > 0 BtlMember_AddKi, < 0 BtlMember_SpendKi).
    pub ki: i32,
    /// +0x66 BtlSkill_GetStatKind: cuánto duran sus niveles (combate/estadisticas.rs, 0..4).
    pub tipo_stat: i8,
    /// Niveles que suma a las estadísticas 0..3 (BtlSkill_GetStatLevel0..3: +0x96, +0x9A, +0x98, +0x9C).
    pub niveles: [i8; 4],
    /// +0x6C clase de sonido del golpe (BtlSkill_GetHitSound).
    pub sonido: u8,
    /// Su ranura (0 / 1): el índice de los modificadores en BtlSkill_Apply.
    pub ranura: u8,
    /// +0x62 BtlSkill_GetHitDirKind: con 4 golpea alrededor; si no, solo delante del atacante (BtlColl_HitByStrike).
    pub sub: i8,
    /// +0x68 / +0x6A: reacción del golpe y contra un rival con el flag de animación 0x800 (<= 0: la primera).
    pub react: i8,
    pub react_s800: i8,
    /// +0x74 / +0x7C empuje, +0x84 / +0x8C daño (y parando), ya entre BtlSkill_GetHitCount.
    pub empuje: f32,
    pub empuje_guardia: f32,
    pub dano: i32,
    pub dano_guardia: i32,
    /// +0x40 / +0x42: EftHitDef.maxHits e intervalo (EftShot_BuildParam), como `Tec::max_golpes`.
    pub max_golpes: i8,
    pub intervalo: i8,
    /// +0xA8 vida que da (o quita), en tanto por ciento de la máxima (BtlSkill_GetHealthChange).
    pub vida: i32,
    /// +0xC0 / +0xB8: `puestas::Def::suelo` y `ki_carga`.
    pub suelo: i32,
    pub ki_carga: i32,
}

/// Lo que la víctima de la secuencia de un rush necesita del atacante en un paso (BtlAct_SuperRushSequenceHandler):
/// su animación (+0x1C + paso del bloque de la ranura), el fotograma del atacante y la colocación común de la pareja
/// (BtlChar_RequestPlaceRelative pone a los dos en el mismo punto y rumbo; las animaciones con el flag 0x40 los separan
/// con su raíz). Etapa 1: la colocación es donde conectó el rush (`seq_base` / `seq_yaw`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Victima {
    pub anim: usize,
    pub f: f32,
    pub origen: [f32; 3],
    pub yaw: f32,
    /// thr.unk54 (= chr->unkEE4): sus animaciones se adaptan con la tabla de referencia (`retarget::origen_y_escala`).
    pub tabla: bool,
    /// Último paso y sin ropa que recargar: la víctima lo deja al acabar su animación, sin esperar a la del atacante.
    pub libre: bool,
}

pub struct Params {
    /// BtlMoveData +0x00: velocidad[20] en 10 km/h (BtlMoveParam_GetSpeed).
    pub vel: [f32; 20],
    /// BtlMoveData +0x58: ángulo en grados (BtlMoveParam_GetAngle58: la patada del dash persigue si el rival está
    /// dentro de él).
    pub angulo58: f32,
    /// BtlMoveData +0x5C: altura de salto[2] × 10 (BtlMoveParam_GetHeight), en unidades del juego.
    pub altura: [f32; 2],
    /// BtlMoveData +0x50: aceleración vertical[2] en 10 km/h por segundo (BtlMoveParam_GetAccel): 0 subir, 1 bajar.
    pub acel_v: [f32; 2],
    /// BtlMoveData +0x64: gasto de ki[4] por segundo (BtlMoveParam_GetKiCost, /30 por actualización): 0 dash
    /// dirigido (0x19), 1 dash dragón (0x1A), 2 subida / bajada rápida (0x17 / 0x18).
    pub ki_mov: [i32; 4],
    /// Gasto de ki de la postura 0x67..0x69 por actualización: parámetro +0x4C / 30 (BtlParam_GetKiDrain67; la
    /// habilidad 0x28 lo reduce a la mitad, no portada).
    pub ki_67: i32,
    /// +0x88 / +0x89 (BtlParam_GetUnk88, src/battle/btl_tech_a.c): lo que sigue a la postura 0x67 / 0x68 (entrada 0)
    /// y 0x69 (entrada 1) cuando acaba por el flag 0x70 (BtlAct_GetChainAction: 0 -> 0x6A, 1..4 -> ataques de tabla
    /// 0x9E..0xA1, otro -> 0x6A); la entrada 1 a 5 cambia la postura 0x69 por la acción 0x40 (BtlDecide_Attack 0x800).
    pub cadena67: [u8; 2],
    /// +0x58 tipo de búsqueda del traje 0 (BtlParam_GetType, src/battle/btl_tech_a.c): elige lo que crece la ventana
    /// de la búsqueda 0x36 por actualización (BtlParam_GetTypeValueA / B) y su animación de entrada.
    pub tipo_busqueda: u8,
    /// +0x8F..+0x97 (BtlParam_GetUnk8F): remate de técnica del combo en Max Power por columna
    /// (BtlAct_QueueComboFinish): 0 la técnica de la ranura 2, 1 la de la 3, 2 la 0x115 (forma rápida de la ranura 2),
    /// 3..5 lo mismo con 0x2B y 0x2E delante.
    pub remate_tec: [u8; 9],
    /// BtlMoveData +0x74: giro[3] en grados por segundo (BtlMoveParam_GetTurnRate): 0 dash, 1 salto, 2 dash dragón.
    pub giro: [f32; 3],
    /// BtlMoveData +0x80: aceleración del guiado[4] en grados por segundo (BtlMoveParam_GetTurnAccel) y +0x90: tope del
    /// guiado[4] en grados (BtlMoveParam_GetTurnMax): 0 horizontal, 1 vertical del dash dirigido.
    pub guia_acel: [f32; 4],
    pub guia_max: [f32; 4],
    pub ki_carga: f32,
    /// +0x34: lo mismo dentro del agua (BtlParam_GetRateB).
    pub ki_carga_agua: f32,
    /// Max Power: segundos para llenar la barra cargando con el ki lleno (+0x50) y lo que dura (+0x54); stocks de blast
    /// del personaje (lista de personajes +0x30, byte 12: Goku 6, Gohan 5; no exportada: por índice).
    pub mp_carga: f32,
    pub mp_tiempo: f32,
    pub stocks: i32,
    /// Vida máxima (10000 por barra) y ki al empezar el combate (BtlMemberParam, `leer_vida`).
    pub vida_max: i32,
    /// +0x64 (BtlParam_GetGauge99CTime): segundos que tarda en llenarse el medidor del relevo (combate/equipo.rs).
    pub relevo_s: f32,
    pub ki_inicial: f32,
    /// Por segundo: barra de blast (+0x44) y ki que se recupera solo (+0x38) hasta +0x28 (BtlAct_UpdateGauges).
    pub blast_seg: i32,
    pub ki_regen: i32,
    pub ki_regen_lim: i32,
    /// +0x3C ki por segundo con el flag 0xBE (BtlParam_GetKiRecoverRate) y +0x2C ki que lo termina
    /// (BtlParam_GetGaugeB).
    pub ki_recup: i32,
    pub ki_recup_meta: i32,
    /// +0x7C multiplicador del daño que recibe (BtlParam_GetDamageTakenScale; 1.0 en Goku / Gohan base, 1.1 en
    /// c14..c16).
    pub dano_recibido: f32,
    /// +0x60 escala de la fuerza de las reacciones que recibe (BtlParam_GetHitReactScale, btl_char_hit.c:1239; 1.0 en
    /// Goku, 1.5 en Gohan niño).
    pub escala_reaccion: f32,
    /// Ki que cuesta el ki blast normal (registro 0 +0x0C; también en `kb_tipos[0].ki`).
    pub ki_blast: f32,
    /// Ki blasts seguidos permitidos (parámetro +0x80, BtlParam_GetCount80).
    pub kb_limite: i32,
    /// Lo que hace el ki blast de tipo 0 al golpear (BtlKiBlastData, BtlColl_HitByBlast / BtlColl_GuardBlast).
    pub kb_golpe: KiBlastGolpe,
    /// Los 12 registros de ki blast que usa el port (índice = tipo): velocidad (10 km/h), persecución (°/s), vida (s),
    /// daño, dispersión (+0x31: 0 al azar ±0.2 en la dirección, 2..6 abierto hacia un lado), radio, golpe.
    pub kb_tipos: [KiBlastTipo; KB_TIPOS],
    /// Ki blasts cargados vivos a la vez (parámetro +0x82, BtlParam_GetUnk82: 1 en los datos).
    pub kb_limite_b: i32,
    /// Parámetro +0x10 (BtlParam_GetFlags) y +0x14 (BtlParam_GetFlags2: habilidades de combate; bit 0 paso adelante,
    /// 3 paso de desvanecimiento, 0x800 / 0x1000 remates arriba / abajo).
    pub flags: u32,
    pub flags2: u32,
    /// +0x02 (BtlParam_GetUnk2): 4 = no se le puede lanzar ni esquivar su combo con el Sonic Sway (BtlHit_CheckDodge,
    /// BtlHit_CheckThrowBreak).
    pub unk2: i8,
    /// +0xC7: su maldad, de 0 a 100 (`Params::maldad`).
    pub maldad: u8,
    /// +0x00 (BtlParam_GetUnk0): bit 0x80, sin el estado de poca vida ni su pose y boca (los androides); 0x100, otros sonidos de aura.
    pub unk0: u16,
    /// +0x48 (BtlParam_GetRecoverKiCost): ki de recuperarse al llegar al suelo saliendo volando
    /// (BtlAct_RecoverHandler).
    pub coste_recuperar: i32,
    /// Parámetro +0x18 (BtlParam_GetFlags3): habilidades que solo valen en Max Power (0x200 golpe cargado a tope).
    pub flags3: u32,
    /// Persecuciones por cadena en Max Power (parámetros +0x70 dash dirigido / +0x72 ataques desvanecidos; fuera del
    /// modo, 1 de cada: BtlChars_Update).
    pub lim_hd: i32,
    pub lim_va: i32,
    /// Parámetros +0x68 / +0x6C (BtlAct_StepHandler): progreso a partir del cual un paso lateral / atrás acepta la
    /// acción en cola.
    pub paso_lado: f32,
    pub paso_atras: f32,
    /// Parámetros +0x74 / +0x78: ritmo de carga de los golpes (BtlAct_GetChargeRate, medidor a 0 / lleno).
    pub carga_a: f32,
    pub carga_b: f32,
    /// Parámetros +0x98 / +0xA4 (BtlParam_GetSlotId / BtlParam_GetSlotA4): personaje destino de cada ranura de
    /// transformación (0xFF = ninguno) y su tipo de efecto (fighter +0x12DC, BtlChar_SpawnFxBits0).
    pub tr_destino: [u8; 4],
    pub tr_tipo: [u8; 4],
    /// Parámetro +0x9C (BtlParam_GetSlotCost): barras de Blast que cuesta cada ranura de transformación.
    pub tr_coste: [u8; 4],
    /// Parámetros +0xA0 (secuencia), +0xA8 (el objeto que trae), +0xAC (la ranura sin dirección) y +0xAD (bits 0x10 << ranura:
    /// el traje roto vuelve a estar entero; de la forma nueva, 1 y 2: vida, 4: el ki, 8: Max Power).
    pub tr_seq: [u8; 4],
    pub tr_objeto: [u8; 4],
    pub tr_def: i8,
    pub tr_ad: u8,
    /// Las tres fusiones: +0xB4 resultado, +0xAE barras, +0xB1 secuencia, +0xB7 el compañero que se ve y +0xBA los que valen.
    pub fu_destino: [u8; 3],
    pub fu_coste: [u8; 3],
    pub fu_seq: [u8; 3],
    pub fu_objeto: [u8; 3],
    pub fu_socios: [[u8; 4]; 3],
    /// Su personaje (el número del archivo).
    pub chara: u32,
    /// Parámetro +0x84 (BtlParam_GetUnk84): remate de cada golpe del combo (0..5).
    pub remate: [u8; 4],
    /// Parámetro +0x8A (BtlParam_GetUnk8A, 5 bytes): remate de las listas de BtlDecide_Attack por tipo (0: △ con las
    /// máscaras 0x400000, 1: ↑ + △ con 0x800000, 2: ↓ + △ con 0x1000000, 3: △ con 0x2000000, 4: 0x8000000); los
    /// impares llevan delante la acción 0x40.
    pub remate_8a: [u8; 5],
    /// Cortes de cámara propios del personaje (miembro 0x1B del modelo): 0..2 técnicas, 3 inicio de Ultimate,
    /// 4..6 transformación, 7..8 agarres, 9 remate de rush.
    pub cortes: [CorteDef; 10],
    /// Técnicas de las ranuras 2, 3 (Blast 2) y 4 (Ultimate).
    pub tec: [Tec; 3],
    /// Habilidades de las ranuras 0 y 1 (+0x880 del archivo, 256 bytes). `con_hab` = false con un
    /// `c<pers>_param.bin` antiguo de 2176 bytes (hay que volver a extraer).
    pub hab: [Hab; 2],
    pub con_hab: bool,
    /// Tabla de ataques del roster (acciones 0x70..0xAD), común a todos (se lee con los parámetros).
    pub ataques: TablaAtaques,
    /// Registros de ataque (miembro 0x12 del archivo del personaje, objeto + 0x920, BtlAtkRecord de 0x30; ver
    /// include/battle/btl_tech_a.h): de cada uno, +0x14 velocidad de lanzamiento (10 km/h), +0x15 / +0x16 ángulos.
    /// Solo con un `c<pers>_param.bin` que los traiga detrás de las habilidades (exportador de Scripts/propuestas);
    /// si no, `con_atk` = false y se usan las aproximaciones.
    pub atk: [AtkRec; ATK_N],
    pub con_atk: bool,
    /// Las escalas puestas (`escalar`) y lo que cambian, tal como se leyó.
    pub escalas: Escalas,
    /// Los objetos Z de quien los usa (`equipar`).
    pub objetos: Objetos,
    originales: Originales,
}

/// Lo que `Params::escalar` cambia, sin cambiar.
#[derive(Clone, Copy)]
struct Originales {
    vel: [f32; 20],
    atk: [[u16; 4]; ATK_N],
    kb: [[i32; 2]; KB_TIPOS],
    ki_carga: [f32; 2],
    ritmos: [i32; 3],
    mp: [f32; 2],
    /// Ki, velocidad y las dos reacciones de cada ki blast.
    kb_mas: [(f32, f32, i8, i8); KB_TIPOS],
    vida_max: i32,
    ki_inicial: f32,
    ki_regen_lim: i32,
    ki_67: i32,
    relevo_s: f32,
    kb_limite: i32,
    carga_a: f32,
    ki_mov: [i32; 4],
    barras: [i8; 2],
    tec_ki: [f32; 3],
    flags: u32,
    tr_destino: [u8; 4],
    fu_destino: [u8; 3],
    tipo_busqueda: u8,
}

/// Lo que el port usa de un registro de ataque (BtlAtkRecord, btl_tech_a.h).
#[derive(Clone, Copy, Default)]
pub struct AtkRec {
    /// +0x0C / +0x0E (BtlAtk_GetThrowParamC / E): vida y ki que un lanzamiento le va quitando al rival (0x55 en los
    /// personajes 103, 104, 105, 106 y 110).
    pub drena: [u16; 2],
    /// +0x14 velocidad de lanzamiento del atacante (10 km/h)
    pub lanz: u8,
    /// +0x16 cabeceo de la dirección de lanzamiento en grados (BtlAtk_GetLaunchAngleB, s8)
    pub lanz_b: i8,
    /// +0x04 daño (con la curva de la estadística, `Params::escalar`; sin habilidades)
    pub dano: u16,
    /// +0x12 empuje al defensor (10 km/h)
    pub empuje: u8,
    /// +0x1B reacción (1..49, BtlAct_QueueReaction); la de reserva de las seis siguientes
    pub react: i8,
    /// +0x00 flags del ataque (BtlAtk_GetFlags; bits en btl_char_hit.c: 0x800 sacude también la cámara del atacante,
    /// 0x8000000 sin el +20 % por la espalda, 0x10000000 empuja hacia el rival en vez de hacia donde mira)
    pub flags: u32,
    /// +0x17 fuerza y +0x18 tiempo (décimas de segundo) de la sacudida de cámara al golpear (BtlAtk_GetShakePower /
    /// BtlAtk_GetShakeTime)
    pub sacudida: u8,
    pub sacudida_t: u8,
    /// Reacciones según el estado del defensor (BtlHit_ApplyHit; 0 = usa `react`): +0x1C B (animación con flag 0x800),
    /// +0x1D D (0x1000), +0x1E E (0x2000), +0x1F C (0x4000 o acción 0xDF), +0x21 F (0x100 de frente), +0x22 G
    /// (animación 0xAE / 0xAF o flag 0x200). Los flags son los de `comun_animflags.bin` (anim::flags_anim).
    pub react_b: i8,
    pub react_c: i8,
    pub react_d: i8,
    pub react_e: i8,
    pub react_f: i8,
    pub react_g: i8,
    /// +0x26 prioridad cuando los dos luchadores se golpean en el mismo cuadro (BtlAtk_GetPriority,
    /// BtlHit_ResolveTrades): gana la mayor; iguales, se pierden los dos golpes.
    pub prioridad: i8,
    /// +0x2C niveles de armadura que ignora el ataque (BtlAtk_GetUnk2C, con signo): entra en la cuenta de "no se
    /// inmuta" de BtlHit_ApplyHit.
    pub armadura: i8,
    /// +0x20 reacción que sigue a un agarre (BtlAtk_GetReactionSub, sin reserva: HitReact.unk4)
    pub react_sub: i8,
    /// Contra la guardia (BtlHit_CheckGuard / BtlHit_ApplyGuard): +0x06 daño a la guardia, +0x13 empuje (10 km/h),
    /// +0x19 / +0x1A sacudida (fuerza, décimas de segundo), resultados 0..4 contra las guardias 1 (+0x29 A),
    /// 2 (+0x27 B) y 3 (+0x28 C), y +0x2B 0 / 1 -> flag 0x66 (retroceso) / 0x67 (rotura) en el defensor.
    pub dano_guardia: u16,
    pub empuje_guardia: u8,
    pub sacudida_b: u8,
    pub sacudida_b_t: u8,
    pub guardia_a: i8,
    pub guardia_b: i8,
    pub guardia_c: i8,
    pub guardia_sel: i8,
    /// +0x2A resultado contra la postura 0x67..0x69 (guardia de tipo 5, anim 0xF7: BtlAtk_GetGuardKindE); 4 ->
    /// resultado 7 de BtlHit_ApplyGuard (flag 0x70: el contraataque de la postura).
    pub guardia_e: i8,
    /// Lo que suma al atacante cada golpe que conecta (BtlHit_ApplyHit): +0x0A ki (BtlAtk_GetKiGain) y +0x10 el
    /// medidor +0xD80 (BtlAtk_GetUnk10); los dos entre los eventos de golpe de la animación, que el port cuenta como
    /// uno (dispara en el primero), así que suma el total una vez.
    pub ki_gana: u16,
    pub medidor: u16,
    /// +0x08 ki que paga el que para con el resultado 5 (BtlAtk_GetGuardKiCost; 20000 en los registros de los seis).
    pub guardia_ki: u16,
    /// +0x15 desvío del rumbo de la dirección de lanzamiento en grados (BtlAtk_GetLaunchAngleA, s8): dirección de la
    /// chispa de golpe (combate/chispa.rs).
    pub lanz_a: i8,
    /// +0x23 tipo de efecto de golpe (BtlAtk_GetHitFxKind: elige la chispa; distinto de 0 da el destello amarillo
    /// del defensor, bit de efecto 0x1D) y +0x24 nivel del sonido de golpe (BtlAtk_GetHitSoundLevel).
    pub chispa: u8,
    pub sonido: u8,
    /// +0x25 voz del atacante (BtlAtk_GetVoiceKind: 1, 2, 3 -> 5, 6, 7).
    pub voz: u8,
}

impl AtkRec {
    /// BtlAtk_GetReactionG: la reacción contra un defensor en 0xAE / 0xAF (0xCB / 0xCC), o la normal si es 0.
    pub fn reaccion_g(&self) -> i8 {
        if self.react_g != 0 { self.react_g } else { self.react }
    }
    /// BtlAtk_GetReactionC: contra un defensor en la acción 0xDF (o con el flag de animación 0x4000).
    pub fn reaccion_c(&self) -> i8 {
        if self.react_c != 0 { self.react_c } else { self.react }
    }
    /// BtlAtk_GetReactionB / D / E / F: la de la columna, o la normal si es 0.
    pub fn reaccion_col(&self, r: i8) -> i8 {
        if r != 0 { r } else { self.react }
    }
    /// BtlAtk_GetBestGuardKind (contra la guardia 4): el resultado de A, B, C con más rango (BtlAtk_RankGuardKind:
    /// 4 > 0 > 1 > 2 > 3).
    pub fn guardia_mejor(&self) -> i8 {
        let rango = |k: i8| match k {
            4 => 5,
            0 => 4,
            1 => 3,
            2 => 2,
            3 => 1,
            _ => 0,
        };
        let mut mejor = -1;
        let mut r = -1;
        for v in [self.guardia_a, self.guardia_b, self.guardia_c] {
            if r < rango(v) {
                r = rango(v);
                mejor = v;
            }
        }
        mejor
    }
}

/// Registros de ataque de un personaje (BTL_ATK_COUNT).
pub const ATK_N: usize = 0xA3;
/// `c<pers>_param.bin`: 2176 bytes (parámetros, ki blasts, movimiento, cortes, técnicas), habilidades (miembro 0x18,
/// 256 bytes) y, opcionalmente, los registros de ataque (0xA3 × 0x30).
const PARAM_HAB: usize = 2176;
const PARAM_ATK: usize = PARAM_HAB + 256;
const PARAM_LARGO: usize = PARAM_ATK + ATK_N * 0x30;

impl Params {
    pub(crate) fn por_defecto() -> Self {
        let mut vel = [40.0; 20];
        vel[0] = 44.0;
        vel[2] = 16.0;
        vel[4] = 118.0;
        vel[0x10] = 81.0;
        vel[0x13] = 350.0; // dash circular 0x33 (c1_param.bin de referencia: 350 en los seis personajes)
        vel[0x11] = 108.0;
        Params {
            vel, angulo58: 45.0, altura: [40.0, 40.0], acel_v: [300.0, 300.0], ki_mov: [3000, 3000, 3000, 48000],
            ki_67: 0, // sin datos
            cadena67: [0, 0],
            tipo_busqueda: 0,
            remate_tec: [0; 9],
            giro: [180.0, 180.0, 180.0], guia_acel: [90.0, 90.0, 90.0, 90.0], guia_max: [45.0, 45.0, 45.0, 45.0],
            ki_carga: 25500.0, ki_carga_agua: 25500.0, ki_blast: 2280.0, kb_limite: 10, mp_carga: 1.9, mp_tiempo: 18.0, stocks: 6, vida_max: 50000, relevo_s: 40.0, ki_inicial: 40000.0,
            blast_seg: 6300, ki_regen: 2400, ki_regen_lim: 40000, ki_recup: 3300, ki_recup_meta: 40000, dano_recibido: 1.0,
            escala_reaccion: 1.0,
            // sin datos: los valores del ki blast normal de los tres Goku (react 3, empuje 20 / 30, un golpe)
            kb_golpe: KiBlastGolpe { flags: 0x1C, dano_guardia: 40, empuje: 20.0, empuje_guardia: 30.0, react: 3,
                react_s800: 14, react_s4000: 2, react_s200: 2, golpes: 1 },
            // sin datos: los de Goku (Mid) (c1_param.bin de referencia): tipo 0 daño 220, 300 ×10 km/h, 50 °/s, 4 s;
            // cargados
            // 1..3 daño 500 / 900 / 1300, ki 3000 / 4000 / 5000, 300 ×10 km/h, 80 °/s, 5 s, reacción 4 / 7 / 15, flags
            // 0x10 / 0 / 0, dispersión 2; 4 y 8 ki 4560 daño 930 reacción 3; 5..7 daño 430 / 900 / 1300; 9..11 ki 7000
            // /
            // 8000 / 9000, daño 930 / 1120 / 1300, reacción 15. Los campos de 4..11 que no se comprobaron, los del 0 /
            // 1..3
            kb_tipos: {
                let normal = |ki: f32, dano: i32| KiBlastTipo { ki, vel: 300.0, giro: 50.0, tiempo: 4.0, dano, disp: 0,
                    radio: 1.0, tipo: 0, paleta: 0, golpe: KiBlastGolpe { flags: 0x1C, dano_guardia: 40, empuje: 20.0, empuje_guardia: 30.0,
                        react: 3, react_s800: 14, react_s4000: 2, react_s200: 2, golpes: 1 } };
                let cargado = |ki: f32, dano: i32, dg: i32, react: i8, flags: u16| KiBlastTipo { ki, vel: 300.0, giro: 80.0,
                    tiempo: 5.0, dano, disp: 2, radio: 1.0, tipo: 1, paleta: 0, golpe: KiBlastGolpe { flags, dano_guardia: dg, empuje: 20.0,
                        empuje_guardia: 30.0, react, react_s800: 14, react_s4000: 2, react_s200: 2, golpes: 1 } };
                let mut t = [normal(2280.0, 220), cargado(3000.0, 500, 100, 4, 0x10), cargado(4000.0, 900, 180, 7, 0),
                    cargado(5000.0, 1300, 260, 15, 0), normal(4560.0, 930), cargado(3000.0, 430, 100, 4, 0x10),
                    cargado(4000.0, 900, 180, 7, 0), cargado(5000.0, 1300, 260, 15, 0), normal(4560.0, 930),
                    cargado(7000.0, 930, 180, 15, 0), cargado(8000.0, 1120, 220, 15, 0), cargado(9000.0, 1300, 260, 15, 0)];
                // tipos de Goku (Mid): 0 los normales, 1 los cargados, 4 los cargados en el salto
                for x in t[9..].iter_mut() {
                    x.tipo = 4;
                }
                t
            },
            kb_limite_b: 1,
            flags: 0, flags2: 0, flags3: 0, lim_hd: 1, lim_va: 1, paso_lado: 0.6, paso_atras: 0.6, carga_a: 1.0, carga_b: 1.0, remate: [0; 4], remate_8a: [0; 5],
            unk2: 0,
            maldad: 100,
            unk0: 0,
            coste_recuperar: 20000,
            tr_destino: [0xFF; 4], tr_tipo: [0; 4], tr_coste: [0; 4], tr_seq: [0; 4], tr_objeto: [0xFF; 4], tr_def: -1, tr_ad: 0,
            fu_destino: [0xFF; 3], fu_coste: [0; 3], fu_seq: [0; 3], fu_objeto: [0xFF; 3], fu_socios: [[0xFF; 4]; 3], chara: u32::MAX,
            cortes: [CorteDef::default(); 10], tec: [Tec::default(); 3], hab: [Hab::default(); 2], con_hab: false,
            ataques: TablaAtaques::default(),
            atk: [AtkRec::default(); ATK_N], con_atk: false,
            escalas: Escalas::NEUTRAS, objetos: Objetos::NADA, originales: Originales::VACIOS,
        }.con_originales()
    }

    /// BtlAtk_GetLaunchSpeed del registro `id` (×10 km/h y la escala de la estadística de velocidad), en mundo por
    /// actualización; None sin los registros.
    fn lanz(&self, id: usize) -> Option<f32> {
        if self.con_atk { Some(self.atk[id.min(ATK_N - 1)].lanz as f32 * K30 * self.escalas.velocidad) } else { None }
    }

    /// Registro de ataque `id` (BtlAtk_GetRecordOf: fuera de 0..0xA2 lee el 0); None sin los registros.
    pub fn registro(&self, id: usize) -> Option<AtkRec> {
        if self.con_atk { Some(self.atk[if id < ATK_N { id } else { 0 }]) } else { None }
    }

    /// Velocidad de movimiento `k` en mundo por actualización (BtlMoveParam_GetSpeed; la curva de la estadística ya
    /// está en `vel`, tope 4000 km/h).
    pub fn v(&self, k: usize) -> f32 {
        (self.vel[k] * K30).min(kmh(4000.0))
    }

    /// Giro `k` en radianes por actualización (BtlMoveParam_GetTurnRate).
    fn giro_act(&self, k: usize) -> f32 {
        grados(self.giro[k]) / 30.0
    }

    /// Aceleración vertical `k` en mundo por actualización y actualización (BtlMoveParam_GetAccel:
    /// x · 10 · 1000/3600 / 30 / 30, × 0.1 del port).
    fn acel(&self, k: usize) -> f32 {
        self.acel_v[k] * 10.0 * (1000.0 / 3600.0) / 30.0 / 30.0 * 0.1
    }

    /// Gasto de ki `k` por actualización (BtlMoveParam_GetKiCost: por segundo / 30, división entera; sin habilidades).
    fn ki_act(&self, k: usize) -> f32 {
        (self.ki_mov[k] / 30) as f32
    }

    /// BtlAct_GetChargeRate: (1 − t) × +0x74 + t × +0x78 con t = medidor +0xD80 / 100000, al menos 0.1.
    fn tasa_carga(&self, medidor: i32) -> f32 {
        let t = medidor as f32 / 100000.0;
        ((1.0 - t) * self.carga_a + t * self.carga_b).max(0.1)
    }
}

/// Lee `assets/c<pers>_param.bin` (export_psp_params.py): parámetros +0x000, ki blasts +0x100, movimiento +0x3C0,
/// cortes de cámara +0x480, técnicas +0x600, habilidades +0x880 (desde RemakePSPAlpha_06).
/// BobjParam.height (bloque de parámetros del objeto, BtlObj + 0x91C, +0x04 = `c<pers>_param.bin` +0x04, miembro 0x11):
/// la escala de la y de BtlObjAnim_Retarget (bobj_a.c:128). 1.0 si falta el archivo o el valor no es positivo.
pub unsafe fn leer_altura_param(chara: u32) -> f32 {
    unsafe {
        let mut ruta = [0u8; 32];
        crate::modelo::ruta_txt(&mut ruta, chara, b"_param.bin");
        let mut b = [0u8; 8];
        let fd = crate::lector::abrir(ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return 1.0;
        }
        let n = crate::lector::leer(fd, b.as_mut_ptr() as *mut c_void, 8);
        crate::lector::cerrar(fd);
        let h = f32::from_le_bytes([b[4], b[5], b[6], b[7]]);
        if n == 8 && h.is_finite() && h > 0.0 { h } else { 1.0 }
    }
}

/// Radio del personaje (+0xC de los parámetros generales, BtlCapiParam.radius); 0 sin archivo o si usa el del modelo.
/// (y el +0x08: el de la esfera del cuerpo contra el escenario, `radio_esfera`)
pub unsafe fn leer_radio_param(chara: u32) -> [f32; 2] {
    unsafe {
        let mut ruta = [0u8; 32];
        crate::modelo::ruta_txt(&mut ruta, chara, b"_param.bin");
        let mut b = [0u8; 16];
        let fd = crate::lector::abrir(ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return [0.0; 2];
        }
        let n = crate::lector::leer(fd, b.as_mut_ptr() as *mut c_void, 16);
        crate::lector::cerrar(fd);
        [12, 8].map(|o| {
            let r = f32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
            if n == 16 && r.is_finite() && r > 0.0 { r } else { 0.0 }
        })
    }
}

/// BtlMemberParam del personaje (`assets/comun_vida.bin`, export_psp_vida.py): vida máxima, ki inicial y stocks de
/// Blast (BtlMember_LoadParams, src/battle/btl_char_member.c:125; sin las habilidades de equipo que los cambian). Sin
/// el archivo, los valores que tenía el port para todos.
pub unsafe fn leer_vida(chara: u32) -> (i32, f32, i32) {
    unsafe {
        let nada = (50000, 40000.0, 6);
        let mut b = [0u8; 161 * 16];
        let fd = crate::lector::abrir(b"assets/comun_vida.bin\0".as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return nada;
        }
        let n = crate::lector::leer(fd, b.as_mut_ptr() as *mut c_void, b.len() as u32);
        crate::lector::cerrar(fd);
        let i = chara as usize * 16;
        if n < 0 || i + 16 > n as usize {
            return nada;
        }
        let v = |o: usize| i32::from_le_bytes([b[i + o], b[i + o + 1], b[i + o + 2], b[i + o + 3]]);
        if v(0) >= 10000 { (v(0), v(4) as f32, v(12)) } else { nada }
    }
}

#[inline(never)]
pub unsafe fn cargar_params(chara: u32) -> Params {
    unsafe {
        let (vida_max, ki_inicial, stocks) = leer_vida(chara);
        let mut ruta = [0u8; 32];
        crate::modelo::ruta_txt(&mut ruta, chara, b"_param.bin");
        let mut b = [0u8; PARAM_LARGO];
        let fd = crate::lector::abrir(ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return Params::por_defecto();
        }
        let n = crate::lector::leer(fd, b.as_mut_ptr() as *mut c_void, b.len() as u32);
        crate::lector::cerrar(fd);
        if n < 1152 {
            return Params::por_defecto();
        }
        let u = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
        let f = |o: usize| f32::from_bits(u(o));
        let mut vel = [0f32; 20];
        for (i, v) in vel.iter_mut().enumerate() {
            *v = f(0x3C0 + i * 4);
        }
        let cortes = if n >= 1536 { leer_cortes(&b[0x480..0x600]) } else { [CorteDef::default(); 10] };
        let mut tec = [Tec::default(); 3];
        if n >= 2176 {
            for (i, t) in tec.iter_mut().enumerate() {
                let s = 0x600;
                *t = Tec {
                    id: i16::from_le_bytes([b[s + 0x18 + i * 2], b[s + 0x19 + i * 2]]),
                    tipo: b[s + 0x13E + i] as i8,
                    ki: u(s + 0x19C + i * 4) as i32 as f32,
                    dano: u(s + 0x184 + i * 4) as i32,
                    vel: f(s + 0x54 + i * 4),
                    giro: f(s + 0x60 + i * 4),
                    tiempo: f(s + 0x24 + i * 4),
                    enfr: f(s + 0x1C0 + i * 4),
                    vel_rush: f(s + 0x1FC + i * 4),
                    pasos: (b[s + 0x159 + i] as i8 as i32).max(1),
                    paso_ropa: match b[s + 0x168 + i] as i8 as i32 {
                        n if n < 0 => (b[s + 0x159 + i] as i8 as i32).max(1) - 1,
                        n => n,
                    },
                    flags_a: u(s + i * 4),
                    flags: u(s + 0x0C + i * 4),
                    sigue: u(s + i * 4) & 0x800 != 0,
                    react: b[s + 0x141 + i] as i8,
                    react_alt: b[s + 0x144 + i] as i8,
                    react_s800: b[s + 0x147 + i] as i8,
                    react_alt_s800: b[s + 0x14A + i] as i8,
                    sonido_golpe: [b[s + 0x153 + i] as i8, b[s + 0x156 + i] as i8],
                    empuje: f(s + 0x16C + i * 4),
                    aterrizaje: b[s + 0x14D + i] as i8,
                    salida: [f(s + 0x1E4 + i * 4), f(s + 0x1F0 + i * 4)],
                    guardia: b[s + 0x150 + i] as i8,
                    dano_guardia: u(s + 0x190 + i * 4) as i32,
                    carga_limite: f(s + 0x1CC + i * 4),
                    carga_escala: f(s + 0x1D8 + i * 4),
                    golpes: ((b[s + 0x93 + i] as i8 as i32).max(1) * (b[s + 0x96 + i] as i8 as i32).max(1)
                        * (b[s + 0x9C + i] as i8 as i32 + 1)).max(1),
                    disparos: (b[s + 0x93 + i] as i8 as i32).max(1),
                    retroceso: u(s + 0x1A8 + i * 4) as i32,
                    drenaje: u(s + 0x1B4 + i * 4) as i32,
                    max_golpes: b[s + 0x9C + i] as i8,
                    intervalo: b[s + 0x9F + i] as i8,
                    partner: {
                        let v = |o: usize| i16::from_le_bytes([b[s + o + i * 2], b[s + o + 1 + i * 2]]);
                        (v(0x208) >= 0).then(|| (v(0x208), v(0x20E), b[s + 0x220 + i] as i8))
                    },
                    nivel: i16::from_le_bytes([b[s + 0x1E + i * 2], b[s + 0x1F + i * 2]]),
                    kind: b[s + 0x13B + i] as i8,
                    esc_escenario: f(s + 0x48 + i * 4),
                    corte_cierre: [(f(s + 0x22C + i * 4) * 30.0) as i32, (f(s + 0x238 + i * 4) * 30.0) as i32],
                    aviso: b[s + 0x229 + i],
                };
            }
        }
        // valores que el juego trata como inválidos (NaN, negativos) caen a los del personaje por defecto
        let ok = |x: f32, def: f32| if x.is_finite() && x > 0.0 { x } else { def };
        let def = Params::por_defecto();
        Params {
            vel,
            angulo58: ok(f(0x3C0 + 0x58), def.angulo58),
            altura: [ok(f(0x3C0 + 0x5C), 4.0) * 10.0, ok(f(0x3C0 + 0x60), 4.0) * 10.0],
            acel_v: [ok(f(0x3C0 + 0x50), def.acel_v[0]), ok(f(0x3C0 + 0x54), def.acel_v[1])],
            ki_mov: [0, 1, 2, 3].map(|i| (u(0x3C0 + 0x64 + i * 4) as i32).max(0)),
            ki_67: (u(0x4C) as i32).max(0),
            cadena67: [b[0x88], b[0x89]],
            tipo_busqueda: b[0x58],
            remate_tec: [0, 1, 2, 3, 4, 5, 6, 7, 8].map(|i| b[0x8F + i]),
            giro: [ok(f(0x3C0 + 0x74), def.giro[0]), ok(f(0x3C0 + 0x78), def.giro[1]), ok(f(0x3C0 + 0x7C), def.giro[2])],
            guia_acel: [0, 1, 2, 3].map(|i| ok(f(0x3C0 + 0x80 + i * 4), def.guia_acel[i])),
            guia_max: [0, 1, 2, 3].map(|i| ok(f(0x3C0 + 0x90 + i * 4), def.guia_max[i])),
            ki_carga: u(0x30) as i32 as f32,
            ki_carga_agua: u(0x34) as i32 as f32,
            mp_carga: ok(f(0x50), 1.9),
            mp_tiempo: ok(f(0x54), 18.0),
            relevo_s: ok(f(0x64), 40.0),
            stocks,
            vida_max,
            ki_inicial,
            blast_seg: u(0x44) as i32,
            ki_regen: u(0x38) as i32,
            ki_regen_lim: u(0x28) as i32,
            ki_recup: u(0x3C) as i32,
            ki_recup_meta: u(0x2C) as i32,
            dano_recibido: ok(f(0x7C), 1.0),
            escala_reaccion: ok(f(0x60), 1.0),
            ki_blast: u(0x100 + 0x0C) as i32 as f32,
            kb_limite: (i16::from_le_bytes([b[0x80], b[0x81]]) as i32).max(1),
            kb_golpe: KiBlastGolpe {
                flags: u16::from_le_bytes([b[0x100], b[0x101]]),
                dano_guardia: u(0x100 + 0x08) as i32,
                empuje: f(0x100 + 0x1C),
                empuje_guardia: f(0x100 + 0x20),
                react: b[0x100 + 0x24] as i8,
                react_s800: b[0x100 + 0x25] as i8,
                react_s4000: b[0x100 + 0x26] as i8,
                react_s200: b[0x100 + 0x27] as i8,
                golpes: b[0x100 + 0x30] as i8,
            },
            kb_tipos: core::array::from_fn(|k| {
                let o = 0x100 + k * 0x34;
                KiBlastTipo {
                    ki: u(o + 0x0C) as i32 as f32,
                    vel: f(o + 0x10),
                    giro: f(o + 0x14),
                    tiempo: f(o + 0x18),
                    dano: u(o + 0x04) as i32,
                    disp: b[o + 0x31] as i8,
                    radio: ok(f(o + 0x28), 1.0),
                    tipo: b[o + 0x02],
                    paleta: b[o + 0x03],
                    golpe: KiBlastGolpe {
                        flags: u16::from_le_bytes([b[o], b[o + 1]]),
                        dano_guardia: u(o + 0x08) as i32,
                        empuje: f(o + 0x1C),
                        empuje_guardia: f(o + 0x20),
                        react: b[o + 0x24] as i8,
                        react_s800: b[o + 0x25] as i8,
                        react_s4000: b[o + 0x26] as i8,
                        react_s200: b[o + 0x27] as i8,
                        golpes: b[o + 0x30] as i8,
                    },
                }
            }),
            kb_limite_b: i16::from_le_bytes([b[0x82], b[0x83]]) as i32,
            flags: u(0x10),
            flags2: u(0x14),
            unk2: b[2] as i8,
            maldad: b[0xC7],
            unk0: u16::from_le_bytes([b[0], b[1]]),
            coste_recuperar: u(0x48) as i32,
            flags3: u(0x18),
            lim_hd: i16::from_le_bytes([b[0x70], b[0x71]]) as i32,
            lim_va: i16::from_le_bytes([b[0x72], b[0x73]]) as i32,
            paso_lado: ok(f(0x68), def.paso_lado),
            paso_atras: ok(f(0x6C), def.paso_atras),
            carga_a: ok(f(0x74), def.carga_a),
            carga_b: ok(f(0x78), def.carga_b),
            remate: [b[0x84], b[0x85], b[0x86], b[0x87]],
            remate_8a: [b[0x8A], b[0x8B], b[0x8C], b[0x8D], b[0x8E]],
            tr_destino: [b[0x98], b[0x99], b[0x9A], b[0x9B]],
            tr_tipo: [b[0xA4], b[0xA5], b[0xA6], b[0xA7]],
            tr_coste: [b[0x9C], b[0x9D], b[0x9E], b[0x9F]],
            tr_seq: [b[0xA0], b[0xA1], b[0xA2], b[0xA3]],
            tr_objeto: [b[0xA8], b[0xA9], b[0xAA], b[0xAB]],
            tr_def: b[0xAC] as i8,
            tr_ad: b[0xAD],
            fu_destino: [b[0xB4], b[0xB5], b[0xB6]],
            fu_coste: [b[0xAE], b[0xAF], b[0xB0]],
            fu_seq: [b[0xB1], b[0xB2], b[0xB3]],
            fu_objeto: [b[0xB7], b[0xB8], b[0xB9]],
            fu_socios: core::array::from_fn(|i| core::array::from_fn(|j| b[0xBA + 4 * i + j])),
            chara,
            cortes,
            tec,
            hab: {
                let mut h = [Hab::default(); 2];
                if n as usize >= PARAM_ATK {
                    let o = PARAM_HAB;
                    for (s, x) in h.iter_mut().enumerate() {
                        // BtlSkill_GetHitCount: +0x3A × +0x3C (al menos 1 cada uno) × (+0x40 + 1)
                        let golpes = ((b[o + 0x3A + s] as i8 as i32).max(1) * (b[o + 0x3C + s] as i8 as i32).max(1)
                            * (b[o + 0x40 + s] as i8 as i32 + 1)).max(1);
                        *x = Hab {
                            id: i16::from_le_bytes([b[o + 0x10 + s * 2], b[o + 0x11 + s * 2]]),
                            flags: u(o + 0x08 + s * 4),
                            secuencia: b[o + 0x64 + s] as i8,
                            barras: b[o + 0x94 + s] as i8,
                            tiempo: f(o + 0xA0 + s * 4),
                            ki: u(o + 0xB0 + s * 4) as i32,
                            tipo_stat: b[o + 0x66 + s] as i8,
                            niveles: [b[o + 0x96 + s] as i8, b[o + 0x9A + s] as i8, b[o + 0x98 + s] as i8,
                                b[o + 0x9C + s] as i8],
                            ranura: s as u8,
                            sub: b[o + 0x62 + s] as i8,
                            react: b[o + 0x68 + s] as i8,
                            react_s800: b[o + 0x6A + s] as i8,
                            sonido: b[o + 0x6C + s],
                            empuje: f(o + 0x74 + s * 4) / golpes as f32,
                            empuje_guardia: f(o + 0x7C + s * 4) / golpes as f32,
                            dano: u(o + 0x84 + s * 4) as i32 / golpes,
                            dano_guardia: u(o + 0x8C + s * 4) as i32 / golpes,
                            max_golpes: b[o + 0x40 + s] as i8,
                            intervalo: b[o + 0x42 + s] as i8,
                            vida: u(o + 0xA8 + s * 4) as i32,
                            suelo: u(o + 0xC0 + s * 4) as i32,
                            ki_carga: u(o + 0xB8 + s * 4) as i32,
                        };
                    }
                }
                h
            },
            con_hab: n as usize >= PARAM_ATK,
            ataques: leer_ataques(),
            atk: {
                let mut a = [AtkRec::default(); ATK_N];
                if n as usize >= PARAM_LARGO {
                    for (i, r) in a.iter_mut().enumerate() {
                        let o = PARAM_ATK + i * 0x30;
                        *r = AtkRec {
                            lanz: b[o + 0x14],
                            lanz_b: b[o + 0x16] as i8,
                            dano: u16::from_le_bytes([b[o + 4], b[o + 5]]),
                            empuje: b[o + 0x12],
                            react: b[o + 0x1B] as i8,
                            flags: u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]),
                            sacudida: b[o + 0x17],
                            sacudida_t: b[o + 0x18],
                            react_b: b[o + 0x1C] as i8,
                            react_d: b[o + 0x1D] as i8,
                            react_e: b[o + 0x1E] as i8,
                            react_c: b[o + 0x1F] as i8,
                            react_sub: b[o + 0x20] as i8,
                            react_f: b[o + 0x21] as i8,
                            react_g: b[o + 0x22] as i8,
                            armadura: b[o + 0x2C] as i8,
                            prioridad: b[o + 0x26] as i8,
                            dano_guardia: u16::from_le_bytes([b[o + 6], b[o + 7]]),
                            empuje_guardia: b[o + 0x13],
                            sacudida_b: b[o + 0x19],
                            sacudida_b_t: b[o + 0x1A],
                            guardia_b: b[o + 0x27] as i8,
                            guardia_c: b[o + 0x28] as i8,
                            guardia_a: b[o + 0x29] as i8,
                            ki_gana: u16::from_le_bytes([b[o + 0x0A], b[o + 0x0B]]),
                            medidor: u16::from_le_bytes([b[o + 0x10], b[o + 0x11]]),
                            guardia_ki: u16::from_le_bytes([b[o + 0x08], b[o + 0x09]]),
                            guardia_sel: b[o + 0x2B] as i8,
                            guardia_e: b[o + 0x2A] as i8,
                            lanz_a: b[o + 0x15] as i8,
                            chispa: b[o + 0x23],
                            sonido: b[o + 0x24],
                            voz: b[o + 0x25],
                            drena: [u16::from_le_bytes([b[o + 0x0C], b[o + 0x0D]]),
                                u16::from_le_bytes([b[o + 0x0E], b[o + 0x0F]])],
                        };
                    }
                }
                a
            },
            con_atk: n as usize >= PARAM_LARGO,
            escalas: Escalas::NEUTRAS,
            objetos: Objetos::NADA,
            originales: Originales::VACIOS,
        }.con_originales()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Accion {
    Neutral,    // 0xB
    Andar,      // 0xD: anim 2 -> 3, capas 4/6 y 5/7
    AndarCerca, // 0xE: anim 8 / 9, capas 0xA / 0xB, mirando al rival
    /// 0xF: 0xC arranque -> 0xD bucle; 0xE frenar; 0x15 media vuelta (las cuatro dentro de la misma acción)
    Dash,
    /// 0x10 / 0x12 despegue (0x1F) y 0x11 / 0x13 en el aire (0x20 subiendo, 0x21 cayendo, 0x22 aterrizaje)
    Salto,
    Subir,      // 0x14: anim 0x2B
    Bajar,      // 0x15: anim 0x2C, aterrizaje 0x2D
    SubidaRapida, // 0x17 (L + cruceta arriba): anim 0x2E -> 0x2F -> 0x30
    BajadaRapida, // 0x18 (L + cruceta abajo): anim 0x31 -> 0x32 -> 0x33
    /// 0x1B atrás, 0x1C izquierda, 0x1D derecha: anim 0x1C..0x1E en el suelo, 0x28..0x2A en el aire
    Paso,
    /// 0x1E: paso adelante, anim 0x1B
    PasoAdelante,
    /// 0x40: previa de un remate (anim 0xDE, BtlAct_Action40): pasado el 60 % sale el remate en cola; al acabar, 0xB.
    PrevioRemate,
    /// 0x20..0x23: paso de desvanecimiento (atrás, izquierda, derecha, hacia el rival), anim 0xF6
    Desvanecer,
    /// 0x24: desaparece y aparece detrás del rival (anim 0xF6, BtlAct_VanishBehindHandler, btl_act_e.c:590)
    Detras,
    /// 0x3B: desvío de ki blasts en la guardia (BtlAct_Action3B, btl_act_c.c:964): anims 0xF9 / 0xFA, flags 0x50 / 0x51
    Desviar3B,
    /// 0x3D: absorción de ki blasts en la guardia (BtlAct_Action3D, btl_act_c.c:1030): 0xF9 -> 0xFA en bucle, flag 0x54
    Absorber3D,
    Guardia,    // 0x38: anim 0xEF (arriba 0xF1, abajo 0xF3)
    Carga,      // 0x37: anim 0x34 -> 0x35 (0x36 solo al llenarse el Max Power, que el test no tiene)
    /// 0x19 dash dirigido al rival / 0x1A dash dragón (L + X): arranque 0x18 / 0x2D, bucle 0x19, fin 0x1A, giro 0x15
    DashDragon,
    /// 0x33: dash en círculo alrededor del rival hasta su espalda (0x2D -> 0x19 en bucle -> 0x1A), desde el dash
    /// dirigido
    DashCircular,
    /// 0x6B..0x6F: un golpe guiado hacia el rival a 1500 km/h (0x67, 0x6A, 0x61, 0x64, 0x5E), desde el dash circular
    GolpeCircular,
    Rush,       // 0x44: anim 0x37 + paso (10 pasos en dos mitades de 5)
    /// 0x67 (○ mantenido + △, condición 95), 0x68 (○ pulsado sin dirección en el combo, máscara 0x1000) y 0x69 (lo
    /// mismo en el paso adelante 0x1E, máscara 0x800): postura de contraataque, anim 0xF7, gasta ki en cada
    /// actualización (BtlAct_Action67to69; cuál de las tres en `postura`). Un golpe contra ella con el resultado 4 de
    /// su guardia (+0x2A del registro) levanta el flag 0x70 (`contra_70`) y sigue lo de `Params::cadena67`.
    Postura67,
    /// 0x6A (BtlAct_Action6A, src/battle/btl_act_a.c): contraataque de la postura, anim 0xF8 saliendo a 1000 km/h
    /// hacia el rival y frenando; con el golpe conectado pone en cola el ataque de tabla 0xA2, que sale pasado el 60 %.
    Contra6A,
    /// 0x41 (BtlAct_Action41, forzada por el flag 0x7D: el Sonic Sway): anims 0x193 / 0x194 / 0x195 por turno, luego
    /// el reposo; cuando el rival deja el combo automático (o acaba su último golpe sin conectar), 0x6A.
    /// 0x42 (BtlAct_Action42): la onda que corta una reacción (LOCKON dos veces, 5000 de vida).
    Onda42,
    Vaiven41,
    /// 0x45 (BtlAct_RushAutoHandler, forzada por el flag 0x7E en el atacante cuyo combo esquivó el Sonic Sway): el
    /// resto del combo (0x37..0x40) a triple velocidad sin pasar por la entrada.
    RushAuto45,
    /// 0x39 (BtlAct_Action39, forzada por el flag 0x7B: el Z Counter, ↑ + □ justo antes del golpe): anim 0xEC y el
    /// ataque de BtlAct_GetEvasionAttack.
    ZCounter39,
    /// 0x3C (BtlAct_Action3C, src/battle/btl_act_c.c): desvío de un ki blast cargado, anim 0xFD con el flag 0x52 (el
    /// ki blast que llega de frente sale devuelto); al acabar, 0xB.
    Desviar3C,
    /// 0x36 (BtlAct_SearchHandler, src/battle/btl_act_c.c): Z-Search, busca al rival perdido de vista con una ventana
    /// (medio ángulo + alcance) que crece en cada actualización; con el rival dentro vuelve a fijarlo y pasa a 0xB.
    Buscar,
    /// 0xBE (BtlAct_DragDown, src/battle/btl_act_h_b.c): arrastra al rival (en 0xBF) hacia abajo a 2000 km/h en el
    /// bucle 0x197; cuando el rival deja la 0xBF, 0x198 -> 0x28 -> 0xB. La fuerza el golpe con la reacción 49
    /// (BtlHit_ApplyHit: flag 0x7F -> BtlAct_CheckForced), p. ej. el registro 0x93 del ataque de tabla 0x9B.
    Arrastre,
    /// 0x35 (BtlAct_VanishDashHandler, src/battle/btl_act_e.c): Z-Burst Dash, desvanecido e invulnerable a 2000 km/h
    /// por el rumbo del stick (0xC -> 0xD en bucle -> 0xE al pararse), 13 actualizaciones o hasta topar de frente con
    /// el rival.
    DashZ,
    /// 0x43: pose de burla (anim 0x185) tras 3 s en neutral, una vez por miembro (BtlAct_Action43).
    Burla,
    /// 0x70..0xAD (menos 0x92, 0x95, 0x99, 0x9B, 0xAB): ataque de la tabla del roster (BtlAct_AttackHandler).
    AtaqueTabla,
    /// 0x2B: desaparece (anim 0x26) y aparece pegado al rival para el ataque de tabla en cola
    /// (BtlAct_VanishAttackHandler).
    DesvAtaque,
    /// 0x2D: aparece detrás del rival y sale el ataque en cola (BtlAct_WarpBehindAttackHandler).
    AparecerDetras,
    /// 0x2E: aparece en el camino del rival, el plazo del ataque por delante (BtlAct_WarpAheadAttackHandler).
    AparecerDelante,
    /// 0x2F / 0x30 (`id`): se desliza en 4 actualizaciones a un punto sobre la posición prevista del rival
    /// (BtlAct_SlideToAttackHandler).
    Deslizar,
    /// 0x31: carrera hacia el rival (anim 0xD en bucle, 0xE al pararse) hasta que el encuentro está más cerca que el
    /// plazo del ataque (BtlAct_RushToAttackHandler).
    CarreraPrevia,
    /// 0x32: salto atrás (anim 0x28) y, a media animación, el ataque en cola (BtlAct_HopBackAttackHandler).
    SaltoAtras,
    /// Reacción a un golpe del oponente con IA (modo agresivo): la lleva la máquina de reacciones de `rival::Rival`
    /// (las mismas acciones 0xBD..0xEA del juego que ya hace el rival) y el bucle principal copia aquí su posición, su
    /// rumbo y su animación (`colocar_reaccion`); al volver a neutral, `retomar`. Mientras tanto la batalla no decide
    /// ni se mueve.
    Reaccion,
    /// 0x34: dash de persecución hacia el rival a 1800 km/h (2200 km/h desvanecido con el bit 20 de los flags del
    /// parámetro), anims 0x23 -> 0x24 en bucle -> 0x25 al topar con él (BtlAct_RushDashHandler).
    DashPersecucion,
    /// 0x46: combo rápido, un golpe por toque de □ (anims 0x3C..0x40 a triple velocidad, contador +0xD64), con los
    /// ataques de tabla 0xAC / 0x9D detrás (BtlAct_RushRapidHandler).
    RushRapido,
    /// 0x47..0x4C: golpe cargado (preparación / carga / golpe)
    Smash,
    /// 0x58: patada desde el dash (0x6B -> 0x6C -> 0x6D)
    /// 0x3A (BtlAct_Action3A, btl_act_c.c:934): media vuelta, anim 0xEE; la pone BtlDecide antes de la guardia, el
    /// combo o el ki blast cuando el rival queda a más de 1.7 rad del frente con el objetivo fijado.
    Girar3A,
    /// 0x3E en vuelo / 0x3F en el suelo (BtlAct_Action3E / Action3F, btl_act_c.c:1070 / :1126): paso de desvío con ○
    /// en el dash (0xF fuera de la frenada) o en el salto; anim 0xFB / 0xFC.
    DesvioPaso,
    PatadaDash,
    /// 0x59: golpe en picado que sale del vuelo (□ mientras sube: 0x6E -> 0x6F -> 0x70)
    Picado,
    /// 0x5E..0x66: remate del combo (preparación / carga / golpe)
    Remate,
    KiBlast,    // 0xAE: anim 0x71 / 0x72
    /// 0xAF: ki blast cargado (0x7B preparación -> 0x7C carga mientras BLAST sigue mantenido -> 0x7D disparo)
    KiBlastCargado,
    /// 0xB0 / 0xB1: ki blast (cargado) durante el dash: 0x77..0x79 / 0x84..0x8C según hacia dónde mira respecto a la
    /// cámara; sigue moviéndose como el dash y al acabar vuelve a él
    KiBlastDash,
    KiBlastDashCargado,
    /// 0xB2 / 0xB3: ki blast (cargado) en el salto o la subida: 0x7A / 0x8D..0x8F, quieto en el aire y apuntando hacia
    /// abajo
    KiBlastSalto,
    KiBlastSaltoCargado,
    /// 0xB4 / 0xB5 / 0xB6: agarre (0x94 -> 0x95, roto 0x9D; 0xB6 gigante 0x186 -> 0x187), BtlAct_GrabDash; la variante
    /// va en `id` (0xB5 sigue al rival en rumbo)
    Agarre,
    /// 0x5A..0x5D: ataque desvanecido (Vanishing Attack) tras un golpe que manda al rival volando: desaparece,
    /// reaparece
    /// delante de él en su trayectoria y golpea (0x5F / 0x62 / 0x65 / 0x68 -> +2), BtlAct_SmashVanishHandler.
    AtaqueDesv,
    /// 0x53..0x57: golpe cargado desde el dash dirigido (Dragon Smash): se lanza contra el rival gastando ki mientras
    /// carga (0x65 / 0x68 / 0x5F / 0x62 / 0x5C -> +1 carga -> +2 golpe), BtlAct_DashSmashHandler.
    DashSmash,
    /// Técnica de las ranuras 2..4 (acciones 0x105..0x126): ver `Fase`.
    Tecnica,
    /// 0xEC (subir de forma: 0x177 -> 0x178 en bucle -> 0x179) / 0xED (volver a la base: 0x18F -> 0x190 -> 0x191).
    /// Mientras dura, el tiempo del resto está parado (BtlActChange_SetFlags: hit-stop de nivel 2, flag 0x125).
    Transformacion,
    /// 0xF3..0xF8: el relevo de un equipo (relevo.rs). Para el tiempo como la transformación.
    Relevo,
    /// 0xFD..0x102: habilidad (Blast 1) de la ranura 0 / 1 con L + O / L + arriba + O (BtlAct_SkillBasic,
    /// BtlAct_SkillTeleport, BtlAct_SkillInstant; btl_act_h_b.c).
    Habilidad,
    /// 0xCA: repelido por la guardia del rival (flag 0x6F -> BtlAct_CheckForced; BtlAct_HitStaggerHandler, anim
    /// 0xDF): quieto hasta que acaba la animación y luego BtlAct_GetIdleFollowUp.
    Repelido,
    /// 0xFA (BtlAct_ClashBlowsHandler, src/battle/btl_act_e.c:1338; forzada por el flag 0x61 de BtlHit_CheckClash):
    /// choque B, los dos se intercambian golpes (0x173 / 0x174 en bucle) machacando direcciones; ganador 0x175 -> 0xB,
    /// perdedor 0x176 -> 0xD5. La secuencia de los dos la lleva `choque::Choque` (BtlClash_UpdateB).
    ChoqueGolpes,
    /// 0xFB (BtlAct_ClashVanishHandler, btl_act_e.c:1466; flag 0x62): principio del choque C, desvanecido 0xF6 y 7
    /// actualizaciones después 0xFC.
    ChoqueDesv,
    /// 0xFC (BtlAct_ClashExchangeHandler, btl_act_e.c:1502): un intercambio del choque C (aviso de botón).
    ChoqueIntercambio,
    /// 0x104 (BtlAct_ClashLostHandler, btl_act_f.c:3076): perdió el choque de rayos: 0x172 con el tiempo parado para el
    /// otro y, al acabar, la caída 0xD9. Sin el cambio al modelo roto (BtlChange_RequestChara con la variante 1).
    ChoquePierde,
}

/// Fases de una técnica (BtlAct_SuperBeamHandler / UltimateStartHandler). Animaciones de la ranura:
/// base = 0x105 + (ranura - 2) * 0x22; +0 inicio, +1 carga, +2 disparo, +3 disparo en bucle, +6 final.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fase {
    Pose,     // 0x105 (solo Ultimate): anim 0x16B
    Inicio,   // +0
    Carga,    // +1 en bucle
    Disparo,  // +2: el proyectil sale en el evento FIRE (atributo 0x400)
    Rayo,     // +3 en bucle mientras dura el rayo
    Rayo2,    // tipo 1 (BtlAct_SuperLongBeamHandler): +4 y +5 en bucle hasta el flag 0xA9
    Final,    // +6
    RushPrep, // rush: +1 quieto (hit-stop de nivel 2)
    RushIda,  // rush: +2 -> +3 hacia el rival a la velocidad del rush (tipo 10: +2 en el sitio)
    /// 0x130..0x132 (BtlAct_ClashStruggleHandler, btl_act_f.c:2975; forzada por el flag 0xAA de EftDet_ClashPass):
    /// su rayo contra el del rival, machacando direcciones. La secuencia la lleva `choque::Choque`.
    Choque,
    /// rush que conectó: cadena del atacante +0x17 + paso, `pasos` animaciones (BtlAct_SuperRushSequenceHandler)
    Secuencia,
    /// 0x12A..0x12C (BtlAct_SuperRushFinishHandler): la técnica atrapó al rival sin secuencia (flag 0x73, reacciones
    /// 0x1D / 0x1E): +0x15 una vez, quieto; el rival, en `RAccion::Capturado`.
    Cierre,
}

/// Acción pedida (la cola de BtlAct_SetQueue, una sola entrada) con lo que su fase "entrar" necesita.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Pedido {
    Neutral,
    /// 0x11 por BtlDecide_Common bit 0: el salto en su animación de caída.
    Caer,
    /// Paso de desvanecimiento de una esquiva (flags 0x74 / 0x75 / 0x76 -> 0x21 / 0x22 / 0x20; dirección 0..2 como
    /// `Desvanecer`) y si lleva el flag 0x78 (no sigue al rival).
    EsquivaPaso(u8, bool),
    /// Flag 0x7C: el ataque de BtlAct_GetEvasionAttack (BtlDecide_QueueAttack).
    EsquivaPagada,
    /// Flag 0x77: el ataque 0x79 de la habilidad 0x37 (BtlAct_CheckForced; 0x7A en los escenarios 4 y 27).
    EsquivaAtaque,
    Vaiven41,
    RushAuto45,
    ZCounter39,
    /// Entrada 46 (doble toque de LOCKON en una reacción, BtlDecide_Main(0x10000000)): 0x42.
    Onda42,
    /// Flag 0x79 (BtlHit_CheckThrowBreak): 0xBD, tambaleo en el sitio con la anim 0x9C.
    RupturaAgarre,
    /// postura 0x67 / 0x68 / 0x69
    Postura(u16),
    Contra6A,
    /// acción 0x40 sin remate en cola (la de la postura 0x69 con la entrada 1 de +0x88 a 5)
    Accion40,
    Desviar3C,
    DashZ,
    Buscar,
    /// forma rápida (0x115..0x11A) de la técnica de la ranura 2 / 3, el remate de técnica del combo en Max Power
    TecnicaRapida(usize),
    /// la técnica que esperaba detrás del paso atrás 0x1B
    Tecnica(usize),
    Burla,
    /// ataque de tabla (acción 0x70..0xAD) ya preparado en `atk_sig`
    AtaqueTabla(u16),
    /// acción previa de un ataque de tabla (BtlDecide_QueueAttack): (previa, segunda previa o 0, ataque)
    Previa(u16, u16, u16),
    DashPersecucion,
    RushRapido,
    Andar,
    Dash,
    /// true: desde el dash (acción 0x12: velocidad tipo 4, altura 1)
    Salto(bool),
    Subir,
    Bajar,
    Guardia,
    Carga,
    Rush,
    KiBlast,
    KiBlastCargado,
    /// 0xB0 (false) / 0xB1 (true)
    KiBlastDash(bool),
    /// 0xB2 (false) / 0xB3 (true)
    KiBlastSalto(bool),
    /// id de acción 0x47..0x4C
    Smash(u16),
    /// id de acción 0x5E..0x66
    Remate(u16),
    Agarre,
    /// 0 atrás, 1 izquierda, 2 derecha
    Paso(u8),
    PasoAdelante,
    /// 0x1F: el paso adelante del 5.º golpe del combo (flags2 & 2 + ✕), con los ataques de tabla 0x8F / 0x8D / 0x8E.
    PasoAdelante1F,
    /// 0x40 con el remate que sale detrás (BtlDecide_Attack: SetQueue(0, 0x40), SetQueue(1, remate)).
    PrevioRemate(u16),
    /// 0 atrás, 1 izquierda, 2 derecha, 3 hacia el rival
    Desvanecer(u8),
    /// 0x24 (BtlDecide_Main 0x40000)
    Detras,
    /// 0x3B (BtlDecide_Main 0x1000000 en la guardia)
    Desviar3B,
    /// 0x3D: absorción de ki blasts en la guardia (BtlAct_Action3D, btl_act_c.c:1030): 0xF9 -> 0xFA en bucle, flag 0x54
    Absorber3D,
    PatadaDash,
    Picado,
    /// 0x3A con la acción que la pidió en la cola
    Girar3A,
    /// 0x3E (true, desde el dash) / 0x3F (false, desde el salto)
    DesvioPaso(bool),
    /// true: dirigido al rival (0x19); false: libre (0x1A)
    DashDragon(bool),
    DashCircular,
    /// id de acción 0x6B..0x6F
    GolpeCircular(u16),
    /// id de acción 0x5A..0x5D
    AtaqueDesv(u16),
    /// id de acción 0x53..0x57
    DashSmash(u16),
    /// 0xB6: lanzamiento gigante (Giant Throw)
    AgarreGigante,
    AgarreDash,
    /// Habilidad de la ranura 0 / 1 (BtlAct_CheckSkillInput -> BtlAct_GetSkillAction).
    Habilidad(u8),
    /// Choques: 0xFA / 0xFB (flags 0x61 / 0x62, BtlAct_CheckForced) y 0xFC (desde 0xFB o con el flag 0xC5).
    Choque(u16),
}

/// Lo que las ranuras de efectos (efectos/tecnicas.rs, `Ranuras::paso_con_batalla`) le dicen a la técnica en curso,
/// en coordenadas del port. Con `hay[r]` (ranura con efecto de clase 0) la carga acaba con la flag 0xA7, el bucle de
/// disparo con la 0xA8 y el rayo que golpea es el registro de golpe del efecto (cabeza, cola, radio = radio × anchura
/// de estela); sin él, todo como antes (una vuelta de la animación de carga, el rayo propio de radio 0.22).
#[derive(Clone, Copy, Default)]
pub struct EfeTec {
    pub hay: [bool; 5],
    /// Ranuras con línea de tiempo (cualquier clase de efecto con paquete): EftTechEvtTask_Draw (eft_k.c:771) levanta
    /// la 0xA7 a los EftShot_GetLeadTime pasos del START sin mirar la clase; las de rush (sub 5) no la cuentan.
    pub cuenta: [bool; 5],
    /// Ranuras con efecto de clase 9 cargado (EftRushShot, efectos/rush.rs): el efecto dibuja el proyectil y el
    /// cilindro sustituto sobra.
    pub proyectil: [bool; 5],
    /// El disparo de clase 9 ha perdido contra otro disparo (combate/lucha.rs): el de la batalla acaba también.
    pub bola_cae: bool,
    /// EftRec_GetDefClass de cada ranura: 3 los rayos que barren, 2 los anillos de disparos, 0 los demás (efectos/agua_fx.rs).
    pub calla: [u8; 5],
    /// Flag 0xA7 del luchador (fin de la carga).
    pub a7: bool,
    /// Flag 0xA8 (fin del rayo): la consume el bucle de disparo.
    pub a8: bool,
    /// Sonido de la habilidad en curso que pide su efecto en este paso (EftShot_PlayFireSound: 0, 1 o 2).
    pub son_hab: Option<u8>,
    /// Flag 0xA9 (fin del anillo de disparos, EftRingShot_Term): la consume el segundo bucle de las técnicas de tipo 1.
    pub a9: bool,
    /// BtlColl_GetHitDir cuando no manda la velocidad del disparo: rumbo del golpe de un volumen quieto (de él al nodo 3
    /// del rival; justo encima, el rumbo 0 del juego) y si va del atacante al rival (BtlSuper_GetHitDirKind 3).
    pub rumbo_golpe: Option<f32>,
    pub desde_atacante: bool,
    /// Actualizaciones que faltan para que la acción vea 0xA7 / 0xA8 / 0xA9 recién levantadas (0: ninguna): los pone el
    /// final de una actualización y se ven a la segunda (medido en t12, t13 y t39).
    pub espera: [u8; 3],
    /// El disparo de la ranura en curso lleva un modelo que no se dibuja (clases 6 y 8): sale el cilindro sustituto.
    pub sin_modelo: bool,
    /// Su registro no toca el escenario (EFT_HIT_FLAG_NEVER, clase 3).
    pub atraviesa: bool,
    /// Su golpe no es el fuerte (EFT_HIT_FLAG_NO_LAST, clase 8 variante 0).
    pub flojo: bool,
    /// Registro de golpe del último paso del efecto: cabeza, cola, radio.
    pub rayo: Option<([f32; 3], [f32; 3], f32)>,
    /// Salida de la pasada de golpes (EftJTask.hit / pos): (golpeó a un luchador, punto donde queda la cabeza).
    pub resultado: Option<(bool, [f32; 3])>,
    /// La boca del rayo de forma 1 (EftBlast_AddHit: cápsula de la boca a la cabeza); None en los de dos esferas.
    pub boca: Option<[f32; 3]>,
    /// El resultado del paso acaba el disparo (EftHit_CalcResult con el bit 4: 5 al tocar el escenario, salir de su
    /// radio o agotar los golpes; 4 en los de un golpe): EftJTask.hit & 4.
    pub fin: bool,
    /// Flag 0x20 de la definición (EftHit_HasDefFlag20): agotar los golpes no acaba el disparo.
    pub sigue: bool,
    /// Ki blasts (EftKiBlast, efectos/kiblast.rs): ¿hay conjunto para la lista 1 (tipo 0) / 2 (los demás)?
    pub kb_hay: [bool; 2],
    /// Disparos de ki blast de este cuadro para el efecto (BtlFx_FireKiBlast → EftKiBlast_Fire), por hueco.
    pub kb_lanz: [Option<LanzKb>; 4],
    /// Registro de golpe del último paso del efecto por hueco: (serie, posición, anterior, radio), coordenadas del
    /// port.
    pub kb_reg: [Option<(u16, [f32; 3], [f32; 3], f32)>; 4],
    /// Salida de la pasada de golpes por hueco (EFT_R_HIT_END): (serie, punto donde acaba, golpeó a un luchador).
    pub kb_res: [Option<(u16, [f32; 3], ResKb)>; 4],
    /// Tipos de ki blast con modelo propio (efectos/kb_sueltos.rs), un bit por tipo; huecos cuya bomba ya explotó.
    pub kb_sueltos: u8,
    pub kb_explota: u8,
    /// Huecos de bombas que perdieron un choque contra otro disparo.
    pub kb_choco: u8,
    /// Empieza a cargar un ki blast (petición 0x17) y lo sigue cargando (flag 0x8E).
    pub kb_carga: Option<CargaKb>,
    pub kb_cargando: bool,
    /// Acaba de absorber un disparo (petición 0x37); su agarre está robando energía (0x38).
    pub come: bool,
    pub chupa: bool,
    /// Altura del luchador (unidades del juego) y dónde está su rival (BtlCharApi_GetPos), para esos efectos.
    pub kb_altura: f32,
    pub kb_rival: Option<[f32; 3]>,
    /// Ranuras con efecto de clase 1 (EftVolley, efectos/volea.rs): sus proyectiles los crea y mueve el efecto, la
    /// técnica no dispara el suyo.
    pub rafaga: [bool; 5],
    /// Registros de golpe del último paso de los proyectiles de la ráfaga (EftBlastObj_AddHit); la pasada de golpes
    /// los consume.
    pub vol_reg: [Option<RegVol>; 30],
    /// Salida de la pasada de golpes por proyectil: (serie, punto, 0 escenario / 1 golpeó a un luchador / 2 lo paró su
    /// guardia).
    pub vol_res: [Option<(u16, [f32; 3], u8)>; 30],
    /// La técnica de `vol_res` es de varios golpes (`Tec::max_golpes` > 0).
    pub varios: bool,
    /// La carrera de una carga corporal (clase 7) tocó al rival: para su efecto.
    pub golpe_cuerpo: bool,
}

impl EfeTec {
    /// Al empezar una actualización: los flags del efecto que ya toca ver.
    fn llegan_flags(&mut self) {
        for (e, f) in self.espera.iter_mut().zip([&mut self.a7, &mut self.a8, &mut self.a9]) {
            if *e > 0 {
                *e -= 1;
                *f |= *e == 0;
            }
        }
    }
}

/// Registro de golpe de un proyectil de la ráfaga (clase 1), coordenadas del port: dos esferas de radio `radio` en la
/// posición y la anterior; `ultimo`: el último golpe de la técnica (EFT_HIT_FLAG_LAST).
#[derive(Clone, Copy, Debug, Default)]
pub struct RegVol {
    pub serie: u16,
    pub pos: [f32; 3],
    pub prev: [f32; 3],
    /// Velocidad con que se creó (pose.vel): el rumbo de su golpe.
    pub vel: [f32; 3],
    pub radio: f32,
    pub ultimo: bool,
    /// Registro de cápsulas (rec->type 1): al tocar el escenario sacude las cámaras.
    pub capsulas: bool,
    /// Cápsulas desde este punto en vez de esferas (el rayo que barre).
    pub boca: Option<[f32; 3]>,
    /// volea::NO_ESCENARIO | NO_LUCHADOR | VARIOS. Con NO_LUCHADOR (EFT_HIT_FLAG_NO_MODE1) sigue sujeto por su dueño.
    pub modo: u8,
}

/// Un disparo de ki blast para el efecto (los campos de EftRArg que usa EftKiBlast), en coordenadas y unidades del
/// port; efectos/kiblast.rs los pasa a las del juego.
#[derive(Clone, Copy, Debug)]
pub struct LanzKb {
    pub serie: u16,
    /// Dirección de salida (unitaria, coordenadas del port).
    pub dir: [f32; 3],
    /// Nodo del modelo del evento de disparo.
    pub nodo: u32,
    /// Registro de ki blast: tipo (+0x02), vida (s), velocidad (×10 km/h), giro (°/s), radio (+0x28, juego).
    pub tipo: u8,
    pub tiempo: f32,
    pub vel: f32,
    pub giro: f32,
    pub radio: f32,
    /// BtlKiBlast_GetCurrentKind: el nivel con el que choca contra otro ki blast.
    pub nivel: u8,
    /// BtlKiBlastData +0x03 (BtlKiBlast_GetUnk3): el color de un disco.
    pub paleta: u8,
}

/// Un ki blast que se empieza a cargar: el nodo del evento de su animación de disparo y el tipo de su registro.
#[derive(Clone, Copy, Debug)]
pub struct CargaKb {
    pub nodo: u32,
    pub tipo: u8,
    pub paleta: u8,
}

/// Un disparo en vuelo: ki blast (esfera) o rayo de técnica (de la mano a la cabeza).
#[derive(Clone, Copy)]
pub struct Proyectil {
    pub cola: [f32; 3],
    pub cabeza: [f32; 3],
    dir: [f32; 3],
    vel: f32,
    giro: f32,
    vida: f32,
    /// Pasos que lleva quieto en la mano: el disparo nace en la actualización del evento y anda desde la segunda
    /// (EftBlastObj.delay; en el efecto de las demás clases ya va dentro).
    espera: u8,
    pub rayo: bool,
    pub radio: f32,
    pub golpe: bool,
    dano: i32,
    /// Ranura de la técnica que lo disparó (2..4), 0 = ki blast.
    ranura: u8,
    /// Técnica que agarra (Tec::es_agarre) y técnica que no se puede parar (flags bit 1).
    agarra: bool,
    imparable: bool,
    /// Técnicas: daño a la guardia de un golpe (`dano` es el de un golpe; `Batalla::dano_tecnica`).
    dano_guardia: i32,
    /// Tipo de ki blast (BtlKiBlastData, 0 normal, 1..3 cargado); 0 en las técnicas.
    kb: u8,
    /// Rayo que tocó el escenario: se queda cortado en el punto de contacto mientras dure.
    parado: bool,
    /// Ki blast que vuela con el efecto (EftKiBlast): posición, anterior y radio salen de su registro de golpe.
    efecto: bool,
    /// Número de serie del disparo (empareja el registro y el resultado del efecto con este hueco).
    serie: u16,
    /// El ki blast con efecto ya tuvo registro: si deja de tenerlo, el efecto acabó y el disparo también.
    visto: bool,
    /// Lo mismo, y no se borra al desviarlo.
    golpe_visto: bool,
    /// Desviado o devuelto (EftKiBlast_Turn, eft_r.c:1070): ahora es del rival y golpea a quien lo disparó. Si lo
    /// vuelven a devolver cambia otra vez.
    ajeno: bool,
    /// Tipo 2..5 llevado por efectos/kb_sueltos.rs (0: los demás).
    suelto: u8,
    /// Ya no golpea a nadie: una bomba que ya lo hizo, o una bomba o un disco que desviaron (EftHit_CanHit).
    inofensivo: bool,
    /// EFT_KIBLAST_DEFLECTED: ya no persigue, y un desvío más no le hace nada.
    desviado: bool,
    /// Disparos entre los que se reparte el daño del registro (`Batalla::n_disparos`).
    partes: u8,
    /// Su vida al salir (EftRArg.life: el devuelto la empieza otra vez).
    vida0: f32,
    /// Rayo de varios golpes (`Tec::max_golpes` / `Tec::intervalo`): golpes dados (EftHitTask.hitCount) y
    /// actualizaciones en contacto desde el último (countA).
    max_golpes: i8,
    intervalo: i8,
    n_golpes: i8,
    contacto: i8,
    /// EftHit_GetScale: contra el escenario el disparo lleva esta parte de su radio (0.1 un ki blast, +0x48 una
    /// técnica).
    esc_escenario: f32,
}

/// Lo que un ki blast ha hecho sin golpear a nadie, para su sonido (combate/sonidos.rs).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SonKb {
    /// Desviado o devuelto por el rival (`rival`) o por el propio luchador; su tipo de ki blast. `rebota`: por la
    /// habilidad 0x80 en Max Power, sin voz (t21/09).
    Gira { kb: u8, devuelto: bool, rival: bool, rebota: bool },
    /// Tocó el escenario aquí.
    Pared { kb: u8, pos: [f32; 3] },
    /// El disparo de la técnica de esta ranura tocó el escenario aquí (BtlColl_PlayContactSound).
    ParedTec { ranura: u8, pos: [f32; 3] },
}

/// Lo que la pasada de golpes devuelve al efecto de un ki blast (EftHit_SetTaskFlag).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ResKb {
    /// Tocó el escenario: acaba.
    Escenario,
    /// Golpe o guardia: acaba.
    Luchador,
    /// Se lo comió (EFT_TASK_ABSORBED): acaba sin explosión.
    Absorbido,
    /// Un objeto, una bomba o un disco tocó el escenario; la normal del triángulo.
    Rebote([f32; 3]),
    /// EFT_R_HIT_DEFLECT, o REFLECT (true): sale hacia esa dirección (port) y cambia de dueño.
    Girado([f32; 3], bool),
}

/// `Batalla::respuesta_kb`.
enum Respuesta {
    Golpe,
    /// Desviado otra vez: el ki blast no se entera.
    Nada,
    /// Desviado, o devuelto (true).
    Gira(bool),
}

/// El luchador de esta batalla como blanco de sus propios ki blasts, cuando el rival se los desvía o se los devuelve.
/// Lo pone el bucle principal mientras vuele alguno (`Batalla::hay_ajenos`).
#[derive(Clone, Copy)]
pub struct Propio {
    /// Dónde está, si su batalla no lo sigue (el oponente con IA mientras reacciona).
    pub donde: Option<[f32; 3]>,
    pub pos: [f32; 3],
    pub pecho: [f32; 3],
    pub yaw: f32,
    pub anim: usize,
    pub golpeable: bool,
    /// Como `rival_rebota`, `rival_desvia` y `rival_refleja`, de él.
    pub rebota: bool,
    pub desvia: bool,
    pub refleja: bool,
    /// Las esferas de su cuerpo en su pose (`n` a 0: el cilindro).
    pub esferas: [[f32; 4]; 32],
    pub n: usize,
}

const PROPIO0: Propio = Propio { donde: None, pos: [0.0; 3], pecho: [0.0; 3], yaw: 0.0, anim: 0, golpeable: false,
    rebota: false, desvia: false, refleja: false, esferas: [[0.0; 4]; 32], n: 0 };

/// Vec3_RotateAxis (0x122698; Rodrigues, el eje unitario).
fn girar_eje(v: [f32; 3], e: [f32; 3], a: f32) -> [f32; 3] {
    let (c, s) = (cos(a), sin(a));
    let k = (e[0] * v[0] + e[1] * v[1] + e[2] * v[2]) * (1.0 - c);
    [v[0] * c + (e[1] * v[2] - e[2] * v[1]) * s + e[0] * k, v[1] * c + (e[2] * v[0] - e[0] * v[2]) * s + e[1] * k,
        v[2] * c + (e[0] * v[1] - e[1] * v[0]) * s + e[2] * k]
}

impl Proyectil {
    /// EftHit_CalcResult de un disparo que golpea: acaba (bit 4) cuando ya dio más de `max_golpes` golpes, o con el
    /// primero si es de un golpe (salvo con el flag 0x20 de la definición, `EfeTec::sigue`).
    fn agotado(&self) -> bool {
        self.n_golpes > self.max_golpes.max(0)
    }
}

impl Accion {
    #[inline(never)]
    pub fn nombre(self) -> &'static str {
        match self {
            Accion::Neutral => "Neutral (0xB)",
            Accion::Andar => "Andar (0xD)",
            Accion::AndarCerca => "Andar cerca (0xE)",
            Accion::Dash => "Dash (0xF)",
            Accion::Salto => "Salto (0x10..0x13)",
            Accion::Subir => "Subir (0x14)",
            Accion::Bajar => "Bajar (0x15)",
            Accion::SubidaRapida => "Subida rapida (0x17)",
            Accion::BajadaRapida => "Bajada rapida (0x18)",
            Accion::Paso => "Paso (0x1B..0x1D)",
            Accion::PasoAdelante => "Paso adelante (0x1E / 0x1F)",
            Accion::PrevioRemate => "Previa del remate (0x40)",
            Accion::Desvanecer => "Desvanecer (0x20..0x23)",
            Accion::Detras => "Desvanecer detras del rival (0x24)",
            Accion::Desviar3B => "Desvio de ki blasts en la guardia (0x3B)",
            Accion::Absorber3D => "Absorcion de ki blasts en la guardia (0x3D)",
            Accion::Guardia => "Guardia (0x38)",
            Accion::Carga => "Carga de ki (0x37)",
            Accion::DashDragon => "Dash dragon (0x19 / 0x1A)",
            Accion::DashCircular => "Dash circular (0x33)",
            Accion::GolpeCircular => "Golpe del dash circular (0x6B..0x6F)",
            Accion::Rush => "Combo (0x44)",
            Accion::Postura67 => "Postura (0x67..0x69)",
            Accion::Contra6A => "Contraataque (0x6A)",
            Accion::Vaiven41 => "Sonic Sway (0x41)",
            Accion::Onda42 => "Onda (0x42)",
            Accion::RushAuto45 => "Combo automatico (0x45)",
            Accion::ZCounter39 => "Z Counter (0x39)",
            Accion::Desviar3C => "Desvio de ki blast (0x3C)",
            Accion::DashZ => "Z-Burst Dash (0x35)",
            Accion::Arrastre => "Arrastre hacia abajo (0xBE)",
            Accion::Buscar => "Busqueda (0x36)",
            Accion::Burla => "Burla (0x43)",
            Accion::AtaqueTabla => "Ataque de tabla (0x70..0xAD)",
            Accion::DesvAtaque => "Desvanecimiento al ataque (0x2B)",
            Accion::AparecerDetras => "Aparecer detras (0x2D)",
            Accion::AparecerDelante => "Aparecer delante (0x2E)",
            Accion::Deslizar => "Deslizarse al ataque (0x2F / 0x30)",
            Accion::CarreraPrevia => "Carrera al ataque (0x31)",
            Accion::SaltoAtras => "Salto atras al ataque (0x32)",
            Accion::Reaccion => "Reaccion a un golpe",
            Accion::DashPersecucion => "Dash de persecucion (0x34)",
            Accion::RushRapido => "Combo rapido (0x46)",
            Accion::Smash => "Golpe cargado (0x47..0x4C)",
            Accion::PatadaDash => "Patada del dash (0x58)",
            Accion::Girar3A => "Media vuelta (0x3A)",
            Accion::DesvioPaso => "Paso de desvio (0x3E / 0x3F)",
            Accion::Picado => "Golpe en picado (0x59)",
            Accion::AtaqueDesv => "Ataque desvanecido (0x5A..0x5D)",
            Accion::DashSmash => "Golpe desde el dash (0x53..0x57)",
            Accion::Remate => "Remate (0x5E..0x66)",
            Accion::KiBlast => "Ki blast (0xAE)",
            Accion::KiBlastCargado => "Ki blast cargado (0xAF)",
            Accion::KiBlastDash => "Ki blast en el dash (0xB0)",
            Accion::KiBlastDashCargado => "Ki blast cargado en el dash (0xB1)",
            Accion::KiBlastSalto => "Ki blast en el salto (0xB2)",
            Accion::KiBlastSaltoCargado => "Ki blast cargado en el salto (0xB3)",
            Accion::Agarre => "Agarre (0xB4)",
            Accion::Repelido => "Repelido (0xCA)",
            Accion::ChoqueGolpes => "Choque de golpes (0xFA)",
            Accion::ChoqueDesv => "Choque, desvanecido (0xFB)",
            Accion::ChoqueIntercambio => "Choque, intercambio (0xFC)",
            Accion::ChoquePierde => "Choque de rayos perdido (0x104)",
            Accion::Tecnica => "Tecnica (0x105..)",
            Accion::Transformacion => "Cambio de forma (0xEC..0xF2)",
            Accion::Relevo => "Relevo (0xF3..0xF8)",
            Accion::Habilidad => "Habilidad (0xFD..0x102)",
        }
    }
}

/// Lo que pide el aviso de una técnica (`Batalla::paso_aviso`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AvisoTec {
    /// Dirección (0 ↑, 1 ↓, 2 ←, 3 →) con RUSH.
    Direccion(u8),
    /// Soltar BLAST (flag 0xA2: las cargables).
    Soltar,
    /// Pulsar BLAST (flag 0xA3: las de disparos repetidos).
    Blast,
}

/// gBtlChars->promptRows[..].buttons (archivo 2 del AFS, tabla 9, byte +2 de cada fila de 0x14).
const AVISOS_TEC: [u8; 19] = [0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 3, 2, 1, 0, 1, 0, 0, 0];

/// Entrada ya traducida a los botones del juego (asignación PSP en Docs/controles_psp.md). Los bits de comando del
/// juego (BtlInput_BuildCommands: toque, mantener 6, doble toque...) se sacan aquí del historial de estos botones.
#[derive(Default, Clone, Copy)]
pub struct Entrada {
    pub sx: f32, // -1 izquierda .. 1 derecha
    pub sy: f32, // -1 arriba (adelante) .. 1 abajo
    pub dash: bool,     // X (DASH)
    pub guardia: bool,  // O (GUARD)
    pub carga: bool,    // L (= L2, CHARGE): carga de ki y modificador de técnicas
    pub subir: bool,    // cruceta arriba (= R1, ASCEND)
    pub bajar: bool,    // cruceta abajo (= R2, DESCEND)
    pub rush: bool,     // cuadrado mantenido (RUSH)
    pub blast: bool,    // triangulo mantenido (BLAST)
    pub blast_p: bool,  // triangulo pulsado (remates; el ki blast sale al soltarlo: BTLC 89)
    pub fijar_p: bool,  // R (= L1, LOCKON): fijar / soltar objetivo
    /// SELECT (= R3) soltado menos de 13 actualizaciones después de pulsarlo (condiciones 99..103); la dirección es la
    /// que sigue mantenida al soltarlo.
    pub transformar_p: bool,
    /// R3 mantenido doce actualizaciones (condiciones 104..106).
    pub fusion_p: bool,
    /// L + SELECT (= L3 + R3, condición 107): el relevo de un equipo.
    pub relevo_p: bool,
    /// Cruceta ← / → (= stick derecho, bits 25 / 26): a quién traería el relevo.
    pub miembro: i8,
    /// SELECT + cruceta ← o → (= SELECT, BTLB 0x800000): la distancia siguiente de la cámara.
    pub camara_p: bool,
}

impl Entrada {
    /// Lo que deja pasar BtlInput_Fetch con BATTLE_FLAG_READY (los 2 s del «Ready»; máscaras 0x008F18F3 y 0x3C010011 de
    /// btl_input.h:82): moverse, el dash, la guardia, subir y bajar. Ni golpes, ni ki, ni carga, ni cambios.
    pub fn de_ready(self) -> Entrada {
        Entrada { sx: self.sx, sy: self.sy, dash: self.dash, guardia: self.guardia, subir: self.subir, bajar: self.bajar,
            camara_p: self.camara_p,
            ..Entrada::default() }
    }
}

/// Órdenes de la secuencia de choque (`choque::Choque`, BtlClash_UpdateB / UpdateC) al luchador, que las lee en su
/// siguiente actualización: flags 0xBF / 0xC0 (gana / pierde el choque B), 0xC5 (otro intercambio), 0xC6 (fin), 0xC7 /
/// 0xC8 (gana / pierde el choque C).
pub const CH_GANA_B: u8 = 1;
pub const CH_PIERDE_B: u8 = 2;
pub const CH_OTRA: u8 = 4;
pub const CH_FIN: u8 = 8;
pub const CH_GANA_C: u8 = 0x10;
pub const CH_PIERDE_C: u8 = 0x20;
/// Choque de rayos: held flags 0xC3 (gana o se queda sin rival) y 0xC2 (pierde).
pub const CH_GANA_A: u8 = 0x40;
pub const CH_PIERDE_A: u8 = 0x80;

/// Lo que cada luchador lleva de los choques (acciones 0xFA..0xFC, src/battle/btl_act_e.c; campos del luchador del
/// juego entre paréntesis). Lo escribe la acción y lo lee / escribe la secuencia de los dos (`choque::Choque`).
#[derive(Clone, Copy, Debug)]
pub struct LuchadorChoque {
    /// clashCountB (+0xE50): golpes del choque B / puntos del choque C (BtlAct_CountAndMarkOpponent). El +0xD4C que esa
    /// función pone al rival no lo lee nada portado.
    pub cuenta: i32,
    /// work[2] de 0xFA: ki de más para el ganador si venía de una técnica; work[0] & 1: venía de una técnica.
    pub bono: i32,
    pub tec: bool,
    /// actionFrame de la acción de choque (actualizaciones desde que empezó).
    pub t: u32,
    /// work[2] de 0xFB / 0xFC: cuenta del desvanecido y espera antes de lanzarse.
    pub espera: i32,
    /// +0xE54: intercambios seguidos (elige la animación 0x4C / 0x3B / 0x4F / 0x40).
    pub e54: i32,
    /// +0xE58: actualización en que pulsó el botón pedido (-1 nada, -2 botón equivocado).
    pub e58: i32,
    /// Órdenes de la secuencia (`CH_*`), pendientes hasta la siguiente actualización del luchador.
    pub orden: u8,
    /// Flag 0xC4: en 0xFC, la animación del golpe pasó del 70 %.
    pub c4: bool,
    /// Bit de efecto 0x2D: el destello del cruce (BtlFx_SpawnClashFlash), hasta que lo recoge el bucle principal.
    pub destello: bool,
    /// Flag 0xF8 (BtlChar_RequestPlaceOnPath): la secuencia debe colocarlo en el punto del intercambio.
    pub colocar: bool,
    /// 0x176 pasó la mitad (BtlAnim_PassedRatio(0.5)): la secuencia aplica BtlMember_Damage(clashCountB del rival ×
    /// 60 / × 600).
    pub golpe: bool,
    /// 0x176 acabó: BtlAct_Request(0xD5) (lo hace la máquina de reacciones de `rival::Rival`).
    pub volar: bool,
    /// Rumbo hacia el rival en el primer paso de la actualización (0xFA).
    pub yaw_ini: f32,
    /// c->pick / c->prevPick de la secuencia C (0 ○, 1 ✕, 2 △, 3 □; -1 ninguno) y c->level (tiempos del intercambio).
    pub eleccion: i8,
    pub eleccion_ant: i8,
    pub nivel: u8,
    /// clashPower (+0xE4C, clashCountA): nivel de su técnica / 20 y una más por dirección pulsada en el choque de
    /// rayos.
    pub poder: i32,
    /// Su rayo está en un choque de rayos (la tarea lleva EFT_TASK_STRUGGLE): no golpea a nadie.
    pub lucha: bool,
    /// Held flag 0xA0: ganó el choque de rayos con una técnica que agarra; la secuencia hace la mitad más de daño
    /// (BtlSuper_SetupRushDamage, btl_act_f.c:482).
    pub a0: bool,
    /// Direcciones nuevas (BTLC_DIR_P, condición 51) y botones de cara pulsados (bits 1 ○, 2 ✕, 4 △, 8 □:
    /// BTLB_CIRCLE..BTLB_SQUARE) juntados hasta la actualización que los mira, y los del paso anterior.
    pub dir_p: u8,
    pub cara_p: u8,
    dir_ant: u8,
    cara_ant: u8,
    /// Las pulsaciones juntadas ya las vio una actualización (se vacían en el paso siguiente).
    usado: bool,
}

impl LuchadorChoque {
    const fn nuevo() -> Self {
        LuchadorChoque { cuenta: 0, bono: 0, tec: false, t: 0, espera: 0, e54: 0, e58: -1, orden: 0, c4: false, destello: false,
            colocar: false, golpe: false, volar: false, yaw_ini: 0.0, eleccion: 0, eleccion_ant: -1, nivel: 1, poder: 0,
            lucha: false, a0: false, dir_p: 0, cara_p: 0, dir_ant: 0, cara_ant: 0, usado: false }
    }
}

/// Bits de dirección del juego (BTLC_DIR_*): eje dominante del stick con umbral 0.5 (BtlInput_Sample).
const D_ARRIBA: u8 = 1;
const D_ABAJO: u8 = 2;
const D_IZQ: u8 = 4;
const D_DER: u8 = 8;

/// Lo que el historial de botones da en este cuadro (condiciones de BtlInput_TestAction; ver btl_char_ctl.h).
#[derive(Default, Clone, Copy)]
struct Eventos {
    /// RUSH soltado menos de 7 actualizaciones después de pulsarlo (BTLC_RUSH_TAP, condición 52).
    rush_toque: bool,
    /// RUSH mantenido exactamente 6 actualizaciones (BTLC_RUSH_HOLD6, condiciones 53..57).
    rush_mantener6: bool,
    /// RUSH pulsado (condición 64, con BLAST sin mantener).
    rush_p: bool,
    /// DASH pulsado (BTLC_DASH_P4, condición 93; también la 42 del remate 0x5E).
    dash_p: bool,
    /// DASH pulsado sin dirección y la pulsación anterior hace menos de 7 actualizaciones (BTLC_DASH_TAP2, cond. 92).
    dash_toque2: bool,
    /// DASH sin mantener 6 actualizaciones o más (parte de la condición 6).
    dash_suelto6: bool,
    guardia_p: bool,
    subir_p: bool,
    bajar_p: bool,
    /// ASCEND / DESCEND pulsado otra vez antes de 7 actualizaciones (BTLB_ASCEND_TAP2 / DESCEND_TAP2: condiciones
    /// 15 / 17, subida / bajada rápida en el original).
    subir_toque2: bool,
    bajar_toque2: bool,
    /// BLAST soltado menos de 7 actualizaciones después de pulsarlo, sin CHARGE ni RUSH (condición 89: ki blast).
    blast_toque: bool,
    /// BLAST mantenido exactamente 6 actualizaciones, sin CHARGE ni RUSH (condición 90: ki blast cargado).
    blast_mantener6: bool,
    /// DASH pulsado / mantenido con CHARGE mantenido (BTLC_DASH_CHARGE_P / _H: condiciones 20, 21 / 23, 24).
    dash_carga_p: bool,
    dash_carga: bool,
    /// Bits de dirección del stick (D_*).
    dir: u8,
}

/// Ventanas de defensa de BtlMove_UpdateDefenseTimers (src/battle/btl_char_move.c, desde BtlAct_UpdateTimers: cada
/// actualización tras la acción y antes de la prueba de golpes), en actualizaciones. Las abre la pulsación de GUARD
/// con el objetivo fijado (entrada 39, C-P GUARD_H) salvo +0x1070 (entrada 38: ↑ y RUSH pulsados) y +0x1074 (43:
/// C-P GUARD_SIDE). Pulsar otra vez con la ventana abierta o en la espera (de 0 a −30) la vuelve a −1: machacar no
/// sirve.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Defensa {
    /// +0x1068: la esquiva del Z Counter (BtlHit_CheckDodge): 2 / 3 / 4 actualizaciones con menos del 30 % / 70 % /
    /// más de vida; una reacción recibida (unkFB0 != 1) la cierra.
    pub t1068: i32,
    /// +0x106C: la esquiva de los ki blasts (BtlColl, btl_char_coll_b.c): 2 (4 con el flag 0x138).
    pub t106c: i32,
    /// +0x1070: la guardia 8 de BtlHit_CheckGuard (1 actualización).
    pub t1070: i32,
    /// +0x1074: el desvío de ki blasts (5, con flags2 & 0x20).
    pub t1074: i32,
    /// BtlParam_GetFlags & 2: absorbe los ki blasts (0x3D) en vez de desviarlos.
    pub absorbe: bool,
    /// +0x1078: la ruptura del agarre de BtlHit_CheckThrowBreak (5).
    pub t1078: i32,
    /// +0x107C: la esquiva de las técnicas de rush de BtlHit_CheckRush: 2 (4 con el flag 0x138).
    pub t107c: i32,
    /// +0x1080: con flags2 & 8 sube hasta 1 cada actualización y vale −15 al pulsar.
    pub t1080: i32,
    /// +0x1080 antes de la actualización de este cuadro: el juego decide (0x24, `> 0`) antes de BtlAct_UpdateTimers y
    /// el port pone las ventanas al empezar el paso.
    pub t1080_ant: i32,
}

/// Lo que BtlHit_CheckDodge mira del defensor (su batalla): la ventana +0x1068, lo que mantiene en la cruceta
/// (BtlInput_IsHeld 0x40 / 0x80 / 0x20), el flag 0x4E, el contador de cuadros global (BtlChar_FrameMod) y su ki.
#[derive(Clone, Copy, Debug, Default)]
pub struct Defensor {
    pub t1068: i32,
    /// +0x1070: la ventana del Z Counter (↑ y □ pulsados a la vez), para BtlHit_CheckGuard.
    pub t1070: i32,
    /// +0x1078: la ruptura del agarre (○ pulsado), para BtlHit_CheckThrowBreak.
    pub t1078: i32,
    pub izq: bool,
    pub der: bool,
    pub abajo: bool,
    pub vaiven_4e: bool,
    pub cuadro: u32,
    pub ki: f32,
    /// Lo que han dejado puesto sus habilidades.
    pub puestas: Puestas,
    /// El flag 0x57: la habilidad 0x42 en Max Power, o la 0x39 con una animación de flag 0x800.
    pub siempre: [bool; 2],
    /// Ya ha dado los golpes de su animación (BtlObj +0xCAC) o el que tiene en curso (flag 0x60).
    pub golpes_dados: bool,
}

/// Resultado de BtlHit_CheckDodge que evita el golpe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Esquiva {
    /// Flags 0x74 / 0x75 / 0x76 -> paso de desvanecimiento 0x21 / 0x22 / 0x20 (`id`); `sin_seguir`: flag 0x78 (el
    /// paso no sigue al rival).
    Paso { id: u16, sin_seguir: bool },
    /// Lo mismo sin haber pulsado: por una habilidad o un objeto (`Puestas::librar`). Con `ataca`, el flag 0x77: el ataque 0x79.
    Sola { id: u16, sin_seguir: bool, ataca: bool },
    /// Flag 0x7C: la esquiva pagada (20000 de ki) -> el ataque de BtlAct_GetEvasionAttack.
    Pagada,
    /// Flags 0x7D / 0x7E: Sonic Sway (0x41) del defensor y el combo automático (0x45) del atacante, que paga 2000 de
    /// ki en el primer golpe de cada animación.
    Vaiven,
    /// BtlHit_CheckGuard, primera prueba (guardia 8): el Z Counter. Defensor: flag 0x7B -> 0x39 (anim 0xEC y el ataque
    /// de BtlAct_GetEvasionAttack); atacante: flag 0x6F -> 0xCA (repelido).
    ZCounter,
    /// BtlHit_CheckThrowBreak: el defensor rompe el agarre (○ en los 5 cuadros de +0x1078): defensor flag 0x79 ->
    /// 0xBD (tambaleo en el sitio, anim 0x9C); el que agarra, flag 0x7A -> anim 0x9D y 0xB.
    AgarreRoto,
    /// BtlHit_CheckThrowBreak con un defensor inmune (+0x02 = 4, o el flag de parámetro 0x4000 contra el flag de ataque
    /// 0x4000): solo el flag 0x7A del que agarra.
    AgarreFallido,
}

/// Lo que BtlHit_CheckRush (btl_char_hit.c:880) mira del que recibe la carrera de una técnica.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Carrera {
    /// Flag 0x42 o el 0x800 de su animación: pasa de largo.
    pub intocable: bool,
    /// Un gigante, o el flag 0x59: contra las que no llevan el 0x8000000, rebota.
    pub gigante: bool,
    /// La ventana +0x107C abierta con una animación de flags 0xB1, y con una de 0x31 y de frente.
    pub a_tiempo: bool,
    pub de_frente: bool,
    /// Le quedan esquivas de sus habilidades.
    pub sola: bool,
}

/// Cómo acaba una carrera que no conecta.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fallo {
    /// Flag 0x63 y, el otro, 0x74 / 0x75 porque pulsó a tiempo.
    ATiempo,
    /// Lo mismo, por sus habilidades (0x74 / 0x75 y, con la 0x37, 0x77).
    Sola,
    /// Flags 0x7A y 0x79: se suelta del que lo atrapa desde el sitio (flag 0xA5).
    Suelto,
}

/// Un golpe cuerpo a cuerpo que llegó al rival.
#[derive(Clone, Copy, PartialEq)]
pub struct Golpe {
    pub nombre: &'static str,
    /// Registro de ataque (BtlAtk_GetId) para el daño, el empuje y la reacción.
    pub id: usize,
    /// Sin registros: golpe que derriba (quinto y décimo del combo, golpes cargados, remates, patadas).
    pub fuerte: bool,
    /// Rumbo del atacante hacia el rival (BtlOpp_GetYaw; empuje de los ataques con flag 0x10000000 y de la
    /// aproximación sin registros).
    pub rumbo: f32,
    /// Hacia donde mira el atacante (pose->yaw): dirección del empuje (BtlMove_SetImpulseYaw) y prueba de la espalda
    /// (BtlHit_IsFromBehind).
    pub yaw: f32,
    /// El atacante tiene la habilidad potenciada 0x10 (BtlAct_TestPoweredSkill: Max Power y flags3 & 0x10, el
    /// Violent Rush): BtlAtk_GetGuardDamage quita un 30 % del daño a la guardia de los registros 0..10 (el combo).
    pub violento: bool,
    /// BtlHit_GetHitNo: golpes ya dados en la animación en curso (0 = el primero; BtlHit_CheckDodge solo esquiva el
    /// primero de cada animación y el Sonic Sway cobra al atacante en él).
    pub n_golpe: u8,
    /// Los golpes de la animación (BtlObjAnim_QueryEvent(obj, 1, 0, 3)): el daño, el de la guardia, el ki y el medidor
    /// se reparten entre ellos.
    pub partes: u8,
    /// chr + 0xD78 del atacante (la carga: BtlAct_StepCharge / SetChargeFromAnim, 1 en 0x6A y en los ataques de tabla;
    /// a 0 en cada cambio de acción, btl_char_action.c:1182, así que el combo lleva 0). BtlHit_ApplyHit la multiplica
    /// por
    /// el +0x60 del defensor (`Params::escala_reaccion`). None donde el port aún no la lleva: fuerza 1.
    pub carga: Option<f32>,
    /// chr + 0xD88 del atacante más el del rival: las esquivas seguidas de los contraataques 0x89..0x8C.
    pub evasiones: u32,
}

/// BtlMove_CalcVerticalSpeed (btl_char_move.c:1396): la velocidad vertical que recorre `alto` frenando 100 km/h por
/// actualización, más `extra`, entre ±800 km/h. En metros por actualización, hacia arriba.
fn vel_vertical(alto: f32, extra: f32) -> f32 {
    let paso = kmh(100.0);
    let (mut h, s) = if alto < 0.0 { (-alto, -1.0) } else { (alto, 1.0) };
    let mut v = 0.0f32;
    for _ in 0..64 {
        h -= v;
        v += paso;
        if h < 0.0 {
            v += (1.0 + h / v) * paso - paso;
            break;
        }
    }
    (v * s + extra).clamp(-kmh(800.0), kmh(800.0))
}

/// La técnica de Devilman que hace más daño cuanto más malo es el rival; a quien no tiene maldad no le hace nada.
pub const MALDAD: i16 = 0x2D5;

/// BtlSkill_GetBlastCost (btl_tech_b.c:1588): barras de la habilidad (+0x94), al menos 1, × 100000. Sin portar: la
/// habilidad 0x15 que quita una barra.
pub fn coste_habilidad(h: &Hab) -> i32 {
    (h.barras as i32).max(1) * 100000
}

/// Lo que el bucle principal tiene que hacer fuera de la batalla (cargar otro modelo, mostrar un aviso).
#[derive(Clone, Copy, PartialEq)]
pub enum Evento {
    /// Técnica por ranura (0, 1 habilidades; 2, 3 Blast 2; 4 Ultimate): L + [dir] + boton.
    Tecnica(u8),
    /// Técnica pedida que no se puede usar (ranura, motivo).
    TecnicaNo(u8, &'static str),
    /// Un ki blast alcanzó al rival: daño, dirección del golpe (yaw del mundo del port; BtlColl_GetHitDir) y tipo de
    /// ki blast (0 normal, 1..3 cargado: `Params::kb_golpe_de`).
    Impacto(i32, f32, u8),
    /// Un golpe cuerpo a cuerpo llegó al rival (aproximado por distancia).
    Golpe(Golpe),
    /// Cambio de forma (formas.rs): el modelo nuevo está leído, la forma `Some(i)` del personaje (`Batalla::cambio_pedido`); None, no
    /// había a dónde ir.
    Transformar(Option<u8>),
    /// `relevo.rs`: los archivos del siguiente están (BtlChange_SetReady): el bucle principal cambia de luchador.
    Relevo,
    /// Habilidad usada: ranura, id del juego (BtlSkill_GetId).
    Habilidad(u8, i16),
    /// El rush de una técnica dio contra la guardia del rival (BtlHit_CheckRush): el rival pasa a 0xC9.
    RushParado,
    /// La carrera de una técnica no conecta porque el rival la esquiva.
    RushFallado(Fallo),
    /// El rival se libra de un golpe de la técnica (o habilidad) de esa ranura (BtlColl_TryDodge).
    TecEsquivada(u8),
    /// Empieza la secuencia de golpes de un rush (BtlColl_StartThrow): ranura 2..4 y daño. El rival pasa a ser la
    /// víctima (acciones 0x139..0x13B) y, al acabar, a la acción de aterrizaje de la técnica.
    Secuencia(u8, i32),
    /// Golpe de una técnica (disparo o dash que golpea al pasar): ranura 2..4, daño de un golpe, daño a la guardia de un
    /// golpe (`Batalla::dano_tecnica`), dirección del golpe (yaw del mundo del port), cuántos golpes (0: los
    /// `Tec::golpes` de una vez, en los disparos sin efecto y el dash) y si es el golpe fuerte (hit flag 0x10 de
    /// EftHit_MarkLastHit: reacción alt y empuje). El rival reacciona con la tabla de la técnica (BtlColl_HitByRush /
    /// BtlColl_GuardRush).
    /// Con ranura 0 / 1, el golpe de una habilidad (BtlColl_HitByStrike / BtlColl_GuardStrike).
    ImpactoTec(u8, i32, i32, f32, u8, bool),
    /// La habilidad de id 1 acaba con el rival a menos de 100 unidades (BtlHit_CheckGrab, held flag 0x4C / 0x4D): su
    /// rumbo hacia el rival.
    Susto(f32),
}

pub struct Batalla {
    /// Combate en marcha, tras el "Fight!": el held flag 3 de BtlChar_UpdateSeqFlags (estado 3 de la secuencia). Lo
    /// pone
    /// el bucle principal; el simulador lo deja en `true`.
    pub pelea: bool,
    pub pos: [f32; 3],
    /// Rumbo del modelo (pose rot.y): con el que se dibuja.
    pub yaw: f32,
    pub opp: [f32; 3],
    pub accion: Accion,
    pub anim: usize,
    pub bucle: bool,
    pub f: f32,
    /// Longitud de `anim`: la pone el bucle principal al abrir el movimiento.
    pub largo: f32,
    pub capa: Option<usize>,
    pub mix: f32,
    /// Inclinación del cuerpo (BtlMove_SetLeanX), radianes, positiva hacia arriba: `anim::INCLINA`.
    inclinacion: f32,
    /// Apuntado de la técnica (BtlAct_SetPitchMotion): -1 = 45 grados hacia abajo, 1 = 45 hacia arriba.
    tec_apunta: f32,
    lean: f32,
    sin_dir: u8,
    pub ki: f32,
    /// Barra de blast (100000 por stock) y su máximo; barra de Max Power (+0x1C, 0..30000) y el modo (flag 6).
    pub blast: i32,
    pub blast_max: i32,
    /// Las barras de Blast que caben tras una fusión: hasta otro cambio, las del que se ha fusionado (0: las de la forma).
    pub blast_tope: i32,
    pub max_power: i32,
    pub potenciado: bool,
    /// Petición de efecto 8 (BtlAct_ChargeHandler: la barra de Max Power se llenó): el estallido del aura y de la carga.
    /// La consume el paso de 30 Hz de los efectos (main.rs).
    pub estallido_mp: bool,
    /// Flag 0xBB de esta actualización: la barra de Max Power no se vacía (cargando con el ki lleno, 0x36, técnicas).
    mp_quieta: bool,
    /// Medidor +0xD80 (0..100000): sube con cada golpe que conecta (BtlHit_ApplyHit, +0x10 del registro), baja 400 por
    /// actualización (BtlAct_UpdateGauges) y acelera la carga de los golpes cargados (BtlAct_GetChargeRate).
    pub medidor: i32,
    /// Flag 0x98 de la habilidad 0x18 (BtlSkill_Apply): gasto de ki por actualización (skillKiRate = kiMax / duración;
    /// 0 = sin el flag). Mientras dura, sin regeneración de ki ni ki por golpe. `drenaje_99`: flag 0x99, el primer
    /// cuadro no gasta.
    drenaje: f32,
    drenaje_99: bool,
    pub vuelo: bool,
    /// Rumbo de desplazamiento (pose +0x94): el modelo lo sigue con giro limitado (BtlMove_TurnModelYaw).
    pub rumbo: f32,
    /// Velocidad escalar (pose +0x98) en mundo por actualización, sobre `mdir`.
    v: f32,
    /// Dirección de desplazamiento horizontal (pose +0x80), unitaria.
    mdir: [f32; 2],
    /// Velocidad vertical en mundo por actualización, positiva hacia arriba (el juego: +0x9C, positiva hacia abajo).
    vy: f32,
    /// Bono del dash (pose +0xAC): 1.0, +0.1 por cada media vuelta encadenada, hasta 1.5.
    bono: f32,
    /// Velocidad vertical que pide la acción este cuadro (BtlMove_MoveVertical: objetivo, aceleración); None = la
    /// normal (BtlMove_ApplyGravity: frenar en vuelo, caer fuera de él).
    vy_obj: Option<(f32, f32)>,
    /// Componente vertical de la dirección de avance (BtlMove_SetDirection modo 3 con cabeceo): 0 = horizontal.
    dy: f32,
    /// Desvío del guiado del dash dirigido (pose +0xD4 horizontal, +0xD8 vertical), en el sentido del juego
    /// (positivo = derecha / arriba).
    desvio: [f32; 2],
    /// Actualizaciones seguidas por debajo de 100 km/h en el dash dragón (work[2]).
    lento: u32,
    /// Cabeceo del rumbo (pose pitch) del dash dirigido, positivo hacia arriba.
    cabeceo: f32,
    /// Fotograma de la animación en el cuadro anterior (para los eventos que caen entre los dos).
    f_ant: f32,
    /// Hasta qué fotograma de qué animación (`anim_n`) se miró ya el evento de disparo.
    disparo_visto: (u32, f32),
    /// Andar cerca (0xE): rumbo del stick en la actualización anterior (None en la primera).
    andar_dir: Option<f32>,
    /// Andar cerca: lo que BtlAct_ScaleSpeedByApproach deja de la velocidad en esta actualización.
    andar_escala: f32,
    /// Reacción 0xE6 pasado el 40 %: la batalla decide ya (lo pone `Cpu::paso_reaccion`).
    pub e6_decide: bool,
    /// The heading it leaves the 0xE6 with (`Rival::rumbo_al_salir`).
    pub rumbo_e6: f32,
    /// And the one it had in it.
    yaw_e6: f32,
    /// La batalla salió por sí misma de la reacción en este paso (lo recoge `Cpu::paso_reaccion`).
    pub recuperado: bool,
    /// La animación empezó en el paso anterior (y ya avanzó): el siguiente mira los eventos desde su principio.
    anim_recien: bool,
    /// La suma de los radios de los dos luchadores en metros (BtlCharApi_GetRadius + BtlOpp_GetRadius): la distancia a
    /// la
    /// que se paran uno contra otro. Lo pone main.rs.
    pub radio_par: f32,
    /// Este paso, antes de separar a los dos luchadores (la instantánea 1 del juego: lo movido y la raíz de la
    /// animación);
    /// `separa`: BtlMove_PushOut corre en él.
    libre: [f32; 3],
    separa: bool,
    /// Lo que le queda al modelo por girar en el segundo paso de la actualización (`girar_con`).
    giro_resto: Option<f32>,
    /// Lo que hizo `separar` en el primer paso de la actualización: el principio de los dos, lo que anduvo cada uno sin
    /// separar y la separación puesta.
    sep_medio: Option<([f32; 3], [f32; 3], [f32; 2], [f32; 2], [f32; 2])>,
    /// Lo que la separación ha movido en este paso (x, z).
    hecho: [f32; 2],
    /// Golpes de la animación del último golpe dado (`Golpe::partes`).
    partes_golpe: i32,
    /// Flag 0x8A: ya se orientó hacia el rival en esta cadena (`empezar_hacia_rival`); `sube` es el 0x82, que pide cada
    /// ataque y cae al empezar una acción que no lo pide.
    subida: bool,
    sube: bool,
    /// El fotograma con el que acabó la actualización anterior (prevFrame del juego).
    f_act: f32,
    /// En la fase de decisión de `paso` (`progreso` mira el fotograma de la actualización anterior).
    decidiendo: bool,
    /// Entrada de la actualización en curso y lo pulsado en su segundo paso, que se verá en la siguiente (`muestrear`).
    ent: Entrada,
    ent_pend: Entrada,
    /// `avanzar_anim` ya se hizo en este cuadro (la llamó el bucle principal antes de `paso`).
    anim_avanzada: bool,
    /// BtlChar_IsFrozen en esta actualización (combate/parada.rs; lo pone el bucle principal): no hace nada de ella.
    pub congelado: bool,
    /// BtlCharApi_AnyFrozen: hay alguien quieto. No hay prueba de golpes y los ki blasts no avanzan.
    pub hay_congelado: bool,
    /// Pasos de 60 Hz que la animación sigue quieta (BtlAnim_Advance / AdvanceThen con el bit 1 mientras dura el
    /// fundido: el lanzamiento 0x96 / 0x188 de BtlAct_Throw y BtlAct_SlamThrow).
    retener: u8,
    /// Sin el flag 5 porque lo quitó el juego (flag 0xB2 por el teletransporte del rival, o agarrado; ver
    /// BtlChar_UpdateLockOn en `paso`): cerca vuelve solo, lejos la búsqueda 0x36 lo puede volver a fijar.
    pub perdido: bool,
    /// La Llamarada Solar lo ha cegado (+0xFF8): actualizaciones que le quedan. Mientras tanto (flag 0x93) no tiene fijado a nadie ni puede
    /// buscarlo, y lleva los ojos cerrados. `velo` (+0xFFC) es lo que se ve en su pantalla: sigue al doble de la cuenta, de 15 en 15.
    ciego: i32,
    velo: i32,
    pub cegado: bool,
    /// El rival está en el desvanecimiento de su habilidad de teletransporte (su flag 0x26 levanta aquí 0xB2).
    pub rival_oculto: bool,
    /// pose->rootRot.y de la animación (radianes del juego), sin objetivo fijado; lo pone el bucle principal.
    pub giro_raiz: f32,
    /// Ventana de la búsqueda (chr +0xD58 medio ángulo, +0xD5C alcance en unidades del port).
    busq_ang: f32,
    busq_alc: f32,
    /// Ya buscó alguna vez en este combate.
    busco: bool,
    /// Postura en curso (0x67 / 0x68 / 0x69, BtlAct_GetCurrent en BtlAct_Action67to69).
    postura: u16,
    /// chr->attackId: el último ataque de tabla preparado (BtlAct_PrepareAttack) o el ataque desvanecido 0x5A..0x5D
    /// en curso (BtlAct_SmashVanishHandler); elige la columna del remate de técnica (BtlAct_QueueComboFinish).
    atk_id: u16,
    /// La técnica en curso es una forma rápida (0x115..0x11A, flag 0xA4): sin coste, sin carga, 30 % del daño.
    tec_rapida: bool,
    /// Flag 0x70: un golpe contra la postura dio el resultado 7 de BtlHit_ApplyGuard (lo pone el bucle principal o
    /// cpu.rs desde la guardia del defensor, `rival::Rival::parar`); la postura sigue con `Params::cadena67`.
    pub contra_70: bool,
    /// Esta batalla es la del oponente con IA (cpu.rs): no pide fundidos a la animación del jugador
    /// (anim::pedir_fundido, que es del modelo del jugador) ni escribe en el registro.
    pub cpu: bool,
    /// Dos jugadores en dos consolas (red/red.rs): el oponente lo lleva una persona. Su cámara se calcula entera, como la del
    /// jugador, y su stick no tiene el umbral del mando que inyecta la IA.
    pub humano: bool,
    /// `actualizar_camara` solo para `camara_juego::vista`.
    solo_vista: bool,
    /// Es el luchador 1 y lo lleva la IA (`cpu::Piloto`).
    pub piloto: bool,
    /// Contacto de los volúmenes de ataque con el cuerpo del rival en este cuadro (BtlBodyHit_Test con la pose del
    /// fotograma nuevo, `contacto::toca`), lo pone el bucle principal entre `avanzar_anim` y `paso` cuando
    /// `quiere_contacto`; None (sin cuerpo cargado o sin pose: el simulador) -> la aproximación por `ALCANCE`.
    pub contacto: Option<bool>,
    /// Posición al empezar `paso` (la instantánea 0 de BtlChar_GetSnapPos que usa BtlMove_PushOut).
    pos_ini: [f32; 3],
    /// BtlMove_RequestOrbit de este paso (flag 0x19 y pose->orbitNear / orbitFar, en el mundo del port).
    orbita: Option<(f32, f32)>,
    /// Lo que puso `aplicar_orbita` en el primer paso de la actualización: posición de partida, corrección y giro.
    /// Y dónde habría quedado el medio paso sin el borde del escenario (BtlMove_ClampToStage es la etapa 8: después).
    orbita_medio: Option<([f32; 3], [f32; 2], f32, [f32; 2])>,
    /// Lo que el borde del escenario ha quitado al movimiento de esta actualización (`recortar`).
    recorte: [f32; 2],
    /// Animación que vio la última fase "ejecutar" (BtlAnim_IsNew: la primera ejecución con una animación nueva).
    anim_ejec: usize,
    /// Cuadro de actualización del juego (uno de cada dos).
    tick: bool,
    // ---- historial de botones
    rush_ant: bool,
    rush_t: u32,
    dash_ant: bool,
    dash_desde: u32,
    dash_suelto: u32,
    guardia_ant: bool,
    subir_ant: bool,
    bajar_ant: bool,
    subir_desde: u32,
    bajar_desde: u32,
    blast_ant: bool,
    blast_t: u32,
    dir_ant: u8,
    stick_ant: f32,
    // ---- máquina de acciones
    /// Acción en cola (BtlAct_SetQueue): se pide cuando la acción actual lo permite.
    cola: Option<Pedido>,
    /// Progreso a partir del cual se pide la cola en un golpe que conectó (workF[0] del juego).
    corte: f32,
    /// Bits de trabajo de la acción (work[0]) y contador en cuadros.
    trabajo: u32,
    cont: i32,
    /// Id de la acción del juego en curso cuando hay varias por variante (Smash, Remate, Paso, Desvanecer).
    id: u16,
    /// Paso del combo (+0xD60): se mantiene mientras la acción levanta el flag 0x88 (combo, pasos, desvanecimientos).
    rush_paso: usize,
    /// Golpe del combo rápido 0x46 (+0xD64): a 0 al entrar desde otra acción, 0..4 -> anim 0x3C + paso.
    rapido_paso: usize,
    /// El siguiente combo empieza en la segunda mitad (flag 0x86).
    rush_mitad: bool,
    rush_cola: bool,
    /// Carga de un golpe (+0xD7C, +0xD78) y actualizaciones con la carga completa (+0xD84).
    carga_t: f32,
    carga_n: f32,
    carga_llena: u32,
    /// Golpe cargado soltado justo al completarse la carga (flag 0x84): se lanza contra el rival.
    carga_perfecta: bool,
    /// Golpe cargado a tope (Full Power Smash / Hyper Smash, acciones 0x4D..0x52).
    smash_total: bool,
    /// `golpes_de_efectos` ya probó los disparos de este paso.
    efectos_hechos: bool,
    /// Ki blasts con efecto ya probados en esta actualización (`golpe_de_kiblast`), un bit por hueco.
    kb_hechos: u8,
    /// El hueco del último que miró `golpe_de_kiblast`.
    kb_ultimo: usize,
    /// El bucle principal los prueba con `golpe_de_kiblast`: `mover_proyectiles` no. El simulador lo deja en `false`.
    kb_aparte: bool,
    /// Ranura que espera a que acabe el paso atrás (BtlAct_CheckTechniqueInput: 0x1B delante de la técnica).
    tec_tras_paso: Option<usize>,
    /// Ataque desvanecido: paso (0 desaparecido, 1 reaparece, 2 golpe), actualizaciones, animación del golpe.
    va_paso: u8,
    va_cont: i32,
    va_anim: usize,
    /// Persecuciones de la cadena (+0xD68 dash dirigido, +0xD70 ataques desvanecidos); vuelven a 0 sin el flag 0x89.
    cadena_hd: i32,
    cadena_va: i32,
    /// El rival sale volando (acción 0xD5) y su velocidad por cuadro (las pone el bucle principal).
    pub rival_volando: bool,
    /// Altura del rival sobre el suelo del escenario bajo él (`rival::Rival::altura_sobre_suelo`, BtlAct_GetHeight);
    /// None (el simulador, sin escenario): su y sobre el plano y = 0.
    pub rival_alto: Option<f32>,
    /// Altura del modelo del rival (BtlCharApi_GetHeight del oponente, para BtlOpp_GetHalfHeightDiff); None: la
    /// propia (combate espejo). La pone el bucle principal.
    pub opp_altura: Option<f32>,
    /// `radio_esfera` de su personaje.
    pub radio_esfera: f32,
    /// Esferas del cuerpo del rival en el mundo (contacto::esferas_cuerpo) y cuántas, solo en los pasos con un disparo
    /// cerca (`quiere_cuerpo`); 0: el cilindro.
    pub rival_esferas: ([[f32; 4]; 32], usize),
    /// Flag 0x3F del cuadro del teletransporte del ataque desvanecido (BtlAct_SmashVanishHandler, paso 2: se pone con
    /// BtlMove_WarpAheadOfOpponent): ese cuadro no hay empuje con el rival (BtlMove_PushOut lo mediría desde la
    /// posición de antes del salto, al otro lado del rival, y lo devolvería delante de él).
    teletransporte: bool,
    /// El rival está K.O. (BtlChar_IsDead del rival: flag mantenido 0xB1; lo pone el bucle principal).
    pub rival_ko: bool,
    /// Neutral: actualizaciones seguidas en 0xB (work[2] de BtlAct_NeutralHandler, a 0 en cada cambio de acción) y
    /// veces que el miembro hizo la burla 0x43 (+0xA0 del miembro activo).
    neutral_t: u32,
    pub burlas: i32,
    /// Acción del rival tal como la ve el luchador (BtlOpp_GetSeenAction; la pone el bucle principal con
    /// `Rival::id_juego`): los tipos 1..8 de la tabla de ataques la piden.
    pub rival_id: u16,
    /// Flag 0xB3 (BtlOpp_MirrorFlags): el rival tiene el 0x85, su paso de desvanecimiento salió del combo (0x44). Lo
    /// pone el bucle principal / cpu.rs con `marca_85`.
    pub rival_85: bool,
    /// Held flag 0x83: el paso de desvanecimiento en curso salió del combo (BtlAct_VanishStepHandler fase 0).
    desv_83: bool,
    /// Ataque de tabla preparado (chr->nextAttack, BtlAct_PrepareAttack) y en curso (chr->attack, BtlAct_LatchAttack);
    /// partes ya pasadas (work[2]); ataque detrás de la 0x2B y su contador / paso (work[3] / work[2]).
    atk_sig: AtaquePrep,
    atk: AtaquePrep,
    atk_parte: usize,
    atk_cola: u16,
    /// Segunda acción previa del ataque en cola (0x2D tras la 0x2B; 0: ninguna).
    previa_sig: u16,
    desv_t: u32,
    desv_paso: u8,
    /// actionFrame de la acción previa en curso (actualizaciones desde su entrada): la parte del ataque preparado que
    /// suma al plazo (BtlAct_PlayAttackPart)
    previa_f: u32,
    /// 0x31: actualizaciones seguidas por debajo de 100 km/h (work[2]; a las 8, atascado)
    atasco: u8,
    /// Flag 0x4F: ataque por contacto del cuerpo armado (BtlHit_CheckTouch); lo bajan el contacto, el golpe del dash y
    /// la salida de la acción
    toque: bool,
    /// 0x99: actualizaciones de pausa antes de volver a armar el 0x4F (work[3]) y veces que se bajó (work[4])
    toque_pausa: u8,
    toque_rafagas: u8,
    /// 0x2F / 0x30: paso por actualización (work[12]), punto al que mirar (work[16]) y actualizaciones dadas (work[2])
    desliz_paso: [f32; 3],
    desliz_mira: [f32; 3],
    desliz_n: u8,
    /// Cabeceo (como `dy`) que dejó BtlMove_TurnToPoint en la 0x2F / 0x30: el juego lo guarda en la pose y el dash
    /// 0x197 (BtlMove_Step(6, 6, 3)) sale con él; el port pone `dy` a 0 en cada cuadro
    desliz_dy: f32,
    /// BtlMove_PushOut de la última actualización: bit 0 = movido (flag 0x5E), bit 1 = con la prueba de alturas, sin el
    /// objetivo fijado (flag 0x5F). Los flags duran hasta la etapa 7 del cuadro siguiente: los lee la decisión
    empuje: u8,
    /// El golpe conectó en este mismo cuadro (BtlChar_IsFlagRaised(0x5B): el flanco del flag)
    golpe_nuevo: bool,
    /// El golpe de esta acción lo paró el rival (flag 0x5C en vez de 0x5B; lo pone el bucle principal con
    /// `golpe_parado`). Solo lo miran los ataques de tabla y el paso a 0x7B / 0x7C; los demás encadenamientos del port
    /// siguen tomando el contacto como golpe (simplificación anterior).
    parado: bool,
    /// Hacia dónde mira el rival (su rot.y; lo pone el bucle principal): BtlOpp_GetYawFromItsFacing del dash circular.
    pub rival_yaw: f32,
    /// El rival tiene el flag 0x52 (desvío 0x3C en curso, libre): sus ki blasts le llegan devueltos
    /// (BtlColl_TryReflect).
    pub rival_refleja: bool,
    /// BtlMove_IsBlastIncoming(chr, 0, 1, 0, 5): un ki blast cargado del rival (tipos distintos de 0 / 4 / 8) viene
    /// hacia él y llega en 5 actualizaciones o menos (lo pone cpu.rs desde los disparos del rival).
    pub blast_cargado_llega: bool,
    /// BtlMove_IsBlastIncoming(chr, 1, 1, 0, 90): un ki blast del rival (cualquier tipo) llega en 90 actualizaciones o
    /// menos (lo ponen main.rs / cpu.rs desde los disparos del rival).
    pub blast_llega_90: bool,
    /// Lo mismo con los disparos de una técnica del rival (los registros de tipo 1), que solo mira la absorción.
    pub tec_llega_90: bool,
    /// Alguna técnica de este luchador va hacia su rival y llegaría en 90 actualizaciones (BtlMove_IsBlastIncoming con
    /// c = 1, sobre los registros de la última pasada de efectos).
    pub tec_en_camino: bool,
    /// El rival tiene los flags 0x50 / 0x51 (su desvío 0x3B): los ki blasts que le llegan de frente salen desviados
    /// (BtlColl_TryDeflect, btl_char_coll_b.c:1270).
    pub rival_desvia: bool,
    /// El rival en Max Power con la habilidad 0x80 (BtlAct_TestPoweredSkill en BtlColl_TryDeflect): los ki blasts le
    /// rebotan por cualquier lado, sin animación ni Blast.
    pub rival_rebota: bool,
    /// Animación del rival (BtlCharApi_GetDeflectDir).
    pub rival_anim: usize,
    pub propio: Propio,
    /// Un ki blast suyo que el rival desvió o devolvió le ha dado: tipo, disparos entre los que se reparte el daño y
    /// rumbo del golpe. El daño y la reacción son los del ki blast del rival de ese tipo (BtlKiBlast_GetOfHit:
    /// shot->side es el dueño, que ha cambiado). Lo aplica el bucle principal.
    pub devuelto: Option<(u8, u8, f32)>,
    /// Entrada 43 en esta actualización (C-P GUARD_SIDE: GUARD mantenido y ← / → pulsado).
    lado_p: bool,
    /// Ki blasts propios desviados por el 0x3B del rival (cuenta total) y los del rival ya cobrados por este luchador:
    /// BtlColl_TryDeflect da 5000 de Blast al que desvía (BtlMember_AddBlast; medido en PCSX2, t16/08).
    pub desviados: u32,
    pub desviados_cobrados: u32,
    /// El rival está agarrado (0xB8) por este luchador.
    pub rival_agarrado: bool,
    /// Agarre del lanzamiento gigante (0xB6 / 0xB9) en vez del normal (0xB4 / 0xB7).
    gigante: bool,
    /// Lanzamiento en picado 0xBB (BtlAct_SlamThrow) en vez del normal 0xB7: el agarre 0xB4 / 0xB5 conecta con el flag
    /// 0x200 del parámetro (+0x10); `estampa_t`: actualizaciones en el bucle 0x99 (work[2]).
    estampa: bool,
    estampa_t: u32,
    /// Pelvis del rival dibujado en el mundo (para los cortes de cámara C_MID); la pone el bucle principal.
    pub rival_pelvis: Option<[f32; 3]>,
    /// Nodo 0x11 (pecho) del rival en el mundo; lo pone el bucle principal. None: 0.9 m sobre sus pies.
    /// Su nodo 0x2F, la cabeza (`sin_vista`).
    pub rival_cabeza: Option<[f32; 3]>,
    pub rival_pecho: Option<[f32; 3]>,
    pub rival_vel: [f32; 3],
    /// La acción forzada entra ya en este paso: el choque de una carrera (BtlHit_CheckRush) se mira al acabar una actualización y aquí
    /// en el primer paso de la siguiente.
    forzado_ya: bool,
    /// Lo que hizo `aplicar_orbita` en el segundo paso (base, fin sin corregir, corrección, giro, cerca y lejos, y dónde quedó).
    orbita_hecha: Option<([f32; 3], [f32; 3], [f32; 2], f32, [f32; 2], [f32; 3])>,
    /// Dónde estaba el rival al empezar esta actualización: es donde lo ve la acción en ella entera (BtlOpp_GetDelta, la instantánea del
    /// final de la anterior, para los dos; medido en t73/02: π · 9,66 / 6 = 5,06). La órbita (etapa 7) ya lo ve movido.
    pub opp_ini: [f32; 3],
    opp_accion: [f32; 3],
    pos_accion: [f32; 3],
    /// El paso de la esquiva acaba de entrar en el segundo paso de una actualización.
    a_medias: bool,
    /// `subida` y `vy` de antes del último golpe que tocó, por si no llega a nada (esquiva o armadura).
    antes_del_golpe: (bool, f32),
    /// Distancia al rival al empezar la actualización, para el paso de desvanecimiento.
    dist_paso: f32,
    /// Lo que se movió el rival por su propia acción en su última actualización (pose +0x30: de la instantánea 0 a la
    /// 1,
    /// antes del escenario y de separarlos; m por actualización, no por paso). `rival_vel` es pose +0x40, todo lo que
    /// se
    /// movió. BtlOpp_GetPoseVec30: el cabeceo hacia el rival, BtlMove_SteerAtOpponent y los teletransportes.
    pub rival_propio: [f32; 3],
    /// Primer paso de `propio`.
    propio_1: [f32; 3],
    /// Ventanas de defensa (BtlMove_UpdateDefenseTimers) y las pulsaciones de la actualización en curso que las abren
    /// (entradas 39, 38 y 43; se cuentan también durante una reacción).
    pub defensa: Defensa,
    def_guardia_ant: bool,
    def_rush_ant: bool,
    def_dir_ant: u8,
    def_dir: u8,
    def_guardia_p: bool,
    def_arriba_p: bool,
    def_rush_p: bool,
    def_lado_p: bool,
    /// Lo que se movió de verdad en el paso de 60 Hz anterior (Vec3_Length(pose->unk40), con empujes y choques).
    mov_real: f32,
    /// Flag 0x12C (esquiva lograda): la siguiente actualización de las ventanas cierra +0x1068 / +0x106C / +0x107C.
    pub esquivo: bool,
    /// unkFB0 != 1: recibió una reacción en la prueba de golpes anterior (lo ponen main.rs / cpu.rs); cierra +0x1068.
    pub golpeado: bool,
    /// Vida que le queda (0..1, BtlMember_GetHealthRatio); la pone el bucle principal.
    pub salud_ratio: f32,
    /// gBtlChars->frame: actualizaciones desde el principio del combate (BtlChar_FrameMod).
    cuadro: u32,
    /// BtlAct_CheckForced: acción forzada por un flag que levantó la prueba de golpes (esquivas, Sonic Sway); entra
    /// en el siguiente paso por encima de la decisión.
    forzado: Option<Pedido>,
    /// El dash 0x19 que entra viene de una recuperación (`seguir`).
    sin_arranque: bool,
    /// BtlHit_GetHitNo: golpes ya dados en la animación número `golpe_anim_n` (cuenta de `anim_n`).
    golpe_anim_n: u32,
    golpes_anim: u8,
    /// actionFrame: actualizaciones en la acción en curso (desde `entrar`).
    acc_t: u32,
    /// Lo que un ki blast suyo ha hecho en esta actualización sin llegar a golpear (combate/sonidos.rs).
    pub son_kb: [Option<SonKb>; 4],
    /// Veces que ha entrado en una acción (combate/sonidos.rs).
    entradas: u32,
    /// Líneas de desvanecerse pedidas (lineas_desv.rs: DESAPARECE, APARECE, RAFAGA), hasta `tomar_desv`.
    pide_desv: u8,
    desv_entrada: u32,
    /// En qué parte del remate 0x66 iba la última vez que se miró (`tomar_remate`).
    remate_antes: u8,
    /// +0xD8C: animación siguiente del Sonic Sway (0x193 + n, en ciclo de 3).
    vaiven_n: u16,
    /// BtlAnim_Request pedida en la fase 1 (animación, bucle, fundido): empieza en la actualización siguiente
    /// (BtlAnim_FlushRequest) si no ha cambiado de acción ni de animación (`anim_n`) entre medias.
    anim_pedida: Option<(usize, bool, f32, Accion, u32)>,
    /// Actualizaciones seguidas acabadas sin vuelo (0xE) ni suelo (0xF).
    sin_suelo: u8,
    /// Lo pedido conserva el fotograma (BtlAnim_RequestKeep).
    pedida_sigue: bool,
    /// Flag 0x15 (BtlMove_ClampToStage): el techo del escenario lo paró en el paso anterior.
    en_techo: bool,
    /// Flag 0x16: lo paró el fondo del escenario.
    en_fondo: bool,
    /// Held flag 0x5D: el rival paró el golpe en la guardia o los dos se golpearon a la vez (BtlHit_ResolveTrades).
    detenido: bool,
    /// Disparos que hace la animación del ki blast en curso (arg.unk41 de BtlFx_FireKiBlast): entre ellos va el daño.
    pub n_disparos: u8,
    /// La postura con la que entra la guardia (del stick de este paso).
    postura_guardia: usize,
    /// Flag 0x1A (saltos, dashes): BtlMove_PushOut mira las alturas aunque tenga el objetivo fijado, así que pasa por
    /// encima o por debajo del rival; y el 0xAD, el 0x1A del rival (BtlOpp_MirrorFlags).
    por_encima: bool,
    pub rival_por_encima: bool,
    /// +0xD88: ataques de esquiva pagada (0x89..0x8C) empezados (BtlAct_GetEvasionAttack suma el del rival).
    pub evasiones: u32,
    pub rival_evasiones: u32,
    /// Flag 0x90: el combo automático 0x45 acabó su último golpe sin conectar; el rival lo ve como 0xB5.
    pub bandera_90: bool,
    /// Lo que el defensor ve del rival para el Sonic Sway: su flag 0x90 y si sigue en el combo automático 0x45
    /// (BtlOpp_GetSeenAction); lo pone el bucle principal.
    pub rival_90: bool,
    pub rival_en_45: bool,
    /// Alternancia de los remates 0x64 / 0x65 (flag 0x8F).
    remate_alt: bool,
    /// El golpe en curso llegó al muñeco (aproximación del flag 0x5B).
    acierto: bool,
    /// La patada del dash persigue al rival (work[0] bit 0).
    persigue: bool,
    /// Dirección fija de un paso o desvanecimiento (horizontal) y su parte vertical.
    pdir: [f32; 3],
    /// Salto desde el dash (acción 0x12 / 0x13).
    salto_dash: bool,
    salto_lanzado: bool,
    /// Cámara del luchador según el juego (camara_juego.rs).
    pub cam: CamaraJuego,
    /// BtlCharApi_ShakeCamsNear: una sacudida de las cámaras cercanas (la recoge el bucle principal).
    pub sacude: Option<crate::camara_juego::Cerca>,
    /// The jump landing (`anim_n`) that already shook the cameras.
    pisoton: u32,
    /// flagsA de sus técnicas (Tec::flags_a). Antes, las del personaje del jugador también para el oponente.
    tec_flags_a: [u32; 3],
    /// Altura del modelo en el mundo (la pone el bucle principal).
    pub altura: f32,
    /// Suelo, flags 0xF / 0x1F y esfera del cuerpo contra el escenario (colision.rs); lo actualiza `colisionar`.
    pub cuerpo: crate::colision::Cuerpo,
    /// Su parámetro no lo deja volar (flags & 0x1000).
    pub no_vuela: bool,
    /// Flags 0x17 y 7: el ring del Torneo.
    pub ring: crate::torneo::Ring,
    /// Flags 0x11 / 0x12: el agua del escenario; lo actualiza `colisionar`.
    pub agua: crate::agua::Agua,
    /// Dónde estaba al acabar el paso anterior, para el empujón a los trozos de lo que rompe.
    cuerpo_ant: Option<[f32; 3]>,
    /// Parámetro +0x10 con el bit 0x800 (BtlCharApi_TestStageBreakA): rompe los objetos con solo tocarlos.
    pub atraviesa: bool,
    /// Flag 0xA: sale despedido o arrastrado (lo pone el bucle principal desde la máquina de reacciones).
    pub despedido: bool,
    /// Daño de los objetos que rompió despedido, pendiente de quitar.
    pub dano_objeto: i32,
    /// Objetivo fijado (R). Sin fijar, la cámara sigue el rumbo del personaje.
    pub fijado: bool,
    pub evento: Option<Evento>,
    /// Evento de disparo de la animación actual (anim, fotograma, nodo): atributo 0x400 (técnica) o 4 (ki blast).
    /// Lo pone el bucle principal al abrir el movimiento (anim::evento).
    pub disparo: Option<(usize, f32, u32)>,
    /// Lo que dicen los efectos de las ranuras (efectos/tecnicas.rs); por defecto (sin paquetes) todo va como antes.
    pub efe: EfeTec,
    /// Primer evento de golpe de la animación actual (anim, fotograma): atributo 1 (BOBJ_EV_HIT_BEGIN).
    /// Lo pone el bucle principal (anim::evento(m, 1)).
    pub golpe: Option<(usize, f32)>,
    /// Ventanas de golpe de la animación actual (anim, (inicio, fin) por ventana, número): HIT_BEGIN / HIT_END
    /// emparejados (anim::ventanas_golpe). Lo pone el bucle principal; sin ellas (el simulador), solo el cuadro de
    /// `golpe`.
    pub ventanas: Option<(usize, [(f32, f32); 8], usize)>,
    /// `HitStatus.lastHitNo` (luchador + 0xF44): ventana abierta el cuadro anterior (BtlHit_BeginFrame).
    ventana_ult: i32,
    /// Flag 0x60 ("golpe atendido", BtlHit_TestHit): esta ventana ya tocó al rival.
    ventana_hecha: bool,
    pub proyectiles: [Option<Proyectil>; 4],
    /// El rival puede recibir golpes (no está tumbado, levantándose ni cayendo): lo pone el bucle principal.
    pub rival_golpeable: bool,
    /// El rival está en guardia (lo pone el bucle principal): un rush de técnica de frente se para (BtlHit_CheckRush).
    pub rival_guardia: bool,
    tec_ranura: usize,
    fase: Fase,
    tec_t: f32,
    tec_disparado: bool,
    /// Daño de un golpe y a la guardia de los proyectiles de la ráfaga (clase 1) de la técnica en curso.
    vol_dano: (i32, i32),
    /// Técnica de varios golpes con registros de la ráfaga (clase 4): golpes dados, pasos en contacto desde el último, y
    /// su tope e intervalo (`Tec::max_golpes`, `Tec::intervalo`).
    vol_varios: (i8, i8, i8, i8),
    /// La técnica agarra (clase 8): (sí, no se puede parar con la guardia).
    vol_agarra: (bool, bool),
    /// `Tec::esc_escenario` de esa técnica.
    vol_esc: f32,
    /// Partner de la secuencia del rush (graficos/partner.rs, BtlAct_SuperRushSequenceHandler): pedido al entrar
    /// (work[0] bit 1), cargado (BtlChange_IsLoadedFor), animación del modelo que reproduce y su fotograma.
    partner_pedido: bool,
    partner_listo: bool,
    partner_anim: Option<usize>,
    partner_f: f32,
    /// Técnica cargable (BtlAct_SuperChargeHandler): nivel de carga 0..1 (luchador +0xE44, el techCharge de
    /// BtlSuper_GetDamage), contador de actualizaciones de la carga (work[2]), disparo pedido (work[0] bit 1) y el flag
    /// mantenido 0x9C (soltar △ con la carga llena: +1/10 de daño). Los borra BtlSuper_Begin al empezar cada técnica.
    pub tec_carga: f32,
    tec_carga_t: i32,
    tec_suelta: bool,
    pub tec_9c: bool,
    /// El aviso de botones de la técnica (luchador +0x1594, BtlSuper_SetClass: abierto para la actualización
    /// siguiente), el flag mantenido 0x9D (ya respondido) y el 0x9E recién levantado (`acepta_aviso`); RUSH pulsado
    /// desde la última actualización.
    tec_clase: bool,
    tec_9d: bool,
    pub acepta_aviso: bool,
    tec_rush_ant: bool,
    tec_rush_p: bool,
    tec_blast_p: bool,
    /// Ranura (0..4) de la técnica o habilidad que acaba de empezar (flags 0xDE..0xE2): el HUD enseña su nombre.
    pub nombre: Option<u8>,
    /// Tipo 9: etapa del teletransporte antes de disparar (work[4]) y sus actualizaciones (work[3]). Tipo 3: disparos
    /// hechos (work[3]).
    tec_etapa: u8,
    tec_sub: i32,
    /// Lo que se quita a sí mismo (BtlMember_Damage al que la usa) y si acaba cayendo sin control (0xD9,
    /// BtlSuper_Finish con el flag 0x4000): los cobra quien lleva su vida y sus reacciones (cpu.rs).
    pub dano_propio: i32,
    pub cae: bool,
    /// Enfriamiento entre técnicas (techDelay), en cuadros de 60 Hz.
    enfriamiento: f32,
    /// Las transformaciones y fusiones que puede pedir (formas.rs, `cambios_de`): lo pone el bucle principal.
    pub cambios: Cambios,
    /// Flag 0xAF: el otro está en una técnica. Ni cambios de forma ni relevos.
    pub rival_tecnica: bool,
    /// La que está en curso y el corte propio que ha pedido.
    cambio: EnCambio,
    corte_tr: Option<u8>,
    /// El relevo (relevo.rs), si puede pedirlo ahora (BtlAct_CanSwitch: lo pone el bucle principal) y si lo ha pedido.
    pub relevo: Relevo,
    pub puede_relevo: bool,
    /// Modo 1 (Battle_GetMode), la historia: solo se transforma o se fusiona cuando lo pide el guion (form.allowed a 0: BtlScriptCmd_SetSide)
    /// y no hay burla por espera.
    pub historia: bool,
    /// Modificadores de las estadísticas que ponen las habilidades (BtlStat_*): los iconos del HUD.
    pub stats: crate::estadisticas::Estadisticas,
    /// Los objetos Z del rival, los segundos de los propios (secTimer) y la vida que le toca por ellos, que la suma quien la lleva.
    pub rival_objetos: Objetos,
    /// La maldad del rival con sus objetos (BtlOpp_GetUnk20F318).
    pub rival_maldad: f32,
    /// Flag 0x80: ya se ha librado de un golpe de la técnica que el otro tiene en marcha. Con la habilidad 0x38 se libra de los demás.
    librado: bool,
    pub puestas: Puestas,
    seg_t: i32,
    /// Ha pasado un segundo: también para los que esperan en el equipo.
    pub segundo: bool,
    /// El rival se libraría ahora de una técnica (BtlColl_TryDodge) y lo que haría ante la carrera de otra (BtlHit_CheckRush).
    pub rival_libra: bool,
    pub rival_carrera: Carrera,
    /// Rebota en un gigante (flag 0x64): 0xCF. La pone `cpu.rs`, como `cae`.
    pub rebota: bool,
    pub cura: i32,
    /// Acción de la actualización anterior era una técnica (BtlAct_GetPrev en BtlStat_Update).
    stats_tecnica: bool,
    /// Peticiones de efecto de la transformación del cuadro (BtlChar_SetFxBit 0 / 1 / 2 de BtlAct_TransformA: bit 0
    /// inicio, 1 destello al cambiar el modelo, 2 final).
    /// Bit de efecto 0x1E de esta actualización: la carga de un golpe cargado está completa (BtlAct_SmashChargeHandler,
    /// BtlAct_StepCharge devuelve 1): el brillo blanco del peleador (graficos/destello.rs).
    pub fx_brillo: bool,
    pub tr_fx: u8,
    /// Voces de la transformación en este cuadro (BtlChar_PlayVoice): bit 0 la 0xE (el grito del principio), bit 1 la
    /// 0x22 (la frase del cierre).
    pub tr_voz: u8,
    /// BtlChange_IsLoadedFor: la forma destino ya está en memoria (el bucle principal la lee en segundo plano,
    /// datos/lector.rs); mientras es false la transformación sigue en su bucle 0x178 / 0x190.
    pub tr_listo: bool,
    /// Lo que dura el bucle de cada transformación en la grabación con la que se compara (combate/guion.rs, orden W):
    /// en la PS2 depende del lector de discos.
    pub tr_esperas: [u16; 2],
    /// Flag 0x13 del juego (BtlChar_UpdateLockOn): cerca del rival si la distancia es menor que BtlChar_GetSpacing
    /// (alturas de los dos + 30, o + 40 si ya estaba cerca).
    cerca_flag: bool,
    /// Dash circular (BtlAct_CircleDashHandler): work[6] = rumbo de base (rot.y + pi al empezar) y work[2] = cuenta
    /// de actualizaciones lentas.
    circ_base: f32,
    circ_lento: i32,
    /// What was pressed during the Z-Burst Dash: 1 Square tapped, 2 held, 3 Triangle tapped, 4 held.
    dash_z_toque: u8,
    /// Secuencia de un rush: posición y rumbo de referencia de la pareja (en el juego, el punto del escenario más la
    /// colocación de cada paso, BtlChar_RequestPlaceRelative; ver `aplicar_raiz`) y la animación vista la última vez.
    seq_base: [f32; 3],
    /// Lo que han subido al atacante los empujones del sujeto desde la última colocación (`empujon`): la víctima no lo
    /// lleva en la suya.
    seq_alza: [f32; 3],
    /// `Rival::empuje_sosten` de la actualización anterior.
    pub empujon: [f32; 3],
    seq_yaw: f32,
    seq_anim: usize,
    /// thr.unk50 (flag 0x800 de la técnica, btl_char_coll_b.c:210): también se coloca el paso 0.
    seq_unk50: bool,
    /// thr.unk54 de la técnica en curso (`Tec::adapta_con_tabla`), para la víctima.
    pub(crate) seq_tabla: bool,
    /// Colocación (posición, rumbo del port) de cada paso por ranura 2..4 en el escenario actual (`lugar::colocacion`
    /// con el punto del escenario y la tabla place[] del personaje); la llena el bucle principal al cargar personaje o
    /// escenario. None = sin datos: la pareja se queda donde conectó el rush (etapa 1).
    pub lugar_paso: [[Option<([f32; 3], f32)>; 5]; 3],
    /// Animaciones empezadas (cuenta en `anim`): la flag 0x2B (BTL_ANIM_FLAG_NEW) de `mover_raiz`.
    anim_n: u32,
    /// Raíz del cuadro anterior (con las flags de la tabla) y la animación a la que pertenece (`anim_n`):
    /// pose->rootPos de BtlChar_ObjToPose.
    raiz_prev: Option<(u32, [f32; 3])>,
    /// Habilidad en curso: ranura, cinemática (tiempo parado), actualizaciones del desvanecimiento del
    /// teletransporte (work[2]).
    hab_ranura: usize,
    hab_cine: bool,
    hab_t: u32,
    /// Los efectos en curso son los de la habilidad (ranura 0 / 1), no los de la técnica (`ranura_fx`), y sus golpes
    /// dados y actualizaciones en contacto.
    fx_hab: bool,
    hab_def: Hab,
    hab_golpes: i8,
    hab_contacto: i8,
    /// Held flag 0x4C / 0x4D: la habilidad de id 1 acaba de terminar.
    susto: bool,
    /// La animación (`anim_n`) cuya onda (0x42) o estallido de Max Power ya pegó.
    explosion_hecha: Option<u32>,
    /// El modelo no se dibuja (flag 0x26 durante el desvanecimiento de BtlAct_SkillTeleport).
    pub oculto: bool,
    /// Stick x de este cuadro (giro de la cámara libre) y cámara por actualizar después de `aplicar_raiz`.
    ult_sx: f32,
    cam_pendiente: bool,
    /// Cámara por actualizar al acabar el paso (`camara_tras_escenario`).
    cam_despues: bool,
    /// Cuadros que quedan con la cámara sostenida (flag 0xCC: 2 cuadros por actualización de 30 Hz).
    sostener_cam: u8,
    /// `anim_n` que vio la cámara y los pasos que le quedan como animación nueva (BtlAnim_IsNew).
    cam_anim: (u32, u8),
    /// La acción del juego de la reacción en curso (`colocar_reaccion`).
    pub reac_id: u16,
    /// Secuencia de un rush: fotogramas de los pasos ya hechos (BtlCharApi_GetChargedUnkC78: suma de stepFrame[i] + 1).
    seq_t0: f32,
    /// Actualizaciones esperadas en el último fotograma de un paso a que se recargue un modelo con la ropa rota.
    seq_ropa: i32,
    /// `Victima::libre` en este paso.
    seq_libre: bool,
    /// La ropa del rival / la propia ya se rompió (BtlMemberGauge +0x20): no se vuelve a esperar.
    pub ropa_rota: [bool; 2],
    /// BtlChange_IsLoadedFor del modelo con la ropa rota que se pide (`pide_ropa`): el bucle principal lo lee en segundo plano.
    pub ropa_lista: bool,
    /// Empuje de un golpe parado en pleno combo (`empujar_combo`).
    impulso: [f32; 2],
    /// Posición guardada al empezar el 0x104 (BtlChar_SavePlacement).
    pos_104: [f32; 3],
    /// La técnica en curso dispara (rayo): para el flag 0xD5 de la cámara (lo pone `paso`, que tiene los parámetros).
    cam_tec_rayo: bool,
    /// Un disparo de una técnica que agarra alcanzó al rival (flag 0x72): ranura.
    agarre_tec: Option<u8>,
    /// Flag 0x73: la técnica atrapó (0x12A + ranura − 2 en la próxima actualización).
    cierre_tec: bool,
    /// El rival es un gigante (BtlParam_GetUnk2 = 4): las técnicas que atrapan no le hacen nada (BtlColl_GuardRush).
    pub rival_gigante: bool,
    /// Ki blast (BtlAct_KiBlastHandler): la próxima sale con la otra mano (+0xDE8), pulsación en cola, disparos
    /// seguidos (+0xDE0) y cuenta atrás de 30 actualizaciones que los pone a 0 (+0xDE4), lado de la dispersión
    /// (flag 0x8D), generador de números.
    kb_otra: bool,
    /// Animación del último ki blast (para el HUD de depuración).
    pub kb_ultima: usize,
    kb_cola: bool,
    kb_serie: i32,
    kb_t: i32,
    kb_lado: bool,
    /// Contador de series de los disparos (LanzKb::serie).
    disp_serie: u16,
    /// Ki blast cargado (BtlAct_ChargedKiBlastHandler): carga (+0xDEC, el progreso de 0x7C al soltar) y BLAST mantenido
    /// 6 actualizaciones durante un ki blast (queda en cola como la pulsación).
    kb_carga: f32,
    kb_cola_cargado: bool,
    /// Dirección de apuntado del disparo que se está creando (`dir_kb`).
    kb_dir: Option<[f32; 3]>,
    azar: u32,
    /// fighter + 0x1288 (BtlColl_AddActionBit, src/battle/btl_char_coll_b.c:1677): las clases de acción que los grupos
    /// de decisión alcanzados ofrecen en este paso, con entrada o sin ella ("mark N" de include/battle/btl_act_i.h:64).
    /// Solo la lee la IA del oponente (ia/ia.rs). A cero al empezar cada paso (BtlColl_ClearActionBits).
    marcas: core::cell::Cell<u64>,
    /// Choques (acciones 0xFA..0xFC).
    pub choque: LuchadorChoque,
    /// Acciones 5 y 6 (BtlAct_Action05), que solo pide el guion de la historia: embiste al rival hasta topar, con el flag 0x47 (false) o
    /// 0x48 (true).
    pub embiste: Option<bool>,
}

pub fn ang(a: f32) -> f32 {
    // con un valor enorme restar 2π no lo cambia y el bucle no acabaría nunca
    if !(a >= -1.0e4 && a <= 1.0e4) {
        return 0.0;
    }
    let mut a = a;
    while a > PI {
        a -= 2.0 * PI;
    }
    while a < -PI {
        a += 2.0 * PI;
    }
    a
}

/// atan2 (aproximación polinómica, error < 0.005 rad).
pub fn atan2(y: f32, x: f32) -> f32 {
    if x == 0.0 && y == 0.0 {
        return 0.0;
    }
    let (ax, ay) = (abs(x), abs(y));
    let a = if ax > ay { ay / ax } else { ax / ay };
    // atanf con error de 1e-7 (el atan2f del juego es exacto): con el polinomio corto de antes, hasta 0.01°, el rumbo y la
    // cámara no se compensaban al dar vueltas al rival (t49/02)
    let (a, base) = if a > 0.414_213_56 { ((a - 1.0) / (a + 1.0), PI / 4.0) } else { (a, 0.0) };
    let s = a * a;
    let p = ((8.053_744_5e-2 * s - 1.387_768_6e-1) * s + 1.997_771_1e-1) * s - 3.333_295e-1;
    let mut r = base + p * s * a + a;
    if ay > ax {
        r = PI / 2.0 - r;
    }
    if x < 0.0 {
        r = PI - r;
    }
    if y < 0.0 { -r } else { r }
}

pub trait Raiz {
    fn raiz(self) -> f32;
}
impl Raiz for f32 {
    fn raiz(self) -> f32 {
        crate::sqrt(self)
    }
}
/// floorf para valores pequeños (los plazos: decenas de actualizaciones).
fn suelo(a: f32) -> f32 {
    let t = a as i32 as f32;
    if t > a { t - 1.0 } else { t }
}
fn abs(a: f32) -> f32 {
    if a < 0.0 { -a } else { a }
}

pub fn sin(a: f32) -> f32 {
    unsafe { psp::math::sinf(a) }
}
pub fn cos(a: f32) -> f32 {
    unsafe { psp::math::cosf(a) }
}
/// Mathf_Acos para c en −1..1: atan2(√(1 − c²), c).
fn acos(c: f32) -> f32 {
    let c = c.clamp(-1.0, 1.0);
    atan2((1.0 - c * c).max(0.0).raiz(), c)
}

/// BtlMove_CalcJumpSpeed: velocidad de subida (unidades del juego por actualización) que sube `altura` contra la
/// gravedad de 50 km/h por actualización.
fn vel_salto(altura: f32) -> f32 {
    let g = kmh(50.0) / 0.1; // BTL_KMH(50) en unidades del juego
    let mut h = altura;
    let mut v = 0.0f32;
    for _ in 0..10000 {
        h -= v;
        v += g;
        if h < 0.0 {
            v += (1.0 - -h / v) * g - g;
            break;
        }
    }
    v
}

impl Batalla {
    #[inline(never)]
    pub fn nuevo() -> Self {
        Batalla {
            pelea: true,
            pos: [0.0, 0.0, 3.0],
            yaw: PI,
            opp: [0.0, 0.0, -3.0],
            accion: Accion::Neutral,
            anim: 0,
            bucle: true,
            f: 0.0,
            largo: 1.0,
            capa: None,
            mix: 0.0,
            lean: 0.0,
            inclinacion: 0.0,
            tec_apunta: 0.0,
            sin_dir: 0,
            ki: 40000.0,
            // al empezar: 1 stock (el reparto inicial del combate no se ha localizado en la descompilación; la barra se
            // llena sola, ver BtlAct_UpdateGauges)
            blast: 100000,
            blast_max: 600000,
            blast_tope: 0,
            max_power: 0,
            estallido_mp: false,
            potenciado: false,
            mp_quieta: false,
            medidor: 0,
            drenaje: 0.0,
            drenaje_99: false,
            vuelo: false,
            rumbo: PI,
            v: 0.0,
            mdir: [0.0, -1.0],
            vy: 0.0,
            bono: 1.0,
            vy_obj: None,
            dy: 0.0,
            desvio: [0.0; 2],
            lento: 0,
            cabeceo: 0.0,
            f_ant: 0.0,
            anim_recien: false,
            disparo_visto: (0, 0.0),
            f_act: 0.0,
            radio_par: 0.9,
            partes_golpe: 1,
            libre: [0.0; 3],
            separa: false,
            giro_resto: None,
            sep_medio: None,
            hecho: [0.0; 2],
            subida: false,
            sube: false,
            decidiendo: false,
            ent: Entrada::default(),
            ent_pend: Entrada::default(),
            anim_avanzada: false,
            congelado: false,
            hay_congelado: false,
            retener: 0,
            perdido: false,
            ciego: 0,
            velo: 0,
            cegado: false,
            rival_oculto: false,
            giro_raiz: 0.0,
            busq_ang: 0.0,
            busq_alc: 0.0,
            busco: false,
            postura: 0x67,
            atk_id: 0,
            tec_rapida: false,
            contra_70: false,
            cpu: false,
            humano: false,
            solo_vista: false,
            piloto: false,
            rival_refleja: false,
            blast_cargado_llega: false,
            contacto: None,
            pos_ini: [0.0; 3],
            orbita: None,
            orbita_medio: None,
            recorte: [0.0; 2],
            anim_ejec: usize::MAX,
            tick: false,
            rush_ant: false,
            rush_t: 0,
            dash_ant: false,
            dash_desde: 1000,
            dash_suelto: 1000,
            guardia_ant: false,
            subir_ant: false,
            bajar_ant: false,
            subir_desde: 1000,
            bajar_desde: 1000,
            blast_ant: false,
            blast_t: 0,
            dir_ant: 0,
            stick_ant: 0.0,
            cola: None,
            corte: 0.0,
            trabajo: 0,
            cont: 0,
            id: 0,
            rush_paso: 0,
            rapido_paso: 0,
            rush_mitad: false,
            rush_cola: false,
            carga_t: 0.0,
            carga_n: 0.0,
            carga_llena: 0,
            andar_dir: None,
            andar_escala: 1.0,
            e6_decide: false,
            rumbo_e6: 0.0,
            yaw_e6: 0.0,
            recuperado: false,
            carga_perfecta: false,
            smash_total: false,
            efectos_hechos: false,
            kb_hechos: 0,
            kb_ultimo: 0,
            kb_aparte: false,
            tec_tras_paso: None,
            va_paso: 0,
            va_cont: 0,
            va_anim: 0x5F,
            cadena_hd: 0,
            cadena_va: 0,
            rival_volando: false,
            rival_alto: None,
            opp_altura: None,
            radio_esfera: crate::colision::RADIO_CUERPO,
            rival_esferas: ([[0.0; 4]; 32], 0),
            teletransporte: false,
            rival_ko: false,
            neutral_t: 0,
            burlas: 0,
            rival_id: 0xB,
            rival_85: false,
            desv_83: false,
            blast_llega_90: false,
            tec_llega_90: false,
            tec_en_camino: false,
            rival_desvia: false,
            rival_rebota: false,
            rival_anim: 0,
            propio: PROPIO0,
            devuelto: None,
            lado_p: false,
            desviados: 0,
            desviados_cobrados: 0,
            atk_sig: AtaquePrep::default(),
            atk: AtaquePrep::default(),
            atk_parte: 0,
            atk_cola: 0,
            previa_sig: 0,
            desv_t: 0,
            desv_paso: 0,
            previa_f: 0,
            atasco: 0,
            toque: false,
            toque_pausa: 0,
            toque_rafagas: 0,
            desliz_paso: [0.0; 3],
            desliz_mira: [0.0; 3],
            desliz_n: 0,
            desliz_dy: 0.0,
            empuje: 0,
            golpe_nuevo: false,
            parado: false,
            rival_yaw: 0.0,
            circ_base: 0.0,
            circ_lento: 0,
            dash_z_toque: 0,
            rival_agarrado: false,
            gigante: false,
            estampa: false,
            estampa_t: 0,
            rival_pelvis: None,
            rival_cabeza: None,
            rival_pecho: None,
            rival_vel: [0.0; 3],
            forzado_ya: false,
            orbita_hecha: None,
            opp_ini: [0.0; 3],
            opp_accion: [0.0; 3],
            pos_accion: [0.0; 3],
            a_medias: false,
            antes_del_golpe: (false, 0.0),
            dist_paso: 0.0,
            rival_propio: [0.0; 3],
            propio_1: [0.0; 3],
            defensa: Defensa { absorbe: false, t1068: -30, t106c: -30, t1070: -30, t1074: -15,
                t1078: -30, t107c: -30, t1080: -1,
                               t1080_ant: -1 },
            def_guardia_ant: false,
            def_rush_ant: false,
            def_dir_ant: 0,
            def_dir: 0,
            def_guardia_p: false,
            def_arriba_p: false,
            def_rush_p: false,
            def_lado_p: false,
            esquivo: false,
            mov_real: 0.0,
            golpeado: false,
            salud_ratio: 1.0,
            cuadro: 0,
            forzado: None,
            sin_arranque: false,
            golpe_anim_n: u32::MAX,
            golpes_anim: 0,
            acc_t: 0,
            son_kb: [None; 4],
            sacude: None,
            pisoton: 0,
            tec_flags_a: [0; 3],
            entradas: 0,
            pide_desv: 0,
            desv_entrada: 0,
            remate_antes: 0,
            vaiven_n: 0,
            anim_pedida: None,
            pedida_sigue: false,
            sin_suelo: 0,
            en_techo: false,
            en_fondo: false,
            detenido: false,
            postura_guardia: 0xEF,
            n_disparos: 1,
            por_encima: false,
            rival_por_encima: false,
            evasiones: 0,
            rival_evasiones: 0,
            bandera_90: false,
            rival_90: false,
            rival_en_45: false,
            remate_alt: false,
            acierto: false,
            persigue: false,
            pdir: [0.0; 3],
            salto_dash: false,
            salto_lanzado: false,
            cam: CamaraJuego::nueva(),
            altura: 1.9,
            cuerpo: crate::colision::Cuerpo::nuevo(),
            agua: Default::default(),
            no_vuela: false,
            ring: Default::default(),
            cuerpo_ant: None,
            atraviesa: false,
            despedido: false,
            dano_objeto: 0,
            fijado: true,
            evento: None,
            disparo: None,
            efe: EfeTec::default(),
            golpe: None,
            ventanas: None,
            ventana_ult: -1,
            ventana_hecha: false,
            proyectiles: [None; 4],
            rival_golpeable: true,
            rival_guardia: false,
            tec_ranura: 2,
            fase: Fase::Inicio,
            tec_t: 0.0,
            tec_disparado: false,
            vol_dano: (0, 0),
            vol_varios: (0, 0, 0, 0),
            vol_agarra: (false, false),
            vol_esc: 0.05,
            partner_pedido: false,
            partner_listo: false,
            partner_anim: None,
            partner_f: 0.0,
            tec_carga: 0.0,
            tec_carga_t: 0,
            tec_suelta: false,
            nombre: None,
            tec_9c: false,
            tec_clase: false,
            tec_9d: false,
            acepta_aviso: false,
            tec_rush_ant: true,
            tec_rush_p: false,
            tec_blast_p: false,
            tec_etapa: 0,
            tec_sub: 0,
            dano_propio: 0,
            cae: false,
            enfriamiento: 0.0,
            tr_fx: 0,
            tr_voz: 0,
            fx_brillo: false,
            tr_listo: true,
            cambios: Cambios::default(),
            rival_tecnica: false,
            cambio: EnCambio::NADA,
            corte_tr: None,
            tr_esperas: [0; 2],
            relevo: Relevo::NADA,
            puede_relevo: false,
            historia: false,
            stats: crate::estadisticas::Estadisticas::nuevo(),
            rival_objetos: Objetos::NADA,
            rival_maldad: 1.0,
            librado: false,
            puestas: Puestas::default(),
            seg_t: 0,
            segundo: false,
            rival_libra: false,
            rival_carrera: Carrera::default(),
            rebota: false,
            cura: 0,
            stats_tecnica: false,
            cerca_flag: false,
            seq_base: [0.0; 3],
            seq_alza: [0.0; 3],
            empujon: [0.0; 3],
            seq_yaw: 0.0,
            seq_anim: usize::MAX,
            seq_unk50: false,
            seq_tabla: false,
            lugar_paso: [[None; 5]; 3],
            anim_n: 0,
            raiz_prev: None,
            hab_ranura: 0,
            hab_cine: false,
            hab_t: 0,
            fx_hab: false,
            hab_def: Hab::default(),
            hab_golpes: 0,
            hab_contacto: 0,
            susto: false,
            explosion_hecha: None,
            oculto: false,
            ult_sx: 0.0,
            cam_pendiente: false,
            cam_despues: false,
            sostener_cam: 0,
            cam_anim: (0, 0),
            reac_id: 0,
            seq_t0: 0.0,
            seq_ropa: 0,
            seq_libre: false,
            ropa_rota: [false; 2],
            ropa_lista: true,
            impulso: [0.0; 2],
            pos_104: [0.0; 3],
            cam_tec_rayo: false,
            agarre_tec: None,
            cierre_tec: false,
            rival_gigante: false,
            kb_otra: false,
            kb_ultima: 0,
            kb_cola: false,
            kb_serie: 0,
            kb_t: 0,
            kb_lado: false,
            disp_serie: 0,
            kb_carga: 0.0,
            kb_cola_cargado: false,
            kb_dir: None,
            azar: 0x1234567,
            marcas: core::cell::Cell::new(0),
            choque: LuchadorChoque::nuevo(),
            embiste: None,
        }
    }

    fn poner(&mut self, a: Accion, anim: usize, bucle: bool) {
        self.accion = a;
        self.anim(anim, bucle);
    }

    fn anim(&mut self, anim: usize, bucle: bool) {
        if self.anim != anim {
            self.anim = anim;
            self.f = 0.0;
            self.f_ant = 0.0;
            self.retener = 0;
            self.anim_n = self.anim_n.wrapping_add(1);
        }
        self.bucle = bucle;
    }

    /// Empieza `anim` desde el fotograma 0 aunque ya sea la actual (BtlAnim_Play de la misma animación): cuenta como
    /// animación nueva para el movimiento de raíz (flag 0x2B, `anim_n`).
    fn reiniciar_anim(&mut self, anim: usize) {
        self.anim = anim;
        self.f = 0.0;
        self.f_ant = 0.0;
        self.retener = 0;
        self.anim_n = self.anim_n.wrapping_add(1);
    }

    /// Cambia de animación con fundido (BtlAnim_Play / BtlAnim_Request con tiempo de mezcla).
    fn anim_fundido(&mut self, anim: usize, bucle: bool, seg: f32) {
        if self.anim != anim {
            self.fundido(seg);
        }
        self.anim(anim, bucle);
    }

    /// BtlAnim_Request desde la fase 1 de una acción: la animación empieza en la actualización siguiente.
    fn pedir_anim(&mut self, anim: usize, bucle: bool, seg: f32) {
        self.anim_pedida = Some((anim, bucle, seg, self.accion, self.anim_n));
        self.pedida_sigue = false;
    }

    /// BtlAnim_RequestKeep: como `pedir_anim`, pero la animación nueva sigue en el fotograma de la anterior.
    fn pedir_anim_sigue(&mut self, anim: usize, bucle: bool, seg: f32) {
        self.pedir_anim(anim, bucle, seg);
        self.pedida_sigue = true;
    }

    /// BtlAnim_Advance con el bit 1: la animación espera en el fotograma 0 mientras dura su fundido. BtlAnim_Play lo
    /// deja en 1 − paso y cada avance le quita otro (30 × seg actualizaciones), así que son dos menos de las que dura.
    fn esperar_fundido(&mut self, seg: f32) {
        let n = (seg * 30.0 - 0.01) as i32 + 1; // hacia arriba
        self.retener = ((n - 2).max(0) * 2) as u8;
    }

    /// Tiempo de mezcla de la próxima animación (BtlAnim_Play(…, blend)): del modelo del jugador, o del rival en la
    /// batalla del oponente con IA (anim::pedir_fundido_lado).
    fn fundido(&self, seg: f32) {
        crate::anim::pedir_fundido_lado(self.cpu as usize, seg);
    }

    /// Línea del registro de diagnóstico (registro.rs), solo la del jugador.
    fn linea(&self, partes: &[&[u8]]) {
        if !self.cpu {
            crate::registro::linea(partes);
        }
    }

    /// (BtlAnim_Advance / AdvanceThen: la acción o la animación siguiente entra en la actualización que sigue a la que
    /// llegó al final, así que una animación dura largo / 2 actualizaciones redondeado hacia arriba.)
    fn termino(&self) -> bool {
        !self.bucle && self.tick && self.f_ant >= self.largo - 0.1
    }

    /// Progreso de la animación (BtlAnim_GetProgress).
    pub fn progreso(&self) -> f32 {
        // la fase de decisión ve el fotograma con el que acabó la actualización anterior
        let f = if self.decidiendo { self.f_ant } else { self.f };
        if self.largo > 0.0 { (f / self.largo).min(1.0) } else { 1.0 }
    }

    /// BtlMove_TurnModelYaw(36°, 0.3) repartido en dos cuadros: el modelo gira hacia `objetivo` un
    /// max(1.8°, 0.3 · diferencia) por actualización, como mucho `tope` (radianes por actualización). El primer paso
    /// echa la cuenta de la actualización y gira la mitad; el segundo, lo que queda (`giro_resto`, que `mover_raiz` suma
    /// ya en el primero: en el juego la raíz entera va con el rumbo ya girado; t18/03).
    fn girar_con(&mut self, objetivo: f32, tope: f32, ritmo: f32) {
        if !self.tick {
            if let Some(d) = self.giro_resto.take() {
                self.yaw = ang(self.yaw + d);
                return;
            }
        }
        let d = ang(objetivo - self.yaw);
        let paso = (abs(d) * ritmo).max(grados(1.8)).min(tope);
        let d = if abs(d) <= paso { d } else if d < 0.0 { -paso } else { paso };
        self.yaw = ang(self.yaw + d * 0.5);
        self.giro_resto = if self.tick { Some(d * 0.5) } else { None };
    }

    fn girar(&mut self, objetivo: f32) {
        self.girar_con(objetivo, grados(36.0), 0.3);
    }

    /// Un giro por actualización de 30 Hz, entero en el primer paso y nada en el segundo: en el juego se gira y luego
    /// se avanza la actualización entera con ese rumbo. Con medio giro en cada paso el arco salía por dentro.
    fn por_act(&self, x: f32) -> f32 {
        if self.tick { x } else { 0.0 }
    }

    /// Flag 0x3F (sin empuje fuera del rival) en las acciones portadas que lo levantan: la secuencia de los rush
    /// (BtlSuper_SetRushFlags, src/battle/btl_act_f.c), la transformación (BtlActChange_SetFlags), el lanzamiento
    /// (BtlAct_Throw, src/battle/btl_act_h_b.c), aparecer detrás 0x2D y el pegarse al rival de la 0x2B
    /// (BtlMove_SnapToOpponent); y el 0xAE, que se levanta cuando el rival tiene el 0x3F: agarrado (BtlAct_Thrown).
    fn sin_empuje(&self) -> bool {
        let propio = match self.accion {
            Accion::Tecnica => matches!(self.fase, Fase::Secuencia | Fase::Cierre),
            Accion::Transformacion | Accion::Relevo | Accion::AparecerDetras | Accion::AparecerDelante | Accion::Deslizar => true,
            Accion::Agarre => matches!(self.anim, 0x96..=0x98 | 0x188..=0x18A),
            Accion::DesvAtaque => self.desv_paso >= 2,
            Accion::Arrastre => true, // BtlAct_DragDown
            _ => false,
        } || self.teletransporte;
        // el rival con el 0x3F: agarrado (0xB8), arrastrado (0xBF, BtlAct_DraggedDown) o atrapado (0x133)
        propio || self.rival_agarrado || matches!(self.rival_id, 0xBF | 0x133)
    }

    /// BtlMove_PushOut (src/battle/btl_char_move.c), etapa 7: un plano vertical entre los dos, con la normal de las
    /// posiciones al empezar el cuadro (de este luchador hacia el rival, en horizontal) y puesto a los dos radios (0.9
    /// en el port) delante del rival; si el luchador ha quedado detrás, vuelve a su lado por la profundidad, repartida
    /// según lo que cada uno se acercó en el cuadro. Así un paso más largo que la separación no atraviesa al rival.
    /// Sin el objetivo fijado (flag 5) solo con las alturas solapadas (la diferencia dentro de la altura de cada uno).
    /// El rival del port se mueve después del jugador: su avance en este cuadro cuenta como 0. Sin empuje con el flag
    /// 0x3F propio o el 0xAE (el rival lo tiene): ver `sin_empuje`. Sin portar: los flags 0x1A / 0xAD (con altura) y
    /// el empuje propio del rival (con los dos quietos, el jugador hace su mitad).
    fn empujar_fuera(&mut self) {
        self.empujar_fuera_plano();
    }

    /// BtlMove_RequestOrbit (btl_char_move.c:1224): solo con el objetivo fijado (flag 5); distancias en el mundo
    /// del port (las del juego / 10).
    fn pedir_orbita(&mut self, cerca: f32, lejos: f32) {
        if self.fijado {
            self.orbita = Some((cerca, lejos));
        }
    }

    /// BtlMove_ApplyOrbit (btl_char_move.c:1236), etapa 7 tras BtlMove_PushOut: corrige el paso para que lo que se
    /// mueve de lado no aleje del rival (la parte del movimiento hacia él o desde él se queda: con el stick hacia
    /// delante se acerca) y gira el rumbo, el modelo y la dirección del movimiento el ángulo recorrido alrededor de él;
    /// del todo más allá de `lejos`, nada dentro de `cerca`, proporcional entre las dos. Con el objetivo fijado, andar
    /// o
    /// hacer el dash de lado da vueltas al rival en vez de irse en línea recta. El rumbo del port es π − el del juego,
    /// así que el giro va con el signo contrario al del C.
    #[inline(never)]
    fn aplicar_orbita(&mut self) {
        // Una corrección por actualización de 30 Hz, como en el juego: en el primer paso se calcula con el movimiento
        // entero que va a hacer (el doble del hecho) y se pone la mitad; en el segundo, con el de verdad, se pone lo
        // que falta. El rumbo y la dirección giran al acabar la actualización. Dos correcciones de medio paso cada una
        // se desviaban unas décimas de grado por actualización a 2000 km/h (t37/03, t18/03)
        let previo = if self.tick { None } else { self.orbita_medio.take() };
        (self.orbita_medio, self.orbita_hecha) = (None, None);
        let (Some((cerca, lejos)), true) = (self.orbita, self.fijado) else { return };
        if self.tick {
            let b = self.pos_ini;
            let fin = [b[0] + (self.pos[0] - b[0]) * 2.0, b[1], b[2] + (self.pos[2] - b[2]) * 2.0];
            let (m, a) = Self::giro_orbita(self.opp_final(), b, fin, cerca, lejos).unwrap_or(([0.0; 2], 0.0));
            let (m, a) = ([m[0] * 0.5, m[1] * 0.5], a * 0.5);
            let libre = [self.pos[0], self.pos[2]];
            self.pos[0] += m[0];
            self.pos[2] += m[1];
            self.yaw = ang(self.yaw + a);
            self.orbita_medio = Some((b, m, a, libre));
            return;
        }
        let ini = self.pos_ini;
        let (b, m0, a0, libre) = previo.unwrap_or((ini, [0.0; 2], 0.0, [ini[0], ini[2]]));
        // el giro sale del movimiento entero sin recortar: contra el borde, el dash de lado (t48/06) giraba de más
        let fin = [libre[0] + self.pos[0] - ini[0], self.pos[1], libre[1] + self.pos[2] - ini[2]];
        self.pos[0] -= m0[0];
        self.pos[2] -= m0[1];
        let (m, a) = Self::giro_orbita(self.opp, b, fin, cerca, lejos).unwrap_or(([0.0; 2], 0.0));
        self.pos[0] += m[0];
        self.pos[2] += m[1];
        self.yaw = ang(self.yaw - a0);
        self.girar_con_orbita(a);
        self.orbita_hecha = Some((b, fin, m, a, [cerca, lejos], self.pos));
    }

    /// La órbita se hace con los dos ya separados (etapa 7: BtlMove_PushOut y BtlMove_ApplyOrbit de cada uno): lo que hizo `aplicar_orbita`
    /// en su paso, con el rival a medias, por lo que sale con él en `opp`, su sitio (t73/02).
    #[inline(never)]
    pub fn rehacer_orbita(&mut self, opp: [f32; 3]) {
        let Some((b, fin, m0, a0, [cerca, lejos], p)) = self.orbita_hecha.take() else { return };
        if self.tick || self.congelado {
            return;
        }
        let cur = [fin[0] + self.pos[0] - p[0], fin[1], fin[2] + self.pos[2] - p[2]];
        let (m, a) = Self::giro_orbita(opp, b, cur, cerca, lejos).unwrap_or(([0.0; 2], 0.0));
        self.pos[0] += m[0] - m0[0];
        self.pos[2] += m[1] - m0[1];
        self.girar_con_orbita(a - a0);
        self.recortar();
    }

    fn girar_con_orbita(&mut self, a: f32) {
        self.yaw = ang(self.yaw + a);
        self.rumbo = ang(self.rumbo + a);
        // pose->dir también gira, y es lo que mira BtlAct_GetVelDirRelCam en la actualización siguiente (8 / 9 al andar
        // cerca; con el peso entero, de lejos, gira lo mismo que la cámara y sigue en 8: t32/07)
        if let Some(d) = self.andar_dir.as_mut() {
            *d = ang(*d + a);
        }
        let (sa, ca) = (sin(a), cos(a));
        self.mdir = [self.mdir[0] * ca + self.mdir[1] * sa, -self.mdir[0] * sa + self.mdir[1] * ca];
    }

    /// Lo que corrige `aplicar_orbita` a un movimiento de `base` a `cur`: desplazamiento (x, z) y giro.
    fn giro_orbita(opp: [f32; 3], base: [f32; 3], cur: [f32; 3], cerca: f32, lejos: f32) -> Option<([f32; 2], f32)> {
        let db = [opp[0] - base[0], opp[2] - base[2]];
        let dc = [opp[0] - cur[0], opp[2] - cur[2]];
        let l_base = (db[0] * db[0] + db[1] * db[1]).raiz();
        let l = (dc[0] * dc[0] + dc[1] * dc[1]).raiz();
        let mut w = 1.0;
        if l <= lejos {
            if l <= cerca {
                return None;
            }
            w = (l - cerca) / (lejos - cerca);
        }
        if l_base < cerca {
            return None;
        }
        let k = 1.0 - (db[0] * dc[0] + db[1] * dc[1]) / (l_base * l_base);
        let e = [dc[0] + db[0] * k, dc[1] + db[1] * k];
        let l_e = (e[0] * e[0] + e[1] * e[1]).raiz();
        if l_e < 0.001 {
            return None;
        }
        let g = (l_e - l_base) / l_e * w;
        let c = ((db[0] * e[0] + db[1] * e[1]) / (l_base * l_e)).min(1.0);
        let mut a = acos(c);
        if w < 1.0 {
            a *= w;
        }
        // signo del juego: dBase.z·e.x − dBase.x·e.z < 0 -> −a, con z del juego = −z del port; y giro del port = −a
        if db[1] * e[0] - db[0] * e[1] <= 0.0 {
            a = -a;
        }
        Some(([e[0] * g, e[1] * g], a))
    }

    fn empujar_fuera_plano(&mut self) {
        if self.tick {
            self.empuje = 0;
        }
        self.libre = self.pos;
        self.hecho = [0.0; 2];
        self.separa = !self.sin_empuje();
        if !self.separa {
            return;
        }
        let base = self.opp;
        if self.mira_alturas() && !self.a_su_altura(base[1]) {
            return;
        }
        let d = [base[0] - self.pos_ini[0], base[2] - self.pos_ini[2]];
        let l = (d[0] * d[0] + d[1] * d[1]).raiz();
        if l < 0.001 {
            return;
        }
        let n = [d[0] / l, d[1] / l];
        let mov = [self.pos[0] - self.pos_ini[0], self.pos[2] - self.pos_ini[2]];
        let h0 = (n[0] * mov[0] + n[1] * mov[1]).max(0.0);
        let h1 = 0.0f32;
        let ratio = if h0 + h1 < 0.001 { 0.5 } else { h0 / (h0 + h1) };
        // distancia con signo al plano: (base - pos) · n - radios
        let lado = (base[0] - self.pos[0]) * n[0] + (base[2] - self.pos[2]) * n[1] - self.radio_par;
        let prof = (lado + h0) * ratio - h0;
        if prof < 0.0 {
            self.pos[0] += n[0] * prof;
            self.pos[2] += n[1] * prof;
            self.hecho = [n[0] * prof, n[1] * prof];
            // flags 0x5E y, con la prueba de alturas, 0x5F
            self.empuje |= if self.mira_alturas() { 3 } else { 1 };
        }
    }

    /// BtlMove_PushOut: la prueba de alturas, sin el objetivo fijado (flag 5) o con el flag 0x1A o el 0xAD.
    fn mira_alturas(&self) -> bool {
        !self.fijado || self.por_encima || self.rival_por_encima
    }

    /// El rival, en `y` al empezar el paso, no está más arriba que la altura propia ni más abajo que la suya.
    fn a_su_altura(&self, y: f32) -> bool {
        // +Y del juego hacia abajo: d.y = opp.y - own.y del juego = own.y - opp.y del port
        let dy = self.pos_ini[1] - y;
        -self.altura <= dy && dy <= self.opp_altura.unwrap_or(self.altura)
    }

    /// BtlMove_PushOut con el rival ya movido (el juego separa a los dos en la etapa 7, con las posiciones del
    /// principio y
    /// las de después de moverse los dos): el del paso se hizo con la posición anterior del rival y lo dejaba un paso
    /// por detrás de lo que huye. `rival0` / `rival1`: el rival al empezar el paso y movido, sin separar.
    ///
    /// El juego separa una vez por actualización de 30 Hz, con el movimiento entero y la línea entre los dos del
    /// principio. El primer paso hace lo mismo con su medio movimiento; el segundo rehace la cuenta con los dos medios
    /// y cambia lo que puso el primero por lo que sale de la actualización entera (t18/03: empezando pegado al rival,
    /// 0.4° de más que a 60 metros eran 70 cm).
    #[inline(never)]
    pub fn separar(&mut self, rival0: [f32; 3], rival1: [f32; 3]) {
        let cuenta = self.cuenta_separar(rival0, rival1);
        self.sep_medio = None;
        let Some((ini, rival0, q, mov_r, n, prof, hecho_1)) = cuenta else { return };
        // lo que el paso ya había separado (y la órbita, que se queda)
        let hecho = self.hecho;
        self.pos[0] += n[0] * prof - hecho[0] - hecho_1[0];
        self.pos[2] += n[1] * prof - hecho[1] - hecho_1[1];
        self.hecho = [n[0] * prof, n[1] * prof];
        self.recortar();
        if self.tick {
            self.sep_medio = Some((ini, rival0, [q[0] - ini[0], q[2] - ini[2]], mov_r, self.hecho));
        }
        if prof < 0.0 {
            self.empuje |= if self.mira_alturas() { 3 } else { 1 };
        }
    }

    /// Dónde lo va a dejar `separar`, con lo que le falta por moverse (`raiz_pendiente`).
    pub fn donde_separado(&mut self, rival0: [f32; 3], rival1: [f32; 3], mas: [f32; 2]) -> [f32; 3] {
        let libre = self.libre;
        self.libre = [libre[0] + mas[0], libre[1], libre[2] + mas[1]];
        let (n, h) = match self.cuenta_separar(rival0, rival1) {
            Some((_, _, _, _, n, prof, h)) => ([n[0] * prof, n[1] * prof], [self.hecho[0] + h[0], self.hecho[1] + h[1]]),
            None => ([0.0; 2], [0.0; 2]),
        };
        self.libre = libre;
        [self.pos[0] + mas[0] + n[0] - h[0], self.pos[1], self.pos[2] + mas[1] + n[1] - h[1]]
    }

    /// La cuenta de `separar`: principio de los dos, llegada, movimiento del rival, línea, profundidad y lo que ya separó el primer paso.
    #[allow(clippy::type_complexity)]
    fn cuenta_separar(&self, rival0: [f32; 3], rival1: [f32; 3])
        -> Option<([f32; 3], [f32; 3], [f32; 3], [f32; 2], [f32; 2], f32, [f32; 2])> {
        let previo = if self.tick { None } else { self.sep_medio };
        if !self.separa || self.accion == Accion::Reaccion || self.congelado {
            return None;
        }
        let (ini, rival_ini, q, rival1, hecho_1) = match previo {
            // la actualización entera: del principio del primer paso, con lo que anduvo cada uno en los dos
            Some((ini, r0, mov, mov_r, h)) => (
                ini,
                r0,
                [ini[0] + mov[0] + self.libre[0] - self.pos_ini[0], self.libre[1],
                    ini[2] + mov[1] + self.libre[2] - self.pos_ini[2]],
                [r0[0] + mov_r[0] + rival1[0] - rival0[0], rival1[1], r0[2] + mov_r[1] + rival1[2] - rival0[2]],
                h,
            ),
            None => (self.pos_ini, rival0, self.libre, rival1, [0.0; 2]),
        };
        let rival0 = rival_ini;
        let d = [rival0[0] - ini[0], rival0[2] - ini[2]];
        let l = (d[0] * d[0] + d[1] * d[1]).raiz();
        if l < 0.001 {
            return None;
        }
        if self.mira_alturas() && !self.a_su_altura(rival0[1]) {
            return None;
        }
        let n = [d[0] / l, d[1] / l];
        let mov_r = [rival1[0] - rival0[0], rival1[2] - rival0[2]];
        let base = if mov_r[0] * n[0] + mov_r[1] * n[1] < 0.0 { rival0 } else { rival1 };
        let h0 = (n[0] * (q[0] - ini[0]) + n[1] * (q[2] - ini[2])).max(0.0);
        let h1 = (-(n[0] * (rival1[0] - base[0]) + n[1] * (rival1[2] - base[2]))).max(0.0);
        let ratio = if h0 + h1 < 0.001 { 0.5 } else { h0 / (h0 + h1) };
        let lado = (base[0] - q[0]) * n[0] + (base[2] - q[2]) * n[1] - self.radio_par;
        Some((ini, rival0, q, mov_r, n, ((lado + h0) * ratio - h0).min(0.0), hecho_1))
    }

    /// El radio del escenario (BtlMove_ClampToStage, etapa 8): el juego recorta una vez el movimiento entero de la
    /// actualización, después de separar y de la órbita. Aquí se recorta en cada medio paso y otra vez al separar:
    /// antes se deshace lo recortado, porque la separación quita lo que el borde ya había quitado y el luchador se
    /// metía hacia dentro (t48/04, andando pegado al rival junto al borde).
    fn recortar(&mut self) {
        self.pos[0] -= self.recorte[0];
        self.pos[2] -= self.recorte[1];
        let r = (self.pos[0] * self.pos[0] + self.pos[2] * self.pos[2]).raiz();
        let lim = self.radio_lim();
        let k = if r > lim { lim / r - 1.0 } else { 0.0 };
        self.recorte = [self.pos[0] * k, self.pos[2] * k];
        self.pos[0] += self.recorte[0];
        self.pos[2] += self.recorte[1];
    }

    /// Dónde ha llegado en este paso sin la separación.
    pub fn sin_separar(&self) -> [f32; 3] {
        if self.congelado { self.pos } else { self.libre }
    }

    /// Lo que avanzó en el paso anterior. Los dos pasos de una actualización avanzan lo mismo: es lo que le falta para
    /// donde acaba, que es donde el juego prueba sus golpes (BtlChars_UpdateCollision va después de mover a los dos).
    pub fn avance(&self) -> [f32; 3] {
        if self.congelado {
            return [0.0; 3];
        }
        [self.pos[0] - self.pos_ini[0], self.pos[1] - self.pos_ini[1], self.pos[2] - self.pos_ini[2]]
    }

    /// Para el empuje del rival: la posición del jugador al empezar el cuadro y si tiene el flag 0x3F (al rival le
    /// llega como el 0xAE).
    pub fn empuje_info(&self) -> ([f32; 3], bool) {
        (if self.congelado { self.pos } else { self.pos_ini }, self.sin_empuje())
    }

    /// BtlMove_IsBlockedByOpponent (src/battle/btl_char_move.c): el empuje movió al luchador (flag 0x5E) y, salvo con
    /// la prueba de alturas ya hecha (0x5F), las alturas se solapan: el rival por debajo menos de la mitad de su altura
    /// o por encima menos de la mitad de la propia.
    fn bloqueado_empuje(&self) -> bool {
        if self.empuje & 1 == 0 {
            return false;
        }
        if self.empuje & 2 != 0 {
            return true;
        }
        // to.y del juego (+Y abajo) = altura propia − altura del rival en el port
        let dy = self.pos[1] - self.opp[1];
        if dy > 0.0 { dy < self.opp_altura.unwrap_or(self.altura) * 0.5 } else { -dy < self.altura * 0.5 }
    }

    /// Mueve directamente (acciones que aún no usan la velocidad escalar).
    fn mover(&mut self, dir: [f32; 2], v: f32) {
        self.pos[0] += dir[0] * v;
        self.pos[2] += dir[1] * v;
    }

    /// BtlMove_Advance: la velocidad se acerca a `obj` como mucho `acel` por actualización (en los cuadros de
    /// actualización); el avance (cada cuadro, la mitad) lo hace `integrar`.
    fn avanzar(&mut self, obj: f32, acel: f32) {
        if self.tick {
            self.v = acercar(self.v, obj, acel);
        }
    }

    /// BtlAct_GetHeight (btl_char_action.c:276): altura sobre el suelo de la última sonda.
    pub fn altura_sobre_suelo(&self) -> f32 {
        self.pos[1] - self.cuerpo.suelo
    }

    /// BtlAct_GetFramesToGround (src/battle/btl_char_action.c:305), en actualizaciones: 0 si ya pisa (flag 0xF), aunque no esté
    /// cayendo. Sin eso, quien acababa un ataque de salto ya en el suelo se quedaba en la caída 0x21 sin aterrizar nunca.
    fn cuadros_al_suelo(&self) -> f32 {
        if self.cuerpo.en_suelo {
            0.0
        } else if -self.vy < 0.0001 {
            1.0e6
        } else {
            self.altura_sobre_suelo().max(0.0) / -self.vy
        }
    }

    /// Los ki blasts en el aire, por su sitio en `proyectiles`: dónde van y su radio (EftWater_UpdateBlast).
    pub fn kis(&self) -> [Option<([f32; 3], f32)>; 4] {
        self.proyectiles.map(|q| q.filter(|q| q.ranura < 2 && !q.rayo).map(|q| (q.cabeza, q.radio)))
    }

    pub fn recolocado(&self) -> bool {
        self.sostener_cam > 0
    }

    pub fn radio_cuerpo(&self) -> f32 {
        self.radio_esfera
    }

    /// Centro de la esfera del cuerpo (BtlObjBody_UpdateSphere): x, z de los pies, alto del nodo 0x11 (pecho).
    pub fn centro_cuerpo(&self) -> [f32; 3] {
        let pecho = self.nodo_mundo(0x11)[1] - self.pos[1];
        [self.pos[0], self.pos[1] + crate::colision::alto_centro(pecho, self.radio_cuerpo()), self.pos[2]]
    }

    /// Radio hasta el que llegan los pies (BtlMove_ClampToStage): el interior del escenario (radio - 10 m) menos el
    /// radio del cuerpo; sin colisiones, `RADIO_ESCENARIO`.
    fn radio_lim(&self) -> f32 {
        radio_limite(self.radio_esfera)
    }

    /// Techo de los pies (BtlMove_ClampToStage: techo + media altura, +Y abajo); sin colisiones, 12 m.
    /// Flag 0x18 (BtlMove_ClampToStage): el cruce del choque C, que va por caminos más altos que el techo, y la subida del que
    /// sale en un relevo.
    fn sin_techo(&self) -> bool {
        match self.accion {
            Accion::ChoqueIntercambio => matches!(self.anim, 0x3B | 0x40 | 0x4C | 0x4F),
            Accion::Relevo => self.anim == 0x2F,
            _ => false,
        }
    }

    fn techo_lim(&self) -> f32 {
        crate::colision::limites().map(|(_, t)| t - self.altura * 0.5).unwrap_or(12.0)
    }

    /// Flag 9 (BtlCharApi_TestStageBreakA): los movimientos rápidos que lo levantan en cada actualización, que atraviesan
    /// los objetos rompibles: BtlAct_FastAscend / FastDescendHandler, HomingDash / DragonDash / CircleDash / VanishDash /
    /// RushToAttackHandler, BtlAct_DashSmashHandler, BtlAct_Action6Bto6F y los rush (BtlAct_SuperRush*Handler).
    fn dash_rapido(&self) -> bool {
        match self.accion {
            Accion::SubidaRapida | Accion::BajadaRapida | Accion::DashDragon | Accion::DashCircular | Accion::DashZ
                | Accion::CarreraPrevia | Accion::DashSmash | Accion::GolpeCircular => true,
            Accion::Tecnica => matches!(self.fase, Fase::RushIda | Fase::Secuencia | Fase::Cierre),
            _ => false,
        }
    }

    /// Contacto con el escenario tras moverse en este paso (StgCol_UpdateFighter, StgGround_UpdateFighter,
    /// BtlColl_UpdateGround): lo llama el bucle principal después de `paso` y del movimiento de raíz.
    pub fn colisionar(&mut self) {
        if self.congelado {
            return;
        }
        let alto = self.centro_cuerpo()[1] - self.pos[1];
        let r = self.radio_cuerpo();
        let mut cu = self.cuerpo;
        let p0 = self.cuerpo_ant.unwrap_or(self.pos);
        crate::colision::tomar_tocados();
        cu.segundo = !self.tick;
        let rapido = (self.atraviesa || self.dash_rapido()) && !self.despedido;
        crate::colision::fijar_rompibles(crate::destructibles::rompibles(rapido, self.despedido));
        cu.paso(&mut self.pos, &mut self.vy, r, alto, self.vuelo);
        crate::colision::fijar_rompibles(0);
        // StgCol_FighterBreakObj con el avance de una actualización (dos pasos)
        let avance = core::array::from_fn(|k| (self.pos[k] - p0[k]) * 2.0);
        self.cuerpo_ant = Some(self.pos);
        if let Some(d) = crate::destructibles::luchador(crate::colision::tomar_tocados(), rapido, self.despedido, avance) {
            // BtlColl_UpdateGround: sin flag 0xF; el daño, solo despedido
            cu.en_suelo = false;
            self.dano_objeto += d;
        }
        self.cuerpo = cu;
        // BtlColl_UpdateGround, al acabar la actualización: los flags 0x11 / 0x12, y al hundirse la caída a la mitad
        if !self.tick && self.agua.mirar(crate::agua::del_escenario(), self.pos[1], cu.suelo, self.altura, self.vy) {
            self.vy *= 0.5;
        }
        // el ring del Torneo: BtlMove_ClampToStage (etapa 8) y los flags de BtlColl_UpdateGround
        if !self.tick && crate::torneo::en_uso() {
            if let Some(y) = self.ring.sujetar(self.pos[1], self.cuerpo.suelo, true, false) {
                self.pos[1] = y;
                self.cuerpo.en_suelo = false;
            }
            self.ring.mirar(self.cuerpo.en_suelo.then_some(self.cuerpo.suelo_flags), self.cuerpo.pared_flags);
        }
    }

    /// Posición en el mundo de un nodo del modelo dibujado (anim::nodo_pos, unidades del juego × 0.1, -Y arriba,
    /// girado por el rumbo); sin nodo, el pecho.
    /// Flag 0xBA (BtlChars_UpdateSightFlag, btl_char_flag.c:174): el escenario corta la línea entre las cabezas (nodo 0x2F) de los dos. No
    /// hay golpe cuerpo a cuerpo (BtlHit_IsVoid), aparición detrás del rival, búsqueda ni choque de rayos que la cruce.
    pub fn sin_vista(&self) -> bool {
        let Some(b) = self.rival_cabeza else { return false };
        crate::colision::barrer_esfera(self.nodo_mundo(0x2F), b, 0.001, false).is_some()
    }

    pub fn nodo_mundo(&self, n: u32) -> [f32; 3] {
        // el oponente con IA (cpu.rs) se dibuja como el rival: sus nodos son los del modelo secundario
        let id = if n == 0 { 0x1F } else { n };
        let nodo = if self.cpu { crate::anim::nodo_pos_rival(id) } else { crate::anim::nodo_pos(id) };
        match nodo {
            Some(p) => {
                let (x, y, z) = (p[0] * 0.1, -p[1] * 0.1, -p[2] * 0.1);
                let (s, c) = (sin(self.yaw), cos(self.yaw));
                [self.pos[0] + x * c + z * s, self.pos[1] + y, self.pos[2] - x * s + z * c]
            }
            None => [self.pos[0], self.pos[1] + self.altura * 0.6, self.pos[2]],
        }
    }

    /// Centro del rival (el muñeco mide 1.8).
    /// (BtlOpp_GetNodePos(chr, 0x11): el nodo del pecho del rival tal como está posado, también tumbado.)
    fn blanco(&self) -> [f32; 3] {
        self.rival_pecho.unwrap_or([self.opp[0], self.opp[1] + 0.9, self.opp[2]])
    }

    /// La burla 0x43 ya hecha (los guiones de prueba: en sus combates de partida de la PS2 los dos la habían hecho).
    pub fn sin_burla(&mut self) {
        self.burlas = 1;
    }

    /// Semilla del generador (los guiones de prueba).
    pub fn sembrar(&mut self, s: u32) {
        self.azar = s;
    }

    /// 0..1 (generador lineal congruente; el juego usa BtlChar_RandF).
    fn azar(&mut self) -> f32 {
        self.azar = self.azar.wrapping_mul(1103515245).wrapping_add(12345);
        ((self.azar >> 8) & 0xFFFF) as f32 / 65536.0
    }

    /// Historial de botones -> bits de comando del juego (BtlInput_BuildCommands; umbrales en actualizaciones × 2).
    fn historial(&mut self, e: &Entrada) -> Eventos {
        let mut ev = Eventos::default();
        // bits de dirección: eje dominante con umbral 0.5 (arriba = stick hacia delante); la entrada inyectada de la
        // IA, con el de BtlInput_MergeStick (`umbral_dir`)
        let u = self.umbral_dir();
        if abs(e.sx) >= abs(e.sy) {
            if e.sx > u {
                ev.dir |= D_DER;
            } else if e.sx < -u {
                ev.dir |= D_IZQ;
            }
        } else if e.sy < -u {
            ev.dir |= D_ARRIBA;
        } else if e.sy > u {
            ev.dir |= D_ABAJO;
        }
        // Las cuentas del juego (BtlInput_TickCounters) avanzan después de formar las órdenes (BtlInput_BuildCommands):
        // la actualización siguiente a la pulsación todavía lee 0. Medido en el juego (PCSX2): el golpe cargado
        // empieza 7 actualizaciones después de pulsar.
        // RUSH: toque (soltado con la cuenta < 7: hasta 7 actualizaciones mantenido) y mantener (cuenta 6: la séptima)
        if e.rush && !self.rush_ant {
            self.rush_t = 0;
            ev.rush_p = true;
        }
        if e.rush {
            self.rush_t += 1;
            ev.rush_mantener6 = self.rush_t == 15;
        } else if self.rush_ant && self.rush_t < 15 {
            ev.rush_toque = true;
        }
        self.rush_ant = e.rush;
        // DASH: pulsado, doble toque sin dirección (prevSincePress < 7: hasta 8 actualizaciones entre las dos
        // pulsaciones; condición 92, sin CHARGE mantenido), sin mantener 6 actualizaciones
        if e.dash && !self.dash_ant {
            ev.dash_p = true;
            ev.dash_toque2 = ev.dir == 0 && self.dash_desde < 16 && !e.carga;
            self.dash_desde = 0;
        } else {
            self.dash_desde = self.dash_desde.saturating_add(1);
        }
        self.dash_suelto = if e.dash { 0 } else { self.dash_suelto.saturating_add(1) };
        ev.dash_suelto6 = self.dash_suelto >= 11;
        self.dash_ant = e.dash;
        ev.guardia_p = e.guardia && !self.guardia_ant;
        self.guardia_ant = e.guardia;
        ev.subir_p = e.subir && !self.subir_ant;
        self.subir_ant = e.subir;
        ev.bajar_p = e.bajar && !self.bajar_ant;
        self.bajar_ant = e.bajar;
        // dobles toques de ASCEND / DESCEND (BtlInput_AddDoubleTaps, prevSincePress < 7: hasta 8 actualizaciones)
        if ev.subir_p {
            ev.subir_toque2 = self.subir_desde < 16;
            self.subir_desde = 0;
        } else {
            self.subir_desde = self.subir_desde.saturating_add(1);
        }
        if ev.bajar_p {
            ev.bajar_toque2 = self.bajar_desde < 16;
            self.bajar_desde = 0;
        } else {
            self.bajar_desde = self.bajar_desde.saturating_add(1);
        }
        // BLAST (condiciones 89 / 90, con las cuentas de la entrada ya leída): toque al soltar antes de la séptima
        // actualización y mantener hasta la sexta después de pulsar, sin CHARGE ni RUSH mantenidos
        if e.blast && !self.blast_ant {
            self.blast_t = 0;
        }
        if e.blast {
            self.blast_t += 1;
            ev.blast_mantener6 = self.blast_t == 13 && !e.carga && !e.rush;
        } else if self.blast_ant && self.blast_t < 14 && !e.carga && !e.rush {
            ev.blast_toque = true;
        }
        self.blast_ant = e.blast;
        ev.dash_carga_p = ev.dash_p && e.carga;
        ev.dash_carga = e.dash && e.carga;
        ev
    }

    /// Acción 0xAE (BtlAct_KiBlastHandler): alterna las manos 0x71 / 0x72 cuando se encadena con otra 0xAE, paga el
    /// ki, cuenta el disparo y reinicia la cuenta atrás de 30 actualizaciones. Requisitos de BtlDecide_Attack:
    /// ki suficiente y menos disparos seguidos que el límite del personaje.
    fn lanzar_kiblast(&mut self, p: &Params) -> bool {
        // BtlDecide_Attack 0x4: ki >= coste del tipo 0, +0xDE0 < BtlParam_GetCount80 y BtlMove_CanFireBlast(0): menos
        // ki blasts normales vivos que ese mismo límite
        if self.ki < p.ki_blast || self.kb_serie >= p.kb_limite || self.kb_vivos(false) >= p.kb_limite {
            return false;
        }
        if self.accion != Accion::KiBlast {
            self.kb_otra = false;
        }
        let a = if self.kb_otra { 0x72 } else { 0x71 };
        // +0xDE8 solo vuelve a la primera mano sin el flag 0x100 del parámetro: con él (64 personajes, Gohan niño entre
        // ellos), la primera con la 0x71 y todas las demás con la 0x72 (t16/08, t19/07)
        self.kb_otra = !self.kb_otra || p.flags & 0x100 != 0;
        self.kb_ultima = a;
        self.fundido(0.1); // BtlAnim_Play(chr, 0x71 / 0x72, 0.1)
        self.accion = Accion::KiBlast;
        self.entradas = self.entradas.wrapping_add(1);
        self.reiniciar_anim(a); // reinicia aunque sea la misma animación
        self.bucle = false;
        self.gastar_ki(p.ki_blast, false);
        self.kb_serie += p.kb_golpe_de(0).golpes.max(1) as i32; // +0xDE0 += BtlKiBlast_GetHitsOf(chr, 0)
        self.kb_t = 30;
        self.kb_cola = false;
        self.kb_cola_cargado = false;
        true
    }

    /// BtlMove_CanFireBlast: ki blasts propios vivos de la clase 0 (tipos 0 / 4 / 8) o 1 (los demás, `cargados`).
    fn kb_vivos(&self, cargados: bool) -> i32 {
        self.proyectiles.iter().filter(|q| q.is_some_and(|q| q.ranura < 2 && (q.kb != 0) == cargados)).count() as i32
    }

    /// BtlKiBlast_GetCurrentKind: tipo del ki blast por la animación; las de disparo de los cargados (0x7D, 0x86 / 0x89
    /// / 0x8C, 0x8F) por la carga (< 0.3, < 0.9, si no el más fuerte). None fuera de un ki blast.
    fn kb_tipo_actual(&self) -> Option<u8> {
        let por_carga = |base: u8| if self.kb_carga < 0.3 { base } else if self.kb_carga < 0.9 { base + 1 } else { base + 2 };
        Some(match self.anim {
            0x71 | 0x72 => 0,
            0x7B | 0x7C => 1,
            0x7D => por_carga(1),
            0x77..=0x79 => 4,
            0x84 | 0x85 | 0x87 | 0x88 | 0x8A | 0x8B => 5,
            0x86 | 0x89 | 0x8C => por_carga(5),
            0x7A => 8,
            0x8D | 0x8E => 9,
            0x8F => por_carga(9),
            _ => return None,
        })
    }

    /// Requisitos de BtlDecide_Attack para un ki blast del tipo `k` (máscaras 0x4 / 0x8 / 0x4000 / 0x8000 / 0x20000 /
    /// 0x40000): ki para su coste, serie +0xDE0 < +0x80 y BtlMove_CanFireBlast de su clase (0 los tipos 0 / 4 / 8,
    /// límite +0x80; 1 los demás, límite +0x82).
    fn puede_kb(&self, p: &Params, k: usize) -> bool {
        let cargado = !matches!(k, 0 | 4 | 8);
        self.ki >= p.kb_tipos[k].ki && self.kb_serie < p.kb_limite
            && self.kb_vivos(cargado) < if cargado { p.kb_limite_b } else { p.kb_limite }
    }

    /// Lo que piden los ki blasts del dash (BtlDecide_Attack 0xC000) o del salto (0x60000), con flags2 bit 0x10: toque
    /// (condición 89) -> Some(false), mantenido 6 (90) -> Some(true).
    fn pedir_kb_mov(&self, ev: &Eventos, p: &Params, salto: bool) -> Option<bool> {
        if p.flags2 & 0x10 == 0 {
            return None;
        }
        let (k0, k1) = if salto { (8, 11) } else { (4, 7) };
        if ev.blast_toque && self.puede_kb(p, k0) {
            Some(false)
        } else if ev.blast_mantener6 && self.puede_kb(p, k1) {
            Some(true)
        } else {
            None
        }
    }

    /// Acciones 0xB0 / 0xB1 (BtlAct_DashKiBlastHandler / DashChargedKiBlastHandler, fase 0): animación por el sector de
    /// la cara respecto a la cámara (BtlUtil_AngleToSector(BtlAct_GetFacingRelCam)): de frente o de espaldas 0x77 /
    /// 0x84, mirando a la izquierda 0x78 / 0x87, a la derecha 0x79 / 0x8A; de frente con objetivo fijado guía hacia el
    /// rival (work[0] |= 1) y pasa a vuelo. 0xB0 paga el ki al entrar; 0xB1 al empezar el disparo.
    fn lanzar_kb_dash(&mut self, p: &Params, cargado: bool) {
        // el juego mide el ángulo con el signo contrario (su derecha es positiva; en el port, rumbo - pi/2)
        let a = -ang(self.yaw - self.cam.yaw());
        let sector = if a < -grados(135.0) { 1 } else if a < -grados(45.0) { 2 } else if a < grados(45.0) { 0 }
            else if a < grados(135.0) { 3 } else { 1 };
        let (frente, izq, der) = if cargado { (0x84, 0x87, 0x8A) } else { (0x77, 0x78, 0x79) };
        let anim = match sector { 2 => izq, 3 => der, _ => frente };
        self.fundido(0.15);
        self.accion = if cargado { Accion::KiBlastDashCargado } else { Accion::KiBlastDash };
        self.reiniciar_anim(anim);
        self.bucle = false;
        self.trabajo = 0;
        if sector == 0 && self.fijado {
            self.trabajo |= 1;
            self.vuelo = true; // BtlChar_SetHeldFlag(chr, 0xE)
        }
        self.desvio = [0.0, 0.0];
        self.cola = None;
        self.kb_carga = 0.0;
        if !cargado {
            self.gastar_ki(p.kb_tipos[4].ki, false);
        }
        self.kb_serie += 1; // +0xDE0 (0xB0: los disparos de su evento 4, uno)
        self.kb_t = 30;
        self.kb_cola = false;
        self.kb_cola_cargado = false;
    }

    /// Acciones 0xB2 / 0xB3 (BtlAct_KiBlastB2 / KiBlastChargeB3, fase 0): 0x7A / 0x8D con fundido 0.15; 0xB2 paga el
    /// ki al
    /// entrar y para en seco (velocidad y caída a 0); 0xB3 paga al empezar 0x8F.
    fn lanzar_kb_salto(&mut self, p: &Params, cargado: bool) {
        self.fundido(0.15);
        self.accion = if cargado { Accion::KiBlastSaltoCargado } else { Accion::KiBlastSalto };
        self.reiniciar_anim(if cargado { 0x8D } else { 0x7A });
        self.bucle = false;
        self.kb_carga = 0.0;
        if !cargado {
            self.gastar_ki(p.kb_tipos[8].ki, false);
            self.v = 0.0;
            self.vy = 0.0;
        }
        self.kb_serie += 1;
        self.kb_t = 30;
        self.kb_cola = false;
        self.kb_cola_cargado = false;
    }

    /// Movimiento de 0xB0 / 0xB1 (fase 1): de frente con objetivo fijado, BtlMove_SteerAtOpponent(velocidad tipo 4, 9°
    /// (sin límite la primera actualización), 0, 54° × cercanía, 0, 54°) + BtlMove_TurnModelYaw(36°, 0.5) y la
    /// velocidad con 200 km/h de aceleración; si no, como el dash (rumbo al stick con el giro tipo 0, cabeceo a la
    /// horizontal a 9°, modelo (36°, 0.3)) a la velocidad tipo 4 al instante.
    fn mover_kb_dash(&mut self, e: &Entrada, p: &Params, hay_dir: bool, rumbo_stick: f32) {
        let v = p.v(self.agua.tipo(4));
        if self.trabajo & 1 != 0 && self.fijado {
            if self.tick {
                let primero = self.trabajo & 8 == 0;
                let (dx, dz) = (self.opp[0] - self.pos[0], self.opp[2] - self.pos[2]);
                let cerca = ((dx * dx + dz * dz).raiz() * 0.1).min(1.0);
                let max = grados(54.0);
                self.dirigir(e, v, if primero { PI } else { grados(9.0) }, 0.0, cerca * max, 0.0, max);
                self.trabajo |= 8;
            }
            self.girar_con(self.rumbo, grados(36.0), 0.5);
            self.mdir = [sin(self.rumbo), cos(self.rumbo)];
            self.dy = sin(self.cabeceo);
            self.avanzar(v, kmh(200.0));
        } else {
            if hay_dir {
                let tope = self.por_act(p.giro_act(0));
                let d = ang(rumbo_stick - self.rumbo);
                self.rumbo = ang(self.rumbo + d.clamp(-tope, tope));
            }
            self.girar(self.rumbo);
            self.mdir = [sin(self.rumbo), cos(self.rumbo)];
            let d = (-self.cabeceo).clamp(-self.por_act(grados(9.0)), self.por_act(grados(9.0)));
            self.cabeceo += d;
            self.dy = sin(self.cabeceo);
            self.avanzar(v, 10000.0);
        }
    }

    /// Dirección del disparo de los ki blasts del dash y del salto (chr +0xDD0 / aimDir); None: la de siempre (al
    /// blanco con el objetivo fijado, si no al frente).
    fn dir_kb(&self) -> Option<[f32; 3]> {
        match self.accion {
            Accion::KiBlastDash | Accion::KiBlastDashCargado => {
                // la velocidad (pose->vel); 0x78 / 0x89 a 90° a la derecha del avance, 0x79 / 0x8C a la izquierda
                let h = (1.0 - self.dy * self.dy).max(0.0).raiz();
                let r = match self.anim {
                    0x78 | 0x89 => self.rumbo - PI / 2.0,
                    0x79 | 0x8C => self.rumbo + PI / 2.0,
                    _ => self.rumbo,
                };
                Some([sin(r) * h, self.dy, cos(r) * h])
            }
            Accion::KiBlastSalto | Accion::KiBlastSaltoCargado => {
                // BtlCharApi_CalcAimDir(nodo 0x11, 18°, 45°) con objetivo fijado: hacia el rival con el ángulo bajo el
                // horizonte entre 18° y 45°; sin él, 45° hacia abajo por el rumbo
                if self.fijado {
                    let o = self.nodo_mundo(0x11);
                    let b = self.blanco();
                    let d = [b[0] - o[0], b[1] - o[1], b[2] - o[2]];
                    let hz = (d[0] * d[0] + d[2] * d[2]).raiz().max(1e-4);
                    let abajo = atan2(-d[1], hz).clamp(grados(18.0), grados(45.0));
                    Some([d[0] / hz * cos(abajo), -sin(abajo), d[2] / hz * cos(abajo)])
                } else {
                    let r = 0.7071;
                    Some([sin(self.yaw) * r, -r, cos(self.yaw) * r])
                }
            }
            Accion::KiBlast | Accion::KiBlastCargado => {
                // BtlCharApi_CalcAimDir(nodo 0x11, ±36°): del pecho al pecho del rival (no desde la mano); sin
                // objetivo, al frente
                if !self.fijado {
                    return Some([sin(self.yaw), 0.0, cos(self.yaw)]);
                }
                let d = self.apunte();
                let tope = sin(grados(36.0));
                let y = d[1].clamp(-tope, tope);
                let hz = (d[0] * d[0] + d[2] * d[2]).raiz().max(1e-4);
                let k = (1.0 - y * y).raiz() / hz;
                Some([d[0] * k, y, d[2] * k])
            }
            _ => None,
        }
    }

    /// Acción 0xAF (BtlAct_ChargedKiBlastHandler, fase 0): 0x7B con fundido 0.15, cuenta el disparo (+0xDE0) y
    /// reinicia la
    /// cuenta atrás de 30 actualizaciones; el ki lo paga al empezar 0x7D. Requisitos de BtlDecide_Attack 0x8: ki para
    /// el tipo 3, +0xDE0 < BtlParam_GetCount80 y menos cargados vivos que BtlParam_GetUnk82 (BtlMove_CanFireBlast(1)).
    fn lanzar_kiblast_cargado(&mut self, p: &Params) -> bool {
        if !self.puede_kb(p, 3) {
            return false;
        }
        self.fundido(0.15);
        self.accion = Accion::KiBlastCargado;
        self.reiniciar_anim(0x7B);
        self.bucle = false;
        self.kb_carga = 0.0;
        self.kb_serie += 1;
        self.kb_t = 30;
        self.kb_cola = false;
        self.kb_cola_cargado = false;
        true
    }

    /// Crea un disparo en el nodo `n` hacia el rival (o al frente sin objetivo fijado). `disp`: dispersión del ki
    /// blast (BtlFx_FireKiBlast) sobre la dirección de apuntado, que la persecución corrige después.
    fn disparar(&mut self, n: u32, rayo: bool, vel: f32, giro: f32, tiempo: f32, dano: i32, disp: Option<i8>, ranura: u8,
        tec: Option<&Tec>, kb: u8) -> usize {
        let o = self.nodo_mundo(n);
        let b = self.blanco();
        let mut d = if let Some(d) = self.kb_dir {
            d
        } else if self.fijado {
            [b[0] - o[0], b[1] - o[1], b[2] - o[2]]
        } else {
            [sin(self.yaw), 0.0, cos(self.yaw)]
        };
        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).raiz().max(1e-4);
        d = [d[0] / l, d[1] / l, d[2] / l];
        match disp {
            Some(0) => {
                // ±0.2 en x y z; en y solo hacia arriba (-0.2..0 en el juego, con +Y abajo; el port lo tenía hacia
                // abajo y los disparos largos daban en el suelo) salvo muy por encima del suelo (más de 3 alturas)
                let alto = (self.pos[1] - self.cuerpo.suelo) > self.altura * 3.0;
                d[0] += (self.azar() - 0.5) * 0.4;
                d[1] += if alto { (self.azar() - 0.5) * 0.4 } else { (1.0 - self.azar()) * 0.2 };
                d[2] += (self.azar() - 0.5) * 0.4;
            }
            Some(k @ 2..=6) if self.fijado => {
                // abierto un ángulo 0.2..0.75 según distancia / velocidad × giro; 2 hacia arriba, 3 alternando lado,
                // 4 a un lado, 5 al otro, 6 por la mano (aquí: la del disparo)
                let (ex, ez) = (b[0] - o[0], b[2] - o[2]);
                let dist = (ex * ex + ez * ez).raiz() / 0.1; // unidades del juego
                let v = vel * 10.0 * 1000.0 / 3600.0 / 30.0;
                let a = (dist * 0.8 / v.max(1e-3) * (giro * PI / 180.0 / 30.0) * 0.5).clamp(0.2, 0.75);
                if k == 2 {
                    // giro alrededor del eje horizontal perpendicular: hacia arriba
                    let h = (d[0] * d[0] + d[2] * d[2]).raiz().max(1e-4);
                    let (c, s) = (cos(a), sin(a));
                    let (hx, hz) = (d[0] / h, d[2] / h);
                    let (nh, ny) = (h * c - d[1] * s, h * s + d[1] * c);
                    d = [hx * nh, ny, hz * nh];
                } else {
                    let atras = match k {
                        3 => {
                            self.kb_lado = !self.kb_lado;
                            !self.kb_lado
                        }
                        4 => true,
                        6 => self.anim == 0x72,
                        _ => false,
                    };
                    let a = if atras { -a } else { a };
                    let (c, s) = (cos(a), sin(a));
                    d = [d[0] * c + d[2] * s, d[1], -d[0] * s + d[2] * c];
                }
            }
            _ => {}
        }
        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).raiz().max(1e-4);
        d = [d[0] / l, d[1] / l, d[2] / l];
        let p = Proyectil {
            cola: o, cabeza: o, dir: d, vel: vel * K_VEL, giro: giro * PI / 180.0 / 60.0,
            vida: tiempo.max(0.2) * 60.0, espera: if tec.is_some() { 2 } else { 0 }, rayo, radio: if rayo { 0.22 } else { 0.12 }, golpe: false, ranura,
            // técnicas: el daño de un golpe (BtlSuper_GetDamage sin `total`); ki blasts: el del registro
            dano: tec.map(|t| self.dano_tecnica(t, ranura as usize, false, false)).unwrap_or(dano),
            agarra: tec.is_some_and(|t| t.es_agarre()), imparable: tec.is_some_and(|t| t.flags & 1 != 0), kb,
            esc_escenario: tec.map(|t| t.esc_escenario).unwrap_or(0.1),
            parado: false, efecto: false, serie: 0, visto: false, golpe_visto: false,
            dano_guardia: tec.map(|t| self.dano_tecnica(t, ranura as usize, true, false)).unwrap_or(0),
            ajeno: false, suelto: 0, inofensivo: false, desviado: false, partes: self.n_disparos.max(1), vida0: tiempo.max(0.2) * 60.0,
            max_golpes: tec.map(|t| t.max_golpes).unwrap_or(0), intervalo: tec.map(|t| t.intervalo).unwrap_or(0),
            n_golpes: 0, contacto: 0,
        };
        let i = self.proyectiles.iter().position(|x| x.is_none()).unwrap_or(0);
        self.proyectiles[i] = Some(p);
        i
    }

    /// Para las pruebas: empieza la secuencia de un rush de la ranura `ranura` en la posición y el rumbo actuales (lo
    /// que hace `empezar_secuencia` sin el ki ni el evento).
    #[cfg(test)]
    pub fn probar_secuencia(&mut self, ranura: usize) {
        self.accion = Accion::Tecnica;
        self.fase = Fase::Secuencia;
        self.tec_ranura = ranura;
        self.seq_base = self.pos;
        self.seq_yaw = self.yaw;
        self.seq_unk50 = false;
        self.seq_tabla = false;
        self.seq_anim = usize::MAX;
        self.seq_t0 = 0.0;
        self.anim(0x105 + (ranura - 2) * 0x22 + 0x17, false);
    }

    /// Para las pruebas: crea un disparo (blast o rayo) en `desde` hacia `dir` (unitaria) a `vel` por paso.
    #[cfg(test)]
    pub fn probar_disparo(&mut self, desde: [f32; 3], dir: [f32; 3], vel: f32, rayo: bool) -> usize {
        let p = Proyectil {
            cola: desde, cabeza: desde, dir, vel, giro: 0.0, vida: 600.0, espera: 0, rayo, radio: if rayo { 0.22 } else { 0.12 },
            golpe: false, dano: 0, ranura: 0, agarra: false, imparable: false, kb: 0,
            esc_escenario: if rayo { 1.0 } else { 0.1 },
            parado: false, efecto: false, serie: 0, visto: false, golpe_visto: false, suelto: 0, inofensivo: false,
            dano_guardia: 0, ajeno: false, desviado: false, partes: 1, vida0: 600.0,
            max_golpes: 0, intervalo: 0, n_golpes: 0, contacto: 0,
        };
        self.proyectiles = Default::default();
        self.proyectiles[0] = Some(p);
        0
    }

    /// Para las pruebas: un rayo de técnica con efecto (ranura 2) en `desde`, con `max` golpes de más e `intervalo`.
    #[cfg(test)]
    pub fn probar_rayo_tec(&mut self, desde: [f32; 3], max: i8, intervalo: i8) {
        self.probar_disparo(desde, [0.0, 0.0, -1.0], 0.0, true);
        if let Some(p) = self.proyectiles[0].as_mut() {
            p.ranura = 2;
            p.dano = 100;
            p.max_golpes = max;
            p.intervalo = intervalo;
        }
        self.efe.hay[2] = true;
        self.rival_golpeable = true;
    }
    /// Este paso de 60 Hz es una actualización del juego (30 Hz). Lo usan las pruebas y la IA del oponente (cpu.rs).
    pub fn tick(&self) -> bool {
        self.tick
    }
    /// La fase de este paso, se haya avanzado ya la animación (main.rs) o no.
    pub fn fase_de_este_paso(&self) -> bool {
        self.tick == self.anim_avanzada
    }
    /// Los dos luchadores se actualizan en el mismo cuadro del juego (BtlChars_Update): el que se mueve después toma
    /// la fase del jugador (su propio avance la invierte).
    pub fn poner_fase(&mut self, este_paso: bool) {
        self.tick = !este_paso;
    }
    /// Para las pruebas: un paso de los disparos.
    #[cfg(test)]
    pub fn probar_mover_disparos(&mut self) {
        self.mover_proyectiles();
    }

    /// Para las pruebas: BtlAct_QueueComboFinish con △ pulsado y el último ataque `atk_id`; si pone una técnica, la
    /// empieza (como la cola). Devuelve la ranura.
    #[cfg(test)]
    pub fn probar_remate_tecnica(&mut self, atk_id: u16, p: &Params) -> Option<usize> {
        self.atk_id = atk_id;
        match self.remate_tecnica(&Entrada { blast_p: true, ..Default::default() }, p) {
            Some(Pedido::TecnicaRapida(r)) => {
                let ev = self.empezar_tecnica_rapida(r);
                self.evento = Some(ev);
                Some(r)
            }
            Some(pd @ Pedido::Previa(..)) => {
                self.entrar(pd, p, [0.0, 1.0], [-1.0, 0.0], self.rumbo, false);
                Some(p.remate_tec[0] as usize)
            }
            _ => None,
        }
    }

    /// Para las pruebas: tipo de ki blast (BtlKiBlastData) del disparo `i` y si salió devuelto por un desvío.
    #[cfg(test)]
    pub fn probar_tipo_disparo(&mut self, i: usize, kb: u8) -> Option<bool> {
        self.proyectiles[i].as_mut().map(|q| {
            q.kb = kb;
            q.ajeno
        })
    }

    /// Para las pruebas: daño por golpe del disparo `i`.
    #[cfg(test)]
    pub fn probar_dano_disparo(&self, i: usize) -> Option<i32> {
        self.proyectiles[i].map(|q| q.dano)
    }

    /// Radio de un disparo ya creado (ki blasts: +0x28 de su registro, en unidades del juego).
    fn radio_disparo(&mut self, i: usize, radio_juego: f32) {
        if let Some(q) = self.proyectiles[i].as_mut() {
            q.radio = radio_juego * 0.1;
        }
    }

    /// Le queda algún disparo en el aire (los de una ráfaga también).
    pub fn hay_disparos(&self) -> bool {
        self.proyectiles.iter().any(|p| p.is_some()) || self.efe.vol_reg.iter().any(|g| g.is_some())
    }

    /// Un paso de los disparos sin el de la batalla (`cpu::Cpu::disparos_sueltos`).
    pub fn mover_sueltos(&mut self) {
        self.mover_proyectiles();
        self.efe.kb_cargando = false; // no está en su acción
    }

    /// Los golpes de los disparos de las técnicas que lleva el efecto (rayos, ráfagas y habilidades), con los registros
    /// que acaba de recibir en `efe`. Al empezar una actualización, antes de `avanzar_anim`; luego `mover_proyectiles`
    /// ya no los prueba en ese paso.
    pub fn golpes_de_efectos(&mut self) -> Option<Evento> {
        self.kb_hechos = 0;
        let tick = core::mem::replace(&mut self.tick, true);
        let antes = self.evento.take();
        self.probar_efectos();
        self.efectos_hechos = true;
        self.tick = tick;
        core::mem::replace(&mut self.evento, antes)
    }

    /// Lo mismo con los ki blasts: el siguiente que toca a alguien en esta actualización (también uno desviado, que
    /// deja su golpe en `devuelto`), o None cuando ya no queda ninguno. Parados por un golpe no prueban nada.
    pub fn golpe_de_kiblast(&mut self) -> Option<Evento> {
        self.kb_aparte = true;
        if self.hay_congelado {
            return None;
        }
        for i in 0..self.proyectiles.len() {
            let Some(mut p) = self.proyectiles[i].filter(|p| p.efecto && !p.rayo) else { continue };
            if self.kb_hechos >> i & 1 != 0 {
                continue;
            }
            self.kb_hechos |= 1 << i;
            self.kb_ultimo = i;
            let antes = self.evento.take();
            self.proyectiles[i] = if self.kb_del_efecto(i, &mut p) { Some(p) } else { None };
            let e = core::mem::replace(&mut self.evento, antes);
            if e.is_some() || self.devuelto.is_some() {
                return e;
            }
        }
        None
    }

    /// El último que dio `golpe_de_kiblast` lo absorbió el que lo recibía (`comio`, el `efe.come` de ese luchador antes y
    /// después de darle).
    pub fn kb_absorbido(&mut self, comio: bool) {
        if let Some((_, _, r @ ResKb::Luchador)) = self.efe.kb_res[self.kb_ultimo & 3].as_mut().filter(|_| comio) {
            *r = ResKb::Absorbido;
        }
    }

    /// BtlMove_IsBlastIncoming con c = 1 sobre los registros de las técnicas (EftBlast_AddHit: pos = cabeza, prev =
    /// cola) contra el rival: alguno que va hacia él y llegaría en `limite` actualizaciones o menos.
    fn tecnica_llega(&self, limite: f32) -> bool {
        let o = self.opp;
        let va = |pos: [f32; 3], prev: [f32; 3]| {
            let v = [pos[0] - prev[0], pos[1] - prev[1], pos[2] - prev[2]];
            let d = [o[0] - pos[0], o[1] - pos[1], o[2] - pos[2]];
            let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).raiz();
            d[0] * v[0] + d[1] * v[1] + d[2] * v[2] >= 0.0
                && n >= 0.0001
                && (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).raiz() / n <= limite
        };
        // los registros de las ranuras 0 y 1 (las habilidades) no cuentan
        let tecnica = self.proyectiles.iter().flatten().any(|p| p.ranura >= 2);
        (tecnica && self.efe.rayo.is_some_and(|(cab, cola, _)| va(cab, cola)))
            || self.efe.vol_reg.iter().flatten().any(|g| va(g.pos, g.prev))
    }

    /// Le queda alguna técnica de las ranuras 2..4 en el aire, esté donde esté.
    pub fn tecnica_en_vuelo(&self) -> bool {
        self.proyectiles.iter().flatten().any(|p| p.ranura >= 2)
    }

    fn probar_efectos(&mut self) {
        self.tec_en_camino = self.tecnica_llega(90.0);
        self.proyectiles_rafaga();
        self.golpe_habilidad();
        for i in 0..self.proyectiles.len() {
            let Some(mut p) = self.proyectiles[i] else { continue };
            if p.rayo && p.ranura >= 2 && self.efe.hay[(p.ranura as usize).min(4)] {
                if self.efe.rayo.is_some() {
                    p.vida = p.vida.max(4.0); // su vida es la del efecto (t41/02: seis golpes en 50 actualizaciones)
                }
                self.rayo_del_efecto(&mut p);
                self.proyectiles[i] = Some(p);
            }
        }
    }

    /// Mueve los disparos (cabeza += dir · velocidad, persecución limitada a `giro` por cuadro) y comprueba el golpe
    /// contra el rival; el rayo se queda clavado en él hasta que se acaba su tiempo.
    fn mover_proyectiles(&mut self) {
        self.publicar_kb();
        if !core::mem::take(&mut self.efectos_hechos) {
            self.probar_efectos();
        }
        let b = self.blanco();
        let bola_cae = core::mem::take(&mut self.efe.bola_cae);
        for i in 0..self.proyectiles.len() {
            let Some(mut p) = self.proyectiles[i] else { continue };
            // la bola de clase 9: en un choque de rayos la lleva EftStruggle y no golpea; si ha perdido contra otro disparo, acaba
            if p.ranura >= 2 && !p.rayo && self.efe.proyectil[(p.ranura as usize).min(4)] && (self.choque.lucha || bola_cae) {
                self.proyectiles[i] = if self.choque.lucha { Some(p) } else { None };
                continue;
            }
            // los ki blasts en vuelo se paran mientras alguien está quieto (BtlScene_IsEffectStopped tipo 0); los
            // disparos de una técnica, solo con su dueño
            if p.ranura < 2 && self.hay_congelado {
                continue;
            }
            if p.rayo && p.ranura >= 2 && self.efe.hay[(p.ranura as usize).min(4)] {
                p.vida -= 1.0;
                self.proyectiles[i] = if p.vida > 0.0 { Some(p) } else { None };
                continue;
            }
            if p.efecto && !p.rayo {
                let sigue = self.kb_aparte || self.kb_del_efecto(i, &mut p);
                p.vida -= 1.0;
                self.proyectiles[i] = if sigue && p.vida > 0.0 { Some(p) } else { None };
                continue;
            }
            if p.espera > 0 {
                p.espera -= 1;
                self.proyectiles[i] = Some(p);
                continue;
            }
            if !p.golpe && !p.parado {
                // EftAim_Home: solo con objetivo fijado; ángulo al blanco / (cuadros hasta él × 0.5) si faltan más de
                // 2,
                // como mucho el giro máximo; un blanco por detrás (producto <= 0) no se persigue
                let b = if p.ajeno { self.propio.pecho } else { b };
                let t = [b[0] - p.cabeza[0], b[1] - p.cabeza[1], b[2] - p.cabeza[2]];
                let lt = (t[0] * t[0] + t[1] * t[1] + t[2] * t[2]).raiz();
                let c = if lt > 1e-3 { (p.dir[0] * t[0] + p.dir[1] * t[1] + p.dir[2] * t[2]) / lt } else { 0.0 };
                if (self.fijado || p.ajeno) && p.giro > 0.0 && c > 0.0 {
                    let t = [t[0] / lt, t[1] / lt, t[2] / lt];
                    let c = c.min(1.0);
                    let mut a = atan2((1.0 - c * c).max(0.0).raiz(), c);
                    let cuadros = lt / p.vel.max(1e-4);
                    if cuadros > 2.0 {
                        a /= cuadros * 0.5;
                    }
                    let giro = a.min(p.giro);
                    // girar dir hacia t un ángulo `giro` en su plano
                    let perp = [t[0] - p.dir[0] * c, t[1] - p.dir[1] * c, t[2] - p.dir[2] * c];
                    let lp = (perp[0] * perp[0] + perp[1] * perp[1] + perp[2] * perp[2]).raiz();
                    if lp > 1e-5 {
                        let (cg, sg) = (cos(giro), sin(giro));
                        let d = [p.dir[0] * cg + perp[0] / lp * sg, p.dir[1] * cg + perp[1] / lp * sg, p.dir[2] * cg + perp[2] / lp * sg];
                        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).raiz().max(1e-4);
                        p.dir = [d[0] / l, d[1] / l, d[2] / l];
                    }
                }
                // EftDet_TestStage (eft_det_a.c:1246): cápsula de la cabeza anterior a la nueva, radio del disparo × su
                // escala (al menos 0.08 unidades), contra el escenario; el avance de este paso se corta en el contacto
                let antes = p.cabeza;
                let fin = [antes[0] + p.dir[0] * p.vel, antes[1] + p.dir[1] * p.vel, antes[2] + p.dir[2] * p.vel];
                let dano = if p.ranura == 0 { crate::destructibles::DANO_KI } else { crate::destructibles::DANO_TECNICA };
                let choque = crate::colision::barrer_disparo(antes, fin, (p.radio * p.esc_escenario).max(0.008), dano);
                let avance = match choque { Some((f, _)) => p.vel * f, None => p.vel };
                // avance en subpasos de 0.2 como máximo: un rayo recorre ~1.9 por cuadro y atravesaría el muñeco
                let n = ((p.vel / 0.2) as usize + 1).min(16);
                let mut al_rival = false;
                for _ in 0..n {
                    for k in 0..3 {
                        p.cabeza[k] += p.dir[k] * avance / n as f32;
                    }
                    // golpe: el cuerpo del rival (`toca_rival`) más el radio del disparo
                    if self.toca(p.ajeno, p.cabeza, p.radio) {
                        // técnica: el golpe lleva su ranura y la dirección del disparo (BtlColl_GetHitDir: la velocidad
                        // del golpe) para la reacción del rival; ki blast: el impacto simple
                        let yaw_golpe = atan2(p.dir[0], p.dir[2]);
                        if !p.rayo && p.ranura == 0 {
                            match self.respuesta_kb(&p, yaw_golpe) {
                                Respuesta::Golpe => {}
                                Respuesta::Nada => continue,
                                Respuesta::Gira(devuelto) => {
                                    self.girar_kb(&mut p, devuelto);
                                    self.suena_giro(&p, devuelto);
                                    al_rival = true;
                                    break;
                                }
                            }
                        }
                        if p.ranura >= 2 && self.se_libra(p.ranura as usize, false) {
                            continue;
                        }
                        p.golpe = true;
                        al_rival = true;
                        if p.ajeno {
                            self.devuelto = Some((p.kb, p.partes, yaw_golpe));
                            p.vida = 0.0;
                            break;
                        }
                        // técnica que agarra (BtlColl_HitByRush -> BtlColl_StartThrow, flag 0x72): si la guardia no la
                        // para, la técnica pasa a la secuencia en su próxima actualización (BtlAct_SuperBeamHandler,
                        // fase 2: BtlAct_Request(cls + 0x12B))
                        if p.agarra && self.rival_gigante {
                            break; // BtlColl_GuardRush: solo el sonido
                        }
                        if p.agarra && !(self.rival_guardia && !p.imparable) {
                            self.agarre_tec = Some(p.ranura);
                            p.vida = 0.0;
                            break;
                        }
                        self.acaba_bola(&p, true);
                        self.evento = Some(if p.ranura >= 2 {
                            Evento::ImpactoTec(p.ranura, p.dano, p.dano_guardia, yaw_golpe, 0, true)
                        } else {
                            Evento::Impacto(p.dano, yaw_golpe, p.kb)
                        });
                        if !p.rayo {
                            p.vida = 0.0;
                        }
                        break;
                    }
                }
                if !p.rayo {
                    for k in 0..3 {
                        p.cola[k] = p.cabeza[k] - p.dir[k] * 0.25;
                    }
                }
                // tocó el escenario antes que al rival: el blast desaparece; el rayo se queda cortado en el contacto
                if choque.is_some() && !al_rival {
                    if p.rayo && p.ranura >= 2 {
                        self.sacude_escenario(p.cabeza);
                    }
                    self.suena(if p.ranura >= 2 {
                        SonKb::ParedTec { ranura: p.ranura, pos: p.cabeza }
                    } else {
                        SonKb::Pared { kb: p.kb, pos: p.cabeza }
                    });
                    if p.rayo {
                        p.parado = true;
                    } else {
                        self.acaba_bola(&p, false);
                        p.vida = 0.0;
                    }
                }
            }
            p.vida -= 1.0;
            let r = (p.cabeza[0] * p.cabeza[0] + p.cabeza[2] * p.cabeza[2]).raiz();
            // límite de vida: 1.5 radios del mapa (sin colisiones, del escenario de prueba)
            let lim = crate::colision::limites().map(|(r, _)| r).unwrap_or(RADIO_ESCENARIO) * 1.5;
            self.proyectiles[i] = if p.vida > 0.0 && r < lim { Some(p) } else { None };
        }
    }

    /// La bola que dibuja el efecto de clase 9 (EftRushShot) acaba donde acaba el disparo: contra el rival que la para o el escenario.
    fn acaba_bola(&mut self, p: &Proyectil, rival: bool) {
        if p.ranura >= 2 && !p.rayo && !p.ajeno && self.efe.proyectil[(p.ranura as usize).min(4)] {
            self.efe.resultado = Some((rival, p.cabeza));
        }
    }

    /// El rayo de una técnica con efecto (EftBlast_AddHit → pasada de golpes → EftBlast_PostUpdate): la cabeza, la
    /// cola y el radio son los del registro de golpe del efecto; contra el escenario se prueba el avance de la
    /// cabeza (EftDet_TestStage) y contra el muñeco su cilindro más el radio, en subpasos; al tocar, la cabeza queda
    /// en el punto y se le devuelve al efecto (hit & 1), que la deja ahí mientras siga el contacto. En cada
    /// actualización de 30 Hz la pasada de golpes vuelve a probar el punto (EftDet_FighterPass): si el rival ya no
    /// está,
    /// no hay resultado, el efecto borra su flag 0x20 y la cabeza sigue avanzando desde ahí (puede volver a tocarlo o
    /// pasarlo). Los golpes, con `golpe_rayo`. Sin registro (antes del vuelo) no hace nada.
    fn rayo_del_efecto(&mut self, p: &mut Proyectil) {
        if self.choque.lucha {
            // EftHit_CanHit: con EFT_TASK_STRUGGLE ni golpea a los luchadores ni al escenario; la cabeza la lleva
            // EftStruggle (combate/lucha.rs)
            if let Some((cab, cola, radio)) = self.efe.rayo {
                (p.cabeza, p.cola, p.radio) = (cab, cola, radio);
            }
            p.vida = p.vida.max(2.0);
            return;
        }
        if p.parado {
            self.efe.resultado = Some((false, p.cabeza));
            self.efe.fin = true;
            return;
        }
        let Some((mut cab, cola, radio)) = self.efe.rayo else { return };
        p.radio = radio;
        p.cola = cola;
        // EftHit_ClampToStage: la cabeza fuera del radio interior del escenario vuelve a él y el disparo acaba
        let dentro = crate::colision::limites().map(|(r, _)| r - 10.0).unwrap_or(RADIO_ESCENARIO);
        let lejos = (cab[0] * cab[0] + cab[2] * cab[2]).raiz();
        let fuera = lejos > dentro;
        if fuera {
            (cab[0], cab[2]) = (cab[0] * dentro / lejos, cab[2] * dentro / lejos);
        }
        // EftBlast_AddHit (0x1556A4) y EftDet_TestStage (0x1B0EF0 / 0x1B0F78): en cada actualización, lo que se barre es de la cola (al salir,
        // el pecho; después, la cabeza anterior) a la cabeza; contra el escenario, también con la forma 1. Desde la mano, un rival pegado quedaba
        // detrás y el rayo acababa en el suelo
        let ini = if self.tick { cola } else { p.cabeza };
        // forma 1 (EftDet_CapsuleVsFighter): contra el rival, una esfera barrida de la boca a la cabeza
        if let Some(boca) = self.efe.boca {
            if !self.tick {
                if p.golpe {
                    self.efe.resultado = Some((true, p.cabeza));
                }
                return;
            }
            (p.golpe, p.cabeza) = (false, boca);
        }
        if p.golpe {
            // la pasada de golpes corre con los efectos (30 Hz); entre medias el contacto sigue
            if !self.tick {
                self.efe.resultado = Some((true, p.cabeza));
                return;
            }
            if self.toca_rival(p.cabeza, radio) && self.golpe_rayo(p) {
                self.efe.resultado = Some((true, p.cabeza));
                self.efe.fin |= fuera || (p.agotado() && !self.efe.sigue);
                return;
            }
            p.golpe = false;
        }
        let choque = if self.efe.atraviesa {
            crate::colision::golpear_objetos(ini, cab, (radio * p.esc_escenario).max(0.008), crate::destructibles::DANO_TECNICA);
            None
        } else {
            crate::colision::barrer_disparo(ini, cab, (radio * p.esc_escenario).max(0.008),
                crate::destructibles::DANO_TECNICA)
        };
        let antes = self.efe.boca.unwrap_or(ini);
        let d = [cab[0] - antes[0], cab[1] - antes[1], cab[2] - antes[2]];
        let largo = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).raiz();
        // hasta dónde puede tocar al rival: el contacto con el escenario, medido desde donde empieza su barrido (`stageDist` contra `dist`,
        // EftDet_FighterPass 0x1B011C)
        let f = choque.map_or(1.0, |(_, q)| {
            let e = [q[0] - antes[0], q[1] - antes[1], q[2] - antes[2]];
            ((e[0] * e[0] + e[1] * e[1] + e[2] * e[2]).raiz() / largo.max(1e-5)).min(1.0)
        });
        // en subpasos de 0.2 m, empezando por el tramo que puede tocar al rival (el barrido de la boca es largo)
        let (n, k0) = if self.efe.boca.is_some() && largo > 1e-3 {
            let o = [self.opp[0] - antes[0], self.opp[1] - antes[1], self.opp[2] - antes[2]];
            let s = (o[0] * d[0] + o[1] * d[1] + o[2] * d[2]) / largo;
            let n = (largo * f / 0.2) as usize + 1;
            (n, (((s - radio - 3.0) / 0.2).max(0.0) as usize).min(n))
        } else {
            (((largo * f / 0.2) as usize + 1).min(16), 1)
        };
        for k in k0..=n.min(k0 + 48) {
            let t = f * k as f32 / n as f32;
            p.cabeza = [antes[0] + d[0] * t, antes[1] + d[1] * t, antes[2] + d[2] * t];
            if self.toca_rival(p.cabeza, radio) {
                if self.se_libra(p.ranura as usize, p.n_golpes > 0) {
                    break; // sin resultado: el rayo sigue
                }
                p.golpe = true;
                if largo > 1e-5 {
                    p.dir = [d[0] / largo, d[1] / largo, d[2] / largo];
                    if self.efe.boca.is_some() {
                        // shape->contact: el centro más el radio en la dirección del disparo
                        for j in 0..3 {
                            p.cabeza[j] += p.dir[j] * radio;
                        }
                    }
                }
                if p.agarra && self.rival_gigante {
                    p.n_golpes = 1; // BtlColl_GuardRush: solo el sonido
                } else if p.agarra && !(self.rival_guardia && !p.imparable) {
                    self.agarre_tec = Some(p.ranura);
                    p.vida = 0.0;
                } else {
                    self.golpe_rayo(p);
                }
                self.efe.resultado = Some((true, p.cabeza));
                self.efe.fin |= fuera || (p.agotado() && !self.efe.sigue);
                return;
            }
        }
        p.cabeza = choque.map_or(cab, |(_, q)| q);
        if choque.is_some() || fuera {
            if choque.is_some() {
                if p.rayo {
                    self.sacude_escenario(p.cabeza);
                }
                self.suena(SonKb::ParedTec { ranura: p.ranura, pos: p.cabeza });
            }
            p.parado = true;
            self.efe.resultado = Some((false, p.cabeza));
            self.efe.fin = true;
        }
    }

    /// Algún disparo propio puede llegar al cuerpo del rival en este paso: hace falta la pose del rival para probarlo.
    pub fn quiere_cuerpo(&self) -> bool {
        let cerca = |q: [f32; 3]| {
            let d = [q[0] - self.opp[0], q[1] - self.opp[1] - 0.9, q[2] - self.opp[2]];
            d[0] * d[0] + d[1] * d[1] + d[2] * d[2] < 25.0
        };
        self.rival_golpeable && !self.choque.lucha
            && (self.proyectiles.iter().flatten().any(|p| p.rayo || cerca(p.cabeza))
                || self.efe.vol_reg.iter().flatten().any(|g| cerca(g.pos)) || (self.fx_hab && self.efe.rayo.is_some()))
    }

    /// El punto `q` (con el radio `radio` del disparo) toca una de las esferas del cuerpo del rival
    /// (EftDet_SpheresVsFighter)
    /// y el rival se puede golpear. Sin su pose, el cilindro del muñeco (radio 0.45, alto 1.8).
    fn toca_rival(&self, q: [f32; 3], radio: f32) -> bool {
        let (esferas, n) = &self.rival_esferas;
        if *n > 0 {
            return self.rival_golpeable && esferas[..*n].iter().any(|e| {
                let d = [q[0] - e[0], q[1] - e[1], q[2] - e[2]];
                d[0] * d[0] + d[1] * d[1] + d[2] * d[2] < (e[3] + radio) * (e[3] + radio)
            });
        }
        let (dx, dz) = (q[0] - self.opp[0], q[2] - self.opp[2]);
        let dy = q[1] - self.opp[1];
        dx * dx + dz * dz < (0.45 + radio) * (0.45 + radio) && dy > -radio && dy < 1.8 + radio && self.rival_golpeable
    }

    /// BtlColl_GetHitDir de una técnica con velocidad `v`.
    fn rumbo_golpe_tec(&self, v: [f32; 3]) -> f32 {
        if self.efe.desde_atacante {
            return atan2(self.opp[0] - self.pos[0], self.opp[2] - self.pos[2]);
        }
        self.efe.rumbo_golpe.unwrap_or_else(|| atan2(v[0], v[2]))
    }

    /// El rayo toca al rival en esta actualización (EftDet_FighterPass, src/battle/eft_det_a.c:936).
    /// - Varios golpes (maxHits > 0, EftDet_HitFighterMulti): cuenta las actualizaciones en contacto (countA); pasado
    ///   el límite (más de maxHits golpes dados) solo hay contacto; entre dos golpes (menos de `intervalo`
    ///   actualizaciones desde el último) tampoco; si no, golpe (o guardia) y countA a 0. EftHit_MarkLastHit (antes de
    ///   contar): el golpe con maxHits golpes ya dados es el último, el fuerte (hit flag 0x10).
    /// - Un golpe (EftDet_HitFighter): el primero que toca, fuerte (kind != 4); luego el rayo se queda en el rival.
    /// No portado: el flag 0x20 de la definición (cada golpe fuerte, sin contacto entre golpes).
    ///
    /// El que se libra (BtlColl_TryDodge) no deja resultado: el rayo sigue su camino; false.
    fn golpe_rayo(&mut self, p: &mut Proyectil) -> bool {
        if self.se_libra(p.ranura as usize, p.n_golpes > 0) {
            return false;
        }
        let yaw_golpe = self.rumbo_golpe_tec(p.dir);
        if p.max_golpes <= 0 {
            if p.n_golpes == 0 {
                p.n_golpes = 1;
                let fuerte = !self.efe.flojo;
                self.evento = Some(Evento::ImpactoTec(p.ranura, p.dano, p.dano_guardia, yaw_golpe, 1, fuerte));
            }
            return true;
        }
        p.contacto = p.contacto.saturating_add(1);
        if p.n_golpes > p.max_golpes || (p.n_golpes > 0 && p.contacto < p.intervalo) {
            return true;
        }
        let fuerte = p.n_golpes >= p.max_golpes;
        p.n_golpes += 1;
        p.contacto = 0;
        self.evento = Some(Evento::ImpactoTec(p.ranura, p.dano, p.dano_guardia, yaw_golpe, 1, fuerte));
        true
    }

    /// EFT_TASK_ABSORBED (EftHit_CalcResult: 5): el rival absorbió el rayo, que acaba ahí sin dar más golpes (t42/03).
    pub fn tecnica_absorbida(&mut self) {
        for p in self.proyectiles.iter_mut().flatten().filter(|p| p.rayo && p.ranura >= 2) {
            p.n_golpes = p.max_golpes.max(0) + 1;
            self.efe.fin = true;
        }
    }

    /// Técnica cuya ranura tiene efecto de clase 1 (EftVolley, efectos/volea.rs): los proyectiles los crea el efecto
    /// con los eventos de la animación; aquí solo se guarda el daño de un golpe (BtlSuper_GetDamage repartido en
    /// BtlSuper_GetHitCount, como los demás disparos). Devuelve si es el caso (la técnica no dispara el suyo).
    fn disparo_rafaga(&mut self, t: &Tec) -> bool {
        let r = self.tec_ranura;
        if !self.efe.rafaga[r.min(4)] {
            return false;
        }
        self.vol_varios = (0, 0, t.max_golpes, t.intervalo);
        self.efe.varios = t.max_golpes > 0;
        self.vol_agarra = (t.es_agarre(), t.flags & 1 != 0);
        self.vol_dano = (self.dano_tecnica(t, r, false, false), self.dano_tecnica(t, r, true, false));
        self.vol_esc = t.esc_escenario;
        true
    }

    /// Los proyectiles de una ráfaga (EftBlastObj_AddHit → pasada de golpes → EftBlastObj_PostUpdate): cada registro
    /// del efecto (dos esferas, de la anterior a la posición) se prueba una vez contra el escenario (EftDet_TestStage)
    /// y contra el cilindro del muñeco más su radio, en subpasos. Golpe: un golpe de la técnica (el fuerte con
    /// EFT_HIT_FLAG_LAST) y el proyectil para; escenario: queda clavado en el punto.
    fn proyectiles_rafaga(&mut self) {
        for i in 0..self.efe.vol_reg.len() {
            let Some(g) = self.efe.vol_reg[i].take() else { continue };
            let choque = if g.modo & crate::volea::NO_ESCENARIO != 0 { None }
                else { crate::colision::barrer_disparo(g.prev, g.pos, (g.radio * self.vol_esc).max(0.008),
                    crate::destructibles::DANO_TECNICA) };
            let f = choque.map(|(f, _)| f).unwrap_or(1.0);
            let d = [(g.pos[0] - g.prev[0]) * f, (g.pos[1] - g.prev[1]) * f, (g.pos[2] - g.prev[2]) * f];
            let largo = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).raiz();
            let n = ((largo / 0.2) as usize + 1).min(16);
            let mut golpe = None;
            // otro proyectil de la misma ráfaga que toca en la misma actualización es un golpe más (EftDet_FighterPass
            // recorre todos los registros): se suma al que ya hay
            let previos = match self.evento {
                None => Some(0),
                Some(Evento::ImpactoTec(r, _, _, _, n, f)) if r as usize == self.tec_ranura && n > 0 && !f => Some(n),
                _ => None,
            };
            if let Some(b) = g.boca.filter(|_| previos.is_some()) {
                // dos cápsulas de la boca a la punta y a la anterior
                'c: for fin in [g.pos, g.prev] {
                    for k in 0..=48 {
                        let t = k as f32 / 48.0;
                        let q = [b[0] + (fin[0] - b[0]) * t, b[1] + (fin[1] - b[1]) * t, b[2] + (fin[2] - b[2]) * t];
                        if self.toca_rival(q, g.radio) {
                            golpe = Some(q);
                            break 'c;
                        }
                    }
                }
            } else if previos.is_some() && g.modo & crate::volea::NO_LUCHADOR == 0 {
                for k in 0..=n {
                    let t = k as f32 / n as f32;
                    let q = [g.prev[0] + d[0] * t, g.prev[1] + d[1] * t, g.prev[2] + d[2] * t];
                    if self.toca_rival(q, g.radio) {
                        golpe = Some(q);
                        break;
                    }
                }
            }
            let res = self.efe.vol_res.iter().position(|x| x.is_none());
            if golpe.is_some()
                && self.se_libra(self.tec_ranura, g.modo & crate::volea::VARIOS != 0 && self.vol_varios.0 > 0)
            {
                golpe = None;
            }
            if let Some(q) = golpe.filter(|_| self.vol_agarra.0 && (self.vol_agarra.1 || !self.rival_guardia)) {
                // agarra (flag 0x72): la técnica pasa a su secuencia, que es la que hace el daño; en ella el objeto que se
                // suelta (EftObjTech, evento 0x20) solo estalla
                if self.fase != Fase::Secuencia {
                    self.agarre_tec = Some(self.tec_ranura as u8);
                }
                if let Some(j) = res {
                    self.efe.vol_res[j] = Some((g.serie, q, 1));
                }
            } else if let Some(q) = golpe {
                // BtlColl_GetHitDir: hit->vel, no por dónde venía (t12/02: el primero, con el jugador corriendo de lado,
                // llega 10° más girado y da de frente)
                let v = g.vel;
                let yaw = if abs(v[0]) + abs(v[2]) > 1e-5 { self.rumbo_golpe_tec(v) } else { self.yaw };
                let (dano, guardia) = self.vol_dano;
                let mut ultimo = g.ultimo;
                if g.modo & crate::volea::VARIOS != 0 {
                    // EftDet_HitFighterMulti, como `golpe_rayo`: un golpe cada `intervalo` pasos en contacto
                    let (dados, contacto, max, intervalo) = &mut self.vol_varios;
                    *contacto = contacto.saturating_add(1);
                    if *dados > *max || (*dados > 0 && *contacto < *intervalo) {
                        continue;
                    }
                    ultimo = *dados >= *max;
                    (*dados, *contacto) = (*dados + 1, 0);
                    // EftHit_CalcResult: el último golpe devuelve el resultado 4, que acaba la tarea
                    self.efe.fin |= ultimo;
                }
                self.evento = Some(Evento::ImpactoTec(self.tec_ranura as u8, dano, guardia, yaw,
                    previos.unwrap_or(0) + 1, ultimo));
                if let Some(j) = res {
                    self.efe.vol_res[j] = Some((g.serie, q, if self.rival_guardia { 2 } else { 1 }));
                }
            } else if choque.is_some() {
                let fin = [g.prev[0] + d[0], g.prev[1] + d[1], g.prev[2] + d[2]];
                if g.capsulas {
                    self.sacude_escenario(fin);
                }
                self.suena(SonKb::ParedTec { ranura: self.tec_ranura as u8, pos: fin });
                if let Some(j) = res {
                    self.efe.vol_res[j] = Some((g.serie, fin, 0));
                }
            }
        }
    }

    /// El sonido de un ki blast recién girado (`p.ajeno`: ahora es del rival, lo desvió él).
    fn suena_giro(&mut self, p: &Proyectil, devuelto: bool) {
        let rebota = !devuelto && if p.ajeno { self.rival_rebota } else { self.propio.rebota };
        self.suena(SonKb::Gira { kb: p.kb, devuelto, rival: p.ajeno, rebota });
    }

    fn flags_a(&self, ranura: usize) -> u32 {
        if (2..=4).contains(&ranura) { self.tec_flags_a[ranura - 2] } else { 0 }
    }

    /// BtlSuper_ShakeOnEvent: con flagsA 0x10000000 a las cámaras cercanas, si no solo a la suya.
    pub fn sacudir_tec(&mut self, ranura: usize, fuerza: f32, segundos: f32) {
        if self.flags_a(ranura) & 0x1000_0000 != 0 {
            self.sacude = Some(crate::camara_juego::Cerca { pos: self.pos, cerca: 100.0, lejos: 1000.0, fuerza, segundos });
        } else {
            self.cam.temblor(fuerza, segundos);
        }
    }

    /// El evento de disparo (0x400) de la animación de una técnica con varios: temblor (10, 0.1) en cada uno.
    pub fn evento_disparo_tec(&mut self) {
        let varios = matches!(self.disparo, Some((a, _, n)) if a == self.anim && n >= 2);
        if varios && self.accion == Accion::Tecnica && self.fase == Fase::Disparo && self.flags_a(self.tec_ranura) & 0x400_0000 != 0 {
            self.sacudir_tec(self.tec_ranura, 10.0, 0.1);
        }
    }

    /// EftHit_CheckStage (eft_det_a.c:1352): un disparo con forma de cápsula (los rayos) contra el escenario.
    fn sacude_escenario(&mut self, pos: [f32; 3]) {
        self.sacude = Some(crate::camara_juego::Cerca { pos, cerca: 100.0, lejos: 1500.0, fuerza: 3.0, segundos: 0.5 });
    }

    /// BtlAct_PlayLandFx (btl_act_d.c:325): the giants (parameter +2 = 4) shake the cameras around them when they land.
    fn sacude_al_caer(&mut self, p: &Params) {
        if p.unk2 == 4 {
            self.sacude = Some(crate::camara_juego::Cerca { pos: self.pos, cerca: 100.0, lejos: 1000.0, fuerza: 3.0, segundos: 0.3 });
        }
    }

    fn suena(&mut self, s: SonKb) {
        if let Some(x) = self.son_kb.iter_mut().find(|x| x.is_none()) {
            *x = Some(s);
        }
    }

    /// El disparo toca a su blanco: el rival o, si es `ajeno` (desviado o devuelto), quien lo disparó (`propio`).
    fn toca(&self, ajeno: bool, q: [f32; 3], radio: f32) -> bool {
        if !ajeno {
            return self.toca_rival(q, radio);
        }
        let s = &self.propio;
        if s.n > 0 {
            return s.golpeable && s.esferas[..s.n].iter().any(|e| {
                let d = [q[0] - e[0], q[1] - e[1], q[2] - e[2]];
                d[0] * d[0] + d[1] * d[1] + d[2] * d[2] < (e[3] + radio) * (e[3] + radio)
            });
        }
        let (dx, dy, dz) = (q[0] - s.pos[0], q[1] - s.pos[1], q[2] - s.pos[2]);
        s.golpeable && dx * dx + dz * dz < (0.45 + radio) * (0.45 + radio) && dy > -radio && dy < 1.8 + radio
    }

    /// Lo que contesta el luchador al que llega el ki blast (EftDet_FighterPass, eft_det_a.c:976), antes de la guardia
    /// y el golpe:
    /// - BtlColl_TryDeflect: la habilidad 0x80 en Max Power (sin el flag 0x52), venga de donde venga; o su 0x3B (flags
    ///   0x50 / 0x51) o el desvío a tiempo, de frente (no BtlColl_IsFacing), y cobra 5000 de Blast (`cobrar_desvios`).
    /// - BtlColl_TryReflect: con el flag 0x52 (el desvío 0x3C), de frente.
    /// Un ki blast ya desviado sigue como si nada (EftKiBlast_PostUpdate con EFT_KIBLAST_DEFLECTED).
    fn respuesta_kb(&mut self, p: &Proyectil, yaw_golpe: f32) -> Respuesta {
        let (yaw, rebota, desvia, refleja) = if p.ajeno {
            (self.propio.yaw, self.propio.rebota, self.propio.desvia, self.propio.refleja)
        } else {
            (self.rival_yaw, self.rival_rebota, self.rival_desvia, self.rival_refleja)
        };
        let de_frente = abs(ang(yaw - yaw_golpe)) >= PI / 2.0;
        let devuelto = refleja && de_frente;
        if !devuelto && (refleja || !(rebota || (desvia && de_frente))) {
            return Respuesta::Golpe;
        }
        if !devuelto && !rebota {
            if p.ajeno {
                self.blast = (self.blast + 5000).min(self.blast_max);
            } else {
                self.desviados += 1;
            }
        }
        if p.desviado { Respuesta::Nada } else { Respuesta::Gira(devuelto) }
    }

    /// EftKiBlast_Turn (eft_r.c:1070): el ki blast sale hacia la dirección de quien lo desvía o lo devuelve y pasa a
    /// ser suyo. Desviado: deja de perseguir y no se gira más. Devuelto: su vida empieza otra vez.
    fn girar_kb(&mut self, p: &mut Proyectil, devuelto: bool) {
        p.dir = self.dir_desvio(p.ajeno);
        p.ajeno = !p.ajeno;
        if devuelto {
            p.vida = p.vida0;
        } else {
            p.giro = 0.0;
            p.desviado = true;
        }
    }

    /// BtlCharApi_GetDeflectDir (btl_capi_a.c:992) del luchador que lo desvía (`propio`: este; si no, el rival): lo que
    /// mira girado dos ángulos al azar según su animación (0xF9 a un lado, 0xFA al otro, 0xFB / 0x19 hacia atrás,
    /// 0xFC),
    /// o un cono de 0.3 radianes hacia su rival. Las cuentas, en las coordenadas del juego (y hacia abajo, z al revés).
    fn dir_desvio(&mut self, propio: bool) -> [f32; 3] {
        let (yaw, anim) = if propio { (self.propio.yaw, self.propio.anim) } else { (self.rival_yaw, self.rival_anim) };
        let rango = |s: &mut Self, a: f32, b: f32| s.azar() * a + b;
        let (a1, a2) = match anim {
            0xF9 => (rango(self, 0.3, 0.3), -rango(self, 0.8, 0.5)),
            0xFA => (rango(self, 0.3, 0.3), rango(self, 0.8, 0.5)),
            0x19 | 0xFB => (rango(self, 0.5, 2.5), rango(self, 1.8, -0.9)),
            0xFC => (rango(self, 0.3, 0.3), rango(self, 1.2, -0.6)),
            _ => (rango(self, 0.6, -0.3), rango(self, 2.0 * PI, -PI)),
        };
        let mut f = [sin(yaw), 0.0, -cos(yaw)];
        if !matches!(anim, 0xF9..=0xFC | 0x19) {
            let (de, a) = if propio { (self.propio.pos, self.opp) } else { (self.opp, self.propio_pos()) };
            let d = [a[0] - de[0], de[1] - a[1], de[2] - a[2]];
            let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).raiz();
            if l > 1e-4 {
                f = [d[0] / l, d[1] / l, d[2] / l];
            }
        }
        let l = (f[0] * f[0] + f[2] * f[2]).raiz().max(1e-4);
        let v = girar_eje(girar_eje(f, [f[2] / l, 0.0, -f[0] / l], a1), f, a2);
        [v[0], -v[1], -v[2]]
    }

    /// Dónde está este luchador: en una reacción del oponente con IA su batalla no lo sigue (`propio`, main.rs).
    fn propio_pos(&self) -> [f32; 3] {
        self.propio.donde.unwrap_or(self.pos)
    }

    /// ¿Vuela algún ki blast suyo desviado o devuelto? (hace falta `propio`: su cuerpo y su estado).
    pub fn hay_ajenos(&self) -> bool {
        self.proyectiles.iter().flatten().any(|p| p.ajeno)
    }

    /// Un ki blast con efecto (EftKiBlast_AddHitRecord → pasada de golpes → EftKiBlast_PostUpdate): posición,
    /// anterior y radio son los del registro de golpe del efecto (dos esferas); contra el escenario se prueba el
    /// avance (EftDet_TestStage) y contra el muñeco su cilindro más el radio en subpasos de la anterior a la
    /// posición. Al tocar (golpe o escenario) el efecto recibe el punto (EFT_R_HIT_END) y el disparo acaba. Devuelve
    /// si sigue: sin registro antes del primero espera; sin registro después, el efecto acabó.
    fn kb_del_efecto(&mut self, i: usize, p: &mut Proyectil) -> bool {
        let Some((_, pos, prev, radio)) = self.efe.kb_reg[i].filter(|r| r.0 == p.serie) else { return !p.visto };
        if self.efe.kb_choco >> (i & 7) & 1 != 0 {
            p.inofensivo = true; // EFT_TASK_LOST_CLASH: la bomba que perdió un choque sigue, sin golpear
            self.efe.kb_choco &= !(1 << (i & 7));
        }
        p.visto = true;
        p.radio = radio;
        let explota = self.efe.kb_explota >> (i & 7) & 1 != 0;
        // (los sueltos rebotan y se paran: lo que barre es de la posición anterior del registro a la nueva)
        let antes = if p.suelto != 0 && p.golpe_visto { prev } else { p.cabeza };
        p.golpe_visto = true;
        let mut normal = [0.0, 1.0, 0.0];
        let choque = if explota { None } else {
            crate::colision::barrer_disparo_normal(antes, pos, (radio * p.esc_escenario).max(0.008),
                crate::destructibles::DANO_KI, &mut normal)
        };
        let f = choque.map(|(f, _)| f).unwrap_or(1.0);
        let fin = [antes[0] + (pos[0] - antes[0]) * f, antes[1] + (pos[1] - antes[1]) * f,
            antes[2] + (pos[2] - antes[2]) * f];
        // las dos esferas del registro: de la anterior a la posición (cortada en el escenario)
        let d = [fin[0] - prev[0], fin[1] - prev[1], fin[2] - prev[2]];
        let largo = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).raiz();
        let n = ((largo / 0.2) as usize + 1).min(16);
        for k in 0..=n {
            let t = k as f32 / n as f32;
            let q = [prev[0] + d[0] * t, prev[1] + d[1] * t, prev[2] + d[2] * t];
            if !p.inofensivo && self.toca(p.ajeno, q, radio) {
                let dir = if largo > 1e-5 && !explota {
                    [d[0] / largo, d[1] / largo, d[2] / largo]
                } else if p.suelto == 3 {
                    [self.opp[0] - q[0], 0.0, self.opp[2] - q[2]] // un volumen quieto: de él al rival
                } else {
                    p.dir
                };
                let yaw_d = atan2(dir[0], dir[2]);
                match self.respuesta_kb(p, yaw_d) {
                    Respuesta::Golpe => {}
                    Respuesta::Nada => break,
                    // la bomba y el disco no hacen caso del desvío (EftKiBomb_HandleHits, EftDisc_PostUpdate): siguen,
                    // pero ya no golpean
                    Respuesta::Gira(devuelto) if p.suelto >= 3 => {
                        p.inofensivo = true;
                        self.suena_giro(p, devuelto);
                        break;
                    }
                    Respuesta::Gira(devuelto) => {
                        // sigue desde aquí con otra dirección: el efecto lo gira en su PostUpdate, y hasta su registro
                        // siguiente no hay nada que probar
                        self.girar_kb(p, devuelto);
                        p.cabeza = q;
                        p.visto = false;
                        self.efe.kb_reg[i] = None;
                        self.efe.kb_res[i] = Some((p.serie, q, ResKb::Girado(p.dir, devuelto)));
                        self.suena_giro(p, devuelto);
                        return true;
                    }
                }
                p.golpe = true;
                p.cabeza = q;
                p.dir = dir;
                let yaw_golpe = atan2(p.dir[0], p.dir[2]);
                if p.ajeno {
                    self.devuelto = Some((p.kb, p.partes, yaw_golpe));
                } else {
                    self.evento = Some(Evento::Impacto(p.dano, yaw_golpe, p.kb));
                }
                self.efe.kb_res[i] = Some((p.serie, q, ResKb::Luchador));
                p.inofensivo = true;
                return p.suelto == 3; // la bomba sigue: explota donde está
            }
        }
        p.cola = prev;
        p.cabeza = fin;
        if choque.is_some() {
            let bomba = p.suelto == 3;
            self.efe.kb_res[i] = Some((p.serie, fin, if p.suelto != 0 { ResKb::Rebote(normal) }
                else { ResKb::Escenario }));
            self.suena(SonKb::Pared { kb: p.kb, pos: fin });
            return bomba;
        }
        // EftHit_ClampToStage: el que se sale del escenario acaba en su borde (la bomba rebota hacia dentro)
        if let (true, Some((radio, _))) = (p.suelto != 0 && !explota, crate::colision::limites()) {
            let r = (fin[0] * fin[0] + fin[2] * fin[2]).raiz();
            if r > radio {
                let borde = [fin[0] * radio / r, fin[1], fin[2] * radio / r];
                self.efe.kb_res[i] = Some((p.serie, borde, ResKb::Escenario));
                return p.suelto == 3;
            }
        }
        true
    }

    /// El disparo `i`, recién creado, vuela con su efecto si lo hay: el conjunto de su lista (EftKiBlast_Fire) o el
    /// modelo de los tipos 2 a 5. Las bombas salen de dos en dos (EftKiBomb_Fire), cada una con su golpe.
    fn kb_con_efecto(&mut self, i: usize, t: &KiBlastTipo, nodo: u32, k: u8) {
        let suelto = if t.tipo < 8 && self.efe.kb_sueltos >> t.tipo & 1 != 0 { t.tipo } else { 0 };
        if suelto == 0 && !self.efe.kb_hay[(t.tipo != 0) as usize] {
            return;
        }
        let mut poner = Some(i);
        for _ in 0..if suelto == 3 { 2 } else { 1 } {
            let (Some(j), Some(mut q)) = (poner, self.proyectiles[i]) else { return };
            self.disp_serie = self.disp_serie.wrapping_add(1);
            (q.efecto, q.serie, q.suelto) = (true, self.disp_serie, suelto);
            if matches!(suelto, 2 | 3 | 5) {
                q.vida = 1200.0; // lo que dure el efecto: una bomba, 300 actualizaciones como mucho
                q.vida0 = q.vida;
            }
            self.efe.kb_lanz[j] = Some(LanzKb { serie: q.serie, dir: q.dir, nodo, tipo: t.tipo, tiempo: t.tiempo,
                vel: t.vel, giro: t.giro, radio: t.radio, nivel: k, paleta: t.paleta });
            self.efe.kb_reg[j] = None;
            self.efe.kb_res[j] = None;
            self.proyectiles[j] = Some(q);
            poner = self.proyectiles.iter().position(|x| x.is_none());
        }
    }

    /// Empieza a cargar un ki blast (petición 0x17 de las acciones 0xAF, 0xB1 y 0xB3): `nodo`, el del evento de su
    /// animación de disparo (BtlAct_PlaySubAnim), con los cambios de BtlFx_SpawnHitSparkReq17.
    pub fn carga_kiblast(&mut self, nodo: u32, p: &Params) {
        if let Some(k) = self.kb_tipo_actual() {
            let t = &p.kb_tipos[k as usize];
            let nodo = match nodo { 0x15 => 0x1F, 0x23 => 0x2D, n => n };
            self.efe.kb_carga = Some(CargaKb { nodo, tipo: t.tipo, paleta: t.paleta });
        }
    }

    /// Flag 0x8E: cargando un ki blast, hasta el evento de su animación de disparo.
    fn cargando_kiblast(&self) -> bool {
        match self.anim {
            0x7B | 0x7C | 0x84 | 0x85 | 0x87 | 0x88 | 0x8A | 0x8B | 0x8D | 0x8E => self.es_kiblast(),
            0x7D | 0x86 | 0x89 | 0x8C | 0x8F => {
                self.es_kiblast() && !matches!(self.disparo, Some((a, f, _)) if a == self.anim && self.f >= f)
            }
            _ => false,
        }
    }

    /// Lo que los efectos de los ki blasts miran de este luchador. En cada paso, después de moverse.
    fn publicar_kb(&mut self) {
        self.efe.kb_cargando = self.cargando_kiblast();
        self.efe.kb_altura = self.altura * 10.0;
        self.efe.kb_rival = Some(self.opp);
    }

    /// Dirección de apuntado de un disparo desde el nodo 0x11 (como `disparar`, sin dispersión): hacia el rival
    /// fijado o al frente (EftAim_GetDir), en coordenadas del port.
    pub fn apunte(&self) -> [f32; 3] {
        let o = self.nodo_mundo(0x11);
        let b = self.blanco();
        let d = if self.fijado { [b[0] - o[0], b[1] - o[1], b[2] - o[2]] } else { [sin(self.yaw), 0.0, cos(self.yaw)] };
        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).raiz().max(1e-4);
        [d[0] / l, d[1] / l, d[2] / l]
    }

    /// Ranura de la técnica en curso o de la última (2..4).
    pub fn ranura_tec(&self) -> usize {
        self.tec_ranura
    }

    /// La ranura cuyos efectos están en curso: 0 / 1 desde que empieza una habilidad hasta la técnica siguiente.
    pub fn ranura_fx(&self) -> usize {
        if self.fx_hab { self.hab_ranura } else { self.tec_ranura }
    }

    /// El luchador sigue en la acción de esos efectos (EftTechEvt_IsInSkill / la técnica).
    pub fn en_accion_fx(&self) -> bool {
        self.accion == if self.fx_hab { Accion::Habilidad } else { Accion::Tecnica }
    }

    /// El golpe de una habilidad: el registro de su efecto (EftBlast_AddHit: dos esferas o la cápsula desde la boca)
    /// contra el cuerpo del rival, una vez por actualización. Un golpe, o hasta maxHits + 1 separados por el intervalo
    /// (EftDet_HitFighter / HitFighterMulti). El resultado no vuelve al efecto (EftHit_CalcResult lo borra con las
    /// habilidades, eft_a.c:701). Con sub distinto de 4, solo si el rival está delante (btl_char_coll_b.c:714).
    fn golpe_habilidad(&mut self) {
        if !self.fx_hab {
            return;
        }
        let Some((cabeza, cola, radio)) = self.efe.rayo.take() else { return };
        let h = self.hab_def;
        // BtlColl_GetHitDir con las ranuras 0 / 1: del atacante al rival
        let yaw = atan2(self.opp[0] - self.pos[0], self.opp[2] - self.pos[2]);
        if self.evento.is_some() || (h.sub != 4 && ang(yaw - self.yaw).abs() > PI / 2.0) {
            return;
        }
        let ini = self.efe.boca.take().unwrap_or(cola);
        let d = [cabeza[0] - ini[0], cabeza[1] - ini[1], cabeza[2] - ini[2]];
        let largo = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).raiz();
        let n = ((largo / 0.2) as usize + 1).min(128);
        let toca = (0..=n).any(|k| {
            let t = k as f32 / n as f32;
            self.toca_rival([ini[0] + d[0] * t, ini[1] + d[1] * t, ini[2] + d[2] * t], radio)
        });
        if !toca || self.se_libra(self.hab_ranura, self.hab_golpes > 0) {
            return;
        }
        self.hab_contacto = self.hab_contacto.saturating_add(1);
        let limite = h.max_golpes.max(0);
        if self.hab_golpes > limite || (self.hab_golpes > 0 && self.hab_contacto < h.intervalo) {
            return;
        }
        self.hab_golpes += 1;
        self.hab_contacto = 0;
        self.evento = Some(Evento::ImpactoTec(self.hab_ranura as u8, h.dano, h.dano_guardia, yaw, 1, false));
    }

    /// ¿Se dibuja el cilindro sustituto (escena::dibujar_disparo)? No para el rayo de una ranura con efecto
    /// (EftBlast, efectos/tecnicas.rs), que ya lo dibuja el paquete original, ni para el proyectil de una ranura con
    /// efecto de clase 9 (efectos/rush.rs; p. ej. la Genkidama de la 0x2E8, c3_r4.bin).
    pub fn dibujar_sustituto(&self, p: &Proyectil) -> bool {
        let r = (p.ranura as usize).min(4);
        !(p.ranura >= 2 && ((p.rayo && self.efe.hay[r] && !self.efe.sin_modelo) || self.efe.proyectil[r])) && !p.efecto
    }

    /// Durante la secuencia de un rush: animación y fotograma que hace el rival (BtlAct_SuperRushSequenceHandler, lado
    /// de la víctima: +0x1C + paso, en el mismo bloque de la ranura).
    pub fn victima(&self) -> Option<Victima> {
        if self.en_secuencia() {
            let base = 0x105 + (self.tec_ranura - 2) * 0x22;
            let nivel = self.anim.saturating_sub(base + 0x17);
            Some(Victima { anim: base + 0x1C + nivel, f: self.f, origen: self.seq_base, yaw: self.seq_yaw,
                tabla: self.seq_tabla, libre: self.seq_libre })
        } else {
            None
        }
    }

    /// Flag 0x6F (BtlHit_ApplyGuard resultados 6..8, BtlHit_CheckRush contra una guardia de frente): acción forzada
    /// 0xCA
    /// (BtlAct_CheckForced), tambaleo con la animación 0xDF sin fundido; speed = fallSpeed = 0. Termina el corte de
    /// cámara de la acción anterior (cambio de acción: ChrCam_EndCut).
    /// Las pulsaciones que abren las ventanas de defensa, juntadas por actualización (BtlInput_TestAction 39: GUARD
    /// pulsado; 38: ↑ y RUSH pulsados; 43: GUARD mantenido y ← / → pulsado) y, en cada actualización,
    /// BtlMove_UpdateDefenseTimers. Corre en todas las acciones, también en la reacción (`paso` la llama antes de
    /// salir) y, para el oponente con IA mientras reacciona, desde `solo_defensa`.
    fn entradas_defensa(&mut self, e: &Entrada, p: &Params) {
        // bits de dirección como `historial`: eje dominante con umbral 0.5 (`umbral_dir` con la entrada de la IA)
        let u = self.umbral_dir();
        let dir = if abs(e.sx) >= abs(e.sy) {
            if e.sx > u { D_DER } else if e.sx < -u { D_IZQ } else { 0 }
        } else if e.sy < -u {
            D_ARRIBA
        } else if e.sy > u {
            D_ABAJO
        } else {
            0
        };
        let nuevo = dir & !self.def_dir_ant;
        self.def_guardia_p |= e.guardia && !self.def_guardia_ant;
        self.def_arriba_p |= nuevo & D_ARRIBA != 0;
        self.def_rush_p |= e.rush && !self.def_rush_ant;
        self.def_lado_p |= e.guardia && nuevo & (D_IZQ | D_DER) != 0;
        self.def_guardia_ant = e.guardia;
        self.def_rush_ant = e.rush;
        self.def_dir_ant = dir;
        self.def_dir = dir;
        if !self.tick {
            return;
        }
        self.cuadro = self.cuadro.wrapping_add(1);
        self.acc_t = self.acc_t.saturating_add(1);
        // `on` = entrada 39 con el objetivo fijado (flag 5)
        let on = self.def_guardia_p && self.fijado;
        let e38 = self.def_arriba_p && self.def_rush_p;
        let e43 = self.def_lado_p;
        self.lado_p = e43;
        (self.def_guardia_p, self.def_arriba_p, self.def_rush_p, self.def_lado_p) = (false, false, false, false);
        let d = &mut self.defensa;
        if self.esquivo {
            d.t1068 = -30;
            d.t106c = -30;
            d.t107c = -30;
        }
        d.t1068 -= 1;
        if d.t1068 < -30 {
            d.t1068 = -30;
            if on {
                let hp = self.salud_ratio;
                d.t1068 = if hp < 0.3 { 2 } else if hp < 0.7 { 3 } else { 4 };
            }
        } else {
            if on {
                d.t1068 = -1;
            }
            if self.golpeado {
                d.t1068 = -30;
            }
        }
        // +0x106C / +0x107C: 4 con el flag 0x138 (lo levanta la reacción de los lanzamientos, que la batalla no
        // lleva): 2
        d.t106c -= 1;
        if d.t106c < -30 {
            d.t106c = -30;
            if on {
                d.t106c = 2;
            }
        } else if on {
            d.t106c = -1;
        }
        d.t1070 -= 1;
        if d.t1070 < -30 {
            d.t1070 = -30;
            if e38 {
                d.t1070 = 1;
            }
        } else if e38 {
            d.t1070 = -1;
        }
        d.absorbe = p.flags & 2 != 0;
        d.t1074 -= 1;
        if d.t1074 < -15 {
            d.t1074 = -15;
            if e43 && p.flags2 & 0x20 != 0 {
                d.t1074 = 5;
            }
        }
        d.t1078 -= 1;
        if d.t1078 < -30 {
            d.t1078 = -30;
            if on {
                d.t1078 = 5;
            }
        }
        d.t107c -= 1;
        if d.t107c < -30 {
            d.t107c = -30;
            if on {
                d.t107c = 2;
            }
        } else if on {
            d.t107c = -1;
        }
        d.t1080_ant = d.t1080;
        if p.flags2 & 8 != 0 {
            d.t1080 = (d.t1080 + 1).min(1);
            if on {
                d.t1080 = -15;
            }
        } else {
            d.t1080 = -1;
        }
        // BtlChar_UpdateSeqFlags: el flag 0x80 dura lo que la técnica del otro (0xAF)
        self.librado &= self.rival_tecnica;
        if self.librado && self.stats.objetos.tiene(0x38) {
            d.t106c = 1;
        }
        self.esquivo = false;
        self.golpeado = false;
    }

    /// BtlAct_UpdateGauges (btl_char_action.c:803) menos lo que llena la animación: también corre mientras reacciona a un golpe, sin nada
    /// del `paso` (`cpu.rs`). `barras_128`: con los flags 0x125, 0x126 o 0x128, nada. `anim`, la que tiene; `sin_ki`, el flag 0xBE.
    pub fn medidores(&mut self, p: &Params, barras_128: bool, en_reaccion: bool, anim: usize, sin_ki: bool) {
        // la acción que queda puesta al empezar una reacción ya no es la suya
        let accion_128 = !en_reaccion && self.accion_choque() != 0;
        // ---- barra de Max Power (BtlAct_UpdateGauges): sin el flag 0xBB se vacía 30000 en +0x54 s; vacía, fin del
        // modo.
        //      Técnicas y transformaciones levantan 0xBB (BtlSuper_SetFiringFlags, BtlActChange_SetFlags)
        // (las acciones de choque levantan 0xBB y 0x128: BtlAct_UpdateGauges no hace nada, btl_act_e.c)
        if accion_128 || !en_reaccion && matches!(self.accion, Accion::Tecnica | Accion::Transformacion | Accion::Relevo) {
            self.mp_quieta = true;
        }
        // tampoco con los flags 0x125 / 0x126 de una parada ni con el 0x128 (BtlSuper_RequestHitStop, SetRushFlags)
        // (BtlMember_SubMaxPower y BtlMember_IsMaxPowerEmpty corren sin el flag 0xBB aunque la barra ya esté a 0: un
        // gasto de ki pagado la deja a 0 (BtlMember_SpendKi, p. ej. el de una técnica) y el modo acaba en cuanto la
        // técnica deja de levantar 0xBB)
        if self.tick && !barras_128 && !self.mp_quieta {
            if self.max_power > 0 {
                let baja = p.objetos.max_power(30000 / ((p.mp_tiempo * 30.0) as i32).max(1));
                self.max_power = (self.max_power - baja).max(0);
            }
            if self.max_power == 0 && self.potenciado {
                self.potenciado = false;
                self.stats.fin_max_power(); // BtlStat_EndKind3
                self.puestas.fin_3();
                self.linea(&[b"max power: fin"]);
            }
        }
        if self.tick {
            self.mp_quieta = false;
        }
        // ---- flag 0x98 (habilidad 0x18): gasta skillKiRate por actualización, no en el cuadro en que se puso (0x99)
        // ni
        //      durante una técnica; sin ki, fin (BtlAct_EndFlag98). BtlMember_SpendKi sin forzar: en Max Power no gasta
        if self.tick && !barras_128 && self.drenaje > 0.0 {
            if self.drenaje_99 {
                self.drenaje_99 = false;
            } else if (en_reaccion || self.accion != Accion::Tecnica) && self.gastar_ki(self.drenaje, false) {
                self.drenaje = 0.0;
                self.stats.fin_drenaje(); // BtlAct_EndFlag98 -> BtlStat_EndKind4
            } else if self.ki <= 0.0 {
                self.drenaje = 0.0;
                self.stats.fin_drenaje();
            }
        }
        // ---- medidor +0xD80: −400 por actualización hasta 0, o hasta 50000 con la habilidad potenciada 1 (Max Power y
        //      flags3 & 1; btl_char_action.c:902), o hasta el suelo de una habilidad (+0xE20)
        if self.tick && !barras_128 {
            // BtlStat_Update: los temporales y, al dejar una técnica (0x105..0x132), los de tipo 2
            self.stats.paso();
            let tecnica = self.accion == Accion::Tecnica && !en_reaccion;
            if self.stats_tecnica && !tecnica {
                self.stats.fin_tecnica();
                self.puestas.fin_2();
            }
            self.stats_tecnica = tecnica;
            self.puestas.paso(); // BtlSkill_UpdateTimers
            let suelo = if self.potenciado && p.flags3 & 1 != 0 { 50000 } else { 0 };
            self.medidor = (self.medidor - 400).max(suelo).max(self.puestas.suelo);
        }
        // ---- los objetos Z que dan ki o vida, una vez por segundo (secTimer)
        if self.tick && !barras_128 {
            self.seg_t += 1;
            if self.seg_t >= 30 {
                self.seg_t = 0;
                self.segundo = true;
                let (ki, vida) = p.objetos.cada_segundo(self.agua.hundido);
                self.cura += vida;
                if !sin_ki && self.drenaje == 0.0 && crate::anim::flags_anim(anim) & 0x10000 != 0 {
                    self.ki = (self.ki + ki as f32).min(KI_MAX);
                }
            }
        }
    }

    /// Para el oponente con IA mientras reacciona (su batalla no da pasos): el cuadro de 60 Hz de las ventanas de
    /// defensa con su entrada.
    pub fn solo_defensa(&mut self, e: &Entrada, p: &Params) {
        self.tick = !self.tick;
        if self.congelado {
            self.esperar_quieto(e);
            return;
        }
        // BtlInput_Sample corre también en las reacciones, como en `paso`: sin esto, al recuperarse valía el mando de
        // cuando empezó la reacción, y un botón pulsado entonces contaba como un toque nuevo (t20/09, t21/06)
        let muestra = self.muestrear(e);
        self.entradas_defensa(&muestra, p);
        self.historial(&muestra);
    }

    /// Lo que BtlHit_CheckDodge mira de este luchador como defensor (`cuadro`: el contador global, el del jugador).
    pub fn defensor(&self, cuadro: u32) -> Defensor {
        Defensor {
            t1068: self.defensa.t1068,
            t1070: self.defensa.t1070,
            t1078: self.defensa.t1078,
            izq: self.def_dir & D_IZQ != 0,
            der: self.def_dir & D_DER != 0,
            abajo: self.def_dir & D_ABAJO != 0,
            vaiven_4e: self.vaiven_4e(),
            cuadro,
            ki: self.ki,
            puestas: self.puestas,
            siempre: [self.siempre_esquiva(0), self.siempre_esquiva(0x800)],
            golpes_dados: self.acierto || self.fin_de_golpes(),
        }
    }

    /// El contador de golpes de su animación llegó al último (BtlObj: hitNo == ~unkCAC).
    fn fin_de_golpes(&self) -> bool {
        matches!(self.ventanas, Some((a, w, n)) if a == self.anim && n > 0 && self.f > w[n as usize - 1].1)
    }

    /// Un golpe de la técnica (o habilidad) `ranura`: si es el primero (`dados`, EftHit_GetHitCount) y el rival se libra, no lo es.
    /// BtlColl_TryDodge va antes de contarlo.
    fn se_libra(&mut self, ranura: usize, dados: bool) -> bool {
        if dados || !self.rival_libra || (ranura < 2 && self.hab_def.flags & 0x40_0000 == 0) {
            return false;
        }
        self.evento = Some(Evento::TecEsquivada(ranura as u8));
        true
    }

    /// Dónde acaba el rival la actualización, con la mitad ya hecha (`opp`): el movimiento de los dos pasos es el mismo.
    fn opp_final(&self) -> [f32; 3] {
        let d: [f32; 3] = core::array::from_fn(|k| self.opp[k] - self.opp_ini[k]);
        if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] > 9.0 { self.opp } else { core::array::from_fn(|k| self.opp[k] + d[k]) }
    }

    /// Dónde estaba al empezar este paso.
    pub fn al_empezar(&self) -> [f32; 3] {
        self.pos_ini
    }

    /// La carrera de una técnica toca al rival (BtlHit_CheckRush), antes de la guardia: true si no hay golpe. `sitio`: la que atrapa
    /// desde donde está (tipo 10, flag 0xA5).
    fn carrera_fallida(&mut self, t: &Tec, sitio: bool) -> bool {
        let c = self.rival_carrera;
        let falla = if c.intocable {
            None
        } else if c.gigante && t.flags & 0x800_0000 == 0 {
            self.rebota = true;
            None
        } else if c.a_tiempo && !sitio {
            Some(Fallo::ATiempo)
        } else if c.de_frente && sitio {
            Some(Fallo::Suelto)
        } else if c.sola {
            Some(Fallo::Sola)
        } else {
            return false;
        };
        self.enfriamiento = t.enfr * 60.0;
        self.evento = falla.map(Evento::RushFallado);
        if falla == Some(Fallo::Suelto) {
            self.repelido();
        } else if !self.rebota && !sitio {
            // flag 0x63: velocidad 0 y la animación final
            self.v = 0.0;
            self.fase = Fase::Final;
            self.anim_fundido(0x105 + (self.tec_ranura - 2) * 0x22 + 6, false, 0.15);
        }
        true
    }

    /// Flag 0x98.
    pub fn gasta_ki(&self) -> bool {
        self.drenaje > 0.0
    }

    /// Alguna esquiva sin pulsar (`fl`, los flags de su animación): la que queda de sus habilidades o el flag 0x57 (btl_char_action.c:1132).
    pub fn le_queda_esquiva(&self, fl: u32) -> bool {
        self.puestas.pasos > 0 || self.puestas.ataques > 0 || self.puestas.todo > 0 || self.siempre_esquiva(fl)
    }

    fn siempre_esquiva(&self, fl: u32) -> bool {
        self.potenciado && self.stats.objetos.tiene(0x42) || fl & 0x800 != 0 && self.stats.objetos.tiene(0x39)
    }

    /// Lo que mira de este luchador la carrera de una técnica del otro. `anim`: los flags de la animación con la que está.
    pub fn ante_carrera(&self, fl: u32, libre: bool, intocable: bool, gigante: bool, de_frente: bool) -> Carrera {
        let abierta = libre && self.defensa.t107c > 0;
        Carrera {
            intocable: intocable || fl & 0x800 != 0,
            gigante,
            a_tiempo: abierta && fl & 0xB1 != 0,
            de_frente: abierta && fl & 0x31 != 0 && de_frente,
            sola: libre && fl & 0xB1 != 0 && (self.puestas.pasos > 0 || self.puestas.ataques > 0),
        }
    }

    /// Se libra del golpe de una técnica (BtlColl_TryDodge): `libra` como la da `Puestas::librar`, None si pulsó a tiempo. `carrera`:
    /// de su carrera, donde la habilidad 0x37 ataca. `ranura`: la de la técnica (0 y 1, una habilidad).
    pub fn librarse(&mut self, a_tiempo: bool, carrera: bool, ranura: usize) {
        if matches!(self.forzado, Some(Pedido::EsquivaPaso(..) | Pedido::EsquivaAtaque)) {
            return;
        }
        let mut lado = (self.cuadro % 2) as u8 + 1;
        if !carrera && self.def_dir & (D_IZQ | D_DER) != 0 {
            lado = if self.def_dir & D_DER != 0 { 2 } else { 1 };
        }
        let mut ataca = false;
        // de una técnica, la barra de la 0x22 solo sale la primera vez
        let primera = carrera || ranura >= 2 && !self.librado;
        self.librado |= !carrera && ranura >= 2;
        if a_tiempo {
            if primera && self.stats.objetos.tiene(0x22) {
                self.blast = (self.blast + 100000).min(self.blast_max);
            }
        } else if let Some(l) = self.puestas.librar(false) {
            self.nombre = l.ranura.or(self.nombre);
            ataca = l.ataca && carrera;
        }
        self.esquivo = !ataca;
        self.forzado = Some(if ataca { Pedido::EsquivaAtaque } else { Pedido::EsquivaPaso(lado, false) });
        self.forzado_ya = carrera;
        if !carrera {
            self.relevo.pide.voz = 0x1F; // btl_char_coll_b.c:1191 (BtlHit_CheckRush no la tiene)
        }
        self.linea(&[b"se libra de la tecnica"]);
    }

    /// Los objetos y las habilidades de quien pelea vuelven a lo del principio (BtlChar_BindObject: al cargar otro modelo).
    pub fn quitar_puestas(&mut self, objetos: Objetos) {
        self.stats.cambiar(objetos);
        (self.puestas, self.drenaje, self.drenaje_99) = (Puestas::default(), 0.0, false);
    }

    /// BtlAct_Throw fase 0 (0xB7 / 0xB9; el lanzamiento en picado 0xBB no lo hace): a menos de 200 unidades del radio
    /// interior del escenario y con un lanzamiento hacia delante (launchA del registro a menos de 90°), el que lanza se
    /// gira del todo hacia el centro (BtlMove_TurnYaw 7; el 0xB9, de espaldas a él, 8), y con él la pareja, para no
    /// lanzar fuera (t34/04 y t31/04: Super Vegeta pasa de 171.7° a 160.7°).
    #[inline(never)]
    fn girar_hacia_dentro(&mut self, p: &Params) {
        let id = if self.gigante { 0x56 } else { 0x55 };
        let adelante = p.registro(id).is_none_or(|r| (r.lanz_a as i32).abs() < 90);
        let r2 = self.pos[0] * self.pos[0] + self.pos[2] * self.pos[2];
        let interior = crate::colision::limites().map(|(r, _)| r - 10.0).unwrap_or(RADIO_ESCENARIO);
        let borde = (interior - 20.0).max(0.0);
        if adelante && r2 > borde * borde {
            let s = if self.gigante { 1.0 } else { -1.0 };
            self.yaw = atan2(s * self.pos[0], s * self.pos[2]);
            self.rumbo = self.yaw;
            self.mdir = [sin(self.yaw), cos(self.yaw)];
        }
    }

    /// gBtlChars->frame (el del jugador es el global).
    pub fn cuadro(&self) -> u32 {
        self.cuadro
    }

    /// Para los guiones de prueba: el contador de cuadros con el que empieza la grabación.
    pub fn poner_cuadro(&mut self, c: u32) {
        self.cuadro = c;
    }

    /// Flag 0x4E: los 10 primeros cuadros de la postura 0x67 (BtlAct_Action67to69, actionFrame < 10) y toda la acción
    /// 0x41 (BtlAct_Action41).
    pub fn vaiven_4e(&self) -> bool {
        (self.accion == Accion::Postura67 && self.postura == 0x67 && self.acc_t < 10) || self.accion == Accion::Vaiven41
    }

    /// En el combo automático 0x45 (BtlOpp_GetSeenAction del rival).
    pub fn en_rush_auto(&self) -> bool {
        self.accion == Accion::RushAuto45
    }

    /// Entrada 46 en una reacción (`cpu::Cpu::paso_reaccion`): la acción 0x42 en la decisión siguiente.
    pub fn onda(&mut self) {
        self.forzado = Some(Pedido::Onda42);
    }

    /// BtlAct_CheckForced con un resultado de BtlHit_CheckDodge en este luchador como defensor (el flag 0x12C, y la
    /// acción en el paso siguiente): 0x74 / 0x75 / 0x76 -> 0x21 / 0x22 / 0x20; 0x7C -> el ataque de
    /// BtlAct_GetEvasionAttack (gasta 20000 de ki); 0x7D -> 0x41.
    pub fn esquivar(&mut self, r: Esquiva) {
        match r {
            Esquiva::Paso { id, sin_seguir } => {
                self.esquivo = true;
                self.forzado = Some(Pedido::EsquivaPaso((id - 0x20) as u8, sin_seguir));
            }
            Esquiva::Sola { id, sin_seguir, ataca } => {
                if let Some(Libra { ranura: Some(r), .. }) = self.puestas.librar(false) {
                    self.nombre = Some(r); // flags 0xDE / 0xDF
                }
                self.esquivo = !ataca;
                self.forzado = Some(if ataca { Pedido::EsquivaAtaque } else { Pedido::EsquivaPaso((id - 0x20) as u8, sin_seguir) });
            }
            Esquiva::Pagada => {
                self.esquivo = true;
                self.gastar_ki(20000.0, false);
                self.forzado = Some(Pedido::EsquivaPagada);
            }
            Esquiva::Vaiven => self.forzado = Some(Pedido::Vaiven41),
            Esquiva::ZCounter => self.forzado = Some(Pedido::ZCounter39),
            Esquiva::AgarreRoto => self.forzado = Some(Pedido::RupturaAgarre),
            Esquiva::AgarreFallido => return,
        }
        if matches!(r, Esquiva::Paso { .. } | Esquiva::Pagada) && self.stats.objetos.tiene(0x21) {
            self.blast = (self.blast + 100000).min(self.blast_max);
        }
        self.linea(&[b"esquiva"]);
    }

    /// El atacante cuyo golpe esquivó el defensor (held flag 0x5C); con el Sonic Sway, el flag 0x7E (-> 0x45) y
    /// BtlMember_SpendKi(2000) en el primer golpe de la animación.
    pub fn golpe_esquivado(&mut self, r: Esquiva, n_golpe: u8) {
        self.golpe_sin_efecto();
        if r == Esquiva::ZCounter {
            // BtlHit_ApplyGuard(8): flag 0x6F -> 0xCA (BtlAct_CheckForced) y el efecto 0x21
            self.repelido();
            return;
        }
        if matches!(r, Esquiva::AgarreRoto | Esquiva::AgarreFallido) {
            // BtlAct_GrabDash fase 2: con el flag 0x7A, anim 0x9D sin fundido; al acabar, 0xB
            if self.accion == Accion::Agarre && matches!(self.anim, 0x94 | 0x95 | 0x186 | 0x187) {
                self.fundido(0.0);
                self.anim(0x9D, false);
            }
            return;
        }
        if r == Esquiva::Vaiven {
            if n_golpe == 0 {
                self.gastar_ki(2000.0, false);
            }
            self.forzado = Some(Pedido::RushAuto45);
        }
    }

    /// La postura de la guardia por el stick (condiciones 36 y 37): 0xF1 por arriba, 0xF3 por abajo, 0xEF en medio.
    fn postura_de(sy: f32) -> usize {
        if sy < -0.5 { 0xF1 } else if sy > 0.5 { 0xF3 } else { 0xEF }
    }

    /// Flag 0x40 (BtlAct_RushHandler, btl_act_a.c:365): los golpes del combo, y 0x3B / 0x40 hasta el evento 2 (el final
    /// de su última ventana de golpe).
    pub fn flag_40(&self) -> bool {
        if self.accion != Accion::Rush {
            return false;
        }
        match self.anim {
            0x37..=0x3A | 0x3C..=0x3F => true,
            0x3B | 0x40 => match self.ventanas {
                Some((a, w, n)) if a == self.anim && n > 0 => self.f < w[n as usize - 1].1,
                _ => false,
            },
            _ => false,
        }
    }

    /// Empuje de un golpe parado con el flag 0x40 (BtlMove_SetImpulseYaw): si es mayor que el que lleva.
    pub fn empujar_combo(&mut self, v: [f32; 2]) {
        let i = self.impulso;
        if v[0] * v[0] + v[1] * v[1] > i[0] * i[0] + i[1] * i[1] {
            self.impulso = v;
        }
    }

    /// El rival paró el golpe de la acción en curso (BtlHit_ApplyGuard: held flag 0x5D).
    pub fn golpe_parado(&mut self) {
        self.golpe_sin_efecto();
        self.detenido = true;
        self.subida = false;
    }

    /// El golpe no hizo nada (la armadura del rival o su reacción 1): held flag 0x5C.
    pub fn golpe_sin_efecto(&mut self) {
        self.parado = true;
        self.acierto = false; // el flag 0x5B solo lo levanta BtlHit_ApplyHit
        // y el 0x8A solo lo baja él: tras una esquiva el combo sigue a su altura (t73/04)
        (self.subida, self.vy) = self.antes_del_golpe;
    }

    /// BtlHit_ResolveTrades: los dos se golpearon a la vez y el suyo se pierde; con la misma prioridad (`iguales`),
    /// held flag 0x5D en los dos.
    pub fn golpe_cruzado(&mut self, iguales: bool) {
        self.acierto = false;
        self.parado |= iguales;
        self.detenido |= iguales;
    }

    /// Flag 0x1A de la última actualización (lo ve el rival como el 0xAD).
    pub fn pasa_por_encima(&self) -> bool {
        self.por_encima
    }

    /// El rival paró el golpe y se le ve en 0xC9 (guardia rota): BtlAct_CancelOnOppC9 deja seguir con el combo.
    fn cancelar_en_c9(&mut self, ev: &Eventos, tras: f32) -> Option<Pedido> {
        if self.parado && !self.acierto && self.rival_id == 0xC9 {
            if self.cola.is_none() && ev.rush_toque {
                self.cola = Some(Pedido::Rush);
            }
            if self.progreso() > tras {
                return self.cola.take();
            }
        }
        None
    }

    /// Para las pruebas: postura en curso (0x67 / 0x68 / 0x69) mientras la acción es `Postura67`.
    #[cfg(test)]
    pub fn postura(&self) -> u16 {
        self.postura
    }

    /// Animaciones empezadas (flag 0x2B, `anim_n`): para copiar el reinicio de la animación al rival (cpu.rs).
    pub fn cuenta_anim(&self) -> u32 {
        self.anim_n
    }

    /// BtlAct_CheckForced con el flag 0x7F (su golpe dio la reacción 49): la acción 0xBE (BtlAct_DragDown fase 0: anim
    /// 0x197 sin fundido y el corte común 0x18 / 0x19 por el lado de la cámara; el port no lleva ese lado: 0x18).
    pub fn empezar_arrastre(&mut self) {
        self.cam.terminar_corte();
        self.accion = Accion::Arrastre;
        self.cola = None;
        self.toque = false;
        self.cont = 0;
        self.v = 0.0;
        self.vy = 0.0;
        self.fundido(0.0);
        self.reiniciar_anim(0x197);
        self.bucle = true;
        if let Some(c) = crate::camara_juego::corte_comun(self.cam.segun_lado(0x18, 0x19)) {
            self.cam.corte(c, 0.0, None);
        }
    }

    /// El lanzamiento en curso (0xB7 / 0xB9 / 0xBB: 0x96, 0x98, 0x99, 0x188, 0x18A), el que llena la cola de daño
    /// (BtlActThrow_SetupDamage) y la vacía al acabar (flag 0x8C). Some(con el golpe de más del picado).
    pub fn lanzando(&self) -> Option<bool> {
        (self.accion == Accion::Agarre && matches!(self.anim, 0x96 | 0x98 | 0x99 | 0x188 | 0x18A)).then_some(self.estampa)
    }

    /// Flag 0x8B: sostiene al agarrado (BtlAct_Throw en 0x96 / 0x188, BtlAct_SlamThrow en 0x96 / 0x99;
    /// BtlChars_UpdateHold). También en 0x94 / 0x95 / 0x186 / 0x187: el port ve al rival agarrado un paso antes de
    /// empezar el lanzamiento.
    pub fn sostiene(&self) -> bool {
        self.accion == Accion::Agarre && matches!(self.anim, 0x94..=0x96 | 0x99 | 0x186..=0x188)
    }

    /// El flag 0x8B del juego de verdad: ya lanza (0x96, 0x99 o 0x188).
    pub fn sujeta_ya(&self) -> bool {
        self.accion == Accion::Agarre && matches!(self.anim, 0x96 | 0x99 | 0x188)
    }

    /// Lanzamiento en picado 0xBB en curso: Some(sostiene) — su flag 0x8B, en 0x96 / 0x99 (BtlChars_UpdateHold pega al
    /// rival a sus manos) —; None fuera de 0xBB. Lo lee el bucle principal para el rival (`estampa_sigue` /
    /// `estampa_sostiene`).
    pub fn estampa(&self) -> Option<bool> {
        (self.accion == Accion::Agarre && self.estampa && matches!(self.anim, 0x96 | 0x99 | 0x98))
            .then_some(matches!(self.anim, 0x96 | 0x99))
    }

    /// Flag 0x52 de BtlAct_Action3C (el desvío): sus ki blasts le llegan devueltos.
    pub fn refleja(&self) -> bool {
        self.accion == Accion::Desviar3C
    }

    /// BtlMove_IsBlastIncoming (src/battle/btl_char_move.c) con los disparos de esta batalla contra `objetivo`: algún
    /// ki blast vivo (no los rayos de las técnicas, c = 0) de los tipos que pide (`normales`: 0 / 4 / 8; `cargados`:
    /// el resto) que va hacia él (producto con su paso >= 0) y llegaría en `limite` actualizaciones o menos a su
    /// velocidad (el port avanza `vel` por paso de 60 Hz: una actualización, dos pasos).
    /// `ajenos`: solo los que el rival le devolvió (contra sí mismo); si no, solo los suyos.
    pub fn blast_llega(&self, objetivo: [f32; 3], normales: bool, cargados: bool, limite: f32, ajenos: bool) -> bool {
        self.proyectiles.iter().flatten().any(|q| {
            if q.ranura != 0 || q.rayo || q.golpe || q.ajeno != ajenos {
                return false;
            }
            let normal = matches!(q.kb, 0 | 4 | 8);
            if (normal && !normales) || (!normal && !cargados) {
                return false;
            }
            let d = [objetivo[0] - q.cabeza[0], objetivo[1] - q.cabeza[1], objetivo[2] - q.cabeza[2]];
            if d[0] * q.dir[0] + d[1] * q.dir[1] + d[2] * q.dir[2] < 0.0 {
                return false;
            }
            let v = q.vel * 2.0;
            v >= 0.001 && (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).raiz() / v <= limite
        })
    }

    /// Golpe recibido (BtlHit_ApplyHit, btl_char_coll_b.c:689): el defensor vuelve a fijar al atacante (held flag 5,
    /// salvo con el flag 0x93), también con un agarre. `pierde`: el susto de la habilidad de id 1 (BtlHit_CheckGrab,
    /// btl_char_hit.c:408) se lo quita en cambio.
    pub fn objetivo_por_golpe(&mut self, pierde: bool) {
        self.fijado = !(pierde || self.cegado);
        self.perdido = !self.fijado;
    }

    /// BtlHit_CheckGrab (btl_char_hit.c:404): cegado lo que dura la habilidad del otro (BtlSkill_GetFrames).
    pub fn cegar(&mut self, actualizaciones: i32) {
        self.ciego = actualizaciones.max(0);
        (self.fijado, self.perdido) = (false, true);
    }

    /// BtlAct_UpdateTimers (btl_char_action.c:1030), al empezar cada actualización: la cuenta y el flag 0x93, con el que
    /// BtlChar_UpdateLockOn quita el objetivo aunque el rival esté cerca.
    pub fn paso_ceguera(&mut self) {
        self.cegado = self.ciego > 0;
        if self.cegado {
            self.ciego -= 1;
            (self.fijado, self.perdido) = (false, true);
        }
        let quiere = self.ciego * 2;
        self.velo += (quiere - self.velo).clamp(-15, 15);
    }

    /// BtlSkill_GetFrames de la última habilidad que ha usado.
    pub fn dura_habilidad(&self) -> i32 {
        (self.hab_def.tiempo * 30.0) as i32
    }

    /// Cuánto blanco hay en su pantalla, 0..1 (BtlCharApi_GetBlindRatio).
    pub fn deslumbrado(&self) -> f32 {
        (self.velo as f32 / 90.0).clamp(0.0, 1.0)
    }

    /// Modo agresivo: un golpe del oponente con IA hizo reaccionar al jugador (rival::Rival::recibir sobre una copia
    /// del jugador, main.rs). Como todo cambio de acción del juego (BtlAct_Update) termina el corte de cámara, y deja
    /// la cola, el contacto de los dashes de ataque (flag 0x4F), el trabajo de la acción y la velocidad.
    pub fn empezar_reaccion(&mut self) {
        self.cam.terminar_corte();
        // (dejar una acción de choque: su fase 3, clashCountB a 0 y las órdenes de la secuencia fuera)
        self.choque.cuenta = 0;
        self.choque.orden = 0;
        self.choque.c4 = false;
        self.choque.colocar = false;
        self.choque.golpe = false;
        self.choque.volar = false;
        self.salir_lucha();
        self.accion = Accion::Reaccion;
        self.cola = None;
        self.toque = false;
        self.toque_pausa = 0;
        self.toque_rafagas = 0;
        self.trabajo = 0;
        self.cont = 0;
        self.v = 0.0;
        self.vy = 0.0;
        self.cabeceo = 0.0;
        self.capa = None;
        self.mix = 0.0;
    }

    /// Lo que hizo la reacción (rival::Rival) en este paso: posición, rumbo y animación (`nueva`: la empezó otra vez,
    /// BtlAnim_Play, flag 0x2B). La cámara, después: `camara_tras_escenario`.
    /// `reac_id`: la acción del juego de esa reacción (`Rival::id_juego`), puesta antes por quien llama.
    pub fn colocar_reaccion(&mut self, pos: [f32; 3], yaw: f32, anim: usize, f: f32, bucle: bool, nueva: bool) {
        if nueva || anim != self.anim {
            self.anim_n = self.anim_n.wrapping_add(1);
        }
        self.pos = pos;
        self.yaw = yaw;
        self.rumbo = yaw;
        self.anim = anim;
        self.f = f;
        self.bucle = bucle;
        // el flag 0xB dura una actualización: el que recibe un golpe se ve
        self.oculto = false;
        self.cam_despues = true;
    }

    /// La cámara de un paso (`paso`, `colocar_reaccion`), con el luchador ya separado del rival, chocado con el escenario y apoyado en
    /// el suelo: el orden del juego (btl_char_mgr.c: BtlMove_PushOut, StgCol_UpdateFighter, StgGround_UpdateFighter y, al final,
    /// BtlChar_UpdateCamera). Antes se calculaba al moverlo la reacción, con la gravedad del paso sin parar por el suelo: la
    /// cámara leía la altura del suelo en un paso y 0.023 m menos en el siguiente, y temblaba a 30 Hz.
    pub fn camara_tras_escenario(&mut self) {
        if core::mem::take(&mut self.cam_despues) {
            self.actualizar_camara();
        }
    }

    /// Flag 0x26: el desvanecimiento de la habilidad de teletransporte (BtlAct_SkillTeleport, btl_act_h_b.c:2099), que le quita al
    /// rival el objetivo fijado (su flag 0xB2). Los demás desvanecimientos (flag 0xB) no: antes contaban todos, y el que esquivaba
    /// con un paso 0x24 dejaba al otro sin fijar hasta que volvían a estar cerca (cam65 t16/05, t17/07).
    pub fn se_pierde_de_vista(&self) -> bool {
        self.accion == Accion::Habilidad && matches!(self.id, 0xFF | 0x100) && self.hab_t >= 4
    }

    /// La cámara del oponente que lleva otra persona mientras reacciona: su batalla no da pasos y no sabe dónde está. Lo demás se
    /// queda como estaba (lo que haga al recuperar el control no puede depender de esto).
    #[inline(never)]
    pub fn camara_en_reaccion(&mut self, pos: [f32; 3], yaw: f32, opp: [f32; 3]) {
        // viendo una repetición, la pelea no se puede enterar de desde dónde se mira
        let cuentas = (self.cam_anim, self.sostener_cam);
        let antes = (self.pos, self.yaw, self.rumbo, self.opp, self.accion);
        (self.pos, self.yaw, self.rumbo, self.opp, self.accion) = (pos, yaw, yaw, opp, Accion::Reaccion);
        self.solo_vista = !self.humano;
        self.actualizar_camara();
        self.solo_vista = false;
        (self.pos, self.yaw, self.rumbo, self.opp, self.accion) = antes;
        if !self.humano {
            (self.cam_anim, self.sostener_cam) = cuentas;
        }
    }

    /// Lo que tiene que ser igual en las dos consolas (red/red.rs).
    pub fn suma(&self, s: crate::red::protocolo::Suma) -> crate::red::protocolo::Suma {
        let s = self.pos.iter().fold(s, |s, &x| s.real(x));
        s.real(self.yaw).real(self.cam.yaw()).real(self.ki).mas(self.anim as u32).real(self.f).mas(self.blast as u32).mas(self.azar)
    }

    /// La pose en la que quedó la reacción que cortó una esquiva: sigue en ella hasta que entra la acción forzada
    /// (con la parada del Z Counter, tres actualizaciones quieto).
    pub fn conservar_pose(&mut self, anim: usize, f: f32, largo: f32) {
        self.anim(anim, false);
        self.f = f;
        self.f_ant = f;
        self.largo = largo;
    }

    /// Neutral en `pos` mirando a `yaw`: fin de la reacción del jugador o el oponente con IA que retoma el control
    /// tras la suya. En el aire, en vuelo (neutral 0x26, como BtlAct_NeutralHandler a más de 50 km/h del suelo). Con
    /// `guardia` (la reacción acabó en la guardia quieta 0xEF tras su retroceso, BtlAct_GuardHandler), en guardia.
    pub fn retomar(&mut self, pos: [f32; 3], yaw: f32, guardia: bool) {
        self.empezar_reaccion();
        self.pos = pos;
        self.pos_ini = pos;
        self.recorte = [0.0; 2];
        // `separar` de este mismo paso parte de aquí, no de donde empezó la reacción (t14/07: un salto de 9 unidades)
        self.libre = pos;
        self.hecho = [0.0; 2];
        self.yaw = yaw;
        self.rumbo = yaw;
        self.vuelo = self.altura_sobre_suelo() >= kmh(50.0);
        self.sin_suelo = 0; // (contaba también en la reacción: t14/07)
        if guardia {
            self.accion = Accion::Guardia;
            self.anim(if matches!(self.anim, 0xF1 | 0xF3) { self.anim } else { 0xEF }, true);
        } else {
            self.accion = Accion::Neutral;
            self.anim(if self.vuelo { 0x26 } else { 0 }, true);
        }
        self.raiz_prev = None;
    }

    /// Tras `retomar`: la acción que pide la recuperación al acabar (BtlAct_RecoverHandler y BtlAct_BlowRecoverHandler). El dash 0x19
    /// sale sin arranque (motion 0x19: las anteriores 0x28, 0x2A y 0xD7, btl_act_d.c:1425).
    pub fn seguir(&mut self, id: u8) {
        self.forzado = match id {
            0x19 => {
                self.sin_arranque = true;
                Some(Pedido::DashDragon(true))
            }
            0xF => Some(Pedido::Dash),
            _ => return,
        };
    }

    pub fn repelido(&mut self) {
        if matches!(self.accion, Accion::Transformacion | Accion::Relevo) {
            return;
        }
        self.cam.terminar_corte();
        self.accion = Accion::Repelido;
        self.fundido(0.0);
        self.anim(0xDF, false);
        self.v = 0.0;
        self.vy = 0.0;
        self.cola = None;
    }

    /// Flags 0x47 / 0x48 de la actualización en curso (lo que mira BtlHit_CheckClash, src/battle/btl_char_hit.c:824):
    /// 0x47 lo levantan los dashes que se lanzan contra el rival: el dash dirigido 0x19 (BtlAct_HomingDashHandler,
    /// btl_act_d.c:1466 / 1480: pasado el 50 % de 0x18 / 0x2D y en el bucle 0x19), el dash circular 0x33 moviéndose en
    /// 0x19 (BtlAct_CircleDashHandler, btl_act_e.c:1096), el Z-Burst Dash 0x35 moviéndose en 0xC / 0xD
    /// (BtlAct_VanishDashHandler, btl_act_e.c:1299), el Dragon Smash 0x53..0x57 en su acercamiento y su carga
    /// (BtlAct_DashSmashHandler, btl_act_a.c:1035 / 1058) y el dash de una técnica de rush en +2 / +3
    /// (BtlAct_SuperRushDashHandler, btl_act_f.c:1843 / 1857; no el tipo 10, BtlAct_SuperRushStrikeHandler). Las
    /// acciones 5 / 6 (BtlAct_Action05, btl_char_action.c:1493 / 1496: 0x47 / 0x48) solo las pide el guion de la historia
    /// (`embestir`): el choque C (mezcla 0x47 / 0x48) no se alcanza jugando.
    /// Devuelve 0x47, 0x48 o 0.
    pub fn marca_choque(&self, p: &Params) -> u8 {
        if let Some(m) = self.embiste.filter(|_| self.accion == Accion::DashDragon && self.anim != 0x1A) {
            return if m { 0x48 } else { 0x47 };
        }
        let sube = match self.accion {
            Accion::DashDragon if self.id == 0x19 => {
                self.anim == 0x19 || (matches!(self.anim, 0x18 | 0x2D) && self.progreso() > 0.5)
            }
            Accion::DashCircular => self.anim == 0x19,
            Accion::DashZ => matches!(self.anim, 0xC | 0xD) && self.trabajo > 2,
            Accion::DashSmash => {
                matches!(self.anim, 0x5C | 0x5D | 0x5F | 0x60 | 0x62 | 0x63 | 0x65 | 0x66 | 0x68 | 0x69)
            }
            Accion::Tecnica if self.fase == Fase::RushIda => {
                let t = &p.tec[self.tec_ranura.clamp(2, 4) - 2];
                let base = 0x105 + (self.tec_ranura.clamp(2, 4) - 2) * 0x22;
                t.es_rush() && t.tipo != 10 && (self.anim == base + 2 || self.anim == base + 3)
            }
            _ => false,
        };
        if sube { 0x47 } else { 0 }
    }

    /// BtlMove_IsBlockedByOpponent para BtlHit_CheckClash: el empuje de este paso lo movió contra el rival.
    pub fn topa_rival(&self) -> bool {
        self.bloqueado_empuje()
    }

    /// BtlAct_CheckForced con el flag 0x61 (`mixto` false: acción 0xFA) o 0x62 (true: 0xFB) de BtlHit_CheckClash
    /// (btl_char_action.c:752): la acción entra en el paso siguiente, tras la fase de decisión.
    /// Va tras el rival después de un golpe (+0xD68).
    pub fn persigue(&self) -> bool {
        self.id == 0x19 && self.cadena_hd > 0
    }

    /// BtlCtrl_UseTechnique (flag 0x11F): la técnica de la ranura `r` (2..4) en la actualización siguiente, sin pasar por el mando.
    pub fn forzar_tecnica(&mut self, r: usize) {
        self.fijado = true;
        self.enfriamiento = 0.0;
        self.forzado = Some(Pedido::Tecnica(r.clamp(2, 4)));
    }

    pub fn embestir(&mut self, mixto: bool) {
        self.embiste = Some(mixto);
        self.fijado = true;
        self.forzado = Some(Pedido::DashDragon(true));
    }

    /// BtlAct_CheckForced con el flag 0x61 (`mixto` false: acción 0xFA) o 0x62.
    pub fn forzar_choque(&mut self, mixto: bool) {
        self.forzado = Some(Pedido::Choque(if mixto { 0xFB } else { 0xFA }));
    }

    /// Held flag 0xAA (EftDet_ClashPass: su rayo toca de frente al del rival) con BtlAct_CheckForced: la acción
    /// 0x12E + ranura en el paso siguiente. Su rayo ya no golpea a nadie (EFT_TASK_STRUGGLE, EftHit_CanHit).
    pub fn forzar_lucha(&mut self) {
        self.choque.lucha = true;
        self.forzado = Some(Pedido::Choque(0x12E + self.tec_ranura.clamp(2, 4) as u16));
    }

    /// Fase 3 de 0x130..0x132 (y todo lo que la corta): clashPower a 0 y sin rayo.
    fn salir_lucha(&mut self) {
        self.choque.poder = 0;
        if self.choque.lucha {
            self.choque.lucha = false;
            for q in self.proyectiles.iter_mut() {
                if q.is_some_and(|q| q.ranura >= 2) {
                    *q = None;
                }
            }
        }
    }

    /// Ganó el choque de rayos con una técnica que agarra (BtlColl_StartThrow: flag 0x72, y held flag 0xA0): su
    /// siguiente actualización es la secuencia (0x12B + ranura).
    pub fn agarrar_lucha(&mut self) {
        self.agarre_tec = Some(self.tec_ranura as u8);
        self.choque.a0 = true;
    }

    /// Los dos luchadores actualizan en el mismo cuadro del juego: pone la fase de 30 Hz de este (`tick`) igual a la
    /// del otro luchador (`choque::Choque::probar`: que la pareja entre y salga de las acciones de choque a la vez).
    pub fn igualar_tick(&mut self, tick: bool) {
        self.tick = tick;
    }

    /// BtlChar_PlaceOnPath (btl_char_ctl_d.c:228) con la colocación que calcula `choque::Choque`: posición y rumbo
    /// (BtlChar_Place), parado.
    pub fn colocar_choque(&mut self, pos: [f32; 3], yaw: f32) {
        self.pos = pos;
        self.pos_ini = pos;
        self.recorte = [0.0; 2];
        self.yaw = yaw;
        self.rumbo = yaw;
        self.v = 0.0;
        self.vy = 0.0;
        self.raiz_prev = None;
    }

    /// Guion de prueba: en reposo con o sin el held flag 0xE, como el savestate de la PS2 (sin él, en el aire cae).
    pub fn poner_vuelo(&mut self, v: bool) {
        self.vuelo = v;
        self.anim(if v { 0x26 } else { 0 }, true);
    }

    /// Id de la acción de choque en curso (0xFA / 0xFB / 0xFC, 0x130..0x132 y 0x104) o 0 (BtlAct_GetCurrent para
    /// BtlClash_*).
    pub fn accion_choque(&self) -> u16 {
        match self.accion {
            Accion::Tecnica if self.fase == Fase::Choque => 0x12E + self.tec_ranura as u16,
            Accion::ChoquePierde => 0x104,
            Accion::ChoqueGolpes => 0xFA,
            Accion::ChoqueDesv => 0xFB,
            Accion::ChoqueIntercambio => 0xFC,
            _ => 0,
        }
    }

    /// Espera (actualizaciones) y duración de la animación del golpe del intercambio 0xFC según c->level
    /// (BtlAct_ClashExchangeHandler fase 1).
    fn tiempos_intercambio(&self) -> (i32, f32) {
        match self.choque.nivel {
            0 => (18, 0.5),
            2 => (12, 0.3),
            _ => (15, 0.4),
        }
    }

    /// Rumbo de desplazamiento (pose->yaw): el que usan las pruebas de "por la espalda" del juego.
    pub fn rumbo_mov(&self) -> f32 {
        self.rumbo
    }

    /// Flag 0x96 de sus propias acciones (boca de dolor, animacion/cara.rs): con poca vida (`Params::poca_vida`) en
    /// neutral, andar, dash, salto, subir, bajar y los pasos (btl_act_d.c:418..1167, btl_act_e.c:375 y 436), y el
    /// perdedor de un choque (0x176, btl_act_e.c:1434 y 1614).
    pub fn flag_dolor(&self, baja: bool) -> bool {
        use Accion as A;
        self.cegado || match self.accion {
            A::ChoqueGolpes | A::ChoqueIntercambio => self.anim == 0x176,
            A::Neutral | A::Andar | A::AndarCerca | A::Dash | A::Salto | A::Subir | A::Bajar | A::Paso
                | A::PasoAdelante => baja,
            _ => false,
        }
    }

    /// Flag 0x137 (ojos cerrados): en neutral con poca vida si el personaje tiene el bit 0x10000 de sus flags
    /// (BtlAct_NeutralHandler) y en la postura de la habilidad 1 (BtlAct_SkillBasic, btl_act_h_b.c:2019).
    pub fn flag_ojos(&self, baja: bool, p: &Params) -> bool {
        self.cegado || match self.accion {
            Accion::Neutral => baja && p.flags & 0x10000 != 0,
            Accion::Habilidad => {
                let h = &p.hab[self.hab_ranura.min(1)];
                h.id == 1 && h.secuencia == 0
            }
            _ => false,
        }
    }

    /// Flag 0x13B: los impactos de sus animaciones no hacen quejarse ni ponen la boca de dolor al otro. Secuencia de una
    /// técnica con el bit 0x20000000, el primer paso de la 0x2E4 (btl_act_f.c:2349) y el choque de golpes
    /// (btl_act_e.c:1449); el del lanzamiento (flag de ataque 0x400) es `Rival::silencio`.
    pub fn flag_13b(&self, p: &Params) -> bool {
        if self.accion == Accion::ChoqueGolpes {
            return true;
        }
        let r = self.tec_ranura;
        self.en_secuencia() && (2..5).contains(&r) && {
            let t = &p.tec[r - 2];
            t.flags & 0x20000000 != 0 || t.id == 0x2E4 && self.anim == 0x105 + (r - 2) * 0x22 + 0x17
        }
    }

    /// La técnica atrapó al rival (BtlColl_StartRushCatch: flag 0x73): su siguiente actualización es la 0x12A..0x12C.
    /// Devuelve el daño de la cola (BtlSuper_SetupRushDamage: el total, salvo con el bit 0x1000000).
    pub fn empezar_cierre(&mut self, t: &Tec) -> i32 {
        self.cierre_tec = true;
        if t.flags & 0x100_0000 != 0 { 0 } else { self.dano_tecnica(t, self.tec_ranura, false, true) }
    }

    /// En la animación de cierre 0x12A..0x12C: intocable (flags 0x42 a 0x46) y sus eventos reparten la cola de daño.
    pub fn en_cierre(&self) -> bool {
        self.accion == Accion::Tecnica && self.fase == Fase::Cierre
    }

    /// En la secuencia de un rush (la posición sigue a la raíz de la animación).
    pub fn en_secuencia(&self) -> bool {
        self.accion == Accion::Tecnica && self.fase == Fase::Secuencia
    }

    /// BtlAct_IsTechniqueId: 0x105..0x132, las técnicas de las ranuras 2..4 y el choque de rayos.
    pub fn en_tecnica(&self) -> bool {
        self.accion == Accion::Tecnica || (0x105..=0x132).contains(&self.accion_choque())
    }

    /// Bit de efecto 0x12 (BtlFx_UpdateStageFxRequest, battle/btl_char_fx_c.c): oscurece el escenario
    /// (graficos/tinte.rs).
    /// Los manejadores de técnica de btl_act_f.c (rayo, rayo largo, carga, repetición, rush...) levantan el bit 0x10 en
    /// cada actualización y pasa a 0x12 si la técnica no tiene el bit 31 de flagsA. La secuencia de un rush
    /// (BtlAct_SuperRushSequenceHandler) levanta 0x11 y pasa a 0x12 desde una animación con el atributo 0x200
    /// (flag 0x12E mantenido); el port lo mira por animación y no comprueba el nivel (`level < unk223`).
    pub fn oscurece_escena(&self) -> bool {
        // 0xEC pide el bit 0x10 en cada actualización y no es una técnica: BtlFx_UpdateStageFxRequest pone 0x12 y
        // BtlFx_UpdateStageFx enciende el tinte 0 (battle/btl_char_fx_c.c). 0xED no lo pide
        if self.accion == Accion::Transformacion {
            return self.cambio_oscurece();
        }
        if self.accion != Accion::Tecnica {
            return false;
        }
        if self.fase == Fase::Secuencia {
            return crate::anim::flags_anim(self.anim) & 0x200 != 0;
        }
        (self.flags_a(self.tec_ranura) as i32) >= 0
    }

    fn hay_rayo(&self) -> bool {
        self.proyectiles.iter().any(|p| p.map(|p| p.rayo).unwrap_or(false))
    }

    /// BtlSuper_Begin: flags 0x9B..0xA0 borrados.
    fn cerrar_aviso(&mut self) {
        (self.tec_clase, self.tec_9d, self.acepta_aviso) = (false, false, false);
        (self.tec_rush_ant, self.tec_rush_p, self.tec_blast_p) = (true, false, false);
    }

    /// Lo que pide el aviso de la técnica en curso (los flags 0xA2 / 0xA3 y la fila de gBtlChars->promptRows).
    fn pide_tecnica(&self, t: &Tec) -> AvisoTec {
        match t.tipo {
            2 if self.fase != Fase::Pose => AvisoTec::Soltar,
            3 => AvisoTec::Blast,
            _ => AvisoTec::Direccion(AVISOS_TEC.get(t.aviso as usize).copied().unwrap_or(0)),
        }
    }

    /// El aviso abierto: BtlCharApi_GetPromptButtons (lo lee la IA, también ya respondido).
    pub fn aviso_abierto(&self, p: &Params) -> Option<AvisoTec> {
        (self.accion == Accion::Tecnica && self.tec_clase).then(|| self.pide_tecnica(&p.tec[self.tec_ranura - 2]))
    }

    /// BtlCtrl_GetSwitchPrompt: el que enseña el HUD (con el flag 0x9D, ninguno).
    pub fn aviso_tecnica(&self, p: &Params) -> Option<AvisoTec> {
        self.aviso_abierto(p).filter(|_| !self.tec_9d)
    }

    /// El aviso de botones de una técnica («BOOST!»), en cada manejador de btl_act_f.c: la orden 0x6F (la forma
    /// BtlInput_TestSwitch: la dirección de la fila con RUSH, o BLAST en las de disparos repetidos) con el aviso abierto
    /// en la actualización anterior levanta los flags 0x9C (+1/10 de daño y los sonidos 0x14, 0x15 y 0x1C), 0x9D y
    /// 0x9E; y BtlSuper_SetClass lo abre para la siguiente. Las cargables lo miran al soltar △ (fase de carga).
    fn paso_aviso(&mut self, e: &Entrada, t: &Tec, base: usize) {
        self.tec_rush_p |= e.rush && !self.tec_rush_ant;
        self.tec_rush_ant = e.rush;
        self.tec_blast_p |= e.blast_p;
        if !self.tick {
            return;
        }
        let abierto = core::mem::replace(&mut self.tec_clase, false);
        let (rush_p, blast_p) = (core::mem::take(&mut self.tec_rush_p), core::mem::take(&mut self.tec_blast_p));
        if self.tec_rapida {
            return; // BtlAct_SuperQuickBeamHandler y los suyos: sin aviso
        }
        let inicio = matches!(self.fase, Fase::Pose | Fase::Inicio) || self.fase == Fase::Carga && self.tec_etapa == 0;
        let pide = self.pide_tecnica(t);
        if abierto && (t.tipo != 3 || inicio) {
            let u = self.umbral_dir();
            let vale = match pide {
                AvisoTec::Soltar => false,
                AvisoTec::Blast => blast_p,
                AvisoTec::Direccion(d) => rush_p && match d {
                    0 => e.sy < -u && abs(e.sy) >= abs(e.sx),
                    1 => e.sy > u && abs(e.sy) >= abs(e.sx),
                    2 => e.sx < -u && abs(e.sx) > abs(e.sy),
                    _ => e.sx > u && abs(e.sx) > abs(e.sy),
                },
            };
            if vale && !self.tec_9d {
                self.acepta_aviso = true;
                (self.tec_9c, self.tec_9d) = (true, true);
                self.linea(&[b"tecnica: aviso respondido (0x9C)"]);
            }
        }
        self.tec_clase = inicio
            || match t.tipo {
                0 | 7 | 1 => self.fase == Fase::Disparo,
                3 => matches!(self.fase, Fase::Disparo | Fase::Rayo) && self.tec_sub & 0xFF < t.disparos
                    && self.salud_ratio > 0.0,
                2 | 9 => false,
                _ => self.fase == Fase::RushPrep || self.fase == Fase::RushIda && self.anim == base + 2,
            };
    }

    /// Condiciones de BtlAct_CanUseTechnique / CheckTechniqueInput y entrada en la acción (BtlSuper_Begin: paga el
    /// ki, gira hacia el rival al instante, corte de cámara).
    /// Forma rápida de la técnica de la ranura `r` (BtlAct_SuperQuickBeamHandler 0x115..0x117 /
    /// SuperQuickLongBeamHandler 0x118..0x11A, fase 0): la pone en cola BtlAct_QueueComboFinish, sin las comprobaciones
    /// ni el coste de BtlAct_CheckTechniqueInput; BtlSuper_Begin (carga a 0, flags 0x9B..0xA0 borrados), sin el corte
    /// de cámara de la técnica (BtlSuper_RequestCut no está en estos manejadores) y con el flag 0xA4 (`tec_rapida`).
    fn empezar_tecnica_rapida(&mut self, r: usize) -> Evento {
        self.tec_ranura = r;
        self.tec_t = 0.0;
        self.tec_disparado = false;
        self.efe.a7 = false;
        self.efe.a8 = false;
        self.efe.a9 = false;
        self.efe.espera = [0; 3];
        self.efe.rayo = None;
        (self.efe.boca, self.efe.fin) = (None, false);
        self.efe.resultado = None;
        self.tec_carga = 0.0;
        self.tec_carga_t = 0;
        self.tec_suelta = false;
        self.tec_9c = false;
        self.cerrar_aviso();
        (self.tec_etapa, self.tec_sub) = (0, 0);
        self.tec_rapida = true;
        // BtlSuper_SetClassFlag(chr, slot, 0): la Ultimate, no
        if r != 4 {
            self.nombre = Some(r as u8);
        }
        self.fx_hab = false;
        self.fase = Fase::Inicio;
        self.poner(Accion::Tecnica, 0x105 + (r - 2) * 0x22, false);
        Evento::Tecnica(r as u8)
    }

    /// BtlAct_QueueComboFinish (src/battle/btl_act_j.c): solo en Max Power (flag 6) y con △ pulsado (condición 80),
    /// una técnica como remate. La columna de +0x8F sale del último ataque (`atk_id`): 0xA6 -> 3, 0xA7 / 0xA8 -> 6,
    /// 0xA9 -> 5, 0xAA -> 4, 0xAB -> 7, 0xAC -> 8, 0xAD -> 2, 0x5A..0x5D -> 0, el resto 1; su valor: 0 la ranura 2,
    /// 1 la 3, 2 la 0x115 (ranura 2); 3..5 las mismas con 0x2B y 0x2E delante: desaparece y sale en el camino del
    /// rival. Las de tipo 8 van con la 0x127 / 0x128. Sin portar: la forma rápida de los rush con secuencia, que el
    /// juego hace con la acción de los rayos (personajes 55, 56, 57 y 110).
    fn remate_tecnica(&mut self, e: &Entrada, p: &Params) -> Option<Pedido> {
        if !self.potenciado || !e.blast_p {
            return None;
        }
        let col = match self.atk_id {
            0xA6 => 3,
            0xA7 | 0xA8 => 6,
            0xA9 => 5,
            0xAA => 4,
            0xAB => 7,
            0xAC => 8,
            0xAD => 2,
            0x5A..=0x5D => 0,
            _ => 1,
        };
        let valor = p.remate_tec[col];
        let r = match valor {
            0 | 2 | 3 | 5 => 2,
            1 | 4 => 3,
            _ => return None,
        };
        let t = &p.tec[r - 2];
        if !(t.dispara() || t.tipo == 8 && !matches!(valor, 2 | 5)) || (t.ki <= 0.0 && t.dano <= 0) {
            return None;
        }
        if valor < 3 {
            return Some(Pedido::TecnicaRapida(r));
        }
        // BtlAct_ResetAttack: sin partes y con el plazo a 15
        self.atk_sig = AtaquePrep { plazo_t: 15.0, ..Default::default() };
        Some(Pedido::Previa(0x2B, 0x2E, COLA_TECNICA + r as u16))
    }

    /// Corte de cámara (tabla 0 del personaje) que pide la técnica de la ranura `r` al empezar. Las cargables (tipo 2,
    /// acciones 0x10F..0x111) no piden ninguno: BtlAct_SuperChargeHandler (src/battle/btl_act_f.c:1067), a diferencia
    /// de SuperBeam / WarpBeam / LongBeam / Repeat / los rush, no llama a BtlSuper_RequestCut, y la cámara se queda
    /// donde estaba. La Ultimate empieza por la pose (BtlAct_UltimateStartHandler: ChrCam_RequestCut(0, 3)).
    pub(crate) fn corte_tecnica(r: usize, p: &Params) -> Option<usize> {
        if r == 4 {
            return Some(3);
        }
        if !(2..=3).contains(&r) || p.tec[r - 2].tipo == 2 {
            return None;
        }
        Some(r - 2)
    }

    /// BtlAct_CanUseTechnique.
    fn puede_tecnica(&self, r: usize, p: &Params) -> Option<Evento> {
        let t = &p.tec[r - 2];
        let no = |m| Some(Evento::TecnicaNo(r as u8, m));
        if self.enfriamiento > 0.0 {
            return no("enfriamiento");
        }
        if !self.fijado {
            return no("sin objetivo fijado (R)");
        }
        if t.ki <= 0.0 && t.dano <= 0 {
            return no("sin datos");
        }
        if r == 4 && !self.potenciado {
            return no("la Ultimate necesita Max Power"); // BtlAct_CanUseTechnique: flag 6
        }
        if self.ki < t.ki {
            return no("falta ki");
        }
        None
    }

    fn empezar_tecnica(&mut self, r: usize, p: &Params, yaw_rival: f32) -> Evento {
        if let Some(no) = self.puede_tecnica(r, p) {
            return no;
        }
        let t = &p.tec[r - 2];
        // rush con secuencia: paga la mitad al empezar y la otra mitad al empezar la secuencia
        // (BtlAct_SuperRushDashHandler: BtlMember_SpendKi(coste / 2) en la entrada y en la secuencia)
        self.gastar_ki(if t.es_rush() { (t.ki as i32 / 2) as f32 } else { t.ki }, true);
        self.yaw = yaw_rival;
        self.rumbo = yaw_rival;
        self.tec_ranura = r;
        self.tec_t = 0.0;
        self.tec_disparado = false;
        // EftShot_Start (quien lleva las ranuras lo hace con Evento::Tecnica): flags del luchador limpias
        self.efe.a7 = false;
        self.efe.a8 = false;
        self.efe.a9 = false;
        self.efe.espera = [0; 3];
        self.efe.rayo = None;
        (self.efe.boca, self.efe.fin) = (None, false);
        self.efe.resultado = None;
        // BtlSuper_Begin (en la acción de la técnica, o forzado en la 0x105 de la Ultimate): carga a 0 y flags
        // 0x9B..0xA0 borrados
        self.tec_carga = 0.0;
        self.tec_carga_t = 0;
        self.tec_suelta = false;
        self.tec_9c = false;
        self.cerrar_aviso();
        // y las velocidades a 0; en el aire, volando (flag 0xE)
        self.v = 0.0;
        self.vy = 0.0;
        self.vuelo |= !self.cuerpo.en_suelo;
        (self.tec_etapa, self.tec_sub) = (0, 0);
        self.tec_rapida = false;
        self.salir_lucha();
        self.choque.a0 = false;
        self.fx_hab = false;
        self.nombre = Some(r as u8); // BtlSuper_SetClassFlag
        // Ultimate: antes la acción 0x105 (anim 0x16B), con el modo potenciado (comprobado arriba).
        if r == 4 {
            self.fase = Fase::Pose;
            self.poner(Accion::Tecnica, 0x16B, false);
        } else {
            self.vuelo |= t.vuela();
            self.fase = Fase::Inicio;
            self.poner(Accion::Tecnica, 0x105 + (r - 2) * 0x22, false);
        }
        Evento::Tecnica(r as u8)
    }

    /// BtlAct_CanUseSkill (btl_act_j.c:621): objetivo fijado si la habilidad tiene el atributo 1, las barras de Blast del coste
    /// (BtlMember_HasBlast(BtlSkill_GetBlastCost)) y sitio para otra esquiva (`Puestas::puede`). El bloqueo por habilidad (atributo 0x10)
    /// no lo lleva ningún personaje.
    fn puede_habilidad(&self, r: usize, p: &Params) -> Result<(), &'static str> {
        if !p.con_hab {
            return Err("sin datos (vuelve a extraer: c<pers>_param.bin antiguo)");
        }
        if p.hab[r].flags & 1 != 0 && !self.fijado {
            return Err("sin objetivo fijado (R)");
        }
        if self.blast < coste_habilidad(&p.hab[r]) {
            return Err("sin barras de Blast");
        }
        if !self.puestas.puede(p.hab[r].id, p.hab[r].flags) {
            return Err("ya puesta");
        }
        Ok(())
    }

    /// BtlSkill_Apply, lo que el test tiene: el cambio de ki (> 0 suma, < 0 gasta), la habilidad 0x18 (ki lleno y el
    /// flag 0x98: gasta kiMax / duración por actualización) y el atributo 0x200 (ki lleno, +30000 de Max Power, flag 6
    /// del modo potenciado y 0xBB); la vida que da (`cura`) o quita, los niveles (`stats`) y lo que deja puesto (`puestas`); al final
    /// gasta las barras de Blast del coste.
    fn aplicar_habilidad(&mut self, h: &Hab, p: &Params) {
        let mut ki = h.ki;
        if h.id == 0x18 {
            // BtlChar_SetHeldFlag(0x98), BtlChar_SetFlag(0x99), ki = kiMax, skillKiRate = ki / time (time = s × 30)
            ki = KI_MAX as i32;
            let act = (h.tiempo * 30.0) as i32;
            if act > 0 {
                self.drenaje = (KI_MAX as i32 / act) as f32;
                self.drenaje_99 = true;
            }
        }
        if h.flags & 0x200 != 0 {
            // ki = kiMax; BtlMember_AddMaxPower(30000); flag 6 (modo potenciado) y 0xBB
            ki = KI_MAX as i32;
            self.max_power = (self.max_power + 30000).min(30000);
            self.potenciado = true;
            self.mp_quieta = true;
        }
        if ki > 0 {
            self.ki = (self.ki + ki as f32).min(KI_MAX);
        } else if ki < 0 {
            self.gastar_ki(-ki as f32, true); // 0x2007BC: forzado, también en Max Power
        }
        // atributo 0x800000: BtlStat_SetPenalty(chr, 2, ranura, −10); niveles según BtlSkill_GetStatKind
        if h.flags & 0x800000 != 0 {
            self.stats.penalizar(2, h.ranura as usize, -10);
        }
        self.stats.aplicar(h.ranura as usize, h.tipo_stat, h.niveles, h.flags & 0x100 != 0, (h.tiempo * 30.0) as i32);
        // BtlMember_AddHealth, o BtlMember_Damage(0x41B: exacto y sin matar); el id 0x17 cuesta 3000
        let vida = if h.id == 0x17 { -3000 } else { p.vida_max * h.vida / 100 };
        if vida > 0 { self.cura += vida } else { self.dano_propio += -vida }
        self.puestas.aplicar(&puestas::Def { id: h.id, flags: h.flags, clase: h.tipo_stat, tiempo: (h.tiempo * 30.0) as i32,
            suelo: h.suelo, ki_carga: h.ki_carga, ranura: h.ranura });
        // BtlMember_SubBlast(chr, BtlSkill_GetBlastCost(chr, slot)) al final de BtlSkill_Apply
        self.blast = (self.blast - coste_habilidad(h)).max(0);
    }

    /// BtlSuper_GetDamage (btl_tech_b.c) de la ranura `r` (2..4) para un golpe (`total` = false: el total entre
    /// BtlSuper_GetHitCount) o para todos (true), en este orden: daño (o daño a la guardia) base, redondeo hacia
    /// arriba a
    /// 10; en Max Power (flag 6) y fuera de la Ultimate (ranura 4), +1/5; con el flag 0x9C (cargable soltada con la
    /// carga llena), +1/10; con el flag 0x8000 de la técnica (+0x0C) y el flag 0x98 (habilidad 0x18), +3/10; cada paso
    /// redondeado a 10; y la carga (techCharge × (+0x1D8 − 1), truncado).
    /// La base va por la curva de su estadística (BtlStat_GetBlast2DamageScale / GetUltimateDamageScale).
    /// La 0x2D5, por la maldad del rival. No portados: los casos de los ids 0x268 / 0x2CD (contadores de habilidades). El juego lo calcula al alcanzar; el port, al disparar (el modo
    /// potenciado sigue durante el disparo porque la técnica levanta 0xBB).
    pub fn dano_tecnica(&self, t: &Tec, r: usize, guardia: bool, total: bool) -> i32 {
        let sube = |d: i32| if d % 10 != 0 { d - d.rem_euclid(10) + 10 } else { d };
        let mut d = if guardia { t.dano_guardia } else { t.dano };
        // BtlSuper_GetBaseDamage / GetBaseGuardDamage: la curva 9 (Blast 2) o la 10 (Ultimate)
        let e = self.stats.escalas(self.potenciado);
        d = (d as f32 * if r == 4 { e.ultimate } else { e.blast2 }) as i32;
        if !total {
            d /= t.golpes.max(1);
        }
        d = sube(d);
        if self.tec_rapida {
            d = sube(d * 3 / 10); // flag 0xA4 (las formas rápidas)
        }
        if self.potenciado && r != 4 {
            d = sube(d + d / 5);
        }
        if self.tec_9c {
            d = sube(d + d / 10);
        }
        if t.flags & 0x8000 != 0 && self.drenaje > 0.0 {
            d = sube(d + d * 3 / 10);
        }
        // carga: damage + damage × (techCharge × (escala − 1)), en coma flotante y truncado (sin redondeo a 10)
        if self.tec_carga > 0.0 {
            d = (d as f32 + d as f32 * (self.tec_carga * (t.carga_escala - 1.0))) as i32;
        }
        // flag 0x10: contra la 0x37, 1 (BtlOpp_HasAbility)
        if t.flags & 0x10 != 0 && self.rival_objetos.tiene(0x37) {
            d = 1;
        }
        if t.id == MALDAD {
            d = sube((d as f32 * self.rival_maldad) as i32);
        }
        self.stats.objetos.dano_tecnica(r, t.golpes, d)
    }

    /// BtlHit_ApplyHit, lo que gana el atacante con un golpe que conecta: ki del registro (+0x0A, salvo con el flag
    /// 0x98) y el medidor +0xD80 (+0x10, tope 100000). Lo llama el bucle principal cuando el golpe no se paró.
    pub fn ganar_por_golpe(&mut self, r: &AtkRec) {
        if self.drenaje == 0.0 {
            self.ki = (self.ki + (r.ki_gana as i32 / self.partes_golpe) as f32).min(KI_MAX);
        }
        self.medidor = (self.medidor + r.medidor as i32 / self.partes_golpe).min(100000);
    }

    /// ¿La animación de golpe en curso pasa por su evento de golpe (atributo 1) en este cuadro?
    fn pasa_golpe(&self, f0: f32) -> bool {
        match self.golpe {
            Some((a, fr)) => a == self.anim && f0 < fr && self.f >= fr,
            None => false,
        }
    }

    /// `hitIndex` de este cuadro (BtlObjAnim_UpdateEvents, src/battle/bobj_a.c): la primera ventana abierta (0..), con
    /// el fotograma actual y el anterior + 1/60 (si son iguales, el anterior − 1) y abierta si `!(actual < inicio)` y
    /// `anterior < fin`; si no hay ninguna, −1 − las ventanas ya empezadas (todas pasadas: ~número). Devuelve también
    /// el
    /// número de ventanas. Sin las ventanas de la animación: 0 solo en el cuadro en que pasa `golpe` (y 1 ventana).
    fn ventana_abierta(&self, f0: f32) -> (i32, i32) {
        match self.ventanas {
            Some((a, w, n)) if a == self.anim && n > 0 => {
                // (enteros en el juego: `s32 cur = frame + 1/60`)
                let actual = (self.f + 1.0 / 60.0) as i32 as f32;
                let mut anterior = (f0 + 1.0 / 60.0) as i32 as f32;
                if actual == anterior {
                    anterior -= 1.0;
                }
                if let Some(k) = (0..n).find(|&k| !(actual < w[k].0) && anterior < w[k].1) {
                    return (k as i32, n as i32);
                }
                let empezadas = (0..n).take_while(|&k| !(actual < w[k].0)).count() as i32;
                (-1 - empezadas, n as i32)
            }
            _ => (if self.pasa_golpe(f0) { 0 } else { -1 }, 1),
        }
    }

    /// Tras `avanzar_anim`: ¿probará este cuadro el contacto del golpe? (acción de ataque, ventana abierta y aún sin
    /// el flag 0x60, que cae si la ventana es otra). El bucle principal solo posa y prueba los volúmenes entonces.
    /// Fotograma de la animación en el cuadro anterior (el que usa la ventana de golpe de este cuadro).
    pub fn f_anterior(&self) -> f32 {
        self.f_act
    }

    /// BtlObj + 0xCB8 (`BtlAnim_SetObjRate`, 1.0 al empezar cada actualización): multiplica los radios de los
    /// volúmenes de ataque (BtlObjAnim_UpdateEvents, bobj_a.c:657: `hit->r0 = s->r0 * hit->scale`). Los valores, de
    /// btl_act_a.c (522 combo rápido, 687 golpe cargado: carga + 1, 1072 golpe del dash, 1521 desvanecido, 2114
    /// ataques de tabla, 2491 golpes 0x6B..0x6F) y btl_act_h.c:96 (agarre gigante 0xB6); contra un gigante
    /// (parámetro +2 == 4) ×2 si el que ataca también lo es, si no ×3 (btl_char_action.c:1111).
    pub fn escala_volumen(&self, p: &Params, rival: &Params) -> f32 {
        let e = match (self.accion, self.anim) {
            (Accion::RushRapido, 0x3C..=0x3F) => 2.0,
            // (el golpe cargado a tope, BtlAct_SmashFullHandler, no la cambia)
            (Accion::Smash, 0x4C | 0x4F | 0x52 | 0x55 | 0x58 | 0x5B) if !self.smash_total => 1.0 + self.carga_n,
            (Accion::DashSmash, 0x5E | 0x61 | 0x64 | 0x67 | 0x6A) => 2.0,
            (Accion::AtaqueDesv, 0x61 | 0x64 | 0x67 | 0x6A) => 3.0,
            (Accion::AtaqueTabla | Accion::GolpeCircular, _) => 2.0,
            (Accion::Agarre, _) if self.gigante => 2.0,
            _ => 1.0,
        };
        e * match (rival.unk2 == 4, p.unk2 == 4) {
            (false, _) => 1.0,
            (true, true) => 2.0,
            (true, false) => 3.0,
        }
    }

    pub fn quiere_contacto(&self) -> bool {
        let (v, _) = self.ventana_abierta(self.f_act);
        !self.tick && !self.hay_congelado && self.es_golpe() && v >= 0 && (v != self.ventana_ult || !self.ventana_hecha)
    }

    /// Animaciones de golpe de cada acción de ataque (las que tienen ventana de golpe contra el rival).
    /// BtlDecide_QueueAttack (btl_act_h_b.c): pone en cola el ataque de tabla `id` (0x70..0xAD) si está disponible: bit
    /// de habilidad del registro (BtlAct_TestAttackSkill), el estado del rival que pide su tipo (y no en el cuadro en
    /// que el golpe acaba de conectar), su entrada (condiciones 79..87); delante, sus acciones previas, y lo prepara
    /// (BtlAct_PrepareAttack). Previas: ninguna (0), 0x2B (1), 0x2B y 0x2D (2), 0x2B y 0x2E (3), 0x21 / 0x22 por la
    /// paridad del cuadro (4), 0x2B y 0x2F (5), 0x31 (6), 0x32 (7), 0x2B y 0x30 (8); la 9 (0x2C) no la usa ninguna
    /// fila.
    /// Las filas con manejador propio (0x92, 0x9B, 0xAB: BtlAct_AttackDashHandler; 0x99:
    /// BtlAct_AttackVolleyDashHandler; 0x95: BtlAct_KiVolley95) entran como `AtaqueTabla` con su `id`. Sin la tabla
    /// (`assets/comun_ataques.bin`), nunca.
    fn poner_ataque(&mut self, id: u16, e: &Entrada, ev: &Eventos, p: &Params) -> Option<Pedido> {
        if !p.ataques.ok || !(0x70..0xAE).contains(&id) {
            return None;
        }
        let idx = (id - 0x70) as usize;
        let r = p.ataques.t[idx];
        if !Self::habilidad_ataque(p, r.habilidad) {
            return None;
        }
        let vistas: &[u16] = match r.tipo {
            1 => &[0xD4],
            2 => &[0xD5],
            3 => &[0xD0],
            4 => &[0xCD],
            5 => &[0xCB],
            6 => &[0xC6],
            7 => &[0xC7, 0xC8],
            8 => &[0xCE],
            _ => &[],
        };
        if r.tipo != 0 {
            if self.golpe_nuevo || !vistas.contains(&self.rival_id) {
                return None;
            }
        }
        // disponible: BtlColl_AddActionBit(chr, id) antes de mirar la entrada
        self.marcar(id);
        // condiciones 79..87: □ / △ / ○ pulsado, solo, con ↑ o con ↓ mantenido
        let arriba = ev.dir & D_ARRIBA != 0;
        let abajo = ev.dir & D_ABAJO != 0;
        let entrada = match r.entrada {
            1 => Some(ev.rush_p),
            2 => Some(e.blast_p),
            3 => Some(ev.guardia_p),
            4 => Some(arriba && ev.rush_p),
            5 => Some(arriba && e.blast_p),
            6 => Some(arriba && ev.guardia_p),
            7 => Some(abajo && ev.rush_p),
            8 => Some(abajo && e.blast_p),
            9 => Some(abajo && ev.guardia_p),
            _ => None,
        };
        if entrada == Some(false) {
            return None;
        }
        let pd = match r.previa {
            0 => Pedido::AtaqueTabla(id),
            1 => Pedido::Previa(0x2B, 0, id),
            2 => Pedido::Previa(0x2B, 0x2D, id),
            3 => Pedido::Previa(0x2B, 0x2E, id),
            4 => Pedido::Previa(if self.tick { 0x21 } else { 0x22 }, 0, id), // BtlChar_FrameMod(2) ? 0x21 : 0x22
            5 => Pedido::Previa(0x2B, 0x2F, id),
            6 => Pedido::Previa(0x31, 0, id),
            7 => Pedido::Previa(0x32, 0, id),
            8 => Pedido::Previa(0x2B, 0x30, id),
            9 => Pedido::Previa(0x2C, 0x2D, id),
            _ => return None,
        };
        // la previa 9 (0x2C: el desvanecimiento con una actualización de espera) no la usa ninguna fila de la tabla:
        // no está portada
        if r.previa == 9 {
            return None;
        }
        self.preparar_ataque(id, p);
        Some(pd)
    }

    /// BtlAct_GetChainAction (src/battle/btl_act_j.c): lo que sigue a la postura 0x67..0x69 por `kind` (+0x88): 1..4
    /// los ataques de tabla 0x9E..0xA1 si BtlDecide_QueueAttack los pone en cola (su primera acción); 0, 5, otro
    /// valor o el ataque no disponible, 0x6A.
    fn accion_cadena(&mut self, kind: u8, e: &Entrada, ev: &Eventos, p: &Params) -> Pedido {
        match kind {
            1..=4 => self.poner_ataque(0x9E + kind as u16 - 1, e, ev, p).unwrap_or(Pedido::Contra6A),
            _ => Pedido::Contra6A,
        }
    }

    /// El suceso de la historia al empezar una esquiva: 0x41, el paso que evita un golpe (BtlAct_VanishStepHandler); 0x42, la pagada
    /// (0x89..0x8C); 0, ninguna.
    pub fn suceso_esquiva(&self) -> u16 {
        match self.accion {
            Accion::Desvanecer if self.trabajo & 1 != 0 => 0x41,
            Accion::AtaqueTabla if (0x89..=0x8C).contains(&self.id) => 0x42,
            _ => 0,
        }
    }

    /// BtlColl_TryDeflect: 5000 de Blast por cada ki blast del rival desviado (`total`: `desviados` del rival).
    /// Devuelve si hubo alguno.
    pub fn cobrar_desvios(&mut self, total: u32) -> bool {
        let n = total.wrapping_sub(self.desviados_cobrados);
        if n > 0 && n < 100 {
            self.blast = (self.blast + 5000 * n as i32).min(self.blast_max);
        }
        self.desviados_cobrados = total;
        n > 0 && n < 100
    }

    /// La ventana +0x1074 (GUARD pulsado hace menos de 5 actualizaciones, flags2 & 0x20) de BtlColl_TryDeflect: con
    /// el flag 0x41 desvía el ki blast sin estar en la 0x3B.
    pub fn ventana_desvio(&self) -> bool {
        self.defensa.t1074 > 0 && !self.defensa.absorbe
    }

    /// 0x3B forzada (flag 0x6B, BtlAct_CheckForced): el desvío a tiempo desde una reacción; con BtlParam_GetFlags & 2,
    /// la 0x3D (la absorción a tiempo).
    pub fn forzar_desvio(&mut self) {
        self.forzado = Some(if self.defensa.absorbe { Pedido::Absorber3D } else { Pedido::Desviar3B });
    }

    /// BtlColl_TryAbsorb (btl_char_coll_b.c:1359) con el flag 0x54 (la 0x3D en curso): un ki blast del rival de tipo
    /// `k` (su tabla `p`) que le llega de frente (BtlColl_IsFacing; `yaw_golpe`: el rumbo del disparo) y no es de los
    /// tipos 2 / 3 no golpea: entra su coste × 3 de ki (BtlMember_AddKi) y, si entró algo y no está en Max Power (flag
    /// 6), amount × 30000 / 100000 en la barra (BtlMember_AddMaxPower). Devuelve si lo absorbió. Lo llaman main.rs y
    /// cpu.rs al recibir el impacto (el disparo ya acabó como un golpe: el efecto estalla). La absorción a tiempo
    /// (flag 0x41 con la ventana +0x1074) es `cpu::Cpu::absorbe_a_tiempo`.
    pub fn absorber_kiblast(&mut self, p: &Params, k: u8, yaw_golpe: f32) -> bool {
        if self.accion != Accion::Absorber3D || abs(ang(self.yaw - yaw_golpe)) < PI / 2.0 {
            return false;
        }
        let Some(n) = p.ki_absorbido(k) else { return false };
        self.sumar_absorbido(n);
        true
    }

    /// BtlColl_TryAbsorb con una técnica: en la 0x3D, de frente, solo las de BtlSuper_GetFlags & 4 (las habilidades y
    /// las que no lo llevan pegan): cada golpe da su parte del ki que costó (BtlSuper_GetKiCost / (GetShots ×
    /// GetHitsB)). `veces`: golpes que llegan juntos.
    pub fn absorber_tecnica(&mut self, t: &Tec, yaw_golpe: f32, veces: i32) -> bool {
        if self.accion != Accion::Absorber3D || abs(ang(self.yaw - yaw_golpe)) < PI / 2.0 || t.flags & 4 == 0 {
            return false;
        }
        let disparos = (t.golpes / (t.max_golpes.max(0) as i32 + 1)).max(1);
        self.sumar_absorbido(t.ki / disparos as f32 * veces.max(1) as f32);
        true
    }

    /// BtlMember_AddKi y, si entró algo y no está en Max Power (flag 6), BtlMember_AddMaxPower(n × 0.3).
    fn sumar_absorbido(&mut self, n: f32) {
        self.efe.come = true;
        let antes = self.ki;
        self.ki = (self.ki + n).min(KI_MAX);
        if self.ki > antes && !self.potenciado {
            self.max_power = (self.max_power + (n * 30000.0 / 100000.0) as i32).min(30000);
        }
    }

    /// La ventana +0x1074 con BtlParam_GetFlags & 2: BtlColl_TryAbsorb a tiempo, sin estar en la 0x3D.
    pub fn ventana_absorcion(&self) -> bool {
        self.defensa.t1074 > 0 && self.defensa.absorbe
    }

    /// Flags 0x50 / 0x51 (BtlAct_Action3B): desvía los ki blasts que le llegan de frente.
    pub fn desvia(&self) -> bool {
        self.accion == Accion::Desviar3B
    }

    /// 0x24 pedida desde fuera de la batalla (la reacción del oponente con IA, cpu.rs): entra en la actualización
    /// siguiente, como la acción que pide BtlAct_HitStaggerHandler en su fase de decisión.
    pub fn forzar_detras(&mut self) {
        self.forzado = Some(Pedido::Detras);
    }

    /// Flag 0x85 (BtlAct_VanishStepHandler fase 1 con el held flag 0x83): el paso de desvanecimiento salió del combo;
    /// el rival lo ve como 0xB3 y puede desaparecer detrás (0x24).
    pub fn marca_85(&self) -> bool {
        self.accion == Accion::Desvanecer && self.desv_83
    }

    /// BtlDecide_Main, máscara 0x40000 (btl_act_h_b.c:2255): objetivo fijado y cerca (flags 5 y 0x13), ki para
    /// BtlParam_GetAmountB (20000), el flag 0xB3 (`rival_85`), la ventana +0x1080 abierta (flags2 & 8; > 0: sin
    /// pulsar ○ en las 15 actualizaciones anteriores) y la entrada 33 (GUARD pulsado, con o sin dirección).
    fn puede_detras(&self, ev: &Eventos, p: &Params, cerca: bool) -> bool {
        let puede = p.flags2 & 8 != 0 && self.fijado && cerca && self.ki >= p.objetos.ki_detras() && self.rival_85
            && self.defensa.t1080_ant > 0;
        if puede {
            self.marcar(0x24); // btl_act_h_b.c:2261
        }
        puede && ev.guardia_p
    }

    /// Flag 0x42 (sin contacto posible: BtlHit_IsUntouchable y las pruebas de agarre / rush, src/battle/
    /// btl_char_hit.c): la acción 0x40 (BtlAct_Action40) y los pasos de desvanecimiento 0x20..0x23 (flags 0x42..0x46,
    /// BtlAct_VanishStepHandler). Para el oponente con IA (cpu.rs).
    pub fn intocable(&self) -> bool {
        // las acciones de choque 0xFA..0xFC levantan 0x42..0x46 en cada cuadro (btl_act_e.c:1338..1650)
        matches!(self.accion, Accion::Desvanecer | Accion::Detras) || self.accion_choque() != 0
            || (self.accion == Accion::DashZ && self.anim != 0xE && self.trabajo > 2)
            || self.smash_perfecto_lanzado() || self.en_cierre()
    }

    /// Solo el flag 0x42: no lo toca ningún golpe cuerpo a cuerpo, pero sí los ki blasts y las técnicas. La acción
    /// 0x40 y el principio de los pasos (0x1B..0x1D hasta el 20 % de su animación; 0x1E / 0x1F hasta el 30 %).
    pub fn sin_golpes(&self) -> bool {
        let pr = if self.largo > 0.0 { self.f / self.largo } else { 1.0 };
        match self.accion {
            Accion::PrevioRemate => true,
            Accion::Paso => pr < 0.2,
            Accion::PasoAdelante => pr < 0.3,
            _ => false,
        }
    }

    /// Lo que una lección puede pedir de lo que está haciendo (practica.rs).
    pub fn hecho(&self) -> crate::practica::Hecho {
        crate::practica::Hecho { perfecto: self.smash_perfecto_lanzado(), rapida: self.accion == Accion::Tecnica && self.tec_rapida,
            desvanece: self.suceso_esquiva() == 0x41,
            en_combo: self.cadena_va > 0, ..Default::default() }
    }

    /// Golpe cargado perfecto (flag 0x84, btl_act_a.c:727): en la preparación / carga lanzada, flags 0x42..0x46 en cada
    /// cuadro (invulnerable) hasta la animación del golpe.
    fn smash_perfecto_lanzado(&self) -> bool {
        self.accion == Accion::Smash && self.carga_perfecta
            && matches!(self.anim, 0x4A | 0x4B | 0x4D | 0x4E | 0x50 | 0x51 | 0x53 | 0x54 | 0x56 | 0x57 | 0x59 | 0x5A)
    }

    /// BtlDecide_Main, máscara 0x20000000: BtlAct_TestPoweredSkill(8) (Max Power y flags3 & 8) y la condición 49
    /// (dirección mantenida, CHARGE sin mantener y ○ pulsado) -> 0x35.
    fn puede_dash_z(&self, e: &Entrada, ev: &Eventos, p: &Params, hay_dir: bool) -> bool {
        self.potenciado && p.flags3 & 8 != 0 && hay_dir && !e.carga && ev.guardia_p
    }

    /// Corte de cámara del ataque de tabla en curso (+0x11 / +0x12 del registro, elegido por BtlAct_PrepareAttack),
    /// para
    /// la cámara: el juego lo pide al entrar (ChrCam_RequestCut(chr, 1, corte), si el rival no está ya en un ataque que
    /// empezó antes) y, con el flag 0x40 del registro, lo termina en el cuadro en que el golpe conecta. None sin corte.
    #[allow(dead_code)] // lo usará la cámara (área del amigo)
    pub fn corte_ataque_tabla(&self) -> Option<(i8, bool)> {
        (self.accion == Accion::AtaqueTabla && self.atk.corte >= 0).then_some((self.atk.corte, self.atk.flags & 0x40 != 0))
    }

    /// BtlAct_GetHeightRatio: (suelo − y) / (suelo − tope) con tope = BtlStage_GetTop() + media altura del personaje
    /// (0 en el suelo, 1 en el techo del escenario); con el suelo por debajo del fondo del escenario (BtlStage_GetBottom), desde el
    /// fondo.
    fn ratio_altura(&self) -> f32 {
        let suelo = crate::colision::fondo().map_or(self.cuerpo.suelo, |y| self.cuerpo.suelo.max(y - self.altura * 0.5));
        (self.pos[1] - suelo) / (self.techo_lim() - suelo).max(0.1)
    }

    /// BtlAct_TestAttackSkill: bit < 0 siempre; < 0x20 en flags2 (+0x14), si no en flags3 (+0x18).
    fn habilidad_ataque(p: &Params, bit: i8) -> bool {
        if bit < 0 {
            true
        } else if bit >= 0x20 {
            p.flags3 & (1 << (bit - 0x20)) != 0
        } else {
            p.flags2 & (1 << bit) != 0
        }
    }

    /// BtlAct_PrepareAttack: el registro de la tabla -> `atk_sig`. Partes >= 2: animaciones `anim` y `anim` + 2. Ritmo
    /// +0x0C × 0.1 (1.0 si <= 0). Corte de cámara: +0x11 si +0x12 < 0; si no, por el lado de la cámara (flag 0x20) o
    /// por
    /// la paridad del cuadro (BtlChar_FrameMod(2)). El corte se guarda pero todavía no se pide (ChrCam_RequestCut(chr,
    /// 1,
    /// corte), pendiente de la cámara). En el modo potenciado, los siguientes +0x0F / +0x10 que estén
    /// disponibles.
    fn preparar_ataque(&mut self, id: u16, p: &Params) {
        self.atk_id = id;
        let r = p.ataques.t[(id - 0x70) as usize];
        let a0 = r.anim as usize;
        let partes = r.partes.max(1) as usize;
        let corte = if r.corte_alt < 0 {
            r.corte
        } else if r.flags & 0x20 != 0 {
            // el juego elige por el lado de la cámara respecto al luchador (camSide < 0: +0x11; si no, +0x12). El port
            // no lleva ese lado (cámara del amigo) ni pide todavía los cortes de los ataques de tabla: +0x11
            r.corte
        } else if self.tick {
            r.corte
        } else {
            r.corte_alt
        };
        let mut sigue = r.sigue;
        if self.potenciado {
            for i in 0..2 {
                if r.sigue_mp[i] >= 0 && Self::habilidad_ataque(p, p.ataques.t[(r.sigue_mp[i] as usize).min(61)].habilidad) {
                    sigue[i] = r.sigue_mp[i];
                }
            }
        }
        self.atk_sig = AtaquePrep {
            anim: [a0, if r.partes >= 2 { a0 + 2 } else { a0 }],
            partes,
            flags: r.flags,
            vel: kmh(r.vel as f32 * 10.0),
            ritmo: if r.ritmo > 0 { r.ritmo as f32 * 0.1 } else { 1.0 },
            corte_en: r.corte_en,
            corte,
            sigue,
            registro: r.registro as usize,
            encadenado: false,
            plazo: p.ataques.plazo[(id - 0x70) as usize],
            plazo_t: 0.0,
        };
    }

    /// BtlAct_PlayAttackPart(chr, &chr->nextAttack, actionFrame, time) (src/battle/btl_act_e.c): en el cuadro `f` de
    /// la previa, la parte `f` del ataque preparado; antes de la última suma su longitud a ritmo, en la última suma la
    /// mitad de la ventana y redondea (floorf(t + 0.5)); pasadas las partes, nada. La subanimación que pone
    /// (BtlAnim_PlaySub) no se ve en el port: solo sirve para leer esos datos.
    fn plazo_parte(&mut self, f: u32) {
        let a = &mut self.atk_sig;
        let f = f as usize;
        if f + 1 < a.partes {
            a.plazo_t += a.plazo[f.min(1)];
        } else if f + 1 == a.partes {
            a.plazo_t = suelo(a.plazo_t + a.plazo[f.min(1)] + 0.5);
        }
    }

    fn es_golpe(&self) -> bool {
        match self.accion {
            Accion::Rush | Accion::RushAuto45 => (0x37..=0x40).contains(&self.anim),
            Accion::RushRapido => (0x3C..=0x40).contains(&self.anim),
            Accion::Smash => matches!(self.anim, 0x4C | 0x4F | 0x52 | 0x55 | 0x58 | 0x5B),
            Accion::Remate => matches!(self.anim, 0x43 | 0x46 | 0x49 | 0x58 | 0x5B | 0x92 | 0x19B | 0x93),
            Accion::PatadaDash => self.anim == 0x6D,
            Accion::Picado => self.anim == 0x70,
            Accion::Agarre => matches!(self.anim, 0x94 | 0x95 | 0x186 | 0x187),
            Accion::Contra6A => self.anim == 0xF8,
            Accion::AtaqueDesv => matches!(self.anim, 0x61 | 0x64 | 0x67 | 0x6A),
            Accion::DashSmash => matches!(self.anim, 0x5E | 0x61 | 0x64 | 0x67 | 0x6A),
            Accion::GolpeCircular => true,
            // la 0x95 son ki blasts (sus golpes son los de los disparos)
            Accion::AtaqueTabla => self.id != 0x95,
            _ => false,
        }
    }

    /// Persecución del rival que sale volando (BtlDecide_Attack(0x180000) cuando se le ve en 0xD5): DASH -> dash
    /// dirigido 0x19 (ki >= 5000, +0xD68 < límite); BLAST (+ dirección) -> ataque desvanecido 0x5C / 0x5D / 0x5A / 0x5B
    /// (arriba o nada / abajo / izquierda / derecha; flags2 & 0x2000, +0xD70 < límite). Límites: 1 y 1, en Max Power
    /// los del parámetro +0x70 / +0x72. Antes de los desvanecidos (máscara 0x100000, src/battle/btl_act_h_b.c), el
    /// ataque de tabla 0x9B (BtlDecide_QueueAttack: ○ pulsado con el rival en 0xD5; previa 0x2B y 0x30 y el dash
    /// 0x197 de BtlAct_AttackDashHandler).
    fn persecucion(&mut self, e: &Entrada, ev: &Eventos, p: &Params) -> Option<Pedido> {
        if !self.rival_volando || !self.fijado {
            return None;
        }
        self.ataque_80000(ev, p).or_else(|| self.ataque_100000(e, ev, p))
    }

    /// Lo que sigue a un golpe guiado que conecta (0x53..0x57 y 0x6B..0x6F, fase 2): con el rival en 0xD5, la
    /// persecución
    /// pasado el 70 %; en 0xC6, el paso adelante 0x1E (BtlDecide_Main(0x8000): X) o el combo pasado el 60 %; en otra
    /// reacción, nada.
    fn seguir_golpe_guiado(&mut self, e: &Entrada, ev: &Eventos, p: &Params) {
        if self.cola.is_some() {
            return;
        }
        if self.rival_id == 0xD5 {
            self.cola = self.persecucion(e, ev, p);
            self.corte = 0.7;
        } else if self.rival_id == 0xC6 {
            if ev.dash_p && !e.carga && ev.dir & !D_ARRIBA == 0 {
                self.cola = Some(Pedido::PasoAdelante);
            }
            if ev.rush_toque {
                self.cola = Some(Pedido::Rush);
            }
            self.corte = 0.6;
        }
    }

    /// BtlDecide_Attack, máscara 0x80000 (src/battle/btl_act_h_b.c): +0xD68 < +0xD6C, ki >= 5000 y la condición 42
    /// (DASH pulsado) -> dash dirigido 0x19. El port lo pide con el objetivo fijado (el dash dirigido lo necesita).
    fn ataque_80000(&self, ev: &Eventos, p: &Params) -> Option<Pedido> {
        let lh = if self.potenciado { p.lim_hd } else { 1 } + p.objetos.persecuciones().0;
        if self.cadena_hd < lh && self.ki >= 5000.0 {
            self.marcar(0x19);
        }
        if self.fijado && ev.dash_p && self.cadena_hd < lh && self.ki >= 5000.0 {
            return Some(Pedido::DashDragon(true));
        }
        None
    }

    /// BtlDecide_Attack, máscara 0x100000: el ataque de tabla 0x9B y, con +0xD70 < +0xD74 y flags2 & 0x2000, los
    /// desvanecidos (condiciones 0x44..0x47). Sin portar de esta máscara: la entrada de técnica que va antes
    /// (BtlAct_CheckTechniqueInput: el port empieza las técnicas en el acto, solo desde las acciones libres). Con la
    /// cadena llena y flags3 & 0x1000, BtlAct_QueueComboFinish (`remate_tecnica`).
    fn ataque_100000(&mut self, e: &Entrada, ev: &Eventos, p: &Params) -> Option<Pedido> {
        if !self.fijado {
            return None;
        }
        if let Some(pd) = self.poner_ataque(0x9B, e, ev, p) {
            return Some(pd);
        }
        let lv = if self.potenciado { p.lim_va } else { 1 } + p.objetos.persecuciones().1;
        if self.cadena_va < lv && p.flags2 & 0x2000 != 0 {
            self.marcar(0x5C);
        }
        if e.blast_p && self.cadena_va < lv && p.flags2 & 0x2000 != 0 {
            // BtlInput_BuildCommands (btl_input.c:341): arriba, izquierda, derecha o, si no, abajo; sin dirección
            // también es
            // la 0x5D (medido en el juego)
            let id = if ev.dir & D_ARRIBA != 0 {
                0x5C
            } else if ev.dir & D_IZQ != 0 {
                0x5A
            } else if ev.dir & D_DER != 0 {
                0x5B
            } else {
                0x5D
            };
            return Some(Pedido::AtaqueDesv(id));
        }
        // la cadena de desvanecidos agotada (+0xD70 >= +0xD74) y flags3 & 0x1000: el remate de técnica
        if self.cadena_va >= lv && p.flags3 & 0x1000 != 0 {
            return self.remate_tecnica(e, p);
        }
        None
    }

    /// BtlDecide_Main(0x8000000) en el dash dirigido (anims 0x19 / 0x15): condición 20 (CHARGE + DASH pulsado sin
    /// dirección), ki >= 10000, objetivo fijado y lejos (o el rival visto en 0xD5) -> 0x33 dash circular.
    fn puede_dash_circular(&self, ev: &Eventos, hay_dir: bool) -> bool {
        ev.dash_carga_p && !hay_dir && self.ki >= 10000.0 && self.fijado && (!self.cerca_flag || self.rival_volando)
    }

    /// BtlMove_CircleOpponent (una actualización), en los ejes del port (el juego mide los ángulos con el signo
    /// contrario: las diferencias en valor absoluto no cambian y el ángulo del punto se refleja). Punto a 200 unidades
    /// del juego (20 en el mundo) del rival, a mitad del giro que falta hasta su espalda, escalado por
    /// sin(falta − 18°) cuando falta menos de 90° (0 por debajo de 18°: justo detrás); con `lead` adelanta al rival por
    /// su velocidad. Va hacia el punto a `v` (BtlMove_TurnToPoint sin límite, BtlMove_TurnModelYaw(pi/2, 0.5)) y frena
    /// para no pasarse; devuelve true al llegar.
    fn circular_rival(&mut self, lado: bool, lead: bool, base: f32, v: f32) -> bool {
        let radio = 20.0;
        let mut opp = self.opp;
        opp[1] += (self.opp_altura.unwrap_or(self.altura) - self.altura) * 0.5;
        let (dx, dz) = (opp[0] - self.pos[0], opp[2] - self.pos[2]);
        let mut falta = 0.0;
        if abs(dx) > 0.001 || abs(dz) > 0.001 {
            falta = abs(ang(base - atan2(dx, dz)));
        }
        let mut escala = 1.0;
        if falta < PI / 2.0 {
            escala = if falta > grados(18.0) { sin(falta - grados(18.0)) } else { 0.0 };
        }
        let t = if v > 1e-5 { radio * falta / v } else { 0.0 };
        if lead {
            // velocidad del rival por actualización (rival_vel es por cuadro de 60 Hz)
            let ov = [self.rival_vel[0] * 2.0, self.rival_vel[1] * 2.0, self.rival_vel[2] * 2.0];
            if (ov[0] * ov[0] + ov[2] * ov[2]).raiz() > kmh(10.0) {
                let k = (abs(ang(base - atan2(ov[0], ov[2]))) - PI / 2.0) / (PI / 2.0);
                if k > 0.0 {
                    for i in 0..3 {
                        opp[i] += ov[i] * t * k;
                    }
                }
            }
        }
        // el juego: con el lado 0 la diferencia cambia de signo; reflejado al port
        let s = if lado { 1.0 } else { -1.0 };
        let a = ang(base + PI - s * falta * 0.5);
        let mut tgt = [opp[0] + sin(a) * radio * escala, opp[1], opp[2] + cos(a) * radio * escala];
        // BtlMove_ClipToRadius con BtlStage_GetInnerRadius (btl_char_move.c:967): radio del escenario − 10 m
        let interior = crate::colision::limites().map(|(r, _)| r - 10.0).unwrap_or(RADIO_ESCENARIO);
        let r = (tgt[0] * tgt[0] + tgt[2] * tgt[2]).raiz();
        if r > interior {
            tgt[0] *= interior / r;
            tgt[2] *= interior / r;
        }
        let d = [tgt[0] - self.pos[0], tgt[1] - self.pos[1], tgt[2] - self.pos[2]];
        let h = (d[0] * d[0] + d[2] * d[2]).raiz();
        if h > 1e-4 || abs(d[1]) > 1e-4 {
            self.rumbo = atan2(d[0], d[2]);
            self.cabeceo = atan2(d[1], h).clamp(-(PI / 2.0 - 0.01), PI / 2.0 - 0.01);
        }
        self.girar_con(self.rumbo, PI / 2.0, 0.5);
        let dir = [sin(self.rumbo) * cos(self.cabeceo), sin(self.cabeceo), cos(self.rumbo) * cos(self.cabeceo)];
        let mut vel = v;
        let falta_d = (d[0] * dir[0] + d[1] * dir[1] + d[2] * dir[2]).max(0.0);
        let llega = falta_d < vel;
        if llega {
            vel = falta_d;
        }
        self.mdir = [sin(self.rumbo), cos(self.rumbo)];
        self.dy = sin(self.cabeceo);
        self.v = vel;
        llega
    }

    /// Entrar en una acción (fase 0 de su manejador). `fw` / `rt`: adelante (hacia el rival con el objetivo fijado) y
    /// derecha en pantalla; `rumbo_stick`: rumbo del stick (o el actual sin dirección).
    // (`inline(never)`: juntas en una sola función pasan del alcance de un salto MIPS, "out of range PC16 fixup")
    #[inline(never)]
    fn entrar(&mut self, pd: Pedido, p: &Params, fw: [f32; 2], rt: [f32; 2], rumbo_stick: f32, hay_dir: bool) {
        let antes = self.accion;
        // fase 3 de BtlAct_RushDashHandler (btl_act_e.c:1242): el rápido reaparece
        if antes == Accion::DashPersecucion && p.flags & (1 << 20) != 0 {
            self.pide_desv |= crate::lineas_desv::APARECE;
        }
        // fase 3 de los dashes de ataque (BtlAct_AttackDashHandler / AttackVolleyDashHandler): al dejar la acción, el
        // flag 0x4F abajo
        self.toque = false;
        self.toque_pausa = 0;
        self.toque_rafagas = 0;
        let yaw_rival = atan2(fw[0], fw[1]);
        // BtlAct_Update: todo cambio de acción termina el corte de cámara en curso (ChrCam_EndCut, salvo flag 0xDD).
        // Sin esto un corte HOLD (p. ej. el común 0x1C..0x1F del golpe cargado a tope, BtlAct_SmashFullHandler, o el
        // 7 / 8 del lanzamiento) quedaba activo para siempre al volver a neutral: la cámara saltaba al corte y no
        // volvía.
        // Las acciones que piden su corte (habilidad cinemática, técnica) lo hacen después de esta llamada.
        self.cam.terminar_corte();
        let ventana_antes = (self.ventana_ult, self.ventana_hecha);
        self.cola = None;
        self.corte = 0.0;
        self.trabajo = 0;
        self.sube = false;
        self.cont = 0;
        self.acc_t = 0;
        self.entradas = self.entradas.wrapping_add(1);
        self.neutral_t = 0;
        // BtlAct_Update (btl_char_action.c:1182-1185): todo cambio de acción pone a 0 la carga del golpe (+0xD78, +0xD7C)
        // y la del ki blast (+0xDEC). Sin esto la IA leía la de su último golpe cargado (BtlCharApi_GetChargeRate) y
        // soltaba los siguientes sin cargar (BtlAiStep_Charged: "la carga ha bajado") o mantenía los que no se cargan
        (self.carga_n, self.carga_t, self.kb_carga) = (0.0, 0.0, 0.0);
        self.acierto = false;
        self.parado = false;
        self.detenido = false;
        self.ventana_ult = -1;
        self.ventana_hecha = false;
        self.oculto = false;
        // fase 3 de 0xFA (btl_act_e.c:1453) y de 0xFC (:1648, salvo pidiendo otra 0xFC): clashCountB a 0; los flags
        // 0xBF..0xC3 caen también al entrar en 0xFA
        if (antes == Accion::ChoqueGolpes || antes == Accion::ChoqueIntercambio) && pd != Pedido::Choque(0xFC) {
            self.choque.cuenta = 0;
        }
        if matches!(antes, Accion::ChoqueGolpes | Accion::ChoqueDesv | Accion::ChoqueIntercambio) {
            self.choque.orden = 0;
            self.choque.c4 = false;
            self.choque.golpe = false;
            self.choque.volar = false;
        }
        // BtlDecide_Main 0x80000 / BtlDecide_Attack 1 y 4 (btl_act_h_b.c:2300, :2374, :2464): la guardia, el combo y el
        // ki blast con el objetivo fijado y el rival a más de 1.7 rad del frente ponen antes 0x3A en la cola
        if matches!(pd, Pedido::Guardia | Pedido::Rush | Pedido::KiBlast)
            && self.fijado
            && antes != Accion::Girar3A
            // not from the game, at the user's request: a person's combo out of the Z-Burst Dash turns with the first punch
            && !(antes == Accion::DashZ && pd == Pedido::Rush && (!self.cpu || self.humano))
            // BtlOpp_GetYawFromFacing: el del modelo, no el rumbo (t18/05); out of the 0xEB, the one from before its turn (it's asked before leaving)
            && abs(ang(yaw_rival - if self.recuperado { self.yaw_e6 } else { self.yaw })) > 1.7
        {
            self.accion = Accion::Girar3A;
            self.id = 0x3A;
            self.anim_fundido(0xEE, false, 0.15);
            self.cola = Some(pd);
            return;
        }
        match pd {
            Pedido::Choque(id) => {
                self.choque.t = 0;
                self.choque.espera = 0;
                self.choque.c4 = false;
                self.choque.orden = 0;
                self.choque.golpe = false;
                self.choque.volar = false;
                self.cola = None;
                self.v = 0.0;
                self.vy = 0.0;
                match id {
                    0xFA => {
                        // BtlAct_ClashBlowsHandler fase 0 (btl_act_e.c:1342): 0x173 (jugador 0) / 0x174 (jugador 1),
                        // fundido 0.15; clashCountB a 0; viniendo de una técnica (BtlAct_IsTechniqueId(prev)), work[0]
                        // |= 1 y el bono de ki del ganador: BtlSuper_GetKiCost(clase) / 2 (Blast 2) o 100000 (Ultimate)
                        self.accion = Accion::ChoqueGolpes;
                        self.choque.cuenta = 0;
                        self.choque.tec = antes == Accion::Tecnica;
                        self.choque.bono = 0;
                        if self.choque.tec {
                            let r = self.tec_ranura.clamp(2, 4);
                            self.choque.bono = if r == 4 { 100000 } else { p.tec[r - 2].ki as i32 / 2 };
                        }
                        self.anim_fundido(if self.cpu { 0x174 } else { 0x173 }, true, 0.15);
                        self.linea(&[b"choque B 0xFA"]);
                    }
                    0xFB => {
                        // BtlAct_ClashVanishHandler fase 0 (btl_act_e.c:1469): anim 0xF6 (0.1), clashCountB a 0,
                        // velocidades a 0. Sin el efecto 0xC ni el sonido 0x20
                        self.accion = Accion::ChoqueDesv;
                        self.choque.cuenta = 0;
                        self.anim_fundido(0xF6, false, 0.1);
                        self.linea(&[b"choque C 0xFB"]);
                    }
                    0x130..=0x132 => {
                        // BtlAct_ClashStruggleHandler fase 0 (btl_act_f.c:2978): 0x16C, o el bucle de disparo +3 si la
                        // técnica no es de kind 1, fundido 0.15; clashPower = nivel / 20 (sin objetos Z: habilidades
                        // 0x12..0x14 +3 / 6 / 10 y 0x68..0x6A −3 / 6 / 10)
                        let r = (id - 0x12E) as usize;
                        self.accion = Accion::Tecnica;
                        self.fase = Fase::Choque;
                        self.tec_ranura = r;
                        let a = if p.tec[r - 2].kind == 1 { 0x16C } else { 0x105 + (r - 2) * 0x22 + 3 };
                        self.anim_fundido(a, true, 0.15);
                        self.choque.poder = p.tec[r - 2].nivel as i32 / 20 + p.objetos.choque_rayos();
                        self.linea(&[b"choque de rayos 0x130.."]);
                    }
                    0x104 => {
                        // BtlAct_ClashLostHandler fase 0 (btl_act_f.c:3079): 0x172 sin fundido y el corte común 0x21 +
                        // jugador (el del oponente lo pone `choque::Choque`: tiene prioridad y se ve en toda la
                        // pantalla)
                        self.accion = Accion::ChoquePierde;
                        self.cont = 0;
                        self.trabajo = 0;
                        self.anim_fundido(0x172, false, 0.0);
                        if !self.cpu {
                            if let Some(c) = crate::camara_juego::corte_comun(0x21) {
                                self.cam.corte(c, 0.0, None);
                            }
                        }
                        self.linea(&[b"choque de rayos perdido 0x104"]);
                    }
                    _ => {
                        // BtlAct_ClashExchangeHandler fase 0 (btl_act_e.c:1510): +0xE54 a 0 o +1 si la anterior también
                        // era 0xFC; anim 0x4C / 0x3B / 0x4F / 0x40 por turno (fundido 0.15), en vuelo (held flag 0xE),
                        // velocidades a 0, colocación en el camino (flag 0xF8) y +0xE58 = -1
                        self.choque.e54 = if antes == Accion::ChoqueIntercambio { self.choque.e54 + 1 } else { 0 };
                        let a = match self.choque.e54 % 4 {
                            0 => 0x4C,
                            1 => 0x3B,
                            2 => 0x4F,
                            _ => 0x40,
                        };
                        self.accion = Accion::ChoqueIntercambio;
                        self.fundido(0.15);
                        self.reiniciar_anim(a);
                        self.bucle = false;
                        self.vuelo = true;
                        self.choque.colocar = true;
                        self.choque.e58 = -1;
                    }
                }
            }
            Pedido::Postura(id) => {
                // BtlAct_Action67to69 entrada: anim 0xF7 (0.15), voz 5 (sin sonido en el port)
                self.accion = Accion::Postura67;
                self.postura = id;
                self.contra_70 = false;
                self.anim_fundido(0xF7, false, 0.15);
            }
            Pedido::EsquivaPaso(d, sin_seguir) => {
                // BtlAct_VanishStepHandler fase 0 con el flag 0x74 / 0x75 / 0x76 de la esquiva (BtlHit_CheckDodge):
                // como el paso de desvanecimiento, pero se mueve desde el primer cuadro (work[0] |= 1), con el flag
                // 0x12C (`esquivar`) y, con el flag 0x78, sin seguir al rival (work[0] |= 2). Sin el evento 0x41, los
                // bits de cuadro 0x8000 ni los 2 s del reloj del escenario (BtlChar_AddStageTimer)
                if antes == Accion::Rush {
                    self.gastar_ki(p.objetos.ki_desvanecer(), false);
                }
                self.desv_83 = antes == Accion::Rush;
                self.id = 0x20 + d as u16;
                self.accion = Accion::Desvanecer;
                self.vuelo = true;
                self.v = 0.0;
                self.vy = 0.0;
                self.cont = 14; // 7 actualizaciones
                self.trabajo = 1 | if sin_seguir { 2 } else { 0 };
                self.a_medias = !self.tick;
                self.anim_fundido(0xF6, false, 0.15);
                self.linea(&[b"z counter: paso de desvanecimiento"]);
            }
            Pedido::RupturaAgarre => {
                // BtlAct_HitStaggerHandler con 0xBD: anim 0x9C en el sitio; al acabar, BtlAct_GetIdleFollowUp (como
                // el repelido 0xCA, que el port lleva con la misma acción)
                self.accion = Accion::Repelido;
                self.id = 0xBD;
                self.anim_fundido(0x9C, false, 0.15);
                self.v = 0.0;
                self.linea(&[b"rompe el agarre 0xBD"]);
            }
            Pedido::ZCounter39 => {
                // BtlAct_Action39 fase 0: anim 0xEC sin fundido
                self.accion = Accion::ZCounter39;
                self.anim = usize::MAX;
                self.anim_fundido(0xEC, false, 0.0);
                self.linea(&[b"z counter 0x39"]);
            }
            Pedido::EsquivaPagada => {
                // BtlAct_CheckForced, flag 0x7C: BtlDecide_QueueAttack(BtlAct_GetEvasionAttack) y su primera acción.
                // (+0xD88 propio + el del rival) % 3: 1 -> 0x89; 0 -> 0x8C por encima de la mitad de la altura, si no
                // 0x8B; 2 -> 0x8A
                let id = match (self.evasiones + self.rival_evasiones) % 3 {
                    1 => 0x89,
                    0 => if self.ratio_altura() > 0.5 { 0x8C } else { 0x8B },
                    _ => 0x8A,
                };
                match self.poner_ataque(id, &Entrada::default(), &Eventos::default(), p) {
                    Some(pd) => self.entrar(pd, p, fw, rt, rumbo_stick, hay_dir),
                    None => self.entrar(Pedido::Neutral, p, fw, rt, rumbo_stick, hay_dir),
                }
                return;
            }
            Pedido::EsquivaAtaque => {
                let id = if matches!(self.stats.escenario(), 4 | 27) { 0x7A } else { 0x79 };
                match self.poner_ataque(id, &Entrada::default(), &Eventos::default(), p) {
                    Some(pd) => self.entrar(pd, p, fw, rt, rumbo_stick, hay_dir),
                    None => self.entrar(Pedido::EsquivaPaso(1, false), p, fw, rt, rumbo_stick, hay_dir),
                }
                return;
            }
            Pedido::Onda42 => {
                // BtlAct_Action42 fase 0 (btl_act_c.c:1245): anim 0x192 (fundido 0.15); los 5000 de vida los quita
                // `cpu::Cpu::paso_reaccion`. Sin el sonido común 0x24 ni el bit de efecto 0x2B
                self.accion = Accion::Onda42;
                self.anim = usize::MAX;
                self.anim_fundido(0x192, false, 0.15);
                self.linea(&[b"onda 0x42"]);
            }
            Pedido::Vaiven41 => {
                // BtlAct_Action41 fase 0: +0xD8C a 0 si la acción anterior no era la 0x41; anim 0x193 + contador
                // (fundido 0.15) y contador + 1 en ciclo de 3; corte de cámara 1 con el común 0x11 / 0x12 por el lado
                // de la cámara (el port no lleva el lado: 0x11). Sonido común 0x1F sin portar
                if antes != Accion::Vaiven41 {
                    self.vaiven_n = 0;
                }
                self.accion = Accion::Vaiven41;
                self.anim = usize::MAX; // BtlAnim_Play reinicia
                self.anim_fundido(0x193 + self.vaiven_n as usize, false, 0.15);
                self.vaiven_n = (self.vaiven_n + 1) % 3;
                if let Some(c) = crate::camara_juego::corte_comun(self.cam.segun_lado(0x11, 0x12)) {
                    self.cam.corte(c, 0.0, None);
                }
                self.linea(&[b"sonic sway 0x41"]);
            }
            Pedido::RushAuto45 => {
                // BtlAct_RushAutoHandler fase 0: si la acción anterior no era la 0x45, anim 0x37 (fundido 0.1); si lo
                // era, la animación sigue (y la ventana de golpe en curso no vuelve a tocar). Corte de cámara 1 con el
                // común 0x11 / 0x12 (0x11 en el port)
                if antes != Accion::RushAuto45 {
                    self.anim = usize::MAX;
                    self.anim_fundido(0x37, false, 0.1);
                } else {
                    (self.ventana_ult, self.ventana_hecha) = ventana_antes;
                }
                self.accion = Accion::RushAuto45;
                if let Some(c) = crate::camara_juego::corte_comun(self.cam.segun_lado(0x11, 0x12)) {
                    self.cam.corte(c, 0.0, None);
                }
                self.linea(&[b"combo automatico 0x45"]);
            }
            Pedido::Contra6A => {
                // BtlAct_Action6A fase 0: anim 0xF8 (0.15) y velocidad 1000 km/h
                self.accion = Accion::Contra6A;
                self.anim_fundido(0xF8, false, 0.15);
                self.v = kmh(1000.0);
                self.rumbo = yaw_rival;
                self.mdir = fw;
            }
            Pedido::TecnicaRapida(r) => {
                // BtlAct_SuperQuickBeamHandler / SuperQuickLongBeamHandler fase 0 (src/battle/btl_act_f.c)
                if antes == Accion::AparecerDelante {
                    self.cam.saltar(); // BtlAct_GetPrev == 0x2E: flag 0xCD (btl_act_f.c:1423 y 1513)
                }
                let ev = self.empezar_tecnica_rapida(r);
                self.evento = Some(ev);
            }
            Pedido::Tecnica(r) => {
                let ev = self.empezar_tecnica(r, p, yaw_rival);
                if matches!(ev, Evento::TecnicaNo(..)) {
                    self.accion = Accion::Neutral;
                    self.anim_fundido(0, true, 0.15);
                }
                self.evento = Some(ev);
            }
            Pedido::Buscar => {
                // BtlAct_SearchHandler fase 0: 0x17F con los tipos de búsqueda 2..4 (BtlParam_IsType2to4), si no
                // 0x17E en bucle (0.15). La ventana empieza en 0.5 rad / 500 (la deja así la fase 3 al salir)
                self.accion = Accion::Buscar;
                let t = p.tipo_busqueda;
                if matches!(t, 2..=4) {
                    self.anim_fundido(0x17F, false, 0.15);
                } else {
                    self.anim_fundido(0x17E, true, 0.15);
                }
                // BtlAct_SearchHandler fase 3: al salir de una búsqueda quedan en 0.5 rad y 500. La primera del combate
                // empieza de cero (leído de la memoria de la PS2; t16/02)
                (self.busq_ang, self.busq_alc) = if self.busco { (0.5, 50.0) } else { (0.0, 0.0) };
                self.busco = true;
            }
            Pedido::DashZ => {
                // BtlAct_VanishDashHandler fase 0: anim 0xC (0.15), held flag 0xE (en vuelo); BtlMove_TurnYaw(modo 0,
                // pi): el rumbo del stick al instante; BtlMove_TurnPitch(modo 2, pi): el cabeceo hacia el rival al
                // instante; BtlMove_TurnModelYaw(pi, 1): el modelo al rumbo. Efecto 0xE y sonido 0x20 sin portar
                self.accion = Accion::DashZ;
                self.dash_z_toque = 0;
                self.anim_fundido(0xC, false, 0.15);
                self.vuelo = true;
                if hay_dir {
                    self.rumbo = rumbo_stick;
                }
                self.yaw = self.rumbo;
                let d = [self.opp[0] - self.pos[0], self.opp[1] - self.pos[1], self.opp[2] - self.pos[2]];
                let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).raiz().max(1e-3);
                let ny = (d[1] / l).clamp(-1.0, 1.0);
                self.cabeceo = atan2(ny, (1.0 - ny * ny).max(0.0).raiz());
                self.cont = 0;
                self.trabajo = 0;
            }
            Pedido::Desviar3C => {
                // BtlAct_Action3C fase 0: anim 0xFD (0.15), voz 5 (sin sonido)
                self.accion = Accion::Desviar3C;
                self.anim_fundido(0xFD, false, 0.15);
            }
            Pedido::Accion40 => {
                // BtlAct_Action40 fase 0 sin nada en cola: anim 0xDE (0.15)
                self.accion = Accion::PrevioRemate;
                self.anim_fundido(0xDE, false, 0.15);
                self.cola = None;
            }
            Pedido::AtaqueTabla(id) => {
                // BtlAct_AttackHandler entrada: BtlAct_LatchAttack, primera animación (fundido 0.15),
                // BtlMove_BeginRiseToOpponent y la velocidad de salida del registro de ataque (BtlAtk_GetLaunchSpeed).
                // Sin la voz ni el efecto 0xD.
                if (0x89..=0x8C).contains(&id) {
                    self.evasiones += 1; // +0xD88 (BtlAct_GetEvasionAttack)
                }
                self.accion = Accion::AtaqueTabla;
                self.id = id;
                self.atk = self.atk_sig;
                self.atk_parte = 0;
                self.anim = usize::MAX;
                self.cont = 0;
                self.trabajo = 0;
                match id {
                    0x92 | 0x9B | 0xAB => {
                        // BtlAct_AttackDashHandler fase 0 (src/battle/btl_act_a.c): anim 0x197 sin fundido, held flag
                        // 0xE (vuelo) y 0x4F; voz, sonido del dash y el efecto 0xD sin portar. Sin
                        // BeginRiseToOpponent ni velocidad de salida: el dash sale hacia donde dejó mirando la previa
                        // (0x2F / 0x30)
                        self.vuelo = true;
                        self.anim(0x197, true);
                        self.toque = true;
                    }
                    0x99 => {
                        // BtlAct_AttackVolleyDashHandler fase 0: anim 0x2D (0.15), held flag 0xE; voz y vibración sin
                        // portar
                        self.vuelo = true;
                        self.anim_fundido(0x2D, false, 0.15);
                    }
                    0x95 => {
                        // BtlAct_KiVolley95 fase 0 (src/battle/btl_act_d.c): anim 0x71 (0.1), held flag 0xE; voz 0x14 y
                        // el efecto 0xD sin portar. La cuenta (work[2]) y el ki de cada disparo, al empezar cada
                        // animación (fase 1, BtlAnim_IsNew)
                        self.vuelo = true;
                        self.anim_fundido(0x71, false, 0.1);
                    }
                    _ => {
                        self.anim_fundido(self.atk.anim[0], false, 0.15);
                        self.empezar_hacia_rival(yaw_rival);
                        self.v = p.lanz(self.atk.registro).unwrap_or(0.0);
                    }
                }
                // cámara (BtlAct_AttackHandler, fase 0): con el flag 0x80 del registro la cámara salta (flag 0xCD); con
                // corte, ChrCam_RequestCut(chr, 1, corte) (tabla 1 = la común) si el rival no está en un ataque de
                // tabla
                // que empezó antes (el muñeco del port nunca lo está)
                if self.atk.flags & 0x80 != 0 {
                    self.cam.saltar();
                }
                if self.atk.corte >= 0 {
                    if let Some(c) = crate::camara_juego::corte_comun(self.atk.corte as usize) {
                        self.cam.corte(c, 0.0, None);
                    }
                }
                let mut b = [0u8; 24];
                self.linea(&[b"ataque de tabla ", crate::registro::num(id as i64, &mut b)]);
            }
            Pedido::DashPersecucion => {
                // BtlAct_RushDashHandler entrada: anim 0x23 (0.15), held flag 0xE; sonido / efecto 0xE / vibración sin
                // portar
                self.accion = Accion::DashPersecucion;
                self.vuelo = true;
                self.anim_fundido(0x23, false, 0.15);
                self.linea(&[b"dash de persecucion 0x34"]);
            }
            Pedido::RushRapido => {
                // BtlAct_RushRapidHandler (0x46, src/battle/btl_act_a.c) fase 0: contador +0xD64 a 0 si la acción
                // anterior no era la 0x46, entre 0 y 4 -> anim 0x3C + contador (fundido 0.1) y +1;
                // BtlMove_BeginRiseToOpponent; held flag 0xE (en vuelo, siempre); velocidad de salida =
                // BtlAtk_GetLaunchSpeed (registros 0x4E..0x52 de las anims 0x3C..0x40, BtlAtk_GetId). Cerca (flag
                // 0x13): corte común 0x1A / 0x1B por el lado de la cámara (camSide < 0: 0x1A); el port no lleva ese
                // lado: 0x1A, como el +0x11 de los ataques de tabla. Sonido del dash y voz 7 sin portar
                if self.accion != Accion::RushRapido {
                    self.rapido_paso = 0;
                }
                self.rapido_paso = self.rapido_paso.min(4);
                let a = 0x3C + self.rapido_paso;
                self.rapido_paso += 1;
                self.accion = Accion::RushRapido;
                self.anim = usize::MAX; // reinicia aunque sea la misma animación
                self.anim_fundido(a, false, 0.1);
                self.empezar_hacia_rival(yaw_rival);
                self.vuelo = true;
                if !self.fijado {
                    self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                }
                if let Some(v) = p.lanz(self.id_ataque()) {
                    self.v = v;
                }
                if self.cerca_flag {
                    if let Some(c) = crate::camara_juego::corte_comun(self.cam.segun_lado(0x1A, 0x1B)) {
                        self.cam.corte(c, 0.0, None);
                    }
                }
                self.linea(&[b"combo rapido 0x46"]);
            }
            Pedido::Previa(previa, sig, id) => {
                self.atk_cola = id;
                self.previa_sig = sig;
                let (mut b1, mut b2) = ([0u8; 24], [0u8; 24]);
                self.linea(&[b"previa ", crate::registro::num(previa as i64, &mut b1), b" del ataque ",
                    crate::registro::num(id as i64, &mut b2)]);
                // actionFrame de la acción nueva
                self.previa_f = 0;
                match previa {
                    0x2D => {
                        // BtlAct_WarpBehindAttackHandler: sin fase 0 (la animación sigue la de la 0x2B); todo en la
                        // fase 1
                        self.accion = Accion::AparecerDetras;
                        self.trabajo = 0;
                    }
                    0x2E => {
                        // BtlAct_WarpAheadAttackHandler: igual, sin fase 0
                        self.accion = Accion::AparecerDelante;
                        self.trabajo = 0;
                    }
                    0x2F | 0x30 => {
                        // BtlAct_SlideToAttackHandler fase 0: punto de llegada (BtlMove_CalcApproachPoint con la
                        // velocidad del ataque, -35° a 11 velocidades y plazo 16 la 0x2F; -70° a 8 y plazo 12 la 0x30),
                        // un cuarto del camino por actualización y el punto previsto del rival para mirarlo. La
                        // animación sigue la de la 0x2B
                        self.accion = Accion::Deslizar;
                        self.id = previa;
                        let (ang, dist, extra) =
                            if previa == 0x2F { (-35.0f32, 11.0f32, 1.0f32) } else { (-70.0, 8.0, 0.0) };
                        let (punto, mira) =
                            self.punto_llegada(self.atk_sig.vel, ang * PI / 180.0, dist, dist + 4.0 + extra);
                        self.desliz_paso = [(punto[0] - self.pos[0]) * 0.25, (punto[1] - self.pos[1]) * 0.25,
                            (punto[2] - self.pos[2]) * 0.25];
                        self.desliz_mira = mira;
                        self.desliz_n = 0;
                    }
                    0x31 => {
                        // BtlAct_RushToAttackHandler fase 0: anim 0xD (0.15) en bucle, held flag 0xE (vuelo); flag
                        // 0xD1, sonido del dash y vibración: sin portar
                        self.accion = Accion::CarreraPrevia;
                        self.vuelo = true;
                        self.atasco = 0;
                        self.anim_fundido(0xD, true, 0.15);
                    }
                    0x32 => {
                        // BtlAct_HopBackAttackHandler fase 0: anim 0x28 (0.15), held flag 0xE; sonido 0x1F sin portar
                        self.accion = Accion::SaltoAtras;
                        self.vuelo = true;
                        self.anim_fundido(0x28, false, 0.15);
                    }
                    0x21 | 0x22 => {
                        // BtlAct_VanishStepHandler como previa: el paso de desvanecimiento y, al acabar, el ataque en
                        // cola (paga BtlParam_GetAmountA si la acción anterior era el combo 0x44, como siempre)
                        self.entrar(Pedido::Desvanecer((previa - 0x20) as u8), p, fw, rt, rumbo_stick, hay_dir);
                        self.cola = Some(Pedido::AtaqueTabla(id));
                    }
                    _ => {
                        // BtlAct_VanishAttackHandler entrada (efecto 0xC, sonido 0x20, vibración: sin portar); held
                        // flag 0xE
                        self.accion = Accion::DesvAtaque;
                        self.desv_t = 0;
                        self.desv_paso = 0;
                        self.vuelo = true;
                        // (la animación anterior sigue hasta su final y entonces 0x26: BtlAnim_AdvanceThen)
                        self.bucle = self.anim == 0x26;
                    }
                }
            }
            Pedido::Burla => {
                // BtlAct_Action43 entrada: anim 0x185 (0.15), voz 0x23; +0xA0 del miembro activo + 1
                self.accion = Accion::Burla;
                self.anim_fundido(0x185, false, 0.15);
                self.burlas += 1;
                self.linea(&[b"burla 0x43"]);
            }
            Pedido::Neutral => {
                // BtlAct_NeutralHandler fase 0 (btl_act_d.c:384): a menos de BTL_KMH(50) (0.46 unidades) del suelo
                // deja el vuelo
                if self.vuelo && (self.pos[1] - self.cuerpo.suelo) < 0.046 {
                    self.vuelo = false;
                }
                self.anim_fundido(self.reposo(), true, 0.15);
                self.accion = Accion::Neutral;
            }
            Pedido::Caer => self.caer(),
            Pedido::Andar => {
                // BtlAct_MoveHandler / CloseMoveHandler: se eligen al empezar a moverse según la distancia
                // BtlDecide_Main fila 1: 0xE si está cerca (flag 0x13), si no 0xD
                if self.fijado && self.cerca_flag {
                    self.accion = Accion::AndarCerca;
                    self.andar_dir = None;
                    // fase 0: 8 con el stick hacia delante, si no 9; la inclinación empieza ya en el seno de la
                    // dirección respecto a la cámara
                    let r = if hay_dir { ang(rumbo_stick - self.cam.yaw()) } else { 0.0 };
                    // BtlInput_GetStickY < 0: el centro del mando es 127 de 255 (-0.004), así que de lado también es 8
                    let a = if hay_dir && cos(r) > -0.01 { 8 } else { 9 };
                    self.anim_fundido(if self.vuelo && self.sin_volar() { 0x18B } else { a }, true, 0.15);
                    self.lean = -sin(r);
                } else {
                    self.accion = Accion::Andar;
                    if self.vuelo && self.sin_volar() {
                        self.anim_fundido(0x18B, true, 0.15);
                    } else {
                        self.anim_fundido(2, false, 0.15);
                    }
                }
                self.sin_dir = 0;
            }
            Pedido::Dash => {
                // BtlAct_DashMoveHandler (0xF): 0xC con el rumbo del stick al instante (BtlMove_TurnYaw modo 0)
                // BtlAct_DashMoveHandler fase 0 (btl_act_d.c:686): viniendo de 0x3E, 0xB0 o 0xB1 sigue en el bucle 0xD
                // (0.25) sin volver a girar
                let sigue = matches!(antes, Accion::DesvioPaso | Accion::KiBlastDash | Accion::KiBlastDashCargado);
                if antes != Accion::Dash && !sigue {
                    self.bono = 1.0;
                }
                self.accion = Accion::Dash;
                if sigue {
                    self.anim_fundido(0xD, true, 0.25);
                } else {
                    self.anim_fundido(0xC, false, 0.15);
                    if hay_dir {
                        self.rumbo = rumbo_stick;
                    }
                }
            }
            Pedido::Salto(con_dash) => {
                // BtlAct_JumpStartHandler (0x10 / 0x12): despegue 0x1F, fuera del vuelo
                self.accion = Accion::Salto;
                self.salto_dash = con_dash;
                self.salto_lanzado = false;
                self.vuelo = false;
                self.anim_fundido(0x1F, false, 0.1);
                self.esperar_fundido(0.1);
            }
            Pedido::Subir => {
                // BtlAct_AscendHandler (0x14): anim 0x2B, en vuelo (la velocidad vertical sigue: MoveVertical acelera)
                self.vuelo = true;
                self.accion = Accion::Subir;
                if self.no_vuela {
                    // BtlAct_GetAction14or16 -> BtlAct_HopHandler (0x16): 0x18C, con la velocidad vertical a 0
                    self.anim_fundido(0x18C, false, 0.15);
                    self.vy = 0.0;
                } else {
                    self.anim_fundido(0x2B, true, 0.15);
                }
            }
            Pedido::Bajar if self.sin_volar() => self.entrar(Pedido::Neutral, p, fw, rt, rumbo_stick, hay_dir),
            Pedido::Bajar => {
                // BtlAct_DescendHandler (0x15): anim 0x2C, en vuelo
                self.vuelo = true;
                self.accion = Accion::Bajar;
                self.anim_fundido(0x2C, true, 0.15);
            }
            Pedido::Guardia => {
                // BtlAct_GuardHandler: postura por arriba / abajo (condiciones 36 / 37) desde la entrada
                self.accion = Accion::Guardia;
                self.anim_fundido(self.postura_guardia, true, 0.15);
                self.rumbo = yaw_rival;
            }
            Pedido::Carga => {
                self.accion = Accion::Carga;
                self.anim_fundido(0x34, false, 0.15);
                self.esperar_fundido(0.15); // BtlAnim_AdvanceThen(0x35, 0.15, 1)
            }
            Pedido::Rush => {
                // BtlAct_RushHandler (0x44): paso +0xD60 (la segunda mitad con flag 0x86), anim 0x37 + paso, fundido
                // 0.1; BtlMove_BeginRiseToOpponent (con objetivo fijado: de cara al rival al instante). Con la
                // habilidad potenciada 0x10 (BtlAct_TestPoweredSkill: Max Power y flags3 & 0x10, el Violent Rush) el
                // paso 4 pasa a 5 y el 9 a 0: el combo no tiene los golpes finales 0x3B / 0x40 y sigue sin fin
                if self.potenciado && p.flags3 & 0x10 != 0 {
                    if self.rush_paso == 4 {
                        self.rush_paso = 5;
                    }
                    if self.rush_paso == 9 {
                        self.rush_paso = 0;
                    }
                }
                if self.rush_mitad {
                    if self.rush_paso < 5 {
                        self.rush_paso = 5;
                    }
                    self.rush_mitad = false;
                }
                let a = 0x37 + self.rush_paso;
                self.rush_paso = (self.rush_paso + 1) % 10;
                self.accion = Accion::Rush;
                self.anim = usize::MAX; // reinicia aunque sea la misma animación
                self.anim_fundido(a, false, 0.1);
                self.rush_cola = false;
                // BtlMove_BeginRiseToOpponent y velocidad de salida = BtlAtk_GetLaunchSpeed (registro 0 / 2..10), que
                // luego frena a 100 km/h por actualización (BtlMove_Step(6, 5, 2, 0, 100 km/h))
                self.empezar_hacia_rival(yaw_rival);
                if !self.fijado {
                    self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                }
                if let Some(v) = p.lanz(self.id_ataque()) {
                    self.v = v;
                }
            }
            Pedido::KiBlast => {
                self.lanzar_kiblast(p);
            }
            Pedido::KiBlastCargado => {
                self.lanzar_kiblast_cargado(p);
            }
            Pedido::KiBlastDash(c) => self.lanzar_kb_dash(p, c),
            Pedido::KiBlastSalto(c) => self.lanzar_kb_salto(p, c),
            Pedido::Smash(id) => {
                // BtlAct_SmashChargeHandler (0x47..0x4C): preparación, carga y golpe
                let a = match id {
                    0x47 => 0x50,
                    0x48 => 0x53,
                    0x49 => 0x56,
                    0x4A => 0x59,
                    0x4B => 0x4A,
                    _ => 0x4D,
                };
                self.accion = Accion::Smash;
                self.id = id;
                self.carga_t = 0.0;
                self.carga_n = 0.0;
                self.carga_llena = 0;
                self.carga_perfecta = false;
                self.smash_total = false;
                self.anim_fundido(a, false, 0.15);
                self.empezar_hacia_rival(yaw_rival);
            }
            Pedido::Remate(id) => {
                // BtlAct_RushFinishHandler (0x5E..0x66; 0x63 es BtlAct_Action63)
                let a = match id {
                    0x5E => 0x41,
                    0x5F => 0x44,
                    0x60 => 0x47,
                    0x61 | 0x62 => 0x90,
                    0x63 => 0x93,
                    0x64 => 0x56,
                    0x65 => 0x59,
                    _ => 0x199,
                };
                if matches!(id, 0x64 | 0x65) {
                    self.remate_alt = !self.remate_alt; // BtlChar_ToggleHeldFlag(chr, 0x8F)
                }
                self.accion = Accion::Remate;
                self.id = id;
                self.carga_t = 0.0;
                self.carga_n = 0.0;
                self.anim_fundido(a, false, 0.1);
                self.empezar_hacia_rival(yaw_rival);
            }
            Pedido::Agarre => {
                // BtlAct_GrabDash (0xB4): 0x94 -> 0x95; fallo 0x9D
                self.accion = Accion::Agarre;
                self.id = 0xB4;
                self.gigante = false;
                self.estampa = false;
                self.anim_fundido(0x94, false, 0.15);
                self.empezar_hacia_rival(yaw_rival);
            }
            Pedido::AgarreGigante => {
                // BtlAct_GrabDash (0xB6): 0x186 -> 0x187 al doble de ritmo; si agarra, 0xB9 (0x188 -> 0x18A)
                self.accion = Accion::Agarre;
                self.id = 0xB6;
                self.gigante = true;
                self.estampa = false;
                self.anim_fundido(0x186, false, 0.15);
                self.empezar_hacia_rival(yaw_rival);
            }
            Pedido::AgarreDash => {
                // BtlAct_GrabDash (0xB5, desde el dash de persecución 0x34): como la 0xB4 (0x94 -> 0x95, fallo 0x9D; si
                // agarra, el lanzamiento 0xB7) pero girando hacia el rival en cada actualización (modo de rumbo 2)
                self.accion = Accion::Agarre;
                self.id = 0xB5;
                self.gigante = false;
                self.estampa = false;
                self.anim_fundido(0x94, false, 0.15);
                self.empezar_hacia_rival(yaw_rival);
                self.linea(&[b"agarre 0xB5"]);
            }
            Pedido::Paso(d) => {
                // BtlAct_StepHandler (0x1B atrás, 0x1C izquierda, 0x1D derecha): en el aire si está a más de 0.5
                if (self.pos[1] - self.cuerpo.suelo) < 0.5 {
                    self.vuelo = false;
                }
                let a = match (d, self.vuelo) {
                    (0, false) => 0x1C,
                    (1, false) => 0x1D,
                    (2, false) => 0x1E,
                    (0, true) => 0x28,
                    (1, true) => 0x29,
                    _ => 0x2A,
                };
                self.id = 0x1B + d as u16;
                self.accion = Accion::Paso;
                self.anim_fundido(a, false, 0.15);
                let dir = match d {
                    0 => [-fw[0], -fw[1]],
                    1 => [-rt[0], -rt[1]],
                    _ => rt,
                };
                self.pdir = [dir[0], 0.0, dir[1]];
                self.mdir = dir;
            }
            Pedido::PasoAdelante => {
                // BtlAct_StepInHandler (0x1E): anim 0x1B, en vuelo
                self.accion = Accion::PasoAdelante;
                self.id = 0x1E;
                self.vuelo = true;
                self.anim_fundido(0x1B, false, 0.15);
            }
            Pedido::PasoAdelante1F => {
                // BtlAct_StepInHandler (0x1F, src/battle/btl_act_e.c): las fases 0 y 1 son las de la 0x1E
                self.accion = Accion::PasoAdelante;
                self.id = 0x1F;
                self.vuelo = true;
                self.anim_fundido(0x1B, false, 0.15);
                self.linea(&[b"paso adelante 0x1F"]);
            }
            Pedido::PrevioRemate(remate) => {
                // BtlAct_Action40 (src/battle/btl_act_c.c) fase 0: anim 0xDE (0.15); el remate queda en cola (la
                // posición 1 de la cola del juego). Sonido común 0x1F sin portar
                self.accion = Accion::PrevioRemate;
                self.anim_fundido(0xDE, false, 0.15);
                self.cola = Some(Pedido::Remate(remate));
            }
            Pedido::Desvanecer(d) => {
                // BtlAct_VanishStepHandler (0x20..0x23): anim 0xF6; desde el combo paga BtlParam_GetAmountA (10000)
                if antes == Accion::Rush {
                    self.gastar_ki(p.objetos.ki_desvanecer(), false);
                }
                self.desv_83 = antes == Accion::Rush;
                self.id = 0x20 + d as u16;
                self.accion = Accion::Desvanecer;
                self.vuelo = true;
                self.v = 0.0;
                self.vy = 0.0;
                self.cont = 14; // 7 actualizaciones
                self.anim_fundido(0xF6, false, 0.15);
            }
            Pedido::Absorber3D => {
                // BtlAct_Action3D fase 0: anim 0xF9 (0.15) y el sonido común 0x1F (sin sonido en el port)
                self.id = 0x3D;
                self.accion = Accion::Absorber3D;
                self.anim_fundido(0xF9, false, 0.15);
            }
            Pedido::Desviar3B => {
                // BtlAct_Action3B fase 0: anim 0xF9 (0.15), contador 4 (work[2])
                self.id = 0x3B;
                self.accion = Accion::Desviar3B;
                self.cont = 4;
                self.anim_fundido(0xF9, false, 0.15);
            }
            Pedido::Detras => {
                // BtlAct_VanishBehindHandler fase 0: anim 0xF6 (0.15), BtlParam_GetAmountB (20000; 0 con la
                // habilidad 0x24), vuelo (held 0xE), velocidad a 0, contador 7
                self.gastar_ki(p.objetos.ki_detras(), false);
                self.id = 0x24;
                self.accion = Accion::Detras;
                self.vuelo = true;
                self.v = 0.0;
                self.vy = 0.0;
                self.cont = 7;
                self.trabajo = 0;
                self.anim_fundido(0xF6, false, 0.15);
            }
            Pedido::Picado => {
                // BtlAct_LiftStrikeHandler (0x59): 0x6E, sale del vuelo, vertical a 0; con objetivo fijado y el rival
                // dentro del ángulo +0x58: rumbo y cabeceo hacia él (cabeceo entre -81° y -27°, hacia abajo); si no,
                // el rumbo de ahora con -36°
                self.accion = Accion::Picado;
                self.anim_fundido(0x6E, false, 0.15);
                self.vuelo = false;
                self.vy = 0.0;
                self.carga_n = 0.0;
                self.persigue = self.fijado && abs(ang(yaw_rival - self.yaw)) < grados(p.angulo58);
                if self.persigue {
                    self.rumbo = yaw_rival;
                    let to = [self.opp[0] - self.pos[0], self.opp[1] - self.pos[1], self.opp[2] - self.pos[2]];
                    let l = (to[0] * to[0] + to[1] * to[1] + to[2] * to[2]).raiz().max(1e-4);
                    let ny = (to[1] / l).clamp(-1.0, 1.0);
                    let c = atan2(ny, (1.0 - ny * ny).max(0.0).raiz());
                    self.cabeceo = c.clamp(grados(-81.0), grados(-27.0));
                } else {
                    self.cabeceo = grados(-36.0);
                }
            }
            Pedido::DashSmash(id) => {
                // BtlAct_DashSmashHandler: acercamiento (fundido 0.15), sigue en vuelo
                let a = match id {
                    0x53 => 0x65,
                    0x54 => 0x68,
                    0x55 => 0x5F,
                    0x56 => 0x62,
                    _ => 0x5C,
                };
                self.accion = Accion::DashSmash;
                self.id = id;
                self.trabajo = 0;
                self.carga_t = 0.0;
                self.carga_n = 0.0;
                self.acierto = false;
                self.cola = None;
                self.vuelo = true;
                self.anim_fundido(a, false, 0.15);
            }
            Pedido::AtaqueDesv(id) => {
                // BtlAct_SmashVanishHandler: sigue la animación actual, cuenta (+0xD70), en vuelo, sin velocidad
                self.accion = Accion::AtaqueDesv;
                self.id = id;
                self.atk_id = id;
                self.va_paso = 0;
                self.va_cont = 0;
                self.va_anim = match id {
                    0x5A => 0x65,
                    0x5B => 0x68,
                    0x5C => 0x5F,
                    _ => 0x62,
                };
                self.cadena_va += 1;
                self.v = 0.0;
                self.vy = 0.0;
                self.vuelo = true;
                self.acierto = false;
                self.cola = None;
            }
            Pedido::DashCircular => {
                // BtlAct_CircleDashHandler fase 0: 0x2D (fundido 0.15), vuelo, velocidades a 0; work[0] bit 0 si el
                // jugador está a la derecha de hacia donde mira el rival (BtlOpp_GetYawFromItsFacing > 0, signo del
                // juego); rumbo de base = rot.y + pi
                self.fundido(0.15);
                self.accion = Accion::DashCircular;
                self.id = 0x33;
                self.anim(0x2D, false);
                self.vuelo = true;
                self.v = 0.0;
                self.vy = 0.0;
                self.trabajo = 0;
                let hacia = atan2(self.opp[0] - self.pos[0], self.opp[2] - self.pos[2]);
                if ang(hacia - self.rival_yaw) < 0.0 {
                    self.trabajo |= 1;
                }
                self.circ_base = ang(self.yaw + PI);
                self.circ_lento = 0;
            }
            Pedido::GolpeCircular(id) => {
                // BtlAct_Action6Bto6F fase 0: 0x67 / 0x6A / 0x61 / 0x64 / 0x5E (fundido 0.1); corte común 0x20 si
                // +0xD68 > 0
                self.fundido(0.1);
                self.accion = Accion::GolpeCircular;
                self.id = id;
                let a = match id { 0x6B => 0x67, 0x6C => 0x6A, 0x6D => 0x61, 0x6E => 0x64, _ => 0x5E };
                self.anim(a, false);
                if self.cadena_hd > 0 {
                    if let Some(c) = crate::camara_juego::corte_comun(0x20) {
                        self.cam.corte(c, 0.0, None);
                    }
                }
                self.acierto = false;
                self.cola = None;
            }
            Pedido::DashDragon(dirigido) => {
                // BtlAct_HomingDashHandler (0x19) / BtlAct_DragonDashHandler (0x1A): arranque según la acción anterior
                let de_libre = antes == Accion::DashDragon && self.id == 0x1A;
                // desde un golpe cargado o un ataque desvanecido cuenta como persecución (+0xD68)
                // (btl_act_d.c:1417: los golpes cargados, 0x53..0x57, 0x5A..0x5D, 0x6B..0x6F y los ataques de tabla)
                let de_golpe = matches!(antes, Accion::Smash | Accion::AtaqueDesv | Accion::DashSmash
                    | Accion::GolpeCircular | Accion::AtaqueTabla);
                if dirigido && de_golpe {
                    self.cadena_hd += 1;
                }
                let a = if dirigido {
                    match antes {
                        _ if core::mem::take(&mut self.sin_arranque) => 0x19,
                        _ if de_golpe => 0x19, // tras un golpe: el bucle, sin arranque
                        Accion::SubidaRapida | Accion::BajadaRapida => 0x2D,
                        _ if de_libre => 0x19,
                        _ => 0x18,
                    }
                } else if antes == Accion::DashDragon {
                    0x19
                } else {
                    0x2D
                };
                self.id = if dirigido { 0x19 } else { 0x1A };
                self.accion = Accion::DashDragon;
                self.vuelo = true;
                self.lento = 0;
                self.desvio = [0.0; 2];
                self.anim_fundido(a, a == 0x19, 0.15);
                if !dirigido && hay_dir {
                    self.rumbo = rumbo_stick; // BtlMove_TurnYaw(modo 0, pi)
                }
            }
            Pedido::Habilidad(r) => {
                // BtlAct_GetSkillAction: secuencia 0 -> 0xFD + ranura (BtlAct_SkillBasic), 1 -> 0xFF + ranura
                // (BtlAct_SkillTeleport), 2 -> 0x101 + ranura (BtlAct_SkillInstant)
                let r = r as usize;
                let h = p.hab[r];
                self.accion = Accion::Habilidad;
                self.hab_ranura = r;
                self.nombre = Some(r as u8); // BtlSkill_SetFlag
                (self.fx_hab, self.hab_def, self.hab_golpes, self.hab_contacto) = (true, h, 0, 0);
                (self.efe.rayo, self.efe.boca, self.efe.resultado) = (None, None, None);
                self.hab_t = 0;
                self.hab_cine = false;
                self.id = match h.secuencia {
                    1 => 0xFF,
                    2 => 0x101,
                    _ => 0xFD,
                } + r as u16;
                match h.secuencia {
                    1 => {
                        // animación de la ranura (BtlSkill_PlayAnim: 0x103 / 0x104, fundido 0.15), en vuelo (held 0xE),
                        // se aplica ya
                        self.anim_fundido(0x103 + r, false, 0.15);
                        self.vuelo = true;
                        self.aplicar_habilidad(&h, p);
                    }
                    2 => {
                        // sin animación propia: se aplica y sale (la animación en curso sigue)
                        self.aplicar_habilidad(&h, p);
                    }
                    _ => {
                        self.anim_fundido(0x103 + r, false, 0.15);
                        if h.flags & 0x80 == 0 {
                            self.aplicar_habilidad(&h, p);
                        }
                        // atributos 2 / 4: de cara al rival al instante (BtlMove_TurnYaw(2, pi)); con 4 también el
                        // modelo
                        if h.flags & 6 != 0 && self.fijado {
                            self.rumbo = yaw_rival;
                            if h.flags & 4 != 0 {
                                self.yaw = yaw_rival;
                            }
                        }
                        // atributo 0x40000: cinemática (ChrCam_RequestCut(chr, 1, 5): corte común 5, HOLD + SNAP_RUN +
                        // SNAP_END, lo termina el cambio de acción; y hit-stop de nivel 2 en cada cuadro: el resto se
                        // para)
                        self.hab_cine = h.flags & 0x40000 != 0;
                        self.cam.terminar_corte(); // cambio de acción: ChrCam_EndCut
                        if self.hab_cine {
                            if let Some(c) = crate::camara_juego::corte_comun(5) {
                                self.cam.corte(c, 0.0, None);
                            }
                        }
                    }
                }
                self.v = 0.0;
                self.evento = Some(Evento::Habilidad(r as u8, h.id));
            }
            Pedido::Girar3A => {
                self.accion = Accion::Girar3A;
                self.id = 0x3A;
                self.anim_fundido(0xEE, false, 0.15);
            }
            Pedido::DesvioPaso(aire) => {
                // BtlAct_Action3E fase 0: 0xFB (0.15) y held flag 0xE (en vuelo); BtlAct_Action3F: 0xFC, sin el 0xE
                self.accion = Accion::DesvioPaso;
                self.id = if aire { 0x3E } else { 0x3F };
                self.vuelo = aire;
                self.anim_fundido(if aire { 0xFB } else { 0xFC }, false, 0.15);
            }
            Pedido::PatadaDash => {
                // BtlAct_FlyingKickHandler (0x58): 0x6B, en vuelo; persigue si el rival está dentro de angle58
                self.accion = Accion::PatadaDash;
                self.vuelo = true;
                self.anim_fundido(0x6B, false, 0.15);
                self.desvio = [0.0; 2]; // BtlMove_TurnYaw / TurnPitch del dash
                self.persigue = self.fijado && abs(ang(yaw_rival - self.yaw)) < grados(p.angulo58);
                self.cont = 0;
            }
        }
    }

    /// BtlAct_FastAscendHandler (0x17) / BtlAct_FastDescendHandler (0x18): entrada (0x2E / 0x31, en vuelo).
    fn entrar_rapida(&mut self, subir: bool) {
        self.cola = None;
        self.trabajo = 0;
        self.cont = 0;
        self.vuelo = true;
        if subir {
            self.accion = Accion::SubidaRapida;
            self.anim_fundido(0x2E, false, 0.15);
        } else {
            self.accion = Accion::BajadaRapida;
            self.anim_fundido(0x31, false, 0.15);
        }
    }

    /// BtlMove_IsBlockedByOpponent (btl_char_move.c:1148): el empuje entre los dos lo movió (flag 0x5E; aquí,
    /// aproximado: avanzando contra el rival pegado a él) y se solapan en altura: con el rival debajo, menos de la
    /// mitad
    /// de su altura; con el rival encima, menos de la mitad de la propia. Antes el port aceptaba 1.8 en los dos casos:
    /// el dash dragón desde el aire se paraba casi un cuerpo por encima del rival.
    fn bloqueado(&self, dist: f32, fw_rival: [f32; 2]) -> bool {
        let dy = self.opp[1] - self.pos[1];
        let alto_rival = self.opp_altura.unwrap_or(ALTURA_RIVAL);
        let solapa = if dy < 0.0 { -dy < alto_rival * 0.5 } else { dy < self.altura * 0.5 };
        self.v > 0.0 && dist < (self.radio_par + 0.1).max(1.0) && self.mdir[0] * fw_rival[0] + self.mdir[1] * fw_rival[1] > 0.5 && solapa
    }

    /// BtlMove_TurnPitch modos 1..4 (btl_char_move.c:452), el cabeceo hacia el rival con el objetivo fijado (None sin
    /// él: el cabeceo se queda): hacia su centro (BtlOpp_GetHalfHeightDiff); el modo 4 lo aplana dentro de 50 (5 en el
    /// mundo) y el 3 dobla la altura; si los dos se mueven, la altura se escala por el tiempo hasta el contacto (menos
    /// de una actualización); el 2 lo multiplica por lo que el stick va hacia delante (−stickY, no menos de 0).
    /// Positivo hacia arriba (el juego, con +Y abajo, devuelve −asin).
    fn cabeceo_rival(&self, modo: u8, sy: f32) -> Option<f32> {
        if !self.fijado {
            return None;
        }
        let oh = self.opp_altura.unwrap_or(self.altura);
        let mut to = [self.opp[0] - self.pos[0], (self.opp[1] + oh * 0.5) - (self.pos[1] + self.altura * 0.5),
            self.opp[2] - self.pos[2]];
        let largo = |v: [f32; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).raiz();
        if modo == 4 {
            let l = largo(to);
            if l < 5.0 {
                to[1] *= l / 5.0;
            }
        }
        if modo == 3 {
            to[1] += to[1];
        }
        // pose +0x30: la velocidad de la última actualización (por cuadro de 60 Hz: el port avanza la mitad en cada
        // uno), la del rival `rival_vel` (por cuadro); 0.01 del juego = 0.001 en el mundo
        let h = (1.0 - self.dy * self.dy).max(0.0).raiz();
        let vel = [self.mdir[0] * self.v * h * 0.5, self.dy * self.v * 0.5, self.mdir[1] * self.v * h * 0.5];
        let rv = self.rival_propio.map(|x| x * 0.5);
        let (rapidez, rapidez_r) = (largo(vel), largo(rv));
        let eps = 0.001;
        if rapidez > eps && rapidez_r > eps {
            let n = [vel[0] / rapidez, vel[1] / rapidez, vel[2] / rapidez];
            let nr = [rv[0] / rapidez_r, rv[1] / rapidez_r, rv[2] / rapidez_r];
            let l = largo(to).max(1e-6);
            let nto_y = to[1] / l;
            let radio = self.radio_cuerpo();
            let dist = (l - (1.0 - abs(nto_y)) * radio * 2.0).max(0.0);
            let cierre = rapidez - rapidez_r * (n[0] * nr[0] + n[1] * nr[1] + n[2] * nr[2]);
            if cierre > eps {
                // en actualizaciones de 30 Hz: dos cuadros del port
                let t = dist / (cierre * 2.0);
                if t < 1.0 {
                    to[1] *= t;
                }
            }
        }
        let l = largo(to);
        let ny = if l > 1e-6 { (to[1] / l).clamp(-1.0, 1.0) } else { 0.0 };
        let mut c = atan2(ny, (1.0 - ny * ny).max(0.0).raiz());
        if modo == 2 {
            c *= (-sy).max(0.0);
        }
        Some(c)
    }

    /// BtlMove_SteerAtOpponent (una actualización): rumbo y cabeceo hacia el rival más un desvío que el stick abre
    /// (como mucho el tope del parámetro × cercanía) y que se cierra al llegar; `primero`: giros sin límite.
    /// `v`: velocidad de acercamiento (mundo por actualización); `k`: primera pareja de tablas de guiado (0 dash
    /// dirigido, 2 técnica de rush).
    fn guiar(&mut self, e: &Entrada, p: &Params, primero: bool, v: f32, kt: usize) {
        let (dx, dz) = (self.opp[0] - self.pos[0], self.opp[2] - self.pos[2]);
        // BtlOpp_GetGapXZ × 0.01 (unidades del juego) = distancia horizontal del mundo × 0.1, como mucho 1
        let cerca = ((dx * dx + dz * dz).raiz() * 0.1).min(1.0);
        let (acel_y, acel_p) =
            if primero { (PI, PI) } else { (grados(p.guia_acel[kt]) / 30.0, grados(p.guia_acel[kt + 1]) / 30.0) };
        let (ymax, pmax) = (grados(p.guia_max[kt]) * cerca, grados(p.guia_max[kt + 1]) * cerca);
        self.dirigir(e, v, acel_y, acel_p, ymax, pmax, PI);
    }

    /// BtlMove_SteerAtOpponent(closeSpeed, yawAccel, pitchAccel, yawMax, pitchMax, maxStep), una actualización: los
    /// desvíos del stick (pi/2 × stick, menos a menos de 2 actualizaciones del contacto, topes yawMax / pitchMax) se
    /// acercan a yawAccel / pitchAccel; rumbo y cabeceo van hacia el rival más el desvío, como mucho maxStep.
    #[allow(clippy::too_many_arguments)]
    fn dirigir(&mut self, e: &Entrada, v: f32, acel_y: f32, acel_p: f32, ymax: f32, pmax: f32, max_paso: f32) {
        // hacia su centro (BtlOpp_GetHalfHeightDiff)
        let medio = (self.opp_altura.unwrap_or(self.altura) - self.altura) * 0.5;
        let to = [self.opp[0] - self.pos[0], self.opp[1] - self.pos[1] + medio, self.opp[2] - self.pos[2]];
        let l = (to[0] * to[0] + to[1] * to[1] + to[2] * to[2]).raiz().max(1e-4);
        // la velocidad de acercamiento descuenta la del rival en la dirección en que va el luchador (pose +0x30)
        let h = (1.0 - self.dy * self.dy).max(0.0).raiz();
        let n = [self.mdir[0] * h, self.dy, self.mdir[1] * h];
        let vr = self.rival_propio;
        let eps = kmh(0.2);
        let v = if self.v > eps && (vr[0] * vr[0] + vr[1] * vr[1] + vr[2] * vr[2]).raiz() > eps {
            v - (n[0] * vr[0] + n[1] * vr[1] + n[2] * vr[2])
        } else {
            v
        };
        // distancia menos la mitad de cada radio (`radio_par`)
        let hueco = (l - self.radio_par * 0.5).max(0.0);
        let t = if v > 0.0001 { hueco / v } else { 1.0e6 };
        let k = if t > 2.0 { 1.0 } else { t * 0.5 };
        let obj = (k * PI / 2.0 * e.sx).clamp(-ymax, ymax);
        self.desvio[0] = acercar(self.desvio[0], obj, acel_y);
        // desvío positivo = a la derecha, que en el mundo del port es girar a menos (derecha = rumbo - pi/2)
        let meta = ang(atan2(to[0], to[2]) - self.desvio[0]);
        self.rumbo = ang(self.rumbo + ang(meta - self.rumbo).clamp(-max_paso, max_paso));
        let ny = (to[1] / l).clamp(-1.0, 1.0);
        let base = atan2(ny, (1.0 - ny * ny).max(0.0).raiz());
        let obj = (-k * PI / 2.0 * e.sy).clamp(-pmax, pmax);
        self.desvio[1] = acercar(self.desvio[1], obj, acel_p);
        let meta = ang(base + self.desvio[1]);
        let mut c = ang(self.cabeceo + ang(meta - self.cabeceo).clamp(-max_paso, max_paso));
        if t < 1.0 {
            c *= t;
        }
        self.cabeceo = c.clamp(-(PI / 2.0 - 0.01), PI / 2.0 - 0.01);
    }

    /// Acciones de ki blast (0xAE, 0xAF, 0xB0..0xB3).
    pub fn es_kiblast(&self) -> bool {
        matches!(self.accion, Accion::KiBlast | Accion::KiBlastCargado | Accion::KiBlastDash | Accion::KiBlastDashCargado
            | Accion::KiBlastSalto | Accion::KiBlastSaltoCargado)
            || (self.accion == Accion::AtaqueTabla && self.id == 0x95)
    }

    /// Cadena de los ki blasts cargados (0xAF, 0xB1, 0xB3): `prep` (preparación) -> `prep + 1` (carga,
    /// BtlAnim_AdvanceThen
    /// sin fundido) mientras BLAST siga mantenido: la carga +0xDEC es su progreso; al soltar (condición 91) o al
    /// acabarse -> `prep + 2`, que paga el ki del tipo que sale (BtlAnim_IsNew: BtlKiBlast_GetKiCost con la carga).
    fn cadena_cargado(&mut self, e: &Entrada, p: &Params, prep: usize) {
        if self.anim == prep {
            if self.termino() {
                self.anim_fundido(prep + 1, false, 0.0);
            }
        } else if self.anim == prep + 1 {
            self.kb_carga = self.progreso();
            if self.termino() || !e.blast {
                self.anim_fundido(prep + 2, false, 0.0);
                if let Some(k) = self.kb_tipo_actual() {
                    self.gastar_ki(p.kb_tipos[k as usize].ki, false);
                }
            }
        }
    }

    /// Acción 0x11 (caer, BtlAct_JumpAirHandler): el salto en su animación de caída 0x21.
    fn caer(&mut self) {
        self.accion = Accion::Salto;
        self.anim_fundido(0x21, true, 0.15);
        self.salto_lanzado = true;
        self.salto_dash = false;
        self.vuelo = false;
    }

    /// En el Torneo, solo aterriza en el ring (btl_act_d.c:989 y 1146).
    fn pisa(&self) -> bool {
        !crate::torneo::en_uso() || self.ring.fuera || self.cuerpo.suelo > crate::torneo::BORDE
    }

    /// Sin vuelo (BtlParam_CanFly: el bit 0x1000 de sus flags, sin la habilidad 0x36) y fuera del agua.
    fn sin_volar(&self) -> bool {
        self.no_vuela && !self.agua.hundido
    }

    /// BtlAct_GetIdleMotion: en el aire, 0x26, o 0x18B el que no vuela.
    fn reposo(&self) -> usize {
        if !self.vuelo {
            0
        } else if self.sin_volar() {
            0x18B
        } else {
            0x26
        }
    }

    /// El que no vuela, andando: 0x18B sin suelo, y dentro del agua `a` (btl_act_d.c:553 y 639).
    fn andar_sin_volar(&mut self, a: usize) {
        if !self.tick {
        } else if self.anim == 0x18B {
            if self.agua.hundido {
                self.pedir_anim(a, true, 0.15);
            }
        } else if self.sin_volar() && !self.cuerpo.en_suelo {
            self.pedir_anim(0x18B, true, 0.15);
        }
    }

    /// La carga y la guardia del que no vuela, en el aire: baja a 100 km/h (btl_act_c.c:733 y 829).
    fn hundirse_sin_volar(&mut self) {
        if self.vuelo && self.sin_volar() {
            self.vy_obj = Some((-kmh(100.0), kmh(100.0)));
        }
    }

    /// BtlMove_BeginRiseToOpponent: con el objetivo fijado, de cara al rival al instante y en vuelo (flags 0xE, 0x81)
    /// apuntando en vertical hacia él (BtlMove_AimVerticalAtOpponent: la velocidad que acaba a su altura, centro con
    /// centro, más la mitad de la suya). Una vez por cadena (flag 0x8A): vuelve a hacerlo cuando un golpe toca (los
    /// golpes y las guardias lo bajan) o tras una acción que no lo pide.
    fn empezar_hacia_rival(&mut self, yaw_rival: f32) {
        self.sube = true;
        if core::mem::replace(&mut self.subida, true) {
            return;
        }
        if self.fijado {
            let medio = (self.opp_altura.unwrap_or(self.altura) - self.altura) * 0.5;
            self.vy = vel_vertical(self.opp[1] - self.pos[1] + medio, self.rival_vel[1]);
            self.rumbo = yaw_rival;
            self.mdir = [sin(yaw_rival), cos(yaw_rival)];
            // held flag 0xE siempre (btl_char_move.c, BtlMove_BeginRiseToOpponent): el reposo del combo es 0x26 como en
            // la PS2 (t6/02); al volver a neutral a ras de suelo lo quita BtlAct_NeutralHandler
            self.vuelo = true;
        }
    }

    /// Remate de las listas de BtlDecide_Attack (src/battle/btl_act_h_b.c) por BtlParam_GetUnk8A(tipo): tipos 0 / 3 / 4
    /// (máscaras 0x400000 / 0x2000000 / 0x8000000): 0 / 1 -> 0x60, 2 / 3 -> 0x61, 4 / 5 -> 0x62, 6 / 7 -> 0x63, 8 / 9
    /// -> 0x66, 10 / 11 -> 0x64 con el flag 0x8F, si no 0x65; tipos 1 / 2 (0x800000 / 0x1000000): 0 / 1 -> 0x5E / 0x5F.
    /// Los impares van detrás de la acción 0x40 (`Some(true, remate)`); otro valor: sin remate (el grupo no pone nada).
    fn remate_lista(&self, p: &Params, tipo: usize) -> Option<(bool, u16)> {
        let v = p.remate_8a[if tipo >= 5 { 0 } else { tipo }];
        let previa = v & 1 != 0;
        match tipo {
            1 | 2 => match v {
                0 | 1 => Some((previa, if tipo == 1 { 0x5E } else { 0x5F })),
                _ => None,
            },
            _ => {
                let r = match v {
                    0 | 1 => 0x60,
                    2 | 3 => 0x61,
                    4 | 5 => 0x62,
                    6 | 7 => 0x63,
                    8 | 9 => 0x66,
                    10 | 11 => if self.remate_alt { 0x64 } else { 0x65 },
                    _ => return None,
                };
                Some((previa, r))
            }
        }
    }

    /// Lo que sale al acabar una acción previa (BtlAct_HasQueued -> BtlAct_GetQueued): la segunda previa, si la hay, o
    /// el ataque de tabla.
    fn siguiente_de_previa(&self) -> Pedido {
        if self.previa_sig != 0 {
            Pedido::Previa(self.previa_sig, 0, self.atk_cola)
        } else if self.atk_cola > COLA_TECNICA {
            Pedido::TecnicaRapida((self.atk_cola - COLA_TECNICA) as usize)
        } else {
            Pedido::AtaqueTabla(self.atk_cola)
        }
    }

    /// Velocidad propia de una actualización (pose->vel), en el port: la escalar sobre la dirección (con su parte
    /// vertical `dy`) más la vertical propia, como la avanza `integrar`.
    fn vel_actualizacion(&self) -> [f32; 3] {
        let h = (1.0 - self.dy * self.dy).max(0.0).raiz();
        [self.mdir[0] * self.v * h, self.dy * self.v + self.vy, self.mdir[1] * self.v * h]
    }

    /// BtlOpp_GetClosingTime (src/battle/btl_char_flag_opp.c): actualizaciones hasta encontrarse con el rival a la
    /// velocidad de ahora (la propia sobre la dirección al rival menos la suya); 0 encima de él; 1e7 si se aleja o no
    /// se acerca más deprisa que él (eps 0.001 del juego = 0.0001 en el port).
    fn tiempo_encuentro(&self) -> f32 {
        let d = [self.opp[0] - self.pos[0], self.opp[1] - self.pos[1], self.opp[2] - self.pos[2]];
        let dist = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).raiz();
        if dist < 0.0001 {
            return 0.0;
        }
        let dir = [d[0] / dist, d[1] / dist, d[2] / dist];
        let v = self.vel_actualizacion();
        let rapidez = v[0] * dir[0] + v[1] * dir[1] + v[2] * dir[2];
        if rapidez < 0.0 {
            return 10000000.0;
        }
        // velocidad del rival por actualización (rival_vel es por paso de 60 Hz)
        let ov = [self.rival_vel[0] * 2.0, self.rival_vel[1] * 2.0, self.rival_vel[2] * 2.0];
        let rel = rapidez - (ov[0] * dir[0] + ov[1] * dir[1] + ov[2] * dir[2]);
        if rel < 0.0001 {
            return 10000000.0;
        }
        dist / rel
    }

    /// BtlMove_CalcApproachPoint(chr, out, target, vel, ang, escala, plazo) (src/battle/btl_char_move.c): la posición
    /// prevista del rival (`plazo` actualizaciones de su velocidad por delante; el juego la corta contra el escenario y
    /// entre su techo y su suelo: el port solo la sube al suelo, con el mismo reparto en horizontal) y, en la dirección
    /// del luchador a ella con elevación `ang` (negativo = desde arriba), un punto a escala × vel + los dos radios (0.9
    /// en el port) de ella. Devuelve (punto, posición prevista). Sin la prueba del techo del escenario (el port no lo
    /// tiene en la batalla).
    fn punto_llegada(&self, vel: f32, ang: f32, escala: f32, plazo: f32) -> ([f32; 3], [f32; 3]) {
        let ov = [self.rival_vel[0] * 2.0, self.rival_vel[1] * 2.0, self.rival_vel[2] * 2.0];
        let o = self.opp;
        let mut t = [o[0] + ov[0] * plazo, o[1] + ov[1] * plazo, o[2] + ov[2] * plazo];
        // bajo el suelo (el juego: bottom < tgt.y, +Y abajo): se alarga en horizontal lo que se pasó y se deja en él
        let suelo = self.cuerpo.suelo;
        if t[1] < suelo {
            let h = [t[0] - o[0], t[1] - o[1], t[2] - o[2]];
            let l3 = (h[0] * h[0] + h[1] * h[1] + h[2] * h[2]).raiz();
            let lxz = (h[0] * h[0] + h[2] * h[2]).raiz();
            if lxz > 0.0001 && abs(h[1]) > 0.0001 {
                let k = (t[1] - suelo) / h[1];
                if k > 0.0 {
                    let m = (lxz * (1.0 - k) + l3 * k) / lxz;
                    t[0] = o[0] + h[0] * m;
                    t[2] = o[2] + h[2] * m;
                }
            }
            t[1] = suelo;
        }
        let dx = [t[0] - self.pos[0], t[2] - self.pos[2]];
        let l = (dx[0] * dx[0] + dx[1] * dx[1]).raiz();
        // dirección: horizontal hacia el punto por cos(ang) y -sin(ang) del juego hacia abajo (+Y abajo): en el port,
        // sin(ang) hacia arriba con el signo cambiado
        let d = if l > 0.001 {
            [dx[0] * cos(ang) / l, sin(ang), dx[1] * cos(ang) / l]
        } else {
            [0.0, sin(ang), cos(ang)]
        };
        let largo = escala * vel + self.radio_par;
        ([t[0] - d[0] * largo, t[1] - d[1] * largo, t[2] - d[2] * largo], t)
    }

    /// El pedido de una lista de remate: la 0x40 delante (con el remate detrás) o el remate solo.
    fn pedido_remate(l: (bool, u16)) -> Pedido {
        if l.0 { Pedido::PrevioRemate(l.1) } else { Pedido::Remate(l.1) }
    }

    /// Remate del combo que pide △ (condición 66) según el paso: BtlParam_GetUnk84((+0xD60 + 4) % 5), 0..4 ->
    /// 0x60, 0x61, 0x62, 0x63, 0x66; 5 -> 0x64 con el flag 0x8F, si no 0x65.
    fn remate_de_paso(&self, p: &Params) -> u16 {
        let mut n = (self.rush_paso + 4) % 5;
        if n >= 4 {
            n = 0;
        }
        match p.remate[n] {
            1 => 0x61,
            2 => 0x62,
            3 => 0x63,
            4 => 0x66,
            5 => {
                if self.remate_alt { 0x64 } else { 0x65 }
            }
            _ => 0x60,
        }
    }

    /// Paso de la animación en este cuadro (fotogramas): el normal (RITMO) o el que fija la acción (BtlAnim_SetStep,
    /// BtlAnim_SetDuration: paso = longitud / (segundos · 30) por actualización).
    ///
    /// El juego avanza el fotograma con `frame += step` (BtlAnim_Advance, btl_char_status_anim.c), con step = 2 por
    /// actualización de 30 Hz salvo que la acción lo cambie: SetStep(3) es 1.5 veces, no 3 (RITMO = 1 es el step 2).
    /// BtlAnim_SetObjRate (obj + 0xCB8, a 1.0 cada cuadro; ×2 / ×3 contra los gigantes) no entra en ese avance: no
    /// cambia el ritmo del fotograma de juego (golpes, progreso, eventos). Hasta el 17-12-2026 el port lo tomaba como
    /// velocidad y además leía SetStep(3) como triple: los ataques de tabla iban al doble, el ataque desvanecido, el
    /// combo rápido y el automático al triple y el golpe del dash circular al doble.
    fn paso_anim(&self, p: &Params) -> f32 {
        let dur = |s: f32| if self.largo > 0.0 { self.largo / (s * 60.0) } else { RITMO };
        let r = p.tasa_carga(self.medidor);
        match (self.accion, self.anim) {
            (Accion::Transformacion, 0x177..=0x179 | 0x18F..=0x191) if self.tr_esperas == [0; 2] && self.cambio_en_su_sitio() => RITMO * RITMO_FORMA,
            // preparación de golpes cargados y remates: BtlAct_SetChargeAnimStep (paso = ritmo × 2 por actualización)
            // golpe cargado a tope (0x4D..0x52, BtlAct_SmashFullHandler): preparación al paso normal, carga en 0.2 s
            (Accion::Smash, 0x4A | 0x4D | 0x50 | 0x53 | 0x56 | 0x59) if self.smash_total => RITMO,
            (Accion::Smash, 0x4B | 0x4E | 0x51 | 0x54 | 0x57 | 0x5A) if self.smash_total => dur(0.2),
            (Accion::Smash, 0x4A | 0x4D | 0x50 | 0x53 | 0x56 | 0x59) => r,
            (Accion::Remate, 0x41 | 0x44 | 0x47 | 0x56 | 0x59 | 0x90 | 0x199) => r,
            (Accion::Remate, 0x42 | 0x45 | 0x48 | 0x57 | 0x5A | 0x91 | 0x19A) => r,
            (Accion::PatadaDash, 0x6C) => RITMO,
            // carga del golpe cargado: BtlAct_SetChargeAnimDuration (max(1.5 / ritmo, 0.75) s)
            (Accion::Smash, 0x4B | 0x4E | 0x51 | 0x54 | 0x57 | 0x5A) => dur((1.5 / r).max(0.75)),
            (Accion::DashSmash, 0x5D | 0x60 | 0x63 | 0x66 | 0x69) => dur((1.5 / r).max(0.75)),
            // final del remate 0x66: 0.5 s
            (Accion::Remate, 0x19C) => dur(0.5),
            // parada del dash circular: BtlAnim_SetDuration(0.3) (los golpes 0x6B..0x6F: SetObjRate(2), paso normal)
            (Accion::DashCircular, 0x1A) => dur(0.3),
            (Accion::DashPersecucion, 0x25) => dur(0.1), // BtlAnim_SetDuration(0.1)
            (Accion::Onda42, _) => dur(25.0 / 30.0),
            (Accion::DashZ, 0xC) => dur(0.05), // BtlAnim_SetDuration(0.05)
            // combo rápido: 0x3C..0x3F con BtlAnim_SetStep(3) (1.5 veces; el SetObjRate(2) no cuenta); 0x40 con
            // SetStep(3) hasta su evento de golpe (BtlObjAnim_QueryEvent(obj, 1, 0, 0)) y después el paso normal
            // golpe del intercambio del choque C (BtlAct_ClashExchangeHandler): quieto durante la espera y después
            // BtlAnim_SetDuration(0.5 / 0.4 / 0.3 s por nivel)
            (Accion::ChoqueIntercambio, 0x3B | 0x40 | 0x4C | 0x4F) => {
                let (espera, d) = self.tiempos_intercambio();
                if self.choque.espera < espera { 0.0 } else { dur(d) }
            }
            // BtlAnim_Advance(chr, 1) en el reposo del combo: quieto mientras dura el fundido
            (Accion::Rush, 0 | 0x26) => 0.0,
            (Accion::RushRapido, 0x3C..=0x3F) => RITMO * 1.5,
            // BtlAct_RushAutoHandler: BtlAnim_SetStep(3.0) en 0x37..0x3A y 0x3C..0x3F; 0x40 a velocidad normal
            (Accion::RushAuto45, 0x37..=0x3A | 0x3C..=0x3F) => RITMO * 1.5,
            // BtlAct_SmashVanishHandler: el golpe 0x61 / 0x64 / 0x67 / 0x6A lleva SetObjRate(3.0): paso normal
            (Accion::RushRapido, 0x40) if self.golpe.is_some_and(|(a, fr)| a == 0x40 && self.f < fr) => RITMO * 1.5,
            // BtlAct_AttackHandler: BtlAnim_SetObjRate(2) en cada cuadro; las partes que no son la última, además
            // BtlAnim_SetStep(ritmo × 2)
            // manejadores propios: BtlAct_AttackDashHandler (0x197 al paso normal, golpe 0x198 en 0.3 s),
            // BtlAct_AttackVolleyDashHandler (0x2D / 0x19 normal, golpe 0x1A en 0.3 s), BtlAct_KiVolley95 (0x71 / 0x72
            // en 0.1 s cada una)
            (Accion::AtaqueTabla, 0x198 | 0x1A) if matches!(self.id, 0x92 | 0x9B | 0xAB | 0x99) => dur(0.3),
            (Accion::AtaqueTabla, 0x71 | 0x72) if self.id == 0x95 => dur(0.1),
            (Accion::AtaqueTabla, _) if matches!(self.id, 0x92 | 0x9B | 0xAB | 0x99 | 0x95) => RITMO,
            // las partes que no son la última: SetStep(ritmo × 2) = ritmo × RITMO; la última, el paso normal
            (Accion::AtaqueTabla, _) => {
                if self.atk_parte + 1 < self.atk.partes { RITMO * self.atk.ritmo } else { RITMO }
            }
            // formas rápidas (0x115..0x11A, 0x127, 0x128): el inicio en 0.1 s y el disparo hasta su evento también
            // (BtlSuper_FitAnimToEvent), y después al paso normal (t55)
            (Accion::Tecnica, a) if self.tec_rapida => {
                let r = self.tec_ranura.clamp(2, 4);
                match a.wrapping_sub(0x105 + (r - 2) * 0x22) {
                    0 => dur(0.1),
                    2 if p.tec[r - 2].tipo == 8 => dur(0.1),
                    2 | 4 => match self.disparo {
                        Some((id, ev, _)) if id == a => {
                            if ev - 2.0 < self.f_act { RITMO } else { (ev / 3.0).min(ev - self.f_act) * 0.5 }
                        }
                        _ => dur(0.1),
                    },
                    _ => RITMO,
                }
            }
            _ => RITMO,
        }
    }

    /// El tiempo del resto está parado: durante una transformación el juego levanta cada cuadro el hit-stop de nivel 2
    /// (flag 0x125, BtlActChange_SetFlags): BtlChars_UpdateFreeze congela a los demás luchadores, los efectos de tipo 0
    /// (ki blasts en vuelo) se paran con BtlScene_IsAnyCharStopped y las barras no cambian (BtlAct_UpdateGauges).
    /// Mientras se carga el modelo nuevo además se para el reloj de la batalla (BtlChars_IsTimeStopped).
    pub fn tiempo_parado(&self) -> bool {
        // también las habilidades cinemáticas (atributo 0x40000: BtlAct_SkillBasic levanta 0x125 en cada cuadro)
        matches!(self.accion, Accion::Transformacion | Accion::Relevo) || (self.accion == Accion::Habilidad && self.hab_cine)
            // perder el choque de rayos (BtlAct_ClashLostHandler: 0x125 en cada cuadro)
            || self.accion == Accion::ChoquePierde
            // preparación y carga del golpe cargado a tope (BtlAct_SmashFullHandler: 0x125 en cada cuadro)
            || (self.accion == Accion::Smash && self.smash_total
                && matches!(self.anim, 0x4A | 0x4B | 0x4D | 0x4E | 0x50 | 0x51 | 0x53 | 0x54 | 0x56 | 0x57 | 0x59 | 0x5A))
    }

    /// Tiempo de la cámara de la técnica de rush (EftCam_Update con el dueño en una técnica:
    /// BtlCharApi_GetChargedUnkC78
    /// = fotograma actual + los pasos anteriores, cada uno su último fotograma + 1) y su ranura; None fuera de la
    /// secuencia (el juego arranca la cámara cuando el rush conecta, EftRushShot_StartCam).
    pub fn tiempo_camara_rush(&self) -> Option<(usize, f32)> {
        if self.accion == Accion::Tecnica && self.fase == Fase::Secuencia {
            Some((self.tec_ranura, self.seq_t0 + self.f.min(self.largo)))
        } else {
            None
        }
    }

    /// Punto y rumbo a los que se ancla la cámara de la técnica de rush: el objeto del atacante sin la traslación
    /// horizontal de la raíz de la animación. En este árbol es la referencia de la pareja de `colocar_secuencia`
    /// (`seq_base` / `seq_yaw`), con la altura actual del atacante (como hacía la llamada original del amigo).
    pub fn base_camara_rush(&self) -> ([f32; 3], f32) {
        ([self.seq_base[0], self.pos[1], self.seq_base[2]], self.seq_yaw)
    }

    /// BtlChange_RequestChara con el mismo personaje (BtlAct_SetFormCurrent): el modelo con la ropa rota, del rival y propio, que hay
    /// que ir leyendo. En la secuencia de un rush, el paso que la rompe; al perder un choque de rayos o recibir una Ultimate que
    /// remata (0x104), desde el principio; en las que se quedan con 1 de vida (flag 0x2000), mientras cargan.
    pub fn pide_ropa(&self, p: &Params) -> [bool; 2] {
        let pide = match self.accion {
            Accion::ChoquePierde => [false, true],
            Accion::Tecnica => {
                let t = &p.tec[self.tec_ranura.clamp(2, 4) - 2];
                match self.fase {
                    Fase::Secuencia => {
                        let nivel = self.anim as i32 - (0x105 + (self.tec_ranura as i32 - 2) * 0x22 + 0x17);
                        // from the start of the sequence, so that the card has had time; with a partner to read as well, only when it's due
                        let ya = if t.partner.is_none() { nivel <= t.paso_ropa } else { nivel == t.paso_ropa };
                        [t.flags & 0x80000 != 0 && ya, t.flags & 0x2000 != 0 && nivel == t.pasos - 1]
                    }
                    // an Ultimate that will tear the other's clothes: from the moment it starts. When it hit, the other stayed frozen in the 0x172 until
                    // the model had been read (up to 3 s with the card of a PSP)
                    Fase::Inicio | Fase::Carga => [t.remata(), matches!(t.tipo, 0 | 7) && t.flags & 0x2000 != 0],
                    _ => [t.remata(), false],
                }
            }
            _ => [false; 2],
        };
        [0, 1].map(|i| pide[i] && !self.ropa_rota[i])
    }

    /// Flag 0xAB: la Ultimate que recibe lo remata, y en la actualización siguiente entra en 0x104 (BtlAct_CheckForced).
    pub fn rematar(&mut self) {
        self.forzado = Some(Pedido::Choque(0x104));
    }

    /// Partner de la secuencia (graficos/partner.rs): la ranura de la técnica mientras el pedido de carga sigue
    /// pendiente (BtlChange_RequestObject sin BtlChange_IsLoadedFor).
    pub fn partner_pide(&self) -> Option<usize> {
        (self.partner_pedido && !self.partner_listo && self.en_secuencia()).then_some(self.tec_ranura)
    }

    /// El bucle principal ya intentó cargar el partner (con o sin éxito: la secuencia sigue igual).
    pub fn partner_cargado(&mut self) {
        self.partner_listo = true;
    }

    /// Animación del modelo del partner (0..7) y su fotograma, mientras dura la secuencia que lo pidió.
    pub fn partner_anim(&self) -> Option<(usize, f32)> {
        if !(self.partner_pedido && self.en_secuencia()) {
            return None;
        }
        self.partner_anim.map(|a| (a, self.partner_f))
    }

    /// BtlPartner_Release.
    fn soltar_partner(&mut self) {
        self.partner_pedido = false;
        self.partner_listo = false;
        self.partner_anim = None;
    }

    /// BtlChars_IsTimeStopped: la palabra de tiempo parado de la transformación (BtlChange_Update) está puesta desde
    /// el final de la 2.ª actualización de la acción (la que pide el modelo, actionFrame == 1) hasta el cuadro en que
    /// el cierre ve su animación nueva (BtlChange_SetDone); se borra al cuadro siguiente (btl_act_h.c). Con ella la
    /// cámara no interpola (ChrCam_GetRate: ritmo 1) y no hay balanceo (ChrCam_GetBob).
    /// Acciones que levantan el flag 0xD5 en cada cuadro (BtlAct_RushHandler, SmashChargeHandler, RushFinishHandler,
    /// FlyingKickHandler, LiftStrikeHandler, GrabDash, GuardHandler, KiBlastHandler, StepInHandler, RushRapidHandler;
    /// en las técnicas, BtlSuper_SetFiringFlags de los rayos menos la pose de la Ultimate y BtlSuper_SetRushFlags de la
    /// secuencia):
    /// la cámara fija mantiene su lado.
    fn lado_fijo_camara(&self) -> bool {
        match self.accion {
            Accion::Rush | Accion::Smash | Accion::Remate | Accion::PatadaDash | Accion::Picado | Accion::Agarre
            | Accion::Guardia | Accion::KiBlast | Accion::KiBlastCargado | Accion::PasoAdelante => true,
            // 0xB2 / 0xB3 levantan 0xD5; 0xB0 / 0xB1 no (levantan 0xCA, como el dash)
            Accion::KiBlastSalto | Accion::KiBlastSaltoCargado => true,
            Accion::GolpeCircular => true, // BtlAct_Action6Bto6F levanta 0xD5
            Accion::Postura67 => true,     // BtlAct_Action67to69 levanta 0xD5
            Accion::Contra6A | Accion::Onda42 => true, // BtlAct_Action6A / BtlAct_Action42 levantan 0xD5
            Accion::AtaqueTabla => true,   // BtlAct_AttackHandler levanta 0xD5
            Accion::RushRapido => true,    // BtlAct_RushRapidHandler levanta 0xD5 (fase 1)
            Accion::PrevioRemate => true,  // BtlAct_Action40 levanta 0xD5
            // 0xCA repelido: las acciones de daño levantan 0xD5 en cada cuadro (BtlActB_SetReactionFlags)
            Accion::Repelido => true,
            // las demás que lo llevan en las trazas de la PS2 (Scripts/laboratorio_ps2, columna de flags): 0x53..0x57, 0x45,
            // 0x41, 0x3A, 0x3F y 0x39
            Accion::DashSmash | Accion::RushAuto45 | Accion::Vaiven41 | Accion::Girar3A | Accion::DesvioPaso
            | Accion::ZCounter39 => true,
            // reacciones: todas (BtlActB_SetReactionFlags) menos salir volando 0xD7, tumbado, levantarse, recuperarse en el aire
            // y agarrado
            Accion::Reaccion => !matches!(self.reac_id, 0xB | 0xB8 | 0xB9 | 0xBC | 0xBF | 0xD7 | 0xD8 | 0xE1..=0xE6),
            // los rayos (BtlSuper_SetFiringFlags en todas sus fases menos la pose) y la secuencia de los rush
            Accion::Tecnica => self.fase == Fase::Secuencia || (self.fase != Fase::Pose && self.cam_tec_rayo),
            _ => false,
        }
    }

    /// BtlMember_SpendKi (0x1CEC40): en Max Power solo pagan los gastos forzados (técnicas); cualquier gasto pagado vacía la barra
    /// de Max Power (por eso una técnica termina el modo). Devuelve true si el ki se acabó.
    fn gastar_ki(&mut self, c: f32, forzado: bool) -> bool {
        if self.potenciado && !forzado {
            return false;
        }
        self.max_power = 0;
        self.ki -= c;
        if self.ki < 0.0 {
            self.ki = 0.0;
            return true;
        }
        false
    }

    /// Un cuadro de 60 Hz.
    /// Primera parte del cuadro: la actualización de 30 Hz, el flag del golpe recién conectado y el avance de la
    /// animación. El bucle principal la llama antes de `paso` para posar el modelo en el fotograma nuevo y probar el
    /// contacto con los volúmenes antes del bloque del golpe (en el juego la prueba va después de posar, en el mismo
    /// cuadro); si nadie la ha llamado, `paso` la hace (el simulador).
    #[inline(never)]
    pub fn avanzar_anim(&mut self, p: &Params) {
        self.tick = !self.tick;
        if self.congelado {
            self.anim_avanzada = true;
            return;
        }
        if self.tick {
            self.efe.llegan_flags();
        }
        self.golpe_nuevo = false;
        let recien = core::mem::take(&mut self.anim_recien);
        if self.tick || recien {
            self.f_act = if recien { 0.0 } else { self.f };
        }
        self.f_ant = if recien { 0.0 } else { self.f };
        if self.retener > 0 {
            self.retener -= 1;
        } else {
            if recien {
                // su primer medio paso se dio antes de abrirla, con el largo de la anterior: en las que llevan
                // BtlAnim_SetDuration salía corto (t12/08: la carga del golpe a tope, 7 actualizaciones en vez de 6)
                self.f = self.paso_anim(p);
            }
            self.f += self.paso_anim(p);
        }
        // BtlAnim_AdvanceLoop: al llegar al final (−0.1) vuelve al fotograma 0, sin el resto
        if self.bucle && !self.tick && self.largo > 0.0 && self.f >= self.largo - 0.1 {
            self.f = 0.0;
        }
        self.anim_avanzada = true;
    }

    /// El paso de un luchador quieto (BtlChar_IsFrozen): BtlInput_Sample no corre y al soltarse compara el mando con el
    /// último que leyó, así que un botón pulsado mientras tanto vale si sigue pulsado.
    fn esperar_quieto(&mut self, e: &Entrada) {
        // gBtlChars->frame sigue contando con un luchador quieto (BtlChars_UpdateInput solo mira la parada del cambio de
        // luchador; t39/02, t41/02)
        if self.tick {
            self.cuadro = self.cuadro.wrapping_add(1);
        }
        self.evento = None;
        self.contacto = None;
        self.tr_fx = 0;
        self.fx_brillo = false;
        self.golpe_nuevo = false;
        let q = self.ent_pend;
        self.ent_pend = Entrada {
            dash: false,
            guardia: false,
            carga: false,
            subir: false,
            bajar: false,
            rush: false,
            blast: false,
            blast_p: e.blast && (e.blast_p || q.blast_p),
            fijar_p: e.fijar_p,
            transformar_p: e.transformar_p,
            fusion_p: e.fusion_p,
            relevo_p: e.relevo_p,
            camara_p: e.camara_p,
            miembro: 0,
            ..*e
        };
    }

    /// El nivel de parada que dejó puesto su última actualización para BtlChars_UpdateFreeze: 2 con el flag 0x125, 1
    /// con el 0x126. En las técnicas, BtlSuper_RequestHitStop (btl_act_f.c:189): nivel 2 en la pose de la Ultimate, el
    /// principio y la carga de los rayos (y de los rush), y 1 en el disparo hasta su evento (0x400); nada en las
    /// cargables (0x10F..0x111) ni en las formas rápidas (0x115..0x11A).
    pub fn nivel_parada(&self, p: &Params) -> u8 {
        if self.tiempo_parado() {
            return 2;
        }
        if self.accion != Accion::Tecnica {
            return 0;
        }
        let tipo = p.tec[self.tec_ranura.clamp(2, 4) - 2].tipo;
        match self.fase {
            Fase::Pose => 2,
            _ if self.tec_rapida || tipo == 2 => 0,
            Fase::Carga if tipo == 9 && self.tec_etapa == 4 => 1,
            Fase::Inicio | Fase::Carga | Fase::RushPrep => 2,
            // BtlAct_SuperLongBeamHandler: nivel 1 en todo el disparo y su bucle
            Fase::Disparo | Fase::Rayo if tipo == 1 => 1,
            Fase::Disparo => {
                // BtlAct_SuperWarpBeamHandler (tipo 9) para hasta 4 fotogramas antes
                let resta = if tipo == 9 { 4.0 } else { 0.0 };
                self.disparo.is_some_and(|(a, fr, _)| a == self.anim && self.f < fr - resta) as u8
            }
            _ => 0,
        }
    }

    /// Flag 0x12A: mientras lo levanta, el otro luchador no se dibuja (BtlSuper_RequestHitStop con el nivel 2,
    /// BtlActChange_SetFlags, BtlAct_SmashFullHandler y las habilidades con cinemática; el que pierde el choque de
    /// rayos solo levanta el 0x125).
    pub fn oculta_al_otro(&self, p: &Params) -> bool {
        self.accion != Accion::ChoquePierde && self.nivel_parada(p) == 2
    }

    /// El flag 0x127 (BtlSuper_SetFiringFlags, en cada actualización de las técnicas que disparan): el nivel 1 del otro
    /// no lo para.
    pub fn exento_parada(&self, p: &Params) -> bool {
        self.accion == Accion::Tecnica && !self.tec_rapida && p.tec[self.tec_ranura.clamp(2, 4) - 2].dispara()
            && matches!(self.fase, Fase::Inicio | Fase::Carga | Fase::Disparo | Fase::Rayo | Fase::Rayo2
                | Fase::Final)
    }

    fn propio_paso(&self) -> [f32; 3] {
        [self.libre[0] - self.pos_ini[0], self.libre[1] - self.pos_ini[1], self.libre[2] - self.pos_ini[2]]
    }

    /// Lo que se movió por su propia acción en la última actualización (pose +0x30), al acabarla.
    pub fn propio(&self) -> [f32; 3] {
        let q = self.propio_paso();
        [self.propio_1[0] + q[0], self.propio_1[1] + q[1], self.propio_1[2] + q[2]]
    }

    /// Está en el segundo paso de una actualización del juego (30 Hz): la próxima empieza cuando es falso.
    pub fn en_tick(&self) -> bool {
        self.tick
    }

    /// Acción del juego en curso (para la traza de `guion.rs`), velocidad y velocidad vertical.
    pub fn estado_traza(&self) -> (u16, f32, f32) {
        (self.id, self.v, self.vy)
    }

    /// La acción del juego en curso: `id` solo se pone en las que tienen variantes.
    #[inline(never)]
    pub fn id_sonido(&self) -> u16 {
        use Accion as A;
        match self.accion {
            A::Neutral => 0xB,
            A::Andar => 0xD,
            A::AndarCerca => 0xE,
            A::Dash => 0xF,
            A::Salto => if self.anim == 0x1F { 0x10 } else { 0x11 },
            A::Subir => if self.anim == 0x18C { 0x16 } else { 0x14 },
            A::Bajar => 0x15,
            A::SubidaRapida => 0x17,
            A::BajadaRapida => 0x18,
            A::DashPersecucion => 0x34,
            A::DashZ => 0x35,
            A::Buscar => 0x36,
            A::Carga => 0x37,
            A::Guardia => 0x38,
            A::ZCounter39 => 0x39,
            // las previas de un ataque de tabla, que dejan en `id` el de la acción anterior (t10/05)
            A::DesvAtaque => 0x2B,
            A::AparecerDetras => 0x2D,
            A::AparecerDelante => 0x2E,
            A::CarreraPrevia => 0x31,
            A::SaltoAtras => 0x32,
            A::Desviar3C => 0x3C,
            A::PrevioRemate => 0x40,
            A::Vaiven41 => 0x41,
            A::Postura67 => self.postura,
            A::Onda42 => 0x42,
            A::Burla => 0x43,
            A::Rush => 0x44,
            A::RushAuto45 => 0x45,
            A::RushRapido => 0x46,
            A::PatadaDash => 0x58,
            A::Picado => 0x59,
            A::Contra6A => 0x6A,
            A::KiBlast => 0xAE,
            A::KiBlastCargado => 0xAF,
            A::KiBlastDash => 0xB0,
            A::KiBlastDashCargado => 0xB1,
            A::KiBlastSalto => 0xB2,
            A::KiBlastSaltoCargado => 0xB3,
            A::Agarre => match self.anim {
                0x96 | 0x98 | 0x99 => if self.estampa { 0xBB } else { 0xB7 },
                0x188 | 0x18A => 0xB9,
                _ => self.id,
            },
            A::Arrastre => 0xBE,
            A::Repelido => 0xCA,
            A::Transformacion => self.cambio.c.accion,
            A::Relevo => 0xF3 + self.relevo.fase as u16,
            A::ChoqueGolpes => 0xFA,
            A::ChoqueDesv => 0xFB,
            A::ChoqueIntercambio => 0xFC,
            A::Tecnica => 0x103,
            A::ChoquePierde => 0x104,
            _ => self.id,
        }
    }

    /// BtlFx_HandleEvent1: con el flag 0x80000 del ataque, la chispa y el sonido salen con el primer evento de golpe de la
    /// animación. Su registro, si ha saltado entre los fotogramas `f0` y `f`.
    pub fn chispa_de_evento(&self, p: &Params, f0: f32, f: f32) -> Option<AtkRec> {
        let (_, g) = self.golpe.filter(|g| g.0 == self.anim)?;
        p.registro(self.id_ataque()).filter(|r| r.flags & 0x80000 != 0 && self.es_golpe() && g > f0 && g <= f)
    }

    /// Flag 0x60 (la ventana de golpe ya tocó) sin el 0x5C (esquivado o sin efecto): BtlFx_PlaySwingSound.
    pub fn ya_toco(&self) -> bool {
        // en los rushes del Sonic Sway (0x45) el 0x5C solo dura una actualización (t4/02)
        self.ventana_hecha && (!self.parado || self.detenido || self.id_sonido() == 0x45)
    }

    /// Lo que los sonidos miran de este luchador (combate/sonidos.rs), con `p` sus parámetros. Los eventos, la
    /// animación, los nodos y lo que falta los pone el bucle principal.
    #[inline(never)]
    pub fn vista_sonido(&self, p: &Params) -> crate::sonidos::Vista {
        let ranura = if self.en_accion_fx() { self.ranura_fx() as i8 } else { -1 };
        let r = p.registro(self.id_ataque());
        let kb = if self.es_kiblast() { self.kb_tipo_actual() } else { None };
        crate::sonidos::Vista {
            id: self.id_sonido(),
            entradas: self.entradas,
            anim_n: self.anim_n,
            cambio: if self.accion == Accion::Transformacion { self.cambio.c.tipo } else { 0 },
            vuelo: self.vuelo,
            fijado: self.fijado,
            cerca: self.cerca_flag,
            congelado: self.congelado,
            muerto: false,
            agua: self.agua,
            recolocado: self.sostener_cam > 0,
            unk0: p.unk0 as u32,
            flags: p.flags,
            tamano: p.unk2,
            silbido: r.map_or(0, |r| r.sonido),
            voz: r.map_or(0, |r| r.voz),
            carga: self.carga_n,
            ranura,
            flags_tec: if ranura >= 2 { p.tec[(ranura as usize - 2).min(2)].flags } else { 0 },
            rapida: self.tec_rapida,
            secuencia: self.en_secuencia(),
            tec_cargada: self.tec_9c && self.accion == Accion::Tecnica
                && p.tec[self.tec_ranura.clamp(2, 4) - 2].tipo != 2,
            carga_tec: if self.accion == Accion::Tecnica { self.tec_carga } else { 0.0 },
            mudo: self.accion == Accion::ChoqueGolpes || r.is_some_and(|r| r.flags & 0x400 != 0)
                && matches!(self.accion, Accion::Agarre),
            ki_blast: kb.map_or(-1, |k| p.kb_tipos[(k as usize).min(KB_TIPOS - 1)].tipo as i8),
            acierto: self.choque.e58 >= 0,
            ..Default::default()
        }
    }

    /// El juego lee el mando una vez por actualización (BtlChars_SampleInput): los dos pasos ven lo del primero. Un
    /// botón pulsado en el segundo no se pierde aunque se suelte antes del siguiente.
    fn muestrear(&mut self, e: &Entrada) -> Entrada {
        if self.tick {
            let q = core::mem::take(&mut self.ent_pend);
            self.ent = Entrada {
                dash: e.dash || q.dash,
                guardia: e.guardia || q.guardia,
                carga: e.carga || q.carga,
                subir: e.subir || q.subir,
                bajar: e.bajar || q.bajar,
                rush: e.rush || q.rush,
                blast: e.blast || q.blast,
                blast_p: e.blast_p || q.blast_p,
                fijar_p: e.fijar_p || q.fijar_p,
                transformar_p: e.transformar_p || q.transformar_p,
                fusion_p: e.fusion_p || q.fusion_p,
                relevo_p: e.relevo_p || q.relevo_p,
                camara_p: e.camara_p || q.camara_p,
                ..*e
            };
            // ChrCam_UpdateInput (btl_char_cam_modes.c:446)
            if self.ent.camara_p {
                self.cam.distancia = (self.cam.distancia + 1) % 3;
            }
            self.ent
        } else {
            let a = self.ent;
            self.ent_pend = Entrada {
                dash: e.dash && !a.dash,
                guardia: e.guardia && !a.guardia,
                carga: e.carga && !a.carga,
                subir: e.subir && !a.subir,
                bajar: e.bajar && !a.bajar,
                rush: e.rush && !a.rush,
                blast: e.blast && !a.blast,
                sx: 0.0,
                sy: 0.0,
                ..*e
            };
            Entrada { blast_p: false, fijar_p: false, transformar_p: false, fusion_p: false, relevo_p: false, camara_p: false, ..a }
        }
    }

    #[inline(never)]
    pub fn paso(&mut self, e: &Entrada, p: &Params) {
        // ---- avance de la animación (si el bucle principal no lo ha hecho ya)
        if !self.anim_avanzada {
            self.avanzar_anim(p);
        }
        self.anim_avanzada = false;
        self.tec_flags_a = [p.tec[0].flags_a, p.tec[1].flags_a, p.tec[2].flags_a];
        if self.congelado {
            self.esperar_quieto(e);
            return;
        }
        let muestra = self.muestrear(e);
        let e = &muestra;
        let anim_n0 = self.anim_n;
        let f0 = self.f_ant;
        // desplazamiento real del paso anterior (pose +0x40 / unk40: lo que de verdad se movió, con los empujes)
        let d = [self.pos[0] - self.pos_ini[0], self.pos[1] - self.pos_ini[1], self.pos[2] - self.pos_ini[2]];
        self.mov_real = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).raiz();
        if !self.tick {
            // (`tick` es aún el del paso anterior: empieza una actualización)
            let aire = !self.vuelo && !self.cuerpo.en_suelo;
            self.sin_suelo = if aire { self.sin_suelo.saturating_add(1) } else { 0 };
        }
        if !self.tick {
            // BtlAct_UpdateTimers con el flag 0x8B: el que sostiene sube con el sujeto que el suelo empujó (chr + 0xF30)
            let d = core::mem::take(&mut self.empujon);
            if self.en_secuencia() {
                self.seq_alza = core::array::from_fn(|k| self.seq_alza[k] + d[k]);
            } else if self.sostiene() {
                self.pos = core::array::from_fn(|k| self.pos[k] + d[k]);
            }
        }
        if self.tick {
            self.propio_1 = self.propio_paso(); // (`tick` es aún el del paso anterior: el primero de la actualización)
        }
        if !self.tick {
            self.giro_resto = None; // (`tick` es aún el del paso anterior: empieza una actualización)
        }
        if !self.tick && self.agua.hundido && self.accion != Accion::Reaccion {
            // hundido, todas las acciones levantan el held flag 0xE en su fase 1; pisando el fondo lo bajan (0xF), menos
            // el dash y el salto, que pasa a neutral (btl_act_d.c:810 y 1030)
            self.vuelo |= !self.cuerpo.en_suelo || matches!(self.accion, Accion::Dash | Accion::Salto);
            if self.accion == Accion::Salto {
                self.accion = Accion::Neutral;
                self.vy_obj = None;
            }
        }
        self.no_vuela = p.flags & 0x1000 != 0;
        if !self.tick && self.ring.borde && matches!(self.accion, Accion::Dash | Accion::Salto) {
            // sujeto al borde del ring: el dash y el salto, en vuelo, y el salto pasa a neutral (btl_act_d.c:813 y 1024)
            self.vuelo = true;
            if self.accion == Accion::Salto {
                self.accion = Accion::Neutral;
                self.vy_obj = None;
            }
        }
        self.pos_ini = self.pos;
        self.orbita = None;
        self.marcas.set(0);
        self.entradas_defensa(e, p);
        let mut ev_hecho = None;
        if self.accion == Accion::Reaccion {
            // reacción a un golpe del oponente con IA: la mueve rival::Rival (main.rs, `colocar_reaccion`); sin
            // decisión, movimiento ni golpes. Los ki blasts ya disparados siguen volando
            self.evento = None;
            self.contacto = None;
            // BtlInput_Sample corre también en las reacciones: las cuentas de los botones no se paran
            let ev = self.historial(e);
            // 0xE6 pasado el 40 % (BtlAct_ActionE6 fase 2: BtlDecide_Main 0x81C68, Attack 0xF): con una de sus órdenes
            // la decisión de este paso es ya la de neutral; andar (la dirección sola) no la corta (t14/07)
            let orden = ev.rush_toque || ev.rush_mantener6 || ev.blast_toque || ev.blast_mantener6 || ev.dash_carga
                || ev.subir_toque2 || ev.bajar_toque2 || e.guardia || (e.dash && !e.carga);
            if !(self.tick && self.e6_decide && orden) {
                self.mover_proyectiles();
                return;
            }
            self.e6_decide = false;
            self.yaw_e6 = self.yaw;
            self.retomar(self.pos, self.rumbo_e6, false);
            self.recuperado = true;
            ev_hecho = Some(ev);
        }
        // ---- geometría respecto al rival
        let dx = self.opp[0] - self.pos[0];
        let dz = self.opp[2] - self.pos[2];
        let dist = (dx * dx + dz * dz).raiz().max(1e-3);
        let fw_rival = [dx / dist, dz / dist];
        // adelante = hacia el rival con el objetivo fijado; si no, hacia donde mira la cámara. `fw` / `rt` sirven para
        // lo que el juego mide respecto a la línea con el rival (pasos, andar cerca, desvanecimientos)
        let cy = self.cam.yaw();
        let fw_cam = [sin(cy), cos(cy)];
        let rt_cam = [-fw_cam[1], fw_cam[0]]; // derecha en pantalla
        let fw = if self.fijado { fw_rival } else { fw_cam };
        let rt = [-fw[1], fw[0]];
        let yaw_rival = if self.fijado { atan2(fw[0], fw[1]) } else { self.yaw };
        let hay_dir = e.sx * e.sx + e.sy * e.sy > 0.04;
        // dirección del stick respecto a la cámara (BtlMove_TurnYaw / BtlMove_SetDirection modo 0: atan2(x, -y) +
        // chr->camYaw), con o sin objetivo fijado
        let mut dir = [fw_cam[0] * -e.sy + rt_cam[0] * e.sx, fw_cam[1] * -e.sy + rt_cam[1] * e.sx];
        let l = (dir[0] * dir[0] + dir[1] * dir[1]).raiz();
        if l > 1e-3 {
            dir = [dir[0] / l, dir[1] / l];
        }
        let largo_stick = l.min(1.0);
        let rumbo_stick = if hay_dir { atan2(dir[0], dir[1]) } else { self.rumbo };
        // flag 0x13 (BtlChar_UpdateLockOn, src/battle/btl_char_flag.c): distancia al rival (BtlOpp_GetDistance) menor
        // que BtlChar_GetSpacing(chr, 0) = altura propia + la del rival + 30, en unidades del juego (los 40 de cuando
        // ya está puesto no llegan a usarse: UpdateLockOn lo baja antes de medir; en la PS2 se entra y se sale en la
        // misma distancia, ps2_trazas t8/02 y t8/04). No se evalúa con los flags 0x1B (transformación, secuencia de
        // rush, búsqueda 0x36), 0x93 ni 0xB2 (el rival desvanecido en su teletransporte)
        if !matches!(self.accion, Accion::Transformacion | Accion::Relevo | Accion::Buscar)
            && !(self.accion == Accion::Tecnica && self.fase == Fase::Secuencia)
            && !self.rival_oculto
        {
            let dy = self.opp[1] - self.pos[1];
            let d3 = (dist * dist + dy * dy).raiz();
            self.cerca_flag = d3 < self.altura + self.opp_altura.unwrap_or(ALTURA_RIVAL) + 3.0;
        } else {
            self.cerca_flag = false;
        }
        let cerca = self.cerca_flag;
        if self.accion != Accion::Paso {
            self.tec_tras_paso = None;
        }
        // el resto de BtlChar_UpdateLockOn (btl_char_flag.c:153): con el flag 0xB2 (el rival en el desvanecimiento de
        // su
        // habilidad de teletransporte, flag 0x26) se pierde el flag 5; cerca (flag 0x13) se vuelve a fijar siempre
        // (held flag 5). Ningún botón quita el flag 5 en el juego: solo esto, el susto de una habilidad (BtlHit_CheckGrab,
        // btl_char_hit.c:408) y una Ultimate recibida de lejos (btl_char_coll_b.c:860). Sin él, lejos y libre se
        // busca (0x36)
        if self.rival_oculto {
            if self.fijado {
                self.fijado = false;
                self.perdido = true;
            }
        } else if cerca && !self.cegado {
            self.fijado = true;
            self.perdido = false;
        }
        self.capa = None;
        self.mix = 0.0;
        self.inclinacion = 0.0;
        let ev = match ev_hecho {
            Some(ev) => ev,
            None => self.historial(e),
        };
        // choques: direcciones nuevas y botones de cara pulsados (○ ✕ △ □) hasta la actualización que los mira
        {
            let cara = e.guardia as u8 | (e.dash as u8) << 1 | (e.blast as u8) << 2 | (e.rush as u8) << 3;
            let tick = self.tick;
            let c = &mut self.choque;
            if c.usado {
                c.dir_p = 0;
                c.cara_p = 0;
            }
            c.dir_p |= ev.dir & !c.dir_ant;
            c.cara_p |= cara & !c.cara_ant;
            c.dir_ant = ev.dir;
            c.cara_ant = cara;
            c.usado = tick;
        }
        // condición 4 (dash): dirección con el stick a más de 45° del modelo y recién pulsada, o el stick girado más de
        // pi/2 - 0.1 desde el cuadro anterior; condición 5: dirección a más de 45° del modelo con DASH mantenido
        let fuera45 = hay_dir && abs(ang(rumbo_stick - self.yaw)) > grados(45.0);
        let cond4 = hay_dir && ((fuera45 && self.dir_ant == 0) || abs(ang(rumbo_stick - self.stick_ant)) > PI / 2.0 - 0.1);
        let cond5 = fuera45 && e.dash;
        self.dir_ant = ev.dir | if hay_dir { 0x10 } else { 0 };
        if hay_dir {
            self.stick_ant = rumbo_stick;
        }

        self.evento = None;
        self.tr_fx = 0;
        self.tr_voz = 0;
        self.fx_brillo = false;
        // temporizadores: parados con el tiempo (BtlAct_UpdateTimers no corre bajo hit-stop)
        if self.enfriamiento > 0.0 && !self.tiempo_parado() {
            self.enfriamiento -= 1.0;
        }
        // cuenta atrás de la serie de ki blasts (+0xDE4, 30 actualizaciones): a 0 la serie vuelve a empezar
        // (BtlAct_UpdateTimers, btl_char_action.c:1047: parada mientras la animación tiene el flag 4, los disparos;
        // corre al final de la actualización, así que aquí se hace la de la anterior)
        if self.tick && !self.tiempo_parado() {
            if self.kb_t <= 0 {
                self.kb_serie = 0;
            } else if crate::anim::flags_anim(self.anim) & 4 == 0 {
                self.kb_t -= 1;
            }
        }
        // △ durante el disparo: queda en cola (BtlDecide_Attack(0xC) en la decisión de 0xAE) y sale al acabar
        // (una sola acción en cola, BtlAct_Queue: la última que se escribe gana)
        if self.accion == Accion::KiBlast {
            // las marcas de esa decisión (máscaras 4 / 8)
            if self.puede_kb(p, 0) {
                self.marcar(0xAE);
            }
            if self.puede_kb(p, 3) {
                self.marcar(0xAF);
            }
        }
        if self.accion == Accion::KiBlast && !self.termino() && ev.blast_toque {
            self.kb_cola = true;
            self.kb_cola_cargado = false;
        }
        // BLAST mantenido 6 actualizaciones durante el disparo: el cargado también queda en cola (máscara 0x8 de esa
        // misma decisión)
        if self.accion == Accion::KiBlast && matches!(self.anim, 0x71 | 0x72) && !self.termino() && ev.blast_mantener6 {
            self.kb_cola_cargado = true;
            self.kb_cola = false;
        }
        // ---- disparo en el evento de la animación (eventos 4 / 0x400 entre el fotograma anterior y el actual)
        if let Some((a, fr, nodo)) = self.disparo {
            // Los ki blasts con efecto los crea su paso de 30 Hz, en el primer medio paso: el evento se mira ahí para
            // la actualización entera; si no, los que caían en la segunda mitad salían una actualización tarde (la
            // 0x71 frente a la 0x72, t5/04)
            let (mut desde, mut hasta) = (f0, self.f);
            if self.es_kiblast() && self.efe.kb_hay[0] {
                if self.tick {
                    hasta += self.paso_anim(p);
                    self.disparo_visto = (self.anim_n, hasta);
                } else if self.disparo_visto.0 == self.anim_n {
                    desde = desde.max(self.disparo_visto.1);
                }
            }
            if a == self.anim && desde < fr && hasta >= fr {
                let kb = if self.es_kiblast() { self.kb_tipo_actual() } else { None };
                // los cargados disparan en su animación de disparo (0x7D, 0x86 / 0x89 / 0x8C, 0x8F)
                let disparo_kb = matches!(self.anim, 0x71 | 0x72 | 0x77..=0x7A | 0x7D | 0x86 | 0x89 | 0x8C | 0x8F);
                if let (Some(k), true) = (kb, disparo_kb) {
                    // BtlFx_FireKiBlast con el registro del tipo actual (BtlKiBlast_GetCurrent)
                    let t = p.kb_tipos[k as usize];
                    self.kb_dir = self.dir_kb();
                    let dano = t.dano / self.n_disparos.max(1) as i32;
                    let i = self.disparar(nodo, false, t.vel, t.giro, t.tiempo, dano, Some(t.disp), 0, None, k);
                    self.kb_dir = None;
                    self.radio_disparo(i, t.radio);
                    // con el conjunto de su lista, el ki blast vuela con el efecto (EftKiBlast_Fire)
                    self.kb_con_efecto(i, &t, nodo, k);
                } else if self.accion == Accion::Tecnica && self.fase == Fase::Disparo && !self.tec_disparado {
                    let t = p.tec[self.tec_ranura - 2];
                    if !self.disparo_rafaga(&t) {
                        self.disparar(nodo, true, t.vel, t.giro, t.tiempo, t.dano, None, self.tec_ranura as u8,
                            Some(&t), 0);
                    }
                    self.tec_disparado = true;
                }
            }
        }
        // ---- golpe cuerpo a cuerpo, en las ventanas de golpe de la animación (levanta el equivalente del flag 0x5B,
        // que
        //      abre los encadenamientos del juego)
        // BtlHit_BeginFrame (src/battle/btl_char_hit.c): el flag 0x60 cae cuando cambia la ventana o no hay ninguna
        // abierta; si la que se cierra era la última de la animación (hitNo == ~hitCount) y no tocó, held flag 0x5C
        // (el `parado` del port: el ataque falló). Solo en las acciones de ataque, las que miran ese flag
        // BtlChars_UpdateCollision corre una vez por actualización, con el fotograma con el que acaba: el segundo paso.
        // Con alguien quieto (BtlChar_IsFrozen) no hay prueba de golpes
        let probar = !self.tick && !self.hay_congelado;
        let (ventana, n_ventanas) = self.ventana_abierta(self.f_act);
        // BtlAct_RushAutoHandler en 0x40: sin ser el primer cuadro de la animación y pasado su último golpe (hitNo ==
        // ~unkCAC), el flag 0x90 (el defensor en 0x41 lo ve como 0xB5 y contraataca)
        self.bandera_90 = self.accion == Accion::RushAuto45 && self.anim == 0x40 && self.anim == self.anim_ejec
            && ventana == !n_ventanas;
        if !probar {
        } else if ventana >= 0 {
            if self.ventana_ult != ventana {
                self.ventana_hecha = false;
            }
        } else {
            if self.ventana_ult >= 0 && !self.ventana_hecha && ventana == !n_ventanas && self.es_golpe() {
                self.parado = true;
            }
            self.ventana_hecha = false;
        }
        if probar {
            self.ventana_ult = ventana;
        }
        // BtlHit_TestHit: en cada cuadro con una ventana abierta que aún no tocó (flag 0x60), el contacto de los
        // volúmenes de ataque con el cuerpo del rival (BtlBodyHit_Test, que pone el bucle principal en `contacto`; sin
        // él, la aproximación: a menos de `ALCANCE` en horizontal y entre −1.5 y 1.8 en vertical) y el rival a menos de
        // 90° del frente (|BtlOpp_GetYawFromFacing| < pi/2) o el flag 8 del registro del ataque
        let contacto = self.contacto.take();
        // BtlHit_CheckTouch (src/battle/btl_char_hit.c), con el flag 0x4F del atacante (`toque`: los dashes de
        // BtlAct_AttackDashHandler / AttackVolleyDashHandler): topar con el rival (BtlMove_IsBlockedByOpponent) o los
        // cuerpos solapados (en horizontal a menos de 1.2 × los dos radios, en vertical dentro de 1.2 × las alturas)
        // levanta el contacto (flag 0x65, que vale por los volúmenes en BtlHit_TestHit) y baja el 0x4F
        let mut por_toque = false;
        if probar && self.toque && self.rival_golpeable {
            let dy = self.pos[1] - self.opp[1];
            let solape = dist - self.radio_par * 1.2 < 0.0 && -self.altura * 1.2 < dy && dy < self.altura * 1.2;
            if self.bloqueado_empuje() || solape {
                por_toque = true;
                self.toque = false;
            }
        }
        // BtlHit_CheckNear (btl_char_hit.c:308): los flags 0x4A / 0x4B del atacante levantan el contacto (0x65) con
        // el nodo 3 del rival a menos de 5 / 2 alturas (de 20 a 150 unidades). Pega una sola vez por animación: en la
        // PS2 el rival solo se tambalea una vez (t14/02, 05 y 06)
        let explota = probar && self.explosion_hecha != Some(self.anim_n) && self.alcance_explosion(p).is_some_and(|r| {
            let dy = self.opp[1] - self.pos[1] + (self.opp_altura.unwrap_or(self.altura) - self.altura) * 0.5;
            self.rival_golpeable && (dist * dist + dy * dy).raiz() < r
        });
        if explota {
            por_toque = true;
            self.ventana_hecha = false;
            self.explosion_hecha = Some(self.anim_n);
        }
        // BtlHit_CheckGrab (btl_char_hit.c:350): una sola prueba, los nodos 3 a menos de 100 unidades
        if probar && core::mem::take(&mut self.susto) {
            let dy = self.opp[1] - self.pos[1] + (self.opp_altura.unwrap_or(self.altura) - self.altura) * 0.5;
            if self.rival_golpeable && (dist * dist + dy * dy).raiz() <= 10.0 {
                self.evento = Some(Evento::Susto(atan2(dx, dz)));
            }
        }
        if probar && (self.es_golpe() && ventana >= 0 || por_toque) && !self.ventana_hecha {
            let dy = self.pos[1] - self.opp[1];
            let toca = por_toque || contacto.unwrap_or(dist < ALCANCE && dy > -1.5 && dy < 1.8);
            let de_frente = ang(atan2(dx, dz) - self.yaw).abs() < PI / 2.0
                || p.registro(self.id_ataque()).is_some_and(|r| r.flags & 8 != 0);
            if toca && de_frente && self.rival_golpeable && !self.sin_vista() {
                self.ventana_hecha = true;
                self.acierto = true;
                self.golpe_nuevo = true;
                // BtlAct_AttackHandler: con el flag 0x40 del registro, el corte de cámara del ataque termina en el
                // cuadro
                // en que el golpe conecta (flag 0x5B recién levantado)
                if self.accion == Accion::AtaqueTabla && self.atk.flags & 0x40 != 0 && self.atk.corte >= 0 {
                    self.cam.terminar_corte();
                }
                // BtlHit_ApplyHit: registro con el flag 0x200 -> held flag 0x86 (el siguiente combo empieza en la
                // segunda mitad); en los datos, p. ej. el 5.º golpe del combo (registro 5)
                if p.atk.get(self.id_ataque()).is_some_and(|r| r.flags & 0x200 != 0) {
                    self.rush_mitad = true;
                }
                // BtlHit_GetHitNo: el contador de golpes del modelo vuelve a 0 con cada animación nueva
                if self.golpe_anim_n != self.anim_n {
                    self.golpe_anim_n = self.anim_n;
                    self.golpes_anim = 0;
                }
                let n_golpe = self.golpes_anim;
                self.golpes_anim = self.golpes_anim.saturating_add(1);
                self.partes_golpe = n_ventanas.max(1);
                // BtlHit_ApplyHit baja el flag 0x8A (el siguiente ataque vuelve a apuntar a la altura del rival) y, con
                // el flag 0x20 del registro, apunta ya
                self.antes_del_golpe = (self.subida, self.vy);
                self.subida = false;
                if p.registro(self.id_ataque()).is_some_and(|r| r.flags & 0x20 != 0) {
                    let medio = (self.opp_altura.unwrap_or(self.altura) - self.altura) * 0.5;
                    self.vy = vel_vertical(self.opp[1] - self.pos[1] + medio, 0.0);
                }
                self.evento = Some(Evento::Golpe(Golpe {
                    carga: match self.accion {
                        // BtlAct_Action6A (btl_act_a.c:2186) y BtlAct_AttackHandler (:2078): 1 en cada actualización
                        Accion::Contra6A | Accion::AtaqueTabla => Some(1.0),
                        // el combo no la pone
                        Accion::Rush | Accion::RushRapido | Accion::RushAuto45 => Some(0.0),
                        // SmashCharge / DashSmash (BtlAct_StepCharge), RushFinish / LiftStrike (SetChargeFromAnim)
                        Accion::Smash | Accion::DashSmash | Accion::Remate | Accion::Picado => Some(self.carga_n),
                        _ => None,
                    },
                    n_golpe,
                    partes: n_ventanas.clamp(1, 255) as u8,
                    nombre: match self.accion {
                        Accion::Rush => "combo",
                        Accion::RushRapido => "combo rapido",
                        Accion::Smash => "golpe cargado",
                        Accion::Remate => "remate",
                        Accion::PatadaDash => "patada del dash",
                        Accion::Picado => "golpe en picado",
                        Accion::AtaqueDesv => "ataque desvanecido",
                        Accion::AtaqueTabla => "ataque de tabla",
                        Accion::DashSmash => "golpe desde el dash",
                        Accion::GolpeCircular => "golpe del dash circular",
                        Accion::Contra6A => "contraataque",
                        Accion::RushAuto45 => "combo automatico",
                        _ => "agarre",
                    },
                    id: self.id_ataque(),
                    fuerte: match self.accion {
                        Accion::Rush | Accion::RushAuto45 => matches!(self.anim, 0x3B | 0x40),
                        Accion::RushRapido => self.anim == 0x40,
                        Accion::Agarre => false,
                        _ => true,
                    },
                    rumbo: atan2(fw_rival[0], fw_rival[1]),
                    yaw: self.rumbo,
                    violento: self.potenciado && p.flags3 & 0x10 != 0,
                    evasiones: self.evasiones + self.rival_evasiones,
                }));
            }
            // (sin contacto el agarre sigue: BtlAct_GrabDash solo pone 0x9D con el flag 0x7A, que levanta
            // BtlHit_CheckThrowBreak cuando el agarre toca y el defensor lo rompe o es inmune; un fallo por distancia
            // acaba 0x94 -> 0x95 -> 0xB. El muñeco no rompe agarres: el port nunca pone 0x9D)
        }
        // R (LOCKON) no suelta el objetivo: en el juego solo alimenta la entrada 46 (doble toque, acción 0x42;
        // btl_input.c:1019)

        // ---- decisión (BtlDecide_*: la última escrita en la cola gana, forzadas > ataques > movimiento)
        let fin_libre = self.accion == Accion::KiBlast && (self.termino() || !matches!(self.anim, 0x71 | 0x72));
        let libre = fin_libre || matches!(self.accion, Accion::Neutral | Accion::Andar | Accion::AndarCerca);
        // la búsqueda 0x36 decide con BtlDecide_Main(0x481FEB) + BtlDecide_Attack(3): la tabla de neutral sin las
        // técnicas / habilidades (0x100000 / 0x800000), el dash Z (0x20000000), los pasos (0x6000..0x40000, sin
        // objetivo no salen) ni la propia búsqueda; de los ataques, solo el combo y el golpe cargado
        let buscando = self.accion == Accion::Buscar;
        let libre_b = libre || buscando;
        // acciones cuya decisión incluye el dash dragón (BtlDecide_Main 0x400: carga 0xD01C00, dash 0x20001C64,
        // subida rápida 0x1400, bajada rápida 0xC00) y las subidas / bajadas rápidas (0x800 / 0x1000)
        // (0x10..0x13: BtlDecide_Main(0x1C00), btl_act_d.c:943 y 1022)
        let acepta_dragon = libre_b || matches!(self.accion, Accion::Carga | Accion::Dash | Accion::SubidaRapida
            | Accion::Salto
            | Accion::BajadaRapida);
        let acepta_subida = libre_b || matches!(self.accion, Accion::Carga | Accion::Dash | Accion::DashDragon
            | Accion::Subir | Accion::Bajar | Accion::BajadaRapida | Accion::Salto);
        let acepta_bajada = libre_b || matches!(self.accion, Accion::Carga | Accion::Dash | Accion::DashDragon
            | Accion::Subir | Accion::Bajar | Accion::SubidaRapida | Accion::Salto);
        let mut pedido: Option<Pedido> = None;
        self.decidiendo = true;
        // El reposo del final de la 0xAE (BtlAct_KiBlastHandler fase 2) decide con BtlDecide_Main(0x81CEA) y
        // BtlDecide_Attack(0xC): salto, dash, subidas, bajadas, carga, dash dragón, guardia y ki blasts. Ni combo ni
        // golpe cargado (t19/02..04: □ soltado ahí se pierde), ni técnicas, pasos, desvanecimientos, agarres, andar o
        // transformarse
        let (e_todo, ev_todo) = (e, ev);
        let entrada_kb;
        let (e, ev) = if fin_libre {
            entrada_kb = Entrada { transformar_p: false, fusion_p: false, relevo_p: false, blast_p: false, ..*e };
            (&entrada_kb, Eventos { rush_toque: false, rush_mantener6: false, dash_toque2: false, dash_p: false,
                guardia_p: false, ..ev })
        } else {
            (e, ev)
        };
        // BtlAct_NeutralHandler decisión: fuera del modo 1, con el combate en marcha (flag 3), sin burla del miembro
        // (+0xA0 <= 0) y sin el rival K.O. (flag 0xB1): más de 90 actualizaciones en neutral -> 0x43. Lo que decidan
        // después las tablas con una entrada pasa por encima (la cola se pide al final).
        if self.accion == Accion::Neutral && self.tick && !self.tiempo_parado() && self.pelea {
            self.neutral_t += 1;
            if self.neutral_t > 90 && self.burlas <= 0 && !self.rival_ko && !self.historia {
                pedido = Some(Pedido::Burla);
            }
        }
        // BtlAct_CheckTransformInput y BtlAct_CheckFusionInput (formas.rs), también en la frenada del dash (0xE, btl_act_d.c:842): sin las
        // barras de su coste no hay cambio
        let frena = self.accion == Accion::Dash && self.anim == 0xE;
        if (e.transformar_p || e.fusion_p) && (libre_b || frena) && !self.rival_tecnica && !self.historia {
            let c = if e.fusion_p { self.cambios.fusion(e.sx, e.sy) } else { self.cambios.transformacion(e.sx, e.sy) };
            match c {
                Some(c) if self.blast < c.coste => {
                    self.evento = Some(Evento::TecnicaNo(5, "sin barras de Blast para transformarse"));
                }
                Some(c) => self.empezar_cambio(c),
                None => self.evento = Some(Evento::Transformar(None)),
            }
        }
        // BtlAct_CheckSwitchInput, detrás de las transformaciones y delante de las técnicas
        if e.relevo_p && self.puede_relevo && !self.rival_tecnica && self.pelea && (libre || self.accion == Accion::Carga)
            && self.accion != Accion::Transformacion
        {
            self.empezar_relevo();
        }
        // (BtlDecide_Attack va detrás de BtlDecide_Main: □ en la misma actualización le gana, t18/08)
        let ataca = libre_b && (ev.rush_toque || ev.rush_mantener6);
        if ev.dash_carga_p && !ataca && acepta_dragon && self.ki >= 1000.0 && (hay_dir || self.fijado) {
            // BtlDecide_Main 0x400 (antes que todo lo demás): ki >= 1000 y X pulsado con L mantenido; con dirección
            // (condición 21) dash dragón 0x1A, sin ella y con objetivo fijado (condición 20) dash dirigido 0x19
            pedido = Some(Pedido::DashDragon(!hay_dir));
        } else if e.carga && (e.blast_p || ev.guardia_p) && (libre || self.accion == Accion::Carga) {
            // L (carga) + botón = técnicas (condiciones 108..110 y 113, 114 del juego)
            let ranura: usize = if ev.guardia_p {
                if e.sy < -0.5 { 1 } else { 0 }
            } else if e.sy < -0.5 {
                3
            } else if e.sy > 0.5 {
                4
            } else {
                2
            };
            if ranura >= 2 {
                // BtlAct_CheckTechniqueInput: cerca (flag 0x13), antes va el paso atrás 0x1B, salvo con el flag 0x200 o
                // en las de tipo 10 (t39/04)
                let t = &p.tec[ranura - 2];
                if cerca && t.flags & 0x200 == 0 && t.tipo != 10 && self.puede_tecnica(ranura, p).is_none() {
                    self.tec_tras_paso = Some(ranura);
                    pedido = Some(Pedido::Paso(0));
                } else {
                    self.evento = Some(self.empezar_tecnica(ranura, p, yaw_rival));
                }
            } else {
                // habilidades: entradas 113 / 114 (BtlAct_CheckSkillInput, máscara 0x800000 de BtlDecide_Main)
                match self.puede_habilidad(ranura, p) {
                    Ok(()) => pedido = Some(Pedido::Habilidad(ranura as u8)),
                    Err(motivo) => self.evento = Some(Evento::TecnicaNo(ranura as u8, motivo)),
                }
            }
        } else if ev.subir_p && (ev.subir_toque2 || (e.carga && self.accion != Accion::DashDragon)) && acepta_subida {
            // subida rápida (máscara 0x800): doble toque de ↑ como el doble toque de R1 del original (condición 15),
            // o L + pulsar ↑ (asignación PSP; en el dash dragón L ya forma parte del dash y solo vale el doble toque)
            self.entrar_rapida(true);
        } else if ev.bajar_p && (ev.bajar_toque2 || (e.carga && self.accion != Accion::DashDragon)) && (self.pos[1] - self.cuerpo.suelo) > 0.0
            && acepta_bajada {
            // bajada rápida (máscara 0x1000, fuera del suelo): doble toque de ↓ (condición 17) o L + pulsar ↓
            self.entrar_rapida(false);
        } else if libre_b {
            // máscaras de BtlDecide_Main / BtlDecide_Attack de neutral (0x22FCBFEB / 0x0800054F), andar (0x22981FEB /
            // 0x0800040F) y andar cerca (0x229CBFE3 / 0x0800054F)
            let andar = self.accion == Accion::Andar;
            let andar_cerca = self.accion == Accion::AndarCerca;
            // movimiento (BtlDecide_Main, la primera fila que se cumple)
            if ev.subir_p && !self.vuelo && !self.agua.hundido && (self.pos[1] - self.cuerpo.suelo) <= 0.0 {
                pedido = Some(Pedido::Salto(false)); // condición 8: ASCEND pulsado en el suelo -> 0x10
            } else if e.dash && !cerca && !andar_cerca {
                // condición 3 (DASH mantenido, sin R3), máscara 0x8 (no cerca) -> 0xF. Como en el juego, X solo ya hace
                // el dash hacia donde se mira (con el objetivo fijado, hacia el rival; la órbita lo mantiene en él).
                // Hasta el `_47` el port pedía X + dirección al jugador (decisión pedida entonces; quitada a petición
                // del usuario el 17-12-2026: "de lejos, X solo no hace nada")
                pedido = Some(Pedido::Dash);
            } else if ev.dash_p && self.fijado && cerca && !andar && ev.dir & (D_ABAJO | D_IZQ | D_DER) != 0 {
                // condiciones 25..27: DASH pulsado + abajo / izquierda / derecha -> 0x1B / 0x1C / 0x1D
                pedido = Some(Pedido::Paso(if ev.dir & D_ABAJO != 0 { 0 } else if ev.dir & D_IZQ != 0 { 1 } else { 2 }));
            } else if ev.dash_p && self.fijado && cerca && !andar && ev.dir & !D_ARRIBA == 0
                && p.flags2 & 1 != 0 {
                // condición 28 -> 0x1E. BtlInput_BuildCommands: DASH pulsado sin dirección también levanta DIR_UP
                pedido = Some(Pedido::PasoAdelante);
            } else if !andar && !buscando && !fin_libre && self.puede_detras(&ev, p, cerca) {
                pedido = Some(Pedido::Detras);
            } else if !buscando && !fin_libre && self.puede_dash_z(e, &ev, p, hay_dir) {
                pedido = Some(Pedido::DashZ); // máscara 0x20000000 (antes que la carga y la guardia)
            } else if e.carga && !self.recuperado && !e.subir && !e.bajar && !self.potenciado && self.drenaje == 0.0
                && (p.unk0 & 0x80 == 0 || (self.ki >= KI_MAX && self.blast >= 100000)) {
                // condición 19 -> 0x37; BtlDecide_Main (btl_act_h_b.c:2277) no la pide en Max Power (flag 6) ni con
                // el gasto de ki de una habilidad (flag 0x98). Los que no cargan (BtlParam_GetUnk0 & 0x80, los
                // androides), solo con el ki lleno y una barra de Blast (t46/06). Nor out of the 0xE6: its mask (0x81C68) has the guard but not the
                // charge, so with both held he guards first
                pedido = Some(Pedido::Carga);
            } else if e.guardia {
                pedido = Some(Pedido::Guardia); // condición 34 -> 0x38
            } else if e.subir && (self.vuelo || self.agua.hundido) {
                pedido = Some(Pedido::Subir); // condición 10 en vuelo -> 0x14
            } else if ev.bajar_p && self.vuelo && self.sin_volar() && !self.cuerpo.en_suelo {
                pedido = Some(Pedido::Caer); // el que no vuela: condición 14 (DESCEND pulsado) -> 0x11
            } else if e.bajar && self.vuelo && !self.sin_volar() {
                pedido = Some(Pedido::Bajar); // condición 12 en vuelo -> 0x15
            } else if hay_dir && !fin_libre {
                // condición 1 -> 0xE si está cerca (flag 0x13), si no 0xD. La fila se evalúa en cada decisión de 0xD y
                // 0xE (máscaras 0x22981FEB / 0x229CBFE3, bit 0): al entrar o salir del rango cercano con la dirección
                // mantenida se cambia de una a otra. Antes solo se elegía al empezar a moverse, y al volver al rango
                // del rival seguía en 0xD (movimiento libre, sin encararlo ni rodearlo)
                let quiere_cerca = self.fijado && cerca;
                if (!andar && !andar_cerca) || (andar && quiere_cerca) || (andar_cerca && !quiere_cerca) {
                    pedido = Some(Pedido::Andar);
                }
            } else if andar_cerca && self.sin_dir < 4 {
                // condición 2: 0xE sale a neutral en la tercera actualización sin dirección; las otras dos sigue
                // andando
                self.sin_dir += 1;
            } else if buscando {
                // sin nada que la saque, la búsqueda sigue; con el objetivo otra vez fijado pide 0xB ella misma
                // (BtlAct_SearchHandler fase 1: BtlAct_Request(chr, 0xB) con el flag 5)
                if self.fijado {
                    pedido = Some(Pedido::Neutral);
                }
            } else if self.accion != Accion::Neutral && self.accion != Accion::KiBlast {
                pedido = Some(Pedido::Neutral);
            } else if self.accion == Accion::Neutral && !self.fijado && !self.cegado {
                // máscara 0x200000 (solo la de neutral, el último grupo de BtlDecide_Main): sin el flag 5 (el rival
                // perdido de vista) -> búsqueda 0x36
                pedido = Some(Pedido::Buscar);
            }
            // las marcas de BtlDecide_Attack (BtlColl_AddActionBit, btl_act_h_b.c:2382..2716) de las máscaras de
            // neutral (0x0800054F), andar (0x0800040F), andar cerca (0x0800054F) y la búsqueda (3)
            if !fin_libre {
                self.marcar(0x44);
                self.marcar(0x47);
            }
            if !buscando {
                if self.puede_kb(p, 0) {
                    self.marcar(0xAE);
                }
                if self.puede_kb(p, 3) {
                    self.marcar(0xAF);
                }
                if !andar && cerca && !fin_libre {
                    self.marcar(0xB4);
                    if p.flags2 & 0x80000 != 0 {
                        self.marcar(0xB6);
                    }
                }
            }
            // ataques (BtlDecide_Attack): ganan al movimiento
            if ev.rush_toque {
                pedido = Some(Pedido::Rush); // condición 52 -> 0x44
            } else if ev.rush_mantener6 {
                pedido = Some(Pedido::Smash(self.smash_por_dir(ev.dir))); // condiciones 53..57 -> 0x47..0x4C
            } else if buscando {
                // BtlDecide_Attack(3): nada más
            } else if ev.blast_toque || (self.kb_cola && self.accion == Accion::KiBlast) {
                pedido = Some(Pedido::KiBlast); // condición 89: toque de BLAST (al soltarlo, < 7 actualizaciones)
            } else if ev.blast_mantener6 || (self.kb_cola_cargado && self.accion == Accion::KiBlast) {
                pedido = Some(Pedido::KiBlastCargado); // condición 90: BLAST mantenido 6 actualizaciones -> 0xAF
            } else if ev.dash_toque2 && cerca && !andar {
                pedido = Some(Pedido::Agarre); // condición 92 -> 0xB4 (máscara 0x40: cerca)
            } else if e.guardia && e.blast_p {
                // condición 95 (GUARD mantenido + BLAST pulsado), máscara 0x400 -> 0x67
                pedido = Some(Pedido::Postura(0x67));
            }
            // condición 94 (BLAST pulsado con ↑, sin CHARGE), cerca y flags2 & 0x80000: lanzamiento gigante 0xB6
            // (Giant Throw; BtlDecide_Attack máscara 0x100)
            if e.blast_p && !e.carga && ev.dir & D_ARRIBA != 0 && cerca && p.flags2 & 0x80000 != 0 && !buscando {
                pedido = Some(Pedido::AgarreGigante);
            }
            // BtlDecide_Common bit 0 (btl_act_h_b.c:2147): ni en vuelo (0xE) ni en el suelo (0xF), y tampoco la
            // actualización anterior -> caer 0x11 (salirse de un borde andando). Gana a todo lo de arriba
            if self.sin_suelo >= 2 && !self.vuelo && (andar || andar_cerca || self.accion == Accion::Neutral) {
                pedido = Some(Pedido::Caer);
            }
        } else if self.tick {
            pedido = self.decidir_accion(e, &ev, p, cerca, cond4, cond5, dist, fw_rival, hay_dir);
        }
        let (e, ev) = (e_todo, ev_todo);
        self.decidiendo = false;
        self.postura_guardia = Self::postura_de(e.sy);
        if !self.tick {
            pedido = None; // las acciones cambian al empezar una actualización del juego
        }
        if matches!(self.accion, Accion::Transformacion | Accion::Relevo) || (self.accion == Accion::Carga && self.anim == 0x36) {
            pedido = None; // la transformación retiene la acción (holdAction en BtlActChange_SetFlags)
        }
        // BtlAct_CheckForced va después de la fase de decisión: la acción forzada por la prueba de golpes gana
        if self.tick || core::mem::take(&mut self.forzado_ya) {
            if let Some(f) = self.forzado.take() {
                pedido = Some(f);
            }
        }
        let ya = !self.tick && pedido.is_some();
        if let Some(pd) = pedido {
            if pd == Pedido::KiBlast {
                if !self.lanzar_kiblast(p) && self.accion == Accion::KiBlast && !matches!(self.anim, 0x71 | 0x72) {
                    // sin ki o con la serie llena: la cola de reposo sigue
                }
            } else if pd == Pedido::KiBlastCargado {
                // sin ki, con la serie llena o con un cargado todavía vivo: no sale (la cola se borra igual)
                if !self.lanzar_kiblast_cargado(p) {
                    self.kb_cola_cargado = false;
                }
            } else {
                self.entrar(pd, p, fw, rt, rumbo_stick, hay_dir);
                if self.anim_n != anim_n0 {
                    // la fase 0 abre la animación: su progreso es 0, no el de la anterior (con él, al empezar un paso resbalaba 0,9)
                    self.f_act = 0.0;
                    if ya {
                        self.f = 2.0 * self.paso_anim(p); // la actualización entera
                    }
                }
            }
        }

        // ---- ejecución de la acción (cada una pide su movimiento vertical y su dirección de nuevo en cada cuadro)
        self.vy_obj = None;
        self.dy = 0.0;
        // El golpe se prueba al empezar el segundo paso, pero en el juego es lo último de la actualización, después de
        // mover a los dos: este paso todavía acaba el movimiento y el flag 0x5B lo ve la fase 1 de la siguiente
        // (t18/03: el golpe desde el dash se quedaba medio paso corto, 9 unidades a 2000 km/h)
        let conecta = self.golpe_nuevo && self.acierto && !self.tick;
        self.acierto &= !conecta;
        self.ejecutar(e, &ev, p, dist, fw, fw_rival, rt, dir, hay_dir, largo_stick, rumbo_stick, yaw_rival, cerca);
        self.acierto |= conecta;

        // una animación nueva ya avanza en la actualización en que empieza (fase 0 y fase 1 seguidas: el primer
        // fotograma que se ve es el 2)
        if self.anim_n != anim_n0 && self.f == 0.0 && !core::mem::take(&mut self.pedida_sigue) {
            if self.retener > 0 {
                self.retener -= 1;
            } else {
                self.f = self.paso_anim(p);
                self.anim_recien = true;
            }
        }

        // ---- persecuciones de la cadena (+0xD68 / +0xD70): a 0 fuera de las acciones que levantan el flag 0x89
        let cadena = matches!(self.accion, Accion::AtaqueDesv | Accion::DashSmash | Accion::DashCircular
            | Accion::GolpeCircular) || (self.accion == Accion::DashDragon && self.id == 0x19);
        if !cadena {
            self.cadena_hd = 0;
            self.cadena_va = 0;
        }

        // ---- las esquivas seguidas (+0xD88, BtlAct_UpdateTimers, btl_char_action.c:1093): solo siguen contando en los
        //      contraataques 0x89..0x8C y en sus previas 0x2B, 0x2D y 0x2E
        match self.accion {
            Accion::AtaqueTabla if (0x89..=0x8C).contains(&self.id) => {}
            Accion::DesvAtaque | Accion::AparecerDetras | Accion::AparecerDelante => {}
            _ => self.evasiones = 0,
        }

        // ---- flag 0x8A: cae si la acción en curso no levantó el 0x82
        if !self.sube {
            self.subida = false;
        }

        // ---- BtlMove_RequestOrbit de la fase 1 de los manejadores que no lo piden en su brazo de `ejecutar` (siempre,
        //      sin condiciones; distancias del juego / 10): con el objetivo fijado, ir de lado da vueltas al rival
        match self.accion {
            // BtlAct_JumpStartHandler / JumpAirHandler (btl_act_d.c:902 / :992), AscendHandler (:1078),
            // DescendHandler (:1146), DashKiBlastHandler / DashChargedKiBlastHandler (btl_act_c.c:1535 / :1663)
            Accion::Salto | Accion::Subir | Accion::Bajar | Accion::KiBlastDash | Accion::KiBlastDashCargado => {
                self.pedir_orbita(2.0, 5.0)
            }
            // BtlAct_HomingDashHandler (btl_act_d.c:1509) y DragonDashHandler (btl_act_e.c:221)
            Accion::DashDragon => self.pedir_orbita(5.0, 10.0),
            // BtlAct_StepHandler (btl_act_e.c:378) y VanishStepHandler (:566)
            Accion::Paso | Accion::Desvanecer => self.pedir_orbita(0.5, 1.0),
            _ => {}
        }

        // ---- el paso del combo (+0xD60) vuelve a 0 cuando la acción no levanta el flag 0x88
        if !matches!(self.accion, Accion::Rush | Accion::Paso | Accion::PasoAdelante | Accion::Desvanecer) {
            self.rush_paso = 0;
            // BtlAct_UpdateTimers: sin el flag 0x88 también se borra el 0x86, salvo con el flag de animación 2
            if crate::anim::flags_anim(self.anim) & 2 == 0 {
                self.rush_mitad = false;
            }
        }

        // ---- integración: avance horizontal (la mitad de la velocidad por cuadro) y vertical con gravedad
        self.integrar();

        // ---- límites: fuera del cuerpo del rival (BtlMove_PushOut), la órbita (BtlMove_ApplyOrbit, la misma etapa
        //      7) y radio del escenario
        self.empujar_fuera();
        self.aplicar_orbita();
        if self.tick || self.teletransporte {
            self.recorte = [0.0; 2];
        }
        // un teletransporte del juego (flags 0x3F y 0x24) se barre entero contra el escenario, venga de donde venga
        self.cuerpo.barre |= self.teletransporte
            || matches!(self.accion, Accion::AparecerDetras | Accion::AparecerDelante | Accion::Deslizar);
        self.teletransporte = false;
        self.recortar();
        let techo = if self.sin_techo() { f32::MAX } else { self.techo_lim() };
        self.en_techo = self.pos[1] > techo;
        // con colisiones el suelo lo pone la sonda de donde ha llegado (`colisionar`), como en rival.rs: el de donde
        // estaba dejaba sin tocar nunca el suelo a quien baja a la vez que avanza cuesta abajo (t20/08)
        if !crate::colision::activa() {
            self.pos[1] = self.pos[1].max(self.cuerpo.suelo);
        }
        self.pos[1] = self.pos[1].min(techo);
        // y el fondo (flag 0x16): en los escenarios que flotan, quien se cae para antes del suelo de abajo
        let fondo = crate::colision::fondo().map_or(f32::MIN, |y| y - self.altura * 0.5);
        self.en_fondo = self.pos[1] < fondo;
        self.pos[1] = self.pos[1].max(fondo);

        let barras_128 = self.accion_choque() != 0 || self.en_secuencia() || self.nivel_parada(p) > 0;
        self.medidores(p, barras_128, false, self.anim, false);
        // ---- barras que se llenan solas según los flags de la animación actual (BtlAct_UpdateGauges, por
        // actualización):
        //      0x10000 ki hasta +0x28 a +0x38 / 30 (no con el flag 0x98); 0x20000 barra de blast a +0x44 / 30 (curva de
        //      stats a nivel 0)
        if self.tick && !barras_128 {
            let fl = crate::anim::flags_anim(self.anim);
            if fl & 0x10000 != 0 && self.drenaje == 0.0 && (self.ki as i32) < p.ki_regen_lim {
                self.ki = (self.ki + (p.ki_regen / 30) as f32).min(KI_MAX);
            }
            if crate::practica::activa() {
                if fl & 0x10000 != 0 && self.drenaje == 0.0 {
                    self.ki = (self.ki + crate::practica::KI).min(KI_MAX);
                }
                if fl & 0x20000 != 0 {
                    self.blast = (self.blast + crate::practica::BLAST).min(self.blast_max);
                }
                self.cura += crate::practica::VIDA; // (no en las reacciones: ahí esta batalla no da pasos)
            }
            if fl & 0x20000 != 0 {
                self.blast = (self.blast + p.blast_seg / 30).min(self.blast_max);
            }
        }

        self.mover_proyectiles();

        // ---- cortes de cámara que pide el juego (ChrCam_RequestCut, tabla 0 del personaje)
        match self.evento {
            Some(Evento::Tecnica(r)) if r >= 2 && !self.tec_rapida => {
                // Ultimate: pose previa (acción 0x105, corte 3) y luego el corte de la técnica (2)
                // (BtlAct_UltimateStartHandler: corte 3; el de la técnica, el 2, lo pide su acción al empezar).
                // BtlSuper_RequestCut: HOLD, lo termina el primer cuadro del disparo (o el arranque del rush).
                if let Some(i) = Self::corte_tecnica(r as usize, p) {
                    self.cam.corte(p.cortes[i], 0.0, None);
                }
            }
            // transformación: los cortes 4 / 5 / 6 los pide la acción (ejecutar_transformacion)
            _ => {}
        }

        // ---- cámara del luchador (ChrCam_UpdateInput + ChrCam_Update). En la secuencia de un rush la posición la pone
        //      después `aplicar_raiz` (con la animación ya abierta) y la cámara se actualiza allí
        self.ult_sx = e.sx;
        self.cam_tec_rayo = self.accion == Accion::Tecnica && p.tec[self.tec_ranura.clamp(2, 4) - 2].dispara();
        // (y un corte que empieza, a los nodos de su animación, que abre el bucle principal: `CamaraJuego::nodos_corte`)
        if self.accion == Accion::Tecnica && self.fase == Fase::Secuencia || self.cam.nodos_corte().is_some() {
            self.cam_pendiente = true;
        } else {
            // después del contacto con el escenario (`camara_tras_escenario`): aquí la gravedad ya ha bajado al luchador y el
            // suelo aún no lo ha parado, un paso sí y otro no, y la cámara temblaba a 30 Hz en el movimiento libre
            self.cam_despues = true;
        }
    }

    /// ChrCam_UpdateInput + ChrCam_Update con el estado de este cuadro.
    fn actualizar_camara(&mut self) {
        self.cam_pendiente = false;
        // flag 0xC9: NeutralHandler, MoveHandler, ChargeHandler, GuardHandler, AscendHandler, DescendHandler y el
        // despegue
        // del salto (JumpStartHandler); BtlAct_CloseMoveHandler (andar cerca) no lo levanta
        let gira = matches!(self.accion, Accion::Neutral | Accion::Andar | Accion::Carga
            | Accion::Guardia | Accion::Subir | Accion::Bajar)
            || (self.accion == Accion::Salto && self.anim == 0x1F); // flag 0xC9
        let dash = self.accion == Accion::Dash; // flag 0xCA en cada cuadro del dash
        // flag 0xD0 (ritmo 0.25): solo en la entrada del dash (BtlAct_DashMoveHandler, fase 0: la animación 0xC recién
        // empezada) y en el primer cuadro del arranque del dash de una técnica de rush (+2,
        // BtlAct_SuperRushDashHandler);
        // una actualización = 2 cuadros del port. Antes el port lo ponía durante todo el dash
        let base_tec = 0x105 + (self.tec_ranura.clamp(2, 4) - 2) * 0x22;
        let ritmo_d0 = (dash && self.anim == 0xC && self.f < 2.0)
            || (self.accion == Accion::Tecnica && self.fase == Fase::RushIda && self.anim == base_tec + 2 && self.f < 2.0);
        // flag 0xD1 (ritmo 0.2): el cuadro en que empieza la carrera de los dashes 0x19 / 0x33 (btl_act_d.c:1474,
        // btl_char_action.c:1454) y de la 0x31 (btl_act_e.c:944); de ahí el ritmo sube 1/75 por actualización, y la cámara
        // se queda atrás al salir
        if self.cam_anim.0 != self.anim_n {
            self.cam_anim = (self.anim_n, 2);
        }
        let ritmo_d1 = self.cam_anim.1 > 0
            && matches!((self.accion, self.anim), (Accion::DashDragon, 0x19) | (Accion::DashCircular, 0x19) | (Accion::CarreraPrevia, 0xD))
            && !(self.accion == Accion::DashDragon && self.id == 0x1A);
        self.cam_anim.1 = self.cam_anim.1.saturating_sub(1);
        // secuencia de un rush: las animaciones +0x17.. llevan el cuerpo lejos de la posición lógica (en el juego la
        // pareja se coloca en un punto del escenario más el desplazamiento de cada paso, BtlChar_RequestPlaceRelative,
        // tablas que el port no exporta). Aproximación: la cámara sigue al pecho dibujado (nodo 0x1F) en vez de los
        // pies lógicos, para que la cámara no quede dentro del modelo
        let foco = if self.accion == Accion::Tecnica && self.fase == Fase::Secuencia {
            let c = self.nodo_mundo(0x1F);
            [c[0], (c[1] - self.altura * 0.6).max(self.cuerpo.suelo), c[2]]
        } else {
            self.pos
        };
        let entorno = Entorno {
            pos: foco,
            rumbo: self.yaw,
            rumbo_mov: self.rumbo,
            // el centro del rival con SU altura (toOpp.y += BtlOpp_GetHalfHeightDiff): con uno más bajo la cámara
            // mira más hacia abajo. Antes se usaba la altura propia y esa inclinación no salía nunca
            rival: [self.opp[0], self.opp[1] + self.opp_altura.unwrap_or(self.altura) * 0.5, self.opp[2]],
            rival_pelvis: self.rival_pelvis,
            rival_pies: self.opp,
            rival_rumbo: self.rival_yaw,
            rival_alto: self.opp_altura.unwrap_or(self.altura),
            fijado: self.fijado,
            altura: self.altura,
            vuelo: self.vuelo,
            stick_gira: gira,
            stick_x: self.ult_sx,
            sigue_rumbo: dash,
            ritmo_fijo: if ritmo_d0 { 0.25 } else if ritmo_d1 { 0.2 } else { 0.0 },
            reloj_parado: self.reloj_parado(),
            lado_fijo: self.lado_fijo_camara(),
            lado_quieto: matches!(self.accion_choque(), 0xFA | 0x104 | 0x130..=0x132),
            // flag 0xDC: remate 0x66 en su golpe (anim 0x19B) estando cerca (flag 0x13), BtlAct_RushFinishHandler
            fija: self.accion == Accion::Remate && self.id == 0x66 && self.anim == 0x19B && self.cerca_flag,
            sostener: self.sostener_cam > 0,
            fin: !self.tick,
        };
        self.sostener_cam = self.sostener_cam.saturating_sub(1);
        if self.cpu && !self.humano {
            if let Some(v) = crate::camara_juego::vista() {
                v.actualizar(&entorno);
            }
            if self.solo_vista {
                return;
            }
        }
        if self.cpu && !self.humano && !self.cam.con_prioridad() {
            // la cámara del oponente con IA solo se ve en sus cortes con prioridad (`CamaraJuego::prestar`): fuera de
            // ellos solo lleva el yaw, sin otra prueba contra el escenario por cuadro
            self.cam.descansar(&entorno);
        } else if self.humano {
            self.cam.del_rival = true;
            self.cam.actualizar(&entorno);
        } else if self.cpu {
            self.cam.del_rival = true;
            self.cam.actualizar_corte(&entorno);
        } else {
            self.cam.actualizar(&entorno);
        }
    }

    /// Golpe cargado por dirección (condiciones 53..57): arriba 0x47, abajo 0x48, izquierda 0x49, derecha 0x4A; sin
    /// dirección 0x4B en la primera mitad del combo (+0xD60 < 5), 0x4C en la segunda.
    fn smash_por_dir(&self, dir: u8) -> u16 {
        if dir & D_ARRIBA != 0 {
            0x47
        } else if dir & D_ABAJO != 0 {
            0x48
        } else if dir & D_IZQ != 0 {
            0x49
        } else if dir & D_DER != 0 {
            0x4A
        } else if self.rush_paso < 5 {
            0x4B
        } else {
            0x4C
        }
    }

    /// BtlDecide_Main(0x22000) + BtlDecide_Attack(0x201073) dentro del combo y tras los pasos: pasos (DASH +
    /// dirección, cerca), pasos de desvanecimiento (GUARD + dirección, flags2 bit 3, objetivo fijado, ki >= 10000),
    /// combo (toque), golpe cargado (mantener 6), remates (△; arriba / abajo + △), agarre (doble toque, cerca).
    fn decidir_combo(&self, e: &Entrada, ev: &Eventos, p: &Params, cerca: bool, desvanecer: bool) -> Option<Pedido> {
        let mut pd = None;
        // las marcas de BtlDecide_Attack(0x201073): combo, golpe cargado, remates de ↑ / ↓ + △ (0x10 / 0x20), el del
        // paso (0x200000) y el agarre cerca (0x40)
        self.marcar(0x44);
        self.marcar(0x47);
        if p.flags2 & 0x800 != 0 {
            self.marcar(0x5E);
        }
        if p.flags2 & 0x1000 != 0 {
            self.marcar(0x5F);
        }
        self.marcar(self.remate_de_paso(p));
        if cerca {
            self.marcar(0xB4);
        }
        if ev.dash_p && self.fijado && cerca && ev.dir & (D_ABAJO | D_IZQ | D_DER) != 0 {
            pd = Some(Pedido::Paso(if ev.dir & D_ABAJO != 0 { 0 } else if ev.dir & D_IZQ != 0 { 1 } else { 2 }));
        } else if desvanecer && ev.guardia_p && ev.dir != 0 && self.fijado && p.flags2 & 8 != 0
            && self.ki >= p.objetos.ki_desvanecer() {
            // condiciones 29..32: GUARD pulsado + abajo / izquierda / derecha / arriba -> 0x20 / 0x21 / 0x22 / 0x23
            pd = Some(Pedido::Desvanecer(if ev.dir & D_ABAJO != 0 {
                0
            } else if ev.dir & D_IZQ != 0 {
                1
            } else if ev.dir & D_DER != 0 {
                2
            } else {
                3
            }));
        }
        if ev.rush_toque {
            pd = Some(Pedido::Rush);
        } else if ev.rush_mantener6 {
            pd = Some(Pedido::Smash(self.smash_por_dir(ev.dir)));
        } else if e.blast_p && !e.rush && ev.dir & D_ARRIBA != 0 && p.flags2 & 0x800 != 0 {
            pd = Some(Pedido::Remate(0x5E)); // condición 77 -> 0x5E
        } else if e.blast_p && !e.rush && ev.dir & D_ABAJO != 0 && p.flags2 & 0x1000 != 0 {
            pd = Some(Pedido::Remate(0x5F)); // condición 78 -> 0x5F
        } else if e.blast_p && !e.rush && ev.dir == 0 && !e.carga {
            pd = Some(Pedido::Remate(self.remate_de_paso(p))); // condición 66 -> remate del paso
        } else if ev.dash_toque2 && cerca {
            pd = Some(Pedido::Agarre);
        } else if ev.guardia_p && ev.dir == 0 {
            // máscara 0x1000, condición 96 (○ pulsado sin dirección), el último grupo de BtlDecide_Attack: postura 0x68
            pd = Some(Pedido::Postura(0x68));
        }
        pd
    }

    /// Fase "decidir" de las acciones que no son libres: lo que piden (o ponen en cola) según su manejador.
    #[allow(clippy::too_many_arguments)]
    #[inline(never)]
    fn decidir_accion(&mut self, e: &Entrada, ev: &Eventos, p: &Params, cerca: bool, cond4: bool, cond5: bool, dist: f32,
        fw_rival: [f32; 2], hay_dir: bool) -> Option<Pedido> {
        // salida a neutral con BtlDecide_Main(1): andar si hay dirección
        let suelto = if hay_dir { Pedido::Andar } else { Pedido::Neutral };
        match self.accion {
            Accion::ChoqueGolpes => {
                // BtlAct_ClashBlowsHandler fase 1: 0x175 al acabar -> 0xB; 0x176 al acabar -> 0xD5 (la máquina de
                // reacciones de rival::Rival, que la secuencia arranca con `choque.volar`)
                if self.anim == 0x175 && self.termino() {
                    return Some(Pedido::Neutral);
                }
                None // (0x176 acabada: en `ejecutar`)
            }
            Accion::Tecnica if self.fase == Fase::Choque => {
                // BtlAct_ClashStruggleHandler fase 2: 0xC3 -> 0xB, 0xC2 -> 0x104; con el flag 0x72 (la técnica ganadora
                // agarró) la secuencia, que es lo último (`ejecutar_tecnica`). Fase 3: BtlSuper_Leave (el enfriamiento)
                let o = self.choque.orden & (CH_GANA_A | CH_PIERDE_A);
                self.choque.orden = 0;
                if o == 0 || self.agarre_tec.is_some() {
                    return None;
                }
                self.enfriamiento = p.tec[self.tec_ranura.clamp(2, 4) - 2].enfr * 60.0;
                self.salir_lucha();
                Some(if o & CH_PIERDE_A != 0 { Pedido::Choque(0x104) } else { Pedido::Neutral })
            }
            Accion::ChoquePierde => {
                None // (al acabar 0x172, `ejecutar`)
            }
            Accion::ChoqueDesv => {
                // BtlAct_ClashVanishHandler fase 1: con la animación acabada, flag 0xB (oculto) y work[2] + 1 por
                // actualización; a 7, 0xFC. El port no oculta el modelo (ver FALTANTES)
                if self.termino() && self.tick {
                    self.choque.espera += 1;
                    if self.choque.espera >= 7 {
                        return Some(Pedido::Choque(0xFC));
                    }
                }
                None
            }
            Accion::ChoqueIntercambio => {
                // BtlAct_ClashExchangeHandler fase 2 (btl_act_e.c:1633): 0xC5 -> otra 0xFC, 0xC6 -> 0xB; 0xC7 / 0xC8 ->
                // 0x175 / 0x176 sin fundido. Las animaciones 0x175 / 0x176 acaban como en 0xFA (fase 1)
                let o = self.choque.orden;
                if o & CH_OTRA != 0 {
                    self.choque.orden = 0;
                    return Some(Pedido::Choque(0xFC));
                }
                if o & CH_FIN != 0 {
                    self.choque.orden = 0;
                    return Some(Pedido::Neutral);
                }
                if o & (CH_GANA_C | CH_PIERDE_C) != 0 {
                    self.choque.orden = 0;
                    self.fundido(0.0);
                    self.anim(if o & CH_GANA_C != 0 { 0x175 } else { 0x176 }, false);
                }
                if self.anim == 0x175 && self.termino() {
                    return Some(Pedido::Neutral);
                }
                if self.anim == 0x176 && self.termino() && !self.choque.volar {
                    self.choque.volar = true;
                }
                None
            }
            Accion::Carga => {
                // BtlAct_ChargeHandler: sin la condición 19 (CHARGE mantenido) -> 0xB; en 0x36 no decide
                if self.anim == 0x36 {
                    return None;
                }
                if !e.carga {
                    return Some(Pedido::Neutral);
                }
                None
            }
            Accion::Subir => {
                // BtlDecide_Attack(0x70000): 0x10000 = condición 64 (RUSH pulsado sin BLAST) -> 0x59
                if ev.rush_p && !e.blast {
                    return Some(Pedido::Picado);
                }
                // 0x20000 / 0x40000: ki blasts del salto 0xB2 / 0xB3
                if let Some(c) = self.pedir_kb_mov(ev, p, true) {
                    return Some(Pedido::KiBlastSalto(c));
                }
                // condición 11 (ASCEND suelto o DESCEND mantenido) -> 0xB y BtlDecide_Main(0x41): bajar o andar
                if self.anim == 0x18C {
                    return if self.termino() { Some(Pedido::Neutral) } else { None };
                }
                if !e.subir || e.bajar {
                    return Some(if e.bajar && !e.subir { Pedido::Bajar } else { suelto });
                }
                None
            }
            Accion::Bajar => {
                if self.anim == 0x2D {
                    // aterrizaje acabado (work[1]): andar con dirección, si no neutral
                    if self.termino() {
                        return Some(suelto);
                    }
                } else if !e.bajar || e.subir {
                    // condición 13 (DESCEND suelto o ASCEND mantenido) -> 0xB y BtlDecide_Main(0x21): subir o andar
                    return Some(if e.subir && !e.bajar { Pedido::Subir } else { suelto });
                }
                None
            }
            Accion::SubidaRapida | Accion::BajadaRapida => {
                let subir = self.accion == Accion::SubidaRapida;
                if matches!(self.anim, 0x2F | 0x32) {
                    // condición 16 / 18 (ASCEND / DESCEND suelto), sin ki (gasto tipo 2 por actualización) o, bajando,
                    // a menos de 0.3 s del suelo -> animación de parada (fundido 0.15)
                    // subiendo, también al tocar el techo del escenario (flag 0x15)
                    let mut parar = if subir { !e.subir || self.en_techo } else { !e.bajar || self.en_fondo };
                    if !subir && ((self.pos[1] - self.cuerpo.suelo) <= 0.0 || (self.vy < 0.0 && (self.pos[1] - self.cuerpo.suelo) / -self.vy < 0.3 * 30.0)) {
                        parar = true;
                    }
                    if self.tick {
                        let c = p.ki_act(2);
                        if self.gastar_ki(c, false) {
                            parar = true;
                        }
                    }
                    if parar {
                        self.anim_fundido(if subir { 0x30 } else { 0x33 }, false, 0.15);
                    }
                } else if matches!(self.anim, 0x30 | 0x33) && self.termino() {
                    return Some(suelto);
                }
                None
            }
            Accion::DashDragon => {
                let dirigido = self.id == 0x19;
                // BtlMove_IsBlockedByOpponent: el empuje del paso anterior y las alturas solapadas
                let bloqueado = self.bloqueado_empuje();
                match self.anim {
                    0x19 => {
                        // BtlAct_HomingDashHandler: el bloqueo por el rival no para si el rival sale volando (0xD5,
                        // BtlOpp_GetSeenAction); el libre (BtlAct_DragonDashHandler) para siempre
                        let mut parar = bloqueado && !(dirigido && self.rival_id == 0xD5);
                        if self.tick {
                            // menos de 100 km/h de movimiento real (pose +0x40, con los choques: el port lo mide en el
                            // paso anterior × 2) 16 actualizaciones seguidas; gasto de ki por actualización (tipo 0
                            // dirigido, 1 libre)
                            if self.mov_real * 2.0 < kmh(100.0) {
                                self.lento += 1;
                                if self.lento >= 16 {
                                    parar = true;
                                }
                            } else {
                                self.lento = 0;
                            }
                            let c = p.ki_act(if dirigido { 0 } else { 1 });
                            if self.embiste.is_none() && self.gastar_ki(c, false) {
                                parar = true;
                            }
                        }
                        if dirigido && !self.fijado {
                            parar = true; // sin objetivo fijado (flag 5)
                        }
                        // dash dirigido en bucle: BtlDecide_Attack(0x2000), RUSH mantenido (+ dirección, condiciones
                        // 58..62) -> golpe desde el dash 0x55 / 0x56 / 0x53 / 0x54 / 0x57 (Dragon Smash)
                        if dirigido && e.rush {
                            let id = if ev.dir & D_ARRIBA != 0 {
                                0x55
                            } else if ev.dir & D_ABAJO != 0 {
                                0x56
                            } else if ev.dir & D_IZQ != 0 {
                                0x53
                            } else if ev.dir & D_DER != 0 {
                                0x54
                            } else {
                                0x57
                            };
                            return Some(Pedido::DashSmash(id));
                        }
                        // condición 22 (DASH pulsado): media vuelta 0x15; con L (condiciones 20 / 21) además pide
                        // el dash siguiente: el libre, dirigido sin dirección (bit 0) o libre con ella (bit 1); el
                        // dirigido, libre con dirección (bit 0)
                        if ev.dash_p {
                            self.anim(0x15, false);
                            self.trabajo &= !3;
                        }
                        if ev.dash_carga_p {
                            self.trabajo |= if dirigido { if hay_dir { 1 } else { 0 } } else if hay_dir { 2 } else { 1 };
                        }
                        // BtlDecide_Main(0x8000000): dash circular
                        if dirigido && self.puede_dash_circular(ev, hay_dir) {
                            return Some(Pedido::DashCircular);
                        }
                        if parar && self.anim == 0x19 {
                            self.anim(0x1A, false);
                            self.v *= 0.5;
                        }
                    }
                    0x15 => {
                        if dirigido && self.puede_dash_circular(ev, hay_dir) {
                            return Some(Pedido::DashCircular); // BtlDecide_Main(0x8000000)
                        }
                        // condiciones 23 / 24 (DASH y CHARGE mantenidos, sin / con dirección)
                        if ev.dash_carga {
                            if dirigido {
                                if hay_dir {
                                    self.trabajo |= 1;
                                }
                            } else {
                                self.trabajo |= if hay_dir { 2 } else { 1 };
                            }
                        }
                        if self.progreso() > 0.5 {
                            if dirigido && self.trabajo & 1 != 0 {
                                return Some(Pedido::DashDragon(false));
                            }
                            if !dirigido && self.trabajo & 1 != 0 && self.fijado {
                                return Some(Pedido::DashDragon(true));
                            }
                            if !dirigido && self.trabajo & 2 != 0 {
                                return Some(Pedido::DashDragon(false));
                            }
                        }
                    }
                    0x1A => {
                        if bloqueado {
                            self.v = 0.0;
                        }
                        // dirigido: BtlDecide_Attack(3) en la parada (combo, golpe cargado)
                        if dirigido {
                            if ev.rush_toque {
                                return Some(Pedido::Rush);
                            } else if ev.rush_mantener6 {
                                return Some(Pedido::Smash(self.smash_por_dir(ev.dir)));
                            }
                        }
                    }
                    _ => {}
                }
                None
            }
            Accion::Dash => {
                // BtlDecide_Main(0x20001C64): su grupo 0x20000000, el Z-Burst Dash
                if self.puede_dash_z(e, ev, p, hay_dir) {
                    return Some(Pedido::DashZ);
                }
                match self.anim {
                    0xC => {
                        if cond4 {
                            self.trabajo |= 1; // media vuelta pedida durante el arranque
                        }
                    }
                    0xD => {
                        // condición 6: DASH sin mantener 6 actualizaciones y sin dirección -> frenar (0xE)
                        if ev.dash_suelto6 && ev.dir == 0 && self.dir_ant & 0x10 == 0 {
                            self.anim_fundido(0xE, false, 0.15);
                        } else if cond4 || self.trabajo & 1 != 0 {
                            self.anim_fundido(0x15, false, 0.15); // media vuelta
                        }
                    }
                    0x15 => {
                        // BtlAnim_PassedRatio(0.5) + condición 5 -> otro dash con el bono +0.1 (hasta 1.5)
                        if self.progreso() > 0.5 && cond5 {
                            self.bono = (self.bono + 0.1).min(1.5);
                            return Some(Pedido::Dash);
                        }
                    }
                    _ => {}
                }
                // BtlDecide_Main(0x20001C64): salto desde el dash (0x12), subir / bajar en vuelo
                if ev.subir_p && !self.vuelo && !self.agua.hundido && (self.pos[1] - self.cuerpo.suelo) <= 0.0 {
                    return Some(Pedido::Salto(true));
                }
                // (el fin de 0xE / 0x15 va al final: todo lo de abajo le gana)
                // fuera de 0xE gana lo último pedido (btl_act_d.c:854): BtlDecide_Attack(0xC000) (ki blasts del dash
                // 0xB0 / 0xB1), luego la entrada 44 (○ pulsado) -> 0x3E, luego la entrada 64 -> 0x58
                if self.anim != 0xE {
                    if let Some(c) = self.pedir_kb_mov(ev, p, false) {
                        return Some(Pedido::KiBlastDash(c));
                    }
                    if ev.guardia_p {
                        return Some(Pedido::DesvioPaso(true));
                    }
                }
                if self.anim != 0xE && ev.rush_p && !e.blast {
                    return Some(Pedido::PatadaDash); // condición 64 -> 0x58
                }
                if e.subir && self.vuelo && !e.carga && self.anim == 0xE {
                    return Some(Pedido::Subir);
                }
                // work[1]: acabada la parada o la media vuelta, 0xB con BtlDecide_Main(1): con dirección, ya andando
                if matches!(self.anim, 0xE | 0x15) && self.termino() {
                    return Some(suelto);
                }
                None
            }
            Accion::DashCircular => {
                // fase 2 de BtlAct_CircleDashHandler: cerca (flag 0x13) y con el rival dentro de pi/4 (pi/2 en 0x1A)
                // del
                // rumbo de base, BtlDecide_Attack(0x4000000): flags2 & 0x10000 y RUSH pulsado (condiciones 74, 75, 72,
                // 73, 76) -> 0x6D / 0x6E / 0x6B / 0x6C / 0x6E; antes, el ataque de tabla 0x90 (BtlDecide_QueueAttack,
                // △ pulsado,
                // condición 80; con la tabla del roster), que sale en el acto
                let ventana = if self.anim == 0x1A { PI / 2.0 } else { PI / 4.0 };
                if self.cerca_flag && abs(ang(atan2(fw_rival[0], fw_rival[1]) - self.circ_base)) < ventana {
                    if let Some(pd) = self.poner_ataque(0x90, e, ev, p) {
                        return Some(pd);
                    }
                }
                if self.cerca_flag && p.flags2 & 0x10000 != 0 && ev.rush_p {
                    if abs(ang(atan2(fw_rival[0], fw_rival[1]) - self.circ_base)) < ventana {
                        let id = if ev.dir & D_ARRIBA != 0 {
                            0x6D
                        } else if ev.dir & D_ABAJO != 0 {
                            0x6E
                        } else if ev.dir & D_IZQ != 0 {
                            0x6B
                        } else if ev.dir & D_DER != 0 {
                            0x6C
                        } else {
                            0x6E
                        };
                        return Some(Pedido::GolpeCircular(id));
                    }
                }
                None
            }
            Accion::GolpeCircular => {
                // fase 2 de BtlAct_Action6Bto6F: con el golpe dentro (flag 0x5B), el rival visto en 0xD5 -> persecución
                // (BtlDecide_Attack(0x180000)) pasado el 70 %; si no, RUSH (BtlDecide_Attack(1)) pasado el 60 %
                if self.acierto {
                    self.seguir_golpe_guiado(e, ev, p);
                    // (la petición va dentro del mismo `switch` de BtlOpp_GetSeenAction: si el rival ya no está en
                    // 0xD5 / 0xC6 al llegar a ese punto, lo que haya en cola no sale)
                    if matches!(self.rival_id, 0xD5 | 0xC6) && self.cola.is_some() && self.corte < self.progreso() {
                        return self.cola.take();
                    }
                }
                None
            }
            Accion::KiBlastDash | Accion::KiBlastDashCargado => {
                // 0xB0, pasado el 50 %: BtlDecide_Attack(0xC000) deja en cola otro ki blast del dash, que sale al
                // acabar
                // (el flag 0x31 que lo adelanta viene de la animación); al acabar, de vuelta al dash (0xF)
                if self.accion == Accion::KiBlastDash && self.progreso() > 0.5 {
                    if let Some(c) = self.pedir_kb_mov(ev, p, false) {
                        self.cola = Some(Pedido::KiBlastDash(c));
                    }
                }
                let fin = if self.accion == Accion::KiBlastDash { true } else { matches!(self.anim, 0x86 | 0x89 | 0x8C) };
                if fin && self.termino() {
                    return Some(self.cola.take().unwrap_or(Pedido::Dash));
                }
                None
            }
            Accion::KiBlastSalto | Accion::KiBlastSaltoCargado => {
                // al acabar el disparo (0x7A / 0x8F): en vuelo a neutral (0xB), si no cae (0x11)
                let fin = if self.accion == Accion::KiBlastSalto { true } else { self.anim == 0x8F };
                if fin && self.termino() {
                    if self.vuelo {
                        return Some(Pedido::Neutral);
                    }
                    self.caer();
                }
                None
            }
            Accion::Salto => {
                // en el fondo del escenario (flag 0x16) deja de caer: en vuelo a neutral (btl_act_d.c:1020)
                if self.en_fondo {
                    self.vuelo = true;
                    return Some(Pedido::Neutral);
                }
                // BtlDecide_Attack(0x70000) en el despegue y en el aire salvo el aterrizaje 0x22
                // (BtlAct_JumpStartHandler /
                // JumpAirHandler): golpe en picado 0x59 (condición 64) y ki blasts del salto 0xB2 / 0xB3
                if self.anim != 0x22 {
                    if ev.rush_p && !e.blast {
                        return Some(Pedido::Picado);
                    }
                    if let Some(c) = self.pedir_kb_mov(ev, p, true) {
                        return Some(Pedido::KiBlastSalto(c));
                    }
                    // entrada 44 (○ pulsado) -> 0x3F (btl_act_d.c:924 / :1029), antes que BtlDecide_Attack(0x70000)
                    if ev.guardia_p {
                        return Some(Pedido::DesvioPaso(false));
                    }
                }
                // gana lo último que pide el juego: condición 7 (DASH pulsado, con o sin dirección) -> 0xF en vuelo;
                // 12 (DESCEND mantenido) -> 0x15; despegue: 9 (ASCEND pulsado) -> 0x14; en el aire: 10 (mantenido)
                if ev.dash_p && !e.carga {
                    self.vuelo = true;
                    return Some(Pedido::Dash);
                }
                if e.bajar && !self.no_vuela {
                    return Some(Pedido::Bajar);
                }
                if if self.anim == 0x1F { ev.subir_p } else { e.subir } {
                    return Some(Pedido::Subir);
                }
                None
            }
            Accion::Rush => {
                let golpe = matches!(self.anim, 0x37..=0x3A | 0x3C..=0x3F);
                if golpe {
                    if let Some(pd) = self.decidir_combo(e, ev, p, cerca, true) {
                        self.cola = Some(pd);
                    }
                    // fin de la animación (flag 0x31): sale la acción en cola
                    if self.termino() {
                        return self.cola.take();
                    }
                } else if matches!(self.anim, 0x3B | 0x40) {
                    // quinto y décimo golpe: solo encadenan si conectaron (flag 0x5B). El juego pone en cola los
                    // ataques de tabla 0x7B / 0x7C (que siguen el combo en la segunda mitad); aquí, □ tras el 40 %
                    // lleva a la segunda mitad (aproximación hasta portar la tabla 7 de comun 2)
                    if p.ataques.ok {
                        // BtlAct_RushHandler, anim 0x3B con el golpe conectado: pasado el 40 %, el ataque de tabla 0x7B
                        // (abajo, BtlAct_GetHeightRatio < 0.5) o 0x7C (arriba), condición 79 (□ pulsado), y entonces
                        // corte 0.6. La segunda mitad del combo sale de la cola de reposo con el flag 0x86 (registro 5
                        // con el flag 0x200).
                        if self.anim == 0x3B && self.acierto && !self.parado && self.progreso() > 0.4 && self.cola.is_none() {
                            let id = if self.ratio_altura() < 0.5 { 0x7B } else { 0x7C };
                            if let Some(pd) = self.poner_ataque(id, e, ev, p) {
                                self.cola = Some(pd);
                                self.corte = 0.6;
                            }
                        }
                    } else if self.anim == 0x3B && self.acierto && self.progreso() > 0.4 && ev.rush_toque {
                        self.cola = Some(Pedido::Rush);
                        self.corte = 0.6;
                    }
                    // BtlAct_RushHandler, anim 0x3B con el golpe conectado: con flags2 & 2, la condición 42 (✕ pulsado)
                    // pone en cola el paso adelante 0x1F con corte 0.5 (después del 0x7B: la última escrita gana)
                    if self.anim == 0x3B && self.acierto && p.flags2 & 2 != 0 && ev.dash_p {
                        self.cola = Some(Pedido::PasoAdelante1F);
                        self.corte = 0.5;
                    }
                    if self.cola.is_some() && self.corte < self.progreso() {
                        if !p.ataques.ok && matches!(self.cola, Some(Pedido::Rush)) {
                            self.rush_mitad = true; // aproximación sin la tabla
                        }
                        return self.cola.take();
                    }
                } else {
                    // cola de reposo (0 / 0x26): lo pedido sale ya (BtlDecide_Main(0x22000) +
                    // BtlDecide_Attack(0x201073))
                    // y el paso del combo sigue; sin entrada, a neutral cuando deja de estar levantado el flag 0x34
                    // (BTL_ANIM_FLAG_BLENDING: dura el fundido de 0.3 s de BtlAnim_AdvanceThen(idle, 0.3) que abrió la
                    // cola). Antes el port salía en el primer cuadro y el combo volvía a empezar desde el primer golpe
                    if let Some(pd) = self.decidir_combo(e, ev, p, cerca, true) {
                        return Some(pd);
                    }
                    if let Some(pd) = self.cola.take() {
                        return Some(pd);
                    }
                    if self.cont <= 0 {
                        return Some(Pedido::Neutral);
                    }
                }
                None
            }
            Accion::Paso if self.tec_tras_paso.is_some() => {
                // con la técnica ya en cola no se decide nada más: sale pasado el corte del paso o al acabar
                if self.termino() || p.paso_atras < self.progreso() {
                    return self.tec_tras_paso.take().map(Pedido::Tecnica);
                }
                None
            }
            Accion::Paso => {
                if self.termino() {
                    // al acabar, 0xB con BtlDecide_Main(1), o 0x11 con abajo mantenido (IsHeld 0x20: el dash aunque
                    // esté cerca; hacia los lados anda, t49/03), andar, o lo que hubiera en cola
                    return Some(if e.dash && ev.dir & D_ABAJO != 0 {
                        Pedido::Dash
                    } else if hay_dir {
                        Pedido::Andar
                    } else {
                        self.cola.take().unwrap_or(Pedido::Neutral)
                    });
                }
                // tras el 40 %: BtlDecide_Main(0x14000) (pasos a cualquier distancia) + BtlDecide_Attack(0x83)
                if self.cola.is_none() && self.progreso() > 0.4 {
                    let mut pd = None;
                    if ev.dash_p && self.fijado && ev.dir & (D_ABAJO | D_IZQ | D_DER) != 0 {
                        pd = Some(Pedido::Paso(if ev.dir & D_ABAJO != 0 { 0 } else if ev.dir & D_IZQ != 0 { 1 } else { 2 }));
                    } else if ev.dash_p && self.fijado && ev.dir & !D_ARRIBA == 0 && p.flags2 & 1 != 0 {
                        // condición 28: arriba, o sin dirección (DIR_UP de BtlInput_BuildCommands)
                        pd = Some(Pedido::PasoAdelante);
                    }
                    if ev.rush_toque {
                        pd = Some(Pedido::Rush);
                    } else if ev.rush_mantener6 {
                        pd = Some(Pedido::Smash(self.smash_por_dir(ev.dir)));
                    } else if ev.dash_toque2 {
                        pd = Some(Pedido::Agarre);
                    }
                    self.cola = pd;
                }
                // a partir del progreso del parámetro (+0x6C atrás, +0x68 a los lados) sale la cola
                let corte = if self.id == 0x1B { p.paso_atras } else { p.paso_lado };
                if corte < self.progreso() && self.cola.is_some() {
                    return self.cola.take();
                }
                None
            }
            Accion::PasoAdelante if self.id == 0x1F => {
                // BtlAct_StepInHandler, 0x1F (src/battle/btl_act_e.c): BtlDecide_Attack(0x2000030) (el primer grupo que
                // se cumple): 0x10, ↑ + △ (condición 77) con flags2 & 0x800 -> remate 0x5E; 0x20, ↓ + △ (78) con flags2
                // & 0x1000 -> 0x5F; 0x2000000, △ sin dirección (66) -> el remate de BtlParam_GetUnk8A(3). Luego
                // BtlDecide_QueueAttack 0x8F (□), 0x8D (↑ + □) y 0x8E (↓ + □), cada uno encima del anterior. Pasado el
                // 30 %, sale lo que haya en cola
                let c66 = e.blast_p && !e.rush && ev.dir == 0;
                let c77 = e.blast_p && !e.rush && ev.dir & D_ARRIBA != 0;
                let c78 = e.blast_p && !e.rush && ev.dir & D_ABAJO != 0;
                if p.flags2 & 0x800 != 0 {
                    self.marcar(0x5E);
                }
                if p.flags2 & 0x1000 != 0 {
                    self.marcar(0x5F);
                }
                if p.flags2 & 0x20 != 0 && self.blast_cargado_llega && ev.guardia_p {
                    // el primer grupo de 0x2000000 (antes que los de 0x10 / 0x20): flags2 & 0x20, un ki blast cargado
                    // llegando en 5 actualizaciones (BtlMove_IsBlastIncoming(0, 1, 0, 5)) y ○ pulsado (condición 39)
                    // -> desvío 0x3C
                    self.cola = Some(Pedido::Desviar3C);
                } else if c77 && p.flags2 & 0x800 != 0 {
                    self.cola = Some(Pedido::Remate(0x5E));
                } else if c78 && p.flags2 & 0x1000 != 0 {
                    self.cola = Some(Pedido::Remate(0x5F));
                } else if c66 {
                    if let Some(l) = self.remate_lista(p, 3) {
                        self.cola = Some(Self::pedido_remate(l));
                    }
                }
                for id in [0x8Fu16, 0x8D, 0x8E] {
                    if let Some(pd) = self.poner_ataque(id, e, ev, p) {
                        self.cola = Some(pd);
                    }
                }
                if self.progreso() > 0.3 && self.cola.is_some() {
                    return self.cola.take();
                }
                if self.termino() {
                    return Some(Pedido::Neutral);
                }
                None
            }
            Accion::PasoAdelante => {
                // BtlDecide_Attack(0x1C00803) (el primer grupo que se cumple; el 0x800 es el último: ○ pulsado sin
                // dirección, condición 96 -> postura 0x69, o la acción 0x40 con la entrada 1 de +0x88 a 5):
                // combo / golpe cargado; 0x800000, ↑ + △ (condición 77) con flags2 & 0x800 -> lista de
                // BtlParam_GetUnk8A(1) (0x5E, o 0x40 y 0x5E); 0x1000000, ↓ + △ (78) con flags2 & 0x1000 -> la de (2)
                // (0x5F); 0x400000, △ sin dirección (66) -> la de (0). Salen pasado el 50 %; agarre (0x40) al momento
                let c66 = e.blast_p && !e.rush && ev.dir == 0;
                let c77 = e.blast_p && !e.rush && ev.dir & D_ARRIBA != 0;
                let c78 = e.blast_p && !e.rush && ev.dir & D_ABAJO != 0;
                if ev.rush_toque {
                    self.cola = Some(Pedido::Rush);
                } else if ev.rush_mantener6 {
                    self.cola = Some(Pedido::Smash(self.smash_por_dir(ev.dir)));
                } else if let Some(l) = if c77 && p.flags2 & 0x800 != 0 { self.remate_lista(p, 1) } else { None } {
                    self.cola = Some(Self::pedido_remate(l));
                } else if let Some(l) = if c78 && p.flags2 & 0x1000 != 0 { self.remate_lista(p, 2) } else { None } {
                    self.cola = Some(Self::pedido_remate(l));
                } else if let Some(l) = if c66 { self.remate_lista(p, 0) } else { None } {
                    self.cola = Some(Self::pedido_remate(l));
                } else if ev.guardia_p && ev.dir == 0 {
                    self.cola = Some(if p.cadena67[1] == 5 { Pedido::Accion40 } else { Pedido::Postura(0x69) });
                }
                if ev.dash_toque2 && cerca {
                    return Some(Pedido::Agarre);
                }
                if self.progreso() > 0.5 && self.cola.is_some() {
                    return self.cola.take();
                }
                if self.termino() {
                    return Some(Pedido::Neutral);
                }
                None
            }
            Accion::Arrastre => {
                // BtlAct_DragDown fase 2: en 0x197 desde la segunda actualización, si el rival ya no está en 0xBF,
                // 0x198 (sin fundido) y ChrCam_EndCut; fase 1: al acabar 0x28, 0xB
                if self.anim == 0x197 && self.cont > 0 && self.rival_id != 0xBF {
                    self.fundido(0.0);
                    self.anim(0x198, false);
                    self.cam.terminar_corte();
                }
                if self.anim == 0x28 && self.termino() {
                    return Some(Pedido::Neutral);
                }
                None
            }
            Accion::DashZ => {
                // BtlAct_VanishDashHandler fase 2: en 0xC / 0xD, a partir de la actualización 13 o topando con el rival
                // a menos de 45° del frente, 0xE (0.15) — la velocidad de 1000 km/h de su primer cuadro va aquí —; en
                // 0xE, BtlDecide_Attack(3) (combo, golpe cargado) y al acabar 0xB; desde la actualización 7,
                // BtlDecide_Main(0x20000000) (otro Z-Burst Dash)
                let yaw_rival = atan2(fw_rival[0], fw_rival[1]);
                let mut r = None;
                if matches!(self.anim, 0xC | 0xD) {
                    if ev.rush_toque {
                        self.dash_z_toque = 1;
                    } else if ev.rush_mantener6 {
                        self.dash_z_toque = 2;
                    } else if ev.blast_toque {
                        self.dash_z_toque = 3;
                    } else if ev.blast_mantener6 {
                        self.dash_z_toque = 4;
                    }
                    if self.cont >= 13 || (self.bloqueado_empuje() && abs(ang(yaw_rival - self.yaw)) < PI / 4.0)
                    {
                        self.anim_fundido(0xE, false, 0.15);
                        self.v = kmh(1000.0);
                        self.pide_desv |= crate::lineas_desv::APARECE;
                    }
                } else {
                    // not from the game: Square during the dash also counts, tapped or held, and the attack starts on arrival
                    let antes = core::mem::take(&mut self.dash_z_toque);
                    if ev.rush_toque || antes == 1 {
                        r = Some(Pedido::Rush);
                    } else if ev.rush_mantener6 || antes == 2 {
                        r = Some(Pedido::Smash(self.smash_por_dir(ev.dir)));
                    } else if (!self.cpu || self.humano) && self.puede_kb(p, if antes == 4 || ev.blast_mantener6 { 3 } else { 0 }) {
                        // the same with Triangle, that the game doesn't take until the dash is over
                        if ev.blast_toque || antes == 3 {
                            r = Some(Pedido::KiBlast);
                        } else if ev.blast_mantener6 || antes == 4 {
                            r = Some(Pedido::KiBlastCargado);
                        }
                        if r.is_some() && self.fijado {
                            (self.rumbo, self.yaw) = (yaw_rival, yaw_rival);
                        }
                    }
                    if r.is_none() && self.termino() {
                        r = Some(Pedido::Neutral);
                    }
                }
                if self.cont >= 7 && self.puede_dash_z(e, ev, p, hay_dir) {
                    r = Some(Pedido::DashZ);
                }
                r
            }
            Accion::Desviar3C => {
                // BtlAct_Action3C fase 1: al acabar, 0xB. Fase 2: BtlDecide_Main(0x1C6A) (dash, dash dragón, subidas
                // y bajadas, sin portar aquí)
                if self.termino() {
                    return Some(Pedido::Neutral);
                }
                None
            }
            Accion::Vaiven41 => {
                // BtlAct_Action41 fase 2, en el reposo (0 / 0x26): con el flag 0xB5 (el 0x90 del rival) o el rival ya
                // fuera del combo automático 0x45 (BtlOpp_GetSeenAction), 0x6A
                if matches!(self.anim, 0 | 0x26) && (self.rival_90 || !self.rival_en_45) {
                    return Some(Pedido::Contra6A);
                }
                None
            }
            Accion::Onda42 => if self.termino() { Some(Pedido::Neutral) } else { None },
            Accion::RushAuto45 => None, // sin fase de decisión
            // BtlAct_Action39 fase 1: al acabar 0xEC, BtlDecide_QueueAttack(BtlAct_GetEvasionAttack) y esa acción
            Accion::ZCounter39 => if self.termino() { Some(Pedido::EsquivaPagada) } else { None },
            Accion::Contra6A => {
                // BtlAct_Action6A fase 2: con el golpe conectado (flag 0x5B), BtlDecide_QueueAttack(0xA2) y pasado el
                // 60 % sale lo que haya en cola; fase 1: al acabar, 0xB
                if self.acierto {
                    if let Some(pd) = self.poner_ataque(0xA2, e, ev, p) {
                        self.cola = Some(pd);
                    }
                    if self.progreso() > 0.6 && self.cola.is_some() {
                        return self.cola.take();
                    }
                }
                if self.termino() {
                    return Some(Pedido::Neutral);
                }
                None
            }
            Accion::PrevioRemate => {
                // BtlAct_Action40 fase 2: pasado el 60 %, lo que haya en cola; fase 1: al acabar, 0xB
                if self.progreso() > 0.6 && self.cola.is_some() {
                    return self.cola.take();
                }
                if self.termino() {
                    return Some(Pedido::Neutral);
                }
                None
            }
            Accion::Absorber3D => {
                // BtlAct_Action3D fase 2: sin GUARD (condición 34 falsa) -> 0xB
                if self.tick && !e.guardia {
                    return Some(Pedido::Neutral);
                }
                None
            }
            Accion::Desviar3B => {
                // BtlAct_Action3B fase 2: la entrada 43 vuelve a poner 4; sin GUARD (condición 34 falsa), 0; cada
                // evento 0x31 de la animación (al final de 0xF9 / 0xFA, 12 fotogramas: medido en PCSX2, t16/08) quita
                // uno: a 0 neutral, si no la otra animación
                if self.tick {
                    if self.lado_p {
                        self.cont = 4;
                    }
                    if !e.guardia {
                        self.cont = 0;
                    }
                    if self.termino() {
                        self.cont -= 1;
                        if self.cont <= 0 {
                            return Some(Pedido::Neutral);
                        }
                        let otra = if self.anim == 0xF9 { 0xFA } else { 0xF9 };
                        self.anim(otra, false);
                    }
                }
                None
            }
            Accion::Detras => {
                // BtlAct_VanishBehindHandler fase 2: BtlDecide_Attack(3) si no hay nada en cola; contador a 0 ->
                // neutral o la cola
                if self.cola.is_none() {
                    if ev.rush_toque {
                        self.cola = Some(Pedido::Rush);
                    } else if ev.rush_mantener6 {
                        self.cola = Some(Pedido::Smash(self.smash_por_dir(ev.dir)));
                    }
                }
                if self.trabajo & 1 != 0 && self.cont <= 0 {
                    return Some(self.cola.take().unwrap_or(Pedido::Neutral));
                }
                None
            }
            Accion::Desvanecer => {
                // BtlDecide_Attack(3) si no hay nada en cola; al acabar el contador, neutral o la cola
                if self.cola.is_none() {
                    if ev.rush_toque {
                        self.cola = Some(Pedido::Rush);
                    } else if ev.rush_mantener6 {
                        self.cola = Some(Pedido::Smash(self.smash_por_dir(ev.dir)));
                    }
                }
                if self.trabajo & 1 != 0 && self.cont <= 0 {
                    return Some(self.cola.take().unwrap_or(Pedido::Neutral));
                }
                None
            }
            Accion::Smash => {
                let preparando = matches!(self.anim, 0x4A | 0x4B | 0x4D | 0x4E | 0x50 | 0x51 | 0x53 | 0x54 | 0x56 | 0x57 | 0x59 | 0x5A);
                if preparando && self.smash_total {
                    // 0x4D..0x52: la preparación y la carga no deciden nada
                } else if preparando && !self.carga_perfecta {
                    // condición 63 (RUSH sin mantener): soltar. Con la carga recién completa (+0xD84 == 1) el golpe
                    // se lanza contra el rival (flag 0x84); si no, pasa a la siguiente animación (bit 2)
                    // (la fase 2 del juego ya ve el final de la carga que marcó BtlAnim_Advance en la fase 1)
                    let fin_carga = matches!(self.anim, 0x4B | 0x4E | 0x51 | 0x54 | 0x57 | 0x5A) && self.termino();
                    if !e.rush || fin_carga {
                        self.trabajo |= 1;
                    }
                    if self.trabajo & 1 != 0 {
                        if self.carga_llena == 1 {
                            self.carga_perfecta = true;
                            self.cont = 0;
                        } else if self.carga_llena > 0 && self.potenciado && p.flags3 & 0x200 != 0 && cerca {
                            // ya cargado, en Max Power con la habilidad 0x200 (BtlAct_TestPoweredSkill) y cerca (flag
                            // 0x13): golpe cargado a tope 0x4D..0x52, que vuelve a empezar su animación sin fundido y
                            // pide el corte común 0x1C..0x1F (BtlAct_SmashFullHandler)
                            let (id, a, corte) = match self.id {
                                0x47 => (0x4D, 0x50, 0x1E),
                                0x48 => (0x4E, 0x53, 0x1F),
                                0x49 => (0x4F, 0x56, 0x1C),
                                0x4A => (0x50, 0x59, 0x1D),
                                0x4B => (0x51, 0x4A, 0x1E),
                                _ => (0x52, 0x4D, 0x1E),
                            };
                            self.id = id;
                            self.smash_total = true;
                            self.carga_n = 1.0;
                            self.fundido(0.0);
                            self.reiniciar_anim(a);
                            self.bucle = false;
                            if let Some(c) = crate::camara_juego::corte_comun(corte) {
                                self.cam.corte(c, 0.0, None);
                            }
                            self.linea(&[b"golpe cargado a tope"]);
                            return None;
                        } else {
                            self.trabajo |= 2;
                        }
                    }
                    if self.trabajo & 2 != 0 && self.tick {
                        let a = self.anim + 1;
                        self.anim(a, false);
                    }
                } else if !preparando {
                    // golpe: si conectó, □ sigue el combo pasado el 60 % (BtlDecide_Attack(1)); con el rival saliendo
                    // volando (0xD5), la persecución (BtlDecide_Attack(0x180000)) pasado el 70 %
                    if self.acierto {
                        if self.cola.is_none() {
                            if let Some(pd) = self.persecucion(e, ev, p) {
                                self.cola = Some(pd);
                                self.corte = 0.7;
                            }
                        }
                        // rival en 0xD4 (golpe medio): BtlDecide_Main(8), X mantenido y lejos -> dash 0xF; en
                        // cualquier otra
                        // reacción, el combo. El golpe a tope (0x4D..0x52) solo tiene la persecución
                        if self.cola.is_none() && !self.smash_total {
                            if self.rival_id == 0xD4 {
                                if e.dash && !e.carga && !cerca {
                                    self.cola = Some(Pedido::Dash);
                                    self.corte = 0.7;
                                }
                            } else if self.rival_id != 0xD5 && ev.rush_toque {
                                self.cola = Some(Pedido::Rush);
                                self.corte = 0.6;
                            }
                        }
                        if self.cola.is_some() && self.corte < self.progreso() {
                            return self.cola.take();
                        }
                    }
                    if !self.smash_total {
                        if let Some(pd) = self.cancelar_en_c9(ev, 0.6) {
                            return Some(pd);
                        }
                    }
                    if self.termino() {
                        return Some(Pedido::Neutral);
                    }
                }
                None
            }
            Accion::DashSmash => {
                // acercamiento / carga: condición 63 (RUSH sin mantener) o sin objetivo fijado suelta el golpe
                if matches!(self.anim, 0x5C | 0x5F | 0x62 | 0x65 | 0x68) && !e.rush {
                    self.trabajo |= 2;
                }
                if matches!(self.anim, 0x5D | 0x60 | 0x63 | 0x66 | 0x69) {
                    if !e.rush || !self.fijado {
                        self.trabajo |= 2;
                    }
                    if self.trabajo & 2 != 0 {
                        let a = self.anim + 1;
                        self.anim(a, false);
                    }
                }
                // golpe que conecta: persecución con el rival volando (pasado el 70 %) o combo con □ (60 %)
                if matches!(self.anim, 0x5E | 0x61 | 0x64 | 0x67 | 0x6A) && self.acierto {
                    self.seguir_golpe_guiado(e, ev, p);
                    // (la petición va dentro del mismo `switch` de BtlOpp_GetSeenAction: si el rival ya no está en
                    // 0xD5 / 0xC6 al llegar a ese punto, lo que haya en cola no sale)
                    if matches!(self.rival_id, 0xD5 | 0xC6) && self.cola.is_some() && self.corte < self.progreso() {
                        return self.cola.take();
                    }
                }
                None
            }
            Accion::AtaqueDesv => {
                // tras el golpe que conecta con el rival volando: otra persecución pasado el 70 % (fase 2 de
                // BtlAct_SmashVanishHandler)
                if self.va_paso == 2 && self.acierto {
                    // mirar la entrada y pedir la acción, las dos solo con el rival visto en 0xD5 (btl_act_a.c:1547):
                    // el
                    // que rebota (0xDD) antes del 70 % del golpe ya no se puede perseguir
                    if self.rival_id == 0xD5 && self.cola.is_none() {
                        self.cola = self.persecucion(e, ev, p);
                    }
                    if self.rival_id == 0xD5 && self.cola.is_some() && self.progreso() > 0.7 {
                        return self.cola.take();
                    }
                }
                None
            }
            Accion::Remate => {
                match self.anim {
                    // carga: condición 67 (BLAST sin mantener) suelta el golpe
                    0x42 | 0x45 | 0x48 | 0x57 | 0x5A | 0x91 | 0x19A => {
                        if !e.blast {
                            let a = self.anim + 1;
                            self.anim(a, false);
                        }
                    }
                    0x43 => {
                        // BtlAct_RushFinishHandler, anim 0x43 (remate 0x5E) con el golpe conectado: con el rival
                        // lanzado
                        // (0xCE), la condición 42 (X pulsado) pone en cola el dash de persecución 0x34, con corte en
                        // (fotograma del golpe + 20) / largo entre 0.2 y 0.8; nada de combo
                        if self.acierto {
                            if self.rival_id == 0xCE {
                                self.marcar(0x34); // btl_act_a.c:1733
                            }
                            if self.rival_id == 0xCE && ev.dash_p {
                                let golpe = self.golpe.filter(|g| g.0 == 0x43).map(|g| g.1).unwrap_or(0.0);
                                self.corte = if self.largo > 0.0 { ((golpe + 20.0) / self.largo).clamp(0.2, 0.8) } else { 0.8 };
                                self.cola = Some(Pedido::DashPersecucion);
                            }
                            if self.cola.is_some() && self.corte < self.progreso() {
                                return self.cola.take();
                            }
                        }
                        if self.termino() {
                            return Some(Pedido::Neutral);
                        }
                    }
                    0x46 | 0x49 | 0x58 | 0x5B | 0x92 | 0x93 => {
                        if self.acierto {
                            // los ataques de tabla de cada remate (0x93: sin lista; es de la 0x63, que el juego no pasa
                            // por aquí), corte 0.4; 0x61 solo con la carga llena (+0xD78 > 0.99)
                            if !self.parado && self.anim != 0x93 {
                                let lista: &[u16] = match self.id {
                                    0x5F => &[0x80, 0x70],
                                    0x60 => &[0x7E, 0x74],
                                    0x61 if self.carga_n > 0.99 => &[0x73, 0x96],
                                    0x62 => &[0x82],
                                    0x64 => &[0x99, 0x85],
                                    0x65 => &[0x99, 0x84],
                                    _ => &[],
                                };
                                for &id in lista {
                                    if let Some(pd) = self.poner_ataque(id, e, ev, p) {
                                        self.cola = Some(pd);
                                        self.corte = 0.4;
                                        break;
                                    }
                                }
                            }
                            // BtlDecide_Attack(3): combo o golpe cargado, corte 0.6
                            if ev.rush_toque || ev.rush_mantener6 {
                                self.cola = Some(if ev.rush_toque { Pedido::Rush } else { Pedido::Smash(self.smash_por_dir(ev.dir)) });
                                self.corte = 0.6;
                            }
                            if self.cola.is_some() && self.corte < self.progreso() {
                                return self.cola.take();
                            }
                        }
                        if self.termino() {
                            return Some(Pedido::Neutral);
                        }
                    }
                    0x19C => {
                        // BtlAct_RushFinishHandler, anim 0x19C (remate 0x63 tras sus tres partes,
                        // src/battle/btl_act_a.c) con el golpe conectado (flag 0x5B): el ataque de tabla 0x93 si el
                        // cabeceo de lanzamiento del registro 0x86 no baja de 10° (BtlAtk_GetLaunchAngleBOf), si no
                        // 0xA3, corte 0.9; con el rival fuera de 0xD5, BtlDecide_Attack(3) (combo o golpe cargado),
                        // corte 0.6
                        if self.acierto {
                            if !self.parado {
                                let b = p.registro(0x86).map(|r| r.lanz_b).unwrap_or(0) as f32;
                                let id = if !(b < 10.0) { 0x93 } else { 0xA3 };
                                if let Some(pd) = self.poner_ataque(id, e, ev, p) {
                                    self.cola = Some(pd);
                                    self.corte = 0.9;
                                }
                            }
                            if self.rival_id != 0xD5 && (ev.rush_toque || ev.rush_mantener6) {
                                self.cola = Some(if ev.rush_toque {
                                    Pedido::Rush
                                } else {
                                    Pedido::Smash(self.smash_por_dir(ev.dir))
                                });
                                self.corte = 0.6;
                            }
                            if self.cola.is_some() && self.corte < self.progreso() {
                                return self.cola.take();
                            }
                        }
                        if self.termino() {
                            return Some(Pedido::Neutral);
                        }
                    }
                    _ => {}
                }
                None
            }
            Accion::Girar3A => {
                // BtlAct_Action3A fase 1: al acabar 0xEE, 0xB y la cola (gana lo último pedido: la cola si la hay)
                if self.termino() {
                    // fase 3 (flag 0x33): el giro de la raíz de 0xEE pasa al rumbo (BtlChar_ApplyRootYaw,
                    // btl_char_ctl_d.c:132). El port no lee ese giro: queda de cara al rival (aproximación)
                    let y = atan2(fw_rival[0], fw_rival[1]);
                    self.rumbo = y;
                    self.yaw = y;
                    return Some(self.cola.take().unwrap_or(Pedido::Neutral));
                }
                None
            }
            Accion::DesvioPaso => {
                // BtlAct_Action3E / Action3F fase 2 (btl_act_c.c:1101 / :1140). Gana lo último pedido: los ki blasts
                // (BtlDecide_Attack 0xC000 / 0x60000), luego la patada 0x58 / el picado 0x59 (entrada 64), luego la
                // cola
                let aire = self.id == 0x3E;
                if let Some(c) = self.pedir_kb_mov(ev, p, !aire) {
                    return Some(if aire { Pedido::KiBlastDash(c) } else { Pedido::KiBlastSalto(c) });
                }
                if ev.rush_p && !e.blast {
                    return Some(if aire { Pedido::PatadaDash } else { Pedido::Picado });
                }
                // entrada 44 (○ pulsado) pasado el 40 %: otro paso en la cola; BtlAnim_PassedRatio(0.7) la toma (una
                // vez: pedida después, se pierde al acabar)
                // GetProgress con el fotograma de esta actualización (PCSX2: ○ en el fotograma 16 de 37 encadena)
                let pr = if self.largo > 0.0 { (self.f / self.largo).min(1.0) } else { 1.0 };
                if pr > 0.4 && ev.guardia_p {
                    self.cola = Some(Pedido::DesvioPaso(aire));
                }
                if self.trabajo & 4 == 0 && pr >= 0.7 {
                    self.trabajo |= 4;
                    if let Some(c) = self.cola.take() {
                        return Some(c);
                    }
                }
                if aire {
                    // al acabar 0xFB, el dash 0xF (BtlAct_DashMoveHandler sigue en su bucle 0xD)
                    if self.termino() {
                        return Some(Pedido::Dash);
                    }
                } else if (self.pos[1] - self.cuerpo.suelo) <= 0.0 && self.progreso() > 0.0 {
                    return Some(Pedido::Neutral); // flag 0xF: en el suelo -> 0xB
                } else if self.termino() {
                    self.caer(); // al acabar 0xFC, el salto en el aire 0x11
                }
                None
            }
            Accion::PatadaDash => {
                if self.anim == 0x6C && !e.rush {
                    self.anim(0x6D, false); // condición 65 (RUSH sin mantener)
                }
                if self.anim == 0x6D {
                    if self.acierto {
                        // BtlAct_FlyingKickHandler: primero los ataques de tabla 0x87 / 0x77 (los dos piden al rival en
                        // 0xC6; ↓ + △ / △), corte 0.4; luego el combo (BtlDecide_Attack(1)), corte 0.6
                        if !self.parado {
                            for id in [0x87u16, 0x77] {
                                if let Some(pd) = self.poner_ataque(id, e, ev, p) {
                                    self.cola = Some(pd);
                                    self.corte = 0.4;
                                    break;
                                }
                            }
                        }
                        if ev.rush_toque {
                            self.cola = Some(Pedido::Rush);
                            self.corte = 0.6;
                        }
                        if self.cola.is_some() && self.corte < self.progreso() {
                            return self.cola.take();
                        }
                    }
                    if self.termino() {
                        return Some(Pedido::Neutral);
                    }
                }
                None
            }
            Accion::Picado => {
                match self.anim {
                    // condición 65 (RUSH sin mantener): suelta el golpe
                    0x6F if !e.rush => self.anim(0x70, false),
                    0x70 => {
                        if self.acierto {
                            // flags2 0x400000 + BLAST pulsado: remate 0x5F pasado el 30 %; combo pasado el 60 %. La marca
                            // es lo que le dice a la IA que puede (BtlColl_AddActionBit, btl_act_a.c:1373; condición 0x47):
                            // sin ella no seguía nunca el picado con el remate
                            if p.flags2 & 0x400000 != 0 {
                                self.marcar(0x5F);
                            }
                            if p.flags2 & 0x400000 != 0 && e.blast_p {
                                self.cola = Some(Pedido::Remate(0x5F));
                                self.corte = 0.3;
                            }
                            if ev.rush_toque {
                                self.cola = Some(Pedido::Rush);
                                self.corte = 0.6;
                            }
                            if self.cola.is_some() && self.corte < self.progreso() {
                                return self.cola.take();
                            }
                        }
                        if self.termino() {
                            return Some(Pedido::Neutral);
                        }
                    }
                    _ => {}
                }
                None
            }
            Accion::Agarre => {
                if matches!(self.anim, 0x95 | 0x9D | 0x98 | 0x187 | 0x18A) && self.termino() {
                    return Some(Pedido::Neutral);
                }
                // BtlAct_SlamThrow fase 2 en 0x99 (work[2] por actualización): acaba en el suelo (flag 0xF), cuando el
                // rival ya no está en 0xBC o en la actualización 91 -> 0x98 (sin fundido) y la vertical a 0. Sin los
                // límites del escenario (0x16, 0x17) ni la prueba del nivel del agua (parámetro 0x400)
                if self.estampa && self.anim == 0x99 && self.tick {
                    self.estampa_t += 1;
                    // (tocó el suelo en alguno de los dos pasos de la actualización)
                    if self.cuerpo.en_suelo || self.cuerpo.en_suelo_antes || self.altura_sobre_suelo() <= 0.0
                        || self.rival_id != 0xBC || self.estampa_t > 90 || self.ring.borde
                    {
                        self.fundido(0.0);
                        self.anim(0x98, false);
                        self.vy = 0.0;
                    }
                }
                None
            }
            Accion::Repelido => {
                // BtlAct_HitStaggerHandler: al acabar la animación, BtlAct_GetIdleFollowUp (neutral en el suelo o en
                // vuelo). Los cortes de la decisión (BtlDecide_Main 0x840000 / 0x10000000) no se portan
                if self.termino() {
                    return Some(Pedido::Neutral);
                }
                None
            }
            Accion::Guardia => {
                if !e.guardia {
                    return Some(Pedido::Neutral); // condición 34 falsa -> 0xB
                }
                // BtlDecide_Main(0x1000000) (btl_act_h_b.c:2284): flags2 & 0x20, un ki blast llegando (90
                // actualizaciones) y la entrada 43 -> 0x3B; con BtlParam_GetFlags & 2, la absorción 0x3D, que también
                // cuenta las técnicas que llegan (BtlMove_IsBlastIncoming(1, 1, 1), t42/03)
                let absorbe = p.flags & 2 != 0;
                let llega = self.blast_llega_90 || (absorbe && self.tec_llega_90);
                if p.flags2 & 0x20 != 0 && llega && self.lado_p {
                    return Some(if absorbe { Pedido::Absorber3D } else { Pedido::Desviar3B });
                }
                // BtlDecide_Attack(0x400): condición 95 -> 0x67
                if e.blast_p {
                    return Some(Pedido::Postura(0x67));
                }
                None
            }
            Accion::AtaqueTabla if matches!(self.id, 0x92 | 0x9B | 0xAB) && self.anim == 0x197 => {
                // BtlAct_AttackDashHandler fase 2, en 0x197: más de 20 actualizaciones -> golpe 0x198 a media
                // velocidad; con el golpe conectado o un choque (flags 0x5B / 0x5D; el port no tiene choques),
                // velocidad 0 y golpe. En 0x198, la decisión de los ataques de tabla (abajo)
                if self.tick && !self.tiempo_parado() {
                    self.cont += 1;
                    let mut fin = false;
                    if self.cont > 20 {
                        fin = true;
                        self.v *= 0.5;
                    }
                    if self.acierto {
                        fin = true;
                        self.v = 0.0;
                    }
                    if fin {
                        self.anim(0x198, false);
                        self.toque = false; // BtlChar_ClearFlag(chr, 0x4F)
                    }
                }
                None
            }
            Accion::AtaqueTabla if self.id == 0x99 && matches!(self.anim, 0x2D | 0x19) => {
                // BtlAct_AttackVolleyDashHandler fase 2, en 0x19: más de 23 actualizaciones o el golpe parado (flag
                // 0x5C) -> golpe 0x1A (fundido 0.15); también la cuarta vez que encuentra bajado el flag 0x4F (lo baja
                // el contacto, BtlHit_CheckTouch; se vuelve a armar a las 2 actualizaciones). En 0x1A, la decisión de
                // los ataques de tabla (abajo)
                if self.anim == 0x19 && self.tick && !self.tiempo_parado() {
                    let mut fin = false;
                    // el 0x4F bajado (por un contacto): a las 2 actualizaciones se vuelve a armar; la cuarta vez que
                    // se encuentra bajado, el golpe
                    if !self.toque && self.anim_ejec == 0x19 {
                        if self.toque_pausa > 0 {
                            self.toque_pausa -= 1;
                            if self.toque_pausa == 0 {
                                self.toque = true;
                            }
                        } else {
                            self.toque_pausa = 2;
                            self.toque_rafagas += 1;
                            fin = self.toque_rafagas >= 4;
                        }
                    }
                    self.cont += 1;
                    if self.cont > 23 || self.parado {
                        fin = true;
                    }
                    if fin {
                        self.anim_fundido(0x1A, false, 0.15);
                    }
                }
                None
            }
            Accion::AtaqueTabla if self.id == 0x95 => {
                // BtlAct_KiVolley95: diez disparos y 0xB
                if self.cont >= 10 && self.termino() {
                    return Some(Pedido::Neutral);
                }
                None
            }
            Accion::AtaqueTabla => {
                // BtlAct_DecideAttackFollow: con el golpe conectado (flag 0x5B), los siguientes del registro
                // (BtlDecide_QueueAttack); con el flag 1, BtlDecide_Attack(0x80000) (dash dirigido); con el 2,
                // BtlDecide_Attack(0x100000) (0x9B y desvanecidos); con el 4, el combo (BtlDecide_Attack(1),
                // condición 52); con el 8, la condición 52 (□ en toque) pone en cola el combo rápido 0x46; en ese
                // orden, la última escrita gana; pasado `corte_en` sale lo que haya en cola. Sin portar: los flags
                // 0x100 / 0x200 (BtlAct_QueueComboFinish: en Max Power, BLAST pulsado pone una técnica como remate,
                // las formas rápidas 0x115..0x128) y la parada por choque (flag 0x5D).
                if self.acierto && !self.parado {
                    for i in 0..2 {
                        let f = self.atk.sigue[i];
                        if f >= 0 {
                            if let Some(pd) = self.poner_ataque(0x70 + f as u16, e, ev, p) {
                                self.cola = Some(pd);
                                self.atk.encadenado = true;
                            }
                        }
                    }
                    if self.atk.flags & 1 != 0 {
                        if let Some(pd) = self.ataque_80000(ev, p) {
                            self.cola = Some(pd);
                            self.atk.encadenado = false;
                        }
                    }
                    if self.atk.flags & 2 != 0 {
                        if let Some(pd) = self.ataque_100000(e, ev, p) {
                            self.cola = Some(pd);
                            self.atk.encadenado = false;
                        }
                    }
                    if self.atk.flags & 4 != 0 && ev.rush_toque {
                        self.cola = Some(Pedido::Rush);
                        self.atk.encadenado = false;
                    }
                    if self.atk.flags & 8 != 0 && ev.rush_toque {
                        self.cola = Some(Pedido::RushRapido);
                        self.atk.encadenado = false;
                    }
                    // flags 0x100 y 0x200: BtlAct_QueueComboFinish (el remate de técnica en Max Power)
                    for bit in [0x100u16, 0x200] {
                        if self.atk.flags & bit != 0 {
                            if let Some(pd) = self.remate_tecnica(e, p) {
                                self.cola = Some(pd);
                                self.atk.encadenado = false;
                            }
                        }
                    }
                    if self.cola.is_some() && self.atk.corte_en < self.progreso() {
                        return self.cola.take();
                    }
                }
                // BtlAct_RequestAttackEnd al acabar la última parte: 0xB (0xC con el flag 0x5C y el flag 0x400; el port
                // no tiene la 0xC, que es una espera en neutral: 0xB)
                if self.atk_parte + 1 >= self.atk.partes && self.termino() {
                    return Some(Pedido::Neutral);
                }
                None
            }
            Accion::DashPersecucion => {
                // fase 2: el ataque de tabla 0x9C (△) sale en el acto; la condición 52 (□ en toque) pide el combo
                // rápido 0x46 y la 93 (✕ pulsado, BTLC_DASH_P4) el agarre 0xB5; si salen varios, la última petición
                // gana
                // (0xB5, luego 0x46, luego 0x9C). Al acabar la parada 0x25 -> 0xB
                let mut r = self.poner_ataque(0x9C, e, ev, p);
                if ev.rush_toque {
                    r = Some(Pedido::RushRapido);
                }
                if ev.dash_p {
                    r = Some(Pedido::AgarreDash);
                }
                if r.is_some() {
                    return r;
                }
                if self.anim == 0x25 && self.termino() {
                    return Some(Pedido::Neutral);
                }
                None
            }
            Accion::RushRapido => {
                // BtlAct_RushRapidHandler fase 2, en 0x3C..0x3F y en el reposo 0 / 0x26 (en 0x40, nada): en Max Power
                // (flag 6) con la habilidad del 0xAC (BtlAct_TestAttackSkill(0x3C)) y sin el flag del miembro +0x30
                // (BtlChar_TestMemberUnk70; el port no lo tiene: nunca), el ataque de tabla 0xAC; si no, el 0x9D
                // (BtlDecide_QueueAttack). La condición 52 (□ en toque) pone en cola otra 0x46 (la última escrita
                // gana). Lo que haya en cola sale con el golpe conectado (flag 0x5B): en el reposo en el acto, en
                // 0x3C..0x3F con el flag 0x31 (al acabar la animación, como el combo)
                let golpe = matches!(self.anim, 0x3C..=0x3F);
                let reposo = matches!(self.anim, 0 | 0x26);
                if golpe || reposo {
                    if p.ataques.ok {
                        let id = if self.potenciado && Self::habilidad_ataque(p, p.ataques.t[0x3C].habilidad) {
                            0xAC
                        } else {
                            0x9D
                        };
                        if let Some(pd) = self.poner_ataque(id, e, ev, p) {
                            self.cola = Some(pd);
                        }
                    }
                    if ev.rush_toque {
                        self.cola = Some(Pedido::RushRapido);
                    }
                    if (reposo || self.termino()) && self.acierto && self.cola.is_some() {
                        return self.cola.take();
                    }
                }
                // fase 1, reposo: sin el flag 0x34 (el fundido de 0.3 s que lo abrió) -> 0xB
                if reposo && self.cont <= 0 {
                    return Some(Pedido::Neutral);
                }
                None
            }
            Accion::DesvAtaque => {
                // paso 1 (pegado al rival): sale lo que haya en cola (la segunda previa o el ataque)
                if self.desv_paso >= 2 {
                    return Some(self.siguiente_de_previa());
                }
                None
            }
            Accion::AparecerDetras | Accion::AparecerDelante => {
                if self.trabajo & 1 != 0 {
                    return Some(self.siguiente_de_previa());
                }
                None
            }
            Accion::Deslizar => {
                // BtlAct_SlideToAttackHandler fase 1: a la cuarta actualización, lo que haya en cola
                if self.desliz_n >= 4 {
                    return Some(self.siguiente_de_previa());
                }
                None
            }
            Accion::CarreraPrevia => {
                // BtlAct_RushToAttackHandler fase 2, en 0xD: llega si el tiempo hasta encontrarse
                // (BtlOpp_GetClosingTime) es menor que el plazo del ataque, si topa con el rival
                // (BtlMove_IsBlockedByOpponent) o sin el objetivo fijado; atascado tras 8 actualizaciones seguidas
                // por debajo de 100 km/h. Al llegar o atascarse, velocidad 0: llegando, el ataque en cola; atascado,
                // la parada 0xE. En la fase 1, 0xE al acabar -> 0xB
                if self.anim == 0xD && self.tick && !self.tiempo_parado() {
                    let mut llega = self.tiempo_encuentro() < self.atk_sig.plazo_t || self.bloqueado_empuje();
                    let vel = self.vel_actualizacion();
                    if (vel[0] * vel[0] + vel[1] * vel[1] + vel[2] * vel[2]).raiz() < kmh(100.0) {
                        self.atasco = self.atasco.saturating_add(1);
                    } else {
                        self.atasco = 0;
                    }
                    let atascado = self.atasco >= 8;
                    if !self.fijado {
                        llega = true;
                    }
                    if llega || atascado {
                        self.v = 0.0;
                        if !atascado {
                            return Some(self.siguiente_de_previa());
                        }
                        self.anim(0xE, false);
                    }
                }
                if self.anim == 0xE && self.termino() {
                    return Some(Pedido::Neutral);
                }
                None
            }
            Accion::SaltoAtras => {
                // BtlAct_HopBackAttackHandler fase 1: pasada la mitad de la animación, lo que haya en cola
                if self.progreso() > 0.5 {
                    return Some(self.siguiente_de_previa());
                }
                None
            }
            Accion::Postura67 => {
                // fase 2: con el flag 0x70 (un golpe contra la postura con el resultado 7), BtlAct_GetChainAction de
                // la entrada 0 de +0x88 (0x67 / 0x68) o la 1 (0x69); va después de la fase 1 y la última petición gana
                if self.contra_70 {
                    self.contra_70 = false;
                    let kind = p.cadena67[if self.postura == 0x69 { 1 } else { 0 }];
                    return Some(self.accion_cadena(kind, e, ev, p));
                }
                // fase 1, al acabar la animación: sin ki -> 0x38; sin GUARD mantenido (condición 34 falsa) -> 0xB (la
                // última petición gana)
                if self.termino() {
                    let mut r = None;
                    if self.ki <= 0.0 {
                        r = Some(Pedido::Guardia);
                    }
                    if !e.guardia {
                        r = Some(Pedido::Neutral);
                    }
                    return r;
                }
                None
            }
            Accion::Burla => {
                // BtlAct_Action43: sin fase de decisión; al acabar la animación -> 0xB
                if self.termino() {
                    return Some(Pedido::Neutral);
                }
                None
            }
            Accion::Habilidad => {
                let h = p.hab[self.hab_ranura];
                match self.id {
                    0x101 | 0x102 => {
                        // BtlAct_SkillInstant: 0xB, o la guardia (BtlDecide_Main(0x80000), condición 34)
                        Some(if e.guardia { Pedido::Guardia } else { Pedido::Neutral })
                    }
                    0xFF | 0x100 => {
                        // BtlAct_SkillTeleport: tras la animación, 9 actualizaciones de desvanecimiento -> 0xB
                        if self.hab_t >= 9 { Some(Pedido::Neutral) } else { None }
                    }
                    _ => {
                        // BtlAct_SkillBasic: al acabar la animación -> 0xB (atributo 0x80: se aplica ahora)
                        if self.termino() {
                            if h.flags & 0x80 != 0 {
                                self.aplicar_habilidad(&h, p);
                            }
                            self.hab_cine = false;
                            // fase 3 (btl_act_i.c): con el id 1, held flag 0x4C / 0x4D
                            self.susto = h.id == 1;
                            self.cam.terminar_corte(); // cambio de acción a 0xB: ChrCam_EndCut
                            return Some(Pedido::Neutral);
                        }
                        None
                    }
                }
            }
            _ => None,
        }
    }

    /// Fase "ejecutar" de la acción en curso.
    #[allow(clippy::too_many_arguments)]
    #[inline(never)]
    fn ejecutar(&mut self, e: &Entrada, ev: &Eventos, p: &Params, dist: f32, fw: [f32; 2], fw_rival: [f32; 2], rt: [f32; 2],
        dir: [f32; 2], hay_dir: bool, largo_stick: f32, rumbo_stick: f32, yaw_rival: f32, cerca: bool) {
        let _ = (ev, rt, cerca);
        // BtlAnim_FlushRequest: lo que pidió la fase 1 de la actualización anterior
        if self.tick {
            if let Some((a, bucle, seg, accion, n)) = self.anim_pedida.take() {
                if accion == self.accion && n == self.anim_n {
                    let (f, f_ant) = (self.f, self.f_ant);
                    self.anim_fundido(a, bucle, seg);
                    if self.pedida_sigue {
                        self.f = f;
                        self.f_ant = f_ant;
                        self.pedida_sigue = f == 0.0; // `paso` no la trata como nueva
                    }
                }
            }
        }
        // flag 0x1A: el salto, el dash dragón libre, el dash y el paso de desvío 0x3E (en movimiento, con el objetivo
        // fijado y por el suelo o sin dirección) y los dashes de ataque
        self.por_encima = match self.accion {
            Accion::Salto => true,
            Accion::DashDragon => self.id == 0x1A,
            Accion::Dash => matches!(self.anim, 0xC | 0xD) && self.fijado && (!self.vuelo || !hay_dir),
            Accion::DesvioPaso => self.id == 0x3E && self.fijado && !hay_dir,
            Accion::AtaqueTabla => matches!(self.id, 0x92 | 0x99 | 0x9B | 0xAB),
            _ => false,
        };
        // BtlAnim_IsNew: primera ejecución con esta animación
        let nuevo = self.anim != self.anim_ejec;
        self.anim_ejec = self.anim;
        match self.accion {
            Accion::Neutral => {
                // BtlAct_NeutralHandler: frena a 100 km/h por actualización; a menos de 50 km/h (una actualización de
                // caída lenta) sobre el suelo deja el vuelo (btl_act_d.c:388, BtlAct_GetHeight < BTL_KMH(50))
                if self.vuelo && self.altura_sobre_suelo() < kmh(50.0) {
                    self.vuelo = false;
                }
                self.anim(self.reposo(), true);
                if self.anim == 0x18B {
                    self.vy_obj = Some((-kmh(100.0), kmh(100.0))); // el que no vuela baja despacio
                }
                // BtlMove_Step(6, 6, 7): mantiene el rumbo guardado (hacia donde se movió por última vez) y el modelo
                // lo
                // sigue; no se gira hacia el rival (eso lo hace la acción 0x3A al atacar o cubrirse, y la cabeza con
                // BtlChar_SetLookEnabled). La cámara fijada sigue al rival igualmente
                self.girar(self.rumbo);
                self.avanzar(0.0, kmh(100.0));
            }
            Accion::Andar => {
                // BtlAct_MoveHandler: 2 -> 3; capa lateral por el seno del rumbo respecto a la cámara; rumbo del stick
                // al instante, modelo con giro limitado; velocidad tipo 0 con aceleración de 100 km/h
                if self.anim == 2 && self.termino() {
                    self.anim(3, true);
                }
                let lado = sin(ang(self.yaw - yaw_rival));
                let (neg, pos) = if self.anim == 2 { (4, 6) } else { (5, 7) };
                if self.anim != 0x18B {
                    self.capa = Some(if lado > 0.0 { pos } else { neg });
                    self.mix = abs(lado);
                }
                self.andar_sin_volar(3);
                if hay_dir {
                    self.rumbo = rumbo_stick;
                    self.mdir = dir;
                }
                self.girar(self.rumbo);
                // BtlMove_Step(0, pitchMode, 3): en vuelo con el objetivo fijado (flags 0xE y 5) BtlMove_TurnPitch modo
                // 2 sin tope: el cabeceo hacia el rival por lo que el stick va hacia delante (así, en el aire, adelante
                // va directo a él aunque esté más alto o más bajo); si no, modo 5 (horizontal). SetDirection modo 3:
                // la dirección lleva ese cabeceo
                if self.vuelo && self.fijado {
                    if let Some(c) = self.cabeceo_rival(2, e.sy) {
                        self.cabeceo = c;
                    }
                } else {
                    self.cabeceo = 0.0;
                }
                self.dy = sin(self.cabeceo);
                self.avanzar(p.v(self.agua.tipo(0)), kmh(100.0));
                self.pedir_orbita(2.0, 5.0); // BtlMove_RequestOrbit(chr, 20, 50)
            }
            Accion::AndarCerca => {
                // BtlAct_CloseMoveHandler: hacia el rival 8, alejándose 9 (cambio solo cruzando ±90°); inclinación
                // lateral suavizada 8/30 por actualización; siempre de cara al rival; velocidad tipo 2 reducida por
                // BtlAct_ScaleSpeedByApproach dentro de 30 (3.0 en el mundo)
                // (BtlAct_GetVelDirRelCam: respecto a la cámara; el cambio de 8 a 9 lo pide la fase 1)
                let ant = self.andar_dir.unwrap_or(rumbo_stick);
                if self.tick {
                    // BtlAct_GetVelDirRelCam: la dirección con la que se movió la actualización anterior respecto a
                    // la cámara de ahora (en la primera, la del stick). De lado, la cámara ya giró: pasa de 8 a 9 en
                    // la segunda (t8/03). También sin stick, en las actualizaciones que tarda en parar: la cámara deja
                    // de girar y puede volver a 8 (t34/07). De lado en redondo la diferencia tiende a 0: en la PS2 cambia
                    // a 9 a los 0.003..0.0038° (t49/03 y t49/04, sus atan2 y giros en f32); la primera es la del stick
                    let r = ang(ant - self.cam.yaw());
                    let hacia = cos(r);
                    let tope = if self.andar_dir.is_some() { 0.0 } else { -1.0e-3 };
                    if hacia > tope && self.anim == 9 {
                        self.pedir_anim_sigue(8, true, 0.15);
                    } else if hacia <= tope && self.anim == 8 {
                        self.pedir_anim_sigue(9, true, 0.15);
                    }
                    self.lean = acercar(self.lean, -sin(r), 8.0 / 30.0);
                }
                if hay_dir {
                    if self.tick {
                        self.andar_dir = Some(rumbo_stick);
                    }
                    self.mdir = dir;
                }
                if self.anim != 0x18B {
                    self.capa = Some(if self.lean > 0.0 { 0xB } else { 0xA });
                    self.mix = abs(self.lean);
                }
                self.andar_sin_volar(if e.sy < 0.0 { 8 } else { 9 });
                // BtlMove_Step(2, 2, ...): BtlMove_TurnYaw modo 2 con tope π pone el rumbo hacia el rival al instante
                // (con flag 5). Antes solo giraba el modelo y el rumbo se quedaba con el del modo lejano; al volver a
                // neutral (modo 6, mantener) el modelo regresaba a esa dirección vieja (Errores actuales/3.txt)
                if self.fijado && self.tick {
                    self.rumbo = yaw_rival;
                }
                self.girar(self.rumbo);
                // BtlAct_ScaleSpeedByApproach corre antes que BtlMove_Step: mide la dirección de la actualización
                // anterior (en la primera, la que puso la fase 0) con las posiciones de ahora
                if self.tick {
                    self.andar_escala = 1.0;
                    if self.fijado && dist < CERCA {
                        let a = abs(sin(ant) * fw_rival[0] + cos(ant) * fw_rival[1]);
                        self.andar_escala = a + (1.0 - a) * (dist / 3.0);
                    }
                }
                let v = p.v(self.agua.tipo(2)) * self.andar_escala;
                // BtlMove_Step(2, 2, vuelo): BtlMove_TurnPitch modo 2 sin tope (cabeceo hacia el rival por lo que el
                // stick va hacia delante) y, en vuelo (flag 0xE), BtlMove_SetDirection modo 1: la dirección del stick
                // lleva ese cabeceo (en el aire, adelante sube o baja hacia él); en tierra, modo 0 (horizontal)
                if let Some(c) = self.cabeceo_rival(2, e.sy) {
                    self.cabeceo = c;
                }
                self.dy = if self.vuelo && hay_dir { sin(self.cabeceo) } else { 0.0 };
                // (sin dirección sigue por la última hasta que la condición 2 la saca)
                self.avanzar(v, kmh(100.0));
                self.pedir_orbita(1.0, 2.0); // BtlMove_RequestOrbit(chr, 10, 20)
            }
            Accion::Dash => {
                self.pedir_orbita(5.0, 10.0); // BtlAct_DashMoveHandler: BtlMove_RequestOrbit(chr, 50, 100)
                // detenido por el rival: frena (BtlMove_IsBlockedByOpponent: empujado fuera del rival en la última
                // etapa 7 y con las alturas a menos de media altura; antes se paraba con solo estar a menos de 1 en
                // horizontal, aunque fuera muy por encima de él, y se quedaba encima). Lo pide la fase de decisión de
                // la actualización del empuje: 0xE es ya la de esta (t9/06)
                if self.anim == 0xD && self.tick && self.bloqueado_empuje() {
                    self.anim_fundido(0xE, false, 0.15);
                    self.trabajo |= 2; // y la velocidad queda a 0
                }
                let lado = sin(ang(self.yaw - yaw_rival));
                let (neg, pos, ratio) = match self.anim {
                    0xC => (0xF, 0x12, self.progreso()),
                    0xD => (0x10, 0x13, 1.0),
                    0xE => (0x11, 0x14, 1.0 - self.progreso()),
                    _ => (0x16, 0x17, 1.0 - self.progreso()),
                };
                // BtlMove_SetLeanX (btl_act_d.c, BtlAct_DashHandler): el cuerpo sigue el cabeceo, de cara al rival
                let hacia = cos(ang(self.yaw - yaw_rival));
                if hacia > 0.0 {
                    self.inclinacion = self.cabeceo * hacia * ratio;
                }
                if p.flags & 0x20000 == 0 {
                    self.capa = Some(if lado > 0.0 { pos } else { neg });
                    self.mix = abs(lado);
                }
                match self.anim {
                    0xC | 0xD => {
                        if self.anim == 0xC && self.termino() {
                            self.anim_fundido(0xD, true, 0.15);
                        }
                        // BtlMove_TurnYaw(modo 0, giro tipo 0 × bono): el rumbo sigue al stick con giro limitado
                        if hay_dir {
                            let tope = self.por_act(p.giro_act(0) * self.bono);
                            let d = ang(rumbo_stick - self.rumbo);
                            self.rumbo = ang(self.rumbo + d.clamp(-tope, tope));
                        }
                        self.girar(self.rumbo);
                        self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                        // cabeceo (BtlMove_TurnPitch, 9° por actualización): en vuelo con objetivo fijado (flags
                        // 0xE y 5) modo 2, hacia el centro del rival por lo que el stick va hacia delante (X solo:
                        // horizontal); si no, modo 5 (horizontal). Antes el port iba hacia su altura sin mirar el stick
                        let obj =
                            if self.vuelo && self.fijado { self.cabeceo_rival(2, e.sy).unwrap_or(0.0) } else { 0.0 };
                        let d = (obj - self.cabeceo).clamp(-self.por_act(grados(9.0)), self.por_act(grados(9.0)));
                        self.cabeceo += d;
                        self.dy = sin(self.cabeceo);
                        // velocidad tipo 4 × bono, al instante (aceleración 10000)
                        self.avanzar(p.v(self.agua.tipo(4)) * self.bono, 10000.0);
                    }
                    _ => {
                        // 0xE frenar / 0x15 media vuelta: BtlMove_Step(6, ..., 0, 100 km/h); en 0xE, topando con el
                        // rival, sin velocidad (BtlAct_DashMoveHandler, fase de decisión)
                        if self.anim == 0x15 {
                            self.trabajo &= !1;
                        }
                        if self.anim == 0xE && (self.bloqueado_empuje() || self.trabajo & 2 != 0) {
                            self.v = 0.0;
                            self.trabajo &= !2;
                        }
                        self.avanzar(0.0, kmh(100.0));
                    }
                }
            }
            Accion::Salto => {
                match self.anim {
                    0x1F => {
                        // despegue: al 30 % sale con la velocidad que sube la altura del parámetro (en un cuadro de
                        // actualización: el juego le aplica la gravedad en la misma actualización, y
                        // BtlMove_CalcJumpSpeed ya cuenta con ello)
                        // (BtlAnim_PassedRatio mira el fotograma con el que acaba la actualización)
                        if !self.salto_lanzado && self.tick && self.f + self.paso_anim(p) >= self.largo * 0.3 {
                            let h = p.altura[if self.salto_dash { 1 } else { 0 }];
                            self.vy = vel_salto(h) * 0.1;
                            self.salto_lanzado = true;
                        }
                        if hay_dir {
                            self.rumbo = rumbo_stick;
                            self.mdir = dir;
                        }
                        self.girar(self.rumbo);
                        let v = if self.salto_dash { p.v(4) * self.bono } else { p.v(0xD) }; // tipo 4 × pose +0xAC
                        self.avanzar(v * largo_stick, kmh(100.0));
                        if self.termino() && self.salto_lanzado {
                            self.anim_fundido(if self.vy > 0.0 { 0x20 } else { 0x21 }, true, 0.15);
                        }
                    }
                    0x20 | 0x21 => {
                        // (los dos cambios los pide la fase 1: BtlAnim_Request)
                        if self.anim == 0x20 {
                            if self.tick && self.vy <= 0.0 {
                                self.pedir_anim(0x21, true, 0.15);
                            }
                        } else if self.tick && self.cuadros_al_suelo() < 3.0 && self.pisa() {
                            // menos de 3 actualizaciones para llegar al suelo: aterrizaje
                            self.pedir_anim(0x22, false, 0.1);
                        }
                        // rumbo con el giro tipo 1, velocidad tipo 0xD (4 desde el dash) × stick, aceleración 50 km/h
                        if hay_dir {
                            let tope = self.por_act(p.giro_act(1));
                            let d = ang(rumbo_stick - self.rumbo);
                            self.rumbo = ang(self.rumbo + d.clamp(-tope, tope));
                        }
                        self.girar(self.rumbo);
                        self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                        let v = if self.salto_dash { p.v(4) * self.bono } else { p.v(0xD) }; // tipo 4 × pose +0xAC
                        self.avanzar(v * largo_stick, kmh(50.0));
                    }
                    _ => {
                        // 0x22 aterrizaje
                        if self.pisoton != self.anim_n && self.progreso() >= 0.1 {
                            self.pisoton = self.anim_n;
                            self.sacude_al_caer(p);
                        }
                        self.avanzar(0.0, kmh(100.0));
                        if self.termino() {
                            self.entrar(Pedido::Neutral, p, fw, rt, rumbo_stick, hay_dir);
                        }
                    }
                }
            }
            Accion::Subir => {
                // BtlAct_AscendHandler (BtlMove_Step(0, 5, 3, ...)): rumbo al stick al instante, velocidad tipo 0 ×
                // largo
                // del stick con 50 km/h de aceleración; vertical BtlMove_MoveVertical(tipo 0x10, aceleración +0x50[0])
                if hay_dir {
                    self.rumbo = rumbo_stick;
                    self.mdir = dir;
                }
                self.girar(self.rumbo);
                // el saltito 0x16 (BtlAct_HopHandler): lo mismo por lo que le queda a la animación, y media aceleración
                let (k, a) = if self.anim == 0x18C { (1.0 - self.progreso(), 0.5) } else { (1.0, 1.0) };
                self.avanzar(p.v(self.agua.tipo(0)) * largo_stick * k, kmh(50.0));
                self.vy_obj = Some((p.v(0x10) * k, p.acel(0) * k * a));
            }
            Accion::Bajar => {
                if self.anim == 0x2C {
                    // BtlAct_DescendHandler: igual con tipo 0x11 hacia abajo y la aceleración +0x50[1]; a menos de
                    // una actualización del suelo (BtlAct_GetFramesToGround < 1) aterriza con 0x2D
                    if self.tick && self.cuadros_al_suelo() < 1.0 && self.pisa() {
                        self.pedir_anim(0x2D, false, 0.0);
                        self.sacude_al_caer(p);
                    }
                    if hay_dir {
                        self.rumbo = rumbo_stick;
                        self.mdir = dir;
                    }
                    self.girar(self.rumbo);
                    self.avanzar(p.v(self.agua.tipo(0)) * largo_stick, kmh(50.0));
                    self.vy_obj = Some((-p.v(0x11), p.acel(1)));
                } else {
                    // 0x2D: fuera del vuelo, frena a 100 km/h y cae; al acabar sale (work[1])
                    self.vuelo = false;
                    self.girar(self.rumbo);
                    self.avanzar(0.0, kmh(100.0));
                }
            }
            Accion::SubidaRapida | Accion::BajadaRapida => {
                // BtlAct_FastAscendHandler / FastDescendHandler: arranque (0x2E / 0x31) y parada (0x30 / 0x33) frenando
                // la vertical a 100 km/h; bucle (0x2F / 0x32) a la velocidad tipo 9 al instante (aceleración 10000).
                // En horizontal BtlMove_Step(6, 5, 3, 0, 100 km/h): rumbo quieto, frenando
                let arriba = self.accion == Accion::SubidaRapida;
                // (BtlAnim_AdvanceThen: el bucle ya sube o baja en la actualización en que empieza)
                if matches!(self.anim, 0x2E | 0x31) && self.termino() {
                    self.anim_fundido(if arriba { 0x2F } else { 0x32 }, true, 0.15);
                }
                match self.anim {
                    0x2E | 0x31 => {
                        self.vy_obj = Some((0.0, kmh(100.0)));
                    }
                    0x2F | 0x32 => {
                        self.vy_obj = Some((if arriba { p.v(9) } else { -p.v(9) }, 10000.0));
                    }
                    _ => self.vy_obj = Some((0.0, kmh(100.0))),
                }
                self.girar(self.rumbo);
                self.avanzar(0.0, kmh(100.0));
            }
            Accion::DashDragon => {
                let dirigido = self.id == 0x19;
                // (BtlAnim_AdvanceThen: el bucle ya se mueve en la actualización en que empieza)
                if matches!(self.anim, 0x18 | 0x2D) && self.termino() {
                    self.anim_fundido(0x19, true, 0.2);
                    self.trabajo &= !8;
                }
                // el dirigido, parado o arrancando, topando con el rival: velocidad 0
                if dirigido && self.anim != 0x19 && self.bloqueado_empuje() {
                    self.v = 0.0;
                }
                match self.anim {
                    0x18 | 0x2D => {
                        // arranque sin moverse (BtlMove_Step con 100 km/h de frenada): el dirigido mira al rival
                        if dirigido && self.fijado {
                            self.rumbo = yaw_rival;
                        }
                        self.girar(self.rumbo);
                        self.avanzar(0.0, kmh(100.0));
                    }
                    0x19 => {
                        if dirigido {
                            // BtlAct_HomingDashHandler: guiado hacia el rival (BtlMove_SteerAtOpponent) a la velocidad
                            // tipo 6 al instante, en 3D (BtlMove_SetDirection modo 3); modelo con
                            // BtlMove_TurnModelYaw(36°, 0.5) y en la primera actualización giros sin límite
                            let primero = self.trabajo & 8 == 0;
                            if self.tick {
                                self.guiar(e, p, primero, p.v(6), 0);
                                self.trabajo |= 8;
                            }
                            self.girar_con(self.rumbo, if primero { 2.0 * PI } else { grados(36.0) }, 0.5);
                            self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                            self.dy = sin(self.cabeceo);
                            self.avanzar(p.v(6), 10000.0);
                        } else {
                            // BtlAct_DragonDashHandler: rumbo hacia el stick con el giro tipo 2, velocidad tipo 7 al
                            // instante; ASCEND / DESCEND mantenidos suben / bajan a la velocidad tipo 8 (100 km/h)
                            if hay_dir {
                                let tope = self.por_act(p.giro_act(2));
                                let d = ang(rumbo_stick - self.rumbo);
                                self.rumbo = ang(self.rumbo + d.clamp(-tope, tope));
                            }
                            self.girar(self.rumbo);
                            self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                            self.avanzar(p.v(7), 10000.0);
                            if e.subir {
                                self.vy_obj = Some((p.v(8), kmh(100.0)));
                            } else if e.bajar {
                                self.vy_obj = Some((-p.v(8), kmh(100.0)));
                            }
                        }
                    }
                    _ => {
                        // 0x15 / 0x1A: frena a 100 km/h con el rumbo quieto; al acabar, neutral y velocidad 0
                        self.girar(self.rumbo);
                        self.avanzar(0.0, kmh(100.0));
                        if self.termino() {
                            self.v = 0.0;
                            self.entrar(Pedido::Neutral, p, fw, rt, rumbo_stick, hay_dir);
                        }
                    }
                }
            }
            Accion::Paso => {
                // BtlAct_StepHandler: se mueve entre el 10 % y el 60 % de la animación (tipo 0xB atrás, 0xC a los
                // lados limitado a un cuarto de vuelta alrededor del rival), de cara al rival, aceleración 100 km/h
                // (el progreso de antes de avanzar la animación)
                let pr = if self.largo > 0.0 { self.f_act / self.largo } else { 1.0 };
                let mut v = 0.0;
                if pr > 0.1 && pr < 0.6 {
                    if self.id == 0x1B {
                        v = p.v(0xB);
                    } else {
                        // BtlAct_ScaleSpeedByDist(v, pi/2, actualizaciones del 10 % al 60 %)
                        let act = if self.largo > 0.0 { self.largo / 2.0 * 0.5 } else { 1.0 };
                        let v0 = p.v(0xC);
                        let recorrido = v0 * act;
                        let limite = PI / 2.0 * dist;
                        v = if self.fijado && recorrido > limite && recorrido > 0.001 { v0 * limite / recorrido } else { v0 };
                    }
                }
                // BtlMove_Step(2, 5, 6): el rumbo hacia el rival al instante; la dirección es la que puso la fase 0,
                // que la órbita va girando (así el paso de lado rodea al rival a la misma distancia)
                self.rumbo = yaw_rival;
                self.girar(yaw_rival);
                self.avanzar(v, kmh(100.0));
            }
            Accion::PrevioRemate => {
                // BtlAct_Action40 fase 1: BtlMove_Step(6, 5, 3, 0, 100 km/h), quieto de cara a su rumbo frenando; flags
                // 0xD5 y 0x42 (invulnerable: sin efecto, el jugador no recibe golpes). El "flag 0x11 -> vuelo" es el
                // agua, que el escenario de prueba no tiene
                self.girar(self.rumbo);
                self.avanzar(0.0, kmh(100.0));
            }
            Accion::PasoAdelante => {
                // BtlAct_StepInHandler: hasta el 70 % velocidad tipo 0xA al instante hacia el rival; luego frena.
                // BtlMove_Step(2, 1, 3): rumbo y cabeceo hacia el rival (BtlMove_TurnPitch modo 1, sin tope) y avance
                // por los dos, así que también sube o baja hasta él (antes solo en horizontal: desde encima del rival
                // el paso se quedaba encima). Sin portar: la anticipación con las velocidades de los dos y la
                // diferencia de medias alturas (los dos miden lo mismo en el test)
                self.rumbo = yaw_rival;
                self.mdir = fw_rival;
                self.girar(yaw_rival);
                if self.fijado {
                    let dy = self.opp[1] - self.pos[1];
                    let l3 = (dist * dist + dy * dy).raiz().max(1e-3);
                    self.dy = (dy / l3).clamp(-1.0, 1.0);
                }
                if self.progreso() < 0.7 {
                    self.avanzar(p.v(0xA), 10000.0);
                } else {
                    self.avanzar(0.0, kmh(100.0));
                }
            }
            Accion::Desvanecer => {
                let mut primero = false;
                // dónde está el rival, una vez por actualización (BtlOpp_GetDelta y GetYaw en la fase 1)
                if self.tick || core::mem::take(&mut self.a_medias) {
                    self.opp_accion = self.opp_ini;
                    self.pos_accion = self.pos;
                }
                let o = [self.opp_accion[0] - self.pos_accion[0], self.opp_accion[2] - self.pos_accion[2]];
                let (mut dist, mut fw_rival, mut rt, mut yaw_rival) = (dist, fw_rival, rt, yaw_rival);
                if self.fijado {
                    dist = (o[0] * o[0] + o[1] * o[1]).raiz().max(1e-4);
                    fw_rival = [o[0] / dist, o[1] / dist];
                    rt = [-fw_rival[1], fw_rival[0]];
                    yaw_rival = atan2(o[0], o[1]);
                }
                if self.trabajo & 1 == 0 {
                    // animación de desaparecer: frena; empieza a moverse en la misma actualización en que llega al
                    // final
                    // (BtlAnim_Advance devuelve 1 -> work[0] |= 1, y el contador ya baja en ella; `termino` sería la
                    // siguiente: el paso duraba una actualización de más y se comía el toque de □, medido en PCSX2).
                    // El contador va por pasos: 14 desde el primer paso de la actualización, 13 desde el segundo
                    if !self.bucle && self.largo > 0.0 && self.f >= self.largo - 0.1 {
                        self.trabajo |= 1;
                        self.cont = if self.tick { 14 } else { 13 };
                        primero = true;
                    } else {
                        self.avanzar(0.0, kmh(100.0));
                    }
                }
                if self.trabajo & 1 != 0 {
                    // el de una esquiva ya empieza moviéndose: su dirección es la de ese momento (t72/09)
                    if !primero && self.cont == 14 {
                        primero = true;
                        self.cont = if self.tick { 14 } else { 13 };
                    }
                    if primero {
                        // primer cuadro del movimiento (contador 7): dirección respecto al rival: atrás, izquierda,
                        // derecha o hacia él (con su altura)
                        let d = match self.id {
                            0x20 => [-fw_rival[0], 0.0, -fw_rival[1]],
                            0x21 => [-rt[0], 0.0, -rt[1]],
                            0x22 => [rt[0], 0.0, rt[1]],
                            _ => {
                                let dy = self.opp[1] - self.pos[1];
                                let l3 = (dist * dist + dy * dy).raiz().max(1e-3);
                                let y = dy / l3;
                                let h = (1.0 - y * y).max(0.0).raiz();
                                [fw_rival[0] * h, y, fw_rival[1] * h]
                            }
                        };
                        self.pdir = d;
                    }
                    // 7 actualizaciones: 5 de movimiento rápido (tipo 0x12, limitado a media vuelta: pi · distancia en
                    // 6 actualizaciones), una parada y el final (BtlAct_ScaleSpeedByDist(v, pi, 6))
                    self.cont -= 1;
                    // flag 0xB: no se le ve desde que empieza a moverse; en la penúltima, las líneas de reaparecer
                    self.oculto = true;
                    if self.cont == 3 {
                        self.pide_desv |= crate::lineas_desv::APARECE;
                    }
                    let mut v = 0.0;
                    if self.cont >= 4 {
                        // (con la distancia del principio de la actualización: hacia atrás crece a mitad y corría de más, t73/04)
                        if self.tick || primero {
                            self.dist_paso = dist;
                        }
                        let v0 = p.v(0x12);
                        let limite = PI * self.dist_paso;
                        v = if self.fijado && v0 * 6.0 > limite && v0 > 0.0 { v0 * limite / (v0 * 6.0) } else { v0 };
                    }
                    // la dirección se pone una vez (pose->vel en el contador 7) y BtlMove_ApplyOrbit la gira en cada
                    // actualización: rehacerla desde `pdir` en cada paso perdía la vuelta alrededor del rival
                    let h = (self.pdir[0] * self.pdir[0] + self.pdir[2] * self.pdir[2]).raiz().max(1e-4);
                    if primero {
                        self.mdir = [self.pdir[0] / h, self.pdir[2] / h];
                    }
                    // empezando en el segundo paso, lo de la actualización entera en él: con la mitad daba cuatro
                    // vueltas y media de las cinco y acababa 3 unidades antes (cam65 t4/05)
                    if primero && !self.tick {
                        v *= 2.0;
                    }
                    self.v = v * h;
                    self.pos[1] += v * self.pdir[1] * 0.5;
                    // sin el flag 0x78 (work[0] & 2) y con el objetivo fijado (flag 5): suma la velocidad del rival
                    // (BtlOpp_GetVelocity) en cada cuadro, así el paso lo rodea aunque se mueva. `rival_vel` es lo que
                    // se movió el rival en la actualización anterior, por paso
                    if self.trabajo & 2 == 0 && self.fijado {
                        let parte = if primero && !self.tick { 2.0 } else { 1.0 };
                        for k in 0..3 {
                            self.pos[k] += self.rival_vel[k] * parte;
                        }
                    }
                }
                self.rumbo = yaw_rival; // BtlMove_Step(2, 5, 7)
                self.girar(yaw_rival);
            }
            Accion::Absorber3D => {
                // BtlAct_Action3D fase 1: 0xF9 y al acabar 0xFA en bucle (BtlAnim_AdvanceThen / AdvanceLoop);
                // BtlMove_Step(6, 6, 7, 0, 100 km/h) y gravedad; pisando el suelo deja el vuelo
                if self.anim == 0xF9 && self.termino() {
                    self.anim(0xFA, true);
                }
                if self.cuerpo.en_suelo {
                    self.vuelo = false;
                }
                self.girar(self.rumbo);
                self.avanzar(0.0, kmh(100.0));
            }
            Accion::Desviar3B => {
                // BtlAct_Action3B fase 1: BtlMove_Step(6, 6, 7, 0, 100 km/h) y gravedad; pisando el suelo deja el vuelo
                if self.cuerpo.en_suelo {
                    self.vuelo = false;
                }
                self.girar(self.rumbo);
                self.avanzar(0.0, kmh(100.0));
            }
            Accion::Detras => {
                // BtlAct_VanishBehindHandler fase 1: mientras dura la animación, BtlMove_Step(2, 5, 7, 0, 100 km/h) y
                // gravedad; después el contador baja una vez por actualización: en 1 aparece detrás del rival
                // (BtlMove_WarpBehindOpponent(0), como `AparecerDetras`), de cara a él, flags 0x3F, 0xCC y 0x24; oculto
                // (flag 0xB) desde el final de la animación. Sin línea de vista (flag 0xBA) se queda donde está
                if self.trabajo & 1 == 0 {
                    if !self.bucle && self.largo > 0.0 && self.f >= self.largo - 0.1 {
                        self.trabajo |= 1;
                    } else {
                        self.avanzar(0.0, kmh(100.0));
                    }
                }
                if self.trabajo & 1 != 0 {
                    self.v = 0.0;
                    self.vy = 0.0;
                    self.oculto = true;
                    if self.tick {
                        self.cont -= 1;
                        if self.cont == 1 {
                            self.pide_desv |= crate::lineas_desv::APARECE;
                        }
                        if self.cont == 1 && self.fijado && !self.sin_vista() {
                            let fr = [sin(self.rival_yaw), cos(self.rival_yaw)];
                            let v = self.rival_propio;
                            self.pos = [
                                self.opp[0] + v[0] - fr[0] * self.radio_par,
                                self.opp[1] + v[1],
                                self.opp[2] + v[2] - fr[1] * self.radio_par,
                            ];
                            let d = [self.opp[0] - self.pos[0], self.opp[2] - self.pos[2]];
                            self.rumbo = atan2(d[0], d[1]);
                            self.yaw = self.rumbo;
                            self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                            self.sostener_cam = 2;
                            // flag 0x3F: sin él, el empuje fuera del rival lo devolvía al lado de delante (cam65 t16/06)
                            self.teletransporte = true;
                        }
                    }
                }
            }
            Accion::Guardia => {
                // posturas por arriba (0xF1) / abajo (0xF3) con la dirección; cambio tras 3 actualizaciones. El rumbo
                // se queda como lo puso la entrada (BtlMove_Step(6, 5, 2)); pisando el suelo baja el vuelo
                let quiere = Self::postura_de(e.sy);
                if self.cuerpo.en_suelo {
                    self.vuelo = false;
                }
                if self.anim == quiere {
                    self.cont = 0;
                } else {
                    self.cont += 1;
                    if self.cont >= 6 {
                        self.anim_fundido(quiere, true, 0.15);
                        self.cont = 0;
                    }
                }
                self.girar(self.rumbo);
                self.avanzar(0.0, kmh(100.0));
                self.hundirse_sin_volar();
            }
            Accion::Carga => {
                // BtlAct_ChargeHandler: 0x34 -> 0x35 (fundido 0.15); en el bucle suma por actualización
                // BtlParam_GetRateA = max(ki por segundo / 30, 200). BtlMove_Step(6, 6, 7, 0, 100 km/h): rumbo quieto
                if self.anim == 0x34 && self.termino() {
                    self.anim_fundido(0x35, true, 0.15);
                }
                if self.anim == 0x35 && self.tick {
                    let ritmo = if self.agua.hundido { p.ki_carga_agua } else { p.ki_carga };
                    self.ki = (self.ki + ((ritmo as i32 / 30).max(200)) as f32).min(KI_MAX);
                    if self.ki >= KI_MAX {
                        self.stats.quitar_penalizacion(); // BtlStat_ClearPenalty con el ki lleno
                    }
                    // con el ki lleno y un stock: llena la barra de Max Power (BtlParam_GetStepA: 30000 en +0x50 s)
                    if self.ki >= KI_MAX && self.blast >= 100000 {
                        self.max_power = (self.max_power + 30000 / ((p.mp_carga * 30.0) as i32).max(1)).min(30000);
                        self.mp_quieta = true;
                    }
                    // barra llena: 0x36, gasta un stock y entra en el modo (flag 6); temblor (4, 0.3)
                    if self.max_power >= 30000 {
                        // en la grabación de la PS2 (t11/06) la 0x36 va por el fotograma 2 en esta misma actualización
                        self.anim_fundido(0x36, false, 0.15);
                        self.blast -= 100000;
                        self.potenciado = true;
                        self.estallido_mp = true; // petición 8
                        self.cam.temblor(4.0, 0.3);
                        self.linea(&[b"max power"]);
                    }
                }
                if self.anim == 0x36 {
                    self.mp_quieta = true; // flag 0xBB
                    if self.termino() {
                        self.accion = Accion::Neutral;
                        self.anim_fundido(self.reposo(), true, 0.15);
                    }
                }
                self.girar(self.rumbo);
                self.avanzar(0.0, kmh(100.0));
                self.hundirse_sin_volar();
            }
            Accion::KiBlast => {
                // 0x71 / 0x72 -> reposo (0 / 0x26, fundido 0.2) dentro de la misma acción: otra △ ahí sigue la serie
                // con la otra mano; sin entrada, a neutral en cuanto acaba el fundido (flag 0x34, BtlAnim_Advance con
                // el bit 1: cinco actualizaciones, t2/09 y t5/04). BtlMove_Step(2, 5, 7): el rumbo hacia el rival
                self.rumbo = yaw_rival;
                self.girar(yaw_rival);
                self.avanzar(0.0, kmh(100.0));
                if matches!(self.anim, 0x71 | 0x72) {
                    if self.termino() {
                        self.fundido(0.2); // BtlAnim_AdvanceThen(chr, idle, 0.2)
                        self.anim(if self.vuelo { 0x26 } else { 0 }, true);
                        self.esperar_fundido(0.2);
                        self.tec_t = 0.0;
                    }
                } else if self.tick {
                    self.tec_t += 1.0;
                    if self.tec_t >= 5.0 {
                        self.accion = Accion::Neutral;
                        self.fundido(0.15);
                        self.reiniciar_anim(self.anim); // BtlAnim_Play del reposo de 0xB
                        self.bucle = true;
                    }
                }
            }
            Accion::KiBlastCargado => {
                // BtlAct_ChargedKiBlastHandler: BtlMove_Step(2, 5, 7, 0, 100 km/h), de cara al rival como 0xAE
                self.rumbo = yaw_rival;
                self.girar(yaw_rival);
                self.avanzar(0.0, kmh(100.0));
                self.cadena_cargado(e, p, 0x7B);
                if self.anim == 0x7D && self.termino() {
                    self.accion = Accion::Neutral; // BtlAnim_Advance(0x7D) -> BtlAct_Request(chr, 0xB)
                }
            }
            Accion::KiBlastDash | Accion::KiBlastDashCargado => {
                // BtlAct_DashKiBlastHandler / DashChargedKiBlastHandler: el movimiento del dash (o guiado hacia el
                // rival);
                // en 0xB1 la cadena 0x84 / 0x87 / 0x8A -> +1 (carga) -> +2 (disparo). El final (-> 0xF) lo pide la
                // decisión
                self.mover_kb_dash(e, p, hay_dir, rumbo_stick);
                if self.accion == Accion::KiBlastDashCargado {
                    let prep = match self.anim { 0x87..=0x89 => 0x87, 0x8A..=0x8C => 0x8A, _ => 0x84 };
                    self.cadena_cargado(e, p, prep);
                }
            }
            Accion::KiBlastSalto | Accion::KiBlastSaltoCargado => {
                // BtlAct_KiBlastB2 / KiBlastChargeB3: BtlMove_Step(2, 5, 7, 0, 100 km/h) de cara al rival y
                // BtlMove_BrakeVertical (se queda en el aire); en 0xB3 la cadena 0x8D -> 0x8E -> 0x8F
                self.rumbo = yaw_rival;
                self.girar(yaw_rival);
                self.avanzar(0.0, kmh(100.0));
                self.vy_obj = Some((0.0, kmh(100.0)));
                if self.accion == Accion::KiBlastSaltoCargado {
                    self.cadena_cargado(e, p, 0x8D);
                }
            }
            Accion::Habilidad => {
                // BtlMove_Step(6, 6, 7, 0, 100 km/h) + gravedad: quieto, de cara a su rumbo; en el aire sin volar pasa
                // a
                // vuelo (held 0xE en BtlAct_SkillBasic)
                if !self.vuelo && (self.pos[1] - self.cuerpo.suelo) > 0.0 {
                    self.vuelo = true;
                }
                self.girar(self.rumbo);
                self.avanzar(0.0, kmh(100.0));
                if matches!(self.id, 0xFF | 0x100) && self.termino() {
                    // desvanecimiento (BtlAct_SkillTeleport, work[2] por actualización): oculto desde la 4.ª, en la 6.ª
                    // reaparece detrás del rival con objetivo fijado (BtlMove_WarpBehindOpponent: radios de los dos) y
                    // de
                    // cara a él, en la 7.ª la cámara salta (flag 0xCD)
                    self.v = 0.0;
                    self.vy = 0.0;
                    if self.tick {
                        match self.hab_t {
                            0 => self.pide_desv |= crate::lineas_desv::DESAPARECE,
                            6 if self.fijado => {
                                self.pide_desv |= crate::lineas_desv::APARECE;
                                // BtlMove_WarpBehindOpponent(chr, 0), como la 0x2D: detrás de donde mira, y de cara a él
                                let (fr, v, d) = ([sin(self.rival_yaw), cos(self.rival_yaw)], self.rival_propio, self.radio_par);
                                self.pos = [self.opp[0] + v[0] - fr[0] * d, self.opp[1] + v[1], self.opp[2] + v[2] - fr[1] * d];
                                self.rumbo = atan2(self.opp[0] - self.pos[0], self.opp[2] - self.pos[2]);
                                self.yaw = self.rumbo;
                                self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                                self.teletransporte = true;
                            }
                            7 if self.fijado => self.cam.saltar(),
                            _ => {}
                        }
                        // flag 0xCC en las actualizaciones 5 (BtlMove_SnapToOpponent) y 6 (el teletransporte) con el
                        // objetivo fijado
                        if matches!(self.hab_t, 5 | 6) && self.fijado {
                            self.sostener_cam = 2;
                        }
                        self.hab_t += 1;
                    }
                    self.oculto = self.hab_t >= 4 && self.hab_t < 9;
                }
            }
            Accion::Tecnica => self.ejecutar_tecnica(e, p, dist, fw_rival, yaw_rival),
            Accion::Transformacion => self.ejecutar_cambio(p),
            Accion::Relevo => self.ejecutar_relevo(if p.flags & 0x10 != 0 { 0x1D } else { 0x1C }),
            Accion::DashCircular => {
                let bloqueado = self.bloqueado(dist, fw_rival);
                // BtlAnim_AdvanceThen(0x19, 0.15): ya se mueve en la actualización en que empieza
                if self.anim == 0x2D && self.termino() {
                    self.anim_fundido(0x19, true, 0.15);
                    if let Some(c) = crate::camara_juego::corte_comun(4) {
                        self.cam.corte(c, 0.0, None); // ChrCam_RequestCut(chr, 1, 4) al empezar 0x19
                    }
                }
                match self.anim {
                    0x2D => {
                        // quieto (BtlMove_Step con 100 km/h de frenada)
                        if bloqueado {
                            self.v = 0.0;
                            self.anim_fundido(0x1A, false, 0.15);
                        }
                        self.girar(self.rumbo);
                        self.avanzar(0.0, kmh(100.0));
                    }
                    0x19 => {
                        // la fase 2 (decidir) va al empezar la actualización, con lo que dejó la fase 1 de la anterior:
                        // la actualización en que llega aún avanza hasta el punto
                        let mut parar = false;
                        if self.tick && self.f_ant > 0.0 {
                            if bloqueado || self.trabajo & 2 != 0 {
                                parar = true;
                                self.v = 0.0;
                            }
                            // ki tipo 3 por actualización (sin ki: velocidad × 0.2)
                            let c = p.ki_act(3);
                            if self.gastar_ki(c, false) {
                                parar = true;
                                self.v *= 0.2;
                            }
                            // menos de 1000 km/h de avance real 6 actualizaciones seguidas
                            if self.mov_real * 2.0 < kmh(1000.0) {
                                self.circ_lento += 1;
                                if self.circ_lento >= 6 {
                                    parar = true;
                                    self.v = 0.0;
                                }
                            } else {
                                self.circ_lento = 0;
                            }
                            if !self.fijado {
                                parar = true;
                            }
                        }
                        if parar {
                            self.anim_fundido(0x1A, false, 0.15);
                            self.avanzar(0.0, kmh(100.0));
                        } else {
                            if self.tick {
                                // BtlMove_CircleOpponent a la velocidad tipo 0x13 (adelantando al rival si se le ve en
                                // 0xD5)
                                let v = p.v(0x13);
                                if self.circular_rival(self.trabajo & 1 != 0, self.rival_volando, self.circ_base, v) {
                                    self.trabajo |= 2;
                                }
                            }
                            let v = self.v;
                            self.avanzar(v, 10000.0);
                        }
                    }
                    _ => {
                        // 0x1A en 0.3 s -> neutral; BtlMove_Step(2 si llegó, si no 6, 6, 7, 0, 100 km/h) y gravedad
                        if self.termino() {
                            self.accion = Accion::Neutral;
                            self.anim_fundido(if self.vuelo { 0x26 } else { 0 }, true, 0.15);
                        }
                        if self.trabajo & 2 != 0 {
                            self.rumbo = yaw_rival;
                        }
                        self.girar(self.rumbo);
                        self.avanzar(0.0, kmh(100.0));
                    }
                }
            }
            Accion::GolpeCircular => {
                // BtlMove_Step(2, 1, 3, 1500 km/h, 10000) guiado al rival; parado al conectar (flag 0x5B) o cerca de
                // frente (como el golpe desde el dash); 0xB al acabar
                let mut obj = kmh(1500.0);
                let mut acel = 10000.0;
                if self.termino() {
                    self.accion = Accion::Neutral;
                    self.anim_fundido(if self.vuelo { 0x26 } else { 0 }, true, 0.15);
                }
                if self.acierto {
                    obj = 0.0;
                    self.v = 0.0;
                }
                if self.parado {
                    obj = 0.0;
                    acel = kmh(100.0);
                    if self.bloqueado_empuje() {
                        self.v = 0.0;
                    }
                } else if self.fijado {
                    self.rumbo = yaw_rival;
                    // cabeceo modo 1 y dirección modo 3: también en altura
                    self.cabeceo = self.cabeceo_rival(1, 0.0).unwrap_or(self.cabeceo);
                }
                self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                self.dy = sin(self.cabeceo);
                self.girar(self.rumbo);
                self.avanzar(obj, acel);
            }
            Accion::DashSmash => {
                // velocidad tipo 6 con 10000 de aceleración, guiado hacia el rival (BtlMove_SteerAtOpponent), gasto de
                // ki tipo 0 por actualización mientras se acerca y carga; el golpe va a la mitad de la animación ×2
                let golpe = matches!(self.anim, 0x5E | 0x61 | 0x64 | 0x67 | 0x6A);
                let mut obj = p.v(6);
                let mut acel = 10000.0;
                if !golpe {
                    if matches!(self.anim, 0x5C | 0x5F | 0x62 | 0x65 | 0x68) && self.termino() {
                        let a = self.anim + 1;
                        self.anim(a, false);
                    } else if matches!(self.anim, 0x5D | 0x60 | 0x63 | 0x66 | 0x69) {
                        if self.termino() {
                            let a = self.anim + 1;
                            self.anim(a, false);
                        }
                        if self.tick {
                            // BtlAct_StepCharge
                            let r = p.tasa_carga(self.medidor);
                            self.carga_t = (self.carga_t + r / 22.5).min(1.0);
                            self.carga_n = if self.carga_t < 1.0 { self.carga_t / r } else { 1.0 };
                        }
                    }
                    if self.tick {
                        let c = p.ki_act(0);
                        self.gastar_ki(c, false);
                    }
                } else {
                    if self.termino() {
                        self.accion = Accion::Neutral;
                        self.anim_fundido(if self.vuelo { 0x26 } else { 0 }, true, 0.15);
                    }
                    if self.acierto {
                        obj = 0.0;
                        self.v = 0.0;
                    }
                    if self.parado {
                        obj = 0.0;
                        acel = kmh(100.0);
                        if self.bloqueado_empuje() {
                            self.v = 0.0;
                        }
                    }
                }
                // BtlMove_SteerAtOpponent en rumbo y cabeceo también durante el golpe, salvo parado (flags 0x5C / 0x5D)
                if self.fijado && self.tick && !(golpe && self.parado) {
                    self.guiar(e, p, false, p.v(6), 0);
                }
                self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                self.dy = sin(self.cabeceo);
                self.girar(self.rumbo);
                self.avanzar(obj, acel);
            }
            Accion::AtaqueDesv => {
                if self.va_paso == 0 && self.va_cont == 10 && self.tick {
                    // la animación pedida en la actualización 10 empieza en la 11
                    self.fundido(0.0);
                    self.reiniciar_anim(self.va_anim);
                    self.bucle = false;
                    // sigue oculto (flag 0xB) hasta el 70 % de la primera animación del golpe
                    self.oculto = true;
                    self.va_paso = 2;
                    // BtlAnim_IsNew: flag 0xCD (btl_act_a.c:1500), la cámara se coloca de golpe detrás del que aparece
                    self.cam.saltar();
                }
                match self.va_paso {
                    // 8 actualizaciones desaparecido (oculto desde la 4.ª: flag 0xB) siguiendo la animación anterior
                    0 => {
                        if self.tick {
                            self.va_cont += 1;
                        }
                        self.oculto = self.va_cont >= 4;
                        if self.va_cont == 9 && self.tick {
                            // paso 1 (BtlMove_SnapToOpponent): encima del rival, sin velocidad, con la cámara sostenida
                            if self.fijado {
                                self.pos = [self.opp[0], self.opp[1], self.opp[2]];
                            }
                            self.v = 0.0;
                            self.vy = 0.0;
                            self.teletransporte = true;
                            self.sostener_cam = 4;
                        }
                        // paso 2, en la actualización 10 (medido en el juego: la animación del golpe entra en la 11)
                        if self.va_cont == 10 && self.tick {
                            // BtlMove_SnapToOpponent + BtlMove_WarpAheadOfOpponent: en la trayectoria del rival, `lead`
                            // actualizaciones por delante (aprox. 10: lo que tarda el golpe en llegar) más los dos
                            // radios; mínimo 500 km/h en la dirección en la que mira
                            // (btl_char_move.c, BtlMove_WarpAheadOfOpponent: solo con el objetivo fijado; con el rival
                            // a menos de 500 km/h, esa velocidad hacia atrás de donde mira el rival; dentro del radio
                            // del escenario)
                            if self.fijado {
                                let mut v = self.rival_propio;
                                let min = kmh(500.0);
                                if (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).raiz() < min {
                                    v = [-sin(self.rival_yaw) * min, 0.0, -cos(self.rival_yaw) * min];
                                }
                                // `lead` del juego (TablaAtaques::plazo_desv); sin animaciones, 10 actualizaciones
                                let i = (self.va_anim.saturating_sub(0x5F) / 3).min(3);
                                let pl = p.ataques.plazo_desv[i];
                                let lead = if pl > 0.0 { pl } else { 10.0 };
                                let lh = (v[0] * v[0] + v[2] * v[2]).raiz().max(1e-4);
                                let rad = self.radio_par;
                                self.pos = [
                                    self.opp[0] + v[0] * lead + v[0] / lh * rad,
                                    // centro con centro (BtlOpp_GetHalfHeightDiff); la velocidad vertical, una vez más:
                                    // el juego solo lleva a los radios la x y la z de `ofs`
                                    self.opp[1] + v[1] * (lead + 1.0)
                                        + (self.opp_altura.unwrap_or(self.altura) - self.altura) * 0.5,
                                    self.opp[2] + v[2] * lead + v[2] / lh * rad,
                                ];
                                let lim = self.radio_lim();
                                let r = (self.pos[0] * self.pos[0] + self.pos[2] * self.pos[2]).raiz();
                                if r > lim {
                                    self.pos[0] *= lim / r;
                                    self.pos[2] *= lim / r;
                                }
                            }
                            self.pide_desv |= crate::lineas_desv::APARECE;
                            // flag 0x3F (paso 2 de BtlAct_SmashVanishHandler, btl_act_a.c:1484): sin empuje este cuadro
                            self.teletransporte = true;
                            let v = [self.opp[0] - self.pos[0], 0.0, self.opp[2] - self.pos[2]];
                            let v = [-v[0], 0.0, -v[2]];
                            // mirando al rival que llega
                            self.rumbo = atan2(-v[0], -v[2]);
                            self.yaw = self.rumbo;
                            self.oculto = true;
                            // flag 0xCC en los pasos 1 (BtlMove_SnapToOpponent) y 2 (el teletransporte) del juego, que
                            // aquí son uno: la cámara se sostiene las dos actualizaciones
                            self.sostener_cam = 4;
                        }
                    }
                    _ => {
                        // 0x5F.. -> +2 (golpe; su SetObjRate 3.0 no cambia el paso), oculto hasta el 70 % de la
                        // primera; al acabar, 0xC si el rival está en un ataque de esquiva (0x89..0x8C), si no 0xB
                        if matches!(self.anim, 0x5F | 0x62 | 0x65 | 0x68) {
                            self.oculto = self.progreso() < 0.7;
                            if self.termino() {
                                let a = self.anim + 2;
                                self.anim(a, false);
                                self.oculto = false;
                            }
                        } else if matches!(self.anim, 0x61 | 0x64 | 0x67 | 0x6A) && self.termino() {
                            // 0xC (BtlAct_Action0C) no está portada: las dos salen a neutral
                            self.accion = Accion::Neutral;
                            self.anim_fundido(if self.vuelo { 0x26 } else { 0 }, true, 0.15);
                        }
                        // BtlMove_Step(2, 1, 5): el rumbo sigue al rival hasta el golpe, y con él sale despedido (t55:
                        // de 2 a 4° de diferencia en cada desvanecido); parado o esquivado (0x5C), el que tenía
                        if !self.parado {
                            self.rumbo = yaw_rival;
                        }
                        self.girar(self.rumbo);
                    }
                }
                self.avanzar(0.0, kmh(100.0));
            }
            Accion::Rush => {
                // BtlMove_Step(modo, 5, 2): hacia el rival (2) si el golpe tocó (0x5B), lo pararon o se cruzaron
                // (0x5D); si no, el rumbo con el que salió (6)
                if (self.acierto || self.detenido) && self.fijado {
                    self.rumbo = yaw_rival;
                    self.mdir = fw_rival;
                }
                self.girar(self.rumbo);
                match self.anim {
                    0x37..=0x3A | 0x3C..=0x3F => {
                        if self.termino() && self.cola.is_none() {
                            self.anim_fundido(if self.vuelo { 0x26 } else { 0 }, true, 0.3); // AdvanceThen(idle, 0.3)
                            // flag 0x34 mientras dura el fundido de 0.3 s: 7 actualizaciones y a la siguiente 0xB
                            // (las 19 veces que pasa en las trazas de PS2: t35/06, t3/09, t6/04...)
                            self.cont = 14;
                        }
                    }
                    0 | 0x26 => {
                        if self.cont > 0 {
                            self.cont -= 1;
                        }
                    }
                    0x3B | 0x40 => {
                        if self.termino() && self.cola.is_none() {
                            self.entrar(Pedido::Neutral, p, fw, rt, rumbo_stick, hay_dir);
                        }
                    }
                    _ => {}
                }
                // acercamiento al rival durante la primera parte del golpe (BtlAtk_GetLaunchSpeed del registro de
                // ataque, que el port no exporta todavía: aproximado con la velocidad del dash, sin pasar de 1.3)
                if !p.con_atk && self.accion == Accion::Rush && dist > 1.3 && self.f < self.largo * 0.4
                    && (0x37..=0x40).contains(&self.anim) {
                    let v = (p.v(4) * 0.5).min(dist - 1.3);
                    self.mover(fw_rival, v);
                }
                self.avanzar(0.0, kmh(100.0));
            }
            Accion::RushRapido => {
                // BtlAct_RushRapidHandler fase 1: 0x3C..0x3F a triple velocidad (paso_anim) y, al acabar, el reposo
                // 0x26 (held flag 0xE, siempre en vuelo) con fundido 0.3 (AdvanceThen); 0x40 a 1.5 hasta su evento de
                // golpe y desde ahí ChrCam_EndCut; al acabar, 0xB; con el golpe conectado (flag 0x5B), velocidad 0.
                // Reposo en bucle. BtlMove_Step(2, 5, 2, 0, 100 km/h): girando hacia el rival y frenando a 100 km/h
                match self.anim {
                    0x3C..=0x3F => {
                        if self.termino() {
                            self.anim_fundido(0x26, true, 0.3);
                            // flag 0x34 mientras dura el fundido de 0.3 s: 7 actualizaciones y a la siguiente 0xB
                            // (las 19 veces que pasa en las trazas de PS2: t35/06, t3/09, t6/04...)
                            self.cont = 14;
                        }
                    }
                    0 | 0x26 => {
                        if self.cont > 0 {
                            self.cont -= 1;
                        }
                    }
                    0x40 => {
                        if self.golpe.is_some_and(|(a, fr)| a == 0x40 && self.f >= fr) {
                            self.cam.terminar_corte();
                        }
                        if self.acierto {
                            self.v = 0.0;
                        }
                        if self.termino() && self.cola.is_none() {
                            self.entrar(Pedido::Neutral, p, fw, rt, rumbo_stick, hay_dir);
                        }
                    }
                    _ => {}
                }
                // sin los registros de ataque (`c<pers>_param.bin` antiguo): el acercamiento aproximado del combo
                if !p.con_atk && self.accion == Accion::RushRapido && dist > 1.3 && self.f < self.largo * 0.4
                    && (0x3C..=0x40).contains(&self.anim) {
                    let v = (p.v(4) * 0.5).min(dist - 1.3);
                    self.mover(fw_rival, v);
                }
                // BtlMove_TurnYaw modo 2: con el objetivo fijado (flag 5) el rumbo es el del rival en cada
                // actualización;
                // BtlMove_SetDirection modo 2: dirección horizontal por ese rumbo (cabeceo 0, modo 5: `dy` queda en 0)
                if self.fijado {
                    self.rumbo = yaw_rival;
                    self.mdir = fw_rival;
                }
                self.girar(self.rumbo);
                self.avanzar(0.0, kmh(100.0));
            }
            Accion::Smash => self.ejecutar_smash(p, dist, fw_rival, yaw_rival, nuevo),
            Accion::Remate => {
                let preparando = matches!(self.anim, 0x41 | 0x44 | 0x47 | 0x56 | 0x59 | 0x90 | 0x199
                    | 0x42 | 0x45 | 0x48 | 0x57 | 0x5A | 0x91 | 0x19A);
                if preparando {
                    // BtlAct_SetChargeFromAnim después de BtlAnim_AdvanceThen: la petición de la animación siguiente se
                    // aplica en la actualización siguiente, así que la carga es el progreso de la de carga, 1.0 en la
                    // actualización en que acaba (BtlAnim_Advance deja el fotograma en su longitud)
                    if matches!(self.anim, 0x42 | 0x45 | 0x48 | 0x57 | 0x5A | 0x91 | 0x19A) {
                        self.carga_n = if self.termino() { 1.0 } else { self.progreso() };
                    }
                    if self.termino() {
                        let a = self.anim + 1;
                        self.anim(a, false); // AdvanceThen(+1)
                    }
                    // flag 0x81 (con el objetivo fijado): se acerca a 50 km/h girando 1.8° por actualización
                    if self.fijado {
                        let d = ang(yaw_rival - self.rumbo).clamp(-self.por_act(grados(1.8)), self.por_act(grados(1.8)));
                        self.rumbo = ang(self.rumbo + d);
                        self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                        self.avanzar(kmh(50.0), kmh(100.0));
                    } else {
                        self.avanzar(0.0, kmh(100.0));
                    }
                } else {
                    if self.anim == 0x19B && self.termino() {
                        self.anim(0x19C, false);
                    }
                    self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                    if p.con_atk {
                        // golpe: velocidad de salida del registro al empezar y frenada de 100 km/h; el de 0x66 (0x19B)
                        // va todo el rato a la velocidad del registro
                        let v = p.lanz(self.id_ataque()).unwrap_or(0.0);
                        if self.anim == 0x19B {
                            self.avanzar(v, kmh(100.0));
                        } else {
                            if nuevo && self.anim != 0x19C {
                                self.v = v;
                            }
                            self.avanzar(0.0, kmh(100.0));
                        }
                    } else {
                        self.lanzamiento(p, dist, fw_rival);
                        self.avanzar(0.0, kmh(100.0));
                    }
                }
                self.girar(self.rumbo);
            }
            Accion::Girar3A => {
                // BtlMove_Step(3, 5, 2, 0, 100 km/h): frena; mode 3, his back to the opponent (the animation does the half turn from there)
                if self.fijado {
                    self.rumbo = ang(yaw_rival + PI);
                }
                self.girar(self.rumbo);
                self.avanzar(0.0, kmh(100.0));
            }
            Accion::DesvioPaso => {
                if self.id == 0x3E {
                    // BtlAct_Action3E fase 1: velocidad tipo 4, el rumbo sigue al stick (TurnYaw modo 0, giro tipo
                    // 0), cabeceo modo 2 a 9° por actualización, al instante (aceleración 10000); BtlMove_RequestOrbit
                    // (50, 100)
                    if hay_dir {
                        let tope = self.por_act(p.giro_act(0));
                        let d = ang(rumbo_stick - self.rumbo);
                        self.rumbo = ang(self.rumbo + d.clamp(-tope, tope));
                    }
                    self.girar(self.rumbo);
                    self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                    let obj = if self.fijado { self.cabeceo_rival(2, e.sy).unwrap_or(0.0) } else { 0.0 };
                    let d = (obj - self.cabeceo).clamp(-self.por_act(grados(9.0)), self.por_act(grados(9.0)));
                    self.cabeceo += d;
                    self.dy = sin(self.cabeceo);
                    self.avanzar(p.v(self.agua.tipo(4)), 10000.0);
                    self.pedir_orbita(5.0, 10.0);
                } else {
                    // BtlAct_Action3F fase 1: BtlMove_Step(2, 5, 7, 0, 100 km/h) (de cara al rival con el objetivo
                    // fijado) y la gravedad
                    if self.fijado {
                        self.rumbo = yaw_rival;
                    }
                    self.girar(self.rumbo);
                    self.avanzar(0.0, kmh(100.0));
                }
            }
            Accion::PatadaDash => {
                // BtlAct_FlyingKickHandler fase 1: velocidad tipo 4 (la del dash); si empezó con el rival dentro de angle58
                // va derecho a él en rumbo y cabeceo (BtlMove_SteerAtOpponent con maxStep pi). Los 9° por actualización y
                // los 54° de tope son del desvío del stick, no del giro: antes giraba a 9° y no subía ni bajaba
                let v = p.v(self.agua.tipo(4)) * self.bono;
                match self.anim {
                    0x6B => {
                        if self.termino() {
                            self.anim(0x6C, false);
                        }
                    }
                    0x6C => {
                        if self.termino() {
                            self.anim(0x6D, false);
                        }
                    }
                    _ => {}
                }
                let mut obj = v;
                let mut guia = self.persigue && self.fijado;
                if self.anim == 0x6D {
                    if self.acierto {
                        obj = 0.0;
                        self.v = 0.0;
                    } else if self.parado {
                        // flags 0x5C / 0x5D
                        obj = 0.0;
                        guia = false;
                        if self.bloqueado_empuje() {
                            self.v = 0.0;
                        }
                    }
                }
                if guia {
                    if self.tick {
                        let (dx, dz) = (self.opp[0] - self.pos[0], self.opp[2] - self.pos[2]);
                        let cerca = ((dx * dx + dz * dz).raiz() * 0.1).min(1.0);
                        let acel = if self.cont == 0 { PI } else { grados(9.0) };
                        self.dirigir(e, v, acel, 0.0, grados(54.0) * cerca, 0.0, PI);
                        self.cont = 1;
                    }
                    self.dy = sin(self.cabeceo);
                    self.girar_con(self.rumbo, grados(36.0), 0.5);
                } else {
                    self.girar(self.rumbo);
                }
                self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                self.avanzar(obj, kmh(100.0));
            }
            Accion::Picado => {
                // velocidad tipo 4 con 100 km/h de aceleración por el rumbo y el cabeceo (BtlMove_Step(2 / 6, 6, 3));
                // el golpe 0x70 frena y cae (BtlMove_Fall fuera del vuelo); si conecta, velocidad 0
                let mut obj = p.v(4) * self.bono; // BtlMoveParam_GetSpeed(4) × pose +0xAC
                match self.anim {
                    0x6E => {
                        if self.termino() {
                            self.anim(0x6F, false);
                        }
                    }
                    0x6F => {
                        if self.termino() {
                            self.anim(0x70, false);
                        }
                        self.carga_n = self.progreso(); // BtlAct_SetChargeFromAnim
                    }
                    _ => {
                        obj = 0.0;
                        if self.acierto {
                            self.v = 0.0;
                        }
                    }
                }
                if self.persigue && self.fijado && !(self.anim == 0x70 && self.acierto) {
                    self.rumbo = yaw_rival;
                }
                self.girar(self.rumbo);
                self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                self.dy = sin(self.cabeceo);
                self.avanzar(obj, kmh(100.0));
                if self.anim != 0x70 {
                    self.vy_obj = Some((0.0, kmh(100.0))); // BtlMove_BrakeVertical
                }
            }
            Accion::Agarre => {
                if self.anim == 0x94 && self.termino() {
                    self.anim(0x95, false); // AdvanceThen(0x95)
                }
                if self.anim == 0x186 && self.termino() {
                    self.anim(0x187, false); // AdvanceThen(0x187)
                }
                // agarre que conecta (flag 0x5B: el rival en 0xB8 / 0xBA): lanzamiento 0xB7 (BtlAct_Throw, 0x96 -> 0x98
                // con el corte propio 7 u 8 por BtlChar_FrameMod(2), salvo si el registro del ataque, el 0x55 de
                // BtlAtk_GetId, lleva el flag 0x8000: ninguno de los seis personajes lo lleva) o el gigante 0xB9
                // (0x188 -> 0x18A, sin corte); los dos quedan unidos hasta el final de la animación del lanzado
                if self.rival_agarrado && matches!(self.anim, 0x94 | 0x95 | 0x186 | 0x187) {
                    self.fundido(0.3);
                    if self.gigante {
                        self.anim(0x188, false);
                    } else if p.flags & 0x200 != 0 {
                        // BtlAct_GrabDash fase 2: 0xB4 / 0xB5 con el flag 0x200 del parámetro -> 0xBB
                        // (BtlAct_SlamThrow fase 0: 0x96 con fundido 0.3, held flag 0xE y el corte propio 7). Ninguno
                        // de los seis personajes exportados lleva el flag
                        self.estampa = true;
                        self.estampa_t = 0;
                        self.id = 0xBB;
                        self.vuelo = true;
                        self.anim(0x96, false);
                        if !SIN_CORTE_AGARRE {
                            self.cam.corte(p.cortes[7], 0.0, None);
                        }
                    } else {
                        self.anim(0x96, false);
                        let c = p.cortes[if self.tick { 7 } else { 8 }];
                        let sin_corte = p.registro(0x55).is_some_and(|r| r.flags & 0x8000 != 0);
                        if !SIN_CORTE_AGARRE && !sin_corte {
                            self.cam.corte(c, 0.0, None);
                        }
                    }
                    if !self.estampa {
                        self.girar_hacia_dentro(p);
                    }
                    // BtlAnim_AdvanceThen(chr, 0x98, 0, 1): quieto mientras dura el fundido de 0.3 s (empieza en
                    // 1 − 1 / 9 y baja 1 / 9 por actualización: 7 actualizaciones)
                    self.retener = 14;
                    if !self.gigante && p.flags & 0x80000 != 0 {
                        // react.unk10 (btl_char_hit.c:1347): sin fundido
                        self.fundido(0.0);
                        self.retener = 0;
                    }
                    self.linea(&[if self.gigante {
                        b"lanzamiento gigante" as &[u8]
                    } else if self.estampa {
                        b"lanzamiento en picado"
                    } else {
                        b"lanzamiento"
                    }]);
                }
                if self.estampa {
                    // BtlAct_SlamThrow fase 1: 0x96 -> 0x99 (AdvanceThen sin fundido, en bucle); baja (+Y abajo en el
                    // juego) pasado el 90 % de 0x96 (el progreso tras AdvanceThen: el cuadro del cambio no) y en 0x99:
                    // MoveVertical(1500 km/h, 100 km/h); si no, BrakeVertical. En la primera actualización de 0x99
                    // (BtlAnim_IsNew) el corte propio 8. 0x98 acaba en la decisión. Flags 0x8B (sostiene: en 0x96 /
                    // 0x99), 0x3F (sin empuje), 0x44..0x46. Sin portar: voces, el sonido del dash, la vibración y el
                    // efecto 4
                    let mut baja = false;
                    match self.anim {
                        0x96 => {
                            if self.termino() {
                                self.anim(0x99, true);
                            } else {
                                baja = self.progreso() > 0.9;
                            }
                        }
                        0x99 => {
                            if nuevo && !SIN_CORTE_AGARRE {
                                self.cam.corte(p.cortes[8], 0.0, None);
                            }
                            baja = true;
                        }
                        _ => {}
                    }
                    self.vy_obj = Some((if baja { -kmh(1500.0) } else { 0.0 }, kmh(100.0)));
                }
                if self.anim == 0x96 && self.termino() && !self.estampa {
                    self.anim(0x98, false); // AdvanceThen(0x98)
                }
                if self.anim == 0x188 && self.termino() {
                    self.anim(0x18A, false); // AdvanceThen(0x18A)
                }
                // la arremetida del agarre sale del movimiento de raíz de 0x94 (`mover_raiz`); sin él (sin la tabla de
                // flags o sin animaciones, como en el simulador), aproximada como el acercamiento del combo
                if self.anim == 0x94 && self.raiz_prev.is_none() {
                    self.lanzamiento(p, dist, fw_rival);
                }
                // BtlMove_Step: modo de rumbo 2 en la 0xB5 (con el objetivo fijado, el del rival en cada actualización;
                // dirección horizontal por él), 6 en la 0xB4 / 0xB6 (sin girar)
                if self.id == 0xB5 && self.fijado && matches!(self.anim, 0x94 | 0x95 | 0x9D) {
                    self.rumbo = yaw_rival;
                    self.mdir = fw_rival;
                }
                self.girar(self.rumbo);
                self.avanzar(0.0, kmh(100.0));
            }
            Accion::ChoqueGolpes => {
                // BtlAct_ClashBlowsHandler fase 1 (btl_act_e.c:1361); lo que decide la secuencia al final de una
                // actualización se lee en la siguiente, y su animación (BtlAnim_Request) empieza una después (t12/07)
                let o = if self.tick { core::mem::take(&mut self.choque.orden) } else { 0 };
                if matches!(self.anim, 0x173 | 0x174) {
                    // (flags 0xE6 / 0xED: el aviso de girar el stick, `choque::Choque::aviso`)
                    if self.tick {
                        let c = &mut self.choque;
                        let t = c.t;
                        // BtlInput_TestAction(0x33): una dirección nueva (BTLC_DIR_P) en la actualización; si no, la
                        // cuenta sola cada 4 actualizaciones; los objetos Z la frenan o suman otras (`choque_golpes`)
                        c.cuenta += p.objetos.choque_golpes(t as i32, c.dir_p != 0);
                        // viniendo de una técnica, una más cada 15
                        if c.tec && t % 15 == 0 {
                            c.cuenta += 1;
                        }
                        c.t += 1;
                    }
                    // la secuencia (BtlClash_UpdateB) decide: 0xBF -> 0x175, uno más y el bono de ki (+30000 de Max
                    // Power en el modo potenciado, flag 6); 0xC0 -> 0x176
                    if o & CH_GANA_B != 0 {
                        self.pedir_anim(0x175, false, 0.15);
                        self.choque.cuenta += 1;
                        if self.choque.bono > 0 {
                            self.ki = (self.ki + self.choque.bono as f32).min(KI_MAX);
                            if self.potenciado {
                                self.max_power = (self.max_power + 30000).min(30000);
                            }
                        }
                    } else if o & CH_PIERDE_B != 0 {
                        self.pedir_anim(0x176, false, 0.15);
                    }
                }
                if self.anim == 0x176 && self.f_ant <= self.largo * 0.5 && self.f > self.largo * 0.5 {
                    self.choque.golpe = true; // BtlMember_Damage(opp clashCountB × 60, 8): la aplica la secuencia
                }
                if self.anim == 0x176 && !self.tick && self.f >= self.largo - 0.1 {
                    self.choque.volar = true; // acabada: 0xD5 en la actualización siguiente
                }
                // BtlMove_SteerAtOpponent(100 km/h, tope pi/4), el modelo hacia el rival y pose->facing + 0.5 rad por
                // actualización: SetDirection(3) y Advance(100 km/h) van desviados y los dos giran uno alrededor del
                // otro. El perdedor sale volando hacia atrás de ese rumbo. Sin la vibración
                const DESVIO: f32 = -0.5; // (el rumbo del port va al revés que el del juego)
                if self.tick {
                    if self.fijado {
                        let tope = PI / 4.0;
                        self.rumbo = ang(self.rumbo + ang(yaw_rival - self.rumbo).clamp(-tope, tope));
                    }
                    self.rumbo = ang(self.rumbo + DESVIO);
                    self.choque.yaw_ini = yaw_rival;
                }
                self.girar(ang(self.rumbo - DESVIO));
                // (la actualización entera va en línea recta y BtlMove_PushOut la separa una vez: 5.8° de vuelta)
                self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                self.avanzar(kmh(100.0), 10000.0);
            }
            Accion::ChoquePierde => {
                // BtlAct_ClashLostHandler fase 1: BtlMove_Step(6, 5, 2, 0, 100 km/h) y BtlMove_ApplyGravity
                self.girar(self.rumbo);
                self.avanzar(0.0, kmh(100.0));
                if self.tick && self.cont == 1 {
                    self.pos_104 = self.pos; // BtlChar_SavePlacement, tras la primera actualización
                }
                if self.tick {
                    self.cont = self.cont.saturating_add(1);
                } else if self.f >= self.largo - 0.1 && !self.choque.volar {
                    // 0x172 acabada: con la ropa entera se recarga el modelo roto, una actualización más, y vuelve a
                    // donde empezó (flag 0xF5, BtlChar_PlaceSaved); luego fase 2, 0xD9 con `choque.volar` (t12/05, 06)
                    if self.ropa_rota[1] {
                        self.choque.volar = true;
                    } else if self.trabajo == 0 || !self.ropa_lista {
                        self.trabajo = 1;
                    } else {
                        self.ropa_rota[1] = true;
                        self.pos = self.pos_104;
                        self.pos_ini = self.pos;
                        self.libre = self.pos;
                        self.choque.volar = true;
                    }
                }
            }
            Accion::ChoqueDesv => {
                // BtlAct_ClashVanishHandler fase 1: BtlMove_Step(2, 5, 2, 0, 100 km/h): hacia el rival frenando
                if self.fijado {
                    self.rumbo = yaw_rival;
                }
                self.girar(self.rumbo);
                self.avanzar(0.0, kmh(100.0));
                self.oculto = self.f >= self.largo - 0.1; // flag 0xB desde que acaba 0xF6
            }
            Accion::ChoqueIntercambio => {
                // BtlAct_ClashExchangeHandler fase 1 (btl_act_e.c:1540)
                let mut v = 0.0;
                self.oculto = false;
                if matches!(self.anim, 0x3B | 0x40 | 0x4C | 0x4F) {
                    let (espera, _) = self.tiempos_intercambio();
                    if self.choque.espera >= espera {
                        // (la animación avanza con BtlAnim_SetDuration: `paso_anim`); pasado el 10 % sale a 2000 km/h;
                        // pasado el 70 %, flags 0xB y 0xC4. Sin la vibración
                        if self.progreso() >= 0.1 {
                            if self.f_ant < self.largo * 0.1 {
                                self.pide_desv |= crate::lineas_desv::DESAPARECE;
                                self.choque.destello = true;
                            }
                            v = kmh(2000.0);
                        }
                        if self.progreso() > 0.7 {
                            self.choque.c4 = true;
                        }
                    }
                    // flag 0xB: no se le ve mientras espera, en el primer 10 % del golpe ni pasado el 70 %
                    self.oculto = self.choque.espera < espera || !(0.1..=0.7).contains(&self.progreso());
                    if self.tick {
                        let c = &mut self.choque;
                        if c.espera < espera {
                            c.espera += 1; // ++work[2]
                        }
                        // actionFrame > 0: flag 0xE9 + pick (el aviso del botón, `choque::Choque::aviso`) y la
                        // respuesta: con un botón de cara pulsado (0x78000000), el pedido (0x8000000 << pick) ->
                        // +0xE58 = actionFrame; otro, salvo el pedido del intercambio anterior todavía pulsado, -> -2
                        if c.t > 0 && c.e58 == -1 && c.cara_p != 0 {
                            if c.cara_p & (1 << c.eleccion) != 0 {
                                c.e58 = c.t as i32;
                            } else if c.eleccion_ant < 0 || c.cara_p & (1 << c.eleccion_ant) == 0 {
                                c.e58 = -2;
                            }
                        }
                        c.t += 1;
                    }
                }
                if self.anim == 0x176 && self.f_ant <= self.largo * 0.5 && self.f > self.largo * 0.5 {
                    self.choque.golpe = true; // BtlMember_Damage(opp clashCountB × 600, 8): la aplica la secuencia
                }
                // BtlMove_Step(2, 5, 2, v, 10000): hacia el rival
                if self.fijado {
                    self.rumbo = yaw_rival;
                }
                self.girar(self.rumbo);
                self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                self.avanzar(v, 10000.0);
            }
            Accion::Repelido => {
                // Step(6, 5, 2, 0, 100 km/h) y BtlMove_ApplyGravity (en vuelo frena la vertical)
                self.girar(self.rumbo);
                self.avanzar(0.0, kmh(100.0));
            }
            Accion::AtaqueTabla if matches!(self.id, 0x92 | 0x9B | 0xAB) => {
                // BtlAct_AttackDashHandler fase 1: en 0x197 (bucle) a la velocidad del ataque con aceleración 10000; en
                // 0x198 a 0 frenando 100 km/h, sin empuje (flag 0x3F). BtlMove_Step(6, 6, 3): sin girar rumbo ni
                // cabeceo (los dejó la previa), el modelo hacia el rumbo (36°, 0.3). La inclinación (SetLeanX) no la
                // dibuja el port. Fase 2 (en la decisión): 0x197 -> 0x198
                let (v, a) = if self.anim == 0x197 { (self.atk.vel, 10000.0) } else { (0.0, kmh(100.0)) };
                self.dy = self.desliz_dy;
                self.girar(self.rumbo);
                self.avanzar(v, a);
            }
            Accion::AtaqueTabla if self.id == 0x99 => {
                // BtlAct_AttackVolleyDashHandler fase 1: 0x2D -> 0x19 (fundido 0.1) a velocidad 0; 0x19 en bucle a la
                // velocidad del ataque (aceleración 10000); 0x1A a 0 (a 0 en el acto si topa con el rival).
                // BtlMove_Step(2, 1, 3): con el objetivo fijado, rumbo y cabeceo hacia el rival al instante
                if self.anim == 0x2D && self.termino() {
                    self.anim_fundido(0x19, true, 0.1);
                }
                // al empezar el bucle (BtlAnim_IsNew) el sonido del dash (sin portar) y el held flag 0x4F; en el golpe
                // 0x1A, abajo
                if nuevo && self.anim == 0x19 {
                    self.toque = true;
                }
                if self.anim == 0x1A {
                    self.toque = false;
                }
                let mut v = if self.anim == 0x19 { self.atk.vel } else { 0.0 };
                let a = if self.anim == 0x19 { 10000.0 } else { kmh(100.0) };
                if self.anim == 0x1A && self.bloqueado_empuje() {
                    self.v = 0.0;
                    v = 0.0;
                }
                if self.fijado {
                    self.rumbo = yaw_rival;
                    self.mdir = fw_rival;
                    let d = [self.opp[0] - self.pos[0], self.opp[1] - self.pos[1], self.opp[2] - self.pos[2]];
                    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).raiz().max(1e-4);
                    self.dy = d[1] / l;
                }
                self.girar(self.rumbo);
                self.avanzar(v, a);
            }
            Accion::AtaqueTabla if self.id == 0x95 => {
                // BtlAct_KiVolley95 fase 1: al empezar cada 0x71 / 0x72 (BtlAnim_IsNew) cuenta uno y paga el ki del ki
                // blast (BtlMember_SpendKi(BtlKiBlast_GetKiCost, 0): en Max Power no); cada una en 0.1 s; al acabar,
                // con 10 -> 0xB (en la decisión), si no la siguiente: 0x72 con el flag 0x100 del parámetro (o el +0x70
                // del miembro, que el port no tiene), si no alternando. El disparo sale en el evento de cada animación
                // (el de los ki blasts, tipo 0). BtlMove_Step(2, 5, 7, 0, 100 km/h): de cara al rival, quieto. Sin las
                // variantes de cabeceo (+2 / +4, BtlAct_SetPitchMotion), como el ki blast del port
                if nuevo && matches!(self.anim, 0x71 | 0x72) {
                    self.cont += 1;
                    self.gastar_ki(p.kb_tipos[0].ki, false);
                }
                if matches!(self.anim, 0x71 | 0x72) && self.termino() && self.cont < 10 {
                    let sig = if p.flags & 0x100 != 0 || self.anim == 0x71 { 0x72 } else { 0x71 };
                    // la misma animación otra vez también es nueva (BtlAnim_IsNew en la actualización siguiente)
                    self.reiniciar_anim(sig);
                    self.anim_ejec = usize::MAX;
                }
                if self.fijado {
                    self.rumbo = yaw_rival;
                }
                self.girar(self.rumbo);
                self.avanzar(0.0, kmh(100.0));
            }
            Accion::AtaqueTabla => {
                // partes: mientras sigue otra, al acabar la animación pasa a la siguiente (BtlAnim_AdvanceThen sin
                // fundido); la última acaba en la decisión
                if self.atk_parte + 1 < self.atk.partes && self.termino() {
                    self.atk_parte += 1;
                    let a = self.atk.anim[self.atk_parte];
                    self.anim(a, false);
                }
                // BtlAct_AttackHandler fase 1: con velocidad del registro, hacia el rival en rumbo y cabeceo
                // (BtlMove_Step(2, 1, 3)) a esa velocidad sin límite de aceleración; sin ella, sin girar
                // (BtlMove_Step(6, 6, 3)) frenando a 100 km/h. Al conectar (flag 0x5B) velocidad a 0 (y la de la
                // posición);
                // parado o con choque (0x5C / 0x5D) sin seguir al rival, frenando a 100 km/h, y a 0 si topa con él
                let mut v_obj = self.atk.vel;
                let mut acel = 10000.0;
                let mut sigue = self.atk.vel >= 0.0001;
                if !sigue {
                    v_obj = 0.0;
                    acel = kmh(100.0);
                }
                if self.acierto {
                    v_obj = 0.0;
                    self.v = 0.0;
                }
                if self.parado {
                    v_obj = 0.0;
                    acel = kmh(100.0);
                    sigue = false;
                    if self.bloqueado(dist, fw_rival) {
                        self.v = 0.0;
                    }
                }
                if sigue {
                    self.rumbo = yaw_rival;
                    self.mdir = fw_rival;
                    let d = [self.opp[0] - self.pos[0], self.opp[1] - self.pos[1], self.opp[2] - self.pos[2]];
                    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).raiz().max(1e-4);
                    self.dy = d[1] / l;
                }
                self.girar(self.rumbo);
                self.avanzar(v_obj, acel);
            }
            Accion::DashPersecucion => {
                // BtlAct_RushDashHandler fase 1: 0x23 -> 0x24 (0.15) en bucle; 0x25 (0.1 s) parado. Hacia el rival en
                // rumbo y cabeceo (BtlMove_Step(2, 1, 3)) a 1800 km/h sin límite de aceleración; con el bit 20 de los
                // flags del parámetro, oculto e invulnerable (flags 0xB, 0x42..0x46) a 2200 km/h desde el segundo
                // cuadro.
                // Fase 2: en 0x24, al topar con el rival (BtlMove_IsBlockedByOpponent), 0x25
                let rapido = p.flags & (1 << 20) != 0;
                if self.anim == 0x23 && self.termino() {
                    self.anim_fundido(0x24, true, 0.15);
                }
                if self.anim == 0x24 && self.bloqueado(dist, fw_rival) {
                    self.anim(0x25, false);
                }
                self.oculto = rapido && self.anim != 0x25;
                if self.anim == 0x25 {
                    self.girar(self.rumbo);
                    self.vy = 0.0;
                    self.avanzar(0.0, kmh(100.0));
                } else {
                    // actionFrame: actualizaciones de 30 Hz desde la entrada
                    let v = if rapido { if self.cont > 0 { kmh(2200.0) } else { 0.0 } } else { kmh(1800.0) };
                    if self.tick {
                        self.cont += 1;
                    }
                    self.rumbo = yaw_rival;
                    self.girar(self.rumbo);
                    let d = [self.opp[0] - self.pos[0], self.opp[1] - self.pos[1], self.opp[2] - self.pos[2]];
                    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).raiz().max(1e-4);
                    self.mdir = fw_rival;
                    self.dy = d[1] / l;
                    self.avanzar(v, 10000.0);
                }
            }
            Accion::DesvAtaque => {
                // BtlAct_VanishAttackHandler: paso 0, 6 actualizaciones (oculto desde la 4.ª, flag 0xB); paso 1, en la
                // actualización siguiente, BtlMove_SnapToOpponent (el cuerpo sobre el punto del rival que le toca: el
                // port, a la distancia de separación delante de él, en la línea entre los dos), flags 0xB y 0xCC
                // (cámara sostenida) y sale lo que haya en cola en esa misma actualización (aquí, en el cuadro
                // siguiente)
                if self.tick && !self.tiempo_parado() {
                    if self.anim != 0x26 && self.previa_f > 0 && self.termino() {
                        self.anim_fundido(0x26, true, 0.15);
                    }
                    // BtlAct_PlayAttackPart(chr, &chr->nextAttack, actionFrame, nextAttack.unk18): el plazo
                    self.plazo_parte(self.previa_f);
                    self.previa_f += 1;
                    match self.desv_paso {
                        0 => {
                            self.desv_t += 1;
                            if self.desv_t >= 6 {
                                self.desv_t = 0;
                                self.desv_paso = 1;
                            }
                        }
                        1 => {
                            let d = [self.pos[0] - self.opp[0], self.pos[2] - self.opp[2]];
                            let l = (d[0] * d[0] + d[1] * d[1]).raiz().max(1e-4);
                            self.pos = [self.opp[0] + d[0] / l * self.radio_par, self.opp[1],
                                self.opp[2] + d[1] / l * self.radio_par];
                            self.v = 0.0;
                            self.vy = 0.0;
                            self.rumbo = atan2(-d[0], -d[1]);
                            self.yaw = self.rumbo;
                            self.sostener_cam = 2;
                            self.desv_paso = 2;
                        }
                        _ => {}
                    }
                }
                self.oculto = (self.desv_paso == 0 && self.desv_t >= 4) || self.desv_paso >= 1;
                self.avanzar(0.0, kmh(100.0));
            }
            Accion::AparecerDetras => {
                // BtlAct_WarpBehindAttackHandler (0x2D, src/battle/btl_act_e.c), en su primera actualización: velocidad
                // a 0; BtlMove_WarpBehindOpponent(0) (con el objetivo fijado, flag 5): detrás del rival, en su posición
                // siguiente (su velocidad de una actualización) menos su frente por los dos radios;
                // rumbo, cabeceo y modelo hacia el rival; flags 0x3F, 0xB (oculto), 0xCC (cámara sostenida) y 0x24; y
                // sale lo que haya en cola (aquí, en el cuadro siguiente). Con el flag 0xBA, solo lo de la cola
                if self.trabajo & 1 == 0 && self.sin_vista() {
                    (self.v, self.vy) = (0.0, 0.0);
                    self.trabajo |= 1;
                }
                if self.trabajo & 1 == 0 {
                    self.v = 0.0;
                    self.vy = 0.0;
                    if self.fijado {
                        let fr = [sin(self.rival_yaw), cos(self.rival_yaw)];
                        let v = self.rival_propio;
                        self.pos = [
                            self.opp[0] + v[0] - fr[0] * self.radio_par,
                            self.opp[1] + v[1],
                            self.opp[2] + v[2] - fr[1] * self.radio_par,
                        ];
                    }
                    let d = [self.opp[0] - self.pos[0], self.opp[2] - self.pos[2]];
                    self.rumbo = atan2(d[0], d[1]);
                    self.yaw = self.rumbo;
                    self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                    self.oculto = true;
                    self.sostener_cam = 2;
                    self.trabajo |= 1;
                }
            }
            Accion::AparecerDelante => {
                // BtlAct_WarpAheadAttackHandler (0x2E), en su primera actualización: velocidad a 0;
                // BtlMove_WarpAheadOfOpponent(nextAttack.unk18) con el objetivo fijado: en el camino del rival, su
                // velocidad de una actualización (o, por debajo de 500 km/h, 500 km/h hacia su espalda, -sin / -cos de
                // su rot.y, tal cual el juego) por el plazo, más esa dirección en horizontal por los dos radios;
                // dentro del radio interior del escenario menos el propio (escala la posición entera, como el juego);
                // rumbo, cabeceo y modelo hacia el rival; flags 0x3F, 0xB (oculto), 0xCC (cámara sostenida) y 0x24;
                // y lo que haya en cola. Con el flag 0xBA, solo lo de la cola
                if self.trabajo & 1 == 0 {
                    self.v = 0.0;
                    self.vy = 0.0;
                    if self.fijado && !self.sin_vista() {
                        let min = kmh(500.0);
                        let mut ov = self.rival_propio;
                        if (ov[0] * ov[0] + ov[1] * ov[1] + ov[2] * ov[2]).raiz() < min {
                            ov = [-sin(self.rival_yaw) * min, 0.0, -cos(self.rival_yaw) * min];
                        }
                        let t = self.atk_sig.plazo_t;
                        let mut ofs = ov;
                        let lxz = (ov[0] * ov[0] + ov[2] * ov[2]).raiz();
                        if lxz > 0.0001 {
                            ofs[0] = ov[0] * self.radio_par / lxz;
                            ofs[2] = ov[2] * self.radio_par / lxz;
                        }
                        self.pos = [self.opp[0] + ov[0] * t + ofs[0], self.opp[1] + ov[1] * t + ofs[1]
                            + (self.opp_altura.unwrap_or(self.altura) - self.altura) * 0.5,
                            self.opp[2] + ov[2] * t + ofs[2]];
                        let lim = self.radio_lim();
                        let r = (self.pos[0] * self.pos[0] + self.pos[2] * self.pos[2]).raiz();
                        if r > lim {
                            let k = lim / r;
                            self.pos = [self.pos[0] * k, self.pos[1] * k, self.pos[2] * k];
                        }
                        let d = [self.opp[0] - self.pos[0], self.opp[2] - self.pos[2]];
                        self.rumbo = atan2(d[0], d[1]);
                        self.yaw = self.rumbo;
                        self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                        self.oculto = true;
                        self.sostener_cam = 2;
                    }
                    self.trabajo |= 1;
                }
            }
            Accion::Deslizar => {
                // BtlAct_SlideToAttackHandler fase 1: velocidad a 0 y un cuarto del camino por actualización (4); flags
                // 0x3F, 0xB (oculto), 0xCC y 0x24. Fase 3: BtlMove_TurnToPoint(punto previsto, 180°, 180°): rumbo y
                // cabeceo hacia él al instante (el modelo no)
                if self.tick && !self.tiempo_parado() && self.desliz_n < 4 {
                    self.v = 0.0;
                    self.vy = 0.0;
                    for k in 0..3 {
                        self.pos[k] += self.desliz_paso[k];
                    }
                    self.desliz_n += 1;
                }
                self.oculto = true;
                self.sostener_cam = 2;
                let d = [self.desliz_mira[0] - self.pos[0], self.desliz_mira[1] - self.pos[1],
                    self.desliz_mira[2] - self.pos[2]];
                let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).raiz();
                if abs(d[0]) > 0.0001 || abs(d[2]) > 0.0001 {
                    self.rumbo = atan2(d[0], d[2]);
                    self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                }
                if l > 0.0001 {
                    self.desliz_dy = (d[1] / l).clamp(-1.0, 1.0);
                }
                self.dy = self.desliz_dy;
            }
            Accion::CarreraPrevia => {
                // BtlAct_RushToAttackHandler fase 1: el plazo de esta acción (work[6], desde 0) con
                // BtlAct_PlayAttackPart por actionFrame; en 0xD, a la velocidad del ataque (unk1C) con aceleración
                // 10000 (sin límite); en 0xE, a 0 frenando 100 km/h. BtlMove_Step(2, 1, 3): con el objetivo fijado,
                // rumbo y cabeceo hacia el rival al instante, el modelo girando (36°, 0.3); y la gravedad del vuelo
                if self.tick && !self.tiempo_parado() {
                    self.plazo_parte(self.previa_f);
                    self.previa_f += 1;
                }
                let (v, a) = if self.anim == 0xD { (self.atk_sig.vel, 10000.0) } else { (0.0, kmh(100.0)) };
                if self.fijado {
                    self.rumbo = yaw_rival;
                    self.mdir = fw_rival;
                    let d = [self.opp[0] - self.pos[0], self.opp[1] - self.pos[1], self.opp[2] - self.pos[2]];
                    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).raiz().max(1e-4);
                    self.dy = d[1] / l;
                }
                self.girar(self.rumbo);
                self.avanzar(v, a);
            }
            // la mueve rival::Rival (main.rs); `paso` no llega aquí
            Accion::Reaccion => {}
            Accion::Buscar => {
                // BtlAct_SearchHandler fase 1: 0x17F -> 0x17E (AdvanceThen 0.15), la ventana crece pasado el 50 % de
                // 0x17F y en 0x17E (BtlAct_GrowSearchWindow, una vez por actualización: tablas por tipo, hasta pi y
                // 1000000; el doble con la habilidad 0x6B; sin el bit 7 del rival); con el rival dentro
                // (BtlAct_IsOppInSearchWindow: a menos del medio ángulo del frente y más cerca que alcance ×
                // (0.15 + 0.85 × (1 − ángulo / pi)); con línea de vista) fija el objetivo y se pone
                // de cara a él al instante (BtlMove_TurnYaw(2, pi)). Quieto frenando (Step(6, 6, 7, 0, 100 km/h)).
                // Sin portar: las voces 0x26 (la ventana pasa de 90°) / 0x27, el sonido 0x2C y el efecto 0x15
                let crece = match self.anim {
                    0x17F => {
                        if self.termino() {
                            self.anim_fundido(0x17E, true, 0.15);
                        }
                        self.progreso() > 0.5
                    }
                    _ => true,
                };
                if self.tick {
                    if crece {
                        const ANG: [f32; 10] = [0.02257771464, 0.0275165909, 0.06289506145, 0.1100663636, 0.2935102955,
                            0.02201326983, 0.03036313364, 0.01693328703, 0.01956735225, 0.02515802393];
                        const ALC: [f32; 10] = [3000.0, 3500.0, 20000.0, 30000.0, 40000.0, 3000.0, 4000.0, 2000.0,
                            2500.0, 3000.0];
                        let t = (p.tipo_busqueda as usize).min(9);
                        let k = if p.objetos.tiene(0x6B) { 2.0 } else { 1.0 };
                        self.busq_ang = (self.busq_ang + ANG[t] * k).min(PI);
                        self.busq_alc = (self.busq_alc + kmh(ALC[t]) * k).min(100000.0);
                    }
                    // nunca con el flag 0xB2 (el rival desvanecido en su teletransporte). `yaw_rival` sin objetivo es
                    // el propio rumbo: aquí el rumbo real hacia el rival (BtlOpp_GetYaw)
                    let hacia = atan2(fw_rival[0], fw_rival[1]);
                    // BtlOpp_GetYawFromFacing: el modelo con el giro de su raíz (rot.y + unk64; en el port, restado)
                    let desvio = abs(ang(hacia - (self.yaw - self.giro_raiz)));
                    if !self.rival_oculto
                        && desvio <= self.busq_ang
                        && dist < self.busq_alc * ((1.0 - desvio / PI) * 0.85 + 0.15)
                        // con la habilidad 0x6C, también detrás de algo si ya está en el bucle
                        && (!self.sin_vista() || p.objetos.tiene(0x6C) && self.anim == 0x17E)
                    {
                        self.fijado = true;
                        self.perdido = false;
                        self.rumbo = hacia;
                        self.yaw = hacia;
                    }
                }
                self.girar(self.rumbo);
                self.avanzar(0.0, kmh(100.0));
            }
            Accion::Arrastre => {
                // BtlAct_DragDown fase 1 (actionFrame en `cont`): 0x197 en bucle bajando a 2000 km/h (aceleración
                // 10000, +Y abajo en el juego); 0x198 -> 0x28 (AdvanceThen 0.15) frenando la vertical; 0x28 con la
                // velocidad del parámetro 0xB hasta el 60 %; BtlMove_Step(6, 5, 4): sin girar, hacia atrás en
                // horizontal. Flags 0x3F (sin empuje), 0x44..0x46; la inclinación (SetLeanX −90°) no la dibuja el port
                if self.tick {
                    self.cont += 1;
                }
                let mut v = 0.0;
                match self.anim {
                    0x197 => self.vy_obj = Some((-kmh(2000.0), 10000.0)),
                    0x198 => {
                        if self.termino() {
                            self.anim_fundido(0x28, false, 0.15);
                        }
                        self.vy_obj = Some((0.0, 10000.0));
                    }
                    _ => {
                        if self.progreso() < 0.6 {
                            v = p.v(0xB);
                        }
                        self.vy_obj = Some((0.0, 10000.0));
                    }
                }
                self.girar(self.rumbo);
                self.mdir = [-sin(self.rumbo), -cos(self.rumbo)];
                self.dy = 0.0;
                self.avanzar(v, kmh(100.0));
            }
            Accion::DashZ => {
                // BtlAct_VanishDashHandler fase 1 (actionFrame en `cont`): 0xC dura 0.05 s (BtlAnim_SetDuration) y pasa
                // a 0xD (0.15) en bucle; salvo en el primer cuadro y en 0xE, BtlMove_Step(6, 6, 3, 2000 km/h, 10000)
                // por
                // el rumbo y el cabeceo con los flags 9 y 0x42..0x47 (`intocable`); en 0xE, al acabar 0xB, sin
                // velocidad si topa con el rival, y Step(6, 6, 3, 0, 100 km/h); BtlMove_RequestOrbit(50, 100)
                self.pedir_orbita(5.0, 10.0);
                if self.tick {
                    self.cont += 1;
                }
                self.trabajo += 1;
                // 0xC dura dos actualizaciones (fotogramas 8.7 y 13) y en la primera (BtlAnim_IsNew) frena con
                // Step(6, 6, 3, 0, 100 km/h) (t37/03)
                if self.anim == 0xC && self.trabajo >= 5 {
                    self.anim_fundido(0xD, true, 0.15);
                }
                self.oculto = self.anim == 0xD; // flag 0xB
                self.girar(self.rumbo);
                self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                self.dy = sin(self.cabeceo);
                if self.anim == 0xE {
                    if self.bloqueado_empuje() {
                        self.v = 0.0;
                    }
                    self.avanzar(0.0, kmh(100.0));
                } else if self.trabajo > 2 {
                    self.avanzar(kmh(2000.0), 10000.0);
                } else {
                    self.avanzar(0.0, kmh(100.0));
                }
            }
            Accion::Desviar3C => {
                // BtlAct_Action3C fase 1: BtlMove_Step(6, 6, 7, 0, 100 km/h), quieto frenando; flags 0x1C y 0x52
                self.girar(self.rumbo);
                self.avanzar(0.0, kmh(100.0));
            }
            Accion::ZCounter39 => {
                // BtlAct_Action39 fase 1: BtlMove_Step(6, 5, 2, 0, 100 km/h): frena sin girar
                self.avanzar(0.0, kmh(100.0));
            }
            Accion::Vaiven41 => {
                // BtlAct_Action41 fase 1: 0x193..0x195 -> el reposo (0x26 en vuelo, si no 0; fundido 0.15) en bucle;
                // BtlMove_Step(2, 5, 3, 0, 100 km/h): de cara al rival con el objetivo fijado, frenando. Flags 0xD5 y
                // 0x4E (`vaiven_4e`)
                if (0x193..=0x195).contains(&self.anim) && self.termino() {
                    let reposo = if self.vuelo { 0x26 } else { 0 };
                    self.anim_fundido(reposo, true, 0.15);
                }
                if self.fijado {
                    self.rumbo = yaw_rival;
                    self.mdir = fw_rival;
                }
                self.girar(self.rumbo);
                self.avanzar(0.0, kmh(100.0));
            }
            // BtlAct_Action42 fase 1: BtlMove_Step(6, 6, 7, 0, 100 km/h)
            Accion::Onda42 => self.avanzar(0.0, kmh(100.0)),
            Accion::RushAuto45 => {
                // BtlAct_RushAutoHandler fase 1: 0x37..0x39 y 0x3C..0x3F a triple velocidad (`paso_anim`) y al acabar
                // la siguiente sin fundido; 0x3A -> 0x3C; 0x40 a velocidad normal y al acabar 0xB (el flag 0x90 en
                // `paso`). BtlMove_Step(2, 5, 2, 0, 100 km/h). Flags 0xD5 y 0x88
                match self.anim {
                    0x37..=0x39 | 0x3C..=0x3F => {
                        if self.termino() {
                            let a = self.anim + 1;
                            self.anim_fundido(a, false, 0.0);
                        }
                    }
                    0x3A => {
                        if self.termino() {
                            self.anim_fundido(0x3C, false, 0.0);
                        }
                    }
                    0x40 => {
                        if self.termino() {
                            self.entrar(Pedido::Neutral, p, fw, rt, rumbo_stick, hay_dir);
                        }
                    }
                    _ => {}
                }
                if self.accion == Accion::RushAuto45 {
                    if self.fijado {
                        self.rumbo = yaw_rival;
                        self.mdir = fw_rival;
                    }
                    self.girar(self.rumbo);
                    self.avanzar(0.0, kmh(100.0));
                }
            }
            Accion::Contra6A => {
                // BtlAct_Action6A fase 1: unkD78 = 1 (sin identificar); BtlMove_Step(2, 5, 2, 0, 100 km/h): de cara al
                // rival con el objetivo fijado, en horizontal, frenando desde los 1000 km/h de la entrada. Flag 0xD5;
                // el "flag 0x11 -> vuelo" es el agua (sin agua en el port)
                if self.fijado {
                    self.rumbo = yaw_rival;
                    self.mdir = fw_rival;
                }
                self.girar(self.rumbo);
                self.avanzar(0.0, kmh(100.0));
            }
            Accion::SaltoAtras => {
                // BtlAct_HopBackAttackHandler fase 1: BtlMove_Step(2, 5, 4, velocidad del parámetro 0xB, 100 km/h):
                // con el objetivo fijado de cara al rival, cabeceo a 0, hacia atrás en horizontal
                if self.fijado {
                    self.rumbo = yaw_rival;
                }
                self.girar(self.rumbo);
                self.mdir = [-sin(self.rumbo), -cos(self.rumbo)];
                self.dy = 0.0;
                self.avanzar(p.v(0xB), kmh(100.0));
            }
            Accion::Postura67 => {
                // BtlMember_SpendKi(BtlParam_GetKiDrain67, 0) por actualización (en Max Power no gasta);
                // Step(6, 6, 7, 0, 100 km/h): quieto mirando al rival
                if self.tick && !self.tiempo_parado() {
                    self.gastar_ki((p.ki_67 / 30) as f32, false);
                }
                self.rumbo = yaw_rival;
                self.girar(self.rumbo);
                self.avanzar(0.0, kmh(100.0));
            }
            Accion::Burla => {
                // Step(6, 5, 2, 0, 100 km/h): quieto
                self.girar(self.rumbo);
                self.avanzar(0.0, kmh(100.0));
            }
        }
    }

    /// Registro de ataque de la acción y animación en curso (BtlAtk_GetId; tabla verificada en btl_tech_a.h). Nivel de
    /// carga: < 0.3 débil, < 0.99 medio, si no completo (BTL_ATK_CHARGE_MID / _FULL).
    pub fn id_ataque(&self) -> usize {
        let nivel = if self.carga_n < 0.3 { 0 } else if self.carga_n < 0.99 { 1 } else { 2 };
        match self.accion {
            // animación 0xF8 (la acción 0x6A): 0x57
            Accion::Contra6A if self.anim == 0xF8 => 0x57,
            // 0x37: 0 (primer golpe); 0x38..0x40: 2..10 (también el combo automático 0x45, que pone las mismas
            // animaciones)
            Accion::Rush | Accion::RushAuto45 => match self.anim {
                0x38..=0x40 => 2 + (self.anim - 0x38),
                _ => 0,
            },
            // BtlAtk_GetId, acción 0x46: anims 0x3C..0x40 -> registros 0x4E..0x52 (fuera de ellas, -1: sin registro)
            Accion::RushRapido => match self.anim {
                0x3C..=0x40 => 0x4E + (self.anim - 0x3C),
                _ => usize::MAX,
            },
            Accion::Smash => {
                let i = match self.anim {
                    0x58 => 0,
                    0x5B => 1,
                    0x52 => 2,
                    0x55 => 3,
                    _ => 4, // 0x4C | 0x4F
                };
                if self.carga_perfecta || self.smash_total { 0x67 + i } else { [0x13, 0x18, 0x1D][nivel] + i }
            }
            // acción 0x37 (el estallido de Max Power): registro 0x66
            Accion::Carga | Accion::Onda42 => 0x66,
            Accion::Remate => match self.id {
                0x5E => 0x48 + nivel, // animación 0x43
                0x5F => 0x4B + nivel, // animación 0x46
                0x60 => 0xB + nivel,
                0x61 => 0x2E + nivel,
                0x62 => 0x31 + nivel,
                0x63 => 0x11 + self.ultimo_golpe() as usize, // animación 0x93
                0x64 => [0x59, 0x5B, 0x5D][nivel],
                0x65 => [0x5A, 0x5C, 0x5E][nivel],
                // 0x66: animación 0x19B: el primer golpe, los de en medio y el último
                _ => 0x7E + 3 * nivel + match self.ventanas {
                    Some((a, _, n)) if a == self.anim && self.ventana_ult >= 0 => {
                        let v = self.ventana_ult as usize;
                        if v == 0 { 0 } else if v + 1 < n { 1 } else { 2 }
                    }
                    _ => 0,
                },
            },
            Accion::PatadaDash => 0x22 + nivel * 2 + self.ultimo_golpe() as usize, // animación 0x6D
            Accion::Picado => 0x28 + nivel * 2 + self.ultimo_golpe() as usize,     // animación 0x70
            // 0xB4 / 0xB7: 0x55; 0xB6 / 0xB9: 0x56
            Accion::Agarre => if self.gigante { 0x56 } else { 0x55 },
            // acciones 0x5A..0x5D -> registros 0x43..0x46
            Accion::AtaqueDesv => 0x43 + (self.id as usize).saturating_sub(0x5A).min(3),
            // acciones 0x70..0xAD: el registro de ataque +0x03 de su fila de la tabla
            Accion::AtaqueTabla => self.atk.registro,
            // acciones 0x6B..0x6F -> registros 0x34..0x38, o 0x3E..0x42 con +0xD68 > 0 (BtlAtk_GetId)
            Accion::GolpeCircular => {
                (if self.cadena_hd > 0 { 0x3E } else { 0x34 }) + (self.id as usize).saturating_sub(0x6B).min(4)
            }
            // golpe 0x67 / 0x6A / 0x61 / 0x64 / 0x5E -> 0x34.. por debajo de la carga completa, 0x39.. con ella
            Accion::DashSmash => {
                let i = match self.anim {
                    0x67 => 0,
                    0x6A => 1,
                    0x61 => 2,
                    0x64 => 3,
                    _ => 4,
                };
                // en la cadena de persecución (+0xD68 > 0), 0x3E..0x42 con cualquier carga
                (if self.cadena_hd > 0 {
                    0x3E
                } else if self.carga_n >= 0.99 {
                    0x39
                } else {
                    0x34
                }) + i
            }
            _ => 0,
        }
    }

    /// Alcance (m) del golpe por cercanía de esta actualización: flag 0x4A (BtlAct_ChargeHandler: el estallido 0x36 al
    /// llenar Max Power, pasado su 25 % y sin el bit 0x10 de los flags del personaje), 5 alturas, de 2 a 15 m.
    fn alcance_explosion(&self, p: &Params) -> Option<f32> {
        if self.accion == Accion::Onda42 {
            // held flag 0x4B hasta la mitad de la animación: 2 alturas
            return (self.progreso() <= 0.5).then(|| (self.altura * 2.0).clamp(2.0, 15.0));
        }
        (self.accion == Accion::Carga && self.anim == 0x36 && self.progreso() > 0.25 && p.flags & 0x10 == 0)
            .then(|| (self.altura * 5.0).clamp(2.0, 15.0))
    }

    /// La animación ya va por su último golpe (BtlAtk_GetId: fotograma >= BtlObjAnim_QueryEvent(obj, 1, 0, 2), el
    /// principio de la última ventana). Con una sola ventana lo es al abrirse.
    fn ultimo_golpe(&self) -> bool {
        matches!(self.ventanas, Some((a, w, n)) if a == self.anim && n > 0 && self.f >= w[n.min(8) - 1].0)
    }

    /// Lanzamiento al soltar un golpe sin los registros de ataque (`c<pers>_param.bin` antiguo): aproximado como el
    /// acercamiento del combo, a la velocidad del dash durante el primer 40 % sin pasar de 1.3 del rival.
    fn lanzamiento(&mut self, p: &Params, dist: f32, fw_rival: [f32; 2]) {
        if self.fijado && dist > 1.3 && self.f < self.largo * 0.4 {
            let v = (p.v(4) * 0.5).min(dist - 1.3);
            self.mover(fw_rival, v);
        }
    }

    /// BtlAct_SmashChargeHandler, fase "ejecutar".
    fn ejecutar_smash(&mut self, p: &Params, dist: f32, fw_rival: [f32; 2], yaw_rival: f32, nuevo: bool) {
        let preparacion = matches!(self.anim, 0x4A | 0x4D | 0x50 | 0x53 | 0x56 | 0x59);
        let carga = matches!(self.anim, 0x4B | 0x4E | 0x51 | 0x54 | 0x57 | 0x5A);
        let mut obj = 0.0;
        let mut acel = kmh(100.0);
        // BtlAct_SmashFullHandler: BtlMove_Step(modo 2) pone el rumbo hacia el rival en cada actualización, también en
        // el golpe, salvo parado (flag 0x5C)
        if self.smash_total && self.fijado && self.tick && !(self.parado && !(preparacion || carga)) {
            self.rumbo = yaw_rival;
        }
        if (preparacion || carga) && self.smash_total {
            // 0x4D..0x52: preparación -> carga (0.2 s) -> golpe, con el resto parado (flag 0x125) y la carga en 1
            if self.termino() {
                let a = self.anim + 1;
                self.anim(a, false);
            }
        } else if preparacion || carga {
            if !self.carga_perfecta {
                if preparacion && self.termino() {
                    let a = self.anim + 1;
                    self.anim(a, false); // AdvanceThen(+1)
                } else if carga && self.termino() {
                    self.trabajo |= 1; // se suelta solo al acabar la carga
                }
                // BtlAct_StepCharge: +ritmo/22.5 por actualización hasta 1; nivel = carga / ritmo (1 al completarse)
                if self.tick {
                    let r = p.tasa_carga(self.medidor);
                    self.carga_t = (self.carga_t + r / 22.5).min(1.0);
                    self.carga_n = if self.carga_t < 1.0 { self.carga_t / r } else { 1.0 };
                    if self.carga_n >= 1.0 {
                        self.fx_brillo = true;
                        self.carga_llena += 1;
                    }
                }
                // flag 0x81 (con el objetivo fijado): se acerca a 50 km/h girando 1.8° por actualización
                if self.fijado {
                    let d = ang(yaw_rival - self.rumbo).clamp(-self.por_act(grados(1.8)), self.por_act(grados(1.8)));
                    self.rumbo = ang(self.rumbo + d);
                    obj = kmh(50.0);
                }
            } else {
                // carga perfecta (flag 0x84): desaparece y a partir de la 2.ª actualización va hacia el rival a
                // 3500 km/h; a la 6.ª pasa a la animación siguiente (invulnerable entre tanto)
                if self.tick {
                    if self.cont == 0 {
                        self.pide_desv |= crate::lineas_desv::DESAPARECE;
                    }
                    self.cont += 1;
                    if self.cont >= 2 {
                        self.rumbo = yaw_rival;
                        obj = kmh(3500.0);
                        acel = 10000.0;
                        // flag 0xB (BtlChar_SetFlag: el modelo no se dibuja) desde el 2.º cuadro
                        self.oculto = true;
                    }
                    if self.cont >= 6 {
                        let a = self.anim + 1;
                        self.anim(a, false);
                        self.oculto = false;
                    }
                } else if self.cont >= 2 {
                    obj = kmh(3500.0);
                    acel = 10000.0;
                }
            }
        } else if p.con_atk {
            // golpe: velocidad de salida del registro en su primera actualización (BtlAnim_IsNew), luego frena
            if nuevo {
                self.v = p.lanz(self.id_ataque()).unwrap_or(0.0);
            }
        } else {
            // golpe sin registros: aproximación
            self.lanzamiento(p, dist, fw_rival);
        }
        self.mdir = [sin(self.rumbo), cos(self.rumbo)];
        self.girar(self.rumbo);
        self.avanzar(obj, acel);
    }

    /// BtlAct_SuperWarpBeamHandler (tipo 9), la carga +1 desde que el efecto ha cargado (`cargado`, flag 0xA7), por
    /// actualización: 1) siete actualizaciones, oculto desde la cuarta (flag 0xB); 2) sobre el rival
    /// (BtlMove_SnapToOpponent); 3) delante de él, a los dos radios + 40 unidades y 20 más abajo, de cara
    /// (BtlMove_WarpInFrontOfOpponent); 4) siete más, oculto las dos primeras, y dispara (+2).
    #[inline(never)]
    fn teletransporte_rayo(&mut self, cargado: bool, base: usize, yaw_rival: f32) {
        if !self.tick {
            return;
        }
        match self.tec_etapa {
            0 => {
                if cargado {
                    self.pide_desv |= crate::lineas_desv::DESAPARECE;
                    (self.tec_etapa, self.tec_sub) = (1, 0);
                }
            }
            1 => {
                self.tec_sub += 1;
                self.oculto = self.tec_sub > 3;
                if self.tec_sub >= 7 {
                    (self.tec_etapa, self.tec_sub) = (2, 0);
                }
            }
            2 => {
                self.oculto = true;
                self.pos = self.opp;
                (self.v, self.vy, self.impulso) = (0.0, 0.0, [0.0; 2]);
                self.teletransporte = true;
                self.tec_etapa = 3;
            }
            3 => {
                if self.fijado {
                    let d = self.radio_par + 4.0;
                    let q = self.rival_propio;
                    self.pos = [self.opp[0] + q[0] + sin(self.rival_yaw) * d, self.opp[1] + q[1] - 2.0,
                        self.opp[2] + q[2] + cos(self.rival_yaw) * d];
                    self.rumbo = atan2(self.opp[0] - self.pos[0], self.opp[2] - self.pos[2]);
                }
                self.yaw = self.rumbo;
                self.teletransporte = true;
                self.pide_desv |= crate::lineas_desv::APARECE;
                self.cam.saltar();
                self.tec_etapa = 4;
            }
            _ => {
                let _ = yaw_rival;
                self.tec_sub += 1;
                if self.tec_sub == 1 {
                    self.cam.terminar_corte();
                }
                self.oculto = self.tec_sub < 3;
                if self.tec_sub >= 7 {
                    self.oculto = false;
                    self.tec_sub = 0;
                    self.fase = Fase::Disparo;
                    self.anim(base + 2, false);
                }
            }
        }
    }

    /// Fases de una técnica de las ranuras 2..4.
    #[inline(never)]
    fn ejecutar_tecnica(&mut self, e: &Entrada, p: &Params, dist: f32, fw_rival: [f32; 2], yaw_rival: f32) {
        let _ = fw_rival;
        let r = self.tec_ranura;
        let t = p.tec[r - 2];
        let base = 0x105 + (r - 2) * 0x22;
        self.tec_t += 1.0;
        self.paso_aviso(e, &t, base);
        if self.fase != Fase::RushIda {
            // quieto: BtlMove_Step(6, 6, 7, 0, 200 km/h) en el rush, 100 km/h en los rayos
            self.avanzar(0.0, kmh(if t.es_rush() { 200.0 } else { 100.0 }));
        }
        // flag 0x72 (el disparo agarró): la técnica pasa a la secuencia (BtlAct_SuperBeamHandler fase 2 -> cls +
        // 0x12B);
        // los demás disparos de la técnica desaparecen con el cambio de acción
        // (la acción cambia en la actualización siguiente a la del contacto)
        if let Some(rr) = self.agarre_tec.take_if(|_| self.tick) {
            if rr as usize == r && self.fase != Fase::Secuencia {
                for q in self.proyectiles.iter_mut() {
                    if q.is_some_and(|q| q.ranura >= 2) {
                        *q = None;
                    }
                }
                self.empezar_secuencia(&t, base);
                return;
            }
        }
        if core::mem::take(&mut self.cierre_tec) && !matches!(self.fase, Fase::Secuencia | Fase::Cierre) {
            // BtlAct_SuperRushFinishHandler fase 0: BtlAnim_Play(+0x15, 0.0), parado
            for q in self.proyectiles.iter_mut() {
                if q.is_some_and(|q| q.ranura >= 2) {
                    *q = None;
                }
            }
            self.vol_dano = (self.dano_tecnica(&t, r, false, false), self.dano_tecnica(&t, r, true, false));
            self.vol_esc = t.esc_escenario;
            self.efe.rayo = None;
            (self.v, self.vy) = (0.0, 0.0);
            self.fase = Fase::Cierre;
            self.tec_t = 0.0;
            self.cam.terminar_corte();
            self.fundido(0.0);
            self.anim(base + 0x15, false);
            return;
        }
        // AdvanceThen cambia de animación y la misma actualización ya se mueve (ps2_trazas t12/04: a 1600 km/h en el
        // primer cuadro de 0x129)
        if self.fase == Fase::RushPrep && self.termino() {
            // +2: arranque del rush (BtlAct_SuperRushDashHandler: AdvanceThen(+2, 0.0); en su primer cuadro
            // ChrCam_EndCut termina el corte de la técnica, que es HOLD y con SNAP_END: la cámara vuelve a la
            // normal sin interpolar)
            self.fase = Fase::RushIda;
            self.fundido(0.0);
            self.anim(base + 2, false);
            self.cam.terminar_corte();
            self.tec_t = 0.0;
            self.lento = 0;
            self.trabajo &= !8;
            if t.tipo == 6 && self.fijado {
                // tipo 6: recto por el rumbo y el cabeceo hacia el rival que fijó la entrada
                self.guiar(&Entrada::default(), p, true, 0.0, 2);
            }
        }
        match self.fase {
            Fase::Pose => {
                if self.termino() {
                    self.vuelo |= t.vuela();
                    self.fase = Fase::Inicio;
                    self.anim(base, false);
                    // cambio de acción 0x105 -> técnica: ChrCam_EndCut y BtlSuper_RequestCut (ranura 4 -> corte 2)
                    self.cam.terminar_corte();
                    if p.tec[2].tipo != 2 {
                        self.cam.corte(p.cortes[2], 0.0, None);
                    }
                }
            }
            Fase::Inicio if self.tec_rapida => {
                // forma rápida: el inicio dura 0.1 s (`paso_anim`) y pasa al disparo (+2) sin la carga
                if self.termino() {
                    self.tec_t = 0.0;
                    self.tec_carga = 0.0;
                    // (tipo 8, BtlAct_SuperRushFollowHandler: al vuelo que lleva el jugador)
                    self.fase = if t.tipo == 8 { Fase::RushIda } else { Fase::Disparo };
                    self.anim(base + 2, false);
                }
            }
            Fase::Inicio => {
                if self.termino() {
                    self.tec_t = 0.0;
                    if t.dispara() {
                        self.fase = Fase::Carga;
                        self.anim(base + 1, true);
                    } else {
                        // BtlAct_SuperRushDashHandler: BtlAnim_AdvanceThen(+1, 0.0): sin fundido
                        self.fase = Fase::RushPrep;
                        self.fundido(0.0);
                        self.anim(base + 1, false);
                    }
                }
            }
            Fase::Carga if t.tipo == 2 => {
                // BtlAct_SuperChargeHandler (0x10F..0x111), animación +1 en bucle, por actualización de 30 Hz:
                // fase 1: contador + 1 (al llegar al límite, +0x1CC × 30, dispara solo); carga = contador × 2 / límite,
                // llena (1) a la mitad del límite; con el disparo pedido, animación +2.
                // fase 2: la entrada 0x6F (BTLC_SWITCH: con el flag 0xA2 de la carga, △ suelto; BtlInput_TestSwitch)
                // pide el disparo para la actualización siguiente y, con la carga llena, levanta el flag 0x9C.
                // La habilidad 0x4A carga × 1.5. No portado: los efectos y sonidos de la carga llena.
                if self.tick {
                    let limite = ((t.carga_limite * 30.0) as i32).max(1);
                    self.tec_carga_t += 1;
                    if self.tec_carga_t >= limite {
                        self.tec_suelta = true;
                    }
                    let k = if p.objetos.tiene(0x4A) { 1.5 } else { 1.0 };
                    self.tec_carga = (self.tec_carga_t as f32 * 2.0 / limite as f32 * k).min(1.0);
                    if self.tec_suelta {
                        self.tec_carga_t = 0;
                        self.fase = Fase::Disparo;
                        self.anim(base + 2, false);
                        self.cam.terminar_corte();
                        self.linea(&[if self.tec_9c { b"tecnica cargable: disparo con la carga llena (0x9C)" }
                            else if self.tec_carga >= 1.0 { b"tecnica cargable: disparo con la carga llena" }
                            else { b"tecnica cargable: disparo sin la carga llena" }]);
                    } else if !e.blast {
                        self.tec_suelta = true;
                        self.acepta_aviso |= !self.tec_9d;
                        self.tec_9d = true;
                        if self.tec_carga >= 1.0 {
                            self.tec_9c = true;
                        }
                    }
                }
            }
            Fase::Carga => {
                // el juego espera a que el efecto termine de cargar (flag 0xA7) con un tope de 150
                // actualizaciones; sin efectos, una vuelta de la animación de carga (mínimo 0.5 s)
                let cargado = if self.efe.hay[r] || self.efe.cuenta[r] {
                    self.efe.a7
                } else {
                    self.tec_t >= (self.largo / RITMO).max(30.0)
                };
                if t.tipo == 9 {
                    self.teletransporte_rayo(cargado || self.tec_t >= 300.0, base, yaw_rival);
                } else if self.tick && (cargado || self.tec_t >= 300.0) && (self.ropa_lista || t.flags & 0x2000 == 0) {
                    // (only the ones that leave their own user with 1 of health wait for the clothes, which are theirs)
                    // (el flag 0xA7 que pone el efecto se mira en la actualización siguiente)
                    self.fase = Fase::Disparo;
                    self.anim(base + 2, false);
                    // primer cuadro del disparo (BtlAnim_IsNew): ChrCam_EndCut (BtlAct_SuperBeamHandler y los demás)
                    self.cam.terminar_corte();
                }
            }
            Fase::Disparo => {
                if self.tec_sub & 0x100 == 0 {
                    // primer cuadro (BtlAnim_IsNew): el tipo 3 paga cada disparo con vida (BtlSuper_GetRecoilDamage) y
                    // los rayos con el flag 0x2000 se quedan con 1 (la autodestrucción)
                    self.tec_sub |= 0x100;
                    if t.tipo == 3 {
                        self.dano_propio += t.retroceso;
                        self.tec_sub += 1;
                        if self.tec_sub & 0xFF == 1 {
                            self.tec_9d = false; // shots == 1: borra 0x9D y 0x9E
                        }
                    } else if matches!(t.tipo, 0 | 7) && t.flags & 0x2000 != 0 {
                        self.dano_propio = i32::MAX;
                        self.ropa_rota[1] = true; // BtlChange_SetDone en el primer cuadro del disparo
                    }
                }
                // BtlSuper_ShakeOnEvent(tipo 0): con flagsA 0x4000000, temblor (10, 0.2) 4 fotogramas antes del
                // evento de disparo (0x400) de la animación
                if self.flags_a(r) & 0x4000000 != 0 {
                    if let Some((a, fr, 0 | 1)) = self.disparo {
                        let ev = (fr - 4.0).max(0.0);
                        if a == self.anim && (self.f_ant < ev || (ev == 0.0 && self.f_ant == 0.0)) && self.f >= ev
                            && self.f > self.f_ant {
                            self.sacudir_tec(r, 10.0, 0.2);
                        }
                    }
                }
                if self.termino() {
                    if !self.tec_disparado {
                        // animación sin evento FIRE: sale al final
                        if !self.disparo_rafaga(&t) {
                            self.disparar(0x1F, true, t.vel, t.giro, t.tiempo, t.dano, None, self.tec_ranura as u8,
                                Some(&t), 0);
                        }
                        self.tec_disparado = true;
                    }
                    self.tec_t = 0.0;
                    if t.tipo == 1 && self.tec_rapida {
                        // BtlAct_SuperQuickLongBeamHandler: del disparo a la segunda fase
                        self.fase = Fase::Rayo2;
                        self.anim(base + 4, false);
                    } else {
                        self.fase = Fase::Rayo;
                        self.anim(base + 3, true);
                    }
                }
            }
            Fase::Rayo => {
                // BtlSuper_ShakeOnEvent(tipo 1): con flagsA 0x8000000, temblor (3, 0.1) en cada actualización
                if self.flags_a(r) & 0x8000000 != 0 {
                    self.sacudir_tec(r, 3.0, 0.1);
                }
                if t.tipo == 3 {
                    // BtlAct_SuperRepeatHandler fase 2: en el bucle, pasadas 16 actualizaciones, △ tira otro; se acaba
                    // con el límite de disparos, con 1 de vida o al tiempo del disparo (+0x24), cuando ya no queda
                    // ninguno suyo en el aire
                    if self.tick {
                        let n = (self.tec_t / 2.0) as i32;
                        let hechos = self.tec_sub & 0xFF;
                        let parar = n >= (t.tiempo * 30.0) as i32 - 1 || self.salud_ratio * p.vida_max as f32 <= 1.5
                            || hechos >= t.disparos;
                        if parar {
                            if !self.proyectiles.iter().flatten().any(|q| q.ranura as usize == r) {
                                self.fase = Fase::Final;
                                self.anim(base + 6, false);
                            }
                        } else if n >= 16 && e.blast_p {
                            self.tec_sub = hechos;
                            self.tec_t = 0.0;
                            self.tec_disparado = false;
                            self.fase = Fase::Disparo;
                            self.anim(base + 2, false);
                        }
                    }
                    return;
                }
                // bucle de disparo hasta que el rayo se acaba (flag 0xA8) o 150 actualizaciones
                // (el flag se mira en la actualización siguiente: el bucle se ve al menos una, t39/02 y t39/04)
                let mira = self.tick && self.tec_t >= 2.0;
                let acabado = mira && if self.efe.hay[r] { core::mem::take(&mut self.efe.a8) } else { !self.hay_rayo() };
                if acabado || (mira && self.tec_t >= 300.0) {
                    if t.tipo == 1 {
                        self.fase = Fase::Rayo2;
                        self.anim(base + 4, false);
                    } else {
                        self.fase = Fase::Final;
                        self.anim(base + 6, false);
                    }
                    self.tec_t = 0.0;
                }
            }
            Fase::Rayo2 => {
                // +4 -> +5 en bucle hasta el flag 0xA9 (el disparo se ha acabado, EftRingShot_Term) o 150
                // actualizaciones
                if self.anim == base + 4 {
                    if self.termino() {
                        self.anim(base + 5, true);
                        self.tec_t = 0.0;
                    }
                } else if self.tick && self.tec_t >= 2.0 && (self.tec_t >= 300.0 || (if self.efe.hay[r] {
                    core::mem::take(&mut self.efe.a9)
                } else {
                    !self.proyectiles.iter().flatten().any(|q| q.ranura as usize == r)
                })) {
                    for q in self.proyectiles.iter_mut().filter(|q| q.is_some_and(|q| q.ranura as usize == r)) {
                        *q = None;
                    }
                    self.fase = Fase::Final;
                    self.anim(base + 6, false);
                }
            }
            Fase::Choque => {
                // BtlAct_ClashStruggleHandler fase 1, por actualización: ChrCam_AddShake(5, 0.1) y, desde la 16
                // (actionFrame >= 0x10), una más en clashPower con una dirección nueva (BtlInput_TestAction(0x33)). El
                // aviso de girar el stick (flag 0xE6) es `choque::Choque::aviso`; sin la vibración
                self.rumbo = yaw_rival;
                if self.tick {
                    self.cam.temblor(5.0, 0.1);
                    let c = &mut self.choque;
                    if c.t >= 0x10 && c.dir_p != 0 {
                        c.poder += 1;
                    }
                    c.t += 1;
                }
            }
            Fase::RushPrep => {}
            Fase::RushIda => {
                // BtlHit_CheckRush (btl_char_hit.c:885): los cuerpos se tocan (BtlMove_IsBlockedByOpponent: el empuje
                // de la separación movió a este luchador y las alturas se solapan)
                // (solo con el flag 0x49: en el bucle +3 y, el tipo 6, también en +2 desde la tercera actualización)
                let filo = match t.tipo {
                    6 => self.anim == base + 3 || self.anim == base + 2 && self.f > 4.0,
                    10 => true,
                    _ => self.anim == base + 3,
                };
                let junto = self.tick && filo && self.bloqueado_empuje();
                if junto && t.es_rush() && self.carrera_fallida(&t, t.tipo == 10) {
                    return;
                }
                let contacto = junto && self.rival_golpeable && (t.es_rush() || !self.se_libra(self.tec_ranura, false));
                // BtlHit_CheckRush: guardia de frente (BtlColl_IsGuarding y no BtlHit_IsFromBehind) y técnica sin el
                // bit
                // 1: el atacante recibe el flag 0x6F (-> 0xCA) y el defensor el 0x6D (-> 0xC9) y pierde 20000 de ki
                if contacto && t.es_rush() && self.rival_guardia && t.flags & 1 == 0 {
                    self.evento = Some(Evento::RushParado);
                    self.enfriamiento = t.enfr * 60.0;
                    self.repelido();
                    return;
                }
                if t.tipo == 10 {
                    // BtlAct_SuperRushStrikeHandler: +2 avanzando a 100 km/h por el rumbo, golpe en su segunda mitad;
                    // al acabar, +6
                    self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                    self.avanzar(kmh(100.0), kmh(100.0));
                    if self.progreso() > 0.5 && contacto {
                        self.empezar_secuencia(&t, base);
                    } else if self.termino() {
                        self.fase = Fase::Final;
                        self.anim(base + 6, false);
                    }
                } else {
                    // (la 0x127, en 0.1 s: `paso_anim`)
                    if self.anim == base + 2 && self.termino() {
                        self.fundido(0.0); // AdvanceThen(+3, 0.0)
                        self.anim(base + 3, true);
                        self.tec_t = 0.0; // work[3] solo cuenta en el bucle
                    }
                    let v = t.vel_rush * K30; // BtlSuper_GetRushSpeed (10 km/h)
                    if t.tipo == 8 {
                        // BtlAct_SuperRushFlyHandler: quieto en +2; en +3 lo lleva el jugador: de cara al rival en el
                        // primer cuadro y después 7.2° por actualización con el stick de lado (BtlMove_TurnYaw modo 1)
                        // y 5.4° con el de arriba / abajo (BtlMove_TurnPitch modo 0)
                        if self.anim != base + 3 {
                            self.avanzar(0.0, kmh(200.0));
                            return;
                        }
                        if self.trabajo & 8 == 0 {
                            self.trabajo |= 8;
                            self.rumbo = yaw_rival;
                            self.yaw = yaw_rival;
                            self.cabeceo = self.cabeceo_rival(1, 0.0).unwrap_or(0.0);
                        }
                        if self.tick {
                            self.rumbo = ang(self.rumbo - grados(7.2) * e.sx);
                            let tope = PI / 2.0 - 0.01;
                            self.cabeceo = (self.cabeceo - grados(5.4) * e.sy).clamp(-tope, tope);
                        }
                    } else if t.tipo != 6 && self.tick {
                        // BtlMove_SteerAtOpponent con los giros +0x80[2..3] / +0x90[2..3] × cercanía
                        let primero = self.trabajo & 8 == 0;
                        self.guiar(e, p, primero, v, 2);
                        self.trabajo |= 8;
                    }
                    self.girar_con(self.rumbo, grados(36.0), 0.5);
                    self.mdir = [sin(self.rumbo), cos(self.rumbo)];
                    self.dy = sin(self.cabeceo);
                    self.avanzar(v, 10000.0);
                    if contacto && t.es_rush() {
                        self.empezar_secuencia(&t, base);
                    } else if contacto {
                        // tipo 8 (0x124): golpea al pasar, sin secuencia, y se quita su parte
                        // (BtlSuper_GetRecoilDamage, btl_char_coll_b.c:840)
                        self.dano_propio += t.retroceso.max(0);
                        let r = self.tec_ranura;
                        self.evento = Some(Evento::ImpactoTec(r as u8, self.dano_tecnica(&t, r, false, false),
                            self.dano_tecnica(&t, r, true, false), self.rumbo, 0, true));
                        self.efe.golpe_cuerpo = true;
                        self.v = 0.0;
                        self.fase = Fase::Final;
                        self.anim_fundido(base + 6, false, 0.15);
                    } else if self.anim == base + 3 && self.tick {
                        // fin del bucle: 16 actualizaciones por debajo de 100 km/h, el tiempo del disparo
                        // (shotTime × 30 actualizaciones) o sin objetivo fijado -> +6 con velocidad 0
                        let mut parar = !self.fijado;
                        if self.v < kmh(100.0) && t.tipo != 8 {
                            self.lento += 1;
                            parar |= self.lento >= 16;
                        } else {
                            self.lento = 0;
                        }
                        if self.tec_t / 2.0 > t.tiempo * 30.0 && !self.tec_rapida {
                            parar = true;
                        }
                        if parar {
                            self.v = 0.0;
                            self.fase = Fase::Final;
                            self.anim_fundido(base + 6, false, 0.15);
                        }
                    }
                }
            }
            Fase::Secuencia => {
                // BtlAct_SuperRushSequenceHandler (atacante): quieto, cada paso acaba con su animación y pasa a la
                // siguiente (+1) hasta `pasos`; al final BtlSuper_Finish -> 0xB. El daño lo reparten los eventos de
                // golpe de las animaciones (BtlSuper_SetupRushDamage): aquí, el total del registro al empezar.
                self.vy_obj = Some((0.0, kmh(100.0)));
                // partner (graficos/partner.rs): BtlPartner_StepAnim en cada actualización tras el paso thr.unk18
                let espera = t.partner.map_or(i32::MIN, |p| p.2 as i32);
                if self.partner_pedido && self.partner_anim.is_some() {
                    self.partner_f += RITMO;
                }
                let nivel = self.anim as i32 - (base as i32 + 0x17);
                self.seq_libre = nivel == t.pasos - 1 && !(t.flags & 0x80000 != 0 && nivel == t.paso_ropa)
                    && t.flags & 0x2000 == 0;
                if self.termino() {
                    // thr.unk4C (bit 0x80000 de la técnica) y unk48 (bit 0x2000): con la ropa aún entera, el modelo de
                    // la víctima / del atacante se recarga al acabar el paso (BtlChange_RequestChara, SetReady,
                    // SetDone): como poco cuatro actualizaciones (t13/09)
                    let rompe = [t.flags & 0x80000 != 0 && nivel == t.paso_ropa && !self.ropa_rota[0],
                        t.flags & 0x2000 != 0 && nivel == t.pasos - 1 && !self.ropa_rota[1]];
                    if (rompe[0] || rompe[1]) && (self.seq_ropa < 4 || !self.ropa_lista) {
                        self.seq_ropa += 1;
                        return;
                    }
                    for (r, x) in self.ropa_rota.iter_mut().zip(rompe) {
                        *r |= x;
                    }
                    self.seq_ropa = 0;
                    if self.partner_pedido && nivel == espera && !self.partner_listo {
                        // el paso thr.unk18 espera a BtlChange_IsLoadedFor antes de pedir el siguiente
                    } else if nivel < t.pasos - 1 {
                        // BtlPartner_PlayAnim(0x19D + paso − unk18) al empezar cada paso posterior a unk18
                        if self.partner_pedido && nivel + 1 > espera {
                            self.partner_anim = Some((nivel + 1 - espera - 1) as usize);
                            self.partner_f = 0.0;
                        }
                        // BtlAnim_Request(+1, 0.0): sin fundido; la colocación del paso la hace `aplicar_raiz`
                        self.seq_t0 += self.f.min(self.largo) + 1.0; // stepFrame[paso] + 1
                        let a = self.anim + 1;
                        self.fundido(0.0);
                        self.anim(a, false);
                        self.cam.saltar(); // cada paso coloca a la pareja (BtlChar_Place: flag 0xCD)
                    } else {
                        // fase 3 (salir): flag 0xCD (la cámara no interpola) y, salvo thr.unk5C, en vuelo (held
                        // flag 0xE) donde la dejó la animación: la posición no vuelve a la del principio
                        self.enfriamiento = t.enfr * 60.0;
                        // con él (bit 0x4000000 de la técnica, btl_char_coll_b.c:222), al suelo de donde está: el Chocolate
                        // Beam de Super Buu acaba de pie en el centro (PS2: RESULTADO_CC_3, r3b B)
                        let al_suelo = t.flags & 0x400_0000 != 0;
                        self.vuelo = !al_suelo;
                        if al_suelo {
                            let s = crate::colision::suelo(self.pos[0], self.pos[2], self.pos[1] + 0.1).map_or(0.0, |s| s.0);
                            self.pos[1] = s;
                            self.cuerpo.suelo = s;
                            self.vy = 0.0;
                        }
                        self.cam.terminar_corte();
                        self.cam.saltar();
                        self.seq_anim = usize::MAX;
                        self.soltar_partner(); // BtlPartner_Release (fase 3)
                        self.poner(Accion::Neutral, if al_suelo { 0 } else { 0x26 }, true);
                        self.cae = t.flags & 0x4000 != 0; // BtlSuper_Finish: 0xD9
                    }
                }
            }
            Fase::Cierre => {
                self.vy_obj = Some((0.0, kmh(100.0)));
                // el corte 9 entre los tiempos +0x22C y +0x238 de la técnica
                if self.tick && t.corte_cierre[0] >= 0 && t.corte_cierre[1] >= 0 {
                    let n = (self.tec_t / 2.0) as i32;
                    if n == t.corte_cierre[0] {
                        self.cam.corte(p.cortes[9], 0.0, None);
                    } else if n == t.corte_cierre[1] {
                        self.cam.terminar_corte();
                    }
                }
                if self.termino() {
                    self.enfriamiento = t.enfr * 60.0;
                    self.cam.terminar_corte();
                    // a menos de 5 unidades del suelo, en él (held flag 0xF); si no, en vuelo (0xE)
                    self.vuelo = self.pos[1] - self.cuerpo.suelo >= 0.5;
                    if !self.vuelo {
                        self.pos[1] = self.cuerpo.suelo;
                    }
                    self.poner(Accion::Neutral, self.reposo(), true);
                    self.cae = t.flags & 0x4000 != 0; // BtlSuper_Finish: 0xD9
                }
            }
            Fase::Final => {
                if self.termino() {
                    self.enfriamiento = t.enfr * 60.0;
                    self.cam.terminar_corte(); // cambio de acción: ChrCam_EndCut
                    self.poner(Accion::Neutral, self.reposo(), true);
                    self.cae = t.flags & 0x4000 != 0; // BtlSuper_Finish: 0xD9
                }
            }
        }
        if !matches!(self.fase, Fase::RushIda | Fase::Secuencia | Fase::Cierre) {
            // BtlMove_Step modo 2 mientras apunta y modo 6 (mantener el rumbo) después: el rayo ya lanzado no persigue
            if self.fase == Fase::Choque || self.apunta_tecnica(&t, base) {
                self.rumbo = yaw_rival;
            }
            self.girar(self.rumbo);
        }
        self.apuntar_tecnica(&t, base);
    }

    /// `aim` de BtlAct_SuperBeamHandler y los demás rayos: en el inicio, la carga y el disparo hasta su evento 0x400 (las de dos
    /// fases, tipo 1, no en el disparo), o siempre con flagsA 0x800. Las embestidas fijan el rumbo al empezar.
    fn apunta_tecnica(&self, t: &Tec, base: usize) -> bool {
        let disparado = self.disparo.is_some_and(|(a, fr, _)| a == self.anim && self.f >= fr);
        t.dispara() && self.fase != Fase::Pose && (t.sigue || match self.anim.wrapping_sub(base) {
            0 | 1 => true,
            2 => t.tipo != 1 && !disparado,
            _ => false,
        })
    }

    /// El cuerpo apunta al rival en altura durante una técnica. Rayos: BtlAct_SetPitchMotion (btl_char_action.c:383)
    /// mezcla sobre la animación +0..+6 la de apuntar hacia arriba (+7) o hacia abajo (+0xE), con peso = cabeceo / 45
    /// grados; el cabeceo se calcula hasta el evento de disparo (siempre, con el bit 0x800 de flagsA) y luego se
    /// mantiene;
    /// con el bit 0x1000 de flagsB, no. Dash de los rushes (btl_act_f.c:1900): inclina el cuerpo con el cabeceo, tope
    /// 63
    /// grados. Sin las animaciones de apuntar en el personaje, `abrir_capa` no da nada y se queda como estaba.
    fn apuntar_tecnica(&mut self, t: &Tec, base: usize) {
        if !self.fijado {
            self.tec_apunta = 0.0;
            return;
        }
        if self.fase == Fase::Choque {
            // BtlAct_SetPitchMotion(.., recalc 1) con +0xA / +0x11 de la ranura o 0x16E / 0x170 de la 0x16C
            if t.flags & 0x1000 == 0 {
                let (arriba, abajo) = if self.anim == 0x16C { (0x16E, 0x170) } else { (base + 0xA, base + 0x11) };
                let y = self.apunte()[1].clamp(-1.0, 1.0);
                self.tec_apunta = (atan2(y, (1.0 - y * y).max(0.0).raiz()) / (PI / 4.0)).clamp(-1.0, 1.0);
                if abs(self.tec_apunta) > 1.0 / 45.0 {
                    self.capa = Some(if self.tec_apunta > 0.0 { arriba } else { abajo });
                    self.mix = abs(self.tec_apunta);
                }
            }
            return;
        }
        if t.dispara() {
            let k = self.anim.wrapping_sub(base);
            if k > 6 || t.flags & 0x1000 != 0 {
                return;
            }
            if self.apunta_tecnica(t, base) {
                let y = self.apunte()[1].clamp(-1.0, 1.0);
                self.tec_apunta = (atan2(y, (1.0 - y * y).max(0.0).raiz()) / (PI / 4.0)).clamp(-1.0, 1.0);
            }
            // por debajo de 1 grado no se mezcla: no se ve y la segunda pista cuesta unos 200 µs de pose
            if abs(self.tec_apunta) > 1.0 / 45.0 {
                self.capa = Some(self.anim + if self.tec_apunta > 0.0 { 7 } else { 0xE });
                self.mix = abs(self.tec_apunta);
            }
        } else if matches!(t.tipo, 4 | 5 | 6) {
            let peso = match self.anim.wrapping_sub(base) {
                2 => self.progreso(),
                3 => 1.0,
                6 => 1.0 - self.progreso(),
                _ => 0.0,
            };
            self.inclinacion = self.cabeceo.clamp(-grados(63.0), grados(63.0)) * peso;
        }
    }

    /// Inclinación del cuerpo en este paso (BtlMove_SetLeanX), radianes, positiva hacia arriba.
    pub fn inclinacion(&self) -> f32 {
        let peso = match (self.accion, self.anim) {
            // BtlAct_HomingDashHandler (btl_act_d.c:1528)
            (Accion::DashDragon, 0x18 | 0x2D) => self.progreso(),
            (Accion::DashDragon, 0x19) => 1.0,
            (Accion::DashDragon, 0x15 | 0x1A) => 1.0 - self.progreso(),
            // BtlAct_FlyingKickHandler (btl_act_a.c:1256)
            (Accion::PatadaDash, 0x6B | 0x6C) => 1.0,
            (Accion::PatadaDash, 0x6D) => 1.0 - self.progreso(),
            (Accion::Dash | Accion::Tecnica, _) => return self.inclinacion,
            _ => return 0.0,
        };
        self.cabeceo * peso
    }

    /// Petición de efecto 7 (BtlAct_ChargeHandler): solo en el bucle 0x35, incluida la actualización que llena la barra.
    pub fn pide_carga(&self) -> bool {
        self.accion == Accion::Carga && self.anim == 0x35 || self.estallido_mp
    }

    /// Petición de efecto 4 (BtlFx_UpdatePowerUpLook): el resplandor del movimiento rápido (efectos/resplandor.rs) y el modelo
    /// iluminado, con la clase de la acción (BtlCharApi_GetActionFxKind). No depende de Max Power. Los personajes con el
    /// flag 0x10 del parámetro +0x10 no lo tienen (sin las habilidades que se lo devuelven, que el port no lleva).
    pub fn resplandor(&self, p: &Params) -> Option<u8> {
        if p.flags & 0x10 != 0 && !p.objetos.da_aura() {
            return None;
        }
        match (self.accion, self.anim) {
            (Accion::SubidaRapida, 0x2F) => Some(3), // 0x17 (btl_act_d.c:1265)
            (Accion::BajadaRapida, 0x32) => Some(4), // 0x18 (btl_act_d.c:1340)
            // 0x19 / 0x1A (btl_act_d.c:1517, btl_act_e.c:216), 0x33 (btl_act_e.c:1095), 0x31 (btl_act_e.c:957)
            (Accion::DashDragon | Accion::DashCircular, 0x19) | (Accion::CarreraPrevia, 0xD) => Some(1),
            // 0x53..0x57 (btl_act_a.c:1031): las dos primeras animaciones de cada una
            (Accion::DashSmash, 0x5C..=0x69) => ((self.anim - 0x5C) % 3 != 2).then_some(1),
            (Accion::AtaqueTabla, 0x19) if self.id == 0x99 => Some(1), // btl_act_a.c:2366
            (Accion::Agarre, 0x99) if self.estampa => Some(4), // el lanzamiento en picado 0xBB (btl_act_h_b.c:191)
            (Accion::Relevo, 0x2F) => Some(3), // 0xF3, the one who leaves (btl_act_h_b.c:1279)
            (Accion::Relevo, 0x19) => Some(1), // 0xF8, the next one flying in (btl_act_h_b.c:1645)
            // la embestida de una técnica (BtlAct_SuperRushDashHandler, btl_act_f.c:1842)
            (Accion::Tecnica, a) if self.fase == Fase::RushIda => {
                let base = 0x105 + (self.tec_ranura.clamp(2, 4) - 2) * 0x22;
                (a == base + 2 || a == base + 3).then_some(1)
            }
            _ => None,
        }
    }

    /// Request 5: his glow goes at once. The rush attack that connected (btl_act_f.c:1974) and the one who has just been replaced (btl_act_h_b.c:1296).
    pub fn sin_resplandor(&self) -> bool {
        self.en_secuencia() || self.accion == Accion::Relevo && self.relevo.fase == FaseRelevo::Espera
    }

    /// Peticiones de efectos de este paso (BtlChar_SetFxBit de las acciones; efectos/combate_fx.rs).
    pub fn fx(&self, p: &Params) -> crate::combate_fx::Pide {
        use crate::combate_fx::{Pide, ATERRIZA, CHOCA, DESENFOCA, DESENFOCA_YA, DESLIZA, ESTELAS, PIES};
        let suelo = self.altura_sobre_suelo() < 0.1;
        let bits = match (self.accion, self.anim) {
            // The trails (0xB), the dust of a run (0x30) and the blur of the screen (9) are three requests, each with its own moves:
            // 0xF (btl_act_d.c:791): trails and, on the ground, dust; no blur
            (Accion::Dash, 0xC | 0xD) => ESTELAS | if suelo { DESLIZA } else { 0 },
            // 0x3E, and the ki blasts during the dash (btl_act_c.c:1101, 1537 and 1665): trails
            (Accion::DesvioPaso, _) if self.id == 0x3E => ESTELAS,
            (Accion::KiBlastDash | Accion::KiBlastDashCargado, _) => ESTELAS,
            // 0x31 (btl_act_e.c:959): dust and blur. The Z-Burst Dash (0x35) asks for none of the three
            (Accion::CarreraPrevia, 0xD) => DESENFOCA | if suelo { DESLIZA } else { 0 },
            // Setting off less than 20 units above the ground, the landing's ring of dust (request 0x35, btl_act_d.c:1477): only the dash that homes on
            // the opponent (0x19). BtlAct_DragonDashHandler (0x1A) and the circling dash do not ask for it
            (Accion::DashDragon, 0x19) if self.id == 0x19 => DESENFOCA | if self.altura_sobre_suelo() < 2.0 { CHOCA } else { 0 },
            // btl_act_e.c:1221, btl_act_a.c:524, 1032 and 1055, 2257 and 2365
            (Accion::DashPersecucion, _) => DESENFOCA,
            (Accion::RushRapido, 0x3C..=0x3F) => DESENFOCA,
            (Accion::RushRapido, 0x40) if self.golpe.is_some_and(|(a, fr)| a == 0x40 && self.f < fr) => DESENFOCA,
            (Accion::DashSmash, 0x5C..=0x69) if (self.anim - 0x5C) % 3 != 2 => DESENFOCA,
            (Accion::AtaqueTabla, 0x197) => DESENFOCA,
            (Accion::AtaqueTabla, 0x19) if self.id == 0x99 => DESENFOCA,
            (Accion::Relevo, 0x19) => DESENFOCA_YA, // btl_act_h_b.c:1646
            (Accion::Relevo, 0x2D) if self.relevo.fase == FaseRelevo::KoVuela => CHOCA,
            (Accion::PatadaDash, 0x6B..=0x6D) => ESTELAS,
            // BtlAct_PlayLandFx: los gigantes (byte +2 = 4) levantan el anillo de polvo; los demás, el de los pies
            (Accion::Salto, 0x22) | (Accion::Bajar, 0x2D) | (Accion::BajadaRapida, 0x33) if p.unk2 == 4 => CHOCA,
            (Accion::Salto, 0x22) | (Accion::Bajar, 0x2D) | (Accion::BajadaRapida, 0x33) => ATERRIZA,
            // pasos en el suelo a más de 200 km/h (btl_act_c.c:840 y 924)
            (Accion::Paso | Accion::PasoAdelante, _) if suelo && self.v > kmh(200.0) => PIES,
            _ => 0,
        };
        // Kaioken: la técnica con el bit 0x8000 de flagsB, o la habilidad 0x18 mientras gasta ki
        let tec = self.accion == Accion::Tecnica && p.tec[self.tec_ranura.clamp(2, 4) - 2].flags & 0x8000 != 0;
        Pide { bits, n: self.anim_n, kaioken: tec || self.drenaje > 0.0 }
    }

    /// Las peticiones 0x28..0x2A del remate 0x66 (BtlAct_RushFinishHandler, btl_act_a.c:1640, 1658 y fase 3), desde la última vez.
    pub fn tomar_remate(&mut self) -> u8 {
        use crate::remate::{ACABA, EMPIEZA, GOLPES};
        let ahora = match self.anim {
            _ if self.accion != Accion::Remate || self.id != 0x66 => 0,
            0x199 => 1,
            0x19A => 2,
            _ => 3,
        };
        let antes = core::mem::replace(&mut self.remate_antes, ahora);
        match (antes, ahora) {
            (0 | 1, 2) | (3, 2) => EMPIEZA,
            (0 | 1, 3) => EMPIEZA | GOLPES,
            (2, 3) => GOLPES,
            (2 | 3, 0 | 1) => ACABA,
            _ => 0,
        }
    }

    /// Las líneas de desvanecerse que pide esta batalla desde la última vez (BtlChar_SetFxBit 0xC / 0xD / 0xE): las de
    /// entrar en una acción se miran aquí y las demás las apunta cada acción.
    pub fn tomar_desv(&mut self, p: &Params) -> u8 {
        use crate::lineas_desv::{APARECE, DESAPARECE, RAFAGA};
        let mut r = core::mem::take(&mut self.pide_desv);
        if self.entradas != self.desv_entrada {
            self.desv_entrada = self.entradas;
            r |= match self.accion {
                // 0x20..0x24, 0x2B / 0x2C, 0x5A..0x5D y 0xFB, al empezar
                Accion::Desvanecer | Accion::Detras | Accion::DesvAtaque | Accion::AtaqueDesv
                    | Accion::ChoqueDesv => DESAPARECE,
                // BtlAct_RushDashHandler (el rápido) y BtlAct_VanishDashHandler
                Accion::DashPersecucion if p.flags & (1 << 20) != 0 => RAFAGA,
                Accion::DashZ => RAFAGA,
                // BtlAct_AttackHandler y los otros tres, con `level` de 1 a 3
                Accion::AtaqueTabla if p.ataques.t.get((self.id as usize).wrapping_sub(0x70))
                    .is_some_and(|t| matches!(t.previa, 1..=3)) => APARECE,
                _ => 0,
            };
        }
        r
    }

    /// El rush conectó (flag 0x72): secuencia del atacante, paga la otra mitad del ki.
    fn empezar_secuencia(&mut self, t: &Tec, base: usize) {
        // la otra mitad del ki solo si se viene de un rush (BtlAct_SuperRushSequenceHandler: BtlMember_SpendKi(coste /
        // 2)
        // con la acción anterior 0x11B..0x123); el rayo que agarra ya lo pagó entero al empezar
        if t.es_rush() {
            self.gastar_ki((t.ki as i32 / 2) as f32, true);
        }
        self.v = 0.0;
        self.vy = 0.0;
        self.fase = Fase::Secuencia;
        // partner (BtlChange_RequestObject al entrar si thr.unk20 >= 0): lo carga el bucle principal (`partner_pide`);
        // un unk18 negativo ya reproduce en el paso 0
        self.partner_pedido = t.partner.is_some();
        self.partner_listo = false;
        self.partner_f = 0.0;
        self.partner_anim = t.partner.filter(|p| (p.2 as i32) < 0).map(|p| (-(p.2 as i32) - 1) as usize);
        // cambio de acción a 0x12D..: ChrCam_EndCut; BtlAnim_Play(+0x17, 0.0): sin fundido
        self.cam.terminar_corte();
        self.fundido(0.0);
        self.cam.terminar_corte(); // cambio de acción a 0x12D..: ChrCam_EndCut
        self.seq_t0 = 0.0;
        self.anim(base + 0x17, false);
        // referencia de la colocación de la pareja: el paso 0 no se coloca (BtlAct_SuperRushSequenceHandler: solo
        // level != 0 o thr.unk50), así que empieza donde conectó el rush
        self.seq_base = self.pos;
        self.seq_alza = [0.0; 3];
        self.seq_yaw = self.yaw;
        self.seq_anim = usize::MAX;
        self.seq_unk50 = t.flags & 0x800 != 0;
        self.seq_tabla = t.adapta_con_tabla();
        // BtlSuper_SetupRushDamage: el total de BtlSuper_GetDamage (con `total`), redondeado a 10
        // (y la mitad más con el held flag 0xA0: ganó un choque de rayos con una técnica que agarra)
        let mut total = self.dano_tecnica(&t, self.tec_ranura, false, true);
        if core::mem::take(&mut self.choque.a0) {
            total += total / 2;
        }
        self.salir_lucha();
        self.evento = Some(Evento::Secuencia(self.tec_ranura as u8, total));
    }

    /// Movimiento de raíz de la secuencia de un rush (lo llama el bucle principal con la animación ya abierta, antes de
    /// dibujar): `raiz` = (id, traslación del nodo 0 en el fotograma actual, coordenadas del juego).
    ///
    /// En el juego las animaciones de la secuencia (+0x17.., p. ej. 0x13E..0x142 del Meteor Smash) tienen en la tabla
    /// de animaciones (común 2, palabra 3) el flag 0x40: ni BtlObjAnim_ZeroRootAxes ni BtlObjAnim_RebaseRoot. La
    /// traslación de la raíz pasa a la posición del luchador (BtlChar_PoseToObj / BtlChar_ObjToPose: posición =
    /// colocación + raíz girada), así que el personaje recorre la secuencia y acaba donde lo deja la última animación.
    /// Cada paso a partir del 1 coloca antes a la pareja (BtlChar_RequestPlaceRelative -> BtlChar_Place: punto del
    /// escenario + tabla place[] del personaje por escenario y paso, con salto de cámara, flag 0xCD). Esas tablas no se
    /// exportan todavía y el test no tiene escenarios: la colocación de todos los pasos es el punto donde conectó el
    /// rush con el rumbo de entonces (aproximación). El paso 0 no se coloca, como en el juego.
    pub fn aplicar_raiz(&mut self, raiz: Option<(usize, Option<[f32; 3]>)>, tabla: Option<[f32; 3]>) {
        if self.congelado {
            return; // (tampoco su cámara: BtlChar_UpdateCamera y BtlChar_PostScene)
        }
        self.colocar_secuencia(raiz);
        self.mover_raiz(raiz.map(|r| r.0), tabla);
        if self.cam_pendiente {
            self.actualizar_camara();
        }
    }

    /// Movimiento de raíz de las animaciones (BtlChar_UpdateMotion, btl_char_mgr.c): BtlChar_PoseToObj(chr, 1) deja el
    /// objeto en la posición menos la raíz del cuadro anterior girada, se muestrea la animación y BtlChar_ObjToPose lee
    /// la posición del nodo 0 (xf.rootPos, BtlObj + 0x970): la posición avanza R × (raíz ahora - raíz antes). El cuadro
    /// en que empieza una animación (flag 0x2B, BTL_ANIM_FLAG_NEW) PoseToObj no resta la raíz anterior: lo recorrido se
    /// queda y avanza R × raíz ahora (0 en las rebasadas). La raíz con las flags de la tabla (`anim::raiz_tabla`); el
    /// nodo 0 no se funde (BtlObjAnim_SamplePose). Como el dibujo quita la x / z de la raíz, el personaje se ve donde
    /// lo pone el juego. Aproximaciones: solo x / z (la altura de la raíz sigue en el dibujo, no en la posición), solo
    /// el rumbo (sin la inclinación de rot.x / rot.z), solo el jugador, y la separación con el rival es la del port.
    /// Lo que va a mover `mover_raiz` a este luchador (x, z), con su animación abierta: el otro se separa de él antes de que se aplique.
    pub fn raiz_pendiente(&self, id: usize, tabla: Option<[f32; 3]>) -> [f32; 2] {
        let Some(r) = tabla.filter(|_| id == self.anim && self.accion != Accion::Reaccion && !self.en_secuencia() && !self.congelado)
            else { return [0.0; 2] };
        let a = self.raiz_prev.filter(|p| p.0 == self.anim_n).map(|p| p.1).unwrap_or([0.0; 3]);
        let (x, z) = ((r[0] - a[0]) * 0.1, -(r[2] - a[2]) * 0.1);
        let y = self.yaw + if self.tick { self.giro_resto.unwrap_or(0.0) } else { 0.0 };
        let (s, c) = (sin(y), cos(y));
        [x * c + z * s, -x * s + z * c]
    }

    fn mover_raiz(&mut self, id: Option<usize>, tabla: Option<[f32; 3]>) {
        if self.accion == Accion::Reaccion {
            self.raiz_prev = None; // la raíz de la reacción la aplica rival::Rival::mover_raiz
            return;
        }
        if self.en_secuencia() {
            self.raiz_prev = None; // la secuencia coloca con la raíz entera (`colocar_secuencia`)
            return;
        }
        let Some(r) = tabla else {
            self.raiz_prev = None;
            return;
        };
        if id != Some(self.anim) {
            return; // la animación aún no está abierta
        }
        let d = match self.raiz_prev {
            Some((n, a)) if n == self.anim_n => [r[0] - a[0], r[1] - a[1], r[2] - a[2]],
            _ => r,
        };
        self.raiz_prev = Some((self.anim_n, r));
        // (x, -y, -z) × 0.1 girado por el rumbo (como `colocar_secuencia`)
        let (x, z) = (d[0] * 0.1, -d[2] * 0.1);
        if x == 0.0 && z == 0.0 {
            return;
        }
        let y = self.yaw + if self.tick { self.giro_resto.unwrap_or(0.0) } else { 0.0 };
        let (s, c) = (sin(y), cos(y));
        self.pos[0] += x * c + z * s;
        self.pos[2] += -x * s + z * c;
        self.libre[0] += x * c + z * s;
        self.libre[2] += -x * s + z * c;
        // los mismos límites que el final de `paso`: separación con el rival (`separar` la repite con él ya movido) y
        // radio del escenario
        let dx = self.pos[0] - self.opp[0];
        let dz = self.pos[2] - self.opp[2];
        let dd = (dx * dx + dz * dz).raiz();
        if self.separa && dd < self.radio_par && dd > 1e-3 && abs(self.pos[1] - self.opp[1]) < 1.8 {
            let q = [self.opp[0] + dx / dd * self.radio_par, self.opp[2] + dz / dd * self.radio_par];
            self.hecho = [self.hecho[0] + q[0] - self.pos[0], self.hecho[1] + q[1] - self.pos[2]];
            self.pos[0] = q[0];
            self.pos[2] = q[1];
        }
        let rr = (self.pos[0] * self.pos[0] + self.pos[2] * self.pos[2]).raiz();
        let lim = self.radio_lim();
        if rr > lim {
            self.pos[0] *= lim / rr;
            self.pos[2] *= lim / rr;
        }
    }

    fn colocar_secuencia(&mut self, raiz: Option<(usize, Option<[f32; 3]>)>) {
        if !(self.accion == Accion::Tecnica && self.fase == Fase::Secuencia) {
            self.seq_anim = usize::MAX;
            return;
        }
        let Some((id, r)) = raiz else { return };
        if id != self.anim {
            return; // la animación aún no está abierta
        }
        if id != self.seq_anim {
            // BtlAct_SuperRushSequenceHandler: al empezar cada paso (BtlAnim_IsNew) con level != 0 o thr.unk50,
            // BtlChar_RequestPlaceRelative -> BtlChar_PlaceRelative: punto del escenario + place[] del atacante
            // (`lugar::colocacion`, precalculado en `lugar_paso`); sin datos, la colocación sigue donde conectó
            let r_ = self.tec_ranura.clamp(2, 4);
            let nivel = id.wrapping_sub(0x105 + (r_ - 2) * 0x22 + 0x17);
            if nivel < 5 && (nivel != 0 || self.seq_unk50) {
                if let Some((p, y)) = self.lugar_paso[r_ - 2][nivel] {
                    self.seq_base = p;
                    self.seq_alza = [0.0; 3];
                    self.seq_yaw = y;
                    // BtlChar_Place: rot.y del atacante = el de la colocación (el modelo se dibuja con `yaw`); el
                    // rumbo de desplazamiento lo sigue para no girar de vuelta al acabar
                    self.yaw = y;
                    self.rumbo = y;
                }
            }
            if self.seq_anim != usize::MAX || (nivel == 0 && self.seq_unk50) {
                self.cam.saltar(); // BtlChar_Place: flag 0xCD al colocar el paso
            }
            self.seq_anim = id;
        }
        let r = r.unwrap_or([0.0; 3]);
        // (x, -y, -z) × 0.1 girado por el rumbo de referencia (como nodo_mundo)
        let (x, y, z) = (r[0] * 0.1, -r[1] * 0.1, -r[2] * 0.1);
        let (s, c) = (sin(self.seq_yaw), cos(self.seq_yaw));
        // sin el límite de radio del escenario: la colocación y la raíz mandan (BtlChar_ObjToPose); al acabar, el
        // primer paso normal aplica el límite de siempre. El rival no se mueve aquí: BtlChar_RequestPlaceRelative
        // coloca a cada uno desde la misma colocación y la víctima sigue su propia raíz (`rival::Rival::mover_raiz`
        // con `victima()`)
        let b: [f32; 3] = core::array::from_fn(|k| self.seq_base[k] + self.seq_alza[k]);
        self.pos = [b[0] + x * c + z * s, (b[1] + y).max(self.cuerpo.suelo), b[2] - x * s + z * c];
    }

    /// Avance de la posición: por la velocidad escalar sobre la dirección (la mitad por cuadro; con `dy` la dirección
    /// lleva parte vertical) y la vertical propia: la que pida la acción (BtlMove_MoveVertical) o, si no, en vuelo
    /// se frena a 0 (BtlMove_BrakeVertical, 100 km/h por actualización) y fuera del vuelo cae (BtlMove_Fall: +50 km/h
    /// por actualización hasta 3000 km/h).
    fn integrar(&mut self) {
        // BtlMove_ApplyImpulse (btl_char_move.c:1558), la mitad en cada paso
        let i = self.impulso;
        if i != [0.0; 2] {
            self.pos[0] += i[0] * 0.5;
            self.pos[2] += i[1] * 0.5;
            if !self.tick {
                let l = (i[0] * i[0] + i[1] * i[1]).raiz();
                let k = if l < kmh(2000.0) / 30.0 { 0.0 } else { (l - kmh(2000.0) / 30.0) / l };
                self.impulso = [i[0] * k, i[1] * k];
            }
        }
        let h = (1.0 - self.dy * self.dy).max(0.0).raiz();
        self.pos[0] += self.mdir[0] * self.v * h * 0.5;
        self.pos[2] += self.mdir[1] * self.v * h * 0.5;
        self.pos[1] += self.dy * self.v * 0.5;
        if self.tick {
            if let Some((obj, acel)) = self.vy_obj {
                self.vy = acercar(self.vy, obj, acel);
            } else if self.vuelo {
                self.vy = acercar(self.vy, 0.0, kmh(100.0));
            } else if self.pos[1] > self.cuerpo.suelo || self.vy > 0.0 || crate::colision::activa() {
                // (BtlMove_ApplyGravity, también en el suelo: ver `colision::Cuerpo::paso`)
                self.vy = (self.vy - kmh(50.0)).max(-kmh(3000.0));
            }
        }
        self.pos[1] += self.vy * 0.5;
        // con colisiones lo pone en el suelo la sonda de donde ha llegado (`colisionar`): con el de donde estaba, el que
        // cae cuesta abajo no llegaba a levantar nunca el flag 0xF
        if self.pos[1] <= self.cuerpo.suelo && !crate::colision::activa() {
            self.pos[1] = self.cuerpo.suelo;
            if self.vy < 0.0 {
                self.vy = 0.0;
            }
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// BtlMember_SpendKi (0x1CEC40): en Max Power solo pagan los gastos forzados (las técnicas y las habilidades que cuestan ki), que además vacían
    /// la barra; los demás ni tocan el ki ni la barra. Fuera de Max Power pagan todos.
    #[test]
    fn en_max_power_solo_gastan_las_tecnicas() {
        let mut p = Params::por_defecto();
        for t in p.kb_tipos.iter_mut() {
            t.ki = 5000.0;
        }
        let gastos: [(&str, fn(&mut Batalla, &Params)); 5] = [
            ("esquiva pagada", |b, _| b.esquivar(Esquiva::Pagada)),
            ("Sonic Sway", |b, _| b.golpe_esquivado(Esquiva::Vaiven, 0)),
            ("ki blast en el dash", |b, p| b.lanzar_kb_dash(p, false)),
            ("ki blast en el salto", |b, p| b.lanzar_kb_salto(p, false)),
            ("ki blast cargado", |b, p| {
                b.accion = Accion::KiBlastDashCargado;
                b.anim = 0x85;
                b.cadena_cargado(&Entrada::default(), p, 0x84);
            }),
        ];
        for (nombre, gasta) in gastos {
            for mp in [true, false] {
                let mut b = Batalla::nuevo();
                (b.ki, b.max_power, b.potenciado) = (KI_MAX, 20000, mp);
                gasta(&mut b, &p);
                assert_eq!((b.ki == KI_MAX, b.max_power == 20000), (mp, mp), "{nombre}, Max Power {mp}");
            }
        }
        // la segunda mitad de un rush es de las forzadas (0x1F8D10)
        let mut b = Batalla::nuevo();
        (b.ki, b.max_power, b.potenciado) = (KI_MAX, 20000, true);
        assert!(!b.gastar_ki(30000.0, true));
        assert_eq!((b.ki, b.max_power), (KI_MAX - 30000.0, 0));
    }

    /// 3.txt punto 1: al volver al rango cercano con el rumbo del modo lejano (otra dirección), andar cerca (0xE,
    /// BtlMove_Step modo 2) deja el rumbo hacia el rival, y el neutral (modo 6, mantener) sigue mirándolo.
    #[test]
    fn andar_cerca_deja_el_rumbo_hacia_el_rival() {
        let p = Params::por_defecto();
        let mut b = Batalla::nuevo();
        b.pos = [0.0, 0.0, 1.5];
        b.opp = [0.0, 0.0, -1.5];
        b.rumbo = 0.0; // el del modo lejano: de espaldas al rival
        b.yaw = 0.0;
        let lado = Entrada { sx: 1.0, ..Entrada::default() };
        for _ in 0..40 {
            b.paso(&lado, &p);
        }
        assert_eq!(b.accion, Accion::AndarCerca);
        for _ in 0..60 {
            b.paso(&Entrada::default(), &p);
        }
        assert_eq!(b.accion, Accion::Neutral);
        let hacia = atan2(b.opp[0] - b.pos[0], b.opp[2] - b.pos[2]);
        assert!(abs(ang(b.yaw - hacia)) < grados(10.0), "yaw {} hacia {}", b.yaw, hacia);
    }

    /// En una reacción en el suelo, la gravedad baja al luchador un paso sí y otro no hasta que lo para el suelo: la cámara no lo ve.
    #[test]
    fn la_camara_no_tiembla_en_una_reaccion_en_el_suelo() {
        let mut b = Batalla::nuevo();
        b.opp = [0.0, 0.0, -3.0];
        b.fijado = true;
        b.empezar_reaccion();
        let mut y = Vec::new();
        for k in 0..240 {
            b.tick = !b.tick;
            b.colocar_reaccion([0.0, if k % 2 == 0 { 0.0 } else { -0.023 }, 0.0], 0.0, 0xCB, 1.0, false, k == 0);
            b.pos[1] = 0.0; // el suelo (`cpu::Cpu::colisionar_jugador`)
            b.camara_tras_escenario();
            y.push(b.cam.ojo[1]);
        }
        let salto = y[200..].windows(2).map(|w| abs(w[1] - w[0])).fold(0.0, f32::max);
        assert!(salto < 1e-4, "la cámara sube y baja {salto} m en cada paso");
    }

    /// Lo mismo quieto en el suelo, sin reacción: la gravedad del paso no llega a la cámara.
    #[test]
    fn la_camara_no_tiembla_quieto_en_el_suelo() {
        let mut b = Batalla::nuevo();
        let p = Params::por_defecto();
        b.opp = [0.0, 0.0, -3.0];
        b.fijado = true;
        let mut y = Vec::new();
        for _ in 0..240 {
            b.paso(&Entrada::default(), &p);
            b.pos[1] = 0.0; // el suelo (`colisionar`)
            b.camara_tras_escenario();
            y.push(b.cam.ojo[1]);
        }
        let salto = y[200..].windows(2).map(|w| abs(w[1] - w[0])).fold(0.0, f32::max);
        assert!(salto < 1e-4, "la cámara sube y baja {salto} m en cada paso");
    }

    /// La habilidad 0x38: librado del primer golpe de una técnica, la ventana +0x106C sigue abierta hasta que el otro la acaba. La 0x22 solo da
    /// su barra de Blast la primera vez.
    #[test]
    fn librarse_de_toda_la_tecnica() {
        let p = Params::por_defecto();
        for (objetos, abierta) in [("22", false), ("22,38", true)] {
            let mut b = Batalla::nuevo();
            let pasa = |b: &mut Batalla| (0..2).for_each(|_| b.solo_defensa(&Entrada::default(), &p));
            b.stats.objetos = Objetos::leer(objetos).unwrap();
            (b.blast, b.blast_max, b.rival_tecnica) = (0, 500000, true);
            pasa(&mut b);
            assert!(b.defensa.t106c <= 0, "sin librarse antes no hay ventana");
            b.librarse(true, false, 3);
            for _ in 0..90 {
                pasa(&mut b);
                assert_eq!(b.defensa.t106c > 0, abierta);
            }
            b.forzado = None;
            b.librarse(true, false, 3);
            assert_eq!(b.blast, 100000);
            b.rival_tecnica = false;
            pasa(&mut b);
            assert!(b.defensa.t106c <= 0);
        }
        // de una habilidad no cuenta
        let mut b = Batalla::nuevo();
        b.stats.objetos = Objetos::leer("38").unwrap();
        b.rival_tecnica = true;
        b.librarse(true, false, 1);
        (0..2).for_each(|_| b.solo_defensa(&Entrada::default(), &p));
        assert!(b.defensa.t106c <= 0);
    }

    /// La 0x2D5 hace el daño que diga la maldad del rival; las demás no la miran.
    #[test]
    fn la_tecnica_que_mira_la_maldad() {
        let mut b = Batalla::nuevo();
        let mut t = Params::por_defecto().tec[2];
        (t.dano, t.golpes, t.flags) = (20000, 1, 0);
        b.rival_maldad = 0.5;
        let entero = b.dano_tecnica(&t, 4, false, true);
        t.id = MALDAD;
        assert_eq!(b.dano_tecnica(&t, 4, false, true), entero / 2);
        b.rival_maldad = 0.0;
        assert_eq!(b.dano_tecnica(&t, 4, false, true), 0);
    }

    /// Siguiendo a un luchador a velocidad constante, la cámara avanza lo mismo en los dos pasos de cada actualización.
    #[test]
    fn la_camara_sigue_sin_tirones() {
        let mut b = Batalla::nuevo();
        b.fijado = true;
        b.empezar_reaccion();
        let mut x = Vec::new();
        for k in 0..160 {
            b.tick = !b.tick;
            let p = k as f32 * 0.3 - 24.0;
            b.opp = [p, 0.0, -20.0];
            b.colocar_reaccion([p, 0.0, 0.0], 0.0, 0xCB, 1.0, false, k == 0);
            b.camara_tras_escenario();
            x.push(b.cam.ojo[0]);
        }
        let v: Vec<f32> = x[100..].windows(2).map(|w| w[1] - w[0]).collect();
        let (a, z) = v.iter().fold((f32::MAX, f32::MIN), |(a, z), &q| (a.min(q), z.max(q)));
        assert!(z - a < 0.02, "avanza entre {a} y {z} por paso, y el luchador 0.3");
    }

    /// Cara por la acción propia: boca de dolor con poca vida, ojos cerrados en la postura de la habilidad 1.
    #[test]
    fn cara_por_accion() {
        let mut p = Params::por_defecto();
        let mut b = Batalla::nuevo();
        for a in [Accion::Neutral, Accion::Andar, Accion::Dash, Accion::Salto, Accion::Paso] {
            b.accion = a;
            assert!(b.flag_dolor(true) && !b.flag_dolor(false) && !b.flag_ojos(true, &p));
        }
        b.accion = Accion::Guardia;
        assert!(!b.flag_dolor(true));
        b.accion = Accion::ChoqueGolpes;
        b.anim = 0x176;
        assert!(b.flag_dolor(false) && b.flag_13b(&p));
        b.accion = Accion::Habilidad;
        assert!(!b.flag_ojos(false, &p));
        p.hab[b.hab_ranura].id = 1;
        p.hab[b.hab_ranura].secuencia = 0;
        assert!(b.flag_ojos(false, &p));
    }

    /// BtlAct_VanishStepHandler pide BtlMove_RequestOrbit(5, 10): el paso de lado rodea al rival (medido en PCSX2,
    /// t4/05:
    /// el paso a la izquierda da ~137° de vuelta y queda a su espalda) en vez de alejarse en línea recta.
    #[test]
    fn paso_desvanecido_rodea_al_rival() {
        let p = Params::por_defecto();
        let mut b = Batalla::nuevo();
        b.pos = [0.0, 0.0, 0.0];
        b.opp = [0.0, 0.0, 1.13];
        b.fijado = true;
        let fw = [0.0, 1.0];
        let rt = [-fw[1], fw[0]];
        b.entrar(Pedido::Desvanecer(1), &p, fw, rt, 0.0, false);
        for _ in 0..30 {
            b.paso(&Entrada::default(), &p);
        }
        let d = ((b.opp[0] - b.pos[0]).powi(2) + (b.opp[2] - b.pos[2]).powi(2)).sqrt();
        assert!(d < 1.6, "se alejó en línea recta: {:?} a {}", b.pos, d);
    }

    /// BtlChar_RequestPlaceRelative coloca a cada uno desde la misma colocación: la raíz del atacante no arrastra al
    /// rival (la víctima se coloca con la suya, `rival::Rival::mover_raiz`).
    #[test]
    fn secuencia_no_mueve_opp() {
        let mut b = Batalla::nuevo();
        b.pos = [0.0, 0.0, 1.5];
        b.opp = [0.0, 0.0, -1.5];
        b.yaw = 0.0;
        b.probar_secuencia(3);
        let a = b.anim;
        for k in 0..10 {
            b.aplicar_raiz(Some((a, Some([k as f32 * 20.0, 0.0, -50.0]))), None);
        }
        assert_eq!(b.opp, [0.0, 0.0, -1.5]);
        assert!((b.pos[0] - 18.0).abs() < 1e-3, "{:?}", b.pos);
    }

    /// Sin tablas de colocación (`lugar_paso` vacío), todos los pasos siguen en el punto donde conectó (etapa 1).
    #[test]
    fn sin_tabla_sigue_la_etapa_1() {
        let mut b = Batalla::nuevo();
        b.pos = [3.0, 0.0, 4.0];
        b.yaw = 0.5;
        b.probar_secuencia(3);
        let a = b.anim;
        b.aplicar_raiz(Some((a, Some([0.0; 3]))), None);
        b.anim(a + 1, false);
        b.aplicar_raiz(Some((a + 1, Some([0.0; 3]))), None);
        assert_eq!(b.seq_base, [3.0, 0.0, 4.0]);
        assert_eq!(b.seq_yaw, 0.5);
    }

    /// Con la tabla, el paso 0 sin `thr.unk50` (flag 0x800 de la técnica) no se coloca y el paso 1 sí
    /// (BtlAct_SuperRushSequenceHandler: `level != 0 || thr.unk50`).
    #[test]
    fn paso_0_sin_unk50_no_coloca() {
        let mut b = Batalla::nuevo();
        b.pos = [3.0, 0.0, 4.0];
        b.yaw = 0.5;
        b.lugar_paso[1] = [Some(([10.0, 16.0, -2.0], 1.0)); 5];
        b.probar_secuencia(3);
        let a = b.anim;
        b.aplicar_raiz(Some((a, Some([0.0; 3]))), None);
        assert_eq!(b.seq_base, [3.0, 0.0, 4.0]);
        b.anim(a + 1, false);
        b.aplicar_raiz(Some((a + 1, Some([0.0; 3]))), None);
        assert_eq!((b.seq_base, b.seq_yaw), ([10.0, 16.0, -2.0], 1.0));
        assert_eq!(b.pos, [10.0, 16.0, -2.0]);
    }

    /// BtlChar_PlaceRelative pone rot.y del atacante: el modelo (dibujado con `yaw`) y su rumbo de desplazamiento miran
    /// como la colocación, no como al conectar.
    #[test]
    fn colocar_gira_al_atacante() {
        let mut b = Batalla::nuevo();
        b.yaw = 0.5;
        b.lugar_paso[1] = [Some(([10.0, 0.0, -2.0], 1.0)); 5];
        b.probar_secuencia(3);
        let a = b.anim;
        b.aplicar_raiz(Some((a, Some([0.0; 3]))), None);
        b.anim(a + 1, false);
        b.aplicar_raiz(Some((a + 1, Some([0.0; 3]))), None);
        assert_eq!((b.yaw, b.rumbo), (1.0, 1.0));
    }

    /// Las dos técnicas que fuerza un guion (BtlFacade_ForceActions) empiezan en la misma actualización, aunque uno venga de lanzar otra. Con el
    /// mando de cada uno, el que empezaba un paso antes dejaba al otro quieto de pie hasta que le daba.
    #[test]
    fn dos_tecnicas_forzadas_empiezan_a_la_vez() {
        let mut p = Params::por_defecto();
        (p.tec[2].ki, p.tec[2].dano) = (1000.0, 100);
        let mut b = [Batalla::nuevo(), Batalla::nuevo()];
        b[1].enfriamiento = 200.0;
        for x in b.iter_mut() {
            (x.ki, x.max_power, x.potenciado, x.pelea) = (KI_MAX, 30000, true, true);
            x.forzar_tecnica(4);
        }
        for _ in 0..2 {
            b.iter_mut().for_each(|x| x.paso(&Entrada::default(), &p));
            assert_eq!(b[0].en_tecnica(), b[1].en_tecnica());
        }
        assert!(b[0].en_tecnica() && b[0].nivel_parada(&p) == 2);
    }

    /// thr.unk54 (bit 0x10000 de la técnica): la víctima adapta sus animaciones con la tabla de referencia
    /// (`retarget::origen_y_escala`); el Meteor Smash de Goku SSJ (flags 0x410000) la usa.
    #[test]
    fn victima_con_la_tabla_de_referencia_con_el_bit_10000() {
        let t = Tec { flags: 0x410000, ..Tec::default() };
        assert!(t.adapta_con_tabla());
        assert!(!Tec { flags: 0x400000, ..Tec::default() }.adapta_con_tabla());
        let mut b = Batalla::nuevo();
        b.probar_secuencia(3);
        assert!(!b.victima().unwrap().tabla);
        b.seq_tabla = true;
        assert!(b.victima().unwrap().tabla);
    }

    /// BtlAct_SuperBeamHandler y los demás rayos: el cuerpo sigue al rival (BtlMove_Step modo 2) en el inicio, la carga y el disparo
    /// hasta su evento 0x400, y después mantiene el rumbo (modo 6). Las de dos fases dejan de seguirlo al empezar el disparo, y las
    /// embestidas no lo siguen mientras se preparan.
    #[test]
    fn el_rayo_lanzado_no_sigue_al_rival() {
        // (tipo, flagsA 0x800, fase, animación, fotograma) -> cuánto gira de los 90 grados a los que está el rival
        let gira = |tipo: i8, sigue: bool, fase: Fase, k: usize, f: f32| {
            let mut p = Params::por_defecto();
            (p.tec[0].tipo, p.tec[0].sigue, p.tec[0].tiempo, p.tec[0].carga_limite) = (tipo, sigue, 100.0, 100.0);
            let mut b = Batalla::nuevo();
            (b.accion, b.fase, b.tec_ranura, b.fijado) = (Accion::Tecnica, fase, 2, true);
            (b.pos, b.opp, b.yaw, b.rumbo) = ([0.0; 3], [5.0, 0.0, 0.0], 0.0, 0.0);
            b.anim(0x105 + k, false);
            (b.f, b.largo, b.tec_disparado) = (f, 1000.0, true);
            b.disparo = Some((0x107, 10.0, 0));
            for i in 0..20 {
                b.tick = i % 2 == 0;
                b.ejecutar_tecnica(&Entrada { blast: true, ..Entrada::default() }, &p, 5.0, [1.0, 0.0], PI / 2.0);
            }
            b.yaw * 180.0 / PI
        };
        for tipo in [0, 1, 2, 3, 7, 9] {
            assert!(gira(tipo, false, Fase::Inicio, 0, 5.0) > 80.0, "inicio, tipo {tipo}");
            assert!(gira(tipo, false, Fase::Carga, 1, 5.0) > 80.0, "carga, tipo {tipo}");
            assert_eq!(gira(tipo, false, Fase::Disparo, 2, 5.0) > 80.0, tipo != 1, "antes del evento, tipo {tipo}");
            assert_eq!(gira(tipo, false, Fase::Disparo, 2, 11.0), 0.0, "después del evento, tipo {tipo}");
            assert_eq!(gira(tipo, false, Fase::Rayo, 3, 5.0), 0.0, "rayo, tipo {tipo}");
            assert_eq!(gira(tipo, false, Fase::Final, 6, 5.0), 0.0, "final, tipo {tipo}");
            assert!(gira(tipo, true, Fase::Rayo, 3, 5.0) > 80.0, "flagsA 0x800, tipo {tipo}");
        }
        for (fase, k) in [(Fase::Inicio, 0), (Fase::RushPrep, 1), (Fase::Final, 6)] {
            assert_eq!(gira(4, false, fase, k, 5.0), 0.0, "embestida +{k}");
        }
    }

    /// La ropa rota se pide mientras no se ha roto, y la secuencia y la 0x104 esperan a que el modelo esté leído.
    #[test]
    fn la_ropa_se_rompe_cuando_su_modelo_esta_leido() {
        let mut p = Params::por_defecto();
        (p.tec[2].flags, p.tec[2].tipo, p.tec[2].pasos, p.tec[2].paso_ropa) = (0x80000, 6, 1, 0);
        let mut b = Batalla::nuevo();
        b.probar_secuencia(4);
        assert_eq!(b.pide_ropa(&p), [true, false]);
        (b.largo, b.f, b.f_ant, b.ropa_lista) = (10.0, 10.0, 10.0, false);
        let mut pasa = |b: &mut Batalla| for i in 0..40 {
            b.tick = i % 2 == 0;
            b.ejecutar_tecnica(&Entrada::default(), &p, 5.0, [1.0, 0.0], 0.0);
        };
        pasa(&mut b);
        assert!(!b.ropa_rota[0] && b.en_secuencia(), "sin leer, espera");
        b.ropa_lista = true;
        pasa(&mut b);
        assert!(b.ropa_rota[0] && b.pide_ropa(&p) == [false; 2]);
        // la que se queda con 1 de vida, la suya mientras carga
        (p.tec[2].flags, p.tec[2].tipo) = (0x2000, 0);
        let mut b = Batalla::nuevo();
        (b.accion, b.fase, b.tec_ranura) = (Accion::Tecnica, Fase::Carga, 4);
        assert_eq!(b.pide_ropa(&p), [false, true]);
        b.fase = Fase::Rayo;
        assert_eq!(b.pide_ropa(&p), [false; 2]);
    }

    /// Una Ultimate que remata (flag 0x80000 sin agarrar) manda a la 0x104; con la 0x172 acabada, la ropa rota y a caer.
    #[test]
    fn el_rematado_acaba_con_la_ropa_rota() {
        let mut p = Params::por_defecto();
        (p.tec[2].flags, p.tec[2].tipo) = (0x80000, 0);
        assert!(p.tec[2].remata());
        p.tec[2].react = 0x22;
        assert!(!p.tec[2].remata(), "la que agarra lleva su secuencia");
        let mut b = Batalla::nuevo();
        b.opp = [0.0, 0.0, -20.0];
        b.ropa_lista = false;
        b.rematar();
        for _ in 0..200 {
            b.paso(&Entrada::default(), &p);
        }
        assert_eq!((b.accion, b.ropa_rota[1]), (Accion::ChoquePierde, false));
        assert_eq!(b.pide_ropa(&p), [false, true]);
        b.ropa_lista = true;
        for _ in 0..8 {
            b.paso(&Entrada::default(), &p);
        }
        assert!(b.ropa_rota[1] && b.choque.volar);
    }

    /// Con `thr.unk50` también se coloca el paso 0.
    #[test]
    fn paso_0_con_unk50_coloca() {
        let mut b = Batalla::nuevo();
        b.lugar_paso[1] = [Some(([10.0, 0.0, -2.0], 1.0)); 5];
        b.probar_secuencia(3);
        b.seq_unk50 = true;
        let a = b.anim;
        b.aplicar_raiz(Some((a, Some([0.0; 3]))), None);
        assert_eq!((b.seq_base, b.seq_yaw), ([10.0, 0.0, -2.0], 1.0));
    }

    /// Durante la secuencia el atacante tampoco tiene el límite de radio del escenario.
    #[test]
    fn secuencia_sin_limite_de_radio() {
        let mut b = Batalla::nuevo();
        b.pos = [0.0, 0.0, 0.0];
        b.yaw = 0.0;
        b.probar_secuencia(3);
        let a = b.anim;
        b.aplicar_raiz(Some((a, Some([0.0, 0.0, -1.0e5]))), None);
        assert!((b.pos[2] - 1.0e4).abs() < 1.0, "{:?}", b.pos);
    }

    /// Errores actuales/2.png punto 1: las técnicas (bit 0x10 de sus manejadores) oscurecen el escenario; la secuencia
    /// de un rush solo en las animaciones con el atributo 0x200.
    #[test]
    fn la_tecnica_oscurece_el_escenario() {
        let mut b = Batalla::nuevo();
        assert!(!b.oscurece_escena());
        b.accion = Accion::Tecnica;
        b.fase = Fase::Carga;
        b.tec_ranura = 2;
        assert!(b.oscurece_escena());
        b.fase = Fase::Secuencia;
        b.anim = 0;
        assert!(!b.oscurece_escena());
    }

    /// Un rayo de técnica con efecto (ranura 2) disparado desde [0, 1, 0] hacia -Z, con `max` golpes de más y un golpe
    /// cada `intervalo` actualizaciones (datos de la ranura 2 de c0: 5 y 3). Avanza la cabeza del registro del efecto
    /// 0.5 por actualización salvo cuando la pasada de golpes la deja en el punto de contacto (EftBlast_PostUpdate).
    /// Devuelve los golpes (veces, fuerte) por actualización.
    fn rayo_contra_rival(b: &mut Batalla, cab: &mut [f32; 3], pasos: usize) -> Vec<Option<(u8, bool)>> {
        let mut out = Vec::new();
        for _ in 0..pasos {
            match b.efe.resultado.take() {
                Some((true, q)) => *cab = q,
                _ => cab[2] -= 0.5,
            }
            b.efe.rayo = Some((*cab, [0.0, 1.0, 0.0], 0.2));
            b.tick = true;
            b.evento = None;
            b.probar_mover_disparos();
            out.push(match b.evento.take() {
                Some(Evento::ImpactoTec(_, _, _, _, veces, fuerte)) => Some((veces, fuerte)),
                _ => None,
            });
        }
        out
    }

    /// Errores actuales/2.png punto 3: el rayo no pega todo el daño de golpe. EftDet_HitFighterMulti: mientras toca al
    /// rival, un golpe al tocar y luego uno cada `intervalo` actualizaciones en contacto, hasta maxHits + 1; solo el
    /// último lleva el flag 0x10 (EftHit_MarkLastHit: reacción alt y empuje). Después solo hace contacto.
    #[test]
    fn el_rayo_pega_por_golpes_mientras_toca() {
        let mut b = Batalla::nuevo();
        b.opp = [0.0, 0.0, -3.0];
        b.probar_rayo_tec([0.0, 1.0, 0.0], 5, 3);
        let mut cab = [0.0, 1.0, 0.0];
        let g = rayo_contra_rival(&mut b, &mut cab, 40);
        let golpes: Vec<(usize, bool)> = g.iter().enumerate().filter_map(|(i, x)| x.map(|(v, f)| {
            assert_eq!(v, 1);
            (i, f)
        })).collect();
        assert_eq!(golpes.len(), 6, "{:?}", golpes);
        for w in golpes.windows(2) {
            assert_eq!(w[1].0 - w[0].0, 3, "{:?}", golpes);
        }
        assert!(golpes[..5].iter().all(|x| !x.1));
        assert!(golpes[5].1);
        // la cabeza se quedó en el rival
        assert!(cab[2] > -3.0 && cab[2] < -2.0, "{:?}", cab);
    }

    /// Errores actuales/2.png punto 3: si el rival deja de recibir el impacto, el rayo vuelve a calcular hasta dónde
    /// llega (EftBlast_PostUpdate: sin el bit 1 la flag 0x20 se borra y la cabeza avanza otra vez) y puede volver a
    /// golpearlo con los golpes que le quedan.
    #[test]
    fn el_rayo_sigue_avanzando_si_el_rival_sale() {
        let mut b = Batalla::nuevo();
        b.opp = [0.0, 0.0, -3.0];
        b.probar_rayo_tec([0.0, 1.0, 0.0], 5, 3);
        let mut cab = [0.0, 1.0, 0.0];
        let g = rayo_contra_rival(&mut b, &mut cab, 8);
        assert_eq!(g.iter().flatten().count(), 2);
        // el rival sale despedido más allá
        b.opp = [0.0, 0.0, -8.0];
        let g = rayo_contra_rival(&mut b, &mut cab, 3);
        assert!(g.iter().all(|x| x.is_none()));
        assert!(cab[2] < -3.0, "la cabeza no avanzó: {:?}", cab);
        let g = rayo_contra_rival(&mut b, &mut cab, 20);
        let n = g.iter().flatten().count();
        assert!(n >= 1, "no volvió a golpear");
        assert!(cab[2] < -7.0, "{:?}", cab);
    }

    /// Errores actuales/2.png punto 2: las técnicas cargables (tipo 2, BtlAct_SuperChargeHandler) no piden corte de
    /// cámara: la cámara se queda donde estaba. Las demás piden el corte de su ranura; la Ultimate, la pose (corte 3).
    #[test]
    fn la_tecnica_cargable_no_mueve_la_camara() {
        let mut p = Params::por_defecto();
        p.tec[0].tipo = 2;
        assert_eq!(Batalla::corte_tecnica(2, &p), None);
        p.tec[0].tipo = 0;
        assert_eq!(Batalla::corte_tecnica(2, &p), Some(0));
        p.tec[1].tipo = 3;
        assert_eq!(Batalla::corte_tecnica(3, &p), Some(1));
        p.tec[2].tipo = 2;
        assert_eq!(Batalla::corte_tecnica(4, &p), Some(3));
    }
}

/// Lo que la IA del oponente (ia/ia.rs) lee de una batalla: las BtlCharApi_* de src/battle/btl_capi_a.c, btl_capi_b.c y
/// btl_char_api.c que no son campos públicos. Escrito por Claude (RemakePSPAlpha_45).
#[derive(Clone, Copy, Default, Debug)]
pub struct VistaIa {
    /// fighter + 0x948 (BtlCharApi_GetAction): la acción del juego; solo se distingue lo que la IA mira (0x1F).
    pub accion: u16,
    /// BtlCharApi_GetChargeRate: max(0, +0xD78 del golpe cargado, +0xDEC del ki blast cargado).
    pub carga: f32,
    /// BtlCharApi_CheckUnkCAC: una acción de ataque con ventanas de golpe por llegar (hitNo != ~hitCount).
    pub ataque_vivo: bool,
    /// +0xDE0, BtlCharApi_GetBlastRoom / GetBlastRoomB (btl_capi_b.c).
    pub kb_serie: i32,
    pub kb_sitio: i32,
    pub kb_sitio_b: i32,
    /// Técnica en curso: ranura 2..4 y progreso (BtlCharApi_GetTechniqueProgress, aproximado por la fase: ver
    /// `Batalla::vista_ia`).
    pub tecnica: Option<(usize, f32)>,
    /// Habilidad en curso (acciones 0xFD..0x102): ranura 0 / 1.
    pub habilidad: Option<usize>,
    /// Acciones 0xEC..0xF2 (BtlCharApi_IsChangingForm).
    pub cambia_forma: bool,
    /// BtlMove_IsBlockedByOpponent.
    pub bloqueado: bool,
    /// Flag 0x98 (habilidad 0x18), flag 0x13 (cerca del rival), flag 0xF (en el suelo).
    pub f98: bool,
    pub cerca: bool,
    pub en_suelo: bool,
    /// fighter + 0x1288 (BtlColl_AddActionBit).
    pub marcas: u64,
}

impl Batalla {
    /// BtlColl_AddActionBit (src/battle/btl_char_coll_b.c:1677): el bit de la clase de la acción `id`.
    pub fn marcar(&self, id: u16) {
        let b: u64 = match id {
            0x70 => 1,
            0x73 => 2,
            0x74 => 4,
            0x77 => 8,
            0x7E => 0x10,
            0x80 => 0x20,
            0x82 => 0x40,
            0x7B | 0x7C => 0x800_0000,
            0x19 => 0x80,
            0x5A..=0x5D => 0x100,
            0x44 => 0x200,
            0x47..=0x4C => 0x400,
            0x53..=0x57 => 0x800,
            0x6B..=0x6F => 0x20_0000_0000,
            0xAE => 0x1000,
            0xAF => 0x2000,
            0xB0 => 0x4000,
            0xB1 => 0x8000,
            0xB2 => 0x1_0000,
            0xB3 => 0x2_0000,
            0x5E => 0x4_0000,
            0x5F => 0x8_0000,
            0x60 => 0x10_0000,
            0x61 => 0x20_0000,
            0x62 => 0x40_0000,
            0x63 => 0x80_0000,
            0x66 => 0x100_0000,
            0x64 | 0x65 => 0x200_0000,
            0x84 | 0x85 => 0x8000_0000,
            0xB4 => 0x400_0000,
            0xB6 => 0x4000_0000,
            0x90 => 0x2000_0000,
            0x9B => 0x1000_0000,
            0x99 => 0x1_0000_0000,
            0x93 => 0x2_0000_0000,
            0x96 => 0x4_0000_0000,
            0x34 => 0x8_0000_0000,
            0xA2 => 0x10_0000_0000,
            0x25 => 0x200_0000_0000,
            0x26 => 0x400_0000_0000,
            0x28 | 0x2A => 0x800_0000_0000,
            0xD7 => 0x1000_0000_0000,
            0x24 => 0x2000_0000_0000,
            0x42 => 0x4000_0000_0000,
            _ => 0,
        };
        self.marcas.set(self.marcas.get() | b);
    }

    /// Los disparos de esta batalla vistos por la IA del otro lado (BtlCharApi_FindIncomingBlast / IsBlastPassing,
    /// btl_capi_b.c:228 / 282), contra el punto `objetivo` (coordenadas del port): por hueco, (vivo, de técnica, ki
    /// blast normal (tipos 0 / 4 / 8), va hacia él y llega en 5 actualizaciones, llega en 1.9, no se aleja de él). El
    /// port avanza `vel` por paso de 60 Hz (dos por actualización).
    pub fn disparos_ia(&self, objetivo: [f32; 3]) -> [(bool, bool, bool, bool, bool, bool); 4] {
        let mut r = [(false, false, false, false, false, false); 4];
        for (i, q) in self.proyectiles.iter().enumerate() {
            let q = match q {
                Some(q) if !q.golpe && !q.ajeno => q,
                _ => continue,
            };
            let tecnica = q.ranura >= 2 || q.rayo;
            let normal = matches!(q.kb, 0 | 4 | 8);
            let d = [objetivo[0] - q.cabeza[0], objetivo[1] - q.cabeza[1], objetivo[2] - q.cabeza[2]];
            // hacia él: el paso del disparo no se aleja (Vec3_Dot(toBlast, dir) <= 0 con toBlast = disparo − luchador)
            let viene = d[0] * q.dir[0] + d[1] * q.dir[1] + d[2] * q.dir[2] >= 0.0;
            let v = q.vel * 2.0;
            let t = if v >= 0.001 { (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).raiz() / v } else { f32::MAX };
            r[i] = (true, tecnica, normal, viene && t <= 5.0, viene && t <= 1.9, viene);
        }
        r
    }

    /// Umbral de los bits de dirección del stick: 0.5 para el mando del jugador (BtlInput_Sample); para la entrada que
    /// inyecta la IA, el de BtlInput_MergeStick (src/battle/btl_input.c:218): el eje dominante a 2 o más pasos del
    /// centro del byte del stick (|v| × 127 >= 2).
    fn umbral_dir(&self) -> f32 {
        if (self.cpu && !self.humano) || self.piloto { 2.0 / 127.0 } else { 0.5 }
    }

    /// Lo que lee la IA (ver `VistaIa`). El progreso de la técnica (+0x1294 o el fotograma del evento de la técnica en
    /// su animación, btl_capi_b.c) se aproxima por la fase: preparación y carga 0.5, disparo 1.5, rayo 2, final 3.5.
    pub fn vista_ia(&self, p: &Params) -> VistaIa {
        let (v, n) = self.ventana_abierta(self.f_ant);
        let ataque_vivo = self.es_golpe() && v != !n;
        let vivos0 = self.kb_vivos(false);
        let vivos1 = self.kb_vivos(true);
        let tecnica = (self.accion == Accion::Tecnica).then(|| {
            let prog = match self.fase {
                Fase::Pose | Fase::Inicio | Fase::Carga | Fase::RushPrep => 0.5,
                Fase::Disparo | Fase::RushIda => 1.5,
                Fase::Rayo | Fase::Rayo2 | Fase::Secuencia | Fase::Cierre | Fase::Choque => 2.0,
                Fase::Final => 3.5,
            };
            (self.tec_ranura, prog)
        });
        let accion = match self.accion {
            Accion::PasoAdelante => self.id,
            Accion::Neutral => 0xB,
            Accion::Rush => 0x44,
            Accion::KiBlast => 0xAE,
            Accion::Guardia => 0x38,
            Accion::Carga => 0x37,
            Accion::Transformacion => self.cambio.c.accion,
            Accion::Relevo => 0xF3,
            _ => self.accion_choque(),
        };
        VistaIa {
            accion,
            // (a neutral se vuelve también sin pasar por `entrar`)
            carga: if self.accion == Accion::Neutral { 0.0 } else { self.carga_n.max(self.kb_carga).max(0.0) },
            ataque_vivo,
            kb_serie: self.kb_serie,
            kb_sitio: (p.kb_limite - self.kb_serie).min(p.kb_limite - vivos0),
            kb_sitio_b: (p.kb_limite - self.kb_serie).min(p.kb_limite_b - vivos1),
            tecnica,
            habilidad: (self.accion == Accion::Habilidad).then_some(self.hab_ranura),
            cambia_forma: self.accion == Accion::Transformacion,
            bloqueado: self.bloqueado_empuje(),
            f98: self.drenaje > 0.0,
            cerca: self.cerca_flag,
            en_suelo: self.cuerpo.en_suelo || self.altura_sobre_suelo() <= 0.0,
            marcas: self.marcas.get(),
        }
    }
}
