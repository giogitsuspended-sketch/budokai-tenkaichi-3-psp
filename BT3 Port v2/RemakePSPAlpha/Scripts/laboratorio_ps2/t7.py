# movimientos que faltaban en el port: pasos de desvío (0x3E / 0x3F), media vuelta (0x3A), recuperaciones (0xE6) y
# machacar; y el agarre con los papeles cambiados (el rival agarra al jugador)
KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
B = dict(dist=9, rumbo=160, gauge=KI)
R = [(5 + 9 * k, 8 + 9 * k, 'S') for k in range(6)]
def s(n, de=5): return [(de + 9 * k, de + 3 + 9 * k, 'S') for k in range(n)]
def C(b, de, a, cada, dur=2): return [(t, t + dur, b) for t in range(de, a, cada)]
PRUEBAS = [
 dict(B, n='dash + O', dist=80, p0=[(5, 60, 'X+up'), (20, 22, 'O')]),
 dict(B, n='dash + O O', dist=80, p0=[(5, 70, 'X+up'), (20, 22, 'O'), (28, 30, 'O')]),
 dict(B, n='salto + O', p0=[(5, 7, 'R1'), (12, 14, 'O')]),
 dict(B, n='rival detras + S', rumbo=-20, p0=[(10, 13, 'S')]),
 dict(n='remate arriba del rival + abajo + S', dist=9, gauge=KI, p1=s(3) + [(31, 36, 'up'), (32, 34, 'T')],
      p0=[(45, 90, 'dn')] + C('S', 50, 90, 4)),
 dict(n='sonic sway del rival + arriba', dist=9, gauge=KI, p1=[(4, 60, 'O'), (8, 10, 'T')], p0=R + [(70, 150, 'up')]),
 dict(n='golpe cargado del rival + machacar', dist=9, gauge=KI, p1=[(5, 56, 'S')], p0=C('S', 70, 230, 3)),
 dict(n='agarre del rival', dist=9, gauge=KI, p1=[(5, 6, 'X'), (8, 9, 'X')], p0=[]),
]
