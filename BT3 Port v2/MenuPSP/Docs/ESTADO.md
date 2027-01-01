# Estado del menú

Fases 0 y 1 hechas y medidas en la PSP real. La fase 2 (opciones y guardado) está hecha, y en la consola se ha probado una primera versión
(38b4d92) y la corregida (ccae8df). **Falta en la consola**: dormirla mientras guarda, abrir después de apagarla del todo, el arranque corregido sin
partida, los reintentos de lectura de las pantallas al despertar, el mensaje de falta de memoria y `traspaso.malo`.

## Fase 0: salto entre programas

Cerrada el 2026-12-23 en la PSP real: 20 de 20 vueltas, 40 saltos, todos con `sctrlKernelLoadExecVSHMs2`. El negro de cada salto dura
alrededor de 1 s, **a ojo del dueño**: el registro no pudo medirlo, porque `sceRtcGetCurrentTick` devuelve 0 en su consola y todos los
tiempos salieron 0. Por eso el menú no usa `sceRtc*` para nada. El formato del archivo: `Docs/TRASPASO.md`.

## Fase 1: título y menú principal

Medida en la PSP real el 2026-12-23 con la compilación 401145e. El tope es 16 600 µs de CPU y otros tantos de GE.

| | Cuadros perdidos | CPU, peor | GE, peor |
|---|---|---|---|
| Título | 0 de 1 388 | 8 493 µs | 5 278 µs |
| Menú principal, uso normal | 0 de 1 676 | 11 909 µs | 6 426 µs |

- El uso normal anotado fueron unos **35 segundos, no los cinco minutos previstos** en la guía.
- Dormir y despertar con música: siguió sonando (2 reaperturas, 0 huecos). El dueño confirmó que la imagen se ve bien al
  despertar. HOME, bien.
- Cargas, de 172 a 248 ms. Memoria libre, 5 575 KB, sin cambios de una pantalla a otra.
- Comparación de las maneras de dibujar, con el menú quieto; GE de media: 15 146 µs antes, 5 496 con todas las técnicas. Por
  separado: letras 14 030, columnas 9 295, sin lo transparente 12 357 y VRAM 13 801. No mezclar lo opaco no ganaba nada (15 160) y se
  quitó.

## Fase 2: opciones y guardado

- **Partida**: `ms0:/PSP/SAVEDATA/BT3MENU0000/`, escrita con la utilidad de la PSP sin su ventana (`Logic/psp/guardado_psp.c`). Junto al EBOOT queda
  `partida.bak`, la copia que se usa si un corte deja la otra a medias (`respaldo.c`). El juego la ve como su tarjeta de memoria
  (`tarjeta.c`), y los flujos y mensajes son los originales (`sys/mcflow_a.c`).
- **Arranque**: comprueba la Memory Stick, carga la partida si la hay y enseña los seis logotipos. Al volver de un combate no pasa nada de eso, y
  vale la partida del traspaso.
- **Opciones** (modo 62): la pantalla original, con los botones de la PSP. Lo que el combate leerá está en `Docs/TRASPASO.md`.
- **Guardado en la PSP real** (2026-12-23, `guardado-prueba`, tres veces): todo en PASS, también recuperar la copia (la utilidad da 0x80110306 con la
  partida dañada). Guardar tarda medio segundo y leer 0,2, sin perder ningún cuadro, y quedan 5 484 KB libres.
- **Menú en la PSP real**, versión 38b4d92: opciones, CPU media 8 274 µs y GE 3 722 (peor 5 222); 9 cuadros de 3 100 por encima de 16 600 y 12
  perdidos (0,4 %). Memoria libre, 5 214 KB. El aviso del arranque se quedaba parado 1,7 s: medir el sitio libre de una tarjeta de 32 GB. Las dos
  cosas se corrigieron después.
- **Menú en la PSP real**, versión ccae8df: al abrir carga la partida (0,2 s) sin perder ningún cuadro. Opciones, 1 538 cuadros: ninguno perdido, CPU
  media 8 263 µs, 3 por encima de 16 600 (el peor, 21 105, es de los dos últimos, con el menú de HOME dentro; de los otros dos no se sabe cuáles
  son), GE peor 4 207. Memoria libre, 5 208 KB. Con partida no se mide el sitio libre: ese arreglo no se ha visto aún en la consola.
