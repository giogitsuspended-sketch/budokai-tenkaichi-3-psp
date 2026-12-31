#!/usr/bin/env python3
"""Exporta la pasada de sombra (cel shading) de un modelo de personaje: archivo "BT3S" que acompaña al BT3M.

    python3 export_psp_sombra.py <PZS3US1.AFS original> <indice> <salida c<N>_n<T>_sombra.bin> [--traje 0..7] [--sin-nodos 111]

El BT3M (export_psp_model.py) no cambia: este archivo es nuevo y opcional (sin él, el port dibuja sin sombra).

Técnica del original (Docs/port/CELSHADING_DISENO.md):
  - Segunda pasada de cada parte con la textura de la rampa: TEX0 "shade" de cada lote (tex0b del pmdl;
    ObjSeam_Draw de sys/gfxm_d_c.c para la seam): T8 256x256 en el bloque 0x3D40 + tbp, CLUT en cbp + clutTbp.
  - La rampa: textura 0 del archivo de luz (archivo común 2, palabra 1 de su cabecera; BtlObjLight_Init /
    BtlObjLight_FindRes0 de battle/btl_obj.c): CT32 128x2 subido en 0x3D40 y leído como T8 (tbw del tex0b). Solo
    importa la fila 0 (v = 0): índice 255 - x.
  - Las paletas: entradas clutFirst .. clutFirst + clutCount (pmdl +0x50 / +0x51) del archivo de texturas del modelo,
    subidas como píxeles CT32 16x16 en clutTbp + tbpOfs (ObjDraw_UploadTextures -> TexFile_UploadRange con cbp -1,
    sys/gfxm_d_c.c / sys/gfxm_b_b.c). La del lote es la entrada cuyo tbpOfs = cbp del tex0b. Orden CSM1 (bt3tex).
  - u = 0.5 + 0.5 * N.(-L) (Mtx_MakeNormalLight niega la luz, sys/vu0_a_c_c.c; ObjSeam_TransformVtx), v = 0;
    mezcla GS ALPHA 0x8000000062 = Cd - Cs (ObjDraw_SetLight).

Formato "BT3S" version 1 (little endian, alineado a 16):
  0x00 'BT3S', u32 version=1, u32 nlotes, u32 npaletas, u32 nseam_v, u32 paleta_seam, u16 rampa_ancho,
       u16 rampa_alto, u32 rampa_psm (1 = T8), u32 offset_rampa, u32 offset_paletas, u32 flags del modelo (pmdl
       +0x0C, ObjDrawModel.flags: 0x1000000 = en batalla la luz es la de la cámara, ObjDraw_SetLight; 0 en archivos
       anteriores)   (48 B)
  nlotes x { u32 paleta, u32 nvert, u32 offset }  (mismo orden y nvert que los lotes del BT3M)
  vértices de cada lote: f32 {peso nodo, peso padre, nx, ny, nz, x, y, z} (32 B) en coordenadas del JUEGO
  normales seam: nseam_v x f32 {nx, ny, nz} (orden de los vértices seam del BT3M v3)
  paletas: npaletas x 256 x ABGR8888 (alfa 0..0x80 -> 0..0xFF); rampa: ancho x alto índices T8 lineales.
"""
import argparse, os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
import bt3tex  # noqa: E402
from bt3tex import kBlock32, kCol32, kCol8First, u32, u64  # noqa: E402
from extract_model import members, parse_pmdl, find_texfile, tex0_info  # noqa: E402
from export_psp_model import AUREOLA, leer_seam  # noqa: E402

A16 = lambda x: (x + 15) & ~15


def rampa(afs, tbw):
    """Fila 0 de la rampa: textura 0 del archivo de luz (común 2) leída como T8 con el tbw del tex0b."""
    c2 = read_id(afs, 2)
    lr = c2[u32(c2, 4):]
    en = bt3tex.entry(lr, 0)
    pixels = en["pix"] * 4 + 96
    reg = u64(lr, pixels - 48)
    uw, uh, dbw = reg & 4095, (reg >> 32) & 4095, en["blt"] & 63
    gs = {}
    for y in range(uh):
        for x in range(uw):
            a = ((((y & ~31) * dbw + ((x >> 1) & ~31) + kBlock32[(y >> 3) & 3][(x >> 3) & 7]) << 6) + kCol32[y & 7][x & 7])
            for k in range(4):
                gs[a * 4 + k] = (y * uw + x) * 4 + k
    fila = bytearray(256)
    y = 0
    col = (y & 15) >> 2
    for x in range(256):
        sx = x ^ (4 if (col & 1) else 0)
        a = (((((y >> 1) & ~31) * (tbw >> 1) + ((x >> 2) & ~31) + kBlock32[(y >> 4) & 3][(x >> 4) & 7]) << 8)
             + kCol8First[y & 3][sx & 15] + col * 64)
        if a not in gs:
            raise SystemExit("la rampa no cubre el texel %d" % x)
        fila[x] = lr[pixels + gs[a]]
    return bytes(fila)


def paletas(tf, pm):
    """{tbpOfs: paleta ABGR8888 de 256 colores} de las entradas clutFirst .. clutFirst + clutCount."""
    first, count = pm[0x50], pm[0x51]
    out = {}
    for i in range(first, first + count):
        e = bt3tex.entry(tf, i)
        tbp_ofs = struct.unpack_from("<i", e["raw"], 0x20)[0]
        p = e["pix"] * 4 + 96
        cols = []
        for k in range(256):
            j = (k & 0xE7) | ((k & 8) << 1) | ((k & 16) >> 1)
            r, g, b, a = tf[p + j * 4:p + j * 4 + 4]
            cols.append(struct.pack("<4B", r, g, b, min(255, a * 2)))
        out[tbp_ofs] = b"".join(cols)
    return out


