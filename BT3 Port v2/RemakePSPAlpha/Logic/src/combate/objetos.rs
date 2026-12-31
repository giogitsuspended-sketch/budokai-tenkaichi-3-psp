//! Los objetos Z (Z-Items) de un luchador: lo que suman y lo que permiten.
//!
//! El menú (MenuPSP) ya hace la cuenta del juego con los siete que lleva cada uno (BattleSetup): los niveles de sus estadísticas
//! (BattleMember.bonus, +0x24) y sus habilidades (BattleMember.ability, +0x48: 128 bits, el «o» de las de cada objeto). Aquí está lo
//! que hace cada habilidad, con el número del juego (BtlMember_HasAbility, src/battle/btl_char_member.c:730). Las que cambian
//! los parámetros del personaje las aplica `batalla::Params::recalcular`; las demás, quien hace la cuenta.
//!
//! El color del aura (0x4D..0x56 y 0x74: `aura`) lo pone main.rs en el aura y en el resplandor.
//! Escrito por Claude para mofazz.

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Objetos {
    pub hab: [u32; 4],
    /// Los de BtlStat_GetLevel0..6: 0 ki, 1 golpes y ki blasts, 2 defensa, 3 velocidad, 4 blast, 5 Blast 2 y 6 Ultimate.
    pub nivel: [i32; 8],
}

impl Objetos {
    pub const NADA: Objetos = Objetos { hab: [0; 4], nivel: [0; 8] };

    pub fn tiene(&self, n: u32) -> bool {
        self.hab[(n >> 5) as usize & 3] >> (n & 31) & 1 != 0
    }

    /// BtlChar_OnModelLoaded, una fusión: los niveles se suman (de −20 a 40) y las habilidades se juntan.
    pub fn unir(&self, o: &Objetos) -> Objetos {
        let mut r = *self;
        for (a, b) in r.nivel.iter_mut().zip(&o.nivel) {
            *a = (*a + b).clamp(-20, 40);
        }
        for (a, b) in r.hab.iter_mut().zip(&o.hab) {
            *a |= b;
        }
        r
    }

    /// Lo de la primera que tenga de la lista; `si_no` sin ninguna.
    fn primera<T: Copy>(&self, de: &[(u32, T)], si_no: T) -> T {
        de.iter().find(|x| self.tiene(x.0)).map_or(si_no, |x| x.1)
    }

    /// Para probar: `1c,4,0x57` son habilidades en hexadecimal; `n0=20`, un nivel.
    pub fn leer(texto: &str) -> Option<Objetos> {
        let mut o = Objetos::NADA;
        for x in texto.split(',').map(str::trim).filter(|x| !x.is_empty()) {
            if let Some((a, b)) = x.split_once('=') {
                let i: usize = a.trim().strip_prefix('n')?.parse().ok()?;
                *o.nivel.get_mut(i)? = b.trim().parse().ok()?;
            } else {
                let n = u32::from_str_radix(x.trim_start_matches("0x"), 16).ok().filter(|&n| n < 128)?;
                o.hab[(n >> 5) as usize] |= 1 << (n & 31);
            }
        }
        Some(o)
    }

    // ---- al empezar (BtlMember_LoadParams, btl_char_member.c:125)

    pub fn vida_max(&self, v: i32) -> i32 {
        let mas = self.primera(&[(100, 30000), (99, 20000), (98, 10000)], 0);
        let menos = self.primera(&[(103, 30000), (102, 20000), (101, 10000)], 0);
        (v + mas - menos).max(10000)
    }

    pub fn ki_inicial(&self, ki: f32) -> f32 {
        if self.tiene(0x18) {
            0.0
        } else if self.tiene(0x19) {
            100000.0
        } else {
            (ki + self.primera(&[(0x17, 40000.0), (0x16, 20000.0)], 0.0)).min(100000.0)
        }
    }

    /// Empieza con las barras de Blast llenas.
    pub fn blast_lleno(&self) -> bool {
        self.tiene(0x1A)
    }

    // ---- golpes (btl_tech_a.c)

