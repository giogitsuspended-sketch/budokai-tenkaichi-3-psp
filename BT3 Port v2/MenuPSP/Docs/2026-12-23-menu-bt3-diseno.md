# Menú completo de BT3 en PSP: diseño

Fecha: 2026-12-23. Estado: aprobado por el dueño del proyecto el 2026-12-23.

Marcas: **[Dueño]** = lo decidió él. **[Propuesta]** = decisión del autor del documento, corregible.
Todo lo demás son hechos comprobados en el código o en los archivos del juego.

## 1. Intención

**[Dueño]** Portar a PSP el menú completo de *Budokai Tenkaichi 3* de PS2 (USA, SLUS-21678). Es un subproyecto paralelo:
se desarrolla en una carpeta aparte, sin tocar el proyecto en marcha (`RemakePSPAlpha`), y se incorpora a una versión
futura.

**[Propuesta]** El motivo, según lo entendemos: que el port deje de arrancar en un menú de pruebas y se juegue como el
BT3 completo, sin frenar el trabajo en el combate.

## 2. Objetivos

1. Todas las pantallas del menú original con su comportamiento: navegación, animaciones, sonidos, voces, textos,
   desbloqueos y reglas de cada modo.
2. Presentación «recolocada» a 480 × 272 (sección 6).
3. Guardar y cargar partida en la Memory Stick.
4. Entregar al combate la configuración exacta de cada pelea y procesar su resultado como el original.
5. Funcionar en una PSP real (2000/3000), no solo en PPSSPP.

### Fuera de alcance

- Cambiar `RemakePSPAlpha`. La incorporación es un trabajo posterior con su propio diseño.
- Que el combate soporte lo que hoy no soporta (guiones de historia, equipos, límites de tiempo...). El menú entrega la
  configuración completa; el combate la irá aprovechando.
- El menú de pausa y el HUD, que pertenecen al combate.
- PSP-1000 (32 MB de RAM), juego en red y contenido nuevo que no esté en el original.

### Sería un fracaso si...

- los menús se vieran deformados, o a tirones en la PSP real;
- la lógica fuera una imitación aproximada en vez de la del juego;
- el menú restara memoria o rendimiento al combate;
- hubiera que rehacerlo para incorporarlo.

## 3. Enfoques considerados

| Enfoque | A favor | En contra |
|---|---|---|
| **1. Código C original en un programa aparte** (elegido por el dueño) | Lógica idéntica. No gasta memoria en la pelea. Independiente del proyecto en marcha | Recarga al entrar y salir de la pelea. C además de Rust. El cambio de programa hay que probarlo en la PSP real |
| 2. Reescribirlo en Rust dentro del port | Un programa y un lenguaje | Unas 46 000 líneas que traducir y volver a comprobar. Memoria compartida con el combate |
| 3. Código C original dentro del port | Lógica idéntica, sin cambio de programa | C (EABI) y Rust (o32) usan convenciones de llamada distintas. ~0,5 MB de código ocupados en la pelea |

Se eligió el 1 porque conserva la lógica probada y concentra el trabajo en dibujo, sonido, archivos y guardado. Si el
cambio de programa falla en la PSP real, se pasa al 3 conservando el menú hecho.

## 4. De qué se parte

Rutas relativas a `BT3 PSP/`. `REPO` = `BT3_2026-11-30/repo`.

- **Código del menú:** `REPO/src/menu/` (~46 000 líneas; 728 de 737 funciones en C, las 9 restantes en ensamblador con
  versión C de trabajo; ver `REPO/docs/open_questions.md`). Documentado en `REPO/docs/systems/menu_overlay.md`.
- **Código de apoyo:** `REPO/src/battle/view_*.c` (ventanas, cajas de texto, rejillas, visor de personajes, escena del
  dragón), `REPO/src/sys/late_a*.c` (deseos de Shenron), `mcflow_a.c` (flujo de tarjeta de memoria), `save.c`,
  `sprite.c`, `movie.c`. Documentado en `menu_support.md`, `save_data.md` y `graphics.md`.
- **Reproductor de animaciones:** los menús son clips parecidos a Flash (formato `FOD`): listas de etiquetas con
  matrices, color, textura y nombre de clip. Código en `REPO/src/sys/gfxm_c.c` y `gfxm_d.c`.
- **Port anterior para PSP:** `REPO/port/psp/`. Compila este mismo código con pspdev y ya mostraba los menús, estirados y
  sin vídeos. Imita la memoria gráfica de la PS2. Medido en PSP-3000 en su paso 3i: ~23 ms por cuadro de menú, de ellos
  1,5 ms de lógica y 8-9 ms de subidas de texturas (182 por cuadro). Se midió a 365 MHz; a 333 MHz sería más lento.
