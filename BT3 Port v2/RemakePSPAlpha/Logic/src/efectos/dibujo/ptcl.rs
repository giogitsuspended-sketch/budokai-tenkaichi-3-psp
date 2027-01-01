//! Dibujo de las partículas (EftPtcl_Draw, src/battle/eft_v.c) en el GE; la simulación está en graficos/ptcl.rs.
//! Solo en la PSP: el simulador del PC compila ptcl.rs sin este archivo.

use core::ffi::c_void;
use psp::sys::{self, BlendFactor, BlendOp, GuPrimitive, GuState, TextureColorComponent, TextureEffect, TextureFilter,
    VertexType};

use super::*;
use crate::Stats;
use crate::aura_media;
use crate::texpack::Paquete;

impl Modulo {
    /// EftPtcl_Draw de todos los emisores. `hojas`: las hojas de textura del conjunto por índice de entrada;
    /// `ojo`, en coordenadas del juego.
    pub unsafe fn dibujar(&self, hojas: &dyn Fn(usize) -> Option<Paquete>, ojo: V3, st: &mut Stats) {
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
        // Vu0Cur_ProjectPoints (src/sys/vu0_b_c.c, la prueba de EftPtcl_DrawAxisQuads / DrawSprites): el juego descarta
        // el cuadro entero si algún vértice queda detrás de la cámara (w < 0) o fuera de los 4096 de coordenadas
        // del GS. El GE de la PSP recorta cada triángulo por separado: sin esta prueba, de un cuadro que atraviesa
        // la cámara queda un triángulo suelto (cuñas de bordes duros con la cámara pegada, como en la
        // transformación). Proyección × vista del cuadro, en las coordenadas del port
        // (la forma 0 no: esa se recorta, recortar_cuadro)
        let pv = unsafe { proy_vista() };
        let [eje_x, eje_y] = ejes_pantalla(&pv);
        let cabida = Cabida::de(&pv);
        let mut hay = false;
        for e in self.emisores.iter() {
            if !e.vivo() || e.head == NIL || e.flags & E_FRONT != 0 && !crate::ptcl::a_la_vista(e.hoja) {
                continue;
            }
            // recogiendo el aura a baja resolución (graficos/aura_media.rs): solo sus cuadros, sin tocar el GE
            let graba = aura_media::grabando();
            if graba && !aura_media::emisor(e.hoja, e.tex_idx, e.def.b(d::LAYER) == 1) {
                continue;
            }
            let tex = if graba { None } else { hojas(e.hoja) };
            if tex.is_none() && !graba {
                continue;
            }
            if let Some(tex) = tex.as_ref() {
                unsafe {
                if !hay {
                    hay = true;
                    sys::sceGuDisable(GuState::Lighting);
                    sys::sceGuEnable(GuState::Texture2D);
                    sys::sceGuEnable(GuState::Blend);
                    sys::sceGuDepthMask(1);
                    sys::sceGuEnable(GuState::Fragment2X);
                    // prueba de alfa (no es del juego): fuera los fragmentos con alfa <= 4 de 255 (aportan menos del 2 %); el GE
                    // no los mezcla con la pantalla, y estos cuadros grandes y casi transparentes en sus bordes son
                    // casi todo relleno
                    sys::sceGuEnable(GuState::AlphaTest);
                    sys::sceGuAlphaFunc(sys::AlphaFunc::Greater, 4, 0xff);
                    sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
                    sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
                    sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
                    sys::sceGuTexScale(1.0, 1.0);
                    sys::sceGuTexOffset(0.0, 0.0);
                    sys::sceGumMatrixMode(sys::MatrixMode::Model);
                    sys::sceGumLoadIdentity();
                }
                if !tex.usar(e.tex_idx, e.tex_idx) {
                    continue;
                }
                if !capa_ge(tex, e.tex_idx, e.def.b(d::LAYER)) {
                    continue;
                }
                if e.flags & E_FRONT != 0 {
                    sys::sceGuDisable(GuState::DepthTest);
                } else {
                    sys::sceGuEnable(GuState::DepthTest);
                }
                }
            }
            let df = e.def;
            let forma = df.b(d::SHAPE);
            let centrado = df.b(d::CENTRED);
            let f80 = df.u32(d::FLAGS) & 0x80 != 0;
            // todas las partículas del emisor en un solo dibujo (mismo estado y textura; antes, un dibujo por
            // partícula: cada dibujo suelto cuesta ~1 µs de GE y ~2,5 µs de CPU en la PSP). Dos triángulos por
            // partícula, en el mismo orden y con la misma orientación que la tira de 4 de antes.
            let mut cuantas = 0usize;
            let mut alfa = 0.0f32;
            let mut i = e.head;
            while i != NIL {
                let p = &self.pool[i as usize];
                i = p.next;
                if p.flags & P_VISIBLE != 0 {
                    cuantas += 1;
                    alfa = alfa.max(p.color[3]);
                }
            }
            if cuantas == 0 {
                continue;
            }
            // aditiva o que resta: hasta dos cuadros por partícula (alfa_aditiva: lo que pasa de 0x80 en el GS)
            let capa = df.b(d::LAYER);
            let escala = match tex.as_ref() {
                Some(t) if !matches!(capa, 1..=3) => unsafe { refuerza(t, e.tex_idx, alfa) },
                _ => 1.0,
            };
            let cabe = cuantas * 6 * if matches!(capa, 1 | 2) { 2 } else { 1 };
            let vt = if graba { core::ptr::null_mut() } else { unsafe { sys::sceGuGetMemory((cabe * core::mem::size_of::<Vt>()) as i32) as *mut Vt } };
            let mut nv = 0usize;
            let mut nr = 0usize;
            let mut i = e.head;
            while i != NIL {
                let p = &self.pool[i as usize];
                i = p.next;
                if p.flags & P_VISIBLE == 0 {
                    continue;
                }
                // los trazos finos se quedan en el dibujo normal
                let fina = || forma == 0 && aura_media::fina(p.width, profundidad(&pv, &p.pos));
                if if graba { fina() } else { aura_media::aparte(e.hoja, capa == 1, fina) } {
                    continue;
                }
                let mut q = [[0.0f32; 3]; 4];
                let (u, v) = ([0.0 * e.du + p.u0, e.du + p.u0], [0.0 * e.dv + p.v0, e.dv + p.v0]);
                let uv = [[u[0], v[0]], [u[1], v[0]], [u[0], v[1]], [u[1], v[1]]];
                // lo más lejos que queda una esquina
                let radio = if forma == 1 { p.height + p.height } else { p.width + p.height };
                if forma == 0 {
                    // EftPtcl_DrawAxisQuads / DrawAxisPolys: cuadro a lo largo del eje, de cara a la cámara
                    let half = esc(norm(cruz(p.axis, res(p.pos, ojo))), p.width);
                    let len = esc(p.axis, p.height);
                    let (a, b, c2, d2) = if f80 { (0, 1, 2, 3) } else { (2, 3, 0, 1) };
                    q[a] = sum(p.pos, half);
                    q[b] = res(p.pos, half);
                    q[c2] = sum(q[a], len);
                    q[d2] = sum(q[b], len);
                    if centrado != 0 {
                        q[a] = res(q[a], len);
                        q[b] = res(q[b], len);
                    }
                } else {
                    // formas 1 / 2: sprite paralelo a la pantalla (en el mundo), girado `rot`
                    let (x, y) = (eje_x, eje_y);
                    let (s, c) = sc(p.rot);
                    let xr = sum(esc(x, c), esc(y, s));
                    let yr = sum(esc(x, -s), esc(y, c));
                    let (w, h) = if forma == 1 { (p.height, p.height) } else { (p.width, p.height) };
                    let (ax, ay) = (esc(xr, w), esc(yr, h));
                    q[0] = res(res(p.pos, ax), ay);
                    q[1] = res(sum(p.pos, ax), ay);
                    q[2] = sum(res(p.pos, ax), ay);
                    q[3] = sum(sum(p.pos, ax), ay);
                }
                // casi siempre cabe de sobra y no hace falta proyectar sus cuatro esquinas
                let sobra = cabida.esfera(&p.pos, radio);
                if !sobra && !q.iter().all(|v| v.iter().all(|x| x.is_finite())) {
                    continue;
                }
                let entero = sobra || q.iter().all(|v| cabe_en_el_ge(&pv, v));
                if !sobra && forma == 0 && !graba {
                    acerca_el_plano(&pv, &q);
                }
                // EftPtcl_Draw: forma 0 con la flag 2 = EftPtcl_DrawAxisPolys, que recorta en vez de descartar. Aquí se recorta toda la forma 0 (no es del
                // juego): son trazos largos, y a la espada de luz de Super Vegito le faltaba un trozo, con el borde recto a la vista
                if !entero && forma != 0 && !q.iter().all(|v| proyectable(&pv, v)) {
                    continue;
                }
                // Vec4_ToInt del color (0x80 = neutro / opaco); con Fragment2X el RGB va tal cual y el alfa se dobla
                let c8 = |x: f32| (x as u32).min(255);
                let rgb = c8(p.color[0]) | c8(p.color[1]) << 8 | c8(p.color[2]) << 16;
                for col in color_capa(capa, rgb, p.color[3] / escala) {
                    if col == 0 {
                        continue;
                    }
                    if graba {
                        aura_media::emitir(&pv, &q, &uv, col, false);
                        continue;
                    }
                    if !entero {
                        // juntos y antes que los enteros, en el mismo orden en que salían de uno en uno
                        let mut out = [([0.0f32; 3], [0.0f32; 2]); 36];
                        let n = recortar_cuadro(&pv, &q, &uv, [[0, 1, 2], [1, 2, 3]], &mut out);
                        let buf = unsafe { &mut *(&raw mut RECORTES) };
                        if nr + n > buf.len() {
                            unsafe { soltar_recortes(&buf[..nr], st) };
                            nr = 0;
                        }
                        for (p, t) in &out[..n] {
                            buf[nr] = [t[0].to_bits(), t[1].to_bits(), col, (p[0] * 0.1).to_bits(), (-p[1] * 0.1).to_bits(), (-p[2] * 0.1).to_bits()];
                            nr += 1;
                        }
                        continue;
                    }
                    if nv + 6 > cabe {
                        continue;
                    }
                    // la tira 0 1 2 3 = los triángulos (0 1 2) y (2 1 3)
                    let e: [Vt; 4] = core::array::from_fn(|j| Vt { u: uv[j][0], v: uv[j][1], color: col, x: q[j][0] * 0.1, y: -q[j][1] * 0.1,
                        z: -q[j][2] * 0.1 });
                    for j in [0usize, 1, 2, 2, 1, 3] {
                        unsafe { *vt.add(nv) = e[j] };
                        nv += 1;
                    }
                }
            }
            if nr > 0 {
                unsafe { soltar_recortes(&(&*(&raw const RECORTES))[..nr], st) };
            }
            if nv > 0 {
                unsafe {
                    sys::sceGumDrawArray(GuPrimitive::Triangles,
                        VertexType::TEXTURE_32BITF | VertexType::COLOR_8888 | VertexType::VERTEX_32BITF
                            | VertexType::TRANSFORM_3D,
                        nv as i32, core::ptr::null_mut(), vt as *const c_void);
                }
                st.llamadas += 1;
                st.triangulos += (nv / 3) as u32;
            }
        }
        if hay {
            unsafe {
                sys::sceGuEnable(GuState::DepthTest);
                sys::sceGuDepthMask(0);
                sys::sceGuDisable(GuState::Fragment2X);
                sys::sceGuDisable(GuState::AlphaTest);
                sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
                sys::sceGuDisable(GuState::Texture2D);
                sys::sceGuDisable(GuState::Blend);
                sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
            }
        }
    }
}

