#!/usr/bin/env python3
"""Mira si a una carpeta assets/ le falta algo de lo que lee el combate. Sin ello no se para: se queda sin caras, sin voces...

    python3 comprobar_assets.py <carpeta assets>

Dice cada clase de archivo que falta o que está a medias, y acaba con error si falta algo. Solo nombres: no toca ningún archivo.
"""
import os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

UNO = """alturas aura_prm aura_tex brillos cadenas caras charlas clases_modelo combate_fx comun_animflags comun_ataques comun_camesc
comun_camposes comun_cortes comun_eft comun_ia comun_vida comun_voces disco_eft escenarios escenarios_caminos escenarios_final escenarios_inicio escenarios_lugar formas
hud_aviso_tex hud_boton_tex hud_combo_tex hud_rotulo_tex hud_tex labios listas lucha_eft menu_batalla orbe_eft rayos remate_0 remates rayos_cuerpo resplandor roster se_largos
snd_14a snd_14b tamanos tr_eft trazos_eft voces""".split()
PERSONAJE = "anim cara carga camtec cuerpo ia kb lugar param".split()
# el banco de voz de estos personajes no está en el disco
SIN_BANCO = 5


def main():
    if len(sys.argv) != 2:
        print(__doc__)
        sys.exit(2)
    hay = set(os.listdir(sys.argv[1]))
    falta = [n + ".bin" for n in UNO if n + ".bin" not in hay]
    charas = sorted({int(m[1]) for m in (re.match(r"c(\d+)_param\.bin$", f) for f in hay) if m})
    modelos = sorted(f[:-4] for f in hay if re.match(r"c\d+_n\d\.bin$", f))

    def clase(nombre, archivos, vale=0):
        no = [f for f in archivos if f not in hay]
        if len(no) > vale:
            falta.append("%s: faltan %d de %d (%s...)" % (nombre, len(no), len(archivos), ", ".join(no[:3])))

    for k in PERSONAJE:
        clase("c<N>_%s.bin" % k, ["c%d_%s.bin" % (c, k) for c in charas])
    clase("caras, c<N>_n<T>_boca.bin", [m + "_boca.bin" for m in modelos])
    clase("sombras, c<N>_n<T>_sombra.bin", [m + "_sombra.bin" for m in modelos])
    clase("frases, voces_c<N>.bin", ["voces_c%d.bin" % c for c in charas])
    clase("gritos, snd_voz_c<N>.bin", ["snd_voz_c%d.bin" % c for c in charas], SIN_BANCO)
    clase("sonido del escenario, snd_e<NN>.bin", ["snd_e%02d.bin" % e for e in range(35)])
    if not any(re.match(r"o[0-9a-f]+\.bin$", f) for f in hay):
        falta.append("objetos de las técnicas, o<id>.bin: no hay ninguno")
    if not any(f.endswith("_pmov.bin") for f in hay):
        falta.append("compañeros de las técnicas, c<N>_n<T>_pmov.bin: no hay ninguno")
    if not any(f.endswith(".adx") for f in hay):
        falta.append("música, bgm_<NNN>.adx: no hay ninguna")
    print("%d archivos, %d personajes, %d modelos" % (len(hay), len(charas), len(modelos)))
    print("\n".join("FALTA " + f for f in falta) or "no falta nada")
    sys.exit(bool(falta))


if __name__ == "__main__":
    main()
