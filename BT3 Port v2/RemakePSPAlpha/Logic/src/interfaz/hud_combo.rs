//! HUD de combate, la parte de combo (src/battle/hud_c_b.c, HudCombo_*): el contador de golpes, el daño del combo y
//! los mensajes, con las texturas originales (`assets/hud_combo_tex.bin`: la hoja de la palabra 5 de la cabecera del
//! archivo de HUD, gHud->res[2]; Scripts/extraccion/export_psp_interfaz.py).
//!
//! Igual que el juego: 12 sprites en un árbol de 6 nodos (raíz, soporte en (0, 85), mensaje (0, 16), línea de texto
//! (0, 4), daño (0, 80) y golpes (0, 80)) que se actualiza y dibuja una vez por lado. El lado 1 no va en espejo: el
//! juego coloca sus nodos en x' = 372 − x.
//!
//! Lo que lo alimenta (Hud_PreUpdate, src/battle/hud_a.c) son los contadores de combo del que recibe los golpes
//! (BtlMemberCombo, fighter + 0xD40: golpes, daño, temporizador, golpe nuevo, total cambiado), que mantiene
//! BtlMember_Damage. El port no los lleva en `rival.rs`: `Combo` los reproduce desde el contador de golpes del rival y
//! su vida (ver `Combo::paso`).
//!
//! Diferencias con el PS2:
//! - Pantalla: como `hud.rs` (512 × 448 llevado a 480 × 272); el lado 0 pegado a la izquierda y el lado 1 a la
//!   derecha (x de pantalla = 480 − (512 − x) × escala).
//! - La línea de texto (el nombre de la técnica) la dibuja main.rs con `letra_ge.rs`, en el sitio que da `texto`. Sin
//!   el temblor de la vida que pide el daño del combo (HudGauge_ShakeHp, no expuesto por `hud.rs`).
//! - Los mensajes son 0 «Counter!» (flag 0x71), 1 «MAX POWER!» (6), 2 «Lock on» (5), 3 «First Attack!» (0xE3) y 4 «BOOST!»
//!   (0x9C).
//! - En los choques (0xFA, 0xFC) enseña la cuenta del choque (`Combo::choque`, BtlCtrl_GetClashCount).
//! - Generador aleatorio propio para la última cifra del daño mientras cuenta (el juego usa rand() de libc).

use core::ffi::c_void;
use psp::sys::{
    self, BlendFactor, BlendOp, GuPrimitive, GuState, TextureColorComponent, TextureEffect, TextureFilter, VertexType,
};

use crate::Stats;
use crate::texpack::Paquete;

const SX: f32 = 272.0 / 448.0 * (4.0 / 3.0) / (512.0 / 448.0);
const SY: f32 = 272.0 / 448.0;
const ANCHO: f32 = 480.0;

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
    tex: i16,
    x0: i32,
    x1: i32,
    y0: i32,
    y1: i32,
    u0: i32,
    u1: i32,
    v0: i32,
    v1: i32,
    oculto: bool,
}

const SPR0: Spr = Spr { tex: -1, x0: 0, x1: 0, y0: 0, y1: 0, u0: 0, u1: 0, v0: 0, v1: 0, oculto: true };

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
    /// HudSprite_Scale: el rectángulo × (sx, sy) respecto al origen del nodo.
    fn escalar(&mut self, sx: f32, sy: f32) {
        self.x0 = (self.x0 as f32 * sx) as i32;
        self.x1 = (self.x1 as f32 * sx) as i32;
        self.y0 = (self.y0 as f32 * sy) as i32;
        self.y1 = (self.y1 as f32 * sy) as i32;
    }
}

// sprites (HUD_COMBO_SPR_*)
const S_MENSAJE: usize = 0;
const S_DANO: usize = 2; // etiqueta; las cinco cifras en 3..7, las unidades primero
const S_GOLPES: usize = 8; // etiqueta; las tres cifras en 9..11

