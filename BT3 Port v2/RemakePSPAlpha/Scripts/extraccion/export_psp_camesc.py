#!/usr/bin/env python3
"""Exporta las tres vistas del principio del combate de cada escenario para el programa de PSP.

    python3 export_psp_camesc.py <PZS3US1.AFS original> <salida comun_camesc.bin>

Origen: archivo 0x171 + escenario, entradas 3..5 (BtlStage_GetFileMember 0..2, stg_b.c): las tres animaciones de cámara
("CMAn", DemoCamAnim de include/battle/btl_demo_cam.h) que DemoCam_PlayStageAnim pone, en el mundo, una detrás de otra en
el estado 0 de la secuencia del combate (BtlSeqStageIntro_PreUpdate, btl_seq.c:1147).
Salida: 36 u32 con el inicio de cada escenario (el último, el final) y, por escenario, un paquete como los de
`c<pers>_camtec.bin` y `comun_camposes.bin`: 5 u32 (4, inicio de cada animación y final) y las animaciones tal cual.
"""
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from afs_list import read_id  # noqa: E402

N = 35


def entrada(b, i):
    ini, fin = (x >> 2 << 2 for x in struct.unpack_from("<II", b, 4 * i))
    return b[ini:fin] if 0 < ini <= fin <= len(b) else b""


def main():
    packs, faltan, largos = [], [], []
    for e in range(N):
        b = read_id(sys.argv[1], 0x171 + e)
        a = [entrada(b, 3 + i) for i in range(3)]
        faltan += [(e, i) for i, x in enumerate(a) if x[:4] != b"CMAn"]
        a = [x + bytes(-len(x) % 4) if x[:4] == b"CMAn" else b"" for x in a]
        largos.append([round(struct.unpack_from("<f", x, 0x14)[0], 1) if x else 0 for x in a])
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
    print("%s: %d bytes, el mayor %d; faltan (escenario, vista): %s" % (sys.argv[2], o, max(map(len, packs)), faltan))
    print("longitudes:", largos)


if __name__ == "__main__":
    main()
