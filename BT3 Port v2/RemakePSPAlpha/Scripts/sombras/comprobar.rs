//! Mide y comprueba las sombras ligeras hechas con Blender (sombras.sh), con el mismo código con que el juego carga los modelos.
//!
//!     comprobar base <assets> <trabajo> <modelo>...        lo que dibuja hoy el juego: <trabajo>/<modelo>.base
//!     comprobar mirar <assets> <suelos> <modelo>...        compara la de antes y la nueva con el modelo entero; error si alguna no vale
//!
//! Con HUECOS=<carpeta>, `mirar` deja en <modelo>.huecos los triángulos del modelo que tapaban los agujeros de la nueva (`triángulo píxeles`). SEMILLA=<n>:
//! otras posturas.
//!
//! `.base`: por línea, `total <triángulos>` y, por lote, `<vértices en el archivo> <triángulos de ahora> <vértices que caben> <k>`.
//! Escrito por Claude a petición del usuario.
#![allow(dead_code)]
#[path = "../../Logic/src/graficos/sombra_simple.rs"]
mod sombra_simple;
#[path = "../../Logic/src/graficos/tiras.rs"]
mod tiras;
#[path = "../../Logic/src/graficos/vertices16.rs"]
mod vertices16;
use std::fmt::Write;
use std::hash::{DefaultHasher, Hash, Hasher};

type V3 = [f32; 3];
#[derive(Clone, Copy)]
struct Vert { w: [f32; 2], p: V3 }
struct Lote { nodo: usize, padre: usize, nv: usize, cabe: usize, k: f32, entero: Vec<Vert>, ahora: Vec<Vert> }
struct Nodo { padre: i32, origen: V3 }
struct Modelo { lotes: Vec<Lote>, nodos: Vec<Nodo> }

fn u32_(b: &[u8], o: usize) -> usize { u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize }
fn f32_(b: &[u8], o: usize) -> f32 { f32::from_le_bytes(b[o..o + 4].try_into().unwrap()) }
fn u16_(b: &[u8], o: usize) -> usize { u16::from_le_bytes([b[o], b[o + 1]]) as usize }

/// Vértices de 10 B (pesos u16 x 2, posición s16 x 3) con la escala `k`.
fn de10(b: &[u8], k: f32) -> Vec<Vert> {
    b.chunks_exact(10).map(|v| Vert {
        w: [0, 2].map(|o| u16_(v, o) as f32 / 32768.0),
        p: [4, 6, 8].map(|o| u16_(v, o) as u16 as i16 as f32 / 32768.0 * k),
    }).collect()
}

/// El modelo como lo deja `modelo::trabajar`: a_tiras, a_16 y a_ligera.
fn leer(assets: &str, nombre: &str) -> Modelo {
    let a = std::fs::read(format!("{assets}/{nombre}.bin")).unwrap();
    let s = std::fs::read(format!("{assets}/{nombre}_sombra.bin")).ok();
    let (ntex, nlotes, nn, no) = (u32_(&a, 8), u32_(&a, 12), u32_(&a, 20), u32_(&a, 24));
    let nodos = (0..nn).map(|i| {
        let o = no + i * 32;
        Nodo { padre: u32_(&a, o + 4) as i32, origen: [20, 24, 28].map(|d| f32_(&a, o + d)) }
    }).collect();
    let mut lotes = Vec::new();
    for l in 0..nlotes {
        let o = 48 + ntex * 16 + l * 16;
        let (nv, vo) = (u32_(&a, o + 4), u32_(&a, o + 8));
        let mut v = a[vo..vo + nv * 28].to_vec();
        let entero = v.chunks_exact(28).map(|v| Vert { w: [f32_(v, 0), f32_(v, 4)], p: [f32_(v, 16), f32_(v, 20), f32_(v, 24)] }).collect();
        let mut tmp: Vec<u8> = Vec::new();
        let so = s.as_ref().map(|s| u32_(s, 48 + l * 12 + 8));
        for i in 0..nv {
            tmp.extend(&v[i * 28..i * 28 + 28]);
            if let (Some(s), Some(so)) = (&s, so) { tmp.extend(&s[so + i * 32..so + i * 32 + 32]); }
        }
        let tam = if s.is_some() { 60 } else { 28 };
        let mut idx = vec![0u16; nv];
        let (mut n, mut tira) = (nv, false);
        if let Some(k) = tiras::de_lista(&tmp, tam, &mut idx) {
            tiras::aplicar(&mut v, 28, &idx[..k], &mut tmp);
            (n, tira) = (k, true);
        }
        let (mut cabe, mut k, mut ahora) = (0, 1.0, Vec::new());
        if let Some(p) = vertices16::base_a_16(&mut v, n) {
            k = p[0];
            let h = vertices16::pos_params(n) + vertices16::TAM_PARAMS;
            if h + 4 <= n * 28 {
                cabe = (n * 28 - h - 4) / 10;
                let (d, hueco) = v[..n * 28].split_at_mut(h);
                ahora = match sombra_simple::simplificar(d, n, tira, k, &mut hueco[4..]) {
                    Some(m) => de10(&hueco[4..4 + m * 10], k),
                    None => { eprintln!("{nombre}: el lote {l} se dibuja hoy entero"); Vec::clone(&entero) }
                };
            } else {
                ahora = Vec::clone(&entero);
            }
        }
        lotes.push(Lote { nodo: u16_(&a, o + 12), padre: u16_(&a, o + 14), nv, cabe, k, entero, ahora });
    }
    Modelo { lotes, nodos }
}

