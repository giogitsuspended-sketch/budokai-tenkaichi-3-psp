//! Las reglas y las opciones de un combate de las que el menú deja la elección al jugador: BattleRule (límite de tiempo y
//! locutor), BattleOption (cámara y temblor) y las de SaveData que miran el mando y el sonido.
//!
//! El reloj es el del juego: BtlClock_Tick y BtlSeq_TickClocks (src/battle/btl_seq.c:740 y 778), una vez por
//! actualización de 30 Hz mientras se pelea. Al acabarse gana quien tenga más vida en proporción a la suya
//! (BtlSeq_JudgeByHealth, btl_seq.c:1211; `health` es BtlMember_GetTeamHealthRatio × 100, btl_char_mgr.c:930).

/// gBattleTimeLimitTbl (0x1C34xx; include/battle/battle.h:182): segundos de cada opción; 0, sin límite.
pub const LIMITES: [i32; 6] = [0, 60, 90, 180, 240, 45];

/// Acciones de los cuatro botones que se pueden cambiar (SaveData.key, Docs/TRASPASO.md del menú).
pub const PELEA: u8 = 0;
pub const IMPULSO: u8 = 1;
pub const GUARDIA: u8 = 2;
pub const KI: u8 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Reglas {
    /// Índice de `LIMITES`.
    pub limite: u8,
    /// Battle_GetAnnouncer, 0..7.
    pub locutor: u8,
    /// La acción de ○, ×, □ y △.
    pub botones: [u8; 4],
    /// BattleSide_GetOptionA: distancia de la cámara (A, B o C; ChrCam_GetOffset).
    pub camara: u8,
    /// BattleSide_GetOptionB == 0: la cámara tiembla y se balancea en vuelo.
    pub temblor: bool,
    /// Snd_SetStereo(0).
    pub mono: bool,
    /// SaveData.flags & 1 == 0: las voces en japonés. De fábrica, en inglés.
    pub japones: bool,
    /// Ajustes de PSP del menú: los choques también con □ (combate/choque_boton.rs).
    pub choque_boton: bool,
}

impl Reglas {
    /// Las de fábrica (BattleSetup_DefaultOptions y Save_SetDefaults), sin límite de tiempo.
    pub const NORMAL: Reglas =
        Reglas { limite: 0, locutor: 0, botones: [GUARDIA, IMPULSO, PELEA, KI], camara: 0, temblor: true, mono: false,
            japones: false, choque_boton: false };

    /// Segundos del combate; None, sin límite (Battle_IsTimeLimitOff).
    pub fn segundos(&self) -> Option<i32> {
        LIMITES.get(self.limite as usize).copied().filter(|&s| s > 0)
    }

    /// El botón (0 ○, 1 ×, 2 □, 3 △) que hace la acción. Un reparto que no valga se queda en el de fábrica.
    pub fn boton(&self, accion: u8) -> usize {
        let vale = (0..4).all(|a| self.botones.contains(&a));
        let t = if vale { &self.botones } else { &Self::NORMAL.botones };
        t.iter().position(|&a| a == accion).unwrap_or(0)
    }
}

/// BtlClock del combate y lo que queda.
#[derive(Clone, Copy, Debug)]
pub struct Reloj {
    limite: Option<i32>,
    tics: u32,
    ms: i32,
    seg: i32,
}

impl Reloj {
    pub fn nuevo(r: &Reglas) -> Reloj {
        Reloj { limite: r.segundos(), tics: 0, ms: 0, seg: 0 }
    }

    /// Una actualización. true: se acabó el tiempo.
    pub fn paso(&mut self) -> bool {
        const MS: [i32; 3] = [34, 32, 34];
        self.ms += MS[(self.tics % 3) as usize];
        self.tics += 1;
        if self.ms >= 1000 {
            self.ms -= 1000;
            self.seg += 1;
        }
        self.limite.is_some_and(|l| self.seg >= l)
    }

    /// BtlSeq_GetTimeLeft: los segundos que quedan; -1 sin límite.
    pub fn queda(&self) -> i32 {
        self.limite.map_or(-1, |l| (l - self.seg).max(0))
    }

