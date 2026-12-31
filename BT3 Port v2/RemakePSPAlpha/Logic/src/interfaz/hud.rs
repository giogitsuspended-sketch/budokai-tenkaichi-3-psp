//! HUD de combate: la parte de indicadores del juego (vida, ki, Max Power, stock de blast, chispas del modo
//! potenciado), traducida de src/battle/hud_b.c y hud_a_d.c (HudGauge_*), con las texturas originales
//! (`assets/hud_tex.bin`: hoja 0 del archivo de HUD, Scripts/extraccion/export_psp_interfaz.py).
//!
//! Igual que el juego: 76 sprites y un árbol de 12 nodos que se actualiza y dibuja una vez por lado; el lado 1 es el
//! mismo árbol en espejo. Las posiciones, UV, paletas (`tex + sub`), rampas y velocidades son las de HudGauge_Init y
//! sus funciones de actualización.
//!
//! Diferencias con el PS2 (dichas también en Docs/habilidades/KI_REPRESENTACION_VISUAL.md):
//! - Pantalla: el HUD se dibuja en el espacio de 512 × 448 del juego y se lleva a 480 × 272 con la escala de alto
//!   (272 / 448) y la proporción de píxel del PS2 en 4:3 (ancho × 1.1667); el lado 0 pegado a la izquierda y el lado
//!   1 en espejo pegado a la derecha (como el puerto de PC en panorámico).
//! - Máscaras: el juego usa el bit alto del alfa del cuadro (DATE / FBA, HudGauge_GsBeginMask / Mask2); aquí el
//!   stencil de la PSP (el alfa del búfer 8888), con las mismas reglas: los sprites "contexto 2" escriben la máscara y
//!   los "contexto 1" dibujan donde no la hay (Mask), y al revés en Mask2.
//! - Ritmo: el juego actualiza a 30 por segundo; el port dibuja a 60 y solo avanza rampas, estelas y temblores uno de
//!   cada dos cuadros (`paso`). La rampa del ki de reserva, que en el juego avanza también en pausa, va igual.
//! - Generador aleatorio propio (el juego usa rand() de libc, que también lee la simulación).
//! - Sin iconos de estado (no hay modificadores en el port). La cara (nodo 11) sale de `assets/c<pers>_cara.bin`
//!   (la hoja de la cara del archivo del modelo, Scripts/extraccion/export_psp_cara.py), con su tinte rojo del
//!   Kaioken (bit 0x40000 de objeto + 0xA40).

use core::ffi::c_void;
use psp::sys::{
    self, BlendFactor, BlendOp, GuPrimitive, GuState, StencilFunc, StencilOperation, TextureColorComponent,
    TextureEffect, TextureFilter, VertexType,
};

use crate::Stats;
use crate::estado_ge::{Cache, Caja};
use core::cell::Cell;
use crate::texpack::Paquete;

/// El panel del equipo (HudTeam): port de Claude para mofazz.
#[path = "hud_equipo.rs"]
pub mod equipo;

const SX: f32 = 272.0 / 448.0 * (4.0 / 3.0) / (512.0 / 448.0);
const SY: f32 = 272.0 / 448.0;
const ANCHO: f32 = 480.0;

#[derive(Clone, Copy, Default)]
struct Ramp {
    parada: bool,
    frames: f32,
    paso: f32,
    valor: f32,
    meta: f32,
}

impl Ramp {
    /// Ramp_Start: de `de` a `a` en `seg` segundos de 30 pasos.
    fn empezar(&mut self, seg: f32, de: f32, a: f32) {
        self.parada = false;
        self.frames = seg * 30.0;
        self.valor = de;
        self.meta = a;
        self.paso = (a - de) / self.frames;
    }
    /// Ramp_Step: true cuando ha acabado.
    fn avanzar(&mut self) -> bool {
        if self.parada {
            return true;
        }
        self.frames -= 1.0;
        if self.frames <= 0.0001 {
            self.valor = self.meta;
            return true;
        }
        self.valor += self.paso;
        if self.paso > 0.0 {
            if self.meta < self.valor {
                self.valor = self.meta;
            }
        } else if self.valor < self.meta {
            self.valor = self.meta;
        }
        false
    }
}

#[derive(Clone, Copy)]
struct Spr {
    tex: i16,
    sub: u16,
    x0: i32,
    x1: i32,
    y0: i32,
    y1: i32,
    u0: i32,
    u1: i32,
    v0: i32,
    v1: i32,
    c: [u8; 4],
    oculto: bool,
    espejo: bool,
}

const SPR0: Spr = Spr { tex: -1, sub: 0, x0: 0, x1: 0, y0: 0, y1: 0, u0: 0, u1: 0, v0: 0, v1: 0, c: [0x80; 4],
    oculto: false, espejo: false };

impl Spr {
    fn rect(&mut self, x0: i32, x1: i32, y0: i32, y1: i32) {
        (self.x0, self.x1, self.y0, self.y1) = (x0, x1, y0, y1);
    }
    fn uv(&mut self, u0: i32, u1: i32, v0: i32, v1: i32) {
        (self.u0, self.u1, self.v0, self.v1) = (u0, u1, v0, v1);
    }
    fn mover(&mut self, dx: i32, dy: i32) {
        self.x0 += dx;
        self.x1 += dx;
        self.y0 += dy;
        self.y1 += dy;
    }
    fn color(&mut self, r: u8, g: u8, b: u8, a: u8) {
        self.c = [r, g, b, a];
    }
    fn ver(&mut self, si: bool) {
        self.oculto = !si;
    }
    /// HudSprite_InitPlain: rectángulo sin textura.
    fn liso(&mut self, r: u8, g: u8, b: u8, a: u8) {
        self.tex = -1;
        self.uv(0, 0, 0, 0);
        self.c = [r, g, b, a];
    }
}

#[derive(Clone, Copy, Default)]
struct Temblor {
    cuenta: u16,
    amp: u16,
    ox: i32,
    oy: i32,
}

/// Estado de un lado (los arrays [2] de HudBWork).
#[derive(Clone, Copy, Default)]
struct Lado {
    temblor: [Temblor; 3], // panel, vida, ki
    hp_visto: i32,
    hp: i32,
    aura_alfa: i32,
    vida_baja: Ramp,
    blast: i32,
    blast_max: i32,
    ki: i32,
    ki_visto: i32,
    ki_barra: Ramp,
    ki_lleno: Ramp,
    max_power: i32,
    blast_destello: Ramp,
    ki_reserva: i32,
    hp_barra: Ramp,
    hp_baja: i32,
    ki_baja: i32,
    ki_reserva_pulso: Ramp,
    potenciado: bool,
    potenciado_ant: bool,
    vivo: bool,
    /// HudBWork.slide / switching: el panel se aparta mientras dura un relevo.
    aparta: Ramp,
    relevo: bool,
    /// Iconos de estado (HudBWork statMask / statPos / statPrev / statState / statFrom / statTo / statRamp): los que
    /// se ven, cuáles suben, los de antes del último cambio, el paso de la animación (−1 en reposo) y la x de cada
    /// uno antes y después del cambio.
    stat_mask: u32,
    stat_pos: u32,
    stat_prev: u32,
    stat_estado: i32,
    stat_de: [i32; 4],
    stat_a: [i32; 4],
    stat_rampa: Ramp,
}

