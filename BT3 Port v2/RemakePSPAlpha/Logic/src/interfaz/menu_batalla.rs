//! El menú de pausa y el del resultado del combate: PauseMenu_* (src/battle/hud_0.c) y su motor, BtlMenu_* (hud_0_b.c). Los árboles
//! de menús son los del ejecutable (gPauseMenu*, 0x2C4E70..0x2C6070), en `assets/menu_batalla.bin`.
//!
//! Aquí, el estado y las órdenes; se dibuja en `menu_batalla_ge.rs`. Una actualización (`paso`) por cada 30 Hz.
//!
//! La lista de técnicas (BtlText_*, principio de src/battle/btl_seq.c) sale del texto de cada personaje, `assets/listas.bin`: cada
//! línea empieza por su clase: `$n` página, `*abc` entrada con tres dibujos, `%0` y `%1` detalle, `#` botones, `@` el final;
//! `&ddd` delante es un personaje que hace falta (aquí, siempre desbloqueado).
//!
//! Los cuatro menús de las repeticiones (gPauseMenuReplay*) no están en ese archivo: van aquí, con los textos y las cajas de los demás.
//!
//! Fuera: la página «View Training Content» de las lecciones.

use crate::letra::{Letra, r16};

/// Menús del archivo, en el orden de export_psp_menu_batalla.py.
pub const PAUSA: u8 = 0;
pub const RESULTADO: u8 = 1;
/// PauseMenu_GetMenu(0): el de pausa de cada modo de batalla.
pub fn pausa_de(modo: u8) -> u8 {
    match modo {
        1 => 2,
        2 => 3,
        3 => 4,
        4 => 5,
        5 => 6,
        6 => 7,
        _ => PAUSA,
    }
}
/// PauseMenu_GetMenu con BattleReplay_IsActive: viendo la que se acaba de pelear (REP_*) o una guardada (CARGADA_*).
pub const REP_PAUSA: u8 = 20;
pub const REP_RESULTADO: u8 = 21;
pub const CARGADA_PAUSA: u8 = 22;
pub const CARGADA_RESULTADO: u8 = 23;
/// 0x2C5560, 0x2C56E8, 0x2C57B0 y 0x2C5878: texto, id, caja de sí o no, y tipo.
const REPETICIONES: [&[(i16, u8, bool, u8)]; 4] = [
    &[(-1, 1, false, 2), (0x17, 0x16, false, 2), (3, 0x13, false, 1), (5, 0xD, true, 0), (6, 0xF, true, 0), (0x15, 0x17, true, 0)],
    &[(-1, 1, false, 2), (0x19, 0x19, false, 1), (3, 0x13, false, 1), (5, 0xD, true, 0), (7, 0xE, true, 0), (6, 0xF, true, 0), (0x15, 0x17, true, 0)],
    &[(-1, 1, false, 2), (0x17, 0x16, false, 2), (0x18, 0x1A, true, 0)],
    &[(-1, 1, false, 2), (0x19, 0x19, false, 1), (0x18, 0x1A, true, 0)],
];

/// PauseMenu_GetMenu.
pub fn raiz(pausa: bool, modo: u8, r: &crate::repeticion::Repeticion) -> u8 {
    let ve = modo == 0 && r.modo == crate::repeticion::Modo::Ve;
    match (pausa, ve, r.cargada) {
        (true, true, false) => REP_PAUSA,
        (true, true, true) => CARGADA_PAUSA,
        (false, true, false) => REP_RESULTADO,
        (false, true, true) => CARGADA_RESULTADO,
        (true, ..) => pausa_de(modo),
        (false, ..) => RESULTADO,
    }
}

const MENUS: usize = 24;
const PAGINAS: usize = 10;
/// Entradas a la vista en la lista.
pub const A_LA_VISTA: i32 = 7;
/// Cuadros que tarda una caja en abrirse o cerrarse.
const CUADROS: u8 = 6;
/// Las opciones que no salen: «View Training Content» (0xA), porque el texto de cada lección aún no se exporta; las repeticiones
/// (0x18 y 0x17) si esta pelea no la tiene, y guardarla (0x17) sin el menú, que es quien la guarda.
static mut SIN_VER: bool = true;
static mut SIN_GUARDAR: bool = true;

pub fn con_repeticion(ver: bool, guardar: bool) {
    unsafe { (SIN_VER, SIN_GUARDAR) = (!ver, !(ver && guardar)) }
}

