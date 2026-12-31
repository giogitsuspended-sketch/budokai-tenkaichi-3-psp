//! El dibujo de `menu_batalla.rs`: BtlMenu_Draw y sus piezas (src/battle/hud_0_b.c) y la lista de técnicas (BtlText_DrawList y
//! BtlText_DrawScrollBar, src/battle/btl_seq.c), centrados en la pantalla de 512 × 448. También guarda las listas de los dos lados
//! (`assets/listas.bin`).

use crate::Stats;
use crate::letra::{Estilo, Letra, Pegado, SY};
use crate::letra_ge::sprite;
use crate::menu_batalla::{A_LA_VISTA, Fase, MenuBatalla, lineas};
use crate::texpack::Paquete;
use core::ffi::c_void;
use psp::sys::{self, GuState, IoOpenFlags, IoWhence};

const C: Pegado = Pegado::Centro;
const BLANCO: u32 = 0xFFFF_FFFF;
/// Paletas de las páginas de la lista (0x26 + página).
const PALETAS: usize = 0x26;

/// Una lista de técnicas entera: la mayor ocupa 3932 bytes.
const TAM_LISTA: usize = 4096;
static mut LISTAS: [[u8; TAM_LISTA]; 2] = [[0; TAM_LISTA]; 2];
static mut LARGOS: [(u32, usize); 2] = [(u32::MAX, 0); 2];
/// Whose list each side has to show: it's read when someone looks at it (`lista`), not in the middle of a transformation.
static mut QUIERE: [u32; 2] = [u32::MAX; 2];

/// The list of the side `lado` will be the one of `chara`.
pub unsafe fn cargar_lista(lado: usize, chara: u32) {
    unsafe { QUIERE[lado & 1] = chara };
}

/// Lee la lista de técnicas de `chara` para el lado `lado`, si no es la que ya está.
unsafe fn leer_lista(lado: usize, chara: u32) {
    unsafe {
        let (cual, largo) = &mut (*(&raw mut LARGOS))[lado & 1];
        if *cual == chara {
            return;
        }
        (*cual, *largo) = (chara, 0);
        let fd = crate::lector::abrir(b"assets/listas.bin\0".as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return;
        }
        let mut c = [0u8; 8];
        let leer = |en: i32, b: &mut [u8]| {
            crate::lector::mover(fd, en, IoWhence::Set);
            crate::lector::leer(fd, b.as_mut_ptr() as *mut c_void, b.len() as u32) == b.len() as i32
        };
        let u = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        if leer(0, &mut c) && &c[..4] == b"LIST" && chara < u(&c[4..]) && leer(8 + 4 * chara as i32, &mut c) {
            let (a, z) = (u(&c), u(&c[4..]));
            let n = z.saturating_sub(a) as usize;
            if n <= TAM_LISTA && leer(a as i32, &mut (&mut (*(&raw mut LISTAS))[lado & 1])[..n]) {
                *largo = n;
            }
        }
        crate::lector::cerrar(fd);
    }
}

/// La lista del lado `lado`; vacía sin el archivo.
pub fn lista(lado: usize) -> &'static str {
    unsafe {
        if QUIERE[lado & 1] != u32::MAX {
            leer_lista(lado, QUIERE[lado & 1]);
        }
        let n = (*(&raw const LARGOS))[lado & 1].1;
        core::str::from_utf8(&(&(*(&raw const LISTAS))[lado & 1])[..n]).unwrap_or("")
    }
}

/// BtlMenu_PutMirrored: la textura reflejada alrededor del centro; `medias`, solo a los lados y al doble de tamaño.
unsafe fn espejo(tex: &Paquete, r: [i32; 4], img: usize, pal: usize, medias: bool, st: &mut Stats) {
    let [x0, y0, x1, y1] = r;
    let (w, h) = ((x1 - x0) / 2, (y1 - y0) / 2);
    let (cx, cy) = (x0 + w, y0 + h);
    unsafe {
        if medias {
            for s in [-1, 1] {
                sprite(tex, img, pal, C, [cx + s * w, cy - h, cx, cy + h], [0, 0, w * 2, h * 2], BLANCO, st);
            }
        } else {
            for (sx, sy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                sprite(tex, img, pal, C, [cx + sx * w, cy + sy * h, cx, cy], [0, 0, w, h], BLANCO, st);
            }
        }
    }
}

/// BtlText_DrawPart: la entrada `img` entera, a su tamaño; con `h` negativo, boca abajo.
unsafe fn parte(tex: &Paquete, x: i32, y: i32, w: i32, h: i32, img: usize, st: &mut Stats) {
    unsafe { sprite(tex, img, img, C, [x, y, x + w, y + h], [0, 0, w, h.abs()], BLANCO, st) }
}

unsafe fn recorte(r: [i32; 4]) {
    let x = |x: i32| (C.x(x as f32) as i32).clamp(0, 480);
    let y = |y: i32| ((y as f32 * SY) as i32).clamp(0, 272);
    unsafe { sys::sceGuScissor(x(r[0]), y(r[1]), x(r[2]) + 1, y(r[3]) + 1) };
}

