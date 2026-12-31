"""Pruebas de Scripts/textos_psp.py, con los mensajes de guardado de las tres pantallas que los llevan."""
import struct
import unittest

import test_exportar_menu as comun
from textos_psp import cambiar_textos, leer_texto, poner_texto

# (archivo, sección, ruta del bloque) y dónde acaba: el final de la subsección
COPIAS = ((0x1C2, 1, (12, 6)), (0x1C6, 1, (35, 6)), (0x1DA, 2, (1, 6)))


def u32(d, pos):
    return struct.unpack_from("<I", d, pos)[0]


def bloque(ident, sec):
    ruta = next(r for i, s, r in COPIAS if (i, s) == (ident, sec))
    d = comun.original(ident, sec)
    b = comun.base_de(d, ruta)
    return bytearray(d[b:b + 0x23C0])


def textos(b):
    return [leer_texto(b, n) for n in range(u32(b, 0))]


class Textos(unittest.TestCase):
    def test_mensaje_5(self):
        b = bloque(0x1C2, 1)
        self.assertTrue(leer_texto(b, 5).startswith("Checking memory card (PS2)...\n"))
        self.assertEqual(cambiar_textos(b), 31)
        self.assertEqual(leer_texto(b, 5), "Checking Memory Stick...\nDo not remove Memory Stick,\n"
                                           "controller, reset, or switch off the console.")
        self.assertEqual(leer_texto(b, 0), "Memory Stick")
        self.assertEqual(leer_texto(b, 13), "Save game data?")

    def test_palabras_partidas(self):
        """Donde el original parte «memory card (PS2)» en dos líneas, «Memory Stick» va entero."""
        b = bloque(0x1C2, 1)
        cambiar_textos(b)
        self.assertEqual(leer_texto(b, 7), "Not enough free space on \nMemory Stick. At least 61 KB of free \n"
                                           "space is required to save this game \ndata. Continue anyway?")
        self.assertEqual(leer_texto(b, 18), "Save failed.\nPlease check Memory Stick \nand try again.")

    def test_ninguno_queda(self):
        for ident, sec, _ in COPIAS:
            for t in textos(bytearray(bloque_exportado(ident, sec))):
                self.assertNotRegex(t.replace("\n", " "), "(?i)memory +card|PS2|MEMORY CARD")

    def test_solo_cambian_los_mensajes(self):
        for ident, sec, _ in COPIAS:
            antes, b = bloque(ident, sec), bloque(ident, sec)
            cambiar_textos(b)
            n = u32(b, 0)
            self.assertEqual(n, 66)
            self.assertEqual(len(b), len(antes))
            self.assertEqual(b[:4 * (n + 1)], antes[:4 * (n + 1)])
            for i in range(n):
                ini = u32(b, 4 * i + 4)
                fin = u32(b, 4 * i + 8) if i + 1 < n else len(b)
                if "memory card" not in leer_texto(antes, i).lower().replace(" \n", " ").replace("\n", " "):
                    self.assertEqual(b[ini:fin], antes[ini:fin], i)
                else:
                    largo = 2 + 2 * len(leer_texto(b, i))
                    self.assertEqual(b[ini:ini + 2], b"\xff\xfe")
                    self.assertEqual(b[ini + largo:fin], bytes(fin - ini - largo), i)

    def test_no_cabe_falla(self):
        b = bloque(0x1C2, 1)
        poner_texto(b, 0, "x" * 30)                 # marca + 30 letras + fin: los 64 bytes justos
        with self.assertRaisesRegex(ValueError, "mensaje 0"):
            poner_texto(b, 0, "x" * 31)
        with self.assertRaisesRegex(ValueError, "mensaje 65"):
            poner_texto(b, 65, "x" * 400)


def bloque_exportado(ident, sec):
    ruta = next(r for i, s, r in COPIAS if (i, s) == (ident, sec))
    d = comun.convertido(ident, sec)
    return d[comun.base_de(d, ruta):]


if __name__ == "__main__":
    unittest.main()
