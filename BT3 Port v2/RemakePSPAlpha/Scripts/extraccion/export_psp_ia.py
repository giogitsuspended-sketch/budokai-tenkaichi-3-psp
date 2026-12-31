#!/usr/bin/env python3
"""Exporta los datos de la IA del oponente (CPU) para el programa de PSP. Escrito por Claude (RemakePSPAlpha_45).

    python3 export_psp_ia.py <PZS3US1.AFS original> <SLUS_216.78> <salida comun_ia.bin>
    python3 export_psp_ia.py --personaje <PZS3US1.AFS original> <chara> <salida c<chara>_ia.bin>

comun_ia.bin (todo little endian):
  0x000 'IA01'
  0x004 s32 tipo de IA (aiType) que reciben los luchadores sin objeto de IA: el de la entrada 0 de la tabla de
        personajes del archivo 4 del AFS (ChrTblEntry.aiType, sección charaOffset; BtlMember_Init aplica los objetos
        con m->chara aún a 0, docs/known_bugs.md:12, src/battle/battle_load.c:1356, view_b_b.c ItemSet_GetStats)
  0x008 u32 bytes de los datos de la IA (0x400..)
  0x010 u8[128]  D_002EDA70 del ejecutable: id de condición de una regla -> índice de su función (s32 en el juego,
                 todos < 128)
  0x090 u8[112]  D_002EDC70 (columnas de AiThRates.basic, [14][8], código = id - 35)
  0x100 u8[112]  D_002EDCE0 (tabla de pesos 0, [14][8], código = id - 40)
  0x170 u8[112]  D_002EDD50 (tabla 1, [14][8])
  0x1E0 u8[24]   D_002EDDC0 (AiThRates.act, [24])
  0x1F8 u8[56]   D_002EDDD8 (tabla 2, [14][4])
  0x230 u8[160]  D_002EDE10 (tabla 3, [20][8])
  0x2D0 u8[56]   D_002EDEB0 (tabla 4, [14][4])
  0x308 u8[160]  D_002EDEE8 (tabla 5, [4][8]) y los 128 bytes que la siguen en el ejecutable: plan.sub llega a 19
                 (condición 17) y AiThink_FindWeightColumn lee la fila `sub` de esta tabla sin límite
  0x3A8 (relleno)
  0x400 los datos de la IA tal cual: miembro 4 del archivo común 2 (palabra 4 de su cabecera, la que lee
        AiThink_BindData, src/battle/btl_ai_cond.c:2234): cabecera de 0x148 (41 tamaños + 41 punteros que el juego
        rellena al cargar; el port calcula las secciones con los tamaños), la tabla de acciones, las 8 listas de
        reglas y los 32 perfiles por aiType.
c<chara>_ia.bin: los parámetros de IA propios del personaje (objeto + 0x934, "tpChar->data.pparam_com"): entrada
  0x1B del archivo de modelo 0x590 + chara * 10 = miembro 0x1A (BtlObj_BindTables, src/battle/bobj_a.c:2361,
  mdl->unk91C con el modelo en objeto + 0x18), 0x200 bytes tal cual.
Datos del juego: la salida no se comparte ni se sube (BT3Assets).
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from extract_battle_data import members, slus_reader  # noqa: E402

TABLAS = [(0x2EDA70, 128 * 4), (0x2EDC70, 112), (0x2EDCE0, 112), (0x2EDD50, 112), (0x2EDDC0, 24), (0x2EDDD8, 56),
          (0x2EDE10, 160), (0x2EDEB0, 56), (0x2EDEE8, 160)]
DATOS = 0x400
PARAM_IA = 0x200


def comun(afs, slus):
    c2 = read_id(afs, 2)
    base = (struct.unpack_from("<I", c2, 4 * 4)[0] >> 2) << 2
    tam = struct.unpack_from("<41i", c2, base)
    total = 0x148 + sum(tam)
    datos = c2[base:base + total]
    assert len(datos) == total, "datos de la IA cortados"
    c4 = read_id(afs, 4)
    tipo = struct.unpack_from("<i", c4, struct.unpack_from("<I", c4, 4)[0])[0]
    at = slus_reader(slus)
    cab = bytearray(b"IA01" + struct.pack("<iII", tipo, total, 0))
    mapa = struct.unpack("<128i", at(*TABLAS[0]))
    assert all(0 <= v < 128 for v in mapa)
    cab += bytes(mapa)
    for addr, n in TABLAS[1:]:
        cab += at(addr, n)
    cab = cab.ljust(DATOS, b"\0")
    return bytes(cab) + datos


def personaje(afs, chara):
    m = members(read_id(afs, 0x590 + chara * 10))
    return m[0x1A][:PARAM_IA].ljust(PARAM_IA, b"\0")


def main():
    a = sys.argv[1:]
    if a and a[0] == "--personaje":
        afs, chara, out = a[1], int(a[2], 0), a[3]
        blob = personaje(afs, chara)
    elif len(a) == 3:
        afs, slus, out = a
        blob = comun(afs, slus)
    else:
        print(__doc__)
        sys.exit(2)
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
    open(out, "wb").write(blob)
    print("%s: %d bytes" % (out, len(blob)))


if __name__ == "__main__":
    main()
