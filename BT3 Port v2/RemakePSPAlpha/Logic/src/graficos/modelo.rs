//! Personajes en formato BT3M (generados por `Scripts/extraccion/export_psp_model.py`, `exportar_personajes.sh`).
//! Se leen del Memory Stick en tiempo de ejecución: `assets/c<personaje>_n<archivo>.bin` junto al EBOOT, donde
//! archivo 0..3 = trajes y 4..7 = sus variantes dañadas. El personaje activo se copia a la arena (el "Heap" del debug).

use core::ffi::c_void;
use core::ptr;
use psp::sys::{
    self, BlendFactor, BlendOp, ClutPixelFormat, GuPrimitive, IoOpenFlags, LightComponent, LightType, MipmapLevel,
    ScePspFVector3, TextureColorComponent, TextureEffect, TextureFilter, TextureMapMode, TexturePixelFormat,
    VertexType,
};
use psp::Align16;

use crate::Stats;
use crate::sqrt;
use crate::anim::{MAX_NODOS, Movimiento, Nodo};
use psp::sys::{ScePspFMatrix4, ScePspFVector4};

/// Una forma (base o transformación): índice de personaje del juego y trajes que tiene en el disco.
#[derive(Clone, Copy)]
pub struct Forma {
    pub nombre: &'static str,
    pub chara: u32,
    pub trajes: u32,
}

pub struct Personaje {
    pub nombre: &'static str,
    /// [0] = forma base; el resto, las transformaciones de su parámetro `transTarget`.
    pub formas: &'static [Forma],
}

/// Lista de respaldo si falta assets/roster.bin (o no es válido).
pub static PERSONAJES_RESPALDO: [Personaje; 3] = [
    Personaje {
        nombre: "Goku (Mid)",
        formas: &[
            Forma { nombre: "Normal", chara: 1, trajes: 4 },
            Forma { nombre: "Super Saiyan (1 stock)", chara: 2, trajes: 4 },
        ],
    },
    Personaje {
        nombre: "Gohan (Mid)",
        formas: &[
            Forma { nombre: "Normal", chara: 14, trajes: 3 },
            Forma { nombre: "Super Saiyan (1 stock)", chara: 15, trajes: 3 },
            Forma { nombre: "Super Saiyan 2 (2 stocks)", chara: 16, trajes: 3 },
        ],
    },
    Personaje { nombre: "Goku (Early)", formas: &[Forma { nombre: "Normal (no transforma)", chara: 0, trajes: 4 }] },
];

// ---- Plantel: assets/roster.bin (interfaz/indices.rs) o, si falta o no es válido, PERSONAJES_RESPALDO ----
const PERS_VACIO: Personaje = Personaje { nombre: "", formas: &[] };
const FORMA_VACIA: Forma = Forma { nombre: "", chara: 0, trajes: 0 };
static mut ROSTER_P: [crate::indices::PersonajeR; crate::indices::MAX_PERS] =
    [crate::indices::PERS0; crate::indices::MAX_PERS];
static mut ROSTER_F: [crate::indices::FormaR; crate::indices::MAX_FORMAS] =
    [crate::indices::FORMA0; crate::indices::MAX_FORMAS];
static mut FORMAS_IX: [Forma; crate::indices::MAX_FORMAS] = [FORMA_VACIA; crate::indices::MAX_FORMAS];
static mut PERS_IX: [Personaje; crate::indices::MAX_PERS] = [PERS_VACIO; crate::indices::MAX_PERS];
static mut NPERS_IX: usize = 0;
/// Búfer de lectura de los índices (roster.bin: 16 + 48 × (192 + 256) bytes como mucho).
pub static mut LECTURA_IX: [u8; 16 + 48 * (crate::indices::MAX_PERS + crate::indices::MAX_FORMAS) + 1] =
    [0; 16 + 48 * (crate::indices::MAX_PERS + crate::indices::MAX_FORMAS) + 1];

/// Lee `ruta` (terminada en 0) en LECTURA_IX; devuelve los bytes leídos (0 si no existe).
pub unsafe fn leer_indice(ruta: &[u8]) -> &'static [u8] {
    unsafe {
        let buf = &mut *(&raw mut LECTURA_IX);
        let fd = crate::lector::abrir(ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return &[];
        }
        let n = crate::lector::leer(fd, buf.as_mut_ptr() as *mut c_void, buf.len() as u32);
        crate::lector::cerrar(fd);
        &buf[..n.max(0) as usize]
    }
}

/// Lee assets/roster.bin al arrancar (antes de la primera carga de personaje). Si no vale, queda el respaldo.
pub unsafe fn cargar_indice() {
    unsafe {
        let b = leer_indice(b"assets/roster.bin\0");
        let (rp, rf) = (&mut *(&raw mut ROSTER_P), &mut *(&raw mut ROSTER_F));
        let Some((np, nf)) = crate::indices::leer_roster(b, rp, rf) else {
            crate::registro::linea(&[b"roster.bin: no hay o no vale; lista de respaldo"]);
            return;
        };
        let (fx, px) = (&mut *(&raw mut FORMAS_IX), &mut *(&raw mut PERS_IX));
        for i in 0..nf {
            let r = &*(&raw const ROSTER_F[i]);
            fx[i] = Forma { nombre: crate::indices::nombre(&r.nombre), chara: r.chara, trajes: (r.trajes & 15).count_ones() };
        }
        for i in 0..np {
            let r = &*(&raw const ROSTER_P[i]);
            let (f0, n) = (r.forma0 as usize, r.nformas as usize);
            px[i] = Personaje { nombre: crate::indices::nombre(&r.nombre), formas: &(&*(&raw const FORMAS_IX))[f0..f0 + n] };
        }
        NPERS_IX = np;
    }
}

/// Personajes elegibles: los del índice o, sin índice, los de respaldo.
pub fn personajes() -> &'static [Personaje] {
    unsafe {
        if NPERS_IX > 0 { &(&*(&raw const PERS_IX))[..NPERS_IX] } else { &PERSONAJES_RESPALDO }
    }
}

/// Tamaño de la cabecera BT3M v2 (las tablas de texturas y lotes empiezan aquí).
const CABECERA: usize = 48;

// ---- Arenas: memoria donde se cargan los luchadores (0 el jugador, 1 el rival) ----
/// Lo que queda de un luchador tras cargarlo (`compactar`): el mayor del plantel, c155, 637 424 B.
pub const ARENA_SIZE: usize = 640 * 1024;
/// Bytes que se leen como mucho de c<N>_n<T>.bin y, con él, de su sombra (el límite del exportador, limites_psp.py).
/// Casi toda la zona de trabajo: el c153 (Pilaf Machine fusionada) y su sombra son 1292 KB, y con 1024 se quedaba sin sombreado. Lo
/// que sobra es para la lista de `compactar`.
const MODELO_MAX: usize = ARENA_PARTNER - 8 * 1024;
/// El rival tiene la suya (combate espejo: mismo personaje, pero sigue en su forma cuando el jugador se transforma; en
/// el juego cada luchador tiene su modelo).
static mut ARENA: Align16<[[u8; ARENA_SIZE]; 2]> = Align16([[0; ARENA_SIZE]; 2]);
/// Arena del partner de las técnicas (graficos/partner.rs): el objeto o el personaje que trae la secuencia de un rush
/// (el dragón de la 0x2BC). Una para los dos luchadores: solo uno hace la secuencia a la vez. También es la zona de
/// trabajo donde se cargan los luchadores antes de pasar a su arena (`cargar_en`): el partner que hubiera se pierde.
pub const ARENA_PARTNER: usize = 1280 * 1024;
static mut ARENA_P: Align16<[u8; ARENA_PARTNER]> = Align16([0; ARENA_PARTNER]);
/// Arenas de los objetos de las técnicas (graficos/objetos_tec.rs), una por luchador: el mayor, p150_r3 (66 384 B y su
/// sombra de 56 736 B), con sitio para hacer las tiras (129 072 B en total).
pub const ARENA_OBJETO: usize = 128 * 1024;
static mut ARENA_O: Align16<[[u8; ARENA_OBJETO]; 2]> = Align16([[0; ARENA_OBJETO]; 2]);
static mut ARENA_USADA_OBJETO: [usize; 6] = [0; 6];
/// Primer índice de las arenas de los objetos.
const AI_OBJETO: usize = 4;
/// Las de los modelos de los ki blasts (efectos/kb_sueltos.rs), dos por luchador al final de la de sus objetos: solo los
/// tienen tres personajes (12, 55 y 60) y el objeto de técnica más grande de los tres ocupa 57 KB.
const AI_KB: usize = 6;
const ARENA_KB: usize = 28 * 1024;
/// Índice de la arena del partner en las funciones de carga.
const AI_PARTNER: usize = 3;
/// Another place to build a fighter's model in, while the partner of a fusion is on the screen: a block asked for then (`pedir_obra`).
const AI_OBRA: usize = 10;
static mut OBRA: (i32, usize) = (-1, 0);
/// Bytes usados de la arena del partner.
pub static mut ARENA_USADA_PARTNER: usize = 0;
/// Cargas hechas en la arena del partner (suyas o de un luchador).
static mut USO_PARTNER: u32 = 0;

/// Cambia cada vez que se escribe en la arena del partner: lo cargado antes ya no vale (graficos/partner.rs).
pub fn uso_partner() -> u32 {
    unsafe { USO_PARTNER }
}

/// Bloque aparte de un luchador que no cabe en su arena (solo el c153 con su sombra, 761 KB): uid, dirección y bytes. Hacer la arena
/// de ese tamaño costaría esos KB en todos los combates.
static mut APARTE: [(i32, usize, usize); 2] = [(-1, 0, 0); 2];
/// Suelta el bloque aparte del luchador `ai` (el GE ya no lo lee: `cargar_en`).
unsafe fn soltar_aparte(ai: usize) {
    unsafe {
        if APARTE[ai].0 >= 0 {
            sys::sceKernelFreePartitionMemory(sys::SceUid(APARTE[ai].0));
        }
        APARTE[ai] = (-1, 0, 0);
    }
}

/// Un bloque de `n` bytes para el luchador `ai`. `None` si con él no cabría el escenario, que se carga después: se queda en su arena, sin la sombra.
unsafe fn pedir_aparte(ai: usize, n: usize) -> Option<&'static mut [u8]> {
    unsafe {
        if (sys::sceKernelMaxFreeMemSize() as usize) < n + 64 + crate::memoria_por_pedir() {
            return None;
        }
        let uid = sys::sceKernelAllocPartitionMemory(sys::SceSysMemPartitionId::SceKernelPrimaryUserPartition,
            b"luchador\0".as_ptr(), sys::SceSysMemBlockTypes::High, (n + 64) as u32, core::ptr::null_mut());
        if uid.0 < 0 {
            return None;
        }
        APARTE[ai] = (uid.0, (sys::sceKernelGetBlockHeadAddr(uid) as usize + 63) & !63, n);
        Some(arena_de(ai))
    }
}

/// La arena `ai` (0 y 1 los luchadores, 3 el partner, 4 y 5 los objetos de sus técnicas, 6..9 los de sus ki blasts).
unsafe fn arena_de(ai: usize) -> &'static mut [u8] {
    unsafe {
        if ai == AI_OBRA {
            core::slice::from_raw_parts_mut(OBRA.1 as *mut u8, MODELO_MAX)
        } else if ai == AI_PARTNER {
            &mut (&mut *(&raw mut ARENA_P)).0[..]
        } else if ai >= AI_KB {
            let k = (ai - AI_KB).min(3);
            let o = ARENA_OBJETO - ARENA_KB * (2 - k % 2);
            &mut (&mut *(&raw mut ARENA_O)).0[k / 2][o..o + ARENA_KB]
        } else if ai >= AI_OBJETO {
            &mut (&mut *(&raw mut ARENA_O)).0[(ai - AI_OBJETO).min(1)][..]
        } else if APARTE[ai].0 >= 0 {
            core::slice::from_raw_parts_mut(APARTE[ai].1 as *mut u8, APARTE[ai].2)
        } else {
            &mut (&mut *(&raw mut ARENA)).0[ai][..]
        }
    }
}
/// Bytes usados de la arena del jugador.
pub static mut ARENA_USADA: usize = 0;
/// Bytes usados de la arena del rival.
pub static mut ARENA_USADA_RIVAL: usize = 0;

fn rd32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
fn rd16(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}

/// Partes encendidas del objeto de cada peleador (0 el jugador, 1 el rival; graficos/partes.rs): el arma en la mano
/// o guardada. Las pone el bucle principal antes de dibujar.
pub static mut PARTES: [u32; 2] = [crate::partes::INICIAL; 2];

/// Personaje cargado: punteros dentro de la arena.
pub struct Cargado {
    base: *const u8,
    /// Bytes de su arena (ARENA_SIZE, ARENA_PARTNER o ARENA_OBJETO).
    largo: usize,
    ntex: usize,
    nlotes: usize,
    pub altura: f32,
    escala: f32,
    /// Cabecera +0x24 del pmdl (obj + 0x1000, unidades del juego; 0 en archivos antiguos): límite del lado de la cámara.
    pub cuerpo_24: f32,
    pub nodos: [Nodo; MAX_NODOS],
    pub nnodos: usize,
    /// Clase de partes del modelo (bits 0x70000 de la cabecera "pmdl", graficos/partes.rs); la pone el bucle principal
    /// tras cargarlo (0 = la regla general).
    pub clase: u32,
    /// Archivo de la sombra (c<N>_n<T>_sombra.bin, "BT3S", graficos/celshading.rs) en la arena tras el BT3M:
    /// desplazamiento y tamaño (0 = no hay: se dibuja sin sombra).
    sombra: usize,
    sombra_len: usize,
    /// Esferas de los vértices por pareja de huesos de los lotes (nodo, padre, centro y radio en el espacio del hueso;
    /// las calcula `esferas` al cargar): dan el rectángulo de pantalla del contorno (`RECT`). `nesferas` = usize::MAX
    /// si no cupieron (el contorno recorre entonces toda la pantalla).
    esferas: [(u16, u16, [f32; 4]); MAX_ESFERAS],
    nesferas: usize,
    /// Bit `l` = el lote `l` se rehízo en tira al cargar (`a_tiras`) y se dibuja con TriangleStrip (4096 lotes como
    /// máximo, `validar`).
    tiras: [u64; 64],
    /// Bit `t` = la textura `t` del BT3M se reordenó ("swizzle") al cargar (`a_swizzle`; 256 texturas como máximo).
    swz: [u64; 4],
    boca: Boca,
    /// Peso del brillo de cada textura (graficos/brillo.rs, assets/brillos.bin); 0 = sin brillo.
    brillo: [u8; crate::brillo::TEX],
    /// Sus casillas y pesos ordenados, para los códigos del alfa.
    texturas: crate::brillo::Texturas,
    /// Cajas del contorno completo en la arena (`cajas`): desplazamiento y cuántas (0 = no hay, solo silueta).
    cajas: (usize, usize),
    /// Bit `t` = la textura `t` es de la cabeza: la cara o el pelo (`de_la_cabeza`).
    cabeza: u32,
}

/// Cara animada (c<N>_n<T>_boca.bin, "BT3B", export_psp_boca.py) en la arena tras la sombra; desplazamientos desde el
/// principio de la arena, 0 = no hay.
#[derive(Clone, Copy)]
struct Boca {
    /// Textura del BT3M a la que sustituyen y las alternativas: ojos (2) y formas 5..8 (4).
    cara: usize,
    tex: [usize; 6],
    swz: bool,
    /// Lotes del nodo 0x30 en el BT3M y sus mallas por forma: (vértices, base, sombra).
    lotes: [usize; 4],
    nlotes: usize,
    formas: [[(u32, u32, u32); 4]; 8],
    hay: u8,
    labios: [(usize, usize); crate::cara::FRASES],
    /// Pista de la voz de la transformación (`cara::FRASE_FORMA`, assets/formas.bin): claves y su número.
    labio_forma: ([(u16, bool); 31], usize),
    hueso: bool,
    /// Flag 0x400000 del modelo (el segundo juego de pistas de la mandíbula).
    hueso_b: bool,
    leida: bool,
}

const BOCA0: Boca = Boca { cara: usize::MAX, tex: [0; 6], swz: false, lotes: [0; 4], nlotes: 0, formas: [[(0, 0, 0); 4]; 8],
    hay: 0, labios: [(0, 0); crate::cara::FRASES],
    labio_forma: ([(0, false); 31], 0), hueso: false, hueso_b: false,
    leida: false };

/// Banda de trabajo de `a_swizzle`: 8 filas de 512 bytes como máximo (`estado_ge::reordenable`).
static mut BANDA_SWZ: [u8; 512 * 8] = [0; 512 * 8];

