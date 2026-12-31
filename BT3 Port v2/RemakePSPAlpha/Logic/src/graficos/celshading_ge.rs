//! Cel shading: la parte del GE del contorno (Docs/port/CELSHADING_DISENO.md, tarea 4 del plan).
//!
//! Original (sys/gfxm_a.c ObjOutline_Draw / ObjOutline_BuildClut; versión nativa en port/src/gs/shaders/outline.frag
//! del port de Vita): cada objeto deja su número en el cuadro, una tabla de 256 entradas lo pasa a un valor y se resta
//! 0x64 por canal donde el valor propio supera al de un vecino (un píxel a la derecha, izquierda, abajo o arriba).
//!
//! En la PSP el alfa del cuadro 8888 es el stencil. Cada peleador escribe su alfa (`celshading::alfa_objeto`, ordenado
//! como la tabla del original) con el stencil (`modelo.rs`); el resto del 3D no escribe alfa (`sceGuPixelMask
//! (0xFF000000)`) y el cuadro empieza con el alfa a `ALFA_NADA`. La pasada dibuja el cuadro sobre sí mismo como
//! textura 8888, desplazado 1 píxel en cada dirección: en los píxeles del peleador (stencil igual a su alfa) la prueba
//! de alfa deja pasar solo donde el alfa del vecino es menor, y ahí la mezcla resta el gris `OSCURO` (la textura da
//! blanco con TexFunc Add y color de vértice blanco; Cd - blanco · 0x64). Cada píxel oscurecido suma 1 a su stencil
//! (deja de pasar la prueba de igualdad y no se resta dos veces; el orden con los vecinos no cambia). Al final el alfa
//! vuelve a 0, como lo espera el HUD (interfaz/hud.rs: máscaras con el stencil a 0).
//!
//! Por qué 8888 y no la lectura T8 del alfa (4 texels por píxel) del plan: PPSSPP no la reproduce (ni con el
//! renderizador por hardware ni por software sale el byte del alfa) y no se puede comprobar; dibujar el cuadro en
//! curso como textura de su mismo formato sí lo emula (y la PSP lo hace igual).
//! Contorno completo (2026-12-25): en el juego el número cambia con la textura (casilla, BtlObjMdl_InitAlphaSlots), y la línea sale
//! también entre el pelo, la cara, las mangas... La prueba de alfa del GE solo compara con un valor fijo, así que se hace
//! una pasada por código de textura (`brillo::Niveles`), cada una en su rectángulo (`modelo::LINEAS`).
//! Escrito por Claude (equipo de escenarios), petición del usuario del 2026-12-10.

use core::ffi::c_void;
use psp::sys::{
    self, BlendFactor, BlendOp, GuPrimitive, GuState, MipmapLevel, StencilFunc, StencilOperation, TextureColorComponent,
    TextureEffect, TextureFilter, TextureMapMode, TexturePixelFormat, VertexType,
};

use crate::brillo::{MASCARA_OBJETO, MASCARA_SIN_NIVEL};
use crate::celshading::{Cercania, OSCURO, alfa_objeto, color_silueta, rect_contorno};

#[repr(C)]
#[derive(Clone, Copy)]
struct V {
    u: f32,
    v: f32,
    color: u32,
    x: f32,
    y: f32,
    z: f32,
}

/// Ancho de las tiras de las pasadas: la caché de texturas del GE va bien con trozos de 64 px de la textura 8888 (el
/// sprite entero de 480 px la recorre fila a fila y falla en cada una; así lo hace el ejemplo "blit" del pspsdk).
const TIRA: i32 = 64;

