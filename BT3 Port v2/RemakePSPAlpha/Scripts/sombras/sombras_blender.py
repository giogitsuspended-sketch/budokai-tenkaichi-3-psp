"""Rehace con Blender la malla ligera de cada modelo para su sombra en el suelo (no es del juego: ahí la sombra se dibuja con todo el modelo).

    blender -b --factory-startup -P sombras_blender.py -- <assets> <trabajo> <salida> <lista de modelos>

Los lotes del modelo se sueldan en una sola malla, sin caras repetidas, y se le quitan vértices por error cuadrático (`reducir`) hasta los triángulos
que el juego dibujaba antes x MARGEN (<trabajo>/<modelo>.base, de comprobar.rs). No es el Decimate de Blender: ese mueve los vértices, y en las
articulaciones y las telas finas abría agujeros. Los que quedan son del modelo, con sus pesos.

Salida, <modelo>_suelo.bin (little endian; la lee sombra_simple::Suelo):
  'BT3U', u32 versión = 1, u32 lotes, u32 bytes del modelo
  por lote: f32 k (con los bytes, para saber que el modelo es el mismo), u32 vértices | TIRA si van en tira (si no, triángulos sueltos); 0 = entero
  por lote, seguidos: vértices de 10 B: pesos u16 x 2 (0x8000 = 1), posición s16 x 3 (0x8000 = k del lote, vertices16::base_a_16)
Escrito por Claude a petición del usuario.
"""
import heapq, os, struct, sys, time
import bmesh
import numpy as np
from mathutils import Euler

MARGEN = float(os.environ.get("MARGEN", "1.1"))
POSTURAS, GIRO = 5, 0.5                              # en las que se mide el error, y lo que gira cada hueso (radianes)
VUELTA = int(os.environ.get("VUELTA", "0"))         # 0: la primera; las demás protegen lo que tapaba los agujeros de la anterior
BORDE = float(os.environ.get("BORDE", "1"))        # lo que pesan los bordes abiertos frente a las caras
AREA = float(os.environ.get("AREA", "0.5"))          # 1: cada cara pesa por su área; 0: todas igual, para no perder manos ni telas finas
TIRA = 1 << 31


def leer(ruta):
    a = open(ruta, "rb").read()
    ntex, nl, _, nn, no = struct.unpack_from("<2If2I", a, 8)
    lotes = []
    for l in range(nl):
        _, nv, vo, nodo, padre = struct.unpack_from("<3I2h", a, 48 + ntex * 16 + l * 16)
        v = np.frombuffer(a, "<f4", nv * 7, vo).reshape(-1, 7)
        lotes.append((v[:, :2], v[:, 4:7], nodo, padre))
    nodos = [(struct.unpack_from("<i", a, no + i * 32 + 4)[0], np.frombuffer(a, "<f4", 3, no + i * 32 + 20).astype("f8")) for i in range(nn)]
    return lotes, nodos


def tira(t):
    """Una tira con los triángulos `t` (sin sentido de giro: se dibujan por las dos caras)."""
    lado = {}
    for i, x in enumerate(t):
        for a, b in ((0, 1), (1, 2), (2, 0)):
            lado.setdefault(frozenset((x[a], x[b])), []).append(i)
    libres = [True] * len(t)
    vecinos = lambda i: sum(libres[j] for a, b in ((0, 1), (1, 2), (2, 0)) for j in lado[frozenset((t[i][a], t[i][b]))] if j != i)  # noqa: E731

    def seguir(ini, i):
        s, usa = list(ini), {i}
        while True:
            j = next((j for j in lado.get(frozenset(s[-2:]), ()) if libres[j] and j not in usa), None)
            if j is None:
                return s, usa
            usa.add(j)
            s.append(next(v for v in t[j] if v not in s[-2:]))
    s = []
    orden = sorted(range(len(t)), key=vecinos)
    for i in orden:
        if not libres[i]:
            continue
        a, b, c = t[i]
        mejor, usa = max((seguir(x, i) for x in ((a, b, c), (b, c, a), (c, a, b), (b, a, c), (c, b, a), (a, c, b))), key=lambda x: len(x[1]))
        for j in usa:
            libres[j] = False
        if s and s[-1] == mejor[0]:
            s += mejor[1:] if len(s) > 1 and s[-2] == mejor[0] else mejor      # basta repetir el vértice común
        else:
            s += [s[-1], mejor[0]] + mejor if s else mejor
    return s


