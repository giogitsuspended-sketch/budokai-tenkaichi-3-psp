"""Qué se quita y qué se aligera en cada archivo de efectos (aligerar.py): {archivo: (entrada de la cabecera, {(tipo, emisor): cambio})}.
La cabecera es la entrada 1 en la carga y la 4 en las técnicas. COMBATE: los efectos de pelea, que van por regla y no a mano."""
from aligerar import aligerar, anidados, estela, llamas, regla, varios

# comun_eft.bin (impacto.rs): los seis conjuntos de golpe y las dos explosiones de los ki blasts. Las otras seis son de los especiales:
# la 0xA4 lleva receta y las demás, la regla de las técnicas
GOLPES = (0x0C, 0x20, 0x25, 0x4C, 0x66, 0x73, 0x88, 0x91)

# La explosión del impacto 2, la de los Kamehameha y otras 120 técnicas. Son pocos cuadros que llenan la pantalla
EXPLOSION = (0xA4, {
    (5, 0): dict(cuenta=0.5, brillo=2, ancho=1.08, alto=1.08, fijas=True),  # bolas de fuego
    (5, 1): "fuera",                                    # aclara toda la pantalla, tapado por lo demás
    (5, 3): dict(alfa=0.5),                             # en una pasada: el blanco ya está saturado
    (5, 5): dict(cuenta=0.57, brillo=1, ancho=1.33, alto=1.33, fijas=True),  # chispas
})


ESPECIALES = (0xB9, 0xF2, 0x11A, 0x137, 0x158)


def comun(b):
    return varios(aligerar(varios(b, GOLPES), *EXPLOSION), ESPECIALES, fuerte=True)


def kamehameha(b):
    """El de las formas de Goku y otros: el mismo archivo en diez personajes (c0, c3, c5, c7, c11, c25, c26, c63, c68 y c105)."""
    r = regla(b, 4, fuerte=True)
    r[5, 8] = dict(cuenta=0.5, intervalo=3, brillo=2.3, ancho=1.12, alto=1.12, fijas=True)  # resplandor de la mano: 5 pantallas él solo
    r[5, 4] = dict(cuenta=0.5, intervalo=2, brillo=2.2, ancho=1.12, alto=1.12, fijas=True)
    return aligerar(b, 4, r)


# Los rayos que el usuario pidió aligerar más (29-12-2026): de cerca cubren de 7 a 16 pantallas y la mitad cae sobre lo ya blanco. Lo que se quita del todo
# son chispas de menos de un palmo y lo que queda detrás de la bola del disparo
def rayo(**quita):
    def f(b):
        def retoque(b, cab):
            r = {(5, n): "fuera" for n in quita.get("fuera", ())}
            r.update(quita.get("mas", {}))
            return r
        return varios(b, (4,), fuerte=True, extra=True, retoque=retoque)
    return f


GALICK = rayo(fuera=(2, 4, 8, 10, 14, 15), mas={
    (0, 0): dict(rayos=10),
    (5, 12): dict(cuenta=0.4, brillo=1.8, ancho=1.45, alto=1.45, fijas=True),  # el aura blanca de la carga: con menos, encoge
    (5, 13): dict(cuenta=0.5, brillo=1.8, ancho=1.35, alto=1.35, fijas=True),
    (5, 9): dict(cuenta=1, intervalo=4, brillo=2, ancho=1.1, alto=1.1),   # resplandor que va con el disparo: 5 pantallas él solo
    (17, 0): dict(capa=False, brillo=1.2)})
FLASHER = rayo(fuera=(2, 4, 9), mas={
    (0, 0): dict(rayos=10),
    (5, 8): dict(cuenta=1, intervalo=4, brillo=2, ancho=1.1, alto=1.1),
    (17, 0): dict(capa=False, brillo=1.2)})
BIG_BANG = rayo(fuera=(5, 6), mas={(0, 0): dict(rayos=15)})
VOLEA = rayo(fuera=(4, 9), mas={(0, 0): dict(rayos=12), (17, 0): dict(capa=False, brillo=1.2)})
MADAN = rayo(fuera=(2, 6), mas={(0, 0): dict(rayos=12), (17, 0): dict(capa=False, brillo=1.2)})

# tr_eft.bin (transformacion.rs): los ocho conjuntos de las transformaciones, que en su PSP llegaban a 24 ms de CPU y 23 de GE
TRANSFORMACION = (0x192, 0x1AA, 0x1C0, 0x1C1, 0x1CB, 0x1E6, 0x1FC, 0x217)

