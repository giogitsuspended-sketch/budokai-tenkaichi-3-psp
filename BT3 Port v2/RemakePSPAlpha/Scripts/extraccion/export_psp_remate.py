#!/usr/bin/env python3
"""Exporta el conjunto de emisores del remate de golpes seguidos (acción 0x66) de los personajes, para el programa de PSP.

    python3 export_psp_remate.py <PZS3US1.AFS original> <carpeta assets> [índices]

Origen (EftRushBurstMgr_Init, src/battle/eft_q.c): BtlScene_GetCharPackEntry(personaje, 7), la entrada 7 del mismo paquete
de efectos del que sale el aura de carga (la 2: export_psp_carga.py, que explica el formato BT3C). Las que son iguales en
varios personajes se escriben una sola vez, como remate_<k>.bin, y remates.bin dice cuál lleva cada uno: "BT3R", u32
versión (1), u32 personajes, u32 archivos y un byte por personaje (0xFF, ninguno). Escrito por Claude para mofazz.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from export_psp_carga import conjunto  # noqa: E402
from extract_model import members  # noqa: E402

PERSONAJES = 161


def main():
    afs, sal = sys.argv[1], sys.argv[2]
    cuales = [int(x, 0) for x in sys.argv[3:]] or range(PERSONAJES)
    hechos, quien = [], [0xFF] * PERSONAJES
    for c in cuales:
        try:
            b = conjunto(members(read_id(afs, 0x590 + c * 10 + 9))[5], 7)
        except (IndexError, struct.error, ValueError) as e:
            print("c%d: sin remate (%s)" % (c, e))
            continue
        if b not in hechos:
            hechos.append(b)
            with open(os.path.join(sal, "remate_%d.bin" % (len(hechos) - 1)), "wb") as f:
                f.write(b)
        quien[c] = hechos.index(b)
    with open(os.path.join(sal, "remates.bin"), "wb") as f:
        f.write(b"BT3R" + struct.pack("<III", 1, PERSONAJES, len(hechos)) + bytes(quien))
    print("remates: %d archivos (%s bytes) para %d personajes" % (len(hechos), ", ".join(str(len(b)) for b in hechos),
                                                                   sum(q != 0xFF for q in quien)))


if __name__ == "__main__":
    main()
