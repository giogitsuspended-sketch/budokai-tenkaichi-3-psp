#!/usr/bin/env python3
"""Pruebas de arboles_mapa.py con árboles sintéticos (sin datos del juego).

    python3 -m unittest test_arboles_mapa -v
"""
import os, sys, unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import arboles_mapa as am  # noqa: E402

COPA, TRONCO, SUELO = 19, 18, 7


def v(x, y, z, s=0.0, t=0.0, col=128.0):
    return [x, y, z, col, col, col, 128.0, s, t]


def tronco(x, z, n=am.MIN_TRONCO):
    """n triángulos conexos en vertical (una tira) con el pie en y = 0 (y del juego hacia abajo)."""
    out = []
    for k in range(n):
        a = v(x + (k % 2), -k * 2.0, z)
        b = v(x + ((k + 1) % 2), -(k + 1) * 2.0, z)
        c = v(x + (k % 2), -(k + 2) * 2.0, z + 0.5)
        out.append((2, TRONCO, [a, b, c]))
    return out


def tarjeta(x, y, z, lado=4.0):
    """una tarjeta de hojas: 2 triángulos con un lado común"""
    a, b, c, d = v(x, y, z, 0, 0), v(x + lado, y, z, 1, 0), v(x + lado, y - lado, z, 1, 1), v(x, y - lado, z, 0, 1)
    return [(2, COPA, [a, b, c]), (2, COPA, [a, c, d])]


class Separar(unittest.TestCase):
    def setUp(self):
        self.p = (tronco(0, 0) + tarjeta(10, -100, 0) + tarjeta(-30, -100, 5) + tronco(500, 0) + tarjeta(510, -100, 0)
                  + [(2, SUELO, [v(0, 0, 0), v(100, 0, 0), v(0, 0, 100)])] + tarjeta(300, -50, 0))

    def test_dos_arboles(self):
        resto, arb = am.separar(self.p, COPA, TRONCO)
        self.assertEqual(len(arb), 2)
        self.assertEqual(len(arb[0]["piezas"]), am.MIN_TRONCO + 4)
        self.assertEqual(len(arb[1]["piezas"]), am.MIN_TRONCO + 2)
        # el suelo y la tarjeta lejos de los troncos se quedan en el terreno, en su orden
        self.assertEqual([t for _, t, _ in resto], [SUELO, COPA, COPA])

    def test_tronco_corto_no_es_arbol(self):
        resto, arb = am.separar(tronco(0, 0, am.MIN_TRONCO - 1) + tarjeta(10, -100, 0), COPA, TRONCO)
        self.assertEqual(arb, [])
        self.assertEqual(len(resto), am.MIN_TRONCO + 1)

    def test_conexas_por_posicion_redondeada(self):
        a = tarjeta(0, 0, 0)
        b = [(2, COPA, [v(4.000001, 0, 0), v(9, 0, 0), v(9, -4, 0)])]  # toca la primera a menos de 0,005
        self.assertEqual(len(am.componentes(a + b)), 1)


class Aclarar(unittest.TestCase):
    def test_quedan_las_de_fuera(self):
        p = tronco(0, 0)
        for d in (10, 20, 30, 40, 50):
            p += tarjeta(d, -100, 0)
        _, arb = am.separar(p, COPA, TRONCO)
        out = am.aclarar(arb[0], COPA, 0.6)
        xs = sorted({tr[0][0] for _, t, tr in out if t == COPA})
        self.assertEqual(xs, [30, 40, 50])  # 3 de 5 (las más alejadas del eje)
        self.assertEqual(sum(1 for _, t, _ in out if t == TRONCO), am.MIN_TRONCO)


class Silueta(unittest.TestCase):
    def test_tarjeta_llena_la_imagen(self):
        # árbol de 0..10 en x (radio 5 alrededor de x = 5) y 10 de alto; una tarjeta que lo cubre entero
        arbol = {"x": 5.0, "z": 0.0, "suelo": 0.0, "piezas": tarjeta(0, 0, 0, 10.0)}
        med = {"x": 5.0, "z": 0.0, "suelo": 0.0, "alto": 10.0, "radio": 5.0}
        pal = bytes([10, 200, 30, 255]) + bytes([0, 0, 0, 0])
        tex = {COPA: (2, 1, [[0, 1]], pal)}  # mitad izquierda verde opaca, derecha transparente
        idx, paleta = am.silueta(arbol, med, tex, tam=8)
        self.assertEqual([idx[3][i] != 0 for i in range(8)], [True] * 4 + [False] * 4)
        self.assertEqual(paleta[4:8], bytes([10, 200, 30, 255]))
        self.assertEqual(paleta[0:4], bytes(4))

    def test_paleta_reduce_bits(self):
        pix = [(r, g, 0) for r in range(16) for g in range(32)]  # 512 colores
        idx, pal = am._paleta(pix + [None])
        self.assertLessEqual(max(idx), 255)
        self.assertEqual(idx[-1], 0)
        self.assertEqual(idx[0], idx[1])  # (0,0,0) y (0,1,0) juntos con un bit menos

    def test_medidas(self):
        a = {"x": 0.0, "z": 0.0, "suelo": 0.0, "piezas": tronco(0, 0)}
        m = am.medidas(a)
        self.assertAlmostEqual(m["alto"], (am.MIN_TRONCO + 1) * 2.0)
        self.assertEqual(m["color"], (128, 128, 128))


if __name__ == "__main__":
    unittest.main()