// estados de los nodos de daño y golpes (HUD_COMBO_ST_*)
const ST_ENTRAR: i32 = 0;
const ST_VISTO: i32 = 3;
const ST_CAMBIO: i32 = 4;
const ST_SALIR: i32 = 7;
const ST_FUERA: i32 = 10;

const DANO_MAX: i32 = 199998;
const GOLPES_MAX: u32 = 999;

const POT: [u32; 6] = [1, 10, 100, 1000, 10000, 100000];

/// La parte de combo (HudCombo, gHudCombo). Los arrays de dos van por lado.
pub struct HudCombo {
    spr: [Spr; 12],
    lado: usize,
    msg_estado: [i32; 2],
    dano_estado: [i32; 2],
    golpes_estado: [i32; 2],
    msg: [i32; 2],
    dano: [i32; 2],
    dano_desde: [i32; 2],
    golpes: [u32; 2],
    golpes_dados: [u32; 2],
    golpes_antes: [u32; 2],
    msg_ramp: [Ramp; 2],
    /// textState, text, textRamp y textAlpha.
    texto_estado: [i8; 2],
    texto: [u8; 2],
    texto_ramp: [Ramp; 2],
    texto_alfa: [f32; 2],
    dano_ramp: [Ramp; 2],
    golpes_ramp: [Ramp; 2],
    cuenta_ramp: [Ramp; 2],
    ocultar: Ramp,
    ultima_cifra: [u32; 2],
    /// Posición (x, y) de cada nodo tras su actualización: (pos + ofs) de la cadena, en coordenadas del juego.
    nodo_msg: (i32, i32),
    nodo_dano: (i32, i32),
    nodo_golpes: (i32, i32),
    dano_visible: bool,
    golpes_visible: bool,
    azar: u32,
}

impl HudCombo {
    /// HudCombo_Init.
    pub fn nuevo(tex: &Paquete) -> HudCombo {
        let mut h = HudCombo {
            spr: [SPR0; 12],
            lado: 0,
            msg_estado: [-1; 2],
            dano_estado: [ST_FUERA; 2],
            golpes_estado: [ST_FUERA; 2],
            msg: [-1; 2],
            dano: [0; 2],
            dano_desde: [0; 2],
            golpes: [0; 2],
            golpes_dados: [0; 2],
            golpes_antes: [0; 2],
            msg_ramp: [Ramp::default(); 2],
            texto_estado: [4; 2],
            texto: [0; 2],
            texto_ramp: [Ramp::default(); 2],
            texto_alfa: [0.0; 2],
            dano_ramp: [Ramp::default(); 2],
            golpes_ramp: [Ramp::default(); 2],
            cuenta_ramp: [Ramp::default(); 2],
            ocultar: Ramp::default(),
            ultima_cifra: [0; 2],
            nodo_msg: (0, 0),
            nodo_dano: (0, 0),
            nodo_golpes: (0, 0),
            dano_visible: false,
            golpes_visible: false,
            azar: 0x2545_F491,
        };
        h.ini_tex(tex, S_MENSAJE, 2);
        h.ini_tex(tex, S_DANO, 2);
        h.spr[S_DANO].rect(0, 128, 0, 32);
        h.spr[S_DANO].uv(0, 128, 32, 64);
        for i in 3..8 {
            h.ini_tex(tex, i, 0);
        }
        h.ini_tex(tex, S_GOLPES, 2);
        h.spr[S_GOLPES].rect(0, 128, -30, 2);
        h.spr[S_GOLPES].uv(0, 128, 2, 32);
        for i in 9..12 {
            h.ini_tex(tex, i, 0);
        }
        // el sprite 1 (la placa de la línea de texto) no tiene textura: solo cuenta su alfa (`act_texto`)
        h
    }

