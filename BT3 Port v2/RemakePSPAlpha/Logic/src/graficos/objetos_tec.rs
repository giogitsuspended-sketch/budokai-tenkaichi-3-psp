//! Los modelos y mallas de las técnicas con efecto de clase 5, 6 y 8 (efectos/clases.rs): el objeto en la mano o en el
//! disparo (EftObj_Create: un modelo como el de un personaje, con su sombra cel), los discos (EftDisc) y los anillos
//! (EftObjTech_DrawRings). También los objetos, bombas y discos de los ki blasts (efectos/kb_sueltos.rs). Los datos salen de Scripts/extraccion/export_psp_clases.py.
//!
//! Cada luchador tiene una arena para un modelo (modelo.rs ARENA_OBJETO): se lee al cargar el personaje y se cambia al
//! empezar una técnica de otra ranura con modelo. Las mallas (EftMesh_Draw, capa 1 = aditiva, sin caras ocultas, textura
//! repetida) van con los colores de vértice del juego, todos 127, 127, 127, 128 en estos archivos.

use core::ffi::c_void;

use psp::sys::{self, BlendFactor, BlendOp, GuPrimitive, GuState, ScePspFMatrix4, ScePspFVector4, TextureColorComponent,
    TextureEffect, TextureFilter, VertexType};
use psp::Align16;

use crate::anim::MAX_NODOS;
use crate::clases::{Dibujo, Que};
use crate::emisor::{cargar_ruta, Archivo};
use crate::modelo::{self, Cargado};
use crate::ptcl::{M3, V3};
use crate::tecnicas::DefRanura;

/// disco_eft.bin (44 464 B) y el p<pers>_m<n>.bin más grande (12 160 B).
const DISCO_LARGO: usize = 44 * 1024;
const MALLA_LARGO: usize = 12 * 1024;
static mut DISCO_BUF: Align16<[u8; DISCO_LARGO]> = Align16([0; DISCO_LARGO]);
static mut MALLA_BUF: Align16<[[u8; MALLA_LARGO]; 2]> = Align16([[0; MALLA_LARGO]; 2]);
/// p<pers>_k2t.bin (2 192 B).
static mut TROZO_BUF: Align16<[[u8; 2304]; 2]> = Align16([[0; 2304]; 2]);
const M0: ScePspFMatrix4 = ScePspFMatrix4 {
    x: ScePspFVector4 { x: 1.0, y: 0.0, z: 0.0, w: 0.0 },
    y: ScePspFVector4 { x: 0.0, y: 1.0, z: 0.0, w: 0.0 },
    z: ScePspFVector4 { x: 0.0, y: 0.0, z: 1.0, w: 0.0 },
    w: ScePspFVector4 { x: 0.0, y: 0.0, z: 0.0, w: 1.0 },
};
static mut HUESOS: Align16<[ScePspFMatrix4; MAX_NODOS]> = Align16([M0; MAX_NODOS]);

fn rd32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

/// Lo cargado de un luchador.
struct Lado {
    chara: u32,
    traje: u8,
    /// Ranuras 2..4 cuya técnica lleva modelo, y la 0x19A (un modelo por traje).
    con_modelo: [bool; 3],
    por_traje: [bool; 3],
    /// Ranura del modelo que está en la arena.
    cual: Option<u8>,
    modelo: Option<Cargado>,
    malla: Option<Archivo>,
    /// Ki blasts: el objeto lanzado (tipo 2), la bomba (3) y la textura de los trozos del objeto.
    kb: [Option<Cargado>; 2],
    trozo: Option<Archivo>,
}
const LADO0: Lado = Lado { chara: 0, traje: 0, con_modelo: [false; 3], por_traje: [false; 3], cual: None, modelo: None,
    malla: None, kb: [None, None], trozo: None };

pub struct Objetos {
    lados: [Lado; 2],
    discos: Option<Archivo>,
}

/// "assets/p<pers><sufijo>" terminada en 0.
fn ruta(chara: u32, sufijo: &[u8]) -> [u8; 32] {
    let mut r = [0u8; 32];
    modelo::ruta_txt(&mut r, chara, sufijo);
    r[7] = b'p'; // "assets/c" -> "assets/p"
    r
}

/// Los vértices de las mallas BT3E sin su color (24 -> 20 B), que es el mismo en todos: el dibujo lo pone una vez.
fn compactar(b: &mut [u8]) {
    if b.len() < 16 || &b[..4] != b"BT3E" {
        return;
    }
    for l in 0..rd32(b, 8) as usize {
        let (nv, o) = (rd32(b, 20 + l * 16) as usize, rd32(b, 24 + l * 16) as usize);
        for v in 0..nv {
            if o + v * 24 + 24 > b.len() {
                return;
            }
            b.copy_within(o + v * 24..o + v * 24 + 8, o + v * 20);
            b.copy_within(o + v * 24 + 12..o + v * 24 + 24, o + v * 20 + 8);
        }
    }
}

