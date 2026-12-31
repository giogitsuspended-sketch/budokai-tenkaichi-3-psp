//! Terreno de los escenarios del juego (el escenario sin el cielo): grupo de dibujo 2 y los mezclados 3, 4 y 5 del
//! modelo. Datos: assets/e<NN>_mapa.bin ("BT3M") y assets/e<NN>_mapa_tex.bin ("BT3T"), de
//! Scripts/extraccion/export_psp_mapa.py (formato en su cabecera).
//!
//! Como el juego (StgModel_Draw, src/battle/stgm_a.c), quieto en el mundo, después del cielo:
//! - grupo 2 (StgModel_SetTestOpaque): profundidad >= con escritura, alfa >= 0x7F de 128 (TEST_1 0x507FB; en la PSP,
//!   con el alfa x 2: >= 254), mezcla normal (ALPHA_1 0x44), bilineal, textura repetida.
//! - grupos 3, 4 y 5 (StgModel_SetBlendEnv): profundidad >= sin escritura, sin prueba de alfa (TEST_1 0x54000),
//!   mezcla normal.
//! - Color de vértice: el GS llega a 2.0 (128 = 1.0) y el juego lo usa (171, 206...): el port dibuja con Fragment2X
//!   (el GE dobla el RGB) y el exportador guarda el RGB tal cual.
//!
//! Diferencias con el juego (por la PSP; regla del proyecto: la CPU del cuadro no pasa de 1000 µs):
//! - El GE no recorta los triángulos que cruzan el plano cercano (desaparecen enteros) ni admite vértices muy fuera de
//!   la pantalla: dibuja bien un triángulo si la cámara está a más de K_LADO x su lado + C_LADO. El exportador guarda
//!   el terreno en dos niveles de detalle (Docs/escenarios/LOD_DISENO.md): LOD 1, teselas de 128 m con lados de hasta
//!   32 m (más lejos, más); LOD 0, teselas de 32 m con los mismos trozos sin simplificar. El LOD 1 va simplificado (no
//!   es del juego), cada raíz con su `error` respecto a la malla del juego; una raíz solo se usa si su error se ve como
//!   UMBRAL_PX o menos.
//! - Las capas mezcladas solo llegan hasta 80 m del centro (export_psp_mapa.py, R_MEZCLA).
//! - Los árboles van aparte (assets/e<NN>_arboles.bin, arboles_mapa.py): solo el visible más cercano a la cámara se
//!   dibuja de verdad, con la copa entera; los demás, como una silueta que mira a la cámara (el juego los dibuja
//!   todos con el escenario). Sus sombras siguen en el terreno (grupo 5). Cada especie tiene su silueta.
//! - Los objetos rompibles van aparte (assets/e<NN>_obj.bin, objetos_mapa.py): de cada uno se dibuja la versión entera o
//!   la rota según combate/destructibles.rs (BtlStage_BreakObj), con los mismos lotes que el terreno; los enteros lejanos,
//!   como un impostor de 4 vistas a ras de suelo y 4 desde arriba (no es del juego). Los trozos que caen (StgModel_DrawDebris), al final.
//! - En cada cuadro se recorre el árbol (en vez del árbol de celdas del juego, StgModel_Cull): una tesela fuera de la
//!   vista se salta; si está lejos para su lado (o todos sus trozos son seguros), el GE la dibuja con sublistas de
//!   comandos hechas al cargar (una por grupo y textura, sceGuCallList: casi sin CPU); si no, se baja a sus hijas; y
//!   si no tiene, sus lotes
//!   pasan por la CPU: cada vértice a espacio de vista, los triángulos dentro del plano cercano y de la banda de
//!   guarda se dibujan por rachas con los vértices originales, los de fuera se saltan y solo los que cruzan se
//!   recortan (las piezas, en coordenadas del mundo: el GE las transforma igual que al resto).
//! - Lo visible se dibuja ordenado por (grupo, textura): el grupo 2 de todas las teselas, luego el 3, el 4 y el 5
//!   (como StgModel_Draw); dentro de cada grupo, una textura cada vez para todas las teselas (cada cambio de textura
//!   cuesta ~4 µs de GE en la PSP, MAPA.md). Dentro de un grupo, el orden de los mezclados no es el del juego.
//! - Sin grietas entre teselas: los dos niveles parten igual (mismos trozos) y la simplificación no mueve las
//!   posiciones de los bordes de las raíces ni las que comparten dos teselas del mismo nivel.
//! - No incluido: StgModel_DrawAnims (objetos animados), los escombros (grupo 6), las animaciones de textura, el
//!   DATE / FBA de los grupos mezclados (cada píxel se mezcla una vez por grupo: aquí dos capas que se solapan se
//!   mezclan dos veces) y las colisiones (los personajes siguen a la altura 0).

use core::ffi::c_void;
use psp::Align16;
use psp::sys::{self, GeCommand, GuPrimitive, GuState, IoOpenFlags, ScePspFMatrix4, VertexType};

use crate::texpack::{self, Paquete};
use crate::terreno_seguido::{self as seg, Lectura, LoteSeguido, V16, Vf};
use crate::reserva_esc::{medida, tomar_en, Trozo};
use crate::Stats;

use crate::lector_esc as archivos;

/// Respaldo si falta assets/escenarios.bin (o no es válido): (nombre en el menú, escenario del juego).
pub const ESCENARIOS_RESPALDO: [(&str, u8); 1] = [("Yermo (juego)", 0)];

static mut ESC_R: [crate::indices::EscenarioR; crate::indices::MAX_ESC] = [crate::indices::ESC0; crate::indices::MAX_ESC];
static mut ESC_LISTA: [(&str, u8); crate::indices::MAX_ESC] = [("", 0); crate::indices::MAX_ESC];
static mut NESC: usize = 0;

/// Lee assets/escenarios.bin al arrancar (Docs/port/EXPORTAR_TODO_DISENO.md §6.3). Si no vale, queda el respaldo.
pub unsafe fn cargar_indice() {
    unsafe {
        let b = crate::modelo::leer_indice(b"assets/escenarios.bin\0");
        let Some(n) = crate::indices::leer_escenarios(b, &mut *(&raw mut ESC_R)) else {
            crate::registro::linea(&[b"escenarios.bin: no hay o no vale; lista de respaldo"]);
            return;
        };
        let l = &mut *(&raw mut ESC_LISTA);
        for (i, e) in (*(&raw const ESC_R)).iter().enumerate().take(n) {
            l[i] = (crate::indices::nombre(&e.nombre), e.esc);
        }
        NESC = n;
    }
}

/// Entrada del índice (None sin índice): banderas (bit0 cielo) y bytes de la reserva.
pub fn entrada(i: usize) -> Option<crate::indices::EscenarioR> {
    unsafe { if i < NESC { Some((*(&raw const ESC_R))[i]) } else { None } }
}

/// Escenarios elegibles: los del índice o, sin índice, el respaldo.
pub fn escenarios() -> &'static [(&'static str, u8)] {
    unsafe { if NESC > 0 { &(&*(&raw const ESC_LISTA))[..NESC] } else { &ESCENARIOS_RESPALDO } }
}

