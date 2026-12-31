#!/usr/bin/env python3
"""Hornea los edificios, torres y cúpulas sencillos de Kami's Lookout (escenario 5) a partir de lo que acaba de exportar export_psp_mapa.py.
Lo llama exportar_todo.py antes de export_psp_impostores.py, que es quien los pone en e05_obj.bin.

    python3 hornear_templo.py <carpeta de assets> <BT3Assets/impostores/templo> [--otra-vez]

Son los guiones de Scripts/laboratorio_ps2/impostor_templo, que se escribieron para Blender. Aquí corren sin él: solo usaban su lector de
imágenes y su trazador de rayos, y este archivo pone los dos con numpy. Tarda unos minutos. Si ya están horneados, no hace nada.
"""
import os, runpy, subprocess, sys, types
import ctypes

import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import rapido  # noqa: E402

GUIONES = os.path.join(HERE, "..", "laboratorio_ps2", "impostor_templo")
SALIDAS = ("baja.npz", "atlas.npy", "torres/baja.npz", "torres/atlas.npy")


class Vector(np.ndarray):
    """Lo que se usa de mathutils.Vector."""
    def __new__(cls, v):
        return np.asarray(v, float).view(cls)

    def normalized(self):
        n = float(np.sqrt(self @ self))
        return self / n if n > 0 else self


class BVHTree:
    """BVHTree.FromPolygons y ray_cast: el triángulo más cercano, por las dos caras."""
    CELDA = 0.6

    @classmethod
    def FromPolygons(cls, vertices, caras):
        b = cls()
        p = np.asarray(vertices, float)[np.asarray(caras)]
        b.a, b.e1, b.e2 = p[:, 0], p[:, 1] - p[:, 0], p[:, 2] - p[:, 0]
        b.centro = p.mean(1)
        b.radio = np.sqrt(((p - b.centro[:, None]) ** 2).sum(2).max(1)) + 1e-6
        b.cerca = {}
        b.a, b.e1, b.e2 = (np.ascontiguousarray(x) for x in (b.a, b.e1, b.e2))
        b.sitios = [x.ctypes.data for x in (b.a, b.e1, b.e2)]
        return b

    def _candidatos(self, o, d, lejos):
        # los triángulos cuya esfera toca el rayo; la lista de cada tramo (origen y rumbo por celdas) se guarda
        k = (tuple(np.floor(o / self.CELDA).astype(int)), tuple(np.round(d * 12).astype(int)), int(lejos / self.CELDA) + 1)
        r = self.cerca.get(k)
        if r is None:
            # márgenes: media diagonal de la celda y lo que se abre el rumbo redondeado
            oc = (np.array(k[0]) + .5) * self.CELDA
            dc = np.array(k[1], float)
            dc /= np.linalg.norm(dc)
            L = k[2] * self.CELDA
            v = self.centro - oc
            t = np.clip(v @ dc, 0, L)
            q = np.sqrt(((v - t[:, None] * dc) ** 2).sum(1))
            r = np.nonzero(q <= self.radio + self.CELDA * .87 + (t + self.radio + self.CELDA) * .16)[0]
            self.cerca[k] = r
        return r

    def ray_cast(self, o, d, lejos=1e9):
        o, d = np.asarray(o, float), np.asarray(d, float)
        d = d / np.sqrt(d @ d)
        i = self._candidatos(o, d, lejos)
        if not len(i):
            return None, None, None, None
        c = rapido.lib()
        if c:
            t, o, d = ctypes.c_double(), np.ascontiguousarray(o), np.ascontiguousarray(d)
            k = c.un_rayo(o.ctypes.data, d.ctypes.data, *self.sitios, i.ctypes.data, len(i), lejos, ctypes.addressof(t))
            return (None,) * 4 if k < 0 else (Vector(o + d * t.value), None, int(i[k]), t.value)
        e1, e2, s = self.e1[i], self.e2[i], o - self.a[i]
        px = d[1] * e2[:, 2] - d[2] * e2[:, 1]
        py = d[2] * e2[:, 0] - d[0] * e2[:, 2]
        pz = d[0] * e2[:, 1] - d[1] * e2[:, 0]
        det = e1[:, 0] * px + e1[:, 1] * py + e1[:, 2] * pz
        with np.errstate(divide="ignore", invalid="ignore"):
            u = (s[:, 0] * px + s[:, 1] * py + s[:, 2] * pz) / det
            qx = s[:, 1] * e1[:, 2] - s[:, 2] * e1[:, 1]
            qy = s[:, 2] * e1[:, 0] - s[:, 0] * e1[:, 2]
            qz = s[:, 0] * e1[:, 1] - s[:, 1] * e1[:, 0]
            v = (d[0] * qx + d[1] * qy + d[2] * qz) / det
            t = (e2[:, 0] * qx + e2[:, 1] * qy + e2[:, 2] * qz) / det
        t = np.where((u >= -1e-7) & (v >= -1e-7) & (u + v <= 1 + 1e-7) & (t >= 0) & (t <= lejos), t, np.inf)
        k = int(t.argmin())
        if not np.isfinite(t[k]):
            return None, None, None, None
        return Vector(o + d * t[k]), None, int(i[k]), float(t[k])


