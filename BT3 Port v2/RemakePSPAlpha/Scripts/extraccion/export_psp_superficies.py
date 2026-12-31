#!/usr/bin/env python3
"""Superficies animadas del escenario (agua, lava, cascadas) para el port: e<NN>_sup.bin y e<NN>_sup_tex.bin.

    python3 export_psp_superficies.py <PZS3US1.AFS> <carpeta de salida> <escenario>

Fuente: gEftSurf (src/battle/eft_c.c, include/battle/eft_c.h). En el archivo del escenario (AFS 0x171 + N):
- miembro 0xD: EftSurfParam (0x40 bytes) y detrás EftSurfFile versión 4 (texturas, mallas, triángulos).
- miembro 0xA: las texturas del agua que refleja (EftTexSet_Load34): las primeras count - 4 son los cuadros de la
  animación, imágenes de 8 bits cuya paleta son normales (RGB - 128).
- miembro 2 (StgDataA) +0x58 / +0x5C: registro del escenario (StgSurfRec) que cambia los parámetros.

e<NN>_sup.bin "BT3S" v1 (little endian):
  0x00 'BT3S', u32 1, u32 n mallas, u32 n vértices
  0x10 u32 n cuadros, u32 entrada del cuadro 0, f32 avance de la animación por paso, f32 potencia del brillo
  0x20 f32 distancia del brillo (m), u32 desplazamiento de los vértices, u32 desplazamiento de los reflejos, u32 0
  0x30 n x malla (48 B): f32 centro[3], f32 radio, u32 vértice 0, u32 vértices, f32 du, f32 dv,
       u8 tipo (0 mezcla normal, 1 aditiva, 2 refleja), u8 entrada, u8 solo cerca, u8 0, f32 centro x, f32 centro z, u32 0
  vértices: 24 B (s, t, color ABGR, x, y, z del port); RGB 128 = 1.0 (Fragment2X), alfa 255 = 1.0
  reflejos: por cuadro, 256 x (i16 x, y, z, 0) / 16384: el vector r de EftGfx_LightClutSpecular (la luz reflejada en la
       normal de cada color), que no depende de la cámara
e<NN>_sup_tex.bin "BT3T" v2: las texturas de las mallas y los cuadros del agua, estos con la paleta de
EftGfx_LightClutDiffuse (tampoco depende de la cámara). Con mipmaps, que no son del juego (como el terreno).

Las mallas van ordenadas: zBias de mayor a menor (en la tabla de orden del juego, más atrás) y, con el mismo, las normales
antes que las aditivas. Sin superficies en el escenario: no escribe nada y termina bien ("sin superficies").
"""
import math
import os
import struct
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import bt3tex  # noqa: E402
import export_psp_mapa as M  # noqa: E402
from afs_list import read_id  # noqa: E402

u32 = bt3tex.u32
OCULTA, SOLO_CERCA, REFLEJA, ADITIVA = 0x60, 0x200, 0x800, 8
MAX_MALLAS = 512  # superficies.rs
TROZO_TRI = 16  # una malla con más triángulos se parte (partir)
TROZO_R = 12.0  # m: un trozo así de pequeño no se parte más


def normalizar(v):
    n = math.sqrt(sum(x * x for x in v))
    return [x / n for x in v] if n > 0 else [0.0, 0.0, 0.0]


def textura_de(datos, pix, pal, entrada):
    """bt3tex.texture sobre una entrada EftSurfTex (desplazamientos en bytes desde el archivo)."""
    orig = bt3tex.entry
    bt3tex.entry = lambda dd, i: dict(pix=pix // 4, pal=pal // 4, blt=u32(dd, entrada + 24),
                                      tex0=bt3tex.u64(dd, entrada + 48), raw=dd[entrada:entrada + 64], at=entrada)
    try:
        return bt3tex.texture(datos, 0)
    finally:
        bt3tex.entry = orig


