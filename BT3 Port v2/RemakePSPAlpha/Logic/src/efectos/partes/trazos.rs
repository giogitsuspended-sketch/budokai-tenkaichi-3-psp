//! Trazos: el campo de trazos de las técnicas (módulo EftStreak, src/battle/eft_t_b.c; tipos en include/battle/eft_t.h).
//! Un campo son hasta 255 cuadros largos que corren a lo largo de un eje de la vista, repartidos a lo ancho de una
//! banda con un hueco en el medio, en el mundo alrededor de un punto delante de la cámara o sobre la pantalla. Los
//! arranca EftRushShot_UpdateStageFx con el bit 0x80 de la víctima (efectos/rush.rs) y los para con el 0x100: son las
//! líneas diagonales del final de la Ultimate 0x2E8 de Goku (End).
//!
//! Datos: `assets/trazos_eft.bin` (Scripts/extraccion/export_psp_trazos.py): BT3C con la numeración del archivo común
//! 3, entradas 0x24D (texturas, BT3T), 0x24E (un color RGBA en float por índice, 0x80 = neutro) y 0x24F..0x258
//! (EftStreakDef de los 10 tipos). Se simula a 30 pasos por segundo; el dibujo está en efectos/dibujo/trazos.rs.
//!
//! Diferencias: generador aleatorio propio en lugar de Rand_FloatRange (VU0); BtlScene_IsEffectStopped se reduce a
//! `parado` (pausa / hit-stop); el fin por corte de cámara (endMode 2, EftCam_IsActive) no se porta; el paso de la
//! animación de la textura (EftVram_AddImage) no se porta: imagen 0 con la paleta del índice de color.

use crate::emisor::Archivo;
use crate::ptcl::{Azar, Blk};

pub const MAX_TRAZOS: usize = 360; // EFT_STREAK_MAX
pub const MAX_CAMPOS: usize = 3; // BtlTask_CreateChildList(task, 3, ...)
pub const TIPOS: usize = 10; // EFT_STREAK_KINDS
const ENT_TEX: usize = 0x24D;
const ENT_COLORES: usize = 0x24E;
const ENT_TIPO0: usize = 0x24F;

// EftStreakDef (eft_t.h)
// (los rangos van 4 bytes tras cada mínimo: `tirar` los lee con o + 4)
mod d {
    pub const WIDTH_MIN: usize = 0x00;
    pub const LENGTH_MIN: usize = 0x08;
    pub const LIFE_MIN: usize = 0x10;
    pub const DELAY_MAX: usize = 0x18;
    pub const START_DELAY: usize = 0x20;
    pub const FADE_FRAMES: usize = 0x24;
    pub const POS_MIN: usize = 0x28;
    pub const SPEED_MIN: usize = 0x30;
    pub const SPREAD: usize = 0x38;
    pub const HOLE: usize = 0x3C;
    pub const END_MODE: usize = 0x40;
    pub const SPACE: usize = 0x44;
    pub const BLEND: usize = 0x48;
    pub const COUNT: usize = 0x49;
}

// EFT_STREAK_* (flags del campo)
const F_ALIVE: u32 = 0x002;
const F_STOP: u32 = 0x004;
const F_DEAD: u32 = 0x008;
pub(crate) const F_WORLD: u32 = 0x200;
pub(crate) const F_AT_CHAR: u32 = 0x400;

// EFT_STREAK_ITEM_* (flags de un trazo)
const I_USED: u32 = 0x02;
pub(crate) const I_DRAWN: u32 = 0x10;
const I_EXPIRED: u32 = 0x80;
const NIL: u16 = u16::MAX;

/// EftStreak (0x40 bytes en el juego).
#[derive(Clone, Copy)]
pub struct Trazo {
    pub color: [f32; 4],
    pub ancho: f32,
    pub largo: f32,
    pub pos: f32,
    velocidad: f32,
    pub desplaz: f32,
    tiempo: f32,
    vida: f32,
    espera: f32,
    pub flags: u32,
    sig: u16,
}

const TRAZO0: Trazo = Trazo { color: [0.0; 4], ancho: 0.0, largo: 0.0, pos: 0.0, velocidad: 0.0, desplaz: 0.0,
    tiempo: 0.0, vida: 0.0, espera: 0.0, flags: 0, sig: NIL };

