//! El guion de una pelea de la historia: el motor GSC (src/sys/gsc.c), sus órdenes (src/battle/btl_script_cmd.c) y los disparadores
//! (btl_script.c). `assets/historia_<n>.bin` (export_psp_historia.py) lleva el guion, los textos y las pistas de labios del disco.
//!
//! Aquí solo hay lógica, a 30 Hz: `paso` recibe lo que ha pasado en la pelea (`Mundo`) y deja en `salidas` lo que hay que hacer, que lo
//! hace main.rs. Los tiempos del guion cuentan 300 por segundo, 10 por actualización.
//!
//! Se portan las órdenes que usa el guion 0 (Saiyan Saga, «Common Enemy»); otra desconocida se salta y queda en `rara`.
//! Escrito por Claude a petición del usuario (27-12-2026).

use crate::objetos::Objetos;

const NADIE: u16 = 0x7FFF;
/// Los objetos que llevan dos equipos de cinco: siete y el de IA; -1, ninguno.
type Puestos = [[[i32; 8]; 5]; 2];
/// ITEMTBL_AI_FIRST, menos 1: el guion numera desde 0.
const PRIMERO_IA: i32 = 0x86;
/// BtlFacade_IsWaitOff: el disparador que salta en cuanto no se espera nada.
const LIBRE: i32 = 0xFFFF;
const EVENTO: i32 = 10000;
const EVENTOS: usize = 52;
const DISPARADORES: usize = 50;
const SALIDAS: usize = 64;
const LINEAS: usize = 300;

/// Lo que hay que hacer. `lado`: 0 el jugador, 1 la consola.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Orden {
    /// Empieza / acaba la escena: nadie pelea y el HUD se va.
    Escena(bool),
    /// Los dos en su sitio del principio, de pie.
    Principio,
    /// 801: posición (juego) y rumbo (grados).
    Sitio(usize, [f32; 3], f32),
    /// 901: animación, si repite y el fundido.
    Movimiento(usize, usize, bool, f32),
    /// Los dos sueltan la animación del guion.
    Sueltos,
    /// 806 / 807: el aura, entera o apagada; 808 / 809: cargando; 810: el estallido.
    Aura(usize, bool),
    Carga(usize, bool),
    Estallido(usize),
    /// Cámara fija: posición (juego) y giro (radianes).
    Camara([f32; 3], [f32; 3]),
    SinCamara,
    /// 1204: seconds, and whether it goes on until 1205 (`-l`).
    Temblor(f32, bool),
    /// 1001 / 1002: si aclara, los segundos y si es en blanco (la ranura 1, `-W`).
    Fundido(bool, f32, bool),
    Musica(i32),
    MusicaFuera,
    Sonido(i32),
    /// Una frase del guion por el reproductor de voz del lado.
    Voz(usize, usize),
    CallaVoces,
    /// La boca del que pelea en ese lado sigue la pista de la línea; None: la cierra.
    Labios(usize, Option<usize>),
    /// 8: qué, lado y argumento.
    Pelea(i32, usize, i32),
    /// 9: 1 gana el jugador, 0 pierde.
    Resultado(i32),
    Vida(usize, usize, Cambio),
    Ki(usize, usize, Cambio),
    Blast(usize, usize, Cambio),
    NivelCpu(i32),
    /// Los objetos de un miembro han cambiado: lo que suman ahora y su tipo de IA.
    Objetos(usize, usize, Objetos, i32),
}

/// BtlCtrl_Add / Raise / Lower: sumar, dejar como poco o dejar como mucho. En la vida, tanto por ciento; en el ki y el Blast, barras.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cambio {
    Suma(i32),
    Sube(i32),
    Baja(i32),
}

