# Porcentaje de elementos portados

Port de *Dragon Ball Z: Budokai Tenkaichi 3* (PS2, EE. UU., SLUS-21678) a PSP: *Dragon Ball Z: Budokai Tenkaichi 3 Definitive*. Estado a 29-12-2026.

Compara lo que las guías en línea dicen que tiene el juego de PS2 con lo que hay en el código y en los datos del port.

## Resultado

<!-- resumen -->

**Portado: 96 %** (105 elementos hechos, 9 a medias y 0 sin hacer)

| Apartado | Portado | Sí | Parte | No | Peso |
|---|---|---|---|---|---|
| Peleas de cada modo | **95 %** | 18 | 2 | 0 | 25 |
| Mecánicas de combate | **98 %** | 30 | 1 | 0 | 20 |
| Personajes | **92 %** | 5 | 1 | 0 | 12 |
| Escenarios | **100 %** | 7 | 0 | 0 | 8 |
| Menús y pantallas | **100 %** | 15 | 0 | 0 | 12 |
| Efectos | **100 %** | 12 | 0 | 0 | 8 |
| HUD y presentación | **100 %** | 9 | 0 | 0 | 4 |
| Sonido | **100 %** | 5 | 0 | 0 | 5 |
| Progreso y desbloqueos | **72 %** | 4 | 5 | 0 | 6 |

<!-- /resumen -->

**Lo que mide:** si el elemento está hecho y funciona en PPSSPP. No mide si va bien en una PSP real: lo añadido desde el 24-12-2026 casi no se ha probado en la consola.

**Lo que más pesa en lo que falta:** probarlo en la consola. Casi todo se abre ya por el menú, pero lo añadido desde el 24-12-2026 solo se ha visto en PPSSPP.

## Revisión del 29-12-2026

Escrita por Claude, después de unir la actualización 2. Se ha contrastado cada fila que cambió con el código y los datos de V2, y las cantidades (161 formas, 698 modelos, 97 fichas, 35 escenarios, 48 peleas) con los archivos del juego.

- **Bajan de «Sí» a «Parte» dos filas**: técnicas y premios de la historia. El motivo está en cada una. La de objetos Z también bajó, y volvió a «Sí» ese mismo día al portar las cuatro habilidades que faltaban.
- **Vistos en PPSSPP en esta versión unida**: la primera pelea de la historia hasta el «Fight!», la demostración del título, la sala de «1P VS 2P» sin conectar y la elección de equipos.
- **No vistos en esta versión**: los demás modos nuevos. El código está y se usa, pero que se jueguen y vuelvan con su resultado lo dice el colaborador, de antes de la unión.

**Después, el mismo día:** unida la actualización 3 y hechas las diez correcciones que faltaban en el código (`CAMBIOS.md`). Lo que sigue en «Parte» es casi todo por comprobar, no por hacer.

## Cómo se calcula

- «Sí» vale 1, «Parte» vale 0,5 y «No» vale 0. «No aplica» no cuenta.
- El porcentaje de un apartado es la media de sus filas. El total es la media de los apartados según su peso.
- Los pesos y el tamaño de cada fila son una estimación: sirven para ver qué falta, no como medida exacta.
- Al terminar algo, cambia su columna «Estado» y ejecuta `python3 recalcular_porcentaje.py` en esta carpeta. El resumen se rehace solo.

## Peleas de cada modo

Peso: 25

Qué modos abren una pelea de verdad y devuelven su resultado al menú, vistos en PPSSPP. «Sí» no quiere decir que se hayan jugado enteros: lo que se ha visto va en el detalle.

