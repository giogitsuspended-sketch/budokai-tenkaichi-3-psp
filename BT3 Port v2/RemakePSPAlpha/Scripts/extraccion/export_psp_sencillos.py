#!/usr/bin/env python3
"""Modelos sencillos y sombras de los objetos rompibles de cualquier escenario, como los hechos a mano para Kami's Lookout y City Ruins (no son del juego).

    python3 export_psp_sencillos.py <carpeta de assets> <escenario> [dibujo.png]

Va detrás de export_psp_mapa.py; si ya está puesto, no hace nada. Los escenarios 5, 9, 29 y 30 tienen los suyos. Por tipo de objeto:
- Árboles (casi todo hojas recortadas) repetidos: una textura por especie con 8 + 8 vistas (export_psp_arboles_giro.py). Uno suelto se queda con su cartel.
- Lo demás (rocas, casas, torres, vehículos): la malla reducida (reducir_malla.py, solo por la forma), partida en trozos planos que se pintan
  lanzando rayos a la malla del juego. Una textura de 256 (o 512) x 256 y 256 colores para todo el escenario; las copias de un modelo comparten sus trozos.
  La luz va en los vértices de cada copia, sacada de los del juego. Sustituye a los carteles.
- Sombras: los polígonos y la textura de la sombra del juego (capa mezclada que el port no carga), los que miran hacia arriba.
Formato: partes con `rota` = 2 y 3 de e<NN>_obj.bin (Logic/src/graficos/escenario.rs, DE_LEJOS y SOMBRA).
"""
import math, os, struct, sys
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import export_psp_arboles_giro as ag  # noqa: E402
import export_psp_impostores_ciudad as ci  # noqa: E402
import reducir_malla as rm  # noqa: E402
import camion_mountain  # noqa: E402

Paquete, V, a16 = ag.Paquete, ag.V, ag.a16
SIN, LEJOS, SOMBRA, MAX_PARTES = 0xFFFF, 2, 3, 192
HECHOS = (5, 9, 29, 30)
ALTO = 256
SUBE = 0.02
MIN_TRI = 40          # por debajo el modelo del juego ya es sencillo
# lo ajustado mirando cada mapa. `textura`: "pintada" (una nueva para el mapa) o "juego" (la original, puesta en cada cara: para rocas con textura
# repetida) o los números de los objetos que llevan la del juego. `vertices`: "suyos" (los del modelo, reducir) o "movidos" (reducir_forma). `tope`: (triángulos fijos, parte de los del modelo, mínimo, máximo).
# `mano`: {objeto: módulo que lo hace a mano (camion_mountain.py)}. `fino`: error, en partes del tamaño, por debajo del que se quita todo lo que sobra aunque no se llegue al tope. `puntas`: cuánto se respetan los extremos (0 = nada). `deja`: objetos que se quedan como estaban.
# `fijos`: los que llevan siempre el modelo del juego, sin cartel (piezas que encajan con otras). `lejos`: metros fijos y por metro de tamaño a partir de los que siempre va el sencillo
DE_SERIE = dict(textura="pintada", vertices="movidos", tope=(20, 0.17, 40, 150), lejos=(10, 1.5), deja=(), fijos=(), puntas=0.0, fino=0.006, mano={})
AJUSTES = {e: dict(vertices="suyos") for e in (0, 23, 24)}
AJUSTES[2] = dict(textura=range(6, 17),   # los árboles
                  tope=(30, 0.12, 64, 210), lejos=(12, 2.0))
AJUSTES[8] = dict(textura="juego", tope=(70, 0.24, 150, 300), lejos=(16, 2.0), puntas=0.05, fino=0.0003, fijos=(3,))   # el edificio, entero
# el camión; rocas y trozos de carretera que encajan con el terreno, los del juego (43 a 85 triángulos)
AJUSTES.update({e: dict(textura="juego", tope=(80, 0.17, 90, 430), lejos=(16, 2.4), puntas=0.05, mano={12: camion_mountain}, fijos=(10, 11, 13, 14, 15, 16)) for e in (10, 33)})
AJUSTES[7] = dict(fijos=range(8, 12))   # tocones, tronco y roca: 64 a 101 triángulos en el juego
AJUSTES.update({e: dict(textura="juego", tope=(40, 0.3, 72, 230), lejos=(14, 2.2), puntas=0.05, fijos=range(9, 19)) for e in (6, 28)})   # fijos: las losas del ring
# los muros con su arbusto ya son sencillos, y al reducirlos se rompe la mata
AJUSTES.update({e: dict(textura="juego", tope=(40, 0.26, 60, 240), lejos=(14, 2.2), deja=range(0, 8)) for e in (4, 27)})
AJUSTES.update({e: dict(textura="juego", tope=(34, 0.3, 66, 170), lejos=(14, 2.2)) for e in (1, 3, 25, 26)})