/// Plano lejano del port con un escenario del juego (main.rs): el Yermo llega a ~1000 m del centro.
pub const LEJOS: f32 = 2000.0;

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct V {
    pub u: f32,
    pub v: f32,
    pub color: u32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub const V0: V = V { u: 0.0, v: 0.0, color: 0, x: 0.0, y: 0.0, z: 0.0 };

#[repr(C)]
#[derive(Clone, Copy)]
struct Tesela {
    c: [f32; 3],
    r: f32,
    /// lado más largo de sus triángulos (unidades del port)
    lado: f32,
    hija0: u32,
    hijas: u16,
    nlotes: u16,
    lote0: u32,
    /// lotes del grupo 2 (van primero)
    opacos: u16,
    nivel: u16,
    /// lado con el que se decide si el GE la dibuja tal cual; 0 = siempre (todos sus trozos son seguros con la
    /// cámara a menos de 80 m del centro, export_psp_mapa.py)
    prueba: f32,
    /// distancia máxima (m) de su malla a la del juego (LOD 1 simplificado; 0 = la del juego)
    error: f32,
    /// Grupo de teselas entero en `sub_de` (`agrupar`): distancia a su centro desde la que el GE las dibuja todas tal cual; 0 =
    /// no hay (en el archivo siempre es 0).
    lim: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Lote {
    grupo: u8,
    entrada: u8,
    /// en memoria: 1 = con índices y `primeros` (`leer_malla`); en el archivo, 0
    indices: u16,
    nv: u32,
    ov: u32,
    ni: u32,
    oi: u32,
    /// lado más largo de sus triángulos (unidades del port)
    lado: f32,
    /// su esfera (en el LOD0 cada lote es de un cuadrado de 4 m)
    c: [f32; 3],
    r: f32,
}

const CABECERA: usize = 32;
const TAM_TESELA: usize = 48;
const TAM_LOTE: usize = 40;
/// e00_mapa.bin (versión 3): 1 043 648 bytes; e00_mapa_tex.bin: 1 148 432 bytes (BT3T versión 2, con mipmaps).
static mut MALLAS: Trozo = Trozo::VACIO;
static mut TEXTURAS: Trozo = Trozo::VACIO;
/// Vértices del terreno opaco que ha elegido el usuario (menú "Terreno"; graficos/terreno_seguido.rs).
pub static mut PEDIDA: Lectura = Lectura::Seguido;
/// Los del escenario que se carga: PEDIDA o, si no hay memoria, los normales (main.rs). SEGUIDO, solo con
/// 16 B: tabla de `LoteSeguido`, y por sublista sus vértices y órdenes.
pub static mut LECTURA: Lectura = Lectura::Seguido;
static mut SEGUIDO: Trozo = Trozo::VACIO;
/// ¿El escenario que se carga lleva las capas mezcladas (grupos 3, 4 y 5)? Lo pone main.rs antes de `bytes` con la opción
/// "Transparentes" (Diag::mezclados): sin ellas ni sus vértices ni sus índices ocupan memoria. Al cambiarla se recarga el mapa.
pub static mut MEZCLADOS: bool = DIAG.mezclados;
/// La tabla de `LoteSeguido` del escenario cargado con 16 B (dentro de SEGUIDO).
static mut TABLA_16: *const LoteSeguido = core::ptr::null();
/// Rejilla más gruesa admitida con vértices compactos (1,5 cm).
const PASO_MAX: f32 = 1.0 / 64.0;
/// e<NN>_mapa_tex2.bin: las texturas de la 64 en adelante (texpack.rs no carga más de 64 por paquete; e04, e08, e12,
/// e17 y e27 tienen 71..100). Vacío si el escenario no lo tiene. Igual en Scripts/extraccion/limites_psp.py.
static mut TEXTURAS2: Trozo = Trozo::VACIO;
pub const MAX_TEX_PAQUETE: usize = 64;

/// Las texturas del terreno: la entrada global i es la i % 64 del paquete i / 64 (export_psp_mapa.paquetes).
struct Texturas {
    a: Paquete,
    b: Option<Paquete>,
}

impl Texturas {
    fn de(&self, i: usize) -> Option<(&Paquete, usize)> {
        if i < MAX_TEX_PAQUETE {
            Some((&self.a, i))
        } else {
            self.b.as_ref().map(|b| (b, i - MAX_TEX_PAQUETE))
        }
    }
    fn entrada(&self, i: usize) -> Option<texpack::Entrada> {
        self.de(i).and_then(|(p, k)| p.entrada(k))
    }
    unsafe fn usar(&self, i: usize) -> bool {
        unsafe { self.de(i).is_some_and(|(p, k)| p.usar(k, k)) }
    }
}
/// 5888 (era 8192): la que más tiene es e14, con 5758. Igual en Scripts/extraccion/limites_psp.py.
const MAX_TESELAS: usize = 5888;
/// Sublistas de comandos del GE (hechas al cargar): por tesela y clave (grupo, textura), solo los dibujos de sus lotes
/// de esa clave; la textura la pone `dibujar` una vez por clave para todas las teselas visibles. Cada lote ~6 palabras.
const MAX_LISTAS: usize = 64 * 1024; // palabras (256 KB)
static mut LISTAS: Align16<[u32; MAX_LISTAS]> = Align16([0; MAX_LISTAS]);
#[derive(Clone, Copy)]
struct Sub {
    /// dirección de la sublista
    lista: u32,
    tris: u32,
    lotes: u16,
    clave: u8,
}
const SUB0: Sub = Sub { lista: 0, tris: 0, lotes: 0, clave: 0 };
const MAX_SUBS: usize = 8192; // 8192 (era 16384): e14 llega a 7254 con los grupos que caben en LISTAS
static mut SUBS: [Sub; MAX_SUBS] = [SUB0; MAX_SUBS];
/// Primera sublista de cada tesela y cuántas tiene.
static mut SUB_DE: [(u32, u16); MAX_TESELAS] = [(0, 0); MAX_TESELAS];
/// Claves (grupo, textura) en el orden de dibujo: el grupo 2 primero, luego 3, 4 y 5 (StgModel_Draw); dentro de cada
/// grupo, por textura. CLAVE_DE[grupo - 2][entrada] = su número.
/// 128 (era 64): e08 usa 100 (EXPORTAR_TODO tarea 11); `Sub::clave` es u8. Igual en Scripts/extraccion/limites_psp.py.
const MAX_CLAVES: usize = 128;
static mut CLAVES: [(u8, u8); MAX_CLAVES] = [(0, 0); MAX_CLAVES];
static mut NCLAVES: usize = 0;
static mut CLAVE_DE: [[u8; 256]; 4] = [[0; 256]; 4];
/// Lo que se dibuja en este cuadro, ordenado por clave: dirección de la sublista del GE o, con POR_LOTE, un lote de una
/// tesela que va por la CPU (número en la tabla de lotes).
/// 6656 (era 8192): e14 tiene 6512 lotes, y nunca salen más cosas que lotes.
const MAX_ITEMS: usize = 6656;
static mut ITEMS: [u32; MAX_ITEMS] = [0; MAX_ITEMS];
static mut ITEMS_TMP: [(u8, u32); MAX_ITEMS] = [(0, 0); MAX_ITEMS];
const POR_LOTE: u32 = 0x8000_0000;
/// Teselas que se dibujan en este cuadro: número y si van por la CPU (bit 15).
const MAX_VIS: usize = 4096; // 4096 (era 2048): con el LOD 0 único e14 tiene 4060 teselas y e02 2846
static mut VIS: [u16; MAX_VIS] = [0; MAX_VIS];
const POR_CPU: u16 = 0x8000;
/// En la pila del recorrido: la madre está entera dentro de la vista.
const DENTRO: u16 = 0x8000;
/// Vértices de un lote cercano en espacio de vista y sus planos de fuera (bit p = fuera del plano p).
/// 2048 (era 8192): el lote más grande tiene 1641 (e02); `leer_malla` no admite más.
const MAX_VISTA: usize = 2048;
static mut VISTA: [[f32; 3]; MAX_VISTA] = [[0.0; 3]; MAX_VISTA];
static mut FUERA: [u8; MAX_VISTA] = [0; MAX_VISTA];
/// Marcas de FUERA además de los 5 planos (bits 0..4): x e y aún sin calcular, lejos, detrás del plano cercano.
const SIN_XY: u8 = 0x80;
/// Fuera de los planos de la pantalla (bits 0..3), para descartar sin recortar.
static mut PANT: [u8; MAX_VISTA] = [0; MAX_VISTA];
const PANT_X: f32 = 1.5;
const PANT_Y: f32 = 1.1;
const LEJOS_BIT: u8 = 0x40;
const DETRAS_BIT: u8 = 0x20;
/// Lo que sale del camino de la CPU en este cuadro (y, al cargar, la ventana de lectura de `leer_malla`). Dos copias, una por paridad de cuadro (crate::par): el GE dibuja
/// el cuadro anterior mientras la CPU arma este.
/// 8192 (era 12288): el pico muestreado en los 35 escenarios es de unos 3000 (e08); si se llena, lo que falta no se dibuja.
const MAX_SALIDA: usize = 8192;
static mut SALIDA: Align16<[[V; MAX_SALIDA]; 2]> = Align16([[V0; MAX_SALIDA]; 2]);


/// SALIDA[0] para trabajar al cargar (cielo::ordenar): con el GE parado y sin guardar nada en ella.
pub unsafe fn salida_prestada() -> &'static mut [V] {
    unsafe { &mut (*(&raw mut SALIDA)).0[0] }
}

/// Opciones de diagnóstico del menú Mapa (Docs/escenarios/LOD_PLAN.md, tarea 1): para medir en la PSP real qué parte
/// del terreno cuesta GE. No son del juego.
#[derive(Clone, Copy)]
pub struct Diag {
    /// dibujar el terreno
    pub terreno: bool,
    /// dibujar los grupos mezclados (3, 4 y 5)
    pub mezclados: bool,
    /// recorte de caras traseras en el grupo 2: 0 = no, 1 = de frente las de sentido antihorario, 2 = horario
    /// (el juego no las recorta; se prueba qué sentido tiene el terreno)
    pub caras: u8,
    /// filtro bilineal (como el juego, TEX1 0x60); false = el más cercano
    pub bilineal: bool,
    /// muestrear las texturas; false = solo el color de vértice (mide el coste de leer las texturas)
    pub texturas: bool,
    /// usar los mipmaps de las texturas (BT3T versión 2); false = solo el nivel 0, como el juego
    pub mipmaps: bool,
    /// dibujar el terreno encogido a 4 x 4 píxeles (viewport y recorte): el GE hace los mismos triángulos y vértices
    /// casi sin rellenar; mide si el coste es de triángulos y estados o de píxeles
    pub un_pixel: bool,
    /// recorte del GE por los planos de la vista (GuState::ClipPlanes, main.rs lo activa) mientras se dibuja el
    /// terreno; false = apagado (el camino de la CPU ya se encarga de lo cercano): mide su coste por triángulo
    pub planos_ge: bool,
    /// nivel de mipmap fijo (el 2) en vez de calcularlo el GE (TexLevelMode Auto): mide el coste de ese cálculo
    pub mip_fijo: bool,
}

/// Por defecto (fotos en la PSP, MAPA.md): sin capas mezcladas (casi no se ven y cuestan GE) y sin recortar caras
/// traseras (no ganaba FPS y recortarlas abría la mayor parte de los agujeros del terreno), con mipmaps.
pub const DIAG: Diag =
    Diag { terreno: true, mezclados: false, caras: 0, bilineal: true, texturas: true, mipmaps: true, un_pixel: false,
           planos_ge: true, mip_fijo: false };

/// Texturas que cambian solas (e<NN>_anim.bin, export_psp_mapa.animaciones): los materiales con StgMTexAnim, el reloj
/// de arena de la Habitación del Tiempo y el público del torneo. Registro: entrada, en bucle (si no, de ida y vuelta),
/// pasos de 30 Hz por cuadro, cuadros y sus entradas.
const MAX_ANIM: usize = 16;
static mut ANIM: [[u8; 16]; MAX_ANIM] = [[0; 16]; MAX_ANIM];
static mut NANIM: usize = 0;
/// Pasos de 30 Hz desde la carga.
static mut PASOS: u32 = 0;

/// Un paso de 30 Hz (BtlStage_UpdateTimers), sin la pausa.
pub fn paso() {
    unsafe { PASOS = PASOS.wrapping_add(1) }
    crate::animados::paso();
}

/// La entrada de textura que toca ahora para la entrada `e` (StgModel_Draw, grupo 2).
fn animada(e: u8) -> u8 {
    unsafe {
        let Some(a) = (&(*(&raw const ANIM)))[..NANIM].iter().find(|a| a[0] == e) else { return e };
        let n = a[3] as u32;
        let k = PASOS / a[2] as u32;
        let i = if a[1] != 0 || n < 2 {
            k % n
        } else {
            let j = k % (2 * (n - 1));
            j.min(2 * (n - 1) - j)
        };
        a[4 + i as usize]
    }
}

/// Lee e<NN>_anim.bin; sin archivo o con un dato que no vale, ninguna.
unsafe fn cargar_anim(r: &[u8; 40], tex: &Texturas) {
    unsafe {
        (NANIM, PASOS) = (0, 0);
        let mut b = [0u8; 16 + MAX_ANIM * 16];
        let len = leer(r, &mut b);
        if len < 16 || &b[0..4] != b"BT3N" || rd32(&b, 4) != 1 {
            return;
        }
        let n = rd32(&b, 8) as usize;
        if n > MAX_ANIM || 16 + n * 16 > len {
            return;
        }
        let l = &mut *(&raw mut ANIM);
        for (i, a) in l.iter_mut().enumerate().take(n) {
            a.copy_from_slice(&b[16 + i * 16..32 + i * 16]);
            if a[2] == 0 || a[3] == 0 || a[3] > 12 || a[4..4 + a[3] as usize].iter().any(|&e| tex.entrada(e as usize).is_none()) {
                return;
            }
        }
        NANIM = n;
    }
}

/// Suma un dibujo del terreno a los contadores del cuadro y a los del mapa.
#[inline]
pub fn contar(st: &mut Stats, tris: u32) {
    st.llamadas += 1;
    st.triangulos += tris;
    st.mapa_llam += 1;
    st.mapa_tris += tris;
}

pub struct Escenario {
    tex: Texturas,
    /// teselas del LOD 1 (las raíces: las primeras de la tabla)
    raices: usize,
    /// árboles de e<NN>_arboles.bin (0 si el escenario no tiene) y la entrada de su silueta en `tex`
    arboles: usize,
    silueta: usize,
    /// especies de árbol: la vista desde arriba de cada silueta es su entrada + esto (0 = no hay)
    especies: usize,
    /// partes de e<NN>_obj.bin (0 si el escenario no tiene)
    objetos: usize,
    /// cómo lee el GE lo opaco y, compacto, el paso de la rejilla (graficos/terreno_seguido.rs)
    lectura: Lectura,
    paso: f32,
    /// con las capas mezcladas en memoria (MEZCLADOS al cargarlo)
    mezclados: bool,
}

// ---- árboles (no es del juego: export_psp_mapa.py / arboles_mapa.py). Solo el visible más cercano a la cámara se
// dibuja de verdad (con la copa aclarada); los demás, como una silueta (un rectángulo vertical que mira a la cámara)

#[repr(C)]
#[derive(Clone, Copy)]
struct Arbol {
    /// pie del tronco (unidades del port)
    pie: [f32; 3],
    /// medidas de la silueta (m)
    ancho: f32,
    alto: f32,
    /// color de vértice de la silueta (ABGR, 128 = 1.0)
    color: u32,
    lote0: u32,
    nlotes: u16,
    /// su silueta es la entrada `Escenario::silueta` + especie
    especie: u16,
    /// esfera del árbol de verdad
    c: [f32; 3],
    r: f32,
}
const TAM_ARBOL: usize = 48;
/// Igual en Scripts/extraccion/arboles_auto.py.
const MAX_ARBOLES: usize = 96;
/// e00_arboles.bin (BT3A versión 1): 273 280 bytes con la copa entera.
static mut ARBOLES: Trozo = Trozo::VACIO;
/// La vista de cada árbol (a ras de suelo o desde arriba) y su fundido (impostor.rs).
static mut VISTAS_ARBOLES: [crate::impostor::Vista; MAX_ARBOLES] = [crate::impostor::Vista::NUEVA; MAX_ARBOLES];
/// Las siluetas del cuadro (2 triángulos cada una, 4 las que cambian de vista). Dos copias, una por paridad de cuadro (como SALIDA).
static mut SILUETAS: Align16<[[V; MAX_ARBOLES * 12]; 2]> = Align16([[V0; MAX_ARBOLES * 12]; 2]);

// ---- objetos rompibles (export_psp_mapa.py / objetos_mapa.py)

/// Una versión (entera o rota) de un objeto rompible, o el modelo sencillo de un grupo de ellos (`rota` = DE_LEJOS).
#[repr(C)]
#[derive(Clone, Copy)]
struct Parte {
    c: [f32; 3],
    r: f32,
    lote0: u32,
    nlotes: u16,
    objeto: u16,
    rota: u16,
    /// entrada de su impostor (8 vistas en 2 x 4: las 4 últimas, desde arriba); SIN_IMPOSTOR = siempre de verdad
    impostor: u16,
    pie: [f32; 3],
    ancho: f32,
    alto: f32,
    color: u32,
    /// lotes de su tapa del suelo (tapas_mapa.py): solo se dibuja con el impostor, que visto desde arriba no tapa el
    /// agujero que el terreno del juego tiene debajo
    tapa0: u32,
    tapas: u32,
    /// con DE_LEJOS, los objetos que sustituye (bit = número; 0: solo el suyo, `Parte::suelto`); si no, las vistas de su impostor (impostor::Vistas::de)
    grupo: u32,
}
const TAM_PARTE: usize = 64;
const SIN_IMPOSTOR: u16 = 0xffff;
/// `Parte::rota` de un modelo sencillo (no es del juego; petición del usuario, 25-12-2026): una malla con una sola textura que se dibuja en
/// lugar de los objetos de `grupo`, enteros o rotos, con la cámara a más de `ancho` metros, o a más de `alto` si no es el más cercano de su
/// tipo (`color`; ver `Parte::regla`). Sus lotes son trozos (impostor.rs `trozo`): el de un
/// objeto que se rompe se desvanece y deja ver el hueco.
const DE_LEJOS: u16 = 2;
/// `Parte::rota` de una sombra en el suelo (export_psp_sombras.py; petición del usuario, 25-12-2026): la de los objetos de `grupo` (bit 0 = `objeto`), siempre, salvo
/// con las capas mezcladas, que traen las del juego. `impostor`: su textura, o SIN_IMPOSTOR. Lotes: 0, todo junto, de lejos y sin nada roto; 1 + j, el trozo j
/// (impostor.rs `trozo`), que se desvanece con su objeto; con un solo lote, el de su objeto.
const SOMBRA: u16 = 3;
/// Lo oscura que es (0..255), como el alfa de sus vértices.
const NEGRO: f32 = 128.0;
/// Se dibujan encogidas hacia el ojo por uno de estos tantos, según lo que distingue la profundidad donde están
/// (`profundidad::separa`): van a ras de suelo, y así ganan en profundidad sin cambiar de sitio en la pantalla
/// (sceGuDepthOffset estropea la profundidad del resto del cuadro).
const SOMBRA_CERCA: [f32; 4] = [0.997, 0.994, 0.99, 0.985];
/// `Parte::rota` de un objeto animado del escenario (StgModel_DrawAnims; las palmeras de Kami's Lookout, export_psp_mecidos.py), mientras está
/// entero. Lotes: 0, los huesos y cuántos vértices tiene el otro; 1, vértices con pesos (TIPO_HUESOS), copiados tal cual. Sin impostor: su malla ya tiene muy pocos
/// triángulos.
const MECIDO: u16 = 4;
const TAM_HUESOS: usize = 28;
const TIPO_HUESOS: VertexType = VertexType::from_bits_truncate(VertexType::WEIGHT_8BIT.bits() | VertexType::WEIGHTS3.bits() | TIPO.bits());

/// El vaivén, precalculado al cargar (todos los MECIDO de un escenario llevan el mismo).
static mut POSTURAS: [crate::impostor::Postura; crate::impostor::MAX_POSTURAS] = [[[0.0; 4]; 3]; crate::impostor::MAX_POSTURAS];

/// Los huesos de un MECIDO y los vértices de su malla.
unsafe fn mecido(q: &Parte) -> (crate::impostor::Vaiven, usize) {
    unsafe {
        let l = &lotes_objetos()[q.lote0 as usize];
        let p = crate::reserva_esc::ver(&raw const OBJETOS).as_ptr().add(l.ov as usize);
        let f = core::slice::from_raw_parts(p as *const f32, 7);
        let n = *(p.add(28) as *const u32) as usize;
        (crate::impostor::Vaiven { alto: [f[0], f[1], f[2]], giro: [f[3], f[4], f[5]], pasos: f[6] }, n)
    }
}
/// Cuándo se rompió cada objeto, para desvanecer su trozo.
static mut CAIDAS: crate::impostor::Caidas = crate::impostor::Caidas::NUEVAS;
/// Entera y rota de cada objeto (destructibles::MAX_OBJ).
const MAX_PARTES: usize = 192;
/// Carteles a la vez.
const MAX_LEJANOS: usize = 64;
static mut OBJETOS: Trozo = Trozo::VACIO;
/// Los impostores del cuadro. Dos copias, una por paridad de cuadro (como SALIDA).
/// Hasta dos vistas de cada uno (impostor.rs).
static mut IMPOSTORES: Align16<[[V; MAX_LEJANOS * 12]; 2]> = Align16([[V0; MAX_LEJANOS * 12]; 2]);
/// La vista de cada objeto y su fundido.
static mut VISTAS: [crate::impostor::Vista; crate::destructibles::MAX_OBJ] =
    [crate::impostor::Vista::NUEVA; crate::destructibles::MAX_OBJ];
/// Un objeto pasa a impostor cuando su lado mayor se ve con menos píxeles que los 64 de cada vista: a más de este tanto de
/// su lado (K_PX píxeles por metro a 1 m).
const LEJOS_IMPOSTOR: f32 = K_PX / 64.0;
/// En ITEMS, con POR_LOTE: el lote es de OBJETOS.
const POR_OBJETO: u32 = 0x4000_0000;

/// Qué objeto de cada tipo lleva hoy el modelo del juego, y cuáles iban con el sencillo en el cuadro anterior.
static mut CERCANOS: crate::impostor::Cercanos = crate::impostor::Cercanos::NUEVOS;
static mut SENCILLOS: u64 = 0;
/// Un árbol a menos de esto (m) siempre va con el modelo del juego.
const ARBOL_CERCA: f32 = 15.0;

impl Parte {
    /// (tipo, distancia mínima, distancia máxima) de lo que sigue la regla del más cercano: los modelos sencillos (`color`, `alto` y `ancho`) y los
    /// árboles que comparten textura.
    fn regla(&self) -> Option<(u32, f32, f32)> {
        if self.rota == DE_LEJOS {
            Some((self.color, self.alto, self.ancho))
        } else if self.rota == 0 && self.impostor != SIN_IMPOSTOR && self.grupo & 0xff == 8 {
            Some((0x1_0000 | self.impostor as u32, ARBOL_CERCA, self.ancho.max(self.alto) * LEJOS_IMPOSTOR))
        } else {
            None
        }
    }
    /// Un modelo sencillo de un solo objeto (export_psp_impostores_ciudad.py, export_psp_sencillos.py): un lote por textura, solo por la versión entera. Al romperse se desvanece
    /// sobre la rota del juego.
    fn suelto(&self) -> bool {
        self.rota == DE_LEJOS && self.grupo == 0
    }
    /// Los objetos que sustituye un modelo sencillo.
    fn sustituye(&self) -> u64 {
        if self.suelto() { 1 << self.objeto } else { self.grupo as u64 }
    }
}

unsafe fn partes() -> &'static [Parte] {
    unsafe {
        let b = crate::reserva_esc::ver(&raw const OBJETOS);
        core::slice::from_raw_parts(b.as_ptr().add(CABECERA) as *const Parte, rd32(b, 8) as usize)
    }
}

unsafe fn lotes_objetos() -> &'static [Lote] {
    unsafe {
        let b = crate::reserva_esc::ver(&raw const OBJETOS);
        let n = rd32(b, 8) as usize;
        core::slice::from_raw_parts(b.as_ptr().add(CABECERA + n * TAM_PARTE) as *const Lote, rd32(b, 12) as usize)
    }
}

/// Carga e<NN>_obj.bin: cuántas partes. 0 si no está o no es válido.
unsafe fn cargar_objetos(tex: &Texturas) -> usize {
    unsafe {
        const _: () = assert!(core::mem::size_of::<Parte>() == TAM_PARTE);
        let buf = crate::reserva_esc::ver(&raw const OBJETOS);
        buf[..CABECERA].fill(0);
        let len = leer_malla(archivos::OBJETOS, b"BT3O", 2, TAM_PARTE, buf);
        if len < CABECERA {
            buf[..CABECERA].fill(0);
            return 0;
        }
        let (n, nl) = (rd32(buf, 8) as usize, rd32(buf, 12) as usize);
        let mal = n > MAX_PARTES || CABECERA + n * TAM_PARTE + nl * TAM_LOTE > len
            || partes().iter().any(|p| {
                !(p.c.iter().chain(&p.pie).all(|x| x.is_finite()) && p.r.is_finite() && p.ancho.is_finite() && p.alto.is_finite())
                    || p.lote0 as usize + p.nlotes as usize > nl
                    || (p.tapa0 as usize).saturating_add(p.tapas as usize) > nl || p.objeto as usize >= crate::destructibles::MAX_OBJ
                    || (p.impostor != SIN_IMPOSTOR && tex.entrada(p.impostor as usize).is_none())
            })
            || lotes_objetos().iter().any(|l| {
                !(2..=5).contains(&l.grupo) || tex.entrada(l.entrada as usize).is_none()
                    || !(l.c.iter().all(|x| x.is_finite()) && l.r.is_finite() && l.lado.is_finite())
            });
        let mal = mal || partes().iter().filter(|p| p.rota == MECIDO).any(|p| {
            p.nlotes != 2 || lotes_objetos()[p.lote0 as usize].ni < 6 || {
                let (v, n) = mecido(p);
                let l = &lotes_objetos()[p.lote0 as usize + 1];
                !(v.alto.iter().chain(&v.giro).all(|x| x.is_finite()) && (1.0..=crate::impostor::MAX_POSTURAS as f32).contains(&v.pasos))
                    || n > 0xffff || n * TAM_HUESOS > l.ni as usize * core::mem::size_of::<V>()
            }
        });
        if mal {
            buf[..CABECERA].fill(0);
            crate::registro::linea(&[b"objetos rompibles: datos"]);
            return 0;
        }
        if let Some(p) = partes().iter().find(|p| p.rota == MECIDO) {
            mecido(p).0.posturas(&mut *(&raw mut POSTURAS));
        }
        sys::sceKernelDcacheWritebackRange(buf.as_ptr() as *const c_void, len as u32);
        n
    }
}

