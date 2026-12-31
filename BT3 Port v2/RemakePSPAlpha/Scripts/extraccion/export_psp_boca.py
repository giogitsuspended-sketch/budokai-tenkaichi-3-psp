#!/usr/bin/env python3
"""Exporta la cara animada de un modelo de personaje: parpadeo, bocas y labios. Archivo "BT3B" que acompaña al BT3M.

    python3 export_psp_boca.py <PZS3US1.AFS original> <indice> <salida c<N>_n<T>_boca.bin> [--traje 0..7]

Origen: miembros del archivo del traje que liga BtlObj_BindTables (src/battle/bobj_a.c:2295): mallas alternativas del
nodo 0x30 (la boca, formas 1..8: entradas 4..11), texturas de los ojos (0xD), texturas de la cara para las formas 5..8
(0xE..0x11) y pistas de labios (0x35 + frase). Solo las frases de las técnicas, 0x53..0x5C (BtlCharSnd_PlayTechSounds).
Las texturas alternativas llevan el alfa de la paleta de la cara del modelo (BtlObjMdl_CopyTexAlpha).

Formato (little endian): cabecera de 0xC0 bytes
  0x00 'BT3B', u32 versión = 1, u32 flags del modelo & 0xC00000 (la boca es un hueso: nodo 0x31), u32 textura de la cara
       (índice en el BT3M; 0xFFFFFFFF = no se usa)
  0x10 u16 ancho, u16 alto, u32 número de texturas de ojos (0..2), u32 máscara de formas 5..8 con textura (bits 0..3),
       u32 fin de esta parte (texturas y labios; detrás van las mallas)
  0x20 u32 número de lotes del nodo 0x30 (0..4), u32 número de bloques de malla, 8 x u8 bloque de cada forma (0xFF = no)
  0x30 4 x u32 índice de esos lotes en el BT3M
  0x40 10 x {u32 desplazamiento, u32 claves}: labios de las frases 0x53..0x5C (clave: u16 fotograma, u16 1 = habla)
  0x90 6 x u32 desplazamiento de cada textura: ojos (2) y formas 5..8 (4), 0 = no hay; 24 bytes a 0
Textura: paleta 16 x ABGR8888 + píxeles T4 lineales. Malla, cada bloque alineado a 16: 4 x u32 vértices de cada lote; y
por cada lote, los vértices base de 28 B y los de la sombra de 32 B (mismos formatos que el BT3M y el BT3S).
"""
import argparse, os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
import bt3tex  # noqa: E402
from extract_model import members, parse_pmdl, parse_chain, find_texfile, tex0_info  # noqa: E402
from export_psp_model import leer_seam  # noqa: E402

A16 = lambda x: (x + 15) & ~15
NODO_BOCA = 0x30


def triangulos(vs):
    """Los mismos que escribe export_psp_model.py para un lote en tira."""
    for i in range(len(vs) - 2):
        t = [vs[i], vs[i + 1], vs[i + 2]]
        if t[0]["p"][:3] == t[1]["p"][:3] or t[1]["p"][:3] == t[2]["p"][:3] or t[0]["p"][:3] == t[2]["p"][:3]:
            continue
        if i % 2:
            t[0], t[1] = t[1], t[0]
        yield from t


def textura(d, i, alfa):
    r = bt3tex.texture(d, i)
    if r is None or r["psm"] != 20:
        return None
    pal = b"".join(struct.pack("<4B", int(c[0]), int(c[1]), int(c[2]), min(255, int(a) * 2))
                   for c, a in zip(r["colors"], alfa))
    f = r["idx"].reshape(-1)
    return r["idx"].shape[::-1], pal + bytes((int(f[k]) & 15) | (int(f[k + 1]) & 15) << 4 for k in range(0, len(f), 2))


