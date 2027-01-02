//! El aviso de botón del combate: la parte HudPrompt del HUD, nodo 24 (src/battle/hud_e_b.c, HudPrompt_UpdateButton /
//! DrawButton), con las texturas originales (`assets/hud_boton_tex.bin`; Scripts/extraccion/export_psp_hud_boton.py):
//! - machacar ○ (flag 0xE7: aturdido, paralizado, sin ki, derribado con poca vida, saliendo volando): el botón se hunde
//!   y se suelta sobre la llama naranja, que late;
//! - el botón de un choque (flags 0xE9..0xEC): hundido, con la mano que lo señala;
//! - girar el stick (flag 0xE6): el stick da vueltas.
//!
//! Igual que el juego: el nodo en (64, 384) de la pantalla de 512 × 448, los mismos estados, rampas, tamaños y alfas,
//! una actualización por cada 30 Hz (`paso`). Solo el lado 0: el 1 es de la pantalla partida. Con el mando analógico
//! (la PSP tiene stick) el dibujo de girar es siempre el del stick, no el de la cruceta (estado del mando 1).
//! La pantalla es la de `hud.rs`: 512 × 448 sin estirar, pegada a la izquierda.
//!
//! Sin portar: el aviso del guion (nodo 25). La fila de botones de las técnicas (nodo 26), en `fila_botones.rs`.

use crate::Stats;
use crate::texpack::Paquete;
use core::ffi::c_void;
use psp::sys::{
    self, BlendFactor, BlendOp, GuPrimitive, GuState, TextureColorComponent, TextureEffect, TextureFilter, VertexType,
};

const SX: f32 = 272.0 / 448.0 * (4.0 / 3.0) / (512.0 / 448.0);
const SY: f32 = 272.0 / 448.0;
const NODO: (i32, i32) = (64, 384);

/// Entradas del paquete: la llama, la mano y ○ (detrás, □, △ y ×: definiciones 20..23 de D_002C6838).
const T_LLAMA: usize = 0;
const T_MANO: usize = 7;
const T_CIRCULO: usize = 9;

/// Lo que se pide (HudPrompt_SetButton: columna del botón + 4 × estilo, o 12).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pide {
    /// ○ pulsado una y otra vez (estilo 0).
    Machacar,
    /// Lo mismo con otro botón (0..3 = ○ × △ □): los choques con □ de los ajustes de PSP. No está en el juego.
    MachacarCon(u8),
    /// El botón de un choque, 0..3 = ○ × △ □ (bits 0x1B..0x1E de la palabra de botones), mantenido (estilo 1).
    Boton(u8),
    /// Girar el stick (12).
    Girar,
}

/// Ramp (Ramp_Start / Ramp_Step, src/sys/ramp.c), como en `hud.rs`.
#[derive(Clone, Copy)]
pub struct Ramp {
    cuadros: f32,
    paso: f32,
    pub valor: f32,
    meta: f32,
}

impl Ramp {
    pub const CERO: Ramp = Ramp { cuadros: 0.0, paso: 0.0, valor: 0.0, meta: 0.0 };

    pub fn empezar(&mut self, seg: f32, de: f32, a: f32) {
        self.cuadros = seg * 30.0;
        self.valor = de;
        self.meta = a;
        self.paso = (a - de) / self.cuadros;
    }

    pub fn avanzar(&mut self) -> bool {
        self.cuadros -= 1.0;
        if self.cuadros <= 0.0001 {
            self.valor = self.meta;
            return true;
        }
        self.valor += self.paso;
        if (self.paso > 0.0) == (self.valor > self.meta) {
            self.valor = self.meta;
        }
        false
    }
}

/// HudPromptIcon con la definición de los cuatro botones: celda de 32, 21 de ancho, dos fotogramas (suelto y pulsado)
/// de tres cuentas.
#[derive(Clone, Copy)]
struct Icono {
    /// -1: acabó la vuelta y sigue a la vista `ultimo`.
    fot: i32,
    reloj: i32,
    ultimo: i32,
}