    /// HudSprite_InitTex: textura, rectángulo y UV del tamaño de la textura; queda oculto como en HudCombo_Init.
    fn ini_tex(&mut self, tex: &Paquete, i: usize, t: i16) {
        let (w, hh) = tex.entrada(t as usize).map(|e| (e.w, e.h)).unwrap_or((1, 1));
        let s = &mut self.spr[i];
        s.tex = t;
        s.rect(0, w, 0, hh);
        s.uv(0, w, 0, hh);
    }

    fn tam(tex: &Paquete, t: i16) -> (i32, i32) {
        tex.entrada(t as usize).map(|e| (e.w, e.h)).unwrap_or((1, 1))
    }

    fn azar(&mut self) -> u32 {
        self.azar ^= self.azar << 13;
        self.azar ^= self.azar >> 17;
        self.azar ^= self.azar << 5;
        self.azar
    }

    /// HudCombo_SetText: el nombre de la entrada `n` de la lista de técnicas del lado.
    pub fn poner_texto(&mut self, lado: usize, n: u8) {
        (self.texto_estado[lado], self.texto[lado]) = (0, n);
    }

    /// HudCombo_UpdateText: aparece en 0.1 s, se queda 1.2 s y se va en 0.1 s. (La placa mide 0: no se desliza.)
    fn act_texto(&mut self, paso: bool) {
        let (e, r) = (&mut self.texto_estado[self.lado], &mut self.texto_ramp[self.lado]);
        let mut alfa = 1.0;
        if *e == 0 {
            r.empezar(0.1, 0.0, 1.0);
            *e = 1;
        }
        let fin = paso && *e < 4 && r.avanzar();
        match *e {
            1 if fin => {
                r.empezar(1.2, 0.0, 1.0);
                *e = 2;
            }
            2 if fin => {
                r.empezar(0.1, 1.0, 0.0);
                *e = 3;
            }
            3 if fin => (*e, alfa) = (4, 0.0),
            1 | 3 => alfa = r.valor,
            2 => {}
            _ => alfa = 0.0,
        }
        self.texto_alfa[self.lado] = alfa;
    }

    /// Lo que hay que escribir en un lado: la entrada, dónde (en la pantalla de 512 × 448; a la derecha, donde acaba) y
    /// su alfa.
    pub fn texto(&self, lado: usize) -> Option<(usize, i32, i32, f32)> {
        let x = if lado == 0 { 15 } else { 512 - 15 };
        (self.texto_alfa[lado] > 0.0).then_some((self.texto[lado] as usize, x, 85 + 4, self.texto_alfa[lado]))
    }

    /// HudCombo_SetMessage: empieza el mensaje `m` (0..4) en un lado.
    pub fn mensaje(&mut self, lado: usize, m: i32) {
        self.msg_estado[lado] = 0;
        self.msg[lado] = m;
    }

    /// HudCombo_SetDamage: el daño del combo del lado; negativo: el número sale. Cuenta desde donde va (desde 0 si
    /// `nuevo` y los golpes no subieron: un combo nuevo) hasta el valor en 0.6 s, o diferencia / 9500 s si pasa de
    /// 6000, como mucho 1.5 s.
    pub fn poner_dano(&mut self, lado: usize, dano: i32, nuevo: bool) {
        let dano = dano.min(DANO_MAX);
        if dano < 0 {
            if ((self.dano_estado[lado] - ST_SALIR) as u32) < 4 {
                return;
            }
            self.dano_estado[lado] = ST_SALIR;
            self.spr[S_DANO].oculto = false;
            return;
        }
        let c = self.cuenta_ramp[lado];
        if nuevo && self.golpes_dados[lado] <= self.golpes_antes[lado] {
            self.dano_desde[lado] = 0;
        } else if c.valor != c.meta {
            self.dano_desde[lado] += (c.valor * (self.dano[lado] - self.dano_desde[lado]) as f32) as i32;
        } else {
            self.dano_desde[lado] = self.dano[lado];
        }
        self.dano[lado] = dano;
        let mut seg = 0.6f32;
        if self.dano[lado] - self.dano_desde[lado] > 6000 {
            seg = (self.dano[lado] - self.dano_desde[lado]) as f32 / 9500.0;
        }
        if seg > 1.5 {
            seg = 1.5;
        }
        self.cuenta_ramp[lado].empezar(seg, 0.0, 1.0);
        self.dano_estado[lado] = if (self.dano_estado[lado] as u32) < 6 { ST_CAMBIO } else { ST_ENTRAR };
        self.spr[S_DANO].oculto = false; // HudSprite_Show de la etiqueta
    }

