import os, sys
sys.path.insert(0, os.getcwd())
from obj66 import KI, obj, s

# habilidades de Blast 1 que esquivan solas, no se inmutan o curan. Escrito por Claude.
BL = [(0, 0x14, 300000), (1, 0x14, 300000)]
G = KI + BL
PRUEBAS = [
 dict(n='rival 0x33 y combo', dist=9, rumbo=160, gauge=G, p1=[(5, 8, 'L2+O+up')], p0=s(9, 100)),
 dict(n='0x37 y le pegan', base='base_teengohan_goku.p2s', port=('8', '0'), dist=9, rumbo=160, gauge=G, p0=[(105, 108, 'L2+O')], p1=s(9, 200)),
 dict(n='0x0C dos veces y le pegan', base='base_tapion_goku.p2s', port=('77', '0'), dist=9, rumbo=160, gauge=G, p0=[(5, 8, 'L2+O+up'), (90, 93, 'L2+O+up')], p1=s(12, 180)),
 dict(n='0x27 y le pegan', base='base_recoome_janemba.p2s', port=('36', '75'), dist=9, rumbo=160, gauge=G, p0=[(5, 8, 'L2+O')], p1=s(9, 100)),
 dict(n='0x3C y le pegan', base='base_nappa_goku.p2s', port=('33', '0'), dist=9, rumbo=160, gauge=G, p0=[(5, 8, 'L2+O')], p1=s(9, 110)),
 dict(n='0x30 cura', base='base_kid_buu_goku.p2s', port=('59', '0'), dist=60, rumbo=160, gauge=G + [(0, 0, 5000)], p0=[(5, 8, 'L2+O+up')], p1=[(1, 2, '')]),
 dict(n='0x27 y ki blasts', base='base_a19_goku.p2s', port=('52', '0'), dist=60, rumbo=160, gauge=G, p0=[(5, 8, 'L2+O')], p1=[(t, t + 2, 'T') for t in range(100, 180, 12)]),
 dict(n='rival 0x33 y rayo', dist=60, rumbo=160, gauge=G, p1=[(5, 8, 'L2+O+up')], p0=[(100, 103, 'L2+T')]),
]
