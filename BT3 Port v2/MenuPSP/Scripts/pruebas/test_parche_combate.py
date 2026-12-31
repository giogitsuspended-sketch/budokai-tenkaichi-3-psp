"""El parche que une el combate con el menú, sobre los archivos que hay ahora en RemakePSPAlpha (solo se leen)."""
import os
import shutil
import sys
import tempfile
import unittest

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
sys.path.insert(0, os.path.join(RAIZ, "Scripts"))
import parche_combate  # noqa: E402

COMBATE = os.path.join(RAIZ, "..", "RemakePSPAlpha", "Logic")


class Parche(unittest.TestCase):
    @unittest.skipUnless(os.path.isdir(COMBATE), "no está el combate")
    def test_se_pone_en_el_combate_de_ahora(self):
        with tempfile.TemporaryDirectory() as copia:
            os.makedirs(os.path.join(copia, "src", "datos"))
            for archivo in parche_combate.CAMBIOS:
                os.makedirs(os.path.dirname(os.path.join(copia, archivo)), exist_ok=True)
                shutil.copy(os.path.join(COMBATE, archivo), os.path.join(copia, archivo))
            sys.argv = ["parche_combate.py", copia]
            parche_combate.main()
            with open(os.path.join(copia, "src", "main.rs"), encoding="utf-8") as f:
                self.assertIn("mod traspaso;", f.read())
            self.assertTrue(os.path.exists(os.path.join(copia, "src", "datos", "traspaso.rs")))

    def test_se_para_si_el_sitio_ha_cambiado(self):
        for texto in ("nada", "uno uno"):
            with self.assertRaises(SystemExit):
                parche_combate.aplicar(texto, [("prueba", "uno", "dos")], "a.rs")
        self.assertEqual(parche_combate.aplicar("a uno b", [("prueba", "uno", "dos")], "a.rs"), "a dos b")


if __name__ == "__main__":
    unittest.main()
