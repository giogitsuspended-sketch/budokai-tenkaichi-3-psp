//! Terreno en vértices seguidos (Docs/port/GE_OPTIMIZACION_DISENO.md; optimización del port, no del juego). El archivo trae la
//! malla por índices, y con ellos el GE salta por la RAM en cada vértice: en la PSP real costaba de 3 a 12 ms por cuadro
//! (Docs/escenarios/RENDIMIENTO_ESCENARIOS.md). `escenario.rs` la guarda al cargar en el orden de dibujo (24 B, `Vf`); los índices
//! quedan solo para que la CPU transforme cada vértice una vez (`primeros`). Opción del menú: una copia compacta (16 B, `V16`)
//! para lo que dibuja el GE.
//!
//! Compacto: la posición es s16 sobre una rejilla de `paso` metros, la misma en todo el escenario, y el origen de cada
//! tesela va a metros enteros (múltiplo del paso y exacto en los flotantes de 24 bits del GE): un vértice que comparten
//! dos teselas cae en el mismo sitio desde las dos.
//! Escrito por Claude, petición del usuario del 22-12-2026.

/// Vértices con los que el GE lee el terreno opaco (grupo 2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lectura {
    /// 24 B
    Seguido,
    /// 16 B
    Seguido16,
}

/// El vértice de `escenario::V` con la posición junta.
#[repr(C, align(4))]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Vf {
    pub u: f32,
    pub v: f32,
    pub color: u32,
    pub p: [f32; 3],
}

#[repr(C, align(4))]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct V16 {
    pub u: u16,
    pub v: u16,
    pub color: u32,
    pub p: [i16; 3],
    pub _r: i16,
}

/// sceGuTexScale / sceGuTexOffset de un lote compacto: uv = q / 32768 × escala + desp.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Uv {
    pub escala: [f32; 2],
    pub desp: [f32; 2],
}

/// Paso de partida de la rejilla (m).
pub const PASO: f32 = 1.0 / 256.0;
/// Repeticiones de textura dentro de un lote que aún caben en 16 bits con precisión de sobra.
pub const UV_MAX: f32 = 32.0;

fn entero(x: f32) -> i32 {
    // redondeo al más cercano, simétrico (core no trae round estable para f32)
    (if x < 0.0 { x - 0.5 } else { x + 0.5 }) as i32
}

/// La posición en la rejilla de `paso` metros.
pub fn redondear(p: [f32; 3], paso: f32) -> [f32; 3] {
    p.map(|x| entero(x / paso) as f32 * paso)
}

/// Origen de la tesela de centro `c`: a metros enteros.
pub fn origen(c: [f32; 3]) -> [f32; 3] {
    c.map(|x| entero(x) as f32)
}

/// ¿`p` cabe en s16 desde `origen`?
pub fn cabe(p: [f32; 3], origen: [f32; 3], paso: f32) -> bool {
    (0..3).all(|k| (p[k] - origen[k]).abs() <= 32767.0 * paso)
}

/// Los vértices de `ix` en su orden; devuelve cuántos.
pub fn seguido(v: &[Vf], ix: &[u16], out: &mut [Vf]) -> usize {
    for (o, &i) in out.iter_mut().zip(ix) {
        *o = v[i as usize];
    }
    ix.len()
}

/// Escala y desplazamiento del uv del lote; None si se repite más de `UV_MAX`.
pub fn uv_de(v: &[Vf]) -> Option<Uv> {
    let (mut min, mut max) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
    for w in v {
        for (k, x) in [w.u, w.v].into_iter().enumerate() {
            min[k] = min[k].min(x);
            max[k] = max[k].max(x);
        }
    }
    let rango = [max[0] - min[0], max[1] - min[1]];
    // el GE lee u16 / 32768: hasta 1.99 para no pasar de 65535 al redondear
    rango.iter().all(|r| *r <= UV_MAX).then(|| Uv { escala: rango.map(|r| if r > 0.0 { r / 1.99 } else { 1.0 }), desp: min })
}

