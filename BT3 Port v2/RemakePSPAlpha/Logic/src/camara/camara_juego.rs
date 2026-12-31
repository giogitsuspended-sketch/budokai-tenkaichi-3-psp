//! Cámara del luchador según el juego (src/battle/btl_char_cam.c, btl_char_cam_modes.c, btl_char_cam_cut.c;
//! investigación en RemakePSPAlpha/Docs/camara/COMPORTAMIENTO_CAMARA.md).
//!
//! Unidades: el mundo del port es el del juego × 0.1 con Y arriba (el juego usa -Y arriba). El juego actualiza a 30 Hz
//! y el port a 60: los pasos por actualización se reparten en dos cuadros (`por_cuadro`).
//!
//! Fiel al juego: presets de distancia (preset 0, el inicial), objetivo a 0.7 de la altura, giro del yaw hacia el
//! rival al 25 % por actualización, escala por la distancia al rival (0.8..1.0 entre 0 y 100), subida / acercamiento
//! según la altura relativa del rival, lado (side) arrastrado por el giro y limitado a 45°, suavizado
//! `0.2 + 0.2·dist/altura` con aproximación de 0.4/30, ritmos fijos por acción (dash 0.25), balanceo en vuelo
//! (sin(fase)·1.5, fase += pi/75), modo libre (el stick gira la cámara; en dash sigue el rumbo) y cortes de la tabla
//! propia del personaje (órbita de nodo, yaw relativo al rumbo, pitch, distancia en alturas, duración) con sus flags
//! (HOLD, SNAP / SNAP_RUN / SNAP_END, RATE / RATE_RUN / RATE_END, nodos *_TRACK) y el ritmo 1 con el reloj parado.
//! Lado (side) y giro lateral con las fórmulas de ChrCam_CalcLockOn (FOV de 512 px a 433 px, separación con el rival).
//! No incluido: colisión con el escenario, plano tras la cabeza, temblor, cortes que usan al rival (OPP / MID) y el
//! cambio de lado con el stick derecho (la PSP no tiene).

use crate::anim;

const ESCALA: f32 = 0.1;
const PI: f32 = core::f32::consts::PI;

fn sin(a: f32) -> f32 {
    unsafe { psp::math::sinf(a) }
}
fn cos(a: f32) -> f32 {
    unsafe { psp::math::cosf(a) }
}
fn abs(a: f32) -> f32 {
    if a < 0.0 { -a } else { a }
}
fn ang(mut a: f32) -> f32 {
    while a > PI {
        a -= 2.0 * PI;
    }
    while a < -PI {
        a += 2.0 * PI;
    }
    a
}
fn suave(x: f32) -> f32 {
    // la curva del juego: x en 0..1 -> 2x-1 -> -u|u| + 2u -> *0.5 + 0.5
    let u = x * 2.0 - 1.0;
    (-u * abs(u) + u * 2.0) * 0.5 + 0.5
}
fn asin(x: f32) -> f32 {
    let x = x.clamp(-1.0, 1.0);
    crate::batalla::atan2(x, crate::sqrt(1.0 - x * x))
}
/// Fracción del suavizado `f` de una actualización de 30 Hz que se enseña en su primer paso de 60 Hz: la que deja los dos pasos
/// iguales cuando lo que se sigue va a velocidad constante. Solo es para dibujar: la cuenta del juego la hace el segundo paso desde
/// donde acabó la actualización anterior. Con la raíz de antes (1 - sqrt(1 - f)) el primer paso avanzaba menos que el segundo
/// (89 % y 111 % con f = 0.46), y el luchador vibraba en la pantalla a 30 Hz en los dashes y al salir despedido.
fn por_cuadro(f: f32) -> f32 {
    f / (2.0 - f)
}

/// Un corte de la tabla del personaje (ChrCamCutDef, 0x24 bytes).
#[derive(Clone, Copy, Default)]
pub struct CorteDef {
    pub na: u8,
    pub na2: u8,
    pub nc: u8,
    pub nc2: u8,
    pub yaw: f32,
    pub dyaw: f32,
    pub pitch: f32,
    pub dpitch: f32,
    pub dist: f32,
    pub ddist: f32,
    pub segundos: f32,
    pub fcorte: u16,
    pub fdef: u16,
}

impl CorteDef {
    pub const VACIO: CorteDef = CorteDef {
        na: 0, na2: 0, nc: 0, nc2: 0, yaw: 0.0, dyaw: 0.0, pitch: 0.0, dpitch: 0.0, dist: 0.0, ddist: 0.0,
        segundos: 0.0, fcorte: 0, fdef: 0,
    };
}

pub fn leer_cortes(b: &[u8]) -> [CorteDef; 10] {
    core::array::from_fn(|i| {
        let o = i * 0x24;
        if o + 0x24 > b.len() {
            return CorteDef::default();
        }
        leer_corte(b, o)
    })
}

/// Un ChrCamCutDef de 0x24 bytes en `o`.
fn leer_corte(b: &[u8], o: usize) -> CorteDef {
    let f = |o: usize| f32::from_bits(u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]));
    {
        CorteDef {
            na: b[o],
            na2: b[o + 1],
            nc: b[o + 2],
            nc2: b[o + 3],
            yaw: f(o + 4),
            dyaw: f(o + 8),
            pitch: f(o + 12),
            dpitch: f(o + 16),
            dist: f(o + 20),
            ddist: f(o + 24),
            segundos: f(o + 28),
            fcorte: u16::from_le_bytes([b[o + 32], b[o + 33]]),
            fdef: u16::from_le_bytes([b[o + 34], b[o + 35]]),
        }
    }
}

// ChrCamCut.flags (CHRCUT_F_*, include/battle/btl_char_cam.h)
const CUT_SNAP: u16 = 0x1; // ChrCam_SetCut: flag 0xCD (sin suavizado ese cuadro)
const CUT_SNAP_RUN: u16 = 0x2; // ChrCam_CalcCut: flag 0xCD en cada cuadro del corte
const CUT_SNAP_END: u16 = 0x4; // al acabar: 0xCE (ChrCam_CalcCut) y 0xCD (ChrCam_EndCut)
const CUT_RATE: u16 = 0x8; // ChrCam_SetCut: flag 0xD1 (ritmo 0.2)
const CUT_RATE_RUN: u16 = 0x10; // ChrCam_CalcCut: flag 0xD1 en cada cuadro
const CUT_RATE_END: u16 = 0x20; // ChrCam_EndCut: flag 0xD1
const CUT_PRIORITY: u16 = 0x40; // ChrCam_CalcCut: flag 0xD3, esta cámara pide toda la pantalla
const CUT_SET_SIDE: u16 = 0x100; // ChrCam_CalcCut: cam->side sale de dónde está la cámara respecto al rumbo
const CUT_HOLD: u16 = 0x80; // el corte sigue activo al acabar su tiempo (lo termina ChrCam_EndCut)
// ChrCamCutDef.flags (CHRCUTDEF_*)
const DEF_A_TRACK: u16 = 0x1; // nodeA / nodeA2 se leen en cada cuadro; si no, una vez al empezar
const DEF_OPP: u16 = 0x2; // nodeA, el rumbo y la escala son los del rival
const DEF_C_TRACK: u16 = 0x4;
const DEF_C_OPP: u16 = 0x8;
const DEF_C2_TRACK: u16 = 0x10;
const DEF_C2_OPP: u16 = 0x20;
const DEF_BLEND: u16 = 0x40; // empieza en la cámara de ese momento (ChrCam_BlendToCut)
const DEF_MID: u16 = 0x80; // nodeA es el punto medio de los dos y la escala, la del mayor
const DEF_MIN_SCALE: u16 = 0x400;
const DEF_C_MID: u16 = 0x100;
const DEF_C2_MID: u16 = 0x200;

struct Corte {
    def: CorteDef,
    /// Cuadros de 60 Hz transcurridos y duración (segundos × 30 actualizaciones × 2, al menos 1 actualización).
    cuadros: f32,
    total: f32,
    /// Segundos extra que el port sostiene un corte cuya acción no lo termina explícitamente (Ultimate), además del
    /// HOLD del propio corte.
    extra: f32,
    /// ChrCam_StartCut toma al empezar el rumbo del luchador (valA = yaw + def.yaw) y, de los nodos que no siguen al
    /// modelo (sin *_TRACK), su posición en el mundo. Se rellena en el primer `actualizar` del corte.
    iniciado: bool,
    /// Nodos na, na2, nc, nc2 de la primera pose de la animación nueva (`dar_nodos`); None = los de la última pose.
    nodos: [Option<[f32; 3]>; 4],
    yaw0: f32,
    a0: [f32; 3],
    a2: [f32; 3],
    c0: [f32; 3],
    c2: [f32; 3],
    /// vecB de un corte con BLEND: el objetivo que tenía la cámara al empezar.
    objetivo: Option<[f32; 3]>,
}

const MODO_DIRECTO: &str = "corte directo";
/// La animación de cámara de una técnica (EftCam_IsActive).
pub const MODO_DEMO: &str = "tecnica (animacion de camara)";

