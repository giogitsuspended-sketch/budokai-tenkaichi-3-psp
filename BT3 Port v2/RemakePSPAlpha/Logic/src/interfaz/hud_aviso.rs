//! HUD de combate, la parte de avisos (src/battle/hud_d_b.c y hud_e.c, HudNotice_*): los anuncios a pantalla completa,
//! con las texturas originales (`assets/hud_aviso_tex.bin`: la hoja de la palabra 4 de la cabecera del archivo de HUD,
//! gHud->res[1]; Scripts/extraccion/export_psp_hud_aviso.py).
//!
//! Portados:
//! - los dos de la entrada al combate (BtlSeqReady_Update / BtlSeqReady_Exit, src/battle/btl_seq.c): el 0, "Ready!"
//!   (HudNotice_UpdateReady / DrawReady), a los 0.8 s, y el 1, "Fight!" (HudNotice_UpdateFight / DrawFight), 2 s
//!   después;
//! - los dos del final por K.O. (BtlSeqFinish_Enter): el 2, "K.O.!" (HudNotice_UpdateKo / DrawKo), y el 3, "Perfect!"
//!   (HudNotice_UpdateBandA / DrawBandA), que sale cuando el ganador no perdió vida en el asalto
//!   (BattleResult_IsWinnerEvent59Clear: el evento 0x59 lo levanta cada pérdida de vida en BtlMember_Damage).
//! Los demás (Ringout, Time Up, Winner, Loser) piden el resto de la secuencia del combate (tiempo, fin del asalto), que
//! el port todavía no tiene.
//!
//! Igual que el juego: el nodo del anuncio en (256, 224); la palabra (sprite 0), los fragmentos / estelas (1..12), el
//! rayo (13) y la banda (14, que en el Ready gira con el nodo 2), con las mismas rampas, escalas, alfas y estados; se
//! actualiza 30 veces por segundo (`paso`) y no mira la pausa.
//!
//! Diferencias con el PS2:
//! - Pantalla: el anuncio va centrado (como el puerto de PC con `PORT_2D_CENTER`): x de pantalla = 240 + (x − 256) ×
//!   escala, con la escala de `hud.rs` (512 × 448 llevado a 480 × 272 sin estirar).
//! - Máscaras: el juego escribe la banda en el bit alto del alfa del cuadro (FBA_1, FRAME_1 solo alfa) y dibuja la
//!   palabra del contexto 2 solo donde está (TEST_2 = DATE); aquí, el stencil de la PSP (como `hud.rs`).
//! - El rayo del Fight y del K.O. se suma al cuadro multiplicado por el alfa que deja la palabra (ALPHA_2 = 0x58:
//!   Cs × Ad + Cd); aquí se suma entero donde la palabra no es transparente (máscara de stencil: sí / no en vez del
//!   alfa).
//! - Sin la voz del locutor (StreamSe_PlayDefault) ni la congelación de los luchadores (BATTLE_FLAG_DEMO: los 0.8 s
//!   antes del Ready y la secuencia del final, que son del área de combate).
//! - Generador aleatorio propio para el temblor del rayo (el juego usa rand() de libc).

use core::ffi::c_void;
use psp::sys::{
    self, BlendFactor, BlendOp, GuPrimitive, GuState, StencilFunc, StencilOperation, TextureColorComponent,
    TextureEffect, TextureFilter, VertexType,
};

use crate::Stats;
use crate::texpack::Paquete;

const SX: f32 = 272.0 / 448.0 * (4.0 / 3.0) / (512.0 / 448.0);
const SY: f32 = 272.0 / 448.0;
const PI: f32 = 3.14159265;

/// Desplazamiento de los doce fragmentos del Ready y del Fight (el `ofs` de HudNotice_UpdateReady / UpdateFight).
const FRAGMENTOS: [[i32; 2]; 12] = [[40, -70], [190, -40], [190, 40], [90, 90], [-109, -61], [-160, -20], [-210, 10],
    [-170, 60], [30, -60], [160, -30], [-150, 30], [-100, 60]];

/// Ramp (Ramp_Start / Ramp_Step), como en `hud.rs`.
#[derive(Clone, Copy, Default)]
struct Ramp {
    parada: bool,
    frames: f32,
    paso: f32,
    valor: f32,
    meta: f32,
}

impl Ramp {
    fn empezar(&mut self, seg: f32, de: f32, a: f32) {
        self.parada = false;
        self.frames = seg * 30.0;
        self.valor = de;
        self.meta = a;
        self.paso = (a - de) / self.frames;
    }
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
    /// Textura de la hoja; -1 = sin textura (HudSprite_InitPlain).
    tex: i16,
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
}

