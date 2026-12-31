//! IA del oponente (CPU) portada del juego: src/battle/btl_ai_mgr.c, btl_ai_act.c, btl_ai_seq.c, btl_ai_cond.c y
//! eft_det_b_c.c (BtlAiSeq_Reset / BtlAiSeq_PushRule) de la descompilación. Escrita por Claude (RemakePSPAlpha_45).
//!
//! Cada cuadro de juego (una actualización de 30 Hz del port, el `tick` de `Batalla`) y por lado con IA,
//! BtlAiMgr_Update (btl_ai_mgr.c:249) hace sentido -> pensar -> secuencia -> mando:
//! - `sentido.rs`: BtlAiSense_Update (btl_ai_act.c:1700), la palabra de situación de 64 bits;
//! - `reglas.rs`: AiThink_Think (btl_ai_cond.c:2204), las 8 listas de reglas de los datos con sus 118 condiciones;
//! - `secuencia.rs`: BtlAi_RunSeq (btl_ai_seq.c:1511): las acciones guionizadas de los datos, la acción de moverse
//!   (7), las de ataque (0x19, 0x1A, 0x36) y el mando virtual (BtlAiPad_Set, btl_ai_act.c:226).
//! La IA nunca toca al luchador: su única salida son los botones y el stick del mando virtual
//! (BtlCharApi_SetInjectedInput), que `combate/cpu.rs` convierte en la `Entrada` de la batalla del oponente.
//!
//! Lo que la IA lee del luchador (las funciones BtlCharApi_* del juego) le llega en `Mundo`, una foto de los dos
//! luchadores que `cpu.rs` rellena antes de cada cuadro, en unidades y ejes del juego (posiciones × 10 del port, +Y
//! hacia abajo).
//!
//! Datos (`Scripts/extraccion/export_psp_ia.py`): `assets/comun_ia.bin` (los datos comunes de la IA, miembro 4 del
//! archivo común 2, y las tablas de columnas del ejecutable) y `assets/c<pers>_ia.bin` (los parámetros de IA del
//! personaje, objeto + 0x934). Sin ellos la IA no corre (`Ia::lista` = false) y el oponente se queda quieto.
//!
//! Azar: Rand_Range (src/sys/rand.c), el MT19937 del juego con su recarga incompleta (`Azar`). El juego lo siembra con
//! el reloj (Rand_Init) y lo comparte con el menú; aquí cada IA tiene el suyo, que cada pelea siembra (`sembrar`) con el número del que
//! sale todo su azar: el reloj, o el que guardó la repetición. En los guiones de prueba, 5489 (el de Rand_Next sin sembrar) o el que digan.

#[path = "sentido.rs"]
mod sentido;
#[path = "reglas.rs"]
mod reglas;
#[path = "secuencia.rs"]
mod secuencia;
#[path = "camino.rs"]
pub mod camino;

use psp::sys::{self, IoOpenFlags};
use core::ffi::c_void;

/// Nivel de dificultad de la CPU (BattleMember.cpuLevel, 0..29; −1 el muñeco de entrenamiento). El menú del juego
/// da 0, 6, 13, 21 y 29 (docs/systems/battle.md:144); el test del port no tiene menú de dificultad y usa el más alto,
/// el que fuerza también el modo 9 (BattleSetup_FixForMode, src/battle/battle_load.c:1400). Desde el menú
/// Personaje > Dificultad COM se elige uno de los cinco del juego (`NIVELES_CPU`); por defecto el más alto.
#[allow(dead_code)]
pub const NIVEL_CPU: i32 = 29;
/// Los cinco niveles del menú del juego (docs/systems/battle.md:144) y sus nombres para el menú del port.
pub const NIVELES_CPU: [(i32, &str); 5] =
    [(0, "Muy facil"), (6, "Facil"), (13, "Normal"), (21, "Dificil"), (29, "Muy dificil")];
/// Nivel elegido en el menú (índice de `NIVELES_CPU`); lo lee `Ia::reiniciar`.
pub static mut NIVEL_ELEGIDO: usize = 4;

/// Por encima del más alto del juego («CPU Level» de los ajustes de la PSP). No son del juego: piensa como en el 29, reacciona más
/// veces (`Ia::reaccion`) y acierta más Z Counters y desvanecimientos (`A_TIEMPO`). Ni pega más fuerte ni aguanta más. Seguir la recta de las tablas (el 40 de antes) apenas se notaba.
pub const NIVEL_DURO: i32 = 30;
pub const NIVEL_EXTREMO: i32 = 31;

/// 0 en los niveles del juego, 1 en `NIVEL_DURO` y 2 en `NIVEL_EXTREMO`.
pub fn de_mas(nivel: i32) -> usize {
    (nivel - 29).clamp(0, 2) as usize
}

/// % de los golpes que la CPU ve venir y responde a tiempo (`Cpu::defensor_cpu`): Z Counter o desvanecimiento.
pub const A_TIEMPO: [i32; 3] = [0, 25, 55];

/// El nivel que trae la pelea del menú del juego: 0..29 (o `NIVEL_EXTREMO`); por debajo de 0, el rival del entrenamiento, que no ataca
/// (-1, el muñeco); `SIN_NIVEL`, el de `NIVEL_ELEGIDO`.
pub static mut NIVEL_EXACTO: i32 = SIN_NIVEL;
pub const SIN_NIVEL: i32 = i32::MIN;

/// BattleMember.cpuLevel de cada uno del lado de la CPU, con el que pelea en cuanto entra (`del_miembro`); `SIN_NIVEL`, el que haya.
pub static mut NIVELES: [i32; 5] = [SIN_NIVEL; 5];

/// Empieza a pelear el miembro `i`: su nivel.
pub fn del_miembro(i: usize) {
    unsafe {
        let n = (*(&raw const NIVELES))[i.min(4)];
        if n != SIN_NIVEL {
            NIVEL_EXACTO = n;
        }
    }
}

