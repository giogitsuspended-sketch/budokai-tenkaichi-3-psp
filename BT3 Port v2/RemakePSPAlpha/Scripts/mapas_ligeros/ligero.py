#!/usr/bin/env python3
"""Versión ligera de lo que se dibuja de un escenario («Map quality: Low»). Lo usa «sh generar_todo.sh mapas-ligeros»; en Linux o WSL:

    python3 ligero.py extraer <PZS3US1.AFS> <escenario> <trabajo>        -> <trabajo>/crudo_<NN>.json
    blender -b --factory-startup -P ../efectos_rendimiento/ciudad_blender.py -- <trabajo>/crudo_<NN>.json <trabajo>/hecho_<NN>.json
    python3 ligero.py montar <PZS3US1.AFS> <escenario> <trabajo> <stages> <salida>   -> <salida>/e<NN>/e<NN>_mapa.bin, _mapa_tex.bin y _mapa_tex2.bin

Solo cambia lo que se ve. Las colisiones, los caminos de la IA y los objetos que se rompen son los mismos archivos: dos consolas pueden jugar juntas
con calidades distintas.

- Mallas: los triángulos del juego, antes de partirlos para el GE, pasan por Blender (Decimate, con el error medido en píxeles desde la zona de
  pelea). Se montan con el mismo código que los normales (export_psp_mapa.py), y lo lejano, en sectores (ciudad_lejos.py) que no llevan índices.
- Texturas: a la mitad de ancho y de alto las grandes (GRANDE), con una paleta nueva calculada para la imagen pequeña. El número
  de cada textura no cambia: los objetos y los árboles usan los mismos paquetes.

No toca los exportadores del escenario: los llama con algunas funciones cambiadas mientras dura la llamada. Claude para mofazz."""
import contextlib, io, json, os, struct, sys, tempfile
import numpy as np

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(AQUI, "..", "extraccion"), os.path.join(AQUI, "..", "efectos_rendimiento")]
import export_psp_mapa as em  # noqa: E402
import mipmaps_psp  # noqa: E402
import objetos_mapa as om  # noqa: E402
import ciudad_lejos as cl  # noqa: E402

GRANDE = 16 * 1024   # desde estos bytes, a la mitad: una de 256 x 128 a 4 bits. Las menores ocupan poco y perderían mucho


class Ya(Exception):
    pass


@contextlib.contextmanager
def cambiado(mod, **k):
    antes = {n: getattr(mod, n) for n in k}
    try:
        for n, v in k.items():
            setattr(mod, n, v)
        yield antes
    finally:
        for n, v in antes.items():
            setattr(mod, n, v)


def correr(afs, esc, d):
    """em.main() sin lo que no hace falta para e<NN>_mapa.bin: ni impostores ni siluetas ni texturas (van detrás de las del terreno, cuyos
    números no cambian)."""
    nada = (np.zeros((16, 16), np.uint8), 4, bytes(64))
    with cambiado(om, impostor=lambda *a, **k: None, silueta16=lambda *a, **k: nada), cambiado(em, paquetes=lambda i: [b""]):
        argv = sys.argv
        sys.argv = ["export_psp_mapa.py", afs, d, str(esc)]
        try:
            with contextlib.redirect_stdout(io.StringIO()):
                em.main()
        finally:
            sys.argv = argv


def extraer(afs, esc, trabajo):
    def agrupar(piezas, lado):
        with open(os.path.join(trabajo, "crudo_%02d.json" % esc), "w") as f:
            json.dump([[t, tr] for g, t, tr in piezas if g == 2], f)
        with open(os.path.join(trabajo, "mezcla_%02d.json" % esc), "w") as f:
            json.dump([[g, t, tr] for g, t, tr in piezas if g != 2], f)
        print("e%02d: %d triángulos del juego, %d mezclados" % (esc, sum(p[0] == 2 for p in piezas), sum(p[0] != 2 for p in piezas)), file=sys.stderr)
        raise Ya
    with tempfile.TemporaryDirectory() as d, cambiado(em, agrupar=agrupar, subdividir=lambda t, lim, out: out.append(t)), contextlib.suppress(Ya):
        correr(afs, esc, d)


