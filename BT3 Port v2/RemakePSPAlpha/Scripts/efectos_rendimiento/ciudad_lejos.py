#!/usr/bin/env python3
"""Terreno ligero de un escenario para «Rendimiento»: lo lejano, simplificado en Blender y en pocos sectores grandes.

    python3 ciudad_lejos.py extraer <PZS3US1.AFS> <escenario> <trabajo>     -> <trabajo>/lejos_<NN>.json
    blender -b --factory-startup -P ciudad_blender.py -- <trabajo>/lejos_<NN>.json <trabajo>/hecho_<NN>.json
    python3 ciudad_lejos.py montar <PZS3US1.AFS> <escenario> <trabajo> <salida>  -> <salida>/e<NN>_mapa.bin
    python3 ciudad_lejos.py contar <a.bin> <b.bin>                           -> trabajo por cuadro de los dos mapas

El terreno del port va en teselas de 32 m y, lejos, cada una lleva dos o tres triángulos por textura: la CPU repasa mil teselas y manda una
orden por cada una. La cámara no pasa de RC_M (80 m) del centro, así que lo que está a más de R_LEJOS se puede dar en sectores que el GE
dibuja siempre tal cual (`prueba` = 0). Lo de cerca, donde se pelea, sale igual que en export_psp_mapa.py, byte a byte. Las texturas y sus
números no cambian: solo se escribe e<NN>_mapa.bin. Claude para mofazz.
"""
import contextlib, io, json, math, os, struct, sys, tempfile
import numpy as np

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(AQUI, "..", "extraccion"))
R_LEJOS = float(os.environ.get("R_LEJOS", 150))     # m
ANILLOS = [float(x) for x in os.environ.get("ANILLOS", "250,450").split(",")]   # m, donde se cortan los sectores
LADO_CERCA = float(os.environ.get("LADO_CERCA", 32))  # m: lado de los triángulos a menos de 100 m del centro (32, como siempre)
SECTORES = int(os.environ.get("SECTORES", 12))


def rho(v):
    return math.hypot(v[0], v[2]) * 0.1


def exportar(afs, esc, cambiar):
    """em.main() con la lista de trozos del terreno pasada por `cambiar(em, trozos, grupos)`; devuelve e<NN>_mapa.bin."""
    import export_psp_mapa as em
    agrupar, tesela, agrupacion, lim2 = em.agrupar, em.tesela, em.agrupacion, em.lim2
    try:
        cambiar(em)
        with tempfile.TemporaryDirectory() as d, contextlib.redirect_stdout(io.StringIO()):
            sys.argv = ["export_psp_mapa.py", afs, d, str(esc)]
            em.main()
            return open(os.path.join(d, "e%02d_mapa.bin" % esc), "rb").read()
    finally:
        em.agrupar, em.tesela, em.agrupacion, em.lim2 = agrupar, tesela, agrupacion, lim2


def lejano(p):
    g, _, tr = p
    return g == 2 and min(rho(v) for v in tr) >= R_LEJOS


def extraer(afs, esc, trabajo):
    """Los trozos lejanos: los triángulos del juego enteros si todo él está lejos; si no, sus trozos de siempre."""
    out = []

    def cambiar(em):
        partir, ag = em.subdividir, em.agrupar

        def subdividir(tri, lim, sal):
            if min(rho(v) for v in tri) >= R_LEJOS and dist_origen(tri) >= R_LEJOS:
                sal.append(tri)
            else:
                partir(tri, lim, sal)

        def agrupar(piezas, lado):
            out.extend(p for p in piezas if lejano(p))
            return ag(piezas, lado)
        em.subdividir, em.agrupar = subdividir, agrupar
        cambiar.deshacer = lambda: setattr(em, "subdividir", partir)
    try:
        exportar(afs, esc, cambiar)
    finally:
        cambiar.deshacer()
    ruta = os.path.join(trabajo, "lejos_%02d.json" % esc)
    json.dump([[t, tr] for _, t, tr in out], open(ruta, "w"))
    print("%s: %d triángulos a más de %g m" % (ruta, len(out), R_LEJOS))


