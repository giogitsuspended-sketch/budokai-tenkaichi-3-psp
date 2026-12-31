//! El panel del equipo (HudTeam_*, src/battle/hud_a_b.c): la cara del que entraría con el relevo, su vida y el medidor. Un
//! solo árbol para los dos lados, en espejo en el 1. Sus sprites van en `Hud::spr` detrás de los de HudGauge.
//!
//!   0 raíz (12, 66), se aparta (-256, -224) durante el relevo
//!     1 cara de ahora (giro_a) > 3 cara (14, 0) > 5 vida (46, 4), 7 medidor (41, 12); 8 placa del que espera detrás
//!     2 cara de antes (giro_b), mientras dura el cambio > 4 cara > 6 vida, 7 medidor; 8 placa
//!
//! Las caras son `assets/caras_equipo.bin` (Scripts/extraccion/export_psp_caras_equipo.py). Claude para mofazz.
use super::{Hud, Modo, Ramp};
use crate::Stats;
use crate::equipo::{Equipo, LLENO, MAX};
use crate::texpack::{self, Paquete};

/// HUD_TEAM_SPR_COUNT.
pub const SPRITES: usize = 12;
/// El primero de los sprites de HudTeam en `Hud::spr`.
const S: usize = 76;

/// Un lado de HudTeam.
#[derive(Clone, Copy, Default)]
pub struct Panel {
    vida: [i32; 2],
    vida_ant: [i32; 2],
    destino: usize,
    destino_ant: usize,
    reserva: usize,
    medidor: i32,
    aparta: Ramp,
    luz: Ramp,
    giro_a: Ramp,
    giro_b: Ramp,
    girado: bool,
    relevo: bool,
}

impl Panel {
    /// Los HudTeam_Set* de Hud_PreUpdate.
    pub fn poner(&mut self, e: &mut Equipo) {
        self.reserva = if e.hay() { e.reserva() } else { 0 };
        if self.reserva == 0 {
            return;
        }
        // HudTeam_SetSwitchGauge: al llenarse empieza el parpadeo de la marca
        if self.medidor != LLENO && e.medidor == LLENO {
            self.luz.empezar(1.0, 1.0, 0.0);
        }
        self.medidor = e.medidor;
        self.destino = e.destino();
        self.vida = [e.m[self.destino].salud, e.m[self.destino].salud_max];
    }

    /// HudTeam_StartFlipNext (`sentido` 1) y HudTeam_StartFlipPrev (-1): antes de `poner`, con el que se veía.
    pub fn girar(&mut self, sentido: f32) {
        self.giro_a.empezar(0.25, sentido, 0.0);
        self.giro_b.empezar(0.25, 0.0, -sentido);
        (self.destino_ant, self.vida_ant, self.girado) = (self.destino, self.vida, false);
    }

    /// HudTeam_SetSwitching.
    pub fn poner_relevo(&mut self, relevo: bool) {
        if self.relevo != relevo {
            let (de, a) = if relevo { (0.0, 1.0) } else { (1.0, 0.0) };
            self.aparta.empezar(0.3, de, a);
        }
        self.relevo = relevo;
    }
}

/// Las hojas de los que esperan (BattleMember +0x58), una por miembro y lado.
const TAM: usize = 3104;
#[repr(align(16))]
struct Hojas([[[u8; TAM]; MAX]; 2]);
static mut HOJAS: Hojas = Hojas([[[0; TAM]; MAX]; 2]);
static mut CARAS: [[Option<Paquete>; MAX]; 2] = [const { [const { None }; MAX] }; 2];

/// BattleLoad: la cara del miembro `i` del equipo `lado`.
pub unsafe fn cargar_cara(lado: usize, i: usize, chara: u32) {
    unsafe {
        let b = &mut (*(&raw mut HOJAS)).0[lado][i];
        let leida = crate::leer_trozo(b"assets/caras_equipo.bin\0", (chara as usize * 2 + lado) * TAM, b);
        (*(&raw mut CARAS))[lado][i] = if leida { texpack::desde_memoria(b) } else { None };
        // la caché de datos de la CPU: el GE la lee de la memoria
        psp::sys::sceKernelDcacheWritebackRange(b.as_ptr() as *const core::ffi::c_void, TAM as u32);
    }
}

/// La posición de un grupo de cara para su valor de giro (HudTeam_UpdateRoot).
fn sitio(v: f32) -> (i32, i32) {
    ((-v.max(-v) * 128.0) as i32, (v * 32.0) as i32)
}

