#!/usr/bin/env python3
"""Exporta los parámetros de combate de un personaje para el programa de PSP (test_1).

    python3 export_psp_params.py <PZS3US1.AFS original> <indice> <salida.bin>

Salida (10256 bytes,los miembros tal cual del archivo de modelo; ver extract_battle_data.py y btl_tech_a/b.h):
  0x000 parámetros generales (miembro 0x11, 256 bytes): +0x30 kiCharge /s, +0x38 kiRegen /s, ...
  0x100 13 ki blasts (miembro 0x13, 704 bytes): registro de 0x34, +0x0C ki que cuesta
  0x3C0 movimiento (miembro 0x14, 192 bytes): f32 velocidad[20] en 10 km/h, +0x74 giro grados/s
  0x480 cortes de cámara propios (miembro 0x1B, 384 bytes): ChrCamCutDef de 0x24 (ver extract_camara.py)
  0x600 técnicas de las ranuras 2..4 (miembro 0x17, 640 bytes): BtlSuperData, arrays de 3 (ver ver_tecnicas.py y
        Docs/habilidades/LANZAMIENTO_HABILIDADES.md)
  0x880 habilidades de las ranuras 0..1 (miembro 0x18, 256 bytes): BtlSkillData, arrays de 2 (campos en
        extract_battle_data.py, SKILL). Desde RemakePSPAlpha_06 (L + O / L + arriba + O).
  0x980 registros de ataque (miembro 0x12, 0xA3 x 0x30 = 7824 bytes): BtlAtkRecord (include/battle/btl_tech_a.h):
        daño, empujes, reacciones, guardias, sacudidas. Propuesta de RemakePSPAlpha_09 (archivo de 10256 bytes).
"""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from extract_model import members  # noqa: E402

afs, chara, out = sys.argv[1], int(sys.argv[2], 0), sys.argv[3]
m = members(read_id(afs, 0x590 + chara * 10))
blob = m[0x11][:256].ljust(256, b"\0") + m[0x13][:704].ljust(704, b"\0") + m[0x14][:192].ljust(192, b"\0") + m[0x1B][:384].ljust(384, b"\0") \
    + m[0x17][:640].ljust(640, b"\0") + m[0x18][:256].ljust(256, b"\0") + m[0x12][:0xA3 * 0x30].ljust(0xA3 * 0x30, b"\0")
os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
open(out, "wb").write(blob)
print("%s: %d bytes" % (out, len(blob)))