def dist_origen(tri):
    """Distancia (m) en planta del centro del escenario al triángulo."""
    p = [(v[0] * 0.1, v[2] * 0.1) for v in tri]
    s = [(b[0] - a[0]) * -a[1] - (b[1] - a[1]) * -a[0] for a, b in zip(p, p[1:] + p[:1])]
    if all(x >= 0 for x in s) or all(x <= 0 for x in s):
        if any(x != 0 for x in s):
            return 0.0
    d = 1e9
    for a, b in zip(p, p[1:] + p[:1]):
        ux, uy = b[0] - a[0], b[1] - a[1]
        l2 = ux * ux + uy * uy
        k = 0 if l2 == 0 else max(0, min(1, -(a[0] * ux + a[1] * uy) / l2))
        d = min(d, math.hypot(a[0] + k * ux, a[1] + k * uy))
    return d


def sector(tr):
    cx, cz = sum(v[0] for v in tr) / 3, sum(v[2] for v in tr) / 3
    r = math.hypot(cx, cz) * 0.1
    return sum(r >= a for a in ANILLOS), int((math.atan2(cz, cx) / (2 * math.pi) + 1) % 1 * SECTORES)


def montar(afs, esc, trabajo, salida):
    nuevos = json.load(open(os.path.join(trabajo, "hecho_%02d.json" % esc)))

    def cambiar(em):
        ag, te, ac = em.agrupar, em.tesela, em.agrupacion

        def limite(a, b):      # `segura`: rho - lado - 80 > 2 x lado + 1, con un pelo de margen
            return max(10.0, (min(rho(a), rho(b)) - em.RC_M - em.C_LADO) / (em.K_LADO + 1) * 10 * 0.98)

        def agrupar(piezas, lado):
            g = ag([p for p in piezas if not lejano(p)], lado)
            for t, tr in nuevos:
                trozos = []
                em.subdividir([list(v) for v in tr], limite, trozos)
                for x in seguros(em, trozos):
                    a, s = sector(x)
                    # claves lejísimos de las teselas: cada sector, solo en su grupo
                    g.setdefault((1 << 20, (a * SECTORES + s) << 10), []).append((2, t, x))
            return g

        def tesela(piezas, nivel, entrada):
            if piezas and all(lejano(p) or p[0] == 2 and segura_lejos(em, p) for p in piezas) and es_sector(piezas):
                x = te(piezas, 1, entrada)     # nivel 1: un lote por textura
                x["nivel"] = 0
                if x["prueba"] != 0.0:
                    raise SystemExit("un sector lejano no es seguro para el GE")
                if max(len(l[2]) for l in x["lotes"]) > 2048 or max(len(l[3]) for l in x["lotes"]) > 65535:
                    raise SystemExit("lote demasiado grande")
                return x
            return te(piezas, nivel, entrada)

        ids = set()

        def es_sector(piezas):
            return id(piezas) in ids

        def agrupar2(piezas, lado):
            g = agrupar(piezas, lado)
            ids.update(id(v) for k, v in g.items() if k[0] == 1 << 20)
            return g

        def agrupacion(hijas):
            # el grupo de un solo sector es el sector
            return hijas[0] if len(hijas) == 1 and hijas[0].get("sector") else ac(hijas)

        def tesela2(piezas, nivel, entrada):
            x = tesela(piezas, nivel, entrada)
            if es_sector(piezas):
                x["sector"] = True
            return x
        em.agrupar, em.tesela, em.agrupacion = agrupar2, tesela2, agrupacion
        l2 = em.lim2
        if LADO_CERCA < 32:
            em.lim2 = lambda a, b: LADO_CERCA * 10 if min(rho(a), rho(b)) < 100 else l2(a, b)
    b = exportar(afs, esc, cambiar)
    os.makedirs(salida, exist_ok=True)
    with open(os.path.join(salida, "e%02d_mapa.bin" % esc), "wb") as f:
        f.write(b)
    print("e%02d_mapa.bin: %d bytes" % (esc, len(b)))


def seguros(em, trozos):
    """Los pocos con el lado largo en el vértice de fuera: por la mitad hasta que lo sean."""
    pila = list(trozos)
    while pila:
        t = pila.pop()
        if em.segura(t):
            yield t
            continue
        i = max(range(3), key=lambda k: math.dist(t[k][:3], t[(k + 1) % 3][:3]))
        a, b, c = t[i], t[(i + 1) % 3], t[(i + 2) % 3]
        m = [(x + y) / 2 for x, y in zip(a, b)]
        pila += [[a, m, c], [m, b, c]]


