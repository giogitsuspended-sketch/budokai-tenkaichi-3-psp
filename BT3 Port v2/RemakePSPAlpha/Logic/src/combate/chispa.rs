//! Chispa de un golpe cuerpo a cuerpo: el evento de golpe que pide el impacto (grupo 0 de efectos/impacto.rs).
//!
//! En el juego, BtlHit_ApplyHit (btl_char_hit.c:1277) levanta en el atacante el bit de efecto 0x1B salvo con el flag
//! de ataque 0x80000, y BtlHit_ApplyGuard (btl_char_hit.c:193) el 0x1C (resultados 0, 2, 3, 4), 0x22 (1), 0x21 (6, 8)
//! o 0x24 (7); los dos levantan 0x25 / 0x26 / 0x27 con los flags de ataque 0x10000 / 0x20000 / 0x40000. Con esos
//! bits BtlChar_SpawnHitFx (btl_char_fx.c:258) elige el impacto, su dirección y su punto y llama a
//! EftImpact_SpawnHit; además pone el sonido de golpe (`sonido`).
//!
//! Este módulo es solo la elección (sin estado): `main.rs` le pasa el registro de ataque, el resultado, la pose del
//! atacante y su nodo de golpe, y deja la petición en la cola que vacía el paso de 30 Hz de los impactos.
//!
//! Coordenadas: las de efectos/impacto.rs (unidades del juego, `G = (10x, −10y, −10z)` del mundo del port). El rumbo
//! del port `yaw` (adelante = (sin, cos) en x / z del port) es `π − yaw` en el juego (G es un giro de 180° en x).
//!
//! No incluido: BtlChar_TestMemberUnk70.

use crate::batalla::AtkRec;
use crate::impacto::Peticion;

/// Lo que pasó con el golpe.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Resultado {
    /// Conectó (BtlHit_ApplyHit).
    Golpe,
    /// El primer evento de golpe de un ataque con el flag 0x80000, dé o no (BtlFx_HandleEvent1): ese pide él la chispa.
    Evento,
    /// Parado (BtlHit_ApplyGuard) con este resultado 0..8.
    Guardia(i32),
}

/// Bits de efecto del atacante que levantan BtlHit_ApplyHit / BtlHit_ApplyGuard (0x1B, 0x1C, 0x21, 0x22, 0x24 como
/// bits 0..4 de la salida).
fn bits(r: &AtkRec, res: Resultado) -> u8 {
    match res {
        Resultado::Golpe => (r.flags & 0x80000 == 0) as u8, // 0x1B
        Resultado::Evento => 1,
        Resultado::Guardia(1) => 1 << 3,                    // 0x22
        Resultado::Guardia(0 | 2 | 3 | 4) => 1 << 1,        // 0x1C
        Resultado::Guardia(6 | 8) => 1 << 2,                // 0x21
        Resultado::Guardia(7) => 1 << 4,                    // 0x24
        Resultado::Guardia(_) => 0,                         // 5: la chispa es del defensor (`guardia_rota`)
    }
}

/// Id del impacto (EftImpact_GetSet, grupo 0) y sonido común de BtlChar_SpawnHitFx; `None` sin chispa. `marco` es
/// BtlChar_FrameMod(2) (0 / 1, alterna las dos variantes de algunos sonidos).
#[inline(never)]
pub fn tipo(r: &AtkRec, res: Resultado, marco: i32, arma: bool) -> Option<(i32, i32)> {
    let (kind, sonido) = elegir(r, res, marco, arma);
    (kind >= 0).then_some((kind, sonido))
}