const SPR0: Spr = Spr { tex: -1, x0: 0, x1: 0, y0: 0, y1: 0, u0: 0, u1: 0, v0: 0, v1: 0, c: [0x80; 4], oculto: true };

impl Spr {
    fn rect(&mut self, x0: i32, x1: i32, y0: i32, y1: i32) {
        (self.x0, self.x1, self.y0, self.y1) = (x0, x1, y0, y1);
    }
    fn uv(&mut self, u0: i32, u1: i32, v0: i32, v1: i32) {
        (self.u0, self.u1, self.v0, self.v1) = (u0, u1, v0, v1);
    }
    fn color(&mut self, r: u8, g: u8, b: u8, a: u8) {
        self.c = [r, g, b, a];
    }
    fn mover(&mut self, dx: i32, dy: i32) {
        self.x0 += dx;
        self.x1 += dx;
        self.y0 += dy;
        self.y1 += dy;
    }
    /// HudSprite_Center: el centro del rectángulo al origen del nodo (división entera, como el C).
    fn centrar(&mut self) {
        let cx = (self.x0 + self.x1) / 2;
        let cy = (self.y0 + self.y1) / 2;
        self.mover(-cx, -cy);
    }
    /// HudSprite_Scale: el rectángulo × (sx, sy) respecto al origen del nodo.
    fn escalar(&mut self, sx: f32, sy: f32) {
        self.x0 = (self.x0 as f32 * sx) as i32;
        self.x1 = (self.x1 as f32 * sx) as i32;
        self.y0 = (self.y0 as f32 * sy) as i32;
        self.y1 = (self.y1 as f32 * sy) as i32;
    }
    /// HudSprite_InitPlain.
    fn liso(&mut self, r: u8, g: u8, b: u8, a: u8) {
        self.tex = -1;
        self.uv(0, 0, 0, 0);
        self.color(r, g, b, a);
    }
}

// sprites (HUD_NOTICE_SPR_*)
const S_PALABRA: usize = 0;
const S_PARTE: usize = 1; // fragmentos del Ready / Fight 1..12; estelas del K.O. 2..4; copia del Perfect 1
const S_RAYO: usize = 13;
const S_BANDA: usize = 14;
const S_REPETICION: usize = 15;

/// Anuncio en curso.
#[derive(Clone, Copy, PartialEq)]
enum Anuncio {
    Ninguno,
    /// 0: "Ready!" (HudNotice_UpdateReady / DrawReady).
    Listo,
    /// 1: "Fight!" (HudNotice_UpdateFight / DrawFight).
    Pelea,
    /// 2: "K.O.!" (HudNotice_UpdateKo / DrawKo).
    Ko,
    /// 3: "Perfect!" (HudNotice_UpdateBandA / DrawBandA).
    Perfecto,
}

/// La parte de avisos (HudENotice, gHudNotice).
pub struct HudAviso {
    spr: [Spr; 16],
    anuncio: Anuncio,
    estado: i32,
    rayo_fot: i32,
    ramp_a: Ramp,
    ramp_b: Ramp,
    estela: [f32; 4],
    /// Giro del nodo 2 (la banda del Ready), radianes.
    giro_banda: f32,
    azar: u32,
}

impl HudAviso {
    /// HudNotice_Init (lo que usan los anuncios portados).
    pub fn nuevo(tex: &Paquete) -> HudAviso {
        let mut h = HudAviso {
            spr: [SPR0; 16],
            anuncio: Anuncio::Ninguno,
            estado: -1,
            rayo_fot: 0,
            ramp_a: Ramp::default(),
            ramp_b: Ramp::default(),
            estela: [0.0; 4],
            giro_banda: 0.0,
            azar: 0x6C07_8965,
        };
        h.ini_tex(tex, S_PALABRA, 0);
        h.spr[S_PALABRA].centrar();
        h.ini_tex(tex, S_PARTE, 0);
        h.spr[S_PARTE].centrar();
        h.ini_tex(tex, S_RAYO, 7);
        h.spr[S_RAYO].centrar();
        h.spr[S_BANDA].liso(0x80, 0x80, 0x80, 0x80);
        h.spr[S_BANDA].centrar();
        for s in h.spr.iter_mut() {
            s.oculto = true;
        }
        h
    }