- En PPSSPP, ya corregidas, las opciones gastan de media 2,9 ms de CPU y 5,8 en el peor cuadro; el menú principal, 1,7 y 3,8 (y en la consola ese menú llegaba a
  11,9 ms antes de los últimos ahorros). El tiempo del GE solo lo puede decir la consola.
- Heap del juego: 10 712 KB libres de 16 384 en las opciones, el punto más alto. Carga: 5,2 MB.

## Añadido el 28-12-2026 (escrito por Claude; solo PPSSPP, nada en la consola)

- Todos los modos abren la pelea de verdad y recogen su resultado. Los rivales en cola van en el traspaso.
- Repeticiones: las siete ranuras, cada una en un archivo de `repeticiones/` (`repeticiones.c`, `tarjeta.c`).
- Sala de «1P VS 2P» por ad hoc. Compara el estado de las dos consolas cada 32 cuadros y sale si no coincide.
  Desde el 29-12-2026 va dentro de Versus Menu (`versus.c`, `menu_g_c.c`): «1P VS 2P» pregunta antes Local u Online, y la sala usa las placas de los tipos de pelea.
  Desde el 30-12-2026, Online también: salas con código, por un servidor ad hoc con repetidor (`RemakePSPAlpha/Docs/port/EN_LINEA.md`). Jugado entre una PSP-1000 y PPSSPP el 30-12-2026.
  Online tiene partida rápida, crear, explorar y sala privada, y busca el servidor más cercano (`linea.c`, `red_adhoc.c`). El heap son 13 + 3 MB, y los 3 se prestan al wifi (`memoria.c`). Sin probar en la PSP real.
- `escena3d.c`: los dragones de los deseos y el visor de personajes. Necesita los datos de `generar_todo.sh escenas3d` (12 MB); sin ellos, las pantallas
  quedan como antes. El búfer de profundidad ocupa parte de la caché de texturas mientras hay una escena: **es lo primero que mirar en la consola**.
- «Text» en los ajustes (30-12-2026): el juego en ocho idiomas (`idioma.c`, `Idiomas/`, `sh generar_todo.sh idiomas`). Detalle en `RemakePSPAlpha/Docs/port/CAMBIOS.md`.
  Un letrero más largo que el del disco necesita su rejilla OCU1 al día (`dibujos_idioma.py` la rehace): si no, en la PSP sale cortado, y en las pruebas del PC no se nota.
- «Movies» en los ajustes: pantalla completa (de serie) o 4:3. Desde el 29-12-2026 es «Intro», en la página «Video».

## Compilar desde una copia limpia

Hacen falta WSL con pspdev (`/etc/profile.d/pspdev.sh`), `gcc-multilib` y Python 3. Las órdenes, en WSL desde `MenuPSP/`:

1. Exportar los datos del juego, que no están en git: `python3 Scripts/exportar_menu.py`. Los deja en `BT3Assets/psp/assets/menu/`.
   Busca los dos archivos del disco junto a `MenuPSP/`; si están en otro sitio, con `--afs` y `--afs2`:
   - `PZS3US1.AFS` (pantallas y bancos de efectos): `../Source/respaldos/PZS3US1.AFS.original`
   - `PZS3US2.AFS` (música y voces; la música son 73 MB): `../PSP_prueba/BT3PSP/disc/DATA/PZS3US2.AFS`
2. `sh Logic/construir.sh menu` deja `BT3Assets/psp/EBOOT.PBP` junto a `assets/menu/`.

Pruebas:

