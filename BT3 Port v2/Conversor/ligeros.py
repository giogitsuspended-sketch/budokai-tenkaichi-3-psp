#!/usr/bin/env python3
"""The light shadows («Low») and the light stages («Map Quality: Low»), with the Decimate of Blender. The converter calls it; on its own:

    python ligeros.py sombras <assets> <work folder>
    python ligeros.py mapas <PZS3US1.AFS> <data/stages> <work folder> <data/stages_low>

It does the same as Scripts/sombras/sombras.sh and Scripts/mapas_ligeros/*.sh, without a shell: Windows has none. Blender is the cut-down one of the
package (blender/, reducir_blender.py) or the one in BLENDER=<blender.exe>. Everything comes from the user's own disc: the package carries no results.
The game does without these files, so a failure here is reported and does not stop the conversion. Escrito por Claude a petición del usuario."""
import concurrent.futures, hashlib, os, re, shutil, subprocess, sys

AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.dirname(AQUI)
GUIONES = os.path.join(RAIZ, "RemakePSPAlpha", "Scripts")
BLENDER = os.environ.get("BLENDER") or os.path.join(RAIZ, "blender", "blender.exe")
COMPROBAR = os.environ.get("BT3_COMPROBAR") or os.path.join(RAIZ, "blender", "comprobar.exe")
HILOS = max(1, min(8, os.cpu_count() or 1))
MODELO = re.compile(r"(c\d+_n\d|o\d+|p\d+_[rkm]\d+(t\d*)?)\.bin$")
ESCENARIOS = 35
VUELTAS = 2
# 3 px of shape, 8 of texture and 40 (of 128) of colour, seen from the fighting area
TOLERANCIAS = {"FORMA": "3", "TEXTURA": "8", "COLOR": "40"}


class NoSale(Exception):
    pass


def hay():
    return os.path.isfile(BLENDER) and os.path.isfile(COMPROBAR)


