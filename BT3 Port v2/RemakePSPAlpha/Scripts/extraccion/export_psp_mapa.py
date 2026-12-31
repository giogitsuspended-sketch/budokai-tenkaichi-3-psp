#!/usr/bin/env python3
"""Exporta el terreno de un escenario (el escenario propiamente dicho, sin el cielo) para el programa de PSP.

    python3 export_psp_mapa.py <PZS3US1.AFS original> <carpeta salida> [escenario (0 = Yermo, mediodía)]

Fuente: el modelo del archivo del escenario (id 0x171 + escenario; formato en export_psp_cielo.py). StgModel_Draw
(src/battle/stgm_a.c) dibuja, después del cielo (grupos 0 y 1):
- grupo 2, el escenario (STGM_GRP_MAIN): con profundidad, TEST_1 0x507FB (StgModel_SetTestOpaque: alfa >= 0x7F y
  profundidad >=). Sus materiales con una textura del cielo (la franja baja de la cúpula) van en e<NN>_cielo.bin.
- grupos 3, 4 y 5 (STGM_GRP_BLEND_A..C): StgModel_SetBlendEnv: sin escribir profundidad, TEST_1 0x54000 (sin prueba
  de alfa, profundidad >=, DATE con FBA 1: cada píxel se mezcla una sola vez por grupo), mezcla ALPHA_1 0x44.
- grupo 6 (escombros, programa 7 de VU1 con la matriz de cada trozo): solo se ven cuando un objeto se rompe
  (StgModel_FadeDebris). No se exporta.
- los objetos rompibles (StgObj): ni enteros ni rotos van en el terreno; van en e<NN>_obj.bin y sus trozos (grupo 6) en
  e<NN>_esc.bin (objetos_mapa.py), con las texturas en el mismo paquete.
Tampoco: los objetos animados (StgModel_DrawAnims) ni las animaciones de textura (el Yermo no tiene).

Para el GE (no es del juego). El GE no recorta: un triángulo que cruza el plano cercano o con un vértice fuera de la
banda de guarda desaparece entero. Lo dibuja bien si la cámara está a más de K x su lado + C (K = 2, C = 1 m; ver
escenario.rs). Por eso los triángulos del juego se parten por puntos medios hasta lados <= max(32 m, (rho - 80 m) /
3.5), rho = distancia horizontal al centro del escenario del vértice más cercano (la cámara se supone a menos de RC =
80 m del centro).
Un solo nivel de detalle (18-12-2026, pedido del usuario; antes había un LOD 1 de 128 m simplificado,
Docs/escenarios/LOD_DISENO.md): el LOD 0 cubre todo el escenario, teselas de 32 m con esos trozos sin simplificar (el
colapso deforma la textura), un lote por (grupo, textura), nivel 0 y error 0. Lo que el GE no dibuja bien cerca de la
cámara lo recorta la CPU del port. Para no probar cada tesela contra la vista, las teselas van en grupos de descarte
(CULL_LADOS: 512 m, y dentro de 128 m): sin lotes ni geometría propia (no son un nivel de detalle), con la esfera de
sus hijas y `prueba` = PRUEBA_GRUPO, así que el port, si el grupo se ve, siempre baja a sus hijas.
Las capas mezcladas (grupos 3 a 5) solo se exportan a menos de R_MEZCLA del centro (no es del juego: de lejos son
manchas de pocos píxeles que el GE pagaba a ~1 µs por triángulo, MAPA.md).
Partir: el lado que más se pasa de su límite (mayor largo / límite) por el punto medio, hasta que ninguno se pase. La
decisión depende solo del lado y el punto medio es simétrico: los vecinos parten igual su lado común (sin grietas).
Cada trozo va a la tesela del cuadrado de su centro (en x y z).

Salida:
- e<NN>_mapa_tex.bin: paquete BT3T **versión 2** con las texturas que usan los lotes: como la versión 1
  (export_psp_interfaz.py) con mipmaps (no son del juego; regla en mipmaps_psp.py). Cabecera +12 = desplazamiento de la
  tabla de mipmaps (al final, alineada a 16): por entrada 32 bytes, u32 niveles extra n (0..7) y 7 x u32 desplazamiento
  de la imagen del nivel 1..n (0 los que no hay). Los datos de cada entrada: imagen, paleta y sus niveles, cada uno
  alineado a 16; los niveles con el mismo empaquetado que la imagen (4 u 8 bits, filas seguidas). Si el escenario
  tiene árboles, la última entrada es su silueta (arboles_mapa.py; no es del juego).
- e<NN>_mapa.bin ("BT3M", little endian):
    cabecera 32 bytes: "BT3M", u32 versión (3), u32 teselas, u32 lotes, u32 raíces (grupos de descarte), u32 teselas del
                       LOD 0, 2 x u32 0
    tesela   48 bytes: f32 x, y, z, radio (esfera que la contiene, unidades del port), f32 lado más largo,
                       u32 primera hija, u16 hijas, u16 lotes, u32 primer lote, u16 lotes opacos (grupo 2, van
                       primero), u16 nivel (0), f32 prueba (lado con el que el port decide si el GE la dibuja
                       tal cual; 0 = siempre; PRUEBA_GRUPO en los grupos), f32 error (0), u32 0.
                       Orden: por niveles (raíces, sus hijas, las hijas de estas...); las hijas de cada nodo
                       seguidas y después de él, cada grupo por z, x. Las teselas no tienen hijas; los grupos,
                       ningún lote (16 hijas como mucho).
    lote     40 bytes: u8 grupo (2..5), u8 entrada del BT3T, u16 0, u32 vértices, u32 desplazamiento de los vértices,
                       u32 índices (múltiplo de 3), u32 desplazamiento de los índices, f32 lado más largo del lote,
                       f32 x, y, z, radio (su esfera). Los de cada tesela, seguidos y por (grupo, textura); en el LOD 0
                       por (grupo, cuadrado de 8 m, textura): si la tesela (32 m) está cerca, el port decide por lote
                       (solo lo pegado a la cámara pasa por la CPU) con pocas teselas que probar.
    vértice  24 bytes (TEXTURE_32BITF | COLOR_8888 | VERTEX_32BITF): f32 u, v (repetida), u32 color ABGR, f32 x, y, z
                       en unidades del port (juego x 0.1, y y z cambiadas de signo). Color: RGB el byte del juego tal
                       cual (128 = 1.0; el port dibuja con Fragment2X, que dobla el RGB: el GS llega a 2.0 y la PSP
                       sin doblar solo a 1.0); alfa de "128 = 1.0" a "255 = 1.0".
    relleno  ceros hasta un múltiplo de 16.
    índices  u16, cada bloque alineado a 16 bytes. Vértices e índices en el orden de los lotes.
- e<NN>_arboles.bin ("BT3A", solo si el escenario tiene árboles, arboles_mapa.TEXTURAS y arboles_auto.py; sus triángulos ya no van en
  e<NN>_mapa.bin):
    cabecera 32 bytes: "BT3A", u32 versión (1), u32 árboles, u32 lotes, u32 entrada de la silueta en el BT3T, u32 especies (la vista
                       desde arriba de cada silueta es su entrada + esto; 0 = no hay), 2 x u32 0
    árbol    48 bytes: f32 x, y, z del pie (eje del tronco, unidades del port), f32 ancho y alto de la silueta (m),
                       u32 color ABGR de la silueta (el medio de sus vértices, 128 = 1.0), u32 primer lote, u16 lotes,
                       u16 especie (su silueta es la entrada de la cabecera + especie), f32 x, y, z, radio (esfera del
                       árbol de verdad).
    lote     40 bytes, vértices e índices: como en e<NN>_mapa.bin (el árbol de verdad, con la copa aclarada, lotes por
                       (grupo, cuadrado de SUB0, textura)).
"""
import math, os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
import export_psp_cielo as ec  # noqa: E402
import mipmaps_psp  # noqa: E402
import arboles_mapa  # noqa: E402
import numpy as np  # noqa: E402
import limites_psp as L  # noqa: E402
import objetos_mapa as om  # noqa: E402
import arboles_auto  # noqa: E402
import tapas_mapa  # noqa: E402