    /// HudSprite_InitTex: textura, rectángulo y UV del tamaño de la textura, color neutro (no cambia si está oculto).
    fn ini_tex(&mut self, tex: &Paquete, i: usize, t: i16) {
        let (w, hh) = tex.entrada(t as usize).map(|e| (e.w, e.h)).unwrap_or((1, 1));
        let s = &mut self.spr[i];
        s.tex = t;
        s.rect(0, w, 0, hh);
        s.uv(0, w, 0, hh);
        s.color(0x80, 0x80, 0x80, 0x80);
    }

    fn azar(&mut self) -> u32 {
        self.azar ^= self.azar << 13;
        self.azar ^= self.azar >> 17;
        self.azar ^= self.azar << 5;
        self.azar
    }

    /// HudNotice_Show: oculta la palabra y sus sprites, vuelve al estado 0 y pone el anuncio.
    fn empezar(&mut self, a: Anuncio) {
        self.spr[S_RAYO].oculto = true;
        for i in 0..12 {
            self.spr[i + 1].oculto = true;
        }
        self.spr[S_PALABRA].oculto = true;
        self.estado = 0;
        self.anuncio = a;
    }

    /// HudNotice_Show(0): "Ready!".
    pub fn mostrar_listo(&mut self) {
        self.empezar(Anuncio::Listo);
    }

    /// HudNotice_Show(1): "Fight!".
    pub fn mostrar_pelea(&mut self) {
        self.empezar(Anuncio::Pelea);
    }

    /// HudNotice_Show(2) ("K.O.!") o HudNotice_Show(3) ("Perfect!").
    pub fn mostrar(&mut self, perfecto: bool) {
        self.empezar(if perfecto { Anuncio::Perfecto } else { Anuncio::Ko });
    }

    /// Hay un anuncio a la vista (sin acabar).
    pub fn activo(&self) -> bool {
        let fin = match self.anuncio {
            Anuncio::Ninguno => return false,
            Anuncio::Listo => 5,
            Anuncio::Pelea => 6,
            Anuncio::Ko => 7,
            Anuncio::Perfecto => 8,
        };
        self.estado >= 0 && self.estado < fin
    }

    /// La palabra (textura `t`) que se encoge o se hincha, 1 + 0.5 (1 − v³), con alfa v³ y los doce fragmentos que
    /// vuelan desde / hacia su sitio y aparecen / se apagan uno tras otro (estado 4 del Ready, estado 1 del Fight).
    fn palabra_y_fragmentos(&mut self, tex: &Paquete, t: i16) {
        let v = self.ramp_b.valor;
        let c = v * v * v; // powf(v, 3)
        self.spr[S_PALABRA].oculto = false;
        self.ini_tex(tex, S_PALABRA, t);
        self.spr[S_PALABRA].centrar();
        self.spr[S_PALABRA].escalar((1.0 - c) * 0.5 + 1.0, (1.0 - c) * 0.5 + 1.0);
        self.spr[S_PALABRA].color(0x80, 0x80, 0x80, (c * 128.0) as u8);
        for i in 0..12 {
            let k = S_PARTE + i;
            self.spr[k].oculto = false;
            self.ini_tex(tex, k, t);
            self.spr[k].centrar();
            let o = FRAGMENTOS[i];
            self.spr[k].mover((o[0] as f32 * (1.0 - c)) as i32, (o[1] as f32 * (1.0 - c)) as i32);
            let a = if i < 6 { v - i as f32 / 30.0 } else { v - (11 - i) as f32 / 30.0 };
            let a = a.clamp(0.0, 1.0);
            let a = a * a * a * 64.0;
            self.spr[k].color(0x80, 0x80, 0x80, a as u8);
        }
    }

