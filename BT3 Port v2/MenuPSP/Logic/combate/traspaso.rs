//! La unión con el menú (MenuPSP): qué pelea ha preparado y cómo se vuelve a él con el resultado. El formato es el de
//! MenuPSP/Docs/TRASPASO.md, y este archivo vive en MenuPSP/Logic/combate/: Scripts/construir_combate.sh lo pone en una copia del
//! combate junto con los cambios de Scripts/parche_combate.py.
//!
//! El menú arranca este programa con dos argumentos: su ruta y `BT3T=<carpeta del menú>/`. Sin el segundo, el combate es el de siempre.

use core::ffi::c_void;
use core::mem::MaybeUninit;
use psp::sys::{self, IoOpenFlags, IoWhence};

use crate::objetos::Objetos;
use crate::registro;
use crate::reglas::Reglas;

const TAM: usize = 27608;
const SUMA: usize = 0x0C;
const SENTIDO: usize = 0x10;
const VUELTA: usize = 0x14;
const CONFIGURACION: usize = 0x20;
const REGLAS: usize = CONFIGURACION + 0x08;
/// BattleSetup.script: el número del guion + 1, o 0.
const GUION: usize = CONFIGURACION + 0xBC;
const LADOS: usize = CONFIGURACION + 0xC0;
/// BattleMemberPool: cur, count y los 50 rivales en cola del modo 3.
const COLA: usize = 0x5C8;
const LADO: usize = 0x270;
/// BattleSide.control: 2, la consola (BTL_CONTROL_CPU).
const CONTROL: usize = 0x208;
/// gProgress +0x7F4: la lección del entrenamiento.
const LECCION: usize = PROGRESO + 0x7F4;
const PROGRESO: usize = 0x1958;
const PARTIDA: usize = 0x2154;
const RESULTADO: usize = 0x6B18;
const SUCESOS: usize = 0x6B60;
/// Lo que ocupa la repetición que acompaña al bloque en `repeticion.bin` (BtlReplayData), o 0. Al combate va para verla; al menú, para
/// guardarla, con el motivo 0x1000.
const REPETICION: usize = 0x6BD0;
/// A la vuelta: la que se quería ver no se puede repetir.
const NO_VALE: u32 = 1;
/// Ajustes de PSP del menú: bit 0, los choques también con □; bit 1, los mods apagados.
const RESERVADO: usize = 0x6BD4;

const A_COMBATE: u32 = 1;
const A_MENU: u32 = 2;

const LARGO: usize = 256;
const MARCA: &[u8] = b"BT3T=";

static mut DATOS: [u8; TAM] = [0; TAM];
/// La carpeta del menú, con su barra y un 0 detrás. Vacía: no hay menú.
static mut CARPETA: [u8; LARGO] = [0; LARGO];
/// El juego es una ISO: de su carpeta solo se lee, y `CARPETA` es la de la tarjeta donde se escribe (MenuPSP/Logic/psp/rutas.h).
static mut EN_DISCO: bool = false;
static mut ACTIVO: bool = false;
static mut EMPEZADA: bool = false;

/// Un luchador, con los números del juego.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Luchador {
    pub chara: u32,
    pub traje: usize,
    pub danado: bool,
    /// Lo que le dan sus objetos Z: el menú ya ha hecho la cuenta (BattleMember.bonus y .ability).
    pub objetos: Objetos,
    /// Su objeto de IA (BattleMember.aiType), si lo lleva la CPU.
    pub tipo_ia: i32,
    /// La vida con la que empieza, en tanto por ciento.
    pub vida: u8,
    /// Su nivel de consola (BattleMember.cpuLevel), como `Pelea::nivel`.
    pub nivel: i32,
}