/// Lo que la cámara necesita saber del luchador este cuadro.
pub struct Entorno {
    pub pos: [f32; 3],
    /// El del modelo (rot.y), para llevar sus nodos al mundo.
    pub rumbo: f32,
    /// El de desplazamiento (pose->yaw): el que usan los cortes, el dash libre y el lado.
    pub rumbo_mov: f32,
    pub rival: [f32; 3],
    /// Pelvis (nodo 3) del rival dibujado en el mundo: los cortes C_MID / C2_MID miran al punto medio de ese nodo en
    /// los dos luchadores (CHRCUTDEF_C_MID, CHRCUT_NODE_MID).
    pub rival_pelvis: Option<[f32; 3]>,
    /// Los pies, el rumbo y la altura (mundo) del rival: los cortes con CHRCUTDEF_OPP / MID toman sus nodos.
    pub rival_pies: [f32; 3],
    pub rival_rumbo: f32,
    pub rival_alto: f32,
    pub fijado: bool,
    pub altura: f32, // altura del modelo en el mundo
    pub vuelo: bool,
    /// 0xC9: el stick x gira la cámara (neutral, andar, carga, guardia, subir / bajar...)
    pub stick_gira: bool,
    pub stick_x: f32,
    /// 0xCA: la cámara sigue el rumbo (dash)
    pub sigue_rumbo: bool,
    /// ritmo fijo de la acción (0xCF / 0xD0 / 0xD1), 0 = el calculado
    pub ritmo_fijo: f32,
    /// BtlChars_IsTimeStopped: con el reloj de la batalla parado (carga del modelo de una transformación) el ritmo es
    /// 1 (ChrCam_GetRate: la cámara va a la pose pedida sin interpolar) y no hay balanceo (ChrCam_GetBob).
    pub reloj_parado: bool,
    /// Flag 0xD5 (golpes, guardia, ki blasts, técnicas...): ChrCam_UpdateLockOnYaw deja el lado en su límite (con su
    /// signo) en vez de arrastrarlo con el giro.
    pub lado_fijo: bool,
    /// Flag 0xD2 (los choques): el lado no cambia aunque el yaw gire.
    pub lado_quieto: bool,
    /// Flag 0xDC (remate 0x66 de cerca, BtlAct_RushFinishHandler) u 0xB8 (el rival lo tiene): ChrCam_CalcFixed en vez
    /// de ChrCam_CalcLockOn.
    pub fija: bool,
    /// Flag 0xCC (los teletransportes: BtlAct_SkillTeleport, BtlAct_SmashVanishHandler...): ChrCam_Update se queda con
    /// el ojo y el punto seguido del cuadro anterior (antes que los cortes), y sigue con el temblor y el suavizado.
    pub sostener: bool,
    /// Segundo paso de la actualización: el que acaba donde la del juego.
    pub fin: bool,
}

/// Una sacudida de las cámaras cercanas (BtlCharApi_ShakeCamsNear): el sitio en el mundo y, en unidades del juego, hasta
/// dónde va entera y desde dónde ya no se nota.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cerca {
    pub pos: [f32; 3],
    pub cerca: f32,
    pub lejos: f32,
    pub fuerza: f32,
    pub segundos: f32,
}

pub struct CamaraJuego {
    pub ojo: [f32; 3],
    pub mira: [f32; 3],
    /// Vector arriba de la vista: (0, 1, 0) salvo la cámara de demostración, que tiene giro (rot.z).
    pub arriba: [f32; 3],
    /// cam->hit de ChrCam_Update (btl_char_cam_modes.c:532): la esfera de BtlCam_TraceStage tocó el escenario en
    /// este cuadro. Lo lee la silueta del peleador (celshading::silueta, BtlFx_UpdateOccludedFlag).
    pub choque: bool,
    yaw: f32,
    /// cam->yaw del juego al acabar la última actualización: la referencia del stick. `yaw` es el que se dibuja (`control_yaw`).
    yaw_juego: f32,
    lado: f32,
    /// cam->yaw y cam->side al acabar la actualización anterior.
    yaw_base: f32,
    lado_base: f32,
    /// Flag 0xCD para el yaw: dura hasta la siguiente cuenta (BtlChar_PromoteFlags: cada flag vive hasta que vuelve su fase).
    cd: bool,
    /// El primer paso de esta actualización no suavizó: el segundo tampoco.
    salto_a: bool,
    /// ChrCam_GetSideLimit: max(pi/4, atan(obj + 0x1000)), el valor de la cabecera +0x24 del modelo (`fijar_cuerpo`).
    limite_lado: f32,
    ritmo: f32,
    bob: f32,
    /// ChrCam.distMode: 0..2 (BattleSide_GetOptionA).
    pub distancia: u8,
    /// ChrCam.unk98 == 0 (BattleSide_GetOptionB): ni temblor ni balanceo.
    pub quieta: bool,
    corte: Option<Corte>,
    cola: Option<(CorteDef, f32)>,
    /// Corte de un paso con la pose ya calculada (`corte_directo`): ojo, punto mirado y punto seguido.
    directo: Option<[[f32; 3]; 3]>,
    /// La vista propia (ojo, punto mirado y arriba) mientras se enseña la del otro luchador (`prestar`).
    propia: Option<[[f32; 3]; 3]>,
    /// Cámara del oponente: sus nodos son los del modelo secundario (`anim::nodo_pos_rival`).
    pub del_rival: bool,
    /// cam->target: el punto seguido del último cuadro.
    ult_objetivo: [f32; 3],
    /// La cámara del oponente se calculó en el paso anterior (`actualizar_corte`).
    viva: bool,
    /// Flag 0xCD: sin suavizado en este cuadro.
    saltar: bool,
    /// Flag 0xCE del cuadro anterior (ChrCam_Update: TestPrevFlag(0xCE)): sin suavizado en el siguiente.
    saltar_siguiente: bool,
    /// Flag 0xD1 en este cuadro: ritmo 0.2.
    ritmo_02: bool,
    pub modo: &'static str,
    iniciada: bool,
    fijado_antes: bool,
    /// Pose suavizada sin el giro del temblor (ChrCam_Update suma shakeRot a cam->rot después de suavizar; `ojo` /
    /// `mira` son lo que se dibuja).
    liso_ojo: [f32; 3],
    liso_mira: [f32; 3],
    /// Rotación suavizada (cam->rot: rumbo y cabeceo de la mirada); `liso_mira` = `liso_ojo` + su dirección × 10.
    liso_yaw: f32,
    liso_pitch: f32,
    /// Ojo, rumbo y cabeceo suavizados al acabar la actualización anterior (cam->eye y cam->rot).
    liso_base: ([f32; 3], f32, f32),
    /// CamShake (btl_cam.c): cuatro peticiones {tiempo, fuerza}; manda la más fuerte.
    temblor_t: [f32; 4],
    temblor_f: [f32; 4],
    temblor_pos: [f32; 3],
    temblor_rot: [f32; 2],
    /// The fixed camera's own shake (DemoCam.shake): seconds left, position and turn of this update, and which half of it this is.
    demo_t: f32,
    demo_mueve: [f32; 5],
    demo_par: bool,
    /// Cuadro de 60 Hz par / impar: CamShake_Calc y CamShake_Tick corren una vez por actualización de 30 Hz.
    medio: bool,
    azar: u32,
}

/// La cámara del rival cuando se mira una repetición desde su lado (BtlReplay_GetViewSide). Va aparte de la suya (`Batalla::cam`), que
/// en una pelea contra la consola solo lleva el yaw y de la que depende la pelea.
static mut VISTA: Option<CamaraJuego> = None;

pub fn vista() -> Option<&'static mut CamaraJuego> {
    unsafe { (*(&raw mut VISTA)).as_mut() }
}

/// Se mira, o se deja de mirar, desde el rival. `de`: su cámara, de donde sale.
pub fn mirar_del_rival(si: bool, de: &CamaraJuego) {
    unsafe {
        let v = &mut *(&raw mut VISTA);
        if si && v.is_none() {
            *v = Some(CamaraJuego { del_rival: true, corte: None, cola: None, directo: None, propia: None, iniciada: false, ..*de });
        } else if !si {
            *v = None;
        }
    }
}

/// Tabla común de cortes de cámara (gBtlChars->cutDefs: común 2, palabra 5 de la cabecera; ChrCam_RequestCut(chr, 1, n)).
/// Se lee una vez de `assets/comun_cortes.bin` (export_psp_comun.py / BT3Extractor); sin el archivo queda vacía.
pub const CORTES_COMUNES: usize = 40;
static mut COMUNES: [CorteDef; CORTES_COMUNES] = [CorteDef::VACIO; CORTES_COMUNES];
static mut COMUNES_N: usize = 0;

/// Lee `assets/comun_cortes.bin` (40 ChrCamCutDef de 0x24 bytes). Devuelve cuántos cortes leyó.
pub unsafe fn cargar_comunes() -> usize {
    use psp::sys::{self, IoOpenFlags};
    unsafe {
        let mut b = [0u8; CORTES_COMUNES * 0x24];
        let fd = crate::lector::abrir(b"assets/comun_cortes.bin\0".as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            COMUNES_N = 0;
            return 0;
        }
        let n = crate::lector::leer(fd, b.as_mut_ptr() as *mut core::ffi::c_void, b.len() as u32);
        crate::lector::cerrar(fd);
        let n = if n > 0 { (n as usize / 0x24).min(CORTES_COMUNES) } else { 0 };
        let t = &mut *(&raw mut COMUNES);
        for (i, c) in t.iter_mut().enumerate().take(n) {
            *c = leer_corte(&b, i * 0x24);
        }
        COMUNES_N = n;
        n
    }
}

/// Animaciones de cámara de las técnicas del personaje (`assets/c<pers>_camtec.bin`, export_psp_camtec.py): la
/// entrada 8 del paquete del personaje (archivo 0x590 + pers × 10 + 9, entrada 6, que el juego enlaza en el objeto
/// +0x58: BtlObj_BindTables), tal cual. Sus entradas 1..3 son las animaciones de cámara ("CMAn", DemoCamAnim) de las
/// ranuras 2..4 que EftRushShot_StartCam pone en la cámara de demostración cuando un rush conecta (EftCam_Start).
const CAMTEC_MAX: usize = 0xA000;
static mut CAMTEC: [u8; CAMTEC_MAX] = [0; CAMTEC_MAX];
static mut CAMTEC_N: usize = 0;

/// Lee `assets/c<pers>_camtec.bin`; sin el archivo no hay animaciones de técnica (la cámara normal sigue).
pub unsafe fn cargar_camtec(chara: u32) -> usize {
    unsafe { cargar_cam(chara, b"_camtec.bin") }
}

/// Las tres de las transformaciones con escena y las fusiones (`assets/c<pers>_camtr.bin`, export_psp_fusion.py), en el sitio de
/// las de las técnicas (`demo_tecnica`, ranuras 2..4).
pub unsafe fn cargar_camtr(chara: u32) -> usize {
    unsafe { cargar_cam(chara, b"_camtr.bin") }
}

unsafe fn cargar_cam(chara: u32, sufijo: &[u8]) -> usize {
    use psp::sys::{self, IoOpenFlags};
    unsafe {
        let mut ruta = [0u8; 32];
        crate::modelo::ruta_txt(&mut ruta, chara, sufijo);
        CAMTEC_N = 0;
        let fd = crate::lector::abrir(ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return 0;
        }
        let b = &mut *(&raw mut CAMTEC);
        let n = crate::lector::leer(fd, b.as_mut_ptr() as *mut core::ffi::c_void, CAMTEC_MAX as u32);
        crate::lector::cerrar(fd);
        CAMTEC_N = if n > 0 { n as usize } else { 0 };
        CAMTEC_N
    }
}

