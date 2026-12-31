# t64c, camaras de los choques (RESULTADO_64). Como t12/07 (dash dragon contra dash dragon, machacando derecha) y t12/05-06 (choque
# de rayos ganando y perdiendo). Lado 0 = el de la base (Goku (Early) en base_lejos), lado 1 = el rival. rumbo 160, ki lleno.
KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
def C(b, de, a, cada, dur=1): return [(t, t + dur, b) for t in range(de, a, cada)]
B = dict(rumbo=160, gauge=KI, max=400)
CC = dict(B, dist=150, p0=[(5, 8, 'L2+X')] + C('rt', 30, 150, 2), p1=[(5, 8, 'L2+X')])
RY = dict(B, dist=220)
PRUEBAS = [
 dict(CC, n='choque cuerpo a cuerpo (t12/07), Goku contra Gohan, escenario 0'),
 dict(RY, n='choque de rayos ganando (t12/05)', p0=[(5, 14, 'L2'), (8, 10, 'L2+T')] + C('rt', 30, 130, 2), p1=[(5, 14, 'L2'), (8, 10, 'L2+T')]),
 dict(RY, n='choque de rayos perdiendo (t12/06)', p0=[(5, 14, 'L2'), (8, 10, 'L2+T')], p1=[(5, 14, 'L2'), (8, 10, 'L2+T')] + C('rt', 30, 130, 2)),
 dict(CC, base='base_broly_lss_goku.p2s', n='choque cuerpo a cuerpo, Broly LSS (alto) contra Goku'),
 dict(CC, base='base_chiaotzu_goku.p2s', n='choque cuerpo a cuerpo, Chiaotzu (bajo) contra Goku'),
 dict(CC, base='base_rocas.p2s', n='choque cuerpo a cuerpo, Rocky Area'),
 dict(CC, base='base_ruinas.p2s', n='choque cuerpo a cuerpo, City Ruins'),
]
