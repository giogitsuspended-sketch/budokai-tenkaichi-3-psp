#!/usr/bin/env python3
"""Exporta el bloque de cuerpo (volúmenes del cuerpo) de un personaje para el programa de PSP.

    python3 export_psp_cuerpo.py <PZS3US1.AFS original> <personaje> <salida c<pers>_cuerpo.bin>

Origen: miembro 1 del archivo del modelo 0x590 + personaje * 10 (traje 0; en los seis personajes de prueba es igual en
todos los trajes). Es `mdl->body` (BobjBodyData, include/battle/bobj_a.h) tal cual: cabecera de 0x10 bytes
(+0x00 s32, +0x04 f32) y luego partes BobjBodyPart de 0x1D0 bytes hasta la que tiene el bit 0 de +0x00: +0x04 nodo,
+0x10 centro en el espacio del modelo (menos el reposo del hueso = espacio del nodo, BtlObjBody_UpdateParts), +0x40
caja orientada BobjObb (sus esquinas locales en +0x40 + 0x90 dan los semiejes). Lo leen BtlObjBody_Init y
BtlBodyHit_TestVolumes (ver Docs/port/VOLUMENES_GOLPE.md).
"""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from extract_model import members  # noqa: E402

afs, chara, out = sys.argv[1], int(sys.argv[2], 0), sys.argv[3]
blob = members(read_id(afs, 0x590 + chara * 10))[1]
os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
open(out, "wb").write(blob)
print("%s: %d bytes" % (out, len(blob)))