| Orden | Datos que necesita |
|---|---|
| `sh Logic/construir.sh pc`, y después cada `Logic/salida/pc/prueba_*` | Los exportados: `prueba_archivos`, `prueba_dibujo`, `prueba_flujo`, `prueba_logica`, `prueba_opciones`, `prueba_recoloca` y `prueba_retorno`. Ninguno: `prueba_flash`, `prueba_guardado`, `prueba_mando`, `prueba_medidas`, `prueba_sonido`, `prueba_traspaso` y `prueba_trozos` |
| `python3 -m unittest discover -s Scripts/pruebas` | Los dos AFS |
| `sh Logic/construir.sh menu-prueba` | Ninguno |
| `sh Logic/construir.sh guardado-prueba` | El icono de la partida |
| `sh Logic/construir.sh comparar` | Los exportados, copiados junto a su EBOOT |
| `sh Logic/construir.sh salto` | Ninguno |

## Uso y registro

A la consola se copia la carpeta entera, `EBOOT.PBP` y `assets/`, dentro de `PSP/GAME`. A su lado el programa escribe `registro.txt` (el
de la vez anterior queda en `registro_anterior.txt`). Al dejar cada pantalla y al salir se anotan, de una vez, la media y el máximo de la CPU y
del GE, en qué cuadro fue el máximo y cuántos pasan de 16 600 µs; aparte, los cuadros que coincidieron con una lectura de la tarjeta y los
fundidos; y además los cuadros perdidos, el tiempo de carga y la memoria libre. No se escribe con la imagen en movimiento, porque cada
línea cuesta un cuadro. Lo último que se mide antes de salir lleva dentro el menú de HOME.

Con un archivo `medir.txt` junto al EBOOT, el menú principal compara las maneras de dibujar (las técnicas de `Logic/psp/dib_ge.h`, una
a una y todas): dos rondas de 300 cuadros, con el menú quieto y una sola vez por ejecución, con una marca naranja en la esquina. Al
acabar escribe una línea por manera, la marca se pone verde y las medidas empiezan de cero. Para cerrar la fase valen las de «USO NORMAL»;
las de «COMPARANDO», no. Sin el archivo se usan siempre todas las técnicas.

Disposición: `Logic/psp/anclajes.c`, una tabla por pantalla. `Logic/salida/pc/prueba_logica --clips` lista los clips; `--pinta` guarda
cualquier cuadro de una animación como imagen, sin emulador. `sh Logic/construir.sh comparar` hace un EBOOT que dibuja el juego con y
sin las técnicas y compara las dos imágenes. Comparación con el original: `Docs/PANTALLAS.md`.

Probar en PPSSPP: `Scripts/probar_ppsspp.ps1`, con pulsaciones y capturas; con `-Audio` guarda lo que suena.

Sonido: `Logic/psp/sonido.c` (descodificar y mezclar) y `sonido_psp.c` (hilos, altavoz y tarjeta). En el registro, cada pantalla
anota lo que ha sonado, lo que tarda el mezclador, los «huecos» (trozos de 256 muestras en que la tarjeta no llegó a tiempo) y
las veces que el altavoz se quedó sin nada («tarde»). Un archivo de sonido que falta se anota una vez y no suena.
`Logic/salida/pc/prueba_logica suena <archivo.wav>` guarda lo que suena del título al menú, con la vuelta de la música.

Cada operación de la partida deja una línea en el registro (qué, resultado, milisegundos, memoria libre mínima y código de la utilidad), al dejar
la pantalla o al salir. «DE LA COPIA» quiere decir que la partida estaba dañada y se ha usado `partida.bak`.

Prueba del guardado: `sh Logic/construir.sh guardado-prueba`, y abrir `Logic/salida/guardado-prueba/EBOOT.PBP` dos veces. Usa su propia partida,
`BT3MENU9999`. En PPSSPP, `Scripts/probar_ppsspp.ps1 -Programa "Logic\salida\guardado-prueba"`.

Vuelta de un combate: `traspaso.bin`, junto al EBOOT (`Logic/psp/retorno.c`, `Docs/TRASPASO.md`). Si no sirve, pasa a llamarse
`traspaso.malo`.

Si la tarjeta no responde, una pantalla lo intenta durante 4 s antes de rendirse; un archivo que falta o mide otra cosa se dice en el
momento. La falta de memoria tiene su propio mensaje, con lo pedido y lo libre, y en el registro, además, la pantalla.

