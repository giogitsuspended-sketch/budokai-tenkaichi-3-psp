#!/usr/bin/env python3
"""Objetos rompibles de un escenario, aparte del terreno (lo usan export_psp_mapa.py y export_psp_colision.py).

Fuente (Source/repo): include/battle/stg_a.h, stgm_a.h, src/battle/stg_a_b.c, stgm_a.c, src/sys/gfxm_e_d.c
(BtlStage_Relocate: los desplazamientos del modelo cuentan palabras desde su base).
- StgObj (0x50 B): cuenta en m+0x44, tabla en m+0x48. +0x0C: parts[6] ([0] [2] [4] enteras, [1] [3] [5] rotas), +0x24
  número de trozos, +0x28 su lista, +0x2C largo de la caída (0 = 0x94 cuadros).
- StgPart (0x20 B): u16 mallas, u16 flags, lista de mallas, nodo, radio, centro.
- StgNode: matriz, +0x40 claves, +0x44 lista de StgKey (0x20 B: x y z, cuadro, giros en grados), +0x48 último cuadro. Con
  una sola clave el trozo es un cuerpo rígido (StgNode_IsRigid).
- StgObjDef (0x40 B, bloque de parámetros +0x08 / +0x0C): resistencia, tipo, -, padre.
El juego dibuja la versión entera o la rota según el objeto esté roto (BtlStage_BreakObj); antes de esto el exportador
metía las dos en el terreno a la vez.

Salidas (little endian, unidades del port: juego x 0.1 con y y z cambiadas de signo):
- e<NN>_obj.bin ("BT3O", versión 2: impostores con vistas desde arriba): la geometría entera y rota, con el formato de e<NN>_arboles.bin:
    cabecera 32 bytes: "BT3O", u32 versión, u32 partes, u32 lotes, u32 objetos, 3 x u32 0
    parte    64 bytes: f32 x, y, z, radio (esfera), u32 primer lote, u16 lotes, u16 objeto, u16 rota (0 / 1), u16 entrada
                       del impostor en el BT3T (0xFFFF = no tiene), f32 x, y, z del pie del impostor, f32 ancho y alto
                       de su rectángulo (m), u32 color ABGR, u32 primer lote y
                       u32 lotes de su tapa del suelo (tapas_mapa.py: solo con el impostor), u32 0
    lote     40 bytes, vértices e índices: como en e<NN>_mapa.bin
- e<NN>_esc.bin ("BT3E", versión 1): definiciones de los objetos y sus trozos (grupo 6, escombros):
    cabecera 64 bytes: "BT3E", u32 versión, u32 objetos, u32 trozos, u32 claves, u32 lotes, u32 vértices, u32 desplazamiento
                       de los objetos, trozos, claves, lotes y vértices, 4 x u32 0
    objeto   48 bytes: s32 resistencia, u32 tipo, s32 padre (-1 ninguno), s32 largo de la caída, f32 x, y, z, radio
                       (parts[0]), u32 primer trozo, u32 trozos, u32 con parts[0], u32 0
    trozo    32 bytes: f32 radio (m), f32 escala de sus vértices (m), u32 primera clave, u32 claves, u32 primer lote,
                       u32 lotes, u32 último cuadro, u32 rígido
    clave    32 bytes: f32 x, y, z (m), f32 cuadro, f32 giros x, y, z (radianes, ejes del juego), u32 0
    lote     32 bytes: u32 entrada del BT3T, u32 primer vértice, u32 vértices (tira de triángulos), 2 x f32 escala y
                       2 x f32 desplazamiento de las uv, u32 0
    vértice  16 bytes: 2 x u16 uv (/ 32768 x escala + desplazamiento), u32 color ABGR, 3 x s16 posición local
                       (/ 32768 x escala del trozo), s16 0
"""
import math, struct
import numpy as np

import export_psp_cielo as ec
import rapido