/// El impacto y el sonido, −1 el que no haya. `arma`: el atacante la lleva en la mano (BtlCharApi_HasWeaponOut).
fn elegir(r: &AtkRec, res: Resultado, marco: i32, arma: bool) -> (i32, i32) {
    let b = bits(r, res);
    let mut kind = -1;
    let mut sonido = -1;
    if b & 1 != 0 {
        // 0x1B: por el registro +0x23 (BtlAtk_GetHitFxKind) y el sonido por +0x24 (BtlAtk_GetHitSoundLevel)
        kind = match r.chispa {
            1 => 0,
            2 | 3 | 5 => 2,
            4 => 1,
            6 => 3,
            7 => 0xC,
            8 => 7,
            9 => 8,
            10 => 0xD,
            _ => -1,
        };
        sonido = match r.sonido {
            1 => marco + 2,
            2 => 0x19,
            3 => 0x22,
            4 => 0x45,
            5 => marco + 9,
            6 => 0x25,
            7 => 0x26,
            8 => 0x27,
            9 => 0x49,
            10 => 0x4E,
            11 => 0x50,
            12 => 0x4F,
            13 => 0x4B,
            14 => 0xE,
            _ => -1,
        };
        // con el arma en la mano, salvo los ataques con el flag 0x2000 (patadas), el golpe es del arma (t44)
        if arma && r.flags & 0x2000 == 0 {
            // (el juego compara kind < 3 con signo: sin chispa propia también da la 9)
            kind = if kind < 3 { 9 } else { 10 };
            sonido = if r.sonido < 5 { 0x4D } else { 0x36 };
        }
    }
    if b & 2 != 0 {
        // 0x1C
        kind = 6;
        sonido = if r.sonido < 5 { marco + 4 } else { marco + 0xC };
    }
    if b & 4 != 0 {
        // 0x21
        sonido = 0x24;
        kind = 6;
    }
    if b & 16 != 0 {
        // 0x24
        sonido = 0x42;
        kind = 6;
    }
    if b & 8 != 0 {
        // 0x22
        if r.chispa < 4 {
            kind = 4;
            sonido = marco + 0xC;
        } else {
            sonido = 0x24;
            kind = 5;
        }
    }
    (kind, sonido)
}

/// El sonido del golpe (−1: ninguno), también cuando no hay chispa.
pub fn sonido(r: &AtkRec, res: Resultado, marco: i32, arma: bool) -> i32 {
    elegir(r, res, marco, arma).1
}

/// Bit del nodo de la chispa en el argumento del evento de golpe (obj->unkC9C o BtlObjAnim_QueryEvent(obj, 1, 0, 6)):
/// primero el de esta lista de prioridad, si no el más bajo de los 19. Su nodo es `anim::mascara_a_nodo(bit)`.
pub fn bit_de_evento(arg: u32) -> Option<u32> {
    const PRIORIDAD: [u32; 9] = [0x40000, 0x800, 0x100, 0x400, 0x80, 0x20, 8, 0x10, 4];
    PRIORIDAD.iter().map(|m| arg & m).find(|&h| h != 0).or_else(|| (0..0x13).map(|i| arg & (1 << i)).find(|&h| h != 0))
}

/// Dirección del impacto en el juego: rumbo del atacante + registro +0x15 (BtlAtk_GetLaunchAngleA) y cabeceo +0x16
/// (BtlAtk_GetLaunchAngleB): (cos p · sin y, −sin p, cos p · cos y).
pub fn direccion(r: &AtkRec, yaw_port: f32) -> [f32; 3] {
    let y = core::f32::consts::PI - yaw_port + r.lanz_a as f32 * core::f32::consts::PI / 180.0;
    let p = r.lanz_b as f32 * core::f32::consts::PI / 180.0;
    let (sy, cy, sp, cp) = unsafe { (psp::math::sinf(y), psp::math::cosf(y), psp::math::sinf(p), psp::math::cosf(p)) };
    [cp * sy, -sp, cp * cy]
}

/// El atacante tal como lo necesita la elección del punto, en el mundo del port.
pub struct Atacante {
    pub pos: [f32; 3],
    pub yaw: f32,
    /// Altura del cuerpo (BtlCharApi_GetHeight del atacante), en el mundo del port.
    pub altura: f32,
    /// Posición en el mundo del port del nodo de `bit_de_evento` en la pose de este paso (None si no hay evento o
    /// nodo).
    pub nodo: Option<[f32; 3]>,
}

/// El defensor: su posición (BtlOpp_GetTargetPos) y radio (BtlOpp_GetRadius), en el mundo del port.
pub struct Defensor {
    pub pos: [f32; 3],
    pub radio: f32,
}