/// BtlCtrl_SetCpuLevel: el de todos.
pub fn a_todos(n: i32) {
    unsafe {
        NIVEL_EXACTO = n;
        for x in (*(&raw mut NIVELES)).iter_mut().filter(|x| **x != SIN_NIVEL) {
            *x = n;
        }
    }
}

/// BattleMember.aiType del que pelea por la CPU: el objeto de IA que lleva; -1, el de quien no lleva.
pub static mut TIPO: i32 = -1;

/// El nivel de CPU elegido en el menú (BattleMember.cpuLevel).
pub fn nivel_cpu() -> i32 {
    let n = unsafe { *(&raw const NIVEL_EXACTO) };
    if n != SIN_NIVEL {
        return n.min(NIVEL_EXTREMO);
    }
    NIVELES_CPU[unsafe { *(&raw const NIVEL_ELEGIDO) }.min(NIVELES_CPU.len() - 1)].0
}

/// Bytes de `comun_ia.bin` (export_psp_ia.py): cabecera de 0x400 y los datos de la IA (0xEF9C en el disco USA).
const COMUN_MAX: usize = 0x400 + 0xF000;
const PARAM_IA: usize = 0x200;
static mut COMUN: [u8; COMUN_MAX] = [0; COMUN_MAX];
static mut COMUN_N: usize = 0;
/// Los desplazamientos de `COMUN` (la IA los lee por referencia: copiarlos en cada byte salía caro).
static mut DATOS: Option<Datos> = None;

/// Ofs de `comun_ia.bin`.
const O_MAPA: usize = 0x10;
pub(crate) const O_COL_BASICA: usize = 0x90;
pub(crate) const O_COL_A: usize = 0x100;
pub(crate) const O_COL_B: usize = 0x170;
pub(crate) const O_COL_ACT: usize = 0x1E0;
pub(crate) const O_COL_C: usize = 0x1F8;
pub(crate) const O_COL_D: usize = 0x230;
pub(crate) const O_COL_E: usize = 0x2D0;
pub(crate) const O_COL_F: usize = 0x308;
const O_DATOS: usize = 0x400;

/// Los datos comunes de la IA (BtlAiData tras AiThink_BindData, btl_ai_cond.c:2234): en vez de los punteros que el
/// juego rellena al cargar, los desplazamientos de cada sección calculados con los 41 tamaños de la cabecera.
#[derive(Clone, Copy)]
pub(crate) struct Datos {
    b: &'static [u8],
    /// Tabla de acciones (BtlAiSeqActTable): +8 el cuerpo, +0x788 los pasos.
    act: usize,
    reglas: [usize; 8],
    perfiles: [Option<usize>; 32],
    pub tipo_defecto: i32,
}

impl Datos {
    fn leer(b: &'static [u8]) -> Option<Datos> {
        if b.len() < O_DATOS + 0x148 || &b[0..4] != b"IA01" {
            return None;
        }
        let tipo_defecto = i32::from_le_bytes([b[4], b[5], b[6], b[7]]);
        let total = u32::from_le_bytes([b[8], b[9], b[10], b[11]]) as usize;
        if b.len() < O_DATOS + total {
            return None;
        }
        let d = O_DATOS;
        let tam = |i: usize| i32::from_le_bytes([b[d + 4 * i], b[d + 4 * i + 1], b[d + 4 * i + 2], b[d + 4 * i + 3]]);
        let mut p = d + 0x148;
        let act = p;
        p += tam(0).max(0) as usize;
        let mut reglas = [0usize; 8];
        for (i, r) in reglas.iter_mut().enumerate() {
            *r = p;
            p += tam(1 + i).max(0) as usize;
        }
        let mut perfiles = [None; 32];
        for (i, q) in perfiles.iter_mut().enumerate() {
            let t = tam(9 + i).max(0) as usize;
            *q = if t == 0 { None } else { Some(p) };
            p += t;
        }
        if p > O_DATOS + total {
            return None;
        }
        Some(Datos { b, act, reglas, perfiles, tipo_defecto })
    }
    pub fn u8(&self, o: usize) -> u8 {
        self.b.get(o).copied().unwrap_or(0)
    }
    pub fn s8(&self, o: usize) -> i8 {
        self.u8(o) as i8
    }
    pub fn u16(&self, o: usize) -> u16 {
        u16::from_le_bytes([self.u8(o), self.u8(o + 1)])
    }
    /// D_002EDA70: id de condición de la regla -> índice de su función.
    pub fn funcion(&self, id: u8) -> usize {
        if id < 128 { self.u8(O_MAPA + id as usize) as usize } else { 0 }
    }
    // ---- tabla de acciones (BtlAiSeqBody, include/battle/btl_ai_seq_a.h)
    pub fn primero(&self, id: u32) -> usize {
        self.u16(self.act + 8 + 2 * (id as usize & 0x7F)) as usize
    }
    pub fn n_pasos(&self, id: u32) -> usize {
        self.u8(self.act + 8 + 0x100 + (id as usize & 0x7F)) as usize
    }
    pub fn elegir(&self, id: u32) -> usize {
        (self.s8(self.act + 8 + 0x180 + (id as usize & 0x7F)) as usize) & 15
    }
    pub fn plazo(&self, id: u32) -> i32 {
        self.s8(self.act + 8 + 0x200 + (id as usize & 0x7F)) as i32
    }
    pub fn flags_accion(&self, id: u32) -> u16 {
        self.u16(self.act + 8 + 0x280 + 2 * (id as usize & 0x7F))
    }
    /// Clase de estado por animación (stateClass, fighter + 0x974); fuera de la tabla, 0.
    pub fn clase(&self, anim: usize) -> i32 {
        if anim < 0x200 { self.s8(self.act + 8 + 0x380 + anim) as i32 } else { 0 }
    }
    pub fn flags_estado(&self, anim: usize) -> u8 {
        if anim < 0x200 { self.u8(self.act + 8 + 0x580 + anim) } else { 0 }
    }
    /// Paso `i` (BtlAiSeqStep de 0x14 bytes desde la tabla +0x788).
    pub fn paso(&self, i: usize) -> Paso {
        let o = self.act + 0x788 + i * 0x14;
        let w = |k: usize| {
            i32::from_le_bytes([self.u8(o + k), self.u8(o + k + 1), self.u8(o + k + 2), self.u8(o + k + 3)])
        };
        Paso {
            manejador: self.s8(o) as i32,
            grupo: self.s8(o + 1) as i32,
            especial: self.u16(o + 4) as i16,
            clase: self.u16(o + 6) as i16 as i32,
            mantener: w(8),
            pulsar: w(0xC),
            una: w(0x10),
        }
    }
    // ---- reglas (AiThRuleList: s16 count; reglas de 0x1C desde +8)
    pub fn n_reglas(&self, lista: usize) -> usize {
        self.u16(self.reglas[lista & 7]) as i16 as usize
    }
    pub fn regla(&self, lista: usize, n: usize) -> usize {
        self.reglas[lista & 7] + 8 + n * 0x1C
    }
    /// Perfil por aiType (BtlAiData.profile[]); los desplazamientos que usa el código son desde su inicio.
    pub fn perfil(&self, tipo: i32) -> usize {
        self.perfiles.get(tipo as usize).copied().flatten().or(self.perfiles[0]).unwrap_or(0)
    }
}

