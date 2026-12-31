#!/usr/bin/env python3
"""Árboles del terreno, aparte del resto (no es del juego: el juego los dibuja con el escenario, grupo 2).

En la PSP el GE cobra ~1 µs por triángulo (Docs/escenarios/MAPA.md) y las copas son muchas tarjetas de hojas sueltas
que el simplificador no puede quitar. El port dibuja de verdad solo el árbol visible más cercano a la cámara (con la
copa aclarada) y los demás como una silueta: un rectángulo vertical que mira a la cámara con una imagen del árbol
hecha aquí (silueta()).

Piezas: (g, t, tri) con tri = 3 vértices del juego (x, y, z, r, g, b, a, s, t; y hacia abajo, unidades del juego).
- separar(): cada tronco (pieza conexa de la textura del tronco con al menos MIN_TRONCO triángulos) es un árbol; las
  piezas conexas de la copa y del tronco cuyo centro (x, z) cae a menos de R_ARBOL de un tronco son de ese árbol (del
  más cercano). Lo demás sigue en el terreno.
- aclarar(): quita de la copa las tarjetas (piezas conexas) más pegadas al eje del árbol (las de dentro, que tapan las
  de fuera) hasta dejar FRACCION_COPA de ellas.
- medidas(): eje, suelo, alto, radio horizontal y color medio de vértice de un árbol.
- silueta(): imagen de paleta (TAM_SILUETA x TAM_SILUETA) del árbol de referencia (el más cercano al centro del
  escenario) visto de lado: proyección paralela por el eje z del juego, el triángulo más cercano (z menor) delante,
  cada píxel (en su centro) el texel más cercano de su textura (s, t repetidas) si pasa la prueba de alfa del grupo 2
  (alfa de la paleta >= 254, la del port); sin color de vértice (el port lo pone por árbol, el medio). Paleta: el
  índice 0 transparente; los colores usados, ordenados; si pasan de 255, se les quitan bits bajos (1, 2...) hasta
  que quepan, y el color de cada grupo es el centro del intervalo.
Todo determinista (BT3Extractor.cs hace lo mismo, byte a byte).
"""
import math

# por escenario: (textura de la copa, textura del tronco), números de textura del modelo
TEXTURAS = {0: (19, 18)}
MIN_TRONCO = 60         # triángulos de la pieza que hace de tronco (Yermo: 83)
R_ARBOL = 80.0          # 8 m (unidades del juego) del eje del tronco
FRACCION_COPA = 1.0     # tarjetas de la copa que se quedan en el árbol de verdad (con 0,6 la copa tenía huecos;
                        # entera son ~67 triángulos más, un solo árbol)
TAM_SILUETA = 128       # píxeles de lado de la imagen de la silueta (8 bits de paleta)


def _clave(v):
    """Posición redondeada a 0,01 unidades del juego (las tiras de un mismo tronco no repiten los vértices al bit)."""
    return (math.floor(v[0] * 100.0 + 0.5), math.floor(v[1] * 100.0 + 0.5), math.floor(v[2] * 100.0 + 0.5))


def componentes(piezas):
    """Piezas conexas (comparten una posición, _clave), en el orden de su primer triángulo. -> [[índices]]"""
    padre = list(range(len(piezas)))

    def raiz(x):
        while padre[x] != x:
            padre[x] = padre[padre[x]]
            x = padre[x]
        return x

    vista = {}
    for i, (_, _, tr) in enumerate(piezas):
        for v in tr:
            p = _clave(v)
            j = vista.get(p)
            if j is None:
                vista[p] = i
            else:
                a, b = raiz(i), raiz(j)
                if a != b:
                    padre[max(a, b)] = min(a, b)
    grupos = {}
    for i in range(len(piezas)):
        grupos.setdefault(raiz(i), []).append(i)
    return [grupos[k] for k in sorted(grupos)]


def _caja(tris):
    xs = [v[0] for tr in tris for v in tr]
    ys = [v[1] for tr in tris for v in tr]
    zs = [v[2] for tr in tris for v in tr]
    return (min(xs), min(ys), min(zs)), (max(xs), max(ys), max(zs))


def separar(piezas, tex_copa, tex_tronco):
    """-> (resto, árboles). Árbol: {"x", "z": eje del tronco; "suelo": y del juego más baja del tronco (la mayor);
    "piezas": [(g, t, tri)] en el orden de entrada}."""
    cand = [i for i, (g, t, _) in enumerate(piezas) if g == 2 and t in (tex_copa, tex_tronco)]
    sub = [piezas[i] for i in cand]
    comps = [[cand[j] for j in c] for c in componentes(sub)]
    arboles = []
    for c in comps:
        if piezas[c[0]][1] == tex_tronco and len(c) >= MIN_TRONCO:
            lo, hi = _caja([piezas[i][2] for i in c])
            arboles.append({"x": (lo[0] + hi[0]) * 0.5, "z": (lo[2] + hi[2]) * 0.5, "suelo": hi[1], "idx": []})
    if not arboles:
        return list(piezas), []
    de = {}
    for c in comps:
        lo, hi = _caja([piezas[i][2] for i in c])
        cx, cz = (lo[0] + hi[0]) * 0.5, (lo[2] + hi[2]) * 0.5
        mejor, dm = None, R_ARBOL
        for k, a in enumerate(arboles):
            d = math.hypot(cx - a["x"], cz - a["z"])
            if d < dm:
                mejor, dm = k, d
        if mejor is not None:
            for i in c:
                de[i] = mejor
    resto = []
    for i, p in enumerate(piezas):
        k = de.get(i)
        if k is None:
            resto.append(p)
        else:
            arboles[k]["idx"].append(i)
    for a in arboles:
        a["piezas"] = [piezas[i] for i in a.pop("idx")]
    return resto, arboles