/// Reordena para el GE ("swizzle", bloques de 16 B × 8 filas) las texturas T4 del BT3M de la arena que lo admiten,
/// como ya hace `texpack` con el cielo, el HUD y los efectos (optimización del port, `Docs/port/RELLENO_PLAN.md`): la
/// imagen es la misma, pero el GE lee la textura con menos fallos de su caché. Una textura no reordenable queda lineal
/// y su bit a 0, igual que una cuyos píxeles se solapan con los de otra (`estado_ge::reordenables`); dos entradas con
/// la misma imagen se reordenan una sola vez.
unsafe fn a_swizzle(arena: &mut [u8]) -> [u64; 4] {
    unsafe {
        let ntex = (rd32(arena, 8) as usize).min(256);
        let mut tex = [(0usize, 0usize, 0usize); 256];
        for t in 0..ntex {
            let to = CABECERA + t * 16;
            tex[t] = (rd16(arena, to) as usize, rd16(arena, to + 2) as usize, rd32(arena, to + 8) as usize);
            // fuera de la arena: que no se reordene (tamaño imposible)
            if tex[t].2 + tex[t].0 * tex[t].1 / 2 > arena.len() {
                tex[t].1 = 1;
            }
        }
        let bits = crate::estado_ge::reordenables(&tex[..ntex]);
        let banda: &mut [u8] = &mut *(&raw mut BANDA_SWZ);
        let mut n = 0;
        for t in 0..ntex {
            if bits[t / 64] >> (t % 64) & 1 == 0 {
                continue;
            }
            n += 1;
            // la misma imagen en otra entrada anterior: ya está reordenada
            if (0..t).any(|u| tex[u] == tex[t]) {
                continue;
            }
            let (w, h, px) = tex[t];
            crate::estado_ge::reordenar(&mut arena[px..px + w * h / 2], w / 2, h, banda);
        }
        let (mut a, mut c) = ([0u8; 24], [0u8; 24]);
        crate::registro::linea(&[b"swizzle: ", crate::registro::num(n as i64, &mut a), b" de ",
                                 crate::registro::num(ntex as i64, &mut c), b" texturas"]);
        bits
    }
}

/// Vértice de trabajo de `a_tiras` = base (28 B) + sombra (32 B), para que la tira no junte vértices que solo son
/// iguales en la base.
const TAM_TIRA: usize = 28 + 32;

/// Rehace en tiras (graficos/tiras.rs, Docs/port/TIRAS_DISENO.md) los lotes del BT3M de la arena y, con el mismo
/// orden, sus vértices de la sombra (`sombra`, `sombra_len`: el BT3S ya validado, 0 si no hay); actualiza el número de
/// vértices en las dos tablas. El búfer de trabajo es la parte libre de la arena tras `usada` (el "Heap" del debug),
/// solo durante la carga: un lote que no cabe ahí queda en lista. Devuelve el bit por lote y anota en el registro los
/// vértices antes y después.
unsafe fn a_tiras(arena: &mut [u8], usada: usize, sombra: usize, sombra_len: usize) -> [u64; 64] {
    unsafe {
        let mut bits = [0u64; 64];
        let tope = arena.len();
        let (arena, libre) = arena.split_at_mut(((usada + 15) & !15).min(tope));
        let lotes = CABECERA + rd32(arena, 8) as usize * 16;
        let nlotes = rd32(arena, 12) as usize;
        let (mut antes, mut despues, mut en_lista) = (0usize, 0usize, 0usize);
        for l in 0..nlotes {
            let o = lotes + l * 16;
            let (nv, vo) = (rd32(arena, o + 4) as usize, rd32(arena, o + 8) as usize);
            antes += nv;
            // vértices de la sombra del lote: (desplazamiento en la arena) o None sin BT3S
            let so = (sombra_len > 0).then(|| sombra + rd32(arena, sombra + 48 + l * 12 + 8) as usize);
            let tam = if so.is_some() { TAM_TIRA } else { 28 };
            // índices (u16, 2 B por vértice) y detrás los vértices de trabajo
            if ((nv * 2 + 15) & !15) + nv * tam > libre.len() {
                despues += nv;
                en_lista += 1;
                continue;
            }
            let (idx_b, tmp) = libre.split_at_mut((nv * 2 + 15) & !15);
            let idx = &mut idx_b.align_to_mut::<u16>().1[..nv];
            for k in 0..nv {
                tmp[k * tam..k * tam + 28].copy_from_slice(&arena[vo + k * 28..vo + k * 28 + 28]);
                if let Some(so) = so {
                    tmp[k * tam + 28..k * tam + 60].copy_from_slice(&arena[so + k * 32..so + k * 32 + 32]);
                }
            }
            let Some(k) = crate::tiras::de_lista(&tmp[..nv * tam], tam, idx) else {
                despues += nv;
                en_lista += 1;
                continue;
            };
            crate::tiras::aplicar(&mut arena[vo..vo + nv * 28], 28, &idx[..k], tmp);
            arena[o + 4..o + 8].copy_from_slice(&(k as u32).to_le_bytes());
            if let Some(so) = so {
                crate::tiras::aplicar(&mut arena[so..so + nv * 32], 32, &idx[..k], tmp);
                let at = sombra + 48 + l * 12 + 4;
                arena[at..at + 4].copy_from_slice(&(k as u32).to_le_bytes());
            }
            bits[l / 64] |= 1 << (l % 64);
            despues += k;
        }
        let (mut b1, mut b2, mut b3) = ([0u8; 24], [0u8; 24], [0u8; 24]);
        crate::registro::linea(&[b"tiras: ", crate::registro::num(antes as i64, &mut b1), b" -> ",
                                 crate::registro::num(despues as i64, &mut b2), b" vertices, ",
                                 crate::registro::num(en_lista as i64, &mut b3), b" lotes en lista"]);
        bits
    }
}

const MAX_ESFERAS: usize = 192;

/// Esferas (centro, radio) de los vértices de los lotes agrupados por (nodo, padre); la posición del vértice está a
/// +16 de sus 28 bytes (2 pesos, uv, posición). Usa la caja de cada grupo: centro = su medio, radio = media diagonal.
fn esferas(a: &[u8], ntex: usize, nlotes: usize) -> ([(u16, u16, [f32; 4]); MAX_ESFERAS], usize) {
    let mut cajas = [(0u16, 0u16, [f32::MAX; 3], [f32::MIN; 3]); MAX_ESFERAS];
    let mut n = 0;
    let lotes = CABECERA + ntex * 16;
    for l in 0..nlotes {
        let o = lotes + l * 16;
        let (nv, vo) = (rd32(a, o + 4) as usize, rd32(a, o + 8) as usize);
        let clave = (rd16(a, o + 12), rd16(a, o + 14));
        let i = match cajas[..n].iter().position(|c| (c.0, c.1) == clave) {
            Some(i) => i,
            None if n < MAX_ESFERAS => {
                cajas[n].0 = clave.0;
                cajas[n].1 = clave.1;
                n += 1;
                n - 1
            }
            None => return ([(0, 0, [0.0; 4]); MAX_ESFERAS], usize::MAX),
        };
        for k in 0..nv {
            let v = vo + k * 28 + 16;
            for e in 0..3 {
                let x = f32::from_bits(rd32(a, v + e * 4));
                cajas[i].2[e] = cajas[i].2[e].min(x);
                cajas[i].3[e] = cajas[i].3[e].max(x);
            }
        }
    }
    let mut out = [(0, 0, [0.0; 4]); MAX_ESFERAS];
    for (o, c) in out.iter_mut().zip(cajas[..n].iter()) {
        let m = [(c.2[0] + c.3[0]) * 0.5, (c.2[1] + c.3[1]) * 0.5, (c.2[2] + c.3[2]) * 0.5];
        let d = [c.3[0] - m[0], c.3[1] - m[1], c.3[2] - m[2]];
        *o = (c.0, c.1, [m[0], m[1], m[2], sqrt(d[0] * d[0] + d[1] * d[1] + d[2] * d[2])]);
    }
    (out, n)
}

/// Cajas de los vértices por (nodo, padre, textura), para los rectángulos del contorno completo. El que más tiene de los 698
/// modelos llega a 111. Cada una son 16 B en la arena: los tres números, un 0 y centro y mitades en 1/256.
const MAX_CAJAS: usize = 160;
static mut CAJAS: [([u8; 4], [i16; 6]); MAX_CAJAS] = [([0; 4], [0; 6]); MAX_CAJAS];

/// Las calcula en `CAJAS` con los vértices aún de 28 B, como `esferas`. Devuelve cuántas; 0 si no caben.
unsafe fn cajas(a: &[u8], ntex: usize, nlotes: usize) -> usize {
    let out = unsafe { &mut *(&raw mut CAJAS) };
    let lotes = CABECERA + ntex * 16;
    let clave = |l: usize| {
        let o = lotes + l * 16;
        [rd16(a, o + 12) as u8, rd16(a, o + 14) as u8, rd32(a, o) as u8, 0]
    };
    let mut n = 0;
    for l in 0..nlotes {
        let k = clave(l);
        if out[..n].iter().any(|c| c.0 == k) {
            continue;
        }
        if n == MAX_CAJAS {
            return 0;
        }
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for m in (l..nlotes).filter(|&m| clave(m) == k) {
            let o = lotes + m * 16;
            for v in 0..rd32(a, o + 4) as usize {
                let p = rd32(a, o + 8) as usize + v * 28 + 16;
                for e in 0..3 {
                    let x = f32::from_bits(rd32(a, p + e * 4));
                    (lo[e], hi[e]) = (lo[e].min(x), hi[e].max(x));
                }
            }
        }
        if lo[0] > hi[0] {
            continue;
        }
        let v = core::array::from_fn(|e| if e < 3 {
            ((lo[e] + hi[e]) * 128.0) as i16
        } else {
            ((hi[e - 3] - lo[e - 3]) * 128.0) as i16 + 2 // el redondeo, hacia fuera
        });
        out[n] = (k, v);
        n += 1;
    }
    n
}

/// Las texturas con tres cuartos de sus vértices en el cuello (nodo 0x2E) o lo que cuelga de él: la cara y el pelo. Las tienen 694 de los
/// 698 modelos.
fn de_la_cabeza(a: &[u8], ntex: usize, nlotes: usize) -> u32 {
    let (nn, no) = ((rd32(a, 20) as usize).min(MAX_NODOS), rd32(a, 24) as usize);
    let mut cab = 0u128;
    for k in 0..nn {
        let (id, padre) = (rd32(a, no + k * 32), rd32(a, no + k * 32 + 4) as i32);
        if id == 0x2E || padre >= 0 && cab >> padre & 1 != 0 {
            cab |= 1 << k;
        }
    }
    let mut v = [(0u32, 0u32); 32];
    for l in 0..nlotes {
        let o = CABECERA + ntex * 16 + l * 16;
        if let Some(v) = v.get_mut(rd32(a, o) as usize) {
            let n = rd32(a, o + 4);
            let nodo = rd16(a, o + 12) as usize;
            if nodo < nn && cab >> nodo & 1 != 0 { v.0 += n } else { v.1 += n }
        }
    }
    v.iter().enumerate().filter(|(_, v)| v.0 > 0 && v.0 >= v.1 * 3).fold(0, |m, (t, _)| m | 1 << t)
}

/// Las pasa al final de la arena; (0, 0) si no hay sitio.
unsafe fn guardar_cajas(arena: &mut [u8], usada: &mut usize, n: usize) -> (usize, usize) {
    let at = (*usada + 15) & !15;
    if n == 0 || at + n * 16 > arena.len() {
        if n > 0 {
            crate::registro::linea(&[b"modelo: sin sitio para las cajas del contorno, solo silueta"]);
        }
        return (0, 0);
    }
    for (d, (k, v)) in arena[at..].chunks_exact_mut(16).zip(unsafe { &(&*(&raw const CAJAS))[..n] }) {
        d[..4].copy_from_slice(k);
        for (d, x) in d[4..].chunks_exact_mut(2).zip(v) {
            d.copy_from_slice(&x.to_le_bytes());
        }
    }
    *usada = at + n * 16;
    (at, n)
}

/// Rectángulos del contorno completo de un peleador en este cuadro: el de cada código de textura (graficos/brillo.rs).
#[derive(Clone, Copy)]
pub struct Lineas {
    r: [[f32; 4]; crate::brillo::CODIGOS],
    /// Las casillas de pantalla de cada código, dentro de su rectángulo.
    c: [crate::celshading::Casillas; crate::brillo::CODIGOS],
    usado: u32,
    /// Códigos con texturas de la cabeza y con las demás.
    cabeza: u32,
    cuerpo: u32,
    /// Algo de lo dibujado no trae cajas o es pequeño: solo silueta.
    no: bool,
}

const SIN_CAJA: [f32; 4] = crate::celshading::DETRAS;

impl Lineas {
    pub const fn nuevas() -> Lineas {
        Lineas { r: [SIN_CAJA; crate::brillo::CODIGOS], c: [crate::celshading::Casillas::VACIAS; crate::brillo::CODIGOS], usado: 0, cabeza: 0, cuerpo: 0, no: false }
    }
    fn unir(&mut self, codigo: u8, c: [f32; 4]) {
        let i = codigo as usize % crate::brillo::CODIGOS;
        let r = if self.usado >> i & 1 != 0 { self.r[i] } else { SIN_CAJA };
        self.r[i] = [r[0].min(c[0]), r[1].min(c[1]), r[2].max(c[2]), r[3].max(c[3])];
        self.usado |= 1 << i;
    }
    fn marcar(&mut self, codigo: u8, c: [f32; 4]) {
        self.c[codigo as usize % crate::brillo::CODIGOS].marcar(c);
    }
    /// ¿El código es solo de la cara o del pelo?
    pub fn es_cabeza(&self, codigo: u8) -> bool {
        (self.cabeza & !self.cuerpo) >> (codigo as usize % crate::brillo::CODIGOS) & 1 != 0
    }
    pub fn casillas(&self, codigo: u8) -> &crate::celshading::Casillas {
        &self.c[codigo as usize % crate::brillo::CODIGOS]
    }
    pub fn hay(&self) -> bool {
        self.usado != 0 && !self.no
    }
    /// (código, rectángulo) de los que se ven dentro de `dentro`.
    pub fn rects(&self, dentro: [i32; 4]) -> impl Iterator<Item = (u8, [i32; 4])> + '_ {
        (0..crate::brillo::CODIGOS).filter(|&i| self.usado >> i & 1 != 0)
            .filter_map(move |i| Some((i as u8, crate::celshading::caja_a_rect(self.r[i], dentro)?)))
    }
}

/// Opción "Contorno: Completo" y los rectángulos de cada peleador (main.rs los vacía con `RECT`).
pub static mut CONTORNO_COMPLETO: bool = false;
pub static mut LINEAS: [Lineas; 2] = [Lineas::nuevas(); 2];

/// Opciones del menú "Sombra cel" y "Contorno" (las pone main.rs cada cuadro).
pub static mut CEL: bool = true;
pub static mut CONTORNO: bool = true;
/// Los peleadores dejan en el alfa el peso del brillo de cada textura (graficos/brillo.rs), aunque no haya contorno.
pub static mut BRILLO: bool = false;
/// Peso con que brilla todo el peleador, en lugar del de cada textura (BtlObj_SetColorMode: el bit 6, el movimiento rápido, y el 2, el Kaioken).
pub static mut BRILLO_PLANO: [Option<u8>; 2] = [None; 2];
/// Pesos que usa cada lado en este cuadro.
pub static mut NIVELES: [crate::brillo::Niveles; 2] = [crate::brillo::Niveles::nuevo(); 2];
/// Opción "Diag GE" del menú (main.rs): false = la pose se calcula pero el peleador no se dibuja.
pub static mut DIBUJAR: bool = true;
/// Peleador oculto por su animación (0 = jugador, 1 = rival; main.rs): flag 0x30 de los eventos 0x2000000 / 0x4000000
/// (BtlFx_HandleFlag30Events, src/battle/btl_char_fx_c.c:186; BtlAnim_Play lo limpia), que BtlChars_UpdateObjFlag2
/// (btl_char_mgr.c:639) pasa al bit 2 (visible) del objeto. La pose se calcula igual (nodos de los efectos); sin modelo, sombra ni contorno.
pub static mut OCULTO: [bool; 2] = [false; 2];
/// Peleador dibujado negro y opaco (0 = jugador, 1 = rival; main.rs): `BTL_OBJ_FLAG_COLOR_BLACK` del destello de la
/// transformación (efectos/transformacion.rs, `negro`). Color 0,0,0 con el alfa de la textura (la prueba de alfa
/// sigue recortando) y sin la pasada de sombra: sobre negro no cambia nada.
pub static mut NEGRO: [bool; 2] = [false; 2];
/// Tinte del cuerpo de cada peleador (0 = jugador, 1 = rival; efectos/tinte_cuerpo.rs): los destellos del golpe y de la
/// carga (graficos/destello.rs) y el rojo del Kaioken, que el juego aplica a las paletas. Lo pone main.rs cada cuadro; None = paletas del archivo.
pub static mut TINTE: [Option<crate::tinte_cuerpo::Tinte>; 2] = [None; 2];
/// Dibujo del partner en curso (`Cargado::dibujar_partner`): sus partes encendidas; None = un luchador.
static mut DIBUJO_PARTNER: Option<u32> = None;

