#!/usr/bin/env python3
"""Sombras sencillas en el suelo de los objetos rompibles de Kami's Lookout (5) y City Ruins (9, 29, 30), al final de e<NN>_obj.bin (no son del juego: las
suyas van en las capas mezcladas, que el port no carga con «Transparentes: No»).

    python3 export_psp_sombras.py <carpeta de assets> [escenario = 5] [dibujo.png]

Va detrás de export_psp_impostores.py, export_psp_arboles_giro.py y export_psp_mecidos.py. La dirección y el largo son los de las sombras del juego, medidos en sus
texturas. Cada parte lleva `rota` = 3 (Logic/src/graficos/escenario.rs, SOMBRA) y estos lotes: 0, todo junto, para verlo de lejos sin nada roto; 1 + j, el
trozo j (impostor.rs `trozo`); con un solo lote, es el de su objeto. Última palabra: sus objetos, con el bit 0 para el primero.
- Edificios: la silueta de su modelo sencillo aplastado sobre el suelo, en un contorno de pocos lados. Sin textura.
- Palmeras (`rota` 4, export_psp_mecidos.py): su sombra del juego tal cual, con su textura. Quieta, como en el juego.
- Árboles: los polígonos de su sombra del juego (ya cortados entre el jardín y el suelo) con la silueta de su impostor vista desde la luz.
- City Ruins: cada objeto, su parte. Los árboles están en suelo llano y llevan un rectángulo; donde el suelo no es llano, los polígonos del juego.
"""
import math, os, struct, sys
import numpy as np

# por escenario: hacia dónde caen, de x a z, metros de sombra por metro de alto y lo oscuras que son (0..255), medido en las del juego
LUCES = {5: (-17.0, 0.68, 128), 9: (110.0, 0.81, 152), 29: (110.0, 0.81, 128), 30: (110.0, 0.81, 152)}
ESC = int(sys.argv[2]) if len(sys.argv) > 2 else 5
RUMBO, LARGO, OSCURO = LUCES[ESC]
RUMBO, NEGRO = math.radians(RUMBO), OSCURO << 24
SUBE = 0.02
PASO, TOL = 0.05, 0.12                      # rejilla de la silueta y lo que se aparta el contorno (m)
E = np.array([math.cos(RUMBO), math.sin(RUMBO)])
SOMBRA, LEJOS, MECIDO = 3, 2, 4
V = np.dtype([("uv", "<f4", 2), ("c", "<u4"), ("p", "<f4", 3)])
a16 = lambda b: b + b"\0" * (-len(b) % 16)


def rellenar(tris, o, n):
    """Triángulos (en metros) en la rejilla."""
    m = np.zeros(n, bool)
    for t in (tris - o) / PASO:
        ar = (t[1, 0] - t[0, 0]) * (t[2, 1] - t[0, 1]) - (t[1, 1] - t[0, 1]) * (t[2, 0] - t[0, 0])
        if abs(ar) < 1e-6:
            continue
        i0, i1 = np.floor(t.min(0)).astype(int), np.ceil(t.max(0)).astype(int) + 1
        x, y = np.meshgrid(np.arange(i0[0], i1[0]) + 0.5, np.arange(i0[1], i1[1]) + 0.5, indexing="ij")
        d = [((t[(k + 1) % 3, 0] - t[k, 0]) * (y - t[k, 1]) - (t[(k + 1) % 3, 1] - t[k, 1]) * (x - t[k, 0])) / ar >= -1e-6 for k in range(3)]
        m[i0[0]:i1[0], i0[1]:i1[1]] |= d[0] & d[1] & d[2]
    return m


def tapar(m):
    """Sin agujeros: lo que no se alcanza desde fuera."""
    f = np.zeros(m.shape, bool)
    f[0], f[-1], f[:, 0], f[:, -1] = True, True, True, True
    f &= ~m
    while True:
        g = f.copy()
        for eje in (0, 1):
            for s in (1, -1):
                for _ in range(8):
                    g |= np.roll(g, s, eje) & ~m
        if (g == f).all():
            return ~f
        f = g