/// Un paso de una acción guionizada (BtlAiSeqStep).
#[derive(Clone, Copy, Default)]
pub(crate) struct Paso {
    pub manejador: i32,
    pub grupo: i32,
    pub especial: i16,
    pub clase: i32,
    pub mantener: i32,
    pub pulsar: i32,
    pub una: i32,
}

/// Rand_Next / Rand_Range (src/sys/rand.c): MT19937 sin el segundo bucle de la recarga (los estados 227..622 no se
/// regeneran nunca, docs/known_bugs.md:10).
pub(crate) struct Azar {
    mt: [u32; 624],
    i: usize,
}

impl Azar {
    pub fn nuevo() -> Azar {
        let mut a = Azar { mt: [0; 624], i: 625 };
        a.sembrar(5489);
        a
    }
    /// Rand_Seed (init_genrand).
    fn sembrar(&mut self, s: u32) {
        self.mt[0] = s;
        for i in 1..624 {
            let p = self.mt[i - 1];
            self.mt[i] = 1812433253u32.wrapping_mul(p ^ (p >> 30)).wrapping_add(i as u32);
        }
        self.i = 624;
    }
    fn siguiente(&mut self) -> u32 {
        const N: usize = 624;
        const M: usize = 397;
        let mag = |y: u32| if y & 1 != 0 { 0x9908_B0DF } else { 0 };
        if self.i >= N {
            if self.i == N + 1 {
                self.sembrar(5489);
            }
            for kk in 0..N - M {
                let y = (self.mt[kk] & 0x8000_0000) | (self.mt[kk + 1] & 0x7FFF_FFFF);
                self.mt[kk] = self.mt[kk + M] ^ (y >> 1) ^ mag(y);
            }
            let y = (self.mt[N - 1] & 0x8000_0000) | (self.mt[0] & 0x7FFF_FFFF);
            self.mt[N - 1] = self.mt[M - 1] ^ (y >> 1) ^ mag(y);
            self.i = 0;
        }
        let mut y = self.mt[self.i];
        self.i += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9D2C_5680;
        y ^= (y << 15) & 0xEFC6_0000;
        y ^= y >> 18;
        y
    }
    /// Rand_Range(n): [0, n), 0 con n = 0. `n` es u32 en el juego (un argumento negativo da un rango enorme).
    pub fn rango(&mut self, n: i32) -> i32 {
        let n = n as u32;
        if n == 0 {
            return 0;
        }
        (self.siguiente() % n) as i32
    }
}

/// BtlAi_ScaleByLevel (btl_ai_seq.c:1549): `lo` a nivel 0, `hi` a nivel 29, lineal.
pub(crate) fn escala(nivel: i32, lo: i32, hi: i32) -> i32 {
    let n = if nivel < 0 { 0 } else { nivel };
    let v = lo + ((hi - lo) as f32 / 29.0 * n as f32 + 0.01) as i32;
    if n > 29 && lo >= 0 && hi >= 0 {
        return v.max(0); // las que bajan con el nivel, como mucho a cero
    }
    v
}

/// La técnica (acción 0x105.. de las ranuras 2..4) que hace un luchador, lo que leen BtlCharApi_GetOppSkillKind /
/// GetOppSkillClass / TestOppSkillFlags / IsOppSkillFlag4 / GetTechniqueProgress del rival.
#[derive(Clone, Copy, Default, Debug)]
pub struct Tecnica {
    /// BtlAct_GetCurrentClass: la ranura de la técnica menos 2 (0..2, el índice de sus tablas de 3). La lee
    /// AiThink_TestSkill (BtlCharApi_GetOppSkillClass) para comparar su técnica con la del rival.
    pub clase: i32,
    /// Byte de tipo +0x165 (BtlSuper_GetUnk165).
    pub tipo: i32,
    /// Palabra de flags (BtlSuper_GetFlags).
    pub flags: u32,
    /// BtlSuper_GetType (+0x13E).
    pub tipo_13e: i32,
    /// Progreso (GetTechniqueProgress; −1 sin él).
    pub progreso: f32,
}

/// Una habilidad (Blast 1) de las ranuras 0 / 1 tal como la mira la IA (AiThChrMoves,
/// include/battle/btl_ai_think.h:208; la tabla de habilidades del objeto + 0x930, `c<pers>_param.bin` +0x880,
/// arrays de 2).
#[derive(Clone, Copy, Default, Debug)]
pub struct KitHab {
    /// +0x10 id (1 Wild Sense, 0x17, 0x18 llenar el ki...).
    pub id: i16,
    /// +0x08 BtlSkill_GetFlags (BtlCharApi_IsMoveFlag100: bit 0x100).
    pub flags: u32,
    /// +0x94 barras de Blast que cuesta (de 100000).
    pub barras: i8,
    /// +0x9E tipo (BtlSkill_GetUnk9E): el `kind` de AiThink_TestMove (condiciones 92..100).
    pub tipo: i8,
}

