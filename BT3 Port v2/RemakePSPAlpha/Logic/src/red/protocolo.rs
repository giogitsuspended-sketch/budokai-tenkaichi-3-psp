//! Dos jugadores en dos consolas: lo que se envían y cuándo puede avanzar la pelea. Sin nada de la PSP, para probarlo en el PC.
//!
//! Solo viajan los mandos (Docs/port/EN_LINEA.md): las dos consolas calculan la pelea entera con las mismas entradas y en el mismo
//! orden. La entrada que se toma en la actualización `n` (30 Hz) se usa en la `n + retardo` en las dos; si la del otro no ha
//! llegado cuando toca, la pelea espera. En línea el retardo es de cada uno y cambia durante la pelea, según lo que sobra o falta (`Holgura`):
//! el otro no necesita saberlo, porque cada entrada dice de qué actualización es. La repetición del juego guarda lo mismo (src/battle/btl_replay.c).
//!
//! Escrito por Claude. No usa código del port de PC (AGPL).

/// Los paquetes de otra versión no se entienden: las dos consolas necesitan la misma.
pub const VERSION: u8 = 2;
/// Actualizaciones que caben en un paquete.
pub const POR_PAQUETE: usize = 16;
/// Entradas que se guardan de cada uno (más que `POR_PAQUETE` + el retardo).
const ANILLO: usize = 64;
pub const RETARDO_MAX: u32 = 8;
/// El mayor con el que se empieza.
const RETARDO_INICIAL: u32 = 6;
/// Cada cuántas actualizaciones se compara la pelea de las dos consolas.
pub const COMPRUEBA: u32 = 32;
pub const MAX_PAQUETE: usize = CABECERA + POR_PAQUETE * 6;
const CABECERA: usize = 32;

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
    /// El retardo que dice el otro (al empezar lo decide el anfitrión).
    pub retardo_otro: u32,
    /// Cuándo llegó cada entrada del otro.
    llegada: [u32; ANILLO],
    /// Lo que sobra aquí, y lo que dice el otro que le sobra a él: la mediana y las peores, en ms.
    pub holgura: Holgura,
    suya_h: Option<(i16, i16)>,
}

/// Con cuánta antelación llegan las entradas del otro a esta consola, en ms: lo que sobró entre que llegó y hacía falta, o en negativo lo que
/// se esperó por ella. Es lo único que hace falta para ir a la par: si aquí sobra menos que allí, esta consola va adelantada.
pub struct Holgura {
    ultimas: [i16; VENTANA],
    n: u32,
    /// Medidas desde el último cambio de ritmo, y desde el último de retardo.
    quieta: u32,
    fija: u32,
    /// Veces seguidas que ha sobrado para un retardo menor.
    sobra: u32,
}

const VENTANA: usize = 48;
/// Diferencia entre las dos consolas con la que la adelantada pierde un vblank (17 ms). Se nota el doble en la cuenta: menos de eso oscilaría.
const ADELANTO: i32 = 24;
/// Lo que tiene que sobrar en las peores para no subir el retardo, y para bajarlo (una actualización más ese margen).
const JUSTO: i32 = 3;
const DE_SOBRA: i32 = 33 + 17;

impl Holgura {
    const NUEVA: Holgura = Holgura { ultimas: [0; VENTANA], n: 0, quieta: 0, fija: 0, sobra: 0 };

    fn apuntar(&mut self, ms: i32) {
        self.ultimas[self.n as usize % VENTANA] = ms.clamp(-999, 999) as i16;
        self.n += 1;
        self.quieta += 1;
        self.fija += 1;
    }

    /// La mediana, y la cuarta peor: un corte suelto del wifi no cuenta.
    fn resumen(&self) -> Option<(i16, i16)> {
        if self.n < VENTANA as u32 / 2 {
            return None;
        }
        let n = (self.n as usize).min(VENTANA);
        let mut o = self.ultimas;
        o[..n].sort_unstable();
        Some((o[n / 2], o[3]))
    }
}