impl Icono {
    const CUENTAS: [i32; 6] = [3, 3, 0, 0, 0, 0];

    /// HudPrompt_ApplyIconDef con el modo 2 (todos los fotogramas) y `restart`: el fotograma que se ve.
    fn aplicar(&mut self) -> i32 {
        if self.fot < 0 {
            self.fot = 0;
            self.reloj = 0;
        }
        if self.reloj >= Self::CUENTAS[self.fot as usize] {
            self.ultimo = self.fot;
            self.fot += 1;
            self.reloj = 0;
            if Self::CUENTAS[self.fot as usize] == 0 {
                self.fot = -1;
            }
        }
        if self.fot < 0 { self.ultimo } else { self.fot }
    }
}

/// Un sprite de un nodo (HudSprite): su rectángulo respecto al nodo, sus texeles, su color (0x80, neutro) y su alfa
/// (0x80, opaco; 0, oculto). También lo usa `aviso_final.rs`.
#[derive(Clone, Copy)]
pub struct Spr {
    tex: usize,
    /// Entrada con la paleta (HudSprite_SetTex: la segunda palabra).
    pal: usize,
    r: [i32; 4],
    uv: [i32; 4],
    pub color: [u8; 3],
    pub alfa: u8,
}

impl Spr {
    pub const NADA: Spr = Spr { tex: 0, pal: 0, r: [0; 4], uv: [0; 4], color: [0x80; 3], alfa: 0 };

    /// HudSprite_SetRect + HudSprite_Center + HudSprite_SetUv de los texeles (u0, v0)..(u0 + w, v0 + h).
    pub fn nuevo(tex: usize, u0: i32, v0: i32, w: i32, h: i32) -> Spr {
        let (cx, cy) = ((u0 + u0 + w) / 2, (v0 + v0 + h) / 2);
        Spr { tex, pal: tex, r: [u0 - cx, v0 - cy, u0 + w - cx, v0 + h - cy], uv: [u0, v0, u0 + w, v0 + h], ..Spr::NADA }
    }

    /// HudSprite_Scale (respecto al nodo, truncando como el C).
    pub fn escalar(mut self, s: f32) -> Spr {
        for v in &mut self.r {
            *v = (*v as f32 * s) as i32;
        }
        self
    }

    /// La paleta de otra entrada.
    pub fn paleta(self, pal: usize) -> Spr {
        Spr { pal, ..self }
    }

    /// HudSprite_Move.
    pub fn mover(mut self, dx: i32, dy: i32) -> Spr {
        self.r = [self.r[0] + dx, self.r[1] + dy, self.r[2] + dx, self.r[3] + dy];
        self
    }
}

pub struct AvisoBoton {
    /// btn.kind: lo que está a la vista (también mientras se apaga).
    clase: Option<Pide>,
    /// btnState.
    estado: i32,
    /// btn.value del stick: su textura, 1..6, y btn.flip.
    valor: i32,
    vuelta: bool,
    icono: Icono,
    /// btnRamp y btnPulse. (btnBlink, el brillo de los avisos de soltar, no hace falta: empieza en 1 y no avanza.)
    rampa: Ramp,
    latido: Ramp,
    /// Llama, botón y mano, en el orden de HudPrompt_DrawButton.
    spr: [Spr; 3],
}

impl AvisoBoton {
    pub const fn nuevo() -> Self {
        AvisoBoton {
            clase: None,
            estado: 0,
            valor: 1,
            vuelta: false,
            icono: Icono { fot: 0, reloj: 0, ultimo: 0 },
            rampa: Ramp::CERO,
            latido: Ramp::CERO,
            spr: [Spr::NADA; 3],
        }
    }

    /// ¿Hay algo a la vista?
    pub fn visible(&self) -> bool {
        self.estado != 0
    }