fn escondida(id: u8) -> bool {
    id == 0xA || id == 0x18 && unsafe { SIN_VER } || id == 0x17 && unsafe { SIN_GUARDAR }
}

/// Lo que hace una opción (el `id` de PauseMenu_Update).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sale {
    /// 0xC y 0x13, «Fight Again».
    OtraVez,
    /// 0xD, «Return to Character Select».
    Personajes,
    /// 0xE, «Return to Vs Menu».
    Duelo,
    /// 0xF, «Return to Main Menu».
    Principal,
    /// 0x14, rendirse.
    Rendirse,
    /// 0x12, «Exit training».
    Leccion,
    /// 0x18 y 0x19, «View Replay Data» y verla otra vez.
    Ver,
    /// 0x17, «Save Replay Data»: la guarda el menú (ReplayMenu_*).
    Guardar,
    /// 0x1A, dejar la repetición que se cargó.
    DejarRepeticion,
    /// No es una opción: la pelea se deja sin haberla abandonado (los modos sin menú del resultado).
    Fin,
    Otra(u8),
}

impl Sale {
    fn de(id: u8) -> Sale {
        match id {
            0xC | 0x13 => Sale::OtraVez,
            0xD => Sale::Personajes,
            0xE => Sale::Duelo,
            0xF => Sale::Principal,
            0x14 => Sale::Rendirse,
            0x12 => Sale::Leccion,
            0x18 | 0x19 => Sale::Ver,
            0x17 => Sale::Guardar,
            0x1A => Sale::DejarRepeticion,
            n => Sale::Otra(n),
        }
    }

    /// BTL_REASON_* con BTL_RESULT_ABORT.
    pub fn motivo(self) -> u32 {
        match self {
            Sale::OtraVez => 0x8000,
            Sale::Personajes => 0x10,
            Sale::Duelo => 0x80,
            Sale::Principal => 8,
            Sale::Rendirse => 0x20,
            Sale::Leccion => 0x200,
            Sale::Ver => 0x1_0000,
            Sale::Guardar => 0x1000,
            Sale::DejarRepeticion => 0x20,
            Sale::Fin | Sale::Otra(_) => 0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Paso {
    Nada,
    /// Se ha cerrado (solo el de pausa): sigue el combate.
    Cerrado,
    Elige(Sale),
}

/// Los botones de la actualización: recién pulsados, y con repetición los de la lista (Pad.gamePressed y gameRepeat).
#[derive(Clone, Copy, Default, Debug)]
pub struct Teclas {
    pub arriba: bool,
    pub abajo: bool,
    /// ×.
    pub aceptar: bool,
    /// △.
    pub atras: bool,
    pub start: bool,
    /// Arriba, abajo, izquierda y derecha con repetición.
    pub rep: [bool; 4],
}

/// Pad_CalcRepeat (src/sys/game_pad.c) con la repetición de fábrica: 20 y 1.
#[derive(Clone, Copy, Default)]
pub struct Repite {
    antes: u8,
    cuenta: i32,
}

impl Repite {
    /// `b`: un bit por botón mantenido; `nuevo`, los recién pulsados. Devuelve los que cuentan ahora.
    pub fn paso(&mut self, b: u8, nuevo: u8) -> u8 {
        let mut r = 0;
        if b == self.antes && b != 0 {
            self.cuenta -= 1;
            if self.cuenta < 0 {
                self.cuenta = 1;
                r = b;
            }
        } else {
            (self.antes, self.cuenta) = (b, 20);
        }
        if nuevo != 0 { nuevo } else { r }
    }
}

/// BtlMenu.state.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fase {
    Abre,
    Abriendo,
    Cierra,
    Cerrando,
    Activo,
}

/// BtlMenuItem, lo que no cambia.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Opcion {
    /// Número de texto; negativo, un título de la hoja (`!texto`).
    pub texto: i16,
    pub id: u8,
    pub sub: Option<u8>,
    /// BTL_MENU_ITEM_*: 1 resultado, 2 atrás, 3 lista de técnicas, 4 controles.
    pub tipo: u8,
    /// 1 PauseMenu_ConfirmFunc, 2 PauseMenu_SkillListFunc.
    funcion: u8,
    pub saltada: bool,
}

/// BtlMenu, lo que cambia.
#[derive(Clone, Copy)]
pub struct Menu {
    pub fase: Fase,
    pub cursor: u8,
    abierto: Option<u8>,
    /// Acaba de elegirse la opción abierta (BtlMenuItem.selected).
    elegida: bool,
    pub w: f32,
    pub h: f32,
    dw: f32,
    dh: f32,
    cuadro: u8,
}

/// «Stand» y «Level 1» a «Level 5» (CpuLevel_FromSetting).
const NIVELES: [i32; 6] = [-1, 0, 6, 13, 21, 29];

const CERRADO: Menu = Menu { fase: Fase::Abre, cursor: 0, abierto: None, elegida: false, w: 0.0, h: 0.0, dw: 0.0, dh: 0.0, cuadro: 0 };

/// BtlMenuList.
#[derive(Clone, Copy, Default)]
pub struct Lista {
    pub paginas: i32,
    cuantas: [i32; PAGINAS],
    pub pagina: i32,
    sube: [i32; PAGINAS],
    cursor: [i32; PAGINAS],
}

impl Lista {
    pub fn cuantas(&self) -> i32 {
        self.cuantas[self.pagina as usize]
    }
    pub fn sube(&self) -> i32 {
        self.sube[self.pagina as usize]
    }
    pub fn cursor(&self) -> i32 {
        self.cursor[self.pagina as usize]
    }