/// Sprite de pantalla `[x0, y0, x1, y1)` en tiras de `TIRA` px, con la textura desplazada `(dx, dy)`.
pub(crate) unsafe fn sprites(r: [i32; 4], dx: i32, dy: i32, color: u32) {
    unsafe {
        let mut x = r[0];
        while x < r[2] {
            let x1 = (x + TIRA).min(r[2]);
            let (a, b, c, d) = (x as f32, r[1] as f32, x1 as f32, r[3] as f32);
            let v = sys::sceGuGetMemory(2 * core::mem::size_of::<V>() as i32) as *mut V;
            if v.is_null() {
                return;
            }
            *v = V { u: a + dx as f32, v: b + dy as f32, color, x: a, y: b, z: 0.0 };
            *v.add(1) = V { u: c + dx as f32, v: d + dy as f32, color, x: c, y: d, z: 0.0 };
            sys::sceGuDrawArray(
                GuPrimitive::Sprites,
                VertexType::TEXTURE_32BITF | VertexType::COLOR_8888 | VertexType::VERTEX_32BITF
                    | VertexType::TRANSFORM_2D,
                2,
                core::ptr::null_mut(),
                v as *const c_void,
            );
            x = x1;
        }
    }
}

/// Vértice sin color (el de sceGuColor), para las muchas tiras del contorno completo.
#[repr(C)]
#[derive(Clone, Copy)]
struct Corto {
    u: i16,
    v: i16,
    x: i16,
    y: i16,
    z: i16,
}

/// Las cuatro pasadas del contorno (el cuadro desplazado 1 px en cada dirección) sobre `r`, en un solo dibujo.
unsafe fn cuatro(r: [i32; 4]) {
    unsafe {
        let trozos = [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)].map(|(dx, dy)| (dx, dy, cortar(r, rect_contorno(dx, dy))));
        let n: i32 = trozos.iter().filter_map(|t| t.2).map(|c| (c[2] - c[0] + TIRA - 1) / TIRA * 2).sum();
        if n == 0 {
            return;
        }
        let v = sys::sceGuGetMemory((n * core::mem::size_of::<Corto>() as i32 + 3) & !3) as *mut Corto;
        if v.is_null() {
            return;
        }
        let mut k = 0;
        for (dx, dy, c) in trozos {
            let Some(c) = c else { continue };
            let mut x = c[0];
            while x < c[2] {
                let x1 = (x + TIRA).min(c[2]);
                for (x, y) in [(x, c[1]), (x1, c[3])] {
                    *v.add(k) = Corto { u: (x + dx) as i16, v: (y + dy) as i16, x: x as i16, y: y as i16, z: 0 };
                    k += 1;
                }
                x = x1;
            }
        }
        sys::sceGuDrawArray(GuPrimitive::Sprites, VertexType::TEXTURE_16BIT | VertexType::VERTEX_16BIT | VertexType::TRANSFORM_2D,
            n, core::ptr::null_mut(), v as *const c_void);
    }
}

/// Las pruebas para la silueta: el peleador entero, sin mirar los bits del peso del brillo (graficos/brillo.rs).
unsafe fn pruebas_silueta(lado: usize) {
    unsafe {
        let a = alfa_objeto(lado) as i32;
        sys::sceGuStencilFunc(StencilFunc::Equal, a, MASCARA_SIN_NIVEL);
        sys::sceGuAlphaFunc(sys::AlphaFunc::Less, a, MASCARA_OBJETO);
    }
}

/// La silueta del peleador, en las casillas de todas sus texturas.
unsafe fn silueta(l: &crate::modelo::Lineas, lado: usize, rl: [i32; 4]) {
    unsafe {
        pruebas_silueta(lado);
        let mut c = crate::celshading::Casillas::VACIAS;
        l.rects(rl).for_each(|(codigo, _)| c.juntar(l.casillas(codigo)));
        cuatro_en(&c, rl);
    }
}

/// Lo que pediría el contorno completo de cada peleador en este cuadro, en píxeles, y su paso de `Cercania` (para caida.rs).
pub static mut REPASO: [(i32, u8); 2] = [(0, 0); 2];

/// Lo más que recorre el contorno completo de un peleador, en píxeles (las cuatro pasadas de todos sus códigos): en la PSP son unos 8,4 ms por
/// millón. Más que esto (un primer plano con medio cuerpo encima de la cámara), solo la silueta.
const TOPE: i32 = 2_000_000;

/// `cuatro` en las casillas `c` de `r`, o en `r` entero si no se ahorra casi nada. El resultado es el mismo: fuera de las casillas
/// no hay píxeles con ese código, y las que se repasan no se pisan.
unsafe fn cuatro_en(c: &crate::celshading::Casillas, r: [i32; 4]) {
    unsafe {
        if c.area(r) * 5 < (r[2] - r[0]) * (r[3] - r[1]) * 4 {
            c.trozos(r, |t| cuatro(t));
        } else {
            cuatro(r);
        }
    }
}

