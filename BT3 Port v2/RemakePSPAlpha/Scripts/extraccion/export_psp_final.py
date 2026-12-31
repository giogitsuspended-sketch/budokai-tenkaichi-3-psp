#!/usr/bin/env python3
"""Exporta el sitio de la pose del final (victoria o derrota) de cada escenario para el programa de PSP.

    python3 export_psp_final.py <PZS3US1.AFS original> <salida escenarios_final.bin>

BtlChar_PlaceRestart (src/battle/btl_char_ctl_d.c, flag 0xF3 de BtlAct_Action02 / 03): BtlStage_GetStartPlace(..., 1), el primer
StgPlace de altStarts (StgDataA +0x30 cuenta, +0x34 tabla; include/battle/stg_a.h). En 10 escenarios no es el de BtlStage_GetPlace.

escenarios_final.bin: el formato "ESLG" v1 de escenarios_lugar.bin (export_psp_lugar.py).
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from export_psp_lugar import N_ESC, LUGAR, u32  # noqa: E402


def final_escenario(d):
    """24 bytes {pos[3], target[3]} del archivo de escenario `d`, o None sin él."""
    data = u32(d, 8) // 4 * 4
    if data + 0x40 > len(d):
        return None
    n, p = u32(d, data + 0x30), data + u32(d, data + 0x34)
    if n == 0 or p + 0x20 > len(d):
        return None
    return d[p:p + 12] + d[p + 0x10:p + 0x1C]


def finales(afs):
    mascara, cuerpo = 0, b""
    for e in range(N_ESC):
        b = final_escenario(read_id(afs, 0x171 + e))
        if b is not None:
            mascara |= 1 << e
        cuerpo += b or b"\0" * LUGAR
    return b"ESLG" + struct.pack("<4I", 1, N_ESC, mascara & 0xFFFFFFFF, mascara >> 32) + cuerpo


if __name__ == "__main__":
    blob = finales(sys.argv[1])
    os.makedirs(os.path.dirname(os.path.abspath(sys.argv[2])), exist_ok=True)
    open(sys.argv[2], "wb").write(blob)
    print("%s: %d bytes" % (sys.argv[2], len(blob)))
