//! Efecto de la transformación (EftTransform, battle/eft_ab_b.c): las partículas del "antes" y del "después", el
//! destello (tinte 1 del escenario en blanco y el luchador negro diez actualizaciones) y el final. Solo dibujo, con
//! una escritura fuera de sus datos: dibujar el modelo negro o normal (BtlCharApi_ObjSetMaskBit3), que aquí es `negro()`
//! y lo aplica el bucle principal.
//!
//! El paquete es `tr_eft.bin` (el archivo común 3 con su numeración, export_psp_efectos.py --transformacion):
//! EftTransformMgr_Init lee 8 conjuntos (cabeceras 0x192, 0x1AA, 0x1C0, 0x1C1, 0x1CB, 0x1E6, 0x1FC, 0x217) con
//! EftEmit_LoadSet(common = 1). Comparten el archivo y el identificador de dibujo.
//!
//! Peticiones (BtlChar_SpawnFxBits0, btl_char_fx.c, por los bits 0..2 que pide BtlAct_TransformA): `iniciar` (0),
//! `destello` (1), `terminar` (2). Una sola a la vez (EftTransformMgr.busy); la lista tiene 2 tareas porque la que
//! terminó sigue con sus cuadros finales mientras puede empezar otra.
//!
//! Orden de un paso: Update y luego PostUpdate (que olvida los grupos pedidos). Se supone, como en los impactos, que
//! el primer paso de la tarea es su Update con los grupos que puso Init.
//!
//! Los tipos 2 / 3 (las fusiones y Cell) y 6 (el mono gigante de Vegeta) ligan sus huecos con los atributos de la animación
//! (0x200, 0x400, 0x1000 y 0x2000), del luchador o de su compañero: `Atributos`.
//!
//! El tipo 5 (los monos gigantes que miran la luna, un conjunto vacío) dibuja la del escenario mientras la enciende el atributo
//! 0x4000: `luna` (graficos/luna.rs).
//!
//! Diferencias: las dos ondas de pantalla (ScrWarp_Spawn) se piden en `ondas` y las lanza el
//! bucle principal (efectos/onda_pantalla.rs); EftStage_SetDrawOn (efectos del escenario) no tiene equivalente. Las partes de tipo 9 (EftQuad, los
//! halos circulares) las crea el emisor (efectos/partes/quads.rs). EftEmit_KillAll del tipo 6 es la petición de matar de `crear_partes`.

use crate::emisor::{Archivo, Conjunto, Ctx, Instancia, Partes};
use crate::ptcl::V3;

/// Cabeceras de los 8 conjuntos (EftTransformMgr_Init).
pub const CONJUNTOS: [usize; 8] = [0x192, 0x1AA, 0x1C0, 0x1C1, 0x1CB, 0x1E6, 0x1FC, 0x217];
const TAREAS: usize = 2;
/// w->delay: actualizaciones entre el destello y la vuelta del luchador.
const RETRASO: f32 = 10.0;

// flags de la tarea (EFT_TF_*)
const FLASH: u32 = 0x01;
const TINT: u32 = 0x02;
const AFTER: u32 = 0x04;
const AFTER_ON: u32 = 0x08;
const END: u32 = 0x10;
const DEAD: u32 = 0x20;
const DETACHED: u32 = 0x40;
const JOINED: u32 = 0x100;
const ATTACHED: u32 = 0x200;
const SPRITE: u32 = 0x400;
const KILL: u32 = 0x80;

/// Lo que dice la animación en esta actualización (BtlCharApi_ObjTestAttr y ObjGetAttrKind).
#[derive(Clone, Copy, Default)]
pub struct Atributos {
    /// La palabra baja de los atributos.
    pub bajo: u32,
    /// Los nodos de los argumentos de 0x200, 0x400 y 0x2000.
    pub nodos: [i32; 3],
    /// El nodo 0x36 del compañero, si es su animación la que lleva el 0x1000.
    pub socio: Option<V3>,
}

