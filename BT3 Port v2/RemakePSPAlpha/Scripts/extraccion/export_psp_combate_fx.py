#!/usr/bin/env python3
"""Exporta los datos comunes de las líneas de velocidad y del polvo de suelo para el programa de PSP.

    python3 export_psp_combate_fx.py <PZS3US1.AFS original> <carpeta assets>

Origen:
- archivo común 3, entrada 0x237: textura de las líneas (EftSpdLineMgr, src/battle/eft_m.c:129, EftTexSet_Load4);
- archivo común 3, entrada 0xB: texturas del polvo (EftGndDustMgr, src/battle/eft_z.c:1260, EftTexSet_Load8): la 0
  es la bocanada de cara a la cámara y la 2 la orientada (EFT_GDUST_PART_FAR);
- archivo 0x171 + escenario, entrada 2 (StgDataA, include/battle/stg_a.h): count78 / list78, los dos colores de luz
  del escenario (BtlStage_GetLightColors), 8 bytes; gris (0x80 x 7, 0) si el escenario no los tiene
  (EftGndDust_GetLightColors, src/battle/eft_aa.c:149).

Salida combate_fx.bin (little endian):
  +0   "BTFX", u32 versión (1), u32 número de escenarios (35), u32 0
  +16  u32 desplazamiento y tamaño del paquete de las líneas, u32 desplazamiento y tamaño del paquete del polvo
  +32  35 x 8 bytes: color al nacer y color al morir (r, g, b, a), tal cual, sin el +8 del alfa
  +312 ceros hasta +320; después, los dos paquetes BT3T (export_psp_interfaz.paquete), alineados a 16
El extractor de Windows (BT3Extractor.cs, ExportarCombateFx) escribe los mismos bytes.
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from export_psp_interfaz import paquete, entrada_comun  # noqa: E402

ESCENARIOS = 35
GRIS = bytes([0x80] * 7 + [0])
u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]


def luz(d):
    """BtlStage_GetLightColors del paquete del escenario `d`."""
    base = u32(d, 8) // 4 * 4
    if base + 0x80 > len(d):
        return GRIS
    n, o = u32(d, base + 0x78), base + u32(d, base + 0x7C)
    return d[o:o + 8] if 0 < n < 0x80000000 and o + 8 <= len(d) else GRIS


def combate_fx(afs):
    c3 = read_id(afs, 3)
    tabla = b"".join(luz(read_id(afs, 0x171 + e)) for e in range(ESCENARIOS))
    lineas, polvo = paquete(entrada_comun(c3, 0x237)), paquete(entrada_comun(c3, 0xB))
    lineas += b"\0" * (-len(lineas) % 16)
    ini = (32 + len(tabla) + 15) & ~15
    cab = b"BTFX" + struct.pack("<III", 1, ESCENARIOS, 0)
    cab += struct.pack("<IIII", ini, len(lineas), ini + len(lineas), len(polvo))
    cuerpo = cab + tabla
    return cuerpo + b"\0" * (ini - len(cuerpo)) + lineas + polvo


def main():
    afs, salida = sys.argv[1], sys.argv[2]
    os.makedirs(salida, exist_ok=True)
    b = combate_fx(afs)
    with open(os.path.join(salida, "combate_fx.bin"), "wb") as f:
        f.write(b)
    print("combate_fx.bin: %d bytes" % len(b))


if __name__ == "__main__":
    main()