/// Una técnica (Blast 2 de las ranuras 2 / 3, Ultimate de la 4) tal como la mira la IA (AiThChrSkills,
/// btl_ai_think.h:218 y BtlAiChrSkills de btl_ai_int.h:22; objeto + 0x92C, `c<pers>_param.bin` +0x600, arrays de 3).
#[derive(Clone, Copy, Default, Debug)]
pub struct KitTec {
    /// +0x000 estado (bit 0x100), +0x00C flags (0x2000 de desesperación, 0x8000000), +0x018 (0x280 de
    /// desesperación), +0x01E potencia y +0x093 rango (la comparación con la técnica del rival).
    pub estado: u32,
    pub flags: u32,
    pub id: i16,
    pub potencia: i16,
    pub rango: i8,
    /// +0x13E BtlSuper_GetType (2 cargable: BtlAiStep_FireSkill espera la carga) y +0x165 el `kind` de
    /// AiThink_TestSkill (condiciones 101..107).
    pub tipo: i8,
    pub clase: i8,
    /// +0x19C coste de ki (de 100000).
    pub coste: i32,
    /// Restricción del port (no del juego): false en las técnicas de rush (BtlSuper_GetType 4 / 5 / 6 / 10) y de
    /// agarre (alguna reacción 0x22). El port aún no sabe poner al jugador de víctima en la secuencia de un rush o un
    /// agarre de la CPU, así que la IA las trata como una ranura vacía: no las elige ni cuentan en sus tasas.
    pub usable: bool,
}

/// Lo que la IA lee del kit de un luchador: BtlCharApi_GetMoveTable (las 2 habilidades) y GetSkillTable (las 3
/// técnicas). Lo rellena `combate/cpu.rs` desde `c<pers>_param.bin`.
#[derive(Clone, Copy, Default, Debug)]
pub struct Kit {
    pub hab: [KitHab; 2],
    pub tec: [KitTec; 3],
}

/// Las cuatro ranuras de transformación de un luchador (BtlParam +0x98..+0xAC, src/battle/btl_tech_a.c:1349..1393) y
/// lo que BtlAct_CanTransform (src/battle/btl_act_j.c:194) mira de cada una aparte de las barras. Lo rellena
/// `combate/cpu.rs` desde `c<pers>_param.bin` de la forma cargada.
#[derive(Clone, Copy, Default, Debug)]
pub struct Formas {
    /// BtlParam_GetSlotCost (btl_tech_a.c:1359): barras de Blast de cada ranura (+0x9C, × 100000).
    pub coste: [i32; 4],
    /// BtlParam_GetUnkAC (btl_tech_a.c:1349): la ranura por defecto (+0xAC, con signo; −1 ninguna).
    pub defecto: i32,
    /// BtlParam_CountSlots (btl_tech_a.c:1384): ranuras con destino (+0x98 != 0xFF).
    pub n: i32,
    /// BtlAct_CanTransform(chr, ranura, 0, 1) sin las barras (`formas::cambios_de`): el destino está en las formas del personaje
    /// y, si es de los que la piden, el escenario tiene luna.
    pub posible: [bool; 4],
    /// Lo mismo de las tres fusiones: BtlParam_GetCostAE y BtlAct_CanFuse sin las barras.
    pub fu_coste: [i32; 3],
    pub fu_posible: [bool; 3],
}

impl Kit {
    /// La técnica de la ranura `s` (0..2) que puede usar (las de rush / agarre y las vacías, `None`).
    pub fn tecnica(&self, s: usize) -> Option<&KitTec> {
        self.tec.get(s).filter(|t| t.usable)
    }
}

/// El equipo de un luchador para la IA (BtlCharApi_CanSwitch, GetMemberHpPercent, GetMemberKiPercent y GetSwitchTarget).
#[derive(Clone, Copy, Default, Debug)]
pub struct Reserva {
    pub activo: usize,
    pub n: usize,
    /// Vida y ki de cada uno, en porcentaje (al menos 1 si le queda algo).
    pub m: [(i32, i32); 5],
    pub puede: bool,
    pub destino: i32,
}

/// Un disparo del rival en vuelo, para BtlCharApi_FindIncomingBlast / IsBlastPassing (btl_capi_b.c) del lado con IA.
#[derive(Clone, Copy, Default, Debug)]
pub struct Disparo {
    pub vivo: bool,
    /// Registro de tipo 1 (técnica) en vez de 0 (ki blast).
    pub tecnica: bool,
    /// Ki blast de los tipos 0 / 4 / 8 (FindIncomingBlast modo 1: clase 0).
    pub normal: bool,
    /// Va hacia el luchador y llegaría en 5 cuadros (modos 0 / 1) o en 1.9 (modos 2 / 3).
    pub llega5: bool,
    pub llega19: bool,
    /// A su altura o alejándose (IsBlastPassing).
    pub pasa: bool,
}