fn cortar(a: [i32; 4], b: [i32; 4]) -> Option<[i32; 4]> {
    let r = [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])];
    (r[0] < r[2] && r[1] < r[3]).then_some(r)
}

/// El contorno de los dos peleadores sobre el cuadro `fb` (dirección del búfer en dibujo, 512 de ancho, 8888), solo
/// dentro del rectángulo de pantalla de cada uno (`rects`, modelo::RECT; None = no se dibujó). Antes recorría los
/// 480 x 272 enteros 8 veces: en la PSP real el GE pasaba de ~18 a 75 ms por cuadro. El alfa lo borra después
/// `borrar_alfa`. Deja la máscara de píxel a 0. `lineas`: el contorno completo, con las líneas de dentro de los
/// peleadores que las traigan (modelo::LINEAS).
#[inline(never)]
pub unsafe fn contorno(fb: *const u8, rects: [Option<[i32; 4]>; 2], cerca: [bool; 2], lineas: Option<&[crate::modelo::Lineas; 2]>) {
    if rects.iter().all(|r| r.is_none()) {
        unsafe { sys::sceGuPixelMask(0) };
        return;
    }
    unsafe {
        sys::sceGuDisable(GuState::DepthTest);
        sys::sceGuDisable(GuState::Lighting);
        // silueta (modelo::CERCA): GfxAlphaKey_Draw, antes del contorno como en BtlObj_BeginDraw: el color de la CLUT
        // de la tecla con su alfa sobre los píxeles con el número del peleador (que solo escribió el stencil)
        if cerca.iter().any(|c| *c) {
            sys::sceGuDisable(GuState::Texture2D);
            sys::sceGuDisable(GuState::AlphaTest);
            sys::sceGuEnable(GuState::Blend);
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
            sys::sceGuEnable(GuState::StencilTest);
            sys::sceGuStencilOp(StencilOperation::Keep, StencilOperation::Keep, StencilOperation::Keep);
            sys::sceGuPixelMask(0xff00_0000);
            for lado in 0..2 {
                if let (true, Some(r)) = (cerca[lado], rects[lado]) {
                    sys::sceGuStencilFunc(StencilFunc::Equal, alfa_objeto(lado) as i32, MASCARA_SIN_NIVEL);
                    sprites(r, 0, 0, color_silueta(0));
                }
            }
        }
        sys::sceGuEnable(GuState::Texture2D);
        sys::sceGuTexMapMode(TextureMapMode::TextureCoords, 0, 0);
        sys::sceGuTexMode(TexturePixelFormat::Psm8888, 0, 0, 0);
        sys::sceGuTexImage(MipmapLevel::None, 512, 512, 512, fb as *const c_void);
        sys::sceGuTexFunc(TextureEffect::Add, TextureColorComponent::Rgba);
        sys::sceGuTexFilter(TextureFilter::Nearest, TextureFilter::Nearest);
        sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
        sys::sceGuTexFlush();
        sys::sceGuEnable(GuState::Blend);
        let gris = OSCURO as u32 * 0x01_0101;
        // Cd - Cs · gris (ALPHA 0x62 del original con el gris como fuente)
        sys::sceGuBlendFunc(BlendOp::ReverseSubtract, BlendFactor::Fix, BlendFactor::Fix, gris, 0xff_ffff);
        sys::sceGuEnable(GuState::AlphaTest);
        sys::sceGuEnable(GuState::StencilTest);
        sys::sceGuStencilOp(StencilOperation::Keep, StencilOperation::Keep, StencilOperation::Incr);
        sys::sceGuPixelMask(0);
        for lado in 0..2 {
            let Some(rl) = rects[lado] else { continue };
            if let Some(l) = lineas.map(|l| &l[lado])
                .filter(|l| l.hay() && l.rects(rl).map(|(_, r)| (r[2] - r[0]) * (r[3] - r[1]) * 4).sum::<i32>() <= TOPE) {
                sys::sceGuColor(0xffff_ffff);
                static mut CERCANIA: [Cercania; 2] = [Cercania::nueva(), Cercania::nueva()];
                let px = l.rects(rl).map(|(c, r)| l.casillas(c).area(r) * 4).sum::<i32>();
                let paso = (*(&raw mut CERCANIA))[lado].cuadro(px);
                REPASO[lado] = (px, paso);
                if paso > 0 {
                    silueta(l, lado, rl);
                }
                for (codigo, r) in l.rects(rl) {
                    let cuerpo = paso > 0 && !l.es_cabeza(codigo);
                    if cuerpo && paso == Cercania::PASOS {
                        continue;
                    }
                    let g = if cuerpo { Cercania::oscuro(paso) as u32 * 0x01_0101 } else { gris };
                    sys::sceGuBlendFunc(BlendOp::ReverseSubtract, BlendFactor::Fix, BlendFactor::Fix, g, 0xff_ffff);
                    // el alfa entero: la marca de la línea es el bit 0, así que no cambia quién es menor
                    let a = crate::brillo::alfa(lado, codigo) as i32;
                    sys::sceGuStencilFunc(StencilFunc::Equal, a, 0xff);
                    sys::sceGuAlphaFunc(sys::AlphaFunc::Less, a, 0xff);
                    cuatro_en(l.casillas(codigo), r);
                }
                sys::sceGuBlendFunc(BlendOp::ReverseSubtract, BlendFactor::Fix, BlendFactor::Fix, gris, 0xff_ffff);
                continue;
            }
            if let Some(l) = lineas.map(|l| &l[lado]).filter(|l| l.hay()) {
                // pasa de TOPE: la silueta, también en sus casillas
                sys::sceGuColor(0xffff_ffff);
                silueta(l, lado, rl);
                continue;
            }
            pruebas_silueta(lado);
            for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                // solo en el trozo del peleador y donde el vecino está dentro de la pantalla visible
                if let Some(r) = cortar(rl, rect_contorno(dx, dy)) {
                    sprites(r, dx, dy, 0xffff_ffff);
                }
            }
        }
        sys::sceGuDisable(GuState::StencilTest);
        sys::sceGuDisable(GuState::Blend);
        sys::sceGuDisable(GuState::AlphaTest);
        // lo que había antes de la pasada: la mezcla del inicio (main.rs; el menú activa Blend sin volver a ponerla)
        // y la prueba de alfa que deja modelo::dibujar
        sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
        sys::sceGuAlphaFunc(sys::AlphaFunc::Greater, 0x20, 0xff);
        sys::sceGuDisable(GuState::Texture2D);
        sys::sceGuTexFunc(TextureEffect::Replace, TextureColorComponent::Rgba);
        sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
        sys::sceGuTexWrap(sys::GuTexWrapMode::Repeat, sys::GuTexWrapMode::Repeat);
        sys::sceGuEnable(GuState::DepthTest);
    }
}

