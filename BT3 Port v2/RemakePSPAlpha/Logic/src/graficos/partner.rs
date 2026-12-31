//! El "partner" de las técnicas: el modelo que la secuencia de un rush trae consigo (el dragón de la Ultimate 0x2BC de
//! Goku SSJ3, los objetos y los personajes que entran en el ataque de unas 30 técnicas).
//!
//! En el juego (Source/repo): BtlCollThrow guarda al conectar el rush BtlSuper_GetThrowChara / GetThrowCostume
//! (btl_char_coll_b.c:165, btl_tech_b.c:1282); BtlAct_SuperRushSequenceHandler (btl_act_f.c:2173) pide al entrar el
//! objeto (BtlChange_RequestObject -> BtlLoad_StepObject, battle_load.c:360: id >= 0x100 el archivo 0xC1C + id, si no
//! el personaje 0x590 + id * 10 + traje), espera su carga en el paso thr.unk18 y desde el siguiente le hace reproducir
//! la animación 0x19D + paso − unk18 (BtlPartner_PlayAnim, btl_char_fx_c.c:738: animación del modelo anim − 0x19E,
//! BtlObjAnim_PlayModel; oculto si no existe o mide 0; partes 2 y 3 apagadas) y la avanza cada actualización
//! (BtlPartner_StepAnim: tope en el último fotograma). Lo coloca en la posición y el giro del objeto del luchador
//! (BtlPartner_Update) y sus eventos lo muestran / ocultan (0x4000000 / 0x2000000) y encienden partes
//! (BtlPartner_HandleEvents -> BtlFxObj_HandleFlagEvents). Lo suelta al salir de la secuencia (BtlPartner_Release).
//!
//! El port: los datos salen de Scripts/extraccion/export_psp_partner.py (o<id>.bin + o<id>_sombra.bin +
//! o<id>_anim.bin; c<id>_n<t>_pmov.bin para los personajes, con su c<id>_n<t>.bin del plantel). Una arena para los dos
//! luchadores (modelo.rs ARENA_PARTNER); la carga es síncrona al pedirlo (el juego espera igual a BtlChange). La batalla
//! (combate/batalla.rs) lleva la secuencia: qué animación y en qué fotograma.
//!
//! Su cara es la 2 de animacion/cara.rs (parpadeo, eventos 56..60 de BtlFxObj_HandleSubStateEvents, la boca fija que
//! suelta BtlPartner_PlayAnim y las frases de la técnica de BtlPartner_HandleEvents) y su sombra cel usa su propia luz
//! (modelo::LUZ_PARTNER).
//!
//! Diferencias: sin los golpes / sonidos / voces de sus
//! eventos (BtlPartner_HandleEvents; las frases solo mueven la boca, y las 0x5F..0x62 de los flags 0x130 / 0x131 no),
//! sin cadenas (pelo, BtlObj_UpdateChains) ni la sombra en el suelo. La fusión (btl_act_h_b.c, 0x1A2) también usa el
//! partner: no se porta.

use psp::sys::{ScePspFMatrix4, ScePspFVector3, ScePspFVector4};
use psp::Align16;

use crate::anim::MAX_NODOS;
use crate::batalla::Tec;
use crate::modelo::{self, Cargado};

/// Archivo de animaciones del partner (BT3P): el más grande del disco mide 61 392 B.
const ANIM_LARGO: usize = 64 * 1024;
static mut ANIMS: Align16<[u8; ANIM_LARGO]> = Align16([0; ANIM_LARGO]);
static mut HUESOS: Align16<[ScePspFMatrix4; MAX_NODOS]> = Align16([ScePspFMatrix4 {
    x: ScePspFVector4 { x: 1.0, y: 0.0, z: 0.0, w: 0.0 },
    y: ScePspFVector4 { x: 0.0, y: 1.0, z: 0.0, w: 0.0 },
    z: ScePspFVector4 { x: 0.0, y: 0.0, z: 1.0, w: 0.0 },
    w: ScePspFVector4 { x: 0.0, y: 0.0, z: 0.0, w: 1.0 },
}; MAX_NODOS]);