/// Lo que la IA lee de un luchador (las BtlCharApi_* que usa), en unidades del juego.
#[derive(Clone, Copy, Default, Debug)]
pub struct Luchador {
    /// fighter + 0x974: la animación (BtlAnim_GetId); es el "estado" de las tablas de clases de la IA.
    pub anim: usize,
    /// fighter + 0x948: la acción (BtlCharApi_GetAction).
    pub accion: u16,
    /// Posición del juego (+Y hacia abajo) y rumbo (rot.y: mira hacia (sin, cos) en x / z).
    pub pos: [f32; 3],
    pub yaw: f32,
    /// GetHeight (object + 0xFF4), GetRadius, GetSpeed (por cuadro), GetVelocity (pose + 0x30), GetGroundY.
    pub altura: f32,
    pub radio: f32,
    pub rapidez: f32,
    pub vel: [f32; 3],
    pub suelo_y: f32,
    /// Flags del luchador: 0x13 cerca del rival, 0xF en el suelo, 5 objetivo fijado, 6 modo potenciado (Max Power),
    /// 0x66, 0xBE (sin ki), 0x98 (habilidad 0x18), y la pose +0xE0 bit 0x80 (TestPoseBit80).
    pub cerca: bool,
    pub en_suelo: bool,
    pub fijado: bool,
    pub potenciado: bool,
    pub f66: bool,
    pub fbe: bool,
    pub f98: bool,
    pub pose80: bool,
    /// Barras: ki (+0xC, de 100000), blast (+0x14, stocks × 100000), vida (+0x?), Max Power (+0x1C, de 30000).
    pub ki: i32,
    pub blast: i32,
    pub vida: i32,
    pub vida_max: i32,
    pub max_power: i32,
    /// GetChargeRate: max(0, carga del golpe +0xD78, carga del ki blast +0xDEC).
    pub carga: f32,
    /// CheckUnkCAC (golpe en curso con ventanas por llegar) e IsUnkCACPaired (ya no queda ninguna).
    pub ataque_vivo: bool,
    pub ataque_hecho: bool,
    /// fighter + 0x1288 (BtlColl_AddActionBit): clases de acción que su estado ofrece este cuadro.
    pub marcas: u64,
    /// +0xDE0 (disparos de la serie), GetBlastRoom / GetBlastRoomB.
    pub kb_serie: i32,
    pub kb_sitio: i32,
    pub kb_sitio_b: i32,
    /// +0xFE0 (aturdido), +0x106C, +0x1070 (ventanas de defensa), +0xE44, +0xE40.
    pub aturdido: i32,
    pub t106c: i32,
    pub t1070: i32,
    pub e44: f32,
    pub e40: i32,
    /// Flags de la animación (BtlAnim_GetFlags, comun_animflags.bin).
    pub flags_anim: u32,
    /// BtlMove_IsBlockedByOpponent.
    pub bloqueado: bool,
    /// Técnica en curso (acciones de técnica) y tipo (+0x9E) de la habilidad en curso (acciones 0xFD..0x102).
    pub tecnica: Option<Tecnica>,
    pub habilidad_tipo: i32,
    /// Acción 0xEC..0xF2 (transformación / fusión).
    pub cambia_forma: bool,
    /// BtlCharApi_GetClashCountB (+0xE50, BtlOpp_GetClashCountB): la cuenta del choque B / C
    /// (`LuchadorChoque::cuenta`).
    pub choques_b: i32,
    /// BtlCharApi_GetClashCountA (+0xE4C) y BtlCharApi_IsInClashA (acciones 0x130..0x132): el choque de rayos.
    pub choques_a: i32,
    pub en_rayos: bool,
    /// BtlCharApi_GetPromptButtons: lo que pide el aviso de su técnica (0x10 ↑, 0x20 ↓, 0x40 ←, 0x80 →, 4 BLAST; 0,
    /// ninguno).
    pub aviso: u8,
    /// Parámetros del personaje (BtlParam, objeto + 0x91C): +0 palabra, +2 byte, +0x10 flags, +0x14, +0x18, +0x80
    /// (ki blasts seguidos), +0x84..0x88, +0x8A..0x8E.
    pub param0: u32,
    pub param2: i32,
    pub param_flags: u32,
    pub param14: u32,
    pub param18: u32,
    pub param84: [u8; 5],
    pub param8a: [u8; 5],
    /// GetCloseRange (BtlChar_GetSpacing(chr, 0)).
    pub espacio_cerca: f32,
    /// BtlParam_GetCount80: ki blasts seguidos permitidos.
    pub kb_limite: i32,
    /// BtlParam_GetUnk8F (parámetros +0x8F..0x97): BtlCharApi_GetParamByte8F, la ranura de técnica que mira
    /// BtlAiStep_Unk23.
    pub param8f: [u8; 9],
    /// Las habilidades y técnicas del luchador (BtlCharApi_GetMoveTable / GetSkillTable).
    pub kit: Kit,
    /// BtlCharApi_IsMoveSlotActive (btl_capi_b.c:924): el efecto de la habilidad de la ranura 0 / 1 sigue activo
    /// (chr->slotOn) o alguna de sus esquivas sin gastar.
    pub hab_activa: [bool; 2],
    /// Sus ranuras de transformación (BtlCharApi_CanTransform / GetTransformCost / PickTransformSlot).
    pub formas: Formas,
    pub reserva: Reserva,
}

/// La foto del combate que lee la IA de un lado (yo = el luchador con IA).
#[derive(Clone, Copy, Default, Debug)]
pub struct Mundo {
    pub yo: Luchador,
    pub rival: Luchador,
    /// BtlSeq_GetState: 2 Ready, 3 Fight.
    pub estado: i32,
    /// BtlCharApi_AnyHasFlag128: el tiempo parado (hit-stop) de algún luchador.
    pub tiempo_parado: bool,
    /// BtlChar_IsStage4Or27.
    pub escenario_4_27: bool,
    /// gBtlAi->sight: la línea entre los dos cortada por el escenario (bit 0) y por algo con id (bit 1).
    pub vista: i32,
    /// Los disparos del rival (huecos de su batalla).
    pub disparos: [Disparo; 4],
    /// BtlStage_GetRadius (el límite del escenario, unidades del juego) y BtlStage_GetTop (y del techo; el port no
    /// tiene techo: muy arriba).
    pub radio_esc: f32,
    pub techo: f32,
    /// Rumbo de la cámara de la batalla del oponente: el stick es relativo a ella (chr->yaw de BtlAiMove_Steer).
    pub cam_yaw: f32,
}

/// Una entrada de la pila de acciones (BtlAiSeqEntry).
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Entrada {
    pub id: u32,
    pub arg: i8,
}

