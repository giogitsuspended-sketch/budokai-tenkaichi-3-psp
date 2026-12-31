#!/usr/bin/env python3
"""Exporta el cielo de un escenario (cúpula y fondo lejano) para el programa de PSP.

    python3 export_psp_cielo.py <PZS3US1.AFS original> <carpeta salida> [escenario (0 = Yermo, mediodía)]

Fuente: el archivo del escenario, id de juego 0x171 + escenario (entrada 0x170 + escenario del AFS; el 0 es
"Wasteland - Noon", el Yermo a mediodía: kStageNames de port/vita/vita_namefont.c). Es un contenedor (palabra 0 =
miembros, después el desplazamiento de cada uno); el miembro 0 es el modelo (BtlStage), cuyos punteros son
desplazamientos EN PALABRAS desde su base (BtlStage_Relocate, src/sys/gfxm_e_d.c):
- +0x1C: los 7 grupos de dibujo (include/battle/stgm_a.h), 8 bytes: u16 grupo, u16 materiales, u32 materiales.
  Material, 16 bytes: u16 textura, u16 mallas, u32 mallas. Malla, 16 bytes: +8 su cadena DMA.
- +0x54: el archivo de texturas (el mismo formato que los menús: bt3tex.py).
StgModel_Draw (src/battle/stgm_a.c) dibuja primero el grupo 0 (la cúpula del cielo) SIN escribir profundidad
(Dma_AddZbuf(0xE0, 1)), después el grupo 1 (fondo lejano: montañas) con profundidad, y luego el escenario (grupo 2:
uno de sus materiales usa la textura del cielo, la franja baja de la cúpula). Todo con la misma matriz de la vista:
el cielo está quieto en el mundo, no sigue a la cámara.
Estado de dibujo (StgModel_SetDrawEnv): ALPHA_1 0x44 = mezcla normal por alfa, TEST_1 0x5001B = alfa >= 1, TEX1 0x60
= filtro bilineal, CLAMP 0 = textura repetida. El tag GIF de cada lote: PRIM 0x5C = tira, Gouraud, textura, mezcla.

Cada cadena (programa 4 de VU1, src/vu1/prog4.vsm) son lotes: UNPACK V4-32 de 3 quadwords (A+D, TEX0, tag GIF con
NLOOP = vértices) y UNPACK de 3 quadwords por vértice: posición xyzw, color rgba (128 = 1.0), s t q.

Salida:
- e<NN>_cielo_tex.bin: paquete BT3T (formato en export_psp_interfaz.py). La PSP no admite texturas de más de 512
  de lado: la textura del cielo (1024 x 256 en el escenario 0) se parte en dos mitades de 512 (entradas 0 y 1; la 1
  sin paleta: se dibuja con la de la 0). Después la textura del fondo lejano (grupo 1), si la hay, y la de la capa de
  nubes, si la hay.
- e<NN>_cielo.bin ("BT3C", little endian):
    cabecera 16 bytes: "BT3C", u32 versión (3: triángulos subdivididos para el GE, ver subdividir), u32 lotes, u32 desplazamiento de los parámetros de las nubes (0 = sin
                       nubes): 4 x s32 tal cual en el juego (tamaño, sin uso, velocidad, ángulo; ver capa_nubes)
    lote     16 bytes: u8 grupo (0 cúpula, 1 fondo, 2 franja; 3 = capa de nubes que se desplaza, EftStageScroll: sus
                       u, v sin escalar y su color truncado como EftMesh_SendTri), u8 entrada del BT3T, u16 0,
                       u32 vértices (lista de triángulos: múltiplo de 3), u32 desplazamiento, u32 0
    vértice  24 bytes, en el orden del GE (TEXTURE_32BITF | COLOR_8888 | VERTEX_32BITF):
                       f32 u, f32 v (0..1 = la imagen entera de su entrada, repetida), u32 color ABGR,
                       f32 x, y, z en unidades del port (juego x 0.1, con y y z cambiadas de signo: Y arriba)
  Las tiras pasan a listas (sin los triángulos degenerados de unión). Los triángulos de la textura partida se cortan
  por las rectas s = k/2 (en unidades de la textura entera, que se repite) y cada trozo va a su mitad: el corte es
  exacto (s varía linealmente en el triángulo). Color: el PS2 multiplica textura x color / 128 y la PSP x color / 255:
  se guarda min(255, c x 255 / 128) redondeado.
"""
import math, os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
import bt3tex  # noqa: E402

