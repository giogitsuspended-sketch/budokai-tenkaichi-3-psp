#!/usr/bin/env python3
"""Exporta los modelos y mallas de las técnicas con efecto de clase 5, 6 y 8 para el port de PSP (el objeto de la 0x1F7
de Arale, las bombas y piedras, los discos y los anillos).

    python3 export_psp_clases.py <PZS3US1.AFS original> <carpeta assets>

Origen (Source/repo, src/battle): el archivo de técnicas del personaje (export_psp_efectos.py), paquete de la ranura:
- clase 6 (EftPropShotMgr_Init, eft_j.c): entrada 1 = el modelo del objeto (EftObj_Create: el mismo formato que un
  personaje); en la 0x19A la entrada 1 es un paquete con un modelo por traje (subentrada traje + 1);
- clase 2 con la flag 0x20000 (EftShotTechMgr_Init, eft_k.c; solo la 0x290): entrada 1 = el modelo;
- clase 8 con la flag 0x20000 (EftObjTechMgr_Init, eft_k.c): entrada 1 = el modelo; con la flag 0x40000, un paquete
  con la malla del anillo (1, EftMeshData) y sus texturas (2);
- clase 5 (EftMultiMgr_Init, eft_j.c), técnicas 0x158 y 0x202: entrada 1 = las texturas del disco;
- los discos comunes (EftDiscMgr_Init, eft_o_c.c): entradas 0x238..0x23B del archivo común 3 (texturas A, malla A,
  texturas B, malla B).
Lee las técnicas de los c<N>_param.bin ya exportados de la carpeta (BtlSuperData en +0x600).

Salidas:
  p<pers>_r<n>.bin [+ _sombra.bin]  el modelo (BT3M / BT3S) de la ranura; p<pers>_r<n>t<k>.bin por traje en la 0x19A
  p<pers>_m<n>.bin                  BT3C: entrada 1 = malla (BT3E, abajo; vacía en la clase 5), entrada 2 = texturas
  p<pers>_k2.bin, p<pers>_k3.bin    el modelo que lanzan los ki blasts de tipo 2 (objeto: EftKiObjMgr_Init, r5[3]) y 3 (bomba:
                                    EftKiBombMgr_Init, r5[4]); el tipo, en los 13 registros de 0x34 en +0x100 del parámetro
  p<pers>_k2t.bin                   BT3C: entrada 1 = la textura de los trozos del objeto (r5[3], entrada 2)
  disco_eft.bin                     BT3C: 1 malla A, 2 texturas A, 3 malla B, 4 texturas B
Formato "BT3E" v1 (little endian): 'BT3E', u32 1, u32 lotes, u32 0; lotes de 16 B: s32 textura (< 0 sin), u32 vértices
(triángulos sueltos), u32 desplazamiento, u32 0; vértice de 24 B en el orden del GE: f32 u, v; u32 color RGBA (128 = 1.0,
tal cual en el juego); f32 x, y, z en coordenadas del juego.
"""
import io, os, struct, sys
from contextlib import redirect_stdout

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from export_psp_efectos import bt3c, entrada, ranura, tecnicas, u32  # noqa: E402
from export_psp_interfaz import paquete  # noqa: E402
import export_psp_model, export_psp_sombra  # noqa: E402

EN_MEMORIA = 0xFFFFFF  # id que `modelo` da a los exportadores para que lean el modelo que ya tiene


def malla(d):
    """EftMeshData (eft_ad.h) -> BT3E: un lote por textura, en el orden de los triángulos."""
    grupos, ot, ov = struct.unpack_from("<iii", d, 4)
    lotes = {}
    for g in range(grupos):
        n, _, ini, _ = struct.unpack_from("<4i", d, 0x10 + g * 16)
        for t in range(ini, ini + n):
            *vs, tex = struct.unpack_from("<4i", d, ot + t * 16)
            for v in vs:
                p = struct.unpack_from("<12f", d, ov + v * 48)
                col = [min(255, max(0, int(c))) for c in p[4:8]]
                lotes.setdefault(tex, []).append(struct.pack("<ff4Bfff", p[8], p[9], *col, *p[0:3]))
    tabla, datos = b"", b""
    base = 16 + 16 * len(lotes)
    for tex, vs in lotes.items():
        tabla += struct.pack("<iIII", tex, len(vs), base + len(datos), 0)
        datos += b"".join(vs)
        datos += b"\0" * (-len(datos) % 16)
    return struct.pack("<4sIII", b"BT3E", 1, len(lotes), 0) + tabla + datos


