#!/usr/bin/env python3
"""Versión ligera de los efectos para la preferencia "Rendimiento". No cambia los archivos fieles a la PS2: los lee y escribe otros.

    python3 aligerar.py <carpeta con los .bin fieles> <carpeta de salida>

Un archivo de efectos (BT3C, export_psp_efectos.py / export_psp_carga.py) es un conjunto de emisores con sus definiciones. Lo que le cuesta al GE
de la PSP es la superficie de pantalla que cubren los cuadros transparentes, uno sobre otro (RENDIMIENTO_ESCENARIOS.md). Cada receta de
recetas.py dice, por (tipo de parte, número de emisor), qué emisores se quitan, cuáles sueltan menos cuadros y cuánto más brilla cada uno para
que la suma se parezca. Solo cambian números dentro de las definiciones: el archivo mide lo mismo, con las mismas entradas y texturas, así que
lo lee el programa de siempre. Los tiempos, los nodos y las fases de los emisores que quedan no se tocan.

Prueba sin recompilar: la carpeta de salida, dentro de `mods/` junto al EBOOT (Logic/src/datos/mods.rs).
Escrito por Claude, petición del usuario del 29-12-2026.
"""
import glob
import os
import struct
import sys

# el alfa del GS: 0x80 = 1. Por encima, lo aditivo se dibuja en dos pasadas (ptcl::alfa_aditiva)
UNA_PASADA = 127.0
SIN_FASE = 0xFF  # ninguna petición arranca esta fase (Instancia::flags_de)


def u32(b, o):
    return struct.unpack_from("<I", b, o)[0]


def por(b, o, k):
    """Multiplica por k el f32 de `o`."""
    struct.pack_into("<f", b, o, struct.unpack_from("<f", b, o)[0] * k)


def f32(b, o):
    return struct.unpack_from("<f", b, o)[0]


def entradas(b):
    """[(desplazamiento, largo, tipo)] de un BT3C."""
    if b[:4] != b"BT3C":
        raise ValueError("no es un BT3C")
    return [struct.unpack_from("<III", b, 16 + i * 16) for i in range(u32(b, 8))]


def emisores(b, cab):
    """{(tipo, n): (parte, def a, def b)}, desplazamientos en el archivo (EftEmit_LoadSet)."""
    es = entradas(b)
    h = es[cab][0]
    ng, sig, n_part, r = b[h + 4], cab + 1, 0, {}
    for g in range(ng):
        tipo, n, nr = b[h + 0x40 + g * 0x20:h + 0x43 + g * 0x20]
        paso = 1 if tipo in (2, 14) else 2
        for i in range(n):
            p = h + 0x40 + ng * 0x20 + (n_part + i) * 0x40
            a = sig + nr + i * paso
            sitio = lambda k: es[k][0] if tipo and k < len(es) else None
            r[tipo, i] = (p, sitio(a), sitio(a + 1) if paso == 2 else None)
        n_part += n
        if tipo:
            sig += nr + n * paso
    return r


def tope(b, d2, k, topes, pares):
    """El mayor brillo hasta k sin que ningún alfa que quepa en una pasada pase a dos. `pares`: (alfa, su margen)."""
    if not topes:
        return k
    for o, m in pares:
        a = f32(b, d2 + o) + max(0.0, f32(b, d2 + m))
        if a > 0:
            k = min(k, max(1.0, UNA_PASADA / a))
    return k


def alfas(b, d2, k, inicio, final, topes=True):
    """Brillo de las tres claves: color en `inicio` y su margen 0x30 después; el del final igual. Salvo k < 1, sin pasar a dos pasadas."""
    for c in range(3):
        pares = [(o + c * 16 + 12, o + 0x30 + c * 16 + 12) for o in (inicio, final)]
        kk = tope(b, d2, k, topes and k > 1, pares)
        for o, m in pares:
            por(b, d2 + o, kk)
            por(b, d2 + m, kk)