/// Lo que ha pasado en esta actualización (0: el jugador).
#[derive(Clone, Copy, Default)]
pub struct Mundo {
    /// Los sucesos (BtlEvent_Raise) que se dan ahora mismo; de aquí salen los nuevos.
    pub sucesos: [u128; 2],
    pub calla: [bool; 2],
    /// La animación del guion ha llegado al final.
    pub acabada: [bool; 2],
    pub activo: [usize; 2],
    pub muerto: [bool; 2],
    /// BtlCtrl_CanAct y BtlCtrl_IsInterruptible.
    pub puede: [bool; 2],
    pub interrumpible: [bool; 2],
    /// Se está en la pelea o en la pose (BtlScript_Update: estados 3 y 5).
    pub peleando: bool,
    /// Ya no se está en la espera del final (estado 4).
    pub sin_final: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Miembro {
    pub chara: i32,
    pub traje: i32,
    pub danado: bool,
    pub nivel: i32,
    pub vida: i32,
    pub objetos: Objetos,
    /// aiType; 0 sin objeto de IA (BtlMember_Init: el del personaje 0).
    pub tipo_ia: i32,
}

/// Lo que dice la acción 1000: la pelea.
#[derive(Clone, Copy, Debug)]
pub struct Montaje {
    pub escenario: i32,
    pub musica: i32,
    pub limite: i32,
    pub locutor: i32,
    pub n: [usize; 2],
    pub m: [[Miembro; 5]; 2],
    pub premios: [i32; 15],
}

#[derive(Clone, Copy, Default)]
struct Suceso {
    hay: bool,
    /// Según el número: 0 en mitad de la pelea, 1 gana, 2 pierde, 3 y 4 los últimos.
    grupo: u8,
    camara: bool,
    lado: usize,
    /// 1: cambia de luchador; 2: de forma.
    clase: u8,
}

#[derive(Clone, Copy)]
struct Disparador {
    cuando: i32,
    /// La línea, o la acción si es de 10000 en adelante.
    que: i32,
    vale: bool,
}

#[derive(Clone, Copy, Default)]
struct Tarea {
    viva: bool,
    accion: i32,
    pc: usize,
    empezada: bool,
    t: i32,
    w: [i32; 3],
}

#[derive(Clone, Copy, Default)]
struct Clave {
    t: f32,
    pos: [f32; 3],
    rot: [f32; 3],
}

pub struct Historia {
    b: &'static [u8],
    /// Principio de las acciones y de los datos dentro del guion.
    codigo: (usize, usize),
    datos: usize,
    textos: usize,
    labios: usize,
    tareas: [Tarea; 4],
    pub salidas: [Option<Orden>; SALIDAS],
    n: usize,
    sucesos: [Suceso; EVENTOS],
    /// El evento en curso (None: la primera escena).
    actual: Option<usize>,
    disparadores: [Disparador; DISPARADORES],
    nd: usize,
    pendiente: Option<usize>,
    habla: [(u8, u16); LINEAS],
    /// Las líneas que suenan, por lado y ventana: (disparador, tiempo desde que calló).
    voces: [Option<(usize, i32)>; 4],
    antes: [u128; 2],
    claves: [Clave; 9],
    nc: usize,
    camara: Option<(usize, i32)>,
    pose: ([f32; 3], [f32; 3]),
    /// Lo que se lee en pantalla: ventana (0, el que pelea; 1, otro) y línea.
    pub texto: Option<(usize, usize)>,
    /// `BtlEvent_SetWaitOff`: se espera a que acabe un cambio pedido.
    pub espera: bool,
    /// Pasos de la pelea desde la última orden 8 (el segundo reloj, para los sucesos de tiempo).
    pub reloj: u32,
    /// La primera orden que no se conoce.
    pub rara: u16,
    pub dificultad: i32,
    puestos: Puestos,
}

fn rd(b: &[u8], o: usize) -> u32 {
    b.get(o..o + 4).map_or(0, |x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]))
}

impl Historia {
    /// `b`: el archivo. None si no es bueno.
    pub fn nueva(b: &'static [u8], dificultad: i32) -> Option<(Historia, Montaje)> {
        if b.len() < 32 || &b[..4] != b"BT3H" || rd(b, 4) != 2 || rd(b, 20) as usize > b.len() {
            return None;
        }
        let g = rd(b, 8) as usize;
        if b.get(g..g + 4)? != b"GSCF" {
            return None;
        }
        // GSCF { GSHD, GSCD, GSDT }: cada uno, 16 de cabecera, sus datos y 16 de cola
        let sigue = |o: usize| o + 16 + rd(b, o + 8) as usize + 16;
        let cabeza = g + 16;
        let codigo = sigue(cabeza);
        let datos = sigue(codigo);
        if b.get(codigo..codigo + 4)? != b"GSCD" || b.get(datos..datos + 4)? != b"GSDT" {
            return None;
        }
        let mut h = Historia {
            b, codigo: (codigo + 16, codigo + 16 + rd(b, codigo + 8) as usize), datos: datos + 16, textos: rd(b, 12) as usize,
            labios: rd(b, 16) as usize, tareas: [Tarea::default(); 4], salidas: [None; SALIDAS], n: 0, sucesos: [Suceso::default(); EVENTOS],
            actual: None, disparadores: [Disparador { cuando: 0, que: 0, vale: false }; DISPARADORES], nd: 0, pendiente: None,
            habla: [(0, NADIE); LINEAS], voces: [None; 4], antes: [0; 2], claves: [Clave::default(); 9], nc: 0, camara: None,
            pose: ([0.0; 3], [0.0; 3]), texto: None, espera: false, reloj: 0, rara: 0, dificultad, puestos: [[[-1; 8]; 5]; 2],
        };
        h.mirar_eventos();
        let mut m = Montaje { escenario: 0, musica: 0, limite: 0, locutor: 0, n: [0; 2], m: [[Miembro::default(); 5]; 2], premios: [-1; 15] };
        h.montar(1000, &mut m, 0);
        for l in 0..2 {
            for i in 0..5 {
                (m.m[l][i].objetos, m.m[l][i].tipo_ia) = h.cuenta(l, i);
            }
        }
        Some((h, m))
    }

    /// Battle_ResetWork: la acción principal.
    pub fn empezar(&mut self) {
        self.lanzar(-1);
    }

