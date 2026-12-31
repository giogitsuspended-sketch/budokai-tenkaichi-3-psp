#!/usr/bin/env python3
"""Modelos sencillos de los edificios y coches rompibles de City Ruins (escenarios 9, 29 y 30), en lugar de sus carteles (no son del juego).

    python3 export_psp_impostores_ciudad.py <carpeta de assets> <escenario> [dibujo.png]

Hay siete modelos repetidos en 33 objetos. Aquí cada modelo se rehace con anillos y cajas (22 a 72 triángulos) y todos comparten una textura de
256 x 256 y 16 colores casi grises: el color de cada tejado o carrocería y la luz van en los vértices (idea del usuario, 25-12-2026).
- Textura: por cada texel de una celda se lanza un rayo a la malla del juego; el color se divide por la pintura de su material.
- Pintura de cada copia: el color típico de su propia malla en las mismas celdas. Luz: el color de vértice del juego junto a cada esquina.
En e<NN>_obj.bin añade una parte por objeto con `rota` = 2 y UN lote (Logic/src/graficos/escenario.rs, DE_LEJOS): sustituye solo a la versión entera
del objeto `objeto`; al romperse se desvanece y se ve la rota del juego. Lleva la tapa del suelo del cartel. Los árboles, con
export_psp_arboles_giro.py. Va detrás de export_psp_mapa.py; si ya están puestos, no hace nada.
"""
import math, os, struct, sys
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import rapido  # noqa: E402
from export_psp_arboles_giro import Paquete, V  # noqa: E402
from objetos_mapa import paleta16  # noqa: E402

LEJOS, SIN = 2, 0xFFFF
BLANCO = 190.0        # lo que vale la pintura en la textura: deja sitio a lo más claro
LADO = 256
a16 = lambda b: b + b"\0" * (-len(b) % 16)
# celda: x, y, ancho, alto en la textura
CELDAS = {"d_fachada": (0, 0, 48, 112), "d_ranuras": (48, 0, 28, 112), "d_liso": (76, 0, 24, 112), "d_hueco": (100, 0, 8, 112),
          "e_fachada": (108, 0, 52, 112), "t_pared": (160, 0, 72, 112), "c_techo": (232, 0, 24, 64), "c_frente": (232, 64, 24, 18),
          "c_detras": (232, 82, 24, 18), "puerta": (232, 100, 24, 12),
          "d_techo": (0, 112, 64, 64), "e_techo": (64, 112, 64, 52), "g_techo": (128, 112, 64, 64), "p_techo": (192, 112, 64, 64),
          "t_borde": (64, 164, 64, 12),
          "g_pared1": (0, 176, 96, 36), "p_pared1": (96, 176, 96, 36), "c_lado": (192, 176, 64, 30),
          "g_pared2": (0, 212, 96, 20), "p_pared2": (96, 212, 96, 20), "g_blanco": (0, 232, 96, 12)}


def uv_de(celda, s, t):
    """De 0..1 dentro de la celda a la textura, sin tocar el texel del borde."""
    x, y, w, h = CELDAS[celda]
    return (x + 1 + s * (w - 2)) / LADO, (y + 1 + t * (h - 2)) / LADO


class Cara:
    """Un triángulo: esquinas en el espacio del modelo, (s, t) en su celda, material y hacia dónde se mira la malla del juego al hornear."""
    def __init__(self, p, st, celda, mat, mira=None, hornea=True):
        self.p, self.st, self.celda, self.mat, self.hornea = np.array(p, float), np.array(st, float), celda, mat, hornea
        n = np.cross(self.p[1] - self.p[0], self.p[2] - self.p[0])
        self.n = n / np.linalg.norm(n)
        self.mira = np.array(mira, float) if mira is not None else -self.n
        self.redonda = None   # (altura abajo, altura arriba, radio desde fuera) de una pared redonda


def cuad(a, b, c, d, st, celda, mat, mira=None, hornea=True, fuera=None):
    """a b abajo, c d arriba (a-b-c-d en orden); st igual. `fuera`: hacia dónde tiene que mirar."""
    o = []
    for i in ((0, 1, 2), (0, 2, 3)):
        p, s = [(a, b, c, d)[k] for k in i], [st[k] for k in i]
        if len({tuple(np.round(x, 5)) for x in p}) < 3:
            continue
        q = Cara(p, s, celda, mat, mira, hornea)
        if fuera is not None and q.n @ np.array(fuera, float) < 0:
            q = Cara([p[0], p[2], p[1]], [s[0], s[2], s[1]], celda, mat, mira, hornea)
        o.append(q)
    return o