def exportar(afs, chara, traje=0, sin_nodos=(111,), archivo=None):
    d = read_id(afs, archivo if archivo is not None else 0x590 + chara * 10 + traje)
    if len(d) <= 64:
        raise SystemExit("el traje %d del personaje %d no existe" % (traje, chara))
    mems = members(d)
    pm = mems[2]
    hdr, recs = parse_pmdl(pm)
    # El archivo de texturas y el índice de textura de cada lote, igual que export_psp_model.py.
    tex0s = [b["tex0a"] for r in recs for b in r.get("batches", [])]
    seam = leer_seam(pm)
    if seam:
        tex0s.append(seam["tex0"])
    minc = min(tex0_info(t)["cbp"] for t in tex0s)
    sizes = {}
    for t in tex0s:
        ti = tex0_info(t)
        sizes[ti["cbp"] - minc] = (ti["w"], ti["h"])
    _tmi, tf = find_texfile(mems, sizes)
    if tf is None:
        raise SystemExit("no se encontro el archivo de texturas")
    remap = {k: i for i, k in enumerate(sorted(sizes))}
    pals = paletas(tf, pm)
    claves = sorted(pals)
    idx_pal = {k: i for i, k in enumerate(claves)}
    # Lotes por (textura, registro), mismo recorrido y mismos triángulos que export_psp_model.py.
    lotes, pal_lote = {}, {}
    tbw = None
    for k, r in enumerate(recs):
        if r["node"] in sin_nodos:
            continue
        for b in r.get("batches", []):
            vs = b["verts"]
            t = remap[tex0_info(b["tex0a"])["cbp"] - minc]
            sh = tex0_info(b["tex0b"])
            tbw = sh["tbw"] if tbw is None else tbw
            if sh["cbp"] not in idx_pal:
                raise SystemExit("paleta de sombra %d sin entrada" % sh["cbp"])
            p = pal_lote.setdefault((t, k), idx_pal[sh["cbp"]])
            if p != idx_pal[sh["cbp"]]:
                raise SystemExit("lote con dos paletas de sombra")
            lst = lotes.setdefault((t, k), [])
            for i in range(len(vs) - 2):
                tri = [vs[i], vs[i + 1], vs[i + 2]]
                if tri[0]["p"][:3] == tri[1]["p"][:3] or tri[1]["p"][:3] == tri[2]["p"][:3] or tri[0]["p"][:3] == tri[2]["p"][:3]:
                    continue
                if i % 2:
                    tri[0], tri[1] = tri[1], tri[0]
                for v in tri:
                    x, y, z, w = v["p"]
                    nx, ny, nz = v["n"][:3]
                    lst.append(struct.pack("<8f", w, 1.0 - w, nx, ny, nz, x, y, z))
    lotes = [(pal_lote[c], vv) for c, vv in sorted(lotes.items(), key=lambda x: (recs[x[0][1]]["node"] == AUREOLA, x[0])) if vv]
    nseam, pseam, seam_n = 0, 0, b""
    if seam:
        so = struct.unpack_from("<I", pm, 0x70)[0]
        nv, _nt, vo, to = struct.unpack_from("<4i", pm, so)
        cb = tex0_info(struct.unpack_from("<Q", pm, to + 0x18)[0])["cbp"]
        if cb not in idx_pal:
            raise SystemExit("paleta de sombra de la seam sin entrada")
        nseam, pseam = nv, idx_pal[cb]
        seam_n = b"".join(struct.pack("<3f", *struct.unpack_from("<3f", pm, vo + i * 0x70 + 0x10)) for i in range(nv))
        if tbw is None:
            tbw = tex0_info(struct.unpack_from("<Q", pm, to + 0x18)[0])["tbw"]
    ramp = rampa(afs, tbw if tbw else 4)
    off = A16(48 + len(lotes) * 12)
    tab, data = [], bytearray()
    for p, vv in lotes:
        tab.append(struct.pack("<III", p, len(vv), off + len(data)))
        data += b"".join(vv)
    data += seam_n
    data += b"\0" * (A16(off + len(data)) - (off + len(data)))
    opal = off + len(data)
    for k in claves:
        data += pals[k]
    orampa = off + len(data)
    data += ramp
    data += b"\0" * (A16(off + len(data)) - (off + len(data)))
    blob = struct.pack("<4sIIIIIHHIIII4x", b"BT3S", 1, len(lotes), len(claves), nseam, pseam, 256, 1, 1, orampa, opal,
                       struct.unpack_from("<I", pm, 0x0C)[0])
    blob += b"".join(tab)
    blob += b"\0" * (off - len(blob)) + data
    return bytes(blob)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("afs"); ap.add_argument("chara", type=lambda s: int(s, 0)); ap.add_argument("out")
    ap.add_argument("--traje", type=int, default=0)
    ap.add_argument("--sin-nodos", default="111")
    ap.add_argument("--archivo", type=lambda s: int(s, 0), default=None,
                    help="id del archivo del juego (partners de las técnicas, export_psp_partner.py)")
    ap.add_argument("--aureola", action="store_true", help="la misma que en export_psp_model.py")
    a = ap.parse_args()
    skip = tuple(int(x, 0) for x in a.sin_nodos.split(",") if x and not (a.aureola and int(x, 0) == AUREOLA))
    blob = exportar(a.afs, a.chara, a.traje, skip, a.archivo)
    os.makedirs(os.path.dirname(os.path.abspath(a.out)), exist_ok=True)
    open(a.out, "wb").write(blob)
    print("%s: %d bytes" % (a.out, len(blob)))


if __name__ == "__main__":
    main()
