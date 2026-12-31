//! Las tres pantallas de carga del juego (src/sys/loading.c): Goku come, Vegeta hace flexiones y Gohan saca espadas, a golpe de X.
//!
//! El combate carga en el hilo principal, que se pasa segundos sin soltar el control: la pantalla va en un hilo propio, con más prioridad.
//! Dibuja con la CPU, porque el GE y sceGu son del otro, en los dos primeros búferes de pantalla; mientras `activa()`, el principal dibuja
//! solo en el tercero y no lo enseña. Solo se repinta lo que cambia.
//!
//! Orden: empezar -> (todo cargado) lista() pide el fundido y, cuando la pantalla ya está en negro, da true -> empieza el combate ->
//! cuadro() -> el principal vuelve a enseñar lo suyo, desde el primer cuadro de la pelea ya dibujado.

use core::ffi::c_void;
use core::sync::atomic::{AtomicU32, Ordering};
use psp::sys::{self, CtrlButtons, DisplayPixelFormat, SceCtrlData};

/// Scripts/exportar_carga.py (el formato, allí).
static DATOS: &[u8] = include_bytes!("carga.bin");

/// The pictures. The converter for Windows writes them into the finished program (Conversor/convertir.py), so the compiler must not look at what is
/// there while building: with the empty slot it worked out the sizes as zeros, and the loading screen panicked in every converted game.
fn datos() -> &'static [u8] {
    core::hint::black_box(DATOS)
}

const ANCHO: usize = 480;
const ALTO: usize = 272;
const FILA: usize = 512;
/// Cuadros de 30 Hz de cada fundido: 1 segundo, como Fade_Start(0, _, 1.0f).
const FUNDIDO: i32 = 30;
const ESPADAS: usize = 30;
/// Lo más que se dibuja: Goku, la mesa y cien tazones.
const EN_LISTA: usize = 102;

// imágenes de carga.bin
const GOKU: usize = 0;
const MESA: usize = 2;
const TAZON: usize = 3;
const VEGETA: usize = 5;
const GLOBO: usize = 7;
const CIFRAS: usize = 13;
const PUNTO: usize = 23;
const GOHAN: usize = 24;
const GOHAN_DE_PIE: usize = 26;
const SOMBRA: usize = 27;
const ESPADA: usize = 28;

const QUIETA: u32 = 0;
const CARGANDO: u32 = 1;
const ACABAR: u32 = 2;
const NEGRO: u32 = 3;
static ESTADO: AtomicU32 = AtomicU32::new(QUIETA);

static mut BUFERES: [*mut u32; 2] = [core::ptr::null_mut(); 2];
static mut PANTALLA: Pantalla = Pantalla::VACIA;

/// LoadScreen (sys/loading.h), con los números del original.
struct Pantalla {
    tipo: u32,
    /// Cuadros desde el último paso de la animación.
    reloj: u32,
    cuenta: u32,
    pulsaciones: i32,
    fotograma: usize,
    ciclos: u32,
    pulsado: bool,
    sacada: bool,
    /// Espadas: x, y (en la pantalla original) y si ya está fuera.
    espadas: [(i32, i32, bool); ESPADAS],
    cual: usize,
    /// El latido del globo.
    tam: f32,
    angulo: f32,
    azar: u32,
}

/// Lo que se ve: imagen y esquina, ya en puntos de la PSP.
type Lista = ([(u8, i16, i16); EN_LISTA], usize);

impl Pantalla {
    const VACIA: Pantalla = Pantalla {
        tipo: 0, reloj: 0, cuenta: 0, pulsaciones: 0, fotograma: 0, ciclos: 0, pulsado: false, sacada: false,
        espadas: [(0, 0, false); ESPADAS], cual: 0, tam: 0.0, angulo: 0.0, azar: 1,
    };

    fn al_azar(&mut self, n: u32) -> u32 {
        // xorshift32
        self.azar ^= self.azar << 13;
        self.azar ^= self.azar >> 17;
        self.azar ^= self.azar << 5;
        (self.azar >> 8) % n
    }

