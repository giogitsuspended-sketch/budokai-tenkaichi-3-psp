#!/usr/bin/env python3
"""Exporta las animaciones de cámara de las técnicas de un personaje para el programa de PSP.

    python3 export_psp_camtec.py <PZS3US1.AFS original> <indice> <salida c<indice>_camtec.bin>

Origen: archivo 0x590 + indice * 10 + 9 (el segundo archivo de animaciones del personaje), entrada 6: el paquete que
el juego enlaza en el objeto + 0x58 (BtlObj_BindTables, mdl->unk40) y lee con BtlScene_GetCharPackEntry. Se copia su
entrada 8 tal cual: un paquete cuyas entradas 1..3 son las animaciones de cámara ("CMAn", DemoCamAnim de
include/battle/btl_demo_cam.h) de las técnicas de las ranuras 2..4 (vacías si la técnica no tiene). Las usa
EftRushShot_StartCam (eft_k.c) cuando un rush conecta: la cámara de la secuencia (p. ej. Meteor Smash).
Offsets de los paquetes: palabra i redondeada a 4 (BtlScene_GetPackEntry).
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402


def entrada(b, i):
    ini = struct.unpack_from("<I", b, 4 * i)[0] >> 2 << 2
    fin = struct.unpack_from("<I", b, 4 * (i + 1))[0] >> 2 << 2
    return b[ini:fin]


afs, chara, out = sys.argv[1], int(sys.argv[2], 0), sys.argv[3]
blob = entrada(entrada(read_id(afs, 0x590 + chara * 10 + 9), 6), 8)
os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
open(out, "wb").write(blob)
print("%s: %d bytes" % (out, len(blob)))