- **Datos:** `PZS3US1.AFS` original (`Source/respaldos/PZS3US1.AFS.original`), entradas 448 a 476 contando desde 0 (ids 0x1C1 a 0x1DD), de hasta 8,4 MB cada
  una, en su mayoría comprimidas (BPE). Además, archivos sueltos que el menú pide por id (entrada = id − 1): retratos
  `0x2F9 + personaje`, imágenes de escenario `0x39D + escenario`, fichas `0x3C0`, pantallas de carga `0x3C1 + tipo`,
  torneos desde `0x3C4` y `0x3C9`, fondos de resultado de historia desde `0x3FE`, imágenes de entrenamiento desde `0x402`,
  banco de sonido `0x14C` y archivos comunes 2 a 5. La lista completa se saca buscando todas las cargas de archivo del
  código, antes de escribir el exportador. Voces y música en `PZS3US2.AFS`. Vídeos de apertura y final en `.PSS` (MPEG-2) con
  sonido `.ADX`.
- **Referencia visual:** PCSX2 con el juego original y cuatro partidas guardadas (`Documents/PCSX2/sstates`).

## 5. Arquitectura

**[Propuesta]** Carpeta `MenuPSP/`, con la misma organización que `RemakePSPAlpha`:

| Carpeta | Contenido |
|---|---|
| `Logic/juego/` | Copia del código original que usa el menú, con los cambios mínimos y marcados |
| `Logic/psp/` | Capa nueva para PSP: dibujo, sonido, archivos, mando, guardado, traspaso |
| `Scripts/` | Exportadores de datos y pruebas |
| `BT3Assets/` | Datos extraídos del juego. **Nunca se comparte** (regla del proyecto) |
| `Docs/` | Este documento, plan, cambios y estado de cada pantalla |

`MenuPSP/` tendrá su propio repositorio git local, con `BT3Assets/` y las compilaciones excluidas. Se compila en WSL con
pspdev.

### Piezas y fronteras

1. **Lógica del juego.** No llama a nada de la PSP. Llama a las mismas funciones que en la PS2 (`Flash_*`, `TextBox_*`,
   `Sprite_*`, `Snd_*`, `Voice_*`, `Bgm_*`, `File_*`, `Pad_*`, `McFlow_*`). Los tamaños de sus estructuras se conservan.
2. **Dibujo.** Sustituye la salida de esas funciones por listas nativas del GE. **No se imita la memoria gráfica de la
   PS2:** las texturas se exportan antes en formato PSP (4 u 8 bits con paleta) y se dibujan directamente. Aquí se aplica
   la recolocación.
3. **Datos.** Un exportador convierte las entradas 448-476 y los archivos sueltos de la sección 4 en archivos por pantalla, de modo que cada una cargue solo lo
   suyo. Los datos que lee la lógica (tablas, textos, clips) conservan su formato.
4. **Sonido.** Efectos, voces y música leídos de la Memory Stick en un hilo propio.
5. **Guardado.** Conserva el bloque de 0x4000 bytes del original. Sustituye la tarjeta de memoria por la utilidad de
   guardado de la PSP, dentro del mismo flujo de pantallas.
6. **Traspaso al combate** (sección 7).

### 3D dentro del menú

Dos pantallas muestran modelos: la enciclopedia de personajes y los deseos del dragón. **[Propuesta]** Usan los modelos
que ya exporta `RemakePSPAlpha` cuando existan y un dibujo 3D sencillo propio, sin efectos de combate. Van en una fase
tardía; hasta entonces la pantalla funciona sin el modelo.

### Vídeos

**[Propuesta]** Apertura y final se convierten una vez, en el PC, a un formato que la PSP decodifique por hardware. Van en
la última fase; hasta entonces se saltan, como al pulsar START.

## 6. Presentación

**[Dueño]** Recolocado: el fondo llena la pantalla; textos, retratos y botones conservan su proporción, repartidos hacia
los bordes.

- El original dibuja en 512 × 448 que se ven en 4:3. La escala es la del HUD actual: vertical 272/448 = 0,607; horizontal
  0,607 × 1,1667 = 0,708. Todo el cuadro original ocupa 363 × 272 y sobran 117 píxeles de ancho.
- Cada clip de primer nivel de una pantalla tiene un **anclaje**: `izquierda`, `centro`, `derecha`, `llenar` (escala
  uniforme y recorte arriba y abajo) o `repetir` (franjas y tramas que se prolongan). Los hijos heredan el del padre.
