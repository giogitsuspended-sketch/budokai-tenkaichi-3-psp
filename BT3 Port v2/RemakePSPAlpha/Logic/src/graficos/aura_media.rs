//! Aura de carga de ki a baja resolución (opción del menú "Aura de ki: Rapida"; optimización del port, no del juego). Son decenas
//! de cuadros grandes que se suman a la pantalla: en la PSP real, 6 ms de GE (Docs/escenarios/RENDIMIENTO_ESCENARIOS.md).
//!
//! Lo aditivo del aura (partículas, cuadros y sprites de los conjuntos de carga) se dibuja en una página de 256 x 128 de la VRAM y se
//! suma de una vez al cuadro, ampliado. La página no tiene profundidad, así que:
//!   - cada cuadro se corta en la CPU con el suelo y con el plano del cuerpo de su dueño, y hay una capa de detrás y otra de
//!     delante (los sprites, resplandores de cara a la cámara, van enteros en una);
//!   - los peleadores la tapan con su número en el alfa del cuadro (celshading::alfa_objeto), que por eso se borra después.
//! A resolución completa siguen los trazos finos, lo que no es aditivo, los demás efectos y toda el aura si el suelo no es llano o el
//! peleador se ve pequeño. Diferencias: el escenario entre la cámara y el aura no la tapa.
//!
//! La geometría se graba a 30 Hz como los demás efectos; la página y la suma van en la lista de cada cuadro.
//! Escrito por Claude, petición del usuario del 23-12-2026.

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, DisplayPixelFormat, GuContextType, GuPrimitive, GuState, MipmapLevel, StencilFunc,
    StencilOperation, TextureColorComponent, TextureEffect, TextureFilter, TexturePixelFormat, VertexType};

use crate::Stats;
use crate::aura_corte::{self as ac, Caja, Tapa};
use crate::ptcl::V3;

/// La página: 256 x 128 a 8888 (128 KB).
const ANCHO: i32 = 256;
const ALTO: i32 = 128;
pub const BYTES: usize = (ANCHO * ALTO * 4) as usize;

/// Un peleador cuya aura va a baja resolución en este grabado.
#[derive(Clone, Copy)]
pub struct Lado {
    /// altura del suelo bajo él (m)
    pub suelo: f32,
}

/// Alineado a líneas de caché enteras: el GE y las escrituras sin caché no comparten línea con otras variables.
#[repr(C, align(64))]
struct Linea<T>(T);

/// Se están recogiendo los cuadros del aura (`grabar`): los dibujos no tocan el GE y mandan sus cuadros a `emitir`.
static mut GRABANDO: bool = false;
static mut LADOS: [Option<Lado>; 2] = [None; 2];
/// Profundidad de cada peleador (m), si se ve.
static mut PROFUNDIDAD: [Option<f32>; 2] = [None; 2];

/// Todo va doble: el GE puede estar leyendo lo del grabado anterior. TURNO alterna en cada uno.
static mut TURNO: usize = 0;
/// Vértices (u, v, color, x, y, z) de la capa de detrás y de la de delante; el GE los lee de aquí.
const MAX_VERTICES: usize = 2048;
static mut VERTICES: Linea<[[[[u32; 6]; MAX_VERTICES]; 2]; 2]> = Linea([[[[0; 6]; MAX_VERTICES]; 2]; 2]);
static mut USADOS: [usize; 2] = [0; 2];
/// Tramos seguidos de una misma textura y dueño, por capa.
#[derive(Clone, Copy)]
struct Tramo {
    lado: usize,
    hoja: usize,
    tex: usize,
    ini: usize,
    n: usize,
}
const MAX_TRAMOS: usize = 96;
static mut TRAMOS: [[Tramo; MAX_TRAMOS]; 2] = [[Tramo { lado: 0, hoja: 0, tex: 0, ini: 0, n: 0 }; MAX_TRAMOS]; 2];
static mut NTRAMOS: [usize; 2] = [0; 2];
/// El emisor en curso: dueño, hoja y textura.
static mut EMISOR: (usize, usize, usize) = (0, 0, 0);
/// Lo dibujado en pantalla por dueño y capa.
static mut CAJAS: [[Caja; 2]; 2] = [[Caja::VACIA; 2]; 2];

