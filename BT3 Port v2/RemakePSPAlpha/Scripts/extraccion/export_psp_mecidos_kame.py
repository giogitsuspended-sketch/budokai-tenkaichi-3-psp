#!/usr/bin/env python3
"""Las 3 palmeras de Kame House (escenario 12), como las de Kami's Lookout (export_psp_mecidos.py): objetos animados que el port no exportaba.

    python3 export_psp_mecidos_kame.py <PZS3US1.AFS> <carpeta de assets>

Misma fuente y mismo formato (partes con `rota` = 4). El modelo es otro: gira sobre x en vez de z, no lleva cogollo aparte y cada copia está girada, así que cada una
tiene su malla. La malla sale de reducir_malla.py, con sus texturas. El vaivén se hace sobre z, como en el otro. Va detrás de export_psp_sencillos.py.
"""
import math, os, struct, sys
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import bt3tex  # noqa: E402
import export_psp_cielo as ec  # noqa: E402
import export_psp_arboles_giro as ag  # noqa: E402
import mipmaps_psp  # noqa: E402
import reducir_malla as rm  # noqa: E402
from objetos_mapa import paleta16  # noqa: E402
from afs_list import read_id  # noqa: E402

ESC, MECIDO, SOMBRA, MAX_PARTES = 12, 4, 3, 192
u32, u16, a16 = ec.u32, ec.u16, ec.a16
pos = lambda x: np.array([x[0] * 0.1, -x[1] * 0.1, -x[2] * 0.1])


def nodos(b, m, pista):
    """[(tiras, altura del pivote (m), giros x)]"""
    out, o, t = [], m + u32(b, m) // 4 * 4, pista
    while True:
        tam, _, fin, malla = struct.unpack_from("<4i", b, o)
        n = u16(b, t + 10)
        cl = [struct.unpack_from("<3fI3f", b, t + 16 + k * 32) for k in range(n)]
        vs, p = [], o + 0xF0
        while malla and p < o + tam:
            if u32(b, p) != 0x6C038000:
                p += 4
                continue
            c = p + 4
            k = u32(b, c + 32) & 0x7FFF
            vs.append(((u32(b, c + 36) >> 15) & 7, u32(b, c + 16), [struct.unpack_from("<4f4f2f", b, c + 52 + i * 48) for i in range(k)]))
            p = c + 52 + k * 48
        out.append((vs, -struct.unpack_from("<3f", b, o + 0x30)[1] * 0.1, [c[4] for c in cl]))
        if fin:
            return out
        o += tam
        t += 16 + n * 32


