#!/usr/bin/env python3
"""Un carga.bin sin imágenes, del tamaño justo, para compilar COMBATE.PBP sin nada del disco. Conversor/convertir.py pone las imágenes de cada uno en ese
hueco: lo encuentra por la marca, y comprueba el tamaño.

    python3 carga_vacia.py <carga.bin>

Escrito por Claude."""
import os, struct, sys

sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "Conversor")]
import exportar_carga as c  # noqa: E402
from convertir import MARCA_CARGA  # noqa: E402

tam = 12 + 12 * len(c.IMAGENES) + 3 * 1024 + sum(max(1, round(w * c.ESCALA_X)) * max(1, round(h * c.ESCALA_Y)) for *_, w, h in c.IMAGENES)
open(sys.argv[1], "wb").write((MARCA_CARGA + struct.pack("<I", tam)).ljust(tam, b"\0"))
print("%d bytes" % tam)
