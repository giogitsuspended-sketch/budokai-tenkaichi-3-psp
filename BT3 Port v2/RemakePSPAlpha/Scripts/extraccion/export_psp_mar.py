#!/usr/bin/env python3
"""El mar de City Ruins (escenarios 9, 29 y 30) como superficies del port: e<NN>_sup.bin y e<NN>_sup_tex.bin.

    python3 export_psp_mar.py <PZS3US1.AFS> <carpeta de salida> <escenario> [capas = 1]

En el juego son dos capas mezcladas del terreno a 12,8 m bajo el suelo: el agua (gris, 73 triángulos) y el reflejo del cielo (24, que solo se nota a
lo lejos). export_psp_mapa.py no las saca: sus triángulos están a más de R_MEZCLA del centro, y el port no carga las capas mezcladas por defecto.
Aquí van con el formato de export_psp_superficies.py (mallas de tipo 0, quietas), que se dibuja siempre: estos escenarios no tienen otras.
- 2 capas: las del juego, en su orden. La textura del reflejo es la del cielo: solo el trozo que se usa, a 128 x 64.
- 1 capa: el agua, con el color y el alfa de cada vértice ya mezclados con los del reflejo a esa distancia.
"""
import math, os, struct, sys
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import export_psp_cielo as ec  # noqa: E402
import export_psp_mapa as em  # noqa: E402
from afs_list import read_id  # noqa: E402

u32, u16, a16 = ec.u32, ec.u16, ec.a16


def capas(m):
    """[(grupo, textura, triángulos (n x 3 x 9))] de las capas mezcladas llanas y hundidas, en orden de dibujo."""
    out = []
    for g in (3, 4, 5):
        G = u32(m, 0x1C) * 4 + g * 8
        for k in range(u16(m, G + 2)):
            M = u32(m, G + 4) * 4 + k * 16
            T = []
            for j in range(u16(m, M + 2)):
                for prim, vs in ec.lotes_de_cadena(m, u32(m, u32(m, M + 4) * 4 + j * 16 + 8) * 4):
                    for i in ec.triangulos(prim, len(vs)):
                        t = [ec.vert(vs[x]) for x in i]
                        if len({tuple(v[:3]) for v in t}) == 3:
                            T.append(t)
            if T:
                T = np.array(T)
                y = -T[..., 1] * 0.1
                if y.max() < -10 and np.ptp(y) < 0.5:
                    out.append((g, u16(m, M), T))
    return out


def repetida(t):
    """(textura del agua con 8 bits, veces que se repite). En el disco mide 64 x 64 y va tal cual; en el AFS reducido del port de PSP, 16 x 16 y
    4 bits, y se repite 4 x 4 veces. Tal cual, sus filas miden 8 bytes y el GE las lee de 16 en 16:
    salían texeles que no son, con los colores transparentes sin usar de la paleta, y se veía el cielo. Así además admite mipmaps."""
    ix, _, pal = t
    if ix.shape not in ((16, 16), (64, 64)):
        raise SystemExit("mar: la textura del agua mide %s" % (ix.shape,))
    p = np.frombuffer(pal, np.uint8).reshape(-1, 4)
    usados = p[np.unique(ix)]
    q = np.full((256, 4), 255, np.uint8)
    q[:, :3] = p[ix.ravel()][:, :3].mean(0)
    q[:len(p), :] = np.where(np.isin(np.arange(len(p)), ix)[:, None], p, q[:len(p)])
    if (usados[:, 3] < 254).any():
        raise SystemExit("mar: el agua tiene texeles transparentes")
    veces = 64 // ix.shape[0]
    return (np.tile(ix, (veces, veces)), 8, q.tobytes()), veces


