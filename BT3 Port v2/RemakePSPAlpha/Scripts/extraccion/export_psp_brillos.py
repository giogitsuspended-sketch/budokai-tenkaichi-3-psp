#!/usr/bin/env python3
"""Exporta el nivel de brillo de cada textura de los modelos de personaje (el halo dorado del Super Saiyan), para el
programa de PSP (Logic/src/graficos/brillo.rs).

    python3 export_psp_brillos.py <PZS3US1.AFS original> <salida brillos.bin>

Origen: archivo de modelo 0x590 + c*10 + traje. BtlObjMdl_InitAlphaSlots (sys/gfxm_e_b.c): cada entrada del archivo de
texturas trae su casilla (byte +0x2C) y su alfa (byte +0x2D, más de 0x80 pasa a 0x7F); solo cuentan las entradas de
`texFirst` a `texFirst + texCount` (cabecera del modelo +0x4E, +0x4F) y la `texNoAlpha` (+0x54, 0 = ninguna) vale 0. El
alfa de la casilla es el peso con que ObjGlow_Draw (sys/gfxm_a.c) suma el cuadro difuminado (0x80 = 1).

Salida (little endian): 'BT3G', u32 versión = 1, u32 personajes, u32 texturas por traje = 32; y por personaje 8 trajes x 32
bytes: el alfa de cada textura, en el orden de la tabla de texturas del BT3M (export_psp_model.py).
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
import bt3tex  # noqa: E402
from extract_model import members, parse_pmdl, find_texfile, tex0_info, origen  # noqa: E402
from export_psp_model import leer_seam  # noqa: E402

PERSONAJES, TEX = 161, 32


def traje(a):
    afs, c, t = a
    d = read_id(afs, 0x590 + c * 10 + t)
    if len(d) <= 64:
        return b"\0" * TEX
    mems = members(d)
    m = mems[2]
    _, recs = parse_pmdl(m, vertices=False)
    # las texturas del BT3M, en su orden (export_psp_model.py)
    tex0s = [b["tex0a"] for r in recs for b in r.get("batches", [])]
    seam = leer_seam(m)
    if seam:
        tex0s.append(seam["tex0"])
    minc = min(tex0_info(x)["cbp"] for x in tex0s)
    sizes = {}
    for x in tex0s:
        ti = tex0_info(x)
        sizes[ti["cbp"] - minc] = (ti["w"], ti["h"])
    _, tf = find_texfile(mems, sizes)
    primera, cuantas, sin = m[0x4E], m[0x4F], m[0x54] or -1
    casilla, alfa = {}, [0] * 16
    for i in range(primera, primera + cuantas):
        raw = bt3tex.entry(tf, i)["raw"]
        casilla[i] = raw[0x2C]
        alfa[raw[0x2C]] = 0 if i == sin else min(raw[0x2D], 0x7F)
    ids = sorted(sizes)
    if len(ids) > TEX:
        raise SystemExit("personaje %d, traje %d: %d texturas" % (c, t, len(ids)))
    ids = [origen(tf, i) for i in ids]
    return bytes(alfa[casilla[i]] if i in casilla and i != sin else 0 for i in ids).ljust(TEX, b"\0")


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        sys.exit(2)
    regs = [traje((sys.argv[1], c, t)) for c in range(PERSONAJES) for t in range(8)]
    sal = struct.pack("<4s3I", b"BT3G", 1, PERSONAJES, TEX) + b"".join(regs)
    os.makedirs(os.path.dirname(os.path.abspath(sys.argv[2])), exist_ok=True)
    with open(sys.argv[2], "wb") as f:
        f.write(sal)
    print("%s: %d bytes, %d trajes con brillo, niveles %s" % (sys.argv[2], len(sal), sum(any(r) for r in regs),
                                                             sorted({x for r in regs for x in r if x})))


if __name__ == "__main__":
    main()
