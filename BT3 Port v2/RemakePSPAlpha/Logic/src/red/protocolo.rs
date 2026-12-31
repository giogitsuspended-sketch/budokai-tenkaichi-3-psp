//! Dos jugadores en dos consolas: lo que se envían y cuándo puede avanzar la pelea. Sin nada de la PSP, para probarlo en el PC.
//!
//! Solo viajan los mandos (Docs/port/EN_LINEA.md): las dos consolas calculan la pelea entera con las mismas entradas y en el mismo
//! orden. La entrada que se toma en la actualización `n` (30 Hz) se usa en la `n + retardo` en las dos; si la del otro no ha
//! llegado cuando toca, la pelea espera. La repetición del juego guarda lo mismo (src/battle/btl_replay.c).
//!
//! Escrito por Claude. No usa código del port de PC (AGPL).

/// Los paquetes de otra versión no se entienden: las dos consolas necesitan la misma.
pub const VERSION: u8 = 1;
/// Actualizaciones que caben en un paquete.
pub const POR_PAQUETE: usize = 8;
/// Entradas que se guardan de cada uno (más que `POR_PAQUETE` + el retardo).
const ANILLO: usize = 32;
pub const RETARDO_MAX: u32 = 6;
/// Cada cuántas actualizaciones se compara la pelea de las dos consolas.
pub const COMPRUEBA: u32 = 32;
pub const MAX_PAQUETE: usize = CABECERA + POR_PAQUETE * 6;
const CABECERA: usize = 28;

/// El mando de un luchador en una actualización.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Toma {
    /// `bit::*`
    pub bits: u32,
    pub sx: i8,
    pub sy: i8,
}

/// Bits de `Toma`. Los de `FLANCOS` son de un instante: se guardan hasta la toma siguiente aunque duren un cuadro.
pub mod bit {
    pub const DASH: u32 = 1;
    pub const GUARDIA: u32 = 1 << 1;
    pub const CARGA: u32 = 1 << 2;
    pub const SUBIR: u32 = 1 << 3;
    pub const BAJAR: u32 = 1 << 4;
    pub const RUSH: u32 = 1 << 5;
    pub const BLAST: u32 = 1 << 6;
    pub const BLAST_P: u32 = 1 << 7;
    pub const FIJAR_P: u32 = 1 << 8;
    pub const TRANSFORMAR_P: u32 = 1 << 9;
    pub const RELEVO_P: u32 = 1 << 10;
    pub const MIEMBRO_SIG: u32 = 1 << 11;
    pub const MIEMBRO_ANT: u32 = 1 << 12;
    /// Las cuatro direcciones de los menús de la batalla (arriba, abajo, izquierda y derecha), mantenidas.
    pub const MENU_DIR: u32 = 13;
    pub const ACEPTA_P: u32 = 1 << 17;
    pub const ATRAS_P: u32 = 1 << 18;
    pub const START_P: u32 = 1 << 19;
    /// La forma o el compañero que se pidió ya está leído en esta consola.
    pub const LEIDA: u32 = 1 << 20;
    /// Suena la voz del luchador 1 / 2 en esta consola.
    pub const VOZ: u32 = 21;
    pub const FUSION_P: u32 = 1 << 23;
    pub const CAMARA_P: u32 = 1 << 24;
    pub const FLANCOS: u32 = CAMARA_P | FUSION_P | BLAST_P | FIJAR_P | TRANSFORMAR_P | RELEVO_P | MIEMBRO_SIG | MIEMBRO_ANT | ACEPTA_P | ATRAS_P | START_P;
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Llega {
    Nada,
    /// Saludo del otro: su comprobación de la configuración y si ya lo tiene todo cargado.
    Hola { config: u32, listo: bool, retardo: u32 },
    Tomas,
    /// El otro se va.
    Adios,
}

const HOLA: u8 = 1;
const TOMAS: u8 = 2;
const ADIOS: u8 = 3;

pub struct Protocolo {
    /// 0 el anfitrión (luchador 1), 1 el invitado (luchador 2).
    pub yo: usize,
    sesion: u16,
    pub retardo: u32,
    /// Entradas de cada uno por actualización (módulo `ANILLO`) y cuántas se tienen seguidas desde la 0.
    tomas: [[Toma; ANILLO]; 2],
    tengo: [u32; 2],
    /// Hasta cuál ha dicho el otro que tiene de las mías.
    visto: u32,
    /// La actualización que toca.
    pub n: u32,
    flancos: u32,
    /// Las sumas de comprobación de las últimas (la propia y la que mandó el otro): actualización y suma.
    sumas: [(u32, u32); 4],
    suya: (u32, u32),
    /// La primera actualización en la que las dos peleas no coinciden.
    pub separadas: Option<u32>,
    /// Hora del otro del último paquete y cuándo llegó, para que mida la ida y vuelta.
    eco: Option<(u16, u32)>,
    /// Ida y vuelta: la mayor de las últimas medidas, en ms.
    pub ida_vuelta: u32,
    /// Medidas de la ida y vuelta hechas.
    pub medidas: u32,
    /// El retardo que dice el otro (lo decide el anfitrión).
    pub retardo_otro: u32,
}

impl Protocolo {
    pub const fn nuevo(yo: usize, sesion: u16, retardo: u32) -> Protocolo {
        Protocolo { yo, sesion, retardo, tomas: [[Toma { bits: 0, sx: 0, sy: 0 }; ANILLO]; 2], tengo: [retardo; 2], visto: retardo,
            n: 0, flancos: 0, sumas: [(u32::MAX, 0); 4], suya: (u32::MAX, 0), separadas: None, eco: None, ida_vuelta: 0, medidas: 0, retardo_otro: 0 }
    }