Prueba del dibujo: `sh Logic/construir.sh menu-prueba`, copiar el EBOOT a una carpeta de `PSP/GAME` y abrirlo. Deja
`resultado.txt` a su lado, con PASS o FAIL en cada comprobación.

## Fase 3: el combate

Empezada el 2026-12-24 por el duelo de uno contra la consola (Duel, «1P VS COM», «Single Battle»). **Solo se ha probado en PPSSPP.**

- **Dos programas.** El menú cierra el sonido y el GE, deja la pelea en `traspaso.bin` y abre `COMBATE.PBP`; al acabar, el combate escribe el resultado y
  abre el menú, que sigue en la selección de personajes. Se abre siempre «BT3 Menu».
- **El combate** es el de `RemakePSPAlpha`, que no se toca: `sh Scripts/construir_combate.sh` hace una copia, le pone los cambios de
  `Scripts/parche_combate.py` y `Logic/combate/traspaso.rs`, y deja `BT3Assets/psp_combate/COMBATE.PBP`. Si una versión nueva del combate ha cambiado uno de los
  sitios del parche, se para y dice cuál.
- **Dónde va en la consola**: `COMBATE.PBP`, en la carpeta del combate, junto a su `EBOOT.PBP` y sus `assets/`, que usan los dos. El menú busca
  `BT3COMBATE` y `BudokaiTenkaichi 3 Dev` al lado de la suya (`Logic/psp/combate.c`).
- **Pasa al combate**: los dos personajes, su forma y su traje, el escenario, la música, el nivel exacto de la consola, el límite
  de tiempo, el presentador y las opciones (los dos volúmenes, mono, botones, cámara, temblor e idioma de las voces). **No pasa todavía**: los objetos
  (Custom).
- **Pantallas de carga** (`Logic/combate/pantalla_carga.rs`, de `sys/loading.c`): Goku come, Vegeta entrena o Gohan saca espadas, pulsando X; nunca la misma
  dos veces seguidas. Van en su propio hilo mientras el principal carga. Con todo cargado se funden a negro en 1 s, y solo entonces empiezan la
  pelea y la música. Las imágenes van dentro de `COMBATE.PBP`; las saca `Scripts/exportar_carga.py`.
- Al saltar, cada programa deja la VRAM en negro: antes se veía un instante un menú anterior.
- En PPSSPP con aceleración, los cruces entre los planos de la entrada enseñan restos de otro cuadro: el combate lee la pantalla con la CPU. Con
  `-Software` salen bien.
- **Sigue simulado**: equipos, DP, COM vs COM, la historia (menos la saga Saiyajin y otras diez peleas: la lista, en `TRASPASO.md`), torneo y los demás modos, y también el duelo si el combate no está instalado o le falta un
  personaje o el escenario. El motivo se anota en `registro.txt`.
- START abre el menú de pausa original, con la lista de técnicas; de él, y del menú del resultado, se vuelve a la selección de personajes, al menú
  del duelo o al principal.
- Si el salto falla, sale un aviso y hay que volver a abrir el menú: el sonido no puede arrancar otra vez.

También queda que la falta de un archivo devuelva al menú principal (apartado 10 del diseño) y revisar las marcas de la rejilla de escenarios
(`Docs/PROCEDENCIA.md`).

## Pantallas