def tinte(b, d2, color, bloques):
    """Multiplica rojo, verde y azul en las tres claves: 0x80 es el color de la textura tal cual y 0xFF casi el doble, así que da más luz sin
    dibujar nada más."""
    for o in bloques if color else ():
        for c in range(3):
            for j in range(3):
                x = d2 + o + c * 16 + j * 4
                struct.pack_into("<f", b, x, min(255.0, f32(b, x) * color[j]))


def brillar(b, d2, k, aditiva):
    """k veces más luz en las tres claves: primero en el alfa, hasta donde cabe en una pasada, y lo que falte en el color (lo aditivo)."""
    for c in range(3):
        pares = [(o + c * 16 + 12, o + 0x30 + c * 16 + 12) for o in (0x00, 0x60)]
        ka = tope(b, d2, k, True, pares)
        for par in pares:
            for o in par:
                por(b, d2 + o, ka)
        if not aditiva:
            continue
        for o in (0x00, 0x60):
            mayor = max(f32(b, d2 + o + c * 16 + j * 4) + max(0.0, f32(b, d2 + o + 0x30 + c * 16 + j * 4)) for j in range(3))
            kc = min(k / ka, max(1.0, 255.0 / mayor)) if mayor > 0 else 1.0
            for j in range(3):
                por(b, d2 + o + c * 16 + j * 4, kc)
                por(b, d2 + o + 0x30 + c * 16 + j * 4, kc)


def entero(x):
    return max(1, int(x + 0.5))


def sueltas(b, d, c):
    """Partículas que suelta de media cada vez un emisor de tipo 5 en la clave `c`: el juego trunca cantidad + margen x azar."""
    n, m = (struct.unpack_from("<h", b, d + o + c * 2)[0] for o in (0x1C, 0x22))
    return max(0, n) + max(0, m - 1) / 2


def cadencia(iv):
    """Pasos de 1/30 s entre una vez y la siguiente de un emisor de tipo 5 con intervalo `iv` pasos (ptcl.rs, `emitir`): el paso en que suelta no
    descuenta tiempo, y con menos de uno suelta varias veces seguidas."""
    return 1.0 if iv <= 0 else 2 * iv if iv < 1 else iv + 1


def espaciar(iv, k):
    """El intervalo que multiplica por k la cadencia de `iv`, dividido entre `iv`."""
    c = cadencia(iv) * k
    return (c - 1 if c >= 2 else c / 2) / iv


def particulas(b, d, d2, cuenta=1, intervalo=1, alfa=1, ancho=1, alto=1, color=None, brillo=1, fijas=False):
    """Tipo 5 (EftUPtclDef). `cuenta` e `intervalo`, factores de las partículas por vez y del tiempo entre veces.
    `fijas`: sin azar en la cantidad."""
    for c in range(3):
        if fijas:
            n = entero(sueltas(b, d, c) * cuenta)
            struct.pack_into("<h", b, d + 0x1C + c * 2, n)
            struct.pack_into("<h", b, d + 0x22 + c * 2, 0)
        for o in () if fijas else (0x1C, 0x22):
            v = struct.unpack_from("<h", b, d + o + c * 2)[0]
            if v > 0:
                struct.pack_into("<h", b, d + o + c * 2, entero(v * cuenta) if o == 0x1C else int(v * cuenta))
        por(b, d + 0x28 + c * 4, intervalo)
    for o, k in ((0xA0, ancho), (0xC4, ancho), (0xE8, alto), (0x10C, alto)):
        for j in range(9):
            por(b, d + o + j * 4, k)
    alfas(b, d2, alfa, 0x00, 0x60)
    tinte(b, d2, color, (0x00, 0x30, 0x60, 0x90))
    if brillo != 1:
        brillar(b, d2, brillo, b[d + 0x0A] in (1, 2))


def quads(b, d, d2, cuenta=1, intervalo=1, alfa=1, tamano=1, color=None, brillo=1):
    """Tipo 9 (EftQuadDef)."""
    for c in range(3):
        if b[d + 0x23B + c]:
            b[d + 0x23B + c] = entero(b[d + 0x23B + c] * cuenta)
        b[d + 0x238 + c] = min(255, entero(max(1, b[d + 0x238 + c]) * intervalo))
    por(b, d + 0x224, tamano)
    por(b, d + 0x228, tamano)
    alfas(b, d2, alfa, 0x00, 0x60)
    tinte(b, d2, color, (0x00, 0x30, 0x60, 0x90))
    if brillo != 1:
        brillar(b, d2, brillo, b[d + 0x23E] % 2 == 1)