/// La sombra nueva, leída y mirada como en `modelo::suelo_blender`.
fn nueva(ruta: &str, m: &Modelo, bytes: usize) -> Result<Vec<Vec<Vert>>, String> {
    let b = std::fs::read(ruta).map_err(|e| e.to_string())?;
    let s = sombra_simple::Suelo::leer(&b, m.lotes.len(), bytes).ok_or("no es de este modelo")?;
    let igual = |a: &Vert, b: &Vert| a.p == b.p && a.w == b.w;
    s.lotes().zip(&m.lotes).enumerate().map(|(l, ((c, v), x))| {
        let (tira, n) = (c & sombra_simple::TIRA != 0, v.len() / 10);
        if c != 0 && (n > x.cabe || s.escala(l) != x.k) { return Err(format!("lote {l}: {n} vértices, caben {}", x.cabe)); }
        let v = de10(v, x.k);
        // de la tira, solo los triángulos de verdad
        Ok(if c == 0 { x.entero.clone() } else if tira {
            v.windows(3).filter(|t| !igual(&t[0], &t[1]) && !igual(&t[1], &t[2]) && !igual(&t[0], &t[2])).flatten().copied().collect()
        } else { v })
    }).collect()
}

struct Azar(u64);
impl Azar {
    fn n(&mut self) -> f32 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0
    }
}
type M = [[f32; 3]; 3];
fn por(a: &M, b: &M) -> M { std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum())) }
fn ap(a: &M, v: V3) -> V3 { std::array::from_fn(|i| (0..3).map(|k| a[i][k] * v[k]).sum()) }
fn giro(e: V3) -> M {
    let ((sx, cx), (sy, cy), (sz, cz)) = (e[0].sin_cos(), e[1].sin_cos(), e[2].sin_cos());
    por(&por(&[[cz, -sz, 0.0], [sz, cz, 0.0], [0.0, 0.0, 1.0]], &[[cy, 0.0, sy], [0.0, 1.0, 0.0], [-sy, 0.0, cy]]),
        &[[1.0, 0.0, 0.0], [0.0, cx, -sx], [0.0, sx, cx]])
}

/// Una pose: cada hueso, girado hasta `t` radianes sobre su origen; y todo el cuerpo, hacia cualquier lado.
fn pose(m: &Modelo, a: &mut Azar, t: f32) -> Vec<(M, V3)> {
    let g = giro([a.n() * 3.14, a.n() * 3.14, a.n() * 3.14]);
    let mut r: Vec<(M, V3)> = Vec::new();
    for n in &m.nodos {
        let (pm, pt) = if n.padre < 0 { (g, [0.0; 3]) } else { r[n.padre as usize] };
        let q = giro([a.n() * t, a.n() * t, a.n() * t]);
        let mm = por(&pm, &q);
        let (x, y) = (ap(&pm, n.origen), ap(&mm, n.origen));
        r.push((mm, std::array::from_fn(|i| pt[i] + x[i] - y[i])));
    }
    r
}

const L: usize = 128;
/// Con `que`, además, qué triángulos (contados por todos los lotes) tapan algún píxel de esos.
fn pintar(lotes: &[(usize, usize, &Vec<Vert>)], h: &[(M, V3)], caja: ([f32; 2], f32), mut que: Option<(&[bool], &mut Vec<u32>)>) -> Vec<bool> {
    let mut im = vec![false; L * L];
    let mut n = 0;
    for (a, b, vs) in lotes {
        let p: Vec<[f32; 2]> = vs.iter().map(|v| {
            let f = |n: usize| { let q = ap(&h[n].0, v.p); [q[0] + h[n].1[0], q[1] + h[n].1[1]] };
            let (x, y) = (f(*a), f(*b));
            std::array::from_fn(|i| (v.w[0] * x[i] + v.w[1] * y[i] - caja.0[i]) * caja.1)
        }).collect();
        for t in p.chunks_exact(3) {
            n += 1;
            let e = |a: [f32; 2], b: [f32; 2], x: f32, y: f32| (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]);
            let s = e(t[0], t[1], t[2][0], t[2][1]);
            if s == 0.0 { continue; }
            let r = |i: usize| (t.iter().map(|q| q[i]).fold(f32::MAX, f32::min).max(0.0) as usize,
                                (t.iter().map(|q| q[i]).fold(f32::MIN, f32::max).max(0.0) as usize + 1).min(L));
            let ((x0, x1), (y0, y1)) = (r(0), r(1));
            for y in y0..y1 { for x in x0..x1 {
                let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
                if (0..3).all(|i| e(t[i], t[(i + 1) % 3], cx, cy) * s >= 0.0) {
                    im[y * L + x] = true;
                    if let Some((g, c)) = &mut que { if g[y * L + x] { c[n - 1] += 1; } }
                }
            } }
        }
    }
    im
}