    /// ItemSet_GetStats y BtlMember_ApplyItems: lo que suman los objetos de un miembro, y su aiType.
    fn cuenta(&self, lado: usize, i: usize) -> (Objetos, i32) {
        let (mut s, mut o, mut ia) = ([0i32; 4], Objetos::NADA, 0);
        let (n, fin) = (rd(self.b, 28) as usize, rd(self.b, 20) as usize);
        for &x in self.puestos[lado][i].iter().filter(|&&x| x >= 0) {
            let Some(e) = (0..n).map(|k| fin - 28 * (n - k)).find(|&e| (rd(self.b, e) & 0xFFFF) as i32 == x) else { continue };
            if self.b[e + 2] == 2 {
                ia = x - PRIMERO_IA;
                continue;
            }
            for k in 0..4 {
                s[k] += i16::from_le_bytes([self.b[e + 4 + 2 * k], self.b[e + 5 + 2 * k]]) as i32;
                o.hab[k] |= rd(self.b, e + 12 + 4 * k);
            }
        }
        // bonus[1..8]: ki, golpes, defensa, velocidad, Blast, Blast 2 y Ultimate
        o.nivel = [s[2], s[0], s[1], s[2], s[3], s[3], s[3], 0].map(|x| x.clamp(-20, 80));
        (o, ia)
    }

    // ---- el archivo

    fn accion(&self, id: i32) -> Option<usize> {
        let mut o = self.codigo.0;
        while o < self.codigo.1 && self.b.get(o..o + 4)? == b"GSAC" {
            if rd(self.b, o + 12) as i32 == id {
                return Some(o + 16);
            }
            o += 16 + rd(self.b, o + 8) as usize + 16;
        }
        None
    }
    fn palabra(&self, pc: usize) -> u32 {
        rd(self.b, pc)
    }
    fn dato(&self, pc: usize) -> u32 {
        rd(self.b, self.datos + (self.palabra(pc) >> 8) as usize * 4)
    }
    fn i(&self, pc: usize) -> i32 {
        self.dato(pc) as i32
    }
    fn f(&self, pc: usize) -> f32 {
        f32::from_bits(self.dato(pc))
    }
    fn tres(&self, pc: usize) -> [f32; 3] {
        [0, 1, 2].map(|k| self.f(pc + 4 * k))
    }
    fn giro(&self, pc: usize) -> [f32; 3] {
        self.tres(pc).map(|x| x * core::f32::consts::PI / 180.0)
    }
    /// Gsc_NextCommand.
    fn siguiente(&self, pc: usize) -> usize {
        let mut p = pc + 4;
        while self.palabra(p) & 8 != 0 {
            p += 4;
        }
        p
    }
    /// Gsc_FindOptionN: dónde están los valores de la `n`-ésima opción con esa letra.
    fn opcion(&self, pc: usize, letra: u8, n: usize) -> Option<usize> {
        let mut p = pc + 4 + (self.palabra(pc) >> 8 & 0xFF) as usize * 4;
        let mut k = 0;
        loop {
            let w = self.palabra(p);
            if w & 8 == 0 {
                return None;
            }
            if w & 15 == 8 && (w >> 8) as u8 == letra {
                if k == n {
                    return Some(p + 4);
                }
                k += 1;
            }
            p += if w & 15 == 8 { 4 + (w >> 16 & 0xFF) as usize * 4 } else { 4 };
        }
    }

