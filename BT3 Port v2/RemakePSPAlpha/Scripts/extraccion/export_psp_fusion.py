#!/usr/bin/env python3
"""Exporta lo que piden las transformaciones con escena y las fusiones: las animaciones de modelo de los que salen en ellas, sus tres
cámaras y qué escenarios tienen luna. Escrito por Claude para mofazz.

    python3 export_psp_fusion.py <PZS3US1.AFS original> <carpeta assets>

Quién sale (de los c<N>_param.bin ya exportados de la carpeta, BtlParam_* de btl_tech_a.c:1349):
  transformación i: +0x98 destino, +0xA0 secuencia (2: acción 0xEE, 3: 0xEF, 4: 0xF0) y +0xA8 el objeto que trae (0xFF: ninguno)
  fusión i:         +0xB4 resultado, +0xB1 secuencia (1: 0xF1, el baile; 2: 0xF2, los pendientes) y +0xBA los cuatro compañeros
Las animaciones 0x1A2..0x1A4 (BtlAct_Fusion y BtlAct_TransformD, btl_act_h_b.c) son de modelo: BtlAnim_Play con id >= 0x19E lee
mdl->modelAnims[id - 0x19E] (entradas 0x1D..0x24 del archivo), como los objetos de las técnicas (export_psp_partner.py).

Salidas:
  c<id>_n<t>_pmov.bin  las de cada traje (formato «BT3P» de export_psp_partner.py), si no están ya
  c<id>_camtr.bin      las cámaras 0..2 del personaje (miembros 36..38, DemoCam_PlayCharAnim0..2, flags 0xD7..0xD9), con la forma de
                       c<id>_camtec.bin: 5 palabras (4, y los cuatro cortes) y los tres «CMAn»
  comun_luna.bin       la luna que se ve de cerca (EftStage_DrawSprite, eft_c.c:969: entrada 0x14 del paquete del escenario,
                       la misma en los 35), «BT3T»

Además dice qué escenarios tienen luna (StgData +0x74, bit 0x10; BtlStage_HasMoon, stg_b.c:336): el port los lleva en
`CON_LUNA` (Logic/src/main.rs).
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from extract_model import members  # noqa: E402
from export_psp_efectos import entrada  # noqa: E402
from export_psp_interfaz import paquete  # noqa: E402
from export_psp_partner import BTL_FILE_CHARA, bt3p  # noqa: E402

N_ESC = 36


def quienes(carpeta):
    """(los que mueven su modelo, los que usan sus cámaras)."""
    mov, cam = set(), set()
    for c in range(161):
        ruta = os.path.join(carpeta, "c%d_param.bin" % c)
        if not os.path.exists(ruta):
            continue
        p = open(ruta, "rb").read()
        for i in range(4):
            destino, seq, objeto = p[0x98 + i], p[0xA0 + i], p[0xA8 + i]
            if destino != 0xFF and seq in (2, 3):
                cam |= {c, destino}
                if seq == 3 and objeto != 0xFF:
                    mov.add(objeto)
        for i in range(3):
            if p[0xB4 + i] != 0xFF and p[0xB1 + i] in (1, 2):
                otros = {x for x in p[0xBA + 4 * i:0xBE + 4 * i] if x != 0xFF} | ({p[0xB7 + i]} - {0xFF})
                mov |= {c, p[0xB4 + i]} | otros
                cam |= {c, p[0xB4 + i]}
    return mov, cam


def camaras(d):
    m = members(d)
    trozos = [m[i] if i < len(m) and m[i][:4] == b"CMAn" else b"" for i in (36, 37, 38)]
    if not any(trozos):
        return None
    pos, cab, cuerpo = 0x20, [4], b""
    for t in trozos:
        cab.append(pos + len(cuerpo))
        cuerpo += t + b"\0" * (-len(t) % 16)
    cab.append(pos + len(cuerpo))
    return struct.pack("<5I", *cab).ljust(pos, b"\0") + cuerpo


def lunas(afs):
    r = bytearray(N_ESC)
    for e in range(N_ESC):
        d = read_id(afs, 0x171 + e)
        if len(d) < 16:
            continue
        data = struct.unpack_from("<I", d, 8)[0] // 4 * 4
        if data + 0x78 > len(d):
            continue
        n, o = struct.unpack_from("<2I", d, data + 0x70)
        if n and o and data + o + 4 <= len(d):
            r[e] = struct.unpack_from("<I", d, data + o)[0] >> 4 & 1
    return bytes(r)


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        sys.exit(2)
    afs, out = sys.argv[1], sys.argv[2]
    mov, cam = quienes(out)
    for c in sorted(mov):
        n = mayor = 0
        for t in range(8):
            ruta = os.path.join(out, "c%d_n%d_pmov.bin" % (c, t))
            d = read_id(afs, BTL_FILE_CHARA + c * 10 + t)
            p = bt3p(d) if len(d) > 64 else None
            if p is not None:
                open(ruta, "wb").write(p)
                n, mayor = n + 1, max(mayor, len(p))
        print("c%d: %d trajes con animaciones de modelo (la mayor, %d B)" % (c, n, mayor))
    for c in sorted(cam):
        p = camaras(read_id(afs, BTL_FILE_CHARA + c * 10))
        if p is None:
            print("c%d: sin cámaras" % c)
            continue
        open(os.path.join(out, "c%d_camtr.bin" % c), "wb").write(p)
        print("c%d: cámaras, %d B" % (c, len(p)))
    luna = lunas(afs)
    p = paquete(entrada(read_id(afs, 0x171 + 24), 0x14))
    open(os.path.join(out, "comun_luna.bin"), "wb").write(p)
    print("comun_luna.bin: %d B" % len(p))
    print("con luna: %s" % [e for e in range(N_ESC) if luna[e]])


if __name__ == "__main__":
    main()
