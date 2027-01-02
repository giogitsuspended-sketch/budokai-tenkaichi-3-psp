//! Pruebas rápidas (herramienta de depuración del port, no existe en el juego): configuraciones de combate guardadas
//! en `pruebas.txt` junto al EBOOT, para entrar a un combate concreto sin pasar por los menús.
//!
//! Formato (una sección por prueba; `#` o `;` empiezan un comentario; mayúsculas indiferentes):
//!
//! ```text
//! [ssj_vs_cell]
//! p1 = 12            # personaje: índice del plantel (0 = el primero) o nombre (o parte de él)
//! p1_forma = 1       # índice de la forma (0 = base) o nombre
//! p1_traje = 0       # 0..3
//! p1_danado = no
//! p2 = Cell          # lo mismo para el Player 2 (p2_forma, p2_traje, p2_danado)
//! modo = agresivo    # pasivo | guardia | agresivo
//! dificultad = 4     # 0..4 o nombre ("Muy dificil")
//! mapa = 3           # índice del escenario del juego, "llanura" o nombre; el cielo lo sigue
//! cielo = no         # opcional: índice, nombre o "no" (sin cielo)
//! debug = si
//! contorno_completo = si  # contorno con las líneas de dentro (no = solo la silueta)
//! auto = si          # la primera con auto = si arranca sola al encender
//! asalto = si        # con las entradas, el K.O. que acaba el combate y las poses (en las pruebas, no por defecto)
//! ready = no         # sin la espera del "Ready" / "Fight!": se pelea desde el primer paso
//! medir_ge = si      # la medida automática del GE (graficos/medida_ge.rs): resultados en registro.txt
//! medir_lectura = si # cuánto tarda la tarjeta en leer un mapa (datos/medida_lectura.rs): medida_lectura.txt
//! carteles = si      # mostrar los carteles "Ready" / "Fight!" (en las pruebas se ocultan por defecto)
//! cpu1 = si          # la consola lleva también al P1 (en modo agresivo): consola contra consola
//! modo_batalla = 6   # el modo del juego: 5 lección (con `leccion = 0..37`), 6 entrenamiento, 7 demostración; con `asalto = si`
//! p1_ki = max        # ki inicial: max o 0..100000 (p2_ki solo en modo agresivo)
//! p1_blast = max     # barras de Blast iniciales: max o 0..6
//! p1_max_power = si  # empieza en Max Power
//! choque_boton = si  # los choques con □, como el ajuste «Clashes» del menú
//! p1_infinito = si   # ki y barras se rellenan cada paso
//! p1_tecnica = ultimate  # la pulsa sola al empezar: blast1_1, blast1_2, blast2_1, blast2_2, ultimate (o 0..4),
//!                        # kiblast, transformar
//! ```
//!
//! Señal de fin (`Fin`): tras un ataque del P1, con el combate quieto 1 s, main.rs escribe `fin_prueba.txt`; la espera
//! `probar_ppsspp.ps1 -Prueba` para capturar y cerrar PPSSPP.
//!
//! `auto.txt` (una línea con el nombre de una prueba) tiene prioridad sobre `auto = si`: lo escribe
//! `Logic/herramientas/probar_ppsspp.ps1 -Prueba <nombre>` y lo borra al terminar.
//!
//! Este archivo solo interpreta el texto (sin nada de la PSP salvo `leer`), así lo prueba el simulador. La aplicación a
//! la `App` está en `menu::lanzar_prueba`.

use crate::objetos::Objetos;
use crate::reglas::Reglas;

pub const MAX_PRUEBAS: usize = 16;
/// Largo máximo de un nombre de prueba o de un valor de texto.
pub const LARGO: usize = 32;
/// Tamaño máximo de `pruebas.txt`.
pub const TAM_ARCHIVO: usize = 8192;
/// Líneas con error que se recuerdan (para el registro).
pub const MAX_ERRORES: usize = 8;

/// Valor de una clave: nada (no estaba en la sección), un número o un texto (nombre que se busca al aplicar).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Valor {
    Nada,
    Num(u32),
    Texto([u8; LARGO], u8),
}

impl Valor {
    fn de(v: &[u8]) -> Valor {
        if !v.is_empty() && v.iter().all(|c| c.is_ascii_digit()) && v.len() <= 9 {
            let mut n = 0u32;
            for c in v {
                n = n * 10 + (c - b'0') as u32;
            }
            return Valor::Num(n);
        }
        let mut t = [0u8; LARGO];
        let n = v.len().min(LARGO);
        t[..n].copy_from_slice(&v[..n]);
        Valor::Texto(t, n as u8)
    }

    /// El texto del valor (vacío si no es texto).
    pub fn texto(&self) -> &[u8] {
        match self {
            Valor::Texto(t, n) => &t[..*n as usize],
            _ => &[],
        }
    }