    /// Load_InitScreen: una distinta de la anterior (`ultima` = tipo + 1, 0 si no hubo).
    fn nueva(semilla: u32, ultima: u32) -> Pantalla {
        let mut p = Pantalla { azar: semilla | 1, ..Pantalla::VACIA };
        loop {
            p.tipo = p.al_azar(3);
            if p.tipo + 1 != ultima {
                break;
            }
        }
        (p.pulsaciones, p.ciclos) = [(1, 3), (2, 1), (5, 5)][p.tipo as usize];
        if p.tipo == 2 {
            p.esparcir();
        }
        p
    }

    fn esparcir(&mut self) {
        for i in 0..ESPADAS {
            let x = 0x10 + self.al_azar(0x19C - 0x10 + 1) as i32;
            let y = 0x30 + self.al_azar(0x160 - 0x30 + 1) as i32;
            self.espadas[i] = (x, y, false);
        }
        self.cual = self.al_azar(ESPADAS as u32) as usize;
    }

    /// Load_UpdateScreen y, del dibujo, el latido del globo.
    fn paso(&mut self) {
        match self.tipo {
            0 => {
                if self.reloj > 12 || self.pulsaciones == 0 {
                    self.pulsaciones = 1;
                    self.fotograma ^= 1;
                    self.reloj = 0;
                    if self.fotograma == 0 {
                        self.ciclos -= 1;
                        if self.ciclos == 0 {
                            self.cuenta = (self.cuenta + 1).min(100);
                            self.ciclos = 3;
                        }
                    }
                }
            }
            1 => {
                if self.pulsaciones == 0 {
                    self.fotograma ^= 1;
                    self.pulsaciones = self.fotograma as i32 + 2;
                    if self.fotograma == 0 {
                        self.cuenta = (self.cuenta + 1).min(999);
                    }
                }
                self.tam += seno(self.angulo) * 0.5;
                self.angulo += 0.2;
                if self.angulo >= core::f32::consts::PI {
                    self.angulo -= 2.0 * core::f32::consts::PI;
                }
            }
            _ => {
                if self.reloj > 12 || self.pulsado {
                    self.reloj = 0;
                    self.fotograma ^= 1;
                    if self.sacada {
                        if (self.cuenta as usize) < ESPADAS {
                            loop {
                                self.cual = self.al_azar(ESPADAS as u32) as usize;
                                if !self.espadas[self.cual].2 {
                                    break;
                                }
                            }
                        } else {
                            self.cuenta = 0;
                            self.esparcir();
                        }
                        self.sacada = false;
                    }
                }
                if self.pulsaciones == 0 && self.fotograma == 1 {
                    self.espadas[self.cual].2 = true;
                    self.pulsaciones = 5;
                    self.sacada = true;
                    self.cuenta += 1;
                }
            }
        }
        self.reloj += 1;
    }

    /// Load_ReadInput.
    fn mando(&mut self, pulsado: bool) {
        self.pulsado = pulsado;
        if pulsado {
            self.pulsaciones = (self.pulsaciones - 1).max(0);
        }
    }

    fn fondo(&self) -> u32 {
        [0xFF68_4922, 0xFF12_1046, 0xFF18_521F][self.tipo as usize]
    }