/// Las tres cámaras `i` de un archivo común, en el sitio de las de las técnicas (ranuras 2..4): las de la entrada, la
/// victoria y la derrota de un personaje (`assets/comun_camposes.bin`, export_psp_camposes.py; se ven con
/// `demo_tecnica`) o las tres vistas de un escenario (`assets/comun_camesc.bin`, export_psp_camesc.py; con
/// `demo_mundo`). Para volver a las de las técnicas, `cargar_camtec`. Lo usa combate/asalto.rs.
pub unsafe fn cargar_cam_comun(ruta: &[u8], i: u32) -> bool {
    use psp::sys::{self, IoOpenFlags, IoWhence};
    unsafe {
        CAMTEC_N = 0;
        let fd = crate::lector::abrir(ruta.as_ptr(), IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return false;
        }
        let mut b = [0u8; 8];
        crate::lector::mover(fd, i as i32 * 4, IoWhence::Set);
        let n = crate::lector::leer(fd, b.as_mut_ptr() as *mut core::ffi::c_void, 8);
        let (ini, fin) = (u32::from_le_bytes([b[0], b[1], b[2], b[3]]), u32::from_le_bytes([b[4], b[5], b[6], b[7]]));
        if n == 8 && fin > ini && (fin - ini) as usize <= CAMTEC_MAX {
            crate::lector::mover(fd, ini as i32, IoWhence::Set);
            let c = &mut *(&raw mut CAMTEC);
            let n = crate::lector::leer(fd, c.as_mut_ptr() as *mut core::ffi::c_void, fin - ini);
            CAMTEC_N = if n == (fin - ini) as i32 { n as usize } else { 0 };
        }
        crate::lector::cerrar(fd);
        CAMTEC_N > 0
    }
}

/// Longitud de la animación de cámara de la ranura (0 si no hay).
pub fn largo_demo(ranura: usize) -> f32 {
    camtec_evaluar(ranura, 0.0).map_or(0.0, |r| r.1)
}

/// Animación de cámara de la ranura 2..4 dentro de CAMTEC: (inicio, fin) si existe y es un "CMAn" coherente.
fn camtec_anim(ranura: usize) -> Option<(usize, usize)> {
    let (b, n) = unsafe { (&*(&raw const CAMTEC), CAMTEC_N) };
    if !(2..=4).contains(&ranura) || n < 0x14 {
        return None;
    }
    let u = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as usize;
    if u(0) < 4 {
        return None;
    }
    // BtlScene_GetPackEntry: offset de la palabra i, redondeado a 4
    let (ini, fin) = (u(4 * (ranura - 1)) & !3, u(4 * ranura) & !3);
    if fin <= ini || fin > n || fin - ini < 0x24 || &b[ini..ini + 4] != b"CMAn" {
        return None;
    }
    Some((ini, fin))
}

/// DemoCam_EvalAnim: pose (pos[3], rot[3]) de la animación en `t`: los valores por defecto y, por cada canal, sus
/// claves (lineal, o escalón con el flag 0x10). Devuelve también la longitud.
fn camtec_evaluar(ranura: usize, t: f32) -> Option<([f32; 6], f32)> {
    let (ini, fin) = camtec_anim(ranura)?;
    let b = unsafe { &(&*(&raw const CAMTEC))[ini..fin] };
    let n = b.len();
    let u = |o: usize| if o + 4 <= n { u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as usize } else { 0 };
    let f = |o: usize| f32::from_bits(u(o) as u32);
    // DemoCamAnim: +0x08 canales, +0x0C cuántos, +0x14 longitud, +0x18 valores por defecto (DemoCamPose)
    let (canales, nc, largo, def) = (u(0x08), u(0x0C), f(0x14), u(0x18));
    if def + 0x18 > n || canales + nc * 0x10 > n || !largo.is_finite() {
        return None;
    }
    let mut v = [0f32; 8];
    for (i, x) in v.iter_mut().enumerate().take(6) {
        *x = f(def + i * 4);
    }
    for c in 0..nc {
        // DemoCamChannel: índice de la palabra de la pose, claves, cuántas; DemoCamKey de 0x20: flags, tiempo, valor
        let o = canales + c * 0x10;
        let (idx, claves, nk) = (u(o), u(o + 4), u(o + 8));
        if idx >= 6 || claves + nk * 0x20 > n {
            continue;
        }
        let clave = |k: usize| (u(claves + k * 0x20), f(claves + k * 0x20 + 4), f(claves + k * 0x20 + 8));
        let (mut ant, mut sig) = (None, None);
        for k in 0..nk {
            let c = clave(k);
            if c.1 == t {
                ant = Some(c);
                break;
            }
            if c.1 < t {
                ant = Some(c);
            }
            if t < c.1 {
                sig = Some(c);
                break;
            }
        }
        v[idx] = match (ant, sig) {
            (Some(a), Some(s)) => {
                if a.0 & 0x10 != 0 { a.2 } else { (s.2 - a.2) * ((t - a.1) / (s.1 - a.1)) + a.2 }
            }
            (Some(a), None) => a.2,
            (None, Some(s)) => s.2,
            (None, None) => v[idx],
        };
    }
    Some(([v[0], v[1], v[2], v[3], v[4], v[5]], largo))
}

/// Corte `i` de la tabla común, si se cargó.
pub fn corte_comun(i: usize) -> Option<CorteDef> {
    unsafe { if i < COMUNES_N { Some((*(&raw const COMUNES))[i]) } else { None } }
}

impl CamaraJuego {
    pub fn nueva() -> Self {
        CamaraJuego {
            ojo: [0.0, 1.6, 7.5],
            mira: [0.0, 1.0, 0.0],
            arriba: [0.0, 1.0, 0.0],
            choque: false,
            yaw: PI,
            yaw_juego: 0.0,
            lado: 0.0,
            yaw_base: PI,
            lado_base: 0.0,
            cd: true,
            salto_a: false,
            limite_lado: PI / 4.0,
            ritmo: 0.2,
            bob: 0.0,
            distancia: 0,
            quieta: false,
            corte: None,
            cola: None,
            directo: None,
            propia: None,
            del_rival: false,
            ult_objetivo: [0.0; 3],
            viva: false,
            saltar: true,
            saltar_siguiente: false,
            ritmo_02: false,
            modo: "",
            iniciada: false,
            fijado_antes: false,
            liso_ojo: [0.0, 1.6, 7.5],
            liso_mira: [0.0, 1.0, 0.0],
            liso_yaw: 0.0,
            liso_pitch: 0.0,
            liso_base: ([0.0, 1.6, 7.5], 0.0, 0.0),
            temblor_t: [0.0; 4],
            temblor_f: [0.0; 4],
            temblor_pos: [0.0; 3],
            temblor_rot: [0.0; 2],
            demo_t: 0.0,
            demo_mueve: [0.0; 5],
            demo_par: false,
            medio: false,
            azar: 0x2545F491,
        }
    }

    /// Empieza un corte de la tabla del personaje; `sostener` = segundos extra si el corte es HOLD / sin duración,
    /// `siguiente` = otro corte a encadenar (p. ej. transformación 4 -> 5).
    pub fn corte(&mut self, def: CorteDef, sostener: f32, siguiente: Option<(CorteDef, f32)>) {
        // un corte con valores no finitos o absurdos (tabla vacía o mal leída) se ignora: daría una cámara con NaN
        let v = [def.yaw, def.dyaw, def.pitch, def.dpitch, def.dist, def.ddist, def.segundos];
        if v.iter().any(|x| !x.is_finite() || abs(*x) > 100000.0) || def.segundos > 60.0 {
            crate::registro::linea(&[b"corte de camara ignorado (valores no validos)"]);
            if let Some((sig, sost)) = siguiente {
                self.corte(sig, sost, None);
            }
            return;
        }
        // ChrCam_StartCut: time = segundos × 30 (entero, al menos 1 actualización)
        let total = (((def.segundos * 30.0) as i32).max(1) * 2) as f32;
        self.corte = Some(Corte {
            def, cuadros: 0.0, total, extra: sostener * 60.0, iniciado: false, nodos: [None; 4], yaw0: 0.0, a0: [0.0; 3], a2: [0.0; 3],
            c0: [0.0; 3], c2: [0.0; 3], objetivo: None,
        });
        self.cola = siguiente;
        // ChrCam_SetCut: SNAP -> flag 0xCD, RATE -> flag 0xD1 (en el cuadro en que empieza)
        if def.fcorte & CUT_SNAP != 0 {
            (self.saltar, self.cd) = (true, true);
        }
        if def.fcorte & CUT_RATE != 0 {
            self.ritmo_02 = true;
        }
    }

    /// Nodos (na, na2, nc, nc2) de un corte pedido que aún no ha empezado. ChrCam_StartCut corre en
    /// BtlChar_UpdateCamera, después de muestrear la pose del cuadro (BtlChar_UpdateMotion); el port calcula la pose al
    /// dibujar, así que `anim::nodo_pos` es todavía la de la animación anterior: el bucle principal los da con `dar_nodos`.
    pub fn nodos_corte(&self) -> Option<[u8; 4]> {
        self.corte.as_ref().filter(|c| !c.iniciado).map(|c| [c.def.na, c.def.na2, c.def.nc, c.def.nc2])
    }

    /// Posiciones (espacio del modelo, unidades del juego) de los nodos de `nodos_corte`.
    pub fn dar_nodos(&mut self, n: [Option<[f32; 3]>; 4]) {
        if let Some(c) = self.corte.as_mut() {
            c.nodos = n;
        }
    }

    /// ChrCam_EndCut: termina el corte en curso (también uno HOLD); SNAP_END -> flag 0xCD (la cámara salta a la pose
    /// normal en este cuadro), RATE_END -> flag 0xD1. BtlAct_Update lo llama en cada cambio de acción (salvo flag
    /// 0xDD) y algunas acciones a mano (p. ej. el arranque del dash de las técnicas de rush).
    pub fn terminar_corte(&mut self) {
        if let Some(c) = self.corte.take() {
            if c.def.fcorte & CUT_SNAP_END != 0 {
                (self.saltar, self.cd) = (true, true);
            }
            if c.def.fcorte & CUT_RATE_END != 0 {
                self.ritmo_02 = true;
            }
        }
        self.cola = None;
    }