def paleta_psp(colores, n):
    return b"".join(bytes((int(c[0]), int(c[1]), int(c[2]), min(255, int(c[3]) * 255 // 128))) for c in colores[:n])


def partir(tris):
    """Parte una lista de triángulos por la mediana del eje más largo. El port descarta y recorta por malla: una malla
    grande cerca de la cámara pasaría entera por la CPU. Los trozos salen con el estado de su malla."""
    pts = [(v[0] * 0.1, -v[1] * 0.1, -v[2] * 0.1) for t in tris for v in t]
    if len(tris) <= TROZO_TRI or M.esfera(pts)[1] <= TROZO_R:
        return [tris]
    cen = [[sum(v[k] for v in t) / 3 for k in (0, 1, 2)] for t in tris]
    eje = max((0, 1, 2), key=lambda k: max(c[k] for c in cen) - min(c[k] for c in cen))
    orden = sorted(range(len(tris)), key=lambda i: cen[i][eje])
    m = len(tris) // 2
    return partir([tris[i] for i in orden[:m]]) + partir([tris[i] for i in orden[m:]])


def param(d, q):
    """EftSurfParam con el registro del escenario encima (EftSurf_Init)."""
    ca, cb = struct.unpack_from("<4f", d, q), struct.unpack_from("<4f", d, q + 16)
    luz = struct.unpack_from("<3f", d, q + 32)
    potencia, vel, lejos = struct.unpack_from("<fif", d, q + 48)
    s = u32(d, 8) // 4 * 4
    n, of = struct.unpack_from("<2I", d, s + 0x58)
    if n > 0:
        r = struct.unpack_from("<5fHB4B4B", d, s + of)
        luz, potencia, lejos, vel, ca, cb = r[0:3], r[3], r[4], r[5], r[7:11], r[11:15]
    return dict(ca=ca, cb=cb, luz=luz, potencia=potencia, vel=vel, lejos=lejos or 1000.0)


def exportar(d):
    """(sup.bin, sup_tex.bin) o None si el escenario no tiene superficies."""
    q = u32(d, 0xD * 4) // 4 * 4
    if u32(d, 0) <= 0xD or u32(d, 0xE * 4) // 4 * 4 - q <= 0x40:
        return None
    f = d[q + 0x40:u32(d, 0xE * 4) // 4 * 4]
    if u32(f, 4) != 4:
        return None
    ntex, otex, nmal, omal = struct.unpack_from("<4I", f, 0x10)
    p = param(d, q)
    imagenes = []  # (índices, bits, paleta con la que se hacen los mipmaps, paleta final)
    for i in range(ntex):
        e = otex + i * 64
        r = textura_de(f, u32(f, e), u32(f, e + 4), e)
        if r is None:
            raise SystemExit("superficies: la textura %d no se pudo leer" % i)
        bits = 8 if r["psm"] == 19 else 4
        pal = paleta_psp(r["colors"], 1 << bits)
        imagenes.append((r["idx"], bits, pal, pal))
    mallas = []
    for i in range(nmal):
        o = omal + i * 96
        tex, ntri, otri, du, dv, u0, v0, zb, fl = struct.unpack_from("<3i4f2i", f, o)
        centro = struct.unpack_from("<3f", f, o + 0x50)
        if fl & OCULTA == OCULTA:
            continue
        if fl & 0x180:
            raise SystemExit("superficies: malla %d con flags 0x%X (WAVE / PULSE): no hechas" % (i, fl))
        if u0 or v0:
            raise SystemExit("superficies: malla %d con uv inicial" % i)
        refleja = bool(fl & REFLEJA)
        vs = []
        for t in range(ntri):
            tri = []
            for k in range(3):
                a = struct.unpack_from("<12f", f, otri + t * 0x90 + k * 0x30)
                c = list(a[8:12])
                if refleja:
                    c = [p["ca"][0], p["ca"][1], p["ca"][2], p["ca"][3] / 128.0 * c[3]]
                tri.append([a[0], a[1], a[2], *c, a[4], a[5]])
            if tri[0][:3] in (tri[1][:3], tri[2][:3]) or tri[1][:3] == tri[2][:3]:
                continue
            if max(v[6] for v in tri) < 0.1:
                continue  # EftSurf_QueueTri no la dibuja
            if not refleja:
                # la textura se repite: se quita la parte entera común, que en el GE resta precisión
                for j in (7, 8):
                    b = math.floor(min(v[j] for v in tri))
                    for v in tri:
                        v[j] -= b
            vs.append(tri)
        if not vs:
            continue
        tipo = 2 if refleja else 1 if fl & ADITIVA else 0
        for trozo in partir(vs):
            vt = [v for t in trozo for v in t]
            c, r = M.esfera([(M.f32(v[0] * 0.1), M.f32(-v[1] * 0.1), M.f32(-v[2] * 0.1)) for v in vt])
            mallas.append(dict(orden=(-zb, tipo == 1, tipo, tex, du, dv, i), tipo=tipo, tex=tex, du=du, dv=dv, c=c, r=r,
                               cerca=1 if fl & SOLO_CERCA else 0, cx=centro[0] * 0.1, cz=-centro[2] * 0.1,
                               vs=[M.vertice(v) for v in vt]))
    if not mallas:
        return None
    if len(mallas) > MAX_MALLAS:
        raise SystemExit("superficies: %d mallas, el port carga %d" % (len(mallas), MAX_MALLAS))
    mallas.sort(key=lambda m: m["orden"])
    # agua que refleja
    ent0, ncuad, avance, reflejos = len(imagenes), 0, 0.0, bytearray()
    if any(m["tipo"] == 2 for m in mallas):
        t = d[u32(d, 0xA * 4) // 4 * 4:u32(d, 0xB * 4) // 4 * 4]
        ncuad = u32(t, 0) - 4
        avance = p["vel"] / float(ncuad)
        # EftMath_CalcTangentFrame de EftSurf_StepAnim: filas (1,0,0), (0,0,1), (0,-1,0)
        lx, ly, lz = p["luz"]
        luz = (lx, lz, -ly)
        for i in range(ncuad):
            r = bt3tex.texture(t, i)
            if r is None or r["psm"] != 19:
                raise SystemExit("superficies: el cuadro %d del agua no se pudo leer" % i)
            normales = b"".join(bytes(int(x) for x in c) for c in r["colors"])
            pal = bytearray()
            for c in r["colors"]:
                n = normalizar([float(c[0]) - 128.0, float(c[1]) - 128.0, float(c[2]) - 128.0])
                e = sum(a * b for a, b in zip(luz, n))
                v = min(0x80, max(0, int(e * 128.0)) // 2 + 0x20)  # EftGfx_LightClutDiffuse
                pal += bytes((int(p["cb"][0]), int(p["cb"][1]), int(p["cb"][2]), v * 255 // 128))
                ref = [n[j] * 2.0 * e - luz[j] for j in range(3)]  # EftGfx_LightClutSpecular, r
                reflejos += struct.pack("<4h", *[max(-32767, min(32767, int(round(x * 16384.0)))) for x in ref], 0)
            imagenes.append((r["idx"], 8, normales, bytes(pal)))
    tex = bytearray(M.paquete([im[:3] for im in imagenes]))
    for i, im in enumerate(imagenes):
        o = u32(tex, 16 + i * 16 + 12)
        tex[o:o + len(im[3])] = im[3]
    tabla, verts, nv = b"", bytearray(), 0
    for m in mallas:
        n = len(m["vs"])
        tabla += struct.pack("<4f2I2f4B2fI", *m["c"], m["r"], nv, n, m["du"], m["dv"], m["tipo"],
                             ent0 if m["tipo"] == 2 else m["tex"], m["cerca"], 0, m["cx"], m["cz"], 0)
        verts += b"".join(m["vs"])
        nv += n
    ov = (0x30 + len(tabla) + 15) // 16 * 16
    orf = (ov + len(verts) + 15) // 16 * 16
    sup = struct.pack("<4s3I2I2ff3I", b"BT3S", 1, len(mallas), nv, ncuad, ent0, avance, p["potencia"],
                      p["lejos"] * 0.1, ov, orf, 0) + tabla
    sup += bytes(ov - len(sup)) + bytes(verts)
    sup += bytes(orf - len(sup)) + bytes(reflejos)
    return sup, bytes(tex), mallas, len(imagenes)


def main():
    afs, salida, esc = sys.argv[1], sys.argv[2], int(sys.argv[3], 0)
    r = exportar(read_id(afs, 0x171 + esc))
    if r is None:
        print("e%02d: sin superficies" % esc)
        return
    sup, tex, mallas, nt = r
    for nombre, b in (("sup", sup), ("sup_tex", tex)):
        with open(os.path.join(salida, "e%02d_%s.bin" % (esc, nombre)), "wb") as fh:
            fh.write(b)
    print("e%02d: %d mallas (%d normales, %d aditivas, %d reflejan), %d triangulos, %d texturas, %d + %d bytes"
          % (esc, len(mallas), *[sum(1 for m in mallas if m["tipo"] == k) for k in range(3)],
             sum(len(m["vs"]) for m in mallas) // 3, nt, len(sup), len(tex)))


if __name__ == "__main__":
    main()