    /// Load_DrawScreen.
    fn lista(&self) -> Lista {
        let mut l: Lista = ([(0, 0, 0); EN_LISTA], 0);
        let mut pon = |img: usize, x: i32, y: i32| {
            if l.1 < l.0.len() {
                l.0[l.1] = (img as u8, x as i16, y as i16);
                l.1 += 1;
            }
        };
        match self.tipo {
            0 => {
                pon(GOKU + self.fotograma, ex(0x2D), ey(0x109));
                pon(MESA, ex(0x13), ey(0x13E));
                // una pila por cada diez tazones, y la que se está haciendo
                let mut pila = |n: u32, dx: i32, dy: i32| {
                    for i in 0..n as i32 {
                        let y = if i == 0 { 0x145 } else { 0x13F - (i - 1) * 6 };
                        pon(TAZON + (i > 0) as usize, ex(0x71 + dx), ey(y + dy));
                    }
                };
                pila(self.cuenta % 10, 0, 0);
                for i in 0..self.cuenta / 10 {
                    pila(10, 30 + i as i32 * 25, 60);
                }
            }
            1 => {
                pon(VEGETA + self.fotograma, ex(0x1A), ey(0x129));
                let t = self.latido();
                pon(GLOBO + t as usize, ex(0x79 - t), ey(0x141 - t));
                let c = self.cuenta;
                let n = if c == 0 || c > 99 { 3 } else if c > 9 { 2 } else { 1 };
                // las cifras, centradas en el globo
                let x0 = 0x8B + (3 - n) * 5;
                for i in 0..n {
                    let cifra = if c == 0 { PUNTO } else { CIFRAS + (c / 10u32.pow((n - 1 - i) as u32) % 10) as usize };
                    pon(cifra, ex(x0 + i * 12), ey(0x151));
                }
            }
            _ => {
                let (x, y, _) = self.espadas[self.cual];
                // las espadas de detrás, Gohan y las de delante
                let espadas = |delante: bool, pon: &mut dyn FnMut(usize, i32, i32)| {
                    for (i, e) in self.espadas.iter().enumerate() {
                        if i != self.cual && !e.2 && (e.1 + 0x20 > y + 0x40) == delante {
                            pon(ESPADA, ancha(e.0), ey(e.1));
                        }
                    }
                };
                espadas(false, &mut pon);
                if self.sacada {
                    pon(SOMBRA, ancha(x), ey(y));
                }
                pon(if self.sacada { GOHAN_DE_PIE } else { GOHAN + self.fotograma }, ancha(x), ey(y - 0x40));
                espadas(true, &mut pon);
            }
        }
        l
    }

    fn latido(&self) -> i32 {
        (self.tam as i32).clamp(0, 5)
    }

    /// Cambia siempre que cambia lo que se ve.
    fn firma(&self) -> u32 {
        self.cuenta << 16 | (self.cual as u32) << 8 | (self.latido() as u32) << 4 | (self.sacada as u32) << 1 | self.fotograma as u32
    }

    /// La primera fila en la que algo se mueve: por encima solo hay fondo.
    fn primera_fila(&self) -> usize {
        if self.tipo == 2 { 0 } else { 150 }
    }
}

/// De la pantalla original (512 x 448, a 4:3) a la de la PSP, sin ensanchar: lo de Goku y Vegeta queda abajo a la izquierda.
fn ex(x: i32) -> i32 {
    (x * 85 + 60) / 120
}

fn ey(y: i32) -> i32 {
    (y * 17 + 14).div_euclid(28)
}

/// Las espadas se reparten por toda la pantalla de 16:9; cada una mide 45 puntos.
fn ancha(x: i32) -> i32 {
    x * (ANCHO as i32 - 45) / (0x200 - 0x40)
}

/// Seno en [-pi, pi], por parábolas: el hilo no pide el VFPU, y para un latido sobra.
fn seno(x: f32) -> f32 {
    const PI: f32 = core::f32::consts::PI;
    4.0 / PI * x - 4.0 / (PI * PI) * x * if x < 0.0 { -x } else { x }
}

fn u16_en(o: usize) -> usize {
    datos()[o] as usize | (datos()[o + 1] as usize) << 8
}

fn u32_en(o: usize) -> usize {
    u16_en(o) | u16_en(o + 2) << 16
}

/// Un punto (de rojo a azul, de abajo arriba) con el brillo `f` de 0 a 256.
fn oscuro(c: u32, f: u32) -> u32 {
    0xFF00_0000 | ((c & 0xFF00FF) * f >> 8 & 0xFF00FF) | ((c & 0xFF00) * f >> 8 & 0xFF00)
}

