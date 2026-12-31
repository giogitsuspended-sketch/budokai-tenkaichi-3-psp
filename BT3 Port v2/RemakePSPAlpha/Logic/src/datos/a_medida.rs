//! Memoria del tamaño justo: un bloque del sistema que se pide al cargar y se suelta cuando sobra, en lugar de un `static` del tamaño del mayor
//! del plantel. Va arriba de la memoria (High), lejos de la reserva del escenario. Escrito por Claude, petición del usuario del 28-12-2026.

pub struct Bloque {
    uid: i32,
    base: usize,
    tam: usize,
}

impl Bloque {
    pub const VACIO: Bloque = Bloque { uid: -1, base: 0, tam: 0 };

    pub fn tam(&self) -> usize {
        self.tam
    }

    /// Lo que hay reservado. Quien lo pide no guarda referencias más allá de `asegurar` o `soltar`.
    pub unsafe fn ver(&self) -> &'static mut [u8] {
        if self.tam == 0 { &mut [] } else { unsafe { core::slice::from_raw_parts_mut(self.base as *mut u8, self.tam) } }
    }

    /// Al menos `n` bytes, alineados a 64. Si ya los tiene, el mismo bloque con lo que hubiera; si no, uno nuevo (lo de antes se pierde). Sin un
    /// hueco tan grande, el mayor que haya menos `margen`: `tam` dice cuánto. Quien llama ya esperó al GE.
    #[cfg(target_os = "psp")]
    pub unsafe fn asegurar(&mut self, n: usize, margen: usize) -> bool {
        use psp::sys;
        unsafe {
            if self.tam >= n {
                return true;
            }
            self.soltar();
            let hueco = sys::sceKernelMaxFreeMemSize() as usize;
            let t = if n + 64 <= hueco { n } else { hueco.saturating_sub(margen + 64) } & !63;
            let t = if t < n && n + 64 <= hueco { (n + 63) & !63 } else { t };
            if t == 0 {
                return false;
            }
            let uid = sys::sceKernelAllocPartitionMemory(sys::SceSysMemPartitionId::SceKernelPrimaryUserPartition, b"a medida\0".as_ptr(),
                sys::SceSysMemBlockTypes::High, (t + 64) as u32, core::ptr::null_mut());
            if uid.0 < 0 {
                return false;
            }
            *self = Bloque { uid: uid.0, base: (sys::sceKernelGetBlockHeadAddr(uid) as usize + 63) & !63, tam: t };
            t >= n
        }
    }

    #[cfg(target_os = "psp")]
    pub unsafe fn soltar(&mut self) {
        if self.uid >= 0 {
            unsafe { psp::sys::sceKernelFreePartitionMemory(psp::sys::SceUid(self.uid)) };
        }
        *self = Bloque::VACIO;
    }

    #[cfg(not(target_os = "psp"))]
    pub unsafe fn asegurar(&mut self, n: usize, _margen: usize) -> bool {
        if self.tam < n {
            let m: &'static mut [u8] = Box::leak(vec![0u8; n + 64].into_boxed_slice());
            *self = Bloque { uid: 0, base: (m.as_ptr() as usize + 63) & !63, tam: n };
        }
        true
    }

    #[cfg(not(target_os = "psp"))]
    pub unsafe fn soltar(&mut self) {
        *self = Bloque::VACIO;
    }
}

/// Lo que piden las animaciones y los efectos de un personaje (assets/tamanos.bin, Scripts/extraccion/export_psp_tamanos.py): "BT3K",
/// u32 versión (2), u32 personajes, u32 0 y {u32 animaciones, u32 efectos} de cada uno. Sin el archivo, 0: cada carga mide la suya.
pub const PERSONAJES: usize = 170;

pub struct Tamanos {
    t: [[u32; 2]; PERSONAJES],
}

impl Tamanos {
    pub const fn nuevo() -> Tamanos {
        Tamanos { t: [[0; 2]; PERSONAJES] }
    }
    pub fn leer(&mut self, b: &[u8]) -> bool {
        let u = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
        if b.len() < 16 || &b[..4] != b"BT3K" || u(4) != 2 {
            return false;
        }
        let n = (u(8) as usize).min(self.t.len());
        if b.len() < 16 + n * 8 {
            return false;
        }
        self.t[..n].iter_mut().enumerate().for_each(|(i, x)| *x = [u(16 + i * 8), u(20 + i * 8)]);
        true
    }
    /// (animaciones, efectos): lo mayor de todos los `charas`.
    pub fn mayor(&self, charas: impl Iterator<Item = u32>) -> (usize, usize) {
        charas.filter_map(|c| self.t.get(c as usize)).fold((0, 0), |m, x| (m.0.max(x[0] as usize), m.1.max(x[1] as usize)))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_mayor_de_las_formas() {
        let mut b = b"BT3K\x02\0\0\0\x03\0\0\0\0\0\0\0".to_vec();
        for x in [100u32, 9, 300, 5, 200, 7] {
            b.extend_from_slice(&x.to_le_bytes());
        }
        let mut t = Tamanos::nuevo();
        assert!(t.leer(&b) && !Tamanos::nuevo().leer(&b[..30]));
        assert_eq!((t.mayor([0, 2].into_iter()), t.mayor([1].into_iter()), t.mayor([999].into_iter())), ((200, 9), (300, 5), (0, 0)));
    }

    #[test]
    fn crece_solo_si_hace_falta() {
        let mut b = Bloque::VACIO;
        unsafe {
            assert!(b.ver().is_empty() && b.asegurar(1000, 0));
            b.ver()[999] = 7;
            assert!(b.asegurar(500, 0) && b.ver()[999] == 7 && b.ver().as_ptr() as usize % 64 == 0);
            b.asegurar(2000, 0);
            assert_eq!(b.tam(), 2000);
            b.soltar();
            assert_eq!(b.tam(), 0);
        }
    }
}
