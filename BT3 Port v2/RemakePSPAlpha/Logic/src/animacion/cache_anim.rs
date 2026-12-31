//! Clave de la caché de movimientos (animacion/anim.rs) por archivo de animaciones. Solo del port: el jugador y el
//! rival tienen cada uno su archivo (0 y 1; tras una transformación el jugador lee el de su forma nueva y el rival sigue
//! con el suyo), y un mismo id de movimiento es distinto en cada archivo.

/// Clave de la caché del movimiento `id` del archivo `arch`.
pub fn clave(arch: usize, id: usize) -> usize {
    arch << 16 | id
}

/// Vacía las entradas del archivo `arch` (se ha cargado otro en su ranura); las del otro archivo siguen.
pub fn vaciar_archivo(ids: &mut [usize], arch: usize) {
    for x in ids.iter_mut() {
        if *x != usize::MAX && *x >> 16 == arch {
            *x = usize::MAX;
        }
    }
}

/// Bytes de una página de la caché.
pub const PAGINA: usize = 1024;
/// Páginas de la caché: lo que ocupan los 16 movimientos más grandes de la peor pareja de personajes (c157 contra
/// c157), así que siempre caben al menos los 16 últimos abiertos, como con las 16 ranuras de 0xC000 de antes.
pub const PAGINAS: usize = 542;
/// Movimientos distintos que puede haber en la caché (la media ocupa menos de 4 páginas).
const ENTRADAS: usize = 128;
/// Fin de una lista de páginas.
const NADA: u16 = u16::MAX;

/// Reparto de las páginas de la caché entre los movimientos: cada uno tiene una lista de páginas (no hacen falta
/// seguidas) y, cuando falta sitio, sale el que hace más tiempo que no se usa. Los bytes los guarda quien llama.
pub struct Cache {
    ids: [usize; ENTRADAS],
    largo: [u32; ENTRADAS],
    uso: [u32; ENTRADAS],
    primera: [u16; ENTRADAS],
    /// Página que sigue a cada una, en su movimiento o en la lista de las libres.
    siguiente: [u16; PAGINAS],
    libre: u16,
    libres: usize,
    reloj: u32,
}

impl Cache {
    pub const fn nueva() -> Cache {
        let mut siguiente = [NADA; PAGINAS];
        let mut i = 0;
        while i + 1 < PAGINAS {
            siguiente[i] = i as u16 + 1;
            i += 1;
        }
        Cache { ids: [usize::MAX; ENTRADAS], largo: [0; ENTRADAS], uso: [0; ENTRADAS], primera: [NADA; ENTRADAS],
            siguiente, libre: 0, libres: PAGINAS, reloj: 0 }
    }

    /// Devuelve a la lista de libres las páginas de la entrada `e`.
    fn soltar(&mut self, e: usize) {
        self.ids[e] = usize::MAX;
        let mut p = core::mem::replace(&mut self.primera[e], NADA);
        while p != NADA {
            let s = core::mem::replace(&mut self.siguiente[p as usize], self.libre);
            self.libre = p;
            self.libres += 1;
            p = s;
        }
    }

    /// `vaciar_archivo` con sus páginas.
    pub fn vaciar(&mut self, arch: usize) {
        vaciar_archivo(&mut self.ids, arch);
        for e in 0..ENTRADAS {
            if self.ids[e] == usize::MAX && self.primera[e] != NADA {
                self.soltar(e);
            }
        }
    }

    /// Copia en `dst` el movimiento `clave` si está (y cuenta como usado). Devuelve sus bytes.
    pub fn leer(&mut self, clave: usize, datos: &[u8], dst: &mut [u8]) -> Option<usize> {
        let e = self.ids.iter().position(|&x| x == clave)?;
        self.reloj = self.reloj.wrapping_add(1);
        self.uso[e] = self.reloj;
        let n = self.largo[e] as usize;
        let mut p = self.primera[e] as usize;
        for d in dst[..n].chunks_mut(PAGINA) {
            d.copy_from_slice(&datos[p * PAGINA..p * PAGINA + d.len()]);
            p = self.siguiente[p] as usize;
        }
        Some(n)
    }

