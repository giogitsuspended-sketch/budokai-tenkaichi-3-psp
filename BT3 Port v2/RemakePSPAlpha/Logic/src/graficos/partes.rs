//! Qué nodos del modelo de un peleador se ven: el arma en la mano o guardada, las manos cambiadas (BtlObj_IsNodeShown,
//! src/battle/bobj_a.c:2683, que BtlObj_UpdateBounds usa para poner `node->active`; ObjDraw_DrawParts no dibuja las
//! partes de un nodo inactivo).
//!
//! Las partes encendidas son bits de la palabra de estado del objeto (BObjState.flags, include/battle/bobj_b.h:272):
//! 0x2 VISIBLE, 0x20 / 0x40 / 0x80 partes 2..4, 0x100 HIDE_A, 0x40000000 NODE76. Al crearse el objeto valen 0x16
//! (BtlObj_SetPartVisible(5): visible y la parte 1). Los eventos de la animación encienden y apagan las partes 2 y 3
//! (BtlFxObj_HandleFlagEvents, src/battle/btl_char_fx_c.c:322): atributo 0x20 enciende 0x20 (sacar el arma), 0x40 la
//! apaga (guardarla); los bits 43 / 44 del atributo (palabra alta 0x800 / 0x1000) encienden / apagan 0x40.
//!
//! La clase del modelo (flags de su cabecera "pmdl", `assets/clases_modelo.bin`, export_psp_clase_modelo.py) elige la
//! regla: A 0x10000 (Androide 16), B 0x20000 (Super 17), C 0x40000 (Janemba, Cyborg Tao) o, sin clase, la general
//! (todos los demás, p. ej. Trunks (Sword): el nodo 0x40 es la espada en la mano y el 0x42 la guardada).
//!
//! La parte 4 es la aureola (nodo 0x6F): la llevan los 17 modelos con el flag 0x200000 en sus parámetros, y se ve con la habilidad 0x79
//! (`aureola`, BtlFx_UpdateObjFlag80). HIDE_A la pone una técnica (BtlCharApi_ObjSetFlag100, eft_j.c:963).
//!
//! No portado (queda apagado): NODE76 (miembro con +0x20 distinto de 0,
//! btl_char_mgr.c:363).

pub const VISIBLE: u32 = 0x2;
pub const PARTE2: u32 = 0x20;
pub const PARTE3: u32 = 0x40;
pub const PARTE4: u32 = 0x80;
pub const HIDE_A: u32 = 0x100;
pub const NODE76: u32 = 0x4000_0000;
/// BtlObj_SetPartVisible(obj, 5, …): las partes al crear el objeto.
pub const INICIAL: u32 = 0x16;

const CLASE_A: u32 = 0x10000;
const CLASE_B: u32 = 0x20000;
const CLASE_C: u32 = 0x40000;

/// Los modelos con aureola, en los flags del parámetro del personaje.
pub const CON_AUREOLA: u32 = 0x20_0000;

/// BtlFx_UpdateObjFlag80 y BtlPartner_SetFlag80.
pub fn aureola(bits: u32, si: bool) -> u32 {
    if si { bits | PARTE4 } else { bits & !PARTE4 }
}

/// BtlFxObj_HandleFlagEvents con los atributos (palabra baja y alta) de los eventos de este paso.
pub fn eventos(bits: u32, bajo: u32, alto: u32) -> u32 {
    let mut b = bits;
    if bajo & 0x20 != 0 {
        b |= PARTE2;
    }
    if bajo & 0x40 != 0 {
        b &= !PARTE2;
    }
    if alto & 0x800 != 0 {
        b |= PARTE3;
    }
    if alto & 0x1000 != 0 {
        b &= !PARTE3;
    }
    b
}

/// BtlObj_IsNodeShown(obj, nodo) con la clase del modelo y las partes del objeto.
pub fn nodo_visible(clase: u32, bits: u32, nodo: u32) -> bool {
    let on = |p: u32| bits & VISIBLE != 0 && bits & p != 0;
    if clase & CLASE_A != 0 {
        if on(HIDE_A) {
            !(matches!(nodo, 0x23..=0x2C) || matches!(nodo, 0x40..=0x43))
        } else if matches!(nodo, 0x15..=0x1E) {
            !on(PARTE3)
        } else if matches!(nodo, 0x23..=0x2C) {
            !on(PARTE2)
        } else if nodo == 0x42 {
            on(PARTE2)
        } else if nodo == 0x43 {
            on(PARTE3)
        } else {
            true
        }
    } else if clase & CLASE_B != 0 {
        if matches!(nodo, 0x23..=0x2C) {
            !on(PARTE2)
        } else if nodo == 0x40 {
            on(PARTE2)
        } else {
            true
        }
    } else if clase & CLASE_C != 0 {
        if matches!(nodo, 0x23..=0x2C) {
            !on(PARTE3)
        } else if matches!(nodo, 0x15..=0x1E) {
            !on(PARTE2)
        } else if nodo == 0x40 {
            on(PARTE2)
        } else if nodo == 0x41 {
            on(PARTE3)
        } else if nodo == 0x42 {
            !on(PARTE2)
        } else if nodo == 0x43 {
            !on(PARTE3)
        } else {
            true
        }
    } else {
        match nodo {
            0x40 => on(PARTE2),
            0x41 => on(PARTE3),
            0x42 => !on(PARTE2),
            0x43 => !on(PARTE3),
            0x6F => on(PARTE4),
            0x76 => !on(NODE76),
            _ => true,
        }
    }
}

