#!/usr/bin/env python3
"""Vuelca las tablas de colocación de las secuencias de técnica (solo lectura del AFS).

    python3 ver_lugar.py <PZS3US1.AFS original> <indice> [escenarios...]

BObj_Bind (bobj_a.c:2346): mdl.unk84[i] = BObjFile_GetEntry(archivo de animaciones 2, i + 1), i = 0..4; mdl está en
objeto + 0x18, así que objeto + 0xA4..0xAC (BtlMgrObj.file[0..2], btl_char_mgr.h:83) son las entradas 3, 4 y 5 del
archivo 2 = 0x590 + chara*10 + 9 (técnicas). BtlChar_BindObject (btl_char_mgr.c:259): luchador +0x15E8 place[i] =
FILE_TABLE(entrada i + 3, 3), la tabla cuyo desplazamiento en bytes es la palabra 3 de esa entrada. BtlSuper_GetStagePlacement
(btl_tech_b.c:1462) la lee como place[ranura - 2]: registros {f32 x, y, z, rumbo (grados)} [escenario * 5 + paso],
escenario = Battle_GetStage() (0..35). BObjFile_GetEntry es base 1: entrada k = palabra k de la cabecera.
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402

N_ESC = 36


def tablas(d):
    """[(ranura, desplazamiento de la tabla en el archivo o None, registros)] de un archivo de técnicas."""
    out = []
    n = struct.unpack_from("<I", d, 0)[0]
    for ranura in (2, 3, 4):
        k = ranura + 1
        ent = struct.unpack_from("<I", d, 4 * k)[0] if k <= n else 0
        if ent == 0 or ent + 16 > len(d):
            out.append((ranura, None, []))
            continue
        off = ent + struct.unpack_from("<I", d, ent + 12)[0]
        if off + N_ESC * 5 * 16 > len(d):
            out.append((ranura, None, []))
            continue
        out.append((ranura, off, [struct.unpack_from("<4f", d, off + i * 16) for i in range(N_ESC * 5)]))
    return out


def lugar_escenario(d):
    """Primer StgPlace (StgDataA +0x38 n, +0x3C desplazamiento desde el bloque; el bloque empieza en la palabra 2 del
    archivo del escenario 0x171 + n, como `salidas` de export_psp_colision.py): (pos, target) tal cual del archivo. El
    archivo guarda y, z ya cambiadas de signo respecto al juego (BtlStage_BindData, stg_a_b.c:723), así que el port es
    (x, y, z) del archivo x 0.1. None sin lugares."""
    data = struct.unpack_from("<I", d, 8)[0] // 4 * 4
    n, o = struct.unpack_from("<2I", d, data + 0x38)
    if n == 0:
        return None
    p = data + o
    return struct.unpack_from("<3f", d, p), struct.unpack_from("<3f", d, p + 0x10)


if __name__ == "__main__":
    afs, chara = sys.argv[1], int(sys.argv[2], 0)
    escenarios = [int(x, 0) for x in sys.argv[3:]] or [0, 1, 2]
    fid = 0x590 + chara * 10 + 9
    d = read_id(afs, fid)
    print("archivo %#x (técnicas) %d bytes, cabecera %s" % (
        fid, len(d), " ".join("%#x" % x for x in struct.unpack_from("<8I", d, 0))))
    for ranura, off, recs in tablas(d):
        if off is None:
            print("ranura %d: sin tabla" % ranura)
            continue
        nulos = sum(1 for r in recs if r == (0.0, 0.0, 0.0, 0.0))
        print("ranura %d: tabla en %#x, %d registros, %d a cero" % (ranura, off, len(recs), nulos))
        for e in escenarios:
            for p in range(5):
                x, y, z, rumbo = recs[e * 5 + p]
                print("  esc %2d paso %d: x=%9.2f y=%9.2f z=%9.2f rumbo=%8.2f" % (e, p, x, y, z, rumbo))
    for e in escenarios:
        lu = lugar_escenario(read_id(afs, 0x171 + e))
        print("escenario %d: %s" % (e, "sin lugar" if lu is None else "pos=(%.1f %.1f %.1f) target=(%.1f %.1f %.1f)" % (*lu[0], *lu[1])))
