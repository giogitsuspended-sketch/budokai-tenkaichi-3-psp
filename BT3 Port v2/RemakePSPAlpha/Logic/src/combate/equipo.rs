//! Los miembros de un equipo (src/battle/btl_char_member.c): quién pelea, a quién traería el relevo, el medidor que hay que
//! tener lleno para pedirlo y las barras de los que esperan. El que pelea lleva las suyas en su batalla (`batalla.rs`,
//! `rival.rs`); al irse se guardan aquí. El relevo en sí, sus acciones, está en `relevo.rs`.

use crate::objetos::Objetos;

/// BTL_MEMBER_SLOTS.
pub const MAX: usize = 5;
/// El medidor lleno.
pub const LLENO: i32 = 100000;

/// Un miembro: quién es (índices de `modelo::personajes`) y sus barras mientras no pelea.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Miembro {
    pub personaje: usize,
    pub forma: usize,
    pub traje: usize,
    pub danado: bool,
    /// Nivel de la consola (BattleMember.cpuLevel).
    pub nivel: i32,
    pub salud: i32,
    pub salud_max: i32,
    pub ki: f32,
    pub blast: i32,
    /// Las veces que ha hecho la burla (+0xA0 del miembro): una cada uno por pelea.
    pub burlas: i32,
    /// Se ha fusionado con otro (BtlMember.present = 0): ya no está.
    pub ausente: bool,
    /// Es una fusión (gauge.fused): sus objetos y los del otro, y la vida máxima que no cambia con la forma.
    pub fusion: Option<Objetos>,
}

#[derive(Clone, Copy, Debug)]
pub struct Equipo {
    pub m: [Miembro; MAX],
    pub n: usize,
    pub activo: usize,
    destino: usize,
    /// Luchador +0x99C.
    pub medidor: i32,
    /// Los que van entrando son los de la cola del modo 3 (combate/cola.rs): se relevan al caer, pero no son un equipo.
    pub cola: bool,
}

impl Equipo {
    pub const NADIE: Equipo = Equipo {
        m: [Miembro { personaje: 0, forma: 0, traje: 0, danado: false, nivel: 0, salud: 0, salud_max: 0, ki: 0.0, blast: 0, burlas: 0,
            ausente: false, fusion: None };
            MAX],
        n: 0,
        activo: 0,
        destino: 0,
        medidor: 0,
        cola: false,
    };

    pub fn nuevo(m: &[Miembro]) -> Equipo {
        let mut e = Equipo::NADIE;
        e.n = m.len().min(MAX);
        e.m[..e.n].copy_from_slice(&m[..e.n]);
        e
    }

    /// ¿Hay más de uno? (BattleSide +0x200: sin equipo, el medidor no se mueve y el panel no sale.)
    pub fn hay(&self) -> bool {
        self.n > 1 && !self.cola
    }

    /// ¿Puede entrar otro cuando caiga el que pelea?
    pub fn varios(&self) -> bool {
        self.n > 1 || self.cola
    }

    /// Los demás, para las fusiones (`formas::cambios_de`): su personaje de ahora, su traje y si viven.
    pub fn socios(&self, chara: impl Fn(usize, usize) -> u32) -> [crate::batalla::Socio; MAX] {
        core::array::from_fn(|i| {
            let m = &self.m[i];
            (i < self.n && i != self.activo && !m.ausente).then(|| (chara(m.personaje, m.forma), m.traje as u8, m.salud > 0))
        })
    }

    /// Lo que la IA mira de su equipo; `puede`, BtlAct_CanSwitch.
    pub fn para_la_ia(&mut self, puede: bool) -> crate::ia::Reserva {
        let por = |v: f32, max: f32| if v > 0.0 && max > 0.0 { ((v / max * 100.0) as i32).max(1) } else { 0 };
        crate::ia::Reserva {
            activo: self.activo,
            n: self.n,
            m: core::array::from_fn(|i| (por(self.m[i].salud as f32, self.m[i].salud_max as f32), por(self.m[i].ki, 100000.0))),
            puede,
            destino: self.destino() as i32,
        }
    }

    /// BtlMember_CountAlive.
    pub fn vivos(&self) -> usize {
        self.m[..self.n].iter().filter(|m| m.salud > 0).count()
    }

    /// Los que esperan (HudTeam_SetReserveCount).
    pub fn reserva(&self) -> usize {
        self.vivos().saturating_sub(1)
    }

    fn vale(&self, i: usize) -> bool {
        i != self.activo && self.m[i].salud > 0
    }

    /// BtlMember_GetSwitchTarget: a quién traería el relevo.
    pub fn destino(&mut self) -> usize {
        if !self.vale(self.destino) {
            self.siguiente();
        }
        self.destino
    }

    /// BtlMember_SetSwitchTarget.
    pub fn elegir(&mut self, i: usize) -> bool {
        let si = i < self.n && self.vale(i);
        if si {
            self.destino = i;
        }
        si
    }