/// BtlChar_SpawnFxBits0: el tipo de efecto (EftTransformArg.kind) del tipo de cambio del luchador (+0x12DC, el byte
/// +0xA4 del parámetro de la ranura). None: sin efecto (0 y valores fuera de la tabla).
pub fn tipo_efecto(cambio: u8) -> Option<i32> {
    Some(match cambio {
        1 => 1,
        2 => 0,
        3 => 5,
        4 => 6,
        5 => 2,
        6 => 3,
        7 => 4,
        8 => 7,
        9 => 8,
        10 => 9,
        11 => 10,
        _ => return None,
    })
}

/// El tipo de efecto de la transformación a `chara` con los parámetros +0x98 (destinos) y +0xA4 (tipos) del
/// personaje actual (BtlAct_QueueTransform: chr->form.kind de la ranura cuyo destino es `chara`).
pub fn tipo_de_destino(destinos: &[u8; 4], tipos: &[u8; 4], chara: u32) -> Option<i32> {
    let i = destinos.iter().position(|&d| d != 0xFF && d as u32 == chara)?;
    tipo_efecto(tipos[i])
}

/// EftTransform_GetSet: índice del conjunto (los tipos 1..4 comparten el 1).
fn conjunto_de(tipo: i32) -> Option<usize> {
    Some(match tipo {
        0 => 0,
        1..=4 => 1,
        5 => 2,
        6 => 3,
        7 => 4,
        8 => 5,
        9 => 6,
        10 => 7,
        _ => return None,
    })
}

/// EftTransform_HasStartGroup: los tipos cuyo primer grupo empieza al instante en el nodo 3 (0, 1 y 7..10).
fn tiene_inicio(tipo: i32) -> bool {
    if tipo < 7 { tipo < 2 } else { true }
}

#[derive(Clone, Copy)]
struct Tarea {
    vivo: bool,
    tipo: i32,
    conj: usize,
    flags: u32,
    /// task->step: 0 inicio, 1 espera del destello, 2 espera de la vuelta, 3 después.
    paso: u8,
    timer: f32,
    end_timer: f32,
    end_frames: f32,
    /// Grupos pedidos en este paso (w->groups; bit n = hueco n).
    grupos: u32,
    pos: V3,
    escala: f32,
    emit: Instancia,
}

const T0: Tarea = Tarea { vivo: false, tipo: 0, conj: 0, flags: 0, paso: 0, timer: 0.0, end_timer: 0.0,
    end_frames: 0.0, grupos: 0, pos: [0.0; 3], escala: 1.0, emit: Instancia::nuevo() };

/// EftTransformMgr y su lista de 2 tareas.
pub struct Transformacion {
    conj: [Option<Conjunto>; 8],
    t: [Tarea; TAREAS],
    /// gEftTransform->task / busy.
    actual: Option<usize>,
    /// Ondas de pantalla pedidas (ScrWarp_Spawn); las lanza el bucle principal.
    pub ondas: u32,
}

impl Transformacion {
    pub const fn nuevo() -> Transformacion {
        Transformacion { conj: [None; 8], t: [T0; TAREAS], actual: None, ondas: 0 }
    }

    /// EftTransformMgr_Init con `tr_eft.bin` (None: sin partículas; el destello funciona igual). Devuelve cuántos
    /// conjuntos se leyeron (el 0x1C0 no tiene grupos).
    pub fn cargar(&mut self, arch: Option<Archivo>, id: u8) -> usize {
        self.vaciar();
        let mut n = 0;
        for (k, &cab) in CONJUNTOS.iter().enumerate() {
            self.conj[k] = arch.and_then(|a| Conjunto::leer(a, cab, id));
            n += self.conj[k].is_some() as usize;
        }
        n
    }

    /// EftTransform_Reset de todas las tareas (BtlScene_Reset): sin tareas, el luchador visible; las partes las vacía
    /// quien llama.
    pub fn vaciar(&mut self) {
        self.t = [T0; TAREAS];
        self.actual = None;
    }