/// Los de un lado, de 1 a 5, y quién empieza (BattleSide).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lado {
    pub m: [Luchador; 5],
    pub n: usize,
    pub primero: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pelea {
    pub lados: [Lado; 2],
    pub escenario: u8,
    /// 0..29, como en `ia::NIVELES_CPU`.
    pub nivel: i32,
    pub musica: usize,
    /// Volumen de la música y de los efectos, de 0 a 9.
    pub volumen: [i32; 2],
    /// Límite de tiempo, locutor, botones, cámara, temblor y sonido.
    pub reglas: Reglas,
    /// Al luchador 1 también lo lleva la consola.
    pub cpu1: bool,
    /// BattleRule.mode, y la lección del modo 5.
    pub modo: u8,
    pub leccion: u8,
    /// Una pelea de la historia: el número de su guion (que monta los lados, el escenario y la música) y la dificultad.
    pub historia: Option<(u8, u8)>,
}

/// Cómo ha acabado: `Some(true)`, gana el jugador; `None`, empate (`empate`) o se ha salido de la pelea.
#[derive(Clone, Copy)]
pub struct Final {
    pub gana: Option<bool>,
    pub empate: bool,
    /// BTL_REASON_*: 1 K.O., 2 el tiempo, 4 fuera del ring.
    pub motivo: u32,
    /// La opción del menú de pausa o del resultado con la que se ha salido (BTL_REASON_*), o 0. Manda sobre quien ganó, como en el
    /// juego (BattleResult_Set): 0x10 la elección de personaje, 0x80 el menú de duelo, 8 el menú principal.
    pub abandona: u32,
    /// Vida que le queda a cada uno, en tanto por ciento.
    pub vida: [f32; 2],
    pub segundos: u32,
}

fn rd(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

fn wr(b: &mut [u8], o: usize, v: u32) {
    b[o..o + 4].copy_from_slice(&v.to_le_bytes());
}

/// CRC-32 como el de zlib.
fn crc32(b: &[u8]) -> u32 {
    let mut c = !0u32;
    for &x in b {
        c ^= x as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { c >> 1 ^ 0xEDB8_8320 } else { c >> 1 };
        }
    }
    !c
}

/// El bloque es uno del menú al combate y está entero.
fn vale(b: &[u8]) -> bool {
    b.len() == TAM && &b[..4] == b"BT3T" && rd(b, 4) == 1 && rd(b, 8) as usize == TAM && matches!(rd(b, REPETICION) as usize, 0 | crate::repeticion::TAM)
        && crc32(&b[SENTIDO..]) == rd(b, SUMA) && rd(b, SENTIDO) == A_COMBATE
}

/// «CPU» de los ajustes de la PSP: Hard y Extreme, los dos por encima del más alto del juego (ia::NIVEL_DURO y NIVEL_EXTREMO).
/// El entrenamiento y la demostración, siempre con el suyo; por debajo de 0, el rival que no ataca.
fn nivel(b: &[u8], suyo: i32) -> i32 {
    match rd(b, RESERVADO) >> 2 & 3 {
        _ if rd(b, REGLAS) >= 5 => suyo.clamp(-1, 29),
        1 => crate::ia::NIVEL_DURO,
        2 => crate::ia::NIVEL_EXTREMO,
        _ => suyo.clamp(0, 29),
    }
}

/// El BattleMember de `m`.
fn luchador(b: &[u8], m: usize) -> Luchador {
    Luchador {
        nivel: nivel(b, rd(b, m + 0xC) as i32),
        chara: rd(b, m),
        traje: rd(b, m + 4).min(3) as usize,
        danado: rd(b, m + 8) != 0,
        tipo_ia: rd(b, m + 0x44) as i32,
        // BattleMember.health, en tanto por ciento: Sim Dragon y Cell Games la arrastran de una pelea a otra
        vida: f32::from_bits(rd(b, m + 0x10)).clamp(1.0, 100.0) as u8,
        // el nivel [0] no se usa: el luchador se queda con los siete siguientes (BtlChar_CopyMemberBonus)
        objetos: Objetos {
            hab: core::array::from_fn(|k| rd(b, m + 0x48 + 4 * k)),
            nivel: core::array::from_fn(|k| if k < 7 { (rd(b, m + 0x28 + 4 * k) as i32).clamp(-20, 80) } else { 0 }),
        },
    }
}