/// Las órdenes: menos de 32 palabras por tramo, y cada tramo está en una sola lista, más el estado de las cuatro.
const PALABRAS: usize = 2 * MAX_TRAMOS * 32 + 4 * 64;
static mut LISTAS: Linea<[[u32; PALABRAS]; 2]> = Linea([[0; PALABRAS]; 2]);
const _: () = assert!(PALABRAS * 4 % 64 == 0);
#[derive(Clone, Copy)]
struct Capa {
    lista: *const c_void,
    caja: Caja,
}
static mut CAPAS: [Option<Capa>; 4] = [None; 4];
/// La repetición de lo grabado se ve con la cámara de un cuadro después.
static mut REPITE: bool = false;
/// La página se ha usado alguna vez (graficos/glare_ge.rs comparte su memoria).
pub static mut USADA: bool = false;

#[inline]
pub fn grabando() -> bool {
    unsafe { GRABANDO }
}

/// El peleador cuya aura va a baja resolución, si `hoja` (la referencia de textura de una parte: (conjunto << 16) | entrada) es suya.
#[inline]
fn dueno(hoja: usize) -> Option<usize> {
    let l = match (hoja >> 16) as u8 {
        crate::CONJ_CARGA => 0,
        crate::CONJ_CARGA_R => 1,
        _ => return None,
    };
    unsafe { (*(&raw const LADOS))[l].is_some().then_some(l) }
}

/// En el dibujo normal: ¿esta parte ya va en el aura a baja resolución? `fina`: es un trazo delgado (se queda en el normal).
#[inline]
pub fn aparte(hoja: usize, aditiva: bool, fina: impl FnOnce() -> bool) -> bool {
    aditiva && dueno(hoja).is_some() && !fina()
}

/// Grabando: empieza un emisor. false = no es del aura.
pub fn emisor(hoja: usize, tex: usize, aditiva: bool) -> bool {
    match dueno(hoja).filter(|_| aditiva) {
        Some(l) => unsafe {
            EMISOR = (l, hoja, tex);
            true
        },
        None => false,
    }
}

/// ¿Un trazo de `media` unidades del juego de medio ancho se queda en nada a baja resolución?
#[inline]
pub fn fina(media: f32, prof: f32) -> bool {
    media.abs() * 0.2 * 260.0 < 7.0 * prof
}

/// Sitio para `n` vértices en la capa `capa`, en el tramo del emisor en curso.
unsafe fn sitio(capa: usize, n: usize) -> Option<&'static mut [[u32; 6]]> {
    unsafe {
        let (lado, hoja, tex) = EMISOR;
        let (ini, nt) = (USADOS[capa], NTRAMOS[capa]);
        if ini + n > MAX_VERTICES {
            return None;
        }
        let ts = &mut (*(&raw mut TRAMOS))[capa];
        match nt.checked_sub(1).map(|k| &mut ts[k]).filter(|t| (t.lado, t.hoja, t.tex) == (lado, hoja, tex)) {
            Some(t) => t.n += n,
            None if nt < MAX_TRAMOS => {
                ts[nt] = Tramo { lado, hoja, tex, ini, n };
                NTRAMOS[capa] = nt + 1;
            }
            None => return None,
        }
        USADOS[capa] = ini + n;
        let v = &mut (*(&raw mut VERTICES)).0[TURNO][capa];
        Some(&mut v[ini..ini + n])
    }
}

#[inline]
fn vertice(p: &V3, uv: [f32; 2], color: u32) -> [u32; 6] {
    [uv[0].to_bits(), uv[1].to_bits(), color, (p[0] * 0.1).to_bits(), (-p[1] * 0.1).to_bits(), (-p[2] * 0.1).to_bits()]
}