    /// Petición 0 (EftTransform_Start + EftTransform_Init). `altura`: BtlCharApi_GetHeight (unidades del juego);
    /// `nodo3`: posición del nodo 3. false si hay un efecto en curso o la lista está llena.
    pub fn iniciar(&mut self, tipo: i32, altura: f32, nodo3: V3) -> bool {
        if self.actual.is_some() {
            return false;
        }
        let Some(k) = conjunto_de(tipo) else { return false };
        let Some(i) = self.t.iter().position(|w| !w.vivo) else { return false };
        let w = &mut self.t[i];
        *w = T0;
        w.vivo = true;
        w.tipo = tipo;
        w.conj = k;
        w.escala = (altura / 19.35).max(0.5);
        w.pos = nodo3;
        if let Some(c) = self.conj[k] {
            w.emit.iniciar(&c);
            w.end_frames = c.end_frames();
        }
        if tiene_inicio(tipo) {
            w.grupos |= 1;
            w.emit.fijar_nodo(0, 3);
        }
        self.actual = Some(i);
        true
    }

    /// Petición 1 (EftTransform_Flash): el modelo cambia ahora.
    pub fn destello(&mut self) -> bool {
        match self.actual {
            Some(i) => {
                self.t[i].flags |= FLASH;
                true
            }
            None => false,
        }
    }

    /// Petición 2 (EftTransform_End): la tarea corre sus cuadros finales y muere; puede empezar otra.
    pub fn terminar(&mut self) -> bool {
        match self.actual.take() {
            Some(i) => {
                self.t[i].flags |= END | DETACHED;
                true
            }
            None => false,
        }
    }

    /// Un paso de 30 Hz (Update y PostUpdate de cada tarea). `parado`: BtlScene_IsEffectStopped. `ctx.nodo`: nodos
    /// del luchador (coordenadas del juego). Las partes las avanza quien llama.
    pub fn paso(&mut self, parado: bool, ctx: &Ctx, at: &Atributos, p: &mut Partes) {
        for i in 0..TAREAS {
            if !self.t[i].vivo {
                continue;
            }
            let c = self.conj[self.t[i].conj];
            let w = &mut self.t[i];
            if !parado {
                // EftTransform_UpdateNodes: por defecto el nodo 3; el tipo 5, el 0x36; los tipos 2 / 3 / 6, con los atributos
                let cabeza = (ctx.nodo)(0x36);
                match w.tipo {
                    5 => {
                        if at.bajo & 0x4000 != 0 {
                            w.flags ^= SPRITE;
                        }
                        if let Some(q) = (ctx.nodo)(0x36) {
                            w.pos = q;
                        }
                    }
                    // el punto donde se juntan (o donde Cell se lo traga): la primera vez
                    2 | 3 if w.flags & JOINED == 0 => {
                        let q = if at.bajo & 0x1000 != 0 { cabeza } else { at.socio };
                        if let Some(q) = q {
                            let hueco = w.tipo as usize + 1;
                            w.flags |= JOINED;
                            w.pos = q;
                            w.emit.poner_hueco(hueco, q);
                            w.grupos |= 1 << hueco;
                        }
                    }
                    2 | 3 => {}
                    6 => {
                        for (bit, hueco, nodo) in [(0x200, 0, at.nodos[0]), (0x400, 1, at.nodos[1]), (0x1000, 3, 0x2E),
                            (0x2000, 4, at.nodos[2])] {
                            if at.bajo & bit != 0 {
                                w.emit.fijar_nodo(hueco, nodo);
                                w.grupos |= 1 << hueco;
                                w.flags |= if bit == 0x400 { ATTACHED } else { 0 };
                            }
                        }
                        if let Some(q) = cabeza.filter(|_| w.flags & ATTACHED != 0) {
                            w.pos = q;
                        }
                    }
                    _ => {
                        if let Some(q) = (ctx.nodo)(3) {
                            w.pos = q;
                        }
                    }
                }
                match w.paso {
                    0 => w.paso = 1,
                    1 => {
                        if w.flags & FLASH != 0 {
                            // EftTransform_OnFlash
                            match w.tipo {
                                6 => w.flags |= KILL,
                                4 => {
                                    w.emit.fijar_nodo(3, 3);
                                    w.grupos |= 8;
                                }
                                _ => {}
                            }
                            // EftStage_SetDrawOn(0); StgTint_Start(1, 0, 0); BtlCharApi_ObjSetMaskBit3
                            w.flags |= TINT;
                            w.paso = 2;
                        }
                    }
                    2 => {
                        w.timer += 1.0;
                        if RETRASO < w.timer {
                            if w.flags & TINT != 0 {
                                // StgTint_Start(1, 1, 0); ObjClearMaskBit3; 2 × ScrWarp_Spawn en el nodo 3
                                w.flags &= !TINT;
                                self.ondas += 2;
                            }
                            w.flags |= AFTER;
                            w.paso = 3;
                        }
                    }
                    _ => {}
                }
                if w.flags & AFTER != 0 && w.flags & AFTER_ON == 0 {
                    w.grupos |= 2;
                    w.emit.fijar_nodo(1, 3);
                    w.flags |= AFTER_ON;
                }
                // EftEmit_RefreshFixedNodes + EftTransform_SpawnParts (dir (0, -1, 0), escala de la altura)
                w.emit.refrescar_nodos(ctx);
                if let Some(c) = c {
                    let cx = Ctx { escala: w.escala, dir: [0.0, -1.0, 0.0],
                        pos: w.pos, ..*ctx };
                    w.emit.mask = w.grupos;
                    w.emit.crear_partes(&c, p, &cx, w.flags & END != 0, w.flags & KILL != 0, u32::MAX);
                }
                w.flags &= !KILL;
                if w.flags & END != 0 {
                    w.end_timer += 1.0;
                    if w.end_frames <= w.end_timer {
                        w.flags |= DEAD;
                    }
                }
            }
            if w.flags & DEAD != 0 {
                // EftTransform_Term: si muere entre el destello y la vuelta, deshace el tinte y el ocultado
                if w.flags & TINT != 0 {
                    self.ondas += 2;
                }
                if w.flags & DETACHED == 0 {
                    self.actual = None;
                }
                *w = T0;
                continue;
            }
            // EftTransform_PostUpdate
            if let Some(c) = c {
                w.emit.vivas(&c, p);
            }
            w.grupos = 0;
        }
    }