/// PauseMenu_Draw. `texto`: la lista del luchador que ha parado el combate.
pub unsafe fn dibujar(m: &MenuBatalla, l: &Letra, tex: &Paquete, texto: &str, st: &mut Stats) {
    let Some((k, menu)) = m.a_la_vista(l) else { return };
    let es_lista = MenuBatalla::es_lista(l, k);
    unsafe {
        crate::aviso_boton::preparar();
        if menu.fase != Fase::Activo {
            let (mut w, mut h) = (menu.w as i32, menu.h as i32);
            if w < 4 && h >= 4 {
                w = 4;
            }
            if h < 4 && w >= 4 {
                h = 4;
            }
            let (x, y) = ((512 - w) >> 1, (448 - h) >> 1);
            espejo(tex, [x, y, x + w, y + h], 1 + es_lista as usize, 1 + es_lista as usize, false, st);
        } else {
            let (w, h) = MenuBatalla::medida(l, Some(k));
            let (x, y) = ((512 - w) >> 1, (448 - h) >> 1);
            let (px, py) = MenuBatalla::margen(l, k);
            if es_lista {
                caja_lista(m, tex, [x, y, w, h], st);
                lista_ge(m, l, tex, texto, [x + px, y + 0x3E, x - px + w, y + 0x102], true, st);
                lista_ge(m, l, tex, texto, [x + px, y + 0x11B, x - px + w, y - py + h], false, st);
                barra(m, tex, x - px + w, y + 0x3E, y + 0x100, st);
            } else {
                espejo(tex, [x, y, x + w, y + h], 1, 1, false, st);
                opciones(m, l, tex, k, menu.cursor as usize, x + w / 2, y + py, st);
            }
        }
        sys::sceGuDisable(GuState::Texture2D);
    }
}

/// BtlText_DrawEntryName: el nombre de la entrada `n` de la lista de `lado`, pegado a su lado.
pub unsafe fn nombre(l: &Letra, tex: &Paquete, lado: usize, (n, x, y, alfa): (usize, i32, i32, f32), st: &mut Stats) {
    let Some(s) = crate::menu_batalla::nombre(lista(lado), n) else { return };
    const ESC: (f32, f32) = (0.95 * 0.9, 0.9);
    let e = Estilo { esc: ESC, sep: 0, color: [0xFF, 0xFF, 0xFF, (alfa * 128.0) as u8], sombra: [0x20, 0x20, 0xFF, (alfa * 64.0) as u8] };
    let (en, x) = if lado == 0 { (Pegado::Izquierda, x) } else { (Pegado::Derecha, x - l.ancho(s, ESC.0)) };
    unsafe {
        crate::aviso_boton::preparar();
        l.escribir(tex, en, x, y, &e, s, 0, st);
        sys::sceGuDisable(GuState::Texture2D);
    }
}

/// Los títulos y los textos de un menú (BtlMenu_Draw).
#[allow(clippy::too_many_arguments)]
unsafe fn opciones(m: &MenuBatalla, l: &Letra, tex: &Paquete, k: u8, cursor: usize, cx: i32, y: i32, st: &mut Stats) {
    let mut fila = y + 0x2A;
    for (i, o) in MenuBatalla::opciones(l, k).enumerate() {
        unsafe {
            if o.texto < 0 {
                let v = !(o.texto as i32) * 0x20;
                sprite(tex, 0, 0, C, [cx - 0x80, y + 0xE - 0x10, cx + 0x80, y + 0xE + 0x10], [0, v, 0x100, v + 0x20], BLANCO, st);
            } else {
                let color = if i == cursor { [0xF4, 0xFF, 0x3F, 0x80] } else { [0x89, 0xC3, 0xE5, 0x80] };
                let e = Estilo { esc: (1.0, 1.0), sep: 0, color, sombra: [0, 0, 0, 0x40] };
                let s = l.texto(o.texto as usize);
                l.escribir(tex, C, 0x100 - l.ancho(s, 1.0) / 2, fila, &e, s, m.reloj, st);
                fila += 0x1C;
            }
        }
    }
}

/// Los marcos, las pestañas y la barra de la página de la lista (BtlMenu_Draw).
unsafe fn caja_lista(m: &MenuBatalla, tex: &Paquete, [x, y, w, h]: [i32; 4], st: &mut Stats) {
    let x1 = x + w;
    let pestana = |p: i32, st: &mut Stats| {
        let a = x + p * 50 + 20;
        unsafe { espejo(tex, [a, y + 6, a + 50, y + 0x19], 3, PALETAS + p as usize, true, st) };
    };
    unsafe {
        espejo(tex, [x, y + 0x10C, x1, y + h], 2, 2, false, st);
        espejo(tex, [x, y, x1, y + 0x111], 2, 2, false, st);
        for p in (0..m.lista.paginas).rev() {
            pestana(p, st);
        }
        espejo(tex, [x + 4, y + 0x14, x1 - 3, y + 0x39], 4, PALETAS + m.lista.pagina as usize, false, st);
        pestana(m.lista.pagina, st);
    }
}

