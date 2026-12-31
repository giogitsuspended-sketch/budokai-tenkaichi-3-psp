#!/usr/bin/env python3
"""Reduce la malla de un objeto del escenario sin cambiarle texturas ni luz (lo usa export_psp_sencillos.py; no es del juego).

Colapsos de media arista (un vértice se va a un vecino) por error cuadrático, como en Garland y Heckbert 1998, en seis dimensiones: posición, uv y luz. Cada
vértice tiene sus esquinas (uv, color, textura); donde se juntan dos texturas o hay un corte de uv, solo se puede colapsar a lo largo del corte. Los
bordes abiertos pesan aparte. Antes se quita lo que no se ve desde fuera y las piezas sueltas muy pequeñas.
"""
import hashlib, heapq, io, math, os, zipfile
import numpy as np

import rapido

_suya = None        # this file, for the name of what is kept in `mallas/`


def cruz(a, b):
    """np.cross de dos vectores de tres números: las mismas cuentas, sin lo que tarda en prepararlas."""
    (a0, a1, a2), (b0, b1, b2) = a.tolist(), b.tolist()
    return np.array([a1 * b2 - a2 * b1, a2 * b0 - a0 * b2, a0 * b1 - a1 * b0])


UNO3 = np.eye(3)


def _normal(a, b, c):
    """cruz(b - a, c - a) on plain lists."""
    a0, a1, a2 = a
    p0, p1, p2, q0, q1, q2 = b[0] - a0, b[1] - a1, b[2] - a2, c[0] - a0, c[1] - a1, c[2] - a2
    return p1 * q2 - p2 * q1, p2 * q0 - p0 * q2, p0 * q1 - p1 * q0


def largo(v):
    """np.linalg.norm de un vector."""
    return math.sqrt(v.dot(v))


def direcciones():
    o = []
    for y, n in ((0.0, 8), (0.6, 8), (3.0, 4)):
        for k in range(n):
            a = 2 * math.pi * (k + 0.25) / n
            v = np.array([math.cos(a), y, math.sin(a)])
            o.append(v / np.linalg.norm(v))
    return o


def visibles(P, opaco, lado=110):
    """Cuántos píxeles gana cada triángulo mirando el objeto desde fuera (no desde abajo)."""
    c, r = (P.min((0, 1)) + P.max((0, 1))) / 2, np.linalg.norm(P.max((0, 1)) - P.min((0, 1))) / 2 + 1e-6
    vis = np.zeros(len(P))
    for d in direcciones():
        x = np.cross([0, 1, 0], d); x /= np.linalg.norm(x)
        y = np.cross(d, x)
        q = np.stack([((P - c) @ x / r + 1) * lado / 2, ((P - c) @ y / r + 1) * lado / 2, (P - c) @ d], -1)
        z, quien = np.full((lado, lado), -1e18), np.full((lado, lado), -1)
        ra = rapido.lib()
        if ra:
            q, quien = np.ascontiguousarray(q, np.float64), np.ascontiguousarray(quien, np.int64)
            ra.vista(q.ctypes.data, len(P), lado, 1e-4 * r, z.ctypes.data, quien.ctypes.data)
        for t in range(0 if ra else len(P)):
            a, b, e = q[t]
            ar = (b[0] - a[0]) * (e[1] - a[1]) - (b[1] - a[1]) * (e[0] - a[0])
            i0, i1 = max(0, int(min(a[0], b[0], e[0]))), min(lado - 1, int(max(a[0], b[0], e[0])))
            j0, j1 = max(0, int(min(a[1], b[1], e[1]))), min(lado - 1, int(max(a[1], b[1], e[1])))
            if abs(ar) < 1e-9:
                continue
            px, py = np.meshgrid(np.arange(i0, i1 + 1) + 0.5, np.arange(j0, j1 + 1) + 0.5)
            wa = ((b[0] - px) * (e[1] - py) - (b[1] - py) * (e[0] - px)) / ar
            wb = ((e[0] - px) * (a[1] - py) - (e[1] - py) * (a[0] - px)) / ar
            wc = 1 - wa - wb
            pz = wa * a[2] + wb * b[2] + wc * e[2]
            v = z[j0:j1 + 1, i0:i1 + 1]
            ok = (wa >= -.02) & (wb >= -.02) & (wc >= -.02) & (pz > v + 1e-4 * r)
            v[ok] = pz[ok]
            quien[j0:j1 + 1, i0:i1 + 1][ok] = t
        n = np.bincount(quien[quien >= 0], minlength=len(P))
        vis += n
    return vis


