# Pantallas: comparación con el original

El original, en PCSX2 (`Scripts/comparar_pcsx2.ps1`: copia portátil propia, 512 × 448). El port, en PPSSPP con el dibujo por software
(`construir.sh comparar`), a 480 × 272. Parejas en `BT3Assets/comparacion/`: a la izquierda el original, a la derecha el port.

El script lee de la memoria del original en qué cuadro de la película está cada captura, y `prueba_logica --estado` dice lo mismo del
port: cada pareja es del mismo cuadro de la película, con dos de margen como mucho, salvo `menu_salida`.

## Título

| Pareja | Cuadro de la película | Resultado |
|---|---|---|
| `legal` | - | Texto entero |
| `titulo_060` a `titulo_260` | 66, 114, 164, 205, 235, 264 | Mismos personajes, en el mismo sitio de su recorrido y en el mismo orden |
| `press` | 308 | Igual; el rótulo parpadea y está en otro momento del parpadeo |
| `menu_titulo` | 328 | Igual. El original tiene partida y empieza en «Continue»; el port, sin partida, en «New Game» |

**Momento.** En otra pasada, en los cuadros 64, 114, 164, 204, 233 y 263 la posición de las nubes que guarda el juego es la misma en los dos hasta la
segunda cifra decimal. La imagen del original va dos cuadros por detrás de lo leído: es lo que tarda el emulador en enseñarla.

## Menú principal

| Pareja | Cuadro | Resultado |
|---|---|---|
| `opcion_0` a `opcion_3` | 49 | Igual: orden, colores, banda, icono y flechas |
| `opcion_5` a `opcion_9` | 61 | Igual, con el anillo ya girado |
| `menu_salida` | 91 en el original | Misma animación, unos cuadros antes o después, y con otra opción elegida |

## Opciones, avisos del guardado y logotipos

`comparar_pcsx2.ps1 -Situaciones "options,logotipo"`. Cada pareja `op_*` es del mismo cuadro de la película en los dos (`estado.txt` y
`prueba_logica --estado`). El de los logotipos solo tiene el original, `ps2/logotipo.png`; el port, en `BT3Assets/capturas/`.

| Pareja | Cuadro | Resultado |
|---|---|---|
| `op_inicio`, `op_pantalla`, `op_sonido`, `op_control` | 39 y 79 | Igual: orden, textos, cursor y guía. «Screen Adjust» y «Vibration», atenuadas |
| `op_camara` | 290 | Igual |
| `op_altavoz`, `op_volumen` | 174 | Igual |
| `op_canciones` | 99 | Igual; la lista llega de lado a lado |
| `op_teclas` | 371 | Igual, con L, R y las dos direcciones de la cruceta en lugar de L2, L1, R2 y R1. «2P», atenuado |
| `op_cargar`, `op_guardar` | 174 y 214 | Igual, con «Memory Stick» en lugar de «MEMORY CARD slot 1» |
| `logotipo` | - | Mismo tamaño y mismo sitio, con blanco hasta los bordes |

## Diferencias y su causa

| Diferencia | Causa |
|---|---|
| Las piezas están más repartidas y se ve más fondo a los lados | Buscado: pantalla 16:9 (`Logic/psp/anclajes.c`) |
| Del fondo se pierden 44 píxeles por arriba y por abajo | Buscado: llena la pantalla sin deformarse. El texto legal cabe entero |
| Los guías y las opciones están más separados | El anillo va pegado a la izquierda, como en el original (decisión del dueño), y los guías, a la derecha: los 117 píxeles que sobran quedan en medio |
| En las opciones, las placas y la lista de canciones son más largas | Buscado: en el original tocan el borde derecho, y aquí también. Se estira la trama; las puntas conservan la forma |
| Mientras entra una ventana de elección, asoma unos cuadros antes | Su sitio está más centrado que en 4:3, y recorre algo más |
| Iconos de la pantalla de controles y textos de la tarjeta | Buscado: los de la PSP (`Scripts/iconos_psp.py` y `textos_psp.py`). El mando se cambia por la foto de `consola.png`, una PSP-3000 (`Scripts/consola_psp.py`) |
| La ventana de los mensajes es más ancha | Se estira solo el tramo liso; las esquinas conservan la forma |
| Contornos algo distintos, a 512 × 448 | Medio píxel: la PS2 toma la textura en la esquina de cada píxel y el GE en el centro |
| El port sale de media 1 o 2 unidades (de 255) más claro | Sin comprobar. Se midió con el pintor de PC; podría ser el redondeo de 0x80 = 1,0 |
| Trazos finos menos nítidos en los textos | Se reducen a 0,607 de alto. Cada línea empieza en un píxel entero para no perder el punto de la «i» |
| Otro guía y otra frase para la misma opción | Al azar en los dos (`Rand_Range`). La semilla es distinta |
| Parpadeo y boca de los guías, nubes del menú | Dependen del azar y de cuándo se entró |

No se ha comparado: el sonido, la entrada del menú principal cuadro a cuadro y el menú con las siete bolas de dragón.
