//! Biblioteca de conjuntos de emisores del juego (EftEmit_*, src/battle/eft_h.c y eft_i.c): lectura de un paquete de
//! efectos (EftEmit_LoadSet), estado de una instancia (EftEmit_InitState, huecos de nodos), qué pide cada emisor en
//! un paso (EftEmit_GetFlags) y su creación por tipo de parte (EftEmit_Spawn). La usan el aura de carga
//! (graficos/carga.rs) y las habilidades (efectos/tecnicas.rs, kiblast.rs, impacto.rs).
//!
//! Los paquetes vienen de los BT3C del exportador (Scripts/extraccion/export_psp_carga.py, export_psp_efectos.py): sus
//! entradas tienen la numeración del paquete del juego. Coordenadas del juego (y hacia abajo), pasos de 1/30 s.
//!
//! Las reservas de partes (`Partes`) son una para todos, como las del juego (compartidas por los dos luchadores).
//! Cada parte guarda la hoja de su textura como `(id del conjunto << 16) | entrada`, para que el dibujo sepa de qué
//! archivo es.

use core::ffi::c_void;
use core::sync::atomic::{AtomicU8, Ordering};
use psp::sys;

use crate::cinta;
use crate::sprite;
use crate::animado;
use crate::cadena;
use crate::quads;
use crate::anillos;
use crate::enlace;
use crate::rafaga;
use crate::rayos;
use crate::ptcl::{self, Arg, Blk, Modulo, V3};
use crate::texpack;

pub const MAX_EMIT: usize = 40; // EFT_EMIT_MAX
pub const TIPOS: usize = 19; // EFT_EMIT_TYPES

// EFT_CMD_* (eft_h.h)
pub const C_START: u32 = 0x001;
pub const C_STOP: u32 = 0x002;
pub const C_FADE: u32 = 0x004;
pub const C_KILL: u32 = 0x008;
pub const C_MOVE: u32 = 0x010;
pub const C_WARP: u32 = 0x020;
pub const C_SCALE: u32 = 0x040;
pub const C_DIR: u32 = 0x080;
pub const C_RESTART: u32 = 0x100;
pub const C_200: u32 = 0x200;
// EftEmitState.flags[n]
const S_ONESHOT: u8 = 0x01;
const S_STARTED: u8 = 0x02;
const S_STOPPED: u8 = 0x04;
const S_ALTNODE: u8 = 0x20;

/// gEftEmitNodeSlot (0x2C37E8 de SLUS_216.78): hueco de nodos de cada valor de EftEmitDef.node.
const NODO_HUECO: [i32; 8] = [0, 1, 3, 4, 5, -1, -1, 0];

/// Un archivo BT3C: entradas del paquete del juego por índice (tipo 0 crudo, 1 BT3T, 2 BT3C anidado).
#[derive(Clone, Copy)]
pub struct Archivo {
    buf: &'static [u8],
    n: usize,
    /// Las hojas de texturas, si van aparte (`separar`).
    hojas: Option<Hojas>,
}

/// El sitio donde pasan de uno en uno las hojas de los especiales de un lado (efectos/arena.rs), y de qué ranura son estas.
#[derive(Clone, Copy)]
struct Hojas {
    buf: &'static [u8],
    lado: u8,
    ranura: u8,
}

/// La ranura cuyas hojas están en el sitio de cada lado (`NADIE`: ninguna, o a medio leer).
static RESIDENTE: [AtomicU8; 2] = [const { AtomicU8::new(NADIE) }; 2];
pub const NADIE: u8 = u8::MAX;

pub fn residente(lado: usize) -> u8 {
    RESIDENTE[lado & 1].load(Ordering::Acquire)
}
pub fn poner_residente(lado: usize, ranura: u8) {
    texpack::olvidar();
    RESIDENTE[lado & 1].store(ranura, Ordering::Release)
}

fn rd32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

impl Archivo {
    /// Valida la cabecera y la tabla de un BT3C ya en memoria (y con sus hojas ya reordenadas).
    pub fn de(buf: &'static [u8]) -> Option<Archivo> {
        if buf.len() < 16 || &buf[0..4] != b"BT3C" {
            return None;
        }
        let n = rd32(buf, 8) as usize;
        if 16 + n * 16 > buf.len() {
            return None;
        }
        texpack::olvidar();
        Some(Archivo { buf, n, hojas: None })
    }
    /// Lo que ocupan aparte sus tablas (todo menos las hojas).
    fn tablas(&self) -> usize {
        16 + self.n * 16 + (1..self.n).filter_map(|i| self.entrada(i)).filter(|e| e.1 != 1).map(|e| e.0.len().next_multiple_of(16)).sum::<usize>()
    }
    /// El mismo archivo con las tablas copiadas a `a`, donde se quedan; las hojas siguen donde están, un sitio que comparten varios, y solo
    /// salen mientras la ranura sea la `residente` del lado. None si no caben.
    pub fn separar(self, a: &'static mut [u8], lado: usize, ranura: u8) -> Option<Archivo> {
        texpack::olvidar();
        let largo = self.tablas();
        let a = a.get_mut(..largo)?;
        let mut o = 16 + self.n * 16;
        a[..o].copy_from_slice(&self.buf[..o]);
        for i in 1..self.n {
            let Some((b, tipo)) = self.entrada(i) else { continue };
            if tipo != 1 {
                a[o..o + b.len()].copy_from_slice(b);
                a[16 + i * 16..20 + i * 16].copy_from_slice(&(o as u32).to_le_bytes());
                o += b.len().next_multiple_of(16);
            }
        }
        Some(Archivo { buf: a, n: self.n, hojas: Some(Hojas { buf: self.buf, lado: lado as u8, ranura }) })
    }
    /// Dónde se lee el archivo entero para traer sus hojas, y cuánto mide.
    pub fn sitio_de_las_hojas(&self) -> Option<(*mut u8, usize)> {
        self.hojas.map(|h| (h.buf.as_ptr() as *mut u8, h.buf.len()))
    }
    pub fn entradas(&self) -> usize {
        self.n
    }
    /// Bytes del archivo (efectos/arena.rs).
    pub fn largo(&self) -> usize {
        self.buf.len()
    }
    /// Entrada i: (bytes, tipo 0 crudo / 1 BT3T / 2 BT3C).
    pub fn entrada(&self, i: usize) -> Option<(&'static [u8], u32)> {
        if i == 0 || i >= self.n {
            return None;
        }
        let o = 16 + i * 16;
        let (off, len, tipo) = (rd32(self.buf, o) as usize, rd32(self.buf, o + 4) as usize, rd32(self.buf, o + 8));
        let buf = match self.hojas {
            Some(h) if tipo == 1 => {
                if residente(h.lado as usize) != h.ranura {
                    return None;
                }
                h.buf
            }
            _ => self.buf,
        };
        if off + len > buf.len() {
            return None;
        }
        Some((&buf[off..off + len], tipo))
    }
    pub fn hoja(&self, i: usize) -> Option<texpack::Paquete> {
        match self.entrada(i) {
            Some((b, 1)) => texpack::conocido(b),
            _ => None,
        }
    }
    /// El BT3C anidado de la entrada i (tipo 2).
    pub fn anidado(&self, i: usize) -> Option<Archivo> {
        match self.entrada(i) {
            Some((b, 2)) => Archivo::de(b),
            _ => None,
        }
    }
}

/// Lo que hace `cargar_ruta` con lo leído, para el hilo que trae las hojas de un especial.
pub fn preparar_hojas(buf: &mut [u8]) {
    swizzlear_hojas(buf);
}

/// Reordena para el GE las hojas BT3T de un BT3C (y de los anidados).
fn swizzlear_hojas(buf: &mut [u8]) {
    if buf.len() < 16 || &buf[0..4] != b"BT3C" {
        return;
    }
    let len = buf.len();
    let n = rd32(buf, 8) as usize;
    if 16 + n * 16 > len {
        return;
    }
    for i in 1..n {
        let o = 16 + i * 16;
        let (off, l, tipo) = (rd32(buf, o) as usize, rd32(buf, o + 4) as usize, rd32(buf, o + 8));
        if off + l > len {
            continue;
        }
        if tipo == 1 && texpack::desde_memoria(&buf[off..off + l]).is_some() {
            texpack::swizzlear(&mut buf[off..off + l]);
        } else if tipo == 2 {
            swizzlear_hojas(&mut buf[off..off + l]);
        }
    }
}

/// Lee el BT3C de la ruta `r` (terminada en 0) en `buf` y reordena sus hojas de texturas para el GE. None (y una línea en
/// registro.txt) si el archivo no cabe entero.
pub unsafe fn cargar_ruta(r: &[u8], buf: &'static mut [u8]) -> Option<Archivo> {
    unsafe { cargar_ruta_con(r, buf, |_| {}) }
}

