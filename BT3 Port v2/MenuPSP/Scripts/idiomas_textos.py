#!/usr/bin/env python3
"""Los textos del juego y sus traducciones (Idiomas/<idioma>/*.txt). Escrito por Claude.

    python3 Scripts/idiomas_textos.py extraer                 los textos ingleses, por lotes, en BT3Assets/idiomas/ (son del juego: no se comparten)
    python3 Scripts/idiomas_textos.py comprobar es            qué falta y qué no cabe
    python3 Scripts/idiomas_textos.py hacer es                BT3Assets/idiomas/es/, lo que va en data/idiomas/es/
    python3 Scripts/idiomas_textos.py sumas                   sumas_textos.txt, con los datos del disco original

Una traducción es una línea «suma<TAB>texto»: la suma (FNV-1a de 32 bits de las letras del texto inglés, sin su marca) dice de cuál es, y así aquí no va
nada del juego. En el texto, «|» es una línea nueva y «||» un párrafo; lo demás se parte solo, con el ancho de las letras del juego, a lo que ocupan los
textos ingleses de la misma tabla.

Un disco modificado puede traer sus textos en otro idioma («DBZ BT3 VL Final», en español). Si están en los mismos sitios, sumas_textos.txt dice qué texto
inglés iba en cada uno (solo su suma), y con eso valen las mismas traducciones. Al idioma en que ya está el disco no se traduce: se quedan los suyos.
"""
import collections, functools, glob, json, os, re, struct, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import letras_idioma  # noqa: E402

RAIZ = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
MENU, PELEA, TRABAJO = letras_idioma.MENU, letras_idioma.PELEA, letras_idioma.TRABAJO
MARCA = b"\xff\xfe"
# lo que se pide en Mission 100: va en un panel más estrecho que otros textos de su tabla, con sitio para dos líneas
MISIONES, PANEL = {0x1ad1dcdb, 0xc9d230ed, 0x00b25562, 0xe5bae2f7, 0x686f4bcc, 0x34f43b11, 0x303e290b, 0xa3ff3f1c, 0x4c1017ac, 0x87b7123c, 0xbaa6fd18, 0xb8fea31f}, 352
# los que el menú monta con snprintf (sala.c), y el nombre de cada idioma escrito en él (idioma.c)
OCHO_BITS = ("Room %s  -  %s, %d points", "Room %s  -  %s", "Single Battle", "Team Battle", "DP Battle", "  (high: the fight may stop)", "Delay: %d ms", "Russian", "Japanese", "Hindi")