ESCALA = 0.1  # mundo del port = juego x 0.1 (Logic/src/camara/camara_juego.rs)
u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]
u16 = lambda d, o: struct.unpack_from("<H", d, o)[0]


def a16(b):
    return b + b"\0" * (-len(b) % 16)


def lotes_de_cadena(m, c0):
    """Lotes (prim, vértices [(x, y, z, w, r, g, b, a, s, t)]) de la cadena DMA en m[c0]: etiquetas cnt (id 1) con
    sus datos, hasta ret (6) / end (7); en los datos, los códigos VIF (UNPACK V4-32 = 0x6C)."""
    out, o, cab = [], c0, None
    while True:
        tag = u32(m, o)
        qwc, tid = tag & 0xFFFF, (tag >> 28) & 7
        p, fin = o + 8, o + 16 + qwc * 16
        while p < fin:
            code = u32(m, p)
            cmd, num, imm = (code >> 24) & 0x7F, (code >> 16) & 0xFF, code & 0xFFFF
            if cmd & 0x60 == 0x60:
                vn, vl = (cmd >> 2) & 3, cmd & 3
                n = num or 256
                tam = ((32 >> vl) * (vn + 1) * n + 31) // 32 * 4
                if cmd != 0x6C:
                    raise SystemExit("UNPACK 0x%X en 0x%X: no es V4-32" % (cmd, p))
                dat = p + 4
                if n == 3 and (imm & 0x3FF) == 0:
                    cab = dat                                    # A+D, TEX0, tag GIF
                elif (imm & 0x3FF) == 3 and cab is not None:
                    nloop = u32(m, cab + 32) & 0x7FFF
                    prim = (u32(m, cab + 36) >> 15) & 7
                    if nloop * 3 != n:
                        raise SystemExit("lote en 0x%X: NLOOP %d y %d quadwords" % (dat, nloop, n))
                    vs = [struct.unpack_from("<4f4f2f", m, dat + i * 48) for i in range(nloop)]
                    out.append((prim, vs))
                    cab = None
                p += 4 + tam
            elif cmd in (0x50, 0x51):
                p += 4 + (imm or 65536) * 16
            elif cmd == 0x20:
                p += 8
            elif cmd in (0x30, 0x31):
                p += 20
            else:
                p += 4
        o = fin
        if tid != 1:
            return out


def triangulos(prim, n):
    if prim == 3:
        return [(i, i + 1, i + 2) for i in range(0, n - 2, 3)]
    if prim == 4:
        return [(i, i + 1, i + 2) if i % 2 == 0 else (i + 1, i, i + 2) for i in range(n - 2)]
    if prim == 5:
        return [(0, i, i + 1) for i in range(1, n - 1)]
    raise SystemExit("primitiva %d no esperada" % prim)


def vert(v):
    """(x, y, z, r, g, b, a, s, t) del juego, w dividida"""
    x, y, z, w = v[0:4]
    if w not in (0.0, 1.0):
        x, y, z = x / w, y / w, z / w
    return [x, y, z, v[4], v[5], v[6], v[7], v[8], v[9]]