    /// BtlAtk_ApplyAbilities: daño del registro `id`.
    pub fn golpe(&self, id: usize, mut v: i32) -> i32 {
        for (de, n, mas, menos) in [(0usize, 10usize, 4, 5), (0x13, 15, 6, 7)] {
            if id.wrapping_sub(de) < n {
                if self.tiene(mas) {
                    v += v / 10;
                }
                if self.tiene(menos) {
                    v -= v / 10;
                }
            }
        }
        if matches!(id, 0x55 | 0x56) {
            if self.tiene(8) {
                v *= 2;
            }
            if self.tiene(9) {
                v -= v / 2;
            }
        }
        v
    }

    /// BtlAtk_GetKiGain: el ki que da cada golpe.
    pub fn ki_por_golpe(&self, v: i32) -> i32 {
        if self.tiene(0x6E) { v + v / 2 } else if self.tiene(0x20) { v + v / 4 } else { v }
    }

    /// BtlAtk_GetGuardKiCost: el ki que paga quien para sus golpes.
    pub fn ki_de_parar(&self, v: i32) -> i32 {
        if self.tiene(0x44) { v * 2 } else if self.tiene(0x6D) { v + v / 2 } else { v }
    }

    /// BtlAtk_GetGuardKindA..C con el defensor que lleva la 0x40: el resultado 1 pasa a 0 (en B y C, solo los ataques 0x13..0x21).
    pub fn guardia(&self, r: i8, id: usize, a: bool) -> i8 {
        if r == 1 && self.tiene(0x40) && (a || id.wrapping_sub(0x13) < 15) { 0 } else { r }
    }

    // ---- ki blasts (btl_tech_b.c:210)

    pub fn kb_dano(&self, mut v: i32) -> i32 {
        if self.tiene(0xA) {
            v += v / 2;
        }
        if self.tiene(0xB) {
            v /= 2;
        }
        v
    }

    pub fn kb_velocidad(&self, tipo: usize, v: f32) -> f32 {
        if matches!(tipo, 0 | 4 | 8) { v * self.primera(&[(0xE, 1.6), (0xD, 1.4), (0xC, 1.2)], 1.0) } else { v }
    }

    pub fn kb_ki(&self, mut v: i32) -> i32 {
        if self.tiene(0x2A) {
            v *= 2;
        }
        if self.tiene(0x29) {
            v /= 2;
        }
        v
    }

    /// BtlKiBlast_MapReact y MapReactS800: las reacciones de los cargados, si el registro es de clase 0 o 1.
    pub fn kb_reacciones(&self, tipo: usize, clase: u8) -> Option<(i8, i8)> {
        let carga = tipo as i8 % 4;
        (self.tiene(0x4B) && clase < 2 && tipo < 12 && carga != 0).then_some((0x16 + carga, 0x19 + carga))
    }

    /// BtlParam_GetCount80: los ki blasts normales que puede haber a la vez.
    pub fn kb_limite(&self, v: i32) -> i32 {
        (v - self.primera(&[(0x11, 3), (0x10, 2), (0xF, 1)], 0)).max(1)
    }

    // ---- barras, por actualización (btl_tech_a.c:1300 y 1640)

    /// BtlParam_ScaleKiCharge.
    pub fn ki_carga(&self, v: i32) -> i32 {
        let v = v * self.primera(&[(0x31, 4), (0x30, 6), (0x2F, 8)], 10) / 10;
        if self.tiene(0x75) { v * 125 / 100 } else { v }
    }

    /// BtlParam_GetKiRegenLimit.
    pub fn ki_regen_lim(&self, v: i32) -> i32 {
        (v + self.primera(&[(0x2E, 60000), (0x2D, 40000), (0x2C, 20000)], 0)).min(100000)
    }

    /// BtlParam_GetKiRecoverRate.
    pub fn ki_recup(&self, v: i32) -> i32 {
        if self.tiene(0x3C) { v * 2 } else { v }
    }