/// Los dos triángulos de un impostor con la imagen [u0, u1] x [v0, v1] (impostor::esquinas).
fn cartel(pie: [f32; 3], ancho: f32, alto: f32, color: u32, ojo: [f32; 3], arriba: bool, uv: [f32; 4]) -> [V; 6] {
    let Some(q) = crate::impostor::esquinas(pie, ancho, alto, ojo, arriba) else { return [V0; 6] };
    let e = |k: usize, u: f32, v: f32| V { u, v, color, x: q[k][0], y: q[k][1], z: q[k][2] };
    let (bi, bd) = (e(0, uv[0], uv[3]), e(1, uv[1], uv[3]));
    let (ai, ad) = (e(2, uv[0], uv[2]), e(3, uv[1], uv[2]));
    [bi, bd, ad, bi, ad, ai]
}

/// El ojo en el mundo: la vista es ojo -> R (p - ojo), ojo = -R^T t.
pub fn ojo_de(vista: &ScePspFMatrix4) -> [f32; 3] {
    let t = [vista.w.x, vista.w.y, vista.w.z];
    let eje = |c: &sys::ScePspFVector4| -(c.x * t[0] + c.y * t[1] + c.z * t[2]);
    [eje(&vista.x), eje(&vista.y), eje(&vista.z)]
}

unsafe fn arboles() -> &'static [Arbol] {
    unsafe {
        let b = crate::reserva_esc::ver(&raw const ARBOLES);
        core::slice::from_raw_parts(b.as_ptr().add(CABECERA) as *const Arbol, rd32(b, 8) as usize)
    }
}

unsafe fn lotes_arboles() -> &'static [Lote] {
    unsafe {
        let b = crate::reserva_esc::ver(&raw const ARBOLES);
        let n = rd32(b, 8) as usize;
        core::slice::from_raw_parts(b.as_ptr().add(CABECERA + n * TAM_ARBOL) as *const Lote, rd32(b, 12) as usize)
    }
}

/// Carga e<NN>_arboles.bin: (árboles, entrada de la silueta). (0, 0) si no está o no es válido (se comprueba como el
/// terreno: cada árbol, lote, índice y entrada de textura cabe en lo leído).
unsafe fn cargar_arboles(tex: &Texturas) -> (usize, usize, usize) {
    unsafe {
        let falla = |motivo: &[u8]| {
            crate::registro::linea(&[b"arboles: ", motivo]);
            (0, 0, 0)
        };
        let buf = crate::reserva_esc::ver(&raw const ARBOLES);
        // vacío por si no se carga: arboles() y lotes_arboles() leen la cabecera
        buf[..CABECERA].fill(0);
        let len = leer_malla(archivos::ARBOLES, b"BT3A", 1, TAM_ARBOL, buf);
        if len < CABECERA {
            buf[..CABECERA].fill(0);
            return falla(b"no hay o cabecera");
        }
        const _: () = assert!(core::mem::size_of::<Arbol>() == TAM_ARBOL);
        let (n, nl, sil) = (rd32(buf, 8) as usize, rd32(buf, 12) as usize, rd32(buf, 16) as usize);
        let especies = rd32(buf, 20) as usize;
        let mal = n > MAX_ARBOLES || especies > MAX_ARBOLES || CABECERA + n * TAM_ARBOL + nl * TAM_LOTE > len || tex.entrada(sil).is_none()
            || arboles().iter().any(|a| {
                tex.entrada(sil + a.especie as usize).is_none() || tex.entrada(sil + especies + a.especie as usize).is_none() ||
                !(a.pie.iter().chain(a.c.iter()).all(|x| x.is_finite()) && a.r.is_finite() && a.ancho > 0.0
                    && a.alto > 0.0 && a.ancho.is_finite() && a.alto.is_finite())
                    || a.lote0 as usize + a.nlotes as usize > nl
            })
            || lotes_arboles().iter().any(|l| {
                l.grupo != 2 || tex.entrada(l.entrada as usize).is_none()
                    || !(l.c.iter().all(|x| x.is_finite()) && l.r.is_finite() && l.lado.is_finite())
            });
        if mal {
            buf[..CABECERA].fill(0);
            return falla(b"datos");
        }
        // el GE lee los vértices por DMA
        sys::sceKernelDcacheWritebackRange(buf.as_ptr() as *const c_void, len as u32);
        (n, sil, especies)
    }
}

pub fn rd32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

pub unsafe fn leer(ruta: &[u8], buf: &mut [u8]) -> usize {
    unsafe {
        let fd = crate::mods::abrir(ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return 0;
        }
        let n = sys::sceIoRead(fd, buf.as_mut_ptr() as *mut c_void, buf.len() as u32);
        sys::sceIoClose(fd);
        n.max(0) as usize
    }
}

pub fn ruta(out: &mut [u8; 40], esc: u8, resto: &[u8]) {
    let mut n = 0;
    for &b in b"assets/e".iter().chain([b'0' + esc / 10, b'0' + esc % 10].iter()).chain(resto.iter()) {
        out[n] = b;
        n += 1;
    }
    out[n] = 0;
}

/// Lee una malla del exportador (`marca` y versión; `ob` = bytes de cada tesela o árbol, antes de la tabla de lotes) y deja en
/// `buf` la cabecera, las tablas y cada lote con sus vértices seguidos, sus índices y `primeros` (terreno_seguido::tam_lote;
/// l.ov y l.oi pasan a apuntar ahí). Del terreno, los lotes que nunca pasan por la CPU van sin índices ni `primeros`
/// (terreno_seguido::pasa_por_cpu) y las capas mezcladas, si no hay MEZCLADOS, no se leen (nv = ni = 0). `buf` vacío: solo mide.
/// Devuelve los bytes usados, 0 si no vale. El archivo se lee por ventanas en SALIDA, que al medir guarda las marcas de los lotes:
/// el GE tiene que estar parado (main.rs, esperar_ge antes de medir y de cargar).
unsafe fn leer_malla(k: usize, marca: &[u8; 4], version: u32, ob: usize, buf: &mut [u8]) -> usize {
    unsafe {
        if archivos::tam(k) == 0 {
            return 0;
        }
        let ventana = core::slice::from_raw_parts_mut(&raw mut SALIDA as *mut u8, core::mem::size_of::<[[V; MAX_SALIDA]; 2]>());
        leer_malla_de(archivos::fd(k), marca, version, ob, buf, ventana).unwrap_or(0)
    }
}

/// `leer_malla` con su ventana.
unsafe fn leer_malla_de(fd: sys::SceUid, marca: &[u8; 4], version: u32, ob: usize, buf: &mut [u8], ventana: &mut [u8]) -> Option<usize> {
    unsafe {
        let leer_en = |pos: usize, p: *mut u8, n: usize| -> Option<()> {
            sys::sceIoLseek32(fd, pos as i32, sys::IoWhence::Set);
            (sys::sceIoRead(fd, p as *mut c_void, n as u32) == n as i32).then_some(())
        };
        let total = sys::sceIoLseek32(fd, 0, sys::IoWhence::End).max(0) as usize;
        let mut cab = [0u8; CABECERA];
        leer_en(0, cab.as_mut_ptr(), CABECERA)?;
        if &cab[0..4] != marca || rd32(&cab, 4) != version {
            return None;
        }
        let (nob, nl) = (rd32(&cab, 8) as usize, rd32(&cab, 12) as usize);
        let t_lotes = CABECERA + nob.saturating_mul(ob);
        let fin = t_lotes.saturating_add(nl.saturating_mul(TAM_LOTE));
        if fin > total {
            return None;
        }
        let mut dest = (fin + 15) & !15;
        let terreno = marca == b"BT3M";
        let mezclados = marca == b"BT3A" || *(&raw const MEZCLADOS);
        if buf.is_empty() {
            // SALIDA[0]: por lote, 1 = con índices; SALIDA[1]: las teselas por trozos
            const MITAD: usize = core::mem::size_of::<[V; MAX_SALIDA]>();
            if nl > MITAD {
                return None;
            }
            let marcas = core::slice::from_raw_parts_mut(&raw mut SALIDA as *mut u8, nl);
            marcas.fill(!terreno as u8);
            let ts = (&raw mut SALIDA as *mut u8).add(MITAD);
            const TROZO: usize = MITAD / TAM_TESELA;
            for i in (0..if terreno { nob } else { 0 }).step_by(TROZO) {
                let n = (nob - i).min(TROZO);
                leer_en(CABECERA + i * TAM_TESELA, ts, n * TAM_TESELA)?;
                for t in core::slice::from_raw_parts(ts as *const Tesela, n) {
                    if seg::pasa_por_cpu(t.hijas, t.prueba) {
                        marcas.get_mut(t.lote0 as usize..(t.lote0 as usize).saturating_add(t.nlotes as usize))?.fill(1);
                    }
                }
            }
            let mut b = [0u8; TAM_LOTE * 32];
            for i in (0..nl).step_by(32) {
                let n = (nl - i).min(32);
                leer_en(t_lotes + i * TAM_LOTE, b.as_mut_ptr(), n * TAM_LOTE)?;
                for k in 0..n {
                    let (nv, ni) = (rd32(&b, k * TAM_LOTE + 4) as usize, rd32(&b, k * TAM_LOTE + 12) as usize);
                    if !seg::se_carga(b[k * TAM_LOTE], mezclados) {
                        continue;
                    }
                    if nv > MAX_VISTA || ni > 0xffff {
                        return None;
                    }
                    dest += seg::bytes_lote(nv, ni, marcas[i + k] != 0);
                }
            }
            return Some(dest);
        }
        if fin > buf.len() {
            return None;
        }
        leer_en(0, buf.as_mut_ptr(), fin)?;
        let base = buf.as_mut_ptr();
        let largo = buf.len();
        let ls = core::slice::from_raw_parts_mut(base.add(t_lotes) as *mut Lote, nl);
        ls.iter_mut().for_each(|l| l.indices = !terreno as u16);
        if terreno {
            for t in core::slice::from_raw_parts(base.add(CABECERA) as *const Tesela, nob) {
                if seg::pasa_por_cpu(t.hijas, t.prueba) {
                    ls.get_mut(t.lote0 as usize..(t.lote0 as usize).saturating_add(t.nlotes as usize))?
                        .iter_mut().for_each(|l| l.indices = 1);
                }
            }
        }
        let cabe = ventana.len();
        let ventana = ventana.as_mut_ptr();
        let (mut v0, mut v1) = (0usize, 0usize); // trozo del archivo que hay en la ventana
        for l in ls.iter_mut() {
            if !seg::se_carga(l.grupo, mezclados) {
                (l.nv, l.ov, l.ni, l.oi) = (0, 0, 0, 0);
                continue;
            }
            let (nv, ov, ni, oi) = (l.nv as usize, l.ov as usize, l.ni as usize, l.oi as usize);
            // el exportador escribe cada lote seguido: vértices y detrás índices
            if nv > MAX_VISTA || ni > 0xffff || ni % 3 != 0 || ov % 16 != 0 || oi % 2 != 0 || oi > total || ov > oi
                || oi < ov + nv * 24 || oi + ni * 2 > total || oi + ni * 2 - ov > cabe {
                return None;
            }
            let hasta = oi + ni * 2;
            if ov < v0 || hasta > v1 {
                (v0, v1) = (ov, total.min(ov + cabe));
                leer_en(v0, ventana, v1 - v0)?;
            }
            // ov y la ventana van a múltiplos de 16: alineado
            let vs = core::slice::from_raw_parts(ventana.add(ov - v0) as *const Vf, nv);
            let ix = core::slice::from_raw_parts(ventana.add(oi - v0) as *const u16, ni);
            let (d_ix, d_pr, _) = seg::tam_lote(nv, ni);
            let tam = seg::bytes_lote(nv, ni, l.indices != 0);
            if dest + tam > largo || ix.iter().any(|&i| i as usize >= nv) {
                return None;
            }
            let p = base.add(dest);
            seg::seguido(vs, ix, core::slice::from_raw_parts_mut(p as *mut Vf, ni));
            if l.indices != 0 {
                core::ptr::copy_nonoverlapping(ix.as_ptr(), p.add(d_ix) as *mut u16, ni);
                seg::primeros(ix, core::slice::from_raw_parts_mut(p.add(d_pr) as *mut u16, nv));
            }
            (l.ov, l.oi) = (dest as u32, if l.indices != 0 { (dest + d_ix) as u32 } else { 0 });
            dest += tam;
        }
        Some(dest)
    }
}

/// Los vértices seguidos de un lote leído por `leer_malla`.
unsafe fn seguidos<'a>(base: *const u8, l: &Lote) -> &'a [Vf] {
    unsafe { core::slice::from_raw_parts(base.add(l.ov as usize) as *const Vf, l.ni as usize) }
}

unsafe fn teselas() -> &'static [Tesela] {
    unsafe {
        let b = crate::reserva_esc::ver(&raw const MALLAS);
        core::slice::from_raw_parts(b.as_ptr().add(CABECERA) as *const Tesela, rd32(b, 8) as usize)
    }
}

unsafe fn lotes() -> &'static [Lote] {
    unsafe {
        let b = crate::reserva_esc::ver(&raw const MALLAS);
        let nt = rd32(b, 8) as usize;
        core::slice::from_raw_parts(b.as_ptr().add(CABECERA + nt * TAM_TESELA) as *const Lote, rd32(b, 12) as usize)
    }
}

/// Bytes de los trozos del terreno en la reserva del escenario (reserva_esc): las texturas, el archivo + 16 (un búfer lleno no
/// se distingue de un archivo que no cabe); las mallas, lo que mide `leer_malla`; los árboles, al menos su cabecera; el segundo
/// paquete de texturas, 0 si no está.
unsafe fn tamanos(esc: u8) -> (usize, usize, usize, usize, usize) {
    unsafe {
        archivos::abrir(esc);
        let t = archivos::tam(archivos::TEX) + 16;
        let t2 = match archivos::tam(archivos::TEX2) {
            0 => 0,
            n => n + 16,
        };
        let m = leer_malla(archivos::MAPA, b"BT3M", 3, TAM_TESELA, &mut []).max(CABECERA);
        let a = leer_malla(archivos::ARBOLES, b"BT3A", 1, TAM_ARBOL, &mut []).max(CABECERA);
        (t, t2, m, a, leer_malla(archivos::OBJETOS, b"BT3O", 2, TAM_PARTE, &mut []).max(CABECERA))
    }
}

/// Memoria de más de la lectura pedida: triángulos y lotes del grupo 2 según la tabla del archivo.
unsafe fn extra(esc: u8) -> usize {
    unsafe {
        let l = *(&raw const LECTURA);
        if l == Lectura::Seguido {
            return 0;
        }
        let mut r = [0u8; 40];
        ruta(&mut r, esc, b"_mapa.bin");
        let fd = crate::mods::abrir(r.as_ptr(), IoOpenFlags::RD_ONLY, 0o777);
        if fd.0 < 0 {
            return 0;
        }
        let mut b = [0u8; TAM_LOTE * 32];
        let (mut tris, mut lotes) = (0usize, 0usize);
        if sys::sceIoRead(fd, b.as_mut_ptr() as *mut c_void, CABECERA as u32) == CABECERA as i32 {
            let (nt, mut nl) = (rd32(&b, 8) as usize, rd32(&b, 12) as usize);
            lotes = nl;
            sys::sceIoLseek32(fd, (CABECERA + nt * TAM_TESELA) as i32, sys::IoWhence::Set);
            while nl > 0 {
                let n = nl.min(32);
                if sys::sceIoRead(fd, b.as_mut_ptr() as *mut c_void, (n * TAM_LOTE) as u32) != (n * TAM_LOTE) as i32 {
                    break;
                }
                for k in 0..n {
                    if b[k * TAM_LOTE] == 2 {
                        tris += rd32(&b, k * TAM_LOTE + 12) as usize / 3;
                    }
                }
                nl -= n;
            }
        }
        sys::sceIoClose(fd);
        seg::bytes_extra(l, tris, lotes) + 64
    }
}