| Pantalla | Modo de `gProgress` | Estado |
|---|---|---|
| Primer arranque | (antes del título) | Lógica original, completa: comprobar la tarjeta y logotipos. Con el vídeo de apertura |
| Título | 1 | Lógica original, completa |
| Vídeo de introducción | 2 | `intro.pmf`; START lo salta |
| Menú principal | 4 | Lógica original, completa |
| Combate de demostración | (desde el título) | Se salta y vuelve al título |
| Dragon History | 6 a 10 | Lógica original, completa, con el vídeo final |
| Ultimate Battle | 13 a 30 | Lógica original, completa. Disc Fusion, siempre abierto (decisión del dueño) |
| Dragon World Tour | 33 a 35 | Lógica original, completa |
| Duel | 38 a 41 | Lógica original, completa. «1P VS 2P» se ve apagado: no hay segundo mando |
| Ultimate Training | 44 y 45 | Lógica original, completa |
| Evolution Z | 48 a 50 | Lógica original, completa |
| Data Center | 53 a 56 | Lógica original. «Replay» se abre, pero sin combate no hay repeticiones que ver |
| Character Reference | 60 | Lógica original. «View Model» no enseña el modelo 3D |
| Options | 62 | Lógica original, completa. «Vibration», «Screen Adjust» y «2P» se ven pero no se eligen. Cámara y temblor se guardan, y aún no hacen nada |
| Deseos del dragón | 70 | Lógica original. Sin el dragón en 3D: detrás se ve negro |

Todas están en el menú desde la rama `menus` (2026-12-23), probadas en el PC y en PPSSPP, y varias ya en la consola.

Cuando un modo empieza una pelea sale una pantalla propia, «Pelea simulada» (`Logic/psp/simulado.c`), donde se elige ganar, perder o
salir; desde la DBZ BT3 62 dice también por qué no se ha abierto el combate. Escribe el mismo resultado que dejaría el combate y el menú sigue por donde le toque. **Lo que se gana así queda en la partida.**

Colocación de las pantallas nuevas (`Anclajes_Modo`, `Logic/psp/bordes.c`): rótulo y mensajes, a los bordes; los guías, a su lado; los
adornos del paisaje, con las proporciones del fondo; lo demás, al centro. Lo que en la PS2 salía del borde de la pantalla se alarga hasta
el de la PSP, y lo que esperaba fuera sigue fuera. Con `BT3_CORTES=1`, `prueba_menus` dice qué se ve cortado, y con `BT3_ORIGINAL=1`
guarda las imágenes como en la PS2, para comparar. Visto en la consola el 2026-12-23: 60 FPS sin perder cuadros, GE 8 330 µs en el peor
(Duel), 3 379 KB libres; eso, antes de esta colocación.

## Sustitutos temporales

Están todos en `Logic/psp/faltantes.c`, agrupados por lo que los quita.

- Repeticiones: se preparan (`battle/battle_setup.c`), pero nada las graba ni las reproduce.
- Archivos comunes 2 y 3: sin exportar. El 4 (tablas de personajes y objetos), sí.
- Particiones del disco y pantalla de carga: se dan por cargadas.
- Modelos 3D de la enciclopedia y del dragón: `ChrView_*` y `ShenScene_*` hacen lo justo para que la pantalla avance.
- Los botones que salen dentro de los textos del entrenamiento son los de la PS2 (L1, L2, R1, R2), no los de la PSP.
- La máscara de recorte (`FLASH_QUAD_MASK`) tiene bordes duros: el GE no puede copiar el alfa de una textura al de la pantalla. La de los
  retratos en la elección de escenario sí es suave: se dibujan por tramos con el alfa ya puesto (`Logic/psp/bordes.c`).

## Datos

`Scripts/exportar_menu.py` exporta ahora unos 415 MB: 1 440 archivos entre pantallas, retratos, escenarios, ilustraciones, 3 418 voces y
la música. Las texturas de las pantallas nuevas se encuentran solas (`buscar_texturas`). Los retratos y escenarios que se piden moviendo
el cursor se leen en un hilo aparte (`Logic/psp/fondo_psp.c`).

## Paisaje de Duel (DBZ BT3 63, Claude para mofazz)

En Duel (modo 38), y sobre todo en «Battle Settings», las rocas y la hierba del fondo acababan en rayas a los lados. Son dos dibujos
sueltos de 512 x 256 encima del cielo: el cielo ya crecía con la pantalla (`ANC_LLENAR`), pero a ellos `alargar` les repetía la última
columna hasta el borde. `BORDES_DUELO` los dibuja con `ANC_LLENAR`, con las mismas proporciones que el cielo, y vuelven a encajar con él.

Mirado en PPSSPP con el programa de PSP: el menú de Duel y «Battle Settings». `prueba_logica`, 13 de 13; `prueba_flujo`, 10 de 10. No se
ha probado en una PSP de verdad.