/// Pinta las filas desde `desde` en `bufer`, cada una montada antes en memoria normal: sin parpadeos y sin leer de la VRAM.
unsafe fn pintar(p: &Pantalla, bufer: *mut u32, desde: usize, brillo: u32) {
    let n = u32_en(8);
    let paletas = 12 + 12 * n;
    let lista = p.lista();
    let fondo = p.fondo();
    for y in desde..ALTO {
        let mut fila = [fondo; ANCHO];
        for &(img, x0, y0) in &lista.0[..lista.1] {
            let e = 12 + 12 * img as usize;
            let (w, h) = (u16_en(e), u16_en(e + 2));
            let v = y as i32 - y0 as i32;
            if v < 0 || v >= h as i32 {
                continue;
            }
            let pal = &datos()[paletas + 1024 * u32_en(e + 4)..][..1024];
            let ini = u32_en(e + 8) + v as usize * w;
            for (k, &i) in datos()[ini..ini + w].iter().enumerate() {
                let x = x0 as i32 + k as i32;
                let c = &pal[i as usize * 4..i as usize * 4 + 4];
                if c[3] == 0 || x < 0 || x >= ANCHO as i32 {
                    continue;
                }
                let d = &mut fila[x as usize];
                let c32 = u32::from_le_bytes([c[0], c[1], c[2], 0xFF]);
                *d = if c[3] == 255 {
                    c32
                } else {
                    let a = c[3] as u32 + 1;
                    0xFF00_0000 | (oscuro(c32, a) & 0xFFFFFF) + (oscuro(*d, 256 - a) & 0xFFFFFF)
                };
            }
        }
        if brillo < 256 {
            fila.iter_mut().for_each(|c| *c = oscuro(*c, brillo));
        }
        unsafe { core::ptr::copy_nonoverlapping(fila.as_ptr(), bufer.add(y * FILA), ANCHO) };
    }
}

unsafe extern "C" fn hilo(_args: usize, _argp: *mut c_void) -> i32 {
    unsafe {
        crate::desactivar_excepciones_fpu();
        let p = &mut *(&raw mut PANTALLA);
        let buferes = *(&raw const BUFERES);
        let mut cual = 0;
        let mut visto = [None; 2]; // lo que hay pintado en cada búfer
        let mut brillo = 0; // de 0 a FUNDIDO
        let mut antes = CtrlButtons::all(); // la X que eligió el mapa no cuenta
        let mut reloj = sys::sceDisplayGetVcount(); // hasta dónde se ha contado
        'todo: loop {
            // pasos de 30 Hz por reloj: repintar la pantalla entera cuesta más que un paso, y contando repintados cada fundido duraba casi
            // el doble que en el juego
            let pasos = ((sys::sceDisplayGetVcount().wrapping_sub(reloj) + 1) / 2).clamp(1, 5);
            reloj = reloj.wrapping_add(pasos * 2);
            for _ in 0..pasos {
                // el fundido de salida espera a que acabe el de entrada
                let saliendo = ESTADO.load(Ordering::Acquire) == ACABAR && brillo_lleno(brillo, &visto);
                if saliendo || brillo < 0 {
                    brillo = if brillo > 0 { -(FUNDIDO - 1) } else { brillo + 1 };
                    if brillo == 0 {
                        break 'todo;
                    }
                } else {
                    brillo = (brillo + 1).min(FUNDIDO);
                }
                p.paso();
            }
            // al entrar, un nivel de cada tres: lo que cuesta pintar se lo quita a la carga
            let b = if brillo > 0 && brillo < FUNDIDO { (brillo as u32).next_multiple_of(3) } else { brillo.unsigned_abs() };
            let firma = Some((p.firma(), b));
            if visto[cual] != firma {
                let entero = visto[cual].is_none_or(|v| v.1 != b);
                pintar(p, buferes[cual], if entero { 0 } else { p.primera_fila() }, b * 256 / FUNDIDO as u32);
                visto[cual] = firma;
            }
            let mut pulsado = false;
            for vez in 0..2 {
                if vez == 0 {
                    sys::sceDisplaySetFrameBuf(buferes[cual] as *const u8, FILA, DisplayPixelFormat::Psm8888,
                        sys::DisplaySetBufSync::NextFrame);
                }
                sys::sceDisplayWaitVblankStart();
                let mut pad = SceCtrlData::default();
                sys::sceCtrlPeekBufferPositive(&mut pad, 1);
                pulsado |= (pad.buttons & !antes).contains(CtrlButtons::CROSS);
                antes = pad.buttons;
            }
            p.mando(pulsado);
            cual ^= 1;
        }
        // en negro y en el segundo búfer: el primero es el que usará antes el principal
        for y in 0..ALTO {
            core::ptr::write_bytes(buferes[1].add(y * FILA), 0, ANCHO);
        }
        sys::sceDisplaySetFrameBuf(buferes[1] as *const u8, FILA, DisplayPixelFormat::Psm8888, sys::DisplaySetBufSync::NextFrame);
        sys::sceDisplayWaitVblankStart();
        ESTADO.store(NEGRO, Ordering::Release);
        0
    }
}

