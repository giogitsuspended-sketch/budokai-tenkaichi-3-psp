#!/usr/bin/env python3
"""Extrae la lista de comandos (habilidades) de cada personaje de SLUS-21678 y la confirma contra el juego.

    python3 extract_comandos.py <PZS3US1.AFS original> <salida> [indice ...]     (sin índices: todos)

Fuente: archivo de modelo 0x590 + c*10, miembros de texto (UTF-16 con BOM) por idioma, el que el juego elige con
`gProgress->unk00 + 0x2D` (entrada base 1 → miembro 0x2C + idioma): 43 japonés, 44 inglés (EE. UU.), 46 inglés
(Europa), 47 español, 48 alemán, 49 francés, 50 italiano, 51 coreano. Se usan 44 (nombres en inglés, el idioma del
disco) y 47 (español).

Formato de cada línea (verificado en los 161 personajes con modelo):
  !F$n<texto>        categoría n (0 Ataques especiales, 1 Técnicas de rush, 2 Técnicas propias, 3 Combos, ...)
  !F*abc<nombre>     movimiento; coste: a = 1 necesita el modo MAX power; b = barras de ki (×20000); c = stocks de
                     blast (×100000)
  !F%0<texto>        condición ("During Rush", "After Full Power Smash Hit"...)
  !F%1<texto>        nota ("Chargeable", "(Forward Side)"...)
  !D#<PAD=...>       comando para todos los mandos de PS2
  !1# !4# !8#        comando por tipo de mando cuando difieren (1 = mando de PS2 por defecto; 4 y 8 = las otras
                     configuraciones del juego); !2# = mando de Wii (el disco comparte el texto con esa versión)
  &086               aparece delante de algunas líneas (286 en todo el disco); significado sin identificar
Símbolos de PS2: □ △ ○ × ↑ ↓ ← → Ｌ２ Ｒ３, ＋ (a la vez / luego), ／ (o), （） (opcional / grupo), ♂ (mantener:
se puede cargar), ＊ (pulsar repetidamente).

Confirmación (include/battle/btl_char_ctl.h, btl_act_i.h, btl_act_j.c; btl_tech_a.h / btl_tech_b.h):
  L2+○ / L2+↑+○        condiciones 113 / 114 (CHARGE_GUARD)   -> habilidad ranura 0 / 1, coste = stocks del parámetro
  L2+△ / L2+↑+△ / L2+↓+△  condiciones 108 / 109 / 110 (CHARGE_BLAST) -> técnica ranura 2 / 3 / 4, coste = ki del parámetro;
                       la ranura 4 (Ultimate) necesita el modo potenciado (flag 6) = 'a' del coste
  R3 (+ dirección)     condiciones 99..103 -> transformación, coste = transCost del parámetro
  R3 mantenido + dir   condiciones 104..106 -> fusión, coste = fusionCost del parámetro
"""
import json, os, re, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from afs_list import toc  # noqa: E402
from extract_model import members  # noqa: E402

GLIFOS = {"□": "Cuadrado", "△": "Triangulo", "○": "Circulo", "×": "X", "↑": "Arriba", "↓": "Abajo", "←": "Izq",
          "→": "Der", "＋": " + ", "／": " o ", "（": "(", "）": ")", "♂": " [mantener]", "＊": " [repetir]"}
CATEGORIAS_ES = {}
# Personajes identificados (reglas_de_extraccion.md, regla 5). El resto se reconoce por sus ataques especiales.
CONOCIDOS = {0: "Goku (Early)", 1: "Goku (Mid)", 2: "Goku (Mid) SSJ", 13: "Gohan (Kid)", 14: "Gohan (Mid)",
             15: "Gohan (Mid) SSJ", 16: "Gohan (Mid) SSJ2", 17: "Gohan (Adult)"}