def cortar(poli, k):
    """parte un polígono (lista de vértices de 9 valores) por la recta s = k: (lado s < k, lado s >= k)"""
    a, b = [], []
    for i in range(len(poli)):
        p, q = poli[i], poli[(i + 1) % len(poli)]
        dp, dq = p[7] - k, q[7] - k
        (a if dp < 0 else b).append(p)
        if (dp < 0) != (dq < 0):
            t = dp / (dp - dq)
            m = [p[j] + (q[j] - p[j]) * t for j in range(9)]
            m[7] = k
            a.append(m)
            b.append(list(m))
    return a, b


# Subdivisión para el GE (no es del juego: la PSP descarta entero un triángulo con un vértice fuera de su banda de
# guarda o detrás del plano cercano). Ningún lado ve más de 20 grados desde el origen del escenario (el centro de la
# cúpula): un triángulo que toca la pantalla (media apertura horizontal ~43 grados) tiene todos sus vértices a menos de
# ~63 grados del eje de la vista, dentro de la banda de guarda (4 pantallas: ~75 grados), y los que cruzan el plano
# cercano (a 90 grados) quedan fuera de la pantalla. COS_MAX = cos(20 grados), escrito igual en BT3Extractor.cs.
COS_MAX = 0.9396926207859084


def subdividir(tri, out):
    """Parte el triángulo (3 vértices: posición en [0:3], el resto se interpola) por el punto medio de su lado de mayor
    ángulo mientras alguno pase de 20 grados; añade los trozos a out. La decisión depende solo del lado (sus dos
    vértices) y el punto medio es simétrico, así que dos triángulos vecinos parten su lado común igual: sin grietas.
    Todo se interpola lineal (u, v, color): la imagen no cambia."""
    peor, cmin = -1, COS_MAX
    for i in range(3):
        a, b = tri[i], tri[(i + 1) % 3]
        la = a[0] * a[0] + a[1] * a[1] + a[2] * a[2]
        lb = b[0] * b[0] + b[1] * b[1] + b[2] * b[2]
        if la == 0.0 or lb == 0.0:
            continue
        c = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]) / math.sqrt(la * lb)
        if c < cmin:
            peor, cmin = i, c
    if peor < 0:
        out.append(tri)
        return
    a, b, c = tri[peor], tri[(peor + 1) % 3], tri[(peor + 2) % 3]
    m = [(a[j] + b[j]) * 0.5 for j in range(len(a))]
    subdividir([a, m, c], out)
    subdividir([m, b, c], out)


def subdividido(tri):
    out = []
    subdividir(tri, out)
    return [v for t in out for v in t]


def a_psp(v, u_tex, v_tex):
    x, y, z, r, g, b, al = v[0:7]
    c = [min(255, int(math.floor(ch * 255.0 / 128.0 + 0.5))) for ch in (r, g, b, al)]
    col = c[0] | (c[1] << 8) | (c[2] << 16) | (c[3] << 24)
    return struct.pack("<ffIfff", u_tex, v_tex, col, x * ESCALA, -y * ESCALA, -z * ESCALA)


def textura(model, texfile, i):
    """(ancho, alto, índices [filas], paleta RGBA 0..255) de la textura i del archivo de texturas. En el escenario,
    la tabla (+4 del archivo de texturas) y los píxeles y paletas de cada entrada son desplazamientos en palabras desde
    la base del MODELO (Res_RelocateOffsets), no desde el archivo de texturas: se lee con bt3tex sobre el modelo y la
    tabla donde está (como port/psp/tools/stage_textures.py)."""
    tabla = u32(model, texfile + 4) * 4
    orig = bt3tex.entry

    def entry(dd, index):
        e = tabla + index * 64
        return dict(pix=bt3tex.u32(dd, e), pal=bt3tex.u32(dd, e + 4), blt=bt3tex.u32(dd, e + 24),
                    tex0=bt3tex.u64(dd, e + 48), raw=dd[e:e + 64], at=e)

    bt3tex.entry = entry
    try:
        en = entry(model, i)
        w, h = 1 << ((en['tex0'] >> 26) & 15), 1 << ((en['tex0'] >> 30) & 15)
        psm = (en['tex0'] >> 20) & 63
        bits = 8 if psm == 19 else 4
        r = bt3tex.texture(model, i, max_w=1024)
        if r is None:
            # escenarios 13 y 34: una textura 16x16 de 4 bits con TBW 0 subida como 8x4; el GS no tiene la mitad de
            # sus texeles: se rellenan con el índice más común (bt3tex.texture rellenar) y se avisa
            r = bt3tex.texture(model, i, max_w=1024, rellenar=True)
            if r is not None:
                print("aviso: textura %d (%dx%d): %d texeles rellenados" % (i, w, h, r["rellenados"]), file=sys.stderr)
    finally:
        bt3tex.entry = orig
    if r is None:
        raise SystemExit("textura %d (%dx%d psm 0x%X): no se pudo leer" % (i, w, h, psm))
    n = 256 if bits == 8 else 16
    pal = bytearray()
    for c in r['colors'][:n]:
        pal += bytes((int(c[0]), int(c[1]), int(c[2]), min(255, int(c[3]) * 2)))
    return r['w'], r['h'], bits, r['idx'], bytes(pal)


