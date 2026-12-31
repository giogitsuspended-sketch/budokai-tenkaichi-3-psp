//! Grafo de navegación del escenario y búsqueda de caminos de la IA (src/battle/eft_det_b_b.c, StgNav_*), y la
//! prueba de la línea contra el escenario (StgCol_TraceSegment) que usan BtlAiMgr_UpdateSight y BtlAiMove_*.
//!
//! Escrito por Claude (Opus 5.5) para mofazz. El grafo sale de `assets/e<NN>_nav.bin`
//! (Scripts/extraccion/export_psp_nav.py, puntos del port); aquí se pasa a las unidades de la IA (las de
//! `cpu::luchador_base`: x × 10, y × -10, z × 10). Sin archivo o sin colisiones, como el juego sin grafo
//! (StgNav_IsReady == 0): no hay camino y la línea nunca está cortada.

use psp::sys::{self, IoOpenFlags};

/// Nodos como mucho: las listas de StgNav_Init son de 0xC00 bytes = 256 entradas de 0xC (el mayor escenario tiene
/// 232 nodos).
pub const MAX_NODOS: usize = 256;
/// StgNavPath: 16 puntos como mucho (uno más largo pierde el lado del principio).
pub const MAX_PUNTOS: usize = 16;
/// STGNAV_NODE_OFF: nunca se usa (ni de principio, ni de meta, ni de paso).
const NODO_APAGADO: u32 = 1;

#[derive(Clone, Copy)]
struct Nodo {
    /// Posición en unidades de la IA.
    pos: [f32; 3],
    flags: u32,
    enlaces: [i16; 8],
}

const NODO_VACIO: Nodo = Nodo { pos: [0.0; 3], flags: 0, enlaces: [-1; 8] };

/// Entrada de las listas de búsqueda (StgNavEntry): `desde` es el índice en la lista cerrada (el puntero del juego).
#[derive(Clone, Copy)]
struct Entrada {
    nodo: i32,
    desde: Option<usize>,
    pasos: i32,
}

const ENTRADA_VACIA: Entrada = Entrada { nodo: 0, desde: None, pasos: 0 };

/// StgNavPath / BtlAiMovePath: `pts[0]` es el destino pedido, luego el nodo meta y los nodos hacia el principio.
#[derive(Clone, Copy)]
pub struct Camino {
    pub pts: [[f32; 3]; MAX_PUNTOS],
    pub n: usize,
}

impl Camino {
    pub const fn vacio() -> Self {
        Camino { pts: [[0.0; 3]; MAX_PUNTOS], n: 0 }
    }
}

/// gStgNav: el grafo ligado (`n > 0`) y sus dos listas.
pub struct Grafo {
    nodos: [Nodo; MAX_NODOS],
    n: usize,
    abierta: [Entrada; MAX_NODOS],
    cerrada: [Entrada; MAX_NODOS],
}

static mut GRAFO: Grafo = Grafo::vacio();

impl Grafo {
    pub const fn vacio() -> Self {
        Grafo { nodos: [NODO_VACIO; MAX_NODOS], n: 0, abierta: [ENTRADA_VACIA; MAX_NODOS],
            cerrada: [ENTRADA_VACIA; MAX_NODOS] }
    }

    /// StgNav_Bind desde los bytes de `e<NN>_nav.bin` ("BT3N", versión 1). false (y sin grafo) si no valen.
    pub fn ligar(&mut self, b: &[u8]) -> bool {
        self.n = 0;
        let u = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
        if b.len() < 16 || &b[0..4] != b"BT3N" || u(4) != 1 {
            return false;
        }
        let n = u(8) as usize;
        if n > MAX_NODOS || b.len() < 16 + n * 36 {
            return false;
        }
        for i in 0..n {
            let o = 16 + i * 36;
            let f = |k: usize| f32::from_bits(u(o + k * 4));
            let mut enlaces = [-1i16; 8];
            for (k, e) in enlaces.iter_mut().enumerate() {
                let p = o + 20 + k * 2;
                *e = i16::from_le_bytes([b[p], b[p + 1]]);
                if *e >= n as i16 {
                    return false;
                }
            }
            // puntos del port -> unidades de la IA (cpu::luchador_base)
            self.nodos[i] = Nodo { pos: [f(0) * 10.0, -f(1) * 10.0, f(2) * 10.0], flags: u(o + 12), enlaces };
        }
        self.n = n;
        true
    }

    /// StgNav_IsReady.
    pub fn listo(&self) -> bool {
        self.n > 0
    }