def aclarar(arbol, tex_copa, fraccion=FRACCION_COPA):
    """Piezas del árbol con la copa aclarada: se quedan las round(n x fraccion) tarjetas más alejadas del eje (a igual
    distancia, la primera); el resto de piezas, igual. Mismo orden que la entrada."""
    copa = [p for p in arbol["piezas"] if p[1] == tex_copa]
    comps = componentes(copa)
    quedan = int(math.floor(len(comps) * fraccion + 0.5))
    dist = []
    for k, c in enumerate(comps):
        lo, hi = _caja([copa[i][2] for i in c])
        cx, cz = (lo[0] + hi[0]) * 0.5, (lo[2] + hi[2]) * 0.5
        dist.append((-math.hypot(cx - arbol["x"], cz - arbol["z"]), k))
    dist.sort()
    fuera = set()
    for _, k in dist[quedan:]:
        fuera.update(comps[k])
    out, j = [], 0
    for p in arbol["piezas"]:
        if p[1] == tex_copa:
            if j not in fuera:
                out.append(p)
            j += 1
        else:
            out.append(p)
    return out


def medidas(arbol):
    """{"x", "z": eje; "suelo": y del juego del pie (la mayor del tronco); "alto", "radio": del árbol (unidades del
    juego); "color": (r, g, b) medio de sus vértices (128 = 1.0), redondeado}"""
    vs = [v for _, _, tr in arbol["piezas"] for v in tr]
    alto = arbol["suelo"] - min(v[1] for v in vs)
    radio = max(math.hypot(v[0] - arbol["x"], v[2] - arbol["z"]) for v in vs)
    n = float(len(vs))
    color = tuple(min(255, int(math.floor(sum(v[3 + k] for v in vs) / n + 0.5))) for k in range(3))
    return {"x": arbol["x"], "z": arbol["z"], "suelo": arbol["suelo"], "alto": alto, "radio": radio, "color": color}


def referencia(arboles):
    """Número del árbol más cercano al centro del escenario (a igual distancia, el primero)."""
    mejor, dm = 0, None
    for k, a in enumerate(arboles):
        d = a["x"] * a["x"] + a["z"] * a["z"]
        if dm is None or d < dm:
            mejor, dm = k, d
    return mejor


def _paleta(pix):
    """pix: lista de (r, g, b) o None -> (índices, paleta RGBA bytes de 256 entradas)"""
    usados = sorted({p for p in pix if p is not None})
    k = 0
    while True:
        grupos = sorted({(r >> k, g >> k, b >> k) for r, g, b in usados})
        if len(grupos) <= 255:
            break
        k += 1
    mitad = (1 << k) >> 1
    num = {c: i + 1 for i, c in enumerate(grupos)}
    idx = [0 if p is None else num[(p[0] >> k, p[1] >> k, p[2] >> k)] for p in pix]
    pal = bytearray(256 * 4)
    for c, i in num.items():
        pal[i * 4:i * 4 + 4] = bytes((min(255, (c[0] << k) + mitad), min(255, (c[1] << k) + mitad),
                                      min(255, (c[2] << k) + mitad), 255))
    return idx, bytes(pal)


def silueta(arbol, med, texturas, tam=TAM_SILUETA):
    """texturas: {t: (ancho, alto, índices [filas][columnas], paleta RGBA bytes)}. -> (índices [tam][tam], paleta)"""
    ancho_m, alto_m = 2.0 * med["radio"], med["alto"]
    x0, y0 = med["x"] - med["radio"], med["suelo"] - alto_m  # esquina de arriba a la izquierda (y del juego)
    color = [None] * (tam * tam)
    prof = [None] * (tam * tam)
    for _, t, tr in arbol["piezas"]:
        w, h, ix, pal = texturas[t]
        ps = [((v[0] - x0) / ancho_m * tam, (v[1] - y0) / alto_m * tam, v[2], v[7], v[8]) for v in tr]
        (ax, ay, az, as_, at), (bx, by, bz, bs, bt), (cx, cy, cz, cs, ct) = ps
        area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax)
        if area == 0.0:
            continue
        i0 = max(0, int(math.floor(min(ax, bx, cx))))
        i1 = min(tam - 1, int(math.floor(max(ax, bx, cx))))
        j0 = max(0, int(math.floor(min(ay, by, cy))))
        j1 = min(tam - 1, int(math.floor(max(ay, by, cy))))
        for j in range(j0, j1 + 1):
            py = j + 0.5
            for i in range(i0, i1 + 1):
                px = i + 0.5
                wa = ((bx - px) * (cy - py) - (by - py) * (cx - px)) / area
                wb = ((cx - px) * (ay - py) - (cy - py) * (ax - px)) / area
                wc = 1.0 - wa - wb
                if wa < 0.0 or wb < 0.0 or wc < 0.0:
                    continue
                z = wa * az + wb * bz + wc * cz
                k = j * tam + i
                if prof[k] is not None and z >= prof[k]:
                    continue
                s = wa * as_ + wb * bs + wc * cs
                tt = wa * at + wb * bt + wc * ct
                u = int(math.floor(s * w)) % w
                vv = int(math.floor(tt * h)) % h
                e = ix[vv][u]
                if pal[e * 4 + 3] < 254:
                    continue
                prof[k] = z
                color[k] = (pal[e * 4], pal[e * 4 + 1], pal[e * 4 + 2])
    idx, paleta = _paleta(color)
    return [idx[j * tam:(j + 1) * tam] for j in range(tam)], paleta
