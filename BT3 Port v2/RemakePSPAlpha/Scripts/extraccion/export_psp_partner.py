#!/usr/bin/env python3
"""Exporta los "partners" de las técnicas para el port de PSP: el modelo que una técnica de rush trae a la secuencia
(el dragón de la Ultimate 0x2BC de Goku SSJ3, los personajes que entran en el ataque...).

    python3 export_psp_partner.py <PZS3US1.AFS original> <carpeta assets>

Origen (Source/repo): BtlSuperData +0x208 throwChara[3] / +0x20E throwCharaAlt[3] (BtlSuper_GetThrowChara,
btl_tech_b.c:1282) de cada ranura; en la secuencia (BtlAct_SuperRushSequenceHandler, btl_act_f.c:2173)
BtlChange_RequestObject carga el archivo (BtlLoad_StepObject, battle_load.c:360): id >= 0x100 -> 0xC1C + id
(BTL_FILE_OBJECT); si no, el personaje 0x590 + id * 10 + traje (+4 la variante dañada). El objeto anima con las
"animaciones del modelo" (BtlObjAnim_PlayModel, bobj_a.c:824): mdl->modelAnims[0..7] = entradas 0x1D..0x24 del
archivo (BtlObj_BindTables, bobj_a.c:2313), movimientos SIN comprimir (el formato de anim.rs tras el BPE).

Lee las técnicas de los c<N>_param.bin ya exportados de la carpeta (export_psp_params.py: BtlSuperData en +0x600).

Salidas:
  o<id>.bin            id >= 0x100: el modelo (export_psp_model.py --archivo 0xC1C + id) y su sombra
  o<id>_sombra.bin     (export_psp_sombra.py --archivo); un modelo que no quepa en ARENA_PARTNER no se escribe, una
                       sombra que no quepa con él tampoco
  o<id>_anim.bin       sus animaciones de modelo (formato "BT3P", abajo)
  c<id>_n<t>_pmov.bin  id < 0x100: las animaciones de modelo de cada traje t (0..7) que existe en el disco (el modelo
                       es el c<id>_n<t>.bin del plantel)
Formato "BT3P" v1: 'BT3P', u32 1, u32 8, u32 0; 8 x {u32 desplazamiento, u32 tamaño} (0, 0 = no hay); datos alineados
a 16. Cada movimiento cabe en el búfer de reproducción (0xC000, como el juego).
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from extract_model import members  # noqa: E402
import limites_psp as L  # noqa: E402
import tareas  # noqa: E402

BTL_FILE_OBJECT = 0xC1C
BTL_FILE_CHARA = 0x590
MOV_MAX = 0xC000


def entrada(d, n):
    """BObjFile_GetEntry (bobj_a.c:2271): entrada n de la tabla del archivo (base 1), b"" si está vacía."""
    cnt = struct.unpack_from("<I", d, 0)[0]
    if n < 1 or n + 1 > cnt + 1 or 4 * (n + 1) + 4 > len(d):
        return b""
    a, b = struct.unpack_from("<II", d, 4 * n)
    if a == b:
        return b""
    a = a >> 2 << 2
    # el final es la siguiente entrada no vacía distinta (members de extract_model)
    offs = sorted({o for o in struct.unpack_from("<%dI" % cnt, d, 4) if o} | {len(d)})
    fin = next(o for o in offs if o > a)
    return d[a:fin]


def bt3p(d):
    """Las 8 animaciones de modelo del archivo `d` en un BT3P; None si no tiene ninguna."""
    movs = []
    for i in range(8):
        m = entrada(d, 0x1D + i)
        if len(m) < 6:
            movs.append(b"")
            continue
        if len(m) > MOV_MAX:
            raise SystemExit("animación de modelo %d mayor que el búfer del juego (%d)" % (i, len(m)))
        movs.append(m)
    if not any(movs):
        return None
    tabla, datos = [], bytearray()
    base = 16 + 8 * 8
    for m in movs:
        if not m:
            tabla.append((0, 0))
            continue
        tabla.append((base + len(datos), len(m)))
        datos += m + b"\0" * (-len(m) % 16)
    return b"BT3P" + struct.pack("<III", 1, 8, 0) + b"".join(struct.pack("<II", *t) for t in tabla) + bytes(datos)


def referencias(carpeta):
    """{id del partner} de todas las técnicas (ranuras 2..4) de los c<N>_param.bin de la carpeta."""
    ids = set()
    for nombre in sorted(os.listdir(carpeta)):
        if not (nombre.startswith("c") and nombre.endswith("_param.bin")):
            continue
        b = open(os.path.join(carpeta, nombre), "rb").read()
        if len(b) < 0x600 + 0x214:
            continue
        for i in range(3):
            for o in (0x208, 0x20E):
                v = struct.unpack_from("<h", b, 0x600 + o + i * 2)[0]
                if v >= 0:
                    ids.add(v)
    return ids


def py(*args):
    ok, msg = tareas.py(*args)
    return ok, [msg]


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        sys.exit(2)
    afs, out = sys.argv[1], sys.argv[2]
    for v in sorted(referencias(out)):
        if v >= 0x100:
            fid = BTL_FILE_OBJECT + v
            d = read_id(afs, fid)
            if len(d) <= 64:
                print("o%d: archivo 0x%X vacío" % (v, fid))
                continue
            mod = os.path.join(out, "o%d.bin" % v)
            ok, msg = py(os.path.join(HERE, "export_psp_model.py"), afs, 0, mod, "--archivo", fid)
            if not ok:
                print("o%d: modelo: %s" % (v, msg[0]))
                continue
            if os.path.getsize(mod) > L.ARENA_PARTNER:
                print("o%d: no cabe (%d > ARENA_PARTNER %d)" % (v, os.path.getsize(mod), L.ARENA_PARTNER))
                os.remove(mod)
                continue
            som = os.path.join(out, "o%d_sombra.bin" % v)
            ok, msg = py(os.path.join(HERE, "export_psp_sombra.py"), afs, 0, som, "--archivo", fid)
            if not ok:
                print("o%d: sombra: %s" % (v, msg[0]))
            elif os.path.getsize(mod) + os.path.getsize(som) > L.ARENA_PARTNER:
                # la sombra va en la arena tras el modelo (modelo.rs cargar_sombra): sin sitio, sin sombra
                print("o%d: sombra no cabe con el modelo en ARENA_PARTNER" % v)
                os.remove(som)
            p = bt3p(d)
            if p is not None:
                open(os.path.join(out, "o%d_anim.bin" % v), "wb").write(p)
            print("o%d: ok (modelo %d B, animaciones %s)" % (v, os.path.getsize(mod), len(p) if p else "no"))
        else:
            n = 0
            for t in range(8):
                d = read_id(afs, BTL_FILE_CHARA + v * 10 + t)
                if len(d) <= 64:
                    continue
                p = bt3p(d)
                if p is not None:
                    open(os.path.join(out, "c%d_n%d_pmov.bin" % (v, t)), "wb").write(p)
                    n += 1
            print("c%d: %d trajes con animaciones de modelo" % (v, n))


if __name__ == "__main__":
    main()