/// BtlText_DrawList: las entradas de la página (`entradas`), o el detalle de la elegida.
unsafe fn lista_ge(m: &MenuBatalla, l: &Letra, tex: &Paquete, texto: &str, r: [i32; 4], entradas: bool, st: &mut Stats) {
    let [x0, y0, x1, y1] = r;
    let blanco = Estilo { esc: (1.0, 1.0), sep: 0, color: [0xFF, 0xFF, 0xFF, 0x80], sombra: [0, 0x10, 0x10, 0x40] };
    let (mut pagina, mut n) = (-1, 0);
    let mut y = if entradas { y0 - m.lista.sube() * 28 } else { y0 };
    unsafe {
        recorte(if entradas { r } else { [x0, y0 - 7, x1, y1 + 7] });
        for li in lineas(texto) {
            match li.clase {
                b'$' => (pagina, n) = (li.numero(0).unwrap_or(-1), -1),
                b'*' => n += 1,
                _ => {}
            }
            if pagina != m.lista.pagina {
                continue;
            }
            let elegida = n == m.lista.cursor();
            // Font_FitScale en horizontal si no cabe; con el tope mide también dos de las cifras de delante, como el juego
            let cabe = |e: Estilo, medido: &str, tope: i32| Estilo { esc: (l.encaja(medido, tope), 1.0), ..e };
            match (li.clase, entradas) {
                (b'$', true) => {
                    sys::sceGuScissor(0, 0, 480, 272);
                    let e = Estilo { sombra: [0x56, 0x3D, 0x39, 0x80], ..blanco };
                    let pal = li.numero(0).unwrap_or(0).min(7) as usize;
                    parte(tex, x0, y0 - 0x28, 32, 0x20, 7 + pal, st);
                    l.escribir(tex, C, x0 + 0x1E, y0 - 0x22, &e, li.desde(1), m.reloj, st);
                    recorte(r);
                }
                (b'*', true) => {
                    if y0 < y + 0x20 && y < y1 {
                        let w = l.alto * 20 - 2;
                        parte(tex, x0 - 1, y, w, 0x1F, 0x10 + elegida as usize, st);
                        let [a, b, c] = [0, 1, 2].map(|i| li.numero(i).unwrap_or(0) as usize);
                        for (si, dx, img) in [(a, 0x35, 0x13), (b, 0x20, 0x1C + b), (c, 0x20, 0x13 + c)] {
                            if si > 0 {
                                parte(tex, x1 - dx, y - 5, 32, 0x1F, img, st);
                            }
                        }
                        let (color, sombra) = if elegida {
                            ([255, 247, 15, 0x80], [28, 32, 21, 0x40])
                        } else {
                            ([255, 255, 255, 0x80], [32, 43, 94, 0x40])
                        };
                        let e = cabe(Estilo { color, sombra, ..blanco }, li.desde(1), x1 - x0 - 0x44);
                        l.escribir(tex, C, x0 + 0xF, y + 3, &e, li.desde(3), m.reloj, st);
                    }
                    y += 0x1C;
                }
                (b'%', false) if elegida => {
                    let (color, sombra) = match li.numero(0) {
                        Some(0) => ([170, 215, 255, 0x80], [43, 54, 64, 0x40]),
                        Some(1) => ([239, 89, 89, 0x80], [64, 17, 0, 0x40]),
                        _ => continue,
                    };
                    let e = cabe(Estilo { color, sombra, ..blanco }, li.desde(1), x1 - x0 - 0x1E);
                    l.escribir(tex, C, x0 + 0xF, y + 3, &e, li.desde(1), m.reloj, st);
                    y += 0x1C;
                }
                (b'#', false) if elegida => {
                    l.escribir(tex, C, x0 + 0xF, y, &blanco, li.resto, m.reloj, st);
                    y += 0x1C;
                }
                _ => {}
            }
        }
        sys::sceGuScissor(0, 0, 480, 272);
    }
}

/// BtlText_DrawScrollBar.
unsafe fn barra(m: &MenuBatalla, tex: &Paquete, x: i32, y0: i32, y1: i32, st: &mut Stats) {
    let h = y1 - y0;
    unsafe {
        parte(tex, x, y0, 9, h - h / 2, 5, st);
        parte(tex, x, y1, 9, -(h / 2), 5, st);
        let (mut a, mut b) = (y0 + 2, y1 - 2);
        let n = m.lista.cuantas();
        if A_LA_VISTA < n {
            let unidad = (b - a) as f32 / (n - 1 + 7) as f32;
            a += (m.lista.cursor() as f32 * unidad) as i32;
            b = a + (unidad * A_LA_VISTA as f32) as i32;
        }
        let h = b - a;
        parte(tex, x + 2, a - 0x1B, 5, h - h / 2 + 0x1B, 6, st);
        parte(tex, x + 2, b + 0x1B, 5, -(h / 2 + 0x1B), 6, st);
    }
}
