//! Dibujo de las líneas de velocidad (EftSpdLine, eft_m.c) y del polvo del suelo (EftGndDust, eft_z.c / eft_aa.c) en el
//! GE, con las texturas de assets/combate_fx.bin. Solo en la PSP.
//!
//! Formato de combate_fx.bin (Scripts/extraccion/export_psp_combate_fx.py): "BTFX", versión 1, 35, 0; desplazamiento y
//! largo de las hojas de líneas y de polvo; 35 x 8 bytes con los colores de luz de cada escenario; las dos hojas BT3T.

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, GuPrimitive, GuState, TextureColorComponent, TextureEffect, TextureFilter,
    VertexType};

use crate::combate_fx::CombateFx;
use crate::lineas_vel::Linea;
use crate::polvo::{ejes_orientados, Cuadro, MAX_PIEZAS};
use crate::ptcl::{cruz, esc, norm, res, sum, V3};
use crate::texpack::{self, Paquete};
use crate::Stats;

pub struct Hojas {
    lineas: Paquete,
    polvo: Paquete,
    luces: &'static [u8],
}

impl Hojas {
    /// Los dos colores de luz del escenario `esc` (gris si no hay escenario).
    pub fn luz(&self, esc: Option<usize>) -> [u8; 8] {
        let mut r = [0x80, 0x80, 0x80, 0x78, 0x80, 0x80, 0x80, 0x78];
        if let Some(b) = esc.and_then(|e| self.luces.get(e * 8..e * 8 + 8)) {
            r.copy_from_slice(b);
        }
        r
    }
}

