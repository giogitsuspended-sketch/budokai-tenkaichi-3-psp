# lanzamientos, habilidad, transformacion, Ultimate y mas remates
KI = [(0, 0xC, 90000), (1, 0xC, 90000), (0, 0x14, 500000)]
B = dict(dist=9, rumbo=160, gauge=KI)
MP = dict(poke=[(0, 0x1085, 'B', 0x68)], gauge=KI + [(0, 0x1C, 30000)])
def s(n, de=5): return [(de + 9 * k, de + 3 + 9 * k, 'S') for k in range(n)]
def C(b, de, a, cada, dur=2): return [(t, t + dur, b) for t in range(de, a, cada)]
PRUEBAS = [
 dict(B, n='agarre roto con X', p0=[(5, 6, 'X'), (8, 9, 'X')], p1=C('X', 6, 30, 3, 1)),
 dict(B, n='remate del combo 1 + T', p0=s(1) + [(14, 16, 'T')]),
 dict(B, n='remate del combo 2 + T', p0=s(2) + [(23, 25, 'T')]),
 dict(B, n='remate del combo 4 + T', p0=s(4) + [(41, 43, 'T')]),
 dict(B, n='remate del combo 5 + T', p0=s(5) + [(50, 52, 'T')]),
 dict(B, n='habilidad 1', p0=[(5, 14, 'L2'), (8, 10, 'L2+O')]),
 dict(B, n='transformarse', p0=[(5, 7, 'R3')]),
 dict(B, n='ultimate', dist=80, poke=MP['poke'], gauge=MP['gauge'], p0=[(5, 14, 'L2'), (8, 10, 'L2+T+dn')]),
]
