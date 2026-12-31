#!/usr/bin/env python3
"""Exporta la textura de las ráfagas de rayos radiales (EftRay) para el programa de PSP.

    python3 export_psp_rayos.py <PZS3US1.AFS original> <salida rayos.bin>

Origen: archivo común 3, entrada 10 (EftRayMgr_Init, src/battle/eft_s.c). Una textura de 32 x 32 a 8 bits en el paquete
"BT3T" de export_psp_interfaz.py. El extractor de Windows (BT3Extractor.cs, ExportarRayos) escribe los mismos bytes.
"""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from export_psp_interfaz import paquete, entrada_comun  # noqa: E402

if __name__ == "__main__":
    afs, salida = sys.argv[1], sys.argv[2]
    b = paquete(entrada_comun(read_id(afs, 3), 10))
    os.makedirs(os.path.dirname(os.path.abspath(salida)), exist_ok=True)
    with open(salida, "wb") as f:
        f.write(b)
    print("%s: %d bytes" % (salida, len(b)))