    /// Tinte 1 encendido (el escenario en blanco, StgTint_DrawBack con alfa 128 = opaco).
    pub fn blanco(&self) -> bool {
        self.t.iter().any(|w| w.vivo && w.flags & TINT != 0)
    }

    /// El luchador se dibuja negro mientras dura el tinte: `BtlCharApi_ObjSetMaskBit3` (battle/btl_char_api.c:311) es
    /// `BtlObj_SetColorMode(obj, 3, 1)` = `BTL_OBJ_FLAG_COLOR_BLACK` (bobj_a.c:2512): color 0,0,0,128 y la fila de
    /// alfa a 0xFF (btl_obj.c:711 y 1000). No se oculta: la silueta negra, con el brillo aditivo de las partículas
    /// encima, es la figura que se ve sobre el blanco en la captura de PS2.
    pub fn negro(&self) -> bool {
        self.blanco()
    }

    /// EftTransform_Draw: dónde está la luna, si se ve (coordenadas del juego).
    pub fn luna(&self) -> Option<V3> {
        self.t.iter().find(|w| w.vivo && w.tipo == 5 && w.flags & SPRITE != 0).map(|w| w.pos)
    }

    /// Tareas vivas.
    pub fn vivas(&self) -> usize {
        self.t.iter().filter(|w| w.vivo).count()
    }