/// Clases de los modelos (`assets/clases_modelo.bin`, "CLMD" v1: un u32 por personaje). Sin el archivo, todo 0: la
/// regla general, que ya cubre a casi todos.
pub struct Clases {
    t: [u32; 170],
}

impl Clases {
    pub const fn nuevo() -> Self {
        Clases { t: [0; 170] }
    }

    /// Lee el paquete de `b`; false si no es válido (las clases quedan a 0).
    pub fn leer(&mut self, b: &[u8]) -> bool {
        let u = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
        if b.len() < 16 || &b[0..4] != b"CLMD" || u(4) != 1 {
            return false;
        }
        let n = (u(8) as usize).min(self.t.len());
        if b.len() < 16 + n * 4 {
            return false;
        }
        for (i, x) in self.t[..n].iter_mut().enumerate() {
            *x = u(16 + i * 4);
        }
        true
    }

    pub fn de(&self, chara: u32) -> u32 {
        self.t.get(chara as usize).copied().unwrap_or(0)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn regla_general_espada_guardada_hasta_el_evento() {
        let b = INICIAL;
        assert!(!nodo_visible(0, b, 0x40)); // en la mano: no
        assert!(nodo_visible(0, b, 0x42)); // guardada: sí
        let b = eventos(b, 0x20, 0); // la saca
        assert!(nodo_visible(0, b, 0x40) && !nodo_visible(0, b, 0x42));
        let b = eventos(b, 0x40, 0); // la guarda
        assert!(!nodo_visible(0, b, 0x40) && nodo_visible(0, b, 0x42));
        assert!(nodo_visible(0, b, 0x11) && !nodo_visible(0, b, 0x6F) && nodo_visible(0, b, 0x76));
    }

    #[test]
    fn la_aureola_se_pone_y_se_quita() {
        let b = aureola(INICIAL, true);
        assert!(nodo_visible(0, b, 0x6F) && nodo_visible(0, eventos(b, 0x40, 0x1000), 0x6F));
        assert_eq!(aureola(b, false), INICIAL);
    }

    #[test]
    fn parte3_por_la_palabra_alta() {
        let b = eventos(INICIAL, 0, 0x800);
        assert!(nodo_visible(0, b, 0x41) && !nodo_visible(0, b, 0x43));
        let b = eventos(b, 0, 0x1000);
        assert!(!nodo_visible(0, b, 0x41) && nodo_visible(0, b, 0x43));
    }

    #[test]
    fn clases_del_modelo() {
        // B (Super 17): la mano 0x23..0x2C se cambia por el nodo 0x40 con la parte 2
        assert!(nodo_visible(CLASE_B, INICIAL, 0x25) && !nodo_visible(CLASE_B, INICIAL, 0x40));
        let b = eventos(INICIAL, 0x20, 0);
        assert!(!nodo_visible(CLASE_B, b, 0x25) && nodo_visible(CLASE_B, b, 0x40));
        // C (Janemba): 0x15..0x1E se ocultan con la parte 2, 0x42 también
        assert!(nodo_visible(CLASE_C, INICIAL, 0x18) && nodo_visible(CLASE_C, INICIAL, 0x42));
        assert!(!nodo_visible(CLASE_C, b, 0x18) && !nodo_visible(CLASE_C, b, 0x42) && nodo_visible(CLASE_C, b, 0x40));
        // A (Androide 16): 0x42 solo con la parte 2
        assert!(!nodo_visible(CLASE_A, INICIAL, 0x42) && nodo_visible(CLASE_A, b, 0x42));
    }

    #[test]
    fn leer_el_paquete() {
        let mut b = b"CLMD".to_vec();
        for w in [1u32, 3, 0, 0, 0x20000, 0] {
            b.extend_from_slice(&w.to_le_bytes());
        }
        let mut c = Clases::nuevo();
        assert!(c.leer(&b));
        assert_eq!((c.de(0), c.de(1), c.de(2), c.de(500)), (0, 0x20000, 0, 0));
    }
}
