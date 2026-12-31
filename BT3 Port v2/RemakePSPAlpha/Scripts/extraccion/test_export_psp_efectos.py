#!/usr/bin/env python3
"""Pruebas de export_psp_efectos.py (paquetes de efectos de las habilidades, formato BT3C v1).

    cd Scripts/extraccion && python3 -m unittest test_export_psp_efectos -v

Necesitan el AFS original (se saltan si no está).
"""
import os, struct, unittest

import export_psp_efectos as ex
import bt3tex
from afs_list import read_id
from extract_model import members

AFS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "Source", "respaldos",
                   "PZS3US1.AFS.original")
PERS = [0, 1, 2, 14, 15, 16]
u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]


def tabla(b):
    """Entradas de un BT3C: lista de (desplazamiento, tamaño, tipo)."""
    n = u32(b, 8)
    return [struct.unpack_from("<III", b, 16 + 16 * i) for i in range(n)]


@unittest.skipUnless(os.path.exists(AFS), "sin AFS original")
class Efectos(unittest.TestCase):
    def test_formato(self):
        b = ex.exportar_ranura(AFS, 1, 2)
        self.assertEqual(b[:4], b"BT3C")
        self.assertEqual(u32(b, 4), 1)
        t = tabla(b)
        self.assertEqual(t[0], (0, 0, 0))
        for off, l, _ in t[1:]:
            self.assertEqual(off % 16, 0)
            self.assertLessEqual(off + l, len(b))

    def test_recorrido_como_loadset(self):
        paq = ex.ranura(AFS, 1, 2)
        grupos, recursos, ultima = ex.recorrer(paq, 4)
        self.assertEqual(grupos, [(0, 1, 0), (2, 1, 1), (5, 17, 5), (14, 2, 1), (16, 4, 1), (17, 1, 1), (18, 2, 1)])
        self.assertEqual(ultima, 65)
        self.assertEqual(u32(paq, 0), 65)
        self.assertEqual(len(recursos), 1 + 5 + 1 + 1 + 1 + 1)

    def test_ultima_entrada_hasta_el_final(self):
        # palabra 0 = número de entradas (1..count); la palabra count + 1 es el final del paquete. La última (la 65
        # del Kamehameha: las claves b del emisor 27 de tipo 18) llega hasta ahí.
        paq = ex.ranura(AFS, 1, 2)
        n = u32(paq, 0)
        b = ex.exportar_ranura(AFS, 1, 2)
        t = tabla(b)
        self.assertEqual(len(t), n + 1)
        off, l, tipo = t[n]
        self.assertEqual(l, len(paq) - u32(paq, 4 * n))
        self.assertEqual(b[off:off + l], paq[u32(paq, 4 * n):])

    def test_sin_efecto_no_escribe(self):
        self.assertIsNone(ex.exportar_ranura(AFS, 2, 0))
        self.assertIsNone(ex.exportar_ranura(AFS, 2, 3))
        self.assertIsNotNone(ex.exportar_ranura(AFS, 2, 2))

    def test_texturas_bt3t(self):
        paq = ex.ranura(AFS, 1, 2)
        _, recursos, _ = ex.recorrer(paq, 4)
        b = ex.exportar_ranura(AFS, 1, 2)
        for i, (off, l, tipo) in enumerate(tabla(b)):
            if i == 0:
                continue
            if i in recursos:
                self.assertEqual(tipo, 1, i)
                self.assertEqual(b[off:off + 4], b"BT3T")
            else:
                self.assertEqual(tipo, 0, i)
                self.assertEqual(b[off:off + l], ex.entrada(paq, i))

    def test_kb_anidado(self):
        b = ex.exportar_kb(AFS, 1)
        t = tabla(b)
        self.assertEqual(len(t), 3)
        for i in (1, 2):
            off, l, tipo = t[i]
            self.assertEqual(tipo, 2)
            sub = b[off:off + l]
            self.assertEqual(sub[:4], b"BT3C")
            r5 = members(read_id(AFS, 0x599 + 10))[5]
            self.assertEqual(u32(sub, 8), u32(ex.entrada(r5, i + 2), 0) + 1)  # entradas 0..count

    def test_comun_14_conjuntos(self):
        b = ex.exportar_comun(AFS)
        t = tabla(b)
        for k in ex.CONJUNTOS_IMPACTO:
            off, l, tipo = t[k]
            self.assertEqual(tipo, 0)
            self.assertGreater(b[off + 4], 0, hex(k))  # nGroups
        vacias = sum(1 for (_, l, _) in t[1:] if l == 0)
        self.assertGreater(vacias, 0)

    def test_tamanos(self):
        mayor = 0
        for c in PERS:
            total = sum(len(x) for x in (ex.exportar_ranura(AFS, c, n) or b"" for n in range(5)))
            total += len(ex.exportar_kb(AFS, c))
            mayor = max(mayor, total)
            print("c%d: %d bytes" % (c, total))
        print("mayor: %d bytes; comun_eft: %d" % (mayor, len(ex.exportar_comun(AFS))))
        self.assertGreater(mayor, 0)


if __name__ == "__main__":
    unittest.main()
