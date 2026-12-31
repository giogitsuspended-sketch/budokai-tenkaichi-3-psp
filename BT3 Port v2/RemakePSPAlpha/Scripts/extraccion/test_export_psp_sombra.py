"""Pruebas de export_psp_sombra.py (archivo BT3S). Necesitan el AFS original: $BT3_AFS o
../../../Source/respaldos/PZS3US1.AFS.original; sin él se saltan."""
import hashlib, math, os, struct, subprocess, sys, tempfile, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
AFS = os.environ.get("BT3_AFS") or os.path.join(HERE, "..", "..", "..", "Source", "respaldos", "PZS3US1.AFS.original")


def bt3m(chara, traje):
    with tempfile.TemporaryDirectory() as t:
        out = os.path.join(t, "m.bin")
        subprocess.run([sys.executable, "-B", os.path.join(HERE, "export_psp_model.py"), AFS, str(chara), out,
                        "--traje", str(traje)], check=True, capture_output=True)
        with open(out, "rb") as f:
            return f.read()


def lotes_bt3m(b):
    ntex, nlotes = struct.unpack_from("<II", b, 8)
    return [struct.unpack_from("<I", b, 48 + ntex * 16 + i * 16 + 4)[0] for i in range(nlotes)]


@unittest.skipUnless(os.path.exists(AFS), "sin AFS original")
class TestSombra(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        import export_psp_sombra
        cls.s = export_psp_sombra.exportar(AFS, 1, 0)
        cls.m = bt3m(1, 0)

    def cab(self):
        return struct.unpack_from("<4sIIIIIHHIII", self.s, 0)

    def test_lotes_como_el_bt3m(self):
        mag, ver, nlotes = self.cab()[:3]
        self.assertEqual((mag, ver), (b"BT3S", 1))
        nv = lotes_bt3m(self.m)
        self.assertEqual(nlotes, len(nv))
        for i in range(nlotes):
            self.assertEqual(struct.unpack_from("<I", self.s, 48 + i * 12 + 4)[0], nv[i])

    def test_normales_unitarias(self):
        nlotes = self.cab()[2]
        for i in range(nlotes):
            _, n, o = struct.unpack_from("<III", self.s, 48 + i * 12)
            for k in range(n):
                nx, ny, nz = struct.unpack_from("<3f", self.s, o + k * 32 + 8)
                l = math.sqrt(nx * nx + ny * ny + nz * nz)
                # largo variable en el original (0.09..1): se guarda tal cual
                self.assertTrue(0.01 < l < 1.01, l)

    def test_paletas_y_rampa(self):
        _, _, nlotes, npal, nseam, pseam, rw, rh, psm, orampa, opal = self.cab()
        self.assertGreater(npal, 0)
        for i in range(nlotes):
            self.assertLess(struct.unpack_from("<I", self.s, 48 + i * 12)[0], npal)
        if nseam:
            self.assertLess(pseam, npal)
        self.assertEqual((rw, rh, psm), (256, 1, 1))
        self.assertLessEqual(orampa + rw * rh, len(self.s))
        self.assertLessEqual(opal + npal * 1024, len(self.s))
        # rampa del archivo de luz: índice 255 - x (BtlObjLight_FindRes0, fila 0 en 0x3D40)
        self.assertEqual(self.s[orampa], 255)
        self.assertEqual(self.s[orampa + 255], 0)

    def test_seam_normales(self):
        import export_psp_sombra
        for ch in range(0, 160):
            try:
                s = export_psp_sombra.exportar(AFS, ch, 0)
            except SystemExit:
                continue
            nseam = struct.unpack_from("<I", s, 16)[0]
            if nseam:
                m = bt3m(ch, 0)
                self.assertEqual(struct.unpack_from("<I", m, 4)[0], 3)
                self.assertEqual(nseam, struct.unpack_from("<I", m, 0x24)[0])
                return
        self.skipTest("ningún personaje con seam")

    def test_bt3m_sin_cambios(self):
        h = hashlib.sha256(self.m).hexdigest()
        with open(os.path.join(HERE, "..", "extractor_windows", "huellas.txt"), encoding="utf-8") as f:
            txt = f.read()
        self.assertIn(h + "  c1_n0.bin", txt)


if __name__ == "__main__":
    unittest.main()
