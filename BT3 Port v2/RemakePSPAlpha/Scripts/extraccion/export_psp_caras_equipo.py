#!/usr/bin/env python3
"""Exporta las caras pequeñas del panel de equipo del HUD para el programa de PSP (Logic/src/interfaz/hud_equipo.rs).

    python3 export_psp_caras_equipo.py <PZS3US1.AFS original> <salida caras_equipo.bin>

Origen: los archivos 8 + personaje * 2 + lado (BTL_FILE_CHARA_DATA; BattleLoad_*, src/battle/battle_load.c, los pide para
cada miembro y los deja en BattleMember + 0x58), hojas de una sola textura de 64 x 32 a 8 bits: la que HudTeam_DrawFaceA y
HudTeam_DrawFaceB (src/battle/hud_a_b.c) ponen sobre la placa del que espera.

Salida: los dos paquetes "BT3T" (export_psp_interfaz.py) de cada personaje, el del lado 0 y el del lado 1, seguidos y
todos de 3104 bytes: el de `personaje` y `lado` empieza en (personaje * 2 + lado) * 3104.
"""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from export_psp_interfaz import paquete  # noqa: E402

PERSONAJES, TAM = 161, 3104

if __name__ == "__main__":
    if len(sys.argv) != 3:
        print(__doc__)
        sys.exit(2)
    afs, out = sys.argv[1], sys.argv[2]
    todo = bytearray()
    for i in range(PERSONAJES * 2):
        b = paquete(read_id(afs, 8 + i))
        if len(b) != TAM:
            sys.exit("personaje %d, lado %d: %d bytes en vez de %d" % (i // 2, i % 2, len(b), TAM))
        todo += b
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
    open(out, "wb").write(todo)
    print("%s: %d bytes" % (out, len(todo)))
