//! Ver comprobar_pistas.sh. Escrito por Claude, 29-12-2026.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

#[path = "../../Logic/src/animacion/pista.rs"]
mod pista;

pub fn sqrt(x: f32) -> f32 {
    if x > 0.0 { x.sqrt() } else { 0.0 }
}
mod batalla {
    pub fn atan2(y: f32, x: f32) -> f32 {
        y.atan2(x)
    }
}
use pista::{Tramo, muestrear, prueba, traslacion};

fn u32le(b: &[u8], o: usize) -> usize {
    u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize
}
fn u16le(b: &[u8], o: usize) -> usize {
    u16::from_le_bytes(b[o..o + 2].try_into().unwrap()) as usize
}

/// Bpe_Decode, como en anim.rs.
fn bpe(s: &[u8]) -> Option<Vec<u8>> {
    let (size, end) = (u32le(s, 0), 8 + u32le(s, 4));
    if size > 0xC000 || end > s.len() {
        return None;
    }
    let (mut p, mut o) = (8, Vec::with_capacity(size));
    while p < end && o.len() <= size {
        let mut izq: [u8; 256] = std::array::from_fn(|i| i as u8);
        let mut der = [0u8; 256];
        let mut ch = 0;
        while ch < 256 {
            let mut n = s[p] as usize;
            p += 1;
            if n > 127 {
                ch += n - 127;
                n = 0;
            }
            if ch >= 256 {
                break;
            }
            for _ in 0..=n {
                if ch >= 256 {
                    break;
                }
                izq[ch] = s[p];
                p += 1;
                if izq[ch] as usize != ch {
                    der[ch] = s[p];
                    p += 1;
                }
                ch += 1;
            }
        }
        let bloque = (s[p] as usize) << 8 | s[p + 1] as usize;
        p += 2;
        for &x in &s[p..p + bloque] {
            let mut pila = vec![x];
            while let Some(v) = pila.pop() {
                if izq[v as usize] == v {
                    o.push(v);
                } else {
                    pila.push(der[v as usize]);
                    pila.push(izq[v as usize]);
                }
            }
        }
        p += bloque;
    }
    (o.len() == size).then_some(o)
}

#[derive(Default, Debug)]
struct Cuenta {
    movimientos: usize,
    /// Los que anim.rs tampoco abre.
    rechazados: usize,
    pistas: usize,
    claves: usize,
    desordenadas: usize,
    muestras: usize,
    distintas: usize,
    /// Muestras entre dos claves en las que valía el tramo guardado (avanzando medio fotograma por llamada).
    entre: usize,
    aciertos: usize,
    /// Claves que miraba antes la búsqueda.
    recorridas: usize,
}

fn mirar(b: &[u8], c: &mut Cuenta) {
    let mut tramos = vec![Tramo::NO; 71];
    for i in 0..u32le(b, 0).min(0x19E) {
        let o = u32le(b, 4 + i * 4);
        if o == 0 || o + 8 > b.len() || u32le(b, o) == 0 {
            continue;
        }
        let Some(mut m) = bpe(&b[o..]) else {
            c.rechazados += 1;
            continue;
        };
        m.resize(0xC000, 0);
        c.movimientos += 1;
        let largo = u16le(&m, 2);
        for id in 0..71 {
            let off = u16le(&m, 6 + id * 2) * 4;
            if off == 0 {
                continue;
            }
            let (solo, n) = (u16le(&m, off) & 1 != 0, u16le(&m, off + 2));
            c.pistas += 1;
            c.claves += n;
            let fr = |k: usize| if solo { u16le(&m, off + 4 + n * 8 + k * 2) } else { u32le(&m, off + 16 + k * 0x18) };
            c.desordenadas += (1..n).any(|k| fr(k) < fr(k - 1)) as usize;
            for x in 0..=(largo + 1) * 2 {
                let f = x as f32 * 0.5 + if x % 3 == 0 { 0.13 } else { 0.0 };
                let v = prueba::bits(prueba::vieja::muestrear(&m, off, f));
                let k = (0..n).find(|&k| f <= fr(k) as f32).unwrap_or(n);
                c.recorridas += k;
                if k > 0 && k < n {
                    c.entre += 1;
                    c.aciertos += tramos[id].sirve(k) as usize;
                }
                let nueva = prueba::bits(muestrear(&m, off, f, &mut tramos[id]));
                let t = traslacion(&m, off, f).map(|t| t.map(f32::to_bits));
                c.muestras += 1;
                c.distintas += (nueva != v || t != v.0) as usize;
            }
        }
    }
}

fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let mut r: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path())
        .filter(|p| {
            let n = p.file_name().unwrap().to_str().unwrap();
            n.strip_prefix("c").and_then(|n| n.strip_suffix("_anim.bin")).is_some_and(|n| n.bytes().all(|c| c.is_ascii_digit()))
        }).collect();
    r.sort();
    let (sig, total) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|s| {
        for _ in 0..6 {
            s.spawn(|| {
                let mut c = Cuenta::default();
                while let Some(p) = r.get(sig.fetch_add(1, Ordering::Relaxed)) {
                    mirar(&std::fs::read(p).unwrap(), &mut c);
                }
                total.lock().unwrap().push(c);
            });
        }
    });
    let mut t = Cuenta::default();
    for c in total.into_inner().unwrap() {
        t.movimientos += c.movimientos;
        t.rechazados += c.rechazados;
        t.pistas += c.pistas;
        t.claves += c.claves;
        t.desordenadas += c.desordenadas;
        t.muestras += c.muestras;
        t.distintas += c.distintas;
        t.entre += c.entre;
        t.aciertos += c.aciertos;
        t.recorridas += c.recorridas;
    }
    println!("{} archivos: {t:?}", r.len());
    println!("el tramo guardado sirve en el {:.0} % de las muestras entre claves; antes se miraban {:.1} claves de media",
        100.0 * t.aciertos as f64 / t.entre.max(1) as f64, t.recorridas as f64 / t.muestras.max(1) as f64);
    assert!(r.len() > 0 && t.muestras > 0, "sin animaciones");
    assert!(t.distintas == 0, "no da lo mismo");
}
