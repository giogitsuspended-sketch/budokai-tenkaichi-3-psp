#!/usr/bin/env python3
"""Pone a una copia de Logic/ el tope de archivos abiertos de la PSP real (10 en todo el programa), que PPSSPP no imita.

    python3 prueba_tope.py <copia de Logic>      (lo llama prueba_tope.sh)

Al pasarse, abrir da 0x80020320, como la consola. En registro.txt salen los fallos. Claude para mofazz.
"""
import pathlib
import os
import re
import sys

src = pathlib.Path(sys.argv[1]) / "src"
for f in src.rglob("*.rs"):
    s = f.read_text(encoding="utf-8")
    n = re.sub(r"(?:psp::)?sys::sceIoOpen\(", "crate::tope::abrir(", s)
    n = re.sub(r"(?:psp::)?sys::sceIoClose\(", "crate::tope::cerrar(", n)
    if n != s:
        f.write_text(n, encoding="utf-8")
(src / "tope.rs").write_text("""use core::sync::atomic::{AtomicI32, Ordering};
use psp::sys::{self, IoOpenFlags, SceUid};
static N: AtomicI32 = AtomicI32::new(0);
pub static FALLOS: AtomicI32 = AtomicI32::new(0);
static mut CUAL: [u8; 96] = [0; 96];
pub unsafe fn abrir(p: *const u8, f: IoOpenFlags, m: i32) -> SceUid {
    unsafe {
        if N.fetch_add(1, Ordering::SeqCst) >= 10 {
            N.fetch_sub(1, Ordering::SeqCst);
            FALLOS.fetch_add(1, Ordering::SeqCst);
            for (i, x) in (*(&raw mut CUAL)).iter_mut().enumerate() {
                *x = *p.add(i);
                if *x == 0 { break; }
            }
            return SceUid(0x8002_0320u32 as i32);
        }
        let fd = sys::sceIoOpen(p, f, m);
        if fd.0 < 0 {
            N.fetch_sub(1, Ordering::SeqCst);
        }
        fd
    }
}
pub unsafe fn cerrar(fd: SceUid) -> i32 {
    let r = unsafe { sys::sceIoClose(fd) };
    if r >= 0 {
        N.fetch_sub(1, Ordering::SeqCst);
    }
    r
}
/// Una vez por cuadro: los que han fallado desde la última vez.
pub fn cuadro() {
    let n = FALLOS.swap(0, Ordering::SeqCst);
    if n > 0 {
        crate::registro::linea(&[b"tope: ", crate::registro::num(n as i64, &mut [0u8; 24]), b" aperturas de mas, abiertos ",
            crate::registro::num(N.load(Ordering::SeqCst) as i64, &mut [0u8; 24]), b", el ultimo ",
            unsafe { let c = &*(&raw const CUAL); &c[..c.iter().position(|&x| x == 0).unwrap_or(96)] }]);
    }
}
""", encoding="utf-8")
m = src / "main.rs"
s = m.read_text(encoding="utf-8")
a = '#[path = "animacion/pista.rs"]'
assert s.count(a) == 1
s = s.replace(a, "mod tope;\n" + a)
assert len(re.findall(r"registro::cuadro\(", s)) == 1
s = re.sub(r"registro::cuadro\(", "tope::cuadro();\n            registro::cuadro(", s)
m.write_text(s, encoding="utf-8")

# HUECO=<KB>: durante la pelea, el mayor hueco seguido de memoria no pasa de eso. En la consola se parte con las horas de juego; en PPSSPP, casi nunca
if os.environ.get("HUECO"):
    f = src / "datos/a_medida.rs"
    s = f.read_text(encoding="utf-8")
    a = "let hueco = sys::sceKernelMaxFreeMemSize() as usize;"
    assert s.count(a) == 1
    s = s.replace(a, "let hueco = (sys::sceKernelMaxFreeMemSize() as usize).min(if PELEA { %d * 1024 } else { usize::MAX });" % int(os.environ["HUECO"]))
    s = s.replace("pub struct Bloque {", "pub static mut PELEA: bool = false;\n\npub struct Bloque {", 1)
    f.write_text(s, encoding="utf-8")
    s = m.read_text(encoding="utf-8")
    a = "tope::cuadro();\n"
    assert s.count(a) == 1
    m.write_text(s.replace(a, a + "            a_medida::PELEA = en_batalla && bat.pelea;\n"), encoding="utf-8")

