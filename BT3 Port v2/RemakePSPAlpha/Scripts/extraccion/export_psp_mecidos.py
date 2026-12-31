#!/usr/bin/env python3
"""Las palmeras de Kami's Lookout (escenario 5): los objetos animados del escenario, que se mecen (StgModel_DrawAnims, src/battle/stgm_a.c).

    python3 export_psp_mecidos.py <PZS3US1.AFS> <carpeta de assets>

Fuente: miembro 9 del archivo del escenario (StgModel_BindAnims, stg_d_b.c), por animación un archivo de texturas, un modelo (cadena de
Vu1Node, include/sys/vu1_packet.h) y su pista. Cada objeto con StgObjDef.anim lo dibuja en pos / rot mientras está entero; su versión entera en el
modelo del escenario es un triángulo de relleno bajo el suelo. Vértices: dos matrices por peso (src/vu1/prog8.vsm).

Añade a e05_obj.bin una parte por objeto con `rota` = 4 (Logic/src/graficos/escenario.rs, MECIDO), todas con los mismos lotes:
    0       huesos: 6 vértices de 24 B que son en realidad 3 x f32 altura de los pivotes (m), 3 x f32 giro máximo de los tres huesos (rad),
            f32 pasos de 30 Hz por vaivén, u32 vértices del lote 1, y ceros
    1       tronco y hojas: vértices de 28 B del GE (3 pesos u8, 128 = 1, relleno, 2 x f32 uv, u32 color, 3 x f32 posición desde el pie), en
            triángulos sueltos, repartidos en trozos de 24 B para que el lector los copie tal cual
y a los paquetes de texturas, una con las dos del modelo. La malla es una versión de muy pocos triángulos (`sencilla`), sin impostor. Va detrás de export_psp_arboles_giro.py (que deja sitios libres).
"""
import math, os, struct, sys
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import bt3tex  # noqa: E402
import export_psp_cielo as ec  # noqa: E402
import mipmaps_psp  # noqa: E402
import export_psp_arboles_giro as ag  # noqa: E402
from objetos_mapa import paleta16  # noqa: E402
from afs_list import read_id  # noqa: E402

MECIDO, NLOTES, MAX_PARTES = 4, 2, 128
XC = 170   # columna de la textura de la hoja donde va la corteza: las hojas van de u = -0.12 a 0.63
u32, u16, a16 = ec.u32, ec.u16, ec.a16


def nodos(b, m, pista):
    """[(verts [(prim, tex0, [(x y z w, rgba, s t)])], pivote y, giros z)] de los nodos del modelo."""
    out, o, t = [], m + u32(b, m) // 4 * 4, pista
    while True:
        tam, pop, fin, malla = struct.unpack_from("<4i", b, o)
        pos = struct.unpack_from("<3f", b, o + 0x30)
        n = u16(b, t + 10)
        cl = [struct.unpack_from("<3fI3f", b, t + 16 + k * 32) for k in range(n)]
        if (pop and not fin) or max(abs(pos[0]), abs(pos[2])) > 1e-3 or any(max(abs(c[4]), abs(c[5])) > 1e-3 for c in cl) or [c[3] for c in cl] != list(range(n)):
            raise SystemExit("mecidos: el modelo no es una cadena vertical que gira en un plano")
        vs, p = [], o + 0xF0
        while malla and p < o + tam:
            if u32(b, p) != 0x6C038000:
                p += 4
                continue
            c = p + 4
            k = u32(b, c + 32) & 0x7FFF
            vs.append(((u32(b, c + 36) >> 15) & 7, u32(b, c + 16), [struct.unpack_from("<4f4f2f", b, c + 52 + i * 48) for i in range(k)]))
            p = c + 52 + k * 48
        out.append((vs, pos[1], [c[6] for c in cl]))
        if fin:
            return out
        o += tam
        t += 16 + n * 32


