#!/usr/bin/env python3
"""Pruebas de export_psp_colision.py (formato BT3C) y colision_ref.py (consultas de referencia).

    cd Scripts/extraccion && python3 -m unittest test_export_psp_colision -v

Mallas sintéticas en unidades del port (Y arriba); la prueba con datos reales se salta si no está el AFS.
"""
import math, os, random, struct, unittest

import export_psp_colision as ex
import colision_ref as cr

AFS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "Source", "respaldos",
                   "PZS3US1.AFS.original")


def suelo_plano(lado, y=0.0, n=4, flags=0x10):
    """Cuadrado de `lado` m centrado en 0 a la altura y, partido en n x n x 2 triángulos que miran hacia arriba."""
    tris = []
    p = lambda i, j: (-lado / 2 + lado * i / n, y, -lado / 2 + lado * j / n)
    for i in range(n):
        for j in range(n):
            a, b, c, d = p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)
            tris.append(((a, c, b), flags))  # orden con normal +Y (se comprueba en test_normales_arriba)
            tris.append(((a, d, c), flags))
    return tris


def pared_x(x, flags=0x10, alto=4.0, ancho=4.0, hacia=-1.0):
    """Pared vertical en el plano x = `x` (de y 0 a alto, z -ancho..ancho) con la normal hacia `hacia` x."""
    a, b, c, d = (x, 0, -ancho), (x, 0, ancho), (x, alto, ancho), (x, alto, -ancho)
    t1, t2 = (a, b, c), (a, c, d)
    if (ex.normal(t1)[0] > 0) != (hacia > 0):
        t1, t2 = (a, c, b), (a, d, c)
    return [(t1, flags), (t2, flags)]


class Formato(unittest.TestCase):
    def test_normales_arriba(self):
        for (t, _) in suelo_plano(10):
            self.assertGreater(ex.normal(t)[1], 0.99)

    def test_cabecera_y_tamanos(self):
        b = ex.empaquetar(suelo_plano(10, n=1), radio=50.0, techo=35.0, suelo=-100.0)
        self.assertEqual(b[:4], b"BT3C")
        ver, nv, nt, cx, cz, ni = struct.unpack_from("<6I", b, 4)
        self.assertEqual((ver, nt), (1, 2))
        self.assertEqual(nv, 4)  # vértices compartidos
        celda, ox, oz, radio, techo, suelo = struct.unpack_from("<6f", b, 28)
        self.assertEqual((celda, radio, techo, suelo), (8.0, 50.0, 35.0, -100.0))
        self.assertEqual(len(b) % 4, 0)
        self.assertEqual(len(b), 64 + nv * 12 + nt * 32 + cx * cz * 8 + ((ni * 2 + 3) & ~3))
        col = cr.cargar(b)
        self.assertTrue(all(i < nt for i in col.indices))

    def test_cada_triangulo_en_sus_celdas(self):
        col = cr.cargar(ex.empaquetar(suelo_plano(60, n=7) + pared_x(3.3), radio=40.0, techo=35.0, suelo=-100.0))
        for k, t in enumerate(col.tris):
            xs = [col.verts[i][0] for i in t.v]
            zs = [col.verts[i][2] for i in t.v]
            esperadas = set(col.celdas_de_caja(min(xs), min(zs), max(xs), max(zs)))
            tiene = {c for c in range(len(col.celdas)) if k in col.lista(c)}
            self.assertEqual(tiene, esperadas, k)

    def test_recorte(self):
        lejos = lambda r: [(((r, 0, 0), (r + 0.5, 0, 0), (r, 0, 0.5)), 0x10)]
        b = ex.empaquetar(lejos(59.0) + lejos(61.0) + [(t, 0x08000010) for t, _ in lejos(1.0)],
                          radio=50.0, techo=35.0, suelo=-100.0)
        col = cr.cargar(b)
        self.assertEqual(len(col.tris), 1)
        self.assertAlmostEqual(min(col.verts[i][0] for i in col.tris[0].v), 59.0, 5)

    def test_repetidos_y_dos_caras(self):
        # el mismo triángulo en dos zonas (otro vértice primero, mismo giro) se quita; la otra cara (giro contrario,
        # como una plataforma de dos caras) se queda (revisión final: antes se quitaba y caía a través)
        a, b, c = (0.0, 1.0, 0.0), (0.0, 1.0, 2.0), (2.0, 1.0, 0.0)
        col = cr.cargar(ex.empaquetar([((a, b, c), 0x10), ((b, c, a), 0x10), ((a, c, b), 0x10)],
                                      radio=50.0, techo=35.0, suelo=-100.0))
        self.assertEqual(len(col.tris), 2)
        self.assertEqual(sorted(round(t.n[1]) for t in col.tris), [-1, 1])

    def test_conversion(self):
        self.assertEqual(ex.a_port((100.0, -50.0, 200.0)), (10.0, 5.0, -20.0))
        # un triángulo del juego que mira hacia arriba (+Y abajo: normal (0, -1, 0)) mira hacia arriba en el port
        tj = [(0.0, 0.0, 0.0), (10.0, 0.0, 0.0), (0.0, 0.0, 10.0)]
        tp = ex.triangulo_port(tj, (0.0, -1.0, 0.0))
        self.assertGreater(ex.normal(tp)[1], 0.99)