/// Valores que el juego pasa en Hud_PreUpdate (BtlSide_* / BtlCtrl_*).
pub struct Valores {
    pub hp: i32,
    pub ki: i32,
    /// Parámetro +0x2C mientras el flag 0xBE (sin ki); 0 si no.
    pub ki_reserva: i32,
    pub max_power: i32,
    pub blast: i32,
    pub blast_max: i32,
    pub potenciado: bool,
    pub vivo: bool,
    /// Iconos de estado (bit i) y cuáles suben (combate/estadisticas.rs `iconos`).
    pub iconos: u32,
    pub iconos_suben: u32,
}

pub struct Hud {
    lado: [Lado; 2],
    /// Los 76 de HudGauge y, detrás, los 12 de HudTeam (hud_equipo.rs).
    spr: [Spr; 76 + equipo::SPRITES],
    /// El equipo de cada lado (HudTeam_Set*).
    pub equipo: [equipo::Panel; 2],
    azar: u32,
    /// Lado que se actualiza / dibuja (gHudGauge->side).
    l: usize,
    pub lados_visibles: [bool; 2],
    /// Tamaño de las texturas 0x13..0x16 de los iconos de estado (HudSprite_InitTex los vuelve a poner a ese tamaño).
    tam_icono: [(i32, i32); 4],
    /// Port (Docs/port/RELLENO_PLAN.md): rectángulo que cubrió cada lado en el cuadro anterior (`cajas`) y en este
    /// (`nuevas`, lo van sumando `sprite` y `borrar_mascara`), sin `dy`. La limpieza de la máscara de cada lado
    /// (HudGfx_ClearAlpha) se hace solo en la caja anterior + un margen en vez de en toda la pantalla.
    cajas: [Caja; 2],
    nuevas: [Cell<Caja>; 2],
    /// Port: la textura / paleta que ya tiene el GE (`sprite`), para no volver a cargarla en el sprite siguiente.
    tex_puesta: Cell<Cache>,
}

/// Margen (píxeles) alrededor de la caja del cuadro anterior al limpiar la máscara: cubre el temblor de los nodos entre
/// un cuadro y el siguiente (las chispas, hasta ~8.5 px en vertical).
const MARGEN_CAJA: i32 = 10;

#[repr(C, align(4))]
#[derive(Clone, Copy)]
struct V {
    u: f32,
    v: f32,
    color: u32,
    x: f32,
    y: f32,
    z: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Modo {
    Normal,
    /// HudGauge_GsBeginMask: contexto 1 dibuja donde no hay máscara; contexto 2 la escribe (alfa != 0).
    Mascara,
    /// HudGauge_GsBeginMask2: contexto 1 escribe la máscara (alfa >= 0x7F); contexto 2 suma donde la hay.
    Mascara2,
}

impl Hud {
    /// HudGauge_Init: los sprites y sus rectángulos, UV y texturas de partida.
    pub fn nuevo(tex: &Paquete) -> Hud {
        let mut h = Hud { lado: [Lado::default(); 2], spr: [SPR0; 76 + equipo::SPRITES], equipo: [equipo::Panel::default(); 2], azar: 0x1234_5678, l: 0, lados_visibles: [true; 2],
            cajas: [Caja::vacia(); 2], nuevas: [const { Cell::new(Caja::vacia()) }; 2],
            tex_puesta: Cell::new(Cache::nueva()), tam_icono: [(1, 1); 4] };
        let tam = |t: i16| tex.entrada(t as usize).map(|e| (e.w, e.h)).unwrap_or((1, 1));
        h.tam_icono = [tam(0x13), tam(0x14), tam(0x15), tam(0x16)];
        let s = &mut h.spr;
        // HudSprite_InitTex: textura, paleta tex + sub, rectángulo y UV del tamaño de la textura, color neutro
        let mut ini = |i: usize, t: i16, sub: u16| {
            let (w, hh) = tam(t);
            s[i].tex = t;
            s[i].sub = sub;
            s[i].rect(0, w, 0, hh);
            s[i].uv(0, w, 0, hh);
            s[i].color(0x80, 0x80, 0x80, 0x80);
        };
        ini(0, 6, 0);
        for (i, sub) in [(7, 0), (8, 1), (5, 0), (6, 2), (2, 0), (3, 1), (1, 2), (4, 0)] {
            ini(i, 8, sub);
        }
        for i in 9..15 {
            ini(i, 8, 1);
        }
        for i in 15..20 {
            ini(i, 8, 3);
        }
        for i in 20..25 {
            ini(i, 8, 2);
        }
        for i in 25..30 {
            ini(i, 8, 1);
        }
        for i in 30..35 {
            ini(i, 8, 5);
        }
        ini(35, 0xE, 0);
        ini(36, 0xF, 0);
        ini(37, 8, 0);
        ini(38, 8, 1);
        for i in 39..43 {
            ini(i, 0xF, 0);
        }
        for i in 43..47 {
            ini(i, 0x13 + (i as i16 - 43), 0);
        }
        ini(47, 7, 0);
        for i in 48..53 {
            ini(i, 0xF, 0);
        }
        for i in 53..63 {
            ini(i, 0x10, 0);
        }
        for i in 65..75 {
            ini(i, 0x11, 0);
        }
        ini(75, 0x12, 0);
        // rectángulos y UV de HudGauge_Init
        let s = &mut h.spr;
        s[0].mover(0, 0);
        for (i, uvv, mov) in [(7, 0x30, 0xA0), (8, 0, 0), (5, 0x30, 0xA0), (6, 0, 0), (2, 0x30, 0xA0), (3, 0, 0),
            (1, 0, 0), (4, 0, 0)] {
            s[i].rect(0, 0xA0, 0, 0x10);
            s[i].uv(0, 0xA0, uvv, uvv + 0x10);
            s[i].mover(mov, 0);
        }
        for (k, i) in (9..15).enumerate() {
            s[i].rect(0, 0x10, 0, 0x10);
            s[i].uv(0, 0x10, 0x10, 0x20);
            s[i].mover(k as i32 * 9, 0);
        }
        for (k, i) in (15..20).enumerate() {
            s[i].rect(0, 0xE, 0, 0x11);
            s[i].uv(0x10, 0x1E, 0x10, 0x21);
            s[i].mover(0x20 - k as i32 * 8, 0);
        }
        for base in [20, 25, 30] {
            for (k, i) in (base..base + 5).enumerate() {
                s[i].rect(0, 0x10, 0, 0x11);
                s[i].uv(0x10, 0x20, 0x10, 0x21);
                s[i].mover(0x1C - k as i32 * 7, 0);
            }
        }
        s[35].rect(-32, 0, 0, 0x20);
        s[35].uv(0, 0x20, 0, 0x20);
        s[35].mover(0xA, -6);
        s[36].rect(0, 0x30, 0, 0xC);
        s[36].uv(0, 0x30, 0, 0xC);
        s[36].mover(0x1B, 0x2E);
        s[37].rect(0, 0x1A, 0, 6);
        s[37].uv(0xC0, 0xDA, 0, 6);
        s[37].mover(5, 3);
        s[38].rect(0, 0x1A, 0, 6);
        s[38].uv(0xA1, 0xBB, 0, 6);
        s[38].mover(5, 3);
        s[48].rect(0, 0x30, 1, 0xB);
        s[48].uv(0, 0x30, 0xC, 0x16);
        s[48].mover(0x1B, 0x2E);
        // iconos de estado y sus marcos: sin modificadores, ocultos (HudGauge_UpdateStatIcons con statMask 0)
        for i in (39..47).chain(49..53) {
            s[i].ver(false);
        }
        let cel = [(0, 0), (0x40, 0), (0x80, 0), (0xC0, 0), (0, 0x40), (0x40, 0x40), (0x80, 0x40), (0xC0, 0x40),
            (0x40, 0), (0x80, 0)];
        for (k, i) in (53..63).enumerate() {
            s[i].rect(0, 0x40, 0, 0x40);
            s[i].uv(cel[k].0, cel[k].0 + 0x40, cel[k].1, cel[k].1 + 0x40);
        }
        s[64].liso(0x80, 0x80, 0x80, 0x80);
        s[64].rect(0, 0x40, 0, 0x40);
        s[64].ver(false); // cara: la textura la pone HudGauge_DrawFace al dibujar (si hay hoja de cara)
        for (k, i) in (65..75).enumerate() {
            s[i].ver(false);
            s[i].rect(0, 0x13, 0, 0x16);
            let u = if i < 70 { 0 } else { 0x20 };
            s[i].uv(u, u + 0x13, 0, 0x16);
            s[i].mover((k as i32 % 5) * 8, 0);
        }
        s[75].ver(true);
        s[75].rect(-32, 0, 0, 0x20);
        s[75].uv(0, 0x20, 0, 0x20);
        s[75].mover(0xA, -6);
        h.iniciar_equipo(tex);
        h
    }

