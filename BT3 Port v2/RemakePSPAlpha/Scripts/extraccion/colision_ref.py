#!/usr/bin/env python3
"""Modelo de referencia de las consultas de colisión del port (Logic/src/combate/colision.rs) sobre e<NN>_col.bin.

Unidades del port (m, Y arriba). Los algoritmos son los del juego (Docs/escenarios/COLISIONES_DISENO.md):
- suelo: StgGround_Probe / StgGround_TestTri (eft_det_a.c): bajo (x, z), de los triángulos sólidos que miran hacia
  arriba, el más alto que quede por debajo de y_desde.
- mover_esfera: StgCol_UpdateFighter / StgCol_SplitStep / StgCol_PushCb / StgCol_PushSphere (eft_det_b.c): pasos
  de radio / 2 como mucho; tras cada paso, cada triángulo sólido que toca la esfera la empuja hasta dejar su punto
  más cercano en la superficie.
- barrer_esfera: ColSweep_TestTri (col_b.c): solo las caras de frente (dir . n < -0.001); cara (si el centro está a
  más de un radio delante), esquinas y aristas; el primer contacto.
No es del juego: el orden en que se prueban los triángulos (el de la rejilla, no el del árbol de cajas) y, si el
centro coincide con el punto de contacto, el empuje por la normal (el juego dividiría por 0).

    python3 colision_ref.py <e00_col.bin> rejilla        # suelo en 41 x 41 puntos (para test_colision_cruce.py)
    python3 colision_ref.py <e00_col.bin> buscar         # lugares para las pruebas del simulador
"""
import math, struct, sys

NO_SOLIDO = 0x08000000
NO_CAMARA = 0x04000060  # StgCol_SweepCb salta tambien 0x40 y 0x20
INF = float("inf")


class Tri:
    __slots__ = ("v", "flags", "n", "d", "ymin")


class Col:
    def celdas_de_caja(self, x0, z0, x1, z1):
        c = self.celda
        i0 = max(0, int(math.floor((x0 - self.ox) / c)))
        i1 = min(self.cx - 1, int(math.floor((x1 - self.ox) / c)))
        j0 = max(0, int(math.floor((z0 - self.oz) / c)))
        j1 = min(self.cz - 1, int(math.floor((z1 - self.oz) / c)))
        return [j * self.cx + i for j in range(j0, j1 + 1) for i in range(i0, i1 + 1)]

    def lista(self, c):
        p, n = self.celdas[c]
        return self.indices[p:p + n]

    def candidatos(self, x0, z0, x1, z1):
        vistos, r = set(), []
        for c in self.celdas_de_caja(x0, z0, x1, z1):
            for k in self.lista(c):
                if k not in vistos:
                    vistos.add(k)
                    r.append(k)
        return r

    def puntos(self, k):
        return [self.verts[i] for i in self.tris[k].v]


def cargar(b):
    if b[:4] != b"BT3C":
        raise ValueError("no es BT3C")
    ver, nv, nt, cx, cz, ni = struct.unpack_from("<6I", b, 4)
    if ver != 1:
        raise ValueError("versión %d" % ver)
    col = Col()
    col.celda, col.ox, col.oz, col.radio, col.techo, col.suelo = struct.unpack_from("<6f", b, 28)
    col.cx, col.cz = cx, cz
    o = 64
    col.verts = [struct.unpack_from("<3f", b, o + i * 12) for i in range(nv)]
    o += nv * 12
    col.tris = []
    for i in range(nt):
        v0, v1, v2, _, fl, nx, ny, nz, d, ymin = struct.unpack_from("<3HHI5f", b, o + i * 32)
        t = Tri()
        t.v, t.flags, t.n, t.d, t.ymin = (v0, v1, v2), fl, (nx, ny, nz), d, ymin
        col.tris.append(t)
    o += nt * 32
    col.celdas = [struct.unpack_from("<IH", b, o + i * 8) for i in range(cx * cz)]
    o += cx * cz * 8
    col.indices = list(struct.unpack_from("<%dH" % ni, b, o))
    return col


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def add(a, b):
    return (a[0] + b[0], a[1] + b[1], a[2] + b[2])


def mul(a, s):
    return (a[0] * s, a[1] * s, a[2] * s)


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


# ---- suelo

