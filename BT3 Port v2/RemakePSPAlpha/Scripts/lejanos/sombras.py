#!/usr/bin/env python3
"""Sombras sencillas en el suelo para los objetos y los árboles de cualquier escenario que aún no las tenga (petición del usuario, 31-12-2026; no son del juego).

    python3 sombras.py <data/stages> <escenario> <salida> [dibujo.png]          -> <salida>/e<NN>/e<NN>_obj.bin

Va detrás de lejanos.py. Los escenarios 5, 9, 29 y 30 ya las tienen todas (export_psp_sombras.py).
- Edificios, rocas y vehículos: la silueta de su modelo vista desde la luz, en un contorno de pocos lados y sin textura.
- Árboles (los que se rompen y los de decoración, e<NN>_arboles.bin): la silueta de su impostor vista desde la luz.
- Rumbo y largo: los de la sombra del peleador en ese escenario (sombra_suelo.rs, CAIDA), y así caen paralelas.

Para que nada se pelee por el mismo píxel con los 16 bits de profundidad de la PSP:
- Cada sombra se recorta contra los triángulos del terreno que tiene debajo y queda en su mismo plano, SUBE por encima; el programa la acerca al ojo lo que
  distingue la profundidad a esa distancia (escenario.rs, SOMBRA_CERCA). Donde todo el suelo es un plano va la figura entera, con menos triángulos.
- No hay sombra bajo la huella de ningún objeto: acercada al ojo, taparía el pie de sus paredes.
- Las de los edificios no se pisan entre sí, y las de los árboles no van donde ya hay una de un edificio: dos seguidas oscurecerían el doble.
Formato: Logic/src/graficos/escenario.rs, SOMBRA. La marca SOM1 en la cabecera evita ponerlas dos veces. Claude para mofazz."""
import math, os, re, struct, sys
import numpy as np

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(AQUI, "..", "extraccion"))
import export_psp_sencillos as s  # noqa: E402
import rapido  # noqa: E402
_a, sys.argv = sys.argv, ["x"]
import export_psp_sombras as es  # noqa: E402
sys.argv = _a

COMPLETOS = (5, 9, 29, 30)
NADA = (14, 16)            # Glacier: placas de hielo a ras del agua; Outer Space: los objetos son la nave que se pisa
CUBRE = .15               # la parte de una sombra que tiene que caer en suelo
MARCA = b"SOM1"
SUBE = 0.07
LLANO = 0.07              # m: con menos desnivel, el trozo entero va en un plano
NEGRO = 128 << 24
NADIE = 63                # número de objeto que ningún escenario usa: la sombra de lo que no se rompe
LARGA = 30.0              # m: una sombra no pasa de aquí (hay rocas de 200 m)
MIN_ALTO = 0.7


def caida(esc):
    t = open(os.path.join(AQUI, "..", "..", "Logic", "src", "graficos", "sombra_suelo.rs"), encoding="utf-8").read()
    v = re.findall(r"\((-?\d+), (\d+)\)", t[t.index("const CAIDA"):t.index("];", t.index("const CAIDA"))])
    return math.radians(int(v[esc][0])), int(v[esc][1]) / 100


def suelo(ruta):
    """Los triángulos del terreno que miran hacia arriba."""
    b = open(ruta, "rb").read()
    nt, nl = struct.unpack_from("<2I", b, 8)
    out = []
    for i in range(nt):
        t = struct.unpack_from("<5fIHHIHHffI", b, 32 + 48 * i)
        if t[6]:
            continue
        for k in range(t[8], t[8] + t[7]):
            l = struct.unpack_from("<BBHIIII5f", b, 32 + 48 * nt + 40 * k)
            if l[0] == 2 and l[5]:
                v = np.frombuffer(b, s.V, l[3], l[4])
                v = v[np.frombuffer(b, "<u2", l[5], l[6])] if l[6] else v
                out.append(v["p"].reshape(-1, 3, 3).astype(float))
    p = np.concatenate(out)
    n, a = s.normales(p)
    return p[(abs(n[:, 1]) > .45) & (a > 1e-3)]


