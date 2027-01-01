# lanzar hacia arriba con ↑ + triángulo (remate 0x5E, el rival en 0xCE) y seguirlo: X (dash de persecución 0x34) y triángulo (ataque de
# tabla 0x9C), y las dos a la vez. Base: un combate de Goku (Mid) contra Goku (Mid) (BASE_P2S)
KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
B = dict(dist=9, gauge=KI, port=('Goku (Mid)', 'Goku (Mid)'), max=200)
A = [(5, 8, 'S'), (14, 16, 'T+up')]
def C(b, de, a, cada, dur=2): return [(t, t + dur, b) for t in range(de, a, cada)]
PRUEBAS = [
 dict(B, n='arriba, sin nada', p0=A),
 dict(B, n='arriba, X una vez', p0=A + [(30, 32, 'X')]),
 dict(B, n='arriba, X y luego T', p0=A + [(30, 32, 'X')] + C('T', 38, 90, 4)),
 dict(B, n='arriba, X+T a la vez', p0=A + [(30, 32, 'X+T')]),
 dict(B, n='arriba, X+T seguidos', p0=A + C('X+T', 24, 90, 4)),
 dict(B, n='arriba, X mantenido y T', p0=A + [(30, 90, 'X')] + C('T', 38, 90, 4)),
 dict(B, n='arriba, X tarde y T', p0=A + [(46, 48, 'X')] + C('T', 52, 100, 4)),
 dict(B, n='arriba, palanca arriba, X y T', p0=[(5, 8, 'S'), (13, 90, 'up'), (14, 16, 'T'), (30, 32, 'X')] + C('T', 38, 90, 4)),
]
