//! Modificadores de las estadísticas de un peleador (BtlStat_*, src/battle/btl_char_status.c): los niveles que suman
//! las habilidades a las estadísticas 0..3, por ranura de habilidad (0 / 1), según su tipo (BtlSkill_GetStatKind,
//! tabla de habilidades +0x66):
//!
//! - 0 `base`: se quedan (BtlStat_SetBase);
//! - 1 `temporal`: durante `tiempo` actualizaciones (BtlStat_SetTimed; BtlStat_Update los acaba);
//! - 2 `hasta_a`: hasta salir de una técnica (BtlStat_EndKind2: BtlStat_Update al dejar las acciones 0x105..0x132);
//! - 3 `hasta_b`: hasta acabar el Max Power (BtlStat_EndKind3, btl_char_action.c:843);
//! - 4 `hasta_c`: hasta acabar el gasto de ki de la habilidad 0x18 (BtlStat_EndKind4, btl_char_action.c:662).
//!
//! Además la penalización (BtlStat_SetPenalty: atributo 0x800000 de la habilidad, −10 a la estadística 2; la quita
//! llenar el ki cargando, BtlStat_ClearPenalty) que no cuenta en Max Power. BtlStat_GetMod las suma y deja el total en
//! −20..20; el HUD enseña un icono por estadística con total distinto de 0 (HudGauge_SetStatIcons).
//!
//! Con objetos Z (`objetos`), sus niveles (BtlMember.bonus) se suman después, de −20 a 80, y algunas habilidades suman a la estadística por la
//! vida perdida o por el escenario. No incluido: el modificador de un cuadro (BtlStat_SetFrameMod).
//!
//! Lo que cambian los niveles son trece cantidades (`Escalas`), cada una recta a los dos lados del nivel 0
//! (gBtlStatCurve, 0x2EE7C0 del ejecutable USA; BtlStat_EvalCurve). Las de los parámetros del personaje las aplica
//! `batalla::Params::escalar`; la de las técnicas, `Batalla::dano_tecnica`, y la del daño recibido, `Rival::dano_con`.

#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Mod {
    base: [i32; 2],
    temporal: [i32; 2],
    tiempo: [i32; 2],
    hasta_a: [i32; 2],
    hasta_b: [i32; 2],
    hasta_c: [i32; 2],
    penalizacion: [i32; 2],
}

/// Los modificadores de las 4 estadísticas (BTL_STAT_COUNT) de un peleador.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Estadisticas {
    m: [Mod; 4],
    /// Los del luchador que pelea.
    pub objetos: crate::objetos::Objetos,
    /// Vida que le falta y escenario, para las habilidades que los miran.
    vida_perdida: i32,
    escenario: u8,
}

/// gBtlStatCurve: el valor con nivel 80, 0 y −20.
const CURVA: [[f32; 3]; 13] = [
    [120000.0, 0.0, -30000.0],  // 0 ki por segundo cargando
    [8000.0, 0.0, -2000.0],     // 1 ki que vuelve solo
    [8000.0, 0.0, -2000.0],     // 2 ki que vuelve agotado
    [4000.0, 0.0, -1000.0],     // 3 barra de blast
    [3.0, 1.0, 0.5],            // 4 daño de los golpes
    [3.0, 1.0, 0.5],            // 5 ki que cuesta pararlos
    [3.0, 1.0, 0.5],            // 6 daño de los ki blasts
    [0.25, 1.0, 1.1875],        // 7 daño que se recibe
    [1.3, 1.0, 0.925],          // 8 velocidad
    [3.0, 1.0, 0.5],            // 9 daño de los Blast 2
    [3.0, 1.0, 0.5],            // 10 daño de la Ultimate
    [9.0, 1.0, 0.5],            // 11 rapidez de la carga del Max Power
    [8.0, 0.0, 0.0],            // 12 segundos de más del Max Power
];

/// BtlStat_EvalCurve.
fn curva(fila: usize, nivel: i32) -> f32 {
    let c = CURVA[fila];
    if nivel >= 0 { (c[0] - c[1]) * (nivel as f32 / 80.0) + c[1] } else { (c[2] - c[1]) * (nivel as f32 / -20.0) + c[1] }
}

/// Lo que valen las trece cantidades con los niveles de ahora. Las de ki y blast, por actualización de 30 Hz.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Escalas {
    pub ki_carga: i32,
    pub ki_regen: i32,
    pub ki_recup: i32,
    pub blast: i32,
    pub golpe: f32,
    pub guardia_ki: f32,
    pub ki_blast: f32,
    pub recibido: f32,
    pub velocidad: f32,
    pub blast2: f32,
    pub ultimate: f32,
    pub mp_carga: f32,
    pub mp_tiempo: f32,
}

impl Escalas {
    pub const NEUTRAS: Escalas = Escalas { ki_carga: 0, ki_regen: 0, ki_recup: 0, blast: 0, golpe: 1.0, guardia_ki: 1.0,
        ki_blast: 1.0, recibido: 1.0, velocidad: 1.0, blast2: 1.0, ultimate: 1.0, mp_carga: 1.0, mp_tiempo: 0.0 };
}