    /// Una actualización de 30 Hz: HudPrompt_SetButton o HudPrompt_ClearButton (hud_a.c:469) y HudPrompt_UpdateButton.
    pub fn paso(&mut self, pide: Option<Pide>) {
        let puesto = (1..39).contains(&self.estado);
        match pide {
            Some(p) if !puesto || self.clase != pide => {
                self.clase = pide;
                self.vuelta = false;
                self.estado = match p {
                    Pide::Machacar | Pide::MachacarCon(_) => 1,
                    Pide::Boton(_) => 4,
                    Pide::Girar => 10,
                };
                if p == Pide::Girar {
                    self.valor = 1;
                }
            }
            Some(_) => {}
            None if puesto => self.estado = 40,
            None => {}
        }
        self.actualizar();
    }

    /// HudPrompt_UpdateButton: los estados que usa el combate (sin el 7..9, soltar, que no lo pide nadie).
    fn actualizar(&mut self) {
        let mut alfa = 1.0;
        let mut mano = false;
        if matches!(self.estado, 1 | 4 | 10) {
            self.rampa.empezar(0.28, 0.0, 1.0);
            self.latido.empezar(0.1, 1.0, 0.0);
            if self.estado != 10 {
                self.icono.reloj = 0;
            }
            if self.estado == 4 {
                self.icono.fot = 1;
            }
            self.estado += 1;
        }
        match self.estado {
            2 => {
                if self.rampa.avanzar() {
                    self.estado = 3;
                }
                alfa = self.rampa.valor;
            }
            3 => self.icono.reloj += 1,
            5 => {
                mano = true;
                if self.rampa.avanzar() {
                    self.estado = 6;
                }
                alfa = self.rampa.valor;
            }
            6 => mano = true,
            11 => {
                if self.rampa.avanzar() {
                    self.valor += 1;
                    self.estado = 12;
                }
                alfa = self.rampa.valor;
            }
            12..=27 => {
                // cada dibujo dura 0.03 s, menos de una actualización: la rampa empieza y acaba en la misma. Los pares
                // 12..18 suben de dibujo y los 20..26 vuelven, en espejo
                self.valor += if self.estado < 20 { 1 } else { -1 };
                self.estado += 2;
                if self.estado == 20 {
                    self.vuelta = true;
                } else if self.estado == 28 {
                    self.estado = 12;
                    self.vuelta = false;
                }
            }
            40 | 41 => {
                if self.estado == 40 {
                    self.rampa.empezar(0.28, 1.0, 0.0);
                    self.estado = 41;
                }
                if self.rampa.avanzar() {
                    self.estado = 42;
                }
                alfa = self.rampa.valor;
            }
            _ => {
                self.clase = None;
                self.estado = 0;
                return;
            }
        }
        let girar = self.clase == Some(Pide::Girar);
        let mut icono = if girar {
            Spr::nuevo(self.valor as usize, 0, 0, 64, 64)
        } else {
            let t = match self.clase {
                Some(Pide::Boton(b) | Pide::MachacarCon(b)) => [0, 3, 2, 1][(b & 3) as usize],
                _ => 0,
            };
            let f = self.icono.aplicar();
            Spr::nuevo(T_CIRCULO + t, (f % 2) * 32, (f / 2) * 32, 21, 32).escalar(1.44)
        };
        if self.vuelta {
            icono.uv.swap(0, 2); // HudSprite_SetMirror
        }
        // la llama late entre 1.2 y 1.6 veces su tamaño, 0.1 s cada vez
        if self.latido.avanzar() {
            let v = self.latido.valor;
            self.latido.empezar(0.1, v, 1.0 - v);
        }
        let t = (self.latido.valor * 0.4 + 1.2) * if girar { 1.2 } else { 1.0 };
        let mut llama = Spr::nuevo(T_LLAMA, 0, 0, 64, 64).escalar(t).mover(1, -2);
        let mut dedo = Spr::nuevo(T_MANO, 0, 0, 32, 32).mover(0, -24);
        llama.alfa = (alfa * 128.0) as u8;
        icono.alfa = llama.alfa;
        dedo.alfa = if mano { (alfa * alfa * 128.0) as u8 } else { 0 };
        self.spr = [llama, icono, dedo];
    }

