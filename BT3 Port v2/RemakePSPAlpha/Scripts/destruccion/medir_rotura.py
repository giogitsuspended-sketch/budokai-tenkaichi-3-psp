#!/usr/bin/env python3
"""Mide la CPU de los trozos que caen: cambia una copia de Logic/ ya pasada por efectos_rendimiento/prueba_city.py (con LIBRE), nunca el proyecto.

    python3 medir_rotura.py <copia de Logic>

Cada segundo y medio rompe los tres objetos enteros más cercanos al rival. Al acabar añade a prueba_city.txt lo que cuestan, por separado, el paso (física y vida de los
trozos, 30 veces por segundo), las poses (visibles, sin dibujar) y el dibujo entero, solo en los cuadros con trozos. Claude para mofazz."""
import sys

R = sys.argv[1] + "/src/"


def cambia(f, pares):
    s = open(R + f, encoding="utf-8", newline="").read().replace("\r\n", "\n")
    for a, b in pares:
        if s.count(a) != 1:
            raise SystemExit("%s: %d veces: %s" % (f, s.count(a), a[:90]))
        s = s.replace(a, b)
    open(R + f, "w", encoding="utf-8", newline="").write(s)


cambia("combate/destructibles.rs", [("/// La semilla de los trozos (Rand_Init)", """/// Medida: por cada parte (paso, poses, dibujo), veces, µs en total y la peor; y trozos dibujados.
pub static mut MEDIDA: [(u32, u32, u32); 3] = [(0, 0, 0); 3];
pub static mut VISTOS: u32 = 0;
pub fn apuntar(k: usize, us: u32) {
    unsafe {
        let m = &mut MEDIDA[k];
        *m = (m.0 + 1, m.1 + us, m.2.max(us));
    }
}
pub fn cayendo() -> bool {
    unsafe { (&*(&raw const EST)).iter().any(|e| e.cayendo) }
}

/// La semilla de los trozos (Rand_Init)""")])
cambia("graficos/escenario.rs", [("            self.dibujar_trozos(vista, st);", """            if crate::destructibles::cayendo() {
                let t0 = sys::sceKernelGetSystemTimeLow();
                let mut suma = 0.0f32;
                let mut n = 0;
                crate::destructibles::visibles(ojo_de(vista), |_, p, a| { suma += p.m[1][1] + a; n += 1; });
                core::hint::black_box(suma);
                let t1 = sys::sceKernelGetSystemTimeLow();
                self.dibujar_trozos(vista, st);
                crate::destructibles::apuntar(1, t1.wrapping_sub(t0));
                crate::destructibles::apuntar(2, sys::sceKernelGetSystemTimeLow().wrapping_sub(t1));
                crate::destructibles::VISTOS += n;
            }""")])
cambia("main.rs", [
    ("                        destructibles::paso();", """                        if destructibles::cayendo() {
                            let t0 = sys::sceKernelGetSystemTimeLow();
                            destructibles::paso();
                            destructibles::apuntar(0, sys::sceKernelGetSystemTimeLow().wrapping_sub(t0));
                        }"""),
    ("if app.combate.rompe && n_cuadro % 120 == 0 {\n                        if let Some(i) = destructibles::cercano(bat.opp) {\n",
     "if app.combate.rompe && n_cuadro % 90 == 0 {\n                        while let Some(i) = destructibles::cercano(bat.opp).filter(|_| { ROMPE_N += 1; ROMPE_N % 4 != 0 }) {\n"),
    ("static mut CITY: City", "static mut ROMPE_N: u32 = 0;\nstatic mut CITY: City"),
    ("            escribir_logica();\n        }\n        false", """            escribir_logica();
            let m = destructibles::MEDIDA;
            for (k, n) in [&b"ROTURA paso"[..], b"ROTURA poses", b"ROTURA dibujo"].into_iter().enumerate() {
                let v = [m[k].0 as u64, m[k].1 as u64 * 10 / m[k].0.max(1) as u64, m[k].2 as u64, destructibles::VISTOS as u64 * 10 / m[1].0.max(1) as u64].map(|v| num(v, &mut [0; 24]));
                let d = |k: usize| &v[k].0[..v[k].1];
                registro::anadir_a(b"prueba_city.txt\\0", &[n, b": veces ", d(0), b", us x10 ", d(1), b", peor ", d(2), b", trozos x10 ", d(3)]);
            }
        }
        false"""),
])
