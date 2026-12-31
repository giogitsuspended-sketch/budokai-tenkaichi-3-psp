//! Superficies animadas del escenario: agua, lava, cascadas y reflejos. Datos: assets/e<NN>_sup.bin ("BT3S") y
//! assets/e<NN>_sup_tex.bin ("BT3T"), de Scripts/extraccion/export_psp_superficies.py (formato en su cabecera). Un
//! escenario sin archivos no tiene superficies.
//!
//! Del juego: gEftSurf (src/battle/eft_c.c, eft_a.c, eft_d.c).
//! - EftSurf_Animate: en cada actualización (30 Hz, sin pausa) la textura de cada malla avanza (du, dv) y vuelve al
//!   pasar de 1; las que reflejan cambian de cuadro (EftSurf_StepAnim).
//! - EftSurf_DrawMeshes: después del escenario, con prueba de profundidad y sin escribirla, bilineal, textura repetida y
//!   mezcla normal (capa 0 de la tabla de orden, ALPHA 0x44) o aditiva (capa 1, 0x48: bit 8 de la malla).
//! - Las que reflejan (bit 0x800) se dibujan dos veces: con la paleta de la luz (EftGfx_LightClutDiffuse), mezcla
//!   normal; y con la del brillo (EftGfx_LightClutSpecular), aditiva, que se apaga con la distancia. La del brillo
//!   depende de la cámara: se calcula aquí en cada cuadro (256 productos escalares).
//! - Las de "solo cerca" (bit 0x200) se apagan entre 20 y 40 m.
//!
//! Diferencias con el juego (por la PSP):
//! - Sin tabla de orden por triángulo: las mallas van en el orden del exportador (zBias y tipo).
//! - El brillo se apaga con la niebla del GE (lineal con la profundidad, de 0,3 a 1 de la distancia del escenario) en vez
//!   de 1 - d² / D² por vértice: así la CPU no toca los vértices.
//! - Texturas con mipmaps (como el terreno).
//! - EftStage_GetTintScale no se aplica aquí: el oscurecimiento del port es un rectángulo encima de todo el escenario.
//! - Los triángulos que cruzan el plano cercano o la banda de guarda se recortan en la CPU, como los del terreno.

use core::ffi::c_void;
use psp::Align16;
use psp::sys::{self, GuState, ScePspFMatrix4};

use crate::escenario::{a_vista, contar, rd32, recortar, triangulos_sin_aviso, Piramide, CERCA, F_X, F_Y,
                       GUARDA, P, TIPO, V, V0};
use crate::lector_esc as archivos;
use crate::reserva_esc::{medida, tomar_en, ver, Trozo};
use crate::texpack::{self, Paquete};
use crate::Stats;

const CABECERA: usize = 0x30;
const TAM_MALLA: usize = 48;
/// Igual en export_psp_superficies.py.
const MAX_MALLAS: usize = 512;

const ADITIVA: u8 = 1;
const REFLEJA: u8 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
struct Malla {
    c: [f32; 3],
    r: f32,
    v0: u32,
    nv: u32,
    du: f32,
    dv: f32,
    tipo: u8,
    entrada: u8,
    cerca: u8,
    _p: u8,
    /// centro de la malla del juego (EftSurfMesh.center), para "solo cerca"
    cx: f32,
    cz: f32,
    _q: u32,
}

static mut MALLAS: Trozo = Trozo::VACIO;
static mut TEXTURAS: Trozo = Trozo::VACIO;
/// Desplazamiento de la textura de cada malla.
static mut UV: [[f32; 2]; MAX_MALLAS] = [[0.0; 2]; MAX_MALLAS];
/// Vértices recortados o con el alfa cambiado de este cuadro, una copia por paridad (crate::par), como escenario.rs.
const MAX_SALIDA: usize = 2048;
static mut SALIDA: Align16<[[V; MAX_SALIDA]; 2]> = Align16([[V0; MAX_SALIDA]; 2]);
/// Paleta del brillo, una por paridad.
static mut BRILLO: Align16<[[u32; 256]; 2]> = Align16([[0; 256]; 2]);
/// Trozos que reflejan de este cuadro, para la segunda pasada.
const MAX_TROZOS: usize = 512;
static mut TROZOS: [(*const V, u32); MAX_TROZOS] = [(core::ptr::null(), 0); MAX_TROZOS];