def recorta(pol, tri):
    """El polígono (n, 2 + k) dentro del triángulo (3, 2), que gira en positivo."""
    for i in range(3):
        a, d = tri[i], tri[(i + 1) % 3] - tri[i]
        z = d[0] * (pol[:, 1] - a[1]) - d[1] * (pol[:, 0] - a[0])
        o = []
        for j in range(len(pol)):
            k = (j + 1) % len(pol)
            if z[j] >= 0:
                o.append(pol[j])
            if (z[j] >= 0) != (z[k] >= 0):
                o.append(pol[j] + (pol[k] - pol[j]) * (z[j] / (z[j] - z[k])))
        if len(o) < 3:
            return None
        pol = np.array(o)
    return pol


def area2(p):
    x, y = p[:, 0], p[:, 1]
    return abs((x * np.roll(y, -1) - y * np.roll(x, -1)).sum()) / 2


class Mapa:
    def __init__(self, stages, esc):
        self.ruta = lambda f: os.path.join(stages, "e%02d" % esc, "e%02d_%s.bin" % (esc, f))
        rumbo, self.largo = caida(esc)
        self.E = np.array([math.cos(rumbo), math.sin(rumbo)])
        self.S = suelo(self.ruta("mapa"))
        # todo se compara mirando desde la luz: cada punto, donde su rayo corta el plano y = 0
        self.Q = self.luz(self.S)
        gira = (self.Q[:, 1, 0] - self.Q[:, 0, 0]) * (self.Q[:, 2, 1] - self.Q[:, 0, 1]) - (self.Q[:, 1, 1] - self.Q[:, 0, 1]) * (self.Q[:, 2, 0] - self.Q[:, 0, 0]) < 0
        self.S[gira], self.Q[gira] = self.S[gira][:, ::-1], self.Q[gira][:, ::-1]
        self.lo, self.hi = self.Q.min(1), self.Q.max(1)

    def luz(self, p):
        return p[..., [0, 2]] + p[..., 1:2] * self.largo * self.E

    def altura(self, x, z, y):
        """El suelo en (x, z), por debajo de y + 2."""
        k = np.nonzero((self.S[..., 0].min(1) <= x) & (self.S[..., 0].max(1) >= x) & (self.S[..., 2].min(1) <= z) & (self.S[..., 2].max(1) >= z))[0]
        if not len(k):
            return None
        P = self.S[k]
        _, _, t = rapido.rayos(np.array([[x, y + 2, z]]), np.array([[0, -1.0, 0]]), P[:, 0], P[:, 1] - P[:, 0], P[:, 2] - P[:, 0])
        return y + 2 - t.min() if np.isfinite(t).any() else None

    def tender(self, T, y0, y1):
        """Los triángulos T (n 3 2), vistos desde la luz, sobre el terreno entre las alturas y0 e y1: [(x, y, z)] x 3 y la parte cubierta."""
        lo, hi = T.min((0, 1)), T.max((0, 1))
        k = np.nonzero((self.lo <= hi).all(1) & (self.hi >= lo).all(1) & (self.S[..., 1].min(1) < y1) & (self.S[..., 1].max(1) > y0))[0]
        total = sum(area2(t) for t in T)
        if not len(k) or total <= 0:
            return np.zeros((0, 3, 3)), 0.0
        P, Q = self.S[k], self.Q[k]
        trozos, suyos = [], []
        for t in T:
            c = np.nonzero((Q.min(1) <= t.max(0)).all(1) & (Q.max(1) >= t.min(0)).all(1))[0]
            for i in c:
                r = recorta(np.c_[t, np.zeros((3, 0))], Q[i])
                if r is not None and area2(r) > 0.004:
                    trozos.append((i, r, len(suyos)))
            suyos.append(t)
        if not trozos:
            return np.zeros((0, 3, 3)), 0.0
        # lo que tiene otro suelo encima, mirando desde la luz, no la recibe
        def sube(i, r):
            a, b, c = Q[i]
            m = np.linalg.inv(np.array([b - a, c - a]).T)
            w = (r - a) @ m.T
            return P[i, 0] + w[:, :1] * (P[i, 1] - P[i, 0]) + w[:, 1:] * (P[i, 2] - P[i, 0])
        L = [sube(i, r) for i, r, _ in trozos]
        cen = np.array([x.mean(0) for x in L])
        d = np.array([-self.E[0] * self.largo, 1.0, -self.E[1] * self.largo])
        _, _, t = rapido.rayos(cen + d * 0.05, np.repeat(d[None], len(cen), 0), P[:, 0], P[:, 1] - P[:, 0], P[:, 2] - P[:, 0])
        bien = ~(np.where(np.isfinite(t), t, 1e9).min(1) < y1 - y0 + 5) & (cen[:, 1] < y1) & (cen[:, 1] > y0)
        L, R, W = [x for x, b in zip(L, bien) if b], [r for (_, r, _), b in zip(trozos, bien) if b], [w for (_, _, w), b in zip(trozos, bien) if b]
        if not L:
            return np.zeros((0, 3, 3)), 0.0
        cubre = sum(area2(r) for r in R) / total
        # lo que cae en un plano va entero: primero toda la figura; si no, triángulo a triángulo
        def plano(X, F):
            """Los triángulos F en el plano de los puntos X, o None si no son llanos."""
            m = np.c_[X[:, [0, 2]], np.ones(len(X))]
            co, *_ = np.linalg.lstsq(m, X[:, 1], rcond=None)
            if abs(m @ co - X[:, 1]).max() > LLANO:
                return None
            # y = a x + b z + c, con x, z = q - y L E
            y = (F @ co[:2] + co[2]) / (1 + self.largo * (co[:2] @ self.E))
            xz = F - y[..., None] * self.largo * self.E
            return np.stack([xz[..., 0], y, xz[..., 1]], -1)
        if cubre > .97:
            x = plano(np.concatenate(L), T)
            if x is not None:
                return x, min(cubre, 1)
        def trozo(t, k, hondo):
            """El triángulo t, con lo que tiene debajo (k): entero si es llano, en cuatro si así salen menos, o los trozos del suelo."""
            x = np.concatenate([L[i] for i in k])
            if hondo or sum(area2(R[i]) for i in k) > .97 * area2(t):
                y = plano(x, t[None])
                if y is not None:
                    return [y[0]]
            suelto = [[L[i][0], L[i][j], L[i][j + 1]] for i in k for j in range(1, len(L[i]) - 1)]
            if hondo == 2 or len(suelto) < 5 or not hondo and sum(area2(R[i]) for i in k) <= .97 * area2(t):
                return None if hondo else suelto
            m = [(t[i] + t[(i + 1) % 3]) / 2 for i in range(3)]
            o = []
            for h in ((t[0], m[0], m[2]), (m[0], t[1], m[1]), (m[2], m[1], t[2]), (m[0], m[1], m[2])):
                h = np.array(h)
                # los trozos de suelo que toca
                kk = [i for i in k if recorta(np.c_[R[i][:, :2], np.zeros((len(R[i]), 0))], h) is not None]
                y = trozo(h, kk, hondo + 1) if kk else None
                if y is None:
                    return None if hondo else suelto
                o += y
            return o if len(o) < len(suelto) or hondo else suelto
        o = []
        for w, t in enumerate(T):
            k = [i for i, x in enumerate(W) if x == w]
            if k:
                o += trozo(t, k, 0)
        return np.array(o), min(cubre, 1)


