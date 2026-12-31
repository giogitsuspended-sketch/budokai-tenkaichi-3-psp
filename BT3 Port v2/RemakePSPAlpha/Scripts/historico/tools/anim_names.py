"""Nombres de los ids de animacion que la descompilacion identifica (docs/systems/combat.md, include/battle/btl_tech_a.h,
btl_tech_b.h, btl_act_a.h, btl_act_c.h, btl_act_d.h, btl_act_i.h). Los terminos de juego son inferidos por la
descompilacion; los ids son verificados. Lo que no esta aqui no esta identificado."""

ANIM_NAMES = {
    0x00: "reposo en el suelo (A)",
    0x01: "reposo en el suelo (B)",
    0x19: "llegada volando de un nuevo miembro (accion 0xF8)",
    0x26: "reposo en vuelo (A) / tras aterrizar el relevo",
    0x27: "reposo en vuelo (B)",
    0x2D: "aterrizaje del nuevo miembro (accion 0xF5)",
    0x43: "ataque cargable (ids de ataque 0x48..0x4A)",
    0x46: "ataque cargable (ids de ataque 0x4B..0x4D)",
    0x4C: "smash cargado (direccion 5, id 0x17/0x1C/0x21)",
    0x4F: "smash cargado (direccion 5 alt.)",
    0x52: "smash cargado (direccion 3)",
    0x55: "smash cargado (direccion 4)",
    0x58: "smash cargado (direccion 1)",
    0x5B: "smash cargado (direccion 2)",
    0x5E: "ataque de accion 0x6F (ids 0x38/0x3D/0x42)",
    0x61: "ataque de accion 0x6D (ids 0x36/0x3B/0x40)",
    0x64: "ataque de accion 0x6E (ids 0x37/0x3C/0x41)",
    0x67: "ataque de accion 0x6B (ids 0x34/0x39/0x3E)",
    0x6A: "ataque de accion 0x6C (ids 0x35/0x3A/0x3F)",
    0x6D: "ataque cargable de dos fases (ids 0x22..0x27)",
    0x70: "ataque cargable de dos fases (ids 0x28..0x2D)",
    0x71: "ki blast A (1)",
    0x72: "ki blast A (2, mano alterna; el juego siempre usa la primera)",
    0x77: "ki blast B (1)",
    0x78: "ki blast B (2)",
    0x79: "ki blast B (3)",
    0x7A: "rafaga de ki blasts C",
    0x7B: "ki blast A cargado (inicio)",
    0x7C: "ki blast A cargado (carga)",
    0x7D: "ki blast A cargado (disparo)",
    0x84: "ki blast B cargado (inicio 1)",
    0x85: "ki blast B cargado (carga 1)",
    0x86: "ki blast B cargado (disparo 1)",
    0x87: "ki blast B cargado (inicio 2)",
    0x88: "ki blast B cargado (carga 2)",
    0x89: "ki blast B cargado (disparo 2)",
    0x8A: "ki blast B cargado (inicio 3)",
    0x8B: "ki blast B cargado (carga 3)",
    0x8C: "ki blast B cargado (disparo 3)",
    0x8D: "ki blast C cargado (inicio)",
    0x8E: "ki blast C cargado (carga)",
    0x8F: "ki blast C cargado (disparo)",
    0x93: "ataque de varios golpes (ids 0x11/0x12)",
    0xD6: "miembro derrotado esperando relevo",
    0xD8: "miembro derrotado esperando relevo (en el agua)",
    0xEF: "guardia, postura 1",
    0xF0: "guardia, retroceso postura 1",
    0xF1: "guardia, postura 2",
    0xF2: "guardia, retroceso postura 2",
    0xF3: "guardia, postura 3",
    0xF4: "guardia, retroceso postura 3",
    0xF8: "ataque (id 0x57)",
    0x103: "habilidad (Blast 1) ranura 0",
    0x104: "habilidad (Blast 1) ranura 1",
    0x18B: "reposo en el aire de un personaje que no vuela",
    0x19B: "ataque de varios golpes cargable (ids 0x7E..0x86)",
}
for _i in range(10):
    ANIM_NAMES[0x37 + _i] = "combo de golpes (rush), paso %d" % (_i + 1)
for _i in range(5):
    ANIM_NAMES.setdefault(0x3C + _i, "rush rapido, paso %d" % (_i + 1))
_PARTS = {0: "inicio", 1: "bucle de carga", 2: "disparo", 3: "bucle de disparo", 4: "segunda fase A",
          5: "segunda fase B", 6: "final", 7: "variante hacia arriba", 0x14: "variante hacia abajo"}
for _cls, _lab in ((2, "Blast 2 (ranura 2)"), (3, "Blast 2 (ranura 3)"), (4, "Ultimate (ranura 4)")):
    _base = 0x105 + (_cls - 2) * 0x22
    for _k in range(0x22):
        if _k in _PARTS:
            _n = _PARTS[_k]
        elif _k >= 0x17:
            _n = "paso de rush %d" % (_k - 0x17 + 1)
        else:
            _n = "parte +%#x" % _k
        ANIM_NAMES.setdefault(_base + _k, "%s: %s" % (_lab, _n))
for _i in range(8):
    ANIM_NAMES[0x19E + _i] = "movimiento propio del modelo %d (miembro %#x del modelo)" % (_i, 0x1C + _i)
