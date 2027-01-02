#!/usr/bin/env python3
"""Del disco de PS2 a la carpeta de la PSP, sin compilar nada: lo que hay detrás del conversor de Windows (MenuPSP/Logic/conversor), y también se
puede usar solo. Los programas de la PSP ya van compilados en `programas/`; todos los datos salen del disco de cada uno.

    python3 convertir.py menu  --disco <ISO o carpeta> --cache <carpeta>
        saca solo lo que enseña el conversor: el menú principal, su música y sus sonidos
    python3 convertir.py juego --disco <ISO o carpeta> --salida <carpeta> --trabajo <carpeta> [--zip] [--iso] [--psp <unidad o carpeta>] [--de-cero]
           [--icono X] [--splash X] [--fondo X] [--musica X] [--video X]
        deja el juego en <salida>/PSP/GAME/BudokaiTenkaichi 3, y además en un .zip o en una .iso, y lo copia a la PSP si se dice cuál. X es lo que
        enseña la consola en su menú (presentacion.py): un archivo, o «no» para nada; sin decirlo, lo del propio juego
    python3 convertir.py online --psp <unidad o carpeta> [--wifi <nombre>]
        instala aemu en la tarjeta, para jugar por internet (Online/instalar_aemu.py)

Con --idioma <es, pt, ja, de, fr, ru, hi> lo que dice sale traducido (idiomas/<código>.txt, los mismos archivos que lee la ventana).

Va diciendo por dónde va: «@P <tantos por mil> <texto>». Al acabar, «@FIN <carpeta>», o «@ERROR <qué pasa>». Si se corta, al repetirlo sigue por donde
iba. El resultado y la carpeta de trabajo llevan datos del juego: no se comparten. Escrito por Claude."""
import argparse, concurrent.futures, contextlib, hashlib, io, json, os, re, shutil, struct, subprocess, sys, threading, time, zipfile

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
import hacer_iso  # noqa: E402
import ligeros  # noqa: E402
import presentacion  # noqa: E402

RAIZ = os.path.dirname(AQUI)
EXTRACCION = os.path.join(RAIZ, "RemakePSPAlpha", "Scripts", "extraccion")
MENU = os.path.join(RAIZ, "MenuPSP", "Scripts")
sys.path.insert(1, EXTRACCION)
import normalizar_disco  # noqa: E402
PROGRAMAS = os.environ.get("BT3_PROGRAMAS") or os.path.join(AQUI, "programas")
JUEGO = "BudokaiTenkaichi 3"          # the folder of PSP/GAME: the same as always, so that a new version goes over the old one and keeps its settings
TITULO = "Dragon Ball Z - Budokai Tenkaichi 3 Definitive"        # the name of the files
IDIOMAS = ("es", "pt", "de", "fr", "ru", "ja", "hi")
SLUS, AFS1, AFS2 = "SLUS_216.78", "PZS3US1.AFS", "PZS3US2.AFS"
VIDEOS = ("ZS3USOP.PSS", "ZS3USOP.ADX", "ZS3USED.PSS", "ZS3USED.ADX")
TAM_JUEGO = 3.1         # GB, with some room to spare
# what is only there if the character's data ask for it (export_psp_efectos.py, export_psp_partner.py, export_psp_fusion.py)
DE_TECNICAS = re.compile(r"/(c\d+_(r\d+|camtr|abs|jet|n\d_pmov)|[po]\d+(_[a-z]+\d+t?\d*)?(_(sombra|suelo|anim))?)\.bin$")
DISCO_ORIGINAL = 2.9    # GB of what is read from the original disc
TAM_PACKS = 1.05        # GB of the packs, which on the PC are apart from the working files
MARCA_CARGA = b"BT3-AQUI-VAN-LAS-IMAGENES-DE-CARGA;"
_sale = threading.Lock()


class Fallo(Exception):
    """Algo que puede arreglar quien lo usa. Se enseña tal cual, en su idioma: Fallo(_("inglés") % datos)."""


_TEXTOS = {}


def poner_idioma(codigo):
    """Las parejas «> inglés» y «< traducción» de su archivo. Sin él, inglés."""
    _TEXTOS.clear()
    if not re.fullmatch("[a-z]{2}", codigo or "") or not os.path.exists(os.path.join(AQUI, "idiomas", codigo + ".txt")):
        return
    en = None
    with open(os.path.join(AQUI, "idiomas", codigo + ".txt"), encoding="utf-8") as f:
        for l in f.read().split("\n"):
            if l.startswith("> "):
                en = l[2:].replace("\\n", "\n")
            elif l.startswith("< ") and en:
                _TEXTOS[en], en = l[2:].replace("\\n", "\n"), None


def _(ingles):
    return _TEXTOS.get(ingles, ingles)


def di(*x):
    with _sale:
        print(*x, flush=True)


# ---- El disco: una carpeta o una imagen ----

class Trozo:
    """Un archivo dentro de una imagen, para leerlo como si estuviera suelto."""
    def __init__(self, ruta, ini, tam, sector=2048, cabecera=0):
        self.f, self.ini, self.tam, self.sector, self.cab, self.pos = open(ruta, "rb"), ini, tam, sector, cabecera, 0

    def seek(self, pos):
        self.pos = pos

    def read(self, n=-1):
        n = self.tam - self.pos if n < 0 else min(n, self.tam - self.pos)
        if n <= 0:
            return b""
        if self.sector == 2048:
            self.f.seek(self.ini * 2048 + self.pos)
            b = self.f.read(n)
        else:                       # imagen con las cabeceras de cada sector
            s0, s1 = self.pos // 2048, (self.pos + n - 1) // 2048
            self.f.seek((self.ini + s0) * self.sector)
            t = self.f.read((s1 - s0 + 1) * self.sector)
            b = b"".join(t[k + self.cab:k + self.cab + 2048] for k in range(0, len(t), self.sector))
            b = b[self.pos % 2048:self.pos % 2048 + n]
        self.pos += len(b)
        return b

    def close(self):
        self.f.close()

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.close()


