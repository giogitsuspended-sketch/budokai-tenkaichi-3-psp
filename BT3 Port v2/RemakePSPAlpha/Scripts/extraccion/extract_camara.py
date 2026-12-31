#!/usr/bin/env python3
"""Extrae y comprueba los datos de cámara de batalla de SLUS-21678 (cámara del luchador).

    python3 extract_camara.py <PZS3US1.AFS original> <Source/repo/src/battle> <salida> <indice>:<nombre> ...

Fuentes (descompilación): include/battle/btl_char_cam.h (ChrCamCutDef, flags), src/battle/btl_char_cam.c,
btl_char_cam_modes.c (presets, suavizado, lock-on, cortes), btl_char_cam_cut.c, include/battle/btl_demo_cam.h y
src/battle/btl_demo_cam.c (animaciones de cámara), include/battle/btl_char_action.h (cortes de la tabla de ataques).

Datos del disco:
  - tabla de cortes COMÚN (ChrCam_RequestCut tabla 1): archivo 2, palabra 5 (gBtlChars->tbl[1] = +0x24), 0x24 bytes
  - tabla de cortes del PERSONAJE (tabla 0): modelo, entrada 0x1C = miembro 0x1B (obj + 0x938)
  - animaciones de cámara 'CMAn' (DemoCamAnim): modelo, miembros 36..38 (obj + 0x908/0x90C/0x910:
    DemoCam_PlayCharAnim0..2, por flags 0xD7..0xD9), 39 (+0x914), 40..42 (obj + 0xB0: DemoCam_PlayObjAnim, entradas)
  - cortes de cada acción de ataque 0x70..0xAD: archivo 2, palabra 7, filas de 0x18 (+0x11 corte, +0x12 alternativo,
    +0x14 flags: 0x20 = elegir por el lado de la cámara, si no por paridad de fotograma)
  - quién pide cada corte: el código (mapa_cortes_codigo.py)
"""
import json, os, struct, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import read_id  # noqa: E402
from extract_model import members, parse_pmdl  # noqa: E402

u32 = lambda d, o: struct.unpack_from("<I", d, o)[0]

CUTF = {0x1: "SNAP", 0x2: "SNAP_RUN", 0x4: "SNAP_END", 0x8: "RATE", 0x10: "RATE_RUN", 0x20: "RATE_END",
        0x40: "PRIORITY", 0x80: "HOLD", 0x100: "SET_SIDE"}
DEFF = {0x1: "A_TRACK", 0x2: "OPP", 0x4: "C_TRACK", 0x8: "C_OPP", 0x10: "C2_TRACK", 0x20: "C2_OPP", 0x40: "BLEND",
        0x80: "MID", 0x100: "C_MID", 0x200: "C2_MID", 0x400: "MIN_SCALE"}

