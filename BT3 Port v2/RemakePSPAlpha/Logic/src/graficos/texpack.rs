//! Paquetes de texturas "BT3T" (Scripts/extraccion/export_psp_interfaz.py): una entrada por entrada del paquete del
//! juego, con su imagen (índices de 4 u 8 bits, lineales) y su paleta RGBA ya pasada a 0..255 de alfa.
//! Como en el juego, una imagen se puede dibujar con la paleta de otra entrada (HudRes_UploadTex: `tex + sub`;
//! EftVram_AddImage + EftVram_AddClut del aura).
//! Versión 2 (solo e<NN>_mapa_tex.bin, export_psp_mapa.py): además, mipmaps por entrada (no son del juego; regla en
//! Scripts/extraccion/mipmaps_psp.py). Cabecera +12 = tabla de mipmaps: por entrada u32 niveles extra (0..7) y 7 x u32
//! desplazamiento de cada nivel.

use core::ffi::c_void;
use psp::sys::{self, ClutPixelFormat, IoOpenFlags, MipmapLevel, TexturePixelFormat};

pub struct Paquete {
    base: *const u8,
    len: usize,
    pub n: usize,
    /// desplazamiento de la tabla de mipmaps (versión 2); 0 = sin mipmaps (versión 1)
    tabla_mips: usize,
}

pub const MAX_MIPS: usize = 7;

#[derive(Clone, Copy)]
pub struct Entrada {
    pub w: i32,
    pub h: i32,
    pub bits: u8,
    /// imagen reordenada para el GE (texpack::swizzlear)
    pub swz: bool,
    /// ancho del búfer de la imagen en texeles (el paso entre filas): `w`, o el de 16 bytes si el exportador rellenó
    /// las filas más estrechas (bit FILA16 del byte +5)
    pub tbw: i32,
    pub colores: u16,
    pix: u32,
    pal: u32,
    /// niveles de mipmap además del 0 y el desplazamiento de cada uno
    pub mips: u8,
    mip: [u32; MAX_MIPS],
}

/// Niveles extra y desplazamientos de la entrada `i` (versión 2) o (0, ceros).
fn mips_de(b: &[u8], tabla: usize, i: usize) -> (usize, [u32; MAX_MIPS]) {
    let mut m = [0u32; MAX_MIPS];
    if tabla == 0 {
        return (0, m);
    }
    let o = tabla + i * 32;
    let n = (rd32(b, o) as usize).min(MAX_MIPS);
    for (k, x) in m.iter_mut().enumerate().take(n) {
        *x = rd32(b, o + 4 + 4 * k);
    }
    (n, m)
}

/// ¿Se puede reordenar para el GE una imagen de w x h a `bits` bits? (fila múltiplo de 16 bytes, alto de 8, fila
/// <= 512 bytes: la banda de `swizzlear`)
fn reordenable(w: usize, h: usize, bits: usize) -> bool {
    let fila = w * bits / 8;
    fila % 16 == 0 && h % 8 == 0 && fila <= 512 && fila > 0 && h > 0
}

fn tabla_de(b: &[u8]) -> usize {
    if rd32(b, 4) == 2 { rd32(b, 12) as usize } else { 0 }
}

