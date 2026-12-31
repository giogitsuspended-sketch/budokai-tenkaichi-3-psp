//! Archivos cambiados por el jugador: lo que haya en `mods/<nombre>/` sustituye al archivo de `assets/` con la misma ruta
//! (`mods/MiMod/c0_tex.bin` por `assets/c0_tex.bin`). Los mods van por orden alfabético y gana el primero; los que empiezan por `_` no se
//! usan. Vale también con las carpetas de `data/` (datos/rutas.rs). Se miran una vez, al arrancar, para no preguntar por cada archivo a la tarjeta. Los hace `Scripts/crear_mod.py`.
//! Claude para mofazz.
use core::mem::MaybeUninit;
use psp::sys::{self, IoOpenFlags, SceUid};

const MAX_MODS: usize = 8;
const MAX_ARCHIVOS: usize = 1200;
const RUTA: usize = 160;
const HONDO: usize = 3;

struct Indice {
    nombres: [[u8; 40]; MAX_MODS],
    n: usize,
    archivos: [(u32, u8); MAX_ARCHIVOS],
    cuantos: usize,
    /// Los ha apagado el menú, que se lee antes de mirar las carpetas.
    apagados: bool,
    /// Sin el de los efectos ligeros (`LIGEROS`): «Preset: Fidelity».
    sin_ligeros: bool,
}

static mut INDICE: Indice =
    Indice { nombres: [[0; 40]; MAX_MODS], n: 0, archivos: [(0, 0); MAX_ARCHIVOS], cuantos: 0, apagados: false, sin_ligeros: false };

/// La carpeta de los archivos ligeros (Scripts/efectos_rendimiento).
const LIGEROS: &[u8] = b"Rendimiento";

/// FNV-1a de la ruta desde `assets/`, sin distinguir mayúsculas (la tarjeta tampoco).
fn suma(partes: &[&[u8]]) -> u32 {
    partes.iter().flat_map(|p| p.iter()).fold(0x811C_9DC5, |h, c| (h ^ c.to_ascii_lowercase() as u32).wrapping_mul(0x0100_0193))
}

/// La de un archivo de un mod: vale como estaba en `assets/` (`c0_n0.bin`, `menu/a0004.bin`) o en su carpeta de `data/`
/// (`characters/c0/c0_n0.bin`). Los del menú llevan delante `menu/` (también tienen un voces.bin).
fn clave(dentro: &[u8], n: &[u8]) -> u32 {
    let en = |c: &[u8]| dentro.len() >= c.len() && dentro[..c.len()].eq_ignore_ascii_case(c);
    let musica_menu = en(b"music/") && n[0].eq_ignore_ascii_case(&b'a');
    if en(b"menu/") || en(b"movies/") || en(b"sound/menu/") || musica_menu {
        return suma(&[b"menu/", n]);
    }
    const CARPETAS: [&[u8]; 9] = [b"characters/", b"shaders/", b"stages/", b"objects/", b"music/", b"voices/", b"sound/", b"hud/", b"effects/"];
    if CARPETAS.iter().any(|c| en(c)) || en(b"common/") {
        return suma(&[n]);
    }
    suma(&[dentro, n])
}

fn hasta_cero(b: &[u8]) -> &[u8] {
    &b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())]
}

/// `partes` seguidas y un 0, o None si no caben.
fn junta(partes: &[&[u8]]) -> Option<[u8; RUTA]> {
    let mut r = [0u8; RUTA];
    let mut k = 0;
    for p in partes {
        r.get_mut(k..k + p.len())?.copy_from_slice(p);
        k += p.len();
    }
    (k < RUTA).then_some(r)
}

/// Llama a `f` con el nombre de cada cosa de la carpeta y si es otra carpeta.
unsafe fn recorrer(carpeta: &[u8; RUTA], f: &mut dyn FnMut(&[u8], bool)) {
    unsafe {
        let d = sys::sceIoDopen(carpeta.as_ptr());
        if d.0 < 0 {
            return;
        }
        loop {
            let mut e: sys::SceIoDirent = MaybeUninit::zeroed().assume_init();
            if sys::sceIoDread(d, &mut e) <= 0 {
                break;
            }
            let n = hasta_cero(&e.d_name);
            if !n.is_empty() && n[0] != b'.' {
                f(n, e.d_stat.st_mode.bits() & 0xF000 == 0x1000);
            }
        }
        sys::sceIoDclose(d);
    }
}

unsafe fn mirar(mod_: &[u8], dentro: &[u8], i: usize, hondo: usize) {
    unsafe {
        let Some(c) = junta(&[b"mods/", mod_, dentro.split_last().map_or(b"" as &[u8], |_| b"/"),
            dentro.strip_suffix(b"/").unwrap_or(dentro)]) else { return };
        recorrer(&c, &mut |n, carpeta| {
            let x = &mut *(&raw mut INDICE);
            if carpeta {
                if let (true, Some(d)) = (hondo > 1, junta(&[dentro, n, b"/"])) {
                    mirar(mod_, hasta_cero(&d), i, hondo - 1);
                }
            } else if x.cuantos < MAX_ARCHIVOS {
                x.archivos[x.cuantos] = (clave(dentro, n), i as u8);
                x.cuantos += 1;
            }
        });
    }
}

