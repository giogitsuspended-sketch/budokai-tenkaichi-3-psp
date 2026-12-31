//! Texto con el GE: la fuente 8x8 de rust-psp (`assets/debugfont.bin`, 96 caracteres ASCII desde el espacio,
//! un byte por fila, bit 0 = píxel izquierdo) se convierte al arrancar en una textura de 128x64 (blanco con alfa)
//! y cada cadena se dibuja como una tira de sprites en una sola llamada.
//! Sustituye a `sceGuDebugPrint`, que escribe con la CPU en la VRAM y PPSSPP no lo muestra.

use core::ffi::c_void;
use psp::Align16;
use psp::sys::{
    self, GuPrimitive, GuState, MipmapLevel, TextureColorComponent, TextureEffect, TextureFilter, TexturePixelFormat,
    VertexType,
};

use crate::Stats;

static FUENTE: [u8; 768] = *include_bytes!("../../assets/debugfont.bin");
const TW: usize = 128;
const TH: usize = 64;
static mut TEX: Align16<[u32; TW * TH]> = Align16([0; TW * TH]);

#[repr(C, align(4))]
struct VT {
    u: i16,
    v: i16,
    color: u32,
    x: i16,
    y: i16,
    z: i16,
    _p: i16,
}

pub unsafe fn init() {
    unsafe {
        let tex = &mut (*(&raw mut TEX)).0;
        for c in 0..96 {
            let (cx, cy) = ((c % 16) * 8, (c / 16) * 8);
            for row in 0..8 {
                let bits = FUENTE[c * 8 + row];
                for col in 0..8 {
                    if bits & (1 << col) != 0 {
                        tex[(cy + row) * TW + cx + col] = 0xffffffff;
                    }
                }
            }
        }
        // las letras de la barra «Debug Info» (fuente msx), de la 128 en adelante: las dos filas de abajo de la textura
        for (i, d) in crate::barra_depuracion::DIBUJOS.iter().enumerate() {
            let (cx, cy) = ((i % 16) * 8, 48 + (i / 16) * 8);
            for (row, bits) in d.iter().enumerate() {
                for col in (0..8).filter(|col| bits & (0x80 >> col) != 0) {
                    tex[(cy + row) * TW + cx + col] = 0xffffffff;
                }
            }
        }
        sys::sceKernelDcacheWritebackAll();
    }
}

/// Dibuja `s` (terminada en 0 o no) en píxeles de pantalla; caracteres fuera de ASCII se ven como '?'.
pub unsafe fn dibujar(x: i32, y: i32, color: u32, s: &[u8], st: &mut Stats) {
    let n = s.iter().position(|&b| b == 0).unwrap_or(s.len());
    if n == 0 {
        return;
    }
    unsafe {
        let v = sys::sceGuGetMemory((n * 2 * core::mem::size_of::<VT>()) as i32) as *mut VT;
        for (i, &b) in s[..n].iter().enumerate() {
            let c = if (32..160).contains(&b) { (b - 32) as i16 } else { (b'?' - 32) as i16 };
            let (u, vv) = ((c % 16) * 8, (c / 16) * 8);
            let px = (x + i as i32 * 8) as i16;
            *v.add(i * 2) = VT { u, v: vv, color, x: px, y: y as i16, z: 0, _p: 0 };
            *v.add(i * 2 + 1) = VT { u: u + 8, v: vv + 8, color, x: px + 8, y: (y + 8) as i16, z: 0, _p: 0 };
        }
        sys::sceGuEnable(GuState::Texture2D);
        sys::sceGuTexMode(TexturePixelFormat::Psm8888, 0, 0, 0);
        sys::sceGuTexImage(MipmapLevel::None, TW as i32, TH as i32, TW as i32, &raw const TEX as *const c_void);
        sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
        sys::sceGuTexFilter(TextureFilter::Nearest, TextureFilter::Nearest);
        sys::sceGuDrawArray(
            GuPrimitive::Sprites,
            VertexType::TEXTURE_16BIT | VertexType::COLOR_8888 | VertexType::VERTEX_16BIT | VertexType::TRANSFORM_2D,
            (n * 2) as i32,
            core::ptr::null(),
            v as *const c_void,
        );
        sys::sceGuDisable(GuState::Texture2D);
    }
    st.llamadas += 1;
}
