# t64j, combo de 4 golpes acabado en triangulo (RESULTADO_64): Super Janemba (75, lado 1 de base_recoome_janemba) contra Recoome,
# y Goku (Early) (lado 0 de base_lejos) contra Gohan (nino). Sin guardia. Escenario de cada base.
KI = [(0, 0xC, 100000), (1, 0xC, 100000)]
R4T = [(5 + 9 * k, 8 + 9 * k, 'S') for k in range(4)] + [(45, 48, 'T')]
PRUEBAS = [
 dict(base='base_recoome_janemba.p2s', gauge=KI, dist=9, max=200, p0=[], p1=R4T, n='Super Janemba: S S S S y T'),
 dict(base='base_lejos.p2s', gauge=KI, dist=9, max=200, p0=R4T, p1=[], n='Goku (Early): S S S S y T'),
]