def sencilla(N, amp, cual):
    """La palmera en muy pocos triángulos (petición del usuario, 25-12-2026), medida sobre la del juego:
    - tronco: prisma de tres lados con anillos abajo, donde acaba el pie, en los dos pivotes y arriba. La textura va y vuelve: en su borde
      tiene un trozo verde que se vería al repetirla;
    - hoja: una cometa de 4 triángulos: base, punta, centro del nervio y los dos lados a media hoja. Guarda el arco y el pliegue; los lados van
      más allá de la hoja, donde la textura es transparente, para que la cometa no le corte las puntas."""
    pos = lambda x: np.array([x[0] * 0.1, -x[1] * 0.1, -x[2] * 0.1])
    formato = lambda t: cual[(t >> 20) & 0xFFF]
    juego = sum(len({q[i][:3] for i in c}) == 3 for vs, _, _ in N for prim, _, q in vs for c in ec.triangulos(prim, len(q)))
    tronco = np.array([list(pos(x)) + [x[4], x[8]] for vs, _, _ in N for _, t, q in vs if formato(t) == 0 for x in q])
    hojas = [q for _, t, q in N[2][0] if formato(t) == 1]
    bases = [q for _, t, q in N[3][0] if formato(t) == 1]
    tri = {0: [], 1: []}
    ys = tronco[:, 1]
    p1, p2 = -N[1][1] * 0.1, -N[2][1] * 0.1
    codo = np.unique(ys[ys > ys.min() + 0.5].round(2))[0]
    u0, u1 = tronco[:, 4].min(), tronco[:, 4].max()
    ani = []
    for y, v, (ha, w, hb) in ((ys.min(), -0.02, (0, 1.0, 0)), (codo, -0.23, (0, 1.0, 0)), (p1, -0.98, (0, 0.5, 1)), (p2, -0.12, (1, 0.5, 2)), (ys.max(), -0.98, (2, 1.0, 2))):
        q = tronco[abs(ys - y) < 0.06]
        r = np.median(np.hypot(q[:, 0], q[:, 2])) * 1.15   # tres lados por dentro del círculo se ven más finos
        ani.append([((u0 + (u1 - u0) * k / 3, v), [q[:, 3].mean()] * 3, (r * math.sin(k * 2 * math.pi / 3), float(y), r * math.cos(k * 2 * math.pi / 3)), ha, w, hb)
                    for k in range(4)])
    for a, b in zip(ani, ani[1:]):
        for k in range(3):
            tri[0] += [[a[k], a[k + 1], b[k + 1]], [a[k], b[k + 1], b[k]]]
    for q in hojas:
        m = np.array([list(pos(x)) + [x[4], x[8], x[9]] for x in q])
        nervio = m[abs(m[:, 4] - 0.256) < 0.02]
        nervio = nervio[nervio[:, 5].argsort()]
        en = lambda f, v: np.array([np.interp(v, f[:, 5], f[:, k]) for k in range(4)])
        izq, der = (f[f[:, 5].argsort()] for f in (m[m[:, 4] < 0.2], m[m[:, 4] > 0.3]))
        # el trozo de dentro, del cuarto nodo: el que empieza donde acaba esta hoja
        ini = pos(q[[x[9] for x in q].index(max(x[9] for x in q))])
        dentro = min(bases, key=lambda b: min(np.linalg.norm(pos(x) - ini) for x in b))
        d = max(dentro, key=lambda x: x[9])
        c = en(nervio, -0.5)
        punta = m[m[:, 5].argmin()]
        punta = np.append((m[m[:, 5] < -0.98][:, :3]).mean(0), punta[3]) if (m[:, 5] < -0.98).any() else punta[:4]
        lados = []
        for f, u in ((izq, -0.12), (der, 0.63)):
            l = en(f, -0.5)
            g = (u - 0.256) / (float(np.interp(-0.5, f[:, 5], f[:, 4])) - 0.256)
            lados.append(((u, -0.5), [l[3]] * 3, tuple(c[:3] + (l[:3] - c[:3]) * g), 2, 1.0, 2))
        B = ((0.256, -0.008), [d[4]] * 3, tuple(pos(d)), 2, 1.0, 2)
        M = ((0.256, -0.5), [c[3]] * 3, tuple(c[:3]), 2, 1.0, 2)
        T = ((0.256, -0.995), [punta[3]] * 3, tuple(punta[:3]), 2, 1.0, 2)
        I, D = lados
        tri[1] += [[B, M, I], [B, D, M], [M, T, I], [M, D, T]]
    return tri, juego