/// Borra el número de los peleadores del alfa del cuadro, tras el contorno y el brillo. Deja la máscara de píxel a 0.
#[inline(never)]
pub unsafe fn borrar_alfa(rects: [Option<[i32; 4]>; 2]) {
    unsafe {
        sys::sceGuDisable(GuState::DepthTest);
        sys::sceGuDisable(GuState::Lighting);
        // el alfa de los rectángulos vuelve a 0 (el resto ya lo está: solo los peleadores escriben alfa), como lo
        // espera el HUD: sprite sin textura que solo escribe el stencil (sin la máscara de píxel del color)
        sys::sceGuDisable(GuState::Texture2D);
        sys::sceGuDisable(GuState::Blend);
        sys::sceGuDisable(GuState::AlphaTest);
        sys::sceGuStencilFunc(StencilFunc::Always, 0, 0xff);
        sys::sceGuStencilOp(StencilOperation::Replace, StencilOperation::Replace, StencilOperation::Replace);
        sys::sceGuPixelMask(0x00ff_ffff);
        for r in rects.iter().flatten() {
            sprites(*r, 0, 0, 0xffff_ffff);
        }
        sys::sceGuPixelMask(0);
        sys::sceGuDisable(GuState::StencilTest);
        sys::sceGuEnable(GuState::DepthTest);
    }
}