pub struct Superficies {
    tex: Paquete,
    n: usize,
    ov: usize,
    cuadros: usize,
    entrada0: usize,
    avance: f32,
    potencia: f32,
    lejos: f32,
    reflejos: usize,
    acc: f32,
    cuadro: usize,
}

unsafe fn tamanos(esc: u8) -> (usize, usize) {
    unsafe {
        archivos::abrir(esc);
        let (m, t) = (archivos::tam(archivos::SUP), archivos::tam(archivos::SUP_TEX));
        if m == 0 || t == 0 { (0, 0) } else { (m + 16, t + 16) }
    }
}

/// Lo que piden las superficies de `esc` a reserva_esc::reservar (0: no tiene).
pub unsafe fn bytes(esc: u8) -> usize {
    unsafe {
        let (m, t) = tamanos(esc);
        medida(m) + medida(t)
    }
}

/// Suelta los trozos de la reserva, antes de `reserva_esc::liberar`.
pub unsafe fn vaciar() {
    unsafe {
        *(&raw mut MALLAS) = Trozo::VACIO;
        *(&raw mut TEXTURAS) = Trozo::VACIO;
    }
}

unsafe fn mallas(n: usize) -> &'static [Malla] {
    unsafe { core::slice::from_raw_parts(ver(&raw const MALLAS).as_ptr().add(CABECERA) as *const Malla, n) }
}

/// Carga las superficies de `esc`. None si no tiene o si un dato no cabe en lo leído.
pub unsafe fn cargar(esc: u8) -> Option<Superficies> {
    unsafe {
        let (m, t) = tamanos(esc);
        if m == 0 {
            return None;
        }
        let falla = |motivo: &[u8]| {
            crate::registro::linea(&[b"superficies: ", motivo]);
            None
        };
        if !(tomar_en(crate::reserva_esc::Parte::Soltable, &raw mut TEXTURAS, t) && tomar_en(crate::reserva_esc::Parte::Soltable, &raw mut MALLAS, m)) {
            return falla(b"reserva");
        }
        let Some(tex) = texpack::cargar_mapa(archivos::SUP_TEX, ver(&raw const TEXTURAS)) else { return falla(b"texturas") };
        let buf = ver(&raw const MALLAS);
        let len = archivos::leer(archivos::SUP, buf);
        const _: () = assert!(core::mem::size_of::<Malla>() == TAM_MALLA && core::mem::size_of::<V>() == 24);
        if len < CABECERA || &buf[0..4] != b"BT3S" || rd32(buf, 4) != 1 {
            return falla(b"cabecera");
        }
        let (n, nv) = (rd32(buf, 8) as usize, rd32(buf, 12) as usize);
        let (cuadros, entrada0) = (rd32(buf, 16) as usize, rd32(buf, 20) as usize);
        let f = |o: usize| f32::from_bits(rd32(buf, o));
        let (avance, potencia, lejos) = (f(24), f(28), f(32));
        let (ov, reflejos) = (rd32(buf, 36) as usize, rd32(buf, 40) as usize);
        if n > MAX_MALLAS || nv > 1 << 20 || cuadros > 64 || CABECERA + n * TAM_MALLA > len || ov % 16 != 0 || reflejos % 16 != 0
            || ov.saturating_add(nv * 24) > len || reflejos.saturating_add(cuadros * 2048) > len
            || (cuadros > 0 && !(0..cuadros).all(|i| tex.entrada(entrada0 + i).is_some_and(|e| e.colores == 256)))
            || !(avance.is_finite() && potencia.is_finite() && lejos > 0.0 && lejos.is_finite()) {
            return falla(b"datos");
        }
        for m in mallas(n) {
            if !(m.c.iter().all(|x| x.is_finite()) && m.r.is_finite() && m.du.is_finite() && m.dv.is_finite())
                || m.nv % 3 != 0 || m.nv > 65535 || m.v0 as usize + m.nv as usize > nv || m.tipo > REFLEJA
                || tex.entrada(m.entrada as usize).is_none() || (m.tipo == REFLEJA && cuadros == 0) {
                return falla(b"malla");
            }
        }
        // el GE lee los vértices por DMA
        sys::sceKernelDcacheWritebackRange(buf.as_ptr() as *const c_void, len as u32);
        *(&raw mut UV) = [[0.0; 2]; MAX_MALLAS];
        Some(Superficies { tex, n, ov, cuadros, entrada0, avance, potencia, lejos, reflejos, acc: 0.0, cuadro: 0 })
    }
}

