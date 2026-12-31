#!/usr/bin/env python3
"""Exporta el rótulo del HUD de la demostración y de las repeticiones para el programa de PSP.

    python3 export_psp_hud_rotulo.py <PZS3US1.AFS original> <salida hud_rotulo_tex.bin>

La palabra 3 de la cabecera del archivo de HUD (id 6; gHud->res[4] en Hud_Init, src/battle/hud_a.c), que usa HudCaption
(src/battle/hud_a_c.c): la textura 0 es el logotipo del juego y la 1 el texto "Press START button".

Formato de salida: el paquete "BT3T" de export_psp_interfaz.py. Claude (Opus 5.6) para mofazz.
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from export_psp_interfaz import entrada_comun, paquete  # noqa: E402


def main():
    afs, out = sys.argv[1], sys.argv[2]
    blob = paquete(entrada_comun(read_id(afs, 6), 3))
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
    open(out, "wb").write(blob)
    n = struct.unpack_from("<I", blob, 8)[0]
    for i in range(n):
        w, h, bits, _, col, pix, _ = struct.unpack_from("<HHBBHII", blob, 16 + i * 16)
        print("  %2d: %3d x %3d, %d bits, %3d colores%s" % (i, w, h, bits, col, "" if pix else " (solo paleta)"))
    print("%s: %d bytes, %d entradas" % (out, len(blob), n))


if __name__ == "__main__":
    main()
