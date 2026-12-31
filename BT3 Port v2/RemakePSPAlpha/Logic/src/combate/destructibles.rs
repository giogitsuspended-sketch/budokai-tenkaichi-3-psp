//! Objetos rompibles del escenario: estado, rotura y trozos (Docs/escenarios/DESTRUCTIBLES_DISENO.md).
//!
//! Fuente (Source/repo): src/battle/stg_a_b.c (BtlStage_BreakObj, DestroyObj, DamageObj, UpdateObjs, StgPart_Animate),
//! eft_det_b.c (StgCol_FighterBreakObj), btl_char_coll_b.c (BtlColl_UpdateGround: el daño), stg_d.c y sys/rigid.c (los trozos).
//! Datos: assets/e<NN>_esc.bin ("BT3E", Scripts/extraccion/objetos_mapa.py).
//!
//! No es del juego: los trozos rígidos van con una física ligera (decisión del usuario, 24-12-2026). El lanzamiento, el
//! giro, la gravedad, el rozamiento del aire y el reposo son los del original; en vez de 10 subpasos contra todos los
//! triángulos cercanos, un paso por actualización y un rebote contra la altura del suelo. No atraviesan el suelo, pero no
//! chocan con las paredes. Pendiente: la salpicadura en el agua.

use crate::reserva_esc::Trozo;

/// objMask del juego (StgCol_QueryZone) es de 64 bits.
pub const MAX_OBJ: usize = 64;
/// STG_RIGID_MAX: cuerpos a la vez; con la reserva llena el trozo no se ve (StgRigid_Create devuelve -1).
pub const MAX_CUERPOS: usize = 128;
const CABECERA: usize = 64;
/// Un ki blast resta 1 y una técnica 999999 (EftDet_TestStage).
pub const DANO_KI: i32 = 1;
pub const DANO_TECNICA: i32 = 999_999;
/// Bits de StgObj.type.
const ROMPE_LUCHADOR: u32 = 0x100;
const MATERIALES: u32 = 7;
/// STG_OBJ_ITEM: puede esconder la bola de dragón de la historia.
const ESCONDE: u32 = 0x2000_0000;

/// La bola de dragón que falta (BattleRule.unk18: 1 a 7; 0, ninguna) y la encontrada en esta pelea (BattleResult.unk44).
static mut BOLA: (u8, u8) = (0, 0);
/// El último objeto que ha roto un luchador con el cuerpo.
static mut ROTO: Option<usize> = None;

/// BattleSetup_FinishEx, modo 1: la primera bola que le falta a la partida (`bits`: SaveData.unlockFlags), que puede salir en esta pelea.
pub fn esconder_bola(bits: u32) {
    unsafe { BOLA = ((0..7).find(|n| bits >> n & 1 == 0).map_or(0, |n| n + 1), 0) }
}

/// La bola que se ha encontrado (1 a 7), para el resultado; 0, ninguna.
pub fn bola_encontrada() -> u8 {
    unsafe { BOLA.1 }
}

/// Antes de mover al jugador: lo que rompa el otro no cuenta (BtlCharApi_IsInputInjected).
pub fn olvidar_roto() {
    unsafe { ROTO = None }
}