def contornos(m):
    """Los bordes exteriores de cada mancha, en esquinas de la rejilla."""
    q = np.pad(m, 1)
    llenos, q, sig = np.argwhere(q).tolist(), q.tolist(), {}
    for i, j in llenos:
        for (di, dj), a, b in (((0, -1), (0, 0), (1, 0)), ((1, 0), (1, 0), (1, 1)), ((0, 1), (1, 1), (0, 1)), ((-1, 0), (0, 1), (0, 0))):
            if not q[i + di][j + dj]:
                sig.setdefault((i + a[0], j + a[1]), []).append((i + b[0], j + b[1]))
    sal = []
    while sig:
        ini = next(iter(sig))
        c, p, d = [ini], ini, None
        while True:
            op = sig[p]
            # donde se tocan dos esquinas, la que gira hacia dentro: no junta dos manchas
            k = 0 if len(op) == 1 or d is None else max(range(len(op)), key=lambda k: d[0] * (op[k][1] - p[1]) - d[1] * (op[k][0] - p[0]))
            s = op.pop(k)
            if not op:
                del sig[p]
            d, p = (s[0] - p[0], s[1] - p[1]), s
            if p == ini:
                break
            c.append(p)
        c = np.array(c, float) - 1
        if cruz(c) > 0:
            sal.append(c)
    return sal


def cruz(c):
    n = np.roll(c, -1, 0)
    return (c[:, 0] * n[:, 1] - c[:, 1] * n[:, 0]).sum() / 2


def simplificar(c, tol):
    def dp(a):
        if len(a) < 3:
            return a
        d = a[-1] - a[0]
        l = np.hypot(*d)
        e = np.abs(d[0] * (a[:, 1] - a[0, 1]) - d[1] * (a[:, 0] - a[0, 0])) / l if l > 1e-9 else np.hypot(*(a - a[0]).T)
        k = int(e.argmax())
        return np.array([a[0], a[-1]]) if e[k] <= tol else np.concatenate([dp(a[:k + 1])[:-1], dp(a[k:])])
    k = int(np.hypot(*(c - c[0]).T).argmax())
    return np.concatenate([dp(c[:k + 1])[:-1], dp(np.concatenate([c[k:], c[:1]]))[:-1]])


def orejas(c):
    """Un polígono sin agujeros, en triángulos."""
    k, t = list(range(len(c))), []
    z = lambda a, b, d: (b[0] - a[0]) * (d[1] - a[1]) - (b[1] - a[1]) * (d[0] - a[0])
    while len(k) > 3:
        mejor = None
        for i in range(len(k)):
            a, b, d = k[i - 1], k[i], k[(i + 1) % len(k)]
            s = z(c[a], c[b], c[d])
            if s <= 1e-9 or any(z(c[a], c[b], c[q]) >= 0 and z(c[b], c[d], c[q]) >= 0 and z(c[d], c[a], c[q]) >= 0 for q in k if q not in (a, b, d)):
                continue
            l = np.hypot(*(c[a] - c[d]))
            if mejor is None or l < mejor[0]:
                mejor = (l, i)
        i = mejor[1] if mejor else min(range(len(k)), key=lambda i: abs(z(c[k[i - 1]], c[k[i]], c[k[(i + 1) % len(k)]])))
        if mejor:
            t.append((k[i - 1], k[i], k[(i + 1) % len(k)]))
        del k[i]
    return np.array(t + [tuple(k)])


def malla(m, o):
    """Los triángulos (x, z) de una silueta y lo que se parecen a ella."""
    t = []
    for c in contornos(m):
        if cruz(c) * PASO ** 2 < 0.3:
            continue
        s = simplificar(c, TOL / PASO)
        if len(s) >= 3 and cruz(s) > 0:
            t.append(s[orejas(s)])
    if not t:
        return np.zeros((0, 3, 2)), 1.0
    t = np.concatenate(t) * PASO + o
    r = rellenar(t, o, m.shape)
    return t, (r & m).sum() / max((r | m).sum(), 1)


def edificio(p, s):
    """Los 8 lotes de un modelo sencillo: `p` sus triángulos, `s` el trozo (1..7) de cada uno."""
    q = p[..., [0, 2]] + p[..., 1:2] * LARGO * E
    o = q.min((0, 1)) - 4 * PASO
    n = tuple(np.ceil((q.max((0, 1)) - o) / PASO).astype(int) + 4)
    m = {g: rellenar(q[s == g], o, n) for g in range(1, 8)}
    juntos, hecho, sal = [], np.zeros(n, bool), {}
    for g in (5, 1, 2, 3, 4):   # lo que no se rompe, el objeto principal y los demás: cada trozo, sin lo que ya tapan los anteriores
        a = tapar(hecho | m[g])
        sal[g], hecho = malla(a & ~hecho, o), a
    sal[6] = malla(tapar(m[5] | m[6]) & ~tapar(m[5]), o)   # el interior que queda; el que cae va siempre dentro del objeto principal
    sal[7] = (np.zeros((0, 3, 2)), 1.0)
    todo = malla(hecho, o)
    return [x[0] for x in [todo] + [sal[g] for g in range(1, 8)]], todo[1]


