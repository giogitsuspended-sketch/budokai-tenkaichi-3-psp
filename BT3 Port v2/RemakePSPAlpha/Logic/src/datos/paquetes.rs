//! The packs of `data/packs/cN.bin`: every file of a character in one (Scripts/pack_data.py makes them and explains the format). On the memory card, opening a
//! file costs far more than reading it, and a form opens 26: with the pack open they cost nothing.
//!
//! `mods::abrir` looks here before looking for the loose file; what it gives is a number of ours (`VIRTUAL`), which `mover`, `leer` and `cerrar` know. What's
//! in a pack is remembered for as long as its place isn't needed, but only the last ones used stay open (`QUEDAN`): the console allows 10 open files in the
//! whole program and the sound of a fight has 7. Several threads read (the main one and the one of lector.rs), so each access is under a semaphore.
//! Written by Claude at the user's request.

use core::ffi::c_void;
use core::mem::MaybeUninit;
use psp::sys::{self, IoOpenFlags, IoWhence, SceUid};

/// Characters with their pack open at once: the two that fight, the forms read ahead, their partners in a technique.
const PACKS: usize = 10;
/// Files in a pack and files open at once. The original disc has 47 at most; a modified one with eight outfits, 55. It's DENTRO of Scripts/pack_data.py and
/// EN_PERSONAJE of MenuPSP/Logic/psp/paquete.c: a pack with more is not read at all, and its character isn't seen.
const DENTRO: usize = 64;
const ABIERTOS: usize = 24;
/// Packs that stay open with nobody reading them. With one per character that had appeared, the first transformation reached the limit of 10 files and nothing
/// else could be opened: neither effects nor the model of the rival.
const QUEDAN: usize = 2;
/// Added to the character: the pack of its light effects (`mods/Rendimiento/packs/cN.bin`, Scripts/efectos_rendimiento/empaquetar_ligeros.py). One by one they
/// were a thousand files in a folder, and opening the seven of a form took close to a second.
const LIGERO: i32 = 1000;
/// The pack of the common files that a change of form reads (`data/packs/comunes.bin`).
const COMUNES: i32 = 3000;
/// Above the numbers of lector.rs.
const VIRTUAL: i32 = 0x5000_0000;
const NO_EXISTE: SceUid = SceUid(0x8001_0002u32 as i32);

#[derive(Clone, Copy)]
struct Pack {
    /// The character, or -1.
    chara: i32,
    /// -1: this character has no pack.
    fd: i32,
    /// Where the next read of `fd` is, for not moving it if it's already there.
    pos: u32,
    usos: u32,
    reloj: u32,
    n: usize,
    /// (sum of the name, where, size)
    t: [(u32, u32, u32); DENTRO],
}

#[derive(Clone, Copy)]
struct Archivo {
    /// The place of its pack, or `PACKS`: free.
    pack: usize,
    desde: u32,
    tam: u32,
    pos: u32,
}

static mut P: [Pack; PACKS] = [Pack { chara: -1, fd: -1, pos: 0, usos: 0, reloj: 0, n: 0, t: [(0, 0, 0); DENTRO] }; PACKS];
static mut A: [Archivo; ABIERTOS] = [Archivo { pack: PACKS, desde: 0, tam: 0, pos: 0 }; ABIERTOS];
static mut HAY: bool = false;
static mut SEMAFORO: i32 = -1;
static mut RELOJ: u32 = 0;

/// At the start, in the main thread, before opening anything.
pub unsafe fn iniciar() -> bool {
    unsafe {
        let mut s: sys::SceIoStat = MaybeUninit::zeroed().assume_init();
        HAY = [&b"data/packs\0"[..], b"mods/Rendimiento/packs\0"].iter().any(|c| sys::sceIoGetstat(c.as_ptr(), &mut s) >= 0);
        if HAY {
            SEMAFORO = sys::sceKernelCreateSema(b"packs\0".as_ptr(), 0, 1, 1, core::ptr::null_mut()).0;
        }
        HAY
    }
}

