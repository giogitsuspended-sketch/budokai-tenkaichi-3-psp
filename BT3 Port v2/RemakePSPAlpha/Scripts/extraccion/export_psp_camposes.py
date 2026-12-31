#!/usr/bin/env python3
"""Exporta las cámaras de la entrada, la victoria y la derrota de cada personaje para el programa de PSP.

    python3 export_psp_camposes.py <PZS3US1.AFS original> <salida comun_camposes.bin>

Origen: archivo 0x590 + personaje * 10 (su modelo, traje 1), entradas 0x29..0x2B: las tres animaciones de cámara
("CMAn", DemoCamAnim de include/battle/btl_demo_cam.h) que BtlObj_BindTables (bobj_a.c:2327) enlaza en el objeto + 0xB0
y DemoCam_PlayObjAnim pone en la entrada (0), la victoria (1) y la derrota (2) (btl_seq.c:868 / 1056 / 1061).
Salida: 162 u32 con el inicio de cada personaje (el último, el final) y, por personaje, un paquete como los de
`c<pers>_camtec.bin`: 5 u32 (4, inicio de cada animación y final) y las animaciones tal cual (las que falten, vacías).
"""
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from afs_list import read_id  # noqa: E402

N = 161


def entrada(b, i):
    ini, fin = (x >> 2 << 2 for x in struct.unpack_from("<II", b, 4 * i))
    return b[ini:fin] if 0 < ini <= fin <= len(b) else b""


def main():
    packs = []
    faltan = 0
    for c in range(N):
        b = read_id(sys.argv[1], 0x590 + c * 10)
        a = [entrada(b, 0x29 + i) for i in range(3)]
        for x in a:
            faltan += x[:4] != b"CMAn"
        a = [x + bytes(-len(x) % 4) if x[:4] == b"CMAn" else b"" for x in a]
        o, p = 0x14, [4]
        for x in a:
            p.append(o)
            o += len(x)
        p.append(o)
        packs.append(struct.pack("<5I", *p) + b"".join(a))
    o, ini = 4 * (N + 1), []
    for p in packs + [b""]:
        ini.append(o)
        o += len(p)
    os.makedirs(os.path.dirname(os.path.abspath(sys.argv[2])), exist_ok=True)
    with open(sys.argv[2], "wb") as f:
        f.write(struct.pack("<%dI" % (N + 1), *ini) + b"".join(packs))
    print("%s: %d bytes, la mayor %d, %d animaciones que faltan" % (sys.argv[2], o, max(map(len, packs)), faltan))


if __name__ == "__main__":
    main()
