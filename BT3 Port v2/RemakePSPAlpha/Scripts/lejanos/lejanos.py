#!/usr/bin/env python3
"""Rehace con Blender los modelos de lejos de los edificios, rocas y vehículos de un escenario ya exportado, y los cambia más lejos (petición del usuario, 31-12-2026).

    sh lejanos.sh <data/stages> <trabajo> <salida> <a la vez> [escenario...]       (este guion, Blender y otra vez este guion)
    python3 lejanos.py instalar <salida> <data/stages> <copia de lo de antes>

Los modelos del juego siguen dentro de e<NN>_obj.bin (`rota` 0): de ahí sale la forma (objetos_blender.py). La imagen, según el mapa (export_psp_sencillos.AJUSTES):
- pintada: con rayos, en una textura para todo el escenario y una sola capa: nada queda superpuesto. Los trozos iguales comparten sitio.
- del juego (rocas con vetas, y lo que tiene recortes): cada cara lleva la textura original que tiene debajo.
La luz va en los vértices de cada copia. LEJANIA: por cuánto se multiplican las dos distancias de cambio (1,7). Los que eran un cartel plano pasan a modelo, con
la distancia de los demás según su tamaño. No se tocan los árboles ni lo que lleva siempre el modelo del juego.
Formato: Logic/src/graficos/escenario.rs, DE_LEJOS. Un archivo ya pasado lleva la marca LOD1 en la cabecera. Claude para mofazz."""
import hashlib, json, math, os, struct, sys
import numpy as np

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(AQUI, "..", "extraccion"))
import export_psp_impostores_ciudad as ci  # noqa: E402
import export_psp_sencillos as s  # noqa: E402
import reducir_malla as rm  # noqa: E402

LEJANIA = float(os.environ.get("LEJANIA", 1.7))
PARECIDO = 13.0        # de 255: con menos diferencia media, dos trozos llevan la misma imagen
PX = 1.9209821 * 136
MARCA = b"LOD1"
ARBOLES = {2: range(6, 17)}      # árboles que ya son un modelo sencillo: se quedan como están
GIGANTES = (15,)                 # rocas de más de 200 m: pintadas quedarían borrosas
FINOS = {8: (0, 6)}              # postes: con la tolerancia de los demás salen torcidos
GRUPOS = {5: range(0, 10)}       # los que eran trozos de un solo modelo: ahora, uno por objeto


class Escenario:
    def __init__(self, stages, esc):
        self.car, self.esc = os.path.join(stages, "e%02d" % esc), esc
        self.d = open(self.ruta("obj"), "rb").read()
        if self.d[28:32] == MARCA:
            raise SystemExit("e%02d: ya estaba hecho" % esc)
        self.P, self.L = P, L = s.leer(self.d)
        self.paq = {f: s.Paquete(open(self.ruta(f), "rb").read()) for f in ("mapa_tex", "mapa_tex2") if os.path.exists(self.ruta(f))}
        self.cache = {}
        aj = dict(s.DE_SERIE, **s.AJUSTES.get(esc, {}))
        sueltos = {q[6]: k for k, q in enumerate(P) if q[7] == s.LEJOS and q[17] == 0}
        no = {*aj["deja"], *aj["fijos"], *ARBOLES.get(esc, ())}
        self.fuera = {k for k, q in enumerate(P) if q[7] == s.LEJOS and q[17] and esc in GRUPOS}
        self.tipos = []
        for k0, q in enumerate(P):
            ob = q[6]
            if q[7] != 0 or ob in no or not (ob in sueltos or q[8] != s.SIN or ob in GRUPOS.get(esc, ())):
                continue
            m = s.malla(self.d, L, q, 2)
            if m is None or len(m[0]) < s.MIN_TRI and ob not in sueltos or ob not in sueltos and (q[17] & 0xff == 8 or s.es_arbol(m, self.tex)):
                continue
            k = sueltos.get(ob)
            for t in self.tipos:
                e = s.encaje(t["m"], m)
                if e:
                    t["copias"].append((k0, k, m, e))
                    break
            else:
                c, r = s.esfera(m[0].reshape(-1, 3))
                if k is not None:
                    lejos, cerca = P[k][12] * LEJANIA, P[k][13] * LEJANIA
                else:
                    g = [x for x in self.fuera if P[x][17] >> ob & 1]
                    tam = np.ptp(m[0].reshape(-1, 3), 0).max()
                    lejos = (P[g[0]][12] if g else float(np.clip(14 + 2.2 * tam, 14, 90))) * LEJANIA + max(0.0, r - 25)
                    cerca = max((P[g[0]][13] if g else 0) * LEJANIA, 0.62 * lejos, r + 12)
                    lejos = max(lejos, cerca * 1.15)
                a = s.normales(m[0])[1]
                cala = sum(a[m[3] == e].sum() for e in set(m[3]) if (self.tex(e)[..., 3] < 128).mean() > .12) / a.sum()
                juego = cala > .1 or (aj["textura"] == "juego" or esc in GIGANTES) and ob not in aj["mano"]
                self.tipos.append(dict(m=m, d=max(5.0, cerca - r * 0.7) * (.3 if ob in FINOS.get(esc, ()) else 1), lejos=lejos, cerca=cerca, juego=juego, copias=[(k0, k, m, (np.eye(3), 1.0, np.zeros(3)))]))

    def ruta(self, f):
        return os.path.join(self.car, "e%02d_%s.bin" % (self.esc, f))

    def donde(self, e):
        a, *b = self.paq.values()
        return (a, e) if e < a.n else (b[0], e - a.n)

    def tex(self, e):
        if e not in self.cache:
            p, k = self.donde(e)
            self.cache[e] = p.rgba(k, 0) if p.e[k][5] else np.zeros((1, 1, 4))
        return self.cache[e]