# Constantes del código (btl_char_cam.c / btl_char_cam_modes.c), verificadas por C que compila igual que el original.
CONSTANTES = {
    "presets_distancia (SELECT, ChrCam_GetOffset)": {
        "d": "max(10, altura * 0.5 + 1)",
        "0 (por defecto: opción del lado)": {"y": "-d * 1.2", "z": "-d * 2.4", "pitch": "altura * -0.001 - 0.05"},
        "1": {"y": "-d * 1.5", "z": "-d * 2.8", "pitch": "altura * -0.001 - 0.06"},
        "2": {"y": "-d * 2.0", "z": "-d * 3.3", "pitch": "altura * -0.001 - 0.10"}},
    "suavizado (ChrCam_CalcRate / GetRate)": "rate -> min(1, 0.2 + 0.2 * distancia(ojo, objetivo) / altura) a 0.4/30 por "
        "fotograma; flags 0xCF / 0xD0 / 0xD1 fuerzan 0.3 / 0.25 / 0.2; tiempo detenido 1.0; flag 0xCD = sin suavizado",
    "objetivo": "posición del luchador con y = -altura * 0.7 (a la altura del pecho; el juego usa -Y arriba)",
    "lock-on (flag 5, ChrCam_CalcLockOn / UpdateLockOnYaw)": "yaw hacia el rival al 25 % por fotograma (100 % con flag 0xCD); "
        "offset del preset escalado por u = 0.8..1.0 según la distancia al rival (0..100); pitch = 0.35*pi * a * 0.4 "
        "según la altura relativa del rival (0.99*pi con flag 0xD6); lado de la cámara (side) limitado a "
        "max(pi/4, atan(obj + 0x1000)), con el stick derecho izq/der o arrastrado por el giro; FOV de 512 px a 433 px",
    "libre (ChrCam_CalcFree / UpdateFreeYaw)": "detrás del luchador a cam->yaw y a la distancia del preset; con flag 0xC9 "
        "el stick x gira el yaw (stickX / 30 por fotograma) y las condiciones 0x61 / 0x62 +- pi/60; con flag 0xCA el "
        "yaw sigue al rumbo con paso min(sin|d| * 0.05, 1/30)",
    "fija (flags 0xDC / 0xB8, ChrCam_CalcFixed)": "offset (0, -altura*0.4 - 10, -35) girado 0.4*pi hacia el lado de la cámara",
    "tras la cabeza (ChrCam_KeepBehindHead)": "el ojo no pasa del plano del nodo 0x30 + altura*0.15*(cos(pitch)+1) + 10",
    "balanceo en vuelo (ChrCam_GetBob)": "fase += pi/75 por fotograma con flag 0xE (en vuelo); se apaga a pi/30",
    "obstáculos (BtlCam_TraceStage, ChrCam_TurnToOpponent)": "si el escenario tapa, gira hacia el rival con peso "
        "1 a 50 unidades .. 0 a 1000, por (1 - fracción del choque)",
    "corte (ChrCam_StartCut / CalcCut)": "ojo = punto(nodeA -> nodeA2) - dirección(yaw, pitch) * dist; "
        "yaw relativo al rumbo del luchador (o del rival con OPP); dist en escalas de cuerpo (altura; mínimo 15 con "
        "MIN_SCALE); dura seconds * 30 fotogramas; mira a nodeC -> nodeC2",
    "temblor (CamShake)": "rand() x 5 por fotograma mientras dura; ChrCam_AddShake(fuerza, tiempo) desde golpes y efectos",
}


def cut_def(d, o):
    nA, nA2, nC, nC2, yaw, dyaw, pitch, dpitch, dist, ddist, secs, cf, df = struct.unpack_from("<4B7fHH", d, o)
    return dict(nodeA=nA, nodeA2=nA2, nodeC=nC, nodeC2=nC2, yaw=round(yaw, 3), yawDelta=round(dyaw, 3),
                pitch=round(pitch, 3), pitchDelta=round(dpitch, 3), dist=round(dist, 4), distDelta=round(ddist, 4),
                seconds=round(secs, 4), frames=round(secs * 30), cutFlags=[n for b, n in CUTF.items() if cf & b],
                flags=[n for b, n in DEFF.items() if df & b], cutFlagsRaw=cf, flagsRaw=df)


