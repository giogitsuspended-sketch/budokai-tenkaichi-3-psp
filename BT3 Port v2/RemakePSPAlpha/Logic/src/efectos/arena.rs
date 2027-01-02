//! Sitio de los paquetes de efectos de la forma de un luchador, uno detrás de otro: primero el de la carga
//! (`c<N>_carga.bin`) y detrás los de las ranuras 0..4 (`c<N>_r<n>.bin`) y el de los ki blasts (`c<N>_kb.bin`). Cada forma
//! trae todos los suyos, así que basta con la mayor suma del plantel (c31: 745 152 bytes) y no la del mayor de cada tipo.
//!
//! El orden no importa para la seguridad: leer la carga deja libre lo de detrás (quien llama suelta antes sus conjuntos,
//! main.rs `soltar_tecnicas`) y las técnicas empiezan siempre tras la carga que haya. Un archivo que no quepa en lo que
//! queda no se carga (`emisor::cargar_ruta`: None y una línea en registro.txt) y su sitio sigue libre.
//!
//! Se usa por puntero: los archivos ya leídos son `&'static` a trozos del mismo búfer.

use crate::emisor::{self, Archivo};

/// Lo más que ocupan los paquetes de una forma si están todos (el mismo valor en Scripts/extraccion/limites_psp.py). Los tres especiales pasan
/// de uno en uno por el mismo sitio (`apartar`), así que se aparta menos (`medir`).
pub const ARENA_EFECTOS: usize = 736 * 1024;

/// Cuándo volver a pedir las hojas de un especial que no se han podido leer. La tarjeta puede fallar un momento (demasiados archivos abiertos, recién
/// despertada): antes, al tercer fallo seguido, en menos de una décima de segundo, no se volvían a pedir, y todos los especiales de ese lado hacían daño
/// sin verse hasta cambiar de forma o de pelea.
#[derive(Clone, Copy)]
pub struct Reintento {
    fallos: u8,
    espera: u8,
}

impl Reintento {
    pub const NUEVO: Reintento = Reintento { fallos: 0, espera: 0 };

    /// En cada paso de 60 Hz que hacen falta: si toca pedirlas.
    pub fn toca(&mut self) -> bool {
        let ya = self.espera == 0;
        self.espera = self.espera.saturating_sub(1);
        ya
    }

    /// Se han leído, o no: tras el primer fallo, otra vez enseguida; después, cada vez más tarde, hasta una por segundo.
    pub fn acaba(&mut self, bien: bool) {
        self.fallos = if bien { 0 } else { self.fallos.saturating_add(1) };
        self.espera = if self.fallos < 2 { 0 } else { (self.fallos - 1).min(6) * 10 };
    }
}

pub struct Arena {
    b: crate::a_medida::Bloque,
    /// Fin de la carga: donde empiezan las técnicas.
    fin_carga: usize,
    usado: usize,
}

impl Arena {
    pub const fn nueva() -> Arena {
        Arena { b: crate::a_medida::Bloque::VACIO, fin_carga: 0, usado: 0 }
    }
}

/// Sitio para `n` bytes entre todos. Antes de `leer_carga`; si hace falta otro bloque, lo que hubiera deja de valer. Con la memoria partida puede
/// no haber uno mayor: entonces se vuelve a pedir uno como el que había, que cabe en su hueco, y no uno más pequeño.
pub unsafe fn medir(a: *mut Arena, n: usize) {
    unsafe {
        if n > (*a).b.tam() {
            let antes = (*a).b.tam();
            if !(*a).b.asegurar(n.min(ARENA_EFECTOS), 256 * 1024) && (*a).b.tam() < antes {
                (*a).b.asegurar(antes, 0);
            }
            ((*a).usado, (*a).fin_carga) = (0, 0);
        }
    }
}

/// Lo que queda libre, hasta `tope` bytes.
unsafe fn hueco(a: *mut Arena, tope: usize) -> &'static mut [u8] {
    unsafe {
        if (*a).b.tam() == 0 {
            medir(a, ARENA_EFECTOS); // nadie la midió
        }
        let b = (*a).b.ver();
        let ini = (*a).usado.min(b.len());
        let fin = b.len().min(ini.saturating_add(tope));
        &mut b[ini..fin]
    }
}

/// Da por ocupado `n` (el siguiente archivo empieza en línea de caché: las hojas las lee el GE).
unsafe fn ocupar(a: *mut Arena, n: usize) {
    unsafe { (*a).usado = ((*a).usado + n).next_multiple_of(64).min((*a).b.tam()) }
}

/// Lee el BT3C de la ruta `r` detrás de lo que haya. None si falta, no es válido o pasa de `tope` o de lo que queda.
pub unsafe fn leer(a: *mut Arena, r: &[u8], tope: usize) -> Option<Archivo> {
    unsafe {
        let arch = emisor::cargar_ruta(r, hueco(a, tope))?;
        ocupar(a, arch.largo());
        Some(arch)
    }
}

/// Lee la carga de `chara` al principio: lo que hubiera en la arena deja de valer.
pub unsafe fn leer_carga(a: *mut Arena, chara: u32, tope: usize) -> Option<Archivo> {
    unsafe {
        ((*a).usado, (*a).fin_carga) = (0, 0);
        let arch = crate::carga::cargar(chara, hueco(a, tope))?;
        ocupar(a, arch.largo());
        (*a).fin_carga = (*a).usado;
        Some(arch)
    }
}

