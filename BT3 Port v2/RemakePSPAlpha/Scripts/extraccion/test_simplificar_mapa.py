#!/usr/bin/env python3
"""Pruebas de simplificar_mapa.py con mallas sintéticas (sin datos del juego).

    python3 -m unittest test_simplificar_mapa -v
"""
import math, os, random, sys, unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from simplificar_mapa import simplificar, dist2_tri  # noqa: E402

N = 16      # cuadros por lado
PASO = 10.0  # unidades del juego


def rejilla(altura=lambda x, z: 0.0, textura=lambda cx, cz: 0):
    """Rejilla N x N en x, z (y = altura), dos triángulos por cuadro, color fijo, uv planas. -> vs, tris, borde"""
    vs, idx = [], {}
    for k in range(N + 1):
        for i in range(N + 1):
            x, z = i * PASO, k * PASO
            idx[(i, k)] = len(vs)
            vs.append([x, altura(x, z), z, 128.0, 128.0, 128.0, 128.0, x / 100.0, z / 100.0])
    tris = []
    for k in range(N):
        for i in range(N):
            a, b, c, d = idx[(i, k)], idx[(i + 1, k)], idx[(i + 1, k + 1)], idx[(i, k + 1)]
            t = textura((i + 0.5) * PASO, (k + 0.5) * PASO)
            tris.append((a, b, c, 2, t))
            tris.append((a, c, d, 2, t))
    borde = {idx[(i, k)] for k in range(N + 1) for i in range(N + 1) if i in (0, N) or k in (0, N)}
    return vs, tris, borde


def sin_limite(a, b):
    return 1e9


def aristas(vs, tris):
    out = set()
    for t in tris:
        for j in range(3):
            p, q = tuple(vs[t[j]][0:3]), tuple(vs[t[(j + 1) % 3]][0:3])
            out.add((min(p, q), max(p, q)))
    return out


def lado(vs, i, j):
    a, b = vs[i], vs[j]
    return math.sqrt((a[0] - b[0]) ** 2 + (a[1] - b[1]) ** 2 + (a[2] - b[2]) ** 2)


def normalizar(vs, tris):
    """Conjunto ordenado de triángulos (posición y atributos de cada esquina, girados para empezar por la menor)."""
    out = []
    for t in tris:
        c = [tuple(vs[t[j]]) for j in range(3)]
        k = c.index(min(c))
        out.append((tuple(c[k:] + c[:k]), t[3], t[4]))
    return sorted(out)


