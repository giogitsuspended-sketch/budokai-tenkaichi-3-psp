SM = 'S'
def carga(d): return [(5, 6 + 50, 'S' + ('+' + d if d else ''))]
PRUEBAS = [
 dict(n='cargado neutro + X', dist=13, p0=carga('') + [(75, 78, 'X')]),
 dict(n='cargado arriba + X', dist=13, p0=carga('up') + [(75, 78, 'X')]),
 dict(n='cargado abajo', dist=13, p0=carga('dn')),
 dict(n='cargado izquierda', dist=13, p0=carga('lf')),
 dict(n='cargado derecha', dist=13, p0=carga('rt')),
 dict(n='rush x5', dist=13, p0=[(5 + 9 * k, 8 + 9 * k, 'S') for k in range(6)]),
 dict(n='agarre (X X)', dist=13, p0=[(5, 6, 'X'), (8, 9, 'X')]),
 dict(n='X mantenido lejos', p0=[(5, 60, 'X')]),
]