def modelo(afs, d, base):
    """El modelo `d` (en memoria) con los exportadores de los personajes, y su sombra."""
    for mod, suf in ((export_psp_model, ".bin"), (export_psp_sombra, "_sombra.bin")):
        mod.read_id = lambda a, i: d if i == EN_MEMORIA else read_id(a, i)
        viejo, sys.argv = sys.argv, [mod.__name__, afs, "0", base + suf, "--archivo", str(EN_MEMORIA)]
        try:
            with redirect_stdout(io.StringIO()):
                mod.main()
        except SystemExit as e:
            if e.code not in (None, 0):
                print("%s%s: %s" % (os.path.basename(base), suf, e.code))
                if suf == ".bin":
                    return
        finally:
            sys.argv = viejo
    print("%s: %s bytes" % (os.path.basename(base), [os.path.getsize(base + s) for s in (".bin", "_sombra.bin")
                                                      if os.path.exists(base + s)]))


def escribir(ruta, b):
    with open(ruta, "wb") as f:
        f.write(b)
    print("%s: %d bytes" % (os.path.basename(ruta), len(b)))


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        sys.exit(2)
    afs, out = sys.argv[1], sys.argv[2]
    c3 = read_id(afs, 3)
    escribir(os.path.join(out, "disco_eft.bin"), bt3c([(b"", 0)] + [x for k in (0x238, 0x23A) for x in (
        (malla(entrada(c3, k + 1)), 0), (paquete(entrada(c3, k)), 1))]))
    for c in range(400):
        ruta = os.path.join(out, "c%d_param.bin" % c)
        if not os.path.exists(ruta):
            continue
        with open(ruta, "rb") as f:
            s = f.read()
        tipos = {s[0x100 + k * 0x34 + 2] for k in range(13)}
        s = s[0x600:]
        for t in sorted(tipos & {2, 3}):
            p = entrada(tecnicas(afs, c)[5], t + 1)
            modelo(afs, entrada(p, 1), os.path.join(out, "p%d_k%d" % (c, t)))
            if t == 2:
                escribir(os.path.join(out, "p%d_k2t.bin" % c), bt3c([(b"", 0), (paquete(entrada(p, 2)), 1)]))
        for i in range(3):
            clase, id_ = struct.unpack_from("<b", s, 0x138 + i)[0], struct.unpack_from("<h", s, 0x18 + i * 2)[0]
            flags, r = u32(s, i * 4), i + 2
            if not (clase == 6 or clase == 8 and flags & 0x60000 or clase == 2 and flags & 0x20000 or clase == 5 and id_ in (0x158, 0x202)):
                continue
            e1 = entrada(ranura(afs, c, r), 1)
            base = os.path.join(out, "p%d_r%d" % (c, r))
            if clase == 5:
                escribir(os.path.join(out, "p%d_m%d.bin" % (c, r)), bt3c([(b"", 0), (b"", 0), (paquete(e1), 1)]))
            elif clase == 8 and flags & 0x40000:
                escribir(os.path.join(out, "p%d_m%d.bin" % (c, r)),
                         bt3c([(b"", 0), (malla(entrada(e1, 1)), 0), (paquete(entrada(e1, 2)), 1)]))
            elif id_ == 0x19A:
                for t in range(u32(e1, 0)):
                    modelo(afs, entrada(e1, t + 1), base + "t%d" % t)
            else:
                modelo(afs, e1, base)


if __name__ == "__main__":
    main()
