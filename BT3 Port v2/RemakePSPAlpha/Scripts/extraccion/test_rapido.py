"""Las versiones rápidas (bt3tex.texture, bt3tex.unpack, rapido.c) dan lo mismo que las de referencia, con datos inventados.
    python3 test_rapido.py
Escrito por Claude."""
import os, random, struct, sys, unittest

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bt3tex, objetos_mapa, rapido, reducir_malla, tapas_mapa  # noqa: E402


def textura_lenta(d, rellenar=False):
    """bt3tex.texture como era: un texel cada vez."""
    en = bt3tex.entry(d, 0)
    tex0, dbw = en["tex0"], en["blt"] & 63
    w, h, psm, tbw = 1 << (tex0 >> 26 & 15), 1 << (tex0 >> 30 & 15), tex0 >> 20 & 63, tex0 >> 14 & 63
    pixels = en["pix"] * 4 + 96
    reg = bt3tex.u64(d, pixels - 48)
    uw, uh = reg & 4095, reg >> 32 & 4095
    gs = {}
    for y in range(uh):
        for x in range(uw):
            a = ((((y & ~31) * dbw + ((x >> 1) & ~31) + bt3tex.kBlock32[(y >> 3) & 3][(x >> 3) & 7]) << 6) + bt3tex.kCol32[y & 7][x & 7])
            for k in range(4):
                gs[a * 4 + k] = (y * uw + x) * 4 + k
    idx, falta = np.zeros((h, w), np.uint8), []
    for y in range(h):
        for x in range(w):
            col = (y & 15) >> 2
            sx = x ^ (4 if col & 1 else 0)
            if psm == 19:
                a, s = (((((y >> 1) & ~31) * (tbw >> 1) + ((x >> 2) & ~31) + bt3tex.kBlock32[(y >> 4) & 3][(x >> 4) & 7]) << 8) + bt3tex.kCol8First[y & 3][sx & 15] + col * 64), 0
            else:
                a = (((((y >> 2) & ~31) * (tbw >> 1) + ((x >> 2) & ~31) + bt3tex.kMlBlock4[(y >> 4) & 7][(x >> 5) & 3]) << 9) + bt3tex.kMlCol4[y & 3][sx & 31] + col * 128)
                a, s = a >> 1, (a & 1) * 4
            if a not in gs:
                falta.append((y, x))
                continue
            idx[y, x] = d[pixels + gs[a]] >> s & (255 if psm == 19 else 15)
    if falta and (not rellenar or len(falta) == w * h):
        return None
    if falta:
        m = np.ones((h, w), bool)
        for q in falta:
            m[q] = False
        idx[~m] = np.bincount(idx[m]).argmax()
    return idx


def archivo(psm, lw, lh, uw, uh, dbw, tbw, r):
    """Un archivo de texturas inventado con una entrada."""
    tam = uw * uh * 4
    pix, pal = 40, 40 + (96 + tam) // 4 + 4
    d = bytearray(r.randbytes(pal * 4 + 96 + 1024))
    struct.pack_into("<II", d, 0, 1, 4)
    struct.pack_into("<II", d, 16, pix, pal)
    struct.pack_into("<I", d, 16 + 24, dbw)
    struct.pack_into("<Q", d, 16 + 48, tbw << 14 | psm << 20 | lw << 26 | lh << 30)
    struct.pack_into("<Q", d, pix * 4 + 48, uw | uh << 32)
    return bytes(d)


class Rapido(unittest.TestCase):
    def test_texturas(self):
        r, buenas = random.Random(1), 0
        casos = [(19, 7, 7, 64, 64, 1, 2), (19, 6, 6, 32, 32, 1, 2), (19, 8, 7, 128, 64, 2, 4), (20, 7, 7, 64, 32, 1, 2), (20, 6, 6, 32, 16, 1, 2),
                 (20, 8, 8, 128, 64, 2, 4), (20, 4, 4, 8, 4, 0, 0), (19, 4, 4, 8, 8, 1, 2), (19, 9, 6, 256, 32, 4, 8), (20, 5, 5, 16, 8, 1, 2)]
        for c in casos:
            d = archivo(*c, r)
            for rellenar in (False, True):
                a, b = textura_lenta(d, rellenar), bt3tex.texture(d, 0, rellenar=rellenar)
                self.assertEqual(a is None, b is None, c)
                if a is not None:
                    buenas += 1
                    self.assertTrue((a == b["idx"]).all(), c)
        self.assertGreater(buenas, 10)

    def test_bpe(self):
        # un bloque: 0x80 = «AB», 0x81 = 0x80 0x80
        tabla = bytes([127 + 128, 0x41, 0x42, 0, 0x80, 0x80, 127 + 126])
        datos = bytes([0x81, 0x43, 0x80])
        b = tabla + struct.pack(">H", len(datos)) + datos
        self.assertEqual(bt3tex.unpack(struct.pack("<II", 7, len(b)) + b), b"ABABCAB")

    @unittest.skipIf(rapido.lib() is None, "sin gcc")
    def test_c(self):
        g = np.random.default_rng(2)
        pal = g.integers(0, 256, (16, 4), np.uint8)
        pal[4:, 3] = 255
        tex = {0: (32, 16, g.integers(0, 16, (16, 32), np.uint8), pal)}
        tris = [(0, [[*map(float, g.uniform(-9, 9, 3)), *map(float, g.uniform(0, 200, 3)), 0.0, *map(float, g.uniform(-2, 2, 2))] for _ in range(3)])
                for _ in range(300)]
        planos = [t for _, t in tris[:40]]
        x, z = np.meshgrid(np.linspace(-9, 9, 50), np.linspace(-9, 9, 41))

        o, d, tr = g.uniform(-3, 3, (200, 3)), g.uniform(-1, 1, (200, 3)), g.uniform(-3, 3, (90, 3, 3))
        colores = g.integers(0, 256, (900, 4))

        def todo():
            return list(rapido.rayos(o, d, tr[:, 0], tr[:, 1] - tr[:, 0], tr[:, 2] - tr[:, 0])) + list(rapido.mas_cercano(o, d)) + [
                reducir_malla.visibles(tr, None), rapido.color_cercano(colores, colores[:256] // 16 * 16)] + [objetos_mapa._pintar(tris, tex, 96, 64, 20.0, 18.0, 0.5, 0.25, 9.0, a, c) for a, c in ((0.0, 0.0), (1.1, 0.4))] + [tapas_mapa.cubre(planos, x, z)]
        con = todo()
        guardada, rapido._lib = rapido._lib, None
        try:
            sin = todo()
        finally:
            rapido._lib = guardada
        for a, b in zip(con, sin):
            self.assertEqual(a.tobytes(), b.tobytes())
            self.assertTrue(a.any())


if __name__ == "__main__":
    unittest.main()