fn brillo_lleno(brillo: i32, visto: &[Option<(u32, u32)>; 2]) -> bool {
    brillo == FUNDIDO && visto.iter().all(|v| v.is_some_and(|v| v.1 == FUNDIDO as u32))
}

/// Enseña una pantalla distinta de la `ultima` (tipo + 1) y devuelve la que ha salido, igual. `buferes`: los dos primeros de pantalla.
pub unsafe fn empezar(buferes: [*const u8; 2], ultima: u32) -> u32 {
    // a program whose pictures were never put in (Conversor/convertir.py) loads without the screen instead of crashing
    if !datos().starts_with(b"BT3L") {
        return ultima;
    }
    unsafe {
        PANTALLA = Pantalla::nueva(sys::sceKernelGetSystemTimeLow().wrapping_mul(2_654_435_761), ultima);
        // por fuera de la caché: una línea sin escribir caería más tarde encima de lo que ya haya dibujado ahí el GE
        BUFERES = buferes.map(|b| (b as usize | 0x4000_0000) as *mut u32);
        ESTADO.store(CARGANDO, Ordering::Release);
        // entre el sonido (0x12) y el principal (0x20)
        let id = sys::sceKernelCreateThread(b"carga\0".as_ptr(), hilo, 0x18, 0x2000, sys::ThreadAttributes::USER, core::ptr::null_mut());
        if id.0 < 0 || sys::sceKernelStartThread(id, 0, core::ptr::null_mut()) < 0 {
            crate::registro::linea(&[b"carga: sin hilo para la pantalla"]);
            ESTADO.store(QUIETA, Ordering::Release);
        }
        (*(&raw const PANTALLA)).tipo + 1
    }
}

/// La pantalla de carga tapa lo que dibuje el principal, y el mando es suyo.
pub fn activa() -> bool {
    ESTADO.load(Ordering::Acquire) != QUIETA
}

/// Se llama con todo cargado: la primera vez pide el fundido, y da true cuando ha acabado.
pub fn lista() -> bool {
    let _ = ESTADO.compare_exchange(CARGANDO, ACABAR, Ordering::AcqRel, Ordering::Acquire);
    matches!(ESTADO.load(Ordering::Acquire), NEGRO | QUIETA)
}

/// Al acabar cada cuadro del principal. false: sigue dibujando en el mismo búfer, tapado. Con el primero de la pelea ya enviado, true.
pub fn cuadro(en_batalla: bool) -> bool {
    if ESTADO.load(Ordering::Acquire) == NEGRO && en_batalla {
        ESTADO.store(QUIETA, Ordering::Release);
    }
    !activa()
}
