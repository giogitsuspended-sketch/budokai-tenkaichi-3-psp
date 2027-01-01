//! Mezclador de audio de la PSP: reemplaza los dos caminos de sonido del juego (docs/systems/audio.md) con uno solo
//! en software. Un hilo propio mezcla bloques de 1024 muestras estéreo a 44100 Hz (23 ms) y los saca por un canal de
//! sceAudio:
//!  - efectos de muestras (src/sys/snd.c, el driver SOUNDS.IRX de la IOP): bancos del juego tal cual (`banco.rs`)
//!    en ocho ranuras por máscara (1 << ranura) y voces PS-ADPCM (`vag.rs`) con volumen, panorama y tono, con la
//!    misma cola de órdenes por cuadro (32 como mucho) y las mismas asas de 16 bits que Snd_PlaySeEx;
//!  - audio en streaming (src/sys/adx.c, los reproductores de CRI ADXT): ADX (`adx.rs`) leídos del Memory Stick a
//!    trozos por el propio hilo, con el bucle de su cabecera. Cinco a la vez: la música (0, `BGM`), los dos de efectos
//!    largos (2 y 3, `SE `) y los dos de voces (4 y 5, `VIC`). El 1 (`MAP`) falta. Los efectos y las voces salen de
//!    paquetes (`SNDP`, export_psp_sonido.py) que se quedan abiertos: empezar una frase es buscar en el archivo.
//!
//! Hilos: el principal llama a las funciones públicas, que dejan órdenes en una cola de un productor y un consumidor
//! (atómicos); el hilo de audio las aplica al principio de cada bloque. Los bancos se cargan en memoria de la
//! partición de usuario (sceKernelAllocPartitionMemory, a la medida de cada archivo) y solo se liberan tras parar
//! sus voces y esperar a que el hilo lo confirme. Los bancos de voz de los luchadores no: se quedan en el Memory Stick
//! (`cabezas.rs`). Todo el sonido, con lo de este archivo, tiene que caber en 1 MB (Docs/port/SONIDO_MEMORIA.md).
//!
//! El volumen y el panorama son los del driver, medidos en la PS2: SOUNDS.IRX toca cada sonido con las bibliotecas de
//! Sony (modsesq2 y modhsyn) y el valor que acaba en la SPU2 (VOLL / VOLR, 0..0x3FFF) sale de `banco::volumen`. Todas las
//! muestras del disco llevan la misma secuencia, el mismo timbre y la misma envolvente (0x80FF / 0x5FC0: entera desde el
//! principio y corte seco), así que no hay ADSR que imitar.

// la API completa de snd.c / adx.c: parar por asa / muestra / banco, la opción de volumen de los efectos y el flag
// de bucle los usarán los sonidos del combate
#![allow(dead_code)]

use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};
use psp::sys::{self, IoOpenFlags, IoWhence};

use super::{adx, banco, cabezas, remuestra, salida, vag};

pub const HZ: u32 = 44100;
const MUESTRAS: usize = 1024;
const VOCES: usize = 32;
const RANURAS: usize = 8;
const COLA: usize = 64;

// ---------------------------------------------------------------- órdenes

#[derive(Clone, Copy)]
enum Orden {
    Nada,
    /// Snd_PlaySeEx ya escalado: ranura, muestra, volumen 0..0x7F, panorama 0..0x7F (0x40 centro), tono en
    /// centésimas (−1200..1200), asa.
    Tocar { ranura: u8, id: u8, vol: u8, pan: u8, cents: i16, asa: u16 },
    /// SndCmd tipo 2 (por asa) y tipo 1 (banco + muestra).
    PararAsa(u16),
    PararMuestra { ranura: u8, id: u8 },
    /// El banco de voz preparado en `NUEVOS` pasa a ser el del lado (`cargar_banco_voz`).
    CambiarVoz(u8),
    /// Snd_StopBank: las voces de las ranuras de la máscara.
    PararBancos(u8),
    /// La música: true empieza el archivo de `FD_MUSICA`, false la para.
    Musica(bool),
    /// El fondo del escenario (MapBgm_Play / MapBgm_Stop), igual, con `FD_AMBIENTE`.
    Ambiente(bool),
    /// Un trozo del paquete del flujo `k` (1..4), con su ganancia por lado en 1/65536; `fin` 0 lo para.
    Trozo { k: u8, ini: u32, fin: u32, gi: u32, gd: u32 },
}

static mut ORDENES: [Orden; COLA] = [Orden::Nada; COLA];
static ESCRITAS: AtomicU32 = AtomicU32::new(0);
static LEIDAS: AtomicU32 = AtomicU32::new(0);
/// Contador de bloques mezclados (para esperar a que el hilo haya aplicado las órdenes).
static BLOQUES: AtomicU32 = AtomicU32::new(0);
static EN_MARCHA: AtomicBool = AtomicBool::new(false);
/// Ganancia de la música en 1/65536 (la calcula el hilo principal con la fórmula de Adx_CalcOutVol).
static GANANCIA_MUSICA: AtomicU32 = AtomicU32::new(0);
/// Archivo de la música pedida, abierto por el hilo principal antes de la orden Musica(true); el hilo de audio lo
/// cierra.
static FD_MUSICA: AtomicI32 = AtomicI32::new(-1);
/// Lo mismo con el fondo del escenario.
static FD_AMBIENTE: AtomicI32 = AtomicI32::new(-1);
static GANANCIA_AMBIENTE: AtomicU32 = AtomicU32::new(0);
/// La pausa del combate: Snd_SetPause(4, 1) y Adx_PauseSeVoice (btl_seq.c:1351): los efectos comunes del combate, los
/// largos y las voces se quedan donde estaban; la música, el fondo y los menús siguen.
static PAUSA: AtomicBool = AtomicBool::new(false);
/// La música está sonando (la pone el hilo).
static SONANDO: AtomicBool = AtomicBool::new(false);
static SERIE: AtomicI32 = AtomicI32::new(0);

fn poner(o: Orden) -> bool {
    let e = ESCRITAS.load(Ordering::Relaxed);
    let l = LEIDAS.load(Ordering::Acquire);
    if e.wrapping_sub(l) as usize >= COLA {
        return false;
    }
    unsafe {
        (*(&raw mut ORDENES))[e as usize % COLA] = o;
    }
    ESCRITAS.store(e.wrapping_add(1), Ordering::Release);
    true
}

// ---------------------------------------------------------------- bancos

struct Ranura {
    bloque: sys::SceUid,
    datos: *const u8,
    largo: usize,
    banco: Option<banco::Banco>,
}

const RANURA_VACIA: Ranura = Ranura { bloque: sys::SceUid(0), datos: core::ptr::null(), largo: 0, banco: None };
static mut BANCOS: [Ranura; RANURAS] = [RANURA_VACIA; RANURAS];

fn ranura_de(mascara: u32) -> Option<usize> {
    (mascara != 0).then(|| mascara.trailing_zeros() as usize).filter(|&r| r < RANURAS)
}

/// Snd_LoadBankFile: carga el banco `ruta` (terminada en 0) en la ranura de la máscara, sustituyendo el que hubiera
/// (sus voces se paran antes). false si no está el archivo o no es un banco.
pub fn cargar_banco(mascara: u32, ruta: &[u8]) -> bool {
    let Some(r) = ranura_de(mascara) else { return false };
    descargar_banco(mascara);
    unsafe {
        let fd = crate::mods::abrir(ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return false;
        }
        let largo = sys::sceIoLseek(fd, 0, IoWhence::End);
        sys::sceIoLseek(fd, 0, IoWhence::Set);
        if largo <= 0 || largo > 8 << 20 {
            sys::sceIoClose(fd);
            return false;
        }
        let bloque = sys::sceKernelAllocPartitionMemory(
            sys::SceSysMemPartitionId::SceKernelPrimaryUserPartition,
            b"banco sonido\0".as_ptr(),
            sys::SceSysMemBlockTypes::Low,
            largo as u32,
            core::ptr::null_mut(),
        );
        if bloque.0 < 0 {
            sys::sceIoClose(fd);
            return false;
        }
        let datos = sys::sceKernelGetBlockHeadAddr(bloque) as *mut u8;
        let leidos = sys::sceIoRead(fd, datos as *mut c_void, largo as u32);
        sys::sceIoClose(fd);
        let b = core::slice::from_raw_parts(datos as *const u8, largo as usize);
        let banco = if leidos as i64 == largo { banco::leer(b) } else { None };
        if banco.is_none() {
            sys::sceKernelFreePartitionMemory(bloque);
            return false;
        }
        let ran = &mut (*(&raw mut BANCOS))[r];
        ran.bloque = bloque;
        ran.datos = datos;
        ran.largo = largo as usize;
        // lo último: el hilo de audio solo mira `banco`
        core::sync::atomic::fence(Ordering::Release);
        ran.banco = banco;
    }
    true
}

/// Bancos de voz (máscaras 0x10 y 0x20): la tabla del archivo, su primer KB de cada muestra y el archivo abierto, del
/// que el hilo de audio lee el resto (`cabezas.rs`). La memoria es fija, sea quien sea el personaje.
struct BancoVoz {
    fd: sys::SceUid,
    /// Muestras con la cabeza ya leída (un bit cada una).
    hechas: u64,
    cabezas: [[u8; cabezas::CABEZA]; cabezas::MUESTRAS],
}
const SIN_VOZ: BancoVoz =
    BancoVoz { fd: sys::SceUid(-1), hechas: 0, cabezas: [[0; cabezas::CABEZA]; cabezas::MUESTRAS] };
