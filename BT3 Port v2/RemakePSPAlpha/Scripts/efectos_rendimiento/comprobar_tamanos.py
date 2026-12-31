#!/usr/bin/env python3
"""Comprueba que los efectos ligeros de cada personaje caben en lo que aparta el juego (assets/tamanos.bin). El programa se fía de ello:
con el mod «Rendimiento» no mide los archivos (`mods::de_otro`, `pide_efectos`). Hay que pasarlo después de hacer efectos nuevos.

    python3 comprobar_tamanos.py <carpeta assets> <carpeta mods/Rendimiento>

Sale con 1 si alguno no cabe. Escrito por Claude, a petición del usuario.
"""
import os, pathlib, struct, sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "extraccion"))
from export_psp_tamanos import ESPECIALES, FIJOS, a64, tablas


def main(assets, ligeros):
    t = open(os.path.join(assets, "tamanos.bin"), "rb").read()
    mal = 0
    for c in range(struct.unpack_from("<I", t, 8)[0]):
        r = {}
        for s in FIJOS + ESPECIALES:
            for d in (ligeros, assets):
                p = os.path.join(d, "c%d_%s.bin" % (c, s))
                if os.path.exists(p):
                    r[s] = p
                    break
        mide = lambda s: a64(os.path.getsize(r[s])) if s in r else 0
        n = sum(map(mide, FIJOS)) + max(map(mide, ESPECIALES)) + sum(a64(tablas(r[s])) for s in ESPECIALES if s in r)
        hay = struct.unpack_from("<I", t, 20 + c * 8)[0]
        if n > hay:
            mal += 1
            print("c%d: piden %d bytes y se apartan %d" % (c, n, hay))
    print("no caben: %d" % mal)
    return mal > 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:3]))