u32, u16, a16 = ec.u32, ec.u16, ec.a16
GRUPOS = (2, 3, 4, 5)  # STGM_GRP_MAIN y los tres mezclados
# en unidades del juego (x 0.1 = metros del port)
L2 = 320.0             # 32 m
RC = 800.0             # 80 m: radio por el que se supone la cámara (el combate del port llega a 55 m)
TESELA = 320.0         # 32 m: el lado de las teselas (un solo nivel, el LOD 0)
CULL_LADOS = tuple(int(x) for x in os.environ.get("CULL_LADOS", "16,4").split(","))  # teselas por lado de cada nivel de
                       # grupos de descarte, de fuera adentro: 512 m con grupos de 128 m dentro (e14 en PPSSPP: recorrido 1423 µs sin
                       # grupos, 910 con 128 m, 793 con 256 m, 884 con 256 + 64 m, 685 con 512 + 128 m). Cada nodo
                       # tiene como mucho 16 hijas (la pila del recorrido de escenario.rs es de 160)
# `prueba` de un grupo: tan grande que escenario.rs nunca lo dibuja "tal cual" (no tiene lotes) y siempre baja a sus
# teselas (K_LADO x prueba + C_LADO + r al cuadrado no lo pasa ninguna distancia)
PRUEBA_GRUPO = 1.0e6
R_MEZCLA = 80.0        # m: capas mezcladas con el vértice más cercano al centro a más de esto, fuera (de 23 821
                       # triángulos del juego quedan 20 051; el combate del port llega a 55 m del centro)
