# Un personaje que no vuela (parametro +0x10 & 0x1000: 11, 55, 60, 66 a 70, 150, 156 y 157), el 55 (indice 24 del menu),
# lado 0, contra Goku (Early) (lado 1), escenario 0, con base_novuela.p2s (por los menus, los dos en 0xB). Las escribe
# Claude para que las grabe Claude Code.
B = dict(base='base_novuela.p2s', port=('24', '0'), p1=[])
PRUEBAS = [
 dict(B, n='salto y saltitos', dist=60, p0=[(5, 7, 'R1'), (25, 27, 'R1'), (60, 62, 'R1')]),
 dict(B, n='subir mantenido', dist=60, p0=[(5, 120, 'R1')]),
 dict(B, n='saltito y caer con abajo', dist=60, p0=[(5, 7, 'R1'), (25, 27, 'R1'), (70, 72, 'R2')]),
 dict(B, n='andar en el aire', dist=60, p0=[(5, 7, 'R1'), (25, 27, 'R1'), (60, 120, 'lf')]),
 dict(B, n='carga en el aire', dist=60, p0=[(5, 7, 'R1'), (25, 27, 'R1'), (60, 120, 'L2')]),
 dict(B, n='guardia en el aire', dist=60, p0=[(5, 7, 'R1'), (25, 27, 'R1'), (60, 120, 'O')]),
 dict(B, n='subida rapida', dist=60, p0=[(5, 60, 'R1x2')]),
 dict(B, n='dash al aire', dist=60, p0=[(5, 60, 'X+up'), (62, 64, 'R1')]),
]
