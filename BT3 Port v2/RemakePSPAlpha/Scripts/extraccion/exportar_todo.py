#!/usr/bin/env python3
"""Exporta todo el plantel y todos los escenarios al formato del port de PSP y escribe los índices.
    python3 exportar_todo.py <PZS3US1.AFS original> <carpeta assets> [--hilos N] [--charas 1,2,..] [--escenarios 0,1,..]
                             [--sin-personajes] [--sin-escenarios] [--informe-docs ruta.md] [--slus SLUS_216.78]
                             [--afs2 PZS3US2.AFS] [--de-cero]
Escrito por Claude (equipo de escenarios), Docs/port/EXPORTAR_TODO_DISENO.md §6.1 y EXPORTAR_TODO_PLAN.md tarea 8.

- Plantel: plantel.plantel() (selector de personajes del juego, archivo 0x1C1). Cada forma (`chara`) se exporta una vez
  con los mismos exportadores y argumentos que exportar_personajes.sh, más su banco de voz (0xC7B + chara, PZS3US1: el
  inglés).
- Un fallo (excepción o código != 0) de una forma o un escenario no para el resto: se anota y no entra al índice.
  Forma base que falla -> sale el personaje; transformación que falla o no cabe (modelo > ARENA_MODELO, animaciones >
  ARENA_ANIM + COLA_ANIM) -> se quita solo esa forma. Trajes: los c<N>_n<T>.bin escritos (T 0..7) que caben.
- Paquete de efectos > TEC_BUF (c<N>_r<K>.bin) / KB_BUF (c<N>_kb.bin) o listado en efectos_omitidos.txt -> se borra
  (la técnica usa el sustituto) y va al informe. Nunca se descarta una forma por sus efectos.
- IA del oponente (export_psp_ia.py, RemakePSPAlpha_45): c<N>_ia.bin con cada forma (opcional: sin él el oponente
  con IA se queda quieto) y, con --slus, comun_ia.bin y caras.bin (sus tablas salen del ejecutable).
- Escenarios 0..34 (el 35 nunca: cuelga): export_psp_cielo.py, export_psp_mapa.py, export_psp_colision.py. Entra al
  índice si hay terreno; "no cabe" si la reserva (limites_psp.reserva_escenario) pasa de TOPE_ESCENARIO.
- Salida: roster.bin, escenarios.bin, informe_exportacion.md (y su copia en Docs/port con --informe-docs: solo
  nombres, tamaños y motivos, ningún dato del juego). Los nombres de escenario son los de las imágenes de nombre del
  disco (Source/repo/port/vita/vita_namefont.c, kStageNames, en orden de número de escenario).
Datos del juego: la salida no se comparte ni se sube (BT3Assets).
"""
import hashlib, inspect, multiprocessing, os, sys, time
from concurrent.futures import ProcessPoolExecutor, as_completed

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import limites_psp as L  # noqa: E402
from plantel import plantel  # noqa: E402
from indices_psp import escribir_roster, escribir_escenarios, leer_roster, leer_escenarios  # noqa: E402
from afs_list import read_id, toc  # noqa: E402
import tareas  # noqa: E402
from tareas import py  # noqa: E402
import export_psp_tamanos

ESCENARIOS = range(0, 35)
NOMBRES_ESCENARIO = [
    "Wasteland - Noon", "Rocky Area - Noon", "Planet Namek", "Dying Namek",
    "World Tournament Stage - Noon", "Kami's Lookout", "Cell Games Arena - Evening", "Supreme Kai's World",
    "Hyperbolic Time Chamber", "City Ruins - Noon", "Mountain Road - Noon", "Islands",
    "Kame House", "Planet - Night", "Glacier", "Ruined Earth",
    "Outer Space", "Penguin Village", "Hell", "Desert - Noon",
    "King's Castle", "Muscle Tower", "Mount Paozu", "Wasteland - Evening",
    "Wasteland - Night", "Rocky Area - Evening", "Rocky Area - Night", "World Tournament Stage - Evening",
    "Cell Game - Noon", "City Ruins - Evening", "City Ruins - Night", "Desert - Evening",
    "Desert - Night", "Mountain Road - Evening", "Planet - Evening",
]
VOZ = 0xC7B