    /// BtlText_CountEntries.
    fn contar(&mut self, texto: &str) {
        (self.paginas, self.cuantas) = (0, [0; PAGINAS]);
        let mut p = None;
        for l in lineas(texto) {
            match l.clase {
                b'$' => {
                    p = l.numero(0).filter(|&n| (n as usize) < PAGINAS);
                    self.paginas = (self.paginas + 1).min(PAGINAS as i32);
                }
                b'*' => {
                    if let Some(p) = p {
                        self.cuantas[p as usize] += 1;
                    }
                }
                _ => {}
            }
        }
    }

    /// PauseMenu_SkillListFunc. Devuelve si suena.
    fn mover(&mut self, rep: [bool; 4]) -> bool {
        let [arriba, abajo, izq, der] = rep;
        let mut suena = izq || der;
        self.pagina += der as i32 - izq as i32;
        if self.pagina > self.paginas - 1 {
            self.pagina = 0;
        }
        if self.pagina < 0 {
            self.pagina = (self.paginas - 1).max(0);
        }
        let p = self.pagina as usize;
        let max = self.cuantas[p] - 1;
        let d = if abajo { arriba as i32 * -1 + 1 } else { -(arriba as i32) };
        suena |= (d < 0 && self.cursor[p] != 0) || (d > 0 && self.cursor[p] != max);
        self.cursor[p] = (self.cursor[p] + d).min(max).max(0);
        self.sube[p] = self.sube[p].clamp(self.cursor[p] - (A_LA_VISTA - 1), self.cursor[p]);
        suena
    }
}

/// Una línea de la lista de técnicas.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Linea<'a> {
    pub clase: u8,
    /// Lo que sigue a la clase.
    pub resto: &'a str,
}

impl<'a> Linea<'a> {
    pub fn numero(&self, i: usize) -> Option<i32> {
        self.resto.as_bytes().get(i).filter(|c| c.is_ascii_digit()).map(|c| (c - b'0') as i32)
    }
    pub fn desde(&self, i: usize) -> &'a str {
        self.resto.get(i..).unwrap_or("")
    }
}

/// Las líneas hasta el `@`. `&086` mira un dato del luchador que el port no lleva: siempre a plena luz.
pub fn lineas(texto: &str) -> impl Iterator<Item = Linea<'_>> {
    texto.split('\n').map(|l| if l.starts_with('&') { l.get(4..).unwrap_or("") } else { l })
        .filter(|l| !l.is_empty()).take_while(|l| !l.starts_with('@')).filter(|l| l.is_char_boundary(1))
        .map(|l| Linea { clase: l.as_bytes()[0], resto: &l[1..] })
}

/// BtlText_FindEntry: el nombre de la entrada `n` de la lista (las cinco primeras son las técnicas de cada ranura).
pub fn nombre(texto: &str, n: usize) -> Option<&str> {
    lineas(texto).filter(|l| l.clase == b'*').nth(n).map(|l| l.desde(3))
}