/// `n` crecida `r` píxeles hacia todos los lados.
fn crecer(n: &[bool], r: i32) -> Vec<bool> {
    (0..L * L).map(|i| {
        let (x, y) = ((i % L) as i32, (i / L) as i32);
        (y - r..=y + r).any(|v| (x - r..=x + r).any(|u| u >= 0 && v >= 0 && u < L as i32 && v < L as i32 && n[v as usize * L + u as usize]))
    }).collect()
}

/// Agujeros de `n`, píxel a píxel: los huecos encerrados donde el modelo entero `f` no tiene ninguno, y las grietas de hasta 4 píxeles que llegan al borde
/// (a más de uno del contorno de `f`). Aparte, cuántos son de los encerrados. Lo que solo recorta el contorno, o agranda un hueco que ya tiene el modelo, no cuenta.
fn agujeros(f: &[bool], n: &[bool]) -> (Vec<bool>, usize) {
    let mut sal = vec![false; L * L];
    let mut visto = n.to_vec();
    let mut fuera = vec![false; L * L];
    for ini in 0..L * L {               // el primero es el de fuera: la silueta no llega a las esquinas
        if visto[ini] { continue; }
        visto[ini] = true;
        let mut trozo = vec![ini];
        let mut k = 0;
        while k < trozo.len() {
            let (x, y) = (trozo[k] % L, trozo[k] / L);
            k += 1;
            for (u, v) in [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)] {
                if u < L && v < L && !visto[v * L + u] {
                    visto[v * L + u] = true;
                    trozo.push(v * L + u);
                }
            }
        }
        let suyo = trozo.iter().all(|&i| f[i]);
        for i in trozo { if ini == 0 { fuera[i] = true; } else if suyo { sal[i] = true; } }
    }
    let dentro = sal.iter().filter(|b| **b).count();
    let no = |v: Vec<bool>| -> Vec<bool> { v.iter().map(|b| !b).collect() };
    let cerrado = no(crecer(&no(crecer(n, 2)), 2));
    let hondo = no(crecer(&no(f.to_vec()), 1));
    (0..L * L).for_each(|i| sal[i] |= f[i] && fuera[i] && cerrado[i] && hondo[i]);
    (sal, dentro)
}