def tam(ruta):
    return os.path.getsize(ruta) if os.path.exists(ruta) else None


def omitidos_lista():
    ruta = os.path.join(HERE, "efectos_omitidos.txt")
    if not os.path.exists(ruta):
        return set()
    return {l.split("#")[0].strip() for l in open(ruta, encoding="utf-8") if l.split("#")[0].strip()}


def banco_voz(afs, ents, c, out):
    """snd_voz_c<c>.bin como export_psp_sonido.py (mismo id y la misma comprobación de banco)."""
    from export_psp_sonido import banco_valido, suave
    fid = VOZ + c
    if fid - 1 >= len(ents):
        return "sin archivo"
    off, size = ents[fid - 1]
    with open(afs, "rb") as f:
        f.seek(off)
        b = f.read(size)
    if not b or banco_valido(b) is None:
        return "no es un banco"
    open(os.path.join(out, "snd_voz_c%d.bin" % c), "wb").write(suave(b))
    return "ok"


def exportar_forma(afs, ents, c, out, omitir):
    """Exporta la forma `c`. Devuelve {"ok", "motivo", "trajes", "efectos_omitidos", "avisos", "voz"}."""
    o = lambda nombre: os.path.join(out, "c%d_%s" % (c, nombre))  # noqa: E731
    paso = lambda nombre, *args: tareas.guion("c%d/%s" % (c, nombre), [afs], *args)  # noqa: E731
    r = {"chara": c, "ok": True, "motivo": "", "trajes": 0, "efectos_omitidos": [], "avisos": []}
    pasos = [("anim", ("export_psp_anims.py", afs, c, o("anim.bin"))),
             ("param", ("export_psp_params.py", afs, c, o("param.bin"))),
             ("camtec", ("export_psp_camtec.py", afs, c, o("camtec.bin"))),
             ("lugar", ("export_psp_lugar.py", afs, c, o("lugar.bin"))),
             ("cuerpo", ("export_psp_cuerpo.py", afs, c, o("cuerpo.bin"))),
             ("carga", ("export_psp_carga.py", afs, c, o("carga.bin"))),
             ("efectos", ("export_psp_efectos.py", afs, c, out)),
             ("cara", ("export_psp_cara.py", afs, c, o("cara.bin"))),
             ("ia", ("export_psp_ia.py", "--personaje", afs, c, o("ia.bin")))]
    for nombre, (script, *args) in pasos:
        ok, msg = paso(nombre, script, *args)
        if not ok:
            if nombre in ("anim", "param"):
                r.update(ok=False, motivo="%s: %s" % (nombre, msg))
                return r
            r["avisos"].append("%s: %s" % (nombre, msg))
    for n in range(8):
        ok, msg = paso("n%d" % n, "export_psp_model.py", afs, c, o("n%d.bin" % n), "--aureola", "--traje", n)
        t = tam(o("n%d.bin" % n))
        if ok and t is not None and t <= L.ARENA_MODELO:
            r["trajes"] |= 1 << n
            # pasada de sombra (cel shading, archivo opcional nuevo): sin él el port dibuja sin sombra
            ok_s, msg_s = paso("n%d_sombra" % n, "export_psp_sombra.py", afs, c, o("n%d_sombra.bin" % n), "--aureola", "--traje", n)
            if not ok_s:
                r["avisos"].append("sombra traje %d: %s" % (n, msg_s))
            # cara animada (opcional): sin ella la cara no se mueve
            ok_b, msg_b = paso("n%d_boca" % n, "export_psp_boca.py", afs, c, o("n%d_boca.bin" % n), "--traje", n)
            if not ok_b:
                r["avisos"].append("boca traje %d: %s" % (n, msg_b))
        elif ok and t is not None:
            r["avisos"].append("traje %d no cabe (%d > ARENA_MODELO %d)" % (n, t, L.ARENA_MODELO))
            os.remove(o("n%d.bin" % n))
        elif ents[0x590 + c * 10 + n - 1][1] > 64:
            # está en el disco y no ha salido: que se sepa, y que no quede el de otra vez
            r["avisos"].append("traje %d: %s" % (n, msg))
            for s in ("", "_sombra", "_boca"):
                if os.path.exists(o("n%d%s.bin" % (n, s))):
                    os.remove(o("n%d%s.bin" % (n, s)))
    if not r["trajes"] & 1:
        r.update(ok=False, motivo="modelo traje 0: no se exportó o no cabe en ARENA_MODELO")
        return r
    ta = tam(o("anim.bin")) or 0
    if ta > L.ARENA_ANIM + L.COLA_ANIM:
        r.update(ok=False, motivo="no cabe: animaciones %d > ARENA_ANIM + COLA_ANIM %d" % (ta, L.ARENA_ANIM + L.COLA_ANIM))
        return r
    # paquetes de efectos: los que no caben o están listados se borran (la técnica usa el sustituto)
    for k in range(8):
        nombre = "c%d_r%d.bin" % (c, k)
        t = tam(os.path.join(out, nombre))
        if t is not None and (t > L.TEC_BUF or nombre in omitir):
            os.remove(os.path.join(out, nombre))
            r["efectos_omitidos"].append("%s (%s)" % (nombre, "listado" if nombre in omitir else
                                                      "%d > TEC_BUF %d" % (t, L.TEC_BUF)))
    nombre = "c%d_kb.bin" % c
    t = tam(os.path.join(out, nombre))
    if t is not None and (t > L.KB_BUF or nombre in omitir):
        os.remove(os.path.join(out, nombre))
        r["efectos_omitidos"].append("%s (%s)" % (nombre, "listado" if nombre in omitir else
                                                  "%d > KB_BUF %d" % (t, L.KB_BUF)))
    r["voz"] = tareas.con_sello("c%d/voz" % c, [tareas.huella_guiones("export_psp_sonido.py"), tareas.huella_disco(afs)], lambda: banco_voz(afs, ents, c, out))
    return r