impl Superficies {
    /// EftSurf_Animate y EftSurf_StepAnim: un paso de 30 Hz.
    pub unsafe fn paso(&mut self) {
        unsafe {
            let uv = &mut *(&raw mut UV);
            for (o, m) in uv.iter_mut().zip(mallas(self.n)) {
                if m.tipo != REFLEJA {
                    for (x, d) in o.iter_mut().zip([m.du, m.dv]) {
                        *x += d;
                        if *x > 1.0 {
                            *x -= 1.0;
                        }
                    }
                }
            }
            if self.cuadros > 0 {
                self.acc += self.avance;
                if self.acc >= 1.0 {
                    self.acc = 0.0;
                    self.cuadro = (self.cuadro + 1) % self.cuadros;
                }
            }
        }
    }

    /// EftGfx_LightClutSpecular con la vista `v`: v = (c · h) × potencia × 255 por color, gris con alfa 1. `h` = r girado
    /// por la inversa de la vista, así que c · h = (los tres ejes de la cámara por c) · r, con r ya en el archivo.
    unsafe fn brillo(&self, v: &ScePspFMatrix4) -> *const u32 {
        unsafe {
            // ejes de la cámara en el mundo del juego (x, -y, -z del port): derecha, abajo y adelante
            let der = [v.x.x, -v.y.x, -v.z.x];
            let aba = [-v.x.y, v.y.y, v.z.y];
            let ade = [-v.x.z, v.y.z, v.z.z];
            // c = -adelante en el marco de la superficie (1,0,0), (0,0,1), (0,-1,0)
            let c = [-ade[0], -ade[2], ade[1]];
            let k = self.potencia * 255.0 / 16384.0;
            let q = [der, aba, ade].map(|e| (c[0] * e[0] + c[1] * e[1] + c[2] * e[2]) * k);
            let r = ver(&raw const MALLAS).as_ptr().add(self.reflejos + self.cuadro * 2048) as *const [i16; 4];
            let pal = &mut (*(&raw mut BRILLO)).0[crate::par()];
            for (i, p) in pal.iter_mut().enumerate() {
                let e = *r.add(i);
                let x = (q[0] * e[0] as f32 + q[1] * e[1] as f32 + q[2] * e[2] as f32).clamp(0.0, 255.0) as u32;
                *p = 0xff00_0000 | x << 16 | x << 8 | x;
            }
            sys::sceKernelDcacheWritebackRange(pal.as_ptr() as *const c_void, 1024);
            pal.as_ptr()
        }
    }