SUB0 = 320.0           # 32 m: un lote por (grupo, textura) en cada tesela del LOD0 (antes 8 m: 5 371 lotes de ~8
                       # triángulos; cada dibujo tiene un coste fijo en el GE, MAPA.md)
# en metros (escenario.rs: K_LADO, C_LADO)
RC_M = 80.0
K_LADO = 2.0
C_LADO = 1.0


def f32(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def lim2(a, b):
    ra = math.sqrt(a[0] * a[0] + a[2] * a[2])
    rb = math.sqrt(b[0] * b[0] + b[2] * b[2])
    return max(L2, (min(ra, rb) - RC) / 3.5)


def subdividir(tri, lim, out):
    """Parte el lado que más se pasa de su límite (el mayor cociente largo / límite) por el punto medio, hasta que
    ninguno se pase. Vértices de 9 valores (x, y, z del juego, r, g, b, a, s, t): todo se interpola lineal."""
    peor, qmax = -1, 1.0
    for i in range(3):
        a, b = tri[i], tri[(i + 1) % 3]
        dx, dy, dz = a[0] - b[0], a[1] - b[1], a[2] - b[2]
        q = math.sqrt(dx * dx + dy * dy + dz * dz) / lim(a, b)
        if q > qmax:
            peor, qmax = i, q
    if peor < 0:
        out.append(tri)
        return
    a, b, c = tri[peor], tri[(peor + 1) % 3], tri[(peor + 2) % 3]
    m = [(a[j] + b[j]) * 0.5 for j in range(9)]
    subdividir([a, m, c], lim, out)
    subdividir([m, b, c], lim, out)


def empaquetar(ix, bits):
    flat = np.asarray(ix).reshape(-1).astype(np.uint8)
    return flat.tobytes() if bits == 8 else (flat[0::2] | flat[1::2] << 4).tobytes()


def paquete(imagenes):
    """BT3T versión 2 (con mipmaps) de [(índices, bits, paleta RGBA)]; desplazamientos desde el inicio del paquete."""
    base = 16 + len(imagenes) * 16
    entradas, datos, tabla_mips = [], bytearray(), b""
    for idx, bits, pal in imagenes:
        hh, ww = idx.shape
        pix_off = base + len(datos)
        datos += a16(empaquetar(idx, bits))
        pal_off = base + len(datos)
        datos += a16(pal)
        entradas.append(struct.pack("<HHBBHII", ww, hh, bits, 0, len(pal) // 4, pix_off, pal_off))
        offs = []
        for nivel in mipmaps_psp.mipmaps(idx, bits, pal):
            offs.append(base + len(datos))
            datos += a16(empaquetar(nivel, bits))
        tabla_mips += struct.pack("<8I", len(offs), *(offs + [0] * (7 - len(offs))))
    tabla_off = base + len(datos)  # datos está alineado a 16
    return (b"BT3T" + struct.pack("<III", 2, len(imagenes), tabla_off) + b"".join(entradas) + bytes(datos)
            + tabla_mips)


def paquetes(imagenes):
    """Los paquetes del terreno: texpack.rs no carga más de L.MAX_TEX_PAQUETE (64) texturas por paquete, así que
    las de más van a un segundo paquete (e<NN>_mapa_tex2.bin); la entrada global i es la i % 64 del paquete i // 64
    (escenario.rs, igual). Hasta 64: un solo paquete, el mismo de antes."""
    m = L.MAX_TEX_PAQUETE
    return [paquete(imagenes[k:k + m]) for k in range(0, max(len(imagenes), 1), m)]


def vertice(v):
    """24 bytes del GE (ver la cabecera)"""
    x, y, z, r, g, b, al, s, t = v
    # acotado a 0..255 por los dos lados: la simplificación (simplificar_mapa) puede dejar un color por debajo de 0
    rgb = [max(0, min(255, int(math.floor(ch + 0.5)))) for ch in (r, g, b)]
    aa = max(0, min(255, int(math.floor(al * 255.0 / 128.0 + 0.5))))
    col = rgb[0] | (rgb[1] << 8) | (rgb[2] << 16) | (aa << 24)
    return struct.pack("<ffIfff", s, t, col, x * 0.1, -y * 0.1, -z * 0.1)


def animaciones(m):
    """[(textura, en bucle, pasos por cuadro, [texturas])] de los materiales del grupo 2 con animación de textura:
    StgMTexAnim (include/battle/stg_b.h StgTimer, es el mismo registro): u16 flags (bit 0: en bucle; si no, de ida y
    vuelta), u16 cuadros, u32 tabla de u32 (en palabras desde el modelo), f32 tiempo, f32 periodo. BtlStage_UpdateTimers
    (src/battle/stg_b.c) suma 0.13333333 en cada actualización de 30 Hz y cambia de cuadro al pasar del periodo."""
    G = u32(m, 0x1C) * 4 + 2 * 8
    out = []
    for k in range(u16(m, G + 2)):
        M = u32(m, G + 4) * 4 + k * 16
        an = u32(m, M + 8) * 4
        if an == 0:
            continue
        fl, n, tab, _, periodo = struct.unpack_from("<2HI2f", m, an)
        t, pasos = 0.0, 0
        while not periodo < t:
            t, pasos = f32(t + 0.13333333), pasos + 1
        out.append((u16(m, M), fl & 1, pasos, list(struct.unpack_from("<%dI" % n, m, tab * 4))))
    return out


def agrupar(piezas, lado_tesela):
    """{(z, x) del cuadrado del centro: [(g, t, tri)]}"""
    out = {}
    for g, t, tr in piezas:
        cx = (tr[0][0] + tr[1][0] + tr[2][0]) / 3.0
        cz = (tr[0][2] + tr[1][2] + tr[2][2]) / 3.0
        clave = (int(math.floor(cz / lado_tesela)), int(math.floor(cx / lado_tesela)))
        out.setdefault(clave, []).append((g, t, tr))
    return out


def esfera(pts):
    """Centro (punto medio de la caja, en f32) y radio (+ 0.01, en f32) de unos puntos f32."""
    lo = [min(p[a] for p in pts) for a in range(3)]
    hi = [max(p[a] for p in pts) for a in range(3)]
    cen = [f32((lo[a] + hi[a]) * 0.5) for a in range(3)]
    r = 0.0
    for p in pts:
        dx, dy, dz = p[0] - cen[0], p[1] - cen[1], p[2] - cen[2]
        r = max(r, math.sqrt(dx * dx + dy * dy + dz * dz))
    return cen, f32(r + 0.01)


def tesela(piezas, nivel, entrada):
    """Lotes (por grupo, cuadrado de SUB0 en el LOD0, textura), esfera y lado más largo de una tesela."""
    bolsas = {}
    for g, t, tr in piezas:
        sz = sx = 0
        if nivel == 0:
            cx = (tr[0][0] + tr[1][0] + tr[2][0]) / 3.0
            cz = (tr[0][2] + tr[1][2] + tr[2][2]) / 3.0
            sz, sx = int(math.floor(cz / SUB0)), int(math.floor(cx / SUB0))
        bolsas.setdefault((g, sz, sx, t), []).append(tr)
    lotes, pts, lado_t = [], [], 0.0
    for clave in sorted(bolsas):
        g, t = clave[0], clave[3]
        vbytes, mapa, idx = [], {}, []
        lado_lote = 0.0
        for tr in bolsas[clave]:
            bs = [vertice(v) for v in tr]
            for b in bs:
                n = mapa.get(b)
                if n is None:
                    n = len(vbytes)
                    mapa[b] = n
                    vbytes.append(b)
                idx.append(n)
            ps = [struct.unpack_from("<3f", b, 12) for b in bs]
            for a in range(3):
                p, q = ps[a], ps[(a + 1) % 3]
                dx, dy, dz = p[0] - q[0], p[1] - q[1], p[2] - q[2]
                lado = math.sqrt(dx * dx + dy * dy + dz * dz)
                if lado > lado_lote:
                    lado_lote = lado
        if len(vbytes) > 65535:
            raise SystemExit("lote con %d vértices: no cabe en índices de 16 bits" % len(vbytes))
        pts_lote = [struct.unpack_from("<3f", b, 12) for b in vbytes]
        pts += pts_lote
        lado_t = max(lado_t, lado_lote)
        lotes.append((g, entrada[t], vbytes, idx, f32(lado_lote), esfera(pts_lote)))
    cen, r = esfera(pts)
    todas = all(segura(tr) for _, _, tr in piezas)
    return {"nivel": nivel, "piezas": piezas, "lotes": lotes, "c": cen, "r": r, "lado": f32(lado_t),
            "prueba": 0.0 if todas else f32(lado_t), "error": 0.0, "hijas": []}


def agrupacion(hijas):
    """Nodo de descarte (no es del juego ni un nivel de detalle): sin lotes, con la esfera que contiene las de sus
    teselas. escenario.rs lo prueba contra la vista y, si se ve, siempre baja a sus hijas (PRUEBA_GRUPO)."""
    lo = [min(h["c"][a] - h["r"] for h in hijas) for a in range(3)]
    hi = [max(h["c"][a] + h["r"] for h in hijas) for a in range(3)]
    cen = [f32((lo[a] + hi[a]) * 0.5) for a in range(3)]
    r = 0.0
    for h in hijas:
        d = math.sqrt(sum((h["c"][a] - cen[a]) ** 2 for a in range(3)))
        r = max(r, d + h["r"])
    return {"nivel": 0, "piezas": [], "lotes": [], "c": cen, "r": f32(r + 0.01),
            "lado": f32(max(h["lado"] for h in hijas)), "prueba": f32(PRUEBA_GRUPO), "error": 0.0, "hijas": hijas}


def segura(tr):
    """¿Lo dibuja bien el GE esté donde esté la cámara (a menos de RC_M del centro en horizontal, a cualquier
    altura)? Todo punto del trozo está a más de rho_min - lado del centro, así que la cámara está a más de
    rho_min - lado - RC_M; hace falta que eso pase de K x lado + C."""
    lado, rmin = 0.0, None
    for i in range(3):
        a, b = tr[i], tr[(i + 1) % 3]
        dx, dy, dz = a[0] - b[0], a[1] - b[1], a[2] - b[2]
        lado = max(lado, math.sqrt(dx * dx + dy * dy + dz * dz))
        r = math.sqrt(a[0] * a[0] + a[2] * a[2])
        rmin = r if rmin is None else min(rmin, r)
    lado *= 0.1
    return rmin * 0.1 - lado - RC_M > K_LADO * lado + C_LADO


def main():
    afs, salida = sys.argv[1], sys.argv[2]
    esc = int(sys.argv[3], 0) if len(sys.argv) > 3 else 0
    d = read_id(afs, 0x171 + esc)
    mb = u32(d, 4) & ~3
    m = d[mb:]
    texfile = u32(m, 0x54) * 4
    grp = u32(m, 0x1C) * 4
    tex_cielo = set()
    G0 = grp
    for k in range(u16(m, G0 + 2)):
        tex_cielo.add(u16(m, u32(m, G0 + 4) * 4 + k * 16))
    # triángulos del juego; los de los objetos rompibles, aparte: {(objeto, rota): [(g, t, tri)]}
    juego, sueltos = [], {}
    objs = om.leer(d, m)
    dueno = om.duenos(objs)
    for g in GRUPOS:
        G = grp + g * 8
        nm, at = u16(m, G + 2), u32(m, G + 4) * 4
        for k in range(nm):
            M = at + k * 16
            t, nmallas, mallas = u16(m, M), u16(m, M + 2), u32(m, M + 4) * 4
            if g == 2 and t in tex_cielo:
                continue  # la franja baja de la cúpula: va con el cielo
            for j in range(nmallas):
                if m[mallas + j * 16 + 3] != 0:
                    continue  # StgModel_Draw solo dibuja las mallas del programa 0 (mesh.prog)
                c0 = u32(m, mallas + j * 16 + 8) * 4
                de = dueno.get(mallas + j * 16)
                destino = juego if de is None else sueltos.setdefault(de, [])
                for prim, vs in ec.lotes_de_cadena(m, c0):
                    for i0, i1, i2 in ec.triangulos(prim, len(vs)):
                        if i0 in (i1, i2) or i1 == i2:
                            continue
                        tri = [ec.vert(vs[i0]), ec.vert(vs[i1]), ec.vert(vs[i2])]
                        if tri[0][0:3] == tri[1][0:3] or tri[0][0:3] == tri[2][0:3] or tri[1][0:3] == tri[2][0:3]:
                            continue
                        if g != 2 and min(math.sqrt(v[0] * v[0] + v[2] * v[2]) for v in tri) * 0.1 > R_MEZCLA:
                            continue
                        destino.append((g, t, tri))
    ntri = len(juego)
    completo = list(juego)  # con los árboles: para buscar los agujeros del suelo
    # los árboles, aparte (arboles_mapa.py); el resto, partido al LOD2
    arboles = []
    if esc in arboles_mapa.TEXTURAS:
        juego, arboles = arboles_mapa.separar(juego, *arboles_mapa.TEXTURAS[esc])
        especies = [0] * len(arboles)
    else:
        tx = {}
        for t in sorted({t for g, t, _ in juego if g == 2}):
            w, h, bits, idx, pal = ec.textura(m, texfile, t)
            tx[t] = (w, h, np.asarray(idx, dtype=np.int64), pal)
        juego, arboles, especies = arboles_auto.separar(juego, arboles_auto.recortadas(tx))
    piezas2 = []
    for g, t, tri in juego:
        trozos = []
        subdividir(tri, lim2, trozos)
        for tr in trozos:
            piezas2.append((g, t, tr))
    partes = {}
    sueltos = {k: v for k, v in sueltos.items() if v}  # vacías: solo tenían capas mezcladas lejanas
    for k in sueltos:
        partes[k] = []
        for g, t, tri in sueltos[k]:
            trozos = []
            subdividir(tri, lim2, trozos)
            partes[k] += [(g, t, tr) for tr in trozos]
    texs = sorted({t for _, t, _ in piezas2} | {t for a in arboles for _, t, _ in a["piezas"]}
                  | {t for k in sueltos for _, t, _ in sueltos[k]} | om.texturas_trozos(m, objs))
    # los cuadros de las texturas que cambian solas (público del torneo, reloj de arena) van detrás
    anims = [a for a in animaciones(m) if a[0] in texs]
    for a in anims:
        texs += [t for t in a[3] if t not in texs]
    entrada = {t: i for i, t in enumerate(texs)}
    # texturas
    imagenes = []
    for t in texs:
        w, h, bits, idx, pal = ec.textura(m, texfile, t)
        if w > 512:
            raise SystemExit("textura %d de %d de ancho: la PSP admite 512" % (t, w))
        imagenes.append((idx, bits, pal))
    primera_silueta = len(imagenes)
    if arboles and esc in arboles_mapa.TEXTURAS:
        # la silueta de los árboles
        tx = {}
        for t in arboles_mapa.TEXTURAS[esc]:
            w, h, bits, idx, pal = ec.textura(m, texfile, t)
            tx[t] = (w, h, [[int(x) for x in fila] for fila in idx], pal)
        ref = arboles_mapa.referencia(arboles)
        idx, pal = arboles_mapa.silueta(arboles[ref], arboles_mapa.medidas(arboles[ref]), tx)
        imagenes.append((np.array(idx, dtype=np.uint8), 8, pal))
    elif arboles:
        # una silueta por especie: la del árbol más cercano al centro, con 16 colores
        for k in range(max(especies) + 1):
            suyos = [a for a, e in zip(arboles, especies) if e == k]
            a = suyos[arboles_mapa.referencia(suyos)]
            imagenes.append(om.silueta16(a, arboles_mapa.medidas(a), tx))
    if arboles:
        # y detrás, en el mismo orden, la vista desde arriba de cada una
        npx = {t: (w, h, np.asarray(ix, dtype=np.int64), pal) for t, (w, h, ix, pal) in tx.items()}
        for k in range(max(especies) + 1):
            suyos = [a for a, e in zip(arboles, especies) if e == k]
            a = suyos[arboles_mapa.referencia(suyos)]
            imagenes.append(om.silueta16(a, arboles_mapa.medidas(a), npx, cabeceo=om.CABECEO))
    # los impostores de los objetos rompibles, detrás
    impostores, tex_np = {}, {}
    primero_obj = len(imagenes)
    for t in sorted({t for (_, rota), ps in sueltos.items() if rota == 0 for _, t, _ in ps}):
        w, h, bits, idx, pal = ec.textura(m, texfile, t)
        tex_np[t] = (w, h, np.asarray(idx, dtype=np.int64), np.frombuffer(pal, dtype=np.uint8).reshape(-1, 4))
    # los que más triángulos ahorran primero, si no caben todos
    for ob in sorted((o for o, rota in sueltos if rota == 0), key=lambda o: (-len(sueltos[(o, 0)]), o)):
        if len(imagenes) >= 2 * L.MAX_TEX_PAQUETE:
            break
        im = om.impostor(sueltos[(ob, 0)], tex_np)
        if im is None:
            continue
        # el mismo objeto repetido por el mapa comparte imagen
        igual = next((e for e, (i2, _, p2) in enumerate(imagenes[primero_obj:], primero_obj)
                      if p2 == im[0][2] and i2.shape == im[0][0].shape and (i2 == im[0][0]).all()), None)
        if igual is None:
            igual = len(imagenes)
            imagenes.append(im[0])
        impostores[ob] = (igual,) + im[1:]
    tex_bins = paquetes(imagenes)
    if len(tex_bins) > 2:
        raise SystemExit("%d texturas: el port carga 2 paquetes de %d" % (len(imagenes), L.MAX_TEX_PAQUETE))
    # un solo nivel (pedido del usuario, 18-12-2026): el LOD 0 cubre todo el escenario, teselas de 32 m con los trozos
    # sin simplificar; no hay LOD 1. Sin simplificar: el colapso de media arista
    # conserva las s, t del vértice que queda y deforma la textura (fotos en la PSP)
    g0 = agrupar(piezas2, TESELA)
    hojas = {k: tesela(g0[k], 0, entrada) for k in sorted(g0)}
    # grupos de descarte sin geometría (CULL_LADOS), solo para descartar de golpe lo que queda fuera de la vista (no
    # son un nivel de detalle: el port siempre baja a sus hijas, ver agrupacion). Se arman de dentro afuera; las claves
    # siguen en teselas (la esquina del grupo)
    nodos = dict(hojas)
    for lado in reversed(CULL_LADOS):
        por = {}
        for (kz, kx), t in sorted(nodos.items()):
            por.setdefault((kz // lado * lado, kx // lado * lado), []).append(t)
        nodos = {k: agrupacion(por[k]) for k in sorted(por)}
    grupos = [nodos[k] for k in sorted(nodos)]
    # por niveles: las hijas de cada nodo seguidas y siempre después de él (escenario.rs lo comprueba)
    teselas, nivel = [], grupos
    while nivel:
        teselas += nivel
        nivel = [h for n in nivel for h in n["hijas"]]
    ngrupos = len(teselas) - len(hojas)
    if max(len(t["hijas"]) for t in teselas) > 16:
        raise SystemExit("un grupo con más de 16 hijas: la pila del recorrido de escenario.rs es de 160")
    if len(teselas) > L.MAX_TESELAS_MAPA:
        raise SystemExit("%d teselas: escenario.rs admite %d (MAX_TESELAS)" % (len(teselas), L.MAX_TESELAS_MAPA))
    num = {id(t): i for i, t in enumerate(teselas)}
    # tablas
    lotes = []
    tab_t = b""
    for t in teselas:
        hijo0 = num[id(t["hijas"][0])] if t["hijas"] else 0
        nop = sum(1 for lo in t["lotes"] if lo[0] == 2)
        tab_t += struct.pack("<5fIHHIHHffI", t["c"][0], t["c"][1], t["c"][2], t["r"], t["lado"], hijo0,
                             len(t["hijas"]), len(t["lotes"]), len(lotes), nop, t["nivel"], t["prueba"], t["error"], 0)
        lotes += t["lotes"]
    if len(teselas) > 65535:
        raise SystemExit("demasiadas teselas")
    claves = len({(lo[0], lo[1]) for lo in lotes})
    if claves > L.MAX_CLAVES:
        raise SystemExit("%d claves (grupo, textura): escenario.rs carga %d" % (claves, L.MAX_CLAVES))
    off = (32 + len(tab_t) + len(lotes) * 40 + 15) // 16 * 16  # el cuerpo empieza alineado a 16
    tab_l, cuerpo = b"", bytearray()
    ntri_sal = sum(len(lo[3]) // 3 for lo in lotes)
    for g, e, vbytes, idx, lado_lote, (cen, r) in lotes:
        ov = off + len(cuerpo)
        cuerpo += a16(b"".join(vbytes))
        oi = off + len(cuerpo)
        cuerpo += a16(struct.pack("<%dH" % len(idx), *idx))
        tab_l += struct.pack("<BBHIIIIf4f", g, e, 0, len(vbytes), ov, len(idx), oi, lado_lote, cen[0], cen[1], cen[2], r)
    mapa_bin = (b"BT3M" + struct.pack("<7I", 3, len(teselas), len(lotes), len(grupos), len(hojas),
                                      0, 0) + tab_t + tab_l)
    mapa_bin += bytes(off - len(mapa_bin)) + bytes(cuerpo)
    # árboles: el de verdad (copa aclarada) y la silueta
    arb_bin = b""
    ntri_arb = 0
    if arboles:
        tab_a, lotes_a = b"", []
        ref = arboles_mapa.referencia(arboles)
        med_ref = arboles_mapa.medidas(arboles[ref])
        for a, especie in zip(arboles, especies):
            med = arboles_mapa.medidas(a)
            de_verdad = arboles_mapa.aclarar(a, arboles_mapa.TEXTURAS[esc][0]) if esc in arboles_mapa.TEXTURAS else a["piezas"]
            te = tesela(de_verdad, 0, entrada)
            r_, g_, b_ = med["color"]
            tab_a += struct.pack("<5fIIHH4f", f32(med["x"] * 0.1), f32(-med["suelo"] * 0.1), f32(-med["z"] * 0.1),
                                 f32(med["radio"] * 0.2), f32(med["alto"] * 0.1),
                                 r_ | (g_ << 8) | (b_ << 16) | (255 << 24), len(lotes_a), len(te["lotes"]), especie,
                                 te["c"][0], te["c"][1], te["c"][2], te["r"])
            lotes_a += te["lotes"]
            ntri_arb += sum(len(lo[3]) // 3 for lo in te["lotes"])
        off_a = (32 + len(tab_a) + len(lotes_a) * 40 + 15) // 16 * 16
        tab_la, cuerpo_a = b"", bytearray()
        for g, e, vbytes, idx, lado_lote, (cen, r) in lotes_a:
            ov = off_a + len(cuerpo_a)
            cuerpo_a += a16(b"".join(vbytes))
            oi = off_a + len(cuerpo_a)
            cuerpo_a += a16(struct.pack("<%dH" % len(idx), *idx))
            tab_la += struct.pack("<BBHIIIIf4f", g, e, 0, len(vbytes), ov, len(idx), oi, lado_lote, cen[0], cen[1], cen[2],
                                  r)
        arb_bin = (b"BT3A" + struct.pack("<7I", 1, len(arboles), len(lotes_a), primera_silueta, max(especies) + 1, 0, 0) + tab_a + tab_la)
        arb_bin += bytes(off_a - len(arb_bin)) + bytes(cuerpo_a)
    os.makedirs(salida, exist_ok=True)
    salidas = [("e%02d_mapa.bin" % esc, mapa_bin), ("e%02d_mapa_tex.bin" % esc, tex_bins[0])]
    tex2 = os.path.join(salida, "e%02d_mapa_tex2.bin" % esc)
    if len(tex_bins) > 1:
        salidas.append(("e%02d_mapa_tex2.bin" % esc, tex_bins[1]))
    elif os.path.exists(tex2):
        os.remove(tex2)  # de una exportación anterior: el port lo cargaría
    if arboles:
        salidas.append(("e%02d_arboles.bin" % esc, arb_bin))
    if objs:
        # el suelo que falta bajo los objetos que pueden verse como impostor
        tapas = {}
        for o, ps in tapas_mapa.tapas(completo, {o: sueltos[(o, 0)] for o in impostores},
                                         {o: sueltos.get((o, 1)) for o in impostores}).items():
            tapas[o] = []
            for g, t, tri in ps:
                trozos = []
                subdividir(tri, lim2, trozos)
                tapas[o] += [(g, t, tr) for tr in trozos]
        print("tapas del suelo: %d objetos, %d triángulos" % (len(tapas), sum(len(p) for p in tapas.values())))
        salidas.append(("e%02d_obj.bin" % esc, om.geometria(partes, tesela, entrada, impostores, len(objs), tapas)))
        salidas.append(("e%02d_esc.bin" % esc, om.escombros(m, objs, entrada)))
        print("objetos rompibles: %d; triángulos del juego: %d enteros, %d rotos; %d trozos; %d impostores" % (
            len(objs), sum(len(p) for (_, r), p in sueltos.items() if r == 0),
            sum(len(p) for (_, r), p in sueltos.items() if r), sum(len(o["trozos"]) for o in objs), len(impostores)))
    if anims:
        # e<NN>_anim.bin "BT3N" v1: u32 1, u32 n, u32 0, n x { u8 entrada, u8 en bucle, u8 pasos (30 Hz) por cuadro,
        # u8 cuadros, u8 entradas[12] } (escenario.rs)
        b = struct.pack("<4s3I", b"BT3N", 1, len(anims), 0)
        for t, bucle, pasos, cuadros in anims:
            b += struct.pack("<4B12s", entrada[t], bucle, pasos, len(cuadros), bytes(entrada[c] for c in cuadros))
        salidas.append(("e%02d_anim.bin" % esc, b))
    for nombre, b in salidas:
        with open(os.path.join(salida, nombre), "wb") as f:
            f.write(b)
        print("%s: %d bytes" % (nombre, len(b)))
    print("triangulos del juego: %d; LOD0 %d (sin simplificar, sin LOD1); teselas %d (+ %d grupos de descarte); %d lotes; %d texturas"
          % (ntri, ntri_sal, len(hojas), ngrupos, len(lotes), len(texs)))
    if arboles:
        print("árboles: %d (%d triángulos del juego); el de verdad: %d triángulos de media"
              % (len(arboles), sum(len(a["piezas"]) for a in arboles), ntri_arb // len(arboles)))


if __name__ == "__main__":
    main()
