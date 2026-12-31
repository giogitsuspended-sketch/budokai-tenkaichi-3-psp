# Pruebas del port en PPSSPP sin pantalla (28-12-2026, escrito por Claude)

Con esto se ha comprobado la actualización 2. No lleva datos del juego. Es material de laboratorio: las rutas (`~/juego`, `~/menu`, `~/hl`, `~/e`,
`mnt/ppsspp_lab`) son las del nuestro y hay que cambiarlas.

- `ppsspp_guion.patch`: parche sobre PPSSPP (commit e49c0bd). `PPSSPPHeadless --guion=archivo` lee órdenes de un texto: `pulsa x 6`, `espera 60`,
  `hasta 90 registro.txt repeticion:` (hasta que salga ese texto en el archivo), `foto a.png`, `carga`/`guarda` un estado, `copia`, `vacia`,
  `dibuja 0|1` (sin dibujar va unas ocho veces más deprisa que la consola). La opción de ad hoc sirve para dos emuladores a la vez.
- `corre.sh`, `pon.sh`, `nav.py`: recorrer el menú de verdad y hacer una foto tras cada tecla.
- `rep.py`, `repv.py`, `r30.sh`: grabar un duelo por el menú, verlo repetido y verlo a 30 FPS. En el registro tiene que salir «igual».
- `cpur.py`, `parado.py`: la CPU sola contra el jugador quieto y el reparto de su tiempo. `tumb.py`, `rompe.py`, `iaver.py`: qué decide y por qué.
- `lote.py`: muchas pruebas de una pelea ya cargada. `choco3.py`, `choco9.py`, `buu9.py` (Chocolate Beam), `sube.py` y `flota.py` (escenarios que flotan).
- `tec.py`, `cmpid.py`, `kbt.py`: técnicas y ki blasts, con fotos de la versión nueva y de la anterior.