# escenarios con modelos sencillos, árboles y sombras de export_psp_sencillos.py ya aprobados
SENCILLOS = (0, 1, 2, 3, 4, 6, 7, 8, 10, 23, 24, 25, 26, 27, 28, 33)


# the same stage at another time of day: after the first one, whose simplified models they share (reducir_malla.reducir_forma)
OTRA_HORA = (23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34)


def exportar_escenario(afs, e, out):
    X = HERE
    r = {"esc": e, "nombre": NOMBRES_ESCENARIO[e], "cielo": False, "terreno": False, "col": False, "bytes": 0,
         "estado": "", "avisos": []}
    for clave, script in (("cielo", "export_psp_cielo.py"), ("terreno", "export_psp_mapa.py"),
                          ("col", "export_psp_colision.py")):
        ok, msg = py(os.path.join(X, script), afs, out, e)
        r[clave] = ok
        if not ok:
            r["avisos"].append("%s: %s" % (clave, msg))
    if r["cielo"] and e in (5, 7, 16, 24):
        # las cúpulas más pesadas, en menos texturas
        ok, msg = py(os.path.join(X, "export_psp_cupula.py"), out, out, e)
        if not ok:
            r["avisos"].append("cúpula: %s" % msg)
    if r["terreno"] and e == 5:
        # los edificios de Kami's Lookout, de lejos: se hornean la primera vez y se ponen
        templo = os.path.join(os.environ.get("BT3_TRABAJO") or os.path.join(HERE, "..", "..", "BT3Assets"), "impostores", "templo")
        ok, msg = py(os.path.join(X, "hornear_templo.py"), out, templo)
        if not ok:
            r["avisos"].append("hornear templo: %s" % msg)
        ok, msg = py(os.path.join(X, "export_psp_impostores.py"), out, templo)
        if not ok:
            r["avisos"].append("impostores: %s" % msg)
        # y sus árboles rompibles, todos con una textura
        ok, msg = py(os.path.join(X, "export_psp_arboles_giro.py"), out, e)
        if not ok:
            r["avisos"].append("árboles: %s" % msg)
        # las palmeras, que el juego dibuja aparte, y las sombras de todo
        for clave, args in (("palmeras", ("export_psp_mecidos.py", afs, out)),
                            ("sombras", ("export_psp_sombras.py", out, e))):
            ok, msg = py(os.path.join(X, args[0]), *args[1:])
            if not ok:
                r["avisos"].append("%s: %s" % (clave, msg))
    if r["terreno"] and e in (9, 29, 30):
        # City Ruins: edificios y coches sencillos, árboles con una textura y sombras
        for clave, script in (("impostores", "export_psp_impostores_ciudad.py"), ("árboles", "export_psp_arboles_giro.py"), ("sombras", "export_psp_sombras.py")):
            ok, msg = py(os.path.join(X, script), out, e)
            if not ok:
                r["avisos"].append("%s: %s" % (clave, msg))
    if r["terreno"] and e in SENCILLOS:
        # los demás, uno a uno según los va dando por buenos el usuario
        ok, msg = py(os.path.join(X, "export_psp_sencillos.py"), out, e)
        if not ok:
            r["avisos"].append("sencillos: %s" % msg)
    # la pared de mosaico del límite; los escenarios 4 y 27 no tienen y no cuenta para el estado
    ok, msg = py(os.path.join(X, "export_psp_pared.py"), afs, out, e)
    if not ok:
        r["avisos"].append("pared: %s" % msg)
    # agua, lava y cascadas; la mitad de los escenarios no tiene y no cuenta para el estado
    for s in ("sup", "sup_tex"):
        if tam(os.path.join(out, "e%02d_%s.bin" % (e, s))) is not None:
            os.remove(os.path.join(out, "e%02d_%s.bin" % (e, s)))
    ok, msg = py(os.path.join(X, "export_psp_superficies.py"), afs, out, e)
    if not ok:
        r["avisos"].append("superficies: %s" % msg)
    if e in (9, 29, 30):
        # City Ruins: su mar son capas mezcladas del terreno
        ok, msg = py(os.path.join(X, "export_psp_mar.py"), afs, out, e)
        if not ok:
            r["avisos"].append("mar: %s" % msg)
    # banco de sonido (export_psp_sonido.py): el de los objetos que se rompen
    from export_psp_sonido import banco_valido, suave
    b = read_id(afs, 0x14E + e)
    if banco_valido(b):
        open(os.path.join(out, "snd_e%02d.bin" % e), "wb").write(suave(b))
    else:
        r["avisos"].append("sonido: el archivo no es un banco")
    f = lambda s: tam(os.path.join(out, "e%02d_%s.bin" % (e, s)))  # noqa: E731
    tams = {k: f(k) for k in ("mapa_tex", "mapa_tex2", "mapa", "arboles", "obj", "esc", "col", "cielo_tex", "cielo", "sup", "sup_tex")}
    r["cielo"] = r["cielo"] and tams["cielo"] is not None and tams["cielo_tex"] is not None
    r["terreno"] = r["terreno"] and tams["mapa"] is not None and tams["mapa_tex"] is not None
    r["col"] = r["col"] and tams["col"] is not None
    sin_cielo = {k: v for k, v in tams.items() if v is not None and (r["cielo"] or not k.startswith("cielo"))}
    r["bytes"] = L.reserva_escenario(sin_cielo)
    if not r["terreno"]:
        r["estado"] = "falla: sin terreno"
    elif r["bytes"] > L.TOPE_ESCENARIO:
        r["estado"] = "no cabe: reserva %d > TOPE_ESCENARIO %d" % (r["bytes"], L.TOPE_ESCENARIO)
    else:
        r["estado"] = "ok"
    return r