RECTO = [(0, 1), (1, 1), (1, 0), (0, 0)]


def anillos(perfil, n, bandas, techo, crece=1.04):
    """Sólido de revolución: perfil [(y, r)], n lados; bandas [(celda, material)] entre anillos (None: del techo, visto desde arriba);
    `techo` (celda, material, radio que cubre)."""
    o = []
    pt = lambda y, r, k: np.array([r * crece * math.cos(2 * math.pi * k / n), y, r * crece * math.sin(2 * math.pi * k / n)])
    arriba = lambda p: (0.5 + p[0] / (2 * techo[2] * crece), 0.5 + p[2] / (2 * techo[2] * crece))
    q = n // 4
    for (y0, r0), (y1, r1), b in zip(perfil, perfil[1:], bandas):
        for k in range(n):
            c = [pt(y0, r0, k), pt(y0, r0, k + 1), pt(y1, r1, k + 1), pt(y1, r1, k)]
            m = (c[0] + c[1] + c[2] + c[3]) / 4 - [0, y0 - 2 * abs(r0 - r1) if r1 < r0 else (y0 + y1) / 2, 0]
            if b[0] is None:
                o += cuad(*c, [arriba(x) for x in c], techo[0], b[1], (0, -1, 0), fuera=m)
            else:
                s = k % q / q
                w = cuad(*c, [(s, 1), (s + 1 / q, 1), (s + 1 / q, 0), (s, 0)], *b, hornea=k < q and y1 > y0, fuera=m)
                for x in w:
                    x.redonda = (y0, y1, max(r0, r1) + 3)
                o += w
    y, r = perfil[-1][:2]
    if len(bandas) == len(perfil):
        cima = np.array([0, bandas[-1][2], 0.0])
        for k in range(n):
            c = [pt(y, r, k), pt(y, r, k + 1), cima]
            q_ = Cara(c, [arriba(x) for x in c], techo[0], techo[1], (0, -1, 0))
            o.append(q_ if q_.n[1] > 0 else Cara([c[0], c[2], c[1]], [arriba(x) for x in (c[0], c[2], c[1])], techo[0], techo[1], (0, -1, 0)))
    return o


def cupula_grande():
    return anillos([(0, 8.93), (4.4, 7.73), (6.3, 6.31), (6.95, 5.5), (7.7, 4.46)], 8,
                   [("g_pared1", "pared"), ("g_pared2", "pared"), (None, "techo"), ("g_blanco", "pared"), (None, "techo", 8.9)], ("g_techo", "techo", 6.4))


def cupula_pequena():
    o = anillos([(0, 6.0), (3.0, 5.19), (4.2, 4.24), (5.2, 3.0)], 8,
                [("p_pared1", "pared"), ("p_pared2", "pared"), (None, "techo"), (None, "techo", 6.0)], ("p_techo", "techo", 4.4))
    # la puerta, hacia -x
    x, z, h = -6.42, 1.05, 2.3
    a, b, c, d = (x, 0, -z), (x, 0, z), (x, h, z), (x, h, -z)
    o += cuad(a, b, c, d, RECTO, "puerta", "pared", (1, 0, 0), fuera=(-1, 0, 0))
    o += cuad(d, c, (-4.9, h + .3, z), (-4.9, h + .3, -z), [(0, .1), (1, .1), (1, 0), (0, 0)], "puerta", "pared", hornea=False, fuera=(0, 1, 0))
    for s in (-1, 1):
        o += cuad((x, 0, s * z), (-5.0, 0, s * z), (-5.0, h, s * z), (x, h, s * z), [(0, 1), (.15, 1), (.15, 0), (0, 0)], "puerta", "pared", hornea=False, fuera=(0, 0, s))
    return o


def torre():
    return anillos([(0, 6.72), (15.1, 6.72), (15.1, 7.13), (16.8, 7.13), (18.6, 5.44)], 8,
                   [("t_pared", "pared"), ("t_borde", "pared"), ("t_borde", "pared"), (None, "techo"), (None, "techo", 20.6)], ("p_techo", "techo", 7.2))