    /// HudCombo_SetHits: los golpes del lado. Por debajo de 2 el contador sale; menos de los que se ven lo hacen
    /// entrar de nuevo, más hacen saltar las cifras.
    pub fn poner_golpes(&mut self, lado: usize, golpes: u32) {
        self.golpes_dados[lado] = golpes;
        let golpes = golpes.min(GOLPES_MAX);
        if golpes < 2 {
            if ((self.golpes_estado[lado] - ST_SALIR) as u32) < 4 {
                return;
            }
            self.golpes_estado[lado] = ST_SALIR;
            self.spr[S_GOLPES].oculto = false;
            return;
        }
        self.golpes_estado[lado] = if golpes < self.golpes[lado] {
            ST_ENTRAR
        } else if (self.golpes_estado[lado] as u32) < 6 {
            ST_CAMBIO
        } else {
            ST_ENTRAR
        };
        self.golpes_antes[lado] = self.golpes[lado];
        self.golpes[lado] = golpes;
        self.spr[S_GOLPES].oculto = false; // HudSprite_Show de la etiqueta
    }

    /// Hud_PreUpdate para un lado (cada actualización del juego): los contadores de combo del rival de ese lado.
    pub fn alimentar(&mut self, lado: usize, c: &Combo) {
        if c.nuevo {
            self.poner_golpes(lado, c.golpes);
        }
        if c.cambiado {
            self.poner_dano(lado, c.dano, c.nuevo);
        }
        if c.temporizador <= 0 {
            self.poner_golpes(lado, 0);
            self.poner_dano(lado, -1, c.nuevo);
        }
    }

    /// HudCombo_UpdateRoot: la raíz (desplazamiento fuera de pantalla, HudCombo_SlideOut / SlideIn; el port no los
    /// pide, así que se queda en 0).
    fn act_raiz(&mut self, paso: bool) -> (i32, i32) {
        if paso && self.lado == 0 {
            self.ocultar.avanzar();
        }
        let v = self.ocultar.valor;
        ((if self.lado == 0 { v * -256.0 } else { v * 256.0 }) as i32, 0)
    }

    /// Posición del nodo con su desplazamiento (HudNode_SetOfs) según el lado.
    fn ofs(&self, x: f32, y: f32, borde: i32) -> (i32, i32) {
        if self.lado == 0 { (x as i32, y as i32) } else { (borde - x as i32, y as i32) }
    }

