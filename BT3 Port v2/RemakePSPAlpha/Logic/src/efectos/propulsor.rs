//! La llama del cohete de Mr. Satan (EftCharaFx, src/battle/eft_q.c, 0x174220..0x174AB8, que enciende BtlFx_UpdateCharaFx, 0x1D1298): un juego
//! de emisores pegado al cuerpo mientras vuela. Solo lo tienen tres personajes, y solo ellos traen la entrada 9 del paquete común (r5), que es
//! el conjunto (`c<pers>_jet.bin`, Scripts/extraccion/export_psp_efectos.py). Lógica pura; la carga y los nodos, en main.rs.
//!
//! Escrito por Claude a petición del usuario.

use crate::emisor::{Conjunto, Ctx, Instancia, Partes};
use crate::ptcl::{norm, res, sum, V3};

/// Nodos (salida, el otro extremo; la llama va del segundo al primero), escala y separación de las dos llamas (0: una sola).
fn montaje(chara: u32) -> Option<(i32, i32, i32, f32, f32)> {
    Some(match chara {
        0x37 => (0x38, 0x38, 0x37, 1.0, 1.5), // Mr. Satan: una a cada lado del nodo
        0x98 => (0x74, 0x75, 0x74, 1.0, 0.0),
        0x99 => (0x3D, 0x3E, 0x3D, 2.0, 0.0),
        _ => return None,
    })
}

/// ¿Tiene propulsor?
pub fn lleva(chara: u32) -> bool {
    montaje(chara).is_some()
}

/// El nodo cuya fila X separa las dos llamas (BtlCharApi_GetNodeMtx, 0x205A10).
pub fn nodo_eje(chara: u32) -> i32 {
    montaje(chara).map_or(-1, |m| m.0)
}

pub struct Propulsor {
    pub conj: Option<Conjunto>,
    pub chara: u32,
    vivo: bool,
    emit: [Instancia; 2],
}

impl Propulsor {
    pub const fn nuevo() -> Propulsor {
        Propulsor { conj: None, chara: 0, vivo: false, emit: [Instancia::nuevo(); 2] }
    }

    /// Las partes ya no existen (se vació su reserva).
    pub fn vaciar(&mut self) {
        self.vivo = false;
    }

    pub fn encendido(&self) -> bool {
        self.vivo
    }

    /// Un paso de 30 Hz. `eje`: la fila X de la matriz de `nodo_eje`, en el mundo (coordenadas del juego).
    pub fn paso(&mut self, enciende: bool, eje: V3, ctx: &Ctx, p: &mut Partes) {
        let (Some(c), Some((sale, a, b, escala, lado))) = (self.conj, montaje(self.chara)) else { return };
        if !enciende && !self.vivo {
            return;
        }
        let empieza = enciende && !self.vivo;
        if empieza {
            // EftCharaFx_Init: el hueco 0, en su nodo, y la petición de la fase 0 solo en el primer paso
            for e in self.emit.iter_mut() {
                e.iniciar(&c);
                e.fijar_nodo(0, sale);
            }
            self.vivo = true;
        }
        let n = |k: i32| (ctx.nodo)(k).unwrap_or(ctx.pos);
        let pos = n(sale);
        let dir = norm(res(n(a), n(b)));
        let eje = norm(eje);
        for (i, e) in self.emit.iter_mut().enumerate().take(if lado > 0.0 { 2 } else { 1 }) {
            if !empieza {
                // EftCharaFx_PostUpdate
                e.vivas(&c, p);
            }
            e.mask = empieza as u32;
            let s = if i == 0 { lado } else { -lado };
            let q = sum(pos, [eje[0] * s, eje[1] * s, eje[2] * s]);
            // con el hueco en su nodo los emisores saldrían los dos del mismo sitio: el juego les da el punto ya separado
            let nodo = |k: i32| if k == sale { Some(q) } else { (ctx.nodo)(k) };
            let cx = Ctx { nodo: &nodo, escala, dir, pos: q, ..*ctx };
            e.refrescar_nodos(&cx);
            // al apagarse, EftEmit_KillParts: las partes se van en el acto
            e.crear_partes(&c, p, &cx, !enciende, !enciende, u32::MAX);
        }
        self.vivo = enciende;
    }
}