def main():
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    ruta = lambda f: os.path.join(sys.argv[2], "e%02d_%s.bin" % (ESC, f))
    d = open(ruta("obj"), "rb").read()
    np_, nl = struct.unpack_from("<2I", d, 8)
    P = [struct.unpack_from("<4fI4H5f4I", d, 32 + k * 64) for k in range(np_)]
    if any(q[7] == MECIDO for q in P):
        print("palmeras: ya estaban puestas")
        return
    f = read_id(sys.argv[1], 0x171 + ESC)
    data = u32(f, 8) // 4 * 4
    defs = [struct.unpack_from("<4i4I3f4x3f4x", f, data + u32(f, data + 12) + i * 0x40) for i in range(u32(f, data + 8))]
    b = f[u32(f, 36) // 4 * 4:u32(f, 40)]
    otex, omod, opis = struct.unpack_from("<3I", b, 16)
    objs = [(i, q[8:11], q[11:14]) for i, q in enumerate(defs) if q[2] == 1]
    N = nodos(b, omod, opis)
    if len(N) != 4 or N[3][0] or len(objs) != 3:
        raise SystemExit("palmeras: no es el modelo esperado")
    per = len(N[0][2])
    amp = [(max(g) - min(g)) / 2 for _, _, g in N[:3]]
    # ---- texturas: la de las hojas entera y la corteza a su derecha, si caben juntas
    t = b[otex:omod]
    img, cual = [], {}
    for i in range(u32(t, 0)):
        r = bt3tex.texture(t, i)
        pal = np.array([[int(c[0]), int(c[1]), int(c[2]), min(255, int(c[3]) * 2)] for c in r["colors"][:16]], float)
        cual[(int(bt3tex.entry(t, i)["tex0"]) >> 20) & 0xFFF] = i
        img.append(pal[np.asarray(r["idx"], int)])
    # ---- la malla del juego en reposo, con el hueso de cada vértice
    T, H = [], []
    for h, (vs, _, _) in enumerate(N[:3]):
        for prim, tex0, q in vs:
            for c in ec.triangulos(prim, len(q)):
                T.append([(pos(q[i]), q[i][8:10], q[i][4:7], q[i][3]) for i in c] + [cual[(tex0 >> 20) & 0xFFF]])
                H.append(h)
    A = np.array([[x[0] for x in y[:3]] for y in T])
    U = np.array([[x[1] for x in y[:3]] for y in T], float)
    C = np.array([[x[2] for x in y[:3]] for y in T], float)
    M = np.array([y[3] for y in T])
    pv = [N[k][1] for k in range(3)]
    vp, vh = A.reshape(-1, 3), np.repeat(H, 3)
    vw = np.array([x[3] for y in T for x in y[:3]])
    tam = np.linalg.norm(np.ptp(vp, 0))
    s = None
    for tol in (0.02, 0.03, 0.045, 0.06, 0.08):
        s = rm.reducir(A, U, C, M, tol * tam, minimo=60, peso_uv=0.1, peso_luz=0.01)
        if len(s[0]) <= 110:
            break
    A2, U2, C2, M2, _ = s
    # ---- una textura: 256 x 256 con la de las hojas (128 de ancho) y la corteza (128 x 128, repetida)
    ho, co = (0, 1) if img[0].shape == (256, 128, 4) else (1, 0)
    if img[ho].shape[:2] != (256, 128) or img[co].shape[:2] != (128, 128):
        raise SystemExit("palmeras: texturas %s" % [x.shape for x in img])
    im = np.concatenate([img[ho], np.concatenate([img[co], img[co]])], 1)
    ix, _, pal = paleta16(im)
    for i in range(len(U2)):
        base = np.floor(U2[i].min(0) + 1e-3)
        w = U2[i] - base
        U2[i] = np.stack([w[:, 0].clip(0.004, 0.996) / 2 + (0.5 if M2[i] == co else 0), w[:, 1] / (2 if M2[i] == co else 1)], 1)
    nom = [g for g in ("mapa_tex", "mapa_tex2") if os.path.exists(ruta(g))]
    paq = [ag.Paquete(open(ruta(g), "rb").read()) for g in nom]
    lib = [(p, k, k + (paq[0].n if j else 0)) for j, p in enumerate(paq) for k in range(p.n) if not p.e[k][5]]
    if not lib:
        raise SystemExit("palmeras: no hay sitio para la textura")
    p, k, ent = lib[0]
    em = lambda x: (x[:, ::2] | x[:, 1::2] << 4).astype(np.uint8).tobytes()
    ix = np.asarray(ix, np.uint8).reshape(256, 256)
    p.e[k], p.cambiado = [256, 256, 4, 0, 16, [em(ix)] + [em(np.asarray(m, np.uint8).reshape(256 >> z, 256 >> z)) for z, m in enumerate(mipmaps_psp.mipmaps(ix, 4, pal), 1)], pal], True
    # ---- por palmera, su malla girada: huesos del vértice del juego más cercano
    bajo, alto = vp[:, 1].min(), np.ptp(vp[:, 1])
    radio = float(np.hypot(vp[:, 0], vp[:, 2]).max())
    ce = np.array([((vp - x) ** 2).sum(1).argmin() for x in A2.reshape(-1, 3)])
    def crudo(x):
        x += bytes(-len(x) % 72)
        return x, struct.pack("<%dH" % (len(x) // 24), *range(len(x) // 24))
    lotes, tab2 = [], b""
    cab = struct.pack("<7f2I", *[y - bajo for y in pv], *amp, per / 2, 3 * len(A2), 0)
    for n, (i, ps, gi) in enumerate(objs):
        g = -math.radians(gi[1])
        cg, sg = math.cos(g), math.sin(g)
        x = b""
        for v, uv, c, q in zip(A2.reshape(-1, 3), U2.reshape(-1, 2), C2.reshape(-1, 3), ce):
            pe = [0, 0, 0]
            w = max(0, min(128, int(vw[q] * 128 + 0.5)))
            pe[vh[q]] += w
            pe[max(vh[q] - 1, 0)] += 128 - w
            x += struct.pack("<4B2f4B3f", *pe, 0, *uv, *[max(0, min(255, int(y + 0.5))) for y in c], 255, v[0] * cg + v[2] * sg, v[1] - bajo, -v[0] * sg + v[2] * cg)
        lotes += [(ent,) + crudo(cab + bytes(144 - len(cab))), (ent,) + crudo(x)]
        pie = (ps[0] * 0.1, ps[1] * 0.1 + bajo, ps[2] * 0.1)
        tab2 += struct.pack("<4fI4H5f4I", pie[0], pie[1] + alto / 2, pie[2], math.hypot(alto / 2, radio) + alto * sum(amp), nl + 2 * n, 2, i, MECIDO, 0xFFFF,
                            *pie, 2 * radio, alto, 0xFF808080, 0, 0, 0)
    N_, NL = len(objs), len(lotes)
    if np_ + N_ > MAX_PARTES:
        raise SystemExit("palmeras: demasiadas partes")
    ini = 32 + np_ * 64 + nl * 40
    lo = bytearray(d[32 + np_ * 64:ini])
    of0 = min(u32(lo, k * 40 + 8) for k in range(nl))
    nof = (32 + (np_ + N_) * 64 + (nl + NL) * 40 + 15) // 16 * 16
    for k in range(nl):
        for j in (8, 16):
            struct.pack_into("<I", lo, k * 40 + j, u32(lo, k * 40 + j) + nof - of0)
    cu = bytearray(a16(d[of0:]))
    for e, x, i in lotes:
        ov = nof + len(cu)
        cu += a16(x)
        oi = nof + len(cu)
        cu += a16(i)
        lo += struct.pack("<BBHIIIIf4f", 2, e, 0, len(x) // 24, ov, len(x) // 24, oi, 1.0, 0, 0, 0, 0)
    s = d[:8] + struct.pack("<2I", np_ + N_, nl + NL) + d[16:32] + d[32:32 + np_ * 64] + tab2 + bytes(lo)
    s += bytes(nof - len(s)) + bytes(cu)
    for g, x in [("obj", s)] + [(g, q.bytes()) for g, q in zip(nom, paq) if q.cambiado]:
        os.remove(ruta(g))   # puede ser un enlace duro a otra copia
        open(ruta(g), "wb").write(x)
    print("palmeras: %d, de %d a %d triángulos, %.1f m de alto, vaivén %s, pesos %.2f a %.2f" % (len(objs), len(A), len(A2), alto, [round(x, 3) for x in amp], vw.min(), vw.max()))


if __name__ == "__main__":
    main()