/// Punto del impacto en el mundo del port. Flags de ataque 0x10000 / 0x20000 / 0x40000: delante del defensor a su
/// radio por el rumbo del atacante, a la altura de los pies del atacante + 0, + su media altura o + su altura.
/// Si no, el nodo de golpe del atacante, sin quedar detrás del plano 5 unidades (0.5 m) por delante de él.
pub fn punto(r: &AtkRec, a: &Atacante, d: &Defensor) -> Option<[f32; 3]> {
    let (s, c) = unsafe { (psp::math::sinf(a.yaw), psp::math::cosf(a.yaw)) };
    let sobre = if r.flags & 0x10000 != 0 {
        Some(0.0)
    } else if r.flags & 0x20000 != 0 {
        Some(a.altura * 0.5)
    } else if r.flags & 0x40000 != 0 {
        Some(a.altura)
    } else {
        None
    };
    if let Some(h) = sobre {
        return Some([d.pos[0] - s * d.radio, a.pos[1] + h, d.pos[2] - c * d.radio]);
    }
    let mut q = a.nodo?;
    // plano de normal adelante por pos + adelante × 0.5: lo que queda detrás se empuja hasta él
    let dist = (q[0] - a.pos[0]) * s + (q[2] - a.pos[2]) * c - 0.5;
    if dist < 0.0 {
        q[0] -= s * dist;
        q[2] -= c * dist;
    }
    Some(q)
}

/// La petición de EftImpact_SpawnHit (escala 0 = la del luchador) en coordenadas del juego.
pub fn peticion(id: i32, punto_port: [f32; 3], dir_juego: [f32; 3]) -> Peticion {
    let g = |w: [f32; 3]| [w[0] * 10.0, -w[1] * 10.0, -w[2] * 10.0];
    Peticion { grupo: 0, id, pos: g(punto_port), dir: dir_juego, escala: 0.0, subida: 0.0 }
}

/// Guardia rota (petición 0x20 del defensor: BtlHit_ApplyGuard con resultado 5 y BtlHit_CheckRush contra la guardia;
/// BtlFx_SpawnFlashReq20, btl_char_fx.c:543): impacto 0xE en su nodo 0x2E, mirando hacia donde mira (pose +0x80; en
/// PCSX2, hacia el atacante).
pub fn guardia_rota(nodo_port: [f32; 3], yaw_port: f32) -> Peticion {
    let (s, c) = unsafe { (psp::math::sinf(yaw_port), psp::math::cosf(yaw_port)) };
    peticion(0xE, nodo_port, [s, 0.0, -c])
}

/// Un destello suelto de un luchador, mirando hacia donde mira (pose +0x80), con la escala `escala` o la de su altura (m).
pub fn destello(id: i32, nodo_port: [f32; 3], yaw_port: f32, altura: f32, escala: Option<f32>) -> Peticion {
    let mut q = guardia_rota(nodo_port, yaw_port);
    q.id = id;
    q.escala = escala.unwrap_or_else(|| crate::impacto::escala_de(altura * 10.0, id));
    q
}

/// Cola de chispas pedidas en los pasos de 60 Hz hasta el siguiente paso de 30 Hz de los impactos.
pub struct Cola {
    q: [Option<Peticion>; 8],
}

impl Cola {
    pub const fn nueva() -> Self {
        Cola { q: [None; 8] }
    }

    pub fn poner(&mut self, p: Peticion) {
        if let Some(x) = self.q.iter_mut().find(|x| x.is_none()) {
            *x = Some(p);
        }
    }

    pub fn tomar(&mut self) -> Option<Peticion> {
        self.q.iter_mut().find_map(|x| x.take())
    }

