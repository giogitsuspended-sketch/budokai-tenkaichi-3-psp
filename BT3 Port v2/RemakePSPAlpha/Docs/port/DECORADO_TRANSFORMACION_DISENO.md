# Decorado de la transformación: soltar el mapa mientras se carga la forma nueva (diseño)

> **Quitado el 30-12-2026** a petición del usuario (CAMBIOS.md). Queda como historia.

2026-12-24. Idea del usuario. Aprobado el 24-12-2026; plan en `DECORADO_TRANSFORMACION_PLAN.md`. Toca archivos protegidos de escenario (`escenario.rs`, `texpack.rs`) y
también `superficies.rs` y `reserva_esc.rs`, a petición de su equipo.

## Intención

La forma nueva se lee por adelantado a una copia temporal (`datos/lector.rs`). Si no cabe entera, el resto se lee de la Memory Stick con
la pelea parada. Hoy pasa en 3 mapas; con las voces pasará en unos 18. La solución: mientras se carga la forma, el mapa se cambia por un
fondo borroso y un trozo de su propio suelo, y su memoria se usa para la forma. Después, el mapa vuelve de fondo.

## Decidido por el usuario

- El decorado se usa **solo cuando la forma no quepa**. Si cabe, todo sigue como hoy.
- El cielo no se toca ni se descarga.
- El suelo cercano es malla original del mapa.
- El fondo se hace **en el momento**, como un cubemap de **5 caras de 128 x 128** (cuatro lados y abajo), 160 KB en total.
- El mapa se recarga de fondo después de transformarse.

## Medidas de partida (24-12-2026)

Los 35 mapas en PPSSPP con Goku (GT) SSJ a SSJ3, y otras 3 formas sueltas; el resto, calculado con los tamaños de los archivos.