static mut BANCOS_VOZ: [BancoVoz; 2] = [SIN_VOZ; 2];
/// El que ha preparado el hilo principal y aún no ha recogido el de audio (`PENDIENTES`, un bit por lado).
static mut NUEVOS: [(sys::SceUid, Option<banco::Banco>); 2] = [(sys::SceUid(-1), None); 2];
static PENDIENTES: AtomicU32 = AtomicU32::new(0);
/// Primera ranura de voz: máscara 0x10.
const RANURA_VOZ: usize = 4;

/// Snd_LoadBankFile de un banco de voz: aquí solo se lee su tabla; el cambio lo hace el hilo de audio al empezar un
/// bloque, sin que el juego lo espere (al transformarse se cambia en mitad de la pelea).
#[inline(never)]
fn cargar_banco_voz(lado: usize, ruta: &[u8]) -> bool {
    let bit = 1 << lado;
    unsafe {
        while PENDIENTES.load(Ordering::Acquire) & bit != 0 && EN_MARCHA.load(Ordering::Acquire) {
            crate::dormir::atender();
            sys::sceKernelDelayThread(2000);
        }
        let fd = abrir_y_anotar(ruta);
        let banco = if fd.0 < 0 { None } else { tabla_de(fd) };
        if banco.is_none() && fd.0 >= 0 {
            sys::sceIoClose(fd);
        }
        let hay = banco.is_some();
        (*(&raw mut NUEVOS))[lado] = (if hay { fd } else { sys::SceUid(-1) }, banco);
        PENDIENTES.fetch_or(bit, Ordering::Release);
        if !poner(Orden::CambiarVoz(lado as u8)) {
            PENDIENTES.fetch_and(!bit, Ordering::Relaxed);
            if hay {
                sys::sceIoClose(fd);
            }
            return false;
        }
        hay
    }
}

/// La tabla de un banco abierto, leyendo solo su cabecera y su sección HD.
unsafe fn tabla_de(fd: sys::SceUid) -> Option<banco::Banco> {
    unsafe {
        let largo = sys::sceIoLseek(fd, 0, IoWhence::End);
        let mut c = [0u8; 16];
        if largo <= 0 || !leer_en(fd, 0, &mut c) {
            return None;
        }
        let (cuerpo, hd, seq) = banco::secciones(&c, largo as usize)?;
        let mut b = [0u8; 4096];
        let b = b.get_mut(..seq - hd)?;
        if !leer_en(fd, hd, b) {
            return None;
        }
        banco::leer_hd(cuerpo, hd - cuerpo, b).filter(|k| k.n <= cabezas::MUESTRAS)
    }
}

/// Llena `b` desde el byte `o` del archivo.
fn leer_en(fd: sys::SceUid, o: usize, b: &mut [u8]) -> bool {
    unsafe {
        sys::sceIoLseek(fd, o as i64, IoWhence::Set) == o as i64
            && sys::sceIoRead(fd, b.as_mut_ptr() as *mut c_void, b.len() as u32) == b.len() as i32
    }
}

/// Cierra el archivo del banco de voz del lado (sus voces se paran antes).
fn cerrar_banco_voz(lado: usize) {
    let bit = 1 << lado;
    let espera = || while PENDIENTES.load(Ordering::Acquire) & bit != 0 && EN_MARCHA.load(Ordering::Acquire) {
        unsafe { sys::sceKernelDelayThread(2000) };
    };
    espera();
    unsafe { (*(&raw mut NUEVOS))[lado] = (sys::SceUid(-1), None) };
    PENDIENTES.fetch_or(bit, Ordering::Release);
    if poner(Orden::CambiarVoz(lado as u8)) {
        espera();
    } else {
        PENDIENTES.fetch_and(!bit, Ordering::Relaxed);
    }
}

/// Cierra los archivos que el sonido del combate tiene abiertos (efectos largos, frases y bancos de voz; la música sigue). La PSP real
/// no deja tener más de 10 en todo el programa, y la carga de un mapa abre siete a la vez (datos/lector_esc.rs).
#[inline(never)]
pub fn soltar_archivos() {
    // el segundo flujo de efectos largos comparte el archivo del primero: se para antes
    for k in [FLUJO_EFECTOS + 1, FLUJO_EFECTOS, FLUJO_VOCES, FLUJO_VOCES + 1] {
        cerrar_paquete(k);
    }
    for lado in 0..2 {
        cerrar_banco_voz(lado);
    }
}

/// Los del combate y las voces de la historia: la pelea ha acabado y hay que escribir el resultado. Con las voces, la historia llega justo a
/// los 10 archivos de la consola, y entonces no se puede abrir ninguno más. Antes de `cerrar`: los suelta el hilo de audio.
#[allow(dead_code)] // the game opened from the menu (MenuPSP/Logic/combate/traspaso.rs)
pub fn soltar_todo() {
    soltar_archivos();
    cerrar_paquete(FLUJO_HISTORIA);
}

/// Hilo de audio: recoge el banco de voz nuevo del lado, con las voces del de antes ya paradas.
fn cambiar_voz(lado: usize) {
    unsafe {
        let r = RANURA_VOZ + lado;
        (*(&raw mut VOZ)).iter_mut().filter(|v| v.ranura as usize == r).for_each(|v| v.activa = false);
        let bv = &mut (*(&raw mut BANCOS_VOZ))[lado];
        if bv.fd.0 >= 0 {
            sys::sceIoClose(bv.fd);
        }
        bv.hechas = 0;
        let n = &mut (*(&raw mut NUEVOS))[lado];
        bv.fd = core::mem::replace(&mut n.0, sys::SceUid(-1));
        (*(&raw mut BANCOS))[r].banco = n.1.take();
    }
    PENDIENTES.fetch_and(!(1 << lado), Ordering::Release);
}

impl BancoVoz {
    /// La cabeza de la muestra `id`, leída si aún no lo está.
    fn cabeza(&mut self, b: &banco::Banco, id: usize) -> Option<&[u8; cabezas::CABEZA]> {
        if self.hechas >> id & 1 == 0 {
            let m = b.muestras[id];
            let n = (m.fin - m.ini).min(cabezas::CABEZA as u32) as usize;
            if !leer_en(self.fd, b.cuerpo + m.ini as usize, &mut self.cabezas[id][..n]) {
                return None;
            }
            self.hechas |= 1 << id;
        }
        Some(&self.cabezas[id])
    }
}

/// Voces a la vez de los bancos de voz: dos luchadores con cuatro cada uno.
const SITIOS: usize = 8;
static mut SITIO: [cabezas::Sitio; SITIOS] = [cabezas::Sitio::LIBRE; SITIOS];

/// Lecturas del Memory Stick entre dos bloques, como mucho: primero lo que está sonando; si no falta nada, cabezas.
const LECTURAS: usize = 2;

/// Hilo de audio, tras mezclar un bloque: lee por adelantado lo que van a necesitar las voces.
fn adelantar_voces() {
    unsafe {
        let mut quedan = LECTURAS;
        for v in (*(&raw const VOZ)).iter().filter(|v| v.activa && v.sitio < SITIOS as u8) {
            let l = v.ranura as usize - RANURA_VOZ;
            let Some(b) = &(*(&raw const BANCOS))[v.ranura as usize].banco else { continue };
            let (fd, base) = ((*(&raw const BANCOS_VOZ))[l].fd, b.cuerpo + v.ini);
            let s = &mut (*(&raw mut SITIO))[v.sitio as usize];
            if quedan > 0 && s.adelantar(v.sig - v.ini, v.fin - v.ini, &mut |o, b| leer_en(fd, base + o, b)) {
                quedan -= 1;
            }
        }
        for l in 0..2 {
            let Some(b) = &(*(&raw const BANCOS))[RANURA_VOZ + l].banco else { continue };
            let bv = &mut (*(&raw mut BANCOS_VOZ))[l];
            while quedan > 0 {
                let id = (!bv.hechas).trailing_zeros() as usize;
                if id >= b.n || bv.cabeza(b, id).is_none() {
                    break;
                }
                quedan -= 1;
            }
        }
    }
}

/// Snd_UnloadBank: para sus voces, espera a que el hilo de audio lo haya hecho y libera la memoria.
pub fn descargar_banco(mascara: u32) {
    let Some(r) = ranura_de(mascara) else { return };
    unsafe {
        let ran = &mut (*(&raw mut BANCOS))[r];
        if ran.banco.is_none() {
            return;
        }
        poner(Orden::PararBancos(1 << r));
        esperar_bloques(2);
        ran.banco = None;
        core::sync::atomic::fence(Ordering::Release);
        esperar_bloques(1);
        sys::sceKernelFreePartitionMemory(ran.bloque);
        ran.datos = core::ptr::null();
        ran.largo = 0;
    }
}

/// Espera a que el hilo de audio mezcle `n` bloques más (si no está en marcha, nada).
fn esperar_bloques(n: u32) {
    if !EN_MARCHA.load(Ordering::Acquire) {
        return;
    }
    let ini = BLOQUES.load(Ordering::Acquire);
    while BLOQUES.load(Ordering::Acquire).wrapping_sub(ini) < n {
        crate::dormir::atender(); // con la consola durmiéndose el hilo no mezcla
        unsafe {
            sys::sceKernelDelayThread(2000);
        }
    }
}

