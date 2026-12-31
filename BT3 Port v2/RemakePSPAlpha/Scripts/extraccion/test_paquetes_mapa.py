#!/usr/bin/env python3
"""export_psp_mapa.paquetes: el paquete de texturas del terreno se parte en trozos de MAX_TEX_PAQUETE (texpack.rs no
carga más de 64 texturas por paquete); el port (escenario.rs) usa e<NN>_mapa_tex.bin y e<NN>_mapa_tex2.bin.
Escrito por Claude (equipo de escenarios), EXPORTAR_TODO tarea 11. Imágenes sintéticas: sin datos del juego."""
import os, struct, sys, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import numpy as np  # noqa: E402


def imagen(k):
    idx = np.full((16, 16), k % 16, dtype=np.uint8)
    pal = bytes(range(64))
    return idx, 4, pal


def cabecera(b):
    mag, ver, n, tabla = struct.unpack_from("<4sIII", b, 0)
    return mag, ver, n, tabla


class Paquetes(unittest.TestCase):
    def test_hasta_64_un_paquete(self):
        import export_psp_mapa as em
        ps = em.paquetes([imagen(k) for k in range(64)])
        self.assertEqual(len(ps), 1)
        self.assertEqual(cabecera(ps[0])[:3], (b"BT3T", 2, 64))

    def test_70_se_parten_64_y_6(self):
        import export_psp_mapa as em
        ps = em.paquetes([imagen(k) for k in range(70)])
        self.assertEqual([cabecera(p)[2] for p in ps], [64, 6])
        for p in ps:
            mag, ver, n, tabla = cabecera(p)
            self.assertEqual((mag, ver), (b"BT3T", 2))
            self.assertEqual(tabla % 16, 0)
            self.assertEqual(len(p), tabla + n * 32)
            # los desplazamientos de píxeles y paletas son del propio paquete
            for i in range(n):
                w, h, bits, _, col, pix, pal = struct.unpack_from("<HHBBHII", p, 16 + i * 16)
                self.assertLessEqual(pix + w * h * bits // 8, len(p))
                self.assertLessEqual(pal + col * 4, len(p))

    def test_segundo_paquete_empieza_en_la_64(self):
        import export_psp_mapa as em
        ims = [imagen(k) for k in range(66)]
        ps = em.paquetes(ims)
        solo = em.paquetes(ims[64:])
        self.assertEqual(ps[1], solo[0])


if __name__ == "__main__":
    unittest.main()