| Dato | Valor |
|---|---|
| Copia temporal de una forma | 2046 a 2968 KB; con el margen del lector (256 KB), hasta 3224 KB |
| Mapas donde no cabe hoy | 4 y 27 (World Tournament; faltan 954 y 952 KB) y 8 (Hyperbolic Time Chamber; faltan 606 KB) |
| Mapas donde no cabría con las dos voces mayores (1144 KB) | 18 |
| Lo que se libera al quitar el mapa | 2356 a 6449 KB |
| Suelo de unos 32 m con texturas completas | mediana menor de 130 KB en casi todos los mapas; máximo 1715 KB (mapa 4) |
| Margen en el peor mapa (5, Kami's Lookout) con decorado y voces | unos 2 MB |

**Lectura en la PSP real** (24-12-2026, con combate y música, 3 vueltas; media):

| Mapa | En la tarjeta | Total | De ello, abrir los archivos | Peor cuadro |
|---|---|---|---|---|
| 15, Ruined Earth (el menor) | 1610 KB | 1,5 s | 0,9 s | 235 ms |
| 4, World Tournament (el mayor) | 5607 KB | 2,5 s | 0,9 s | 234 ms |

Muy por debajo del límite de 10 s: el diseño sigue. Pero **abrir** cuesta unos 125 ms por archivo, exista o no, porque la tarjeta recorre los más de
5000 archivos de `assets/`, y lo hace el hilo principal: la imagen se para. Por eso los archivos del mapa se dejan abiertos desde que se carga y
al volver no se abre ninguno (tras suspender la consola hay que reabrirlos). La preparación por la CPU no está en estos tiempos.

La forma vieja no ocupa memoria aparte: modelo y animaciones van en memoria fija y la nueva las reemplaza. Al borrar la copia temporal, el
mapa recupera siempre su hueco completo.

## Objetivos

1. Ninguna transformación para la pelea por falta de memoria, en ningún mapa, tampoco con las voces.
2. Al volver, el mapa queda exactamente como estaba: objetos rotos, texturas animadas y agua incluidos.
3. CPU del cuadro ≤ 1000 µs en la PSP real mientras el mapa vuelve con la pelea en marcha.

## No objetivos

- Cambiar la animación, la cámara o la duración mínima de la transformación (`CARGA_FORMA`).
- Ahorrar memoria fuera de la transformación.
- Reflejos u otros usos del cubemap.

## Antiobjetivos

- Que un mapa donde la forma cabe cambie en algo.
- Que se vea un cuadro sin fondo, con agujeros o con texturas de otra cosa.
- Que un fallo de lectura deje la pelea sin mapa para siempre.

## Enfoques

- **A. Fondo hecho de antemano, uno por mapa.** Lo más simple en el juego; solo cuadra cerca de un punto y no muestra los objetos rotos.
- **B. Fondo hecho en el momento (elegido).** Cuadra en cualquier punto y altura, sin archivos nuevos. Más trabajo y unos cuadros más caros.
- **C. Usar la memoria del partner de técnicas (1280 KB), sin decorado.** Lo más barato, pero con voces no llega: en el mapa 4 faltan 2,1 MB.

## Secuencia

| Paso | Qué hace | En memoria |
|---|---|---|
| 0. Normal | Pelea | mapa |
| 1. Medir | Empieza la transformación: se abren los archivos de la forma, uno por cuadro, y se suman sus tamaños sin pedir memoria | mapa |
| 2. Decidir | Si cabe: camino de hoy, fin. Si no cabe: paso 3 | mapa |
| 3. Capturar | Una cara del cubemap por cuadro (5 cuadros) y copia del suelo cercano | mapa + fondo + suelo |
| 4. Fundir | El fondo aparece sobre el mapa en unos 8 cuadros | igual |
| 5. Soltar | `esperar_ge()`, se vacían los trozos del mapa y se libera su bloque | fondo + suelo |
| 6. Leer la forma | El lector de hoy, ahora con sitio | fondo + suelo + copia temporal |
| 7. Cambiar | Destello blanco; modelo y animaciones nuevos; se borra la copia temporal | fondo + suelo |
| 8. Volver | Se pide de nuevo el bloque del mapa y se rellena por partes | fondo + suelo + mapa a medias |
| 9. Acabar | El fondo se desvanece sobre el mapa en medio segundo; se liberan fondo y suelo | mapa |

- La secuencia avanza dentro del bucle de pasos de 60 Hz; fuera solo se dibuja y se prepara el mapa.
- Los pasos 1 a 6 caben en el bucle de la animación, que ya espera a `tr_listo` y dura al menos 144 pasos (2,4 s).
- Vale igual para el jugador, para la CPU y para volver a la forma base.
- Si ni soltando el mapa cabe la forma, no se suelta: camino de hoy.
- Si en el paso 3 no hay memoria para fondo y suelo, camino de hoy, con una línea en `registro.txt`.

## Memoria

El bloque único del escenario (`reserva_esc.rs`) se parte en dos:

- **Fijo:** cielo, colisiones y datos de los objetos rompibles (`e<NN>_esc.bin`). Se pide primero y no se suelta en todo el combate.
- **Soltable:** texturas, malla del terreno, árboles, mallas de los objetos y superficies de agua.

Los caminos de la IA y el banco de sonido del escenario ya van aparte y se quedan.

- **Misma dirección al volver.** El bloque soltable se pide en la dirección exacta que tenía, nada más borrar la copia temporal. Así siguen
  valiendo las listas del GE y las tablas estáticas de `escenario.rs` (`LISTAS`, `SUBS`, `CLAVES`...), que apuntan dentro de él: solo hay
  que devolver los mismos bytes, no rehacerlas. Durante el decorado nadie puede llamar a esas listas.
- **Si esa dirección no está libre:** se pide donde se pueda y se hace la carga completa de un cambio de mapa, con pausa. Se anota.
- **Tope del suelo: 640 KB.** Con voces, el mapa 4 tiene 1126 KB libres antes de soltar nada; menos el fondo (160) y el margen (256) quedan
  710. Si el trozo de 32 m no cabe, primero se copian las texturas desde su primer mipmap y, si aún no, el radio baja a 16 m.

## Captura del fondo

- **Centro:** el pecho del luchador que se transforma. No se dibujan ni los luchadores ni los efectos ni el cielo.
- **Dónde:** al principio del cuadro, antes de la limpieza de pantalla. Se dibuja en una de las páginas de la VRAM que ya existen, con la
  profundidad del cuadro (que se limpia después), y el GE copia el resultado a la RAM. No hace falta VRAM nueva.
- **Formato 5551.** El bit de alfa es el stencil: 0 al limpiar y 1 donde se dibuja mapa. Donde se ve cielo, la cara queda transparente.
- **Ángulo:** cada cara abarca 90° x 90°. El recorte del terreno está hecho para la pantalla (`F_X`, `F_Y`: 85,6° x 55°), así que `Piramide` y
  `recortar` tienen que aceptar otra proyección. Con la de la pantalla el resultado debe ser idéntico al de hoy.
- **Búfer `SALIDA`:** lo comparten la cara y la vista normal del mismo cuadro. Hay que medir su máximo en los 35 mapas; si no caben las dos,
  ese cuadro solo recorta la cara con la mitad del búfer que toque y repite la vista anterior.

## Dibujo del decorado

Orden: cielo, cubo, suelo, sombras y luchadores, como hoy con el terreno.

- **Cubo:** centrado en el punto de captura, de 32 m de medio lado (el radio del suelo), para que el borde del suelo coincida con el fondo. Sin
  escribir profundidad, con filtro bilineal y prueba de alfa. Cada cara va partida en una rejilla, porque el GE no recorta triángulos grandes.
- **Si la cámara se aleja** más de medio cubo, el cubo la sigue para que nunca quede fuera. El fondo deja de cuadrar, pero no se ven agujeros.
- **Suelo:** los lotes opacos cercanos, con sus vértices y texturas, y profundidad normal. Los triángulos que cruzan el plano cercano pasan
  por el recorte de la CPU, como en el terreno. Volando a más de 32 m de altura no se copia suelo: basta la cara de abajo.
- **Lo que pregunta si hay escenario** (`escenario_act.is_some()`: plano lejano, brillo del sol) tiene que seguir diciendo que sí.

## Vuelta del mapa

- **Lectura:** un hilo lee los archivos por trozos, como el lector de formas; la música sigue teniendo su turno.
- **Preparación:** `leer_malla` (vértices seguidos) y `swizzlear` (texturas) tienen que poder pararse y seguir en el cuadro siguiente. Presupuesto:
  lo que quede hasta 1000 µs de CPU, con un mínimo por cuadro para que siempre acabe.
- **Ventana de lectura propia**, pedida solo durante la vuelta: `SALIDA` la puede estar usando el suelo.
- **No se tocan** los contadores vivos: pasos de las texturas animadas, desplazamiento del agua, objetos rotos y vistas de los impostores.
- **Con la pelea en marcha:** si la animación acaba antes, se sigue peleando sobre el decorado. Las colisiones son las de siempre.

## Casos raros

| Caso | Qué pasa |
|---|---|
| Otra transformación con el mapa a medias | Se cancela la vuelta y se suelta el bloque; se queda el decorado que hay |
| Salir del combate o cambiar de mapa | Se cancela todo, se liberan fondo, suelo y copia temporal; carga normal |
| Error de lectura | Un reintento; si falla, carga completa con pausa y línea en el registro |
| Romper un objeto sobre el decorado | Se actualiza su estado, con sonido y trozos; al volver el mapa sale roto |
| Mapas propios (Llanura) | Nunca usan el decorado |

## Etapas

1. **Medir en la PSP real** cuánto tarda en leerse un mapa de 2,4 MB y uno de 6,4 MB con la música puesta. Si el mayor tarda más de unos 10 s, se
   vuelve a hablar con el usuario antes de seguir.
2. Partir el bloque en fijo y soltable. Sin cambios visibles.
3. Captura y dibujo del decorado, con una clave de `pruebas.txt` (`decorado = si`) que lo fuerza en cualquier mapa.
4. Soltar el mapa, leer la forma y volver con carga completa y pausa. Aquí ya se comprueba la memoria.
5. Vuelta de fondo por partes, y fundidos.

## Cómo se comprueba

- **Simulador:** decidir si cabe, reparto en dos bloques, selección del suelo con su tope, y que la preparación por partes dé los mismos
  bytes que la de una vez.
- **PPSSPP, dibujo por software:** el mapa antes de transformarse y después de volver, con la misma cámara, idéntico píxel a píxel en los
  mapas 0, 2, 4, 5, 8, 14 y 20. Los 35 mapas con el decorado forzado, sin «algo sin memoria» en el registro.
- **Mapa donde cabe y sin forzar:** imagen y memoria iguales a las de antes.
- **Voces:** repetir con 1144 KB reservados a propósito.
- **PSP real:** tiempo de vuelta, CPU y GE en los mapas 4, 5 y 8. PPSSPP no sirve para eso.

## Queda al constructor

- La rejilla de cada cara del cubo, la curva de los fundidos y el tamaño de los trozos de lectura.
- Dónde vive el código nuevo; propuesta: `graficos/decorado.rs` (fondo y suelo) y `graficos/recarga_esc.rs` (vuelta).

## Decisiones mías, a revisar por el usuario

- La pelea sigue sobre el decorado si el mapa no ha vuelto (alternativa: alargar la transformación).
- Tope de 640 KB para el suelo, con texturas más borrosas donde no quepa.
- Medio cubo de 32 m y fundidos de 8 cuadros al entrar y medio segundo al salir.
- Captura desde el pecho del luchador, no desde 10 m de altura: así cuadra con lo que ve la cámara.

## Corrección tras la primera prueba en la PSP real (24-12-2026)

PPSSPP no imita dos límites de la consola, y el diseño de arriba cambia por ellos:

- **Solo 10 archivos abiertos a la vez** en todo el programa. Los del mapa ya no se quedan abiertos: el hilo de vuelta y el lector de formas abren
  los suyos de uno en uno (`datos/carpeta.rs`), sin parar la imagen.
- **No devuelve un bloque en la dirección que se le pide.** El sitio del mapa ya no se suelta: se presta al lector de formas
  (`lector::prestar`), y el mapa se rellena después ahí mismo.

## Segunda prueba en la PSP real y desenfoque (24-12-2026)

- **Funciona** (usuario: «ahora va muy bien»). El mapa vuelve en 1,7 a 3,9 s; quitar el mapa y poner la forma, de 6,2 a 7,3 s, casi todo leer la forma
  (abrir sus 25 archivos en `assets/`). El peor cuadro, 0,4 a 0,5 s, al poner la forma.
- **Desenfoque**, pedido del usuario: muy bajo. Caras de 128 x 128 y cada texel mezclado con sus vecinos (32, 192, 32 de 256 por eje), continuo entre
  caras (`decorado::desenfocar`). Probado y descartado por excesivo: 64 x 64 con gaussianas de sigma 0,75 a 2,2.
- El borde de las montañas se funde en el color, con el cielo dibujado en la cara; el suelo se hace transparente en el 45 % exterior de su radio.
- El fondo ocupa 320 KB (caras dibujadas y desenfocadas) mientras dura.
