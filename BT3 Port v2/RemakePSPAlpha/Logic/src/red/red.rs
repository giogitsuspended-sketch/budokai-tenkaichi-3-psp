//! Dos jugadores por ad hoc (y por internet, con aemu o XLink Kai, que se hacen pasar por ad hoc). Las dos consolas calculan la misma
//! pelea y solo se envían los mandos; `protocolo` dice cuándo puede avanzar y `adhoc` los lleva. El plan, en Docs/port/EN_LINEA.md.
//!
//! El menú (MenuPSP) junta a los dos, copia la misma pelea en las dos consolas y deja `red_sesion.bin` junto al programa. Con él, el
//! luchador 1 es siempre el del anfitrión y el 2 el del invitado, en las dos: lo único que cambia es a quién mira la cámara y de quién
//! es el lado izquierdo del HUD. Sin él, nada de esto se mueve. Escrito por Claude para mofazz.

mod adhoc;
pub mod protocolo;

use crate::batalla::Entrada;
use crate::registro;
use adhoc::{Adhoc, Estado};
use protocolo::{bit, Llega, Protocolo, Toma, MAX_PAQUETE};
use psp::sys;

/// Sin saber nada del otro este tiempo, se ha ido. Las cargas más largas (una transformación) no pasan de unos segundos.
const PERDIDO_MS: u32 = 12_000;
/// Para encontrarse al empezar: la otra consola puede tardar más en cargar.
const BUSCAR_MS: u32 = 60_000;
const TAM_SESION: usize = 56;

/// Por qué se acabó la conexión: lo lee el menú en `red_fin.txt`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fin {
    /// No se encontró al otro.
    Nadie,
    Perdido,
    SeFue,
    /// Las dos consolas no tienen el mismo programa o la misma pelea.
    Distintas,
    /// Las dos consolas ya no calculan la misma pelea.
    Separadas,
    Fallo(&'static str, i32),
}

struct Red {
    adhoc: Adhoc,
    prot: Protocolo,
    grupo: [u8; 8],
    semilla: u32,
    nombres: [[u8; 16]; 2],
    config: u32,
    /// Retardo de la pelea; 0, sin decidir.
    retardo: u32,
    /// Cada cuánto se repite lo que se envía mientras se espera. Los repetidores de internet van por TCP, que ya repite lo perdido:
    /// insistir más solo llena la cola.
    repite: u32,
    /// Por internet: a 30 FPS, y con el ritmo y el retardo ajustándose (`protocolo::Holgura`). De cerca no hace falta.
    online: bool,
    /// Vblanks que se han pasado esperando al otro desde el último cuadro, y si hay que perder uno para no ir adelantada.
    parados: u32,
    frena: bool,
    /// Los que se han perdido así, para el registro.
    frenadas: u32,
    listo: bool,
    otro_listo: bool,
    jugando: bool,
    /// El último paso fue el primero de su actualización.
    medio: bool,
    tomas: [Toma; 2],
    nacida: u32,
    oido: u32,
    enviado: u32,
    fin: Option<Fin>,
    /// El otro se ha ido: se acaba cuando falten sus botones, no antes (los que envió hasta entonces cuentan).
    se_va: bool,
    /// Prueba sin nadie: un mando al azar por consola y la suma de cada actualización en `red_traza.txt` (byte 6 de la sesión).
    prueba: Option<Robot>,
    /// Lo que se ha esperado al otro, en ms, para el registro.
    esperado: u32,
    esperas: u32,
    /// Cuándo se escribió la última línea del registro.
    marca: u32,
    /// Ya se ha dicho que las dos peleas no son la misma (en una prueba, que sigue).
    avisado: bool,
}

static mut RED: Option<Red> = None;

fn red() -> Option<&'static mut Red> {
    unsafe { (*(&raw mut RED)).as_mut() }
}