def exportar(afs, chara, traje):
    d = read_id(afs, 0x590 + chara * 10 + traje)
    if len(d) <= 64:
        raise SystemExit("el traje %d del personaje %d no existe" % (traje, chara))
    mems = members(d)
    entrada = lambda k: mems[k - 1]
    pm = mems[2]
    hdr, recs = parse_pmdl(pm)
    flags, cara0 = struct.unpack_from("<I", pm, 0xC)[0] & 0xC00000, pm[0x4C]
    tex0s = [b["tex0a"] for r in recs for b in r.get("batches", [])]
    seam = leer_seam(pm)
    if seam:
        tex0s.append(seam["tex0"])
    cbp = lambda t: tex0_info(t)["cbp"]
    minc = min(cbp(t) for t in tex0s)
    sizes = {cbp(t) - minc: (tex0_info(t)["w"], tex0_info(t)["h"]) for t in tex0s}
    _i, tf = find_texfile(mems, sizes)
    remap = {k: i for i, k in enumerate(sorted(sizes))}

    # texturas alternativas de la cara
    cara, tam, texs, nojos, mtex = 0xFFFFFFFF, (0, 0), [None] * 6, 0, 0
    if cara0 in remap:
        base = bt3tex.texture(tf, cara0)
        tam = (base["idx"].shape[1], base["idx"].shape[0])
        alfa = [c[3] for c in base["colors"]]
        for j in range(5):
            x = entrada(0xD + j)
            if len(x) <= 256:
                continue
            for i in range(min(2, struct.unpack_from("<I", x, 0)[0]) if j == 0 else 1):
                t = textura(x, i, alfa)
                if t is None or t[0] != tam:
                    continue
                if j == 0:
                    if i != nojos:
                        continue
                    nojos += 1
                    texs[i] = t[1]
                else:
                    mtex |= 1 << (j - 1)
                    texs[1 + j] = t[1]
        if any(texs):
            cara = remap[cara0]

    # lotes del BT3M (textura, registro) en su orden, y los del nodo de la boca
    claves = set()
    for k, r in enumerate(recs):
        if r["node"] == 111:
            continue
        for b in r.get("batches", []):
            if any(True for _ in triangulos(b["verts"])):
                claves.add((remap[cbp(b["tex0a"]) - minc], k))
    claves = sorted(claves)
    boca = [(i, t) for i, (t, k) in enumerate(claves) if recs[k]["node"] == NODO_BOCA]
    formas, bloques, vistos = [0xFF] * 8, [], {}
    if 0 < len(boca) <= 4:
        for f in range(8):
            x = entrada(4 + f)
            # una cadena del VU1 acaba en un tag DMA "ret" (0x6...); las entradas vacías caen en el miembro siguiente
            if len(x) < 64 or x[3] >> 4 != 6:
                continue
            lotes, ok = {t: [b"", b""] for _i, t in boca}, True
            bs, _st = parse_chain(x, 0)
            for b in bs:
                t = remap.get(cbp(b["tex0a"]) - minc)
                if t not in lotes:
                    ok = False
                    break
                for v in triangulos(b["verts"]):
                    (px, py, pz, w), (nx, ny, nz) = v["p"], v["n"][:3]
                    lotes[t][0] += struct.pack("<7f", w, 1.0 - w, v["st"][0], v["st"][1], px, py, pz)
                    lotes[t][1] += struct.pack("<8f", w, 1.0 - w, nx, ny, nz, px, py, pz)
            if not ok or not any(l[0] for l in lotes.values()):
                continue
            nvs = [len(lotes[t][0]) // 28 for _i, t in boca]
            blob = struct.pack("<4I", *(nvs + [0] * (4 - len(nvs)))) + b"".join(lotes[t][0] + lotes[t][1] for _i, t in boca)
            if blob not in vistos:
                vistos[blob] = len(bloques)
                bloques.append(blob + b"\0" * (A16(len(blob)) - len(blob)))
            formas[f] = vistos[blob]

    data, labios = bytearray(), []
    for frase in range(0x53, 0x5D):
        x = entrada(0x35 + frase) if 0x35 + frase <= len(mems) else b""
        n = struct.unpack_from("<I", x, 8)[0] if x[:4] == b"LIPS" else 0
        if not 1 < n <= (len(x) - 16) // 4:
            labios.append((0, 0))
            continue
        labios.append((0xC0 + len(data), n))
        data += x[0x10:0x10 + n * 4]
    data += b"\0" * (A16(len(data)) - len(data))
    dt = []
    for t in texs:
        dt.append(0xC0 + len(data) if t else 0)
        data += t or b""
    blob = struct.pack("<4s3I", b"BT3B", 1, flags, cara)
    blob += struct.pack("<2H3I", tam[0], tam[1], nojos, mtex, 0xC0 + len(data))
    blob += struct.pack("<2I8B", len(boca) if bloques else 0, len(bloques), *formas)
    blob += struct.pack("<4I", *([i for i, _t in boca][:4] + [0] * (4 - min(4, len(boca)))))
    blob += b"".join(struct.pack("<2I", *l) for l in labios) + struct.pack("<6I24x", *dt)
    assert len(blob) == 0xC0
    return blob + bytes(data) + b"".join(bloques)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("afs"); ap.add_argument("chara", type=lambda s: int(s, 0)); ap.add_argument("out")
    ap.add_argument("--traje", type=int, default=0)
    a = ap.parse_args()
    b = exportar(a.afs, a.chara, a.traje)
    os.makedirs(os.path.dirname(os.path.abspath(a.out)), exist_ok=True)
    with open(a.out, "wb") as f:
        f.write(b)
    h = struct.unpack_from("<4s3I2H3I2I8B", b)
    print("%s: %d bytes, cara %d %dx%d, ojos %d, bocas con textura %x, lotes %d, mallas %d, formas %s"
          % (a.out, len(b), h[3] if h[3] < 999 else -1, h[4], h[5], h[6], h[7], h[9], h[10], h[11:]))


if __name__ == "__main__":
    main()