    /// Guarda el movimiento `clave` (que no está), quitando los que hace más tiempo que no se usan hasta que quepa. Uno
    /// vacío o más grande que toda la caché no se guarda.
    pub fn guardar(&mut self, clave: usize, src: &[u8], datos: &mut [u8]) {
        let k = src.len().div_ceil(PAGINA);
        if k == 0 || k > PAGINAS {
            return;
        }
        self.reloj = self.reloj.wrapping_add(1);
        let e = loop {
            let vacia = self.ids.iter().position(|&x| x == usize::MAX);
            if let Some(e) = vacia.filter(|_| self.libres >= k) {
                break e;
            }
            let reloj = self.reloj;
            let vieja = (0..ENTRADAS).filter(|&i| self.ids[i] != usize::MAX)
                .max_by_key(|&i| reloj.wrapping_sub(self.uso[i]));
            let Some(v) = vieja else { return };
            self.soltar(v);
        };
        (self.ids[e], self.largo[e], self.uso[e]) = (clave, src.len() as u32, self.reloj);
        self.primera[e] = self.libre;
        let mut ultima = 0;
        for s in src.chunks(PAGINA) {
            let p = self.libre as usize;
            datos[p * PAGINA..p * PAGINA + s.len()].copy_from_slice(s);
            self.libre = self.siguiente[p];
            ultima = p;
        }
        self.siguiente[ultima] = NADA;
        self.libres -= k;
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn mov(semilla: usize, n: usize) -> Vec<u8> {
        (0..n).map(|i| (i * 7 + i / 251 + semilla * 31) as u8).collect()
    }

    fn cuadra(c: &Cache) {
        let mut vistas = [false; PAGINAS];
        let mut recorrer = |mut p: u16| {
            let mut n = 0;
            while p != NADA {
                assert!(!core::mem::replace(&mut vistas[p as usize], true), "página en dos listas");
                p = c.siguiente[p as usize];
                n += 1;
            }
            n
        };
        assert_eq!(recorrer(c.libre), c.libres);
        for e in 0..ENTRADAS {
            let n = recorrer(c.primera[e]);
            assert_eq!(n, if c.ids[e] == usize::MAX { 0 } else { (c.largo[e] as usize).div_ceil(PAGINA) });
        }
        assert!(vistas.iter().all(|v| *v), "página perdida");
    }

    #[test]
    fn devuelve_lo_guardado_y_no_pierde_paginas() {
        let (mut c, mut d) = (Cache::nueva(), vec![0u8; PAGINAS * PAGINA]);
        let mut dst = vec![0u8; 0xC000];
        let mut x = 12345usize;
        for paso in 0..4000 {
            x = (x * 1103515245 + 12345) & 0x7FFF_FFFF;
            let id = (x >> 8) % 300;
            let k = clave(id & 1, id);
            let n = 1 + (id * 7919) % if id % 9 == 0 { 0xC000 } else { 5000 };
            match c.leer(k, &d, &mut dst) {
                Some(m) => assert!(m == n && dst[..n] == mov(id, n)[..]),
                None => {
                    c.guardar(k, &mov(id, n), &mut d);
                    assert_eq!(c.leer(k, &d, &mut dst), Some(n));
                    assert!(dst[..n] == mov(id, n)[..]);
                }
            }
            if paso % 500 == 499 {
                c.vaciar(paso / 500 & 1);
                assert!(c.ids.iter().all(|&i| i == usize::MAX || i >> 16 != paso / 500 & 1));
            }
            cuadra(&c);
        }
    }

    #[test]
    fn sale_el_que_hace_mas_tiempo_que_no_se_usa() {
        let (mut c, mut d) = (Cache::nueva(), vec![0u8; PAGINAS * PAGINA]);
        let mut dst = vec![0u8; 0xC000];
        let n = PAGINAS / 11 * PAGINA; // caben 11
        for i in 0..11 {
            c.guardar(clave(0, i), &mov(i, n.min(0xC000)), &mut d);
        }
        assert!(c.leer(clave(0, 0), &d, &mut dst).is_some());
        c.guardar(clave(0, 99), &mov(99, 0xC000), &mut d);
        assert!(c.leer(clave(0, 0), &d, &mut dst).is_some());
        assert!(c.leer(clave(0, 1), &d, &mut dst).is_none());
        assert!(c.leer(clave(0, 2), &d, &mut dst).is_some());
        cuadra(&c);
    }

    #[test]
    fn mas_movimientos_que_entradas_y_uno_imposible() {
        let (mut c, mut d) = (Cache::nueva(), vec![0u8; PAGINAS * PAGINA]);
        for i in 0..ENTRADAS + 5 {
            c.guardar(clave(1, i), &mov(i, 10), &mut d);
        }
        let mut dst = [0u8; 16];
        assert!(c.leer(clave(1, 4), &d, &mut dst).is_none());
        assert!(c.leer(clave(1, 5), &d, &mut dst).is_some());
        c.guardar(clave(0, 1), &vec![0; PAGINAS * PAGINA + 1], &mut d);
        c.guardar(clave(0, 2), &[], &mut d);
        assert!(c.leer(clave(1, 5), &d, &mut dst).is_some());
        cuadra(&c);
    }
}