fn rd32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

/// BtlSuper_GetThrowChara + GetThrowCostume (btl_tech_b.c:1282 / 1301) de la técnica `t` del luchador `chara` con el
/// traje `traje` (0..3): (id del partner, traje del archivo). None si la técnica no trae partner. `rota`: el luchador lleva la ropa rota,
/// y su compañero también (BtlSuper_GetThrowGauge20).
pub fn resolver(t: &Tec, chara: u32, traje: u8, rota: bool) -> Option<(i32, u8)> {
    let (c, alt, _) = t.partner?;
    let (c, alt) = (c as i32, alt as i32);
    let flag = t.flags & 0x4000_0000 != 0;
    let id = if chara as i32 != c {
        if c >= 0x100 && flag && traje == 1 { alt } else { c }
    } else {
        alt
    };
    if id < 0 {
        return None;
    }
    let tr = if id < 0x100 && flag {
        traje % 4 + if rota { 4 } else { 0 }
    } else if id < 0x100 && t.id == 0x27F {
        1
    } else {
        0
    };
    Some((id, tr))
}

/// "assets/o<id><sufijo>" terminada en 0.
fn ruta_obj(id: i32, sufijo: &[u8]) -> [u8; 32] {
    let mut r = [0u8; 32];
    modelo::ruta_txt(&mut r, id as u32, sufijo);
    r[7] = b'o'; // "assets/c" -> "assets/o"
    r
}

/// El partner cargado y su estado de dibujo.
pub struct Partner {
    cargado: Option<Cargado>,
    clave: Option<(i32, u8)>,
    /// `modelo::uso_partner` al cargarlo: si ha cambiado, en su arena se ha cargado un luchador y ya no está.
    uso: u32,
    anims_n: usize,
    anim: Option<usize>,
    f: f32,
    f_ant: f32,
    visible: bool,
    partes: u32,
    /// Para la cara (main.rs, paso de 30 Hz): animación nueva (BtlPartner_PlayAnim) y atributos (bajo, alto) desde la
    /// última vez que se tomaron.
    ev_nueva: bool,
    ev: (u32, u32),
    /// Los atributos bajos para el efecto de la fusión (efectos/transformacion.rs).
    ev_efecto: u32,
}

impl Partner {
    pub const fn nuevo() -> Partner {
        Partner { cargado: None, clave: None, uso: 0, anims_n: 0, anim: None, f: 0.0, f_ant: 0.0, visible: false,
            partes: crate::partes::INICIAL, ev_nueva: false, ev: (0, 0), ev_efecto: 0 }
    }

    /// El modelo, si sigue en su arena (cargar un luchador la usa de zona de trabajo: modelo.rs `cargar_en`).
    fn modelo(&self) -> Option<&Cargado> {
        self.cargado.as_ref().filter(|_| self.uso == modelo::uso_partner())
    }

