#!/usr/bin/env python3
"""Exporta las tablas de la boca al hablar para el programa de PSP (Logic/src/animacion/cara.rs).

    python3 export_psp_caras.py <SLUS_216.78> <salida caras.bin>

Origen: .rodata del ejecutable, 0x2C6C20..0x2C6E58, tal cual: D_002C6C20 y D_002C6C40, los dos patrones de habla (7 y 5
claves {s16 fotograma, s16 forma de la boca}), y D_002C6C58..D_002C6E18, ocho pistas de giro de la mandíbula (4 claves
{f32 x, y, z, u32 fotograma}; las cuatro últimas para los modelos con el flag 0x400000). Las leen BtlObj_SetSubState,
BtlObjFace_PickJawKeys y BtlObjFace_Step (src/battle/bobj_a.c). El bloque va entero y seguido porque el juego recorre
las pistas de la mandíbula con el número de claves del patrón de habla.

Salida: 'BT3F', u32 versión = 1 y los 0x238 bytes.
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from extract_battle_data import slus_reader  # noqa: E402

INI, TAM = 0x2C6C20, 0x238

if __name__ == "__main__":
    if len(sys.argv) != 3:
        print(__doc__)
        sys.exit(2)
    b = slus_reader(sys.argv[1])(INI, TAM)
    # comprobación de que es el ejecutable esperado: los fotogramas de los dos patrones empiezan en 0 y crecen
    for o, n in ((0, 7), (0x20, 5)):
        f = [struct.unpack_from("<h", b, o + i * 4)[0] for i in range(n)]
        if f[0] != 0 or f != sorted(set(f)):
            raise SystemExit("no son las tablas de la boca: ¿es SLUS_216.78?")
    os.makedirs(os.path.dirname(os.path.abspath(sys.argv[2])), exist_ok=True)
    with open(sys.argv[2], "wb") as s:
        s.write(b"BT3F" + struct.pack("<I", 1) + b)
    print("%s: %d bytes" % (sys.argv[2], 8 + len(b)))
