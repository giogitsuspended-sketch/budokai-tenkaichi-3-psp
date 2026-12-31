#!/usr/bin/env python3
"""exportar_todo.py: una exportación parcial (--escenarios / --charas) no borra del índice lo que no se pidió.
Escrito por Claude (equipo de escenarios), revisión final de EXPORTAR_TODO. Datos sintéticos."""
import os, sys, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)


def esc(n, nombre="E", by=100):
    return {"esc": n, "nombre": nombre, "cielo": True, "terreno": True, "col": True, "bytes": by}


class Fusion(unittest.TestCase):
    def test_escenarios_parcial_conserva_los_demas(self):
        import exportar_todo as et
        viejo = [esc(0), esc(1), esc(2)]
        r = et.fusionar_escenarios(viejo, [esc(1, "nuevo", 7)], {1})
        self.assertEqual([e["esc"] for e in r], [0, 1, 2])
        self.assertEqual(r[1]["bytes"], 7)

    def test_escenarios_pedido_que_falla_sale(self):
        import exportar_todo as et
        r = et.fusionar_escenarios([esc(0), esc(1)], [], {1})
        self.assertEqual([e["esc"] for e in r], [0])

    def test_escenarios_orden_por_numero(self):
        import exportar_todo as et
        r = et.fusionar_escenarios([esc(5)], [esc(2)], {2})
        self.assertEqual([e["esc"] for e in r], [2, 5])

    def test_roster_parcial_conserva_los_demas(self):
        import exportar_todo as et
        f = lambda c: {"nombre": "f%d" % c, "chara": c, "trajes": 3, "stocks": 1}  # noqa: E731
        viejo = [{"nombre": "A", "formas": [f(1)]}, {"nombre": "B", "formas": [f(2)]}]
        nuevos = [{"nombre": "A", "formas": []}, {"nombre": "B", "formas": [f(2)]}]
        r = et.fusionar_roster(viejo, nuevos, {"B"})
        self.assertEqual([p["nombre"] for p in r], ["A", "B"])
        self.assertEqual(r[0]["formas"][0]["chara"], 1)

    def test_roster_tocado_que_falla_sale(self):
        import exportar_todo as et
        f = {"nombre": "f", "chara": 2, "trajes": 3, "stocks": 1}
        r = et.fusionar_roster([{"nombre": "B", "formas": [f]}], [{"nombre": "B", "formas": []}], {"B"})
        self.assertEqual(r, [])

    def test_roster_dos_con_el_mismo_nombre(self):
        import exportar_todo as et
        f = lambda c: {"nombre": "f", "chara": c, "trajes": 3, "stocks": 0}  # noqa: E731
        viejo = [{"nombre": "V", "formas": [f(34), f(35)]}, {"nombre": "V", "formas": [f(38)]}]
        nuevos = [{"nombre": "V", "formas": [], "base": 34}, {"nombre": "V", "formas": [], "base": 38}, {"nombre": "N", "formas": [f(69)], "base": 69}]
        r = et.fusionar_roster(viejo, nuevos, {69})
        self.assertEqual([[x["chara"] for x in p["formas"]] for p in r], [[34, 35], [38], [69]])


if __name__ == "__main__":
    unittest.main()