fn ms() -> u32 {
    unsafe { (sys::sceKernelGetSystemTimeWide() / 1000) as u32 }
}

/// Hay otro jugador en otra consola.
pub fn activa() -> bool {
    red().is_some()
}

/// Los dos ya pelean a la vez.
pub fn jugando() -> bool {
    red().is_some_and(|r| r.jugando)
}

/// Los dos ya pelean a la vez, por internet.
pub fn en_linea() -> bool {
    red().is_some_and(|r| r.jugando && r.online)
}

/// Los pasos que tocan tras `pasados` vblanks: lo que se ha esperado al otro no se recupera.
pub fn pasados(pasados: u32) -> u32 {
    red().filter(|r| r.jugando && r.online).map_or(pasados, |r| protocolo::sin_parados(pasados, core::mem::take(&mut r.parados)))
}

/// 1 si esta consola va adelantada: que este cuadro dure un vblank más.
pub fn frenar() -> u32 {
    let Some(r) = red().filter(|r| r.online && r.frena) else { return 0 };
    r.frena = false;
    r.parados += 1;
    r.frenadas += 1;
    1
}

/// El luchador de esta consola: 0 (el de siempre) o 1.
pub fn yo() -> usize {
    red().map_or(0, |r| r.prot.yo)
}

pub fn semilla() -> Option<u32> {
    red().map(|r| r.semilla)
}

pub fn nombre(lado: usize) -> Option<&'static [u8]> {
    red().map(|r| &r.nombres[lado]).map(|n| &n[..n.iter().position(|&c| c == 0).unwrap_or(n.len())])
}

/// Al arrancar: si el menú ha dejado una sesión, se abre la red (antes que los modelos: sus módulos necesitan memoria).
pub unsafe fn iniciar() {
    let mut b = [0u8; TAM_SESION + 1];
    // `red_fija.bin`, para las pruebas sin menú: lo mismo, pero no se gasta
    let hay = [&b"red_sesion.bin\0"[..], b"red_fija.bin\0"].iter().any(|a| crate::pruebas::leer(a, &mut b) == Some(TAM_SESION));
    if !hay || &b[..4] != b"BT3R" || b[4] != protocolo::VERSION {
        return;
    }
    // una vez: abrir luego el programa a mano no busca a nadie
    registro::borrar(b"red_sesion.bin\0");
    registro::borrar(b"red_fin.txt\0");
    let yo = (b[5] & 1) as usize;
    let mut r = Red {
        adhoc: Adhoc::CERRADO,
        prot: Protocolo::nuevo(yo, u16::from_le_bytes([b[8], b[9]]), 2),
        grupo: core::array::from_fn(|i| b[16 + i]),
        semilla: u32::from_le_bytes([b[12], b[13], b[14], b[15]]),
        nombres: [0, 1].map(|l| core::array::from_fn(|i| b[24 + 16 * l + i])),
        config: protocolo::Suma(programa()).mas(unsafe { PELEA }).0,
        retardo: if yo == 0 { b[7] as u32 } else { 0 },
        repite: if b[11] != 0 { 33 } else { 8 },
        online: b[11] != 0,
        parados: 0,
        frena: false,
        frenadas: 0,
        listo: false,
        otro_listo: false,
        jugando: false,
        medio: false,
        tomas: [Toma::default(); 2],
        nacida: ms(),
        oido: 0,
        enviado: 0,
        fin: None,
        se_va: false,
        prueba: (b[6] != 0).then_some(Robot { azar: (0x1234_5678 ^ (yo as u32 * 0x5DEE_CE66)).wrapping_mul(b[6] as u32 * 2 - 1), quedan: 0, bits: 0, sx: 0, sy: 0 }),
        esperado: 0,
        esperas: 0,
        marca: 0,
        avisado: false,
    };
    if b[10] != 0 {
        crate::poner_30(true); // pruebas: las dos consolas a distinto ritmo de dibujo
    }
    let antes = unsafe { sys::sceKernelTotalFreeMemSize() };
    unsafe { r.adhoc.abrir(yo == 0, &r.grupo) };
    let despues = unsafe { sys::sceKernelTotalFreeMemSize() };
    let mut n = [[0u8; 24]; 3];
    let [n0, n1, n2] = &mut n;
    registro::linea(&[b"red: luchador ", registro::num(yo as i64 + 1, n0), b", memoria ", registro::num(antes as i64 / 1024, n1), b" -> ",
        registro::num(despues as i64 / 1024, n2), b" KB"]);
    unsafe { *(&raw mut RED) = Some(r) };
}

