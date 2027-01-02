"""Ejecuta los exportadores en varios procesos, sin arrancar un Python para cada uno y sin repetir lo que ya está hecho (exportar_todo.py).

- `py(guion, argumentos...)` -> (ok, mensaje): un exportador. Dentro de un trabajador corre en el mismo proceso (numpy ya está cargado); fuera, aparte.
  Cada uno empieza con sus módulos recién importados: lo que uno cambie no lo ve el siguiente.
- `con_sello(nombre, partes, f)`: f() solo si hace falta. Al acabar se apunta qué ha escrito y qué ha leído de la carpeta de datos; la próxima vez vale lo
  apuntado si no han cambiado el disco, los guiones (con todo lo que importan), los argumentos ni esos archivos. Los sellos van en `hecho/`, junto a assets.
Escrito por Claude."""
import ast, builtins, contextlib, functools, hashlib, io, json, os, subprocess, sys, tempfile, traceback, types

HERE = os.path.dirname(os.path.abspath(__file__))
if HERE not in sys.path:
    sys.path.insert(0, HERE)
import rapido  # noqa: E402

# estos no guardan nada de un exportador para otro: la biblioteca en C, el índice del disco y los mapas de texturas
COMPARTIDOS = {"tareas", "afs_list", "rapido", "bt3tex"}
_e = None       # lo del trabajador


class Estado:
    def __init__(self, datos, hecho, de_cero):
        self.datos, self.hecho, self.de_cero = os.path.abspath(datos) + os.sep, hecho, de_cero
        self.leidos = self.escritos = None      # dentro de con_sello
        self.raro = False                       # un fallo que no es del exportador (memoria, disco): no se apunta
        self.codigo = {}
        self.cajas, self.tocadas = {}, set()    # sellos por archivo: «c15/anim» va en c15.json


def empezar(datos, hecho, de_cero=False):
    """Al arrancar cada trabajador."""
    global _e
    _e = Estado(datos, hecho, de_cero)
    os.makedirs(hecho, exist_ok=True)
    sys.dont_write_bytecode = False
    sys.pycache_prefix = os.path.join(tempfile.gettempdir(), "bt3_exportador_" + rapido.usuario(), "py")
    abrir = builtins.open

    def vigilado(ruta, modo="r", *a, **k):
        if _e.escritos is not None and isinstance(ruta, (str, os.PathLike)):
            r = os.path.abspath(os.fspath(ruta))
            if r.startswith(_e.datos):
                if any(x in modo for x in "wax+"):
                    _e.escritos.add(r[len(_e.datos):])
                elif r[len(_e.datos):] not in _e.escritos:
                    _e.leidos.add(r[len(_e.datos):])
        return abrir(ruta, modo, *a, **k)
    builtins.open = vigilado


def hilos():
    """Uno por núcleo, si hay memoria para todos; o los que diga BT3_HILOS (el lanzador de Android)."""
    if os.environ.get("BT3_HILOS", "").isdigit():
        return max(1, int(os.environ["BT3_HILOS"]))
    n = os.cpu_count() or 1
    try:
        if os.name == "nt":
            import ctypes

            class Memoria(ctypes.Structure):
                _fields_ = [("tam", ctypes.c_uint32), ("carga", ctypes.c_uint32)] + [("n%d" % k, ctypes.c_uint64) for k in range(7)]
            m = Memoria(tam=64)
            ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(m))
            hay = m.n0 / 1024
        elif sys.platform == "darwin":          # sin /proc
            hay = os.sysconf("SC_PHYS_PAGES") * os.sysconf("SC_PAGE_SIZE") / 1024
        else:
            with open("/proc/meminfo") as f:
                hay = int(f.readline().split()[1])
        n = min(n, max(1, int(hay / 750e3)), 60)        # 61 es lo más que admite Windows
    except (OSError, ValueError, IndexError, AttributeError):
        pass
    return n


def py(*args):
    if _e is None:
        return _aparte(args)
    ruta, args = os.path.abspath(args[0]), [str(a) for a in args]
    antes, camino, salida = sys.argv, list(sys.path), io.StringIO()
    principal = sys.modules["__main__"]
    m = types.ModuleType("__main__")
    m.__file__ = ruta
    sys.argv, sys.modules["__main__"] = args, m
    ok, msg = True, ""
    try:
        if ruta not in _e.codigo:
            with open(ruta, "rb") as f:
                _e.codigo[ruta] = compile(f.read(), ruta, "exec")
        with contextlib.redirect_stdout(salida), contextlib.redirect_stderr(salida):
            exec(_e.codigo[ruta], m.__dict__)
    except SystemExit as e:
        if e.code not in (None, 0):
            ok, msg = False, e.code if isinstance(e.code, str) else (salida.getvalue().strip().splitlines() or ["código %s" % e.code])[-1]
    except Exception as e:
        ok, msg, _e.raro = False, "%s: %s" % (type(e).__name__, e) if str(e) else type(e).__name__, True
    finally:
        sys.argv, sys.path[:], sys.modules["__main__"] = antes, camino, principal
        for n, x in list(sys.modules.items()):
            if n not in COMPARTIDOS and n != "__main__" and (getattr(x, "__file__", None) or "").startswith(HERE + os.sep):
                del sys.modules[n]
    return ok, (msg.strip().splitlines() or [""])[-1][:160]