    /// BtlParam_GetBlastGainRate.
    pub fn blast(&self, mut v: i32) -> i32 {
        if self.tiene(0x32) {
            v = v * 12 / 10;
        }
        if self.tiene(0x1A) {
            v /= 2;
        }
        if self.tiene(0x33) {
            v = v * 8 / 10;
        }
        v
    }

    /// BtlParam_GetGauge99CTime: segundos en llenar el medidor del relevo.
    pub fn relevo_s(&self, mut v: f32) -> f32 {
        if self.tiene(0x34) {
            v /= 1.2;
        }
        if self.tiene(0x1B) { v * 2.0 } else if self.tiene(0x35) { v / 0.8 } else { v }
    }

    /// Lo que se vacía de la barra de Max Power (BtlAct_UpdateGauges, sin los flags 0xBC y 0xBD).
    pub fn max_power(&self, v: i32) -> i32 {
        if self.tiene(0x42) { v * 2 } else if self.tiene(0x41) { v * 2 / 3 } else { v }
    }

    /// Una vez por segundo: ki (solo con una animación que lo recupera, sin estar agotado) y vida.
    pub fn cada_segundo(&self, agua: bool) -> (i32, i32) {
        let ki = self.primera(&[(0x78, 20000), (0x1F, 900), (0x1E, 600)], 0) + if self.tiene(0x57) { 300 } else { 0 }
            + if agua && self.tiene(0x5C) { 900 } else { 0 };
        let vida = self.primera(&[(0x1D, 100), (0x1C, 50)], 0) + if agua && self.tiene(0x5C) { 100 } else { 0 };
        (ki, vida)
    }

    /// El que espera en el equipo, una vez por segundo: de más en vida (0x5F) y en ki (0x60).
    pub fn en_reserva(&self) -> (i32, i32) {
        (if self.tiene(0x5F) { 200 } else { 0 }, if self.tiene(0x60) { 2000 } else { 0 })
    }

    // ---- lo que cuesta cada cosa

    /// BtlMoveParam_GetKiCost: los dashes 0..2 y el circular 3, por actualización.
    pub fn ki_de_moverse(&self, n: usize, v: i32) -> i32 {
        match n {
            0..=2 if self.tiene(0x26) => 0,
            0..=2 if self.tiene(0x25) => v / 2,
            3 if self.tiene(0x27) => v / 2,
            _ => v,
        }
    }

    /// BtlParam_GetAmountA: el paso de desvanecimiento.
    pub fn ki_desvanecer(&self) -> f32 {
        self.primera(&[(0x24, 0.0), (0x23, 5000.0)], 10000.0)
    }

    /// BtlParam_GetAmountB: aparecer detrás del rival.
    pub fn ki_detras(&self) -> f32 {
        self.primera(&[(0x24, 0.0), (0x23, 10000.0)], 20000.0)
    }

    /// Persecuciones seguidas de más: dash dirigido y ataques desvanecidos (BtlChar_BeginFrame, btl_char_mgr.c:1026).
    pub fn persecuciones(&self) -> (i32, i32) {
        (self.primera(&[(1, 2), (0, 1)], 0), self.primera(&[(3, 2), (2, 1)], 0))
    }

    // ---- daño que se recibe (BtlMember_Damage, btl_char_member.c:355); `atacante`: los del otro

    /// La parte del daño de un combo de `golpes`, en tanto por ciento.
    pub fn combo(atacante: &Objetos, golpes: i32) -> i32 {
        let n = golpes - 4;
        if n <= 0 {
            100
        } else if atacante.tiene(0x5D) {
            (100 - n * 2).max(70)
        } else {
            (100 - n * 3).max(50)
        }
    }

    /// Lo que quita un drenaje (BTL_DMG_DRAIN).
    pub fn drenaje(&self, v: i32) -> i32 {
        if self.tiene(0x3F) { 0 } else if self.tiene(0x3E) { v / 2 } else { v }
    }

    /// Niveles de «no se inmuta»: los de los golpes (0x46) o los de los ki blasts (0x45), menos los que quita el atacante.
    pub fn aguante(&self, ki_blast: bool, atacante: &Objetos, su_max_power: bool) -> i32 {
        self.tiene(if ki_blast { 0x45 } else { 0x46 }) as i32
            - (atacante.tiene(0x47) || atacante.tiene(0x70) && su_max_power) as i32
    }