    /// Empieza otra pelea con otro retardo (las primeras `retardo` actualizaciones van sin mando).
    pub fn empezar(&mut self, retardo: u32) {
        let r = retardo.clamp(1, RETARDO_MAX);
        *self = Protocolo { eco: self.eco, ida_vuelta: self.ida_vuelta, medidas: self.medidas, retardo_otro: self.retardo_otro,
            ..Protocolo::nuevo(self.yo, self.sesion, r) };
    }

    /// Lo que marca el mando en este cuadro: los flancos se guardan hasta la toma.
    pub fn apuntar(&mut self, bits: u32) {
        self.flancos |= bits & bit::FLANCOS;
    }

    /// Una vez por actualización (las repetidas no cuentan): la entrada propia de la actualización `n + retardo`.
    pub fn tomar(&mut self, t: Toma) {
        if self.tengo[self.yo] > self.n + self.retardo {
            return;
        }
        let t = Toma { bits: t.bits & !bit::FLANCOS | self.flancos, ..t };
        self.flancos = 0;
        let k = self.tengo[self.yo];
        self.tomas[self.yo][k as usize % ANILLO] = t;
        self.tengo[self.yo] = k + 1;
    }

    /// Las entradas de los dos en la actualización que toca, si han llegado.
    pub fn listas(&self) -> Option<[Toma; 2]> {
        (self.tengo[0] > self.n && self.tengo[1] > self.n).then(|| [0, 1].map(|l| self.tomas[l][self.n as usize % ANILLO]))
    }

    /// El otro aún no ha dicho que tiene los botones de aquí hasta la actualización que toca.
    pub fn pendientes(&self) -> bool {
        self.visto < self.n
    }

    /// La actualización `n` está hecha.
    pub fn avanzar(&mut self) {
        self.n += 1;
    }

    /// La suma de la pelea al empezar la actualización `n`. Se compara con la del otro cuando llegue.
    pub fn comprobar(&mut self, suma: u32) {
        if self.n % COMPRUEBA == 0 {
            self.sumas[(self.n / COMPRUEBA) as usize % 4] = (self.n, suma);
            self.comparar();
        }
    }

    fn comparar(&mut self) {
        let (n, s) = self.suya;
        if self.separadas.is_none() && self.sumas.iter().any(|x| x.0 == n && n != u32::MAX && x.1 != s) {
            self.separadas = Some(n);
        }
    }

    fn cabecera(&self, p: &mut [u8; MAX_PAQUETE], tipo: u8, ahora: u32) {
        p[0] = VERSION;
        p[1] = tipo;
        p[2..4].copy_from_slice(&self.sesion.to_le_bytes());
        p[4..6].copy_from_slice(&(ahora as u16).to_le_bytes());
        // la hora del otro más lo que se ha tenido guardada
        let e = self.eco.map_or(0, |(t, cuando)| t.wrapping_add(ahora.wrapping_sub(cuando) as u16));
        p[6..8].copy_from_slice(&e.to_le_bytes());
        p[8] = self.eco.is_some() as u8;
    }