/// Como `cargar_ruta`, con `retocar` sobre los bytes leídos antes de reordenar las hojas (imágenes aún lineales).
pub unsafe fn cargar_ruta_con(r: &[u8], buf: &'static mut [u8], retocar: fn(&mut [u8])) -> Option<Archivo> {
    unsafe {
        let fd = crate::lector::abrir(r.as_ptr(), sys::IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return None;
        }
        texpack::olvidar();
        let leidos = crate::lector::leer(fd, buf.as_mut_ptr() as *mut c_void, buf.len() as u32);
        // con el búfer lleno, ¿queda archivo por leer? (solo entonces cuesta otra lectura)
        let mut resto = [0u8; 16];
        let cabe = leidos != buf.len() as i32
            || crate::lector::leer(fd, resto.as_mut_ptr() as *mut c_void, resto.len() as u32) <= 0;
        crate::lector::cerrar(fd);
        if !cabe {
            let (fin, mut b) = (r.iter().position(|&c| c == 0).unwrap_or(r.len()), [0u8; 24]);
            crate::registro::linea(&[b"  NO CABE: ", &r[..fin], b" en ", crate::registro::num(buf.len() as i64, &mut b),
                b" bytes"]);
            return None;
        }
        if leidos < 16 {
            return None;
        }
        let len = leidos as usize;
        if &buf[0..4] != b"BT3C" {
            return None;
        }
        retocar(&mut buf[..len]);
        // hojas de texturas (entradas BT3T) reordenadas para el GE antes de escribir la caché a memoria
        swizzlear_hojas(&mut buf[..len]);
        sys::sceKernelDcacheWritebackAll();
        let b: &'static [u8] = &buf[..len];
        Archivo::de(b)
    }
}

/// Un grupo del conjunto (EftSetGroup): su tipo, emisores y entradas. Los emisores son como mucho MAX_EMIT y las
/// entradas del archivo mayor (el común 3), 638.
#[derive(Clone, Copy, Default)]
pub struct Grupo {
    pub existe: bool,
    pub first_part: u8,
    pub n_parts: u8,
    /// Entrada del primer recurso (hoja de texturas) y de las definiciones (a, b) del primer emisor.
    pub first_res: u16,
    pub first_pair: u16,
    pub dos: bool,
}

/// Conjunto de emisores leído (EftEmit_LoadSet).
#[derive(Clone, Copy)]
pub struct Conjunto {
    pub arch: Archivo,
    /// Identificador del conjunto para el dibujo (las partes guardan su hoja como `(id << 16) | entrada`).
    pub id: u8,
    head: Blk,
    pub mask: u32,
    pub grupos: [Grupo; TIPOS],
    pub n_parts: usize,
}

impl Conjunto {
    /// EftEmit_LoadSet con la cabecera en la entrada `cab` (1 en la carga y los ki blasts, 4 en las técnicas).
    pub fn leer(arch: Archivo, cab: usize, id: u8) -> Option<Conjunto> {
        let (h, _) = arch.entrada(cab)?;
        if h.len() < 0x40 {
            return None;
        }
        let head = Blk(h);
        let ng = head.b(4) as usize;
        let mut grupos = [Grupo::default(); TIPOS];
        let (mut n_part, mut nxt) = (0usize, cab + 1);
        for g in 0..ng {
            let o = 0x40 + g * 0x20;
            if o + 3 > h.len() {
                return None;
            }
            let (kind, np, nr) = (head.b(o) as usize, head.b(o + 1) as usize, head.b(o + 2) as usize);
            if kind >= TIPOS {
                return None;
            }
            let dos = !(kind == 2 || kind == 0xE);
            if n_part + np > MAX_EMIT || nxt + nr > u16::MAX as usize {
                return None;
            }
            grupos[kind] = Grupo { existe: true, first_part: n_part as u8, n_parts: np as u8, first_res: nxt as u16,
                first_pair: (nxt + nr) as u16, dos };
            n_part += np;
            if kind != 0 {
                nxt += nr + np * if dos { 2 } else { 1 };
            }
        }
        if n_part > MAX_EMIT || 0x40 + ng * 0x20 + n_part * 0x40 > h.len() {
            return None;
        }
        Some(Conjunto { mask: head.u32(0), head, arch, id, grupos, n_parts: n_part })
    }

    pub fn emisores(&self) -> usize {
        self.n_parts
    }
    pub fn emisores_de(&self, tipo: usize) -> usize {
        if self.grupos[tipo].existe { self.grupos[tipo].n_parts as usize } else { 0 }
    }
    /// EftSetDef del emisor n (0x40 bytes).
    pub fn part(&self, n: usize) -> Blk {
        let ng = self.head.b(4) as usize;
        let o = 0x40 + ng * 0x20 + n * 0x40;
        Blk(&self.head.0[o..o + 0x40])
    }
    /// La cabecera del conjunto (EftSetHead).
    pub fn cabecera(&self) -> Blk {
        self.head
    }
    /// Frames de vida tras pedir el final (cabecera +0x20, EftEmit_GetEndFrames).
    pub fn end_frames(&self) -> f32 {
        self.head.b(0x20) as f32
    }
    pub fn hoja(&self, i: usize) -> Option<texpack::Paquete> {
        self.arch.hoja(i)
    }
    /// Hoja de una parte: `(id << 16) | entrada` (ver el comentario del módulo).
    pub fn ref_hoja(&self, entrada: usize) -> usize {
        ((self.id as usize) << 16) | entrada
    }
}

// EftSetDef / EftEmitDef (mismo bloque con los nombres de eft_h.h y eft_i.h)
#[allow(dead_code)]
pub mod p {
    pub const FLAGS: usize = 0x00;
    pub const RES: usize = 0x01;
    pub const TEX: usize = 0x02; // unk2: textura de la hoja
    pub const MODE: usize = 0x04; // unk4: modo de dibujo de la parte animada (tipo 14)
    pub const START_DELAY: usize = 0x05;
    pub const STOP_DELAY: usize = 0x06;
    pub const LINGER: usize = 0x07;
    pub const PHASE: usize = 0x08; // kind
    pub const END_PHASE: usize = 0x09; // unk9
    pub const NODE: usize = 0x0A; // unkA
    pub const DIR_MODE: usize = 0x0B;
    pub const SPREAD: usize = 0x0C;
    pub const OFFSET: usize = 0x10;
    pub const END_OFFSET: usize = 0x14; // unk14: desplazamiento del segundo punto (tipo 17)
    pub const MAX_NODES: usize = 0x03; // unk3: tope de nodos de la cinta (con FLAGS2 & 2)
    pub const RATE: usize = 0x18;
    pub const SCALE0: usize = 0x1C;
    pub const SCALE1: usize = 0x20;
    pub const SCALE2: usize = 0x24;
    pub const SCALE_TIME: usize = 0x28;
    pub const SCALE_SPLIT: usize = 0x2C;
    pub const SCALE_STEP: usize = 0x30;
    pub const FLAGS2: usize = 0x34;
    pub const ALT_NODE: usize = 0x36;
    pub const SCALE_MODE: usize = 0x37;
}

/// Las reservas de partes de todos los tipos (una para todos los conjuntos, como el juego).
pub struct Partes {
    pub ptcl: Modulo,
    pub cinta: cinta::Modulo,
    pub sprite: sprite::Modulo,
    pub animado: animado::Modulo,
    pub rayos: rayos::Modulo,
    pub cadena: cadena::Modulo,
    pub quads: quads::Modulo,
    pub anillos: anillos::Modulo,
    pub enlace: enlace::Modulo,
    pub rafaga: rafaga::Modulo,
    /// El azar de los disparos que golpean (volea.rs, clases.rs), aparte del de las partículas: así dibujar menos no cambia a dónde van.
    pub azar_tiro: crate::ptcl::Azar,
}