/// Paleta de 16 colores a cargar: la del archivo o, con tinte, una copia teñida en la memoria de la lista (cada lista
/// tiene la suya; no se toca la arena del personaje).
unsafe fn paleta_tenida(pal: *const u8, lado: usize) -> *const c_void {
    unsafe {
        let Some(t) = (*(&raw const TINTE))[lado].filter(|_| (*(&raw const DIBUJO_PARTNER)).is_none()) else {
            return pal as *const c_void;
        };
        let m = sys::sceGuGetMemory(64 + 12) as *mut u8; // alineada a 16: sceGuGetMemory da múltiplos de 4
        if m.is_null() {
            return pal as *const c_void;
        }
        let d = m.add(m.align_offset(16)) as *mut u32;
        let o = pal as *const u32;
        for k in 0..16 {
            d.add(k).write(t.aplicar(o.add(k).read_unaligned()));
        }
        d as *const c_void
    }
}
/// Rectángulo de pantalla de cada peleador dibujado este cuadro con el contorno activo (0 = jugador, 1 = rival); main.rs
/// lo vacía al empezar el cuadro y celshading_ge::contorno solo recorre esos trozos.
pub static mut RECT: [Option<[i32; 4]>; 2] = [None; 2];
/// Dirección de la luz de cada peleador (0 = jugador, 1 = rival) en el mundo del port, la `lightDir` de
/// ObjDraw_SetLight (celshading::luz_batalla / luz_fija); la pone main.rs antes de dibujarlos.
pub static mut LUZ: [[f32; 3]; 2] = [[0.0, 0.0, 1.0]; 2];
/// La del partner de las técnicas (graficos/partner.rs; ObjDraw_SetLight con su propio modelo): la de la cámara si su
/// sombra lo pide (flag 0x1000000, los SSJ), si no la de su dueño; la pone main.rs antes de dibujarlo.
pub static mut LUZ_PARTNER: [f32; 3] = [0.0, 0.0, 1.0];
/// Cámara dentro de la caja del cuerpo × 2.2 de cada peleador (BtlObj_UpdateView, battle/btl_obj.c:818, flag
/// BTL_OBJ_FLAG_PASS2): el peleador no escribe color ni profundidad, solo su número en el alfa (stencil), y
/// celshading_ge::contorno tiñe ese trozo con el color de GfxAlphaKey (silueta translúcida con contorno). Lo pone
/// main.rs con la pose del cuadro anterior.
pub static mut CERCA: [bool; 2] = [false; 2];
/// Sombra en el suelo de cada peleador (graficos/sombra_suelo.rs): altura del suelo bajo él y fuerza (0..1, por la
/// altura sobre el suelo). None = sin sombra. La pone main.rs antes de dibujarlos.
pub static mut SUELO: [Option<(f32, f32)>; 2] = [None; 2];
/// Valor que la sombra deja en el stencil (alfa) mientras se dibuja (0 + 1, StencilOperation::Incr): distinto de 0
/// (escenario) y de los números de los peleadores (celshading::alfa_objeto); vuelve a 0 al acabar la sombra.
/// Donde la segunda sombra oscurece más que la primera, la marca pasa a 2.
const MARCA_SOMBRA: i32 = 1;

/// Dónde se dibuja la silueta de la sombra (sombra_suelo::LADO de lado, 4444; `dib` desde 0 de la VRAM, `tex` para
/// leerla) y el cuadro en dibujo (desde 0 de la VRAM) al que se vuelve. La pone main.rs cada cuadro.
#[derive(Clone, Copy)]
pub struct Pagina {
    pub dib: *mut c_void,
    pub tex: *const c_void,
    pub cuadro: *mut c_void,
}
pub static mut PAGINA: Option<Pagina> = None;
/// Dirección en la que se aplasta la silueta (sombra_suelo::direccion): la de las sombras del escenario. La pone main.rs con `SUELO`.
pub static mut SOMBRA_DIR: [f32; 3] = [0.0, 1.0, 0.0];

#[repr(C)]
#[derive(Clone, Copy)]
struct VSombra {
    uv: [f32; 2],
    p: [f32; 3],
}
/// Vértices del suelo de una sombra como mucho (128 triángulos, OBJ_SHADOW_TRI_MAX del juego).
const MAX_V_SOMBRA: usize = 384;
static mut VERTS_SOMBRA: [VSombra; MAX_V_SOMBRA] = [VSombra { uv: [0.0; 2], p: [0.0; 3] }; MAX_V_SOMBRA];
/// Suelo marcado en el stencil por la sombra de cada peleador en este cuadro: vértices (memoria de la lista del GE),
/// número y fuerza.
static mut MARCADO: [Option<(*const VSombra, usize, f32)>; 2] = [None; 2];

/// Matriz del GE desde columnas.
fn matriz(a: &[[f32; 4]; 4]) -> ScePspFMatrix4 {
    let v = |f: [f32; 4]| ScePspFVector4 { x: f[0], y: f[1], z: f[2], w: f[3] };
    ScePspFMatrix4 { x: v(a[0]), y: v(a[1]), z: v(a[2]), w: v(a[3]) }
}

unsafe fn dibujar_suelo(v: *const VSombra, n: usize) {
    unsafe {
        sys::sceGumDrawArray(GuPrimitive::Triangles,
            VertexType::TEXTURE_32BITF | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_3D,
            n as i32, ptr::null_mut(), v as *const c_void);
    }
}

/// El alfa marcado por las sombras de los peleadores vuelve a 0 (lo esperan el contorno y el HUD), sin tocar los números
/// de los peleadores. Lo llama `dibujar` tras la sombra del jugador, y main.rs por si el jugador no se dibujó; sin
/// marcas no hace nada.
pub unsafe fn borrar_marcas() {
    unsafe {
        let m = &mut *(&raw mut MARCADO);
        if m.iter().all(|x| x.is_none()) {
            return;
        }
        sys::sceGumMatrixMode(sys::MatrixMode::Model);
        sys::sceGumPushMatrix();
        sys::sceGumLoadIdentity();
        sys::sceGuDisable(sys::GuState::Texture2D);
        sys::sceGuDisable(sys::GuState::AlphaTest);
        sys::sceGuDisable(sys::GuState::Blend);
        sys::sceGuDisable(sys::GuState::CullFace);
        sys::sceGuDisable(sys::GuState::DepthTest);
        sys::sceGuDepthMask(1);
        sys::sceGuEnable(sys::GuState::StencilTest);
        // las marcas (1 y 2) están por debajo de los números de los peleadores (0x40 y 0x80)
        sys::sceGuStencilFunc(sys::StencilFunc::Equal, 0, 0xc0);
        sys::sceGuStencilOp(sys::StencilOperation::Keep, sys::StencilOperation::Keep, sys::StencilOperation::Zero);
        sys::sceGuPixelMask(0x00ff_ffff);
        for x in m.iter_mut() {
            if let Some((v, n, _)) = x.take() {
                dibujar_suelo(v, n);
            }
        }
        sys::sceGuPixelMask(0xff00_0000);
        sys::sceGuDisable(sys::GuState::StencilTest);
        sys::sceGuDepthMask(0);
        sys::sceGuEnable(sys::GuState::DepthTest);
        sys::sceGumPopMatrix();
    }
}

static mut HUESOS: Align16<[ScePspFMatrix4; MAX_NODOS]> = Align16([ScePspFMatrix4 {
    x: ScePspFVector4 { x: 1.0, y: 0.0, z: 0.0, w: 0.0 },
    y: ScePspFVector4 { x: 0.0, y: 1.0, z: 0.0, w: 0.0 },
    z: ScePspFVector4 { x: 0.0, y: 0.0, z: 1.0, w: 0.0 },
    w: ScePspFVector4 { x: 0.0, y: 0.0, z: 0.0, w: 1.0 },
}; MAX_NODOS]);

/// La pose de cada peleador para el dibujo (0 = jugador, 1 = rival) y cuándo se calculó (graficos/ritmo_pose.rs): con
/// un intervalo, los cuadros de en medio se dibujan con la última sin volver a llamar a `anim::huesos`.
static mut POSE: [Align16<[ScePspFMatrix4; MAX_NODOS]>; 2] = [const { Align16([ScePspFMatrix4 {
    x: ScePspFVector4 { x: 1.0, y: 0.0, z: 0.0, w: 0.0 },
    y: ScePspFVector4 { x: 0.0, y: 1.0, z: 0.0, w: 0.0 },
    z: ScePspFVector4 { x: 0.0, y: 0.0, z: 1.0, w: 0.0 },
    w: ScePspFVector4 { x: 0.0, y: 0.0, z: 0.0, w: 1.0 },
}; MAX_NODOS]) }; 2];
/// Modelo del último cálculo de cada pose (si cambia, se calcula aunque el ritmo diga que no).
static mut POSE_ULT: [Option<usize>; 2] = [None; 2];
/// ¿Se recalcula la pose de cada peleador en este cuadro? Lo pone main.rs una vez por cuadro (ritmo_pose::Pose);
/// true = cada cuadro (por defecto).
pub static mut RECALCULAR: [bool; 2] = [true; 2];

