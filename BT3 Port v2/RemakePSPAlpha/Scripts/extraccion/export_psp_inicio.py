#!/usr/bin/env python3
"""Exporta las posiciones iniciales del combate de cada escenario para el programa de PSP.

    python3 export_psp_inicio.py <PZS3US1.AFS original> <salida escenarios_inicio.bin>

BtlStage_GetStartPlace (src/battle/stg_a_b.c:812): el luchador del jugador `lado` (0 / 1) empieza en starts[lado]
(StgDataA +0x28 cuenta, +0x2C tabla de StgPlace {Vec4 pos, Vec4 target}; include/battle/stg_a.h), caído al suelo y
mirando al target.

escenarios_inicio.bin "ESIN" v1 (little endian): 'ESIN', u32 version=1, u32 n=36, u32 mascara_baja, u32 mascara_alta
(bit e = el escenario e tiene los dos puntos); después n x 2 x {f32 pos[3], f32 target[3]} tal cual del archivo
0x171 + e: port = (x, y, z) x 0.1, como escenarios_lugar.bin. Escenario sin puntos = ceros.
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from export_psp_lugar import N_ESC, u32  # noqa: E402


def inicio_escenario(d):
    """48 bytes de los dos primeros StgPlace de salida del archivo de escenario `d`, o None si no los tiene."""
    data = u32(d, 8) // 4 * 4
    if data + 0x40 > len(d):
        return None
    n, p = u32(d, data + 0x28), data + u32(d, data + 0x2C)
    if n < 2 or p + 0x40 > len(d):
        return None
    return b"".join(d[p + k:p + k + 12] for k in (0, 0x10, 0x20, 0x30))


def inicios(afs):
    mascara, cuerpo = 0, b""
    for e in range(N_ESC):
        b = inicio_escenario(read_id(afs, 0x171 + e))
        if b is not None:
            mascara |= 1 << e
        cuerpo += b or b"\0" * 48
    return b"ESIN" + struct.pack("<4I", 1, N_ESC, mascara & 0xFFFFFFFF, mascara >> 32) + cuerpo


if __name__ == "__main__":
    blob = inicios(sys.argv[1])
    os.makedirs(os.path.dirname(os.path.abspath(sys.argv[2])), exist_ok=True)
    open(sys.argv[2], "wb").write(blob)
    print("%s: %d bytes" % (sys.argv[2], len(blob)))