impl Partes {
    pub const fn nuevo() -> Partes {
        Partes { ptcl: Modulo::nuevo(), cinta: cinta::Modulo::nuevo(), sprite: sprite::Modulo::nuevo(),
            animado: animado::Modulo::nuevo(),
            rayos: rayos::Modulo::nuevo(), cadena: cadena::Modulo::nuevo(), quads: quads::Modulo::nuevo(),
            anillos: anillos::Modulo::nuevo(), enlace: enlace::Modulo::nuevo(),
            rafaga: rafaga::Modulo::nuevo(), azar_tiro: crate::ptcl::Azar(0x2468_ACE1) }
    }
    /// Al empezar la pelea, con la semilla que comparten las repeticiones y las dos consolas.
    pub fn sembrar(&mut self, s: u32) {
        self.ptcl.azar.0 = s.wrapping_mul(0xC2B2_AE35);
        self.azar_tiro.0 = s.wrapping_mul(0x1656_67B1) ^ 0x2468_ACE1;
    }
    pub fn vaciar(&mut self) {
        self.ptcl.vaciar();
        self.cinta.vaciar();
        self.sprite.vaciar();
        self.animado.vaciar();
        self.rayos.vaciar();
        self.cadena.vaciar();
        self.quads.vaciar();
        self.anillos.vaciar();
        self.enlace.vaciar();
        self.rafaga.vaciar();
    }
    /// Vacía las partes salvo las del conjunto `conj` (`hoja >> 16`).
    pub fn vaciar_salvo(&mut self, conj: u8) {
        let c = conj as usize;
        self.ptcl.vaciar_salvo(c);
        self.cinta.vaciar_salvo(c);
        self.sprite.vaciar_salvo(c);
        self.animado.vaciar_salvo(c);
        self.rayos.vaciar_salvo(c);
        self.cadena.vaciar_salvo(c);
        self.quads.vaciar_salvo(c);
        self.anillos.vaciar_salvo(c);
        self.enlace.vaciar_salvo(c);
        self.rafaga.vaciar_salvo(c);
    }
    /// Un paso de 1/30 s de todas las partes.
    pub fn paso(&mut self) {
        self.ptcl.paso();
        self.cinta.paso();
        self.sprite.paso();
        self.animado.paso();
        self.rayos.paso();
        self.cadena.paso();
        self.quads.paso(&mut self.ptcl.azar);
        self.anillos.paso(&mut self.ptcl.azar);
        self.enlace.paso(&mut self.ptcl.azar);
        self.rafaga.paso(&mut self.ptcl.azar);
    }
}

/// «Nodo» de `Ctx::nodo_rival` con el movimiento del rival por cuadro de 30 Hz, en unidades del juego.
pub const MOV_RIVAL: i32 = -0x11;

/// Con `nodo | EJE`, `Ctx::nodo` da el punto que queda a 1 del nodo en contra de su eje z (hacia dónde apunta lo que lleva).
pub const EJE: i32 = 0x100;

/// Lo que una instancia necesita del luchador en un paso.
#[derive(Clone, Copy)]
pub struct Ctx<'a> {
    /// Posición de un nodo del luchador (coordenadas del juego).
    pub nodo: &'a dyn Fn(i32) -> Option<V3>,
    /// Posición de un nodo del rival; con `MOV_RIVAL`, lo que se mueve por cuadro (BtlCharApi_GetFrameMove).
    pub nodo_rival: &'a dyn Fn(i32) -> Option<V3>,
    /// Escala del efecto (el argumento `scale` de EftEmit_Spawn).
    pub escala: f32,
    /// BtlScene_GetCharScale (altura / 19.35) del luchador y de su rival, para los emisores que la piden (scaleMode 1 y 2).
    pub cuerpo: [f32; 2],
    /// Flag 0x80 del parámetro del rival (BtlCharApi_ObjGetParamFlags0): no tiene ki que robarle.
    pub rival_sin_ki: bool,
    /// Dirección de los emisores (EftSet.dir).
    pub dir: V3,
    /// Punto del emisor cuando su hueco de nodos no existe.
    pub pos: V3,
}

/// Asa de una parte (el índice de su reserva: la mayor tiene 60) o ninguna, en 2 bytes.
#[derive(Clone, Copy)]
struct Asa(u16);
impl Asa {
    const NADA: Asa = Asa(u16::MAX);
    fn de(h: usize) -> Asa {
        Asa(h as u16)
    }
    fn get(self) -> Option<usize> {
        if self.0 == u16::MAX { None } else { Some(self.0 as usize) }
    }
    fn is_none(self) -> bool {
        self.0 == u16::MAX
    }
}

/// Nodo ligado a un hueco (−1 también es un valor: un nodo que no existe) o ninguno, en 2 bytes.
#[derive(Clone, Copy)]
struct NodoLigado(i16);
impl NodoLigado {
    const NADA: NodoLigado = NodoLigado(i16::MIN);
    fn de(n: i32) -> NodoLigado {
        NodoLigado(n as i16)
    }
    fn get(self) -> Option<i32> {
        if self.0 == i16::MIN { None } else { Some(self.0 as i32) }
    }
}

/// Estado de una instancia de un conjunto (EftSetState / EftEmitState) y sus huecos de nodos (EftEmitNodes).
#[derive(Clone, Copy)]
pub struct Instancia {
    flag: [u8; MAX_EMIT],
    scale: [f32; MAX_EMIT],
    time: [f32; MAX_EMIT],
    handle: [Asa; MAX_EMIT],
    nodo: [NodoLigado; 6],
    nodo_pos: [V3; 6],
    /// Segunda mitad de los huecos (EftEmitNodes.n[hueco][1] con su bit y EftEmitState.handle[1]): los eventos con dos
    /// nodos (las dos manos, EftShot_GetAttrPair) crean cada emisor dos veces, una por nodo.
    nodo2: [NodoLigado; 6],
    nodo2_pos: [V3; 6],
    handle2: [Asa; MAX_EMIT],
    /// EftEmitNodes.c[] (la definición pide FLAGS & 8): nodo de cada hueco, su posición y los ligados (flagsC).
    nodo_c: [NodoLigado; 6],
    nodo_c_pos: [V3; 6],
    ligado_c: u8,
    /// Peticiones del paso (bit 0 START, 1.. las fases siguientes; EftEmit_GetFlagsFromMask).
    pub mask: u32,
}

/// Siguiente escala de un emisor y su tiempo (parte final de EftEmit_Spawn): rampa de tres claves si tiene tiempo
/// de escala, si no un paso con tope.
pub fn escala_paso(def: &Blk, escala: f32, tiempo: f32) -> (f32, f32) {
    let (s0, s1, s2) = (def.f(p::SCALE0), def.f(p::SCALE1), def.f(p::SCALE2));
    let dur = def.f(p::SCALE_TIME);
    if dur > 0.0 {
        let total = dur * 30.0;
        let first = total * def.f(p::SCALE_SPLIT);
        let t = tiempo + 1.0;
        // t < first implica first > 0; first <= t < total implica total - first > 0: sin divisiones por cero
        let s = if t < first {
            (s0 + (s1 - s0) * (t / first)).max(0.0)
        } else if t < total {
            (s1 + (s2 - s1) * ((t - first) / (total - first))).max(0.0)
        } else {
            s2
        };
        (s, t)
    } else {
        let step = def.f(p::SCALE_STEP);
        let mut s = escala + step;
        if s2 != 0.0 {
            if step > 0.0 {
                if s2 < s {
                    s = s2;
                }
            } else if step < 0.0 {
                if s < s2 {
                    s = s2;
                }
                if s < 0.0 {
                    s = 0.0;
                }
            }
        }
        (s, tiempo)
    }
}

impl Instancia {
    pub const fn nuevo() -> Instancia {
        Instancia { flag: [0; MAX_EMIT], scale: [0.0; MAX_EMIT], time: [0.0; MAX_EMIT], handle: [Asa::NADA; MAX_EMIT],
            nodo: [NodoLigado::NADA; 6], nodo_pos: [[0.0; 3]; 6], nodo2: [NodoLigado::NADA; 6],
            nodo2_pos: [[0.0; 3]; 6], handle2: [Asa::NADA; MAX_EMIT], nodo_c: [NodoLigado::NADA; 6],
            nodo_c_pos: [[0.0; 3]; 6], ligado_c: 0, mask: 0 }
    }

    /// EftEmit_InitState (sin huecos de nodos ni peticiones).
    pub fn iniciar(&mut self, c: &Conjunto) {
        for i in 0..MAX_EMIT {
            self.flag[i] = 0;
            self.scale[i] = if i < c.n_parts { c.part(i).f(p::SCALE0) } else { 0.0 };
            self.time[i] = 0.0;
            self.handle[i] = Asa::NADA;
            self.handle2[i] = Asa::NADA;
        }
        self.mask = 0;
        self.nodo = [NodoLigado::NADA; 6];
        self.nodo2 = [NodoLigado::NADA; 6];
        self.nodo_c = [NodoLigado::NADA; 6];
        self.ligado_c = 0;
    }

    /// EftEmit_SetNode: liga el hueco a un nodo del luchador.
    pub fn fijar_nodo(&mut self, hueco: usize, nodo: i32) {
        if hueco < 6 {
            self.nodo[hueco] = NodoLigado::de(nodo);
        }
    }

    /// El segundo nodo de un hueco ligado por un evento con dos (EftEmit_UpdateNodes, eft_i.c:1195); < 0 sin segundo.
    pub fn fijar_nodo2(&mut self, hueco: usize, nodo: i32) {
        if hueco < 6 {
            self.nodo2[hueco] = if nodo >= 0 { NodoLigado::de(nodo) } else { NodoLigado::NADA };
        }
    }

    /// EftEmit_SetNode con nodo -1 / EftEmit_SetNodePos: el hueco queda en un punto fijo (sin nodo del luchador).
    pub fn poner_hueco(&mut self, hueco: usize, pos: V3) {
        if hueco < 6 {
            self.nodo[hueco] = NodoLigado::NADA;
            self.nodo_pos[hueco] = pos;
        }
    }