    /// Dibuja las superficies con la vista `vista` (ya cargada, modelo identidad), justo después del terreno.
    #[inline(never)]
    pub unsafe fn dibujar(&self, vista: &ScePspFMatrix4, encuadre: f32, st: &mut Stats) {
        unsafe {
            let pir = Piramide::nueva(encuadre);
            let base = ver(&raw const MALLAS).as_ptr().add(self.ov) as *const V;
            let salida = &mut (*(&raw mut SALIDA)).0[crate::par()];
            let trozos = &mut *(&raw mut TROZOS);
            let uv = &*(&raw const UV);
            // banda de guarda: distancia de un punto a sus planos (normalizada)
            let inv_gx = 1.0 / crate::sqrt(F_X * F_X + GUARDA * GUARDA);
            let inv_gy = 1.0 / crate::sqrt(F_Y * F_Y + GUARDA * GUARDA);
            // el ojo en el mundo: ojo = -R^T t
            let m = vista;
            let ojo_x = -(m.x.x * m.w.x + m.x.y * m.w.y + m.x.z * m.w.z);
            let ojo_z = -(m.z.x * m.w.x + m.z.y * m.w.y + m.z.z * m.w.z);

            sys::sceGumUpdateMatrix();
            sys::sceGuDisable(GuState::Lighting);
            sys::sceGuEnable(GuState::Texture2D);
            sys::sceGuEnable(GuState::Blend);
            // sin prueba de alfa en el juego; aquí se saltan los píxeles de alfa 0, que no cambian nada
            sys::sceGuEnable(GuState::AlphaTest);
            sys::sceGuAlphaFunc(sys::AlphaFunc::Greater, 0, 0xff);
            sys::sceGuTexFunc(sys::TextureEffect::Modulate, sys::TextureColorComponent::Rgba);
            sys::sceGuTexFilter(sys::TextureFilter::LinearMipmapNearest, sys::TextureFilter::Linear);
            sys::sceGuTexLevelMode(sys::TextureLevelMode::Auto, 0.0);
            sys::sceGuTexWrap(sys::GuTexWrapMode::Repeat, sys::GuTexWrapMode::Repeat);
            sys::sceGuTexScale(1.0, 1.0);
            sys::sceGuEnable(GuState::Fragment2X);
            sys::sceGuEnable(GuState::DepthTest);
            sys::sceGuDepthMask(1);

            let mut ns = 0usize; // usado de SALIDA
            let mut nt = 0usize; // usado de TROZOS
            let mut pend = Pendiente { vs: core::ptr::null(), n: 0 };
            // (tipo, entrada, u, v) puestos en el GE
            let mut puesto: Option<(u8, u8, [f32; 2])> = None;
            for (i, ma) in mallas(self.n).iter().enumerate() {
                let p = a_vista(vista, ma.c);
                let (r, w) = (ma.r, -p[2]);
                if w + r < CERCA || pir.lateral(&p, w) > r {
                    continue;
                }
                let mut alfa = 256u32;
                if ma.cerca != 0 {
                    let (dx, dz) = (ma.cx - ojo_x, ma.cz - ojo_z);
                    let d2 = dx * dx + dz * dz;
                    if d2 > 1600.0 {
                        continue;
                    }
                    if d2 > 400.0 {
                        alfa = ((1.0 - (d2 - 400.0) / 1200.0) * 256.0) as u32;
                    }
                }
                let estado = (ma.tipo, ma.entrada, uv[i]);
                if puesto != Some(estado) {
                    pend.mandar(st, trozos, &mut nt, puesto.is_some_and(|e| e.0 == REFLEJA));
                    let antes = puesto;
                    if antes.map(|e| e.0 == ADITIVA) != Some(ma.tipo == ADITIVA) {
                        mezcla(ma.tipo == ADITIVA);
                    }
                    if antes.map(|e| (e.0, e.1)) != Some((ma.tipo, ma.entrada)) {
                        let e = if ma.tipo == REFLEJA { self.entrada0 + self.cuadro } else { ma.entrada as usize };
                        if !self.tex.usar(e, e) {
                            puesto = None;
                            continue;
                        }
                    }
                    if antes.map(|e| e.2) != Some(uv[i]) {
                        sys::sceGuTexOffset(uv[i][0], uv[i][1]);
                    }
                    puesto = Some(estado);
                }
                let vs = base.add(ma.v0 as usize);
                let dentro = w - r > 5.0 && (GUARDA * w - F_X * p[0].abs()) * inv_gx > r
                    && (GUARDA * w - F_Y * p[1].abs()) * inv_gy > r;
                let refleja = ma.tipo == REFLEJA;
                if dentro && alfa == 256 {
                    pend.sumar(vs, ma.nv, st, trozos, &mut nt, refleja);
                    continue;
                }
                let con_alfa = |mut v: V| {
                    v.color = v.color & 0xff_ffff | ((v.color >> 24) * alfa >> 8) << 24;
                    v
                };
                for k in (0..ma.nv as usize).step_by(3) {
                    let t = core::slice::from_raw_parts(vs.add(k), 3);
                    let vis: [[f32; 3]; 3] = core::array::from_fn(|j| a_vista(vista, [t[j].x, t[j].y, t[j].z]));
                    // planos que incumple cada vértice (los de escenario::dist)
                    let f = vis.map(|v| {
                        let (g, x, y) = (-GUARDA * v[2], v[0] * F_X, v[1] * F_Y);
                        (-v[2] < crate::profundidad::recorte()) as u8 | ((x > g) as u8) << 1 | ((-x > g) as u8) << 2 | ((y > g) as u8) << 3
                            | ((-y > g) as u8) << 4
                    });
                    crate::profundidad::mira_triangulo(vis, F_X, F_Y);
                    if f[0] & f[1] & f[2] != 0 {
                        continue;
                    }
                    let planos = f[0] | f[1] | f[2];
                    if planos == 0 && alfa == 256 {
                        pend.sumar(vs.add(k), 3, st, trozos, &mut nt, refleja);
                        continue;
                    }
                    let tri: [P; 3] = core::array::from_fn(|j| P { vis: vis[j], v: con_alfa(t[j]) });
                    let n1 = recortar(tri, planos, salida, ns);
                    if n1 > ns {
                        pend.sumar(salida.as_ptr().add(ns), (n1 - ns) as u32, st, trozos, &mut nt, refleja);
                        ns = n1;
                    }
                }
            }
            pend.mandar(st, trozos, &mut nt, puesto.is_some_and(|e| e.0 == REFLEJA));
            // segunda pasada del agua que refleja: el brillo, aditivo, que se apaga con la distancia
            let e = self.entrada0 + self.cuadro;
            if nt > 0 && self.tex.usar(e, e) {
                sys::sceGuClutLoad(32, self.brillo(vista) as *const c_void);
                mezcla(true);
                sys::sceGuTexOffset(0.0, 0.0);
                sys::sceGuEnable(GuState::Fog);
                sys::sceGuFog(self.lejos * 0.3, self.lejos, 0);
                for &(vs, n) in trozos[..nt].iter() {
                    triangulos_sin_aviso(TIPO, n as usize, core::ptr::null(), vs as *const c_void);
                    contar(st, n / 3);
                }
                sys::sceGuDisable(GuState::Fog);
            }
            if ns > 0 {
                // el GE aún no ha llegado: no se le ha avisado (triangulos_sin_aviso)
                sys::sceKernelDcacheWritebackRange(salida.as_ptr() as *const c_void, (ns * core::mem::size_of::<V>()) as u32);
            }
            sys::sceGuTexOffset(0.0, 0.0);
            sys::sceGuDisable(GuState::Fragment2X);
            sys::sceGuDisable(GuState::AlphaTest);
            sys::sceGuDisable(GuState::Blend);
            sys::sceGuDisable(GuState::Texture2D);
            sys::sceGuDepthMask(0);
        }
    }
}