    /// Índice dentro de `nombres`: el número tal cual (si cabe) o el primer nombre igual al texto (sin distinguir
    /// mayúsculas) y, si no hay ninguno igual, el primero que lo contiene.
    pub fn buscar<'a>(&self, nombres: impl Iterator<Item = &'a str> + Clone) -> Option<usize> {
        match *self {
            Valor::Nada => None,
            Valor::Num(n) => {
                let n = n as usize;
                if n < nombres.count() { Some(n) } else { None }
            }
            Valor::Texto(..) => {
                let t = self.texto();
                nombres.clone().position(|s| s.as_bytes().eq_ignore_ascii_case(t))
                    .or_else(|| nombres.clone().position(|s| contiene(s.as_bytes(), t)))
            }
        }
    }

    /// Sí / no ("si", "sí", "s", "yes", "true", "1" / "no", "n", "false", "0").
    pub fn bool(&self) -> Option<bool> {
        match *self {
            Valor::Num(1) => Some(true),
            Valor::Num(0) => Some(false),
            Valor::Texto(..) => {
                let t = self.texto();
                if ["si", "s\u{ed}", "s", "yes", "y", "true"].iter().any(|s| s.as_bytes().eq_ignore_ascii_case(t)) {
                    Some(true)
                } else if ["no", "n", "false"].iter().any(|s| s.as_bytes().eq_ignore_ascii_case(t)) {
                    Some(false)
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// Igual a una palabra (sin distinguir mayúsculas).
    pub fn es(&self, s: &str) -> bool {
        matches!(self, Valor::Texto(..)) && self.texto().eq_ignore_ascii_case(s.as_bytes())
    }
}

/// `t` aparece dentro de `s` (sin distinguir mayúsculas).
fn contiene(s: &[u8], t: &[u8]) -> bool {
    !t.is_empty() && t.len() <= s.len() && s.windows(t.len()).any(|w| w.eq_ignore_ascii_case(t))
}

/// Cantidad inicial de ki o de barras de Blast: el máximo o un número.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cant {
    Max,
    N(u32),
}

/// Lo que la prueba hace al empezar el combate (`p1_tecnica`): una técnica de las ranuras 0..4 (0 / 1 habilidades
/// Blast 1, 2 / 3 Blast 2, 4 Ultimate), un ki blast o la transformación. Se pulsa como el jugador (`entrada_tecnica`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tecnica {
    Ranura(u8),
    KiBlast,
    Transformar,
}

impl Tecnica {
    pub fn nombre(&self) -> &'static str {
        match self {
            Tecnica::Ranura(0) => "blast1_1",
            Tecnica::Ranura(1) => "blast1_2",
            Tecnica::Ranura(2) => "blast2_1",
            Tecnica::Ranura(3) => "blast2_2",
            Tecnica::Ranura(_) => "ultimate",
            Tecnica::KiBlast => "kiblast",
            Tecnica::Transformar => "transformar",
        }
    }
}

/// Ki y barras de un lado al empezar el combate (`p1_ki`, `p1_blast`, `p1_max_power`, `p1_infinito`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Recursos {
    pub ki: Option<Cant>,
    pub blast: Option<Cant>,
    /// None = solo si la técnica automática es la Ultimate (BtlAct_CanUseTechnique: la Ultimate pide Max Power)
    pub max_power: Option<bool>,
    /// ki y barras se rellenan en cada paso (para probar todo el set sin quedarse sin ki)
    pub infinito: bool,
}

impl Recursos {
    pub const NADA: Recursos = Recursos { ki: None, blast: None, max_power: None, infinito: false };
}

