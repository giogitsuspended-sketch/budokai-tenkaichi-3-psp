# Procedencia del código

Cada archivo copiado de fuera de `MenuPSP/` se anota aquí: de dónde viene y qué se le cambió.
Lo copiado de `port/` conserva además su aviso original dentro del archivo.

| Archivo | Origen | Cambios |
|---|---|---|
| `Scripts/exportar_menu.py` (tablas `BLOQUE_32`, `COLUMNA_32`, `COLUMNA_8`, `BLOQUE_4`, `COLUMNA_4` y cálculo de direcciones del GS) | `RemakePSPAlpha/Scripts/extraccion/bt3tex.py` | Solo las tablas y las fórmulas; se reescriben como permutaciones, sin numpy |
| `Logic/juego/src/sys/heap.c` | `BT3_2026-11-30/repo/src/sys/heap.c` | Con `MENU_PSP`, el tamaño del heap lo da `Port_GameHeapSize`, y lo reserva y comprueba `Port_GameHeapAlloc` (`Logic/psp/memoria.c`) |
| `Logic/juego/src/sys/{align,bpe}.c` | `BT3_2026-11-30/repo/src/sys/` | Ninguno |
| `Logic/juego/include/{common,include_asm,types}.h` | `BT3_2026-11-30/repo/include/` | Ninguno |
| `Logic/juego/include/sys/{heap,align,bpe}.h` | `BT3_2026-11-30/repo/include/sys/` | Ninguno |
| `Logic/juego/include/port_compat.h` | `BT3_2026-11-30/repo/port/include/port_compat.h` | Con `MENU_PSP` no renombra `malloc` |
| `Logic/psp/ajustes_letras.h`, `Scripts/generar_letras_ajustes.py` | Los letreros los dibuja `port/vita/tools/labelart.py` del port de Vita, incluido sin cambios en `Scripts/labelart/` con su licencia; los colores salen de la textura del juego | AGPL-3.0 |
| `Logic/juego/src/menu/{menu_a,menu_a_c}.c` | `BT3_2026-11-30/repo/src/menu/` | Con `MENU_PSP`: `Init` pone la tabla de anclajes de la pantalla y `Term` la quita |
| `Logic/juego/src/menu/menu_a_b.c` | `BT3_2026-11-30/repo/src/menu/` | Con `MENU_PSP`: tras la demostración se vuelve al título, y un modo que no existe vuelve al menú principal |
| `Logic/juego/src/sys/{gfxm_d,ramp,rand,save,mem_read,game_pad}.c` | `BT3_2026-11-30/repo/src/sys/` | Ninguno |
| `Logic/juego/src/sys/dialog.c` | `BT3_2026-11-30/repo/src/sys/` | Con `MENU_PSP`: `Dialog_Draw` es para los anclajes un clip, «Dialog» |
| `Logic/juego/src/sys/gfxm_b_c.c` | `BT3_2026-11-30/repo/src/sys/` | Con `MENU_PSP`: `Flash_GetRecord` y `Flash_SkipNamed` recuerdan lo ya buscado; `Flash_FindName` no copia los nombres y `Flash_ReadBits` lee de byte en byte, con el mismo resultado |
| `Logic/juego/src/sys/sprite.c` | `BT3_2026-11-30/repo/src/sys/` | Con `MENU_PSP`: dibuja con `dib.h`, los fondos con el anclaje `llenar`; `Sprite_Unpack` está en `Logic/psp/archivos.c` |
| `Logic/juego/src/sys/gfxm_c.c` | `BT3_2026-11-30/repo/src/sys/` | Con `MENU_PSP`: `FlashDraw_Quad` y `FlashDraw_FlatQuad` dibujan con `dib.h`; `FlashSlot_Draw` avisa a `recoloca.h` de cada clip y de los dibujos sin clip; `Flash_Create` olvida lo recordado por `gfxm_b_c.c`; un salto a una etiqueta apunta los movimientos y solo descifra los últimos, con el mismo resultado |
| `Logic/juego/src/sys/mcflow_a.c`, `Logic/juego/include/sys/mcflow_a.h` | `BT3_2026-11-30/repo/src/sys/` e `include/sys/` | Con `MENU_PSP`: `McFlow_Init` no carga 0x1DE (iconos 3D de la tarjeta de PS2) ni copia la repetición, y `McFlow_SetupRequest` va sin icono |
| `Logic/juego/src/menu/{menu_i_b,menu_i_c}.c`, `Logic/juego/include/menu/menu_i.h` | `BT3_2026-11-30/repo/src/menu/` e `include/menu/` | Con `MENU_PSP`: anclajes de cada pantalla, y blanco a los lados de los logotipos |
| `Logic/juego/src/menu/menu_x_b.c`, `Logic/juego/include/menu/{menu_x,menu_y}.h` | `BT3_2026-11-30/repo/src/menu/` e `include/menu/` | Ninguno |
| `Logic/juego/src/menu/menu_x_c.c` | `BT3_2026-11-30/repo/src/menu/` | Con `MENU_PSP`: las filas «Vibration» y «Screen Adjust» y el mando 2P, a media luz (`Option_AtenuarFilas`) y sin poder elegirse; los anclajes de la pantalla; `sVitaFromTop`, que el original usa fuera de los bloques de la Vita, vale 0 |
| Los demás `Logic/juego/src/menu/menu_*.c`, `Logic/juego/src/battle/{view_a,view_b_b,col_c_b}.c`, `Logic/juego/src/sys/{late_a,late_a_b,late_a_c,misc_a,misc_a_b,job,queue,list}.c` | `BT3_2026-11-30/repo/src/` | Con `MENU_PSP`: se compila el C de `Train_BuildLists`, `SimEv34`, `DcPass_WrapPos`, `DcPass_DrawStatus`, `Shen_DrawList` y `Shen_BuildList`, que el original deja en `#if 0`; `menu_o_b.c`, los dos discos reconocidos; `menu_z_d.c` y `menu_e_b.c`, sin leer fuera de sus tablas; `menu_za_b.c`, sin la tabla de `ctype` de la biblioteca; `menu_g_b.c` y `menu_i_d.c`, anclajes por modo; `col_c_b.c`, los iconos por `dib.h` |
| `Logic/juego/src/battle/battle_setup.c` | `BT3_2026-11-30/repo/src/battle/{battle_load,battle_work}.c` | Solo la preparación de una pelea, sin las opciones de prueba del port de PC |
| `Logic/juego/src/battle/iconos_texto.c`, `Logic/juego/src/menu/globales_menus.c` | Datos del ELF original (`SLUS_216.78`) y tamaños de `config/symbols` | Escritos aquí |
| `Logic/juego/include/{plat_stages,plat_songs}.h` | `BT3_2026-11-30/repo/port/include/` | Ninguno. No se añade ningún escenario ni canción |
| `Logic/juego/include/battle/stgm_a_b.h` | `BT3_2026-11-30/repo/include/battle/` | Ninguno |
| `Logic/psp/tarjeta.c` | `BT3_2026-11-30/repo/src/battle/stgm_a_b.c` | Escrito de nuevo con el mismo trato: nombres, pasos y códigos de error; `McCard_IsFatalError` y `McCard_Checksum`, con su defecto, hacen lo mismo que las originales |
| `Logic/juego/src/sys/{color_fade,fade}.c` | `BT3_2026-11-30/repo/src/sys/` | Con `MENU_PSP`: el fundido es un `Dib_Velo` |
| `Logic/juego/src/sys/gfxm_b_b.c` | `BT3_2026-11-30/repo/src/sys/` | Con `MENU_PSP`: `Tex_UploadPixels` y `Tex_UploadClut` no hacen nada |
| `Logic/juego/src/battle/{view_a_c,view_a_e}.c` | `BT3_2026-11-30/repo/src/battle/` | Con `MENU_PSP` se compila el C de `ChrGrid_Build` |
| `Logic/juego/src/battle/view_a_b.c` | `BT3_2026-11-30/repo/src/battle/` | Con `MENU_PSP`: `MsgWin_Draw` es para los anclajes un clip, «MsgWin» |
| `Logic/juego/src/battle/view_b.c` | `BT3_2026-11-30/repo/src/battle/` | Con `MENU_PSP` se compila el C de `TextBox_DrawClip`, que el original deja en `#if 0` |
| `Logic/juego/src/battle/view_b_c.c` | `BT3_2026-11-30/repo/src/battle/` | Con `MENU_PSP`, sin `Demo_SetupBattle` (`Logic/psp/faltantes.c`) |
| `Logic/juego/src/battle/col_c.c` | `BT3_2026-11-30/repo/src/battle/` | Con `MENU_PSP`: las letras y el recorte van por `dib.h`; `Font_MakeTex0` devuelve la textura y la paleta; cada texto en cola recuerda su anclaje; cada línea empieza en un píxel entero de la PSP; un texto igual al del cuadro anterior se repite sin volver a colocarlo (`Dib_TextoEmpezar`) |
| `Logic/juego/include/{menu,battle}/*.h` y el resto de `Logic/juego/include/sys/*.h` | `BT3_2026-11-30/repo/include/` | Ninguno |
| `Logic/psp/sonido.c` | `RemakePSPAlpha/Logic/src/sonido/{vag,adx,banco,mezclador}.rs` (descodificadores, filtro de CRI, bucle con su historia, interpolación, fin de cada muestra) y `BT3_2026-11-30/repo/src/sys/{snd,adx}.c` (volúmenes, lados, tono, cola por cuadro, estados) | Pasado a C. Un hilo aparte lee los archivos. Los dos canales de la música van al centro, como los pone el juego. Ver «Sonido» |
| `Scripts/exportar_menu.py` (sonido) | `RemakePSPAlpha/Scripts/extraccion/export_psp_sonido.py` | La comprobación de bancos y cabeceras, más estricta; un archivo que falta es un error |
| `Scripts/probar_ppsspp.ps1` | `RemakePSPAlpha/Logic/herramientas/probar_ppsspp.ps1` | Copia parcial: las fichas de `-Teclas`, el envío de teclas y las capturas. Usa solo el PPSSPP de `BT3Assets/herramientas/` y le devuelve su configuración; no envía teclas si su ventana no está delante; `-Software`; escribe `registro.txt`; sin `-Prueba`, `-Maximo` ni `doble:` |
| `Scripts/comparar_pcsx2.ps1` | `RemakePSPAlpha/Logic/herramientas/probar_pcsx2.ps1` | Solo la idea y la lista de teclas. Copia portátil propia, teclas por mensajes a su ventana y estado del juego leído por PINE |