class Consultas(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        rnd = random.Random(7)
        tris = []
        # ladera irregular de 10 x 10 cuadros de 4 m (200 triángulos)
        h = [[rnd.uniform(-2, 2) + 0.3 * i for j in range(11)] for i in range(11)]
        p = lambda i, j: (-20 + 4 * i, h[i][j], -20 + 4 * j)
        for i in range(10):
            for j in range(10):
                a, b, c, d = p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)
                for t in ((a, c, b), (a, d, c)):
                    if ex.normal(t)[1] < 0:
                        t = (t[0], t[2], t[1])
                    tris.append((t, 0x10))
        cls.ladera = cr.cargar(ex.empaquetar(tris, radio=30.0, techo=35.0, suelo=-100.0))

    def test_suelo_rejilla_igual_fuerza_bruta(self):
        rnd = random.Random(3)
        for _ in range(1000):
            x, z = rnd.uniform(-22, 22), rnd.uniform(-22, 22)
            a = cr.suelo(self.ladera, x, z, 50.0)
            b = cr.suelo_fuerza_bruta(self.ladera, x, z, 50.0)
            self.assertEqual(a is None, b is None, (x, z))
            if a:
                self.assertAlmostEqual(a[0], b[0], 4)

    def test_suelo_en_arista(self):
        col = cr.cargar(ex.empaquetar(suelo_plano(8, y=1.5, n=1), radio=30.0, techo=35.0, suelo=-100.0))
        r = cr.suelo(col, 0.0, 0.0, 10.0)  # diagonal común de los dos triángulos
        self.assertIsNotNone(r)
        self.assertAlmostEqual(r[0], 1.5, 5)
        self.assertIsNone(cr.suelo(col, 0.0, 0.0, 1.0))  # el suelo tiene que estar por debajo de y_desde

    def test_pared(self):
        col = cr.cargar(ex.empaquetar(pared_x(1.0), radio=30.0, techo=35.0, suelo=-100.0))
        c, toco = cr.mover_esfera(col, (0, 1, 0), (2, 1, 0), 0.41)
        self.assertTrue(toco)
        self.assertAlmostEqual(c[0], 0.59, 3)

    def test_mover_rapido_no_atraviesa(self):
        col = cr.cargar(ex.empaquetar(pared_x(1.5), radio=30.0, techo=35.0, suelo=-100.0))
        c, toco = cr.mover_esfera(col, (0, 1, 0), (3, 1, 0), 0.41)
        self.assertTrue(toco)
        self.assertLessEqual(c[0], 1.09 + 1e-4)

    def test_barrido(self):
        col = cr.cargar(ex.empaquetar([(t, f) for t, f in pared_x(0.0, alto=6.0, ancho=6.0, hacia=-1.0)],
                                      radio=30.0, techo=35.0, suelo=-100.0))
        # de x -5 a x 5 contra la cara que mira a -x: toca con el centro en x = -0.2 -> frac 0.48
        r = cr.barrer_esfera(col, (-5, 1, 0), (5, 1, 0), 0.2, False)
        self.assertIsNotNone(r)
        self.assertAlmostEqual(r[0], 0.48, 3)
        self.assertAlmostEqual(r[1][0], -0.2, 3)
        # por detrás (la cara mira al otro lado) no toca, como ColSweep_TestTri
        self.assertIsNone(cr.barrer_esfera(col, (5, 1, 0), (-5, 1, 0), 0.2, False))
        # los triángulos 0x04000000 no cuentan para la cámara
        col2 = cr.cargar(ex.empaquetar([(t, 0x04000010) for t, _ in pared_x(0.0, alto=6.0, ancho=6.0)],
                                       radio=30.0, techo=35.0, suelo=-100.0))
        self.assertIsNone(cr.barrer_esfera(col2, (-5, 1, 0), (5, 1, 0), 0.2, True))
        self.assertIsNotNone(cr.barrer_esfera(col2, (-5, 1, 0), (5, 1, 0), 0.2, False))

    def test_barrido_esquina(self):
        # la esfera pasa rozando el borde de la pared (z = 4): toca la arista antes de llegar al plano
        col = cr.cargar(ex.empaquetar(pared_x(0.0, alto=6.0, ancho=4.0), radio=30.0, techo=35.0, suelo=-100.0))
        r = cr.barrer_esfera(col, (-5, 1, 4.1), (5, 1, 4.1), 0.2, False)
        self.assertIsNotNone(r)
        esperado = -math.sqrt(0.2 ** 2 - 0.1 ** 2)
        self.assertAlmostEqual(r[1][0], esperado, 3)

    def test_fuera_de_rejilla(self):
        self.assertIsNone(cr.suelo(self.ladera, 1000.0, 1000.0, 50.0))
        c, toco = cr.mover_esfera(self.ladera, (1000, 0, 1000), (1001, 0, 1000), 0.41)
        self.assertFalse(toco)
        self.assertEqual(c, (1001, 0, 1000))
        self.assertIsNone(cr.barrer_esfera(self.ladera, (1000, 0, 1000), (1001, 0, 1000), 0.2, False))


@unittest.skipUnless(os.path.exists(AFS), "sin el AFS original")
class Reales(unittest.TestCase):
    def test_escenarios_reales(self):
        for esc in range(40):
            b, info = ex.exportar(AFS, esc)
            self.assertLessEqual(len(b), 768 * 1024, (esc, len(b)))
            col = cr.cargar(b)
            if esc == 0:
                for (x, y, z) in info["salidas"]:
                    s = cr.suelo(col, x, z, y + 5.0)
                    self.assertIsNotNone(s, (x, z))
                    self.assertTrue(-5.0 < s[0] < 5.0, s)


if __name__ == "__main__":
    unittest.main()
