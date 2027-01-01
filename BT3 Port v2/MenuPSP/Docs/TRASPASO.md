# Archivo de traspaso entre el menú y el combate

Contrato para quien escriba el otro lado (el combate, en Rust u otro lenguaje). La definición que manda es
`Logic/comun/traspaso.h`; `Logic/comun/traspaso.c` es la implementación en C. Aquí está lo mismo sin depender de C.
`prueba_traspaso` comprueba que la tabla, el tamaño, la versión y el ejemplo de la suma de este documento coinciden con el código.

## Carpetas y nombres

- Todo en una carpeta: `COMBATE.PBP` al lado del `EBOOT.PBP` del menú, con los `assets/` de los dos juntos (no chocan). El menú lo busca ahí
  primero; si no está, en las carpetas hermanas de abajo.
- Dos carpetas hermanas dentro de `PSP/GAME/`: la del menú, con su `EBOOT.PBP`, y la del combate, con `COMBATE.PBP`: `BT3COMBATE` o
  `BudokaiTenkaichi 3 Dev`. El menú saca la ruta de `argv[0]`, sin letra de unidad fija; al combate se la dice el menú.
- El archivo se llama `traspaso.bin` y está siempre en la carpeta del **menú**, en los dos sentidos.

## Formato

Un solo bloque de 27608 bytes (0x6BD8), con todos los números en **little-endian** y sin huecos. `version` = 1.

| Campo | Posición | Tamaño | Bytes | Contenido |
|---|---|---|---|---|
| `magia` | 0x0000 | 0x4 | 4 | Los caracteres `BT3T` |
| `version` | 0x0004 | 0x4 | 4 | u32: 1 |
| `tam` | 0x0008 | 0x4 | 4 | u32: el tamaño del bloque entero, 27608 |
| `suma` | 0x000C | 0x4 | 4 | u32: CRC-32 de todo lo que va detrás de este campo |
| `sentido` | 0x0010 | 0x4 | 4 | u32: 1, del menú al combate; 2, del combate al menú |
| `vuelta` | 0x0014 | 0x4 | 4 | u32: número de ida y vuelta |
| `tic` | 0x0018 | 0x8 | 8 | u64: no se usa; se escribe 0 |
| `configuracion` | 0x0020 | 0x5A8 | 1448 | `BattleSetup` |
| `cola` | 0x05C8 | 0x1390 | 5008 | `BattleMemberPool` |
| `progreso` | 0x1958 | 0x7FC | 2044 | `gProgress` (`ViewProgress`) |
| `partida` | 0x2154 | 0x4000 | 16384 | `SaveData` |
| `azar` | 0x6154 | 0x9C0 | 2496 | `gRandState`: 624 u32 |
| `azar_indice` | 0x6B14 | 0x4 | 4 | s32: `gRandIndex` |
| `resultado` | 0x6B18 | 0x48 | 72 | `BattleResult` |
| `eventos` | 0x6B60 | 0x70 | 112 | `BattleEvents` |
| `repeticion_tam` | 0x6BD0 | 0x4 | 4 | u32: 0 |
| `reservado` | 0x6BD4 | 0x4 | 4 | u32: los ajustes de la PSP (`Ajustes_Bits`, `Logic/psp/ajustes.c`). Bit 0, choques con □; 1, mods apagados; 2 y 3, CPU (0 la del juego, 1 siempre 29, 2 por encima); 4 y 5, filtro (0 ninguno, 1 CRT, 2 PS2); 6 y 7, velocidad (0 333 MHz, 1 222, 2 443); 8, la barra de FPS y memoria; 9, la pelea a 30 cuadros por segundo; 10, el desenfoque de lo lejano; 11 y 12, los subtítulos de la historia (0 los de la PS2, 1 grandes, 2 sin ellos); de la página «Video» (`poner_graficos`): 13, el desenfoque a 0,1; 14, sin calidad automática; 15, el aura entera; 16, la sombra del suelo entera; 17, sin sombra; 18, sin el brillo del sol; 19, sin contorno; 20, sin los archivos ligeros de `mods/Rendimiento`; 21, los mapas ligeros de `data/stages_low`; 25, esos mismos si la pelea no tiene la memoria extendida («Map Quality: Auto»); 22 a 24, el idioma (0 el inglés del disco, 1 es, 2 pt, 3 de, 4 fr, 5 ru, 6 ja, 7 hi: la carpeta de `data/idiomas/`); 31, si la partida se puede guardar sin preguntar (lo lee el menú a la vuelta; el combate lo deja igual). A 0, todo como en el juego |

Las filas salen de `Logic/salida/pc/prueba_traspaso --tabla`; la última columna se escribe a mano. Las estructuras del juego están en
`Logic/juego/include/`: `battle/battle.h`, `battle/view_a.h` y `sys/save.h`.