def _suelo_tri(col, k, x, z, y_desde, mejor):
    t = col.tris[k]
    if t.flags & NO_SOLIDO or t.n[1] <= 1e-6:
        return None
    a, b, c = col.puntos(k)
    # dentro visto desde arriba (StgGround_TestTri, tolerancia 0.001 unidades del juego al cuadrado = 1e-5 m²),
    # sea cual sea el sentido de los vértices
    e = [(b[0] - a[0]) * (z - a[2]) - (b[2] - a[2]) * (x - a[0]),
         (c[0] - b[0]) * (z - b[2]) - (c[2] - b[2]) * (x - b[0]),
         (a[0] - c[0]) * (z - c[2]) - (a[2] - c[2]) * (x - c[0])]
    if not (all(v >= -1e-5 for v in e) or all(v <= 1e-5 for v in e)):
        return None
    y = (t.d - t.n[0] * x - t.n[2] * z) / t.n[1]
    if y < y_desde and y > mejor:
        return y
    return None


def suelo(col, x, z, y_desde):
    if not (col.ox <= x < col.ox + col.cx * col.celda and col.oz <= z < col.oz + col.cz * col.celda):
        return None
    c = col.celdas_de_caja(x, z, x, z)[0]
    return _suelo_de(col, col.lista(c), x, z, y_desde)


def suelo_fuerza_bruta(col, x, z, y_desde):
    return _suelo_de(col, range(len(col.tris)), x, z, y_desde)


def _suelo_de(col, ks, x, z, y_desde):
    mejor, n = -INF, None
    for k in ks:
        y = _suelo_tri(col, k, x, z, y_desde, mejor)
        if y is not None:
            mejor, n = y, col.tris[k].n
    return None if n is None else (mejor, n)


# ---- esfera contra triángulo

def mas_cercano(p, a, b, c):
    """Punto del triángulo más cercano a p (Ericson, Real-Time Collision Detection 5.1.5)."""
    ab, ac, ap = sub(b, a), sub(c, a), sub(p, a)
    d1, d2 = dot(ab, ap), dot(ac, ap)
    if d1 <= 0 and d2 <= 0:
        return a
    bp = sub(p, b)
    d3, d4 = dot(ab, bp), dot(ac, bp)
    if d3 >= 0 and d4 <= d3:
        return b
    vc = d1 * d4 - d3 * d2
    if vc <= 0 and d1 >= 0 and d3 <= 0:
        return add(a, mul(ab, d1 / (d1 - d3)))
    cp = sub(p, c)
    d5, d6 = dot(ab, cp), dot(ac, cp)
    if d6 >= 0 and d5 <= d6:
        return c
    vb = d5 * d2 - d1 * d6
    if vb <= 0 and d2 >= 0 and d6 <= 0:
        return add(a, mul(ac, d2 / (d2 - d6)))
    va = d3 * d6 - d5 * d4
    if va <= 0 and (d4 - d3) >= 0 and (d5 - d6) >= 0:
        return add(b, mul(sub(c, b), (d4 - d3) / ((d4 - d3) + (d5 - d6))))
    den = va + vb + vc
    v, w = vb / den, vc / den
    return add(a, add(mul(ab, v), mul(ac, w)))


def mover_esfera(col, desde, hasta, radio):
    delta = sub(hasta, desde)
    dist = math.sqrt(dot(delta, delta))
    n = int(dist / (radio * 0.5)) if radio > 0 else 0
    if n == 0:
        pasos, paso = 1, delta
    else:
        pasos, paso = n + 1, mul(delta, 1.0 / (n + 1))
    p = tuple(desde)
    toco = False
    r2 = radio * radio
    for _ in range(pasos):
        p = add(p, paso)
        m = radio + 1.1
        for k in col.candidatos(p[0] - m, p[2] - m, p[0] + m, p[2] + m):
            t = col.tris[k]
            if t.flags & NO_SOLIDO:
                continue
            q = mas_cercano(p, *col.puntos(k))
            d = sub(p, q)
            l2 = dot(d, d)
            if l2 > r2:
                continue
            l = math.sqrt(l2)
            if l > 1e-9:
                p = add(p, mul(d, (radio - l) / l))
            else:
                p = add(p, mul(t.n, radio))
            toco = True
    return (p if toco else tuple(hasta)), toco


def dentro(p, a, b, c, n):
    """¿p (en el plano) dentro del triángulo? (ColTri_ContainsPoint, bordes incluidos)."""
    for u, v in ((a, b), (b, c), (c, a)):
        if dot(n, _cruz(sub(v, u), sub(p, u))) < -1e-7:
            return False
    return True