pub struct MenuBatalla {
    /// El menú de arriba (BtlMenuWork.top), o ninguno a la vista.
    raiz: Option<u8>,
    menus: [Menu; MENUS],
    pub lista: Lista,
    /// FontIcon_Tick: los dibujos de los botones que se mueven.
    pub reloj: i32,
    /// «COM Settings» (PauseMenu_CpuLevelFunc): el nivel que tiene la consola, y el que se acaba de elegir.
    pub nivel: i32,
    pub nivel_nuevo: Option<i32>,
    /// Sonidos del banco común (Snd_PlaySe(1, id)): 0 mover, 1 elegir, 4 abrir, 5 cerrar.
    sonidos: u8,
}

impl MenuBatalla {
    pub const fn nuevo() -> Self {
        MenuBatalla {
            raiz: None,
            menus: [CERRADO; MENUS],
            lista: Lista { paginas: 0, cuantas: [0; PAGINAS], pagina: 0, sube: [0; PAGINAS], cursor: [0; PAGINAS] },
            reloj: 0,
            nivel: 0,
            nivel_nuevo: None,
            sonidos: 0,
        }
    }

    /// PauseMenu_Reset: al empezar un combate.
    pub fn reiniciar(&mut self) {
        *self = Self::nuevo();
    }

    pub fn visible(&self) -> bool {
        self.raiz.is_some()
    }

    /// Los sonidos de este paso, por orden de número.
    pub fn sonidos(&mut self) -> impl Iterator<Item = i32> + use<> {
        let s = core::mem::take(&mut self.sonidos);
        (0..8).filter(move |i| s & 1 << i != 0)
    }

    fn suena(&mut self, n: u8) {
        self.sonidos |= 1 << n;
    }

    /// La opción `i` del menú `m`. Las que no están portadas no cuentan.
    pub fn opcion(l: &Letra, m: u8, i: usize) -> Option<Opcion> {
        if m >= REP_PAUSA {
            let &(texto, id, si_o_no, tipo) = REPETICIONES.get((m - REP_PAUSA) as usize)?.iter().filter(|o| !escondida(o.1)).nth(i)?;
            // la caja de sí o no es la misma en todos (0x2C4F00): la que abre «Return to Character Select»
            let sub = if si_o_no { Self::opciones(l, RESULTADO).find(|o| o.id == 0xD).and_then(|o| o.sub) } else { None };
            return Some(Opcion { texto, id, sub, tipo, funcion: si_o_no as u8, saltada: i == 0 });
        }
        let b = l.menus();
        let n = r16(b, 0) as usize;
        if m as usize >= n.min(REP_PAUSA as usize) {
            return None;
        }
        let c = 4 + 8 * m as usize;
        let o = 4 + 8 * n + 8 * r16(b, c) as usize;
        (0..r16(b, c + 2) as usize).map(|k| o + 8 * k).filter(|&o| b.get(o + 7).is_some() && !escondida(b[o + 2]))
            .nth(i).map(|o| Opcion {
                texto: r16(b, o) as i16,
                id: b[o + 2],
                sub: (b[o + 3] != 0xFF).then_some(b[o + 3]),
                tipo: b[o + 4],
                funcion: b[o + 5],
                saltada: b[o + 6] != 0,
            })
    }

