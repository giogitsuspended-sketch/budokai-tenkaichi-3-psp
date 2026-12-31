#!/usr/bin/env python3
"""Cielos ligeros para «Rendimiento»: las texturas con más resolución de la que enseña la pantalla, a la mitad.

    python3 cielos.py <carpeta con los e<NN>_cielo*.bin> <carpeta de salida>

En la PSP el cielo cuesta por los texeles que lee, no por lo que cubre: Wasteland gastaba el doble que City Ruins con menos cielo a la vista.
Se mide cuántos texeles caen en cada píxel (por eje, bajo 45 grados de altura) y cada eje se parte por dos mientras después quede al
menos MINIMO. Una textura partida en dos mitades de 512 se junta en una sola si a lo ancho se reduce: la malla pasa a usar esa.
Formatos: Scripts/extraccion/export_psp_cielo.py y export_psp_interfaz.py. Claude para mofazz.
"""
import glob, os, struct, sys
import numpy as np

FOCAL = 1.920982 * 136          # píxeles por radián en el centro (perspectiva de 55 grados, 272 de alto)
MINIMO = {3: 0.5}               # las nubes son suaves; el resto, 0,7
u32 = lambda b, o: struct.unpack_from("<I", b, o)[0]


def leer_malla(b):
    if b[:4] != b"BT3C" or u32(b, 4) != 3:
        raise SystemExit("cielo sin subdividir")
    lotes = []
    for i in range(u32(b, 8)):
        g, e, _, n, o, _ = struct.unpack_from("<BBHIII", b, 16 + i * 16)
        lotes.append([g, e, np.frombuffer(b, "V24", n, o).view(np.uint8).reshape(n, 24).copy()])
    p = u32(b, 12)
    return lotes, b[p:p + 16] if p else None


def escribir_malla(lotes, prm):
    off, tabla, cuerpo = 16 + len(lotes) * 16, b"", b""
    for g, e, v in lotes:
        tabla += struct.pack("<BBHIII", g, e, 0, len(v), off + len(cuerpo), 0)
        d = v.tobytes()
        cuerpo += d + b"\0" * (-len(d) % 16)
    return b"BT3C" + struct.pack("<III", 3, len(lotes), off + len(cuerpo) if prm else 0) + tabla + cuerpo + (prm or b"")