/// Lo que pide el terreno de `esc` a reserva_esc::reservar.
pub unsafe fn bytes(esc: u8) -> usize {
    unsafe {
        let (t, t2, m, a, o) = tamanos(esc);
        medida(t) + medida(t2) + medida(m) + medida(a) + medida(o) + medida(extra(esc))
    }
}

/// Suelta los trozos de la reserva: antes de `reserva_esc::liberar`, para que nada apunte a memoria liberada.
pub unsafe fn vaciar() {
    unsafe {
        *(&raw mut MALLAS) = Trozo::VACIO;
        *(&raw mut TEXTURAS) = Trozo::VACIO;
        *(&raw mut TEXTURAS2) = Trozo::VACIO;
        *(&raw mut ARBOLES) = Trozo::VACIO;
        *(&raw mut OBJETOS) = Trozo::VACIO;
        *(&raw mut SEGUIDO) = Trozo::VACIO;
    }
}

/// Carga el terreno del escenario `esc` y hace las listas del GE de cada tesela. None si faltan los archivos o no
/// son válidos (se comprueba que cada tesela, cada lote, cada índice y cada entrada de textura caben en lo leído).
/// Fuera del cuadro (las listas se hacen con sceGuStart(Call), que vuelve a la lista anterior al terminar). Toma
/// sus búferes de la reserva del escenario, que quien llama pidió antes con `bytes`.
pub unsafe fn cargar(esc: u8) -> Option<Escenario> {
    unsafe {
        let mut r = [0u8; 40];
        let falla = |motivo: &[u8]| {
            crate::registro::linea(&[b"escenario: ", motivo]);
            None
        };
        let (t, t2, m, a, o) = tamanos(esc);
        if !(tomar_en(crate::reserva_esc::Parte::Soltable, &raw mut TEXTURAS, t) && (t2 == 0 || tomar_en(crate::reserva_esc::Parte::Soltable, &raw mut TEXTURAS2, t2))
            && tomar_en(crate::reserva_esc::Parte::Soltable, &raw mut MALLAS, m) && tomar_en(crate::reserva_esc::Parte::Soltable, &raw mut ARBOLES, a)
            && tomar_en(crate::reserva_esc::Parte::Soltable, &raw mut OBJETOS, o)) {
            return falla(b"reserva");
        }
        // las capas mezcladas y lo cercano van siempre con 24 B
        let mut lectura = *(&raw const LECTURA);
        let n_extra = extra(esc);
        if lectura == Lectura::Seguido16 && !(n_extra > 0 && tomar_en(crate::reserva_esc::Parte::Soltable, &raw mut SEGUIDO, n_extra)) {
            return falla(b"reserva de los 16 bits");
        }
        let Some(pa) = texpack::cargar_mapa(archivos::TEX, crate::reserva_esc::ver(&raw const TEXTURAS)) else { return falla(b"texturas") };
        let pb = if t2 == 0 {
            None
        } else {
            let Some(pb) = texpack::cargar_mapa(archivos::TEX2, crate::reserva_esc::ver(&raw const TEXTURAS2)) else {
                return falla(b"texturas 2")
            };
            Some(pb)
        };
        let tex = Texturas { a: pa, b: pb };
        ruta(&mut r, esc, b"_anim.bin");
        cargar_anim(&r, &tex);
        let buf = crate::reserva_esc::ver(&raw const MALLAS);
        let len = leer_malla(archivos::MAPA, b"BT3M", 3, TAM_TESELA, buf);
        if len < CABECERA {
            return falla(b"cabecera");
        }
        let (nt, nl, raices) = (rd32(buf, 8) as usize, rd32(buf, 12) as usize, rd32(buf, 16) as usize);
        const _: () = assert!(core::mem::size_of::<Tesela>() == TAM_TESELA && core::mem::size_of::<Lote>() == TAM_LOTE);
        if nt > MAX_TESELAS || raices > nt || CABECERA + nt * TAM_TESELA + nl * TAM_LOTE > len {
            return falla(b"tablas");
        }
        for (i, t) in teselas().iter().enumerate() {
            // las hijas van siempre después (el recorrido no puede dar vueltas)
            if !(t.c.iter().all(|x| x.is_finite()) && t.r.is_finite() && t.lado.is_finite() && t.prueba.is_finite()
                && t.error.is_finite() && t.error >= 0.0)
                || t.lote0 as usize + t.nlotes as usize > nl || t.opacos > t.nlotes
                || (t.hijas > 0 && (t.hija0 as usize <= i || t.hija0 as usize + t.hijas as usize > nt)) {
                return falla(b"tesela");
            }
        }
        for l in lotes() {
            if !(2..=5).contains(&l.grupo) || tex.entrada(l.entrada as usize).is_none()
                || !(l.c.iter().all(|x| x.is_finite()) && l.r.is_finite()) {
                return falla(b"lote");
            }
        }
        let mezclados = *(&raw const MEZCLADOS);
        if !mezclados {
            // las capas mezcladas no se cargaron: fuera de las teselas (van detrás de los opacos), para que nada llegue a ellas
            for t in core::slice::from_raw_parts_mut(buf.as_mut_ptr().add(CABECERA) as *mut Tesela, nt) {
                let ls = &lotes()[t.lote0 as usize..t.lote0 as usize + t.nlotes as usize];
                if ls.iter().enumerate().any(|(k, l)| (k < t.opacos as usize) != (l.grupo == 2)) {
                    return falla(b"orden de los lotes");
                }
                t.nlotes = t.opacos;
            }
        }
        // vértices compactos: el paso con el que caben todas las teselas, y toda la malla a esa rejilla (el camino de la
        // CPU y las capas mezcladas siguen con ella: los bordes tienen que coincidir)
        let mut paso = seg::PASO;
        if lectura == Lectura::Seguido16 {
            let vs_de = |l: &Lote| core::slice::from_raw_parts_mut(buf.as_ptr().add(l.ov as usize) as *mut Vf, l.ni as usize);
            let caben = |paso: f32| teselas().iter().all(|t| {
                let o = seg::origen(t.c);
                lotes()[t.lote0 as usize..t.lote0 as usize + t.nlotes as usize].iter()
                    .all(|l| l.grupo != 2 || vs_de(l).iter().all(|v| seg::cabe(v.p, o, paso)))
            });
            while paso <= PASO_MAX && !caben(paso) {
                paso *= 2.0;
            }
            if paso > PASO_MAX {
                crate::registro::linea(&[b"terreno: teselas demasiado grandes para 16 bits, con 24 bytes"]);
                lectura = Lectura::Seguido;
            } else {
                for l in lotes() {
                    vs_de(l).iter_mut().for_each(|v| v.p = seg::redondear(v.p, paso));
                }
            }
        }
        // el GE lee MALLAS por DMA: lo leído no puede quedarse solo en la caché de datos
        sys::sceKernelDcacheWritebackRange(buf.as_ptr() as *const c_void, len as u32);
        let objetos = cargar_objetos(&tex);
        // claves (grupo, textura) en orden de dibujo
        let (claves, clave_de) = (&mut *(&raw mut CLAVES), &mut *(&raw mut CLAVE_DE));
        let mut hay = [[false; 256]; 4];
        for l in lotes().iter().chain(lotes_objetos()).filter(|l| seg::se_carga(l.grupo, mezclados)) {
            hay[l.grupo as usize - 2][l.entrada as usize] = true;
        }
        let mut nc = 0usize;
        for g in 0..4 {
            for e in 0..256 {
                if hay[g][e] {
                    if nc == MAX_CLAVES {
                        return falla(b"claves");
                    }
                    claves[nc] = (g as u8 + 2, e as u8);
                    clave_de[g][e] = nc as u8;
                    nc += 1;
                }
            }
        }
        NCLAVES = nc;
        // sublistas del GE: por tesela y clave, solo los dibujos (el estado de cada grupo y la textura los pone
        // `dibujar` antes de llamarlas)
        let listas = &mut (*(&raw mut LISTAS)).0;
        // se escriben por la dirección sin caché: antes, fuera de la caché lo que haya de LISTAS (una línea sucia
        // escrita después en memoria las pisaría)
        sys::sceKernelDcacheWritebackInvalidateRange(listas.as_ptr() as *const c_void, (MAX_LISTAS * 4) as u32);
        let (subs, sub_de) = (&mut *(&raw mut SUBS), &mut *(&raw mut SUB_DE));
        let base = buf.as_ptr();
        let mut usadas = 0usize; // palabras de LISTAS
        let mut nsub = 0usize;
        // SEGUIDO (16 B): la tabla por lote y, detrás, por sublista sus vértices y sus órdenes, cada cosa en líneas de caché suyas
        // (la reserva alinea a 16: aquí, a 64)
        let sbuf = crate::reserva_esc::ver(&raw const SEGUIDO);
        let sbuf = { let d = (sbuf.as_ptr() as usize).wrapping_neg() & 63; if sbuf.len() > d { &mut sbuf[d..] } else { sbuf } };
        TABLA_16 = sbuf.as_ptr() as *const LoteSeguido;
        let tabla = sbuf.as_mut_ptr() as *mut LoteSeguido;
        let mut su = (nl * core::mem::size_of::<LoteSeguido>() + 63) & !63;
        if lectura == Lectura::Seguido16 {
            sys::sceKernelDcacheWritebackInvalidateRange(sbuf.as_ptr() as *const c_void, sbuf.len() as u32);
            core::ptr::write_bytes(tabla, 0, nl);
        }
        for (i, t) in teselas().iter().enumerate() {
            let ls = &lotes()[t.lote0 as usize..t.lote0 as usize + t.nlotes as usize];
            let mut usa = [false; MAX_CLAVES];
            for l in ls {
                usa[clave_de[l.grupo as usize - 2][l.entrada as usize] as usize] = true;
            }
            sub_de[i] = (nsub as u32, 0);
            for k in 0..nc {
                if !usa[k] {
                    continue;
                }
                let n = ls.iter().filter(|l| clave_de[l.grupo as usize - 2][l.entrada as usize] as usize == k).count();
                if lectura == Lectura::Seguido16 && claves[k].0 == 2 {
                    let Some((lista, tris)) = sub_16(paso, t, clave_de, k, base, sbuf, &mut su) else {
                        return falla(b"16 bits");
                    };
                    if nsub == MAX_SUBS {
                        return falla(b"listas");
                    }
                    subs[nsub] = Sub { lista, tris, lotes: n as u16, clave: k as u8 };
                    nsub += 1;
                    sub_de[i].1 += 1;
                    continue;
                }
                if nsub == MAX_SUBS || usadas + n * 8 + 8 > MAX_LISTAS {
                    return falla(b"listas");
                }
                let inicio = listas.as_mut_ptr().add(usadas);
                sys::sceGuStart(sys::GuContextType::Call, inicio as *mut c_void);
                let mut tris = 0u32;
                for l in ls.iter().filter(|l| clave_de[l.grupo as usize - 2][l.entrada as usize] as usize == k) {
                    sys::sceGuDrawArray(GuPrimitive::Triangles, TIPO, l.ni as i32, core::ptr::null(),
                        base.add(l.ov as usize) as *const c_void);
                    tris += l.ni / 3;
                }
                let bytes = sys::sceGuFinish() as usize;
                // la lista se escribe por la dirección sin caché (sceGuStart): el GE la lee tal cual
                usadas += (bytes + 15) / 16 * 4;
                subs[nsub] = Sub { lista: inicio as u32, tris, lotes: n as u16, clave: k as u8 };
                nsub += 1;
                sub_de[i].1 += 1;
            }
        }
        if lectura == Lectura::Seguido {
            agrupar(nc, clave_de, base, listas, &mut usadas, &mut nsub);
        }
        let mut nb = [0u8; 24];
        crate::registro::linea(&[b"escenario: listas ", crate::registro::num(usadas as i64 * 4, &mut nb), b" bytes, ",
            crate::registro::num(nsub as i64, &mut [0u8; 24]), b" sublistas"]);
        let (arboles, silueta, especies) = cargar_arboles(&tex);
        if lectura == Lectura::Seguido16 {
            crate::registro::linea(&[b"terreno de 16 bits: ", crate::registro::num(su as i64, &mut nb), b" bytes, rejilla 1/",
                crate::registro::num((1.0 / paso) as i64, &mut [0u8; 24]), b" m"]);
        }
        Some(Escenario { tex, raices, arboles, silueta, especies, objetos, lectura, paso, mezclados })
    }
}

/// `Tesela::lim` del grupo de la tesela `i`.
fn lim_de(ts: &[Tesela], i: usize) -> f32 {
    let t = &ts[i];
    seg::lim_grupo(t.c, ts[t.hija0 as usize..t.hija0 as usize + t.hijas as usize].iter().map(|x|
        (x.c, if x.prueba == 0.0 { 0.0 } else { K_LADO * x.prueba + C_LADO + x.r })))
}

/// Sublistas de los grupos de teselas (los nodos con todas las hijas sin hijas): con el grupo entero a la vista y lejos,
/// `dibujar` las usa en lugar de repasar cada tesela. Un grupo que no cabe en las tablas se queda sin ellas.
unsafe fn agrupar(nc: usize, clave_de: &[[u8; 256]; 4], base: *const u8, listas: &mut [u32], usadas: &mut usize,
                  nsub: &mut usize) {
    unsafe {
        let b = crate::reserva_esc::ver(&raw const MALLAS);
        let nt = rd32(b, 8) as usize;
        let ts = core::slice::from_raw_parts_mut(b.as_mut_ptr().add(CABECERA) as *mut Tesela, nt);
        let (subs, sub_de) = (&mut *(&raw mut SUBS), &mut *(&raw mut SUB_DE));
        let ls = lotes();
        for i in 0..nt {
            let t = ts[i];
            ts[i].lim = 0.0;
            let h = t.hija0 as usize..t.hija0 as usize + t.hijas as usize;
            // las hijas, como las acepta `dibujar`: sin hijas ni error propio
            if t.hijas < 2 || t.nlotes > 0 || ts[h.clone()].iter().any(|x| x.hijas > 0 || x.error != 0.0) {
                continue;
            }
            let (u0, s0) = (*usadas, *nsub);
            let mut cabe = true;
            for k in 0..nc {
                let de_k = |l: &&Lote| clave_de[l.grupo as usize - 2][l.entrada as usize] as usize == k;
                // de la última hija a la primera, como salen de la pila de `dibujar`: con dos piezas en el mismo plano, el
                // orden decide cuál se ve
                let todos = || ts[h.clone()].iter().rev().flat_map(|x| &ls[x.lote0 as usize..x.lote0 as usize + x.nlotes as usize]);
                let n = todos().filter(de_k).count();
                if n == 0 {
                    continue;
                }
                if *nsub == MAX_SUBS || *usadas + n * 4 + 8 > MAX_LISTAS || n > u16::MAX as usize {
                    cabe = false;
                    break;
                }
                let inicio = listas.as_mut_ptr().add(*usadas);
                sys::sceGuStart(sys::GuContextType::Call, inicio as *mut c_void);
                let mut tris = 0u32;
                for l in todos().filter(de_k) {
                    sys::sceGuDrawArray(GuPrimitive::Triangles, TIPO, l.ni as i32, core::ptr::null(),
                        base.add(l.ov as usize) as *const c_void);
                    tris += l.ni / 3;
                }
                *usadas += (sys::sceGuFinish() as usize + 15) / 16 * 4;
                subs[*nsub] = Sub { lista: inicio as u32, tris, lotes: n as u16, clave: k as u8 };
                *nsub += 1;
            }
            if !cabe {
                (*usadas, *nsub) = (u0, s0);
                continue;
            }
            sub_de[i] = (s0 as u32, (*nsub - s0) as u16);
            ts[i].lim = lim_de(ts, i);
        }
    }
}

