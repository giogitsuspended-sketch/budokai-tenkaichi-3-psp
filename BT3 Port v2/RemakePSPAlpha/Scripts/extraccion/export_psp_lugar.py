#!/usr/bin/env python3
"""Exporta la colocación de las secuencias de técnica (rush) para el programa de PSP.

    python3 export_psp_lugar.py <PZS3US1.AFS original> <indice> <salida c<indice>_lugar.bin>
    python3 export_psp_lugar.py --escenarios <PZS3US1.AFS original> <salida escenarios_lugar.bin>

Fuentes y hallazgos: Docs/port/SECUENCIA_RUSH_DISENO.md §11; volcado legible con ver_lugar.py.

c<indice>_lugar.bin "LUGR" v1 (little endian): 'LUGR', u32 version=1, u32 ranuras=3, u32 escenarios=36,
  u32 mascara (bit r-2 = la ranura r tiene tabla); después 3 x 36 x 5 x {f32 x, y, z, rumbo_grados} tal cual del
  juego (place[ranura-2]->rec[escenario*5 + paso], BtlSuper_GetStagePlacement, btl_tech_b.c:1462): coordenadas del
  juego, port = (x, -y, -z) x 0.1. Ranura sin tabla = ceros. Origen: archivo 0x590 + indice*10 + 9 (técnicas),
  entrada ranura + 1, tabla en la palabra 3 de la entrada (BtlChar_BindObject, btl_char_mgr.c:259).

escenarios_lugar.bin "ESLG" v1: 'ESLG', u32 version=1, u32 n=36, u32 mascara_baja, u32 mascara_alta (bit e = el
  escenario e tiene lugar); después n x {f32 pos[3], f32 target[3]} del primer StgPlace (StgDataA +0x38/+0x3C del
  archivo 0x171 + e, BtlStage_GetPlace, stg_a_b.c:849) tal cual del archivo: port = (x, y, z) x 0.1 (el archivo ya
  trae y, z cambiadas de signo respecto al juego). Escenario sin lugar = ceros.
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402

N_ESC = 36
REG = 16                      # {x, y, z, rumbo}
TABLA = N_ESC * 5 * REG       # bytes por ranura
LUGAR = 24                    # {pos[3], target[3]}


def u32(d, o):
    return struct.unpack_from("<I", d, o)[0]


def lugar_personaje(d):
    """Bytes de c<pers>_lugar.bin a partir del archivo de técnicas `d`."""
    mascara, cuerpo = 0, b""
    n = u32(d, 0)
    for ranura in (2, 3, 4):
        k = ranura + 1
        ent = u32(d, 4 * k) if k <= n else 0
        off = ent + u32(d, ent + 12) if ent and ent + 16 <= len(d) else 0
        if ent and off + TABLA <= len(d):
            mascara |= 1 << (ranura - 2)
            cuerpo += d[off:off + TABLA]
        else:
            cuerpo += b"\0" * TABLA
    return b"LUGR" + struct.pack("<4I", 1, 3, N_ESC, mascara) + cuerpo


def lugar_escenario(d):
    """24 bytes del primer StgPlace del archivo de escenario `d`, o None sin lugar."""
    data = u32(d, 8) // 4 * 4
    if data + 0x40 > len(d):
        return None
    n, o = u32(d, data + 0x38), u32(d, data + 0x3C)
    p = data + o
    if n == 0 or p + 0x20 > len(d):
        return None
    return d[p:p + 12] + d[p + 0x10:p + 0x1C]


def lugares_escenarios(afs):
    mascara, cuerpo = 0, b""
    for e in range(N_ESC):
        b = lugar_escenario(read_id(afs, 0x171 + e))
        if b is None:
            cuerpo += b"\0" * LUGAR
        else:
            mascara |= 1 << e
            cuerpo += b
    return b"ESLG" + struct.pack("<4I", 1, N_ESC, mascara & 0xFFFFFFFF, mascara >> 32) + cuerpo


def main():
    if sys.argv[1] == "--escenarios":
        afs, out = sys.argv[2], sys.argv[3]
        blob = lugares_escenarios(afs)
    else:
        afs, chara, out = sys.argv[1], int(sys.argv[2], 0), sys.argv[3]
        blob = lugar_personaje(read_id(afs, 0x590 + chara * 10 + 9))
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
    open(out, "wb").write(blob)
    print("%s: %d bytes" % (out, len(blob)))


if __name__ == "__main__":
    main()
