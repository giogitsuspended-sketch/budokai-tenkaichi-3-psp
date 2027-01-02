"""Lo de scipy.ndimage que usan dibujos_idioma.py, letreros_idioma.py y labelart.py, para imágenes de dos dimensiones. Las cuentas largas, en distancias.c."""
import ctypes, os

import numpy as np

_b = ctypes.CDLL(os.environ.get("BT3_DISTANCIAS") or os.path.join(os.path.dirname(os.path.abspath(__file__)), "distancias.so"))
_p, _i = ctypes.c_void_p, ctypes.c_int64
_b.cercanos.argtypes, _b.cercanos.restype = [_p, _i, _i, _p, _p], _i
_b.etiquetas.argtypes, _b.etiquetas.restype = [_p, _i, _i, _p], _i


def _mascara(m):
    m = np.ascontiguousarray(np.asarray(m) != 0, np.uint8)
    if m.ndim != 2:
        raise ValueError("solo dos dimensiones")
    return m


def distance_transform_edt(m, return_indices=False):
    m = _mascara(m)
    h, w = m.shape
    ind = np.empty((2, h, w), np.int32)
    if m.size and not _b.cercanos(m.ctypes.data, h, w, ind[0].ctypes.data, ind[1].ctypes.data):
        raise MemoryError
    y, x = np.indices((h, w), np.int32)
    d = np.sqrt(((ind[0] - y).astype(np.float64) ** 2) + ((ind[1] - x).astype(np.float64) ** 2))
    return (d, ind) if return_indices else d


def label(m):
    m = _mascara(m)
    lab = np.zeros(m.shape, np.int32)
    n = _b.etiquetas(m.ctypes.data, *m.shape, lab.ctypes.data) if m.size else 0
    if n < 0:
        raise MemoryError
    return lab, int(n)


def find_objects(lab):
    n = int(lab.max()) if lab.size else 0
    y, x = np.nonzero(lab)
    k = lab[y, x] - 1
    a, b = np.full((2, n), 1 << 30), np.full((2, n), -1)
    for e, c in enumerate((y, x)):
        np.minimum.at(a[e], k, c)
        np.maximum.at(b[e], k, c)
    return [tuple(slice(int(a[e, i]), int(b[e, i]) + 1) for e in (0, 1)) if b[0, i] >= 0 else None for i in range(n)]


def maximum_filter(a, tam):
    r = tam // 2
    b = np.pad(a, r, mode="symmetric")
    return np.lib.stride_tricks.sliding_window_view(b, (tam, tam)).max((2, 3))


def binary_dilation(m, structure):
    m, s = np.asarray(m) != 0, np.asarray(structure) != 0
    (h, w), (a, b) = m.shape, s.shape
    g = np.zeros((h + a - 1, w + b - 1), bool)
    for y, x in np.argwhere(s):
        g[y:y + h, x:x + w] |= m
    return g[a // 2:a // 2 + h, b // 2:b // 2 + w]


def binary_erosion(m, structure):
    """Fuera de la imagen no hay nada, como en SciPy."""
    m, s = np.asarray(m) != 0, np.asarray(structure) != 0
    return ~binary_dilation(np.pad(~m, s.shape[0], constant_values=True), s[::-1, ::-1])[s.shape[0]:-s.shape[0], s.shape[0]:-s.shape[0]]