/// Lee assets/combate_fx.bin en `buf` (alineado a 16). None si falta o no es válido: sin estos efectos.
pub unsafe fn cargar(buf: &'static mut [u8]) -> Option<Hojas> {
    unsafe {
        let fd = crate::mods::abrir(b"assets/combate_fx.bin\0".as_ptr(), sys::IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return None;
        }
        let n = sys::sceIoRead(fd, buf.as_mut_ptr() as *mut c_void, buf.len() as u32).max(0) as usize;
        sys::sceIoClose(fd);
        sys::sceKernelDcacheWritebackAll();
        let b: &'static [u8] = &buf[..n];
        if n < 320 || &b[..4] != b"BTFX" || b[4] != 1 {
            return None;
        }
        let r = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as usize;
        let hoja = |o: usize| b.get(r(o)..r(o).checked_add(r(o + 4))?).and_then(texpack::desde_memoria);
        Some(Hojas { lineas: hoja(16)?, polvo: hoja(24)?, luces: &b[32..32 + 35 * 8] })
    }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
struct Vt {
    u: f32,
    v: f32,
    color: u32,
    x: f32,
    y: f32,
    z: f32,
}

/// Dos triángulos de un cuadro con las esquinas (0, 0), (1, 0), (0, 1), (1, 1) de la textura, del juego al port.
unsafe fn cuadro(d: *mut Vt, e: [V3; 4], color: u32) {
    const UV: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    for (n, k) in [0usize, 1, 2, 2, 1, 3].into_iter().enumerate() {
        unsafe {
            *d.add(n) = Vt { u: UV[k][0], v: UV[k][1], color, x: e[k][0] * 0.1, y: -e[k][1] * 0.1, z: -e[k][2] * 0.1 };
        }
    }
}

/// RGBA en escala del GS al color del vértice: el RGB lo dobla Fragment2X y el alfa se dobla aquí.
fn color(c: [f32; 4]) -> u32 {
    let b = |x: f32| x.clamp(0.0, 255.0) as u32;
    b(c[0]) | b(c[1]) << 8 | b(c[2]) << 16 | b(c[3] * 2.0) << 24
}

unsafe fn lote(n: usize, vt: *mut Vt, st: &mut Stats) {
    unsafe {
        sys::sceGumDrawArray(GuPrimitive::Triangles,
            VertexType::TEXTURE_32BITF | VertexType::COLOR_8888 | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_3D,
            (n * 6) as i32, core::ptr::null_mut(), vt as *const c_void);
    }
    st.llamadas += 1;
    st.triangulos += n as u32 * 2;
}

unsafe fn memoria(n: usize) -> *mut Vt {
    unsafe { sys::sceGuGetMemory((n * 6 * core::mem::size_of::<Vt>()) as i32) as *mut Vt }
}

/// Estado del GE para los cuadros de este archivo, y su vuelta atrás.
unsafe fn estado() {
    unsafe {
        sys::sceGuDisable(GuState::Lighting);
        sys::sceGuEnable(GuState::Texture2D);
        sys::sceGuEnable(GuState::Blend);
        sys::sceGuEnable(GuState::DepthTest);
        sys::sceGuDepthMask(1);
        sys::sceGuEnable(GuState::Fragment2X);
        sys::sceGuEnable(GuState::AlphaTest);
        sys::sceGuAlphaFunc(sys::AlphaFunc::Greater, 4, 0xff);
        sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
        sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
        sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
        sys::sceGuTexScale(1.0, 1.0);
        sys::sceGuTexOffset(0.0, 0.0);
        sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
        sys::sceGumMatrixMode(sys::MatrixMode::Model);
        sys::sceGumLoadIdentity();
    }
}

unsafe fn acabar() {
    unsafe {
        sys::sceGuDepthMask(0);
        sys::sceGuDisable(GuState::Fragment2X);
        sys::sceGuDisable(GuState::AlphaTest);
        sys::sceGuDisable(GuState::Texture2D);
        sys::sceGuDisable(GuState::Blend);
    }
}

/// Los trozos de un objeto roto (EftKiObj_DrawFrags): cuadros de cara a la cámara, girados `ang`, con la textura `tex`.
#[inline(never)]
pub unsafe fn trozos(tex: &texpack::Paquete, t: impl Iterator<Item = (crate::kb_sueltos::Trozo, f32)>, ojo: V3, mira: V3,
                     arriba: V3, st: &mut Stats) {
    unsafe {
        const MAX: usize = 20;
        let vt = memoria(MAX);
        if vt.is_null() || !tex.usar(0, 0) {
            return;
        }
        estado();
        let fwd = norm(res(mira, ojo));
        let der = norm(cruz(arriba, fwd));
        let arr = norm(cruz(fwd, der));
        let mut n = 0;
        for (t, ang) in t.take(MAX) {
            let (s, co) = (psp::math::sinf(ang), psp::math::cosf(ang));
            let x = esc(sum(esc(der, co), esc(arr, s)), t.lado);
            let y = esc(res(esc(arr, co), esc(der, s)), t.lado);
            cuadro(vt.add(n * 6), [sum(res(t.pos, x), y), sum(sum(t.pos, x), y), res(res(t.pos, x), y), res(sum(t.pos, x), y)],
                color([128.0; 4]));
            n += 1;
        }
        lote(n, vt, st);
        acabar();
    }
}

/// Dibuja las líneas y el polvo vivos. Cámara en coordenadas del juego: `ojo`, `mira` y `arriba`.
#[inline(never)]
pub unsafe fn dibujar(f: &CombateFx, h: &Hojas, ojo: V3, mira: V3, arriba: V3, st: &mut Stats) {
    unsafe {
        let nl = f.lineas.estelas().iter().chain(f.lineas.rachas()).filter(|l| l.viva).count();
        // (cuadros de la hoja 0, de la 2): una sola pasada por las piezas
        let mut piezas = [None::<Cuadro>; MAX_PIEZAS];
        let mut np = [0usize; 2];
        if f.polvo.hay() {
            for (s, c) in piezas.iter_mut().zip(f.polvo.cuadros(ojo)) {
                np[c.dir.is_some() as usize] += 1;
                *s = Some(c);
            }
        }
        let nd = f.desv.vivas().count();
        if nl + nd + np[0] + np[1] == 0 {
            return;
        }
        estado();
        let fwd = norm(res(mira, ojo));
        if np[0] + np[1] > 0 {
            // ejes de la vista (EftGfx_DrawSprite): el sprite gira en su plano
            let der = norm(cruz(arriba, fwd));
            let arr = norm(cruz(fwd, der));
            for (tanda, (tex, n)) in [(2usize, np[1]), (0, np[0])].into_iter().enumerate() {
                if n == 0 || !h.polvo.usar(tex, tex) {
                    continue;
                }
                let vt = memoria(n);
                if vt.is_null() {
                    break;
                }
                let de_tanda = |c: &&Cuadro| c.dir.is_some() == (tanda == 0);
                for (i, c) in piezas.iter().flatten().filter(de_tanda).enumerate() {
                    let e = match c.dir {
                        Some(d) => {
                            let (x, z) = ejes_orientados(d, fwd);
                            let (x, z) = (esc(x, c.tam[0] * 0.5), esc(z, c.tam[1]));
                            [sum(res(c.pos, x), z), sum(sum(c.pos, x), z), res(c.pos, x), sum(c.pos, x)]
                        }
                        None => {
                            let (s, co) = (psp::math::sinf(c.ang), psp::math::cosf(c.ang));
                            let x = esc(sum(esc(der, co), esc(arr, s)), c.tam[0] / 16.0);
                            let y = esc(res(esc(arr, co), esc(der, s)), c.tam[1] / 16.0);
                            [sum(res(c.pos, x), y), sum(sum(c.pos, x), y), res(res(c.pos, x), y), res(sum(c.pos, x), y)]
                        }
                    };
                    cuadro(vt.add(i * 6), e, color(c.color));
                }
                lote(n, vt, st);
            }
        }
        if nl + nd > 0 && h.lineas.usar(0, 0) {
            let vt = memoria(nl + nd);
            if !vt.is_null() {
                let mut i = 0;
                // EftShotFx_DrawLines: negras, con su alfa
                let der = norm(cruz(arriba, fwd));
                let arr = norm(cruz(fwd, der));
                for r in f.desv.vivas() {
                    cuadro(vt.add(i * 6), r.esquinas(ojo, der, arr), color([0.0, 0.0, 0.0, r.alfa]));
                    i += 1;
                }
                // EftSpdLine_Draw: cada extremo con su propio lado, perpendicular a la línea y a la cámara
                let lado = |l: &Linea, p: V3| esc(norm(cruz(l.dir, norm(res(ojo, p)))), l.ancho);
                for (negra, t) in [(false, f.lineas.estelas()), (true, f.lineas.rachas())] {
                    let rgb = if negra { 0.0 } else { 255.0 };
                    for l in t.iter().filter(|l| l.viva) {
                        let (a, b) = if negra { (l.pos, l.cola) } else { (l.cola, l.pos) };
                        let (la, lb) = (lado(l, a), lado(l, b));
                        cuadro(vt.add(i * 6), [sum(a, la), res(a, la), sum(b, lb), res(b, lb)],
                            color([rgb, rgb, rgb, l.alfa]));
                        i += 1;
                    }
                }
                lote(nl + nd, vt, st);
            }
        }
        acabar();
    }
}