/// Lo que se ve de la página en el suelo: con el filtro y el corte de alfa de la sombra ligera (modelo::sombra_suelo), un punto queda oscuro si lo está
/// alguno de los cuatro píxeles que lo rodean.
fn en_el_suelo(n: &[bool]) -> Vec<bool> {
    (0..L * L).map(|i| {
        let (x, y) = (i % L, i / L);
        n[i] || x + 1 < L && n[i + 1] || y + 1 < L && (n[i + L] || x + 1 < L && n[i + L + 1])
    }).collect()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut malos = 0;
    for n in &a[4..] {
        let m = leer(&a[2], n);
        let total: usize = m.lotes.iter().map(|l| l.ahora.len() / 3).sum();
        if a[1] == "base" {
            let mut s = format!("total {total}\n");
            for l in &m.lotes { writeln!(s, "{} {} {} {:e}", l.nv, l.ahora.len() / 3, l.cabe, l.k).unwrap(); }
            std::fs::write(format!("{}/{n}.base", a[3]), s).unwrap();
            // los trajes que solo cambian de textura tienen la misma forma: la misma suma
            let mut h = DefaultHasher::new();
            for l in &m.lotes {
                (l.nodo, l.padre, l.nv, l.cabe, l.k.to_bits(), l.ahora.len()).hash(&mut h);
                l.entero.iter().for_each(|v| (v.w.map(f32::to_bits), v.p.map(f32::to_bits)).hash(&mut h));
            }
            m.nodos.iter().for_each(|x| (x.padre, x.origen.map(f32::to_bits)).hash(&mut h));
            println!("{n} {} {total} {:016x}", m.lotes.iter().map(|l| l.nv / 3).sum::<usize>(), h.finish());
            continue;
        }
        let nu = match nueva(&format!("{}/{n}_suelo.bin", a[3]), &m, std::fs::metadata(format!("{}/{n}.bin", a[2])).unwrap().len() as usize) {
            Ok(x) => x,
            Err(e) => { println!("{n} MAL {e}"); malos += 1; continue; }
        };
        let tn: usize = nu.iter().map(|l| l.len() / 3).sum();
        let mut az = Azar(0x9E37_79B9_7F4A_7C15 ^ std::env::var("SEMILLA").map_or(0, |s| s.parse::<u64>().unwrap() * 0x1234_5678_9ABC_DEF1));
        let (mut u, mut ea, mut en, mut pa, mut pn) = (0usize, 0usize, 0usize, 0f32, 0f32);
        let (mut ha, mut hn, mut da_, mut dn_, mut vd, mut vt) = (0, 0, 0, 0, 0, 0);
        let mut tapan = vec![0u32; m.lotes.iter().map(|l| l.entero.len() / 3).sum()];
        for i in 0..24 {
            let h = pose(&m, &mut az, if i < 4 { 0.0 } else { 0.5 });
            let ll = |q: u8| -> Vec<(usize, usize, &Vec<Vert>)> {
                m.lotes.iter().zip(&nu).map(|(l, x)| (l.nodo, l.padre, if q == 0 { &l.entero } else if q == 1 { &l.ahora } else { x })).collect()
            };
            let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
            for l in &m.lotes { for v in &l.entero { let q = ap(&h[l.nodo].0, v.p); for k in 0..2 {
                lo[k] = lo[k].min(q[k] + h[l.nodo].1[k]); hi[k] = hi[k].max(q[k] + h[l.nodo].1[k]);
            } } }
            let lado = (hi[0] - lo[0]).max(hi[1] - lo[1]) * 1.1;
            let caja = ([0, 1].map(|k| (lo[k] + hi[k] - lado) * 0.5), L as f32 / lado);
            let (f, x, y) = (pintar(&ll(0), &h, caja, None), pintar(&ll(1), &h, caja, None), pintar(&ll(2), &h, caja, None));
            let s = f.iter().filter(|q| **q).count();
            let (da, dn) = (f.iter().zip(&x).filter(|(a, b)| a != b).count(), f.iter().zip(&y).filter(|(a, b)| a != b).count());
            u += s; ea += da; en += dn;
            let (g, d) = agujeros(&f, &y);
            let (gx, dx) = agujeros(&f, &x);
            da_ += dx; dn_ += d;
            let v = agujeros(&en_el_suelo(&f), &en_el_suelo(&y));
            vd += v.1; vt += v.0.iter().filter(|b| **b).count();
            ha += gx.iter().filter(|b| **b).count(); {
                let k = g.iter().filter(|b| **b).count();
                hn += k;
                if k > 0 { pintar(&ll(0), &h, caja, Some((&g, &mut tapan))); }
            }
            pa = pa.max(da as f32 / s as f32); pn = pn.max(dn as f32 / s as f32);
            if let Ok(d) = std::env::var("DIBUJOS") {
                if i % 4 == 1 {
                    let mut o = format!("P5\n{} {L}\n255\n", L * 7).into_bytes();
                    for yy in 0..L { for im in [&f, &x, &y, &g, &en_el_suelo(&f), &en_el_suelo(&y), &v.0] { o.extend(im[yy * L..yy * L + L].iter().map(|b| if *b { 0u8 } else { 230 })); } }
                    std::fs::write(format!("{d}/{n}_{i}.pgm"), o).unwrap();
                }
            }
        }
        if let Ok(d) = std::env::var("HUECOS") {
            let t: Vec<String> = tapan.iter().enumerate().filter(|x| *x.1 > 0).map(|x| format!("{} {}", x.0, x.1)).collect();
            std::fs::write(format!("{d}/{n}.huecos"), t.join("\n")).unwrap();
        }
        let mal = tn * 10 > total * 11;
        malos += mal as i32;
        println!("{n} {} triangulos {total} -> {tn} ({:+.1} %) error {:.2} % -> {:.2} % peor {:.2} % -> {:.2} % encerrados {da_} -> {dn_} agujeros {ha} -> {hn} vistos {vd} {vt}", if mal { "MAL" } else { "ok" },
                 (tn as f32 / total as f32 - 1.0) * 100.0, ea as f32 / u as f32 * 100.0, en as f32 / u as f32 * 100.0, pa * 100.0, pn * 100.0);
    }
    if malos > 0 { println!("{malos} MAL"); std::process::exit(1); }
}