class Simplificar(unittest.TestCase):
    def test_plano_se_reduce(self):
        vs, tris, borde = rejilla()
        nuevos, err = simplificar(vs, tris, borde, 1.0, sin_limite)
        self.assertLess(len(nuevos), 0.2 * len(tris))
        self.assertLess(err, 1e-9)

    def test_borde_intacto(self):
        vs, tris, borde = rejilla(lambda x, z: 30.0 * math.sin(x / 30.0))
        nuevos, _ = simplificar(vs, tris, borde, 5.0, sin_limite)
        usados = {i for t in nuevos for i in t[:3]}
        pos_usadas = {tuple(vs[i][0:3]) for i in usados}
        for i in borde:
            self.assertIn(tuple(vs[i][0:3]), pos_usadas)
        orig = {a for a in aristas(vs, tris)
                if all(p[0] in (0.0, N * PASO) or p[2] in (0.0, N * PASO) for p in a)
                and (a[0][0] == a[1][0] or a[0][2] == a[1][2])}
        self.assertTrue(orig <= aristas(vs, nuevos))

    def test_colina_respeta_error(self):
        vs, tris, borde = rejilla(lambda x, z: 100.0 * math.sin(x / 50.0) * math.sin(z / 50.0))
        err_max = 5.0
        nuevos, err = simplificar(vs, tris, borde, err_max, sin_limite)
        self.assertLess(len(nuevos), len(tris))
        self.assertLessEqual(err, err_max)
        finales = [[vs[t[j]][0:3] for j in range(3)] for t in nuevos]
        for v in vs:
            d2 = min(dist2_tri(v[0:3], *f) for f in finales)
            self.assertLessEqual(math.sqrt(d2), err_max + 1e-9)

    def test_borde_libre_respeta_error(self):
        # sin bloquear el borde: se desliza por él, pero ningún vértice quitado queda a más de err_max
        vs, tris, _ = rejilla(lambda x, z: 40.0 * math.sin(x / 30.0) + 0.002 * (z - 80.0) ** 2)
        err_max = 3.0
        nuevos, err = simplificar(vs, tris, set(), err_max, sin_limite)
        self.assertLess(len(nuevos), len(tris))
        self.assertLessEqual(err, err_max)
        finales = [[vs[t[j]][0:3] for j in range(3)] for t in nuevos]
        for v in vs:
            self.assertLessEqual(math.sqrt(min(dist2_tri(v[0:3], *f) for f in finales)), err_max + 1e-9)
        # las cuatro esquinas no se quitan (quitarlas recorta el cuadrado más que err_max)
        usadas = {(vs[i][0], vs[i][2]) for t in nuevos for i in t[:3]}
        for esquina in ((0.0, 0.0), (N * PASO, 0.0), (0.0, N * PASO), (N * PASO, N * PASO)):
            self.assertIn(esquina, usadas)

    def test_borde_libre_no_pierde_esquinas(self):
        # rejilla sin una esquina: todo su contorno es borde libre y no se puede perder superficie en él
        vs, tris, _ = rejilla(textura=lambda x, z: 0)
        tris = [t for t in tris if not (max(vs[i][0] for i in t[:3]) > 80.0 and max(vs[i][2] for i in t[:3]) > 80.0)]
        def area(ts):
            s = 0.0
            for t in ts:
                a, b, c = (vs[i] for i in t[:3])
                s += abs((b[0] - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (b[2] - a[2])) / 2
            return s
        antes = area(tris)
        nuevos, _ = simplificar(vs, tris, set(), 20.0, sin_limite)
        self.assertLess(len(nuevos), len(tris))
        self.assertAlmostEqual(area(nuevos), antes, delta=antes * 1e-3)

    def test_lado_max(self):
        vs, tris, borde = rejilla()
        nuevos, _ = simplificar(vs, tris, borde, 1.0, lambda a, b: 35.0)
        self.assertLess(len(nuevos), len(tris))
        for t in nuevos:
            for j in range(3):
                self.assertLessEqual(lado(vs, t[j], t[(j + 1) % 3]), 35.0)

    def test_costura_textura(self):
        vs, tris, borde = rejilla(textura=lambda cx, cz: 0 if cx < 80.0 else 1)
        nuevos, _ = simplificar(vs, tris, borde, 1.0, sin_limite)
        self.assertLess(len(nuevos), 0.3 * len(tris))
        # la costura puede deslizarse por sí misma, pero no moverse: cada triángulo sigue en su mitad con su textura
        # y cada textura cubre exactamente su mitad
        area = [0.0, 0.0]
        for t in nuevos:
            a, b, c = (vs[t[j]] for j in range(3))
            cx = (a[0] + b[0] + c[0]) / 3.0
            self.assertEqual(t[4], 0 if cx < 80.0 else 1)
            area[t[4]] += abs((b[0] - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (b[2] - a[2])) * 0.5
        self.assertEqual(area, [80.0 * N * PASO, 80.0 * N * PASO])

    def test_determinista(self):
        vs, tris, borde = rejilla(lambda x, z: 60.0 * math.sin(x / 40.0) * math.cos(z / 35.0))
        a, ea = simplificar(vs, tris, borde, 4.0, sin_limite)
        barajados = list(tris)
        random.Random(7).shuffle(barajados)
        b, eb = simplificar(vs, barajados, borde, 4.0, sin_limite)
        self.assertEqual(normalizar(vs, a), normalizar(vs, b))
        self.assertEqual(ea, eb)


if __name__ == "__main__":
    unittest.main()