impl Estadisticas {
    /// BtlStat_GetLevel0..6 y las funciones de cada fila.
    pub fn escalas(&self, potenciado: bool) -> Escalas {
        // cada nivel, con la estadística que lo mueve
        const STAT: [usize; 7] = [2, 0, 1, 2, 3, 3, 3];
        let m = [0, 1, 2, 3].map(|s| self.modificador(s, potenciado));
        let n: [i32; 7] = core::array::from_fn(|i| (self.objetos.nivel[i] + m[STAT[i]]).clamp(-20, 80));
        if n == [0; 7] {
            return Escalas::NEUTRAS;
        }
        let ritmo = |fila: usize, nivel: usize| (curva(fila, n[nivel]) / 30.0) as i32;
        Escalas {
            ki_carga: ritmo(0, 0),
            ki_regen: ritmo(1, 0),
            ki_recup: ritmo(2, 0),
            blast: ritmo(3, 4),
            golpe: curva(4, n[1]),
            guardia_ki: curva(5, n[1]),
            ki_blast: curva(6, n[1]),
            recibido: curva(7, n[2]),
            velocidad: curva(8, n[3]),
            blast2: curva(9, n[5]),
            ultimate: curva(10, n[6]),
            mp_carga: curva(11, n[0]),
            mp_tiempo: curva(12, n[0]),
        }
    }

    /// Lo que miran las habilidades de los objetos en `modificador`.
    pub fn situar(&mut self, vida_perdida: i32, escenario: u8) {
        (self.vida_perdida, self.escenario) = (vida_perdida.max(0), escenario);
    }

    /// Battle_GetStage.
    pub fn escenario(&self) -> u8 {
        self.escenario
    }

    /// BtlChar_ApplyBonusRequests: otros objetos en mitad de la pelea; lo demás sigue.
    pub fn objetos_nuevos(&mut self, o: crate::objetos::Objetos) {
        self.objetos = o;
    }

    /// Entra otro del equipo o cambia de forma: los modificadores no pasan de uno a otro.
    pub fn cambiar(&mut self, objetos: crate::objetos::Objetos) {
        *self = Estadisticas { objetos, vida_perdida: self.vida_perdida, escenario: self.escenario, ..Estadisticas::nuevo() };
    }

    pub const fn nuevo() -> Self {
        const M: Mod = Mod { base: [0; 2], temporal: [0; 2], tiempo: [0; 2], hasta_a: [0; 2], hasta_b: [0; 2],
            hasta_c: [0; 2], penalizacion: [0; 2] };
        Estadisticas { m: [M; 4], objetos: crate::objetos::Objetos::NADA, vida_perdida: 0, escenario: 0 }
    }

    /// La parte de BtlSkill_Apply que toca las estadísticas: ranura `ranura` (0 / 1), tipo `tipo` (0..4), niveles de
    /// las estadísticas 0..3, `sumar` (atributo 0x100: se suman a los que ya hay) y la duración en actualizaciones.
    pub fn aplicar(&mut self, ranura: usize, tipo: i8, niveles: [i8; 4], sumar: bool, tiempo: i32) {
        let s = (ranura != 0) as usize;
        let pon = |x: &mut i32, v: i32| if sumar { *x += v } else { *x = v };
        for (m, &v) in self.m.iter_mut().zip(niveles.iter()) {
            let v = v as i32;
            match tipo {
                0 => pon(&mut m.base[s], v),
                1 => {
                    pon(&mut m.temporal[s], v);
                    m.tiempo[s] = tiempo;
                }
                2 => pon(&mut m.hasta_a[s], v),
                3 => pon(&mut m.hasta_b[s], v),
                4 => pon(&mut m.hasta_c[s], v),
                _ => {}
            }
        }
    }

    /// BtlStat_SetPenalty(chr, stat, ranura, v).
    pub fn penalizar(&mut self, stat: usize, ranura: usize, v: i32) {
        self.m[stat].penalizacion[(ranura != 0) as usize] = v;
    }

    /// BtlStat_Update: una actualización de los temporales (fuera del tiempo parado; lo decide quien llama).
    pub fn paso(&mut self) {
        for m in self.m.iter_mut() {
            for j in 0..2 {
                m.tiempo[j] -= 1;
                if m.tiempo[j] <= 0 {
                    m.tiempo[j] = 0;
                    m.temporal[j] = 0;
                }
            }
        }
    }

    /// BtlStat_EndKind2: al salir de una técnica.
    pub fn fin_tecnica(&mut self) {
        self.m.iter_mut().for_each(|m| m.hasta_a = [0; 2]);
    }

    /// BtlStat_EndKind3: al acabar el Max Power.
    pub fn fin_max_power(&mut self) {
        self.m.iter_mut().for_each(|m| m.hasta_b = [0; 2]);
    }

