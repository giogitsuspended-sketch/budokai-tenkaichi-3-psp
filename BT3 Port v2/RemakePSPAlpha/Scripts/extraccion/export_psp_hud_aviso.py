#!/usr/bin/env python3
"""Exporta la hoja de sprites de la parte de avisos del HUD de combate para el programa de PSP.

    python3 export_psp_hud_aviso.py <PZS3US1.AFS original> <salida hud_aviso_tex.bin>

Origen: la hoja de la palabra 4 de la cabecera del archivo de HUD (id 6; gHud->res[1] en Hud_Init, src/battle/hud_a.c),
la de la parte de avisos (HudNotice_Init, src/battle/hud_e.c): los anuncios a pantalla completa (Ready!, Fight!, K.O.!,
Success / Perfect!, Ringout! / Time Up!, Winner!, Loser), el rayo que los cruza (textura 7) y la marca de repetición
(8). Las hojas van seguidas: termina donde empieza la de la palabra 5.
Formato de salida: el paquete "BT3T" de export_psp_interfaz.py (se usan sus funciones sin cambiarlas).
"""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from export_psp_interfaz import entrada_comun, paquete  # noqa: E402

afs, out = sys.argv[1], sys.argv[2]
blob = paquete(entrada_comun(read_id(afs, 6), 4))
os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
open(out, "wb").write(blob)
print("%s: %d bytes" % (out, len(blob)))
