//! Colisiones del escenario con la malla de colisión del juego (Docs/escenarios/COLISIONES_DISENO.md).
//!
//! Datos: `assets/e<NN>_col.bin` ("BT3C", `Scripts/extraccion/export_psp_colision.py`): los triángulos sólidos del
//! juego en coordenadas del port (m, Y arriba), recortados a radio + 10 m, con su plano, y una rejilla de celdas en
//! (x, z) que lista los triángulos de cada una (la rejilla no es del juego: el juego usa un árbol de cajas por zona;
//! las consultas prueban los mismos triángulos que podrían tocarse).
//!
//! Consultas (las del juego; modelo de referencia en `Scripts/extraccion/colision_ref.py`):
//! - `suelo`: StgGround_Probe / StgGround_TestTri (eft_det_a.c:1374): bajo (x, z), de los triángulos sólidos que
//!   miran hacia arriba, el más alto por debajo de `y_desde`.
//! - `mover_esfera`: StgCol_UpdateFighter / StgCol_SplitStep / StgCol_PushCb / StgCol_PushSphere (eft_det_b.c:240..
//!   367): pasos de radio / 2 como mucho; tras cada paso, cada triángulo sólido que toca la esfera la empuja hasta
//!   dejar su punto más cercano en la superficie.
//! - `barrer_esfera`: ColSweep_TestTri (col_b.c:107): solo caras de frente (dir . n < -0.001); cara si el centro está
//!   a más de un radio delante, esquinas y aristas; el primer contacto. Lo usan la cámara (BtlCam_TraceStage,
//!   btl_cam.c:349) y los blasts (EftDet_TestStage, eft_det_a.c:1246).
//! No es del juego: el orden de los triángulos (el de la rejilla), las aristas resueltas como cilindro en 3D y, si
//! el centro cae justo en el punto de contacto, el empuje por la normal (el juego dividiría por 0).
//!
//! Sin archivo (o menú «Colisiones: No», `USAR`) `activa()` es falso y quien llama sigue como sin colisiones.

/// Con las mallas de los objetos rompibles, el mayor es e03: 528 020 bytes. Igual en Scripts/extraccion/limites_psp.py.
const TAM: usize = 768 * 1024;
/// Triángulos como mucho (el peor escenario exportado, e03, tiene 12 350).
pub const MAX_TRI: usize = 16384;
const NO_SOLIDO: u32 = 0x0800_0000;
/// Los que la cámara atraviesa: StgCol_SweepCb (eft_det_b.c:163) salta 0x04000000, 0x40 y 0x20. Los 0x20 (casi mil en el
/// escenario 0) se quedaban con la cámara delante de ellos.
const NO_CAMARA: u32 = 0x0400_0060;
const CABECERA: usize = 64;

/// Datos del e<NN>_col.bin: un trozo de la reserva del escenario (graficos/reserva_esc.rs; antes un static de TAM).
static mut COL: crate::reserva_esc::Trozo = crate::reserva_esc::Trozo::VACIO;

#[repr(C)]
#[derive(Clone, Copy)]
struct Tri {
    v: [u16; 3],
    /// 0 = siempre; 1 + 2 x objeto rompible = solo mientras está entero; 2 + 2 x objeto = solo roto (StgColRec)
    dueno: u16,
    flags: u32,
    n: [f32; 3],
    d: f32,
    ymin: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Celda {
    primero: u32,
    n: u16,
    _p: u16,
}

#[derive(Clone, Copy)]
struct Info {
    ok: bool,
    nt: usize,
    cx: i32,
    cz: i32,
    celda: f32,
    ox: f32,
    oz: f32,
    radio: f32,
    techo: f32,
    ov: usize,
    ot: usize,
    oc: usize,
    oi: usize,
    ni: usize,
}

static mut INFO: Info =
    Info { ok: false, nt: 0, cx: 0, cz: 0, celda: 1.0, ox: 0.0, oz: 0.0, radio: 0.0, techo: 0.0, ov: 0, ot: 0, oc: 0,
           oi: 0, ni: 0 };
/// Marca por consulta de cada triángulo (cada consulta prueba un triángulo una vez aunque esté en varias celdas).
static mut MARCA: [u16; MAX_TRI] = [0; MAX_TRI];
static mut SELLO: u16 = 0;
/// StgColResult.objMask: los objetos rompibles enteros que tocó `mover_esfera` desde el último `tomar_tocados`.
static mut TOCADOS: u64 = 0;
/// Los que rompe el luchador que se mueve (`destructibles::rompibles`): se quitan entre dos subpasos del barrido.
static mut ROMPIBLES: u64 = 0;
/// Los que rompió en el primer medio paso de la actualización: el segundo rehace el barrido con ellos enteros.
static mut REPUESTOS: u64 = 0;

/// Pone los objetos que rompe la esfera que se va a mover; 0 al acabar.
pub fn fijar_rompibles(m: u64) {
    unsafe { ROMPIBLES = m }
}

/// ¿Cuenta el triángulo con los objetos rompibles como están ahora? (StgCol_QueryZone)
#[inline(always)]
fn vale(dueno: u16, rotos: u64) -> bool {
    dueno == 0 || (rotos >> ((dueno - 1) >> 1 & 63)) & 1 == (dueno - 1) as u64 & 1
}

/// El objeto rompible entero al que pertenece un triángulo.
fn objeto(dueno: u16) -> Option<usize> {
    (dueno & 1 == 1).then_some((dueno >> 1) as usize)
}

/// Los objetos rompibles enteros que tocó una esfera desde la última vez (un bit cada uno).
pub fn tomar_tocados() -> u64 {
    unsafe { core::mem::take(&mut *(&raw mut TOCADOS)) }
}
/// Menú Mapa → «Colisiones»: false = como sin colisiones (para comparar el coste).
pub static mut USAR: bool = true;

fn rd32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

fn rdf(b: &[u8], o: usize) -> f32 {
    f32::from_bits(rd32(b, o))
}

fn sqrt(x: f32) -> f32 {
    crate::sqrt(x)
}

/// Entero por debajo de t (sin `floor`, que no hay en no_std), con t acotado.
fn piso(t: f32) -> i32 {
    let t = t.clamp(-1.0e6, 1.0e6);
    let i = t as i32;
    if (i as f32) > t { i - 1 } else { i }
}

/// Carga `assets/e<NN>_col.bin` en un trozo de la reserva del escenario (reserva_esc; quien llama la pidió antes
/// con `bytes`). Devuelve si hay colisiones.
#[cfg(target_os = "psp")]
pub unsafe fn cargar(esc: u8) -> bool {
    unsafe {
        quitar();
        let ruta = ruta(esc);
        let tam = crate::reserva_esc::tam_archivo(&ruta) + 16;
        if tam > TAM || !crate::reserva_esc::tomar_en(crate::reserva_esc::Parte::Fijo, &raw mut COL, tam) {
            return false;
        }
        let buf = crate::reserva_esc::ver(&raw const COL);
        let fd = crate::mods::abrir(ruta.as_ptr(), psp::sys::IoOpenFlags::RD_ONLY, 0);
        if fd.0 < 0 {
            return false;
        }
        let leidos = psp::sys::sceIoRead(fd, buf.as_mut_ptr() as *mut core::ffi::c_void, buf.len() as u32);
        psp::sys::sceIoClose(fd);
        if leidos <= 0 || leidos as usize >= buf.len() {
            return false; // vacío, o no cabe (se leyó el búfer entero)
        }
        validar(leidos as usize)
    }
}

/// "assets/e<NN>_col.bin" terminada en 0.
#[cfg(target_os = "psp")]
fn ruta(esc: u8) -> [u8; 32] {
    let mut ruta = [0u8; 32];
    for (n, &b) in b"assets/e".iter().chain([b'0' + esc / 10, b'0' + esc % 10].iter()).chain(b"_col.bin".iter())
        .enumerate() {
        ruta[n] = b;
    }
    ruta
}

/// Lo que piden las colisiones de `esc` a reserva_esc::reservar (0 sin archivo o si no cabría).
#[cfg(target_os = "psp")]
pub unsafe fn bytes(esc: u8) -> usize {
    let tam = unsafe { crate::reserva_esc::tam_archivo(&ruta(esc)) } + 16;
    if tam > TAM { 0 } else { crate::reserva_esc::medida(tam) }
}

/// Lo mismo desde memoria (simulador y pruebas, en el PC: memoria propia alineada a 16 en vez de la reserva del
/// escenario; cada carga deja la anterior sin liberar, son pocos KB por prueba).
#[cfg(not(target_os = "psp"))]
pub fn cargar_de(bytes: &[u8]) -> bool {
    unsafe {
        quitar();
        if bytes.len() >= TAM {
            return false;
        }
        let m: &'static mut [u128] = Box::leak(vec![0u128; bytes.len() / 16 + 1].into_boxed_slice());
        let buf = core::slice::from_raw_parts_mut(m.as_mut_ptr() as *mut u8, m.len() * 16);
        buf[..bytes.len()].copy_from_slice(bytes);
        *(&raw mut COL) = crate::reserva_esc::Trozo::de(buf);
        #[cfg(test)]
        MIA.set(true);
        validar(bytes.len())
    }
}

/// Comprueba la cabecera y que todo cabe y apunta dentro (como escenario::cargar).
unsafe fn validar(len: usize) -> bool {
    unsafe {
        let b = &crate::reserva_esc::ver(&raw const COL)[..len];
        if len < CABECERA || &b[0..4] != b"BT3C" || rd32(b, 4) != 1 {
            return false;
        }
        let (nv, nt, cx, cz, ni) =
            (rd32(b, 8) as usize, rd32(b, 12) as usize, rd32(b, 16) as usize, rd32(b, 20) as usize, rd32(b, 24) as usize);
        let celda = rdf(b, 28);
        if nt > MAX_TRI || cx == 0 || cz == 0 || cx > 4096 || cz > 4096 || !(celda > 0.01) {
            return false;
        }
        let ov = CABECERA;
        let ot = ov + nv * 12;
        let oc = ot + nt * 32;
        let oi = oc + cx * cz * 8;
        if oi + ni * 2 > len {
            return false;
        }
        let info = Info { ok: true, nt, cx: cx as i32, cz: cz as i32, celda, ox: rdf(b, 32), oz: rdf(b, 36),
                          radio: rdf(b, 40), techo: rdf(b, 44), ov, ot, oc, oi, ni };
        *(&raw mut INFO) = info;
        for t in tris() {
            if t.v.iter().any(|&v| v as usize >= nv) || !(t.n[1].abs() <= 1.0001) {
                (*(&raw mut INFO)).ok = false;
                return false;
            }
        }
        for c in celdas() {
            if c.primero as usize + c.n as usize > ni {
                (*(&raw mut INFO)).ok = false;
                return false;
            }
        }
        if indices().iter().any(|&k| k as usize >= nt) {
            (*(&raw mut INFO)).ok = false;
            return false;
        }
        true
    }
}

pub fn quitar() {
    #[cfg(test)]
    MIA.set(false);
    unsafe {
        (*(&raw mut INFO)).ok = false;
        // sin trozo: la reserva del escenario se libera después (reserva_esc::liberar)
        *(&raw mut COL) = crate::reserva_esc::Trozo::VACIO;
    }
}

// Las pruebas corren a la vez en varios hilos y el escenario es uno: solo lo ve el hilo que lo cargó.
#[cfg(test)]
std::thread_local! {
    pub(crate) static MIA: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

/// ¿Hay colisiones cargadas y en uso?
pub fn activa() -> bool {
    #[cfg(test)]
    if !MIA.get() {
        return false;
    }
    unsafe { (*(&raw const INFO)).ok && *(&raw const USAR) }
}

/// Radio del escenario y techo (m, altura), si hay colisiones.
pub fn limites() -> Option<(f32, f32)> {
    if !activa() {
        return None;
    }
    let i = info();
    Some((i.radio, i.techo))
}

/// BtlStage_GetBottom: lo más abajo que llega un luchador (m, altura). 100 m bajo cero en casi todos; en los que flotan sobre el vacío
/// (e05, e14, e15 y e16), 50 o 55. Está en la cabecera del archivo desde siempre, detrás del techo.
pub fn fondo() -> Option<f32> {
    if !activa() {
        return None;
    }
    let y = rdf(unsafe { crate::reserva_esc::ver(&raw const COL) }, 48);
    (y < 0.0).then_some(y)
}

fn info() -> Info {
    unsafe { *(&raw const INFO) }
}

fn verts() -> &'static [[f32; 3]] {
    let i = info();
    unsafe {
        let b = crate::reserva_esc::ver(&raw const COL);
        core::slice::from_raw_parts(b.as_ptr().add(i.ov) as *const [f32; 3], (i.ot - i.ov) / 12)
    }
}

fn tris() -> &'static [Tri] {
    let i = info();
    unsafe {
        let b = crate::reserva_esc::ver(&raw const COL);
        core::slice::from_raw_parts(b.as_ptr().add(i.ot) as *const Tri, i.nt)
    }
}