def traducir(pad):
    """Símbolos de PS2 -> texto. Los pasos de una secuencia se separan con ", "; ＋ y ／ unen pasos."""
    s = pad.replace("Ｌ２", "\x01").replace("Ｒ３", "\x02").replace("Ｌ１", "\x03").replace("Ｒ１", "\x04")
    nombres = {"\x01": "L2", "\x02": "R3", "\x03": "L1", "\x04": "R1"}
    tecla = set("□△○×↑↓←→\x01\x02\x03\x04")
    out = []
    prev = None  # "fin" si lo anterior cierra un paso (tecla, ♂, ＊, ）)
    for ch in s:
        abre = ch in tecla or ch == "（"
        if abre and prev == "fin":
            out.append(", ")
        out.append(nombres.get(ch) or GLIFOS.get(ch, ch))
        if ch == "）":
            out.append(" ")
            continue  # el paréntesis de cierre conserva el estado de lo que tenía dentro ("(… +) □" no lleva coma)
        prev = "fin" if (ch in tecla or ch in "♂＊") else "une"
    return re.sub(r"\s+", " ", "".join(out)).replace("( ", "(").replace(" )", ")").strip()

def a_psp(texto_ps2):
    """Comando de PS2 ya traducido -> PSP según Docs/controles_psp.md."""
    return (texto_ps2.replace("L2", "L").replace("R3", "SELECT").replace("L1", "R")
            .replace("R1", "Cruceta arriba").replace("R2", "Cruceta abajo"))


def parsear(texto):
    movs, cat = [], None
    actual = None
    for line in texto.split("\n"):
        line = line.rstrip("\r")
        m = re.match(r"!([0-9A-Z])((?:&\d+)?)([#$*%])(.*)$", line)
        if not m:
            continue
        tipo, cond, marca, resto = m.groups()
        if tipo == "F" and marca == "$":
            cat = dict(n=int(resto[0]) if resto[:1].isdigit() else -1, nombre=resto[1:] if resto[:1].isdigit() else resto)
            continue
        if tipo == "F" and marca == "*":
            coste, nombre = resto[:3], resto[3:]
            actual = dict(categoria=cat["nombre"] if cat else "", categoria_n=cat["n"] if cat else -1, nombre=nombre,
                          coste_codigo=coste, max_power=coste[0] == "1", ki=int(coste[1]) * 20000,
                          stocks=int(coste[2]), condiciones=[], notas=[], comandos={}, marca=cond or "")
            movs.append(actual)
            continue
        if actual is None:
            continue
        if tipo == "F" and marca == "%":
            (actual["condiciones"] if resto[:1] == "0" else actual["notas"]).append(resto[1:])
            continue
        if marca == "#":
            pm = re.search(r"<PAD=([^>]*)>", resto)
            if pm:
                actual["comandos"][tipo] = pm.group(1)
    return movs


def leer_texto(m, i):
    t = m[i]
    return t[2:].decode("utf-16-le", "replace").replace("\0", "") if len(t) > 2 else ""


def u32(d, o):
    return struct.unpack_from("<I", d, o)[0]


def confirmar(mov, m):
    """Devuelve (acción del juego, resultado de la confirmación o None si no aplica)."""
    cmd_original = mov["comandos"].get("1") or mov["comandos"].get("D") or ""
    cargable = cmd_original.endswith("♂") and "Ｌ２" in cmd_original
    cmd = cmd_original[:-1] if cargable else cmd_original
    p, sup, sk = m[0x11], m[0x17], m[0x18]
    tabla = {"Ｌ２＋○": ("habilidad ranura 0 (cond. 113, acciones 0xFD/0xFF/0x101)", "skill", 0),
             "Ｌ２＋↑＋○": ("habilidad ranura 1 (cond. 114, acciones 0xFE/0x100/0x102)", "skill", 1),
             "Ｌ２＋△": ("tecnica ranura 2 (cond. 108)", "super", 0),
             "Ｌ２＋↑＋△": ("tecnica ranura 3 (cond. 109)", "super", 1),
             "Ｌ２＋↓＋△": ("Ultimate ranura 4 (cond. 110, necesita modo potenciado)", "super", 2)}
    if cmd in tabla:
        acc, kind, i = tabla[cmd]
        if kind == "skill":
            real = struct.unpack_from("<b", sk, 0x94 + i)[0]
            ok = real == mov["stocks"] and mov["ki"] == 0
            return acc, dict(ok=ok, detalle="stocks: lista %d, parametro %d" % (mov["stocks"], real))
        real = struct.unpack_from("<i", sup, 0x19C + i * 4)[0]
        ok = real == mov["ki"] and mov["max_power"] == (i == 2)
        det = "ki: lista %d, parametro %d; MAX power: %s" % (mov["ki"], real, mov["max_power"])
        if cargable:
            # tipo de técnica del parámetro (+0x13E): 2 = carga (dispara al soltar o al agotar el tiempo, acciones 0x10F..0x111)
            tipo = struct.unpack_from("<b", sup, 0x13E + i)[0]
            ok = ok and tipo == 2
            det += "; cargable: tipo de tecnica del parametro %d (2 = carga)" % tipo
            acc += ", cargable (accion de carga 0x10F..0x111)"
        return acc, dict(ok=ok, detalle=det)
    if "Ｒ３" in cmd:
        if "♂" in cmd:
            costes = [c for c in p[0xAE:0xB1] if c not in (0, 0xFF)]
            ok = mov["stocks"] in costes
            return "fusion (cond. 104..106, R3 mantenido 12 f + direccion)", dict(
                ok=ok, detalle="stocks: lista %d, fusionCost del parametro %s" % (mov["stocks"], costes))
        costes = [c for t, c in zip(p[0x98:0x9C], p[0x9C:0xA0]) if t != 0xFF]
        if mov["stocks"] == 0:
            return "regreso de forma (cond. 99..103)", dict(
                ok=bool(costes), detalle="regreso: la lista no indica coste; transCost del parametro %s" % costes)
        ok = mov["stocks"] in costes
        return "transformacion (cond. 99..103: R3 neutro o con direccion)", dict(
            ok=ok, detalle="stocks: lista %d, transCost del parametro %s" % (mov["stocks"], costes))
    return None, None