def malla(afs, esc, trabajo):
    """e<NN>_mapa.bin con los triángulos de Blender."""
    hecho = json.load(open(os.path.join(trabajo, "hecho_%02d.json" % esc)))
    mezcla = json.load(open(os.path.join(trabajo, "mezcla_%02d.json" % esc)))
    lejos = 1 << 20
    ids = set()

    def limite(a, b):       # `segura`: rho - lado - 80 > 2 x lado + 1, con un pelo de margen
        return max(10.0, (min(cl.rho(a), cl.rho(b)) - em.RC_M - em.C_LADO) / (em.K_LADO + 1) * 10 * 0.98)

    with cambiado(em, agrupar=None, tesela=None, agrupacion=None) as antes:
        def agrupar(_, lado):
            cerca, sectores = [], {}
            for g, t, tr in mezcla + [[2, t, tr] for t, tr in hecho]:
                trozos = []
                if g == 2 and cl.dist_origen(tr) >= cl.R_LEJOS:
                    em.subdividir([list(v) for v in tr], limite, trozos)
                    if all(em.segura(x) for x in trozos):
                        for x in trozos:
                            a, s = cl.sector(x)
                            sectores.setdefault((lejos, (a * cl.SECTORES + s) << 10), []).append((2, t, x))
                        continue
                    trozos = []
                em.subdividir([list(v) for v in tr], em.lim2, trozos)
                cerca += [(g, t, x) for x in trozos]
            r = antes["agrupar"](cerca, lado)
            r.update(sectores)
            ids.update(id(v) for v in sectores.values())
            return r

        def tesela(piezas, nivel, entrada):
            if id(piezas) not in ids:
                return antes["tesela"](piezas, nivel, entrada)
            x = antes["tesela"](piezas, 1, entrada)     # nivel 1: un lote por textura
            x["nivel"], x["sector"] = 0, True
            if x["prueba"] != 0.0 or max(len(l[2]) for l in x["lotes"]) > 4096:
                raise SystemExit("e%02d: un sector lejano no vale" % esc)
            return x

        def agrupacion(hijas):
            return hijas[0] if len(hijas) == 1 and hijas[0].get("sector") else antes["agrupacion"](hijas)
        em.agrupar, em.tesela, em.agrupacion = agrupar, tesela, agrupacion
        with tempfile.TemporaryDirectory() as d:
            correr(afs, esc, d)
            return open(os.path.join(d, "e%02d_mapa.bin" % esc), "rb").read()


# ---- texturas