/// Los vértices de los cuadros recortados de un emisor, hasta dibujarlos todos juntos: sueltos, cada uno era una llamada.
static mut RECORTES: [[u32; 6]; 432] = [[0; 6]; 432];

unsafe fn soltar_recortes(v: &[[u32; 6]], st: &mut Stats) {
    if v.is_empty() {
        return;
    }
    unsafe {
        let vt = sys::sceGuGetMemory((v.len() * 24) as i32) as *mut [u32; 6];
        core::ptr::copy_nonoverlapping(v.as_ptr(), vt, v.len());
        sys::sceGumDrawArray(GuPrimitive::Triangles,
            VertexType::TEXTURE_32BITF | VertexType::COLOR_8888 | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_3D,
            v.len() as i32, core::ptr::null_mut(), vt as *const c_void);
    }
    st.llamadas += 1;
    st.triangulos += (v.len() / 3) as u32;
}

/// Profundidad en metros de un punto del juego.
pub fn profundidad(pv: &[[f32; 4]; 4], g: &V3) -> f32 {
    (pv[0][3] * g[0] - pv[1][3] * g[1] - pv[2][3] * g[2]) * 0.1 + pv[3][3]
}

/// a × b de dos matrices del GU (columnas x, y, z, w).
fn producto(a: &sys::ScePspFMatrix4, b: &sys::ScePspFMatrix4) -> [[f32; 4]; 4] {
    let col = |m: &sys::ScePspFMatrix4, k: usize| -> [f32; 4] {
        let c = [&m.x, &m.y, &m.z, &m.w][k];
        [c.x, c.y, c.z, c.w]
    };
    let mut r = [[0.0f32; 4]; 4];
    for (k, rk) in r.iter_mut().enumerate() {
        let bk = col(b, k);
        for f in 0..4 {
            rk[f] = (0..4).map(|j| col(a, j)[f] * bk[j]).sum();
        }
    }
    r
}