# ---- Confirmación de combos y técnicas de rush (analisis_combos.py / analisis_remates.py / analisis_selector.py) ----
# Remates del combo: código = parámetro +0x84 [(pulsaciones + 4) % 5] (BtlDecide_Attack, máscara 0x200000:
# "BtlParam_GetUnk84((chr+0xD60 + 4) % 5)"); 644/644 en los 161 personajes.
REMATES = {0: ("Heavy Finish", "0x60"), 1: ("Kiai Cannon", "0x61"), 2: ("Blaster Wave", "0x62"),
           3: ("Flying Kick", "0x63"), 4: ("Rush Ki Wave", "0x66"), 5: ("Rolling Hammer", "0x64/0x65")}
# Nombre corto que usan las variantes Step-In / Sway para cada remate
REMATE_CORTO = {0: ("Heavy",), 1: ("Kiai Cannon",), 2: ("Blaster Wave", "Blast Wave"), 3: ("Flying Kick",),
                4: ("Ki Wave",), 5: ("Rolling Hammer",)}
CONTRAS = {0: "Auto-Counter", 1: "Auto-Heavy Counter", 2: "Auto-Ki Blast Cannon Counter",
           3: "Auto-Blaster Wave Counter", 4: "Auto-Flying Kick Counter"}
# Bits de habilidad que el código comprueba con BtlAct_TestAttackSkill (flags2, palabra 1) y
# BtlAct_TestPoweredSkill (flags3, palabra 2) y que btl_act_i.h asocia a una entrada concreta.
BITS_CODIGO = {(1, 0): "flags2 & 1: paso adelante 0x1E / Step-In", (1, 3): "flags2 & 8: paso de desvanecimiento 0x20..0x23",
               (1, 11): "flags2 & 0x800: arriba + blast 0x5E", (1, 13): "flags2 & 0x2000: golpe desvanecido 0x5A..0x5D",
               (1, 19): "flags2 & 0x80000: agarre 0xB6", (2, 3): "flags3 & 8 (MAX): dash desvanecido 0x35",
               (2, 12): "flags3 & 0x1000 (MAX): BtlAct_QueueComboFinish"}
# Discrepancias conocidas (se mantienen como NO, con su explicación en el índice).
DISCREPANCIAS = {(27, "Hyper Smash"): "Ten Shin Han: los 9 textos de idioma dicen que no necesita MAX, pero su "
                 "parámetro tiene flags3 & 1, el bit que en los otros 160 personajes acompaña a 'necesita MAX'. "
                 "Ningún bit del parámetro explica la excepción; comprobar en el juego o en el código del smash."}