def anillos(b, d, d2, cuenta=None, hasta=None, alfa=1):
    """Tipo 10 (EftPart10Def): (cuenta + 1) x cuenta discos alrededor de una esfera. `hasta` < 1 quita el último anillo, que cae encima del
    primero."""
    if cuenta:
        for c in range(3):
            struct.pack_into("<f", b, d + 0x1CC + c * 4, cuenta)
    if hasta:
        struct.pack_into("<f", b, d + 0x200, hasta)
    alfas(b, d2, alfa, 0x00, 0x60)


def cupula(b, d, d2, cuenta, hasta=None, brillo=1):
    """Tipo 10 por regla: menos discos y cada uno con más luz, en el alfa con que nacen y en el color de las tres claves."""
    anillos(b, d, d2, cuenta=cuenta, hasta=hasta)
    for c in range(3):
        o = d2 + c * 16
        a = f32(b, o + 12) + max(0.0, f32(b, o + 0x30 + 12))
        ka = min(brillo, max(1.0, UNA_PASADA / a)) if a > 0 else 1.0
        por(b, o + 12, ka)
        por(b, o + 0x30 + 12, ka)
        mayor = max(f32(b, o + e + j * 4) + max(0.0, f32(b, o + e + 0x30 + j * 4)) for e in (0, 0x60) for j in range(3))
        kc = min(brillo / ka, max(1.0, 255.0 / mayor)) if mayor > 0 else 1.0
        for e in (0, 0x30, 0x60, 0x90):
            for j in range(3):
                por(b, o + e + j * 4, kc)


def cadena(b, d, _d2, tiras):
    """Tipo 18 (EftArcParam): rayos que salen de cada vez, base y margen (el juego los trunca como las partículas)."""
    b[d + 8], b[d + 9] = tiras


def animado(b, d, _d2, quitar=(), capas=None):
    """Tipo 14 (paquete V000): las capas de `quitar` no se dibujan (alfa 0); `capas` = {capa: (tamaño, alfa[, color])}, y el
    color, de 0 a 255, sustituye al de todas sus claves."""
    k = d + u32(b, d + 8)
    for l in range(b[d + 4]):
        n = b[d + 0x20 + l * 0x20 + 4]
        tam, alfa, *color = (1, 0) if l in quitar else (capas or {}).get(l, (1, 1))
        for q in range(n):
            o = k + q * 0x40
            por(b, o + 0x20, tam)
            por(b, o + 0x24, tam)
            if color:
                b[o + 0x30:o + 0x33] = bytes(color[0])
            v = b[o + 0x33] * alfa
            b[o + 0x33] = int(v if alfa <= 1 else min(v, max(b[o + 0x33], UNA_PASADA)))
        k += n * 0x40


def sprite(b, d, d2, alfa=1, tamano=1, color=None):
    """Tipo 16 (EftBillDef)."""
    for j in range(6):
        por(b, d + 0x28 + j * 4, tamano)
    for c in range(3):
        a = f32(b, d2 + c * 16 + 12)
        por(b, d2 + c * 16 + 12, alfa if alfa <= 1 or a <= 0 else min(alfa, max(1.0, UNA_PASADA / a)))
    tinte(b, d2, color, (0x00,))


def apagar_borde(b, t):
    """La imagen 0 de una hoja BT3T de 8 bits se apaga hacia el borde: un resplandor cuyo último texel no es transparente enseña el cuadro
    entero. Cada texel pasa al color de la paleta con el alfa más parecido al que le toca."""
    w, h, bits = struct.unpack_from("<HHB", b, t + 16)
    pix, pal = u32(b, t + 24), u32(b, t + 28)
    if bits != 8:
        raise ValueError("solo hojas de 8 bits")
    alfa = [b[t + pal + 4 * i + 3] for i in range(256)]
    for y in range(h):
        for x in range(w):
            r = (((x + 0.5) * 2 / w - 1) ** 2 + ((y + 0.5) * 2 / h - 1) ** 2) ** 0.5
            u = min(1.0, max(0.0, (0.97 - r) / 0.4))
            o = t + pix + y * w + x
            quiero = alfa[b[o]] * u * u * (3 - 2 * u)
            if u < 1:
                b[o] = min(range(256), key=lambda i: abs(alfa[i] - quiero))