/// Los pasos de 60 Hz que tocan en un cuadro de una pelea en línea y lo que queda por dar: `pasados` son los vblanks desde el cuadro anterior y
/// `parados`, los que de ellos se pasaron esperando al otro. Esos no se recuperan: al correr para alcanzarlos se volvía a llegar antes de tiempo, y a
/// esperar, sin fin.
pub fn sin_parados(pasados: u32, parados: u32) -> u32 {
    pasados.saturating_sub(parados).max(pasados.min(2))
}

impl Protocolo {
    pub const fn nuevo(yo: usize, sesion: u16, retardo: u32) -> Protocolo {
        Protocolo { yo, sesion, retardo, tomas: [[Toma { bits: 0, sx: 0, sy: 0 }; ANILLO]; 2], tengo: [retardo; 2], visto: retardo,
            n: 0, flancos: 0, sumas: [(u32::MAX, 0); 4], suya: (u32::MAX, 0), separadas: None, eco: None, ida_vuelta: 0, medidas: 0, retardo_otro: 0,
            llegada: [0; ANILLO], holgura: Holgura::NUEVA, suya_h: None }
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
        // si el retardo ha subido hay que llenar el hueco: lo que estaba pulsado sigue pulsado, y lo nuevo va al final
        while self.tengo[self.yo] < self.n + self.retardo {
            let k = self.tengo[self.yo];
            let antes = if k > 0 { self.tomas[self.yo][(k - 1) as usize % ANILLO] } else { Toma::default() };
            self.tomas[self.yo][k as usize % ANILLO] = Toma { bits: antes.bits & !bit::FLANCOS, ..antes };
            self.tengo[self.yo] = k + 1;
        }
        let k = self.tengo[self.yo];
        self.tomas[self.yo][k as usize % ANILLO] = t;
        self.tengo[self.yo] = k + 1;
    }

    /// Las entradas de la actualización que toca ya están: hacían falta a `pedidas` y se han tenido a `ahora` (ms).
    pub fn medir_holgura(&mut self, pedidas: u32, ahora: u32) {
        let llego = self.llegada[self.n as usize % ANILLO];
        let sobro = pedidas.wrapping_sub(llego) as i32;
        // (las primeras, sin mando, no llegan)
        if self.n > self.retardo_otro + 4 {
            self.holgura.apuntar(if sobro >= 0 { sobro } else { -(ahora.wrapping_sub(pedidas) as i32) });
        }
    }

