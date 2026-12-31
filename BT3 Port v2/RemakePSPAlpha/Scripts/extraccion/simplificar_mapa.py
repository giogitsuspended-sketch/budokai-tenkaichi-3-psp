#!/usr/bin/env python3
"""Simplificación del LOD 1 del terreno (Docs/escenarios/LOD_DISENO.md 5.3). No es del juego: el juego dibuja siempre
su malla; el port, que no tiene el GS, dibuja de lejos una malla con menos triángulos.

simplificar(vs, tris, bloqueados, err_max, lim) -> (tris_nuevos, err)
  vs          vértices de 9 doubles (x, y, z del juego, r, g, b, a, s, t), como en export_psp_mapa.subdividir
  tris        [(i0, i1, i2, g, t)] índices a vs, grupo y textura
  bloqueados  índices de vs cuya posición no se puede quitar
  err_max     distancia máxima (unidades del juego) de un vértice quitado a la malla final
  lim(a, b)   lado máximo permitido entre dos posiciones (x, y, z)
  Devuelve los triángulos que quedan (índices a vs; cada uno con el orden cíclico de esquinas del original) y el error
  alcanzado: la mayor distancia de un vértice quitado a los triángulos de la posición que lo absorbió (cota de su
  distancia a la malla final).

Algoritmo (fijo: ExportarMapa de BT3Extractor.cs hace lo mismo con las mismas operaciones en doble precisión, para
salir byte a byte igual):
- Posiciones = las (x, y, z) distintas, numeradas en orden lexicográfico. Una "clase" = (grupo, textura). Triángulos
  en orden canónico: girados para empezar por su posición menor, ordenados por (posiciones, g, t, atributos).
- Colapso de media arista a -> b: los triángulos con a y b desaparecen; en los demás de a, a pasa a ser b con los
  atributos (r, g, b, a, s, t) que b tiene en esa clase. No se crean posiciones nuevas.
- Posición bloqueada (nunca se quita): las de `bloqueados`; las de un borde (en alguna de sus clases, una arista suya
  con un número de triángulos de esa clase distinto de 2: borde de malla, de tesela o costura de textura/grupo); las
  que tienen atributos distintos en una misma clase (costura de uv o color).
- Coste = cuádrica (Garland–Heckbert, planos de los triángulos originales con peso = área) de a + la de b, evaluada en
  b. Se toma el candidato de menor (coste, a, b) (heap; las entradas viejas se descartan por versión de a y b).
- Un colapso se rechaza si: a está bloqueada; alguna clase de a no tiene un triángulo con la arista a-b, o b tiene en
  ella atributos distintos entre esos triángulos; falla la condición de enlace (vecinos comunes de a y b = los
  vértices opuestos de la arista); a está en un borde libre de su grupo (aristas con un solo triángulo del grupo: ahí
  no hay otro trozo que se deslice con él) y no está sobre la recta b-c, c = su otro vecino de borde, con TOL_BORDE de
  margen (si no, se perdía la esquina entera: agujeros triangulares de hasta 50 m2 en el suelo); un triángulo que cambia queda con área ~0 (|n|^2 <= 1e-6) o gira su normal
  (producto escalar <= 0); un lado nuevo pasa de lim; un vértice absorbido (por b o por un vecino de a) queda a más de
  err_max de los triángulos de su posición.
- Tras cada colapso: b hereda la cuádrica y los vértices absorbidos de a (y la posición de a); se recalculan los
  candidatos de b y de los vecinos de a (en los dos sentidos). Para cuando no queda ninguno.
"""
import heapq, math

EPS_AREA = 1e-6
TOL_BORDE = 0.1  # unidades del juego (1 cm): lo que se puede apartar un borde libre de su línea


