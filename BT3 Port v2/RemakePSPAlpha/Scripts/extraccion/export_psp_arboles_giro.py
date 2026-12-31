#!/usr/bin/env python3
"""Junta los impostores de los árboles rompibles iguales de un escenario en una sola textura con más ángulos (no es del juego).

    python3 export_psp_arboles_giro.py <carpeta con e<NN>_obj.bin y e<NN>_mapa_tex*.bin> [escenario = 5]

objetos_mapa.py hace a cada objeto una imagen de 4 vistas, y el mismo árbol girado de otra manera ya no la comparte. Aquí se busca el
giro que lleva el primero a cada uno de los demás (escalados a su alto) y todos usan una textura de 256 x 256 y 16 colores: 8 vistas a
ras de suelo (dos filas de 4) y 8 desde arriba, cada 45 grados, con la misma cuenta que objetos_mapa._pintar. En cada parte van la entrada, el
eje del tronco como pie y, en la última palabra, 8 | giro << 16 (giro en 1/65536 de vuelta): Logic/src/graficos/impostor.rs. Las imágenes
de antes se quedan vacías. Escribe en la misma carpeta; si ya está hecho, no hace nada.
"""
import math, os, struct, sys
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import rapido  # noqa: E402
from objetos_mapa import CABECEO, paleta16  # noqa: E402

VISTAS, LADO, SS = 8, 64, 2   # pocas muestras: con más, las hojas salen lisas (export_psp_sencillos.py puede pedir una)
ERROR_MAX = 0.03   # m, en un árbol de 1 m de alto: por encima no es el mismo modelo
a16 = lambda b: b + b"\0" * (-len(b) % 16)
V = np.dtype([("uv", "<f4", 2), ("c", "u1", 4), ("p", "<f4", 3)])


