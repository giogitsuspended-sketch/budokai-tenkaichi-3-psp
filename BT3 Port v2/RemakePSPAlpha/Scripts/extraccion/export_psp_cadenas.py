#!/usr/bin/env python3
"""Exporta los parámetros del movimiento secundario (pelo, colas, tela) y de la cabeza para el programa de PSP.

    python3 export_psp_cadenas.py <PZS3US1.AFS original> <salida cadenas.bin>

Entrada 0x17 del archivo del modelo 0x590 + personaje * 10 (BtlObj_BindTables, src/battle/bobj_a.c:2363 ->
mdl->chain): BObjChainParam (include/battle/bobj_b.h) en +0x000..+0x34F y los límites de la cabeza (BtlCtlParam,
include/battle/btl_char_ctl.h) en +0x350..+0x354.

cadenas.bin "CADN" v1 (little endian): 'CADN', u32 version=1, u32 n=161, u32 tam=0x358, 35 x f32[4] (viento de cada
escenario, StgData +0x24, BtlStage_GetLightDir: dirección y fuerza en w; BObjChain*_Step) y n x tam bytes tal cual.
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402

N, TAM, N_ESC = 161, 0x358, 35


def entrada(d, k):
    a, b = struct.unpack_from("<2I", d, 4 * k)
    return d[a:b]


def viento(d):
    data = struct.unpack_from("<I", d, 8)[0] // 4 * 4
    n, p = struct.unpack_from("<2I", d, data + 0x20)
    return d[data + p:data + p + 16] if n else b"\0" * 16


if __name__ == "__main__":
    afs = sys.argv[1]
    o = b"CADN" + struct.pack("<3I", 1, N, TAM)
    o += b"".join(viento(read_id(afs, 0x171 + e)) for e in range(N_ESC))
    o += b"".join(entrada(read_id(afs, 0x590 + c * 10), 0x17)[:TAM].ljust(TAM, b"\0") for c in range(N))
    os.makedirs(os.path.dirname(os.path.abspath(sys.argv[2])), exist_ok=True)
    open(sys.argv[2], "wb").write(o)
    print("%s: %d bytes" % (sys.argv[2], len(o)))
