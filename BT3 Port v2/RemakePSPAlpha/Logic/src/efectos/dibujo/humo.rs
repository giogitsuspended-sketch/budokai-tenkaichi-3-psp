//! Dibujo del humo, los géiseres y la tormenta de los escenarios en el GE (EftSpr_DrawFlat, EftGeyser_DrawColumn, EftStorm_DrawBolts y
//! EftStorm_DrawRainLines), con la prueba de profundidad y sin escribirla, y la carga de e<NN>_humo.bin en su propia memoria. La lógica está en
//! efectos/humo.rs. Escrito por Claude para mofazz.

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, GuPrimitive, GuState, GuTexWrapMode, TextureColorComponent, TextureEffect, TextureFilter, VertexType};

use crate::humo::Estado;
use crate::ptcl::{a_recorte, ejes_pantalla, esc, proy_vista, proyectable, sum, V3};
use crate::texpack::Paquete;
use crate::Stats;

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
const TIPO: VertexType = VertexType::from_bits_truncate(VertexType::TEXTURE_32BITF.bits() | VertexType::COLOR_8888.bits() | VertexType::VERTEX_32BITF.bits()
    | VertexType::TRANSFORM_3D.bits());
/// Hasta cuántas veces la pantalla se dibuja una nube: la lista de los efectos puede repetirse con la cámara ya movida.
const BORDE: f32 = 1.5;
const TOPE: usize = 160 * 1024;
/// Lo que tiene que quedar libre después.
const MARGEN: usize = 64 * 1024;

static mut MEM: Option<(sys::SceUid, Paquete)> = None;
pub static mut E: Estado = Estado::nuevo();

pub fn hay() -> bool {
    unsafe { (*(&raw const MEM)).is_some() }
}

/// Los del escenario `esc`, y fuera los de antes: el GE ya no los usa.
pub unsafe fn cargar(esc: Option<usize>) {
    unsafe {
        let e = &mut *(&raw mut E);
        e.vaciar();
        if let Some((uid, _)) = (*(&raw mut MEM)).take() {
            sys::sceKernelFreePartitionMemory(uid);
        }
        let Some(esc) = esc else { return };
        let mut r = *b"assets/e00_humo.bin\0";
        (r[8], r[9]) = (b'0' + (esc / 10 % 10) as u8, b'0' + (esc % 10) as u8);
        let fd = crate::lector::abrir(r.as_ptr(), sys::IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return;
        }
        let tam = crate::lector::mover(fd, 0, sys::IoWhence::End).max(0) as usize;
        crate::lector::mover(fd, 0, sys::IoWhence::Set);
        let uid = if (64..=TOPE).contains(&tam) && sys::sceKernelMaxFreeMemSize() as usize >= tam + MARGEN {
            sys::sceKernelAllocPartitionMemory(sys::SceSysMemPartitionId::SceKernelPrimaryUserPartition, b"humo\0".as_ptr(),
                sys::SceSysMemBlockTypes::High, tam as u32 + 16, core::ptr::null_mut())
        } else {
            sys::SceUid(-1)
        };
        if uid.0 < 0 {
            crate::lector::cerrar(fd);
            crate::registro::linea(&[b"humo: sin memoria"]);
            return;
        }
        let p = (sys::sceKernelGetBlockHeadAddr(uid) as usize + 15) & !15;
        let b = core::slice::from_raw_parts_mut(p as *mut u8, tam);
        let n = crate::lector::leer(fd, b.as_mut_ptr() as *mut c_void, tam as u32);
        crate::lector::cerrar(fd);
        let tex = (n == tam as i32).then(|| e.cargar(b, sys::sceKernelGetSystemTimeLow())).flatten().and_then(|o| {
            crate::texpack::swizzlear(&mut b[o..]);
            crate::texpack::desde_memoria(&b[o..])
        });
        sys::sceKernelDcacheWritebackAll();
        match tex {
            Some(t) => MEM = Some((uid, t)),
            None => {
                e.vaciar();
                sys::sceKernelFreePartitionMemory(uid);
            }
        }
        crate::registro::linea(&[if hay() { b"humo del escenario: ok" } else { b"humo del escenario: no valido" }]);
    }
}

/// Con Fragment2X el color va tal cual (0x80 = 1) y el alfa se dobla.
fn color(c: V3, a: f32) -> u32 {
    let q = |x: f32| x.clamp(0.0, 255.0) as u32;
    q(c[0]) | q(c[1]) << 8 | q(c[2]) << 16 | q(a * 2.0) << 24
}

fn vt(p: V3, u: f32, v: f32, color: u32) -> Vt {
    Vt { u, v, color, x: p[0] * 0.1, y: -p[1] * 0.1, z: -p[2] * 0.1 }
}

unsafe fn soltar(tipo: GuPrimitive, m: *mut Vt, k: usize, st: &mut Stats) {
    unsafe {
        if k > 0 {
            sys::sceGumDrawArray(tipo, TIPO, k as i32, core::ptr::null_mut(), m as *const c_void);
            st.llamadas += 1;
            st.triangulos += k as u32 / 3;
        }
    }
}