/// La parte de la prueba que actúa dentro del combate (la guarda `App::combate`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Combate {
    /// false = sin la espera del "Ready" / "Fight!": se puede actuar desde el primer paso.
    pub ready: bool,
    /// [P1, P2]; el P2 solo en modo agresivo (el rival pasivo no tiene ki).
    pub r: [Recursos; 2],
    /// Técnica del P1 en cuanto se puede pelear.
    pub tecnica: Option<Tecnica>,
    /// `carteles`: mostrar los carteles "Ready" / "Fight!" del HUD (HudNotice_Show 0 / 1). None = ocultos en los combates
    /// de una prueba.
    pub carteles: Option<bool>,
    /// `asalto`: con las entradas y el final del combate (combate/asalto.rs). None = no en los combates de una prueba.
    pub asalto: Option<bool>,
    /// El combate lo lanzó una prueba de pruebas.txt (no el menú Test de batalla): carteles y señal de fin.
    pub prueba: bool,
    /// `medir_ge`: el combate es la medida automática del GE (graficos/medida_ge.rs).
    pub medir_ge: bool,
    /// `medir_cpu`: el combate es la medida de la CPU por partes (graficos/medida_cpu.rs).
    pub medir_cpu: bool,
    /// `medir_lectura`: mide cuánto tarda la tarjeta en leer un mapa (datos/medida_lectura.rs).
    pub medir_lectura: bool,
    /// `rompe`: cada 2 s se rompe solo el objeto rompible entero más cercano al rival (para ver las roturas).
    pub rompe: bool,
    /// `vuelta`: la cámara da vueltas en alto alrededor del escenario (para ver el suelo y los impostores).
    pub vuelta: bool,
    /// Límite de tiempo, botones, cámara y sonido (combate/reglas.rs): `tiempo` = 0..5, `camara` = 0..2, `temblor`, `mono`,
    /// `locutor` = 0..7 y `botones` = cuatro cifras, la acción de ○, ×, □ y △ (0 pelea, 1 impulso, 2 guardia, 3 ki).
    pub reglas: Reglas,
    /// `queda`: segundos que le quedan al reloj al empezar.
    pub queda: Option<u16>,
    /// `tecla` (hasta 24 líneas): un botón que se pulsa solo, para probar los menús. Décimas de segundo desde que empieza el
    /// combate × 100, más el botón: 1 a 4 la cruceta (arriba, abajo, izquierda, derecha), 5 ×, 6 ○, 7 □, 8 △, 9 START.
    pub teclas: [u32; 24],
    /// Los equipos de los dos lados, con el que empieza dentro (`equipo1` y `equipo2`: los que esperan, separados por comas,
    /// cada uno `personaje` o `personaje:forma`; los pone MenuPSP en una pelea suya). Sin ellos, uno contra uno.
    pub equipos: [Plantilla; 2],
    /// Los objetos Z de cada uno, en el orden de su equipo (combate/objetos.rs; `objetos1` y `objetos2`: los de cada uno separados por
    /// `/`, como los lee `Objetos::leer`).
    pub objetos: [[Objetos; 5]; 2],
    /// `historia`: el número del guion que lleva la pelea (combate/guia.rs), y su dificultad (0 a 2).
    pub historia: Option<(u8, u8)>,
    /// El aiType de cada uno del P2 (su objeto de IA); -1, sin él.
    pub tipos_ia: [i32; 5],
    /// `cpu1 = si`: también al P1 lo lleva la consola (`cpu::Piloto`); los aiType de los suyos.
    pub cpu1: bool,
    pub tipos_ia1: [i32; 5],
    /// `modo_batalla`: BattleRule.mode. 0 el duelo, 2 y 4 sin menú del resultado (misiones y torneos), 5 la práctica de una lección, 6 el
    /// entrenamiento y 7 la demostración del título.
    pub modo: u8,
    /// `leccion`: cuál (0 a 37), en el modo 5.
    pub leccion: u8,
    /// La vida con la que empieza cada uno, en tanto por ciento (BattleMember.health).
    pub vida: [[u8; 5]; 2],
}

/// Un equipo por hacer: (personaje, forma, traje, dañado) de cada uno, y quién empieza.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Plantilla {
    pub m: [(u16, u8, u8, bool); 5],
    pub n: u8,
    pub primero: u8,
}

impl Plantilla {
    pub const NADIE: Plantilla = Plantilla { m: [(0, 0, 0, false); 5], n: 0, primero: 0 };

    /// Los que esperan detrás de quien elige la prueba (que ocupa el sitio 0).
    fn leer(v: &str) -> Option<Plantilla> {
        let mut l = Plantilla { n: 1, ..Plantilla::NADIE };
        for x in v.split(',') {
            let mut c = x.trim().split(':');
            let pers = c.next()?.parse().ok()?;
            let forma = c.next().map_or(Some(0), |f| f.parse().ok())?;
            *l.m.get_mut(l.n as usize)? = (pers, forma, 0, false);
            l.n += 1;
        }
        Some(l)
    }
}

impl Combate {
    /// Un combate como los del menú Test de batalla.
    pub const NORMAL: Combate =
        Combate { ready: true, r: [Recursos::NADA; 2], tecnica: None, carteles: None, asalto: None, prueba: false, medir_ge: false, medir_cpu: false, medir_lectura: false, rompe: false, vuelta: false,
            reglas: Reglas::NORMAL, queda: None, teclas: [0; 24], equipos: [Plantilla::NADIE; 2],
            objetos: [[Objetos::NADA; 5]; 2], historia: None, tipos_ia: [-1; 5], cpu1: false, tipos_ia1: [-1; 5], modo: 0, leccion: 0, vida: [[100; 5]; 2] };

    /// El botón (1..9) que `tecla` tiene pulsado en el paso `n` de 60 Hz: 0.1 s cada uno.
    pub fn tecla(&self, n: u32) -> Option<u32> {
        self.teclas.iter().find(|&&t| t != 0 && t / 100 == n / 6).map(|t| t % 100)
    }

    /// Sin los carteles "Ready" / "Fight!": en una prueba, salvo `carteles = si`.
    pub fn ocultar_carteles(&self) -> bool {
        self.prueba && !self.carteles.unwrap_or(false)
    }