    /// HudCombo_UpdateMessage.
    fn act_mensaje(&mut self, tex: &Paquete, paso: bool) {
        let l = self.lado;
        let m = self.msg[l];
        if (0..5).contains(&m) {
            let t = 3 + m as i16;
            let (w, h) = Self::tam(tex, t);
            let s = &mut self.spr[S_MENSAJE];
            s.tex = t;
            s.rect(0, w, 0, h);
            s.uv(0, w, 0, h);
        }
        let ancho = -((self.spr[S_MENSAJE].u1 - self.spr[S_MENSAJE].u0) as f32);
        self.spr[S_MENSAJE].oculto = false;
        let mut pos = [0.0f32; 2];
        let r = &mut self.msg_ramp[l];
        match self.msg_estado[l] {
            0 | 1 => {
                if self.msg_estado[l] == 0 {
                    r.empezar(0.1, 1.0, 0.0);
                    self.msg_estado[l] = 1;
                }
                if paso && r.avanzar() {
                    r.empezar(1.2, 0.0, 1.0);
                    self.msg_estado[l] = 2;
                    pos[0] = 0.0;
                } else {
                    pos[0] = ancho * r.valor;
                }
            }
            2 => {
                if paso && r.avanzar() {
                    r.empezar(0.1, 0.0, 1.0);
                    self.msg_estado[l] = 3;
                }
            }
            3 => {
                if paso && r.avanzar() {
                    self.spr[S_MENSAJE].oculto = true;
                    self.msg_estado[l] = 4;
                } else {
                    pos[0] = ancho * r.valor;
                }
            }
            _ => {
                self.spr[S_MENSAJE].oculto = true;
                return;
            }
        }
        pos[0] += 5.0;
        if m == 4 {
            pos[1] += 310.0;
        }
        self.nodo_msg = self.ofs(pos[0], pos[1], 372);
    }

    /// HudCombo_SetHitDigits: tres cifras (sprites 9..11, las unidades primero, a 22 píxeles), sin ceros a la
    /// izquierda.
    fn cifras_golpes(&mut self, tex: &Paquete) {
        const UV: [[i32; 4]; 10] = [[0x01, 0x1F, 0x00, 0x20], [0x21, 0x3F, 0x00, 0x20], [0x41, 0x5F, 0x00, 0x20],
            [0x61, 0x7F, 0x00, 0x20], [0x01, 0x1F, 0x20, 0x40], [0x21, 0x3F, 0x20, 0x40], [0x41, 0x5F, 0x20, 0x40],
            [0x61, 0x7F, 0x20, 0x40], [0x01, 0x1F, 0x40, 0x60], [0x21, 0x3F, 0x40, 0x60]];
        let golpes = self.golpes[self.lado];
        for i in 0..3usize {
            self.ini_tex(tex, S_GOLPES + 1 + i, 0);
            let s = &mut self.spr[S_GOLPES + 1 + i];
            s.rect(1, 30, -32, 0);
            let cifra = (golpes % POT[i + 1] / POT[i]) as usize;
            s.oculto = false;
            s.mover(-22 * i as i32 + 36, 0);
            s.uv(UV[cifra][0], UV[cifra][1], UV[cifra][2], UV[cifra][3]);
        }
        for i in (1..3usize).rev() {
            let s = &mut self.spr[S_GOLPES + 1 + i];
            if s.u0 != UV[0][0] || s.v0 != UV[0][2] {
                break;
            }
            s.oculto = true;
        }
    }

    /// HudCombo_SetDamageDigits: cinco cifras (sprites 3..7, a 12 píxeles), sin ceros a la izquierda. El número va
    /// de `dano_desde` a `dano` con la rampa de la cuenta (como mucho 99999); mientras cuenta (entre 100 y 99998) la
    /// última cifra es al azar y distinta de la del cuadro anterior.
    fn cifras_dano(&mut self, tex: &Paquete, paso: bool) {
        const UV: [[i32; 4]; 10] = [[0x00, 0x20, 0x00, 0x20], [0x20, 0x40, 0x00, 0x20], [0x40, 0x60, 0x00, 0x20],
            [0x60, 0x80, 0x00, 0x20], [0x00, 0x20, 0x20, 0x40], [0x20, 0x40, 0x20, 0x40], [0x40, 0x60, 0x20, 0x40],
            [0x60, 0x80, 0x20, 0x40], [0x00, 0x20, 0x40, 0x60], [0x20, 0x40, 0x40, 0x60]];
        let l = self.lado;
        if paso {
            self.cuenta_ramp[l].avanzar();
        }
        let r = self.cuenta_ramp[l];
        let mut valor: u32 = if self.dano[l] < 2 {
            self.dano[l] as u32
        } else {
            (self.dano_desde[l] as u32 as f32 + (self.dano[l] - self.dano_desde[l]) as f32 * r.valor) as u32
        };
        if valor > 99999 {
            valor = 99999;
        }
        for i in 0..5usize {
            self.ini_tex(tex, 3 + i, 1);
            self.spr[3 + i].rect(1, 31, 1, 31);
            let mut cifra = valor % POT[i + 1] / POT[i];
            if paso && i == 0 && valor.wrapping_sub(100) <= 99898 && r.valor != r.meta {
                loop {
                    cifra = self.azar() % 10;
                    if cifra != self.ultima_cifra[l] {
                        break;
                    }
                }
                self.ultima_cifra[l] = cifra;
            }
            let s = &mut self.spr[3 + i];
            s.oculto = false;
            s.mover(-12 * i as i32 + 96, 0);
            let c = UV[cifra as usize];
            s.uv(c[0] + 1, c[1] - 1, c[2] + 1, c[3] - 1);
        }
        for i in (1..5usize).rev() {
            let s = &mut self.spr[3 + i];
            if s.u0 != 1 || s.v0 != 1 {
                break;
            }
            s.oculto = true;
        }
    }

