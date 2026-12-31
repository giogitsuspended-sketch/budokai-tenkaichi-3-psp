# Remate de tecnica en Max Power (BtlAct_QueueComboFinish): golpe cargado, dos desvanecidos y otra vez T. Goku (Early)
# contra Kid Gohan, como t5/04. Las escribe Claude para que las grabe Claude Code.
KI = [(0, 0xC, 90000), (1, 0xC, 90000)]
B = dict(dist=9, rumbo=160, poke=[(0, 0x1085, 'B', 0x68)], gauge=KI + [(0, 0x1C, 30000)])
S = [(5, 56, 'S')]
def T(d, de, a): return [(t, t + 2, 'T' + ('+' + d if d else '')) for t in range(de, a, 4)]
PRUEBAS = [
 dict(B, n='desvanecidos arriba y T', p0=S + T('up', 64, 200)),
 dict(B, n='desvanecidos izquierda y T', p0=S + T('lf', 64, 200)),
 dict(B, n='arriba, izquierda y T', p0=S + T('up', 64, 68) + T('lf', 72, 200)),
 dict(B, n='cargado arriba, arriba y T', p0=[(5, 56, 'S+up')] + T('up', 64, 200)),
]
