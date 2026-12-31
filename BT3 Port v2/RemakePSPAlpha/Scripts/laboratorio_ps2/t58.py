# t58: fin por tiempo. Goku (Early) (lado 0, vida máxima 40000) contra Kid Gohan (lado 1, vida máxima 30000), escenario 0.
# base_tiempo.p2s: el combate de base_lejos dejado correr con el stub callado hasta que el reloj marca 7 s (los dos en
# 0xB y flags 0x28). El reloj (segundos) está en chr + 0x752C, + 0x7530 y + 0x9E74, pero son copias: el juego las
# rehace cada cuadro (escribirlas no cambia nada). Nadie pulsa nada; 700 actualizaciones.
B = dict(modo='agresivo', seg=45, fotos=['--graphics=software', '--screenshot-at', ','.join('%d:%d.png' % (k, k) for k in range(28, 70, 3))], extra='asalto = si\ntiempo = 5\nqueda = 7\ncarteles = si\n', base='base_tiempo.p2s', dist=60, rumbo=160, max=700, p0=[], p1=[(1, 2, '')])
PRUEBAS = [
 dict(B, n='tiempo: gana Goku por vida (Gohan 10000)', gauge=[(1, 0x0, 10000)]),
 dict(B, n='tiempo: gana Gohan por vida (Goku 10000)', gauge=[(0, 0x0, 10000)]),
 dict(B, n='tiempo: empate, los dos con 20000', gauge=[(0, 0x0, 20000), (1, 0x0, 20000)]),
 dict(B, n='tiempo: los dos con la vida llena (40000 y 30000)'),
 dict(B, n='tiempo: Goku 30000 y Gohan 30000 (Gohan lleno)', gauge=[(0, 0x0, 30000)]),
 dict(B, n='tiempo: Goku 30000 (75 %) y Gohan 22500 (75 %)', gauge=[(0, 0x0, 30000), (1, 0x0, 22500)]),
]