def recortar(pol, eje, lim, signo):
    s = []
    for a, b in zip(pol, np.roll(pol, -1, 0)):
        da, db = signo * (a[eje] - lim), signo * (b[eje] - lim)
        if da >= 0:
            s.append(a)
        if (da >= 0) != (db >= 0):
            s.append(a + (b - a) * da / (da - db))
    return np.array(s)


def cuadro(q, lotes, vert):
    """El rectángulo del suelo que cubre la silueta de un árbol, a la altura de su sombra del juego."""
    y = np.concatenate([vert(l)["p"].reshape(-1, 3) for l in range(q[4], q[4] + q[5]) if lotes[l][0] == 5])[:, 1].max()
    c = [np.array([q[9] + E[0] * a * q[13] * LARGO - E[1] * b * q[12] / 2, y, q[11] + E[1] * a * q[13] * LARGO + E[0] * b * q[12] / 2]) for a, b in ((0, -1), (0, 1), (1, 1), (1, -1))]
    return [np.array([c[0], c[1], c[2]]), np.array([c[0], c[2], c[3]])]


def arbol(d, q, lotes, vert, suelo=None):
    """Triángulos (uv, xyz) de la sombra de un árbol y qué parte de su silueta cabe."""
    pie, ancho, alto = np.array(q[9:12]), q[12], q[13]
    giro = (q[17] >> 16) / 65536 * 2 * math.pi
    # la luz mira hacia E: su ojo está en -E
    j = int(round((math.atan2(-E[0], -E[1]) - giro) / (math.pi / 4))) % 8
    M = 0.5 / 64
    sal, area = [], 0.0
    for ts in [suelo] if suelo else [vert(l)["p"].astype(float) for l in range(q[4], q[4] + q[5]) if lotes[l][0] == 5]:
        for t in ts:
            r = t - pie
            # u: a la derecha de quien mira desde la luz (impostor.rs `esquinas`); v: el alto que da sombra en ese punto
            u = 0.5 + (r[:, 0] * -E[1] + r[:, 2] * E[0]) / ancho
            v = 1 - ((r[:, 0] * E[0] + r[:, 2] * E[1]) / LARGO + r[:, 1]) / alto
            p = np.c_[u, v, t]
            for eje, lim, s in ((0, M, 1), (0, 1 - M, -1), (1, M, 1), (1, 1 - M, -1)):
                p = recortar(p, eje, lim, s) if len(p) else p
            for k in range(1, len(p) - 1):
                x = p[[0, k, k + 1]]
                ar = abs((x[1, 0] - x[0, 0]) * (x[2, 1] - x[0, 1]) - (x[1, 1] - x[0, 1]) * (x[2, 0] - x[0, 0])) / 2
                if ar > 1e-6:
                    area += ar
                    x[:, 0], x[:, 1] = (x[:, 0] + j % 4) / 4, (x[:, 1] + j // 4) / 4
                    sal.append(x)
    return np.array(sal).reshape(-1, 3, 5), area


def main():
    if len(sys.argv) not in (2, 3, 4):
        raise SystemExit(__doc__)
    ruta = os.path.join(sys.argv[1], "e%02d_obj.bin" % ESC)
    d = open(ruta, "rb").read()
    np_, nl = struct.unpack_from("<2I", d, 8)
    P = [struct.unpack_from("<4fI4H5f4I", d, 32 + k * 64) for k in range(np_)]
    lotes = [struct.unpack_from("<BBHIIIIf4f", d, 32 + np_ * 64 + k * 40) for k in range(nl)]
    if any(q[7] == SOMBRA for q in P):
        print("sombras: ya estaban puestas")
        return
    if not any(q[7] == LEJOS for q in P):
        print("sombras: sin impostores 3D no hay de dónde sacarlas")
        return
    vert = lambda l: np.frombuffer(d, V, lotes[l][3], lotes[l][4])[np.frombuffer(d, "<u2", lotes[l][5], lotes[l][6])].reshape(-1, 3)
    # (primer objeto, objetos, entrada o 0xffff, lotes de triángulos (uv, xyz))
    nuevas, ig, areas = [], [], []
    for q in (q for q in P if q[7] == LEJOS and q[5] == 1):
        # City Ruins: un objeto
        e = next(x for x in P if x[6] == q[6] and x[7] == 0)
        v = np.concatenate([vert(l) for l in range(e[4], e[4] + e[5]) if lotes[l][0] == 5])
        y = v["p"][..., 1]
        if y.max() - y.min() > 0.15:
            t = np.concatenate([v["uv"].astype(float), v["p"].astype(float)], -1)
            t[..., 3] += SUBE
            ent = next(lotes[l][1] for l in range(e[4], e[4] + e[5]) if lotes[l][0] == 5)
            nuevas.append((q[6], 1, ent, ent, [t], v["c"] & 0xFF000000))
            continue
        t3 = vert(q[4])["p"].astype(float)
        t3[..., 1] -= y.max()
        o = (t3[..., [0, 2]] + t3[..., 1:2] * LARGO * E).min((0, 1)) - 4 * PASO
        n = tuple(np.ceil(((t3[..., [0, 2]] + t3[..., 1:2] * LARGO * E).max((0, 1)) - o) / PASO).astype(int) + 4)
        t, parecido = malla(tapar(rellenar(t3[..., [0, 2]] + t3[..., 1:2] * LARGO * E, o, n)), o)
        ig.append(parecido)
        nuevas.append((q[6], 1, 0xFFFF, lotes[q[4]][1], [np.concatenate([np.zeros(t.shape[:2] + (2,)), t[..., :1], np.full(t.shape[:2] + (1,), y.max() + SUBE), t[..., 1:]], -1)]))
    for q in (q for q in P if q[7] == LEJOS and q[5] > 1):
        L = [vert(l)["p"].astype(float) for l in range(q[4], q[4] + q[5])]
        ts, parecido = edificio(np.concatenate(L), np.repeat(np.arange(1, 8), [len(x) for x in L]))
        ig.append(parecido)
        ts = [np.concatenate([np.zeros(t.shape[:2] + (2,)), t[..., :1], np.full(t.shape[:2] + (1,), SUBE), t[..., 1:]], -1) for t in ts]
        nuevas.append((q[6], q[17] >> q[6], 0xFFFF, lotes[q[4]][1], ts))
    arb = sorted((q for q in P if q[7] == 0 and q[8] != 0xFFFF and q[17] & 0xFF == 8), key=lambda q: q[6])
    grupo = []
    for i, q in enumerate(arb):
        t, a = arbol(d, q, lotes, vert, cuadro(q, lotes, vert) if ESC != 5 else None)
        t[..., 3] += SUBE
        areas.append(a)
        grupo.append(t)
        sig = arb[i + 1] if i + 1 < len(arb) else None
        if len(grupo) == 4 or sig is None or sig[6] != q[6] + 1 or math.dist(sig[9:12], q[9:12]) > 12:
            o = q[6] + 1 - len(grupo)
            nuevas.append((o, (1 << len(grupo)) - 1, q[8], q[8], [np.concatenate(grupo)] + grupo if ESC == 5 or len(grupo) > 1 else grupo))
            grupo = []
    # la textura ya trae la mitad de oscuro
    pal = []
    for q in sorted((q for q in P if q[7] == MECIDO), key=lambda q: q[6]):
        e = next(q_ for q_ in P if q_[6] == q[6] and q_[7] == 0)
        ls = [l for l in range(e[4], e[4] + e[5]) if lotes[l][0] == 5]
        v = np.concatenate([vert(l) for l in ls])
        t = np.concatenate([v["uv"].astype(float), v["p"].astype(float)], -1)
        t[..., 3] += SUBE
        pal.append((q[6], lotes[ls[0]][1], t))
    for k in range(0, len(pal), 4):
        g = pal[k:k + 4]
        if [x[0] for x in g] != list(range(g[0][0], g[0][0] + len(g))) or len({x[1] for x in g}) != 1:
            raise SystemExit("sombras: palmeras")
        nuevas.append((g[0][0], (1 << len(g)) - 1, g[0][1], g[0][1], [np.concatenate([x[2] for x in g])] + [x[2] for x in g], 0xFF000000))
    # ---- al final del archivo, con los desplazamientos corridos
    N, NL = len(nuevas), sum(len(x[4]) for x in nuevas)
    ini = 32 + np_ * 64 + nl * 40
    of0 = min(l[4] for l in lotes)
    nof = (32 + (np_ + N) * 64 + (nl + NL) * 40 + 15) // 16 * 16
    tab, lo, cu = bytearray(d[32:32 + np_ * 64]), bytearray(d[32 + np_ * 64:ini]), bytearray(a16(d[of0:]))
    for k, l in enumerate(lotes):
        struct.pack_into("<I", lo, k * 40 + 8, l[4] + nof - of0)
        struct.pack_into("<I", lo, k * 40 + 16, l[6] + nof - of0)
    tri, k = [0, 0], nl
    esfera = lambda p: ((p.min(0) + p.max(0)) / 2, float(np.linalg.norm(p - (p.min(0) + p.max(0)) / 2, axis=1).max()))
    for ob, mas, imp, ent, ts, *negro in nuevas:
        c, r = esfera(ts[0][..., 2:].reshape(-1, 3))
        tab += struct.pack("<4fI4H5f4I", *c, r + 0.01, k, len(ts), ob, SOMBRA, imp, 0, 0, 0, 0, 0, 0xFF808080, 0, 0, mas)
        for z, t in enumerate(ts):
            # todos del mismo lado: hacia arriba
            n = np.cross(t[:, 1, 2:] - t[:, 0, 2:], t[:, 2, 2:] - t[:, 0, 2:])[:, 1] < 0
            t[n] = t[n][:, ::-1]
            neg = negro[0] if negro else NEGRO
            if isinstance(neg, np.ndarray):
                neg = neg.copy()
                neg[n] = neg[n][:, ::-1]
                neg = neg.reshape(-1)
            v = np.zeros(len(t) * 3, V)
            v["uv"], v["c"], v["p"] = t[..., :2].reshape(-1, 2), neg, t[..., 2:].reshape(-1, 3)
            u, ix = np.unique(v, return_inverse=True)
            ov = nof + len(cu)
            cu += a16(u.tobytes())
            oi = nof + len(cu)
            cu += a16(ix.ravel().astype("<u2").tobytes())
            cc, rr = esfera(v["p"].astype(float)) if len(v) else (np.zeros(3), 0.0)
            lado = float(np.linalg.norm(t[..., 2:] - np.roll(t[..., 2:], 1, 1), axis=-1).max()) if len(t) else 0.0
            lo += struct.pack("<BBHIIIIf4f", 2, ent, 0, len(u), ov if len(u) else nof, len(ix.ravel()), oi if len(u) else nof, lado, *cc, rr + 0.01)
            tri[min(z, 1)] += len(t)
        k += len(ts)
    b = d[:8] + struct.pack("<2I", np_ + N, nl + NL) + d[16:32] + bytes(tab) + bytes(lo)
    b += bytes(nof - len(b)) + bytes(cu)
    os.remove(ruta)   # puede ser un enlace duro a otra copia
    open(ruta, "wb").write(b)
    print("sombras: %d partes, %d triángulos (%d en trozos sueltos), edificios parecidos al %d %%, árboles caben al %d %%, malla %+.1f KB" % (
        N, tri[0], tri[1], round(100 * min(ig)), round(100 * min(areas)), (len(b) - len(d)) / 1024))
    if len(sys.argv) == 4:
        from PIL import Image, ImageDraw
        im = Image.new("RGB", (2400, 1300), (225, 225, 225))
        dr = ImageDraw.Draw(im)
        for m in (0, 1):
            for x in nuevas:
                for z, t in enumerate(x[4][:1] if m == 0 else x[4][1:]):
                    for q in t:
                        dr.polygon([(600 + 1200 * m + a[2] * 11, 650 + (a[4] + 5) * 11) for a in q], fill=(130, 130, 150) if m == 0 else
                                   [(200, 90, 90), (90, 170, 90), (90, 90, 200), (200, 170, 60), (90, 180, 190), (180, 80, 180), (0, 0, 0)][z], outline=(40, 40, 40))
        im.save(sys.argv[3])


if __name__ == "__main__":
    main()
