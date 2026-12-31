# contras a tiempo con la vida entera y mas desvanecimientos
KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
B = dict(dist=9, rumbo=160, gauge=KI)
R = [(5 + 9 * k, 8 + 9 * k, 'S') for k in range(6)]
S = [(5, 56, 'S')]
def C(b, de, a, cada, dur=2): return [(t, t + dur, b) for t in range(de, a, cada)]
PRUEBAS = [
 dict(B, n='desvanecido derecha', p0=S + [(63, 67, 'rt'), (64, 66, 'T')]),
 dict(B, n='z counter t=8', p0=[(8, 9, 'S+up')], p1=R),
 dict(B, n='z counter t=12', p0=[(12, 13, 'S+up')], p1=R),
 dict(B, n='z counter t=20', p0=[(20, 21, 'S+up')], p1=R),
 dict(B, n='esquiva t=12', p0=[(12, 14, 'O')], p1=R),
 dict(B, n='esquiva t=20', p0=[(20, 22, 'O')], p1=R),
 dict(B, n='esquiva pagada del golpe cargado', p0=C('O', 40, 70, 4, 1), p1=S),
 dict(B, n='golpe arriba + X mantenido', p0=[(5, 56, 'S+up'), (64, 100, 'X')]),
]
