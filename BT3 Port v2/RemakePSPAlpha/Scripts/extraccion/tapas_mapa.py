#!/usr/bin/env python3
"""Tapas del suelo bajo los objetos rompibles (no son del juego; lo usa export_psp_mapa.py).

El terreno del juego no tiene suelo debajo de muchos objetos: el modelo entero, o el roto con su cráter, tapa el agujero.
Un impostor (objetos_mapa.py) es un rectángulo vertical y desde arriba se vería el cielo. Aquí se busca el borde de cada
agujero y se rellena; el port dibuja la tapa solo mientras el objeto se ve como impostor (escenario.rs).

- Bordes: lados del terreno (grupo 2) que solo usa un triángulo, encadenados en vueltas cerradas. Un lado partido por
  vértices intermedios (unión en T) se parte antes igual por los dos lados. Un borde abierto por un hueco pequeño (MAX_HUECO)
  se cierra.
- Agujero de un objeto: vuelta que por dentro no tiene terreno y sí el objeto entero (muestras en una rejilla).
- Relleno: triángulos por orejas en (x, z) con los vértices del borde, así no quedan grietas. Color: el de cada vértice del borde.
  Textura: la que más borde ocupa, prolongada desde su triángulo mayor (s y t lineales en x, z).
- Donde el agujero no tiene un borde propio (Dying Namek: se une a las grietas del suelo), la tapa es la versión rota del objeto,
  que en el juego es la que lo llena.
"""
import math

import numpy as np

import rapido

MUESTRAS = 24         # muestras por lado de la caja del agujero
MIN_AREA = 100.0      # 1 m² (unidades del juego al cuadrado)
MAX_HUECO = 60.0      # 6 m
MIN_RESTO = 500.0     # 5 m² sin tapar bajo un objeto: con su versión rota
MIN_CUBRE = 0.03      # parte del agujero que tiene que tapar un objeto para llevar la tapa


def _k(v):
    return (round(v[0], 1), round(v[1], 1), round(v[2], 1))


def _area2(p):
    return sum(p[i - 1][0] * p[i][1] - p[i][0] * p[i - 1][1] for i in range(len(p)))


