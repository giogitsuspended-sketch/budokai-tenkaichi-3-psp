#!/usr/bin/env python3
"""Árboles de cualquier escenario, para dibujarlos como los del Yermo (arboles_mapa.py; no es del juego): el visible más
cercano de verdad y los demás como una silueta. En el Yermo de día las texturas de copa y tronco están puestas a mano;
aquí se buscan solos en el grupo 2 (sin los objetos rompibles, que llevan su propio impostor, objetos_mapa.py).

- Hoja: triángulo con una textura recortada (al menos MIN_HUECO de sus texeles no pasan la prueba de alfa).
- Tronco: pieza conexa de triángulos opacos alta y delgada (ALTO_MIN o más, ancho de ANCHO_REL x alto como mucho y
  ANCHO_MAX como mucho, MAX_TRONCO triángulos como mucho).
- Árbol: un tronco con hojas. Cada pieza conexa de hojas es del tronco más cercano en (x, z) si su centro está a menos
  de R_COPA y por encima de su pie (la hierba de alrededor se queda en el terreno). Los troncos a menos de R_JUNTOS uno de otro con la misma textura cuentan como uno (ramas).
- Especie: los árboles con los mismos triángulos por textura comparten silueta (la del más cercano al centro), 16 colores.
"""
import math

import arboles_mapa as am

MIN_HUECO = 0.15
ALTO_MIN = 15.0      # 1,5 m (unidades del juego)
ANCHO_REL = 1.2
ANCHO_MAX = 80.0
MAX_TRONCO = 500
R_COPA = 80.0
R_JUNTOS = 12.0
MIN_HOJAS = 6        # triángulos de hojas
MIN_TOTAL = 20       # triángulos: por debajo la silueta no ahorra nada
MAX_ARBOLES = 96     # escenario.rs
MAX_ESPECIES = 10


def recortadas(texturas):
    """texturas: {t: (w, h, índices (numpy), paleta RGBA bytes)} -> las que tienen huecos"""
    out = set()
    for t, (w, h, ix, pal) in texturas.items():
        hueco = [pal[i * 4 + 3] < 254 for i in range(len(pal) // 4)]
        n = sum(int((ix == i).sum()) for i, x in enumerate(hueco) if x)
        if n >= MIN_HUECO * w * h:
            out.add(t)
    return out


def _centro(tris):
    lo, hi = am._caja(tris)
    return (lo[0] + hi[0]) * 0.5, (lo[2] + hi[2]) * 0.5, lo, hi


def separar(piezas, hojas):
    """-> (resto, árboles, especie de cada árbol); los árboles, como arboles_mapa.separar"""
    if not hojas:
        return list(piezas), [], []
    ih = [i for i, (g, t, _) in enumerate(piezas) if g == 2 and t in hojas]
    io = [i for i, (g, t, _) in enumerate(piezas) if g == 2 and t not in hojas]
    troncos = []
    for c in am.componentes([piezas[i] for i in io]):
        if len(c) > MAX_TRONCO:
            continue
        idx = [io[j] for j in c]
        x, z, lo, hi = _centro([piezas[i][2] for i in idx])
        alto, ancho = hi[1] - lo[1], max(hi[0] - lo[0], hi[2] - lo[2])
        if alto >= ALTO_MIN and ancho <= min(ANCHO_REL * alto, ANCHO_MAX):
            troncos.append({"x": x, "z": z, "suelo": hi[1], "alto": alto, "idx": idx, "hojas": 0,
                            "tex": piezas[idx[0]][1]})
    # ramas: al tronco más alto de los que están juntos
    arboles = []
    for t in sorted(troncos, key=lambda t: (-t["alto"], t["idx"][0])):
        junto = next((a for a in arboles if a["tex"] == t["tex"]
                      and math.hypot(a["x"] - t["x"], a["z"] - t["z"]) < R_JUNTOS), None)
        if junto:
            junto["idx"] += t["idx"]
        else:
            arboles.append(t)
    for c in am.componentes([piezas[i] for i in ih]):
        idx = [ih[j] for j in c]
        x, z, lo, hi = _centro([piezas[i][2] for i in idx])
        mejor, dm = None, R_COPA
        for a in arboles:
            d = math.hypot(a["x"] - x, a["z"] - z)
            if d < dm and (lo[1] + hi[1]) * 0.5 < a["suelo"] - 0.15 * a["alto"]:
                mejor, dm = a, d
        if mejor is not None:
            mejor["idx"] += idx
            mejor["hojas"] += len(idx)
    arboles = [a for a in arboles if a["hojas"] >= MIN_HOJAS and len(a["idx"]) >= MIN_TOTAL]
    # si no caben, se quedan los que más triángulos tienen
    arboles.sort(key=lambda a: (-len(a["idx"]), min(a["idx"])))
    firmas, elegidos = [], []
    for a in arboles:
        por = {}
        for i in a["idx"]:
            por[piezas[i][1]] = por.get(piezas[i][1], 0) + 1
        fi = tuple(sorted(por.items()))
        if len(elegidos) == MAX_ARBOLES or (fi not in firmas and len(firmas) == MAX_ESPECIES):
            continue
        if fi not in firmas:
            firmas.append(fi)
        a["especie"] = firmas.index(fi)
        elegidos.append(a)
    elegidos.sort(key=lambda a: min(a["idx"]))
    fuera = set()
    for a in elegidos:
        a["idx"].sort()
        fuera.update(a["idx"])
        a["piezas"] = [piezas[i] for i in a.pop("idx")]
    return [p for i, p in enumerate(piezas) if i not in fuera], elegidos, [a["especie"] for a in elegidos]