- Los anclajes son una tabla por pantalla, por nombre de clip, fuera de la lógica. Lo que no esté en la tabla va al centro.
- Listas, rejillas y cursores comparten el anclaje de su contenedor, para que nada se desalinee.
- Las animaciones que entran desde fuera de la pantalla empiezan fuera de los 480 píxeles.

Ejemplo del menú principal (orientativo; la disposición final se decide con capturas):

```
+----------------------------------------------------------+
| [título del modo]                      (bolas de dragón) |
|                                                          |
|  (guía)              anillo de                 (guía)    |
|                      opciones                            |
| [texto de ayuda: caja anclada abajo, ancho prolongado]   |
+----------------------------------------------------------+
```

**[Propuesta]** Controles: cruceta y stick izquierdo para moverse; los mismos botones de confirmar y cancelar que el
original. El menú solo usa confirmar, cancelar, START y direcciones, salvo excepciones que se tratarán en su pantalla.

**[Dueño]** Pantalla de controles adaptada: mismo aspecto que la original, pero muestra y reasigna los botones de la PSP,
partiendo del reparto actual del combate (`RemakePSPAlpha/Docs/controles_psp.md`). La asignación se guarda en la partida y
el combate la leerá al incorporarse.

**[Propuesta]** Un solo mando: las opciones que exigen un segundo jugador humano se ven pero no se pueden elegir.

**[Propuesta]** Textos y voces del disco USA (inglés, con voces en japonés seleccionables como en el original). Los textos
se cargan de archivos separados, para poder añadir español después sin tocar el código.

### Pantallas que cambian respecto al original

- **[Dueño] Repeticiones** (Data Center): la pantalla se porta y se ve, pero desactivada. El traspaso reserva el bloque de
  la grabación; se activa cuando el combate sepa grabar y repetir una pelea.
- **[Dueño] Disc Fusion:** siempre abierto, como si los discos anteriores ya estuvieran reconocidos. Se saltan los
  diálogos de cambio de disco.

## 7. Traspaso entre menú y combate

1. El menú termina de preparar la pelea como el original (`BattleSetup_Finish`).
2. Escribe un archivo de traspaso y lanza el EBOOT del combate con `LoadExec`.
3. El combate lee la configuración, juega, escribe el resultado y lanza el menú.
   Quien arranca muestra la pantalla de carga original (con su minijuego) mientras lee sus datos; quien se va termina en
   negro.
4. El menú restaura su estado y continúa donde lo haría el original (`Progress_Main` elige la pantalla de vuelta según el
   resultado).

Contenido, con número de versión y suma de comprobación:

| Bloque | Tamaño | Quién lo escribe |
|---|---|---|
| Configuración de la pelea (`BattleSetup`) | 0x5A8 | Menú |
| Cola de rivales (`BattleMemberPool`) | 0x1390 | Menú |
| Estado de la sesión (`gProgress`) | 0x7FC | Menú. El combate lo lee (dificultad, tipo de control) y lo devuelve: el guion de historia escribe ahí las recompensas |
| Partida en memoria (`SaveData`) | 0x4000 | Menú. El combate la lee (voces, botones, desbloqueos) y no la modifica |
| Estado del generador de números aleatorios | el del original | Ambos |
| Resultado (`BattleResult`, incluye el resumen de eventos) | 0x48 | Combate |
| Eventos de la pelea (`BattleEvents`) | 0x70 | Combate |
| Repetición (`BtlReplay`), opcional y ausente por ahora | 0x1ABA8 | Reservado: ambos |

Los punteros se escriben a cero. Un archivo ausente, dañado o de otra versión hace que el menú arranque en el título, sin
bloquearse.

**Mientras sea un proyecto paralelo**, un **simulador de combate** ocupa el lugar del combate: otro EBOOT mínimo que
muestra la configuración recibida y permite elegir victoria, derrota, empate o abandono, y los eventos y recompensas
que cada modo consulta. Usa el mismo archivo, así que el contrato queda probado antes de incorporar el combate real.

## 8. Fases

**[Propuesta]** Cada fase termina con algo que se puede probar en la PSP.