    pub fn vaciar(&mut self) {
        self.q = [None; 8];
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn rec(chispa: u8, flags: u32) -> AtkRec {
        AtkRec { chispa, sonido: 3, flags, ..Default::default() }
    }

    #[test]
    fn tipo_del_golpe_por_el_registro() {
        assert_eq!(tipo(&rec(1, 0), Resultado::Golpe, 0, false), Some((0, 0x22)));
        assert_eq!(tipo(&rec(4, 0), Resultado::Golpe, 0, false).map(|t| t.0), Some(1));
        assert_eq!(tipo(&rec(10, 0), Resultado::Golpe, 0, false).map(|t| t.0), Some(0xD));
        // sin tipo en +0x23 o con el flag 0x80000 (sin bit 0x1B): sin chispa
        assert_eq!(tipo(&rec(0, 0), Resultado::Golpe, 0, false), None);
        assert_eq!(tipo(&rec(1, 0x80000), Resultado::Golpe, 0, false), None);
    }

    #[test]
    fn tipo_de_la_guardia_por_el_resultado() {
        assert_eq!(tipo(&rec(1, 0), Resultado::Guardia(0), 1, false), Some((6, 5)));
        assert_eq!(tipo(&rec(2, 0), Resultado::Guardia(1), 0, false), Some((4, 0xC)));
        assert_eq!(tipo(&rec(5, 0), Resultado::Guardia(1), 0, false), Some((5, 0x24)));
        assert_eq!(tipo(&rec(1, 0), Resultado::Guardia(6), 0, false), Some((6, 0x24)));
        assert_eq!(tipo(&rec(1, 0), Resultado::Guardia(7), 0, false), Some((6, 0x42)));
        assert_eq!(tipo(&rec(1, 0), Resultado::Guardia(5), 0, false), None);
    }

    #[test]
    fn bit_del_evento_por_prioridad() {
        assert_eq!(bit_de_evento(0x4 | 0x800), Some(0x800));
        assert_eq!(bit_de_evento(0x2 | 0x1000), Some(0x2));
        assert_eq!(bit_de_evento(0), None);
    }

    #[test]
    fn punto_no_queda_detras_del_plano() {
        let r = rec(1, 0);
        let d = Defensor { pos: [0.0, 0.0, 3.0], radio: 0.41 };
        let detras = Atacante { pos: [0.0; 3], yaw: 0.0, altura: 1.8, nodo: Some([0.1, 1.0, 0.2]) };
        let p = punto(&r, &detras, &d).unwrap();
        assert!((p[2] - 0.5).abs() < 1e-5 && (p[0] - 0.1).abs() < 1e-5 && (p[1] - 1.0).abs() < 1e-5);
        let delante = Atacante { nodo: Some([0.0, 1.0, 0.8]), ..detras };
        assert_eq!(punto(&r, &delante, &d), Some([0.0, 1.0, 0.8]));
        let sin_nodo = Atacante { nodo: None, ..delante };
        assert_eq!(punto(&r, &sin_nodo, &d), None);
    }

    #[test]
    fn punto_delante_del_defensor_con_los_flags() {
        let d = Defensor { pos: [0.0, 0.0, 3.0], radio: 0.41 };
        let a = Atacante { pos: [0.0, 0.2, 0.0], yaw: 0.0, altura: 1.8, nodo: None };
        let p = punto(&rec(1, 0x20000), &a, &d).unwrap();
        assert!((p[2] - 2.59).abs() < 1e-5 && (p[1] - 1.1).abs() < 1e-5);
        let p = punto(&rec(1, 0x40000), &a, &d).unwrap();
        assert!((p[1] - 2.0).abs() < 1e-5);
    }

    #[test]
    fn guardia_rota_en_el_defensor() {
        let q = guardia_rota([1.0, 2.0, 3.0], 0.0);
        assert_eq!((q.grupo, q.id, q.pos), (0, 0xE, [10.0, -20.0, -30.0]));
        assert!((q.dir[2] + 1.0).abs() < 1e-5 && q.dir[0].abs() < 1e-5);
    }

    #[test]
    fn peticion_en_coordenadas_del_juego() {
        let q = peticion(2, [1.0, 2.0, 3.0], [0.0, 0.0, 1.0]);
        assert_eq!((q.grupo, q.id, q.pos, q.escala), (0, 2, [10.0, -20.0, -30.0], 0.0));
    }
}