def informe(pers, formas, escs, omitidos_total, segundos):
    L_ = ["# Informe de exportación (EXPORTAR_TODO)", "",
          "Generado por `Scripts/extraccion/exportar_todo.py` en %d s. Solo nombres, tamaños y motivos." % segundos, ""]
    if pers is not None:
        dentro = [p for p in pers if p["formas"]]
        L_ += ["## Plantel", "", "%d personajes en el índice, %d fuera; %d formas exportadas, %d con fallo." % (
            len(dentro), len(pers) - len(dentro), sum(1 for f in formas.values() if f["ok"]),
            sum(1 for f in formas.values() if not f["ok"])), "",
               "| Personaje | Forma | chara | Estado | Trajes | Avisos |", "|---|---|---|---|---|---|"]
        for p in pers:
            for f in p["todas"]:
                r = formas.get(f["chara"], {})
                estado = "no pedida" if not r else "ok" if r["ok"] else "fuera: " + r["motivo"]
                avisos = "; ".join(r.get("avisos", []) + ["voz: " + r["voz"]] if r.get("voz", "ok") != "ok" else
                                   r.get("avisos", []))
                L_.append("| %s | %s | %d | %s | %02x | %s |" % (p["nombre"], f["nombre"], f["chara"], estado,
                                                                 r.get("trajes", 0), avisos))
        L_ += ["", "## Paquetes de efectos omitidos", ""]
        L_ += ["- " + x for x in omitidos_total] or ["(ninguno)"]
    if escs is not None:
        L_ += ["", "## Escenarios", "", "| N | Nombre | Estado | Cielo | Terreno | Colisión | Reserva (bytes) | Avisos |",
               "|---|---|---|---|---|---|---|---|"]
        for r in escs:
            L_.append("| %d | %s | %s | %s | %s | %s | %d | %s |" % (
                r["esc"], r["nombre"], r["estado"], "sí" if r["cielo"] else "no", "sí" if r["terreno"] else "no",
                "sí" if r["col"] else "no", r["bytes"], "; ".join(r["avisos"])))
    return "\n".join(L_) + "\n"