/// En el hilo principal, al arrancar. Devuelve cuántos mods y cuántos archivos.
pub unsafe fn iniciar() -> (usize, usize) {
    unsafe {
        let x = &mut *(&raw mut INDICE);
        if x.apagados {
            return (0, 0);
        }
        let mut r = [0u8; RUTA];
        r[..4].copy_from_slice(b"mods");
        recorrer(&r, &mut |n, carpeta| {
            if carpeta && n[0] != b'_' && n.len() < 40 && x.n < MAX_MODS && !(x.sin_ligeros && n.eq_ignore_ascii_case(LIGEROS)) {
                x.nombres[x.n][..n.len()].copy_from_slice(n);
                x.n += 1;
            }
        });
        let n = x.n;
        x.nombres[..n].sort_unstable();
        for i in 0..n {
            let nombre = (*(&raw const INDICE)).nombres[i];
            mirar(hasta_cero(&nombre), b"", i, HONDO);
        }
        (n, (*(&raw const INDICE)).cuantos)
    }
}

/// Con los mods apagados en los ajustes del menú. Antes de `iniciar`.
pub fn apagar() {
    unsafe { (*(&raw mut INDICE)).apagados = true }
}

/// Sin los archivos ligeros; los demás mods, sí. Antes de `iniciar`.
#[allow(dead_code)]
pub fn sin_ligeros() {
    unsafe { (*(&raw mut INDICE)).sin_ligeros = true }
}

/// ¿Cambia `ruta` un mod que no es el de los efectos ligeros? Los ligeros no pasan nunca de lo que dice assets/tamanos.bin
/// (Scripts/efectos_rendimiento/comprobar_tamanos.py); los demás, a saber.
pub fn de_otro(ruta: &[u8]) -> bool {
    let x = unsafe { &*(&raw const INDICE) };
    let Some(resto) = hasta_cero(ruta).strip_prefix(b"assets/") else { return false };
    let h = suma(&[resto]);
    x.archivos[..x.cuantos].iter().find(|a| a.0 == h).is_some_and(|a| !hasta_cero(&x.nombres[a.1 as usize]).eq_ignore_ascii_case(LIGEROS))
}

/// La ruta del archivo que sustituye a `ruta` (`assets/…`), si algún mod lo trae.
fn cambiada(ruta: &[u8]) -> Option<[u8; RUTA]> {
    let x = unsafe { &*(&raw const INDICE) };
    if x.cuantos == 0 {
        return None;
    }
    let resto = ruta.strip_prefix(b"assets/")?;
    let h = suma(&[resto]);
    // el primero que lo tenga: los de un mod van seguidos y los mods, en orden
    let &(_, i) = x.archivos[..x.cuantos].iter().find(|a| a.0 == h)?;
    junta(&[b"mods/", hasta_cero(&x.nombres[i as usize]), b"/", resto])
}

/// ¿Hay archivos de mods en uso? (la pregunta Scripts/efectos_rendimiento/prueba_city.py)
#[allow(dead_code)]
pub fn hay() -> bool {
    unsafe { (*(&raw const INDICE)).n > 0 && !(*(&raw const INDICE)).apagados }
}

/// ¿Se usan los efectos ligeros?
fn con_ligeros() -> bool {
    let x = unsafe { &*(&raw const INDICE) };
    x.nombres[..x.n].iter().any(|n| hasta_cero(n).eq_ignore_ascii_case(LIGEROS))
}

/// Los datos están ordenados en `data/` (datos/rutas.rs) y, además, queda una carpeta `assets/` de antes.
static mut EN_DATA: bool = false;
static mut HAY_ASSETS: bool = true;

/// En el hilo principal, al arrancar y antes de abrir nada: mira cómo están ordenados los datos.
pub unsafe fn carpetas() -> bool {
    unsafe {
        let mut s: sys::SceIoStat = MaybeUninit::zeroed().assume_init();
        EN_DATA = sys::sceIoGetstat(b"data/common/roster.bin\0".as_ptr(), &mut s) >= 0;
        HAY_ASSETS = sys::sceIoGetstat(b"assets\0".as_ptr(), &mut s) >= 0;
        crate::paquetes::iniciar();
        EN_DATA
    }
}

/// ¿Están en `data/`?
pub fn en_data() -> bool {
    unsafe { EN_DATA }
}

/// sceIoOpen, mirando antes en los mods. `p` es siempre `assets/<archivo>`, esté donde esté en la tarjeta.
pub unsafe fn abrir(p: *const u8, f: IoOpenFlags, m: i32) -> SceUid {
    unsafe {
        let mut n = 0;
        while *p.add(n) != 0 {
            n += 1;
        }
        let ruta = core::slice::from_raw_parts(p, n);
        if let Some(r) = cambiada(ruta) {
            let fd = crate::paquetes::abrir_suelto(r.as_ptr(), m);
            if fd.0 >= 0 {
                return fd;
            }
        }
        if con_ligeros() {
            if let Some(fd) = crate::paquetes::abrir_ligero(ruta) {
                return fd;
            }
        }
        if EN_DATA {
            // the packs (datos/paquetes.rs) before the loose file
            if let Some(fd) = crate::paquetes::abrir(ruta) {
                return fd;
            }
            if let Some(r) = crate::rutas::nueva(ruta) {
                let fd = crate::paquetes::abrir_suelto(r.as_ptr(), m);
                if fd.0 >= 0 || !HAY_ASSETS {
                    return fd;
                }
            }
        }
        crate::lector::abrir_en_assets(p, f, m)
    }
}