/// Lee un BT3C de mallas: las entradas BT3E, compactadas.
unsafe fn cargar_mallas(r: &[u8], buf: &'static mut [u8]) -> Option<Archivo> {
    unsafe {
        let (p, n) = (buf.as_mut_ptr(), buf.len());
        let a = cargar_ruta(r, buf)?;
        for i in 1..a.entradas() {
            if let Some((e, 0)) = a.entrada(i) {
                let o = e.as_ptr() as usize - p as usize;
                compactar(core::slice::from_raw_parts_mut(p.add(o), e.len().min(n - o)));
            }
        }
        sys::sceKernelDcacheWritebackAll();
        Some(a)
    }
}

/// Matriz del GE de una matriz de vector fila del juego: `malla`, los vértices están en unidades del juego; si no, el
/// modelo ya sale en las del port ((x, −y, −z) × 0.1).
fn matriz(m: &M3, pos: V3, malla: bool) -> ScePspFMatrix4 {
    let (k, s) = if malla { (0.1, 1.0) } else { (1.0, -1.0) };
    let f = |r: V3, k: f32| ScePspFVector4 { x: r[0] * k, y: -r[1] * k, z: -r[2] * k, w: 0.0 };
    ScePspFMatrix4 { x: f(m[0], k), y: f(m[1], k * s), z: f(m[2], k * s),
        w: ScePspFVector4 { x: pos[0] * 0.1, y: -pos[1] * 0.1, z: -pos[2] * 0.1, w: 1.0 } }
}

impl Objetos {
    pub const fn nuevo() -> Objetos {
        Objetos { lados: [LADO0; 2], discos: None }
    }

    /// Al cargar las técnicas del personaje `chara` del lado `lado`: mira qué ranuras llevan modelo o malla y lee las
    /// mallas y el modelo de la primera. `defs`: las de las ranuras 2..4. Quien llama espera antes al GE.
    /// `tipos_kb`: los tipos de sus ki blasts (bit = tipo); devuelve los que tienen con qué dibujarse aquí.
    #[inline(never)]
    pub unsafe fn cargar(&mut self, lado: usize, chara: u32, defs: &[DefRanura; 3], tipos_kb: u8) -> u8 {
        unsafe {
            let l = &mut self.lados[lado];
            *l = LADO0;
            l.chara = chara;
            let mut discos = tipos_kb & 0x30 != 0;
            for (i, d) in defs.iter().enumerate() {
                l.con_modelo[i] = d.clase == 6 || matches!(d.clase, 2 | 8) && d.flags & 0x20000 != 0;
                l.por_traje[i] = d.id == 0x19A;
                discos |= d.clase == 5;
                if d.clase == 8 && d.flags & 0x40000 != 0 || d.clase == 5 && matches!(d.id, 0x158 | 0x202) {
                    let r = ruta(chara, &[b'_', b'm', b'2' + i as u8, b'.', b'b', b'i', b'n']);
                    l.malla = cargar_mallas(&r, &mut (*(&raw mut MALLA_BUF)).0[lado]);
                }
            }
            if discos && self.discos.is_none() {
                self.discos = cargar_mallas(b"assets/disco_eft.bin\0", &mut (*(&raw mut DISCO_BUF)).0);
            }
            if let Some(i) = self.lados[lado].con_modelo.iter().position(|x| *x) {
                self.leer_modelo(lado, i as u8 + 2);
            }
            let l = &mut self.lados[lado];
            let mut hay = if self.discos.is_some() { tipos_kb & 0x30 } else { 0 };
            for (k, m) in l.kb.iter_mut().enumerate().filter(|(k, _)| tipos_kb >> (k + 2) & 1 != 0) {
                *m = modelo::cargar_kb(lado, k, &ruta(chara, &[b'_', b'k', b'2' + k as u8, b'.', b'b', b'i', b'n']));
                if m.is_some() {
                    hay |= 4 << k;
                }
            }
            if hay & 4 != 0 {
                l.trozo = cargar_ruta(&ruta(chara, b"_k2t.bin"), &mut (*(&raw mut TROZO_BUF)).0[lado]);
            }
            if tipos_kb & 0x3C != 0 {
                let mut b = [0u8; 24];
                crate::registro::linea(&[b"  ki blasts con modelo: ", crate::registro::num(hay as i64, &mut b)]);
            }
            hay
        }
    }

    /// ¿La técnica de la ranura `ranura` lleva un modelo que no es el de la arena (o es de otro traje)?
    pub fn falta(&self, lado: usize, ranura: u8, traje: u8) -> bool {
        let l = &self.lados[lado];
        let i = ranura.wrapping_sub(2) as usize;
        i < 3 && l.con_modelo[i] && (l.cual != Some(ranura) || l.por_traje[i] && l.traje != traje % 4)
    }

    /// Lee el modelo de la ranura con el traje `traje`. Quien llama espera antes al GE.
    pub unsafe fn poner(&mut self, lado: usize, ranura: u8, traje: u8) {
        self.lados[lado].traje = traje % 4;
        unsafe { self.leer_modelo(lado, ranura) }
    }