    /// EftEmit_UpdateAlive (eft_i.c): borra las asas de las partes muertas y dice si queda alguna viva de un emisor
    /// cuya fase (kind) no es 2. El tipo 12, que ningún paquete usa, no se porta.
    pub fn vivas(&mut self, c: &Conjunto, partes: &Partes) -> bool {
        let mut viva = false;
        for tipo in 0..TIPOS {
            if c.mask & (1 << tipo) == 0 || !c.grupos[tipo].existe {
                continue;
            }
            for i in 0..c.grupos[tipo].n_parts as usize {
                let n = c.grupos[tipo].first_part as usize + i;
                for mitad in 0..2 {
                    let h = if mitad == 0 { self.handle[n] } else { self.handle2[n] };
                    let Some(h) = h.get() else { continue };
                    let v = match tipo {
                        0 => partes.rafaga.vivo(h),
                        2 => partes.rayos.vivo(h),
                        5 => partes.ptcl.vivo(h),
                        9 => partes.quads.vivo(h),
                        10 => partes.anillos.vivo(h),
                        15 => partes.enlace.vivo(h),
                        14 => partes.animado.vivo(h),
                        16 => partes.sprite.vivo(h),
                        17 => partes.cinta.vivo(h),
                        18 => partes.cadena.vivo(h),
                        _ => false,
                    };
                    if v {
                        if c.part(n).b(p::PHASE) != 2 {
                            viva = true;
                        }
                    } else if mitad == 0 {
                        self.handle[n] = Asa::NADA;
                    } else {
                        self.handle2[n] = Asa::NADA;
                    }
                }
            }
        }
        viva
    }

    /// EftEmit_UpdateNodes, rama `param->flags & 8` (eft_i.c:1214): cada hueco c[i] se liga a `param->nodes[i]`
    /// (EftShot_BuildParam: super +0xA8 + k × 3 + ranura) la primera vez que sale su evento. Las partes con FLAGS & 8
    /// nacen en c[] (EftEmit_Spawn). Con `param->flags & 4` no hay c[] (los n[] toman esos nodos).
    pub fn ligar_c(&mut self, pflags: u32, nodos: &[i32; 6], ev: u32) {
        const BITS: [u32; 6] = [2, 4, 8, 0x10, 0x20, 0x40];
        if pflags & 8 == 0 || pflags & 4 != 0 {
            return;
        }
        for i in 0..6 {
            if self.ligado_c & (1 << i) == 0 && ev & BITS[i] != 0 && nodos[i] >= 0 {
                self.ligado_c |= 1 << i;
                self.nodo_c[i] = NodoLigado::de(nodos[i]);
            }
        }
    }

    /// EftEmit_RefreshFixedNodes: lee la posición de los huecos ligados.
    pub fn refrescar_nodos(&mut self, ctx: &Ctx) {
        for i in 0..6 {
            if let Some(n) = self.nodo[i].get() {
                if let Some(q) = (ctx.nodo)(n) {
                    self.nodo_pos[i] = q;
                }
            }
            if let Some(n) = self.nodo2[i].get() {
                if let Some(q) = (ctx.nodo)(n) {
                    self.nodo2_pos[i] = q;
                }
            }
            // c[i]: su nodo, o el de c[0] si aún no salió su evento (EftEmit_UpdateNodes, eft_i.c:1222)
            if let Some(n) = self.nodo_c[i].get().or(self.nodo_c[0].get()) {
                if let Some(q) = (ctx.nodo)(n) {
                    self.nodo_c_pos[i] = q;
                }
            }
        }
    }

    /// El objeto creado por el emisor n (pruebas).
    #[allow(dead_code)]
    pub fn handle(&self, n: usize) -> Option<usize> {
        self.handle.get(n).and_then(|h| h.get())
    }

    /// Posición del hueco (la última leída).
    pub fn pos_hueco(&self, hueco: usize) -> V3 {
        self.nodo_pos[hueco.min(5)]
    }

    /// Cada emisor de cada tipo del conjunto con las peticiones de `mask` (EftCharge_SpawnParts y los módulos de
    /// técnica: GetFlagsFromMask + GetFlags + Spawn). `tipos`: los tipos de parte que se crean (bit n = tipo n; el
    /// aura de carga solo las partículas hasta la tarea 20 del plan de efectos).
    pub fn crear_partes(&mut self, c: &Conjunto, p: &mut Partes, ctx: &Ctx, ending: bool, kill: bool, tipos: u32) {
        let mask = c.mask & tipos;
        for tipo in 0..TIPOS {
            if mask & (1 << tipo) == 0 || !c.grupos[tipo].existe {
                continue;
            }
            for sub in 0..c.grupos[tipo].n_parts as usize {
                let f = self.flags_de(c, tipo, sub, ending, kill, self.mask);
                if f != 0 {
                    self.spawn(c, p, ctx, tipo, sub, f);
                }
            }
        }
    }

    /// Como `crear_partes`, solo con los emisores cuya definición acepta `filtro` (EftVolley_UpdateParts y
    /// EftBlastObj_UpdateParts eligen los suyos por fase y nodo, efectos/volea.rs).
    pub fn crear_partes_si(&mut self, c: &Conjunto, p: &mut Partes, ctx: &Ctx, ending: bool, kill: bool,
        filtro: &dyn Fn(&Blk) -> bool) {
        for tipo in 0..TIPOS {
            if c.mask & (1 << tipo) == 0 || !c.grupos[tipo].existe {
                continue;
            }
            for sub in 0..c.grupos[tipo].n_parts as usize {
                if !filtro(&c.part(c.grupos[tipo].first_part as usize + sub)) {
                    continue;
                }
                let f = self.flags_de(c, tipo, sub, ending, kill, self.mask);
                if f != 0 {
                    self.spawn(c, p, ctx, tipo, sub, f);
                }
            }
        }
    }

    /// Copia los huecos de nodos de otra instancia (EftBlastObj_Init: `w->nodes = *arg->nodes`).
    pub fn copiar_nodos(&mut self, o: &Instancia) {
        self.nodo = o.nodo;
        self.nodo_pos = o.nodo_pos;
        self.nodo2 = o.nodo2;
        self.nodo2_pos = o.nodo2_pos;
        self.nodo_c = o.nodo_c;
        self.nodo_c_pos = o.nodo_c_pos;
        self.ligado_c = o.ligado_c;
    }

    /// Nodo ligado al hueco (EftEmitNodes.n[hueco][0].id), si lo hay.
    pub fn nodo_hueco(&self, hueco: usize) -> Option<i32> {
        self.nodo.get(hueco).and_then(|n| n.get())
    }

    /// Cada emisor con las flags de reinicio (EftKiBlast_SpawnParts con reset: EftEmit_GetResetFlags, eft_h.c):
    /// mover y saltar un emisor empezado y no parado, el tipo 17 siempre y los demás si apuntan con el nodo 5.
    pub fn crear_partes_reinicio(&mut self, c: &Conjunto, p: &mut Partes, ctx: &Ctx) {
        for tipo in 0..TIPOS {
            if c.mask & (1 << tipo) == 0 || !c.grupos[tipo].existe {
                continue;
            }
            for sub in 0..c.grupos[tipo].n_parts as usize {
                let n = c.grupos[tipo].first_part as usize + sub;
                let f = self.flag[n];
                let mut flags = 0;
                if f & S_STARTED != 0 && f & S_STOPPED == 0 {
                    let def = c.part(n);
                    let a = if f & S_ALTNODE != 0 { def.b(p::ALT_NODE) } else { def.b(p::NODE) };
                    if tipo == 0x11 || a == 5 {
                        flags = C_MOVE | C_WARP;
                    }
                }
                if flags != 0 {
                    self.spawn(c, p, ctx, tipo, sub, flags);
                }
            }
        }
    }

    /// EftEmit_MarkKind6 (eft_i.c:884): los emisores de fase 6 sin empezar arrancan en el paso siguiente.
    pub fn marcar_fase6(&mut self, c: &Conjunto) {
        for n in 0..c.n_parts {
            if self.flag[n] & (S_STARTED | S_STOPPED) == 0 && c.part(n).b(p::PHASE) == 6 {
                self.flag[n] |= 0x40;
            }
        }
    }

    /// EftKiBlast_EndTrail: la flag 0x80 del estado en cada emisor del grupo 17 (la estela se reinicia en su
    /// siguiente paso, GetFlags → C_RESTART).
    pub fn acabar_estela(&mut self, c: &Conjunto) {
        if c.mask & 0x20000 == 0 || !c.grupos[17].existe {
            return;
        }
        let g = c.grupos[17];
        for i in 0..g.n_parts as usize {
            if let Some(f) = self.flag.get_mut(g.first_part as usize + i) {
                *f |= 0x80;
            }
        }
    }