    /// HudNotice_UpdateReady.
    fn act_listo(&mut self, tex: &Paquete) {
        match self.estado {
            0 | 1 => {
                if self.estado == 0 {
                    self.spr[S_PALABRA].oculto = false;
                    self.ini_tex(tex, S_PALABRA, 0);
                    self.spr[S_PALABRA].centrar();
                    let b = &mut self.spr[S_BANDA];
                    b.oculto = false;
                    b.rect(0, 32, 0, 4);
                    b.centrar();
                    self.giro_banda = 0.0;
                    self.ramp_a.empezar(0.2, 0.0, 1.0);
                    self.estado = 1;
                }
                let hecho = self.ramp_a.avanzar();
                let v = self.ramp_a.valor * 480.0 + 32.0;
                let b = &mut self.spr[S_BANDA];
                b.oculto = false;
                b.rect(0, v as i32, 0, 4);
                b.centrar();
                if hecho {
                    self.ramp_a.empezar(0.36, 0.0, 1.0);
                    self.estado = 2;
                }
            }
            2 => {
                let hecho = self.ramp_a.avanzar();
                let v = self.ramp_a.valor * 124.0 + 4.0;
                let b = &mut self.spr[S_BANDA];
                b.oculto = false;
                b.rect(0, 512, 0, v as i32);
                b.centrar();
                self.giro_banda = -self.ramp_a.valor * PI;
                if hecho {
                    self.ramp_b.empezar(1.1, 1.0, 0.0);
                    self.estado = 3;
                }
            }
            3 => {
                if self.ramp_b.avanzar() {
                    self.ramp_b.empezar(0.43, 1.0, 0.0);
                    self.estado = 4;
                }
            }
            4 => {
                let hecho = self.ramp_b.avanzar();
                self.palabra_y_fragmentos(tex, 0);
                let c = self.ramp_b.valor * self.ramp_b.valor * self.ramp_b.valor;
                let b = &mut self.spr[S_BANDA];
                b.oculto = false;
                b.liso(0x80, 0x80, 0x80, 0x80);
                b.rect(0, 512, 0, 128);
                b.centrar();
                b.escalar((1.0 - c) * 0.5 + 1.0, (1.0 - c) * 0.5 + 1.0);
                if hecho {
                    self.estado = 5;
                }
            }
            _ => {
                self.spr[S_PALABRA].oculto = true;
                self.spr[S_BANDA].oculto = true;
                for i in 0..12 {
                    self.spr[S_PARTE + i].oculto = true;
                }
            }
        }
    }

    /// HudNotice_UpdateFight.
    fn act_pelea(&mut self, tex: &Paquete) {
        match self.estado {
            0 | 1 => {
                if self.estado == 0 {
                    self.spr[S_PALABRA].oculto = false;
                    self.ini_tex(tex, S_PALABRA, 1);
                    self.spr[S_PALABRA].centrar();
                    let b = &mut self.spr[S_BANDA];
                    b.oculto = false;
                    b.liso(0x80, 0x80, 0x80, 0x80);
                    b.rect(0, 512, 0, 448);
                    b.centrar();
                    self.ramp_b.empezar(0.43, 0.0, 1.0);
                    self.estado = 1;
                }
                let hecho = self.ramp_b.avanzar();
                self.palabra_y_fragmentos(tex, 1);
                if hecho {
                    for i in 0..12 {
                        self.spr[S_PARTE + i].oculto = true;
                    }
                    self.spr[S_PALABRA].color(0x80, 0x80, 0x80, 0x80);
                    self.ramp_b.empezar(0.4, 0.0, 1.0);
                    self.estado = 2;
                }
            }
            2 => {
                if self.ramp_b.avanzar() {
                    self.ramp_b.empezar(0.45, 0.0, 1.0);
                    self.estado = 3;
                }
            }
            3 | 4 => {
                if self.ramp_b.avanzar() {
                    self.ramp_b.empezar(0.2, 1.0, 0.0);
                    self.estado += 1;
                }
            }
            5 => {
                let hecho = self.ramp_b.avanzar();
                let b = &mut self.spr[S_BANDA];
                b.rect(0, 512, 0, (self.ramp_b.valor * 64.0) as i32);
                b.centrar();
                if hecho {
                    self.estado = 6;
                }
            }
            _ => {
                self.spr[S_PALABRA].oculto = true;
                self.spr[S_RAYO].oculto = true;
                return;
            }
        }
        // el rayo en los estados 2..4: entra por la izquierda, tiembla, sale por la derecha apagándose
        self.rayo_por_estado(self.estado - 2, [0xC0, 0x70, 0x60], [192.0, 112.0, 96.0]);
    }

    /// Las tres estelas y la palabra del K.O. con la escala 1 + 0.4 sen(π v) (estados 1 y 2 de UpdateKo).
    fn ko_palabra(&mut self, tex: &Paquete) {
        let s = unsafe { psp::math::sinf(self.ramp_b.valor * PI) }; // Mathf_Sin
        for i in 0..3 {
            self.estela[3 - i] = self.estela[2 - i];
        }
        self.estela[0] = s;
        self.spr[S_PALABRA].oculto = false;
        self.ini_tex(tex, S_PALABRA, 2);
        self.spr[S_PALABRA].centrar();
        self.spr[S_PALABRA].escalar(s * 0.4 + 1.0, s * 0.4 + 1.0);
        let a = (self.ramp_b.valor * 256.0).clamp(0.0, 128.0);
        self.spr[S_PALABRA].color(0x80, 0x80, 0x80, a as u8);
        for i in 0..3 {
            let s = self.estela[i + 1];
            let k = S_PARTE + i + 1;
            self.spr[k].oculto = s == self.estela[0];
            self.ini_tex(tex, k, 2);
            self.spr[k].centrar();
            self.spr[k].escalar(s * 0.4 + 1.0, s * 0.4 + 1.0);
            let a = (self.ramp_b.valor * 256.0).clamp(0.0, 48.0);
            self.spr[k].color(0x80, 0x80, 0x80, a as u8);
        }
    }