    /// Una vez por actualización: ajusta el retardo de esta consola, y dice si va adelantada y tiene que perder un vblank.
    pub fn ajustar(&mut self) -> bool {
        let (Some(aqui), Some(alli)) = (self.holgura.resumen(), self.suya_h) else { return false };
        let (mia, suya) = (aqui.0 as i32, alli.0 as i32);
        // el ritmo solo reparte lo que sobra entre los dos; el retardo decide cuánto sobra en total
        if self.holgura.fija >= VENTANA as u32 {
            let peores = (aqui.1 as i32 + alli.1 as i32) / 2;
            if peores < JUSTO {
                self.holgura.sobra = 0;
                if self.retardo < RETARDO_MAX {
                    self.retardo += 1;
                }
                self.holgura.fija = 0;
            } else if self.n % VENTANA as u32 == 0 {
                self.holgura.sobra = if peores > DE_SOBRA { self.holgura.sobra + 1 } else { 0 };
                // unos diez segundos de calma
                if self.holgura.sobra >= 6 && self.retardo > 2 {
                    self.retardo -= 1;
                    (self.holgura.sobra, self.holgura.fija) = (0, 0);
                }
            }
        }
        if self.holgura.quieta >= VENTANA as u32 && mia + ADELANTO < suya {
            self.holgura.quieta = 0;
            return true;
        }
        false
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
        let h = self.holgura.resumen().unwrap_or((i16::MIN, 0));
        p[28..30].copy_from_slice(&h.0.to_le_bytes());
        p[30..32].copy_from_slice(&h.1.to_le_bytes());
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
                        self.llegada[k as usize % ANILLO] = ahora;
                        self.tengo[otro] = k + 1;
                    }
                }
                let h = (u16_en(28) as i16, u16_en(30) as i16);
                if h.0 != i16::MIN {
                    self.suya_h = Some(h);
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
    ((ida_vuelta / 2 + 17).div_ceil(33) + 1).clamp(2, RETARDO_INICIAL)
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

    /// Dos consolas a 60 Hz con sus vblanks descolocados y una red que lleva los paquetes en orden (el repetidor va por TCP) con retraso variable.
    /// `nuevo`: con lo de `Holgura`, a 30 FPS y sin recuperar las esperas. Devuelve, por consola, los cuadros que no duraron 33 ms, las esperas, lo
    /// esperado, lo que tardó la pelea y el retardo del final.
    fn ritmo(nuevo: bool, ida: u32, varia: u32, corte: u32, semilla: u32) -> [[u32; 5]; 2] {
        const VB: u64 = 16_683;
        let mut s = semilla;
        let mut az = move || {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            s >> 4
        };
        struct C { prot: Protocolo, fase: u64, vc: u64, cambio: u64, libre: u64, deuda: u32, tick: bool, espera: Option<u64>, k: u32, parados: u32, frena: bool, enviado: u64, vistas: Vec<[Toma; 2]>, r: [u32; 5], antes: u64 }
        let r0 = retardo_para(ida * 2);
        let mut c: [C; 2] = [0, 1].map(|l| C { prot: Protocolo::nuevo(l, 7, r0), fase: [3_000, 11_000][l], vc: 0, cambio: 0, libre: [0, 45_000][l], deuda: 0, tick: false,
            espera: None, k: 0, parados: 0, frena: false, enviado: 0, vistas: Vec::new(), r: [0; 5], antes: 0 });
        let mut red: [std::collections::VecDeque<(u64, Vec<u8>)>; 2] = Default::default();
        let vcount = |t: u64, f: u64| (t + VB - f) / VB;
        const FIN: usize = 3000;
        let mut t = 0u64;
        while c.iter().any(|x| x.vistas.len() < FIN) {
            t += 250;
            assert!(t < 400_000_000, "parada");
            for l in 0..2 {
                let ms = (t / 1000) as u32;
                while red[l].front().is_some_and(|x| x.0 <= t) {
                    let d = red[l].pop_front().unwrap().1;
                    c[l].prot.recibir(&d, ms);
                }
                let mut enviar = false;
                let x = &mut c[l];
                if t < x.libre {
                    continue;
                }
                let vc = vcount(t, x.fase);
                if x.k == 0 && x.espera.is_none() {
                    // principio del cuadro: cuántos pasos
                    let pasados = (vc - x.vc) as u32;
                    let ef = if nuevo { sin_parados(pasados, core::mem::take(&mut x.parados)) } else { pasados };
                    let toca = ef + x.deuda;
                    let mut pasos = toca.clamp(1, 2);
                    x.vc = vc;
                    if pasos == 2 && x.tick {
                        pasos = 1;
                    }
                    x.deuda = toca.saturating_sub(pasos).min(4);
                    x.k = pasos;
                }
                let mut espera = false;
                while x.k > 0 {
                    if !x.tick {
                        if x.espera.is_none() {
                            x.prot.tomar(Toma { bits: x.prot.n * 2 + l as u32, sx: 0, sy: 0 });
                            enviar = true;
                            x.espera = Some(t);
                        }
                        let t0 = x.espera.unwrap();
                        let Some(q) = x.prot.listas() else { espera = true; break };
                        x.espera = None;
                        x.vistas.push(q);
                        x.r[1] += (t - t0 > 4_000) as u32;
                        x.r[2] += ((t - t0) / 1000) as u32;
                        if nuevo {
                            x.parados += (vc - vcount(t0, x.fase)) as u32;
                            x.prot.medir_holgura((t0 / 1000) as u32, ms);
                            x.frena |= x.prot.ajustar();
                        }
                        x.prot.avanzar();
                    }
                    x.tick = !x.tick;
                    x.k -= 1;
                }
                if espera && t - x.enviado >= 33_000 {
                    enviar = true;
                }
                if enviar {
                    x.enviado = t;
                    let mut p = [0; MAX_PAQUETE];
                    let n = x.prot.paquete(&mut p, ms);
                    let mas = if az() % 1000 < corte { 250 } else { 0 };
                    let cuando = (t + ((ida + az() % (varia + 1) + mas) * 1000) as u64).max(red[1 - l].back().map_or(0, |x| x.0));
                    red[1 - l].push_back((cuando, p[..n].to_vec()));
                }
                let x = &mut c[l];
                if !espera {
                    // el dibujo, y el cambio de búfer en su vblank
                    let listo = t + 9_000 + (az() % 5_000) as u64;
                    let v = if nuevo { 2 + core::mem::take(&mut x.frena) as u64 } else if x.deuda > 0 { 1 } else { 1 };
                    if v == 3 {
                        x.parados += 1;
                    }
                    let vb = vcount(listo, x.fase).max(x.cambio + v);
                    x.r[0] += (x.antes > 0 && vb - x.antes != if nuevo { 2 } else { 1 }) as u32;
                    x.antes = vb;
                    x.cambio = vb;
                    x.libre = listo.max((vb - 1) * VB + x.fase);
                    x.r[3] = (t / 1000) as u32;
                    x.r[4] = x.prot.retardo;
                }
            }
        }
        assert_eq!(c[0].vistas[..FIN], c[1].vistas[..FIN]);
        [c[0].r, c[1].r]
    }

    /// Lo que el usuario veía: con el ping subiendo y bajando, la pelea se paraba y corría sin parar.
    #[test]
    fn el_ritmo_no_se_corta() {
        for (ida, varia, corte) in [(30, 5, 0), (85, 30, 0), (85, 60, 2), (120, 60, 2), (60, 100, 0)] {
            let (mut v, mut n) = ([0u32; 5], [0u32; 5]);
            for semilla in [77, 1234, 99_999] {
                for (a, b) in ritmo(false, ida, varia, corte, semilla).iter().zip(ritmo(true, ida, varia, corte, semilla)) {
                    for i in 0..5 {
                        v[i] += a[i];
                        n[i] += b[i];
                    }
                }
            }
            println!("ida {ida}+{varia} corte {corte}: antes {:?}, ahora {:?} (cuadros a destiempo, esperas, ms esperados, ms en total, retardo)", v.map(|x| x / 6), n.map(|x| x / 6));
            assert!(n[1] * 2 <= v[1] + 60, "esperas");
            assert!(n[3] < 6 * 106_000, "va a camara lenta");
        }
    }

    /// El retardo cambia a mitad de la pelea sin que nadie pierda un botón ni las dos vean cosas distintas.
    #[test]
    fn el_retardo_cambia_sin_perder_botones() {
        let mut c = [Protocolo::nuevo(0, 7, 3), Protocolo::nuevo(1, 7, 3)];
        let (mut dados, mut vistos) = (0, 0);
        for k in 0..400u32 {
            c[0].retardo = [3, 5, 8, 2, 6][k as usize / 40 % 5];
            if k % 7 == 0 && k < 380 {
                c[0].apuntar(bit::BLAST_P);
                dados += 1;
            }
            let mut p = [0; MAX_PAQUETE];
            for l in 0..2 {
                c[l].tomar(Toma { bits: bit::GUARDIA, sx: 5, sy: 0 });
                let n = c[l].paquete(&mut p, k);
                c[1 - l].recibir(&p[..n], k);
            }
            let (a, b) = (c[0].listas().unwrap(), c[1].listas().unwrap());
            assert_eq!(a, b);
            vistos += (a[0].bits & bit::BLAST_P != 0) as u32;
            assert!(k < 3 || a[0].bits & bit::GUARDIA != 0);
            c.iter_mut().for_each(|x| x.avanzar());
        }
        assert_eq!(dados, vistos);
    }

    #[test]
    fn retardos() {
        assert_eq!([0, 5, 40, 80, 150, 900].map(retardo_para), [2, 2, 3, 3, 4, 6]);
    }
}