/// Proyección × vista del cuadro actual, en las coordenadas del port. Deja la matriz del modelo activa.
pub unsafe fn proy_vista() -> [[f32; 4]; 4] {
    unsafe {
        let mut pm: sys::ScePspFMatrix4 = core::mem::zeroed();
        let mut vm: sys::ScePspFMatrix4 = core::mem::zeroed();
        sys::sceGumMatrixMode(sys::MatrixMode::Projection);
        sys::sceGumStoreMatrix(&mut pm);
        sys::sceGumMatrixMode(sys::MatrixMode::View);
        sys::sceGumStoreMatrix(&mut vm);
        sys::sceGumMatrixMode(sys::MatrixMode::Model);
        producto(&pm, &vm)
    }
}

/// Un cuadro recortado contra la vista (recortar_cuadro), en su propio dibujo y con el estado ya puesto.
pub unsafe fn dibujar_recortado(pv: &[[f32; 4]; 4], q: &[V3; 4], uv: &[[f32; 2]; 4], tris: [[usize; 3]; 2], color: u32,
    st: &mut Stats) {
    let mut out = [([0.0f32; 3], [0.0f32; 2]); 36];
    let n = recortar_cuadro(pv, q, uv, tris, &mut out);
    if n == 0 {
        return;
    }
    unsafe {
        let vt = sys::sceGuGetMemory((n * 24) as i32) as *mut [u32; 6];
        for (k, (p, t)) in out[..n].iter().enumerate() {
            *vt.add(k) = [t[0].to_bits(), t[1].to_bits(), color, (p[0] * 0.1).to_bits(), (-p[1] * 0.1).to_bits(),
                (-p[2] * 0.1).to_bits()];
        }
        sys::sceGumDrawArray(GuPrimitive::Triangles,
            VertexType::TEXTURE_32BITF | VertexType::COLOR_8888 | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_3D,
            n as i32, core::ptr::null_mut(), vt as *const c_void);
    }
    st.llamadas += 1;
    st.triangulos += (n / 3) as u32;
}

