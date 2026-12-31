//! El brillo de absorber (EftAbsorb, src/battle/eft_l_c.c) de los androides que roban ki: en las dos manos al comerse un ki
//! blast o una técnica (petición 0x37, BtlColl_TryAbsorb) y en el nodo 0x36 mientras un agarre chupa la energía del otro
//! (petición 0x38, BtlAct_ThrowAttack entre los eventos 0x20000 y 0x40000).
//!
//! El conjunto es la entrada 11 del paquete común del personaje (r5), que solo traen seis: 103 a 106, 110 y 144
//! (`c<pers>_abs.bin`, Scripts/extraccion/export_psp_efectos.py). Lo lleva kiblast.rs. Lógica pura.

use crate::emisor::{Conjunto, Ctx, Instancia, Partes};
use crate::ptcl::{norm, res, V3};

/// EftAbsorbMgr_Init: seis a la vez; aquí basta con las que da tiempo a empezar.
const TOTAL: usize = 3;

#[derive(Clone, Copy)]
struct Brillo {
    vivo: bool,
    nuevo: bool,
    acaba: bool,
    manos: bool,
    t: f32,
    pos: [V3; 2],
    dir: [V3; 2],
    emit: [Instancia; 2],
}
const B0: Brillo = Brillo { vivo: false, nuevo: false, acaba: false, manos: false, t: 0.0, pos: [[0.0; 3]; 2],
    dir: [[0.0, -1.0, 0.0]; 2], emit: [Instancia::nuevo(); 2] };

pub struct Absorber {
    pub conj: Option<Conjunto>,
    b: [Brillo; TOTAL],
}

impl Brillo {
    fn colocar(&mut self, ctx: &Ctx) {
        // BtlCharApi_GetNodePos: sin el nodo, la posición del luchador
        let n = |k: i32| (ctx.nodo)(k).unwrap_or(ctx.pos);
        if self.manos {
            self.pos = [n(0x15), n(0x23)];
            self.dir = [norm(res(self.pos[0], n(0x14))), norm(res(self.pos[1], n(0x22)))];
        } else {
            self.pos[0] = n(0x36);
        }
    }
}

impl Absorber {
    pub const fn nuevo() -> Absorber {
        Absorber { conj: None, b: [B0; TOTAL] }
    }

    pub fn vaciar(&mut self) {
        self.b = [B0; TOTAL];
    }

    /// EftAbsorb_StartHands (`manos`) o EftAbsorb_Start.
    fn empezar(&mut self, c: &Conjunto, manos: bool, ctx: &Ctx) {
        let Some(b) = self.b.iter_mut().find(|b| !b.vivo) else { return };
        *b = Brillo { vivo: true, nuevo: true, manos, ..B0 };
        for e in b.emit.iter_mut() {
            e.iniciar(c);
            e.mask |= if manos { 2 } else { 1 };
            e.fijar_nodo(manos as usize, 0x36);
        }
        b.colocar(ctx);
    }

    /// Un paso de 30 Hz. `come`: acaba de absorber un disparo; `chupa`: el agarre está robando; `fuego`: su animación pasó
    /// por un evento 0x400.
    pub fn paso(&mut self, come: bool, chupa: bool, fuego: bool, ctx: &Ctx, p: &mut Partes) {
        let Some(c) = self.conj else { return };
        if come {
            self.empezar(&c, true, ctx);
        }
        if chupa && !self.b.iter().any(|b| b.vivo && !b.manos) {
            self.empezar(&c, false, ctx);
        }
        for b in self.b.iter_mut().filter(|b| b.vivo) {
            // EftAbsorb_PostUpdate: las manos acaban solas cuando no queda ninguna partícula
            if !core::mem::take(&mut b.nuevo) {
                let quedan = b.emit[0].vivas(&c, p);
                b.emit[1].vivas(&c, p);
                b.acaba |= b.manos && !quedan;
                b.emit.iter_mut().for_each(|e| e.mask = 0);
            }
            b.acaba |= !b.manos && !chupa;
            b.colocar(ctx);
            for i in 0..if b.manos { 2 } else { 1 } {
                let e = &mut b.emit[i];
                e.mask |= if b.manos { 2 } else { fuego as u32 };
                let cx = Ctx { escala: 1.0, dir: b.dir[i], pos: b.pos[i], ..*ctx };
                e.refrescar_nodos(&cx);
                e.crear_partes(&c, p, &cx, b.acaba, false, u32::MAX);
            }
            if b.acaba {
                b.t += 1.0;
                b.vivo = b.t < c.end_frames();
            }
        }
    }

    pub fn vivos(&self) -> usize {
        self.b.iter().filter(|b| b.vivo).count()
    }
}