/// Grabando: un cuadro del emisor en curso (esquinas 0 1 / 2 3, coordenadas del juego).
#[inline(never)]
pub fn emitir(pv: &[[f32; 4]; 4], q: &[V3; 4], uv: &[[f32; 2]; 4], color: u32, sprite: bool) {
    let lado = unsafe { EMISOR.0 };
    let (Some(l), Some(plano)) = (unsafe { ((*(&raw const LADOS))[lado], (*(&raw const PROFUNDIDAD))[lado]) }) else { return };
    // coordenadas de recorte x, y, w
    let rec = |g: &V3| -> [f32; 3] {
        let (x, y, z) = (g[0] * 0.1, -g[1] * 0.1, -g[2] * 0.1);
        [pv[0][0] * x + pv[1][0] * y + pv[2][0] * z + pv[3][0], pv[0][1] * x + pv[1][1] * y + pv[2][1] * z + pv[3][1],
            pv[0][3] * x + pv[1][3] * y + pv[2][3] * z + pv[3][3]]
    };
    let c = [rec(&q[0]), rec(&q[1]), rec(&q[2]), rec(&q[3])];
    // el GE descarta el triángulo que tiene un vértice fuera de su alcance: los mismos que en el dibujo normal (ptcl::proyectable)
    let ok = c.map(|c| c[2] > 0.0 && c[0].abs() * 240.0 < 2048.0 * c[2] && c[1].abs() * 136.0 < 2048.0 * c[2]);
    let suelo = -l.suelo * 10.0; // en el juego la y va hacia abajo: por encima del suelo es y <= suelo
    let w = [c[0][2], c[1][2], c[2][2], c[3][2]];
    let (mut cerca, mut lejos) = (w[0], w[0]);
    for &w in &w[1..] {
        if w < cerca {
            cerca = w;
        }
        if w > lejos {
            lejos = w;
        }
    }
    // entero en una capa: un resplandor (cortado por el plano del cuerpo dejaría una línea recta en las piernas) y lo que apenas
    // tiene fondo
    let detras = if sprite {
        [(w[0] + w[3]) * 0.5 >= plano - 0.5; 4]
    } else if lejos - cerca < 0.6 {
        [(cerca + lejos) * 0.5 >= plano; 4]
    } else {
        w.map(|w| w >= plano)
    };
    let (una_capa, sobre_suelo) = (detras.iter().all(|d| *d == detras[0]), q.iter().all(|v| v[1] <= suelo));
    let caja = unsafe { &mut (*(&raw mut CAJAS))[lado] };
    if ok == [true; 4] && sobre_suelo && una_capa {
        // casi todos: ni cruzan el suelo ni el cuerpo
        let capa = !detras[0] as usize;
        let Some(out) = (unsafe { sitio(capa, 6) }) else { return };
        for (o, k) in out.iter_mut().zip([0usize, 1, 2, 2, 1, 3]) {
            *o = vertice(&q[k], uv[k], color);
        }
        for c in &c {
            let w = 1.0 / c[2];
            caja[capa].sumar(240.0 + 240.0 * c[0] * w, 136.0 - 136.0 * c[1] * w);
        }
        return;
    }
    let orden = match (ok[0] && ok[1] && ok[2], ok[1] && ok[2] && ok[3]) {
        (true, true) => [0, 1, 3, 2],
        (true, false) => [0, 1, 2, 2],
        (false, true) => [1, 3, 2, 2],
        _ => return,
    };
    let p = orden.map(|k| [q[k][0], q[k][1], q[k][2], uv[k][0], uv[k][1]]);
    for capa in 0..2 {
        let delante = capa == 1;
        if una_capa && detras[0] == delante {
            continue;
        }
        let s = if delante { -0.1 } else { 0.1 };
        let cuerpo = ([pv[0][3] * s, -pv[1][3] * s, -pv[2][3] * s], (pv[3][3] - plano) * s * 10.0);
        let planos = [([0.0, -1.0, 0.0], suelo), cuerpo];
        let (p, n) = ac::cortar(&p, &planos[sobre_suelo as usize..if una_capa { 1 } else { 2 }]);
        if n < 3 {
            continue;
        }
        let Some(out) = (unsafe { sitio(capa, (n - 2) * 3) }) else { return };
        for (i, t) in out.chunks_exact_mut(3).enumerate() {
            for (o, v) in t.iter_mut().zip([&p[0], &p[i + 1], &p[i + 2]]) {
                *o = vertice(&[v[0], v[1], v[2]], [v[3], v[4]], color);
            }
        }
        for v in &p[..n] {
            let c = rec(&[v[0], v[1], v[2]]);
            if c[2] > 0.01 {
                caja[capa].sumar(240.0 + 240.0 * c[0] / c[2], 136.0 - 136.0 * c[1] / c[2]);
            }
        }
    }
}

