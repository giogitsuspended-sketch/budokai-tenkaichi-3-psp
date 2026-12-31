# absorción (acción 0x3D, BtlParam_GetFlags & 2): Super 17 (lado 0) contra Goku (Early) (lado 1), escenario 0, con
# base_super17_goku.p2s (hecho por los menús, como los de t41). El lado 0 aguanta ○ y pulsa un lado cuando llega el
# disparo (condición 43, como t16/08); el lado 1 tira un ki blast normal (△) y un rayo (L2 + △, el de t12/03).
# Mirar: 0x3D en el lado 0, el ki que le entra (columna ki) y la barra (mp), y que la vida no baja.
# Las escribe Claude Code para la _58.
KI = [(0, 0xC, 50000), (1, 0xC, 100000), (0, 0x14, 500000), (1, 0x14, 500000)]
S = dict(base='base_super17_goku.p2s', port=('Super 17', '0'), gauge=KI)
def lados(de, a, k='lf', cada=4): return [(t, t + 1, k) for t in range(de, a, cada)]
RAYO = [(5, 14, 'L2'), (8, 10, 'L2+T')]
PRUEBAS = [
 dict(S, n='absorbe un ki blast', dist=60, p1=[(5, 7, 'T')], p0=[(3, 120, 'O')] + lados(6, 40, cada=2)),
 dict(S, n='absorbe un rayo', dist=150, p1=RAYO, p0=[(3, 200, 'O')] + lados(12, 90)),
 dict(S, n='ki blast y luego rayo', dist=100, p1=[(5, 7, 'T'), (70, 79, 'L2'), (73, 75, 'L2+T')],
      p0=[(3, 250, 'O')] + lados(6, 40, cada=2) + lados(76, 160)),
 dict(S, n='guardia sin lado contra el ki blast', dist=60, p1=[(5, 7, 'T')], p0=[(3, 120, 'O')]),
 dict(S, n='guardia sin lado contra el rayo', dist=150, p1=RAYO, p0=[(3, 200, 'O')]),
 dict(S, n='absorbe un ki blast (lado derecho)', dist=60, p1=[(5, 7, 'T')],
      p0=[(3, 120, 'O')] + lados(6, 40, 'rt', cada=2)),
]