`PORT=1` cambia además datos, no solo la compilación: en `battle/view_a.h` (líneas 306 a 312) las marcas de la rejilla de escenarios,
«bloqueado» y «vacío», pasan de 0x24 y 0x25 a 0x3E y 0x3F, porque el port de PC añade escenarios. Todo el código
de aquí se compila con `PORT=1`, así que las marcas coinciden en las dos elecciones de escenario.

## Licencias

`REPO` = `BT3_2026-11-30/repo`. Las copias de sus dos licencias están en `Docs/licencias/`: `LICENSE` (AGPL-3.0) y `LICENSE-MIT` (MIT,
«z3xox and contributors»).

Lo que dice el apartado «License» de `REPO/README.md`:

- El código del port de Vita (`port/vita/` y los cambios para la Vita en el resto del árbol) es AGPL-3.0, la licencia del código de
  port de Tenkaichi3Decomp desde octubre de 2026.
- El código de port en el que se basa, anterior a ese cambio, llegó con licencia MIT, y se conserva su aviso.
- El código del juego de `src/` e `include/` viene de la descompilación y **pertenece a los titulares de los derechos del juego**. El
  proyecto no está afiliado a ellos ni distribuye datos del juego.

No nombra `port/psp/`. Su propio README solo remite al README y a la licencia del repositorio.