def torres_azules():
    o, z0 = [], -0.45
    R = lambda p, k: (lambda x, y, z, c, s: (x * c - z * s, y, x * s + z * c + z0))(*p, *((1, 0), (0, 1), (-1, 0), (0, -1))[k])
    F = lambda v, k: R(v, k)[0:2] + (R(v, k)[2] - z0,)
    for k in range(4):   # cada lado, girado un cuarto; el 0 mira a -z (el de la entrada es el 2)
        L = lambda a, b, y0, y1, za, zb: ((a, y0, za), (b, y0, zb), (b, y1, zb), (a, y1, za))
        q = lambda c, *r, fuera, **kw: cuad(*[R(p, k) for p in c], *r, fuera=F(fuera, k), **kw)
        o += q(L(-3.35, 3.35, 0, 17.4, -5.7, -5.7), RECTO, "d_fachada", "pared", fuera=(0, 0, -1), hornea=k == 0)
        for s in (-1, 1):
            cel = "d_liso" if (s > 0) == (k % 2 == 0) else "d_ranuras"
            o += q(L(3.35 * s, 7.12 * s, 0, 18, -7.12, -7.12), RECTO, cel, "columna", fuera=(0, 0, -1), hornea=k == 0)
            o += q(L(3.35 * s, 3.35 * s, 0, 18, -7.12, -5.7), RECTO, "d_hueco", "pared", fuera=(-s, 0, 0), hornea=k == 0 and s > 0)
        # la cabeza de una esquina
        e = [(3.35, 18, -7.12), (7.12, 18, -7.12), (7.12, 18, -3.35), (3.35, 18, -3.35)]
        g = [R(p, k) for p in e]
        o += cuad(*g, [(.5 + p[0] / 14.4, .5 + (p[2] - z0) / 14.4) for p in g], "d_techo", "techo", (0, -1, 0), fuera=(0, 1, 0))
    for x0, x1, a, b in ((-5.7, 5.7, -3.35, 3.35), (-3.35, 3.35, 3.35, 5.7), (-3.35, 3.35, -5.7, -3.35)):
        g = [(x0, 17.4, a + z0), (x1, 17.4, a + z0), (x1, 17.4, b + z0), (x0, 17.4, b + z0)]
        o += cuad(*g, [(.5 + p[0] / 14.4, .5 + (p[2] - z0) / 14.4) for p in g], "d_techo", "techo", (0, -1, 0), fuera=(0, 1, 0))
    return o


def marron():
    P = [(-8, -7.7), (7.4, -7.7), (10, -5.1), (10, 5.1), (7.4, 7.7), (-8, 7.7), (-10, 5.1), (-10, -5.1)]
    T = [(-8, -5.1), (7.4, -5.1), (7.4, -5.1), (7.4, 5.1), (7.4, 5.1), (-8, 5.1), (-8, 5.1), (-8, -5.1)]
    st = lambda p: (.5 + p[0] / 20.2, .5 + p[2] / 15.6)
    o = []
    for k in range(8):
        (ax, az), (bx, bz) = P[k], P[(k + 1) % 8]
        f = ((ax + bx) / 2, 0, (az + bz) / 2)
        largo = math.hypot(ax - bx, az - bz)
        n = 2 if largo > 12 else 1
        for i in range(n):   # los lados largos, dos mitades iguales
            a, b = [(ax + (bx - ax) * t, az + (bz - az) * t) for t in (i / n, (i + 1) / n)]
            w = min(1, largo / n / 7.7)
            c = [(a[0], 0, a[1]), (b[0], 0, b[1]), (b[0], 18.2, b[1]), (a[0], 18.2, a[1])]
            o += cuad(*c, [(0, 1), (w, 1), (w, 0), (0, 0)], "e_fachada", "pared", hornea=k == 0 and i == 0, fuera=f)
        c = [(ax, 18.2, az), (bx, 18.2, bz), (T[(k + 1) % 8][0], 21.3, T[(k + 1) % 8][1]), (T[k][0], 21.3, T[k][1])]
        o += cuad(*c, [st(x) for x in c], "e_techo", "techo", (0, -1, 0), fuera=(f[0], 5, f[2]))
    c = [(-8, 21.3, -5.1), (7.4, 21.3, -5.1), (7.4, 21.3, 5.1), (-8, 21.3, 5.1)]
    return o + cuad(*c, [st(x) for x in c], "e_techo", "techo", (0, -1, 0), fuera=(0, 1, 0))