/// El rival `i` de la cola del modo 3.
fn de_la_cola(b: &[u8], i: usize) -> Option<Luchador> {
    (rd(b, REGLAS) == 3 && i < 50 && i < rd(b, COLA + 4) as usize).then(|| luchador(b, COLA + 8 + i * 0x64))
}

pub fn cola(i: usize) -> Option<Luchador> {
    unsafe { de_la_cola(&*(&raw const DATOS), i) }
}

fn pelea(b: &[u8]) -> Pelea {
    let miembro = |lado: usize, i: usize| LADOS + lado * LADO + 4 + i * 0x64;
    let lados = [0, 1].map(|l| {
        let n = (rd(b, LADOS + l * LADO) as usize).clamp(1, 5);
        Lado {
            m: core::array::from_fn(|i| luchador(b, miembro(l, i))),
            n,
            primero: (rd(b, LADOS + l * LADO + 0x1F8) as usize).min(n - 1),
        }
    });
    let modo = rd(b, REGLAS).min(9) as u8;
    Pelea {
        lados,
        escenario: rd(b, REGLAS + 0x14).min(255) as u8,
        nivel: lados[1].m[lados[1].primero].nivel,
        musica: rd(b, REGLAS + 4) as usize,
        volumen: [rd(b, PARTIDA + 0x16A8).min(9) as i32, rd(b, PARTIDA + 0x16AC).min(9) as i32],
        reglas: Reglas {
            limite: rd(b, REGLAS + 8).min(5) as u8,
            locutor: rd(b, REGLAS + 0xC).min(7) as u8,
            botones: core::array::from_fn(|i| rd(b, PARTIDA + 0x160C + 4 * i).min(9) as u8),
            camara: rd(b, PARTIDA + 0x1694).min(2) as u8,
            temblor: rd(b, PARTIDA + 0x1698) == 0,
            mono: rd(b, PARTIDA + 0x16A4) != 0,
            japones: rd(b, PARTIDA + 0x1608) & 1 == 0,
            choque_boton: rd(b, RESERVADO) & 1 != 0,
        },
        cpu1: rd(b, GUION) == 0 && rd(b, LADOS + CONTROL) == 2,
        modo,
        leccion: rd(b, LECCION).min(37) as u8,
        historia: match rd(b, GUION) {
            n @ 1..=48 => Some((n as u8 - 1, rd(b, PROGRESO + 0x3C).min(2) as u8)),
            _ => None,
        },
    }
}

/// Lo que monta el guion de la historia (órdenes 10 a 16): lo que en una pelea normal deja puesto el menú.
fn montar(p: &mut Pelea, m: &crate::historia::Montaje) {
    for l in 0..2 {
        let n = m.n[l].clamp(1, 5);
        p.lados[l] = Lado {
            m: core::array::from_fn(|i| {
                let x = m.m[l][i];
                Luchador { chara: x.chara.max(0) as u32, traje: x.traje.clamp(0, 3) as usize, danado: x.danado, objetos: x.objetos, tipo_ia: x.tipo_ia,
                    vida: x.vida.clamp(1, 100) as u8,
                    nivel: if p.nivel < 30 { x.nivel.clamp(0, 29) } else { p.nivel } }
            }),
            n,
            primero: 0,
        };
    }
    (p.escenario, p.musica) = (m.escenario.clamp(0, 255) as u8, m.musica.max(0) as usize);
    if p.nivel < 30 {
        p.nivel = m.m[1][0].nivel.clamp(0, 29);
    }
    p.reglas.limite = m.limite.clamp(0, 5) as u8;
}

/// ¿Lleva alguno de los del jugador un objeto Z puesto? (BattleMember.items)
fn con_objetos(b: &[u8]) -> bool {
    let n = (rd(b, LADOS) as usize).clamp(1, 5);
    (0..n).any(|i| b[LADOS + 4 + i * 0x64 + 0x14..][..0x10].iter().any(|&x| x != 0))
}

