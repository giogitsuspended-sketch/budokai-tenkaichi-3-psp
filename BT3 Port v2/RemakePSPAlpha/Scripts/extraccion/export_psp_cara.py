#!/usr/bin/env python3
"""Exporta la cara del personaje para el HUD de combate del programa de PSP.

    python3 export_psp_cara.py <PZS3US1.AFS original> <personaje> <salida c<pers>_cara.bin>

Origen: miembro 0 del archivo del modelo 0x590 + personaje * 10 (traje 0; en los seis personajes de prueba es igual en
los ocho trajes). Es la hoja de la cara: BtlObj_BindTables la pone en mdl->unk38 (objeto + 0x50, la entrada 1 del
archivo, reubicada) y HudGauge_DrawFace (src/battle/hud_b.c) la dibuja en el nodo 11 del panel con la textura del
lado (0 o 1) de la hoja. Formato de salida: el paquete "BT3T" de export_psp_interfaz.py (dos texturas de 64 x 64 a 8
bits con su paleta).
"""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from extract_model import members  # noqa: E402
from export_psp_interfaz import paquete  # noqa: E402

afs, chara, out = sys.argv[1], int(sys.argv[2], 0), sys.argv[3]
blob = paquete(members(read_id(afs, 0x590 + chara * 10))[0])
os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
open(out, "wb").write(blob)
print("%s: %d bytes" % (out, len(blob)))