    /// Fin de un corte por tiempo (ChrCam_CalcCut -> ChrCam_EndCut) y, si el port encadenó otro (Ultimate: pose ->
    /// técnica), empieza el siguiente.
    fn terminar_corte_con_cola(&mut self) {
        let cola = self.cola.take();
        self.terminar_corte();
        if let Some((sig, sost)) = cola {
            self.corte(sig, sost, None);
        }
    }

    /// ChrCam_SetCut con un cuadro de duración y las flags 0x45 (SNAP | SNAP_END | PRIORITY), con la pose ya calculada:
    /// las cámaras del choque de rayos (combate/lucha.rs). Se pide en cada paso; al dejar de pedirse, la cámara salta a
    /// la suya (0xCE). `objetivo`: el punto desde el que se mira si el escenario tapa la cámara (BtlCam_TraceStage).
    pub fn corte_directo(&mut self, ojo: [f32; 3], mira: [f32; 3], objetivo: [f32; 3]) {
        if self.modo != MODO_DIRECTO {
            // la cámara de este paso ya se calculó: que el primer cuadro ya sea el del corte
            self.modo = MODO_DIRECTO;
            (self.ojo, self.mira) = (ojo, mira);
        }
        self.directo = Some([ojo, mira, objetivo]);
    }

    /// Flag 0xCD pedida desde fuera (p. ej. al salir de la secuencia de un rush, BtlAct_SuperRushSequenceHandler fase
    /// 3): la cámara va a la pose pedida sin interpolar en este cuadro.
    pub fn saltar(&mut self) {
        (self.saltar, self.cd) = (true, true);
    }

    /// BtlChar_Place (btl_char_ctl_d.c:154): cam->yaw pasa al rumbo del luchador y el flag 0xCD hace saltar la cámara.
    pub fn recolocar(&mut self, rumbo: f32) {
        (self.yaw, self.yaw_base, self.yaw_juego) = (rumbo, rumbo, rumbo);
        (self.saltar, self.cd) = (true, true);
    }

    /// Pone el rumbo de la cámara (los guiones de prueba empiezan con el que tenía la del juego original).
    pub fn girar_a(&mut self, yaw: f32) {
        (self.yaw, self.yaw_base, self.yaw_juego) = (yaw, yaw, yaw);
        (self.saltar, self.saltar_siguiente, self.cd) = (false, false, false);
    }

    /// chr->camSide < 0 ? a : b: el corte del lado en que está la cámara.
    pub fn segun_lado(&self, a: usize, b: usize) -> usize {
        if self.lado < 0.0 { a } else { b }
    }

    /// Pone el lado de la cámara en su límite (guiones de prueba: `C lado yaw s`, con s el signo de cam->side en el port).
    pub fn poner_lado(&mut self, s: f32) {
        self.lado = if s < 0.0 { -self.limite_lado } else { self.limite_lado };
        self.lado_base = self.lado;
        self.saltar = true;
        self.fijado_antes = true;
    }

    /// Ojo dibujado, rumbo y cabeceo suavizados y lado, para la traza de los guiones.
    pub fn traza(&self) -> ([f32; 3], f32, f32, f32) {
        (self.ojo, self.liso_yaw, self.liso_pitch, self.lado)
    }

    /// ChrCam_AddShake -> CamShake_Add: guarda la petición en la primera ranura que domina (más tiempo y más fuerza),
    /// salvo que una ranura ya la domine a ella. `fuerza` y `segundos` como en el juego (p. ej. 5.0, 0.4 al cerrar la
    /// transformación).
    pub fn temblor(&mut self, fuerza: f32, segundos: f32) {
        if self.quieta {
            return;
        }
        for i in 0..4 {
            if self.temblor_t[i] <= segundos && self.temblor_f[i] <= fuerza {
                self.temblor_t[i] = segundos;
                self.temblor_f[i] = fuerza;
                return;
            }
            if segundos <= self.temblor_t[i] && fuerza <= self.temblor_f[i] {
                break;
            }
        }
    }

    /// The events of the fighter's animation that shake its camera: the hits (`efectos::combate_fx::evento`) and the event 46 (BtlFx_ShakeCamOnEvent,
    /// btl_char_fx_c.c:306).
    #[inline(never)]
    pub fn temblor_de_animacion(&mut self, golpe: Option<(f32, f32)>, alto: u32) {
        if let Some((f, t)) = golpe {
            self.temblor(f, t);
        }
        if alto & 0x4000 != 0 {
            self.temblor(3.0, 0.3);
        }
    }