    /// EftEmit_GetFlagsFromMask + EftEmit_GetFlags.
    fn flags_de(&mut self, c: &Conjunto, tipo: usize, idx: usize, ending: bool, kill: bool, mask: u32) -> u32 {
        let mut req = (mask & 1) << 1;
        for (b, r) in [(2, 4), (4, 8), (8, 0x10), (0x10, 0x20), (0x20, 0x40)] {
            if mask & b != 0 {
                req |= r;
            }
        }
        let n = c.grupos[tipo].first_part as usize + idx;
        let part = c.part(n);
        let (phase, end_phase) = (part.b(p::PHASE), part.b(p::END_PHASE));
        let mut flags = 0u32;
        if !kill {
            if req & 2 != 0 {
                flags = (phase == 0) as u32;
                if end_phase == 1 {
                    flags |= C_STOP;
                }
            }
            for (r, ph, ep) in [(4u32, 1u8, 2u8), (0x10, 3, 4), (0x20, 4, 5), (0x40, 5, 6)] {
                if req & r != 0 {
                    if phase == ph {
                        flags |= C_START;
                    }
                    if end_phase == ep {
                        flags |= C_STOP;
                    }
                }
            }
            if self.flag[n] & 0x40 != 0 {
                flags |= C_START;
            }
            if self.flag[n] & 0x80 != 0 && tipo == 0x11 {
                flags |= C_RESTART;
                self.flag[n] &= 0x7F;
            }
        } else {
            flags = C_FADE;
        }
        if kill {
            flags |= C_STOP;
        } else if ending {
            if phase == 2 {
                flags |= C_START;
            } else if phase != 6 {
                flags |= C_STOP;
            }
        }
        let f = self.flag[n];
        let started = f & S_STARTED != 0;
        if started {
            flags &= !C_START;
        }
        if f & S_STOPPED != 0 {
            flags &= !C_STOP;
        }
        let pf = part.b(p::FLAGS);
        if pf & 2 != 0 {
            flags &= !C_MOVE;
            if tipo == 0x11 || tipo == 0xF {
                flags |= C_200;
            }
        } else {
            if !started {
                return flags;
            }
            if phase != 2 {
                flags |= C_MOVE;
            }
        }
        let f2 = self.flag[n];
        if f2 & S_STARTED != 0 && f2 & S_STOPPED == 0 {
            flags |= C_SCALE;
            let a = if f2 & S_ALTNODE != 0 { part.b(p::ALT_NODE) } else { part.b(p::NODE) };
            if a == 5 || pf & 0x80 != 0 {
                flags |= C_DIR;
            }
        }
        flags
    }

    /// EftEmit_Spawn y el reparto por tipo de parte: una vez por mitad del hueco (dos si su evento tiene dos nodos).
    fn spawn(&mut self, c: &Conjunto, partes: &mut Partes, ctx: &Ctx, tipo: usize, idx: usize, mut flags: u32) {
        let g = c.grupos[tipo];
        let n = g.first_part as usize + idx;
        let def = c.part(n);
        // FLAGS2 & 1: solo contra un rival con ki que robar (o, con 0x10, solo contra uno sin él)
        let f2 = def.b(p::FLAGS2);
        if f2 & 1 != 0 && (f2 & 0x10 != 0) != ctx.rival_sin_ki {
            return;
        }
        let sel = if self.flag[n] & S_ALTNODE != 0 { def.b(p::ALT_NODE) } else { def.b(p::NODE) } as usize;
        let slot = NODO_HUECO.get(sel).copied().unwrap_or(-1);
        if flags & C_START != 0 && self.flag[n] & S_STARTED == 0 {
            let (k, k9) = (def.b(p::PHASE), def.b(p::END_PHASE));
            if k == 2 || k == 6 {
                if k9 != 0 || def.f(p::RATE) <= 0.0 {
                    return;
                }
                self.flag[n] |= S_ONESHOT;
            }
            if k9 == 0 && def.f(p::RATE) <= 0.0 {
                return;
            }
        }
        let rate = def.f(p::RATE);
        if flags & C_STOP != 0 && def.b(p::PHASE) == 2 {
            flags &= !C_STOP;
        }
        let size = self.scale[n] * match def.b(p::SCALE_MODE) {
            1 => ctx.cuerpo[0],
            2 => ctx.cuerpo[1],
            _ => ctx.escala,
        };
        let dir = ctx.dir;
        let d = match def.b(p::DIR_MODE) {
            0 => dir,
            1 => ptcl::esc(dir, -1.0),
            2 | 3 => {
                let up = if dir[1] == -1.0 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
                let a = ptcl::cruz(dir, up);
                let b = ptcl::cruz(dir, a);
                if def.b(p::DIR_MODE) == 3 { ptcl::esc(b, -1.0) } else { b }
            }
            4 => [0.0, -1.0, 0.0],
            5 => [0.0, 1.0, 0.0],
            _ => dir,
        };
        let mitades = if slot >= 0 && self.nodo2[slot as usize].get().is_some() { 2 } else { 1 };
        for mitad in 0..mitades {
        if mitad == 1 {
            self.cambiar_mitad(n);
        }
        let mut pos = if slot >= 0 {
            // FLAGS & 8: el nodo de EftEmitNodes.c[] (EftEmit_Spawn, eft_i.c:722)
            if def.b(p::FLAGS) & 8 != 0 {
                self.nodo_c_pos[slot as usize]
            } else if mitad == 1 {
                self.nodo2_pos[slot as usize]
            } else {
                self.nodo_pos[slot as usize]
            }
        } else {
            // sel 6: el nodo 3 del rival, si quien llama lo da (las secuencias de rush, efectos/rush.rs)
            if sel == 6 { (ctx.nodo_rival)(3).unwrap_or(ctx.pos) } else { ctx.pos }
        };
        if flags & C_START != 0 {
            let spread = def.f(p::SPREAD);
            if spread > 0.0 {
                let az = &mut partes.ptcl.azar;
                let mut ang = az.f() * 6.2831853;
                if ang >= 3.14159265 {
                    ang -= 6.2831853;
                }
                let r = spread * az.f();
                let off = ptcl::aplicar(&ptcl::rot_z(&ptcl::IDENT, ang), [0.0, r, 0.0]);
                let m = ptcl::rot_y(&ptcl::rot_x(&ptcl::IDENT, ptcl::asin(-dir[1])), crate::batalla::atan2(dir[0], dir[2]));
                pos = ptcl::sum(pos, ptcl::aplicar(&m, off));
            }
        }
        if tipo == 5 {
            self.spawn5(c, partes, n, idx, flags, pos, d, size, rate, ctx.escala);
        } else if tipo == 16 {
            self.spawn16(c, partes, n, idx, flags, pos, d, size, rate, ctx.escala);
        } else if tipo == 17 {
            self.spawn17(c, partes, n, idx, flags, pos, ctx.pos, d, size, rate, ctx.escala);
        } else if tipo == 2 {
            self.spawn2(c, partes, n, idx, flags, pos, d, size, rate, ctx.escala);
        } else if tipo == 18 {
            self.spawn18(c, partes, n, idx, flags, pos, d, size, rate, ctx.escala);
        } else if tipo == 14 {
            self.spawn14(c, partes, n, idx, flags, pos, d, size, rate, ctx.escala);
        } else if tipo == 9 {
            self.spawn9(c, partes, n, idx, flags, pos, d, size, rate, ctx.escala);
        } else if tipo == 10 {
            self.spawn10(c, partes, n, idx, flags, pos, d, size, rate, ctx.escala);
        } else if tipo == 15 {
            self.spawn15(c, partes, n, idx, flags, pos, ctx.pos, d, size, rate, ctx.escala);
        } else if tipo == 0 {
            self.spawn0(c, partes, n, flags, pos, size, rate, ctx.escala);
        }
        if mitad == 1 {
            self.cambiar_mitad(n);
        }
        }
        if flags & C_START != 0 {
            self.flag[n] = (self.flag[n] | S_STARTED) & !S_STOPPED;
        }
        if flags & C_STOP != 0 {
            self.flag[n] |= S_STOPPED;
        }
        if self.flag[n] & S_STARTED != 0 && flags & C_SCALE != 0 {
            let (s, t) = escala_paso(&c.part(n), self.scale[n], self.time[n]);
            self.scale[n] = s;
            self.time[n] = t;
        }
    }

    /// Intercambia las asas de las dos mitades del emisor `n` (EftEmitState.handle[mitad]).
    fn cambiar_mitad(&mut self, n: usize) {
        core::mem::swap(&mut self.handle[n], &mut self.handle2[n]);
    }