    fn rand_rango(&mut self, a: i32, b: i32) -> i32 {
        self.azar = self.azar.wrapping_mul(1103515245).wrapping_add(12345);
        a + ((self.azar >> 8) % ((b - a + 1) as u32)) as i32
    }

    /// HudGauge_SetSwitching y HudTeam_SetSwitching: los paneles se apartan durante el relevo y vuelven con las barras
    /// llenándose desde cero.
    pub fn poner_relevo(&mut self, lado: usize, relevo: bool) {
        let l = &mut self.lado[lado];
        if l.relevo != relevo {
            let (de, a) = if relevo { (0.0, 1.0) } else { (1.0, 0.0) };
            l.aparta.empezar(0.3, de, a);
            if !relevo {
                (l.hp_visto, l.ki_visto) = (0, 0);
            }
        }
        l.relevo = relevo;
        self.equipo[lado].poner_relevo(relevo);
    }

    /// Hud_PreUpdate para un lado: HudGauge_SetHp / SetKi / SetKiReserve / SetMaxPower / SetBlast y el temblor del
    /// panel de ki al entrar en el modo potenciado (BtlCtrl_IsFlag6Raised -> HudGauge_ShakeKi(8, 2)).
    pub fn poner(&mut self, lado: usize, v: &Valores) {
        let l = &mut self.lado[lado];
        l.hp = v.hp;
        // HudGauge_SetKi: ganar una barra reinicia su luz; llegar al máximo, el latido
        if l.ki / 20000 < v.ki / 20000 {
            l.ki_barra.empezar(1.0, 1.0, 0.0);
            if v.ki > 99999 {
                l.ki_lleno.empezar(1.0, 0.0, 1.0);
            }
        }
        l.ki = v.ki;
        l.ki_reserva = v.ki_reserva;
        l.max_power = v.max_power;
        // HudGauge_SetBlast: ganar un stock enciende el dígito
        if l.blast / 100000 < v.blast / 100000 {
            l.blast_destello.empezar(1.0, 1.0, 0.0);
        }
        l.blast = v.blast;
        l.blast_max = v.blast_max;
        l.potenciado = v.potenciado;
        l.vivo = v.vivo;
        if v.potenciado && !l.potenciado_ant {
            for k in [0, 2] {
                l.temblor[k].cuenta = 8;
                l.temblor[k].amp = 2;
            }
        }
        l.potenciado_ant = v.potenciado;
        // HudGauge_SetStatIcons: al cambiar, guarda la colocación anterior y coloca los que se ven cada 24
        let (mask, pos) = (v.iconos, v.iconos_suben);
        if !(mask == l.stat_mask && l.stat_pos == ((mask & pos) | (l.stat_prev & l.stat_pos & !mask))) {
            l.stat_prev = l.stat_mask;
            l.stat_mask = mask;
            l.stat_pos = (mask & pos) | (l.stat_prev & l.stat_pos & !mask);
            l.stat_estado = 0;
            l.stat_de = l.stat_a;
            let mut n = 0;
            for i in 0..4 {
                l.stat_a[i] = n * 24;
                if mask & (1 << i) != 0 {
                    n += 1;
                }
            }
        }
    }

