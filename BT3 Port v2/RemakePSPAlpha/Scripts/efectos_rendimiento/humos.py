#!/usr/bin/env python3
"""Humo ligero de los escenarios para «Rendimiento» (e<NN>_humo.bin; formato en Scripts/extraccion/export_psp_humo.py).

    python3 humos.py <assets> <salida>

Cada columna del juego son hasta 40 nubes transparentes (efectos/humo.rs, NUBES), una encima de otra, con una textura de 128 x 128 que lejos se
ve en unos 30 píxeles: el GE paga las capas y los texeles. Aquí quedan VIVAS nubes, más opacas para que la columna tape lo mismo, y la
textura a 32 x 32. Los géiseres y la tormenta no cambian. Claude para mofazz.
"""
import glob, os, struct, sys
import numpy as np
from cielos import escribir_tex, leer_tex, paleta, reducir

VIVAS = int(os.environ.get("VIVAS", 14))
NUBES = 40
TOPE = 127          # el alfa de una nube, de 128


def vivas(vida, cada):
    """Nubes de media: nace una de cada `cada` pasos y dura `vida` + 0..29, hasta llenar los 40 huecos."""
    return min(NUBES, (vida + 14.5) / max(cada, 1))


def opacidad(a, n):
    """El alfa (0..1) de cada una de n nubes para dejar pasar la misma luz que 40 de alfa `a`."""
    return 1 - (1 - a) ** n


def aligerar(b):
    ng, nh, tormenta, fin = struct.unpack_from("<4I", b, 4)
    if nh == 0:
        return None
    c = bytearray(b[:fin])
    ganan = []
    for i in range(nh):
        o = 32 + (ng + i) * 48
        vida, cada = struct.unpack_from("<2f", b, o + 24)
        n = vivas(vida, cada)
        if n <= VIVAS:
            ganan.append(1.0)
            continue
        nuevo = max(cada, round((vida + 14.5) / VIVAS))
        struct.pack_into("<f", c, o + 28, nuevo)
        ganan.append(n / vivas(vida, nuevo))
    # el alfa medio de la textura donde hay humo: con él se calcula cuánto más opaca va cada nube
    ents = leer_tex(b[fin:])
    t = ents[2]
    rgba = t["pal"][t["idx"]].astype(float)
    f = t["w"] // 32
    chica = reducir(rgba, f, f)
    dentro = chica[..., 3] > 8
    sube = 1.0
    for i, g in enumerate(ganan):
        o = 32 + (ng + i) * 48
        if g > 1:
            medio = chica[..., 3][dentro].mean() / 255
            quiere = opacidad(b[o + 35] / 128 * medio, g) / medio * 128
            c[o + 35] = min(TOPE, round(quiere))
            sube = max(sube, quiere / TOPE)
    # lo que no cabe en el alfa de la nube, en el de la textura (común a todas)
    if sube > 1:
        chica[..., 3] = np.minimum(255, chica[..., 3] * sube)
        for i, g in enumerate(ganan):
            o = 32 + (ng + i) * 48
            if c[o + 35] < TOPE:
                c[o + 35] = max(1, round(c[o + 35] / sube))
    p, idx = paleta([chica], t["pal"])
    ents[2] = dict(idx=idx[0], bits=t["bits"], pal=p)
    return bytes(c) + escribir_tex(ents)


def main():
    ent, sal = sys.argv[1:3]
    os.makedirs(sal, exist_ok=True)
    for r in sorted(glob.glob(os.path.join(ent, "e[0-9][0-9]_humo.bin"))):
        b = open(r, "rb").read()
        n = aligerar(b)
        if n is None:
            continue
        with open(os.path.join(sal, os.path.basename(r)), "wb") as f:
            f.write(n)
        ng, nh = struct.unpack_from("<2I", b, 4)
        v = lambda d: ["%.0f x %d" % (vivas(*struct.unpack_from("<2f", d, 32 + (ng + i) * 48 + 24)), d[32 + (ng + i) * 48 + 35]) for i in range(nh)]
        print(os.path.basename(r), len(b), "->", len(n), "bytes; nubes x alfa:", v(b), "->", v(n))


if __name__ == "__main__":
    main()