    /// EftEmit_SpawnType0 (eft_h.c:1481): una ráfaga de rayos (EftRay) en el punto del emisor. Variante (unk4) 0: en el
    /// mundo, gris claro, de 100 unidades; 1: en la pantalla, de 800 píxeles; las demás, nada. Rayos unk3, arranque unk10
    /// con variación unk14, retraso unk5, fundido unk6. Su textura es común a todas (assets/rayos.bin).
    #[allow(clippy::too_many_arguments)]
    fn spawn0(&mut self, c: &Conjunto, partes: &mut Partes, n: usize, flags: u32, pos: V3, size: f32, rate: f32,
        escala: f32) {
        let part = c.part(n);
        let variante = part.b(p::MODE);
        if flags & C_START != 0 && self.handle[n].is_none() && variante <= 1 {
            let pantalla = variante == 1;
            let arg = rafaga::Arg { pos: if pantalla { [0.0; 3] } else { pos },
                color: if pantalla { [128.0; 4] } else { [192.0, 192.0, 192.0, 112.0] }, vida: rate,
                largo: escala * if pantalla { 800.0 } else { 100.0 }, ancho: if pantalla { 2.0 } else { size },
                dentro: part.f(p::OFFSET) * escala, azar: part.f(p::END_OFFSET) * escala,
                n: part.b(p::MAX_NODES) as usize, pantalla, retraso: part.b(p::START_DELAY) as f32,
                fundido: part.b(p::STOP_DELAY) as f32, conj: c.id as usize };
            self.handle[n] = partes.rafaga.crear(&arg, &mut partes.ptcl.azar).map_or(Asa::NADA, Asa::de);
        }
        let Some(h) = self.handle[n].get() else { return };
        if !partes.rafaga.vivo(h) {
            self.handle[n] = Asa::NADA;
            return;
        }
        if flags & (C_MOVE | C_STOP) != 0 {
            partes.rafaga.poner_pos(h, pos);
        }
        if flags & (C_STOP | C_KILL) != 0 {
            partes.rafaga.parar(h);
            self.handle[n] = Asa::NADA;
        }
    }

    /// EftEmit_SpawnType5: un emisor de partículas en el punto del emisor desplazado `offset` a lo largo de `d`.
    #[allow(clippy::too_many_arguments)]
    fn spawn5(&mut self, c: &Conjunto, partes: &mut Partes, n: usize, idx: usize, flags: u32, pos: V3, d: V3, size: f32,
        rate: f32, escala: f32) {
        let pt = &mut partes.ptcl;
        let g = c.grupos[5];
        let part = c.part(n);
        let q = ptcl::sum(pos, ptcl::esc(d, part.f(p::OFFSET) * escala));
        if flags & C_START != 0 && self.handle[n].is_none() {
            let hoja = g.first_res as usize + part.b(p::RES) as usize;
            let a = g.first_pair as usize + idx * if g.dos { 2 } else { 1 };
            let (Some((da, _)), Some((db, _))) = (c.arch.entrada(a), c.arch.entrada(a + 1)) else { return };
            let arg = Arg { pos: if part.b(p::FLAGS) & 0x40 != 0 { pos } else { q }, dir: d,
                tex_idx: part.b(p::TEX) as usize, life: rate, size, hoja: c.ref_hoja(hoja), def: Blk(da), def2: Blk(db) };
            if let Some(h) = pt.crear(&arg) {
                pt.retrasos(h, part.b(p::START_DELAY) as f32, part.b(p::STOP_DELAY) as f32, part.b(p::LINGER) as f32);
                if part.b(p::FLAGS) & 0x20 != 0 {
                    pt.delante(h);
                }
                if part.b(p::FLAGS2) & 8 != 0 {
                    pt.flag40(h, true);
                }
                self.handle[n] = Asa::de(h);
            }
        }
        let Some(h) = self.handle[n].get() else { return };
        if !pt.vivo(h) {
            self.handle[n] = Asa::NADA;
            return;
        }
        if flags & C_MOVE != 0 {
            if flags & C_WARP != 0 {
                pt.saltar(h, q);
            } else {
                pt.poner_pos(h, q);
            }
        }
        if flags & C_SCALE != 0 {
            pt.poner_tamano(h, size);
        }
        if flags & C_DIR != 0 {
            pt.poner_dir(h, d);
        }
        if flags & C_KILL != 0 {
            pt.matar(h);
            self.handle[n] = Asa::NADA;
        } else if flags & C_STOP != 0 {
            if flags & C_FADE != 0 {
                pt.poner_retraso_parada(h, 0.0);
            }
            pt.parar(h);
        }
    }

    /// EftEmit_SpawnType9 (eft_i.c): un emisor de quads (EftQuadDef de la definición a, EftQuadDef2 de la b, textura
    /// unk2 del recurso) en el punto del emisor desplazado `offset` (unk10) a lo largo de `d` (en el punto sin
    /// desplazar con la flag 0x40); retraso unk5, espera de parada unk6, fundido unk7; con la flag 0x20 solo en la
    /// vista del luchador, con la flag 8 de flags2 cada quad en el punto donde nació. MOVE con WARP rehace los quads
    /// en el acto; STOP con FADE quita la espera de parada.
    #[allow(clippy::too_many_arguments)]
    fn spawn9(&mut self, c: &Conjunto, partes: &mut Partes, n: usize, idx: usize, flags: u32, pos: V3, d: V3,
        size: f32, rate: f32, escala: f32) {
        let g = c.grupos[9];
        let part = c.part(n);
        let q = ptcl::sum(pos, ptcl::esc(d, part.f(p::OFFSET) * escala));
        let qu = &mut partes.quads;
        if flags & C_START != 0 && self.handle[n].is_none() {
            let hoja = g.first_res as usize + part.b(p::RES) as usize;
            let a = g.first_pair as usize + idx * if g.dos { 2 } else { 1 };
            let (Some((da, _)), Some((db, _))) = (c.arch.entrada(a), c.arch.entrada(a + 1)) else { return };
            let arg = quads::Arg { pos: if part.b(p::FLAGS) & 0x40 != 0 { pos } else { q }, dir: d,
                tex: part.b(p::TEX) as usize, life: rate, size, hoja: c.ref_hoja(hoja), def: Blk(da), def2: Blk(db) };
            if let Some(h) = qu.crear(&arg) {
                qu.retrasos(h, part.b(p::START_DELAY) as f32, part.b(p::STOP_DELAY) as f32);
                qu.fundido(h, part.b(p::LINGER) as f32);
                if part.b(p::FLAGS) & 0x20 != 0 {
                    qu.solo_vista(h);
                }
                if part.b(p::FLAGS2) & 8 != 0 {
                    qu.origen_propio(h);
                }
                self.handle[n] = Asa::de(h);
            }
        }
        let Some(h) = self.handle[n].get() else { return };
        if !qu.vivo(h) {
            self.handle[n] = Asa::NADA;
            return;
        }
        if flags & C_MOVE != 0 {
            if flags & C_WARP != 0 {
                qu.saltar(h, q);
            } else {
                qu.poner_pos(h, q);
            }
        }
        if flags & C_SCALE != 0 {
            qu.poner_tamano(h, size);
        }
        if flags & C_DIR != 0 {
            qu.poner_dir(h, d);
        }
        if flags & C_KILL != 0 {
            qu.matar(h);
            self.handle[n] = Asa::NADA;
        } else if flags & C_STOP != 0 {
            if flags & C_FADE != 0 {
                qu.poner_retraso_parada(h, 0.0);
            }
            qu.parar(h);
        }
    }

    /// EftEmit_SpawnType10 (eft_i.c:393): anillos (efectos/partes/anillos.rs) en el punto desplazado `offset` a lo largo
    /// de `d` (o en el punto con la flag 0x40), textura unk2, vida = rate; retraso unk5, espera unk6, fundido unk7, sin
    /// profundidad con la flag 0x20. MOVE / WARP, SCALE, DIR, KILL y STOP (con FADE la espera a 0) como el original.
    #[allow(clippy::too_many_arguments)]
    fn spawn10(&mut self, c: &Conjunto, partes: &mut Partes, n: usize, idx: usize, flags: u32, pos: V3, d: V3,
        size: f32, rate: f32, escala: f32) {
        let g = c.grupos[10];
        let part = c.part(n);
        let q = ptcl::sum(pos, ptcl::esc(d, part.f(p::OFFSET) * escala));
        let an = &mut partes.anillos;
        if flags & C_START != 0 && self.handle[n].is_none() {
            let hoja = g.first_res as usize + part.b(p::RES) as usize;
            let a = g.first_pair as usize + idx * if g.dos { 2 } else { 1 };
            let (Some((da, _)), Some((db, _))) = (c.arch.entrada(a), c.arch.entrada(a + 1)) else { return };
            let arg = anillos::Arg { pos: if part.b(p::FLAGS) & 0x40 != 0 { pos } else { q }, dir: d,
                tex: part.b(p::TEX) as usize, life: rate, size, hoja: c.ref_hoja(hoja), def: Blk(da), def2: Blk(db) };
            if let Some(h) = an.crear(&arg, &mut partes.ptcl.azar) {
                an.retrasos(h, part.b(p::START_DELAY) as f32, part.b(p::STOP_DELAY) as f32);
                an.fundido(h, part.b(p::LINGER) as f32);
                if part.b(p::FLAGS) & 0x20 != 0 {
                    an.sin_profundidad(h);
                }
                self.handle[n] = Asa::de(h);
            }
        }
        let an = &mut partes.anillos;
        let Some(h) = self.handle[n].get() else { return };
        if !an.vivo(h) {
            self.handle[n] = Asa::NADA;
            return;
        }
        if flags & C_MOVE != 0 {
            if flags & C_WARP != 0 {
                an.saltar(h, q);
            } else {
                an.poner_pos(h, q);
            }
        }
        if flags & C_SCALE != 0 {
            an.poner_tamano(h, size);
        }
        if flags & C_DIR != 0 {
            an.poner_dir(h, d);
        }
        if flags & C_KILL != 0 {
            an.matar(h);
            self.handle[n] = Asa::NADA;
        } else if flags & C_STOP != 0 {
            if flags & C_FADE != 0 {
                an.poner_espera(h, 0.0);
            }
            an.parar(h);
        }
    }