    /// HudCombo_UpdateDamage.
    fn act_dano(&mut self, tex: &Paquete, paso: bool) {
        let l = self.lado;
        let ancho = -((self.spr[S_DANO].u1 - self.spr[S_DANO].u0) as f32);
        self.cifras_dano(tex, paso);
        self.dano_visible = true;
        let mut x = 0.0f32;
        let r = &mut self.dano_ramp[l];
        match self.dano_estado[l] {
            0 | 1 => {
                if self.dano_estado[l] == 0 {
                    r.empezar(0.1, 1.0, 0.0);
                    self.dano_estado[l] = 1;
                }
                if paso && r.avanzar() {
                    self.dano_estado[l] = ST_VISTO;
                    x = 0.0;
                } else {
                    x = ancho * r.valor;
                }
            }
            4 | 5 => {
                if self.dano_estado[l] == 4 {
                    r.empezar(0.1, 0.0, 1.0);
                    self.dano_estado[l] = 5;
                }
                if paso && r.avanzar() {
                    if r.valor == 1.0 {
                        r.empezar(0.1, 1.0, 0.0);
                    } else if r.valor == 0.0 {
                        self.dano_estado[l] = ST_VISTO;
                    }
                }
                x -= r.valor * 10.0;
            }
            7 | 8 => {
                if self.dano_estado[l] == 7 {
                    r.empezar(0.1, 0.0, 1.0);
                    self.dano_estado[l] = 8;
                }
                if paso && r.avanzar() {
                    self.dano_visible = false;
                    self.dano_estado[l] = ST_FUERA;
                } else {
                    x = ancho * r.valor;
                }
            }
            ST_FUERA => {
                self.dano_visible = false;
                self.dano_desde[l] = 0;
                self.dano[l] = 0;
                return;
            }
            _ => {} // 2, 3, 6, 9
        }
        x += 5.0;
        self.nodo_dano = self.ofs(x, 0.0, 372);
    }

