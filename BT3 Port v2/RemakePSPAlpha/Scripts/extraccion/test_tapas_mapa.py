#!/usr/bin/env python3
"""Pruebas de tapas_mapa.py: python3 -m unittest test_tapas_mapa"""
import unittest

import numpy as np

import tapas_mapa as tm


def v(x, z, y=0.0):
    return [float(x), float(y), float(z), 100.0, 110.0, 120.0, 128.0, x * 0.01, z * 0.02]


def suelo(n, hueco, partido=False):
    """Rejilla de n x n casillas de 100 sin las de `hueco`; `partido`: las casillas de la izquierda del hueco, con el lado
    que da a él en dos trozos (unión en T)."""
    out = []
    for i in range(n):
        for j in range(n):
            if (i, j) in hueco:
                continue
            a, b, c, d = v(i * 100, j * 100), v(i * 100 + 100, j * 100), v(i * 100 + 100, j * 100 + 100), v(i * 100, j * 100 + 100)
            if partido and (i + 1, j) in hueco:
                m = v(i * 100 + 100, j * 100 + 50)
                out += [(2, 7, [a, b, m]), (2, 7, [a, m, d]), (2, 7, [m, c, d])]
            else:
                out += [(2, 7, [a, b, c]), (2, 7, [a, c, d])]
    return out


def area(ps):
    return sum(abs((t[1][0] - t[0][0]) * (t[2][2] - t[0][2]) - (t[1][2] - t[0][2]) * (t[2][0] - t[0][0])) for _, _, t in ps) / 2


CASA = [(2, 1, [v(190, 190, -50), v(420, 190, -50), v(420, 420, -50)]), (2, 1, [v(190, 190, -50), v(420, 420, -50), v(190, 420, -50)])]


class Tapas(unittest.TestCase):
    def test_tapa_justo_el_agujero(self):
        for partido in (False, True):
            ele = {(2, 2), (3, 2), (2, 3)}  # en L: no convexo
            r = tm.tapas(suelo(6, ele, partido), {4: CASA})
            self.assertEqual(list(r), [4])
            self.assertAlmostEqual(area(r[4]), 30000.0, places=3)
            for _, t, tr in r[4]:
                self.assertEqual(t, 7)
                for p in tr:
                    # la textura sigue la del suelo de alrededor
                    self.assertAlmostEqual(p[7], p[0] * 0.01, places=6)
                    self.assertAlmostEqual(p[8], p[2] * 0.02, places=6)

    def test_sin_agujero_o_sin_objeto_encima(self):
        self.assertEqual(tm.tapas(suelo(6, set()), {0: CASA}), {})
        self.assertEqual(tm.tapas(suelo(6, {(0 + 4, 5 - 1)}), {0: CASA[:0] + [(2, 1, [v(10, 10), v(60, 10), v(60, 60)])]}), {})

    def test_dos_agujeros_que_se_tocan_en_una_esquina(self):
        r = tm.tapas(suelo(6, {(2, 2), (3, 3)}), {0: CASA})
        self.assertAlmostEqual(area(r[0]), 20000.0, places=3)

    def test_borde_abierto_y_version_rota(self):
        s = suelo(6, {(2, 2)})
        # un lado del agujero metido 5 unidades: el borde queda abierto en una esquina
        for _, _, t in s:
            for p in t:
                if (p[0], p[2]) == (300.0, 300.0) and t[0][0] >= 300.0:
                    p[0] = 305.0
        self.assertAlmostEqual(area(tm.tapas(s, {0: CASA})[0]), 10000.0, delta=600.0)  # el cierre puede solaparse un poco
        # sin suelo alrededor no hay borde: la versión rota
        rota = [(2, 3, [v(200, 200), v(400, 200), v(400, 400)]), (5, 3, [v(200, 200), v(400, 200), v(400, 400)])]
        self.assertEqual(tm.tapas([(2, 7, [v(900, 900), v(950, 900), v(950, 950)])], {0: CASA}, {0: rota}), {0: rota[:1]})

    def test_orejas_cubren_el_poligono(self):
        p = [(0, 0), (4, 0), (4, 1), (1, 1), (1, 3), (4, 3), (4, 4), (0, 4)]
        t = tm.orejas(p)
        a = sum((p[b][0] - p[a][0]) * (p[c][1] - p[a][1]) - (p[b][1] - p[a][1]) * (p[c][0] - p[a][0]) for a, b, c in t) / 2
        self.assertAlmostEqual(a, 10.0)
        x, z = np.meshgrid(np.linspace(0.1, 3.9, 9), np.linspace(0.1, 3.9, 9))
        self.assertTrue((tm.dentro(p, x, z).sum()) > 0)


if __name__ == "__main__":
    unittest.main()
