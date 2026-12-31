#!/usr/bin/env python3
"""Exporta las colisiones de un escenario (la malla de colisión del juego) para el programa de PSP.

    python3 export_psp_colision.py <PZS3US1.AFS original> <carpeta salida> [escenario (0 = Yermo, mediodía)]

Fuente (Source/repo; diseño en Docs/escenarios/COLISIONES_DISENO.md): el archivo del escenario (AFS id 0x171 +
escenario), bloque del modelo m = d[u32(d, 4) & ~3:]; sus desplazamientos cuentan palabras desde m (BtlStage_Relocate,
ColMesh_SetBase).
- Zonas (StgColZone, 0x40 bytes): número en m+0x38, tabla en m+0x3C; +0x04 la malla de colisión de la zona.
- Límites (StgBounds): m+0x40 -> radio, techo (y mínima), suelo (y máxima), unidades del juego, +Y abajo.
- Malla (ColMesh): nodeCount, +0x0C nodos (ColNode 0x20: caja, izquierda, derecha; hoja: right == -1 y left =
  polígono), +0x10 polígonos (ColPoly 0x20: flags, 3 índices de vértice, plano nx ny nz w), +0x14 vértices (Vec4).
- Flags (eft_det_b.h): 0x08000000 no sólido (ninguna consulta: no se exporta), 0x04000000 invisible para la cámara,
  0x02000000 / 0x01000000 solo para las sombras (se exportan: son sólidos).

No es del juego:
- Solo los triángulos cuya caja en (x, z) toca el círculo de radio + MARGEN (10 m): los luchadores no pasan de
  radio - 10 m; la cámara y los blasts más allá no necesitan suelo.
- Un triángulo que esté en varias zonas se guarda una vez (mismos vértices y flags). Los triángulos degenerados
  (área 0, sin normal) se quitan.
- Coordenadas del port: x 0.1, y y z cambiadas de signo 0.1 (Y arriba). El plano se recalcula desde los vértices
  (normal unitaria y d, n.p = d) con la orientación de la normal del juego.
- En vez de los árboles de cajas de cada zona, una rejilla uniforme en (x, z) de celdas de CELDA m que cubre el
  cuadrado de lado 2 x (radio + MARGEN) centrado en 0; cada celda lista los triángulos cuya caja (x, z) la toca. Las
  consultas prueban los mismos triángulos que podrían tocarse.

Salida e<NN>_col.bin ("BT3C", little endian, cada sección alineada a 4):
    cabecera 64 bytes: "BT3C", u32 versión (1), u32 vértices, u32 triángulos, u32 celdas x, u32 celdas z,
                       u32 índices, f32 celda (m), f32 origen x, f32 origen z (esquina de la rejilla, m), f32 radio
                       (m), f32 techo (m, altura positiva), f32 suelo (m), 3 x u32 0
    vértice   12 bytes: f32 x, y, z
    triángulo 32 bytes: 3 x u16 vértice, u16 dueño (0 = siempre; 1 + 2 x objeto rompible = mientras está entero; 2 + 2 x
                       objeto = roto: StgColRec de cada zona, StgCol_QueryZone), u32 flags del juego, f32 nx, ny, nz, d, f32 y mínima
    celda      8 bytes: u32 primer índice, u16 índices, u16 0   (celda iz * celdas_x + ix)
    índice     2 bytes: u16 triángulo
"""
import math, os, struct, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from afs_list import read_id  # noqa: E402

VERSION = 1
CELDA = 8.0
MARGEN = 10.0
NO_SOLIDO = 0x08000000

u32 = lambda b, o: struct.unpack_from("<I", b, o)[0]
s32 = lambda b, o: struct.unpack_from("<i", b, o)[0]
f32 = lambda b, o: struct.unpack_from("<f", b, o)[0]


def f(x):
    """Redondeo a f32 (lo que leerá el port)."""
    return struct.unpack("<f", struct.pack("<f", x))[0]