u32, u16, a16 = ec.u32, ec.u16, ec.a16
s32 = lambda b, o: struct.unpack_from("<i", b, o)[0]
f32 = lambda b, o: struct.unpack_from("<f", b, o)[0]
GRUPO_ESCOMBROS = 6
MAX_OBJ = 64           # objMask del juego es de 64 bits (StgCol_QueryZone)
MAX_VERT_LOTE = 2000   # escenario.rs MAX_VISTA = 2048
SIN_IMPOSTOR = 0xFFFF
VISTAS = 4             # vistas de un impostor: cada 90 grados alrededor de la vertical, a ras de suelo y desde arriba
LADO_VISTA = 64        # píxeles; el atlas es de 128 x 256: arriba las 4 a ras de suelo y debajo las 4 desde arriba
CABECEO = math.radians(40.0)  # de las vistas desde arriba; igual en Logic/src/graficos/impostor.rs
VERSION_OBJ = 2
MAX_ALARGADO = 2.0     # ancho mayor / menor visto de lado...
ANCHO_LIBRE = 80.0     # ...salvo en objetos de menos de 8 m (unidades del juego)
MIN_TRI_IMPOSTOR = 24  # por debajo el rectángulo no ahorra nada


def _parte(m, w):
    if w in (0, 0xFFFFFFFF):
        return None
    o = w * 4
    n, l = u16(m, o), u32(m, o + 4) * 4
    return {"mallas": [u32(m, l + i * 4) * 4 for i in range(n)], "nodo": u32(m, o + 8) * 4,
            "radio": f32(m, o + 12), "centro": struct.unpack_from("<3f", m, o + 16)}


def leer(d, m):
    """Los objetos del escenario: lista de {hp, tipo, padre, fin, partes: [6], trozos: [...]}; d = archivo, m = modelo."""
    n, o0 = u32(m, 0x44), u32(m, 0x48) * 4
    data = u32(d, 8) // 4 * 4
    nd, od = u32(d, data + 8), data + u32(d, data + 12)
    if n > MAX_OBJ:
        raise SystemExit("%d objetos rompibles: el juego admite %d" % (n, MAX_OBJ))
    out = []
    for i in range(n):
        o = o0 + i * 0x50
        nt, lt = u32(m, o + 0x24), u32(m, o + 0x28) * 4
        # StgObj_LoadDef: resistencia, tipo y padre de la definición del mismo número
        hp, tipo, _, padre = struct.unpack_from("<4i", d, od + i * 0x40) if i < nd else (0, 0, 0, -1)
        out.append({"hp": hp, "tipo": tipo & 0xFFFFFFFF, "padre": padre, "fin": s32(m, o + 0x2C) or 0x94,
                    "partes": [_parte(m, u32(m, o + 0xC + 4 * k)) for k in range(6)],
                    "trozos": [p for p in (_parte(m, u32(m, lt + 4 * j)) for j in range(nt)) if p and p["nodo"]]})
    return out


def duenos(objs):
    """{dirección de la malla: (objeto, 0 entera / 1 rota)}"""
    return {a: (i, k & 1) for i, ob in enumerate(objs) for k, p in enumerate(ob["partes"]) if p for a in p["mallas"]}


def materiales(m, g):
    """{dirección de la malla: textura} del grupo g"""
    G = u32(m, 0x1C) * 4 + g * 8
    out = {}
    for k in range(u16(m, G + 2)):
        M = u32(m, G + 4) * 4 + k * 16
        for j in range(u16(m, M + 2)):
            out[u32(m, M + 4) * 4 + j * 16] = u16(m, M)
    return out


def texturas_trozos(m, objs):
    mat = materiales(m, GRUPO_ESCOMBROS)
    return {mat[a] for ob in objs for p in ob["trozos"] for a in p["mallas"] if a in mat}