    /// HudGauge_UpdateStatIcons (nodo 9): los iconos 43..46 (texturas 0x13..0x16), sus marcos 39..42 y sus sombras
    /// 49..52. Tras un cambio: 0 / 1 se apagan los que se van (0.2 s), 2 / 3 los que siguen se deslizan a su sitio
    /// (0.3 s, salida cúbica), 4 / 5 se encienden los nuevos (0.2 s); después, en reposo. Claro si sube, oscuro si
    /// baja.
    fn act_iconos(&mut self, paso: bool) {
        let side = self.l;
        let (mask, pos, prev) = { let l = &self.lado[side]; (l.stat_mask, l.stat_pos, l.stat_prev) };
        let quitados = (mask ^ prev) & prev;
        let nuevos = (mask ^ prev) & mask;
        let siguen = mask & prev;
        let mut estado = self.lado[side].stat_estado;
        if estado == 0 {
            estado = if quitados != 0 { 0 } else if nuevos != 0 { 2 } else { -1 };
        }
        let rampa = &mut self.lado[side].stat_rampa;
        match estado {
            0 => {
                rampa.empezar(0.2, 1.0, 0.0);
                estado = 1;
            }
            2 => {
                rampa.empezar(0.3, 0.0, 1.0);
                estado = 3;
            }
            4 => {
                rampa.empezar(0.2, 0.0, 1.0);
                estado = 5;
            }
            _ => {}
        }
        let r = if matches!(estado, 1 | 3 | 5) && paso { rampa.avanzar() } else { false };
        let valor = rampa.valor;
        let (de, a) = (self.lado[side].stat_de, self.lado[side].stat_a);
        for i in 0..4 {
            let bit = 1u32 << i;
            let c = if pos & bit != 0 { [0x80u8, 0x80, 0x80, 0x80] } else { [0x40, 0x40, 0x40, 0x80] };
            // (ver icono, alfa del icono, ver marco, alfa del marco, ver sombra, x)
            let (vi, ai, vm, am, vs, x) = match estado {
                1 if quitados & bit != 0 => (true, (c[3] as f32 * valor) as u8, true, (valor * 128.0) as u8, false, de[i]),
                1 => { let v = prev & bit != 0; (v, c[3], v, 0x80, v, de[i]) }
                3 => {
                    let t = 1.0 - (1.0 - valor) * (1.0 - valor) * (1.0 - valor);
                    let v = siguen & bit != 0;
                    (v, c[3], v, 0x80, v, (de[i] as f32 + (a[i] - de[i]) as f32 * t) as i32)
                }
                5 if nuevos & bit != 0 => (true, (c[3] as f32 * valor) as u8, true, (valor * 128.0) as u8, false, a[i]),
                _ => { let v = mask & bit != 0; (v, c[3], v, 0x80, v, a[i]) }
            };
            let ic = &mut self.spr[43 + i];
            // HudSprite_InitTex: rectángulo y UV del tamaño de la textura
            let (w, h) = self.tam_icono[i];
            ic.rect(0, w, 0, h);
            ic.uv(0, w, 0, h);
            ic.color(c[0], c[1], c[2], ai);
            ic.ver(vi);
            ic.mover(5, -5);
            ic.mover(x, 0);
            let m = &mut self.spr[39 + i];
            m.ver(vm);
            m.color(0x80, 0x80, 0x80, am);
            m.rect(0, 0x2A, 0, 0x16);
            m.uv(0, 0x2A, 0x16, 0x2C);
            m.mover(0x66 + x, 0x18);
            let sh = &mut self.spr[49 + i];
            sh.ver(vs);
            sh.rect(3, 0x27, 1, 0x15);
            sh.uv(0, 0x24, 0x2C, 0x40);
            sh.mover(0x66 + x, 0x18);
        }
        if r {
            estado = match estado {
                1 => 2,
                3 if nuevos != 0 => 4,
                3 => -1,
                _ => 6,
            };
            // los pasos 2 y 4 empiezan su rampa en la actualización siguiente, como el switch del juego al volver
        }
        self.lado[side].stat_estado = estado;
    }

    // ---------------------------------------------------------------- actualización (por lado)

    /// HudGauge_UpdateHpTrail: temblores y estela de la vida.
    fn act_vida_estela(&mut self, paso: bool) {
        for i in 0..3 {
            let (c, a) = (self.lado[self.l].temblor[i].cuenta, self.lado[self.l].temblor[i].amp as i32);
            if c != 0 {
                if !paso {
                    continue;
                }
                let (ox, oy) = (self.rand_rango(-a, a), self.rand_rango(-a, a));
                let t = &mut self.lado[self.l].temblor[i];
                t.cuenta -= 1;
                t.ox = ox;
                t.oy = oy;
            } else {
                let t = &mut self.lado[self.l].temblor[i];
                t.ox = 0;
                t.oy = 0;
            }
        }
        let l = &mut self.lado[self.l];
        if paso {
            l.hp_barra.avanzar();
            if l.hp < l.hp_visto {
                if l.hp < l.hp_visto - 20000 {
                    l.hp_baja = l.hp_baja.max(200);
                } else if l.hp < l.hp_visto - 10000 {
                    l.hp_baja = l.hp_baja.max(150);
                } else if l.hp < l.hp_visto - 5000 {
                    l.hp_baja = l.hp_baja.max(120);
                }
                if l.hp_visto > 10000 && l.hp_visto % 10000 > 0 && l.hp_visto % 10000 <= l.hp_baja {
                    l.hp_barra.empezar(0.2, 1.0, 0.0);
                }
                l.hp_visto -= l.hp_baja;
                if l.hp_visto < l.hp {
                    l.hp_visto = l.hp;
                }
            } else {
                l.hp_visto = l.hp;
                l.hp_baja = 100;
            }
        }
    }

    /// HudGauge_UpdateAura (nodo 10): chispas y destello azul del modo potenciado, destello rojo con poca vida.
    fn act_aura(&mut self, paso: bool) {
        let tbl: [[i32; 4]; 10] = [[0, 0x40, 0, 0x40], [0x40, 0x80, 0, 0x40], [0x80, 0xC0, 0, 0x40], [0xC0, 0x100, 0, 0x40],
            [0, 0x40, 0x40, 0x80], [0x40, 0x80, 0x40, 0x80], [0x80, 0xC0, 0x40, 0x80], [0xC0, 0x100, 0x40, 0x80],
            [0, 0x40, 0x80, 0xC0], [0x40, 0x80, 0x80, 0xC0]];
        {
            let l = &mut self.lado[self.l];
            if paso {
                if l.potenciado && l.vivo {
                    l.aura_alfa = (l.aura_alfa + 0x10).min(0x80);
                } else {
                    l.aura_alfa = (l.aura_alfa - 0x10).max(0);
                }
            }
        }
        let alfa = self.lado[self.l].aura_alfa;
        for i in 0..10 {
            let mut n = i;
            if paso {
                loop {
                    n = self.rand_rango(0, 9) as usize;
                    let s = &self.spr[53 + i];
                    if !(tbl[n][0] == s.u0 && tbl[n][1] == s.u1 && tbl[n][2] == s.v0 && tbl[n][3] == s.v1) {
                        break;
                    }
                }
            }
            let (ox, oy) = if paso { (self.rand_rango(-5, 5), self.rand_rango(-5, 5) - 8) } else { (0, -8) };
            let s = &mut self.spr[53 + i];
            s.uv(tbl[n][0], tbl[n][1], tbl[n][2], tbl[n][3]);
            s.rect(0, 0x40, 0, 0x40);
            s.mover((i as i32 % 5) * 46 + ox, (i as i32 / 5) * 20 + oy);
            s.color(0x80, 0x80, 0x80, alfa as u8);
        }
        // sprite 62: además destello azul (peculiaridad original: era la décima chispa)
        let s = &mut self.spr[62];
        s.liso(0, 0, 0xFF, (alfa as f32 * 0.0078125 * 44.0) as u8);
        s.rect(0, 0x180, 0, 0x6C);
        let l = &mut self.lado[self.l];
        if l.hp <= 10000 && l.vivo {
            if paso && l.vida_baja.avanzar() {
                if l.vida_baja.valor == 0.0 {
                    l.vida_baja.empezar(0.5, 0.0, 1.0);
                } else {
                    l.vida_baja.empezar(0.5, 1.0, 0.0);
                }
            }
        } else if paso && l.vida_baja.avanzar() && l.vida_baja.valor == 1.0 {
            l.vida_baja.empezar(0.5, 1.0, 0.0);
        }
        let v = l.vida_baja.valor;
        let s = &mut self.spr[63];
        s.liso(0xFF, 0, 0, (v * 44.0) as u8);
        s.rect(0, 0x180, 0, 0x6C);
    }

