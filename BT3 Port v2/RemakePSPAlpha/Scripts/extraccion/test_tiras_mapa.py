#!/usr/bin/env python3
"""Pruebas de tiras_mapa.py con mallas sintéticas (sin datos del juego).

    python3 -m unittest test_tiras_mapa -v
"""
import os, random, sys, unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from tiras_mapa import tiras, triangulos  # noqa: E402


def norma(t):
    """El triángulo girado para empezar por el índice menor (conserva el sentido de giro)."""
    k = t.index(min(t))
    return tuple(t[k:] + t[:k])


def igual(idx, s):
    lista = sorted(norma(tuple(idx[i:i + 3])) for i in range(0, len(idx), 3))
    return lista == sorted(norma(t) for t in triangulos(s))


def rejilla(n, barajar=None):
    idx = []
    for k in range(n):
        for i in range(n):
            a, b, c, d = k * (n + 1) + i, k * (n + 1) + i + 1, (k + 1) * (n + 1) + i + 1, (k + 1) * (n + 1) + i
            idx.append((a, b, c))
            idx.append((a, c, d))
    if barajar is not None:
        random.Random(barajar).shuffle(idx)
    return [x for t in idx for x in t]


class Tiras(unittest.TestCase):
    def test_un_triangulo(self):
        self.assertEqual(tiras([4, 7, 9]), [4, 7, 9])

    def test_vacio(self):
        self.assertEqual(tiras([]), [])

    def test_rejilla_mismos_triangulos(self):
        idx = rejilla(12)
        s = tiras(idx)
        self.assertTrue(igual(idx, s))
        self.assertLess(len(s), 0.6 * len(idx))  # < 1,8 índices por triángulo (la lista: 3)

    def test_rejilla_barajada(self):
        idx = rejilla(12, barajar=3)
        s = tiras(idx)
        self.assertTrue(igual(idx, s))
        self.assertLess(len(s), 0.75 * len(idx))

    def test_sueltos_y_giro(self):
        # triángulos sin vecinos con los dos sentidos de giro, y uno repetido
        idx = [0, 1, 2, 5, 4, 3, 6, 7, 8, 0, 1, 2, 9, 11, 10]
        s = tiras(idx)
        self.assertTrue(igual(idx, s))

    def test_degenerados_fuera(self):
        idx = [0, 1, 2, 3, 3, 4, 2, 1, 5]
        s = tiras(idx)
        self.assertEqual(sorted(norma(t) for t in triangulos(s)), sorted([norma((0, 1, 2)), norma((2, 1, 5))]))

    def test_no_manifold(self):
        # tres triángulos sobre la misma arista, y sentidos mezclados
        idx = [0, 1, 2, 1, 0, 3, 0, 1, 4, 1, 0, 5, 2, 1, 6, 6, 1, 2]
        s = tiras(idx)
        self.assertTrue(igual(idx, s))

    def test_tiras_empiezan_pares(self):
        # cada tira suelta empieza en posición par: lo comprueba `igual` (si no, el giro saldría al revés); aquí
        # además con muchas tiras cortas de largos distintos
        r = random.Random(11)
        idx = []
        for _ in range(200):
            idx += [r.randrange(40) for _ in range(3)]
        s = tiras(idx)
        self.assertTrue(igual([x for i in range(0, len(idx), 3) for x in idx[i:i + 3]
                               if len(set(idx[i:i + 3])) == 3], s))

    def test_determinista(self):
        idx = rejilla(9, barajar=5)
        self.assertEqual(tiras(idx), tiras(list(idx)))


if __name__ == "__main__":
    unittest.main()