    /// BtlCharApi_ShakeCamsNear (btl_char_api.c:619): la petición según lo lejos que está del ojo suavizado (chr+0x420).
    pub fn temblor_cerca(&mut self, c: &Cerca) {
        let o = self.liso_ojo;
        let d = [o[0] - c.pos[0], o[1] - c.pos[1], o[2] - c.pos[2]];
        let d = crate::sqrt(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]) / ESCALA;
        if d < c.lejos {
            let k = (1.0 - (d - c.cerca) / (c.lejos - c.cerca)).clamp(0.0, 1.0);
            self.temblor(c.fuerza * k, c.segundos * k);
        }
    }

    /// rand() & 0xFF del juego (aquí un generador propio: el valor exacto no importa, sí el rango).
    fn azar8(&mut self) -> f32 {
        self.azar ^= self.azar << 13;
        self.azar ^= self.azar >> 17;
        self.azar ^= self.azar << 5;
        (self.azar & 0xFF) as f32
    }

    /// CamShake_Calc + CamShake_Tick (una vez por actualización de 30 Hz): desplazamiento del ojo (unidades del juego
    /// × 0.1) y giro (pitch, yaw) de la petición más fuerte; amplitud tiempo × 0.05 × fuerza, como mucho 0.1.
    fn paso_temblor(&mut self) {
        let (mut f, mut t) = (0.0f32, 0.0f32);
        for i in 0..4 {
            if f < self.temblor_f[i] {
                t = self.temblor_t[i];
                f = self.temblor_f[i];
            }
        }
        self.temblor_pos = [0.0; 3];
        self.temblor_rot = [0.0; 2];
        if f > 0.0 {
            let amp = (t * 0.05 * f).min(0.1);
            self.temblor_rot[0] = (self.azar8() - 127.0) * 0.0078125 * amp;
            self.temblor_rot[1] = (self.azar8() - 127.0) * 0.0078125 * amp;
            for k in 0..3 {
                self.temblor_pos[k] = (self.azar8() - 127.0) * 0.5 * amp * ESCALA;
            }
        }
        for i in 0..4 {
            self.temblor_t[i] -= 1.0 / 30.0;
            if self.temblor_t[i] < 0.0 {
                self.temblor_t[i] = 0.0;
                self.temblor_f[i] = 0.0;
            }
        }
    }

    /// Cámara de demostración de una técnica de rush (EftRushShot_StartCam -> EftCam_Start / EftCam_Update ->
    /// DemoCam_Update): la animación de cámara de la ranura en el tiempo `t` de la secuencia, relativa al objeto del
    /// atacante (`base`, `base_yaw`: su posición sin la raíz de la animación y su rumbo; el objeto mira a -Z, de ahí
    /// el mismo paso de coordenadas que los nodos). La matriz del juego es base × T(pos) × Rz × Ry × Rx (la cámara
    /// mira a +Z, -Y arriba). Pasada la longitud la animación se para (EftCam_Update) y devuelve false: vuelve la
    /// cámara del luchador, que ha seguido calculándose aparte.
    /// `cuerpo`: el centro de la esfera del cuerpo del atacante donde está ahora (chr + 0x460), de donde sale el barrido
    /// contra el escenario.
    pub fn demo_tecnica(&mut self, ranura: usize, t: f32, base: [f32; 3], base_yaw: f32, cuerpo: [f32; 3]) -> bool {
        self.demo(ranura, t, base, base_yaw, Some(cuerpo))
    }

    /// La animación de cámara de la ranura en el mundo (DemoCam_PlayStageAnim: sin objeto, y por eso sin el barrido
    /// contra el escenario). Las vistas del principio del combate (combate/asalto.rs).
    pub fn demo_mundo(&mut self, ranura: usize, t: f32) -> bool {
        self.demo(ranura, t, [0.0; 3], 0.0, None)
    }

    /// DemoCam_SetFixedPose: quieta en el mundo, posición del juego y giro en radianes (el guion de la historia).
    /// Called in every 60 Hz step; its shake moves once per update (DemoCam_Update: CamShake_Calc and CamShake_Tick, btl_demo_cam.c:163).
    pub fn fija(&mut self, p: [f32; 3], r: [f32; 3]) -> bool {
        self.demo_par = !self.demo_par;
        if self.demo_par {
            self.demo_mueve = [0.0; 5];
            if self.demo_t > 0.0 {
                let amp = (self.demo_t * 0.05).min(0.1);
                for k in 0..5 {
                    self.demo_mueve[k] = (self.azar8() - 127.0) * if k < 3 { 0.5 } else { 0.0078125 } * amp;
                }
                self.demo_t -= 1.0 / 30.0;
            }
        }
        let m = self.demo_mueve;
        self.poner_demo([p[0] + m[0], p[1] + m[1], p[2] + m[2], r[0] + m[3], r[1] + m[4], r[2]], [0.0; 3], 0.0, None)
    }

    /// DemoCam_AddShake (btl_demo_cam.c:409): strength 1 for those seconds, unless there is a longer one already. It is a shake of its own, and the
    /// option that turns the fighters' off doesn't touch it.
    pub fn temblor_demo(&mut self, segundos: f32) {
        self.demo_t = self.demo_t.max(segundos);
    }

    fn demo(&mut self, ranura: usize, t: f32, base: [f32; 3], base_yaw: f32, cuerpo: Option<[f32; 3]>) -> bool {
        let Some((p, largo)) = camtec_evaluar(ranura, t) else { return false };
        if t > largo {
            return false;
        }
        self.poner_demo([p[0], p[1], p[2], p[3], p[4], p[5]], base, base_yaw, cuerpo)
    }

    fn poner_demo(&mut self, p: [f32; 6], base: [f32; 3], base_yaw: f32, cuerpo: Option<[f32; 3]>) -> bool {
        let (rx, ry, rz) = (p[3], p[4], p[5]);
        let rot = |v: [f32; 3]| {
            // Rx, luego Ry, luego Rz (vectores columna; Mtx_RotateX / Y / Z)
            let (s, c) = (sin(rx), cos(rx));
            let v = [v[0], c * v[1] - s * v[2], s * v[1] + c * v[2]];
            let (s, c) = (sin(ry), cos(ry));
            let v = [c * v[0] + s * v[2], v[1], -s * v[0] + c * v[2]];
            let (s, c) = (sin(rz), cos(rz));
            [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]]
        };
        let delante = rot([0.0, 0.0, 1.0]);
        let arriba = rot([0.0, -1.0, 0.0]);
        // espacio del objeto (juego) -> mundo del port: (x, -y, -z) × 0.1 girado por el rumbo
        let (s, c) = (sin(base_yaw), cos(base_yaw));
        let dir = |v: [f32; 3]| {
            let (x, y, z) = (v[0], -v[1], -v[2]);
            [x * c + z * s, y, -x * s + z * c]
        };
        let ojo = dir([p[0] * ESCALA, p[1] * ESCALA, p[2] * ESCALA]);
        let ojo = [base[0] + ojo[0], base[1] + ojo[1], base[2] + ojo[2]];
        let d = dir(delante);
        if !(ojo.iter().all(|x| x.is_finite()) && d.iter().all(|x| x.is_finite())) {
            return false;
        }
        // btl_demo_cam.c:276: BtlCam_TraceStage desde el luchador hasta la cámara; si toca, la cámara pasa al punto de contacto
        // con la misma orientación. Sale de BtlCharApi_GetCamUnk460 (chr + 0x460, copia de *(obj + 0xFA0)): la esfera del cuerpo
        // donde el luchador está ahora, no donde empezó la técnica. Desde el principio, lo que hubiera en medio dejaba la cámara
        // detrás de él mirando al vacío (Chocolate Beam de Super Buu, que da 1.7 m hacia delante)
        let ojo = match cuerpo {
            Some(desde) if crate::colision::activa() => trazar_suelo(desde, ojo).map_or(ojo, |x| x.0),
            _ => ojo,
        };
        self.ojo = ojo;
        self.mira = [ojo[0] + d[0] * 10.0, ojo[1] + d[1] * 10.0, ojo[2] + d[2] * 10.0];
        self.arriba = dir(arriba);
        self.modo = MODO_DEMO;
        true
    }

    /// La cámara de demostración (DemoCam_IsActive): ocupa toda la pantalla, también por encima de los cortes del otro.
    pub fn en_demo(&self) -> bool {
        self.modo == MODO_DEMO
    }

    /// ChrCam_IsCutActive: hay un corte corriendo o sostenido (HOLD).
    pub fn corte_activo(&self) -> bool {
        self.corte.is_some()
    }

    pub fn yaw(&self) -> f32 {
        self.yaw_juego
    }

    /// ChrCam_GetSideLimit con la cabecera +0x24 del modelo (`Cargado::cuerpo_24`): max(pi/4, atan(v)). Goku y Gohan
    /// tienen 3.066 (1.255 rad), los de Goku (Early) 2.406 (1.177); con un modelo antiguo (0) queda pi/4.
    pub fn fijar_cuerpo(&mut self, v: f32) {
        let a = crate::batalla::atan2(v, 1.0);
        let antes = core::mem::replace(&mut self.limite_lado, if a > PI / 4.0 { a } else { PI / 4.0 });
        // (si estaba en el límite sigue en el límite: el juego conoce la medida del modelo desde el principio)
        let l = self.limite_lado;
        let pon = |x: f32| if abs(x) >= antes - 1e-4 { if x < 0.0 { -l } else { l } } else { x.clamp(-l, l) };
        (self.lado, self.lado_base) = (pon(self.lado), pon(self.lado_base));
    }

    /// BtlCharApi_HasCamPriority: el flag 0xD3 de un corte en curso con CHRCUT_F_PRIORITY (los de las técnicas, las
    /// transformaciones, el golpe cargado a tope, los choques...).
    pub fn con_prioridad(&self) -> bool {
        self.directo.is_some() || self.modo == MODO_DIRECTO || self.corte.as_ref().is_some_and(|c| c.def.fcorte & CUT_PRIORITY != 0)
    }

    /// La cámara del oponente, que solo se ve durante sus cortes con prioridad: se calcula en ellos y nada más (cada
    /// cálculo barre el escenario). Al empezar uno sale de la cámara que lo seguiría, como si no hubiera parado.
    pub fn actualizar_corte(&mut self, e: &Entorno) {
        if !self.viva {
            self.viva = true;
            let corte = self.corte.take();
            self.saltar = true;
            let yaw = (self.yaw, self.lado, self.yaw_base, self.lado_base, self.yaw_juego, self.fijado_antes, self.cd);
            self.actualizar(e);
            (self.yaw, self.lado, self.yaw_base, self.lado_base, self.yaw_juego, self.fijado_antes, self.cd) = yaw;
            if let Some(c) = corte.as_ref() {
                self.saltar = c.def.fcorte & CUT_SNAP != 0;
                self.ritmo_02 = c.def.fcorte & CUT_RATE != 0;
            }
            self.saltar_siguiente = false;
            self.corte = corte;
        }
        self.actualizar(e);
    }

    /// El oponente no tiene un corte con prioridad: su cámara no se calcula hasta el siguiente, salvo su yaw
    /// (chr->camYaw), que es respecto a lo que se mide su stick (ps2_trazas t12/08: andando de lado cerca da vueltas
    /// alrededor del rival; con la cámara quieta se iba recto).
    pub fn descansar(&mut self, e: &Entorno) {
        self.control_yaw(e);
        self.saltar = false;
        self.viva = false;
    }

    /// BtlCam_GetPriorityView (btl_cam.c:614): con una sola pantalla se ve la cámara del luchador que tenga prioridad
    /// (la del jugador si la tienen los dos o ninguno). `otra`: la vista del oponente cuando le toca. Una vez por paso,
    /// después de `actualizar`.
    pub fn prestar(&mut self, otra: Option<[[f32; 3]; 3]>) {
        if let Some(v) = self.propia.take() {
            [self.ojo, self.mira, self.arriba] = v;
        }
        if let Some(v) = otra {
            self.propia = Some([self.ojo, self.mira, self.arriba]);
            [self.ojo, self.mira, self.arriba] = v;
        }
    }

    /// CamShake es uno para todas las cámaras.
    pub fn temblar_como(&mut self, otra: &CamaraJuego) {
        (self.temblor_t, self.temblor_f, self.distancia, self.quieta) = (otra.temblor_t, otra.temblor_f, otra.distancia, otra.quieta);
    }

    /// El control del yaw de la cámara (ChrCam_UpdateInput: UpdateLockOnYaw / UpdateFreeYaw, chr->camYaw), sin nada más.
    ///
    /// En el juego corre una vez por actualización, después de moverse los dos (BtlChar_UpdateCamera, fase 4) y antes de ChrCam_Update (fase 5). El
    /// port da dos pasos por actualización: el segundo (`e.fin`) hace la cuenta del juego desde el valor de la actualización anterior
    /// (`yaw_base`, `lado_base`); el primero solo enseña un punto intermedio. Antes se hacía la mitad en cada paso y, tras un salto, el yaw seguía girando
    /// varias actualizaciones y se llevaba el lado: la cámara acababa hasta 40 unidades fuera de su sitio (bloque chr + 0x400 de la PS2, camara65).
    fn control_yaw(&mut self, e: &Entorno) {
        let dx = e.rival[0] - e.pos[0];
        let dz = e.rival[2] - e.pos[2];
        if e.fijado {
            let objetivo = crate::batalla::atan2(dx, dz);
            // un cuarto del giro; con el flag 0xCD (dura desde que se levanta hasta la siguiente cuenta) todo de una vez
            let paso = ang(objetivo - self.yaw_base) * if self.cd { 1.0 } else if e.fin { 0.25 } else { por_cuadro(0.25) };
            self.yaw = ang(self.yaw_base + paso);
            // lado (ChrCam_UpdateLockOnYaw): al fijar el objetivo salta al límite (conserva el signo); después se
            // arrastra con el giro del yaw. Límite max(pi/4, atan(obj + 0x1000)); en PSP no hay stick derecho.
            let limite = self.limite_lado;
            self.lado = if e.lado_quieto && self.fijado_antes {
                // flag 0xD2 (los choques 0xFA, 0x130..0x132 y 0x104): gira el yaw y el lado no se toca
                self.lado_base
            } else if !self.fijado_antes || e.lado_fijo {
                // recién fijado (flag 5 levantado) o flag 0xD5: al límite, conservando el lado
                // (0 cuenta como negativo: es el lado en que empieza el combate)
                if self.lado_base > 0.0 { limite } else { -limite }
            } else {
                // cam->side += yawStep: lo mismo que ha girado el yaw. El yaw del juego crece al revés que el del port (z
                // invertida), así que aquí se RESTA: el ojo está en yaw + turn × lado, y así el lado absorbe el giro y la
                // vista se queda quieta cuando los dos se rodean o se desvanecen (capturas de la PS2, t63v/02)
                let mut d = paso;
                if d > PI / 2.0 {
                    d -= PI;
                }
                if d < -PI / 2.0 {
                    d += PI;
                }
                (self.lado_base - d).clamp(-limite, limite)
            };
        } else if e.sigue_rumbo {
            let d = ang(e.rumbo_mov - self.yaw);
            let paso = (sin(abs(d)) * 0.05).min(1.0 / 30.0) * 0.5;
            self.yaw = ang(self.yaw + if abs(d) <= paso { d } else if d < 0.0 { -paso } else { paso });
        } else if e.stick_gira {
            // ChrCam_UpdateFreeYaw: cam->yaw += stickX / 30, es decir, la cámara gira hacia el lado al que el stick
            // lleva al luchador (rumbo = atan2(x, -y) + cam->yaw). En el mundo del port los ángulos van al revés (z
            // invertida) y la derecha de la pantalla es yaw - pi/2: se resta. Antes giraba hacia el lado contrario
            self.yaw = ang(self.yaw - e.stick_x / 30.0 * 0.5);
        }
        if e.fin || !e.fijado {
            (self.yaw_base, self.yaw_juego, self.lado_base) = (self.yaw, self.yaw, self.lado);
        }
        if e.fin {
            self.fijado_antes = e.fijado;
            self.cd = false;
        }
    }

    pub fn actualizar(&mut self, e: &Entorno) {
        self.choque = false;
        self.propia = None; // la vista de este paso se calcula entera
        // flag 0xCE del cuadro anterior (TestPrevFlag): se lee antes de que este cuadro pueda levantarla
        let ce_anterior = core::mem::take(&mut self.saltar_siguiente);
        let h = e.altura;
        let h_juego = h / ESCALA;
        // ---- control del yaw
        let dx = e.rival[0] - e.pos[0];
        let dz = e.rival[2] - e.pos[2];
        let horiz = crate::sqrt(dx * dx + dz * dz).max(1e-4);
        self.control_yaw(e);
        // ---- balanceo en vuelo (ChrCam_GetBob): a 0 con el reloj parado
        if e.reloj_parado || self.quieta {
            self.bob = 0.0;
        } else if e.vuelo {
            self.bob = ang(self.bob + PI / 75.0 * 0.5);
        } else {
            if self.bob > PI / 2.0 {
                self.bob = PI - self.bob;
            }
            if self.bob < -PI / 2.0 {
                self.bob = -PI - self.bob;
            }
            let p = PI / 30.0 * 0.5;
            self.bob = if abs(self.bob) <= p { 0.0 } else if self.bob > 0.0 { self.bob - p } else { self.bob + p };
        }
        let bob = -sin(self.bob) * 1.5 * ESCALA; // el juego suma a y con -Y arriba

        // ---- pose deseada (las cámaras que siguen al luchador, lock-on y libre, pasan después por
        //      ChrCam_KeepBehindHead; los cortes no)
        let directo = self.directo.take();
        let seguidora = self.corte.is_none() && !e.fija && directo.is_none();
        let (ojo, mira, objetivo_ritmo) = if let Some([o, m, t]) = directo {
            self.modo = MODO_DIRECTO;
            (self.saltar, self.cd) = (true, true);
            self.saltar_siguiente = true;
            (o, m, t)
        } else if let Some(c) = self.corte.as_mut() {
            self.modo = "corte";
            // ChrCam_CalcCut: t = 1 - timer / total; ojo = punto(A -> A2) - dir(yaw, pitch) * dist; mira = C -> C2.
            // Los nodos con *_TRACK se leen en cada cuadro (siguen al modelo); los demás quedaron fijos en el mundo al
            // empezar (ChrCam_StartCut). El yaw es el rumbo del luchador al empezar + el del corte (valA).
            let d = c.def;
            let del_rival = self.del_rival;
            let nodo = |n: u8| {
                let q = if del_rival { anim::nodo_pos_rival(n as u32) } else { anim::nodo_pos(n as u32) };
                local_a_mundo(q.unwrap_or([0.0, -h_juego * 0.5, 0.0]), e.pos, e.rumbo)
            };
            let alto_r = e.rival_alto / ESCALA;
            let nodo_r = |n: u8| {
                let q = if del_rival { anim::nodo_pos(n as u32) } else { anim::nodo_pos_rival(n as u32) };
                local_a_mundo(q.unwrap_or([0.0, -alto_r * 0.5, 0.0]), e.rival_pies, e.rival_rumbo)
            };
            let lerp3 = |a: [f32; 3], b: [f32; 3], t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
            // el nodo `n` del rival, el punto medio de ese nodo en los dos (CHRCUT_NODE_MID) o el propio
            let punto = |n: u8, opp: u16, mid: u16| {
                if d.fdef & opp != 0 {
                    nodo_r(n)
                } else if d.fdef & mid != 0 {
                    lerp3(nodo(n), nodo_r(n), 0.5)
                } else {
                    nodo(n)
                }
            };
            if !c.iniciado {
                c.iniciado = true;
                c.yaw0 = if d.fdef & DEF_OPP != 0 { e.rival_rumbo } else { e.rumbo_mov };
                let ini = |k: usize, n: u8, opp: u16, mid: u16| match c.nodos[k] {
                    Some(p) if d.fdef & (opp | mid) == 0 => local_a_mundo(p, e.pos, e.rumbo),
                    _ => punto(n, opp, mid),
                };
                // (los C_MID sin *_TRACK son la pelvis, nodo 3, sea cual sea el de la tabla)
                let (nc, nc2) = (if d.fdef & DEF_C_MID != 0 { 3 } else { d.nc }, if d.fdef & DEF_C2_MID != 0 { 3 } else { d.nc2 });
                (c.a0, c.a2, c.c0, c.c2) = (ini(0, d.na, DEF_OPP, DEF_MID), ini(1, d.na2, DEF_OPP, DEF_MID),
                    ini(2, nc, DEF_C_OPP, DEF_C_MID), ini(3, nc2, DEF_C2_OPP, DEF_C2_MID));
                if d.fdef & DEF_BLEND != 0 {
                    // ChrCam_BlendToCut: el punto A y el C, a la distancia del objetivo delante de la cámara de ahora
                    let l = |a: [f32; 3], b: [f32; 3]| {
                        let v = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
                        crate::sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2])
                    };
                    let largo = l(self.ult_objetivo, self.liso_ojo) * 0.1; // `liso_mira` está a 10 unidades del port
                    let a = lerp3(self.liso_ojo, self.liso_mira, largo);
                    (c.a0, c.a2, c.c0) = (self.liso_ojo, self.liso_ojo, a);
                    c.objetivo = Some(self.ult_objetivo);
                    self.saltar = false; // (flags &= ~9: sin SNAP ni RATE al empezar)
                    self.ritmo_02 = false;
                }
            }
            let t = (c.cuadros / c.total).min(1.0);
            let mezcla = d.fdef & DEF_BLEND != 0;
            let (a0, a2) = if d.fdef & DEF_A_TRACK != 0 && !mezcla {
                (punto(d.na, DEF_OPP, DEF_MID), punto(d.na2, DEF_OPP, DEF_MID))
            } else {
                (c.a0, c.a2)
            };
            let c0 = if d.fdef & DEF_C_TRACK != 0 && !mezcla { punto(d.nc, DEF_C_OPP, DEF_C_MID) } else { c.c0 };
            // nodeC2 igual a nodeC: sin desplazamiento (unk94 == unk90)
            let igual = d.nc2 == d.nc && !mezcla
                && (d.fdef & DEF_C_OPP != 0) == (d.fdef & DEF_C2_OPP != 0) && (d.fdef & DEF_C_MID != 0) == (d.fdef & DEF_C2_MID != 0);
            let c2 = if igual { c0 } else if d.fdef & DEF_C2_TRACK != 0 { punto(d.nc2, DEF_C2_OPP, DEF_C2_MID) } else { c.c2 };
            let a = lerp3(a0, a2, t);
            let cc = lerp3(c0, c2, t);
            // dirección en el espacio del modelo (como el juego, el modelo mira a -Z) girada por el rumbo del inicio
            let yaw = PI + (d.yaw + d.dyaw * t) * PI / 180.0;
            let pitch = -(d.pitch + d.dpitch * t) * PI / 180.0;
            let escala = if d.fdef & DEF_OPP != 0 { alto_r } else if d.fdef & DEF_MID != 0 { h_juego.max(alto_r) } else { h_juego };
            let escala = if d.fdef & DEF_MIN_SCALE != 0 { escala.max(15.0) } else { escala };
            let dist = (d.dist + d.ddist * t) * escala * ESCALA;
            let dl = [cos(pitch) * sin(yaw), -sin(pitch), -cos(pitch) * cos(yaw)]; // (x, -y, -z) del juego
            let (s0, c0r) = (sin(c.yaw0), cos(c.yaw0));
            let dir = [dl[0] * c0r + dl[2] * s0, dl[1], -dl[0] * s0 + dl[2] * c0r];
            // (los tres cortes con BLEND no giran ni se acercan: el ojo se queda donde estaba)
            let ojo = [a[0] - dir[0] * dist, a[1] - dir[1] * dist, a[2] - dir[2] * dist];
            if d.fcorte & CUT_SET_SIDE != 0 {
                let v = [e.pos[0] - self.liso_ojo[0], e.pos[2] - self.liso_ojo[2]];
                if abs(v[0]) > 1e-4 || abs(v[1]) > 1e-4 {
                    self.lado = ang(crate::batalla::atan2(v[0], v[1]) - e.rumbo_mov).clamp(-self.limite_lado, self.limite_lado);
                    self.lado_base = self.lado;
                }
            }
            // ChrCam_CalcCut: SNAP_RUN -> 0xCD y RATE_RUN -> 0xD1 en cada cuadro
            if d.fcorte & CUT_SNAP_RUN != 0 {
                (self.saltar, self.cd) = (true, true);
            }
            if d.fcorte & CUT_RATE_RUN != 0 {
                self.ritmo_02 = true;
            }
            // el temporizador baja; al llegar a 0 un corte sin HOLD termina (SNAP_END: 0xCE y 0xCD, ChrCam_EndCut).
            // Un corte HOLD sigue con su último valor hasta que la acción lo termina (terminar_corte); `extra` es lo
            // que el port lo sostiene cuando ninguna acción suya lo termina.
            c.cuadros += 1.0;
            let terminado = if d.fcorte & CUT_HOLD == 0 {
                c.cuadros >= c.total
            } else {
                c.extra > 0.0 && c.cuadros >= c.total + c.extra
            };
            // ChrCam_CalcCut devuelve como "target" vecB = el centro de la esfera del cuerpo (obj + 0xFA0); el port no
            // tiene esa esfera: el centro del cuerpo (pies + media altura)
            let (yo, el) = ([e.pos[0], e.pos[1] + h * 0.5, e.pos[2]],
                [e.rival_pies[0], e.rival_pies[1] + e.rival_alto * 0.5, e.rival_pies[2]]);
            let b = c.objetivo.unwrap_or(if d.fdef & DEF_OPP != 0 { el } else if d.fdef & DEF_MID != 0 { lerp3(yo, el, 0.5) } else { yo });
            let r = (ojo, cc, b);
            if terminado {
                if d.fcorte & CUT_SNAP_END != 0 {
                    self.saltar_siguiente = true; // 0xCE: el cuadro siguiente tampoco suaviza
                }
                self.terminar_corte_con_cola();
            }
            r
        } else {
            // presets de distancia (ChrCam_GetOffset): la opción Camera del menú, A, B o C
            let d = (h_juego * 0.5 + 1.0).max(10.0) * ESCALA;
            let (k_arriba, k_atras, k_pitch) = [(1.2, 2.4, 0.05), (1.5, 2.8, 0.06), (2.0, 3.3, 0.1)][self.distancia as usize % 3];
            let (arriba, atras, pitch_base) = (k_arriba * d, k_atras * d, -(h_juego * 0.001) - k_pitch);
            let objetivo = [e.pos[0], e.pos[1] + h * 0.7, e.pos[2]];
            if e.fija {
                self.modo = "fija";
                // ChrCam_CalcFixed: ofs = (0, -(altura × 0.4) - 10, -35) - (0, -altura × 0.7, 0) en unidades del juego;
                // la misma inclinación hacia el rival que la cámara fija (k 0.4) con base -0.1; luego el ofs gira
                // ±0.4 pi según el lado y la mirada se corrige t = atan2(-ofs.x, horiz × 0.5 - ofs.z). Sin
                // ChrCam_KeepBehindHead y sin la escala por distancia
                let dy = e.rival[1] - (e.pos[1] + h * 0.5);
                let l3 = crate::sqrt(horiz * horiz + dy * dy).max(1e-4);
                let a_raw = (asin(dy / l3) / (PI * 0.35)).clamp(-1.0, 1.0);
                let b = suave(a_raw.max(0.0));
                let pitch = PI * 0.35 * suave_signo(a_raw) * 0.4;
                let up0 = (10.0 + h_juego * 0.4 - h_juego * 0.7) * ESCALA;
                let back0 = 35.0 * ESCALA;
                let (s, c) = (sin(pitch), cos(pitch));
                let up = (up0 * c - back0 * s) * (1.0 - b * 0.3);
                let back = (back0 * c + up0 * s) * (1.0 - b * 0.3);
                let th = if self.lado < 0.0 { -PI * 0.4 } else { PI * 0.4 };
                let t = crate::batalla::atan2(back * sin(th), horiz * 0.5 + back * cos(th));
                let y_ojo = self.yaw + th;
                let ojo = [objetivo[0] - sin(y_ojo) * back, objetivo[1] + up + bob, objetivo[2] - cos(y_ojo) * back];
                let y_mira = self.yaw + t;
                let p = -0.1 * (1.0 - b) + pitch;
                let mira = [ojo[0] + sin(y_mira) * cos(p) * 10.0, ojo[1] + sin(p) * 10.0, ojo[2] + cos(y_mira) * cos(p) * 10.0];
                (ojo, mira, objetivo)
            } else if e.fijado {
                self.modo = "lock-on";
                // ChrCam_CalcLockOn: escala por la distancia al rival y por su altura relativa
                // toOpp = rival - pos + la mitad de la diferencia de alturas (BtlOpp_GetHalfHeightDiff): de centro a
                // centro. `e.rival` ya es el centro del rival; el propio es pies + media altura
                let dy = e.rival[1] - (e.pos[1] + h * 0.5);
                let dist_juego = crate::sqrt(horiz * horiz + dy * dy) / ESCALA;
                let u = suave((dist_juego / 100.0).clamp(0.0, 1.0)) * 0.2 + 0.8;
                let ady = dy / (dist_juego * ESCALA).max(1e-4); // > 0: rival más alto
                // como el juego: a en -1..1 por la inclinación hacia el rival; b = curva de max(a, 0); a = -a|a| + 2a
                let a_raw = (asin(ady) / (PI * 0.35)).clamp(-1.0, 1.0);
                let b = suave(a_raw.max(0.0));
                let a = suave_signo(a_raw);
                let pitch = PI * 0.35 * a * 0.4;
                let mut up = (arriba - h * 0.7) * u;
                let mut back = atras * u;
                // rival más alto: la cámara baja (gira el offset) y se acerca (1 - b * 0.3)
                let (s, c) = (sin(pitch), cos(pitch));
                let (up2, back2) = (up * c - back * s, back * c + up * s);
                up = up2 * (1.0 - b * 0.3);
                back = back2 * (1.0 - b * 0.3);
                let obj = [objetivo[0], e.pos[1] + h * 0.7 * (1.0 - (1.0 - u) * 0.5), objetivo[2]];
                // giro lateral (ChrCam_CalcLockOn): FOV de 512 px a 433 px; `spread` = ángulo del offset visto desde
                // la distancia al rival; el offset gira `turn * side` y la mirada se corrige en `turn2`
                let limite = self.limite_lado;
                let fov = crate::batalla::atan2(256.0, 433.0) * 2.0;
                let half = fov * 0.7;
                let tn = sin(half) / cos(half);
                let spread = crate::batalla::atan2(tn * back, horiz);
                let lado_n = self.lado / limite;
                let turn = half + spread * (limite - fov) / limite;
                let turn2 = (turn + spread * (limite / (PI / 2.0))) * 0.5;
                let y_ojo = self.yaw + turn * lado_n;
                let ojo = [obj[0] - sin(y_ojo) * back, obj[1] + up + bob, obj[2] - cos(y_ojo) * back];
                // rot.y = yaw - yawOfs (yawOfs = turn2 × lado); en el mundo del port (z invertida) los giros cambian
                // de signo: el ojo va a yaw + turn × lado y la mirada a yaw + turn2 × lado
                let y_mira = self.yaw + turn2 * lado_n;
                // rot.x = base + (pitch - base × b): el pitch del preset se pierde cuando el rival está más alto
                let p = pitch_base * (1.0 - b) + pitch;
                let mira = [ojo[0] + sin(y_mira) * cos(p) * 10.0, ojo[1] + sin(p) * 10.0, ojo[2] + cos(y_mira) * cos(p) * 10.0];
                (ojo, mira, obj)
            } else {
                self.modo = "libre";
                // ChrCam_CalcFree: detrás del luchador a cam->yaw y a la distancia del preset
                let ojo = [e.pos[0] - sin(self.yaw) * atras, e.pos[1] + arriba + bob, e.pos[2] - cos(self.yaw) * atras];
                let p = pitch_base;
                let mira = [ojo[0] + sin(self.yaw) * cos(p) * 10.0, ojo[1] + sin(p) * 10.0, ojo[2] + cos(self.yaw) * cos(p) * 10.0];
                (ojo, mira, objetivo)
            }
        };

        // ---- suavizado (ChrCam_GetRate): el ritmo calculado se acerca 0.4/30 por actualización; lo sustituyen, por
        //      este orden, 0xCF / 0xD0 (ritmo fijo de la acción), 0xD1 (0.2, cortes RATE*) y el reloj parado (1.0)
        // ChrCam_CalcRate(eye, target): 0.2 + 0.2 × |target - eye| / altura, como mucho 1 (target: el punto que sigue
        // el modo; antes el port medía la mirada fija de 10 unidades y daba siempre ~0.8)
        let dxo = [objetivo_ritmo[0] - ojo[0], objetivo_ritmo[1] - ojo[1], objetivo_ritmo[2] - ojo[2]];
        self.ult_objetivo = objetivo_ritmo;
        let calc = (0.2 + 0.2 * crate::sqrt(dxo[0] * dxo[0] + dxo[1] * dxo[1] + dxo[2] * dxo[2]) / h).min(1.0);
        let paso = 0.4 / 30.0 * 0.5;
        self.ritmo = if abs(calc - self.ritmo) <= paso { calc } else if calc > self.ritmo { self.ritmo + paso } else { self.ritmo - paso };
        if e.ritmo_fijo > 0.0 {
            self.ritmo = e.ritmo_fijo;
        } else if self.ritmo_02 {
            self.ritmo = 0.2;
        } else if e.reloj_parado {
            self.ritmo = 1.0;
        }
        let r = self.ritmo;
        self.ritmo_02 = false;
        // temblor (ChrCam_Update: CamShake_Calc; el desplazamiento se suma al ojo pedido, antes de suavizar)
        // una tirada por actualización, en su primer paso: vale para los dos
        if !self.medio {
            self.paso_temblor();
        }
        self.medio = !e.fin;
        // flag 0xCC: el ojo y la mirada del cuadro anterior en vez de los del modo (el teletransporte no mueve la cámara)
        let (ojo, mira) = if e.sostener && self.iniciada { (self.liso_ojo, self.liso_mira) } else { (ojo, mira) };
        let tp = self.temblor_pos;
        let mut ojo = [ojo[0] + tp[0], ojo[1] + tp[1], ojo[2] + tp[2]];
        let mut mira = [mira[0] + tp[0], mira[1] + tp[1], mira[2] + tp[2]];
        // ChrCam_Update: el ojo no sale del radio del escenario (BtlStage_GetRadius: el de las colisiones del escenario
        // cargado, `colision::limites`; sin él, el de la llanura de prueba), después del temblor y antes de suavizar,
        // en todos los modos y cortes. El juego guarda la rotación aparte, así que la mirada se desplaza con el ojo
        let rr = crate::sqrt(ojo[0] * ojo[0] + ojo[2] * ojo[2]);
        let lim = crate::colision::limites().map(|(r, _)| r).unwrap_or(crate::batalla::RADIO_ESCENARIO);
        if rr > lim {
            let k = lim / rr;
            let d = [ojo[0] * k - ojo[0], ojo[2] * k - ojo[2]];
            ojo[0] += d[0];
            ojo[2] += d[1];
            mira[0] += d[0];
            mira[2] += d[1];
        }
        // sin suavizado: flag 0xCD de este cuadro o 0xCE del anterior
        // (los dos pasos de la actualización: en el juego es una sola cuenta)
        let saltar = self.saltar || ce_anterior || (e.fin && self.salto_a);
        self.salto_a = saltar && !e.fin;
        if saltar || !self.iniciada {
            self.liso_ojo = ojo;
            let (y, p) = rumbo_cabeceo(ojo, mira);
            self.liso_yaw = y;
            self.liso_pitch = p;
            self.saltar = false;
            self.iniciada = true;
            self.ritmo = calc; // ChrCam_Update: cam->rate = ChrCam_CalcRate cuando no suaviza
        } else {
            // una cuenta por actualización, desde donde acabó la anterior; el primer paso solo enseña un punto intermedio. Con media
            // cuenta por paso, a la velocidad de un dash la cámara se quedaba 3 unidades más atrás (cam65 t9/07)
            let k = if e.fin { r } else { por_cuadro(r) };
            let (o0, y0, p0) = self.liso_base;
            for i in 0..3 {
                self.liso_ojo[i] = o0[i] + (ojo[i] - o0[i]) * k;
            }
            // ChrCam_Update: la rotación pedida se suaviza aparte con el mismo ritmo, por ángulos con la vuelta
            // (BtlUtil_WrapAngles), no como un punto mirado (antes el port suavizaba el punto: igual en giros
            // pequeños, pero en giros grandes recortaba el camino y se acercaba al ojo)
            let (y, p) = rumbo_cabeceo(ojo, mira);
            self.liso_yaw = ang(y0 + ang(y - y0) * k);
            self.liso_pitch = ang(p0 + ang(p - p0) * k);
        }
        {
            let (sy, cy, sp, cp) = (sin(self.liso_yaw), cos(self.liso_yaw), sin(self.liso_pitch), cos(self.liso_pitch));
            self.liso_mira = [self.liso_ojo[0] + sy * cp * 10.0, self.liso_ojo[1] + sp * 10.0, self.liso_ojo[2] + cy * cp * 10.0];
        }
        // ChrCam_KeepBehindHead (cámaras que siguen al luchador): el ojo no pasa de un plano perpendicular a la
        // dirección pedida (rot.y) que está delante de la cabeza (nodo 0x30) a altura × 0.15 × (cos(rot.x) + 1) + 10
        // unidades del juego; si lo pasa, se empuja hacia atrás lo que sobra. La mirada conserva su dirección (el juego
        // solo cambia cam->eye; rot va aparte), así que el punto mirado se mueve igual.
        // (con la flag 0xCC el juego no la aplica: keepBehind = 0)
        if seguidora && !e.sostener {
            if let Some(cabeza) = if self.del_rival { anim::nodo_pos_rival(0x30) } else { anim::nodo_pos(0x30) } {
                let cab = local_a_mundo(cabeza, e.pos, e.rumbo);
                let dq = [mira[0] - ojo[0], mira[1] - ojo[1], mira[2] - ojo[2]];
                let hz = crate::sqrt(dq[0] * dq[0] + dq[2] * dq[2]);
                let l = crate::sqrt(hz * hz + dq[1] * dq[1]);
                if hz > 1e-4 && l > 1e-4 {
                    let dir = [dq[0] / hz, 0.0, dq[2] / hz];
                    let margen = h_juego * 0.15 * (hz / l + 1.0) * ESCALA + 10.0 * ESCALA;
                    let w = -(dir[0] * cab[0] + dir[2] * cab[2]) + margen;
                    let d = dir[0] * self.liso_ojo[0] + dir[2] * self.liso_ojo[2] + w;
                    if d > 0.0 {
                        for i in [0, 2] {
                            self.liso_ojo[i] -= dir[i] * d;
                            self.liso_mira[i] -= dir[i] * d;
                        }
                    }
                }
            }
        }
        // BtlCam_TraceStage (btl_cam.c:349, llamada en btl_char_cam_modes.c:532): una esfera de radio 2 (unidades
        // del juego) barre del punto seguido (empezando dos radios por detrás, StgCol_TraceSphere) hacia el ojo
        // suavizado; si toca el escenario, la cámara se dibuja donde toca (cam->pos; cam->eye no cambia). Con un
        // escenario cargado, contra su malla de colisión (`colision::barrer_esfera`, sin los triángulos que la cámara
        // atraviesa); sin él (la llanura de prueba), contra el suelo y = 0. La rotación va aparte, así que la mirada
        // conserva su dirección
        if e.fin || saltar {
            // cam->rot += shakeRot: se queda en la rotación, y la actualización siguiente suaviza desde ahí (el giro de
            // una sacudida se suma al de la anterior). Antes se tiraba en cada paso y la cámara apenas se movía
            let [rp, ry] = self.temblor_rot;
            if rp != 0.0 || ry != 0.0 {
                let d = [self.liso_mira[0] - self.liso_ojo[0], self.liso_mira[1] - self.liso_ojo[1], self.liso_mira[2] - self.liso_ojo[2]];
                let hz = crate::sqrt(d[0] * d[0] + d[2] * d[2]);
                let l = crate::sqrt(hz * hz + d[1] * d[1]);
                self.liso_yaw = ang(self.liso_yaw + ry);
                self.liso_pitch = (self.liso_pitch + rp).clamp(-1.5, 1.5);
                let (yaw, pitch) = (self.liso_yaw, self.liso_pitch);
                self.liso_mira = [self.liso_ojo[0] + sin(yaw) * cos(pitch) * l, self.liso_ojo[1] + sin(pitch) * l,
                    self.liso_ojo[2] + cos(yaw) * cos(pitch) * l];
            }
            self.liso_base = (self.liso_ojo, self.liso_yaw, self.liso_pitch);
        }
        self.ojo = self.liso_ojo;
        self.mira = self.liso_mira;
        let mut frac_choque = 1.0;
        if let Some((choque, f)) = trazar_suelo(objetivo_ritmo, self.ojo) {
            frac_choque = f;
            self.choque = true;
            for i in 0..3 {
                let d = choque[i] - self.ojo[i];
                self.ojo[i] += d;
                self.mira[i] += d;
            }
        }
        // ChrCam_TurnToOpponent (con choque, en los modos fijado y fija): el rumbo de la mirada gira hacia el rival
        // t = curva(1 a 50 unidades del juego de distancia, 0 a 1000) × (1 - fracción del choque)
        if frac_choque < 1.0 && !e.sostener && (self.modo == "lock-on" || self.modo == "fija") {
            let dist = crate::sqrt((e.rival[0] - e.pos[0]) * (e.rival[0] - e.pos[0])
                + (e.rival[2] - e.pos[2]) * (e.rival[2] - e.pos[2])) / ESCALA;
            let u = if dist < 50.0 { 1.0 } else if dist < 1000.0 { 1.0 - (dist - 50.0) / 950.0 } else { 0.0 };
            let u = u * 2.0 - 1.0;
            let t = ((-u * abs(u) + u * 2.0) * 0.5 + 0.5) * (1.0 - frac_choque);
            let d = [self.mira[0] - self.ojo[0], self.mira[1] - self.ojo[1], self.mira[2] - self.ojo[2]];
            let hz = crate::sqrt(d[0] * d[0] + d[2] * d[2]);
            if t > 0.0 && hz > 1e-4 {
                let actual = crate::batalla::atan2(d[0], d[2]);
                let al_rival = crate::batalla::atan2(e.rival[0] - self.ojo[0], e.rival[2] - self.ojo[2]);
                let yaw = actual + ang(al_rival - actual) * t;
                self.mira = [self.ojo[0] + sin(yaw) * hz, self.mira[1], self.ojo[2] + cos(yaw) * hz];
            }
        }
        self.arriba = [0.0, 1.0, 0.0];
        // (BtlCam_TraceStage ya va arriba, en `trazar_suelo`, con la malla del escenario: una sola vez por cuadro)
    }
}

