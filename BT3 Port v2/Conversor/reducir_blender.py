#!/usr/bin/env python3
"""De un Blender de Windows, solo lo que hace falta para sus mallas (Decimate, bmesh, mathutils) sin ventana.

    python reducir_blender.py <carpeta de Blender> <salida>

- blender.exe y las bibliotecas que pide para arrancar van tal cual, sin tocar. Decimate está dentro de blender.exe, no en un archivo aparte.
- De Python, la biblioteca de serie y NumPy. Fuera: complementos, traducciones, tipos de letra, pinceles, perfiles de color y las bibliotecas que solo se
  cargan para dibujar con tarjetas gráficas.
- Las que pide al arrancar y aquí no se usan (vídeo, sonido, Cycles, USD...) no se cambian por otras vacías, aunque funcionaría y ocuparía la mitad:
  Windows Defender toma esas por un virus.
Al acabar compara un Decimate con el de la carpeta entera: si el resultado no es idéntico, error.
Blender es software libre (GPL 3 o posterior): la salida lleva sus licencias y LEEME.txt dice qué se ha quitado y dónde está el código fuente.
Probado con Blender 5.0.1. Escrito por Claude a petición del usuario."""
import glob, os, re, shutil, struct, subprocess, sys, tempfile

PRUEBA = """import heapq, json, math, struct, sys
import bmesh, bpy
import numpy as np
from mathutils import Euler, Vector
from mathutils.bvhtree import BVHTree
assert np.linalg.norm(np.ones(4)) == 2
bm = bmesh.new()
bmesh.ops.create_icosphere(bm, subdivisions=5, radius=1)
for v in bm.verts:
    v.co *= 1 + .15 * math.sin(7 * v.co.x) * math.cos(5 * v.co.y)
me = bpy.data.meshes.new("p")
bm.to_mesh(me)
ob = bpy.data.objects.new("p", me)
bpy.context.collection.objects.link(ob)
r = []
for t, k, x in (("COLLAPSE", "ratio", .07), ("DISSOLVE", "angle_limit", .1)):
    ob.modifiers.clear()
    m = ob.modifiers.new("d", "DECIMATE")
    m.decimate_type = t
    setattr(m, k, x)
    b = bmesh.new()
    b.from_mesh(ob.evaluated_get(bpy.context.evaluated_depsgraph_get()).data)
    bmesh.ops.triangulate(b, faces=b.faces[:])
    bmesh.ops.dissolve_limit(b, angle_limit=.02, verts=b.verts[:], edges=b.edges[:])
    r.append([[list(v.co) for v in b.verts], [[v.index for v in f.verts] for f in b.faces]])
json.dump(r, open(sys.argv[-1], "w"))
"""


def pide(ruta):
    """Las bibliotecas que este programa pide al arrancar."""
    d = open(ruta, "rb").read()
    pe = struct.unpack_from("<I", d, 60)[0]
    n, op = struct.unpack_from("<H", d, pe + 6)[0], struct.unpack_from("<H", d, pe + 20)[0]
    sec = [struct.unpack_from("<4I", d, pe + 24 + op + 40 * i + 8) for i in range(n)]
    en = lambda r: next(r - v + q for s, v, z, q in sec if v <= r < v + max(s, z))  # noqa: E731
    r, tabla = [], struct.unpack_from("<I", d, pe + 24 + 112 + 8)[0]
    a = en(tabla) if tabla else None
    while tabla and (quien := struct.unpack_from("<5I", d, a)[3]):
        r.append(d[en(quien):d.index(b"\0", en(quien))].decode("latin1").lower())
        a += 20
    return r