    /// El texto de una línea, en UTF-16.
    pub fn linea(&self, n: usize) -> impl Iterator<Item = char> + '_ {
        let o = self.textos + (rd(self.b, self.textos + 4 + 4 * n) & !3) as usize;
        (0..200).map(move |k| self.b.get(o + 2 * k..o + 2 * k + 2).map_or(0, |x| u16::from_le_bytes([x[0], x[1]])))
            .take_while(|&c| c != 0).filter(|&c| c != 0xFEFF).filter_map(|c| char::from_u32(c as u32))
    }

    /// La pista de labios de una línea.
    pub fn pista(&self, n: usize) -> crate::charlas::Pista {
        let mut p = crate::charlas::Pista::NINGUNA;
        let o = self.labios + (rd(self.b, self.labios + 4 + 4 * n) & !3) as usize;
        if self.b.get(o..o + 4) == Some(b"LIPS") {
            p.n = (rd(self.b, o + 8) as usize).min(crate::charlas::CLAVES);
            for k in 0..p.n {
                let w = rd(self.b, o + 16 + 4 * k);
                p.claves[k] = (w & 0x7FFF) as u16 | if w >> 16 != 0 { 0x8000 } else { 0 };
            }
        }
        p
    }

    /// BtlScript_ScanEvents.
    fn mirar_eventos(&mut self) {
        for k in 0..EVENTOS {
            let Some(mut pc) = self.accion(EVENTO + k as i32) else { continue };
            let mut s = Suceso { hay: true, grupo: match k { 0..=29 => 0, 30..=39 => 1, 40..=49 => 2, 50 => 3, _ => 4 }, ..Suceso::default() };
            while self.palabra(pc) & 15 != 0 {
                match self.palabra(pc) >> 16 {
                    1201 => s.camara = true,
                    8 if self.palabra(pc) & 15 == 1 => {
                        let v = self.i(pc + 4);
                        s.lado = (v >> 15 & 1) as usize;
                        s.clase = match v & 0xFFF { 0x10..=0x14 => 1, 0x15..=0x17 => 2, _ => 0 };
                    }
                    _ => {}
                }
                pc = self.siguiente(pc);
            }
            self.sucesos[k] = s;
        }
    }

    /// La acción 1000 entera y las que llama.
    fn montar(&mut self, id: i32, m: &mut Montaje, hondo: u32) {
        let Some(mut pc) = self.accion(id) else { return };
        while self.palabra(pc) & 15 != 0 {
            let (w, a) = (self.palabra(pc), pc + 4);
            let v = |h: &Historia, k: usize| h.i(a + 4 * k);
            match (w & 15, w >> 16) {
                (2 | 3, x) if hondo < 4 => self.montar(x as u16 as i16 as i32, m, hondo + 1),
                (1, 10) => (m.escenario, m.musica, m.limite, m.locutor) = (v(self, 0), v(self, 1), v(self, 2), v(self, 3)),
                (1, 11) => m.n[(v(self, 0) & 1) as usize] = v(self, 1).clamp(0, 5) as usize,
                (1, 12) => {
                    let (q, chara) = (v(self, 0), v(self, 1));
                    if chara >= 0 && (q & 0xFFF) < 5 {
                        let o = |k: usize| v(self, 7 + k);
                        m.m[(q >> 15 & 1) as usize][(q & 0xFFF) as usize] = Miembro { chara, traje: v(self, 2), danado: v(self, 3) != 0,
                            nivel: v(self, 4) + self.mas_nivel(), vida: v(self, 6), ..Miembro::default() };
                        self.puestos[(q >> 15 & 1) as usize][(q & 0xFFF) as usize] = [o(0), o(1), o(2), o(3), o(4), o(5), o(6), v(self, 5)];
                    }
                }
                (1, 15) => {
                    let mut k = 0;
                    while let Some(p) = self.opcion(pc, b'v', k) {
                        let (l, q) = (self.i(p), self.i(p + 4));
                        if let Some(x) = self.habla.get_mut(l as usize) {
                            *x = ((q >> 15 & 1) as u8, (q & 0xFFF) as u16);
                        }
                        k += 1;
                    }
                }
                (1, 16) => m.premios = core::array::from_fn(|k| v(self, k)),
                _ => {}
            }
            pc = self.siguiente(pc);
        }
    }

    fn mas_nivel(&self) -> i32 {
        [0, 6, 9][self.dificultad.clamp(0, 2) as usize]
    }

    // ---- las tareas

    fn sale(&mut self, o: Orden) {
        if self.n < SALIDAS {
            self.salidas[self.n] = Some(o);
            self.n += 1;
        }
    }

    fn lanzar(&mut self, id: i32) {
        if let (Some(pc), Some(t)) = (self.accion(id), self.tareas.iter_mut().find(|t| !t.viva)) {
            *t = Tarea { viva: true, accion: id, pc, ..Tarea::default() };
        }
    }

    /// BtlScript_IsEventRunning.
    pub fn en_evento(&self) -> bool {
        self.tareas.iter().any(|t| t.viva && t.accion >= EVENTO)
    }

    /// El suceso en curso, para el registro.
    pub fn suceso(&self) -> Option<usize> {
        self.actual
    }

    /// Lo que se ve es una escena con su cámara.
    pub fn en_escena(&self) -> bool {
        self.en_evento() && self.con_camara()
    }

    fn con_camara(&self) -> bool {
        self.actual.is_none_or(|e| self.sucesos[e].camara)
    }

    /// BtlScript_ResetView.
    fn limpiar(&mut self) {
        (self.nd, self.pendiente, self.texto, self.camara) = (0, None, None, None);
        self.voces = [None; 4];
        self.sale(Orden::CallaVoces);
    }

    /// Una actualización (30 Hz). Quien llama vacía `salidas` con `tomar`.
    pub fn paso(&mut self, m: &Mundo) {
        self.reloj += m.peleando as u32;
        // BtlEvent_RaiseTimeEvents
        const SEGUNDOS: [u32; 19] = [10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60, 70, 80, 90, 100, 120, 140, 160, 180];
        let tiempo = SEGUNDOS.iter().enumerate().filter(|x| self.reloj / 30 >= *x.1).fold(0u128, |a, x| a | 1 << x.0);
        let ahora = m.sucesos.map(|s| s | tiempo);
        let nuevos = [0, 1].map(|l| ahora[l] & !self.antes[l]);
        self.antes = ahora;
        // 0x4D y 0x4E: acabó el cambio de forma o de luchador
        if nuevos.iter().any(|n| n & (3 << 0x4D) != 0) {
            self.espera = false;
        }
        for k in 0..self.tareas.len() {
            if self.tareas[k].viva {
                self.correr(k, m);
            }
        }
        self.mover_camara();
        if m.peleando {
            self.disparar(nuevos, m);
        }
    }

    /// BtlScript_AbortEvents: la escena entera de golpe, sin esperar a nada.
    pub fn saltar(&mut self, m: &Mundo) {
        for k in 0..self.tareas.len() {
            for _ in 0..400 {
                let mut t = self.tareas[k];
                if !t.viva {
                    break;
                }
                let w = self.palabra(t.pc);
                match w & 15 {
                    0 => self.tareas[k].viva = false,
                    2 | 3 => {
                        self.lanzar((w >> 16) as u16 as i16 as i32);
                        self.tareas[k].pc += 4;
                    }
                    1 => {
                        // de lo que se ve o se oye, nada: en una actualización no caben todas las órdenes de una escena
                        if !t.empezada && !matches!(w >> 16, 901 | 1201 | 1202 | 1204 | 1601..=1603) {
                            self.orden(&mut t, true, m);
                        }
                        (t.pc, t.empezada, t.t) = (self.siguiente(t.pc), false, 0);
                        self.tareas[k] = t;
                    }
                    _ => self.tareas[k].pc += 4,
                }
            }
        }
        self.texto = None;
    }

    pub fn tomar(&mut self) -> [Option<Orden>; SALIDAS] {
        self.n = 0;
        core::mem::replace(&mut self.salidas, [None; SALIDAS])
    }

    /// Gsc_StepTask.
    fn correr(&mut self, k: usize, m: &Mundo) {
        for _ in 0..200 {
            let mut t = self.tareas[k];
            if !t.viva {
                return;
            }
            let w = self.palabra(t.pc);
            match w & 15 {
                0 => {
                    self.tareas[k].viva = false;
                    return;
                }
                2 | 3 => {
                    self.lanzar((w >> 16) as u16 as i16 as i32);
                    self.tareas[k].pc += 4;
                }
                1 => {
                    let mut hecha = false;
                    if !t.empezada {
                        t.empezada = true;
                        hecha = self.orden(&mut t, true, m);
                    }
                    if !hecha {
                        hecha = self.orden(&mut t, false, m);
                    }
                    if hecha {
                        if w >> 16 == 1603 && self.texto.is_some_and(|x| x.1 == t.w[1] as usize) {
                            self.texto = None;
                        }
                        (t.pc, t.empezada, t.t) = (self.siguiente(t.pc), false, 0);
                    } else {
                        t.t += 10;
                    }
                    self.tareas[k] = t;
                    if !hecha {
                        return;
                    }
                }
                _ => self.tareas[k].pc += 4,
            }
        }
    }

    /// Una orden: al empezarla y, si no ha acabado, en cada actualización. Devuelve si ha acabado.
    fn orden(&mut self, t: &mut Tarea, empieza: bool, m: &Mundo) -> bool {
        let (pc, a) = (t.pc, t.pc + 4);
        let id = self.palabra(pc) >> 16;
        let quien = |h: &Historia| (h.i(a) >> 15 & 1) as usize;
        let espera = |h: &Historia| h.opcion(pc, b'w', 0).is_some();
        if !empieza {
            return match id {
                1 => t.t >= (self.f(a) * 300.0) as i32,
                9 => {
                    let ya = m.sin_final && t.w[0] > 0;
                    t.w[0] += m.sin_final as i32;
                    ya
                }
                // (en la actualización en que empieza, `acabada` es aún la de la animación anterior)
                901 => t.t > 0 && m.acabada[t.w[0] as usize & 1],
                1001 | 1002 => t.t >= t.w[0],
                1202 => self.camara.is_none(),
                1602 => m.calla[0],
                1603 => {
                    if m.calla[0] && t.t > 20 {
                        if t.w[2] == 600 {
                            self.sale(Orden::Labios(t.w[0] as usize, None));
                        }
                        t.w[2] -= 10;
                    }
                    t.w[2] <= 0
                }
                _ => true,
            };
        }
        match id {
            1 => return false,
            2 | 3 | 701 | 702 | 1301 | 1302 | 10..=12 | 15 | 16 => {}
            4 => {
                if self.actual.is_none_or(|e| self.sucesos[e].grupo == 0 || !self.sucesos[e].camara) {
                    self.sale(Orden::Sueltos);
                    self.sale(Orden::SinCamara);
                }
            }
            5 if self.con_camara() => {
                self.sale(Orden::Escena(true));
                self.sale(Orden::Principio);
            }
            6 if self.con_camara() => {
                for l in 0..2 {
                    self.sale(Orden::Aura(l, false));
                    self.sale(Orden::Carga(l, false));
                }
                self.sale(Orden::Escena(false));
            }
            5 | 6 => {}
            7 => {
                self.limpiar();
                for letra in [b'a', b'v'] {
                    let mut k = 0;
                    while let Some(p) = self.opcion(pc, letra, k).filter(|_| self.nd < DISPARADORES) {
                        self.disparadores[self.nd] = Disparador { cuando: self.i(p), que: self.i(p + 4), vale: true };
                        (self.nd, k) = (self.nd + 1, k + 1);
                    }
                }
            }
            8 => {
                let v = self.i(a);
                // un cambio de luchador o de forma: hasta que acabe (quien lo hace la quita si no puede)
                self.espera = matches!(v & 0xFFF, 16..=23);
                self.sale(Orden::Pelea(v & 0xFFF, (v >> 15 & 1) as usize, self.i(a + 4)));
                self.reloj = 0;
                self.antes = self.antes.map(|x| x & !0x7FFFF);
            }
            9 => {
                t.w[0] = 0;
                if self.i(a) < 0 {
                    return true;
                }
                self.sale(Orden::Resultado(self.i(a)));
                return false;
            }
            13 | 14 => self.estado(pc, (id - 13) as usize, m),
            801 => self.sale(Orden::Sitio(quien(self), self.tres(a + 4), self.f(a + 20))),
            804 | 805 => {} // flag 0x30: solo lo mira el dibujo de la consola
            806 | 807 => self.sale(Orden::Aura(quien(self), id == 806)),
            808 | 809 => self.sale(Orden::Carga(quien(self), id == 808)),
            810 => self.sale(Orden::Estallido(quien(self))),
            901 => {
                let bucle = self.opcion(pc, b'l', 0).is_some();
                let mezcla = self.opcion(pc, b't', 0).map_or(0.0, |p| self.f(p));
                t.w[0] = quien(self) as i32;
                self.sale(Orden::Movimiento(quien(self), self.i(a + 4) as usize, bucle, mezcla));
                return !espera(self) || bucle;
            }
            902 => self.sale(Orden::Sueltos),
            1001 | 1002 => {
                self.sale(Orden::Fundido(id == 1001, self.f(a), self.opcion(pc, b'W', 0).is_some()));
                t.w[0] = (self.f(a) * 300.0) as i32;
                return !espera(self);
            }
            1003 => self.sale(Orden::Fundido(true, 0.0, false)),
            1201 => {
                self.camara = None;
                self.pose = (self.tres(a), self.giro(a + 12));
                self.sale(Orden::Camara(self.pose.0, self.pose.1));
            }
            1202 => {
                self.claves[0] = Clave { t: 0.0, pos: self.pose.0, rot: self.pose.1 };
                self.nc = 1;
                while let Some(p) = self.opcion(pc, b'l', self.nc - 1).filter(|_| self.nc < 9) {
                    self.claves[self.nc] = Clave { t: self.f(p), pos: self.tres(p + 4), rot: self.giro(p + 16) };
                    self.nc += 1;
                }
                self.camara = (self.nc > 1).then_some((0, 0));
                return !espera(self);
            }
            1203 => self.sale(Orden::SinCamara),
            1204 => self.sale(Orden::Temblor(self.f(a), self.opcion(pc, b'l', 0).is_some())),
            1205 => self.sale(Orden::Temblor(0.0, true)),
            1501 => self.sale(Orden::Musica(self.i(a))),
            1502 => self.sale(Orden::MusicaFuera),
            1601 => self.sale(Orden::Sonido(self.i(a))),
            1602 => {
                self.sale(Orden::Voz(0, self.i(a) as usize));
                return !espera(self);
            }
            1603 => {
                let (q, l) = (self.i(a), self.i(a + 4) as usize);
                let lado = quien(self);
                let propio = m.activo[lado] as i32 == q & 0xFFF;
                self.texto = Some((!propio as usize, l));
                t.w = [lado as i32, l as i32, 600];
                self.sale(Orden::Voz(0, l));
                if propio {
                    self.sale(Orden::Labios(lado, Some(l)));
                }
                return !espera(self);
            }
            x => {
                if self.rara == 0 {
                    self.rara = x as u16;
                }
            }
        }
        true
    }

    /// 13 y 14: las barras y los objetos de un miembro.
    fn estado(&mut self, pc: usize, lado: usize, m: &Mundo) {
        let i = self.opcion(pc, b'C', 0).map_or(m.activo[lado], |p| self.i(p).clamp(0, 4) as usize);
        if let Some(p) = self.opcion(pc, b'l', 0).filter(|_| lado == 1) {
            self.sale(Orden::NivelCpu(self.i(p) + self.mas_nivel()));
        }
        let hasta = |v: i32| if v > 0 { Cambio::Sube(v) } else { Cambio::Baja(-v) };
        if let Some(p) = self.opcion(pc, b'h', 0) {
            let c = hasta(self.i(p));
            self.sale(Orden::Vida(lado, i, c));
        }
        if let Some(p) = self.opcion(pc, b'H', 0) {
            self.sale(Orden::Vida(lado, i, Cambio::Suma(self.i(p))));
        }
        if let Some(p) = self.opcion(pc, b'f', 0) {
            let c = hasta(self.i(p));
            self.sale(Orden::Ki(lado, i, c));
        }
        for letra in [b'F', b'B'] {
            if let Some(p) = self.opcion(pc, letra, 0) {
                self.sale(Orden::Ki(lado, i, Cambio::Suma(self.i(p))));
            }
        }
        if let Some(p) = self.opcion(pc, b'b', 0) {
            let c = hasta(self.i(p));
            self.sale(Orden::Blast(lado, i, c));
        }
        // BtlFacade_SetMemberItems: -0 a -6 y, en el rival, -a el de IA
        let mut cambia = false;
        for (k, &letra) in b"0123456a".iter().enumerate().take(7 + lado) {
            if let Some(p) = self.opcion(pc, letra, 0) {
                self.puestos[lado][i][k] = self.i(p);
                cambia = true;
            }
        }
        if cambia {
            let (o, ia) = self.cuenta(lado, i);
            self.sale(Orden::Objetos(lado, i, o, ia));
        }
    }

    /// BtlScript_UpdateView: el recorrido de la cámara.
    fn mover_camara(&mut self) {
        let Some((i, t)) = self.camara else { return };
        if i + 1 >= self.nc {
            self.camara = None;
            return;
        }
        let (a, b) = (self.claves[i], self.claves[i + 1]);
        let (total, t) = ((b.t * 300.0) as i32, t + 10);
        let k = if total > 0 { (t as f32 / total as f32).min(1.0) } else { 1.0 };
        let va = |a: [f32; 3], b: [f32; 3]| [0, 1, 2].map(|j| a[j] + (b[j] - a[j]) * k);
        self.pose = (va(a.pos, b.pos), va(a.rot, b.rot));
        self.sale(Orden::Camara(self.pose.0, self.pose.1));
        self.camara = Some(if total < t { (i + 1, 0) } else { (i, t) });
    }

    // ---- los disparadores

    /// BtlScript_IsTriggered.
    fn salta(&self, cuando: i32, varios: bool, nuevos: [u128; 2]) -> bool {
        if cuando == LIBRE {
            return !self.espera;
        }
        let (n, e) = (nuevos[(cuando >> 15 & 1) as usize], (cuando & 0xFFF).min(127));
        match e {
            // «ha perdido tanta vida»: también con cualquiera de los de más
            0x16..=0x1C if varios => (e..=0x1C).any(|k| n >> k & 1 != 0),
            _ => n >> e & 1 != 0,
        }
    }

    /// BtlScript_UpdateEvents.
    fn disparar(&mut self, nuevos: [u128; 2], m: &Mundo) {
        // las líneas dichas se quitan 60 actualizaciones después de callar
        for v in 0..4 {
            if let Some((d, t)) = self.voces[v].as_mut().filter(|_| m.calla[v / 2]) {
                *t += 10;
                if *t > 600 {
                    let d = *d;
                    self.disparadores[d].vale = false;
                    if self.texto.is_some_and(|x| x.1 as i32 == self.disparadores[d].que) {
                        self.texto = None;
                    }
                    self.voces[v] = None;
                }
            }
        }
        for k in 0..self.nd {
            let d = self.disparadores[k];
            if d.que >= EVENTO {
                if self.salta(d.cuando, true, nuevos) {
                    let g = self.sucesos.get((d.que - EVENTO) as usize).map_or(0, |s| s.grupo);
                    if self.pendiente.is_none() || g != 0 || matches!(d.cuando & 0xFFF, 0x48 | 0x4A) {
                        self.pendiente = Some(k);
                    }
                }
            } else if d.vale && self.voces.iter().all(|v| v.is_none()) && !self.en_escena() && self.salta(d.cuando, false, nuevos) {
                // BtlScript_PlayLine
                let (lado, miembro) = self.habla.get(d.que as usize).copied().unwrap_or((0, NADIE));
                let lado = lado as usize;
                let ventana = (miembro == NADIE || m.activo[lado] != miembro as usize) as usize;
                self.voces[lado * 2 + ventana] = Some((k, 0));
                self.texto = Some((ventana, d.que as usize));
                self.sale(Orden::Voz(lado, d.que as usize));
            }
        }
        // BtlScript_StartPending
        let Some(k) = self.pendiente else { return };
        let d = self.disparadores[k];
        let e = (d.que - EVENTO) as usize;
        let Some(s) = self.sucesos.get(e).copied().filter(|s| s.hay) else {
            self.pendiente = None;
            return;
        };
        let muere = m.muerto[0] || m.muerto[1];
        // sin caídos espera a que toque: el guion del rival, o el jugador que lo pide (0x50)
        let toca = muere || s.lado == 1 || nuevos[0] >> 0x50 & 1 != 0;
        let libres = m.interrumpible[0] && m.interrumpible[1];
        let ya = if s.camara {
            d.cuando == LIBRE || matches!(d.cuando & 0xFFF, 0x22 | 0x49) || (libres && toca)
        } else if s.clase != 0 {
            m.puede[s.lado] && toca
        } else {
            !muere || libres
        };
        if ya {
            self.actual = Some(e);
            self.tareas = [Tarea::default(); 4];
            self.limpiar();
            self.lanzar(d.que);
        }
    }

    /// El aviso de que el jugador puede pedir lo que sigue (HudPrompt_ShowCue), y si puede ya.
    pub fn aviso(&self, m: &Mundo) -> Option<bool> {
        let s = self.sucesos.get((self.disparadores[self.pendiente?].que - EVENTO) as usize)?;
        (!m.muerto[0] && !m.muerto[1] && s.lado == 0).then_some(m.puede[0])
    }
}

