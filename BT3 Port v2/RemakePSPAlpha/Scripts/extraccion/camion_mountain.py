#!/usr/bin/env python3
"""El camión de Mountain Road (escenarios 10 y 33, objeto 12), hecho a mano en cajas (lo usa export_psp_sencillos.py; no es del juego).

Al reducir la malla del juego (2042 triángulos) el morro salía abollado. Aquí se miden sobre ella las cajas (remolque, cartel, cabina, morro y bajos) y cada una lleva la
foto del original desde ese lado, en paralelo: lado, techo, frente y trasera, en una textura de 256 x 256. En los bajos la foto lleva transparencia: las ruedas.
Medidas en metros: L desde la trasera, Y desde el suelo, N desde el centro.
"""
import math
import numpy as np

# foto: x, y, ancho y alto en la textura
FOTOS = {"lado": (0, 0, 256, 92), "techo": (0, 92, 256, 66), "frente": (0, 158, 92, 98), "detras": (92, 158, 92, 98)}
BAJOS = 1.0    # por debajo de esta altura el lado y la trasera son recortables


def medir(P):
    """(origen, hacia delante, a la derecha, largo): el morro es el lado con más vértices."""
    q = P.reshape(-1, 3)
    c = q[:, [0, 2]]
    m = c.mean(0)
    e = np.linalg.eigh((c - m).T @ (c - m))[1][:, 1]
    l = (c - m) @ e
    if (l > (l.min() + l.max()) / 2).mean() < 0.5:
        e, l = -e, -l
    d = np.array([-e[1], e[0]])
    n = (c - m) @ d
    o = m + e * l.min() + d * (n.min() + n.max()) / 2
    return np.array([o[0], q[:, 1].min(), o[1]]), np.array([e[0], 0, e[1]]), np.array([d[0], 0, d[1]]), float(np.ptp(l)), float(np.ptp(n)), float(np.ptp(q[:, 1]))