def misma_forma(a, b):
    """(giro, traslación) de la malla `a` a la `b` si solo cambian la pintura y el giro (de 15 en 15 grados). None si no."""
    va, vb = (np.unique(p.reshape(-1, 3).round(2), axis=0) for p in (a, b))
    if len(a) != len(b) or abs(len(va) - len(vb)) > 0.1 * len(va):
        return None
    ca, cb = ((v.min(0) + v.max(0)) / 2 * [0, 1, 0] + v.mean(0) * [1, 0, 1] for v in (va, vb))
    for k in range(24):
        c, n = np.cos(k * np.pi / 12), np.sin(k * np.pi / 12)
        R = np.array([[c, 0, -n], [0, 1, 0], [n, 0, c]])
        t = cb - R @ ca
        if np.sqrt((((va @ R.T + t)[:, None] - vb[None]) ** 2).sum(-1).min(1)).max() < 0.012 * np.linalg.norm(np.ptp(vb, 0)):
            return R, t
    return None


def extraer(stages, esc, trabajo):
    x = Escenario(stages, esc)
    o = []
    guion = open(os.path.join(AQUI, "objetos_blender.py"), "rb").read() + repr([os.environ.get(k) for k in ("FORMA", "JUNTAS")]).encode()
    for i, t in enumerate(x.tipos):
        p = t["m"][0]
        otra = next(((j, *g) for j in range(i) if "forma" in o[j] and abs(x.tipos[j]["d"] - t["d"]) < 1 for g in [misma_forma(x.tipos[j]["m"][0], p)] if g), None)
        if otra:
            o.append(dict(como=otra[0], giro=otra[1].tolist(), mueve=otra[2].tolist()))
            continue
        p = p[rm.visibles(p, None, 220) > 0].round(3)
        n = hashlib.sha256(guion + p.tobytes() + b"%.2f" % t["d"]).hexdigest()[:20]
        o.append(dict(forma=n))
        f = os.path.join(trabajo, "formas", n + ".ent.json")
        if not os.path.exists(f):
            nombre = "e%02d objetos %s" % (esc, [x.P[c[0]][6] for c in t["copias"]])
            with open("%s.%d" % (f, os.getpid()), "w") as g:
                json.dump(dict(nombre=nombre, d=t["d"], tris=p.tolist()), g)
            os.replace("%s.%d" % (f, os.getpid()), f)
    json.dump(o, open(os.path.join(trabajo, "modelos_%02d.json" % esc), "w"))


def miniaturas(Q, ts, M, tam):
    z = 26
    at, ta = np.zeros((z * len(ts), z, 3)), np.zeros((z * len(ts), z), bool)
    s.pintar(at, ta, Q, ts, [(z, z)] * len(ts), [(0, z * i) for i in range(len(ts))], M, tam)
    return [at[z * i + 2:z * i + z - 2, 2:-2] for i in range(len(ts))]


