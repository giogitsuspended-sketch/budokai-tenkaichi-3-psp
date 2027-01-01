"""La forma de los modelos de lejos de un escenario, a partir de los del juego (Blender 5; lo llama lejanos.sh):

    blender -b --factory-startup -P objetos_blender.py -- <modelo>.ent.json <modelo>.json

Solo la forma: la imagen se hornea después en una sola capa (lejanos.py). Las piezas sueltas que sobresalen menos de JUNTAS metros de otra superficie se
quitan y quedan pintadas en ella: de lejos, los 16 bits de profundidad de la PSP no las distinguen y parpadeaban. El resto pasa por Decimate (colapso por error
cuadrático) y vale lo que se aparta menos de FORMA píxeles, en los dos sentidos, a la distancia de cambio. Claude para mofazz.
"""
import bmesh, bpy, json, math, os, random, sys
from mathutils import Vector
from mathutils.bvhtree import BVHTree

FORMA = float(os.environ.get("FORMA", 2.0))
JUNTAS = float(os.environ.get("JUNTAS", 0.45))
PX = 1.9209821 * 136   # píxeles por metro a 1 m


def malla(tris):
    bm, vs = bmesh.new(), {}
    for t in tris:
        try:
            bm.faces.new([vs.get(k) or vs.setdefault(k, bm.verts.new(k)) for k in (tuple(round(x, 3) for x in p) for p in t)])
        except ValueError:      # degenerada, o la misma cara por el otro lado
            pass
    bm.normal_update()
    return bm


def caras(bm):
    return [[v.co.copy() for v in f.verts] for f in bm.faces if f.calc_area() > 1e-6]


def arbol(cs):
    return BVHTree.FromPolygons([p for c in cs for p in c], [(3 * i, 3 * i + 1, 3 * i + 2) for i in range(len(cs))])


def muestras(cs, paso):
    rnd = random.Random(1)
    for i, (a, b, c) in enumerate(cs):
        n = min(60, 3 + int((b - a).cross(c - a).length / 2 / paso ** 2))
        for w in [(.96, .02, .02), (.02, .96, .02), (.02, .02, .96), (.5, .5, 0), (0, .5, .5), (.5, 0, .5), (1 / 3,) * 3]:
            yield i, a * w[0] + b * w[1] + c * w[2]
        for _ in range(n):
            r, s = sorted((rnd.random(), rnd.random()))
            yield i, a * r + b * (s - r) + c * (1 - s)


def piezas(bm):
    quedan, out = set(bm.faces), []
    while quedan:
        pila, g = [quedan.pop()], []
        while pila:
            f = pila.pop()
            g.append(f)
            for v in f.verts:
                for x in v.link_faces:
                    if x in quedan:
                        quedan.discard(x)
                        pila.append(x)
        out.append(g)
    return out


def pintadas(bm, juntas):
    """Quita las piezas pegadas a otra mayor (a menos de `juntas` de ella en todas partes). Devuelve cuántos triángulos."""
    n = 0
    for g in sorted(piezas(bm), key=lambda g: sum(f.calc_area() for f in g)):
        suyas = set(g)
        otras = [[v.co.copy() for v in f.verts] for f in bm.faces if f not in suyas]
        if not otras or sum(f.calc_area() for f in g) > sum((b - a).cross(c - a).length / 2 for a, b, c in otras):
            continue
        a = arbol(otras)
        if all(a.find_nearest(p, juntas)[0] is not None for _, p in muestras([[v.co.copy() for v in f.verts] for f in g], .5)):
            n += len(g)
            bmesh.ops.delete(bm, geom=g, context="FACES")
    return n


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
        m.vertex_group, m.vertex_group_factor, m.invert_vertex_group = "g", 1000, True
    ev = ob.evaluated_get(bpy.context.evaluated_depsgraph_get())
    b = bmesh.new()
    b.from_mesh(ev.to_mesh())
    ev.to_mesh_clear()
    bpy.data.objects.remove(ob)
    bpy.data.meshes.remove(me)
    bmesh.ops.triangulate(b, faces=b.faces[:])
    return b


def malos(vieja, av, puntos, nueva, r, paso):
    an, m = arbol(nueva), set()
    for i, p in puntos:
        if an.find_nearest(p, r)[0] is None:
            m.update(x.copy().freeze() for x in vieja[i])
    for _, p in muestras(nueva, paso):
        if av.find_nearest(p, r)[0] is None:
            m.update(x.copy().freeze() for x in vieja[av.find_nearest(p)[2]])
    return m


def reducida(bm, r, paso):
    vieja = caras(bm)
    av, puntos, mejor = arbol(vieja), list(muestras(vieja, paso)), vieja
    p = bm.copy()
    bmesh.ops.dissolve_limit(p, angle_limit=math.radians(1), verts=p.verts[:], edges=p.edges[:])
    bmesh.ops.triangulate(p, faces=p.faces[:])
    n = len(p.faces)
    metas, m = [], max(16.0, n * .06)
    while m < n:
        metas.append(m)
        m *= 1.07
    for k in [m / n for m in metas]:
        if n * k >= len(mejor):
            break
        guardar = set()
        for _ in range(8):
            c = colapsada(p, k, guardar)
            x = caras(c)
            c.free()
            if not x:
                break
            m = malos(vieja, av, puntos, x, r, paso)
            if not m and len(x) < len(mejor):
                mejor = x       # sin parar: con otra proporción puede salir con menos
            if not m or m <= guardar:
                break
            guardar |= m
    return min(mejor, caras(p), key=len)