def foto(P, U, C, T, tex, w, h, ejes, SS=3):
    """Vista en paralelo de w x h: `ejes` = (a, a0, a1, b, b0, b1, prof): a hacia la derecha, b hacia abajo, gana la mayor profundidad."""
    a, a0, a1, b, b0, b1, prof = ejes
    W, H = w * SS, h * SS
    Q = np.stack([(P @ a - a0) / (a1 - a0) * W, (P @ b - b0) / (b1 - b0) * H, P @ prof], -1)
    im, z = np.zeros((H, W, 4)), np.full((H, W), -1e18)
    for t in range(len(Q)):
        p, q, r = Q[t]
        ar = (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
        i0, i1 = max(0, int(min(p[0], q[0], r[0]))), min(W - 1, int(max(p[0], q[0], r[0])))
        j0, j1 = max(0, int(min(p[1], q[1], r[1]))), min(H - 1, int(max(p[1], q[1], r[1])))
        if abs(ar) < 1e-9 or i0 > i1 or j0 > j1:
            continue
        x, y = np.meshgrid(np.arange(i0, i1 + 1) + 0.5, np.arange(j0, j1 + 1) + 0.5)
        wa = ((q[0] - x) * (r[1] - y) - (q[1] - y) * (r[0] - x)) / ar
        wb = ((r[0] - x) * (p[1] - y) - (r[1] - y) * (p[0] - x)) / ar
        k = np.stack([wa, wb, 1 - wa - wb], -1)
        pz, st = k @ Q[t][:, 2], k @ U[t]
        m = tex(T[t])
        tx = m[np.floor(st[..., 1] * m.shape[0]).astype(int) % m.shape[0], np.floor(st[..., 0] * m.shape[1]).astype(int) % m.shape[1]]
        v = z[j0:j1 + 1, i0:i1 + 1]
        ok = (k >= -1e-6).all(-1) & (pz > v) & (tx[..., 3] >= 128)
        v[ok] = pz[ok]
        luz = (k @ C[t].mean(-1)) / 128
        im[j0:j1 + 1, i0:i1 + 1][ok] = np.concatenate([np.minimum(255, tx[..., :3] * luz[..., None]), np.ones(ok.shape + (1,))], -1)[ok]
    return im.reshape(h, SS, w, SS, 4).mean((1, 3))


def modelo(P, U, C, T, tex, rellenar):
    """(triángulos (n 3 3), uv (n 3 2), textura (256 256 4), color de la luz)."""
    o, f, d, LA, AN, AL = medir(P)
    up = np.array([0, 1.0, 0])
    Z = P - o
    m = 0.04
    vistas = {"lado": (f, -m, LA + m, -up, -AL - m, m, d), "techo": (f, -m, LA + m, d, -AN / 2 - m, AN / 2 + m, up),
              "frente": (-d, -AN / 2 - m, AN / 2 + m, -up, -AL - m, m, f), "detras": (d, -AN / 2 - m, AN / 2 + m, -up, -AL - m, m, -f)}
    at = np.zeros((256, 256, 4))
    for n, v in vistas.items():
        x, y, w, h = FOTOS[n]
        g = foto(Z, U, C, T, tex, w, h, v)
        cub = g[..., 3]
        rgb = g[..., :3] / np.maximum(cub, 1e-6)[..., None]
        hueco = cub < 0.05
        rellenar(rgb, hueco)
        alto = AL + m - (np.arange(h) + 0.5) / h * (AL + 2 * m)
        corta = (alto[:, None] < BAJOS) & (cub < 0.5) if n in ("lado", "detras") else np.zeros((h, w), bool)
        at[y:y + h, x:x + w] = np.concatenate([rgb.clip(0, 255), np.where(corta, 0.0, 255.0)[..., None]], -1)
    # medidas tomadas sobre el original (13,16 m de largo): medio ancho del remolque, de la cabina abajo y arriba, del morro y de las aletas
    k = LA / 13.16
    caja, luna0, luna1 = 9.84 * k, 11.02 * k, 11.5 * k
    aw, tw, rw, mw, gw = 1.62 * k, 1.2 * k, 1.02 * k, 0.86 * k, 1.27 * k
    Y = Z @ up
    remolque = float(Y[Z @ f < caja * 0.95].max()) - 0.03
    tris, uvs = [], []

    def uv(p, n):
        x, y, w, h = FOTOS[n]
        a, a0, a1, b, b0, b1, _ = vistas[n]
        q = f * p[0] + up * p[1] + d * p[2]
        return ((x + np.clip((q @ a - a0) / (a1 - a0) * w, 0.6, w - 0.6)) / 256, (y + np.clip((q @ b - b0) / (b1 - b0) * h, 0.6, h - 0.6)) / 256)

    def cara(pts, n):
        for i in range(1, len(pts) - 1):
            t = [pts[0], pts[i], pts[i + 1]]
            tris.append([o + f * p[0] + up * p[1] + d * p[2] for p in t])
            uvs.append([uv(p, n) for p in t])

    def lados(per, w0, w1=None, alto=None):
        """El mismo perfil (l, y) a los dos lados; con w1, más estrecho arriba (en y = alto)."""
        w = lambda y: w0 if w1 is None else w0 + (w1 - w0) * min(1, max(0, (y - per[0][1]) / (alto - per[0][1])))
        for s in (1, -1):
            cara([(l, y, s * w(y)) for l, y in per], "lado")
        return w
    B = 0.95
    # remolque
    lados([(0, B), (caja, B), (caja, remolque), (0, remolque)], aw)
    cara([(0, remolque, -aw), (caja, remolque, -aw), (caja, remolque, aw), (0, remolque, aw)], "techo")
    cara([(0, B, -aw), (0, B, aw), (0, remolque, aw), (0, remolque, -aw)], "detras")
    cara([(caja, B, -aw), (caja, B, aw), (caja, remolque, aw), (caja, remolque, -aw)], "frente")
    # cartel del techo de la cabina
    c0, c1, y0, y1, cw = caja, 10.35 * k, 3.2, AL - 0.03, 0.9
    lados([(c0, y0), (c1, y0), (c1, y1 - 0.1), (c0, y1)], cw)
    cara([(c0, y1, -cw), (c1, y1 - 0.1, -cw), (c1, y1 - 0.1, cw), (c0, y1, cw)], "techo")
    cara([(c1, y0, -cw), (c1, y0, cw), (c1, y1 - 0.1, cw), (c1, y1 - 0.1, -cw)], "frente")
    # cabina
    techo, capo = 3.32, 2.2
    w = lados([(caja, B), (luna1, B), (luna1, capo), (luna0, techo), (caja, techo)], tw, rw, techo)
    cara([(caja, techo, -w(techo)), (luna0, techo, -w(techo)), (luna0, techo, w(techo)), (caja, techo, w(techo))], "techo")
    cara([(luna1, capo, -w(capo)), (luna1, capo, w(capo)), (luna0, techo, w(techo)), (luna0, techo, -w(techo))], "frente")
    # morro
    pico = LA - 0.12
    lados([(luna1, B), (pico, B), (pico, 1.95), (luna1, capo)], mw)
    cara([(luna1, capo, -mw), (pico, 1.95, -mw), (pico, 1.95, mw), (luna1, capo, mw)], "techo")
    cara([(pico, B, -mw), (pico, B, mw), (pico, 1.95, mw), (pico, 1.95, -mw)], "frente")
    # aletas y parachoques
    lados([(11.7 * k, 0.55), (LA, 0.55), (LA, B), (pico, 1.25), (11.7 * k, 1.25)], gw)
    cara([(11.7 * k, 1.25, -gw), (pico, 1.25, -gw), (pico, 1.25, gw), (11.7 * k, 1.25, gw)], "techo")
    cara([(LA, 0.16, -gw), (LA, 0.16, gw), (LA, B, gw), (LA, B, -gw)], "frente")
    cara([(LA, B, -gw), (LA, B, gw), (pico, 1.25, gw), (pico, 1.25, -gw)], "frente")
    # bajos: ruedas y bastidor, recortados
    lados([(0, 0), (caja, 0), (caja, BAJOS - 0.02), (0, BAJOS - 0.02)], aw - 0.05)
    lados([(caja, 0), (LA, 0), (LA, BAJOS - 0.02), (caja, BAJOS - 0.02)], gw + 0.02)
    cara([(0.3, 0, -aw), (0.3, 0, aw), (0.3, B, aw), (0.3, B, -aw)], "detras")
    luz = C.reshape(-1, 3).mean(0)
    return np.array(tris), np.array(uvs), at, luz / luz.mean() * 128