/// Estado de BtlAiWork (include/battle/btl_ai.h) de un lado, con los nombres de las vistas de cada archivo.
pub struct Ia {
    pub(crate) d: Option<&'static Datos>,
    pub(crate) azar: Azar,
    /// Parámetros de IA del personaje (+0x934, 0x200 bytes).
    pub(crate) param: [u8; PARAM_IA],
    pub nivel: i32,
    /// `de_mas` del nivel.
    pub de_mas: usize,
    pub tipo: i32,
    /// AiThink_ReadKit: work + 0xC (AITH_KIT_*: 1 habilidad de tipo 6, 2 de tipo 7, 4 BtlCharApi_HasParamBit80) y
    /// los costes de ki menor / mayor de las dos primeras técnicas en milésimas (+0x10 / +0x14).
    pub(crate) kit_bits: i32,
    pub(crate) coste_min: i32,
    pub(crate) coste_max: i32,
    pub(crate) m: Mundo,
    // ---- compartido (gBtlAi): distancia entre los dos, suma de radios, cuadros
    pub(crate) dist: f32,
    pub(crate) radios: f32,
    pub(crate) cuadros: i32,
    // ---- seq (work + 0x28)
    pub(crate) sflags: i32,
    pub(crate) prof: i32,
    pub(crate) fase: i32,
    pub(crate) grupo: i32,
    pub(crate) sel: i32,
    pub(crate) pila: [Entrada; 8],
    pub(crate) temp: i32,
    pub(crate) espera: i32,
    pub(crate) estado_ini: usize,
    pub(crate) carga_ini: f32,
    pub(crate) dist_ini: f32,
    pub(crate) lista: i32,
    pub(crate) lista_ult: i32,
    pub(crate) saltos: i32,
    pub(crate) dir_x: f32,
    pub(crate) dir_z: f32,
    pub(crate) id_prev: u32,
    pub(crate) regla_ult: i32,
    pub(crate) grupo_ult: i32,
    // ---- move (work + 0xC0)
    pub(crate) mdist: [f32; 5],
    /// BtlAiMovePath (el camino por el grafo, el destino en pts[0]) y pathTimer.
    pub(crate) ruta: camino::Camino,
    pub(crate) camino_t: i32,
    pub(crate) mtipo: i32,
    pub(crate) objetivo: [f32; 3],
    pub(crate) resta: f32,
    pub(crate) modo: i32,
    pub(crate) mflags: i32,
    pub(crate) pos_ult: [f32; 3],
    pub(crate) quieto: i32,
    pub(crate) atasco: i32,
    /// Dónde estaba y cuántas actualizaciones lleva la acción de moverse sin salir de ahí (`mover_correr`).
    pub(crate) plantado: ([f32; 3], i32),
    /// Actualizaciones que lleva por debajo del rival con el escenario en medio, y por dónde sube (`Ia::rodear`).
    pub(crate) debajo_t: i32,
    pub(crate) rodeo: [f32; 3],
    /// Sitios por los que ya no pudo subir, y la altura en la que va y cuánto lleva sin ganar más.
    pub(crate) sin_paso: [[f32; 2]; 6],
    pub(crate) sin_paso_n: usize,
    pub(crate) sube: (f32, i32),
    // ---- atk (work + 0x240)
    pub(crate) a_mant: i32,
    pub(crate) a_puls: i32,
    pub(crate) a_carga: f32,
    pub(crate) a_estado: usize,
    pub(crate) a_flags: i32,
    pub(crate) a_espera: i32,
    pub(crate) a_ocioso: i32,
    pub(crate) a_rival: i32,
    // ---- mando (work + 0x268)
    pub botones: u32,
    pub stick: [f32; 2],
    pub(crate) marca: [i32; 14],
    pub(crate) vuelta: i32,
    pub(crate) acum: [f32; 2],
    pub(crate) mtimer: i32,
    // ---- situación (work + 0x2C0)
    pub situacion: u64,
    pub(crate) abajo_t: i32,
    pub(crate) clase_rival: i32,
    pub(crate) accion_rival: usize,
    pub(crate) reacc: i32,
    pub(crate) t18: i32,
    pub(crate) t1c: i32,
    pub(crate) t20: i32,
    pub(crate) d24: f32,
    // ---- plan (work + 0x2E8)
    pub(crate) cls: i32,
    pub(crate) sig: i32,
    pub(crate) ranura: i32,
    pub(crate) cond: i32,
    pub(crate) cond_n: usize,
    pub(crate) tiradas: [(i32, i32); 8],
    pub(crate) sub: i32,
    pub(crate) tasa: [i8; 14],
    pub(crate) totales: [[i8; 14]; 4],
    pub(crate) enfriar: i32,
    pub(crate) a9: u8,
    pub(crate) rango: i32,
    /// Ki blasts del rival ya vistos (BtlCharApi_MarkIncomingBlast: rec->seen), por hueco.
    pub(crate) vistos: u8,
}

/// Lee un archivo de `assets/` en `buf`; devuelve los bytes leídos (0 si falta).
unsafe fn leer(ruta: &[u8], buf: &mut [u8]) -> usize {
    unsafe {
        let fd = crate::lector::abrir(ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return 0;
        }
        let n = crate::lector::leer(fd, buf.as_mut_ptr() as *mut c_void, buf.len() as u32);
        crate::lector::cerrar(fd);
        if n < 0 { 0 } else { n as usize }
    }
}

/// Carga `assets/comun_ia.bin` (una vez).
fn comun() -> Option<&'static Datos> {
    unsafe {
        let buf = &mut *core::ptr::addr_of_mut!(COMUN);
        if COMUN_N == 0 {
            COMUN_N = leer(b"assets/comun_ia.bin\0", buf);
        }
        let todo: &'static [u8; COMUN_MAX] = &*core::ptr::addr_of!(COMUN);
        let b: &'static [u8] = &todo[..COMUN_N];
        let d = &raw mut DATOS;
        if (*d).is_none() {
            *d = Datos::leer(b);
        }
        (*d).as_ref()
    }
}

