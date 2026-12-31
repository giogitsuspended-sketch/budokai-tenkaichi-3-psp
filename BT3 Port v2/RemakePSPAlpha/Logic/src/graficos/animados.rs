//! Los objetos animados de los escenarios 4, 12, 17, 18 y 27 (StgModel_DrawAnims, src/battle/stgm_a.c): el avión y el vehículo que dan
//! vueltas, las palmeras, lo que cuelga y las rocas que flotan. Las palmeras del 5 son `MECIDO`, en escenario.rs.
//!
//! Datos: assets/e<NN>_ani.bin (Scripts/extraccion/export_psp_animados.py, que explica el formato), en su propia memoria. Como en el
//! juego (Vu1Node_Animate, src/sys/vu1_packet.c), cada modelo es una cadena de nodos con una pista de claves que se unen en línea recta, y cada
//! vértice mezcla la matriz de su nodo y la del padre: aquí lo hace el GE con dos huesos. Avanza 2 fotogramas en cada paso de 30 Hz.
//! Escrito por Claude para mofazz.

use crate::escenario::{a_vista, triangulos_sin_aviso, Piramide, CERCA};
use crate::Stats;
use core::ffi::c_void;
use psp::sys::{self, ScePspFMatrix4, ScePspFVector4, VertexType};

const MAX_OBJ: usize = 16;
const MAX_NODOS: usize = 64;
const TOPE: usize = 512 * 1024;
/// Lo que tiene que quedar libre después de cargarlos: el ring del torneo es el escenario que menos deja (292 KB en PPSSPP, 200 seguidos).
const MARGEN: usize = 64 * 1024;
const TIPO: VertexType = VertexType::from_bits_truncate(VertexType::WEIGHT_8BIT.bits() | VertexType::WEIGHTS2.bits() | VertexType::TEXTURE_16BIT.bits()
    | VertexType::INDEX_16BIT.bits() | VertexType::COLOR_8888.bits() | VertexType::VERTEX_16BIT.bits() | VertexType::TRANSFORM_3D.bits());

/// Giro por filas y sitio, en coordenadas del juego.
#[derive(Clone, Copy)]
struct M {
    r: [[f32; 3]; 3],
    t: [f32; 3],
}

impl M {
    const NADA: M = M { r: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], t: [0.0; 3] };

    fn lleva(&self, p: [f32; 3]) -> [f32; 3] {
        core::array::from_fn(|i| self.r[i][0] * p[0] + self.r[i][1] * p[1] + self.r[i][2] * p[2] + self.t[i])
    }

    /// Vu0Cur_TranslateLocal y Vu0Cur_RotateYXZ: self · T · Ry · Rx · Rz.
    fn hijo(&self, t: [f32; 3], g: [f32; 3]) -> M {
        let sc = |a: f32| unsafe { (psp::math::sinf(a), psp::math::cosf(a)) };
        let ((sx, cx), (sy, cy), (sz, cz)) = (sc(g[0]), sc(g[1]), sc(g[2]));
        let l = [[cy * cz + sy * sx * sz, sy * sx * cz - cy * sz, sy * cx], [cx * sz, cx * cz, -sx],
            [cy * sx * sz - sy * cz, sy * sz + cy * sx * cz, cy * cx]];
        M { r: core::array::from_fn(|i| core::array::from_fn(|j| (0..3).map(|k| self.r[i][k] * l[k][j]).sum())), t: self.lleva(t) }
    }

    /// Para el GE, en las del port (x, −y, −z, en metros): lleva los vértices guardados entre `k` y relativos a `o`.
    fn hueso(&self, k: f32, o: [f32; 3]) -> ScePspFMatrix4 {
        let c = |j: usize| ScePspFVector4 { x: self.r[0][j] * k * 0.1, y: self.r[1][j] * k * -0.1, z: self.r[2][j] * k * -0.1, w: 0.0 };
        let t = self.lleva([-o[0], -o[1], -o[2]]);
        ScePspFMatrix4 { x: c(0), y: c(1), z: c(2), w: ScePspFVector4 { x: t[0] * 0.1, y: t[1] * -0.1, z: t[2] * -0.1, w: 1.0 } }
    }
}

struct Animados {
    uid: sys::SceUid,
    b: &'static [u8],
    tex: crate::texpack::Paquete,
    n: usize,
    /// El fotograma de cada objeto y si sus matrices son de otro.
    f: [f32; MAX_OBJ],
    viejo: bool,
}

static mut A: Option<Animados> = None;
static mut NODOS: [M; MAX_NODOS] = [M::NADA; MAX_NODOS];