/// BtlStage_DestroyObj, el final: el jugador acaba de romper con el cuerpo un objeto que puede esconder algo; una de cada ocho veces sale la
/// bola. `tirada`: rand(). Los ki blasts y las técnicas no cuentan (llaman con objId -1).
pub fn buscar_bola(tirada: u32) -> bool {
    unsafe {
        let Some(i) = core::mem::take(&mut *(&raw mut ROTO)) else { return false };
        let sale = BOLA.0 != 0 && defs().get(i).is_some_and(|d| d.tipo & ESCONDE != 0) && tirada >> 8 & 7 == 0;
        if sale {
            BOLA = (0, BOLA.0);
        }
        sale
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Def {
    pub hp: i32,
    pub tipo: u32,
    pub padre: i32,
    pub fin: i32,
    /// esfera de la parte entera (m, Y arriba)
    pub c: [f32; 3],
    pub r: f32,
    pub trozo0: u32,
    pub trozos: u32,
    pub con_parte: u32,
    _p: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Pieza {
    pub radio: f32,
    /// metros de un vértice de 32768
    pub escala: f32,
    pub clave0: u32,
    pub claves: u32,
    pub lote0: u32,
    pub lotes: u32,
    pub ultimo: u32,
    pub rigido: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Clave {
    pub p: [f32; 3],
    pub cuadro: f32,
    /// giros X, Y, Z del juego (radianes)
    pub r: [f32; 3],
    _p: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LoteTrozo {
    pub entrada: u32,
    pub v0: u32,
    pub n: u32,
    pub uv_escala: [f32; 2],
    pub uv_desp: [f32; 2],
    _p: u32,
}

/// Posición (m) y ejes (filas) de un trozo en coordenadas del port.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub p: [f32; 3],
    pub m: [[f32; 3]; 3],
}

/// Un trozo rígido, en las unidades del juego (x 10) pero con los ejes del port (Y arriba).
#[derive(Clone, Copy)]
struct Cuerpo {
    /// número del trozo; -1 libre
    trozo: i32,
    p: [f32; 3],
    v: [f32; 3],
    w: [f32; 3],
    m: [[f32; 3]; 3],
    r: f32,
    /// altura del suelo debajo y dónde se miró
    suelo: f32,
    mirado: [f32; 2],
    quieto: bool,
}
const IDENT: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
const LIBRE: Cuerpo = Cuerpo { trozo: -1, p: [0.0; 3], v: [0.0; 3], w: [0.0; 3], m: IDENT, r: 0.0, suelo: 0.0,
    mirado: [f32::MAX; 2], quieto: false };

/// Lo que pasó en una rotura, para el temblor, el mando y el polvo (lo recoge el bucle principal).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Suceso {
    /// BtlCharApi_ShakeCamsNear / RumbleNear: centro (m), cerca y lejos (m), fuerza y segundos.
    Temblor { p: [f32; 3], cerca: f32, lejos: f32, fuerza: f32, tiempo: f32 },
    /// BtlCharApi_PlaySoundAt(pos, 1, 8): el sonido de rotura, uno por golpe aunque caigan varios objetos.
    Sonido { p: [f32; 3], cerca: f32, lejos: f32 },
    /// EftGndDust_SpawnDebris: posición (m) y brillo.
    Polvo { p: [f32; 3], brillo: f32 },
}
const MAX_SUCESOS: usize = 64;

#[derive(Clone, Copy)]
struct Estado {
    hp: i32,
    cayendo: bool,
    cuadro: i32,
    /// StgObj.hitPos: el empujón de los trozos (unidades del juego, ejes del port)
    golpe: [f32; 3],
}
const ENTERO: Estado = Estado { hp: 0, cayendo: false, cuadro: 0, golpe: [0.0; 3] };

static mut DATOS: Trozo = Trozo::VACIO;
static mut N: usize = 0;
static mut EST: [Estado; MAX_OBJ] = [ENTERO; MAX_OBJ];
static mut ROTOS: u64 = 0;
static mut CUERPOS: [Cuerpo; MAX_CUERPOS] = [LIBRE; MAX_CUERPOS];
static mut SUCESOS: [Option<Suceso>; MAX_SUCESOS] = [None; MAX_SUCESOS];
static mut NSUC: usize = 0;
static mut AZAR: u32 = 0x2F6B_1D35;

fn rd(b: &[u8], o: usize) -> usize {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as usize
}

fn tabla<T>(o: usize, n: usize) -> &'static [T] {
    unsafe {
        let b = crate::reserva_esc::ver(&raw const DATOS);
        if b.len() < CABECERA {
            return &[];
        }
        core::slice::from_raw_parts(b.as_ptr().add(rd(b, o)) as *const T, rd(b, n))
    }
}
pub fn defs() -> &'static [Def] { tabla(28, 8) }
pub fn piezas() -> &'static [Pieza] { tabla(32, 12) }
fn claves() -> &'static [Clave] { tabla(36, 16) }
pub fn lotes() -> &'static [LoteTrozo] { tabla(40, 20) }
/// Los vértices de los trozos, de 16 bytes (terreno_seguido::V16).
pub fn vertices() -> *const u8 {
    unsafe {
        let b = crate::reserva_esc::ver(&raw const DATOS);
        b.as_ptr().add(rd(b, 44))
    }
}

/// Bit i: el objeto i está roto.
pub fn rotos() -> u64 {
    unsafe { ROTOS }
}

/// Cabecera válida y todo dentro del archivo.
fn valido(b: &[u8]) -> bool {
    if b.len() < CABECERA || &b[0..4] != b"BT3E" || rd(b, 4) != 1 || rd(b, 8) > MAX_OBJ {
        return false;
    }
    let cabe = |o: usize, n: usize, tam: usize| {
        let (o, n) = (rd(b, o), rd(b, n));
        o % 4 == 0 && n.checked_mul(tam).and_then(|x| x.checked_add(o)).is_some_and(|x| x <= b.len())
    };
    cabe(28, 8, 48) && cabe(32, 12, 32) && cabe(36, 16, 32) && cabe(40, 20, 32) && cabe(44, 24, 16)
}

/// Lo leído en DATOS: comprueba que cada índice cae dentro y deja todo entero. Falso: sin objetos.
unsafe fn poner(largo: usize) -> bool {
    unsafe {
        let b = crate::reserva_esc::ver(&raw const DATOS);
        let bien = |de: u32, n: u32, tot: usize| (de as usize).checked_add(n as usize).is_some_and(|x| x <= tot);
        let ok = valido(&b[..largo.min(b.len())]) && {
            let (np, nc, nl, nv) = (piezas().len(), claves().len(), lotes().len(), rd(b, 24));
            defs().iter().all(|d| bien(d.trozo0, d.trozos, np) && d.c.iter().all(|x| x.is_finite()))
                && piezas().iter().all(|p| p.claves > 0 && bien(p.clave0, p.claves, nc) && bien(p.lote0, p.lotes, nl))
                && lotes().iter().all(|l| bien(l.v0, l.n, nv))
        };
        if !ok {
            quitar();
            return false;
        }
        N = defs().len();
        reiniciar();
        true
    }
}

pub fn quitar() {
    unsafe {
        *(&raw mut DATOS) = Trozo::VACIO;
        (N, ROTOS, NSUC) = (0, 0, 0);
        (*(&raw mut CUERPOS)).fill(LIBRE);
    }
}

#[cfg(target_os = "psp")]
fn ruta(esc: u8) -> [u8; 40] {
    let mut r = [0u8; 40];
    for (o, &b) in r.iter_mut().zip(b"assets/e".iter().chain(&[b'0' + esc / 10, b'0' + esc % 10]).chain(b"_esc.bin")) {
        *o = b;
    }
    r
}

/// Lo que pide a reserva_esc::reservar (0 sin archivo).
#[cfg(target_os = "psp")]
pub unsafe fn bytes(esc: u8) -> usize {
    match unsafe { crate::reserva_esc::tam_archivo(&ruta(esc)) } {
        0 => 0,
        n => crate::reserva_esc::medida(n),
    }
}

#[cfg(target_os = "psp")]
pub unsafe fn cargar(esc: u8) -> bool {
    use psp::sys;
    unsafe {
        quitar();
        let r = ruta(esc);
        let n = crate::reserva_esc::tam_archivo(&r);
        if n == 0 || !crate::reserva_esc::tomar_en(crate::reserva_esc::Parte::Fijo, &raw mut DATOS, n) {
            return false;
        }
        let b = crate::reserva_esc::ver(&raw const DATOS);
        let fd = crate::mods::abrir(r.as_ptr(), sys::IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            quitar();
            return false;
        }
        let l = sys::sceIoRead(fd, b.as_mut_ptr() as *mut core::ffi::c_void, n as u32);
        sys::sceIoClose(fd);
        // el GE lee los vértices por DMA
        sys::sceKernelDcacheWritebackRange(b.as_ptr() as *const core::ffi::c_void, n as u32);
        poner(l.max(0) as usize)
    }
}

/// Lo mismo desde memoria (simulador).
#[cfg(not(target_os = "psp"))]
pub fn cargar_de(bytes: &[u8]) -> bool {
    unsafe {
        quitar();
        let m: &'static mut [u128] = Box::leak(vec![0u128; bytes.len() / 16 + 1].into_boxed_slice());
        let b = core::slice::from_raw_parts_mut(m.as_mut_ptr() as *mut u8, m.len() * 16);
        b[..bytes.len()].copy_from_slice(bytes);
        *(&raw mut DATOS) = Trozo::de(b);
        poner(bytes.len())
    }
}

/// BtlStage_ResetObjs(0): todos enteros, al empezar un combate.
pub fn reiniciar() {
    unsafe {
        let e = &mut *(&raw mut EST);
        for (i, d) in defs().iter().enumerate() {
            e[i] = Estado { hp: d.hp, ..ENTERO };
        }
        (ROTOS, NSUC) = (0, 0);
        (*(&raw mut CUERPOS)).fill(LIBRE);
    }
}

/// La semilla de los trozos (Rand_Init): una repetición empieza con la misma.
pub fn sembrar(s: u32) {
    unsafe { AZAR = s | 1 }
}

fn azar() -> u32 {
    unsafe {
        AZAR ^= AZAR << 13;
        AZAR ^= AZAR >> 17;
        AZAR ^= AZAR << 5;
        AZAR
    }
}
/// Rand_FloatRange(0, 1)
fn azar1() -> f32 {
    (azar() >> 8) as f32 / 16_777_216.0
}

fn suceso(s: Suceso) {
    unsafe {
        if NSUC < MAX_SUCESOS {
            (*(&raw mut SUCESOS))[NSUC] = Some(s);
            NSUC += 1;
        }
    }
}

/// Lo ocurrido desde la última vez.
pub fn tomar_sucesos(mut f: impl FnMut(Suceso)) {
    unsafe {
        for s in (&mut *(&raw mut SUCESOS))[..NSUC].iter_mut() {
            if let Some(s) = s.take() {
                f(s);
            }
        }
        NSUC = 0;
    }
}

/// BtlStage_DestroyObj: rompe el objeto y los que lo tienen de padre, con el sonido donde cayó el último. `golpe` en
/// unidades del juego (ejes del port). Falso si ya estaba roto.
pub fn romper(i: usize, golpe: [f32; 3]) -> bool {
    let mut ultimo = None;
    let r = romper_rama(i, golpe, &mut ultimo);
    if let Some((p, radio)) = ultimo {
        suceso(Suceso::Sonido { p, cerca: radio + 20.0, lejos: radio + 150.0 });
    }
    r
}

/// BtlStage_BreakObj; `ultimo` = StgBreakInfo.pos y radius.
fn romper_rama(i: usize, golpe: [f32; 3], ultimo: &mut Option<([f32; 3], f32)>) -> bool {
    unsafe {
        if i >= N || ROTOS >> i & 1 != 0 {
            return false;
        }
        let d = &defs()[i];
        ROTOS |= 1 << i;
        (*(&raw mut EST))[i] = Estado { hp: 0, cayendo: true, cuadro: 0, golpe };
        if d.con_parte != 0 {
            *ultimo = Some((d.c, d.r));
            // el pequeño gana al mediano y este al grande: el original los prueba en ese orden y se queda el último
            let t = if d.tipo & 0x10 != 0 { Some((1.0, 0.3, 10.0)) }
                else if d.tipo & 0x20 != 0 { Some((2.0, 0.5, 10.0)) }
                else if d.tipo & 0x40 != 0 { Some((3.0, 0.7, 30.0)) }
                else { None };
            if let Some((fuerza, tiempo, cerca)) = t {
                suceso(Suceso::Temblor { p: d.c, cerca: cerca + d.r, lejos: 150.0 + d.r, fuerza, tiempo });
            }
        }
        for (k, h) in defs().iter().enumerate() {
            if h.padre == i as i32 {
                romper_rama(k, golpe, ultimo);
            }
        }
        true
    }
}

/// BtlStage_DamageObj + BtlStage_DestroyObj: quita `dano` y lo rompe si se queda sin resistencia. Cierto si se rompió.
pub fn golpear(i: usize, dano: i32, golpe: [f32; 3]) -> bool {
    unsafe {
        if i >= N || ROTOS >> i & 1 != 0 {
            return false;
        }
        let e = &mut (*(&raw mut EST))[i];
        e.hp = e.hp.saturating_sub(dano);
        e.hp <= 0 && romper(i, golpe)
    }
}

/// StgCol_FighterBreakObj con lo que tocó la esfera de un luchador (`tocados`: un bit por objeto entero, uno por subpaso del barrido: se
/// rompen todos). `rapido` = BtlCharApi_TestStageBreakA (flag 9: dash rápido), `lanzado` = BtlCharApi_TestStageBreakB (flag 0xA: sale
/// despedido); `avance` = lo que se movió en esta actualización (m). None: no rompió nada; Some(daño): lo que pierde el
/// luchador (BtlColl_UpdateGround: solo despedido).
pub fn luchador(tocados: u64, rapido: bool, lanzado: bool, avance: [f32; 3]) -> Option<i32> {
    let mut m = tocados & rompibles(rapido, lanzado);
    let mut r = None;
    let mut tipos = 0;
    while m != 0 {
        let i = m.trailing_zeros() as usize;
        m &= m - 1;
        if !romper(i, avance.map(|x| x * 10.0)) {
            continue; // cayó con otro
        }
        unsafe { ROTO = Some(i) };
        // los flags de daño se juntan en hitFlags: cada uno cuenta una vez
        tipos |= defs()[i].tipo;
        let d = [(0x800, 200), (0x2000, 600), (0x1000, 1000)].iter().filter(|x| tipos & x.0 != 0).map(|x| x.1).sum();
        r = Some(if lanzado { d } else { 0 });
    }
    r
}

/// Los objetos enteros que rompería un luchador al tocarlos (un bit cada uno), como en `luchador`.
pub fn rompibles(rapido: bool, lanzado: bool) -> u64 {
    if !rapido && !lanzado {
        return 0;
    }
    let m = defs().iter().take(MAX_OBJ).enumerate().filter(|(_, d)| !rapido || d.tipo & ROMPE_LUCHADOR != 0).fold(0u64, |m, (i, _)| m | 1 << i);
    m & !rotos()
}

/// El objeto `i` y los que se rompen con él (BtlStage_BreakObj), un bit cada uno.
pub fn rama(i: usize) -> u64 {
    let mut m = 1u64 << (i & 63);
    loop {
        let mas = defs().iter().take(MAX_OBJ).enumerate().filter(|(_, d)| d.padre >= 0 && m >> (d.padre as u32 & 63) & 1 != 0).fold(m, |m, (k, _)| m | 1 << k);
        if mas == m {
            return m;
        }
        m = mas;
    }
}

/// El objeto entero más cercano a `p` (m), para la clave `rompe` de pruebas.txt.
pub fn cercano(p: [f32; 3]) -> Option<usize> {
    let d = |i: usize| {
        let c = defs()[i].c;
        punto([c[0] - p[0], 0.0, c[2] - p[2]], [c[0] - p[0], 0.0, c[2] - p[2]])
    };
    (0..defs().len()).filter(|&i| rotos() >> i & 1 == 0 && defs()[i].con_parte != 0).min_by(|&a, &b| d(a).total_cmp(&d(b)))
}

fn cruz(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn punto(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn norm(a: [f32; 3]) -> [f32; 3] {
    let l = crate::sqrt(punto(a, a));
    if l > 1e-9 { a.map(|x| x / l) } else { [0.0, 1.0, 0.0] }
}

/// Giro X, luego Y, luego Z (StgVu_RotateX / Y / Z, vector fila) del juego, pasado a los ejes del port (Y y Z al revés).
fn giro(r: [f32; 3]) -> [[f32; 3]; 3] {
    let (sx, cx) = (crate::batalla::sin(r[0]), crate::batalla::cos(r[0]));
    let (sy, cy) = (crate::batalla::sin(r[1]), crate::batalla::cos(r[1]));
    let (sz, cz) = (crate::batalla::sin(r[2]), crate::batalla::cos(r[2]));
    // filas = imagen de cada eje: v Rx Ry Rz
    let pasar = |v: [f32; 3]| {
        let v = [v[0], v[1] * cx - v[2] * sx, v[1] * sx + v[2] * cx];
        let v = [v[0] * cy + v[2] * sy, v[1], -v[0] * sy + v[2] * cy];
        [v[0] * cz - v[1] * sz, v[0] * sz + v[1] * cz, v[2]]
    };
    let s = [1.0, -1.0, -1.0];
    core::array::from_fn(|i| {
        let f = pasar(IDENT[i]);
        core::array::from_fn(|j| f[j] * s[i] * s[j])
    })
}

/// StgPart_Animate: la pose de un trozo en el cuadro `f` de sus claves.
fn animar(p: &Pieza, f: f32) -> Pose {
    let ks = &claves()[p.clave0 as usize..p.clave0 as usize + p.claves as usize];
    let fin = &ks[ks.len() - 1];
    if p.ultimo as f32 <= f || ks.len() == 1 {
        return Pose { p: fin.p, m: giro(fin.r) };
    }
    let i = ks.iter().position(|k| f < k.cuadro).unwrap_or(ks.len() - 1).max(1);
    let (a, b) = (&ks[i - 1], &ks[i]);
    let d = b.cuadro - a.cuadro;
    let t = if d > 0.0 { ((f - a.cuadro) / d).clamp(0.0, 1.0) } else { 1.0 };
    let m = |x: [f32; 3], y: [f32; 3]| core::array::from_fn(|k| x[k] + (y[k] - x[k]) * t);
    Pose { p: m(a.p, b.p), m: giro(m(a.r, b.r)) }
}

/// Segundos de una actualización: 10 subpasos de STG_RIGID_DT.
const H: f32 = 0.166_766_64;
/// Rozamiento del aire en 10 subpasos: (1 - 0.0015)^10.
const AIRE: f32 = 0.985_100_6;
const G: f32 = 9.8;
/// Rebote contra el suelo: el muelle de Rigid_AddContact (147 por unidad de masa) con su amortiguador (0.75 x 19.6) es un
/// oscilador de factor 0.606; al separarse conserva este tanto de la velocidad con la que llegó.
const REBOTE: f32 = 0.12;
/// Rigid_AddContact: el rozamiento es 0.9 del empuje del suelo.
const ROCE: f32 = 0.9;

/// StgRigid_Launch: el empujón en horizontal (acortado si pasa de 1200 al cuadrado), hacia arriba según el material, cada
/// componente aumentada al azar, y un giro al azar.
fn lanzar(trozo: usize, pose: &Pose, radio: f32, golpe: [f32; 3], material: u32) {
    unsafe {
        let Some(c) = (*(&raw mut CUERPOS)).iter_mut().find(|c| c.trozo < 0) else { return };
        let mut v = [golpe[0], 0.0, golpe[2]];
        let d = punto(v, v);
        if d > 1200.0 {
            v = v.map(|x| x * 1200.0 / d);
        }
        let arriba = [10.0, 17.0, 21.0][material as usize];
        v[1] = arriba * 0.5 * azar1() + arriba * 0.5;
        let mut w = [azar1() * 0.3, 0.0, azar1() * 0.25]; // Rigid_SetVelocity deja sin giro el eje vertical
        for x in w.iter_mut() {
            if azar() & 0x100 != 0 {
                *x = -*x;
            }
        }
        for x in v.iter_mut() {
            if azar() & 0x100 != 0 {
                *x += *x * azar1();
            }
        }
        *c = Cuerpo { trozo: trozo as i32, p: pose.p.map(|x| x * 10.0), v, w, m: IDENT, r: radio * 10.0, ..LIBRE };
    }
}

/// Una actualización de un trozo rígido (StgRigid_Update, versión ligera: ver la cabecera).
fn mover(c: &mut Cuerpo) {
    if c.quieto {
        return;
    }
    let antes = c.p;
    c.v = c.v.map(|x| x * AIRE);
    c.w = c.w.map(|x| x * AIRE);
    for k in 0..3 {
        c.p[k] += c.v[k] * H;
    }
    c.p[1] -= 0.5 * G * H * H;
    c.v[1] -= G * H;
    // StgRigid_ClampToStage
    if let Some((radio, _)) = crate::colision::limites() {
        let lim = (radio - 10.0) * 10.0;
        let d = crate::sqrt(c.p[0] * c.p[0] + c.p[2] * c.p[2]) + c.r;
        if d > lim && lim > 0.0 {
            c.p[0] *= lim / d;
            c.p[2] *= lim / d;
            c.w = c.w.map(|x| x * 0.5);
        }
    }
    // el suelo se vuelve a mirar al moverse medio metro; a más de dos metros sobre el último, cada dos (un edificio suelta 75 trozos a la vez)
    let cada = if c.p[1] - c.r > c.suelo + 20.0 { 20.0 } else { 5.0 };
    if (c.p[0] - c.mirado[0]).abs() + (c.p[2] - c.mirado[1]).abs() > cada {
        c.mirado = [c.p[0], c.p[2]];
        let alto = antes[1].max(c.p[1]) * 0.1 + 0.5;
        c.suelo = crate::colision::suelo(c.p[0] * 0.1, c.p[2] * 0.1, alto).map_or(f32::MIN, |s| s.0 * 10.0);
    }
    if c.p[1] - c.r <= c.suelo {
        c.p[1] = c.suelo + c.r;
        let baja = -c.v[1];
        let mut empuje = 0.0;
        if baja > 0.0 {
            c.v[1] = if baja > 2.0 * G * H { baja * REBOTE } else { 0.0 };
            empuje = baja + c.v[1];
        }
        // rozamiento de Coulomb en el punto de apoyo: frena el avance y hace rodar
        let l = crate::sqrt(c.v[0] * c.v[0] + c.v[2] * c.v[2]);
        if l > 1e-4 {
            let f = (ROCE * empuje).min(l);
            let u = [c.v[0] / l, 0.0, c.v[2] / l];
            c.v[0] -= u[0] * f;
            c.v[2] -= u[2] * f;
            // inercia 2/5 m r² x 20 (Rigid_Init): dw = r x F / (8 m r²)
            let k = f / (8.0 * c.r.max(0.1));
            c.w[0] += u[2] * k;
            c.w[2] -= u[0] * k;
        }
        // Rigid_CheckRest: los giros lentos se apagan
        c.w = c.w.map(|x| if x.abs() < 0.25 { x * 0.7 } else { x * 0.95 });
    }
    // Rigid_Step: giro de primer orden y vuelta a ejes ortonormales
    let a = c.w.map(|x| x * H);
    let mut m = c.m.map(|f| {
        let d = cruz(a, f);
        [f[0] + d[0], f[1] + d[1], f[2] + d[2]]
    });
    m[2] = norm(m[2]);
    m[0] = norm(cruz(m[1], m[2]));
    m[1] = cruz(m[2], m[0]);
    c.m = m;
    let d = [c.p[0] - antes[0], c.p[1] - antes[1], c.p[2] - antes[2]];
    c.quieto = punto(d, d) <= 0.015 * 0.015 && c.w.iter().map(|x| x.abs()).sum::<f32>() < 0.2;
}

/// BtlStage_UpdateObjs y StgRigid_Update: una actualización de 30 Hz, sin la pausa.
pub fn paso() {
    unsafe {
        let est = &mut *(&raw mut EST);
        let cu = &mut *(&raw mut CUERPOS);
        for (i, d) in defs().iter().enumerate().take(N) {
            let e = &mut est[i];
            if !e.cayendo {
                continue;
            }
            let primera = e.cuadro == 0;
            e.cuadro += 2;
            let suyos = d.trozo0 as usize..(d.trozo0 + d.trozos) as usize;
            if e.cuadro >= d.fin {
                e.cayendo = false;
                e.cuadro = 0;
                cu.iter_mut().filter(|c| c.trozo >= 0 && suyos.contains(&(c.trozo as usize))).for_each(|c| *c = LIBRE);
                continue;
            }
            if primera {
                // StgObj_GetMaterial / StgObj_GetDust
                let material = if d.tipo & 1 != 0 { 0 } else if d.tipo & 2 != 0 { 1 } else if d.tipo & 4 != 0 { 2 } else { 0 };
                let brillo = if d.tipo & 0x200 != 0 { 0.7 } else { 1.0 };
                for (j, k) in suyos.enumerate() {
                    let p = &piezas()[k];
                    let pose = animar(p, 0.0);
                    if p.rigido != 0 {
                        lanzar(k, &pose, p.radio, e.golpe, material);
                    }
                    if d.tipo & MATERIALES != 0 && j & 3 == 0 {
                        suceso(Suceso::Polvo { p: pose.p, brillo });
                    }
                }
            }
        }
        cu.iter_mut().filter(|c| c.trozo >= 0).for_each(mover);
    }
}

/// Los trozos que se ven: número, pose y alfa 0..1 (StgModel_FadeDebris: se apaga en los últimos 30 cuadros y cerca de
/// la cámara, a menos de 10 m). `ojo` en metros.
pub fn visibles(ojo: [f32; 3], mut f: impl FnMut(usize, &Pose, f32)) {
    unsafe {
        let est = &*(&raw const EST);
        for (i, d) in defs().iter().enumerate().take(N) {
            let e = &est[i];
            if !e.cayendo || e.cuadro == 0 {
                continue;
            }
            let edad = ((d.fin - e.cuadro) as f32 / 30.0).clamp(0.0, 1.0);
            if edad <= 0.0 {
                continue; // ya se han apagado: ni su pose
            }
            for k in d.trozo0 as usize..(d.trozo0 + d.trozos) as usize {
                let p = &piezas()[k];
                let pose = if p.rigido != 0 {
                    let Some(c) = (*(&raw const CUERPOS)).iter().find(|c| c.trozo == k as i32) else { continue };
                    Pose { p: c.p.map(|x| x * 0.1), m: c.m }
                } else {
                    animar(p, e.cuadro as f32)
                };
                let v = [ojo[0] - pose.p[0], ojo[1] - pose.p[1], ojo[2] - pose.p[2]];
                let cerca = ((crate::sqrt(punto(v, v)) * 10.0 - 75.0) / 25.0).clamp(0.0, 1.0);
                let alfa = edad * cerca;
                if alfa > 0.0 {
                    f(k, &pose, alfa);
                }
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod pruebas {
    use super::*;

    /// Un BT3E de prueba: por objeto (resistencia, tipo, padre, trozos rígidos, con claves).
    pub(crate) fn bt3e(objs: &[(i32, u32, i32, usize, usize)]) -> Vec<u8> {
        let (mut o, mut t, mut c) = (Vec::new(), Vec::new(), Vec::new());
        let (mut nt, mut nc) = (0u32, 0u32);
        let u = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&x.to_le_bytes());
        let f = |v: &mut Vec<u8>, x: f32| v.extend_from_slice(&x.to_le_bytes());
        for (i, &(hp, tipo, padre, rig, cla)) in objs.iter().enumerate() {
            for x in [hp as u32, tipo, padre as u32, 0x94] { u(&mut o, x); }
            for x in [i as f32 * 2.0, 1.0, 0.0, 1.0] { f(&mut o, x); }
            for x in [nt, (rig + cla) as u32, 1, 0] { u(&mut o, x); }
            for k in 0..rig + cla {
                let n = if k < rig { 1 } else { 2 };
                f(&mut t, 0.2);
                f(&mut t, 1.0);
                for x in [nc, n, 0, 0, if n == 2 { 100 } else { 0 }, (n == 1) as u32] { u(&mut t, x); }
                for j in 0..n {
                    for x in [i as f32 * 2.0, 3.0 - 3.0 * j as f32, 0.0, 100.0 * j as f32, 0.0, 0.0, 0.0] { f(&mut c, x); }
                    u(&mut c, 0);
                }
                nt += 1;
                nc += n;
            }
        }
        let mut b = b"BT3E".to_vec();
        let (oo, ot) = (64u32, 64 + o.len() as u32);
        let oc = ot + t.len() as u32;
        let ol = oc + c.len() as u32;
        for x in [1, objs.len() as u32, nt, nc, 0, 0, oo, ot, oc, ol, ol] { u(&mut b, x); }
        b.resize(64, 0);
        b.extend(o);
        b.extend(t);
        b.extend(c);
        b
    }

    #[test]
    fn el_ki_gasta_la_resistencia_y_la_tecnica_rompe_de_golpe() {
        let _c = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        assert!(cargar_de(&bt3e(&[(3, 0x121, -1, 2, 0), (20, 0x100, -1, 0, 0)])));
        assert!(!golpear(0, DANO_KI, [0.0; 3]));
        assert!(!golpear(0, DANO_KI, [0.0; 3]));
        assert_eq!(rotos(), 0);
        assert!(golpear(0, DANO_KI, [0.0; 3]));
        assert_eq!(rotos(), 1);
        assert!(!golpear(0, DANO_KI, [0.0; 3]));
        assert!(golpear(1, DANO_TECNICA, [0.0; 3]));
        let mut t = Vec::new();
        tomar_sucesos(|s| t.push(s));
        assert!(matches!(t[..], [Suceso::Temblor { fuerza: 2.0, tiempo: 0.5, .. }, Suceso::Sonido { cerca: 21.0, lejos: 151.0, .. },
            Suceso::Sonido { .. }]));
        reiniciar();
        assert_eq!(rotos(), 0);
        quitar();
    }

    #[test]
    fn romper_un_padre_rompe_a_sus_hijos() {
        let _c = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        assert!(cargar_de(&bt3e(&[(5, 0, -1, 0, 0), (5, 0, 0, 0, 0), (5, 0, 1, 0, 0), (5, 0, -1, 0, 0)])));
        assert!(romper(0, [0.0; 3]));
        assert_eq!(rotos(), 0b0111);
        let mut n = 0;
        tomar_sucesos(|s| n += matches!(s, Suceso::Sonido { .. }) as i32);
        assert_eq!(n, 1, "un sonido por golpe");
        quitar();
    }

    #[test]
    fn el_luchador_solo_rompe_en_dash_rapido_o_despedido() {
        let _c = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        let b = bt3e(&[(5, 0x100 | 0x800, -1, 0, 0), (5, 0x1000, -1, 0, 0)]);
        assert!(cargar_de(&b));
        assert_eq!(luchador(1, false, false, [0.0; 3]), None); // andando
        assert_eq!(luchador(0b10, true, false, [0.0; 3]), None); // sin 0x100, un dash no lo rompe
        assert_eq!(luchador(1, true, false, [0.0; 3]), Some(0)); // en dash no se hace daño
        assert_eq!(luchador(0b10, false, true, [0.0; 3]), Some(1000));
        reiniciar();
        assert_eq!(luchador(1, false, true, [0.0; 3]), Some(200));
        quitar();
    }

    #[test]
    fn los_trozos_vuelan_y_desaparecen() {
        let _c = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        assert!(cargar_de(&bt3e(&[(1, 0x101, -1, 3, 1)])));
        romper(0, [20.0, 0.0, 0.0]);
        paso();
        let lejos = [0.0, 0.0, 100.0];
        let n = |x: &mut Vec<Pose>| visibles(lejos, |_, p, _| x.push(*p));
        let (mut a, mut b) = (Vec::new(), Vec::new());
        n(&mut a);
        assert_eq!(a.len(), 4);
        for _ in 0..5 {
            paso();
        }
        n(&mut b);
        assert!(b[0].p[0] > a[0].p[0] + 0.5, "no avanza con el golpe");
        assert!(b[3].p[1] < a[3].p[1], "el de claves no baja");
        for f in b.iter().flat_map(|p| p.m.iter()) {
            assert!((punto(*f, *f) - 1.0).abs() < 1e-3);
        }
        for _ in 0..80 {
            paso();
        }
        b.clear();
        n(&mut b);
        assert!(b.is_empty());
        assert!(unsafe { (*(&raw const CUERPOS)).iter().all(|c| c.trozo < 0) });
        quitar();
    }

    /// Los archivos de verdad (si están exportados): todos cargan y al romperlo todo no sale ningún número malo.
    #[test]
    fn los_escenarios_exportados_cargan() {
        let _c = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::colision::quitar();
        for e in 0..35 {
            let r = format!("{}/../../../BT3Assets/psp/assets/e{e:02}_esc.bin", env!("CARGO_MANIFEST_DIR"));
            let Ok(b) = std::fs::read(&r) else { continue };
            assert!(cargar_de(&b), "e{e:02}");
            for i in 0..defs().len() {
                golpear(i, DANO_TECNICA, [30.0, 0.0, 5.0]);
            }
            for _ in 0..20 {
                paso();
            }
            visibles([0.0, 50.0, 0.0], |_, p, a| assert!(a.is_finite() && p.p.iter().chain(p.m.iter().flatten()).all(|x| x.is_finite())));
        }
        quitar();
    }

    #[test]
    fn un_archivo_roto_no_se_carga() {
        let _c = crate::colision::pruebas::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        let b = bt3e(&[(1, 0x101, -1, 3, 1)]);
        assert!(!cargar_de(&b[..40]));
        assert!(!cargar_de(&b[..b.len() - 40]));
        let mut m = b.clone();
        m[64 + 32] = 200; // primer trozo fuera de la tabla
        assert!(!cargar_de(&m));
        assert!(defs().is_empty() && !golpear(0, 1, [0.0; 3]));
    }
}
