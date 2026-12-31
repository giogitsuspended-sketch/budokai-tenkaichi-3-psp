# Fase 2: decisiones tomadas durante la construcción

Las tomó Claude mientras ejecutaba el plan, salvo las que dicen que son del dueño. Es el diario de la fase, tal como se anotó.
El 2026-12-23 el dueño decidió no hacer las últimas pruebas en consola (dormirla mientras guarda y abrir tras apagarla) y seguir con los demás menús.

## Tarea 1: datos

- Decisión: los botones de la pantalla de controles están en la subsección **21** de 0x1C6 (entradas 2 y 3), no en la 24, que son las fotos
  de los tipos de cámara. Se comprobó mirando las hojas. El plan se equivocaba; no cambia nada más.
- Decisión: 0x1DA sección 1 (aviso de que falta el mando DUALSHOCK) se exporta, como pide el plan, pero no la usa ninguna pantalla portada.
- Decisión: cuando el original parte «memory card (PS2)» entre dos líneas, «Memory Stick» va entero en una. El mensaje 2, «slot 1 and slot 2»,
  queda en «Memory Stick» a secas; ningún flujo lo usa. Cambian 31 de los 66 mensajes.
- Decisión: `voces.bin` lleva solo las 20 líneas que nombra `Option_Input`; las demás son del mando de Wii.
- Decisión: el icono de la partida es el logotipo del título sobre sus nubes, hecho con las texturas del propio juego.

## Tarea 2: capa de tarjeta y guardado en el PC

- Decisión: `respaldo.c` (validar una partida, escribir y leer la copia) va aparte y lo usan las dos versiones del guardado, para que la recuperación
  de la tarea 3 quede probada en el PC.
- Decisión: la validez se comprueba con una suma estricta (las dos palabras), además de la del original con su defecto. Una partida que la del
  original daría por buena con una sola palabra mal se recupera de la copia.
- Decisión: la tarjeta que vuelve después de faltar da un -1 una sola vez, como libmc; de eso dependen el aviso del arranque y «ha cambiado».
- Decisión: una partida dañada acaba con `MCCARD_F_DIFF`, que lleva al mensaje 0x1E («data may be corrupt»), y no a un error de lectura.

## Tarea 3: guardado con la utilidad de la PSP

- Hallazgo: `voces.bin` pasó a 162 voces y `sonido.c` admitía 160: las rechazaba todas. Ahora admite 256. Lo vieron `prueba_logica` y `prueba_retorno`.
- Decisión: que exista la carpeta de la partida es lo que cuenta como «hay partida». Si está la carpeta pero falta o está mal el archivo, es una
  partida dañada y se mira la copia; si quien juega la borra desde la consola, la carpeta desaparece y la copia no se mira.
- Decisión: mirar si existe, leer el icono y leer o escribir la copia va en un hilo aparte: la imagen no se para.
- Decisión: además de repetir la operación al despertar, se pide a la consola que no se duerma a medias (`scePowerLock`).
- Decisión: de lo libre se descuentan 195 KB, porque en la PSP la primera partida ocupa unos 256 KB (bloques de 32 KB) y el juego solo exige 61.
  El texto sigue diciendo 61 KB.
- Decisión: HOME espera a que acabe la partida que se esté guardando (como mucho 20 s).
- Decisión: la prueba usa su propia partida, `BT3MENU9999`, para no pisar nunca la del menú, `BT3MENU0000`; y ocupa memoria hasta dejar libre lo
  mismo que el menú.
- Las líneas del registro que pide la tarea 7 (qué, resultado, ms, memoria mínima) ya están: se escriben al dejar cada pantalla y al salir.
- PPSSPP: 23 comprobaciones, 0 fallos la primera vez; la segunda, abajo. **Falta la PSP real.**

## Tarea 4: flujo de guardado, arranque y título

- Hallazgo: en el disco USA ningún objeto tiene la marca «inicial» (bit 1 de sus marcas en el archivo 4). Una partida nueva empieza sin objetos,
  igual que en la PS2. La prueba se lo pone a dos objetos en memoria para comprobar que la tabla se lee.
- Decisión: si la partida que ya existe se llena al escribir encima, sale el mensaje 0x12 («Save failed»): el flujo del original solo da los de
  tarjeta llena (0x1F y 7) al crear una nueva. En los dos casos la anterior queda intacta.
- `prueba_logica` y `prueba_retorno` quitan el primer arranque; los flujos de verdad se prueban en `prueba_flujo` (10 pruebas).
- Aviso: las preguntas empiezan en «No», como en el original.

## Tarea 5: pantalla de opciones

- Hallazgo: la lista de «BGM Test» del original enseña **20** canciones, no 25: `Option_Init` descuenta cinco. Se exportan las 25, como pide el plan,
  y la pantalla queda como la del original. Las otras cinco no las usa nada de lo portado.
