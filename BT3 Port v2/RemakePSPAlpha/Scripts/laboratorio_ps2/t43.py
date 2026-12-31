# transformaciones: Vegeta (el de las formas Super Saiyan y Super Vegeta, lado 0) contra Goku (Early) (lado 1),
# escenario 0, con base_vegeta_goku.p2s (por los menús, los dos en 0xB antes de guardar). SELECT es R3 en el
# laboratorio: solo, la forma siguiente; con izquierda, la primera de transTarget; abajo + SELECT, la forma base
# (BtlAct_CheckTransformInput). Cuesta barras de Blast (BtlAct_CanTransform). La dirección tiene que estar ya
# mantenida cuando llega SELECT: con las dos en la misma actualización cuenta como SELECT solo (probado: t43/07 igual a
# t43/08). Las escribe Claude Code para la _58.
KI = [(0, 0xC, 100000), (1, 0xC, 100000), (0, 0x14, 500000), (1, 0x14, 500000)]
V = dict(base='base_vegeta_goku.p2s', port=('Vegeta', '0'), gauge=KI)
R = [(5 + 9 * k, 8 + 9 * k, 'S') for k in range(6)]
PRUEBAS = [
 dict(V, n='Super Saiyan desde neutro, cerca', dist=9, p0=[(5, 7, 'R3')], p1=[]),
 dict(V, n='Super Saiyan desde neutro, lejos', dist=150, p0=[(5, 7, 'R3')], p1=[]),
 dict(V, n='directo a Super Vegeta (arriba mantenido + R3)', dist=9,
      p0=[(1, 19, 'up'), (5, 6, 'R3+up'), (11, 12, 'R3+up')], p1=[]),
 dict(V, n='transformarse cuando el rival ataca', dist=9, p0=[(5, 7, 'R3')], p1=R),
 dict(V, n='transformarse a mitad del combo del rival', dist=9, p0=[(20, 22, 'R3')], p1=R),
 dict(V, n='Super Saiyan y vuelta a la base (abajo + R3)', dist=60,
      p0=[(5, 7, 'R3'), (196, 214, 'dn'), (200, 201, 'R3+dn'), (206, 207, 'R3+dn')], p1=[]),
 dict(V, n='Super Saiyan y luego Super Vegeta', dist=60, p0=[(5, 7, 'R3'), (200, 202, 'R3')], p1=[]),
 dict(V, n='transformarse sin barras de Blast', dist=60, gauge=KI[:2] + [(0, 0x14, 0)], p0=[(5, 7, 'R3')], p1=[]),
]