| Elemento | Fuente | Estado | Detalle |
|---|---|---|---|
| Dragon History: las 48 peleas | W, V, C | Sí | Vistas de principio a fin en PPSSPP con una versión que juega sola. Sin jugar a mano. Ver `Información Historia.md` |
| Duelo, 1 jugador contra la consola, uno contra uno | V, A | Sí | Con objetos Z, límite de tiempo, traje y nivel de la consola |
| Duelo por equipos | V | Sí | Dos contra dos por el menú; repeticiones con equipos también. Sin medir la memoria con cinco por lado en una PSP |
| Duelo por puntos (DP) | D | Sí | Abierto por el menú con dos por lado |
| Duelo, consola contra consola | D | Sí |  |
| Dos jugadores | V, W | Parte | Sala, nombres, selección y pelea por ad hoc, entre dos emuladores. Online, con código de sala, jugado entre una PSP-1000 y PPSSPP. Sin probar entre dos PSP. La pantalla partida no se hará: hay un solo mando |
| Mission 100: las 100 misiones | W, G, C | Sí | Una misión entera por el menú, con su rango y sus puntos. Las otras 99, sin jugar |
| Survival: hasta 50 rivales seguidos | W, G, C | Sí | 24 rivales seguidos y una partida perdida, con su récord |
| Sim Dragon: 7 combates en 70 turnos | W, V | Sí | Hasta la primera pelea y su vuelta con la puntuación |
| Disc Fusion: clasificación de 100 puestos | V, W | Sí | Del puesto 100 al 99 |
| Disc Fusion: circuitos (5) | V, W | Sí | El de la Ginyu Force entero. Los otros cuatro, sin jugar |
| Torneo: World Tournament | C, G | Sí | Hasta la final |
| Torneo: World Tournament grande | C, G | Sí | Hasta la final |
| Torneo: Cell Games | C, G | Sí | Hasta la final |
| Torneo: Otherworld Tournament | C, G | Sí | Hasta la final |
| Torneo: Yamcha Game | C, G | Sí | Hasta la final |
| Entrenamiento libre | V | Sí |  |
| Entrenamiento: las 38 lecciones | D | Parte | Las explicaciones y la entrada a la práctica van. No se han hecho las 38 |
| Combate de demostración del título | D | Sí | Con el logotipo y «Press START button». Vista una de las nueve parejas |
| Repeticiones: grabar y ver | W, B | Sí | Ver, guardar y cargar. Una guardada solo vale con la compilación que la grabó |

## Mecánicas de combate

Peso: 20

La lista de guías es corta: casi todas las guías de técnicas bloquean la lectura automática. Se completa con `BT3_COMBAT_QA.md`, que compara el port con la PS2 pulsación a pulsación: 92 mecánicas iguales de 112, 4 iguales con otro azar, 7 con una diferencia medida, 0 fallos y 9 sin comparar.

| Elemento | Fuente | Estado | Detalle |
|---|---|---|---|
| Vuelo, salto, subir y bajar | A | Sí |  |
| Dash, Dragon Dash y dash alrededor del rival | A, B | Sí |  |
| Combo, golpes cargados y remates | W, A | Sí |  |
| Combos de seguimiento y Blast Combo | E | Sí |  |
| Agarres y lanzamientos | S, V | Sí |  |
| Vanishing Attack y desvanecerse detrás | A | Sí |  |
| Guardia, guardia alta y baja, Power Guard | E, A | Sí |  |
| Z-Counter | B, W, I | Sí |  |
| Sonic Sway y su contraataque | B, W | Sí |  |
| Desviar y devolver ki blasts | S | Sí |  |
| Absorber ki blasts y técnicas | D | Sí | Técnicas, comparadas; ki blasts, no |
| Ki blasts normales y cargados | A | Sí | También los de objeto, bomba y disco. Los discos, sin comparar con la PS2 |
| Carga de ki | A | Sí |  |
| Max Power | E | Sí |  |
| Z-Burst Dash | B, E | Sí |  |
| Blast 1 | E, W | Sí |  |
| Blast 2 | E, W | Sí | Los disparos en ráfaga se dispersan al azar. Sin portar el daño especial de dos técnicas: 0x268 y 0x2CD |
| Ultimate Blast | E | Sí |  |
| Choque de rayos | S | Sí |  |
| Choque de golpes | D | Sí |  |
| Transformaciones en mitad de la pelea | V, W | Sí |  |
| Mono gigante con luna o bola de luz | W, B, M | Sí |  |
| Fusiones en mitad de la pelea | D | Sí | Las siete; vistas cinco en el duelo |
| Cambio de luchador del equipo | V | Sí | En la historia y en los duelos por equipos |
| Gigantes: no se les agarra | B | Sí |  |
| Armadura y aturdimiento por personaje | D | Sí | La guía de armaduras de GameFAQs no se pudo leer |
| Objetos que se rompen | W, B | Sí | También con las técnicas que los atraviesan. Hecho el 29-12 |
| Agua: hundirse y nadar | D | Sí |  |
| Ring Out | D | Parte | Va, y desde el 29-12 el objeto roto ya no frena a mitad de paso. Falta volver a comparar las tres pruebas que no coincidían (t49/06 a 08) |
| Límite de tiempo y barra de vida | W | Sí |  |
| IA de la consola, 30 niveles | W | Sí | Más dos niveles que no son del juego: Hard y Extreme |
| Vibración del mando | D | No aplica | La PSP no vibra |