    pub fn hola(&self, p: &mut [u8; MAX_PAQUETE], ahora: u32, config: u32, listo: bool, retardo: u32) -> usize {
        self.cabecera(p, HOLA, ahora);
        p[9] = listo as u8;
        p[10] = retardo as u8;
        p[12..16].copy_from_slice(&config.to_le_bytes());
        CABECERA
    }

    pub fn adios(&self, p: &mut [u8; MAX_PAQUETE], ahora: u32) -> usize {
        self.cabecera(p, ADIOS, ahora);
        CABECERA
    }

    /// Las entradas propias que el otro no ha dicho que tiene (como mucho `POR_PAQUETE`, desde la más vieja).
    pub fn paquete(&self, p: &mut [u8; MAX_PAQUETE], ahora: u32) -> usize {
        self.cabecera(p, TOMAS, ahora);
        let fin = self.tengo[self.yo];
        // siempre alguna: así el otro sabe que se sigue aquí y lo que ha llegado de las suyas
        let de = self.visto.min(fin.saturating_sub(1));
        let q = ((fin - de) as usize).min(POR_PAQUETE);
        p[9] = q as u8;
        p[10] = self.retardo as u8;
        p[12..16].copy_from_slice(&de.to_le_bytes());
        p[16..20].copy_from_slice(&self.tengo[1 - self.yo].to_le_bytes());
        let ultima = self.sumas.iter().filter(|x| x.0 != u32::MAX).max_by_key(|x| x.0).copied().unwrap_or((u32::MAX, 0));
        p[20..24].copy_from_slice(&ultima.0.to_le_bytes());
        p[24..28].copy_from_slice(&ultima.1.to_le_bytes());
        for i in 0..q {
            let t = self.tomas[self.yo][(de as usize + i) % ANILLO];
            let o = CABECERA + i * 6;
            p[o..o + 4].copy_from_slice(&t.bits.to_le_bytes());
            p[o + 4] = t.sx as u8;
            p[o + 5] = t.sy as u8;
        }
        CABECERA + q * 6
    }