def segura_lejos(em, p):
    return em.segura(p[2])


# ---- cuenta de trabajo: el recorrido de escenario.rs (dibujar_en y agrupar) con cámaras al azar en la zona de pelea

def leer(ruta):
    b = open(ruta, "rb").read()
    _, _, nt, nl, nr = struct.unpack_from("<4s4I", b)
    T = [struct.unpack_from("<5fIHHIHHffI", b, 32 + 48 * i) for i in range(nt)]
    L = [struct.unpack_from("<BBHIIII5f", b, 32 + 48 * nt + 40 * i) for i in range(nl)]
    return T, L, nr


def contar(ruta, camaras=400):
    T, L, nr = leer(ruta)
    fy = 1.9209821; fx = fy * 9 / 16; M = 1.05
    lotes = [[l for l in L[t[8]:t[8] + t[7]] if l[0] == 2] for t in T]
    subs = [len({l[1] for l in x}) for x in lotes]
    tris = [sum(l[5] for l in x) // 3 for x in lotes]
    lim, gs, gt, gl = {}, {}, {}, {}
    for i, t in enumerate(T):
        h = range(t[5], t[5] + t[6])
        if t[6] >= 2 and not t[7] and all(T[k][6] == 0 for k in h):
            lim[i] = max([math.dist(T[k][:3], t[:3]) + (0 if T[k][11] == 0 else 2 * T[k][11] + 1 + T[k][3]) for k in h])
            gs[i], gt[i], gl[i] = len({l[1] for k in h for l in lotes[k]}), sum(tris[k] for k in h), sum(len(lotes[k]) for k in h)
    rng = np.random.default_rng(3); tot = np.zeros(6)
    for _ in range(camaras):
        a, r = rng.uniform(0, 2 * math.pi), 55 * math.sqrt(rng.random()); o = (r * math.cos(a), rng.uniform(1, 25), r * math.sin(a))
        y, p = rng.uniform(0, 2 * math.pi), math.radians(rng.normal(-3, 8)); cy, sy, cp, sp = math.cos(y), math.sin(y), math.cos(p), math.sin(p)
        c = np.zeros(6); pila = [(i, False) for i in range(nr)]
        while pila:
            i, den = pila.pop(); t = T[i]; c[0] += 1
            d = [t[k] - o[k] for k in range(3)]
            x = cy * d[0] - sy * d[2]; z1 = sy * d[0] + cy * d[2]; yy = cp * d[1] + sp * z1; w = -(cp * z1 - sp * d[1]); R = t[3]
            if not den:
                s = max((fx * abs(x) - M * w) / math.hypot(fx, M), (fy * abs(yy) - M * w) / math.hypot(fy, M))
                if w + R < .25 or s > R:
                    continue
                den = w - R > .25 and s < -R
            d2 = x * x + yy * yy + w * w
            if den and i in lim and d2 > lim[i] ** 2:
                c[1] += gs[i]; c[2] += gl[i]; c[3] += gt[i]; continue
            if t[6]:
                pila += [(k, den) for k in range(t[5], t[5] + t[6])]
            elif t[11] == 0 or d2 > (2 * t[11] + 1 + R) ** 2:
                c[1] += subs[i]; c[2] += len(lotes[i]); c[3] += tris[i]
            else:
                c[4] += 1; c[5] += len(lotes[i])
        tot += c
    tot /= camaras
    print("%-60s teselas %d lotes %d tris %d | por cuadro: nodos %.0f listas %.0f dibujos %.0f triángulos %.0f teselas por CPU %.1f (lotes %.0f)"
          % (ruta[-60:], len(T), len(L), sum(l[5] for l in L) // 3, *tot))


def main():
    a = sys.argv[1:]
    if a[0] == "extraer":
        extraer(a[1], int(a[2]), a[3])
    elif a[0] == "montar":
        montar(a[1], int(a[2]), a[3], a[4])
    else:
        for r in a[1:]:
            contar(r)


if __name__ == "__main__":
    main()