    /// Un conjunto leído (todos comparten el archivo: las hojas de texturas del dibujo).
    pub fn conjunto(&self) -> Option<&Conjunto> {
        self.conj.iter().flatten().next()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn ctx_de<'a>(n: &'a dyn Fn(i32) -> Option<V3>) -> Ctx<'a> {
        Ctx { nodo: n, nodo_rival: n, escala: 1.0, cuerpo: [1.0; 2], rival_sin_ki: false, dir: [0.0, 0.0, 1.0], pos: [0.0; 3] }
    }

    #[test]
    fn tabla_de_tipos_de_spawnfxbits0() {
        assert_eq!(tipo_efecto(0), None);
        assert_eq!(tipo_efecto(1), Some(1));
        assert_eq!(tipo_efecto(2), Some(0));
        assert_eq!(tipo_efecto(7), Some(4));
        assert_eq!(tipo_efecto(11), Some(10));
        assert_eq!(tipo_efecto(12), None);
        // c3 (+0x98 = 4 5 6 FF, +0xA4 = 2 B B 1): a 4 tipo 0, a 5 tipo 10, a 9 ninguno
        let (d, t) = ([4, 5, 6, 0xFF], [2, 11, 11, 1]);
        assert_eq!(tipo_de_destino(&d, &t, 4), Some(0));
        assert_eq!(tipo_de_destino(&d, &t, 5), Some(10));
        assert_eq!(tipo_de_destino(&d, &t, 9), None);
        assert_eq!(tipo_de_destino(&d, &t, 0xFF), None);
    }

    #[test]
    fn destello_blanco_diez_actualizaciones_y_dos_ondas() {
        let n = |_: i32| Some([1.0, 2.0, 3.0]);
        let ctx = ctx_de(&n);
        let mut p = Partes::nuevo();
        let mut t = Transformacion::nuevo();
        assert!(t.iniciar(0, 19.35, [0.0; 3]));
        // una sola a la vez
        assert!(!t.iniciar(0, 19.35, [0.0; 3]));
        t.paso(false, &ctx, &Atributos::default(), &mut p); // paso 0 -> 1
        t.paso(false, &ctx, &Atributos::default(), &mut p);
        assert!(!t.blanco());
        assert!(t.destello());
        t.paso(false, &ctx, &Atributos::default(), &mut p); // el destello: tinte y ocultado
        let mut n_blanco = 0;
        while t.blanco() {
            assert!(t.negro());
            n_blanco += 1;
            t.paso(false, &ctx, &Atributos::default(), &mut p);
            assert!(n_blanco < 50);
        }
        // timer > 10: once actualizaciones con el tinte (la del destello y diez más)
        assert_eq!(n_blanco, 11);
        assert_eq!(t.ondas, 2);
        assert!(!t.negro());
    }

    #[test]
    fn parado_no_avanza_el_destello() {
        let n = |_: i32| Some([0.0; 3]);
        let ctx = ctx_de(&n);
        let mut p = Partes::nuevo();
        let mut t = Transformacion::nuevo();
        t.iniciar(1, 10.0, [0.0; 3]);
        t.paso(false, &ctx, &Atributos::default(), &mut p);
        t.destello();
        t.paso(false, &ctx, &Atributos::default(), &mut p);
        for _ in 0..30 {
            t.paso(true, &ctx, &Atributos::default(), &mut p);
        }
        assert!(t.blanco());
    }

    #[test]
    fn terminar_suelta_la_peticion_y_la_tarea_muere_sin_conjunto() {
        let n = |_: i32| Some([0.0; 3]);
        let ctx = ctx_de(&n);
        let mut p = Partes::nuevo();
        let mut t = Transformacion::nuevo();
        assert!(!t.destello());
        assert!(!t.terminar());
        t.iniciar(10, 19.35, [0.0; 3]);
        t.paso(false, &ctx, &Atributos::default(), &mut p);
        assert!(t.terminar());
        // puede empezar otra mientras la primera acaba (end_frames 0 sin conjunto: muere en su paso)
        assert!(t.iniciar(10, 19.35, [0.0; 3]));
        assert_eq!(t.vivas(), 2);
        t.paso(false, &ctx, &Atributos::default(), &mut p);
        assert_eq!(t.vivas(), 1);
        // la viva sigue siendo la petición actual
        assert!(t.destello());
    }

    #[test]
    fn muerte_durante_el_tinte_deshace_el_ocultado() {
        let n = |_: i32| Some([0.0; 3]);
        let ctx = ctx_de(&n);
        let mut p = Partes::nuevo();
        let mut t = Transformacion::nuevo();
        t.iniciar(0, 19.35, [0.0; 3]);
        t.paso(false, &ctx, &Atributos::default(), &mut p);
        t.destello();
        t.paso(false, &ctx, &Atributos::default(), &mut p);
        assert!(t.negro());
        t.terminar();
        t.paso(false, &ctx, &Atributos::default(), &mut p);
        assert!(!t.negro());
        assert_eq!(t.ondas, 2);
        assert_eq!(t.vivas(), 0);
    }
}