# DE_MAS=<KB>: durante la pelea los efectos piden eso de más, como cuando se calculaban a ojo. Con HUECO, comprueba que la arena no se queda con menos
if os.environ.get("DE_MAS"):
    s = m.read_text(encoding="utf-8")
    a = "arena_ef::medir(&raw mut ARENA_EF[lado], n.max((*(&raw const PREVISTO_EF))[lado]));"
    assert s.count(a) == 1
    m.write_text(s.replace(a, a[:-2] + " + if a_medida::PELEA { %d * 1024 } else { 0 });" % int(os.environ["DE_MAS"])), encoding="utf-8")

# LIBRE=<KB>: con el mapa cargado solo queda esa memoria libre, para probar las transformaciones en los mapas justos
if os.environ.get("LIBRE"):
    f = src / "datos/lector.rs"
    s = f.read_text(encoding="utf-8")
    a = "        soltar();\n        // read ahead"
    assert s.count(a) == 1
    s = s.replace(a, "        soltar();\n        ocupar(%d * 1024);\n        // read ahead" % int(os.environ["LIBRE"]))
    s += """
unsafe fn ocupar(quedan: usize) {
    unsafe {
        static mut HECHO: bool = false;
        if core::mem::replace(&mut *(&raw mut HECHO), true) {
            return;
        }
        let libre = sys::sceKernelTotalFreeMemSize() as usize;
        if libre > quedan {
            let b = sys::sceKernelAllocPartitionMemory(SceSysMemPartitionId::SceKernelPrimaryUserPartition, b"relleno\\0".as_ptr(),
                SceSysMemBlockTypes::Low, (libre - quedan) as u32, core::ptr::null_mut());
            crate::registro::linea(&[b"relleno: ", if b.0 >= 0 { b"ok" } else { b"no" }, b", libre ",
                crate::registro::num(sys::sceKernelTotalFreeMemSize() as i64 / 1024, &mut [0u8; 24]), b" KB"]);
        }
    }
}
"""
    f.write_text(s, encoding="utf-8")

# RELEVO=1: el relevo de un equipo, sin esperar al medidor (tope/pruebas_relevo.txt y tope/guion_relevo.txt)
if os.environ.get("RELEVO"):
    f = src / "combate/equipo.rs"
    s = f.read_text(encoding="utf-8")
    a = "        self.medidor >= LLENO && self.vivos() >= 2"
    assert s.count(a) == 1
    f.write_text(s.replace(a, "        self.vivos() >= 2"), encoding="utf-8")

# LENTA=<ms>: cada trozo de 64 KB que lee un hilo tarda eso de más, como la tarjeta de la PSP real (unos 20). En registro.txt sale cuánto se ve el compañero
if os.environ.get("LENTA"):
    f = src / "datos/lector.rs"
    s = f.read_text(encoding="utf-8")
    a = "                medir(2, crate::mezclador::ceder_tarjeta);\n                let n = medir(1,"
    assert s.count(a) == 1
    s = s.replace(a, "                sys::sceKernelDelayThread(%d);\n" % (int(os.environ["LENTA"]) * 1000) + a)
    f.write_text(s, encoding="utf-8")
    s = m.read_text(encoding="utf-8")
    a = "                (*(&raw mut PARTNER)).paso(anim_p.map(|a| a.0), anim_p.map_or(0.0, |a| a.1));\n"
    assert s.count(a) == 1
    s = s.replace(a, a + """                {
                    static mut VISTO: i64 = 0;
                    static mut CUADROS: i64 = 0;
                    CUADROS += 1;
                    let (ve, t) = ((*(&raw const PARTNER)).a_la_vista(), sys::sceKernelGetSystemTimeWide());
                    if ve && VISTO == 0 {
                        (VISTO, CUADROS) = (t, 0);
                        registro::linea(&[b"companero: a la vista"]);
                    } else if !ve && VISTO != 0 {
                        registro::linea(&[b"companero: se va a los ", registro::num((t - VISTO) / 1000, &mut [0u8; 24]), b" ms, FPS ",
                            registro::num(CUADROS * 1_000_000 / (t - VISTO).max(1), &mut [0u8; 24])]);
                        VISTO = 0;
                    }
                }
""")
    m.write_text(s, encoding="utf-8")