pub fn banco_cargado(mascara: u32) -> bool {
    ranura_de(mascara).is_some_and(|r| unsafe { (*(&raw const BANCOS))[r].banco.is_some() })
}

/// Snd_IsLoopSe.
pub fn es_bucle(mascara: u32, id: usize) -> bool {
    let Some(r) = ranura_de(mascara) else { return false };
    unsafe {
        match &(*(&raw const BANCOS))[r].banco {
            Some(b) if id < b.n => b.muestras[id].bucle,
            _ => false,
        }
    }
}

// ---------------------------------------------------------------- API de efectos (snd.c)

/// gSndBankVolume.
const VOL_BANCO: [i32; RANURAS] = [0xD8, 0xE0, 0x80, 0x80, 0x80, 0x80, 0x80, 0];
/// save->seVolume (0..9, 9 por defecto: SAVE_VOLUME_DEFAULT).
static VOL_EFECTOS: AtomicI32 = AtomicI32::new(9);

pub fn volumen_efectos(v: i32) {
    VOL_EFECTOS.store(v.clamp(0, 9), Ordering::Relaxed);
}

/// Snd_PlaySe(mask, id) = Snd_PlaySeEx(mask, id, 0x40, 0, 0).
pub fn tocar(mascara: u32, id: i32) -> i32 {
    tocar_ex(mascara, id, 0x40, 0, 0)
}

/// Snd_PlaySeEx(mask, id, volume 0..0x7F, pan −0x40..0x3F, pitch en 1/64 de octava): las mismas escalas y los
/// mismos rechazos (banco sin cargar, cola llena, argumentos fuera de rango) y la misma asa (gSndSerial + 1, 16 bits).
/// Sin la muda por lado de las máscaras 0x10 / 0x20 (BtlScript_IsSlotBusy: el port no tiene guion de batalla).
pub fn tocar_ex(mascara: u32, id: i32, volumen: i32, pan: i32, tono: i32) -> i32 {
    let Some(r) = ranura_de(mascara) else { return -1 };
    if !banco_cargado(mascara) || !(0..256).contains(&id) {
        return -1;
    }
    if !(0..0x80).contains(&volumen) || !(-0x40..0x40).contains(&pan) {
        return -1;
    }
    let vol = (volumen * VOL_BANCO[r] * VOL_EFECTOS.load(Ordering::Relaxed) / 0x480).clamp(0, 0x7F);
    let pan = (pan + 0x40).clamp(0, 0x7F);
    let cents = ((tono as f32 * 18.75) as i32).clamp(-1200, 1200);
    let asa = (SERIE.fetch_add(1, Ordering::Relaxed) + 1) as u16;
    if poner(Orden::Tocar { ranura: r as u8, id: id as u8, vol: vol as u8, pan: pan as u8, cents: cents as i16, asa }) {
        asa as i32
    } else {
        -1
    }
}

/// Snd_StopHandle.
pub fn parar_asa(asa: i32) {
    if asa >= 0 {
        poner(Orden::PararAsa(asa as u16));
    }
}

/// Snd_StopSe.
pub fn parar(mascara: u32, id: i32) {
    if let Some(r) = ranura_de(mascara) {
        poner(Orden::PararMuestra { ranura: r as u8, id: id as u8 });
    }
}

/// Snd_StopBank.
pub fn parar_bancos(mascara: u32) {
    poner(Orden::PararBancos(mascara as u8));
}

// ---------------------------------------------------------------- API de música (adx.c)

/// gAdxChannelGainTbl del reproductor 0 (BGM) y su volumen por defecto.
const GANANCIA_BGM: i32 = 0x3C;
const VOL_BGM: i32 = 0x40;
/// save->volume[música] (0..9, 9 por defecto).
static VOL_MUSICA: AtomicI32 = AtomicI32::new(9);

/// Adx_CalcOutVol: v = vol · ganancia · opción / 0x480 (0..0x80); 0 = mudo, si no
/// sin((0x80 − v) / 128)² · 0.28 · −960 (décimas de dB). Devuelve la ganancia lineal en 1/65536.
fn ganancia(vol: i32, del_reproductor: i32, opcion: i32) -> u32 {
    let v = (vol * del_reproductor * opcion / 0x480).clamp(0, 0x80);
    if v == 0 {
        return 0;
    }
    let s = unsafe { psp::math::sinf((0x80 - v) as f32 * 0.0078125) };
    let db10 = s * s * 0.28 * -960.0;
    // 10^(dB / 20) con dB = db10 / 10
    let g = psp::math::powf(10.0, db10 / 200.0);
    (g * 65536.0) as u32
}

pub fn volumen_musica(v: i32) {
    let v = v.clamp(0, 9);
    VOL_MUSICA.store(v, Ordering::Relaxed);
    GANANCIA_MUSICA.store(ganancia(VOL_BGM, GANANCIA_BGM, v), Ordering::Relaxed);
}

/// The music at a part of its volume (0..1), without touching the setting.
pub fn desvanecer(f: f32) {
    let g = ganancia(VOL_BGM, GANANCIA_BGM, VOL_MUSICA.load(Ordering::Relaxed));
    GANANCIA_MUSICA.store((g as f32 * f.clamp(0.0, 1.0)) as _, Ordering::Relaxed);
}

// ---- la consola se ha dormido (datos/dormir.rs)

/// El hilo de audio está quieto.
static PARADO: AtomicBool = AtomicBool::new(false);
const RUTA: usize = 32;
/// Quién guarda un archivo abierto: los flujos, los paquetes, los bancos de voz (y los nuevos) y los pedidos.
const DUENOS: usize = FLUJOS_N * 2 + 6;
/// De qué ruta es cada archivo que se queda abierto.
static mut RUTAS: [(i32, [u8; RUTA]); DUENOS + 2] = [(-1, [0; RUTA]); DUENOS + 2];

unsafe fn duenos() -> [*mut i32; DUENOS] {
    unsafe {
        let mut d = [core::ptr::null_mut(); DUENOS];
        for k in 0..FLUJOS_N {
            d[k] = &raw mut (*(&raw mut FLUJOS))[k].fd.0;
            d[FLUJOS_N + k] = FDS[k].as_ptr();
        }
        for l in 0..2 {
            d[FLUJOS_N * 2 + l] = &raw mut (*(&raw mut BANCOS_VOZ))[l].fd.0;
            d[FLUJOS_N * 2 + 2 + l] = &raw mut (*(&raw mut NUEVOS))[l].0.0;
        }
        d[FLUJOS_N * 2 + 4] = FD_MUSICA.as_ptr();
        d[FLUJOS_N * 2 + 5] = FD_AMBIENTE.as_ptr();
        d
    }
}

