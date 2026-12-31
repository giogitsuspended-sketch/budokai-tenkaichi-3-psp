//! Lo que dejan puesto las habilidades de Blast 1 aparte de sus niveles (combate/estadisticas.rs): las esquivas que salen solas (la imagen
//! residual), no inmutarse y el suelo del medidor de los golpes cargados. Es el bloque +0xE00..+0xE5C del luchador, que llenan
//! BtlSkill_Apply y BtlSkill_UpdateTimers (src/battle/btl_act_h_b.c:1758 y :1917) y vacía la carga de un modelo (BtlChar_BindObject,
//! btl_char_mgr.c:258). Escrito por Claude para mofazz.

/// Lo que mira de una habilidad (BtlSkillData).
#[derive(Clone, Copy, Default)]
pub struct Def {
    pub id: i16,
    pub flags: u32,
    /// BtlSkill_GetStatKind y su duración en actualizaciones.
    pub clase: i8,
    pub tiempo: i32,
    /// +0xC0 y +0xB8.
    pub suelo: i32,
    pub ki_carga: i32,
    pub ranura: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Puestas {
    /// +0xE00: esquivas con un paso de desvanecimiento (habilidades 0x0C y 0x32).
    pub pasos: i32,
    /// +0xE04: esquivas con el ataque 0x79 (la 0x37).
    pub ataques: i32,
    /// +0xE08: las que queden de la 0x33 (flag 0x56): esquiva todo.
    pub todo: i32,
    /// +0xE0C: la ranura de la que puso una de esas tres.
    pub ranura: u8,
    /// +0xE14: un nivel más de dureza. A 1 mientras duran `hasta_2` y `hasta_3`.
    pub dura: i32,
    /// +0xE18: ningún golpe lo inmuta.
    pub firme: i32,
    /// +0xE20 con su tiempo +0xE1C: de ahí no baja el medidor de los golpes cargados.
    pub suelo: i32,
    suelo_t: i32,
    /// +0xE28 con +0xE24: ki de más por segundo al cargar (ningún personaje lo trae).
    pub ki_carga: i32,
    ki_carga_t: i32,
    hasta_2: bool,
    hasta_3: bool,
    /// +0xE5C: las de la 0x41, que aumentan la técnica 0x268.
    pub cargas: i32,
}

/// Cómo se libra de un golpe sin haber pulsado a tiempo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Libra {
    /// Con el ataque 0x79 (flag 0x77) y no con un paso.
    pub ataca: bool,
    /// La ranura de la habilidad que lo ha hecho (flags 0xDE y 0xDF, su nombre en pantalla).
    pub ranura: Option<u8>,
}

impl Puestas {
    /// BtlSkill_Apply.
    pub fn aplicar(&mut self, d: &Def) {
        let mas = |v: i32| if d.flags & 0x100 != 0 { (v + 1).min(3) } else { 1 };
        match d.id {
            0xC | 0x32 => (self.pasos, self.ranura) = (mas(self.pasos), d.ranura),
            0x33 => (self.todo, self.ranura) = (d.tiempo, d.ranura),
            0x37 => (self.ataques, self.ranura) = (mas(self.ataques), d.ranura),
            0x41 => self.cargas = (self.cargas + 1).min(3),
            _ => {}
        }
        if d.flags & 0x800 != 0 {
            match d.clase {
                1 => self.dura = d.tiempo,
                2 => self.hasta_2 = true,
                3 => self.hasta_3 = true,
                _ => {}
            }
        }
        if d.flags & 0x400 != 0 {
            self.firme = d.tiempo;
        }
        if d.suelo > 0 {
            (self.suelo, self.suelo_t) = (d.suelo, d.tiempo);
        }
        if d.ki_carga > 0 {
            (self.ki_carga, self.ki_carga_t) = (d.ki_carga, d.tiempo);
        }
    }

