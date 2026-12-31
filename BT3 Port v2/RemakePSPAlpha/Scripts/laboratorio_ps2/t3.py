KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
S = [(5, 56, 'S')]
PRUEBAS = [
 dict(n='desvanecido neutro', dist=9, gauge=KI, p0=S + [(64, 66, 'T')]),
 dict(n='desvanecido arriba', dist=9, gauge=KI, p0=S + [(63, 67, 'up'), (64, 66, 'T')]),
 dict(n='desvanecido izquierda', dist=9, gauge=KI, p0=S + [(63, 67, 'lf'), (64, 66, 'T')]),
 dict(n='desvanecidos seguidos', dist=9, gauge=KI, p0=S + [(64 + 8 * k, 66 + 8 * k, 'T') for k in range(16)]),
 dict(n='golpe + X + golpe del dash', dist=9, gauge=KI, p0=S + [(64, 66, 'X'), (80, 100, 'S')]),
 dict(n='golpe + X + L2X + S', dist=9, gauge=KI, p0=S + [(64, 66, 'X'), (84, 86, 'L2+X'), (100, 103, 'S')]),
 dict(n='dash + patada', dist=80, gauge=KI, p0=[(5, 30, 'X+up'), (12, 14, 'S')]),
 dict(n='dash dragon + S', dist=150, gauge=KI, p0=[(5, 8, 'L2+X'), (14, 17, 'S'), (60, 62, 'S')]),
]