GRUPO_NUBES = 3  # en BT3C: la capa de nubes que se desplaza (no es un grupo del modelo)


def capa_nubes(d):
    """La capa de nubes que se desplaza (EftStageScroll_Load, src/battle/eft_b.c), o None. Del archivo del escenario
    entero: palabra +0x1C (redondeada a 4) = parámetros y malla, +0x18 = su paquete de texturas.
    Parámetros (4 x s32): tamaño (escala de las UV y tope del desplazamiento), sin uso, velocidad (x 1e-5 x tamaño por
    actualización de 30 Hz), ángulo en grados (< 0: al azar al cargar). Detrás, la malla (EftMeshData,
    include/battle/eft_ad.h): s32 marca, s32 grupos, s32 desplazamiento de los triángulos, s32 de los vértices,
    grupos de 16 bytes (s32 triángulos, -, s32 primero, -); triángulo de 16 bytes (s32 v[3], s32 textura); vértice
    de 48 bytes (posición xyzw, color rgba, uv).
    Los escenarios 5 y 8 (Kami's Lookout y Hyperbolic Time Chamber) tienen dos texturas: `capas` lleva una lista de
    triángulos por cada tramo seguido con la misma textura, en el orden del archivo (EftMesh_DrawNowClip los dibuja así)."""
    p = u32(d, 0x1C) // 4 * 4
    t = u32(d, 0x18) // 4 * 4
    if p == 0 or t == 0 or t >= p:
        return None
    prm = list(struct.unpack_from("<4i", d, p))
    mesh = p + 16
    ngr, tris_ofs, vtx_ofs = u32(d, mesh + 4), u32(d, mesh + 8), u32(d, mesh + 12)
    capas = []  # [textura, [triángulos]]
    for g in range(ngr):
        G = mesh + 16 + g * 16
        nt, first = u32(d, G), u32(d, G + 8)
        for i in range(first, first + nt):
            T = mesh + tris_ofs + i * 16
            iv = struct.unpack_from("<3i", d, T)
            tx = struct.unpack_from("<i", d, T + 12)[0]
            if tx < 0:
                raise SystemExit("nubes: triangulo sin textura")
            if not capas or capas[-1][0] != tx:
                capas.append([tx, []])
            tri = []
            for k in iv:
                V = mesh + vtx_ofs + k * 48
                tri.append(struct.unpack_from("<12f", d, V))
            capas[-1][1].append(tri)
    tp = d[t:p]
    texs = {}
    for tx in sorted({c[0] for c in capas}):
        r = bt3tex.texture(tp, tx)
        if r is None:
            raise SystemExit("nubes: la textura %d no se pudo leer" % tx)
        bits = 8 if r['psm'] == 19 else 4
        n = 256 if bits == 8 else 16
        pal = bytearray()
        for c in r['colors'][:n]:
            pal += bytes((int(c[0]), int(c[1]), int(c[2]), min(255, int(c[3]) * 2)))
        texs[tx] = (r['idx'], bits, bytes(pal))
    return dict(prm=prm, capas=capas, texs=texs)