def posturas(lotes, nodos, uno, inv, n):
    """El modelo soldado (`n` vértices) en reposo y en POSTURAS - 1 posturas, con cada hueso girado al azar: (POSTURAS, n, 3)."""
    az, sal = np.random.default_rng(7), []
    for k in range(POSTURAS):
        m = []
        for padre, o in nodos:
            R = np.array(Euler(az.uniform(-GIRO, GIRO, 3) if k else (0, 0, 0)).to_matrix())
            pr, pt = m[padre] if padre >= 0 else (np.eye(3), np.zeros(3))
            m.append((pr @ R, pr @ o + pt - pr @ R @ o))
        q = np.concatenate([w[:, :1] * (v @ m[a][0].T + m[a][1]) + w[:, 1:] * (v @ m[b][0].T + m[b][1]) for w, v, a, b in lotes])
        suma = np.zeros((n, 3))
        np.add.at(suma, inv, q)
        sal.append(suma / np.bincount(inv, minlength=n)[:, None])
    return np.array(sal)


def reducir(X, F, L, hueso, meta, peso):
    """Quita vértices, siempre el que menos cambia la forma en el conjunto de las posturas `X`, hasta `meta` caras como mucho. Nunca abre la malla:
    - un vértice solo va a otro del modelo que une las mismas partes (huesos): en la junta, las dos se siguen moviendo igual;
    - el de un borde, solo a lo largo del borde;
    - ninguna cara se da la vuelta.
    `peso`: lo que cuenta cada cara; más, las que tapaban un agujero de la vuelta anterior."""
    bm = bmesh.new()
    for x in X[0]:
        bm.verts.new(x)
    bm.verts.ensure_lookup_table()
    bm.verts.index_update()
    caras = {}
    for i, (t, l) in enumerate(zip(F.tolist(), L.tolist())):
        bm.faces.new([bm.verts[a] for a in t]).index = i
        caras[i] = (tuple(t), l)
    bm.edges.ensure_lookup_table()
    n, K = X.shape[1], X.shape[0]
    de = [set() for _ in range(n)]
    partes = [set() for _ in range(n)]
    ya = set()
    for i, (t, l) in caras.items():
        ya.add(frozenset(t))
        for a in t:
            de[a].add(i)
            partes[a].add(hueso[l])
    H = np.concatenate([X, np.ones((K, n, 1))], 2)
    Q = np.zeros((n, K, 4, 4))

    def plano(a, nor, peso):
        d = -(nor * X[:, a]).sum(1)
        v = np.concatenate([nor, d[:, None]], 1)
        return v[:, :, None] * v[:, None, :] * peso[:, None, None]

    def normal(t):
        c = np.cross(X[:, t[1]] - X[:, t[0]], X[:, t[2]] - X[:, t[0]])
        a = np.linalg.norm(c, axis=1)
        return c / np.maximum(a, 1e-12)[:, None], a
    extra = np.ones(n)
    for i, (t, _) in caras.items():
        nor, a = normal(t)
        q = plano(t[0], nor, a ** AREA * peso[i])
        extra[list(t)] = np.maximum(extra[list(t)], peso[i])
        for x in t:
            Q[x] += q
    borde = [set() for _ in range(n)]

    def signo(t, u, a, b):
        """1 si las dos caras recorren la arista a-b en sentidos contrarios (sus normales salen por el mismo lado); -1 si no."""
        va = lambda x: x[(x.index(a) + 1) % 3] == b  # noqa: E731
        return 1 if va(t) != va(u) else -1
    for e in bm.edges:
        a, b = (v.index for v in e.verts)
        d = X[:, b] - X[:, a]
        filo = BORDE * (d * d).sum(1) ** AREA * max(peso[f.index] for f in e.link_faces)
        if len(e.link_faces) == 2:      # cuanto más doblada, más cuenta: el filo de una tela cerrada es como un borde
            g, h = (normal(caras[f.index][0])[0] for f in e.link_faces)
            filo *= np.clip((1 - signo(caras[e.link_faces[0].index][0], caras[e.link_faces[1].index][0], a, b) * (g * h).sum(1)) / 2, 0, 1) ** 2
            if filo.max() < 1e-3:
                continue
        else:
            borde[a].add(b)
            borde[b].add(a)
        for f in e.link_faces:
            c = np.cross(d, normal(caras[f.index][0])[0])
            c /= np.maximum(np.linalg.norm(c, axis=1), 1e-12)[:, None]
            q = plano(a, c, filo)
            Q[a] += q
            Q[b] += q
    bm.free()
    x0 = X[0].tolist()

    def cruz(a, b, c):
        a, b, c = x0[a], x0[b], x0[c]
        u, v = [b[i] - a[i] for i in range(3)], [c[i] - a[i] for i in range(3)]
        return u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]

    def costes(a):
        """[(coste, vecino)] de los vecinos a los que puede ir, del mejor al peor."""
        v = [b for b in {x for i in de[a] for x in caras[i][0]} - {a} if partes[a] <= partes[b] and (not borde[a] or b in borde[a])]
        if not v:
            return v
        h = H[:, v]
        d = ((X[0, v] - X[0, a]) ** 2).sum(1)
        return sorted(zip((((h @ Q[a]) * h).sum((0, 2)) + 1e-4 * extra[a] * d * d).tolist(), v))

    def cabe(a, b):
        for i in de[a]:
            t = caras[i][0]
            if b in t:
                continue
            u, v = cruz(*t), cruz(*(b if x == a else x for x in t))
            uv, uu, vv = (sum(p * q for p, q in zip(*z)) for z in ((u, v), (u, u), (v, v)))
            if uu > 1e-12 and (uv <= 0 or uv * uv < 0.04 * uu * vv):
                return False
        return True
    vez, cola = [0] * n, []

    def apuntar(a):
        vez[a] += 1
        c = costes(a)
        if c:
            heapq.heappush(cola, (c[0][0], a, vez[a], 0, c))
    for a in range(n):
        if de[a]:
            apuntar(a)
    while len(caras) > meta and cola:
        _, a, z, k, c = heapq.heappop(cola)
        if z != vez[a] or not de[a]:
            continue
        b = c[k][1]
        if not cabe(a, b):
            if k + 1 < len(c):      # el siguiente vecino
                heapq.heappush(cola, (c[k + 1][0], a, z, k + 1, c))
            continue
        for i in list(de[a]):
            t, l = caras[i]
            ya.discard(frozenset(t))
            nt = tuple(b if x == a else x for x in t)
            if b in t or frozenset(nt) in ya:
                for x in t:
                    de[x].discard(i)
                del caras[i]
                continue
            ya.add(frozenset(nt))
            caras[i] = nt, l
            de[b].add(i)
        de[a] = set()
        Q[b] += Q[a]
        for x in borde[a]:
            borde[x].discard(a)
            if x != b:
                borde[x].add(b)
                borde[b].add(x)
        borde[a] = set()
        for x in {x for i in de[b] for x in caras[i][0]} | {b}:
            apuntar(x)
    return np.array([t for t, _ in caras.values()]).reshape(-1, 3), np.array([l for _, l in caras.values()])