/// EftStreakWork (0x80 bytes en el juego).
#[derive(Clone, Copy)]
pub struct Campo {
    tipo: u8,
    pub color: u8,
    /// Luchador dueño (0 jugador, 1 rival): BtlCharApi_GetNodePos / GetHeight / IsInTechnique.
    pub lado: u8,
    pub angulo: f32,
    cubre: f32,
    temporizador: f32,
    espera: f32,
    fundido: f32,
    pub alfa: f32,
    creados: u8,
    pub flags: u32,
    cabeza: u16,
    cola: u16,
    /// Generación del hueco: el identificador que devuelve `empezar` la lleva para que `parar` no toque otro campo.
    generacion: u8,
}

const CAMPO0: Campo = Campo { tipo: 0, color: 0, lado: 0, angulo: 0.0, cubre: 1.0, temporizador: 0.0, espera: 0.0,
    fundido: 0.0, alfa: 1.0, creados: 0, flags: 0, cabeza: NIL, cola: NIL, generacion: 0 };

/// EftStreakMgr: los 10 tipos, los colores, las texturas y el depósito de 360 trazos.
pub struct Trazos {
    pub arch: Option<Archivo>,
    pub campos: [Campo; MAX_CAMPOS],
    pub pool: [Trazo; MAX_TRAZOS],
    sig: usize,
    azar: Azar,
}

impl Trazos {
    pub const fn nuevo() -> Trazos {
        Trazos { arch: None, campos: [CAMPO0; MAX_CAMPOS], pool: [TRAZO0; MAX_TRAZOS], sig: 0, azar: Azar(0x7A20) }
    }

    /// EftStreakMgr_Init con `trazos_eft.bin`; false si falta o no trae los 10 tipos y los colores.
    pub fn cargar(&mut self, arch: Option<Archivo>) -> bool {
        self.vaciar();
        let ok = arch.is_some_and(|a| {
            a.entrada(ENT_COLORES).is_some_and(|(b, _)| b.len() >= 16)
                && (0..TIPOS).all(|k| a.entrada(ENT_TIPO0 + k).is_some_and(|(b, _)| b.len() >= 0x4A))
        });
        self.arch = if ok { arch } else { None };
        ok
    }

    /// Todos los campos y trazos libres (cambio de combate, EftStreak_Reset).
    pub fn vaciar(&mut self) {
        for c in self.campos.iter_mut() {
            let g = c.generacion;
            *c = CAMPO0;
            c.generacion = g;
        }
        self.pool = [TRAZO0; MAX_TRAZOS];
        self.sig = 0;
    }

    pub fn def(&self, tipo: u8) -> Option<Blk> {
        self.arch?.entrada(ENT_TIPO0 + tipo as usize).map(|(b, _)| Blk(b))
    }

    /// Color `i` de la tabla (entrada 0x24E).
    pub fn color(&self, i: u8) -> [f32; 4] {
        let Some((b, _)) = self.arch.and_then(|a| a.entrada(ENT_COLORES)) else { return [128.0; 4] };
        let c = Blk(b);
        let o = i as usize * 16;
        [c.f(o), c.f(o + 4), c.f(o + 8), c.f(o + 12)]
    }

    /// La hoja de texturas (entrada 0x24D).
    pub fn hoja(&self) -> Option<crate::texpack::Paquete> {
        self.arch?.hoja(ENT_TEX)
    }