/// La sublista de la tesela `t` y la clave `k` con sus lotes en vértices compactos, en `buf` desde `su`: (dirección,
/// triángulos); None si no cabe. Apunta cada lote en la tabla del principio de `buf`.
unsafe fn sub_16(paso: f32, t: &Tesela, clave_de: &[[u8; 256]; 4], k: usize, base: *const u8, buf: &mut [u8],
                 su: &mut usize) -> Option<(u32, u32)> {
    unsafe {
        let tabla = buf.as_mut_ptr() as *mut LoteSeguido;
        let (l0, l1) = (t.lote0 as usize, t.lote0 as usize + t.nlotes as usize);
        let de_k = |i: &usize| {
            let l = &lotes()[*i];
            clave_de[l.grupo as usize - 2][l.entrada as usize] as usize == k
        };
        let o = seg::origen(t.c);
        let v0 = *su;
        let mut n = 0usize;
        for i in (l0..l1).filter(de_k) {
            let vs = seguidos(base, &lotes()[i]);
            n += 1;
            let Some(uv) = seg::uv_de(vs) else { continue };
            if buf.len().checked_sub(*su)? < vs.len() * 16 {
                return None;
            }
            let p = buf.as_mut_ptr().add(*su);
            *su += seg::seguido16(vs, o, paso, &uv, core::slice::from_raw_parts_mut(p as *mut V16, vs.len())) * 16;
            *tabla.add(i) = LoteSeguido { v: p as u32, uv, o };
        }
        sys::sceKernelDcacheWritebackRange(buf.as_ptr().add(v0) as *const c_void, (*su - v0) as u32);
        *su = (*su + 63) & !63;
        // órdenes: 42 palabras la sublista de un lote, 8 más por cada otro
        if *su + (42 + 8 * n) * 4 > buf.len() {
            return None;
        }
        let lista = buf.as_mut_ptr().add(*su) as *mut c_void;
        sys::sceGuStart(sys::GuContextType::Call, lista);
        let mut tris = 0u32;
        // primero los que siguen con 24 B, con la matriz identidad que ya está puesta
        for i in (l0..l1).filter(de_k) {
            let l = &lotes()[i];
            tris += l.ni / 3;
            if (*tabla.add(i)).v == 0 {
                sys::sceGuDrawArray(GuPrimitive::Triangles, TIPO, l.ni as i32, core::ptr::null(),
                    base.add(l.ov as usize) as *const c_void);
            }
        }
        sys::sceGuSetMatrix(sys::MatrixMode::Model, &modelo16(o, seg::escala_modelo(paso)));
        for i in (l0..l1).filter(de_k) {
            let e = &*tabla.add(i);
            if e.v != 0 {
                sys::sceGuTexScale(e.uv.escala[0], e.uv.escala[1]);
                sys::sceGuTexOffset(e.uv.desp[0], e.uv.desp[1]);
                sys::sceGuDrawArray(GuPrimitive::Triangles, TIPO16, lotes()[i].ni as i32, core::ptr::null(),
                    e.v as *const c_void);
            }
        }
        fin_16();
        *su += (sys::sceGuFinish() as usize + 63) & !63;
        Some((lista as u32, tris))
    }
}

/// Matriz de modelo de los vértices compactos: escala `k` y el origen de la tesela.
fn modelo16(o: [f32; 3], k: f32) -> ScePspFMatrix4 {
    let f = |x, y, z, w| sys::ScePspFVector4 { x, y, z, w };
    ScePspFMatrix4 { x: f(k, 0.0, 0.0, 0.0), y: f(0.0, k, 0.0, 0.0), z: f(0.0, 0.0, k, 0.0), w: f(o[0], o[1], o[2], 1.0) }
}

/// Deja el GE como lo espera el resto del terreno (modelo identidad, uv tal cual).
unsafe fn fin_16() {
    unsafe {
        sys::sceGuSetMatrix(sys::MatrixMode::Model, &modelo16([0.0; 3], 1.0));
        sys::sceGuTexScale(1.0, 1.0);
        sys::sceGuTexOffset(0.0, 0.0);
    }
}

// ---- vista (la cámara mira hacia -z)

/// Proyección del port (main.rs: sceGumPerspective(55, 16/9, ...)): f = 1 / tan(27.5°), fx = f / aspecto.
pub const F_Y: f32 = 1.920_982_1;
pub const F_X: f32 = F_Y * 9.0 / 16.0;
/// Margen de la pirámide de recorte sobre los bordes de la pantalla (en coordenadas normalizadas).
const MARGEN_CULL: f32 = 1.05;

/// Pirámide de recorte ajustada a la pantalla: lo visible cumple -1 <= F_X x / w + encuadre <= 1 y |F_Y y / w| <= 1
/// (main.rs: el menú desplaza la imagen ENCUADRE_X después de la proyección; en batalla, 0). Cada plano pasa por el
/// ojo; distancia con signo de un punto = (a x + b w) x inv (> 0: fuera).
pub struct Piramide {
    fx: f32,
    fy: f32,
    /// margen de `por_cpu` para descartar triángulos enteros (PANT_X, PANT_Y)
    pant: [f32; 2],
    k_der: f32,
    k_izq: f32,
    inv_der: f32,
    inv_izq: f32,
    inv_y: f32,
}

impl Piramide {
    pub fn nueva(encuadre: f32) -> Self {
        let (fx, fy, pant) = (F_X, F_Y, [PANT_X, PANT_Y]);
        let (k_der, k_izq) = (MARGEN_CULL * (1.0 - encuadre), MARGEN_CULL * (1.0 + encuadre));
        Piramide {
            fx,
            fy,
            pant,
            k_der,
            k_izq,
            inv_der: 1.0 / crate::sqrt(fx * fx + k_der * k_der),
            inv_izq: 1.0 / crate::sqrt(fx * fx + k_izq * k_izq),
            inv_y: 1.0 / crate::sqrt(fy * fy + MARGEN_CULL * MARGEN_CULL),
        }
    }

    /// La mayor distancia con signo del punto de vista `p` (con w = -z) a los cuatro planos laterales.
    #[inline]
    pub fn lateral(&self, p: &[f32; 3], w: f32) -> f32 {
        let d = (self.fx * p[0] - self.k_der * w) * self.inv_der;
        let i = (-self.fx * p[0] - self.k_izq * w) * self.inv_izq;
        let y = (self.fy * p[1].abs() - MARGEN_CULL * w) * self.inv_y;
        d.max(i).max(y)
    }
}
/// Banda de guarda: hasta 6 veces la pantalla a cada lado (el GE admite ±2048 píxeles del centro: ~8,5 veces en
/// horizontal y 15 en vertical).
pub const GUARDA: f32 = 6.0;
/// Más cerca que esto no se ve nada: algo más allá del plano cercano más corto (profundidad::MINIMO). El corte va en el del cuadro
/// (`profundidad::recorte`).
pub const CERCA: f32 = 0.25;
/// El GE dibuja bien un triángulo de lado s si la cámara está a más de K_LADO x s + C_LADO de él: desde ahí abarca
/// menos de 2·asin(1/4) = 29°, y un vértice de un triángulo que se ve (la esquina de la pantalla está a 46° del eje)
/// queda a menos de 75° del eje, dentro de la banda de guarda (80° con 6 pantallas), y a más de 0,26 m de
/// profundidad (delante del plano cercano). Lo mismo con las profundidades de sus vértices (por_cpu). Las mismas
/// constantes en export_psp_mapa.py (K_LADO, C_LADO).
const K_LADO: f32 = 2.0;
const C_LADO: f32 = 1.0;
/// Píxeles por metro de error a 1 m de profundidad: la pantalla mide 272 píxeles de alto y abarca 2 / F_Y en vertical
/// a 1 m (F_Y x 136).
const K_PX: f32 = F_Y * 136.0;
/// Error máximo en pantalla (píxeles) con el que se usa una tesela simplificada en vez de sus hijas (export_psp_mapa.py,
/// UMBRAL_PX).
const UMBRAL_PX: f32 = 1.0;

#[inline]
pub fn a_vista(m: &ScePspFMatrix4, p: [f32; 3]) -> [f32; 3] {
    [
        m.x.x * p[0] + m.y.x * p[1] + m.z.x * p[2] + m.w.x,
        m.x.y * p[0] + m.y.y * p[1] + m.z.y * p[2] + m.w.y,
        m.x.z * p[0] + m.y.z * p[1] + m.z.z * p[2] + m.w.z,
    ]
}

/// Distancia con signo al plano p (>= 0: dentro).
#[inline]
fn dist(p: usize, v: &[f32; 3]) -> f32 {
    let w = -v[2];
    match p {
        0 => w - crate::profundidad::recorte(),
        1 => GUARDA * w - v[0] * F_X,
        2 => GUARDA * w + v[0] * F_X,
        3 => GUARDA * w - v[1] * F_Y,
        _ => GUARDA * w + v[1] * F_Y,
    }
}

/// Punto del polígono que se recorta: posición de vista (para los planos) y vértice del mundo (para dibujar).
#[derive(Clone, Copy)]
pub struct P {
    pub vis: [f32; 3],
    pub v: V,
}

const P0: P = P { vis: [0.0; 3], v: V0 };
/// Polígonos de trabajo del recorte (se alternan; un solo hilo dibuja).
static mut REC: [[P; 9]; 2] = [[P0; 9]; 2];

fn mezcla(a: &P, b: &P, t: f32) -> P {
    // color en enteros: t en 1/256
    let ti = ((t * 256.0) as i32).clamp(0, 256);
    let c = |s: u32| {
        let (x, y) = (((a.v.color >> s) & 0xff) as i32, ((b.v.color >> s) & 0xff) as i32);
        (((x * (256 - ti) + y * ti + 128) >> 8) as u32 & 0xff) << s
    };
    P {
        vis: [a.vis[0] + (b.vis[0] - a.vis[0]) * t, a.vis[1] + (b.vis[1] - a.vis[1]) * t,
              a.vis[2] + (b.vis[2] - a.vis[2]) * t],
        v: V {
            u: a.v.u + (b.v.u - a.v.u) * t,
            v: a.v.v + (b.v.v - a.v.v) * t,
            color: c(0) | c(8) | c(16) | c(24),
            x: a.v.x + (b.v.x - a.v.x) * t,
            y: a.v.y + (b.v.y - a.v.y) * t,
            z: a.v.z + (b.v.z - a.v.z) * t,
        },
    }
}

/// Recorta un triángulo contra los planos de `planos` (bit p = plano p: solo los que algún vértice incumple; el
/// polígono no sale de los demás) y añade el abanico a `out` desde `n`. La vista es afín: el mismo t sirve para la
/// posición del mundo.
pub fn recortar(tri: [P; 3], planos: u8, out: &mut [V], mut n: usize) -> usize {
    let rec = unsafe { &mut *(&raw mut REC) };
    let (mut ia, mut na) = (0usize, 3usize);
    rec[0][..3].copy_from_slice(&tri);
    for p in 0..5 {
        if planos & (1 << p) == 0 {
            continue;
        }
        let (src, dst) = if ia == 0 {
            let (x, y) = rec.split_at_mut(1);
            (&x[0], &mut y[0])
        } else {
            let (x, y) = rec.split_at_mut(1);
            (&y[0], &mut x[0])
        };
        let mut nb = 0;
        for i in 0..na {
            let (s, e) = (&src[i], &src[if i + 1 == na { 0 } else { i + 1 }]);
            let (ds, de) = (dist(p, &s.vis), dist(p, &e.vis));
            if ds >= 0.0 && nb < 9 {
                dst[nb] = *s;
                nb += 1;
            }
            if (ds >= 0.0) != (de >= 0.0) && nb < 9 {
                dst[nb] = mezcla(s, e, ds / (ds - de));
                nb += 1;
            }
        }
        if nb < 3 {
            return n;
        }
        ia ^= 1;
        na = nb;
    }
    let pol = &rec[ia];
    for i in 1..na - 1 {
        if n + 3 > out.len() {
            break;
        }
        out[n] = pol[0].v;
        out[n + 1] = pol[i].v;
        out[n + 2] = pol[i + 1].v;
        n += 3;
    }
    n
}

pub const TIPO: VertexType = VertexType::from_bits_truncate(
    VertexType::TEXTURE_32BITF.bits() | VertexType::COLOR_8888.bits() | VertexType::VERTEX_32BITF.bits()
        | VertexType::TRANSFORM_3D.bits(),
);

/// Vértices compactos (terreno_seguido::V16).
const TIPO16: VertexType = VertexType::from_bits_truncate(
    VertexType::TEXTURE_16BIT.bits() | VertexType::COLOR_8888.bits() | VertexType::VERTEX_16BIT.bits()
        | VertexType::TRANSFORM_3D.bits(),
);

/// Largo de (F_X, GUARDA) y de (F_Y, GUARDA), redondeado hacia arriba: con él, un plano de la banda de guarda da metros.
const LARGO_X: f32 = 6.0966;
const LARGO_Y: f32 = 6.3001;

/// ¿Da lo mismo mandar entero al GE un lote cercano (su esfera: centro `p` en la vista, radio `r`) que mirarlo triángulo a triángulo (`por_cpu`)? Sí, si está
/// entero dentro de los planos con los que recorta `recortar` y no puede cambiar la profundidad apuntada. De más solo van los triángulos que
/// caen fuera de la pantalla.
fn va_entero(p: [f32; 3], r: f32) -> bool {
    let w = -p[2];
    w - r > crate::profundidad::recorte() && !crate::profundidad::puede_acercar(w - r) && GUARDA * w - p[0].abs() * F_X > LARGO_X * r
        && GUARDA * w - p[1].abs() * F_Y > LARGO_Y * r
}

/// sceGuDrawArray (triángulos) sin avisar al GE (sceGeListUpdateStallAddr es una llamada al sistema, ~1 µs): el
/// siguiente dibujo con aviso, después de `dibujar`, o sceGuFinish le entregan todo junto.
pub unsafe fn triangulos_sin_aviso(vtype: VertexType, n: usize, ix: *const c_void, vs: *const c_void) {
    unsafe {
        sys::sceGuSendCommandi(GeCommand::VertexType, vtype.bits());
        if !ix.is_null() {
            sys::sceGuSendCommandi(GeCommand::Base, ((ix as u32 >> 8) & 0xf0000) as i32);
            sys::sceGuSendCommandi(GeCommand::Iaddr, (ix as u32 & 0xffffff) as i32);
        }
        sys::sceGuSendCommandi(GeCommand::Base, ((vs as u32 >> 8) & 0xf0000) as i32);
        sys::sceGuSendCommandi(GeCommand::Vaddr, (vs as u32 & 0xffffff) as i32);
        sys::sceGuSendCommandi(GeCommand::Prim, ((GuPrimitive::Triangles as i32) << 16) | n as i32);
    }
}

/// El escenario cuyas sombras de objetos (SOMBRA) se dibujaron en este cuadro, para `recortar_sombras`. Nulo si ninguno.
static mut CON_SOMBRAS: *const Escenario = core::ptr::null();

/// Al empezar el cuadro, antes del terreno.
pub fn olvidar_sombras() {
    unsafe { CON_SOMBRAS = core::ptr::null() }
}

/// Dibuja, con las matrices y el stencil que haya puestos, las sombras de objetos a menos de `medio` metros (en x y en z) de `c`, un punto del
/// suelo: la página de la sombra de un peleador (modelo.rs) las borra de su silueta, y así las dos no se suman. Desde arriba no hay que recortar nada.
pub unsafe fn recortar_sombras(c: [f32; 3], medio: f32, st: &mut Stats) {
    unsafe {
        let Some(e) = CON_SOMBRAS.as_ref() else { return };
        let base = crate::reserva_esc::ver(&raw const OBJETOS).as_ptr();
        let rotos = crate::destructibles::rotos();
        let (caidas, us) = (&*(&raw const CAIDAS), sys::sceKernelGetSystemTimeLow());
        let toca = |p: &[f32; 3], r: f32| (p[0] - c[0]).abs() < medio + r && (p[2] - c[2]).abs() < medio + r && (p[1] - c[1]).abs() < 1.5;
        let mut hay = false;
        for q in partes().iter().filter(|q| q.rota == SOMBRA && toca(&q.c, q.r)) {
            let suyos = rotos & ((q.grupo as u64) << q.objeto);
            let lotes = &lotes_objetos()[q.lote0 as usize..q.lote0 as usize + q.nlotes as usize];
            // los trozos sueltos (con un solo lote, ese)
            let uno = (lotes.len() > 1) as usize;
            for (j, l) in lotes[uno..].iter().enumerate() {
                if l.ni == 0 || !toca(&l.c, l.r) || crate::impostor::trozo(j, q.objeto, suyos, caidas, us) < 0.5 {
                    continue;
                }
                if !hay {
                    hay = true;
                    sys::sceGuEnable(GuState::AlphaTest);
                    // la mitad de lo oscuras que son: el centro de su borde suave
                    sys::sceGuAlphaFunc(sys::AlphaFunc::GreaterOrEqual, 64, 0xff);
                    sys::sceGuTexFunc(sys::TextureEffect::Modulate, sys::TextureColorComponent::Rgba);
                    sys::sceGuTexFilter(sys::TextureFilter::Linear, sys::TextureFilter::Linear);
                    sys::sceGuTexWrap(sys::GuTexWrapMode::Repeat, sys::GuTexWrapMode::Repeat);
                    sys::sceGuTexScale(1.0, 1.0);
                    sys::sceGuTexOffset(0.0, 0.0);
                }
                if q.impostor == SIN_IMPOSTOR {
                    sys::sceGuDisable(GuState::Texture2D);
                } else {
                    sys::sceGuEnable(GuState::Texture2D);
                    if !e.tex.usar(q.impostor as usize) {
                        continue;
                    }
                }
                triangulos_sin_aviso(TIPO, l.ni as usize, core::ptr::null(), base.add(l.ov as usize) as *const c_void);
                contar(st, l.ni / 3);
            }
        }
    }
}

