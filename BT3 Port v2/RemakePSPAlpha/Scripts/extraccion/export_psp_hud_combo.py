#!/usr/bin/env python3
"""Exporta la hoja de sprites de la parte de combo del HUD para el programa de PSP.
    python3 export_psp_hud_combo.py <PZS3US1.AFS original> <carpeta salida>
Salida (junto al EBOOT, en assets/):
- hud_combo_tex.bin: la hoja de sprites de la palabra 5 de la cabecera del archivo de HUD (id 6; gHud->res[2] en
  Hud_Init, src/battle/hud_a.c), la de la parte de combo (HudCombo_Init, src/battle/hud_c_b.c): dígitos de los
  golpes (textura 0) y del daño (1), las etiquetas (2) y los cinco mensajes (3..7). Las hojas van seguidas: termina
  donde empieza la de la palabra 6.
Mismo formato BT3T que hud_tex.bin: usa `paquete` y `entrada_comun` de export_psp_interfaz.py sin cambiarlo (antes
esta salida estaba dentro de ese exportador; se separó al fusionar con UPDATE 3, que lo protege).
"""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from export_psp_interfaz import paquete, entrada_comun  # noqa: E402


def main():
    afs, out = sys.argv[1], sys.argv[2]
    os.makedirs(out, exist_ok=True)
    b = paquete(entrada_comun(read_id(afs, 6), 5))
    with open(os.path.join(out, "hud_combo_tex.bin"), "wb") as f:
        f.write(b)
    print("hud_combo_tex.bin: %d bytes" % len(b))


if __name__ == "__main__":
    main()