/// Graba el aura de `lados`: `recoger` recorre los efectos (con `grabando()`), `hoja` da sus texturas y `pelvis` dónde está cada
/// peleador que se ve (m). Con los dos a None deja el dibujo normal. No se puede llamar mientras se graba otra lista.
#[inline(never)]
pub unsafe fn grabar(lados: [Option<Lado>; 2], pelvis: [Option<V3>; 2], hoja: &dyn Fn(u8, usize) -> Option<crate::texpack::Paquete>,
                     recoger: &mut dyn FnMut(&mut Stats), st: &mut Stats) {
    unsafe {
        (LADOS, CAPAS, REPITE) = (lados, [None; 4], false);
        if lados.iter().all(|l| l.is_none()) {
            return;
        }
        let pv = crate::ptcl::proy_vista();
        PROFUNDIDAD = pelvis.map(|p| p.map(|p| crate::ptcl::profundidad(&pv, &[p[0] * 10.0, -p[1] * 10.0, -p[2] * 10.0])));
        TURNO ^= 1;
        (USADOS, NTRAMOS, CAJAS) = ([0; 2], [0; 2], [[Caja::VACIA; 2]; 2]);
        GRABANDO = true;
        recoger(st);
        GRABANDO = false;
        let vs = &(*(&raw const VERTICES)).0[TURNO];
        for capa in 0..2 {
            if USADOS[capa] > 0 {
                sys::sceKernelDcacheWritebackRange(vs[capa].as_ptr() as *const c_void, (USADOS[capa] * 24) as u32);
            }
        }
        // las matrices pendientes, a la lista del cuadro
        sys::sceGumUpdateMatrix();
        let base = (*(&raw mut LISTAS)).0[TURNO].as_mut_ptr();
        let mut usadas = 0usize;
        for lado in 0..2 {
            for capa in 0..2 {
                let caja = (*(&raw const CAJAS))[lado][capa];
                if caja.rect(0).is_none() {
                    continue;
                }
                let lista = base.add(usadas) as *mut c_void;
                sys::sceGuStart(GuContextType::Call, lista);
                // el estado de los efectos aditivos (efectos/dibujo), sin profundidad
                sys::sceGuDisable(GuState::Lighting);
                sys::sceGuDisable(GuState::DepthTest);
                sys::sceGuDepthMask(1);
                sys::sceGuEnable(GuState::Texture2D);
                sys::sceGuEnable(GuState::Blend);
                sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::Fix, 0, 0xffff_ffff);
                sys::sceGuEnable(GuState::Fragment2X);
                sys::sceGuEnable(GuState::AlphaTest);
                sys::sceGuAlphaFunc(sys::AlphaFunc::Greater, 4, 0xff);
                sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
                sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
                sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
                sys::sceGuTexScale(1.0, 1.0);
                sys::sceGuTexOffset(0.0, 0.0);
                sys::sceGumMatrixMode(sys::MatrixMode::Model);
                sys::sceGumLoadIdentity();
                sys::sceGumUpdateMatrix();
                for t in (&(*(&raw const TRAMOS))[capa])[..NTRAMOS[capa]].iter().filter(|t| t.lado == lado) {
                    let Some(tex) = hoja((t.hoja >> 16) as u8, t.hoja & 0xffff) else { continue };
                    if !tex.usar(t.tex, t.tex) {
                        continue;
                    }
                    sys::sceGuDrawArray(GuPrimitive::Triangles,
                        VertexType::TEXTURE_32BITF | VertexType::COLOR_8888 | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_3D,
                        t.n as i32, core::ptr::null(), vs[capa][t.ini..].as_ptr() as *const c_void);
                    st.llamadas += 1;
                    st.triangulos += (t.n / 3) as u32;
                }
                usadas += (sys::sceGuFinish() as usize + 63) / 64 * 16;
                CAPAS[lado * 2 + capa] = Some(Capa { lista, caja });
            }
        }
    }
}

