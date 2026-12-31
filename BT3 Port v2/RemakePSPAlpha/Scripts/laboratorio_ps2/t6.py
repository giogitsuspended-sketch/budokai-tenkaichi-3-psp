# objetivo fijado (L1 = R del port), persecuciones tras lanzar y el doble toque de L1 (0x42)
KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
S = [(5, 56, 'S')]
B = dict(dist=9, rumbo=160, gauge=KI)
def s(n, de=5): return [(de + 9 * k, de + 3 + 9 * k, 'S') for k in range(n)]
PRUEBAS = [
 dict(B, n='L1 cerca + combo', p0=[(10, 12, 'L1')] + s(3, 30)),
 dict(B, n='L1 lejos + X', dist=80, p0=[(10, 12, 'L1'), (30, 60, 'X')]),
 dict(B, n='golpe + X + S + X + S', p0=S + [(64, 66, 'X'), (80, 82, 'S'), (120, 122, 'X'), (136, 138, 'S')]),
 dict(B, n='golpe arriba + X + S', p0=[(5, 56, 'S+up'), (84, 86, 'X'), (100, 102, 'S'), (109, 111, 'S')]),
 dict(B, n='remate arriba + X + S', p0=s(3) + [(31, 36, 'up'), (32, 34, 'T'), (52, 60, 'X'), (70, 72, 'S'), (79, 81, 'S')]),
 dict(B, n='L1 L1', p0=[(10, 11, 'L1'), (14, 15, 'L1')]),
 dict(B, n='L1 lejos quieto', dist=80, p0=[(10, 12, 'L1')]),
 dict(B, n='golpe + L1 + X', p0=S + [(62, 64, 'L1'), (70, 72, 'X')]),
]
