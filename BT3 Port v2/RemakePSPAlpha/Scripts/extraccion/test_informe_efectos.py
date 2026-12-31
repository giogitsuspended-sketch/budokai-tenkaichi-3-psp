#!/usr/bin/env python3
"""Pruebas de informe_efectos.py (con el AFS original y BT3Assets/psp/assets; se saltan si faltan)."""
import os, sys, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
AFS = os.environ.get("BT3_AFS", os.path.join(HERE, "..", "..", "..", "Source", "respaldos", "PZS3US1.AFS.original"))
ASSETS = os.path.join(HERE, "..", "..", "BT3Assets", "psp", "assets")


@unittest.skipUnless(os.path.exists(AFS) and os.path.exists(os.path.join(ASSETS, "c1_param.bin")), "sin AFS o assets")
class InformeEfectos(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        import informe_efectos
        cls.filas, cls.resumen = informe_efectos.informe(AFS, ASSETS)

    def test_kamehameha_goku_soportado(self):
        self.assertEqual(self.filas[1]["ranuras"]["r2"], "soportado")

    def test_informe_tiene_todas_las_formas(self):
        from plantel import plantel
        formas = {f["chara"] for p in plantel(AFS) for f in p["formas"]}
        self.assertEqual(set(self.filas), formas)

    def test_resumen_cuenta_formas(self):
        # cada clave del resumen cuenta formas distintas (como mucho todas)
        for clave, formas in self.resumen.items():
            self.assertLessEqual(len(formas), len(self.filas), clave)


if __name__ == "__main__":
    unittest.main()