    /// BtlMember_NextSwitchTarget.
    pub fn siguiente(&mut self) {
        if let Some(i) = (1..=self.n).map(|k| (self.destino + k) % self.n).find(|&i| self.vale(i)) {
            self.destino = i;
        }
    }

    /// BtlMember_PrevSwitchTarget.
    pub fn anterior(&mut self) {
        if let Some(i) = (0..self.n).rev().map(|k| (self.destino + k) % self.n).find(|&i| self.vale(i)) {
            self.destino = i;
        }
    }

    /// Una actualización del medidor (BtlAct_UpdateGauges): lleno en `segundos` (BtlParam_GetGauge99CTime, parámetro +0x64).
    pub fn cargar(&mut self, segundos: f32) {
        if self.hay() && segundos > 0.0 {
            self.medidor = (self.medidor + (LLENO as f32 / (segundos * 30.0)) as i32).min(LLENO);
        }
    }

    /// Una vez por segundo (btl_char_action.c:936), los que esperan: 100 de vida sin pasar de la barra en la que están y 1000 de ki, y más
    /// con las habilidades 0x5F y 0x60.
    pub fn descansar(&mut self, objetos: &[Objetos; MAX]) {
        for i in (0..self.n).filter(|&i| i != self.activo) {
            let (m, (vida, ki)) = (&mut self.m[i], objetos[i].en_reserva());
            if m.salud > 0 {
                let tope = (m.salud + 9999) / 10000 * 10000;
                m.salud = (m.salud + 100 + vida).min(tope);
                m.ki = (m.ki + (1000 + ki) as f32).min(100000.0);
            }
        }
    }

    /// BtlAct_CanSwitch: con el medidor lleno (menos al caer uno) y dos vivos.
    pub fn puede(&self) -> bool {
        self.medidor >= LLENO && self.vivos() >= 2
    }

    /// BtlChar_OnModelLoaded (acciones 0xF3..0xF8): pelea `i`, el destino se busca otra vez y el medidor se vacía.
    pub fn entra(&mut self, i: usize) {
        self.activo = i;
        self.destino();
        self.medidor = 0;
    }

    /// El relevo: se guarda cómo queda el que se va y entra `i`. Devuelve el que entra.
    #[inline(never)]
    pub fn releva(&mut self, i: usize, (forma, traje, danado): (usize, usize, bool), (salud, salud_max): (i32, i32), (ki, blast, burlas): (f32, i32, i32)) -> Miembro {
        let a = self.activo;
        self.m[a] = Miembro { forma, traje, danado, salud: salud.max(0), salud_max, ki, blast, burlas, ..self.m[a] };
        self.entra(i);
        self.m[i]
    }

    /// BtlMember_GetTeamHealthRatio: la vida de todos entre la de todos.
    pub fn vida(&self) -> f32 {
        let (s, t) = self.m[..self.n].iter().fold((0i64, 0i64), |a, m| (a.0 + m.salud.max(0) as i64, a.1 + m.salud_max as i64));
        s as f32 / t.max(1) as f32
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn de(salud: &[i32]) -> Equipo {
        let m: Vec<Miembro> =
            salud.iter().enumerate().map(|(i, &s)| Miembro { personaje: i, salud: s, salud_max: 100, ..Default::default() }).collect();
        Equipo::nuevo(&m)
    }

    #[test]
    fn el_destino_se_salta_al_que_pelea_y_a_los_caidos() {
        let mut e = de(&[100, 0, 100, 100, 0]);
        assert_eq!((e.vivos(), e.reserva(), e.destino()), (3, 2, 2));
        e.siguiente();
        assert_eq!(e.destino(), 3);
        e.siguiente();
        assert_eq!(e.destino(), 2);
        e.anterior();
        assert_eq!(e.destino(), 3);
        e.entra(3);
        assert_eq!((e.activo, e.destino()), (3, 0));
        e.m[0].salud = 0;
        assert_eq!(e.destino(), 2);
        // queda uno solo: sin relevo
        e.m[2].salud = 0;
        e.medidor = LLENO;
        assert!(!e.puede() && e.reserva() == 0);
        assert_eq!(e.destino(), 2);
    }

    #[test]
    fn el_medidor_se_llena_en_su_tiempo() {
        let mut e = de(&[100, 100]);
        for n in 1..=1200 {
            e.cargar(40.0);
            assert_eq!(e.puede(), e.medidor >= LLENO, "{n}");
        }
        // 100000 / 1200 = 83 (truncado) por actualización
        assert_eq!(e.medidor, 83 * 1200);
        for _ in 0..5 {
            e.cargar(40.0);
        }
        assert!(e.puede());
        e.entra(1);
        assert_eq!(e.medidor, 0);
        let mut solo = de(&[100]);
        solo.cargar(1.0);
        assert_eq!(solo.medidor, 0);
    }

    #[test]
    fn la_vida_es_la_de_todos() {
        assert_eq!(de(&[100, 0, 50, 50]).vida(), 0.5);
    }
}
