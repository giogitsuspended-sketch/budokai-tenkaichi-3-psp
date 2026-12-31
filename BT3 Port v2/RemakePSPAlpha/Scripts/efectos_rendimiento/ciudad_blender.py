"""Simplifica lo lejano de un escenario, pieza a pieza (Blender 5; lo llama la receta de ciudad_lejos.py):

    blender -b --factory-startup -P ciudad_blender.py -- lejos_<NN>.json hecho_<NN>.json

Cada pieza suelta (un edificio, un trozo de suelo) se reduce con el modificador Decimate a varias proporciones. Donde el resultado, visto desde
la cámara más cercana posible, se separa de la original más de FORMA píxeles, corre la textura más de TEXTURA píxeles o cambia el color de los
vértices más de COLOR (de 128), se protegen esos vértices y se repite. Vale la que cumple en todas partes con menos triángulos. Claude para mofazz.
"""
import bmesh, bpy, collections, json, math, os, random, sys
from mathutils import Vector
from mathutils.bvhtree import BVHTree

FORMA = float(os.environ.get("FORMA", 1.0))
TEXTURA = float(os.environ.get("TEXTURA", 2.0))
COLOR = float(os.environ.get("COLOR", 14))
CAMARA = 60.0          # m del centro: hasta donde se cuenta que llega la cámara de pelea
PX = 1.9209821 * 136   # píxeles por metro a 1 m


def piezas(tris):
    """Los triángulos, por componentes que comparten posiciones."""
    padre = {}

    def raiz(a):
        while padre[a] != a:
            padre[a] = padre[padre[a]]
            a = padre[a]
        return a
    for _, tr in tris:
        k = [tuple(v[:3]) for v in tr]
        for p in k:
            padre.setdefault(p, p)
        for p in k[1:]:
            padre[raiz(p)] = raiz(k[0])
    g = collections.OrderedDict()
    for t in tris:
        g.setdefault(raiz(tuple(t[1][0][:3])), []).append(t)
    return list(g.values())


def malla(pieza):
    bm = bmesh.new()
    uv, col = bm.loops.layers.uv.new("uv"), bm.loops.layers.float_color.new("col")
    vs = {}
    for t, tr in pieza:
        ps = [tuple(v[:3]) for v in tr]
        for intento in range(2):
            try:
                f = bm.faces.new([vs.setdefault(p, None) or vs.__setitem__(p, bm.verts.new([c * .1 for c in p])) or vs[p] for p in ps]
                                 if intento == 0 else [bm.verts.new([c * .1 for c in p]) for p in ps])
                break
            except ValueError:      # la misma cara dos veces (una por cada lado): con vértices propios
                continue
        f.material_index = t
        for l, v in zip(f.loops, tr):
            l[uv].uv = v[7:9]
            l[col] = [c / 128 for c in v[3:7]]
    return bm


def lista(bm):
    """[(textura, [(x, y, z, color, uv)] x 3)] en metros."""
    uv, col = bm.loops.layers.uv["uv"], bm.loops.layers.float_color["col"]
    return [(f.material_index, [(l.vert.co.copy(), Vector(l[col]), l[uv].uv.copy()) for l in f.loops]) for f in bm.faces if f.calc_area() > 1e-6]


def muestras(caras):
    rnd = random.Random(1)
    for t, c in caras:
        a, b, d = (x[0] for x in c)
        n = min(24, 4 + int(((b - a).cross(d - a)).length / 2 / 40))
        ws = [(.98, .01, .01), (.01, .98, .01), (.01, .01, .98), (1 / 3,) * 3]
        for _ in range(n - 4):
            r, s = sorted((rnd.random(), rnd.random()))
            ws.append((r, s - r, 1 - s))
        area, auv = ((b - a).cross(d - a)).length, abs((c[1][2] - c[0][2]).cross(c[2][2] - c[0][2]))
        dens = math.sqrt(auv / area) if area > 0 else 0
        for w in ws:
            yield (t, sum((x[0] * k for x, k in zip(c, w)), Vector((0, 0, 0))), sum((x[1] * k for x, k in zip(c, w)), Vector((0, 0, 0, 0))),
                   sum((x[2] * k for x, k in zip(c, w)), Vector((0, 0))), dens, c)


def arboles(caras):
    por = collections.defaultdict(list)
    for t, c in caras:
        por[t].append(c)
    return {t: (cs, BVHTree.FromPolygons([x[0] for c in cs for x in c], [(3 * i, 3 * i + 1, 3 * i + 2) for i in range(len(cs))])) for t, cs in por.items()}


