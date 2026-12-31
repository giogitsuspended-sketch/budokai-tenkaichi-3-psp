# El ring del Torneo: Goku (Early) (lado 0) contra Kid Gohan (lado 1) en el escenario 4 (World Tournament Stage - Noon),
# con base_torneo.p2s: por los menus, los dos en 0xB y en el ring, cerca de un borde. Las escribe Claude para que las
# grabe Claude Code. `mapa` es el escenario del port.
B = dict(base='base_torneo.p2s', port=('0', '1'), mapa=4, cam=(180, 0), p1=[])
C = [(5, 56, 'S')]
PRUEBAS = [
 dict(B, n='andar fuera del ring', dist=9, p0=[(5, 150, 'lf')]),
 dict(B, n='dash fuera del ring', dist=60, p0=[(5, 70, 'X+lf')]),
 dict(B, n='saltar fuera del ring', dist=60, p0=[(5, 40, 'lf'), (40, 42, 'R1+lf'), (43, 110, 'lf')]),
 dict(B, n='cargado: vida llena', dist=9, p0=C),
 dict(B, n='cargado: media vida', dist=9, p0=C, gauge=[(1, 0x0, 15000)]),
 dict(B, n='cargado: casi sin vida', dist=9, p0=C, gauge=[(1, 0x0, 2500)]),
 dict(B, n='cargado que vence', dist=9, p0=C, gauge=[(1, 0x0, 500)]),
 dict(B, n='agarre (X X)', dist=9, p0=[(5, 6, 'X'), (8, 9, 'X')]),
]