def carcasa(cs, tam):
    """Una sola superficie cerrada alrededor de lo pequeño (coches): por dentro tienen asientos, ruedas y chapas a unos centímetros, y de lejos se pelean por
    el mismo píxel. Se quitan los cubos desde los que se sale recto, por los lados o por arriba, sin tocar nada; el borde de lo que queda se pega a la malla."""
    z = tam / 62
    a = arbol(cs)
    ps = [p for c in cs for p in c]
    lo = Vector([min(p[k] for p in ps) - z * .5 for k in range(3)])
    N = [int((max(p[k] for p in ps) - lo[k]) / z) + 1 for k in range(3)]
    dirs = [Vector(d) for d in ((1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1), (0, 1, 0))]
    lleno = {(i, j, k) for i in range(N[0]) for j in range(N[1]) for k in range(N[2])
             if all(a.ray_cast(lo + Vector((i + .5, j + .5, k + .5)) * z, d)[0] is not None for d in dirs)}
    bm, vs = bmesh.new(), {}
    v = lambda q: vs.get(q) or vs.setdefault(q, bm.verts.new(lo + Vector(q) * z))
    for q in lleno:
        for e in range(3):
            for s in (0, 1):
                if tuple(q[x] + (2 * s - 1) * (x == e) for x in range(3)) not in lleno:
                    b, c = (e + 1) % 3, (e + 2) % 3
                    r = [tuple(q[x] + (s if x == e else o[0] if x == b else o[1]) for x in range(3)) for o in ((0, 0), (1, 0), (1, 1), (0, 1))]
                    bm.faces.new([v(y) for y in (r if s else r[::-1])])
    for _ in range(3):
        bmesh.ops.smooth_vert(bm, verts=bm.verts[:], factor=.5, use_axis_x=True, use_axis_y=True, use_axis_z=True)
    for x in bm.verts:
        q = a.find_nearest(x.co, z * 1.6)[0]
        if q is not None:
            x.co = q
    bmesh.ops.triangulate(bm, faces=bm.faces[:])
    bmesh.ops.remove_doubles(bm, verts=bm.verts[:], dist=z * .05)
    return bm


def hacia_fuera(cs, poco):
    """Cada cara, mirando al lado desde el que se ve; sin las que se ven desde menos de `poco` (0..1) de las direcciones: lo de dentro y lo de debajo."""
    a, out = arbol(cs), []
    dirs = [Vector((math.cos(t) * math.cos(h), math.sin(h), math.sin(t) * math.cos(h))) for h in (.02, .3, .7, 1.2) for t in [math.pi * (i + h) / 6 for i in range(12)]]
    for c in cs:
        n = (c[1] - c[0]).cross(c[2] - c[0]).normalized()
        ve, todas = [0, 0], [0, 0]
        for w in ((1 / 3,) * 3, (.8, .1, .1), (.1, .8, .1), (.1, .1, .8)):
            p = c[0] * w[0] + c[1] * w[1] + c[2] * w[2]
            for d in dirs:
                s = d.dot(n)
                if abs(s) > .03:
                    todas[s < 0] += 1
                    ve[s < 0] += a.ray_cast(p + n * (.003 if s > 0 else -.003), d)[0] is None
        if max(v / max(1, t) for v, t in zip(ve, todas)) > poco and (n.y if ve[0] >= ve[1] else -n.y) > -.7:      # ni lo de debajo
            out.append(c if ve[0] >= ve[1] else [c[0], c[2], c[1]])
    return out


def main():
    ent, sal = sys.argv[sys.argv.index("--") + 1:]
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o)
    o = json.load(open(ent))
    n = len(o["tris"])
    ps = [Vector(p) for t in o["tris"] for p in t]
    tam = (Vector([max(p[k] for p in ps) for k in range(3)]) - Vector([min(p[k] for p in ps) for k in range(3)])).length
    r, q = FORMA * o["d"] / PX, 0
    vistas = hacia_fuera(caras(malla(o["tris"])), .02)
    bm, chico = None, tam < 8
    if chico:
        bm = carcasa(caras(malla(o["tris"])), tam)
        a, ps = arbol(caras(bm)), [p for _, p in muestras(hacia_fuera(vistas, .15), .2)]
        chico = sum(a.find_nearest(p, tam / 25)[0] is not None for p in ps) > .97 * len(ps)       # una sombrilla o una mesa no son macizas: como lo demás
    if not chico:
        bm = malla(vistas)
        q = pintadas(bm, min(JUNTAS, tam * .018))
    x = hacia_fuera(reducida(bm, r * (1.6 if chico else 1), .25 if chico else max(.7 if tam >= 8 else .25, tam / 45)), .02)
    json.dump([[list(p) for p in c] for c in x], open(sal + ".tmp", "w"))
    os.replace(sal + ".tmp", sal)
    print("RESULTADO %s: %d -> %d triángulos; %.2f m de error a %.0f m; %d pintados" % (o["nombre"], n, len(x), FORMA * o["d"] / PX, o["d"], q))


main()