COMBATE = [
    ("comun_eft.bin", comun),
    ("tr_eft.bin", lambda b: varios(b, TRANSFORMACION, fuerte=True, extra=True)),
    ("remate_[0-9].bin", lambda b: varios(b, (1,))),    # el remate de los golpes seguidos
    ("c*_kb.bin", anidados),                            # los ki blasts de cada personaje
    *(("c%d_r2.bin" % c, kamehameha) for c in (0, 3, 5, 7, 11, 25, 26, 63, 68, 105)),
    *(("c%d_r2.bin" % c, GALICK) for c in (29, 31, 34)),    # Galick Gun de Vegeta (en c29, Chou Makouhou: el mismo archivo)
    ("c32_r2.bin", FLASHER),                            # Maximum Flasher, Super Saiyan
    ("c33_r2.bin", BIG_BANG), ("c37_r3.bin", BIG_BANG),  # Big Bang Attack, Super Vegeta y Majin
    ("c31_r3.bin", VOLEA), ("c34_r3.bin", VOLEA),       # Super Energy Wave Volley
    *(("c%d_r3.bin" % c, MADAN) for c in (13, 14, 16)),  # Gekiretsu Madan de Teen Gohan
    ("c*_r[0-4].bin", lambda b: varios(b, (4,), fuerte=True)),  # las demás técnicas de todos
    ("aura_prm.bin", llamas),                           # las llamas del aura con medio ki o más
    ("resplandor.bin", estela),                         # la estela del dash
    ("c*_carga.bin", lambda b: varios(b, (1,))),        # la carga de ki de los que no tienen receta propia
]

# La bola de la Genkidama: sin la capa animada 0 ni el pulso 1, y el resto en una pasada. El borde (2) y el halo (4), más celestes: hacen el
# relleno que daban los discos de la esfera
BOLA = dict(quitar=(0, 1), capas={2: (1, 1, (105, 145, 255)), 3: (1, 0.9), 4: (1, 0.84, (125, 165, 255))})

RECETAS = {
    # Goku (End): carga de ki. Va a baja resolución (aura_media.rs) y lo que frena es la CPU: aquí cuenta cada emisor y cada
    # partícula. La luz constante la dan dos cuadros fijos (16, 0 y 16, 2), con más color; las partículas, solo el movimiento
    "c3_carga.bin": (1, {
        "bordes": (24,),                                # la textura de los resplandores no era transparente en el borde
        (5, 0): dict(intervalo=2, alfa=2.1),            # llamas del suelo
        (5, 2): "fuera",                                # destello blanco del centro
        (5, 3): dict(cuenta=0.15, intervalo=2),         # chispas amarillas
        (5, 4): dict(cuenta=0.25, alfa=1.4, ancho=1.2, alto=1.3, color=(1.3, 1.4, 1.4)),  # columnas de luz: 10 vivas en vez de 39
        (9, 0): "fuera",                                # aro pequeño del centro
        (9, 1): dict(intervalo=4, alfa=2.5),            # aros de humo
        (16, 0): dict(tamano=0.75, alfa=1.6, color=(1.7, 2.2, 2.1)),  # resplandor azul
        (16, 2): dict(tamano=1.2, alfa=3, color=(1.1, 1.3, 1.4), sube=3),  # resplandor blanco; más abajo lo corta el suelo en línea recta
        (16, 3): dict(alfa=0.75),                       # resta amarillo: deja el cuerpo carmesí, como en el original
    }),
    # Goku (End): Ultimate 0x2E8, la Genkidama
    "c3_r4.bin": (4, {
        # la bola sobre las manos
        (10, 0): "fuera",                               # 90 discos de filamentos: 20 pantallas
        (14, 0): BOLA,
        (5, 0): dict(cuenta=0.1, alto=2.2, alfa=1.1),   # filamentos: uno por vez, del tamaño de la bola
        (5, 2): dict(cuenta=0.5),                       # agujas de luz
        (5, 5): dict(cuenta=0.5),
        (16, 0): "fuera",                               # aro a pantalla completa
        # lanzada
        (10, 1): "fuera",                               # 72 discos: 24 pantallas
        (14, 2): BOLA,
        (5, 1): dict(cuenta=0.13, alto=2.8, alfa=1.1),
        (5, 3): dict(cuenta=0.25, alfa=1.4, ancho=1.3, alto=1.3),  # llamas del núcleo
        (16, 1): "fuera",
        # aura de Goku Super Saiyan
        (5, 12): dict(intervalo=2, alfa=2),             # a todo brillo (el usuario, 29-12-2026): con menos se ve demasiado oscura
        (5, 13): dict(intervalo=2, alfa=1.45),
        (5, 14): dict(cuenta=0.34, alfa=2.9),
        # empuje y explosión
        (5, 6): dict(cuenta=0.5),
        (5, 7): dict(cuenta=0.5, alfa=1.1),
        (14, 4): dict(quitar=(0, 3)),
        (14, 5): dict(quitar=(1,)),
        (14, 6): dict(quitar=(0, 3)),
    }),
}
