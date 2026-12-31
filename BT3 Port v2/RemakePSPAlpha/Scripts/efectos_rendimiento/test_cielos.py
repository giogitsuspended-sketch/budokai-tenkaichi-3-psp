"""python3 -m unittest test_cielos (en esta carpeta)"""
import struct, unittest
import numpy as np
import cielos


def tri(g, e, us, alto=0.1):
    """Triángulo pequeño delante; us: (u, v) de cada vértice."""
    ps = [(0, 0, -100), (10, 0, -100), (0, 10, -100)]
    return [g, e, np.frombuffer(b"".join(struct.pack("<ffIfff", *uv, 0xFFFFFFFF, *p) for uv, p in zip(us, ps)), np.uint8).reshape(3, 24).copy()]


class Cielos(unittest.TestCase):
    def dos_mitades(self, u):
        rng = np.random.default_rng(1)
        pal = np.concatenate([rng.integers(0, 255, (256, 3)), np.full((256, 1), 255)], 1).astype(np.uint8)
        e = [dict(idx=np.full((64, 512), 5 + k), bits=8, pal=pal if k == 0 else None) for k in (0, 1)]
        m = cielos.escribir_malla([tri(0, 0, [(0, 0), (u, 0), (0, u * 8)]), tri(0, 1, [(0, 0), (u, 0), (0, u * 8)])], None)
        return pal, m, cielos.escribir_tex(e)

    def test_junta_las_mitades(self):
        pal, m, t = self.dos_mitades(.25)      # 128 texeles en ~26 píxeles: sobran
        m2, t2, _ = cielos.aligerar(m, t)
        lotes, _ = cielos.leer_malla(m2)
        self.assertEqual(len(lotes), 1)
        u = np.frombuffer(lotes[0][2].tobytes(), "<f4").reshape(-1, 6)[:, 0]
        np.testing.assert_allclose(u, [0, .125, 0, .5, .625, .5])
        x = cielos.struct.unpack_from("<HHBBHII", t2, 16)
        self.assertEqual(x[:2], (256, 16))
        idx = np.frombuffer(t2, np.uint8, 256 * 16, x[5]).reshape(16, 256)
        p = np.frombuffer(t2, np.uint8, 1024, x[6]).reshape(-1, 4)
        self.assertTrue((p[idx[0, 10]] == pal[5]).all() and (p[idx[0, 200]] == pal[6]).all() and (p[:, 3] == 255).all())
        self.assertEqual(struct.unpack_from("<I", t2, 16 + 16 + 8)[0], 0)

    def test_lo_justo_no_se_toca(self):
        _, m, t = self.dos_mitades(.03)
        self.assertEqual(cielos.aligerar(m, t)[:2], (None, None))

    def test_lo_transparente_no_ensucia(self):
        a = np.zeros((2, 2, 4)); a[0, 0] = (200, 100, 50, 255)
        np.testing.assert_allclose(cielos.reducir(a, 2, 2)[0, 0], (200, 100, 50, 63.75))


if __name__ == "__main__":
    unittest.main()