### Suma

CRC-32 como el de zlib (`zlib.crc32`): polinomio reflejado 0xEDB88320, valor inicial 0xFFFFFFFF y resultado invertido. Cubre desde
`sentido` (0x0010) hasta el final. Ejemplo para comprobar otra implementación: con los 27592 bytes a cero, la suma es
**0xA4B685BC**.

### Reglas de los campos

- **Punteros a cero.** Un puntero de un programa no vale en el otro. `Traspaso_LimpiarPunteros` pone a cero:
  - en `configuracion`, +0x58, +0x5C y +0x60 de cada `BattleMember`: 5 por lado, en 0xC0 + lado × 0x270 + 4 + n × 0x64;
  - en `cola`, los mismos tres de sus 50 miembros, en 8 + n × 0x64;
  - en `progreso`, +0x08, +0x0C y +0x10, los búferes de la pantalla de carga;
  - en `eventos`, +0x00 y +0x04, que identifican el guion cargado.

  Quien lee no usa lo que venga en esos sitios: pone los suyos.
- **`tic`**: 0. `sceRtcGetCurrentTick` devuelve 0 en la consola del dueño, así que no sirve para medir. Solo lo escriben los programas
  de prueba de la fase 0 (`Logic/salto/`).
- **`azar_indice`**: de 0 a 625. 624 obliga a regenerar la tabla en la siguiente llamada, y 625 significa sin semilla. Con otro
  valor `Rand_Next` leería fuera de la tabla.
- **`progreso` +0x04** (`gProgress.unk4`): 0x1C1, el id del primer archivo del menú. Con otro valor el menú rechaza el traspaso.
- **`sentido`**: el menú solo acepta 2.

### Repetición

Va aparte, en `repeticion.bin`, en la misma carpeta: 0x1A5F0 bytes, lo que ocupa `BtlReplayData`. Lo de dentro es del combate
(`RemakePSPAlpha/Logic/src/combate/repeticion.rs`), lleva su propia suma y el menú no lo mira. `repeticion_tam` dice si acompaña al bloque:

- **0**: no hay.
- **0x1A5F0**: hacia el combate, la que hay que ver en vez de pelear; hacia el menú, la que hay que guardar (motivo 0x1000).
- **1**, solo hacia el menú: la que se quería ver la grabó otra versión del combate, que con los mismos botones haría otra pelea.

`Traspaso_Leer` rechaza cualquier otro valor. Las que guarda el jugador están en `repeticiones/`, con el nombre y la disposición que
tenían en la tarjeta (`McFlowReplayFile`): la pelea entera y, detrás, la grabación.

## Escribir

1. Escribir el bloque entero en `traspaso.bin.tmp` y cerrarlo.
2. Borrar `traspaso.bin`, si existe.
3. Cambiar el nombre de `traspaso.bin.tmp` a `traspaso.bin`.

El paso 2 hace falta: en la consola, cambiar el nombre a uno que ya existe falla (errno 17). Así un corte nunca deja a medias el archivo
con el nombre bueno.

## Leer

`Traspaso_Leer` comprueba en este orden y devuelve el primer fallo:

| Código | Motivo |
|---|---|
| -1 | No existe |
| -2 | Más corto de lo debido |
| -3 | `magia` distinta |
| -4 | `version` o `tam` distintos |
| -5 | La suma no coincide |
| -7 | `repeticion_tam` distinto de 0 |

(-6 es de la escritura.) Una versión distinta se dice antes que el tamaño, porque otra versión puede medir otra cosa.

Qué hace el menú al arrancar (`Logic/psp/retorno.c`):

- Si vale, **borra el archivo antes de aplicarlo**. Si no se puede borrar, no lo aplica y empieza por el título: si no, la misma vuelta se
  repetiría en cada arranque.
- Si no vale (dañado, de sentido 1 o con datos de otro programa), lo renombra a `traspaso.malo`, en lugar del que hubiera, lo anota en
  `registro.txt` y empieza por el título.

El combate no tiene que borrar el que lee: al volver escribe el suyo encima. Si se cierra sin escribirlo, el menú encuentra el de
sentido 1 y lo aparta.

## Quién escribe qué

| Campo | Del menú al combate (`sentido` 1) | Del combate al menú (`sentido` 2) |
|---|---|---|
| `vuelta` | El menú la aumenta en 1 antes de cada salto | La misma que recibió |
| `configuracion`, `cola` | La pelea preparada | El menú no las lee |
| `progreso` | El estado de la sesión | El mismo, con las **recompensas** puestas por el guion |
| `partida` | La partida en memoria | La misma, sin cambios |
| `azar`, `azar_indice` | El generador | Como haya quedado tras la pelea |
| `resultado` | Ceros | El **resultado** |
| `eventos` | Ceros | Los **sucesos** de la pelea |