/// Los vértices `v` compactos; devuelve cuántos.
pub fn seguido16(v: &[Vf], origen: [f32; 3], paso: f32, uv: &Uv, out: &mut [V16]) -> usize {
    let q = |x: f32, k: usize| entero((x - uv.desp[k]) / uv.escala[k] * 32768.0).clamp(0, 65535) as u16;
    for (o, w) in out.iter_mut().zip(v) {
        *o = V16 {
            u: q(w.u, 0),
            v: q(w.v, 1),
            color: w.color,
            // cada punto a la rejilla del mundo y luego la resta: exacta, los dos son múltiplos del paso
            p: core::array::from_fn(|k| (entero(w.p[k] / paso) - entero(origen[k] / paso)) as i16),
            _r: 0,
        };
    }
    v.len()
}

/// Escala de la matriz de modelo (el GE lee s16 / 32768).
pub fn escala_modelo(paso: f32) -> f32 {
    32768.0 * paso
}

/// Por lote: su `LoteSeguido` (32 B), sus órdenes del GE (hasta 168 B) y la alineación a 64 B de unas y otros.
const EXTRA_LOTE: usize = 288;

/// Dónde están los vértices seguidos de un lote (v = 0: sigue con 24 B) y, compactos, su uv y su origen.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoteSeguido {
    pub v: u32,
    pub uv: Uv,
    pub o: [f32; 3],
}

/// Para cada vértice de la malla con índices, dónde sale por primera vez en los seguidos (0 si nadie lo usa).
pub fn primeros(ix: &[u16], out: &mut [u16]) {
    out.fill(0);
    for (k, &i) in ix.iter().enumerate().rev() {
        out[i as usize] = k as u16;
    }
}

/// Sitio de un lote de `nv` vértices y `ni` índices, alineado a 16: vértices seguidos, índices (desde .0), `primeros`
/// (desde .1) y total (.2).
pub fn tam_lote(nv: usize, ni: usize) -> (usize, usize, usize) {
    let a = |n: usize| (n + 15) & !15;
    let ix = a(ni * 24);
    let pr = ix + a(ni * 2);
    (ix, pr, pr + a(nv * 2))
}

/// ¿Puede algún lote de la tesela pasar por la CPU? No si no tiene hijas y todos sus trozos son seguros (`prueba` 0): `dibujar`
/// siempre la manda entera al GE, y los índices y `primeros` de sus lotes no se leen nunca.
pub fn pasa_por_cpu(hijas: u16, prueba: f32) -> bool {
    hijas > 0 || prueba != 0.0
}

/// ¿Se carga un lote del grupo `grupo`? El 2 siempre; los mezclados (3, 4 y 5), solo si se van a dibujar.
pub fn se_carga(grupo: u8, mezclados: bool) -> bool {
    grupo == 2 || mezclados
}

/// Bytes de un lote en memoria: sus vértices seguidos y, `con_indices`, sus índices y `primeros` (`tam_lote`).
pub fn bytes_lote(nv: usize, ni: usize, con_indices: bool) -> usize {
    let (ix, _, total) = tam_lote(nv, ni);
    if con_indices { total } else { ix }
}

/// Distancia al centro `c` de un grupo de teselas desde la que todas están más lejos que su límite (centro, límite).
pub fn lim_grupo(c: [f32; 3], teselas: impl Iterator<Item = ([f32; 3], f32)>) -> f32 {
    teselas.fold(0.0f32, |m, (p, u)| {
        let d = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
        m.max(crate::sqrt(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]) + u)
    }) + 0.01
}

/// Triángulos seguidos que se pueden dibujar de una vez.
#[derive(Default)]
pub struct Racha {
    ini: usize,
    n: usize,
}

impl Racha {
    /// Añade el triángulo `t`; si no sigue a los que hay, devuelve estos (primer vértice, vértices) y empieza con él.
    pub fn sumar(&mut self, t: usize) -> Option<(usize, usize)> {
        if self.n > 0 && self.ini + self.n == t {
            self.n += 1;
            return None;
        }
        let r = self.fin();
        (self.ini, self.n) = (t, 1);
        r
    }
    /// Los que quedan.
    pub fn fin(&mut self) -> Option<(usize, usize)> {
        let r = (self.n > 0).then_some((self.ini * 3, self.n * 3));
        self.n = 0;
        r
    }
}