/// ALPHA 0x44 (normal) o 0x48 (aditiva: Cs × As + Cd).
unsafe fn mezcla(aditiva: bool) {
    unsafe {
        let (dst, fijo) = if aditiva { (sys::BlendFactor::Fix, 0xff_ffff) } else { (sys::BlendFactor::OneMinusSrcAlpha, 0) };
        sys::sceGuBlendFunc(sys::BlendOp::Add, sys::BlendFactor::SrcAlpha, dst, 0, fijo);
    }
}

/// Triángulos seguidos en memoria y con el mismo estado que aún no se mandaron: van en una sola llamada.
struct Pendiente {
    vs: *const V,
    n: u32,
}

impl Pendiente {
    unsafe fn sumar(&mut self, vs: *const V, n: u32, st: &mut Stats, trozos: &mut [(*const V, u32)], nt: &mut usize, refleja: bool) {
        unsafe {
            if self.n > 0 && self.vs.add(self.n as usize) == vs && self.n + n < 65535 {
                self.n += n;
            } else {
                self.mandar(st, trozos, nt, refleja);
                (self.vs, self.n) = (vs, n);
            }
        }
    }

    unsafe fn mandar(&mut self, st: &mut Stats, trozos: &mut [(*const V, u32)], nt: &mut usize, refleja: bool) {
        unsafe {
            if self.n == 0 {
                return;
            }
            triangulos_sin_aviso(TIPO, self.n as usize, core::ptr::null(), self.vs as *const c_void);
            contar(st, self.n / 3);
            if refleja && *nt < trozos.len() {
                trozos[*nt] = (self.vs, self.n);
                *nt += 1;
            }
            self.n = 0;
        }
    }
}