def cinta(b, d, d2, capa=True, brillo=1):
    """Tipo 17 (EftRbnDef), la estela de un disparo. `capa` = False quita la segunda capa, la que se desliza encima; el alfa se queda en lo que cabe
    en una pasada: con más, lo aditivo dibuja la cinta entera otra vez. `brillo`, en el color: 0xFF es casi el doble de la textura."""
    if not capa:
        struct.pack_into("<I", b, d, u32(b, d) & ~4)
    for c in range(3):
        o = d2 + c * 16
        for q in (o, o + 0x30):
            struct.pack_into("<f", b, q + 12, min(UNA_PASADA, f32(b, q + 12)))
            for j in range(3):
                struct.pack_into("<f", b, q + j * 4, min(255.0, f32(b, q + j * 4) * brillo))


TIPOS = {17: cinta, 5: particulas, 9: quads, 10: cupula, 14: animado, 16: sprite, 18: cadena}


def aligerar(fiel, cab, receta):
    """El archivo fiel con la receta aplicada: {(tipo, n): "fuera" o los argumentos de la función de su tipo}, y "bordes": las entradas de las
    hojas a las que apagar el borde."""
    b = bytearray(fiel)
    es = emisores(b, cab)
    receta = dict(receta)
    for i in receta.pop("bordes", ()):
        apagar_borde(b, entradas(b)[i][0])
    for (tipo, n), que in receta.items():
        p, d, d2 = es[tipo, n]
        if que == "fuera":
            b[p + 8] = SIN_FASE
        elif tipo == 0:
            b[p + 3] = que["rayos"]
        else:
            que = dict(que)
            if "sube" in que:  # unidades del juego a lo largo de la dirección del emisor (en la carga, hacia arriba)
                struct.pack_into("<f", b, p + 0x10, que.pop("sube"))
            TIPOS[tipo](b, d, d2, **que)
    return bytes(b)


def alcance(b, d2, aditiva):
    """Cuántas veces más luz puede dar un cuadro sin una segunda pasada (`brillar`), en la clave 2, la que se queda puesta."""
    k = 1e9
    for o in (0x00, 0x60):
        x = d2 + o + 32
        a = f32(b, x + 12) + max(0.0, f32(b, x + 0x30 + 12))
        c = max(f32(b, x + j * 4) + max(0.0, f32(b, x + 0x30 + j * 4)) for j in range(3))
        if a > 0:
            k = min(k, max(1.0, UNA_PASADA / a) * (max(1.0, 255.0 / c) if aditiva and c > 0 else 1.0))
    return k if k < 1e9 else 1.0


def regla_discos(b, d):
    """La cúpula de discos de un emisor de tipo 10, o None si ya son pocos. Entera son (cuenta + 1) x cuenta, enormes y uno encima de otro."""
    n, de, a = (f32(b, d + o) for o in (0x1CC + 8, 0x1FC, 0x200))
    antes = sum(int(n * de) <= i <= int(n * a) for i in range(int(n) + 1)) * int(n)
    if antes < 12:
        return None
    if de <= 0 and a >= 1:
        return dict(cuenta=4, hasta=0.9, brillo=antes / 16) if antes > 24 else None
    c = max(3, int(n * 0.6 + 0.5))
    luego = max(1, sum(int(c * de) <= i <= int(c * a) for i in range(c + 1)) * c)
    return dict(cuenta=c, brillo=antes / luego) if luego < antes * 0.8 else None