### Opciones que el combate lee de `partida`

Todo s32, dentro de `SaveData` (`sys/save.h`). Las cambia la pantalla de opciones, y desde la DBZ BT3 63 el combate las lee todas
(`Logic/combate/traspaso.rs`).

| Posición | Contenido |
|---|---|
| +0x1608 | `flags`. Bit 0: voces en inglés (1) o en japonés (0). Bit 3: el mando 1 usa los botones «Custom»; el combate no tiene que mirarlo, porque `key` ya lleva los que valen. Los bits 1 y 2 (vibración) no sirven en la PSP |
| +0x160C + 4 × i | `key[0][i]`: la acción de cada botón. i: 0 ○, 1 ×, 2 □, 3 △, 4 R, 5 L, 6 cruceta ↑, 7 cruceta ↓ |
| +0x1694 | Tipo de cámara: 0 A, 1 B, 2 C |
| +0x1698 | Temblor de la pantalla: 0 encendido, 1 apagado (el orden de «ON» y «OFF» en la pantalla) |
| +0x16A4 | 0 estéreo, 1 mono |
| +0x16A8, +0x16AC | Volumen de la música y de los efectos, de 0 a 9 |

Acciones: 0 pelea, 1 impulso, 2 guardia, 3 ki, 4 fijar rival, 5 cargar ki, 6 subir, 7 bajar. De fábrica, `{2, 1, 0, 3, 4, 5, 6, 7}`. La
pantalla solo intercambia las cuatro primeras, como en el original: de la 4 a la 7 son siempre las de fábrica. `key[1]`, del
segundo mando, no se usa.

El menú repone enteros `progreso`, `partida` y `azar` con lo que recibe: lo que el combate no use tiene que devolverlo tal como
llegó.

Dónde deja cada cosa el combate:

- **Resultado**: en `resultado`. +0x00 quién gana (1 el jugador 1, 2 el jugador 2, 4 empate, 8 abandono, 0x10 otro); +0x04 el motivo;
  +0x10, u64, el resumen de sucesos. Con 8 en +0x00, el motivo decide a qué pantalla se vuelve (`Progress_Main`): 8, menú principal; 0x10,
  la del modo en curso (en el duelo, la selección de personajes); 0x80, duelo; 0x800, historia; 0x1000, Data Center (modo 56). +0x44 la bola de dragón
  conseguida, de 1 a 7, o 0 si ninguna: la pantalla de resultado de la historia la entrega (`HistResult_BuildRewards`). El resto, en
  `BattleResult`.
- **Sucesos**: en `eventos`, dos grupos de 0x30 bytes, uno por lado, desde +0x08 (`BattleEventSet`: ahora, cuadro anterior y en toda la
  pelea).
- **La historia** (27-12-2026): `setup.script` (+0xBC, número del guion + 1) decide que es una; los lados, el escenario, la música y las recompensas los
  pone el combate al leer el guion, y la dificultad sale de `progreso` +0x3C. El menú la pasa si está `data/common/historia_<n>.bin`; hoy, las 48.
- **Recompensas** de la historia: en `progreso` +0x40 a +0x7B, cinco grupos de tres s32: puntos (+0x40, uno por
  nivel de dificultad; aquí -1 no significa nada especial), objetos (+0x4C), personajes (+0x58), escenarios (+0x64) y episodios
  (+0x70). En los cuatro últimos, -1 es ninguna. En el original los escribe la orden 16 del guion
  (`BtlScriptCmd_SetRewards`), cuyos 15 números **no van en el orden de la memoria**: puntos, objetos, escenarios, personajes y
  episodios. Los nombres son los que usa la pantalla de resultado del menú.

Quien sale desde el menú de pausa o el del resultado deja 8 en +0x00 y en +0x04 el motivo de la opción elegida (`BtlMenu`): 0x10, 0x80
u 8. «Pelear otra vez» no sale del combate.

El combate (`Logic/combate/traspaso.rs`) escribe por ahora el ganador, el motivo, la duración y la vida que queda; los sucesos y las
recompensas, a cero. No cambia `azar`. El menú deja `cola` a cero: solo la usan modos que el combate aún no hace.

## Argumentos del programa

Quien salta pasa dos: `argv[0]`, la ruta del programa que arranca, y `argv[1]`. Hacia el combate es `BT3T=` y la carpeta del menú, con la barra
final; hacia el menú, `salto`. El menú solo mira si `argv[1]` existe, no su
texto. Sin él entiende que se ha abierto desde el XMB: guarda el registro anterior como `registro_anterior.txt` y empieza otro. Con
él sigue escribiendo en el mismo. El traspaso se lee igual en los dos casos. El combate, si no lo recibe, funciona
como siempre, con sus propios menús; si lo recibe y la pelea no vale, vuelve al menú.