class Paquete:
    cambiado = False

    def __init__(self, b):
        self.n, tb = struct.unpack_from("<2I", b, 8)
        self.e = []
        for k in range(self.n):
            w, h, bits, f, c, px, pl = struct.unpack_from("<2H2BH2I", b, 16 + k * 16)
            nm = struct.unpack_from("<I", b, tb + k * 32)[0]
            of = ([px] + list(struct.unpack_from("<%dI" % nm, b, tb + k * 32 + 4))) if px else []
            self.e.append([w, h, bits, f, c, [b[o:o + (w >> z) * (h >> z) * bits // 8] for z, o in enumerate(of)], b[pl:pl + (4 << bits)] if pl else b""])

    def bytes(self):
        cu, base, ent, mip = bytearray(), 16 + self.n * 16, b"", b""
        for w, h, bits, f, c, niv, pal in self.e:
            of = []
            for x in niv:
                of.append(base + len(cu))
                cu += a16(x)
            op = base + len(cu) if pal else 0
            cu += a16(pal)
            ent += struct.pack("<2H2BH2I", w, h, bits, f, c, of[0] if of else 0, op)
            mip += struct.pack("<8I", max(len(of) - 1, 0), *(of[1:] + [0] * (8 - max(len(of), 1))))
        return b"BT3T" + struct.pack("<3I", 2, self.n, base + len(cu)) + ent + bytes(cu) + mip

    def rgba(self, k, nivel):
        w, h, bits, _, _, niv, pal = self.e[k]
        z = min(nivel, len(niv) - 1)
        r = np.frombuffer(niv[z], np.uint8)
        if bits == 4:
            r = np.stack([r & 15, r >> 4], 1).ravel()
        return np.frombuffer(pal, np.uint8).reshape(-1, 4)[r].reshape(h >> z, w >> z, 4).astype(float)


def pintar(tri, uv, col, tex, imagenes, ancho, alto, ang, cab):
    """Vista en paralelo (objetos_mapa._pintar), con SS x SS muestras por texel: color medio y parte cubierta."""
    n = LADO * SS
    rgb, prof = np.zeros((n, n, 4)), np.full((n, n), -1e18)
    sa, ca, sf, cf = math.sin(ang), math.cos(ang), math.sin(cab), math.cos(cab)
    semi = alto * 0.5 * cf + ancho * 0.5 * sf
    x, y, z = tri[..., 0], tri[..., 1] - alto * 0.5, tri[..., 2]
    ha = x * sa + z * ca
    P = np.stack([((x * ca - z * sa) / ancho + 0.5) * n, (semi - (y * cf - ha * sf)) / (2 * semi) * n, ha * cf + y * sf], -1)
    for t in range(len(tri)):
        a, b, c = P[t]
        ar = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
        i0, i1 = max(0, int(min(a[0], b[0], c[0]))), min(n - 1, int(max(a[0], b[0], c[0])))
        j0, j1 = max(0, int(min(a[1], b[1], c[1]))), min(n - 1, int(max(a[1], b[1], c[1])))
        if abs(ar) < 1e-9 or i0 > i1 or j0 > j1:
            continue
        px, py = np.meshgrid(np.arange(i0, i1 + 1) + 0.5, np.arange(j0, j1 + 1) + 0.5)
        wa = ((b[0] - px) * (c[1] - py) - (b[1] - py) * (c[0] - px)) / ar
        wb = ((c[0] - px) * (a[1] - py) - (c[1] - py) * (a[0] - px)) / ar
        w = np.stack([wa, wb, 1 - wa - wb], -1)
        pz, st = w @ P[t][:, 2], w @ uv[t]
        im = imagenes[tex[t]]
        h_, w_ = im.shape[:2]
        tx = im[np.floor(st[..., 1] * h_).astype(int) % h_, np.floor(st[..., 0] * w_).astype(int) % w_]
        pp = prof[j0:j1 + 1, i0:i1 + 1]
        ok = (w >= 0).all(-1) & (pz > pp) & (tx[..., 3] >= 128)
        pp[ok] = pz[ok]
        rgb[j0:j1 + 1, i0:i1 + 1][ok] = np.concatenate([np.minimum(255, tx[..., :3] * (w @ col[t])[..., None]), np.ones(ok.shape + (1,))], -1)[ok]
    m = rgb.reshape(LADO, SS, LADO, SS, 4).mean((1, 3))
    return m


def main():
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    print("árboles: %s" % juntar(sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 5))


def juntar(car, esc, objetos=None):
    """Una especie (la del último), o todas las de `objetos` (export_psp_sencillos.py). Devuelve lo que ha hecho."""
    if objetos is not None:
        hechas, quedan = [], set(objetos)
        while quedan:
            r, usados = especie(car, esc, quedan)
            quedan -= usados
            if r:
                hechas.append(r)
        return "; ".join(hechas) or "nada que juntar"
    return especie(car, esc, None)[0] or "nada que juntar"


def especie(car, esc, objetos):
    ruta = lambda f: os.path.join(car, "e%02d_%s.bin" % (esc, f))
    d = bytearray(open(ruta("obj"), "rb").read())
    paq = [Paquete(open(ruta(f), "rb").read()) for f in ("mapa_tex", "mapa_tex2") if os.path.exists(ruta(f))]
    donde = lambda e: (paq[0], e) if e < paq[0].n else (paq[1], e - paq[0].n)
    np_ = struct.unpack_from("<I", d, 8)[0]
    arb = []
    for k in range(np_):
        o = 32 + k * 64
        c = struct.unpack_from("<4fI4H5f4I", d, o)
        if c[7] != 0 or c[8] == 0xFFFF or c[17] != 0 or objetos is not None and c[6] not in objetos:
            continue
        P, U, C, T, R = [], [], [], [], []
        for l in range(c[4], c[4] + c[5]):
            g, e, _, nv, ov, ni, oi = struct.unpack_from("<BBHIIII", d, 32 + np_ * 64 + l * 40)
            if g != 2:
                continue
            v = np.frombuffer(d, V, nv, ov)[np.frombuffer(d, "<u2", ni, oi)].reshape(-1, 3)
            P.append(v["p"].astype(float)); U.append(v["uv"].astype(float)); C.append(v["c"][..., :3].astype(float).mean(-1) / 128); R.append(v["c"][..., :3].reshape(-1, 3).astype(float)); T += [e] * len(v)
        P, U, C = np.concatenate(P), np.concatenate(U), np.concatenate(C)
        suelo = c[10]
        pt = P.reshape(-1, 3)
        alto = pt[:, 1].max() - suelo
        eje = np.unique(pt[pt[:, 1] < suelo + 0.02 * alto].round(3), axis=0).mean(0)
        P = (P - [eje[0], suelo, eje[2]]) / alto
        arb.append(dict(o=o, ob=c[6], rgb=np.concatenate(R).mean(0), imp=c[8], P=P, U=U, C=C, T=T, alto=alto, eje=eje, suelo=suelo, pts=np.unique(P.reshape(-1, 3).round(4), axis=0)))
    if len(arb) < 2 or len({a["imp"] for a in arb}) < 2:
        return None, set(objetos or ())
    ref = arb[-1]

    def error(a, g):
        s, c = np.sin(g), np.cos(g)
        q = ref["pts"]
        r = np.stack([q[:, 0] * c + q[:, 2] * s, q[:, 1], -q[:, 0] * s + q[:, 2] * c], 1)   # el ángulo sen, cos de cada punto crece en g
        return np.median(np.sqrt(rapido.mas_cercano(r, a["pts"])[1]))

    def encajar():
        for a in arb:
            gs = np.radians(np.arange(0, 360, 2.0))
            g = gs[np.argmin([error(a, x) for x in gs])]
            for paso in (0.5, 0.1):
                gs = g + np.radians(np.arange(-5, 6) * paso)
                g = gs[np.argmin([error(a, x) for x in gs])]
            a["g"], a["e"] = g % (2 * math.pi), error(a, g)
    # solo los que son como el último (los árboles van detrás de los edificios, que sin los impostores 3D también llevan imagen)
    encajar()
    arb = [a for a in arb if a["e"] <= ERROR_MAX]
    suyos = {a["ob"] for a in arb} | {ref["ob"]}
    if len({a["imp"] for a in arb}) < 2:
        return None, suyos
    ref = arb[0]
    encajar()
    peor = max(a["e"] for a in arb)
    radio = np.hypot(ref["pts"][:, 0], ref["pts"][:, 2]).max()
    # la luz del juego depende de hacia dónde mira cada cara en el mundo: al girar no vale. Se pinta la media por altura de todos
    ys = np.concatenate([a["P"][..., 1].ravel() for a in arb])
    ls = np.concatenate([a["C"].ravel() for a in arb])
    corte = np.linspace(0, 1, 9)
    luz = np.array([ls[(ys >= b - 0.13) & (ys <= b + 0.13)].mean() for b in corte])
    ims = {e: donde(e)[0].rgba(donde(e)[1], 0) for e in set(ref["T"])}
    pinta = np.interp(ref["P"][..., 1], corte, luz)
    if objetos is not None:
        # vértice a vértice, la media de todas las copias: se va lo que depende de hacia dónde está girada cada una y quedan los claros y oscuros
        # de la copa (con la media por altura salía lisa: Wasteland, 25-12-2026)
        suma = np.zeros(ref["P"].shape[:2])
        for a in arb:
            sg, cg = np.sin(a["g"]), np.cos(a["g"])
            q, v = ref["P"].reshape(-1, 3), a["P"].reshape(-1, 3)
            q = np.stack([q[:, 0] * cg + q[:, 2] * sg, q[:, 1], -q[:, 0] * sg + q[:, 2] * cg], 1)
            n = rapido.mas_cercano(q, v)[0]
            suma += a["C"].reshape(-1)[n].reshape(suma.shape)
        pinta = suma / len(arb)
    # el color de la luz del mapa (al atardecer, naranja)
    tinte = np.mean([a["rgb"] for a in arb], 0) if objetos is not None else np.ones(3)
    tinte = tinte / tinte.mean()
    at = np.zeros((4 * LADO, 4 * LADO, 4))
    for k in range(2 * VISTAS):
        at[(k // 4) * LADO:(k // 4 + 1) * LADO, (k % 4) * LADO:(k % 4 + 1) * LADO] = pintar(
            ref["P"], ref["U"], pinta, ref["T"], ims, 2 * radio, 1.0, (k % VISTAS) * 2 * math.pi / VISTAS, CABECEO if k >= VISTAS else 0.0)
    at[..., :3] = np.minimum(at[..., :3] * tinte, 255 * at[..., 3:])
    niv, a = [], at
    for z in range(3):
        rgb = np.where(a[..., 3:] > 0, a[..., :3] / np.maximum(a[..., 3:], 1e-6), 0)
        niv.append(np.concatenate([rgb, np.where(a[..., 3:] >= (0.6, 0.5, 0.42)[z], 255.0, 0.0)], -1))
        a = a.reshape(a.shape[0] // 2, 2, a.shape[1] // 2, 2, 4).mean((1, 3))
    ix, _, pal = paleta16(niv[0])
    cols = np.frombuffer(pal, np.uint8).reshape(16, 4)[1:, :3].astype(float)
    sal = []
    for x in niv:
        i = np.where(x[..., 3] > 0, rapido.mas_cercano(x[..., :3].reshape(-1, 3), cols)[0].reshape(x.shape[:2]) + 1, 0).astype(np.uint8)
        sal.append((i[:, ::2] | i[:, 1::2] << 4).tobytes())
    ent = min(a["imp"] for a in arb)
    for e in {a["imp"] for a in arb}:
        p, k = donde(e)
        p.cambiado = True
        p.e[k] = [4 * LADO, 4 * LADO, 4, 0, 16, sal, pal] if e == ent else p.e[k][:5] + [[], p.e[k][6]]
    for a in arb:
        struct.pack_into("<H", d, a["o"] + 26, ent)
        struct.pack_into("<5f", d, a["o"] + 28, a["eje"][0], a["suelo"], a["eje"][2], 2 * radio * a["alto"], a["alto"])
        if objetos is not None:
            # la luz de su sitio respecto a la media, que es la de la textura (128 = igual)
            c = (128 * a["rgb"] / np.mean([b["rgb"] for b in arb], 0)).clip(0, 255).round().astype(int)
            struct.pack_into("<I", d, a["o"] + 48, 0xFF000000 | int(c[2]) << 16 | int(c[1]) << 8 | int(c[0]))
        struct.pack_into("<I", d, a["o"] + 60, VISTAS | int(round(a["g"] / (2 * math.pi) * 65536)) % 65536 << 16)
    antes = sum(os.path.getsize(ruta(f)) for f in ("mapa_tex", "mapa_tex2")[:len(paq)])
    for f, b in [("obj", bytes(d))] + [(f, p.bytes()) for f, p in zip(("mapa_tex", "mapa_tex2"), paq) if p.cambiado]:
        os.remove(ruta(f))   # puede ser un enlace duro a otra copia
        open(ruta(f), "wb").write(b)
    return ("%d en una textura; encaje: error %.4f de su alto como mucho; luz por altura %s; %+.0f KB" % (
        len(arb), peor, luz.round(2).tolist(), (sum(os.path.getsize(ruta(f)) for f in ("mapa_tex", "mapa_tex2")[:len(paq)]) - antes) / 1024)), suyos


if __name__ == "__main__":
    main()