    pub fn recibir(&mut self, p: &[u8], ahora: u32) -> Llega {
        let u32_en = |o: usize| u32::from_le_bytes([p[o], p[o + 1], p[o + 2], p[o + 3]]);
        let u16_en = |o: usize| u16::from_le_bytes([p[o], p[o + 1]]);
        if p.len() < CABECERA || p[0] != VERSION || u16_en(2) != self.sesion {
            return Llega::Nada;
        }
        self.eco = Some((u16_en(4), ahora));
        if p[8] != 0 {
            let v = (ahora as u16).wrapping_sub(u16_en(6)) as i16;
            if (0..5000).contains(&v) {
                // sube enseguida y baja despacio
                self.medidas += 1;
                self.ida_vuelta = (v as u32).max(self.ida_vuelta - self.ida_vuelta.div_ceil(16));
            }
        }
        match p[1] {
            HOLA => {
                self.retardo_otro = p[10] as u32;
                Llega::Hola { config: u32_en(12), listo: p[9] != 0, retardo: p[10] as u32 }
            }
            TOMAS => {
                let (q, de) = (p[9] as usize, u32_en(12));
                if q > POR_PAQUETE || p.len() < CABECERA + q * 6 {
                    return Llega::Nada;
                }
                self.retardo_otro = p[10] as u32;
                let otro = 1 - self.yo;
                for i in 0..q {
                    let k = de.wrapping_add(i as u32);
                    // solo la siguiente a las que hay: las viejas ya se usaron y las que dejan un hueco volverán
                    if k == self.tengo[otro] && k < self.n + ANILLO as u32 {
                        let o = CABECERA + i * 6;
                        self.tomas[otro][k as usize % ANILLO] = Toma { bits: u32_en(o), sx: p[o + 4] as i8, sy: p[o + 5] as i8 };
                        self.tengo[otro] = k + 1;
                    }
                }
                let v = u32_en(16);
                if v > self.visto && v <= self.tengo[self.yo] {
                    self.visto = v;
                }
                let s = (u32_en(20), u32_en(24));
                if s.0 != u32::MAX && (self.suya.0 == u32::MAX || s.0 > self.suya.0) {
                    self.suya = s;
                    self.comparar();
                }
                Llega::Tomas
            }
            ADIOS => Llega::Adios,
            _ => Llega::Nada,
        }
    }
}

/// Retardo para una ida y vuelta: que dé tiempo a que llegue con un cuadro de margen (una actualización dura 33 ms).
pub fn retardo_para(ida_vuelta: u32) -> u32 {
    ((ida_vuelta / 2 + 17).div_ceil(33) + 1).clamp(2, RETARDO_MAX)
}

/// Suma de comprobación (FNV-1a de 32 bits).
#[derive(Clone, Copy)]
pub struct Suma(pub u32);

impl Suma {
    pub const NUEVA: Suma = Suma(0x811C_9DC5);
    pub fn mas(mut self, x: u32) -> Suma {
        for b in x.to_le_bytes() {
            self.0 = (self.0 ^ b as u32).wrapping_mul(0x0100_0193);
        }
        self
    }
    pub fn real(self, x: f32) -> Suma {
        self.mas(x.to_bits())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Una red que pierde, retrasa y desordena: las dos consolas ven las mismas entradas en el mismo orden.
    fn jugar(pierde: u32, retraso: u32) {
        let mut s = 12345u32;
        let mut az = move || {
            s = s.wrapping_mul(1_103_515_245).wrapping_add(12345);
            s >> 16
        };
        let mut c = [Protocolo::nuevo(0, 7, 2), Protocolo::nuevo(1, 7, 2)];
        let mut red: Vec<(u32, usize, Vec<u8>)> = Vec::new();
        let mut vistas: [Vec<[Toma; 2]>; 2] = Default::default();
        for ms in (0..60_000u32).step_by(16) {
            for l in 0..2 {
                let listos: Vec<_> = red.iter().enumerate().filter(|(_, x)| x.0 <= ms && x.1 == l).map(|x| x.0).collect();
                for i in listos.into_iter().rev() {
                    let (_, _, d) = red.remove(i);
                    c[l].recibir(&d, ms);
                }
                c[l].apuntar(if az() % 7 == 0 { bit::BLAST_P } else { 0 });
                c[l].tomar(Toma { bits: az() & 0x7F, sx: az() as i8, sy: az() as i8 });
                if let Some(t) = c[l].listas() {
                    vistas[l].push(t);
                    let suma = vistas[l].iter().fold(Suma::NUEVA, |s, t| s.mas(t[0].bits).mas(t[1].bits));
                    c[l].comprobar(suma.0);
                    c[l].avanzar();
                }
                let mut p = [0; MAX_PAQUETE];
                let n = c[l].paquete(&mut p, ms);
                if az() % 100 >= pierde {
                    red.push((ms + 1 + az() % (retraso + 1), 1 - l, p[..n].to_vec()));
                }
            }
        }
        let n = vistas[0].len().min(vistas[1].len());
        assert!(n > 600, "solo {n}");
        assert_eq!(vistas[0][..n], vistas[1][..n]);
        assert!(vistas[0][..n].iter().any(|t| t[1].bits & bit::BLAST_P != 0));
        assert_eq!((c[0].separadas, c[1].separadas), (None, None));
    }

    #[test]
    fn las_dos_consolas_ven_lo_mismo() {
        jugar(0, 5);
        jugar(30, 60);
        jugar(60, 200);
    }

    #[test]
    fn avisa_si_las_peleas_se_separan() {
        let mut a = Protocolo::nuevo(0, 1, 2);
        let mut b = Protocolo::nuevo(1, 1, 2);
        a.comprobar(10);
        b.comprobar(11);
        let mut p = [0; MAX_PAQUETE];
        let n = a.paquete(&mut p, 0);
        assert_eq!(b.recibir(&p[..n], 1), Llega::Tomas);
        assert_eq!(b.separadas, Some(0));
    }

    #[test]
    fn no_hace_caso_a_otra_sesion_ni_a_basura() {
        let mut a = Protocolo::nuevo(0, 1, 2);
        let b = Protocolo::nuevo(1, 2, 2);
        let mut p = [0; MAX_PAQUETE];
        let n = b.hola(&mut p, 0, 5, true, 3);
        assert_eq!(a.recibir(&p[..n], 1), Llega::Nada);
        assert_eq!(a.recibir(&[1, 2, 1, 0], 1), Llega::Nada);
        p[2] = 1;
        assert_eq!(a.recibir(&p[..n], 1), Llega::Hola { config: 5, listo: true, retardo: 3 });
        p[1] = 2;
        p[9] = 200;
        assert_eq!(a.recibir(&p[..n], 1), Llega::Nada);
    }

    #[test]
    fn retardos() {
        assert_eq!([0, 5, 40, 80, 150, 900].map(retardo_para), [2, 2, 3, 3, 4, 6]);
    }
}