/// El cuadro repite los efectos grabados en el anterior.
pub fn repetir() {
    unsafe { REPITE = true }
}

/// Sin aura rápida: que no quede nada grabado.
pub fn quitar() {
    unsafe { (LADOS, CAPAS) = ([None; 2], [None; 4]) }
}

#[repr(C)]
struct V {
    u: f32,
    v: f32,
    x: f32,
    y: f32,
    z: f32,
}

/// El GE dibuja en el trozo `p` de la página.
unsafe fn a_pagina(pag: *mut c_void, p: [i32; 4]) {
    unsafe {
        sys::sceGuDrawBufferList(DisplayPixelFormat::Psm8888, pag, ANCHO);
        sys::sceGuOffset((2048 - ANCHO / 2) as u32, (2048 - ALTO / 2) as u32);
        sys::sceGuViewport(2048, 2048, ANCHO, ALTO);
        sys::sceGuEnable(GuState::ScissorTest);
        sys::sceGuScissor(p[0], p[1], p[2], p[3]);
        sys::sceGuPixelMask(0);
        sys::sceGuDisable(GuState::StencilTest);
    }
}

/// Suma la página, ampliada, al rectángulo `r` del cuadro `fb`, solo donde el número del alfa pasa la prueba. No toca el alfa.
unsafe fn sumar(fb: *mut c_void, pag: *const c_void, r: [i32; 4], prueba: (StencilFunc, i32), st: &mut Stats) {
    unsafe {
        sys::sceGuDrawBufferList(DisplayPixelFormat::Psm8888, fb, 512);
        sys::sceGuOffset(2048 - 240, 2048 - 136);
        sys::sceGuViewport(2048, 2048, 480, 272);
        sys::sceGuScissor(0, 0, 480, 272);
        sys::sceGuDisable(GuState::DepthTest);
        sys::sceGuDepthMask(1);
        sys::sceGuDisable(GuState::AlphaTest);
        sys::sceGuDisable(GuState::Fragment2X);
        sys::sceGuEnable(GuState::Texture2D);
        sys::sceGuTexMode(TexturePixelFormat::Psm8888, 0, 0, 0);
        sys::sceGuTexImage(MipmapLevel::None, ANCHO, ALTO, ANCHO, pag);
        sys::sceGuTexFlush();
        sys::sceGuTexFunc(TextureEffect::Replace, TextureColorComponent::Rgb);
        sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
        sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
        sys::sceGuEnable(GuState::Blend);
        sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::Fix, BlendFactor::Fix, 0xff_ffff, 0xff_ffff);
        sys::sceGuPixelMask(0xff00_0000);
        sys::sceGuEnable(GuState::StencilTest);
        sys::sceGuStencilFunc(prueba.0, prueba.1, crate::brillo::MASCARA_OBJETO);
        sys::sceGuStencilOp(StencilOperation::Keep, StencilOperation::Keep, StencilOperation::Keep);
        let mut x = r[0];
        while x < r[2] {
            let x1 = (x + 64).min(r[2]);
            let v = sys::sceGuGetMemory(2 * core::mem::size_of::<V>() as i32) as *mut V;
            for (k, (x, y)) in [(x, r[1]), (x1, r[3])].into_iter().enumerate() {
                *v.add(k) = V { u: x as f32 * ANCHO as f32 / 480.0, v: y as f32 * ALTO as f32 / 272.0, x: x as f32, y: y as f32, z: 0.0 };
            }
            sys::sceGuDrawArray(GuPrimitive::Sprites,
                VertexType::TEXTURE_32BITF | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_2D, 2, core::ptr::null(), v as *const c_void);
            st.llamadas += 1;
            x = x1;
        }
    }
}