def bordes(tris):
    """[(vértice a, vértice b, número de triángulo)] de los lados sin pareja, con las uniones en T resueltas."""
    # rounding a vertex is the slow part and each one comes up many times: done once per position
    hechas = {}

    def k_de(v):
        p = (v[0], v[1], v[2])
        r = hechas.get(p)
        if r is None:
            r = hechas[p] = _k(v)
        return r
    usos = {}
    for n, tr in enumerate(tris):
        ks = [k_de(v) for v in tr]
        for i in range(3):
            j = (i + 1) % 3
            a, b = ks[i], ks[j]
            if a != b:
                usos.setdefault((a, b) if a < b else (b, a), []).append((tr[i], tr[j], n))
    sueltos = [u[0] for u in usos.values() if len(u) == 1]
    celda = 100.0
    puntos = {}
    for a, b, _ in sueltos:
        for v in (a, b):
            puntos.setdefault((int(v[0] // celda), int(v[2] // celda)), {})[k_de(v)] = v
    partidos = {}
    for a, b, n in sueltos:
        a0, a1, a2 = a[0], a[1], a[2]
        d0, d1, d2 = b[0] - a0, b[1] - a1, b[2] - a2
        l2 = d0 * d0 + d1 * d1 + d2 * d2
        ka, kb = k_de(a), k_de(b)
        dentro = []
        for cx in range(int(min(a0, b[0]) // celda), int(max(a0, b[0]) // celda) + 1):
            for cz in range(int(min(a2, b[2]) // celda), int(max(a2, b[2]) // celda) + 1):
                for kv, v in puntos.get((cx, cz), {}).items():
                    if kv == ka or kv == kb:
                        continue
                    v0, v1, v2 = v[0], v[1], v[2]
                    t = ((v0 - a0) * d0 + (v1 - a1) * d1 + (v2 - a2) * d2) / l2
                    if 0.0 < t < 1.0 and (a0 + d0 * t - v0) ** 2 + (a1 + d1 * t - v1) ** 2 + (a2 + d2 * t - v2) ** 2 < 0.25:
                        dentro.append((t, kv, v))
        vs = [a] + [v for _, _, v in sorted(dentro, key=lambda x: (x[0], x[1]))] + [b]
        for p, q in zip(vs, vs[1:]):
            kp, kq = k_de(p), k_de(q)
            if kp != kq:
                partidos.setdefault((min(kp, kq), max(kp, kq)), []).append((p, q, n))
    return cerrar([u[0] for u in partidos.values() if len(u) % 2 == 1])


def cerrar(lados):
    """Une de dos en dos los extremos sueltos (vértices con un número impar de lados) a menos de MAX_HUECO."""
    n = {}
    for a, b, t in lados:
        for v in (a, b):
            c = n.setdefault(_k(v), [0, v, t])
            c[0] += 1
    imp = [n[k] for k in sorted(n) if n[k][0] & 1]
    pares = sorted((math.dist(p[1][:3], q[1][:3]), i, j) for i, p in enumerate(imp) for j, q in enumerate(imp[:i]))
    hechos, out = set(), list(lados)
    for d, i, j in pares:
        if d <= MAX_HUECO and i not in hechos and j not in hechos:
            hechos |= {i, j}
            out.append((imp[i][1], imp[j][1], imp[i][2]))
    return out


def vueltas(lados):
    """Vueltas cerradas: [[(vértice, triángulo del lado que sale de él)]]. En un vértice con varias salidas se toma la que más
    gira hacia un lado, así cada agujero sale por separado."""
    vec = {}
    for n, (a, b, t) in enumerate(lados):
        vec.setdefault(_k(a), []).append((n, b))
        vec.setdefault(_k(b), []).append((n, a))
    usado, out = set(), []
    for n0, (a, b, t) in enumerate(lados):
        for ini, sig in ((a, b), (b, a)):
            if (n0, _k(ini)) in usado:
                continue
            vuelta, act, prox, n = [], ini, sig, n0
            while (n, _k(act)) not in usado:
                usado.add((n, _k(act)))
                vuelta.append((act, lados[n][2]))
                d0 = math.atan2(prox[2] - act[2], prox[0] - act[0])
                mejor = None
                for m, w in vec[_k(prox)]:
                    if m == n:
                        continue
                    g = (math.atan2(w[2] - prox[2], w[0] - prox[0]) - d0 + math.pi) % (2 * math.pi)
                    if mejor is None or g > mejor[0]:
                        mejor = (g, m, w)
                if mejor is None:
                    vuelta = []
                    break
                act, (_, n, prox) = prox, mejor
            if len(vuelta) >= 3 and _k(act) == _k(ini):
                out += simples(vuelta)
    return out


def simples(vuelta):
    """Parte una vuelta que pasa dos veces por el mismo vértice (agujeros que se tocan en una esquina) en vueltas simples."""
    out, pila, sitio = [], [], {}
    for v in vuelta:
        k = _k(v[0])
        if k in sitio:
            i = sitio[k]
            if len(pila) - i >= 3:
                out.append(pila[i:])
            for w in pila[i:]:
                del sitio[_k(w[0])]
            del pila[i:]
        sitio[k] = len(pila)
        pila.append(v)
    return out + ([pila] if len(pila) >= 3 else [])


def dentro(poli, x, z):
    """¿(x, z) (numpy) dentro del polígono [(x, z)]?"""
    r = np.zeros(x.shape, bool)
    for i in range(len(poli)):
        (x0, z0), (x1, z1) = poli[i - 1], poli[i]
        if z0 != z1:
            r ^= ((z0 > z) != (z1 > z)) & (x < (x1 - x0) * (z - z0) / (z1 - z0) + x0)
    return r


_planos = {}       # id of a triangle list -> (the list, its length, its (x, z) as one array): the terrain is asked about hundreds of times


def _plano(tris):
    g = _planos.get(id(tris))
    if g is None or g[0] is not tris or g[1] != len(tris):
        if len(_planos) > 8:
            _planos.clear()
        g = _planos[id(tris)] = (tris, len(tris), np.array([(v[0], v[2]) for t in tris for v in t], np.float64))
    return g[2]


def cubre(tris, x, z):
    """¿Qué puntos (x, z) quedan bajo algún triángulo visto desde arriba?"""
    r = np.zeros(x.shape, bool)
    lo_x, hi_x, lo_z, hi_z = x.min(), x.max(), z.min(), z.max()
    c = rapido.lib()
    if c and x.dtype == z.dtype == np.float64:
        t = _plano(tris)
        px, pz, sal = np.ascontiguousarray(x), np.ascontiguousarray(z), np.zeros(x.size, np.uint8)
        c.cubre(t.ctypes.data, len(tris), px.ctypes.data, pz.ctypes.data, x.size, lo_x, hi_x, lo_z, hi_z, sal.ctypes.data)
        return sal.reshape(x.shape).astype(bool)
    for t in tris:
        (ax, az), (bx, bz), (cx, cz) = ((v[0], v[2]) for v in t)
        if max(ax, bx, cx) < lo_x or min(ax, bx, cx) > hi_x or max(az, bz, cz) < lo_z or min(az, bz, cz) > hi_z:
            continue
        ar = (bx - ax) * (cz - az) - (bz - az) * (cx - ax)
        if abs(ar) < 1e-6:
            continue
        wa = ((bx - x) * (cz - z) - (bz - z) * (cx - x)) / ar
        wb = ((cx - x) * (az - z) - (cz - z) * (ax - x)) / ar
        r |= (wa >= -1e-9) & (wb >= -1e-9) & (1.0 - wa - wb >= -1e-9)
    return r


def orejas(p):
    """Triángulos (índices) de un polígono simple [(x, z)], de área positiva."""
    ix = list(range(len(p)))
    out = []

    def cruz(a, b, c):
        return (p[b][0] - p[a][0]) * (p[c][1] - p[a][1]) - (p[b][1] - p[a][1]) * (p[c][0] - p[a][0])

    while len(ix) > 3:
        mejor = None
        for i in range(len(ix)):
            a, b, c = ix[i - 1], ix[i], ix[(i + 1) % len(ix)]
            ar = cruz(a, b, c)
            if ar <= 1e-9:
                if ar > -1e-9 and mejor is None:
                    mejor = (-1.0, i)
                continue
            if any(q not in (a, b, c) and p[q] not in (p[a], p[b], p[c]) and cruz(a, b, q) >= 0 and cruz(b, c, q) >= 0
                   and cruz(c, a, q) >= 0 for q in ix):
                continue
            # la oreja menos afilada: triángulos más anchos
            lado = max((p[u][0] - p[v][0]) ** 2 + (p[u][1] - p[v][1]) ** 2 for u, v in ((a, b), (b, c), (c, a)))
            if mejor is None or ar / lado > mejor[0]:
                mejor = (ar / lado, i)
        if mejor is None:
            return out  # se cruza a sí mismo: lo que haya
        i = mejor[1]
        if mejor[0] > 0:
            out.append((ix[i - 1], ix[i], ix[(i + 1) % len(ix)]))
        del ix[i]
    if len(ix) == 3 and cruz(*ix) > 1e-9:
        out.append(tuple(ix))
    return out


def tapas(terreno, enteros, rotos=None):
    """terreno: [(grupo, textura, tri)]; enteros: {objeto: [(grupo, textura, tri)]} de los que tienen impostor; rotos: lo
    mismo de la versión rota.
    -> {objeto: [(2, textura, tri)]}"""
    ter = [(t, tr) for g, t, tr in terreno if g == 2]
    tris = [tr for _, tr in ter]
    objs = {o: [tr for g, _, tr in ps if g == 2] for o, ps in enteros.items()}
    cajas = {o: (min(v[0] for t in ts for v in t), max(v[0] for t in ts for v in t),
                 min(v[2] for t in ts for v in t), max(v[2] for t in ts for v in t)) for o, ts in objs.items() if ts}
    out = {}
    hechas = set()
    for vu in vueltas(bordes(tris)):
        p = [(v[0], v[2]) for v, _ in vu]
        a2 = _area2(p)
        if a2 < 0:
            vu, p = vu[::-1], p[::-1]
        clave = frozenset(_k(v) for v, _ in vu)
        if abs(a2) < 2 * MIN_AREA or clave in hechas:
            continue
        x0, x1, z0, z1 = min(q[0] for q in p), max(q[0] for q in p), min(q[1] for q in p), max(q[1] for q in p)
        cerca = [o for o, c in cajas.items() if c[0] < x1 and c[1] > x0 and c[2] < z1 and c[3] > z0]
        if not cerca:
            continue
        gx, gz = np.meshgrid(x0 + (np.arange(MUESTRAS) + 0.5) / MUESTRAS * (x1 - x0),
                             z0 + (np.arange(MUESTRAS) + 0.5) / MUESTRAS * (z1 - z0))
        ok = dentro(p, gx, gz)
        if not ok.any():
            continue
        x, z = gx[ok], gz[ok]
        # el contorno de fuera o de una isla: dentro hay terreno
        if cubre(tris, x, z).mean() > 0.5:
            continue
        duenos = [o for o in cerca if cubre(objs[o], x, z).mean() >= MIN_CUBRE]
        if not duenos:
            continue
        hechas.add(clave)
        # la textura que más borde ocupa y su plano de uv
        largo = {}
        for i, (v, n) in enumerate(vu):
            w = vu[(i + 1) % len(vu)][0]
            largo[ter[n][0]] = largo.get(ter[n][0], 0.0) + math.hypot(v[0] - w[0], v[2] - w[2])
        tex = max(sorted(largo), key=lambda t: largo[t])
        ver = plano_uv([ter[n][1] for n in sorted({n for _, n in vu}) if ter[n][0] == tex])
        nue = []
        for v, _ in vu:
            s, t = ver(v[0], v[2])
            nue.append([v[0], v[1], v[2], v[3], v[4], v[5], 128.0, s, t])
        caras = [(2, tex, [nue[i] for i in c]) for c in orejas(p)]
        for o in duenos:
            out.setdefault(o, []).extend(caras)
    for o, c in cajas.items():
        gx, gz = np.meshgrid(c[0] + (np.arange(2 * MUESTRAS) + 0.5) / (2 * MUESTRAS) * (c[1] - c[0]),
                             c[2] + (np.arange(2 * MUESTRAS) + 0.5) / (2 * MUESTRAS) * (c[3] - c[2]))
        falta = cubre(objs[o], gx, gz) & ~cubre(tris, gx, gz) & ~cubre([tr for _, _, tr in out.get(o, [])], gx, gz)
        if falta.mean() * (c[1] - c[0]) * (c[3] - c[2]) > MIN_RESTO and rotos and rotos.get(o):
            out.setdefault(o, []).extend(p for p in rotos[o] if p[0] == 2)
    return out


def plano_uv(tris):
    """(x, z) -> (s, t) prolongando el triángulo más grande visto desde arriba: el tamaño y la dirección de la textura siguen
    iguales."""
    def ar(t):
        return abs((t[1][0] - t[0][0]) * (t[2][2] - t[0][2]) - (t[1][2] - t[0][2]) * (t[2][0] - t[0][0]))
    t = max(tris, key=ar)
    if ar(t) < 1e-6:
        return lambda x, z: (x * 0.01, z * 0.01)
    m = np.linalg.solve(np.array([[v[0], v[2], 1.0] for v in t]), np.array([[v[7], v[8]] for v in t]))
    return lambda x, z: (float(m[0][0] * x + m[1][0] * z + m[2][0]), float(m[0][1] * x + m[1][1] * z + m[2][1]))