    /// El rayo según la fase (0 entra, 1 tiembla, 2 sale; otra, oculto): textura 7, 512 × 42, la fila del fotograma
    /// `rayo_fot` (0..2, avanza cada actualización), del color `c` y, al salir, de `fin` × v.
    fn rayo_por_estado(&mut self, fase: i32, c: [u8; 3], fin: [f32; 3]) {
        if !(0..3).contains(&fase) {
            self.spr[S_RAYO].oculto = true;
            return;
        }
        let f = self.rayo_fot;
        let v = self.ramp_b.valor;
        let dx = match fase {
            0 => -((1.0 - v) * 512.0) as i32,
            1 => (self.azar() % 33) as i32 - 16, // Rand_IntRange(-16, 16)
            _ => ((1.0 - v) * 512.0) as i32,
        };
        let r = &mut self.spr[S_RAYO];
        r.oculto = false;
        r.tex = 7;
        r.rect(0, 512, 0, 42);
        r.uv(0, 512, f * 42, f * 42 + 42);
        r.centrar();
        r.mover(dx, 0);
        if fase == 2 {
            r.color((v * fin[0]) as u8, (v * fin[1]) as u8, (v * fin[2]) as u8, 0x80);
        } else {
            r.color(c[0], c[1], c[2], 0x80);
        }
        self.rayo_fot += 1;
        if self.rayo_fot >= 3 {
            self.rayo_fot = 0;
        }
    }

    /// HudNotice_UpdateKo.
    fn act_ko(&mut self, tex: &Paquete) {
        match self.estado {
            0 | 1 => {
                if self.estado == 0 {
                    self.spr[S_PALABRA].oculto = false;
                    self.ini_tex(tex, S_PALABRA, 2);
                    self.spr[S_PALABRA].centrar();
                    let b = &mut self.spr[S_BANDA];
                    b.oculto = false;
                    b.liso(0x80, 0x80, 0x80, 0x80);
                    b.rect(0, 512, 0, 448);
                    b.centrar();
                    self.estela = [0.0; 4];
                    self.ramp_b.empezar(0.15, 0.0, 0.5);
                    self.estado = 1;
                }
                self.ko_palabra(tex);
                if self.ramp_b.avanzar() {
                    self.ramp_b.empezar(0.4, 0.5, 1.0);
                    self.estado = 2;
                }
            }
            2 => {
                self.ko_palabra(tex);
                // `part[i].flags & 1` con i == 3: la última estela oculta (ya alcanzó a la palabra)
                if self.ramp_b.avanzar() && self.spr[S_PARTE + 3].oculto {
                    self.ramp_b.empezar(0.2, 0.0, 1.0);
                    self.estado = 3;
                }
            }
            3 => {
                if self.ramp_b.avanzar() {
                    self.ramp_b.empezar(0.55, 0.0, 1.0);
                    self.estado = 4;
                }
            }
            4 => {
                if self.ramp_b.avanzar() {
                    self.ramp_b.empezar(0.4, 1.0, 0.0);
                    self.estado = 5;
                }
            }
            5 => {
                if self.ramp_b.avanzar() {
                    self.ramp_b.empezar(0.2, 1.0, 0.0);
                    self.estado = 6;
                }
            }
            6 => {
                if self.ramp_b.avanzar() {
                    self.estado = 7;
                }
                let b = &mut self.spr[S_BANDA];
                b.rect(0, 512, 0, (self.ramp_b.valor * 64.0) as i32);
                b.centrar();
            }
            _ => {
                self.spr[S_PALABRA].oculto = true;
                self.spr[S_PARTE].oculto = true;
                self.spr[S_RAYO].oculto = true;
                return;
            }
        }
        // el rayo en los estados 3..5 (con el estado ya actualizado), en rojo
        self.rayo_por_estado(self.estado - 3, [0xFF, 0x60, 0x60], [255.0, 96.0, 96.0]);
    }