/// Escribe "assets/c<chara><sufijo>" terminado en 0 en `r`.
pub fn ruta_txt(r: &mut [u8; 32], chara: u32, sufijo: &[u8]) -> usize {
    let mut k = 0;
    for &b in b"assets/c" {
        r[k] = b;
        k += 1;
    }
    let mut num = [0u8; 4];
    let mut i = 4;
    let mut v = chara;
    loop {
        i -= 1;
        num[i] = b'0' + (v % 10) as u8;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    for &b in num[i..].iter().chain(sufijo.iter()) {
        r[k] = b;
        k += 1;
    }
    r[k] = 0;
    k
}

/// Ruta "assets/c<chara>_n<n>.bin" terminada en 0.
pub fn ruta(chara: u32, n: u32) -> [u8; 32] {
    let mut r = [0u8; 32];
    let mut k = 0;
    let mut put = |s: &[u8], r: &mut [u8; 32]| {
        for &b in s {
            r[k] = b;
            k += 1;
        }
    };
    put(b"assets/c", &mut r);
    let mut num = [0u8; 4];
    let mut i = 4;
    let mut v = chara;
    loop {
        i -= 1;
        num[i] = b'0' + (v % 10) as u8;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    put(&num[i..], &mut r);
    put(b"_n", &mut r);
    put(&[b'0' + n as u8], &mut r);
    put(b".bin", &mut r);
    r
}

/// La ruta `r` (terminada en ".bin" y 0) con ".bin" cambiado por `sufijo` (que acaba en ".bin"); la misma si no cabe.
pub fn con_sufijo(r: &[u8; 32], sufijo: &[u8]) -> [u8; 32] {
    let mut o = *r;
    let fin = r.iter().position(|&c| c == 0).unwrap_or(32);
    if fin < 4 || fin - 4 + sufijo.len() >= 32 {
        return o;
    }
    o[fin - 4..fin - 4 + sufijo.len()].copy_from_slice(sufijo);
    o[fin - 4 + sufijo.len()] = 0;
    o
}

/// Lotes con sus matrices en un bloque (el modelo con más tiene 131); los que pasen las escriben en cada pasada.
const MAX_BLOQUES: usize = 256;
/// Del peleador que se está dibujando: la dirección de las órdenes con las matrices de cada lote (huesos_ge::ordenes, en la
/// lista del cuadro; 0 = no se ve o no hay) y sus parámetros (vertices16::params). Lo llena `preparar_lotes`.
static mut BLOQUES: [(u32, [f32; 5]); MAX_BLOQUES] = [(0, [0.0; 5]); MAX_BLOQUES];
/// Sus esferas en la pose del cuadro (`esferas_pose`), para la sombra en el suelo y el rectángulo del contorno.
static mut ESF_POSE: [([f32; 3], f32); MAX_ESFERAS * 2] = [([0.0; 3], 0.0); MAX_ESFERAS * 2];
static mut N_ESF_POSE: usize = 0;

/// Pone en el GE las matrices del bloque (BASE + CALL).
#[inline]
unsafe fn llamar(dir: u32) {
    unsafe {
        sys::sceGuSendCommandi(sys::GeCommand::Base, ((dir >> 8) & 0xf0000) as i32);
        sys::sceGuSendCommandi(sys::GeCommand::Call, (dir & 0xffffff) as i32);
    }
}

/// La sombra en el suelo con la malla ligera (menú "Sombra suelo"); false = con todo el modelo.
pub static mut SOMBRA_LIGERA: bool = true;

/// Dónde está la malla ligera del lote de `nv` vértices (desde el primero): tras sus parámetros, en lo que dejó libre
/// `a_16`; delante, su número de vértices (u32, 0 = no cupo; con `sombra_simple::TIRA`, en tira).
fn pos_ligera(nv: usize) -> usize {
    crate::vertices16::pos_params(nv) + crate::vertices16::TAM_PARAMS
}

/// Pone en cada lote su malla ligera hecha con Blender (`<modelo>_suelo.bin`, Scripts/sombras), en vez de `a_ligera`. El archivo se lee en lo libre
/// de la arena tras `usada`, solo durante la carga. `leidos`: lo que mide el modelo. false si no está, no cabe o no es la de este modelo.
#[inline(never)]
unsafe fn suelo_blender(arena: &mut [u8], modelo: &[u8; 32], leidos: usize, usada: usize) -> bool {
    let at = (usada + 15) & !15;
    let r = con_sufijo(modelo, b"_suelo.bin");
    if at >= arena.len() || r == *modelo {
        return false;
    }
    let (a, libre) = arena.split_at_mut(at);
    let n = unsafe {
        let fd = crate::lector::abrir(r.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return false;
        }
        let n = crate::lector::leer(fd, libre.as_mut_ptr() as *mut c_void, libre.len() as u32);
        crate::lector::cerrar(fd);
        n.max(0) as usize
    };
    let (lotes, nlotes) = (CABECERA + rd32(a, 8) as usize * 16, rd32(a, 12) as usize);
    let lote = |a: &[u8], l: usize| (rd32(a, lotes + l * 16 + 4) as usize, rd32(a, lotes + l * 16 + 8) as usize);
    let vale = crate::sombra_simple::Suelo::leer(&libre[..n], nlotes, leidos).filter(|s| (0..nlotes).all(|l| {
        let ((nv, vo), c) = (lote(a, l), s.cuenta(l));
        c == 0 || pos_ligera(nv) + 4 + crate::sombra_simple::bytes(c) <= nv * 28
            && crate::vertices16::params(&a[vo..], nv)[0] == s.escala(l)
    }));
    let Some(s) = vale else {
        crate::registro::linea(&[b"sombra ligera: la de Blender no es de este modelo o no cabe"]);
        return false;
    };
    let mut total = 0;
    for (l, (c, v)) in s.lotes().enumerate() {
        let (nv, vo) = lote(a, l);
        let p = vo + pos_ligera(nv);
        if nv == 0 || p + 4 > vo + nv * 28 {
            continue;
        }
        a[p..p + 4].copy_from_slice(&c.to_le_bytes());
        a[p + 4..p + 4 + v.len()].copy_from_slice(v);
        total += v.len() / crate::sombra_simple::TAM;
    }
    let mut b = [0u8; 24];
    crate::registro::linea(&[b"sombra ligera: de Blender, ", crate::registro::num(total as i64, &mut b), b" vertices"]);
    true
}

/// Prepara la malla ligera de cada lote para la sombra en el suelo (graficos/sombra_simple.rs), tras `a_16`.
fn a_ligera(arena: &mut [u8], tiras: &[u64; 64]) {
    let lotes = CABECERA + rd32(arena, 8) as usize * 16;
    let (mut antes, mut despues) = (0usize, 0usize);
    for l in 0..rd32(arena, 12) as usize {
        let o = lotes + l * 16;
        let (nv, vo) = (rd32(arena, o + 4) as usize, rd32(arena, o + 8) as usize);
        let p = pos_ligera(nv);
        if nv == 0 || p + 4 > nv * 28 {
            continue;
        }
        let tira = l < 4096 && tiras[l / 64] >> (l % 64) & 1 == 1;
        let (v, hueco) = arena[vo..vo + nv * 28].split_at_mut(p);
        let k = crate::vertices16::params(v, nv)[0];
        let n = crate::sombra_simple::simplificar(v, nv, tira, k, &mut hueco[4..]);
        // nada que dibujar no es lo mismo que no caber: un vértice suelto no pinta
        hueco[..4].copy_from_slice(&n.map_or(0, |n| n.max(1) as u32).to_le_bytes());
        antes += nv;
        despues += n.unwrap_or(nv);
    }
    let (mut a, mut d) = ([0u8; 24], [0u8; 24]);
    crate::registro::linea(&[b"sombra ligera: ", crate::registro::num(antes as i64, &mut a), b" -> ",
                             crate::registro::num(despues as i64, &mut d), b" vertices"]);
}

/// Lee el archivo de la sombra en la arena a partir de `desde` (alineado a 16) y lo valida contra el BT3M de la
/// arena: (desplazamiento, tamaño) o (0, 0) si no está, no cabe o no corresponde (mismos lotes y vértices seam).
/// Vértices de los lotes (y de su sombra) a 16 bits en su sitio (graficos/vertices16.rs), tras `a_tiras` y
/// `esferas`, que leen los de 28 B. Un lote de menos de 2 vértices (no dibuja nada) queda con 0 vértices en la tabla
/// del BT3M y en la del BT3S (`Sombra::leer` pide el mismo número).
fn a_16(arena: &mut [u8], sombra: usize, sombra_len: usize) {
    let lotes = CABECERA + rd32(arena, 8) as usize * 16;
    let (mut antes, mut despues) = (0usize, 0usize);
    for l in 0..rd32(arena, 12) as usize {
        let o = lotes + l * 16;
        let (nv, vo) = (rd32(arena, o + 4) as usize, rd32(arena, o + 8) as usize);
        let so = (sombra_len > 0).then(|| sombra + rd32(arena, sombra + 48 + l * 12 + 8) as usize);
        antes += nv * 28 + so.map_or(0, |_| nv * 32);
        match crate::vertices16::base_a_16(&mut arena[vo..], nv) {
            Some(p) => {
                if let Some(so) = so {
                    crate::vertices16::sombra_a_16(&mut arena[so..], nv, p[0]);
                }
                despues += nv * crate::vertices16::TAM_BASE + so.map_or(0, |_| nv * crate::vertices16::TAM_SOMBRA);
            }
            None => {
                arena[o + 4..o + 8].copy_from_slice(&0u32.to_le_bytes());
                if sombra_len > 0 {
                    let at = sombra + 48 + l * 12 + 4;
                    arena[at..at + 4].copy_from_slice(&0u32.to_le_bytes());
                }
            }
        }
    }
    let (mut a, mut d) = ([0u8; 24], [0u8; 24]);
    crate::registro::linea(&[b"vertices 16 bits: ", crate::registro::num(antes as i64, &mut a), b" -> ",
                             crate::registro::num(despues as i64, &mut d), b" bytes"]);
}

/// Matriz de hueso por la escala `k` de la posición del lote (M · S(k): la piel de `k·q` da la posición original).
fn escalada(m: &ScePspFMatrix4, k: f32) -> ScePspFMatrix4 {
    let e = |v: &ScePspFVector4| ScePspFVector4 { x: v.x * k, y: v.y * k, z: v.z * k, w: v.w * k };
    ScePspFMatrix4 { x: e(&m.x), y: e(&m.y), z: e(&m.z), w: m.w }
}

/// Bytes de cada personaje en `labios.bin` (export_psp_labios.py).
const TAM_LABIOS: usize = 384;

/// Pistas de labios del segundo idioma de voces (BtlObj_BindTables con gSaveData->flags & 1), en vez de las del
/// `_boca.bin`, que son del primero: detrás de lo usado de la arena. Sin el archivo se quedan las del primero.
unsafe fn labios_segundo(modelo: &[u8; 32], arena: &mut [u8], b: &mut Boca, usada: &mut usize) {
    if &modelo[..8] != b"assets/c" {
        return;
    }
    let c = modelo[8..].iter().take_while(|x| x.is_ascii_digit()).fold(0usize, |n, &x| n * 10 + (x - b'0') as usize);
    let at = (*usada + 15) & !15;
    if at + TAM_LABIOS > arena.len() {
        return;
    }
    let mut cab = [0u8; 16];
    let ok = unsafe {
        crate::leer_trozo(b"assets/labios.bin\0", 0, &mut cab)
            && &cab[..4] == b"BT3L" && rd32(&cab, 4) == 1 && c < rd32(&cab, 8) as usize
            && rd32(&cab, 12) as usize == TAM_LABIOS
            && crate::leer_trozo(b"assets/labios.bin\0", 16 + c * TAM_LABIOS, &mut arena[at..at + TAM_LABIOS])
    };
    if !ok || arena[at..at + b.labios.len()].iter().map(|&n| n as usize).sum::<usize>() * 4 + 16 > TAM_LABIOS {
        return;
    }
    let mut o = at + 16;
    for (i, l) in b.labios.iter_mut().enumerate() {
        let n = arena[at + i] as usize;
        *l = (o, n);
        o += n * 4;
    }
    *usada = at + TAM_LABIOS;
}

/// Lo de `assets/formas.bin` (export_psp_formas.py) del modelo de la ruta `assets/c<N>_n<T>.bin`: pone la pista de labios de
/// la voz de la transformación y devuelve la altura del cuerpo en el mundo del port (BtlCharApi_GetHeight, cabecera del
/// modelo +0x18). None sin el archivo: vale la altura del BT3M, la del vértice más alto.
unsafe fn datos_forma(modelo: &[u8; 32], b: &mut Boca) -> Option<f32> {
    const TAM: usize = 160;
    let (c, t) = chara_traje(modelo)?;
    let (mut cab, mut d) = ([0u8; 16], [0u8; TAM]);
    let ok = unsafe {
        crate::leer_trozo(b"assets/formas.bin\0", 0, &mut cab)
            && &cab[..4] == b"BT3H" && rd32(&cab, 4) == 1 && c < rd32(&cab, 8) as usize && rd32(&cab, 12) as usize == TAM
            && crate::leer_trozo(b"assets/formas.bin\0", 16 + c * TAM, &mut d)
    };
    if !ok || t >= 8 {
        return None;
    }
    let n = rd32(&d, 32) as usize;
    if n <= b.labio_forma.0.len() {
        for i in 0..n {
            b.labio_forma.0[i] = (rd16(&d, 36 + i * 4) as u16, rd16(&d, 38 + i * 4) != 0);
        }
        b.labio_forma.1 = n;
    }
    let h = f32::from_bits(rd32(&d, t * 4));
    (h > 0.0).then_some(h * 0.1)
}

/// Pesos del brillo del modelo (assets/brillos.bin, export_psp_brillos.py); todos 0 sin el archivo o si no es un personaje.
unsafe fn datos_brillo(modelo: &[u8; 32]) -> [u8; crate::brillo::TEX] {
    const TAM: usize = crate::brillo::TEX;
    let (mut cab, mut d) = ([0u8; 16], [0u8; TAM]);
    let Some((c, t)) = chara_traje(modelo) else { return d };
    let ok = unsafe {
        crate::leer_trozo(b"assets/brillos.bin\0", 0, &mut cab)
            && &cab[..4] == b"BT3G" && rd32(&cab, 4) == 1 && c < rd32(&cab, 8) as usize && rd32(&cab, 12) as usize == TAM
            && t < 8 && crate::leer_trozo(b"assets/brillos.bin\0", 16 + (c * 8 + t) * TAM, &mut d)
    };
    if ok { d } else { [0; TAM] }
}

/// Casilla de cada textura (assets/casillas.bin, export_psp_casillas.py). Sin el archivo o si no es un personaje, una por
/// textura: es lo que hacen casi todos los modelos.
unsafe fn datos_casillas(modelo: &[u8; 32]) -> [u8; crate::brillo::TEX] {
    const TAM: usize = crate::brillo::TEX;
    let sin = core::array::from_fn(|i| i as u8);
    let (mut cab, mut d) = ([0u8; 16], [0u8; TAM]);
    let Some((c, t)) = chara_traje(modelo) else { return sin };
    let ok = unsafe {
        crate::leer_trozo(b"assets/casillas.bin\0", 0, &mut cab)
            && &cab[..4] == b"BT3N" && rd32(&cab, 4) == 1 && c < rd32(&cab, 8) as usize && rd32(&cab, 12) as usize == TAM
            && t < 8 && crate::leer_trozo(b"assets/casillas.bin\0", 16 + (c * 8 + t) * TAM, &mut d)
    };
    if ok { d } else { sin }
}

/// Personaje y traje de la ruta `assets/c<N>_n<T>.bin`.
fn chara_traje(modelo: &[u8; 32]) -> Option<(usize, usize)> {
    if &modelo[..8] != b"assets/c" {
        return None;
    }
    let num = |o: usize| modelo[o..].iter().take_while(|x| x.is_ascii_digit()).fold((0usize, 0usize),
        |(n, k), &x| (n * 10 + (x - b'0') as usize, k + 1));
    let (c, k) = num(8);
    if modelo.get(8 + k..10 + k) != Some(&b"_n"[..]) {
        return None;
    }
    let (t, _) = num(10 + k);
    Some((c, t))
}

/// Lee la cara animada en la arena a partir de `*usada` y lo adelanta. Las mallas se leen de una en una y se pasan a 16
/// bits (vertices16.rs) sin dejar hueco: en la arena ocupan la mitad que en el archivo. La forma que no cabe se queda sin
/// malla (se ve la boca del modelo).
unsafe fn cargar_boca(ai: usize, modelo: &[u8; 32], usada: &mut usize) -> Boca {
    let mut b = BOCA0;
    unsafe {
        let r = con_sufijo(modelo, b"_boca.bin");
        let fd = crate::lector::abrir(r.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return b;
        }
        let arena = arena_de(ai);
        let (ntex, nlotes) = (rd32(arena, 8) as usize, rd32(arena, 12) as usize);
        let ini = (*usada + 15) & !15;
        let leer = |a: &mut [u8]| crate::lector::leer(fd, a.as_mut_ptr() as *mut c_void, a.len() as u32) == a.len() as i32;
        let mut cab = [0u8; 0xC0];
        'todo: {
            if !leer(&mut cab) || &cab[..4] != b"BT3B" || rd32(&cab, 4) != 1 {
                break 'todo;
            }
            let fin = rd32(&cab, 0x1C) as usize;
            if fin < 0xC0 || fin % 16 != 0 || ini + fin > arena.len() {
                break 'todo;
            }
            arena[ini..ini + 0xC0].copy_from_slice(&cab);
            if fin > 0xC0 && !leer(&mut arena[ini + 0xC0..ini + fin]) {
                break 'todo;
            }
            (b.leida, b.hueso, b.hueso_b) = (true, rd32(&cab, 8) != 0, rd32(&cab, 8) & 0x40_0000 != 0);
            for (i, l) in b.labios.iter_mut().enumerate() {
                let (o, m) = (rd32(&cab, 0x40 + i * 8) as usize, rd32(&cab, 0x44 + i * 8) as usize);
                if m <= fin / 4 && o + m * 4 <= fin {
                    *l = (ini + o, m);
                }
            }
            let (w, h) = (rd16(&cab, 0x10) as usize, rd16(&cab, 0x12) as usize);
            let cara = rd32(&cab, 0xC) as usize;
            if cara < ntex
                && (w, h) == (rd16(arena, CABECERA + cara * 16) as usize, rd16(arena, CABECERA + cara * 16 + 2) as usize)
            {
                b.cara = cara;
                b.swz = crate::estado_ge::reordenable(w, h, 4);
                for i in 0..6 {
                    let o = rd32(&cab, 0x90 + i * 4) as usize;
                    if o >= 0xC0 && o % 16 == 0 && o + 64 + w * h / 2 <= fin {
                        b.tex[i] = ini + o;
                        if b.swz {
                            let px = ini + o + 64;
                            crate::estado_ge::reordenar(&mut arena[px..px + w * h / 2], w / 2, h,
                                &mut *(&raw mut BANDA_SWZ));
                        }
                    }
                }
            }
            *usada = ini + fin;
            labios_segundo(modelo, arena, &mut b, usada);
            let (nl, nb) = (rd32(&cab, 0x20) as usize, rd32(&cab, 0x24) as usize);
            if nl == 0 || nl > 4 || nb > 8 {
                break 'todo;
            }
            for i in 0..nl {
                b.lotes[i] = rd32(&cab, 0x30 + i * 4) as usize;
                if b.lotes[i] >= nlotes {
                    break 'todo;
                }
            }
            b.nlotes = nl;
            for j in 0..nb {
                let at = (*usada + 15) & !15;
                let mut nv = [0u8; 16];
                if !leer(&mut nv) {
                    break;
                }
                let nv: [usize; 4] = core::array::from_fn(|i| rd32(&nv, i * 4) as usize);
                let bytes = nv.iter().fold(0usize, |s, &n| s.saturating_add(n.saturating_mul(60)));
                if bytes > arena.len() {
                    break;
                }
                let total = (bytes + 15) & !15;
                if at + total > arena.len() || !leer(&mut arena[at..at + total]) {
                    crate::registro::linea(&[b"boca: no caben todas las formas"]);
                    break;
                }
                let (mut de, mut a, mut m) = (at, at, [(0u32, 0u32, 0u32); 4]);
                for i in 0..nl {
                    let n = nv[i];
                    let (vb, vs) = (de, de + n * 28);
                    de += n * 60;
                    let Some(p) = crate::vertices16::base_a_16(&mut arena[vb..], n) else { continue };
                    crate::vertices16::sombra_a_16(&mut arena[vs..], n, p[0]);
                    let lb = crate::vertices16::pos_params(n) + crate::vertices16::TAM_PARAMS;
                    let ls = n * crate::vertices16::TAM_SOMBRA;
                    let so = (a + lb + 3) & !3;
                    if so + ls > de {
                        continue;
                    }
                    arena.copy_within(vb..vb + lb, a);
                    arena.copy_within(vs..vs + ls, so);
                    m[i] = (n as u32, a as u32, so as u32);
                    a = (so + ls + 3) & !3;
                }
                *usada = a;
                for f in (0..8).filter(|f| cab[0x28 + f] as usize == j) {
                    b.formas[f] = m;
                    b.hay |= 1 << f;
                }
            }
        }
        crate::lector::cerrar(fd);
    }
    b
}

/// Como mucho hasta el byte `tope` de la arena.
unsafe fn cargar_sombra(ai: usize, modelo: &[u8; 32], desde: usize, tope: usize) -> (usize, usize) {
    unsafe {
        let arena = &mut arena_de(ai)[..tope];
        let off = (desde + 15) & !15;
        if off >= arena.len() {
            return (0, 0);
        }
        let r = con_sufijo(modelo, b"_sombra.bin");
        let fd = crate::lector::abrir(r.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return (0, 0);
        }
        let leidos = crate::lector::leer(fd, arena.as_mut_ptr().add(off) as *mut c_void, (arena.len() - off) as u32);
        // un archivo más grande que lo que queda no cabe entero: se descarta
        let mut sobra = 0u8;
        let mas = crate::lector::leer(fd, &mut sobra as *mut u8 as *mut c_void, 1);
        crate::lector::cerrar(fd);
        if leidos <= 0 || mas > 0 {
            if mas > 0 {
                crate::registro::linea(&[b"sombra: no cabe en la arena"]);
            }
            return (0, 0);
        }
        let (a, s) = arena.split_at_mut(off);
        let s = &mut s[..leidos as usize];
        let ntex = rd32(a, 8) as usize;
        let lotes = CABECERA + ntex * 16;
        let nseam = if rd32(a, 4) == 3 { rd32(a, 0x24) as usize } else { 0 };
        let nv = |i: usize| rd32(a, lotes + i * 16 + 4) as usize;
        if crate::celshading::Sombra::leer(s, rd32(a, 12) as usize, &nv, nseam).is_none() {
            crate::registro::linea(&[b"sombra: no corresponde al modelo"]);
            return (0, 0);
        }
        crate::celshading::preparar(s, rd32(a, 12) as usize);
        (off, leidos as usize)
    }
}

/// Comprueba la cabecera, los nodos, las texturas y los lotes de un BT3M v2 leído (`n` bytes).
fn validar(a: &[u8], n: usize) -> Result<(), &'static [u8]> {
    let ntex = rd32(a, 8) as usize;
    let nlotes = rd32(a, 12) as usize;
    let nnodos = rd32(a, 20) as usize;
    let no = rd32(a, 24) as usize;
    if ntex > 256 || nlotes > 4096 || nnodos > MAX_NODOS {
        return Err(b"cabecera: demasiadas texturas, lotes o nodos");
    }
    if CABECERA + (ntex + nlotes) * 16 > n || no + nnodos * 32 > n {
        return Err(b"tablas fuera del archivo");
    }
    for k in 0..nnodos {
        let padre = rd32(a, no + k * 32 + 4) as i32;
        if padre >= k as i32 {
            return Err(b"nodo con padre posterior");
        }
    }
    for t in 0..ntex {
        let o = CABECERA + t * 16;
        let (w, h) = (rd16(a, o) as usize, rd16(a, o + 2) as usize);
        let (pal, px) = (rd32(a, o + 4) as usize, rd32(a, o + 8) as usize);
        if w == 0 || h == 0 || w > 512 || h > 512 || pal % 16 != 0 || px % 16 != 0 || pal + 64 > n || px + w * h / 2 > n {
            return Err(b"textura fuera del archivo");
        }
    }
    let lotes = CABECERA + ntex * 16;
    for l in 0..nlotes {
        let o = lotes + l * 16;
        let (t, nv, vo) = (rd32(a, o) as usize, rd32(a, o + 4) as usize, rd32(a, o + 8) as usize);
        // vértice: 2 pesos f32 + uv f32 + posición f32 = 28 bytes
        if t >= ntex || vo % 4 != 0 || vo + nv * 28 > n || rd16(a, o + 12) as usize >= MAX_NODOS
            || rd16(a, o + 14) as usize >= MAX_NODOS {
            return Err(b"lote fuera del archivo");
        }
    }
    // versión 3: sección seam (export_psp_model.py): vértices de 32 B, triángulos u16[3], textura alineada a 16
    if rd32(a, 4) == 3 {
        let (nv, nt, so) = (rd32(a, 0x24) as usize, rd32(a, 0x28) as usize, rd32(a, 0x2C) as usize);
        let it = so + nv * crate::seam::TAM_V;
        let to = (it + nt * 6 + 15) & !15;
        if nv == 0 || nv > crate::seam::MAX_V || so % 16 != 0 || to + 4 > n || rd32(a, to) as usize >= ntex {
            return Err(b"seam fuera del archivo");
        }
        for k in 0..nv {
            let b = so + k * crate::seam::TAM_V;
            if rd16(a, b) as usize >= nnodos || rd16(a, b + 2) as usize >= nnodos {
                return Err(b"seam: nodo fuera");
            }
        }
        if (0..nt * 3).any(|i| rd16(a, it + i * 2) as usize >= nv) {
            return Err(b"seam: indice fuera");
        }
    }
    Ok(())
}

