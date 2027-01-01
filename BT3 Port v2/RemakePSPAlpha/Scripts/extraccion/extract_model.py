#!/usr/bin/env python3
"""Extrae un modelo de personaje de BT3 (SLUS-21678) a OBJ + MTL + PNG + JSON (esqueleto y pesos).

    python3 -I extract_model.py <PZS3US1.AFS> <id del archivo de modelo> <carpeta de salida> [nombre]

Formato (de la descompilacion: include/sys/gfxm_e.h, include/battle/bobj_a.h, docs/systems/vu1/prog0_prog1.md):
  archivo de modelo = contenedor (u32 cantidad, u32 offset[cantidad]); miembro 2 = "pmdl".
  pmdl +0x6C = offset de la lista de registros (huesos/mallas), cada registro:
    +0x00 s32 next, +0x04 u16 pop (matrices que se sacan de la pila tras el nodo), +0x06 u16 last,
    +0x08 u16 vertices (0 = sin malla), +0x0A u16 id de nodo, +0x10 origen (espacio del modelo), +0x20 origen
    del padre, +0x30 traslacion de reposo desde el padre, +0x40 centro, +0x50 semitamano, +0x60 cadena DMA/VIF.
  La cadena VIF sube lotes al VU1: cabecera de 5 qw (GIF tag, TEX0_1, TEX0_2, tag de tira, tag de tira) y por
  vertice 3 qw: posicion xyz + w = peso del nodo (el resto es del padre), normal xyz, (s, t, 1).
  Cada lote es una tira de triangulos. El TEX0 relativo (CBP) elige la textura de material n del archivo de texturas.
"""
import json, math, os, struct, sys

import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from afs_list import read_id  # noqa: E402
import bt3tex  # noqa: E402

u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]
u16 = lambda d, o: struct.unpack_from("<H", d, o)[0]


def members(d):
    n = u32(d, 0)
    offs = [u32(d, 4 + 4 * i) for i in range(n)]
    nz = sorted(set(o for o in offs if o))
    ends = dict(zip(nz, nz[1:] + [len(d)]))
    return [d[o:ends[o]] if o else b"" for o in offs]


def tex0_info(t0):
    return dict(tbp=t0 & 0x3FFF, tbw=(t0 >> 14) & 63, psm=(t0 >> 20) & 63, w=1 << ((t0 >> 26) & 15),
                h=1 << ((t0 >> 30) & 15), cbp=(t0 >> 37) & 0x3FFF, csa=(t0 >> 56) & 31)


