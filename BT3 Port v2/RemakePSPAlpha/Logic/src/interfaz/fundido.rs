//! Fundido entre planos (ScrXfade_*, src/battle/stg_b.c): el último cuadro terminado se guarda y se dibuja encima de la
//! escena nueva con el alfa de 128 a 0 (rampa lineal, 30 actualizaciones por segundo). Lo pide la secuencia del combate
//! en cada cambio de plano de las entradas y del final (1 s; btl_seq.c), con la pantalla entera, HUD incluido.
//!
//! El juego guarda 512 × 448 en dos búferes de 0x60090 bytes que pide al empezar y suelta al acabar; aquí, 480 × 272 en
//! 16 bits (278 KB), también solo mientras dura. Sin memoria, el cambio es seco.

use crate::Stats;
use crate::aviso_boton::Ramp;
use core::ffi::c_void;
use psp::sys::{
    self, BlendFactor, BlendOp, GuPrimitive, GuState, MipmapLevel, SceSysMemBlockTypes, SceSysMemPartitionId, SceUid,
    TextureColorComponent, TextureEffect, TextureFilter, TexturePixelFormat, VertexType,
};

const ANCHO: usize = 480;
const ALTO: usize = 272;
/// Paso entre filas de la copia y de los búferes de pantalla.
const FILA: usize = 512;
const TAM: u32 = (FILA * ALTO * 2) as u32;

pub struct Fundido {
    bloque: Option<SceUid>,
    base: *mut u16,
    rampa: Ramp,
    alfa: f32,
}

impl Fundido {
    pub const fn nuevo() -> Fundido {
        Fundido { bloque: None, base: core::ptr::null_mut(), rampa: Ramp::CERO, alfa: 0.0 }
    }

    /// ScrXfade_RequestCapture + ScrXfade_Start: copia `pantalla` (el búfer que se está viendo, 32 bits en la VRAM) y
    /// empieza el fundido. El llamador ya ha esperado al GE (`esperar_ge`): puede estar leyendo la copia anterior.
    pub unsafe fn empezar(&mut self, pantalla: *const u32, seg: f32) {
        unsafe {
            if self.bloque.is_none() {
                let b = sys::sceKernelAllocPartitionMemory(SceSysMemPartitionId::SceKernelPrimaryUserPartition,
                    b"fundido\0".as_ptr(), SceSysMemBlockTypes::High, TAM + 64, core::ptr::null_mut());
                if b.0 < 0 {
                    return;
                }
                self.bloque = Some(b);
                self.base = ((sys::sceKernelGetBlockHeadAddr(b) as usize + 63) & !63) as *mut u16;
            }
            for y in 0..ALTO {
                for x in 0..ANCHO {
                    // 8888 (ABGR) -> 5650
                    let c = *pantalla.add(y * FILA + x);
                    *self.base.add(y * FILA + x) =
                        ((c >> 3 & 0x1F) | (c >> 10 & 0x3F) << 5 | (c >> 19 & 0x1F) << 11) as u16;
                }
            }
            sys::sceKernelDcacheWritebackRange(self.base as *const c_void, TAM);
        }
        self.rampa.empezar(seg, 1.0, 0.0);
        self.alfa = 1.0;
    }

    /// ¿Hay memoria que soltar? (el fundido acabó; antes, `esperar_ge`)
    pub fn acabado(&self) -> bool {
        self.bloque.is_some() && self.alfa <= 0.0
    }

    /// ScrXfade_FreeBuffers.
    pub unsafe fn soltar(&mut self) {
        if let Some(b) = self.bloque.take() {
            unsafe { sys::sceKernelFreePartitionMemory(b) };
        }
        self.base = core::ptr::null_mut();
        self.alfa = 0.0;
    }

    /// ScrXfade_Update, a 30 Hz.
    pub fn paso(&mut self) {
        if self.alfa > 0.0 {
            self.alfa = if self.rampa.avanzar() { 0.0 } else { self.rampa.valor };
        }
    }

    /// ScrXfade_Draw, encima de la escena y debajo del HUD, en tiras de 64 píxeles (la caché de texturas del GE).
    pub unsafe fn dibujar(&self, st: &mut Stats) {
        if self.alfa <= 0.0 || self.bloque.is_none() {
            return;
        }
        #[repr(C)]
        struct V {
            u: i16,
            v: i16,
            x: i16,
            y: i16,
            z: i16,
        }
        const TIRAS: usize = ANCHO.div_ceil(64);
        unsafe {
            sys::sceGuDisable(GuState::DepthTest);
            sys::sceGuDisable(GuState::Lighting);
            sys::sceGuDisable(GuState::AlphaTest);
            sys::sceGuEnable(GuState::Texture2D);
            sys::sceGuEnable(GuState::Blend);
            let a = (self.alfa * 255.0) as u32;
            let gris = |a: u32| a | a << 8 | a << 16;
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::Fix, BlendFactor::Fix, gris(a), gris(255 - a));
            sys::sceGuTexMode(TexturePixelFormat::Psm5650, 0, 0, 0);
            sys::sceGuTexImage(MipmapLevel::None, 512, 512, FILA as i32, self.base as *const c_void);
            sys::sceGuTexFunc(TextureEffect::Replace, TextureColorComponent::Rgb);
            sys::sceGuTexFilter(TextureFilter::Nearest, TextureFilter::Nearest);
            let v = sys::sceGuGetMemory((TIRAS * 2 * core::mem::size_of::<V>()) as i32) as *mut V;
            for k in 0..TIRAS {
                let (x0, x1) = ((k * 64) as i16, ((k * 64 + 64).min(ANCHO)) as i16);
                *v.add(k * 2) = V { u: x0, v: 0, x: x0, y: 0, z: 0 };
                *v.add(k * 2 + 1) = V { u: x1, v: ALTO as i16, x: x1, y: ALTO as i16, z: 0 };
            }
            sys::sceGuDrawArray(GuPrimitive::Sprites, VertexType::TEXTURE_16BIT | VertexType::VERTEX_16BIT
                | VertexType::TRANSFORM_2D, (TIRAS * 2) as i32, core::ptr::null(), v as *const c_void);
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
            sys::sceGuDisable(GuState::Texture2D);
        }
        st.llamadas += 1;
    }
}