def leer(d):
    np_, nl = struct.unpack_from("<2I", d, 8)
    P = [struct.unpack_from("<4fI4H5f4I", d, 32 + k * 64) for k in range(np_)]
    return P, [struct.unpack_from("<BBHIIIIf4f", d, 32 + np_ * 64 + k * 40) for k in range(nl)]


def malla(d, L, q, grupo):
    p, u, c, t = [], [], [], []
    for l in L[q[4]:q[4] + q[5]]:
        if l[0] == grupo and l[5]:
            v = np.frombuffer(d, V, l[3], l[4])[np.frombuffer(d, "<u2", l[5], l[6])].reshape(-1, 3)
            p.append(v["p"].astype(float)), u.append(v["uv"].astype(float)), c.append(v["c"].astype(float))
            t += [l[1]] * len(v)
    return (np.concatenate(p), np.concatenate(u), np.concatenate(c), np.array(t)) if p else None


def normales(P):
    n = np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0])
    a = np.linalg.norm(n, axis=1)
    return n / np.maximum(a, 1e-12)[:, None], a / 2


def es_arbol(m, tex):
    """Casi todo en texturas recortadas, y no más ancho que alto."""
    P, _, _, T = m
    a = normales(P)[1]
    hojas = sum(a[T == t].sum() for t in set(T) if (tex(t)[..., 3] < 128).mean() > 0.12) / max(a.sum(), 1e-9)
    tam = np.ptp(P.reshape(-1, 3), 0)
    return hojas > 0.75 or hojas > 0.5 and tam[1] > 0.8 * max(tam[0], tam[2])


def encaje(a, b):
    """(giro, escala, traslación) de la malla `a` a la `b` si son la misma. None si no. Los triángulos se emparejan por textura y uv: los exportadores
    no guardan el orden."""
    if len(a[0]) != len(b[0]):
        return None
    def claves(m):
        o = {}
        for i, (t, u) in enumerate(zip(m[3], np.round(m[1] * 50).astype(int))):
            g = min(range(3), key=lambda k: tuple(np.roll(u, -k, 0).ravel()))
            o.setdefault((int(t),) + tuple(np.roll(u, -g, 0).ravel()), []).append((i, g))
        return o
    ka, kb = claves(a), claves(b)
    x, y = [], []
    for k, l in ka.items():
        if len(l) == 1 and len(kb.get(k, ())) == 1:
            (i, g), (j, h) = l[0], kb[k][0]
            x.append(np.roll(a[0][i], -g, 0)), y.append(np.roll(b[0][j], -h, 0))
    if len(x) < max(4, 0.15 * len(a[0])):
        return None
    x, y = np.concatenate(x), np.concatenate(y)
    cx, cy = x.mean(0), y.mean(0)
    U, S, Vt = np.linalg.svd((x - cx).T @ (y - cy))
    R = Vt.T @ U.T
    if np.linalg.det(R) < 0:
        return None
    e = S.sum() / ((x - cx) ** 2).sum()
    t = cy - e * R @ cx
    va, vb = (np.unique(m[0].reshape(-1, 3).round(3), axis=0) for m in (a, b))
    d = np.sqrt(((va @ R.T * e + t)[:, None] - vb[None]) ** 2).sum(-1).min(1)
    return (R, e, t) if d.max() < 0.02 * np.linalg.norm(np.ptp(vb, 0)) else None


def sencilla(m, aj):
    """Los triángulos (n 3 3) de la malla reducida solo por su forma."""
    P, U, C, T = rm.limpiar(m[0], m[1], m[2][..., :3], m[3], None, 0.003)
    tam = np.linalg.norm(np.ptp(P.reshape(-1, 3), 0))
    fijos, parte, mn, mx = aj["tope"]
    tope = int(np.clip(fijos + len(P) * parte, mn, mx))
    cero = np.zeros(P.shape[:2] + (2,)), np.full(P.shape, 128.0), np.zeros(len(P), int)
    if aj["vertices"] == "movidos":
        s = rm.reducir_forma(P, aj["fino"] * tam, puntas=aj["puntas"])
        if len(s[0]) > tope:
            s = rm.reducir_forma(P, 0.08 * tam, minimo=tope, puntas=aj["puntas"])
        s = (s[0], None, None, None, s[1])
    else:
        s = rm.reducir(P, *cero, 0.013 * tam, minimo=20)
    if aj["vertices"] == "suyos" and s is not None and len(s[0]) > tope:
        # lo más barato primero, y ni uno más de los que hacen falta
        s = rm.reducir(P, *cero, 0.08 * tam, minimo=tope)
    if s is None:
        return None, 0
    Q = s[0]
    n, a = normales(Q)
    # las tapas de abajo no se ven
    base = Q[..., 1].min()
    k = (a > 1e-4) & ~((n[:, 1] < -0.8) & (Q[..., 1].max(1) < base + 0.03 * tam))
    return Q[k], s[4]


