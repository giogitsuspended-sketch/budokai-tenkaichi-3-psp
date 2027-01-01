#!/usr/bin/env python3
"""Exporta la casilla de cada textura de los modelos de personaje (el número que el juego deja en el alfa del cuadro y con
el que ObjOutline_Draw traza las líneas interiores del contorno), para Logic/src/graficos/modelo.rs.

    python3 export_psp_casillas.py <PZS3US1.AFS original> <salida casillas.bin>

Origen: archivo de modelo 0x590 + c*10 + traje. BtlObjMdl_InitAlphaSlots (sys/gfxm_e_b.c): la casilla es el byte +0x2C de cada
entrada del archivo de texturas, de `texFirst` a `texFirst + texCount` (cabecera del modelo +0x4E, +0x4F). A la entrada
`texNoAlpha` (+0x54) el juego no le escribe la casilla en la paleta: sale 255 (sin número), igual que las que no existen.

Salida (little endian): 'BT3N', u32 versión = 1, u32 personajes, u32 texturas por traje = 32; y por personaje 8 trajes x 32
bytes: la casilla (0..15) de cada textura, en el orden de la tabla de texturas del BT3M (export_psp_model.py).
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
        return b"\xff" * TEX
    mems = members(d)
    m = mems[2]
    _, recs = parse_pmdl(m, vertices=False)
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
    casilla = {i: bt3tex.entry(tf, i)["raw"][0x2C] for i in range(primera, primera + cuantas) if i != sin}
    if len(sizes) > TEX or any(x > 15 for x in casilla.values()):
        raise SystemExit("personaje %d, traje %d: %d texturas, casillas %s" % (c, t, len(sizes), casilla))
    return bytes(casilla.get(origen(tf, i), 255) for i in sorted(sizes)).ljust(TEX, b"\xff")


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        sys.exit(2)
    regs = [traje((sys.argv[1], c, t)) for c in range(PERSONAJES) for t in range(8)]
    sal = struct.pack("<4s3I", b"BT3N", 1, PERSONAJES, TEX) + b"".join(regs)
    os.makedirs(os.path.dirname(os.path.abspath(sys.argv[2])), exist_ok=True)
    with open(sys.argv[2], "wb") as f:
        f.write(sal)
    print("%s: %d bytes, %d trajes" % (sys.argv[2], len(sal), sum(r[0] != 255 or r[1] != 255 for r in regs)))


if __name__ == "__main__":
    main()