def leer_paquete(b):
    """[(índices, bits, paleta RGBA, byte +5, (ancho, alto))]; sin índices (None) las entradas que ya nadie dibuja, que son solo una paleta."""
    n = struct.unpack_from("<I", b, 8)[0]
    out = []
    for i in range(n):
        w, h, bits, marca, col, pix, pal = struct.unpack_from("<HHBBHII", b, 16 + 16 * i)
        if pix == 0:
            out.append((None, bits, bytes(b[pal:pal + 4 * col]), marca, (w, h)))
            continue
        crudo = np.frombuffer(b, np.uint8, w * h * bits // 8, pix)
        ix = crudo if bits == 8 else np.stack([crudo & 15, crudo >> 4], 1)
        out.append((ix.reshape(h, w).copy(), bits, bytes(b[pal:pal + 4 * col]), marca, (w, h)))
    return out


def paquete(ims):
    """Como export_psp_mapa.paquete, con las entradas sin imagen (la imagen, en 0) y sin repetir las que son iguales."""
    llenas = [(ix, bits, pal) for ix, bits, pal, _ in ims if ix is not None]
    if len(llenas) == len(ims):
        return em.paquete(llenas)
    datos, tabla, entradas, puestas = bytearray(), b"", b"", {}
    base = 16 + 16 * len(ims)

    def poner(x):
        x = em.a16(x)
        if x not in puestas:
            puestas[x] = base + len(datos)
            datos.extend(x)
        return puestas[x]
    for ix, bits, pal, lado in ims:
        niveles = [] if ix is None else [poner(em.empaquetar(n, bits)) for n in [ix] + mipmaps_psp.mipmaps(ix, bits, pal)]
        if ix is not None:
            lado = ix.shape[::-1]
        entradas += struct.pack("<HHBBHII", *lado, bits, 0, len(pal) // 4, niveles[0] if niveles else 0, poner(pal))
        tabla += struct.pack("<8I", max(len(niveles) - 1, 0), *(niveles[1:] + [0] * (8 - max(len(niveles), 1))))
    return b"BT3T" + struct.pack("<3I", 2, len(ims), base + len(datos)) + entradas + bytes(datos) + tabla


def cercano(px, pal):
    """Para cada color de px, el de la paleta más cercano; el alfa cuenta el doble."""
    p = np.array([1, 1, 1, 2.0], np.float32)
    a, b, out = px * p, pal * p, np.empty(len(px), np.int64)
    for k in range(0, len(px), 8192):
        out[k:k + 8192] = ((a[k:k + 8192, None] - b[None]) ** 2).sum(2).argmin(1)
    return out


def mitad(ix, bits, pal):
    """La imagen a la mitad, con su paleta. El promedio es de los colores que se ven (con su alfa), y donde la original solo tiene agujeros o nada
    transparente, la pequeña también: el terreno se dibuja con prueba de alfa y lo intermedio desaparecería."""
    p = np.frombuffer(pal, np.uint8).reshape(-1, 4).astype(np.float32)
    im = p[ix]
    h, w = ix.shape
    q = im.reshape(h // 2, 2, w // 2, 2, 4).transpose(0, 2, 1, 3, 4).reshape(h // 2, w // 2, 4, 4)
    alfa = q[..., 3]
    s = alfa.sum(2)
    color = np.where(s[..., None] > 0, (q[..., :3] * alfa[..., None]).sum(2) / np.maximum(s, 1)[..., None], q[..., :3].mean(2))
    a = s / 4
    usados = p[np.unique(ix), 3]
    alto = usados >= 247
    if (alto | (usados <= 8)).all():
        a = np.where(a >= 112, usados[alto].max() if alto.any() else 0, usados[~alto].min() if (~alto).any() else 255)
    px = np.concatenate([color, a[..., None]], 2).reshape(-1, 4).astype(np.float32)
    # la paleta: la de antes y, desde ella, unas vueltas de k-medias
    n = 1 << bits
    dif, cuenta = np.unique(np.round(px).astype(np.uint8), axis=0, return_counts=True)
    dif = dif.astype(np.float32)
    if len(dif) <= n:
        nueva = np.zeros((n, 4), np.float32)
        nueva[:len(dif)] = dif
    else:
        nueva = p[:n].copy()
        for _ in range(12):
            c = cercano(dif, nueva)
            peso = np.bincount(c, cuenta, n)
            suma = np.stack([np.bincount(c, cuenta * dif[:, k], n) for k in range(4)], 1)
            lleno = peso > 0
            nueva[lleno] = (suma[lleno] / peso[lleno, None]).astype(np.float32)
            libres = np.nonzero(~lleno)[0]
            if len(libres):         # los que nadie usa, donde más se falla
                err = ((dif - nueva[c]) ** 2).sum(1) * cuenta
                nueva[libres] = dif[np.argsort(-err)[:len(libres)]]
        nueva = np.round(nueva)
        if (alto | (usados <= 8)).all():
            nueva[:, 3] = np.where(nueva[:, 3] >= 128, usados[alto].max() if alto.any() else 0, usados[~alto].min() if (~alto).any() else 255)
    return cercano(px, nueva).reshape(h // 2, w // 2).astype(np.uint8), bits, np.clip(nueva, 0, 255).astype(np.uint8).tobytes()


def texturas(b):
    ims, hechas = [], 0
    for ix, bits, pal, marca, lado in leer_paquete(b):
        if ix is None:
            ims.append((ix, bits, pal, lado))
            continue
        if marca & ~1:
            raise SystemExit("textura con filas de 16 bytes: no se esperaba en un escenario")
        h, w = ix.shape
        if w * h * bits // 8 >= GRANDE and mipmaps_psp._reordenable(w // 2, h // 2, bits) and len(pal) == 4 << bits:
            ix, bits, pal = mitad(ix, bits, pal)
            hechas += 1
        ims.append((ix, bits, pal, None))
    return paquete(ims), hechas, len(ims)


def montar(afs, esc, trabajo, stages, salida):
    d = os.path.join(salida, "e%02d" % esc)
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, "e%02d_mapa.bin" % esc), "wb") as f:
        f.write(malla(afs, esc, trabajo))
    for n in ("mapa_tex", "mapa_tex2"):
        de = os.path.join(stages, "e%02d" % esc, "e%02d_%s.bin" % (esc, n))
        if os.path.exists(de):
            b, k, todas = texturas(open(de, "rb").read())
            with open(os.path.join(d, os.path.basename(de)), "wb") as f:
                f.write(b)
            print("e%02d %s: %d de %d a la mitad, %d -> %d KB" % (esc, n, k, todas, os.path.getsize(de) // 1024, len(b) // 1024))


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[0] == "extraer":
        extraer(a[1], int(a[2]), a[3])
    else:
        montar(a[1], int(a[2]), a[3], a[4], a[5])
