import os
import struct
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import exportar_videos as ev


def jpeg(n, tipo=0xC0, alto=ev.ALTO, muestreo=0x22):
    sof = struct.pack(">BBHBHHB", 0xFF, tipo, 17, 8, alto, ev.ANCHO, 3) + bytes((1, muestreo, 0, 2, 0x11, 1, 3, 0x11, 1))
    return b"\xFF\xD8\xFF\xE0\0\x04ab" + sof + b"\xFF\xDA" + bytes(i % 200 for i in range(n)) + b"\xFF\xD9"


class Videos(unittest.TestCase):
    def test_ida_y_vuelta(self):
        lista = [jpeg(n) for n in (1, 470, 471, 472, 473, 5000, 100000)]
        d = ev.empaquetar(lista)
        self.assertEqual(ev.cuadros(b"".join(lista)), lista)
        marca, n, ancho, alto, mayor = struct.unpack_from("<4sIHHI", d)
        self.assertEqual((marca, n, ancho, alto, mayor % 512), (b"VID1", 7, 496, 272, 0))
        pos = 512
        for j, tam in zip(lista, struct.unpack_from("<7I", d, 16)):
            self.assertEqual(d[pos:pos + tam], j)
            self.assertLessEqual(tam, mayor)
            pos += (tam + 511) // 512 * 512
        self.assertEqual(pos, len(d))

    def test_mascara(self):
        m = ev.mascara()
        fila = m[-480:]
        self.assertEqual(len(m), len(b"P5 480 272 255\n") + 480 * 272)
        self.assertEqual(fila, fila[::-1])
        self.assertEqual(list(fila[:58]), sorted(fila[:58]))
        self.assertLess(fila[0], fila[57])

    def test_rechaza(self):
        for malo in (jpeg(9, tipo=0xC2), jpeg(9, alto=288), jpeg(9, muestreo=0x21), jpeg(9)[:-2], jpeg(ev.MAYOR)):
            with self.assertRaises(ValueError):
                ev.empaquetar([malo])
        with self.assertRaises(ValueError):
            ev.cuadros(b"x" + jpeg(1))


if __name__ == "__main__":
    unittest.main()