    /// HudPrompt_DrawButton, fuera del bucle de pasos.
    pub unsafe fn dibujar(&self, tex: &Paquete, st: &mut Stats) {
        if !self.visible() {
            return;
        }
        unsafe {
            preparar();
            for s in &self.spr {
                pintar(tex, s, NODO, false, st);
            }
            sys::sceGuDisable(GuState::Texture2D);
        }
    }
}

/// Estado del GE para `pintar`: 2D con textura, mezcla normal (ALPHA_1 = 0x44) y filtro lineal (TEX1_1 = 0x60).
pub unsafe fn preparar() {
    unsafe {
        sys::sceGuDisable(GuState::DepthTest);
        sys::sceGuDisable(GuState::Lighting);
        sys::sceGuDisable(GuState::AlphaTest);
        sys::sceGuDisable(GuState::StencilTest);
        sys::sceGuEnable(GuState::Blend);
        sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
        sys::sceGuEnable(GuState::Texture2D);
        sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
        sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
        sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
    }
}

/// HudSprite_Draw de un sprite del nodo (x, y) de la pantalla de 512 × 448: pegada a la izquierda o, `centrada`,
/// alrededor de x = 256.
pub unsafe fn pintar(tex: &Paquete, s: &Spr, nodo: (i32, i32), centrada: bool, st: &mut Stats) {
    unsafe { pintar_girado(tex, s, nodo, 0.0, centrada, st) }
}

/// Lo mismo con el nodo girado `giro` radianes (HudNode_SetRot).
pub unsafe fn pintar_girado(tex: &Paquete, s: &Spr, nodo: (i32, i32), giro: f32, centrada: bool, st: &mut Stats) {
    unsafe {
        if s.alfa == 0 || !tex.usar(s.tex, s.pal) {
            return;
        }
        // el color neutro del PS2 (0x80) es 255
        let doble = |c: u8| (c as u32 * 2).min(255);
        let color = doble(s.color[0]) | doble(s.color[1]) << 8 | doble(s.color[2]) << 16 | doble(s.alfa) << 24;
        let x0 = if centrada { 240.0 - 256.0 * SX } else { 0.0 };
        if giro != 0.0 {
            let (sn, cs) = (psp::math::sinf(giro), psp::math::cosf(giro));
            let v = sys::sceGuGetMemory(4 * core::mem::size_of::<V>() as i32) as *mut V;
            for k in 0..4 {
                let (i, j) = ((k & 1) * 2, (k >> 1) * 2 + 1);
                let (x, y) = (s.r[i] as f32, s.r[j] as f32);
                *v.add(k) = V {
                    u: s.uv[i] as f32,
                    v: s.uv[j] as f32,
                    color,
                    x: x0 + (nodo.0 as f32 + x * cs - y * sn) * SX,
                    y: (nodo.1 as f32 + x * sn + y * cs) * SY,
                    z: 0.0,
                };
            }
            sys::sceGuDrawArray(GuPrimitive::TriangleStrip, VertexType::TEXTURE_32BITF | VertexType::COLOR_8888
                | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_2D, 4, core::ptr::null(), v as *const c_void);
            st.llamadas += 1;
            return;
        }
        let v = sys::sceGuGetMemory(2 * core::mem::size_of::<V>() as i32) as *mut V;
        for k in 0..2 {
            *v.add(k) = V {
                u: s.uv[k * 2] as f32,
                v: s.uv[k * 2 + 1] as f32,
                color,
                x: x0 + (nodo.0 + s.r[k * 2]) as f32 * SX,
                y: (nodo.1 + s.r[k * 2 + 1]) as f32 * SY,
                z: 0.0,
            };
        }
        sys::sceGuDrawArray(GuPrimitive::Sprites, VertexType::TEXTURE_32BITF | VertexType::COLOR_8888
            | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_2D, 2, core::ptr::null(), v as *const c_void);
        st.llamadas += 1;
    }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
struct V {
    u: f32,
    v: f32,
    color: u32,
    x: f32,
    y: f32,
    z: f32,
}