def main():
    stages, esc, salida = sys.argv[1], int(sys.argv[2]), sys.argv[3]
    if esc in COMPLETOS:
        print("e%02d: ya las tiene todas" % esc)
        return
    if esc in NADA:
        print("e%02d: no lleva" % esc)
        return
    M = Mapa(stages, esc)
    d = open(M.ruta("obj"), "rb").read()
    if d[24:28] == MARCA:
        print("e%02d: ya estaban puestas" % esc)
        return
    P, L = s.leer(d)
    paq = [s.Paquete(open(M.ruta(f), "rb").read()) for f in ("mapa_tex", "mapa_tex2") if os.path.exists(M.ruta(f))]
    tex = lambda e: (paq[0].rgba(e, 0) if e < paq[0].n else paq[1].rgba(e - paq[0].n, 0))
    con = {q[6] + i for q in P if q[7] == s.SOMBRA for i in range(32) if q[17] >> i & 1}
    if any(q[6] == NADIE for q in P):
        raise SystemExit("e%02d: el objeto %d existe" % (esc, NADIE))
    solidos, arboles = [], []       # arboles: (objeto, entrada, pie, ancho, alto, vistas, giro)
    for q in P:
        m = s.malla(d, L, q, 2) if q[7] == 0 else None
        if m is None:
            continue
        if q[8] != s.SIN:
            arboles.append((q[6], q[8], np.array(q[9:12]), q[12], q[13], 8 if q[17] & 255 == 8 else 4, (q[17] >> 16) / 65536 * 2 * math.pi if q[17] & 255 == 8 else 0.0))
        elif len(m[0]) > 4:
            solidos.append((q[6], m[0]))
    if os.path.exists(M.ruta("arboles")):
        b = open(M.ruta("arboles"), "rb").read()
        n, _, sil, especies = struct.unpack_from("<4I", b, 8)
        for i in range(n):
            a = struct.unpack_from("<5f2I2H4f", b, 32 + 48 * i)
            arboles.append((NADIE, sil + a[8], np.array(a[:3]), a[3], a[4], 1, 0.0))
    # la rejilla, mirando desde la luz: dónde hay ya sombra o la huella de un objeto
    pts = [M.luz(p) for _, p in solidos] or [np.zeros((1, 2))]
    lo = np.min([p.reshape(-1, 2).min(0) for p in pts], 0) - LARGA - 2
    hi = np.max([p.reshape(-1, 2).max(0) for p in pts], 0) + LARGA + 2
    es.PASO = max(.1, float((hi - lo).max()) / 2600)
    N = tuple(np.ceil((hi - lo) / es.PASO).astype(int) + 4)

    def mancha(t):
        """(esquina, máscara) de unos triángulos en la rejilla común."""
        i0 = np.maximum(np.floor((t.min((0, 1)) - lo) / es.PASO).astype(int) - 3, 0)
        i1 = np.minimum(np.ceil((t.max((0, 1)) - lo) / es.PASO).astype(int) + 4, N)
        if (i1 - i0 < 4).any():
            return None
        o = lo + i0 * es.PASO
        t = t[((t >= o) & (t <= o + (i1 - i0) * es.PASO)).all((1, 2))]
        return (slice(i0[0], i1[0]), slice(i0[1], i1[1])), o, es.rellenar(t, o, tuple(i1 - i0))
    huella, hecho = np.zeros(N, bool), np.zeros(N, bool)
    bases = {}
    for ob, p in solidos:
        c = p.reshape(-1, 3)
        base, alto = c[:, 1].min(), np.ptp(c[:, 1])
        g = [y for y in (M.altura(*c[np.argmin(((c[:, [0, 2]] - w) ** 2).sum(1)), [0, 2]], base + alto * .5) for w in (c[:, [0, 2]].min(0), c[:, [0, 2]].max(0), c[:, [0, 2]].mean(0))) if y is not None]
        base = max(base, min(g)) if g else base
        bases[ob] = base, c[:, 1].max()
        bajo = p[p[..., 1].min(1) < base + max(.4, .12 * alto)].copy()
        bajo[..., 1] = base
        z = mancha(M.luz(bajo)) if len(bajo) else None      # (casi) a la altura del suelo
        if z:
            # las paredes, vistas desde arriba, son una raya: se marcan sus lados y se cierra lo que rodean
            e = M.luz(bajo)
            e = np.concatenate([e[:, i] + (e[:, (i + 1) % 3] - e[:, i]) * u for i in range(3) for u in np.linspace(0, 1, 60)])
            i = np.floor((e - z[1]) / es.PASO).astype(int)
            i = i[((i >= 1) & (i < np.array(z[2].shape) - 1)).all(1)]
            g = z[2].copy()
            for x, y in ((0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)):
                g[i[:, 0] + x, i[:, 1] + y] = True
            huella[z[0]] |= es.tapar(g)
    # las que ya había, para no pisarlas
    for q in P:
        if q[7] == s.SOMBRA:
            for l in L[q[4]:q[4] + q[5]]:
                if l[5]:
                    z = mancha(M.luz(np.frombuffer(d, s.V, l[3], l[4])[np.frombuffer(d, "<u2", l[5], l[6])]["p"].reshape(-1, 3, 3).astype(float)))
                    if z and q[8] == s.SIN:
                        hecho[z[0]] |= z[2]
    nuevas, cubre, planas = [], [], 0        # (objeto, entrada o SIN, triángulos (uv, xyz))
    for ob, p in sorted(solidos, key=lambda x: -np.ptp(x[1][..., 1])):
        base, cima = bases[ob]
        if ob in con or cima - base < MIN_ALTO:
            continue
        x = p.copy()
        x[..., 1] = base + (x[..., 1].clip(base, None) - base) * min(1, LARGA / max(1e-6, (cima - base) * M.largo))
        z = mancha(M.luz(x))
        if z is None:
            continue
        w = es.tapar(z[2]) & ~huella[z[0]] & ~hecho[z[0]]
        es.TOL = float(np.clip(.02 * np.linalg.norm(np.ptp(x.reshape(-1, 3), 0)), .15, .8))
        t, _ = es.malla(w, z[1])
        if not len(t):
            continue
        r, c = M.tender(t, base - 12, base + max(1.5, (cima - base) * .5))
        if len(r) and c > CUBRE:
            hecho[z[0]] |= w
            planas += len(r) == len(t)
            cubre.append(c)
            nuevas.append((ob, s.SIN, np.concatenate([np.zeros(r.shape[:2] + (2,)), r], -1)))
    ocupa = hecho | huella
    copas = []
    for ob, ent, pie, ancho, alto, n, giro in arboles:
        if ob in con:
            continue
        y = M.altura(pie[0], pie[2], pie[1])
        y = pie[1] if y is None or abs(y - pie[1]) > 1.5 else y
        largo = alto * M.largo
        o = M.luz(np.array([pie[0], y, pie[2]]))
        l = np.array([-M.E[1], M.E[0]])
        c = [o + M.E * largo * a + l * ancho / 2 * b for a, b in ((0, -1), (0, 1), (1, 1), (1, -1))]
        t = np.array([[c[0], c[1], c[2]], [c[0], c[2], c[3]]])
        if (t[0, 1, 0] - t[0, 0, 0]) * (t[0, 2, 1] - t[0, 0, 1]) - (t[0, 1, 1] - t[0, 0, 1]) * (t[0, 2, 0] - t[0, 0, 0]) < 0:
            t = t[:, ::-1]
        z = mancha(t)
        if z is not None and z[2].any() and (ocupa[z[0]] & z[2]).sum() > .03 * z[2].sum():
            es.TOL = .2
            t, _ = es.malla(z[2] & ~ocupa[z[0]], z[1])
            if not len(t):
                continue
        r, k = M.tender(t, y - 8, y + max(1.5, alto * .4))
        if not len(r) or k < CUBRE:
            continue
        cubre.append(k)
        # la vista del impostor desde la luz, que está en -E (como export_psp_sombras.arbol)
        q = M.luz(r) - o
        u, v = .5 + (q @ np.array([-M.E[1], M.E[0]])) / ancho, 1 - (q @ M.E) / largo
        m = .5 / 64
        u, v = u.clip(m, 1 - m), v.clip(m, 1 - m)
        if n > 1:
            j = int(round((math.atan2(-M.E[0], -M.E[1]) - giro) / (2 * math.pi / n))) % n
            cols = 4 if n == 8 else 2
            u, v = (u + j % cols) / cols, (v + j // cols) / 4
        copas.append((ob, ent, np.concatenate([u[..., None], v[..., None], r], -1)))
    # los de decoración, los vecinos juntos en una parte
    sueltos = [c for c in copas if c[0] == NADIE]
    nuevas += [c for c in copas if c[0] != NADIE]
    while sueltos:
        a = sueltos.pop(0)
        g, cen = [a[2]], a[2][..., [2, 4]].mean((0, 1))
        for c in list(sueltos):
            if c[1] == a[1] and np.linalg.norm(c[2][..., [2, 4]].mean((0, 1)) - cen) < 14 and len(g) < 6:
                g.append(c[2])
                sueltos = [x for x in sueltos if x is not c]
        nuevas.append((NADIE, a[1], np.concatenate(g)))
    nuevas.sort(key=lambda x: (x[1] != s.SIN, x[1]))       # las de la misma textura, seguidas
    if len(P) + len(nuevas) > s.MAX_PARTES:
        raise SystemExit("e%02d: %d partes: no caben" % (esc, len(P) + len(nuevas)))
    # ---- al final del archivo, con los desplazamientos corridos
    np_, nl, K = len(P), len(L), len(nuevas)
    ini = 32 + np_ * 64 + nl * 40
    of0 = min([o for l in L for o in (l[4], l[6])] + [len(d)])
    nof = (32 + (np_ + K) * 64 + (nl + K) * 40 + 15) // 16 * 16
    tab, lo_, cu = bytearray(d[32:32 + np_ * 64]), bytearray(d[32 + np_ * 64:ini]), bytearray(s.a16(d[of0:]))
    for k, l in enumerate(L):
        struct.pack_into("<I", lo_, k * 40 + 8, l[4] + nof - of0)
        struct.pack_into("<I", lo_, k * 40 + 16, l[6] + nof - of0)
    tris, relleno = 0, s.SIN
    for i, (ob, ent, t) in enumerate(nuevas):
        t = t.copy()
        t[..., 3] += SUBE
        g = np.cross(t[:, 1, 2:] - t[:, 0, 2:], t[:, 2, 2:] - t[:, 0, 2:])[:, 1] < 0
        t[g] = t[g][:, ::-1]
        v = np.zeros(len(t) * 3, s.V)
        v["uv"], v["p"] = t[..., :2].reshape(-1, 2), t[..., 2:].reshape(-1, 3)
        v["c"][:, 3] = NEGRO >> 24
        u, ix = np.unique(v, return_inverse=True)
        ov = nof + len(cu)
        cu += s.a16(u.tobytes())
        oi = nof + len(cu)
        cu += s.a16(ix.ravel().astype("<u2").tobytes())
        c, r = s.esfera(v["p"].astype(float))
        lado = float(np.linalg.norm(t[..., 2:] - np.roll(t[..., 2:], 1, 1), axis=-1).max())
        lo_ += struct.pack("<BBHIIIIf4f", 2, ent if ent != s.SIN else L[0][1], 0, len(u), ov, len(v), oi, lado, *c, r)
        tab += struct.pack("<4fI4H5f4I", *c, r, nl + i, 1, ob, s.SOMBRA, ent, 0, 0, 0, 0, 0, 0xFF808080, 0, 0, 1)
        tris += len(t)
    b = d[:8] + struct.pack("<2I", np_ + K, nl + K) + d[16:24] + MARCA + d[28:32] + bytes(tab) + bytes(lo_)
    b += bytes(nof - len(b)) + bytes(cu)
    sal = os.path.join(salida, "e%02d" % esc)
    os.makedirs(sal, exist_ok=True)
    open(os.path.join(sal, "e%02d_obj.bin" % esc), "wb").write(b)
    ed = sum(x[1] == s.SIN for x in nuevas)
    print("e%02d: %d sombras de objetos (%d en suelo plano) y %d de árboles en %d partes, %d triángulos (el que más, %d); cubren %d %% (la que menos, %d %%); %+.0f KB" % (
        esc, ed, planas, len(copas), K - ed, tris, max([len(x[2]) for x in nuevas] or [0]), 100 * np.mean(cubre or [0]), 100 * min(cubre or [0]), (len(b) - len(d)) / 1024))
    if len(sys.argv) > 4:
        from PIL import Image, ImageDraw
        z = 1400 / float((hi - lo).max())
        im = Image.new("RGB", (1400, 1400), (225, 225, 225))
        dr = ImageDraw.Draw(im, "RGBA")
        f = lambda a: [((x - lo[0]) * z, (y - lo[1]) * z) for x, y in a]
        for _, p in solidos:
            for t in p[..., [0, 2]]:
                dr.polygon(f(t), fill=(210, 140, 90, 90))
        for ob, ent, t in nuevas:
            im_ = None if ent == s.SIN else tex(ent)
            for q in t:
                dr.polygon(f(q[:, [2, 4]]), fill=(20, 20, 60, 120) if im_ is None else (20, 110, 20, 90), outline=(0, 0, 0, 160))
        im.save(sys.argv[4])


if __name__ == "__main__":
    main()