impl Hud {
    /// HudTeam_Init.
    pub(super) fn iniciar_equipo(&mut self, tex: &Paquete) {
        // (sprite, textura, tamaño, origen de la UV)
        for (i, t, w, h, u, v) in [(0, 0x17, 0x5E, 0x14, 0, 0), (1, 0x18, 0x20, 0x10, 0, 0x10), (3, 0x18, 0x20, 0x10, 0, 0),
            (2, 0x18, 0x20, 0x10, 0, 0x10), (4, 0x18, 0x20, 0x10, 0, 0), (5, 0x18, 0x20, 0x10, 0, 0x10),
            (6, 0x18, 0x20, 0x10, 0x40, 0), (7, 0x11, 0x30, 0x10, 0, 0x20), (10, 0x17, 0x1E, 0x14, 0x60, 0),
            (11, 0x18, 0x10, 0x10, 0x40, 0x10)] {
            let s = &mut self.spr[S + i];
            s.tex = if tex.entrada(t).is_some() { t as i16 } else { -1 };
            s.rect(0, w, 0, h);
            s.uv(u, u + w, v, v + h);
        }
        self.spr[S + 7].mover(-3, -3);
        self.spr[S + 11].mover(-1, 3);
        for i in [8, 9] {
            let s = &mut self.spr[S + i];
            s.tex = 0;
            s.rect(-10, 54, -11, 21);
            s.uv(0, 64, 0, 32);
        }
    }

    /// HudTeam_SelectSide, HudNode_Update y HudNode_Draw del panel para el lado `self.l`.
    pub(super) unsafe fn dibujar_equipo(&mut self, tex: &Paquete, paso: bool, dy: f32, st: &mut Stats) {
        let p = &mut self.equipo[self.l];
        if paso {
            p.aparta.avanzar();
            p.giro_a.avanzar();
            p.girado = p.giro_b.avanzar();
            // HudTeam_UpdateGauge: el nodo del medidor cuelga de las dos caras y se actualiza dos veces
            for _ in 0..2 {
                if p.medidor == LLENO && p.luz.avanzar() {
                    let (de, a) = if p.luz.valor == 0.0 { (0.0, 1.0) } else { (1.0, 0.0) };
                    p.luz.empezar(1.0, de, a);
                }
            }
        }
        if p.reserva == 0 {
            return;
        }
        let p = *p;
        let raiz = ((p.aparta.valor * -256.0) as i32 + 12, (p.aparta.valor * -224.0) as i32 + 66);
        let barra = |v: i32, max: i32| (v as f32 / max.max(1) as f32 * 30.0) as i32;
        for (i, x) in [(1, barra(p.vida[0], p.vida[1])), (2, barra(p.vida_ant[0], p.vida_ant[1])), (5, barra(p.medidor, LLENO))] {
            self.spr[S + i].rect(x, x + 0x20, 0, 0x10);
        }
        self.spr[S + 7].color(0x80, 0x80, 0x80, (p.luz.valor * 128.0) as u8);
        self.spr[S + 7].ver(p.medidor == LLENO);
        for i in [8, 9] {
            self.spr[S + i].espejo = self.l == 1;
        }
        for (cara, giro, quien, vida, mascara, se_ve) in [(8, p.giro_a.valor, p.destino, 1, 3, true),
            (9, p.giro_b.valor, p.destino_ant, 2, 4, !p.girado)] {
            if !se_ve {
                continue;
            }
            let (gx, gy) = sitio(giro);
            let (gx, gy) = (raiz.0 + gx, raiz.1 + gy);
            let x = gx + if p.reserva >= 2 { 14 } else { 0 };
            unsafe {
                self.sprite(tex, S, x, gy, dy, Modo::Normal, false, st);
                if let Some(c) = (&(*(&raw const CARAS)))[self.l][quien].as_ref() {
                    self.sprite(c, S + cara, x, gy, dy, Modo::Normal, false, st);
                }
                for (barra, mascara, bx, by) in [(vida, mascara, x + 0x2E, gy + 4), (5, 6, x + 0x29, gy + 12)] {
                    self.borrar_mascara(S + mascara, bx, by, dy, st);
                    self.sprite(tex, S + barra, bx, by, dy, Modo::Mascara, true, st);
                    self.sprite(tex, S + mascara, bx, by, dy, Modo::Mascara, false, st);
                    // Port: HudGfx_ClearAlpha antes de HudGauge; aquí, solo lo que han escrito
                    self.borrar_mascara(S + barra, bx, by, dy, st);
                    self.borrar_mascara(S + mascara, bx, by, dy, st);
                }
                self.sprite(tex, S + 7, x + 0x29, gy + 12, dy, Modo::Normal, false, st);
                if p.reserva >= 2 {
                    self.sprite(tex, S + 10, gx, gy, dy, Modo::Normal, false, st);
                    self.sprite(tex, S + 11, gx, gy, dy, Modo::Normal, false, st);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_cara_sale_por_un_lado_y_entra_por_el_otro() {
        assert_eq!((sitio(0.0), sitio(1.0), sitio(-1.0)), ((0, 0), (-128, 32), (-128, -32)));
    }
}