    /// Con las entradas, el K.O. que acaba el combate y las poses: los del menú, o una prueba con `asalto = si`.
    pub fn con_asalto(&self) -> bool {
        self.asalto.unwrap_or(!self.prueba)
    }
}

/// Pasos de 60 Hz que puede durar una habilidad de la batería antes de pasar a la siguiente (20 s).
pub const PASOS_TOPE_BATERIA: u32 = 20 * 60;

/// Batería de habilidades (`bateria = si`): personaje, forma y ranura en curso. Cada ranura es un combate nuevo con
/// esa técnica automática; al acabar (señal de fin o `PASOS_TOPE_BATERIA`) pasa a la siguiente.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Bateria {
    pub pers: usize,
    pub forma: usize,
    pub ranura: u8,
    /// último personaje (incluido)
    pub hasta: usize,
    /// recorrer todas las formas (si no, solo la del principio en cada personaje)
    pub formas: bool,
    /// solo esta ranura en cada forma (`bateria_ranura`); None = las cinco
    pub solo: Option<u8>,
    /// cuántas habilidades van (la que está en curso incluida)
    pub n: u32,
}

impl Bateria {
    /// Pasa a la habilidad siguiente: ranura 0..4 (o solo `solo`), luego la forma siguiente, luego el personaje siguiente
    /// (forma 0, o la del principio si no se recorren las formas, ajustada a las que tenga). `formas_de(p)`: formas del personaje p.
    /// false = no queda ninguna.
    pub fn avanzar(&mut self, formas_de: impl Fn(usize) -> usize) -> bool {
        let primera = self.solo.unwrap_or(0);
        if self.solo.is_none() && self.ranura < 4 {
            self.ranura += 1;
        } else if self.formas && self.forma + 1 < formas_de(self.pers) {
            self.ranura = primera;
            self.forma += 1;
        } else {
            if self.pers >= self.hasta {
                return false;
            }
            self.pers += 1;
            self.ranura = primera;
            self.forma = if self.formas { 0 } else { self.forma.min(formas_de(self.pers).saturating_sub(1)) };
        }
        self.n += 1;
        true
    }
}

/// Tipo de una técnica de las ranuras 2..4 (BtlSuper_GetType, `batalla::Tec::tipo`).
pub fn tipo_tecnica(tipo: i8) -> &'static str {
    match tipo {
        0 | 7 => "rayo",
        1 => "rayo en 2 fases",
        2 => "rayo cargable",
        3 => "disparos repetidos",
        4 | 5 | 6 | 10 => "rush",
        8 => "agarre",
        9 => "rayo con teletransporte",
        _ => "desconocido",
    }
}

/// Tipo de una habilidad de las ranuras 0 / 1 (BtlSkill_GetSequence, `batalla::Hab::secuencia`).
pub fn tipo_habilidad(secuencia: i8) -> &'static str {
    match secuencia {
        0 => "habilidad normal",
        1 => "habilidad con teletransporte",
        2 => "habilidad instantanea (sin animacion)",
        _ => "habilidad desconocida",
    }
}

/// Pasos de 60 Hz quietos tras un ataque antes de dar la señal de fin (1 s).
pub const PASOS_CALMA: u32 = 60;

/// Señal de fin de los ataques de una prueba (`fin_prueba.txt`, la espera `probar_ppsspp.ps1 -Prueba`): tras un ataque
/// del P1 (la técnica automática o lo que pulse el script), cuando el combate lleva `PASOS_CALMA` pasos quieto.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fin {
    /// hubo un ataque que aún no terminó en calma
    visto: bool,
    quieto: u32,
    /// señales dadas en este combate
    pub n: u32,
}

impl Fin {
    pub const fn nuevo() -> Self {
        Fin { visto: false, quieto: 0, n: 0 }
    }

    /// Un paso del combate en marcha: `atacando` = la técnica automática sigue pulsando o el P1 está en una acción que no
    /// es libre (ataque, técnica, dash...); `calma` = el P1 libre y sin proyectiles y el rival quieto o derribado. Solo
    /// un ataque del P1 arma la señal (el rival moviéndose solo no). true = toca dar la señal (una vez por ataque).
    /// Hay un ataque visto que aún no acabó en calma.
    pub fn armado(&self) -> bool {
        self.visto
    }

    pub fn paso(&mut self, atacando: bool, calma: bool) -> bool {
        if atacando {
            self.visto = true;
            self.quieto = 0;
            return false;
        }
        if !self.visto {
            return false;
        }
        if !calma {
            self.quieto = 0;
            return false;
        }
        self.quieto += 1;
        if self.quieto >= PASOS_CALMA {
            self.visto = false;
            self.quieto = 0;
            self.n += 1;
            return true;
        }
        false
    }
}

