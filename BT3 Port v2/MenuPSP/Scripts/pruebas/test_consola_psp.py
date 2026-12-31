"""Pruebas de Scripts/consola_psp.py. No necesitan los datos del juego."""
import os
import sys
import tempfile
import unittest

from PIL import Image

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import consola_psp                          # noqa: E402


def visibles():
    pix, pal = consola_psp.consola(128, 128)
    puntos = [(i % 128, i // 128) for i, p in enumerate(pix) if pal[4 * p + 3] >= 4]
    return pix, pal, min(x for x, _ in puntos), min(y for _, y in puntos), max(x for x, _ in puntos), max(y for _, y in puntos)


class Consola(unittest.TestCase):
    def setUp(self):
        self.foto = consola_psp.FOTO
        self.carpeta = tempfile.TemporaryDirectory()

    def tearDown(self):
        consola_psp.FOTO = self.foto
        self.carpeta.cleanup()

    def otra(self, im=None):
        consola_psp.FOTO = os.path.join(self.carpeta.name, "consola.png")
        if im:
            im.save(consola_psp.FOTO)

    def test_la_del_proyecto_cabe_donde_estaba_el_mando(self):
        pix, pal, x0, y0, x1, y1 = visibles()
        self.assertEqual((len(pix), len(pal)), (128 * 128, 0x400))
        self.assertEqual(pal[:4], bytes(4))
        self.assertTrue(1 <= x0 and 20 <= y0 and x1 < 127 and y1 < 110)
        self.assertGreater(x1 - x0, 120)

    def test_conserva_su_proporcion_en_la_pantalla(self):
        im = Image.new("RGBA", (1000, 600), (0, 0, 0, 0))
        im.paste((200, 30, 30, 255), (100, 100, 900, 420))     # 800 x 320: 2,5 a 1
        self.otra(im)
        pix, pal, x0, y0, x1, y1 = visibles()
        ancho, alto = x1 - x0 + 1, y1 - y0 + 1
        self.assertAlmostEqual(ancho / alto, 2.5, delta=0.06)
        r, g, b, a = pal[4 * pix[64 * 128 + 64]:][:4]
        self.assertTrue(r > 180 and g < 90 and b < 90 and a == 255)

    def test_sin_foto_se_queda_el_mando(self):
        self.otra()
        self.assertIsNone(consola_psp.consola(128, 128))

    def test_una_foto_sin_fondo_transparente_se_rechaza(self):
        self.otra(Image.new("RGBA", (100, 50), (9, 9, 9, 255)))
        self.assertRaises(ValueError, consola_psp.consola, 128, 128)


if __name__ == "__main__":
    unittest.main()