def leer_tex(t):
    if t[:4] != b"BT3T" or u32(t, 4) != 1:
        raise SystemExit("texturas de otra versión")
    out = []
    for i in range(u32(t, 8)):
        w, h, bits, marca, ncol, pix, pal = struct.unpack_from("<HHBBHII", t, 16 + i * 16)
        if marca:
            raise SystemExit("textura con filas rellenas")
        d = np.frombuffer(t, np.uint8, w * h * bits // 8, pix)
        if bits == 4:
            d = np.stack([d & 15, d >> 4], 1).reshape(-1)
        out.append(dict(w=w, h=h, bits=bits, idx=d.reshape(h, w), pal=np.frombuffer(t, np.uint8, ncol * 4, pal).reshape(-1, 4) if pal else None))
    return out


def escribir_tex(ents):
    base, datos, tabla = 16 + len(ents) * 16, bytearray(), b""

    def pon(d):
        while (base + len(datos)) % 16:
            datos.append(0)
        o = base + len(datos)
        datos.extend(d)
        return o
    for e in ents:
        if e is None:                       # la mitad que ya no se usa
            tabla += struct.pack("<HHBBHII", 8, 8, 8, 0, 0, 0, 0)
            continue
        i = e["idx"].reshape(-1).astype(np.uint8)
        pix = pon((i if e["bits"] == 8 else i[0::2] | i[1::2] << 4).tobytes())
        pal = pon(e["pal"].astype(np.uint8).tobytes()) if e["pal"] is not None else 0
        tabla += struct.pack("<HHBBHII", e["idx"].shape[1], e["idx"].shape[0], e["bits"], 0, len(e["pal"]) if pal else 0, pix, pal)
    while len(datos) % 16:
        datos.append(0)
    return b"BT3T" + struct.pack("<III", 1, len(ents), 0) + tabla + bytes(datos)


def densidad(v, w, h, escala):
    """(texeles por píxel a lo ancho y a lo alto, ángulo sólido) de la malla `v` por debajo de 45 grados."""
    f = np.frombuffer(v.tobytes(), "<f4").reshape(-1, 3, 6).astype(float)
    P, uv = f[:, :, 3:], f[:, :, :2] * escala * [w, h]
    N = P / np.linalg.norm(P, axis=2, keepdims=True)
    a, c = N[:, 1] - N[:, 0], N[:, 2] - N[:, 0]
    k = np.cross(a, c)
    s = np.linalg.norm(k, axis=1)
    ok = s > 1e-6
    if (ok & (N[:, :, 1].mean(1) < .707)).any():
        ok &= N[:, :, 1].mean(1) < .707
    if not ok.any():
        return 0.0, 0.0, 0.0
    a, c, s, uv, k = a[ok], c[ok], s[ok], uv[ok], (k / np.maximum(s, 1e-9)[:, None])[ok]
    r = []
    for j in (0, 1):
        d1, d2 = uv[:, 1, j] - uv[:, 0, j], uv[:, 2, j] - uv[:, 0, j]
        g = (np.cross(c, k) * d1[:, None] + np.cross(k, a) * d2[:, None]) / s[:, None]
        r.append(float(np.average(np.linalg.norm(g, axis=1), weights=s)) / FOCAL)
    return r[0], r[1], float(s.sum())


def reducir(rgba, fx, fy):
    """Media de cada bloque de fy x fx; el color, pesado por su alfa (lo transparente no ensucia los bordes)."""
    h, w = rgba.shape[:2]
    b = rgba.reshape(h // fy, fy, w // fx, fx, 4)
    al = b[..., 3:4]
    sa = al.sum((1, 3))
    col = np.where(sa > 0, (b[..., :3] * al).sum((1, 3)) / np.maximum(sa, 1e-9), b[..., :3].mean((1, 3)))
    return np.concatenate([col, sa / (fx * fy)], -1)


def paleta(imgs, vieja):
    """Paleta nueva del tamaño de `vieja` para las imágenes RGBA `imgs`, y sus índices (k-medias desde la vieja)."""
    todo = np.concatenate([i.reshape(-1, 4) for i in imgs])
    col, inv, n = np.unique(np.round(todo).astype(np.int64), axis=0, return_inverse=True, return_counts=True)
    inv = inv.reshape(-1)
    # el color de lo transparente cuenta según su alfa
    def mide(x):
        return np.concatenate([x[:, :3] * (x[:, 3:4] / 255.0), x[:, 3:4]], 1).astype(np.float32)
    ce, m = vieja.astype(float).copy(), mide(col)

    def cerca(ce):
        q, r = mide(ce), np.empty(len(m), int)
        for i in range(0, len(m), 4096):
            r[i:i + 4096] = ((m[i:i + 4096, None] - q[None]) ** 2).sum(-1).argmin(1)
        return r
    for _ in range(12):
        c = cerca(ce)
        t = np.bincount(c, n, len(ce))
        for j in range(4):
            s = np.bincount(c, n * col[:, j], len(ce))
            ce[:, j] = np.where(t > 0, s / np.maximum(t, 1), ce[:, j])
        libres = np.flatnonzero(t == 0)      # los que sobran, a los colores peor servidos
        if len(libres):
            e = ((m - mide(ce)[c]) ** 2).sum(-1) * n
            peor = np.argsort(-e)[:len(libres)]
            peor = peor[e[peor] > 0]
            ce[libres[:len(peor)]] = col[peor]
    ce = np.round(ce)
    if (todo[:, 3] >= 254.5).all():
        ce[:, 3] = 255                       # opaca: cielo.rs la dibuja sin mezcla
    idx = cerca(ce)[inv]
    out, k = [], 0
    for i in imgs:
        z = i.shape[0] * i.shape[1]
        out.append(idx[k:k + z].reshape(i.shape[:2]))
        k += z
    return ce.astype(np.uint8), out


def aligerar(malla, tex):
    """(malla o None si no cambia, texturas o None, factores por entrada)."""
    lotes, prm = leer_malla(malla)
    ents = leer_tex(tex)
    tam = struct.unpack("<i", prm[:4])[0] if prm else 1
    due = lambda e: e if ents[e]["pal"] is not None else 0
    # las mitades de una textura partida (misma paleta) se deciden juntas
    f = {}
    for d in range(len(ents)):
        gr = [e for e in range(len(ents)) if due(e) == d]
        us = [(l[0], densidad(l[2], ents[l[1]]["w"], ents[l[1]]["h"], tam if l[0] == 3 else 1)) for l in lotes if l[1] in gr and len(l[2])]
        us = [x for x in us if x[1][2] > 0]
        fx = fy = 1
        if us:
            mi = max(MINIMO.get(g, 0.7) for g, _ in us)
            pe = sum(x[2] for _, x in us)
            du, dv = (sum(x[j] * x[2] for _, x in us) / pe for j in (0, 1))
            w, h, bits = ents[gr[0]]["w"] * len(gr), ents[gr[0]]["h"], ents[gr[0]]["bits"]
            while fx < 4 and du / (fx * 2) >= mi and w // (fx * 2) * bits >= 128 * 2:
                fx *= 2
            while fy < 4 and dv / (fy * 2) >= mi and h // (fy * 2) >= 16:
                fy *= 2
        f[d] = (gr, fx, fy)
    if all(x[1:] == (1, 1) for x in f.values()):
        return None, None, f
    nuevas, junta = [None] * len(ents), {}
    for d, (gr, fx, fy) in f.items():
        if not gr:
            continue
        if fx * fy == 1:
            for e in gr:
                nuevas[e] = ents[e]
            continue
        pal = ents[d]["pal"]
        rgba = [pal[ents[e]["idx"]].astype(float) for e in gr]
        if len(gr) > 1 and fx > 1:
            junta.update({e: (d, k, len(gr)) for k, e in enumerate(gr)})
            rgba, gr = [np.concatenate(rgba, 1)], [d]
        p, idx = paleta([reducir(x, fx, fy) for x in rgba], pal)
        for e, i in zip(gr, idx):
            nuevas[e] = dict(idx=i, bits=ents[e]["bits"], pal=p if e == d else None)
    if not junta:
        return None, escribir_tex(nuevas), f
    # la u de cada mitad (0..1), a su sitio en la textura junta
    out = []
    for g, e, v in lotes:
        if e in junta:
            d, k, n = junta[e]
            u = v[:, :4].copy().view("<f4")
            if len(u) and (u.min() < -1e-3 or u.max() > 1.001):
                raise SystemExit("la mitad %d se repite" % e)
            v[:, :4] = ((np.clip(u, 0, 1) + k) / n).astype("<f4").view(np.uint8)
            e = d
            ant = next((x for x in out if x[0] == g and x[1] == e and g != 1), None)
            if ant is not None:
                ant[2] = np.concatenate([ant[2], v])
                continue
        out.append([g, e, v])
    return escribir_malla(out, prm), escribir_tex(nuevas), f


def main():
    ent, sal = sys.argv[1:3]
    os.makedirs(sal, exist_ok=True)
    a = b = 0
    for r in sorted(glob.glob(os.path.join(ent, "e[0-9][0-9]_cielo.bin"))):
        rt = r.replace("_cielo.bin", "_cielo_tex.bin")
        malla, tex = open(r, "rb").read(), open(rt, "rb").read()
        m, t, f = aligerar(malla, tex)
        for ruta, d in ((r, m), (rt, t)):
            if d is not None:
                with open(os.path.join(sal, os.path.basename(ruta)), "wb") as o:
                    o.write(d)
        a, b = a + len(tex), b + len(t or tex)
        print(os.path.basename(r)[:3], "%d -> %d KB" % (len(tex) // 1024, len(t or tex) // 1024),
              " ".join("%d:1/%dx1/%d" % (d, x[1], x[2]) for d, x in f.items() if x[0] and x[1] * x[2] > 1), "junta" if m else "")
    print("total %d -> %d KB" % (a // 1024, b // 1024))


if __name__ == "__main__":
    main()
