//! Quién se queda quieto en cada actualización: BtlChars_UpdateFreeze (src/battle/btl_char_mgr.c:573 de la
//! descompilación), el «hit-stop» del juego.
//!
//! Al empezar cada actualización de 30 Hz se miran los flags que dejó la acción de cada luchador en la anterior:
//! - 0x125 (nivel 2): todos quietos menos él. Lo levantan el principio y la carga de las Blast 2, la pose de la
//!   Ultimate, la preparación de los rush, la del golpe cargado a tope, las transformaciones, las habilidades con
//!   cinemática y el que pierde el choque de rayos. Si lo levantan los dos, solo se mueve el primero.
//! - 0x126 (nivel 1): quietos los demás, salvo el que también lo tenga o esté disparando una técnica (0x127). Es el
//!   disparo de una Blast 2 hasta que sale (evento 0x400): por eso dos rayos lanzados casi a la vez acaban chocando.
//!
//! Aparte, algunos golpes paran a cada uno un número fijo de actualizaciones (chr->freezeNext / freezeDelay): la
//! guardia a tiempo, 2 al atacante (tras una) y 3 al que para; el choque de dashes 6 y el de golpes 2 a los dos.
//!
//! El que está quieto no hace nada de su actualización (mando, acción, animación, movimiento, escenario, cámara) y
//! conserva sus flags; mientras haya alguno, no hay prueba de golpes (BtlChars_UpdateCollision) y los ki blasts no
//! avanzan (BtlScene_IsAnyCharStopped).

/// Lo que para un golpe a cada uno: actualizaciones quieto y las que espera (chr->stopLen y stopDelay), primero el
/// atacante y luego el que lo recibe.
pub type DeGolpe = [[i32; 2]; 2];
/// La guardia a tiempo y el Z Counter (BtlHit_ApplyGuard, resultados 7 y 8; btl_char_hit.c:233..283).
pub const GUARDIA_A_TIEMPO: DeGolpe = [[2, 1], [3, 0]];

/// BtlHit_CheckClash (btl_char_hit.c:852..864): 6 los dos en el choque de dashes (0xFA), 2 en el de golpes (0xFB).
pub fn de_choque(mixto: bool) -> DeGolpe {
    let n = if mixto { 2 } else { 6 };
    [[n, 0]; 2]
}

/// Actualizaciones que le quedan quieto a cada luchador (chr->freeze), las pedidas (freezeNext) y cuántas espera la
/// petición antes de empezar (freezeDelay). 0 = el jugador, 1 = el oponente (BtlChar_Get(0) / (1)).
#[derive(Clone, Copy, Default, Debug)]
pub struct Parada {
    quieto: [i32; 2],
    pedida: [i32; 2],
    espera: [i32; 2],
}

impl Parada {
    pub const fn nueva() -> Self {
        Parada { quieto: [0; 2], pedida: [0; 2], espera: [0; 2] }
    }

    /// Una actualización. `nivel`: 2 con el flag 0x125 y 1 con el 0x126, tal como los dejó la última actualización que
    /// hizo cada uno; `exento`: el flag 0x127.
    #[inline(never)]
    pub fn actualizar(&mut self, nivel: [u8; 2], exento: [bool; 2]) {
        let max = nivel[0].max(nivel[1]);
        if max > 0 {
            self.pedida = [1; 2];
            self.espera = [0; 2];
            for i in 0..2 {
                if nivel[i] == max {
                    self.pedida[i] = 0;
                    if max >= 2 {
                        break; // solo el primero: si los dos están a nivel 2, el segundo espera
                    }
                }
                if exento[i] && max == 1 {
                    self.pedida[i] = 0;
                }
            }
        }
        for i in 0..2 {
            self.quieto[i] = (self.quieto[i] - 1).max(0);
            if self.pedida[i] != 0 {
                if self.espera[i] != 0 {
                    self.espera[i] -= 1;
                } else {
                    self.quieto[i] = self.pedida[i];
                    self.pedida[i] = 0;
                }
            }
        }
    }

    /// Un golpe que para a los dos. `atacante`: el lado del que lo da.
    pub fn golpe(&mut self, atacante: usize, g: DeGolpe) {
        for (lado, [largo, espera]) in [atacante, 1 - atacante].into_iter().zip(g) {
            self.pedida[lado] = largo;
            self.espera[lado] = espera;
        }
    }

    /// BtlChar_IsFrozen.
    pub fn quieto(&self, lado: usize) -> bool {
        self.quieto[lado] > 0
    }

    /// BtlCharApi_AnyFrozen.
    pub fn alguno(&self) -> bool {
        self.quieto(0) || self.quieto(1)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Nivel 2: el otro quieto desde la actualización siguiente a la que levanta el flag y mientras siga; libre en la
    /// siguiente a la última que lo levanta.
    #[test]
    fn el_nivel_2_para_al_otro_mientras_dura() {
        let mut p = Parada::nueva();
        for _ in 0..5 {
            p.actualizar([2, 0], [true, false]);
            assert!(!p.quieto(0) && p.quieto(1));
        }
        p.actualizar([0, 0], [true, false]);
        assert!(!p.alguno());
    }

    /// Los dos a nivel 2 (dos Blast 2 a la vez): se mueve el primero; cuando pasa a disparar (nivel 1), el segundo
    /// acaba su carga con el primero quieto, y con los dos a nivel 1 siguen los dos.
    #[test]
    fn dos_tecnicas_a_la_vez_se_esperan() {
        let mut p = Parada::nueva();
        p.actualizar([2, 2], [true; 2]);
        assert!(!p.quieto(0) && p.quieto(1));
        p.actualizar([1, 2], [true; 2]);
        assert!(p.quieto(0) && !p.quieto(1));
        p.actualizar([1, 1], [true; 2]);
        assert!(!p.alguno());
        // y el que dispara primero no para al otro, que ya está en su técnica (0x127)
        p.actualizar([0, 1], [true; 2]);
        assert!(!p.alguno());
    }

    /// Guardia a tiempo (btl_char_hit.c:270): el que para, 3 actualizaciones ya; el atacante, 2 después de una.
    #[test]
    fn la_guardia_a_tiempo_para_a_los_dos() {
        let mut p = Parada::nueva();
        p.golpe(0, GUARDIA_A_TIEMPO);
        let mut v = [[false; 2]; 5];
        for q in v.iter_mut() {
            p.actualizar([0; 2], [false; 2]);
            *q = [p.quieto(0), p.quieto(1)];
        }
        assert_eq!(v, [[false, true], [true, true], [true, true], [false, false], [false, false]]);
    }
}