    pub fn opciones(l: &Letra, m: u8) -> impl Iterator<Item = Opcion> + use<'_> {
        (0..).map_while(move |i| Self::opcion(l, m, i))
    }

    /// Los márgenes de la caja.
    pub fn margen(l: &Letra, m: u8) -> (i32, i32) {
        if m >= REP_PAUSA {
            return (32, 24);
        }
        let (b, c) = (l.menus(), 4 + 8 * m as usize);
        (r16(b, c + 4) as i16 as i32, r16(b, c + 6) as i16 as i32)
    }

    pub fn es_lista(l: &Letra, m: u8) -> bool {
        Self::opcion(l, m, 0).is_some_and(|o| o.tipo == 3)
    }

    /// BtlMenu_GetWidth y BtlMenu_GetHeight.
    pub fn medida(l: &Letra, m: Option<u8>) -> (i32, i32) {
        let Some(m) = m else { return (0, 0) };
        let (px, py) = Self::margen(l, m);
        let (w, h) = if Self::es_lista(l, m) {
            (l.alto * 20, l.alto * 18)
        } else {
            // los títulos también cuentan, con el texto que sale de su número (menos que los demás)
            let w = Self::opciones(l, m).filter(|o| o.texto >= 0).map(|o| l.ancho(l.texto(o.texto as usize), 1.0)).max();
            (w.unwrap_or(0).max(0x80), Self::opciones(l, m).count() as i32 * 28)
        };
        (w + px * 2, h + py * 2)
    }

    /// El menú abierto más adentro (BtlMenu_Draw).
    pub fn a_la_vista(&self, l: &Letra) -> Option<(u8, &Menu)> {
        let mut m = self.raiz?;
        while let Some(s) = self.menus[m as usize].abierto.and_then(|i| Self::opcion(l, m, i as usize)?.sub) {
            m = s;
        }
        Some((m, &self.menus[m as usize]))
    }

    /// PauseMenu_Update con la raíz `raiz` (PAUSA o RESULTADO) y la lista de técnicas del luchador.
    pub fn paso(&mut self, l: &Letra, raiz: u8, t: &Teclas, texto: &str) -> Paso {
        self.raiz = Some(raiz);
        self.reloj += 1;
        self.lista.contar(texto);
        let mut elige = None;
        if self.actualizar(l, None, raiz, t, &mut elige) {
            self.raiz = None;
            return Paso::Cerrado;
        }
        if let Some(id) = elige {
            self.suena(1);
            return Paso::Elige(Sale::de(id));
        }
        Paso::Nada
    }

    /// PauseMenu_ConfirmFunc y PauseMenu_SkillListFunc (BtlMenu_CallItem de la opción abierta).
    fn llamar(&mut self, o: &Opcion, elegida: bool, rep: [bool; 4]) {
        match (o.funcion, o.sub) {
            // la caja de sí o no se abre en «No»
            (1, Some(s)) if elegida => self.menus[s as usize].cursor = 2,
            // se abre en el nivel de ahora («Stand» es el -1) y, mientras está abierta, vale el que marca el cursor
            (3, Some(s)) => {
                let menu = &mut self.menus[s as usize];
                if elegida {
                    menu.cursor = NIVELES.iter().position(|&n| n == self.nivel).unwrap_or(0) as u8 + 1;
                }
                if menu.fase == Fase::Activo {
                    let n = NIVELES[(menu.cursor.max(1) as usize - 1).min(NIVELES.len() - 1)];
                    if n != self.nivel {
                        (self.nivel, self.nivel_nuevo) = (n, Some(n));
                    }
                }
            }
            (2, _) => {
                let antes = self.lista.cursor();
                if self.lista.mover(rep) {
                    self.suena(0);
                }
                if self.lista.cursor() != antes {
                    self.reloj = 0;
                }
            }
            _ => {}
        }
    }

    /// BtlMenu_Update. Cierto cuando acaba de cerrarse.
    fn actualizar(&mut self, l: &Letra, padre: Option<u8>, m: u8, t: &Teclas, elige: &mut Option<u8>) -> bool {
        let k = m as usize;
        let n = Self::opciones(l, m).count() as i32;
        let salta = |c: i32| Self::opcion(l, m, c as usize).is_some_and(|o| o.saltada);
        let pagina = Self::opcion(l, m, 0).is_some_and(|o| o.tipo >= 3);
        // BtlMenu_FixCursor
        if !pagina {
            for _ in 0..n {
                if !salta(self.menus[k].cursor as i32) {
                    break;
                }
                self.menus[k].cursor = ((self.menus[k].cursor as i32 + 1) % n.max(1)) as u8;
            }
        }
        if let Some(i) = self.menus[k].abierto {
            if let Some((o, s)) = Self::opcion(l, m, i as usize).and_then(|o| Some((o, o.sub?))) {
                let elegida = core::mem::take(&mut self.menus[k].elegida);
                self.llamar(&o, elegida, t.rep);
                if self.actualizar(l, Some(m), s, t, elige) {
                    self.menus[k].abierto = None;
                }
                return false;
            }
            self.menus[k].abierto = None;
        }
        let (de, a) = (Self::medida(l, padre), Self::medida(l, Some(m)));
        let menu = &mut self.menus[k];
        match menu.fase {
            Fase::Abre | Fase::Cierra => {
                let abre = menu.fase == Fase::Abre;
                let (x, y) = if abre { (de, a) } else { (a, de) };
                (menu.fase, menu.cuadro) = (if abre { Fase::Abriendo } else { Fase::Cerrando }, 0);
                (menu.w, menu.h) = (x.0 as f32, x.1 as f32);
                (menu.dw, menu.dh) = ((y.0 - x.0) as f32 / 6.0, (y.1 - x.1) as f32 / 6.0);
                self.suena(if abre { 4 } else { 5 });
                self.crecer(k, a, de)
            }
            Fase::Abriendo | Fase::Cerrando => self.crecer(k, a, de),
            Fase::Activo => {
                let arriba_del_todo = padre.is_none();
                if t.atras && (!arriba_del_todo || m != RESULTADO) || t.start && arriba_del_todo && m != RESULTADO {
                    menu.fase = Fase::Cierra;
                    return false;
                }
                let d = if t.abajo { 1 } else { -(t.arriba as i32) };
                if d != 0 && !pagina {
                    let mut c = menu.cursor as i32;
                    for _ in 0..n {
                        c = (c + d + n) % n;
                        if !salta(c) {
                            break;
                        }
                    }
                    menu.cursor = c as u8;
                    self.suena(0);
                } else if t.aceptar {
                    let c = menu.cursor;
                    let Some(o) = Self::opcion(l, m, c as usize) else { return false };
                    if let Some(s) = o.sub {
                        (menu.abierto, menu.elegida) = (Some(c), true);
                        self.actualizar(l, Some(m), s, t, elige);
                    } else if o.tipo == 2 {
                        menu.fase = Fase::Cierra;
                    } else if o.tipo == 1 {
                        // BtlMenu_FindResult: desde dentro cuenta la opción de arriba que abrió la caja
                        let raiz = self.raiz.unwrap_or(m);
                        *elige = Self::opcion(l, raiz, self.menus[raiz as usize].cursor as usize).map(|o| o.id);
                    }
                }
                false
            }
        }
    }

    fn crecer(&mut self, k: usize, a: (i32, i32), de: (i32, i32)) -> bool {
        let menu = &mut self.menus[k];
        menu.w += menu.dw;
        menu.h += menu.dh;
        menu.cuadro += 1;
        if menu.cuadro < CUADROS {
            return false;
        }
        let abre = menu.fase == Fase::Abriendo;
        let fin = if abre { a } else { de };
        (menu.w, menu.h) = (fin.0 as f32, fin.1 as f32);
        menu.fase = if abre { Fase::Activo } else { Fase::Abre };
        !abre
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::letra::de_prueba;

    /// Un árbol como el de pausa: título, seguir, técnicas, y dos salidas con su caja de sí o no.
    fn arbol() -> Letra {
        let mut b: Vec<u8> = vec![];
        let w = |b: &mut Vec<u8>, l: &[i16]| l.iter().for_each(|x| b.extend(x.to_le_bytes()));
        w(&mut b, &[4, 0]);
        for (de, n) in [(0, 5), (5, 3), (8, 1), (9, 3)] {
            w(&mut b, &[de, n, 32, 24]);
        }
        for (t, r) in [
            (-1, [1, 0xFF, 2, 0, 1, 0]), (0, [8, 0xFF, 2, 0, 0, 0]), (0, [9, 2, 0, 2, 0, 0]), (0, [0xD, 3, 0, 1, 0, 0]),
            (0, [0xF, 3, 0, 1, 0, 0]),
            (-1, [1, 0xFF, 2, 0, 1, 0]), (0, [0x13, 0xFF, 1, 0, 0, 0]), (0, [0x18, 0xFF, 1, 0, 0, 0]),
            (0, [1, 0xFF, 3, 0, 1, 0]),
            (-3, [1, 0xFF, 2, 0, 1, 0]), (0, [0, 0xFF, 1, 0, 0, 0]), (0, [1, 0xFF, 2, 0, 0, 0]),
        ] {
            w(&mut b, &[t]);
            b.extend(r.map(|x: i32| x as u8));
        }
        de_prueba(&b)
    }

    const TEXTO: &str = "$0Uno\n*002AB\n#<PAD=○>\n&086*013CA\n$1Dos\n*000A\n*000B\n*000C\n*000A\n*000A\n*000A\n*000A\n*000B\n@\n*000X\n";
    const X: Teclas = Teclas { arriba: false, abajo: false, aceptar: true, atras: false, start: false, rep: [false; 4] };
    const NADA: Teclas = Teclas { aceptar: false, ..X };
    const ABAJO: Teclas = Teclas { abajo: true, rep: [false, true, false, false], ..NADA };

    fn quieto(m: &mut MenuBatalla, l: &Letra, r: u8, n: usize) -> Paso {
        (0..n).map(|_| m.paso(l, r, &NADA, TEXTO)).last().unwrap()
    }

    #[test]
    fn pausa_seguir_y_salir() {
        let l = arbol();
        let mut m = MenuBatalla::nuevo();
        // se abre en seis cuadros, y suena
        m.paso(&l, PAUSA, &NADA, TEXTO);
        assert_eq!(m.sonidos().collect::<Vec<_>>(), [4]);
        assert_eq!(quieto(&mut m, &l, PAUSA, 5), Paso::Nada);
        let (k, v) = m.a_la_vista(&l).unwrap();
        assert_eq!((k, v.fase, v.cursor, v.w), (0, Fase::Activo, 1, 128.0 + 64.0));
        assert_eq!(MenuBatalla::medida(&l, Some(0)), (192, 5 * 28 + 48));
        // seguir: seis cuadros para cerrarse
        m.paso(&l, PAUSA, &X, TEXTO);
        assert_eq!(quieto(&mut m, &l, PAUSA, 5), Paso::Nada);
        assert_eq!(quieto(&mut m, &l, PAUSA, 1), Paso::Cerrado);
        assert!(!m.visible());
        // la salida a la elección de personaje pregunta, con el cursor en «No»
        quieto(&mut m, &l, PAUSA, 6);
        (m.paso(&l, PAUSA, &ABAJO, TEXTO), m.paso(&l, PAUSA, &ABAJO, TEXTO));
        m.paso(&l, PAUSA, &X, TEXTO);
        quieto(&mut m, &l, PAUSA, 5);
        let (k, v) = m.a_la_vista(&l).unwrap();
        assert_eq!((k, v.cursor, v.fase), (3, 2, Fase::Activo));
        m.paso(&l, PAUSA, &ABAJO, TEXTO); // da la vuelta y se salta el título
        assert_eq!(m.paso(&l, PAUSA, &X, TEXTO), Paso::Elige(Sale::Personajes));
    }

    #[test]
    fn el_del_resultado_no_se_cierra() {
        let l = arbol();
        let mut m = MenuBatalla::nuevo();
        quieto(&mut m, &l, RESULTADO, 6);
        let t = Teclas { atras: true, start: true, ..NADA };
        assert_eq!((0..9).map(|_| m.paso(&l, RESULTADO, &t, TEXTO)).last(), Some(Paso::Nada));
        assert!(m.visible());
        // sin las repeticiones solo queda pelear otra vez
        assert_eq!(MenuBatalla::opciones(&l, RESULTADO).count(), 2);
        assert_eq!(m.paso(&l, RESULTADO, &X, TEXTO), Paso::Elige(Sale::OtraVez));
        assert_eq!(Sale::OtraVez.motivo(), 0x8000);
    }

    #[test]
    fn la_lista_de_tecnicas() {
        let l = arbol();
        let mut m = MenuBatalla::nuevo();
        quieto(&mut m, &l, PAUSA, 6);
        m.paso(&l, PAUSA, &ABAJO, TEXTO);
        m.paso(&l, PAUSA, &X, TEXTO);
        quieto(&mut m, &l, PAUSA, 6);
        assert_eq!((m.lista.paginas, m.lista.cuantas()), (2, 2));
        let der = Teclas { rep: [false, false, false, true], ..NADA };
        m.paso(&l, PAUSA, &der, TEXTO);
        for _ in 0..9 {
            m.paso(&l, PAUSA, &ABAJO, TEXTO);
        }
        assert_eq!((m.lista.pagina, m.lista.cuantas(), m.lista.cursor(), m.lista.sube()), (1, 8, 7, 1));
        m.paso(&l, PAUSA, &der, TEXTO); // da la vuelta
        assert_eq!((m.lista.pagina, m.lista.cursor()), (0, 0));
        assert_eq!((nombre(TEXTO, 0), nombre(TEXTO, 1), nombre(TEXTO, 40)), (Some("AB"), Some("CA"), None));
    }

    #[test]
    fn repeticion() {
        let mut r = Repite::default();
        let v: Vec<u8> = (0..26).map(|i| r.paso(1, (i == 0) as u8)).collect();
        assert_eq!(v.iter().position(|&x| x != 0), Some(0));
        assert_eq!(v.iter().enumerate().skip(1).filter(|x| *x.1 != 0).map(|x| x.0).collect::<Vec<_>>(), [21, 23, 25]);
    }
}
