# Vegeta Super Saiyan contra Frieza 1st Form: onda explosiva, rayo que paraliza y lo basico con otros personajes
KI = [(0, 0xC, 90000), (1, 0xC, 90000), (0, 0x14, 500000), (1, 0x14, 500000)]
B = dict(base='base_vegeta_frieza.p2s', port=('10\np1_forma = 1', '42\np2_forma = 0'), cam=(171.4, -8.4), gauge=KI)
# el jugador empieza aterrizando (0x11, 10 actualizaciones): las entradas van desde la 25
H = [(25, 34, 'L2'), (28, 30, 'O')]
def s(n, de=25): return [(de + 9 * k, de + 3 + 9 * k, 'S') for k in range(n)]
PRUEBAS = [
 dict(B, n='onda explosiva cerca', dist=8, p0=H),
 dict(B, n='onda explosiva contra la guardia', dist=8, p0=H, p1=[(3, 120, 'O')]),
 dict(B, n='onda explosiva a 25', dist=25, p0=H),
 dict(B, n='rayo de Frieza al jugador', dist=15, p0=[], p1=H),
 dict(B, n='rayo de Frieza contra la guardia', dist=15, p0=[(3, 120, 'O')], p1=H),
 dict(B, n='combo de 5', dist=9, p0=s(5)),
 dict(B, n='dash adelante', dist=80, p0=[(25, 80, 'X+up')]),
 dict(B, n='golpe cargado', dist=9, p0=[(25, 76, 'S')]),
]
