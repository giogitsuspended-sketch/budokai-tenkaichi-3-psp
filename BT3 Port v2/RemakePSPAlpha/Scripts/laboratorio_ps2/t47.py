# vida que se va poco a poco (drainFrom / drainTo, sonidos 0x51 y 0x52; btl_act_h_b.c:74-80, btl_act_f.c:512-540):
# el lanzamiento y el Ultimate de Androide 19 (103) y del Dr. Gero (104), en el lado 0 contra Goku (Early) (lado 1),
# escenario 0, con base_a19_goku.p2s y base_gero_goku.p2s (por los menús, los dos en 0xB antes de guardar).
# El lado 0 empieza con 20000 de vida para que se vea si la recupera. Las escribe Claude Code para la _58.
KI = [(0, 0xC, 100000), (1, 0xC, 100000), (0, 0x14, 500000), (0, 0x0, 20000)]
ULT = dict(dist=60, max=700, gauge=KI + [(0, 0x1C, 30000)], poke=[(0, 0x1085, 'B', 0x68)],
           p0=[(5, 14, 'L2'), (8, 10, 'L2+T+dn')], p1=[(690, 691, 'S')])
LANZ = dict(dist=9, max=700, gauge=KI, p0=[(5, 6, 'X'), (8, 9, 'X')], p1=[(690, 691, 'S')])
A19 = dict(base='base_a19_goku.p2s', port=('Android #19', '0'))
GERO = dict(base='base_gero_goku.p2s', port=('Dr. Gero', '0'))
PRUEBAS = [
 dict(**A19, **LANZ, n='Androide 19: lanzamiento (X X)'),
 dict(**A19, **ULT, n='Androide 19: Ultimate (L2 + T + abajo)'),
 dict(**GERO, **LANZ, n='Dr. Gero: lanzamiento (X X)'),
 dict(**GERO, **ULT, n='Dr. Gero: Ultimate (L2 + T + abajo)'),
]