class Disco:
    def __init__(self, ruta):
        self.ruta, self.hay = ruta, {}      # nombre -> ruta, o (primer sector, tamaño)
        if os.path.isdir(ruta):
            for r, _x, fs in os.walk(ruta):
                for f in fs:
                    if f.upper() in (SLUS, AFS1, AFS2) + VIDEOS:
                        self.hay.setdefault(f.upper(), os.path.join(r, f))
        elif os.path.isfile(ruta) and os.path.basename(ruta).upper() == SLUS:
            self.__init__(os.path.dirname(os.path.abspath(ruta)))
            return
        elif os.path.isfile(ruta):
            self._imagen(ruta)
        else:
            raise Fallo(_("I can't find that disc image or folder."))
        if AFS1 not in self.hay or SLUS not in self.hay:
            raise Fallo(_("This isn't Budokai Tenkaichi 3 for PS2 (USA). The converter needs the disc SLUS-21678."))
        # any size will do: the modified discs (the one in Latin American Spanish) don't measure the same as the original
        with self.abrir(AFS1) as f:
            bien = f.read(4) == b"AFS\0"
        if not bien:
            raise Fallo(_("This disc is a different version or is incomplete. The converter needs the USA disc, SLUS-21678."))

    def _imagen(self, ruta):
        self.forma = None
        with open(ruta, "rb") as f:
            for sector, cab in ((2048, 0), (2352, 24), (2352, 16), (2336, 8), (2448, 24)):
                f.seek(16 * sector + cab)
                pvd = f.read(2048)
                if pvd[1:6] == b"CD001":
                    self.forma = sector, cab
                    break
        if self.forma is None:
            raise Fallo(_("That file isn't a disc image I can read. Use an ISO of your PS2 disc, or its folder."))
        por = [struct.unpack_from("<I", pvd, 156 + 2) + struct.unpack_from("<I", pvd, 156 + 10)]
        vistos = set()
        while por:
            ini, tam = por.pop()
            if ini in vistos:
                continue
            vistos.add(ini)
            with Trozo(ruta, ini, tam, *self.forma) as t:
                d = t.read()
            p = 0
            while p < len(d):
                n = d[p]
                if n == 0:                  # lo que queda del sector, vacío
                    p = (p // 2048 + 1) * 2048
                    continue
                donde, cuanto = struct.unpack_from("<I", d, p + 2)[0], struct.unpack_from("<I", d, p + 10)[0]
                nombre = d[p + 33:p + 33 + d[p + 32]]
                if d[p + 25] & 2:
                    if nombre not in (b"\0", b"\1"):
                        por.append((donde, cuanto))
                else:
                    self.hay.setdefault(nombre.split(b";")[0].decode("latin-1").upper(), (donde, cuanto))
                p += n

    def tam(self, n):
        x = self.hay[n]
        return x[1] if isinstance(x, tuple) else os.path.getsize(x)

    def abrir(self, n):
        x = self.hay[n]
        return Trozo(self.ruta, *x, *self.forma) if isinstance(x, tuple) else open(x, "rb")

    def leer_afs(self, archivo, ids, primero=1):
        """{id: bytes}, como exportar_menu.leer_afs."""
        sal = {}
        with self.abrir(archivo) as f:
            magia, n = struct.unpack("<4sI", f.read(8))
            if magia != b"AFS\0":
                raise Fallo(_("%s on this disc is damaged.") % archivo)
            tabla = f.read(8 * n)
            for i in ids:
                pos, tam = struct.unpack_from("<II", tabla, 8 * (i - primero))
                f.seek(pos)
                sal[i] = normalizar_disco.adx_normal(f.read(tam))        # a modified disc can bring its music with another header
        return sal


# ---- Lo del propio conversor ----

def menu(a):
    """El menú principal, la fuente, los dos bancos de sonidos, la música del título y la fanfarria."""
    disco = Disco(a.disco)
    di("@P 100 " + _("Reading your disc..."))
    sys.path.insert(0, MENU)
    import exportar_menu as m
    nuevo = a.cache + ".nuevo"
    os.makedirs(nuevo, exist_ok=True)
    m.leer_afs = lambda ruta, ids, primero=1: disco.leer_afs(ruta, ids, primero)
    ids = [4, 5, 0x1C2]
    for k, i in enumerate(ids):
        m.exportar(AFS1, nuevo, [i])
        di("@P %d %s" % (200 + 600 * (k + 1) // len(ids), _("Getting the game's menu ready...")))
    todo = {"a%04x.bin" % i: d for i, d in disco.leer_afs(AFS1, m.SONIDO_BANCOS).items()}
    todo.update({"a%04x.adx" % i: d for i, d in disco.leer_afs(AFS2, (0x10B16, 0x10BC7), m.AFS2_PRIMERO).items()} if AFS2 in disco.hay else {})
    for n, d in todo.items():
        with open(os.path.join(nuevo, n), "wb") as f:
            f.write(d)
    os.makedirs(a.cache, exist_ok=True)
    for n in os.listdir(nuevo):
        os.replace(os.path.join(nuevo, n), os.path.join(a.cache, n))
    os.rmdir(nuevo)
    with open(os.path.join(a.cache, "listo.txt"), "w") as f:
        f.write(str(VERSION_MENU))
    di("@P 1000 " + _("Ready!"))
    di("@FIN " + a.cache)


VERSION_MENU = 1


# ---- El juego ----

class Marcha:
    """Overall progress. Several steps run at once: each one says how much of its own share is done. The shares are seconds on a four-core laptop."""
    def __init__(self, pesos):
        self.pesos, self.hecho, self.ultimo, self.cerrojo = pesos, dict.fromkeys(pesos, 0.0), None, threading.Lock()

    def va(self, paso, parte, texto=None):
        with self.cerrojo:
            self.hecho[paso] = max(self.hecho[paso], min(1.0, parte))
            if texto is None:
                return
            x = "@P %d %s" % (min(999, 1000 * sum(self.hecho[k] * p for k, p in self.pesos.items()) // sum(self.pesos.values())), texto)
            if x != self.ultimo:
                di(x)
                self.ultimo = x


class Aparte(threading.Thread):
    """Something that runs alongside. `espera` waits for it and raises whatever went wrong inside."""
    def __init__(self, f):
        super().__init__(daemon=True)
        self.f, self.mal = f, None
        self.start()

    def run(self):
        try:
            self.f()
        except BaseException as e:
            self.mal = e

    def espera(self):
        self.join()
        if self.mal:
            raise self.mal


def corre(guion, *args, linea=None):
    """Un guion de Python en otro proceso, mirando lo que dice."""
    ent = dict(os.environ, PYTHONUTF8="1", PYTHONIOENCODING="utf-8", OMP_NUM_THREADS="1", OPENBLAS_NUM_THREADS="1")
    p = subprocess.Popen([sys.executable, "-B", guion] + [str(x) for x in args], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=ent,
                         encoding="utf-8", errors="replace")
    ultimas = []
    for l in p.stdout:
        l = l.rstrip()
        ultimas = (ultimas + [l])[-12:]
        di("  " + l)
        if linea:
            linea(l)
    if p.wait() != 0:
        raise Fallo(_("Something went wrong in %s: %s") % (os.path.basename(guion), (ultimas or ["no details"])[-1][:200]))


def copiar(f, destino, tam, va):
    """A trozos, en un archivo aparte que solo toma su nombre al acabar."""
    if os.path.exists(destino) and os.path.getsize(destino) == tam:
        va(1)
        return
    with open(destino + ".parte", "wb") as g:
        hecho = 0
        while hecho < tam:
            b = f.read(min(8 << 20, tam - hecho))
            if not b:
                raise Fallo(_("The disc image ends too soon: it's damaged or incomplete."))
            g.write(b)
            hecho += len(b)
            va(hecho / tam)
    os.replace(destino + ".parte", destino)


def a_tarjeta(de, a_, va=None):
    """Copies a file to the memory card with as few writes as possible: the space in one go, and the date before closing it (a separate one costs another
    write of the folder, and there are 7,500 files). Returns the sum of what it copied."""
    x, suma = os.stat(de), hashlib.sha1()
    with open(de, "rb", buffering=0) as f, open(a_, "wb", buffering=0) as g:
        g.truncate(x.st_size)
        while True:
            b = f.read(4 << 20)
            if not b:
                break
            g.write(b)
            suma.update(b)
            if va:
                va(len(b))
        if os.name == "nt":
            import ctypes
            import msvcrt
            from ctypes import wintypes
            t = x.st_mtime_ns // 100 + 116444736000000000
            t = wintypes.FILETIME(t & 0xFFFFFFFF, t >> 32)
            poner = ctypes.windll.kernel32.SetFileTime
            poner.argtypes = [wintypes.HANDLE] + [ctypes.POINTER(wintypes.FILETIME)] * 3
            puesta = poner(msvcrt.get_osfhandle(g.fileno()), None, None, ctypes.byref(t))
        else:
            os.utime(g.fileno(), ns=(x.st_atime_ns, x.st_mtime_ns))
            puesta = True
    if not puesta:
        shutil.copystat(de, a_)
    return suma.hexdigest()


class Tarjeta:
    """The game on the card. What is there is known by its contents, not by its date: a list of them goes with it (`copied.txt`), so what comes out the same
    in another conversion isn't copied again. The card is looked at once, at the beginning: asking it about each file is slow."""
    LISTA = "copied.txt"

    def __init__(self, donde, sumas):
        self.donde, self.hay, self.lista, self.sumas, self.guardada = donde, {}, {}, sumas, time.time()
        self.copiado, self.segundos = 0, 0.0
        por = [(donde, "")]
        while por:
            c, rel = por.pop()
            try:
                with os.scandir(c) as d:
                    for e in d:
                        if e.is_dir():
                            por.append((e.path, rel + e.name + "/"))
                        else:
                            x = e.stat()
                            self.hay[(rel + e.name).lower()] = x.st_size, x.st_mtime
            except OSError:
                pass
        try:
            with open(os.path.join(donde, self.LISTA), encoding="utf-8") as f:
                self.lista = json.load(f)
        except (OSError, ValueError):
            pass

    def _suma(self, de, x):
        k = os.path.normcase(de)
        v = self.sumas.get(k)
        if v is None or v[:2] != [x.st_size, x.st_mtime_ns]:
            h = hashlib.sha1()
            with open(de, "rb", buffering=0) as f:
                while b := f.read(4 << 20):
                    h.update(b)
            v = self.sumas[k] = [x.st_size, x.st_mtime_ns, h.hexdigest()]
        return v[2]

    def igual(self, de, rel):
        x, h, m = os.stat(de), self.hay.get(rel.lower()), self.lista.get(rel)
        if h is None or h[0] != x.st_size:
            return False
        if m and abs(m[1] - h[1]) <= 2:     # as it was left: nobody has touched it, and it didn't stop halfway
            return m[0] == self._suma(de, x)
        if abs(x.st_mtime - h[1]) > 2:
            return False
        self.lista[rel] = [self._suma(de, x), h[1]]
        return True

    def poner(self, de, rel, va=None):
        t, x, d = time.time(), os.stat(de), os.path.join(self.donde, *rel.split("/"))
        os.makedirs(os.path.dirname(d), exist_ok=True)
        self.hay.pop(rel.lower(), None)
        self.lista.pop(rel, None)
        suma = a_tarjeta(de, d, va)
        y = os.stat(de)
        self.copiado, self.segundos = self.copiado + x.st_size, self.segundos + time.time() - t
        if (x.st_size, x.st_mtime_ns) == (y.st_size, y.st_mtime_ns):        # it didn't change meanwhile
            self.hay[rel.lower()], self.lista[rel] = (x.st_size, x.st_mtime), [suma, x.st_mtime]
        if time.time() - self.guardada > 60:
            self.guardar()

    def quitar(self, rel):
        self.hay.pop(rel.lower(), None)
        self.lista.pop(rel, None)
        os.remove(os.path.join(self.donde, *rel.split("/")))

    def sobran(self, conocidos, todos):
        """The loose files of before the packs: those that this program made (`conocidos`, its own list) and are not part of the game now."""
        ahora = {n.lower() for n in todos}
        return sorted(n for n in conocidos if n.lower() in self.hay and n.lower() not in ahora)

    def quitar_viejos(self, viejos, va=None):
        carpetas = set()
        for k, n in enumerate(viejos):
            with contextlib.suppress(OSError):
                self.quitar(n)
            carpetas.add(n.rsplit("/", 1)[0])
            if va and k % 20 == 0:
                va(k, len(viejos))
        for c in sorted(carpetas | {x.rsplit("/", 1)[0] for x in carpetas if x.count("/") > 1}, key=len, reverse=True):
            with contextlib.suppress(OSError):
                os.rmdir(os.path.join(self.donde, *c.split("/")))       # only if it's empty

    def guardar(self):
        self.guardada = time.time()
        n = os.path.join(self.donde, self.LISTA)
        with open(n + ".new", "w", encoding="utf-8") as f:
            json.dump(self.lista, f, separators=(",", ":"))
        os.replace(n + ".new", n)


class Packs:
    """The packs of the game (Scripts/pack_data.py): each one is made again only if one of its files changed. Two threads ask for them."""
    def __init__(self, destino, en):
        self.destino, self.en, self.uno, self.hechos = destino, en, threading.Lock(), {}
        with contextlib.suppress(OSError, ValueError):
            with open(en, encoding="utf-8") as f:
                self.hechos = json.load(f)

    def hacer(self, pack, archivos):
        """The path of the pack."""
        import pack_data
        fin = os.path.join(self.destino, "data", "packs", pack + ".bin")
        with self.uno:
            como = sorted([os.path.basename(p), e.st_size, e.st_mtime_ns] for p in archivos for e in [os.stat(p)])
            v = self.hechos.get(pack)
            with contextlib.suppress(OSError):
                e = os.stat(fin)
                if v == [como, e.st_size, e.st_mtime_ns]:
                    return fin
            for vez in range(240):
                try:
                    pack_data.hacer(archivos, fin)
                    break
                except PermissionError:         # Windows: the old one is being copied to the PSP right now
                    if vez == 239:
                        raise
                    time.sleep(0.5)
            if len(pack_data.leer(fin)) != len(como):
                raise Fallo(_("%s.bin came out wrong. Run it again.") % pack)
            e = os.stat(fin)
            self.hechos[pack] = [como, e.st_size, e.st_mtime_ns]
        return fin

    def guardar(self):
        with contextlib.suppress(OSError):
            with open(self.en, "w", encoding="utf-8") as f:
                json.dump(self.hechos, f)


def sin_onedrive(trabajo, gb):
    """The files it works with, out of OneDrive: it uploads each one as it appears, and that slows everything down. Those of another time stay where they are."""
    nubes = [os.path.normcase(os.path.abspath(v)) + os.sep for k, v in os.environ.items() if k.upper().startswith("ONEDRIVE") and v]
    dentro = any((os.path.normcase(trabajo) + os.sep).startswith(n) for n in nubes) or "onedrive" in trabajo.lower()
    aqui = os.environ.get("LOCALAPPDATA")
    if not dentro or not aqui or os.path.exists(os.path.join(trabajo, "hecho", "hecho.txt")):
        return trabajo
    otro = os.path.join(aqui, "BT3 PSP Converter", "BT3 working files")
    try:
        ya = sum(os.path.getsize(os.path.join(r, f)) for r, _x, fs in os.walk(otro) for f in fs) / 1e9
        return otro if shutil.disk_usage(aqui).free / 1e9 + ya > gb + 1 else trabajo
    except OSError:
        return trabajo


def sitio(carpeta, gb, que):
    libre = shutil.disk_usage(carpeta).free / 1e9
    if libre < gb:
        raise Fallo(_("Not enough free space (%s): it needs %.1f GB and there are %.1f GB.") % (_(que), gb, libre))


def programas(juego, carga, arte):
    """Los dos programas de la PSP. El del menú lleva lo que se ve en la consola (`arte`). El del combate lleva dentro las imágenes de la pantalla de carga, que salen del disco: van en un hueco."""
    menu_pbp, combate = (os.path.join(PROGRAMAS, n) for n in ("EBOOT.PBP", "COMBATE.PBP"))
    with open(combate, "rb") as f:
        b = bytearray(f.read())
    with open(carga, "rb") as f:
        im = f.read()
    k = b.find(MARCA_CARGA)
    if k < 0 or b.find(MARCA_CARGA, k + 1) >= 0:
        raise Fallo(_("The PSP programs inside the converter are damaged. Download it again."))
    hueco = struct.unpack_from("<I", b, k + len(MARCA_CARGA))[0]
    if hueco != len(im):
        raise Fallo(_("The loading pictures don't fit: %d bytes instead of %d.") % (len(im), hueco))
    b[k:k + hueco] = im
    with open(menu_pbp, "rb") as f:
        menu = hacer_iso.con_arte(f.read(), arte)
    for n, d in (("EBOOT.PBP", menu), ("COMBATE.PBP", bytes(b))):
        with open(os.path.join(juego, n), "wb") as f:
            f.write(d)


def ligero(que, f):
    """The light shadows or the light stages (ligeros.py). The game does without them: with no file it uses the normal ones, so this never stops a conversion."""
    try:
        r = f()
        di("%s: %s" % (que, "already done" if r is None else r))
    except (ligeros.NoSale, OSError, ValueError, subprocess.SubprocessError) as e:
        di("%s: LEFT OUT, the game uses the normal ones. %s" % (que, e))


def traducir(datos, trabajo, destino, de_cero, va, discos):
    """The texts and the pictures with words of «Text» (PSP Settings), as `generar_todo.sh idiomas` does: data/idiomas/<language>. A language that this
    computer can't make (without its font, or without what puts the letters of Hindi together) is left out, and the game doesn't offer it."""
    import tareas
    sal, guiones = os.path.join(trabajo, "idiomas"), os.path.join(RAIZ, "MenuPSP", "Idiomas")
    os.makedirs(sal, exist_ok=True)
    os.environ.update(BT3_IDIOMAS_DATOS=datos, BT3_IDIOMAS_SALIDA=sal, BT3_DEJAVU=os.path.join(RAIZ, "letra"))
    comun = [tareas._suma(os.path.join(MENU, n)) for n in sorted(os.listdir(MENU)) if n.endswith(".py")]
    comun += [tareas._suma(os.path.join(datos, n)) for n in ("menu_batalla.bin", "listas.bin")]
    va(0, 1, len(IDIOMAS))
    # the texts of the menus are those of this disc: with another one they are read again
    cual, de_este = os.path.join(sal, "disco.txt"), repr(tareas.huella_disco(*discos))
    igual = False
    with contextlib.suppress(OSError):
        with open(cual, encoding="utf-8") as f:
            igual = f.read() == de_este
    comun.append(de_este)
    if de_cero or not igual or not all(os.path.exists(os.path.join(sal, n)) for n in ("menus.json", "originales.json")):
        with contextlib.suppress(OSError):
            os.remove(cual)
        corre(os.path.join(MENU, "idiomas_textos.py"), "extraer")
        with open(cual, "w", encoding="utf-8") as f:
            f.write(de_este)
    from PIL import features
    cuantos, cerrojo = [0], threading.Lock()

    def uno(i):
        """Whether the language is there in the end."""
        sello, c = os.path.join(sal, i + ".sello"), os.path.join(guiones, i)
        huella = repr((comun, [tareas._suma(os.path.join(c, n)) for n in sorted(os.listdir(c))]))
        hecho = False
        with contextlib.suppress(OSError):
            with open(sello, encoding="utf-8") as f:
                hecho = f.read() == huella
        try:
            if de_cero or not hecho:
                if i == "hi" and not features.check("raqm"):
                    di("hi: left out, this Pillow can't put its letters together")
                    return False
                corre(os.path.join(MENU, "idiomas_textos.py"), "hacer", i)
                corre(os.path.join(MENU, "dibujos_idioma.py"), i)
                corre(os.path.join(MENU, "letreros_idioma.py"), os.path.join(MENU, "labelart"), i)
                with open(sello, "w", encoding="utf-8") as f:
                    f.write(huella)
            return True
        except Fallo as e:
            di("%s: left out: %s" % (i, e))
            return False
        finally:
            with cerrojo:
                cuantos[0] += 1
                va(cuantos[0] / len(IDIOMAS), cuantos[0], len(IDIOMAS))
    with concurrent.futures.ThreadPoolExecutor(min(3, tareas.hilos())) as p:
        hechos = [i for i, bien in zip(IDIOMAS, p.map(uno, IDIOMAS)) if bien]
    d = os.path.join(destino, "data", "idiomas")
    for i in IDIOMAS:
        shutil.rmtree(os.path.join(d, i), ignore_errors=True)
    for i in hechos:
        shutil.copytree(os.path.join(sal, i), os.path.join(d, i))
    di("languages: " + " ".join(hechos))


def lista(juego):
    sal = []
    for r, _x, fs in os.walk(juego):
        for f in fs:
            p = os.path.join(r, f)
            sal.append((p, os.path.relpath(p, juego).replace(os.sep, "/"), os.path.getsize(p)))
    return sorted(sal, key=lambda x: x[1])


def sitio_psp(psp):
    """PSP/GAME/<game> on the card, whether the drive, its PSP folder or its GAME folder was given."""
    psp = os.path.abspath(psp)
    if not os.path.isdir(psp):
        raise Fallo(_("I can't find the PSP folder. Connect the PSP or its memory card and try again."))
    partes = [x.upper() for x in psp.replace("/", os.sep).rstrip(os.sep).split(os.sep)]
    base = psp if partes[-1] == "GAME" else os.path.join(psp, "GAME") if partes[-1] == "PSP" else os.path.join(psp, "PSP", "GAME")
    return os.path.join(base, JUEGO)


def juego(a):
    elegido = {n: getattr(a, n) for n in presentacion.NOMBRES}
    for x in elegido.values():
        if x and x != "no" and not os.path.isfile(x):        # antes de convertir, y no al final
            raise Fallo(_("I can't use this file: %s\nChoose another one, or the game's own.") % x)
    disco = Disco(a.disco)
    for n in (AFS2,) + VIDEOS:
        if n not in disco.hay:
            raise Fallo(_("%s is missing from this disc image or folder.") % n)
    t0 = time.time()
    suelto = any(isinstance(x, tuple) for x in disco.hay.values())
    # a modified disc can be bigger, and so is its game; its two AFS are written again in the working folder even if the disc is a folder
    disco_gb = sum(disco.tam(n) for n in (AFS1, AFS2) + VIDEOS) / 1e9
    de_mas = max(0.0, disco_gb - DISCO_ORIGINAL)
    tam_juego = TAM_JUEGO + de_mas
    para_trabajar = 6.5 + 2 * de_mas if suelto else tam_juego + (disco_gb if de_mas > 0.05 else 0)
    trabajo = sin_onedrive(os.path.abspath(a.trabajo), para_trabajar)
    salida = os.path.abspath(a.salida)
    destino = os.path.join(salida, "PSP", "GAME", JUEGO)
    en_psp = sitio_psp(a.psp) if a.psp else None
    for c in (trabajo, destino):
        os.makedirs(c, exist_ok=True)
    if en_psp:
        # nothing is worked on in the memory card: it is slow and it fills up
        os.makedirs(os.path.dirname(en_psp), exist_ok=True)
        if os.stat(os.path.dirname(en_psp)).st_dev in (os.stat(trabajo).st_dev, os.stat(destino).st_dev):
            raise Fallo(_("The game is being saved on the PSP card itself. Choose a folder on your PC in Work Folder; it's copied to the PSP by itself."))
        # everything it needs is checked now, not after converting
        ya = sum(os.path.getsize(os.path.join(r, f)) for r, _x, fs in os.walk(en_psp) for f in fs) / 1e9
        libre = shutil.disk_usage(os.path.dirname(en_psp)).free / 1e9
        if libre < tam_juego - ya:
            sobra = os.path.isdir(os.path.join(os.path.dirname(en_psp), "BT3 working files"))
            raise Fallo((_("Your PSP card needs %.1f GB free and has %.1f GB. Delete the BT3 working files folder in PSP/GAME on the card and try again.") if sobra else
                _("Your PSP card needs %.1f GB free and has %.1f GB. Make some room, or right-click and turn off the copy to the PSP.")) % (tam_juego - ya, libre))
    os.environ["BT3_TRABAJO"] = trabajo
    os.environ["PATH"] = os.path.dirname(os.path.abspath(sys.executable)) + os.pathsep + os.environ.get("PATH", "")
    sumas, en_sumas = {}, os.path.join(trabajo, "hecho", "sums.json")
    with contextlib.suppress(OSError, ValueError):
        with open(en_sumas, encoding="utf-8") as f:
            sumas = json.load(f)
    if en_psp:
        os.makedirs(en_psp, exist_ok=True)
    tarjeta = Tarjeta(en_psp, sumas) if en_psp else None
    # a PSP takes 1.5 to 3 MB a second through its cable
    falta = max(0.0, tam_juego - sum(x[0] for x in tarjeta.hay.values()) / 1e9) if en_psp else 0
    m = Marcha(dict(disco=45 if suelto else 1, pelea=240, otros=60, sombras=240, mapas=120, ordenar=10, idiomas=60, zip=60 if a.zip else 0, iso=60 if a.iso else 0, psp=60 + 200 * falta if en_psp else 0))
    primera = not os.path.exists(os.path.join(trabajo, "hecho", "hecho.txt"))
    # the packs are the only thing that is twice on the PC: the loose files are what the next conversion starts from
    if not os.path.isdir(os.path.join(destino, "data", "packs")):
        sitio(destino, TAM_PACKS, "the game on this PC")
    if primera:
        # menos lo que ya haya de otra vez que se cortó
        ya = sum(os.path.getsize(os.path.join(r, f)) for r, _x, fs in os.walk(trabajo) for f in fs) / 1e9
        sitio(trabajo, max(0.3, para_trabajar - ya), "the working folder")
    # en la misma unidad, el juego son enlaces a lo de la carpeta de trabajo: no ocupa el doble (si es NTFS)
    if primera and os.stat(destino).st_dev != os.stat(trabajo).st_dev:
        sitio(destino, tam_juego, "the game on this PC")

    def como_el_original(n, fin, va):
        """Writes in `fin` the AFS of a modified disc as the exporters need it (normalizar_disco.py). False, and nothing written, if it already is."""
        with open(normalizar_disco.__file__, "rb") as f:
            suma = hashlib.sha256(f.read()).hexdigest()
        x = disco.hay[n]
        t = os.stat(a.disco if isinstance(x, tuple) else x).st_mtime_ns
        sello, huella = fin + ".normal", repr((disco.tam(n), t, suma))
        with contextlib.suppress(OSError):
            with open(sello, encoding="utf-8") as f:
                if f.read() == huella and os.path.exists(fin):
                    return True
        with contextlib.suppress(OSError):
            os.remove(sello)
        try:
            with disco.abrir(n) as f:
                if not normalizar_disco.normalizar(f, n, fin, va=va):
                    return False
        except (ValueError, EOFError, struct.error, subprocess.CalledProcessError) as e:
            di("%s: %s" % (n, e))
            raise Fallo(_("%s on this disc is damaged.") % n)
        # the date of the disc, moved a little by the script: with another version of it, what was made from this file is made again
        t += int(suma[:4], 16) * 1000
        os.utime(fin, ns=(t, t))
        with open(sello, "w", encoding="utf-8") as f:
            f.write(huella)
        return True

    # 1. what is needed from the image, as loose files: the exporters read them many times. The movies can wait
    def sacar(nombres, va):
        c = os.path.join(trabajo, "disco")
        os.makedirs(c, exist_ok=True)
        total, antes = sum(disco.tam(n) for n in nombres), 0
        for n in nombres:
            avance = lambda x: va((antes + x * disco.tam(n)) / total)  # noqa: E731
            if n not in (AFS1, AFS2) or not como_el_original(n, os.path.join(c, n), avance):
                with disco.abrir(n) as f:
                    copiar(f, os.path.join(c, n), disco.tam(n), avance)
                # the date of the ISO, so that what was made from it still counts as done when it's taken out again
                t = os.stat(a.disco).st_mtime_ns
                os.utime(os.path.join(c, n), ns=(t, t))
            antes += disco.tam(n)
        return {n: os.path.join(c, n) for n in nombres}
    if suelto:
        en = sacar((SLUS, AFS1, AFS2), lambda x: m.va("disco", x, _("Getting the game data from your ISO...")))
    else:
        en = dict(disco.hay)
        for k, n in enumerate((AFS1, AFS2)):
            fin = os.path.join(trabajo, "disco", n)
            os.makedirs(os.path.dirname(fin), exist_ok=True)
            if como_el_original(n, fin, lambda x: m.va("disco", (k + x) / 2, _("Reading your disc..."))):
                en[n] = fin
    m.va("disco", 1)
    datos, escenas, carga = os.path.join(trabajo, "assets"), os.path.join(trabajo, "escenas"), os.path.join(trabajo, "carga.bin")
    os.makedirs(datos, exist_ok=True)

    # 2. the menus, the movies and the wish screen, alongside the fight
    def otros():
        dmenu, sello = os.path.join(datos, "menu"), os.path.join(trabajo, "hecho", "menus.txt")
        import tareas
        huella = repr((tareas.huella_disco(en[AFS1], en[AFS2]), [tareas._suma(os.path.join(MENU, n)) for n in sorted(os.listdir(MENU)) if n.startswith("exportar_") and n.endswith(".py")]))
        if not a.de_cero and os.path.exists(sello):
            with open(sello, encoding="utf-8") as f:
                if f.read() == huella:
                    return m.va("otros", 1)

        def videos():
            v = sacar(VIDEOS, lambda x: None) if suelto else en
            corre(os.path.join(MENU, "exportar_videos.py"), "--disco", os.path.dirname(v[VIDEOS[0]]), "--salida", dmenu)
        os.makedirs(dmenu, exist_ok=True)
        v = Aparte(videos)
        corre(os.path.join(MENU, "exportar_menu.py"), "--afs", en[AFS1], "--afs2", en[AFS2], "--salida", dmenu)
        m.va("otros", 0.5)
        corre(os.path.join(MENU, "exportar_carga.py"), "--afs", en[AFS1], "--salida", carga)
        corre(os.path.join(MENU, "exportar_escenas3d.py"), en[AFS1], escenas)
        m.va("otros", 0.8)
        v.espera()
        m.va("otros", 1)
        os.makedirs(os.path.dirname(sello), exist_ok=True)
        with open(sello, "w", encoding="utf-8") as f:
            f.write(huella)

    # and what is already finished goes to the PSP meanwhile: the card is the slowest part
    listo, copiados = threading.Event(), set()
    con_sombras = threading.Event()         # the packs of the characters are not finished until then
    packs = Packs(destino, os.path.join(trabajo, "hecho", "packs.json"))

    def a_la_vez():
        antes, hechos = {}, {}      # how each file was in the last look, and those that are done
        van = {}                    # how many files each pack has when it's complete
        for n in conocidos:
            if k := pack_data.donde(n[5:]):
                van[k] = van.get(k, 0) + 1
        while not listo.is_set():
            por, ahora, juntos = [], time.time(), {}
            for de, a_ in organizar_datos.plan(destino, datos):
                n = os.path.basename(de)
                if not n.endswith((".bin", ".adx", ".vid")):
                    continue
                try:
                    e = os.stat(de)
                except OSError:
                    continue
                como = e.st_size, e.st_mtime_ns
                # it may still be changing: only what was the same in the last look. Stage 5 is touched up for minutes
                quieto = antes.get(de) == como and ahora - e.st_mtime > (90 if n.startswith("e05") else 4)
                antes[de] = como
                rel = os.path.relpath(a_, destino).replace(os.sep, "/")
                k = pack_data.donde(rel[5:])
                if k:
                    juntos.setdefault(k, []).append((de, como, bool(e.st_size and quieto)))
                elif e.st_size and quieto and hechos.get(de) != como:
                    por.append((de, rel, como))
            for k, x in juntos.items():
                como = sum(y[1][0] for y in x), sorted(y[:2] for y in x)
                if con_sombras.is_set() and sum(not y[0].endswith("_suelo.bin") for y in x) == van.get(k) and all(y[2] for y in x) and hechos.get(k) != como:
                    por.append((k, "data/packs/%s.bin" % k, como))
            t = time.time()
            # the big ones first: the card is quicker with them, and there are more of the others to come
            for de, rel, como in sorted(por, key=lambda x: -x[2][0]):
                if listo.is_set():
                    return
                if time.time() - t > 30:
                    break                       # another look: something bigger may be ready
                try:
                    p = packs.hacer(de, [y[0] for y in juntos[de]]) if de in juntos else de
                    if not tarjeta.igual(p, rel):
                        tarjeta.poner(p, rel)
                        copiados.add(rel)
                    hechos[de] = como
                except (OSError, Fallo):
                    continue                # the last pass copies it again, and says what is wrong if it still is
            listo.wait(5 if not por else 0.2)
    sys.path[:0] = [EXTRACCION, os.path.join(RAIZ, "RemakePSPAlpha", "Scripts")]
    import organizar_datos
    import pack_data
    sys.path.insert(0, RAIZ)
    import comprobar_juego
    with open(comprobar_juego.LISTA, encoding="utf-8") as f:
        conocidos = set(f.read().split("\n")) - {""}
    lado = Aparte(otros)
    copia = Aparte(a_la_vez) if en_psp else None

    # 3. the fight
    m.va("pelea", 0, _("Converting the characters and stages..."))

    def linea(l):
        x = re.match(r"\s*\d+:\d\d\s+(\d+) de (\d+)\s+(\S+)", l)
        if x and int(x[2]) > 20:
            k, n, que = int(x[1]), int(x[2]), x[3]
            texto = _("Converting the stages...|%d of %d") if re.match(r"e\d\d:", que) else _("Converting the characters...|%d of %d") if re.match(r"c\d+:", que) else \
                _("Converting the sounds and effects...|%d of %d")
            m.va("pelea", k / n, texto % (k, n))
    corre(os.path.join(EXTRACCION, "exportar_todo.py"), en[AFS1], datos, "--afs2", en[AFS2], "--slus", en[SLUS], *(["--de-cero"] if a.de_cero else []), linea=linea)
    m.va("pelea", 1, _("Finishing the menus, music and movies..."))
    lado.espera()
    if ligeros.hay():
        ligero("light shadows", lambda: ligeros.sombras(datos, os.path.join(trabajo, "sombras"), lambda k, n: m.va("sombras", k / n, _("Making the light shadows...|%d of %d") % (k, n))))
    else:
        di("light shadows and stages: LEFT OUT, Blender is not in this package")
    con_sombras.set()
    m.va("sombras", 1)

    # what the console shows in its own menu, from the disc or from the user's files
    def arte():
        c = os.path.join(trabajo, "arte")

        def del_juego(que):
            if que == "video":
                return (sacar(VIDEOS[:1], lambda x: None) if suelto else en)[VIDEOS[0]]
            import exportar_menu
            with open(os.path.join(c, "titulo.adx"), "wb") as f:
                f.write(disco.leer_afs(AFS2, [0x10B16], exportar_menu.AFS2_PRIMERO)[0x10B16])
            return f.name
        sys.path.insert(0, MENU)
        try:
            return presentacion.hacer(elegido, os.path.join(datos, "menu"), c, del_juego)
        except presentacion.NoVale as e:
            raise Fallo(_("I can't use this file: %s\nChoose another one, or the game's own.") % e)

    # 4. cada cosa en su carpeta
    m.va("ordenar", 0, _("Putting everything in its folder..."))
    sitios, juntos, viejos = [], {}, []
    for de, a_ in organizar_datos.plan(destino, datos):
        k = pack_data.donde(os.path.relpath(a_, os.path.join(destino, "data")).replace(os.sep, "/"))
        if k:
            juntos.setdefault(k, []).append(de)
            viejos.append(a_)
        else:
            sitios.append((de, a_))
    total = len(sitios) + 10 * len(juntos)
    for k, (de, a_) in enumerate(sitios):
        os.makedirs(os.path.dirname(a_), exist_ok=True)
        organizar_datos.poner(de, a_)
        if k % 50 == 0:
            m.va("ordenar", k / total, _("Putting everything in its folder...|%d of %d") % (k, total))
    for k, p in enumerate(sorted(juntos)):
        packs.hacer(p, juntos[p])
        m.va("ordenar", (len(sitios) + 10 * k) / total, _("Packing the characters...|%d of %d") % (k + 1, len(juntos)))
    packs.guardar()
    pack_data.comunes(os.path.join(destino, "data"))        # the common files that a change of form reads, together
    # what an earlier conversion left loose here and is in the packs now
    for a_ in viejos:
        with contextlib.suppress(OSError):
            os.remove(a_)
    for c in ("characters", "shaders", "menu"):
        for r, _x, _y in os.walk(os.path.join(destino, "data", c), topdown=False):
            with contextlib.suppress(OSError):
                os.rmdir(r)
    shutil.copytree(os.path.join(escenas, "menu", "escenas3d"), os.path.join(destino, "data", "menu", "escenas3d"), dirs_exist_ok=True)
    if ligeros.hay():
        bajos = os.path.join(trabajo, "stages_low")
        if a.de_cero:
            for x in (bajos, os.path.join(trabajo, "mapas")):
                shutil.rmtree(x, ignore_errors=True)
        ligero("light stages", lambda: ligeros.mapas(en[AFS1], os.path.join(destino, "data", "stages"), os.path.join(trabajo, "mapas"), bajos,
                                                     lambda k, n: m.va("mapas", k / n, _("Making the light stages...|%d of %d") % (k, n))))
        for r, _x, fs in os.walk(bajos):
            # a stage is only good whole: one that was cut short is not put in the game
            if fs and os.path.exists(os.path.join(trabajo, "mapas", "hecho_%s.txt" % os.path.basename(r)[1:])):
                os.makedirs(os.path.join(destino, "data", "stages_low", os.path.basename(r)), exist_ok=True)
                for n in fs:
                    organizar_datos.poner(os.path.join(r, n), os.path.join(destino, "data", "stages_low", os.path.basename(r), n))
    m.va("mapas", 1)
    traducir(datos, trabajo, destino, a.de_cero, lambda x, k, n: m.va("idiomas", x, _("Translating the game...|%d of %d") % (k, n)), (en[AFS1], en[AFS2]))
    m.va("idiomas", 1)
    programas(destino, carga, arte())
    faltan = sorted(conocidos - comprobar_juego.archivos(destino))
    if any(os.path.exists(os.path.join(trabajo, "disco", n + ".normal")) for n in (AFS1, AFS2)):
        # a modified disc: a character can have other techniques or transformations than in the original, and the game does without these files
        suyos = [n for n in faltan if DE_TECNICAS.search(n)]
        faltan = [n for n in faltan if n not in suyos]
        if suyos:
            di("not on this disc: " + " ".join(os.path.basename(n) for n in suyos))
    if faltan:
        raise Fallo(_("%d files are missing, the first one is %s. Run it again; if it keeps happening, right-click and choose Start over.") % (len(faltan), faltan[0]))
    with open(os.path.join(trabajo, "hecho", "hecho.txt"), "w") as f:
        f.write("ok\n")
    shutil.rmtree(os.path.join(trabajo, "disco"), ignore_errors=True)      # 3 GB taken from the ISO that are not needed any more
    todos = lista(destino)
    total = sum(x[2] for x in todos)
    m.va("ordenar", 1)
    minutos = max(1, round((time.time() - t0) / 60))
    di("converted in %d s" % (time.time() - t0))

    # 5. en un zip, en una ISO y a la PSP
    fin = destino
    if a.zip:
        fin = os.path.join(salida, TITULO + ".zip")
        sitio(os.path.dirname(fin), total / 1e9 + 0.1, "the ZIP file")
        hecho = 0
        with zipfile.ZipFile(fin + ".parte", "w", zipfile.ZIP_STORED) as z:
            for p, n, t in todos:
                z.write(p, "PSP/GAME/%s/%s" % (JUEGO, n))
                hecho += t
                m.va("zip", hecho / total, _("Making the ZIP file..."))
        os.replace(fin + ".parte", fin)
    if a.iso:
        fin = os.path.join(salida, TITULO + ".iso")
        sitio(os.path.dirname(fin), total / 1e9 + 0.1, "the ISO file")
        with open(os.path.join(destino, "EBOOT.PBP"), "rb") as f:
            partes = hacer_iso.leer_pbp(f.read())
        hacer_iso.escribir(hacer_iso.contenido(destino, {n: partes[n] for n in hacer_iso.ARTE}), fin, lambda x, n: m.va("iso", x / n, _("Making the ISO file...")))
    if en_psp:
        listo.set()
        copia.join()
        try:
            for n in copiados - {x[1] for x in todos}:      # copied meanwhile, but in the end it isn't part of the game
                tarjeta.quitar(n)
            di("already on the PSP: %.0f of %.0f MB" % (sum(x[2] for x in todos if x[1] in copiados) / 1e6, total / 1e6))
            t1 = time.time()
            a_psp(tarjeta, todos, m, conocidos)
            di("the rest copied in %d s" % (time.time() - t1))
        except OSError as e:
            with contextlib.suppress(OSError):
                tarjeta.guardar()
            raise Fallo(_("The game is converted and saved on your PC, but copying it to the PSP failed (%s). Check the card and choose Convert again: it only copies what's missing.") % (e.strerror or e))
        fin = en_psp
    with contextlib.suppress(OSError):
        with open(en_sumas, "w", encoding="utf-8") as f:
            json.dump(sumas, f)
    minutos = max(minutos, round((time.time() - t0) / 60))
    di("@P 1000 " + (_("Done in %d minutes!|It's on your PSP: open it from Game.") % minutos if en_psp else _("Done in %d minutes!|%d files, %.1f GB") % (minutos, len(todos), total / 1e9)))
    di("@FIN " + fin)


def a_psp(tarjeta, todos, m, conocidos):
    """A la tarjeta de la PSP. Lo que ya esté igual no se copia otra vez."""
    m.va("psp", 0, _("Checking what your PSP already has..."))
    por = [x for x in todos if not tarjeta.igual(x[0], x[1])]
    viejos, necesita = tarjeta.sobran(conocidos, [x[1] for x in todos]), sum(max(0, x[2] - tarjeta.hay.get(x[1].lower(), (0,))[0]) for x in por) / 1e9 + 0.05

    def limpia():
        if viejos:
            t = time.time()
            tarjeta.quitar_viejos(viejos, lambda k, n: m.va("psp", 0, _("Removing the old loose files from your PSP...|%d of %d") % (k, n)))
            di("%d old loose files removed from the PSP in %d s" % (len(viejos), time.time() - t))
            viejos.clear()
    if shutil.disk_usage(tarjeta.donde).free / 1e9 < necesita:
        limpia()                    # there is no room for both: first out with what isn't used any more
    sitio(tarjeta.donde, necesita, "the game on your PSP")
    total, quedan = max(1, sum(x[2] for x in todos)), sum(x[2] for x in por)
    di("to copy: %d files, %.0f MB" % (len(por), quedan / 1e6))
    hecho, t0, n0, entero = total - quedan, time.time(), 0, quedan

    def va(n):
        nonlocal hecho, n0
        hecho, n0 = hecho + n, n0 + n
        t = time.time() - t0
        if t < 20 or n0 < 20e6:
            texto = _("Copying the game to your PSP...|%d of %d MB") % (n0 / 1e6, entero / 1e6)
        else:
            texto = _("Copying the game to your PSP...|%d of %d MB, %d min left") % (n0 / 1e6, entero / 1e6, max(1, round((entero - n0) * t / n0 / 60)))
        m.va("psp", hecho / total, texto)
    for p, n, _x in por:
        tarjeta.poner(p, n, va)
    tarjeta.guardar()
    limpia()
    tarjeta.guardar()
    if tarjeta.segundos > 5:
        di("copied to the PSP: %.0f MB at %.1f MB/s" % (tarjeta.copiado / 1e6, tarjeta.copiado / 1e6 / tarjeta.segundos))


def online(a):
    """aemu, en la tarjeta. «@WIFI <archivo>» si falta escribir en él el nombre del wifi."""
    sys.path.insert(0, os.path.join(RAIZ, "Online"))
    import instalar_aemu
    di("@P 300 " + _("Installing aemu on your PSP..."))
    raiz = os.path.abspath(a.psp)
    partes = [x.upper() for x in raiz.rstrip("/" + os.sep).split(os.sep)]
    for n in ("GAME", "PSP"):               # la ventana da E:\\PSP\\GAME
        if partes[-1] == n:
            raiz, partes = os.path.dirname(raiz.rstrip("/" + os.sep)), partes[:-1]
    if a.wifi:
        os.environ["WIFI"] = a.wifi
    try:
        x = instalar_aemu.instalar(raiz)
    except instalar_aemu.NoEsPsp:
        raise Fallo(_("I can't find the PSP folder. Connect the PSP or its memory card and try again."))
    di("aemu: %s" % x)
    if not x["wifi"]:
        di("@WIFI " + x["hotspot"])
        di("@P 1000 " + _("aemu is installed. Write the name of your Wi-Fi in the file that opens, save it and restart the PSP."))
    elif x["ark"]:
        di("@P 1000 " + _("aemu is installed (Wi-Fi: %s). Eject the PSP from Windows and restart it.") % x["wifi"])
    else:
        di("@P 1000 " + _("aemu is installed (Wi-Fi: %s). In the Recovery Menu, turn off Memory Stick Speedup and the ISO cache.") % x["wifi"])
    di("@FIN " + raiz)


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    s = p.add_subparsers(dest="que", required=True)
    q = s.add_parser("menu")
    q.add_argument("--disco", required=True)
    q.add_argument("--cache", required=True)
    q = s.add_parser("juego")
    for n in ("--disco", "--salida", "--trabajo"):
        q.add_argument(n, required=True)
    q.add_argument("--psp")
    q.add_argument("--zip", action="store_true")
    q.add_argument("--iso", action="store_true")
    for n in presentacion.NOMBRES:
        q.add_argument("--" + n)
    q.add_argument("--de-cero", action="store_true")
    q = s.add_parser("online")
    q.add_argument("--psp", required=True)
    q.add_argument("--wifi")
    for q in s.choices.values():
        q.add_argument("--idioma", default="en")
    a = p.parse_args()
    poner_idioma(a.idioma)
    for f in (sys.stdout, sys.stderr):
        f.reconfigure(encoding="utf-8", errors="replace")
    try:
        {"menu": menu, "juego": juego, "online": online}[a.que](a)
    except Fallo as e:
        di("@ERROR " + str(e))
        return 1
    except OSError as e:
        di("@ERROR " + (_("Windows says: %s") if os.name == "nt" else "%s") % e)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