    /// HudNotice_UpdateBandA. Como el juego, el estado 4 empieza la rampa B pero el 5 avanza la A, que ya acabó: la
    /// espera de 0.6 s no ocurre.
    fn act_perfecto(&mut self, tex: &Paquete) {
        let palabra = |h: &mut HudAviso, k: usize| {
            h.ini_tex(tex, k, 3);
            h.spr[k].rect(-256, 256, -32, 32);
            h.spr[k].uv(0, 512, 64, 128);
        };
        match self.estado {
            0 | 1 => {
                if self.estado == 0 {
                    self.spr[S_PALABRA].oculto = false;
                    palabra(self, S_PALABRA);
                    self.spr[S_PARTE].oculto = true;
                    palabra(self, S_PARTE);
                    self.ramp_a.empezar(0.24, 0.0, 1.0);
                    self.estado = 1;
                }
                let hecho = self.ramp_a.avanzar();
                let v = 1.0 - self.ramp_a.valor;
                let b = &mut self.spr[S_BANDA];
                b.oculto = false;
                b.liso(0x80, 0x80, 0x80, 0x80);
                b.rect(0, 512, 0, 4);
                b.centrar();
                b.mover((v * -512.0) as i32, 0);
                if hecho {
                    self.ramp_a.empezar(0.24, 0.0, 1.0);
                    self.estado = 2;
                }
            }
            2 | 6 => {
                let hecho = self.ramp_a.avanzar();
                let v = self.ramp_a.valor * 60.0 + 4.0;
                let b = &mut self.spr[S_BANDA];
                b.liso(0x80, 0x80, 0x80, 0x80);
                b.rect(0, 512, 0, v as i32);
                b.centrar();
                if hecho {
                    if self.estado == 2 {
                        self.ramp_a.empezar(0.25, 0.0, 1.0);
                        self.estado = 3;
                    } else {
                        self.ramp_a.empezar(0.24, 0.0, 1.0);
                        self.estado = 7;
                    }
                }
            }
            3 => {
                if self.ramp_a.avanzar() {
                    self.ramp_a.empezar(0.64, 1.0, 0.0);
                    self.estado = 4;
                }
            }
            4 => {
                let hecho = self.ramp_a.avanzar();
                self.spr[S_PARTE].oculto = false;
                palabra(self, S_PARTE);
                let c = self.ramp_a.valor * self.ramp_a.valor * self.ramp_a.valor; // powf(v, 3)
                self.spr[S_PARTE].color(0x80, 0x80, 0x80, (c * 128.0) as u8);
                let v = (1.0 - c) + 1.0;
                self.spr[S_PARTE].escalar(v, v);
                if hecho {
                    self.ramp_b.empezar(0.6, 1.0, 0.0);
                    self.estado = 5;
                }
            }
            5 => {
                if self.ramp_a.avanzar() {
                    self.ramp_a.empezar(0.24, 1.0, 0.0);
                    self.estado = 6;
                }
            }
            7 => {
                let hecho = self.ramp_a.avanzar();
                let v = self.ramp_a.valor;
                let b = &mut self.spr[S_BANDA];
                b.rect(0, 512, 0, 4);
                b.centrar();
                b.mover((v * 512.0) as i32, 0);
                if hecho {
                    self.estado = 8;
                }
            }
            _ => {
                self.spr[S_PALABRA].oculto = true;
                self.spr[S_BANDA].oculto = true;
                self.spr[S_PARTE].oculto = true;
            }
        }
    }

    /// Coordenadas del juego (nodo del anuncio en (256, 224)) -> pantalla, centrado.
    fn pantalla(x: f32, y: f32, dy: f32) -> (f32, f32) {
        (240.0 + (x - 256.0) * SX, y * SY + dy)
    }

    fn color_psp(s: &Spr) -> u32 {
        // color del PS2 (0x80 = neutro) a la PSP, como `hud.rs`
        let doble = |c: u8| (c as u32 * 2).min(255);
        let (r, g, b) = if s.tex >= 0 { (doble(s.c[0]), doble(s.c[1]), doble(s.c[2])) } else {
            (s.c[0] as u32, s.c[1] as u32, s.c[2] as u32)
        };
        r | g << 8 | b << 16 | doble(s.c[3]) << 24
    }