    /// StgNav_FindNearest (eft_det_b_b.c:117): el nodo usable más cercano a menos de 10000; entre iguales gana el
    /// último.
    fn mas_cercano(&self, p: [f32; 3]) -> i32 {
        let mut mejor = -1;
        let mut dist_mejor = 10000.0f32;
        for i in 0..self.n {
            let nd = &self.nodos[i];
            if nd.flags & NODO_APAGADO != 0 {
                continue;
            }
            let d = [p[0] - nd.pos[0], p[1] - nd.pos[1], p[2] - nd.pos[2]];
            let dist = raiz(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]);
            if dist_mejor < dist {
                continue;
            }
            dist_mejor = dist;
            mejor = i as i32;
        }
        mejor
    }

    /// StgNav_SortEntries (eft_det_b_b.c:168): quicksort de abierta[lo..=hi] por pasos, de más a menos.
    fn ordenar(&mut self, lo: i32, hi: i32) {
        if lo >= hi {
            return;
        }
        let l = &mut self.abierta;
        l.swap(lo as usize, ((lo + hi) / 2) as usize);
        let mut ultimo = lo;
        for i in lo + 1..=hi {
            if l[i as usize].pasos > l[lo as usize].pasos {
                ultimo += 1;
                l.swap(ultimo as usize, i as usize);
            }
        }
        l.swap(ultimo as usize, lo as usize);
        self.ordenar(lo, ultimo - 1);
        self.ordenar(ultimo + 1, hi);
    }

    /// StgNav_FindPath (eft_det_b_b.c:190): del nodo más cercano a `desde` al más cercano a `hasta`, primero los de
    /// menos enlaces (la abierta se ordena de más pasos a menos y se toma la última). `c.n` queda a 0 sin grafo,
    /// sin nodo usable o sin conexión.
    pub fn buscar(&mut self, desde: [f32; 3], hasta: [f32; 3], c: &mut Camino) {
        c.n = 0;
        if !self.listo() {
            return;
        }
        let inicio = self.mas_cercano(desde);
        let meta = self.mas_cercano(hasta);
        if inicio == -1 || meta == -1 {
            return;
        }
        let mut n_cerrada = 0usize;
        let mut n_abierta = 1usize;
        self.abierta[0] = Entrada { nodo: inicio, desde: None, pasos: 0 };
        let mut e = 0usize; // índice de la entrada actual en la abierta
        loop {
            let ent = self.abierta[e];
            if ent.nodo == meta {
                c.pts[c.n] = hasta;
                c.n += 1;
                if c.n >= MAX_PUNTOS {
                    return;
                }
                c.pts[c.n] = self.nodos[ent.nodo as usize].pos;
                c.n += 1;
                let mut p = ent;
                while let Some(k) = p.desde {
                    p = self.cerrada[k];
                    if c.n >= MAX_PUNTOS {
                        return;
                    }
                    c.pts[c.n] = self.nodos[p.nodo as usize].pos;
                    c.n += 1;
                }
                return;
            }
            if n_cerrada >= MAX_NODOS {
                return; // el juego no lo comprueba; con <= 256 nodos distintos no se llega
            }
            self.cerrada[n_cerrada] = ent;
            n_cerrada += 1;
            n_abierta -= 1;
            let nodo = self.nodos[ent.nodo as usize];
            for i in 0..8 {
                let enl = nodo.enlaces[i];
                if enl == -1 || nodo.flags & NODO_APAGADO != 0 {
                    continue;
                }
                let enl = enl as i32;
                if self.cerrada[..n_cerrada].iter().any(|x| x.nodo == enl)
                    || self.abierta[..n_abierta].iter().any(|x| x.nodo == enl)
                {
                    continue;
                }
                if n_abierta >= MAX_NODOS {
                    continue;
                }
                self.abierta[n_abierta] = Entrada { nodo: enl, desde: Some(n_cerrada - 1), pasos: ent.pasos + 1 };
                n_abierta += 1;
            }
            if n_abierta == 0 {
                return;
            }
            self.ordenar(0, n_abierta as i32 - 1);
            e = n_abierta - 1;
        }
    }
}

fn raiz(x: f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    // Newton desde la aproximación de los bits (sin libm en la PSP)
    let mut r = f32::from_bits((x.to_bits() >> 1) + 0x1FBD_1DF5);
    for _ in 0..3 {
        r = 0.5 * (r + x / r);
    }
    r
}

/// StgNav_Init + StgNav_Bind al cargar el escenario `esc`: lee `assets/e<NN>_nav.bin`. false si no hay grafo.
pub fn cargar(esc: u8) -> bool {
    let mut ruta = *b"assets/e00_nav.bin\0";
    ruta[8] = b'0' + esc / 10 % 10;
    ruta[9] = b'0' + esc % 10;
    let mut buf = [0u8; 16 + MAX_NODOS * 36];
    let n = unsafe {
        let fd = crate::mods::abrir(ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            0
        } else {
            let n = sys::sceIoRead(fd, buf.as_mut_ptr() as *mut core::ffi::c_void, buf.len() as u32);
            sys::sceIoClose(fd);
            if n < 0 { 0 } else { n as usize }
        }
    };
    let g = unsafe { &mut *core::ptr::addr_of_mut!(GRAFO) };
    if n == 0 {
        g.n = 0;
        return false;
    }
    g.ligar(&buf[..n])
}

/// Sin escenario cargado (fuera de la pelea o el escenario por defecto sin colisiones).
pub fn quitar() {
    unsafe { (*core::ptr::addr_of_mut!(GRAFO)).n = 0 };
}

