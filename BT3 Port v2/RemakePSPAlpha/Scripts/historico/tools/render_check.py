#!/usr/bin/env python3
"""Render de verificacion (software, ortografico, con texturas y z-buffer) de un modelo extraido.
    python3 render_check.py <carpeta del modelo> <nombre> [salida.png]
Dibuja frente, espalda y perfil desde el *_crudo.json (coordenadas del juego, -Y arriba) y las texturas PNG.
Tambien compara el numero de vertices de cada registro con el de su cabecera."""
import json, os, sys
import numpy as np
from PIL import Image, ImageDraw

d, name = sys.argv[1], sys.argv[2]
outp = sys.argv[3] if len(sys.argv) > 3 else os.path.join(d, name + "_verificacion.png")
raw = json.load(open(os.path.join(d, name + "_crudo.json")))
rep = json.load(open(os.path.join(d, name + "_esqueleto.json")))
tex = {}
for k, m in rep["materials"].items():
    p = os.path.join(d, m["png"])
    if os.path.exists(p):
        tex[int(k)] = np.asarray(Image.open(p).convert("RGBA")).astype(np.float32)

bad = [(n["node"], n["vertsHeader"], n["vertices"]) for n in rep["nodes"] if n["vertsHeader"] != n["vertices"]]
print("registros con vertices distintos de la cabecera:", bad)

tris = []
for r in raw:
    for b in r["batches"]:
        v = b["v"]
        for i in range(len(v) - 2):
            a, bb, c = v[i], v[i + 1], v[i + 2]
            if a[:3] == bb[:3] or bb[:3] == c[:3] or a[:3] == c[:3]:
                continue
            tris.append((b["cbp"], a, bb, c))
print("triangulos:", len(tris))

S = 512


def render(yaw):
    cs, sn = np.cos(yaw), np.sin(yaw)
    img = np.zeros((S, S, 3), np.float32) + 40
    zb = np.full((S, S), -1e9, np.float32)
    allp = np.array([p[:3] for t in tris for p in t[1:]])
    lo, hi = allp.min(0), allp.max(0)
    scale = (S * 0.9) / max(hi[1] - lo[1], 1e-3)
    cy = (lo[1] + hi[1]) / 2
    for k, *pts in tris:
        P = []
        for x, y, z, w, s, t in pts:
            rx = x * cs + z * sn
            rz = -x * sn + z * cs
            P.append((S / 2 + rx * scale, S / 2 + (y - cy) * scale, -rz, s, t))
        xs = [p[0] for p in P]
        ys = [p[1] for p in P]
        x0, x1 = max(int(min(xs)), 0), min(int(max(xs)) + 1, S - 1)
        y0, y1 = max(int(min(ys)), 0), min(int(max(ys)) + 1, S - 1)
        if x1 < x0 or y1 < y0:
            continue
        (ax, ay, az, a_s, a_t), (bx, by, bz, b_s, b_t), (qx, qy, qz, c_s, c_t) = P
        den = (by - qy) * (ax - qx) + (qx - bx) * (ay - qy)
        if abs(den) < 1e-9:
            continue
        gx, gy = np.meshgrid(np.arange(x0, x1 + 1) + 0.5, np.arange(y0, y1 + 1) + 0.5)
        l1 = ((by - qy) * (gx - qx) + (qx - bx) * (gy - qy)) / den
        l2 = ((qy - ay) * (gx - qx) + (ax - qx) * (gy - qy)) / den
        l3 = 1 - l1 - l2
        inside = (l1 >= 0) & (l2 >= 0) & (l3 >= 0)
        if not inside.any():
            continue
        z = l1 * az + l2 * bz + l3 * qz
        sub = zb[y0:y1 + 1, x0:x1 + 1]
        m = inside & (z > sub)
        if not m.any():
            continue
        s = l1 * a_s + l2 * b_s + l3 * c_s
        t = l1 * a_t + l2 * b_t + l3 * c_t
        tx = tex.get(k)
        if tx is None:
            col = np.array([255, 0, 255], np.float32)
            colv = np.broadcast_to(col, m.shape + (3,))
            alpha = np.ones(m.shape)
        else:
            H, W = tx.shape[:2]
            u = (np.mod(s, 1.0) * W).astype(int) % W
            v = (np.mod(t, 1.0) * H).astype(int) % H
            texel = tx[v, u]
            colv = texel[..., :3]
            alpha = texel[..., 3]
        m = m & (alpha > 8)   # las texturas del juego usan alfa 0..0x80
        sub[m] = z[m]
        img[y0:y1 + 1, x0:x1 + 1][m] = colv[m]
    return img


views = [render(a) for a in (0.0, np.pi, np.pi / 2)]
im = Image.fromarray(np.concatenate(views, 1).clip(0, 255).astype(np.uint8))
dr = ImageDraw.Draw(im)
for i, lab in enumerate(("frente?", "espalda?", "perfil")):
    dr.text((i * S + 8, 8), "%s  %s" % (name, lab), fill=(255, 255, 0))
im.save(outp)
print("->", outp)