#[cfg(test)]
mod pruebas {
    /// Los objetos del guion: los cinco de Raditz, los de IA y el que recibe Piccolo antes del rayo final.
    #[test]
    fn los_objetos_del_guion() {
        let Some(b) = archivo() else { return };
        let (mut h, m) = Historia::nueva(b, 0).unwrap();
        let r = m.m[1][0];
        // 301 da +30 de defensa y 95 quita 5
        assert_eq!((r.objetos.nivel, r.tipo_ia), ([0, 0, 25, 0, 0, 0, 0, 0], 15));
        assert!([0x00, 0x02, 0x45, 0x46, 0x63].iter().all(|&n| r.objetos.tiene(n)));
        assert_eq!((m.m[0][0].objetos, m.m[0][0].tipo_ia), (Objetos::NADA, 3));
        h.lanzar(EVENTO + 6);
        let mut mundo = quieto();
        mundo.activo[0] = 1;
        h.saltar(&mundo);
        let o = h.tomar().into_iter().flatten().find_map(|o| if let Orden::Objetos(0, 1, o, 3) = o { Some(o) } else { None });
        assert!(o.is_some_and(|o| o.tiene(0x77)), "{o:?}");
    }

    #[test]
    fn saltar_la_escena_deja_la_pelea_montada() {
        let Some(b) = archivo() else { return };
        let (mut h, _) = Historia::nueva(b, 0).unwrap();
        h.empezar();
        let m = Mundo { calla: [true; 2], sin_final: true, ..Mundo::default() };
        for _ in 0..30 {
            h.paso(&m);
            h.tomar();
        }
        assert!(h.en_escena());
        h.saltar(&m);
        assert!(!h.en_evento() && h.texto.is_none() && h.nd > 0);
        assert!(h.tomar().iter().flatten().any(|o| *o == Orden::Pelea(1, 0, -1)));
    }