    /// EftEmit_SpawnType15 (eft_i.c:454): una fila de cuadros (efectos/partes/enlace.rs) del punto del emisor, desplazado `offset`, al del
    /// efecto, desplazado `offset2`. Al moverlo van los dos; con la flag 2 de la definición (no se mueve), solo el segundo.
    #[allow(clippy::too_many_arguments)]
    fn spawn15(&mut self, c: &Conjunto, partes: &mut Partes, n: usize, idx: usize, flags: u32, pos: V3, pos2: V3, d: V3, size: f32,
        rate: f32, escala: f32) {
        let g = c.grupos[15];
        let part = c.part(n);
        let q = ptcl::sum(pos, ptcl::esc(d, part.f(p::OFFSET) * escala));
        let q2 = ptcl::sum(pos2, ptcl::esc(d, part.f(p::END_OFFSET) * escala));
        if flags & C_START != 0 && self.handle[n].is_none() {
            let hoja = g.first_res as usize + part.b(p::RES) as usize;
            let a = g.first_pair as usize + idx * if g.dos { 2 } else { 1 };
            let (Some((da, _)), Some((db, _))) = (c.arch.entrada(a), c.arch.entrada(a + 1)) else { return };
            let quieto = part.b(p::FLAGS) & 0x40 != 0;
            let arg = enlace::Arg { pos: if quieto { pos } else { q }, pos2: if quieto { pos2 } else { q2 }, tex: part.b(p::TEX) as usize,
                life: rate, size, hoja: c.ref_hoja(hoja), def: Blk(da), def2: Blk(db) };
            if let Some(h) = partes.enlace.crear(&arg, &mut partes.ptcl.azar) {
                partes.enlace.retrasos(h, part.b(p::START_DELAY) as f32, part.b(p::STOP_DELAY) as f32, part.b(p::LINGER) as f32);
                self.handle[n] = Asa::de(h);
            }
        }
        let en = &mut partes.enlace;
        let Some(h) = self.handle[n].get() else { return };
        if !en.vivo(h) {
            self.handle[n] = Asa::NADA;
            return;
        }
        if flags & C_MOVE != 0 {
            if flags & C_WARP == 0 {
                en.poner_pos(h, q);
                en.poner_pos2(h, q2);
            }
        } else if flags & C_200 != 0 {
            en.poner_pos2(h, q2);
        }
        if flags & C_SCALE != 0 {
            en.poner_tamano(h, size);
        }
        if flags & C_KILL != 0 {
            en.matar(h);
            self.handle[n] = Asa::NADA;
        } else if flags & C_STOP != 0 {
            if flags & C_FADE != 0 {
                en.poner_espera(h, 0.0);
            }
            en.parar(h);
        }
    }

    /// EftEmit_SpawnType2 (eft_h.c): rayos (EftRaysDef de la definición a, textura unk2 del recurso) en el punto del
    /// emisor desplazado `offset` (unk10) a lo largo de `d`; retraso unk5, espera unk6, fundido unk7. MOVE y STOP la
    /// llevan al punto desplazado. El juego no borra el asa al pararla; aquí se borra cuando muere.
    #[allow(clippy::too_many_arguments)]
    fn spawn2(&mut self, c: &Conjunto, partes: &mut Partes, n: usize, idx: usize, flags: u32, pos: V3, d: V3,
        size: f32, rate: f32, escala: f32) {
        let g = c.grupos[2];
        let part = c.part(n);
        let q = ptcl::sum(pos, ptcl::esc(d, part.f(p::OFFSET) * escala));
        let ry = &mut partes.rayos;
        if flags & C_START != 0 && self.handle[n].is_none() {
            let hoja = g.first_res as usize + part.b(p::RES) as usize;
            let a = g.first_pair as usize + idx * if g.dos { 2 } else { 1 };
            let Some((def, _)) = c.arch.entrada(a) else { return };
            let arg = rayos::Arg { pos: if part.b(p::FLAGS) & 0x40 != 0 { pos } else { q },
                tex: part.b(p::TEX) as usize, life: rate, size, def: Blk(def), hoja: c.ref_hoja(hoja) };
            if let Some(h) = ry.crear(&arg) {
                ry.retrasos(h, part.b(p::START_DELAY) as f32, part.b(p::STOP_DELAY) as f32, part.b(p::LINGER) as f32);
                self.handle[n] = Asa::de(h);
            }
        }
        let Some(h) = self.handle[n].get() else { return };
        if !ry.vivo(h) {
            self.handle[n] = Asa::NADA;
            return;
        }
        if flags & (C_MOVE | C_STOP) != 0 {
            ry.poner_pos(h, q);
        }
        if flags & C_SCALE != 0 {
            ry.poner_tamano(h, size);
        }
        if flags & C_KILL != 0 {
            ry.matar(h);
        } else if flags & C_STOP != 0 {
            ry.parar(h);
        }
    }

    /// EftEmit_SpawnType18 (eft_h.c): una cadena (EftArcParam de la definición a, EftArcKeys de la b, textura unk2
    /// del recurso) en el punto del emisor desplazado `offset` (unk10) a lo largo de `d`; nodos unk3 (3..7), retraso
    /// unk5, espera del final unk6; con la flag 0x20 solo en la vista del luchador y delante de todo.
    #[allow(clippy::too_many_arguments)]
    fn spawn18(&mut self, c: &Conjunto, partes: &mut Partes, n: usize, idx: usize, flags: u32, pos: V3, d: V3,
        size: f32, rate: f32, escala: f32) {
        let g = c.grupos[18];
        let part = c.part(n);
        let q = ptcl::sum(pos, ptcl::esc(d, part.f(p::OFFSET) * escala));
        if flags & C_START != 0 && self.handle[n].is_none() {
            let hoja = g.first_res as usize + part.b(p::RES) as usize;
            let a = g.first_pair as usize + idx * if g.dos { 2 } else { 1 };
            let (Some((da, _)), Some((db, _))) = (c.arch.entrada(a), c.arch.entrada(a + 1)) else { return };
            let arg = cadena::Arg { pos: if part.b(p::FLAGS) & 0x40 != 0 { pos } else { q }, dir: d,
                tex: part.b(p::TEX) as usize, life: rate, size, param: Blk(da), keys: Blk(db), hoja: c.ref_hoja(hoja) };
            let ca = &mut partes.cadena;
            if let Some(h) = ca.crear(&arg) {
                ca.poner_nodos(h, part.b(p::MAX_NODES) as i32);
                ca.retrasos(h, part.b(p::START_DELAY) as f32, part.b(p::STOP_DELAY) as f32);
                if part.b(p::FLAGS) & 0x20 != 0 {
                    ca.delante(h);
                }
                self.handle[n] = Asa::de(h);
            }
        }
        let ca = &mut partes.cadena;
        let Some(h) = self.handle[n].get() else { return };
        if !ca.vivo(h) {
            self.handle[n] = Asa::NADA;
            return;
        }
        if flags & C_MOVE != 0 {
            if flags & C_WARP != 0 {
                ca.saltar(h, q);
            } else {
                ca.poner_pos(h, q);
            }
        }
        if flags & C_SCALE != 0 {
            ca.poner_tamano(h, size);
        }
        if flags & C_DIR != 0 {
            ca.poner_dir(h, d);
        }
        if flags & C_KILL != 0 {
            ca.matar(h);
            self.handle[n] = Asa::NADA;
        } else if flags & C_STOP != 0 {
            if flags & C_FADE != 0 {
                ca.retrasos_fin(h, 0.0);
            }
            ca.parar(h);
        }
    }