impl Escenario {
    /// Cómo se cargó de verdad (puede no ser la `LECTURA` pedida).
    pub fn lectura(&self) -> Lectura {
        self.lectura
    }

    /// Dibuja el terreno con la vista `vista` (cargada ya en el GE, con el modelo identidad). Después del cielo y
    /// antes de los personajes.
    #[inline(never)]
    pub unsafe fn dibujar(&self, vista: &ScePspFMatrix4, encuadre: f32, diag: &Diag, st: &mut Stats) {
        unsafe {
            if !diag.terreno {
                return;
            }
            let base = crate::reserva_esc::ver(&raw const MALLAS).as_ptr();
            let ts = teselas();
            let vis = &mut *(&raw mut VIS);
            let pir = Piramide::nueva(encuadre);
            // las capas mezcladas solo si están en memoria
            let ver_mezclados = diag.mezclados && self.mezclados;
            // 1. recorrido del árbol: qué teselas se ven y cómo se dibujan
            let t_rec = sys::sceKernelGetSystemTimeLow();
            let mut nvis = 0usize;
            let mut pila = [0u16; 160];
            for raiz in 0..self.raices {
                let mut np = 1usize;
                pila[0] = raiz as u16;
                while np > 0 {
                    np -= 1;
                    // bit 15: la madre está entera dentro de la vista (las hijas también: no se prueban)
                    let e = *pila.get_unchecked(np);
                    let i = (e & !DENTRO) as usize;
                    let t = ts.get_unchecked(i);
                    let p = a_vista(vista, t.c);
                    let (r, w) = (t.r, -p[2]);
                    let mut dentro = DENTRO;
                    if e & DENTRO == 0 {
                        let s = pir.lateral(&p, w);
                        if w + r < CERCA || w - r > LEJOS || s > r {
                            continue; // fuera de la vista
                        }
                        if !(w - r > CERCA && w + r < LEJOS && s < -r) {
                            dentro = 0;
                        }
                    }
                    // distancia a la esfera > K x lado + C, comparada al cuadrado (sin raíz)
                    let umbral = K_LADO * t.prueba + C_LADO + r;
                    // su error (LOD 1 simplificado) se ve como UMBRAL_PX píxeles o menos: error x K_PX <= UMBRAL_PX x
                    // (d - r), d = distancia al centro de la esfera (como export_psp_mapa.presupuesto; en las esquinas
                    // de la pantalla, donde la profundidad es menor que d, puede llegar a ~1,7 px). Sin dividir ni
                    // raíz: (error x K_PX + UMBRAL_PX x r)^2 <= (UMBRAL_PX x d)^2
                    let d2 = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
                    let e = t.error * K_PX + UMBRAL_PX * r;
                    // sin hijas no hay nada más fino: su error no decide (el exportador lo ajusta a la cámara de combate)
                    if dentro != 0 && t.lim > 0.0 && d2 > t.lim * t.lim && nvis < MAX_VIS {
                        // el grupo entero, a la vista y lejos: sus sublistas (`agrupar`)
                        vis[nvis] = i as u16;
                        nvis += 1;
                        st.mapa_t[0] += t.hijas;
                        continue;
                    }
                    let error_ok = t.hijas == 0 || t.error == 0.0 || e * e <= UMBRAL_PX * UMBRAL_PX * d2;
                    let marca = if error_ok && (t.prueba == 0.0 || d2 > umbral * umbral) {
                        crate::profundidad::mira_esfera(p, r);
                        0 // el GE la dibuja tal cual
                    } else if t.hijas > 0 && np + t.hijas as usize <= pila.len() {
                        for h in 0..t.hijas {
                            *pila.get_unchecked_mut(np) = (t.hija0 + h as u32) as u16 | dentro;
                            np += 1;
                        }
                        continue;
                    } else {
                        POR_CPU
                    };
                    if nvis < MAX_VIS {
                        vis[nvis] = i as u16 | marca;
                        nvis += 1;
                        st.mapa_t[if t.nivel == 0 { 0 } else { 1 }] += 1;
                    }
                }
            }
            // el GE necesita la vista y el modelo ya cargados antes de las listas (sceGum solo los marca)
            st.mapa_rec_us = sys::sceKernelGetSystemTimeLow().wrapping_sub(t_rec);
            sys::sceGumUpdateMatrix();
            if diag.un_pixel {
                // la imagen del terreno encogida a 4 x 4 píxeles en el centro (no solo recortada: el recorte de
                // pantalla no le ahorra al GE el recorrido de los triángulos, MAPA.md)
                sys::sceGuViewport(2048, 2048, 4, 4);
                sys::sceGuScissor(238, 134, 242, 138);
            }
            // 2. estado de dibujo común (StgModel_SetDrawEnv)
            sys::sceGuDisable(GuState::Lighting);
            if diag.texturas { sys::sceGuEnable(GuState::Texture2D) } else { sys::sceGuDisable(GuState::Texture2D) }
            sys::sceGuEnable(GuState::Blend);
            sys::sceGuBlendFunc(sys::BlendOp::Add, sys::BlendFactor::SrcAlpha, sys::BlendFactor::OneMinusSrcAlpha, 0, 0);
            sys::sceGuTexFunc(sys::TextureEffect::Modulate, sys::TextureColorComponent::Rgba);
            // con mipmaps (no son del juego: el terreno lejano sin ellos hace fallar la caché de texturas del GE, MAPA.md):
            // bilineal dentro del nivel y el nivel más cercano; el GE elige el nivel (Auto)
            sys::sceGuTexFilter(match (diag.bilineal, diag.mipmaps) {
                (true, true) => sys::TextureFilter::LinearMipmapNearest,
                (true, false) => sys::TextureFilter::Linear,
                (false, true) => sys::TextureFilter::NearestMipmapNearest,
                (false, false) => sys::TextureFilter::Nearest,
            }, if diag.bilineal { sys::TextureFilter::Linear } else { sys::TextureFilter::Nearest });
            if diag.mip_fijo {
                sys::sceGuTexLevelMode(sys::TextureLevelMode::Const, 2.0);
            } else {
                sys::sceGuTexLevelMode(sys::TextureLevelMode::Auto, 0.0);
            }
            if !diag.planos_ge {
                sys::sceGuDisable(GuState::ClipPlanes);
            }
            sys::sceGuTexWrap(sys::GuTexWrapMode::Repeat, sys::GuTexWrapMode::Repeat);
            sys::sceGuTexScale(1.0, 1.0);
            sys::sceGuTexOffset(0.0, 0.0);
            sys::sceGuEnable(GuState::Fragment2X);
            sys::sceGuEnable(GuState::DepthTest);
            // 3. lo visible, ordenado por clave (grupo, textura): una textura por clave para todas las teselas
            let (subs, sub_de) = (&*(&raw const SUBS), &*(&raw const SUB_DE));
            let (claves, clave_de, nc) = (&*(&raw const CLAVES), &*(&raw const CLAVE_DE), NCLAVES);
            let (items, tmp) = (&mut *(&raw mut ITEMS), &mut *(&raw mut ITEMS_TMP));
            let mut cuenta = [0u16; MAX_CLAVES + 1];
            // sin las capas mezcladas, sus claves (detrás de las del grupo 2) ni se ordenan
            let nc_ver = if ver_mezclados { nc } else { claves[..nc].iter().take_while(|c| c.0 == 2).count() };
            let mut n = 0usize;
            for &e in vis[..nvis].iter() {
                let i = (e & !POR_CPU) as usize;
                let t = ts.get_unchecked(i);
                if e & POR_CPU == 0 {
                    st.mapa_ge += 1;
                    let (s0, ns) = sub_de[i];
                    for k in s0 as usize..s0 as usize + ns as usize {
                        if n < MAX_ITEMS {
                            // todo lo de la sublista, aquí: volver a SUBS al dibujar es otro fallo de caché por cada una
                            let s = &subs[k];
                            let c = s.clave;
                            if c as usize >= nc_ver {
                                break; // las de una tesela van por orden de clave
                            }
                            tmp[n] = (c, s.lista);
                            contar(st, s.tris);
                            st.mapa_llam += s.lotes as u32 - 1;
                            cuenta[c as usize + 1] += 1;
                            n += 1;
                        }
                    }
                } else {
                    st.mapa_cpu += 1;
                    for k in t.lote0 as usize..t.lote0 as usize + t.nlotes as usize {
                        if n < MAX_ITEMS {
                            let l = &lotes()[k];
                            let c = clave_de[l.grupo as usize - 2][l.entrada as usize];
                            if c as usize >= nc_ver {
                                continue;
                            }
                            tmp[n] = (c, k as u32 | POR_LOTE);
                            cuenta[c as usize + 1] += 1;
                            n += 1;
                        }
                    }
                }
            }
            // los objetos rompibles: la versión que toca de cada uno, por lotes, entre las teselas (misma textura, junta);
            // los enteros lejanos, al montón de los impostores
            let mut lejanos = [0u8; MAX_LEJANOS];
            let mut nlej = 0usize;
            // los animados
            let mut mecidos = [0u8; 16];
            let mut nmec = 0usize;
            // trozos de los modelos sencillos que se están desvaneciendo: lote y opacidad
            let mut cayendo = [(0u32, 0.0f32); 16];
            let mut ncae = 0usize;
            if self.objetos > 0 {
                let rotos = crate::destructibles::rotos();
                // los que hoy sustituye un modelo sencillo
                let (mut en_grupo, mut solo_enteros) = (0u64, 0u64);
                let us = sys::sceKernelGetSystemTimeLow();
                let caidas = &mut *(&raw mut CAIDAS);
                caidas.paso(rotos, us);
                let cercanos = &mut *(&raw mut CERCANOS);
                cercanos.empieza();
                for q in partes().iter() {
                    let Some((tipo, _, max)) = q.regla() else { continue };
                    let suyos = if q.rota == DE_LEJOS { q.sustituye() } else { 1 << q.objeto };
                    let p = a_vista(vista, q.c);
                    let d2 = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
                    if rotos & suyos != suyos && d2 <= max * max && -p[2] + q.r >= CERCA && pir.lateral(&p, -p[2]) <= q.r {
                        cercanos.mira(tipo, q.objeto, crate::sqrt(d2));
                    }
                }
                for q in partes().iter().filter(|q| q.rota == DE_LEJOS) {
                    let p = a_vista(vista, q.c);
                    let d2 = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
                    let sencillo = if q.suelto() && rotos & q.sustituye() != 0 {
                        // al romperse solo se desvanece si ya se veía el sencillo
                        SENCILLOS & q.sustituye() != 0
                    } else if rotos & q.sustituye() == q.sustituye() {
                        d2 > q.ancho * q.ancho
                    } else {
                        d2 > q.ancho * q.ancho || d2 > q.alto * q.alto && !cercanos.es(q.color, q.objeto)
                    };
                    if sencillo {
                        en_grupo |= q.sustituye();
                        solo_enteros |= if q.suelto() { q.sustituye() } else { 0 };
                    }
                }
                SENCILLOS = en_grupo;
                for (i, q) in partes().iter().enumerate() {
                    if q.rota == MECIDO {
                        if (rotos >> q.objeto) & 1 != 0 {
                            continue;
                        }
                    } else if q.rota == DE_LEJOS {
                        if en_grupo & q.sustituye() == 0 {
                            continue;
                        }
                    } else if (rotos >> q.objeto) & 1 != q.rota as u64 || (en_grupo >> q.objeto) & 1 != 0
                        && !(q.rota == 1 && (solo_enteros >> q.objeto) & 1 != 0) {
                        continue;
                    }
                    let p = a_vista(vista, q.c);
                    let w = -p[2];
                    if w + q.r < CERCA || w - q.r > LEJOS || pir.lateral(&p, w) > q.r {
                        continue;
                    }
                    let lim = q.ancho.max(q.alto) * LEJOS_IMPOSTOR;
                    let mut suyos = q.lote0 as usize..q.lote0 as usize + q.nlotes as usize;
                    let d2 = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
                    if q.impostor != SIN_IMPOSTOR && nlej < lejanos.len()
                        && (d2 > lim * lim || q.regla().is_some_and(|(t, min, _)| d2 > min * min && !cercanos.es(t, q.objeto))) {
                        lejanos[nlej] = i as u8;
                        nlej += 1;
                        suyos = q.tapa0 as usize..(q.tapa0 + q.tapas) as usize;
                    } else if q.rota == MECIDO {
                        crate::profundidad::mira_esfera(p, q.r);
                        if nmec < mecidos.len() {
                            mecidos[nmec] = i as u8;
                            nmec += 1;
                        }
                        continue;
                    }
                    // el suelto tapa también el agujero del suelo, mientras está entero
                    let tapa = if q.suelto() && (rotos >> q.objeto) & 1 == 0 { q.tapa0 as usize..(q.tapa0 + q.tapas) as usize } else { 0..0 };
                    for (j, k) in suyos.enumerate().chain(tapa.map(|k| (4, k))) {
                        let l = &lotes_objetos()[k];
                        if l.ni == 0 || n >= MAX_ITEMS {
                            continue;
                        }
                        if q.rota == DE_LEJOS {
                            // los lotes de un suelto son sus texturas, no trozos: se van todos a la vez
                            let j = if q.suelto() && (q.lote0 as usize..q.lote0 as usize + q.nlotes as usize).contains(&k) { 0 } else { j };
                            let a = crate::impostor::trozo(j, q.objeto, rotos & q.sustituye(), caidas, us);
                            if a < 1.0 {
                                if a > 0.0 && ncae < cayendo.len() {
                                    cayendo[ncae] = (k as u32, a);
                                    ncae += 1;
                                }
                                continue;
                            }
                        }
                        let c = clave_de[l.grupo as usize - 2][l.entrada as usize];
                        if c as usize >= nc_ver {
                            continue;
                        }
                        tmp[n] = (c, k as u32 | POR_LOTE | POR_OBJETO);
                        cuenta[c as usize + 1] += 1;
                        n += 1;
                    }
                }
            }
            let base_obj = crate::reserva_esc::ver(&raw const OBJETOS).as_ptr();
            for k in 0..nc {
                cuenta[k + 1] += cuenta[k];
            }
            let mut pos = cuenta;
            for &(c, x) in tmp[..n].iter() {
                items[pos[c as usize] as usize] = x;
                pos[c as usize] += 1;
            }
            let mut ns = 0usize; // usado de SALIDA
            // StgModel_SetTestOpaque (grupo 2): TEST_1 0x507FB
            sys::sceGuEnable(GuState::AlphaTest);
            sys::sceGuAlphaFunc(sys::AlphaFunc::GreaterOrEqual, 254, 0xff);
            sys::sceGuDepthMask(0);
            if diag.caras != 0 {
                sys::sceGuFrontFace(if diag.caras == 1 { sys::FrontFaceDirection::CounterClockwise }
                    else { sys::FrontFaceDirection::Clockwise });
                sys::sceGuEnable(GuState::CullFace);
            }
            let mut opaco = true;
            for k in 0..nc {
                let (desde, hasta) = (cuenta[k] as usize, cuenta[k + 1] as usize);
                if desde == hasta {
                    continue;
                }
                let (g, entrada) = claves[k];
                if g != 2 && opaco {
                    opaco = false;
                    // los árboles, con el estado del grupo 2 (antes de las capas mezcladas: sus sombras van encima)
                    ns = self.dibujar_arboles(vista, &pir, diag, st, ns);
                    self.dibujar_mecidos(&mecidos[..nmec], st);
                crate::animados::dibujar(vista, &pir, st);
                    self.dibujar_impostores(vista, &lejanos[..nlej], st);
                    if !ver_mezclados {
                        ns = self.dibujar_sombras(vista, &pir, diag, st, ns);
                    }
                    self.dibujar_cayendo(&cayendo[..ncae], st);
                    if diag.caras != 0 {
                        sys::sceGuDisable(GuState::CullFace);
                        sys::sceGuFrontFace(sys::FrontFaceDirection::CounterClockwise); // el de main.rs
                    }
                    if !ver_mezclados {
                        break;
                    }
                    // StgModel_SetBlendEnv: ZMSK 1, TEST_1 0x54000
                    sys::sceGuDisable(GuState::AlphaTest);
                    sys::sceGuDepthMask(1);
                }
                if !self.tex.usar(animada(entrada) as usize) {
                    continue;
                }
                st.mapa_tex += 1;
                // origen de los vértices compactos puesto en la matriz de modelo por un lote suelto
                let mut puesto: Option<[f32; 3]> = None;
                for &x in items[desde..hasta].iter() {
                    if x & POR_LOTE == 0 {
                        if puesto.take().is_some() {
                            fin_16();
                        }
                        // BASE + CALL como sceGuCallList, pero sin avisar al GE en cada una
                        // (sceGeListUpdateStallAddr es una llamada al sistema, ~1 µs): el siguiente dibujo con
                        // aviso o sceGuFinish le entrega todo junto
                        sys::sceGuSendCommandi(GeCommand::Base, ((x >> 8) & 0xf0000) as i32);
                        sys::sceGuSendCommandi(GeCommand::Call, (x & 0xffffff) as i32);
                        continue;
                    }
                    let de_objeto = x & POR_OBJETO != 0;
                    let num = (x & !(POR_LOTE | POR_OBJETO)) as usize;
                    let (l, base) = if de_objeto { (&lotes_objetos()[num], base_obj) } else { (&lotes()[num], base) };
                    // cada lote con su esfera: fuera de la vista, nada; lejos para su lado, tal cual al GE
                    let p = a_vista(vista, l.c);
                    let (r, w) = (l.r, -p[2]);
                    if w + r < CERCA || pir.lateral(&p, w) > r {
                        continue;
                    }
                    let umbral = K_LADO * l.lado + C_LADO + r;
                    let lejos = p[0] * p[0] + p[1] * p[1] + p[2] * p[2] > umbral * umbral
                        || de_objeto && crate::impostor::cabe(p, r, K_PX);
                    if lejos && self.lectura == Lectura::Seguido16 && g == 2 && !de_objeto {
                        let e = &*TABLA_16.add(num);
                        if e.v != 0 {
                            if puesto != Some(e.o) {
                                sys::sceGuSetMatrix(sys::MatrixMode::Model, &modelo16(e.o, seg::escala_modelo(self.paso)));
                                puesto = Some(e.o);
                            }
                            sys::sceGuTexScale(e.uv.escala[0], e.uv.escala[1]);
                            sys::sceGuTexOffset(e.uv.desp[0], e.uv.desp[1]);
                            triangulos_sin_aviso(TIPO16, l.ni as usize, core::ptr::null(), e.v as *const c_void);
                            contar(st, l.ni / 3);
                            continue;
                        }
                    }
                    if puesto.take().is_some() {
                        fin_16();
                    }
                    if lejos || va_entero(p, r) {
                        if lejos {
                            crate::profundidad::mira_esfera(p, r);
                        }
                        triangulos_sin_aviso(TIPO, l.ni as usize, core::ptr::null(), base.add(l.ov as usize) as *const c_void);
                        contar(st, l.ni / 3);
                    } else {
                        let t0 = sys::sceKernelGetSystemTimeLow();
                        ns = por_cpu(vista, &pir, l, base, ns, st);
                        st.mapa_cpu_us += sys::sceKernelGetSystemTimeLow().wrapping_sub(t0);
                    }
                }
                if puesto.is_some() {
                    fin_16();
                }
            }
            if opaco {
                ns = self.dibujar_arboles(vista, &pir, diag, st, ns);
                self.dibujar_mecidos(&mecidos[..nmec], st);
                crate::animados::dibujar(vista, &pir, st);
                self.dibujar_impostores(vista, &lejanos[..nlej], st);
                if !ver_mezclados {
                    ns = self.dibujar_sombras(vista, &pir, diag, st, ns);
                }
                self.dibujar_cayendo(&cayendo[..ncae], st);
            }
            if opaco && diag.caras != 0 {
                sys::sceGuDisable(GuState::CullFace);
                sys::sceGuFrontFace(sys::FrontFaceDirection::CounterClockwise); // el de main.rs
            }
            // lo que escribió el camino de la CPU, de la caché a memoria (el GE aún no ha llegado: no se le ha avisado)
            if ns > 0 {
                sys::sceKernelDcacheWritebackRange((*(&raw const SALIDA)).0[crate::par()].as_ptr() as *const c_void,
                    (ns * core::mem::size_of::<V>()) as u32);
            }
            if !diag.planos_ge {
                sys::sceGuEnable(GuState::ClipPlanes); // el de main.rs
            }
            if diag.un_pixel {
                sys::sceGuViewport(2048, 2048, 480, 272); // los de main.rs
                sys::sceGuScissor(0, 0, 480, 272);
            }
            self.dibujar_trozos(vista, st);
            sys::sceGuDisable(GuState::Fragment2X);
            sys::sceGuDisable(GuState::AlphaTest);
            sys::sceGuDisable(GuState::Blend);
            sys::sceGuDisable(GuState::Texture2D);
            sys::sceGuDepthMask(0);
        }
    }

