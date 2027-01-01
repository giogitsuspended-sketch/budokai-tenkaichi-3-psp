# la ceguera de la Llamarada Solar: el contador +0xFF8 puesto a mano en el jugador (0) o el rival (1), para ver la capa de EftBlind_DrawOverlay
B = dict(dist=60, max=200)
PRUEBAS = [dict(B, n='ciego 0, %d' % v, p0=[(20, 60, 'S')], poke=[(0, 0xFF8, 'i', v)]) for v in (90, 60, 50, 42, 36)] + [
 dict(B, n='ciego 1, 90', p0=[], poke=[(1, 0xFF8, 'i', 90)])]