    /// HudCombo_UpdateHits.
    fn act_golpes(&mut self, tex: &Paquete, paso: bool) {
        let l = self.lado;
        let ancho = -((self.spr[S_GOLPES].u1 - self.spr[S_GOLPES].u0) as f32);
        self.cifras_golpes(tex);
        self.golpes_visible = true;
        let mut x = 0.0f32;
        let mut escala = 1.0f32;
        let r = &mut self.golpes_ramp[l];
        match self.golpes_estado[l] {
            0 | 1 => {
                if self.golpes_estado[l] == 0 {
                    r.empezar(0.1, 1.0, 0.0);
                    self.golpes_estado[l] = 1;
                }
                if paso && r.avanzar() {
                    r.empezar(1.2, 0.0, 1.0);
                    self.golpes_estado[l] = ST_VISTO;
                    x = 0.0;
                } else {
                    x = ancho * r.valor;
                }
            }
            4 | 5 => {
                if self.golpes_estado[l] == 4 {
                    r.empezar(0.1, 0.0, 1.0);
                    self.golpes_estado[l] = 5;
                }
                if paso && r.avanzar() {
                    if r.valor == 1.0 {
                        r.empezar(0.1, 1.0, 0.0);
                    } else if r.valor == 0.0 {
                        self.golpes_estado[l] = ST_VISTO;
                    }
                }
                escala = r.valor * 0.5 + 1.0;
            }
            7 | 8 => {
                if self.golpes_estado[l] == 7 {
                    r.empezar(0.1, 0.0, 1.0);
                    self.golpes_estado[l] = 8;
                }
                if paso && r.avanzar() {
                    self.golpes_visible = false;
                    self.golpes_estado[l] = ST_FUERA;
                } else {
                    x = ancho * r.valor;
                }
            }
            ST_FUERA => {
                self.golpes_visible = false;
                return;
            }
            _ => {}
        }
        x += 5.0;
        self.nodo_golpes = self.ofs(x, 0.0, 372);
        for i in 0..3 {
            self.spr[S_GOLPES + 1 + i].escalar(1.0, escala);
        }
    }

    /// Coordenadas del juego -> pantalla del lado que se dibuja.
    fn pantalla(&self, x: f32, y: f32, dy: f32) -> (f32, f32) {
        (if self.lado == 0 { x * SX } else { ANCHO - (512.0 - x) * SX }, y * SY + dy)
    }