/// `ojo`: el de la cámara, en coordenadas del juego. `oscuro`: el tinte de las técnicas (StgTint, 0..1).
#[inline(never)]
pub unsafe fn dibujar(ojo: V3, oscuro: f32, st: &mut Stats) {
    unsafe {
        let Some((_, tex)) = (*(&raw const MEM)).as_ref() else { return };
        let e = &*(&raw const E);
        // EftStage_GetTintScale: el brillo baja lo mismo que el tinte sube (100 de 128)
        let brillo = 1.0 - oscuro * 100.0 / 128.0;
        let mut n = [0usize; 8];
        let mut tramos = 0;
        e.tramos(ojo, brillo, &mut |_| tramos += 1);
        let pv = proy_vista();
        let [ex, ey] = ejes_pantalla(&pv);
        // una nube es paralela a la pantalla: sus esquinas están a la misma profundidad que su centro y a s x kx, s x ky de él
        let (o, a, b) = (a_recorte(&pv, &[0.0; 3]), a_recorte(&pv, &ex), a_recorte(&pv, &ey));
        let (kx, ky) = ((a[0] - o[0]).abs(), (b[1] - o[1]).abs());
        let (ver, nubes) = e.visibles(&mut |p, s| {
            let c = a_recorte(&pv, &p);
            let (x, y, w) = (c[0].abs(), c[1].abs(), c[3]);
            w > 0.0 && x - s * kx < BORDE * w && y - s * ky < BORDE * w
                // y la prueba del juego (`proyectable`) en las cuatro esquinas
                && (x + s * kx) * 240.0 < 2048.0 * w && (y + s * ky) * 136.0 < 2048.0 * w
        });
        e.hojas(brillo, &[0; crate::humo::MAX_HUMOS], &mut |h| n[(h.tex & 7) as usize] += 1);
        n[2] += nubes;
        if nubes == 0 && tramos == 0 && n == [0; 8] {
            return;
        }
        sys::sceGuDisable(GuState::Lighting);
        sys::sceGuDisable(GuState::CullFace);
        sys::sceGuEnable(GuState::Texture2D);
        sys::sceGuEnable(GuState::Blend);
        sys::sceGuEnable(GuState::DepthTest);
        sys::sceGuDepthMask(1);
        sys::sceGuEnable(GuState::Fragment2X);
        sys::sceGuEnable(GuState::AlphaTest);
        sys::sceGuAlphaFunc(sys::AlphaFunc::Greater, 0, 0xff);
        sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
        sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
        sys::sceGuTexScale(1.0, 1.0);
        sys::sceGuTexOffset(0.0, 0.0);
        sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
        sys::sceGumMatrixMode(sys::MatrixMode::Model);
        sys::sceGumLoadIdentity();
        let pide = |k: usize| sys::sceGuGetMemory((k * core::mem::size_of::<Vt>()) as i32) as *mut Vt;
        // los géiseres, con la textura 1, que se repite de abajo arriba
        if tramos > 0 && tex.usar(1, 1) {
            sys::sceGuTexWrap(GuTexWrapMode::Repeat, GuTexWrapMode::Repeat);
            let (m, mut k) = (pide(tramos * 6), 0);
            if !m.is_null() {
                e.tramos(ojo, brillo, &mut |t| {
                    if !t.p.iter().all(|v| proyectable(&pv, v)) {
                        return;
                    }
                    for i in [0usize, 1, 2, 1, 2, 3] {
                        *m.add(k) = vt(t.p[i], (i & 1) as f32, t.v[i >> 1], color(t.color, t.alfa[i >> 1]));
                        k += 1;
                    }
                });
                soltar(GuPrimitive::Triangles, m, k, st);
            }
        }
        sys::sceGuTexWrap(GuTexWrapMode::Clamp, GuTexWrapMode::Clamp);
        for t in 0..8usize {
            if n[t] == 0 || !tex.usar(t, t) {
                continue;
            }
            let (m, mut k) = (pide(n[t] * 6), 0);
            if m.is_null() {
                break;
            }
            e.hojas(brillo, &ver, &mut |h| {
                if (h.tex & 7) as usize != t {
                    return;
                }
                let q: [V3; 4] = core::array::from_fn(|i| sum(h.pos, sum(esc(ex, h.caja[(i & 1) * 2]), esc(ey, h.caja[(i >> 1) * 2 + 1]))));
                if t != 2 && !q.iter().all(|v| proyectable(&pv, v)) {
                    return;
                }
                let c = color([h.color[0], h.color[1], h.color[2]], h.color[3]);
                for i in [0usize, 1, 2, 1, 2, 3] {
                    *m.add(k) = vt(q[i], (i & 1) as f32, (i >> 1) as f32, c);
                    k += 1;
                }
            });
            soltar(GuPrimitive::Triangles, m, k, st);
        }
        sys::sceGuDisable(GuState::Texture2D);
        // la lluvia: rayas grises, 0x60 con alfa 0x20
        let mut gotas = 0;
        e.gotas(&mut |_, _| gotas += 1);
        if gotas > 0 {
            sys::sceGuDisable(GuState::Fragment2X);
            let (m, mut k) = (pide(gotas * 2), 0);
            if !m.is_null() {
                let c = color([96.0; 3], 32.0);
                e.gotas(&mut |a, b| {
                    if proyectable(&pv, &a) && proyectable(&pv, &b) {
                        (*m.add(k), *m.add(k + 1)) = (vt(a, 0.0, 0.0, c), vt(b, 0.0, 0.0, c));
                        k += 2;
                    }
                });
                soltar(GuPrimitive::Lines, m, k, st);
            }
        }
        sys::sceGuDepthMask(0);
        sys::sceGuDisable(GuState::Fragment2X);
        sys::sceGuDisable(GuState::AlphaTest);
        sys::sceGuDisable(GuState::Blend);
        sys::sceGuTexFunc(TextureEffect::Replace, TextureColorComponent::Rgba);
    }
}
