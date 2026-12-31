# tecnicas: paradas, camaras y choque de rayos
KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
B = dict(dist=220, rumbo=160, gauge=KI)
def C(b, de, a, cada, dur=1): return [(t, t + dur, b) for t in range(de, a, cada)]
A = [(2, 200, 'lf')]
PRUEBAS = [
 dict(B, n='rayo del rival con el jugador andando', p1=[(5, 14, 'L2'), (8, 10, 'L2+T+up')], p0=A),
 dict(B, n='rayo cargable del jugador', p0=[(5, 14, 'L2'), (8, 10, 'L2+T')], p1=A),
 dict(B, n='rush del jugador', dist=80, p0=[(5, 14, 'L2'), (8, 10, 'L2+T+up')], p1=A),
 dict(B, n='choque de rayos ganando', p0=[(5, 14, 'L2'), (8, 10, 'L2+T')] + C('rt', 30, 130, 2), p1=[(5, 14, 'L2'), (8, 10, 'L2+T')]),
 dict(B, n='choque de rayos perdiendo', p0=[(5, 14, 'L2'), (8, 10, 'L2+T')], p1=[(5, 14, 'L2'), (8, 10, 'L2+T')] + C('rt', 30, 130, 2)),
 dict(B, n='dash dragon contra dash dragon', dist=150, p0=[(5, 8, 'L2+X')] + C('rt', 30, 150, 2), p1=[(5, 8, 'L2+X')]),
 dict(B, n='smash a tope', dist=9, poke=[(0, 0x1085, 'B', 0x68)], gauge=KI + [(0, 0x1C, 30000)], p0=[(5, 60, 'S')], p1=A),
 dict(B, n='rayo cargable a tope', p0=[(5, 14, 'L2'), (8, 90, 'L2+T')], p1=[]),
]