fn celdas() -> &'static [Celda] {
    let i = info();
    unsafe {
        let b = crate::reserva_esc::ver(&raw const COL);
        core::slice::from_raw_parts(b.as_ptr().add(i.oc) as *const Celda, (i.cx * i.cz) as usize)
    }
}

fn indices() -> &'static [u16] {
    let i = info();
    unsafe {
        let b = crate::reserva_esc::ver(&raw const COL);
        core::slice::from_raw_parts(b.as_ptr().add(i.oi) as *const u16, i.ni)
    }
}

/// Nueva marca de consulta (al dar la vuelta, se borran todas).
fn nueva_marca() -> u16 {
    unsafe {
        let s = (*(&raw const SELLO)).wrapping_add(1);
        if s == 0 {
            (*(&raw mut MARCA)).fill(0);
            *(&raw mut SELLO) = 1;
            return 1;
        }
        *(&raw mut SELLO) = s;
        s
    }
}

/// Llama a `f(k)` una vez por cada triángulo de las celdas que toca la caja [x0, x1] x [z0, z1].
fn candidatos(x0: f32, z0: f32, x1: f32, z1: f32, f: impl FnMut(usize)) {
    candidatos_con(crate::destructibles::rotos(), x0, z0, x1, z1, f)
}

/// `candidatos` con los objetos de `rotos` rotos.
fn candidatos_con(rotos: u64, x0: f32, z0: f32, x1: f32, z1: f32, mut f: impl FnMut(usize)) {
    let i = info();
    let i0 = piso((x0 - i.ox) / i.celda).max(0);
    let i1 = piso((x1 - i.ox) / i.celda).min(i.cx - 1);
    let j0 = piso((z0 - i.oz) / i.celda).max(0);
    let j1 = piso((z1 - i.oz) / i.celda).min(i.cz - 1);
    if i0 > i1 || j0 > j1 {
        return;
    }
    let marca = nueva_marca();
    let (cel, idx) = (celdas(), indices());
    let ts = tris();
    for j in j0..=j1 {
        for ii in i0..=i1 {
            let c = cel[(j * i.cx + ii) as usize];
            for &k in &idx[c.primero as usize..c.primero as usize + c.n as usize] {
                let k = k as usize;
                unsafe {
                    let m = &mut (*(&raw mut MARCA))[k];
                    if *m == marca {
                        continue;
                    }
                    *m = marca;
                }
                if vale(ts[k].dueno, rotos) {
                    f(k);
                }
            }
        }
    }
}

/// Como `candidatos` con la caja del segmento `a`-`b` ensanchada `m`, pero solo las celdas a menos de `m` + `hol` del
/// segmento: lo que toca una esfera de radio menor que `m` que va de `a` a `b` está siempre en una de ellas. Para cuando `f` devuelve true.
fn candidatos_linea(a: [f32; 3], b: [f32; 3], m: f32, hol: f32, mut f: impl FnMut(usize) -> bool) {
    let i = info();
    let (x0, x1) = (a[0].min(b[0]) - m, a[0].max(b[0]) + m);
    let (z0, z1) = (a[2].min(b[2]) - m, a[2].max(b[2]) + m);
    let i0 = piso((x0 - i.ox) / i.celda).max(0);
    let i1 = piso((x1 - i.ox) / i.celda).min(i.cx - 1);
    let j0 = piso((z0 - i.oz) / i.celda).max(0);
    let j1 = piso((z1 - i.oz) / i.celda).min(i.cz - 1);
    if i0 > i1 || j0 > j1 {
        return;
    }
    // fuera de la rejilla no hay celdas: un triángulo que asoma solo está en las de dentro, así que vale la caja entera
    let sale = x0 < i.ox || z0 < i.oz || x1 >= i.ox + i.cx as f32 * i.celda || z1 >= i.oz + i.cz as f32 * i.celda;
    let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
    let entera = sale || i0 == i1 || j0 == j1 || dz.abs() < 1e-3;
    let m = m + hol;
    let marca = nueva_marca();
    let (cel, idx) = (celdas(), indices());
    let (ts, rotos) = (tris(), crate::destructibles::rotos());
    for j in j0..=j1 {
        let (mut p, mut q) = (i0, i1);
        if !entera {
            // el tramo del segmento que pasa por esta fila (ensanchada `m`)
            let z = i.oz + j as f32 * i.celda;
            let (t0, t1) = ((z - m - a[2]) / dz, (z + i.celda + m - a[2]) / dz);
            let (t0, t1) = (t0.min(t1).clamp(0.0, 1.0), t0.max(t1).clamp(0.0, 1.0));
            let (u, v) = (a[0] + dx * t0, a[0] + dx * t1);
            p = piso((u.min(v) - m - i.ox) / i.celda).max(i0);
            q = piso((u.max(v) + m - i.ox) / i.celda).min(i1);
        }
        for ii in p..=q {
            let c = cel[(j * i.cx + ii) as usize];
            for &k in &idx[c.primero as usize..c.primero as usize + c.n as usize] {
                let k = k as usize;
                unsafe {
                    let m = &mut (*(&raw mut MARCA))[k];
                    if *m == marca {
                        continue;
                    }
                    *m = marca;
                }
                if vale(ts[k].dueno, rotos) && f(k) {
                    return;
                }
            }
        }
    }
}