    /// BtlStat_EndKind4: al acabar el gasto de ki de la habilidad 0x18 (flag 0x98).
    pub fn fin_drenaje(&mut self) {
        self.m.iter_mut().for_each(|m| m.hasta_c = [0; 2]);
    }

    /// chr->slotOn[ranura] (btl_act_h_b.c:1914 / BtlStat_ClearSlotOn, btl_char_status.c:38): el modificador de la
    /// habilidad de la ranura sigue puesto. El juego lo levanta al aplicar una de tipo != 0 y lo baja al acabar el
    /// modificador de su tipo; aquí, algún modificador no fijo (tipos 1..4) de la ranura distinto de 0.
    pub fn ranura_activa(&self, ranura: usize) -> bool {
        let s = (ranura != 0) as usize;
        self.m.iter().any(|m| m.temporal[s] != 0 || m.hasta_a[s] != 0 || m.hasta_b[s] != 0 || m.hasta_c[s] != 0)
    }

    /// BtlStat_ClearPenalty.
    pub fn quitar_penalizacion(&mut self) {
        self.m.iter_mut().for_each(|m| m.penalizacion = [0; 2]);
    }

    /// BtlStat_GetMod: total de la estadística, −20..20; la penalización no cuenta
    /// en Max Power (flag 6).
    pub fn modificador(&self, stat: usize, potenciado: bool) -> i32 {
        let m = &self.m[stat];
        let mut s = 0;
        for i in 0..2 {
            s += m.base[i] + m.temporal[i] + m.hasta_a[i] + m.hasta_b[i] + m.hasta_c[i];
        }
        if !potenciado {
            s += m.penalizacion[0] + m.penalizacion[1];
        }
        (s + self.objetos.estadistica(stat, self.vida_perdida, self.escenario)).clamp(-20, 20)
    }

    /// Hud_PreUpdate (hud_a.c:381): iconos del HUD (bit i) y cuáles suben (los demás bajan). El icono 0 es la
    /// estadística 0, el 1 la 3, el 2 la 1 y el 3 la 2.
    pub fn iconos(&self, potenciado: bool) -> (u32, u32) {
        let (mut mask, mut sube) = (0, 0);
        for (i, stat) in [0, 3, 1, 2].into_iter().enumerate() {
            let v = self.modificador(stat, potenciado);
            if v != 0 {
                mask |= 1 << i;
                if v > 0 {
                    sube |= 1 << i;
                }
            }
        }
        (mask, sube)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_curva() {
        assert_eq!(Estadisticas::nuevo().escalas(false), Escalas::NEUTRAS);
        let mut e = Estadisticas::nuevo();
        e.aplicar(0, 0, [10, -20, 20, 5], false, 0);
        let s = e.escalas(false);
        assert_eq!((s.golpe, s.recibido), (1.25, 1.1875));
        assert_eq!((s.ki_carga, s.ki_regen), (1000, 66)); // 30000 / 30 y 2000 / 30
        assert!((s.velocidad - 1.075).abs() < 1e-6 && s.mp_tiempo == 2.0 && s.blast2 == 1.125);
    }

    #[test]
    fn temporal_acaba_con_su_tiempo() {
        let mut e = Estadisticas::nuevo();
        e.aplicar(0, 1, [3, 0, 0, -2], false, 3);
        assert_eq!(e.iconos(false), (0b11, 0b01));
        e.paso();
        e.paso();
        assert_eq!(e.modificador(0, false), 3);
        e.paso();
        assert_eq!(e.iconos(false), (0, 0));
    }

    #[test]
    fn sumar_y_limite() {
        let mut e = Estadisticas::nuevo();
        e.aplicar(0, 0, [15, 0, 0, 0], false, 0);
        e.aplicar(1, 0, [15, 0, 0, 0], true, 0);
        assert_eq!(e.modificador(0, false), 20);
        e.aplicar(1, 0, [1, 0, 0, 0], false, 0);
        assert_eq!(e.modificador(0, false), 16);
    }

    #[test]
    fn penalizacion_no_cuenta_en_max_power() {
        let mut e = Estadisticas::nuevo();
        e.penalizar(2, 0, -10);
        assert_eq!(e.iconos(false), (0b1000, 0));
        assert_eq!(e.iconos(true), (0, 0));
        e.quitar_penalizacion();
        assert_eq!(e.iconos(false), (0, 0));
    }

    #[test]
    fn los_hasta_acaban_con_su_condicion() {
        let mut e = Estadisticas::nuevo();
        e.aplicar(0, 2, [1, 0, 0, 0], false, 0);
        e.aplicar(0, 3, [0, 1, 0, 0], false, 0);
        e.aplicar(0, 4, [0, 0, 1, 0], false, 0);
        assert_eq!(e.iconos(false).0, 0b1101);
        e.fin_tecnica();
        assert_eq!(e.iconos(false).0, 0b1100);
        e.fin_max_power();
        assert_eq!(e.iconos(false).0, 0b1000);
        e.fin_drenaje();
        assert_eq!(e.iconos(false).0, 0);
    }
}