/// Lo que se escribe para el menú: el mismo bloque, con el resultado (BattleResult, battle/battle.h).
fn anotar(b: &mut [u8], f: &Final) {
    b[RESULTADO..RESULTADO + 0x48].fill(0);
    b[SUCESOS..SUCESOS + 0x70].fill(0);
    let (quien, motivo) = match f.gana {
        // BTL_RESULT_ABORT; quien se rinde, además, pierde (BattleResult_Finish)
        _ if f.abandona != 0 => (if f.abandona & 0x20 != 0 { 8 | 2 } else { 8 }, f.abandona),
        Some(true) => (1, f.motivo),    // BTL_RESULT_WIN_P1
        Some(false) => (2, f.motivo),
        None if f.empate => (4, f.motivo),      // BTL_RESULT_DRAW
        None => (8, 0x10),      // BTL_RESULT_ABORT; a la pantalla del modo en curso
    };
    wr(b, RESULTADO, quien);
    wr(b, RESULTADO + 4, motivo);
    wr(b, RESULTADO + 8, (quien & 8 != 0) as u32);
    // los sucesos de cada lado (BattleEventSet.held) y su resumen, del que salen los puntos y los rangos
    let todos = crate::testigo::todos();
    for (l, s) in todos.iter().enumerate() {
        b[SUCESOS + 8 + 0x30 * l + 0x20..][..0x10].copy_from_slice(&s.to_le_bytes());
    }
    let resumen = crate::testigo::resumen(todos[0], (rd(b, LADOS) as usize).clamp(1, 5), con_objetos(b));
    b[RESULTADO + 0x10..RESULTADO + 0x18].copy_from_slice(&resumen.to_le_bytes());
    wr(b, RESULTADO + 0x18, crate::testigo::caidos());
    wr(b, RESULTADO + 0x44, crate::destructibles::bola_encontrada() as u32);
    for (l, (dano, golpes)) in crate::testigo::combos().iter().enumerate() {
        wr(b, RESULTADO + 0x1C + 4 * l, *dano as u32);
        wr(b, RESULTADO + 0x24 + 4 * l, *golpes as u32);
    }
    for (k, v) in f.vida.iter().enumerate() {
        wr(b, RESULTADO + 0x2C + 4 * k, v.to_bits());
    }
    // BtlClock: tics, y horas, minutos, segundos y milésimas de 16 bits
    let s = f.segundos.min(9 * 3600 + 59 * 60 + 59);
    wr(b, RESULTADO + 0x34, s * 60);
    wr(b, RESULTADO + 0x38, s / 3600 | (s / 60 % 60) << 16);
    wr(b, RESULTADO + 0x3C, s % 60);
    wr(b, SENTIDO, A_MENU);
    wr(b, SUMA, crc32(&b[SENTIDO..]));
}

/// La carpeta que viene detrás de `MARCA` entre los argumentos.
fn carpeta_de(b: &[u8]) -> Option<&[u8]> {
    let ini = b.windows(MARCA.len()).position(|w| w == MARCA)? + MARCA.len();
    let fin = ini + b[ini..].iter().position(|&c| c == 0)?;
    let r = &b[ini..fin];
    (r.last() == Some(&b'/') && r.len() < LARGO - 32).then_some(r)
}

/// `<carpeta del menú>/<archivo>`, con un 0 detrás.
fn ruta(archivo: &[u8]) -> [u8; LARGO] {
    let mut r = unsafe { *(&raw const CARPETA) };
    let n = r.iter().position(|&c| c == 0).unwrap_or(0);
    r[n..n + archivo.len()].copy_from_slice(archivo);
    r[n + archivo.len()] = 0;
    r
}