/// Memoria de más para `tris` triángulos en `lotes` lotes: vértices y, por lote, sus órdenes del GE y la alineación.
pub fn bytes_extra(l: Lectura, tris: usize, lotes: usize) -> usize {
    match l {
        Lectura::Seguido => 0,
        Lectura::Seguido16 => tris * 48 + lotes * EXTRA_LOTE,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn v(u: f32, p: [f32; 3], color: u32) -> Vf {
        Vf { u, v: -u, color, p }
    }
    const F0: Vf = Vf { u: 0.0, v: 0.0, color: 0, p: [0.0; 3] };
    const S0: V16 = V16 { u: 0, v: 0, color: 0, p: [0; 3], _r: 0 };

    #[test]
    fn seguido_da_los_mismos_triangulos_en_orden() {
        let vs: [Vf; 4] = core::array::from_fn(|i| v(i as f32, [i as f32, 1.0, 2.0], i as u32));
        let ix = [0u16, 1, 2, 2, 1, 3];
        let mut out = [F0; 6];
        assert_eq!(seguido(&vs, &ix, &mut out), 6);
        for (k, &i) in ix.iter().enumerate() {
            assert_eq!(out[k], vs[i as usize]);
        }
    }

    #[test]
    fn el_vertice_compartido_por_dos_teselas_coincide() {
        let p = [63.9987f32, 1.2345, -32.0011];
        let uv = Uv { escala: [1.0; 2], desp: [0.0; 2] };
        let en = |o: [f32; 3]| {
            let mut out = [S0; 1];
            seguido16(&[v(0.0, p, 0)], o, PASO, &uv, &mut out);
            core::array::from_fn::<f32, 3, _>(|k| o[k] + out[0].p[k] as f32 * PASO)
        };
        let a = en([48.0, 0.0, -16.0]);
        assert_eq!(a, en([80.0, 0.0, -48.0]));
        assert_eq!(a, redondear(p, PASO));
        assert!((0..3).all(|k| (a[k] - p[k]).abs() <= PASO * 0.5 + 1e-5));
    }

    #[test]
    fn el_origen_va_a_metros_enteros() {
        assert_eq!(origen([12.6, -3.4, 0.2]), [13.0, -3.0, 0.0]);
    }

    #[test]
    fn cabe_hasta_el_limite() {
        assert!(cabe([127.9, 0.0, 0.0], [0.0; 3], PASO));
        assert!(!cabe([0.0, 0.0, -128.1], [0.0; 3], PASO));
        assert!(cabe([0.0, 0.0, -128.1], [0.0; 3], 2.0 * PASO));
    }

    #[test]
    fn uv16_vuelve_al_valor() {
        let us = [-7.25f32, 0.0, 3.3, 20.5];
        let vs = us.map(|u| v(u, [0.0; 3], 0));
        let uv = uv_de(&vs).unwrap();
        let mut out = [S0; 4];
        seguido16(&vs, [0.0; 3], PASO, &uv, &mut out);
        for (o, w) in out.iter().zip(&vs) {
            let (u, t) = (o.u as f32 / 32768.0 * uv.escala[0] + uv.desp[0], o.v as f32 / 32768.0 * uv.escala[1] + uv.desp[1]);
            assert!((u - w.u).abs() <= 27.75 / 60000.0 && (t - w.v).abs() <= 27.75 / 60000.0, "{u} {t} {w:?}");
        }
    }

    #[test]
    fn uv_muy_repetida_no_se_convierte() {
        assert!(uv_de(&[v(0.0, [0.0; 3], 0), v(33.0, [0.0; 3], 0)]).is_none());
        let uv = uv_de(&[v(2.5, [0.0; 3], 0); 3]).unwrap();
        let mut out = [S0; 1];
        seguido16(&[v(2.5, [0.0; 3], 0)], [0.0; 3], PASO, &uv, &mut out);
        assert!((out[0].u as f32 / 32768.0 * uv.escala[0] + uv.desp[0] - 2.5).abs() < 1e-5);
    }

    #[test]
    fn el_color_no_cambia() {
        let vs = [v(0.0, [0.0; 3], 0xFF12_3456), v(1.0, [0.0; 3], 0x80AB_CDEF)];
        let mut out = [S0; 2];
        assert_eq!(seguido16(&vs, [0.0; 3], PASO, &uv_de(&vs).unwrap(), &mut out), 2);
        assert_eq!([out[0].color, out[1].color], [0xFF12_3456, 0x80AB_CDEF]);
    }

    #[test]
    fn tamanos() {
        assert_eq!((core::mem::size_of::<Vf>(), core::mem::size_of::<V16>()), (24, 16));
        assert_eq!(escala_modelo(PASO), 128.0);
    }

    #[test]
    fn primeros_apunta_al_primer_uso() {
        let mut p = [9u16; 5];
        primeros(&[2, 0, 1, 1, 0, 4], &mut p);
        // el 3 no lo usa nadie: 0
        assert_eq!(p, [1, 2, 0, 0, 5]);
    }

    #[test]
    fn el_lote_guarda_seguidos_indices_y_primeros() {
        // 9 índices y 5 vértices: 216 -> 224, 18 -> 32, 10 -> 16
        assert_eq!(tam_lote(5, 9), (224, 256, 272));
        assert_eq!(tam_lote(0, 0), (0, 0, 0));
    }

    #[test]
    fn sin_indices_solo_quedan_los_vertices() {
        assert_eq!((bytes_lote(5, 9, true), bytes_lote(5, 9, false)), (272, 224));
        assert_eq!((bytes_lote(0, 0, true), bytes_lote(0, 0, false)), (0, 0));
    }

    #[test]
    fn solo_las_hojas_seguras_no_pasan_por_la_cpu() {
        assert!(!pasa_por_cpu(0, 0.0) && !pasa_por_cpu(0, -0.0));
        // con hijas que no caben en la pila del recorrido `dibujar` la manda a la CPU
        assert!(pasa_por_cpu(0, 3.5) && pasa_por_cpu(4, 0.0) && pasa_por_cpu(0, f32::NAN));
    }

    #[test]
    fn los_mezclados_se_cargan_solo_si_se_dibujan() {
        assert!((2..=5).all(|g| se_carga(g, true)));
        assert!(se_carga(2, false) && (3..=5).all(|g| !se_carga(g, false)));
    }

    #[test]
    fn rachas_seguidas_y_cortadas() {
        let mut r = Racha::default();
        assert_eq!((r.sumar(4), r.sumar(5), r.sumar(6)), (None, None, None));
        // un triángulo que no es el siguiente: sale la racha (primer vértice, vértices)
        assert_eq!(r.sumar(9), Some((12, 9)));
        assert_eq!(r.fin(), Some((27, 3)));
        assert_eq!(r.fin(), None);
    }

    #[test]
    fn desde_el_limite_del_grupo_todas_sus_teselas_estan_lejos() {
        // teselas: centro y distancia desde la que el GE las dibuja tal cual
        let ts = [([10.0f32, 0.0, 0.0], 30.0f32), ([-40.0, 0.0, 5.0], 20.0), ([0.0, 3.0, 0.0], 0.0)];
        let c = [0.0f32, 0.0, 0.0];
        let lim = lim_grupo(c, ts.into_iter());
        let d = |a: [f32; 3], b: [f32; 3]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
        for k in 0..360 {
            let a = (k as f32).to_radians();
            let ojo = [a.cos() * lim * 1.0001, 0.0, a.sin() * lim * 1.0001];
            assert!(ts.iter().all(|(p, u)| d(ojo, *p) > *u), "{k}");
        }
        // y no se pasa: la peor manda (40,3 + 20)
        assert!((lim - 60.31).abs() < 0.05, "{lim}");
    }

    #[test]
    fn bytes_extra_por_variante() {
        assert_eq!(bytes_extra(Lectura::Seguido, 100, 10), 0);
        assert_eq!(bytes_extra(Lectura::Seguido16, 100, 10), 7680);
    }
}