/// Lo que tiene que ser igual en las dos consolas del programa: su largo y un trozo de cada 64 KB.
/// La huella del programa, que solo se lee una vez.
pub fn programa() -> u32 {
    static mut H: u32 = 0;
    unsafe {
        if H == 0 {
            H = huella().max(1);
        }
        H
    }
}

fn huella() -> u32 {
    use sys::{IoOpenFlags, IoWhence};
    let mut s = protocolo::Suma::NUEVA;
    unsafe {
        for ruta in [&b"COMBATE.PBP\0"[..], b"EBOOT.PBP\0"] {
            let fd = sys::sceIoOpen(ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
            if fd.0 < 0 {
                continue;
            }
            let largo = sys::sceIoLseek(fd, 0, IoWhence::End);
            s = s.mas(largo as u32);
            let mut b = [0u8; 256];
            // (el principio no: el PARAM.SFO lleva la memoria que pide cada una)
            let mut o = 0x20000;
            while o + 256 < largo {
                sys::sceIoLseek(fd, o, IoWhence::Set);
                sys::sceIoRead(fd, b.as_mut_ptr() as *mut _, 256);
                s = b.chunks_exact(4).fold(s, |s, c| s.mas(u32::from_le_bytes([c[0], c[1], c[2], c[3]])));
                o += 0x10000;
            }
            sys::sceIoClose(fd);
            break;
        }
    }
    s.0
}

/// Añade a la comprobación algo que tiene que ser igual en las dos (la pelea del menú).
pub fn mezclar_config(x: u32) {
    unsafe { PELEA = x }
}

/// La pelea del menú, que se lee antes de abrir la red.
static mut PELEA: u32 = 0;

impl Red {
    fn acabar(&mut self, f: Fin) {
        if self.fin.is_none() {
            self.fin = Some(f);
            let mut n = [0u8; 24];
            let (a, b): (&[u8], i32) = match f {
                Fin::Nadie => (b"nadie", 0),
                Fin::Perdido => (b"perdido", 0),
                Fin::SeFue => (b"se fue", 0),
                Fin::Distintas => (b"distintas", 0),
                Fin::Separadas => (b"separadas", 0),
                Fin::Fallo(q, c) => (q.as_bytes(), c),
            };
            let n = registro::num(b as i64, &mut n);
            registro::linea(&[b"red: fin, ", a, b" ", n]);
            registro::archivo(b"red_fin.txt\0", &[a, b" ", n]);
        }
    }

    /// Lo que ha llegado y el encuentro. No espera.
    fn atender(&mut self) {
        let ahora = ms();
        unsafe { self.adhoc.avanzar() };
        if let Estado::Error(q, c) = self.adhoc.estado {
            self.acabar(Fin::Fallo(q, c));
        }
        let mut p = [0u8; MAX_PAQUETE];
        for _ in 0..16 {
            let Some(n) = (unsafe { self.adhoc.recibir(&mut p) }) else { break };
            let que = self.prot.recibir(&p[..n], ahora);
            // el otro es el primero que habla de esta pelea: la sesión sale de su semilla, que solo saben los dos
            if que != Llega::Nada && !self.adhoc.fijado {
                self.adhoc.fijar();
            }
            match que {
                Llega::Nada => continue,
                Llega::Hola { config, listo, .. } => {
                    if config != self.config {
                        self.acabar(Fin::Distintas);
                    }
                    self.otro_listo |= listo;
                }
                Llega::Tomas => self.otro_listo = true,
                Llega::Adios if self.jugando => self.se_va = true,
                Llega::Adios => self.acabar(Fin::SeFue),
            }
            self.oido = ahora;
        }
        let (desde, tope, f) = if self.oido == 0 { (self.nacida, BUSCAR_MS, Fin::Nadie) } else { (self.oido, PERDIDO_MS, Fin::Perdido) };
        // (las cargas del principio son largas y en ellas no se envía nada)
        if ahora.wrapping_sub(desde) > if self.jugando { tope } else { BUSCAR_MS } {
            self.acabar(f);
        }
        // cada 5 s mientras busca, para saber dónde se queda
        if self.oido == 0 && ahora.wrapping_sub(self.marca) >= 5_000 {
            self.marca = ahora;
            let mut e = 0;
            unsafe { sys::sceNetAdhocctlGetState(&mut e) };
            let mut n = [[0u8; 24]; 2];
            let [a, b] = &mut n;
            registro::linea(&[b"red: buscando, ", registro::num((ahora.wrapping_sub(self.nacida) / 1000) as i64, a), b" s, estado ",
                registro::num(e as i64, b), if self.adhoc.estado == Estado::Conectada { b", visto" } else { b", nadie" }]);
        }
    }

    /// Si las dos peleas ya no son la misma se acaba: cada uno vería ganar a quien no es. Una prueba sigue, para tener la traza entera.
    fn separadas(&mut self) -> bool {
        let Some(x) = self.prot.separadas else { return false };
        if !self.avisado {
            self.avisado = true;
            let mut n = [0u8; 24];
            registro::linea(&[b"red: LAS PELEAS SE SEPARAN en la actualizacion ", registro::num(x as i64, &mut n)]);
        }
        if self.prueba.is_some() {
            return false;
        }
        // con la suma de aquí el otro lo ve también, y no cree que se le ha dejado solo
        for _ in 0..3 {
            self.enviar_tomas();
        }
        self.acabar(Fin::Separadas);
        true
    }

    fn enviar_tomas(&mut self) {
        let mut p = [0u8; MAX_PAQUETE];
        let ahora = ms();
        let n = self.prot.paquete(&mut p, ahora);
        unsafe { self.adhoc.enviar(&mut p[..n]) };
        self.enviado = ahora;
    }
}

/// Un cuadro antes de la pelea: buscar, saludar y medir. `cargado`: aquí ya se puede empezar. Cierto cuando pueden los dos.
pub fn esperar_al_otro(cargado: bool) -> bool {
    let Some(r) = red() else { return cargado };
    if r.jugando {
        return cargado;
    }
    r.atender();
    if r.adhoc.estado == Estado::Conectada {
        // el anfitrión mide antes la ida y vuelta, que decide el retardo
        if cargado && !r.listo && (r.prot.yo == 1 || r.prot.medidas >= 12) {
            if r.prot.yo == 0 && r.retardo == 0 {
                r.retardo = protocolo::retardo_para(r.prot.ida_vuelta);
            }
            r.listo = true;
        }
        let ahora = ms();
        if ahora.wrapping_sub(r.enviado) >= if r.repite > 16 { r.repite } else { 1 } {
            let mut p = [0u8; MAX_PAQUETE];
            let n = r.prot.hola(&mut p, ahora, r.config, r.listo, r.retardo);
            unsafe { r.adhoc.enviar(&mut p[..n]) };
            r.enviado = ahora;
        }
    }
    let otro = r.otro_listo && (r.prot.yo == 0 || r.prot.retardo_otro != 0);
    r.fin.is_none() && r.listo && otro
}

/// Empieza la pelea en las dos: a partir de aquí, un paso con `paso` por cada paso de la lógica.
pub fn empezar() {
    if let Some(r) = red().filter(|r| !r.jugando) {
        let d = if r.prot.yo == 0 { r.retardo } else { r.prot.retardo_otro };
        r.prot.empezar(d);
        (r.jugando, r.medio) = (true, false);
        r.oido = ms();
        r.marca = r.oido;
        let mut n = [[0u8; 24]; 2];
        let [n0, n1] = &mut n;
        registro::linea(&[b"red: empieza, retardo ", registro::num(d as i64, n0), b", ida y vuelta ",
            registro::num(r.prot.ida_vuelta as i64, n1), b" ms"]);
    }
}

/// Mantiene unos botones y una dirección al azar durante un rato, y luego otros. Nunca START.
struct Robot {
    azar: u32,
    quedan: u32,
    bits: u32,
    sx: i8,
    sy: i8,
}

impl Robot {
    fn azar(&mut self) -> u32 {
        self.azar ^= self.azar << 13;
        self.azar ^= self.azar >> 17;
        self.azar ^= self.azar << 5;
        self.azar >> 3
    }

    fn mando(&mut self) -> Toma {
        if self.quedan == 0 {
            use bit::*;
            self.quedan = 2 + self.azar() % 20;
            const CUALES: [u32; 16] = [0, RUSH, RUSH, RUSH, RUSH, DASH, DASH | RUSH, GUARDIA, CARGA, CARGA, BLAST | BLAST_P, CARGA | BLAST | BLAST_P,
                CARGA | SUBIR | BLAST | BLAST_P, SUBIR, BAJAR, FIJAR_P];
            self.bits = CUALES[self.azar() as usize % CUALES.len()];
            if self.azar() % 24 == 0 {
                self.bits = TRANSFORMAR_P;
            }
            const DIRS: [(i8, i8); 8] = [(0, 0), (0, -127), (0, -127), (127, 0), (-127, 0), (0, 127), (90, -90), (0, 0)];
            (self.sx, self.sy) = DIRS[self.azar() as usize % DIRS.len()];
        } else {
            self.bits &= !bit::FLANCOS;
        }
        self.quedan -= 1.min(self.quedan);
        Toma { bits: self.bits, sx: self.sx, sy: self.sy }
    }
}

fn toca_primero_(r: &Red, en_tick: Option<bool>) -> bool {
    en_tick.map_or(!r.medio, |t| !t)
}

/// Si el paso que viene es el primero de su actualización.
pub fn toca_primero(en_tick: Option<bool>) -> bool {
    red().is_some_and(|r| toca_primero_(r, en_tick))
}

/// Un paso de 60 Hz. `en_tick`: con los luchadores en marcha, si es el segundo de su actualización. `mando`: el de aquí. En el primero
/// de cada actualización se toma el mando y se espera a las entradas de los dos. Devuelve si es el primero; None si se ha perdido.
#[inline(never)]
pub fn paso(en_tick: Option<bool>, mando: Toma, suma: impl FnOnce() -> u32) -> Option<bool> {
    let r = red()?;
    if r.fin.is_some() {
        return None;
    }
    let mut mando = mando;
    if r.prueba.is_some() {
        let mio = mando.bits & (bit::LEIDA | 3 << bit::VOZ);
        mando = if toca_primero_(r, en_tick) { r.prueba.as_mut().map_or(mando, |q| q.mando()) } else { Toma::default() };
        mando.bits |= mio;
    }
    r.prot.apuntar(mando.bits);
    let primero = toca_primero_(r, en_tick);
    r.medio = primero;
    if !primero {
        return Some(false);
    }
    r.prot.tomar(mando);
    r.enviar_tomas();
    let (t0, v0) = (ms(), unsafe { sys::sceDisplayGetVcount() });
    loop {
        r.atender();
        if r.separadas() {
            return None;
        }
        if let Some(t) = r.prot.listas() {
            r.tomas = t;
            break;
        }
        if r.se_va {
            r.acabar(Fin::SeFue);
        }
        if r.fin.is_some() {
            return None;
        }
        if ms().wrapping_sub(r.enviado) >= r.repite {
            r.enviar_tomas();
        }
        unsafe { sys::sceKernelDelayThread(500) };
    }
    let e = ms().wrapping_sub(t0);
    r.esperado += e;
    r.esperas += (e > 4) as u32;
    if r.online {
        r.parados += unsafe { sys::sceDisplayGetVcount() }.wrapping_sub(v0);
        r.prot.medir_holgura(t0, t0.wrapping_add(e));
        r.frena |= r.prot.ajustar();
    }
    let suma = suma_si(r.prueba.is_some() || r.prot.n % protocolo::COMPRUEBA == 0, suma);
    if r.prueba.is_some() {
        let mut n = [[0u8; 24]; 4];
        let [a, b, c, d] = &mut n;
        registro::anadir_a(b"red_traza.txt\0", &[registro::num(r.prot.n as i64, a), b" ", registro::num(suma as i64, b), b" ",
            registro::num(r.tomas[0].bits as i64, c), b" ", registro::num(r.tomas[1].bits as i64, d)]);
    }
    if r.prot.n % protocolo::COMPRUEBA == 0 {
        r.prot.comprobar(suma);
        if r.prot.n % 320 == 0 {
            let mut n = [[0u8; 24]; 11];
            let [a, b, c, d, f, g, h, i, j, k, l] = &mut n;
            registro::linea(&[b"red: actualizacion ", registro::num(r.prot.n as i64, a), b", ida y vuelta ",
                registro::num(r.prot.ida_vuelta as i64, b), b" ms, esperas ", registro::num(r.esperas as i64, c), b" (",
                registro::num(r.esperado as i64, d), b" ms), reloj ",
                registro::num(unsafe { sys::scePowerGetCpuClockFrequencyInt() } as i64, f), b"/",
                registro::num(unsafe { sys::scePowerGetBusClockFrequencyInt() } as i64, g), b", ms por actualizacion ",
                registro::num((ms().wrapping_sub(r.marca) / 320) as i64, h), b", libre ",
                registro::num(unsafe { sys::sceKernelTotalFreeMemSize() } as i64 / 1024, i), b" KB, bloque mayor ",
                registro::num(unsafe { sys::sceKernelMaxFreeMemSize() } as i64 / 1024, j), b" KB, retardo ", registro::num(r.prot.retardo as i64, k), b", frenadas ", registro::num(r.frenadas as i64, l)]);
            r.marca = ms();
            (r.esperado, r.esperas) = (0, 0);
        }
    }
    if r.separadas() {
        return None;
    }
    r.prot.avanzar();
    // nadie toca un botón mientras mira la entrada de los dos: que la consola no se duerma
    unsafe { sys::scePowerTick(sys::PowerTick::All) };
    Some(true)
}

fn suma_si(si: bool, f: impl FnOnce() -> u32) -> u32 {
    if si { f() } else { 0 }
}

/// La actualización que se acaba de recibir.
pub fn n() -> u32 {
    red().map_or(0, |r| r.prot.n)
}

/// Es una prueba sin nadie (`Robot`).
pub fn prueba() -> bool {
    red().is_some_and(|r| r.prueba.is_some())
}

pub fn separadas() -> bool {
    red().is_some_and(|r| r.prot.separadas.is_some())
}

/// Lo que se perdió, para salir de la pelea.
pub fn perdida() -> bool {
    red().is_some_and(|r| r.fin.is_some())
}

/// La entrada del luchador `lado` en este paso (los flancos, solo en el primero de la actualización).
pub fn entrada(lado: usize, primero: bool) -> Entrada {
    red().map_or(Entrada::default(), |r| de_toma(r.tomas[lado], primero))
}

/// Los dos a la vez, para lo que no es de ninguno: los menús de la batalla y START.
pub fn de_los_dos() -> u32 {
    red().map_or(0, |r| r.tomas[0].bits | r.tomas[1].bits)
}

/// Las dos consolas han leído ya lo que se pidió.
pub fn leida() -> bool {
    red().is_some_and(|r| r.tomas[0].bits & r.tomas[1].bits & bit::LEIDA != 0)
}

/// Suena la voz de cada luchador, en cualquiera de las dos.
pub fn voces() -> [bool; 2] {
    let b = de_los_dos();
    [0, 1].map(|l| b >> (bit::VOZ + l) & 1 != 0)
}

pub fn toma(e: &Entrada, mas: u32) -> Toma {
    let b = |si: bool, x: u32| if si { x } else { 0 };
    Toma {
        bits: b(e.dash, bit::DASH) | b(e.guardia, bit::GUARDIA) | b(e.carga, bit::CARGA) | b(e.subir, bit::SUBIR) | b(e.bajar, bit::BAJAR)
            | b(e.rush, bit::RUSH) | b(e.blast, bit::BLAST) | b(e.blast_p, bit::BLAST_P) | b(e.fijar_p, bit::FIJAR_P)
            | b(e.transformar_p, bit::TRANSFORMAR_P) | b(e.fusion_p, bit::FUSION_P) | b(e.relevo_p, bit::RELEVO_P) | b(e.miembro > 0, bit::MIEMBRO_SIG)
            | b(e.miembro < 0, bit::MIEMBRO_ANT) | b(e.camara_p, bit::CAMARA_P) | mas,
        sx: (e.sx * 127.0) as i8,
        sy: (e.sy * 127.0) as i8,
    }
}

fn de_toma(t: Toma, primero: bool) -> Entrada {
    let h = |x: u32| t.bits & x != 0;
    let p = |x: u32| primero && h(x);
    Entrada {
        sx: t.sx as f32 / 127.0,
        sy: t.sy as f32 / 127.0,
        dash: h(bit::DASH),
        guardia: h(bit::GUARDIA),
        carga: h(bit::CARGA),
        subir: h(bit::SUBIR),
        bajar: h(bit::BAJAR),
        rush: h(bit::RUSH),
        blast: h(bit::BLAST),
        blast_p: p(bit::BLAST_P),
        fijar_p: p(bit::FIJAR_P),
        transformar_p: p(bit::TRANSFORMAR_P),
        fusion_p: p(bit::FUSION_P),
        relevo_p: p(bit::RELEVO_P),
        miembro: p(bit::MIEMBRO_SIG) as i8 - p(bit::MIEMBRO_ANT) as i8,
        camara_p: p(bit::CAMARA_P),
    }
}

/// Al salir de la pelea: se despide y quita los módulos de red.
#[allow(dead_code)]
#[inline(never)]
pub unsafe fn cerrar() {
    if let Some(r) = red() {
        unsafe {
            // que al otro le hayan llegado todos los botones de aquí: con ellos sale de la pelea en el mismo paso
            let desde = ms();
            while r.jugando && r.fin.is_none() && !r.se_va && r.prot.pendientes() && ms().wrapping_sub(desde) < 2_000 {
                r.atender();
                if ms().wrapping_sub(r.enviado) >= r.repite {
                    r.enviar_tomas();
                }
                sys::sceKernelDelayThread(4_000);
            }
            if r.jugando && r.fin.is_none() {
                r.enviar_tomas();
                r.enviar_tomas();
            }
            let mut p = [0u8; MAX_PAQUETE];
            for _ in 0..3 {
                let n = r.prot.adios(&mut p, ms());
                r.adhoc.enviar(&mut p[..n]);
                sys::sceKernelDelayThread(10_000);
            }
            r.adhoc.cerrar();
            *(&raw mut RED) = None;
        }
    }
}
