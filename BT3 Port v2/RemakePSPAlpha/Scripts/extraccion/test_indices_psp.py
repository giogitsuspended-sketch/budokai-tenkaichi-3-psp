#!/usr/bin/env python3
"""Pruebas de indices_psp.py (roster.bin "BT3R" v1 y escenarios.bin "BT3E" v1).

    cd Scripts/extraccion && python3 -m unittest test_indices_psp -v

No necesitan el AFS.
"""
import struct, unittest

import indices_psp as ix

u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]

ROSTER = [
    {"nombre": "Goku (Mid)", "formas": [
        {"nombre": "Goku (Mid)", "chara": 1, "trajes": 0xFF, "stocks": 0},
        {"nombre": "Goku SSJ", "chara": 2, "trajes": 0xFF, "stocks": 1}]},
    {"nombre": "Goku (Early)", "formas": [
        {"nombre": "Goku (Early)", "chara": 0, "trajes": 0x0F, "stocks": 0}]},
]


class Roster(unittest.TestCase):
    def test_roster_ida_vuelta(self):
        b = ix.escribir_roster(ROSTER)
        self.assertEqual(len(b), 16 + 48 * 2 + 48 * 3)
        self.assertEqual(ix.leer_roster(b), ROSTER)

    def test_cabeceras(self):
        b = ix.escribir_roster(ROSTER)
        self.assertEqual(b[:4], b"BT3R")
        self.assertEqual(u32(b, 4), 1)
        self.assertEqual(u32(b, 8), 2)
        self.assertEqual(u32(b, 12), 3)
        e = ix.escribir_escenarios(ESC)
        self.assertEqual(e[:4], b"BT3E")
        self.assertEqual(u32(e, 4), 1)
        self.assertEqual(u32(e, 8), 1)

    def test_nombre_largo_se_corta(self):
        largo = "X" * 60
        b = ix.escribir_roster([{"nombre": largo, "formas": [{"nombre": largo, "chara": 3, "trajes": 1, "stocks": 0}]}])
        r = ix.leer_roster(b)
        self.assertEqual(r[0]["nombre"], "X" * 43)
        self.assertEqual(r[0]["formas"][0]["nombre"], "X" * 43)
        self.assertEqual(b[16 + 4 + 43], 0)  # siempre termina en 0


ESC = [{"esc": 0, "nombre": "Yermo (mediodia)", "cielo": True, "terreno": True, "col": True, "bytes": 2_500_000}]


class Escenarios(unittest.TestCase):
    def test_escenarios_ida_vuelta(self):
        b = ix.escribir_escenarios(ESC)
        self.assertEqual(len(b), 16 + 48)
        self.assertEqual(b[16 + 1], 0b111)
        self.assertEqual(ix.leer_escenarios(b), ESC)


if __name__ == "__main__":
    unittest.main()
