//! Geometría fija: el mapa básico (suelo + bloques) y el muñeco de prueba (cilindro).

use core::ffi::c_void;
use core::ptr;
use psp::Align16;
use psp::sys::{self, GuPrimitive, LightComponent, LightType, ScePspFVector3, VertexType};

use crate::reserva_esc::{medida, tomar_en, ver, Trozo};
use crate::Stats;

/// Vértice en el orden que espera el GE: color, normal, posición.
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct Vertex {
    color: u32, // ABGR
    nx: f32,
    ny: f32,
    nz: f32,
    x: f32,
    y: f32,
    z: f32,
}

const ZERO: Vertex = Vertex { color: 0, nx: 0.0, ny: 0.0, nz: 0.0, x: 0.0, y: 0.0, z: 0.0 };

fn v(color: u32, n: [f32; 3], p: [f32; 3]) -> Vertex {
    Vertex { color, nx: n[0], ny: n[1], nz: n[2], x: p[0], y: p[1], z: p[2] }
}

// ---- Suelo ----
// 40 × 40 baldosas de 3 m: 120 m de lado, sin obstáculos (el escenario de combate llega a RADIO_ESCENARIO).
// Rendimiento: antes eran 9600 vértices sueltos (6 por baldosa, 28 bytes con normal) con luz por vértice en el GE, y
// al crecer el mapa el cuadro pasó de ~3500 a ~6200 us (el GE leyendo 270 KB por cuadro compite por el bus con la
// CPU, que arma la lista en modo directo mientras el GE la ejecuta). Ahora la rejilla comparte vértices (41 × 41) y
// se dibuja en 40 tiras de triángulos con una textura de cuadros de 8 × 8 (cada baldosa = medio periodo de la
// textura): 3280 vértices de 20 bytes (66 KB) y sin luz. La luz del suelo es constante (normal hacia arriba y sol
// direccional), así que se precalcula en los dos colores de la textura con la misma fórmula del GE (`luces`).
// Mismas baldosas de 3 m: triángulos más grandes podrían desaparecer al cruzar el plano cercano (el GE no los recorta
// contra él).
const TILES: usize = 40;
const TILE: f32 = 3.0;
const FLOOR_ROW: usize = (TILES + 1) * 2;
const FLOOR_VERTS: usize = TILES * FLOOR_ROW;

#[repr(C, align(4))]
#[derive(Clone, Copy)]
struct VertexUv {
    u: f32,
    v: f32,
    x: f32,
    y: f32,
    z: f32,
}

/// Los vértices del suelo: un trozo de la reserva del escenario (reserva_esc), solo con este mapa elegido (`cargar_suelo`).
static mut FLOOR: Trozo = Trozo::VACIO;
/// Textura de cuadros 8 × 8 (PSM 8888): bloques de 4 × 4 con los dos colores del suelo ya iluminados.
static mut FLOOR_TEX: Align16<[u32; 64]> = Align16([0; 64]);

// Luz de `luces` (la misma para todo el mapa): ambiente, color difuso del sol y su dirección.
const LUZ_AMBIENTE: u32 = 0xff505050;
const LUZ_SOL: u32 = 0xffe8f4ff;
const DIR_SOL: [f32; 3] = [0.45, 1.0, 0.35];
const SUELO_A: u32 = 0xff3c8c46;
const SUELO_B: u32 = 0xff2c6a35;

/// Color de un vértice con normal hacia arriba tras la luz del GE (color material = ambiente + difuso):
/// c × (ambiente + sol × max(0, n·l)), por canal, saturado a 255.
fn iluminar_suelo(c: u32) -> u32 {
    let l = DIR_SOL;
    let ndotl = (l[1] / crate::sqrt(l[0] * l[0] + l[1] * l[1] + l[2] * l[2])).max(0.0);
    let canal = |x: u32, s: u32| ((x >> s) & 0xff) as f32 / 255.0;
    let mut out = 0xff00_0000u32;
    for s in [0u32, 8, 16] {
        let k = canal(LUZ_AMBIENTE, s) + canal(LUZ_SOL, s) * ndotl;
        let v = (canal(c, s) * k * 255.0 + 0.5).min(255.0) as u32;
        out |= v << s;
    }
    out
}