def f(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def _color(v):
    c = [max(0, min(255, int(math.floor(x + 0.5)))) for x in v[3:6]]
    a = max(0, min(255, int(math.floor(v[6] * 255.0 / 128.0 + 0.5))))
    return c[0] | (c[1] << 8) | (c[2] << 16) | (a << 24)


def escombros(m, objs, entrada):
    """e<NN>_esc.bin"""
    mat = materiales(m, GRUPO_ESCOMBROS)
    to, tt, tc, tl, tv = b"", b"", b"", b"", bytearray()
    nt = nc = nl = nv = 0
    for ob in objs:
        p0 = ob["partes"][0]
        cen = p0["centro"] if p0 else (0.0, 0.0, 0.0)
        to += struct.pack("<iIii4f4I", ob["hp"], ob["tipo"], ob["padre"], ob["fin"], cen[0] * 0.1, -cen[1] * 0.1,
                          -cen[2] * 0.1, (p0["radio"] if p0 else 0.0) * 0.1, nt, len(ob["trozos"]), 1 if p0 else 0, 0)
        for p in ob["trozos"]:
            nodo = p["nodo"]
            n, lc = s32(m, nodo + 0x40), u32(m, nodo + 0x44) * 4
            por_tex = {}
            for a in p["mallas"]:
                if a not in mat:
                    raise SystemExit("un trozo usa una malla fuera del grupo 6")
                for prim, vs in ec.lotes_de_cadena(m, u32(m, a + 8) * 4):
                    # src/vu1/prog7.vsm: los 16 bits bajos de la palabra w son una marca: el triángulo que acaba en ese
                    # vértice no se dibuja (w no es un número)
                    no = [struct.unpack("<I", struct.pack("<f", v[3]))[0] & 0xFFFF != 0 for v in vs]
                    vs = [list(v[0:3]) + list(v[4:10]) for v in vs]
                    if prim == 4:
                        tiras = tramos(vs, no)
                    else:
                        tiras = [[vs[i] for i in t] for t in ec.triangulos(prim, len(vs))]
                    tira = por_tex.setdefault(mat[a], [])
                    for t in tiras:
                        if len(t) < 3:
                            continue
                        if tira:
                            tira += [tira[-1], t[0]]  # triángulos de área 0 que unen las tiras
                        tira += t
            todos = [v for t in por_tex.values() for v in t]
            escala = f(max([abs(c) for v in todos for c in v[0:3]] + [1e-3]) * 0.1 * 32768.0 / 32767.0)
            tt += struct.pack("<2f6I", p["radio"] * 0.1, escala, nc, n, nl, len(por_tex), max(s32(m, nodo + 0x48), 0),
                              1 if n == 1 else 0)
            for k in range(n):
                x, y, z, cu, rx, ry, rz = struct.unpack_from("<3fi3f", m, lc + k * 0x20)
                r = math.pi / 180.0
                tc += struct.pack("<7fI", x * 0.1, -y * 0.1, -z * 0.1, float(cu), rx * r, ry * r, rz * r, 0)
            for t in sorted(por_tex):
                vs = por_tex[t]
                lo = [f(min(v[7 + k] for v in vs)) for k in (0, 1)]
                es = [f((max(v[7 + k] for v in vs) - lo[k]) / 1.99) or 1.0 for k in (0, 1)]
                tl += struct.pack("<3I4fI", entrada[t], nv, len(vs), es[0], es[1], lo[0], lo[1], 0)
                for v in vs:
                    q = [max(0, min(65535, int(math.floor((v[7 + k] - lo[k]) / es[k] * 32768.0 + 0.5)))) for k in (0, 1)]
                    pos = [max(-32767, min(32767, int(math.floor(c * 0.1 / escala * 32768.0 + 0.5))))
                           for c in (v[0], -v[1], -v[2])]
                    tv += struct.pack("<2HI4h", q[0], q[1], _color(v), pos[0], pos[1], pos[2], 0)
                nv += len(vs)
                nl += 1
            nc += n
            nt += 1
    oo = 64
    ot = oo + len(to)
    oc = ot + len(tt)
    ol = oc + len(tc)
    ov = ol + len(tl)
    cab = b"BT3E" + struct.pack("<11I", 1, len(objs), nt, nc, nl, nv, oo, ot, oc, ol, ov) + bytes(16)
    return cab + to + tt + tc + tl + bytes(tv)


def tramos(vs, no):
    """Las tiras seguidas de triángulos que sí se dibujan (no[i]: el que acaba en el vértice i, no)."""
    out, act = [], []
    for i in range(2, len(vs)):
        if no[i]:
            if act:
                out.append(act)
            act = []
        else:
            act = act + [vs[i]] if act else [vs[i - 2], vs[i - 1], vs[i]]
    return out + ([act] if act else [])


def geometria(piezas, tesela, entrada, impostores, nobj, tapas=None):
    """e<NN>_obj.bin. piezas: {(objeto, rota): [(grupo, textura, tri)]}; tesela: export_psp_mapa.tesela;
    impostores: {objeto: (entrada, pie, ancho, alto, color)}; tapas: {objeto: [(grupo, textura, tri)]} (tapas_mapa.py)"""
    tab, lotes = b"", []
    for (ob, rota) in sorted(piezas):
        te = tesela(piezas[(ob, rota)], 0, entrada)
        ls = [x for lo in te["lotes"] for x in partir(lo)]
        imp = impostores.get(ob) if rota == 0 else None
        tapa = [x for lo in tesela(tapas[ob], 0, entrada)["lotes"] for x in partir(lo)] if imp and tapas and tapas.get(ob) else []
        e, pie, ancho, alto, color = imp or (SIN_IMPOSTOR, (0.0, 0.0, 0.0), 0.0, 0.0, 0)
        tab += struct.pack("<4fI4H5f4I", te["c"][0], te["c"][1], te["c"][2], te["r"], len(lotes), len(ls), ob, rota, e,
                           pie[0], pie[1], pie[2], ancho, alto, color, len(lotes) + len(ls), len(tapa), 0)
        lotes += ls + tapa
    off = (32 + len(tab) + len(lotes) * 40 + 15) // 16 * 16
    tl, cuerpo = b"", bytearray()
    for g, e, vb, ix, lado, (cen, r) in lotes:
        ov = off + len(cuerpo)
        cuerpo += a16(b"".join(vb))
        oi = off + len(cuerpo)
        cuerpo += a16(struct.pack("<%dH" % len(ix), *ix))
        tl += struct.pack("<BBHIIIIf4f", g, e, 0, len(vb), ov, len(ix), oi, lado, cen[0], cen[1], cen[2], r)
    b = b"BT3O" + struct.pack("<7I", VERSION_OBJ, len(piezas), len(lotes), nobj, 0, 0, 0) + tab + tl
    return b + bytes(off - len(b)) + bytes(cuerpo)


def partir(lote):
    """Un lote de más de MAX_VERT_LOTE vértices, en varios (misma esfera y lado: valen para todos)."""
    g, e, vb, ix, lado, esf = lote
    if len(vb) <= MAX_VERT_LOTE:
        return [lote]
    out, vs, num, ii = [], [], {}, []
    for k in range(0, len(ix), 3):
        t = ix[k:k + 3]
        if len(vs) + 3 > MAX_VERT_LOTE:
            out.append((g, e, vs, ii, lado, esf))
            vs, num, ii = [], {}, []
        for i in t:
            if i not in num:
                num[i] = len(vs)
                vs.append(vb[i])
            ii.append(num[i])
    return out + [(g, e, vs, ii, lado, esf)]


# ---- impostores (no son del juego: la misma idea que la silueta de los árboles, arboles_mapa.py) ----

def _pintar(tris, tex, tam_x, tam_y, ancho, alto, cx, cz, suelo, ang, cabeceo=0.0):
    """Vista en paralelo desde el ángulo `ang` alrededor de la vertical: RGBA (tam_y x tam_x), con el color de vértice
    (128 = 1.0). El ojo está en (sen, cos)(ang) del port mirando al eje (cx, cz); con `cabeceo`, además, desde arriba, y la
    imagen abarca en vertical todo el cilindro del objeto (impostor.rs `semialto`)."""
    col = np.zeros((tam_y, tam_x, 4), np.float64)
    prof = np.full((tam_y, tam_x), -1e18)
    sa, ca = math.sin(ang), math.cos(ang)
    sf, cf = math.sin(cabeceo), math.cos(cabeceo)
    semi = alto * 0.5 * cf + ancho * 0.5 * sf
    c = rapido.lib()
    if c:
        # los índices y la paleta de cada textura, seguidos en memoria
        tx = {t: (tex[t][0], tex[t][1], np.ascontiguousarray(tex[t][2], np.uint8), np.ascontiguousarray(tex[t][3], np.uint8)) for t in {t for t, _ in tris}}
        c = c if all(ix.shape == (h, w) and pal.shape[1:] == (4,) for w, h, ix, pal in tx.values()) else None
    for t, tr in tris:
        w, h, ix, pal = tex[t]
        ps = []
        for v in tr:
            x, y, z = v[0] - cx, v[1], -(v[2] - cz)
            hacia, y = x * sa + z * ca, (suelo - y) - alto * 0.5  # hacia el ojo y hacia arriba, desde el centro
            ps.append(((x * ca - z * sa) / ancho * tam_x + tam_x * 0.5, (semi - (y * cf - hacia * sf)) / (2.0 * semi) * tam_y,
                       hacia * cf + y * sf))
        (ax, ay, az), (bx, by, bz), (qx, qy, qz) = ps
        area = (bx - ax) * (qy - ay) - (by - ay) * (qx - ax)
        if abs(area) < 1e-9:
            continue
        i0, i1 = max(0, int(math.floor(min(ax, bx, qx)))), min(tam_x - 1, int(math.floor(max(ax, bx, qx))))
        j0, j1 = max(0, int(math.floor(min(ay, by, qy)))), min(tam_y - 1, int(math.floor(max(ay, by, qy))))
        if i0 > i1 or j0 > j1:
            continue
        if c:
            v = np.array([ps[k] + (tr[k][7], tr[k][8], tr[k][3], tr[k][4], tr[k][5]) for k in range(3)], np.float64)
            c.pintar(v.ctypes.data, tx[t][2].ctypes.data, tx[t][3].ctypes.data, w, h, i0, i1, j0, j1, area, tam_x, prof.ctypes.data, col.ctypes.data)
            continue
        px, py = np.meshgrid(np.arange(i0, i1 + 1) + 0.5, np.arange(j0, j1 + 1) + 0.5)
        wa = ((bx - px) * (qy - py) - (by - py) * (qx - px)) / area
        wb = ((qx - px) * (ay - py) - (qy - py) * (ax - px)) / area
        wc = 1.0 - wa - wb
        z = wa * az + wb * bz + wc * qz
        s = wa * tr[0][7] + wb * tr[1][7] + wc * tr[2][7]
        q = wa * tr[0][8] + wb * tr[1][8] + wc * tr[2][8]
        texel = pal[ix[np.floor(q * h).astype(np.int64) % h, np.floor(s * w).astype(np.int64) % w]].astype(np.float64)
        pp = prof[j0:j1 + 1, i0:i1 + 1]
        ok = (wa >= 0) & (wb >= 0) & (wc >= 0) & (z > pp) & (texel[..., 3] >= 254)
        if not ok.any():
            continue
        pp[ok] = z[ok]
        cc = col[j0:j1 + 1, i0:i1 + 1]
        for k in range(3):
            lum = (wa * tr[0][3 + k] + wb * tr[1][3 + k] + wc * tr[2][3 + k]) / 128.0
            cc[..., k][ok] = np.minimum(255.0, texel[..., k] * lum)[ok]
        cc[..., 3][ok] = 255.0
    return col


def paleta16(rgba):
    """(índices, 4, paleta RGBA de 16) de una imagen RGBA: 0 = transparente y 15 colores (corte por la mediana)."""
    h, w, _ = rgba.shape
    dentro = rgba[..., 3] >= 128
    px = rgba[dentro][:, :3]
    cajas = [px] if len(px) else []
    while cajas and len(cajas) < 15:
        k = max(range(len(cajas)), key=lambda i: (float(np.ptp(cajas[i], axis=0).max()) * len(cajas[i]) ** 0.5, -i))
        c = cajas[k]
        eje = int(np.ptp(c, axis=0).argmax())
        if np.ptp(c[:, eje]) < 1.0:
            break
        c = c[np.argsort(c[:, eje], kind="stable")]
        n = len(c) // 2
        cajas[k:k + 1] = [c[:n], c[n:]]
    cols = np.array([c.mean(axis=0) for c in cajas]) if cajas else np.zeros((1, 3))
    cual = rapido.mas_cercano(rgba[..., :3].reshape(-1, 3), cols)[0].reshape(h, w)
    idx = np.where(dentro, cual + 1, 0).astype(np.uint8)
    pal = np.zeros((16, 4), np.uint8)
    pal[1:1 + len(cols), :3] = np.clip(np.floor(cols + 0.5), 0, 255)
    pal[1:1 + len(cols), 3] = 255
    # el transparente, del color medio: al reducir y filtrar no sale un borde negro
    if len(px):
        pal[0, :3] = px.mean(axis=0)
    return idx, 4, pal.tobytes()


def silueta16(arbol, med, tex, tam=128, cabeceo=0.0):
    """La silueta de un árbol (arboles_mapa.silueta: vista por el eje z del juego, sin color de vértice), 16 colores; con
    `cabeceo`, desde arriba."""
    blancos = [(t, [v[0:3] + [128.0, 128.0, 128.0] + v[6:9] for v in tr]) for g, t, tr in arbol["piezas"] if g == 2]
    tx = {t: (w, h, ix, np.frombuffer(pal, dtype=np.uint8).reshape(-1, 4)) for t, (w, h, ix, pal) in tex.items()}
    return paleta16(_pintar(blancos, tx, tam, tam, 2.0 * med["radio"], med["alto"], med["x"], med["z"], med["suelo"], 0.0, cabeceo))


def impostor(piezas, tex):
    """El atlas de vistas y las medidas de la versión entera de un objeto, o None si no compensa.
    -> ((índices, bits, paleta), pie en el port, ancho m, alto m, color)"""
    tris = [(t, tr) for g, t, tr in piezas if g == 2]
    if len(tris) < MIN_TRI_IMPOSTOR:
        return None
    vs = [v for _, tr in tris for v in tr]
    xs, ys, zs = [v[0] for v in vs], [v[1] for v in vs], [v[2] for v in vs]
    cx, cz, suelo = (min(xs) + max(xs)) * 0.5, (min(zs) + max(zs)) * 0.5, max(ys)
    radio = max(math.hypot(v[0] - cx, v[2] - cz) for v in vs)
    alto = suelo - min(ys)
    if radio <= 0.0 or alto <= 0.0:
        return None
    # un muro largo no puede girar hacia la cámara: se notaría en sus extremos
    anchos = []
    for k in range(12):
        a = k * math.pi / 12
        q = [v[0] * math.cos(a) + v[2] * math.sin(a) for v in vs]
        anchos.append(max(q) - min(q))
    if max(anchos) > ANCHO_LIBRE and max(anchos) > MAX_ALARGADO * min(anchos):
        return None
    n = LADO_VISTA
    at = np.zeros((4 * n, 2 * n, 4))
    for k in range(2 * VISTAS):
        at[(k // 2) * n:(k // 2 + 1) * n, (k % 2) * n:(k % 2 + 1) * n] = _pintar(
            tris, tex, n, n, 2.0 * radio, alto, cx, cz, suelo, (k % VISTAS) * math.pi / 2, CABECEO if k >= VISTAS else 0.0)
    # el port dobla el color (Fragment2X): 0x80 = la imagen tal cual
    return paleta16(at), (f(cx * 0.1), f(-suelo * 0.1), f(-cz * 0.1)), f(radio * 0.2), f(alto * 0.1), 0xFF808080