    /// Una fila de cinco barras (ki / estela / reserva / Max Power): barra llena, oculta o cortada desde arriba.
    fn barras(&mut self, base: usize, valor: i32, por: i32, ancho: i32) {
        for i in 0..5 {
            let s = &mut self.spr[base + i];
            let i32_ = i as i32;
            if valor >= i32_ * por + por {
                s.ver(true);
                s.rect(0, ancho, 0, 0x11);
                s.uv(0x10, 0x10 + ancho, 0x10, 0x21);
            } else if i32_ * por >= valor {
                s.ver(false);
            } else {
                let n = (valor - i32_ * por) * 17 / por;
                s.ver(true);
                s.rect(0, ancho, 0x11 - n, 0x11);
                s.uv(0x10, 0x10 + ancho, 0x21 - n, 0x21);
            }
            s.mover(i32_ * 8, 0);
        }
    }

    /// HudGauge_UpdateKi (nodo 4): estela del ki, ki y reserva.
    fn act_ki(&mut self, paso: bool) {
        let l = &mut self.lado[self.l];
        let (visto, ki) = (l.ki_visto, l.ki);
        if ki < visto - 40000 {
            l.ki_baja = l.ki_baja.max(800);
        } else if ki < visto - 20000 {
            l.ki_baja = l.ki_baja.max(606);
        } else {
            l.ki_baja = l.ki_baja.max(400);
        }
        if paso && ki < l.ki_visto {
            l.ki_visto -= l.ki_baja;
        }
        if ki >= l.ki_visto {
            l.ki_visto = ki;
            l.ki_baja = 400;
        }
        let (visto, reserva) = (l.ki_visto, l.ki_reserva);
        if paso && l.ki_reserva_pulso.avanzar() && reserva != 0 {
            if l.ki_reserva_pulso.valor == 0.0 {
                l.ki_reserva_pulso.empezar(0.3, 0.0, 1.0);
            } else {
                l.ki_reserva_pulso.empezar(0.3, 1.0, 0.0);
            }
        }
        let rojo = (l.ki_reserva_pulso.valor * 192.0) as u8;
        // las tres capas con el rectángulo de 0xE x 0x11 y UV (0x10..0x1E, 0x10..0x21) de HudGauge_UpdateKi
        self.barras(20, visto, 20000, 0xE);
        self.barras(25, ki, 20000, 0xE);
        self.barras(15, reserva, 20000, 0xE);
        for i in 15..20 {
            self.spr[i].color(rojo, 0, 0, 0x40);
        }
    }

    /// HudGauge_UpdateKiLamps (nodo 5): luz de la barra recién llena; con el ki lleno, las cinco laten.
    fn act_luces_ki(&mut self, paso: bool) {
        let l = &mut self.lado[self.l];
        let ki = l.ki;
        let barras = ki / 20000;
        let r = if paso { l.ki_barra.avanzar() } else { l.ki_barra.valor == l.ki_barra.meta };
        if r {
            let r2 = if paso { l.ki_lleno.avanzar() } else { false };
            if r2 {
                if l.ki_lleno.valor == 0.0 {
                    l.ki_lleno.empezar(1.0, 0.0, 1.0);
                } else {
                    l.ki_lleno.empezar(1.0, 1.0, 0.0);
                }
            }
            if ki > 99999 {
                let a = (l.ki_lleno.valor * 128.0) as u8;
                for i in 0..5 {
                    self.spr[65 + i].ver(true);
                    self.spr[65 + i].color(0x80, 0x80, 0x80, a);
                }
                return;
            }
        }
        let a = (l.ki_barra.valor * 128.0) as u8;
        for i in 0..5 {
            let s = &mut self.spr[65 + i];
            if barras == i as i32 + 1 {
                s.ver(true);
                s.color(0x80, 0x80, 0x80, a);
            } else {
                s.ver(false);
            }
        }
    }

    /// HudGauge_UpdateMaxPower (nodo 6): cinco barras de 6000, dibujadas como las de ki.
    fn act_mp(&mut self) {
        let v = self.lado[self.l].max_power;
        self.barras(30, v, 6000, 0xE);
    }

    /// HudGauge_UpdateMaxPowerLamps (nodo 7): una luz por barra llena del modo potenciado (tapa la del ki).
    fn act_luces_mp(&mut self) {
        let l = &self.lado[self.l];
        let barras = l.max_power / 6000;
        let a = (l.ki_lleno.valor * 0.8 * 128.0) as u8;
        for i in 0..5 {
            if barras >= i as i32 + 1 {
                self.spr[70 + i].ver(true);
                self.spr[70 + i].color(0x80, 0x80, 0x80, a);
                self.spr[65 + i].ver(false);
            } else {
                self.spr[70 + i].ver(false);
            }
        }
    }

    /// HudGauge_UpdateBlast (nodo 8): dígito del stock, su destello y la barrita hacia el siguiente.
    fn act_blast(&mut self, paso: bool) {
        let tbl: [[i32; 4]; 8] = [[0, 0x20, 0, 0x20], [0x20, 0x40, 0, 0x20], [0x40, 0x60, 0, 0x20], [0x60, 0x80, 0, 0x20],
            [0, 0x20, 0x20, 0x40], [0x20, 0x40, 0x20, 0x40], [0x40, 0x60, 0x20, 0x40], [0x60, 0x80, 0x20, 0x40]];
        let l = &mut self.lado[self.l];
        let (blast, max) = (l.blast, l.blast_max);
        let n = ((blast / 100000) as usize).min(7);
        let r = if paso { l.blast_destello.avanzar() } else { false };
        if r {
            if blast >= max {
                if l.blast_destello.valor == 0.0 {
                    l.blast_destello.empezar(1.0, 0.0, 1.0);
                } else {
                    l.blast_destello.empezar(1.0, 1.0, 0.0);
                }
            } else if l.blast_destello.valor == 1.0 {
                l.blast_destello.empezar(1.0, 1.0, 0.0);
            }
        }
        let v = l.blast_destello.valor;
        for i in [35, 75] {
            let s = &mut self.spr[i];
            s.rect(-0x20, 0, 0, 0x20);
            s.uv(tbl[n][0], tbl[n][1], tbl[n][2], tbl[n][3]);
            s.mover(10, -16);
        }
        self.spr[75].ver(v > 0.0);
        self.spr[75].color(0x80, 0x80, 0x80, (v * 128.0) as u8);
        let w = (blast % 100000) * 25 / 100000;
        self.spr[37].rect(w, w + 0x1A, 0, 6);
        self.spr[37].mover(5, 3);
        let lleno = blast >= max;
        for i in [36, 38, 37, 48] {
            self.spr[i].ver(!lleno);
        }
    }