| Archivos de aquí | De dónde | Licencia |
|---|---|---|
| `Logic/juego/` (código y cabeceras, menos `port_compat.h` y `globales.c`) | `REPO/src/` y `REPO/include/` | Del juego: de los titulares de sus derechos |
| Los bloques `PORT_VITA` dentro de esos archivos: `include/sys/{dma,save}.h`, `src/battle/col_c.c`, `src/menu/{menu_a,menu_a_b,menu_a_c}.c`, `src/sys/{gfxm_b_b,gfxm_c,heap,save}.c` | Cambios para la Vita. No se compilan aquí | AGPL-3.0 |
| Los bloques `PORT` y `PORT_PSP` de `Logic/juego/` | Cambios de los ports de PC y de PSP | Sin aclarar: el README no los nombra |
| `Logic/juego/include/port_compat.h` | Copia de `REPO/port/include/port_compat.h` | La parte anterior a octubre de 2026, MIT; los cambios para la Vita, AGPL-3.0. El archivo no lleva aviso ni dice qué líneas son de cada una |
| `Logic/psp/sonido.c`, la lectura de las tablas del banco y el nivel de una voz | Siguen a `REPO/port/src/gs/snd_se.c` | La misma situación que el anterior |
| `Logic/construir.sh`, las opciones de compilación del código del juego | De `REPO/port/psp/build.py` | Sin aclarar |
| `Logic/psp/sonido.c`, los descodificadores y el mezclador; `Scripts/exportar_menu.py`, `Scripts/probar_ppsspp.ps1` y `Scripts/comparar_pcsx2.ps1`, lo indicado en la tabla de arriba | `RemakePSPAlpha` | Sin aclarar: no se ha encontrado una licencia en ese proyecto |
| `../Online/aemu/` (programas, licencia y fuentes) | aemu y aemu_postoffice, de Kethen, Coldbird y colaboradores: `../Online/aemu/CREDITOS.md` | GPL-3.0 o posterior; aemu_postoffice, GPL-3.0. Sin cambios |
| Lo que `../Conversor/empaquetar.sh` pone en el programa de Windows | Python (PSF), NumPy (BSD), Pillow (MIT-CMU), FFmpeg de gyan.dev (GPL v3) y DejaVu Sans, sin cambios | La de cada uno, en el paquete |
| Lo demás de `Logic/` y `Scripts/` | Escrito para este proyecto | Sin aclarar |