def trabajo(que, args):
    """Lo que hace un trabajador con cada encargo del reparto."""
    try:
        if que == "forma":
            return exportar_forma(*args)
        if que == "escenario":
            afs, e, out = args
            guiones = sorted(f for f in os.listdir(HERE) if f in inspect.getsource(exportar_escenario))
            return tareas.con_sello("e%02d/todo" % e, [tareas.huella_guiones(*guiones), inspect.getsource(exportar_escenario), e in SENCILLOS,
                                                       tareas.huella_disco(afs)], lambda: exportar_escenario(afs, e, out))
        return tareas.guion(*args)
    finally:
        tareas.guardar_sellos()


def comunes(afs, afs2, slus, out):
    """Los que no son de un personaje ni de un escenario: (nombre, discos que lee, guion, argumentos...). No dependen unos de otros."""
    o = lambda n: os.path.join(out, n)  # noqa: E731
    t = []
    # (cada uno explica su origen en su script)
    for guion, sale in (("comun", "comun_cortes"), ("animflags", "comun_animflags"), ("ataques", "comun_ataques"), ("caminos", "escenarios_caminos"),
                        ("caras_equipo", "caras_equipo"), ("inicio", "escenarios_inicio"), ("final", "escenarios_final"), ("cadenas", "cadenas"),
                        ("rayos", "rayos"), ("clase_modelo", "clases_modelo"), ("hud_aviso", "hud_aviso_tex"), ("hud_boton", "hud_boton_tex"),
                        ("hud_rotulo", "hud_rotulo_tex"), ("labios", "labios"), ("voces", "voces"), ("formas", "formas"), ("brillos", "brillos"),
                        ("casillas", "casillas"), ("rayos_cuerpo", "rayos_cuerpo"), ("resplandor", "resplandor"), ("alturas", "alturas"),
                        ("vida", "comun_vida"), ("camposes", "comun_camposes"), ("camesc", "comun_camesc"), ("charlas", "charlas")):
        t.append((sale + ".bin", [afs], "export_psp_%s.py" % guion, afs, o(sale + ".bin")))
    # colocación de las secuencias de técnica en cada escenario (c<pers>_lugar.bin va con cada forma)
    t.append(("escenarios_lugar.bin", [afs], "export_psp_lugar.py", "--escenarios", afs, o("escenarios_lugar.bin")))
    for guion in ("remate", "agua_fx", "aire", "interfaz", "hud_combo", "lucha", "combate_fx", "trazos", "orbe", "animados", "humo"):
        t.append((guion, [afs], "export_psp_%s.py" % guion, afs, out))
    t.append(("comun_eft.bin", [afs], "export_psp_efectos.py", "--comun", afs, out))
    t.append(("tr_eft.bin", [afs], "export_psp_efectos.py", "--transformacion", afs, out))
    if slus:
        # las tablas de estos salen del ejecutable del juego
        t.append(("comun_ia.bin", [afs, slus], "export_psp_ia.py", afs, slus, o("comun_ia.bin")))
        t.append(("caras.bin", [slus], "export_psp_caras.py", slus, o("caras.bin")))
        t.append(("menu_batalla.bin y listas.bin", [afs, slus], "export_psp_menu_batalla.py", afs, slus, out))
    if os.path.exists(afs2):
        # música y bancos; voces y sonidos del combate, un idioma cada uno; las 48 peleas de la historia con sus voces
        t.append(("musica", [afs, afs2], "export_psp_sonido.py", afs, afs2, out))
        for idioma in ("ingles", "japones"):
            t.append(("voces en " + idioma, [afs, afs2], "export_psp_sonido.py", afs, afs2, out, "--combate", "--idioma", idioma))
        for k in range(0, 48, 12):
            t.append(("historia %d a %d" % (k, k + 11), [afs, afs2], "export_psp_historia.py", afs, afs2, out, *range(k, k + 12)))
    return t