    /// EftStreak_Start: el campo `tipo` (0..9) del luchador `lado`, girado `angulo` (rad) sobre el eje de la vista.
    /// `color` 0..6 elige color y textura; 7 es el 1 y lo demás el 2. Devuelve su identificador (hueco + generación).
    pub fn empezar(&mut self, lado: u8, tipo: i32, color: i32, angulo: f32) -> Option<u16> {
        if !(0..TIPOS as i32).contains(&tipo) {
            return None;
        }
        let def = self.def(tipo as u8)?;
        let h = self.campos.iter().position(|c| c.flags & F_ALIVE == 0)?;
        let color = if color < 7 { (color & 0xFF) as u8 } else if color == 7 { 1 } else { 2 };
        let generacion = self.campos[h].generacion.wrapping_add(1);
        let mut c = CAMPO0;
        // EftStreak_Init
        c.tipo = tipo as u8;
        c.color = color;
        c.lado = lado;
        c.espera = def.f(d::START_DELAY);
        c.fundido = def.f(d::FADE_FRAMES);
        c.angulo = angulo;
        c.generacion = generacion;
        c.flags = match def.u32(d::SPACE) {
            0 | 1 => F_WORLD,
            _ => 0, // 2 / 3: sobre la pantalla (EFT_STREAK_SCREEN)
        };
        if matches!(def.u32(d::SPACE), 1 | 3) {
            c.flags |= F_AT_CHAR;
        }
        c.flags |= F_ALIVE;
        self.campos[h] = c;
        Some(h as u16 | (generacion as u16) << 8)
    }

    /// EftStreak_Stop: empieza el fundido del campo.
    pub fn parar(&mut self, id: u16) {
        let (h, generacion) = ((id & 0xFF) as usize, (id >> 8) as u8);
        if let Some(c) = self.campos.get_mut(h).filter(|c| c.generacion == generacion && c.flags & F_ALIVE != 0) {
            c.flags |= F_STOP;
        }
    }

    /// Un paso de 30 Hz de todos los campos (EftStreak_Update). `en_tecnica[lado]`: BtlCharApi_IsInTechnique.
    pub fn paso(&mut self, en_tecnica: [bool; 2], parado: bool) {
        if parado || self.arch.is_none() {
            return;
        }
        for h in 0..MAX_CAMPOS {
            if self.campos[h].flags & F_ALIVE == 0 {
                continue;
            }
            let Some(def) = self.def(self.campos[h].tipo) else { continue };
            let c = &mut self.campos[h];
            if c.espera >= 0.0 {
                c.espera -= 1.0;
            } else {
                // endMode 1: cualquiera de los dos empieza una técnica (el dueño o su oponente)
                if def.u32(d::END_MODE) == 1 && (en_tecnica[0] || en_tecnica[1]) {
                    c.flags |= F_DEAD;
                }
                if c.flags & F_STOP == 0 {
                    self.crear_todos(h, &def);
                }
                let c = &mut self.campos[h];
                if c.flags & F_STOP != 0 {
                    let ff = def.f(d::FADE_FRAMES);
                    c.alfa = if ff != 0.0 { (c.fundido / ff).clamp(0.0, 1.0) } else { 0.0 };
                    c.fundido -= 1.0;
                    if c.fundido < 0.0 {
                        c.flags |= F_DEAD;
                    }
                }
                self.avanzar(h, &def);
                let c = &mut self.campos[h];
                if c.temporizador > 0.0 {
                    c.temporizador -= 1.0;
                    if c.temporizador < 0.0 {
                        c.flags |= F_STOP;
                    }
                }
            }
            if self.campos[h].flags & F_DEAD != 0 {
                // EftStreak_Term: devuelve los trazos al depósito
                let mut i = self.campos[h].cabeza;
                while i != NIL {
                    let s = &mut self.pool[i as usize];
                    s.flags = 0;
                    i = s.sig;
                }
                let g = self.campos[h].generacion;
                self.campos[h] = CAMPO0;
                self.campos[h].generacion = g;
            }
        }
    }

    /// EftStreak_SpawnAll: los trazos del tipo repartidos a lo ancho de la banda; para si se acaba el depósito.
    fn crear_todos(&mut self, h: usize, def: &Blk) {
        let n = def.b(d::COUNT);
        let banda = def.f(d::SPREAD);
        let hueco = banda / n.max(1) as f32;
        while self.campos[h].creados < n {
            let Some(i) = self.libre() else { break };
            let desplaz = banda * 0.5 - hueco * self.campos[h].creados as f32;
            self.tirar(i, h, def, desplaz);
            let s = &mut self.pool[i];
            s.sig = NIL;
            s.flags = I_USED;
            let (cabeza, cola) = (self.campos[h].cabeza, self.campos[h].cola);
            if cabeza == NIL {
                self.campos[h].cabeza = i as u16;
            } else {
                self.pool[cola as usize].sig = i as u16;
            }
            self.campos[h].cola = i as u16;
            self.campos[h].creados += 1;
        }
    }