    /// Lo que dura la parálisis de una habilidad (BtlColl_HitBySkill, btl_char_coll_b.c:753).
    pub fn paralisis(&self, atacante: &Objetos, v: i32) -> i32 {
        let v = if self.tiene(0x3A) { v / 2 } else { v };
        if atacante.tiene(0x3B) { v + v / 2 } else { v }
    }

    // ---- choques

    /// La cuenta sola del choque de golpes (BtlAct_ClashBlowsHandler, btl_act_e.c:1366) en la actualización `t`: cada cuántas suma
    /// una, y si hoy toca otra de más.
    pub fn choque_golpes(&self, t: i32, pulsa: bool) -> i32 {
        let cada = self.primera(&[(0x6A, 28), (0x69, 8), (0x68, 5)], 4);
        let mas = self.primera(&[(0x14, 5), (0x13, 11), (0x12, 17)], 0);
        (pulsa || t % cada == 0) as i32 + (mas > 0 && t % mas == 0) as i32
    }

    /// Fuerza con la que empieza el choque de rayos (btl_act_f.c:2989).
    pub fn choque_rayos(&self) -> i32 {
        self.primera(&[(0x14, 10), (0x13, 6), (0x12, 3)], 0) - self.primera(&[(0x6A, 10), (0x69, 6), (0x68, 3)], 0)
    }

    // ---- técnicas

    /// Lo último de BtlSuper_GetDamage (btl_tech_b.c:1363): `golpes`, los de la técnica.
    pub fn dano_tecnica(&self, ranura: usize, golpes: i32, mut d: i32) -> i32 {
        if ranura == 4 && self.tiene(0x6F) {
            d += d / 5;
            d += (10 - d.rem_euclid(10)) % 10;
        }
        if self.tiene(0x77) {
            d = 999999 / golpes.max(1);
        }
        d
    }

    /// BtlParam_GetUnkC7Scale: la maldad del personaje (+0xC7, en tanto por uno), de la que depende el daño de la 0x2D5 (Devilman).
    pub fn maldad(&self, mut v: f32) -> f32 {
        if self.tiene(0x48) {
            v *= 0.5;
        }
        if self.tiene(0x49) {
            v *= 1.5;
        }
        v
    }

    /// BtlParam_GetAuraKind.
    pub fn aura(&self, v: i32) -> i32 {
        const ORDEN: [u32; 11] = [0x4D, 0x4E, 0x4F, 0x50, 0x51, 0x52, 0x53, 0x74, 0x54, 0x55, 0x56];
        ORDEN.iter().position(|&n| self.tiene(n)).map_or(v, |i| i as i32)
    }

    /// BtlMember_HasAnyListedAbility: one of the items that change the aura. Those who have none of their own (androids, machines, Hercule: flag 0x10 of
    /// their parameters) have it with them.
    pub fn da_aura(&self) -> bool {
        self.aura(-1) >= 0
    }

