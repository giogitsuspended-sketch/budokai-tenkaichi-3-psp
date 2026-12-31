//! Lo que pasa en la pelea, para quien lo cuenta después: los sucesos (BtlEvent_Raise y BtlChar_RaiseEvents), que son los disparadores de los
//! guiones de la historia (`guia.rs`) y, al acabar, el resumen con el que el menú da los puntos y los rangos (BattleResult_CollectEvents), y
//! el combo más largo y el de más daño.

use crate::batalla::{Accion, Batalla};
use crate::cpu::Cpu;
use crate::rival::{RAccion, Rival};

/// Los de esta actualización, y los de toda la pelea (BattleEventSet: `now` y `held`).
static mut SUCESOS: [u128; 2] = [0; 2];
static mut TODOS: [u128; 2] = [0; 2];
/// Ha dado un golpe cuerpo a cuerpo desde la última actualización.
static mut GOLPEA: [bool; 2] = [false; 2];
/// La ranura de la técnica que ha hecho daño desde la última actualización.
static mut TECNICA: [Option<u8>; 2] = [None; 2];
/// El último ataque que ha dado el jugador, para las lecciones (`practica::Hecho`).
static mut ULTIMO: Option<usize> = None;
/// `BattleResult.frames`: los rivales que ha derribado el jugador.
static mut CAIDOS: u32 = 0;
/// `BattleResult.unk1C` (el daño del combo que más quitó) y `unk24` (los golpes del más largo), de cada uno.
static mut COMBOS: [(i32, i32); 2] = [(0, 0); 2];

/// BtlEvent_Reset y BattleResult_Clear.
pub fn empezar() {
    unsafe {
        (SUCESOS, TODOS, GOLPEA, TECNICA) = ([0; 2], [0; 2], [false; 2], [None; 2]);
        (ULTIMO, CAIDOS, COMBOS) = (None, 0, [(0, 0); 2]);
    }
}

/// Los de esta actualización, que se apuntan entre los de toda la pelea (BtlEvent_Update).
pub fn recoger() -> [u128; 2] {
    unsafe {
        let s = core::mem::take(&mut *(&raw mut SUCESOS));
        for l in 0..2 {
            (*(&raw mut TODOS))[l] |= s[l];
        }
        s
    }
}

pub fn todos() -> [u128; 2] {
    unsafe { *(&raw const TODOS) }
}

pub fn caidos() -> u32 {
    unsafe { CAIDOS }
}

/// (daño, golpes) de cada uno.
pub fn combos() -> [(i32, i32); 2] {
    unsafe { *(&raw const COMBOS) }
}

pub fn ultimo_golpe() -> Option<usize> {
    unsafe { core::mem::take(&mut *(&raw mut ULTIMO)) }
}

/// BattleResult_CollectEvents. `equipo`: cuántos llevaba el jugador; `objetos`: si alguno llevaba objetos Z.
pub fn resumen(s: u128, equipo: usize, objetos: bool) -> u64 {
    const DIRECTOS: [(u32, u64); 31] = [(0x51, 1), (0x52, 2), (0x53, 4), (0x54, 0x10), (0x55, 0x200), (0x57, 0x400), (0x34, 0x2000), (0x3E, 0x8000),
        (0x32, 0x1_0000), (0x3F, 0x2_0000), (0x40, 0x4_0000), (0x56, 0x8_0000), (0x36, 0x100_0000), (0x24, 0x200_0000), (0x25, 0x200_0000),
        (0x26, 0x400_0000), (0x27, 0x400_0000), (0x28, 0x800_0000), (0x1F, 0x1000_0000), (0x33, 1 << 31), (0x41, 1 << 32), (0x45, 1 << 33),
        (0x42, 1 << 34), (0x43, 1 << 35), (0x44, 1 << 36), (0x58, 1 << 39), (0x21, 1 << 41), (0x3C, 1 << 42), (0x1E, 1 << 44), (0x46, 1 << 46),
        (0x47, 1 << 47)];
    let ha = |e: u32| s >> e & 1 != 0;
    let mut r = DIRECTOS.iter().filter(|x| ha(x.0)).fold(0, |r, x| r | x.1);
    r |= if !ha(0x59) { 8 } else { 0 };
    r |= if (0x37..=0x3B).all(ha) { 0x100 } else { 0 };
    r |= if !ha(0x22) { 1 << 37 } else { 0 };
    r |= if !ha(0x4E) && equipo >= 2 { 1 << 40 } else { 0 };
    r | if !objetos { 1 << 45 } else { 0 }
}

