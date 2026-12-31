#!/usr/bin/env python3
"""export_psp_interfaz.filas16: las imágenes de un BT3T con filas de menos de 16 bytes (16 x 16 a 4 bits = 8 bytes,
8 x 8 a 4 bits = 4 bytes) se guardan con cada fila rellenada a 16 bytes y el bit 2 en el byte +5 de su entrada
(FILA16 de Logic/src/graficos/texpack.rs, que entonces da al GE 16 bytes de paso entre filas). Las de 16 bytes o más
quedan como estaban. Imágenes sintéticas: sin datos del juego. Escrito por Claude (transformación SSJ, texturas)."""
import os, sys, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)


class Filas16(unittest.TestCase):
    def test_16x16_de_4_bits_rellena_cada_fila_a_16_bytes(self):
        import export_psp_interfaz as ei
        px = bytes(range(16 * 8))  # 16 filas de 8 bytes
        out, marca = ei.filas16(px, 16, 16, 4)
        self.assertEqual(marca, 2)
        self.assertEqual(len(out), 16 * 16)
        for y in range(16):
            self.assertEqual(out[y * 16:y * 16 + 8], px[y * 8:y * 8 + 8])
            self.assertEqual(out[y * 16 + 8:y * 16 + 16], b"\0" * 8)

    def test_8x8_de_4_bits_filas_de_4_bytes(self):
        import export_psp_interfaz as ei
        px = bytes(range(8 * 4))
        out, marca = ei.filas16(px, 8, 8, 4)
        self.assertEqual(marca, 2)
        self.assertEqual(out[16:20], px[4:8])

    def test_fila_de_16_bytes_queda_igual(self):
        import export_psp_interfaz as ei
        px = bytes(range(256)) * 2  # 32 x 16 a 4 bits: 16 bytes por fila
        out, marca = ei.filas16(px, 32, 16, 4)
        self.assertEqual((out, marca), (px, 0))

    def test_8_bits_de_16_de_ancho_queda_igual(self):
        import export_psp_interfaz as ei
        px = bytes(range(256))
        self.assertEqual(ei.filas16(px, 16, 16, 8), (px, 0))


if __name__ == "__main__":
    unittest.main()
