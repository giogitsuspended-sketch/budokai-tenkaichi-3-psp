# Transformación: parón y corte de sonido (para el equipo que lleva el punto 4)

Escrito por Claude para mofazz el 24-12-2026. **No está puesto en la compilación**: se entrega aparte porque el punto lo lleva otra persona.

## Medido (Goku (Mid) a SSJ, PPSSPP, 32 MB)
- El cambio de forma para el juego 240 ms: 174 son convertir el modelo (tiras, 16 bits, sombra, orden de texturas), 23 las
  técnicas, 17 las animaciones y 10 la lista de ataques del menú.
- En tiempo emulado el sonido no se corta: volcado a audio.raw, sin huecos en toda la transformación.
- El hilo de audio (sonido/mezclador.rs) lee la música de la tarjeta él mismo, 16 KB cada vez, con un solo bloque de margen (23 ms). Si la
  tarjeta está ocupada con las lecturas de la forma, se queda sin datos. No comprobado en una PSP real.

## Medido en la PSP de mofazz y en la PS2 (24 y 25-12)
- PSP-3000: leer la forma, 7 s; con el escenario quitado para hacerle sitio, 8,3 s. El cuadro más largo, 975 ms: es el corte que se ve y se oye.
- PS2 (Claude Code, grabaciones): el luchador no se dibuja durante el cambio de modelo, 1,4 s Vegeta y 1,0 s Cell. La PS2 también esconde su lectura ahí.
- Con 64 MB (opción nueva del menú) quedan unos 32 MB libres en la pelea: cabe leer la forma siguiente antes de que se pida.

## El parche (transformacion_sin_paron.patch, sobre el commit 80c4bd6, DBZ BT3 64)
Convierte el modelo en el hilo del lector mientras dura el bucle de la animación, en la arena del partner. Baja de 240 a 75 ms en
PPSSPP. Probado solo con esa transformación; faltan el rival, el relevo de equipo y una PSP real. El hilo necesita 0xD000 de pila: con
0x8000 pisaba la del hilo de audio.

## Lo que queda por hacer
- Leer la música en otro hilo, con más búfer.
- Repartir en varios cuadros las técnicas y la lista de ataques.

## Desde la última vez
Puesto al día sobre la DBZ BT3 64: se aplica limpio y compila. **No se ha vuelto a medir** con los cambios de `graficos/modelo.rs` (el bloque aparte de la Pilaf Machine).