def main():
    argv = sys.argv[1:]
    op = {}
    for clave in ("--hilos", "--charas", "--escenarios", "--informe-docs", "--slus", "--afs2"):
        if clave in argv:
            i = argv.index(clave)
            op[clave] = argv[i + 1]
            del argv[i:i + 2]
    sin_pers = "--sin-personajes" in argv
    sin_esc = "--sin-escenarios" in argv
    de_cero = "--de-cero" in argv or bool(os.environ.get("BT3_DE_CERO"))
    argv = [a for a in argv if a not in ("--sin-personajes", "--sin-escenarios", "--de-cero")]
    if len(argv) != 2:
        print(__doc__)
        sys.exit(2)
    afs, out = argv[0], os.path.abspath(argv[1])
    os.makedirs(out, exist_ok=True)
    afs2 = op.get("--afs2") or os.path.join(os.path.dirname(os.path.abspath(afs)), "PZS3US2.AFS")
    hilos = int(op.get("--hilos", 0)) or tareas.hilos()
    t0 = time.time()
    pers = formas = escs = None
    omitidos_total, fallos = [], []
    print("Exportando con %d procesos. Lo que ya esté hecho y no haya cambiado se salta; con --de-cero se hace todo." % hilos, flush=True)
    # en Mac, fork no es seguro con las bibliotecas del sistema ya cargadas
    ex = ProcessPoolExecutor(hilos, mp_context=multiprocessing.get_context("fork" if sys.platform == "linux" else "spawn"), initializer=tareas.empezar,
                             initargs=(out, os.path.join(os.path.dirname(out), "hecho"), de_cero))

    def repartir(encargos):
        """[(texto, qué, argumentos)] -> {texto: lo que devuelve}, diciendo por dónde va."""
        f = {ex.submit(trabajo, que, args): texto for texto, que, args in encargos}
        sale = {}
        for k, x in enumerate(as_completed(f), 1):
            r = sale[f[x]] = x.result()
            if isinstance(r, dict):
                texto = r.get("estado") or ("ok" if r["ok"] else "fuera: " + r["motivo"])
            else:
                texto = "ok" if r[0] else r[1]
                if not r[0]:
                    fallos.append("%s: %s" % (f[x], r[1]))
            s = int(time.time() - t0)
            print("%3d:%02d  %3d de %d  %s: %s" % (s // 60, s % 60, k, len(f), f[x], texto), flush=True)
        return sale

    lista, encargos, escenas = [], [], []
    if not sin_esc:
        lista = list(ESCENARIOS)
        if "--escenarios" in op:
            pedidos = {int(x, 0) for x in op["--escenarios"].split(",")}
            lista = [e for e in lista if e in pedidos]
        escenas = [("e%02d" % e, "escenario", (afs, e, out)) for e in sorted(lista, key=lambda e: (e != 5, e in OTRA_HORA, e not in SENCILLOS, e))]
    if not sin_pers:
        # The order (none of them reads what another makes): the voices and the music, big and quick to make, so that the converter can already copy them to
        # the PSP; the four longest stages, not to be left alone at the end; the characters; and the other stages, which take long and weigh little
        com = [(n, "comun", ("comun_%s/todo" % n.replace(" ", "_"), discos, *args)) for n, discos, *args in comunes(afs, afs2, op.get("--slus"), out)]
        pronto = lambda x: x[0].startswith(("voces en", "musica", "historia"))  # noqa: E731
        encargos += [x for x in com if pronto(x)] + escenas[:4] + [x for x in com if not pronto(x)]
        escenas = escenas[4:]
        ents = toc(afs)[0]
        pl = plantel(afs)
        charas = sorted({f["chara"] for p in pl for f in p["formas"]})
        if "--charas" in op:
            pedidas = {int(x, 0) for x in op["--charas"].split(",")}
            charas = [c for c in charas if c in pedidas]
        omitir = omitidos_lista()
        encargos += [("c%d" % c, "forma", (afs, ents, c, out, omitir)) for c in charas]
    encargos += escenas
    # caminos de la IA en cada escenario
    encargos += [("caminos e%02d" % e, "comun", ("nav_e%02d/todo" % e, [afs], "export_psp_nav.py", afs, out, e)) for e in lista]
    hecho = repartir(encargos)
    if not sin_pers:
        formas = {c: hecho["c%d" % c] for c in charas}
        pers = []
        for p in pl:
            todas = p["formas"]
            base = formas.get(todas[0]["chara"])
            if base is None or not base["ok"]:
                dentro = []
            else:
                dentro = [dict(f, trajes=formas[f["chara"]]["trajes"]) for f in todas
                          if formas.get(f["chara"], {}).get("ok")]
            pers.append({"nombre": p["nombre"], "formas": dentro, "todas": todas})
        for c in sorted(formas):
            omitidos_total += formas[c]["efectos_omitidos"]
        indice = [{"nombre": p["nombre"], "formas": p["formas"]} for p in pers if p["formas"]]
        if "--charas" in op:
            # parcial: lo no pedido sigue como estaba en el índice
            tocados = {p["todas"][0]["chara"] for p in pers if any(f["chara"] in pedidas for f in p["todas"])}
            indice = fusionar_roster(leer_indice(os.path.join(out, "roster.bin"), leer_roster),
                                     [{"nombre": p["nombre"], "formas": p["formas"], "base": p["todas"][0]["chara"]} for p in pers], tocados)
        if indice:
            open(os.path.join(out, "roster.bin"), "wb").write(escribir_roster(indice))
        # estos leen los c<N>_param.bin: los modelos de los compañeros y objetos de las técnicas (export_psp_partner.py), los discos y objetos que se
        # lanzan (export_psp_clases.py), y las fusiones y transformaciones con escena, con los escenarios con luna (export_psp_fusion.py)
        cuales = ",".join(sorted(n for n in os.listdir(out) if n.startswith("c") and n.endswith("_param.bin")))
        repartir([(n, "comun", ("despues_%s_%s/todo" % (n, hashlib.sha256(cuales.encode()).hexdigest()[:8]), [afs], "export_psp_%s.py" % n, afs, out))
                  for n in ("partner", "clases", "fusion")])
        # lo que ocupa cada personaje en memoria: mira sus archivos, así que va el último
        export_psp_tamanos.hacer(out, os.path.join(out, "tamanos.bin"))
    if not sin_esc:
        escs = [hecho["e%02d" % e] for e in lista]
        indice = [{"esc": r["esc"], "nombre": r["nombre"], "cielo": r["cielo"], "terreno": r["terreno"],
                   "col": r["col"], "bytes": r["bytes"]} for r in escs if r["estado"] == "ok"]
        if "--escenarios" in op:
            indice = fusionar_escenarios(leer_indice(os.path.join(out, "escenarios.bin"), leer_escenarios),
                                         indice, pedidos)
        if indice:
            open(os.path.join(out, "escenarios.bin"), "wb").write(escribir_escenarios(indice))
    ex.shutdown()
    texto = informe(pers, formas, escs, omitidos_total, time.time() - t0)
    open(os.path.join(out, "informe_exportacion.md"), "w", encoding="utf-8").write(texto)
    if "--informe-docs" in op:
        open(op["--informe-docs"], "w", encoding="utf-8").write(texto)
    if fallos:
        print("CON FALLOS:\n  " + "\n  ".join(fallos))


def fusionar_escenarios(viejo, nuevos, pedidos):
    """Índice tras exportar solo `pedidos` (--escenarios): los del índice anterior que no se pidieron se quedan; los
    pedidos salen de `nuevos` (los que fallaron, fuera). En orden de número."""
    resto = [e for e in viejo if e["esc"] not in pedidos]
    return sorted(resto + list(nuevos), key=lambda e: e["esc"])


def fusionar_roster(viejo, nuevos, tocados):
    """Índice tras exportar solo algunas formas (--charas): `nuevos` en el orden del plantel; los personajes de
    `tocados` (alguna forma pedida; por nombre o por su primera forma, `base`) salen de `nuevos`, los demás del índice anterior (si
    estaban). Sin formas, fuera. Hay dos personajes que se llaman igual, «Vegeta (second form)»: los distingue la `base`."""
    def antes(p):
        iguales = [v for v in viejo if v["nombre"] == p["nombre"]]
        if len(iguales) > 1 or "base" in p:
            iguales = [v for v in iguales if v["formas"][0]["chara"] == p.get("base")]
        return iguales[0] if iguales else None
    out = []
    for p in nuevos:
        q = p if p["nombre"] in tocados or p.get("base") in tocados else antes(p)
        if q and q["formas"]:
            out.append({"nombre": q["nombre"], "formas": q["formas"]})
    return out


def leer_indice(ruta, leer):
    """El índice que ya hay en `ruta`, o [] si no está o no es válido."""
    try:
        return leer(open(ruta, "rb").read())
    except Exception:  # no está, o roto (ValueError, struct.error)
        return []


if __name__ == "__main__":
    main()