    /// Los árboles, con el estado del grupo 2 puesto: el visible más cercano a la cámara de verdad (cada lote como los
    /// de una tesela cercana: al GE tal cual si está lejos para su lado, si no por la CPU), los demás visibles como
    /// silueta (un rectángulo vertical sobre el pie que gira alrededor de la vertical para mirar a la cámara, sin
    /// recorte de caras). Devuelve lo usado de SALIDA.
    unsafe fn dibujar_arboles(&self, vista: &ScePspFMatrix4, pir: &Piramide, diag: &Diag, st: &mut Stats, ns0: usize)
                              -> usize {
        unsafe {
            let mut ns = ns0;
            if self.arboles == 0 {
                return ns;
            }
            let arbs = arboles();
            // visibles y el más cercano
            let mut ver = [false; MAX_ARBOLES];
            let (mut cerca, mut d_cerca) = (usize::MAX, 0.0f32);
            for (i, a) in arbs.iter().enumerate() {
                let p = a_vista(vista, a.c);
                let w = -p[2];
                if w + a.r < CERCA || w - a.r > LEJOS || pir.lateral(&p, w) > a.r {
                    continue;
                }
                ver[i] = true;
                let d2 = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
                if cerca == usize::MAX || d2 < d_cerca {
                    cerca = i;
                    d_cerca = d2;
                }
            }
            // siluetas: las quietas, juntas por especie y altura de la vista (una textura cada vez); las que cambian de vista, detrás
            let ojo = ojo_de(vista);
            let us = sys::sceKernelGetSystemTimeLow();
            let sil = &mut (*(&raw mut SILUETAS)).0[crate::par()];
            let vistas = &mut *(&raw mut VISTAS_ARBOLES);
            let mut capas: [crate::impostor::Capas; MAX_ARBOLES] = [[None; 2]; MAX_ARBOLES];
            for (i, a) in arbs.iter().enumerate() {
                if ver[i] && i != cerca {
                    let arriba = if self.especies > 0 { ojo[1] - a.pie[1] - a.alto * 0.5 } else { 0.0 };
                    capas[i] = vistas[i].paso([ojo[0] - a.pie[0], arriba, ojo[2] - a.pie[2]], crate::impostor::Vistas::UNA, us);
                }
            }
            if diag.caras != 0 {
                sys::sceGuDisable(GuState::CullFace);
            }
            const ENTERA: [f32; 4] = [0.0, 1.0, 0.0, 1.0];
            let mut fin = 0usize;
            let especies = arbs.iter().map(|a| a.especie + 1).max().unwrap_or(0);
            for grupo in 0..especies * 2 {
                let (esp, nivel) = (grupo >> 1, (grupo & 1) as u8 * 4);
                let ini = fin;
                for (i, a) in arbs.iter().enumerate() {
                    if a.especie == esp && capas[i] == [Some((nivel, 1.0)), None] {
                        sil[fin..fin + 6].copy_from_slice(&cartel(a.pie, a.ancho, a.alto, a.color, ojo, nivel != 0, ENTERA));
                        fin += 6;
                    }
                }
                if fin > ini && self.tex.usar(self.entrada_silueta(esp, nivel)) {
                    st.mapa_tex += 1;
                    triangulos_sin_aviso(TIPO, fin - ini, core::ptr::null(), sil.as_ptr().add(ini) as *const c_void);
                    contar(st, ((fin - ini) / 3) as u32);
                }
            }
            for (i, a) in arbs.iter().enumerate() {
                if let [Some((v0, a0)), Some((v1, a1))] = capas[i] {
                    for (s, v) in [v0, v1].into_iter().enumerate() {
                        sil[fin + s * 6..fin + s * 6 + 6].copy_from_slice(&cartel(a.pie, a.ancho, a.alto, a.color, ojo, v >= 4, ENTERA));
                    }
                    self.fundir(sil.as_ptr().add(fin), [self.entrada_silueta(a.especie, v0), self.entrada_silueta(a.especie, v1)], [a0, a1], st);
                    fin += 12;
                }
            }
            // la CPU las escribe en la caché; el GE aún no ha llegado (no se le ha avisado)
            sys::sceKernelDcacheWritebackRange(sil.as_ptr() as *const c_void, (fin * core::mem::size_of::<V>()) as u32);
            if diag.caras != 0 {
                sys::sceGuEnable(GuState::CullFace);
            }
            // el de verdad
            if cerca != usize::MAX {
                let a = &arbs[cerca];
                let base = crate::reserva_esc::ver(&raw const ARBOLES).as_ptr();
                for l in &lotes_arboles()[a.lote0 as usize..a.lote0 as usize + a.nlotes as usize] {
                    let p = a_vista(vista, l.c);
                    let (r, w) = (l.r, -p[2]);
                    if w + r < CERCA || pir.lateral(&p, w) > r || !self.tex.usar(l.entrada as usize) {
                        continue;
                    }
                    st.mapa_tex += 1;
                    let umbral = K_LADO * l.lado + C_LADO + r;
                    if p[0] * p[0] + p[1] * p[1] + p[2] * p[2] > umbral * umbral || va_entero(p, r) {
                        triangulos_sin_aviso(TIPO, l.ni as usize, core::ptr::null(), base.add(l.ov as usize) as *const c_void);
                        contar(st, l.ni / 3);
                    } else {
                        let t0 = sys::sceKernelGetSystemTimeLow();
                        ns = por_cpu(vista, pir, l, base, ns, st);
                        st.mapa_cpu_us += sys::sceKernelGetSystemTimeLow().wrapping_sub(t0);
                    }
                }
            }
            ns
        }
    }

    /// Los objetos rompibles lejanos (`lejanos` = números de parte), con el estado del grupo 2: un rectángulo que gira hacia la
    /// cámara con la vista más parecida de las cuatro, fundida con la anterior al cambiar (impostor.rs).
    unsafe fn dibujar_impostores(&self, vista: &ScePspFMatrix4, lejanos: &[u8], st: &mut Stats) {
        unsafe {
            if lejanos.is_empty() {
                return;
            }
            let ojo = ojo_de(vista);
            let vs = &mut (*(&raw mut IMPOSTORES)).0[crate::par()];
            let vistas = &mut *(&raw mut VISTAS);
            let us = sys::sceKernelGetSystemTimeLow();
            for (n, &i) in lejanos.iter().enumerate() {
                let q = &partes()[i as usize];
                let v = crate::impostor::Vistas::de(q.grupo);
                let capas = vistas[q.objeto as usize]
                    .paso([ojo[0] - q.pie[0], ojo[1] - q.pie[1] - q.alto * 0.5, ojo[2] - q.pie[2]], v, us);
                let mut opaca = [0.0f32; 2];
                for (s, capa) in capas.iter().enumerate() {
                    let Some((j, a)) = *capa else { continue };
                    opaca[s] = a;
                    // el atlas: 2 (o 4) vistas de ancho y 4 de alto, la mitad de abajo desde arriba; medio texel hacia dentro: el
                    // filtro no coge la vista de al lado. Cada vista mide 64 x 64
                    let [col, fila, cols, filas] = v.sitio(j);
                    const M: f32 = 0.5 / 64.0;
                    let k = n * 12 + s * 6;
                    vs[k..k + 6].copy_from_slice(&cartel(q.pie, q.ancho, q.alto, q.color, ojo, j >= v.n,
                        [(col + M) / cols, (col + 1.0 - M) / cols, (fila + M) / filas, (fila + 1.0 - M) / filas]));
                }
                self.fundir(vs.as_ptr().add(n * 12), [q.impostor as usize; 2], opaca, st);
            }
            sys::sceKernelDcacheWritebackRange(vs.as_ptr() as *const c_void, (lejanos.len() * 12 * core::mem::size_of::<V>()) as u32);
        }
    }

    /// Los objetos animados (`suyos` = números de parte), con el estado del grupo 2: el GE dobla la malla común con tres huesos.
    unsafe fn dibujar_mecidos(&self, suyos: &[u8], st: &mut Stats) {
        unsafe {
            if suyos.is_empty() {
                return;
            }
            let base = crate::reserva_esc::ver(&raw const OBJETOS).as_ptr();
            let f = |x: f32, y: f32, z: f32, w: f32| sys::ScePspFVector4 { x, y, z, w };
            let posturas = &*(&raw const POSTURAS);
            let mut puesta = None;
            for &i in suyos {
                let q = &partes()[i as usize];
                let (m, n) = mecido(q);
                let l = &lotes_objetos()[q.lote0 as usize + 1];
                if puesta != Some(l.entrada) {
                    if !self.tex.usar(l.entrada as usize) {
                        continue;
                    }
                    puesta = Some(l.entrada);
                    st.mapa_tex += 1;
                }
                for (h, &[s, c, x, y]) in posturas[m.cual(q.objeto, PASOS)].iter().enumerate() {
                    // la x del juego y la del port son la misma
                    sys::sceGuBoneMatrix(h as u32, &ScePspFMatrix4 { x: f(c, s, 0.0, 0.0), y: f(-s, c, 0.0, 0.0), z: f(0.0, 0.0, 1.0, 0.0),
                        w: f(q.pie[0] + x, q.pie[1] + y, q.pie[2], 1.0) });
                }
                triangulos_sin_aviso(TIPO_HUESOS, n, core::ptr::null(), base.add(l.ov as usize) as *const c_void);
                contar(st, n as u32 / 3);
            }
        }
    }