/// `n` bytes seguidos, para las hojas de los especiales. None si no caben.
pub unsafe fn apartar(a: *mut Arena, n: usize) -> Option<&'static mut [u8]> {
    unsafe {
        let h = hueco(a, n);
        if h.len() < n {
            return None;
        }
        ocupar(a, n);
        Some(h)
    }
}

/// El BT3C de la ruta `r` en el sitio `h` (el que hubiera deja de verse), con sus tablas aparte detrás de lo demás.
pub unsafe fn leer_especial(a: *mut Arena, h: *mut [u8], r: &[u8], lado: usize, ranura: u8) -> Option<Archivo> {
    unsafe {
        emisor::poner_residente(lado, emisor::NADIE);
        let arch = emisor::cargar_ruta(r, &mut *h)?;
        emisor::poner_residente(lado, ranura); // `separar` mira también las hojas
        let s = arch.separar(hueco(a, usize::MAX), lado, ranura)?;
        ocupar(a, s.largo());
        Some(s)
    }
}

/// El sitio de detrás de la carga queda libre.
pub unsafe fn soltar_tecnicas(a: *mut Arena) {
    unsafe { (*a).usado = (*a).fin_carga }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn arena() -> *mut Arena {
        Box::leak(Box::new(Arena::nueva()))
    }

    /// Un BT3C sin entradas de `n` bytes, relleno con `x`; devuelve su ruta terminada en 0.
    fn archivo(nombre: &str, n: usize, x: u8) -> Vec<u8> {
        let mut b = vec![x; n];
        b[..16].copy_from_slice(b"BT3C\x01\0\0\0\0\0\0\0\0\0\0\0");
        let p = std::env::temp_dir().join(format!("arena_ef_{}_{}", std::process::id(), nombre));
        std::fs::write(&p, b).unwrap();
        let mut r = p.to_str().unwrap().as_bytes().to_vec();
        r.push(0);
        r
    }
    fn borrar(r: &[u8]) {
        std::fs::remove_file(core::str::from_utf8(&r[..r.len() - 1]).unwrap()).unwrap();
    }
    fn libre(a: *mut Arena) -> usize {
        ARENA_EFECTOS - unsafe { (*a).usado }
    }

    #[test]
    fn uno_detras_de_otro_alineados_y_sin_pisarse() {
        let a = arena();
        let (r1, r2) = (archivo("a1", 1001, 7), archivo("a2", 64, 9));
        unsafe {
            leer(a, &r1, 4096).unwrap();
            assert_eq!((*a).usado, 1024);
            leer(a, &r2, 4096).unwrap();
            assert_eq!((*a).usado, 1088);
            assert_eq!(((*a).b.ver()[1000], (*a).b.ver()[1024 + 63]), (7, 9));
            assert_eq!((*a).b.ver().as_ptr() as usize % 64, 0);
        }
        [r1, r2].iter().for_each(|r| borrar(r));
    }

    /// Lo que no cabe da None, no ocupa sitio y no toca lo anterior; lo que cabe justo se carga.
    #[test]
    fn lo_que_no_cabe_no_se_carga() {
        let a = arena();
        let (r1, justo, pasa, falta) = (archivo("b1", ARENA_EFECTOS - 128, 1), archivo("b2", 128, 2), archivo("b3", 129, 3),
            b"/no/existe.bin\0".to_vec());
        unsafe {
            leer(a, &r1, usize::MAX).unwrap();
            assert!(leer(a, &pasa, usize::MAX).is_none());
            assert!(leer(a, &falta, usize::MAX).is_none());
            assert!(leer(a, &justo, 127).is_none(), "tope del archivo");
            assert_eq!((libre(a), (*a).b.ver()[ARENA_EFECTOS - 129]), (128, 1));
            assert_eq!(leer(a, &justo, 128).unwrap().largo(), 128);
            assert_eq!(libre(a), 0);
            assert!(leer(a, &justo, usize::MAX).is_none(), "arena llena");
        }
        [r1, justo, pasa].iter().for_each(|r| borrar(r));
    }

    /// Un fallo largo de la tarjeta no deja los especiales sin dibujo para siempre, ni la tiene leyendo en cada paso.
    #[test]
    fn las_hojas_se_vuelven_a_pedir_cuando_la_tarjeta_responde() {
        let mut r = Reintento::NUEVO;
        let mut pedidas = 0;
        for _ in 0..600 {
            if r.toca() {
                pedidas += 1;
                r.acaba(false);
            }
        }
        assert!((10..25).contains(&pedidas), "{pedidas}");
        let espera = (0..61).position(|_| r.toca());
        assert!(espera.is_some());
        r.acaba(true);
        assert!(r.toca() && r.toca());
    }

    /// Las técnicas recargadas sin la carga empiezan detrás de ella y no la pisan.
    #[test]
    fn recargar_las_tecnicas_no_toca_la_carga() {
        let a = arena();
        let (c, t) = (archivo("c1", 500, 5), archivo("c2", 5000, 6));
        unsafe {
            leer(a, &c, usize::MAX).unwrap();
            (*a).fin_carga = (*a).usado; // como `leer_carga`
            for _ in 0..300 {
                soltar_tecnicas(a);
                leer(a, &t, usize::MAX).unwrap();
                assert_eq!((*a).usado, 512 + 5056);
            }
            assert_eq!((*a).b.ver()[499], 5);
        }
        [c, t].iter().for_each(|r| borrar(r));
    }
}