    unsafe fn sprite(&self, tex: &Paquete, i: usize, dy: f32, st: &mut Stats) {
        let s = &self.spr[i];
        if s.oculto {
            return;
        }
        let (xa, ya) = Self::pantalla((256 + s.x0) as f32, (224 + s.y0) as f32, dy);
        let (xb, yb) = Self::pantalla((256 + s.x1) as f32, (224 + s.y1) as f32, dy);
        let color = Self::color_psp(s);
        unsafe {
            if s.tex >= 0 {
                if !tex.usar(s.tex as usize, s.tex as usize) {
                    return;
                }
                sys::sceGuEnable(GuState::Texture2D);
            } else {
                sys::sceGuDisable(GuState::Texture2D);
            }
            let v = sys::sceGuGetMemory(2 * core::mem::size_of::<V>() as i32) as *mut V;
            *v = V { u: s.u0 as f32, v: s.v0 as f32, color, x: xa, y: ya, z: 0.0 };
            *v.add(1) = V { u: s.u1 as f32, v: s.v1 as f32, color, x: xb, y: yb, z: 0.0 };
            sys::sceGuDrawArray(GuPrimitive::Sprites,
                VertexType::TEXTURE_32BITF | VertexType::COLOR_8888 | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_2D,
                2, core::ptr::null(), v as *const c_void);
        }
        st.llamadas += 1;
    }

    /// La banda sin textura girada `giro` alrededor del origen del nodo (DrawReady: Mtx_RotateZ del nodo 2 sobre el
    /// del anuncio; libvu0, vector fila: x' = x c − y s, y' = x s + y c), como dos triángulos.
    unsafe fn banda_girada(&self, giro: f32, dy: f32, st: &mut Stats) {
        let s = &self.spr[S_BANDA];
        if s.oculto {
            return;
        }
        let (sn, cs) = unsafe { (psp::math::sinf(giro), psp::math::cosf(giro)) };
        let color = Self::color_psp(s);
        let esquinas = [(s.x0, s.y0), (s.x1, s.y0), (s.x0, s.y1), (s.x1, s.y1)];
        unsafe {
            sys::sceGuDisable(GuState::Texture2D);
            let v = sys::sceGuGetMemory(4 * core::mem::size_of::<V>() as i32) as *mut V;
            for (k, &(x, y)) in esquinas.iter().enumerate() {
                let (x, y) = (x as f32, y as f32);
                let (px, py) = Self::pantalla(256.0 + x * cs - y * sn, 224.0 + x * sn + y * cs, dy);
                *v.add(k) = V { u: 0.0, v: 0.0, color, x: px, y: py, z: 0.0 };
            }
            sys::sceGuDrawArray(GuPrimitive::TriangleStrip,
                VertexType::TEXTURE_32BITF | VertexType::COLOR_8888 | VertexType::VERTEX_32BITF | VertexType::TRANSFORM_2D,
                4, core::ptr::null(), v as *const c_void);
        }
        st.llamadas += 1;
    }

    /// Estado normal (contexto 1 sin máscara): mezcla normal, sin stencil.
    unsafe fn normal() {
        unsafe {
            sys::sceGuPixelMask(0);
            sys::sceGuDisable(GuState::StencilTest);
            sys::sceGuDisable(GuState::AlphaTest);
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
        }
    }

    /// HudGfx_ClearAlpha: la máscara (aquí el stencil) a 0 en toda la pantalla.
    unsafe fn borrar_mascara() {
        unsafe {
            sys::sceGuClearStencil(0);
            sys::sceGuClear(sys::ClearBuffer::STENCIL_BUFFER_BIT);
        }
    }

    /// HudNotice_GsBeginMask, contexto 1: escribe la máscara (0xFF) sin color.
    unsafe fn escribir_mascara() {
        unsafe {
            sys::sceGuPixelMask(0x00ff_ffff);
            sys::sceGuDisable(GuState::AlphaTest);
            sys::sceGuEnable(GuState::StencilTest);
            sys::sceGuStencilFunc(StencilFunc::Always, 0xff, 0xff);
            sys::sceGuStencilOp(StencilOperation::Replace, StencilOperation::Replace, StencilOperation::Replace);
        }
    }

    /// HudNotice_GsBeginMask, contexto 2 (TEST_2 = DATE): solo donde está la máscara.
    unsafe fn dentro_de_mascara() {
        unsafe {
            sys::sceGuPixelMask(0);
            sys::sceGuDisable(GuState::AlphaTest);
            sys::sceGuEnable(GuState::StencilTest);
            sys::sceGuStencilFunc(StencilFunc::Equal, 0xff, 0xff);
            sys::sceGuStencilOp(StencilOperation::Keep, StencilOperation::Keep, StencilOperation::Keep);
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
        }
    }