def distintas(a, b):
    """Diferencia media, o la de su peor rincón si es mucha: una pared con puerta y otra sin ella se parecen de media."""
    d = abs(a - b).mean(2)
    n = len(d) // 4 * 4
    return max(d.mean(), d[:n, :n].reshape(n // 4, 4, n // 4, 4).mean((1, 3)).max() / 3)


def iguales(ts):
    """Por cada trozo de cualquier modelo, (el primero igual a él, si va del revés)."""
    o = []
    for i, t in enumerate(ts):
        o.append((i, False))
        for j in range(i):
            y = ts[j]
            if o[j][0] != j or abs(y.w / t.w - 1) > .06 or abs(y.h / t.h - 1) > .06 or not .7 < y.densidad / t.densidad < 1.4:
                continue
            c = [distintas(t.mini, y.mini[:, ::-1] if r else y.mini) for r in (False, True)]
            if min(c) < PARECIDO:
                o[i] = (j, c[1] < c[0])
                break
    return o


def formas(x, trabajo):
    f = json.load(open(os.path.join(trabajo, "modelos_%02d.json" % x.esc)))
    for t, y in zip(x.tipos, f):
        n = y if "forma" in y else f[y["como"]]
        Q = np.array(json.load(open(os.path.join(trabajo, "formas", n["forma"] + ".json"))), float)
        if "como" in y:
            Q = Q @ np.array(y["giro"]).T + y["mueve"]
        m = t["m"]
        t["Q"], t["tam"] = Q, float(np.linalg.norm(np.ptp(m[0].reshape(-1, 3), 0)))
        t["M"] = ci.Malla(m[0], m[1], m[2][..., :3], m[3], x.tex)


def hornear(x, tipos):
    """Pinta los modelos en una textura. Devuelve su entrada del paquete, la imagen y lo que hay que decir."""
    todos = []
    for t in tipos:
        t["ts"] = s.trozos(t["Q"])
        for y, im in zip(t["ts"], miniaturas(t["Q"], t["ts"], t["M"], t["tam"])):
            y.mini, y.densidad, y.t = im, 10 / t["d"], t      # los mismos texeles por píxel a la distancia de cambio de cada uno
        todos += t["ts"]
    igual = iguales(todos)
    suyos = [i for i, (j, _) in enumerate(igual) if i == j]
    for ancho in (256, 512):
        r = s.repartir([todos[i] for i in suyos], ancho)
        if not r:
            continue
        dens = float(np.median([math.sqrt((c[0] - 2) * (c[1] - 2) / (todos[i].w * todos[i].h)) * todos[i].t["d"] / PX for i, c in zip(suyos, r[0])]))
        if dens >= .85:
            break
    if not r:
        raise SystemExit("e%02d: demasiados trozos" % x.esc)
    caja = {i: c + d for i, c, d in zip(suyos, *r)}
    at, tapado = np.zeros((s.ALTO, ancho, 3)), np.zeros((s.ALTO, ancho), bool)
    for i in suyos:
        y = todos[i]
        s.pintar(at, tapado, y.t["Q"], [y], [caja[i][:2]], [caja[i][2:]], y.t["M"], y.t["tam"])
    for t in tipos:
        t["uv"] = np.zeros(t["Q"].shape[:2] + (2,))
    for y, (j, rev) in zip(todos, igual):
        w, h, x0, y0 = caja[j]
        st = y.st / [y.w, y.h]
        if rev:
            st = st * [-1, 1] + [1, 0]
        y.t["uv"][y.idx] = (st * [w - 2, h - 2] + [x0 + 1, y0 + 1]) / [ancho, s.ALTO]
    s.rellenar(at, ~tapado)
    pal = s.paleta(at[tapado])
    niv, a = [], at
    for _ in range(3):
        niv.append(s.indices(a, pal).tobytes())
        a = a.reshape(a.shape[0] // 2, 2, a.shape[1] // 2, 2, 3).mean((1, 3))
    pb = np.zeros((256, 4), np.uint8)
    pb[:255, :3], pb[:, 3] = pal.clip(0, 255).round(), 255
    return [ancho, s.ALTO, 8, 0, 256, niv, pb.tobytes()], at, "%d x %d, %.2f texeles por píxel" % (ancho, s.ALTO, dens)


def montar(stages, esc, trabajo, salida):
    x = Escenario(stages, esc)
    d, P, L = x.d, x.P, x.L
    if not x.tipos:
        print("e%02d: nada que rehacer" % esc)
        return
    formas(x, trabajo)
    pintados = [t for t in x.tipos if not t["juego"]]
    nuevos = {}         # parte entera -> (parte sencilla de antes, tipo, lotes)
    quitar = set(x.fuera) | {k for t in x.tipos for _, k, _, _ in t["copias"] if k is not None}
    cambian = {c[0] for t in x.tipos for c in t["copias"]}
    # lo que ya no usa nadie: el cartel o la textura de los modelos de antes. Una sombra sin textura (sin impostor) lleva un número cualquiera: no la usa
    lotes_de = lambda q: L[q[4]:q[4] + q[5]] + L[q[15]:q[15] + q[16]]
    usan = {l[1] for k, q in enumerate(P) if k not in quitar and not (q[7] == s.SOMBRA and q[8] == s.SIN) for l in lotes_de(q)} | {q[8] for k, q in enumerate(P) if k not in cambian}
    libres = sorted(({l[1] for k in quitar for l in L[P[k][4]:P[k][4] + P[k][5]]} | {P[k][8] for k in cambian}) - usan - {s.SIN})
    # las del terreno que también llevaban los modelos de antes no sobran: solo las hechas por el port (carteles y pintadas), que están tras las del juego
    libres = [e for e in libres if e not in terreno(x)]
    como, at = "texturas del juego", None
    if pintados:
        if not libres:
            raise SystemExit("e%02d: sin sitio para la textura" % esc)
        imagen, at, como = hornear(x, pintados)
        for t in pintados:
            t["de"] = np.full(len(t["Q"]), libres[0])
    for t in x.tipos:
        if t["juego"]:
            t["uv"], t["de"] = s.del_juego(t["Q"], t["M"])
    datos, puesto = bytearray(), {}
    sitios = sorted({o for l in L for o in (l[4], l[6])}) + [len(d)]
    hasta = dict(zip(sitios, sitios[1:]))

    def poner(b):
        o = len(datos)
        datos.extend(s.a16(b))
        return o

    def viejo(o):
        if o not in puesto:
            puesto[o] = poner(d[o:hasta[o]])
        return puesto[o]
    lotes, partes, copiados = [], [], {}

    def copiar(a, n):
        """Los lotes [a, a + n) de antes, una sola vez."""
        if (a, n) not in copiados:
            copiados[a, n] = len(lotes)
            for l in L[a:a + n]:
                lotes.append([*l[:4], viejo(l[4]), l[5], viejo(l[6]), *l[7:]])
        return copiados[a, n]
    for k, q in enumerate(P):
        if k in quitar:
            continue
        q = list(q)
        if k in cambian:
            q[8] = s.SIN
        elif q[7] == s.LEJOS and q[6] not in ARBOLES.get(esc, ()):
            raise SystemExit("e%02d: queda un modelo de antes" % esc)
        q[4] = copiar(q[4], q[5]) if q[5] else 0
        q[15] = copiar(q[15], q[16]) if q[16] else 0
        partes.append(q)
    colores = {q[14] for q in partes if q[7] == s.LEJOS}
    libre = (c for c in range(1000) if c not in colores)
    tris = [0, 0]
    for t in x.tipos:
        color = next(libre)
        for k0, k, m, (R, e, tr) in t["copias"]:
            q0 = P[k0]
            y = t["Q"] @ R.T * e + tr
            v = np.zeros(len(y) * 3, s.V)
            v["p"], v["uv"] = y.reshape(-1, 3), t["uv"].reshape(-1, 2)
            v["c"][:, :3], v["c"][:, 3] = s.luces(y, ci.Malla(m[0], m[1], m[2][..., :3], m[3], x.tex)).reshape(-1, 3).clip(0, 255).round(), 255
            de, l0 = np.repeat(t["de"], 3), len(lotes)
            for ent in np.unique(de):
                w = v[de == ent]
                u, i = np.unique(w, return_inverse=True)
                z = w["p"].reshape(-1, 3, 3)
                c, r = s.esfera(w["p"].astype(float))
                lotes.append([2, int(ent), 0, len(u), poner(u.tobytes()), len(w), poner(i.ravel().astype("<u2").tobytes()),
                              float(np.linalg.norm(z - np.roll(z, 1, 1), axis=-1).max()), *c, r])
            c, r = s.esfera(v["p"].astype(float))
            tapa = copiar(q0[15], q0[16]) if q0[16] else 0
            partes.append([*c, r, l0, len(np.unique(de)), q0[6], s.LEJOS, s.SIN, 0.0, 0.0, 0.0, t["lejos"], t["cerca"], color, tapa, q0[16], 0])
            tris = [tris[0] + len(m[0]), tris[1] + len(y)]
    if len(partes) > s.MAX_PARTES or len(x.tipos) > 32:
        raise SystemExit("e%02d: %d partes, %d modelos: no caben" % (esc, len(partes), len(x.tipos)))
    if pintados:
        p, k = x.donde(libres[0])
        p.e[k], p.cambiado = imagen, True
    for e in libres[1 if pintados else 0:]:
        p, k = x.donde(e)
        p.e[k], p.cambiado = p.e[k][:5] + [[], p.e[k][6]], True
    ini = (32 + 64 * len(partes) + 40 * len(lotes) + 15) // 16 * 16
    b = bytearray(d[:8] + struct.pack("<2I", len(partes), len(lotes)) + d[16:28] + MARCA)
    for q in partes:
        b += struct.pack("<4fI4H5f4I", *q)
    for l in lotes:
        l[4] += ini
        l[6] += ini
        b += struct.pack("<BBHIIIIf4f", *l)
    b += bytes(ini - len(b)) + datos
    sal = os.path.join(salida, "e%02d" % esc)
    os.makedirs(sal, exist_ok=True)
    kb = [0, 0]
    for f in ("obj", *x.paq):
        y = bytes(b) if f == "obj" else x.paq[f].bytes() if getattr(x.paq[f], "cambiado", False) else None
        r = os.path.join(sal, "e%02d_%s.bin" % (esc, f))
        if os.path.exists(r):
            os.remove(r)
        if y:
            open(r, "wb").write(y)
            kb = [kb[0] + os.path.getsize(x.ruta(f)) / 1024, kb[1] + len(y) / 1024]
    print("e%02d: %d modelos en %d objetos (%d pintados), %d -> %d triángulos; %s; %+.0f KB" % (
        esc, len(x.tipos), sum(len(t["copias"]) for t in x.tipos), len(pintados), *tris, como, kb[1] - kb[0]))
    if at is not None:
        from PIL import Image
        Image.fromarray(at.clip(0, 255).astype(np.uint8)).save(os.path.join(trabajo, "textura_%02d.png" % esc))


def terreno(x):
    """Las texturas que lleva el terreno, los árboles sueltos y lo animado."""
    o = set()
    b = open(x.ruta("mapa"), "rb").read()
    nt, nl = struct.unpack_from("<2I", b, 8)
    o |= {b[32 + 48 * nt + 40 * i + 1] for i in range(nl)}
    if os.path.exists(x.ruta("arboles")):
        b = open(x.ruta("arboles"), "rb").read()
        na, nl, sil, especies = struct.unpack_from("<4I", b, 8)
        o |= {b[32 + 48 * na + 40 * i + 1] for i in range(nl)} | set(range(sil, sil + 2 * especies + 1))
    return o


def escribir(f, y):
    """Entero o nada: si se corta, queda lo que había. El cambio de nombre no toca otras copias que sean un enlace duro."""
    os.makedirs(os.path.dirname(f), exist_ok=True)
    with open(f + ".nuevo", "wb") as g:
        g.write(y)
    os.replace(f + ".nuevo", f)


def instalar_uno(a):
    salida, stages, copia, e, f = a
    sys.path.insert(0, os.path.join(AQUI, "..", "mapas_ligeros"))
    import ligero
    low, assets = stages.rstrip("/") + "_low", os.path.join(AQUI, "..", "..", "BT3Assets", "psp", "assets")
    y = open(os.path.join(salida, e, f), "rb").read()
    if y[:4] not in (b"BT3O", b"BT3T", b"BT3E"):
        raise SystemExit("%s: no vale" % f)
    pares = [(os.path.join(stages, e, f), y, "stages")] + [(os.path.join(assets, f), y, "stages")] * os.path.isdir(assets)
    if y[:4] == b"BT3T" and os.path.exists(os.path.join(low, e, f)):
        pares.insert(0, (os.path.join(low, e, f), None, "stages_low"))
    if all(os.path.exists(g) and open(g, "rb").read() == z for g, z, _ in pares if z):       # lo último que se escribe: si está, está todo
        return f + ": ya estaba"
    for g, z, quien in pares:
        z = z or ligero.texturas(y)[0]
        c = os.path.join(copia, quien, f)
        if os.path.exists(g) and not os.path.exists(c):
            escribir(c, open(g, "rb").read())
        escribir(g, z)
    return f


def instalar(salida, stages, copia):
    """Pone lo hecho en el juego (data/stages, y sus texturas a la mitad en data/stages_low) y en los datos exportados. Lo de antes queda en `copia`.
    Se puede repetir: si se corta, no deja archivos a medias."""
    from concurrent.futures import ProcessPoolExecutor      # si un proceso muere, da error en vez de esperar para siempre
    t = [(salida, stages, copia, e, f) for e in sorted(os.listdir(salida)) for f in sorted(os.listdir(os.path.join(salida, e)))]
    with ProcessPoolExecutor(4) as p:
        for r in p.map(instalar_uno, t):
            print(r, flush=True)
    print("lejanos: %d archivos puestos; los de antes, en %s" % (len(t), copia))


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[0] == "instalar":
        instalar(*a[1:4])
        sys.exit()
    if a[0] == "extraer":
        extraer(a[1], int(a[2]), a[3])
    else:
        montar(a[1], int(a[2]), a[3], a[4])