def cut_table(blob):
    return [cut_def(blob, i * 0x24) for i in range(len(blob) // 0x24)]


def cman(blob):
    """DemoCamAnim: offsets relativos al archivo (DemoCam_FixupAnim)."""
    if len(blob) < 0x24 or blob[:4] != b"CMAn":
        return None
    _m, fix, ch_off, ch_n, u10, length, def_off, u1c, ver = struct.unpack_from("<4sIIIIfIII", blob, 0)
    defaults = list(struct.unpack_from("<6f", blob, def_off)) if def_off and def_off + 24 <= len(blob) else None
    canales = []
    for i in range(ch_n):
        idx, k_off, k_n, _uc = struct.unpack_from("<iIII", blob, ch_off + i * 16)
        keys = []
        for k in range(k_n):
            fl, t, v = struct.unpack_from("<Iff", blob, k_off + k * 0x20)
            keys.append([round(t, 3), round(v, 5), fl])
        canales.append(dict(valor=["pos.x", "pos.y", "pos.z", "rot.x", "rot.y", "rot.z", "frame", "unk"][idx]
                            if 0 <= idx < 8 else idx, claves=keys))
    return dict(longitud=length, version=ver, por_defecto=defaults, canales=canales, bytes=len(blob))


def main():
    afs, src, out = sys.argv[1], sys.argv[2], sys.argv[3]
    os.makedirs(out, exist_ok=True)
    errores = []
    # --- común
    c2 = read_id(afs, 2)
    w = lambda i: u32(c2, 4 * i)
    comun = cut_table(c2[w(5):w(6)])
    filas = []
    for i in range((w(8) - w(7)) // 0x18):
        r = c2[w(7) + i * 0x18:w(7) + (i + 1) * 0x18]
        cut, alt = struct.unpack_from("<bb", r, 0x11)
        fl = struct.unpack_from("<H", r, 0x14)[0]
        filas.append(dict(accion="0x%02X" % (0x70 + i), corte=cut, alternativo=alt,
                          eleccion="lado de la camara" if fl & 0x20 else "paridad de fotograma" if alt >= 0 else "-"))
    # --- quién pide cada corte (código)
    mapa = os.path.join(out, "cortes_en_codigo.json")
    subprocess.run([sys.executable, os.path.join(HERE, "mapa_cortes_codigo.py"), src, mapa], capture_output=True)
    llamadas = json.load(open(mapa, encoding="utf-8"))
    # índices máximos pedidos por el código (literales y fórmulas conocidas)
    usados = {0: set(range(10)), 1: {0, 1, 2, 3, 4, 5, 6, 0x11, 0x12, 0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D, 0x1E, 0x1F,
                                    0x20, 0x21, 0x22}}
    usados[1] |= {f["corte"] for f in filas if f["corte"] >= 0} | {f["alternativo"] for f in filas if f["alternativo"] >= 0}
    if max(usados[1]) >= len(comun):
        errores.append("tabla comun: el codigo pide el corte %d y la tabla tiene %d" % (max(usados[1]), len(comun)))
    vacios_usados = [i for i in usados[1] if i < len(comun) and comun[i]["seconds"] <= 0]
    # un corte sin duración solo tiene sentido si se mantiene (HOLD) hasta que la acción lo termine
    for i in vacios_usados:
        if "HOLD" not in comun[i]["cutFlags"]:
            errores.append("corte comun 0x%02X: duracion 0 sin HOLD (terminaria al instante)" % i)
    # pares que el código elige por el lado de la cámara (camSide < 0 ? a : b) o por jugador (0x21 + jugador):
    # deben ser espejos (yaw opuesto, el resto igual)
    pares = [(0x11, 0x12), (0x1A, 0x1B), (0x18, 0x19), (0x21, 0x22)]
    # filas de ataque que eligen por el lado de la cámara (flag 0x20); las de paridad de fotograma son variantes libres
    pares += [(f["corte"], f["alternativo"]) for f in filas
              if f["corte"] >= 0 and f["alternativo"] >= 0 and f["eleccion"] == "lado de la camara"]
    pares_paridad = sorted({(f["corte"], f["alternativo"]) for f in filas
                            if f["corte"] >= 0 and f["alternativo"] >= 0 and f["eleccion"] != "lado de la camara"})
    simetricos = []
    for a, b in sorted(set(pares)):
        ca, cb = comun[a], comun[b]
        lados = ca["yaw"] * cb["yaw"] < 0                       # obligatorio: cada opción en un lado distinto
        espejo = abs(ca["yaw"] + cb["yaw"]) < 1e-3 and all(
            ca[k] == cb[k] for k in ("pitch", "pitchDelta", "dist", "distDelta", "seconds", "nodeA", "nodeC"))
        simetricos.append(dict(par=["0x%02X" % a, "0x%02X" % b], yaw=[ca["yaw"], cb["yaw"]], lados_opuestos=lados,
                               espejo_exacto=espejo))
        if not lados:
            errores.append("par de cortes 0x%02X / 0x%02X: las dos opciones caen del mismo lado" % (a, b))
    res_comun = dict(fuente="archivo 2, palabra 5", cortes=comun, usados_por_el_codigo=sorted(usados[1]),
                     usados_sin_duracion=vacios_usados, pares_simetricos=simetricos, acciones_de_ataque=filas,
                     llamadas=llamadas)
    json.dump(res_comun, open(os.path.join(out, "camara_comun.json"), "w", encoding="utf-8"), indent=1, ensure_ascii=False)
    # --- por personaje
    resumen = []
    for spec in sys.argv[4:]:
        ch, nombre = spec.split(":")
        ch = int(ch, 0)
        m = members(read_id(afs, 0x590 + ch * 10))
        _hdr, recs = parse_pmdl(m[2])
        nodos = {r["node"] for r in recs}
        tabla = cut_table(m[0x1B])
        err = []
        for i, c in enumerate(tabla):
            for k in ("nodeA", "nodeA2", "nodeC", "nodeC2"):
                if c[k] not in nodos:
                    err.append("corte %d: %s = %d no es un nodo del modelo" % (i, k, c[k]))
            if c["seconds"] < 0:
                err.append("corte %d: duracion negativa" % i)
        if len(tabla) < 10:
            err.append("tabla del personaje: %d cortes, el codigo pide hasta el 9" % len(tabla))
        anims = {}
        for mi, uso in ((36, "DemoCam_PlayCharAnim0 (flag 0xD7)"), (37, "DemoCam_PlayCharAnim1 (flag 0xD8)"),
                        (38, "DemoCam_PlayCharAnim2 (flag 0xD9)"), (39, "obj + 0x914 (sin uso encontrado)"),
                        (40, "DemoCam_PlayObjAnim 0 (entrada)"), (41, "DemoCam_PlayObjAnim 1"), (42, "DemoCam_PlayObjAnim 2")):
            a = cman(m[mi])
            if a is None:
                err.append("miembro %d no es CMAn" % mi)
                continue
            a["uso"] = uso
            for cnl in a["canales"]:
                ts = [k[0] for k in cnl["claves"]]
                if ts != sorted(ts):
                    err.append("CMAn %d canal %s: tiempos no crecientes" % (mi, cnl["valor"]))
                if ts and (ts[0] < -0.01 or ts[-1] > a["longitud"] + 0.01):
                    err.append("CMAn %d canal %s: claves fuera de 0..%g" % (mi, cnl["valor"], a["longitud"]))
            anims[mi] = a
        nombres_cortes = {0: "tecnica ranura 2 (BtlSuper_RequestCut)", 1: "tecnica ranura 3", 2: "Ultimate ranura 4",
                          3: "inicio de Ultimate (0x105)", 4: "transformacion: inicio", 5: "transformacion: final",
                          6: "transformacion: espera de carga", 7: "agarre / lanzamiento A", 8: "agarre / lanzamiento B",
                          9: "remate de tecnica de rush"}
        for i, c in enumerate(tabla):
            c["uso"] = nombres_cortes.get(i, "(sin peticion en el codigo)")
        res = dict(personaje=ch, nombre=nombre, cortes=tabla, animaciones_camara=anims, errores=err)
        json.dump(res, open(os.path.join(out, "camara_%s.json" % nombre), "w", encoding="utf-8"), indent=1, ensure_ascii=False)
        errores += ["%s: %s" % (nombre, e) for e in err]
        resumen.append((nombre, ch, tabla, anims, err))
    # --- informe
    md = ["# Cámara de batalla — datos extraídos y comprobados (SLUS-21678)", "",
          "Generado por `Scripts/extraccion/extract_camara.py`. Comportamiento completo y fuentes: `COMPORTAMIENTO_CAMARA.md`.", "",
          "## Comprobaciones", ""]
    md += ["- **Errores: %d**" % len(errores)] + ["  - " + e for e in errores]
    md += ["- Tabla común: %d cortes; el código pide %d índices distintos (máximo %d)." % (len(comun), len(usados[1]), max(usados[1])),
           "- Cortes comunes pedidos por el código sin duración (válido: el corte se sostiene con HOLD o lo termina la acción): %s"
           % (vacios_usados or "ninguno"),
           "- Pares elegidos por el lado de la cámara o por jugador: en lados opuestos %d/%d; espejo exacto %d/%d (%s)."
           % (sum(s["lados_opuestos"] for s in simetricos), len(simetricos), sum(s["espejo_exacto"] for s in simetricos),
              len(simetricos), ", ".join("%s/%s %g/%g%s" % (s["par"][0], s["par"][1], s["yaw"][0], s["yaw"][1],
                                                             "" if s["espejo_exacto"] else " (encuadre distinto)")
                                         for s in simetricos)),
           "- Pares de ataque elegidos por paridad de fotograma (variantes, sin requisito de lado): %s."
           % ", ".join("0x%02X/0x%02X" % p for p in pares_paridad),
           "- Nodos de todos los cortes propios presentes en el esqueleto del personaje; claves de las animaciones CMAn "
           "en orden y dentro de su longitud (ver errores).", ""]
    md += ["## Tabla común (tabla 1)", "", "| # | órbita (nodo A→A2) | mira (C→C2) | yaw° | pitch° | dist | s | flags corte | flags |",
           "|---|---|---|---|---|---|---|---|---|"]
    for i, c in enumerate(comun):
        md.append("| 0x%02X | %d→%d | %d→%d | %g%+g | %g%+g | %g%+g | %g | %s | %s |" % (
            i, c["nodeA"], c["nodeA2"], c["nodeC"], c["nodeC2"], c["yaw"], c["yawDelta"], c["pitch"], c["pitchDelta"],
            c["dist"], c["distDelta"], c["seconds"], ",".join(c["cutFlags"]), ",".join(c["flags"])))
    md += ["", "## Quién pide cada corte (código)", "", "| fichero | función | tabla | índice |", "|---|---|---|---|"]
    for l in llamadas:
        md.append("| %s:%d | %s | %s | `%s` |" % (l["fichero"], l["linea"], l["funcion"], l["tabla"], l["indice"]))
    md += ["", "Acciones de ataque con corte (tabla de ataques del archivo 2, `+0x11 / +0x12`):", "",
           "| acción | corte | alternativo | elección |", "|---|---|---|---|"]
    for f in filas:
        if f["corte"] >= 0:
            md.append("| %s | 0x%02X | %s | %s |" % (f["accion"], f["corte"], ("0x%02X" % f["alternativo"]) if f["alternativo"] >= 0 else "-", f["eleccion"]))
    for nombre, ch, tabla, anims, err in resumen:
        md += ["", "## %s (personaje %d): cortes propios (tabla 0)" % (nombre, ch), "",
               "| # | uso | órbita | mira | yaw° | pitch° | dist | s | flags corte | flags |", "|---|---|---|---|---|---|---|---|---|---|"]
        for i, c in enumerate(tabla):
            md.append("| %d | %s | %d→%d | %d→%d | %g%+g | %g%+g | %g%+g | %g | %s | %s |" % (
                i, c["uso"], c["nodeA"], c["nodeA2"], c["nodeC"], c["nodeC2"], c["yaw"], c["yawDelta"], c["pitch"],
                c["pitchDelta"], c["dist"], c["distDelta"], c["seconds"], ",".join(c["cutFlags"]), ",".join(c["flags"])))
        md += ["", "Animaciones de cámara (CMAn):", "", "| miembro | uso | longitud | canales | claves |", "|---|---|---|---|---|"]
        for mi, a in sorted(anims.items()):
            md.append("| %d | %s | %g | %s | %d |" % (mi, a["uso"], a["longitud"], ", ".join(str(c["valor"]) for c in a["canales"]),
                                                        sum(len(c["claves"]) for c in a["canales"])))
    md += ["", "## Constantes del código", ""] + ["- **%s**: %s" % (k, json.dumps(v, ensure_ascii=False) if isinstance(v, dict) else v)
                                                for k, v in CONSTANTES.items()]
    open(os.path.join(out, "camara_datos.md"), "w", encoding="utf-8").write("\n".join(md) + "\n")
    json.dump(CONSTANTES, open(os.path.join(out, "camara_constantes.json"), "w", encoding="utf-8"), indent=1, ensure_ascii=False)
    print("comun", len(comun), "cortes; personajes", len(resumen), "; errores", len(errores))
    for e in errores[:20]:
        print("  ", e)


if __name__ == "__main__":
    main()