def main():
    if len(sys.argv) not in (4, 5):
        raise SystemExit(__doc__)
    esc, n = int(sys.argv[3]), int(sys.argv[4]) if len(sys.argv) == 5 else 1
    d = read_id(sys.argv[1], 0x171 + esc)
    m = d[u32(d, 4) & ~3:]
    cs = capas(m)
    if len(cs) != 2:
        raise SystemExit("mar: %d capas, se esperaban 2" % len(cs))
    refl = max(range(2), key=lambda i: np.hypot(cs[i][2][..., 0], cs[i][2][..., 2]).min())   # el reflejo empieza lejos
    tex = {}
    for _, t, _ in cs:
        w, h, bits, ix, pal = ec.textura(m, u32(m, 0x54) * 4, t)
        tex[t] = np.frombuffer(pal, np.uint8).reshape(-1, 4)[np.asarray(ix, np.int64)].astype(float), (np.asarray(ix, np.uint8), bits, pal)
    R = cs[refl][2]
    imagenes, mallas = [], []
    if n == 1:
        t, T = cs[1 - refl][1], cs[1 - refl][2].copy()
        rr = np.hypot(R[..., 0], R[..., 2]).ravel()
        im, ag = tex[cs[refl][1]][0], tex[t][0].reshape(-1, 4).mean(0)
        h_, w_ = im.shape[:2]
        # color y alfa medios del reflejo por distancia
        co = R.reshape(-1, 9)
        tx = im[np.floor(co[:, 8] * h_).astype(int) % h_, np.floor(co[:, 7] * w_).astype(int) % w_]
        cr, ar = tx[:, :3] * co[:, 3:6].clip(0, 255) / 128, (co[:, 6] / 128).clip(0, 1)
        orden = np.argsort(rr)
        r = np.hypot(T[..., 0], T[..., 2])
        a4 = np.interp(r, rr[orden], ar[orden], left=0)
        lejos = ar > 0.02
        c4 = (cr[lejos] * ar[lejos, None]).sum(0) / ar[lejos].sum()
        a5 = (T[..., 6] / 128).clip(0, 1)
        c5 = ag[:3] * T[..., 3:6].clip(0, 255) / 128
        w5, w4 = (a5, a4 * (1 - a5)) if refl == 0 else (a5 * (1 - a4), a4)   # la que se dibuja la última va encima
        a = 1 - (1 - a5) * (1 - a4)
        T[..., 3:6] = (c5 * w5[..., None] + c4 * w4[..., None]) / np.maximum(a, 1e-6)[..., None] / np.maximum(ag[:3], 1) * 128
        T[..., 6] = a * 128
        im, veces = repetida(tex[t][1])
        imagenes.append(im)
        T[..., 7:9] /= veces
        mallas.append((0, T))
    else:
        for i, (_, t, T) in enumerate(cs):
            T = T.copy()
            if i == refl:
                from PIL import Image
                im = tex[t][0]
                h_, w_ = im.shape[:2]
                lo, hi = T[..., 7:9].min((0, 1)), T[..., 7:9].max((0, 1))
                gx, gy = np.meshgrid((np.arange(128) - .5) / 126, (np.arange(64) - .5) / 62)
                s, q = lo[0] + gx.clip(0, 1) * (hi[0] - lo[0]), lo[1] + gy.clip(0, 1) * (hi[1] - lo[1])
                p = im[np.floor(q * h_).astype(int) % h_, np.floor(s * w_).astype(int) % w_][..., :3].astype(np.uint8)
                P = Image.fromarray(p).quantize(256, dither=Image.Dither.NONE)
                pal = np.array(P.getpalette("RGB") + [0] * 768)[:768].reshape(-1, 3).astype(np.uint8)
                imagenes.append((np.array(P), 8, np.concatenate([pal, np.full((256, 1), 255, np.uint8)], 1).tobytes()))
                T[..., 7:9] = ((T[..., 7:9] - lo) / (hi - lo) * [126, 62] + 1) / [128, 64]
            else:
                im, veces = repetida(tex[t][1])
                imagenes.append(im)
                T[..., 7:9] /= veces
            mallas.append((i, T))
    cab, ver = b"", b""
    # cada triángulo, una malla con su esfera: el port descarta los que no se ven sin mirar sus vértices, y junta los seguidos en un dibujo
    sueltas = [(e, T[i:i + 1]) for e, T in mallas for i in np.argsort(np.arctan2(T[..., 2].mean(1), T[..., 0].mean(1)), kind="stable")]
    for e, T in sueltas:
        p = T[..., :3].reshape(-1, 3) * [0.1, -0.1, -0.1]
        c = (p.min(0) + p.max(0)) / 2
        r = float(np.linalg.norm(p - c, axis=1).max()) + 0.1
        cab += struct.pack("<4f2I2f4B2fI", *c, r, len(ver) // 24, len(p), 0, 0, 0, e, 0, 0, c[0], c[2], 0)
        for v in T.reshape(-1, 9):
            k = [max(0, min(255, int(x + 0.5))) for x in (*v[3:6], v[6] * 255 / 128)]
            ver += struct.pack("<2f4B3f", v[7], v[8], *k, v[0] * 0.1, -v[1] * 0.1, -v[2] * 0.1)
    ov = (0x30 + len(cab) + 15) // 16 * 16
    fin = ov + len(a16(ver))
    b = b"BT3S" + struct.pack("<5I3f3I", 1, len(sueltas), len(ver) // 24, 0, 0, 0.0, 0.0, 1.0, ov, fin, 0) + cab
    b = b + bytes(ov - len(b)) + a16(ver)
    t = em.paquete(imagenes)
    for f, x in (("sup", b), ("sup_tex", t)):
        r = os.path.join(sys.argv[2], "e%02d_%s.bin" % (esc, f))
        if os.path.exists(r):
            os.remove(r)
        open(r, "wb").write(x)
    print("mar %d: %d capa(s), %d triángulos, %.1f KB" % (esc, len(mallas), sum(len(T) for _, T in mallas), (len(b) + len(t)) / 1024))


if __name__ == "__main__":
    main()