    use super::*;

    fn archivo() -> Option<&'static [u8]> {
        let r = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../BT3Assets/psp/assets/historia_0.bin");
        std::fs::read(r).ok().map(|b| &*b.leak())
    }
    fn quieto() -> Mundo {
        Mundo { calla: [true; 2], acabada: [true; 2], puede: [true; 2], interrumpible: [true; 2], peleando: true, sin_final: true, ..Mundo::default() }
    }

    #[test]
    fn el_primer_guion_monta_la_pelea() {
        let Some(b) = archivo() else { return };
        let (h, m) = Historia::nueva(b, 0).unwrap();
        assert_eq!((m.escenario, m.musica, m.limite, m.n), (0, 15, 0, [2, 1]));
        assert_eq!([m.m[0][0].chara, m.m[0][1].chara], [0, 22]);
        assert_eq!((m.m[1][0].chara, m.m[1][0].nivel, m.m[0][0].vida, m.premios[0]), (77, 4, 100, 500));
        assert!(h.linea(0).count() > 10 && h.linea(0).all(|c| c == '\n' || !c.is_control()));
        assert!(h.pista(0).n > 4);
    }

    /// La primera escena, hasta que se pelea; a los 20 s, Piccolo, si el jugador lo pide.
    #[test]
    fn la_escena_acaba_en_pelea_y_el_tiempo_trae_a_piccolo() {
        let Some(b) = archivo() else { return };
        let (mut h, _) = Historia::nueva(b, 0).unwrap();
        h.empezar();
        let (mut m, mut habla, mut pelea) = (quieto(), 0, None);
        for k in 0..3000 {
            h.paso(&m);
            for o in h.tomar().into_iter().flatten() {
                match o {
                    Orden::Voz(..) => habla += 1,
                    Orden::Pelea(q, l, a) if pelea.is_none() => pelea = Some((k, q, l, a)),
                    _ => {}
                }
            }
            if pelea.is_some() {
                break;
            }
        }
        assert!(matches!(pelea, Some((60.., 1, 0, -1))), "{pelea:?}");
        assert!(habla >= 2 && !h.en_evento() && h.rara == 0);
        // sin que el jugador lo pida no cambia; con el botón, sí
        let mut cambia = None;
        m.calla = [false; 2];
        for k in 0..900 {
            m.sucesos[0] = if k > 700 && k % 2 == 0 { 1 << 0x50 } else { 0 };
            h.paso(&m);
            if let Some(Orden::Pelea(q, l, _)) = h.tomar().into_iter().flatten().find(|o| matches!(o, Orden::Pelea(..))) {
                cambia = Some((k, q, l));
                break;
            }
        }
        assert!(matches!(cambia, Some((701..=710, 17, 0))), "{cambia:?}");
    }

    /// Cae el rival: la escena de victoria y el resultado.
    #[test]
    fn el_ko_lleva_al_resultado() {
        let Some(b) = archivo() else { return };
        for (lado, gana) in [(0, 1), (1, 0)] {
            let (mut h, _) = Historia::nueva(b, 0).unwrap();
            h.empezar();
            let mut m = quieto();
            for _ in 0..3000 {
                h.paso(&m);
                h.tomar();
                if !h.en_evento() {
                    break;
                }
            }
            m.sucesos[lado] = 1 << 0x48;
            m.muerto[1 - lado] = true;
            let mut r = None;
            let mut fin = false;
            for _ in 0..2000 {
                h.paso(&m);
                for o in h.tomar().into_iter().flatten() {
                    match o {
                        Orden::Resultado(x) => r = Some(x),
                        Orden::Pelea(2, ..) => fin = true,
                        _ => {}
                    }
                }
            }
            assert_eq!((r, fin), (Some(gana), true));
        }
    }
}