def probar(carpeta, t, nombre):
    g, s = os.path.join(t, "prueba.py"), os.path.join(t, nombre)
    with open(g, "w") as f:
        f.write(PRUEBA)
    r = subprocess.run([os.path.join(carpeta, "blender.exe"), "-b", "--factory-startup", "-P", g, "--", s], capture_output=True, text=True, timeout=300,
                       env=dict(os.environ, PYTHONDONTWRITEBYTECODE="1"))
    if r.returncode or not os.path.exists(s):
        sys.exit("%s no funciona: %s" % (carpeta, (r.stdout + r.stderr)[-800:]))
    return open(s).read()


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    B, D = map(os.path.abspath, sys.argv[1:])
    if os.path.exists(D):
        sys.exit("ya existe " + D)
    v = next(os.path.basename(x) for x in glob.glob(os.path.join(B, "*")) if re.fullmatch(r"\d+\.\d+", os.path.basename(x)))
    todo = {os.path.basename(p).lower(): p for x in ("*.dll", "blender.shared/*.dll", "blender.exe") for p in glob.glob(os.path.join(B, x))}
    a_ = lambda p: os.path.join(D, os.path.relpath(p, B))  # noqa: E731
    van, mirar = set(), ["blender.exe", "ur_loader.dll", "python3.dll"]       # estas dos se cargan sobre la marcha: nadie las declara
    os.makedirs(os.path.join(D, "blender.shared"))
    while mirar:
        k = mirar.pop()
        if k in van:
            continue
        van.add(k)
        shutil.copy2(todo[k], a_(todo[k]))
        mirar += [q for q in pide(todo[k]) if q in todo]
    with tempfile.TemporaryDirectory() as t:
        for x in glob.glob(os.path.join(B, "blender.shared", "*.manifest")):
            shutil.copy2(x, a_(x))
        fuera = shutil.ignore_patterns
        for x, no in (("blender.crt", ()), ("license", ()),
                      (v + "/python/lib", ("__pycache__", "test", "tests", "venv", "ensurepip", "idlelib", "tkinter", "turtledemo", "lib2to3", "site-packages", "pydoc_data", "unittest")),
                      (v + "/python/lib/site-packages/numpy", ("__pycache__", "tests", "*.pyi", "*.lib", "f2py", "distutils")),
                      (v + "/python/DLLs", ("_test*", "_tkinter*", "tcl*", "tk*", "sqlite3*", "_sqlite3*")),
                      (v + "/scripts/modules", ("__pycache__",))):
            shutil.copytree(os.path.join(B, x), os.path.join(D, x), ignore=fuera(*no))
        for x in glob.glob(os.path.join(B, v, "python/lib/site-packages/numpy.libs")):
            shutil.copytree(x, a_(x))
        shutil.copy2(os.path.join(B, "copyright.txt"), D)
        es = subprocess.run([os.path.join(B, "blender.exe"), "--version"], capture_output=True, text=True).stdout.split("\n")[0].split()[1]
        with open(os.path.join(D, "LEEME.txt"), "w", encoding="utf-8", newline="\r\n") as f:
            f.write("""Blender %s, cut down / Blender %s, reducido

Blender is free software, (c) Blender Foundation and its authors, under the GNU GPL version 3 or later (license/ and copyright.txt).
Source code: https://download.blender.org/source/blender-%s.tar.xz and https://projects.blender.org/blender/blender

This is not the whole program: only what its mesh tools need, without a window. Every file is the original, unmodified. Add-ons, translations, fonts,
brushes, colour profiles and the libraries that are only for graphics cards are left out (Conversor/reducir_blender.py, in this package).
For anything else, get Blender from https://www.blender.org
""" % (es, es, es))
        if probar(B, t, "entero") != probar(D, t, "reducido"):
            sys.exit("el Decimate no sale igual que con el Blender entero")
    for r, ds, _ in os.walk(D):        # lo que la prueba deja compilado lleva las rutas de este PC
        if "__pycache__" in ds:
            ds.remove("__pycache__")
            shutil.rmtree(os.path.join(r, "__pycache__"))
    print("%s: %.0f MB, %d programas y bibliotecas; el Decimate sale igual" % (D, sum(os.path.getsize(os.path.join(r, f)) for r, _, fs in os.walk(D) for f in fs) / 1e6, len(van)))


if __name__ == "__main__":
    main()
