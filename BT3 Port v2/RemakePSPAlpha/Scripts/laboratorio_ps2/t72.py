# la Bomba de Espíritu de Goku (Mid) (Ultimate 0x268), en Max Power: la misma en cada ranura, para guardar a tiempos distintos
B = dict(dist=300, rumbo=160, max=400, gauge=[(0, 0xC, 100000), (0, 0x1C, 30000), (0, 0x14, 500000)], poke=[(0, 0x1085, 'B', 0x68)], port=('Goku (Mid)', 'Goku (Mid)'))
PRUEBAS = [dict(B, n='bomba %d' % k, p0=[(5, 14, 'L2+dn'), (8, 10, 'L2+T+dn')], p1=[]) for k in range(2)]
