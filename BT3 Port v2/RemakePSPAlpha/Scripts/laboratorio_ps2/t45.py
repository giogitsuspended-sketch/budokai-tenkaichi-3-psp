# las entradas de t2/02..09 con Great Ape Vegeta (lado 0, gigante: la forma 1 de Vegeta (Scouter)) contra Goku
# (Early) (lado 1), escenario 0, con base_ozaru_vegeta_goku.p2s (por los menús, los dos en 0xB antes de guardar).
# Las escribe Claude Code para la _58.
B = dict(base='base_ozaru_vegeta_goku.p2s', port=('Vegeta (Scouter)\np1_forma = 1', '0'), p1=[])
def c(d): return [(5, 56, 'S' + ('+' + d if d else ''))]
PRUEBAS = [
 dict(B, n='cargado neutro + X', dist=9, p0=c('') + [(84, 86, 'X')]),
 dict(B, n='cargado arriba + X', dist=9, p0=c('up') + [(84, 86, 'X')]),
 dict(B, n='cargado abajo', dist=9, p0=c('dn')),
 dict(B, n='cargado izquierda', dist=9, p0=c('lf')),
 dict(B, n='cargado derecha', dist=9, p0=c('rt')),
 dict(B, n='rush x6', dist=9, p0=[(5 + 9 * k, 8 + 9 * k, 'S') for k in range(6)]),
 dict(B, n='agarre (X X)', dist=9, p0=[(5, 6, 'X'), (8, 9, 'X')]),
 dict(B, n='cargado neutro + T', dist=9, p0=c('') + [(84, 86, 'T')]),
]
