#!/usr/bin/env python3
"""Informe de los efectos que faltan por portar, por forma y ranura (solo lectura; no exporta nada).
    python3 informe_efectos.py <PZS3US1.AFS original> <carpeta assets> <salida .md>
Escrito por Claude (equipo de escenarios), Docs/port/EXPORTAR_TODO_DISENO.md §6.5 / EXPORTAR_TODO_PLAN.md tarea 9.
Los efectos no se tocan (decisión del equipo): esto solo dice qué falta, para ordenar las tareas 13-21 de
Docs/habilidades/EFECTOS_PLAN.md.

Por forma del plantel (plantel.plantel()) y ranura:
  r0..r4  paquete de técnica (export_psp_efectos.ranura, cabecera en la entrada 4; vacío = sin efecto);
  kb      ki blasts (r5[3] y r5[4], cabecera en la entrada 1);
  carga   aura de carga (r5[2], cabecera en la entrada 1; export_psp_carga).
Estado: "soportado" | "falta: <clase / tipos de parte>" | "omitido (no cabe)" (no está en assets: el orquestador lo
borró por TEC_BUF / KB_BUF) | "omitido (cuelga)" (listado en efectos_omitidos.txt) | "sin efecto".
Clase de las técnicas r2..r4: c<N>_param.bin +0x600 +0x138 + i (BtlSuperData, como efectos/tecnicas.rs).
Datos del juego: solo se escriben nombres, números de clase y de tipo.
"""
import os, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from export_psp_efectos import tecnicas, entrada, recorrer  # noqa: E402
from plantel import plantel  # noqa: E402

u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]  # noqa: E731

# Lo que el port dibuja hoy (EFECTOS_PLAN.md tareas 1-12; Logic/src/efectos/emisor.rs `spawn`):
#   tipos de parte 5 (ptcl, antes del plan), 17 cinta (tarea 4), 16 sprites de cara a la cámara (5), 14 sprites
#   animados (6), 2 rayos y 18 cadena (7); 0 = grupo vacío.
SOPORTADO_TIPOS = {0, 2, 5, 14, 16, 17, 18}
#   clases de técnica −1 (EftShotNull) y 0 (EftBlast), tarea 8 (efectos/tecnicas.rs).
SOPORTADO_CLASES = {-1, 0}
#   aura de carga: solo el tipo 5 (carga.rs; el resto en la tarea 20).
SOPORTADO_CARGA = {0, 5}
# tarea de EFECTOS_PLAN.md que trae cada cosa (para el resumen)
TAREA = {("tipo", 9): 13, ("tipo", 10): 14, ("tipo", 15): 15, ("clase", 2): 17, ("clase", 1): 18,
         ("clase", 9): 19, ("skill", 0): 16}
COLUMNAS = ["r0", "r1", "r2", "r3", "r4", "kb", "carga"]


def _omitidos():
    ruta = os.path.join(HERE, "efectos_omitidos.txt")
    if not os.path.exists(ruta):
        return set()
    return {l.split("#")[0].strip() for l in open(ruta, encoding="utf-8") if l.split("#")[0].strip()}


def _tipos(paq, cab):
    grupos, _, _ = recorrer(paq, cab)
    return {g[0] for g in grupos if g[1] > 0}


def _clase(assets, c, k):
    """Clase de efecto de la técnica de la ranura k (2..4) o None sin c<N>_param.bin."""
    ruta = os.path.join(assets, "c%d_param.bin" % c)
    if not os.path.exists(ruta):
        return None
    b = open(ruta, "rb").read()
    o = 0x600 + 0x138 + (k - 2)
    return struct.unpack_from("<b", b, o)[0] if o < len(b) else None


def _estado(faltan):
    return "soportado" if not faltan else "falta: " + ", ".join(faltan)