## Retratos de Duel (DBZ BT3 62)

Los retratos `mc_single_chara*` se estiraban a lo ancho un 32 % para llenar su mitad (`ANC_REPETIR`). Ahora van con `ANC_LLENAR_ARRIBA`: el mismo ancho, con sus
proporciones, y lo que sobra se pierde por abajo, detrás de las placas. **Sin ver todavía en pantalla**: hay que mirar que ninguna cabeza quede cortada y
que nada de abajo se eche en falta.

## Consola en la pantalla de controles (DBZ BT3 62)

El dibujo del mando de PS2 (0x1C6, sección 1, textura 21:0) se cambia al exportar por la foto `consola.png`, que ha dado el usuario, algo aclarada y realzada
para que se distingan los botones. El menú la dibuja más grande que el mando, a un téxel por píxel de la PSP (`consola()`, `Logic/psp/bordes.c`):
la foto y el programa van juntos, y con un EBOOT anterior se vería pequeña y aplastada. Tiene su propia paleta y no
toca ninguna otra textura. Para poner otra foto basta con cambiar el archivo (PNG con el fondo transparente) y exportar solo esa pantalla (sin recompilar):
`python3 -B Scripts/exportar_menu.py --afs <PZS3US1.AFS> 0x1C6`. Pruebas: `Scripts/pruebas/test_consola_psp.py`.

## Vídeos

`Scripts/exportar_videos.py` convierte con ffmpeg `ZS3USOP.PSS` y `ZS3USED.PSS` a cuadros JPEG, con la mejor calidad del codificador, y copia
su música: 92 MB la intro y 264 el final. Con `--formato 4:3`, que es lo normal, la imagen va entera y los
lados se llenan con su luz desenfocada (lo pidió el dueño). Con `--formato 16:9` llena la pantalla sin deformarse: se cortan 44 píxeles por
arriba y otros tantos por abajo, y el logotipo cabe. El programa es el mismo para los dos. Los reproduce `Logic/psp/video_psp.c` con `sceJpeg`, que es como la PSP muestra su cámara; un
hilo lee medio segundo por delante.

En la consola (2026-12-24): 2 810 cuadros de 2 810, 8 524 µs de media y 11 187 el peor, sin esperar nunca a la tarjeta. `sceJpegDecodeMJpeg`
hace la imagen en dos mitades y **escribe 64 bytes de ceros de más detrás de cada una**, en todos los cuadros; PPSSPP no lo hace. De ahí
salían dos defectos:

- Una raya negra de 16 x 1 al principio de la fila 136. Los cuadros llevan 16 columnas grises a la izquierda, que no se ven, y cae ahí.
- La consola se colgaba al acabar: los de la segunda mitad caían en la cabecera del bloque siguiente del heap, y `Heap_Free` no salía de su
  bucle. Cada imagen lleva ahora 16 KB detrás, y el registro dice cuántos bytes se usan.

Arreglado y confirmado por el dueño en su PSP el 2026-12-24.

El programa de `construir.sh azar` imita esos bytes: con `modo.txt` a 9 pone tres segundos de cada vídeo, y sin los 16 KB se cuelga igual.

Antes se probó H.264 en un PMF con `sceMpeg`: en PPSSPP iba entero, pero la consola no dio ni un cuadro. El JPEG además se parece más al
original: 49,6 dB frente a 44,4 en doce segundos de la intro.

Mientras hace algo que podría colgar la consola (el primer segundo y el cierre) existe `assets/menu/video_en_marcha.txt`. Si está al ir a
poner un vídeo, no se pone; para volver a intentarlo, se borra.

## Ajustes de la PSP (2026-12-24 y 25)

En la primera página de Options, entre Controller y EXIT (desde el 30-12-2026; antes, en Controller, en el sitio de «Vibration», que ya no sale). El juego solo tiene cuatro
placas en esa página: la quinta es la 4 de una segunda copia de la película (`sQuinta`, `menu_x_c.c`). Escrito por Claude para mofazz; se guardan en `ajustes_psp.txt`, junto al EBOOT.