fn rd16(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn rd32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

/// Lee `ruta` (terminada en 0) en `buf` y comprueba la cabecera y que cada imagen y paleta caben en lo leído (el GE
/// leería memoria cualquiera con un desplazamiento malo). None si falta o no es válido.
pub unsafe fn cargar(ruta: &[u8], buf: &mut [u8]) -> Option<Paquete> {
    unsafe {
        let fd = crate::lector::abrir(ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return None;
        }
        let leidos = crate::lector::leer(fd, buf.as_mut_ptr() as *mut c_void, buf.len() as u32);
        crate::lector::cerrar(fd);
        preparar(buf, leidos.max(0) as usize)
    }
}

/// `cargar` del archivo `k` del mapa, ya abierto (datos/lector_esc.rs).
pub unsafe fn cargar_mapa(k: usize, buf: &mut [u8]) -> Option<Paquete> {
    unsafe {
        let leidos = crate::lector_esc::leer(k, buf);
        preparar(buf, leidos)
    }
}

unsafe fn preparar(buf: &mut [u8], leidos: usize) -> Option<Paquete> {
    unsafe {
        if leidos < 16 {
            return None;
        }
        if desde_memoria(&buf[..leidos]).is_some() {
            swizzlear(&mut buf[..leidos]);
        }
        let p = desde_memoria(&buf[..leidos]);
        sys::sceKernelDcacheWritebackAll();
        p
    }
}

/// Byte libre de la cabecera de cada entrada (+5, tras `bits`): bit 0 = imagen ya reordenada por `swizzlear`.
const SWZ: usize = 5;
/// Bit 1 del byte +5 (lo pone el exportador, export_psp_interfaz.paquete): cada fila de la imagen ocupa 16 bytes
/// aunque la imagen sea más estrecha (16 x 16 a 4 bits = 8 bytes). El GE lee las filas de una textura de 16 en 16
/// bytes como mínimo; con el ancho de la imagen como paso, una hoja estrecha se ve aplastada y con lo que sigue en
/// memoria (paleta e imagen siguiente) en lugar de sus filas de abajo.
const FILA16: u8 = 2;

/// Paso entre filas en texeles de una imagen de `w` texeles a `bits` bits con el byte +5 `marca`.
fn ancho_bufer(w: usize, bits: usize, marca: u8) -> usize {
    if marca & FILA16 != 0 && bits > 0 { w.max(128 / bits) } else { w }
}

/// Reordena en su sitio las imágenes de un paquete BT3T ya comprobado (desde_memoria) al formato "swizzled" del GE:
/// bloques de 16 bytes x 8 filas seguidos. Es como lee la caché de texturas del GE, que así muestrea mucho más
/// rápido (importa con cuadros grandes y transparentes como las partículas de la carga y el aura); la imagen que se
/// ve es la misma. Solo si cada fila mide un múltiplo de 16 bytes y la altura de 8 filas; las demás se quedan
/// lineales. Marca cada imagen hecha (byte +5) para no reordenarla dos veces. Llamar antes del Dcache writeback.
pub fn swizzlear(buf: &mut [u8]) {
    let n = rd32(buf, 8) as usize;
    let tabla = tabla_de(buf);
    let mut hechas = [0u32; 64];
    let mut nh = 0;
    for i in 0..n {
        let o = 16 + i * 16;
        let (w, h, bits) = (rd16(buf, o) as usize, rd16(buf, o + 2) as usize, buf[o + 4] as usize);
        let pix = rd32(buf, o + 8);
        if pix == 0 || buf[o + SWZ] & 1 != 0 || buf[o + SWZ] & FILA16 != 0 || !reordenable(w, h, bits) || hechas[..nh].contains(&pix) {
            continue;
        }
        // el nivel 0 y sus mipmaps (desde_memoria comprobó que todos se pueden reordenar: el modo del GE es uno solo)
        let (nm, mip) = mips_de(buf, tabla, i);
        reordenar(buf, pix as usize, w * bits / 8, h);
        for k in 1..=nm {
            reordenar(buf, mip[k - 1] as usize, (w >> k) * bits / 8, h >> k);
        }
        buf[o + SWZ] |= 1;
        if nh < hechas.len() {
            hechas[nh] = pix;
            nh += 1;
        }
    }
}

/// Una imagen lineal de `fila` bytes x `h` filas en `ini` → bloques de 16 bytes x 8 filas.
pub fn reordenar(buf: &mut [u8], ini: usize, fila: usize, h: usize) {
    // banda de 8 filas de la imagen más ancha posible (512 px a 8 bits)
    let mut banda = [0u8; 512 * 8];
    for by in 0..h / 8 {
        let ini = ini + by * fila * 8;
        let trozo = &mut buf[ini..ini + fila * 8];
        banda[..fila * 8].copy_from_slice(trozo);
        for bx in 0..fila / 16 {
            for j in 0..8 {
                let src = j * fila + bx * 16;
                let dst = bx * 128 + j * 16;
                trozo[dst..dst + 16].copy_from_slice(&banda[src..src + 16]);
            }
        }
    }
}

/// Un paquete BT3T que ya está en memoria (p. ej. dentro de un `c<pers>_carga.bin`), con las mismas comprobaciones.
/// La memoria tiene que seguir viva y alineada a 16 mientras se use.
pub fn desde_memoria(buf: &[u8]) -> Option<Paquete> {
    {
        if buf.len() < 16 || &buf[0..4] != b"BT3T" || !(rd32(buf, 4) == 1 || rd32(buf, 4) == 2)
            || buf.as_ptr() as usize % 16 != 0 {
            return None;
        }
        let len = buf.len();
        let n = rd32(buf, 8) as usize;
        if n > 96 || 16 + n * 16 > len {
            return None;
        }
        let tabla = tabla_de(buf);
        if rd32(buf, 4) == 2 && (tabla < 16 + n * 16 || tabla.saturating_add(n * 32) > len) {
            return None;
        }
        // mipmaps: cada nivel dentro de lo leído, alineado a 16 y reordenable como el nivel 0
        for i in 0..n {
            let o = 16 + i * 16;
            let (w, h, bits, pix) = (rd16(buf, o) as usize, rd16(buf, o + 2) as usize, buf[o + 4] as usize, rd32(buf, o + 8));
            let nm = if tabla == 0 { 0 } else { rd32(buf, tabla + i * 32) as usize };
            if nm == 0 {
                continue;
            }
            if nm > MAX_MIPS || pix == 0 || !reordenable(w, h, bits) {
                return None;
            }
            let (_, mip) = mips_de(buf, tabla, i);
            for k in 1..=nm {
                let (wk, hk, off) = (w >> k, h >> k, mip[k - 1] as usize);
                if wk < 8 || hk < 8 || !reordenable(wk, hk, bits) || off % 16 != 0
                    || off.saturating_add(wk * hk * bits / 8) > len {
                    return None;
                }
            }
        }
        for i in 0..n {
            let o = 16 + i * 16;
            let (w, h, bits, col) = (rd16(buf, o) as usize, rd16(buf, o + 2) as usize, buf[o + 4], rd16(buf, o + 6) as usize);
            let (pix, pal) = (rd32(buf, o + 8) as usize, rd32(buf, o + 12) as usize);
            let tbw = ancho_bufer(w, bits as usize, buf[o + SWZ]);
            if pix != 0 && (w > 512 || h > 512 || pix % 16 != 0 || pix + tbw * h * bits as usize / 8 > len) {
                return None;
            }
            if pal != 0 && (pal % 16 != 0 || pal + col * 4 > len || (col != 16 && col != 256)) {
                return None;
            }
        }
        Some(Paquete { base: buf.as_ptr(), len, n, tabla_mips: tabla })
    }
}

/// Los últimos paquetes comprobados: dirección, bytes, cuántas entradas, su tabla de mipmaps y con qué `DATOS`.
static mut VISTOS: [(usize, usize, usize, usize, u32); 64] = [(0, 0, 0, 0, 0); 64];
static DATOS: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(1);

/// Ha cambiado lo que hay en memoria: lo comprobado ya no vale. Lo llama emisor.rs al leer un archivo o cambiar las hojas de un especial.
pub fn olvidar() {
    DATOS.fetch_add(1, core::sync::atomic::Ordering::AcqRel);
}

/// `desde_memoria` recordando el resultado. Los efectos la llaman por cada emisor en cada cuadro, y repasaba las hasta 96 texturas del
/// paquete con sus mipmaps cada vez. Solo desde el hilo principal.
pub fn conocido(buf: &[u8]) -> Option<Paquete> {
    let (p, l) = (buf.as_ptr() as usize, buf.len());
    let ahora = DATOS.load(core::sync::atomic::Ordering::Acquire);
    let v = unsafe { &mut (&mut *(&raw mut VISTOS))[(p >> 4 ^ p >> 10) & 63] };
    if (v.0, v.1, v.4) == (p, l, ahora) {
        return Some(Paquete { base: buf.as_ptr(), len: l, n: v.2, tabla_mips: v.3 });
    }
    let q = desde_memoria(buf)?;
    *v = (p, l, q.n, q.tabla_mips, ahora);
    Some(q)
}

impl Paquete {
    fn bytes(&self) -> &[u8] {
        unsafe { core::slice::from_raw_parts(self.base, self.len) }
    }

    pub fn entrada(&self, i: usize) -> Option<Entrada> {
        if i >= self.n {
            return None;
        }
        let b = self.bytes();
        let o = 16 + i * 16;
        let (nm, mip) = mips_de(b, self.tabla_mips, i);
        Some(Entrada {
            mips: nm as u8,
            mip,
            w: rd16(b, o) as i32,
            h: rd16(b, o + 2) as i32,
            bits: b[o + 4],
            swz: b[o + SWZ] & 1 != 0,
            tbw: ancho_bufer(rd16(b, o) as usize, b[o + 4] as usize, b[o + SWZ]) as i32,
            colores: rd16(b, o + 6),
            pix: rd32(b, o + 8),
            pal: rd32(b, o + 12),
        })
    }

    /// El nivel `k` (0 = la imagen, 1.. = sus mipmaps) de la entrada `i`: bytes, ancho, alto y paso entre filas, en texeles.
    pub fn nivel(&self, i: usize, k: usize) -> Option<(&[u8], i32, i32, i32)> {
        let e = self.entrada(i)?;
        if e.pix == 0 || k > e.mips as usize {
            return None;
        }
        let (w, h) = (e.w >> k, e.h >> k);
        let (off, paso) = if k == 0 { (e.pix as usize, e.tbw) } else { (e.mip[k - 1] as usize, w) };
        let n = (paso * h) as usize * e.bits as usize / 8;
        Some((self.bytes().get(off..off + n)?, w, h, paso))
    }

    /// Pone en el GE la imagen de la entrada `img` con la paleta de la entrada `pal`. false si alguna falta.
    pub unsafe fn usar(&self, img: usize, pal: usize) -> bool {
        let (Some(e), Some(p)) = (self.entrada(img), self.entrada(pal)) else { return false };
        if e.pix == 0 || p.pal == 0 {
            return false;
        }
        // una paleta de 16 colores no vale para una imagen de 8 bits (leería fuera)
        if e.bits == 8 && p.colores != 256 {
            return false;
        }
        unsafe {
            sys::sceGuClutMode(ClutPixelFormat::Psm8888, 0, 0xff, 0);
            sys::sceGuClutLoad(p.colores as i32 / 8, self.base.add(p.pal as usize) as *const c_void);
            sys::sceGuTexMode(if e.bits == 8 { TexturePixelFormat::PsmT8 } else { TexturePixelFormat::PsmT4 },
                e.mips as i32, 0, e.swz as i32);
            sys::sceGuTexImage(MipmapLevel::None, e.w, e.h, e.tbw, self.base.add(e.pix as usize) as *const c_void);
            const NIVELES: [MipmapLevel; MAX_MIPS] = [MipmapLevel::Level1, MipmapLevel::Level2, MipmapLevel::Level3,
                MipmapLevel::Level4, MipmapLevel::Level5, MipmapLevel::Level6, MipmapLevel::Level7];
            for k in 1..=e.mips as usize {
                let (wk, hk) = (e.w >> k, e.h >> k);
                sys::sceGuTexImage(NIVELES[k - 1], wk, hk, wk, self.base.add(e.mip[k - 1] as usize) as *const c_void);
            }
            sys::sceGuTexFlush();
        }
        true
    }

    /// Los colores RGBA de la paleta de la entrada `i`; None si no tiene o no cabe.
    pub fn paleta(&self, i: usize) -> Option<&[u8]> {
        let p = self.entrada(i)?;
        if p.pal == 0 {
            return None;
        }
        self.bytes().get(p.pal as usize..p.pal as usize + p.colores as usize * 4)
    }

    /// ¿Todos los colores de la paleta de la entrada `i` tienen alfa 255? false si no tiene paleta o no cabe.
    pub fn paleta_opaca(&self, i: usize) -> bool {
        let Some(p) = self.entrada(i) else { return false };
        let (o, n) = (p.pal as usize, p.colores as usize);
        let b = self.bytes();
        if p.pal == 0 || n == 0 || o + n * 4 > b.len() {
            return false;
        }
        (0..n).all(|k| b[o + k * 4 + 3] == 0xff)
    }
}
