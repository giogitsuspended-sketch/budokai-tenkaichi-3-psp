//! Los rivales en cola del modo 3 (Survival y los circuitos de Disc Fusion): BattleMemberPool, hasta 50, de uno en uno. Al caer
//! el que pelea, BtlMember_Damage (btl_char_member.c:506) llama a BtlColl_NextPoolMember, y BtlMember_Replace pone al siguiente en el
//! primer sitio del equipo del rival que no pelea y no tiene vida: con un solo rival, va y viene entre el 0 y el 1. Desde ahí es un
//! relevo por K.O. corriente (combate/relevo.rs). El menú llena la cola antes de empezar.

use crate::equipo::Equipo;
use crate::objetos::Objetos;

/// BTL_POOL_MAX.
pub const MAX: usize = 50;

#[derive(Clone, Copy, Debug)]
pub struct Puesto {
    /// (personaje, forma, traje, dañado), como en `pruebas::Plantilla`.
    pub quien: (u16, u8, u8, bool),
    pub nivel: i32,
    pub tipo_ia: i32,
    /// En tanto por ciento.
    pub vida: u8,
    pub objetos: Objetos,
}

impl Puesto {
    const NADIE: Puesto = Puesto { quien: (0, 0, 0, false), nivel: 0, tipo_ia: -1, vida: 100, objetos: Objetos::NADA };
}

pub struct Cola {
    m: [Puesto; MAX],
    n: usize,
    /// BattleMemberPool.cur.
    actual: usize,
}

impl Cola {
    pub const VACIA: Cola = Cola { m: [Puesto::NADIE; MAX], n: 0, actual: 0 };

    pub fn vaciar(&mut self) {
        (self.n, self.actual) = (0, 0);
    }

    pub fn anadir(&mut self, p: Puesto) -> bool {
        let cabe = self.n < MAX;
        if cabe {
            self.m[self.n] = p;
            self.n += 1;
        }
        cabe
    }

    /// ¿Va a salir el personaje `i`?
    pub fn lleva(&self, i: usize) -> bool {
        self.m[..self.n].iter().any(|p| p.quien.0 as usize == i)
    }

    pub fn hay(&self) -> bool {
        self.n > 0
    }

    /// BattleSetup_FinishEx: el primero otra vez.
    pub fn empezar(&mut self) -> Option<Puesto> {
        self.actual = 0;
        self.m[..self.n].first().copied()
    }

    /// BtlColl_NextPoolMember.
    pub fn siguiente(&mut self) -> Option<Puesto> {
        let p = self.m[..self.n].get(self.actual + 1).copied()?;
        self.actual += 1;
        Some(p)
    }

    /// BtlCtrl_GetWork5A8Count: los que han caído, lo que enseña el HUD en lugar del reloj.
    pub fn cuenta(&self, queda: bool) -> i32 {
        (self.actual + !queda as usize).min(self.n) as i32
    }
}

/// BtlMember_Replace: el sitio del que entra.
pub fn sitio(e: &Equipo) -> Option<usize> {
    (0..crate::equipo::MAX).find(|&i| i != e.activo && e.m[i].salud <= 0)
}

static mut COLA: Cola = Cola::VACIA;

pub fn cola() -> &'static mut Cola {
    unsafe { &mut *(&raw mut COLA) }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::equipo::Miembro;

    #[test]
    fn entran_de_uno_en_uno_y_en_dos_sitios() {
        let mut c = Cola::VACIA;
        assert!(!c.hay() && c.empezar().is_none() && c.siguiente().is_none());
        for i in 0..3 {
            assert!(c.anadir(Puesto { quien: (i, 0, 0, false), ..Puesto::NADIE }));
        }
        let mut e = Equipo::nuevo(&[Miembro { salud: 100, salud_max: 100, ..Default::default() }]);
        e.cola = true;
        assert_eq!(c.empezar().unwrap().quien.0, 0);
        let mut sitios = vec![];
        for k in 1..3u16 {
            assert_eq!(c.cuenta(true), k as i32 - 1);
            e.m[e.activo].salud = 0;
            assert_eq!(e.vivos(), 0);
            let (s, p) = (sitio(&e).unwrap(), c.siguiente().unwrap());
            assert_eq!(p.quien.0, k);
            e.n = e.n.max(s + 1);
            e.m[s] = Miembro { personaje: k as usize, salud: 100, salud_max: 100, ..Default::default() };
            // el de la cola es el único vivo: es el destino, sin panel ni medidor de equipo
            assert!(e.destino() == s && e.varios() && !e.hay() && e.reserva() == 0 && !e.puede());
            e.entra(s);
            sitios.push(s);
        }
        assert_eq!(sitios, [1, 0]);
        e.m[e.activo].salud = 0;
        assert!(c.siguiente().is_none());
        assert_eq!((c.cuenta(true), c.cuenta(false)), (2, 3));
    }

    #[test]
    fn no_caben_mas_de_cincuenta() {
        let mut c = Cola::VACIA;
        assert_eq!((0..60).filter(|_| c.anadir(Puesto::NADIE)).count(), MAX);
    }
}
