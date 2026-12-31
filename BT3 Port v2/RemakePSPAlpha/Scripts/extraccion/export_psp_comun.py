#!/usr/bin/env python3
"""Exporta la tabla común de cortes de cámara para el programa de PSP.

    python3 export_psp_comun.py <PZS3US1.AFS original> <salida comun_cortes.bin>

Origen: archivo 2 del AFS (común 2), tabla de la palabra 5 de su cabecera (gBtlChars->cutDefs, la tabla 1 de
ChrCam_RequestCut / ChrCam_StartCut, include/battle/btl_char_cam.h). Salida: los 40 ChrCamCutDef de 0x24 bytes tal
cual (1440 bytes): nodos A / A2 / C / C2, yaw, pitch, distancia y sus incrementos, segundos, flags del corte y de la
definición. El corte 0 es el de volver a la forma base (BtlAct_TransformB); el 5, el de las habilidades cinemáticas.
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402

N = 40
afs, out = sys.argv[1], sys.argv[2]
c2 = read_id(afs, 2)
base = struct.unpack_from("<I", c2, 4 * 5)[0]
blob = c2[base:base + N * 0x24].ljust(N * 0x24, b"\0")
os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
open(out, "wb").write(blob)
print("%s: %d bytes" % (out, len(blob)))
