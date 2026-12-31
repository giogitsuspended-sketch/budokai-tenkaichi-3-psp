"""Las imágenes de las pantallas de carga: que estén las 29, a su tamaño, y que el archivo cuadre."""
import os
import struct
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import exportar_carga as carga  # noqa: E402


@unittest.skipUnless(os.path.exists(carga.AFS), "no está el AFS")
class Carga(unittest.TestCase):
    def test_archivo(self):
        a = carga.menu.leer_afs(carga.AFS, range(carga.PRIMERO, carga.PRIMERO + 3))
        d = carga.empaquetar([bytearray(carga.menu.descomprimir_bpe(a[carga.PRIMERO + k])) for k in range(3)])
        self.assertEqual(struct.unpack_from("<4sII", d), (b"BT3L", 1, 29))
        pos = 12 + 12 * 29 + 3 * 1024
        for i in range(29):
            w, h, paleta, ini = struct.unpack_from("<HHII", d, 12 + 12 * i)
            self.assertEqual((paleta, ini), (carga.IMAGENES[i][0], pos))
            pos += w * h
        self.assertEqual(pos, len(d))
        self.assertEqual(struct.unpack_from("<HH", d, 12), (45, 78))    # Goku


if __name__ == "__main__":
    unittest.main()
