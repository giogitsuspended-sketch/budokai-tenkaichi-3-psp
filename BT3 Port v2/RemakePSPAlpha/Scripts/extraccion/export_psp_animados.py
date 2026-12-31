#!/usr/bin/env python3
"""Exporta los objetos animados de los escenarios (StgModel_DrawAnims, src/battle/stgm_a.c): el avión, el vehículo y las palmeras de los escenarios 4 y 27, las
palmeras de Kame House (12), lo que cuelga en el 17 y las rocas que flotan en el 18. Las palmeras del 5 van aparte (export_psp_mecidos.py).

    python3 export_psp_animados.py <PZS3US1.AFS> <carpeta de assets> [escenario ...]

Origen: miembro 9 del paquete del escenario (archivo 0x171 + e): por animación, sus texturas, su modelo (nodos en cadena, Vu1Node) y su pista de claves
(Vu1Track). Los sitios, en los objetos del miembro 2 (StgObjDef, +0x08 = animación, desde 1). El juego lleva el modelo a un punto con
Vu1Node_Animate (src/sys/vu1_packet.c) y mezcla la matriz de cada nodo con la de su padre (VU1, programa 8). Lo mismo hace graficos/animados.rs.

Salida e<NN>_ani.bin (little endian, todo alineado a 16):
  "BT3N", u32 versión = 1, u32 modelos, u32 objetos, u32 dónde están las texturas (paquete BT3T), u32 bytes, 8 bytes 0
  modelo, 16 B: u32 nodos, u32 dónde, f32 fotogramas, f32 radio de lo que alcanza en su animación desde el objeto (m)
  objeto, 32 B: u16 modelo, u16 objeto del escenario (0xFFFF: no se rompe), f32 sitio x y z, f32 giro x y z (radianes); coordenadas del juego
  nodo, 48 B: i32 padre (-1: el objeto), u32 claves, u32 dónde, u32 lotes, u32 dónde, f32 origen x y z, f32 origen del padre x y z, 4 B 0
  clave, 28 B: f32 fotograma, f32 sitio x y z, f32 giro x y z. Sin las que salen solas de unir las de los lados
  lote, 40 B: u32 textura, u32 índices (u16), u32 dónde, f32 escala de la posición, f32 escala u, v, f32 desplazamiento u, v, u32 vértices, u32 dónde
  vértice, 20 B: u8 peso del nodo y del padre (128 = 1), u16 u, v, 2 B 0, RGBA (128 = 1.0; alfa, 255), s16 x, y, z, 2 B 0

Datos del juego: la salida no se comparte. Escrito por Claude para mofazz.
"""
import math, os, struct, sys
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import bt3tex  # noqa: E402
import export_psp_cielo as ec  # noqa: E402
import mipmaps_psp  # noqa: E402
import reducir_malla as rm  # noqa: E402
from afs_list import read_id  # noqa: E402
from export_psp_interfaz import paquete  # noqa: E402

ESCENARIOS = (4, 12, 17, 18, 27)
u32, u16, a16 = ec.u32, ec.u16, ec.a16
# Una malla rígida de más triángulos que esto se reduce sin que se note a la distancia a la que está (las rocas del 18, de 1000 cada una)
MUCHOS = 500


def leer_nodos(b, m, pista):
    """[(padre, claves, origen, origen del padre, tiras)]. El padre es el nodo cuya matriz estaba puesta al entrar (la pila de Vu1Node_Animate)."""
    out, o, t, pila, actual = [], m + u32(b, m) // 4 * 4, pista, [], -1
    while True:
        tam, quita, fin, malla = struct.unpack_from("<4i", b, o)
        n = u16(b, t + 10)
        cl = [(struct.unpack_from("<i", b, t + 28 + k * 32)[0], *struct.unpack_from("<3f", b, t + 16 + k * 32),
               *struct.unpack_from("<3f", b, t + 32 + k * 32)) for k in range(n)]
        tiras, p = [], o + 0xF0
        while malla and p < o + tam:
            if u32(b, p) != 0x6C038000:
                p += 4
                continue
            c = p + 4
            k = u32(b, c + 32) & 0x7FFF
            tiras.append(((u32(b, c + 36) >> 15) & 7, struct.unpack_from("<Q", b, c + 16)[0],
                          [struct.unpack_from("<4f4f2f", b, c + 52 + i * 48) for i in range(k)]))
            p = c + 52 + k * 48
        pila.append(actual)
        out.append((actual, cl, struct.unpack_from("<3f", b, o + 0x30), struct.unpack_from("<3f", b, o + 0x40), tiras))
        actual = len(out) - 1
        for _ in range(quita):
            actual = pila.pop()
        if fin:
            return out
        o += tam
        t += 16 + n * 32