/// Un trazo largo (rayos, cadenas, cintas, enlaces) que pasa junto a la cámara: que el plano cercano del cuadro siguiente lo deje entero
/// (graficos/profundidad.rs). Sin esto llegaba a 1 m y cortaba en recto la espada de luz de Super Vegito.
pub fn acerca_el_plano(pv: &[[f32; 4]; 4], q: &[V3; 4]) {
    let v = q.map(|g| {
        let c = a_recorte(pv, &g);
        [c[0], c[1], -c[3]]
    });
    // (las coordenadas de recorte ya llevan el foco)
    crate::profundidad::mira_triangulo([v[0], v[1], v[2]], 1.0, 1.0);
    crate::profundidad::mira_triangulo([v[1], v[2], v[3]], 1.0, 1.0);
}

/// Si el GE no puede con el cuadro `q` (`cabe_en_el_ge`), lo dibuja recortado y devuelve true: si no, tiraba el triángulo entero y al rayo le faltaba un
/// costado. `col`: el color de las esquinas 0 y 1, y el de las 2 y 3.
pub unsafe fn si_no_cabe(pv: &[[f32; 4]; 4], q: &[V3; 4], uv: &[[f32; 2]; 4], tris: [[usize; 3]; 2], col: [u32; 2], st: &mut Stats) -> bool {
    acerca_el_plano(pv, q);
    if q.iter().all(|v| cabe_en_el_ge(pv, v)) {
        return false;
    }
    let mut out = [([0.0f32; 3], [0.0f32; 2]); 36];
    let n = recortar_cuadro(pv, q, uv, tris, &mut out);
    // el mismo recorte otra vez, con lo avanzado de un color al otro en lugar de la textura
    let mut t = [([0.0f32; 3], [0.0f32; 2]); 36];
    if col[0] != col[1] {
        recortar_cuadro(pv, q, &[[0.0; 2], [0.0; 2], [1.0; 2], [1.0; 2]], tris, &mut t);
    }
    if n > 0 {
        unsafe {
            let vt = sys::sceGuGetMemory((n * 24) as i32) as *mut [u32; 6];
            if vt.is_null() {
                return true;
            }
            for (k, ((p, u), (_, t))) in out[..n].iter().zip(&t).enumerate() {
                let c = |s: u32| {
                    let (a, b) = ((col[0] >> s & 0xff) as f32, (col[1] >> s & 0xff) as f32);
                    ((a + (b - a) * t[0] + 0.5) as u32).min(255) << s
                };
                *vt.add(k) = [u[0].to_bits(), u[1].to_bits(), c(0) | c(8) | c(16) | c(24), (p[0] * 0.1).to_bits(), (-p[1] * 0.1).to_bits(),
                    (-p[2] * 0.1).to_bits()];
            }
            sys::sceGumDrawArray(GuPrimitive::Triangles,
                VertexType::TEXTURE_32BITF | VertexType::COLOR_8888 | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_3D,
                n as i32, core::ptr::null_mut(), vt as *const c_void);
        }
        st.llamadas += 1;
        st.triangulos += (n / 3) as u32;
    }
    true
}