    unsafe fn sprite(&self, tex: &Paquete, i: usize, ox: i32, oy: i32, dy: f32, st: &mut Stats) {
        let s = &self.spr[i];
        if s.oculto || s.tex < 0 {
            return;
        }
        let (xa, ya) = self.pantalla((s.x0 + ox) as f32, (s.y0 + oy) as f32, dy);
        let (xb, yb) = self.pantalla((s.x1 + ox) as f32, (s.y1 + oy) as f32, dy);
        // color neutro 0x80 de la textura (x2 en la PSP), alfa 0x80 = opaco
        let color = 0xFFFF_FFFFu32;
        unsafe {
            if !tex.usar(s.tex as usize, s.tex as usize) {
                return;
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

    /// Hud_Draw de la parte de combo: por lado, HudCombo_SelectSide, actualizar el árbol (raíz, mensaje, daño, golpes)
    /// y dibujarlo. `paso`: este cuadro es una actualización del juego (30 por segundo). `dy`: como en `hud.rs`.
    pub unsafe fn dibujar(&mut self, tex: &Paquete, paso: bool, dy: f32, st: &mut Stats) {
        unsafe {
            sys::sceGuDisable(GuState::DepthTest);
            sys::sceGuDisable(GuState::Lighting);
            sys::sceGuDisable(GuState::StencilTest);
            sys::sceGuDisable(GuState::AlphaTest);
            sys::sceGuEnable(GuState::Blend);
            sys::sceGuEnable(GuState::Texture2D);
            sys::sceGuBlendFunc(BlendOp::Add, BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, 0, 0);
            sys::sceGuTexFunc(TextureEffect::Modulate, TextureColorComponent::Rgba);
            sys::sceGuTexFilter(TextureFilter::Linear, TextureFilter::Linear);
            sys::sceGuTexWrap(sys::GuTexWrapMode::Clamp, sys::GuTexWrapMode::Clamp);
            for lado in 0..2 {
                self.lado = lado;
                let (rx, ry) = self.act_raiz(paso);
                // nodo 1 (soporte) en (0, 85)
                let (bx, by) = (rx, ry + 85);
                self.act_mensaje(tex, paso);
                self.act_texto(paso);
                self.act_dano(tex, paso);
                self.act_golpes(tex, paso);
                // dibujo en el orden de los hijos: mensaje (0, 16), [texto], daño (0, 80), golpes (0, 80)
                let (mx, my) = self.nodo_msg;
                self.sprite(tex, S_MENSAJE, bx + mx, by + 16 + my, dy, st);
                if self.dano_visible {
                    let (x, y) = self.nodo_dano;
                    for i in S_DANO..S_DANO + 6 {
                        self.sprite(tex, i, bx + x, by + 80 + y, dy, st);
                    }
                }
                if self.golpes_visible {
                    let (x, y) = self.nodo_golpes;
                    for i in S_GOLPES..S_GOLPES + 4 {
                        self.sprite(tex, i, bx + x, by + 80 + y, dy, st);
                    }
                }
            }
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

/// Los contadores de combo del que recibe los golpes (BtlMemberCombo, fighter + 0xD40) como los deja
/// BtlMember_Damage y el principio de cuadro (btl_char_action.c), reproducidos desde lo que lleva el port: el
/// contador de golpes del rival (`rival::Rival::combo`, que sube con cada golpe que cuenta) y su vida.
#[derive(Clone, Copy, Default)]
pub struct Combo {
    /// Vida perdida en el combo (combo->damage).
    pub dano: i32,
    /// Golpes del combo (combo->hits).
    pub golpes: u32,
    /// Cuenta atrás: > 0 = el contador se ve (combo->timer).
    pub temporizador: i32,
    /// Un golpe que cuenta llegó en esta actualización (combo->newHit).
    pub nuevo: bool,
    /// El total cambió en esta actualización (combo->changed).
    pub cambiado: bool,
    salud_ant: i32,
}

impl Combo {
    pub fn nuevo(salud: i32) -> Combo {
        Combo { salud_ant: salud, ..Combo::default() }
    }

    /// Una actualización de un choque de dashes o de golpes (acciones 0xFA y 0xFC): Hud_PreUpdate enseña la cuenta de
    /// este lado (BtlCtrl_GetClashCount) cada vez que sube (BtlAct_CountAndMarkOpponent marca un golpe nuevo en el
    /// otro), sin daño, y el temporizador se queda en 30 mientras dura.
    pub fn choque(&mut self, cuenta: i32) {
        self.nuevo = cuenta > 0 && cuenta as u32 != self.golpes;
        self.cambiado = false;
        self.dano = 0;
        self.golpes = cuenta.max(0) as u32;
        self.temporizador = 30;
    }

    /// Una actualización del juego con los golpes del combo y la vida del rival:
    /// - principio de cuadro (btl_char_action.c): newHit y changed a 0; fuera de un combo (flag 0x95; en el port,
    ///   el contador de golpes del rival a 0) daño y golpes a 0 y el temporizador baja uno;
    /// - BtlMember_Damage: con un golpe que cuenta (el contador sube) golpes = el contador, daño = lo perdido si es el
    ///   primero y si no se suma, temporizador = 30 + daño × 30 × 0.0001 (como mucho 90), newHit y changed a 1.
    ///   Varios golpes en la misma actualización (los de una técnica) llegan como uno con su suma.
    pub fn paso(&mut self, golpes: u32, salud: i32) {
        self.nuevo = false;
        self.cambiado = false;
        let perdido = (self.salud_ant - salud).max(0);
        self.salud_ant = salud;
        if golpes > self.golpes {
            self.dano = if self.golpes == 0 { perdido } else { self.dano + perdido };
            self.golpes = golpes;
            self.temporizador = ((self.dano as f32 * 30.0 * 0.0001) as i32 + 30).min(90);
            self.nuevo = true;
            self.cambiado = true;
        } else if golpes == 0 {
            self.dano = 0;
            self.golpes = 0;
            if self.temporizador > 0 {
                self.temporizador -= 1;
            }
        } else {
            // golpes que bajan sin llegar a 0 (no pasa en el port): se toman tal cual
            self.golpes = golpes;
        }
    }
}