# Mecánica (categoría, comando PS2, condición, MAX) -> bit (palabra, bit) que la habilita; None = todos la tienen.
# Todas 161/161 en el disco.
MECANICAS = {
    (1, '○', 'During Rush', False): None, (1, '↑＋△♂', 'During Rush', False): (1, 11),
    (1, '↓＋△♂', 'During Rush', False): (1, 0),
    (2, '×（↑／↓／←／→＋）□', 'After Full Power Smash Hit', False): None,
    (2, '○', 'Immediately after Vanishing attack', False): None, (2, '↑＋□', 'Immediately before Rush Attack Hit', False): None,
    (2, '○', 'Immediately before Z Counter Hit', False): None,
    (2, '（↑／↓／←／→）＋○', 'During Rush', False): (1, 3),
    (2, '○', 'While opponent is in High Speed Rush Movement', False): (1, 3),
    (2, '×↑＋△♂', '', False): (1, 0), (2, '×↓＋△♂', '', False): (1, 0), (2, '×○', '', False): (1, 0),
    (2, '○', 'After Full Power Smash Hit', False): (1, 14), (2, '（↑／↓／←／→＋）△', 'After Full Power Smash Hit', False): (1, 13),
    (2, '○＋△', 'Immediately before Rush Attack Hit', False): (1, 7),
    (2, '（↑／↓／←／→＋）□', 'While attacking opponent with Z Burst Attack', False): (1, 13),
    (2, '↑＋△', 'Near stunned opponent', False): (1, 19), (2, '（↑／↓／←／→）＋○', '', True): (2, 3),
    (3, '□□□□□□□', '', False): None,
    (3, '□□□□↑＋△♂×□□□□□', '', False): (1, 11), (3, '□□□□↑＋△♂×□□□□△', '', False): (1, 11),
    (3, '□□□□↑＋△♂×△□□□□□', '', False): (1, 11), (3, '□□□□↑＋△♂×△□□□□△', '', False): (1, 11),
    (3, '□□□□↑＋△♂×□□□□△△', '', True): (2, 20), (3, '□□□□↑＋△♂×△□□□□△△', '', True): (2, 20),
    (3, '□□□□□×', '', False): (1, 0), (3, '□□□□□×（↑／↓＋）□', '', False): (1, 0),
    (3, '△□', 'While attacking opponent with Z Burst Attack', False): (1, 13),
    (3, '△□△', 'While attacking opponent with Z Burst Attack', True): (2, 12),
    (3, '△□', 'After Dash Smash Hit', False): (1, 20), (3, '↓＋△□', 'After Dash Smash Hit', False): (1, 20),
    (3, '△♂', 'Immediately after Jump Smash Hit', False): (1, 22), (3, '□＊', '', True): (2, 4),
    (3, '△△□', 'After Ground Slash Hit', False): (1, 17), (3, '△△□△', 'After Ground Slash Hit', True): (1, 17),
    (3, '△', 'Immediately after Auto-Counter Hit', False): (1, 8), (3, '△△□', 'After Heavy Finish Hit', False): (1, 18),
    (3, '↑＋△', 'After Heavy Finish Hit', False): (1, 28), (3, '△△□△', 'After Heavy Finish Hit', True): (2, 14),
    (3, '↑＋△□', 'After Ground Slash Hit', False): (1, 27),
    (3, '△', 'Immediately after Full Charge Ki Blast Cannon Hit', False): (1, 21),
    (3, '↓＋△', 'Immediately after Full Charge Blaster Wave Hit', False): (1, 29),
    (3, '↓＋△△', 'Immediately after Full Charge Blaster Wave Hit', True): (1, 29),
    (3, '△□', 'After Rolling Hammer Hit', False): (1, 23), (3, '△□△', 'After Rolling Hammer Hit', True): (1, 23),
    (3, '□△', 'Immediately after Full Power Rush Ki Wave Hit', False): (1, 25),
    (3, '↓＋△', 'After Rolling Hammer Hit', False): (1, 24), (3, '↓＋△△', 'After Rolling Hammer Hit', True): (1, 24),
    (3, '□△', 'Immediately after Full Power Rush Ki Wave Hit', True): (2, 18),
    (2, '△', 'Immediately after Sonic Sway', False): (1, 8),
    (3, '□□□', 'Immediately after Full Charge Ki Blast Cannon Hit', False): (1, 26),
}


