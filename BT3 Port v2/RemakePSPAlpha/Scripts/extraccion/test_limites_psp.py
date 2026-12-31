#!/usr/bin/env python3
"""limites_psp.py tiene los mismos valores que el código Rust del port (Logic/src)."""
import os, re, sys, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
SRC = os.path.join(HERE, "..", "..", "Logic", "src")


def const_rust(archivo, nombre):
    """Valor de `const NOMBRE: usize = a * b ...;` (solo productos de enteros)."""
    texto = open(os.path.join(SRC, archivo), encoding="utf-8").read()
    m = re.search(r"const %s: usize = ([0-9 *]+);" % nombre, texto)
    assert m, "%s no está en %s" % (nombre, archivo)
    v = 1
    for f in m.group(1).split("*"):
        v *= int(f)
    return v


class Limites(unittest.TestCase):
    def test_limites_igual_que_rust(self):
        import limites_psp as L
        self.assertEqual(L.ARENA_MODELO, const_rust("graficos/modelo.rs", "MODELO_MAX"))
        self.assertEqual(L.ARENA_ANIM, const_rust("animacion/anim.rs", "ARENA_ANIM"))
        self.assertEqual(L.COLA_ANIM, const_rust("animacion/anim.rs", "COLA_ANIM"))
        self.assertEqual(L.ARENA_PARTNER, const_rust("graficos/modelo.rs", "ARENA_PARTNER"))
        self.assertEqual(L.TEC_BUF, const_rust("main.rs", "TEC_LARGO"))
        self.assertEqual(L.KB_BUF, const_rust("main.rs", "KB_LARGO"))
        self.assertEqual(L.ARENA_EFECTOS, const_rust("efectos/arena.rs", "ARENA_EFECTOS"))
        self.assertEqual(L.TOPE_ESCENARIO, const_rust("graficos/reserva_esc.rs", "TOPE_ESCENARIO"))
        self.assertEqual(L.MAX_TEX_PAQUETE, const_rust("graficos/escenario.rs", "MAX_TEX_PAQUETE"))
        self.assertEqual(L.MAX_CLAVES, const_rust("graficos/escenario.rs", "MAX_CLAVES"))
        self.assertEqual(L.MAX_CLAVES, 128)
        self.assertEqual(L.MAX_TESELAS_MAPA, const_rust("graficos/escenario.rs", "MAX_TESELAS"))

    def test_reserva_como_rust(self):
        import limites_psp as L
        # trozo = archivo + 16 redondeado a 16; árboles y objetos al menos la cabecera (32); sin archivo, 16
        t = {"mapa_tex": 100, "mapa": 17, "cielo": 0, "cielo_tex": 1, "col": 15}
        self.assertEqual(L.reserva_escenario(t), 128 + 48 + 32 + 32 + 16 + 32 + 32)  # + objetos rompibles

    def test_reserva_con_segundo_paquete(self):
        import limites_psp as L
        # e<NN>_mapa_tex2.bin (más de 64 texturas): un trozo más solo si el archivo está
        t = {"mapa_tex": 100, "mapa": 17, "cielo": 0, "cielo_tex": 1, "col": 15}
        self.assertEqual(L.reserva_escenario(dict(t, mapa_tex2=40)), L.reserva_escenario(t) + 64)
        self.assertEqual(L.reserva_escenario(dict(t, sup=40, sup_tex=20)), L.reserva_escenario(t) + 64 + 48)
        self.assertEqual(L.reserva_escenario(dict(t, sup=40)), L.reserva_escenario(t))


if __name__ == "__main__":
    unittest.main()
