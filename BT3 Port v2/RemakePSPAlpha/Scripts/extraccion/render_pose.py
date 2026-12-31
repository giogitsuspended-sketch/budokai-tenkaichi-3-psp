#!/usr/bin/env python3
"""Verificacion de animaciones: aplica movimientos extraidos al modelo extraido y dibuja fotogramas.

    python3 render_pose.py <carpeta modelo> <nombre> <carpeta animaciones> <salida.png> <mov>:<fotograma> ...

Composicion (src/battle/bobj_a.c BtlObjAnim_SamplePose; src/sys/math3d.c Quat_ToMtx, filas = ejes, v' = v * M):
  local = R(q) con traslacion pos (pista completa: la clave; solo rotacion o sin pista: bone.rest)
  mundo = local * mundo(padre)          (BtlObjPose_CalcMatrices, padre primero)
  vertice = lerp(B, A, w): A = (p - origen nodo) * mundo(nodo), B = (p - origen padre) * mundo(padre)  (VU1 prog 0)
Tambien comprueba que origen(nodo) = origen(padre) + rest(nodo) en la pose de enlace.
"""
import json, math, os, sys
import numpy as np
from PIL import Image, ImageDraw

mdir, name, adir, outp = sys.argv[1:5]
reqs = [tuple(int(x, 0) for x in a.split(":")) for a in sys.argv[5:]]
sk = json.load(open(os.path.join(mdir, name + "_esqueleto.json")))
raw = json.load(open(os.path.join(mdir, name + "_crudo.json")))
nodes = {n["node"]: n for n in sk["nodes"]}
order = [n["node"] for n in sk["nodes"]]

worst = 0.0
for n in sk["nodes"]:
    if n["parent"] >= 0:
        pr = nodes[n["parent"]]
        d = max(abs(n["origin"][i] - (pr["origin"][i] + n["rest"][i])) for i in range(3))
        worst = max(worst, d)
print("max |origen - (origen padre + rest)| =", round(worst, 5))


def qmat(q, t):
    x, y, z, w = q
    m = np.identity(4)
    m[0, :3] = [1 - 2 * y * y - 2 * z * z, 2 * x * y + 2 * w * z, 2 * x * z - 2 * w * y]
    m[1, :3] = [2 * x * y - 2 * w * z, 1 - 2 * x * x - 2 * z * z, 2 * y * z + 2 * w * x]
    m[2, :3] = [2 * x * z + 2 * w * y, 2 * y * z - 2 * w * x, 1 - 2 * x * x - 2 * y * y]
    m[3, :3] = t
    return m


def slerp(a, b, t):
    a, b = np.array(a), np.array(b)
    d = float(np.dot(a, b))
    if d < 0:
        b, d = -b, -d
    if d > 0.9995:
        r = a + (b - a) * t
    else:
        th = math.acos(d)
        r = (math.sin((1 - t) * th) * a + math.sin(t * th) * b) / math.sin(th)
    return r / np.linalg.norm(r)


def sample(track, f):
    ks = track["keys"]
    if len(ks) == 1 or f <= ks[0]["f"]:
        k = ks[0]
        return k.get("p"), k["q"]
    for a, b in zip(ks, ks[1:]):
        if a["f"] <= f <= b["f"]:
            t = (f - a["f"]) / max(b["f"] - a["f"], 1e-9)
            p = None
            if "p" in a:
                p = [a["p"][i] + (b["p"][i] - a["p"][i]) * t for i in range(3)]
            return p, list(slerp(a["q"], b["q"], t))
    k = ks[-1]
    return k.get("p"), k["q"]


def pose(mov, f):
    world = {}
    for nid in order:
        n = nodes[nid]
        tr = mov["tracks"].get(str(nid)) if nid < 71 else None
        t, q = n["rest"][:3], [0, 0, 0, 1]
        if tr:
            p, q = sample(tr, f)
            if p is not None:
                t = p
        loc = qmat(q, t)
        world[nid] = loc @ world[n["parent"]] if n["parent"] >= 0 else loc
    return world


S = 360
tiles = []
for mid, f in reqs:
    mov = json.load(open(os.path.join(adir, "movimientos", "mov_%03X.json" % mid)))
    W = pose(mov, f)
    segs = []
    pts = []
    for r in raw:
        nd = nodes[r["node"]]
        pa = nd["parent"]
        MA, MB = W[r["node"]], W[pa] if pa >= 0 else W[r["node"]]
        oa = np.array(nd["origin"][:3])
        ob = np.array(nodes[pa]["origin"][:3]) if pa >= 0 else oa
        for b in r["batches"]:
            vv = []
            for x, y, z, w, s, t in b["v"]:
                p = np.array([x, y, z])
                A = np.append(p - oa, 1) @ MA
                B = np.append(p - ob, 1) @ MB
                vv.append((B + (A - B) * w)[:3])
            pts += vv
            segs.append(vv)
    P = np.array(pts)
    lo, hi = P.min(0), P.max(0)
    sc = S * 0.85 / max(hi[0] - lo[0], hi[1] - lo[1], 1e-3)
    cx, cy = (lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2
    im = Image.new("RGB", (S, S), (30, 30, 30))
    dr = ImageDraw.Draw(im)
    for vv in segs:
        for i in range(len(vv) - 2):
            tri = [(S / 2 + (v[0] - cx) * sc, S / 2 + (v[1] - cy) * sc) for v in vv[i:i + 3]]
            dr.polygon(tri, outline=(200, 160, 90))
    for nid in order:   # huesos
        n = nodes[nid]
        if n["parent"] >= 0 and nid < 71:
            a, b = W[nid][3, :3], W[n["parent"]][3, :3]
            dr.line([(S / 2 + (a[0] - cx) * sc, S / 2 + (a[1] - cy) * sc), (S / 2 + (b[0] - cx) * sc, S / 2 + (b[1] - cy) * sc)],
                    fill=(80, 220, 255), width=2)
    dr.text((6, 6), "%s mov 0x%03X f%d/%d" % (name, mid, f, mov["length"]), fill=(255, 255, 0))
    tiles.append(im)
cols = min(4, len(tiles))
rows = (len(tiles) + cols - 1) // cols
sheet = Image.new("RGB", (cols * S, rows * S))
for i, t in enumerate(tiles):
    sheet.paste(t, ((i % cols) * S, (i // cols) * S))
sheet.save(outp)
print("->", outp)
