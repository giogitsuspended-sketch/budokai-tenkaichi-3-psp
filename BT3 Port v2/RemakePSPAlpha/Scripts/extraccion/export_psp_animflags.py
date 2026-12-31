#!/usr/bin/env python3
"""Exporta la tabla de flags de animación para el programa de PSP.

    python3 export_psp_animflags.py <PZS3US1.AFS original> <salida comun_animflags.bin>

Origen: archivo 2 del AFS (común 2), tabla de la palabra 3 de su cabecera (gBtlChars->tbl[0], la que lee
BtlAnim_GetFlags(id) para id < 0x19E; la tabla del disco tiene 448 palabras). Salida: las 0x19E palabras de 32 bits
tal cual (1656 bytes), una por id de animación. Bits conocidos (include/battle/btl_char_status.h y
extract_battle_data.py): 0x80000000 BtlObjAnim_RebaseRoot, 0x40000000 BtlObjAnim_ZeroRootAxes(1, 1, 1),
0x20000000 se reproduce con el archivo del rival (BtlObjAnim_PlayFrom), 2 con 0x80000000 quita la x de la raíz,
0x10 lo prueba el gestor, 0x10000 carga de ki, 0x8000 en el aire, 0x800 daño a la mitad, 0x100 / 0x200 / 0x1000 /
0x2000 / 0x4000 eligen la reacción del registro de ataque.
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402

N = 0x19E
afs, out = sys.argv[1], sys.argv[2]
c2 = read_id(afs, 2)
base = struct.unpack_from("<I", c2, 4 * 3)[0]
blob = c2[base:base + N * 4].ljust(N * 4, b"\0")
os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
open(out, "wb").write(blob)
print("%s: %d bytes" % (out, len(blob)))