def a_psp_nube(v):
    """Vértice de la capa de nubes: posición (w = 1 en los datos), UV sin escalar (la escala y el desplazamiento los
    pone el port con sceGuTexScale / sceGuTexOffset, como EftMesh_DrawNowClip: uv x tamaño + desplazamiento) y el
    color como lo manda EftMesh_SendTri: el float pasado a u8 (truncado; el color de la malla es 0x80 = 1.0) y
    después de "128 = 1.0" a "255 = 1.0"."""
    x, y, z = v[0], v[1], v[2]
    c = [min(255, int(math.floor(int(ch) * 255.0 / 128.0 + 0.5))) for ch in v[4:8]]
    col = c[0] | (c[1] << 8) | (c[2] << 16) | (c[3] << 24)
    return struct.pack("<ffIfff", v[8], v[9], col, x * ESCALA, -y * ESCALA, -z * ESCALA)


def main():
    afs, salida = sys.argv[1], sys.argv[2]
    esc = int(sys.argv[3], 0) if len(sys.argv) > 3 else 0
    d = read_id(afs, 0x171 + esc)
    mb = u32(d, 4) & ~3
    m = d[mb:]
    texfile = u32(m, 0x54) * 4
    grp = u32(m, 0x1C) * 4
    # materiales del cielo: los del grupo 0, los del grupo 1, y los del grupo 2 que usan una textura del grupo 0
    mats = []
    tex_cielo = set()
    for g in range(3):
        G = grp + g * 8
        nm, at = u16(m, G + 2), u32(m, G + 4) * 4
        for k in range(nm):
            M = at + k * 16
            t, nmallas, mallas = u16(m, M), u16(m, M + 2), u32(m, M + 4) * 4
            if g == 0:
                tex_cielo.add(t)
            if g < 2 or t in tex_cielo:
                mats.append((g, t, [u32(m, mallas + j * 16 + 8) * 4 for j in range(nmallas)]))
    texs = sorted({t for _, t, _ in mats}, key=lambda t: (t not in tex_cielo, t))
    # paquete de texturas: la(s) del cielo partidas en mitades de 512 si hace falta, después las demás
    entradas, datos = [], bytearray()
    destino = {}  # textura del juego -> (primera entrada, mitades)
    imagenes = []
    for t in texs:
        w, h, bits, idx, pal = textura(m, texfile, t)
        partes = max(1, w // 512)
        destino[t] = (len(imagenes), partes)
        for p in range(partes):
            sub = idx[:, p * (w // partes):(p + 1) * (w // partes)]
            # una mitad sin paleta usa la de la entrada 0 (cielo.rs): si la textura no es la entrada 0 (el escenario 5),
            # lleva la suya
            propia = p == 0 or destino[t][0] != 0
            imagenes.append((sub, bits, pal if propia else None, len(pal) // 4))
        print("textura %d: %dx%d %d bits -> %d entrada(s)" % (t, w, h, bits, partes))
    nubes = capa_nubes(d)
    if nubes is not None:
        nubes["entrada"] = {}
        for tx, (idx, bits, pal) in nubes["texs"].items():
            nubes["entrada"][tx] = len(imagenes)
            imagenes.append((idx, bits, pal, len(pal) // 4))
        for tx, tris in nubes["capas"]:
            idx = nubes["texs"][tx][0]
            print("nubes: %d triangulos, textura %dx%d, tamano %d velocidad %d angulo %d"
                  % (len(tris), idx.shape[1], idx.shape[0], *nubes["prm"][0:1], *nubes["prm"][2:4]))
    n_ent = len(imagenes)
    base = 16 + n_ent * 16
    for sub, bits, pal, ncol in imagenes:
        hh, ww = sub.shape
        flat = [int(v) for v in sub.reshape(-1)]
        px = bytes(flat) if bits == 8 else bytes(flat[k] | (flat[k + 1] << 4) for k in range(0, len(flat), 2))
        pix_off = base + len(datos)
        datos += a16(px)
        pal_off = 0
        if pal is not None:
            pal_off = base + len(datos)
            datos += a16(pal)
        entradas.append(struct.pack("<HHBBHII", ww, hh, bits, 0, ncol if pal is not None else 0, pix_off, pal_off))
    tex_bin = b"BT3T" + struct.pack("<III", 1, n_ent, 0) + b"".join(entradas) + bytes(datos)
    # mallas
    lotes = []  # (grupo, entrada, [bytes de vértices])
    for g, t, cadenas in mats:
        ent0, partes = destino[t]
        por_ent = [[] for _ in range(partes)]
        ntri = 0
        for c0 in cadenas:
            for prim, vs in lotes_de_cadena(m, c0):
                for i0, i1, i2 in triangulos(prim, len(vs)):
                    if i0 in (i1, i2) or i1 == i2:
                        continue
                    tri = [vert(vs[i0]), vert(vs[i1]), vert(vs[i2])]
                    if tri[0][0:3] == tri[1][0:3] or tri[0][0:3] == tri[2][0:3] or tri[1][0:3] == tri[2][0:3]:
                        continue
                    ntri += 1
                    if partes == 1:
                        por_ent[0] += [a_psp(v, v[7], v[8] + 1.0) for v in subdividido(tri)]
                        continue
                    # cortes por s = k / partes (la textura entera se repite cada 1.0 de s)
                    smin = min(v[7] for v in tri)
                    smax = max(v[7] for v in tri)
                    resto = [tri]
                    k = math.floor(smin * partes)
                    while resto and k <= math.floor(smax * partes):
                        trozos = []
                        for poli in resto:
                            izq, der = cortar(poli, (k + 1) / partes)
                            if len(izq) >= 3:
                                e = k % partes
                                for j in range(1, len(izq) - 1):
                                    for v in subdividido([izq[0], izq[j], izq[j + 1]]):
                                        por_ent[e].append(a_psp(v, v[7] * partes - k, v[8] + 1.0))
                            if len(der) >= 3:
                                trozos.append(der)
                        resto = trozos
                        k += 1
        for e in range(partes):
            if por_ent[e]:
                lotes.append((g, ent0 + e, por_ent[e]))
        print("grupo %d textura %d: %d mallas, %d triangulos" % (g, t, len(cadenas), ntri))
    if nubes is not None:
        for tx, tris in nubes["capas"]:
            vs = []
            for tri in tris:
                for v in subdividido(list(tri)):
                    vs.append(a_psp_nube(v))
            lotes.append((GRUPO_NUBES, nubes["entrada"][tx], vs))
    off = 16 + len(lotes) * 16
    tabla, cuerpo = b"", b""
    for g, e, vs in lotes:
        tabla += struct.pack("<BBHIII", g, e, 0, len(vs), off + len(cuerpo), 0)
        cuerpo += a16(b"".join(vs))
    prm_off = 0
    if nubes is not None:
        prm_off = off + len(cuerpo)
        cuerpo += struct.pack("<4i", *nubes["prm"])
    cab = b"BT3C" + struct.pack("<III", 3, len(lotes), prm_off)
    mallas_bin = cab + tabla + cuerpo
    os.makedirs(salida, exist_ok=True)
    for nombre, b in (("e%02d_cielo.bin" % esc, mallas_bin), ("e%02d_cielo_tex.bin" % esc, tex_bin)):
        with open(os.path.join(salida, nombre), "wb") as f:
            f.write(b)
        print("%s: %d bytes" % (nombre, len(b)))
    for g, e, vs in lotes:
        print("  lote grupo %d entrada %d: %d vertices" % (g, e, len(vs)))


if __name__ == "__main__":
    main()