    /// HudGauge_UpdateHpBarCount: marcas de las barras de vida de reserva.
    fn act_marcas_vida(&mut self) {
        let l = &self.lado[self.l];
        let mut barras = l.hp_visto / 10000;
        if l.hp_visto % 10000 == 0 && barras != 0 {
            barras -= 1;
        }
        let fade = l.hp_barra.valor;
        for i in 0..6 {
            let s = &mut self.spr[9 + i];
            s.color(0x80, 0x80, 0x80, 0x80);
            if (i as i32) < barras {
                s.ver(true);
            } else if i as i32 == barras {
                if fade == 0.0 {
                    s.ver(false);
                } else {
                    s.ver(true);
                    s.color(0x80, 0x80, 0x80, (fade * 128.0) as u8);
                }
            } else {
                s.ver(false);
            }
        }
    }

    /// HudGauge_UpdateHp (hud_a_d.c): barras de vida de 10000 y 160 píxeles; paleta por barras que quedan.
    fn act_vida(&mut self) {
        let l = self.lado[self.l];
        let mut rem = l.hp_visto % 10000;
        let mut bars = l.hp_visto / 10000;
        if rem == 0 && bars != 0 {
            rem = 10000;
            bars -= 1;
        }
        let copiar_rect = |s: &mut [Spr], dst: usize, src: usize| {
            let o = s[src];
            s[dst].rect(o.x0, o.x1, o.y0, o.y1);
        };
        if l.hp_visto != l.hp {
            copiar_rect(&mut self.spr, 5, 6);
            let w = rem * 160 / 10000;
            if w < 3 && rem != 0 && l.hp != 0 && bars == 0 {
                self.spr[5].mover(3, 0);
            } else {
                self.spr[5].mover(w, 0);
            }
            self.spr[6].ver(true);
            self.spr[5].ver(true);
        } else {
            self.spr[5].ver(false);
            self.spr[6].ver(false);
        }
        let mut rem2 = l.hp % 10000;
        let mut bars2 = l.hp / 10000;
        if rem2 == 0 && bars2 != 0 {
            rem2 = 10000;
            bars2 -= 1;
        }
        copiar_rect(&mut self.spr, 7, 8);
        let mut w = rem2 * 160 / 10000;
        if bars2 < bars {
            w = 0;
        }
        if w < 3 && rem2 != 0 && bars == 0 {
            self.spr[7].mover(3, 0);
        } else {
            self.spr[7].mover(w, 0);
        }
        self.spr[8].ver(true);
        self.spr[7].ver(true);
        let sub = |b: i32| if b >= 7 { 5 } else if b >= 2 { 1 } else if b > 0 { 4 } else { 3 };
        self.spr[8].tex = 8;
        self.spr[8].sub = sub(bars);
        self.spr[4].ver(true);
        if bars == bars2 {
            self.spr[1].ver(false);
            self.spr[2].ver(false);
            self.spr[3].ver(true);
        } else {
            self.spr[1].ver(true);
            self.spr[2].ver(true);
            self.spr[3].ver(true);
            copiar_rect(&mut self.spr, 2, 3);
            if bars == bars2 + 1 {
                self.spr[2].mover(rem2 * 160 / 10000, 0);
            }
        }
        if bars - 1 >= 0 {
            self.spr[3].tex = 8;
            self.spr[3].sub = sub(bars - 1);
        } else {
            self.spr[3].ver(false);
            self.spr[4].ver(false);
        }
    }

    // ---------------------------------------------------------------- dibujo

    /// Esquina de la hoja (coordenadas de 512 × 448 del lado 0) -> pantalla de la PSP.
    fn pantalla(&self, x: f32, y: f32, dy: f32) -> (f32, f32) {
        let xs = x * SX;
        (if self.l == 0 { xs } else { ANCHO - xs }, y * SY + dy)
    }

    /// Estado del GE de un modo de máscara y de un contexto (ver `Modo`).
    unsafe fn estado(&self, modo: Modo, ctx2: bool) {
        unsafe {
            sys::sceGuPixelMask(0);
            sys::sceGuDisable(GuState::AlphaTest);
            sys::sceGuDisable(GuState::StencilTest);
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
            match (modo, ctx2) {
                (Modo::Normal, _) => {}
                (Modo::Mascara, false) => {
                    // DATE: solo donde la máscara está a 0
                    sys::sceGuEnable(GuState::StencilTest);
                    sys::sceGuStencilFunc(StencilFunc::Equal, 0, 0xff);
                    sys::sceGuStencilOp(StencilOperation::Keep, StencilOperation::Keep, StencilOperation::Keep);
                }
                (Modo::Mascara, true) => {
                    // FRAME_2 sin color, FBA_2: escribe la máscara donde el texel no es transparente (ATST NOTEQUAL 0)
                    sys::sceGuPixelMask(0x00ff_ffff);
                    sys::sceGuEnable(GuState::AlphaTest);
                    sys::sceGuAlphaFunc(sys::AlphaFunc::NotEqual, 0, 0xff);
                    sys::sceGuEnable(GuState::StencilTest);
                    sys::sceGuStencilFunc(StencilFunc::Always, 0xff, 0xff);
                    sys::sceGuStencilOp(StencilOperation::Keep, StencilOperation::Replace, StencilOperation::Replace);
                }
                (Modo::Mascara2, false) => {
                    // FRAME_1 sin color, FBA_1, ATST GEQUAL 0x7F (alfa del PS2; aquí x2)
                    sys::sceGuPixelMask(0x00ff_ffff);
                    sys::sceGuEnable(GuState::AlphaTest);
                    sys::sceGuAlphaFunc(sys::AlphaFunc::GreaterOrEqual, 0xFE, 0xff);
                    sys::sceGuEnable(GuState::StencilTest);
                    sys::sceGuStencilFunc(StencilFunc::Always, 0xff, 0xff);
                    sys::sceGuStencilOp(StencilOperation::Keep, StencilOperation::Replace, StencilOperation::Replace);
                }
                (Modo::Mascara2, true) => {
                    // ALPHA_2 0x48 (aditivo), DATM 1: solo donde hay máscara
                    sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::Fix, 0, 0xffff_ffff);
                    sys::sceGuEnable(GuState::StencilTest);
                    sys::sceGuStencilFunc(StencilFunc::Equal, 0xff, 0xff);
                    sys::sceGuStencilOp(StencilOperation::Keep, StencilOperation::Keep, StencilOperation::Keep);
                }
            }
        }
    }