/// StgNav_FindPath con el grafo cargado (unidades de la IA).
pub fn buscar(desde: [f32; 3], hasta: [f32; 3], c: &mut Camino) {
    unsafe { (*core::ptr::addr_of_mut!(GRAFO)).buscar(desde, hasta, c) }
}

/// StgCol_TraceSegment: el segmento (unidades de la IA) toca el escenario sólido. El port no tiene los ids de
/// StgCol_GetHit (objetos rompibles), así que el bit "cortado por algo con id" nunca se pone.
pub fn linea_cortada(a: [f32; 3], b: [f32; 3]) -> bool {
    let pa = [a[0] * 0.1, -a[1] * 0.1, a[2] * 0.1];
    let pb = [b[0] * 0.1, -b[1] * 0.1, b[2] * 0.1];
    crate::colision::segmento_cortado(pa, pb)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn grafo(nodos: &[([f32; 3], [i16; 8])]) -> Grafo {
        let mut b = std::vec::Vec::new();
        b.extend_from_slice(b"BT3N");
        for v in [1u32, nodos.len() as u32, 0] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        for (p, e) in nodos {
            for v in p {
                b.extend_from_slice(&v.to_le_bytes());
            }
            b.extend_from_slice(&0u32.to_le_bytes());
            b.extend_from_slice(&(-1i32).to_le_bytes());
            for v in e {
                b.extend_from_slice(&v.to_le_bytes());
            }
        }
        let mut g = Grafo::vacio();
        assert!(g.ligar(&b));
        g
    }

    /// Cuadrado 0-1-2-3 con el atajo 0-2: de 0 a 2 va por el atajo (menos enlaces); pts[0] es el destino pedido y
    /// el último el nodo de principio.
    #[test]
    fn camino_con_menos_enlaces() {
        const N: i16 = -1;
        let mut g = grafo(&[
            ([0.0, 0.0, 0.0], [1, 3, 2, N, N, N, N, N]),
            ([10.0, 0.0, 0.0], [0, 2, N, N, N, N, N, N]),
            ([10.0, 0.0, 10.0], [1, 3, 0, N, N, N, N, N]),
            ([0.0, 0.0, 10.0], [0, 2, N, N, N, N, N, N]),
        ]);
        let mut c = Camino::vacio();
        g.buscar([1.0, 0.0, -1.0], [101.0, 0.0, 99.0], &mut c);
        assert_eq!(c.n, 3);
        assert_eq!(c.pts[0], [101.0, 0.0, 99.0]);
        assert_eq!(c.pts[1], [100.0, 0.0, 100.0]); // nodo 2 (× 10: unidades de la IA)
        assert_eq!(c.pts[2], [0.0, 0.0, 0.0]); // nodo 0
        // sin conexión: nodo suelto
        let mut g = grafo(&[([0.0; 3], [N; 8]), ([50.0, 0.0, 0.0], [N; 8])]);
        g.buscar([0.0; 3], [500.0, 0.0, 0.0], &mut c);
        assert_eq!(c.n, 0);
    }

    /// Los grafos exportados del juego (si están): todos los escenarios ligan y un camino entre dos nodos lejanos
    /// existe en el Yermo.
    #[test]
    fn grafos_del_juego() {
        let Ok(b) = std::fs::read("assets/e00_nav.bin") else {
            return;
        };
        let mut g = Grafo::vacio();
        assert!(g.ligar(&b));
        let (a, z) = (g.nodos[0].pos, g.nodos[g.n - 1].pos);
        let mut c = Camino::vacio();
        g.buscar(a, z, &mut c);
        assert!(c.n >= 2, "sin camino en e00");
    }

    /// Con las colisiones del Yermo: entre dos nodos cuya línea corta el escenario hay camino, y los tramos de un
    /// nodo al siguiente del camino casi siempre se ven (el grafo del juego va por donde se pasa).
    #[test]
    fn caminos_rodean_el_escenario() {
        let (Ok(nav), Ok(col)) = (std::fs::read("assets/e00_nav.bin"), std::fs::read("assets/e00_col.bin")) else {
            return;
        };
        let _c = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        assert!(crate::colision::cargar_de(&col));
        let mut g = Grafo::vacio();
        assert!(g.ligar(&nav));
        let (mut cortadas, mut tramos, mut tramos_vistos) = (0, 0, 0);
        let mut c = Camino::vacio();
        for i in (0..g.n).step_by(7) {
            for j in (3..g.n).step_by(11) {
                let (a, b) = (g.nodos[i].pos, g.nodos[j].pos);
                if !linea_cortada(a, b) {
                    continue;
                }
                cortadas += 1;
                g.buscar(a, b, &mut c);
                assert!(c.n >= 2, "sin camino entre {} y {}", i, j);
                for k in 1..c.n - 1 {
                    tramos += 1;
                    if !linea_cortada(c.pts[k], c.pts[k + 1]) {
                        tramos_vistos += 1;
                    }
                }
            }
        }
        crate::colision::quitar();
        assert!(cortadas > 0, "ninguna línea cortada: ¿unidades equivocadas?");
        assert!(tramos_vistos * 10 >= tramos * 9, "{} de {} tramos se ven", tramos_vistos, tramos);
    }
}