/// Dibuja las capas grabadas en la página `pag` (dirección para dibujar y para leer) y las suma al cuadro `fb`. El alfa del cuadro
/// lleva todavía los números de los peleadores y no se toca. `rects`: su rectángulo de pantalla (modelo::RECT).
///
/// Una sola suma grande por aura: primero la capa de delante, que se suma solo sobre su dueño; luego, en la misma página, la de detrás
/// encima, y las dos juntas se suman a lo demás. Da lo mismo que sumar cada capa por su lado (aura_corte.rs, pruebas).
#[inline(never)]
pub unsafe fn componer(fb: *mut c_void, pag: (*mut c_void, *const c_void), rects: [Option<[i32; 4]>; 2], st: &mut Stats) {
    unsafe {
        USADA = true;
        let margen = if REPITE { 24 } else { 4 };
        for lado in 0..2 {
            let [detras, delante] = [0, 1].map(|c| (*(&raw const CAPAS))[lado * 2 + c]);
            let caja = [detras, delante].iter().flatten().fold(Caja::VACIA, |c, x| c.unir(&x.caja));
            let Some(r) = caja.rect(margen) else { continue };
            // el trozo de la página, con un texel de más para el filtro
            let p = [(r[0] * ANCHO / 480 - 1).max(0), (r[1] * ALTO / 272 - 1).max(0), (r[2] * ANCHO / 480 + 2).min(ANCHO),
                     (r[3] * ALTO / 272 + 2).min(ALTO)];
            a_pagina(pag.0, p);
            for e in [GuState::Texture2D, GuState::Blend, GuState::DepthTest, GuState::AlphaTest, GuState::Lighting] {
                sys::sceGuDisable(e);
            }
            sys::sceGuDepthMask(1);
            crate::celshading_ge::sprites(p, 0, 0, 0);
            let numero = crate::celshading::alfa_objeto(lado);
            if let Some(d) = delante {
                sys::sceGuCallList(d.lista);
                // sobre el cuerpo de su dueño, en su trozo de pantalla
                let c = rects[lado].map(|c| [c[0].max(r[0]), c[1].max(r[1]), c[2].min(r[2]), c[3].min(r[3])]);
                if let Some(c) = c.filter(|c| c[0] < c[2] && c[1] < c[3]) {
                    sumar(fb, pag.1, c, (StencilFunc::Equal, numero as i32), st);
                    if detras.is_some() {
                        a_pagina(pag.0, p);
                    }
                }
            }
            if let Some(d) = detras {
                sys::sceGuCallList(d.lista);
            }
            let otro_cerca = matches!((PROFUNDIDAD[1 - lado], PROFUNDIDAD[lado]), (Some(o), Some(d)) if o < d);
            sumar(fb, pag.1, r, match ac::tapa(otro_cerca, numero) {
                Tapa::Distinto(n) => (StencilFunc::NotEqual, n as i32),
                Tapa::Nadie => (StencilFunc::Equal, 0),
            }, st);
            // lo que dejan los efectos
            sys::sceGuDisable(GuState::StencilTest);
            sys::sceGuEnable(GuState::DepthTest);
            sys::sceGuDepthMask(0);
            sys::sceGuDisable(GuState::Blend);
            sys::sceGuDisable(GuState::Texture2D);
            sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
            sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
        }
        // la lista del cuadro no sabe qué matriz dejaron puesta las grabadas
        sys::sceGumMatrixMode(sys::MatrixMode::Model);
        sys::sceGumLoadIdentity();
        sys::sceGumUpdateMatrix();
    }
}
