"""Carga rapido.c. `lib()` da la biblioteca, o None si no hay gcc (los exportadores usan entonces numpy, con el mismo resultado).
Se compila una vez por usuario y versión, en la carpeta temporal. Escrito por Claude."""
import ctypes, hashlib, os, subprocess, tempfile

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
_lib = False


def lib():
    global _lib
    if _lib is False:
        _lib = None
        if not os.environ.get("BT3_SIN_C"):
            try:
                _lib = _cargar()
            except (OSError, subprocess.CalledProcessError):
                pass
    return _lib


def usuario():
    """Para las carpetas temporales: el número de usuario, o su nombre en Windows."""
    return str(os.getuid()) if hasattr(os, "getuid") else os.environ.get("USERNAME", "0")


def biblioteca(nombre):
    """`nombre`.c compilado: el .dll o lib*.so que haya al lado (los conversores los traen hechos) o, si no, con gcc en la carpeta temporal.
    (Con «lib» delante: a un rapido.so, Python lo tomaría por este mismo módulo, antes que rapido.py.)"""
    for hecha in (nombre + ".dll" if os.name == "nt" else "lib" + nombre + ".so",):
        if os.path.exists(os.path.join(HERE, hecha)):
            return ctypes.CDLL(os.path.join(HERE, hecha))
    fuente = os.path.join(HERE, nombre + ".c")
    with open(fuente, "rb") as f:
        clave = hashlib.sha256(f.read()).hexdigest()[:16]
    carpeta = os.path.join(tempfile.gettempdir(), "bt3_exportador_" + usuario())
    os.makedirs(carpeta, mode=0o700, exist_ok=True)
    if hasattr(os, "getuid") and os.stat(carpeta).st_uid != os.getuid():
        raise OSError("la carpeta temporal es de otro usuario")
    so = os.path.join(carpeta, "%s_%s.so" % (nombre, clave))
    if not os.path.exists(so):
        parcial = "%s.%d" % (so, os.getpid())
        subprocess.run(["gcc", "-O2", "-ffp-contract=off", "-shared", "-fPIC", "-o", parcial, fuente, "-lm"], check=True,
                       stderr=subprocess.DEVNULL)
        os.replace(parcial, so)
    return ctypes.CDLL(so)


def _cargar():
    b = biblioteca("rapido")
    p, i, d = ctypes.c_void_p, ctypes.c_int64, ctypes.c_double
    b.pintar.argtypes, b.pintar.restype = [p, p, p, i, i, i, i, i, i, d, i, p, p], None
    b.cubre.argtypes, b.cubre.restype = [p, i, p, p, i, d, d, d, d, p], None
    b.rayos.argtypes, b.rayos.restype = [p, p, i, p, p, p, i, p, p, p], None
    b.cercano.argtypes, b.cercano.restype = [p, i, p, i, p, p], None
    b.cercano4.argtypes, b.cercano4.restype = [p, i, p, i, p], None
    b.vista.argtypes, b.vista.restype = [p, i, i, d, p, p], None
    b.tramar.argtypes, b.tramar.restype = [p, i, i, p, i, p, p], None
    b.un_rayo.argtypes, b.un_rayo.restype = [p, p, p, p, p, p, i, d, p], i
    return b


def _seguidos(*m, tipo=np.float64):
    return [np.ascontiguousarray(x, dtype=tipo) for x in m]


def mas_cercano(a, b):
    """Para cada punto de `a` (n x 3), el más cercano de `b` (m x 3): (su número, la distancia al cuadrado)."""
    c = lib()
    if c is None or not len(b):
        n = [((a[i:i + 4096, None] - b[None]) ** 2).sum(-1) for i in range(0, len(a), 4096)]
        return np.concatenate([x.argmin(1) for x in n]), np.concatenate([x.min(1) for x in n])
    a, b = _seguidos(a, b)
    cual, dist = np.empty(len(a), np.int64), np.empty(len(a))
    c.cercano(a.ctypes.data, len(a), b.ctypes.data, len(b), cual.ctypes.data, dist.ctypes.data)
    return cual, dist


def color_cercano(a, b):
    """Lo mismo con colores enteros de cuatro números; solo el número."""
    c = lib()
    if c is None:
        return np.concatenate([((a[i:i + 4096, None] - b[None]) ** 2).sum(-1).argmin(1) for i in range(0, len(a), 4096)])
    a, b = _seguidos(a, b, tipo=np.int64)
    cual = np.empty(len(a), np.int64)
    c.cercano4(a.ctypes.data, len(a), b.ctypes.data, len(b), cual.ctypes.data)
    return cual


def rayos(o, d, p0, e1, e2):
    """Cada rayo (o, d) contra cada triángulo: (u, v, t), de n x m."""
    c = lib()
    if c is None:
        o, d = o[:, None], d[:, None]
        p = np.cross(d, e2[None])
        det = (e1[None] * p).sum(-1)
        det = np.where(abs(det) < 1e-9, 1e-9, det)
        s = o - p0[None]
        u = (s * p).sum(-1) / det
        q = np.cross(s, e1[None])
        v = (d * q).sum(-1) / det
        t = (e2[None] * q).sum(-1) / det
        return u, v, np.where((u >= -1e-6) & (v >= -1e-6) & (u + v <= 1 + 1e-6) & (t > 0), t, np.inf)
    n, m = len(o), len(p0)
    o, d, p0, e1, e2 = _seguidos(np.broadcast_to(o, (n, 3)), np.broadcast_to(d, (n, 3)), p0, e1, e2)
    u, v, t = np.empty((n, m)), np.empty((n, m)), np.empty((n, m))
    c.rayos(*(x.ctypes.data for x in (o, d)), n, *(x.ctypes.data for x in (p0, e1, e2)), m, *(x.ctypes.data for x in (u, v, t)))
    return u, v, t