/// Normal blending with a vertex alpha over 0x80. In the GS the alpha is texture x vertex / 128 and reaches almost 2, so what is half
/// transparent in the texture ends up solid; the GE's vertex goes up to 1. The palette of the entry `pal` is loaded with its alpha multiplied by
/// `a` / 128 (`a`: the greatest alpha of what is going to be drawn) and what it returns divides the alpha of each vertex. After `Paquete::usar`.
pub(crate) unsafe fn refuerza(tex: &crate::texpack::Paquete, pal: usize, a: f32) -> f32 {
    if a <= 130.0 {
        return 1.0;
    }
    let Some(p) = tex.paleta(pal) else { return 1.0 };
    let s = a.min(255.0) / 128.0;
    let k = (s * 256.0) as u32;
    unsafe {
        let m = sys::sceGuGetMemory(p.len() as i32 + 16) as usize;
        let dest = ((m + 15) & !15) as *mut u32;
        // de color en color (la paleta va alineada a 16) y no byte a byte: son 256 por emisor en cada cuadro
        let de = p.as_ptr() as *const u32;
        for i in 0..p.len() / 4 {
            let c = *de.add(i);
            *dest.add(i) = c & 0xff_ffff | ((c >> 24) * k >> 8).min(255) << 24;
        }
        sys::sceGuClutLoad(p.len() as i32 / 32, dest as *const c_void);
    }
    s
}

/// The colours of the one or two passes of something that is additive or normal, with `escala` from `refuerza`.
pub(crate) fn colores(aditiva: bool, c: [f32; 4], escala: f32) -> [u32; 2] {
    let c8 = |x: f32| (x.max(0.0) as u32).min(255);
    crate::ptcl::color_capa(aditiva as u8, c8(c[0]) | c8(c[1]) << 8 | c8(c[2]) << 16, c[3] / escala)
}

/// La mezcla de una capa de la tabla de orden (sys/gfx_ot.c:11): 0 normal, 1 aditiva, 2 = Cd - Cs × As, 3 = Cd × (1 + As);
/// en la 3 carga además la paleta en gris de la entrada `pal` (`gris_capa3`). Después de `Paquete::usar`. false sin
/// paleta.
pub(crate) unsafe fn capa_ge(tex: &crate::texpack::Paquete, pal: usize, capa: u8) -> bool {
    unsafe {
        match capa {
            3 => {
                let Some(p) = tex.paleta(pal) else { return false };
                let m = sys::sceGuGetMemory(p.len() as i32 + 16) as usize;
                let gris = ((m + 15) & !15) as *mut u32;
                for (k, c) in p.chunks_exact(4).enumerate() {
                    *gris.add(k) = 0xff00_0000 | gris_capa3(c[3] as u32) * 0x01_0101;
                }
                sys::sceGuClutLoad(p.len() as i32 / 32, gris as *const c_void);
                sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::Color, BlendFactor::Fix, 0, 0xffff_ffff);
            }
            2 => sys::sceGuBlendFunc(BlendOp::ReverseSubtract, BlendFactor::SrcAlpha, BlendFactor::Fix, 0, 0xffff_ffff),
            1 => sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::Fix, 0, 0xffff_ffff),
            _ => sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0),
        }
    }
    true
}