/// Lee el archivo del personaje en la arena del jugador (reemplaza al anterior). None si no existe o no es BT3M.
pub unsafe fn cargar(chara: u32, n: u32) -> Option<Cargado> {
    unsafe { cargar_en(0, &ruta(chara, n)) }
}

/// Como `cargar`, en la arena del rival.
pub unsafe fn cargar_rival(chara: u32, n: u32) -> Option<Cargado> {
    unsafe { cargar_en(1, &ruta(chara, n)) }
}

/// El partner de una técnica (graficos/partner.rs) en su arena: el BT3M de la ruta `r` con su sombra y su cara si
/// están (`con_sufijo`). None si no existe o no es válido.
pub unsafe fn cargar_partner(r: &[u8; 32]) -> Option<Cargado> {
    unsafe { cargar_en(AI_PARTNER, r) }
}

/// El objeto de una técnica (graficos/objetos_tec.rs) en la arena del luchador `lado`.
pub unsafe fn cargar_objeto(lado: usize, r: &[u8; 32]) -> Option<Cargado> {
    unsafe { cargar_en(AI_OBJETO + lado.min(1), r) }
}

/// El modelo de un ki blast (`cual`: 0 el objeto, 1 la bomba). Se carga después del objeto de su técnica.
pub unsafe fn cargar_kb(lado: usize, cual: usize, r: &[u8; 32]) -> Option<Cargado> {
    unsafe { cargar_en(AI_KB + lado.min(1) * 2 + cual.min(1), r) }
}

/// Pasa el modelo cargado en `trabajo` (con su sombra y su cara, `boca_ini`..`usada`) a `destino` sin los huecos
/// (celshading.rs `compactar`) y ajusta sus desplazamientos. Si no cabe se queda sin la cara y luego sin la sombra; false
/// si ni así.
unsafe fn compactar(trabajo: &mut [u8], ai: usize, sombra: &mut (usize, usize), boca: &mut Boca, boca_ini: usize,
                    usada: &mut usize) -> bool {
    use crate::celshading::compactar as c;
    let largo = trabajo.len();
    unsafe { soltar_aparte(ai) };
    let mut destino = unsafe { arena_de(ai) };
    // la lista de trozos, en el final libre de la zona de trabajo
    let (a, libre) = trabajo.split_at_mut(((*usada + 15) & !15).min(largo));
    let lista = unsafe { libre.align_to_mut::<c::Tramo>().1 };
    let mut fin_boca = *usada;
    let (n, total) = loop {
        match c::tramos(a, sombra.0, sombra.1, (boca_ini, fin_boca), lista) {
            Some((n, total)) if total <= destino.len() => break (n, total),
            Some((n, total)) if let Some(d) = unsafe { pedir_aparte(ai, total) } => {
                destino = d;
                let (mut b, mut l) = ([0u8; 24], [0u8; 24]);
                crate::registro::linea(&[b"modelo: en un bloque aparte, KB ", crate::registro::num(total as i64 / 1024, &mut b), b", libres ",
                    crate::registro::num(unsafe { sys::sceKernelTotalFreeMemSize() } as i64 / 1024, &mut l)]);
                break (n, total);
            }
            _ if fin_boca > boca_ini => {
                crate::registro::linea(&[b"modelo: no cabe en su arena, sin la cara"]);
                (*boca, fin_boca) = (BOCA0, boca_ini);
            }
            _ if sombra.1 > 0 => {
                crate::registro::linea(&[b"modelo: no cabe en su arena, sin la sombra"]);
                *sombra = (0, 0);
            }
            _ => {
                crate::registro::linea(&[b"modelo: no cabe en su arena"]);
                return false;
            }
        }
    };
    let t = &lista[..n];
    c::reescribir(a, sombra.0, sombra.1, t);
    c::copiar(a, destino, t);
    if sombra.1 > 0 {
        let s = c::nuevo(t, sombra.0);
        *sombra = (s, c::nuevo(t, (sombra.0 + sombra.1 + 15) & !15) - s);
    }
    // la cara va en un solo trozo
    let b = c::nuevo(t, boca_ini);
    let mover = |x: &mut usize| *x = if *x >= boca_ini { *x - boca_ini + b } else { 0 };
    boca.tex.iter_mut().for_each(mover);
    boca.labios.iter_mut().for_each(|l| mover(&mut l.0));
    for m in boca.formas.iter_mut().flatten().filter(|m| m.0 > 0) {
        (m.1, m.2) = ((m.1 as usize - boca_ini + b) as u32, (m.2 as usize - boca_ini + b) as u32);
    }
    *usada = total;
    true
}

/// What `trabajar` leaves in the arena it worked in.
struct Trabajo {
    ruta: [u8; 32],
    en: usize,
    /// `USO_PARTNER` when it was done: another one, and it isn't there any more.
    uso: u32,
    usada: usize,
    sombra: usize,
    sombra_len: usize,
    tiras: [u64; 64],
    esferas: [(u16, u16, [f32; 4]); MAX_ESFERAS],
    nesferas: usize,
    cabeza: u32,
    ncajas: usize,
    swz: [u64; 4],
    boca: Boca,
    boca_ini: usize,
}

/// The model built ahead by the reading thread (`preparar`), and whether it's at it now.
static mut PREPARADO: Option<Trabajo> = None;
static PREPARANDO: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// Reads the model `r` with its shadow and its face to the arena `en` and gets them ready for the GE: strips, 16 bit vertices, the light
/// shadow, swizzled textures. It takes a quarter of a second for a fighter.
#[inline(never)]
unsafe fn trabajar(en: usize, r: &[u8; 32], tope: usize) -> Option<Trabajo> {
    unsafe {
        let fd = crate::lector::abrir(r.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return None;
        }
        if en == AI_PARTNER {
            USO_PARTNER = (*(&raw const USO_PARTNER)).wrapping_add(1);
        }
        let arena = arena_de(en);
        let leidos = crate::lector::leer(fd, arena.as_mut_ptr() as *mut c_void, tope as u32);
        crate::lector::cerrar(fd);
        if leidos < 48 || &arena[0..4] != b"BT3M" || !(2..=3).contains(&rd32(arena, 4)) {
            return None;
        }
        let mut usada = leidos as usize;
        sys::sceKernelDcacheWritebackAll();
        // todo lo que el GE va a leer tiene que estar dentro de lo leído: con un desplazamiento fuera de la arena el GE
        // lee memoria cualquiera y la PSP se cuelga o se apaga (no hay pánico de Rust que lo avise)
        if let Err(motivo) = validar(arena, leidos as usize) {
            crate::registro::linea(&[b"modelo invalido: ", motivo]);
            return None;
        }
        let (sombra, sombra_len) = cargar_sombra(en, r, leidos as usize, tope);
        if sombra_len > 0 {
            usada = sombra + sombra_len;
        }
        let tiras = a_tiras(arena_de(en), usada, sombra, sombra_len);
        sys::sceKernelDcacheWritebackAll();
        let arena = arena_de(en);
        let (esferas, nesferas) = esferas(arena, rd32(arena, 8) as usize, rd32(arena, 12) as usize);
        let cabeza = de_la_cabeza(arena, rd32(arena, 8) as usize, rd32(arena, 12) as usize);
        let ncajas = cajas(arena, rd32(arena, 8) as usize, rd32(arena, 12) as usize);
        a_16(arena, sombra, sombra_len);
        if !suelo_blender(&mut arena[..tope], r, leidos as usize, usada) {
            a_ligera(arena, &tiras);
        }
        let swz = a_swizzle(arena);
        let boca_ini = (usada + 15) & !15;
        let boca = cargar_boca(en, r, &mut usada);
        Some(Trabajo { ruta: *r, en, uso: USO_PARTNER, usada, sombra, sombra_len, tiras, esferas, nesferas, cabeza, ncajas, swz, boca, boca_ini })
    }
}

/// The block for `AI_OBRA`, only with plenty of memory (the consoles with 64 MB). In the main thread, before `preparar`.
pub unsafe fn pedir_obra() -> bool {
    unsafe {
        soltar_obra();
        if (sys::sceKernelMaxFreeMemSize() as usize) < MODELO_MAX + 4 * 1024 * 1024 {
            return false;
        }
        let uid = sys::sceKernelAllocPartitionMemory(sys::SceSysMemPartitionId::SceKernelPrimaryUserPartition, b"obra\0".as_ptr(),
            sys::SceSysMemBlockTypes::High, (MODELO_MAX + 64) as u32, core::ptr::null_mut());
        if uid.0 >= 0 {
            OBRA = (uid.0, (sys::sceKernelGetBlockHeadAddr(uid) as usize + 63) & !63);
        }
        uid.0 >= 0
    }
}

/// Once its model is in its place, or nobody has come for it.
pub unsafe fn soltar_obra() {
    unsafe {
        while PREPARANDO.load(core::sync::atomic::Ordering::SeqCst) {
            sys::sceKernelDelayThread(500);
        }
        if OBRA.0 >= 0 {
            sys::sceKernelFreePartitionMemory(sys::SceUid(OBRA.0));
            OBRA = (-1, 0);
            PREPARADO = None;
        }
    }
}

/// In the reading thread, with the files of the form in memory (datos/lector.rs): the slow part of `cargar` for the fighter's model that is
/// about to be asked for; true if it's done. It works in the partner's arena, so there can't be one on the screen, or in the block of `pedir_obra`.
pub unsafe fn preparar(chara: u32, n: u32) -> bool {
    use core::sync::atomic::Ordering::SeqCst;
    unsafe {
        PREPARANDO.store(true, SeqCst);
        PREPARADO = trabajar(if OBRA.0 >= 0 { AI_OBRA } else { AI_PARTNER }, &ruta(chara, n), MODELO_MAX);
        let bien = (*(&raw const PREPARADO)).is_some();
        PREPARANDO.store(false, SeqCst);
        bien
    }
}

/// Un luchador (`ai` 0 y 1) se carga en la arena del partner y lo que se usa de él pasa a la suya (`compactar`); el partner
/// y los objetos se quedan donde se leen. Quien llama espera antes al GE.
unsafe fn cargar_en(ai: usize, r: &[u8; 32]) -> Option<Cargado> {
    unsafe {
        while PREPARANDO.load(core::sync::atomic::Ordering::SeqCst) {
            sys::sceKernelDelayThread(500); // the thread is using the arena and the boxes
        }
        let usada = if ai == AI_PARTNER {
            &raw mut ARENA_USADA_PARTNER
        } else if ai >= AI_OBJETO {
            &raw mut ARENA_USADA_OBJETO[(ai - AI_OBJETO).min(5)]
        } else if ai == 1 {
            &raw mut ARENA_USADA_RIVAL
        } else {
            &raw mut ARENA_USADA
        };
        let luchador = ai < AI_PARTNER;
        let en = if luchador { AI_PARTNER } else { ai };
        let hecho = (*(&raw mut PREPARADO)).take().filter(|t| luchador && t.ruta == *r && (t.en == AI_OBRA || t.uso == USO_PARTNER));
        let listo = if hecho.is_some() {
            hecho
        } else {
            let tope = if luchador { MODELO_MAX } else { arena_de(en).len() };
            trabajar(en, r, tope)
        };
        crate::registro::crono(b"m:build");
        let Some(Trabajo { en, usada: u, mut sombra, mut sombra_len, tiras, esferas: esf, nesferas: nesf, cabeza, ncajas, swz, mut boca, boca_ini, .. }) = listo else {
            *usada = 0;
            return None;
        };
        *usada = u;
        if luchador {
            let mut s = (sombra, sombra_len);
            if !compactar(arena_de(en), ai, &mut s, &mut boca, boca_ini, &mut *usada) {
                *usada = 0;
                return None;
            }
            (sombra, sombra_len) = s;
            if en == AI_OBRA {
                soltar_obra();
            }
        }
        let nnodos = (rd32(arena_de(ai), 20) as usize).min(MAX_NODOS);
        crate::registro::crono(b"m:pack");
        let altura = datos_forma(r, &mut boca);
        let arena = arena_de(ai);
        let cajas = guardar_cajas(arena, &mut *usada, ncajas);
        let brillo = datos_brillo(r);
        let texturas = crate::brillo::Texturas::nuevas(&datos_casillas(r), &brillo, rd32(arena, 8) as usize);
        sys::sceKernelDcacheWritebackAll();
        let no = rd32(arena, 24) as usize;
        let f = |o: usize| f32::from_bits(rd32(arena, o));
        let nodos = core::array::from_fn(|k| {
            if k < nnodos {
                let o = no + k * 32;
                Nodo {
                    id: rd32(arena, o),
                    padre: rd32(arena, o + 4) as i32,
                    reposo: [f(o + 8), f(o + 12), f(o + 16)],
                    origen: [f(o + 20), f(o + 24), f(o + 28)],
                }
            } else {
                Nodo { id: 0, padre: -1, reposo: [0.0; 3], origen: [0.0; 3] }
            }
        });
        Some(Cargado {
            base: arena.as_ptr(),
            largo: arena.len(),
            ntex: rd32(arena, 8) as usize,
            nlotes: rd32(arena, 12) as usize,
            altura: altura.unwrap_or(f32::from_bits(rd32(arena, 16))),
            escala: f32::from_bits(rd32(arena, 28)),
            cuerpo_24: f32::from_bits(rd32(arena, 32)),
            nodos,
            nnodos,
            clase: 0,
            sombra,
            sombra_len,
            esferas: esf,
            nesferas: nesf,
            tiras,
            swz,
            boca,
            brillo,
            texturas,
            cajas,
            cabeza,
        })
    }
}

impl Cargado {
    /// Hay sombra cel (c<N>_n<T>_sombra.bin) y cara (c<N>_n<T>_boca.bin) cargadas.
    pub fn tiene_sombra_boca(&self) -> (bool, bool) {
        (self.sombra_len > 0, self.boca.leida)
    }
    /// Prepara la cara de `lado` para este modelo (animacion/cara.rs).
    pub fn poner_cara(&self, lado: usize) {
        let c = crate::cara::cara(lado);
        c.vaciar();
        (c.activa, c.hueso, c.hueso_b) = (self.boca.leida, self.boca.hueso, self.boca.hueso_b);
        c.mallas = self.boca.hay;
    }
    /// La clave `i` de la pista de labios de la frase `n`: (fotograma, habla).
    pub fn labio(&self, n: usize, i: usize) -> Option<(f32, bool)> {
        if n == crate::cara::FRASE_FORMA {
            let (t, m) = &self.boca.labio_forma;
            return t[..*m].get(i).map(|k| (k.0 as f32, k.1));
        }
        let (o, m) = *self.boca.labios.get(n)?;
        (i < m).then(|| (rd16(self.bytes(), o + i * 4) as f32, rd16(self.bytes(), o + i * 4 + 2) != 0))
    }
    /// Malla del lote `l` con la boca `forma`: (vértices, base, sombra), None = la del modelo.
    fn malla_boca(&self, l: usize, forma: Option<usize>) -> Option<(usize, usize, usize)> {
        let f = forma.filter(|&f| self.boca.hay >> f & 1 != 0)?;
        let i = self.boca.lotes[..self.boca.nlotes].iter().position(|&x| x == l)?;
        let (n, b, s) = self.boca.formas[f][i];
        Some((n as usize, b as usize, s as usize))
    }