// ---- Muñeco de prueba: cilindro ----
const CYL_SEG: usize = 16;
const CYL_VERTS: usize = CYL_SEG * 12; // lateral (6) + tapa superior (3) + tapa inferior (3) por segmento
static mut CYL: Align16<[Vertex; CYL_VERTS]> = Align16([ZERO; CYL_VERTS]);

pub const MAPAS: [&str; 1] = ["Llanura (120 m, sin obstaculos)"];

/// Fila j de la rejilla: una tira (i, j), (i, j + 1) para i = 0..=TILES. u = i / 2, v = j / 2: la baldosa (i, j) cae
/// en el bloque (i % 2, j % 2) de la textura, el mismo patrón (i + j) % 2 de antes.
fn build_floor(out: &mut [VertexUv], tex: &mut [u32; 64]) {
    let half = TILES as f32 * TILE / 2.0;
    let mut k = 0;
    for j in 0..TILES {
        for i in 0..=TILES {
            for jj in [j, j + 1] {
                out[k] = VertexUv {
                    u: i as f32 * 0.5,
                    v: jj as f32 * 0.5,
                    x: i as f32 * TILE - half,
                    y: 0.0,
                    z: jj as f32 * TILE - half,
                };
                k += 1;
            }
        }
    }
    let (a, b) = (iluminar_suelo(SUELO_A), iluminar_suelo(SUELO_B));
    for y in 0..8 {
        for x in 0..8 {
            tex[y * 8 + x] = if (x / 4 + y / 4) % 2 == 0 { a } else { b };
        }
    }
}

/// Cilindro de radio r y altura h apoyado en y = 0, centrado en el origen.
fn build_cylinder(out: &mut [Vertex; CYL_VERTS], r: f32, h: f32, color: u32) {
    let mut k = 0;
    for i in 0..CYL_SEG {
        let a0 = i as f32 / CYL_SEG as f32 * 2.0 * core::f32::consts::PI;
        let a1 = (i + 1) as f32 / CYL_SEG as f32 * 2.0 * core::f32::consts::PI;
        let (s0, c0, s1, c1) = unsafe {
            (psp::math::sinf(a0), psp::math::cosf(a0), psp::math::sinf(a1), psp::math::cosf(a1))
        };
        let (n0, n1) = ([s0, 0.0, c0], [s1, 0.0, c1]);
        let (b0, b1) = ([r * s0, 0.0, r * c0], [r * s1, 0.0, r * c1]);
        let (t0, t1) = ([r * s0, h, r * c0], [r * s1, h, r * c1]);
        for (n, p) in [(n0, b0), (n1, b1), (n1, t1), (n0, b0), (n1, t1), (n0, t0)] {
            out[k] = v(color, n, p);
            k += 1;
        }
        for p in [[0.0, h, 0.0], t0, t1] {
            out[k] = v(color, [0.0, 1.0, 0.0], p);
            k += 1;
        }
        for p in [[0.0, 0.0, 0.0], b1, b0] {
            out[k] = v(color, [0.0, -1.0, 0.0], p);
            k += 1;
        }
    }
}

/// Lo que pide el suelo a reserva_esc::reservar.
pub const BYTES_SUELO: usize = medida(FLOOR_VERTS * core::mem::size_of::<VertexUv>());

/// Suelta el trozo del suelo, antes de `reserva_esc::liberar`.
pub unsafe fn vaciar() {
    unsafe { *(&raw mut FLOOR) = Trozo::VACIO }
}