def _cruz(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def _barrer_tri(col, k, p, u, r):
    """Distancia que recorre la esfera (centro p, dirección unitaria u, radio r) hasta tocar el triángulo k."""
    t = col.tris[k]
    dn = dot(u, t.n)
    if dn > -0.001:
        return INF
    h = dot(t.n, p) - t.d
    if h < -r:
        return INF
    a, b, c = col.puntos(k)
    mejor = INF
    if h > r:
        s = (h - r) / -dn
        if dentro(add(p, mul(u, s)), a, b, c, t.n):
            mejor = s
    for v in (a, b, c):  # esquinas: |p + u s - v| = r, la raíz menor, no negativa
        m = sub(p, v)
        bb, cc = dot(m, u), dot(m, m) - r * r
        disc = bb * bb - cc
        if disc < 0:
            continue
        s = -bb - math.sqrt(disc)
        if s >= 0 and s < mejor:
            mejor = s
    for e0, e1 in ((a, b), (b, c), (c, a)):  # aristas: cilindro de radio r alrededor del lado
        e = sub(e1, e0)
        ee = dot(e, e)
        if ee < 1e-12:
            continue
        m = sub(p, e0)
        up = sub(u, mul(e, dot(u, e) / ee))
        mp = sub(m, mul(e, dot(m, e) / ee))
        A = dot(up, up)
        if A < 1e-12:
            continue
        B = dot(mp, up)
        C = dot(mp, mp) - r * r
        disc = B * B - A * C
        if disc < 0:
            continue
        s = (-B - math.sqrt(disc)) / A
        if s < 0:
            continue
        q = dot(sub(add(p, mul(u, s)), e0), e) / ee
        if 0.0 <= q <= 1.0 and s <= mejor:
            mejor = s
    return mejor


def barrer_esfera(col, a, b, radio, camara):
    d = sub(b, a)
    L = math.sqrt(dot(d, d))
    if L < 1e-9:
        return None
    u = mul(d, 1.0 / L)
    m = radio + 0.1
    mejor = INF
    for k in col.candidatos(min(a[0], b[0]) - m, min(a[2], b[2]) - m, max(a[0], b[0]) + m, max(a[2], b[2]) + m):
        t = col.tris[k]
        if t.flags & NO_SOLIDO or (camara and t.flags & NO_CAMARA):
            continue
        s = _barrer_tri(col, k, a, u, radio)
        if s < mejor:
            mejor = s
    if mejor > L:
        return None
    return mejor / L, add(a, mul(u, mejor))


def main():
    col = cargar(open(sys.argv[1], "rb").read())
    orden = sys.argv[2] if len(sys.argv) > 2 else "rejilla"
    if orden == "rejilla":
        for j in range(41):
            for i in range(41):
                x, z = -100.0 + 5.0 * i, -100.0 + 5.0 * j
                s = suelo(col, x, z, 50.0)
                print("%.1f %.1f %s" % (x, z, "-" if s is None else "%.4f" % s[0]))
    elif orden == "buscar":
        # paredes empinadas (más de 60 grados) dentro del radio jugable y laderas de 15-30 grados
        paredes, laderas = [], []
        for k, t in enumerate(col.tris):
            a, b, c = col.puntos(k)
            cen = mul(add(a, add(b, c)), 1 / 3)
            r = math.hypot(cen[0], cen[2])
            area = 0.5 * math.sqrt(dot(_cruz(sub(b, a), sub(c, a)), _cruz(sub(b, a), sub(c, a))))
            if r < 100 and abs(t.n[1]) < 0.5 and area > 2.0:
                paredes.append((area, k, cen, t.n))
            if r < 60 and 0.85 < t.n[1] < 0.97 and area > 4.0:
                laderas.append((area, k, cen, t.n))
        for nombre, l in (("pared", paredes), ("ladera", laderas)):
            for area, k, cen, n in sorted(l, reverse=True)[:12]:
                print("%s tri %d centro (%.2f, %.2f, %.2f) normal (%.2f, %.2f, %.2f) area %.1f ymin %.2f"
                      % (nombre, k, cen[0], cen[1], cen[2], n[0], n[1], n[2], area, col.tris[k].ymin))


if __name__ == "__main__":
    main()