def pesos(p, c):
    a, b, d = (x[0] for x in c)
    n = (b - a).cross(d - a)
    q = n.length_squared
    if q == 0:
        return 1, 0, 0
    v, w = (p - a).cross(d - a).dot(n) / q, (b - a).cross(p - a).dot(n) / q
    return 1 - v - w, v, w


def fallos(vieja, av, nueva):
    """Las posiciones de la vieja donde la nueva se ve distinta desde la zona de pelea."""
    an, malos = arboles(nueva), set()
    for t, p, col, uv, dens, cara in muestras(vieja):
        d = max(20, math.hypot(p.x, p.z) - CAMARA)
        bien = False
        if t in an:
            cs, arb = an[t]
            for q, _, i, _ in arb.find_nearest_range(p, FORMA * d / PX):
                w = pesos(q, cs[i])
                u = sum((x[2] * k for x, k in zip(cs[i], w)), Vector((0, 0)))
                c = sum((x[1] * k for x, k in zip(cs[i], w)), Vector((0, 0, 0, 0)))
                if (u - uv).length <= dens * TEXTURA * d / PX + 1e-4 and max(abs(a - b) for a, b in zip(c, col)) * 128 <= COLOR:
                    bien = True
                    break
        if not bien:
            malos.update(x[0].copy().freeze() for x in cara)
    for t, p, _, _, _, _ in muestras(nueva):
        d = max(20, math.hypot(p.x, p.z) - CAMARA)
        if t not in av or av[t][1].find_nearest(p, FORMA * d / PX)[0] is None:
            if t not in av:
                return None
            i = av[t][1].find_nearest(p)[2]
            malos.update(x[0].copy().freeze() for x in av[t][0][i])
    return malos


def colapsada(bm, k, guardar):
    me = bpy.data.meshes.new("p")
    bm.to_mesh(me)
    ob = bpy.data.objects.new("p", me)
    bpy.context.collection.objects.link(ob)
    m = ob.modifiers.new("d", "DECIMATE")
    m.ratio, m.use_collapse_triangulate = k, True
    if guardar:
        g = ob.vertex_groups.new(name="g")
        g.add([v.index for v in me.vertices if v.co.copy().freeze() in guardar], 1.0, "REPLACE")
        m.vertex_group, m.vertex_group_factor, m.invert_vertex_group = "g", 1000, INVERTIR
    ev = ob.evaluated_get(bpy.context.evaluated_depsgraph_get())
    b = bmesh.new()
    b.from_mesh(ev.to_mesh())
    ev.to_mesh_clear()
    bpy.data.objects.remove(ob)
    bpy.data.meshes.remove(me)
    bmesh.ops.triangulate(b, faces=b.faces[:])
    return b


INVERTIR = True        # con invertir, el peso 1 es «no tocar»


def reducida(bm, vieja):
    av, mejor, n = arboles(vieja), vieja, len(bm.faces)
    if n < 4:
        return mejor
    for k in (.1, .2, .3, .4, .5, .6, .7, .8, .9):
        if n * k >= len(mejor):
            break
        guardar = set()
        for _ in range(10):
            c = colapsada(bm, k, guardar)
            x = lista(c)
            c.free()
            if not 0 < len(x) < len(mejor):
                break
            malos = fallos(vieja, av, x)
            if malos == set():
                mejor = x
                break
            if malos is None or malos <= guardar:
                break
            guardar |= malos
            if len(guardar) >= len(bm.verts) * .98:
                break
        if len(mejor) < n:
            break
    return mejor


def main():
    ent, sal = sys.argv[sys.argv.index("--") + 1:][:2]
    tris = json.load(open(ent))
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o)
    out, fuera, n0 = [], 0, len(tris)
    grupos = piezas(tris)
    for pieza in grupos:
        bm = malla(pieza)
        vieja = lista(bm)
        if not vieja:
            continue
        ps = [x[0] for _, c in vieja for x in c]
        lo, hi = (Vector([f(p[k] for p in ps) for k in range(3)]) for f in (min, max))
        d = max(20, min(math.hypot(p.x, p.z) for p in ps) - CAMARA)
        if (hi - lo).length * PX / d < 1.5:
            fuera += len(vieja)
            continue
        out += reducida(bm, vieja)
        bm.free()
    json.dump([[t, [[*(x * 10 for x in p), *(max(0, a * 128) for a in c), *u] for p, c, u in cs]] for t, cs in out], open(sal, "w"))
    print("RESULTADO %s: %d piezas, %d -> %d triángulos (%d de piezas invisibles)" % (os.path.basename(sal), len(grupos), n0, len(out), fuera))


main()