    /// HudNotice_GsBeginAddAlpha: la palabra solo deja su forma (el alfa del cuadro; aquí stencil 2 donde no es
    /// transparente) y el rayo se suma ahí.
    unsafe fn rayo_sumado(&self, tex: &Paquete, dy: f32, st: &mut Stats) {
        unsafe {
            sys::sceGuPixelMask(0x00ff_ffff);
            sys::sceGuEnable(GuState::AlphaTest);
            sys::sceGuAlphaFunc(sys::AlphaFunc::Greater, 0, 0xff);
            sys::sceGuEnable(GuState::StencilTest);
            sys::sceGuStencilFunc(StencilFunc::Always, 2, 0xff);
            sys::sceGuStencilOp(StencilOperation::Keep, StencilOperation::Keep, StencilOperation::Replace);
            self.sprite(tex, S_PALABRA, dy, st);
            sys::sceGuPixelMask(0);
            sys::sceGuDisable(GuState::AlphaTest);
            sys::sceGuStencilFunc(StencilFunc::Equal, 2, 0xff);
            sys::sceGuStencilOp(StencilOperation::Keep, StencilOperation::Keep, StencilOperation::Keep);
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::Fix, BlendFactor::Fix, 0x00ff_ffff, 0x00ff_ffff);
            self.sprite(tex, S_RAYO, dy, st);
            Self::normal();
        }
    }

    /// Hud_Draw de la parte de avisos: actualiza el anuncio (30 por segundo, `paso`) y lo dibuja.
    /// La marca de que es una repetición (HudNotice_ShowReplayMark): el sprite 15, con la textura 8, en (256, 50).
    pub unsafe fn marca_de_repeticion(&mut self, tex: &Paquete, dy: f32, st: &mut Stats) {
        if tex.entrada(8).is_none() {
            return;
        }
        self.spr[S_REPETICION].oculto = false;
        self.ini_tex(tex, S_REPETICION, 8);
        self.spr[S_REPETICION].centrar();
        self.spr[S_REPETICION].mover(0, 50 - 224);
        unsafe {
            sys::sceGuDisable(GuState::DepthTest);
            sys::sceGuDisable(GuState::Lighting);
            sys::sceGuEnable(GuState::Blend);
            sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
            sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
            sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
            self.sprite(tex, S_REPETICION, dy, st);
            sys::sceGuDisable(GuState::Texture2D);
        }
    }

    pub unsafe fn dibujar(&mut self, tex: &Paquete, paso: bool, dy: f32, st: &mut Stats) {
        if paso {
            match self.anuncio {
                Anuncio::Listo => self.act_listo(tex),
                Anuncio::Pelea => self.act_pelea(tex),
                Anuncio::Ko => self.act_ko(tex),
                Anuncio::Perfecto => self.act_perfecto(tex),
                Anuncio::Ninguno => {}
            }
        }
        if !self.activo() {
            return;
        }
        unsafe {
            sys::sceGuDisable(GuState::DepthTest);
            sys::sceGuDisable(GuState::Lighting);
            sys::sceGuEnable(GuState::Blend);
            sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
            sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
            sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
            // la palabra, solo dentro de la banda (DrawReady / DrawFight / DrawKo / DrawBandA)
            Self::borrar_mascara();
            Self::escribir_mascara();
            if self.anuncio == Anuncio::Listo {
                self.banda_girada(self.giro_banda, dy, st);
            } else {
                self.sprite(tex, S_BANDA, dy, st);
            }
            Self::dentro_de_mascara();
            self.sprite(tex, S_PALABRA, dy, st);
            Self::normal();
            match self.anuncio {
                Anuncio::Listo => {
                    for i in 0..12 {
                        self.sprite(tex, S_PARTE + i, dy, st);
                    }
                }
                Anuncio::Pelea => {
                    for i in 0..12 {
                        self.sprite(tex, S_PARTE + i, dy, st);
                    }
                    self.rayo_sumado(tex, dy, st);
                }
                Anuncio::Ko => {
                    for i in 0..4 {
                        self.sprite(tex, S_PARTE + i, dy, st);
                    }
                    self.rayo_sumado(tex, dy, st);
                }
                Anuncio::Perfecto => {
                    // la copia que se hincha y se desvanece, normal
                    self.sprite(tex, S_PARTE, dy, st);
                }
                Anuncio::Ninguno => {}
            }
            sys::sceGuDisable(GuState::StencilTest);
            sys::sceGuDisable(GuState::Texture2D);
        }
    }
}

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