/// Un archivo propio (`archivo`, terminado en 0), que se escribe: el de siempre, junto al programa, o en la tarjeta si el juego es una ISO.
pub fn propia(archivo: &[u8]) -> [u8; LARGO] {
    let archivo = &archivo[..archivo.iter().position(|&c| c == 0).unwrap_or(archivo.len()).min(60)];
    if unsafe { EN_DISCO } {
        return ruta(archivo);
    }
    let mut r = [0; LARGO];
    r[..archivo.len()].copy_from_slice(archivo);
    r
}

/// ¿Lo ha arrancado el menú?
pub fn activo() -> bool {
    unsafe { ACTIVO }
}

/// Progress.lastLoadType: la pantalla de carga anterior (tipo + 1), para no repetirla. Vuelve al menú con el resto.
pub fn ultima_carga() -> u32 {
    unsafe { rd(&*(&raw const DATOS), PROGRESO + 0x20) }
}

pub fn poner_ultima_carga(tipo: u32) {
    unsafe { wr(&mut *(&raw mut DATOS), PROGRESO + 0x20, tipo) }
}

pub fn empezada() -> bool {
    unsafe { EMPEZADA }
}

pub fn empieza() {
    unsafe { EMPEZADA = true }
}

/// Al arrancar, en el hilo principal: los argumentos siguen en lo alto de su pila (datos/carpeta.rs) y rust-psp no los da.
#[inline(never)]
pub unsafe fn leer() -> Option<Pelea> {
    unsafe {
        let mut i = MaybeUninit::<sys::SceKernelThreadInfo>::zeroed();
        (*i.as_mut_ptr()).size = core::mem::size_of::<sys::SceKernelThreadInfo>();
        if sys::sceKernelReferThreadStatus(sys::SceUid(sys::sceKernelGetThreadId()), i.as_mut_ptr()) < 0 {
            return None;
        }
        const ALTO: usize = 1024;
        let (pila, tam) = (*(&raw const (*i.as_ptr()).stack), *(&raw const (*i.as_ptr()).stack_size));
        if pila.is_null() {
            return None;
        }
        let fin = pila as usize + tam as usize;
        let mut b = [0u8; ALTO];
        for (k, x) in b.iter_mut().enumerate() {
            *x = core::ptr::read_volatile((fin - ALTO + k) as *const u8);
        }
        let r = carpeta_de(&b)?;
        (&mut *(&raw mut CARPETA))[..r.len()].copy_from_slice(r);
        EN_DISCO = b.windows(7).any(|w| w == b"disc0:/");
        ACTIVO = true;
        registro::linea(&[b"menu: ", r]);

        let datos = &mut *(&raw mut DATOS);
        let ruta = ruta(b"traspaso.bin");
        let fd = sys::sceIoOpen(ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            registro::linea(&[b"menu: no hay traspaso"]);
            return None;
        }
        let largo = sys::sceIoLseek(fd, 0, IoWhence::End);
        sys::sceIoLseek(fd, 0, IoWhence::Set);
        let n = sys::sceIoRead(fd, datos.as_mut_ptr() as *mut c_void, TAM as u32);
        sys::sceIoClose(fd);
        if largo != TAM as i64 || n != TAM as i32 || !vale(datos) {
            registro::linea(&[b"menu: el traspaso no vale"]);
            // sin una pelea buena tampoco se puede devolver nada: el menú aparta el suyo
            datos[..4].fill(0);
            return None;
        }
        let mut n = [0u8; 24];
        registro::linea(&[b"menu: vuelta ", registro::num(rd(datos, VUELTA) as i64, &mut n)]);
        if rd(datos, RESERVADO) & 2 != 0 {
            crate::mods::apagar();
        }
        crate::mods::poner_idioma((rd(datos, RESERVADO) >> 22 & 7) as u8);
        crate::filtro::elegir((rd(datos, RESERVADO) >> 4 & 3) as u8);
        crate::poner_barra(rd(datos, RESERVADO) >> 8 & 1 != 0);
        crate::poner_30(rd(datos, RESERVADO) >> 9 & 1 != 0);
        crate::lejania_ge::pedir(rd(datos, RESERVADO) >> 10 & 1 != 0);
        crate::poner_graficos(rd(datos, RESERVADO));
        crate::guia::elegir_subtitulos((rd(datos, RESERVADO) >> 11 & 3) as u8);
        // 443 lo da ARK (datos/velocidad.rs); a 222 y a 333 no hace falta, pero dice si ya está por encima
        #[cfg(target_os = "psp")]
        let ark = Some((sistema::poner_velocidad as unsafe extern "C" fn(i32, i32), sistema::velocidad as unsafe extern "C" fn() -> i32));
        #[cfg(not(target_os = "psp"))]
        let ark = None;
        crate::velocidad::elegir([333, 222, 443, 333][(rd(datos, RESERVADO) >> 6 & 3) as usize], ark);
        crate::mods::iniciar();      // `pelea` ya abre el guion de la historia
        let mut p = pelea(datos);
        crate::repeticion::hay_menu();
        // entre dos consolas: la pelea del menú tiene que ser la misma en las dos (Fin::Distintas)
        crate::red::mezclar_config(crc32(&datos[CONFIGURACION..COLA]));
        let con = rd(datos, REPETICION) != 0;
        wr(datos, REPETICION, 0);
        if con && !leer_repeticion() {
            // la pelea que saldría es otra: de vuelta al menú, que lo dice
            registro::linea(&[b"menu: la repeticion no vale"]);
            wr(datos, REPETICION, NO_VALE);
            return None;
        }
        if let Some(c) = p.historia {
            crate::guia::JAPONES.store(p.reglas.japones, core::sync::atomic::Ordering::Relaxed);
            let m = crate::guia::montaje(c)?;
            montar(&mut p, &m);
            // BattleSetup_FinishEx: la bola de dragón que puede salir (SaveData.unlockFlags)
            crate::destructibles::esconder_bola(rd(datos, PARTIDA + 8));
            // gProgress->reward: lo que da ganarla, que lo cuenta el menú
            for (k, v) in m.premios.iter().enumerate() {
                wr(datos, PROGRESO + 0x40 + 4 * k, *v as u32);
            }
        }
        Some(p)
    }
}

