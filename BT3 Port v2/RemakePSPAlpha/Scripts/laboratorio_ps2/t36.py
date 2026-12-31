# (grabada como t20 el 23-12-2026; renumerada: Opus 5.6 usa t19..t21)
# Power Guard (más), guardia rota por golpes cargados y agarre fuerte 0xB6 (↑ + BLAST pulsado cerca, condición 94, con
# flags2 & 0x80000: Goku (Early), Super Vegeta y Frieza 2.a forma). Gohan niño es diminuto (BtlParam_GetUnk2 0) y Frieza
# 2.a forma grande (3). Sin personaje gigante ni con el agarre 0xBB (flag 0x200) en los savestates
# En base_vegeta_frieza el lado 0 sin guion lo mueve la IA: p0=[] lo deja quieto
KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
B = dict(dist=9, rumbo=160, gauge=KI)
KI2 = [(0, 0xC, 90000), (1, 0xC, 90000), (0, 0x14, 500000), (1, 0x14, 500000)]
V = dict(base='base_svegeta_frieza2.p2s', port=('10\np1_forma = 2', '42\np2_forma = 1'), cam=(171.7, -8.3), dist=9,
         gauge=KI2)
def s(n, de=5): return [(de + 9 * k, de + 3 + 9 * k, 'S') for k in range(n)]
def C(b, de, a, cada, dur=2): return [(t, t + dur, b) for t in range(de, a, cada)]
CARG = [(5, 56, 'S'), (75, 126, 'S'), (145, 196, 'S'), (215, 266, 'S'), (285, 336, 'S')]
AG = [(5, 10, 'up'), (6, 8, 'T')]
# en base_svegeta_frieza2 el lado 0 aterriza (0x11) hasta la 10: sus entradas desde la 25
AG25 = [(25, 30, 'up'), (26, 28, 'T')]
PRUEBAS = [
 dict(B, n='sin Power Guard: Goku MP y cargado', poke=[(0, 0x1085, 'B', 0x68)], gauge=KI + [(0, 0x1C, 30000)],
      p1=[(5, 56, 'S')]),
 dict(V, n='Power Guard: Frieza 2.a MP y combo', poke=[(1, 0x1085, 'B', 0x68)], gauge=KI2 + [(1, 0x1C, 30000)], p0=s(5, 25)),
 dict(B, n='guardia contra cargados hasta romperse', max=400, p0=[(3, 390, 'O')], p1=CARG),
 dict(V, n='guardia de Super Vegeta contra cargados', max=400, p0=[(25, 390, 'O')], p1=CARG),
 dict(B, n='agarre fuerte a Gohan nino a 5', dist=5, p0=AG),
 dict(B, n='agarre fuerte a 5 y el rival machaca', dist=5, p0=AG, p1=C('S', 8, 90, 3, 1)),
 dict(V, n='agarre fuerte a Frieza 2.a (grande) a 6', dist=6, p0=AG25),
 dict(V, n='agarre fuerte de Frieza 2.a a 5', dist=5, p0=[], p1=AG),
]