def _corre(orden, **entorno):
    p = subprocess.run(orden, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, encoding="utf-8", errors="replace",
                       env=dict(os.environ, PYTHONDONTWRITEBYTECODE="1", PYTHONIOENCODING="utf-8", OMP_NUM_THREADS="1", OPENBLAS_NUM_THREADS="1", **entorno), creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
    return p.returncode, p.stdout


def _blender(guion, *args, **entorno):
    # without the user's own Blender settings and add-ons
    return _corre([BLENDER, "-b", "-t", "1", "--factory-startup", "-P", guion, "--", *args], **entorno)


def _python(guion, *args):
    n, t = _corre([sys.executable, "-B", guion, *args])
    if n:
        raise NoSale("%s %s: %s" % (os.path.basename(guion), " ".join(map(os.path.basename, args)), t[-600:]))
    return t


def _todos(f, cosas, va=lambda k, n: None):
    """f of each thing, several at once. Whatever fails, fails here."""
    cosas = list(cosas)
    with concurrent.futures.ThreadPoolExecutor(HILOS) as p:
        van = [p.submit(f, x) for x in cosas]
        for k, r in enumerate(concurrent.futures.as_completed(van)):
            r.result()
            va(k + 1, len(cosas))
        return [r.result() for r in van]


def _huella(*archivos):
    h = hashlib.sha1()
    for a in archivos:
        with open(a, "rb") as f:
            h.update(f.read())
    return h.hexdigest()


def _hecho(sello, huella):
    try:
        with open(sello, encoding="utf-8") as f:
            return f.read() == huella
    except OSError:
        return False


def _anotar(sello, huella):
    with open(sello, "w", encoding="utf-8") as f:
        f.write(huella)


def sombras(assets, trabajo, va=lambda k, n: None):
    """Leaves <model>_suelo.bin in `assets`. Returns the summary, or None if they were already done."""
    c = os.path.join(GUIONES, "sombras")
    guion, elegir = os.path.join(c, "sombras_blender.py"), os.path.join(c, "elegir.py")
    modelos = sorted(n[:-4] for n in os.listdir(assets) if MODELO.match(n))
    como = [(n, os.stat(os.path.join(assets, n + ".bin"))) for n in modelos]
    huella = _huella(guion, elegir, COMPROBAR) + hashlib.sha1(repr([(n, s.st_size, s.st_mtime_ns) for n, s in como]).encode()).hexdigest()
    sello = os.path.join(trabajo, "hecho.txt")
    if _hecho(sello, huella):
        return None
    shutil.rmtree(trabajo, ignore_errors=True)
    base = os.path.join(trabajo, "base")
    os.makedirs(base)

    def trozos(x, n):
        return [x[k:k + n] for k in range(0, len(x), n)]
    todos = []
    for _n, t in _todos(lambda x: _corre([COMPROBAR, "base", assets, base, *x]), trozos(modelos, 12)):
        # model, triangles, the current ones, hash of the shape. Those with no triangles have no shadow
        todos += [y for y in (l.split() for l in t.splitlines()) if len(y) == 4 and y[0] in modelos and y[2].isdigit() and int(y[2]) > 0]
    if not todos:
        raise NoSale("no models")
    todos.sort()
    with open(os.path.join(trabajo, "todos.txt"), "w", newline="\n") as f:
        f.writelines(" ".join(y) + "\n" for y in todos)
    formas = {}
    for y in todos:
        formas.setdefault(y[3], y)          # the outfits with the same shape, once
    lista = [y[0] for y in sorted(formas.values(), key=lambda y: -int(y[2]))]
    # small batches, the big models first: whoever finishes takes another one
    lotes = [lista[k::max(1, len(lista) // 12)] for k in range(max(1, len(lista) // 12))]
    lineas, total, llevo = [], VUELTAS * len(lotes), 0
    for v in range(VUELTAS):
        sale = os.path.join(trabajo, "vuelta%d" % v)
        os.makedirs(sale)

        def uno(kl):
            k, l = kl
            p = os.path.join(trabajo, "parte%d.%03d" % (v, k))
            with open(p, "w", newline="\n") as f:
                f.write("\n".join(l) + "\n")
            _blender(guion, assets, base, sale, p, VUELTA=str(v), HUECOS=base)
            t = _corre([COMPROBAR, "mirar", assets, sale, *l], HUECOS=base)[1]
            return ["%s %d\n" % (x, v) for x in t.splitlines() if " ok " in x or " MAL " in x]
        for r in _todos(uno, enumerate(lotes), lambda k, n: va(llevo + k, total)):
            lineas += r
        llevo += len(lotes)
    with open(os.path.join(trabajo, "vueltas.txt"), "w", encoding="utf-8", newline="\n") as f:
        f.writelines(lineas)
    r = _python(elegir, assets, trabajo)
    _anotar(sello, huella)
    return r


def mapas(afs, stages, trabajo, salida, va=lambda k, n: None):
    """Leaves <salida>/e<NN>/. Returns the stages done, or None if they were already done."""
    ligero = os.path.join(GUIONES, "mapas_ligeros", "ligero.py")
    guion = os.path.join(GUIONES, "efectos_rendimiento", "ciudad_blender.py")
    os.makedirs(trabajo, exist_ok=True)
    fijo = _huella(ligero, guion, os.path.join(GUIONES, "efectos_rendimiento", "ciudad_lejos.py"), os.path.join(GUIONES, "extraccion", "export_psp_mapa.py"))
    s = os.stat(afs)
    fijo += "%d %d" % (s.st_size, s.st_mtime_ns) + repr(TOLERANCIAS)
    de = lambda n, e: os.path.join(trabajo, "%s_%02d.json" % (n, e))  # noqa: E731
    hechos = []

    def uno(e):
        tex = [p for p in (os.path.join(stages, "e%02d" % e, "e%02d_%s.bin" % (e, n)) for n in ("mapa_tex", "mapa_tex2")) if os.path.exists(p)]
        huella, sello = fijo + _huella(*tex), os.path.join(trabajo, "hecho_%02d.txt" % e)
        if _hecho(sello, huella) and os.path.exists(os.path.join(salida, "e%02d" % e, "e%02d_mapa.bin" % e)):
            return
        _python(ligero, "extraer", afs, str(e), trabajo)
        n, t = _blender(guion, de("crudo", e), de("tmp", e), **TOLERANCIAS)
        if "RESULTADO" not in t or not os.path.exists(de("tmp", e)):
            raise NoSale("e%02d: %d %s" % (e, n, t[-600:]))
        os.replace(de("tmp", e), de("hecho", e))
        _python(ligero, "montar", afs, str(e), trabajo, stages, salida)
        for x in ("crudo", "hecho", "mezcla"):      # hundreds of MB that are not needed any more
            os.remove(de(x, e))
        _anotar(sello, huella)
        hechos.append(e)
    # the slowest ones first (by the size of the stage), so that none is left alone at the end
    peso = {e: os.path.getsize(p) for e in range(ESCENARIOS) if os.path.exists(p := os.path.join(stages, "e%02d" % e, "e%02d_mapa.bin" % e))}
    _todos(uno, sorted(peso, key=lambda e: -peso[e]), va)
    return sorted(hechos) or None


if __name__ == "__main__":
    q, r = sys.argv[1], sys.argv[2:]
    print({"sombras": sombras, "mapas": mapas}[q](*r, lambda k, n: print("%d/%d" % (k, n), flush=True)))