    /// EftEmit_SpawnType14 (eft_h.c): una parte animada (paquete V000 de la definición a, hoja del recurso) en el
    /// punto del emisor desplazado `offset` (unk10) a lo largo de `d`; modo unk4, retraso unk5, espera unk6, fundido
    /// unk7. MOVE la lleva siempre al punto desplazado (también con la flag 0x40).
    #[allow(clippy::too_many_arguments)]
    fn spawn14(&mut self, c: &Conjunto, partes: &mut Partes, n: usize, idx: usize, flags: u32, pos: V3, d: V3,
        size: f32, rate: f32, escala: f32) {
        let g = c.grupos[14];
        let part = c.part(n);
        let q = ptcl::sum(pos, ptcl::esc(d, part.f(p::OFFSET) * escala));
        let an = &mut partes.animado;
        if flags & C_START != 0 && self.handle[n].is_none() {
            let hoja = g.first_res as usize + part.b(p::RES) as usize;
            let a = g.first_pair as usize + idx * if g.dos { 2 } else { 1 };
            let Some((pack, _)) = c.arch.entrada(a) else { return };
            let arg = animado::Arg { pos: if part.b(p::FLAGS) & 0x40 != 0 { pos } else { q }, dir: d,
                modo: part.b(p::MODE), life: rate, size, pack: Blk(pack), hoja: c.ref_hoja(hoja) };
            if let Some(h) = an.crear(&arg) {
                an.retrasos(h, part.b(p::START_DELAY) as f32, part.b(p::STOP_DELAY) as f32, part.b(p::LINGER) as f32);
                self.handle[n] = Asa::de(h);
            }
        }
        let Some(h) = self.handle[n].get() else { return };
        if !an.vivo(h) {
            self.handle[n] = Asa::NADA;
            return;
        }
        if flags & C_MOVE != 0 {
            an.poner_pos(h, q);
        }
        if flags & C_SCALE != 0 {
            an.poner_tamano(h, size);
        }
        if flags & C_DIR != 0 {
            an.poner_dir(h, d);
        }
        if flags & C_KILL != 0 {
            an.matar(h);
            self.handle[n] = Asa::NADA;
        } else if flags & C_STOP != 0 {
            if flags & C_FADE != 0 {
                an.poner_hold(h, 0.0);
            }
            an.parar(h);
        }
    }

    /// EftEmit_SpawnType16 (eft_h.c): un sprite en el punto del emisor desplazado `offset` (unk10) a lo largo de `d`.
    #[allow(clippy::too_many_arguments)]
    fn spawn16(&mut self, c: &Conjunto, partes: &mut Partes, n: usize, idx: usize, flags: u32, pos: V3, d: V3,
        size: f32, rate: f32, escala: f32) {
        let g = c.grupos[16];
        let part = c.part(n);
        let q = ptcl::sum(pos, ptcl::esc(d, part.f(p::OFFSET) * escala));
        if flags & C_START != 0 && self.handle[n].is_none() {
            let hoja = g.first_res as usize + part.b(p::RES) as usize;
            let a = g.first_pair as usize + idx * if g.dos { 2 } else { 1 };
            let (Some((da, _)), Some((db, _))) = (c.arch.entrada(a), c.arch.entrada(a + 1)) else { return };
            // EftBill_Init: angle = angleRange · RANDF() · pi, spin = spinRange · RANDF() · pi
            let az = &mut partes.ptcl.azar;
            let (angulo, giro) = (az.f(), az.f());
            let arg = sprite::Arg { pos: if part.b(p::FLAGS) & 0x40 != 0 { pos } else { q }, dir: d,
                tex: part.b(p::TEX) as usize, life: rate, size, hoja: c.ref_hoja(hoja), def: Blk(da), def2: Blk(db),
                angulo, giro };
            if let Some(h) = partes.sprite.crear(&arg) {
                partes.sprite.retrasos(h, part.b(p::START_DELAY) as f32, part.b(p::STOP_DELAY) as f32);
                if part.b(p::FLAGS) & 0x20 != 0 {
                    partes.sprite.delante(h);
                }
                self.handle[n] = Asa::de(h);
            }
        }
        let sp = &mut partes.sprite;
        let Some(h) = self.handle[n].get() else { return };
        if !sp.vivo(h) {
            self.handle[n] = Asa::NADA;
            return;
        }
        if flags & C_MOVE != 0 {
            sp.poner_pos(h, q);
        }
        if flags & C_SCALE != 0 {
            sp.poner_tamano(h, size);
        }
        if flags & C_DIR != 0 {
            sp.poner_dir(h, d);
        }
        if flags & C_KILL != 0 {
            sp.matar(h);
            self.handle[n] = Asa::NADA;
        } else if flags & C_STOP != 0 {
            if flags & C_FADE != 0 {
                sp.poner_retraso_fin(h, 0.0);
            }
            sp.parar(h);
        }
    }

    /// EftEmit_SpawnType17 (eft_h.c): una cinta entre el punto del emisor desplazado `offset` (unk10) a lo largo de
    /// `d` y el segundo punto `pos2` (el punto que recibe EftEmit_Spawn: la cabeza de un rayo) desplazado unk14.
    /// EFT_CMD_RESTART la destruye y la crea otra vez.
    #[allow(clippy::too_many_arguments)]
    fn spawn17(&mut self, c: &Conjunto, partes: &mut Partes, n: usize, idx: usize, flags: u32, pos: V3, pos2: V3, d: V3,
        size: f32, rate: f32, escala: f32) {
        let g = c.grupos[17];
        let part = c.part(n);
        let q = ptcl::sum(pos, ptcl::esc(d, part.f(p::OFFSET) * escala));
        let q2 = ptcl::sum(pos2, ptcl::esc(d, part.f(p::END_OFFSET) * escala));
        let mut crear = false;
        if flags & C_START != 0 && self.handle[n].is_none() {
            crear = true;
        } else if flags & C_RESTART != 0 {
            if let Some(h) = core::mem::replace(&mut self.handle[n], Asa::NADA).get() {
                partes.cinta.matar(h);
                crear = true;
            }
        }
        if crear {
            let hoja = g.first_res as usize + part.b(p::RES) as usize;
            let a = g.first_pair as usize + idx * if g.dos { 2 } else { 1 };
            let (Some((da, _)), Some((db, _))) = (c.arch.entrada(a), c.arch.entrada(a + 1)) else { return };
            let prm = Blk(da);
            // EftRibbon_InitNodes: `if (!(rand() & 1))` solo con la flag 2 de la definición
            let espejo = prm.u32(cinta::pr::FLAGS) & 2 != 0 && partes.ptcl.azar.u() & 1 == 0;
            let arg = cinta::Arg { pos: if part.b(p::FLAGS) & 0x40 != 0 { pos } else { q }, dir: d,
                tex: part.b(p::TEX) as usize, life: rate, size, hoja: c.ref_hoja(hoja), prm, anim: Blk(db), espejo };
            if let Some(h) = partes.cinta.crear(&arg) {
                partes.cinta.retrasos(h, part.b(p::START_DELAY) as f32, part.b(p::STOP_DELAY) as f32,
                    part.b(p::LINGER) as f32);
                if part.b(p::FLAGS2) & 2 != 0 {
                    partes.cinta.max_nodos(h, part.b(p::MAX_NODES) as i32);
                }
                self.handle[n] = Asa::de(h);
            }
        }
        let ci = &mut partes.cinta;
        let Some(h) = self.handle[n].get() else { return };
        if !ci.vivo(h) {
            self.handle[n] = Asa::NADA;
            return;
        }
        if flags & C_MOVE != 0 {
            let warp = flags & C_WARP != 0;
            if !warp {
                ci.poner_pos(h, q);
            }
            ci.poner_fin(h, q2, warp);
        } else if flags & C_200 != 0 {
            ci.poner_fin(h, q2, false);
        }
        if flags & C_SCALE != 0 {
            ci.poner_tamano(h, size);
        }
        if flags & C_KILL != 0 {
            ci.matar(h);
            self.handle[n] = Asa::NADA;
        } else if flags & C_STOP != 0 {
            ci.parar(h);
        }
    }
}

#[cfg(target_os = "psp")]
impl Partes {
    /// Dibuja todas las partes. `hoja(id, entrada)`: la hoja de texturas de la entrada del conjunto `id`; `ojo` en
    /// coordenadas del juego.
    #[inline(never)]
    pub unsafe fn dibujar(&self, hoja: &dyn Fn(u8, usize) -> Option<texpack::Paquete>, ojo: V3, st: &mut crate::Stats) {
        let h = |r: usize| hoja((r >> 16) as u8, r & 0xFFFF);
        if crate::aura_media::grabando() {
            // solo estos tres tipos van a baja resolución
            unsafe {
                self.sprite.dibujar(&h, ojo, st);
                self.quads.dibujar(&h, ojo, st);
                self.ptcl.dibujar(&h, ojo, st);
            }
            return;
        }
        unsafe {
            self.cinta.dibujar(&h, ojo, st);
            self.sprite.dibujar(&h, ojo, st);
            self.animado.dibujar(&h, ojo, st);
            self.rayos.dibujar(&h, ojo, st);
            self.cadena.dibujar(&h, ojo, st);
            self.quads.dibujar(&h, ojo, st);
            self.anillos.dibujar(&h, ojo, st);
            self.enlace.dibujar(&h, ojo, st);
            self.ptcl.dibujar(&h, ojo, st);
        }
    }
}