def imagen(ruta):
    a = np.asarray(Image.open(ruta).convert("RGBA"), np.float32)[::-1] / 255.
    return types.SimpleNamespace(size=(a.shape[1], a.shape[0]), pixels=a.ravel(), colorspace_settings=types.SimpleNamespace(name=""), alpha_mode="")


def main():
    if len(sys.argv) < 3:
        raise SystemExit(__doc__)
    assets, templo = (os.path.abspath(x) for x in sys.argv[1:3])
    if "--otra-vez" not in sys.argv and all(os.path.exists(os.path.join(templo, f)) for f in SALIDAS):
        print("templo: ya estaba horneado")
        return
    os.makedirs(os.path.join(templo, "torres"), exist_ok=True)
    os.environ["BT3_ASSETS"], os.environ["BT3_TEMPLO"] = assets, templo
    bpy = types.ModuleType("bpy")
    bpy.data = types.SimpleNamespace(images=types.SimpleNamespace(load=imagen))
    mu, bv = types.ModuleType("mathutils"), types.ModuleType("mathutils.bvhtree")
    mu.Vector, mu.bvhtree, bv.BVHTree = Vector, bv, BVHTree
    sys.modules.update({"bpy": bpy, "mathutils": mu, "mathutils.bvhtree": bv})
    sys.dont_write_bytecode = True
    # el templo y las torres no dependen uno de otro: cada mitad en un proceso
    otra, partes = None, []
    if "--parte" in sys.argv:       # a share of the temple's pieces, for the main one to collect (impostor_templo/hornear.py)
        k = sys.argv[sys.argv.index("--parte") + 1]
        os.environ["BT3_PARTE"] = k
        fin = os.path.join(templo, "parte%s." % k.split("/")[0])
        try:
            runpy.run_path(os.path.join(GUIONES, "hornear.py"), run_name="__main__")
        except SystemExit as e:
            open(fin + ("mal" if e.code else "listo"), "w").close()
        except BaseException:
            open(fin + "mal", "w").close()
            raise
        return
    if "--torres" not in sys.argv:
        otra = subprocess.Popen([sys.executable, "-B", os.path.abspath(__file__), assets, templo, "--torres"], stdout=subprocess.DEVNULL)
    for g in ("saca", "hornear") if otra else ("saca_torres", "hornear_torres"):
        print("==", g, flush=True)
        if g == "hornear":
            n = min(4, max(1, (os.cpu_count() or 1) // 2))
            for f in os.listdir(templo):
                if f.startswith("parte"):
                    os.remove(os.path.join(templo, f))
            os.environ["BT3_PARTE"] = "0/%d" % n
            partes = [subprocess.Popen([sys.executable, "-B", os.path.abspath(__file__), assets, templo, "--otra-vez", "--parte", "%d/%d" % (k, n)],
                                       stdout=subprocess.DEVNULL) for k in range(1, n)]
        runpy.run_path(os.path.join(GUIONES, g + ".py"), run_name="__main__")
    for x in partes:
        x.wait()
    for f in os.listdir(templo) if partes else ():
        if f.startswith("parte"):
            os.remove(os.path.join(templo, f))
    if otra and otra.wait() != 0:
        raise SystemExit("las torres no se han podido hornear")


if __name__ == "__main__":
    main()