No se ha copiado nada de `REPO/port/psp/exc/` ni de `REPO/port/third_party/sandstone_prof`.

## Sonido: de dónde sale cada cosa y qué es aproximado

| Qué | Fuente |
|---|---|
| Volumen y desvanecido de música y voces | `Adx_CalcOutVol`, `Adx_FadeOutStep` y `gAdxChannelGainTbl` |
| La música estéreo se oye en el centro | `Adx_SetPan` pone los dos canales en 0, y `adxt_SetOutPan` (ELF, 0x273ED8) guarda ese valor sin separarlos |
| Estados de una voz | Los de ADXT: 1 pedida, 2 preparada, 3 se oye, 4 y 5 acabada. El 3 y el 5 cambian al ritmo de los bloques (23 ms). Si el archivo no existe o está mal, 5; si la tarjeta deja de responder más de cuatro segundos, 0 |
| Volumen de los efectos | `Snd_ScaleVolume`, y del banco, los volúmenes de la secuencia, la nota y el timbre (100 de 127 cada uno) |
| Qué muestra toca cada efecto | Las tablas del banco (`Sesq`, `Setb`, `Vagi`). La forma de leerlas, de `BT3_2026-11-30/repo/port/src/gs/snd_se.c` |
| Envolvente | La del banco, 0x80FF / 0x5FC0: todo el volumen al instante, sostenido, y corte inmediato. No hace falta calcularla |

Aproximado, porque depende de los programas del segundo procesador de la PS2, que no están descompilados:

- Los efectos llevan además una mitad, el máximo de una voz de la SPU2 según `snd_se.c`. Es lo que fija su volumen frente a la
  música.
- Un canal en el centro suena entero en los dos lados, y hacia un lado baja en línea recta (en los efectos, a potencia igual).
  En estas dos pantallas todo va al centro.
- El cambio de frecuencia es una interpolación lineal; la SPU2 usa cuatro muestras.
- Hay 32 voces para efectos, y si faltan se corta la más antigua. No se conoce el reparto del original.
- La escala de un bloque ADX se usa sin sumarle 1, como en ffmpeg y en el código de Rust; otros descodificadores lo suman. La
  diferencia es de unas pocas unidades de 32768.

## Lo añadido en los ajustes de la PSP (2026-12-25)

- `depura_letra.h`: la fuente msx de pspsdk (`src/debug/font.c`, licencia BSD), la misma que escribe `pspDebugScreen`.
- `ajustes_titulo.h` y `ajustes_letras.h`: dibujados con DejaVu Sans Bold (licencia libre). `ajustes_letras.h`, `ajustes_letras_video.h` y `ajustes_letras_versus.h` usan `labelart.py`, del port de Vita (AGPL-3.0).
- `memoria64.c`: escrito aquí; lo que hace MEMSIZE se ha leído en ARK-5 (GPL), sin copiar código.

## Lo añadido el 28-12-2026

- `repeticiones.c`: los flujos son los de `sys/mcflow_a.c`; el archivo, escrito aquí.
- `escena3d.c`: `battle/view_b_d.c` (ShenScene) y `battle/view_a_d.c` (ChrView). Los datos salen del disco de cada uno con `exportar_escenas3d.py`.
- Las letras de «Movies», «Full», «Subtitles» y «Big» están compuestas con las que ya había en `ajustes_letras.h` (`Scripts/letrero_de_letras.py`).

## Los idiomas (30-12-2026)

- `Idiomas/<código>/*.txt` (es, pt, de, fr, ru, ja, hi): traducciones hechas por Claude. Cada línea lleva la suma del texto inglés, no el texto; `propios.txt` sí lleva el inglés, porque es el que añade el port.
- `Scripts/dibujos_idioma.py`: escrito aquí. La forma de las letras es de DejaVu Sans (licencia libre); en japonés e hindi, de Yu Gothic y Nirmala UI, del Windows de cada uno. Y los colores salen de la textura del disco de cada uno.
- `letras.bin` (`Scripts/letreros_idioma.py`) se dibuja con `labelart.py`, como `ajustes_letras.h` (AGPL-3.0).
- `Scripts/letras_idioma.py`: escrito aquí. `fuente.bin` y `letra_*.bin` son letras ya dibujadas con esas fuentes (y Segoe UI para el ruso): no se comparten, ni las fuentes tampoco.
- `data/idiomas/` y `BT3Assets/idiomas/` llevan texturas y guiones del juego: no se comparten.