fn w(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
fn f(b: &[u8], o: usize) -> f32 {
    f32::from_bits(w(b, o))
}
fn v3(b: &[u8], o: usize) -> [f32; 3] {
    [f(b, o), f(b, o + 4), f(b, o + 8)]
}
const OBJ: usize = 32;

fn modelo(b: &[u8], i: usize) -> usize {
    32 + u16::from_le_bytes([b[i], b[i + 1]]) as usize * 16
}

fn objeto(b: &[u8], i: usize) -> usize {
    32 + w(b, 8) as usize * 16 + i * OBJ
}

/// Todo lo que nombra el archivo está dentro de él.
fn vale(b: &[u8]) -> bool {
    if b.len() < 32 || &b[..4] != b"BT3N" || w(b, 4) != 1 || w(b, 20) as usize != b.len() {
        return false;
    }
    let (nm, no, l) = (w(b, 8) as usize, w(b, 12) as usize, b.len());
    let cabe = |o: usize, n: usize, t: usize| o % 4 == 0 && n < 65536 && o.saturating_add(n * t) <= l;
    if nm > 16 || no > MAX_OBJ || !cabe(32, nm * 16 + no * OBJ, 1) || w(b, 16) as usize % 16 != 0 || w(b, 16) as usize >= l {
        return false;
    }
    let nodos = |m: usize| w(b, 32 + m * 16) as usize;
    (0..no).all(|i| (u16::from_le_bytes([b[objeto(b, i)], b[objeto(b, i) + 1]]) as usize) < nm)
        && (0..no).map(|i| w(b, modelo(b, objeto(b, i))) as usize).sum::<usize>() <= MAX_NODOS
        && (0..nm).all(|m| cabe(w(b, 36 + m * 16) as usize, nodos(m), 48) && (0..nodos(m)).all(|k| {
            let q = w(b, 36 + m * 16) as usize + k * 48;
            (w(b, q) as i32) < k as i32 && w(b, q + 4) > 0 && cabe(w(b, q + 8) as usize, w(b, q + 4) as usize, 28)
                && cabe(w(b, q + 16) as usize, w(b, q + 12) as usize, 40)
                && (0..w(b, q + 12) as usize).all(|j| {
                    let t = w(b, q + 16) as usize + j * 40;
                    let (ni, oi, nv) = (w(b, t + 4) as usize, w(b, t + 8) as usize, w(b, t + 32));
                    cabe(oi, ni, 2) && cabe(w(b, t + 36) as usize, nv as usize, 20)
                        && (0..ni).all(|k| (u16::from_le_bytes([b[oi + k * 2], b[oi + k * 2 + 1]]) as u32) < nv)
                })
        }))
}

pub fn hay() -> bool {
    unsafe { (*(&raw const A)).is_some() }
}

/// Los del escenario `esc`, y fuera los de antes: el GE ya no los usa.
pub unsafe fn cargar(esc: Option<usize>) {
    unsafe {
        if let Some(a) = (*(&raw mut A)).take() {
            sys::sceKernelFreePartitionMemory(a.uid);
        }
        let Some(esc) = esc else { return };
        let mut r = *b"assets/e00_ani.bin\0";
        (r[8], r[9]) = (b'0' + (esc / 10 % 10) as u8, b'0' + (esc % 10) as u8);
        let mut c = [0u8; 32];
        if !crate::leer_trozo(&r, 0, &mut c) {
            return;
        }
        let tam = w(&c, 20) as usize;
        if !(64..=TOPE).contains(&tam) {
            return;
        }
        let libre = sys::sceKernelMaxFreeMemSize() as usize;
        if libre < tam + MARGEN {
            let (mut x, mut y) = ([0u8; 24], [0u8; 24]);
            crate::registro::linea(&[b"objetos animados: no caben, ", crate::registro::num((tam >> 10) as i64, &mut x), b" KB de ",
                crate::registro::num((libre >> 10) as i64, &mut y)]);
            return;
        }
        let uid = sys::sceKernelAllocPartitionMemory(sys::SceSysMemPartitionId::SceKernelPrimaryUserPartition, b"animados\0".as_ptr(),
            sys::SceSysMemBlockTypes::High, tam as u32 + 16, core::ptr::null_mut());
        if uid.0 < 0 {
            crate::registro::linea(&[b"objetos animados: sin memoria"]);
            return;
        }
        let p = (sys::sceKernelGetBlockHeadAddr(uid) as usize + 15) & !15;
        let b = core::slice::from_raw_parts_mut(p as *mut u8, tam);
        let bien = crate::leer_trozo(&r, 0, b) && vale(b);
        let tex = bien.then(|| {
            let ot = w(b, 16) as usize;
            crate::texpack::swizzlear(&mut b[ot..]);
            crate::texpack::desde_memoria(&b[ot..])
        }).flatten();
        sys::sceKernelDcacheWritebackAll();
        let Some(tex) = tex else {
            sys::sceKernelFreePartitionMemory(uid);
            crate::registro::linea(&[b"objetos animados: archivo no valido"]);
            return;
        };
        let n = w(b, 12) as usize;
        // StgModel_ResetAnims: cada uno empieza en un punto al azar de su vuelta
        let mut s = sys::sceKernelGetSystemTimeLow() | 1;
        let f = core::array::from_fn(|i| {
            s = s.wrapping_mul(0x41C6_4E6D).wrapping_add(12345);
            if i < n { (s >> 16) as f32 / 65536.0 * f(b, modelo(b, objeto(b, i)) + 8) } else { 0.0 }
        });
        crate::registro::linea(&[b"objetos animados: ok"]);
        A = Some(Animados { uid, b, tex, n, f, viejo: true });
    }
}

/// StgModel_UpdateAnims, cada paso de 30 Hz sin la pausa.
pub fn paso() {
    let Some(a) = (unsafe { (*(&raw mut A)).as_mut() }) else { return };
    for i in 0..a.n {
        a.f[i] += 2.0;
        if a.f[i] > f(a.b, modelo(a.b, objeto(a.b, i)) + 8) {
            a.f[i] = 0.0;
        }
    }
    a.viejo = true;
}

/// Sitio y giro de la pista de `n` claves en `o` en el fotograma `fr`.
fn clave(b: &[u8], o: usize, n: usize, fr: f32) -> ([f32; 3], [f32; 3]) {
    let mut k = 0;
    while k + 2 < n && f(b, o + (k + 1) * 28) <= fr {
        k += 1;
    }
    let p = o + k * 28;
    let (t0, g0) = (v3(b, p + 4), v3(b, p + 16));
    if n < 2 {
        return (t0, g0);
    }
    let q = p + 28;
    let t = ((fr - f(b, p)) / (f(b, q) - f(b, p)).max(1e-6)).clamp(0.0, 1.0);
    let (t1, g1) = (v3(b, q + 4), v3(b, q + 16));
    (core::array::from_fn(|i| t0[i] + (t1[i] - t0[i]) * t), core::array::from_fn(|i| g0[i] + (g1[i] - g0[i]) * t))
}

/// Con el estado del grupo 2 del escenario (prueba de alfa, brillo doble) y la matriz de modelo en la identidad.
pub unsafe fn dibujar(vista: &ScePspFMatrix4, pir: &Piramide, st: &mut Stats) {
    unsafe {
        let Some(a) = (*(&raw mut A)).as_mut() else { return };
        let (b, nodos, rotos) = (a.b, &mut *(&raw mut NODOS), crate::destructibles::rotos());
        let (mut base, mut puesta) = (0, u32::MAX);
        for i in 0..a.n {
            let o = objeto(b, i);
            let m = modelo(b, o);
            let (nn, on, primero) = (w(b, m) as usize, w(b, m + 4) as usize, base);
            base += nn;
            // Vu0Cur_RotateZXY y Vu0Cur_Translate
            let raiz = M::NADA.hijo(v3(b, o + 4), v3(b, o + 16));
            if a.viejo {
                for k in 0..nn {
                    let q = on + k * 48;
                    let (t, g) = clave(b, w(b, q + 8) as usize, w(b, q + 4) as usize, a.f[i]);
                    let padre = w(b, q) as i32;
                    nodos[primero + k] = if padre < 0 { raiz } else { nodos[primero + padre as usize] }.hijo(t, g);
                }
            }
            let num = u16::from_le_bytes([b[o + 2], b[o + 3]]);
            if num < 64 && rotos >> num & 1 != 0 {
                continue;
            }
            let r = f(b, m + 12);
            let c = a_vista(vista, [raiz.t[0] * 0.1, raiz.t[1] * -0.1, raiz.t[2] * -0.1]);
            if r - c[2] < CERCA || pir.lateral(&c, -c[2]) > r {
                continue;
            }
            for k in 0..nn {
                let q = on + k * 48;
                let nl = w(b, q + 12) as usize;
                if nl == 0 {
                    continue;
                }
                let padre = w(b, q) as i32;
                let mp = if padre < 0 { raiz } else { nodos[primero + padre as usize] };
                for j in 0..nl {
                    let t = w(b, q + 16) as usize + j * 40;
                    let (tx, ni, oi, esc, ov) = (w(b, t), w(b, t + 4), w(b, t + 8) as usize, f(b, t + 12), w(b, t + 36) as usize);
                    if puesta != tx {
                        if !a.tex.usar(tx as usize, tx as usize) {
                            continue;
                        }
                        puesta = tx;
                        st.mapa_tex += 1;
                    }
                    sys::sceGuTexScale(f(b, t + 16), f(b, t + 20));
                    sys::sceGuTexOffset(f(b, t + 24), f(b, t + 28));
                    sys::sceGuBoneMatrix(0, &nodos[primero + k].hueso(esc, v3(b, q + 20)));
                    sys::sceGuBoneMatrix(1, &mp.hueso(esc, v3(b, q + 32)));
                    triangulos_sin_aviso(TIPO, ni as usize, b.as_ptr().add(oi) as *const c_void, b.as_ptr().add(ov) as *const c_void);
                    st.mapa_tris += ni / 3;
                }
            }
        }
        a.viejo = false;
        if puesta != u32::MAX {
            sys::sceGuTexScale(1.0, 1.0);
            sys::sceGuTexOffset(0.0, 0.0);
        }
    }
}