/// Holgura (m) de los descartes de abajo, muy por encima del redondeo de los planos.
const HOLGURA: f32 = 0.02;

/// La de un barrido de `l` metros: `barrer_tri` resta cuadrados de distancias, y con f32 da por tocado lo que pasa a unas
/// milésimas de `l` (20 cm en 200 m). Los descartes tienen que dejarlo pasar para que salga lo mismo.
fn holgura(l: f32) -> f32 {
    HOLGURA + l * 0.002
}

/// ¿Seguro que la esfera (centro p, dirección u, radio r) no toca el plano del triángulo, de frente, antes de recorrer `l`?
/// Solo lee el triángulo, no sus vértices; `barrer_tri` daría infinito o más de `l`.
#[inline(always)]
fn lejos_del_plano(t: &Tri, p: [f32; 3], u: [f32; 3], r: f32, l: f32, hol: f32) -> bool {
    let dn = dot(u, t.n);
    if dn > -0.001 {
        return true;
    }
    let h = dot(t.n, p) - t.d;
    h < -r || h - r - hol > l * -dn
}

fn puntos(t: &Tri) -> [[f32; 3]; 3] {
    let v = verts();
    [v[t.v[0] as usize], v[t.v[1] as usize], v[t.v[2] as usize]]
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn mul(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cruz(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// Suelo bajo (x, z): altura y normal del triángulo sólido que mira hacia arriba más alto por debajo de `y_desde`
/// (StgGround_TestTri: dentro visto desde arriba con tolerancia 0.001 unidades del juego al cuadrado = 1e-5 m²).
pub fn suelo(x: f32, z: f32, y_desde: f32) -> Option<(f32, [f32; 3])> {
    suelo_con_flags(x, z, y_desde).map(|(y, n, _)| (y, n))
}

/// Lo mismo, con los flags del polígono (ground->flags: el ring del Torneo).
pub fn suelo_con_flags(x: f32, z: f32, y_desde: f32) -> Option<(f32, [f32; 3], u32)> {
    if !activa() {
        return None;
    }
    let i = info();
    if !(x >= i.ox && x < i.ox + i.cx as f32 * i.celda && z >= i.oz && z < i.oz + i.cz as f32 * i.celda) {
        return None;
    }
    let ts = tris();
    let mut mejor = f32::NEG_INFINITY;
    let mut n = None;
    candidatos(x, z, x, z, |k| {
        let t = &ts[k];
        if t.flags & NO_SOLIDO != 0 || t.n[1] <= 1e-6 || t.ymin >= y_desde {
            return;
        }
        let [a, b, c] = puntos(t);
        let e0 = (b[0] - a[0]) * (z - a[2]) - (b[2] - a[2]) * (x - a[0]);
        let e1 = (c[0] - b[0]) * (z - b[2]) - (c[2] - b[2]) * (x - b[0]);
        let e2 = (a[0] - c[0]) * (z - c[2]) - (a[2] - c[2]) * (x - c[0]);
        let dentro = (e0 >= -1e-5 && e1 >= -1e-5 && e2 >= -1e-5) || (e0 <= 1e-5 && e1 <= 1e-5 && e2 <= 1e-5);
        if !dentro {
            return;
        }
        let y = (t.d - t.n[0] * x - t.n[2] * z) / t.n[1];
        if y < y_desde && y > mejor {
            mejor = y;
            n = Some((t.n, t.flags));
        }
    });
    n.map(|(n, f)| (mejor, n, f))
}

/// El suelo más bajo que queda por encima de `y` en (x, z).
fn suelo_encima(x: f32, z: f32, y: f32) -> Option<f32> {
    let mut mejor = suelo(x, z, 1.0e4)?.0;
    // `suelo` da el más alto por debajo de una altura: baja de uno en uno hasta el último sobre `y`
    for _ in 0..8 {
        match suelo(x, z, mejor - 0.01) {
            Some((s, _)) if s > y => mejor = s,
            _ => break,
        }
    }
    (mejor > y).then_some(mejor)
}

/// Triángulos del suelo que reciben la sombra de un peleador (StgShadow_Collect / StgShadow_Cb, eft_det_b.c:801): los
/// que miran hacia arriba y tocan la caja [x0, x1] x [y0, y1] x [z0, z1], sin los marcados sin sombra (0x02000000),
/// 0x40 ni 0x20; los 0x01000000 solo si son horizontales.
pub fn triangulos_sombra(min: [f32; 3], max: [f32; 3], mut f: impl FnMut([[f32; 3]; 3])) {
    if !activa() {
        return;
    }
    let ts = tris();
    candidatos(min[0], min[2], max[0], max[2], |k| {
        let t = &ts[k];
        if t.flags & (NO_SOLIDO | 0x0200_0000 | 0x60) != 0 || t.n[1] <= 1e-6 || t.ymin > max[1]
            || (t.flags & 0x0100_0000 != 0 && t.n[1] <= 0.999)
        {
            return;
        }
        let p = puntos(t);
        let fuera = |e: usize| p.iter().all(|v| v[e] < min[e]) || p.iter().all(|v| v[e] > max[e]);
        if !(0..3).any(fuera) {
            f(p);
        }
    });
}

/// Punto del triángulo más cercano a p (Ericson, Real-Time Collision Detection 5.1.5; ColTri_DistSqPoint).
fn mas_cercano(p: [f32; 3], a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = sub(p, b);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return add(a, mul(ab, d1 / (d1 - d3)));
    }
    let cp = sub(p, c);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return add(a, mul(ac, d2 / (d2 - d6)));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        return add(b, mul(sub(c, b), (d4 - d3) / ((d4 - d3) + (d5 - d6))));
    }
    let den = va + vb + vc;
    if den.abs() < 1e-20 {
        return a;
    }
    add(a, add(mul(ab, vb / den), mul(ac, vc / den)))
}

/// Mueve una esfera de `desde` a `hasta` empujándola fuera de lo que toca (StgCol_MoveFighter). Devuelve el centro
/// final (`hasta` tal cual si no tocó nada) y si tocó.
pub fn mover_esfera(desde: [f32; 3], hasta: [f32; 3], radio: f32) -> ([f32; 3], bool) {
    let (p, n) = mover_esfera_normal(desde, hasta, radio);
    (p, n.is_some())
}

/// Lo mismo y, si algo la empujó, la normal del último triángulo que lo hizo (work->contact, StgCol_PushCb).
pub fn mover_esfera_normal(desde: [f32; 3], hasta: [f32; 3], radio: f32) -> ([f32; 3], Option<[f32; 3]>) {
    let (p, t) = mover_esfera_contacto(desde, hasta, radio);
    (p, t.map(|t| t.0))
}

/// Lo mismo, con los flags de ese triángulo (work + 0x18060).
pub fn mover_esfera_contacto(desde: [f32; 3], hasta: [f32; 3], radio: f32) -> ([f32; 3], Option<([f32; 3], u32)>) {
    if !activa() || !(radio > 0.0) {
        return (hasta, None);
    }
    let delta = sub(hasta, desde);
    let dist = sqrt(dot(delta, delta));
    // StgCol_SplitStep: n = dist / (radio / 2); 0 -> un paso; si no, n + 1 pasos iguales (como mucho 64)
    let n = ((dist / (radio * 0.5)) as i32).clamp(0, 63);
    let (pasos, paso) = if n == 0 { (1, delta) } else { (n + 1, mul(delta, 1.0 / (n + 1) as f32)) };
    let mut p = desde;
    let mut toco = None;
    let r2 = radio * radio;
    let ts = tris();
    let (mut rotos, rompibles) = unsafe { (crate::destructibles::rotos() & !REPUESTOS, ROMPIBLES | REPUESTOS) };
    for _ in 0..pasos {
        let mut tocados = 0u64;
        p = add(p, paso);
        let m = radio + 1.1;
        // el juego los recorre en el orden de su árbol (ColMesh_WalkNode), que es el de la malla exportada: cada empuje
        // cuenta para el siguiente y el último es el que queda como contacto
        let mut orden = [0u16; 256];
        let mut hay = 0;
        candidatos_con(rotos, p[0] - m, p[2] - m, p[0] + m, p[2] + m, |k| {
            let t = &ts[k];
            if t.flags & NO_SOLIDO != 0 || hay == orden.len() {
                return;
            }
            let [a, b, c] = puntos(t);
            if a[1].min(b[1]).min(c[1]) > p[1] + m || a[1].max(b[1]).max(c[1]) < p[1] - m {
                return;
            }
            orden[hay] = k as u16;
            hay += 1;
        });
        orden[..hay].sort_unstable();
        for &k in &orden[..hay] {
            let t = &ts[k as usize];
            // el plano ya queda a más de un radio: el triángulo también
            if (dot(t.n, p) - t.d).abs() > radio + HOLGURA {
                continue;
            }
            let [a, b, c] = puntos(t);
            let q = mas_cercano(p, a, b, c);
            let d = sub(p, q);
            let l2 = dot(d, d);
            if l2 > r2 {
                continue;
            }
            let l = sqrt(l2);
            p = if l > 1e-6 { add(p, mul(d, (radio - l) / l)) } else { add(p, mul(t.n, radio)) };
            toco = Some((t.n, t.flags));
            if let Some(o) = objeto(t.dueno) {
                tocados |= 1 << (o & 63);
            }
        }
        // StgCol_FighterBreakObj tras cada subpaso: el primero que tocó (StgCol_FirstBit)
        if tocados != 0 {
            let o = tocados.trailing_zeros() as usize;
            unsafe { TOCADOS |= 1 << o };
            if rompibles >> o & 1 != 0 {
                rotos |= crate::destructibles::rama(o);
            }
        }
    }
    (if toco.is_some() { p } else { hasta }, toco)
}

/// ¿p (en el plano de n) dentro del triángulo, bordes incluidos? (ColTri_ContainsPoint)
fn dentro(p: [f32; 3], a: [f32; 3], b: [f32; 3], c: [f32; 3], n: [f32; 3]) -> bool {
    for (u, v) in [(a, b), (b, c), (c, a)] {
        if dot(n, cruz(sub(v, u), sub(p, u))) < -1e-7 {
            return false;
        }
    }
    true
}

/// Distancia que recorre la esfera (centro p, dirección unitaria u, radio r) hasta tocar el triángulo
/// (ColSweep_TestTri); infinito si no lo toca.
fn barrer_tri(t: &Tri, p: [f32; 3], u: [f32; 3], r: f32) -> f32 {
    let dn = dot(u, t.n);
    if dn > -0.001 {
        return f32::INFINITY;
    }
    let h = dot(t.n, p) - t.d;
    if h < -r {
        return f32::INFINITY;
    }
    let [a, b, c] = puntos(t);
    let mut mejor = f32::INFINITY;
    if h > r {
        let s = (h - r) / -dn;
        if dentro(add(p, mul(u, s)), a, b, c, t.n) {
            mejor = s;
        }
    }
    for v in [a, b, c] {
        let m = sub(p, v);
        let (bb, cc) = (dot(m, u), dot(m, m) - r * r);
        let disc = bb * bb - cc;
        if disc < 0.0 {
            continue;
        }
        let s = -bb - sqrt(disc);
        if s >= 0.0 && s < mejor {
            mejor = s;
        }
    }
    for (e0, e1) in [(a, b), (b, c), (c, a)] {
        let e = sub(e1, e0);
        let ee = dot(e, e);
        if ee < 1e-12 {
            continue;
        }
        let m = sub(p, e0);
        let up = sub(u, mul(e, dot(u, e) / ee));
        let mp = sub(m, mul(e, dot(m, e) / ee));
        let aa = dot(up, up);
        if aa < 1e-12 {
            continue;
        }
        let bb = dot(mp, up);
        let cc = dot(mp, mp) - r * r;
        let disc = bb * bb - aa * cc;
        if disc < 0.0 {
            continue;
        }
        let s = (-bb - sqrt(disc)) / aa;
        if s < 0.0 {
            continue;
        }
        let q = dot(sub(add(p, mul(u, s)), e0), e) / ee;
        if (0.0..=1.0).contains(&q) && s <= mejor {
            mejor = s;
        }
    }
    mejor
}

/// Un disparo contra el escenario (EftDet_TestStage): como `barrer_esfera`, y si lo primero que toca es un objeto rompible
/// le quita `dano` (destructibles::DANO_KI o DANO_TECNICA). Si lo rompe, el disparo sigue como si no hubiera nada.
pub fn barrer_disparo(a: [f32; 3], b: [f32; 3], radio: f32, dano: i32) -> Option<(f32, [f32; 3])> {
    barrer_disparo_normal(a, b, radio, dano, &mut [0.0; 3])
}

/// Un disparo de los que solo chocan con los objetos rompibles (EftDet_StagePass, `objectsOnly`: las técnicas de tipo 9 y las de clase 0 y tipo
/// 4): le quita `dano` al primero de los que toca en su camino y sigue.
pub fn golpear_objetos(a: [f32; 3], b: [f32; 3], radio: f32, dano: i32) {
    let d = sub(b, a);
    let l = sqrt(dot(d, d));
    if !activa() || l < 1e-6 || crate::destructibles::defs().is_empty() {
        return;
    }
    let (u, ts, m) = (mul(d, 1.0 / l), tris(), radio + 0.1);
    let mut tocados = 0u64;
    candidatos(a[0].min(b[0]) - m, a[2].min(b[2]) - m, a[0].max(b[0]) + m, a[2].max(b[2]) + m, |k| {
        let t = &ts[k];
        if let Some(o) = objeto(t.dueno).filter(|_| t.flags & NO_SOLIDO == 0) {
            if tocados >> (o & 63) & 1 == 0 && barrer_tri(t, a, u, radio) <= l {
                tocados |= 1 << (o & 63);
            }
        }
    });
    if tocados != 0 {
        crate::destructibles::golpear(tocados.trailing_zeros() as usize, dano, mul(d, 10.0));
    }
}

/// Lo mismo, con la normal del triángulo que tocó en `normal`.
pub fn barrer_disparo_normal(a: [f32; 3], b: [f32; 3], radio: f32, dano: i32, normal: &mut [f32; 3])
    -> Option<(f32, [f32; 3])> {
    let (f, p, tri) = barrer(a, b, radio, false, false)?;
    let t = &tris()[tri];
    let dueno = t.dueno;
    *normal = t.n;
    if let Some(o) = objeto(dueno) {
        // ctx.unk50 de ColSweep_FromCapsule: el avance del disparo, en unidades del juego
        if crate::destructibles::golpear(o, dano, mul(sub(b, a), 10.0)) {
            return None;
        }
    }
    Some((f, p))
}

/// Primer contacto de una esfera que va de `a` a `b`: (fracción del camino, centro en el contacto). Con `camara`
/// no cuentan los triángulos de `NO_CAMARA`.
pub fn barrer_esfera(a: [f32; 3], b: [f32; 3], radio: f32, camara: bool) -> Option<(f32, [f32; 3])> {
    barrer(a, b, radio, camara, true).map(|(f, p, _)| (f, p))
}

/// ColSeg_TestTri (src/battle/col_b.c:282): el segmento a..b, sin grosor, contra la cara de delante de cada triángulo sólido, con los
/// extremos y las aristas incluidos. Acaba en el primero que lo corta y solo mira las celdas del camino.
pub fn segmento_cortado(a: [f32; 3], b: [f32; 3]) -> bool {
    if !activa() {
        return false;
    }
    let d = sub(a, b);
    let ts = tris();
    let hol = holgura(sqrt(dot(d, d)));
    let alto = a[1].max(b[1]) + hol;
    let mut corta = false;
    candidatos_linea(a, b, 0.1, hol, |k| {
        let t = &ts[k];
        if t.flags & NO_SOLIDO != 0 || t.ymin > alto || dot(d, t.n) <= 0.0 {
            return false;
        }
        let [v0, v1, v2] = puntos(t);
        let (e1, e2) = (sub(v1, v0), sub(v2, v0));
        let n = cruz(e1, e2);
        let det = dot(d, n);
        let w = sub(a, v0);
        let s = dot(w, n);
        if det <= 0.0 || s < 0.0 || s > det {
            return false;
        }
        let c = cruz(d, w);
        let (u, v) = (dot(e2, c), -dot(e1, c));
        corta = u >= 0.0 && u <= det && v >= 0.0 && u + v <= det;
        corta
    });
    corta
}

/// `barrer_esfera` y el número del triángulo tocado. Con `linea`, solo las celdas del camino: entre dos triángulos a la misma
/// distancia el triángulo puede ser el otro.
fn barrer(a: [f32; 3], b: [f32; 3], radio: f32, camara: bool, linea: bool) -> Option<(f32, [f32; 3], usize)> {
    if !activa() {
        return None;
    }
    let d = sub(b, a);
    let l = sqrt(dot(d, d));
    if l < 1e-6 {
        return None;
    }
    let u = mul(d, 1.0 / l);
    let m = radio + 0.1;
    let ts = tris();
    let mut mejor = f32::INFINITY;
    let mut cual = 0;
    let hol = holgura(l);
    let alto = a[1].max(b[1]) + radio + hol;
    let mut probar = |k: usize| {
        let t = &ts[k];
        if t.flags & NO_SOLIDO != 0 || (camara && t.flags & NO_CAMARA != 0) || t.ymin > alto
            || lejos_del_plano(t, a, u, radio, l.min(mejor), hol)
        {
            return;
        }
        let s = barrer_tri(t, a, u, radio);
        if s < mejor {
            mejor = s;
            cual = k;
        }
    };
    if linea {
        candidatos_linea(a, b, m, hol, |k| {
            probar(k);
            false
        });
    } else {
        candidatos(a[0].min(b[0]) - m, a[2].min(b[2]) - m, a[0].max(b[0]) + m, a[2].max(b[2]) + m, probar);
    }
    if mejor > l {
        return None;
    }
    Some((mejor / l, add(a, mul(u, mejor)), cual))
}

/// Radio de la esfera del cuerpo de un luchador (m). BtlObjBody_Init (bobj_a.c:1141): el radio del parámetro del
/// modelo, o 4.1 unidades sin parámetro; el port no exporta el parámetro.
pub const RADIO_CUERPO: f32 = 0.41;

/// Contacto de un luchador con el escenario: su suelo y sus flags 0xF (en el suelo) y 0x1F (pared), como los deja
/// el juego tras StgCol_UpdateFighter, StgGround_UpdateFighter y BtlColl_UpdateGround (btl_char_mgr.c:1169-1180).
#[derive(Clone, Copy, Debug)]
pub struct Cuerpo {
    /// Altura del suelo bajo el luchador (pose groundY): la última sonda con resultado.
    pub suelo: f32,
    /// Flag 0xF: aterrizado en este paso.
    pub en_suelo: bool,
    /// El flag 0xF del paso anterior (BtlChar_TestPrevFlag).
    pub en_suelo_antes: bool,
    /// Flag 0x1F: la esfera del cuerpo tocó el escenario en este paso.
    pub contra_pared: bool,
    /// La normal del último triángulo que lo empujó (flag 0x1F del luchador, work + 0x18070).
    pub normal: Option<[f32; 3]>,
    /// Flags del suelo de la última sonda y, si algo lo empujó, los de ese triángulo.
    pub suelo_flags: u32,
    pub pared_flags: Option<u32>,
    /// Posición y centro de la esfera del paso anterior (None: sin barrido, como body.teleported).
    prev: Option<([f32; 3], [f32; 3])>,
    /// Lo pone quien llama: este paso es el segundo de la actualización de 30 Hz (`paso` rehace la entera).
    pub segundo: bool,
    /// Lo pone quien llama: este movimiento es un teletransporte de una acción, y el juego lo barre como cualquier otro
    /// (StgCol_UpdateFighter solo se lo salta con body.teleported, que ponen BtlChar_Place y el flag 0x55).
    pub barre: bool,
    /// Del primer paso: posición y centro al empezar la actualización, lo que anduvo, el flag 0xF que traía y la
    /// velocidad vertical con la que se movía.
    medio: Option<([f32; 3], [f32; 3], [f32; 3], bool, f32)>,
    /// Los objetos que rompió en ese primer paso: el segundo rehace el barrido con ellos enteros.
    repuestos: u64,
}

impl Cuerpo {
    pub const fn nuevo() -> Self {
        Cuerpo { suelo: 0.0, en_suelo: true, en_suelo_antes: true, contra_pared: false, normal: None,
            suelo_flags: 0, pared_flags: None, prev: None, segundo: false, barre: false,
            medio: None, repuestos: 0 }
    }

    /// Sin el flag 0xF: lo tenían sujeto, y sale del suelo sin el margen que lo pega a él.
    pub fn despegar(&mut self) {
        self.en_suelo = false;
        if let Some(m) = self.medio.as_mut() {
            m.3 = false;
        }
    }

    /// Al cargar un mapa o colocar al luchador de golpe: el siguiente paso no barre desde la posición anterior.
    pub fn reiniciar(&mut self) {
        *self = Cuerpo::nuevo();
    }

    /// Un paso de lógica tras mover al luchador: la esfera del cuerpo (centro a `alto_centro` sobre `pos`) se barre
    /// desde la del paso anterior y empuja `pos`; luego la sonda del suelo desde el centro de la esfera
    /// (StgGround_UpdateFighter: caja desde body->y hacia abajo) y `actualizar_suelo`. Sin colisiones: suelo 0.
    ///
    /// El juego barre una vez por actualización. Con `segundo`, el segundo de los dos pasos de 60 Hz rehace el barrido
    /// entero: desde el centro del principio de la actualización y con lo que anduvo en los dos (rozando una pared, dos
    /// barridos cortos no dejan al luchador donde uno largo; t3/06, t18/03).
    pub fn paso(&mut self, pos: &mut [f32; 3], vy: &mut f32, radio: f32, alto_centro: f32, sin_margen: bool) {
        if !activa() {
            self.suelo = 0.0;
            self.en_suelo_antes = self.en_suelo;
            self.en_suelo = pos[1] <= 0.0;
            self.contra_pared = false;
            self.normal = None;
            self.pared_flags = None;
            self.prev = None;
            self.medio = None;
            return;
        }
        let entera = self.medio.take().filter(|_| self.segundo);
        let antes = self.prev;
        if let (Some((p0, c0, mov, suelo0, vy0)), Some((p, _))) = (entera, self.prev) {
            // la actualización entera
            for k in 0..3 {
                pos[k] += p0[k] + mov[k] - p[k];
            }
            if vy0 < 0.0 && *vy == 0.0 {
                // el primer paso lo dio por aterrizado: la otra mitad de la caída (la gravedad también corre en el
                // suelo, y es la que lo hace resbalar pegado a una pared: t3/06, t18/03)
                pos[1] += vy0 * 0.5;
                *vy = vy0;
            }
            self.prev = Some((p0, c0));
            self.en_suelo = suelo0;
        }
        let c = [pos[0], pos[1] + alto_centro, pos[2]];
        let llega = *pos; // donde llega por su cuenta, antes del empuje del escenario
        if let (false, Some((p, cp))) = (self.segundo, antes) {
            let mov = sub(llega, p);
            if dot(mov, mov) < 25.0 {
                self.medio = Some((p, cp, mov, self.en_suelo, *vy));
            }
        }
        let barre = core::mem::take(&mut self.barre);
        let desde = match self.prev {
            // más de 5 m en un paso es una colocación (secuencias): sin barrido. Los teletransportes de las acciones sí:
            // en una ladera acaban empujados cuesta abajo y no subidos a su altura (PS2, cam65 t4/07: 8 m de diferencia)
            Some((_, cp)) if barre || dot(sub(c, cp), sub(c, cp)) < 25.0 => cp,
            _ => c,
        };
        if !self.segundo {
            self.repuestos = 0;
        }
        let enteros = !crate::destructibles::rotos();
        unsafe { REPUESTOS = if entera.is_some() { self.repuestos } else { 0 } };
        let (c2, contacto) = mover_esfera_contacto(desde, c, radio);
        unsafe {
            REPUESTOS = 0;
            self.repuestos |= TOCADOS & ROMPIBLES & enteros;
        }
        let normal = contacto.map(|t| t.0);
        self.normal = normal;
        self.pared_flags = contacto.map(|t| t.1);
        for k in 0..3 {
            pos[k] += c2[k] - c[k];
        }
        self.contra_pared = normal.is_some();
        // body->prev de la actualización siguiente: la esfera tras el empuje, antes de ponerlo en el suelo (lo hace
        // BtlColl_UpdateGround en la etapa 9, que ya no la toca; t2/08)
        let centro = [pos[0], pos[1] + alto_centro, pos[2]];
        // BtlChar_GetSnapDelta(chr, &vel, 0, 1): el avance de una actualización del juego, dos pasos del port
        // una colocación (sin barrido) no es avance: margen sin él, como con body.teleported
        let vel_xz = match self.prev {
            Some((p, cp)) if desde == cp => {
                // (la foto 1 es la de su propio movimiento, antes de StgCol_UpdateFighter: resbalando contra una pared
                // la velocidad entera sigue dando margen aunque apenas avance; t18/03, sin él dejaba el suelo)
                let (dx, dz) = (llega[0] - p[0], llega[2] - p[2]);
                sqrt(dx * dx + dz * dz) * if entera.is_some() { 1.0 } else { 2.0 }
            }
            _ => 0.0,
        };
        // the vertical part of that same movement (`vel.y` of BtlColl_UpdateGround): going up by himself, whether with the vertical speed or with the
        // pitch of the way he flies (a hit that sends him up at an angle)
        let sube = self.prev.is_some_and(|(p, cp)| desde == cp && llega[1] - p[1] > 1e-3);
        let colocado = self.prev.is_none();
        let mut sonda = suelo_con_flags(pos[0], pos[2], pos[1] + alto_centro).map(|s| {
            self.suelo_flags = s.2;
            s.0
        });
        if self.prev.is_none() && sonda.is_none() {
            // No es del juego (el original coloca a los luchadores en el suelo, Action04): tras empezar, cambiar de
            // mapa o activar las colisiones, el luchador puede estar más de `alto_centro` bajo el suelo nuevo; se busca
            // desde arriba y se sube a él.
            if let Some((y, _)) = suelo(pos[0], pos[2], 1.0e4) {
                if y > pos[1] {
                    pos[1] = y;
                }
                sonda = Some(y);
            }
        }
        if sonda.is_none() {
            // Red de seguridad, no es del juego: sin suelo debajo pero con uno encima, el luchador está bajo el mapa
            // (en el juego no se llega ahí: los agujeros de la malla los tapan los objetos que se rompen). Sube al
            // primero que tenga encima
            if let Some(y) = suelo_encima(pos[0], pos[2], pos[1] + alto_centro) {
                pos[1] = y;
                *vy = 0.0;
                sonda = Some(y);
            }
        }
        // en el Torneo solo el ring pega (btl_char_coll_b.c:1581)
        let sin_margen = sin_margen || crate::torneo::en_uso() && self.suelo_flags & crate::torneo::RING == 0;
        self.actualizar_suelo(pos, vy, sonda, vel_xz, sin_margen, sube);
        self.prev = Some((*pos, if colocado { [pos[0], pos[1] + alto_centro, pos[2]] } else { centro }));
    }

    /// BtlColl_UpdateGround (btl_char_coll_b.c:1557), en metros y con Y arriba:
    /// - el suelo es el de la sonda, o el anterior si no hay;
    /// - margen de pegado = avance horizontal + 1 unidad (0.1 m) si estaba en el suelo (flag 0xF), si no 0;
    /// - si `pos.y` queda a menos del margen sobre el suelo (o por debajo), se pone en el suelo y, si no sube,
    ///   aterriza (velocidad vertical 0, flag 0xF).
    /// `sin_margen`: los flags 0xE (vuelo), 0x58 y 0x24 del original, que anulan el margen; quien llama pasa el vuelo.
    /// No es del juego: el margen también se anula cuando la velocidad vertical es hacia arriba (los saltos del port
    /// no levantan 0x58 / 0x24). El original aterriza cuando el avance
    /// vertical del cuadro es hacia abajo (su gravedad actúa también en el suelo); el port no aplica gravedad en el
    /// suelo y aterriza si no sube (`sube`: su propio avance del cuadro es hacia arriba; pegado al suelo ese cuadro, sin el flag
    /// 0xF, y al siguiente ya sin margen: despega). El flag 0x10 (forzar el suelo) no existe en el port.
    pub fn actualizar_suelo(&mut self, pos: &mut [f32; 3], vy: &mut f32, sonda: Option<f32>, vel_xz: f32, sin_margen: bool, sube: bool) {
        if let Some(y) = sonda {
            self.suelo = y;
        }
        let margen = if self.en_suelo && !sin_margen && *vy <= 0.0 { vel_xz + 0.1 } else { 0.0 };
        let mut aterriza = false;
        self.en_suelo_antes = self.en_suelo;
        if pos[1] <= self.suelo + margen {
            pos[1] = self.suelo;
            if *vy <= 0.0 && !sube {
                *vy = 0.0;
                aterriza = true;
            }
        }
        self.en_suelo = aterriza;
    }
}

/// Centro de la esfera del cuerpo sobre los pies (m): BtlObjBody_UpdateSphere (bobj_a.c:1086), a la altura del nodo
/// 0x11 más 1.2 unidades y con la esfera al menos 1.2 unidades sobre el nodo 0 (los pies, `pos`).
pub fn alto_centro(nodo_11_sobre_pies: f32, radio: f32) -> f32 {
    (nodo_11_sobre_pies + 0.12).max(radio + 0.12)
}

/// Distancia de `p` al triángulo sólido más cercano (todos, sin rejilla): para las pruebas.
#[cfg(test)]
pub(crate) fn distancia_malla(p: [f32; 3]) -> f32 {
    let mut m = f32::MAX;
    for t in tris() {
        if t.flags & NO_SOLIDO == 0 {
            let [a, b, c] = puntos(t);
            let d = sub(p, mas_cercano(p, a, b, c));
            m = m.min(sqrt(dot(d, d)));
        }
    }
    m
}

#[cfg(test)]
pub(crate) mod pruebas {
    use super::*;
    use std::sync::Mutex;

    /// Los datos son globales: las pruebas van de una en una (también las del simulador que cargan un mapa).
    pub(crate) static CERROJO: Mutex<()> = Mutex::new(());

    /// Empaqueta triángulos del port en BT3C (rejilla de 8 m de -40 a 40), como export_psp_colision.empaquetar.
    fn bt3c(tris: &[([[f32; 3]; 3], u32)]) -> Vec<u8> {
        bt3c_de(tris, &vec![0; tris.len()])
    }

    /// Con el dueño de cada triángulo.
    fn bt3c_de(tris: &[([[f32; 3]; 3], u32)], duenos: &[u16]) -> Vec<u8> {
        let (celda, nc, o) = (8.0f32, 10usize, -40.0f32);
        let mut verts: Vec<[f32; 3]> = Vec::new();
        let mut ts = Vec::new();
        for (t, fl) in tris {
            let mut ids = [0u16; 3];
            for (j, v) in t.iter().enumerate() {
                let k = verts.iter().position(|w| w == v).unwrap_or_else(|| {
                    verts.push(*v);
                    verts.len() - 1
                });
                ids[j] = k as u16;
            }
            let n = cruz(sub(t[1], t[0]), sub(t[2], t[0]));
            let l = dot(n, n).sqrt();
            let n = mul(n, 1.0 / l);
            ts.push((ids, *fl, n, dot(n, t[0]), t.iter().map(|v| v[1]).fold(f32::INFINITY, f32::min), *t));
        }
        let mut listas = vec![Vec::new(); nc * nc];
        for (k, t) in ts.iter().enumerate() {
            let x0 = t.5.iter().map(|v| v[0]).fold(f32::INFINITY, f32::min);
            let x1 = t.5.iter().map(|v| v[0]).fold(f32::NEG_INFINITY, f32::max);
            let z0 = t.5.iter().map(|v| v[2]).fold(f32::INFINITY, f32::min);
            let z1 = t.5.iter().map(|v| v[2]).fold(f32::NEG_INFINITY, f32::max);
            let c = |x: f32| (((x - o) / celda).floor() as i64).clamp(0, nc as i64 - 1) as usize;
            for j in c(z0)..=c(z1) {
                for i in c(x0)..=c(x1) {
                    listas[j * nc + i].push(k as u16);
                }
            }
        }
        let mut b = b"BT3C".to_vec();
        let ni: usize = listas.iter().map(|l| l.len()).sum();
        for v in [1u32, verts.len() as u32, ts.len() as u32, nc as u32, nc as u32, ni as u32] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        for v in [celda, o, o, 30.0, 35.0, -100.0] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b.extend_from_slice(&[0; 12]);
        for v in &verts {
            for c in v {
                b.extend_from_slice(&c.to_le_bytes());
            }
        }
        for ((ids, fl, n, d, ymin, _), du) in ts.iter().zip(duenos) {
            for i in ids {
                b.extend_from_slice(&i.to_le_bytes());
            }
            b.extend_from_slice(&du.to_le_bytes());
            b.extend_from_slice(&fl.to_le_bytes());
            for c in [n[0], n[1], n[2], *d, *ymin] {
                b.extend_from_slice(&c.to_le_bytes());
            }
        }
        let mut p = 0u32;
        for l in &listas {
            b.extend_from_slice(&p.to_le_bytes());
            b.extend_from_slice(&(l.len() as u16).to_le_bytes());
            b.extend_from_slice(&0u16.to_le_bytes());
            p += l.len() as u32;
        }
        for l in &listas {
            for k in l {
                b.extend_from_slice(&k.to_le_bytes());
            }
        }
        while b.len() % 4 != 0 {
            b.push(0);
        }
        b
    }

    /// Pared en el plano x = `x` (y 0..alto, z -ancho..ancho) con la normal hacia -x.
    fn pared_x(x: f32, alto: f32, ancho: f32, fl: u32) -> Vec<([[f32; 3]; 3], u32)> {
        let (a, b, c, d) = ([x, 0.0, -ancho], [x, 0.0, ancho], [x, alto, ancho], [x, alto, -ancho]);
        let (mut t1, mut t2) = ([a, b, c], [a, c, d]);
        if cruz(sub(t1[1], t1[0]), sub(t1[2], t1[0]))[0] > 0.0 {
            t1 = [a, c, b];
            t2 = [a, d, c];
        }
        vec![(t1, fl), (t2, fl)]
    }

    /// Suelo plano de 8 x 8 m a la altura y, dos triángulos que miran hacia arriba.
    fn suelo_plano(y: f32) -> Vec<([[f32; 3]; 3], u32)> {
        let (a, b, c, d) = ([-4.0, y, -4.0], [4.0, y, -4.0], [4.0, y, 4.0], [-4.0, y, 4.0]);
        let mut v = vec![([a, b, c], 0x10u32), ([a, c, d], 0x10)];
        for t in v.iter_mut() {
            if cruz(sub(t.0[1], t.0[0]), sub(t.0[2], t.0[0]))[1] < 0.0 {
                t.0 = [t.0[0], t.0[2], t.0[1]];
            }
        }
        v
    }

    /// `barrer_esfera` como era antes de recorrer solo las celdas del camino: la caja entera y sin descartes.
    fn barrer_caja(a: [f32; 3], b: [f32; 3], r: f32, camara: bool) -> Option<(f32, [f32; 3])> {
        let d = sub(b, a);
        let l = sqrt(dot(d, d));
        if l < 1e-6 {
            return None;
        }
        let (u, m, ts) = (mul(d, 1.0 / l), r + 0.1, tris());
        let mut mejor = f32::INFINITY;
        candidatos(a[0].min(b[0]) - m, a[2].min(b[2]) - m, a[0].max(b[0]) + m, a[2].max(b[2]) + m, |k| {
            let t = &ts[k];
            if t.flags & NO_SOLIDO == 0 && !(camara && t.flags & NO_CAMARA != 0) {
                mejor = mejor.min(barrer_tri(t, a, u, r));
            }
        });
        (mejor <= l).then(|| (mejor / l, add(a, mul(u, mejor))))
    }

    /// `segmento_cortado` con la caja entera.
    fn segmento_caja(a: [f32; 3], b: [f32; 3]) -> bool {
        let (d, ts, mut corta) = (sub(a, b), tris(), false);
        candidatos(a[0].min(b[0]), a[2].min(b[2]), a[0].max(b[0]), a[2].max(b[2]), |k| {
            let t = &ts[k];
            if corta || t.flags & NO_SOLIDO != 0 || dot(d, t.n) <= 0.0 {
                return;
            }
            let [v0, v1, v2] = puntos(t);
            let (e1, e2, w) = (sub(v1, v0), sub(v2, v0), sub(a, v0));
            let n = cruz(e1, e2);
            let (det, s, c) = (dot(d, n), dot(w, n), cruz(d, w));
            let (u, v) = (dot(e2, c), -dot(e1, c));
            corta = det > 0.0 && s >= 0.0 && s <= det && u >= 0.0 && u <= det && v >= 0.0 && u + v <= det;
        });
        corta
    }

    /// `mover_esfera_contacto` sin el descarte por el plano.
    fn mover_caja(desde: [f32; 3], hasta: [f32; 3], radio: f32) -> ([f32; 3], Option<([f32; 3], u32)>) {
        let delta = sub(hasta, desde);
        let n = ((sqrt(dot(delta, delta)) / (radio * 0.5)) as i32).clamp(0, 63);
        let (pasos, paso) = if n == 0 { (1, delta) } else { (n + 1, mul(delta, 1.0 / (n + 1) as f32)) };
        let (mut p, mut toco, ts, m) = (desde, None, tris(), radio + 1.1);
        for _ in 0..pasos {
            p = add(p, paso);
            let mut orden = Vec::new();
            candidatos(p[0] - m, p[2] - m, p[0] + m, p[2] + m, |k| {
                let [a, b, c] = puntos(&ts[k]);
                if ts[k].flags & NO_SOLIDO == 0 && orden.len() < 256 && a[1].min(b[1]).min(c[1]) <= p[1] + m
                    && a[1].max(b[1]).max(c[1]) >= p[1] - m
                {
                    orden.push(k);
                }
            });
            orden.sort_unstable();
            for k in orden {
                let [a, b, c] = puntos(&ts[k]);
                let d = sub(p, mas_cercano(p, a, b, c));
                let l2 = dot(d, d);
                if l2 <= radio * radio {
                    let l = sqrt(l2);
                    p = if l > 1e-6 { add(p, mul(d, (radio - l) / l)) } else { add(p, mul(ts[k].n, radio)) };
                    toco = Some((ts[k].n, ts[k].flags));
                }
            }
        }
        (if toco.is_some() { p } else { hasta }, toco)
    }

    /// Con las mallas del juego (carpeta en BT3_COL): la IA, la cámara y los cuerpos reciben lo mismo, bit a bit, que con la
    /// caja entera.
    #[test]
    fn el_camino_da_lo_mismo_que_la_caja() {
        let _c = CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        let Ok(dir) = std::env::var("BT3_COL") else { return };
        let mut s = 12345u32;
        let mut azar = |a: f32, b: f32| {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            a + (b - a) * (s >> 8) as f32 / 16777216.0
        };
        let (mut mapas, mut cortes, mut toques, mut n) = (0, 0, 0, 0);
        let mut plano = 0.0f32;
        for e in 0..35 {
            let Ok(b) = std::fs::read(format!("{dir}/e{e:02}_col.bin")) else { continue };
            assert!(cargar_de(&b), "e{e:02}");
            mapas += 1;
            for t in tris().iter().filter(|t| t.flags & NO_SOLIDO == 0) {
                for v in puntos(t) {
                    plano = plano.max((dot(t.n, v) - t.d).abs());
                }
            }
            let (radio, _) = limites().unwrap();
            for k in 0..std::env::var("BT3_COL_N").map_or(6000, |n| n.parse().unwrap()) {
                let r = radio * if k % 10 == 0 { 1.2 } else { 0.9 };
                let mut punto = || {
                    let (x, z) = (azar(-r, r), azar(-r, r));
                    let y = suelo(x, z, 1.0e4).map_or(0.0, |s| s.0);
                    [x, y + azar(-1.0, if k % 3 == 0 { 40.0 } else { 3.0 }), z]
                };
                let (a, mut b) = (punto(), punto());
                match k % 5 {
                    1 => b = [a[0], b[1], a[2]],
                    2 => b = [a[0], a[1], b[2]],
                    3 => b = [b[0], a[1], a[2]],
                    4 => b = add(a, mul(sub(b, a), 0.05)),
                    _ => {}
                }
                let antes = segmento_caja(a, b);
                assert_eq!(segmento_cortado(a, b), antes, "e{e:02} {a:?} {b:?}");
                cortes += antes as usize;
                for (rr, cam) in [(0.01, false), (0.2, true), (0.6, false)] {
                    assert_eq!(barrer_esfera(a, b, rr, cam), barrer_caja(a, b, rr, cam), "e{e:02} {a:?} {b:?} {rr}");
                }
                let c = add(a, mul(sub(b, a), 1.0 / 60.0));
                let m = mover_caja(a, c, 0.41);
                assert_eq!(mover_esfera_contacto(a, c, 0.41), m, "e{e:02} {a:?} {c:?}");
                toques += m.1.is_some() as usize;
                n += 1;
            }
        }
        quitar();
        println!("{mapas} mapas, {n} líneas, {cortes} cortadas, {toques} cuerpos tocando, plano a {plano} m");
        assert!(mapas > 0 && cortes > 0 && toques > 0 && plano < HOLGURA * 0.5);
    }

    /// Un suelo de 72 x 72 m a la altura 0, cargado (`quitar` lo quita).
    pub(crate) fn poner_suelo() {
        let mut t = suelo_plano(0.0);
        t.iter_mut().flat_map(|t| t.0.iter_mut()).for_each(|v| (v[0], v[2]) = (v[0] * 9.0, v[2] * 9.0));
        assert!(cargar_de(&bt3c(&t)));
    }

    /// Una pared rompible (objeto 0) delante de otra que solo está cuando se rompe y de una fija.
    fn con_objeto(hp: i32, tipo: u32) {
        let t = [pared_x(3.0, 4.0, 4.0, 0x10), pared_x(3.5, 4.0, 4.0, 0x10), pared_x(6.0, 4.0, 4.0, 0x10)].concat();
        assert!(cargar_de(&bt3c_de(&t, &[1, 1, 2, 2, 0, 0])));
        assert!(crate::destructibles::cargar_de(&crate::destructibles::pruebas::bt3e(&[(hp, tipo, -1, 0, 0)])));
        tomar_tocados();
    }

    #[test]
    fn la_bola_de_dragon_sale_de_lo_que_rompe_el_jugador() {
        use crate::destructibles::*;
        let _c = CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        // las bolas 1, 2 y 4 ya están: falta la 3. `tirada`: una de cada ocho
        let rompe = |tipo: u32, bits: u32, con_el_cuerpo: bool, tirada: u32| {
            con_objeto(5, tipo);
            esconder_bola(bits);
            olvidar_roto();
            if con_el_cuerpo { luchador(1, true, false, [0.0; 3]); } else { golpear(0, DANO_TECNICA, [0.0; 3]); }
            let r = (buscar_bola(tirada), bola_encontrada());
            assert!(!buscar_bola(0), "cada objeto se mira una vez");
            quitar();
            r
        };
        assert_eq!(rompe(0x2000_0100, 0b1011, true, 0x800), (true, 3));
        assert_eq!(rompe(0x2000_0100, 0b1011, true, 0x100), (false, 0), "no ha tocado");
        assert_eq!(rompe(0x100, 0b1011, true, 0), (false, 0), "no esconde nada");
        assert_eq!(rompe(0x2000_0100, 0x7F, true, 0), (false, 0), "ya están las siete");
        assert_eq!(rompe(0x2000_0100, 0, false, 0), (false, 0), "con una técnica no cuenta");
        esconder_bola(0x7F);
    }

    #[test]
    fn el_que_sale_despedido_atraviesa_lo_que_rompe() {
        let _c = CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        // de un lado al otro de la pared rompible (x = 3) y de la que queda rota detrás (3.5), en un paso o en los dos medios
        for (lanzado, llega) in [(true, 3.0), (false, 2.6)] {
            con_objeto(5, 0x100);
            fijar_rompibles(crate::destructibles::rompibles(false, lanzado));
            let (p, _) = mover_esfera([1.0, 1.0, 0.0], [5.0, 1.0, 0.0], 0.41);
            fijar_rompibles(0);
            assert!((p[0] - llega).abs() < 0.2, "{p:?}");
            assert_eq!(tomar_tocados(), 1);
            quitar();
        }
    }

    #[test]
    fn la_tecnica_que_atraviesa_rompe_los_objetos() {
        let _c = CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        con_objeto(5, 0x100);
        let (a, b) = ([1.0, 1.0, 0.0], [8.0, 1.0, 0.0]);
        golpear_objetos(a, [2.0, 1.0, 0.0], 0.1, crate::destructibles::DANO_TECNICA);
        assert_eq!(crate::destructibles::rotos(), 0, "no llega");
        golpear_objetos(a, b, 0.1, crate::destructibles::DANO_KI);
        assert_eq!(crate::destructibles::rotos(), 0, "aguanta");
        golpear_objetos(a, b, 0.1, crate::destructibles::DANO_TECNICA);
        assert_eq!(crate::destructibles::rotos(), 1);
        quitar();
    }

    #[test]
    fn el_objeto_choca_entero_y_roto_con_su_malla() {
        let _c = CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        con_objeto(5, 0x100);
        let x = |r: Option<(f32, [f32; 3])>| r.unwrap().1[0];
        let (a, b) = ([0.0, 1.0, 0.0], [8.0, 1.0, 0.0]);
        assert!((x(barrer_esfera(a, b, 0.1, false)) - 2.9).abs() < 1e-3);
        let (p, toco) = mover_esfera(a, [2.9, 1.0, 0.0], 0.4);
        assert!(toco && (p[0] - 2.6).abs() < 1e-3);
        assert_eq!(tomar_tocados(), 1);
        assert_eq!(tomar_tocados(), 0);
        assert_eq!(crate::destructibles::luchador(1, true, false, [0.0; 3]), Some(0));
        assert!((x(barrer_esfera(a, b, 0.1, false)) - 3.4).abs() < 1e-3);
        mover_esfera(a, [3.4, 1.0, 0.0], 0.4);
        assert_eq!(tomar_tocados(), 0, "lo roto no cuenta como objeto");
        crate::destructibles::quitar();
    }

    #[test]
    fn el_disparo_gasta_el_objeto_y_sigue_al_romperlo() {
        let _c = CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        con_objeto(2, 0x100);
        let (a, b) = ([0.0, 1.0, 0.0], [3.2, 1.0, 0.0]);
        assert!(barrer_disparo(a, b, 0.1, crate::destructibles::DANO_KI).is_some());
        assert!(barrer_disparo(a, b, 0.1, crate::destructibles::DANO_KI).is_none());
        assert_eq!(crate::destructibles::rotos(), 1);
        con_objeto(20, 0x100);
        assert!(barrer_disparo(a, b, 0.1, crate::destructibles::DANO_TECNICA).is_none());
        crate::destructibles::quitar();
    }

    #[test]
    fn pared() {
        let _c = CERROJO.lock().unwrap();
        assert!(cargar_de(&bt3c(&pared_x(1.0, 4.0, 4.0, 0x10))));
        let (c, toco) = mover_esfera([0.0, 1.0, 0.0], [2.0, 1.0, 0.0], 0.41);
        assert!(toco);
        assert!((c[0] - 0.59).abs() < 1e-3, "{:?}", c);
    }

    #[test]
    fn mover_rapido_no_atraviesa() {
        let _c = CERROJO.lock().unwrap();
        assert!(cargar_de(&bt3c(&pared_x(1.5, 4.0, 4.0, 0x10))));
        let (c, toco) = mover_esfera([0.0, 1.0, 0.0], [3.0, 1.0, 0.0], 0.41);
        assert!(toco);
        assert!(c[0] <= 1.09 + 1e-4, "{:?}", c);
    }

    #[test]
    fn barrido() {
        let _c = CERROJO.lock().unwrap();
        assert!(cargar_de(&bt3c(&pared_x(0.0, 6.0, 6.0, 0x10))));
        let (f, p) = barrer_esfera([-5.0, 1.0, 0.0], [5.0, 1.0, 0.0], 0.2, false).unwrap();
        assert!((f - 0.48).abs() < 1e-3 && (p[0] + 0.2).abs() < 1e-3, "{} {:?}", f, p);
        assert!(barrer_esfera([5.0, 1.0, 0.0], [-5.0, 1.0, 0.0], 0.2, false).is_none());
        assert!(cargar_de(&bt3c(&pared_x(0.0, 6.0, 6.0, 0x0400_0010))));
        assert!(barrer_esfera([-5.0, 1.0, 0.0], [5.0, 1.0, 0.0], 0.2, true).is_none());
        assert!(barrer_esfera([-5.0, 1.0, 0.0], [5.0, 1.0, 0.0], 0.2, false).is_some());
        assert!(cargar_de(&bt3c(&pared_x(0.0, 6.0, 4.0, 0x10))));
        let (_, p) = barrer_esfera([-5.0, 1.0, 4.1], [5.0, 1.0, 4.1], 0.2, false).unwrap();
        assert!((p[0] + (0.2f32 * 0.2 - 0.1 * 0.1).sqrt()).abs() < 1e-3, "{:?}", p);
    }

    #[test]
    fn barrido_esquina() {
        // la línea pasa a (0.1, 0.1) de la esquina (0, 6, 4) y fuera de los dos lados que la forman: solo la esquina
        let _c = CERROJO.lock().unwrap();
        assert!(cargar_de(&bt3c(&pared_x(0.0, 6.0, 4.0, 0x10))));
        let (_, p) = barrer_esfera([-5.0, 6.1, 4.1], [5.0, 6.1, 4.1], 0.2, false).unwrap();
        assert!((p[0] + (0.2f32 * 0.2 - 0.02).sqrt()).abs() < 1e-3, "{:?}", p);
    }

    #[test]
    fn suelo_en_arista() {
        let _c = CERROJO.lock().unwrap();
        assert!(cargar_de(&bt3c(&suelo_plano(1.5))));
        let (y, n) = suelo(0.0, 0.0, 10.0).unwrap();
        assert!((y - 1.5).abs() < 1e-5 && n[1] > 0.99);
        assert!(suelo(0.0, 0.0, 1.0).is_none());
        assert!(suelo(1.0, -1.0, 10.0).is_some() && suelo(-3.9, 3.9, 10.0).is_some());
    }

    #[test]
    fn fuera_de_rejilla() {
        let _c = CERROJO.lock().unwrap();
        assert!(cargar_de(&bt3c(&suelo_plano(0.0))));
        assert!(suelo(1000.0, 1000.0, 50.0).is_none());
        assert!(suelo(-1000.0, -1000.0, 50.0).is_none());
        let (c, toco) = mover_esfera([1000.0, 0.0, 1000.0], [1001.0, 0.0, 1000.0], 0.41);
        assert!(!toco && c == [1001.0, 0.0, 1000.0]);
        assert!(barrer_esfera([1000.0, 0.0, 1000.0], [1001.0, 0.0, 1000.0], 0.2, false).is_none());
    }

    #[test]
    fn cabecera_mala() {
        let _c = CERROJO.lock().unwrap();
        let bien = bt3c(&suelo_plano(0.0));
        let mut b = bien.clone();
        b[0] = b'X';
        assert!(!cargar_de(&b) && !activa());
        let mut b = bien.clone();
        b[4] = 2;
        assert!(!cargar_de(&b));
        assert!(!cargar_de(&bien[..bien.len() - 8]));
        let mut b = bien.clone();
        b[12] = 0xFF; // triángulos de más: no caben
        b[13] = 0xFF;
        assert!(!cargar_de(&b));
        assert!(cargar_de(&bien) && activa());
        unsafe { *(&raw mut USAR) = false };
        assert!(!activa() && suelo(0.0, 0.0, 5.0).is_none());
        unsafe { *(&raw mut USAR) = true };
    }

    /// El segmento de la IA: el extremo justo en el suelo cuenta (ColSeg_TestTri los incluye), a un milímetro no, y a ras del suelo o
    /// saliendo por detrás tampoco.
    #[test]
    fn segmento_como_el_del_juego() {
        let _c = CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        let s = 20.0;
        let suelo = [[[-s, 0.0, -s], [-s, 0.0, s], [s, 0.0, s]], [[-s, 0.0, -s], [s, 0.0, s], [s, 0.0, -s]]];
        assert!(cargar_de(&bt3c(&suelo.map(|t| (t, 0)))));
        assert!(segmento_cortado([1.0, 1.0, 0.5], [3.0, -1.0, 2.0]));
        assert!(segmento_cortado([1.0, 1.0, 0.5], [3.0, 0.0, 2.0]));
        assert!(!segmento_cortado([1.0, 1.0, 0.5], [3.0, 0.001, 2.0]));
        assert!(!segmento_cortado([1.0, 0.0, 0.5], [3.0, 0.0, 2.0]));
        assert!(!segmento_cortado([1.0, -1.0, 0.5], [3.0, 1.0, 2.0]));
        assert!(!segmento_cortado([30.0, 1.0, 0.5], [31.0, -1.0, 2.0]));
        quitar();
    }
}