    /// Reposo de cada nodo por su id (BobjBone.rest, coordenadas del juego, tal cual del exportador): el esqueleto de
    /// origen o de destino de `retarget::adaptar`. Ids sin nodo en el modelo: None (BtlObj_FindBound nulo).
    pub fn reposos(&self) -> [Option<[f32; 3]>; crate::retarget::NODOS] {
        let mut r = [None; crate::retarget::NODOS];
        for n in self.nodos.iter().take(self.nnodos) {
            if (n.id as usize) < crate::retarget::NODOS && r[n.id as usize].is_none() {
                r[n.id as usize] = Some(n.reposo);
            }
        }
        r
    }

    /// ¿El lote `l` es una tira (`a_tiras`)?
    fn es_tira(&self, l: usize) -> bool {
        l < 4096 && self.tiras[l / 64] >> (l % 64) & 1 == 1
    }

    /// Indicador de swizzle de `sceGuTexMode` para la textura `t` (`a_swizzle`).
    fn swizzle(&self, t: usize) -> i32 {
        (t < 256 && self.swz[t / 64] >> (t % 64) & 1 == 1) as i32
    }

    /// Escala del modelo (cabecera del BT3M +0x1C).
    pub fn escala(&self) -> f32 {
        self.escala
    }

    fn bytes(&self) -> &[u8] {
        unsafe { core::slice::from_raw_parts(self.base, self.largo) }
    }

    /// La sombra validada, si hay y la opción está activa.
    /// El BT3S pide la luz de la cámara en batalla (`Sombra::luz_camara`); false sin sombra.
    pub fn luz_camara(&self) -> bool {
        self.sombra().is_some_and(|s| s.luz_camara())
    }