/// La que ha cargado el menú, a su sitio.
unsafe fn leer_repeticion() -> bool {
    unsafe {
        let r = crate::repeticion::rep();
        let ruta = ruta(b"repeticion.bin");
        let fd = sys::sceIoOpen(ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return false;
        }
        let b = r.bloque_mut();
        let n = sys::sceIoRead(fd, b.as_mut_ptr() as *mut c_void, b.len() as u32);
        sys::sceIoClose(fd);
        n == b.len() as i32 && r.de_archivo() && r.es_de(crate::red::programa())
    }
}

unsafe fn escribir(nombre: &[u8], datos: &[u8]) -> bool {
    unsafe {
        let (tmp, bien) = (ruta(b"traspaso.bin.tmp"), ruta(nombre));
        let fd = sys::sceIoOpen(tmp.as_ptr(), IoOpenFlags::WR_ONLY | IoOpenFlags::CREAT | IoOpenFlags::TRUNC, 0o777);
        if fd.0 < 0 {
            return false;
        }
        let n = sys::sceIoWrite(fd, datos.as_ptr() as *const c_void, datos.len());
        if sys::sceIoClose(fd) < 0 || n != datos.len() as i32 {
            sys::sceIoRemove(tmp.as_ptr());
            return false;
        }
        // en la consola, cambiar el nombre a uno que ya existe falla
        sys::sceIoRemove(bien.as_ptr());
        sys::sceIoRename(tmp.as_ptr(), bien.as_ptr()) >= 0
    }
}