def confirmar_combo(mov, m):
    """Combos y técnicas de rush: (descripción, confirmación) o (None, None) si no hay regla."""
    p = m[0x11]
    cmd = mov["comandos"].get("1") or mov["comandos"].get("D") or ""
    base = cmd.rstrip("♂")
    nombre = mov["nombre"].replace("Swaｙ", "Sway")
    palabras = struct.unpack_from("<III", p, 0x10)
    # remate del combo: □ x n, △
    if mov["categoria_n"] == 1 and base.endswith("△") and base[:-1] and set(base[:-1]) == {"□"}:
        n = len(base) - 1
        cod = p[0x84 + (n + 4) % 5]
        esperado, acc = REMATES.get(cod, ("?", "?"))
        return ("remate del combo (accion %s)" % acc,
                dict(ok=nombre == esperado, detalle="tabla +0x84[(%d + 4) %% 5] = %d -> %s" % (n, cod, esperado), fuente="codigo"))
    # remate tras paso adelante: × △
    if mov["categoria_n"] == 2 and base == "×△":
        v = p[0x8A]
        cortos = REMATE_CORTO.get(v // 2, ())
        pref = "Sway" if v & 1 else "Step"
        ok = any(c in nombre for c in cortos) and nombre.lower().startswith(pref.lower())
        return ("paso + remate (accion 0x1E, %s)" % ("0x40 delante" if v & 1 else "sin 0x40"),
                dict(ok=ok, detalle="+0x8A = %d: remate %d (%s), %s" % (v, v // 2, "/".join(cortos), pref), fuente="codigo"))
    # Step-In / Sway de × ↑/↓ + △
    if mov["categoria_n"] == 2 and base in ("×↑＋△", "×↓＋△"):
        v = p[0x8B]
        pref = "Sway" if v == 1 else "Step-In"
        return ("paso + %s (0x40 delante si Sway)" % ("arriba + blast 0x5E" if "↑" in base else "abajo + blast 0x5F"),
                dict(ok=nombre.startswith(pref) and bool(palabras[1] & 1), detalle="+0x8B = %d -> %s; flags2 & 1" % (v, pref), fuente="codigo"))
    # contra automática durante el rush
    if mov["categoria_n"] == 1 and base == "○" and mov["condiciones"] == ["During Rush"]:
        v = p[0x88]
        return ("contra automatica", dict(ok=nombre == CONTRAS.get(v), detalle="+0x88 = %d -> %s" % (v, CONTRAS.get(v)), fuente="codigo"))
    if mov["categoria_n"] == 2 and base == "×○":
        v = p[0x89]
        esp = "Step-In Sway" if v == 5 else "Step-In " + CONTRAS.get(v, "?")
        return ("paso + contra (0x40 si +0x89 = 5, si no 0x69)",
                dict(ok=nombre.lower() == esp.lower() and bool(palabras[1] & 1), detalle="+0x89 = %d -> %s" % (v, esp), fuente="codigo"))
    # Blast Combo 1: tras el golpe desvanecido número +0x72 (copiado a chr+0xD74, límite de golpes desvanecidos)
    mm = re.search(r"after the (1st|2nd|3rd) Vanishing attack", " ".join(mov["condiciones"]))
    if mm:
        n = {"1st": 1, "2nd": 2, "3rd": 3}[mm.group(1)]
        v = struct.unpack_from("<h", p, 0x72)[0]
        ok = n == v and bool(palabras[2] >> 12 & 1)
        return ("remate de combo tras golpes desvanecidos (BtlAct_QueueComboFinish)",
                dict(ok=ok, detalle="+0x72 = %d golpes desvanecidos; flags3 & 0x1000" % v, fuente="codigo"))
    # Hyper Smash (smash cargado en el aire): lo tienen todos; necesita MAX power si flags3 & 1
    # (BtlAct_TestPoweredSkill(1): habilidad que exige el modo potenciado)
    if mov["categoria_n"] == 2 and cmd == "（↑／↓／←／→＋）□♂" and not mov["condiciones"]:
        f3 = bool(palabras[2] & 1)
        return ("smash cargado (Hyper Smash)", dict(ok=mov["max_power"] == f3,
                detalle="MAX en la lista: %s; flags3 & 1: %s" % (mov["max_power"], f3), fuente="datos"))
    k = (mov["categoria_n"], cmd, "; ".join(mov["condiciones"]), mov["max_power"])
    if k in MECANICAS:
        bit = MECANICAS[k]
        if bit is None:
            return ("comun a todos los personajes", dict(ok=True, detalle="presente en los 161", fuente="datos"))
        w, b = bit
        ok = bool(palabras[w] >> b & 1)
        fuente = "codigo" if bit in BITS_CODIGO else "datos"
        txt = BITS_CODIGO.get(bit, "%s bit %d (0x%X)" % (("flags", "flags2", "flags3")[w], b, 1 << b))
        return ("habilitado por " + txt, dict(ok=ok, detalle="bit del parametro: %s" % ("si" if ok else "NO"), fuente=fuente))
    return None, None

def main():
    afs, out = sys.argv[1], sys.argv[2]
    pedidos = [int(x, 0) for x in sys.argv[3:]]
    os.makedirs(out, exist_ok=True)
    ents, _ = toc(afs)
    resumen = []
    total_ok = total_conf = total_sin = 0
    with open(afs, "rb") as f:
        for c in (pedidos or range(170)):
            fid = 0x590 + c * 10
            if fid - 1 >= len(ents):
                break
            off, size = ents[fid - 1]
            if size < 4096:
                continue
            f.seek(off)
            d = f.read(size)
            if u32(d, 0) != 252:
                continue
            m = members(d)
            movs = parsear(leer_texto(m, 44))
            es = parsear(leer_texto(m, 47))
            # español: se empareja por (categoría, coste, comando de PS2) en orden, no por posición
            usados = set()
            for a in movs:
                ka = (a["categoria_n"], a["coste_codigo"], a["comandos"].get("1") or a["comandos"].get("D"),
                      tuple(sorted(a["comandos"].items())))
                for j, b in enumerate(es):
                    kb = (b["categoria_n"], b["coste_codigo"], b["comandos"].get("1") or b["comandos"].get("D"),
                          tuple(sorted(b["comandos"].items())))
                    if j not in usados and ka == kb:
                        usados.add(j)
                        a["nombre_es"] = b["nombre"]
                        a["categoria_es"] = b["categoria"]
                        a["condiciones_es"] = b["condiciones"]
                        a["notas_es"] = b["notas"]
                        break
            confs = []
            for mv in movs:
                for k, v in list(mv["comandos"].items()):
                    if k != "2":
                        mv.setdefault("comandos_legibles", {})[k] = traducir(v)
                base_ps2 = mv.get("comandos_legibles", {}).get("1") or mv.get("comandos_legibles", {}).get("D") or ""
                mv["comando_psp"] = a_psp(base_ps2)
                acc, conf = confirmar(mv, m)
                if not acc:
                    acc, conf = confirmar_combo(mv, m)
                if acc:
                    mv["accion_juego"] = acc
                    mv["confirmacion"] = conf
                    confs.append(conf["ok"])
            total_ok += sum(confs)
            total_conf += len(confs)
            esp = [mv["nombre"] for mv in movs if mv["categoria_n"] == 0]
            nombre_fich = "c%03d" % c
            sin_regla = sum(1 for mv in movs if not mv.get("accion_juego"))
            res = dict(personaje=c, archivo_modelo="0x%X" % fid, movimientos=movs,
                       confirmados="%d/%d" % (sum(confs), len(confs)), sin_regla=sin_regla)
            total_sin += sin_regla
            with open(os.path.join(out, nombre_fich + ".json"), "w", encoding="utf-8") as g:
                json.dump(res, g, ensure_ascii=False, indent=1)
            md = ["# Lista de comandos — personaje %d%s (modelo 0x%X)" % (c, (" " + CONOCIDOS[c]) if c in CONOCIDOS else "", fid), "",
                  "Confirmados contra el juego: %s (comando de PS2 → condición de entrada → ranura; coste contra los "
                  "parámetros del personaje)." % res["confirmados"], "",
                  "Comando PSP según `controles_psp.md` (L2 → L, R1/R2 → cruceta ↑/↓, L1 → R, R3 → SELECT). "
                  "Coste: MAX = necesita el modo MAX power; ki en unidades del juego (20000 = 1 barra); stocks de blast.",
                  ""]
            cat = None
            for mv in movs:
                if mv["categoria"] != cat:
                    cat = mv["categoria"]
                    md += ["", "## %s%s" % (cat, (" / " + mv.get("categoria_es", "")) if mv.get("categoria_es") else ""), "",
                           "| Movimiento | Comando PS2 | Comando PSP | Condición | Notas | Coste | Juego |",
                           "|---|---|---|---|---|---|---|"]
                cmds = mv.get("comandos_legibles", {})
                cmd = cmds.get("1") or cmds.get("D") or ""
                if "4" in cmds and cmds["4"] != cmd:
                    cmd += " (tipo 4: %s; tipo 8: %s)" % (cmds.get("4", ""), cmds.get("8", ""))
                coste = []
                if mv["max_power"]:
                    coste.append("MAX")
                if mv["ki"]:
                    coste.append("ki %d" % mv["ki"])
                if mv["stocks"]:
                    coste.append("%d stock%s" % (mv["stocks"], "s" if mv["stocks"] > 1 else ""))
                juego = ""
                if mv.get("accion_juego"):
                    juego = "%s %s (%s)" % ("OK" if mv["confirmacion"]["ok"] else "NO", mv["accion_juego"],
                                            mv["confirmacion"].get("fuente", "codigo"))
                nom = mv["nombre"] + ((" / " + mv["nombre_es"]) if mv.get("nombre_es") and mv["nombre_es"] != mv["nombre"] else "")
                md.append("| %s%s | %s | %s | %s | %s | %s | %s |" % (
                    nom, " (&086)" if mv["marca"] else "", cmd, mv["comando_psp"], "; ".join(mv["condiciones"]), "; ".join(mv["notas"]),
                    " ".join(coste) or "-", juego))
            with open(os.path.join(out, nombre_fich + ".md"), "w", encoding="utf-8") as g:
                g.write("\n".join(md) + "\n")
            resumen.append((c, len(movs), res["confirmados"], ", ".join(esp)))
    idx = ["# Listas de comandos de todos los personajes (SLUS-21678)", "",
           "Una por personaje (`cNNN.md` / `cNNN.json`, NNN = índice del juego). Confirmación global: **%d/%d** "
           "entradas; %d sin regla." % (total_ok, total_conf, total_sin),
           "", "Confirmado = comando de PS2 → condición de entrada del juego → ranura / transformación / fusión, y su coste "
           "(ki, stocks, MAX power) contra los parámetros del personaje. Combos y técnicas de rush: remates por la tabla "
           "+0x84 (y +0x8A..0x8B, +0x88..0x89, +0x72) con la fórmula del código, y cada mecánica por el bit de habilidad "
           "que la habilita. Fuente *codigo* = lo dice `btl_act_i.h`; *datos* = la regla se cumple en los 161 "
           "personajes pero el código no la nombra todavía. Detalle del análisis en `ANALISIS_COMBOS.md`.",
           "", "| Índice | Personaje | Movimientos | Confirmados | Ataques especiales |", "|---|---|---|---|---|"]
    for c, n, conf, esp in resumen:
        idx.append("| [%d](c%03d.md) | %s | %d | %s | %s |" % (c, c, CONOCIDOS.get(c, ""), n, conf, esp))
    noes = []
    for c, _n, _conf, _esp in resumen:
        d = json.load(open(os.path.join(out, "c%03d.json" % c), encoding="utf-8"))
        for mv in d["movimientos"]:
            if mv.get("confirmacion") and not mv["confirmacion"]["ok"]:
                noes.append("- Personaje %d, %s: %s. %s" % (c, mv["nombre"], mv["confirmacion"]["detalle"],
                                                           DISCREPANCIAS.get((c, mv["nombre"]), "")))
    if noes:
        idx += ["", "## Discrepancias", ""] + noes
    with open(os.path.join(out, "INDICE.md"), "w", encoding="utf-8") as g:
        g.write("\n".join(idx) + "\n")
    print("personajes", len(resumen), "confirmados", total_ok, "de", total_conf, "sin regla", total_sin)


if __name__ == "__main__":
    main()