    fn sombra(&self) -> Option<crate::celshading::Sombra<'_>> {
        if !unsafe { CEL } || self.sombra_len == 0 {
            return None;
        }
        let b = self.bytes();
        let ntex = rd32(b, 8) as usize;
        let lotes = CABECERA + ntex * 16;
        let nseam = if rd32(b, 4) == 3 { rd32(b, 0x24) as usize } else { 0 };
        let nv = |i: usize| rd32(b, lotes + i * 16 + 4) as usize;
        crate::celshading::Sombra::leer(&b[self.sombra..self.sombra + self.sombra_len], self.nlotes, &nv, nseam)
    }

    /// Estado del GE de la pasada de la sombra (ObjDraw_SetLight, contexto 2 del GS): rampa T8 con el mapeo de
    /// entorno de la luz 0 (u = (1 + N.(-L)) / 2: la luz va negada, Mtx_MakeNormalLight), resta Cd - Cs (ALPHA
    /// 0x8000000062), sin escribir profundidad ni alfa (FRAME2 con máscara 0xFF000000), misma prueba de profundidad.
    unsafe fn sombra_inicio(&self, s: &crate::celshading::Sombra<'_>, lado: usize) {
        unsafe {
            let partner = (*(&raw const DIBUJO_PARTNER)).is_some();
            let l = if partner { *(&raw const LUZ_PARTNER) } else { (*(&raw const LUZ))[lado] };
            let neg = ScePspFVector3 { x: -l[0], y: -l[1], z: -l[2] };
            sys::sceGuLight(0, LightType::Directional, LightComponent::DIFFUSE, &neg);
            sys::sceGuLight(1, LightType::Directional, LightComponent::DIFFUSE, &neg);
            sys::sceGuTexMapMode(TextureMapMode::EnvironmentMap, 0, 1);
            sys::sceGuDisable(sys::GuState::AlphaTest);
            sys::sceGuEnable(sys::GuState::Blend);
            sys::sceGuBlendFunc(BlendOp::ReverseSubtract, BlendFactor::Fix, BlendFactor::Fix, 0xff_ffff, 0xff_ffff);
            sys::sceGuDepthMask(1);
            sys::sceGuPixelMask(0xff00_0000);
            sys::sceGuTexFunc(TextureEffect::Replace, TextureColorComponent::Rgb);
            sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
            let (an, al, psm, px) = s.rampa();
            sys::sceGuTexMode(if psm == 1 { TexturePixelFormat::PsmT8 } else { TexturePixelFormat::PsmT4 }, 0, 0, 0);
            sys::sceGuTexImage(MipmapLevel::None, an as i32, al as i32, an as i32, px.as_ptr() as *const c_void);
            sys::sceGuTexFlush();
        }
    }

    /// Vuelve al estado de la pasada base.
    unsafe fn sombra_fin(&self) {
        unsafe {
            sys::sceGuTexMapMode(TextureMapMode::TextureCoords, 0, 0);
            // la luz 0 del escenario (escena::luces, la usa el muñeco con Lighting); la pasada base va sin Lighting
            crate::escena::luces();
            sys::sceGuDisable(sys::GuState::Lighting);
            sys::sceGuDisable(sys::GuState::Blend);
            // la mezcla del inicio (main.rs): el menú y otros activan Blend sin volver a ponerla
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
            sys::sceGuDepthMask(0);
            sys::sceGuPixelMask(0);
            sys::sceGuTexFunc(TextureEffect::Replace, TextureColorComponent::Rgba);
            sys::sceGuTexWrap(sys::GuTexWrapMode::Repeat, sys::GuTexWrapMode::Repeat);
            sys::sceGuEnable(sys::GuState::AlphaTest);
        }
    }

    /// Esferas de cada pareja de huesos en la pose `huesos` (centro en el espacio del modelo y radio): el centro llevado
    /// por los dos huesos (la piel mezcla las dos matrices) y el radio por la escala del hueso.
    /// La aureola solo cuenta si se ve: sin ella, el contorno repasaría pantalla de más.
    unsafe fn esferas_pose(&self, huesos: &[ScePspFMatrix4; MAX_NODOS], lado: usize) {
        let ult = MAX_NODOS - 1;
        let out = unsafe { &mut *(&raw mut ESF_POSE) };
        let mut n = 0;
        if self.nesferas != usize::MAX {
            for &(nodo, padre, e) in self.esferas[..self.nesferas].iter() {
                if self.nodos[(nodo as usize).min(ult)].id == 0x6F && !self.lote_visible(nodo as usize, lado) {
                    continue;
                }
                for h in [nodo as usize, padre as usize] {
                    let hm = &huesos[h.min(ult)];
                    let c = [
                        hm.x.x * e[0] + hm.y.x * e[1] + hm.z.x * e[2] + hm.w.x,
                        hm.x.y * e[0] + hm.y.y * e[1] + hm.z.y * e[2] + hm.w.y,
                        hm.x.z * e[0] + hm.y.z * e[1] + hm.z.z * e[2] + hm.w.z,
                    ];
                    let esc = sqrt((hm.x.x * hm.x.x + hm.x.y * hm.x.y + hm.x.z * hm.x.z)
                        .max(hm.y.x * hm.y.x + hm.y.y * hm.y.y + hm.y.z * hm.y.z)
                        .max(hm.z.x * hm.z.x + hm.z.y * hm.z.y + hm.z.z * hm.z.z));
                    out[n] = (c, e[3] * esc);
                    n += 1;
                }
            }
        }
        unsafe { N_ESF_POSE = n };
    }

    /// Las matrices de los lotes visibles, una vez para todas las pasadas del cuadro (BLOQUES).
    unsafe fn preparar_lotes(&self, huesos: &[ScePspFMatrix4; MAX_NODOS], lado: usize) {
        unsafe {
            let b = self.bytes();
            let lotes = CABECERA + self.ntex * 16;
            let bl = &mut *(&raw mut BLOQUES);
            let n = self.nlotes.min(MAX_BLOQUES);
            // cada bloque en 28 palabras, alineado a 16 como las demás sublistas
            const PASO: usize = 28;
            let mem = sys::sceGuGetMemory((n * PASO * 4 + 16) as i32) as usize;
            let mut p = ((mem + 15) & !15) as *mut u32;
            let h = |i: usize| &*(&huesos[i.min(MAX_NODOS - 1)] as *const ScePspFMatrix4 as *const crate::huesos_ge::Mtx);
            for l in 0..n {
                let o = lotes + l * 16;
                let (nv, vo) = (rd32(b, o + 4) as usize, rd32(b, o + 8) as usize);
                let nodo = u16::from_le_bytes([b[o + 12], b[o + 13]]) as usize;
                let padre = u16::from_le_bytes([b[o + 14], b[o + 15]]) as usize;
                bl[l].0 = 0;
                if mem == 0 || nv == 0 || !self.lote_visible(nodo, lado) {
                    continue;
                }
                let pr = crate::vertices16::params(&b[vo..], nv);
                *(p as *mut [u32; crate::huesos_ge::N]) = crate::huesos_ge::ordenes(h(nodo), h(padre), pr[0]);
                bl[l] = (p as u32, pr);
                p = p.add(PASO);
            }
        }
    }

    /// Rectángulo de pantalla del peleador con las matrices actuales del GE (sceGum: proyección, vista, modelo) y la
    /// pose `huesos`: las esferas de cada pareja de huesos, con el centro llevado por los dos (la piel mezcla las dos
    /// matrices) y el radio por la escala del hueso.
    unsafe fn rect_pantalla(&self, (mvp, fx, fy): &([[f32; 4]; 4], f32, f32)) -> [i32; 4] {
        if self.nesferas == usize::MAX {
            return [0, 0, 480, 272];
        }
        let esf = unsafe { (&(*(&raw const ESF_POSE)))[..N_ESF_POSE].iter().copied() };
        crate::celshading::rect_pantalla(mvp, *fx, *fy, esf).unwrap_or([0, 0, 0, 0])
    }

    /// Los rectángulos de cada código para el contorno completo: las cajas de los lotes visibles llevadas por sus dos
    /// huesos. `codigo`: el de cada textura.
    unsafe fn lineas(&self, huesos: &[ScePspFMatrix4; MAX_NODOS], lado: usize, (mvp, fx, fy): &([[f32; 4]; 4], f32, f32), codigos: &[u8; crate::brillo::TEX]) {
        static mut FILAS: [[[f32; 4]; 3]; MAX_NODOS] = [[[0.0; 4]; 3]; MAX_NODOS];
        const TODO: [f32; 4] = [0.0, 0.0, 480.0, 272.0];
        let li = unsafe { &mut (*(&raw mut LINEAS))[lado] };
        let filas = unsafe { &mut *(&raw mut FILAS) };
        let mut hechas = 0u128;
        let b = self.bytes();
        for (t, c) in codigos.iter().enumerate().take(self.ntex.min(32)) {
            let m = 1u32 << (*c as usize % crate::brillo::CODIGOS);
            if self.cabeza >> t & 1 != 0 { li.cabeza |= m } else { li.cuerpo |= m }
        }
        for c in b[self.cajas.0..self.cajas.0 + self.cajas.1 * 16].chunks_exact(16) {
            let codigo = codigos[c[2] as usize % codigos.len()];
            if !self.lote_visible(c[0] as usize, lado) {
                continue;
            }
            let v: [f32; 6] = core::array::from_fn(|i| i16::from_le_bytes([c[4 + i * 2], c[5 + i * 2]]) as f32 / 256.0);
            let par = [c[0], c[1]].map(|h| {
                let h = (h as usize).min(MAX_NODOS - 1);
                if hechas >> h & 1 == 0 {
                    hechas |= 1 << h;
                    let m = &huesos[h];
                    filas[h] = crate::celshading::filas(mvp, &[&m.x, &m.y, &m.z, &m.w].map(|v| [v.x, v.y, v.z, v.w]));
                }
                crate::celshading::caja_pantalla(&filas[h], [v[0], v[1], v[2]], [v[3], v[4], v[5]]).unwrap_or(TODO)
            });
            par.iter().for_each(|&p| li.unir(codigo, p));
            // la piel mezcla los dos huesos: puede quedar entre las dos cajas
            let [p, q] = par;
            li.marcar(codigo, if (p == SIN_CAJA) != (q == SIN_CAJA) { TODO } else {
                [p[0].min(q[0]), p[1].min(q[1]), p[2].max(q[2]), p[3].max(q[3])]
            });
        }
        // la costura no va en los lotes: su textura, en todo el rectángulo del peleador
        if let Some(t) = self.textura_costura() {
            let codigo = codigos[t % codigos.len()];
            li.unir(codigo, TODO);
            // sus casillas, las de las esferas del cuerpo (las de `rect_pantalla`, que ya la encierran)
            let esf = unsafe { &(&(*(&raw const ESF_POSE)))[..N_ESF_POSE] };
            if self.nesferas == usize::MAX {
                li.marcar(codigo, TODO);
            }
            for e in esf {
                if let Some(r) = crate::celshading::rect_pantalla(mvp, *fx, *fy, core::iter::once(*e)) {
                    li.marcar(codigo, r.map(|x| x as f32));
                }
            }
        }
    }

    /// Textura de la costura (dibujar_seam), si el modelo tiene.
    fn textura_costura(&self) -> Option<usize> {
        let b = self.bytes();
        (rd32(b, 4) == 3).then(|| {
            let it = rd32(b, 0x2C) as usize + rd32(b, 0x24) as usize * crate::seam::TAM_V;
            rd32(b, (it + rd32(b, 0x28) as usize * 6 + 15) & !15) as usize
        })
    }

    /// Las matrices actuales del GE (sceGum): proyección · vista · modelo por columnas, y las escalas x e y de la proyección.
    unsafe fn proyeccion() -> ([[f32; 4]; 4], f32, f32) {
        let leer = |modo: sys::MatrixMode| {
            let mut m = ScePspFMatrix4 {
                x: ScePspFVector4 { x: 0.0, y: 0.0, z: 0.0, w: 0.0 },
                y: ScePspFVector4 { x: 0.0, y: 0.0, z: 0.0, w: 0.0 },
                z: ScePspFVector4 { x: 0.0, y: 0.0, z: 0.0, w: 0.0 },
                w: ScePspFVector4 { x: 0.0, y: 0.0, z: 0.0, w: 0.0 },
            };
            unsafe {
                sys::sceGumMatrixMode(modo);
                sys::sceGumStoreMatrix(&mut m);
            }
            let c = |v: &ScePspFVector4| [v.x, v.y, v.z, v.w];
            [c(&m.x), c(&m.y), c(&m.z), c(&m.w)]
        };
        let p = leer(sys::MatrixMode::Projection);
        let v = leer(sys::MatrixMode::View);
        let m = leer(sys::MatrixMode::Model);
        unsafe { sys::sceGumMatrixMode(sys::MatrixMode::Model) };
        // por columnas: (a · b)[j][i] = sum_k a[k][i] b[j][k]
        let mul = |a: &[[f32; 4]; 4], b: &[[f32; 4]; 4]| {
            core::array::from_fn::<[f32; 4], 4, _>(|j| {
                core::array::from_fn(|i| (0..4).map(|k| a[k][i] * b[j][k]).sum())
            })
        };
        (mul(&p, &mul(&v, &m)), p[0][0] * 240.0, p[1][1] * 136.0)
    }

    /// Sombra en el suelo (graficos/sombra_suelo.rs; ObjShadow_BeginRender + ObjShadow_Draw): la silueta del modelo, con
    /// la pose `huesos` y aplastado a lo largo del vector medio de la luz, se dibuja vista desde arriba en la página
    /// `PAGINA`; después la página se proyecta en vertical sobre los triángulos del suelo, con la mezcla fija. Prueba
    /// de profundidad sin escribirla. El stencil deja oscurecer cada píxel una vez: la marca (`MARCA_SOMBRA`) dura hasta
    /// `borrar_marcas`, así la sombra del otro peleador no se suma, y no se pasa por encima de un peleador ya dibujado
    /// (su número en el alfa).
    unsafe fn sombra_suelo(&self, huesos: &[ScePspFMatrix4; MAX_NODOS], suelo: f32, fuerza: f32, lado: usize,
                           st: &mut Stats) {
        use crate::sombra_suelo as ss;
        let (fuente, destino) = ss::mezcla(ss::COLOR_E00, fuerza);
        let Some(pag) = (unsafe { *(&raw const PAGINA) }) else { return };
        if destino == 0xFF_FFFF || self.nesferas == usize::MAX {
            return;
        }
        unsafe {
            let b = self.bytes();
            let lotes = CABECERA + self.ntex * 16;
            let leer = |modo: sys::MatrixMode| {
                let mut m = matriz(&[[0.0; 4]; 4]);
                sys::sceGumMatrixMode(modo);
                sys::sceGumStoreMatrix(&mut m);
                m
            };
            let c = |v: &ScePspFVector4| [v.x, v.y, v.z, v.w];
            let proy = leer(sys::MatrixMode::Projection);
            let vista = leer(sys::MatrixMode::View);
            let m = leer(sys::MatrixMode::Model);
            let modelo = [c(&m.x), c(&m.y), c(&m.z), c(&m.w)];
            let a = ss::mul(&ss::aplastar(suelo, *(&raw const SOMBRA_DIR)), &modelo);
            // el trozo del suelo que cubre la silueta (aplastar estira como mucho 1 / h.y = 1.16)
            let (mut min, mut max) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
            for &(p, r) in (&(*(&raw const ESF_POSE)))[..N_ESF_POSE].iter() {
                for (k, e) in [0usize, 2].into_iter().enumerate() {
                    let q = a[0][e] * p[0] + a[1][e] * p[1] + a[2][e] * p[2] + a[3][e];
                    min[k] = min[k].min(q - r * 1.2);
                    max[k] = max[k].max(q + r * 1.2);
                }
            }
            if !(min[0] < max[0] && min[1] < max[1] && max[0] - min[0] < 100.0 && max[1] - min[1] < 100.0) {
                return;
            }
            let zona = ss::Zona::de(min, max);
            // ojo y dirección de la cámara desde la matriz de vista (giro y traslación)
            let (vx, vy, vz, vw) = (c(&vista.x), c(&vista.y), c(&vista.z), c(&vista.w));
            let ojo: [f32; 3] = {
                let f = |v: &[f32; 4]| -(v[0] * vw[0] + v[1] * vw[1] + v[2] * vw[2]);
                [f(&vx), f(&vy), f(&vz)]
            };
            let adelante = [-vx[2], -vy[2], -vz[2]];
            let d = [modelo[3][0] - ojo[0], modelo[3][1] - ojo[1], modelo[3][2] - ojo[2]];
            let s = ss::acercar(sqrt(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]));
            // los triángulos del suelo, cortados al cuadrado de la página, como abanicos
            let verts = &mut *(&raw mut VERTS_SOMBRA);
            let mut n = 0usize;
            let mut poner = |t: [[f32; 3]; 3]| {
                let (p, np) = ss::cortar(t, &zona, ojo, adelante, 0.25);
                for i in 2..np {
                    if n + 3 > MAX_V_SOMBRA {
                        return;
                    }
                    for q in [p[0], p[i - 1], p[i]] {
                        let uv = zona.uv(q);
                        verts[n] = VSombra { uv, p: core::array::from_fn(|k| q[k] + (ojo[k] - q[k]) * s) };
                        n += 1;
                    }
                }
            };
            let (x0, x1, z0, z1) = (zona.x - zona.medio, zona.x + zona.medio, zona.z - zona.medio, zona.z + zona.medio);
            if crate::colision::activa() {
                // la caja del juego: de la altura de la cabeza a 50 unidades (5 m) por debajo de los pies
                // (StgShadow_InitCtx)
                let y = modelo[3][1].min(suelo);
                crate::colision::triangulos_sombra([x0, y - 5.0, z0], [x1, modelo[3][1].max(suelo) + 2.0, z1], poner);
            } else {
                poner([[x0, suelo, z0], [x0, suelo, z1], [x1, suelo, z1]]);
                poner([[x0, suelo, z0], [x1, suelo, z1], [x1, suelo, z0]]);
            }
            if n == 0 {
                sys::sceGumMatrixMode(sys::MatrixMode::Model);
                return;
            }
            let gv = sys::sceGuGetMemory((n * core::mem::size_of::<VSombra>()) as i32) as *mut VSombra;
            if gv.is_null() {
                sys::sceGumMatrixMode(sys::MatrixMode::Model);
                return;
            }
            core::ptr::copy_nonoverlapping(verts.as_ptr(), gv, n);

            // 1. la silueta en el alfa (stencil) de la página, vista desde arriba
            sys::sceGuDrawBufferList(sys::DisplayPixelFormat::Psm4444, pag.dib, ss::LADO);
            sys::sceGuEnable(sys::GuState::ScissorTest);
            sys::sceGuScissor(0, 0, ss::LADO, ss::LADO);
            sys::sceGuDisable(sys::GuState::Texture2D);
            sys::sceGuDisable(sys::GuState::AlphaTest);
            sys::sceGuDisable(sys::GuState::Blend);
            sys::sceGuDisable(sys::GuState::DepthTest);
            sys::sceGuDepthMask(1);
            sys::sceGuPixelMask(0);
            sys::sceGuEnable(sys::GuState::StencilTest);
            sys::sceGuStencilOp(sys::StencilOperation::Replace, sys::StencilOperation::Replace,
                                sys::StencilOperation::Replace);
            sys::sceGuStencilFunc(sys::StencilFunc::Always, 0, 0xff);
            crate::celshading_ge::sprites([0, 0, ss::LADO, ss::LADO], 0, 0, 0);
            sys::sceGuStencilFunc(sys::StencilFunc::Always, 0xff, 0xff);
            sys::sceGuColor(0xffff_ffff);
            sys::sceGumMatrixMode(sys::MatrixMode::Projection);
            sys::sceGumLoadIdentity();
            sys::sceGumMatrixMode(sys::MatrixMode::View);
            sys::sceGumLoadMatrix(&matriz(&zona.matriz()));
            sys::sceGumMatrixMode(sys::MatrixMode::Model);
            sys::sceGumLoadMatrix(&matriz(&a));
            for l in 0..self.nlotes {
                let o = lotes + l * 16;
                let nv = rd32(b, o + 4) as i32;
                let vo = rd32(b, o + 8) as usize;
                if nv == 0 {
                    continue;
                }
                let nodo = u16::from_le_bytes([b[o + 12], b[o + 13]]) as usize;
                let padre = u16::from_le_bytes([b[o + 14], b[o + 15]]) as usize;
                if !self.lote_visible(nodo, lado) {
                    continue;
                }
                if l < MAX_BLOQUES && (*(&raw const BLOQUES))[l].0 != 0 {
                    llamar((*(&raw const BLOQUES))[l].0);
                } else {
                    let k = crate::vertices16::params(&b[vo..], nv as usize)[0];
                    sys::sceGuBoneMatrix(0, &escalada(&huesos[nodo.min(MAX_NODOS - 1)], k));
                    sys::sceGuBoneMatrix(1, &escalada(&huesos[padre.min(MAX_NODOS - 1)], k));
                }
                let pl = vo + pos_ligera(nv as usize);
                let ligera = if *(&raw const SOMBRA_LIGERA) && pos_ligera(nv as usize) + 4 <= nv as usize * 28 { rd32(b, pl) } else { 0 };
                if ligera > 0 {
                    let tira = ligera & crate::sombra_simple::TIRA != 0;
                    sys::sceGumDrawArray(if tira { GuPrimitive::TriangleStrip } else { GuPrimitive::Triangles },
                        VertexType::WEIGHT_16BIT | VertexType::WEIGHTS2 | VertexType::VERTEX_16BIT | VertexType::TRANSFORM_3D,
                        (ligera & !crate::sombra_simple::TIRA) as i32, ptr::null_mut(), self.base.add(pl + 4) as *const c_void);
                    st.llamadas += 1;
                    continue;
                }
                let tira = self.es_tira(l);
                sys::sceGumDrawArray(
                    if tira { GuPrimitive::TriangleStrip } else { GuPrimitive::Triangles },
                    VertexType::WEIGHT_16BIT | VertexType::WEIGHTS2 | VertexType::TEXTURE_16BIT
                        | VertexType::VERTEX_16BIT | VertexType::TRANSFORM_3D,
                    nv,
                    ptr::null_mut(),
                    self.base.add(vo) as *const c_void,
                );
                st.llamadas += 1;
            }

            // donde ya cae una sombra del escenario, la del peleador no se suma: su hueco en la página
            sys::sceGuStencilFunc(sys::StencilFunc::Always, 0, 0xff);
            sys::sceGumLoadIdentity();
            sys::sceGumUpdateMatrix();
            crate::escenario::recortar_sombras([zona.x, suelo, zona.z], zona.medio, st);

            // 2. la página sobre el suelo, en el cuadro
            sys::sceGuDrawBufferList(sys::DisplayPixelFormat::Psm8888, pag.cuadro, 512);
            sys::sceGuScissor(0, 0, 480, 272);
            sys::sceGumMatrixMode(sys::MatrixMode::Projection);
            sys::sceGumLoadMatrix(&proy);
            sys::sceGumMatrixMode(sys::MatrixMode::View);
            sys::sceGumLoadMatrix(&vista);
            sys::sceGumMatrixMode(sys::MatrixMode::Model);
            sys::sceGumLoadIdentity();
            sys::sceGuEnable(sys::GuState::DepthTest);
            sys::sceGuEnable(sys::GuState::Texture2D);
            sys::sceGuTexMapMode(sys::TextureMapMode::TextureCoords, 0, 0);
            sys::sceGuTexMode(TexturePixelFormat::Psm4444, 0, 0, 0);
            sys::sceGuTexImage(MipmapLevel::None, ss::LADO, ss::LADO, ss::LADO, pag.tex);
            // color blanco (la mezcla pone el color) y alfa = la silueta, con el borde suavizado por el filtro
            sys::sceGuTexFunc(TextureEffect::Add, TextureColorComponent::Rgba);
            sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
            sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
            sys::sceGuTexScale(1.0, 1.0);
            sys::sceGuTexOffset(0.0, 0.0);
            sys::sceGuTexFlush();
            sys::sceGuEnable(sys::GuState::AlphaTest);
            // con la ligera, basta con que un píxel vecino sea de la silueta: así no se ve ningún agujero de un píxel entre dos partes de la malla, y el contorno
            // recupera el medio píxel que pierde al simplificarla
            sys::sceGuAlphaFunc(sys::AlphaFunc::Greater, if *(&raw const SOMBRA_LIGERA) { 0x08 } else { 0x7f }, 0xff);
            sys::sceGuEnable(sys::GuState::Blend);
            let pasada = |marca: i32, (f, d): (u32, u32)| {
                sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::Fix, BlendFactor::Fix, f, d);
                sys::sceGuStencilFunc(sys::StencilFunc::Equal, marca, 0xff);
                sys::sceGuStencilOp(sys::StencilOperation::Keep, sys::StencilOperation::Keep,
                                    sys::StencilOperation::Incr);
                dibujar_suelo(gv, n);
            };
            // primero, donde ya está la sombra del otro y esta es más fuerte: se queda la más oscura (marca 2)
            if let Some((_, _, previa)) = (*(&raw const MARCADO))[1 - lado] {
                if fuerza > previa + 0.01 {
                    pasada(MARCA_SOMBRA, ss::mezcla_encima(ss::COLOR_E00, previa, fuerza));
                    st.llamadas += 1;
                }
            }
            // donde el alfa es 0 (escenario sin sombra todavía)
            pasada(0, (fuente, destino));
            st.llamadas += 1;
            (*(&raw mut MARCADO))[lado] = Some((gv, n, fuerza));

            sys::sceGumLoadMatrix(&m);
            sys::sceGuDisable(sys::GuState::StencilTest);
            sys::sceGuAlphaFunc(sys::AlphaFunc::Greater, 0x20, 0xff);
            sys::sceGuTexWrap(sys::GuTexWrapMode::Repeat, sys::GuTexWrapMode::Repeat);
            sys::sceGuPixelMask(0xff00_0000);
            sys::sceGuDepthMask(0);
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
            // la pasada base de los peleadores va sin mezcla, como antes de la sombra
            sys::sceGuDisable(sys::GuState::Blend);
        }
    }

    /// Pasada de la sombra de un lote: mismos huesos, vértices con normal del BT3S, paleta del lote (256 colores).
    /// `pal_puesta`: la paleta que ya tiene el GE (misma que el lote anterior → no se vuelve a cargar).
    unsafe fn sombra_lote(&self, s: &crate::celshading::Sombra<'_>, l: usize, st: &mut Stats,
                          pal_puesta: &mut crate::estado_ge::Cache, boca: Option<(usize, usize)>) {
        unsafe {
            let (p, v) = s.lote(l);
            // la malla de otra boca: sus vértices, con la paleta del lote
            let (n, v) = boca.map_or((v.len() / s.tam_v(), v.as_ptr()), |(n, o)| (n, self.base.add(o)));
            if pal_puesta.cambia((p, 0, 0)) {
                sys::sceGuClutMode(ClutPixelFormat::Psm8888, 0, 0xff, 0);
                sys::sceGuClutLoad(32, s.paleta(p).as_ptr() as *const c_void); // 256 colores = 32 bloques de 8
            }
            let tira = boca.is_none() && self.es_tira(l);
            sys::sceGumDrawArray(
                if tira { GuPrimitive::TriangleStrip } else { GuPrimitive::Triangles },
                // vértices a 16 bits (a_16)
                VertexType::WEIGHT_16BIT | VertexType::WEIGHTS2 | VertexType::NORMAL_16BIT
                    | VertexType::VERTEX_16BIT | VertexType::TRANSFORM_3D,
                n as i32,
                ptr::null_mut(),
                v as *const c_void,
            );
            st.llamadas += 1;
            let n = n as u32;
            st.triangulos += if tira { n.saturating_sub(2) } else { n / 3 };
        }
    }

    /// Vértices "seam" (BT3M v3, validados al cargar): piel en la CPU con las mismas matrices de hueso que los lotes
    /// (`seam::piel`, ObjSeam_Transform del juego) a memoria de la lista del GE (`sceGuGetMemory`, así cada lista y
    /// cada personaje del cuadro tienen la suya) y dibujo sin piel, con la textura del primer triángulo (ObjSeam_Draw).
    unsafe fn dibujar_seam(&self, b: &[u8], huesos: &[ScePspFMatrix4; MAX_NODOS], st: &mut Stats,
                           sombra: Option<&crate::celshading::Sombra<'_>>, lado: usize) {
        unsafe {
            if rd32(b, 4) != 3 {
                return;
            }
            let (nv, nt, so) = (rd32(b, 0x24) as usize, rd32(b, 0x28) as usize, rd32(b, 0x2C) as usize);
            let it = so + nv * crate::seam::TAM_V;
            let t = rd32(b, (it + nt * 6 + 15) & !15) as usize;
            let out = sys::sceGuGetMemory((nv * core::mem::size_of::<crate::seam::VSalida>()) as i32)
                as *mut crate::seam::VSalida;
            if out.is_null() {
                return;
            }
            let m = core::slice::from_raw_parts(huesos.as_ptr() as *const crate::seam::Mtx, MAX_NODOS);
            crate::seam::piel(m, &b[so..it], nv, core::slice::from_raw_parts_mut(out, nv));
            let to = CABECERA + t * 16;
            let (w, h) = (rd16(b, to) as i32, rd16(b, to + 2) as i32);
            sys::sceGuClutMode(ClutPixelFormat::Psm8888, 0, 0xff, 0);
            sys::sceGuClutLoad(2, paleta_tenida(self.base.add(rd32(b, to + 4) as usize), lado));
            sys::sceGuTexMode(TexturePixelFormat::PsmT4, 0, 0, self.swizzle(t));
            sys::sceGuTexImage(MipmapLevel::None, w, h, w, self.base.add(rd32(b, to + 8) as usize) as *const c_void);
            sys::sceGuTexFlush();
            sys::sceGumDrawArray(
                GuPrimitive::Triangles,
                VertexType::INDEX_16BIT | VertexType::TEXTURE_32BITF | VertexType::VERTEX_32BITF
                    | VertexType::TRANSFORM_3D,
                (nt * 3) as i32,
                self.base.add(it) as *const c_void,
                out as *const c_void,
            );
            st.llamadas += 1;
            st.triangulos += nt as u32;
            // sombra de la seam (ObjSeam_Draw, segunda pasada): normales con la piel en la CPU y el mismo mapeo de
            // entorno del GE que los lotes
            if let Some(s) = sombra {
                #[repr(C)]
                struct VN {
                    n: [f32; 3],
                    p: [f32; 3],
                }
                let vn = sys::sceGuGetMemory((nv * core::mem::size_of::<VN>()) as i32) as *mut VN;
                if vn.is_null() {
                    return;
                }
                let ult = MAX_NODOS - 1;
                for k in 0..nv {
                    let o = so + k * crate::seam::TAM_V;
                    let nodo = (i16::from_le_bytes([b[o], b[o + 1]]).max(0) as usize).min(ult);
                    let padre = (i16::from_le_bytes([b[o + 2], b[o + 3]]).max(0) as usize).min(ult);
                    let w = f32::from_bits(rd32(b, o + 4));
                    let q = &*out.add(k);
                    *vn.add(k) = VN {
                        n: crate::celshading::piel_normal(&m[nodo], &m[padre], w, s.normal_seam(k)),
                        p: [q.x, q.y, q.z],
                    };
                }
                self.sombra_inicio(s, lado);
                sys::sceGuClutMode(ClutPixelFormat::Psm8888, 0, 0xff, 0);
                sys::sceGuClutLoad(32, s.paleta(s.paleta_seam()).as_ptr() as *const c_void);
                sys::sceGumDrawArray(
                    GuPrimitive::Triangles,
                    VertexType::INDEX_16BIT | VertexType::NORMAL_32BITF | VertexType::VERTEX_32BITF
                        | VertexType::TRANSFORM_3D,
                    (nt * 3) as i32,
                    self.base.add(it) as *const c_void,
                    vn as *const c_void,
                );
                self.sombra_fin();
                st.llamadas += 1;
                st.triangulos += nt as u32;
            }
        }
    }

    /// El lote del nodo de índice `nodo` se dibuja (BtlObj_IsNodeShown con la clase del modelo y las partes del lado).
    fn lote_visible(&self, nodo: usize, lado: usize) -> bool {
        let id = self.nodos[nodo.min(MAX_NODOS - 1)].id;
        let bits = unsafe { (*(&raw const DIBUJO_PARTNER)).unwrap_or((*(&raw const PARTES))[lado.min(1)]) };
        crate::partes::nodo_visible(self.clase, bits, id)
    }

    /// Solo la pose (las matrices de los nodos que leen `anim::nodo_mtx` y las pruebas de contacto del combate), sin
    /// dibujar: el combate la pide antes del bloque del golpe, como el juego, que posa (BtlChar_UpdateCamera, fase 4)
    /// antes de probar el contacto (BtlChars_UpdateCollision) en el mismo cuadro. `dibujar` vuelve a posar.
    pub unsafe fn posar(&self, mov: Option<&Movimiento>, f: f32, capa1: Option<(&Movimiento, f32)>,
                        secundario: bool) {
        unsafe {
            // sin datos de movimiento (vacío en el archivo del personaje): la pose de antes, como el juego
            if mov.is_none() && (*(&raw const POSE_ULT))[secundario as usize] == Some(self as *const Self as usize) {
                return;
            }
            let huesos = &mut (*(&raw mut HUESOS)).0;
            crate::anim::huesos(&self.nodos[..self.nnodos], mov, f, capa1, self.escala, huesos, secundario);
        }
    }

    /// La pose de `dibujar`, sin dibujarlo: la del cuadro que habría entre los dos pasos de un cuadro de dos.
    pub unsafe fn poner_pose(&self, mov: Option<&Movimiento>, f: f32, capa1: Option<(&Movimiento, f32)>, secundario: bool) {
        unsafe {
            let lado = secundario as usize;
            let huesos = &mut (*(&raw mut POSE))[lado].0;
            let clave = self as *const Self as usize;
            // un movimiento vacío en el archivo del personaje (BtlObjAnim_Load da NULL) deja la capa sin datos y
            // BtlObjAnim_SamplePose (bobj_a.c:522) no toca los nodos: se queda la última pose. Antes se dibujaba la pose
            // de enlace (p. ej. Trunks (Sword), c39: la habilidad 0x103 está vacía y la espada del nodo 0x40 salía en
            // la mano, que es donde está en reposo)
            let congelada = mov.is_none() && (*(&raw const POSE_ULT))[lado] == Some(clave);
            if !congelada && ((*(&raw const RECALCULAR))[lado] || (*(&raw const POSE_ULT))[lado] != Some(clave)) {
                crate::anim::huesos(&self.nodos[..self.nnodos], mov, f, capa1, self.escala, huesos, secundario);
                (*(&raw mut POSE_ULT))[lado] = Some(clave);
            } else if congelada {
                // el fundido sigue con el movimiento de antes: el siguiente se funde desde esta pose
            } else if !secundario {
                // la pose del cuadro anterior; el fundido avanza igual
                crate::anim::avanzar_fundido(mov);
            } else {
                crate::anim::avanzar_fundido_rival(mov);
            }
        }
    }

    /// Dibuja el personaje en la pose del movimiento `mov` en el fotograma `f` (None = pose de enlace).
    /// Piel por hardware: cada lote usa dos matrices de hueso (su nodo y el padre), como el VU1 del juego.
    /// `secundario`: el rival (ver anim::huesos).
    pub unsafe fn dibujar(&self, mov: Option<&Movimiento>, f: f32, capa1: Option<(&Movimiento, f32)>, st: &mut Stats,
                          secundario: bool) {
        unsafe {
            crate::medida_cpu_marca(crate::medida_cpu::Parte::Preparar);
            let lado = secundario as usize;
            let t0 = sys::sceKernelGetSystemTimeWide();
            self.poner_pose(mov, f, capa1, secundario);
            st.pose_us += (sys::sceKernelGetSystemTimeWide() - t0) as u32;
            crate::medida_cpu_marca(crate::medida_cpu::Parte::Pose);
            if !*(&raw const DIBUJAR) || (*(&raw const OCULTO))[lado] {
                return;
            }
            self.dibujar_huesos(&(*(&raw const POSE))[lado].0, lado, st);
        }
    }

    /// El partner de una técnica (graficos/partner.rs) en la pose `huesos` (ya en el espacio del objeto, como las de
    /// `anim::huesos`), con las partes `partes` (graficos/partes.rs), su luz (`LUZ_PARTNER`), su cara (la 2 de
    /// animacion/cara.rs) y el número de contorno del luchador `lado`: sin sombra en el suelo, sin silueta (CERCA), sin
    /// negro y sin tinte; su rectángulo de contorno se une al del luchador.
    pub unsafe fn dibujar_partner(&self, huesos: &[ScePspFMatrix4; MAX_NODOS], lado: usize, partes: u32,
                                  st: &mut Stats) {
        unsafe {
            if !*(&raw const DIBUJAR) {
                return;
            }
            DIBUJO_PARTNER = Some(partes);
            self.dibujar_huesos(huesos, lado.min(1), st);
            DIBUJO_PARTNER = None;
        }
    }

    /// El dibujo de `dibujar` con la pose ya calculada.
    unsafe fn dibujar_huesos(&self, huesos: &[ScePspFMatrix4; MAX_NODOS], lado: usize, st: &mut Stats) {
        unsafe {
            let partner = (*(&raw const DIBUJO_PARTNER)).is_some();
            let b = self.bytes();
            sys::sceGuDisable(sys::GuState::Lighting);
            sys::sceGuDisable(sys::GuState::CullFace);
            self.preparar_lotes(huesos, lado);
            self.esferas_pose(huesos, lado);
            if let Some((suelo, fuerza)) = (*(&raw const SUELO))[lado].filter(|_| !partner) {
                self.sombra_suelo(huesos, suelo, fuerza, lado, st);
            }
            if lado == 0 && !partner {
                // las dos sombras están: el rival se dibuja antes que el jugador (main.rs)
                borrar_marcas();
            }
            crate::medida_cpu_marca(crate::medida_cpu::Parte::SombraSuelo);
            // las tiras (a_tiras) invierten el giro de los triángulos impares: el peleador va sin culling
            sys::sceGuDisable(sys::GuState::CullFace);
            sys::sceGuEnable(sys::GuState::Texture2D);
            sys::sceGuEnable(sys::GuState::AlphaTest);
            sys::sceGuAlphaFunc(sys::AlphaFunc::Greater, 0x20, 0xff);
            sys::sceGuTexFunc(TextureEffect::Replace, TextureColorComponent::Rgba);
            sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
            sys::sceGuTexWrap(sys::GuTexWrapMode::Repeat, sys::GuTexWrapMode::Repeat);
            sys::sceGuTexScale(1.0, 1.0);
            sys::sceGuTexOffset(0.0, 0.0);
            let lotes = CABECERA + self.ntex * 16;
            // silueta (CERCA): sin la rampa; el color y la profundidad no se escriben (ObjDraw_SetLight, rama final:
            // FRAME con máscara 0xFFFFFF y ZBUF sin escritura)
            let cerca = !partner && (*(&raw const CERCA))[lado];
            let negro = !partner && (*(&raw const NEGRO))[lado];
            let sombra = if cerca || negro { None } else { self.sombra() };
            if negro {
                // BtlObj_CalcViewColor con COLOR_BLACK: color 0,0,0 que modula la textura (el RGB sale negro)
                sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
                sys::sceGuColor(0xff00_0000);
            }
            // contorno (graficos/celshading_ge.rs): el peleador deja su número en el alfa (stencil) donde pasa la
            // profundidad; fuera de los peleadores la máscara de píxel no deja escribir alfa (main.rs)
            let con_peso = *(&raw const BRILLO) && !cerca && !negro;
            let plano = (*(&raw const BRILLO_PLANO))[lado].filter(|_| !partner);
            // código de cada textura (casilla y peso), y el alfa del peleador con el de la textura `t`
            let un_peso = if !con_peso { Some(0) } else { plano };
            let niveles = &mut (*(&raw mut NIVELES))[lado];
            niveles.reservar(&self.texturas, un_peso);
            let mut codigos = [0u8; crate::brillo::TEX];
            for (t, c) in codigos.iter_mut().enumerate().take(self.ntex) {
                *c = niveles.codigo(&self.texturas, t, un_peso.unwrap_or(self.brillo[t]), un_peso.is_some());
            }
            let marca = |t: usize| crate::brillo::alfa(lado, codigos.get(t).copied().unwrap_or(0)) as i32;
            let cel = *(&raw const CONTORNO) || *(&raw const BRILLO) || cerca;
            if cel {
                let pr = Self::proyeccion();
                let r = self.rect_pantalla(&pr);
                if *(&raw const CONTORNO_COMPLETO) && *(&raw const CONTORNO) {
                    if cerca || negro || self.cajas.1 == 0 || !partner && r[3] - r[1] < crate::celshading::ALTO_COMPLETO {
                        (*(&raw mut LINEAS))[lado].no = true;
                    } else if !(*(&raw const LINEAS))[lado].no {
                        self.lineas(huesos, lado, &pr, &codigos);
                    }
                }
                let antes = (*(&raw const RECT))[lado].filter(|_| partner);
                (*(&raw mut RECT))[lado] = Some(antes.map_or(r, |a| [a[0].min(r[0]), a[1].min(r[1]), a[2].max(r[2]), a[3].max(r[3])]));
                sys::sceGuEnable(sys::GuState::StencilTest);
                sys::sceGuStencilFunc(sys::StencilFunc::Always, crate::celshading::alfa_objeto(lado) as i32, 0xff);
                sys::sceGuStencilOp(sys::StencilOperation::Keep, sys::StencilOperation::Keep,
                                    sys::StencilOperation::Replace);
                sys::sceGuPixelMask(if cerca { 0x00ff_ffff } else { 0 });
            }
            if cerca {
                sys::sceGuDepthMask(1);
            }
            let mut tex_puesta = crate::estado_ge::Cache::nueva();
            // la cara del partner es la 2 (animacion/cara.rs)
            let cara = crate::cara::cara(if partner { 2 } else { lado });
            let forma = cara.forma();
            let cara_tex = cara.textura().map(|i| self.boca.tex[i]).filter(|&x| x != 0);
            for l in 0..self.nlotes {
                let o = lotes + l * 16;
                let t = rd32(b, o) as usize;
                let otra = self.malla_boca(l, forma);
                let (nv, vo) = otra.map_or((rd32(b, o + 4) as i32, rd32(b, o + 8) as usize), |m| (m.0 as i32, m.1));
                if nv == 0 {
                    continue;
                }
                let nodo = u16::from_le_bytes([b[o + 12], b[o + 13]]) as usize;
                let padre = u16::from_le_bytes([b[o + 14], b[o + 15]]) as usize;
                if !self.lote_visible(nodo, lado) {
                    continue;
                }
                // vértices a 16 bits (a_16): la escala de la posición va en las matrices y la del uv en TexScale
                // (el bloque es el de la malla del modelo: la de otra boca lleva los suyos)
                let bloque = if l < MAX_BLOQUES && otra.is_none() { (*(&raw const BLOQUES))[l] } else { (0, [0.0; 5]) };
                let p = if bloque.0 != 0 {
                    llamar(bloque.0);
                    bloque.1
                } else {
                    let p = crate::vertices16::params(&b[vo..], nv as usize);
                    sys::sceGuBoneMatrix(0, &escalada(&huesos[nodo.min(MAX_NODOS - 1)], p[0]));
                    sys::sceGuBoneMatrix(1, &escalada(&huesos[padre.min(MAX_NODOS - 1)], p[0]));
                    p
                };
                sys::sceGuTexScale(p[1], p[2]);
                sys::sceGuTexOffset(p[3], p[4]);
                // misma textura que el lote anterior: el GE ya la tiene puesta (Docs/port/RELLENO_PLAN.md)
                if tex_puesta.cambia((t, 0, 0)) {
                    let to = CABECERA + t * 16;
                    let (w, h) = (rd16(b, to) as i32, rd16(b, to + 2) as i32);
                    let pal = self.base.add(rd32(b, to + 4) as usize);
                    let px = self.base.add(rd32(b, to + 8) as usize);
                    // ojos cerrados o la cara de una boca fija, en lugar de la textura de la cara
                    let (pal, px, swz) = match cara_tex {
                        Some(x) if t == self.boca.cara => (self.base.add(x), self.base.add(x + 64), self.boca.swz as i32),
                        _ => (pal, px, self.swizzle(t)),
                    };
                    sys::sceGuClutMode(ClutPixelFormat::Psm8888, 0, 0xff, 0);
                    sys::sceGuClutLoad(2, paleta_tenida(pal, lado)); // 16 colores = 2 bloques de 8
                    sys::sceGuTexMode(TexturePixelFormat::PsmT4, 0, 0, swz);
                    sys::sceGuTexImage(MipmapLevel::None, w, h, w, px as *const c_void);
                    sys::sceGuTexFlush();
                    if cel {
                        sys::sceGuStencilFunc(sys::StencilFunc::Always, marca(t), 0xff);
                    }
                }
                let tira = otra.is_none() && self.es_tira(l);
                sys::sceGumDrawArray(
                    if tira { GuPrimitive::TriangleStrip } else { GuPrimitive::Triangles },
                    VertexType::WEIGHT_16BIT | VertexType::WEIGHTS2 | VertexType::TEXTURE_16BIT
                        | VertexType::VERTEX_16BIT | VertexType::TRANSFORM_3D,
                    nv,
                    ptr::null_mut(),
                    self.base.add(vo) as *const c_void,
                );
                st.llamadas += 1;
                st.triangulos += if tira { (nv as u32).saturating_sub(2) } else { nv as u32 / 3 };
            }
            sys::sceGuTexScale(1.0, 1.0);
            sys::sceGuTexOffset(0.0, 0.0);
            crate::medida_cpu_marca(crate::medida_cpu::Parte::Peleadores);
            // segunda pasada con la rampa (cel shading) de todos los lotes, tras todas las bases: un solo cambio de
            // estado; la prueba de profundidad (>=, sin escribir) deja pasar solo lo visible de cada lote
            if let Some(s) = sombra.as_ref() {
                self.sombra_inicio(s, lado);
                let mut pal_puesta = crate::estado_ge::Cache::nueva();
                for l in 0..self.nlotes {
                    let o = lotes + l * 16;
                    let otra = self.malla_boca(l, forma);
                    let (nv, vo) = otra.map_or((rd32(b, o + 4) as usize, rd32(b, o + 8) as usize), |m| (m.0, m.1));
                    if nv == 0 {
                        continue;
                    }
                    let nodo = u16::from_le_bytes([b[o + 12], b[o + 13]]) as usize;
                    let padre = u16::from_le_bytes([b[o + 14], b[o + 15]]) as usize;
                    if !self.lote_visible(nodo, lado) {
                        continue;
                    }
                    if l < MAX_BLOQUES && otra.is_none() && (*(&raw const BLOQUES))[l].0 != 0 {
                        llamar((*(&raw const BLOQUES))[l].0);
                    } else {
                        let k = crate::vertices16::params(&b[vo..], nv)[0];
                        sys::sceGuBoneMatrix(0, &escalada(&huesos[nodo.min(MAX_NODOS - 1)], k));
                        sys::sceGuBoneMatrix(1, &escalada(&huesos[padre.min(MAX_NODOS - 1)], k));
                    }
                    self.sombra_lote(s, l, st, &mut pal_puesta, otra.map(|m| (m.0, m.2)));
                }
                self.sombra_fin();
            }
            crate::medida_cpu_marca(crate::medida_cpu::Parte::Cel);
            if let Some(t) = self.textura_costura().filter(|_| cel) {
                sys::sceGuStencilFunc(sys::StencilFunc::Always, marca(t), 0xff);
            }
            self.dibujar_seam(b, huesos, st, sombra.as_ref(), lado);
            crate::medida_cpu_marca(crate::medida_cpu::Parte::Peleadores);
            if negro {
                sys::sceGuTexFunc(TextureEffect::Replace, TextureColorComponent::Rgba);
                sys::sceGuColor(0xffff_ffff);
            }
            if cerca {
                sys::sceGuDepthMask(0);
            }
            if cel {
                sys::sceGuDisable(sys::GuState::StencilTest);
                sys::sceGuPixelMask(0xff00_0000);
            }
            sys::sceGuDisable(sys::GuState::AlphaTest);
            sys::sceGuDisable(sys::GuState::Texture2D);
        }
    }
}
