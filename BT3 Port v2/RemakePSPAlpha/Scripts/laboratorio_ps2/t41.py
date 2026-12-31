# técnicas de las clases 3, 4, 5 y 8 (_57): las que la _56 daba mal. Las dos primeras valen con los savestates que ya
# hay; las demás piden un savestate con ese personaje en el lado 0 contra Goku (Early), escenario 0, hecho por los menús:
#   base_piccolo_goku (Piccolo End), base_krillin_goku, base_guldo_goku, base_hercule_goku, base_cooler_goku y
#   base_tapion_goku. Las que no tengas, quítalas: cada una es una prueba suelta.
# Mirar: cuántos golpes da y cada cuántas actualizaciones, cuándo empieza +4 (flag 0xA8) y +6 (flag 0xA9), y en Guldo y
# Hercule las acciones 0x12A (el que atrapa) y 0x133 (el atrapado) y cuándo salta la vida.
# Las escribe Claude (Opus 5.6) para Claude Code; sin grabar todavía.
KI = [(0, 0xC, 100000), (1, 0xC, 100000), (0, 0x14, 500000), (1, 0x14, 500000)]
MP = dict(poke=[(0, 0x1085, 'B', 0x68)], gauge=KI + [(0, 0x1C, 30000)])
V = dict(base='base_svegeta_frieza2.p2s', port=('10\np1_forma = 2', '42\np2_forma = 1'), cam=(171.7, -8.3), gauge=KI)
RJ = dict(base='base_recoome_janemba.p2s', port=('36', '75'), gauge=KI)
def T(d, de=5): return [(de, de + 9, 'L2'), (de + 3, de + 5, 'L2+T' + d)]
def G(base, menu, **k): return dict(base='base_%s_goku.p2s' % base, port=(menu, '0'), gauge=KI, **k)
PRUEBAS = [
 dict(V, n='Frieza 2.a: 0x198 (clase 4, variante 3)', dist=150, p0=[], p1=T('+up', 25)),
 dict(RJ, n='Janemba: 0x18D (clase 4, variante 1)', dist=150, p0=[], p1=T('+up')),
 dict(G('piccolo', '9'), n='Piccolo: 0x26D (clase 4, variante 0)', dist=150, p0=T('+dn'), p1=[], poke=MP['poke'],
      gauge=MP['gauge']),
 dict(G('krillin', '4'), n='Krillin: 0x157 (clase 5, seis discos)', dist=150, p0=T('+dn'), p1=[], poke=MP['poke'],
      gauge=MP['gauge']),
 dict(G('guldo', '39'), n='Guldo: 0x282 (clase 8, atrapa y lanza)', dist=150, p0=T('+dn'), p1=[], poke=MP['poke'],
      gauge=MP['gauge']),
 dict(G('hercule', '24'), n='Hercule: 0x162 (clase 8, en la mano)', dist=9, p0=T('+up'), p1=[]),
 dict(G('cooler', '69'), n='Cooler: 0x1A0 (clase 3, el rayo que barre)', dist=150, p0=T('+up'), p1=[]),
 dict(G('tapion', '77'), n='Tapion: 0x18C (clase 5, cinco tajos)', dist=100, p0=T('+up'), p1=[]),
]
