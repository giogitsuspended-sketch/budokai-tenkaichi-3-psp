#!/usr/bin/env python3
"""El motor del actualizador de Android (Actualizador.java y Descarga.java), en un PC con Windows, al lado del de Windows: los dos tienen que decir lo mismo y dejar los
mismos archivos, byte a byte.

    python probar_actualizador.py --java <JDK> --exe <BT3 PSP Updater.exe> --paquete <BT3-PSP-Update.zip> --juego <juego v1.0 ya convertido> --obra <carpeta vacía>

El juego solo se lee: se copian sus dos programas, y a su carpeta data se llega con un enlace, que se quita al acabar sin tocar lo que hay dentro. Los demás casos usan
una carpeta data de mentira, con archivos de un byte."""
import argparse, hashlib, http.server, io, json, os, shutil, struct, subprocess, sys, threading, zipfile

AQUI = os.path.dirname(os.path.abspath(__file__))
p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
for x in ("java", "exe", "paquete", "juego", "obra"):
    p.add_argument("--" + x, required=True)
a = p.parse_args()
OBRA = os.path.abspath(a.obra)
DOS = ("EBOOT.PBP", "COMBATE.PBP")
bien = mal = 0


def leer(f):
    with open(f, "rb") as h:
        return h.read()


def poner(f, b):
    os.makedirs(os.path.dirname(f), exist_ok=True)
    with open(f, "wb") as h:
        h.write(b)


def caso(nombre, ok, dice=""):
    global bien, mal
    bien, mal = bien + bool(ok), mal + (not ok)
    print("%s  %s%s" % ("bien" if ok else "MAL ", nombre, "" if ok and not dice else "   [%s]" % dice), flush=True)