/// Runs `f` alone.
unsafe fn a_solas<T>(f: impl FnOnce() -> T) -> T {
    unsafe {
        let s = SEMAFORO;
        if s >= 0 {
            sys::sceKernelWaitSema(SceUid(s), 1, core::ptr::null_mut());
        }
        let x = f();
        if s >= 0 {
            sys::sceKernelSignalSema(SceUid(s), 1);
        }
        x
    }
}

/// FNV-1a, whatever the case.
fn suma(n: &[u8]) -> u32 {
    n.iter().fold(0x811C_9DC5, |h, c| (h ^ c.to_ascii_lowercase() as u32).wrapping_mul(0x0100_0193))
}

/// `assets/c12_n0.bin` -> (12, `c12_n0.bin`).
fn de_personaje(ruta: &[u8]) -> Option<(i32, &[u8])> {
    let n = ruta.strip_prefix(b"assets/")?;
    let d = n.iter().skip(1).take_while(|c| c.is_ascii_digit()).count();
    if n.first() != Some(&b'c') || !(1..=4).contains(&d) || n.get(1 + d) != Some(&b'_') || n.contains(&b'/') {
        return None;
    }
    Some((n[1..1 + d].iter().fold(0, |x, c| x * 10 + (c - b'0') as i32), n))
}

/// `data/packs/c12.bin` and a 0, or the one of `LIGERO` and `COMUNES`.
fn ruta(chara: i32) -> [u8; 40] {
    let mut r = [0u8; 40];
    if chara == COMUNES {
        r[..22].copy_from_slice(b"data/packs/comunes.bin");
        return r;
    }
    let (en, chara) = if chara >= LIGERO { (&b"mods/Rendimiento/packs/c"[..], chara - LIGERO) } else { (&b"data/packs/c"[..], chara) };
    let mut d = [0u8; 24];
    let mut k = 0;
    for b in en.iter().chain(crate::registro::num(chara as i64, &mut d)).chain(b".bin") {
        r[k] = *b;
        k += 1;
    }
    r
}

/// Closes the packs nobody is reading, the ones used the longest ago first, until only `quedan` stay open. True if it closed any.
unsafe fn cerrar_ociosos(ps: &mut [Pack; PACKS], quedan: usize) -> bool {
    let mut alguno = false;
    while ps.iter().filter(|p| p.fd >= 0).count() > quedan {
        let Some(p) = ps.iter_mut().filter(|p| p.fd >= 0 && p.usos == 0).min_by_key(|p| p.reloj) else { break };
        unsafe { sys::sceIoClose(SceUid(p.fd)) };
        (p.fd, p.pos) = (-1, 0);
        alguno = true;
    }
    alguno
}