def main():
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    car = sys.argv[2]
    ruta = lambda f: os.path.join(car, "e05_%s.bin" % f)
    d = open(ruta("obj"), "rb").read()
    np_, nl = struct.unpack_from("<2I", d, 8)
    if any(struct.unpack_from("<H", d, 32 + k * 64 + 24)[0] == MECIDO for k in range(np_)):
        print("mecidos: ya estaban puestos")
        return
    f = read_id(sys.argv[1], 0x171 + 5)
    data = u32(f, 8) // 4 * 4
    defs = [struct.unpack_from("<4i4I3f4x3f4x", f, data + u32(f, data + 12) + i * 0x40) for i in range(u32(f, data + 8))]
    b = f[u32(f, 36) // 4 * 4:u32(f, 40)]
    if u32(b, 8) != 3:
        raise SystemExit("mecidos: se esperaba una sola animación")
    otex, omod, opis = struct.unpack_from("<3I", b, 16)
    objs = [(i, q[8:11]) for i, q in enumerate(defs) if q[2] == 1]
    if any(any(defs[i][11:14]) for i, _ in objs):
        raise SystemExit("mecidos: objeto girado")
    N = nodos(b, omod, opis)
    # el último nodo no gira: es el tercer hueso
    if len(N) != 4 or max(map(abs, N[3][2])) > 1e-3 or abs(N[0][1]) > 1e-3:
        raise SystemExit("mecidos: huesos")
    per = len(N[0][2]) - 1
    amp = [max(g) for _, _, g in N[:3]]
    if any(abs(x - a * math.cos(2 * math.pi * k / per)) > 0.005 for (_, _, g), a in zip(N, amp) for k, x in enumerate(g)):
        raise SystemExit("mecidos: el vaivén no es un coseno")
    # ---- texturas del modelo
    t = b[otex:omod]
    tex, cual = [], {}
    for i in range(u32(t, 0)):
        r = bt3tex.texture(t, i)
        pal = b"".join(bytes((int(c[0]), int(c[1]), int(c[2]), min(255, int(c[3]) * 2))) for c in r["colors"][:16])
        cual[(bt3tex.entry(t, i)["tex0"] >> 20) & 0xFFF] = i   # formato y ancho y alto (bajo): distinguen las dos
        tex.append((r["idx"], pal))
    # ---- malla: (textura) -> [(uv, color, pos en el port desde el pie, hueso a, peso a, hueso b)]
    tri, n_juego = sencilla(N, amp, cual)
    # las alturas, desde lo más bajo del modelo, que queda por debajo de su origen
    bajo = min(x[2][1] for k in tri for c in tri[k] for x in c)
    tri = {k: [[x[:2] + ((x[2][0], x[2][1] - bajo, x[2][2]),) + x[3:] for x in c] for c in v] for k, v in tri.items()}
    P = np.array([[x[2] for x in c] for k in (0, 1) for c in tri[k]])
    alto = float(P[..., 1].max())
    radio = float(np.hypot(P[..., 0], P[..., 2]).max())
    # ---- una sola textura: la hoja ocupa la mitad izquierda de la suya; el trozo de corteza que usa el tronco, en la derecha
    A = [np.frombuffer(p, np.uint8).reshape(16, 4)[i].astype(float) for i, p in tex]
    x0, x1 = 72, 120   # columnas de la corteza (u de 0.59 a 0.9, con margen)
    im = A[1].copy()
    if im.shape != (256, 256, 4) or A[0].shape != (128, 128, 4) or (im[:, 140:, 3] >= 128).any():
        raise SystemExit("mecidos: texturas")
    im[:128, XC:XC + x1 - x0], im[128:, XC:XC + x1 - x0] = A[0][:, x0:x1], A[0][:, x0:x1]
    ix, _, pal = paleta16(im)
    imagenes = [(ix, pal)]
    for c in tri[0]:
        c[:] = [(((XC + x[0][0] * 128 - x0) / 256, x[0][1] / 2),) + x[1:] for x in c]
    tri = {0: tri[0] + tri[1]}
    # ---- en los sitios libres de los paquetes
    paq = [(g, ag.Paquete(open(ruta(g), "rb").read())) for g in ("mapa_tex", "mapa_tex2") if os.path.exists(ruta(g))]
    libres = [(p, k, k + (paq[0][1].n if j else 0)) for j, (_, p) in enumerate(paq) for k in range(p.n) if not p.e[k][5]]
    if len(libres) < len(imagenes):
        raise SystemExit("mecidos: no hay sitio para sus texturas")
    ent = []
    for (i, pl), (p, k, e) in zip(imagenes, libres):
        em = lambda x: (x.reshape(x.shape[0], -1)[:, ::2] | x.reshape(x.shape[0], -1)[:, 1::2] << 4).astype(np.uint8).tobytes()
        i = np.asarray(i, np.uint8)
        niv = [em(i)] + [em(np.asarray(m, np.uint8)) for m in mipmaps_psp.mipmaps(i, 4, pl)]
        p.e[k], p.cambiado = [i.shape[1], i.shape[0], 4, 0, 16, niv, pl], True
        ent.append(e)
    # ---- lotes: bloques de bytes en vértices de 24, con los índices 0, 1, 2...
    def crudo(x):
        x += bytes(-len(x) % 72)
        return x, struct.pack("<%dH" % (len(x) // 24), *range(len(x) // 24))
    lotes = []
    for k in (0,):
        x = b""
        for c in tri[k]:
            for uv, col, p, ha, w, hb in c:
                pe = [0, 0, 0]
                q = max(0, min(128, int(w * 128 + 0.5)))
                pe[ha] += q
                pe[hb] += 128 - q
                rgb = [max(0, min(255, int(y + 0.5))) for y in col[:3]]
                x += struct.pack("<4B2f4B3f", *pe, 0, *uv, *rgb, 255, *p)
        lotes.append((ent[k],) + crudo(x))
    h = struct.pack("<7f2I", -bajo, -N[1][1] * 0.1 - bajo, -N[2][1] * 0.1 - bajo, *amp, per / 2, 3 * len(tri[0]), 0)
    lotes.insert(0, (ent[0],) + crudo(h + bytes(144 - len(h))))
    # ---- al final de e05_obj.bin
    if np_ + len(objs) > MAX_PARTES:
        raise SystemExit("mecidos: demasiadas partes")
    ini = 32 + np_ * 64 + nl * 40
    lo = bytearray(d[32 + np_ * 64:ini])
    of0 = min(u32(lo, k * 40 + 8) for k in range(nl))
    nof = (32 + (np_ + len(objs)) * 64 + (nl + NLOTES) * 40 + 15) // 16 * 16
    for k in range(nl):
        for j in (8, 16):
            struct.pack_into("<I", lo, k * 40 + j, u32(lo, k * 40 + j) + nof - of0)
    cu, tab = bytearray(a16(d[of0:])), bytearray(d[32:32 + np_ * 64])
    for e, x, i in lotes:
        ov = nof + len(cu)
        cu += a16(x)
        oi = nof + len(cu)
        cu += a16(i)
        lo += struct.pack("<BBHIIIIf4f", 2, e, 0, len(x) // 24, ov, len(x) // 24, oi, 1.0, 0, 0, 0, 0)
    vaiven = alto * sum(amp)
    for i, pos in objs:
        # el archivo ya trae y y z cambiadas de signo (BtlStage_BindData), como la luz
        pie = (pos[0] * 0.1, pos[1] * 0.1 + bajo, pos[2] * 0.1)
        tab += struct.pack("<4fI4H5f4I", pie[0], pie[1] + alto / 2, pie[2], math.hypot(alto / 2, radio) + vaiven, nl, NLOTES, i, MECIDO, 0xFFFF,
                           *pie, 2 * radio, alto, 0xFF808080, 0, 0, 0)
    s = d[:8] + struct.pack("<2I", np_ + len(objs), nl + NLOTES) + d[16:32] + bytes(tab) + bytes(lo)
    s += bytes(nof - len(s)) + bytes(cu)
    mas = len(s) - len(d)
    for g, x in [(ruta("obj"), s)] + [(ruta(g), p.bytes()) for g, p in paq if p.cambiado]:
        mas += (len(x) - os.path.getsize(g)) if "tex" in os.path.basename(g) else 0
        os.remove(g)   # puede ser un enlace duro a otra copia
        open(g, "wb").write(x)
    print("mecidos: %d objetos, %d triángulos (%d en el juego), %.1f m de alto y %.1f de ancho, pie a %.2f m, entradas %s, %+.0f KB" % (
        len(objs), len(P), n_juego, alto, 2 * radio, objs[0][1][1] * 0.1 + bajo, ent, mas / 1024))


if __name__ == "__main__":
    main()