    unsafe fn leer_modelo(&mut self, lado: usize, ranura: u8) {
        let l = &mut self.lados[lado];
        l.cual = Some(ranura);
        let n = b'0' + ranura;
        // BtlCharApi_GetCostume + 1: el disco trae los trajes 0 y 1
        let r = if l.por_traje[(ranura - 2) as usize] {
            ruta(l.chara, &[b'_', b'r', n, b't', b'0' + l.traje.min(1), b'.', b'b', b'i', b'n'])
        } else {
            ruta(l.chara, &[b'_', b'r', n, b'.', b'b', b'i', b'n'])
        };
        l.modelo = unsafe { modelo::cargar_objeto(lado, &r) };
        crate::registro::linea(&[b"  objeto de tecnica: ", if l.modelo.is_some() { b"ok" } else { b"no" }]);
    }

    /// El modelo de `d`, como el partner de una técnica (antes del contorno de los peleadores).
    pub unsafe fn dibujar_modelo(&self, lado: usize, d: &Dibujo, st: &mut crate::Stats) {
        let l = &self.lados[lado];
        let kb = d.ranura.wrapping_sub(crate::kb_sueltos::RANURA + 2) as usize;
        let c = if kb < 2 { l.kb[kb].as_ref() } else { l.modelo.as_ref().filter(|_| l.cual == Some(d.ranura)) };
        let Some(c) = c.filter(|_| d.que == Que::Modelo) else { return };
        unsafe {
            let h = &mut (*(&raw mut HUESOS)).0;
            crate::anim::huesos_modelo(&c.nodos[..c.nnodos], &[], 0.0, c.escala(), None, h);
            sys::sceGumMatrixMode(sys::MatrixMode::Model);
            sys::sceGumPushMatrix();
            sys::sceGumLoadMatrix(&matriz(&d.m, d.pos, false));
            c.dibujar_partner(h, lado, crate::partes::INICIAL, st);
            sys::sceGumPopMatrix();
        }
    }

    /// La textura de los trozos del objeto roto de `lado`.
    pub fn trozo(&self, lado: usize) -> Option<crate::texpack::Paquete> {
        self.lados[lado].trozo.as_ref()?.hoja(1)
    }

    /// La malla de `d` (con los efectos).
    pub unsafe fn dibujar_malla(&self, lado: usize, d: &Dibujo, st: &mut crate::Stats) {
        let propia = self.lados[lado].malla.as_ref();
        let comun = self.discos.as_ref();
        // (archivo de la malla, entrada, archivo de las texturas, entrada, paleta de otra textura)
        let (a, e, t, te, pal) = match d.que {
            Que::Modelo => return,
            Que::DiscoA(p) => (comun, 1, comun, 2, Some(p as usize)),
            Que::DiscoB { propia: true } => (comun, 3, propia, 2, None),
            Que::DiscoB { .. } => (comun, 3, comun, 4, None),
            Que::Anillo => (propia, 1, propia, 2, None),
        };
        let (Some((b, 0)), Some(tex)) = (a.and_then(|a| a.entrada(e)), t.and_then(|t| t.hoja(te))) else { return };
        if b.len() < 16 || &b[..4] != b"BT3E" {
            return;
        }
        unsafe {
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
            sys::sceGuTexWrap(sys::GuTexWrapMode::Repeat, sys::GuTexWrapMode::Repeat);
            sys::sceGuTexScale(1.0, 1.0);
            sys::sceGuTexOffset(0.0, 0.0);
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::Fix, 0, 0xffff_ffff);
            sys::sceGumMatrixMode(sys::MatrixMode::Model);
            sys::sceGumPushMatrix();
            sys::sceGumLoadMatrix(&matriz(&d.m, d.pos, true));
            let (a1, a2) = crate::ptcl::alfa_aditiva(d.alfa);
            for l in 0..rd32(b, 8) as usize {
                let (tx, nv, vo) = (rd32(b, 16 + l * 16) as usize, rd32(b, 20 + l * 16) as usize, rd32(b, 24 + l * 16) as usize);
                if nv == 0 || vo + nv * 20 > b.len() || !tex.usar(tx, pal.unwrap_or(tx)) {
                    continue;
                }
                for a in [a1, a2].into_iter().filter(|a| *a != 0) {
                    sys::sceGuColor(0x7f_7f7f | a << 24);
                    sys::sceGumDrawArray(GuPrimitive::Triangles,
                        VertexType::TEXTURE_32BITF | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_3D, nv as i32,
                        core::ptr::null_mut(), b.as_ptr().add(vo) as *const c_void);
                    st.llamadas += 1;
                    st.triangulos += nv as u32 / 3;
                }
            }
            sys::sceGumPopMatrix();
            sys::sceGuColor(0xffff_ffff);
            sys::sceGuDepthMask(0);
            sys::sceGuDisable(GuState::Fragment2X);
            sys::sceGuDisable(GuState::AlphaTest);
            sys::sceGuDisable(GuState::Texture2D);
            sys::sceGuDisable(GuState::Blend);
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
        }
    }
}