| Fase | Contenido | Se da por hecha cuando |
|---|---|---|
| 0 | Prueba del cambio de programa: dos EBOOT mínimos que se lanzan entre sí y se pasan un archivo | 20 idas y vueltas seguidas en la PSP real, con un máximo de 3 s en negro en cada cambio. Si falla, se pasa al enfoque 3 antes de seguir |
| 1 | Exportador, reproductor de clips, texto, sonido, mando. Título y menú principal | Las dos pantallas completas a 60 FPS en la PSP real |
| 2 | Opciones y guardado | La partida se guarda, se carga y sobrevive a un reinicio |
| 3 | Duelo: selección de personaje, equipo, escenario y música. Simulador de combate | Se completa el ciclo menú, pelea simulada, menú |
| 4 | Historia y entrenamiento | Se recorre una saga y las lecciones con resultados simulados |
| 5 | Ultimate Battle: misiones, supervivencia, simulación, clasificaciones y Disc Fusion (siempre abierto) | Cada submodo se completa y guarda su avance |
| 6 | Torneos | Se juega un torneo entero con resultados simulados |
| 7 | Evolution Z y Data Center | Tienda, objetos, personajes personalizados y contraseñas funcionan; repeticiones visible y desactivada |
| 8 | Enciclopedia y Shenron, con sus modelos 3D | Se ven los modelos y se concede un deseo |
| 9 | Vídeos y repaso final contra PCSX2 | Todas las pantallas revisadas en la lista de `Docs/` |

Tras la fase 1, las pantallas de fases distintas tocan archivos distintos y pueden repartirse entre subagentes. La capa
de PSP la cambia uno solo a la vez.

## 9. Límites técnicos

- **Velocidad:** la del original en cada pantalla: 60 FPS donde cierra el cuadro con `Gfx_EndFrame(1)` y 30 donde usa
  `Gfx_EndFrame(2)`. La lógica avanza por tiempo de juego, sin acelerarse ni frenarse si se pierde un cuadro. La regla de
  1000 µs de CPU es del combate; aquí el tope es que CPU y GE quepan cada uno en el cuadro.
  - **[Propuesta] cambio de las fases 0 y 1:** la lógica avanza un paso por cada cuadro mostrado, así que un cuadro perdido sí frena
    el menú. Motivo: en la PSP real estas dos pantallas pierden 0 cuadros.
- **Memoria:** **[Propuesta]** PSP-2000/3000; el combate aún tiene sin confirmar si su mínimo es la PSP-1000. El menú no convive con el combate, así que dispone de toda la memoria de usuario. Cada
  pantalla carga su parte y la libera al salir; ninguna carga entera una entrada de 8 MB.
- **PSP real frente a PPSSPP:** desactivar las excepciones de coma flotante al arrancar cada hilo, no poner búferes grandes
  en la pila y vaciar la caché antes de que el GE lea. Los tres fallos ya ocurrieron en `RemakePSPAlpha` o son propios de
  la consola, y PPSSPP no los muestra.
- **Lógica fiel:** cada cambio al código original va marcado y explicado. Los defectos del original se conservan salvo que
  cuelguen la consola.
- **Licencias:** el código de los ports de `REPO/port/` está bajo AGPL-3.0 o MIT según su origen. Si se reutiliza algo, se
  conserva su aviso y se anota de dónde sale. No se reutiliza `REPO/port/psp/exc/` (licencia PS2RC, con condiciones
  propias) ni el medidor de `sandstone_prof` (MIT con restricción añadida).

## 10. Errores

- Archivo de datos ausente: mensaje con el nombre del archivo y vuelta al menú principal; en el título, mensaje fijo.
  - **[Propuesta] cambio de las fases 0 y 1:** la falta de un archivo siempre acaba el programa, con el mensaje. Motivo: el título y
    el menú principal no tienen a dónde volver. Se revisa antes de la fase 3, cuando haya pantallas que sí.
- Memory Stick llena o guardado dañado: los mensajes del flujo original de tarjeta de memoria.
- Sin memoria: registro con la pantalla y el tamaño pedido, y mensaje. Nunca un bloqueo silencioso.
- Un `registro.txt` junto al EBOOT anota arranque, cambios de pantalla y errores.

## 11. Pruebas

1. **Lógica en el PC:** el mismo código compilado para PC, sin dibujo, recibe secuencias de botones y se comprueban modo,
   cursor, partida y configuración de pelea resultantes.
2. **Contra el original:** las mismas secuencias en PCSX2, comparando los campos de memoria equivalentes y capturas.
3. **PPSSPP:** recorrido automático por todas las pantallas con capturas, para detectar cuelgues y fugas de memoria.
4. **PSP real:** al cerrar cada fase, con una guía corta para el dueño. Ninguna fase se da por terminada solo con PPSSPP.

## 12. Queda a criterio de quien lo construya

Formato exacto de los archivos exportados, organización interna de la capa de PSP, manera de agrupar los dibujos en el GE,
decodificación del sonido, herramienta de conversión de vídeo y orden de las pantallas dentro de cada fase.