class Trozo:
    """Triángulos vecinos que miran hacia el mismo lado, sobre un plano."""
    def __init__(self, idx, st):
        self.idx, self.st = idx, st - st.min((0, 1))
        self.w, self.h = np.maximum(self.st.max((0, 1)), 1e-3)
        self.densidad = 1.0


def trozos(Q):
    n, a = normales(Q)
    # el giro que mejor alinea las paredes con los ejes
    par = abs(n[:, 1]) < 0.5
    ang = np.arctan2(n[par, 2], n[par, 0])
    g = math.atan2((np.sin(4 * ang) * a[par]).sum(), (np.cos(4 * ang) * a[par]).sum()) / 4 if par.any() else 0.0
    ejes = [np.array([math.cos(g + k * math.pi / 2), 0, math.sin(g + k * math.pi / 2)]) for k in range(4)] + [np.array([0, 1.0, 0]), np.array([0, -1.0, 0])]
    cara = np.argmax(n @ np.array(ejes).T + [0, 0, 0, 0, 0.08, -0.3], axis=1)
    _, inv = np.unique(Q.reshape(-1, 3).round(3), axis=0, return_inverse=True)
    inv = inv.reshape(-1, 3)
    lado = {}
    for i, t in enumerate(inv):
        for j in range(3):
            lado.setdefault(tuple(sorted((t[j], t[(j + 1) % 3]))), []).append(i)
    grupo = np.full(len(Q), -1)
    sal = []
    for i in range(len(Q)):
        if grupo[i] >= 0:
            continue
        pila, g_ = [i], []
        grupo[i] = len(sal)
        while pila:
            x = pila.pop()
            g_.append(x)
            for j in range(3):
                for y in lado[tuple(sorted((inv[x][j], inv[x][(j + 1) % 3])))]:
                    if grupo[y] < 0 and cara[y] == cara[i]:
                        grupo[y] = grupo[i]
                        pila.append(y)
        e = ejes[cara[i]]
        if cara[i] < 4:
            s, t = np.cross([0, 1.0, 0], e), np.array([0, -1.0, 0])
        else:
            s, t = ejes[0], ejes[1]
        sal.append(Trozo(np.array(g_), np.stack([Q[g_] @ s, Q[g_] @ t], -1)))
    return sal


def ancho_de(kb, n):
    """El de la textura: el doble cuando sobran bastantes carteles y hay muchos modelos."""
    return 512 if kb > 240 and n > 6 else 256


def colocar(cajas, W, H):
    """Cada caja (w, h), de la más alta a la más baja, donde quede más arriba sobre lo ya puesto. Sitios o None."""
    cielo = np.zeros(W, int)
    sitio = [None] * len(cajas)
    for i in sorted(range(len(cajas)), key=lambda i: (-cajas[i][1], -cajas[i][0])):
        w, h = cajas[i]
        if w > W:
            return None
        y = np.lib.stride_tricks.sliding_window_view(cielo, w).max(1)
        x = int(y.argmin())
        if y[x] + h > H:
            return None
        sitio[i] = (x, int(y[x]))
        cielo[x:x + w] = y[x] + h
    return sitio


def repartir(ts, ancho):
    """Escala común (píxeles por metro x densidad) con la que caben todos, y su sitio (con un texel de margen)."""
    lo, hi, mejor = 0.05, 64.0, None
    for _ in range(26):
        k = math.sqrt(lo * hi)
        c = [(max(3, math.ceil(t.w * t.densidad * k)) + 2, max(3, math.ceil(t.h * t.densidad * k)) + 2) for t in ts]
        s = colocar(c, ancho, ALTO)
        if s:
            lo, mejor = k, (c, s)
        else:
            hi = k
    return mejor