- Menus: 16:9 o 4:3 (`recoloca.c`, `gRec43`). Clashes: stick o □. CPU Level: Normal, Hard o Extreme. Hard y Extreme van por encima de Very Strong (`ia::NIVEL_DURO` y `NIVEL_EXTREMO` del combate; escrito por Claude). La página se abre con `fl_value_in`, que oscurece el fondo como las demás opciones. Filter: OFF, CRT o PS2 (`filtro.c`, igual que en la
  pelea). Clock: 222, 333 o 443 MHz (los 443, solo en la pelea y con ARK-5). Unlock All: guarda antes `partida_sin_todo.bin`, y OFF devuelve lo tuyo.
  Mods: `mods/<nombre>/menu/…` (`mods.c`); este los apaga todos. Uno a uno, en «Mods», en el menú principal (`menu_mods.c`, `mods_apagados.txt`).
- Username: el nombre para jugar en línea o ad hoc (`gAjustes.nombre`, línea `nombre=`), de 1 a 15 letras ASCII; al principio, el apodo de la consola. Se escribe con el
  teclado del sistema (`teclado_psp.c`, `sceUtilityOsk`), que avanza en el mismo gancho que la utilidad de guardar (`Dib_Utilidad`). Nadie lo usa todavía.
- 64 MB Mode: solo sale en las PSP-2000 y posteriores (`kuKernelGetModel`). Antes de saltar a la pelea pone MEMSIZE en el PARAM.SFO de `COMBATE.PBP`
  (`memoria64.c`; la clave la añade `Scripts/poner_memsize.py`). Con él, ARK-5 no deja dormir la consola. PPSSPP no lo mira al saltar de un programa a otro.
- Debug Info: la barra de FPS y memoria (`depura.c`), aquí y en la pelea (bit 8 de `reservado`). FPS en verde desde 55, en amarillo desde 30 y en rojo por debajo.
- **Video** (29-12-2026): una página propia (`ajustes_letras_video.h`, `generar_letras_ajustes.py --video`), con «Filter», «Blur» y «Menus», que estaban en la otra.
  - **De fábrica** (31-12-2026, a petición del usuario): Fidelity, con Blur en ON, filtro PS2, Map Quality en Auto y 64 MB Mode en ON. Auto: los mapas normales si la pelea tiene la memoria extendida (64 MB Mode en una
    PSP-2000 o posterior), y si no los ligeros; lo mira el combate al arrancar. En una PSP-1000, siempre Low: la fila se ve pero no se cambia, y no se avisa (`el_mapa`).
  - Preset (`preset=`): Performance, Fidelity o Custom. Los dos primeros ponen Framerate, Outline, Shadows, Aura, Glare, Blur, Effects y Quality (`poner_preset`); tocar
    cualquier fila de la página lo deja en Custom, que no cambia nada.
  - Pasan a la pelea en los bits 9, 10 y 13 a 20 (`Ajustes_Bits`, `poner_graficos` en `Logic/src/main.rs`; la lista, en `TRASPASO.md`).
  - Un archivo anterior toma lo de su preset, y si no cuadra con sus FPS o su desenfoque, Custom (`completar`).
  - Intro (`pelis43=`), también para el final: 4:3 (de fábrica) o 16:9, el mismo vídeo de 4:3 estirado al dibujarlo (`Dib_ImagenLlena`). Los vídeos se generan siempre en 4:3.
- Framerate: 60 (hasta 60) o 30 FPS, solo en la pelea (bit 9 de `reservado`; `poner_30` en `Logic/src/main.rs`): dos vblanks por cuadro, y por tanto siempre dos pasos.
- Blur (27-12-2026, encendido de fábrica): el escenario lejano, borroso en la pelea; los peleadores no (bit 10 de `reservado`; `Logic/src/graficos/lejania_ge.rs`).
- Auto Save (`autoguardado.c`, encendido de fábrica): donde el juego preguntaba si guardar se guarda sin ventana (`sMcQuick`, el guardado rápido de los ports de PC y de
  Vita), y un segundo después de entrar en cada pantalla, también al volver de una pelea, si la partida ha cambiado. Solo con una partida cargada o creada en esa sesión:
  quien empieza sin guardar no pisa la de la tarjeta. Visto en PPSSPP: guarda al volver, y «New Game» sin guardar deja el archivo igual. Con OFF, como en la PS2.
