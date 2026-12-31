"""python3 -m unittest test_aligerar (con BT3Assets/psp/assets; sin los archivos del juego, las pruebas se saltan)."""
import os
import struct
import unittest

import aligerar as al
from recetas import RECETAS

ASSETS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../BT3Assets/psp/assets")


class Recetas(unittest.TestCase):
    def cada_una(self):
        for nombre, (cab, receta) in RECETAS.items():
            ruta = os.path.join(ASSETS, nombre)
            if not os.path.exists(ruta):
                self.skipTest("falta " + nombre)
            with open(ruta, "rb") as f:
                fiel = f.read()
            lig = al.aligerar(fiel, cab, receta)
            self.bordes = receta.get("bordes", ())
            yield nombre, cab, {k: v for k, v in receta.items() if k != "bordes"}, fiel, lig

    def test_mismo_archivo_por_fuera(self):
        """El mismo largo, la misma tabla y las mismas texturas: lo lee el programa de siempre."""
        for nombre, _, _, fiel, lig in self.cada_una():
            self.assertEqual(len(fiel), len(lig), nombre)
            self.assertEqual(al.entradas(fiel), al.entradas(lig), nombre)
            for i, (o, n, tipo) in enumerate(al.entradas(fiel)):
                if tipo == 1 and i not in self.bordes:
                    self.assertEqual(fiel[o:o + n], lig[o:o + n], nombre)

    def test_solo_cambian_los_de_la_receta(self):
        for nombre, cab, receta, fiel, lig in self.cada_una():
            self.assertTrue(set(receta) <= set(al.emisores(fiel, cab)), nombre)
            es = al.entradas(fiel)
            largo = {o: n for o, n, _ in es}
            for clave, (p, d, d2) in al.emisores(fiel, cab).items():
                igual = fiel[p:p + 0x40] == lig[p:p + 0x40] and all(
                    fiel[x:x + largo[x]] == lig[x:x + largo[x]] for x in (d, d2) if x is not None)
                self.assertEqual(igual, clave not in receta, (nombre, clave))

    def test_quien_se_queda_conserva_su_fase(self):
        for nombre, cab, receta, fiel, lig in self.cada_una():
            for clave, (p, _, _) in al.emisores(fiel, cab).items():
                self.assertEqual(lig[p + 8], al.SIN_FASE if receta.get(clave) == "fuera" else fiel[p + 8], (nombre, clave))

    def test_el_brillo_no_pasa_a_dos_pasadas(self):
        """Lo que cabía en una pasada sigue en una."""
        for nombre, cab, receta, fiel, lig in self.cada_una():
            for (tipo, n), que in receta.items():
                if que == "fuera" or tipo not in (5, 9):
                    continue
                d2 = al.emisores(fiel, cab)[tipo, n][2]
                for c in range(3):
                    for o in (0x00, 0x60):
                        a = [al.f32(x, d2 + o + c * 16 + 12) + max(0, al.f32(x, d2 + o + 0x30 + c * 16 + 12)) for x in (fiel, lig)]
                        if a[0] <= al.UNA_PASADA:
                            self.assertLessEqual(a[1], al.UNA_PASADA + 0.01, (nombre, tipo, n))

    def test_bordes_transparentes(self):
        """Las hojas de "bordes" acaban en transparente y conservan su centro y su paleta."""
        for nombre, _, _, fiel, lig in self.cada_una():
            for i in self.bordes:
                t = al.entradas(lig)[i][0]
                w, h = struct.unpack_from("<HH", lig, t + 16)
                pix, pal = al.u32(lig, t + 24), al.u32(lig, t + 28)
                self.assertEqual(fiel[t + pal:t + pal + 1024], lig[t + pal:t + pal + 1024])
                alfa = lambda b, x, y: b[t + pal + 4 * b[t + pix + y * w + x] + 3]
                self.assertEqual(alfa(fiel, w // 2, h // 2), alfa(lig, w // 2, h // 2))
                self.assertLessEqual(max(alfa(lig, x, y) for x in range(w) for y in (0, h - 1)), 2)

    def test_no_se_vacia_ningun_emisor(self):
        """Los que se quedan siguen soltando al menos un cuadro por vez."""
        for nombre, cab, receta, _, lig in self.cada_una():
            for (tipo, n), que in receta.items():
                if tipo == 5 and que != "fuera":
                    d = al.emisores(lig, cab)[tipo, n][1]
                    self.assertGreaterEqual(struct.unpack_from("<h", lig, d + 0x20)[0], 1, (nombre, n))


if __name__ == "__main__":
    unittest.main()