def _aparte(args):
    """-B: sin __pycache__ (corren varios a la vez)."""
    try:
        r = subprocess.run([sys.executable, "-B"] + [str(a) for a in args], capture_output=True, text=True, timeout=1800)
    except subprocess.TimeoutExpired:
        return False, "tiempo agotado"
    if r.returncode != 0:
        return False, (r.stderr.strip().splitlines() or r.stdout.strip().splitlines() or ["código %d" % r.returncode])[-1][:160]
    return True, ""


@functools.lru_cache(maxsize=None)
def _huella(nombre):
    """(sha, módulos nuestros que importa) de un guion."""
    with io.open(os.path.join(HERE, nombre), "rb") as f:
        b = f.read()
    sale = set()
    for n in ast.walk(ast.parse(b)):
        for x in ([a.name for a in n.names] if isinstance(n, ast.Import) else [n.module or ""] if isinstance(n, ast.ImportFrom) else []):
            if os.path.exists(os.path.join(HERE, x + ".py")):
                sale.add(x + ".py")
    if nombre == "rapido.py":
        with io.open(os.path.join(HERE, "rapido.c"), "rb") as f:
            b += f.read()
    if nombre == "suavizar_banco.py":
        with io.open(os.path.join(HERE, "suavizar_vag.c"), "rb") as f:
            b += f.read()
    return hashlib.sha256(b).hexdigest(), frozenset(sale)


def huella_guiones(*nombres):
    """Una suma de los guiones y de todo lo que importan."""
    vistos, por = {}, list(nombres)
    while por:
        n = por.pop()
        if n not in vistos:
            vistos[n], otros = _huella(n)
            por += otros
    return hashlib.sha256(json.dumps(sorted(vistos.items())).encode()).hexdigest()


def huella_disco(*rutas):
    return [[os.path.basename(r), os.stat(r).st_size, os.stat(r).st_mtime_ns] for r in rutas if r and os.path.exists(r)]


def _suma(ruta):
    with io.open(ruta, "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def con_sello(nombre, partes, f):
    """partes: lo que decide el resultado (guiones, disco, argumentos), en algo que se pueda pasar a JSON. f() devuelve algo que también."""
    if _e.escritos is not None:         # dentro de otro: lo apunta el de fuera
        return f()
    caja, _, resto = nombre.partition("/")
    partes = json.loads(json.dumps(partes))
    if caja not in _e.cajas:
        try:
            with io.open(os.path.join(_e.hecho, caja + ".json"), encoding="utf-8") as g:
                _e.cajas[caja] = dict(json.load(g))
        except (OSError, ValueError):
            _e.cajas[caja] = {}
    try:
        s = _e.cajas[caja][resto]
        if not _e.de_cero and s["partes"] == partes and all(os.path.getsize(_e.datos + n) == t for n, t in s["escritos"].items()) \
                and all(_suma(_e.datos + n) == h for n, h in s["leidos"].items()):
            return s["valor"]
    except (OSError, ValueError, KeyError):
        pass
    # what it wrote last time: if it comes out the same, it keeps its date, and the converter doesn't copy it to the PSP again
    antes = {}
    for n in (_e.cajas[caja].get(resto) or {}).get("escritos", ()):
        try:
            antes[n] = os.stat(_e.datos + n), _suma(_e.datos + n)
        except OSError:
            pass
    _e.leidos, _e.escritos, _e.raro = set(), set(), False
    try:
        valor = f()
        leidos, escritos = _e.leidos, _e.escritos
    finally:
        _e.leidos = _e.escritos = None
    for n in escritos & antes.keys():
        x, suma = antes[n]
        try:
            if os.path.getsize(_e.datos + n) == x.st_size and _suma(_e.datos + n) == suma:
                os.utime(_e.datos + n, ns=(x.st_atime_ns, x.st_mtime_ns))
        except OSError:
            pass
    if not _e.raro:
        try:
            s = dict(partes=partes, valor=valor, escritos={n: os.path.getsize(_e.datos + n) for n in sorted(escritos) if os.path.exists(_e.datos + n)},
                     leidos={n: _suma(_e.datos + n) for n in sorted(leidos - escritos) if os.path.exists(_e.datos + n)})
            _e.cajas[caja][resto] = s
            _e.tocadas.add(caja)
        except OSError:
            pass
    return valor


def guardar_sellos():
    """Al acabar un trabajo: los sellos nuevos, al disco."""
    for caja in _e.tocadas:
        ruta = os.path.join(_e.hecho, caja + ".json")
        with io.open(ruta + ".nuevo", "w", encoding="utf-8") as g:
            json.dump(_e.cajas[caja], g)
        os.replace(ruta + ".nuevo", ruta)
    _e.cajas, _e.tocadas = {}, set()


def guion(nombre, afs, *args):
    """Un exportador con su sello: `nombre` es el del sello y args[0], el guion. -> [ok, mensaje]"""
    try:
        # las rutas no cuentan: solo cómo se llama cada archivo
        return con_sello(nombre, [huella_guiones(args[0]), huella_disco(*afs), [os.path.basename(str(a)) for a in args[1:]]],
                         lambda: list(py(os.path.join(HERE, args[0]), *args[1:])))
    except Exception:
        return [False, traceback.format_exc().strip().splitlines()[-1][:160]]
