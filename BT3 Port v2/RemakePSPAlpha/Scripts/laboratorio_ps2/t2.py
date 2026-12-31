def c(d): return [(5, 56, 'S' + ('+' + d if d else ''))]
PRUEBAS = [
 dict(n='cargado neutro + X', dist=9, p0=c('') + [(84, 86, 'X')]),
 dict(n='cargado arriba + X', dist=9, p0=c('up') + [(84, 86, 'X')]),
 dict(n='cargado abajo', dist=9, p0=c('dn')),
 dict(n='cargado izquierda', dist=9, p0=c('lf')),
 dict(n='cargado derecha', dist=9, p0=c('rt')),
 dict(n='rush x6', dist=9, p0=[(5 + 9 * k, 8 + 9 * k, 'S') for k in range(6)]),
 dict(n='agarre (X X)', dist=9, p0=[(5, 6, 'X'), (8, 9, 'X')]),
 dict(n='cargado neutro + T', dist=9, p0=c('') + [(84, 86, 'T')]),
]
