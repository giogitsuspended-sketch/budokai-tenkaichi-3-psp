//! Los choques con □, para quien no quiera girar el stick (ajuste «Clashes» de los ajustes de PSP del menú; de fábrica, el stick, como en
//! la PS2). El juego cuenta las direcciones nuevas, una por actualización como mucho (condición 51); aquí cada pulsación de □ pone el stick
//! en la siguiente de arriba, derecha, abajo e izquierda, y vale 2,25, porque un dedo no llega a las vueltas que da un stick.
//! El port de Vita tiene la misma opción; este código es propio. Claude para mofazz.
//!
//! With the stick, each new direction counts twice (`GIRO`; asked for by mofazz, not in the original). The CPU gets a new direction in 20 to 90 % of the
//! updates (BtlAiStep_Unk14, btl_ai_seq.c:1162), on Very Strong 18 to 24 a second when it's close: 4.5 to 6 turns of the stick, which the PSP's nub can't
//! do. Still one per update at most, as in the original.

/// Lo que vale una pulsación, en cuartos de dirección.
const VALE: u8 = 9;
/// What a new direction of the stick is worth, in quarters.
const GIRO: u8 = 8;
/// How far the stick has to be for a direction (the fight asks for 0.5; quick turns of the nub don't get to the edge).
const UMBRAL: f32 = 0.35;
/// Lo que se guarda para las actualizaciones siguientes, como mucho.
const TOPE: u8 = 8;

#[derive(Default, Clone, Copy)]
pub struct ChoqueBoton {
    antes: bool,
    debe: u8,
    dir: u8,
    empezado: bool,
    /// The stick's direction in the last step: 0 none, 1 to 4.
    stick: u8,
}

impl ChoqueBoton {
    /// Un paso de 60 Hz; `actualiza`, si en él cae la actualización del juego. Devuelve el stick que hay que darle, o None (el de verdad).
    pub fn paso(&mut self, en_choque: bool, boton: bool, actualiza: bool) -> Option<(f32, f32)> {
        let nuevo = !core::mem::replace(&mut self.antes, boton) && boton;
        if !en_choque {
            // un □ que ya venía pulsado no cuenta
            *self = ChoqueBoton { antes: boton, stick: self.stick, ..Default::default() };
            return None;
        }
        self.cuenta(if nuevo { VALE } else { 0 }, actualiza)
    }

    /// The same with the stick (`x`, `y`: -1 to 1).
    pub fn girar(&mut self, en_choque: bool, x: f32, y: f32, actualiza: bool) -> Option<(f32, f32)> {
        let (ax, ay) = (if x < 0.0 { -x } else { x }, if y < 0.0 { -y } else { y });
        let dir = match () {
            _ if ax >= ay && ax > UMBRAL => 1 + (x > 0.0) as u8,
            _ if ay > ax && ay > UMBRAL => 3 + (y > 0.0) as u8,
            _ => 0,
        };
        let nueva = core::mem::replace(&mut self.stick, dir) != dir && dir != 0;
        if !en_choque {
            *self = ChoqueBoton { antes: self.antes, stick: dir, ..Default::default() };
            return None;
        }
        // (0, 0) until the first one: a direction that was already held doesn't count
        Some(self.cuenta(if nueva { GIRO } else { 0 }, actualiza).unwrap_or((0.0, 0.0)))
    }

    fn cuenta(&mut self, vale: u8, actualiza: bool) -> Option<(f32, f32)> {
        self.debe = if vale > 0 { (self.debe + vale).min(TOPE + 4) } else { self.debe };
        if actualiza && self.debe >= 4 {
            self.debe -= 4;
            self.dir = if self.empezado { (self.dir + 1) & 3 } else { 0 };
            self.empezado = true;
        }
        self.empezado.then(|| [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)][self.dir as usize])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cuántas direcciones nuevas salen de `pulsaciones` repartidas en `pasos`.
    fn cuenta(pulsaciones: usize, pasos: usize) -> usize {
        let (mut c, mut antes, mut n) = (ChoqueBoton::default(), None, 0);
        for i in 0..pasos {
            let cada = pasos / pulsaciones;
            let d = c.paso(true, i % cada < cada / 2, i % 2 == 1);
            n += (d.is_some() && d != antes) as usize;
            antes = d;
        }
        n
    }

    #[test]
    fn cada_pulsacion_vale_dos_direcciones_y_cuarto() {
        assert_eq!(cuenta(8, 120), 18);
    }

    /// New directions that the fight counts for a stick that turns `vueltas` times in `pasos`, read every `lee` steps.
    fn gira(vueltas: f32, pasos: usize, lee: usize) -> usize {
        let (mut c, mut antes, mut n) = (ChoqueBoton::default(), None, 0);
        c.girar(false, 0.0, 0.0, true);
        for i in 0..pasos {
            let a = (i - i % lee) as f32 / pasos as f32 * vueltas * core::f32::consts::TAU;
            let d = c.girar(true, a.sin() * 0.8, -a.cos() * 0.8, i % 2 == 1);
            n += (d != Some((0.0, 0.0)) && d != antes) as usize;
            antes = d;
        }
        n
    }

    #[test]
    fn each_new_direction_of_the_stick_counts_twice() {
        // 2 seconds at 2 turns a second: 16 or 17 directions
        assert!((32..=34).contains(&gira(4.0, 120, 1)), "{}", gira(4.0, 120, 1));
        assert!((32..=34).contains(&gira(4.0, 120, 3)), "{}", gira(4.0, 120, 3));
        assert!(gira(14.0, 120, 1) <= 60);
    }

    #[test]
    fn a_still_stick_counts_nothing() {
        let mut c = ChoqueBoton::default();
        assert_eq!(c.girar(false, 1.0, 0.0, true), None);
        for i in 0..60 {
            assert_eq!(c.girar(true, 1.0, 0.0, i % 2 == 1), Some((0.0, 0.0)));
        }
    }

    #[test]
    fn nunca_mas_de_una_por_actualizacion() {
        assert!(cuenta(30, 120) <= 60);
    }

    #[test]
    fn fuera_del_choque_no_toca_el_stick_y_un_boton_ya_pulsado_no_cuenta() {
        let mut c = ChoqueBoton::default();
        assert_eq!(c.paso(false, true, true), None);
        assert_eq!(c.paso(true, true, true), None);
    }
}
