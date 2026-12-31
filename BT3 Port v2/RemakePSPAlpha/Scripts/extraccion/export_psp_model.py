#!/usr/bin/env python3
"""Convierte un modelo de personaje de SLUS-21678 al formato binario que carga test_1 (PSP, rust-psp).

    python3 export_psp_model.py <PZS3US1.AFS original> <indice> <salida.bin> [--traje 0..7] [--escala 0.1] [--sin-nodos 111]
                                [--archivo <id del juego>] [--aureola]

Formato "BT3M" version 2 (little endian, todo alineado a 16 bytes):
  0x00 'BT3M', u32 version=2, u32 ntex, u32 nlotes, f32 altura (escalada), u32 nnodos, u32 offset nodos, f32 escala,
       f32 cabecera +0x24 del pmdl tal cual (obj + 0x1000: ChrCam_GetSideLimit = max(pi/4, atan(v))), 12 bytes de relleno
  ntex x { u16 ancho, u16 alto, u32 offset paleta, u32 offset pixeles, u32 relleno }
  nlotes x { u32 textura, u32 nvert, u32 offset vertices, i16 nodo (indice en la tabla), i16 padre (indice) }
  nnodos x { u32 id de nodo, i32 indice del padre (-1 raiz), f32 reposo xyz, f32 origen xyz }  (orden padre primero)
  datos: paleta 16 x ABGR8888 (alfa del juego 0..0x80 llevado a 0..0xFF); pixeles T4 lineales (pixel par en el
  nibble bajo); vertices f32 {peso nodo, peso padre, u, v, x, y, z} en coordenadas del JUEGO (lista de triangulos).
Piel: vertice = peso_nodo * ((p - origen_nodo) * Mundo_nodo) + peso_padre * ((p - origen_padre) * Mundo_padre)
(VU1 programa 0), luego (x, -y, -z) * escala. El programa lo hace con matrices de hueso del GU.
Ejes: el juego usa -Y arriba; se escribe (x, -y, -z) * escala, asi el personaje queda de pie sobre y = 0 mirando a +Z.
Version 3 (solo si el modelo tiene seccion "seam", ObjSeam_Transform / ObjSeam_Draw de gfxm_d_c.c; si no, se sigue
escribiendo la version 2 byte a byte igual): los 12 bytes de +0x24 son u32 nseam_v, u32 nseam_t, u32 offset_seam; en
offset_seam: nseam_v x { i16 nodo, i16 padre (indices en la tabla, como los lotes), f32 peso del nodo, f32 u, f32 v,
f32 x, y, z (coordenadas del JUEGO), 4 bytes 0 } (32 B), nseam_t x u16[3], alineado a 16: u32 textura (indice en la
tabla, del TEX0 del primer triangulo) + 12 bytes 0. Cada vertice va con su propio par de huesos (el triangulo puede
mezclar nodos): p = peso * M_nodo (pos - origen_nodo) + (1 - peso) * M_padre (pos - origen_padre), lo mismo que los
lotes (ObjSeam_TransformVtx usa node->mtxA / mtxB y los desfases del part +0x10 / +0x20 = origen / origen del padre).
Sin la pasada de la rampa de sombreado: el port dibuja el cuerpo sin luz.
Pose de enlace (sin animacion). Los nodos de --sin-nodos se omiten (por defecto 111: el halo, que el juego oculta).
Con --aureola, los lotes del halo van detrás de los demás, para no mover los números de lote que usan la sombra y la boca, y no cuentan en
la altura: el programa los enseña con la habilidad 0x79 (graficos/partes.rs).
"""
import argparse, os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
import bt3tex  # noqa: E402
from extract_model import members, parse_pmdl, find_texfile, tex0_info  # noqa: E402

A16 = lambda x: (x + 15) & ~15
AUREOLA = 111


