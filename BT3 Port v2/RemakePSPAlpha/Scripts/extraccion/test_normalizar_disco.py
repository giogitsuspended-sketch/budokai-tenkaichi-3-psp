#!/usr/bin/env python3
"""normalizar_disco.py con archivos inventados: no necesita el disco. La parte de las voces necesita ffmpeg en el PATH."""
import io, os, shutil, struct, sys, tempfile, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import normalizar_disco as N


def adx(version, canales, hz, bloques, bucle=None, muestras=None, datos=0x800):
    """Un ADX con las muestras a un valor reconocible."""
    cab = bytearray(datos)
    struct.pack_into(">HHBBBBIIHBB", cab, 0, 0x8000, datos - 4, 3, 18, 4, canales, hz, bloques * 32 if muestras is None else muestras, 500, version, 0)
    if bucle:
        struct.pack_into(">6I", cab, 0x14 if version == 3 else 0x20, *bucle)
    cab[-6:] = b"(c)CRI"
    return bytes(cab) + b"".join(struct.pack(">H", 0x100) + bytes([k % 251] * 16) for k in range(bloques * canales)) + N.FINAL


def afs(entradas):
    """Un AFS con su tabla de nombres."""
    n, pos, tabla, cuerpo = len(entradas), 2048, [], b""
    for e in entradas:
        tabla.append((pos + len(cuerpo), len(e)))
        cuerpo += e + bytes(-len(e) % 2048)
    nombres = b"".join((b"n%d" % i).ljust(0x30, b"\0") for i in range(n))
    cab = struct.pack("<4sI", b"AFS\0", n) + b"".join(struct.pack("<II", *t) for t in tabla) + struct.pack("<II", pos + len(cuerpo), len(nombres))
    return cab.ljust(2048, b"\0") + cuerpo + nombres.ljust((len(nombres) + 2047) & ~2047, b"\0")


class Cabeceras(unittest.TestCase):
    def test_version_3_pasa_a_4_sin_tocar_las_muestras(self):
        a = adx(3, 2, 48000, 10)
        b = N.adx_normal(a)
        self.assertEqual((b[0x12], len(b)), (4, len(a)))
        self.assertEqual(b[0x800:], a[0x800:])

    def test_el_bucle_cambia_de_sitio(self):
        bucle = (0x00010001, 1, 64, 0x900, 256, 0xA00)
        for datos in (0x800, 0x34):
            a = adx(3, 2, 24000, 10, bucle, datos=datos)
            b = N.adx_normal(a)
            d = struct.unpack_from(">H", b, 2)[0] + 4
            self.assertEqual(b[d - 6:d], b"(c)CRI")
            x = struct.unpack_from(">6I", b, 0x20)
            self.assertEqual((x[0], x[1], x[2], x[4]), (bucle[0], 1, 64, 256))
            self.assertEqual(b[d:], a[datos:])

    def test_cuenta_de_muestras(self):
        b = N.adx_normal(adx(4, 1, 24000, 10, muestras=99999))
        self.assertLessEqual(struct.unpack_from(">I", b, 0xC)[0], 11 * 32)

    def test_lo_del_original_no_cambia(self):
        a = adx(4, 1, 24000, 10)
        self.assertIs(N.adx_normal(a), a)
        self.assertEqual(N.adx_normal(b"otra cosa"), b"otra cosa")


class Voces(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.d)
        self.sale = os.path.join(self.d, "PZS3US2.AFS")

    def test_el_original_no_se_escribe(self):
        self.assertFalse(N.normalizar(io.BytesIO(afs([adx(4, 1, 24000, 20), b"x" * 100, b""])), "PZS3US2.AFS", self.sale))
        self.assertEqual(os.listdir(self.d), [])

    @unittest.skipUnless(shutil.which("ffmpeg"), "sin ffmpeg")
    def test_voces_a_un_canal(self):
        ents = [adx(4, 1, 24000, 20), adx(3, 2, 24000, 50), b"x" * 100, adx(3, 2, 24000, 70), adx(3, 2, 48000, 80), b""]
        self.assertTrue(N.normalizar(io.BytesIO(afs(ents)), "PZS3US2.AFS", self.sale))
        self.assertEqual(os.listdir(self.d), ["PZS3US2.AFS"])
        with open(self.sale, "rb") as f:
            t, sal = N.indice(f), []
            for o, n in t:
                f.seek(o)
                sal.append(f.read(n))
            f.seek(8 + 8 * len(t))
            f.seek(struct.unpack("<I", f.read(4))[0] + 0x30)
            self.assertEqual(f.read(3), b"n1\0")
        self.assertEqual([sal[i] for i in (0, 2, 5)], [ents[i] for i in (0, 2, 5)])
        for i, muestras in ((1, 1600), (3, 2240), (4, 1280)):
            self.assertEqual((sal[i][0x12], sal[i][7], *struct.unpack_from(">II", sal[i], 8)), (4, 1, 24000, muestras))


class Texturas(unittest.TestCase):
    def test_tex0(self):
        t = N.cambiar_tex0(0xFFFF << 48 | 20 << 20, 256, 3, 4, 128, 64)
        c = N.campos(t)
        self.assertEqual((c["tbp"], c["cbp"], c["w"], c["h"], c["psm"]), (256, 3, 128, 64, 20))

    def test_codificar_y_leer(self):
        import numpy as np
        import bt3tex as b
        idx = np.random.default_rng(1).integers(0, 16, (128, 128), np.uint8)
        w, h, tbw, (uw, uh, dbw), px = N.codificar(idx)
        g, giro = b._mapa(uw, uh, dbw, w, h, 20, tbw)
        self.assertTrue((np.frombuffer(px, np.uint8)[g] >> giro & 15 == idx).all())


if __name__ == "__main__":
    unittest.main()
