#!/usr/bin/env python3
"""Pruebas de mipmaps_psp.py (sin datos del juego: texturas sintéticas).

    python3 -m unittest test_mipmaps_psp -v
"""
import unittest

import numpy as np

from mipmaps_psp import mipmaps, niveles_posibles


def paleta(colores, n):
    """bytes RGBA de n colores: los dados y el resto negro opaco"""
    out = bytearray()
    for i in range(n):
        out += bytes(colores[i] if i < len(colores) else (0, 0, 0, 255))
    return bytes(out)


class Pruebas(unittest.TestCase):
    def test_tamanos_y_numero(self):
        idx = np.zeros((64, 128), dtype=np.uint8)
        niv = mipmaps(idx, 8, paleta([], 256))
        # 8 bits: fila >= 16 bytes y alto >= 8 y múltiplo de 8: 64x32, 32x16, 16x8
        self.assertEqual([n.shape for n in niv], [(32, 64), (16, 32), (8, 16)])

    def test_4_bits_necesita_32_de_ancho(self):
        idx = np.zeros((64, 128), dtype=np.uint8)
        niv = mipmaps(idx, 4, paleta([], 16))
        # 4 bits: fila = ancho / 2 bytes, múltiplo de 16 -> ancho >= 32
        self.assertEqual([n.shape for n in niv], [(32, 64), (16, 32)])

    def test_sin_mipmaps_si_el_nivel_0_no_se_reordena(self):
        self.assertEqual(niveles_posibles(24, 64, 8), 0)   # fila de 24 bytes
        self.assertEqual(niveles_posibles(64, 12, 8), 0)   # alto 12
        self.assertEqual(niveles_posibles(1024, 64, 8), 0)  # fila > 512 bytes

    def test_maximo_7(self):
        self.assertEqual(niveles_posibles(512, 512, 8), 5)  # 256..16 de ancho (16 bytes) y alto >= 8
        self.assertLessEqual(niveles_posibles(512, 512, 8), 7)

    def test_promedio_al_color_mas_cercano(self):
        # 0 negro, 1 blanco, 2 gris 128; un bloque 2x2 con dos negros y dos blancos -> promedio 128 -> índice 2
        pal = paleta([(0, 0, 0, 255), (255, 255, 255, 255), (128, 128, 128, 255)], 256)
        idx = np.zeros((16, 32), dtype=np.uint8)
        idx[0, 1] = 1
        idx[1, 0] = 1
        niv = mipmaps(idx, 8, pal)
        self.assertEqual(int(niv[0][0, 0]), 2)
        self.assertEqual(int(niv[0][0, 1]), 0)

    def test_empate_menor_indice(self):
        # dos entradas iguales: gana la de menor índice
        pal = paleta([(10, 10, 10, 255), (200, 0, 0, 255), (200, 0, 0, 255)], 256)
        idx = np.full((16, 32), 2, dtype=np.uint8)
        niv = mipmaps(idx, 8, pal)
        self.assertTrue((niv[0] == 1).all())

    def test_redondeo_entero(self):
        # alfa 255, 255, 255, 0 -> (765 + 2) >> 2 = 191: más cerca de 191 (índice 1) que de 255 (0) o 0 (2)
        pal = paleta([(0, 0, 0, 255), (0, 0, 0, 191), (0, 0, 0, 0)], 256)
        idx = np.zeros((16, 32), dtype=np.uint8)
        idx[1, 1] = 2
        niv = mipmaps(idx, 8, pal)
        self.assertEqual(int(niv[0][0, 0]), 1)


if __name__ == "__main__":
    unittest.main()
