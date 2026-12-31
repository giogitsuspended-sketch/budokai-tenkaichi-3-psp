#!/usr/bin/env python3
"""Lectura y verificacion de todo lo extraido en RemakePSPAlpha. Relee los ficheros de salida, los contrasta con el
disco (AFS original) y entre si, y escribe verificacion/informe_verificacion.md.

    python3 -I verify_all.py <raiz RemakePSPAlpha> <PZS3US1.AFS original> <PZS3US1.AFS del disco PSP (opcional)>
"""
import csv, glob, hashlib, json, os, re, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from afs_list import read_id  # noqa: E402
import bt3tex  # noqa: E402
from PIL import Image  # noqa: E402
import extract_anims as EA  # noqa: E402

root, afs = sys.argv[1], sys.argv[2]
afs_psp = sys.argv[3] if len(sys.argv) > 3 and sys.argv[3] != "-" else None
# personajes: argumentos 4.. como chara:nombre (por defecto los dos originales)
CH = {s.split(":")[1]: int(s.split(":")[0], 0) for s in sys.argv[4:]} or {"goku_mid": 1, "gohan_mid": 14}
EXPECT_TEXT = {"goku_mid": ["x20 Kaiken Kamehameha", "Spirit Bomb", "Super Saiyan"],
               "gohan_mid": ["Super Masenko", "Gekiretsu Madan", "Super Saiyan 2"],
               "goku_early": ["Kaio-ken", "Spirit Bomb", "Solar Flare"]}
EXPECT_TRANS = {"goku_mid": [2], "gohan_mid": [15, 16], "goku_early": []}
ok, bad = [], []


def check(cond, msg):
    (ok if cond else bad).append(msg)


u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]

for name, chara in CH.items():
    md = os.path.join(root, "modelos", name)
    # ---- OBJ
    v = vt = vn = 0
    faces = 0
    maxidx = 0
    mats_used = set()
    for line in open(os.path.join(md, name + ".obj")):
        if line.startswith("v "):
            v += 1
        elif line.startswith("vt "):
            vt += 1
        elif line.startswith("vn "):
            vn += 1
        elif line.startswith("f "):
            faces += 1
            for c in line.split()[1:]:
                maxidx = max(maxidx, *map(int, c.split("/")))
        elif line.startswith("usemtl "):
            mats_used.add(line.split()[1])
    sk = json.load(open(os.path.join(md, name + "_esqueleto.json")))
    w = json.load(open(os.path.join(md, name + "_pesos.json")))
    check(v == vt == vn == sk["totals"]["vertices"], "%s: OBJ v/vt/vn = %d/%d/%d, JSON %d" % (name, v, vt, vn, sk["totals"]["vertices"]))
    check(faces == sk["totals"]["triangles"], "%s: OBJ caras %d = JSON %d" % (name, faces, sk["totals"]["triangles"]))
    check(maxidx <= v, "%s: indice maximo de cara %d <= %d vertices" % (name, maxidx, v))
    check(len(w) == v, "%s: pesos %d = vertices %d" % (name, len(w), v))
    check(all(0 <= x[1] <= 1.0001 and abs(x[1] + x[3] - 1) < 1e-3 for x in w), "%s: pesos en [0,1] y suman 1" % name)
    mtl = open(os.path.join(md, name + ".mtl")).read()
    defined = set(re.findall(r"newmtl (\S+)", mtl))
    check(mats_used <= defined, "%s: materiales usados %d definidos en el MTL" % (name, len(mats_used)))
    for k, m in sk["materials"].items():
        p = os.path.join(md, m["png"])
        good = os.path.exists(p)
        if good:
            im = Image.open(p)
            good = im.size == (m["w"], m["h"])
        check(good, "%s: textura %s %dx%d existe y tiene el tamano del TEX0" % (name, k, m["w"], m["h"]))
    # registros: vertices de cabecera = vertices leidos; huesos coherentes
    check(all(n["vertsHeader"] == n["vertices"] for n in sk["nodes"]), "%s: vertices de cada registro = cabecera" % name)
    nodes = {n["node"]: n for n in sk["nodes"]}
    worst = max((max(abs(n["origin"][i] - nodes[n["parent"]]["origin"][i] - n["rest"][i]) for i in range(3))
                 for n in sk["nodes"] if n["parent"] >= 0), default=0)
    check(worst < 1e-4, "%s: origen = origen padre + reposo (error max %.2g)" % (name, worst))
    check(all(n["parentOrigin"][:3] == nodes[n["parent"]]["origin"][:3] for n in sk["nodes"] if n["parent"] >= 0),
          "%s: origen del padre guardado en cada registro = origen real del padre (jerarquia por pila correcta)" % name)
    # contraste con el disco: el modelo extraido sale del archivo esperado
    d = read_id(afs, 0x590 + chara * 10)
    check(d[u32(d, 12):u32(d, 12) + 4] == b"pmdl", "%s: archivo %#x miembro 2 es pmdl" % (name, 0x590 + chara * 10))
    txt = d[u32(d, 4 + 44 * 4) + 2:u32(d, 4 + 45 * 4)].decode("utf-16-le", "replace")
    expect = EXPECT_TEXT.get(name, [])
    if expect:
            check(all(e in txt for e in expect), "%s: el texto del personaje contiene %s (identificacion)" % (name, expect))
    # ---- animaciones
    ad = os.path.join(root, "animaciones", name)
    rows = list(csv.DictReader(open(os.path.join(ad, "lista_animaciones_%s.csv" % name), encoding="utf-8")))
    files = glob.glob(os.path.join(ad, "movimientos", "*.json"))
    present = [r for r in rows if r["present"] == "1"]
    check(len(files) == len(present), "%s: %d JSON de movimientos = %d presentes en la lista" % (name, len(files), len(present)))
    anims = EA.members(read_id(afs, 0x590 + chara * 10 + 8))
    mism = 0
    for r in present:
        j = json.load(open(os.path.join(ad, r["file"])))
        i = int(r["id"])
        if i < 0x19E:
            again = EA.parse_motion(bt3tex.unpack(anims[i]))
        else:
            again = EA.parse_motion(EA.members(d)[0x1C + i - 0x19E])
        again = json.loads(json.dumps(again))
        if again["length"] != j["length"] or again["tracks"] != j["tracks"] or again["events"] != j["events"] \
                or int(r["length"]) != j["length"] or int(r["tracks"]) != len(j["tracks"]):
            mism += 1
        if any(int(nn) >= 71 for nn in j["tracks"]):
            mism += 1
    check(mism == 0, "%s: los %d movimientos releidos del disco coinciden con su JSON y con la lista" % (name, len(present)))
    prob = open(os.path.join(ad, "problemas_%s.txt" % name)).read().strip()
    check(prob == "sin problemas", "%s: decodificacion de animaciones sin problemas (%s)" % (name, prob[:60]))
    # ---- datos de combate
    bj = json.load(open(os.path.join(root, "datos_combate", "%s_datos_combate.json" % name)))
    s = bj["sizes"]
    check(s["param"] >= 0xCC and s["attacks"] >= 0xA3 * 0x30 and s["kiBlasts"] >= 13 * 0x34 and s["movement"] >= 0xA0
          and s["techniques"] >= 0x244 and s["skills"] >= 0xC8,
          "%s: cada tabla del fichero cubre el tamano de su estructura (%s)" % (name, s))
    m = EA.members(d)
    check(struct.unpack_from("<i", m[0x13], 4)[0] == bj["kiBlasts"][0]["damage"]
          and struct.unpack_from("<f", m[0x14], 0)[0] == bj["movement"]["speed_10kmh"]["value"][0]
          and struct.unpack_from("<3i", m[0x17], 0x19C) == tuple(bj["techniques"]["ki"]),
          "%s: valores releidos del disco = JSON (ki blast 0, velocidad 0, ki de tecnicas)" % name)
    tt = [t for t in bj["param"]["transTarget"]["value"] if t != 255]
    if name in EXPECT_TRANS:
        check(tt == EXPECT_TRANS[name],
              "%s: transformaciones %s coinciden con el texto del personaje" % (name, tt))
    # ---- modelo igual en el disco PSP?
    if afs_psp and os.path.exists(afs_psp):
        for off, lab in ((0, "modelo"), (8, "animaciones"), (9, "tecnicas (+9)")):
            a = read_id(afs, 0x590 + chara * 10 + off)
            b = read_id(afs_psp, 0x590 + chara * 10 + off)
            same = hashlib.md5(a).hexdigest() == hashlib.md5(b).hexdigest()
            ok.append("%s: archivo %s del AFS del disco PSP: %s" % (
                name, lab, "igual al original" if same else "distinto del original (lo reduce el port PSP; se usa el original)"))