# BOCAS=1: en registro.txt, cuándo cambia el modo de la boca de cada uno (cara.rs) y cuándo empieza y acaba su voz; y cada frase pedida
if os.environ.get("BOCAS"):
    f = src / "animacion/cara.rs"
    s = f.read_text(encoding="utf-8")
    a = "    /// Malla de la boca, 0..7 (formas 1..8).\n"
    assert s.count(a) == 1
    s = s.replace(a, "    pub fn estado(&self) -> (u8, u8, i32) {\n        (self.modo, self.forma, self.labios.map_or(-1, |l| l.1 as i32))\n    }\n" + a)
    f.write_text(s, encoding="utf-8")
    f = src / "sonido/mezclador.rs"
    s = f.read_text(encoding="utf-8")
    a = "pub fn tocar_voz(lado: usize, n: i32, vol: i32, pan: i32) -> bool {\n"
    assert s.count(a) == 1
    s = s.replace(a, a + "    crate::registro::linea(&[b\"voz: lado \", crate::registro::num(lado as i64, &mut [0u8; 24]), b\" frase \", crate::registro::num(n as i64, &mut [0u8; 24])]);\n")
    f.write_text(s, encoding="utf-8")
    s = m.read_text(encoding="utf-8")
    a = "                    cara::cara(1).paso(&|n, i| labio(1, cargado_riv.as_ref(), n, i));\n"
    assert s.count(a) == 1
    s = s.replace(a, a + """                    {
                        static mut ANT: [(u8, bool, usize); 2] = [(0, false, 0); 2];
                        for l in 0..2 {
                            let (e, v) = (cara::cara(l).estado(), mezclador::voz_sonando(l));
                            let a = if l == 0 { app.anim } else { riv.anim };
                            if ANT[l] != (e.0, v, a) {
                                ANT[l] = (e.0, v, a);
                                let mut n = [[0u8; 24]; 7];
                                let [n0, n1, n2, n3, n4, n5, n6] = &mut n;
                                let p = |x: i64, b| registro::num(x, b);
                                registro::linea(&[b"boca ", p(l as i64, n0), b": ms ", p(sys::sceKernelGetSystemTimeWide() / 1000, n1), b" modo ", p(e.0 as i64, n2),
                                    b" forma ", p(e.1 as i64, n3), b" pista ", p(e.2 as i64, n4), b" voz ", p(v as i64, n5), b" anim ", p(a as i64, n6),
                                    if asalto.posando() { b" posa" as &[u8] } else { b"" }]);
                            }
                        }
                    }
""")
    m.write_text(s, encoding="utf-8")

# AURA=1: en registro.txt, cuántos efectos de técnicas y habilidades hay vivos en cada lado, cuando cambia
if os.environ.get("AURA"):
    s = m.read_text(encoding="utf-8")
    a = "                                ranuras_r.paso_con_batalla(&mut efe_r, cpu.b.ranura_fx() as u8"
    assert s.count(a) == 1
    s = s.replace(a, """                                {
                                    static mut ANT: [usize; 2] = [0; 2];
                                    for (l, n) in [ranuras.activas(), ranuras_r.activas()].into_iter().enumerate() {
                                        if ANT[l] != n {
                                            ANT[l] = n;
                                            registro::linea(&[b"efectos lado ", registro::num(l as i64, &mut [0u8; 24]), b": ", registro::num(n as i64, &mut [0u8; 24]), b" vivos, cuadro ",
                                                registro::num(bat.cuadro() as i64, &mut [0u8; 24]), b", ", if l == 0 { bat.accion.nombre() } else { riv.accion.nombre() }.as_bytes()]);
                                        }
                                    }
                                }
""" + a)
    m.write_text(s, encoding="utf-8")