/// sceIoOpen de un archivo que se va a quedar abierto (hilo principal). `ruta` acaba en 0.
fn abrir_y_anotar(ruta: &[u8]) -> sys::SceUid {
    unsafe {
        let fd = crate::mods::abrir(ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 >= 0 {
            let rutas = &mut *(&raw mut RUTAS);
            let d = duenos();
            let libre = rutas.iter().position(|r| r.0 == fd.0).or_else(|| rutas.iter().position(|r| !d.iter().any(|&p| *p == r.0 && r.0 >= 0)));
            if let Some(i) = libre {
                rutas[i] = (fd.0, [0; RUTA]);
                let n = ruta.iter().position(|&c| c == 0).unwrap_or(0).min(RUTA - 1);
                rutas[i].1[..n].copy_from_slice(&ruta[..n]);
            }
        }
        fd
    }
}

/// Al despertar, los archivos de antes ya no valen: los abre otra vez y los deja donde estaban. Hilo principal, con `dormir::quieto`.
/// Cuántos había y cuántos se han abierto.
#[inline(never)]
pub fn reabrir() -> (usize, usize) {
    unsafe {
        for _ in 0..100 {
            if PARADO.load(Ordering::Acquire) || !EN_MARCHA.load(Ordering::Acquire) {
                break;
            }
            sys::sceKernelDelayThread(10_000);
        }
        let (d, rutas) = (duenos(), &mut *(&raw mut RUTAS));
        let de = d.map(|p| rutas.iter().position(|r| *p >= 0 && r.0 == *p));
        let usado = |i: usize| de.contains(&Some(i));
        for (_, r) in rutas.iter().enumerate().filter(|x| usado(x.0)) {
            sys::sceIoClose(sys::SceUid(r.0));
        }
        let mut intentos = 50;
        for i in 0..rutas.len() {
            if !usado(i) {
                rutas[i].0 = -1;
                continue;
            }
            rutas[i].0 = loop {
                let fd = crate::mods::abrir(rutas[i].1.as_ptr(), IoOpenFlags::RD_ONLY, 0).0;
                if fd >= 0 || intentos == 0 {
                    break fd.max(-1);
                }
                intentos -= 1;
                sys::sceKernelDelayThread(100_000);
            };
        }
        for (p, i) in d.iter().zip(de) {
            if let Some(i) = i {
                **p = rutas[i].0;
            }
        }
        for f in (*(&raw mut FLUJOS)).iter_mut().filter(|f| f.cab.is_some()) {
            if f.fd.0 < 0 {
                f.cab = None;
            } else {
                sys::sceIoLseek(f.fd, f.leido as i64, IoWhence::Set);
            }
        }
        ((0..rutas.len()).filter(|&i| usado(i)).count(), (0..rutas.len()).filter(|&i| usado(i) && rutas[i].0 >= 0).count())
    }
}

/// Bgm_Play con un archivo: `ruta` terminada en 0. Para la que sonara; false si no se puede abrir.
pub fn musica(ruta: &[u8]) -> bool {
    if !EN_MARCHA.load(Ordering::Acquire) {
        return false;
    }
    poner(Orden::Musica(false));
    esperar_bloques(2);
    let fd = abrir_y_anotar(ruta);
    if fd.0 < 0 {
        return false;
    }
    FD_MUSICA.store(fd.0, Ordering::Release);
    if !poner(Orden::Musica(true)) {
        unsafe {
            sys::sceIoClose(fd);
        }
        return false;
    }
    true
}

/// Ruta de la pista `n`: assets/bgm_NNN.adx (la música NNN del juego, archivo 0x10B16 + NNN; la escribe
/// Scripts/extraccion/export_psp_sonido.py).
fn ruta_pista(n: usize, r: &mut [u8; 24]) -> usize {
    let base = b"assets/bgm_000.adx";
    r[..base.len()].copy_from_slice(base);
    r[11] = b'0' + (n / 100 % 10) as u8;
    r[12] = b'0' + (n / 10 % 10) as u8;
    r[13] = b'0' + (n % 10) as u8;
    r[base.len()] = 0;
    base.len()
}

/// Bgm_Play(0x10B16 + n).
pub fn musica_pista(n: usize) -> bool {
    let mut r = [0u8; 24];
    ruta_pista(n, &mut r);
    musica(&r)
}

/// MapBgm_Play con la pista `n`, callada hasta `volumen_ambiente`.
pub fn ambiente(n: usize) -> bool {
    parar_ambiente();
    if !EN_MARCHA.load(Ordering::Acquire) {
        return false;
    }
    let mut r = [0u8; 24];
    ruta_pista(n, &mut r);
    let fd = abrir_y_anotar(&r);
    if fd.0 < 0 {
        return false;
    }
    FD_AMBIENTE.store(fd.0, Ordering::Release);
    poner(Orden::Ambiente(true))
}

/// StgAmb_SetBgmVolume (0..0x80) y MapBgm_SetVolume, con la opción de volumen de la música. El juego lo baja a la décima parte (0x2435C0): sin eso
/// el fondo del escenario sonaba más fuerte que la música.
pub fn volumen_ambiente(vol: i32) {
    let g = ganancia((vol as f32 * 0.1) as i32, GANANCIA_FLUJO[FLUJO_AMBIENTE], VOL_MUSICA.load(Ordering::Relaxed));
    GANANCIA_AMBIENTE.store(g, Ordering::Relaxed);
}

/// StgAmb_Term: volumen 0 y MapBgm_Stop.
pub fn parar_ambiente() {
    volumen_ambiente(0);
    poner(Orden::Ambiente(false));
    esperar_bloques(2);
    let viejo = FD_AMBIENTE.swap(-1, Ordering::AcqRel);
    if viejo >= 0 {
        unsafe { sys::sceIoClose(sys::SceUid(viejo)) }; // el que el hilo no llegó a abrir
    }
}

/// Cuántas pistas seguidas hay desde bgm_000 (al arrancar). Por mitades: abrirlas todas costaba segundos en la PSP real.
pub fn contar_pistas() -> usize {
    // van seguidas desde la 0: doblando y partiendo por la mitad son una quincena de archivos, y no los 178 (dos segundos)
    let mut tope = 1;
    while tope < 1024 && hay_pista(tope) {
        tope *= 2;
    }
    if tope == 1 {
        return hay_pista(0) as usize;
    }
    let (mut hay, mut falta) = (tope / 2, tope);
    while falta - hay > 1 {
        let m = (hay + falta) / 2;
        if hay_pista(m) { hay = m } else { falta = m }
    }
    falta
}

fn hay_pista(n: usize) -> bool {
    let mut r = [0u8; 24];
    ruta_pista(n, &mut r);
    unsafe {
        let fd = crate::mods::abrir(r.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        fd.0 >= 0 && sys::sceIoClose(fd) >= 0
    }
}

pub fn pausa(p: bool) {
    PAUSA.store(p, Ordering::Relaxed);
}

/// Bgm_Stop.
pub fn parar_musica() {
    poner(Orden::Musica(false));
}

pub fn musica_sonando() -> bool {
    SONANDO.load(Ordering::Relaxed)
}

// ---------------------------------------------------------------- API de efectos largos y voces (adx.c)

const FLUJOS_N: usize = 7;
/// Flujo del reproductor de efectos largos y del de voces de cada lado.
const FLUJO_EFECTOS: usize = 1;
const FLUJO_VOCES: usize = 3;
/// El reproductor "MAP": el fondo del escenario.
const FLUJO_AMBIENTE: usize = 5;
/// Las frases del guion de una pelea de la historia (combate/guia.rs).
const FLUJO_HISTORIA: usize = 6;
/// gAdxChannelGainTbl de los reproductores 2..5.
const GANANCIA_FLUJO: [i32; FLUJOS_N] = [GANANCIA_BGM, 0x60, 0x80, 0x46, 0x46, 0x58, 0x46];
/// Entradas de un paquete, como mucho.
const TROZOS: usize = 200;

/// Un paquete abierto: su archivo y dónde empieza cada trozo.
struct Paquete {
    n: usize,
    ofs: [u32; TROZOS + 1],
}

const SIN_PAQUETE: Paquete = Paquete { n: 0, ofs: [0; TROZOS + 1] };
/// Uno por flujo (el 0, la música, no usa).
static mut PAQUETES: [Paquete; FLUJOS_N] = [SIN_PAQUETE; FLUJOS_N];
static FDS: [AtomicI32; FLUJOS_N] = [const { AtomicI32::new(-1) }; FLUJOS_N];
/// Flujos sonando (los pone el hilo) y con una orden de empezar pendiente (los pone el principal).
static FLUJO_SUENA: AtomicU32 = AtomicU32::new(0);
static FLUJO_PIDE: AtomicU32 = AtomicU32::new(0);

/// Para el flujo `k` y cierra su paquete.
fn cerrar_paquete(k: usize) {
    parar_flujo(k);
    unsafe { (*(&raw mut PAQUETES))[k].n = 0 };
    let viejo = FDS[k].load(Ordering::Acquire);
    if viejo >= 0 {
        esperar_bloques(2);
        FDS[k].store(-1, Ordering::Release);
        if k != FLUJO_EFECTOS + 1 {
            unsafe { sys::sceIoClose(sys::SceUid(viejo)) };
        }
    }
}

/// Abre el paquete `ruta` (terminada en 0) para el flujo `k`, cerrando el que tuviera. false si no está.
fn abrir_paquete(k: usize, ruta: &[u8]) -> bool {
    cerrar_paquete(k);
    unsafe {
        let p = &mut (*(&raw mut PAQUETES))[k];
        let fd = abrir_y_anotar(ruta);
        if fd.0 < 0 {
            return false;
        }
        let mut c = [0u32; 2];
        let bien = sys::sceIoRead(fd, c.as_mut_ptr() as *mut c_void, 8) == 8
            && c[0] == u32::from_le_bytes(*b"SNDP") && c[1] as usize <= TROZOS;
        let largo = (c[1] as usize + 1) * 4;
        if !bien || sys::sceIoRead(fd, p.ofs.as_mut_ptr() as *mut c_void, largo as u32) != largo as i32 {
            sys::sceIoClose(fd);
            return false;
        }
        p.n = c[1] as usize;
        FDS[k].store(fd.0, Ordering::Release);
    }
    true
}

/// Los efectos largos del combate (archivos 0x8D30..0x8D4D), para los dos reproductores. Es el mismo paquete: el segundo usa el archivo
/// del primero (cada uno se coloca antes de leer, `Flujo::leer`), y así cuenta una vez para el tope de la consola.
pub fn abrir_efectos_largos() -> bool {
    cerrar_paquete(FLUJO_EFECTOS + 1);
    if !abrir_paquete(FLUJO_EFECTOS, b"assets/se_largos.bin\0") {
        return false;
    }
    unsafe {
        let p = &mut *(&raw mut PAQUETES);
        (p[FLUJO_EFECTOS + 1].n, p[FLUJO_EFECTOS + 1].ofs) = (p[FLUJO_EFECTOS].n, p[FLUJO_EFECTOS].ofs);
    }
    FDS[FLUJO_EFECTOS + 1].store(FDS[FLUJO_EFECTOS].load(Ordering::Acquire), Ordering::Release);
    true
}

/// Las frases del personaje `chara` para el lado `lado`.
pub fn abrir_voces(lado: usize, chara: u32) -> bool {
    let mut r = [0u8; 32];
    if JAPONES.load(Ordering::Relaxed) {
        ruta_numero(b"assets/vocesj_c", chara, &mut r);
        if abrir_paquete(FLUJO_VOCES + lado, &r) {
            return true;
        }
    }
    r = [0; 32];
    ruta_numero(b"assets/voces_c", chara, &mut r);
    abrir_paquete(FLUJO_VOCES + lado, &r)
}

/// El banco de voz del personaje (máscaras 0x10 / 0x20): archivo 0xC7B + chara, o 0xBDA + chara en japonés. Sin los
/// archivos japoneses, los ingleses.
pub fn abrir_banco_voz(lado: usize, chara: u32) -> bool {
    let mut r = [0u8; 32];
    if JAPONES.load(Ordering::Relaxed) {
        ruta_numero(b"assets/snd_vozj_c", chara, &mut r);
        if cargar_banco_voz(lado, &r) {
            return true;
        }
    }
    r = [0; 32];
    ruta_numero(b"assets/snd_voz_c", chara, &mut r);
    cargar_banco_voz(lado, &r)
}

/// `base` + número + ".bin".
fn ruta_numero(base: &[u8], n: u32, r: &mut [u8; 32]) {
    r[..base.len()].copy_from_slice(base);
    let mut k = base.len();
    let mut div = if n >= 100 { 100 } else if n >= 10 { 10 } else { 1 };
    while div > 0 {
        r[k] = b'0' + (n / div % 10) as u8;
        k += 1;
        div /= 10;
    }
    r[k..k + 4].copy_from_slice(b".bin");
}

/// Adx_Play en un flujo con paquete: volumen 0..0x80 y panorama −0x40..0x40 (Adx_CalcOutPan: (pan − 1) / 4, −15..15).
fn tocar_trozo(k: usize, n: usize, vol: i32, pan: i32) -> bool {
    let p = unsafe { &(*(&raw const PAQUETES))[k] };
    if n >= p.n || p.ofs[n + 1] <= p.ofs[n] + 0x20 {
        return false;
    }
    let g = ganancia(vol, GANANCIA_FLUJO[k], VOL_EFECTOS.load(Ordering::Relaxed));
    let pan = ((pan - 1) / 4).clamp(-15, 15);
    let lado = |x: i32| (g as u64 * (15 - x.max(0)) as u64 / 15) as u32;
    FLUJO_PIDE.fetch_or(1 << k, Ordering::Relaxed);
    poner(Orden::Trozo { k: k as u8, ini: p.ofs[n], fin: p.ofs[n + 1], gi: lado(pan), gd: lado(-pan) })
}

/// StreamSe_Play: el efecto largo `archivo` (0x8D30..) en el reproductor del lado.
pub fn tocar_efecto_largo(lado: usize, archivo: i32, vol: i32, pan: i32) -> bool {
    archivo >= 0x8D30 && tocar_trozo(FLUJO_EFECTOS + lado, (archivo - 0x8D30) as usize, vol, pan)
}

/// Battle_GetAnnouncer: 0..7.
static LOCUTOR: AtomicU32 = AtomicU32::new(0);
/// Snd_SetStereo(0).
static MONO: AtomicBool = AtomicBool::new(false);

/// SaveData.flags & 1 == 0: el primer juego de voces, el japonés.
static JAPONES: AtomicBool = AtomicBool::new(false);

/// Devuelve si ha cambiado el idioma de las voces: hay que volver a abrirlas.
pub fn opciones(locutor: u8, mono: bool, japones: bool) -> bool {
    LOCUTOR.store((locutor as u32).min(7), Ordering::Relaxed);
    MONO.store(mono, Ordering::Relaxed);
    JAPONES.swap(japones, Ordering::Relaxed) != japones
}

/// La voz del locutor (HudNotice_Show: StreamSe_PlayDefault(0, base + locutor * 7 + aviso), con la base 0x10B34 en
/// japonés y 0x10B6C en inglés). En el paquete van en ese orden detrás de los 30 efectos largos.
pub fn locutor(aviso: usize) {
    let ingles = if JAPONES.load(Ordering::Relaxed) { 0 } else { 56 };
    tocar_trozo(FLUJO_EFECTOS, 30 + ingles + LOCUTOR.load(Ordering::Relaxed) as usize * 7 + aviso, 0x40, 0);
}

/// Las voces puestas son las japonesas (`opciones`).
pub fn en_japones() -> bool {
    JAPONES.load(Ordering::Relaxed)
}

/// Voice_PlayCharaEx: la frase `n` del personaje del lado.
pub fn tocar_voz(lado: usize, n: i32, vol: i32, pan: i32) -> bool {
    n >= 0 && tocar_trozo(FLUJO_VOCES + lado, n as usize, vol, pan)
}

fn parar_flujo(k: usize) {
    poner(Orden::Trozo { k: k as u8, ini: 0, fin: 0, gi: 0, gd: 0 });
}

/// Voice_Stop.
pub fn callar_voz(lado: usize) {
    parar_flujo(FLUJO_VOCES + lado);
}

pub fn parar_efectos_largos() {
    parar_flujo(FLUJO_EFECTOS);
    parar_flujo(FLUJO_EFECTOS + 1);
}

/// Las voces del guion de la historia; False si no están.
pub fn abrir_historia(ruta: &[u8]) -> bool {
    abrir_paquete(FLUJO_HISTORIA, ruta)
}

/// Voice_PlayStory: la línea `n`.
pub fn tocar_historia(n: usize) -> bool {
    tocar_trozo(FLUJO_HISTORIA, n, 0x80, 0)
}

pub fn callar_historia() {
    parar_flujo(FLUJO_HISTORIA);
}

pub fn historia_sonando() -> bool {
    (FLUJO_SUENA.load(Ordering::Acquire) | FLUJO_PIDE.load(Ordering::Relaxed)) & 1 << FLUJO_HISTORIA != 0
}

/// La voz del lado, o la del guion de la historia, ya sale por el altavoz: no solo pedida, sino con sus primeros datos leídos.
pub fn voz_en_marcha(lado: usize) -> bool {
    let (s, p) = (FLUJO_SUENA.load(Ordering::Acquire), FLUJO_PIDE.load(Ordering::Relaxed));
    [FLUJO_VOCES + lado, FLUJO_HISTORIA].iter().any(|k| s & !p & 1 << k != 0)
}

/// !Voice_IsStopped.
pub fn voz_sonando(lado: usize) -> bool {
    let b = 1 << (FLUJO_VOCES + lado);
    (FLUJO_SUENA.load(Ordering::Acquire) | FLUJO_PIDE.load(Ordering::Relaxed)) & b != 0
}

// ---------------------------------------------------------------- voces de efectos (hilo de audio)

#[derive(Clone, Copy)]
struct Voz {
    activa: bool,
    ranura: u8,
    id: u8,
    asa: u16,
    /// Byte del cuerpo del siguiente marco a decodificar, fin de la muestra y dirección de repetición (la del inicio
    /// o la del último marco con el flag de inicio de bucle, como la SPU2).
    sig: usize,
    /// Principio de la muestra.
    ini: usize,
    fin: usize,
    repetir: usize,
    /// Su sitio en `SITIO` si es de un banco de voz; 0xFF si su banco está entero en memoria.
    sitio: u8,
    /// El marco decodificado tenía el flag de fin: al acabar sus 28 muestras, repetir o callar.
    ultimo: bool,
    repite: bool,
    hist: vag::Historia,
    marco: [i16; vag::MUESTRAS_MARCO],
    idx: usize,
    /// Interpolación lineal: muestra anterior y actual, fracción y paso en 16.16.
    s0: i32,
    s1: i32,
    frac: u32,
    paso: u32,
    gi: i32,
    gd: i32,
}

const VOZ_LIBRE: Voz = Voz {
    activa: false, ranura: 0, id: 0, asa: 0, sig: 0, ini: 0, fin: 0, repetir: 0, sitio: 0xFF, ultimo: false, repite: false,
    hist: vag::Historia { s1: 0, s2: 0 }, marco: [0; vag::MUESTRAS_MARCO], idx: vag::MUESTRAS_MARCO, s0: 0, s1: 0,
    frac: 0, paso: 0, gi: 0, gd: 0,
};

static mut VOZ: [Voz; VOCES] = [VOZ_LIBRE; VOCES];

/// 2^(c / 1200) en 16.16 para c en −1200..1200.
fn tono_16(c: i32) -> u64 {
    let f = psp::math::powf(2.0, c as f32 / 1200.0);
    (f * 65536.0) as u64
}

/// De dónde salen los marcos de una voz.
#[derive(Clone, Copy)]
enum Cuerpo {
    /// El cuerpo del banco, entero en memoria.
    Memoria(&'static [u8]),
    /// Un banco de voz: el lado.
    Voz(usize),
}

impl Voz {
    /// Los bytes del marco de `sig`; None al acabar la muestra (o si no se puede leer).
    fn bytes(&self, cuerpo: Cuerpo) -> Option<[u8; vag::BYTES_MARCO]> {
        if self.sig + vag::BYTES_MARCO > self.fin {
            return None;
        }
        match cuerpo {
            Cuerpo::Memoria(c) => c.get(self.sig..self.sig + vag::BYTES_MARCO)?.try_into().ok(),
            Cuerpo::Voz(l) => unsafe {
                let b = (*(&raw const BANCOS))[RANURA_VOZ + l].banco.as_ref()?;
                let bv = &mut (*(&raw mut BANCOS_VOZ))[l];
                let rel = self.sig - self.ini;
                if rel < cabezas::CABEZA {
                    return bv.cabeza(b, self.id as usize)?.get(rel..rel + vag::BYTES_MARCO)?.try_into().ok();
                }
                let (fd, base) = (bv.fd, b.cuerpo + self.ini);
                (*(&raw mut SITIO)).get_mut(self.sitio as usize)?
                    .marco(rel, self.fin - self.ini, &mut |o, b| leer_en(fd, base + o, b))
            },
        }
    }

    /// Siguiente muestra de 16 bits; None al acabar.
    fn muestra(&mut self, cuerpo: Cuerpo) -> Option<i32> {
        if self.idx >= vag::MUESTRAS_MARCO {
            if self.ultimo {
                if !self.repite {
                    return None;
                }
                self.sig = self.repetir;
            }
            let b = self.bytes(cuerpo)?;
            let fl = vag::marco(&mut self.hist, &b, &mut self.marco);
            if fl & vag::INICIO_BUCLE != 0 {
                self.repetir = self.sig;
            }
            self.ultimo = fl & vag::FIN != 0;
            self.repite = fl & vag::REPETIR != 0;
            self.sig += vag::BYTES_MARCO;
            self.idx = 0;
        }
        let m = self.marco[self.idx] as i32;
        self.idx += 1;
        Some(m)
    }
}

fn empezar_voz(ranura: u8, id: u8, vol: u8, pan: u8, cents: i16, asa: u16) {
    unsafe {
        let Some(b) = &(*(&raw const BANCOS))[ranura as usize].banco else { return };
        if id as usize >= b.n {
            return;
        }
        let m = b.muestras[id as usize];
        if m.frecuencia == 0 || m.ini as usize >= b.tam_cuerpo {
            return;
        }
        let voces = &mut *(&raw mut VOZ);
        // una libre; si no hay, la más antigua (el asa más baja respecto a la nueva)
        let mut k = voces.iter().position(|v| !v.activa).unwrap_or(VOCES);
        if k == VOCES {
            k = 0;
            for (i, v) in voces.iter().enumerate() {
                if asa.wrapping_sub(v.asa) > asa.wrapping_sub(voces[k].asa) {
                    k = i;
                }
            }
        }
        // un banco de voz necesita además un sitio donde leer; si no hay, la más antigua de las suyas
        let mut sitio = 0xFF;
        if ranura as usize & !1 == RANURA_VOZ {
            let ocupa = |voces: &[Voz; VOCES], s: usize| {
                (0..VOCES).find(|&i| i != k && voces[i].activa && voces[i].sitio as usize == s)
            };
            let s = (0..SITIOS).find(|&s| ocupa(voces, s).is_none()).unwrap_or_else(|| {
                let edad = |s: &usize| ocupa(voces, *s).map_or(0, |i| asa.wrapping_sub(voces[i].asa));
                (0..SITIOS).max_by_key(edad).unwrap_or(0)
            });
            if let Some(i) = ocupa(voces, s) {
                voces[i].activa = false;
            }
            (*(&raw mut SITIO))[s].vaciar();
            sitio = s as u8;
        }
        let paso = (m.frecuencia as u64 * tono_16(cents as i32) / HZ as u64).min(8 << 16) as u32;
        // 0x3FFF de la SPU2 = 1.0; aquí las ganancias van en 1.15
        let (gi, gd) = banco::volumen(ranura as usize, vol as i32, pan as i32);
        let (gi, gd) = (gi * 2, gd * 2);
        voces[k] = Voz {
            activa: true,
            ranura,
            id,
            asa,
            sig: m.ini as usize,
            ini: m.ini as usize,
            sitio,
            fin: m.fin as usize,
            repetir: m.ini as usize,
            paso: paso.max(1),
            gi,
            gd,
            ..VOZ_LIBRE
        };
    }
}

// ---------------------------------------------------------------- streaming (hilo de audio)

const LECTURA: usize = 16 * 1024;

struct Flujo {
    fd: sys::SceUid,
    /// El archivo es del flujo (la música): se cierra al acabar. Los paquetes se quedan abiertos.
    suyo: bool,
    /// Trozo del archivo: [base, tope).
    base: usize,
    tope: usize,
    /// Siguiente byte del archivo por leer.
    leido: usize,
    /// Ganancia por lado en 1/65536 (la de la música, en `GANANCIA_MUSICA`).
    gi: u32,
    gd: u32,
    cab: Option<adx::Cabecera>,
    buf: [u8; LECTURA],
    lleno: usize,
    pos: usize,
    /// Muestras (por canal) ya dadas y bloque siguiente a decodificar.
    dadas: u32,
    sig_bloque: u32,
    agotado: bool,
    hist: [adx::Historia; 2],
    /// Historia al entrar en el bloque del inicio del bucle, guardada la primera vez que se decodifica (como
    /// vgmstream): al volver se decodifica igual.
    hist_bucle: Option<[adx::Historia; 2]>,
    bloque: [[i16; adx::MUESTRAS_BLOQUE]; 2],
    idx: usize,
    salto: usize,
    s0: [i32; 2],
    s1: [i32; 2],
    frac: u32,
    paso: u32,
}

const FLUJO_VACIO: Flujo = Flujo {
    fd: sys::SceUid(-1),
    suyo: false,
    base: 0,
    tope: 0,
    leido: 0,
    gi: 0,
    gd: 0,
    cab: None,
    buf: [0; LECTURA],
    lleno: 0,
    pos: 0,
    dadas: 0,
    sig_bloque: 0,
    agotado: false,
    hist: [adx::Historia { s1: 0, s2: 0 }; 2],
    hist_bucle: None,
    bloque: [[0; adx::MUESTRAS_BLOQUE]; 2],
    idx: adx::MUESTRAS_BLOQUE,
    salto: 0,
    s0: [0; 2],
    s1: [0; 2],
    frac: 0,
    paso: 0,
};

/// El 0 es la música.
static mut FLUJOS: [Flujo; FLUJOS_N] = [FLUJO_VACIO; FLUJOS_N];

impl Flujo {
    fn cerrar(&mut self) {
        if self.suyo && self.fd.0 >= 0 {
            unsafe {
                sys::sceIoClose(self.fd);
            }
        }
        self.fd = sys::SceUid(-1);
        self.cab = None;
    }

    /// Lee del archivo a `buf[desde..]`, sin pasar del final del trozo.
    fn leer(&mut self, desde: usize) -> usize {
        let quiere = (LECTURA - desde).min(self.tope.saturating_sub(self.leido));
        if quiere == 0 {
            return 0;
        }
        // el archivo de un paquete puede ser también de otro flujo: cada uno lee por donde iba
        if !self.suyo && unsafe { sys::sceIoLseek(self.fd, self.leido as i64, IoWhence::Set) } != self.leido as i64 {
            return 0;
        }
        let n = unsafe { sys::sceIoRead(self.fd, self.buf.as_mut_ptr().add(desde) as *mut c_void, quiere as u32) };
        let n = n.max(0) as usize;
        self.leido += n;
        n
    }

    /// Empieza el trozo [base, tope) del archivo ya abierto `fd` (lo abre el hilo principal: los hilos creados con
    /// sceKernelCreateThread no tienen directorio actual, SCE_KERNEL_ERROR_NOCWD, y las rutas de assets/ son relativas).
    fn abrir(&mut self, fd: sys::SceUid, suyo: bool, base: usize, tope: usize) {
        self.cerrar();
        if fd.0 < 0 {
            return;
        }
        (self.fd, self.suyo, self.base, self.tope) = (fd, suyo, base, tope);
        if !self.buscar(0) {
            self.cerrar();
            return;
        }
        self.cab = adx::cabecera(&self.buf[..self.lleno]);
        let Some(c) = self.cab else {
            self.cerrar();
            return;
        };
        if c.datos > self.lleno {
            self.cerrar();
            return;
        }
        self.pos = c.datos;
        self.dadas = 0;
        self.sig_bloque = 0;
        self.agotado = false;
        self.hist = [adx::Historia::default(); 2];
        self.hist_bucle = None;
        self.idx = adx::MUESTRAS_BLOQUE;
        self.salto = 0;
        self.s0 = [0; 2];
        self.s1 = [0; 2];
        self.frac = 0;
        self.paso = (((c.frecuencia as u64) << 16) / HZ as u64) as u32;
    }

    /// Lee desde el byte `abs` del trozo (vacía el búfer).
    fn buscar(&mut self, abs: usize) -> bool {
        let abs = self.base + abs;
        unsafe {
            if sys::sceIoLseek(self.fd, abs as i64, IoWhence::Set) != abs as i64 {
                return false;
            }
        }
        self.leido = abs;
        self.lleno = self.leer(0);
        self.pos = 0;
        true
    }

    /// Asegura `bytes` seguidos en el búfer desde `pos` (mueve lo que queda al principio y lee más).
    fn asegurar(&mut self, bytes: usize) -> bool {
        if self.pos + bytes <= self.lleno {
            return true;
        }
        let resto = self.lleno - self.pos;
        self.buf.copy_within(self.pos..self.lleno, 0);
        self.pos = 0;
        self.lleno = resto + self.leer(resto);
        self.pos + bytes <= self.lleno
    }

    /// Siguiente par de muestras (por canal) a la frecuencia del archivo; None al acabar. Con bucle, al llegar a su
    /// fin vuelve al bloque de su inicio (con la historia de entonces) y salta las muestras de antes del inicio.
    fn muestra(&mut self) -> Option<[i32; 2]> {
        let c = self.cab?;
        match c.bucle {
            Some((ini, fin)) if self.dadas >= fin => {
                let hb = self.hist_bucle?;
                let b = ini / adx::MUESTRAS_BLOQUE as u32;
                if !self.buscar(c.datos + b as usize * adx::BYTES_BLOQUE * c.canales) {
                    return None;
                }
                self.hist = hb;
                self.sig_bloque = b;
                self.idx = adx::MUESTRAS_BLOQUE;
                self.salto = (ini % adx::MUESTRAS_BLOQUE as u32) as usize;
                self.dadas = ini;
                self.agotado = false;
            }
            None if self.dadas >= c.muestras => return None,
            _ => {}
        }
        loop {
            if self.idx < adx::MUESTRAS_BLOQUE {
                let i = self.idx;
                self.idx += 1;
                if self.salto > 0 {
                    self.salto -= 1;
                    continue;
                }
                self.dadas += 1;
                let l = self.bloque[0][i] as i32;
                let r = if c.canales == 2 { self.bloque[1][i] as i32 } else { l };
                return Some([l, r]);
            }
            if self.agotado {
                return None;
            }
            let tam = adx::BYTES_BLOQUE * c.canales;
            if !self.asegurar(tam) {
                return None;
            }
            if let Some((ini, _)) = c.bucle {
                if self.hist_bucle.is_none() && self.sig_bloque == ini / adx::MUESTRAS_BLOQUE as u32 {
                    self.hist_bucle = Some(self.hist);
                }
            }
            for ch in 0..c.canales {
                let o = self.pos + ch * adx::BYTES_BLOQUE;
                if !adx::bloque(&c, &mut self.hist[ch], &self.buf[o..o + adx::BYTES_BLOQUE], &mut self.bloque[ch]) {
                    self.agotado = true;
                }
            }
            if self.agotado {
                return None;
            }
            self.pos += tam;
            self.sig_bloque += 1;
            self.idx = 0;
        }
    }
}

// ---------------------------------------------------------------- hilo de audio

/// Mixed blocks. The mixer fills them and `tocar_bloques` plays them. Normally there is one waiting, as when a single thread did both. While a new
/// form is read from the Memory Stick (datos/lector.rs) there are `RESERVA`: opening or reading a file there keeps the card busy for tens of
/// milliseconds, the music and the voices wait for it, and with one block (23 ms) the sound cut out in every transformation.
static mut SALIDA: [[i16; MUESTRAS * 2]; RESERVA as usize + 2] = [[0; MUESTRAS * 2]; RESERVA as usize + 2];
const RESERVA: u32 = 6;
/// Blocks mixed and blocks handed to the console.
static MEZCLADOS: AtomicU32 = AtomicU32::new(0);
static TOCADOS: AtomicU32 = AtomicU32::new(0);
static HILO_MEZCLA: AtomicI32 = AtomicI32::new(-1);
static HILO_SALIDA: AtomicI32 = AtomicI32::new(-1);
static CERRAR: AtomicBool = AtomicBool::new(false);

/// Times the console ran out of sound (a block took longer than it lasts), for registro.txt.
pub static HUECOS: AtomicU32 = AtomicU32::new(0);

fn en_espera() -> u32 {
    MEZCLADOS.load(Ordering::Acquire).wrapping_sub(TOCADOS.load(Ordering::Acquire))
}

/// Can the card be kept busy for a while? The one who reads a form asks before each file and each piece (never more than half a second in a row).
pub fn ceder_tarjeta() {
    for _ in 0..250 {
        if !EN_MARCHA.load(Ordering::Acquire) || crate::dormir::quieto() || en_espera() + 1 >= RESERVA {
            return;
        }
        unsafe { sys::sceKernelDelayThread(2000) };
    }
}

fn despertar(hilo: &AtomicI32) {
    let id = hilo.load(Ordering::Acquire);
    if id >= 0 {
        unsafe { sys::sceKernelWakeupThread(sys::SceUid(id)) };
    }
}

/// The thread that plays the mixed blocks; it's the owner of the channel.
unsafe extern "C" fn tocar_bloques(_args: usize, _argp: *mut c_void) -> i32 {
    let canal = unsafe { sys::sceAudioChReserve(sys::AUDIO_NEXT_CHANNEL, MUESTRAS as i32, sys::AudioFormat::Stereo) };
    if canal < 0 {
        EN_MARCHA.store(false, Ordering::Release);
        despertar(&HILO_MEZCLA);
        return 0;
    }
    let mut antes = unsafe { sys::sceKernelGetSystemTimeLow() };
    loop {
        if en_espera() == 0 {
            if CERRAR.load(Ordering::Acquire) {
                unsafe { sys::sceAudioChRelease(canal) };
                EN_MARCHA.store(false, Ordering::Release);
                despertar(&HILO_MEZCLA);
                return 0;
            }
            unsafe { sys::sceKernelSleepThread() };
            continue;
        }
        let n = TOCADOS.load(Ordering::Relaxed);
        unsafe {
            let sal = &mut (*(&raw mut SALIDA))[n as usize % (RESERVA as usize + 2)];
            if sys::sceAudioOutputPannedBlocking(canal, 0x8000, 0x8000, sal.as_mut_ptr() as *mut c_void) < 0 {
                // sin salida no espera: que este hilo, con más prioridad que el juego, no se quede con la CPU
                sys::sceKernelDelayThread(10_000);
            }
        }
        let t = unsafe { sys::sceKernelGetSystemTimeLow() };
        HUECOS.fetch_add((t.wrapping_sub(core::mem::replace(&mut antes, t)) > 27_000) as u32, Ordering::Relaxed);
        TOCADOS.store(n.wrapping_add(1), Ordering::Release);
        despertar(&HILO_MEZCLA);
    }
}
static mut MEZCLA: [i32; MUESTRAS * 2] = [0; MUESTRAS * 2];
static mut LIMITADOR: salida::Limitador = salida::Limitador::nuevo();
static mut REVERB: salida::Reverb = salida::Reverb::nuevo();
/// 0 no, 1 ligero, 2 medio.
static NIVEL_REVERB: AtomicU32 = AtomicU32::new(1);

pub fn nivel_reverb() -> u32 {
    NIVEL_REVERB.load(Ordering::Relaxed)
}

pub fn reverb(nivel: u32) {
    NIVEL_REVERB.store(nivel.min(2), Ordering::Relaxed);
}

fn aplicar_ordenes() {
    let e = ESCRITAS.load(Ordering::Acquire);
    let mut l = LEIDAS.load(Ordering::Relaxed);
    while l != e {
        let o = unsafe { (*(&raw const ORDENES))[l as usize % COLA] };
        l = l.wrapping_add(1);
        let voces = unsafe { &mut *(&raw mut VOZ) };
        match o {
            Orden::Nada => {}
            Orden::Tocar { ranura, id, vol, pan, cents, asa } => empezar_voz(ranura, id, vol, pan, cents, asa),
            Orden::PararAsa(a) => voces.iter_mut().filter(|v| v.activa && v.asa == a).for_each(|v| v.activa = false),
            Orden::PararMuestra { ranura, id } => voces
                .iter_mut()
                .filter(|v| v.activa && v.ranura == ranura && v.id == id)
                .for_each(|v| v.activa = false),
            Orden::CambiarVoz(l) => cambiar_voz(l as usize & 1),
            Orden::PararBancos(m) => voces
                .iter_mut()
                .filter(|v| v.activa && m & (1 << v.ranura) != 0)
                .for_each(|v| v.activa = false),
            Orden::Musica(empezar) => unsafe {
                let mu = &mut (*(&raw mut FLUJOS))[0];
                if empezar {
                    mu.abrir(sys::SceUid(FD_MUSICA.swap(-1, Ordering::Acquire)), true, 0, usize::MAX);
                } else {
                    mu.cerrar();
                }
                SONANDO.store(mu.cab.is_some(), Ordering::Relaxed);
            },
            Orden::Ambiente(empezar) => unsafe {
                let am = &mut (*(&raw mut FLUJOS))[FLUJO_AMBIENTE];
                if empezar {
                    am.abrir(sys::SceUid(FD_AMBIENTE.swap(-1, Ordering::AcqRel)), true, 0, usize::MAX);
                } else {
                    am.cerrar();
                }
            },
            Orden::Trozo { k, ini, fin, gi, gd } => unsafe {
                let k = k as usize;
                let fl = &mut (*(&raw mut FLUJOS))[k];
                if fin == 0 {
                    fl.cerrar();
                } else {
                    fl.abrir(sys::SceUid(FDS[k].load(Ordering::Acquire)), false, ini as usize, fin as usize);
                    (fl.gi, fl.gd) = (gi, gd);
                    FLUJO_PIDE.fetch_and(!(1 << k), Ordering::Relaxed);
                }
            },
        }
    }
    LEIDAS.store(l, Ordering::Release);
}

fn mezclar_bloque(sal: &mut [i16; MUESTRAS * 2]) {
    let mezcla = unsafe { &mut *(&raw mut MEZCLA) };
    mezcla.fill(0);
    // efectos
    let voces = unsafe { &mut *(&raw mut VOZ) };
    let pausa = PAUSA.load(Ordering::Relaxed);
    for v in voces.iter_mut().filter(|v| v.activa && !(pausa && v.ranura == 2)) {
        let ran = unsafe { &(*(&raw const BANCOS))[v.ranura as usize] };
        let Some(b) = ran.banco.as_ref().map(|b| (b.cuerpo, b.tam_cuerpo)) else {
            v.activa = false;
            continue;
        };
        let cuerpo = if v.ranura as usize & !1 == RANURA_VOZ {
            Cuerpo::Voz(v.ranura as usize - RANURA_VOZ)
        } else {
            Cuerpo::Memoria(unsafe { core::slice::from_raw_parts(ran.datos.add(b.0), b.1.min(ran.largo - b.0)) })
        };
        let mut k = 0;
        while k < MUESTRAS {
            // lo que ya está descodificado, de un tirón; de una en una, solo la muestra que cambia de marco
            let mut p = remuestra::Punto { s0: [v.s0], s1: [v.s1], frac: v.frac, paso: v.paso };
            k += remuestra::voz(&mut mezcla[2 * k..], &mut p, &v.marco, &mut v.idx, vag::MUESTRAS_MARCO, [v.gi, v.gd]);
            (v.s0, v.s1, v.frac) = (p.s0[0], p.s1[0], p.frac);
            if k == MUESTRAS {
                break;
            }
            v.frac += v.paso;
            let mut acabo = false;
            while v.frac >= 1 << 16 {
                v.frac -= 1 << 16;
                v.s0 = v.s1;
                match v.muestra(cuerpo) {
                    Some(m) => v.s1 = m,
                    None => {
                        acabo = true;
                        break;
                    }
                }
            }
            if acabo {
                v.activa = false;
                break;
            }
            let m = v.s0 + (((v.s1 - v.s0) as i64 * (v.frac >> 1) as i64) >> 15) as i32;
            mezcla[2 * k] += (m * v.gi) >> 15;
            mezcla[2 * k + 1] += (m * v.gd) >> 15;
            k += 1;
        }
    }
    // efectos largos y voces, y al final la música y el fondo, que van sin reverb
    let mut suena = 0;
    for n in [1, 2, 3, 4, 6, 0, 5] {
        if n == 0 {
            unsafe { (*(&raw mut REVERB)).paso(mezcla, NIVEL_REVERB.load(Ordering::Relaxed) as usize) };
        }
        let fl = unsafe { &mut (*(&raw mut FLUJOS))[n] };
        if fl.cab.is_none() {
            continue;
        }
        if pausa && ((FLUJO_EFECTOS..FLUJO_AMBIENTE).contains(&n) || n == FLUJO_HISTORIA) {
            suena |= 1 << n;
            continue;
        }
        let g = if n == 0 {
            [GANANCIA_MUSICA.load(Ordering::Relaxed) as i64; 2]
        } else if n == FLUJO_AMBIENTE {
            [GANANCIA_AMBIENTE.load(Ordering::Relaxed) as i64; 2]
        } else {
            [fl.gi as i64, fl.gd as i64]
        };
        let mut k = 0;
        while k < MUESTRAS {
            // igual que las voces; sin pasar del final del bucle ni del archivo, y solo si no hay nada que saltar
            if let Some(c) = fl.cab.as_ref().filter(|_| fl.salto == 0) {
                let quedan = c.bucle.map_or(c.muestras, |b| b.1).saturating_sub(fl.dadas) as usize;
                let (antes, dos) = (fl.idx, (c.canales == 2) as usize);
                let mut p = remuestra::Punto { s0: fl.s0, s1: fl.s1, frac: fl.frac, paso: fl.paso };
                k += remuestra::flujo(&mut mezcla[2 * k..], &mut p, [&fl.bloque[0], &fl.bloque[dos]], &mut fl.idx,
                    (antes + quedan).min(adx::MUESTRAS_BLOQUE).max(antes), [g[0] as i32, g[1] as i32]);
                (fl.s0, fl.s1, fl.frac) = (p.s0, p.s1, p.frac);
                fl.dadas += (fl.idx - antes) as u32;
                if k == MUESTRAS {
                    break;
                }
            }
            fl.frac += fl.paso;
            let mut acabo = false;
            while fl.frac >= 1 << 16 {
                fl.frac -= 1 << 16;
                fl.s0 = fl.s1;
                match fl.muestra() {
                    Some(m) => fl.s1 = m,
                    None => {
                        acabo = true;
                        break;
                    }
                }
            }
            if acabo {
                fl.cerrar();
                break;
            }
            for ch in 0..2 {
                let m = fl.s0[ch] + (((fl.s1[ch] - fl.s0[ch]) as i64 * (fl.frac >> 1) as i64) >> 15) as i32;
                mezcla[2 * k + ch] += ((m as i64 * g[ch]) >> 16) as i32;
            }
            k += 1;
        }
        if fl.cab.is_some() {
            suena |= 1 << n;
        }
    }
    SONANDO.store(suena & 1 != 0, Ordering::Relaxed);
    FLUJO_SUENA.store(suena, Ordering::Release);
    if MONO.load(Ordering::Relaxed) {
        for k in 0..MUESTRAS {
            let m = (mezcla[2 * k] + mezcla[2 * k + 1]) / 2;
            (mezcla[2 * k], mezcla[2 * k + 1]) = (m, m);
        }
    }
    unsafe { (*(&raw mut LIMITADOR)).paso(mezcla, sal) };
}

/// Pruebas en PPSSPP: escribe en audio.raw (16 bits, estéreo, 44100 Hz) todo lo que sale. Siempre false en lo que se
/// entrega.
const VOLCAR: bool = false;
static FD_VOLCADO: AtomicI32 = AtomicI32::new(-1);

fn volcar(sal: &[i16; MUESTRAS * 2]) {
    let fd = FD_VOLCADO.load(Ordering::Relaxed);
    if fd >= 0 {
        unsafe {
            sys::sceIoWrite(sys::SceUid(fd), sal.as_ptr() as *const c_void, MUESTRAS * 4);
        }
    }
}

unsafe extern "C" fn hilo(_args: usize, _argp: *mut c_void) -> i32 {
    loop {
        if crate::dormir::quieto() {
            // `reabrir` lo espera: desde aquí no toca ningún archivo
            PARADO.store(true, Ordering::Release);
            crate::dormir::esperar();
            PARADO.store(false, Ordering::Release);
        }
        if CERRAR.load(Ordering::Acquire) || !EN_MARCHA.load(Ordering::Acquire) {
            despertar(&HILO_SALIDA);
            return 0;
        }
        if en_espera() >= if crate::lector::ocupa_la_tarjeta() { RESERVA } else { 1 } {
            unsafe { sys::sceKernelSleepThread() };
            continue;
        }
        aplicar_ordenes();
        let n = MEZCLADOS.load(Ordering::Relaxed);
        let sal = unsafe { &mut (*(&raw mut SALIDA))[n as usize % (RESERVA as usize + 2)] };
        mezclar_bloque(sal);
        if VOLCAR {
            volcar(sal);
        }
        MEZCLADOS.store(n.wrapping_add(1), Ordering::Release);
        despertar(&HILO_SALIDA);
        adelantar_voces();
        BLOQUES.fetch_add(1, Ordering::Release);
    }
}

/// Acaba los hilos; el de la salida suelta él mismo su canal. Quitárselo desde fuera colgaría la consola: la salida del sonido dejaría de esperar
/// y el hilo, con más prioridad que el programa, no soltaría la CPU.
#[allow(dead_code)] // the game opened from the menu (MenuPSP/Logic/combate/traspaso.rs)
pub fn cerrar() -> bool {
    CERRAR.store(true, Ordering::Release);
    despertar(&HILO_MEZCLA);
    for _ in 0..50 {
        if !EN_MARCHA.load(Ordering::Acquire) {
            return true;
        }
        unsafe { sys::sceKernelDelayThread(10_000) };
    }
    false
}

/// Snd_Init / la creación de los reproductores ADX: arranca el hilo de audio (una vez).
pub fn iniciar() {
    if EN_MARCHA.swap(true, Ordering::AcqRel) {
        return;
    }
    volumen_musica(VOL_MUSICA.load(Ordering::Relaxed));
    unsafe {
        if VOLCAR {
            let f = IoOpenFlags::WR_ONLY | IoOpenFlags::CREAT | IoOpenFlags::TRUNC;
            FD_VOLCADO.store(sys::sceIoOpen(b"audio.raw\0".as_ptr(), f, 0o777).0, Ordering::Relaxed);
        }
        let id = sys::sceKernelCreateThread(
            b"audio\0".as_ptr(),
            hilo,
            0x12,
            0x4000,
            sys::ThreadAttributes::USER,
            core::ptr::null_mut(),
        );
        let salida = sys::sceKernelCreateThread(b"salida\0".as_ptr(), tocar_bloques, 0x11, 0x1000, sys::ThreadAttributes::USER, core::ptr::null_mut());
        HILO_MEZCLA.store(id.0, Ordering::Release);
        HILO_SALIDA.store(salida.0, Ordering::Release);
        for h in [salida, id] {
            if h.0 < 0 || sys::sceKernelStartThread(h, 0, core::ptr::null_mut()) < 0 {
                EN_MARCHA.store(false, Ordering::Release);
            }
        }
    }
}