    /// Lee el partner `id` con el traje `traje` (si no es el ya cargado). Quien llama espera antes al GE (la arena puede
    /// estar en la lista anterior). Devuelve si hay modelo.
    pub unsafe fn cargar(&mut self, id: i32, traje: u8) -> bool {
        unsafe {
            if self.clave == Some((id, traje)) && self.modelo().is_some() {
                crate::cara::cara(2).vaciar(); // en el juego el objeto es nuevo cada vez (BtlPartner_Attach)
                return true;
            }
            self.soltar();
            let (rm, ra) = if id >= 0x100 {
                (ruta_obj(id, b".bin"), ruta_obj(id, b"_anim.bin"))
            } else {
                let r = modelo::ruta(id as u32, traje as u32);
                (r, modelo::con_sufijo(&r, b"_pmov.bin"))
            };
            self.cargado = modelo::cargar_partner(&rm);
            self.uso = modelo::uso_partner();
            // su cara (la 2): parpadeo, bocas y mandíbula como un luchador (BtlObj_UpdateFace)
            match self.cargado.as_ref() {
                Some(c) => c.poner_cara(2),
                None => crate::cara::cara(2).vaciar(),
            }
            let a = &mut (*(&raw mut ANIMS)).0;
            let fd = crate::lector::abrir(ra.as_ptr(), psp::sys::IoOpenFlags::RD_ONLY, 0);
            self.anims_n = 0;
            if fd.0 >= 0 {
                let n = crate::lector::leer(fd, a.as_mut_ptr() as *mut core::ffi::c_void, ANIM_LARGO as u32);
                crate::lector::cerrar(fd);
                if n >= 16 + 64 && &a[0..4] == b"BT3P" && rd32(a, 4) == 1 {
                    self.anims_n = n as usize;
                }
            }
            let mut b = [0u8; 24];
            crate::registro::linea(&[b"partner ", crate::registro::num(id as i64, &mut b),
                if self.cargado.is_some() { &b": modelo ok"[..] } else { &b": sin modelo"[..] },
                if self.anims_n > 0 { &b", animaciones ok"[..] } else { &b", sin animaciones"[..] },
                match self.cargado.as_ref().map(|c| c.tiene_sombra_boca()) {
                    Some((true, true)) => &b", sombra y boca"[..],
                    Some((true, false)) => &b", sombra sin boca"[..],
                    Some((false, true)) => &b", boca sin sombra"[..],
                    _ => &b", sin sombra ni boca"[..],
                }]);
            self.clave = Some((id, traje));
            self.cargado.is_some()
        }
    }

    /// El que está cargado: un personaje (menos de 0x100) o un objeto.
    pub fn quien(&self) -> Option<i32> {
        self.clave.map(|c| c.0)
    }

    /// BtlPartner_SetFlag80.
    pub fn aureola(&mut self, si: bool) {
        self.partes = crate::partes::aureola(self.partes, si);
    }

    /// It's being drawn, or was loaded to be: its arena can't be used for anything else.
    pub fn a_la_vista(&self) -> bool {
        (self.visible || self.anim.is_some()) && self.modelo().is_some()
    }

    /// BtlPartner_Release: ya no se dibuja (el modelo queda en la arena por si vuelve a hacer falta,
    /// hasta que se cargue un luchador).
    pub fn soltar(&mut self) {
        self.anim = None;
        self.visible = false;
    }