    /// EftStreak_Alloc: un trazo libre, buscando desde el último entregado.
    fn libre(&mut self) -> Option<usize> {
        if self.sig >= MAX_TRAZOS {
            self.sig = 0;
        }
        let inicio = self.sig;
        let mut i = inicio;
        loop {
            let j = i;
            i = (i + 1) % MAX_TRAZOS;
            if self.pool[j].flags == 0 {
                self.sig = i;
                return Some(j);
            }
            if i == inicio {
                return None;
            }
        }
    }

    fn rango(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.azar.f()
    }

    /// EftStreak_Roll: color, tamaño, posición, velocidad, vida y espera al azar.
    fn tirar(&mut self, i: usize, h: usize, def: &Blk, desplaz: f32) {
        let color = self.color(self.campos[h].color);
        let r = |s: &mut Self, o: usize| {
            let a = def.f(o);
            s.rango(a, a + def.f(o + 4))
        };
        let ancho = r(self, d::WIDTH_MIN);
        let largo = r(self, d::LENGTH_MIN);
        let pos = r(self, d::POS_MIN);
        let velocidad = r(self, d::SPEED_MIN);
        let vida = r(self, d::LIFE_MIN) * 30.0;
        let espera = self.rango(0.0, def.f(d::DELAY_MAX));
        let s = &mut self.pool[i];
        s.color = color;
        (s.ancho, s.largo, s.pos, s.velocidad, s.vida, s.tiempo, s.espera, s.desplaz) =
            (ancho, largo, pos, velocidad, vida, 0.0, espera, desplaz);
    }

    /// EftStreak_Step: espera, movimiento, fundido de entrada en el primer 40 % de la vida y de salida en el resto, y
    /// si se dibuja (fuera del hueco y con alfa); el que caduca se vuelve a tirar en su sitio.
    fn avanzar(&mut self, h: usize, def: &Blk) {
        let c = self.campos[h];
        let base_a = self.color(c.color)[3];
        let medio = def.f(d::SPREAD) * (def.f(d::HOLE) * c.cubre).clamp(0.0, 1.0) * 0.5;
        let mut i = c.cabeza;
        while i != NIL {
            let s = &mut self.pool[i as usize];
            let sig = s.sig;
            if s.espera > 0.0 {
                s.espera -= 1.0;
                i = sig;
                continue;
            }
            s.pos += s.velocidad;
            let mut a = 1.0f32;
            if s.vida > 0.0 {
                let t = s.tiempo / s.vida;
                a = if t < 0.4 { (t / 0.4).clamp(0.0, 1.0) } else { (1.0 - (t - 0.4) / 0.6).clamp(0.0, 1.0) };
                s.tiempo += 1.0;
                if s.vida <= s.tiempo {
                    s.flags |= I_EXPIRED;
                }
            }
            s.color[3] = base_a * c.alfa * a;
            if (s.desplaz < medio && -medio < s.desplaz) || s.color[3] <= 0.0 {
                s.flags &= !I_DRAWN;
            } else {
                s.flags |= I_DRAWN;
            }
            if s.flags & I_EXPIRED != 0 {
                let d2 = s.desplaz;
                self.tirar(i as usize, h, def, d2);
                self.pool[i as usize].flags = I_USED;
            }
            i = sig;
        }
    }

    /// Trazos de un campo, para el dibujo.
    pub fn de(&self, h: usize) -> impl Iterator<Item = &Trazo> {
        let mut i = self.campos[h].cabeza;
        core::iter::from_fn(move || {
            if i == NIL {
                return None;
            }
            let s = &self.pool[i as usize];
            i = s.sig;
            Some(s)
        })
    }

    /// Capa de mezcla del tipo del campo `h` (EftStreakDef.blend: la capa de la tabla de orden).
    pub fn capa(&self, h: usize) -> u8 {
        self.def(self.campos[h].tipo).map(|d| d.b(d::BLEND)).unwrap_or(0)
    }
}

/// El de todo el juego (gEftStreak): los campos de los dos luchadores.
pub static mut TRAZOS: Trazos = Trazos::nuevo();

#[cfg(target_os = "psp")]
#[path = "../dibujo/trazos.rs"]
mod dibujo;