def java(juego, *o, casa=None):
    r = subprocess.run([os.path.join(a.java, "bin", "java"), "-cp", os.path.join(OBRA, "clases"), "psp.bt3.conversor.PruebaActualizador", "--juego", juego, "--casa", casa or os.path.join(OBRA, "casa-java"),
                        *(str(x).replace("/", "--", 1) if str(x).startswith("/") else str(x) for x in o)], stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    return r.returncode, r.stdout.decode("utf-8", "replace").strip()


def windows(juego, *o):
    f = os.path.join(OBRA, "registro.txt")
    if os.path.exists(f):
        os.remove(f)
    r = subprocess.run([a.exe, "/juego", juego, "/casa", os.path.join(OBRA, "casa-windows"), "/idioma", "en", *map(str, o), "/registro", f], timeout=300)
    return r.returncode, leer(f).decode("utf-8-sig").strip()


def huella(d):
    return {n: hashlib.sha256(leer(os.path.join(d, n))).hexdigest()[:16] for n in sorted(os.listdir(d)) if os.path.isfile(os.path.join(d, n))}


def partes(b):
    return list(struct.unpack_from("<8I", b, 8)) + [len(b)]


def rehacer(b, **cambia):
    """Un PBP con otras partes."""
    q = partes(b)
    t = [cambia.get("p%d" % i, b[q[i]:q[i + 1]]) for i in range(8)]
    s, r = 40, b[:8]
    for x in t:
        r += struct.pack("<I", s)
        s += len(x)
    return r + b"".join(t)


def tocado(b, k, v=None):
    return b[:k] + bytes([b[k] ^ 0x55 if v is None else v]) + b[k + 1:]


with zipfile.ZipFile(a.paquete) as z:
    PARTES = {n: z.read(n) for n in z.namelist()}
M = json.loads(PARTES["actualizacion.json"])
LISTA = [x.strip() for x in PARTES["juego_completo.txt"].decode().split("\n") if x.strip()]


def paquete(nombre, cambia=lambda m: None, **otras):
    m = json.loads(json.dumps(M))
    cambia(m)
    f = os.path.join(OBRA, "paquetes", nombre + ".zip")
    b = io.BytesIO()
    with zipfile.ZipFile(b, "w", zipfile.ZIP_DEFLATED) as z:
        for n, d in {**PARTES, "actualizacion.json": json.dumps(m).encode(), **{k.replace("_PBP", ".PBP"): v for k, v in otras.items()}}.items():
            if d is not None:
                z.writestr(n, d)
    poner(f, b.getvalue())
    return f


ds = [os.path.join(OBRA, "verdad", x) for x in ("java", "windows")]
ENLACES = [os.path.join(d, "PSP", "GAME", "BudokaiTenkaichi 3", "data") for d in ds]
for x in ENLACES:            # de otra vez que se cortara: solo el enlace
    if os.path.lexists(x):
        os.rmdir(x)
for x in ("clases", "juegos", "casa-java", "casa-windows"):
    shutil.rmtree(os.path.join(OBRA, x), ignore_errors=True)
os.makedirs(os.path.join(OBRA, "clases"))
fuentes = [os.path.join(AQUI, "..", "java", "psp", "bt3", "conversor", x + ".java") for x in ("Json", "Actualizador", "Descarga")]
subprocess.run([os.path.join(a.java, "bin", "javac"), "-Xlint:all,-serial,-options", "-encoding", "UTF-8", "--release", "8", "-d", os.path.join(OBRA, "clases"), *fuentes, os.path.join(AQUI, "PruebaActualizador.java")], check=True)
V1 = {n: leer(os.path.join(a.juego, n)) for n in DOS}
k = 0


def juego(programas=V1, quita=(), pone=()):
    """Dos copias iguales de un juego de mentira: la de Java y la de Windows."""
    global k
    k += 1
    r = []
    for quien in ("java", "windows"):
        d = os.path.join(OBRA, "juegos", "%02d" % k, quien)
        for n in LISTA:
            if n not in quita and n not in DOS:
                poner(os.path.join(d, *n.split("/")), b"x")
        for n, b in list(programas.items()) + list(pone):
            poner(os.path.join(d, *n.split("/")), b)
        r.append(d)
    return r


def iguales(nombre, ds, *o, espera, escribe):
    """Lo mismo con los dos; `espera`, el estado o lo que dice el fallo; `escribe`, si los programas cambian."""
    antes = huella(ds[0])
    j, w = java(ds[0], *o), windows(ds[1], *o)
    hj, hw = huella(ds[0]), huella(ds[1])
    mismo = j[1].split(" | ")[:2] == w[1].split(" | ")[:2] if not j[1].startswith(("Fallo", "volver")) else True
    caso(nombre, j[0] == w[0] and mismo and j[1].startswith(espera) and hj == hw and (hj != antes) == escribe and (escribe or j[1].endswith("cambios 0")), j[1][:170])
    if hj != hw or not mismo or j[0] != w[0]:
        print("   windows:", w, hw, "\n   java:   ", j, hj)
    return j


P = a.paquete
print("== El juego de verdad")
for d, x in zip(ds, ENLACES):
    for n in DOS:
        poner(os.path.join(d, "PSP", "GAME", "BudokaiTenkaichi 3", n), V1[n])
    subprocess.run(["cmd", "/c", "mklink", "/J", x, os.path.join(os.path.abspath(a.juego), "data")], check=True, stdout=subprocess.DEVNULL)
try:
    dentro = [os.path.join(d, "PSP", "GAME", "BudokaiTenkaichi 3") for d in ds]
    iguales("mirar, sin escribir", dentro, "/paquete", P, "/mirar", espera="SePuede | 1.0 ", escribe=False)
    for d, f in zip(ds, (java, windows)):       # desde la raíz de la tarjeta
        r = f(d, "/paquete", P)
        caso("de v1.0 a la nueva, %s, desde la raíz" % f.__name__, r[0] == 0 and "| AlDia" in r[1], r[1][:150])
    caso("los dos dejan lo mismo", huella(dentro[0]) == huella(dentro[1]) and huella(dentro[0]) != {n: hashlib.sha256(V1[n]).hexdigest()[:16] for n in DOS}, str(huella(dentro[0])))
    iguales("repetir", dentro, "/paquete", P, espera="AlDia", escribe=False)
    iguales("volver", dentro, "/volver", espera="volver: bien", escribe=True)
    caso("volver deja los de antes", all(leer(os.path.join(d, n)) == V1[n] for d in dentro for n in DOS))
    caso("volver otra vez: no hay copia", java(dentro[0], "/volver")[1].startswith("Fallo: act_sin_copia"))
    for x in ("PSP", "PSP/GAME"):
        caso("desde " + x, java(os.path.join(ds[0], x), "/paquete", P, "/mirar")[1].startswith("SePuede"))
finally:
    for x in ENLACES:
        os.rmdir(x)     # solo el enlace

# lo demás, con una lista corta: 7664 archivos por caso tardarían demasiado
LISTA = [x for x in LISTA if not x.startswith("data/characters/")][::60] + [x for x in LISTA if x.startswith("data/characters/")][:40] + list(DOS)
PARTES["juego_completo.txt"] = "\n".join(LISTA).encode()
M["sumas"]["juego_completo.txt"] = hashlib.sha256(PARTES["juego_completo.txt"]).hexdigest()
P = paquete("corta")

print("== Lo que es de cada uno")
mio = {"EBOOT.PBP": rehacer(V1["EBOOT.PBP"], p1=b"ICONO" * 99, p2=b"", p3=b"IMAGEN" * 1001, p4=b"FONDO" * 2001, p5=b"MUSICA" * 3001), "COMBATE.PBP": V1["COMBATE.PBP"]}
ds = juego(mio)
iguales("icono y música propios", ds, "/paquete", P, espera="SePuede", escribe=True)
e = leer(os.path.join(ds[0], "EBOOT.PBP"))
q = partes(e)
caso("se conservan", e[q[1]:q[6]] == b"ICONO" * 99 + b"IMAGEN" * 1001 + b"FONDO" * 2001 + b"MUSICA" * 3001)
q = {n: partes(V1[n]) for n in DOS}
iguales("MEMSIZE cambiado", juego({n: tocado(V1[n], q[n][1] - 1) for n in DOS}), "/paquete", P, espera="SePuede | 1.0 ", escribe=True)

print("== Lo que no se toca")
ultima = M["numero"]


def otros_datos(m):
    m["datos"] = [v for v in m["versiones"] if v["numero"] == ultima][0]["datos"] = 9


def mas_nueva(m):
    m["versiones"][0]["numero"] = 99


iguales("otros datos", juego(), "/paquete", paquete("datos", otros_datos), espera="OtrosDatos", escribe=False)
iguales("más nueva", juego(), "/paquete", paquete("nueva", mas_nueva), espera="MasNueva", escribe=False)
rara = {"EBOOT.PBP": tocado(V1["EBOOT.PBP"], q["EBOOT.PBP"][6] + 5000), "COMBATE.PBP": tocado(V1["COMBATE.PBP"], q["COMBATE.PBP"][6] + 5000)}
ds = juego(rara)
iguales("desconocida: por defecto, no", ds, "/paquete", P, espera="Desconocida | ?", escribe=False)
iguales("desconocida, diciendo que sí", ds, "/paquete", P, "/forzar", espera="Desconocida | ?", escribe=True)
iguales("y volver", ds, "/volver", espera="volver: bien", escribe=True)
falta = [n for n in LISTA if n.startswith("data/") and n.count("/") == 2][5]
r = iguales("incompleta", juego(quita={falta}), "/paquete", P, espera="Incompleta", escribe=False)
caso("dice cuál falta", "[1, %s]" % falta in r[1])
iguales("un archivo vacío cuenta como que falta", juego(pone=[(falta, b"")]), "/paquete", P, espera="Incompleta", escribe=False)
v = M["versiones"][0]["hueco"]
iguales("sin imágenes de carga", juego({**V1, "COMBATE.PBP": tocado(V1["COMBATE.PBP"], v)}), "/paquete", P, espera="NoVale", escribe=False)
iguales("sin imágenes de carga y desconocida", juego({**rara, "COMBATE.PBP": tocado(rara["COMBATE.PBP"], v)}), "/paquete", P, espera="NoVale", escribe=False)
iguales("EBOOT.PBP no es un PBP", juego({**V1, "EBOOT.PBP": b"nada" * 99}), "/paquete", P, espera="NoVale", escribe=False)

print("== data/packs")
per = [n for n in LISTA if n.startswith("data/characters/") and n.count("/") == 3]
quien = per[0].split("/")[2]
de_el = [n for n in per if n.split("/")[2] == quien]


def pack(nombres, sobra=b""):
    ind, datos, de = b"", b"", 16 + 40 * len(nombres)
    de = (de + 511) // 512 * 512
    for i, n in enumerate(nombres):
        ind += n.encode().ljust(32, b"\0") + struct.pack("<II", de + 512 * i, 7)
    return (b"BTPK" + struct.pack("<iii", 1, len(nombres), 0) + ind).ljust(de, b"\0") + b"\1" * 512 * len(nombres) + sobra


nombres = [n.split("/")[3] for n in de_el]
iguales("los de dentro cuentan", juego(quita=set(de_el), pone=[("data/packs/%s.bin" % quien, pack(nombres))]), "/paquete", P, "/mirar", espera="SePuede", escribe=False)
iguales("y si falta uno, se nota", juego(quita=set(de_el), pone=[("data/packs/%s.bin" % quien, pack(nombres[1:]))]), "/paquete", P, "/mirar", espera="Incompleta" if nombres[0] else "", escribe=False)
iguales("un pack cortado", juego(quita=set(de_el), pone=[("data/packs/%s.bin" % quien, pack(nombres)[:-100])]), "/paquete", P, "/mirar", espera="NoVale", escribe=False)
iguales("un pack que no lo es", juego(pone=[("data/packs/x.bin", b"BTPX" + bytes(600))]), "/paquete", P, "/mirar", espera="NoVale", escribe=False)

print("== Paquetes dañados")
ds = juego()
b = leer(P)
for n, f in (("cortado", b[:len(b) // 2]), ("vacío", b""), ("otra cosa", b"<html>" * 999), ("un byte", tocado(b, len(b) // 2))):
    poner(os.path.join(OBRA, "paquetes", "malo.zip"), f)
    iguales("paquete " + n, ds, "/paquete", os.path.join(OBRA, "paquetes", "malo.zip"), espera="Fallo: act_mal_paquete", escribe=False)
iguales("una suma no cuadra", ds, "/paquete", paquete("suma", EBOOT_PBP=tocado(PARTES["EBOOT.PBP"], 9999)), espera="Fallo: act_mal_paquete", escribe=False)
iguales("falta COMBATE.PBP", ds, "/paquete", paquete("falta", COMBATE_PBP=None), espera="Fallo: act_mal_paquete", escribe=False)
iguales("formato 2", ds, "/paquete", paquete("formato", lambda m: m.update(formato=2)), espera="Fallo: act_app_vieja", escribe=False)

print("== Fallos y cortes al escribir (solo Java)")
d = juego()[0]
antes = huella(d)
n = 0
ok = True
while True:
    n += 1
    r = java(d, "/paquete", P, "/falla", n)
    if r[0] == 0:
        break
    if huella(d) != antes or "act_no_escribe" not in r[1]:
        ok = False
        print("   fallo en el cambio", n, r, sorted(huella(d)))
caso("si falla cualquiera de los %d cambios, quedan los de antes" % (n - 1), ok and n == 7)
nuevos = huella(d)
ok = nuevos != antes
java(d, "/volver")
cortes = 0
for n in range(1, 7):
    r = java(d, "/paquete", P, "/corta", n)
    estan = huella(d)
    v = java(d, "/volver")
    cortes += r[0] == 9
    h = {x: y for x, y in huella(d).items() if not x.endswith(".new")}
    if h != antes:
        ok = False
        print("   corte en el cambio", n, sorted(estan), v, sorted(h))
caso("si se corta en cualquiera de los %d, se puede volver atrás" % cortes, ok and cortes == 6)
caso("después de un corte se puede actualizar", java(d, "/paquete", P)[0] == 0 and huella(d) == nuevos)
java(d, "/volver")
r = java(d, "/paquete", P, "/libre", 5 << 20)
caso("sin sitio", "act_sin_sitio" in r[1] and huella(d) == antes, r[1][-60:])

print("== Como GitHub")
pedidos = []


class Sitio(http.server.BaseHTTPRequestHandler):
    def log_message(self, *x):
        pass

    def do_GET(self):
        pedidos.append({x.lower(): y for x, y in self.headers.items()})
        b = self.server.hay.get(self.path)
        if isinstance(b, str):
            self.send_response(302)
            self.send_header("Location", b)
            return self.end_headers()
        self.send_response(200 if b is not None else 404)
        self.send_header("Content-Length", str(len(b or b"")))
        self.end_headers()
        self.wfile.write(b or b"")


s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Sitio)
threading.Thread(target=s.serve_forever, daemon=True).start()
U = "http://127.0.0.1:%d" % s.server_port


def release(fecha, *archivos, borrador=False, previa=False):
    return {"draft": borrador, "prerelease": previa, "published_at": fecha, "body": "ñ \"x\" \u2028 \\", "assets": list(archivos)}


def archivo(ruta, b, digest=True, nombre="BT3-PSP-Update.zip"):
    return {"name": nombre, "browser_download_url": U + ruta, "digest": "sha256:" + hashlib.sha256(b).hexdigest() if digest is True else digest, "size": len(b)}


vieja = leer(paquete("vieja", lambda m: m.update(version="vieja")))
b = leer(P)
ds = juego()
NUEVA = M["version"]
for nombre, lista, sale, aviso in (
    ("la última", [release("2027-01-01T00:00:00Z", archivo("/v.zip", vieja)), release("2027-02-01T00:00:00Z", archivo("/a.zip", b"", nombre="otro.zip"), archivo("/n.zip", b))], NUEVA, None),
    ("con una redirección", [release("2027-02-01T00:00:00Z", archivo("/r.zip", b))], NUEVA, None),
    ("ni borradores ni prereleases", [release("2027-03-01T00:00:00Z", archivo("/v.zip", vieja), previa=True), release(None, archivo("/v.zip", vieja), borrador=True), release("2027-02-01T00:00:00Z", archivo("/n.zip", b))], NUEVA, None),
    ("la más nueva no lo lleva", [release("2027-03-01T00:00:00Z"), release("2027-02-01T00:00:00Z", archivo("/n.zip", b))], NUEVA, None),
    ("sin digest", [release("2027-02-01T00:00:00Z", archivo("/n.zip", b, digest=None))], NUEVA, None),
    ("el digest no cuadra", [release("2027-02-01T00:00:00Z", archivo("/n.zip", b, digest="sha256:" + "0" * 64))], None, "act_sin_red SHA-256"),
    ("sin paquete", [release("2027-02-01T00:00:00Z")], None, "act_sin_paquete"),
    ("404", None, None, "act_sin_red HTTP 404"),
    ("demasiado grande", [release("2027-02-01T00:00:00Z", archivo("/g.zip", b, digest=None))], None, "act_sin_red too big"),
    ("no es JSON", b"<html>", None, "act_sin_red"),
):
    s.hay = {"/v.zip": vieja, "/n.zip": b, "/r.zip": U + "/n.zip", "/g.zip": bytes((64 << 20) + 1)}
    if lista is not None:
        s.hay["/releases"] = lista if isinstance(lista, bytes) else json.dumps(lista).encode()
    j, w = java(ds[0], "/api", U + "/releases", "/mirar"), windows(ds[1], "/api", U + "/releases", "/mirar")
    if sale:
        caso(nombre, j[1].startswith("SePuede | 1.0 -> %s |" % sale) and aviso is None and "act_sin" not in j[1] and w[1].startswith("SePuede | 1.0 -> %s |" % sale), j[1][:110])
    else:
        x = java(ds[0], "/api", U + "/releases", "/dentro", P, "/mirar")
        caso(nombre, j[1].startswith("Fallo: " + aviso.split()[0]) and w[0] == 1 and x[1].startswith("SePuede | 1.0 -> " + NUEVA) and aviso in x[1], x[1][:170])
caso("solo manda el nombre genérico", all(x.get("user-agent") == "BT3-PSP-Updater" and set(x) <= {"user-agent", "host", "accept", "connection", "accept-encoding"} for x in pedidos), str(sorted({y for x in pedidos for y in x})))
s.shutdown()
s.server_close()
x = java(ds[0], "/api", U + "/releases", "/dentro", P, "/mirar")
caso("sin conexión: el de dentro", x[1].startswith("SePuede | 1.0 -> " + NUEVA) and "act_sin_red" in x[1], x[1][-90:])

print("\n%d bien, %d mal" % (bien, mal))
sys.exit(bool(mal))