def regla(b, cab, fuerte=False, extra=False):
    """Receta de un conjunto por lo que suelta cada emisor de partículas (5) o de cuadros (9): cuantos más vivos a la vez, menos se quedan, y
    los que quedan se reparten la luz de los que faltan. Lo que no les cabe en el brillo lo ponen creciendo, hasta un tercio más de lado; si
    aun así no llega (ya brillaban a tope), se quitan menos. No toca los sprites (16), las capas animadas (14) ni las cintas (17).
    `fuerte`, para las técnicas: quita más donde hay montones, que es lo que ahoga a la CPU, y alcanza a las cúpulas (10) y los rayos (18).
    `extra`, para lo que pesa demasiado aun así: quedan más o menos la mitad de los de `fuerte`, hasta la mitad más grandes, y se admite perder algo
    de luz (hasta un 40 %) en lo que ya brillaba a tope."""
    r = {}
    for (tipo, n), (p, d, d2) in emisores(b, cab).items():
        if fuerte and tipo == 10:
            discos = regla_discos(b, d)
            if discos:
                r[tipo, n] = discos
        if fuerte and tipo == 18 and b[d + 8] + b[d + 9] >= 5:
            r[tipo, n] = dict(tiras=(max(1, (b[d + 8] * 6 + 5) // 10), (b[d + 9] * 6 + 5) // 10))
        if tipo not in (5, 9):
            continue
        dura = f32(b, p + 0x18) * 30
        if tipo == 5:
            cuantos, cada = sueltas(b, d, 2), cadencia(f32(b, d + 0x30) * 30)
            vida = (f32(b, d + 0x3C) + f32(b, d + 0x48) / 2) * 30
        else:
            cuantos, cada = b[d + 0x23D], max(1, b[d + 0x23A])
            vida = (f32(b, d + 0x1F4) + f32(b, d + 0x200) / 2) * 30
        veces = max(1.0, min(vida, dura if dura > 0 else vida) / cada)
        vivos = cuantos * veces
        k = 0.4 if vivos >= 20 else 0.5 if vivos >= 6 else 0.6 if vivos >= 3 else 1
        if fuerte and vivos >= 20:
            k = 0.25 if vivos >= 40 else 0.33
        if extra:
            k = 0.12 if vivos >= 40 else 0.17 if vivos >= 20 else 0.25 if vivos >= 6 else 0.4 if vivos >= 3 else 1
        aditiva = b[d + 0x0A] in (1, 2) if tipo == 5 else b[d + 0x23E] % 2 == 1
        luz = alcance(b, d2, aditiva)
        crece = min(1.5 if extra else 1.33, max(1.08, (1 / (k * luz)) ** 0.5))
        k = max(k, (0.6 if extra else 1) / (luz * crece ** 2))
        if k > 0.85 or cuantos <= 0:
            continue
        # con pocos por vez, se espacian las veces en lugar de dejar cero
        nuevos = entero(cuantos * k)
        queda = nuevos / cuantos
        cambio = dict(cuenta=k)
        iv = f32(b, d + 0x30) * 30 if tipo == 5 else cada
        if queda > k * 1.25 and veces >= 2 and iv > 0:
            if tipo == 5:
                cambio["intervalo"], queda = espaciar(iv, queda / k), k
            else:
                cambio["intervalo"] = entero(cada * queda / k) / cada
                queda /= cambio["intervalo"]
        if queda < 1:
            cambio.update(brillo=min(luz, max(1.0, 1 / (queda * crece ** 2))), **(dict(ancho=crece, alto=crece, fijas=True) if tipo == 5 else dict(tamano=crece)))
            r[tipo, n] = cambio
    return r


def varios(fiel, cabeceras, fuerte=False, extra=False, retoque=None):
    """`regla` en cada conjunto de un archivo que lleva muchos (comun_eft.bin): un bloque que usan dos emisores se cambia una vez.
    `retoque(b, cab)`: lo que se añade a esa receta."""
    b, hechos = bytes(fiel), set()
    for cab in cabeceras:
        es = emisores(b, cab)
        todo = regla(fiel, cab, fuerte, extra)
        todo.update(retoque(fiel, cab) if retoque else {})
        receta = {q: v for q, v in todo.items() if es[q][1] not in hechos and es[q][2] not in hechos}
        b = aligerar(b, cab, receta)
        hechos |= {x for q in receta for x in es[q][1:] if x is not None}
    return b


def ki_blast(b, cab):
    """De más en un ki blast, que se lanza a cada rato: la segunda capa de la estela, las chispas sueltas de la salida (fase 1 y un instante: tres
    chorros en 0,1 s; queda el mayor) y los emisores de un solo cuadro que tapan los demás."""
    r, chorros = {}, []
    for (tipo, n), (p, d, d2) in emisores(b, cab).items():
        if tipo == 17:
            r[tipo, n] = dict(capa=False, brillo=1.35)
        elif tipo == 5 and b[p + 8] == 1 and 0 < f32(b, p + 0x18) <= 0.2:
            chorros.append((sueltas(b, d, 2) * f32(b, d + 0xA0 + 28) * f32(b, d + 0xE8 + 28), n))
    for _, n in sorted(chorros)[:-1]:
        r[5, n] = "fuera"
    return r


def anidados(fiel):
    """Los ki blasts (c<N>_kb.bin): cada entrada, un BT3C con su cabecera en la 1. Van con `extra` (petición del usuario, 29-12-2026)."""
    b = bytearray(fiel)
    for o, n, tipo in entradas(fiel):
        if tipo == 2 and n:
            b[o:o + n] = varios(fiel[o:o + n], (1,), fuerte=True, extra=True, retoque=ki_blast)
    return bytes(b)


def estela(fiel):
    """La estela del dash (resplandor.bin, EftPGlowCfg): nacen 14 por paso y siempre hay 65 vivos, el tope. Con una vida que para muchos sale
    negativa, esos no llegan a verse: quedan la mitad, más anchos y con más alfa."""
    b = bytearray(fiel)
    d = next(o for o, n, tipo in entradas(fiel) if tipo == 0 and n > 0xA00)
    dura = f32(b, d + 0x1C) + f32(b, d + 0x20)
    struct.pack_into("<ff", b, d + 0x1C, dura - dura * 3, dura * 3)
    for e in range(3):
        por(b, d + 0x2C + e * 4, 1.25)
    for t in range(9):
        for c in range(5):
            o = d + 0x620 + t * 0x50 + c * 16 + 12
            struct.pack_into("<f", b, o, min(UNA_PASADA, f32(b, o) * 1.4))
    return bytes(b)


def llamas(fiel):
    """Las llamas del aura con medio ki o más (aura_prm.bin, EftAuraPrm; graficos/aura.rs), de todos los personajes: una por parte del cuerpo en
    vez de una cada 4,6 unidades, y cada una llama a su relevo cerca de su final y no a un tercio. Quedan poco más de la mitad, algo mayores."""
    b = bytearray(fiel)
    por(b, 0x10, 20)                    # flameStep
    por(b, 0x00, 0.5)                   # endRatio
    por(b, 0x164, 1.1)                  # alfa: con más, cada llama se nota y el aura parpadea
    for o in range(0x64, 0x84, 4):      # largo y tamaño en las cuatro fases
        por(b, o, 1.06)
    return bytes(b)


def main():
    from recetas import COMBATE, RECETAS
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    de, a = sys.argv[1:]
    if os.path.realpath(de) == os.path.realpath(a):
        sys.exit("la salida no puede ser la carpeta de los archivos fieles")
    os.makedirs(a, exist_ok=True)
    for nombre, (cab, receta) in RECETAS.items():
        with open(os.path.join(de, nombre), "rb") as f:
            fiel = f.read()
        with open(os.path.join(a, nombre), "wb") as f:
            f.write(aligerar(fiel, cab, receta))
        print("%s: %d bytes, %d emisores cambiados" % (nombre, len(fiel), len(receta)))
    hechos = set(RECETAS)
    for patron, como in COMBATE:
        for ruta in sorted(glob.glob(os.path.join(de, patron))):
            if os.path.basename(ruta) in hechos:
                continue
            hechos.add(os.path.basename(ruta))
            with open(ruta, "rb") as f:
                fiel = f.read()
            with open(os.path.join(a, os.path.basename(ruta)), "wb") as f:
                f.write(como(fiel))
    print("efectos por regla: %d archivos" % (len(hechos) - len(RECETAS)))


if __name__ == "__main__":
    main()
