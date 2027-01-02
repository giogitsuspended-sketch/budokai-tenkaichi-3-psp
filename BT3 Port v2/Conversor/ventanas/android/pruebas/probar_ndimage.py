"""El scipy/ndimage.py del APK contra SciPy de verdad: python probar_ndimage.py <distancias.dll o .so>. Necesita NumPy y SciPy."""
import importlib.util, os, sys
import numpy as np
from scipy import ndimage as de_verdad

os.environ["BT3_DISTANCIAS"] = os.path.abspath(sys.argv[1])
ruta = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "python", "scipy", "ndimage.py")
e = importlib.util.spec_from_file_location("mini", ruta)
mini = importlib.util.module_from_spec(e)
e.loader.exec_module(mini)
r = np.random.default_rng(1)
for k in range(600):
    h, w = r.integers(1, 90, 2)
    m = r.random((h, w)) < r.choice([0.02, 0.3, 0.5, 0.8, 0.98])
    if k % 3 == 0:          # manchas grandes, como las letras
        m = de_verdad.binary_dilation(m & (r.random((h, w)) < 0.03), iterations=3)
    if m.all():
        m[h // 2, w // 2] = False
    a, ia = de_verdad.distance_transform_edt(m, return_indices=True)
    b, ib = mini.distance_transform_edt(m, return_indices=True)
    assert (a == b).all() and (ia == ib).all(), "distance_transform_edt"
    (la, na), (lb, nb) = de_verdad.label(m), mini.label(m)
    assert na == nb and (la == lb).all(), "label"
    assert de_verdad.find_objects(la) == mini.find_objects(lb), "find_objects"
    assert (de_verdad.maximum_filter(a, 3) == mini.maximum_filter(a, 3)).all(), "maximum_filter"
    n = int(r.integers(1, 5))
    y, x = np.mgrid[-n:n + 1, -n:n + 1]
    d = x * x + y * y <= n * n + n * 0.5
    assert (de_verdad.binary_dilation(m, structure=d) == mini.binary_dilation(m, d)).all(), "binary_dilation"
    assert (de_verdad.binary_erosion(m, structure=d) == mini.binary_erosion(m, d)).all(), "binary_erosion"
print("igual que SciPy en 600 imágenes")