def suma(t):
    h = 0x811C9DC5
    for c in struct.unpack("<%dH" % (len(t.encode("utf-16-le")) // 2), t.encode("utf-16-le")):
        h = (h ^ c) * 0x01000193 & 0xFFFFFFFF
    return h


def cadena(b, o):
    e = o
    while e + 1 < len(b) and b[e:e + 2] != b"\0\0":
        e += 2
    return b[o:e].decode("utf-16-le", "replace")


def tablas(b):
    """Los bloques de textos: u32 cuántos, un u32 por texto y los textos, cada uno con su marca."""
    pos = 0
    for m in re.finditer(MARCA, b):
        p = m.start()
        if p < pos:
            continue
        for t in range(max(0, p - 4 * 1200) & ~3, p, 4):
            n = struct.unpack_from("<I", b, t)[0]
            if not (0 < n < 1200 and t + 4 * (n + 1) <= p and p - t < 4 * (n + 1) + 64):
                continue
            o = struct.unpack_from("<%dI" % n, b, t + 4)
            if o[0] == p - t and all(x <= y for x, y in zip(o, o[1:])) and t + o[-1] + 2 <= len(b) and all(b[t + x:t + x + 2] == MARCA for x in o):
                yield [cadena(b, t + x + 2) for x in o]
                pos = t + o[-1] + 2
                break


@functools.lru_cache(None)
def del_disco():
    """[(archivo, sus tablas)] de los menús. Rastrearlos tarda medio minuto."""
    r = []
    for f in sorted(glob.glob(os.path.join(MENU, "*.bin"))):
        b = open(f, "rb").read()
        if MARCA in b:
            r.append((os.path.basename(f)[:-4], list(tablas(b))))
    return r


def letras():
    """El ancho de cada letra, de las dos fuentes (archivo 5)."""
    b = open(os.path.join(MENU, "a0005.bin"), "rb").read()
    r = {}
    for base in struct.unpack_from("<2I", b, 4)[::-1]:      # las dos primeras partes: 0x40 y 0x8AC0 en el disco original
        g, n = struct.unpack_from("<2I", b, base + 20)
        for i in range(n):
            c, u = struct.unpack_from("<2H", b, base + g + 6 * i)
            r[chr(c)] = u >> 10 & 0x1F
    return r


def ancho(l, linea):
    return sum(l.get(c, 0) + 1 for c in re.sub(r"<[^>]*>", "MM", linea))


def menus():
    """texto -> (ancho máximo, líneas máximas, archivos), con lo que ocupan los de sus tablas."""
    lista = os.path.join(TRABAJO, "menus.json")
    if sys.argv[1] != "extraer" and os.path.exists(lista):      # rastrear los archivos tarda un minuto
        return json.load(open(lista))
    l, r = letras(), {}
    for f, ts in del_disco():
        for t in ts:
            a = max((ancho(l, x) for s in t for x in s.split("\n")), default=0)
            n = max((s.count("\n") + 1 for s in t), default=1)
            for s in t:
                if re.search("[A-Za-z]{2}", s):
                    v = r.setdefault(s, [a, n, []])
                    v[0], v[1] = min(v[0], a), min(v[1], n)
                    v[2].append(f)
    return r


def historias():
    r = {}
    for k in range(48):
        b = open(os.path.join(PELEA, "historia_%d.bin" % k), "rb").read()
        for m in re.finditer(MARCA, b):
            s = cadena(b, m.start() + 2)
            if re.search("[A-Za-z]", s):
                r.setdefault(s, []).append(k)
    return r


SUMAS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "sumas_textos.txt")
PREFIJO = r"((?:&\d{3})?(?:\$\d|%\d|\*\d{3}))(.*)"         # de una línea de listas.bin: lo que manda y el texto


def comunes_combate(b):
    """Los textos del menú de pausa, de menu_batalla.bin."""
    ini = struct.unpack_from("<I", b, 24)[0]
    o = [ini + struct.unpack_from("<H", b, ini + 4 + 2 * k)[0] for k in range(struct.unpack_from("<H", b, ini)[0])]
    return [b[x:b.index(b"\0", x)].decode() for x in o]


def de_listas(b):
    """Los textos de cada lista de técnicas, de listas.bin."""
    n = struct.unpack_from("<I", b, 4)[0]
    o = struct.unpack_from("<%dI" % (n + 1), b, 8)
    return [[m[2].strip() for m in (re.fullmatch(PREFIJO, x) for x in b[o[i]:o[i + 1]].decode().split("\n")) if m] for i in range(n)]


def grupos():
    """(nombre, textos en su orden) de todo lo que se traduce."""
    for f, ts in del_disco():
        for i, t in enumerate(ts):
            yield "menus %s %d" % (f, i), t
    for k in range(48):
        b = open(os.path.join(PELEA, "historia_%d.bin" % k), "rb").read()
        yield "historia %d" % k, [cadena(b, m.start() + 2) for m in re.finditer(MARCA, b)]
    yield "pelea menu", comunes_combate(open(os.path.join(PELEA, "menu_batalla.bin"), "rb").read())
    for i, t in enumerate(de_listas(open(os.path.join(PELEA, "listas.bin"), "rb").read())):
        yield "pelea lista %d" % i, t


def sumas():
    """sumas_textos.txt: por grupo, las sumas de sus textos."""
    vistos = {}
    with open(SUMAS, "w", encoding="utf8", newline="\n") as f:
        f.write("# Las sumas de los textos del disco original, por su sitio: idiomas_textos.py sumas. Un grupo igual que otro dice de cuál («=»).\n")
        for g, t in grupos():
            x = " ".join("%08x" % suma(s) for s in t)
            f.write("%s\t%s\n" % (g, "=" + vistos[x] if x in vistos else x))
            vistos.setdefault(x, g)


def originales():
    """{"menus" | "historia <k>" | "pelea": {suma del texto de este disco: la del inglés que iba en su sitio}}, de los que cambian; y en qué idioma está."""
    ingles, r, votos = {}, {}, collections.defaultdict(collections.Counter)
    for x in open(SUMAS, encoding="utf8"):
        if not x.startswith("#"):
            g, x = x.rstrip("\n").split("\t")
            ingles[g] = ingles[x[1:]] if x[:1] == "=" else x.split()
    signos = total = 0
    for g, t in grupos():
        de = ingles.get(g, [])
        if len(de) != len(t):               # otra estructura: no se sabe cuál es cuál
            continue
        for s, i in zip(t, de):
            if re.search("[A-Za-z]", s):
                total += 1
                signos += "¿" in s or "¡" in s
                votos[g if g[0] == "h" else g.split()[0], suma(s)][int(i, 16)] += 1
    for (g, s), v in votos.items():
        if s not in v:                      # el que también es inglés en algún sitio, se queda como está
            r.setdefault(g, {})[s] = v.most_common(1)[0][0]
    return {"idioma": "es" if signos > total * 0.01 else "", "sumas": r}


def inglesa(idioma, grupo):
    """La función que da la suma del texto inglés que corresponde a un texto de este disco."""
    try:
        o = json.load(open(os.path.join(TRABAJO, "originales.json")))
    except OSError:
        return suma
    r = {} if o["idioma"] == idioma else o["sumas"].get(grupo, {})
    return lambda s: r.get(str(suma(s)), suma(s))


def plano(s):
    return re.sub(r" *\n *", " ", re.sub(r" *\n *\n *", "||", s.strip())).replace("  ", " ")


def extraer():
    os.makedirs(TRABAJO, exist_ok=True)
    m, h = menus(), historias()
    json.dump(m, open(os.path.join(TRABAJO, "menus.json"), "w"))
    json.dump(originales(), open(os.path.join(TRABAJO, "originales.json"), "w"))
    for nombre, l in (("menus", m), ("historia", h)):
        with open(os.path.join(TRABAJO, nombre + ".txt"), "w", encoding="utf8", newline="\n") as f:
            for s in l:
                f.write("%08x\t%s\n" % (suma(s), plano(s)))
        print(nombre, len(l), "textos,", sum(len(plano(s)) for s in l), "letras")


# en japonés no hay espacios: se parte entre dos letras, salvo antes o después de estas (como «trozos» de guia.rs)
NO_EMPIEZAN = "、。，．・：；？！゛゜ー～〜…」』）】〕］｝〉》ぁぃぅぇぉっゃゅょゎァィゥェォッャュョヮヵヶ々"
NO_ACABAN = "「『（【〔［｛〈《"


def japonesa(c):
    return "\u3000" <= c < "\uA000" or "\uFF00" <= c < "\uFF61" or c == "…"


def palabras(trozo):
    """(con espacio delante, palabra)."""
    r, espacio = [], False
    for p in trozo.split(" "):
        for x in re.findall("<[^>]*>|.", p) or [""]:
            if r and not espacio and not (len(x) == 1 and x not in NO_EMPIEZAN and r[-1][1][-1:] not in NO_ACABAN and (japonesa(x) or japonesa(r[-1][1][-1:] or "a"))):
                r[-1][1] += x
            else:
                r.append([espacio, x])
            espacio = False
        espacio = True
    return r


def partir(l, texto, tope):
    """El texto en líneas de `tope` de ancho como mucho."""
    r = []
    for trozo in texto.split("|"):
        linea = ""
        for espacio, p in palabras(trozo):
            nueva = p if not linea else linea + " " * espacio + p
            if linea and ancho(l, nueva) > tope:
                r.append(linea)
                linea = p
            else:
                linea = nueva
        r.append(linea)
    return r


def pegar(idioma, x):
    """En francés, el signo no se separa de su palabra."""
    return re.sub(" ([!?:;])", "\u00a0\\1", x) if idioma == "fr" else x


def traducciones(idioma, nombre):
    """suma -> traducción de Idiomas/<idioma>/<nombre>*.txt."""
    r = {}
    for f in sorted(glob.glob(os.path.join(RAIZ, "Idiomas", idioma, nombre + "*.txt"))):
        for n, x in enumerate(open(f, encoding="utf8"), 1):
            m = re.fullmatch(r"([0-9a-f]{8})\t(.*)", x.rstrip("\n"))
            if m:
                r[int(m[1], 16)] = m[2]
            elif x.strip() and not x.startswith("#"):
                sys.exit("%s:%d no es «suma<TAB>texto»" % (f, n))
    return r


def del_menu(idioma, avisar=False):
    """suma -> texto listo, de los menús y de lo que añade el port (propios.txt, con el inglés delante: es nuestro); y sus letras."""
    m, t, r, mal, de = menus(), traducciones(idioma, "menus"), {}, [], inglesa(idioma, "menus")
    letra = letras_idioma.Letras(idioma, letras())
    l = letra.anchos
    l["\u00a0"] = l[" "]
    for s, (a, n, donde) in m.items():
        x = t.get(de(s))
        if x is None:
            continue
        tope = max(a, max(ancho(l, y) for y in s.split("\n")))
        if de(s) in MISIONES:
            tope, n = PANEL, 2
        lineas = partir(l, letra.codificar(pegar(idioma, x)), tope)
        if len(lineas) > max(n, s.count("\n") + 1) or any(ancho(l, y) > tope for y in lineas):
            mal.append((suma(s), len(lineas), n, tope, x, donde[0]))
        r[suma(s)] = "\n".join(lineas)
    propios = [x.rstrip("\n").split("\t") for x in open(os.path.join(RAIZ, "Idiomas", idioma, "propios.txt"), encoding="utf8") if "\t" in x]
    tope = max(ancho(l, y) for s, _ in propios for y in s.split("\\n"))
    for s, x in propios:
        s = s.replace("\\n", "\n")
        x = letra.codificar(pegar(idioma, x))
        lineas = partir(l, x, tope) if "\n" in s or len(s) > 30 else [x]
        if len(lineas) > 3:
            mal.append((suma(s), len(lineas), 3, tope, x, "propios"))
        r[suma(s)] = "\n".join(lineas)
    if avisar:
        print("menús: %d de %d traducidos, %d propios, %d no caben; letras nuevas: %d" % (len(t.keys() & {de(s) for s in m}), len(m), len(propios), len(mal), len(letra.nuevas)))
        for x in mal[:400]:
            print("  %08x %d líneas de %d, ancho %d: %s  (%s)" % x)
    return r, letra


def de_ocho_bits(r):
    """Las letras de los bytes 0x80 a 0xFF: Latin-1; y si no basta para lo que el menú escribe con ellos (Idioma_Formato), las que usen esos textos."""
    propias = sorted({c for s in OCHO_BITS for c in r.get(suma(s), "") if c > "\x7f"})
    if all(c <= "\xff" for c in propias):
        return list(range(0x80, 0x100))
    assert len(propias) <= 128, "demasiadas letras en los textos de 8 bits"
    return [ord(c) for c in propias] + [0] * (128 - len(propias))


def comprobar():
    del_menu(sys.argv[2], True)


def hacer():
    idioma = sys.argv[2]
    r, letra = del_menu(idioma)
    glifos, q = letra.hoja([c for c, _ in collections.Counter("".join(r.values())).most_common()])
    b = letras_idioma.para_menu(glifos, q, de_ocho_bits(r))
    os.makedirs(os.path.join(TRABAJO, idioma), exist_ok=True)
    open(os.path.join(TRABAJO, idioma, "fuente.bin"), "wb").write(b)
    print("fuente.bin", len(glifos), "letras,", len(b), "bytes")
    r = sorted(r.items())
    donde, datos, o = [], bytearray(), 16 + 8 * len(r)
    for _, x in r:
        donde.append(o + len(datos))
        datos += x.encode("utf-16-le") + b"\0\0"
    b = b"TXT1" + struct.pack("<3I", len(r), o + len(datos), 0) + struct.pack("<%dI" % len(r), *(k for k, _ in r)) + struct.pack("<%dI" % len(r), *donde) + datos
    open(os.path.join(TRABAJO, idioma, "texto.bin"), "wb").write(b)
    print("texto.bin", len(r), "textos,", len(b), "bytes")
    pelea(idioma)


def a16(b):
    return b + bytes(-len(b) % 16)


def letras_combate(b):
    """El ancho de cada letra de menu_batalla.bin (letra.rs)."""
    o = struct.unpack_from("<I", b, 12)[0]
    return {chr(c): u >> 10 & 31 for c, u, _ in struct.iter_unpack("<3H", b[o + 4:o + 4 + 6 * struct.unpack_from("<H", b, o)[0]])}


def paletas_combate(b):
    """Las dos paletas de su letra: las entradas 47 y 48 del paquete."""
    o = struct.unpack_from("<I", b, 8)[0]
    return b"".join(b[o + x:o + x + 64] for x in (struct.unpack_from("<I", b, o + 16 + 16 * i + 12)[0] for i in (47, 48)))


def pelea(idioma):
    """Los archivos del combate con textos: los guiones de la historia, el menú de pausa y las listas de técnicas. Lo demás de cada uno, tal cual."""
    sale = os.path.join(TRABAJO, idioma)
    h, p = traducciones(idioma, "historia"), traducciones(idioma, "pelea")
    faltan, largas, usadas = set(), [], {}
    menu = open(os.path.join(PELEA, "menu_batalla.bin"), "rb").read()
    letra = letras_idioma.Letras(idioma, letras_combate(menu))
    letra.anchos["\u00a0"] = letra.anchos[" "]
    for f in glob.glob(os.path.join(sale, "letra_*.bin")):
        os.remove(f)
    # los subtítulos «PS2» van en las líneas del guion: como mucho, tan anchos como la más ancha del inglés (los grandes se parten solos, guia.rs)
    tope = max(ancho(letra.anchos, y) for s in historias() for y in s.split("\n"))

    def pon(t, s, de, tope=None):
        if de(s) not in t:
            faltan.add(s)
        x = letra.codificar(pegar(idioma, t.get(de(s), s)).replace("||", "|"))
        return "\n".join(partir(letra.anchos, x, tope)) if tope and de(s) in t else x.replace("|", "\n")

    for f in sorted(glob.glob(os.path.join(PELEA, "historia_*.bin")) + glob.glob(os.path.join(PELEA, "historiaj_*.bin"))):
        b = open(f, "rb").read()
        guion, textos, labios, fin, lineas, objetos = struct.unpack_from("<6I", b, 8)
        t = b[textos:labios]
        n = struct.unpack_from("<I", t)[0]
        donde = [x & ~3 for x in struct.unpack_from("<%dI" % n, t, 4)]
        tabla, cuerpo, hecho = [], bytearray(), {}
        de = inglesa(idioma, "historia " + re.search(r"\d+", os.path.basename(f))[0])
        for o in donde:
            if o not in hecho:
                s = cadena(t, o).lstrip("\ufeff")
                x = pon(h, s, de, tope) if re.search("[A-Za-z]", s) else s
                usadas.setdefault(int(re.search(r"\d+", os.path.basename(f))[0]), []).append(x)
                if len(x) > 199:
                    largas.append(x)
                hecho[o] = 4 + 4 * n + len(cuerpo)
                y = MARCA + x.encode("utf-16-le") + b"\0\0"
                cuerpo += y + bytes(-len(y) % 4)
            tabla.append(hecho[o])
        t = a16(struct.pack("<%dI" % (n + 1), n, *tabla) + bytes(cuerpo))
        d = textos + len(t) - labios
        b = bytearray(b[:textos] + t + b[labios:])
        struct.pack_into("<2I", b, 16, labios + d, fin + d)
        open(os.path.join(sale, os.path.basename(f)), "wb").write(b)

    b = menu
    comunes, de = [], inglesa(idioma, "pelea")
    ini, fin = struct.unpack_from("<2I", b, 24)
    n = struct.unpack_from("<H", b, ini)[0]
    cads = []
    for k in range(n):
        o = ini + struct.unpack_from("<H", b, ini + 4 + 2 * k)[0]
        comunes.append(pon(p, b[o:b.index(b"\0", o)].decode(), de))
        cads.append(comunes[-1].encode() + b"\0")
    o, t = 4 + 2 * n, struct.pack("<HH", n, 0)
    for x in cads:
        t += struct.pack("<H", o)
        o += len(x)
    t = a16(t + b"".join(cads))
    b = bytearray(b[:ini] + t)
    struct.pack_into("<I", b, 28, ini + len(t))
    assert len(b) <= 125 * 1024, "menu_batalla.bin no cabe (letra_ge.rs)"
    open(os.path.join(sale, "menu_batalla.bin"), "wb").write(b)

    b = open(os.path.join(PELEA, "listas.bin"), "rb").read()
    n = struct.unpack_from("<I", b, 4)[0]
    o = struct.unpack_from("<%dI" % (n + 1), b, 8)
    l = []
    for i in range(n):
        r = []
        for x in b[o[i]:o[i + 1]].decode().split("\n"):
            m = re.fullmatch(PREFIJO, x)
            y = de(m[2].strip()) if m else 0
            r.append(m[1] + letra.codificar(pegar(idioma, p[y])) if y in p else x)
            comunes.append(r[-1])
        l.append("\n".join(r).encode())
    assert max(map(len, l)) <= 8192, "una lista no cabe (menu_batalla_ge.rs)"
    o, t = 8 + 4 * (n + 1), b"LIST" + struct.pack("<I", n)
    for x in l + [b""]:
        t += struct.pack("<I", o)
        o += len(x)
    open(os.path.join(sale, "listas.bin"), "wb").write(t + b"".join(l))
    # letra_idioma.bin, lo del menú de pausa y las listas; y letra_historia_<n>.bin, lo demás de cada pelea de la historia
    paletas = paletas_combate(menu)
    ya = set("".join(comunes))
    if letra.idioma == "ru":
        ya |= {c for x in usadas.values() for y in x for c in y}        # son pocas: todas, y las historias sin las suyas
    for nombre, x in [("letra_idioma", "".join(comunes) + "".join(ya))] + [("letra_historia_%d" % k, "".join(v)) for k, v in sorted(usadas.items())]:
        c = [c for c, _ in collections.Counter(x).most_common() if c in letra.nuevas and (c not in ya or nombre == "letra_idioma")]
        if c:
            g, q = letra.hoja(c)
            b = letras_idioma.para_combate(g, q, paletas)
            open(os.path.join(sale, nombre + ".bin"), "wb").write(b)
            if nombre == "letra_idioma" or len(b) > 70000:
                print(nombre, len(g), "letras,", len(b), "bytes")
    print("pelea: %d textos sin traducir, %d de más de 199 letras, la lista mayor %d bytes" % (len(faltan), len(largas), max(map(len, l))), *(largas + sorted(faltan))[:20], sep="\n  ")


if __name__ == "__main__":
    {"extraer": extraer, "comprobar": comprobar, "hacer": hacer, "sumas": sumas}[sys.argv[1]]()
