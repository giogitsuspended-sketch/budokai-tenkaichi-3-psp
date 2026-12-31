"""Pruebas de Scripts/iconos_psp.py, con las dos texturas de botones de la pantalla de controles."""
import struct
import unittest

import exportar_menu as em
import test_exportar_menu as comun
from iconos_psp import ANCHO_CELDA, ALTO_CELDA, poner_iconos

NUEVAS = {(0, 0): "L", (0, 40): "R", (48, 0): "abajo", (48, 40): "arriba"}  # L2, L1, R2 y R1 del original


def leer(d, entrada):
    """(índices por filas, paleta, ancho, alto) de la entrada de la subsección 21, ya en formato PSP."""
    b = comun.base_de(d, (21,))
    e = b + comun.u32(d, b + 4) * 4 + entrada * 0x40
    w, h = 128, 256
    p, c = b + comun.u32(d, e) * 4 + 0x60, b + comun.u32(d, e + 4) * 4 + 0x60
    return bytearray(em.quitar_swizzle(d[p:p + w * h], w, h)), bytes(d[c:c + 0x400]), w, h


def originales():
    """Las mismas texturas, convertidas sin poner los iconos."""
    d = bytearray(comun.original(0x1C6, 1))
    base = comun.base_de(d, (21,))
    for i in range(comun.u32(d, base)):
        em.convertir_textura(d, base, i)
    return d


class Iconos(unittest.TestCase):
    def test_iconos_solo_tocan_sus_celdas(self):
        antes = originales()
        for entrada in (2, 3):
            a, pal, w, h = leer(antes, entrada)
            b, pal2, _, _ = leer(comun.convertido(0x1C6, 1), entrada)
            self.assertEqual(pal, pal2)
            for (x0, y0) in NUEVAS:
                celda = [(x0 + x, y0 + y) for y in range(ALTO_CELDA) for x in range(ANCHO_CELDA)]
                self.assertTrue(any(a[y * w + x] != b[y * w + x] for x, y in celda))
                # el borde de la tecla y su brillo no cambian
                self.assertTrue(all(a[y * w + x] == b[y * w + x] for x, y in celda
                                    if not 14 <= x - x0 <= 35 or not 13 <= y - y0 <= 27))
                for x, y in celda:
                    a[y * w + x] = b[y * w + x]
            self.assertEqual(a, b)                  # ○ × □ △ y el resto, byte a byte

    def test_cada_tecla_es_distinta(self):
        for entrada in (2, 3):
            pix, _, w, _ = leer(comun.convertido(0x1C6, 1), entrada)
            celdas = {bytes(pix[(y0 + y) * w + x0 + x] for y in range(13, 28) for x in range(14, 36))
                      for x0, y0 in NUEVAS}
            self.assertEqual(len(celdas), 4)

    def test_brazo_encendido(self):
        """El brazo claro de la cruceta está arriba en una y abajo en la otra."""
        pix, pal, w, h = leer(originales(), 2)
        poner_iconos(pix, pal, w, h, {(48, 0): "abajo", (48, 40): "arriba"})
        for y0, claro, oscuro in ((0, range(22, 27), range(14, 19)), (40, range(14, 19), range(22, 27))):
            luz = [max(pal[4 * pix[(y0 + y) * w + 48 + 24]] for y in filas) for filas in (claro, oscuro)]
            self.assertGreater(luz[0], 240)
            self.assertLess(luz[1], 200)

    def test_icono_desconocido(self):
        pix, pal, w, h = leer(originales(), 2)
        with self.assertRaises(ValueError):
            poner_iconos(pix, pal, w, h, {(0, 0): "SELECT"})
        with self.assertRaises(ValueError):
            poner_iconos(pix, pal, w, h, {(100, 0): "L"})


if __name__ == "__main__":
    unittest.main()
