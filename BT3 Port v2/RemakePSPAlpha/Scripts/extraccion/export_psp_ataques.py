#!/usr/bin/env python3
"""Exporta la tabla de ataques del roster para el programa de PSP.

    python3 export_psp_ataques.py <PZS3US1.AFS original> <salida comun_ataques.bin>

Origen: archivo 2 del AFS (común 2), tabla de la palabra 7 de su cabecera (gBtlChars->tbl[3] = roster + 0x2C,
BtlChar_AllocAll en btl_char_mgr.c). Salida: los 62 registros de 0x18 bytes tal cual (1488 bytes), uno por acción de
ataque 0x70..0xAD (índice = acción - 0x70). Campos conocidos (BtlActAttackRec, include/battle/btl_char_action.h, y
BtlTechAtkAction, btl_tech_a.h): +0x03 registro de ataque que usa la acción, +0x04 partes, +0x05 tipo 0..8
(BtlDecide_QueueAttack), +0x06 movimiento, +0x08 f32, +0x0C, +0x0D / +0x0E siguientes, +0x0F / +0x10 siguientes en
el modo potenciado, +0x11 / +0x12 cortes de cámara, +0x13 bit de habilidad necesario (< 0: siempre), +0x14 flags.
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402

N = 0xAE - 0x70
afs, out = sys.argv[1], sys.argv[2]
c2 = read_id(afs, 2)
base = struct.unpack_from("<I", c2, 4 * 7)[0]
blob = c2[base:base + N * 0x18].ljust(N * 0x18, b"\0")
os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
open(out, "wb").write(blob)
print("%s: %d bytes" % (out, len(blob)))