- **Guardar sin tirones** (29-12-2026): el dueño vio bajar a 20 FPS el menú de Duel al guardarse. Mientras se guardaba, cada cuadro esperaba al GE (`Dib_Utilidad`), y el hilo de la
  utilidad iba por delante del juego. Ahora la utilidad avanza entre dos cuadros, y al escribir su hilo va detrás. La línea «partida, escribir» del registro dice los cuadros
  perdidos. **Sin comprobar en la consola.** «Saving...» y «Saved» solo salen con Debug Info; «Auto Save failed», siempre.
- Las filas se desplazan de ocho en ocho, con «Back» siempre abajo. El título pasa a «PSP Settings» (`Ajustes_Titulo`, `ajustes_titulo.h`,
  `Scripts/generar_titulo_ajustes.py`), dibujado aquí: no lleva nada del disco.
- Los letreros van en una textura propia con la paleta de la del juego (`ajustes_letras.h`, `Scripts/generar_letras_ajustes.py`).
- El EBOOT ya no pide MEMSIZE=1: en la consola quedaban los mismos 23 MB libres, y así la memoria es la de siempre también para dormirse.
- Si el firmware tiene la CPU por encima de 333 MHz, la consola no se deja dormir (`poner_reloj`, `sistema.c`): ARK no baja antes, y se puede apagar.
- Sin comprobar en la consola: los filtros (lo que cuestan), los 443 MHz, los 64 MB, escribir un nombre y devolver los desbloqueos con OFF.

## Los datos, por carpetas (2026-12-25)

`rutas.c`: si existe `data/common/roster.bin`, `assets/menu/<archivo>` se busca en `data/menu/<tres primeras letras>/`, los vídeos en `data/movies`, la música en `data/music` y los
sonidos en `data/sound`. Si no, todo sigue en `assets/`. Los exportadores no cambian: `generar_todo.sh` ordena los datos al acabar de exportar (`organizar_datos.py --desde`).

## Probar los menús

- `prueba_menus` pulsa botones al azar 6 000 cuadros en 18 modos, con la partida nueva y con todo abierto.
- `prueba_menus <modo> <carpeta> "150 P X 60 P" todo` guarda imágenes de una pantalla concreta.
- `sh Logic/construir.sh azar` hace lo mismo en PPSSPP, desde el modo de `Logic/salida/azar/modo.txt`. No es para la consola.

## Defectos conocidos del original

No se corrigen. Los analizadores de memoria y de comportamiento indefinido (`-fsanitize=address,undefined`) no han dado
ningún aviso en las pruebas; estos salen de leer el código.

- Cada pregunta de «Default» en las opciones deja 6 KB del heap sin liberar (`Option_UpdateReset` crea otra ventana sin quitar la anterior).
- Restaurar los controles cambia `keyEdit`, y no `key`, que es lo que lee el combate, hasta pasar por Normal / Custom.
- `McCard_Checksum` da por buena una partida con una sola de las dos palabras de la suma mal. La capa de guardado comprueba las dos.
- `Rand_Next` no regenera las palabras 227 a 622 de su estado: no es un MT19937 completo.
- `Progress_Main` se queda en un bucle sin dibujar si el modo no existe. Este sí se cambia (`MENU_PSP`), porque cuelga.
- `FlashTl_TagPlace` coloca un clip con el nombre a `NULL`, y `FlashClip_Start` lo lee: en la PS2 lee la dirección 0;
  aquí fallaría. No ha ocurrido en las pruebas de estas dos pantallas.
- `Font_AllocCmd` no comprueba el límite de 120 textos en cola.
- `Sprite_SetScissor` incluye el borde derecho y el inferior, salvo cuando son los de la pantalla.