def sin_sobras(cl):
    """Las claves que hacen falta: las demás salen de unir en línea recta las de los lados, que es lo que hace el juego."""
    sale, i = [cl[0]], 0
    while i < len(cl) - 1:
        j = i + 1
        while j + 1 < len(cl):
            a, b = np.array(cl[i]), np.array(cl[j + 1])
            t = (np.array([c[0] for c in cl[i + 1:j + 1]]) - a[0]) / (b[0] - a[0])
            if np.abs(np.array(cl[i + 1:j + 1])[:, 1:] - (a[1:] + t[:, None] * (b - a)[1:])).max() > 2e-3:
                break
            j += 1
        sale.append(cl[j])
        i = j
    return sale


def desenrollar(cl):
    """Las hélices y las ruedas: una clave cada 5 fotogramas con el ángulo dentro de una vuelta. Sin cortar el ángulo bastan unas pocas. (En el juego, al
    empezar cada vuelta el tramo va hacia atrás: no se nota, y aquí se pierde.)"""
    if len(cl) < 100:
        return cl
    a = np.array(cl)
    paso = np.median(np.diff(a[:, 4:], axis=0), axis=0)
    for i in range(1, len(a)):
        a[i, 4:] += np.round((a[i - 1, 4:] + paso - a[i, 4:]) / (2 * math.pi)) * 2 * math.pi
    return [tuple(x) for x in a]


def a_la_mitad(t):
    """El paquete BT3T `t` con sus imágenes de 256 x 256 a 128 x 128: son de lo que vuela a más de 60 m."""
    n = u32(t, 8)
    cab, cuerpo = b"", b""
    for i in range(n):
        w, h, bits, marca, col, pix, pal = struct.unpack_from("<HHBBHII", t, 16 + i * 16)
        p = t[pal:pal + col * 4]
        x = t[pix:pix + w * h * bits // 8]
        if (w, h, bits) == (256, 256, 8):
            m = np.asarray(mipmaps_psp.mipmaps(np.frombuffer(x, np.uint8).reshape(256, 256), 8, p)[0], np.uint8).reshape(128, 128)
            w, h, x = 128, 128, m.tobytes()
        o = 16 + n * 16 + len(cuerpo)
        cuerpo += a16(x)
        cab += struct.pack("<HHBBHII", w, h, bits, marca, col, o, 16 + n * 16 + len(cuerpo))
        cuerpo += a16(p)
    return b"BT3T" + struct.pack("<III", 1, n, 0) + cab + cuerpo


def giro(x, y, z):
    """Ry * Rx * Rz (Vu0Cur_RotateYXZ y RotateZXY)."""
    cx, sx, cy, sy, cz, sz = math.cos(x), math.sin(x), math.cos(y), math.sin(y), math.cos(z), math.sin(z)
    return np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]]) @ np.array([[1, 0, 0], [0, cx, -sx], [0, sx, cx]]) @ np.array([[cz, -sz, 0], [sz, cz, 0], [0, 0, 1]])


def en(cl, f):
    for a, b in zip(cl, cl[1:]):
        if a[0] <= f <= b[0]:
            t = (f - a[0]) / (b[0] - a[0])
            return [x + (y - x) * t for x, y in zip(a[1:], b[1:])]
    return cl[0][1:]


def poses(N, f):
    """[(giro, sitio)] de cada nodo en el fotograma `f`, desde el objeto. Lo mismo que graficos/animados.rs."""
    M = []
    for padre, cl, *_ in N:
        R, T = M[padre] if padre >= 0 else (np.eye(3), np.zeros(3))
        v = en(cl, f)
        M.append((R @ giro(*v[3:]), T + R @ np.array(v[:3])))
    return M


def malla(tiras, cual, rigida):
    """{textura: [vértices (pos, peso, rgb, uv)]} en triángulos sueltos."""
    sale = {}
    for prim, tex0, q in tiras:
        for c in ec.triangulos(prim, len(q)):
            sale.setdefault(cual[tex0 >> 37 & 0x3FFF], []).append([(q[i][:3], q[i][3], q[i][4:7], q[i][8:10]) for i in c])
    if rigida and sum(map(len, sale.values())) > MUCHOS:
        for k, T in sale.items():
            P, U, C = (np.array([[v[j] for v in t] for t in T], float) for j in (0, 3, 2))
            tam = np.linalg.norm(np.ptp(P.reshape(-1, 3), 0))
            P, U, C, _, _ = rm.reducir(P, U, C, np.zeros(len(P), int), 0.004 * tam, minimo=200, peso_uv=0.1, peso_luz=0.02)
            sale[k] = [[(tuple(p), 1.0, tuple(c), tuple(u)) for p, u, c in zip(*t)] for t in zip(P, U, C)]
    return sale