    /// BtlStat_GetMod (btl_char_status.c:225): los niveles que da la vida perdida y el escenario a la estadística `stat`.
    pub fn estadistica(&self, stat: usize, vida_perdida: i32, escenario: u8) -> i32 {
        let mut s = 0;
        if self.tiene([0x58, 0x71, 0x72, 0x73][stat & 3]) {
            s += vida_perdida / 10000 * 3;
        }
        s + match escenario {
            2 | 3 => if self.tiene(0x59) { 15 } else { 0 },
            7 | 8 | 13 | 16 | 18 | 34 => if self.tiene(0x5B) { 10 } else { 0 },
            _ => if self.tiene(0x5A) { 5 } else { 0 },
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn la_maldad_con_sus_dos_objetos() {
        let m = |t: &str| (Objetos::leer(t).unwrap().maldad(0.8) * 100.0 + 0.5) as i32;
        assert_eq!((m(""), m("48"), m("49"), m("48,49")), (80, 40, 120, 60));
    }

    use super::*;

    fn con(t: &str) -> Objetos {
        Objetos::leer(t).unwrap()
    }

    #[test]
    fn se_leen() {
        let o = con("1c, 0x57, 64,n3=-12");
        assert!(o.tiene(0x1C) && o.tiene(0x57) && o.tiene(100) && !o.tiene(0x1D));
        assert_eq!(o.nivel[3], -12);
        assert_eq!(Objetos::leer("80"), None);
        assert_eq!(Objetos::leer(""), Some(Objetos::NADA));
    }

    #[test]
    fn sin_nada_nada_cambia() {
        let o = Objetos::NADA;
        assert_eq!((o.golpe(5, 330), o.kb_dano(220), o.kb_ki(2280), o.ki_carga(850), o.blast(210), o.vida_max(40000)),
            (330, 220, 2280, 850, 210, 40000));
        assert_eq!((o.ki_desvanecer(), o.ki_detras(), o.relevo_s(40.0), o.max_power(55)), (10000.0, 20000.0, 40.0, 55));
        assert_eq!((o.cada_segundo(true), o.persecuciones(), o.choque_rayos(), Objetos::combo(&o, 8)), ((0, 0), (0, 0), 0, 88));
        assert_eq!((0..8).map(|t| o.choque_golpes(t, false)).sum::<i32>(), 2);
        assert_eq!(o.estadistica(0, 30000, 0), 0);
    }

    #[test]
    fn golpes_y_ki_blasts() {
        assert_eq!((con("4").golpe(9, 330), con("5").golpe(9, 330), con("4").golpe(10, 330)), (363, 297, 330));
        assert_eq!((con("6").golpe(0x21, 100), con("6").golpe(0x22, 100), con("8").golpe(0x55, 100), con("9").golpe(0x56, 101)), (110, 100, 200, 51));
        assert_eq!((con("a").kb_dano(220), con("a,b").kb_dano(220), con("2a,29").kb_ki(2280)), (330, 165, 2280));
        assert_eq!(con("4b").kb_reacciones(5, 1), Some((0x17, 0x1A)));
        assert_eq!((con("4b").kb_reacciones(4, 0), con("4b").kb_reacciones(11, 1), con("4b").kb_reacciones(3, 2)), (None, Some((0x19, 0x1C)), None));
        assert_eq!((con("e").kb_velocidad(4, 100.0), con("e").kb_velocidad(5, 100.0)), (160.0, 100.0));
    }

    #[test]
    fn barras_y_vida() {
        assert_eq!((con("62").vida_max(40000), con("67").vida_max(30000)), (50000, 10000));
        assert_eq!((con("18").ki_inicial(40000.0), con("17").ki_inicial(70000.0)), (0.0, 100000.0));
        assert_eq!((con("31,75").ki_carga(1000), con("2e").ki_regen_lim(60000), con("1a,32").blast(200)), (500, 100000, 120));
        assert_eq!((con("1f,57").cada_segundo(false), con("5c").cada_segundo(true)), ((1200, 0), (900, 100)));
    }

    #[test]
    fn dano_y_choques() {
        assert_eq!((Objetos::combo(&con("5d"), 10), Objetos::combo(&con("5d"), 40), Objetos::combo(&Objetos::NADA, 40)), (88, 70, 50));
        assert_eq!((con("46").aguante(false, &Objetos::NADA, false), Objetos::NADA.aguante(true, &con("70"), true), Objetos::NADA.aguante(true, &con("70"), false)), (1, -1, 0));
        assert_eq!((con("3a").paralisis(&con("3b"), 100), con("14").choque_rayos(), con("6a,12").choque_rayos()), (75, 10, -7));
        assert_eq!((con("6f").dano_tecnica(4, 1, 15010), con("6f").dano_tecnica(3, 1, 9000), con("77").dano_tecnica(2, 3, 5)), (18020, 9000, 333333));
        assert_eq!((con("58").estadistica(0, 25000, 0), con("58").estadistica(1, 25000, 0), con("59").estadistica(2, 0, 3)), (6, 0, 15));
    }
}