/// sceIoOpen of the pack of `chara`, making room for it.
unsafe fn abrir_fd(ps: &mut [Pack; PACKS], chara: i32) -> SceUid {
    unsafe {
        cerrar_ociosos(ps, QUEDAN - 1);
        let fd = sys::sceIoOpen(ruta(chara).as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 >= 0 || fd.0 == NO_EXISTE.0 || !cerrar_ociosos(ps, 0) {
            return fd;
        }
        sys::sceIoOpen(ruta(chara).as_ptr(), IoOpenFlags::RD_ONLY, 0)
    }
}

/// sceIoOpen of a loose file, for reading. If it fails and not because it doesn't exist (too many open), once more without the packs nobody is reading.
pub unsafe fn abrir_suelto(p: *const u8, m: i32) -> SceUid {
    unsafe {
        let fd = sys::sceIoOpen(p, IoOpenFlags::RD_ONLY, m);
        if fd.0 >= 0 || fd.0 == NO_EXISTE.0 || !HAY || !a_solas(|| cerrar_ociosos(&mut *(&raw mut P), 0)) {
            return fd;
        }
        sys::sceIoOpen(p, IoOpenFlags::RD_ONLY, m)
    }
}

/// Opens the pack of `chara` in the place `k` and reads what's in it. It's left as "has no pack" if there isn't one or it's no good. Err: it couldn't be opened
/// now; nothing is remembered, and the next time it's tried again.
unsafe fn abrir_pack(ps: &mut [Pack; PACKS], k: usize, chara: i32) -> Result<(), SceUid> {
    unsafe {
        if ps[k].fd >= 0 {
            sys::sceIoClose(SceUid(ps[k].fd));
        }
        (ps[k].chara, ps[k].fd, ps[k].n, ps[k].usos) = (-1, -1, 0, 0);
        let fd = abrir_fd(ps, chara);
        if fd.0 < 0 && fd.0 != NO_EXISTE.0 {
            return Err(fd);
        }
        let p = &mut ps[k];
        p.chara = chara;
        if fd.0 < 0 {
            return Ok(());
        }
        #[repr(C, align(64))]
        struct Cabeza([u8; 16 + 40 * DENTRO]);
        let mut c = Cabeza([0; 16 + 40 * DENTRO]);
        let l = sys::sceIoRead(fd, c.0.as_mut_ptr() as *mut c_void, c.0.len() as u32).max(0) as usize;
        let u = |o: usize| u32::from_le_bytes([c.0[o], c.0[o + 1], c.0[o + 2], c.0[o + 3]]);
        let n = u(8) as usize;
        if c.0[..4] != *b"BTPK" || u(4) != 1 || n > DENTRO || l < 16 + 40 * n {
            crate::registro::linea(&[b"packs: this one is no good: ", &ruta(chara)[..20]]);
            sys::sceIoClose(fd);
            return Ok(());
        }
        for (i, t) in p.t[..n].iter_mut().enumerate() {
            let o = 16 + 40 * i;
            let nombre = &c.0[o..o + 32];
            *t = (suma(&nombre[..nombre.iter().position(|&x| x == 0).unwrap_or(32)]), u(o + 32), u(o + 36));
        }
        (p.fd, p.n, p.pos) = (fd.0, n, l as u32);
        Ok(())
    }
}

/// The file `ruta` (`assets/cN_...`) if its character has a pack: with it the pack is the only place where it can be. None: look for it loose.
pub unsafe fn abrir(ruta: &[u8]) -> Option<SceUid> {
    unsafe {
        if !HAY {
            return None;
        }
        if let Some((chara, nombre)) = de_personaje(ruta) {
            return abrir_en(chara, nombre);
        }
        // the common ones are also loose: if they aren't in the pack, nothing is lost
        let nombre = ruta.strip_prefix(b"assets/").filter(|n| SUYOS.contains(n))?;
        abrir_en(COMUNES, nombre).filter(|fd| fd.0 >= 0)
    }
}

/// What `comunes.bin` has (Scripts/pack_data.py): the common files of lector.rs.
const SUYOS: [&[u8]; 8] = [b"comun_ataques.bin", b"comun_vida.bin", b"escenarios_lugar.bin", b"cadenas.bin", b"labios.bin", b"formas.bin", b"brillos.bin",
    b"casillas.bin"];

/// The light version of the file `ruta`, if it's in the pack of its character.
pub unsafe fn abrir_ligero(ruta: &[u8]) -> Option<SceUid> {
    unsafe {
        if !HAY {
            return None;
        }
        let (chara, nombre) = de_personaje(ruta)?;
        abrir_en(chara + LIGERO, nombre).filter(|fd| fd.0 >= 0)
    }
}

/// `nombre` in the pack `chara`. None: there is no such pack.
unsafe fn abrir_en(chara: i32, nombre: &[u8]) -> Option<SceUid> {
    unsafe {
        a_solas(|| {
            let ps = &mut *(&raw mut P);
            let k = match ps.iter().position(|p| p.chara == chara) {
                Some(k) => k,
                None => {
                    // the one that has gone unused the longest
                    let k = (0..PACKS).filter(|&k| ps[k].usos == 0).min_by_key(|&k| (ps[k].chara >= 0, ps[k].reloj))?;
                    if let Err(e) = abrir_pack(ps, k, chara) {
                        return Some(e);
                    }
                    k
                }
            };
            RELOJ = RELOJ.wrapping_add(1);
            ps[k].reloj = RELOJ;
            if ps[k].fd < 0 && ps[k].n > 0 {
                // closed to leave room for others, or the card stopped answering
                ps[k].fd = abrir_fd(ps, chara).0;
                ps[k].pos = 0;
                if ps[k].fd < 0 {
                    return Some(SceUid(ps[k].fd));
                }
            }
            if ps[k].fd < 0 {
                return None;
            }
            let s = suma(nombre);
            let Some(&(_, desde, tam)) = ps[k].t[..ps[k].n].iter().find(|t| t.0 == s) else { return Some(NO_EXISTE) };
            let i = (*(&raw const A)).iter().position(|a| a.pack == PACKS)?;
            (*(&raw mut A))[i] = Archivo { pack: k, desde, tam, pos: 0 };
            ps[k].usos += 1;
            Some(SceUid(VIRTUAL + i as i32))
        })
    }
}

fn nuestro(fd: SceUid) -> Option<usize> {
    let i = fd.0.checked_sub(VIRTUAL).filter(|&i| i >= 0)? as usize;
    (i < ABIERTOS && unsafe { (*(&raw const A))[i].pack } < PACKS).then_some(i)
}

/// sceIoRead.
pub unsafe fn leer(fd: SceUid, d: *mut c_void, n: u32) -> i32 {
    unsafe {
        let Some(i) = nuestro(fd) else { return sys::sceIoRead(fd, d, n) };
        a_solas(|| {
            let a = &mut (&mut *(&raw mut A))[i];
            let p = &mut (&mut *(&raw mut P))[a.pack];
            let (k, sitio) = (n.min(a.tam - a.pos), a.desde + a.pos);
            let mut l = -1;
            // if the card doesn't answer (the console has been asleep), once more with the pack open again
            for vez in 0..2 {
                if vez == 1 {
                    sys::sceIoClose(SceUid(p.fd));
                    p.fd = sys::sceIoOpen(ruta(p.chara).as_ptr(), IoOpenFlags::RD_ONLY, 0).0;
                    p.pos = 0;
                }
                if p.pos != sitio && sys::sceIoLseek32(SceUid(p.fd), sitio as i32, IoWhence::Set) != sitio as i32 {
                    p.pos = u32::MAX;
                    continue;
                }
                l = sys::sceIoRead(SceUid(p.fd), d, k);
                if l >= 0 {
                    p.pos = sitio + l as u32;
                    a.pos += l as u32;
                    break;
                }
                p.pos = u32::MAX;
            }
            l
        })
    }
}

/// sceIoLseek32.
pub unsafe fn mover(fd: SceUid, pos: i32, w: IoWhence) -> i32 {
    unsafe {
        let Some(i) = nuestro(fd) else { return sys::sceIoLseek32(fd, pos, w) };
        let a = &mut (&mut *(&raw mut A))[i];
        let de = match w {
            IoWhence::Set => 0,
            IoWhence::Cur => a.pos,
            IoWhence::End => a.tam,
        };
        a.pos = (de as i32).saturating_add(pos).clamp(0, a.tam as i32) as u32;
        a.pos as i32
    }
}

/// sceIoClose.
pub unsafe fn cerrar(fd: SceUid) -> i32 {
    unsafe {
        let Some(i) = nuestro(fd) else { return sys::sceIoClose(fd) };
        a_solas(|| {
            let a = &mut (&mut *(&raw mut A))[i];
            (*(&raw mut P))[a.pack].usos -= 1;
            a.pack = PACKS;
        });
        0
    }
}