/// Pone el ki, las barras y el Max Power de `r` en `b` (al empezar el combate). `ultimate`: la técnica automática de
/// este lado es la Ultimate (sin `max_power` dicho, empieza en Max Power).
pub fn aplicar_recursos(r: &Recursos, b: &mut crate::batalla::Batalla, ultimate: bool) {
    match r.ki {
        Some(Cant::Max) => b.ki = crate::batalla::KI_MAX,
        Some(Cant::N(n)) => b.ki = (n as f32).min(crate::batalla::KI_MAX),
        None => {}
    }
    match r.blast {
        Some(Cant::Max) => b.blast = b.blast_max,
        Some(Cant::N(n)) => b.blast = (n.min(100) as i32 * 100000).min(b.blast_max),
        None => {}
    }
    if r.max_power.unwrap_or(ultimate) {
        // BtlAct_ChargeHandler al llenar la barra (+0x1C = 30000, flag 6), sin gastar el stock
        b.max_power = 30000;
        b.potenciado = true;
    }
}

/// `p1_infinito`: ki y barras al máximo (cada paso del combate).
pub fn recursos_infinitos(r: &Recursos, b: &mut crate::batalla::Batalla) {
    if r.infinito {
        b.ki = crate::batalla::KI_MAX;
        b.blast = b.blast_max;
    }
}