## Personajes

Peso: 12

Las guías dan 98 personajes y 161 contando sus formas. El port agrupa las mismas 161 formas en 97 fichas.

| Elemento | Fuente | Estado | Detalle |
|---|---|---|---|
| Las 161 formas jugables | E, N, B | Sí | 161 de 161: modelo, animaciones, parámetros y técnicas |
| Trajes alternativos y ropa rota | D | Sí | 698 modelos |
| Caras, boca y ojos | D | Sí |  |
| Presentación y poses de victoria y derrota | D | Sí | Sin comparar con la PS2 |
| Diálogos propios entre parejas | D | Sí | 2744 parejas |
| Todos los personajes comparados con la PS2 | D | Parte | Comparados unos 30. Los demás usan el mismo código con sus datos |

## Escenarios

Peso: 8

Las guías hablan de más de 30 o de 35, con variantes de día, tarde y noche.

| Elemento | Fuente | Estado | Detalle |
|---|---|---|---|
| Los 35 escenarios | B, M, H | Sí | 35 de 35, con choques y límites |
| Día, tarde y noche | W, B, M | Sí |  |
| Luna llena en los de noche | M | Sí | Seis escenarios |
| Objetos rompibles | W, B | Sí | En los 35 |
| Agua, lava y cascadas | D | Sí |  |
| Mallas animadas y palmeras | D | Sí | Las de los escenarios 4, 12, 17, 18 y 27, hechas el 29-12. La del 17 no se ha visto en pantalla |
| Tiempo: tormenta, humo, vapor, géiseres | D | Sí | Tormenta, humo y géiseres, hechos el 29-12. El vapor no lo enciende ningún escenario del juego. Sin comparar con la PS2 |

## Menús y pantallas

Peso: 12

El código es el del juego original, compilado para PSP. Aquí cuenta la pantalla; su pelea se cuenta arriba.

| Elemento | Fuente | Estado | Detalle |
|---|---|---|---|
| Arranque, título e intro | D | Sí |  |
| Menú principal | W | Sí |  |
| Dragon History: sagas, episodios y resultado | W, C | Sí |  |
| Ultimate Battle: sus cuatro apartados | W, V | Sí |  |
| Dragon World Tour: cuadro y horarios | V, C | Sí |  |
| Duel: personajes, equipos, escenario y reglas | V | Sí |  |
| Ultimate Training: lecciones | D | Sí | Con los botones de la PSP en los textos desde el 29-12 |
| Evolution Z: tienda, objetos y personalizar | W, G | Sí |  |
| Data Center: contraseñas y repeticiones | V, C | Sí |  |
| Character Reference | W | Sí | Con el visor de modelos en 3D |
| Options | A, V | Sí | Vibración, ajuste de pantalla y mando 2 no se aplican en la PSP |
| Deseos del dragón | C, G | Sí | Con el dragón en 3D, su resplandor, su desenfoque y su onda |
| Guardar y cargar | D | Sí | Con guardado automático |
| Pantallas de carga con juego | D | Sí |  |
| Vídeo final | D | Sí |  |
| Dragon Net Battle | W, B | No aplica | Es de la versión de Wii |

## Efectos

Peso: 8

Las guías no los tratan. La lista es la de `EFECTOS_PENDIENTES.md`, revisada contra el código de hoy: varias de sus faltas ya están hechas.