    /// BtlAct_CanUseSkill, la parte de los contadores.
    pub fn puede(&self, id: i16, flags: u32) -> bool {
        let tope = if flags & 0x100 != 0 { 3 } else { 1 };
        match id {
            0xC | 0x32 => self.pasos < tope,
            0x37 => self.ataques < tope,
            0x41 => self.cargas < 3,
            _ => true,
        }
    }

    /// BtlSkill_UpdateTimers, una actualización.
    pub fn paso(&mut self) {
        for (t, v) in [(&mut self.suelo_t, &mut self.suelo), (&mut self.ki_carga_t, &mut self.ki_carga)] {
            *t -= 1;
            if *t < 0 {
                (*t, *v) = (0, 0);
            }
        }
        self.dura = if self.hasta_2 || self.hasta_3 { 1 } else { (self.dura - 1).max(0) };
        self.firme = (self.firme - 1).max(0);
        self.todo = (self.todo - 1).max(0);
    }

    /// BtlStat_EndKind2, al dejar una técnica, y BtlStat_EndKind3, al acabar Max Power.
    pub fn fin_2(&mut self) {
        self.hasta_2 = false;
    }

    pub fn fin_3(&mut self) {
        self.hasta_3 = false;
    }

    /// BtlCharApi: la ranura tiene esquivas sin gastar.
    pub fn activa(&self, ranura: usize) -> bool {
        self.ranura as usize == ranura && (self.pasos > 0 || self.ataques > 0)
    }

    /// BtlHit_CheckDodge y BtlColl_TryDodge sin la ventana abierta: gasta una de cada (las dos si tiene de las dos). `siempre`: el flag
    /// 0x57, de los objetos Z (`Objetos::esquiva_sola`).
    pub fn librar(&mut self, siempre: bool) -> Option<Libra> {
        let (p, a, t) = (self.pasos > 0, self.ataques > 0, self.todo > 0);
        self.pasos -= p as i32;
        self.ataques -= a as i32;
        (p || a || t || siempre).then_some(Libra { ataca: a, ranura: (p || a || t).then_some(self.ranura) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_imagen_residual_se_gasta() {
        let mut p = Puestas::default();
        let d = Def { id: 0xC, flags: 0x108, ranura: 1, ..Def::default() };
        for _ in 0..5 {
            p.aplicar(&d);
        }
        assert_eq!(p.pasos, 3);
        assert!(!p.puede(0xC, 0x108) && p.activa(1) && !p.activa(0));
        for _ in 0..3 {
            assert_eq!(p.librar(false), Some(Libra { ataca: false, ranura: Some(1) }));
        }
        assert_eq!(p.librar(false), None);
        assert_eq!(p.librar(true), Some(Libra { ataca: false, ranura: None }));
    }

    #[test]
    fn la_que_ataca_no_se_acumula() {
        let mut p = Puestas::default();
        let d = Def { id: 0x37, ranura: 0, ..Def::default() };
        p.aplicar(&d);
        p.aplicar(&d);
        assert_eq!((p.ataques, p.puede(0x37, 0)), (1, false));
        assert_eq!(p.librar(false).map(|l| l.ataca), Some(true));
        assert!(p.puede(0x37, 0));
    }

    #[test]
    fn los_tiempos_acaban() {
        let mut p = Puestas::default();
        p.aplicar(&Def { id: 0x33, tiempo: 3, ..Def::default() });
        p.aplicar(&Def { id: 0x3C, flags: 0x800, clase: 1, tiempo: 2, suelo: 50000, ..Def::default() });
        p.aplicar(&Def { id: 0x27, flags: 0x400, tiempo: 2, ..Def::default() });
        assert!(p.librar(false).is_some() && p.librar(false).is_some());
        p.paso();
        p.paso();
        assert_eq!((p.todo, p.dura, p.firme, p.suelo), (1, 0, 0, 50000));
        p.paso();
        assert_eq!((p.todo, p.suelo), (0, 0));
        p.aplicar(&Def { flags: 0x800, clase: 3, ..Def::default() });
        p.paso();
        p.paso();
        assert_eq!(p.dura, 1);
        p.fin_3();
        p.paso();
        assert_eq!(p.dura, 0);
    }
}