def unpack_elems(data, p, cmd, num):
    """UNPACK: devuelve (lista de vectores, bytes consumidos)."""
    vn, vl = (cmd >> 2) & 3, cmd & 3
    comps = vn + 1
    bits = 32 >> vl
    if num == 0:
        num = 256
    if vn == 3 and vl == 3:          # V4-5 (RGBA 5551)
        nbytes = num * 2
    else:
        nbytes = num * comps * bits // 8
    nbytes4 = (nbytes + 3) & ~3
    if vn == 3 and vl == 3:
        return [((v & 31) << 3, ((v >> 5) & 31) << 3, ((v >> 10) & 31) << 3, (v >> 15) << 7)
                for v in struct.unpack_from("<%dH" % num, data, p)], nbytes4
    if bits == 4:           # (no la usa ningún modelo) como antes: el byte donde empieza cada uno
        return [tuple(data[p + (i * comps + c) * bits // 8] for c in range(comps)) for i in range(num)], nbytes4
    v = struct.unpack_from("<%d%s" % (num * comps, {32: "I", 16: "H", 8: "B"}[bits]), data, p)
    return list(zip(*[iter(v)] * comps)), nbytes4


def as_f(w):
    return struct.unpack("<f", struct.pack("<I", w & 0xFFFFFFFF))[0]


def _reales(v):
    """as_f de una lista."""
    return struct.unpack("<%df" % len(v), struct.pack("<%dI" % len(v), *v))


def parse_chain(m, at, vertices=True):
    """Recorre la cadena DMA (tags + codigos VIF) desde `at`; devuelve los lotes [(cabecera, verts)]."""
    batches = []
    mem = {}
    stats = dict(unpacks=0, kicks=0, other=set())
    p = at
    guard = 0
    while guard < 10000:
        guard += 1
        tag = u32(m, p)
        qwc, tid = tag & 0xFFFF, (tag >> 28) & 7
        vif = m[p + 8:p + 16 + qwc * 16]
        q = 0
        while q + 4 <= len(vif):
            code = u32(vif, q)
            cmd, num, imm = (code >> 24) & 0x7F, (code >> 16) & 0xFF, code & 0xFFFF
            q += 4
            if cmd & 0x60 == 0x60:          # UNPACK
                addr = imm & 0x3FF
                if vertices:
                    elems, nb = unpack_elems(vif, q, cmd, num)
                else:                       # only the header matters (addresses 1 to 3): the rest is skipped
                    nb = ((num or 256) * (2 if cmd & 15 == 15 else ((cmd >> 2 & 3) + 1) * (32 >> (cmd & 3)) / 8))
                    nb = int(nb) + 3 & ~3
                    elems = unpack_elems(vif, q, cmd, min(num or 256, 4 - addr))[0] if addr < 4 else ()
                for i, e in enumerate(elems):
                    mem[addr + i] = e
                q += nb
                stats["unpacks"] += 1
            elif cmd in (0x14, 0x15, 0x17):  # MSCAL / MSCALF / MSCNT: el VU1 dibuja un lote
                stats["kicks"] += 1
                if 3 in mem:
                    n = mem[3][0] & 0x7FFF
                    verts = []
                    for i in range(n if vertices else 0):
                        pos, nrm, st = mem.get(5 + 3 * i), mem.get(6 + 3 * i), mem.get(7 + 3 * i)
                        if pos is None or nrm is None or st is None:
                            break
                        v = _reales(pos + nrm[:3] + st[:2])
                        k = len(pos)
                        verts.append(dict(p=list(v[:k]), n=list(v[k:k + 3]), nw=nrm[3], st=list(v[k + 3:])))
                    tex0a = mem[1][0] | (mem[1][1] << 32) if 1 in mem else 0
                    tex0b = mem[2][0] | (mem[2][1] << 32) if 2 in mem else 0
                    batches.append(dict(tex0a=tex0a, tex0b=tex0b, verts=verts))
                for k in [k for k in mem if k >= 3]:
                    del mem[k]
            elif cmd == 0x20:               # STMASK
                q += 4
            elif cmd in (0x30, 0x31):       # STROW / STCOL
                q += 16
            elif cmd == 0x4A:               # MPG
                q += (num or 256) * 8
            elif cmd in (0x50, 0x51):       # DIRECT / DIRECTHL
                q += (imm or 0x10000) * 16
            else:
                if cmd not in (0, 1, 2, 3, 4, 5, 6, 7, 0x10, 0x11, 0x13):
                    stats["other"].add(cmd)
        if tid in (6, 7) or qwc == 0 and tid != 1:
            break
        p += 16 + qwc * 16
    stats["other"] = sorted(stats["other"])
    return batches, stats


def parse_pmdl(m, vertices=True):
    """vertices=False: los lotes salen sin sus vértices (para mirar solo las texturas)."""
    hdr = dict(magic=m[:4].decode(), version=u32(m, 4), nodeCount=u32(m, 8), flags=u32(m, 0xC),
               fadeNear=struct.unpack_from("<f", m, 0x10)[0], fadeFar=struct.unpack_from("<f", m, 0x14)[0],
               size=list(struct.unpack_from("<4f", m, 0x18)), faceTex=m[0x4C], texFirst=m[0x4E], texCount=m[0x4F],
               texNoAlpha=m[0x54], meshOfs=u32(m, 0x6C), seamOfs=u32(m, 0x70))
    recs = []
    p = hdr["meshOfs"]
    stack = []
    while True:
        nxt, pop, last, nv, node = struct.unpack_from("<iHHHH", m, p)
        r = dict(offset=p, node=node, pop=pop, vertsHeader=nv,
                 origin=list(struct.unpack_from("<4f", m, p + 0x10)),
                 parentOrigin=list(struct.unpack_from("<4f", m, p + 0x20)),
                 rest=list(struct.unpack_from("<4f", m, p + 0x30)),
                 center=list(struct.unpack_from("<4f", m, p + 0x40)),
                 extent=list(struct.unpack_from("<4f", m, p + 0x50)),
                 parent=stack[-1] if stack else -1)
        stack.append(node)
        for _ in range(pop):
            if stack:
                stack.pop()
        if nv:
            r["batches"], r["vifStats"] = parse_chain(m, p + 0x60, vertices)
        recs.append(r)
        if last or nxt <= 0:
            break
        p += nxt
    return hdr, recs


def find_texfile(mems, sizes):
    """El archivo de texturas cuyas primeras entradas tienen los tamanos que piden las mallas (por CBP)."""
    for i, t in enumerate(mems):
        if len(t) < 16:
            continue
        cnt, tb = u32(t, 0), u32(t, 4) * 4
        if not (0 < cnt < 256 and tb + cnt * 64 <= len(t)):
            continue
        ok = True
        for k, (w, h) in sizes.items():
            if k >= cnt:
                ok = False
                break
            ti = tex0_info(struct.unpack_from("<Q", t, tb + k * 64 + 48)[0])
            if (ti["w"], ti["h"]) != (w, h):
                ok = False
                break
        if ok:
            return i, t
    return None, None


def origen(tf, i):
    """La entrada del disco de la que sale la entrada `i`: ella misma, menos las que añade normalizar_disco.py."""
    e = u32(tf, 4) * 4 + i * 64
    return tf[e + 0x29] if tf[e + 0x28] == 0xB3 and tf[e + 0x2A:e + 0x2C] == b"\0\0" else i


def main():
    afs, fid, out = sys.argv[1], int(sys.argv[2], 0), sys.argv[3]
    name = sys.argv[4] if len(sys.argv) > 4 else "modelo_%04x" % fid
    os.makedirs(out, exist_ok=True)
    d = read_id(afs, fid)
    mems = members(d)
    hdr, recs = parse_pmdl(mems[2])
    # materiales: CBP relativo -> indice de textura (MdlTex_RebaseChain resta el minimo)
    tex0s = [b["tex0a"] for r in recs for b in r.get("batches", [])]
    minc = min(tex0_info(t)["cbp"] for t in tex0s)
    sizes = {}
    for t in tex0s:
        ti = tex0_info(t)
        sizes[ti["cbp"] - minc] = (ti["w"], ti["h"])
    tmi, tf = find_texfile(mems, sizes)
    report = dict(file_id=fid, name=name, header=hdr, texfile_member=tmi, materials={}, nodes=[], warnings=[])
    if tf is None:
        report["warnings"].append("no se encontro el archivo de texturas")
    # texturas
    tex_dir = os.path.join(out, "texturas")
    os.makedirs(tex_dir, exist_ok=True)
    mtl = []
    for k in sorted(sizes):
        fn = "%s_tex%02d.png" % (name, k)
        r = bt3tex.texture(tf, k) if tf is not None else None
        if r is None:
            report["warnings"].append("textura %d no decodificada" % k)
        else:
            Image.fromarray(r["rgba"].astype(np.uint8), "RGBA").save(os.path.join(tex_dir, fn))
        report["materials"][k] = dict(png="texturas/" + fn, w=sizes[k][0], h=sizes[k][1],
                                      decoded=r is not None, psm=r["psm"] if r else None)
        mtl += ["newmtl mat%02d" % k, "Ka 1 1 1", "Kd 1 1 1", "Ks 0 0 0", "d 1", "illum 1",
                "map_Kd texturas/" + fn, "map_d texturas/" + fn, ""]
    # el resto de texturas del archivo (ojos/boca/rampas) y los otros archivos de texturas
    extra = []
    for mi, t in enumerate(mems):
        if len(t) < 16 or mi in (2,):
            continue
        cnt, tb = u32(t, 0), u32(t, 4) * 4
        if not (0 < cnt < 64 and 8 <= tb and tb + cnt * 64 <= len(t)):
            continue
        for k in range(cnt):
            if mi == tmi and k in sizes:
                continue
            try:
                r = bt3tex.texture(t, k)
            except Exception:  # noqa: BLE001
                r = None
            if r is not None:
                fn = "%s_m%02d_t%02d.png" % (name, mi, k)
                Image.fromarray(r["rgba"].astype(np.uint8), "RGBA").save(os.path.join(tex_dir, fn))
                extra.append(dict(member=mi, index=k, png="texturas/" + fn, w=r["w"], h=r["h"]))
    report["extra_textures"] = extra
    # geometria: OBJ (Y arriba: el juego usa -Y arriba; se gira 180 grados en X: (x, -y, -z))
    obj = ["# %s (archivo %#x de PZS3US1.AFS, SLUS-21678)" % (name, fid), "mtllib %s.mtl" % name]
    vi = 1
    weights = []
    tri_total = vert_total = 0
    for r in recs:
        node_info = {k: r[k] for k in ("node", "parent", "pop", "origin", "parentOrigin", "rest", "center", "extent",
                                       "vertsHeader")}
        node_info["batches"] = len(r.get("batches", []))
        node_info["vertices"] = sum(len(b["verts"]) for b in r.get("batches", []))
        if r.get("vifStats", {}).get("other"):
            report["warnings"].append("nodo %d: codigos VIF no tratados %s" % (r["node"], r["vifStats"]["other"]))
        report["nodes"].append(node_info)
        if not r.get("batches"):
            continue
        obj.append("o node%03d" % r["node"])
        for b in r["batches"]:
            vs = b["verts"]
            if len(vs) < 3:
                continue
            k = tex0_info(b["tex0a"])["cbp"] - minc
            obj.append("usemtl mat%02d" % k)
            base = vi
            for v in vs:
                x, y, z, w = v["p"]
                obj.append("v %.5f %.5f %.5f" % (x, -y, -z))
                obj.append("vt %.6f %.6f" % (v["st"][0], -v["st"][1]))
                obj.append("vn %.5f %.5f %.5f" % (v["n"][0], -v["n"][1], -v["n"][2]))
                weights.append([r["node"], round(w, 5), r["parent"], round(1 - w, 5)])
                vi += 1
            vert_total += len(vs)
            for i in range(len(vs) - 2):
                a, bb, c = base + i, base + i + 1, base + i + 2
                pa, pb, pc = vs[i]["p"][:3], vs[i + 1]["p"][:3], vs[i + 2]["p"][:3]
                if pa == pb or pb == pc or pa == pc:
                    continue
                if i % 2:
                    a, bb = bb, a
                obj.append("f %d/%d/%d %d/%d/%d %d/%d/%d" % (a, a, a, bb, bb, bb, c, c, c))
                tri_total += 1
    with open(os.path.join(out, name + ".obj"), "w") as f:
        f.write("\n".join(obj) + "\n")
    with open(os.path.join(out, name + ".mtl"), "w") as f:
        f.write("\n".join(mtl))
    report["totals"] = dict(vertices=vert_total, triangles=tri_total,
                            meshes=sum(1 for r in recs if r.get("batches")), nodes=len(recs))
    report["vertex_weights_format"] = "[nodo, peso, nodo padre, peso del padre] por vertice, en el orden del OBJ"
    with open(os.path.join(out, name + "_esqueleto.json"), "w") as f:
        json.dump(report, f, indent=1)
    with open(os.path.join(out, name + "_pesos.json"), "w") as f:
        json.dump(weights, f)
    # datos crudos para el render de verificacion
    raw = [dict(node=r["node"], batches=[dict(cbp=tex0_info(b["tex0a"])["cbp"] - minc,
                                              v=[vv["p"] + vv["st"] for vv in b["verts"]]) for b in r["batches"]])
           for r in recs if r.get("batches")]
    with open(os.path.join(out, name + "_crudo.json"), "w") as f:
        json.dump(raw, f)
    print(name, report["totals"], "texfile member", tmi, "warnings", report["warnings"])


if __name__ == "__main__":
    main()