- Decisión: el efecto de cancelar es el 2 (el mismo de △). En «2P» suena al pulsar izquierda o derecha en el selector.
- Decisión: también se atenúa la fila cuando la página se va, y no solo en la suya: si no, parpadearía al salir.
- Defecto del original que se conserva: cada pregunta de restaurar («Default») deja 6 KB sin liberar hasta cerrar el programa. Harían falta más de
  mil para notarlo.
- Defecto del original que se conserva: restaurar los controles cambia `keyEdit`, no `key`, que es lo que lee el combate. `key` vuelve a los valores
  de fábrica al pasar por Normal / Custom.
- Las 12 pruebas pasan. Detectaron por sí solas la falta de `Bgm_Stop`.

## Tarea 6: disposición, fidelidad y velocidad

- Decisión: **Dende va a la izquierda** y quien va a la derecha es Piccolo. El plan decía «Dende a la derecha», pero en el original está a la
  izquierda y la ventana de los mensajes tiene ahí el hueco para él.
- Decisión: las placas de las opciones van a la izquierda y se estiran hasta el borde derecho (`ANC_BANDA`), igual que en el original lo tocan.
  La lista de canciones, lo mismo. Las ventanas de elección, al centro (`ANC_MEDIO`), y lo que el original aparca fuera sigue fuera.
- Hallazgo: la ventana de los mensajes tiene los adornos en el lado contrario que en el menú principal: se estiraban. Corregido.
- Hallazgo: con cuatro brazos iguales, en 480 × 272 no se distinguía qué dirección de la cruceta era: la encendida es ahora una flecha.
- Hallazgo: las opciones gastaban en PPSSPP más del doble de CPU que el menú principal (que en la consola ya usa 11,9 de 16,6 ms). Causas: los
  textos con contorno (hasta 1 536 letras por cuadro) y los saltos de la película a una etiqueta. Ahora un texto que no cambia se repite sin
  recolocarlo, y buscar la etiqueta y leer los números es más corto. En PPSSPP, µs: opciones, media 4 476 → 2 901, peor 10 785 → 7 097;
  menú principal, media 2 747 → 1 697. Con la proporción de la fase 1 (la consola tarda unas 2,7 veces más), lo normal queda en unos 8 ms y
  quedan dos momentos sueltos, al entrar y salir de los controles, que rozan los 19. **Falta medirlo en la PSP real.**
- Memoria: el punto más alto son las opciones, con 10 712 KB libres de los 16 384 del heap (usa 5,5 MB). Los textos guardados ocupan 192 KB fuera.
- Secuencia completa en PPSSPP: primer arranque, New Game con guardado, cerrar, abrir (carga), Continue, mono, volumen 7 y Custom con dos
  botones cambiados, guardar al salir, y la copia lleva los cambios. La reapertura final se comprueba en la tarea 7.

## Tarea 7: prueba en consola y cierre

- El dueño pidió la ventana de PPSSPP a 480 × 272 y arriba a la derecha: `probar_ppsspp.ps1` la coloca siempre así.
- Reapertura comprobada en PPSSPP: la partida vuelve con el volumen y los botones cambiados.
- Hallazgo al reabrir: la marca del volumen guardado salía fuera de su número con cualquier volumen que no fuera 9. Corregido, con prueba.
- Falta: las dos pruebas en la PSP real (guardado y fase 2) y la opinión sobre las capturas.
- **PSP real, primera pasada (38b4d92).** Guardado: superado (tres veces, todo PASS, 5 484 KB libres). Menú: una sola sesión, con partida nueva,
  opciones y guardado al salir; no se llegó a reabrir ni a dormir la consola. Medidas en `ESTADO.md`.
- Hallazgo en la consola: el sitio libre de la tarjeta (32 GB) tarda 1,7 s la primera vez y paraba la imagen. Ahora se mide en el hilo de la
  tarjeta, y solo cuando no hay partida, que es cuando el juego lo mira.
- Hallazgo: los picos de las opciones eran los saltos de la película a una etiqueta, que repiten hasta 372 cuadros. Se apuntan los movimientos y se
  descifra solo el último de cada capa. Un primer intento no se aplicaba a las opciones (límite de 128 capas) y su prueba no lo veía; ahora
  la prueba comprueba también que se use. En PPSSPP el peor cuadro pasa de 7 200 a 5 800 µs.
- Hallazgo del repaso final: un fallo de la tarjeta al buscar la partida se tomaba por «no hay partida». Ahora se insiste, y si sigue, es como si
  no hubiera tarjeta.
- Aplazado: una operación de archivos (no de la utilidad) que no acabe nunca no tiene el límite de 15 s; se confía en que `sceIo` devuelva un error.
- **PSP real, segunda pasada (ccae8df).** Una sesión: cargó la partida al abrir, recorrió las opciones con cuatro canciones o más y salió con HOME. Cero
  cuadros perdidos. En el registro no hay ningún guardado ni ningún despertar: siguen sin probar dormirla mientras guarda y abrir tras apagarla.
- El dueño no ha pedido cambios en las capturas de la tarea 6, que se le enseñaron dos veces.