# ---- comun
cj = json.load(open(os.path.join(root, "datos_combate", "comun_tablas_combate.json")))
check(cj["statCurve"]["rows"][4] == [3.0, 1.0, 0.5], "comun: curva fila 4 (dano cuerpo a cuerpo) = 3.0/1.0/0.5 como documenta combat.md")
check(all(int(a["atkId"], 16) < 0xA3 for a in cj["attackActions"]), "comun: todas las acciones de ataque apuntan a un registro 0..0xA2")
check(len(cj["animFlags"]) == 0x19E, "comun: %d palabras de flags de animacion" % len(cj["animFlags"]))
# ---- referencias del documento de logica
doc = open(os.path.join(root, "logica_jugador", "LOGICA_JUGADOR.md"), encoding="utf-8").read()
miss = []
for ref in sorted(set(re.findall(r"`((?:include|src|docs)/[\w/.]+\.(?:h|c|md))`", doc))):
    if not os.path.exists(os.path.join(root, "logica_jugador", "fuente_descompilacion", ref)):
        miss.append(ref)
check(not miss, "logica: todos los ficheros citados existen en fuente_descompilacion/ %s" % (miss or ""))

rep = ["# Informe de verificacion (lectura y correccion)", "",
       "Generado por `Scripts/extraccion/verify_all.py`: relee cada salida, la vuelve a decodificar desde el AFS original y la "
       "contrasta con la cabecera de su fichero y con la otra salida.", "",
       "Resultado: **%d correctas, %d fallidas**." % (len(ok), len(bad)), ""]
if bad:
    rep += ["## Fallidas", ""] + ["- " + b for b in bad] + [""]
rep += ["## Correctas", ""] + ["- " + o for o in ok]
os.makedirs(os.path.join(root, "verificacion"), exist_ok=True)
with open(os.path.join(root, "verificacion", "informe_verificacion.md"), "w", encoding="utf-8") as f:
    f.write("\n".join(rep) + "\n")
print("correctas", len(ok), "fallidas", len(bad))
for b in bad:
    print("FALLA:", b)