def hacer(nombre, assets, trabajo, salida):
    base = [x.split() for x in open(os.path.join(trabajo, nombre + ".base"))]
    total, base = int(base[0][1]), base[1:]
    lotes, nodos = leer(os.path.join(assets, nombre + ".bin"))
    if not total:
        return None
    tope = meta = int(total * MARGEN + 1e-6)
    V, W = np.concatenate([x[1] for x in lotes]), np.concatenate([x[0] for x in lotes])
    de = np.concatenate([np.full(len(x[1]) // 3, i) for i, x in enumerate(lotes)])
    _, uno, inv = np.unique(np.round(V / 0.002).astype("i8"), axis=0, return_index=True, return_inverse=True)
    inv = inv.ravel()
    F = inv.reshape(-1, 3)
    hueso = [x[2:] for x in lotes]
    # de cada vértice soldado, el del modelo en cada lote y en cada par de huesos
    suyo = {}
    for i, (v, l) in enumerate(zip(inv.tolist(), np.repeat(de, 3).tolist())):
        suyo.setdefault((v, l), i)
        suyo.setdefault((v, hueso[l]), i)
    X = posturas(lotes, nodos, uno, inv, len(uno))
    vale = (F[:, 0] != F[:, 1]) & (F[:, 1] != F[:, 2]) & (F[:, 0] != F[:, 2])
    F, L = F[vale], de[vale]
    _, i = np.unique(np.sort(F, 1), axis=0, return_index=True)      # la misma cara dos veces no cambia la silueta
    i.sort()
    F, L = F[i], L[i]
    peso = np.ones(len(de))
    ruta = os.path.join(trabajo, nombre + ".peso.npy")
    if VUELTA:
        peso = np.load(ruta) if VUELTA > 1 else peso
        for x in open(os.path.join(trabajo, nombre + ".huecos")):
            peso[int(x.split()[0])] *= 6
        # lo mismo a las caras repetidas que se han quitado: cuenta la que queda
        np.save(ruta, peso)
    igual = {}
    for t, q in zip(np.sort(inv.reshape(-1, 3), 1).tolist(), peso.tolist()):
        igual[tuple(t)] = max(q, igual.get(tuple(t), 1))
    peso = [igual[tuple(t)] for t in np.sort(F, 1).tolist()]
    for _ in range(12):
        f, l = reducir(X, F, L, hueso, meta, peso)
        tabla, datos, n = [], [], 0
        for i, (w, v, _, _) in enumerate(lotes):
            cabe, k = int(base[i][2]), float(base[i][3])
            t = f[l == i]
            if len(v) == 0 or cabe < 1:
                tabla.append(0)
                n += len(v) // 3
                continue
            if len(t) == 0:         # un vértice suelto no pinta nada (0 = se dibuja entero)
                tabla.append(1 | TIRA)
                datos.append(bytes(10))
                continue
            u, t = np.unique(t, return_inverse=True)
            t = t.reshape(-1, 3)
            o = np.array([suyo[(x, i)] if (x, i) in suyo else suyo[(x, hueso[i])] for x in u.tolist()])
            b = np.zeros(len(u), [("w", "<u2", 2), ("p", "<i2", 3)])
            b["w"] = np.clip(np.floor(W[o] * 32768 + 0.5), 0, 65535)
            b["p"] = np.clip(np.round(V[o] / k * 32768), -32768, 32767)
            s = tira(t.tolist())
            es = len(s) < t.size
            s = s if es else t.ravel()
            if len(s) > cabe:       # no cabe en su sitio: entero, como con la malla de antes
                tabla.append(0)
                n += len(v) // 3
                continue
            tabla.append(len(s) | (TIRA if es else 0))
            datos.append(b[s].tobytes())
            n += len(t)
        sobra = n - tope
        if sobra <= 0:
            break
        meta -= sobra
    else:
        raise ValueError("sobran %d triángulos" % sobra)
    c = b"".join(struct.pack("<fI", float(b[3]), x) for b, x in zip(base, tabla)) + b"".join(datos)
    with open(os.path.join(salida, nombre + "_suelo.bin"), "wb") as g:
        g.write(struct.pack("<4s3I", b"BT3U", 1, len(lotes), os.path.getsize(os.path.join(assets, nombre + ".bin"))) + c)
    return total, n, sum(x & ~TIRA for x in tabla)


def main():
    assets, trabajo, salida, lista = sys.argv[sys.argv.index("--") + 1:]
    for n in open(lista).read().split():
        t = time.time()
        try:
            print("SOMBRA", n, hacer(n, assets, trabajo, salida), "%.1f s" % (time.time() - t), flush=True)
        except Exception as e:      # noqa: BLE001: los demás siguen
            print("FALLA", n, repr(e), flush=True)


main()
