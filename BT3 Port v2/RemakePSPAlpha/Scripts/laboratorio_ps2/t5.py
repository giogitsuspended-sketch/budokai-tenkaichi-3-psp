KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
S = [(5, 56, 'S')]
MP = [(0, 0x1085, 'B', 0x68)]
B = dict(dist=9, rumbo=160, gauge=KI)
def C(b, de, a, cada, dur=2): return [(t, t + dur, b) for t in range(de, a, cada)]
PRUEBAS = [
 dict(B, n='desvanecido', p0=S + [(64, 66, 'T')]),
 dict(B, n='desvanecido + X + S', p0=S + [(64, 66, 'T')] + C('X', 92, 104, 4) + C('S', 118, 140, 6, 3)),
 dict(B, n='desvanecidos en Max Power', gauge=KI + [(0, 0x1C, 30000)], poke=MP, p0=S + C('T', 64, 260, 5)),
 dict(B, n='golpe + X + S corto', p0=S + [(64, 66, 'X'), (80, 82, 'S')]),
 dict(B, n='golpe + X + S + T', p0=S + [(64, 66, 'X'), (80, 82, 'S')] + C('T', 92, 120, 4)),
 dict(B, n='golpe arriba + T', p0=[(5, 56, 'S+up'), (64, 66, 'T')]),
 dict(B, n='golpe + X + L2X + S', p0=S + [(64, 66, 'X'), (90, 92, 'L2+X')] + C('S', 104, 130, 5)),
 dict(B, n='dash izquierda y vuelta', dist=80, p0=[(5, 40, 'X+lf'), (40, 70, 'X+up')]),
]