/// Escribe el resultado y arranca el menú. El GE tiene que haber acabado. Si no se puede volver, sale al XMB.
pub unsafe fn volver(f: &Final) -> ! {
    unsafe {
        let datos = &mut *(&raw mut DATOS);
        // la PSP no deja tener más de 10 archivos abiertos (PPSSPP sí): sin sitio, el resultado no se escribía y el menú, con el traspaso de la ida,
        // empezaba por los logotipos
        crate::mezclador::soltar_todo();
        if &datos[..4] == b"BT3T" {
            // «Save Replay Data»: el menú la guarda donde se le diga
            let r = crate::repeticion::rep();
            let con = f.abandona == 0x1000 && r.hay() && escribir(b"repeticion.bin", r.bloque());
            if con {
                wr(datos, REPETICION, crate::repeticion::TAM as u32);
            }
            anotar(datos, f);
            let bien = escribir(b"traspaso.bin", datos);
            registro::linea(&[b"menu: resultado ", if bien { b"escrito" as &[u8] } else { b"SIN escribir" }]);
        }
        registro::cerrar_grupo();
        if !crate::mezclador::cerrar() {
            registro::linea(&[b"menu: el sonido no ha acabado"]);
        }
        sys::sceGuTerm();
        // en negro, y no con el último cuadro de la pelea, hasta que el menú ponga su pantalla
        core::ptr::write_bytes((0x4000_0000 | sys::sceGeEdramGetAddr() as usize) as *mut u32, 0, sys::sceGeEdramGetSize() as usize / 4);
        if EN_DISCO {
            let mut r = [0u8; LARGO];
            let p = b"disc0:/PSP_GAME/SYSDIR/EBOOT.BIN";
            r[..p.len()].copy_from_slice(p);
            saltar(&r);
        } else {
            saltar(&ruta(b"EBOOT.PBP"));
        }
        registro::linea(&[b"menu: no se pudo volver"]);
        sys::sceKernelExitGame();
        loop {
            sys::sceKernelDelayThread(1_000_000);
        }
    }
}

/// Como el salto del menú (MenuPSP/Logic/psp/salto_psp.c), que ya funcionó en la consola: con el SystemControl del firmware y, si no
/// está (PPSSPP), con la llamada normal.
unsafe fn saltar(eboot: &[u8; LARGO]) {
    #[repr(C)]
    struct Vsh {
        size: u32,
        args: u32,
        argp: *const c_void,
        key: *const u8,
        vshmain_args_size: u32,
        vshmain_args: *const c_void,
        configfile: *const u8,
        unk4: u32,
        unk5: u32,
    }
    unsafe {
        // la ruta y, detrás, la señal de que no se abrió desde el XMB
        let n = eboot.iter().position(|&c| c == 0).unwrap_or(0) + 1;
        let mut arg = [0u8; LARGO + 16];
        arg[..n].copy_from_slice(&eboot[..n]);
        arg[n..n + 6].copy_from_slice(b"salto\0");
        let args = n as u32 + 6;
        let p = Vsh {
            size: core::mem::size_of::<Vsh>() as u32,
            args,
            argp: arg.as_ptr() as *const c_void,
            key: b"game\0".as_ptr(),
            vshmain_args_size: 0,
            vshmain_args: core::ptr::null(),
            configfile: core::ptr::null(),
            unk4: 0,
            unk5: 0x10000,
        };
        let mut b = [0u8; 24];
        // en una ISO, solo la llamada normal: esta es para la tarjeta
        let r = if EN_DISCO { -1 } else { salto_ms2(eboot.as_ptr(), &p as *const Vsh as *const c_void) };
        registro::linea(&[b"salto 1: ", registro::num(r as i64, &mut b)]);
        if r >= 0 {
            sys::sceKernelDelayThread(3_000_000);
        }
        let mut p = sys::SceKernelLoadExecParam {
            size: core::mem::size_of::<sys::SceKernelLoadExecParam>(),
            args: args as usize,
            argp: arg.as_mut_ptr() as *mut c_void,
            key: core::ptr::null(),
        };
        let r = sys::sceKernelLoadExec(eboot.as_ptr(), &mut p);
        registro::linea(&[b"salto 2: ", registro::num(r as i64, &mut b)]);
        if r >= 0 {
            sys::sceKernelDelayThread(3_000_000);
        }
    }
}