/// Entrada del jugador en el paso `t` de la técnica automática (0 = el primer paso con el combate en marcha); None =
/// terminada. Las mismas pulsaciones que el mando (Docs/controles_psp.md): L mantenido, luego L + [↑ / ↓] + △ (ranuras
/// 2..4) u ○ (habilidades 0 / 1); △ solo (ki blast: sale al soltarlo); SELECT (transformación).
pub fn entrada_tecnica(tec: Tecnica, t: u32) -> Option<crate::batalla::Entrada> {
    use crate::batalla::Entrada;
    match tec {
        Tecnica::Ranura(r) => {
            let sy = match r {
                1 | 3 => -1.0,
                4 => 1.0,
                _ => 0.0,
            };
            let triangulo = r >= 2;
            match t {
                0 => Some(Entrada { carga: true, ..Default::default() }),
                1 | 2 => Some(Entrada {
                    carga: true,
                    sy,
                    blast: triangulo,
                    blast_p: triangulo && t == 1,
                    guardia: !triangulo,
                    ..Default::default()
                }),
                3..=5 => Some(Entrada::default()),
                _ => None,
            }
        }
        Tecnica::KiBlast => match t {
            0 | 1 => Some(Entrada { blast: true, blast_p: t == 0, ..Default::default() }),
            2..=4 => Some(Entrada::default()),
            _ => None,
        },
        Tecnica::Transformar => match t {
            0 => Some(Entrada { transformar_p: true, ..Default::default() }),
            1..=3 => Some(Entrada::default()),
            _ => None,
        },
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modo {
    Pasivo,
    Guardia,
    Agresivo,
}

/// Un lado del combate.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Lado {
    pub personaje: Valor,
    pub forma: Valor,
    pub traje: Option<u8>,
    pub danado: Option<bool>,
}

impl Lado {
    const fn nuevo() -> Self {
        Lado { personaje: Valor::Nada, forma: Valor::Nada, traje: None, danado: None }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Prueba {
    pub nombre: [u8; LARGO],
    pub largo: u8,
    pub p: [Lado; 2],
    pub modo: Modo,
    pub dificultad: Valor,
    pub mapa: Valor,
    pub cielo: Valor,
    pub debug: Option<bool>,
    pub contorno: Option<bool>,
    pub auto: bool,
    /// ready, ki y barras, técnica automática.
    pub combate: Combate,
    /// `bateria = si`: todas las habilidades (ranuras 0..4) de cada forma de cada personaje desde `p1` hasta
    /// `bateria_hasta` (incluido; sin él, el último); `bateria_formas = no`: solo la forma de `p1_forma`.
    /// `bateria_ranura = N` (0..4): solo esa ranura.
    pub bateria: bool,
    pub bateria_hasta: Valor,
    pub bateria_formas: bool,
    pub bateria_ranura: Option<u8>,
}

impl Prueba {
    pub const fn nueva() -> Self {
        Prueba {
            nombre: [0; LARGO],
            largo: 0,
            p: [Lado::nuevo(); 2],
            modo: Modo::Pasivo,
            dificultad: Valor::Nada,
            mapa: Valor::Nada,
            cielo: Valor::Nada,
            debug: None,
            contorno: None,
            auto: false,
            combate: Combate::NORMAL,
            bateria: false,
            bateria_hasta: Valor::Nada,
            bateria_formas: true,
            bateria_ranura: None,
        }
    }
    pub fn nombre(&self) -> &str {
        core::str::from_utf8(&self.nombre[..self.largo as usize]).unwrap_or("?")
    }
}

/// Resultado de leer el archivo: las pruebas y las líneas que no se entendieron.
pub struct Lista {
    pub pruebas: [Prueba; MAX_PRUEBAS],
    pub n: usize,
    pub errores: [u16; MAX_ERRORES],
    pub n_errores: usize,
}

impl Lista {
    pub const fn nueva() -> Self {
        Lista { pruebas: [Prueba::nueva(); MAX_PRUEBAS], n: 0, errores: [0; MAX_ERRORES], n_errores: 0 }
    }

    fn error(&mut self, linea: usize) {
        if self.n_errores < MAX_ERRORES {
            self.errores[self.n_errores] = linea as u16;
        }
        self.n_errores += 1;
    }

    pub fn lista(&self) -> &[Prueba] {
        &self.pruebas[..self.n]
    }

    /// La prueba que arranca sola: la de `auto` (nombre exacto, sin distinguir mayúsculas) o la primera con
    /// `auto = si`.
    pub fn automatica(&self, auto: Option<&[u8]>) -> Option<usize> {
        match auto {
            Some(n) => self.lista().iter().position(|p| p.nombre().as_bytes().eq_ignore_ascii_case(n)),
            None => self.lista().iter().position(|p| p.auto),
        }
    }

    /// Lee el texto de `pruebas.txt`. Una sección nueva cuando ya hay `MAX_PRUEBAS` cuenta como error.
    pub fn leer(&mut self, texto: &[u8]) {
        self.n = 0;
        self.n_errores = 0;
        self.anadir(texto);
    }

    /// Lee más secciones a continuación de las que ya hay (las de `auto.txt`).
    pub fn anadir(&mut self, texto: &[u8]) {
        // `actual`: índice de la sección abierta (None = antes de la primera o tras una que no cabía)
        let mut actual: Option<usize> = None;
        let texto = texto.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(texto);
        for (i, l) in texto.split(|&c| c == b'\n').enumerate() {
            let num = i + 1;
            let l = match l.iter().position(|&c| c == b'#' || c == b';') {
                Some(k) => &l[..k],
                None => l,
            };
            let l = l.trim_ascii();
            if l.is_empty() {
                continue;
            }
            if l[0] == b'[' {
                let Some(nombre) = l.strip_prefix(b"[").and_then(|r| r.strip_suffix(b"]")).map(|s| s.trim_ascii())
                else {
                    self.error(num);
                    actual = None;
                    continue;
                };
                if nombre.is_empty() || self.n >= MAX_PRUEBAS || core::str::from_utf8(nombre).is_err() {
                    self.error(num);
                    actual = None;
                    continue;
                }
                let mut p = Prueba::nueva();
                // corta en un límite de carácter UTF-8 para que el nombre siga siendo texto válido
                let mut n = nombre.len().min(LARGO);
                while n > 0 && core::str::from_utf8(&nombre[..n]).is_err() {
                    n -= 1;
                }
                p.nombre[..n].copy_from_slice(&nombre[..n]);
                p.largo = n as u8;
                self.pruebas[self.n] = p;
                actual = Some(self.n);
                self.n += 1;
                continue;
            }
            let (Some(k), Some(eq)) = (actual, l.iter().position(|&c| c == b'=')) else {
                self.error(num);
                continue;
            };
            let clave = l[..eq].trim_ascii();
            let v = Valor::de(l[eq + 1..].trim_ascii());
            if !aplicar_clave(&mut self.pruebas[k], clave, v) {
                self.error(num);
            }
        }
    }
}

/// Guarda `v` en la clave `clave` de `p`. Falso si la clave no existe o el valor no vale para ella.
fn aplicar_clave(p: &mut Prueba, clave: &[u8], v: Valor) -> bool {
    let es = |s: &str| clave.eq_ignore_ascii_case(s.as_bytes());
    for (lado, pre) in [(0usize, "p1"), (1, "p2")] {
        if !(clave.len() >= 2 && clave[..2].eq_ignore_ascii_case(pre.as_bytes())) {
            continue;
        }
        let resto = &clave[2..];
        let r = |s: &str| resto.eq_ignore_ascii_case(s.as_bytes());
        let rec = &mut p.combate.r[lado];
        if r("_ki") || r("_blast") {
            let c = match v {
                Valor::Num(n) => Cant::N(n),
                _ if v.es("max") => Cant::Max,
                _ => return false,
            };
            if r("_ki") {
                rec.ki = Some(c);
            } else {
                rec.blast = Some(c);
            }
            return true;
        } else if r("_max_power") || r("_infinito") {
            let Some(b) = v.bool() else { return false };
            if r("_max_power") {
                rec.max_power = Some(b);
            } else {
                rec.infinito = b;
            }
            return true;
        } else if r("_tecnica") {
            // solo el P1: el P2 lo mueve la IA (o es el rival pasivo)
            if lado != 0 {
                return false;
            }
            p.combate.tecnica = match v {
                Valor::Num(n @ 0..=4) => Some(Tecnica::Ranura(n as u8)),
                _ if v.es("blast1_1") || v.es("habilidad1") => Some(Tecnica::Ranura(0)),
                _ if v.es("blast1_2") || v.es("habilidad2") => Some(Tecnica::Ranura(1)),
                _ if v.es("blast2_1") => Some(Tecnica::Ranura(2)),
                _ if v.es("blast2_2") => Some(Tecnica::Ranura(3)),
                _ if v.es("ultimate") || v.es("ult") => Some(Tecnica::Ranura(4)),
                _ if v.es("kiblast") || v.es("ki_blast") => Some(Tecnica::KiBlast),
                _ if v.es("transformar") || v.es("transformacion") => Some(Tecnica::Transformar),
                _ if v.bool() == Some(false) => None,
                _ => return false,
            };
            return true;
        }
        let l = &mut p.p[lado];
        if r("") {
            l.personaje = v;
        } else if r("_forma") {
            l.forma = v;
        } else if r("_traje") {
            match v {
                Valor::Num(n @ 0..=3) => l.traje = Some(n as u8),
                _ => return false,
            }
        } else if r("_danado") {
            match v.bool() {
                Some(b) => l.danado = Some(b),
                None => return false,
            }
        } else {
            return false;
        }
        return true;
    }
    if es("modo") {
        p.modo = if v.es("pasivo") {
            Modo::Pasivo
        } else if v.es("guardia") {
            Modo::Guardia
        } else if v.es("agresivo") {
            Modo::Agresivo
        } else {
            return false;
        };
    } else if es("dificultad") {
        p.dificultad = v;
    } else if es("mapa") {
        p.mapa = v;
    } else if es("cielo") {
        p.cielo = v;
    } else if es("contorno_completo") {
        match v.bool() {
            Some(b) => p.contorno = Some(b),
            None => return false,
        }
    } else if es("debug") {
        match v.bool() {
            Some(b) => p.debug = Some(b),
            None => return false,
        }
    } else if es("bateria") || es("bateria_formas") {
        let Some(b) = v.bool() else { return false };
        if es("bateria") {
            p.bateria = b;
        } else {
            p.bateria_formas = b;
        }
    } else if es("bateria_hasta") {
        p.bateria_hasta = v;
    } else if es("bateria_ranura") {
        match v {
            Valor::Num(n) if n <= 4 => p.bateria_ranura = Some(n as u8),
            _ => return false,
        }
    } else if es("tiempo") || es("camara") || es("locutor") || es("botones") || es("queda") {
        let Valor::Num(n) = v else { return false };
        let g = &mut p.combate.reglas;
        match n {
            0..=5 if es("tiempo") => g.limite = n as u8,
            0..=2 if es("camara") => g.camara = n as u8,
            0..=7 if es("locutor") => g.locutor = n as u8,
            0..=240 if es("queda") => p.combate.queda = Some(n as u16),
            123..=3210 if es("botones") => g.botones = [n / 1000, n / 100 % 10, n / 10 % 10, n % 10].map(|x| x as u8),
            _ => return false,
        }
    } else if es("objetos1") || es("objetos2") {
        let lado = &mut p.combate.objetos[es("objetos2") as usize];
        match &v {
            // solo cifras: una habilidad (en hexadecimal, así que cada cifra vale 16)
            Valor::Num(n) if *n < 80 => {
                let n = n / 10 * 16 + n % 10;
                lado[0].hab[(n >> 5) as usize] |= 1 << (n & 31);
            }
            Valor::Texto(t, n) => {
                for (o, x) in lado.iter_mut().zip(core::str::from_utf8(&t[..*n as usize]).unwrap_or("?").split('/')) {
                    let Some(l) = Objetos::leer(x) else { return false };
                    *o = l;
                }
            }
            _ => return false,
        }
    } else if es("equipo1") || es("equipo2") {
        let texto = match &v {
            Valor::Texto(t, n) => core::str::from_utf8(&t[..*n as usize]).unwrap_or(""),
            _ => "",
        };
        let uno = if let Valor::Num(n) = v {
            Some(Plantilla { m: [(0, 0, 0, false), (n as u16, 0, 0, false), (0, 0, 0, false), (0, 0, 0, false), (0, 0, 0, false)],
                n: 2, primero: 0 })
        } else {
            Plantilla::leer(texto)
        };
        let Some(l) = uno else { return false };
        p.combate.equipos[es("equipo2") as usize] = l;
    } else if es("tecla") {
        let Valor::Num(n) = v else { return false };
        let Some(t) = p.combate.teclas.iter_mut().find(|t| **t == 0).filter(|_| (1..=9).contains(&(n % 100))) else {
            return false;
        };
        *t = n;
    } else if es("cpu1") {
        let Some(b) = v.bool() else { return false };
        p.combate.cpu1 = b;
    } else if es("modo_batalla") || es("leccion") {
        match v {
            Valor::Num(n) if es("leccion") && n < 38 => p.combate.leccion = n as u8,
            Valor::Num(n) if es("modo_batalla") && n < 8 => p.combate.modo = n as u8,
            _ => return false,
        }
    } else if es("temblor") || es("mono") || es("japones") || es("choque_boton") {
        let Some(b) = v.bool() else { return false };
        if es("mono") {
            p.combate.reglas.mono = b;
        } else if es("choque_boton") {
            p.combate.reglas.choque_boton = b;
        } else if es("japones") {
            p.combate.reglas.japones = b;
        } else {
            p.combate.reglas.temblor = b;
        }
    } else if es("carteles") {
        match v.bool() {
            Some(b) => p.combate.carteles = Some(b),
            None => return false,
        }
    } else if es("vuelta") {
        match v.bool() {
            Some(b) => p.combate.vuelta = b,
            None => return false,
        }
    } else if es("historia") {
        match v {
            Valor::Num(n) if n < 48 => p.combate.historia = Some((n as u8, 0)),
            _ => return false,
        }
    } else if es("rompe") {
        match v.bool() {
            Some(b) => p.combate.rompe = b,
            None => return false,
        }
    } else if es("medir_cpu") {
        match v.bool() {
            Some(b) => p.combate.medir_cpu = b,
            None => return false,
        }
    } else if es("medir_lectura") {
        match v.bool() {
            Some(b) => p.combate.medir_lectura = b,
            None => return false,
        }
    } else if es("medir_ge") {
        match v.bool() {
            Some(b) => p.combate.medir_ge = b,
            None => return false,
        }
    } else if es("asalto") {
        match v.bool() {
            Some(b) => p.combate.asalto = Some(b),
            None => return false,
        }
    } else if es("ready") {
        match v.bool() {
            Some(b) => p.combate.ready = b,
            None => return false,
        }
    } else if es("auto") {
        match v.bool() {
            Some(b) => p.auto = b,
            None => return false,
        }
    } else {
        return false;
    }
    true
}

/// Las pruebas leídas de `pruebas.txt` (en `static`: no van a la pila de psp_main_inner).
pub static mut LISTA: Lista = Lista::nueva();
static mut BUF: [u8; TAM_ARCHIVO] = [0; TAM_ARCHIVO];

/// (Re)lee `pruebas.txt` en `LISTA` y el nombre de `auto.txt` (si existe) en `auto`. Devuelve si había
/// `pruebas.txt` (sin él, o si no cabe en `TAM_ARCHIVO`, la lista queda vacía) y el largo del nombre automático.
pub fn cargar(auto: &mut [u8; LARGO]) -> (bool, Option<usize>) {
    let (lista, buf) = unsafe { (&mut *(&raw mut LISTA), &mut *(&raw mut BUF)) };
    let hay = match leer(b"pruebas.txt\0", buf) {
        Some(n) => {
            lista.leer(&buf[..n]);
            true
        }
        None => {
            lista.leer(&[]);
            false
        }
    };
    let auto_n = leer(b"auto.txt\0", buf).map(|n| {
        let t = buf[..n].trim_ascii();
        let t = t.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(t).trim_ascii();
        if t.contains(&b'[') {
            // auto.txt con sus propias secciones (lo escribe Logic/herramientas/test_habilidades.ps1): se añaden a la
            // lista y la automática es la primera de ellas
            let antes = lista.n;
            lista.anadir(t);
            match lista.lista().get(antes) {
                Some(p) => {
                    let k = p.largo as usize;
                    auto[..k].copy_from_slice(&p.nombre[..k]);
                    k
                }
                None => 0,
            }
        } else {
            let k = t.len().min(LARGO);
            auto[..k].copy_from_slice(&t[..k]);
            k
        }
    });
    (hay, auto_n)
}

/// Lee `ruta` (terminada en 0) entero en `buf`; los bytes leídos o None si no existe o no cabe.
pub fn leer(ruta: &[u8], buf: &mut [u8]) -> Option<usize> {
    use psp::sys::{self, IoOpenFlags};
    unsafe {
        let fd = crate::mods::abrir(ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return None;
        }
        let n = sys::sceIoRead(fd, buf.as_mut_ptr() as *mut core::ffi::c_void, buf.len() as u32);
        sys::sceIoClose(fd);
        if n < 0 || n as usize >= buf.len() { None } else { Some(n as usize) }
    }
}

/// `v` en hexadecimal con "0x" delante (para estado_prueba.txt).
pub fn hex(v: u32, b: &mut [u8; 12]) -> &[u8] {
    let mut i = b.len();
    let mut u = v;
    loop {
        i -= 1;
        let d = (u & 15) as u8;
        b[i] = if d < 10 { b'0' + d } else { b'A' + d - 10 };
        u >>= 4;
        if u == 0 {
            break;
        }
    }
    i -= 2;
    b[i] = b'0';
    b[i + 1] = b'x';
    &b[i..]
}