def forma(afs, assets, c, omitir):
    """{"ranuras": {col: estado}, "faltan": [(clave, n)]} de la forma c."""
    paqs = tecnicas(afs, c)
    ranuras, faltan_todo = {}, []
    for k in range(5):
        paq = paqs[k]
        nombre = "c%d_r%d.bin" % (c, k)
        if u32(paq, 0) < 5 or entrada(paq, 4)[4] == 0:
            ranuras["r%d" % k] = "sin efecto"
            continue
        if nombre in omitir:
            ranuras["r%d" % k] = "omitido (cuelga)"
            continue
        if not os.path.exists(os.path.join(assets, nombre)):
            ranuras["r%d" % k] = "omitido (no cabe)"
            continue
        faltan = []
        if k < 2:
            faltan.append("skill (r0 / r1 sin enganchar)")
            faltan_todo.append(("skill", 0))
        else:
            cl = _clase(assets, c, k)
            if cl is None:
                faltan.append("clase ? (sin param)")
            elif cl not in SOPORTADO_CLASES:
                faltan.append("clase %d" % cl)
                faltan_todo.append(("clase", cl))
        for t in sorted(_tipos(paq, 4) - SOPORTADO_TIPOS):
            faltan.append("tipo %d" % t)
            faltan_todo.append(("tipo", t))
        ranuras["r%d" % k] = _estado(faltan)
    r5 = paqs[5]
    nombre = "c%d_kb.bin" % c
    if nombre in omitir:
        ranuras["kb"] = "omitido (cuelga)"
    elif not os.path.exists(os.path.join(assets, nombre)):
        ranuras["kb"] = "omitido (no cabe)"
    else:
        faltan = ["tipo %d" % t for t in sorted((_tipos(entrada(r5, 3), 1) | _tipos(entrada(r5, 4), 1))
                                                - SOPORTADO_TIPOS)]
        faltan_todo += [("tipo", int(x.split()[1])) for x in faltan]
        ranuras["kb"] = _estado(faltan)
    faltan = ["tipo %d" % t for t in sorted(_tipos(entrada(r5, 2), 1) - SOPORTADO_CARGA)]
    faltan_todo += [("carga tipo", int(x.split()[1])) for x in faltan]
    ranuras["carga"] = _estado(faltan)
    return {"ranuras": ranuras, "faltan": faltan_todo}


def informe(afs, assets):
    """(filas {chara: {"nombre", "ranuras", "faltan"}}, resumen {(clave, n): set(charas)})."""
    omitir = _omitidos()
    filas = {}
    for p in plantel(afs):
        for f in p["formas"]:
            if f["chara"] in filas:
                continue
            r = forma(afs, assets, f["chara"], omitir)
            r["nombre"] = "%s / %s" % (p["nombre"], f["nombre"]) if f["nombre"] != p["nombre"] else p["nombre"]
            filas[f["chara"]] = r
    resumen = {}
    for c, r in filas.items():
        for clave in r["faltan"]:
            resumen.setdefault(clave, set()).add(c)
    return filas, resumen


def markdown(filas, resumen):
    L = ["# Efectos que faltan por portar", "",
         "Generado por `Scripts/extraccion/informe_efectos.py` (solo lectura; los efectos no se tocan en este trabajo).",
         "Soportado hoy: tipos de parte %s, clases de técnica %s, aura de carga tipos %s (EFECTOS_PLAN.md tareas 1-12)."
         % (sorted(SOPORTADO_TIPOS - {0}), sorted(SOPORTADO_CLASES), sorted(SOPORTADO_CARGA - {0})), "",
         "## Resumen (formas que lo necesitan)", "", "| Falta | Formas | Tarea de EFECTOS_PLAN.md |", "|---|---|---|"]
    for clave, formas in sorted(resumen.items(), key=lambda kv: (-len(kv[1]), str(kv[0]))):
        tarea = TAREA.get(clave, 20 if clave[0] == "carga tipo" else "-")
        L.append("| %s %d | %d | %s |" % (clave[0], clave[1], len(formas), tarea))
    L += ["", "## Por forma", "", "| chara | Forma | " + " | ".join(COLUMNAS) + " |",
          "|---|---|" + "---|" * len(COLUMNAS)]
    for c in sorted(filas):
        r = filas[c]
        L.append("| %d | %s | %s |" % (c, r["nombre"], " | ".join(r["ranuras"][k] for k in COLUMNAS)))
    return "\n".join(L) + "\n"


def main():
    if len(sys.argv) != 4:
        print(__doc__)
        sys.exit(2)
    afs, assets, salida = sys.argv[1:]
    filas, resumen = informe(afs, assets)
    open(salida, "w", encoding="utf-8").write(markdown(filas, resumen))
    print("%d formas, %d cosas que faltan" % (len(filas), len(resumen)))


if __name__ == "__main__":
    main()