| Elemento | Fuente | Estado | Detalle |
|---|---|---|---|
| Auras, carga y transformación | D | Sí |  |
| Impactos, chispas, polvo y estelas | D | Sí |  |
| Técnicas: clases 0 a 9 | D | Sí | Las diez clases. El 29-12 se añadieron el modelo, los trazos, la estela del orbe y los sonidos de las técnicas de golpes. Sin comparar con la PS2 |
| Tipo de parte 15, «enlace» | D | Sí | Sin comparar con la PS2 |
| Ki blasts de disco, objeto y bomba | D | Sí | Los tiempos de Hercule, como en la PS2 |
| Salpicaduras y estela en el agua | D | Sí |  |
| Burbujas y rastro de técnicas en el agua | D | Sí | Sin comparar con la PS2 |
| Resplandor al absorber ki | D | Sí | Sin comparar con la PS2 |
| Impactos con el tamaño del personaje | D | Sí |  |
| Color del aura por objetos Z | D | Sí | Los once colores |
| Brillo y rayos de Super Saiyajin | D | Sí |  |
| Ondas de pantalla | D | Sí | También la del dragón |

## HUD y presentación

Peso: 4

| Elemento | Fuente | Estado | Detalle |
|---|---|---|---|
| Vida, ki, Blast y Max Power | W, E | Sí |  |
| Reloj | W | Sí | Con la cuenta de rivales y la marca de la bola de dragón |
| Avisos, combo y nombre de la técnica | D | Sí |  |
| Panel de equipo | V | Sí |  |
| Menú de pausa, resultado y lista de técnicas | A | Sí |  |
| Subtítulos de la historia | V | Sí | En inglés, como el disco de EE. UU.: el sitio del segundo idioma está vacío en las 48 peleas |
| Botón para pedir lo que sigue en la historia | E, B | Sí |  |
| Cámaras de combate, cortes y choques | D | Sí |  |
| Zoom de la cámara con SELECT | A | Sí | SELECT + izquierda o derecha, las tres distancias del juego |

## Sonido

Peso: 5

| Elemento | Fuente | Estado | Detalle |
|---|---|---|---|
| Música | V, C | Sí | Sin comprobar qué canciones se escuchan con cada desbloqueo |
| Voces de combate en inglés y japonés | V | Sí |  |
| Voces de la historia | V | Sí | En inglés y en japonés. Las japonesas no se han escuchado |
| Locutores | D | Sí | Los ocho |
| Efectos de sonido | D | Sí | 97 % iguales a la PS2 en 2717 comparados. Falta el estallido de ki de las escenas (orden 810) |

## Progreso y desbloqueos

Peso: 6

Los modos ya devuelven su resultado de verdad. Falta comprobar premio a premio.

| Elemento | Fuente | Estado | Detalle |
|---|---|---|---|
| Personajes y escenarios de la historia | C, G | Parte | Los premios vuelven al menú. Comprobado solo en la pelea 0; falta en las otras 47 |
| Personajes, escenarios y canciones de los torneos | C, G | Parte | Los torneos devuelven su resultado. No se ha comprobado cada premio |
| Survival con 30 misiones; premios con 50 y 100 | C, G | Parte | Las misiones cuentan. No se ha llegado a 30 |
| Bolas de dragón | W, C | Sí | Una ganada en Dragon History y recogida en el menú |
| Deseos de Shenron y del dragón rojo | C, G | Parte | Con las siete puestas a mano, un deseo hasta la pregunta de guardar. Los tres dragones, vistos en PPSSPP |
| Tienda y puntos Z | W, B | Sí |  |
| Objetos Z: 128 habilidades y 7 niveles | B, G | Sí | Las cuatro que faltaban (0x38, 0x48, 0x49 y 0x79), hechas el 29-12; sin comparar con la PS2. No se ha comprobado que se consigan todos jugando |
| Red Potara por contraseña | C | Parte | La pantalla es la del juego. Sin probar con contraseñas reales |
| Bonos y sucesos al acabar la pelea | D | Sí |  |
| Importar la partida de Tenkaichi 2 | C | No aplica | Pide una tarjeta de memoria de PS2 |

## Plan de trabajo

Ordenado por lo que más juego abre con menos trabajo. Cada fase deja algo jugable.

### Fase 0. Probar lo que ya hay en una PSP real

No sube el porcentaje, pero puede cambiar el orden de lo demás.