    /// Las sombras sencillas de los objetos rompibles (SOMBRA), con el estado del grupo 2, sobre el suelo ya dibujado. Devuelve lo usado
    /// de SALIDA.
    unsafe fn dibujar_sombras(&self, vista: &ScePspFMatrix4, pir: &Piramide, diag: &Diag, st: &mut Stats, ns0: usize) -> usize {
        unsafe {
            let mut ns = ns0;
            if self.objetos == 0 {
                return ns;
            }
            CON_SOMBRAS = self;
            let base = crate::reserva_esc::ver(&raw const OBJETOS).as_ptr();
            let (rotos, us) = (crate::destructibles::rotos(), sys::sceKernelGetSystemTimeLow());
            let caidas = &*(&raw const CAIDAS);
            let mut puesta = None;
            let mut encogida = usize::MAX;
            for q in partes().iter().filter(|q| q.rota == SOMBRA) {
                let p = a_vista(vista, q.c);
                let w = -p[2];
                if w + q.r < CERCA || w - q.r > LEJOS || pir.lateral(&p, w) > q.r {
                    continue;
                }
                let suyos = rotos & ((q.grupo as u64) << q.objeto);
                let lotes = &lotes_objetos()[q.lote0 as usize..q.lote0 as usize + q.nlotes as usize];
                let junta = suyos == 0 && lotes.len() > 1 && {
                    let l = &lotes[0];
                    let u = K_LADO * l.lado + C_LADO + q.r;
                    p[0] * p[0] + p[1] * p[1] + p[2] * p[2] > u * u || crate::impostor::cabe(p, q.r, K_PX)
                };
                for (j, l) in lotes.iter().enumerate() {
                    // entera y lejos, el primero; con algo roto o cerca, los trozos: cada uno decide si pasa por la CPU
                    let a = match j {
                        0 if lotes.len() == 1 => crate::impostor::trozo(0, q.objeto, suyos, caidas, us),
                        0 => junta as u8 as f32,
                        _ if junta => break,
                        _ => crate::impostor::trozo(j - 1, q.objeto, suyos, caidas, us),
                    };
                    if a <= 0.0 || l.ni == 0 {
                        continue;
                    }
                    let p = a_vista(vista, l.c);
                    let (r, w) = (l.r, -p[2]);
                    if w + r < CERCA || pir.lateral(&p, w) > r {
                        continue;
                    }
                    if puesta.is_none() {
                        sys::sceGuDisable(GuState::CullFace);
                        sys::sceGuDepthMask(1);
                    }
                    let paso = crate::profundidad::separa(w + r, &SOMBRA_CERCA);
                    if paso != encogida {
                        encogida = paso;
                        let (e, ojo) = (SOMBRA_CERCA[paso], ojo_de(vista).map(|x| x * (1.0 - SOMBRA_CERCA[paso])));
                        let f = |x: f32, y: f32, z: f32, w: f32| sys::ScePspFVector4 { x, y, z, w };
                        sys::sceGuSetMatrix(sys::MatrixMode::Model, &ScePspFMatrix4 { x: f(e, 0.0, 0.0, 0.0), y: f(0.0, e, 0.0, 0.0),
                            z: f(0.0, 0.0, e, 0.0), w: f(ojo[0], ojo[1], ojo[2], 1.0) });
                    }
                    if puesta != Some(q.impostor) {
                        if q.impostor == SIN_IMPOSTOR {
                            sys::sceGuDisable(GuState::Texture2D);
                        } else {
                            sys::sceGuEnable(GuState::Texture2D);
                            if !self.tex.usar(q.impostor as usize) {
                                break;
                            }
                            st.mapa_tex += 1;
                        }
                        puesta = Some(q.impostor);
                    }
                    if a < 1.0 {
                        // el que se va: factor fijo, y la prueba de alfa recorta la silueta del árbol
                        let f = (a * NEGRO) as u32;
                        sys::sceGuBlendFunc(sys::BlendOp::Add, sys::BlendFactor::Fix, sys::BlendFactor::Fix, 0, (255 - f) * 0x01_0101);
                        sys::sceGuAlphaFunc(sys::AlphaFunc::GreaterOrEqual, 64, 0xff);
                    } else {
                        // el alfa de la textura filtrada suaviza el borde
                        sys::sceGuAlphaFunc(sys::AlphaFunc::GreaterOrEqual, 8, 0xff);
                    }
                    let umbral = K_LADO * l.lado + C_LADO + r;
                    if p[0] * p[0] + p[1] * p[1] + p[2] * p[2] > umbral * umbral || crate::impostor::cabe(p, r, K_PX) {
                        triangulos_sin_aviso(TIPO, l.ni as usize, core::ptr::null(), base.add(l.ov as usize) as *const c_void);
                        contar(st, l.ni / 3);
                    } else {
                        ns = por_cpu(vista, pir, l, base, ns, st);
                    }
                    if a < 1.0 {
                        sys::sceGuBlendFunc(sys::BlendOp::Add, sys::BlendFactor::SrcAlpha, sys::BlendFactor::OneMinusSrcAlpha, 0, 0);
                    }
                }
            }
            if puesta.is_some() {
                sys::sceGuEnable(GuState::Texture2D);
                sys::sceGuAlphaFunc(sys::AlphaFunc::GreaterOrEqual, 254, 0xff);
                fin_16();
                sys::sceGuDepthMask(0);
                if diag.caras != 0 {
                    sys::sceGuEnable(GuState::CullFace);
                }
            }
            ns
        }
    }

    /// Los trozos que se desvanecen (`cayendo` = lote de OBJETOS y opacidad), con el estado del grupo 2, tras todo lo opaco: mezcla de
    /// factor fijo. Primero solo su profundidad y después el color de lo de delante, para que no se vea el trozo por dentro.
    unsafe fn dibujar_cayendo(&self, cayendo: &[(u32, f32)], st: &mut Stats) {
        unsafe {
            if cayendo.is_empty() {
                return;
            }
            let base = crate::reserva_esc::ver(&raw const OBJETOS).as_ptr();
            sys::sceGuDepthMask(0);
            for pasada in 0..2 {
                for &(k, a) in cayendo {
                    let l = &lotes_objetos()[k as usize];
                    if !self.tex.usar(l.entrada as usize) {
                        continue;
                    }
                    st.mapa_tex += 1;
                    let a = if pasada == 0 { 0 } else { (a * 255.0) as u32 };
                    sys::sceGuBlendFunc(sys::BlendOp::Add, sys::BlendFactor::Fix, sys::BlendFactor::Fix, a * 0x01_0101, (255 - a) * 0x01_0101);
                    triangulos_sin_aviso(TIPO, l.ni as usize, core::ptr::null(), base.add(l.ov as usize) as *const c_void);
                    contar(st, l.ni / 3);
                }
            }
            sys::sceGuBlendFunc(sys::BlendOp::Add, sys::BlendFactor::SrcAlpha, sys::BlendFactor::OneMinusSrcAlpha, 0, 0);
        }
    }

    /// Entrada de la silueta de una especie, a ras de suelo o desde arriba (vista 4).
    fn entrada_silueta(&self, especie: u16, vista: u8) -> usize {
        self.silueta + especie as usize + if vista >= 4 { self.especies } else { 0 }
    }

    /// Las dos capas de un impostor (impostor::Capas) en 12 vértices, con sus texturas y opacidades. La que se funde va con un
    /// factor fijo (la prueba de alfa sigue recortando su silueta) y sin escribir profundidad. Si es la de encima, la de debajo
    /// tampoco la escribe hasta el final: sus rectángulos no están en el mismo plano y la taparía.
    unsafe fn fundir(&self, vs: *const V, entradas: [usize; 2], opaca: [f32; 2], st: &mut Stats) {
        unsafe {
            let capa = |s: usize, fijo: Option<u32>, profundidad: bool, st: &mut Stats| {
                if !self.tex.usar(entradas[s]) {
                    return;
                }
                st.mapa_tex += 1;
                if let Some(a) = fijo {
                    // a = 0: solo la profundidad
                    sys::sceGuBlendFunc(sys::BlendOp::Add, sys::BlendFactor::Fix, sys::BlendFactor::Fix, a * 0x01_0101, (255 - a) * 0x01_0101);
                }
                sys::sceGuDepthMask(!profundidad as i32);
                triangulos_sin_aviso(TIPO, 6, core::ptr::null(), vs.add(s * 6) as *const c_void);
                contar(st, 2);
                if fijo.is_some() {
                    sys::sceGuBlendFunc(sys::BlendOp::Add, sys::BlendFactor::SrcAlpha, sys::BlendFactor::OneMinusSrcAlpha, 0, 0);
                }
            };
            let [a, b] = opaca.map(|x| (x * 255.0) as u32);
            if b == 0 {
                capa(0, None, true, st);
            } else if b < 255 {
                capa(0, None, false, st);
                capa(1, Some(b), false, st);
                capa(0, Some(0), true, st);
            } else {
                if a > 0 {
                    capa(0, Some(a), false, st);
                }
                capa(1, None, true, st);
            }
            sys::sceGuDepthMask(0);
        }
    }

    /// Los trozos que caen (StgModel_DrawDebris, grupo 6): cada uno con su matriz y su alfa. El juego escribe el color siempre y
    /// la profundidad solo con alfa 0x80 (StgModel_SetTestDebris: TEST 0x51809); aquí los que se apagan no la escriben.
    unsafe fn dibujar_trozos(&self, vista: &ScePspFMatrix4, st: &mut Stats) {
        unsafe {
            if crate::destructibles::rotos() == 0 {
                return;
            }
            let t = [vista.w.x, vista.w.y, vista.w.z];
            let eje = |c: &sys::ScePspFVector4| -(c.x * t[0] + c.y * t[1] + c.z * t[2]);
            let ojo = [eje(&vista.x), eje(&vista.y), eje(&vista.z)];
            let (mut hay, mut puesta) = (false, u32::MAX);
            let base = crate::destructibles::vertices();
            sys::sceGuEnable(GuState::AlphaTest);
            sys::sceGuAlphaFunc(sys::AlphaFunc::GreaterOrEqual, 0x80, 0xff);
            crate::destructibles::visibles(ojo, |k, pose, alfa| {
                let p = &crate::destructibles::piezas()[k];
                let e = p.escala;
                let f = |m: [f32; 3], w: f32| sys::ScePspFVector4 { x: m[0] * e, y: m[1] * e, z: m[2] * e, w };
                sys::sceGuSetMatrix(sys::MatrixMode::Model, &ScePspFMatrix4 { x: f(pose.m[0], 0.0), y: f(pose.m[1], 0.0),
                    z: f(pose.m[2], 0.0), w: sys::ScePspFVector4 { x: pose.p[0], y: pose.p[1], z: pose.p[2], w: 1.0 } });
                hay = true;
                let a = (alfa * 255.0) as u32;
                if a >= 255 {
                    sys::sceGuBlendFunc(sys::BlendOp::Add, sys::BlendFactor::SrcAlpha, sys::BlendFactor::OneMinusSrcAlpha, 0, 0);
                    sys::sceGuDepthMask(0);
                } else {
                    sys::sceGuBlendFunc(sys::BlendOp::Add, sys::BlendFactor::Fix, sys::BlendFactor::Fix, a * 0x01_0101, (255 - a) * 0x01_0101);
                    sys::sceGuDepthMask(1);
                }
                for l in &crate::destructibles::lotes()[p.lote0 as usize..(p.lote0 + p.lotes) as usize] {
                    if puesta != l.entrada {
                        if !self.tex.usar(l.entrada as usize) {
                            continue;
                        }
                        puesta = l.entrada;
                        st.mapa_tex += 1;
                    }
                    sys::sceGuTexScale(l.uv_escala[0], l.uv_escala[1]);
                    sys::sceGuTexOffset(l.uv_desp[0], l.uv_desp[1]);
                    sys::sceGuDrawArray(GuPrimitive::TriangleStrip, TIPO16, l.n as i32, core::ptr::null(),
                        base.add(l.v0 as usize * 16) as *const c_void);
                    contar(st, l.n.saturating_sub(2));
                }
            });
            if hay {
                fin_16();
                sys::sceGuDepthMask(0);
                sys::sceGuBlendFunc(sys::BlendOp::Add, sys::BlendFactor::SrcAlpha, sys::BlendFactor::OneMinusSrcAlpha, 0, 0);
            }
        }
    }
}

/// Un lote de una tesela cercana: vértices a espacio de vista (cada uno una vez, `primeros`), y cada triángulo dentro
/// (por rachas de los seguidos), fuera (nada) o recortado (piezas en SALIDA). Devuelve lo usado de SALIDA.
unsafe fn por_cpu(m: &ScePspFMatrix4, pir: &Piramide, l: &Lote, base: *const u8, ns0: usize, st: &mut Stats) -> usize {
    unsafe {
        let vista = &mut *(&raw mut VISTA);
        let fuera = &mut *(&raw mut FUERA);
        let pant = &mut *(&raw mut PANT);
        let salida = &mut (*(&raw mut SALIDA)).0[crate::par()];
        let (nv, ni) = (l.nv as usize, l.ni as usize);
        let (d_ix, d_pr, _) = seg::tam_lote(nv, ni);
        let vs = base.add(l.ov as usize) as *const V;
        let idx = core::slice::from_raw_parts(base.add(l.ov as usize + d_ix) as *const u16, ni);
        let prim = core::slice::from_raw_parts(base.add(l.ov as usize + d_pr) as *const u16, nv);
        let vert = |k: usize| &*vs.add(prim[k] as usize);
        // primero solo la profundidad w de cada vértice (una fila de la vista): LEJOS_BIT = a más de
        // K_LADO x lado + C_LADO (un triángulo con los tres así lo dibuja bien el GE), DETRAS_BIT = detrás del
        // plano cercano. x e y solo para los vértices de los triángulos que hagan falta.
        let umbral = l.lado * K_LADO + C_LADO;
        // (la fila, aparte: leída de `m` habría que volver a cargarla en cada vértice)
        let fila = [m.x.z, m.y.z, m.z.z, m.w.z];
        let cerca = crate::profundidad::recorte();
        for i in 0..nv {
            let v = vert(i);
            let w = -(fila[0] * v.x + fila[1] * v.y + fila[2] * v.z + fila[3]);
            let marca = if w > umbral { LEJOS_BIT } else if w < CERCA { DETRAS_BIT } else { 0 };
            fuera[i] = marca | SIN_XY;
            vista[i][2] = -w;
        }
        let mut ns = ns0;
        let mut racha = seg::Racha::default();
        let mandar = |r: Option<(usize, usize)>, st: &mut Stats| {
            if let Some((v, n)) = r {
                triangulos_sin_aviso(TIPO, n, core::ptr::null(), vs.add(v) as *const c_void);
                contar(st, (n / 3) as u32);
            }
        };
        for (k, t) in idx.chunks_exact(3).enumerate() {
            let (a, b, c) = (t[0] as usize, t[1] as usize, t[2] as usize);
            let (ga, gb, gc) = (fuera[a], fuera[b], fuera[c]);
            if ga & gb & gc & LEJOS_BIT != 0 {
                mandar(racha.sumar(k), st);
                continue;
            }
            if ga & gb & gc & DETRAS_BIT != 0 {
                continue;
            }
            for &k in &[a, b, c] {
                if fuera[k] & SIN_XY != 0 {
                    let v = vert(k);
                    let p = [m.x.x * v.x + m.y.x * v.y + m.z.x * v.z + m.w.x,
                             m.x.y * v.x + m.y.y * v.y + m.z.y * v.z + m.w.y, vista[k][2]];
                    // los planos de `dist`; los dos de un lado y otro, a la vez: casi siempre está dentro de ambos
                    let w = -p[2];
                    let gw = GUARDA * w;
                    let (gx, gy) = (p[0] * F_X, p[1] * F_Y);
                    let mut f = (w - cerca < 0.0) as u8;
                    if gw - gx.abs() < 0.0 {
                        f |= ((gw - gx < 0.0) as u8) << 1 | ((gw + gx < 0.0) as u8) << 2;
                    }
                    if gw - gy.abs() < 0.0 {
                        f |= ((gw - gy < 0.0) as u8) << 3 | ((gw + gy < 0.0) as u8) << 4;
                    }
                    // planos de la pantalla (por el ojo, con margen; el menú desplaza la imagen 0.42): un
                    // triángulo entero fuera de uno no se ve, cruce o no el plano cercano
                    let (sw, tw, sx, sy) = (pir.pant[0] * w, pir.pant[1] * w, p[0] * pir.fx, p[1] * pir.fy);
                    let mut s = 0u8;
                    if sw - sx.abs() < 0.0 {
                        s |= (sw - sx < 0.0) as u8 | ((sw + sx < 0.0) as u8) << 1;
                    }
                    if tw - sy.abs() < 0.0 {
                        s |= ((tw - sy < 0.0) as u8) << 2 | ((tw + sy < 0.0) as u8) << 3;
                    }
                    vista[k] = p;
                    fuera[k] = f;
                    pant[k] = s;
                }
            }
            if pant[a] & pant[b] & pant[c] != 0 {
                continue;
            }
            crate::profundidad::mira_triangulo([vista[a], vista[b], vista[c]], pir.fx, pir.fy);
            let (fa, fb, fc) = (fuera[a] & 0x1f, fuera[b] & 0x1f, fuera[c] & 0x1f);
            if fa & fb & fc != 0 {
                continue; // fuera de un mismo plano: no se ve
            }
            if fa | fb | fc == 0 {
                mandar(racha.sumar(k), st);
                continue;
            }
            ns = recortar([P { vis: vista[a], v: *vert(a) }, P { vis: vista[b], v: *vert(b) },
                P { vis: vista[c], v: *vert(c) }], fa | fb | fc, salida, ns);
            st.mapa_rec += 1;
        }
        mandar(racha.fin(), st);
        // SALIDA pasa de la caché a memoria al final de `dibujar`, antes de que el GE la vea
        if ns > ns0 {
            triangulos_sin_aviso(TIPO, ns - ns0, core::ptr::null(), salida.as_ptr().add(ns0) as *const c_void);
            contar(st, ((ns - ns0) / 3) as u32);
        }
        ns
    }
}