/// Hace el suelo en la reserva pedida con BYTES_SUELO. Falso si no cabe (el mapa se ve sin suelo).
pub unsafe fn cargar_suelo() -> bool {
    unsafe {
        if !tomar_en(crate::reserva_esc::Parte::Fijo, &raw mut FLOOR, BYTES_SUELO) {
            return false;
        }
        let v = core::slice::from_raw_parts_mut(ver(&raw const FLOOR).as_mut_ptr() as *mut VertexUv, FLOOR_VERTS);
        build_floor(v, &mut (*(&raw mut FLOOR_TEX)).0);
        sys::sceKernelDcacheWritebackAll();
        true
    }
}

pub unsafe fn init() {
    unsafe {
        build_cylinder(&mut (*(&raw mut CYL)).0, 0.45, 1.8, 0xff4050c8);
        sys::sceKernelDcacheWritebackAll();
    }
}

/// Luz general: ambiente + sol direccional; el color del vértice hace de material.
pub unsafe fn luces() {
    unsafe {
        sys::sceGuEnable(sys::GuState::Lighting);
        sys::sceGuEnable(sys::GuState::Light0);
        let sun = ScePspFVector3 { x: DIR_SOL[0], y: DIR_SOL[1], z: DIR_SOL[2] };
        sys::sceGuLight(0, LightType::Directional, LightComponent::DIFFUSE, &sun);
        sys::sceGuLightColor(0, LightComponent::DIFFUSE, LUZ_SOL);
        sys::sceGuAmbient(LUZ_AMBIENTE);
        sys::sceGuColorMaterial(LightComponent::AMBIENT | LightComponent::DIFFUSE);
    }
}

fn vtype() -> VertexType {
    VertexType::COLOR_8888 | VertexType::NORMAL_32BITF | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_3D
}

unsafe fn draw(ptr_: *const c_void, n: usize, st: &mut Stats) {
    unsafe {
        sys::sceGumDrawArray(GuPrimitive::Triangles, vtype(), n as i32, ptr::null_mut(), ptr_);
    }
    st.llamadas += 1;
    st.triangulos += (n / 3) as u32;
}

pub unsafe fn dibujar_mapa(mapa: usize, st: &mut Stats) {
    let _ = mapa; // por ahora hay un solo mapa
    unsafe {
        let suelo = ver(&raw const FLOOR);
        if suelo.is_empty() {
            return; // no hubo memoria (`cargar_suelo`)
        }
        // suelo: sin luz (precalculada en la textura), textura de cuadros sin filtrar, una tira por fila
        sys::sceGuDisable(sys::GuState::Lighting);
        sys::sceGuEnable(sys::GuState::Texture2D);
        sys::sceGuTexMode(sys::TexturePixelFormat::Psm8888, 0, 0, 0);
        sys::sceGuTexImage(sys::MipmapLevel::None, 8, 8, 8, &raw const FLOOR_TEX as *const c_void);
        sys::sceGuTexFunc(sys::TextureEffect::Replace, sys::TextureColorComponent::Rgb);
        sys::sceGuTexFilter(sys::TextureFilter::Nearest, sys::TextureFilter::Nearest);
        sys::sceGuTexWrap(sys::GuTexWrapMode::Repeat, sys::GuTexWrapMode::Repeat);
        sys::sceGuTexScale(1.0, 1.0);
        sys::sceGuTexOffset(0.0, 0.0);
        sys::sceGuTexFlush();
        let base = suelo.as_ptr() as *const VertexUv;
        for j in 0..TILES {
            sys::sceGumDrawArray(GuPrimitive::TriangleStrip,
                VertexType::TEXTURE_32BITF | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_3D,
                FLOOR_ROW as i32, ptr::null_mut(), base.add(j * FLOOR_ROW) as *const c_void);
        }
        st.llamadas += TILES as u32;
        st.triangulos += (TILES * TILES * 2) as u32;
        sys::sceGuDisable(sys::GuState::Texture2D);
    }
}

// ---- Disparos (ki blast / rayo): núcleo + halo, cajas orientadas de la cola a la cabeza ----
const BOX_VERTS: usize = 36;