/// BtlEvent_Raise.
pub fn suceso(lado: usize, e: u32) {
    unsafe { (*(&raw mut SUCESOS))[lado & 1] |= 1 << (e & 127) }
}

/// Una técnica suya ha hecho daño (ranura 0 o 1, las habilidades; 2 a 4, las demás).
pub fn tecnica(lado: usize, ranura: u8) {
    unsafe { TECNICA[lado & 1] = Some(ranura) }
}

/// Los flags BTL_DMG_KO_EV51 a 53 con los que llega el daño de cada ranura (btl_char_coll_b.c:769, 819 y 885): el suceso de derribar con
/// ella.
fn derriba_con(ranura: u8) -> u32 {
    match ranura {
        0 | 1 => 0x53,
        2 | 3 => 0x52,
        _ => 0x51,
    }
}

/// Un golpe que ha dado (flag 0x5B y BtlAtk_GetId en BtlChar_RaiseEvents).
pub fn golpe(lado: usize, id: usize) {
    unsafe {
        GOLPEA[lado & 1] = true;
        if lado == 0 {
            ULTIMO = Some(id);
        }
    }
    match id {
        0..=0x0A => suceso(lado, 0x3D),
        0x67..=0x6B => suceso(lado, 0x34),
        0x3E..=0x42 => suceso(lado, 0x3E),
        0x43..=0x46 => suceso(lado, 0x32),
        0x55 => suceso(lado, 0x33),
        0x23 | 0x25 | 0x27 => suceso(lado, 0x40),
        0x8A => suceso(lado, 0x3F),
        0x29 | 0x2B | 0x2D => suceso(lado, 0x56),
        0x10 | 0x52 | 0x53 | 0x58 | 0x60 | 0x65 | 0x6F | 0x72 | 0x74 | 0x7B | 0x7D | 0x90 | 0x92 => suceso(lado, 0x4B),
        _ => {}
    }
    for base in [0x1D, 0x3E, 0x67] {
        if (base..base + 5).contains(&id) {
            suceso(lado, 0x37 + (id - base) as u32);
        }
    }
}

pub struct Testigo {
    accion: [u16; 2],
    salud: [i32; 2],
    tecnica: [bool; 2],
    pub muerto: [bool; 2],
    /// Ki blasts que ha desviado cada uno.
    desvios: [u32; 2],
    relevo: [bool; 2],
    transforma: [bool; 2],
    /// Lo que lleva quitado el combo que recibe cada uno.
    dano: [i32; 2],
    /// Si su animación de la actualización anterior tenía algún flag (BtlAnim_GetFlags).
    ocupado: [bool; 2],
}

impl Testigo {
    pub fn nuevo() -> Self {
        Testigo { accion: [0; 2], salud: [i32::MAX; 2], tecnica: [false; 2], muerto: [false; 2], desvios: [0; 2], relevo: [false; 2],
            transforma: [false; 2], dano: [0; 2], ocupado: [false; 2] }
    }

