#!/usr/bin/env python3
"""Exporta los paquetes de efectos de las habilidades para el programa de PSP (Docs/habilidades/EFECTOS_DISENO.md).

    python3 export_psp_efectos.py <PZS3US1.AFS original> <indice> <carpeta assets>
    python3 export_psp_efectos.py --comun <PZS3US1.AFS original> <carpeta assets>
    python3 export_psp_efectos.py --transformacion <PZS3US1.AFS original> <carpeta assets>

Origen: el archivo de técnicas del personaje (id 0x599 + pers * 10, el +9; usar el AFS original) es un paquete de
6 miembros: r0 / r1 skills, r2 / r3 técnicas, r4 Ultimate (fighter obj +0x9C[ranura], EftShot_GetCharPack) y r5 el
paquete común del personaje (obj +0x58, BtlScene_GetCharPackEntry). En un paquete de técnica la entrada 4 (base 1) es
la cabecera del conjunto de emisores (EftEmit_LoadSet(src, set, 0, pack, 0, 4), eft_j.c / eft_k.c); los ki blasts
usan r5[3] (clase 1) y r5[4] (las demás) con la cabecera en la entrada 1 (EftKiBlastMgr_Init, eft_r.c); los impactos,
14 conjuntos del archivo común 3 (EftImpactMgr_Init, eft_v_b.c).

Salidas (formato "BT3C" v1 de export_psp_carga.py: entradas con la numeración del paquete del juego, tipo 0 bytes tal
cual, 1 paquete de texturas convertido a "BT3T", 2 un BT3C anidado):
  c<pers>_r<n>.bin  n = 0..4, el paquete de la ranura; no se escribe si su cabecera no tiene grupos;
  c<pers>_kb.bin    2 entradas BT3C anidadas: 1 = r5[3], 2 = r5[4];
  c<pers>_abs.bin   r5[11], el brillo de absorber (EftAbsorbMgr_Init, eft_l_c.c); solo lo tienen seis;
  c<pers>_jet.bin   r5[9], la llama del cohete de Mr. Satan (EftCharaFxMgr_Init, eft_q.c): solo 55, 152 y 153;
  comun_eft.bin     el archivo común 3 con solo los 14 conjuntos de impacto y sus recursos y definiciones (las
                    demás entradas, vacías).
  tr_eft.bin        el archivo común 3 con solo los 8 conjuntos de la transformación (EftTransformMgr_Init,
                    battle/eft_ab_b.c) y sus recursos; las demás entradas, vacías.
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from extract_model import members  # noqa: E402
from export_psp_interfaz import paquete  # noqa: E402

u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]

# EftImpactMgr_Init (eft_v_b.c): 6 conjuntos de golpe y 8 de explosión del archivo común 3
CONJUNTOS_IMPACTO = [0xC, 0x20, 0x25, 0x4C, 0x66, 0x73, 0x88, 0x91, 0xA4, 0xB9, 0xF2, 0x11A, 0x137, 0x158]
# EftTransformMgr_Init (battle/eft_ab_b.c): los 8 conjuntos de la transformación del archivo común 3 (tipos de
# efecto 0, 1..4, 5, 6, 7, 8, 9, 10)
CONJUNTOS_TRANSFORMACION = [0x192, 0x1AA, 0x1C0, 0x1C1, 0x1CB, 0x1E6, 0x1FC, 0x217]


def entrada(b, i):
    """Entrada i de un paquete del juego (BtlScene_GetPackEntry: palabra i redondeada a 4, hasta la palabra i + 1)."""
    return b[u32(b, 4 * i) >> 2 << 2:u32(b, 4 * (i + 1)) >> 2 << 2]


def recorrer(paq, cab):
    """El recorrido de EftEmit_LoadSet (eft_h.c) con la cabecera en la entrada `cab`: (grupos [(tipo, emisores,
    recursos)], índices de las entradas que son recursos (paquetes de texturas), última entrada recorrida)."""
    h = entrada(paq, cab)
    grupos, res, nxt = [], set(), cab + 1
    for g in range(h[4]):
        kind, nparts, nres = h[0x40 + g * 0x20], h[0x41 + g * 0x20], h[0x42 + g * 0x20]
        grupos.append((kind, nparts, nres))
        if kind == 0:
            continue
        res.update(range(nxt, nxt + nres))
        # tipos 2 y 14: una sola definición por emisor (EftEmit_LoadSet: two = 0)
        nxt += nres + nparts * (1 if kind in (2, 14) else 2)
    return grupos, res, nxt - 1


def bt3c(entradas):
    """BT3C v1 de una lista de (bytes, tipo) indexada desde 0 (la 0 va vacía)."""
    n = len(entradas)
    tabla, datos = [], bytearray()
    base = 16 + n * 16
    for i, (b, tipo) in enumerate(entradas):
        if i == 0:
            tabla.append((0, 0, 0))
            continue
        if not b:  # entrada vacía: tamaño 0 en la posición actual
            tabla.append((base + len(datos), 0, tipo))
            continue
        tabla.append((base + len(datos), len(b), tipo))
        datos += b + b"\0" * (-len(b) % 16)
    return (b"BT3C" + struct.pack("<III", 1, n, 0) + b"".join(struct.pack("<IIII", o, l, t, 0) for o, l, t in tabla)
            + bytes(datos))


def convertir(paq, res, usar=None):
    """Entradas del paquete con los recursos convertidos a BT3T; con `usar`, solo esas (las demás vacías)."""
    out = []
    for i in range(u32(paq, 0) + 1):  # entradas 1..count (la palabra count + 1 es el final del paquete)
        if i == 0 or (usar is not None and i not in usar):
            out.append((b"", 0))
        elif i in res:
            out.append((paquete(entrada(paq, i)), 1))
        else:
            out.append((entrada(paq, i), 0))
    return out


def tecnicas(afs, chara):
    return members(read_id(afs, 0x599 + chara * 10))


def ranura(afs, chara, n):
    """El paquete de efectos de la ranura n (0..4) del personaje."""
    return tecnicas(afs, chara)[n]


def exportar_ranura(afs, chara, n):
    paq = ranura(afs, chara, n)
    if u32(paq, 0) < 5 or entrada(paq, 4)[4] == 0:
        return None
    _, res, _ = recorrer(paq, 4)
    return bt3c(convertir(paq, res))


def exportar_kb(afs, chara):
    r5 = tecnicas(afs, chara)[5]
    subs = [(b"", 0)]
    for k in (3, 4):
        sub = entrada(r5, k)
        _, res, _ = recorrer(sub, 1)
        subs.append((bt3c(convertir(sub, res)), 2))
    return bt3c(subs)


def exportar_absorber(afs, chara):
    return exportar_suelto(afs, chara, 11)


def exportar_suelto(afs, chara, n):
    """La entrada `n` del paquete común del personaje, un conjunto con su cabecera en la 1; None si va vacía."""
    r5 = tecnicas(afs, chara)[5]
    sub = entrada(r5, n) if u32(r5, 0) >= n else b""
    if len(sub) < 8:
        return None
    _, res, _ = recorrer(sub, 1)
    return bt3c(convertir(sub, res))


def exportar_comun(afs):
    c3 = read_id(afs, 3)
    res, usar = set(), set()
    for k in CONJUNTOS_IMPACTO:
        _, r, ultima = recorrer(c3, k)
        res |= r
        usar.update(range(k, ultima + 1))
    return bt3c(convertir(c3, res, usar))


def exportar_transformacion(afs):
    c3 = read_id(afs, 3)
    res, usar = set(), set()
    for k in CONJUNTOS_TRANSFORMACION:
        _, r, ultima = recorrer(c3, k)
        res |= r
        usar.update(range(k, ultima + 1))
    return bt3c(convertir(c3, res, usar))


def escribir(ruta, b):
    with open(ruta, "wb") as f:
        f.write(b)
    print("%s: %d bytes" % (ruta, len(b)))


def main():
    if sys.argv[1] == "--comun":
        afs, out = sys.argv[2], sys.argv[3]
        os.makedirs(out, exist_ok=True)
        escribir(os.path.join(out, "comun_eft.bin"), exportar_comun(afs))
        return
    if sys.argv[1] == "--transformacion":
        afs, out = sys.argv[2], sys.argv[3]
        os.makedirs(out, exist_ok=True)
        escribir(os.path.join(out, "tr_eft.bin"), exportar_transformacion(afs))
        return
    afs, chara, out = sys.argv[1], int(sys.argv[2], 0), sys.argv[3]
    os.makedirs(out, exist_ok=True)
    for n in range(5):
        b = exportar_ranura(afs, chara, n)
        ruta = os.path.join(out, "c%d_r%d.bin" % (chara, n))
        if b is None:
            if os.path.exists(ruta):
                os.remove(ruta)
            continue
        escribir(ruta, b)
    escribir(os.path.join(out, "c%d_kb.bin" % chara), exportar_kb(afs, chara))
    b = exportar_absorber(afs, chara)
    if b is not None:
        escribir(os.path.join(out, "c%d_abs.bin" % chara), b)
    b = exportar_suelto(afs, chara, 9)
    if b is not None:
        escribir(os.path.join(out, "c%d_jet.bin" % chara), b)


if __name__ == "__main__":
    main()