def coche():
    """Delante es +z. Cinco vistas planas: lado (con transparencia: las ruedas), encima, delante y detrás."""
    tira = [(2.14, .86, .98), (1.15, 1.16, 1.0), (.72, 1.74, .81), (-1.2, 1.74, .81), (-1.95, 1.08, .98), (-2.15, .83, .98)]
    en = lambda p: (.5 + p[0] / 2.2, .5 - p[2] / 4.34)
    la = lambda p: (.5 - p[2] / 4.4, 1 - p[1] / 1.78)
    o = []
    for (z0, y0, x0), (z1, y1, x1) in zip(tira, tira[1:]):
        c = [(-x0, y0, z0), (x0, y0, z0), (x1, y1, z1), (-x1, y1, z1)]
        o += cuad(*c, [en(p) for p in c], "c_techo", "pintura", (0, -1, 0), fuera=(0, 1, 0))
    for z, y0, y1, cel, s in ((2.14, .22, .86, "c_frente", 1), (-2.15, .25, .83, "c_detras", -1)):
        c = [(-1.0, y0, z), (1.0, y0, z), (.98, y1, z), (-.98, y1, z)]
        o += cuad(*c, RECTO, cel, "pintura", (0, 0, -s), fuera=(0, 0, s))
    for s in (1, -1):
        c = [(s * 1.05, 0, 2.18), (s * 1.05, 0, -2.18), (s * 1.02, 1.12, -2.18), (s * 1.02, 1.12, 2.18)]
        o += cuad(*c, [la(p) for p in c], "c_lado", "pintura", (-1, 0, 0), hornea=s > 0, fuera=(s, 0, 0))
        c = [(s * 1.02, 1.12, 1.18), (s * 1.02, 1.12, -1.92), (s * .81, 1.74, -1.2), (s * .81, 1.74, .72)]
        o += cuad(*c, [la(p) for p in c], "c_lado", "pintura", (-1, 0, 0), hornea=s > 0, fuera=(s, 0, 0))
    return o


# modelo, objetos (el primero da la textura), distancia (m) a partir de la que siempre va el sencillo y la de cerca, con siempre el del juego:
# entre las dos, solo el visible más cercano de su tipo lleva el del juego (escenario.rs, Parte::regla)
CLASES = [(cupula_grande, (1, 0, 2, 3, 4), 34.0, 24.0), (cupula_pequena, (6, 5, 7, 8, 9), 28.0, 21.0), (torre, (10, 11), 40.0, 22.0), (torres_azules, (12, 13), 40.0, 25.0),
          (marron, (14,), 42.0, 28.0), (coche, (25, 26, 27, 28, 29, 30, 31, 32), 13.0, 8.0)]


class Malla:
    """La versión entera de un objeto del juego: rayos contra ella."""
    def __init__(self, P, U, C, T, tex):
        self.P, self.U, self.C, self.T, self.tex = P, U, C, T, tex
        self.e1, self.e2 = P[:, 1] - P[:, 0], P[:, 2] - P[:, 0]

    def rayos(self, o, d):
        """Lo primero opaco que encuentra cada rayo: (hay, color de la textura, color de vértice)."""
        n = len(o)
        hay, col, luz = np.zeros(n, bool), np.zeros((n, 3)), np.zeros((n, 3))
        for a in range(0, n, 512):
            u, v, t = rapido.rayos(o[a:a + 512], d[a:a + 512], self.P[:, 0], self.e1, self.e2)
            pend = np.arange(len(t))
            for _ in range(6):   # a través de lo transparente
                k = t[pend].argmin(1)
                ok = np.isfinite(t[pend, k])
                pend, k = pend[ok], k[ok]
                if not len(pend):
                    break
                w = np.stack([1 - u[pend, k] - v[pend, k], u[pend, k], v[pend, k]], -1)
                st = (w[..., None] * self.U[k]).sum(1)
                tx = np.zeros((len(pend), 4))
                for e in np.unique(self.T[k]):
                    m = self.T[k] == e
                    im = self.tex(e)
                    h_, w_ = im.shape[:2]
                    tx[m] = im[np.floor(st[m, 1] * h_).astype(int) % h_, np.floor(st[m, 0] * w_).astype(int) % w_]
                op = tx[:, 3] >= 128
                i = pend[op] + a
                hay[i], col[i], luz[i] = True, tx[op, :3], (w[..., None] * self.C[k]).sum(1)[op]
                t[pend, k] = np.inf
                pend = pend[~op]
        return hay, col, luz


def _cara(self, o, d):
    """La cara (número, o -1), opaca o no, que encuentra primero cada rayo, las uv en ese punto y a qué distancia."""
    u, v, t = rapido.rayos(o, d, self.P[:, 0], self.e1, self.e2)
    k = t.argmin(1)
    i = np.arange(len(o))
    uv = self.U[k, 0] + (self.U[k, 1] - self.U[k, 0]) * u[i, k][:, None] + (self.U[k, 2] - self.U[k, 0]) * v[i, k][:, None]
    return np.where(np.isfinite(t[i, k]), k, -1), uv, t[i, k]


