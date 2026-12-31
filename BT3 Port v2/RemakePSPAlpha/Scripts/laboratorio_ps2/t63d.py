# t63d, dash dragon y golpe (RESULTADO_63): Goku (Early) (lado 0) contra Gohan (nino), escenario 0, base_lejos, a 150.
# L2+X en 5..8 abre el dash dragon; S (cuadrado) 3 actualizaciones en distintos momentos del dash.
KI = [(0, 0xC, 100000), (1, 0xC, 100000)]
B = dict(gauge=KI, dist=150, max=300)
D = [(5, 8, 'L2+X')]
PRUEBAS = [dict(B, n='dash dragon sin golpe, a 150', p0=D)] + [
    dict(B, n='dash dragon + S en t%d' % k, p0=D + [(k, k + 3, 'S')]) for k in (10, 16, 22, 30, 40, 55)] + [
    dict(B, n='dash dragon sin golpe, a 300', dist=300, p0=D)]