    /// Para las pruebas contra la PS2: empieza con `queda` segundos por delante.
    pub fn poner(&mut self, queda: i32) {
        if let Some(l) = self.limite {
            (self.seg, self.ms) = ((l - queda).max(0), 0);
        }
    }
}

/// BtlSeq_JudgeByHealth: quién gana (0 el jugador, 1 el rival) con esta vida, en tanto por uno. Con la misma, quien dio el
/// primer golpe (el suceso 0x3C, BtlChar_RaiseFirstClash) y, si no lo hubo, empate por tiempo (`empate`) o a suertes.
pub fn juzgar(vida: [f32; 2], primero: Option<usize>, empate: bool, azar: bool) -> Option<usize> {
    if vida[0] != vida[1] {
        return Some((vida[0] < vida[1]) as usize);
    }
    match primero {
        Some(l) => Some(l),
        None if empate => None,
        None => Some(!azar as usize),
    }
}

/// Quién golpeó primero en este combate: el que pega cuando a uno de los dos le baja la vida por primera vez.
#[derive(Clone, Copy, Debug, Default)]
pub struct Primero {
    antes: Option<[i32; 2]>,
    pub lado: Option<usize>,
}

impl Primero {
    /// `vida`: la del jugador y la del rival en este paso.
    pub fn paso(&mut self, vida: [i32; 2]) {
        if let (Some(a), None) = (self.antes, self.lado) {
            // el juego mira primero los golpes del luchador 0
            self.lado = if vida[1] < a[1] { Some(0) } else if vida[0] < a[0] { Some(1) } else { None };
        }
        self.antes = Some(vida);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_reloj_cuenta_segundos_de_30_actualizaciones() {
        let mut r = Reloj::nuevo(&Reglas { limite: 1, ..Reglas::NORMAL });
        assert_eq!(r.queda(), 60);
        // 34 + 32 + 34 ms cada tres actualizaciones: 100 ms, y 1 s cada 30
        for n in 1..=1799 {
            assert!(!r.paso(), "actualización {n}");
            assert_eq!(r.queda(), 60 - n / 30, "actualización {n}");
        }
        assert!(r.paso());
        assert_eq!(r.queda(), 0);
    }

    #[test]
    fn sin_limite_no_acaba() {
        let mut r = Reloj::nuevo(&Reglas::NORMAL);
        assert!((0..20_000).all(|_| !r.paso()));
        assert_eq!(r.queda(), -1);
    }

    /// Las seis grabaciones de t58 (PS2, 24-12-2026): Goku con 40000 de vida máxima y Gohan con 30000.
    #[test]
    fn gana_la_vida_en_proporcion() {
        let gana = |g: f32, h: f32| juzgar([g / 40000.0, h / 30000.0], None, true, false);
        assert_eq!(gana(40000.0, 10000.0), Some(0));
        assert_eq!(gana(10000.0, 30000.0), Some(1));
        assert_eq!(gana(20000.0, 20000.0), Some(1)); // 50 % contra 67 %
        assert_eq!(gana(40000.0, 30000.0), None);
        assert_eq!(gana(30000.0, 30000.0), Some(1));
        assert_eq!(gana(30000.0, 22500.0), None);
    }

    #[test]
    fn con_la_misma_vida_decide_el_primer_golpe() {
        let mut p = Primero::default();
        p.paso([100, 100]);
        assert_eq!(p.lado, None);
        p.paso([90, 100]);
        p.paso([90, 50]);
        assert_eq!(p.lado, Some(1));
        assert_eq!(juzgar([0.0, 0.0], p.lado, false, true), Some(1));
        assert_eq!(juzgar([0.0, 0.0], None, false, true), Some(0));
        assert_eq!(juzgar([0.0, 0.0], None, false, false), Some(1));
    }

    #[test]
    fn los_botones_cambiados() {
        let r = Reglas { botones: [PELEA, KI, GUARDIA, IMPULSO], ..Reglas::NORMAL };
        assert_eq!([PELEA, IMPULSO, GUARDIA, KI].map(|a| r.boton(a)), [0, 3, 2, 1]);
        let malo = Reglas { botones: [0, 0, 1, 2], ..Reglas::NORMAL };
        assert_eq!([PELEA, IMPULSO, GUARDIA, KI].map(|a| malo.boton(a)), [2, 1, 0, 3]);
    }
}
