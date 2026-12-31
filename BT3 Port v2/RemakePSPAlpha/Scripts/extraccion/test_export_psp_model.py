#!/usr/bin/env python3
"""Pruebas de export_psp_model.py (BT3M v2 sin seam, v3 con la sección seam).

    cd Scripts/extraccion && python3 -m unittest test_export_psp_model -v

Necesitan el AFS original (se saltan si no está).
"""
import hashlib, math, os, struct, subprocess, sys, tempfile, unittest

AQUI = os.path.dirname(os.path.abspath(__file__))
AFS = os.path.join(AQUI, "..", "..", "..", "Source", "respaldos", "PZS3US1.AFS.original")
HUELLAS = os.path.join(AQUI, "..", "extractor_windows", "huellas.txt")
u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]


def exportar(chara, traje):
    with tempfile.TemporaryDirectory() as t:
        out = os.path.join(t, "m.bin")
        subprocess.run([sys.executable, os.path.join(AQUI, "export_psp_model.py"), AFS, str(chara), out,
                        "--traje", str(traje)], check=True, capture_output=True)
        with open(out, "rb") as f:
            return f.read()


def huella(nombre):
    for linea in open(HUELLAS, encoding="utf-8"):
        p = linea.split()
        if len(p) >= 2 and p[-1] == nombre:
            return p[0].lower()
    raise KeyError(nombre)


def seam_disco(chara, traje):
    from afs_list import read_id
    from extract_model import members
    m = members(read_id(AFS, 0x590 + chara * 10 + traje))[2]
    so = u32(m, 0x70)
    return struct.unpack_from("<4i", m, so) if so else (0, 0, 0, 0)


@unittest.skipUnless(os.path.exists(AFS), "falta el AFS original")
class Modelo(unittest.TestCase):
    def test_sin_seam_igual(self):
        b = exportar(1, 0)
        self.assertEqual(u32(b, 4), 2)
        self.assertEqual(hashlib.sha256(b).hexdigest(), huella("c1_n0.bin"))

    def comprobar_v3(self, chara, traje):
        nv, nt, _, _ = seam_disco(chara, traje)
        self.assertGreater(nv, 0)
        b = exportar(chara, traje)
        self.assertEqual(u32(b, 4), 3)
        self.assertEqual(u32(b, 0x24), nv)
        self.assertEqual(u32(b, 0x28), nt)
        o = u32(b, 0x2C)
        self.assertEqual(o % 16, 0)
        nnodos, ntex = u32(b, 0x14), u32(b, 8)
        for i in range(nv):
            nodo, padre = struct.unpack_from("<hh", b, o + 32 * i)
            self.assertTrue(0 <= nodo < nnodos and 0 <= padre < nnodos)
            self.assertTrue(all(math.isfinite(x) for x in struct.unpack_from("<6f", b, o + 32 * i + 4)))
        it = o + 32 * nv
        ix = struct.unpack_from("<%dH" % (3 * nt), b, it)
        self.assertTrue(all(i < nv for i in ix))
        tex = u32(b, (it + 6 * nt + 15) & ~15)
        self.assertLess(tex, ntex)

    def test_con_seam_v3(self):
        self.comprobar_v3(3, 1)  # Goku (End), traje 2

    def test_variante_danada_con_seam(self):
        self.comprobar_v3(3, 5)


if __name__ == "__main__":
    unittest.main()