    /// Animación del modelo `i` (0..7) del BT3P cargado; vacía si no hay.
    fn mov(&self, i: usize) -> &'static [u8] {
        let a = unsafe { &(*(&raw const ANIMS)).0 };
        if i >= 8 || self.anims_n == 0 {
            return &[];
        }
        let (o, l) = (rd32(a, 16 + i * 8) as usize, rd32(a, 20 + i * 8) as usize);
        if l == 0 || o + l > self.anims_n {
            return &[];
        }
        &a[o..o + l]
    }

    fn largo(m: &[u8]) -> f32 {
        if m.len() >= 4 { u16::from_le_bytes([m[2], m[3]]) as f32 } else { 0.0 }
    }

    /// Un paso de la batalla con la animación (`anim`, 0..7) y el fotograma que pide la secuencia (None = no se
    /// dibuja): BtlPartner_PlayAnim al cambiar de animación y los eventos entre el fotograma anterior y este.
    pub fn paso(&mut self, anim: Option<usize>, f: f32) {
        let Some(i) = anim else {
            self.soltar();
            return;
        };
        let m = self.mov(i);
        let largo = Self::largo(m);
        let f = f.min(largo).max(0.0);
        if self.anim != Some(i) {
            self.anim = Some(i);
            self.visible = largo > 0.0; // FxAnimHead.unk2 == 0 (o sin animación): oculto
            self.partes &= !(crate::partes::PARTE2 | crate::partes::PARTE3);
            self.f_ant = -2.0;
            self.ev_nueva = true;
        }
        if f != self.f_ant {
            let (bajo, alto) = crate::anim::atributos_bytes(m, self.f_ant, f);
            if bajo & 0x0200_0000 != 0 {
                self.visible = false;
            }
            if bajo & 0x0400_0000 != 0 {
                self.visible = true;
            }
            self.partes = crate::partes::eventos(self.partes, bajo, alto);
            self.ev = (self.ev.0 | bajo, self.ev.1 | alto);
            self.ev_efecto |= bajo;
        }
        self.f_ant = f;
        self.f = f;
    }

    /// Tiene una animación puesta: en el juego el objeto no existe hasta que se carga y empieza la primera.
    pub fn activo(&self) -> bool {
        self.anim.is_some()
    }

    /// Lo que la cara necesita desde la última llamada: (animación nueva, atributos bajos, altos).
    pub fn tomar_eventos(&mut self) -> (bool, u32, u32) {
        let r = (self.ev_nueva, self.ev.0, self.ev.1);
        (self.ev_nueva, self.ev) = (false, (0, 0));
        r
    }

    /// Los atributos bajos desde la última vez, para el efecto de la fusión.
    pub fn tomar_atributos(&mut self) -> u32 {
        core::mem::take(&mut self.ev_efecto)
    }

    /// Un nodo suyo en el mundo del port, con él en `pos` y girado `yaw`: el de la última vez que se dibujó.
    pub fn nodo(&self, id: u32, pos: [f32; 3], yaw: f32) -> Option<[f32; 3]> {
        let c = self.modelo().filter(|_| self.anim.is_some())?;
        let i = c.nodos[..c.nnodos].iter().position(|n| n.id == id)?;
        let p = unsafe { (*(&raw const HUESOS)).0[i].w };
        let (s, k) = unsafe { (psp::math::sinf(yaw), psp::math::cosf(yaw)) };
        Some([pos[0] + p.x * k + p.z * s, pos[1] + p.y, pos[2] - p.x * s + p.z * k])
    }

    /// Su sombra pide la luz de la cámara (flag 0x1000000, los SSJ: modelo::LUZ_PARTNER).
    pub fn luz_camara(&self) -> bool {
        self.modelo().is_some_and(|c| c.luz_camara())
    }

    /// Clave `i` de la pista de labios de la frase `n` de su propio modelo.
    pub fn labio(&self, n: usize, i: usize) -> Option<(f32, bool)> {
        self.modelo().and_then(|c| c.labio(n, i))
    }

    /// Dibuja el partner en la posición `pos` y el giro `yaw` del objeto del luchador `lado` (mundo del port).
    pub unsafe fn dibujar(&self, pos: [f32; 3], yaw: f32, lado: usize, st: &mut crate::Stats) {
        unsafe {
            let (Some(c), Some(i)) = (self.modelo(), self.anim) else { return };
            if !self.visible {
                return;
            }
            let t0 = psp::sys::sceKernelGetSystemTimeWide();
            let h = &mut (*(&raw mut HUESOS)).0;
            let jaw = crate::cara::cara(2).mandibula();
            crate::anim::huesos_modelo(&c.nodos[..c.nnodos], self.mov(i), self.f, c.escala(), jaw, h);
            st.pose_us += (psp::sys::sceKernelGetSystemTimeWide() - t0) as u32;
            psp::sys::sceGumMatrixMode(psp::sys::MatrixMode::Model);
            psp::sys::sceGumPushMatrix();
            psp::sys::sceGumTranslate(&ScePspFVector3 { x: pos[0], y: pos[1], z: pos[2] });
            psp::sys::sceGumRotateY(yaw);
            c.dibujar_partner(h, lado, self.partes, st);
            psp::sys::sceGumPopMatrix();
        }
    }
}
