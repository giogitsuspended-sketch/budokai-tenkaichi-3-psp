#!/usr/bin/env python3
"""Verificación visual de los cortes de cámara de un personaje: coloca la cámara como ChrCam_StartCut / CalcCut
(órbita alrededor de nodeA→nodeA2, yaw relativo al rumbo del luchador, pitch, distancia en alturas de cuerpo, mira a
nodeC→nodeC2) y dibuja el modelo en pose de enlace al inicio (t = 0) y al final (t = 1) de cada corte.

    python3 render_cortes.py <carpeta modelo> <nombre> <camara_<nombre>.json> <salida.png>

Coordenadas del juego (-Y arriba). El modelo mira a -Z (rumbo pi). Sin OPP / MID (el rival no está).
"""
import json, math, os, sys
import numpy as np
from PIL import Image, ImageDraw

mdir, name, camj, outp = sys.argv[1:5]
raw = json.load(open(os.path.join(mdir, name + "_crudo.json")))
sk = json.load(open(os.path.join(mdir, name + "_esqueleto.json")))
cam = json.load(open(camj, encoding="utf-8"))
tex = {int(k): np.asarray(Image.open(os.path.join(mdir, m["png"])).convert("RGBA")).astype(np.float32)
       for k, m in sk["materials"].items()}
nodos = {n["node"]: np.array(n["origin"][:3]) for n in sk["nodes"]}
altura = sk["header"]["size"][0]  # obj + 0xFF4: altura del modelo (BtlCharApi_GetHeight)
tris = []
for r in raw:
    for b in r["batches"]:
        v = b["v"]
        for i in range(len(v) - 2):
            a, bb, c = v[i], v[i + 1], v[i + 2]
            if a[:3] != bb[:3] and bb[:3] != c[:3] and a[:3] != c[:3]:
                tris.append((b["cbp"], a, bb, c))
S = 200
RUMBO = math.pi  # el modelo mira a -Z


def vista(eye, look):
    f = look - eye
    f /= np.linalg.norm(f) + 1e-9
    up = np.array([0.0, -1.0, 0.0])
    r = np.cross(f, up)
    r /= np.linalg.norm(r) + 1e-9
    u = np.cross(r, f)
    return r, u, f


def render(eye, look):
    r, u, f = vista(eye, look)
    img = np.zeros((S, S, 3), np.float32) + [70, 110, 160]
    zb = np.full((S, S), 1e9, np.float32)
    foco = (S / 2) / math.tan(math.radians(55) / 2)
    for k, *pts in tris:
        P = []
        for x, y, z, w, s, t in pts:
            d = np.array([x, y, z]) - eye
            zc = d @ f
            if zc < 0.5:
                break
            P.append((S / 2 + (d @ r) * foco / zc, S / 2 - (d @ u) * foco / zc, zc, s, t))
        if len(P) < 3:
            continue
        xs, ys = [p[0] for p in P], [p[1] for p in P]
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
        m = (l1 >= 0) & (l2 >= 0) & (l3 >= 0)
        if not m.any():
            continue
        z = l1 * az + l2 * bz + l3 * qz
        sub = zb[y0:y1 + 1, x0:x1 + 1]
        m &= z < sub
        tx = tex.get(k)
        if tx is None or not m.any():
            continue
        H, W = tx.shape[:2]
        s = l1 * a_s + l2 * b_s + l3 * c_s
        t = l1 * a_t + l2 * b_t + l3 * c_t
        texel = tx[(np.mod(t, 1.0) * H).astype(int) % H, (np.mod(s, 1.0) * W).astype(int) % W]
        m &= texel[..., 3] > 8
        sub[m] = z[m]
        img[y0:y1 + 1, x0:x1 + 1][m] = texel[..., :3][m]
    return Image.fromarray(img.clip(0, 255).astype(np.uint8))


tiles = []
for i, c in enumerate(cam["cortes"]):
    for t in (0.0, 1.0):
        A = nodos.get(c["nodeA"], nodos[0]) + (nodos.get(c["nodeA2"], nodos[0]) - nodos.get(c["nodeA"], nodos[0])) * t
        C = nodos.get(c["nodeC"], nodos[0]) + (nodos.get(c["nodeC2"], nodos[0]) - nodos.get(c["nodeC"], nodos[0])) * t
        yaw = RUMBO + math.radians(c["yaw"] + c["yawDelta"] * t)
        pitch = -math.radians(c["pitch"] + c["pitchDelta"] * t)
        escala = max(altura, 15.0) if "MIN_SCALE" in c["flags"] else altura
        dist = (c["dist"] + c["distDelta"] * t) * escala
        d = np.array([math.cos(pitch) * math.sin(yaw), math.sin(pitch), math.cos(pitch) * math.cos(yaw)])
        eye = A - d * dist
        if np.linalg.norm(C - eye) < 1e-3:
            C = eye + d
        im = render(eye, C)
        ImageDraw.Draw(im).text((3, 3), "corte %d t=%d" % (i, t), fill=(255, 255, 0))
        ImageDraw.Draw(im).text((3, S - 13), c["uso"][:32], fill=(255, 255, 255))
        tiles.append(im)
cols = 4
rows = (len(tiles) + cols - 1) // cols
hoja = Image.new("RGB", (cols * S, rows * S))
for i, t in enumerate(tiles):
    hoja.paste(t, ((i % cols) * S, (i // cols) * S))
hoja.save(outp)
print("->", outp, hoja.size)