def paleta(rgb, n=255):
    """k-medias sobre una muestra: (n colores)."""
    x = rgb.reshape(-1, 3)
    u = np.unique((x // 4).astype(int), axis=0) * 4.0 + 2
    al = np.random.default_rng(1)
    if len(u) <= n:
        return np.concatenate([u, np.zeros((n - len(u), 3))])
    m = x[al.permutation(len(x))[:16000]]
    c = u[al.permutation(len(u))[:n]].astype(float)
    for _ in range(12):
        d = (m ** 2).sum(1)[:, None] - 2 * m @ c.T + (c ** 2).sum(1)
        k = d.argmin(1)
        s = np.stack([np.bincount(k, m[:, j], n) for j in range(3)], 1)
        q = np.bincount(k, minlength=n)
        c = np.where(q[:, None] > 0, s / np.maximum(q, 1)[:, None], m[al.integers(0, len(m), n)])
    return c


def indices(rgb, pal):
    x = rgb.reshape(-1, 3)
    o = np.zeros(len(x), np.uint8)
    for a in range(0, len(x), 8192):
        y = x[a:a + 8192]
        o[a:a + 8192] = ((y ** 2).sum(1)[:, None] - 2 * y @ pal.T + (pal ** 2).sum(1)).argmin(1)
    return o.reshape(rgb.shape[:2])


def rellenar(rgb, hueco):
    """Lo que no tiene color, del vecino."""
    for _ in range(ALTO):
        if not hueco.any() or hueco.all():
            return
        su, nu = np.zeros_like(rgb), np.zeros(hueco.shape)
        for eje in (0, 1):
            for s in (1, -1):
                r, q = np.roll(rgb * ~hueco[..., None], s, eje), np.roll(~hueco, s, eje).astype(float)
                b = (slice(None),) * eje + (0 if s == 1 else -1,)
                r[b], q[b] = 0, 0
                su += r
                nu += q
        k = hueco & (nu > 0)
        rgb[k] = su[k] / nu[k][:, None]
        hueco &= ~k


def pintar(at, tapado, Q, ts, cajas, sitios, M, tam):
    """Hornea los trozos de una malla: rayos hacia dentro desde un poco por fuera de cada triángulo."""
    n, _ = normales(Q)
    lejos = 0.06 * tam
    SS = 2
    for t, (w, h), (x0, y0) in zip(ts, cajas, sitios):
        sx, sy = (w - 2) / t.w, (h - 2) / t.h
        gx, gy = np.meshgrid((np.arange(w * SS) + 0.5) / SS, (np.arange(h * SS) + 0.5) / SS)
        s = np.stack([(gx - 1) / sx, (gy - 1) / sy], -1).reshape(-1, 2)
        col, hay = np.zeros((len(s), 3)), np.zeros(len(s), bool)
        for i, st in zip(t.idx, t.st):
            a, b, e = st
            ar = (b[0] - a[0]) * (e[1] - a[1]) - (b[1] - a[1]) * (e[0] - a[0])
            if abs(ar) < 1e-9:
                continue
            wb = ((s[:, 0] - a[0]) * (e[1] - a[1]) - (s[:, 1] - a[1]) * (e[0] - a[0])) / ar
            wc = ((b[0] - a[0]) * (s[:, 1] - a[1]) - (b[1] - a[1]) * (s[:, 0] - a[0])) / ar
            k = np.nonzero((wb >= -1e-4) & (wc >= -1e-4) & (wb + wc <= 1 + 1e-4) & ~hay)[0]
            if not len(k):
                continue
            p = np.stack([1 - wb[k] - wc[k], wb[k], wc[k]], -1) @ Q[i]
            y, c, _ = M.rayos(p + n[i] * lejos, np.repeat(-n[i][None], len(k), 0))
            col[k[y]], hay[k[y]] = c[y], True
        A = (col * hay[:, None]).reshape(h, SS, w, SS, 3).sum((1, 3))
        N = hay.reshape(h, SS, w, SS).sum((1, 3))
        rgb, hueco = A / np.maximum(N, 1)[..., None], N == 0
        rellenar(rgb, hueco)
        at[y0:y0 + h, x0:x0 + w] = rgb
        tapado[y0:y0 + h, x0:x0 + w] = True


def luces(Q, M):
    """Color de cada esquina: la luz de la malla del juego `M` justo debajo, leída con rayos cerca de la esquina y por dentro de su cara. Las esquinas del
    mismo sitio cuyas caras miran parecido la comparten, para que no se vean los triángulos."""
    n, a = normales(Q)
    tam = np.linalg.norm(np.ptp(Q.reshape(-1, 3), 0))
    cerca = np.array([(0.86, 0.07, 0.07), (0.7, 0.24, 0.06), (0.7, 0.06, 0.24), (0.55, 0.225, 0.225)])
    o = np.concatenate([cerca @ np.roll(t, -v, 0) + m * 0.06 * tam for t, m in zip(Q, n) for v in range(3)])
    hay, _, luz = M.rayos(o, np.repeat(-n, 3 * len(cerca), 0))
    hay, luz = hay.reshape(-1, len(cerca)), luz.reshape(-1, len(cerca), 3)
    k = hay.sum(1)
    L = np.where(k[:, None] > 0, (luz * hay[..., None]).sum(1) / np.maximum(k, 1)[:, None], M.C.reshape(-1, 3).mean(0))
    peso = np.repeat(a, 3) * (k > 0) + 1e-9
    qn = np.repeat(n, 3, 0)
    _, inv = np.unique(Q.reshape(-1, 3).round(3), axis=0, return_inverse=True)
    inv = inv.ravel()
    sal = np.zeros_like(L)
    for i in range(len(L)):
        s = (inv == inv[i]) & (qn @ qn[i] > 0.6)
        sal[i] = (L[s] * peso[s, None]).sum(0) / peso[s].sum()
    return sal.reshape(-1, 3, 3)


def del_juego(Q, M):
    """(uv, textura) de cada cara sencilla: las de la cara del juego que tiene debajo, extendidas a toda ella. Las esquinas del mismo sitio y textura
    que casi coinciden se juntan, para que las vetas sigan de una cara a otra."""
    n, a = normales(Q)
    tam = np.linalg.norm(np.ptp(Q.reshape(-1, 3), 0))
    B = np.array([(1 / 3, 1 / 3, 1 / 3)] + [(x, y, 1 - x - y) for x in (0.12, 0.4, 0.65) for y in (0.12, 0.4, 0.65) if x + y < 0.95])
    sal, ts = np.zeros(Q.shape[:2] + (2,)), np.zeros(len(Q), int)
    cen = M.P.mean(1)
    mn, _ = normales(M.P)
    for i, t in enumerate(Q):
        pts = B @ t
        # por los dos lados: el juego no cuida hacia dónde mira cada cara. Se queda la superficie más cercana
        (cara, vistas, d0), (c1, v1, d1) = (M.cara(pts + n[i] * z * 0.06 * tam, np.repeat(-n[i][None] * z, len(B), 0)) for z in (1, -1))
        otro = (c1 >= 0) & ((cara < 0) | (abs(d1 - 0.06 * tam) + 1e-3 * tam < abs(d0 - 0.06 * tam)))
        cara, vistas = np.where(otro, c1, cara), np.where(otro[:, None], v1, vistas)
        pts, vistas, cara = pts[cara >= 0], vistas[cara >= 0], cara[cara >= 0]
        if not len(cara):
            cara = np.array([np.argmin(((cen - t.mean(0)) ** 2).sum(1) * (2 - mn @ n[i]))])
        # la textura que más se ve y, de ella, la cara que mejor mira igual
        tx = np.bincount(M.T[cara]).argmax()
        suyas = cara[M.T[cara] == tx]
        k = max(set(suyas), key=lambda k: (suyas == k).sum() + 2 * (mn[k] @ n[i]))
        p0, e1, e2 = M.P[k, 0], M.e1[k], M.e2[k]
        G = np.linalg.pinv(np.stack([e1, e2], 1))
        en = lambda p: M.U[k, 0] + ((p - p0) @ G.T) @ np.stack([M.U[k, 1] - M.U[k, 0], M.U[k, 2] - M.U[k, 0]])
        uv = en(t)
        if len(pts):
            # sin salirse de la zona de la textura que toca de verdad: más allá puede haber otra cosa (en Dying Namek, el borde claro de las losas)
            s = M.T[cara] == tx
            a_ = en(pts[s])
            z = vistas[s] + np.round(a_ - vistas[s])
            lo, hi = z.min(0), z.max(0)
            m = 0.16 * (hi - lo) + 0.01
            uv = uv.clip(lo - m, hi + m)
        sal[i] = uv - np.floor(uv.mean(0))
        ts[i] = tx
    _, inv = np.unique(Q.reshape(-1, 3).round(3), axis=0, return_inverse=True)
    inv = inv.reshape(-1, 3)
    for v in range(inv.max() + 1):
        l = [(i, j) for i, j in zip(*np.nonzero(inv == v))]
        for i, j in l:
            otros = [sal[x, y] - np.round(sal[x, y] - sal[i, j]) for x, y in l if ts[x] == ts[i]]
            cerca = [o for o in otros if np.abs(o - sal[i, j]).max() < 0.16]
            if len(cerca) > 1:
                sal[i, j] = np.mean(cerca, 0)
    return sal, ts


def esfera(p):
    c = (p.min(0) + p.max(0)) / 2
    return c, float(np.linalg.norm(p - c, axis=1).max()) + 0.01


def main():
    if len(sys.argv) not in (3, 4):
        raise SystemExit(__doc__)
    car, esc = sys.argv[1], int(sys.argv[2])
    if esc in HECHOS:
        print("sencillos: el escenario %d tiene los suyos" % esc)
        return
    ruta = lambda f: os.path.join(car, "e%02d_%s.bin" % (esc, f))
    d = open(ruta("obj"), "rb").read()
    P, L = leer(d)
    if any(q[7] in (LEJOS, SOMBRA) for q in P):
        print("sencillos: ya estaban puestos")
        return
    nombres = [f for f in ("mapa_tex", "mapa_tex2") if os.path.exists(ruta(f))]
    antes = sum(os.path.getsize(ruta(f)) for f in nombres + ["obj"])
    paq = [Paquete(open(ruta(f), "rb").read()) for f in nombres]
    donde = lambda e: (paq[0], e) if e < paq[0].n else (paq[1], e - paq[0].n)
    cache = {}
    def tex(e):
        if e not in cache:
            p, k = donde(e)
            cache[e] = p.rgba(k, 0) if p.e[k][5] else np.zeros((1, 1, 4))
        return cache[e]
    aj = dict(DE_SERIE, **AJUSTES.get(esc, {}))
    solidos, arboles = [], []
    for k, q in enumerate(P):
        m = malla(d, L, q, 2) if q[7] == 0 and q[6] not in aj["deja"] and q[6] not in aj["fijos"] else None
        if m is None:
            continue
        if es_arbol(m, tex):
            arboles.append((k, q, m))
        elif len(m[0]) >= MIN_TRI:
            solidos.append((k, q, m))
    # ---- tipos: el mismo modelo, girado, movido o a otra escala
    tipos = []
    for k, q, m in solidos:
        for t in tipos:
            e = encaje(t["m"], m)
            if e:
                t["copias"].append((k, q, m, e))
                break
        else:
            tipos.append(dict(m=m, copias=[(k, q, m, (np.eye(3), 1.0, np.zeros(3)))]))
    todos, buenos = [], []
    a_mano = []
    for t in tipos:
        mod = aj["mano"].get(t["copias"][0][1][6])
        if mod:
            m = t["m"]
            Q, uv, im, luz = mod.modelo(m[0], m[1], m[2][..., :3], m[3], tex, rellenar)
            t.update(Q=Q, uv=uv, imagen=im, luz=luz, err=0.0, tam=float(np.linalg.norm(np.ptp(m[0].reshape(-1, 3), 0))), propia=False, ts=[])
            a_mano.append(t)
            buenos.append(t)
            continue
        Q, err = sencilla(t["m"], aj)
        if Q is None or len(Q) > 0.75 * len(t["m"][0]):
            continue
        t["Q"], t["err"], t["tam"] = Q, err, float(np.linalg.norm(np.ptp(t["m"][0].reshape(-1, 3), 0)))
        t["propia"] = aj["textura"] != "juego" and (aj["textura"] == "pintada" or t["copias"][0][1][6] not in aj["textura"])
        t["ts"] = trozos(Q) if t["propia"] else []
        # lo grande lleva menos texels por metro: se cambia más lejos
        for x in t["ts"]:
            x.densidad = 1 / t["tam"] ** 0.75
        buenos.append(t)
        todos += t["ts"]
    pintados = [t for t in buenos if t["propia"]]
    propia = bool(pintados)
    libres = sorted({P[c[0]][8] for t in buenos for c in t["copias"]} - {SIN})
    if buenos and propia and not libres:
        print("sencillos: sin sitio para la textura")
        return
    partes, sin_cartel, at = [], {k for k, q in enumerate(P) if q[7] == 0 and q[6] in aj["fijos"]}, None
    if buenos and propia:
        ancho = ancho_de(sum(sum(map(len, donde(e)[0].e[donde(e)[1]][5])) for e in libres) / 1024, len(pintados))
        cajas, sitios = repartir(todos, ancho)
        at, tapado = np.zeros((ALTO, ancho, 3)), np.zeros((ALTO, ancho), bool)
        i = 0
        for t in pintados:
            n = len(t["ts"])
            m = t["m"]
            M = ci.Malla(m[0], m[1], m[2][..., :3], m[3], tex)
            pintar(at, tapado, t["Q"], t["ts"], cajas[i:i + n], sitios[i:i + n], M, t["tam"])
            uv = np.zeros(t["Q"].shape[:2] + (2,))
            for x, (w, h), (x0, y0) in zip(t["ts"], cajas[i:i + n], sitios[i:i + n]):
                uv[x.idx] = (x.st * [(w - 2) / x.w, (h - 2) / x.h] + [x0 + 1, y0 + 1]) / [ancho, ALTO]
            t["uv"] = uv
            i += n
        rellenar(at, ~tapado)
        pal = paleta(at[tapado])
        niv, a = [], at
        for z in range(3):
            niv.append(indices(a, pal).tobytes())
            a = a.reshape(a.shape[0] // 2, 2, a.shape[1] // 2, 2, 3).mean((1, 3))
        pb = np.zeros((256, 4), np.uint8)
        pb[:255, :3], pb[:, 3] = pal.clip(0, 255).round(), 255
        ent = libres[0]
        p, k = donde(ent)
        p.e[k], p.cambiado = [ancho, ALTO, 8, 0, 256, niv, pb.tobytes()], True
        for t in pintados:
            t["de"] = np.full(len(t["Q"]), ent)
    for t in buenos:
        if not t["propia"] and "imagen" not in t:
            m = t["m"]
            t["uv"], t["de"] = del_juego(t["Q"], ci.Malla(m[0], m[1], m[2][..., :3], m[3], tex))
    # los hechos a mano, cada uno su textura, en el sitio de un cartel que sobra
    for t in a_mano:
        sobran = {P[k][8] for k in sin_cartel} | set(libres)
        sobran = sorted(sobran - {SIN} - {q[8] for k, q in enumerate(P) if k not in sin_cartel} - {x for u in buenos for x in np.unique(u.get("de", []))})
        if not sobran:
            raise SystemExit("sencillos: sin sitio para la textura de un modelo a mano")
        e, im = sobran[0], t["imagen"]
        pal = paleta(im[im[..., 3] > 0][:, :3])
        niv, a = [], np.concatenate([im[..., :3] * (im[..., 3:] > 0), (im[..., 3:] > 0).astype(float)], -1)
        for z in range(3):
            c = a[..., 3] >= 0.5
            i = indices(a[..., :3] / np.maximum(a[..., 3:], 1e-6), pal)
            niv.append(np.where(c, i, 255).astype(np.uint8).tobytes())
            a = a.reshape(a.shape[0] // 2, 2, a.shape[1] // 2, 2, 4).mean((1, 3))
        pb = np.zeros((256, 4), np.uint8)
        pb[:255, :3], pb[:255, 3] = pal.clip(0, 255).round(), 255
        p, k = donde(e)
        p.e[k], p.cambiado = [im.shape[1], im.shape[0], 8, 0, 256, niv, pb.tobytes()], True
        t["de"] = np.full(len(t["Q"]), e)
        cache.pop(e, None)
    ocupados = {int(t["de"][0]) for t in a_mano}
    if buenos:
        for n, t in enumerate(buenos):
            for k, q, m, (R, e, tr) in t["copias"]:
                x = t["Q"] @ R.T * e + tr
                v = np.zeros(len(x) * 3, V)
                v["p"], v["uv"] = x.reshape(-1, 3), t["uv"].reshape(-1, 2)
                v["c"][:, :3] = t["luz"] if "luz" in t else luces(x, ci.Malla(m[0], m[1], m[2][..., :3], m[3], tex)).reshape(-1, 3).clip(0, 255).round()
                v["c"][:, 3] = 255
                tam = np.ptp(m[0].reshape(-1, 3), 0)
                dist = float(np.clip(max(aj["lejos"][0] + aj["lejos"][1] * max(tam), t["err"] * e * 261 / 3), 14, 90))
                de = np.repeat(t["de"], 3)
                partes.append((q[6], LEJOS, SIN, [(int(x), v[de == x]) for x in np.unique(de)], dist, 0.62 * dist, n, q[15], q[16]))
                sin_cartel.add(k)
    # ---- sombras del juego
    ns = 0
    for q in P:
        m = malla(d, L, q, 5) if q[7] == 0 else None
        if m is None:
            continue
        n = normales(m[0])[0]
        for e in sorted(set(m[3])):
            im = tex(e)
            op = im[..., 3] > 24
            if not op.any():
                continue
            k = (m[3] == e) & (abs(n[:, 1]) > 0.35)
            oscuro = (im[op][:, :3].mean() / 255) * (m[2][k][..., :3].mean() / 128 if k.any() else 1)
            if not k.any() or oscuro > 0.2:
                continue
            v = np.zeros((k.sum(), 3), V)
            v["p"], v["uv"], v["c"] = m[0][k] + [0, SUBE, 0], m[1][k], m[2][k]
            v["c"][..., :3] = 0
            g = n[k][:, 1] < 0
            v[g] = v[g][:, ::-1]
            partes.append((q[6], SOMBRA, e, [(e, v.reshape(-1))], 0.0, 0.0, 0xFF808080, 0, 0))
            ns += 1
    if len(P) + len(partes) > MAX_PARTES:
        raise SystemExit("sencillos: %d partes, y caben %d" % (len(P) + len(partes), MAX_PARTES))
    # ---- carteles que sobran
    quedan = {q[8] for k, q in enumerate(P) if k not in sin_cartel}
    fuera = 0
    for e in sorted(set(libres) | {P[k][8] for k in sin_cartel} - {SIN}):
        if e not in quedan and e not in ocupados and not (buenos and propia and e == libres[0]):
            p, k = donde(e)
            p.e[k], p.cambiado = p.e[k][:5] + [[], p.e[k][6]], True
            fuera += 1
    if buenos and propia and libres[0] in quedan:
        raise SystemExit("sencillos: el sitio de la textura lo usa otro cartel")
    # ---- todo al final del archivo
    np_, nl, N, NL = len(P), len(L), len(partes), sum(len(x[3]) for x in partes)
    ini = 32 + np_ * 64 + nl * 40
    tab, lo = bytearray(d[32:32 + np_ * 64]), bytearray(d[32 + np_ * 64:ini])
    for k in sin_cartel:
        struct.pack_into("<H", tab, k * 64 + 26, SIN)
    of0 = min(l[4] for l in L)
    nof = (32 + (np_ + N) * 64 + (nl + NL) * 40 + 15) // 16 * 16
    for k, l in enumerate(L):
        struct.pack_into("<I", lo, k * 40 + 8, l[4] + nof - of0)
        struct.pack_into("<I", lo, k * 40 + 16, l[6] + nof - of0)
    cu = bytearray(a16(d[of0:]))
    sig = nl
    for ob, rota, imp, lotes, dist, cerca, color, tapa0, tapas in partes:
        for ent, v in lotes:
            u, i = np.unique(v, return_inverse=True)
            ov = nof + len(cu)
            cu += a16(u.tobytes())
            oi = nof + len(cu)
            cu += a16(i.ravel().astype("<u2").tobytes())
            t = v["p"].reshape(-1, 3, 3)
            lado = float(np.linalg.norm(t - np.roll(t, 1, 1), axis=-1).max())
            c, r = esfera(v["p"].astype(float))
            lo += struct.pack("<BBHIIIIf4f", 2, ent, 0, len(u), ov, len(v), oi, lado, *c, r)
        c, r = esfera(np.concatenate([v["p"] for _, v in lotes]).astype(float))
        tab += struct.pack("<4fI4H5f4I", *c, r, sig, len(lotes), ob, rota, imp, 0, 0, 0, dist, cerca, color, tapa0, tapas, 1 if rota == SOMBRA else 0)
        sig += len(lotes)
    b = d[:8] + struct.pack("<2I", np_ + N, nl + NL) + d[16:32] + bytes(tab) + bytes(lo)
    b += bytes(nof - len(b)) + bytes(cu)
    for f, x in [("obj", b)] + [(f, p.bytes()) for f, p in zip(nombres, paq) if p.cambiado]:
        os.remove(ruta(f))   # puede ser un enlace duro a otra copia
        open(ruta(f), "wb").write(x)
    tri = [(len(t["m"][0]), len(t["Q"])) for t in buenos for _ in t["copias"]]
    ag.SS = 1   # más nítidos, como los carteles de antes
    junta = ag.juntar(car, esc, {q[6] for _, q, _ in arboles}) if arboles else "ninguno"
    print("sencillos %d: %d modelos (%d pintados) en %d objetos, %d -> %d triángulos (de %d a %d cada uno); %d carteles fuera; %d sombras; árboles: %s; %+.0f KB" % (
        esc, len(buenos), len(pintados), len(tri), sum(x[0] for x in tri), sum(x[1] for x in tri), min([x[1] for x in tri] or [0]), max([x[1] for x in tri] or [0]), fuera, ns, junta,
        (sum(os.path.getsize(ruta(f)) for f in nombres + ["obj"]) - antes) / 1024))
    if len(sys.argv) == 4 and buenos:
        dibujar(sys.argv[3], buenos, tex, at)


def dibujar(png, buenos, tex, at):
    """Cada modelo: el del juego y el sencillo, de frente y desde arriba; y la textura."""
    from PIL import Image
    S = 128
    ag_l, ag_s = ag.LADO, ag.SS
    ag.LADO, ag.SS = S, 1
    col = 4
    fil = (len(buenos) + col - 1) // col
    z = 512 // at.shape[1] if at is not None else 1
    im = np.full((max(fil * (S * 2 + 6), 512), col * (S * 2 + 10) + 520, 3), 70.0)
    if at is not None:
        im[:256 * z, -512:] = at.repeat(z, 0).repeat(z, 1)
    for i, t in enumerate(buenos):
        P, U, C, T = t["m"]
        q = P.reshape(-1, 3)
        pie = np.array([(q[:, 0].min() + q[:, 0].max()) / 2, q[:, 1].min(), (q[:, 2].min() + q[:, 2].max()) / 2])
        an, al = 2 * np.hypot(*(q - pie)[:, [0, 2]].T).max(), np.ptp(q[:, 1])
        m = max(an, al)
        ims = {e: tex(e) for e in set(T)}
        L = luces(t["Q"], ci.Malla(P, U, C[..., :3], T, tex)).mean(-1) / 128
        for f, (ang, cab) in enumerate(((0.6, 0.25), (3.7, 0.7))):
            for j, x in enumerate((ag.pintar(P - pie, U, C[..., :3].mean(-1) / 128, T, ims, m, m, ang, cab),
                                   ag.pintar(t["Q"] - pie, t["uv"], L, t["de"] if not t["propia"] else np.zeros(len(t["Q"]), int),
                                             {e: tex(e) for e in set(t["de"])} if not t["propia"] else {0: np.concatenate([at, np.full(at.shape[:2] + (1,), 255.0)], -1)}, m, m, ang, cab))):
                y0, x0 = i // col * (S * 2 + 6) + f * S, i % col * (S * 2 + 10) + j * S
                im[y0:y0 + S, x0:x0 + S] = np.where(x[..., 3:] > 0, x[..., :3], im[y0:y0 + S, x0:x0 + S])
    ag.LADO, ag.SS = ag_l, ag_s
    Image.fromarray(im.clip(0, 255).astype(np.uint8)).save(png)


if __name__ == "__main__":
    main()
