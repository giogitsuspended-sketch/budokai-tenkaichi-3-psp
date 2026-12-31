# Agua: Goku (Early) (lado 0) contra Kid Gohan (lado 1) en el escenario 11 (Islands), con base_agua.p2s: por los menus,
# los dos en 0xB y sobre el agua (lejos de una isla), y el lado 0 volando. Las escribe Claude para que las grabe Claude
# Code. `mapa` es el escenario del port.
B = dict(base='base_agua.p2s', port=('0', '1'), mapa=11, cam=(172.9, -7.1), p1=[], gauge=[(0, 0xC, 40000)])
PRUEBAS = [
 dict(B, n='bajar hasta el fondo', dist=9, p0=[(5, 150, 'R2')]),
 dict(B, n='bajar y subir', dist=9, p0=[(5, 70, 'R2'), (80, 200, 'R1')]),
 dict(B, n='hundido: andar y dash', dist=60, p0=[(5, 60, 'R2'), (70, 110, 'lf'), (120, 180, 'X+lf')]),
 dict(B, n='hundido: carga de ki', dist=60, p0=[(5, 60, 'R2'), (70, 160, 'L2')]),
 dict(B, n='dash por la superficie', dist=60, p0=[(5, 14, 'R2'), (30, 90, 'X+lf')]),
 dict(B, n='cargado abajo al agua', dist=9, p0=[(5, 56, 'S+dn')]),
 dict(B, n='rush x6 hundidos', dist=9, p0=[(5 + 9 * k, 8 + 9 * k, 'S') for k in range(6)]),
]