def piezas(T, n):
    """Componente de cada triángulo (unidos por posición)."""
    p = list(range(n))
    def raiz(x):
        while p[x] != x:
            p[x] = p[p[x]]
            x = p[x]
        return x
    for a, b, c in T:
        p[raiz(a)] = raiz(b)
        p[raiz(b)] = raiz(c)
    return np.array([raiz(t[0]) for t in T])


def cuadrica(pts):
    """Q (7 x 7 simétrica) de la distancia al cuadrado al plano de tres puntos de R6, por su área en el espacio."""
    p, q, r = pts
    e1 = q - p
    l = largo(e1)
    if l < 1e-9:
        return np.zeros((7, 7))
    e1 = e1 / l
    e2 = r - p - e1 * (e1 @ (r - p))
    l = largo(e2)
    if l < 1e-9:
        return np.zeros((7, 7))
    e2 = e2 / l
    A = np.eye(6) - np.outer(e1, e1) - np.outer(e2, e2)
    b = -A @ p
    Q = np.zeros((7, 7))
    Q[:6, :6], Q[:6, 6], Q[6, :6], Q[6, 6] = A, b, b, p @ A @ p
    return Q * largo(cruz(q[:3] - p[:3], r[:3] - p[:3])) / 2


def reducir(P, U, C, T, tol, minimo=12, peso_uv=0.25, peso_luz=0.04):
    """P (n 3 3) m, U (n 3 2), C (n 3 3) 0..255, T (n) textura. Colapsa mientras el error (m) no pase de `tol`. Devuelve lo mismo, reducido."""
    tam = float(largo(P.max((0, 1)) - P.min((0, 1))))
    sol, inv = np.unique(P.reshape(-1, 3).round(3), axis=0, return_inverse=True)
    inv = inv.reshape(-1, 3)
    ok = (inv[:, 0] != inv[:, 1]) & (inv[:, 1] != inv[:, 2]) & (inv[:, 0] != inv[:, 2])
    P, U, C, T, inv = P[ok], U[ok], C[ok], T[ok], inv[ok]
    # metros por unidad de uv de cada textura: el error de uv, en metros de resbalar
    esc = {}
    for t in np.unique(T):
        k = T == t
        a3 = np.linalg.norm(np.cross(P[k, 1] - P[k, 0], P[k, 2] - P[k, 0]), axis=1).sum()
        d1, d2 = U[k, 1] - U[k, 0], U[k, 2] - U[k, 0]
        a2 = abs(d1[:, 0] * d2[:, 1] - d1[:, 1] * d2[:, 0]).sum()
        esc[t] = min(math.sqrt(a3 / a2), tam) if a2 > 1e-9 else 0.0
    # esquinas únicas: (vértice, textura, uv, color)
    clave, esq = {}, np.zeros(inv.shape, int)
    E = []
    for i in range(len(P)):
        for j in range(3):
            k = (int(inv[i, j]), int(T[i]), *np.round(U[i, j], 3), *(C[i, j] // 24).astype(int))
            if k not in clave:
                clave[k] = len(E)
                E.append((int(inv[i, j]), int(T[i]), U[i, j].copy(), C[i, j].copy()))
            esq[i, j] = clave[k]
    X = np.array([np.concatenate([sol[v], u * esc[t] * peso_uv, [c.mean() / 255 * tam * peso_luz]]) for v, t, u, c in E])
    de = [e[0] for e in E]
    Q = np.zeros((len(E), 7, 7))
    area = np.zeros(len(E))
    tris = {i: tuple(int(x) for x in esq[i]) for i in range(len(P))}
    mat = {i: int(T[i]) for i in tris}
    en = {}
    lado = {}
    for i, t in tris.items():
        q = cuadrica(X[list(t)])
        a = largo(cruz(X[t[1], :3] - X[t[0], :3], X[t[2], :3] - X[t[0], :3])) / 2
        for x in t:
            Q[x] += q / 1.0
            area[x] += a
            en.setdefault(de[x], set()).add(i)
        for a_, b_ in ((0, 1), (1, 2), (2, 0)):
            k = tuple(sorted((de[t[a_]], de[t[b_]])))
            lado.setdefault(k, []).append((i, t[a_], t[b_]))
    # bordes abiertos y cortes: un plano perpendicular
    for k, l in lado.items():
        corte = len(l) == 2 and {l[0][1], l[0][2]} != {l[1][1], l[1][2]}
        if len(l) == 1 or corte:
            for i, a, b in l:
                t = tris[i]
                p = X[list(t), :3]
                n = cruz(p[1] - p[0], p[2] - p[0])
                d = X[b, :3] - X[a, :3]
                m = cruz(n, d)
                ln = largo(m)
                if ln < 1e-12:
                    continue
                m /= ln
                v = np.zeros(7)
                v[:3], v[6] = m, -m @ X[a, :3]
                q = np.outer(v, v) * (d @ d) * (0.5 if len(l) == 1 else 0.15)
                Q[a] += q
                Q[b] += q
    ver = {}
    def vecinos(v):
        return {de[x] for i in en.get(v, ()) for x in tris[i]} - {v}
    def mapa(u, v):
        """A qué esquina de v va cada esquina de u, o None si no se puede."""
        m, todas = {}, set()
        for i in en[u]:
            t = tris[i]
            a = next(x for x in t if de[x] == u)
            todas.add(a)
            b = [x for x in t if de[x] == v]
            if b:
                if m.get(a, b[0]) != b[0]:
                    return None
                m[a] = b[0]
        for a in todas - m.keys():
            # sin arista propia: vale otra esquina de v igual en textura y casi en uv y luz
            c = [x for i in en[v] for x in tris[i] if de[x] == v and E[x][1] == E[a][1]]
            c = [x for x in c if a in m or any(E[x][1] == E[y][1] and largo(X[a, 3:] - X[y, 3:]) < 0.01 * tam and m[y] == x for y in m)]
            if not c:
                return None
            m[a] = c[0]
        return m
    def coste(u, v):
        m = mapa(u, v)
        if m is None:
            return None
        c = 0.0
        ar = 0.0
        for a, b in m.items():
            x = np.append(X[b], 1.0)
            c += x @ Q[a] @ x
            ar += area[a]
        # que no se dé la vuelta ningún triángulo
        pv = sol[v]
        for i in en[u]:
            t = [de[x] for x in tris[i]]
            if v in t:
                continue
            p0 = sol[t]
            p1 = np.array([pv if x == u else sol[x] for x in t])
            n0, n1 = cruz(p0[1] - p0[0], p0[2] - p0[0]), cruz(p1[1] - p1[0], p1[2] - p1[0])
            l0, l1 = largo(n0), largo(n1)
            if l1 < 1e-9 or n0 @ n1 < 0.35 * l0 * l1:
                return None
        return math.sqrt(max(c, 0) / max(ar, 1e-9)), c
    h = []
    def meter(u):
        for v in vecinos(u):
            for a, b in ((u, v), (v, u)):
                c = coste(a, b)
                if c is not None:
                    heapq.heappush(h, (c[0], a, b, ver.get(a, 0), ver.get(b, 0)))
    for u in list(en):
        for v in vecinos(u):
            c = coste(u, v)
            if c is not None:
                heapq.heappush(h, (c[0], u, v, 0, 0))
    peor = 0.0
    while h and len(tris) > minimo:
        c, u, v, a, b = heapq.heappop(h)
        if c > tol:
            break
        if ver.get(u, 0) != a or ver.get(v, 0) != b or u not in en or v not in en:
            continue
        m = mapa(u, v)
        if m is None:
            continue
        peor = max(peor, c)
        for i in list(en[u]):
            t = tris[i]
            if any(de[x] == v for x in t):
                for x in t:
                    en[de[x]].discard(i)
                del tris[i]
            else:
                tris[i] = tuple(m.get(x, x) for x in t)
                en[v].add(i)
        for x, y in m.items():
            Q[y] += Q[x]
            area[y] += area[x]
        del en[u]
        tocan = {v} | vecinos(v)
        for x in list(en):
            if not en[x]:
                del en[x]
        ver[v] = ver.get(v, 0) + 1
        for x in tocan:
            ver[x] = ver.get(x, 0) + 1
        for x in tocan:
            if x in en:
                for y in vecinos(x):
                    c = coste(x, y)
                    if c is not None:
                        heapq.heappush(h, (c[0], x, y, ver.get(x, 0), ver.get(y, 0)))
                    if y not in tocan:
                        c = coste(y, x)
                        if c is not None:
                            heapq.heappush(h, (c[0], y, x, ver.get(y, 0), ver.get(x, 0)))
    ts = list(tris.values())
    if not ts:
        return None
    return (np.array([[sol[de[x]] for x in t] for t in ts]), np.array([[E[x][2] for x in t] for t in ts]), np.array([[E[x][3] for x in t] for t in ts]),
            np.array([E[t[0]][1] for t in ts]), peor)


def limpiar(P, U, C, T, opaco, menudo=0.004):
    """Sin lo que no se ve desde fuera ni las piezas sueltas diminutas (parte de los píxeles vistos)."""
    vis = visibles(P, opaco)
    k = vis > 0
    P, U, C, T, vis = P[k], U[k], C[k], T[k], vis[k]
    _, inv = np.unique(P.reshape(-1, 3).round(2), axis=0, return_inverse=True)
    pz = piezas(inv.reshape(-1, 3), inv.max() + 1)
    suma = np.bincount(pz, weights=vis)
    k = suma[pz] >= menudo * vis.sum()
    return P[k], U[k], C[k], T[k]


def reducir_forma(P, tol, minimo=20, puntas=0.0):
    """`_reducir_forma`, once for each mesh: the day, evening and night versions of a stage have the same ones. They are kept in `mallas/` of the working folder."""
    carpeta = os.environ.get("BT3_TRABAJO")
    if not carpeta:
        return _reducir_forma(P, tol, minimo, puntas)
    global _suya
    if _suya is None:
        with io.open(os.path.abspath(__file__), "rb") as f:
            _suya = f.read()
    P = np.asarray(P)
    clave = hashlib.sha256(repr((hashlib.sha256(_suya).hexdigest(), np.__version__, P.shape, P.dtype.str, float(tol), int(minimo), float(puntas))).encode() + P.tobytes())
    ruta = os.path.join(carpeta, "mallas", clave.hexdigest()[:32] + ".npz")
    try:
        with io.open(ruta, "rb") as f, np.load(io.BytesIO(f.read())) as z:
            return z["t"], float(z["e"])
    except (OSError, ValueError, KeyError, zipfile.BadZipFile, EOFError):
        pass
    t, e = _reducir_forma(P, tol, minimo, puntas)
    try:
        os.makedirs(os.path.dirname(ruta), exist_ok=True)
        with io.open("%s.%d" % (ruta, os.getpid()), "wb") as f:
            np.savez(f, t=t, e=np.float64(e))
        os.replace("%s.%d" % (ruta, os.getpid()), ruta)
    except OSError:
        pass
    return t, e


def _reducir_forma(P, tol, minimo=20, puntas=0.0):
    """Solo la forma: cada arista se colapsa en el punto que menos se aparta de los planos originales, no en uno de sus vértices, y así las siluetas redondas
    no acaban en cuña. Con `puntas`, los vértices más salientes de la malla no se mueven casi (una aguja no pierde la suya). P (n 3 3). Colapsa hasta que el error (m) pase de `tol` o queden `minimo` triángulos. Devuelve (triángulos, error)."""
    sol, inv = np.unique(P.reshape(-1, 3).round(3), axis=0, return_inverse=True)
    inv = inv.reshape(-1, 3)
    inv = inv[(inv[:, 0] != inv[:, 1]) & (inv[:, 1] != inv[:, 2]) & (inv[:, 0] != inv[:, 2])]
    X = [v.copy() for v in sol]
    Q, area = np.zeros((len(X), 4, 4)), np.zeros(len(X))
    tris = {i: [int(x) for x in t] for i, t in enumerate(inv)}
    en, lado = {}, {}
    for i, t in tris.items():
        n = cruz(X[t[1]] - X[t[0]], X[t[2]] - X[t[0]])
        a = largo(n)
        if a > 1e-12:
            n /= a
            v = np.append(n, -n @ X[t[0]])
            for x in t:
                Q[x] += np.outer(v, v) * a / 2
                area[x] += a / 2
        for x in t:
            en.setdefault(x, set()).add(i)
        for k in range(3):
            lado.setdefault(tuple(sorted((t[k], t[(k + 1) % 3]))), []).append((i, n))
    for (a, b), l in lado.items():
        if len(l) == 1:
            d = X[b] - X[a]
            m = cruz(l[0][1], d)
            if largo(m) > 1e-12:
                m /= largo(m)
                v = np.append(m, -m @ X[a])
                for x in (a, b):
                    Q[x] += np.outer(v, v) * (d @ d) * 0.6
    if puntas:
        S = np.array(X)
        for d in np.array([(x, y, z) for x in (-1, 0, 1) for y in (0, 1) for z in (-1, 0, 1) if (x, y, z) != (0, 0, 0)], float):
            v = int((S @ (d / largo(d))).argmax())
            q = np.eye(4)
            q[:3, 3] = q[3, :3] = -S[v]
            q[3, 3] = S[v] @ S[v]
            Q[v] += q * puntas * area.sum() / 3
    ver = [0] * len(X)

    def vecinos(v):
        return {x for i in en[v] for x in tris[i]} - {v}

    normal = {}        # triangle -> its corners and normal as they are now

    def coste(a, b):
        comunes = en[a] & en[b]
        # dos hojas pegadas por algo más que la arista se doblarían
        if len(vecinos(a) & vecinos(b)) > len(comunes):
            return None
        q, ar = Q[a] + Q[b], area[a] + area[b]
        # un poco de peso hacia el centro de la arista: en lo plano la cuenta sola no decide
        medio = (X[a] + X[b]) / 2
        A = q[:3, :3] + UNO3 * 0.02 * ar
        p = np.linalg.solve(A, -q[:3, 3] + medio * 0.02 * ar) if ar > 1e-12 else medio
        if largo(p - medio) > 0.75 * largo(X[a] - X[b]):
            p = medio
        pl = p.tolist()
        for v in (a, b):
            for i in en[v] - comunes:
                t = tris[i]
                g = normal.get(i)
                if g is None or g[0] is not t or g[1] is not X[t[0]] or g[2] is not X[t[1]] or g[3] is not X[t[2]]:
                    r = [X[y].tolist() for y in t]
                    n0 = _normal(*r)
                    g = normal[i] = (t, X[t[0]], X[t[1]], X[t[2]], r, n0, math.sqrt(n0[0] * n0[0] + n0[1] * n0[1] + n0[2] * n0[2]))
                r, n0, l0 = g[4], g[5], g[6]
                n1 = _normal(*[pl if y == v else z for y, z in zip(t, r)])
                l1 = math.sqrt(n1[0] * n1[0] + n1[1] * n1[1] + n1[2] * n1[2])
                if l1 < 1e-9 or l0 > 1e-9 and n0[0] * n1[0] + n0[1] * n1[1] + n0[2] * n1[2] < 0.3 * l0 * l1:
                    return None
        h = np.append(p, 1.0)
        return math.sqrt(max(h @ q @ h, 0) / max(ar, 1e-9)), p
    h = []

    def meter(a, b):
        c = coste(a, b)
        if c:
            heapq.heappush(h, (c[0], a, b, ver[a], ver[b], tuple(c[1])))
    for a, b in lado:
        meter(a, b)
    peor = 0.0
    while h and len(tris) > minimo:
        c, a, b, va, vb, p = heapq.heappop(h)
        if c > tol:
            break
        if a not in en or b not in en or ver[a] != va or ver[b] != vb:
            continue
        peor = max(peor, c)
        sueltos = set()                 # only these can be left without triangles
        for i in list(en[a] & en[b]):
            for x in tris[i]:
                en[x].discard(i)
            sueltos.update(tris[i])
            del tris[i]
        for i in en[b]:
            tris[i] = [a if x == b else x for x in tris[i]]
        en[a] |= en.pop(b)
        X[a] = np.array(p)
        Q[a] += Q[b]
        area[a] += area[b]
        for x in sueltos:
            if x in en and not en[x]:
                del en[x]
        if a not in en:
            continue
        tocan = {a} | vecinos(a)
        for x in tocan:
            ver[x] += 1
        hechas = set()
        for x in tocan:
            for y in vecinos(x):
                k = (min(x, y), max(x, y))
                if k not in hechas:
                    hechas.add(k)
                    meter(*k)
    return np.array([[X[x] for x in t] for t in tris.values()]), peor