def leer_seam(m):
    """Sección seam del pmdl (Source/repo/include/sys/gfxm_d_c.h): `seamOfs` en +0x70 → ObjSeamSec {vtxCount,
    triCount, vtxOfs, triOfs} (desplazamientos desde la cabecera del modelo); ObjSeamVtx 0x70 B (pos +0x00 con
    w = peso del primer nodo, nodo +0x1C, uv +0x20); ObjSeamTri 0x20 B (índices +0x00, TEX0 base +0x10; el juego solo
    usa el TEX0 del primer triángulo, ObjSeam_Draw). None si no hay."""
    so = struct.unpack_from("<I", m, 0x70)[0]
    if so == 0:
        return None
    nv, nt, vo, to = struct.unpack_from("<4i", m, so)
    if nv <= 0 or nt <= 0:
        return None
    verts = [dict(p=struct.unpack_from("<4f", m, vo + i * 0x70), node=struct.unpack_from("<i", m, vo + i * 0x70 + 0x1C)[0],
                  uv=struct.unpack_from("<2f", m, vo + i * 0x70 + 0x20)) for i in range(nv)]
    tris = []
    for i in range(nt):
        tris += struct.unpack_from("<3i", m, to + i * 0x20)
    return dict(verts=verts, tris=tris, tex0=struct.unpack_from("<Q", m, to + 0x10)[0])


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("afs"); ap.add_argument("chara", type=lambda s: int(s, 0)); ap.add_argument("out")
    ap.add_argument("--escala", type=float, default=0.1)
    ap.add_argument("--traje", type=int, default=0, help="0..3 trajes, 4..7 sus variantes dañadas")
    ap.add_argument("--sin-nodos", default="111")
    ap.add_argument("--archivo", type=lambda s: int(s, 0), default=None,
                    help="id del archivo del juego en lugar de 0x590 + chara * 10 + traje (partners de las técnicas: "
                         "objetos 0xC1C + id, export_psp_partner.py)")
    ap.add_argument("--aureola", action="store_true")
    a = ap.parse_args()
    skip = {int(x, 0) for x in a.sin_nodos.split(",") if x}
    if a.aureola:
        skip.discard(AUREOLA)
    d = read_id(a.afs, a.archivo if a.archivo is not None else 0x590 + a.chara * 10 + a.traje)
    if len(d) <= 64:
        raise SystemExit("el traje %d del personaje %d no existe" % (a.traje, a.chara))
    mems = members(d)
    hdr, recs = parse_pmdl(mems[2])
    tex0s = [b["tex0a"] for r in recs for b in r.get("batches", [])]
    seam = leer_seam(mems[2])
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
    texids = sorted(sizes)
    remap = {k: i for i, k in enumerate(texids)}
    texs = []
    for k in texids:
        r = bt3tex.texture(tf, k)
        if r is None or r["psm"] != 20:
            raise SystemExit("textura %d no es de 4 bits o no se decodifica" % k)
        pal = b"".join(struct.pack("<4B", int(c[0]), int(c[1]), int(c[2]), min(255, int(c[3]) * 2)) for c in r["colors"])
        idx = r["idx"]
        h, w = idx.shape
        px = bytearray(w * h // 2)
        flat = idx.reshape(-1)
        for i in range(0, w * h, 2):
            px[i // 2] = (int(flat[i]) & 15) | ((int(flat[i + 1]) & 15) << 4)
        texs.append((w, h, pal, bytes(px)))
    # Esqueleto: registros en orden padre-primero; indice del padre dentro de la tabla.
    pos_de = {}
    nodos = []
    for k, r in enumerate(recs):
        pos_de.setdefault(r["node"], k)
        pi = pos_de.get(r["parent"], -1) if r["parent"] >= 0 else -1
        nodos.append(struct.pack("<Ii6f", r["node"], pi, *r["rest"][:3], *r["origin"][:3]))
    # Lotes por (textura, registro): todos los vertices de un lote usan el mismo par de huesos (nodo, padre).
    lotes = {}
    s = a.escala
    ymax = 0.0
    skipped = 0
    for k, r in enumerate(recs):
        if r["node"] in skip:
            skipped += sum(len(b["verts"]) for b in r.get("batches", []))
            continue
        for b in r.get("batches", []):
            vs = b["verts"]
            t = remap[tex0_info(b["tex0a"])["cbp"] - minc]
            lst = lotes.setdefault((t, k), [])
            for i in range(len(vs) - 2):
                tri = [vs[i], vs[i + 1], vs[i + 2]]
                if tri[0]["p"][:3] == tri[1]["p"][:3] or tri[1]["p"][:3] == tri[2]["p"][:3] or tri[0]["p"][:3] == tri[2]["p"][:3]:
                    continue
                if i % 2:
                    tri[0], tri[1] = tri[1], tri[0]
                for v in tri:
                    x, y, z, w = v["p"]
                    if r["node"] != AUREOLA:
                        ymax = max(ymax, -y * s)
                    # coordenadas del juego; peso del nodo y del padre (VU1 programa 0)
                    lst.append(struct.pack("<7f", w, 1.0 - w, v["st"][0], v["st"][1], x, y, z))
    lotes = [(t, k, vv) for (t, k), vv in sorted(lotes.items(), key=lambda x: (recs[x[0][1]]["node"] == AUREOLA, x[0])) if vv]
    head = 48 + len(texs) * 16 + len(lotes) * 16
    nodos_off = A16(head)
    off = A16(nodos_off + len(nodos) * 32)
    tex_tab, data = [], bytearray()
    for w, h, pal, px in texs:
        po = off + len(data); data += pal; data += b"\0" * (A16(len(data)) - len(data))
        xo = off + len(data); data += px; data += b"\0" * (A16(len(data)) - len(data))
        tex_tab.append(struct.pack("<HHIII", w, h, po, xo, 0))
    lot_tab = []
    for t, k, vv in lotes:
        vo = off + len(data); data += b"".join(vv); data += b"\0" * (A16(len(data)) - len(data))
        pi = struct.unpack_from("<i", nodos[k], 4)[0]
        lot_tab.append(struct.pack("<IIIhh", t, len(vv), vo, k, pi if pi >= 0 else k))
    c24 = struct.unpack_from("<f", mems[2], 0x24)[0]
    if seam:
        so = off + len(data)
        for v in seam["verts"]:
            k = pos_de[v["node"]]
            pi = struct.unpack_from("<i", nodos[k], 4)[0]
            x, y, z, w = v["p"]
            data += struct.pack("<hhf2f3f4x", k, pi if pi >= 0 else k, w, v["uv"][0], v["uv"][1], x, y, z)
        data += struct.pack("<%dH" % len(seam["tris"]), *seam["tris"])
        data += b"\0" * (A16(len(data)) - len(data))
        data += struct.pack("<I12x", remap[tex0_info(seam["tex0"])["cbp"] - minc])
        blob = struct.pack("<4sIIIfIIffIII", b"BT3M", 3, len(texs), len(lotes), ymax, len(nodos), nodos_off, s, c24,
                           len(seam["verts"]), len(seam["tris"]) // 3, so)
    else:
        blob = struct.pack("<4sIIIfIIff12x", b"BT3M", 2, len(texs), len(lotes), ymax, len(nodos), nodos_off, s, c24)
    blob += b"".join(tex_tab) + b"".join(lot_tab)
    blob += b"\0" * (nodos_off - len(blob)) + b"".join(nodos)
    blob += b"\0" * (off - len(blob)) + data
    os.makedirs(os.path.dirname(os.path.abspath(a.out)), exist_ok=True)
    open(a.out, "wb").write(blob)
    nt = sum(len(vv) for _, _, vv in lotes) // 3
    print("%s: %d texturas, %d lotes, %d nodos, %d triangulos, altura %.2f, %d vertices omitidos (nodos %s), %d bytes"
          % (a.out, len(texs), len(lotes), len(nodos), nt, ymax, skipped, sorted(skip), len(blob)))

if __name__ == "__main__":
    main()