/// Caja orientada a lo largo de cola -> cabeza, de semiancho r, alargada r por cada lado.
fn caja_eje(out: &mut [Vertex], a: [f32; 3], b: [f32; 3], r: f32, color: u32) {
    let mut d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let l = crate::sqrt(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]);
    d = if l > 1e-4 { [d[0] / l, d[1] / l, d[2] / l] } else { [0.0, 0.0, 1.0] };
    // dos perpendiculares
    let ref_ = if d[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
    let cruz = |x: [f32; 3], y: [f32; 3]| [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
    let mut u = cruz(d, ref_);
    let lu = crate::sqrt(u[0] * u[0] + u[1] * u[1] + u[2] * u[2]);
    u = [u[0] / lu, u[1] / lu, u[2] / lu];
    let w = cruz(d, u);
    let p = |base: [f32; 3], s: f32, su: f32, sw: f32| {
        [base[0] + d[0] * s + (u[0] * su + w[0] * sw) * r,
         base[1] + d[1] * s + (u[1] * su + w[1] * sw) * r,
         base[2] + d[2] * s + (u[2] * su + w[2] * sw) * r]
    };
    // 8 esquinas: c[i] con i = (extremo, signo u, signo w)
    let mut c = [[0f32; 3]; 8];
    for i in 0..8 {
        let (base, s) = if i & 4 != 0 { (b, r) } else { (a, -r) };
        c[i] = p(base, s, if i & 1 != 0 { 1.0 } else { -1.0 }, if i & 2 != 0 { 1.0 } else { -1.0 });
    }
    let caras = [[0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]];
    let mut k = 0;
    for q in caras {
        for idx in [0, 1, 2, 0, 2, 3] {
            out[k] = v(color, [0.0, 1.0, 0.0], c[q[idx]]);
            k += 1;
        }
    }
}

/// Dibuja un disparo: halo azul aditivo y núcleo blanco, sin luz. Sus vértices (2016 bytes) van en la lista del cuadro.
pub unsafe fn dibujar_disparo(cola: [f32; 3], cabeza: [f32; 3], radio: f32, rayo: bool, st: &mut Stats) {
    unsafe {
        const N: usize = BOX_VERTS * 2;
        // sin caché (sceGuGetMemory): el GE lo lee tal cual
        let buf = core::slice::from_raw_parts_mut(
            sys::sceGuGetMemory((N * core::mem::size_of::<Vertex>()) as i32) as *mut Vertex, N);
        let (halo, nucleo) = if rayo { (0x80ff9040, 0xffffffff) } else { (0x80ffc060, 0xfff0ffff) };
        caja_eje(&mut buf[..BOX_VERTS], cola, cabeza, radio * 1.8, halo);
        caja_eje(&mut buf[BOX_VERTS..], cola, cabeza, radio, nucleo);
        sys::sceGuDisable(sys::GuState::Lighting);
        sys::sceGuDisable(sys::GuState::Texture2D);
        sys::sceGuEnable(sys::GuState::Blend);
        sys::sceGuBlendFunc(sys::BlendOp::Add, sys::BlendFactor::SrcAlpha, sys::BlendFactor::Fix, 0, 0xffffffff);
        sys::sceGuDepthMask(1);
        draw(buf.as_ptr() as *const c_void, BOX_VERTS, st);
        sys::sceGuDepthMask(0);
        sys::sceGuBlendFunc(sys::BlendOp::Add, sys::BlendFactor::SrcAlpha, sys::BlendFactor::OneMinusSrcAlpha, 0, 0);
        draw(buf[BOX_VERTS..].as_ptr() as *const c_void, BOX_VERTS, st);
        sys::sceGuDisable(sys::GuState::Blend);
    }
}

pub unsafe fn dibujar_muneco(st: &mut Stats) {
    unsafe {
        sys::sceGuEnable(sys::GuState::Lighting);
        draw(&raw const CYL as *const c_void, CYL_VERTS, st);
    }
}