    /// HudSprite_DrawAt: el rectángulo del sprite en el nodo (ox, oy), con su textura y paleta.
    unsafe fn sprite(&self, tex: &Paquete, i: usize, ox: i32, oy: i32, dy: f32, modo: Modo, ctx2: bool, st: &mut Stats) {
        let s = &self.spr[i];
        if s.oculto {
            return;
        }
        let (mut xa, ya) = self.pantalla((s.x0 + ox) as f32, (s.y0 + oy) as f32, dy);
        let (mut xb, yb) = self.pantalla((s.x1 + ox) as f32, (s.y1 + oy) as f32, dy);
        // el lado 1 ya sale reflejado al llevar x a 480 - x (u0 queda en el borde derecho): todo el árbol se ve en
        // espejo. Los sprites con espejo propio (HudSprite_SetMirror: dígitos e iconos en el lado 1) se vuelven a
        // reflejar y se leen derechos.
        let (mut u0, mut u1) = (s.u0 as f32, s.u1 as f32);
        if s.espejo {
            core::mem::swap(&mut u0, &mut u1);
        }
        if xa > xb {
            core::mem::swap(&mut xa, &mut xb);
            core::mem::swap(&mut u0, &mut u1);
        }
        let doble = |c: u8| (c as u32 * 2).min(255);
        let textura = s.tex >= 0;
        // con textura el color modula (0x80 = neutro: x2 en la PSP); sin textura es el color tal cual
        let (r, g, b) = if textura { (doble(s.c[0]), doble(s.c[1]), doble(s.c[2])) } else {
            (s.c[0] as u32, s.c[1] as u32, s.c[2] as u32)
        };
        let color = r | g << 8 | b << 16 | doble(s.c[3]) << 24;
        unsafe {
            self.estado(modo, ctx2);
            if textura {
                // misma textura y paleta que el sprite anterior: el GE ya las tiene (no se recargan ni se vacía la
                // caché de texturas)
                let mut c = self.tex_puesta.get();
                let clave = (tex as *const Paquete as usize, s.tex as usize, s.sub as usize);
                if c.cambia(clave) && !tex.usar(s.tex as usize, s.tex as usize + s.sub as usize) {
                    c.olvidar();
                    self.tex_puesta.set(c);
                    return;
                }
                self.tex_puesta.set(c);
                sys::sceGuEnable(GuState::Texture2D);
            } else {
                sys::sceGuDisable(GuState::Texture2D);
            }
            self.sumar_caja(xa, ya - dy, xb, yb - dy);
            let v = sys::sceGuGetMemory(2 * core::mem::size_of::<V>() as i32) as *mut V;
            *v = V { u: u0, v: s.v0 as f32, color, x: xa, y: ya, z: 0.0 };
            *v.add(1) = V { u: u1, v: s.v1 as f32, color, x: xb, y: yb, z: 0.0 };
            sys::sceGuDrawArray(GuPrimitive::Sprites,
                VertexType::TEXTURE_32BITF | VertexType::COLOR_8888 | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_2D,
                2, core::ptr::null(), v as *const c_void);
        }
        st.llamadas += 1;
    }