def a_port(v):
    return (f(v[0] * 0.1), f(-v[1] * 0.1), f(-v[2] * 0.1))


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def cruz(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def punto(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def normal(t):
    """Normal unitaria de (v0, v1, v2) por (v1 - v0) x (v2 - v0); None si el triángulo es degenerado."""
    n = cruz(sub(t[1], t[0]), sub(t[2], t[0]))
    l = math.sqrt(punto(n, n))
    if l < 1e-9:
        return None
    return (n[0] / l, n[1] / l, n[2] / l)


def triangulo_port(tj, nrm_juego):
    """Vértices del juego -> del port, en el orden cuya normal sigue a la del juego (pasada al port)."""
    t = tuple(a_port(v) for v in tj)
    n = normal(t)
    nj = (nrm_juego[0], -nrm_juego[1], -nrm_juego[2])
    if n is not None and punto(n, nj) < 0:
        t = (t[0], t[2], t[1])
    return t


def toca_circulo(t, r):
    """¿La caja (x, z) del triángulo toca el círculo de radio r centrado en 0?"""
    x0, x1 = min(v[0] for v in t), max(v[0] for v in t)
    z0, z1 = min(v[2] for v in t), max(v[2] for v in t)
    dx = 0.0 if x0 <= 0.0 <= x1 else min(abs(x0), abs(x1))
    dz = 0.0 if z0 <= 0.0 <= z1 else min(abs(z0), abs(z1))
    return dx * dx + dz * dz <= r * r


def a4(b):
    return b + b"\0" * (-len(b) % 4)


def empaquetar(tris, radio, techo, suelo, celda=CELDA):
    """tris: [((v0, v1, v2) en coordenadas del port, flags del juego)] -> bytes BT3C."""
    lim = radio + MARGEN
    verts, idx_v, salida = [], {}, []
    vistos = set()
    for t, fl, *resto in tris:
        dueno = resto[0] if resto else 0
        if fl & NO_SOLIDO or not toca_circulo(t, lim):
            continue
        t = tuple(tuple(f(c) for c in v) for v in t)
        n = normal(t)
        if n is None:
            continue
        # repetido = mismos vértices con el mismo giro (desde el menor); con el giro contrario es la otra cara
        i = t.index(min(t))
        clave = (t[i:] + t[:i], fl, dueno)
        if clave in vistos:
            continue
        vistos.add(clave)
        ids = []
        for v in t:
            if v not in idx_v:
                idx_v[v] = len(verts)
                verts.append(v)
            ids.append(idx_v[v])
        salida.append((ids, fl, n, punto(n, t[0]), min(v[1] for v in t), t, dueno))
    if len(verts) > 0xFFFF or len(salida) > 0xFFFF:
        raise ValueError("demasiados vértices o triángulos para u16")
    nc = max(1, int(math.ceil(2.0 * lim / celda)))
    ox = oz = -nc * celda / 2.0
    listas = [[] for _ in range(nc * nc)]
    for k, (_, _, _, _, _, t, _) in enumerate(salida):
        for c in celdas_de_caja(nc, celda, ox, oz, min(v[0] for v in t), min(v[2] for v in t),
                                max(v[0] for v in t), max(v[2] for v in t)):
            listas[c].append(k)
    indices = []
    cel = b""
    for l in listas:
        if len(l) > 0xFFFF:
            raise ValueError("celda con demasiados triángulos")
        cel += struct.pack("<IHH", len(indices), len(l), 0)
        indices += l
    b = b"BT3C" + struct.pack("<6I", VERSION, len(verts), len(salida), nc, nc, len(indices))
    b += struct.pack("<6f", celda, ox, oz, radio, techo, suelo) + b"\0" * 12
    b += b"".join(struct.pack("<3f", *v) for v in verts)
    for ids, fl, n, d, ymin, _, dueno in salida:
        b += struct.pack("<3HHI5f", ids[0], ids[1], ids[2], dueno, fl, n[0], n[1], n[2], d, ymin)
    b += cel
    b += a4(struct.pack("<%dH" % len(indices), *indices))
    return b


def celdas_de_caja(nc, celda, ox, oz, x0, z0, x1, z1):
    """Celdas (iz * nc + ix) que toca la caja [x0, x1] x [z0, z1], recortada a la rejilla."""
    i0 = max(0, int(math.floor((x0 - ox) / celda)))
    i1 = min(nc - 1, int(math.floor((x1 - ox) / celda)))
    j0 = max(0, int(math.floor((z0 - oz) / celda)))
    j1 = min(nc - 1, int(math.floor((z1 - oz) / celda)))
    return [j * nc + i for j in range(j0, j1 + 1) for i in range(i0, i1 + 1)]


def leer_juego(d):
    """Triángulos del juego de todas las zonas: [((v0, v1, v2) del juego, normal del juego, flags, dueño)] y límites."""
    m = d[u32(d, 4) & ~3:]
    nz, zo, bo = u32(m, 0x38), u32(m, 0x3C) * 4, u32(m, 0x40) * 4
    radio, techo, suelo = f32(m, bo), f32(m, bo + 4), f32(m, bo + 8)
    tris = []
    mallas = [(u32(m, zo + i * 0x40 + 4) * 4, 0) for i in range(nz)]
    # StgColRec (0x10 B): rota, objeto, malla
    for i in range(nz):
        lista = u32(m, zo + i * 0x40 + 0x18) * 4
        for k in range(s32(m, zo + i * 0x40 + 0x14)):
            rota, ob, malla = struct.unpack_from("<2iI", m, lista + k * 16)
            mallas.append((malla * 4, 1 + 2 * ob + (1 if rota else 0)))
    for malla, dueno in mallas:
        if malla == 0 or malla + 0x18 > len(m):
            continue
        nn = s32(m, malla)
        if nn <= 0:
            continue
        no, po, vo = u32(m, malla + 0xC) * 4, u32(m, malla + 0x10) * 4, u32(m, malla + 0x14) * 4
        for k in range(nn):
            left, right = s32(m, no + k * 32 + 0x18), s32(m, no + k * 32 + 0x1C)
            if right != -1 or left < 0:
                continue
            p = po + left * 32
            vs = [vo + u32(m, p + 4 + j * 4) * 16 for j in range(3)]
            tris.append((tuple((f32(m, v), f32(m, v + 4), f32(m, v + 8)) for v in vs),
                         (f32(m, p + 0x10), f32(m, p + 0x14), f32(m, p + 0x18)), u32(m, p), dueno))
    return tris, (radio, techo, suelo)


def salidas(d):
    """Posiciones de salida (StgDataA.starts) en coordenadas del port. El archivo guarda y y z ya cambiadas de signo
    respecto al juego (BtlStage_BindData las cambia al cargar), así que el port es (x, y, z) del archivo x 0.1."""
    data = u32(d, 8) // 4 * 4
    n, o = u32(d, data + 0x28), u32(d, data + 0x2C)
    r = []
    for i in range(min(n, 8)):
        p = data + o + i * 0x20
        r.append((f32(d, p) * 0.1, f32(d, p + 4) * 0.1, f32(d, p + 8) * 0.1))
    return r


def exportar(afs, esc):
    d = read_id(afs, 0x171 + esc)
    tris, (radio, techo, suelo) = leer_juego(d)
    port = [(triangulo_port(t, n), fl, du) for t, n, fl, du in tris]
    b = empaquetar(port, radio=radio * 0.1, techo=-techo * 0.1, suelo=-suelo * 0.1)
    return b, {"juego": len(tris), "salidas": salidas(d), "radio": radio * 0.1, "techo": -techo * 0.1}


def main():
    afs, salida = sys.argv[1], sys.argv[2]
    esc = int(sys.argv[3], 0) if len(sys.argv) > 3 else 0
    b, info = exportar(afs, esc)
    os.makedirs(salida, exist_ok=True)
    ruta = os.path.join(salida, "e%02d_col.bin" % esc)
    with open(ruta, "wb") as fo:
        fo.write(b)
    nv, nt, cx, cz, ni = struct.unpack_from("<5I", b, 8)
    print("%s: %d bytes, %d triángulos (de %d del juego), %d vértices, %d x %d celdas, %d índices, radio %.0f m, "
          "techo %.1f m" % (ruta, len(b), nt, info["juego"], nv, cx, cz, ni, info["radio"], info["techo"]))


if __name__ == "__main__":
    main()
