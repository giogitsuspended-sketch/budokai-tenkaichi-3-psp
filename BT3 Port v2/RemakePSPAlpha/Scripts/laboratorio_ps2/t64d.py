# t64d, dash dragon de lejos sin golpe (RESULTADO_64): Goku (Early) (lado 0) contra Gohan (nino), escenario 0, base_lejos.
# L2+X en t5..8; nada mas. Para comparar posicion y velocidad por actualizacion con el port.
KI = [(0, 0xC, 100000), (1, 0xC, 100000)]
PRUEBAS = [dict(gauge=KI, dist=d, max=200, p0=[(5, 8, 'L2+X')], n='dash dragon sin golpe, a %d' % d) for d in (200, 250, 300, 400, 600)]
