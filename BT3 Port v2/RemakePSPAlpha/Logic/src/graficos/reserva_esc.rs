//! Reserva del escenario (Docs/port/EXPORTAR_TODO_DISENO.md §6.4b): dos bloques de la partición de usuario por escenario, el
//! fijo (cielo, colisiones y datos de los objetos) y el soltable (lo que se dibuja del mapa). Cada uno, pedido al cargarlo (`reservar`) con la medida de sus archivos y repartido en trozos (`tomar`) entre el
//! terreno, los árboles, el cielo y las colisiones. Antes de cargar otro escenario: `esperar_ge()`, vaciar los trozos
//! de los módulos y `liberar()`, que confirma que la memoria volvió al sistema; sin esa confirmación no se pide otro.
//! Sustituye a los `static` fijos que tenían escenario.rs, cielo.rs y colision.rs (≈ 3,5 MB siempre ocupados).

/// Lo más que puede pedir un escenario (Tarea 11): RAM de la PSP-1000 (24 MB) menos lo ocupado en pelea sin escenario
/// (9465 KB en PPSSPP) menos el peor par de bancos de voz (~1,2 MB) = ~13,9 MB libres; menos 1 MB de margen y redondeado
/// abajo: 12 MB. El mayor escenario (e08, Hyperbolic Time Chamber) pide ~5,1 MB. Lo mismo en
/// Scripts/extraccion/limites_psp.py.
pub const TOPE_ESCENARIO: usize = 12 * 1024 * 1024;

/// Bytes de un trozo dentro del bloque: `n` redondeado a 16 (cada trozo empieza alineado a 16).
pub const fn medida(n: usize) -> usize {
    (n + 15) & !15
}

/// Reparto de un bloque [base, base + len): trozos alineados a 16, uno tras otro.
pub struct Bloque {
    base: usize,
    len: usize,
    usado: usize,
}

impl Bloque {
    pub const VACIO: Bloque = Bloque { base: 0, len: 0, usado: 0 };

    /// `base` alineada a 16.
    pub fn nuevo(base: usize, len: usize) -> Bloque {
        Bloque { base, len, usado: 0 }
    }

    /// Dirección de un trozo de `n` bytes, o None si no cabe.
    pub fn tomar(&mut self, n: usize) -> Option<usize> {
        if self.base == 0 || self.usado + n > self.len {
            return None;
        }
        let p = self.base + self.usado;
        self.usado = (self.usado + medida(n)).min(self.len);
        Some(p)
    }
}

/// Trozo del bloque guardado por un módulo (sus búferes de antes): vacío hasta que se toma.
pub struct Trozo {
    p: *mut u8,
    n: usize,
}

impl Trozo {
    pub const VACIO: Trozo = Trozo { p: core::ptr::null_mut(), n: 0 };

    /// Trozo de memoria propia (el simulador en el PC, sin reserva).
    #[cfg(not(target_os = "psp"))]
    pub fn de(b: &'static mut [u8]) -> Trozo {
        Trozo { p: b.as_mut_ptr(), n: b.len() }
    }
}

/// El trozo como slice (vacío si no se tomó). El llamador no guarda dos `&mut` a la vez (como con los `static`).
pub unsafe fn ver(t: *const Trozo) -> &'static mut [u8] {
    unsafe {
        let t = &*t;
        if t.p.is_null() { &mut [] } else { core::slice::from_raw_parts_mut(t.p, t.n) }
    }
}

/// Los dos bloques del escenario.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Parte {
    /// se queda todo el combate
    Fijo = 0,
    /// lo que se dibuja del mapa
    Soltable = 1,
}

/// Guarda en `t` un trozo de `n` bytes del bloque `q`. Falso si no cabe (el trozo queda vacío).
pub unsafe fn tomar_en(q: Parte, t: *mut Trozo, n: usize) -> bool {
    unsafe {
        let b = &mut (*(&raw mut BLOQUES))[q as usize];
        match b.tomar(n) {
            Some(p) => {
                *t = Trozo { p: p as *mut u8, n };
                true
            }
            None => {
                *t = Trozo::VACIO;
                false
            }
        }
    }
}

static mut BLOQUES: [Bloque; 2] = [Bloque::VACIO; 2];

#[cfg(target_os = "psp")]
mod psp_mem {
    use psp::sys;
    pub static mut UID: [i32; 2] = [-1; 2];
    /// Bytes pedidos en cada bloque.
    pub static mut TAM: [usize; 2] = [0; 2];
    /// Memoria libre que tiene que haber para dar por devuelto el último bloque soltado (0 = nada pendiente).
    pub static mut META: [usize; 2] = [0; 2];

    /// Un bloque de `bytes` (+ lo que haga falta para alinearlo a 64). Dirección o None. Arriba de la partición
    /// (High): los bancos de voz (mezclador.rs) se piden abajo y no quedan intercalados con el escenario.
    pub unsafe fn pedir(q: usize, bytes: usize) -> Option<usize> {
        unsafe {
            let uid = sys::sceKernelAllocPartitionMemory(sys::SceSysMemPartitionId::SceKernelPrimaryUserPartition,
                b"escenario\0".as_ptr(), sys::SceSysMemBlockTypes::High, (bytes + 64) as u32, core::ptr::null_mut());
            if uid.0 < 0 {
                return None;
            }
            UID[q] = uid.0;
            TAM[q] = bytes + 64;
            let base = (sys::sceKernelGetBlockHeadAddr(uid) as usize + 63) & !63;
            // a cero: los huecos de alineación también son iguales al volver a rellenarlo
            core::ptr::write_bytes(base as *mut u8, 0, bytes);
            Some(base)
        }
    }