    /// Suma un rectángulo de pantalla (sin `dy`) a la caja de este cuadro del lado que se dibuja.
    fn sumar_caja(&self, x0: f32, y0: f32, x1: f32, y1: f32) {
        let mut c = self.nuevas[self.l].get();
        c.sumar(x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1));
        self.nuevas[self.l].set(c);
    }

    /// La máscara (stencil) a 0 en `r` = [x0, y0, x1, y1) de pantalla, sin tocar el color (como `borrar_mascara`).
    unsafe fn limpiar_mascara_rect(&self, r: [i32; 4], st: &mut Stats) {
        unsafe {
            sys::sceGuDisable(GuState::Texture2D);
            sys::sceGuDisable(GuState::AlphaTest);
            sys::sceGuPixelMask(0x00ff_ffff);
            sys::sceGuEnable(GuState::StencilTest);
            sys::sceGuStencilFunc(StencilFunc::Always, 0, 0xff);
            sys::sceGuStencilOp(StencilOperation::Replace, StencilOperation::Replace, StencilOperation::Replace);
            let v = sys::sceGuGetMemory(2 * core::mem::size_of::<V>() as i32) as *mut V;
            *v = V { u: 0.0, v: 0.0, color: 0, x: r[0] as f32, y: r[1] as f32, z: 0.0 };
            *v.add(1) = V { u: 0.0, v: 0.0, color: 0, x: r[2] as f32, y: r[3] as f32, z: 0.0 };
            sys::sceGuDrawArray(GuPrimitive::Sprites,
                VertexType::TEXTURE_32BITF | VertexType::COLOR_8888 | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_2D,
                2, core::ptr::null(), v as *const c_void);
            sys::sceGuPixelMask(0);
            sys::sceGuDisable(GuState::StencilTest);
        }
        st.llamadas += 1;
    }

    /// HudSprite_DrawAlphaClear: la máscara a 0 en el rectángulo del sprite, sin tocar el color.
    unsafe fn borrar_mascara(&self, i: usize, ox: i32, oy: i32, dy: f32, st: &mut Stats) {
        let s = &self.spr[i];
        let (mut xa, ya) = self.pantalla((s.x0 + ox) as f32, (s.y0 + oy) as f32, dy);
        let (mut xb, yb) = self.pantalla((s.x1 + ox) as f32, (s.y1 + oy) as f32, dy);
        if xa > xb {
            core::mem::swap(&mut xa, &mut xb);
        }
        self.sumar_caja(xa - 1.0, ya - 1.0 - dy, xb + 1.0, yb + 1.0 - dy);
        unsafe {
            sys::sceGuDisable(GuState::Texture2D);
            sys::sceGuDisable(GuState::AlphaTest);
            sys::sceGuPixelMask(0x00ff_ffff);
            sys::sceGuEnable(GuState::StencilTest);
            sys::sceGuStencilFunc(StencilFunc::Always, 0, 0xff);
            sys::sceGuStencilOp(StencilOperation::Replace, StencilOperation::Replace, StencilOperation::Replace);
            let v = sys::sceGuGetMemory(2 * core::mem::size_of::<V>() as i32) as *mut V;
            *v = V { u: 0.0, v: 0.0, color: 0, x: xa - 1.0, y: ya - 1.0, z: 0.0 };
            *v.add(1) = V { u: 0.0, v: 0.0, color: 0, x: xb + 1.0, y: yb + 1.0, z: 0.0 };
            sys::sceGuDrawArray(GuPrimitive::Sprites,
                VertexType::TEXTURE_32BITF | VertexType::COLOR_8888 | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_2D,
                2, core::ptr::null(), v as *const c_void);
            sys::sceGuPixelMask(0);
            sys::sceGuDisable(GuState::StencilTest);
        }
        st.llamadas += 1;
    }

    /// Hud_Draw de la parte de indicadores: para cada lado, actualizar el árbol y dibujarlo. `paso`: este cuadro es
    /// una actualización del juego (30 por segundo). `dy`: desplazamiento vertical en pantalla. `caras`: la hoja de la
    /// cara del luchador de cada lado (None: sin cara, como el juego con objeto + 0x50 a NULL). `rojo`: el Kaioken
    /// de cada lado (bit 0x40000 de objeto + 0xA40).
    pub unsafe fn dibujar(&mut self, tex: &Paquete, caras: [Option<&Paquete>; 2], rojo: [bool; 2], paso: bool,
                          dy: f32, st: &mut Stats) {
        unsafe {
            sys::sceGuDisable(GuState::DepthTest);
            sys::sceGuDisable(GuState::Lighting);
            sys::sceGuEnable(GuState::Blend);
            sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
            sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
            sys::sceGuTexWrap(sys::GuTexWrapMode::Repeat, sys::GuTexWrapMode::Repeat);
            self.tex_puesta.set(Cache::nueva());
            for lado in 0..2 {
                if !self.lados_visibles[lado] {
                    // al volver a verse, limpieza de pantalla entera (no hay caja del cuadro anterior)
                    self.cajas[lado] = Caja::vacia();
                    continue;
                }
                self.l = lado;
                // HudGauge_SelectSide: los dígitos van en espejo en el lado 1 (y el árbol también: se ven derechos)
                for i in [35, 75, 43, 44, 45, 46] {
                    self.spr[i].espejo = lado == 1;
                }
                // HudTeam va antes que HudGauge (Hud_Draw) y sus máscaras no llegan a ella
                self.dibujar_equipo(tex, paso, dy, st);
                // ---- actualización del árbol (orden de los nodos); HudGauge_UpdatePanel, el del nodo 1
                if paso {
                    self.lado[lado].aparta.avanzar();
                }
                let aparta = self.lado[lado].aparta.valor;
                self.act_aura(paso);
                self.act_vida_estela(paso);
                self.act_ki(paso);
                self.act_luces_ki(paso);
                self.act_mp();
                self.act_luces_mp();
                self.act_blast(paso);
                self.act_iconos(paso);
                self.act_marcas_vida();
                self.act_vida();
                // HudGfx_ClearAlpha: la máscara (alfa del cuadro; aquí el stencil) a 0 en toda la pantalla. Port: solo
                // en la caja del cuadro anterior + MARGEN_CAJA (el HUD solo mira la máscara dentro de sus sprites);
                // sin caja (primer cuadro), pantalla entera como el juego. Sin contorno (main.rs) el 3D escribe su alfa
                // en toda la pantalla: entonces también pantalla entera, porque un sprite nuevo leería ese alfa
                let caja = if crate::modelo::CONTORNO { self.cajas[lado].borrado(dy, MARGEN_CAJA) } else { None };
                match caja {
                    Some(r) => self.limpiar_mascara_rect(r, st),
                    None => {
                        sys::sceGuClearStencil(0);
                        sys::sceGuClear(sys::ClearBuffer::STENCIL_BUFFER_BIT);
                    }
                }
                self.nuevas[lado].set(Caja::vacia());
                // ---- dibujo: nodo 1 (panel, en (-2, 8)) y sus hijos
                let t = self.lado[lado].temblor;
                let (px, py) = ((aparta * -256.0) as i32 - 2 + t[0].ox, (aparta * -224.0) as i32 + 8 + t[0].oy);
                for i in [0, 36, 39, 40, 41, 42] {
                    self.sprite(tex, i, px, py, dy, Modo::Normal, false, st);
                }
                // nodo 10: chispas y destellos dentro de la silueta del panel (HudGauge_DrawAura)
                self.borrar_mascara(47, px, py, dy, st);
                for i in [47, 48, 49, 50, 51, 52] {
                    self.sprite(tex, i, px, py, dy, Modo::Mascara2, false, st);
                }
                self.sprite(tex, 63, px, py, dy, Modo::Mascara2, true, st);
                for i in 53..63 {
                    self.sprite(tex, i, px, py, dy, Modo::Mascara2, true, st);
                }
                self.borrar_mascara(47, px, py, dy, st);
                // nodo 2: marcas de barras de vida (73, 2)
                for i in 9..15 {
                    self.sprite(tex, i, px + 73, py + 2, dy, Modo::Normal, false, st);
                }
                // nodo 3: vida (69, 9), tres pasadas a través de la máscara del sprite 8 (HudGauge_DrawHp)
                let (vx, vy) = (px + 69 + t[1].ox, py + 9 + t[1].oy);
                for grupo in [[(1, false), (2, true), (3, false)], [(4, false), (5, true), (6, false)]] {
                    self.borrar_mascara(8, vx, vy, dy, st);
                    for (i, c2) in grupo {
                        self.sprite(tex, i, vx, vy, dy, Modo::Mascara, c2, st);
                    }
                }
                self.borrar_mascara(8, vx, vy, dy, st);
                self.sprite(tex, 7, vx, vy, dy, Modo::Mascara, true, st);
                self.sprite(tex, 8, vx, vy, dy, Modo::Mascara, false, st);
                // nodo 4: ki (64, 27) y su hijo 5, las luces (-3, -3)
                let (kx, ky) = (px + 64 + t[2].ox, py + 27 + t[2].oy);
                for i in 15..30 {
                    self.sprite(tex, i, kx, ky, dy, Modo::Normal, false, st);
                }
                for i in 65..70 {
                    self.sprite(tex, i, kx - 3, ky - 3, dy, Modo::Normal, false, st);
                }
                // nodo 6: Max Power (64, 27) y su hijo 7
                for i in 30..35 {
                    self.sprite(tex, i, px + 64, py + 27, dy, Modo::Normal, false, st);
                }
                for i in 70..75 {
                    self.sprite(tex, i, px + 61, py + 24, dy, Modo::Normal, false, st);
                }
                // nodo 8: stock de blast (29, 46): barrita a través de la máscara de 37, dígito y destello
                let (bx, by) = (px + 29, py + 46);
                self.borrar_mascara(38, bx, by, dy, st);
                self.sprite(tex, 37, bx, by, dy, Modo::Mascara, true, st);
                self.sprite(tex, 38, bx, by, dy, Modo::Mascara, false, st);
                self.sprite(tex, 35, bx, by, dy, Modo::Normal, false, st);
                self.sprite(tex, 75, bx, by, dy, Modo::Normal, false, st);
                // nodo 9 (102, 24): iconos de estado (HudGauge_DrawSprites)
                for i in 43..47 {
                    self.sprite(tex, i, px + 102, py + 24, dy, Modo::Normal, false, st);
                }
                // nodo 11 (16, 3): la cara (HudGauge_DrawFace): textura del lado de la hoja, tamaño de la textura,
                // color neutro, en espejo en el lado 1
                if let Some(cara) = caras[lado] {
                    let t = lado as i16;
                    let (w, hh) = cara.entrada(t as usize).map(|e| (e.w, e.h)).unwrap_or((0, 0));
                    if w > 0 {
                        let s = &mut self.spr[64];
                        s.tex = t;
                        s.sub = 0;
                        s.rect(0, w, 0, hh);
                        s.uv(0, w, 0, hh);
                        // HudGauge_DrawFace (hud_b.c:874): enrojecida con el Kaioken
                        if rojo[lado] { s.color(0x80, 0x50, 0x70, 0x80) } else { s.color(0x80, 0x80, 0x80, 0x80) }
                        s.espejo = lado == 1;
                        s.ver(true);
                        self.sprite(cara, 64, px + 16, py + 3, dy, Modo::Normal, false, st);
                    }
                }
                self.cajas[lado] = self.nuevas[lado].get();
            }
            sys::sceGuDisable(GuState::StencilTest);
            sys::sceGuDisable(GuState::AlphaTest);
            sys::sceGuPixelMask(0);
            sys::sceGuDisable(GuState::Texture2D);
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
        }
    }
}