def _sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def _cruz(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def _punto(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def _cuadrica(a, b, c):
    n = _cruz(_sub(b, a), _sub(c, a))
    ln = math.sqrt(_punto(n, n))
    if ln == 0.0:
        return None
    nx, ny, nz = n[0] / ln, n[1] / ln, n[2] / ln
    d = -(nx * a[0] + ny * a[1] + nz * a[2])
    w = ln * 0.5
    return [w * nx * nx, w * nx * ny, w * nx * nz, w * nx * d, w * ny * ny, w * ny * nz, w * ny * d,
            w * nz * nz, w * nz * d, w * d * d]


def _evaluar(q, v):
    x, y, z = v
    return (q[0] * x * x + 2.0 * q[1] * x * y + 2.0 * q[2] * x * z + 2.0 * q[3] * x + q[4] * y * y
            + 2.0 * q[5] * y * z + 2.0 * q[6] * y + q[7] * z * z + 2.0 * q[8] * z + q[9])


def dist2_seg(p, a, b):
    """Distancia al cuadrado de p al segmento ab."""
    ab, ap = _sub(b, a), _sub(p, a)
    l2 = _punto(ab, ab)
    t = 0.0 if l2 == 0.0 else _punto(ap, ab) / l2
    if t < 0.0:
        t = 0.0
    if t > 1.0:
        t = 1.0
    d = (ap[0] - ab[0] * t, ap[1] - ab[1] * t, ap[2] - ab[2] * t)
    return _punto(d, d)


def dist2_tri(p, a, b, c):
    """Distancia al cuadrado de p al triángulo abc (punto más cercano de Ericson, Real-Time Collision Detection 5.1.5).
    Infinito si el triángulo es una línea."""
    ab, ac, ap = _sub(b, a), _sub(c, a), _sub(p, a)
    d1, d2 = _punto(ab, ap), _punto(ac, ap)
    if d1 <= 0.0 and d2 <= 0.0:
        q = a
    else:
        bp = _sub(p, b)
        d3, d4 = _punto(ab, bp), _punto(ac, bp)
        vc = d1 * d4 - d3 * d2
        cp = _sub(p, c)
        d5, d6 = _punto(ab, cp), _punto(ac, cp)
        vb = d5 * d2 - d1 * d6
        va = d3 * d6 - d5 * d4
        if d3 >= 0.0 and d4 <= d3:
            q = b
        elif vc <= 0.0 and d1 >= 0.0 and d3 <= 0.0:
            v = d1 / (d1 - d3)
            q = (a[0] + ab[0] * v, a[1] + ab[1] * v, a[2] + ab[2] * v)
        elif d6 >= 0.0 and d5 <= d6:
            q = c
        elif vb <= 0.0 and d2 >= 0.0 and d6 <= 0.0:
            w = d2 / (d2 - d6)
            q = (a[0] + ac[0] * w, a[1] + ac[1] * w, a[2] + ac[2] * w)
        elif va <= 0.0 and (d4 - d3) >= 0.0 and (d5 - d6) >= 0.0:
            w = (d4 - d3) / ((d4 - d3) + (d5 - d6))
            q = (b[0] + (c[0] - b[0]) * w, b[1] + (c[1] - b[1]) * w, b[2] + (c[2] - b[2]) * w)
        else:
            s = va + vb + vc
            if s == 0.0:
                return math.inf
            v, w = vb / s, vc / s
            q = (a[0] + ab[0] * v + ac[0] * w, a[1] + ab[1] * v + ac[1] * w, a[2] + ab[2] * v + ac[2] * w)
    d = _sub(p, q)
    return _punto(d, d)


def simplificar(vs, tris, bloqueados, err_max, lim):
    P = sorted({tuple(vs[i][0:3]) for t in tris for i in t[:3]})
    pid = {p: k for k, p in enumerate(P)}
    attr = [tuple(v[3:9]) for v in vs]
    # triángulos canónicos: [pos x3, índice de vs x3, g, t]
    T = []
    for i0, i1, i2, g, t in tris:
        c = [(pid[tuple(vs[i][0:3])], i) for i in (i0, i1, i2)]
        if c[0][0] in (c[1][0], c[2][0]) or c[1][0] == c[2][0]:
            continue
        k = min(range(3), key=lambda j: c[j][0])
        c = c[k:] + c[:k]
        T.append([c[0][0], c[1][0], c[2][0], c[0][1], c[1][1], c[2][1], g, t])
    T.sort(key=lambda r: (r[0], r[1], r[2], r[6], r[7], attr[r[3]], attr[r[4]], attr[r[5]]))
    vivo = [True] * len(T)
    inc = [set() for _ in P]
    for i, r in enumerate(T):
        for j in range(3):
            inc[r[j]].add(i)
    # cuádricas
    Q = [[0.0] * 10 for _ in P]
    for r in T:
        q = _cuadrica(P[r[0]], P[r[1]], P[r[2]])
        if q is None:
            continue
        for j in range(3):
            acc = Q[r[j]]
            for k in range(10):
                acc[k] += q[k]
    # bloqueadas
    bloq = [False] * len(P)
    for i in bloqueados:
        p = tuple(vs[i][0:3])
        if p in pid:
            bloq[pid[p]] = True
    for p in range(len(P)):
        if bloq[p]:
            continue
        atrs = {}
        for i in sorted(inc[p]):
            r = T[i]
            cl = (r[6], r[7])
            at = attr[r[3 + r.index(p, 0, 3)]]
            if atrs.setdefault(cl, at) != at:
                bloq[p] = True
        if not inc[p]:
            bloq[p] = True
    absorbidos = [[] for _ in P]
    ver = [0] * len(P)
    err2 = err_max * err_max

    def vecinos(v):
        out = set()
        for i in inc[v]:
            r = T[i]
            out.update(r[0:3])
        out.discard(v)
        return out

    heap = []

    def empujar(a, b):
        if bloq[a]:
            return
        q = [Q[a][k] + Q[b][k] for k in range(10)]
        heapq.heappush(heap, (_evaluar(q, P[b]), a, b, ver[a], ver[b]))

    for a in range(len(P)):
        for b in sorted(vecinos(a)):
            empujar(a, b)

    def probar(a, b):
        """None si no vale; si vale, (comunes, otros, atributo de b por clase)"""
        ta = sorted(inc[a])
        comunes = [i for i in ta if b in T[i][0:3]]
        otros = [i for i in ta if b not in T[i][0:3]]
        if not comunes:
            return None
        atr_b = {}
        for cl in sorted({(T[i][6], T[i][7]) for i in ta}):
            vb = [T[i][3 + T[i].index(b, 0, 3)] for i in comunes if (T[i][6], T[i][7]) == cl]
            if not vb or any(attr[x] != attr[vb[0]] for x in vb):
                return None
            atr_b[cl] = min(vb)
            # aristas de a en esta clase: ninguna con más de 2 triángulos; si a está en su borde (aristas con 1),
            # son 2 y b es una de ellas (a se desliza por el borde)
            cuenta = {}
            for i in ta:
                r = T[i]
                if (r[6], r[7]) != cl:
                    continue
                for x in r[0:3]:
                    if x != a:
                        cuenta[x] = cuenta.get(x, 0) + 1
            borde = [x for x in sorted(cuenta) if cuenta[x] == 1]
            if any(n > 2 for n in cuenta.values()) or (borde and (len(borde) != 2 or b not in borde)):
                return None
        # borde libre de cada grupo (junta todas sus texturas): solo se desliza en línea recta
        for g in sorted({T[i][6] for i in ta}):
            cuenta = {}
            for i in ta:
                if T[i][6] == g:
                    for x in T[i][0:3]:
                        if x != a:
                            cuenta[x] = cuenta.get(x, 0) + 1
            libre = [x for x in sorted(cuenta) if cuenta[x] == 1]
            if libre:
                if len(libre) != 2 or b not in libre:
                    return None
                c = libre[0] if libre[1] == b else libre[1]
                if dist2_seg(P[a], P[b], P[c]) > TOL_BORDE * TOL_BORDE:
                    return None
        na, nb = vecinos(a), vecinos(b)
        opuestos = set()
        for i in comunes:
            opuestos.update(x for x in T[i][0:3] if x != a and x != b)
        if (na & nb) != opuestos:
            return None
        pb = P[b]
        for i in otros:
            r = T[i]
            viejo = [P[r[0]], P[r[1]], P[r[2]]]
            nuevo = [pb if r[j] == a else viejo[j] for j in range(3)]
            n0 = _cruz(_sub(viejo[1], viejo[0]), _sub(viejo[2], viejo[0]))
            n1 = _cruz(_sub(nuevo[1], nuevo[0]), _sub(nuevo[2], nuevo[0]))
            if _punto(n1, n1) <= EPS_AREA or _punto(n0, n1) <= 0.0:
                return None
        for x in sorted(na - nb - {b}):
            d = _sub(pb, P[x])
            if math.sqrt(_punto(d, d)) > lim(pb, P[x]):
                return None
        # error: los absorbidos de b (con los de a y a) y de cada vecino de a, contra sus triángulos tras el colapso
        quitados = set(comunes)
        for v in [b] + sorted(na - {b}):
            fan = []
            for i in sorted(inc[v] | (set(otros) if v == b else set())):
                if i in quitados:
                    continue
                r = T[i]
                fan.append([pb if r[j] == a else P[r[j]] for j in range(3)])
            pts = absorbidos[v] + (absorbidos[a] + [P[a]] if v == b else [])
            for pt in pts:
                if not any(dist2_tri(pt, *f) <= err2 for f in fan):
                    return None
        return comunes, otros, atr_b

    while heap:
        _, a, b, va, vb = heapq.heappop(heap)
        if va != ver[a] or vb != ver[b] or not inc[a] or not inc[b]:
            continue
        res = probar(a, b)
        if res is None:
            continue
        comunes, otros, atr_b = res
        na = vecinos(a)
        for i in comunes:
            vivo[i] = False
            for x in T[i][0:3]:
                inc[x].discard(i)
        for i in otros:
            r = T[i]
            j = r.index(a, 0, 3)
            r[j] = b
            r[3 + j] = atr_b[(r[6], r[7])]
            inc[a].discard(i)
            inc[b].add(i)
        absorbidos[b] += absorbidos[a] + [P[a]]
        absorbidos[a] = []
        Q[b] = [Q[a][k] + Q[b][k] for k in range(10)]
        afectados = sorted((na | {b}) - {a})
        ver[a] += 1
        for v in afectados:
            ver[v] += 1
        for v in afectados:
            for x in sorted(vecinos(v)):
                empujar(v, x)
                empujar(x, v)
    # error final: cada absorbido contra los triángulos de su posición
    err = 0.0
    for v in range(len(P)):
        if not absorbidos[v]:
            continue
        fan = [[P[T[i][0]], P[T[i][1]], P[T[i][2]]] for i in sorted(inc[v])]
        for pt in absorbidos[v]:
            d2 = min(dist2_tri(pt, *f) for f in fan)
            err = max(err, math.sqrt(d2))
    return [(r[3], r[4], r[5], r[6], r[7]) for i, r in enumerate(T) if vivo[i]], err