/// BtlCam_TraceStage: la esfera de radio 2 (unidades del juego) barre de `objetivo` (empezando dos radios por detrás,
/// StgCol_TraceSphere) hacia `ojo`; si toca el escenario, devuelve dónde se para el centro y la fracción del camino
/// alargado. Con colisiones de escenario cargadas, contra su malla (`colision::barrer_esfera` con `camara`); si no (la
/// llanura de prueba), contra el suelo y = 0: el centro se para a un radio por encima.
pub fn trazar_suelo(objetivo: [f32; 3], ojo: [f32; 3]) -> Option<([f32; 3], f32)> {
    let r = 2.0 * ESCALA;
    let o = objetivo;
    if crate::colision::activa() {
        let v = [ojo[0] - o[0], ojo[1] - o[1], ojo[2] - o[2]];
        let lv = crate::sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]);
        if !(lv > 1e-6) {
            return None;
        }
        let ini = [o[0] - v[0] / lv * 2.0 * r, o[1] - v[1] / lv * 2.0 * r, o[2] - v[2] / lv * 2.0 * r];
        return crate::colision::barrer_esfera(ini, ojo, r, true).map(|(f, p)| (p, f));
    }
    if !(o[1] >= r && ojo[1] < r) {
        return None;
    }
    let v = [ojo[0] - o[0], ojo[1] - o[1], ojo[2] - o[2]];
    let lv = crate::sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]);
    let t = (o[1] - r) / (o[1] - ojo[1]);
    Some(([o[0] + v[0] * t, r, o[2] + v[2] * t], (2.0 * r + t * lv) / (2.0 * r + lv)))
}

/// Rumbo y cabeceo de la mirada de `ojo` a `mira` (mundo del port: rumbo = atan2(x, z)).
fn rumbo_cabeceo(ojo: [f32; 3], mira: [f32; 3]) -> (f32, f32) {
    let d = [mira[0] - ojo[0], mira[1] - ojo[1], mira[2] - ojo[2]];
    let hz = crate::sqrt(d[0] * d[0] + d[2] * d[2]);
    (crate::batalla::atan2(d[0], d[2]), crate::batalla::atan2(d[1], hz))
}

fn suave_signo(x: f32) -> f32 {
    // a = -a|a| + 2a (la curva del juego sin el cambio de rango)
    -x * abs(x) + x * 2.0
}

/// Coordenadas del modelo (juego, -Y arriba) -> mundo del port: (x, -y, -z) * 0.1, girado por el rumbo y trasladado.
fn local_a_mundo(p: [f32; 3], pos: [f32; 3], rumbo: f32) -> [f32; 3] {
    let (x, y, z) = (p[0] * ESCALA, -p[1] * ESCALA, -p[2] * ESCALA);
    let (s, c) = (sin(rumbo), cos(rumbo));
    [pos[0] + x * c + z * s, pos[1] + y, pos[2] - x * s + z * c]
}