- [ ] Menú, duelo y vuelta al menú; FPS y memoria libre.
- [ ] Historia: la 40 (la que menos memoria deja) y la 16 (fusión y transformación).
- [ ] Lista completa en `Información Historia.md` y `RemakePSPAlpha/Docs/port/GUION_PSP_REAL.md`.

### Fase 1. Comprobar jugando

- [ ] Premios de cada modo, uno a uno: personajes, escenarios, canciones y objetos Z.
- [ ] Las 38 lecciones, las 100 misiones y los cinco circuitos.
- [ ] Una pelea por equipos con cinco por lado en una PSP: es lo que menos memoria deja.

### Fase 2. Dos consolas

- [ ] La sala y la pelea entre dos PSP (`RemakePSPAlpha/Docs/port/EN_LINEA.md`).

### Fase 3. Acabados

- [x] Las cuatro habilidades de objetos Z que faltaban: 0x38, 0x48, 0x49 y 0x79.
- [ ] Efectos: ver `RemakePSPAlpha/Docs/port/EFECTOS_PENDIENTES.md`, y compararlos con la PS2.
- [x] Historia en japonés. El disco de EE. UU. no trae más idiomas para ella.
- [ ] Sonido del estallido de ki en las escenas.

## Fuentes

| Letra | Fuente | Para qué |
|---|---|---|
| W | [Wikipedia en español](https://es.wikipedia.org/wiki/Dragon_Ball_Z:_Budokai_Tenkaichi_3) | Modos, mecánicas |
| E | [Wikipedia en inglés](https://en.wikipedia.org/wiki/Dragon_Ball_Z:_Budokai_Tenkaichi_3) | Personajes, mecánicas, Disc Fusion |
| V | [Vandal, análisis](https://vandal.elespanol.com/analisis/ps2/dragon-ball-z-budokai-tenkaichi-3/7230) | Modos, equipos, idiomas |
| C | [Chapter Cheats](https://www.chaptercheats.com/cheats/playstation2/24105/dragon-ball-z-budokai-tenkaichi-3-cheat-codes) | Desbloqueos |
| G | [GuíaManía](https://guiamania.com/37457/) y [PS2 Cheat Zone](https://ps2cheatzone.blogspot.com/2011/08/dragon-ball-z-budokai-tenkaichi-3_4572.html) | Desbloqueos, misiones, torneos |
| A | [Almar's Guides](https://almarsguides.com/retro/walkthroughs/ps2/games/dragonballzbudokaitenkaichi3/misc/controls/) | Controles y desbloqueos |
| B | [Baidu Baike](https://baike.baidu.com/en/item/Dragon%20Ball%20Z:%20Budokai%20Tenkaichi%203/6930691) | Modos, mecánicas |
| N | [NoSoloBits](https://nosolobits.com/es/juego/276/dragon-ball-z-budokai-tenkaichi-3/playstation-2) | Personajes |
| I | [It Still Works](https://itstillworks.com/12560782/how-to-do-a-perfect-z-counter-in-dbz-tenkaichi-3) | Z-Counter |
| S | [SuperCombo](https://wiki.supercombo.gg/w/Dragon_Ball_Z:_Budokai_Tenkaichi_3/Defense) | Defensa y choques. Solo se leyó el extracto del buscador |
| M | [GameFAQs, preguntas](https://gamefaqs.gamespot.com/ps2/939644-dragon-ball-z-budokai-tenkaichi-3/answers/45499-how-do-i-get-the-full-moon-stage) | Luna llena. Solo el extracto del buscador |
| H | [SuperCombo, copia en Shib Live](https://srk.shib.live/w/Dragon_Ball_Z:_Budokai_Tenkaichi_3) | Número de escenarios. Solo el extracto del buscador |
| D | El propio juego: su código descompilado y su disco | Lo que las guías no cuentan |

No se pudieron leer, porque bloquean la lectura automática: las guías completas de GameFAQs, StrategyWiki, la wiki de Dragon Ball en Fandom, SuperCheats, GameRevolution, CheatCC y Speedrun.com. La página de The Cutting Room Floor devolvió un texto que no era el artículo y no se ha usado.

Las guías de desbloqueos las escriben jugadores y en algún punto no coinciden, como en qué torneo da cada versión de «Super Survivor». En caso de duda manda el juego.