impl Ia {
    /// Una IA sin datos (no corre hasta `reiniciar`).
    pub fn nueva() -> Ia {
        Ia {
            d: None,
            azar: Azar::nuevo(),
            param: [0; PARAM_IA],
            nivel: nivel_cpu().min(29),
            de_mas: de_mas(nivel_cpu()),
            tipo: 0,
            kit_bits: 0,
            coste_min: 0,
            coste_max: 0,
            m: Mundo::default(),
            dist: 0.0,
            radios: 0.0,
            cuadros: 0,
            sflags: 0,
            prof: 0,
            fase: 0,
            grupo: 0,
            sel: 0,
            pila: [Entrada { id: 1, arg: 0 }; 8],
            temp: 0,
            espera: 0,
            estado_ini: 0,
            carga_ini: 0.0,
            dist_ini: 0.0,
            lista: 0,
            lista_ult: 0,
            saltos: 0,
            dir_x: 0.0,
            dir_z: 0.0,
            id_prev: 0,
            regla_ult: 0,
            grupo_ult: 0,
            mdist: [0.0; 5],
            ruta: camino::Camino::vacio(),
            camino_t: 0,
            mtipo: 0,
            objetivo: [0.0; 3],
            resta: 0.0,
            modo: 0,
            mflags: 0,
            pos_ult: [0.0; 3],
            quieto: 0,
            atasco: 0,
            plantado: ([0.0; 3], 0),
            debajo_t: 0,
            rodeo: [0.0; 3],
            sin_paso: [[0.0; 2]; 6],
            sin_paso_n: 0,
            sube: (0.0, 0),
            a_mant: 0,
            a_puls: 0,
            a_carga: 0.0,
            a_estado: 0,
            a_flags: 0,
            a_espera: 0,
            a_ocioso: 0,
            a_rival: 0,
            botones: 0,
            stick: [0.0; 2],
            marca: [0; 14],
            vuelta: 0,
            acum: [0.0; 2],
            mtimer: 0,
            situacion: 0,
            abajo_t: 0,
            clase_rival: 0,
            accion_rival: 0,
            reacc: 0,
            t18: 0,
            t1c: 0,
            t20: 0,
            d24: 0.0,
            cls: 0,
            sig: 0,
            ranura: 0,
            cond: 0,
            cond_n: 0,
            tiradas: [(0, 0); 8],
            sub: 0,
            tasa: [0; 14],
            totales: [[0; 14]; 4],
            enfriar: 0,
            a9: 0,
            rango: 0,
            vistos: 0,
        }
    }

    /// ¿Hay datos y parámetros? Sin ellos BtlAiMgr_Update se salta el lado (work->param == NULL).
    pub fn lista(&self) -> bool {
        self.d.is_some()
    }

    /// AiThink_ResetSide (btl_ai_cond.c:2301) para el personaje `chara`: lee `comun_ia.bin` y `c<chara>_ia.bin`, pone
    /// el nivel y el tipo (BtlAiMgr_SetLevel / SetType: tasas, totales y la secuencia a cero), las distancias de
    /// la acción de moverse y el kit. `m` da los radios y la distancia de cercanía de los dos.
    pub fn reiniciar(&mut self, chara: u32, m: &Mundo) {
        let azar = core::mem::replace(&mut self.azar, Azar::nuevo());
        *self = Ia::nueva();
        self.azar = azar;
        let d = match comun() {
            Some(d) => d,
            None => return,
        };
        let mut ruta = [0u8; 32];
        crate::modelo::ruta_txt(&mut ruta, chara, b"_ia.bin");
        let n = unsafe { leer(&ruta, &mut self.param) };
        if n < PARAM_IA {
            return;
        }
        self.reiniciar_con(d, m);
    }

    /// Rand_Init.
    pub fn sembrar(&mut self, s: u32) {
        self.azar.sembrar(s);
    }

    /// Lo que piensa, para `traza.txt` (combate/guion.rs): distancia, pila de acciones, paso y mando.
    #[cfg(target_os = "psp")]
    pub fn traza(&self) -> [i64; 26] {
        let e = self.pila[(self.prof - 1).clamp(0, 7) as usize];
        let p = self.ruta.pts[self.ruta.n.max(1) - 1];
        [self.dist as i64, self.prof as i64, e.id as i64, e.arg as i64, self.fase as i64, self.sflags as i64, self.mtipo as i64,
            self.modo as i64, self.atasco as i64, self.temp as i64, self.botones as i64, (self.stick[0] * 100.0) as i64,
            (self.stick[1] * 100.0) as i64, self.m.vista as i64, self.m.yo.cerca as i64, self.m.yo.en_suelo as i64,
            self.clase(self.m.yo.anim) as i64, self.cls as i64, self.regla_ult as i64, self.m.yo.rapidez as i64,
            self.ruta.n as i64, self.objetivo[0] as i64, self.objetivo[2] as i64, p[0] as i64, p[1] as i64, p[2] as i64]
    }

    fn reiniciar_con(&mut self, d: &'static Datos, m: &Mundo) {
        self.d = Some(d);
        self.m = *m;
        // BtlCharApi_GetAiType: el tipo del miembro, el de la entrada 0 de la tabla de personajes sin objeto de IA
        // (BtlMember_Init aplica los objetos con chara aún a 0, docs/known_bugs.md:12)
        self.tipo = match unsafe { *(&raw const TIPO) } {
            t @ 0..=31 => t,
            _ => d.tipo_defecto,
        };
        (self.nivel, self.de_mas) = (nivel_cpu().min(29), de_mas(nivel_cpu()));
        self.construir_tasas();
        self.construir_totales();
        self.seq_reiniciar();
        self.radios = m.yo.radio + m.rival.radio;
        self.mdist[0] = self.radios;
        let c = m.yo.espacio_cerca - m.yo.radio;
        self.mdist[1] = c;
        self.mdist[2] = c * 5.0;
        self.mdist[3] = c * 10.0;
        self.mdist[4] = c * 10.0;
        self.leer_kit();
    }