    /// Suelta el bloque y comprueba que el sistema lo recuperó: el kernel acepta la liberación (0) y la memoria libre
    /// total sube al menos lo pedido. Si el kernel la rechaza se conserva el UID para volver a intentarlo.
    pub unsafe fn soltar(q: usize) -> bool {
        unsafe {
            if UID[q] >= 0 {
                let antes = sys::sceKernelTotalFreeMemSize() as usize;
                if sys::sceKernelFreePartitionMemory(sys::SceUid(UID[q])) < 0 {
                    return false;
                }
                UID[q] = -1;
                META[q] = antes + TAM[q];
            }
            if META[q] != 0 && (sys::sceKernelTotalFreeMemSize() as usize) < META[q] {
                return false;
            }
            META[q] = 0;
            true
        }
    }
}

/// Pide el bloque `q` del escenario (`bytes` = suma de `medida` de los trozos). Falso si pasa de TOPE_ESCENARIO o no
/// hay memoria; entonces no queda bloque. Libera antes el anterior y, si no se confirma, no pide otro.
#[cfg(target_os = "psp")]
pub unsafe fn reservar(q: Parte, bytes: usize) -> bool {
    unsafe {
        if !liberar(q) || bytes > TOPE_ESCENARIO {
            return false;
        }
        let Some(base) = psp_mem::pedir(q as usize, bytes) else { return false };
        BLOQUES[q as usize] = Bloque::nuevo(base, bytes);
        true
    }
}

/// Suelta el bloque (el GE ya no puede estar leyéndolo: `esperar_ge()` antes). Los trozos tomados dejan de valer:
/// quien los guarda los vacía antes (`escenario::vaciar`, `cielo::vaciar`, `colision::quitar`). Cierto cuando la
/// memoria ya está devuelta (o no había bloque); falso si todavía no: se puede volver a llamar.
#[cfg(target_os = "psp")]
pub unsafe fn liberar(q: Parte) -> bool {
    unsafe {
        BLOQUES[q as usize] = Bloque::VACIO;
        psp_mem::soltar(q as usize)
    }
}

/// `liberar` los dos bloques, con hasta `intentos` vblanks de espera.
#[cfg(target_os = "psp")]
pub unsafe fn liberar_y_confirmar(intentos: u32) -> bool {
    for _ in 0..intentos {
        // uno y otro siempre (`&`), que el segundo no espere al primero
        if unsafe { liberar(Parte::Soltable) & liberar(Parte::Fijo) } {
            return true;
        }
        unsafe { psp::sys::sceDisplayWaitVblankStart() };
    }
    false
}

/// Bytes del archivo `ruta` (terminada en 0), 0 si no está.
#[cfg(target_os = "psp")]
pub unsafe fn tam_archivo(ruta: &[u8]) -> usize {
    unsafe {
        use psp::sys::{self, IoOpenFlags, IoWhence};
        let fd = crate::mods::abrir(ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return 0;
        }
        let n = sys::sceIoLseek(fd, 0, IoWhence::End);
        sys::sceIoClose(fd);
        n.max(0) as usize
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn trozos_alineados_y_seguidos() {
        let mut b = Bloque::nuevo(0x1000, 100);
        assert_eq!(b.tomar(10), Some(0x1000));
        assert_eq!(b.tomar(1), Some(0x1010));
        assert_eq!(b.tomar(16), Some(0x1020));
    }

    #[test]
    fn no_pasa_del_bloque() {
        let mut b = Bloque::nuevo(0x1000, 48);
        assert_eq!(b.tomar(40), Some(0x1000));
        assert_eq!(b.tomar(1), None);
        assert_eq!(b.tomar(0), Some(0x1030));
        let mut v = Bloque::VACIO;
        assert_eq!(v.tomar(1), None);
    }

    #[test]
    fn los_dos_bloques_no_se_mezclan() {
        unsafe {
            let (mut a, mut b) = (Trozo::VACIO, Trozo::VACIO);
            BLOQUES = [Bloque::nuevo(0x1000, 32), Bloque::nuevo(0x9000, 64)];
            assert!(tomar_en(Parte::Fijo, &mut a, 32) && tomar_en(Parte::Soltable, &mut b, 48));
            assert_eq!((a.p as usize, a.n, b.p as usize, b.n), (0x1000, 32, 0x9000, 48));
            // el fijo está lleno y el soltable no
            assert!(!tomar_en(Parte::Fijo, &mut a, 1) && tomar_en(Parte::Soltable, &mut b, 16));
            BLOQUES = [Bloque::VACIO; 2];
        }
    }

    #[test]
    fn medida_redondea_a_16() {
        assert_eq!((medida(0), medida(1), medida(16), medida(17)), (0, 16, 16, 32));
    }
}