/// sctrlKernelLoadExecVSHMs2, del SystemControl del firmware (biblioteca SystemCtrlForUser). rust-psp solo trae las del modo kernel y su
/// macro no se puede usar desde fuera: aquí está lo que ella genera (psp/src/sys/macros.rs), con la importación «floja», que no impide
/// arrancar si la biblioteca falta.
#[cfg(target_os = "psp")]
mod sistema {
    use core::ffi::c_void;
    use psp::sys::SceStubLibraryEntry;

    #[repr(C)]
    pub struct Hueco(&'static SceStubLibraryEntry, &'static u32);

    #[unsafe(link_section = ".rodata.sceResident.SystemCtrlForUser")]
    static NOMBRE: [u8; 20] = *b"SystemCtrlForUser\0\0\0";
    #[unsafe(link_section = ".rodata.sceNid.SystemCtrlForUser")]
    static NIDS: () = ();
    #[unsafe(link_section = ".sceStub.text.SystemCtrlForUser")]
    static HUECOS: () = ();
    #[unsafe(link_section = ".lib.stub.entry.SystemCtrlForUser")]
    static BIBLIOTECA: SceStubLibraryEntry = SceStubLibraryEntry {
        name: &NOMBRE[0],
        version: [0, 0],
        flags: 0x4009,
        len: 5,
        v_stub_count: 0,
        stub_count: 0, // lo pone cargo-psp
        nid_table: &NIDS as *const () as *const _,
        stub_table: &HUECOS as *const () as *const _,
    };
    #[unsafe(link_section = ".rodata.sceNid.SystemCtrlForUser.sctrlKernelLoadExecVSHMs2")]
    static NID: u32 = 0xABA7_F1B0;
    #[unsafe(link_section = ".sceStub.text.SystemCtrlForUser.sctrlKernelLoadExecVSHMs2")]
    #[unsafe(no_mangle)]
    #[allow(non_upper_case_globals)]
    static __bt3_ms2_stub: Hueco = Hueco(&BIBLIOTECA, &NID);

    /// sctrlHENSetSpeed y sctrlHENGetSpeed
    #[unsafe(link_section = ".rodata.sceNid.SystemCtrlForUser.sctrlHENSetSpeed")]
    static NID_PONER: u32 = 0xCC9A_DCF8;
    #[unsafe(link_section = ".sceStub.text.SystemCtrlForUser.sctrlHENSetSpeed")]
    #[unsafe(no_mangle)]
    #[allow(non_upper_case_globals)]
    static __bt3_poner_velocidad_stub: Hueco = Hueco(&BIBLIOTECA, &NID_PONER);
    #[unsafe(link_section = ".rodata.sceNid.SystemCtrlForUser.sctrlHENGetSpeed")]
    static NID_VELOCIDAD: u32 = 0xFD6E_46EC;
    #[unsafe(link_section = ".sceStub.text.SystemCtrlForUser.sctrlHENGetSpeed")]
    #[unsafe(no_mangle)]
    #[allow(non_upper_case_globals)]
    static __bt3_velocidad_stub: Hueco = Hueco(&BIBLIOTECA, &NID_VELOCIDAD);
    unsafe extern "C" {
        #[link_name = "__bt3_poner_velocidad_stub"]
        pub fn poner_velocidad(cpu: i32, bus: i32);
        #[link_name = "__bt3_velocidad_stub"]
        pub fn velocidad() -> i32;
    }

    pub unsafe fn llamar(archivo: *const u8, p: *const c_void) -> i32 {
        unsafe extern "C" {
            #[link_name = "__bt3_ms2_stub"]
            fn ms2(archivo: *const u8, p: *const c_void) -> i32;
        }
        unsafe { ms2(archivo, p) }
    }
}

unsafe fn salto_ms2(archivo: *const u8, p: *const c_void) -> i32 {
    #[cfg(target_os = "psp")]
    return unsafe { sistema::llamar(archivo, p) };
    #[cfg(not(target_os = "psp"))]
    {
        let _ = (archivo, p);
        -1
    }
}