    /// AiThink_ReadKit (btl_ai_cond.c:2274): los bits del kit (condiciones 14..16) y los costes de las dos primeras
    /// técnicas en milésimas (BtlAiPick_KiTarget 2 / 3). Los costes son los de los datos aunque la ranura no sea
    /// utilizable en el port (rush / agarre): solo dan hasta dónde cargar el ki.
    fn leer_kit(&mut self) {
        let k = self.m.yo.kit;
        self.kit_bits = 0;
        for h in k.hab.iter() {
            if h.tipo == 6 {
                self.kit_bits |= 1;
            }
            if h.tipo == 7 {
                self.kit_bits |= 2;
            }
        }
        if self.kit_bits & 3 == 3 {
            self.kit_bits &= !2;
        }
        if (self.m.yo.param0 >> 7) & 1 != 0 {
            self.kit_bits |= 4;
        }
        let (a, b) = (k.tec[0].coste, k.tec[1].coste);
        self.coste_min = a.min(b) / 1000;
        self.coste_max = a.max(b) / 1000;
    }

    /// Para las pruebas: la IA con los datos ya leídos de `comun` y `param`.
    #[cfg(test)]
    pub fn probar_con(comun: &'static [u8], param: &[u8], m: &Mundo) -> Option<Ia> {
        let d: &'static Datos = std::boxed::Box::leak(std::boxed::Box::new(Datos::leer(comun)?));
        let mut ia = Ia::nueva();
        ia.param[..PARAM_IA].copy_from_slice(&param[..PARAM_IA]);
        ia.reiniciar_con(d, m);
        Some(ia)
    }

    /// BtlAiSeq_Reset (eft_det_b_c.c:11).
    pub(crate) fn seq_reiniciar(&mut self) {
        self.sflags = 0;
        self.prof = 0;
        self.fase = 0;
        self.grupo = 0;
        self.sel = 0;
        self.pila = [Entrada { id: 1, arg: 0 }; 8];
        self.saltos = 0;
    }

    /// Un cuadro de BtlAiMgr_Update para este lado (btl_ai_mgr.c:249): con el combate en Ready o Fight, la distancia
    /// entre los dos (BtlAiMgr_UpdateSight), sentido, pensar, secuencia y el mando. Devuelve (botones del juego,
    /// stick x, stick y) (BtlAi_SendInput).
    pub fn cuadro(&mut self, m: &Mundo) -> (u32, f32, f32) {
        if self.d.is_none() || !(m.estado == 2 || m.estado == 3) {
            return (0, 0.0, 0.0);
        }
        self.m = *m;
        // BtlAiMgr_UpdateSight: entre los centros (posición − media altura)
        let a = m.yo.pos;
        let b = m.rival.pos;
        let d = [a[0] - b[0], (a[1] - m.yo.altura * 0.5) - (b[1] - m.rival.altura * 0.5), a[2] - b[2]];
        self.dist = largo(d);
        // StgCol_TraceSegment entre los dos centros: bit 0 (BTLAI_SIGHT_BLOCKED); el port no tiene los ids de
        // StgCol_GetHit (bit 1)
        let ca = [a[0], a[1] - m.yo.altura * 0.5, a[2]];
        let cb = [b[0], b[1] - m.rival.altura * 0.5, b[2]];
        self.m.vista = if camino::linea_cortada(ca, cb) { 1 } else { 0 };
        self.cuadros += 1;
        // los ki blasts marcados como vistos que ya no vuelan dejan su hueco libre
        for (i, q) in m.disparos.iter().enumerate() {
            if !q.vivo {
                self.vistos &= !(1 << i);
            }
        }
        self.sentir();
        self.pensar();
        if !self.rodear() {
            self.correr_seq();
        }
        (self.botones, self.stick[0], self.stick[1])
    }

    pub(crate) fn tope(&self) -> Entrada {
        self.pila[((self.prof - 1).max(0) as usize) & 7]
    }

    // ---- lecturas de los datos
    pub(crate) fn dd(&self) -> &'static Datos {
        self.d.unwrap()
    }
    pub(crate) fn clase(&self, anim: usize) -> i32 {
        self.dd().clase(anim)
    }
    /// Byte con signo de los parámetros del personaje.
    pub(crate) fn ps8(&self, o: usize) -> i32 {
        self.param.get(o).copied().unwrap_or(0) as i8 as i32
    }
    /// Byte del perfil del aiType (sin signo / con signo).
    pub(crate) fn pu8(&self, o: usize) -> i32 {
        let d = self.dd();
        d.u8(d.perfil(self.tipo) + o) as i32
    }
    pub(crate) fn ps8p(&self, o: usize) -> i32 {
        let d = self.dd();
        d.s8(d.perfil(self.tipo) + o) as i32
    }
    pub(crate) fn esc(&self, lo: i32, hi: i32) -> i32 {
        escala(self.nivel, lo, hi)
    }
    /// Una tirada de `c` entre 100, con el azar de la IA.
    pub fn tirada(&mut self, c: i32) -> bool {
        self.azar.rango(100) < c
    }
    /// La probabilidad de una reacción, por encima del 29: le quita el 35 % o el 70 % de lo que falla.
    pub(crate) fn reaccion(&self, c: i32) -> i32 {
        if c <= 0 { c } else { c + (100 - c).max(0) * [0, 35, 70][self.de_mas] / 100 }
    }
    /// LEVEL_IDX: tablas de cinco por nivel / 6.
    pub(crate) fn nivel6(&self) -> usize {
        if self.nivel < 0 { 0 } else { ((self.nivel / 6) as usize).min(4) }
    }
}

pub(crate) fn largo(v: [f32; 3]) -> f32 {
    crate::sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2])
}

pub(crate) fn normal(v: [f32; 3]) -> [f32; 3] {
    let l = largo(v);
    if l > 0.0 { [v[0] / l, v[1] / l, v[2] / l] } else { [0.0; 3] }
}

pub(crate) fn punto(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn resta(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