def exportar(afs, e):
    f = read_id(afs, 0x171 + e)
    b = f[u32(f, 36) // 4 * 4:u32(f, 40)]
    data = u32(f, 8) // 4 * 4
    defs = [struct.unpack_from("<4i4I3f4x3f4x", f, data + u32(f, data + 12) + i * 0x40) for i in range(u32(f, data + 8))]
    objs = [(q[2] - 1, 0xFFFF if q[1] & 0x40000000 else i, q[8:11], q[11:14]) for i, q in enumerate(defs) if q[2] > 0]
    nm = u32(b, 8) // 3
    texs, tablas, datos, tris = [], [], bytearray(), 0
    ini = 32 + nm * 16 + len(objs) * 32
    ini += -ini % 16

    def meter(x):
        o = ini + len(datos)
        datos.extend(a16(x))
        return o

    base = 0
    for k in range(nm):
        ot, om, op = struct.unpack_from("<3I", b, 16 + 12 * k)
        N = leer_nodos(b, om, op)
        largo = u16(b, op + 12)
        t = a_la_mitad(paquete(b[ot:om]))
        n = u32(t, 8)
        cbp = sorted({x[1] >> 37 & 0x3FFF for q in N for x in q[4]})
        if len(cbp) != n:
            raise SystemExit("e%02d: el modelo %d usa %d texturas de %d" % (e, k, len(cbp), n))
        cual = {c: base + i for i, c in enumerate(cbp)}
        if t in texs:       # las tres palmeras del 4 llevan las mismas
            base_t = sum(u32(x, 8) for x in texs[:texs.index(t)])
            cual = {c: base_t + i for i, c in enumerate(cbp)}
        else:
            base += n
            texs.append(t)
        nodos, radio = b"", 0.0
        P = poses(N, 0)
        puntas = []
        for h, (padre, cl, o, op_, tiras) in enumerate(N):
            m = malla(tiras, cual, all(v[3] == 1.0 for x in tiras for v in x[2]))
            lotes = b""
            for tx, T in sorted(m.items()):
                V = [v for q in T for v in q]
                tris += len(T)
                pos, uv = np.array([v[0] for v in V]), np.array([v[3] for v in V])
                esc = max(1e-3, float(np.abs(pos).max())) * 32768 / 32767
                u0, du = uv.min(0), np.maximum(np.ptp(uv, 0), 1e-4)
                x = list(struct.pack("<2B2H2x4B3h2x", int(v[1] * 128 + 0.5), 128 - int(v[1] * 128 + 0.5), *(int(c * 65535 + 0.5) for c in (w - u0) / du),
                                         *(max(0, min(255, int(c + 0.5))) for c in v[2]), 255, *(int(round(c / esc * 32768)) for c in v[0])) for v, w in zip(V, uv))
                num = {}
                ix = [num.setdefault(y, len(num)) for y in x]
                lotes += struct.pack("<3I5f2I", tx, len(ix), meter(struct.pack("<%dH" % len(ix), *ix)), esc, *(du * 32768 / 65535), *u0, len(num), meter(b"".join(num)))
                puntas.append((h, np.abs(pos - np.array(o)).max(0)))
            c = sin_sobras(desenrollar(cl))
            nodos += struct.pack("<i4I6f4x", padre, len(c), meter(b"".join(struct.pack("<7f", *q) for q in c)), len(lotes) // 40,
                                 meter(lotes) if lotes else 0, *o, *op_)
        for fr in range(0, largo + 1, max(1, largo // 40)):
            P = poses(N, fr)
            radio = max([radio] + [np.linalg.norm(P[h][1]) + np.linalg.norm(q) for h, q in puntas])
        tablas.append(struct.pack("<2I2f", len(N), meter(nodos), largo, radio * 0.1))
    # las texturas de todos, en un solo paquete
    n = sum(u32(t, 8) for t in texs)
    cab, cuerpo = b"", b""
    for t in texs:
        k = u32(t, 8)
        mueve = 16 + n * 16 + len(cuerpo) - 16 - k * 16
        for i in range(k):
            w = list(struct.unpack_from("<HHBBHII", t, 16 + i * 16))
            cab += struct.pack("<HHBBHII", *w[:5], w[5] + mueve, w[6] + mueve)
        cuerpo += t[16 + k * 16:]
    ot = meter(b"BT3T" + struct.pack("<III", 1, n, 0) + cab + cuerpo)
    # el archivo ya trae y y z cambiadas de signo (BtlStage_BindData)
    ob = b"".join(struct.pack("<2H6f4x", m, i, p[0], -p[1], -p[2], *(math.radians(x) for x in g)) for m, i, p, g in objs)
    sale = struct.pack("<4s5I8x", b"BT3N", 1, nm, len(objs), ot, ini + len(datos)) + b"".join(tablas) + ob
    return sale + bytes(ini - len(sale)) + bytes(datos), len(objs), tris


def main():
    if len(sys.argv) < 3:
        raise SystemExit(__doc__)
    for e in [int(x) for x in sys.argv[3:]] or ESCENARIOS:
        x, n, t = exportar(sys.argv[1], e)
        with open(os.path.join(sys.argv[2], "e%02d_ani.bin" % e), "wb") as f:
            f.write(x)
        print("e%02d_ani.bin: %d bytes, %d objetos, %d triángulos en sus modelos" % (e, len(x), n, t))


if __name__ == "__main__":
    main()
