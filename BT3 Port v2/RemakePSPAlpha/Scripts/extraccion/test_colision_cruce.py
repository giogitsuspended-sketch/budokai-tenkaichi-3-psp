#!/usr/bin/env python3
"""Cruce entre colision.rs (el del port, compilado en el simulador) y colision_ref.py sobre el mismo e00_col.bin.

    cd Scripts/extraccion && python3 -m unittest test_colision_cruce -v

El simulador (Scripts/simulador_batalla, orden `colision`) abre assets/e00_col.bin desde BT3Assets/psp e imprime el
suelo de 41 x 41 puntos; colision_ref.py <archivo> rejilla imprime lo mismo. Se salta si falta cargo o el archivo.
"""
import os, shutil, subprocess, sys, unittest

AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.normpath(os.path.join(AQUI, "..", ".."))
SIM = os.path.join(RAIZ, "Scripts", "simulador_batalla")
PSP = os.path.join(RAIZ, "BT3Assets", "psp")
COL = os.path.join(PSP, "assets", "e00_col.bin")
CARGO = shutil.which("cargo") or os.path.expanduser("~/.cargo/bin/cargo")


def leer(texto):
    r = {}
    for linea in texto.splitlines():
        p = linea.split()
        if len(p) == 3:
            r[(p[0], p[1])] = None if p[2] == "-" else float(p[2])
    return r


@unittest.skipUnless(os.path.exists(COL) and os.path.exists(CARGO), "sin e00_col.bin o sin cargo")
class Cruce(unittest.TestCase):
    def test_rejilla_igual(self):
        subprocess.run([CARGO, "build", "--release", "-q", "-p", "sim"], cwd=SIM, check=True)
        sim = subprocess.run([os.path.join(SIM, "target", "release", "sim"), "colision"], cwd=PSP,
                             capture_output=True, text=True, check=True).stdout
        ref = subprocess.run([sys.executable, os.path.join(AQUI, "colision_ref.py"), COL, "rejilla"],
                             capture_output=True, text=True, check=True).stdout
        a, b = leer(sim), leer(ref)
        self.assertEqual(len(a), 41 * 41, sim[:200])
        self.assertEqual(set(a), set(b))
        con_suelo = 0
        for k in a:
            self.assertEqual(a[k] is None, b[k] is None, k)
            if a[k] is not None:
                con_suelo += 1
                self.assertLess(abs(a[k] - b[k]), 1e-3, (k, a[k], b[k]))
        self.assertGreater(con_suelo, 41 * 41 // 2)  # la mayoría del cuadrado de 200 m tiene suelo


if __name__ == "__main__":
    unittest.main()
