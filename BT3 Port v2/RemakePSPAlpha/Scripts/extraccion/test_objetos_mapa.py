#!/usr/bin/env python3
"""Pruebas de objetos_mapa.py y arboles_auto.py (la de datos reales se salta si no está el AFS)."""
import os, struct, unittest

import numpy as np

import arboles_auto
import export_psp_colision as col
import objetos_mapa as om

AFS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "Source", "respaldos",
                   "PZS3US1.AFS.original")


class Piezas(unittest.TestCase):
    def test_tramos(self):
        v = list("abcdefg")
        no = [False] * 7
        self.assertEqual(om.tramos(v, no), [v])
        no[3] = no[4] = True  # sin los triángulos bcd y cde
        self.assertEqual(om.tramos(v, no), [["a", "b", "c"], ["d", "e", "f", "g"]])
        self.assertEqual(om.tramos(v, [True] * 7), [])

    def test_partir_conserva_los_triangulos(self):
        n = 3000
        vb = [struct.pack("<I", i) for i in range(n)]
        ix = [i for k in range(n - 2) for i in (k, k + 1, k + 2)]
        ls = om.partir((2, 5, vb, ix, 1.0, "esfera"))
        self.assertGreater(len(ls), 1)
        self.assertTrue(all(len(x[2]) <= om.MAX_VERT_LOTE for x in ls))
        self.assertEqual([x[2][i] for x in ls for i in x[3]], [vb[i] for i in ix])

    def test_paleta16(self):
        im = np.zeros((8, 8, 4))
        im[2:6, 2:6] = [200, 10, 10, 255]
        im[3, 3] = [10, 200, 10, 255]
        ix, bits, pal = om.paleta16(im)
        self.assertEqual((bits, len(pal), ix[0, 0], pal[3]), (4, 64, 0, 0))
        self.assertEqual(tuple(pal[ix[3, 3] * 4:ix[3, 3] * 4 + 4]), (10, 200, 10, 255))
        self.assertLess(ix.max(), 16)

    def test_impostor_descarta_muros(self):
        def caja(x, z):
            q = [(-x, 0, -z), (x, 0, -z), (x, -100, -z), (-x, -100, -z), (-x, 0, z), (x, 0, z), (x, -100, z), (-x, -100, z)]
            c = [(0, 1, 2), (0, 2, 3), (4, 5, 6), (4, 6, 7), (0, 4, 7), (0, 7, 3), (1, 5, 6), (1, 6, 2)] * 4
            return [(2, 0, [list(map(float, q[i])) + [128.0] * 4 + [0.0, 0.0] for i in t]) for t in c]
        tex = {0: (8, 8, np.zeros((8, 8), np.int64), np.full((256, 4), 255, np.uint8))}
        self.assertIsNotNone(om.impostor(caja(100.0, 80.0), tex))
        self.assertIsNone(om.impostor(caja(400.0, 20.0), tex))
        self.assertIsNone(om.impostor(caja(100.0, 80.0)[:4], tex))

    def test_arbol_y_hierba(self):
        def tira(x, y0, y1, n, t, a):
            return [(2, t, [[x + a, y0 + (y1 - y0) * k / n, 0.0] + [128.0] * 4 + [0.0, 0.0],
                            [x - a, y0 + (y1 - y0) * (k + 1) / n, 1.0] + [128.0] * 4 + [0.0, 0.0],
                            [x + a, y0 + (y1 - y0) * (k + 1) / n, 0.0] + [128.0] * 4 + [0.0, 0.0]]) for k in range(n)]
        arbol = tira(0, 0, -60, 12, 1, 2.0) + tira(0, -40, -90, 12, 2, 20.0)
        hierba = tira(30, 0, -3, 4, 2, 5.0)
        resto, arboles, esp = arboles_auto.separar(arbol + hierba, {2})
        self.assertEqual((len(arboles), esp, len(resto)), (1, [0], 4))
        self.assertEqual(arboles_auto.separar(arbol, set())[1], [])


@unittest.skipUnless(os.path.exists(AFS), "sin el AFS")
class Reales(unittest.TestCase):
    def test_todos_los_escenarios(self):
        from afs_list import read_id
        for e in (0, 5, 9, 14, 20):
            d = read_id(AFS, 0x171 + e)
            m = d[om.u32(d, 4) & ~3:]
            objs = om.leer(d, m)
            du = om.duenos(objs)
            self.assertTrue(objs and du, e)
            ent = {o for o, r in du.values() if r == 0}
            tris, _ = col.leer_juego(d)
            # cada objeto con parte entera tiene colisión, y las hojas de colisión son de objetos que existen
            cd = {(x[3] - 1) // 2 for x in tris if x[3] and x[3] & 1}
            self.assertTrue(ent <= cd, (e, ent - cd))
            self.assertLess(max(cd), len(objs))
            t = {i: i for i in om.texturas_trozos(m, objs)}
            b = om.escombros(m, objs, t)
            _, no, nt, nc, nl, nv, oo, ot, oc, ol, ov = struct.unpack_from("<11I", b, 4)
            self.assertEqual((no, len(b)), (len(objs), ov + nv * 16))
            self.assertEqual((ot - oo, oc - ot, ol - oc, ov - ol), (no * 48, nt * 32, nc * 32, nl * 32))


if __name__ == "__main__":
    unittest.main()
