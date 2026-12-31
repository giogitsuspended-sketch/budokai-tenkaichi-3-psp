#!/usr/bin/env python3
"""Pruebas de plantel.py (plantel del selector de personajes del juego).

    cd Scripts/extraccion && python3 -m unittest test_plantel -v

Necesitan el AFS original (se saltan si no está).
"""
import os, unittest

AFS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "Source", "respaldos",
                   "PZS3US1.AFS.original")


@unittest.skipUnless(os.path.exists(AFS), "falta el AFS original")
class Plantel(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        import plantel
        cls.p = plantel.plantel(AFS)

    def charas(self, base):
        return [[f["chara"] for f in p["formas"]] for p in self.p if p["formas"][0]["chara"] == base][0]

    def test_goku_mid_tiene_ssj(self):
        self.assertEqual(self.charas(1)[:2], [1, 2])

    def test_gohan_mid(self):
        self.assertEqual(self.charas(14)[:3], [14, 15, 16])

    def test_ssj_no_es_base(self):
        self.assertFalse(any(p["formas"][0]["chara"] == 2 for p in self.p))

    def test_sin_repetidos(self):
        # una forma puede salir en dos celdas del selector (como en el juego), pero no dos veces en la misma
        for p in self.p:
            c = [f["chara"] for f in p["formas"]]
            self.assertEqual(len(c), len(set(c)), p["nombre"])

    def test_todas_las_formas(self):
        self.assertEqual(sorted({f["chara"] for p in self.p for f in p["formas"]}), list(range(161)))

    def test_goku_early_trajes(self):
        f = [p for p in self.p if p["formas"][0]["chara"] == 0][0]["formas"][0]
        self.assertEqual(f["trajes"], 0xFF)

    def test_nombres(self):
        goku = [p for p in self.p if p["formas"][0]["chara"] == 1][0]
        self.assertEqual(goku["nombre"], "Goku (Mid)")
        self.assertEqual(goku["formas"][1]["nombre"], "Super Saiyan")
        self.assertEqual(goku["formas"][1]["stocks"], 1)
        self.assertEqual(goku["formas"][0]["stocks"], 0)
        self.assertTrue(all(n.isascii() for p in self.p for n in [p["nombre"]] + [f["nombre"] for f in p["formas"]]))

    def test_orden_del_selector(self):
        self.assertEqual(len(self.p), 97)
        self.assertEqual(self.p[0]["formas"][0]["chara"], 0)
        self.assertEqual(self.p[1]["formas"][0]["chara"], 13)


if __name__ == "__main__":
    unittest.main()