    /// BtlChar_RaiseEvents: una vez por actualización de 30 Hz, mientras se pelea.
    #[inline(never)]
    pub fn mirar(&mut self, bat: &Batalla, cpu: &Cpu, riv: &Rival) {
        let muerto = [cpu.jug.ko(), riv.ko()];
        for l in 0..2 {
            let (b, r) = if l == 0 { (bat, &cpu.jug) } else { (&cpu.b, riv) };
            let perdida = r.salud_max - r.salud;
            if perdida >= 10000 {
                suceso(l, 0x15 + (perdida / 10000).min(7) as u32);
            }
            if b.ki >= crate::batalla::KI_MAX {
                suceso(l, 0x1D);
            }
            if b.blast >= b.blast_max {
                suceso(l, 0x1E);
            }
            if b.potenciado {
                suceso(l, 0x1F);
            }
            if r.sin_ki {
                suceso(l, 0x23);
            }
            if b.ring.fuera || r.ring.fuera {
                suceso(l, 0x49); // flag 7: fuera del ring
            }
            if b.desviados_cobrados != self.desvios[l] {
                suceso(l, 0x58);
                self.desvios[l] = b.desviados_cobrados;
            }
            let reacciona = if l == 0 { cpu.reaccionando } else { !cpu.controla };
            if reacciona && r.accion == RAccion::Tumbado {
                suceso(l, 0x22);
            }
            let tec = !reacciona && b.en_tecnica();
            let ranura = b.ranura_tec() as u32;
            if tec && !self.tecnica[l] && ranura < 5 {
                suceso(l, 0x24 + ranura);
            }
            self.tecnica[l] = tec;
            // el daño de una técnica del otro: 0x2B..0x2D, del que la lanza
            let (otro, suelta) = if l == 0 { (&cpu.b, cpu.controla) } else { (bat, !cpu.reaccionando) };
            if r.salud < self.salud[l] && suelta && otro.en_tecnica() && (2..5).contains(&otro.ranura_tec()) {
                suceso(1 - l, 0x29 + otro.ranura_tec() as u32);
            } else if r.salud < self.salud[l] && !unsafe { GOLPEA[1 - l] } {
                suceso(1 - l, 0x36); // ni golpe ni técnica: un ki blast
            }
            // flag 8: la acción acaba de empezar
            let accion = if reacciona {
                0
            } else {
                match b.accion {
                    Accion::Vaiven41 => 0x44,
                    Accion::Onda42 => 0x45,
                    Accion::Burla => 0x21,
                    Accion::DashDragon if b.persigue() => 0x31,
                    _ if b.suceso_esquiva() != 0 => b.suceso_esquiva(),
                    _ => match b.accion_choque() {
                        0x130..=0x132 => 0x14,
                        0xFA | 0xFC => 0x15,
                        _ => 0,
                    },
                }
            };
            if accion != 0 && accion != self.accion[l] {
                suceso(l, accion as u32);
            }
            self.accion[l] = accion;
            // BtlMember_Damage: el combo que recibe (+0xD40 y +0xD44) es del otro
            let anim = if reacciona { r.anim } else { b.anim };
            let ocupado = core::mem::replace(&mut self.ocupado[l], crate::anim::flags_anim(anim) != 0);
            if r.salud < self.salud[l] && self.salud[l] != i32::MAX {
                suceso(l, 0x59);
                // BtlAct_QueueReaction (btl_act_j.c:952): el golpe lo pilla en una animación con flags
                if ocupado && !r.bloqueado {
                    suceso(1 - l, 0x55);
                }
                self.dano[l] = if r.combo <= 1 { 0 } else { self.dano[l] } + self.salud[l] - r.salud;
                let c = unsafe { &mut (*(&raw mut COMBOS))[1 - l] };
                *c = (c.0.max(self.dano[l]), c.1.max(r.combo as i32));
            }
            self.salud[l] = r.salud;
            if muerto[l] && !self.muerto[l] {
                suceso(l, 0x4A);
                suceso(1 - l, 0x48);
                unsafe { CAIDOS += l as u32 };
                // BtlMember_Damage: con qué ha caído
                let con = unsafe { TECNICA[1 - l] }.or((suelta && otro.en_tecnica()).then(|| otro.ranura_tec() as u8));
                if let Some(r) = con {
                    suceso(1 - l, derriba_con(r));
                }
            }
            self.muerto[l] = muerto[l];
            if r.salud == 1 && muerto[1 - l] {
                suceso(l, 0x54);
            }
        }
        unsafe { (GOLPEA, TECNICA) = ([false; 2], [None; 2]) };
    }

    /// Una actualización de una pelea sin guion: además, los cambios de forma y los relevos, que en la historia cuenta `guia.rs`.
    /// `primero`: quién dio el primer golpe.
    #[inline(never)]
    pub fn paso(&mut self, bat: &Batalla, cpu: &Cpu, riv: &Rival, primero: Option<usize>) {
        self.mirar(bat, cpu, riv);
        for l in 0..2 {
            let b = if l == 0 { bat } else { &cpu.b };
            let (cambia, releva) = (b.accion == Accion::Transformacion, b.en_relevo());
            if cambia != core::mem::replace(&mut self.transforma[l], cambia) {
                suceso(l, if cambia { 0x20 } else { 0x4D });
            }
            if core::mem::replace(&mut self.relevo[l], releva) && !releva {
                suceso(l, 0x4E);
            }
        }
        if let Some(l) = primero {
            suceso(l, 0x3C);
        }
        recoger();
    }
}