Malla.cara = _cara   # la usa export_psp_sencillos.py


def main():
    if len(sys.argv) not in (3, 4):
        raise SystemExit(__doc__)
    car, esc = sys.argv[1], int(sys.argv[2])
    ruta = lambda f: os.path.join(car, "e%02d_%s.bin" % (esc, f))
    d = bytearray(open(ruta("obj"), "rb").read())
    paq = [Paquete(open(ruta(f), "rb").read()) for f in ("mapa_tex", "mapa_tex2")]
    n0 = paq[0].n
    np_, nl = struct.unpack_from("<2I", d, 8)
    P = [struct.unpack_from("<4fI4H5f4I", d, 32 + k * 64) for k in range(np_)]
    if any(q[7] == LEJOS for q in P):
        print("ciudad: ya estaban puestos")
        return
    cache = {}
    tex = lambda e: cache.setdefault(e, (paq[0] if e < n0 else paq[1]).rgba(e if e < n0 else e - n0, 0))
    parte = {q[6]: (k, q) for k, q in enumerate(P) if q[7] == 0}

    def malla(ob):
        q = parte[ob][1]
        a, t = [], []
        for l in range(q[4], q[4] + q[5]):
            g, e, _, nv, ov, ni, oi = struct.unpack_from("<BBHIIII", d, 32 + np_ * 64 + l * 40)
            if g == 2:
                a.append(np.frombuffer(bytes(d), V, nv, ov)[np.frombuffer(bytes(d), "<u2", ni, oi)].reshape(-1, 3))
                t += [e] * len(a[-1])
        a = np.concatenate(a)
        return Malla(a["p"].astype(float), a["uv"].astype(float), a["c"][..., :3].astype(float), np.array(t), tex)

    def postura(modelo, m, ref):
        """Del espacio del modelo al mundo: giro (3 x 3) y traslación."""
        p = m.P.reshape(-1, 3)
        base = p[:, 1].min()
        if modelo is coche:
            # por los triángulos con las mismas uv que el coche de referencia, que no está girado
            clave = lambda x: tuple(sorted(map(tuple, x.round(3))))
            sitio = {}
            for i, x in enumerate(ref.U):
                sitio.setdefault(clave(x), []).append(i)
            a, b = [], []
            for i, x in enumerate(m.U):
                s = sitio.get(clave(x), [])
                for v in range(3) if len(s) == 1 else ():
                    w = [j for j in range(3) if np.allclose(ref.U[s[0]][j], x[v], atol=2e-3)]
                    if len(w) == 1:
                        a.append(ref.P[s[0]][w[0]]), b.append(m.P[i][v])
            a, b = np.array(a), np.array(b)
            c = ref.P.reshape(-1, 3)
            a -= [(c[:, 0].min() + c[:, 0].max()) / 2, c[:, 1].min(), (c[:, 2].min() + c[:, 2].max()) / 2]
            ca, cb = a.mean(0), b.mean(0)
            U, _, Vt = np.linalg.svd((a - ca).T @ (b - cb))
            R = Vt.T @ np.diag([1, 1, np.sign(np.linalg.det(Vt.T @ U.T))]) @ U.T
            if len(a) < 20 or np.linalg.norm((a - ca) @ R.T + cb - b, axis=1).max() > 0.02:
                raise SystemExit("ciudad: un coche no encaja")
            return R, cb - R @ ca
        pie = p[p[:, 1] < base + 0.05]
        cen, giro = (p.min(0) + p.max(0)) / 2, 0.0
        if modelo is cupula_pequena:
            cen = p[p[:, 1].argmax()]
            f = pie[np.hypot(pie[:, 0] - cen[0], pie[:, 2] - cen[2]) > 6.3].mean(0) - cen
            giro = math.atan2(f[2], f[0]) - math.pi     # la puerta
        elif modelo is torres_azules:
            t = (p.max(0) - p.min(0))
            f = pie[np.hypot(*(pie - cen)[:, [0, 2]].T) > 0].mean(0)
            alto = p[p[:, 1] > base + 17.9]
            f = cen - (alto.min(0) + alto.max(0)) / 2     # hacia la escalera de la entrada
            giro = math.atan2(f[2], f[0]) - math.pi / 2
            giro = round(giro / (math.pi / 2)) * math.pi / 2
        c, s = math.cos(giro), math.sin(giro)
        return np.array([[c, 0, -s], [0, 1, 0], [s, 0, c]]), np.array([cen[0], base, cen[2]])

    def mirar(cs, pts, R, t, m, lejos):
        """Rayos hacia la malla del juego desde `lejos` metros por fuera. pts: por cara, puntos del modelo."""
        o = np.concatenate([p - c.mira / np.linalg.norm(c.mira) * lejos for c, p in zip(cs, pts)])
        di = np.concatenate([np.repeat(c.mira[None], len(p), 0) for c, p in zip(cs, pts)])
        return m.rayos(o @ R.T + t, di @ R.T)

    at = np.zeros((LADO, LADO, 4))
    nuevas, resumen = [], []
    BAR = np.array([(1 - a - b, a, b) for a in np.linspace(.04, .92, 9) for b in np.linspace(.04, .92, 9) if a + b < .97])
    for tipo, (modelo, obs, dist, cerca_) in enumerate(CLASES):
        cs = modelo()
        ms = {ob: malla(ob) for ob in obs}
        pos = {ob: postura(modelo, ms[ob], ms[obs[0]]) for ob in obs}
        lejos = 3.0 if modelo is coche else 2.0
        # la pintura de cada copia: el color típico (sin luz) de cada material, muestreado en las propias caras
        pintura = {}
        for ob in obs:
            hay, col, _ = mirar(cs, [BAR @ c.p for c in cs], *pos[ob], ms[ob], lejos)
            mt = np.repeat([c.mat for c in cs], len(BAR))
            for x in set(mt):
                k = hay & (mt == x)
                g = col[k]
                lum = g.sum(1)
                if x == "techo" and modelo is cupula_grande:
                    # el anillo blanco se mete por las esquinas: solo lo que tiene color
                    sat = (g.max(1) - g.min(1)) / np.maximum(g.max(1), 1)
                    pintura[ob, x] = np.median(g[sat >= np.quantile(sat, .6)], 0)
                else:
                    pintura[ob, x] = np.median(g[lum >= np.median(lum)], 0)
        # hornear las celdas con la primera
        ob = obs[0]
        for celda in {c.celda for c in cs}:
            x0, y0, w, h = CELDAS[celda]
            suyas = [c for c in cs if c.celda == celda and c.hornea]
            if not suyas or at[y0:y0 + h, x0:x0 + w, 3].any():
                continue     # solo prestada (la torre usa el tejado de la cúpula pequeña)
            SS = 3
            gx, gy = np.meshgrid((np.arange(w * SS) + .5) / SS, (np.arange(h * SS) + .5) / SS)
            s = np.stack([(gx - 1) / (w - 2), (gy - 1) / (h - 2)], -1).reshape(-1, 2)
            acu, tot = np.zeros((len(s), 3)), np.zeros(len(s))
            for c in suyas:
                a, b, e = c.st
                ar = (b[0] - a[0]) * (e[1] - a[1]) - (b[1] - a[1]) * (e[0] - a[0])
                if abs(ar) < 1e-9:
                    continue
                wb = ((s[:, 0] - a[0]) * (e[1] - a[1]) - (s[:, 1] - a[1]) * (e[0] - a[0])) / ar
                wc = ((b[0] - a[0]) * (s[:, 1] - a[1]) - (b[1] - a[1]) * (s[:, 0] - a[0])) / ar
                k = np.nonzero((wb >= -1e-6) & (wc >= -1e-6) & (wb + wc <= 1 + 1e-6) & (tot == 0))[0]
                if not len(k):
                    continue
                if c.redonda:
                    # por ángulo y altura, no desde la cara plana: el modelo del juego tiene 12 lados y sus filas de ventanas saldrían
                    # arqueadas. Un cuarto de vuelta son 3 de sus lados; dentro de cada uno se avanza en línea recta, como su textura
                    y0_, y1_, rr = c.redonda
                    u = s[k, 0].clip(0, 1 - 1e-9) * 3
                    a0 = np.floor(u) * math.pi / 6
                    f_ = (u - np.floor(u))[:, None]
                    q_ = np.stack([np.cos(a0), np.sin(a0)], -1) * (1 - f_) + np.stack([np.cos(a0 + math.pi / 6), np.sin(a0 + math.pi / 6)], -1) * f_
                    q_ /= np.linalg.norm(q_, axis=1)[:, None]
                    h_ = y0_ + (y1_ - y0_) * (1 - s[k, 1].clip(0.002, 0.998))
                    R_, t_ = pos[ob]
                    o_, d_ = np.stack([q_[:, 0] * rr, h_, q_[:, 1] * rr], -1), np.stack([-q_[:, 0], 0 * h_, -q_[:, 1]], -1)
                    hay, col, _ = ms[ob].rayos(o_ @ R_.T + t_, d_ @ R_.T)
                else:
                    p = np.stack([1 - wb[k] - wc[k], wb[k], wc[k]], -1) @ c.p
                    hay, col, _ = mirar([c], [p], *pos[ob], ms[ob], lejos)
                acu[k[hay]] = col[hay] / np.maximum(pintura[ob, c.mat], 1) * BLANCO
                tot[k[hay]] = 1
            A = acu.reshape(h, SS, w, SS, 3).sum((1, 3))
            N = tot.reshape(h, SS, w, SS).sum((1, 3))
            rgb = A / np.maximum(N, 1)[..., None]
            cub = N / SS ** 2
            if celda == "g_techo":     # lo blanco dividido por la pintura saldría de otro color: del vecino
                N[rgb.max(2) > rgb.min(2) * 1.45] = 0
                rgb = np.repeat(rgb.mean(2, keepdims=True), 3, 2)     # el color lo pone el vértice
            hueco = N == 0
            for _ in range(max(w, h)):   # lo que no tiene color, del vecino
                if not hueco.any():
                    break
                su, nu = np.zeros_like(rgb), np.zeros(hueco.shape)
                for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
                    r = np.zeros_like(rgb); q = np.zeros(hueco.shape)
                    ys, yd = slice(max(dy, 0), h + min(dy, 0)), slice(max(-dy, 0), h + min(-dy, 0))
                    xs, xd = slice(max(dx, 0), w + min(dx, 0)), slice(max(-dx, 0), w + min(-dx, 0))
                    r[yd, xd], q[yd, xd] = (rgb * ~hueco[..., None])[ys, xs], (~hueco)[ys, xs]
                    su += r; nu += q
                k = hueco & (nu > 0)
                rgb[k] = su[k] / nu[k][:, None]
                hueco &= ~k
            at[y0:y0 + h, x0:x0 + w, :3] = rgb.clip(0, 255)
            at[y0:y0 + h, x0:x0 + w, 3] = np.where(cub >= .5, 255, 0) if celda == "c_lado" else 255
        # vértices de cada copia: luz junto a cada esquina x pintura
        for ob in obs:
            R, t = pos[ob]
            cerca = np.array([[.8 - .3 * i, .1 + .3 * i * (j == 0), .1 + .3 * i * (j == 1)] for i in (0, .5, 1) for j in (0, 1)])
            pts = []
            for c in cs:
                for v in range(3):
                    pts.append(cerca @ np.roll(c.p, -v, 0))
            cr = [c for c in cs for _ in range(3)]
            hay, _, luz = mirar(cr, pts, R, t, ms[ob], lejos)
            hay, luz = hay.reshape(len(cr), -1), luz.reshape(len(cr), -1, 3)
            med = ms[ob].C.reshape(-1, 3).mean(0)
            cuenta = hay.sum(1)
            L = np.where(cuenta[:, None] > 0, (luz * hay[..., None]).sum(1) / np.maximum(cuenta, 1)[:, None], med)
            v = np.zeros(len(cr), V)
            # las esquinas del mismo sitio y casi la misma cara comparten luz
            clave = [tuple(np.round(cr[i].p[i % 3], 2)) + tuple(np.round(cr[i].n * 1.5).astype(int)) for i in range(len(cr))]
            grupos = {}
            for i, k in enumerate(clave):
                grupos.setdefault(k, []).append(i)
            for g in grupos.values():
                L[g] = L[g].mean(0)
            for i, c in enumerate(cr):
                v["p"][i] = R @ c.p[i % 3] + t
                v["uv"][i] = uv_de(c.celda, *c.st[i % 3])
                v["c"][i, :3] = np.clip(L[i] * pintura[ob, c.mat] / BLANCO + .5, 0, 255)
                v["c"][i, 3] = 255
            nuevas.append((ob, dist, cerca_, tipo, v))
        resumen.append("%s %d" % (modelo.__name__, len(cs)))
    ix, _, pal = paleta16(at)
    # ---- la textura, con mipmaps que promedian el color; la primera entrada de los carteles que sobran
    viejas = sorted({parte[ob][1][8] for _, obs, *_ in CLASES for ob in obs} - {SIN} - {q[8] for ob, (_, q) in parte.items() if all(ob not in c[1] for c in CLASES)})
    cols = np.frombuffer(pal, np.uint8).reshape(16, 4)[1:, :3].astype(float)
    niv, a = [], np.concatenate([at[..., :3], at[..., 3:] / 255], -1)
    for z in range(3):
        i = np.where(a[..., 3] >= .5, ((a[..., None, :3] - cols) ** 2).sum(-1).argmin(-1) + 1, 0).astype(np.uint8)
        niv.append((i[:, ::2] | i[:, 1::2] << 4).tobytes())
        pre = np.concatenate([a[..., :3] * a[..., 3:], a[..., 3:]], -1).reshape(a.shape[0] // 2, 2, a.shape[1] // 2, 2, 4).mean((1, 3))
        a = np.concatenate([np.where(pre[..., 3:] > 0, pre[..., :3] / np.maximum(pre[..., 3:], 1e-6), a.reshape(a.shape[0] // 2, 2, a.shape[1] // 2, 2, 4).mean((1, 3))[..., :3]), pre[..., 3:]], -1)
    antes = sum(os.path.getsize(ruta(f)) for f in ("obj", "mapa_tex", "mapa_tex2"))
    ent = viejas[0]
    for e in viejas:
        p, k = (paq[0], e) if e < n0 else (paq[1], e - n0)
        p.cambiado = True
        p.e[k] = [LADO, LADO, 4, 0, 16, niv, pal] if e == ent else p.e[k][:5] + [[], p.e[k][6]]
    # ---- las partes nuevas, al final
    N = len(nuevas)
    ini = 32 + np_ * 64 + nl * 40
    tab, lo = bytearray(d[32:32 + np_ * 64]), bytearray(d[32 + np_ * 64:ini])
    of0 = min(struct.unpack_from("<I", lo, k * 40 + 8)[0] for k in range(nl))
    nof = (32 + (np_ + N) * 64 + (nl + N) * 40 + 15) // 16 * 16
    for k in range(nl):
        for j in (8, 16):
            struct.pack_into("<I", lo, k * 40 + j, struct.unpack_from("<I", lo, k * 40 + j)[0] + nof - of0)
    cu = bytearray(a16(bytes(d[of0:])))
    for n, (ob, dist, cerca_, tipo, v) in enumerate(nuevas):
        k, q = parte[ob]
        struct.pack_into("<H", tab, k * 64 + 26, SIN)
        u, i = np.unique(v, return_inverse=True)
        ov = nof + len(cu)
        cu += a16(u.tobytes())
        oi = nof + len(cu)
        cu += a16(i.ravel().astype("<u2").tobytes())
        c = (v["p"].min(0) + v["p"].max(0)) / 2
        r = float(np.linalg.norm(v["p"] - c, axis=1).max()) + .01
        t = v["p"].reshape(-1, 3, 3)
        lado = float(np.linalg.norm(t - np.roll(t, 1, 1), axis=-1).max())
        lo += struct.pack("<BBHIIIIf4f", 2, ent, 0, len(u), ov, len(v), oi, lado, *c, r)
        tab += struct.pack("<4fI4H5f4I", *c, r, nl + n, 1, ob, LEJOS, SIN, 0, 0, 0, dist, cerca_, tipo, q[15], q[16], 0)
    b = bytes(d[:8]) + struct.pack("<2I", np_ + N, nl + N) + bytes(d[16:32]) + bytes(tab) + bytes(lo)
    b += bytes(nof - len(b)) + bytes(cu)
    for f, x in [("obj", b)] + [(f, p.bytes()) for f, p in zip(("mapa_tex", "mapa_tex2"), paq) if p.cambiado]:
        os.remove(ruta(f))   # puede ser un enlace duro a otra copia
        open(ruta(f), "wb").write(x)
    print("ciudad %d: %s triángulos; %d carteles fuera; %+.0f KB" % (esc, ", ".join(resumen), len(viejas),
                                                                   (sum(os.path.getsize(ruta(f)) for f in ("obj", "mapa_tex", "mapa_tex2")) - antes) / 1024))
    if len(sys.argv) == 4:
        from PIL import Image
        pl = np.frombuffer(pal, np.uint8).reshape(16, 4)
        Image.fromarray(pl[ix], "RGBA").resize((1024, 1024), 0).save(sys.argv[3])


if __name__ == "__main__":
    main()
