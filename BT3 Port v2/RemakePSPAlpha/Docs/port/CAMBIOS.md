# Cambios del port

## El actualizador, en la aplicación de Android (02-01-2027; área: conversor)

- **Fila «Actualizar»**, solo en Android: se elige la carpeta del juego, enseña la versión que hay y la última, pregunta y cambia `EBOOT.PBP` y `COMBATE.PBP`. Mismas reglas que el de Windows.
- **`android/java`**: `Actualizador.java` (el motor) y `Descarga.java` (GitHub) no usan nada de Android; `Actualizacion.java` los une a la carpeta elegida. Si cambia una regla en `actualizador.cs`, hay que
  cambiarla también ahí: `android/pruebas/probar_actualizador.py` compara los dos, byte a byte.
- **La aplicación tiene ahora permiso de internet**, solo para esto y solo al pulsar Actualizar. Sin conexión usa el `BT3-PSP-Update.zip` que va dentro del APK (`--actualizacion`).
- El detalle, en el `CAMBIOS.md` del update 10.

## Conversores de Mac y Android y actualizador, experimentales (02-01-2027; área: conversor)

- Llevan la etiqueta «experimental» en la ventana, el LEEME y el nombre del archivo. El conversor de Windows no.
- `BT3-PSP-Update.zip` no cambia de nombre: el actualizador lo busca por él.

## Actualizador para Windows (01-01-2027; área: conversor)

- `Actualizador/`: cambia `EBOOT.PBP` y `COMBATE.PBP` de un juego ya convertido por los de la última release de GitHub, sin convertir otra vez.
- **Al publicar hay que subir `BT3-PSP-Update.zip`** (`hacer_paquete.py`, ver `Actualizador/PUBLICAR.md`). Si cambian los datos, `--datos nuevos`, y el actualizador pide convertir.
- El detalle, en el `CAMBIOS.md` del update 8.

## El APK del conversor, montado y probado en un emulador (01-01-2027; área: conversor)

- `Conversor/ventanas/android`: el APK se monta, se abre en Android 14 y convierte el disco entero en 35 minutos; el juego sale completo y arranca en PPSSPP. **Sin probar** en un teléfono.
- **`rapido.py`** busca `librapido.so` fuera de Windows: a un `rapido.so` en su carpeta, Python lo tomaba por el propio módulo. Rompía la conversión en Android, Termux y Mac.
- El detalle, en el `CAMBIOS.md` del update 7.

## Aplicaciones con ventana del conversor para Android y Mac, para montar (01-01-2027; área: conversor)

- **`Conversor/ventanas/`**: una sola interfaz (`interfaz/`, HTML sin imágenes del juego, 8 idiomas) para las dos. En Mac la abre `escritorio/ventana.py` con pywebview; en Android, un `WebView` (`android/java`).
  Las dos llaman a `convertir.py` y leen sus líneas `@P`, `@FIN` y `@ERROR`.
- **Android**: `montar_apk.py` hace el APK sin Gradle, con Python 3.13, NumPy 2.6.0, Pillow 11.0.0 y FFmpeg 8.1.4. No hay SciPy para Android: lo sustituyen `python/scipy/` y `c/distancias.c`. Tampoco semáforos entre
  procesos: los sustituye `bt3_procesos.py`. De la ISO, `Iso.java` saca solo los siete archivos que hacen falta.
- **Mac**: `montar_mac.py` hace el .app en un Mac, uno por procesador, con las mismas versiones que el conversor de Windows y firma «ad hoc».
- **`github/`**: los flujos que montan y abren las dos en GitHub Actions; los lanza el usuario. **`empaquetar_apps.py`** hace los dos zips.
- **`convertir.py`**: los idiomas se traducen de tres en tres solo si `tareas.hilos()` da para tanto. En un PC normal no cambia.
- **Ni el APK ni el .app están hechos**: al APK le falta el SDK de Android, cuyas licencias tiene que aceptar el usuario; el .app solo se puede montar en un Mac. Lo comprobado, en el `CAMBIOS.md` del update 7.

## Lanzadores del conversor para Windows, Mac y Android (01-01-2027; área: conversor)

- **`Conversor/lanzador.py`**: el conversor sin ventana. Pregunta el disco y la tarjeta, llama a `convertir.py` y enseña el avance. Lo abren `Convertir por consola.bat` (Windows), `Convertir.command` (Mac)
  y `convertir.sh` (Android, dentro de Termux; no es un APK), en `Conversor/lanzadores/`.
- **`Conversor/empaquetar_otros.py`**: hace los tres zips desde el conversor de Windows ya montado. Puede llevar otros programas de la PSP, y a `COMBATE.PBP` le quita las imágenes de carga. Se para si ve datos del
  juego o rutas con el nombre del usuario.
- **Exportadores**: `tareas.hilos()` admite `BT3_HILOS` (Android usa 2) y mira la memoria también en Mac; `exportar_todo.py` solo usa `fork` en Linux. En Windows y en WSL no cambia nada.
- **Límites** en Mac y Android: sin sombras ni mapas ligeros, porque Blender y `comprobar.exe` son de Windows, y sin japonés ni hindi.
- **Probado**: una conversión completa en Windows con `Convertir por consola.bat`; el juego sale completo y arranca en PPSSPP. **Sin probar**: los de Mac y Android. El detalle, en el `CAMBIOS.md` del update 6.

## Fallos de juego de las issues 1, 6, 7 y 8 (01-01-2027; área: combate, historia, efectos, menú)

- **Final de Cell contra Gohan (pelea 12, issue 8)**: no había choque de rayos. Eran tres fallos.
  - El guion fuerza las dos definitivas a la vez (`BtlFacade_ForceActions`) y `guia.rs` las pedía con el mando de cada uno. El que entraba una actualización antes paraba el tiempo (flag 0x125) y el otro
    se quedaba de pie sin lanzar. Ahora `Batalla::forzar_tecnica` las empieza en la misma actualización, cuando los dos pueden (`a_la_vez`).
  - Los disparos de clase 9 (`EftRushShot`, subtipo 8: las definitivas de Teen Gohan SSJ2 y de Goku (Early)) no entraban en `EftDet_ClashPass`. `EftHit_ClashTech` admite el subtipo 8. Ahora
    `Ranuras::bolas` los registra, y durante el choque los lleva `EftStruggle`.
  - Los objetos que el guion pone a los dos lados en la misma actualización: el segundo pisaba al primero. Los guiones 2, 6 y 12 lo hacen.
  - Al empezar una escena se quitan también los disparos de la batalla; antes solo sus efectos.
- **Técnicas que hacen daño sin verse (issues 1 y 7)**: las texturas de un especial se leen al lanzarlo. Tras tres fallos seguidos, en menos de una décima, no se volvían a pedir y ese lado se quedaba sin dibujo
  hasta cambiar de forma o de pelea. Ahora se siguen pidiendo, cada vez más espaciado (`arena::Reintento`), y cada fallo deja una línea en `registro.txt`.
- **Choques con □ (issue 6)**: el ajuste funcionaba, pero el aviso pedía girar el stick. Ahora enseña □. En los cruces 0xFB / 0xFC, que piden un botón, □ se descartaba: era imposible acertar cuando lo pedían.
- **Guardar en el menú (issue 6)**: no se ha reproducido. Si la utilidad falla al escribir con la prioridad baja (la de «Guardar sin tirones»), se repite una vez con la de antes. El registro dice «al segundo intento».
- **La música se cortaba al guardar (issue 7)**: la música guarda el doble (4,8 s, 63 KB más), y antes de escribir se espera hasta 1,5 s a que tenga de sobra.
- **No es un fallo**: la Genkidama de Goku (Early) contra un mono gigante. Su técnica agarra y no lleva el bit 0x8000000, así que `BtlColl_GuardRush` la anula, como en la PS2.
- **Pruebas**: `choque_boton = si` en `pruebas.txt`.
- **Probado**: simulador y PPSSPP (detalle en el `CAMBIOS.md` del update 5). **Sin probar**: la PSP real.

## Se quitan las reglas antiguas de fusión (01-01-2027; área: documentación)

- Borrados `CLAUDE.md`, `00_IMPORTANTE_LEER_ANTES_DE_FUSIONAR.md` y `REGLAS_DEL_PROYECTO.md` de `RemakePSPAlpha/`: ya no hay zonas protegidas.
- Quitadas sus referencias en los LEEME e instrucciones. Las menciones en entradas antiguas y comentarios quedan como historial.

## Personajes que no se veían con un disco modificado (31-12-2026, escrito por Claude a petición del usuario; área: datos, conversor)

- **Fallo**: con «DBZ BT3 VL Final», 16 personajes (3 a 8, 10, 11, 18, 34 a 36, 38, 51, 52 y 57; por ejemplo, Goku GT) salían sin modelo, técnicas ni animaciones. `paquetes.rs` admitía 48 archivos por paquete y el conversor, al añadir
  las sombras de Blender, hacía algunos de hasta 55. Un paquete con más de los que caben no se lee. Con el disco original hay 47 como mucho: no pasaba.
- **Arreglo**: 64 (`DENTRO` de `paquetes.rs` y de `pack_data.py`, `EN_PERSONAJE` de `paquete.c`). `pack_data.py` da error si un personaje tiene más, en vez de hacer un paquete que el juego no lee. Cuesta 2 KB.
- **Probado** en PPSSPP con ese juego: los 16, lanzando una técnica en City Ruins, y Goku GT con sus cuatro trajes y a las tres horas del día. Simulador, 620 de 620. **Sin probar** en la PSP real.
- Instalado en el juego de `RESULTADO` y en el conversor; lo anterior, en `RESPALDO_PSP_2026-12-31_antes_de_los_paquetes`.

## El conversor hace las sombras y los mapas ligeros, con un Blender reducido (31-12-2026, escrito por Claude a petición del usuario; área: conversor)

- **`Conversor/reducir_blender.py`**: de Blender 5.0.1, solo lo que usan sus mallas (Decimate, bmesh, mathutils), sin ventana: 465 MB de 920. Todos los archivos son los originales. Decimate está dentro de `blender.exe`, que no arranca sin
  las bibliotecas de vídeo, sonido, Cycles y USD. Con otras vacías en su lugar bastaban 160 MB, pero Windows Defender tomó una por un virus (`Wacatac.C!ml`): **no volver a hacerlo**. El guion comprueba que un Decimate sale idéntico al
  del Blender entero. Lleva sus licencias (GPL 3) y dónde está el código fuente.
- **`Conversor/ligeros.py`**: lo mismo que `sombras.sh`, `blender_todos.sh` y `montar_todos.sh`, sin WSL y con cada paso guardado. `convertir.py` lo llama; si falla, lo dice en el registro y el juego usa lo normal. Los guiones que hacen las formas no cambian.
- **Comprobado** con el disco original: las 732 sombras y las 35 mallas de los mapas ligeros, idénticas byte a byte a las instaladas. Las texturas ligeras solo cambian donde ya cambian las normales (los modelos de lejos).
- **Tiempo** en un PC de 8 hilos: 4 minutos las sombras y menos de 3 los mapas. Al repetir, nada.
- **Probado**: la conversión con el programa entero (sin ventana), y cuatro peleas en PPSSPP con las sombras de Blender y los mapas ligeros puestos (5, 19, 22 y 31). Con un Blender que no arranca, la conversión sigue. **Sin probar**: en un PC sin Blender
  instalado, en uno de cuatro núcleos y en la PSP. Instalado en el conversor de `RESULTADO` sin `empaquetar.sh`, que tampoco se ha ejecutado con lo nuevo; lo anterior, en `RESPALDO_CONVERSOR_2026-12-31_antes_de_blender`.
- **Sigue sin hacer**: los modelos de lejos de `Scripts/lejanos` con sus sombras, las caídas ya hechas (`roturas`) y el hindi. El juego funciona sin ellos.

## Online: cambiar de servidor a mano con R (31-12-2026, escrito por Claude a petición del usuario; área: menú, Online)

**Compilado e instalado** en el juego de `RESULTADO` y en el conversor. Lo anterior, en `RESPALDO_PSP_2026-12-31_antes_de_cambiar_servidor`.

- En el menú de Online y en la lista de partidas, «Change server (R)» («Cambiar servidor (R)» en español). R abre los servidores que contestan, por ping, con «Automatic» el primero, que es como hasta ahora.
- Con uno elegido, crear, buscar y la partida rápida son solo en ese. Entrar con un código sigue yendo al servidor del código, y al volver al menú se vuelve al elegido. Si el elegido no contesta, se usa el más cercano.
- Se guarda en `ajustes_psp.txt` (`servidor=<letra>`), porque el menú arranca de cero después de cada pelea. En PPSSPP no se puede cambiar desde el juego: R dice dónde se hace.
- `linea.c`, `ajustes.c`, `ajustes.h` y los `propios.txt` de los siete idiomas. Prueba nueva en `prueba_sala.c` (dos consolas eligen el mismo a mano), **sin ejecutar**: pide Linux.
- **El rótulo y el servidor actual con su ping** van al pie del panel: arriba, donde estaba el ping, los tapaba la barra de «1P VS 2P».
- **Probado en PPSSPP**, en inglés y en español: el rótulo, el aviso de que ahí se cambia en sus ajustes y, con pings inventados, la lista, elegir uno, que se guarda y que se crea la partida en él. **Sin probar**: en la PSP, con servidores de verdad.
- **`construir.sh`**: el pspdev del 3-12-2026 dejaba tres funciones de `sceNetInet` fuera de sitio («stubs out of order»), también con el código de antes. Se piden por adelantado, como `sceUtilityGetSystemParamInt`; ya no avisa.
- **Textos**: `texto.bin` de seis idiomas (y `fuente.bin` del japonés), puestos en el juego. En hindi, los seis textos nuevos salen en inglés: aquí no se pueden componer sus letras.
- **El conversor, entero**, con el disco original: 8 minutos, sin errores, y `comprobar_juego.py` lo da por completo; cuatro peleas en PPSSPP. Sigue sin hacer las mallas de sombra (`*_suelo.bin`), los mapas ligeros, las caídas ya hechas ni el hindi.

## La llama del cohete de Mr. Satan y la vista bajo el agua (31-12-2026, escrito por Claude a petición del usuario; área: efectos, escenario)

Comprobado en el código de `SLUS_216.78`, desensamblado. Archivos nuevos: `efectos/propulsor.rs`, `graficos/agua_ge.rs`.

- **Propulsor** (`BtlFx_UpdateCharaFx`, 0x1D1298; `EftCharaFx`, 0x174220): un conjunto de emisores pegado al cuerpo en vuelo y fuera del agua. Lo llevan Mr. Satan (dos llamas, a 1,5 unidades del nodo 0x38) y las dos máquinas de Pilaf
  (152 y 153). Datos: `c<N>_jet.bin`, la entrada 9 de r5 (`export_psp_efectos.py`), 28 KB como mucho, que solo se apartan con ellos. **Simplificado**: las peticiones 0x3A y 0x3B (encender y apagar por acción) van por grupos de acciones.
- **Bajo el agua** (`GfxWater_Draw`, 0x109324): con la cámara por debajo del nivel, la escena se vuelve a dibujar en una rejilla de 10 x 6 que ondula, con el color de la lista 0x90 del escenario (2, 10, 11, 12, 14, 22 y 33). Es lo que
  oscurece a los luchadores. El HUD queda igual. La copia usa la memoria de la profundidad, que se borra después: no gasta VRAM. **Sin portar**: `StgDepthTint_Draw`, que solo tiñe el fondo según la distancia.
- **Choque de rush contra rush**: ya estaba (0xFA). Probado con 18 técnicas: empieza en 17, con su icono del stick. La otra, Hell Flash (tipo 10), tampoco lo tiene en la PS2. El segundo tiene que lanzar el suyo después de la
  presentación del primero, que lo para (ahí no se lee el mando), y antes de que lo alcance.
- **Probado**: simulador, 620 de 620; en PPSSPP, con fotos, los mapas 2, 10, 11 y 22, Mr. Satan volando, en dash y saliendo del agua, y las dos máquinas de Pilaf. **Sin probar**: la PSP real, ni cuánto le cuesta la vista bajo el agua (dos
  pasadas de pantalla entera).
- **Instalado** en el juego de `RESULTADO` (`COMBATE.PBP` y los paquetes de 55, 152 y 153, ya con su llama) y en el conversor (el programa, `export_psp_efectos.py`, `convertir.py` y `juego_completo.txt`), sin `empaquetar.sh`: solo cambian
  esos cuatro archivos. Lo anterior está en `RESPALDO_PSP_2026-12-31_antes_de_las_llamas`. Comprobado: el juego está completo, y el conversor, con su Python, saca los tres archivos iguales y monta el mismo `COMBATE.PBP`. **Sin probar**: una
  conversión entera. La ISO de `RESULTADO/VL Final` sigue con el programa anterior. Dos consolas solo juegan juntas con el mismo programa.

## Ki en Max Power, ki blasts contra los rush y rayos de cerca (31-12-2026, escrito por Claude a petición del usuario; área: combate)

Comprobado en el código de `SLUS_216.78`, desensamblado (las direcciones van en los comentarios).

- **En Max Power bajaba el ki** al esquivar pagando, desvanecerse, aparecer detrás, tirar ki blasts en dash, en salto o cargados, aguantar o parar golpes y recuperarse. `BtlMember_SpendKi` (0x1CEC40) sin forzar no gasta nada en Max Power,
  y de sus llamadas solo son forzadas las técnicas y las habilidades que cuestan ki. En el port había sitios que restaban el ki a mano, y `rival::Rival` (quien encaja golpes) no miraba el modo. Ahora todos pasan por `Batalla::gastar_ki` o
  `Rival::pagar_ki`; fuera de Max Power, los primeros también vacían la barra a medio llenar, como en el juego.
  - Una técnica en Max Power sigue gastando ki y acabando el modo: es así en la PS2 (0x1CECA4). La transformación no toca ni el ki ni la barra (prueba nueva).
- **Un ki blast paraba los rush de técnica**, de los dos lados. `BtlColl_HitByBlast` (0x1CB6A0) sale sin daño ni reacción si quien lo recibe está en una técnica (0x105..0x132). El combo de □ sí se corta: sus animaciones no llevan el flag 0x100.
- **De cerca, el rayo acababa en el suelo sin dar al rival** (`Batalla::rayo_del_efecto`). El registro va de la cola a la cabeza (`EftBlast_AddHit`, 0x1556A4), y al salir la cola es el pecho. El port empezaba en la mano: un rival pegado quedaba
  detrás. Y los rayos de cápsula probaban el escenario desde la boca en cada actualización, cuando el juego solo prueba lo que avanza la cabeza (`EftDet_TestStage`, 0x1B0F78).
- **Sin portar**: un golpe que roba ki vacía la barra de Max Power del que lo recibe (`BtlMember_DrainKi`, 0x1CECC8); y al final de un golpe cargado, ya sin golpes por dar, un ki blast normal sí hace reaccionar (0x1CB87C).
- **Probado**: simulador, 619 de 619, con seis pruebas nuevas; cinco de ellas fallaban antes del arreglo. En PPSSPP, con el mismo `guion.txt` y el programa de antes: un ki blast cortaba el rush de Goku (Early) en el cuadro 60 y ahora conecta en el 67; un ki blast en dash en Max Power
  bajaba el ki a 95 440 y ahora sigue en 100 000.
- **Sin cerrar**: el usuario ve técnicas de cerca que acaban en el suelo y el rival, de pie, se libra. Los dos fallos de arriba dan ese resultado en pruebas hechas a medida. Lanzadas en PPSSPP a 1,5 m en cuestas de 23 mapas (unas 85
  técnicas de todas las clases, unos 135 combates), todos los rayos dan todos sus golpes. Las que no: fuera del ring del Torneo no se pierde vida (t49/06), un saliente más alto que Kid Gohan, el suelo de Islands que se rompe bajo
  Recoome, la mano de Dr. Wheelo, que queda por delante del rival, y el regalo de Hercule con el rival 2 m más abajo. Sin comparar con una grabación de la PS2. **Sin probar**: la PSP real.
- Instalado con la sección de arriba.

## El conversor admite el disco modificado «DBZ BT3 VL Final» (31-12-2026, escrito por Claude a petición del usuario; área: conversor, exportadores)

El disco lleva el mismo SLUS-21678, byte a byte: cambian los datos (1155 archivos de `PZS3US1.AFS` y 17 260 de `PZS3US2.AFS`). La conversión se paraba en la música del menú y dejaba fuera 48 trajes, sin decirlo.

- **`Scripts/extraccion/normalizar_disco.py` (nuevo)**: antes de exportar, deja los dos AFS como los del original. Con el disco original no hace nada. Pruebas en `test_normalizar_disco.py`, con archivos inventados.
  - **Audio**: 17 126 voces en estéreo pasan a un canal y 24 000 Hz, como las del original, y 41 músicas y efectos pasan de la cabecera ADX 3 a la 4, la única que lee `sonido.c`.
  - **Modelos**: 67 trajes usan trozos de una textura, o los píxeles de una con la paleta de otra. El juego lo admite (`MdlTex_RebaseChain`, 0x114860, resta el menor TBP y el menor CBP por separado); los exportadores no. Se leen
    montando la memoria de vídeo de la PS2 y se añaden como texturas enteras. Lo que el modelo no sube se toma de otro traje del personaje: ahí **no se sabe** qué enseña la PS2.
- **Exportadores**: `extract_model.origen` (de qué textura sale una añadida), que usan brillos y casillas. Labios y formas: si las pistas de dos trajes no coinciden, avisan y usan las del primero. `menu_batalla`: salta las líneas «!» sueltas.
  `exportar_todo.py`: un traje que está en el disco y falla sale en los avisos.
- **Conversor**: el espacio que pide depende del disco. Si a un disco modificado le faltan archivos de técnicas o de cámaras que sus datos ya no usan, lo anota y sigue (aquí, 6: Bardock y Raditz gran mono). Con el original siguen siendo un error.
- **Idiomas**: las traducciones se buscan por la suma del texto inglés, y este disco lo trae en español. `sumas_textos.txt` dice, por su sitio, qué suma iba en cada uno (sin ningún texto del juego). El idioma en que ya está el disco no se
  traduce: con «Español» se ven los textos del mod. Y las fuentes del archivo 5 se buscan por su tabla, no en una posición fija.
- **Kami's Lookout (5)**: `empaquetar.sh` no copiaba `laboratorio_ps2/impostor_templo` y el conversor se quedaba sin los edificios sencillos, con cualquier disco.
- **Probado**: conversión completa desde la ISO y desde la carpeta, con el mismo resultado (868 trajes; el original tiene 698). En PPSSPP, como PSP-2000: los 208 trajes nuevos o corregidos, cargados uno a uno; cuatro peleas entre CPU con
  técnicas; y del arranque a la primera pelea de la historia, con sus subtítulos. Con el disco original, 3034 archivos: solo cambia Kami's Lookout, por lo de arriba (y `ICON1` y la letra rusa, que ya salían distintos cada vez).
- **Sin probar**: la PSP real. En una PSP-1000, el traje 4 de Trunks (39 y 40) pide 700 KB, más de los 640 de su arena: si no hay sitio para un bloque aparte, saldrá sin la cara animada o sin el sombreado.
- `test_limites_psp.py` falla desde antes: `MODELO_MAX` ya no es un producto de enteros en `modelo.rs`.

## Los sonidos de los luchadores en las escenas a media pelea (31-12-2026, escrito por Claude a petición del usuario; área: sonido, historia)

**COMBATE.PBP lo lleva: el juego de `RESULTADO` y el conversor.** Los anteriores están en `RESPALDO_PSP_2026-12-31_antes_del_sonido_de_escenas`. Dos consolas solo juegan juntas con el mismo programa: hay que actualizar las dos.

- **Se veía**: en la historia, Vegeta cargaba ki en su escena (pelea 2, suceso 1) sin sonido.
- **Causa**: los sonidos se miran cuando `!bat.en_tick()`. El guion corre en el paso en que `en_tick` es verdadero; si ahí empieza una escena, los luchadores dejan de avanzar y se queda así hasta que acaba. No sonaba nada de ellos en
  ninguna escena empezada a media pelea. En la primera de cada pelea sí, porque empieza con `en_tick` falso.
- **Ahora** (`sonidos::toca_mirar`): en las escenas y las poses manda `paso_juego`, una vez cada dos pasos de 60 Hz. Peleando, como antes. En la primera escena se miraban en todos los pasos, el doble de lo debido.
- **Probado**: simulador, 613 de 613. En PPSSPP, la escena de Vegeta: el bucle 0x16 del rival arranca con la carga y para al acabar (visto en la memoria, con el audio apagado); con el programa anterior no arrancaba. Y las peleas 1, 2,
  4 y 14 enteras, con la vida del rival a 300. **Sin probar**: de oído, y la PSP real.
- **Compilado en Windows, sin WSL**: Rust `x86_64-pc-windows-gnu` y cargo-psp en el mismo commit, sin los colores de sus mensajes (`clap` sin `color`), que pedían un ensamblador que Rust no trae. Con `RUSTFLAGS=--remap-path-prefix=<carpeta del usuario>=/root`: sin eso, el programa lleva dentro el nombre de usuario de Windows.

## «Dragon Ball Z: Budokai Tenkaichi 3 Definitive»: nombre, ajustes de fábrica, técnicas forzadas e idiomas en el conversor (31-12-2026, escrito por Claude a petición del usuario; área: menú, historia, conversor)

- **Nombre**: el título del EBOOT, de la partida guardada, de la ISO y del conversor. La carpeta de `PSP/GAME` y la de `%LOCALAPPDATA%` del conversor no cambian, para no perder ajustes ni copiar el juego dos veces.
- **Ajustes de fábrica**: Fidelity con Blur en ON, filtro PS2, «64 MB Mode» encendido (en una PSP-2000 o posterior: mapas normales, y la consola no se duerme en la pelea) y «Map Quality: Auto» (bit 25 de `reservado`). Auto pone los mapas normales si la pelea arranca con la memoria extendida, y si no los ligeros. En una PSP-1000
  van siempre los ligeros, sin aviso y sin poder cambiarlo. Un `ajustes_psp.txt` que ya exista manda sobre todo esto, menos sobre el mapa de la PSP-1000.
- **Técnicas forzadas por el guion** (`guia.rs`): el rival se queda quieto hasta que la técnica impacta o acaba, y no 10 s. Kid Buu podía esquivar la Genkidama de la pelea 18. Y si el guion le da ki al rival mientras
  encaja un golpe (peleas 1 y 33), ya no se pierde.
- **Conversor**: genera los idiomas de «Text» (lleva SciPy, DejaVu y `labelart.py`). El hindi se queda fuera si Pillow no puede componer sus sílabas. Sigue sin generar lo que necesita Blender (mapas ligeros, modelos de lejos y
  sombras) ni las caídas ya hechas de los objetos rompibles (`roturas`, que necesita Rust): sin ellos el juego usa los mapas normales, los modelos de los exportadores y la física de siempre.
- **Conversor y `generar_todo.sh`**: aceptan `PZS3US1.AFS` de cualquier tamaño, para los discos modificados con el mismo SLUS-21678 (el latino). **Sin probar con uno.**
- **COMBATE.PBP** lleva todo lo de las secciones siguientes que decía «sin compilar».
- **Probado**: simulador, 612 de 612; pruebas del menú en PC, con las de los ajustes nuevos; y en PPSSPP, como PSP-1000 y como PSP-2000, del arranque a la pelea de demostración. **Sin probar**: la PSP real, los mapas
  normales con la memoria extendida (PPSSPP no la da al pasar del menú a la pelea) y la Genkidama contra Kid Buu.

## La espada de luz de Super Vegito y los rayos ya no salen cortados (31-12-2026, escrito por Claude a petición del usuario; área: efectos)

Zona protegida (`efectos/`, `ptcl.rs`), tocada a petición del usuario. **Sin compilar en COMBATE.PBP**, como la sección siguiente.

- **Causa**: el GE descarta entero el triángulo que se sale de su banda o cruza el plano cercano, y el juego lo recorta. En Beam Sword Slash (Blast 2) la espada acababa en un borde recto.
- `ptcl::si_no_cabe` recorta el cuadro en la CPU, con un color por extremo. Lo usan los dibujos que no lo hacían: cintas (la espada), cadenas, rayos, orbes y ráfagas; los trazos usan `dibujar_recortado`. `animado.rs` mira ahora también el plano cercano.
- **Partículas alargadas (forma 0)**: se recortan siempre. El juego descarta la que tiene una esquina muy lejos si no lleva la flag 2: esto **no es del juego**.
- **Ráfagas (`rafaga.rs`)**: sin prueba de profundidad, como `EftRay_DrawClipped` y `EftRay_DrawQuad2D`. Antes las cortaban el suelo y las rocas.
- **Plano cercano**: los trazos largos junto a la cámara también lo acercan (`ptcl::acerca_el_plano`); podía estar a 1 m y cortarlos.
- **Igual que en el juego**: los resplandores y explosiones se cortan contra el suelo. La punta de la cinta de la espada se ve recta un instante, tras el segundo golpe.
- **Probado** en PPSSPP, por software: Beam Sword Slash antes y después, y después Final Kamehameha, Galick Gun y la Ultimate de Goku SSJ4. Simulador, 612 de 612. **Sin probar**: el resto de técnicas y la PSP real, donde el recorte cuesta CPU.

## Las caídas de los objetos rompibles, ya hechas (31-12-2026, escrito por Claude a petición del usuario; área: escenario)

- **Antes** la consola calculaba en cada actualización la física de cada trozo (`destructibles::mover`) y, al dibujar, buscaba su cuerpo entre 128 o sacaba senos y cosenos de sus claves. **Ahora** lee su camino, guardado en
  claves de 12 bytes: `e<NN>_esc.bin`, versión 2.
- `sh generar_todo.sh roturas` (`Scripts/destruccion/hornear.sh`) las hace en el PC con el mismo código. Los trozos con claves del juego guardan esa animación; los rígidos, la física del port (no la de 10 subpasos del original, que
  nunca se portó), una por cada uno de cuatro rumbos del golpe. El rumbo exacto y la fuerza se ponen al leer.
- **Cambia**: el mismo objeto golpeado desde el mismo lado se rompe siempre igual (antes había azar), con un golpe muy inclinado en una cuesta un trozo puede quedar algo hundido o alto, y ya no hay tope de 128 trozos.
- **CPU en PPSSPP** (`ROTURA=1 LIBRE=600 sh prueba_city.sh`, tres objetos cada segundo y medio, media por vez, µs):

  | | City Ruins | | Rocky Area | |
  |---|---|---|---|---|
  | | antes | ahora | antes | ahora |
  | Paso, 30 veces por segundo | 281 | 2,7 | 383 | 1,8 |
  | Paso, el peor | 3751 | 17 | 3324 | 17 |
  | Poses, por cuadro | 124 | 102 | 191 | 134 |
  | Dibujo entero, por cuadro (con las poses) | 724 | 731 | 1383 | 1496 |
  | Trozos a la vez | 67 | 69 | 85 | 97 |

- Se apartan unos 6 cm de media de lo calculado. Memoria: de -132 KB (5) a +134 KB (1, 25 y 26).
- Un archivo de la versión 1 sigue con la física. **Al revés no**: un programa anterior no lee la versión 2 y se queda sin objetos rompibles. **Falta la PSP real.**

## El suelo de la Hyperbolic Time Chamber y la profundidad del humo, el vapor y las barreras (31-12-2026, escrito por Claude a petición del usuario; área: cielo, efectos)

Zona protegida (`cielo.rs`), tocada a petición del usuario. **Está en el código, pero sin compilar en COMBATE.PBP: ni el juego de `RESULTADO` ni el conversor lo llevan todavía.**

- **Hyperbolic Time Chamber (8)**: el suelo es transparente y debajo, a 10 m, van las nubes del cielo. El GE descartaba enteras las que cruzaban el plano cercano o su banda de guarda, y se veía un hueco en el suelo.
  `cielo::recortar_bajo` las recorta en la CPU (`Lote::bajo`, a menos de 60 m del centro). Simulado en los 35 mapas: solo pasaba en este, en el 35 % de las cámaras. Cuesta unos 0,7 ms de CPU en PPSSPP.
- **Humo, géiseres y barrera del límite**: se dibujaban después de las auras y las técnicas, que no escriben profundidad, y lo lejano salía por delante. Ahora van justo antes (`humo_del_escenario` en `main.rs`).
- **Barrera**: cada triángulo se recorta en la CPU (`pared_ge.rs`), porque el que cruzaba el plano cercano desaparecía.
- **Probado** en PPSSPP, por software: el hueco ya no sale y el juego sigue a 60 FPS. En las fotos con el aura delante de un géiser y de la barrera no se aprecia diferencia clara con lo de antes. Simulador, 612 de 612. **Sin probar**: la PSP real.
- **Kami's Lookout (5) y Outer Space (16), sin resolver**: el usuario ve mal la altura del suelo. En 900 puntos pisables de cada uno, el choque y lo dibujado coinciden; al caer al vacío se para a -55 m, el límite que trae el disco. No se ha encontrado la causa.
- **Conversor**: lleva el COMBATE.PBP de las 02:21 (sombras ligeras) y los guiones al día. No se ha compilado nada.

## Sombras ligeras de los luchadores, rehechas con Blender y sin agujeros (31-12-2026, escrito por Claude a petición del usuario; área: gráficos)

La del ajuste «Low». La detallada no cambia. Herramienta y detalles, en `Scripts/sombras/LEEME.md`; `sh generar_todo.sh sombras`.

- **732 modelos** (295 formas) traen la suya en `<modelo>_suelo.bin`: 957 mil triángulos en total antes y 1,05 millones ahora, +10 % como mucho en cada uno. Van en tiras: Goku (Early), de 3639 a 2443 vértices.
  Cinco objetos de técnica (`p148_r4`, `p151_r2`, `p55_k3`, `p55_r3` y `p90_r4`, de 22 a 63 triángulos) siguen con la de antes, que en ellos es igual o mejor.
- **Silueta**, contra el modelo entero y en 24 posturas: el error medio baja de 13,5 % a 2,8 % y los píxeles de agujero, de 11,7 a 1,6 por silueta. Con el corte de alfa nuevo, en el suelo quedan 0,26 encerrados.
- **Programa**: `modelo::suelo_blender` las pone al cargar, en el sitio de siempre; sin archivo, o con otro modelo (mods), se calcula como antes. `lector.rs` las lee por adelantado. El corte de alfa de la página
  es 8 en vez de 127, solo con la ligera.
- **El conversor de Windows no las genera** (necesitan Blender): su juego lleva las calculadas.
- **Probado**: simulador, 609 de 609; en PPSSPP, seis luchadores con «Software Rendering». **Sin probar**: la PSP real, y la pelea abierta desde el menú.

## Sombras en el suelo en todos los mapas (31-12-2026, escrito por Claude a petición del usuario; área: escenario)

Zona protegida, tocada a petición del usuario. Solo `e<NN>_obj.bin`; el programa no cambia. `Scripts/lejanos/sombras.py` (detalles en su LEEME) y `sh generar_todo.sh lejanos`.

- **29 escenarios** ganan las que les faltaban: árboles (también los de decoración) con la silueta de su impostor, y edificios, rocas y vehículos con una figura de pocos lados. Los escenarios 5, 9, 29 y 30 ya las tenían; 14 y 16 no llevan.
- **Sin pelearse por la profundidad de 16 bits**: recortadas contra el terreno, en su mismo plano; nada bajo la huella de los objetos, y las de edificios no se pisan.
- De 2 a 70 KB por mapa y de 60 a 2 000 triángulos en total; solo se dibujan las que se ven.
- **PPSSPP**, también con «Software Rendering» (profundidad de 16 bits): 60 FPS y sin parpadeo a la vista en los mapas 13, 17, 19 y 20. **Falta la PSP real.**

## El juego en una ISO, y el conversor con ISO y presentación propia (31-12-2026, escrito por Claude a petición del usuario; área: menú, conversor)

- **ISO**: `Conversor/hacer_iso.py`. El menú va en `SYSDIR/EBOOT.BIN` y los datos en `USRDIR/`. Lo que se escribe (ajustes, repeticiones, traspaso, sesión de red y registro) va a `ms0:/BT3PSP/`: `Rutas_Escribible` en el menú y
  `traspaso::propia` en el combate, que `parche_combate.py` pone en `registro.rs` y `red.rs`. El salto usa `COMBATE.BIN` (sin PBP) y solo `sceKernelLoadExec`. Desde la ISO no hay mods ni 64 MB.
- **Presentación**: `Conversor/presentacion.py` hace ICON0, PIC0, PIC1, SND0 e ICON1, del disco o de un archivo del usuario. `Conversor/atrac3.py` es un codificador de ATRAC3 propio, porque FFmpeg solo lo lee.
- **El conversor no se podía empaquetar** desde que el menú usa `linea.c`, `menu_mods.c` y `memalign`: arreglado. También faltaba `data/packs/comunes.bin` en lo que generaba.
- **Al abrirlo sin disco**, pregunta primero por la ISO de PS2.
- **Lo que el conversor aún no genera**: `data/idiomas/`, `data/stages_low/` y los modelos de lejos nuevos (`Scripts/lejanos`), que necesitan SciPy o Blender.
- **Probado** en PPSSPP: título, pelea de demostración y vuelta al menú desde la ISO. **Sin probar en la PSP real**, y el vídeo ICON1.PMF solo comprobado con FFmpeg.

## Los modelos de lejos de todos los mapas, rehechos con Blender y un 70 % más lejos (31-12-2026, escrito por Claude a petición del usuario; área: escenario)

Zona protegida, tocada a petición del usuario. El programa no cambia: solo `e<NN>_obj.bin` y sus texturas. Herramienta y detalles, en `Scripts/lejanos/LEEME.md`; `sh generar_todo.sh lejanos`.

- **34 escenarios** (el 7 no tiene edificios que rehacer: solo árboles y piezas fijas). Los árboles no cambian. Las dos distancias de cambio de cada modelo, x 1,7. En los que tenían carteles planos (11 a 22, 31, 32 y 34),
  modelos 3D nuevos, con (14 + 2,2 x tamaño) x 1,7 m.
- **Forma**: Decimate de Blender sobre el modelo del juego, 2 px de error como mucho a la distancia de cambio. **Imagen**: horneada del original en una sola capa, o la textura del juego en las rocas con vetas.
- **Parpadeo por la profundidad de 16 bits**: lo que sobresale menos de lo que distingue queda pintado en lo de detrás, y los coches son una carcasa cerrada. Simulado con el plano cercano a 0,45 m: 0 a 1 % de los píxeles en casi
  todos; los peores, los postes del 8 (4,7 %), las sombrillas del 4 (4 %) y la nave del 6 (3,5 %), que son muy finos.
- **Kami's Lookout**: el edificio pasa de un modelo por trozos a uno por objeto (`Parte::suelto`): al romperse se ve la versión rota del juego, como en City Ruins. Romperlo no se ha probado.
- **Memoria**: de -153 KB (12) a +192 KB (9, 29 y 30).
- **PPSSPP**: 10 s de pelea en cada uno de los 34, a 60 FPS y sin errores. **Falta la PSP real**: hay más triángulos en pantalla que antes.
- `prueba_city.py`: `LUCHA="p1 forma p2 forma"` cambia los luchadores de la pelea de 30 segundos.

## Online más suave: las dos consolas a la par, retardo que se adapta y 30 FPS (30-12-2026, escrito por Claude a petición del usuario; área: red, bucle)

- **Por qué iba a tirones**: tras esperar los botones del otro, la consola corría para recuperar el tiempo (`deuda`), volvía a llegar antes de tiempo y a esperar. En la PSP-1000 del usuario, hasta 209 esperas cada 320
  actualizaciones con 170 ms de ping. Ahora lo esperado no se recupera (`protocolo::sin_parados`).
- **A la par**: cada consola mide con cuánta antelación le llegan los botones (`Holgura`) y se lo dice a la otra. La que va adelantada pierde un vblank de vez en cuando (`frenadas` en el registro).
- **Retardo de los botones**: el de cada consola sube si las peores llegadas van justas (hasta 8 actualizaciones, 267 ms) y baja tras unos diez segundos de calma. No hay que acordarlo: cada entrada dice de qué actualización es.
- **30 FPS siempre** en Online, elija lo que elija el jugador. Local no cambia en nada de esto.
- Paquetes de la pelea, versión 2, con hasta 16 actualizaciones en vez de 8. `red_sesion.bin` lleva ese número: menú y pelea tienen que ser de la misma tanda.
- **Probado**: con dos consolas simuladas y ping variable con cortes, de 553 esperas a 83 en 100 s, y con mucha variación sin cortes, de 726 a 12 (`el_ritmo_no_se_corta`). Entre dos PPSSPP por el servidor de Brasil, de 7-191 esperas
  cada 320 actualizaciones a 0-3, y la misma pelea en las dos. Simulador, 606 de 606. **Sin probar en la PSP real.** Un corte del wifi de medio segundo se sigue viendo como una parada.

## Online: partida rápida, crear, explorar y sala privada, con el servidor más cercano (30-12-2026, escrito por Claude a petición del usuario; área: red, menú)

- **Al entrar en Online** se mide el ping a 12 servidores públicos con repetidor (`SERVIDORES`, en `MenuPSP/Logic/psp/linea.c`) y se usa el menor. En una PSP el juego escribe `ms0:/seplugins/server.txt`
  y hace que aemu lo lea otra vez (`reset_server_ip_cache`, de su biblioteca `sceNetAdhocInternal`: `red_aemu.S`). **En PPSSPP no se puede**: ni se mide ni se cambia, vale el de sus ajustes.
- **Partida rápida**: mapa al azar y 180 s. **Crear partida**: mapa y tiempo. **Explorar partidas**: las creadas y las rápidas de otros, con su mapa y su tiempo. **Sala privada**: con un código de seis, cuya primera
  letra es el servidor. En todas, Single, Team o DP.
- **Sin servidor propio**: una partida pública es un grupo ad hoc con las reglas en el nombre (`D`, Q o C, tipo, mapa, tiempo y tres al azar), y los grupos los lista cualquier servidor. Si en el más cercano no hay
  nada se mira en otros cuatro, por ping y hasta 400 ms; cada cambio vuelve a conectar el wifi.
- **Dos que buscan a la vez** crean cada uno la suya: vuelven a mirar cada pocos segundos, y entra siempre el de nombre mayor en la del menor.
- **El mapa ya elegido** (`Sala_Mapa`) salta esa pantalla en las dos elecciones de personaje. La pelea y la vuelta van en un grupo que sale de su semilla, fuera de la lista.
- **Memoria**: un reinicio de la PSP-1000 del usuario tras una pelea Online, sin causa confirmada. El menú reservaba 16 MB y dejaba 2 253 KB para el sonido, el wifi y aemu. Ahora el heap son 13 + 3 MB y el
  segundo trozo se presta al wifi (`memoria.h`): en PPSSPP, de 1 944 a 5 016 KB antes de encenderlo. Las pantallas de Online piden su memoria al heap. Y entre dos consolas una PSP-1000 lleva siempre los mapas
  ligeros. El registro dice ahora la memoria libre al entrar en Online, en cada sala y cada 320 actualizaciones de la pelea.
- Paquetes de la sala, versión 4: **las dos consolas necesitan este programa.** Textos en los ocho idiomas, sin revisar por hablantes nativos.
- **Probado**: `prueba_sala`, con tres consolas y varios servidores simulados (diez casos, cinco veces). Entre dos PPSSPP por el servidor de Brasil: una rápida entera hasta la pelea (960 actualizaciones iguales),
  crear y explorar, y una rápida por equipos. **Sin probar en la PSP real: ni la medida del ping ni el cambio de servidor, que en PPSSPP no se pueden probar.**

## La Bomba de Espíritu sale de la mano, la Llamarada Solar ciega y el preset «PS2» (30-12-2026, escrito por Claude a petición del usuario; área: efectos, técnicas, menú)

- **La bola que se quedaba en la mano** (Goku (Early), Yamcha y las demás Ultimates con efecto de clase 9): `mover9` (`efectos/rush.rs`, zona protegida, tocado a petición del
  usuario) sacaba la velocidad de la cabecera del paquete (+0x2C), que en estas técnicas vale 0. El juego usa la de la técnica y solo toma la otra si la cabecera lleva el bit 4
  (`EftRushShot_Init`, `EftEmit_HasWidth2`). De cerca no se notaba: al conectar empieza la escena. Ahora la bola también acaba donde choca, con su explosión (`Batalla::acaba_bola`).
  Con la velocidad a 0: c0, c3, c16, c18, c26, c47, c49, c55, c94, c115, c119 y c133.
- **Llamarada Solar** (habilidad de id 1: c0, c7, c25, c27, c105, c106 y c109): el rival solo se tambaleaba. Ahora queda ciego lo que dura la habilidad, 1,8 o 2,5 s: sin objetivo fijado
  aunque esté cerca, sin poder buscar, con los ojos cerrados y, si es el jugador, con la pantalla en blanco menos el HUD (+0xFF8 / +0xFFC, `BtlAct_UpdateTimers`, `EftBlind_DrawOverlay`).
  Sin portar: las formas inmunes (0x1000000 << forma).
- **Lanzar hacia arriba y seguir** (↑ + △, X, △): sin cambios. Ocho guiones (`t70.py`) en PCSX2 y en el port dan las mismas acciones en las mismas actualizaciones. X vale desde el golpe hasta que
  acaba el remate, unas 25 actualizaciones; △, durante la persecución, unas 12. X y △ a la vez no dan el golpe en ninguno de los dos.
- **«Preset: PS2»** (PSP Settings > Video): Fidelity con el filtro PS2 y los menús y los vídeos en 4:3. Al pasar a otro preset vuelven los que había. En los ocho idiomas.
- `Scripts/laboratorio_ps2/pasar_pcsx2.ps1`, nuevo: pasa las ranuras preparadas en una copia portátil de PCSX2, por PINE, sin tocar la del usuario.
- **El bucle principal está al límite**: `psp_main_inner` ocupa unos 640 KB y la unión con el menú dejó de compilar («out of range PC16 fixup»). Varias funciones de `efectos/` y de `main.rs`
  llevan ahora `#[inline(never)]`. Al añadir código a ese bucle, ponerlo en una función aparte y comprobar siempre con `union`.
- Simulador, 605 de 605. En PPSSPP: las bolas de c0, c1 y c26 a 90 m, la Llamarada dada, recibida y de lejos, y el menú en español con el preset nuevo. **Sin probar en la PSP real.** La página
  «Video» con el preset, solo en las pruebas del PC. Las traducciones son de Claude, sin revisar.

## «Mods» en el menú principal (30-12-2026, escrito por Claude a petición del usuario; área: menú, mods)

- **Mods**, debajo de Options: la lista de las carpetas de `mods/`, cada una con ON u OFF (equis). L abre la ayuda: cómo se instala un mod, qué necesita, tamaños y límites, y qué hacer si algo falla.
  En los ocho idiomas (**traducciones de Claude, sin revisar por hablantes de cada idioma**).
- **No salen** los efectos ligeros del propio port (`mods/Rendimiento`, que se eligen en PSP Settings > Video), las carpetas que empiezan por `_` o por un punto ni los nombres de más de 39 letras.
- **Los apagados** están en `mods_apagados.txt`, junto al EBOOT, uno por línea. Lo leen el menú (`MenuPSP/Logic/psp/mods.c`) y el combate (`datos/mods.rs`). Un mod nuevo sale encendido. No se
  cambia el nombre de la carpeta porque el juego puede tener abierto un archivo suyo, como la música.
- Caben 8 a la vez, contando `Rendimiento`: los que sobran salen en OFF. El menú ya no cuenta `Rendimiento` ni sus archivos, que podían llenarle la lista de 1024.
- La página (`menu_mods.c`) va encima del menú principal y no carga nada. El letrero va en la fila libre de la textura (`Scripts/letrero_mods.py`) y el icono es el de «Dragon Net Battle», que el juego no enseña.
- **Arreglado de paso**: con un idioma de textos grandes guardado (español, portugués, alemán...), el menú no arrancaba («sin memoria para memoria del juego»): los textos no dejaban sitio a los 16 MB. `HEAP_KB`, en
  `sistema.c`, tiene ahora 768 KB de margen en vez de 512, y quedan 1945 KB libres para lo demás.
- **Sin arreglar**: con esos idiomas, `letras.bin` no cabe en ese margen y los letreros de PSP Settings salen en inglés. Y un archivo de un mod dentro de las carpetas de `data/`
  (`mods/X/characters/c0/...`) se apunta, pero se busca en `mods/X/`: por eso la ayuda pide los de la pelea sueltos y los del menú en `menu/`.
- Prueba nueva: `prueba_mods`. Visto en PPSSPP; **sin probar en la PSP real.**

## El juego ya no vuelve a los logotipos al acabar una pelea de la historia, y cargar ki suena en las escenas (30-12-2026, escrito por Claude a petición del usuario; área: unión con el menú, sonido)

- **Los logotipos**: la historia tiene un archivo más abierto, el de sus voces, y llega a los 10 que deja la PSP. Si al salir seguían los 10, `traspaso::volver` no podía escribir el resultado, y el menú
  encontraba el traspaso de la ida («traspaso de sentido 1») y empezaba de cero. Ahora se sueltan antes los archivos de sonido (`mezclador::soltar_todo`). PPSSPP no tiene ese tope, así que ahí no se veía.
- **Cargar ki posando**: las escenas (órdenes 808 y 810) y las entradas encendían el aura sin pedir su sonido. Ahora piden el bucle 0x16 y el estallido 0x17, como `BtlAct_Action01` y los flags 0x101 y 0x102
  (`Vista::posa_carga` y `posa_estallido`). Prueba nueva: `cargar_ki_en_una_escena_suena_y_calla_al_acabar`.
- Probado en PPSSPP con el tope de 10 de `prueba_tope.py`: la misma salida, antes a los logotipos y ahora al modo historia. **Sin probar en la PSP real.**

## «Text»: el juego en ocho idiomas (30-12-2026, escrito por Claude a petición del usuario; área: menú, historia, HUD)

- **Text** (PSP Settings): English, Español, Português (de Brasil), Deutsch, Français, ruso, japonés e hindi. Solo salen los que tienen su carpeta.
- **Qué está traducido**: los textos de los menús, las 3616 frases de la historia, las listas de técnicas, el menú de pausa y los letreros dibujados de las pantallas.
  **Traducciones de Claude, sin revisar por hablantes de cada idioma.** Las fichas de personajes son algo más breves que las inglesas. Las voces no cambian.
- **A propósito en inglés, por petición del usuario**: los avisos de batalla (Ready, Fight, K.O., etc.); Claude aplicó lo mismo a WIN/LOSE, YOU WIN, GAME OVER, CLEAR/FAILED,
  MISSION COMPLETE y BATTLE. «Dragon Ball» se queda como nombre; los objetos llevan el de cada país. Los nombres de las técnicas especiales tampoco se traducen.
- **Sin traducir**: los letreros inclinados «Welcome!», «Unlocked!» y «Complete!», y 45 nombres de actores de voz.
- **Cómo va**: `data/idiomas/<código>/` (14 MB). El menú cambia cada texto por la suma del inglés (`idioma.c`, desde `Font_*` de `col_c.c`) y pone encima de cada pantalla
  los trozos de textura que cambian (`.dib`). El combate usa la carpeta como un mod más, detrás de los del jugador y aunque estén apagados (`datos/mods.rs`).
- **Letras que el juego no tiene** (`MenuPSP/Scripts/letras_idioma.py`): `fuente.bin` en el menú, en el tercer hueco de fuentes; en el combate, `letra_idioma.bin` (pausa y listas) y
  `letra_historia_<n>.bin` (lo demás de cada pelea de la historia). Son hojas como las del juego, solo con las letras que se usan: en japonés, 1205 en el menú (130 KB) y de 9 a 34 KB
  por pelea. Se reservan aparte: en inglés no ocupan nada. El hindi va por sílabas ya compuestas, con códigos de la zona privada. El cirílico del juego está muy separado y se hace también.
- El japonés se parte entre letras, no por espacios (`idiomas_textos.py` y `trozos` de `guia.rs`, con la misma regla).
- Arreglado de paso: los subtítulos «PS2» de los idiomas salían en una sola línea; y «Volver al juego» de Dragon Sim, hueco.
- `mods::iniciar` se llama ahora antes de leer el traspaso: el guion de la historia se abría sin mirar los mods, así que uno que lo cambiase tampoco habría valido.
- **Se hacen** con `sh generar_todo.sh idiomas`, de `MenuPSP/Idiomas/<código>/*.txt`: ahí solo va la suma del texto inglés y la traducción, nada del disco. El japonés y el hindi
  necesitan Yu Gothic y Nirmala UI, que trae Windows, o las Noto equivalentes.

## El conversor de Windows, en ocho idiomas y con la página «Online» (30-12-2026, escrito por Claude a petición del usuario; área: conversor)

- **Idiomas**: inglés, español, portugués, japonés, alemán, francés, ruso e hindi. Sale en el de Windows y se cambia con el botón de arriba o con la L. Los textos, en `Conversor/idiomas/<código>.txt`;
  `comprobar.py` mira que no falte ninguno. Los leen la ventana (`lengua.c`) y `convertir.py --idioma`. **Traducciones de Claude: sin revisar por hablantes nativos.**
- **Letras** (`rotulos.c`): las dibuja Windows, porque la fuente del juego solo tiene ASCII. Se parten y se encogen solas; antes los textos largos se cortaban.
- **Online**: los pasos y un botón que instala aemu en la PSP (`convertir.py online`, con `Online/instalar_aemu.py`). Propone el wifi del PC, y pregunta.
- **`Conversor/empaquetar.sh`**, nuevo: monta el programa entero. No había nada para hacerlo. Mínimo, 32 bits para la ventana: el código del juego guarda punteros en `u32`.
- Arreglado: `conversor.ico` había perdido 9 bytes en alguna copia y no compilaba; y con el controlador de AMD la ventana salía en blanco hasta cambiarla de tamaño. El primer arranque se dibujaba a baja resolución: ahora también usa OpenGL.
- Probado en Windows: las ocho ventanas y sus páginas, el instalador de aemu en tarjetas simuladas (ARK y PRO) y el primer arranque desde el disco. Una conversión completa se paró a petición del usuario en el paso 279 de 280, sin
  errores hasta ahí: **el final (ordenar, empaquetar y copiar a la PSP) está sin probar con estos cambios.**

## aemu, incluido en el proyecto (30-12-2026, escrito por Claude a petición del usuario; área: red)

- **Primera partida de verdad entre una PSP-1000 (ARK) y PPSSPP**, por un servidor público: más de 1280 actualizaciones sin separarse, 3571 KB libres y la CPU a 333 MHz con el wifi encendido.
  Con el servidor en Francia (520 ms de ida y vuelta) iba a tirones; con el de Brasil, el usuario dice que funciona.
- `Online/aemu/`: los programas de aemu 2026-11-15 sin cambios, con su licencia (GPL-3.0 o posterior), sus fuentes y los créditos (`CREDITOS.md`).
- `sh generar_todo.sh juntar` (y `todo`) lo deja en `RESULTADO/aemu_para_la_tarjeta`; `WIFI=<wifi> sh generar_todo.sh aemu E:` lo instala en la tarjeta sin perder los plugins que haya.
- El servidor de una instalación nueva está en `Online/servidor.txt`. Los dos jugadores necesitan el mismo, y cerca de los dos: cada botón pasa por él.

## «Map Quality» y los 35 mapas ligeros (30-12-2026, escrito por Claude a petición del usuario; área: escenario, menú)

- **Map Quality** (PSP Settings > Video): High, los mapas de siempre; Low, los de `data/stages_low/`, para dejar sitio al Online en una PSP-1000. De serie, High. No toca el preset ni «Quality».
- **Qué cambia**: solo `e<NN>_mapa.bin` y sus paquetes de texturas. Colisiones, objetos y caminos son los mismos archivos: entre dos PPSSPP, uno en High y otro en Low, World Tournament,
  1249 actualizaciones iguales con mandos al azar.
- **Cómo se hacen** (`Scripts/mapas_ligeros`, o `sh generar_todo.sh mapas-ligeros`): texturas de 16 KB o más, a la mitad de ancho y de alto con paleta nueva; mallas por Blender 5.3
  (`ciudad_blender.py`, 3 px de forma, 8 de textura y 40 de color), que quita en torno a un 10 % (de casi nada en Wasteland - Night a un 27 % en Planet Namek): las del juego ya van justas. Lo lejano, en sectores, como en City Ruins.
- **Memoria libre con el mapa cargado, en PPSSPP**: World Tournament, de 1108 a 4049 KB; Hyperbolic Time Chamber, de 1615 a 4641; el que menos deja en Low, Planet Namek, 3837.
- La carga los elige en `datos/lector_esc.rs`; `escenario.rs` y los exportadores del equipo de escenarios no se han tocado. Si falta un ligero, se usa el normal; un mod del jugador va por delante.
- Los 35, vistos en PPSSPP al empezar la pelea, High y Low lado a lado. Simulador, 602 de 602. **Sin medir en la PSP real, ni con aemu cargado.**

## «PSP Settings», en la primera página de Options (30-12-2026, escrito por Claude a petición del usuario; área: menú)

- Estaba dentro de Controller, que se queda solo con Control Type y Default. Las filas de la primera página van un poco más juntas para que quepa.
- `view_b.c` buscaba los textos de la ventana con una suma que daba la vuelta en las pruebas del PC: arreglado, y las 13 de `prueba_opciones` pasan. En la PSP no cambia nada.
- Visto en imágenes del PC, con las transiciones. Sin ver en PPSSPP ni en la consola.

## El fondo del escenario, por debajo de la música, y la canción elegida suena en las peleas (30-12-2026, escrito por Claude a petición del usuario; área: sonido, menú)

- **El ambiente sonaba más fuerte que la música**: `StgAmb_SetBgmVolume` (0x2435C0) multiplica por 0,1 y `volumen_ambiente` no lo hacía. En City Ruins, de -2,5 a unos -18 dB; la música,
  -12,9. Las ganancias de los reproductores (0x2C70E8) ya eran las del ejecutable.
- **La canción**: la lista de Options > Sound > BGM, como en el juego, solo servía para escuchar, y las peleas llevaban la de la elección de escenario, casi siempre la primera. Ahora la
  última elegida en cualquiera de los dos sitios (`Ajustes_PonerCancion`) sale puesta en las peleas siguientes y se guarda en `ajustes_psp.txt` (`cancion=`). «Random» también. Entre dos
  consolas no cuenta: vale la de la pantalla. La historia y los demás modos conservan las suyas.

## Auras que no se apagaban, la voz de la Genkidama y las bocas con su voz (30-12-2026, escrito por Claude a petición del usuario; área: efectos, sonido, caras)

- **El aura de una habilidad cortada se quedaba encendida** hasta usarla otra vez (Gohan y otros 26 personajes). Al soltar la energía y dejar la acción en ese instante, la línea de tiempo
  manda un solo END, y `Blast::actualizar` solo lo miraba en el estado 2. Ahora un golpe manda ABORT como en el juego (`BtlCharApi_TestAnimFlag10`; el port pasaba siempre «no
  golpeado») y el END de una habilidad vale en cualquier estado. Prueba nueva `una_habilidad_cortada_no_deja_nada`: 254 habilidades cortadas en 8 momentos; antes, 47 casos.
- **La voz de Goku (End) en la Genkidama** (0x2E8): sus frases las dice el compañero de la escena, y solo se le movía la boca. `BtlPartner_HandleEvents` también pide el sonido
  (0x57 / 0x59 / 0x5B y la siguiente): `Sonidos::frase_de_companero`. Vale para todas las técnicas con compañero que habla.
- **Las bocas** ya usaban las pistas de labios del juego (`charlas.bin`), también en las entradas y al final; pero empezaban al pedir la voz y no al sonar, y la tarjeta de la PSP tarda en
  darla. Ahora esperan a que suene (`mezclador::voz_en_marcha`), un segundo como mucho.
- **Salir volando**: sin cambios. En el juego, del vuelo de un golpe a plena carga (0xD5) se sale machacando los botones de cara, y en el port funciona; el golpe cargado normal (0xD4) no
  acepta ninguno: solo la onda (dos veces fijar) y una dirección mantenida al final.
- Simulador, 602 de 602. En `prueba_tope.sh`: `BOCAS=1` y `AURA=1` lo apuntan en registro.txt. **Sin probar en la PSP real.**

## «Online» en «1P VS 2P» (30-12-2026, escrito por Claude a petición del usuario; área: red, menú)

- **Salas**: en Online, un código de 5 letras o números al azar en vez de un número del 1 al 8. Quien crea la sala lo ve en pantalla; el otro lo escribe con el teclado de la consola. Local sigue
  con sus ocho números.
- **Un tercero en el grupo**: antes cada consola tomaba por el otro jugador al primero que veía. Ahora es el primero que saluda con el papel contrario, y a los demás se les contesta que la sala
  está llena. En la pelea, y al volver de ella, solo vale quien sabe la semilla de esa pelea.
- **Peleas que se separan**: la pelea se acaba en las dos y el menú dice «The two fights no longer match» (`Fin::Separadas`). Antes solo iba al registro.
- **Reenvíos**: en Online, cada 33 ms en vez de cada 8 mientras se espera, y la foto de la partida no se repite hasta que ha tenido tiempo de llegar la respuesta.
- **Menú**: «Online» encendido, el ping en la sala, y un texto si no contesta el servidor (10 s) o no hay nadie (20 s).
- `red_sesion.bin`: el byte 11 dice si es Online, y la sesión (8 y 9) sale de la semilla. Paquetes de la sala, versión 3: las dos consolas necesitan este programa.
- Prueba nueva, `MenuPSP/Logic/pc/pruebas/prueba_sala.c`, con tres consolas simuladas y 80 ms de ida y vuelta. La pelea, entre dos PPSSPP del mismo PC sin repetidor: 941
  actualizaciones iguales con mandos al azar, y con dos peleas distintas a propósito se cortan las dos. Simulador, 600 de 600. Las pantallas, solo en imágenes del PC. **Sin probar por internet ni en la PSP real.**

## La ropa rota ya no para las técnicas, y 30 FPS en las cargas y las escenas (30-12-2026, escrito por Claude a petición del usuario; área: carga, técnicas)

- **El dragón que se quedaba en pantalla** tras el Dragon Fist (0x2BC): la secuencia esperaba en su último fotograma a que se leyera el modelo del rival con la ropa rota, como el juego
  con su disco (`ropa_lista`). En la PSP del usuario, 4,3 s de lectura. Ahora no espera nunca, como ya pasaba entre dos consolas: la ropa se pone cuando está leída y montada (`ropa_leida`).
- **Los parones de unos 320 ms** eran ese mismo cambio: con el compañero de la técnica a la vista no hay sitio para montar el modelo aparte y se montaba con la pelea parada. Ahora
  se espera a que se vaya. También se leía otra vez `c<N>_cuerpo.bin`, que no cambia con la ropa.
- **A 30 FPS** (`A_30`, `vblanks_cuadro`) mientras se lee una forma, un relevo o la ropa, y en la secuencia de una técnica (`en_secuencia`): la CPU que sobra es para los hilos que leen y
  montan. `Calidad` cuenta con el doble de tiempo por cuadro mientras tanto.
- En PPSSPP, con la tarjeta lenta de `LENTA=60 prueba_tope.sh` y `tope/*_dragon.txt`: el cambio de ropa, de 186 a 8 ms. Simulador, 600 de 600. **Sin medir en la PSP real.**
- Vale para todas: solo 40 de las 161 Ultimates rompen ropa, y ningún Blast 2. En 23 es en su secuencia (7 técnicas con compañero a la vista, como el dragón), en 17 al rematar (0x104, también al
  perder un choque de rayos) y 6 de esas 40 rompen además la propia. Las tres esperas miraban `ropa_lista`. Probado un caso de cada una (`tope/*_dragon.txt`, `*_remate.txt` y
  `*_propia.txt`): con la tarjeta lenta, la explosión de Vegeta Majin (c37) sale 3,3 s antes; el remate, igual que antes.

## «Quality: Auto» solo viene puesto con Performance (30-12-2026, escrito por Claude a petición del usuario; área: menú)

- Al pasar a Custom, por el preset o tocando cualquier fila, «Quality» queda en High: la pelea no quita nada por su cuenta. Quien quiera el Auto en Custom lo pone él en esa fila.
- `ajustes_psp.txt` lleva ahora `version=2`. En uno anterior con preset Custom, el Auto se cambia a High una vez: lo había heredado de Performance.
- `prueba_opciones ajustes_video` pasa con los casos nuevos, sin la comprobación de punteros de `view_b.c:244` (código del juego), que la cortaba antes. Fallan desde antes de este
  cambio `filas_desactivadas` y el enlazado de `prueba_guardado`.

## El filtro de pantalla se queda siempre (30-12-2026, escrito por Claude a petición del usuario; área: gráficos)

- Con «Quality: Auto», `Calidad` quitaba primero el filtro («Filter»: CRT o PS2), y en la PSP real casi no se veía en las peleas. Ahora no lo quita nunca.
- Lo demás sigue igual, con un nivel menos: 1, el brillo del sol y el desenfoque de lo lejano (GE por encima de 16,8 ms seis cuadros seguidos); 2, el contorno interior (20,5 ms). Vuelven
  tras 240 cuadros por debajo de 12,5 ms. Con «Frame Rate: 30», el doble.
- Lo que cuesta el filtro en el GE de verdad, sin medir.

## Fuera el decorado de las transformaciones y los relevos (30-12-2026, escrito por Claude a petición del usuario; área: escenario, carga)

- El cubo con la imagen borrosa del mapa ya no existe: el mapa se ve siempre. Borrados `decorado.rs`, `decorado_ge.rs`, `decorado_juego.rs`, `escenario_suelo.rs` y
  `escenario_vuelta.rs`, el hilo que volvía a leer el mapa y las claves `decorado` y `decorado_tec`. También se va el del Dragon Fist, que ya estaba apagado.
- Salía en mapas como City Ruins aunque la forma cupiera: se decidía con la mayor del juego. En la PSP del usuario el mapa tardaba hasta 8 s en volver.
- **Cómo cabe ahora la forma** (`datos/lector.rs`): en cuanto el modelo está montado se sueltan sus archivos (unos 930 KB) y lo que no cabía se lee entonces (`ESPERA`). Con 2700 KB
  libres caben las 698; antes, 36.
- **Donde no cabe todo** (World Tournament y Hyperbolic Time Chamber, con unos 1400 KB libres): las animaciones se leen de la tarjeta en el momento del cambio, con un parón.
- Para probarlo en PPSSPP: `LIBRE=2700 sh prueba_tope.sh` (o 1400). Simulador, 600 de 600: las 22 de menos eran del decorado.

## Página «Video» con todas las opciones, y Local / Online en «1P VS 2P» (29-12-2026, escrito por Claude a petición del usuario; área: menú, gráficos)

- **Video**: Preset, Framerate, Outline (nueva: quita el contorno de los luchadores), Shadows, Aura, Glare, Blur, Effects, Quality, Filter, Menus e Intro. Tocar cualquiera deja el preset en
  «Custom». En la pelea, `poner_graficos` (bits 13 a 20 de `reservado`) sustituye a `poner_fidelidad`: cada opción va por su lado. Fidelity y Performance dan lo mismo que antes.
- **1P VS 2P**: pregunta Local u Online dentro de Versus Menu, y la sala ad hoc va en la misma pantalla en vez de en una aparte. Online aún no está hecho.
- Probado en el PC con imágenes y con una red simulada: crear sala, los dos listos, elección de personaje a la vez y volver. Sin ver en PPSSPP ni en la consola.

## Las transformaciones duran menos de la mitad y se traban menos (29-12-2026, escrito por Claude a petición del usuario; área: combate, carga, efectos)

- **Duración**: en el juego, 39 actualizaciones de arranque, 32 esperando al disco y 51 de cierre (4,1 s). Ahora no se imita al disco (fuera `CARGA_FORMA`), se pasa al cierre en cuanto la
  forma está leída, y las animaciones de 0xEC, 0xED y 0xF0 van a 1,5 veces (`RITMO_FORMA`, batalla.rs). En PPSSPP, 1,7 s. Vale también con «Preset: Fidelity»: si dependiera del
  preset, dos consolas o una repetición no coincidirían. Las fusiones, Cell y los monos gigantes conservan su escena. Las repeticiones guardadas antes ya no sirven.
- **Lectura** (en su PSP, de 1,7 a 2,7 s: abrir 0,6-0,9, leer 0,5-0,9 y montar el modelo 0,5-0,8, uno detrás de otro):
  - los 994 efectos ligeros de los personajes van en `mods/Rendimiento/packs/cN.bin` (`empaquetar_ligeros.py`) y los 8 archivos comunes, en `data/packs/comunes.bin` (`pack_data.py`):
    unas 3 aperturas en vez de 15. Sueltos siguen valiendo;
  - los archivos del modelo se leen primero y otro hilo (`obrero`, lector.rs) lo monta mientras llegan los demás.
- **Parones**: las copias grandes las hace el DMA (`lector::copiar`), y los tres especiales se cargan un cuadro después que lo demás (`LUEGO_ESP`).
- **Efectos**: `tr_eft.bin` no estaba aligerado (hasta 24 ms de CPU y 23 de GE en su PSP). Con la receta `TRANSFORMACION`, el peor momento de los efectos baja en PPSSPP de 1507 a 837 µs.
- `registro.txt` dice lo que ha durado cada una: «transformacion: N ms de juego».
- Simulador, 622 de 622. Instalado en su PSP el 29-12-2026 (lo anterior, en `PRUEBA_CITY_PSP/antes_de_las_transformaciones`). **Sin medir en la PSP real.**

## Las formas nuevas ya no se quedan sin efectos por la memoria (29-12-2026, escrito por Claude a petición del usuario; área: memoria, efectos)

- El usuario volvió a perder los efectos de Teen Gohan al pasar a Super Saiyan: en su registro, `tecnica r4: no` y `tecnica r2: no`. No eran los archivos abiertos.
- **Causa** (`medir_efectos`): con cualquier mod en uso, y `mods/Rendimiento` lo es, el sitio de los efectos se calculaba a ojo y salían 104 KB de más de media. En plena
  pelea se soltaba el bloque bueno, reservado al empezar, para pedir otro mayor; con la memoria partida no lo había y se quedaba uno más pequeño.
- **Ahora** (`pide_efectos`): los bytes justos, contando los archivos de otros mods. Lo que piden todas las formas se reserva antes de la pelea y no se vuelve a pedir. Si aun así
  hiciera falta más y no lo hubiera (`arena::medir`), se conserva un bloque como el que había.
- Los efectos ligeros caben siempre en `tamanos.bin`: `Scripts/efectos_rendimiento/comprobar_tamanos.py`, después de hacer efectos nuevos.
- **Para probarlo en PPSSPP**: `HUECO=560 sh prueba_tope.sh`, con `tope/pruebas_gohan.txt` y `tope/guion_gohan.txt`. Antes, SSJ y SSJ2 sin ninguna técnica especial; ahora, todas.
  Un `r3: no` de una forma sin ese archivo (c2, c3, c15) es normal.

## «Preset: Fidelity» usa todos los efectos (29-12-2026, escrito por Claude a petición del usuario; área: gráficos, menú)

- El preset llega a la pelea (bit 13 de `reservado`, `poner_fidelidad`). Con Fidelity:
  - `Calidad` no quita nada: filtro, brillo del sol, desenfoque y contorno interior se quedan siempre;
  - aura de ki y sombra del suelo, «Detallada» en vez de «Rapida» y «Ligera»;
  - no se usa `mods/Rendimiento`: efectos, cielos y humo fieles. Los demás mods, sí;
  - el desenfoque de lo lejano está siempre, mezclado a 0,1 (`lejania_ge::pedir_leve`), diga lo que diga «Blur».
- Performance no cambia. Al no quitarse nada, en las escenas más cargadas Fidelity puede bajar de 30 FPS.
- Sin ver en PPSSPP ni en la consola.

## Los cuadros que se salen de la pantalla cuestan menos, con la misma imagen (29-12-2026, escrito por Claude a petición del usuario; área: efectos)

- En las técnicas la cámara se pega y muchas partículas se salen de lo que admite el GE: pasan por `ptcl::recortar_cuadro`. Copiaba su lista de vértices en cada uno de los cinco planos,
  cortaran o no, y cada cuadro era una llamada de dibujo. Ahora se saltan los planos que no cortan y los de un emisor van juntos, en el mismo orden.
- En PPSSPP, el peor rato de los efectos con el Galick Gun: de 1508 a 896 µs; Maximum Flasher, de 1414 a 907; Gekiretsu Madan, de 1235 a 1055. **Sin medir en la PSP real.**
- Comprobado: los mismos vértices bit a bit que antes en 30.000 cuadros al azar (`el_recorte_da_los_mismos_vertices`), y 98 de 100 fotos idénticas; las otras dos, con 4 y 23 píxeles.
  Simulador, 621 de 621.

## El menú no se frena al guardar solo, y «Saving...» solo sale con Debug Info (29-12-2026, escrito por Claude a petición del usuario; área: menú)

- El usuario vio el menú de Duel a 20 FPS un instante al guardarse. Con la utilidad de guardar en marcha, la CPU esperaba al GE en cada cuadro en vez de trabajar a la vez
  (`Dib_Utilidad`, `dib_ge.c`), y el hilo que cifra y escribe tenía más prioridad que el juego (`guardado_psp.c`).
- «Saving...» y «Saved» se ven solo con Debug Info. «Auto Save failed» sale siempre.
- Compilado y con las pruebas del PC, que no pasan por la utilidad de la PSP. Sin comprobar en la consola.

## Los efectos de los ataques gastan menos CPU, con la misma imagen (29-12-2026, escrito por Claude a petición del usuario; área: efectos)

`efectos/`, `ptcl.rs`, `aura.rs` y `texpack.rs` son zona protegida: se han tocado porque el usuario lo pidió. No cambian ni los datos, ni las reglas, ni el azar.

- **Partículas** (`ptcl.rs`): se crean y se mueven en su sitio. Antes se copiaba el emisor entero (unos 600 bytes) por cada una que nacía, y cada una (270) al moverla. Lo que lee el
  dibujo va seguido en memoria. `Cabida`: si caben de sobra en la pantalla del GE no se proyectan sus cuatro esquinas.
- **Texturas** (`texpack::conocido`): el paquete se comprueba una vez y no en cada emisor de cada cuadro. `texpack::olvidar` lo anula al leer un archivo o cambiar las hojas de un especial:
  quien cargue efectos por otro camino tiene que llamarlo.
- **La cámara dentro del cuerpo** (`contacto::camara_dentro`): con la cámara chocando se colocaban los dos cuerpos enteros en cada cuadro solo para saberlo. Ahora la caja sale de los
  ejes de cada parte, y solo en el borde justo se hace como antes.
- **Choque de rayos** (`lucha::pasada`): el escenario entre los dos luchadores solo se barre si dos rayos se tocan. Antes, en cada paso.
- La paleta reforzada (`refuerza`) va de color en color, y el polvo del aire, en un solo recorrido.
- En PPSSPP, Teen Gohan contra Omega Shenron lanzando técnicas sin parar: los efectos, de 1295 a 906 µs de media, y los cinco peores ratos, de 2095 a 1514. En su PSP, de 4,6 a 3,7 ms y de 44,3 a 46,1 FPS (una pasada de cada).
- Comprobado: 30 fotos de esa pelea idénticas píxel a píxel (`prueba_imagenes.py`) y simulador, 620 de 620.

## Página «Video» en PSP Settings: Preset, Framerate e Intro (29-12-2026, escrito por Claude a petición del usuario; área: menú)

- Options > Controller > PSP Settings > **Video**. Sustituye a las filas «Frame Rate» y «Movies». El combate no cambia.
- **Preset**: Fidelity pone Framerate a 30; Performance, a 60. Framerate se puede cambiar después sin tocar el preset.
- **Intro**: 4:3 o 16:9, que estira el mismo vídeo de 4:3. De fábrica, 4:3; quien ya tenía `ajustes_psp.txt` conserva lo suyo.
- Probado en el PC (`prueba_opciones ajustes_video`) y con imágenes de la página. Sin ver en PPSSPP ni en la consola.

## El terreno cercano gasta menos CPU, con la misma imagen (29-12-2026, escrito por Claude a petición del usuario; área: escenario)

`escenario.rs` y `profundidad.rs` son zona protegida: se han tocado porque el usuario lo pidió. No cambian ni el LOD, ni los lotes, ni el recorte de lo que se ve.

- Casi la mitad del terreno se iba en `por_cpu`, que mira triángulo a triángulo lo cercano: unos 300 por cuadro para recortar 4.
- **`va_entero`**: un lote que está entero dentro de los planos con los que se recorta, y que no puede acercar el plano cercano, va al GE de una vez.
- **`profundidad::mira_triangulo`**: solo recorta el triángulo si puede acercar lo ya apuntado. Con `en_pantalla`, los planos que no lo cortan se saltan.
- Los planos de cada vértice se miran de dos en dos, y los escombros ya apagados no calculan su pose (`destructibles::visibles`).
- En PPSSPP, City Ruins: el terreno, de 1476 a 1174 µs de CPU por cuadro; el GE, igual. En su PSP, de 4,2 a 3,7 ms y de 44,1 a 45,4 FPS.
- Comprobado píxel a píxel (`prueba_imagenes.py`): 30 fotos de la pelea, 28 idénticas; en las otras dos, menos de 60 píxeles, los mismos que salen al comparar la versión anterior
  consigo misma. Simulador, 618 de 618.

## Al transformarse desaparecían los efectos y el rival (29-12-2026, escrito por Claude a petición del usuario; área: carga de archivos)

Lo vio el usuario en su PSP: con Super Saiyan empezaban a faltar cosas y, al cambiar de forma el rival, quedaba un cilindro.

- **Causa** (`datos/paquetes.rs`): el paquete de cada personaje que aparecía se quedaba abierto, hasta 6. Con los 7 archivos del sonido, la primera transformación llegaba al tope de 10
  de la PSP y ya no se abría nada. Además, un paquete que no se abría por eso quedaba apuntado como «no tiene» y no se volvía a intentar. No era falta de memoria, aunque el registro lo dijera.
- Ahora se recuerda lo que hay en cada paquete, pero solo quedan abiertos los dos últimos. Si aun así no se puede abrir un archivo, se cierran los que nadie está leyendo y se intenta otra
  vez. Un paquete que falla no se da por inexistente.
- **Para probarlo en PPSSPP**, que no tiene ese tope: `Scripts/efectos_rendimiento/prueba_tope.sh`, con `tope/pruebas.txt` y `tope/guion.txt` (dos transformaciones del jugador y una del rival).
  Antes fallaban las tres, sin modelo ni mapa; ahora salen las tres. En su PSP (Rocky Area, Teen Gohan hasta Super Saiyan 2), las dos transformaciones, enteras.

## Las poses gastan menos CPU, con el mismo resultado (29-12-2026, escrito por Claude a petición del usuario; área: animaciones)

En su PSP las poses costaban 2,9 ms por cuadro, más 1,9 de la que se calcula entre dos pasos.

- **`animacion/pista.rs`** (sale de `anim.rs`: `quat`, `slerp`, `muestrear`): guarda de cada nodo los dos últimos cuaterniones ya abiertos y su ángulo. El 96 % de las veces la pose
  siguiente cae entre las mismas dos claves. Se reconoce por los datos empaquetados, así que no hay nada que vaciar al cambiar de animación. Ocupa 13,6 KB.
- Los cuaterniones se abren con enteros de 32 bits, y la traslación de la raíz ya no calcula también su giro.
- `anim::huesos` calcula las matrices en su propia tabla: antes limpiaba y llenaba otras 128 en la pila, 8 KB por pose.
- Buscar la clave por mitades no vale: 608 pistas del juego no tienen las claves en orden y salían otras poses.
- Comprobado con `Scripts/efectos_rendimiento/comprobar_pistas.sh`: las animaciones de los 161 personajes, 236,7 millones de muestras, iguales bit a bit. Simulador, 617 de 617.
- En PPSSPP, la prueba de City Ruins da la misma pelea y las poses bajan de 979 a 506 µs por cuadro. En su PSP, con los
  archivos ligeros: de 39,8 a 44,1 FPS, y las dos poses juntas, de 4,8 a 2,3 ms por cuadro.

## Los especiales, por partes en memoria (29-12-2026, escrito por Claude a petición del usuario; área: animaciones, efectos, memoria)

Idea del usuario: tener en memoria solo el principio de cada especial y leer el resto mientras empieza. Deja alrededor de 1 MB libre.

- **Movimientos** (`animacion/reparto.rs`): los de cada especial (`0x105 + (ranura - 2) * 0x22`), menos los dos primeros, y los de entradas, victorias y derrota comparten un hueco del
  tamaño del mayor. Lo demás está siempre.
- **Efectos** (`efectos/arena.rs`, `emisor::Archivo::separar`): de las ranuras 2 a 4 están siempre las tablas; las hojas de texturas pasan de una en una por el mismo sitio. Si una
  hoja no ha llegado, sus partes no se dibujan, pero existen.
- **Hilo** (`datos/especial.rs`, lo atiende el de `lector.rs`): al empezar el especial se le encargan las dos cosas. Las hojas, cuando el GE acaba la lista que aún lee las de antes. Si un
  movimiento hace falta y no ha llegado, el juego espera. Las entradas y los finales se leen en el momento.
- **Las reglas no dependen de la tarjeta**: por eso las tablas no se quitan. Una repetición o dos consolas no se separan aunque una lea más despacio.
- **A medida** (`datos/a_medida.rs`, `tamanos.bin` de `export_psp_tamanos.py`): cada lado aparta lo de la mayor de sus formas, de su equipo o de su cola, y no lo del mayor del plantel. Sin
  `tamanos.bin` funciona igual, pero puede pedir otro bloque en mitad de la pelea.
- **Las listas del GE vuelven a 256 KB**.
- Libres en PPSSPP, World Tournament: Goku (Early) contra Vegeta, 996 KB; con equipos de los que más piden (Hirudegarn, Tambourine, Spopovich, Android #8), 404 KB. Antes, 244 KB, y eso con
  las listas recortadas.
- En PPSSPP los movimientos tardan unos 15 ms y las hojas unos 28, y el juego no espera. Hasta 321 ms las hojas si a la vez se prepara una transformación.
- Comprobado: todos los movimientos y paquetes del plantel salen iguales byte a byte (simulador, 614 de 614). Tres peleas de consola contra consola dan la misma traza que antes, y una
  de ellas también con 200 ms de retraso en cada lectura. **Sin probar en la PSP real**: mirar en `registro.txt` la línea «especiales: …», que sale al dejar una pelea.

## El código completo del colaborador, unido (29-12-2026, escrito por Claude a petición del usuario; área: todo)

`Updates/BT3_Port_v2_source.zip` es su código entero, posterior a la actualización 3. Unión a tres bandas: 83 archivos, 13 con choques.

- **Hechos por los dos**: la onda y el resplandor del dragón, y las voces japonesas. Se queda lo del colaborador en los dos casos, para que la próxima unión choque menos. Las voces cambian
  de nombre (`voces_hj<n>.bin` → `vocesj_h<n>.bin`); los datos son los mismos byte a byte en las historias 0 y 7.
- **De V2 se conserva**: subtítulos «Big», el resplandor del orbe, el corte de cámara (`Efectos::camara`), las líneas de la cabeza (`de_la_cabeza`, ahora en `trabajar`) y la medida del GE,
  que no cuenta los cuadros sin enviar (`omitir`).
- **Paquetes también en `RESULTADO/`**: `generar_todo.sh ordenar` y `juntar` acaban con `pack_data.py`. `SUELTOS=1` los deja sueltos. El juego pasa de 7660 a 2096 archivos.
- **Memoria**: el código nuevo gasta unos 132 KB más y en el World Tournament ya no cabían los objetos animados. Lo resuelve la entrada de arriba. (Durante unas horas se
  resolvió bajando las listas del GE a 192 KB. Era un error: en la PSP real llegaron a 157 KB, así que vuelven a 256.)

Simulador: 610 de 610. Visto en PPSSPP: World Tournament y Rocky Area a 60 FPS, la 0x15F de Goku (Early) y una transformación, con la compilación de la pelea sola; y la demostración del título
con el juego final. **Sin probar aquí: el conversor de Windows, los dragones con el código del colaborador ni la PSP real.**

## La actualización 3 y las diez correcciones (29-12-2026, escrito por Claude a petición del usuario; área: todo)

**Actualización 3 del colaborador**, unida a V2. Único choque: `exportar_todo.py`, que conserva su forma nueva más `--aureola`. Los
subtítulos de la historia van en «Big» por defecto (`ajustes.c`, `guia.rs`). La demostración del título ya no se para: carga su escenario y sigue.

**Las diez correcciones:**

1. **Objetos que se rompen**: se miran entre los subpasos del choque (`objetos_entre_subpasos.patch`, adaptado) y las técnicas que atraviesan también los rompen.
2. **Ring Out**: sale del mismo arreglo. No se ha vuelto a comparar con la PS2.
3. **Mallas animadas** de los escenarios 4, 12, 17, 18 y 27: `export_psp_animados.py` → `e<NN>_ani.bin`, `graficos/animados.rs`. Van en memoria propia; si no caben, no se cargan y queda en `registro.txt`.
4. **Tiempo**: tormenta, humo y géiseres: `export_psp_humo.py` → `e<NN>_humo.bin`, `efectos/humo.rs`. El vapor (`EftSteam`) no lo enciende ningún escenario del juego.
5. **Botones de la PSP** en los textos de Ultimate Training (`iconos_psp.py`). Las listas de técnicas del combate siguen con R1 y R2.
6. **Pantalla de deseos**: resplandor y desenfoque (`escena3d.c::resplandor`, el del colaborador).
7. **Técnicas de golpes** (clases 2 y 9): los trazos del escenario también en la clase 2; la estela del orbe (`partes/orbe.rs`,
   `export_psp_orbe.py` → `orbe_eft.bin`) con el resplandor que enciende; el modelo de la 0x290, la granada de General Tao; y el sonido 0x47 a los 0, 3, 10, 14 y 21 pasos del golpe final.
8. **Onda de pantalla del dragón** (`escena3d.c::nace_onda` y `ondular`, las del colaborador).
9. **Segundo idioma de los subtítulos**: no hay nada que portar. En el disco está vacío en las 48 peleas.
10. **Voces de la historia en japonés**: `historiaj_<n>.bin` y `vocesj_h<n>.bin`, 96 archivos y 174 MB más.

De paso:

- **Destello de un cuadro en los cortes de cámara**: la lista de efectos grabada con la cámara de antes se repetía con la nueva y cruzaba la pantalla. En un corte se graba otra (`ritmo_pose::Efectos::camara`).
- **Memoria**: `medida_lectura` tenía 64 KB fijos y ahora los pide al medir; los búferes de `comun_eft`, `trazos_eft` y `orbe_eft` van a la medida. El World Tournament es el más justo: quedan 121 KB libres. **Comprobarlo en la PSP real.**

Simulador: 607 de 607. Juego completo: 7660 archivos. Visto en PPSSPP: lo de 3 en los escenarios 4 y 12, el humo, la lluvia y los géiseres, el dragón,
la 0x15F de Goku (Early) y la 0x290. Sin ver: el objeto animado del 17, los rayos de la tormenta y los sonidos, que no se han escuchado. **Nada probado en la PSP real.**

## Las cuatro habilidades de objetos Z que faltaban (29-12-2026, escrito por Claude a petición del usuario; área: combate, modelos y exportadores)

- **0x38**: quien se libra a tiempo de un golpe de una técnica se libra de los demás hasta que el otro la acaba (`Batalla::librado`, flag 0x80;
  btl_char_move.c:1730). De paso, la barra de Blast de la 0x22 solo sale la primera vez en cada técnica, como en el juego; antes, en cada golpe.
- **0x48 y 0x49**: la maldad del personaje (+0xC7 de sus parámetros) vale la mitad o la mitad más (btl_tech_b.c:144). Solo la mira la técnica
  0x2D5 de Devilman, y su cálculo tampoco estaba: el daño va multiplicado por la maldad del rival, y a quien no tiene no le hace nada.
- **0x79**: la aureola (nodo 0x6F del modelo, parte 4; `partes::aureola`). También la del compañero en una fusión y la de la 0x2E8.
  La traen 17 personajes, justo los del flag 0x200000. Se quitaba al exportar: ahora `export_psp_model.py` y `export_psp_sombra.py` la ponen
  con `--aureola`, detrás de los demás lotes, y crece como mucho 10,5 KB por modelo. **Hay que volver a sacar esos modelos del disco.**
- Simulador: 602 de 602. En PPSSPP solo se ha visto la aureola, en Goku (Early). Sin ver en pantalla las otras tres ni las aureolas de los
  compañeros, sin comparar con la PS2 y **sin probar en la PSP real**.

## La actualización 2 del colaborador, unida a lo del 28-12 (29-12-2026, escrito por Claude a petición del usuario; área: todo)

- Unión a tres bandas de `Updates/BT3_Port_v2_update_2.zip` con V2; la base común es la v2 entregada el 28-12. Entran todos sus archivos.
- Se conservan los cuatro trabajos de V2 posteriores a esa entrega: la medida de las caídas de FPS (`graficos/caida.rs`), las líneas de dentro
  solo en cara y pelo de cerca, el contorno que repasa menos pantalla y la IA que gasta menos CPU.
- `colision::segmento_cortado` (la regla de la actualización, la del juego) sustituye a `colision::cortada`, pero recorre solo las celdas del camino
  y acaba en el primer corte, como hacía aquella. `el_camino_da_lo_mismo_que_la_caja` comprueba que da lo mismo que mirar la caja entera.
- Datos: solo se han vuelto a sacar los de los exportadores nuevos o cambiados (`aire`, `hud_rotulo`, `abs`, `clases`, `escenas3d`).
  `juego_completo.txt` pasa a 7549 archivos: faltaban en la lista las cuatro sombras de los modelos de ki blast.
- Simulador: 598 de 598. En PPSSPP: el menú, la primera pelea de la historia hasta el «Fight!», la demostración del título y la pantalla de
  la sala de dos. **Sin probar en la PSP real**, ni los demás modos nuevos en esta unión.

## The small files in packs (2026-12-29, written by Claude at the user's request; area: data, converter, menu's file reading)

The game was 7,641 files. Creating each one costs the memory card more than what is in it, and so does opening it: a form opens 26.

- `Scripts/pack_data.py`: everything of a character (`data/characters/cN` and `data/shaders/cN`) in `data/packs/cN.bin`, and the menu's pictures of `data/menu/a02` to `a05` in `m_a02.bin`
  to `m_a05.bin`. 5,729 files in 165 packs: the game is 2,077 files. It can be run on any game folder, and `--unpack` gives the loose files back. The format is explained in it.
- `datos/paquetes.rs`: `mods::abrir` looks in mods/ first, then in the packs, then for the loose file. A pack stays open while its place isn't needed (6 at once), so the files of a
  character after the first cost no opening. Two threads read, each access under a semaphore. If the card stops answering, the pack is opened again once.
- Menu (`psp/paquete.c`, `archivos.c`, `fondo_psp.c`, `escena3d.c`): the same for its pictures and for the models of Character Reference. **It touches the friend's part**: only where a
  file is opened, with `Trozo` (from where and how much).
- Nothing changes for who works with loose files: without `data/packs` everything is as before. `comprobar_juego.py` counts what is in the packs.
- Converter: the working files stay loose (it's what the next conversion starts from) and the game goes out in packs; each one is made again only if one of its files changed, and goes to
  the PSP as soon as it's complete. The old loose files are taken away at the end, or before copying if there is no room for both: only those of its own list.
- Checked: the 5,723 files of the converted game come out of the packs identical; 96 fights from the packs identical to those from the loose files; transformations, team change,
  fusion, a mod over a packed character, a damaged pack (it's said in registro.txt); menu from zero with 32 MB, selection, stage, fight, pause and back, Character
  Reference with its model, title demo; the same programs with an old installation of loose files. Opening the files of a form in PPSSPP: 321 -> 122 ms. A pretend conversion
  with the 7,641 names: nothing missing, nothing copied the second time, one pack when one file changes, the user's own files left alone.
- On Windows a pack can be in the middle of its copy to the PSP when it has to be made again: the converter waits for it (up to 2 minutes) instead of failing.
- The same pretend conversion with the converter's own Windows Python under Wine (first time over an old installation, again, one file changed): same results.
- Not tested: a real PSP or its card (where opening costs more, so the gain should be bigger); the converter with a PSP connected to a real Windows; a real conversion of the
  disc with this version.

### The last recordings of the PS2, compared

- Full-charge heavy hit and vanish attack (0.6 s and 1.0 s of charge): same moves, same updates, same damage.
- Diving into water: same moves and same depth; 3 updates later, only because the test starts from rest.
- **Still missing**: under water the PS2 darkens the fighters and covers the view with a deeper blue (`GfxWater_Draw`, `GfxWater_DrawView`, `GfxWater_SetColor` in `sys/gfxm_b.c`;
  `StgDepthTint_Draw` in `sys/gfxm_a.c`, from list 0x40 of the stage). The port has neither.
- Not compared: guard break, Z-Counters and the vanishing of the computer's fighter (there are no recordings of them).

## The effects and the fast moves compared with the PS2, update by update (2026-12-29, written by Claude at the user's request; area: effects and fight)

Source: Claude Code's recordings of the original in PCSX2 (one picture and one line of data per update), played in the port with the same positions and buttons.

- **Opacity of the effects over 100 %** (`efectos/dibujo/*`, `graficos/ptcl.rs`: `refuerza`, `colores`): the PS2 multiplies the alpha of the texture and of the particle over
  128, up to about 2; the PSP's hardware stops at 1. The normal layers now load a palette with the alpha already raised, and the additive ones that lacked it take a
  second pass. The black streaks behind a Kamehameha were thin and pale.
- **Those without an aura** (flag 0x10 of the parameters: androids, machines, Hercule and others, 25 characters and forms): BtlFx_UpdateAura gives them none, and the port
  drew one all fight long. It is what made the opponent show inside an explosion. With an item that gives an aura, they have it. The same in `Batalla::resplandor`.
- **The glow of the fast moves** (`efectos/resplandor.rs`): EftGlow_FadeOut writes 1 in `fadeFrom`, which is the brightness itself (+0x3C). When the move ends the glow jumps to its
  full brightness and fades from there. The port faded from wherever it was, and after a short dash there was hardly anything to see.
- **The body changes colour in a fast move** (`efectos/tinte_cuerpo.rs`: `movimiento`): BtlObj_SetColorPreset, a colour per aura kind added to the palettes at 40 / 128. It was missing. With
  the Kaioken the whole body shines as much as the red (`peso`, the alpha row of btl_obj.c:995), also missing.
- **Trails, dust and blur of the screen are three requests** (`Batalla::fx`): 0xB, 0x30 and 9, each with its own list of moves; the port used one for all. The white trails are
  only for the run, the side step out of it, its ki blasts and the flying kick; the blur, for the dash that homes in, the smashes out of it, the rapid combo, the chase, the attacks
  with a run-up and the team member who flies in after a K.O. The free Dragon Dash raises no ring of dust. The Z-Burst Dash asks for none of them.
- **The glow of a team member** who leaves or flies in (btl_act_h_b.c:1279 and 1645): it was missing.
- **Launched upwards from the ground** (`combate/colision.rs`, `actualizar_suelo`): BtlColl_UpdateGround looks at the whole vertical movement of the update to say he has landed, and the
  port only at the speed of falling. Whoever took a hit that sends him up at an angle (BtlAct_KnockBackHandler, e.g. the end of a combo) stayed stuck to the ground and slid.
- Checked with the PSP's program in PPSSPP: 18 Z-Burst Dash recordings (80, 200 and 300 units; nothing, square, triangle, square held, square square triangle): same length, places,
  moves and damage, within one update, but for what was asked for on purpose (square during the dash and triangle while stopping do come out in the port). Dragon Dash: the same
  actions and places. The Kamehameha, the charged ki blast, the heavy hit and the ki charge looked at side by side. 596 simulator tests; 96 fights with and without the
  changes, identical.
- Not tested: a real PSP; the Kaioken's shine and the glow of the team change, only from the code; the circling dash's `EftShock` (request 6) is still missing.

## Converter: copying to the PSP; Triangle after the Z-Burst Dash (2026-12-29, written by Claude at the user's request; area: converter, combat)

- In the user's log a conversion takes 415 s, and then 2.6 GB go to the PSP at 1.5 MB/s through its cable. Meanwhile only 231 MB had been copied. Now (`Conversor/convertir.py`, `Tarjeta`):
  - what is on the card is known by its contents: a list goes with the game (`copied.txt`). A file that comes out the same isn't copied again, whatever its date;
  - the card is looked at once, at the beginning, and not for each file in each round;
  - a file is copied as soon as it has been still for two looks (4 seconds; it was 20, and 90 for the movies), the big ones first;
  - it says how many MB and how many minutes are left, and the log says the speed of the card.
- **Z-Burst Dash**: Triangle too, tapped (ki blast) or held (charged), for a person and not the CPU. Not from the game, that takes only Square there (`BtlDecide_Attack`, mask 3).
- Checked: the copy with files changed, cut halfway, deleted, with other dates and with no list, and alongside a pretend conversion (the second one copies nothing); 24 combos after the dash, the same moves as
  standing. Not tried with a PSP connected.

## Transformations without the freeze, and Square after the Z-Burst Dash (2026-12-29, written by Claude at the user's request; area: loading, models, combat)

- **The freeze** (`carga: 428 ms` in the user's registro.txt, on a PSP-3000): the model of the new form was built in the frame of the change. The reading thread does it now while the animation loops
  (`modelo::preparar`, in the partner's arena, or in a block of its own with a partner on the screen and 64 MB). The effects of its blasts are loaded one frame later, the pause menu's move list when
  someone opens it (it read a 533 KB file for 4 KB), and `_abs.bin`, `remate_<n>.bin` and `remates.bin` no longer come from the card in that frame. PPSSPP as a PSP-1000: 273-289 ms to 46-52, plus 25-32 in
  the next frame. Torn clothes, 19. Fusion with 64 MB, 55; with 32 it's still 224, there's no place for it.
- **Read ahead** (not from the game; only with 9 MB to spare, so not on a PSP-1000): in the poses before the fight, and in the pause, the next form of each fighter is read (`lector::adelantar`), and the
  common files stay in memory. With a card that takes 90 ms to open a file: 0 ms of reading, instead of 2.9 s.
- `datos/lector.rs` has two places for forms now, and the thread says where it is working (`EN`), so a place can be emptied without stopping the other.
- `registro.txt`: `read ahead`, how long the reading thread spent on each thing (`opening`, `reading`, `waiting for the sound`, `building the model`), and the `steps` of each change of form.
- **Z-Burst Dash** (not from the game, at the user's request; only for a person, not the CPU): Square held during the dash also counts, for the charged attack, and the combo starts at once when he ends up
  past the opponent. The game does the half turn 0x3A first (`BtlDecide_Attack`, more than 1.7 rad), 10 updates.
- Checked in PPSSPP: 96 scripted fights and a Super Saiyan with the same traces as before; Great Ape Vegeta, torn clothes, change of team member and Vegito, seen; the simulator's 595 tests. Not tried on a real PSP.

## Camera shakes, clashes with the stick, facing backwards after a hit, and the torn clothes (2026-12-29, written by Claude at the user's request; area: camera, clashes, reactions, story, loading)

- **Camera shakes**: every call to `ChrCam_AddShake`, `BtlCharApi_ShakeCamsNear` and `DemoCam_AddShake` of the original was compared with the port. Missing, now in: the Z-Counter's, both ways (it is a guard,
  `BtlHit_ApplyGuard` result 8, btl_char_hit.c:296; `cpu::sacudida_del_z_counter`); the ones of the opponent's animation on its own camera, which is the one seen in its attacks (hits of a rush, event 46;
  `temblor_de_animacion`); the giants' landing (`BtlAct_PlayLandFx`, btl_act_d.c:330; `sacude_al_caer`); the clash flash on the opponent's camera; and the story scenes'. Those (command 1204, 61 in 27 scripts) had strength
  and seconds swapped and never reached the screen, because the script's fixed camera didn't use them (`temblor_demo`, `fija`). The vanishes have none in the original.
- **Clashes with the stick** (not from the game, at the user's request): each new direction counts twice (`choque_boton.rs::girar`), still one per update at most. The CPU of the original gets one in up to 60-90 % of
  the updates, 4.5 to 6 turns a second on Very Strong. With 2.5 turns a second, rush clash: 41 against 42-47 on Normal before, 59 against 51-54 now; Very Strong 59 against 60-62.
- **Facing backwards after a hit from behind**: the air recovery 0xE6 with the animation 0xEB starts with his back to the opponent (`BtlMove_TurnYaw` mode 3 with the animation's flag 0x8000, btl_act_c.c:346) and the
  animation turns him around. The port faced him first, so he spent the recovery looking the wrong way. When an action ends with the flag 0x33 the turn of the root passes to the heading (`BtlChar_ApplyRootYaw`):
  `Rival::rumbo_al_salir`, for 0xEB, 0xE0, 0xE1, 0x100 and 0x102. Out of the 0xE6 the guard comes before the charge (mask 0x81C68). The half turn 0x3A puts his back to the opponent at once, as the PS2 does (-122 to -179
  degrees in the traces of the CPU's fights).
- **Torn clothes** (Ultimates that finish, some rushes, a lost beam clash): the model was asked for in the background, but `Decorado::paso` dropped it as a form nobody was waiting for, so every frame started the read
  again, and in the end it was read all at once with the fight stopped. Now it's kept, and asked for from the start of the Ultimate, or of the rush's sequence.
- Checked in PPSSPP as a PSP-1000: 96 scripted fights before and after give the same traces, except the 7 with the half turn 0x3A; shakes written to the trace; with a slow card the clothes are read in 1.4 s, before the hit;
  595 tests of the simulator. Not tried on a real PSP. The clothes don't tear with low health: a report said so, but its own pictures of the PS2 show the tired pose with the clothes whole.

## Converter: less work in the stages, the characters and the menus, and updates that copy less (2026-12-29, written by Claude at the user's request; area: exporters)

- Same bytes, less time: `reducir_forma` keeps its result (`mallas/`), `parse_chain` doesn't read vertices nobody uses, `suavizar_vag.c` starts from the frame it had, and the menus swizzle with numpy. In the PC's Linux:
  fight part 145 to 130 s of CPU, menus 72 to 49. 2698 files compared, all the same.
- A file made again with the same bytes keeps its date (`tareas.con_sello`), so the converter doesn't copy it to the PSP again.
- The movies are copied while the rest converts; the other time-of-day stages wait for their first version.

## Converter: the PSP is filled while it converts, "Work Folder" and the icon's 3 (2026-12-29, written by Claude at the user's request; area: converter, exporters)

- **Order** (`exportar_todo.py`): the voices, the music and the story first, then the four longest stages, the characters, and the other stages last. In the user's last conversion the copy to the
  PSP had almost nothing to copy for three and a half minutes, and three quarters of it was left for the end: 416 s converting and 8 minutes copying at 4.4 MB/s.
- **Copy to the card** (`a_tarjeta`): the space of each file in one go and its date before closing it. Files made meanwhile that in the end aren't part of the game are taken off the card.
- **OneDrive** (`sin_onedrive`): the temporary files go to `%LOCALAPPDATA%` if the work folder is inside it, unless there is already a finished conversion there.
- "Save Folder" is now **Work Folder**; the old "Working folder" of the right-click menu, "Folder for temporary files".
- **Icon**: in the small sizes the 3 was cropped from the logo right above its red, without its black border (`solo_el_tres`).
- Checked: a whole conversion of the real disc in Linux, with every file of the list; 400 MB were on the card after 32 s and 1 GB after 91. The copy with `SetFileTime` has not been run on Windows with a PSP.

## Late Z-Counters, the pause, sound gaps, match music, title demo and slow motion (2026-12-29, written by Claude at the user's request; area: AI fighter, main loop, sound, effects)

- **The AI's Z-Counters and vanishes came late when it was stunned.** `Cpu::volver_a_mover` gave the control back to its battle without copying it to the rival (`volcar`), which every other
  path does. The next step saw a rival still in its reaction, took the control away, and the counter waited for the whole stagger to end: 9 to 12 updates after the hit. Now 4 (3 are the
  game's own stop of the Z-Counter), the same as standing; a vanish, 1.
- **Slow motion below 30 FPS**: when the fight owes a whole update and the GE is still drawing, that frame isn't sent and the fight goes on (`omitir`, `ge_atrasado`; never two in a row nor
  with something being captured). `deuda` also counts in the win poses, the result and the pause menu.
- **Automatic quality** (`Calidad`): with the GE over 16.8 ms the screen filter goes, then the sun's glare and the blur of the distance, and over 20.5 ms the inner outlines. They come back
  when there is room. With «Frame Rate: 30» the limits are double.
- **Sound gaps in transformations**: the new form is read from the Memory Stick while the music and the voices are streamed from it. There is a second sound thread (`tocar_bloques`) and,
  only while a form is read, six mixed blocks waiting instead of one; the reader waits for them before each file and piece (`ceder_tarjeta`). `mezclador::cerrar` is no longer a patch.
- **Pause**: the effects block (`paso30`), the clouds and the final notice don't step while paused.
- **Match music**: a song chosen in the menu with number 0 was replaced a second later by a random one (`musica_combate`).
- **Title demo**: picture and music fade away during its last two seconds (`sale_solo`, `mezclador::desvanecer`).
- **Z-Burst Dash**: not from the game, at the user's request: a tap of RUSH during the dash counts, and the combo starts on arrival. Passing beside the rival still turns around first (0x3A), as in the game.
- `registro.txt`: `slow:` (the eight worst seconds of the fight, with the actions of both) and `sound gaps` after each form read.
- A program whose loading pictures were never put in loads without that screen (`pantalla_carga.rs`).
- Checked in PPSSPP as a PSP-1000: scripted fights before and after give the same traces except in the cases above; with the GE made to take 45 ms the clock of the fight went from 14 to 20
  seconds in 20; with a card that opens a file in 90 ms, from 5 or 6 gaps per transformation to none; the pause, the demo and leaving to the main menu, seen. Not tried on a real PSP.

## The converter's crash, its speed, one-button converting and stretched menus (2026-12-29, written by Claude at the user's request; area: converter, menu, exporters)

- **Crash in every converted game** ("panicked" when a match started, "out of memory" in the title demo). `pantalla_carga.rs` had the loading pictures as a constant, and the
  converter writes them into the finished program. Built with the empty slot, the compiler worked out all the sizes as zero, so the loading thread indexed out of range and
  panicked. The data now goes through `core::hint::black_box` (`datos()`). A build made with the real `carga.bin` never had this problem.
- **Converter** (`Conversor/convertir.py`, `ventana.c`): it picks a folder on the PC, finds the PSP by itself, and Convert only starts. Nothing is worked on in a memory card, and
  the space is checked first. The menus, the movies and the copy to the PSP run alongside the fight's data. `consola.png` was missing from the package.
- **Speed**, same bytes: `tapas_mapa.py`, `export_psp_cupula.py` (`tramar` in `rapido.c`), `reducir_malla.py`, and the temple of stage 5 in several processes.
- **Menus: 16:9 / Full (stretched) / 4:3** in PSP Settings (`menus43=2`, `ANC_ESTIRADO`).
- **Japanese story voices**: `historiaj_<n>.bin` and `vocesj_h<n>.bin` (voices 0xD48, lips 0x295), used when the menu's voice is Japanese; without them, the English ones. Not heard
  in a fight yet.
- Seen in PPSSPP as a PSP-1000: a Duel from the menu into the fight, the title demo running, and the stretched menus. Not tried on a real PSP.

## La onda y el resplandor en la pantalla de los deseos (28-12-2026, escrito por Claude a petición del usuario; área: menú)

- Al aparecer el dragón sale una onda que deforma la pantalla: `ScrWarp_Spawn(0, sitio, 3.8, 10, 50, 10, 0.5)` de `ShenScene_StepSeq` (`src/battle/view_b_d.c`), con `ScrWarp_Step` y
  `ScrWarp_Draw` (`src/battle/stg_b.c`) en `psp/escena3d.c` (`nace_onda`, `ondular`). Un paso por cuadro de 30 Hz, después del desenfoque, como `StgFx_DrawPost`.
- El cuadro se copia a una página de 256 x 128 en 5650 (la del juego, 256 x 224), delante del búfer de profundidad: 64 KB menos para texturas copiadas a la memoria de vídeo mientras dura la escena
  (`dib_ge.c`: `Dib_3DEnPagina`, `Dib_3DPagina`).
- **Resplandor** (`ObjGlow_Draw`, `GfxPost_DrawGlow`, `src/sys/gfxm_a.c`): cada modelo por su brillo, reducido a 64 x 32 (en el juego, 64 x 64), diez pasadas de desenfoque y sumado al cuadro
  (`resplandor`). Antes el modelo se sumaba encima de sí mismo, sin halo. Cada modelo deja su marca en el alfa (0x40 y 0x80) para saber de quién es cada punto; el contorno se hace por marca.
- Lo que cuestan en la PSP real no está medido: son unas quince pasadas pequeñas y dos de pantalla entera a 30 Hz.
- Vistos en PPSSPP los tres dragones (el tercero no se había visto nunca). La onda, con los datos del disco y comparada con la misma escena sin ella: el anillo crece desde el dragón y fuera de él no cambia nada. Sin comparar con la PS2 ni probar en la PSP real.

## Los rótulos y los subtítulos de la historia (28-12-2026, escrito por Claude a petición del usuario; área: menú e interfaz del combate)

- **Resultado de una pelea de la historia** (modo 8): el personaje se acababa en el borde de los 512 píxeles y el port lo alargaba hasta el de la PSP repitiendo su última columna: rayas en el hombro y el pelo, otra junto a «CLEAR!!» y el
  total de puntos lavado por la placa repetida. Tabla propia (`gAnclajesResultado`, `anclajes.c`): las placas a la izquierda, el personaje a la derecha, las líneas de lado a lado y la ventana de premios al centro. Sin alargar nada.
- **Panel del principio de cada pelea y final de cada saga** (modos 7 y 9): las piezas sueltas se tomaban por paisaje y crecían un 32 %; el título se montaba sobre el de la saga. Ahora solo es paisaje lo que dibuja `ModeBg_Draw` (`gBordesPaisaje`).
- **Subtítulos**: como los de la PS2, con lo que dice la orden 1302, que es igual en los 48 guiones: escala 0.85, línea de abajo en 428, 2 y 5 de separación, borde de (1, 2) a media luz, las líneas del guion, y en gris quien habla sin estar
  peleando. Antes iban a 1.45, partidos de nuevo y siempre en blanco. «Subtitles» en PSP Settings (`subtitulos=`, bits 11 y 12): PS2, Big (los de antes) y OFF.
- Visto: las pantallas del menú con los datos del disco, al lado de las de la PS2 dibujadas por el mismo código; los subtítulos, en la pelea 0 en PPSSPP. El gris de la ventana 1 y OFF no se han visto en pantalla. Nada en una PSP.

## Tirones a cámara lenta (28-12-2026, escrito por Claude a petición del usuario; área: bucle principal)

El bucle daba dos pasos de 60 Hz por cuadro como mucho y olvidaba el resto: cada cuadro de más de 33 ms se veía a cámara lenta (el usuario lo notó en los Z-Counter). Ahora lo que falta se guarda (`deuda`, hasta 6 vblanks; un
cuadro de más de 8 es una carga y no cuenta) y lo pagan los cuadros siguientes que vayan sobrados. Un cuadro sigue llevando una sola actualización de 30 Hz. **No arregla** una escena que vaya seguida por debajo de 30 FPS: no hay
cuadros sobrados. La parada del Z-Counter (3 y 2 actualizaciones) es la del original y no se toca. **Compila; sin probar** en PPSSPP ni en la PSP.

## El conversor de Windows y la exportación rápida (28-12-2026, escrito por Claude a petición del usuario; área: exportadores y menú)

**Exportar tarda unas seis veces menos** (de hora y media, según el usuario, a unos 15 minutos en una máquina virtual de cuatro núcleos; es una suma de tramos cortados, no una medida seguida) y sale lo mismo: 7541 de 7549 archivos, byte a byte, iguales a los de la forma de antes. Los otros ocho: los dos programas,
los dos vídeos (otra versión de ffmpeg), el informe, una pantalla de opciones, y `e08_obj` y `e14_sup`, donde cambia el último decimal según la máquina: los guiones viejos, en la misma, dan lo mismo que los nuevos.

- `bt3tex.texture` y `unpack` con numpy; las cuentas de los escenarios, en C (`rapido.c`, con gcc; sin él, numpy). `test_rapido.py` compara unas con otras.
- `tareas.py`: varios procesos que no se cierran entre un exportador y otro, y sellos en `BT3Assets/psp/hecho`: si se corta, sigue; si cambia un guion, solo se rehace lo suyo. `BT3_DE_CERO=1` lo hace todo.
- `exportar_todo.py` hace ya todo lo del combate, con `--slus` y `--afs2`. `generar_todo.sh` no cambia de uso.

**El conversor** (`Conversor/`, `MenuPSP/Logic/conversor/`): un programa de Windows que va del disco a la carpeta de la PSP sin instalar nada. Es el menú principal del juego con su código (`menu_a.c`), con otras opciones, y las siete bolas de
dragón son el progreso. No lleva datos del juego: los gráficos, la música y los sonidos salen del disco de cada uno. `COMBATE.PBP` va con un hueco (`carga_vacia.py`) que se rellena al convertir.

La lectura de imágenes (sectores de 2048 y de 2352) está probada con un disco inventado del mismo tamaño, no con uno de verdad.

Mientras no hay disco, el programa lo busca solo (su carpeta, Escritorio, la del usuario con Descargas, y todas las unidades, hasta cinco carpetas hacia dentro y 45 s como mucho; solo vale el de `TAM_AFS1`, así se salta los
modificados) y enseña una pantalla negra con siete bolas. Si no lo encuentra, un botón en medio, «Select Your ISO»; también se puede soltar el archivo encima. Corregido: con `CS_OWNDC` el recorte de cada cuadro se quedaba puesto y tapaba los siguientes; la primera pantalla, y el menú sin OpenGL, se quedaban en el primer cuadro.

**Sin comprobar**: el programa en un Windows de verdad con la escena puesta (la primera pantalla sí se abre, según el usuario), una imagen real del disco, la copia a la PSP, el ZIP, y el juego que deja, en PPSSPP o en una PSP.

## Los modos que faltaban, repeticiones, dos jugadores, efectos y la CPU (28-12-2026, escrito por Claude a petición del usuario; área: combate, menú, IA, cámara, efectos y exportadores)

Todo comprobado solo en PPSSPP y en el simulador (593 pruebas). **Nada de esto se ha probado en una PSP.**

**Modos.** Por el menú de verdad se abren y vuelven con su resultado: duelo de uno, por equipos y por puntos, consola contra consola, Mission 100, Survival, Sim Dragon, Disc Fusion (clasificación y circuitos), los
cinco torneos, entrenamiento y la demostración del título. Los rivales en cola están en `combate/cola.rs` y la IA del luchador 1 en `cpu::Piloto`. El resultado lleva sucesos, contadores y bolas de dragón.

**Repeticiones** (`combate/repeticion.rs`, `MenuPSP/Logic/psp/repeticiones.c`): ver, guardar y cargar. Se guardan los botones, la semilla y cuándo estaba leído cada modelo, y se vuelve a pelear. La misma pelea a 60 y a 30 FPS acaba en
el mismo paso. Una repetición guardada solo vale con la compilación que la grabó.

**Dos jugadores**: la sala de «1P VS 2P» (`EN_LINEA.md`), probada entre dos emuladores. En la sala no se sembraba el azar de los efectos ni el de los objetos rotos, y las ráfagas de disparos lo usan: ahora sí
(`sembrar_efectos`). Los disparos tienen además su propio azar (`Partes::azar_tiro`), aparte del de las partículas. Con esto, 1280 actualizaciones entre dos emuladores con botones al azar sin separarse. No se ha probado con dos consolas que vengan de peleas distintas.

**La CPU.**
- La carga de un golpe se borra al cambiar de acción (`Batalla::entrar`; btl_char_action.c:1182). La IA leía la del anterior y soltaba los golpes sin cargar.
- El azar de la IA sale de la semilla de la pelea: antes repetía las mismas decisiones en todas.
- Sabe que puede seguir el picado con el remate, perseguir, aparecer detrás y recuperarse en el aire (`marcar`, `Rival::marcas_ia`).
- Nivel 21, jugador quieto: golpea el 26 % del tiempo; en la PS2, el 22 % de media en 11 peleas (de 12 a 39). Antes, 19 %. A nivel 29 el port está en 28 % y la PS2 en 30 % de media en 11 peleas (de 6 a 67).
- **Dos redes de seguridad que no son del juego**, marcadas en `ia/secuencia.rs`: `plantado` (dos segundos sin moverse siguiendo un camino) y `Ia::rodear` (cinco segundos por debajo de un escenario que flota).

**Cámara y escenas.**
- Las secuencias del rival se colocan en el centro del escenario, como en la PS2 (`llenar_lugar` con su personaje). Los números del Chocolate Beam de Super Buu coinciden con cuatro grabaciones de PCSX2, y el primer paso (0x13E) dura unos 20 cuadros en los dos.
- El barrido de las cámaras de demostración sale del cuerpo donde está ahora, y la cámara atraviesa los triángulos 0x20 y 0x40.
- SELECT + izquierda o derecha cambia la distancia. SELECT solo sigue siendo R3.

**Efectos** (detalle en `EFECTOS_PENDIENTES.md`): ki blasts de objeto, bomba y disco; brillo de la mano; tipo de parte 15; absorber ki; nieve, polvo y burbujas; agua de las técnicas; técnicas de golpes; color del aura; tamaño por personaje.

**Menú**: los dragones de los deseos y el visor de personajes en 3D (`escena3d.c`), y la opción «Movies» (pantalla completa o 4:3).

**Zonas de otros equipos** que se han tocado: `efectos/`, `combate/colision.rs`, `export_psp_efectos.py`, `export_psp_clases.py`. Su equipo debería mirarlo.

**Herramientas**: `Scripts/ppsspp/pruebas/`.

## Los arreglos de la 70 sobre BT3 Port v2 (28-12-2026, escrito por Claude a petición del usuario; área: combate, cámara, IA y efectos)

BT3 Port v2 partía de la 69. Aquí se le suma lo de la 70 (su sección, «CPU Level», sacudidas, Genocide Blast, patada desde el dash, «Ready» y teletransportación, está más abajo) y lo hecho después:

- **Tamaño de los impactos cuerpo a cuerpo** según la altura de quien pega (`impacto::escala_de`, `chispa::Cola` de 8).
- **Destellos que faltaban**: al desviar un ki blast (0x2E) y al empezar la onda 0x42 (petición 0x2B, btl_act_c.c:1255).
- **Arreglado por los dos a la vez**; se queda lo de la v2: el destello del choque (`destello_de_choque`), el rayo ya lanzado que no persigue al rival (`Batalla::apunta_tecnica`) y el objetivo que no se
  pierde en un agarre.
- **El temblor de la cámara**: la v2 quitó una vibración que era un fallo; las sacudidas de los golpes son otra cosa y son del juego. Están las dos.
- **Zonas de otros equipos**: se tocan `efectos/volea.rs`, `efectos/impacto.rs`, `efectos/combate_fx.rs` y `efectos/tecnicas.rs`. Su equipo debería mirarlo.
- Simulador 576/576. Compilan el combate, el combate del menú y el menú. Dos pruebas comparadas con lo grabado en PCSX2 (`t9` y `t12`) y una pelea de 40 s con la CPU igual que en la 70. **No se ha visto en
  pantalla, ni a 30 FPS, ni con los datos nuevos de la v2, ni en la PSP real.**

## Qué pesa cuando la pelea baja de 45 FPS (28-12-2026, escrito por Claude a petición del usuario; área: gráficos, medidas)

- `graficos/caida.rs`, solo con «Debug Info» en los ajustes de la PSP: tras 8 cuadros seguidos de más de 22,2 ms, 24 cuadros llevan una señal del GE (`sceGuSignal`, seguir sin esperar) al acabar cada parte de
  `medida_cpu`, y se apunta la hora de cada una. No dibuja nada. Luego descansa 90 cuadros.
- `caida_fps.txt`, junto al juego: FPS, GE y CPU, sus partes en µs, lo que hace cada uno, el alto en pantalla y los píxeles del contorno. Se escribe cada 8 muestras, en la pausa y al acabar la pelea.
- Los argumentos de `sceGuSignal` en rust-psp van al revés: el segundo es el que manda.
- El desenfoque lejano va dentro de «terreno». Probado en PPSSPP: las partes suman el total del GE. **Falta la PSP real.**

## De cerca, las líneas de dentro solo en la cara y el pelo (28-12-2026, escrito por Claude a petición del usuario; área: gráficos)

- Medido en su PSP (`BT3MEDIR`, `.superpowers/ge/cerca.sh`): al acercar la cámara el GE pasa de 20,9 a 26,6 ms, y 4,7 de esos 5,7 ms son del contorno (1,1 ms con la cámara normal, 5,8 muy cerca).
- `celshading::Cercania`: si el contorno completo de un peleador pasa de 260 000 píxeles, el cuerpo se queda con la silueta y las líneas de dentro solo van en la cara y el pelo. Vuelven por debajo de 200 000. El cambio
  se funde en 8 cuadros, o de golpe en un corte de cámara. Con la cámara normal (180 000) no cambia nada.
- `modelo::de_la_cabeza`: las texturas con tres cuartos de sus vértices en el nodo 0x2E o lo que cuelga de él. Las tienen 694 de los 698 modelos; los otros se quedan con la silueta.
- Muy cerca, de 590 000 a 290 000 píxeles: unos 2,9 ms menos, calculado. El usuario aprobó el aspecto con las pruebas en PPSSPP. **Falta medirlo en la PSP real.**
- Descartado: no pintar las caras traseras de los peleadores gana solo 0,3 ms en la PSP real.

## El contorno repasa menos pantalla, con la misma imagen (28-12-2026, escrito por Claude a petición del usuario; área: gráficos)

- El usuario ve caer los FPS cuando la cámara se acerca al luchador. El contorno repasa cuatro veces el rectángulo de cada textura, y de cerca crece: de 39 000 píxeles de media a 364 000, con picos de 964 000
  (a los 8,4 ms por millón medidos en su PSP: 0,3, 3 y 8 ms).
- `celshading::Casillas`: cada textura marca las casillas de 16 x 16 px que pisan sus cajas, y `celshading_ge::cuatro_en` solo repasa esas. También en la silueta de cuando se pasa de `TOPE`, que se decide como antes.
- Píxeles en PPSSPP, Yermo: un 11-21 % menos de media de cerca y un 35 % en el peor cuadro. Repasando después el rectángulo entero en rojo, 0 píxeles nuevos en 40 capturas (sin las casillas, unos 1100 en cada una).
- **Falta la PSP real**, y saber cuánto de la caída es el contorno y cuánto lo demás que crece de cerca (cuerpo, sombra cel, brillo y efectos).

## La IA gasta menos CPU, con el mismo resultado (28-12-2026, escrito por Claude a petición del usuario; área: IA y colisiones)

- **La línea entre los dos luchadores** (`camino::linea_cortada`, cada actualización) probaba todos los triángulos del rectángulo que los encierra. `colision::cortada` mira solo las celdas por las que pasa (`candidatos_linea`),
  descarta por el plano antes de leer los vértices y para en el primero que corta. La cámara (`barrer_esfera`) usa el mismo recorrido y busca el más cercano; los disparos, la caja de siempre con los descartes.
- `mover_esfera_contacto` se salta los triángulos cuyo plano queda a más de un radio.
- Los datos de la IA se leen por referencia (`&'static Datos`): se copiaban enteros para leer cada byte.
- Prueba `el_camino_da_lo_mismo_que_la_caja` (con `BT3_COL` = carpeta de los `e<NN>_col.bin`): 210 000 líneas en los 35 mapas, idénticas bit a bit al método anterior.
- PPSSPP, dificultad «Muy facil», el mismo combate antes y después: esa línea, 7,5 veces más barata en e00 y 3,6 en e09; la lógica del combate, un 28 % y un 25 % menos. **Falta la PSP real.**

## El generador saca el juego completo desde cero, y el registro de lo portado (28-12-2026, escrito por Claude a petición del usuario; área: exportadores)

- **Los edificios, torres y cúpulas sencillos de Kami's Lookout, y sus sombras, ya salen del disco.** Dependían de datos horneados con Blender que solo estaban en un PC. `hornear_templo.py` ejecuta los mismos guiones
  (`Scripts/laboratorio_ps2/impostor_templo`) sin Blender, con numpy; lo llama `exportar_todo.py`. Tarda unos 5 minutos, solo la primera vez. Comparado con lo de Blender: misma malla y 0,1 % de texeles distintos.
- `generar_todo.sh todo` empieza por `requisitos` (los programas que hacen falta) y acaba con `comprobar` (`comprobar_juego.py` y `juego_completo.txt`): si falta un archivo del juego, acaba con error.
- **`Porcentaje de elementos portados.md`**, en la raíz: comparación con las guías del juego de PS2 y plan de trabajo. Su resumen se rehace con `recalcular_porcentaje.py`.

## Mezcla de animaciones, aura, subtítulos y SELECT (28-12-2026, escrito por Claude a petición del usuario; área: combate e interfaz)

- **Mezcla de animaciones en los cortes de plano**: al acabar una escena de la historia, el rival pasaba 150 ms fundiéndose de la pose de la escena a la de pelea, a la vista. `anim::cortar(lado)` deja secos los cambios de los 6 pasos
  siguientes. Se usa al acabar una escena, al empezar el combate tras las presentaciones y cuando los dos vuelven a su sitio.
- **Presentaciones de los combates normales**: sus movimientos (0x180, 0x181) entran sin fundido, como `BtlAct_Action01`; antes llevaban 0,15 s. También el bucle 0x183 de la victoria.
- **Aura en los choques**: no se dibuja con el luchador oculto (`BtlCharApi_IsHidden` en `EftAuraTask_Draw`).
- **Subtítulos**: letra a 1.45 (el juego, 0.85) y con la sombra opaca. Se parten de nuevo por palabras, en líneas parejas; los 4805 textos de las 48 peleas caben en tres líneas como mucho.
- **SELECT**: en vez de «Press SELECT», el dibujo del botón con las flechas que laten, como `HudPrompt_DrawCue`, más grande y con la palabra debajo. El dibujo del juego no lleva letras.
- Visto en PPSSPP con la compilación de diagnóstico: el registro de fundidos de la 22 (de 150 a 0 ms al acabar la escena), subtítulos y botón en la 39, y el choque de la 27. El cambio en los combates normales no se ha mirado en pantalla.
  **Falta la PSP real.**

## Las 48 peleas de la historia, y la IA en el ring del Torneo (28-12-2026, escrito por Claude a petición del usuario; área: combate, IA, sonido y exportadores)

- **Dragon History entera**: los 27 guiones que faltaban (4 a 9, 11 a 13, 16, 17, 20, 23 a 26, 29, 30, 32, 33, 35 a 38, 40, 41 y 46). `generar_todo.sh datos-pelea` exporta los 48.
- **La IA no sabía que peleaba en el World Tournament Stage**, en ningún modo: `Cpu::empezar` borraba el escenario y nadie llenaba `Luchador::pose80` (encima del ring, `suelo_flags` 0x80). Se salía sola con
  los dashes. Seis combates de prueba: antes, Nam se eliminaba solo a los pocos segundos; ahora ninguno lo hace.
- **Modo 1** (`Batalla::historia`): solo se transforma, se fusiona o cambia de luchador quien manda el guion (`form.allowed` a 0), sin burla por espera, sin las voces de las clases 14 a 16 y 34, y los sonidos bajan 0x20
  mientras hay texto.
- **Ring Out en la historia**: el suceso 0x49 y su anuncio; lo usa el guion 40.
- **Sitios del guion** (`Orden::Sitio`): quien queda bajo el suelo sube a él. En el 40, el ring está a 1,2 m y el guion pone 0: no se les veía.
- **`roster.bin`: arreglado un fallo de la entrega anterior.** `fusionar_roster` distinguía a los personajes por el nombre, y hay dos «Vegeta (second form)»: al añadir los cinco que faltaban se perdió el de la saga de Buu, con sus Super
  Saiyajin, Vegito y Super Gogeta. Ahora los distingue su primera forma (`base`), con prueba. El plantel son 97 personajes; su índice, 168 formas (las fusiones salen en dos).
- Visto en PPSSPP de principio a fin con la compilación de diagnóstico: las 27, y nueve de ellas también por otros caminos (además, la 10 y la 18 repetidas). Las fusiones de la 16, la 33 y la 38, incluidas. Arranque de las 27 con el traspaso del
  menú. No se han visto casi ninguna de las derrotas ni el choque de rayos ganado de la 11. Simulador 576/576. **Falta la PSP real y jugarlas a mano.**

## Guiones 34, 42 y 45, y las animaciones de entrada de la historia (28-12-2026, escrito por Claude a petición del usuario; área: combate)

- **Guiones 34, 42 y 45**: Goku (Super Saiyajin 3) contra Hirudegarn; Kid Goku contra King Piccolo y, por otro camino, Chi-Chi contra Tambourine; y Android #8 y Kid Goku contra Android #16. No piden órdenes nuevas.
- **Animaciones con espera** (orden 901, `-w`): se daban por acabadas al empezar si la anterior ya lo había hecho, y se saltaban. Ahora se esperan, en todas las peleas de la historia.
- **Sitio del rival en la primera escena**: si el guion no lo coloca, salía en (0, 3) y no en su salida del escenario, porque la suya se copiaba al empezar la pelea. En la 42, King Piccolo hablaba fuera de cuadro.
- Visto en PPSSPP de principio a fin con la compilación de diagnóstico: la 34; la 42 por tres caminos; la 45 por tres (con Android #8, ganando con Goku y con Goku caído). Repetidas la 2, la 14, la 18, la 22 y la 28. Arranque
  de las tres con el traspaso del menú. Simulador 576/576. **Falta la PSP real y jugarlas a mano.**

## Los cinco personajes que faltaban y cinco peleas más de la historia (28-12-2026, escrito por Claude a petición del usuario; área: combate, memoria y exportadores)

- **Spopovich, Hirudegarn, Tambourine, Nam y Android #8** ya están: el plantel queda completo (97 personajes, 161 formas). No entraban porque sus animaciones pasan de los 1200 KB de la arena (`ARENA_ANIM`),
  entre 31 y 208 KB. Lo que sobra va a bloques aparte de unos 32 KB (`COLA` en `animacion/anim.rs`), que se piden al cargarlos y se sueltan al cambiar. Agrandar la arena quitaba 424 KB a todos los
  combates y dejaba sin el banco de sonidos (528 KB) al World Tournament Stage.
- En el World Tournament Stage, Spopovich contra Tambourine sigue sin caber con ese banco: la pelea va, sin los sonidos comunes del combate. Las otras parejas probadas de los cinco lo cargan.
- **Guiones 10, 19, 27, 39 y 47**: Goku contra Cell, Bardock contra el ejército de Frieza, Broly contra Goku, Piccolo, Vegeta y Trunks, Goku contra Omega Shenron y Devilman contra Frieza y King Cold.
- **Sucesos nuevos** (`BtlChar_RaiseEvents` y `btl_char_coll_b.c`): 0x23, 0x29, 0x2A, 0x2E a 0x30, 0x41 a 0x43, 0x46, 0x47, 0x57 y 0x58. El 0x47, ganar el choque de golpes, decide el camino del guion 10; los
  demás traen frases, también en las peleas que ya estaban.
- Visto en PPSSPP: las cinco peleas de principio a fin con la compilación de diagnóstico (la 10, ganando y perdiendo el choque; la 27, por sus dos caminos), su arranque con el traspaso del menú, los cinco
  personajes en combate y un relevo a Spopovich. En la 10 no se ha visto la entrada de Gohan. Simulador 576/576. **Falta la PSP real y jugarlas a mano.**

## Diez peleas más de la historia, y la cámara que temblaba (27-12-2026, escrito por Claude a petición del usuario; área: combate, cámara y gráficos)

- **Guiones 3, 14, 15, 18, 21, 22, 28, 31, 43 y 44**: el equipo de Ginyu, Goku contra Majin Vegeta, Majin Vegeta contra Buu, la Genkidama contra Kid Buu, Dr. Wheelo, Turles, los dos Broly y las dos de
  Penguin Village. `generar_todo.sh datos-pelea` los exporta junto a los tres de la saga Saiyajin. Solo hacían falta dos órdenes: el fundido a blanco (`-W`) y el `battle 1` que acaba la pelea con un resultado.
- **La cámara temblaba en vertical en el movimiento libre**, a 30 Hz, en todas las peleas. Se calculaba dentro de `Batalla::paso`, con la gravedad ya aplicada y el suelo sin comprobar: leía al luchador
  0,023 m más bajo un paso sí y otro no. Ahora va después del contacto con el escenario (`camara_tras_escenario`), como `BtlChar_UpdateCamera`; antes solo lo hacían las reacciones. También la del rival, en
  los cortes de sus técnicas. En un combate de prueba, los cuadros en que oscilaba pasaron de 495 a 16 (sacudidas de golpes y cambios de plano).
- **Sombreado de los Super Saiyajin**: `modelo::LUZ` elegía la luz de los dos luchadores con el modelo del jugador. Un Super Saiyajin rival contra alguien que no lo era salía blanquecino, y al revés. Ahora
  mira el modelo de cada uno.
- **Relevo con una técnica del rival a medias**: al vaciar los efectos nadie levantaba 0xA8 y 0xA9, y el rival seguía hasta 5 s en su pose con el escenario a oscuras. `Ranuras::vaciar` los da por acabados.
- La técnica forzada por el guion mantiene el ki, el Blast o el Max Power que cuesta hasta que sale.
- Visto en PPSSPP de principio a fin con una compilación de diagnóstico que fija la vida y acelera el reloj; no todas las ramas. Con el traspaso del menú, solo el arranque de cada una. Simulador 576/576.
  **Falta la PSP real y jugarlas a mano.**

## La saga Saiyajin entera: Nappa y Vegeta (27-12-2026, escrito por Claude a petición del usuario; área: combate y menú)

- Guiones 1 (Tien, Chiaotzu, Piccolo, Kid Gohan y Goku contra Nappa) y 2 (Goku contra Vegeta, que se convierte en Gran Mono). `generar_todo.sh datos-pelea` exporta los tres.
- **Órdenes nuevas** en `combate/guia.rs`: técnica forzada de cualquiera de los dos y las dos a la vez (8, 8 a 12 y 25 a 29; el otro espera de pie, como la acción 7), transformación y fusión (21 a 23), Max Power
  (24), aura encendida o apagada (806 y 807), estallido (810), y `-h 0`, que mata al que pelea. Los miembros empiezan con la vida que dice el guion.
- **Choque forzado** (4 a 7): los dos se embisten y chocan al topar (acciones 5 y 6, `Batalla::embestir`), en vez de aparecer ya en el choque. También en «Common Enemy».
- Un luchador colocado a más de 0,5 m del suelo se queda en vuelo; el nivel de los cruces es la dificultad de la historia; un caído que sale de una escena se releva al momento.
- Límites: 200 voces por paquete (eran 144) y 48 guiones.
- Arreglado de paso: la carga de ki de una escena seguía encendida en la pelea; las cámaras a ras de suelo cortaban el suelo (`profundidad::rasante`); y el rival salía como silueta mientras se transformaba
  (la bandera 0x12D es de cada luchador).
- **Embestidas de un luchador pequeño contra uno grande**: no contaban como contacto, porque `bloqueado_empuje` medía con la altura propia cuando va por encima (`BtlMove_IsBlockedByOpponent`: la del rival).
  Por eso Chiaotzu llegaba a Nappa y no explotaba. Vale para todas las peleas.
- Sin portar: las frases de unos pocos sucesos (la lista, en `guia.rs`) y el sonido del estallido.
- Visto en PPSSPP con una compilación de diagnóstico que fija la vida y acelera el reloj. **Falta la PSP real.**

## Escenas en seco, destello del choque y relevo de espaldas (27-12-2026, escrito por Claude a petición del usuario; área: combate y efectos)

- **Escenas de la historia**: la orden 901 cambia de animación sin fundido salvo que lleve `-t`; el port mezclaba 0,1 s y Goku se retorcía al aparecer (`pedir_fundido_lado` en `guia.rs`).
- **Choque de golpes seguidos (0xFC)**: faltaba `BtlFx_SpawnClashFlash`: los impactos 6 y 0xD entre los dos, a escala 6 en cada cruce, con la sacudida de cámara (bit 0x2D), y a escala 3 al empezar por un tope
  (bit 0x2C). `destello_de_choque` en `main.rs`. El choque de golpes (0xFA) no lo lleva en el juego.
- **Relevo (0xF3)**: al acabar 0xEE, la media vuelta de la animación pasa al rumbo (flag 0x33, `BtlChar_ApplyRootYaw`), y el que sale sube de espaldas. También en los equipos.
- **Techo de vuelo**: el cruce de ese choque y la subida del relevo no lo respetan (flag 0x18, `Batalla::sin_techo`). El port recortaba a la pareja a 34 m cuando el camino iba a 47, y peleaban fuera de la
  pantalla: solo se veía la luz. Pasaba en algunos caminos de cada escenario.
- Visto en PPSSPP, en «Common Enemy». El destello pequeño del bit 0x2C no se ha visto. **Falta la PSP real.**

## La primera pelea de la historia (27-12-2026, escrito por Claude a petición del usuario; área: combate, sonido y menú)

- **Dragon History → Saiyan Saga → «Common Enemy»** ya no sale simulada: Goku y Piccolo contra Raditz, dirigida por el guion del disco (archivo 0x1FF).
- `combate/historia.rs`: el motor GSC (`src/sys/gsc.c`), las órdenes que usa ese guion y sus disparadores (`btl_script.c`). Solo lógica, con pruebas en el simulador contra el guion verdadero.
  `combate/guia.rs`: hace en el combate lo que manda (escenas, cámara fija, animaciones, subtítulos, voces, labios, relevos y resultado) y le cuenta los sucesos (`BtlChar_RaiseEvents`).
- Lo que pasa: escena, Goku pelea; a los 20 s SELECT (R3 en PS2) trae a Piccolo; a los 40 s, escena y vuelve Goku; a los 30 s, otra, que sigue con el choque de golpes seguidos (`forzar_choque`); y al final Piccolo lanza el Special Beam Cannon. Si Raditz cae antes, se
  gana antes. Si Goku cae en la primera parte se pierde; más adelante lo releva Piccolo. Sin tiempo límite. START salta la escena. La pelea acaba solo cuando lo dice el guion.
- `Asalto` tiene un estado más, `Guion`. Las voces van leídas de la tarjeta por un flujo propio (`FLUJO_HISTORIA`, unos 20 KB más de RAM en todas las peleas); el guion ocupa 51 KB, solo en la historia.
- Datos: `export_psp_historia.py` deja `historia_<n>.bin` y `voces_h<n>.bin`; lo llama `generar_todo.sh datos-pelea`. En pruebas.txt, `historia = <n>` pone el guion a una prueba.
- Arreglado de paso: al volver los dos a su sitio (también en el relevo por K.O. de los equipos) quedaban partículas sueltas de las técnicas; y la silueta translúcida salía en las escenas si la última
  cámara de la pelea chocaba con el escenario.
- **Objetos Z del guion**: `historia_<n>.bin` (versión 2) trae los que nombra; `Historia::cuenta` hace la suma del menú (`ItemSet_GetStats`, `BtlMember_ApplyItems`). Raditz: +25 de defensa, +20 000 de vida,
  más aguante a golpes y ki blasts y sus dos contadores (0x00 y 0x02). Goku y Piccolo, solo el de IA. La orden 13 / 14 los cambia a mitad de pelea: Piccolo recibe el 328 (habilidad 0x77, daño 999 999)
  para el rayo final. El objeto de IA (`BattleMember.aiType`) llega ahora al perfil de la CPU, también en los duelos (`ia::TIPO`).
- **No se porta**: las dos técnicas a la vez (orden 8, 8 a 12; este guion no
  las usa), la reacción forzada de Raditz ante el rayo final (aquí se queda quieto 4 s) ni las frases de los sucesos 0x31 y 0x36. Voces y textos, solo en inglés.
- Visto en PPSSPP, desde el menú: victoria por los dos caminos (el directo, hasta «CLEAR!!» y los 1000 puntos Z), derrota («FAILED»), relevos con SELECT y por K.O., y START. Los caminos largos, con una
  compilación de diagnóstico que fijaba la vida y aceleraba el reloj. Simulador 575/575. **Falta la PSP real.**

## La ropa que se rompe (27-12-2026, escrito por Claude a petición del usuario; área: combate, carga y gráficos)

- La batalla ya apuntaba cuándo se rompía (`ropa_rota`), pero el modelo no cambiaba. Ahora se carga el dañado (`c<N>_n<traje + 4>`) del mismo personaje y se queda puesto: en todas las animaciones, las
  técnicas, el relevo y la pose del final. El combate siguiente empieza con la ropa entera, y una forma que la trae entera la arregla (parámetro +0xAD).
- **Cuándo** (los sitios de `BtlAct_SetFormCurrent`): en el paso de la secuencia de una Ultimate de embestida (flag 0x80000, 17), al perder un choque de rayos, en las que se quedan con 1 de vida (0x2000), y
  uno que faltaba: **una Ultimate de rayo con el flag 0x80000 que da sin guardia** (23) manda a la acción 0x104, con su corte y el tiempo parado, y ahí se rompe (`BtlScene_CheckStageChange`, flag 0xAB;
  `Tec::remata`, `Cpu::rematar_jugador` / `rematar_oponente`).
- **La lectura**: en segundo plano desde que empieza ese ataque (`Batalla::pide_ropa`, `lector::pedir_traje`), y el paso espera a tenerla, como `BtlChange_IsLoadedFor`. Poner el modelo para la imagen unos 0,3 s
  en PPSSPP, como en una transformación. Entre dos consolas se lee en el momento, para que las dos cambien a la vez.
- Los compañeros de técnica del mismo personaje salen con la ropa rota si quien la lanza la lleva (`BtlSuper_GetThrowGauge20`, `partner::resolver`).
- No se porta: que el remate no salga con menos de 10 s de tiempo, ni que muera quien ya no tiene vida (cae como siempre).
- Visto en PPSSPP: Omega Shenron - Goku (rayo) y Goku SSJ4 - Vegeta (embestida). Simulador 570/570. **Falta la PSP real.**

## Desenfoque de lo lejano (27-12-2026, escrito por Claude a petición del usuario; área: dibujo y menús)

- No es del juego. `graficos/lejania_ge.rs`: con el escenario ya dibujado y antes de los peleadores, el cuadro se reduce a la mitad en la VRAM (media exacta de 2 x 2) y vuelve con un rectángulo a la
  profundidad de 35 m; la prueba de profundidad del GE deja pasar solo lo que está más lejos. Los peleadores, sus sombras, los efectos y el HUD van después y quedan nítidos, sin cerco.
- Coste: 32 640 píxeles para reducir y una pasada sin mezcla para volver. Sin geometría, sin RAM (la página es la del aura rápida, `aura_media.rs`) y casi sin CPU. **Lo que tarda el GE en la PSP real no
  está medido**: «Medir GE» tiene la variante «desenfoque lejos».
- Opción «Desenfoque: Si / No» en el menú de pruebas y «Blur: ON / OFF» en PSP Settings (`desenfoque=` en `ajustes_psp.txt`, bit 10 de `reservado`). Encendido de fábrica.
- La página va al final de la del aura (0xF000). Al principio daba dos fallos: restos que el brillo del sol leía en su borde (franja clara a la derecha) y, solo en PPSSPP con aceleración, un
  cuadro morado al empezar a cargar ki, porque confundía los dos búferes (misma dirección y ancho). Con el dibujo por software el cuadro morado no salía.
- Se probó una segunda pasada a la cuarta parte para lo más lejano; el usuario eligió la de una sola.
- Visto en PPSSPP con el dibujo por software (City Ruins - Evening). Simulador 568/568. **Falta la PSP real.**

## El rayo ya lanzado no persigue al rival (27-12-2026, escrito por Claude a petición del usuario; área: combate)

- El que lanzaba una técnica giraba hacia el rival hasta el final, y el rayo con él: hasta 99° en un Kamehameha de Goku SSJ4. En el juego (`BtlAct_SuperBeamHandler` y los demás rayos) sigue al
  rival en el inicio, la carga y el disparo hasta el evento 0x400 (`BtlMove_Step` modo 2), y después mantiene el rumbo (modo 6). `Batalla::apunta_tecnica`, también para la altura.
- Las de dos fases (tipo 1, como el Dragon Thunder) dejan de seguirlo al empezar el disparo. Las embestidas y la pose de la Ultimate fijan el rumbo al empezar.
- Ocho técnicas sí lo siguen todo el rato (flagsA 0x800): c27 ranura 4, c94 ranura 2 y la ranura 3 de c107, c128, c140, c141, c144 y c153. El bit sale ahora de los datos de cada luchador
  (`Tec::sigue`); antes se miraba siempre el del jugador.
- Medido en PCSX2 (Goku (Mid), 0x106, moviendo al rival de lado): lo sigue de 140° a 183,5° y con el rayo fuera se queda en 183,5° con el rival a 140°. En PPSSPP, la pelea entera de Goku SSJ4 -
  Omega Shenron: giro con el rayo fuera, de hasta 99° (100° en Omega) a 0°. Simulador 567/567. **Falta la PSP real.**

## La boca sigue a la voz en las frases del combate (27-12-2026, escrito por Claude a petición del usuario; área: combate y sonido)

- El arreglo de la 0x2E8 de Goku (End) (22-12-2026) sigue entero: código y datos iguales. Fallaban otras frases:
- **Frases sueltas del combate** (provocar, cargar, fallar, ganar un choque...): la boca hacía siempre un gesto de 0,37 s aunque la voz durase 2. En el juego siguen la pista de labios de su
  línea (`BtlChar_PlayVoice` -> `BtlObj_SetSubState(2, línea)`). Las pistas ya estaban en `charlas.bin`; ahora se leen al cargar las voces de cada luchador (`charlas::Labios`, 4 KB en total).
- **Habilidades (ranuras 0 y 1)**: su frase sonaba sin mover la boca; solo se pedían los labios de los ataques especiales.
- **Voces en japonés**: las técnicas usaban siempre los labios ingleses. Ahora van con el idioma que suena. Esto no se ha probado en marcha.
- Medido en PPSSPP, la misma pelea antes y después (Goku SSJ4 - Omega Shenron): entre el final de la voz y el de la boca, mediana de 533 ms -> 33 ms (una actualización). Con la boca de dolor puesta
  sigue abierta después de la voz, como en el juego. Simulador 566/566. **Falta la PSP real.**

## Las poses del final, en su sitio (27-12-2026, escrito por Claude a petición del usuario; área: combate y escenario)

- El que posa (victoria o derrota) se quedaba donde acabó la pelea: ganando en el aire, posaba flotando. En el juego va a un punto fijo del escenario (`BtlChar_PlaceRestart`, flag 0xF3 de
  `BtlAct_Action02` / `03`: `BtlStage_GetStartPlace(..., 1)`), en el suelo y con su rumbo. `colocar_final` en `main.rs`. El otro luchador no se mueve.
- **Datos nuevos: `escenarios_final.bin`** (`export_psp_final.py`; va en `data/stages/`). Sin él, posa donde acabó, como antes. En 10 escenarios no es el punto de `escenarios_lugar.bin`.
- La derrota (0x184) avanza 1,7 m con la raíz de su animación, que en las poses no se aplicaba: `Asalto::avance`, `mover_final`.
- Medido en PCSX2 ganando y perdiendo a 34 m de altura (Goku (Mid), Wasteland): luchador a 0,01 unidades, rumbo 0,0° y cámara a 0,01-0,04. Simulador 566/566. **Falta la PSP real.**

## El agarrado, en su sitio mientras lo llevan (27-12-2026, escrito por Claude a petición del usuario; área: combate)

- Medido en PCSX2 en los dos sentidos, alineando por el que agarra (la traza del port enseña 0x97 una actualización antes que la PS2: alineando por el agarrado parecía ir hasta 16 unidades
  desviado). El giro ya coincidía. Fallaban los 0,3 s del tirón, hasta 3,7 unidades, y la altura cuando agarra la CPU, 1,7.
- **El tirón** (`Rival::sujetar`, `mezcla_sujecion`): empieza con el lanzamiento (flag 0x8B en 0x96 / 0x99 / 0x188) y no una actualización antes; las manos y la pelvis se leen de la pose mezclada
  (`anim::nodo_mezclado`), no de la final; y el agarrado avanza a la vez hacia donde mira el que lanza (`BtlMove_Step(9, 6, 3)`).
- **La altura**: tendido antes de tiempo, el suelo empujaba al agarrado y ese empujón (chr + 0xF30) subía 2,4 unidades a la CPU. Ya no ocurre.
- 0x97 se funde en 0,3 s también en el dibujo: antes, 0,15 s en el jugador y en seco en el rival.
- Ahora: tirón a 0,2 unidades, y después a 0,15 o menos. Agarrando la CPU quedan 0,6 de altura, que ya trae ella de su arremetida. La cámara no se toca. Simulador 565/565. **Falta la PSP real.**

## El agarre del rival soltaba el objetivo fijado (27-12-2026, escrito por Claude a petición del usuario; área: combate y cámara)

- Al agarrarte, el port te quitaba el objetivo: al soltarte, la cámara se quedaba en modo libre detrás del jugador. A la CPU agarrada le pasaba lo mismo y, lejos, buscaba (0x36). Venía de leer
  `BtlHit_CheckGrab` como el agarre: es el susto de la habilidad de id 1 (reacción 9 / 0xE). El agarre 0xB4 entra como cualquier golpe, y los golpes fijan el objetivo (btl_char_coll_b.c:688).
- Medido en PCSX2 en los dos sentidos (Goku (Mid), Wasteland, por PINE): el flag 5 vale 1 en todo 0xB8 y después. `Batalla::objetivo_por_golpe`, `Cpu::empezar_reaccion` y `Cpu::recuperar`.
- La cámara, contra la de la PS2 con la misma escena: tras el agarre, el ojo pasa de 23,8 a 0,1 unidades y el rumbo de 43° a 0°. Durante el agarre se ve la del que agarra (flag 0xD3), como en
  el juego, a 1-3 unidades. Simulador 564/564. **Falta la PSP real.**

## La cámara del jugador temblaba (27-12-2026, escrito por Claude a petición del usuario; área: combate y cámara)

- **Al recibir golpes en el suelo**: la cámara se calculaba al mover la reacción, antes de separarse del rival y de apoyarse en el suelo, y leía la altura 0 en un paso y -0.023 m en el
  siguiente. Ahora va después del contacto con el escenario, como en el juego (btl_char_mgr.c): `Batalla::camara_tras_escenario`; en `main.rs`, las cámaras de técnica y la del oponente van detrás.
- **En dashes y al salir despedido**: el punto intermedio del suavizado (`por_cuadro`, camara_juego.rs) avanzaba menos en el primer paso que en el segundo y el luchador vibraba a 30 Hz.
  Con `f / (2 - f)` avanza igual. Solo cambia lo que se dibuja en el primer paso; la cuenta de cada actualización es la de antes.
- Medido en PPSSPP, la misma pelea paso a paso (Goku SSJ4 - Omega Shenron, City Ruins - Evening): pasos con vaivén de la cámara en reacciones, 29 % -> 0,2 %; vibración media en el dash
  dragón, 7,3 -> 1,9 px a 1080p. Los temblores de golpes y objetos rotos son los del original y no cambian. Simulador 562/562. **Falta la PSP real.**

## El generador deja los datos ya ordenados (26-12-2026, escrito por Claude a petición del usuario)

- `generar_todo.sh`: `datos-pelea`, `datos-menu` y `videos` acaban con los datos en su carpeta de `data/`, dentro de `RESULTADO/`; antes solo los ordenaba `juntar`. Orden nueva, `ordenar`.
- `Scripts/organizar_datos.py --desde <assets>...`: de la carpeta de los exportadores directo a `data/`, sin pasar por una `assets/` en el juego. La regla de carpetas no cambia, ni los programas.
- Los exportadores siguen escribiendo en `BT3Assets/psp/assets/`, sin carpetas: unos leen lo que dejan otros, y también lo usan las pruebas y el simulador.
- `datos-pelea` exporta también `menu_batalla.bin` y `listas.bin` (menú de pausa y listas de técnicas): faltaban al generar desde cero.
- `export_psp_mar.py` acepta el agua de City Ruins del disco original (64 x 64). Solo admitía la de 16 x 16 del AFS reducido, y desde el disco esos tres mapas salían sin mar.

## Fusión de la RemakePSPAlpha_69 (25-12-2026, escrito por Claude a petición del usuario)

- A tres bandas sobre la 64: combate, objetos Z, fusiones, CPU, cámara y red de la 69; escenarios, contorno, profundidad y objetos sencillos de esta rama. Chocaban
  `interfaz/pruebas.rs` (los campos de los dos) y este archivo (las secciones de los dos). Copia de antes en `respaldo_antes_69/`.
- Datos nuevos de `export_psp_fusion.py` ya exportados. Simulador 560/560. **Falta la PSP real.**

## Objetos sencillos, árboles y sombras en los demás mapas, uno a uno (25-12-2026, escrito por Claude a petición del usuario; área: escenario)

Lo de Kami's Lookout y City Ruins, llevado a los demás escenarios con `Scripts/extraccion/export_psp_sencillos.py` (lista `SENCILLOS` de `exportar_todo.py`). El usuario los aprueba uno a uno.

- Rocas y edificios: `reducir_malla.py` (colapso de aristas por error cuadrático) y una textura por mapa horneada con rayos, sin luz; la luz va en los vértices, leída también con
  rayos en cada copia. Las copias de un modelo comparten textura.
- Árboles repetidos: `export_psp_arboles_giro.py`, con la luz media vértice a vértice y el color de la luz del mapa. Lo de los escenarios 5, 9, 29 y 30 no cambia.
- Sombras: los polígonos de la capa mezclada del juego que miran hacia arriba, con su textura.
- `MAX_PARTES` 192 y `impostor::MAX_TIPOS` 32.
- **Wasteland (0, 23, 24)**: 6 lomas de 2 modelos, 1 358 -> 349 triángulos; 5 árboles; 4 sombras; -82 KB. PPSSPP: 60 FPS. **Falta la PSP real.**
- **Rocky Area (1, 25, 26)**: 16 rocas de 11 modelos, 4 631 -> 1 874 triángulos, -191 KB. Sin textura nueva: cada cara lleva la del juego que tiene debajo (`del_juego`), porque
  pintadas las vetas salían borrosas; un modelo suelto puede llevar varios lotes, uno por textura (`Parte::suelto`). La malla, con vértices recolocados (`reducir_forma`).
  **Los datos necesitan este programa.** PPSSPP: 60 FPS, CPU del mapa 457 us (484 antes). **Falta la PSP real.**
- **Planet Namek (2)**: 17 objetos de 9 modelos, 6 592 -> 1 268 triángulos, 8 sombras, -163 KB. Casas, nave e islotes, pintados; los 11 árboles, con la textura del juego.
  PPSSPP: 60 FPS. **Falta la PSP real.**
- **Dying Namek (3)**: 7 montones de losas de 6 modelos, 1 732 -> 749 triángulos, -89 KB, con la textura del juego. PPSSPP: 60 FPS. **Falta la PSP real.**
- **World Tournament Stage (4, 27)**: la caseta y las 2 sombrillas, 960 -> 283 triángulos, con la textura del juego; 11 sombras de día y 3 de tarde; -34 KB. Los 8 muros con arbusto
  se quedan como están: ya son sencillos. En pelea quedan 1,1 MB libres, como antes. PPSSPP: 60 FPS. **Falta la PSP real.**
- **Cell Games Arena (6, 28)**: montículos, 2 agujas, tanque y nave, 3 415 -> 1 211 triángulos con la textura del juego; 14 sombras; -261 KB. Las losas del ring (`fijos`) llevan siempre el
  modelo del juego: como cartel se levantaban, y sencillas dejaban grietas. `puntas` de `reducir_forma`: las agujas no pierden la suya. PPSSPP: 60 FPS. **Falta la PSP real.**
- **Supreme Kai (7)**: 5 árboles en una textura, 12 sombras, y tocones, tronco y roca siempre con el modelo del juego (64 a 101 triángulos); -119 KB. PPSSPP: 60 FPS. **Falta la PSP real.**
- **Hyperbolic Time Chamber (8)**: casas laterales, relojes y postes, 3 991 -> 1 138 triángulos con la textura del juego; el edificio, siempre el del juego; sin sombras; -58 KB. En pelea quedan
  1,5 MB libres. PPSSPP: 60 FPS. **Falta la PSP real.**
- **Mountain Road (10, 33)**: 18 pinos en una textura, cada uno con el tono de su sitio (`color` de la parte); el camión, hecho a mano en 58 triángulos (`camion_mountain.py`; 2 042 en el juego);
  rocas y trozos de carretera, siempre los del juego (como cartel se levantaban); 8 sombras; -370 KB. PPSSPP: 60 FPS. **Falta la PSP real.**

## Lo lejano y las sombras parpadeaban (25-12-2026, escrito por Claude a petición del usuario; área: escenario)

- Vídeo del usuario en la PSP real, City Ruins: superficies y sombras lejanas que se pelean por el mismo píxel. La profundidad del GE tiene 16 bits y el plano cercano estaba fijo a
  0,2 m: a 200 m no se distinguen 3 m. Las sombras de objetos, encogidas un 0,3 % hacia el ojo, fallaban desde unos 40 m.
- `graficos/profundidad.rs`: el plano cercano se aleja en cada cuadro hasta donde no corta nada (lo que la CPU recorta, los lotes enteros y los peleadores), con tope de 1 m en
  la pelea (los efectos no se miran) y de 3 m en las vistas y poses. Cinco y quince veces más precisión lejos. Si la cámara salta, vuelve a 0,2.
- Los descartes por esfera siguen en `CERCA` (0,25): lo que queda entre el ojo y el plano tiene que seguir contando. Solo se mueve el corte (`recorte`).
- `SOMBRA_CERCA` tiene cuatro tantos, según la distancia. PPSSPP solo enseña el fallo con el dibujo por software (`SoftwareRenderer = True`). **Falta la PSP real.**

## El contorno completo hundía los FPS en la presentación (25-12-2026, escrito por Claude a petición del usuario; área: gráficos)

- Medido en la PSP real, Kami's Lookout: 132 a 135 ms de GE en la segunda vista del escenario y 70 a 90 ms en las entradas; sin el contorno, 28,6. En pelea, 18.
- `celshading::rect_pantalla` y `caja_pantalla` daban la pantalla entera para un peleador detrás de la cámara, y el contorno completo la repasaba cuatro veces por cada código de
  textura: 12,5 millones de píxeles. Ahora lo de detrás no ocupa nada: 0 en esa vista, 0,2 a 1,6 millones en las entradas y lo mismo de antes (0,24) en pelea.
- En la PSP son unos 8,4 ms por millón de píxeles. `celshading_ge::TOPE`: por encima de 2 millones, solo la silueta. PPSSPP no enseña nada de esto.

## Fusión de la DBZ BT3 64 con los cambios de escenario (25-12-2026, escrito por Claude a petición del usuario)

- Fusión a tres bandas sobre la 62. Copia de antes en `respaldo_antes_64/`. Todo lo de las dos partes sigue; esto es lo que se tocó para unirlas:
  - Abrir archivos: todo pasa por `mods::abrir` (mods, `data/`) y, si no hay `data/`, por `lector::abrir_en_assets`, que conserva el reparto `assets/p e m o` de antes.
  - Sonido: mono de la 63 y después el limitador; los bancos salen suavizados en los dos idiomas (`export_psp_sonido.py`).
  - `pruebas.rs`: campos de los dos.
- Datos nuevos de la 63 y la 64 ya exportados, con las voces japonesas.
- Simulador 539/539. PPSSPP: menú, duelo en City Ruins, pausa y vuelta al menú desde `RESULTADO`. La RAM libre en la pelea baja unos 500 KB respecto a la versión sin la 64. **Falta la PSP real.**
- **Arreglado: «out of memory» al transformarse.** No era memoria: `casillas.bin` (contorno interior) era el archivo 26 de la lectura por adelantado (`datos/lector.rs`) y había 25 huecos. Fallaba en cualquier
  mapa. Los huecos salen ahora de las propias listas. Todo `panic` se ve en la PSP como «out of memory»: rust-psp pide 8 MB para escribir el mensaje y no los hay.
- `transformacion_sin_paron.patch` sigue sin aplicar.

## Sombras de los peleadores: dirección de cada mapa y sin sumarse (25-12-2026, escrito por Claude a petición del usuario; área: gráficos)

- El port usaba en todos los mapas la luz del 0. `sombra_suelo::CAIDA`: rumbo y largo de los 35, de la luz de cada archivo (StgDataA +0x1C); en 5, 9, 29 y 30, los de las sombras de
  objetos del port, medidos en las del juego, para que caigan paralelas.
- `escenario::recortar_sombras`: las sombras de objetos (`SOMBRA`) se borran de la silueta en su página de 128 x 128, antes de llevarla al suelo; así la del peleador no las oscurece. No es
  del juego (allí se suman). Solo en los mapas con esas sombras y a la altura del suelo del peleador.
- PPSSPP: 60 FPS; de 20 a 60 us de CPU con un peleador junto a una sombra. Simulador 509/509. **Falta la PSP real.**

## Modelos sencillos, árboles, mar y sombras de City Ruins (25-12-2026, escrito por Claude a petición del usuario; área: escenario)

Escenarios 9, 29 y 30. Los genera `exportar_todo.py`.

- `Scripts/extraccion/export_psp_impostores_ciudad.py`: 7 modelos repetidos en 23 edificios y coches, de 22 a 72 triángulos, con una textura común de 256 x 256 y 16 colores
  casi grises. El color de cada copia y la luz del mapa van en los vértices (idea del usuario). Se hornea lanzando rayos a la malla del juego, sin Blender.
- `escenario.rs`: un DE_LEJOS con un solo lote (`Parte::suelto`) sustituye solo a la versión entera; al romperse se desvanece sobre la rota del juego. Lleva la tapa del suelo.
- Los 10 árboles, con una textura de 8 + 8 vistas (`export_psp_arboles_giro.py`). `export_psp_sombras.py` recibe ahora el escenario: rumbo 110 grados y 0,81 m por metro.
- `impostor::cabe`: un modelo o una sombra que entra entero en las coordenadas del GE ya no pasa por la CPU, aunque sus triángulos sean grandes. También en Kami's Lookout.
- Regla del más cercano (`impostor::Cercanos`, `Parte::regla`), también en Kami's Lookout: entre la distancia mínima y la máxima, solo el visible más cercano de cada tipo lleva
  el modelo del juego. Simulado con 4000 cámaras: 13 % menos triángulos de objetos en City Ruins y 3 % en Kami's Lookout; cuesta 12 a 16 us de CPU en PPSSPP.
- El mar (`export_psp_mar.py`): se veía el cielo entre las islas porque son dos capas mezcladas que no se exportaban (`R_MEZCLA`). Va como superficie (`e<NN>_sup.bin`), sin tocar el
  programa: una capa de 73 triángulos con el reflejo ya mezclado. 40 a 55 us de CPU en PPSSPP y 15 KB. Su textura de 16 x 16 y 4 bits va repetida a 64 x 64: el GE no admite filas de 8 bytes. Con 2 capas, como en el juego, se ve casi igual.
- Paredes redondas: la textura se hornea por ángulo y altura; desde las caras planas, las filas de ventanas salían arqueadas.
- PPSSPP, escenario 9: RAM -355 KB; CPU del mapa en combate 1034 us (1052 antes); 60 FPS. Simulador 507/507. **Falta la PSP real.**

## Las 8 palmeras de Kami's Lookout, que no se veían (25-12-2026, escrito por Claude a petición del usuario; área: escenario)

- Son objetos animados del escenario: el juego los dibuja con `StgModel_DrawAnims` (stgm_a.c) desde el miembro 9 del archivo del escenario, que el port no exportaba.
- `Scripts/extraccion/export_psp_mecidos.py` añade 8 partes con `rota` = 4, una textura (hoja y corteza juntas) y una sola malla para las ocho: 76 triángulos (356 en el juego), a petición del
  usuario; sin impostor. Se mecen como en el juego: tres huesos y un coseno de 75 pasos de 30 Hz (`impostor::Vaiven`, `escenario.rs::dibujar_mecidos`, huesos del GE).
  Las 75 posturas se calculan al cargar; por palmera, tres matrices y un dibujo. CPU en PPSSPP, en combate: 16 µs (33 sin la tabla) y 18 µs su sombra (50 antes de separarlas).
  De cerca, `dibujar_sombras` usa los trozos sueltos en vez del grupo junto: solo pasa por la CPU la sombra que lo necesita. Partir sus triángulos ahorraba
  7 µs más por 19 KB: no se ha puesto.
- Al romperse desaparecen y quedan el tocón y los trozos que ya había. `export_psp_sombras.py` les pone su sombra del juego, quieta como allí.
- PPSSPP: 60 FPS. Simulador 506/506. **Falta la PSP real.**
- Los escenarios 4, 12, 17, 18 y 27 también tienen objetos animados sin exportar.

## Sombras sencillas de los objetos rompibles de Kami's Lookout (25-12-2026, escrito por Claude a petición del usuario; área: escenario)

Las del juego van en las capas
mezcladas (grupo 5), que no se cargan con «Transparentes: No»; con «Sí» se ven las del juego y no estas.

- `Scripts/extraccion/export_psp_sombras.py` añade a `e05_obj.bin` 15 partes con `rota` = 3 (33 KB). Rumbo y largo, medidos en las sombras del juego: 17 grados y 0,68 m por metro de alto.
- Edificios: la silueta del modelo sencillo aplastada en el suelo, sin textura. Árboles: los polígonos de su sombra del juego con la silueta de su impostor vista desde la luz.
- `escenario.rs::dibujar_sombras`: con nada roto, una malla por grupo; con algo roto, por trozos, que se desvanecen con su objeto (`impostor::trozo`).
- No usar `sceGuDepthOffset`: vuelve a poner el rango de profundidad y estropeaba el resto del cuadro. Las sombras se encogen un 0,3 % hacia el ojo.
- Un EBOOT anterior no las dibuja, sin más problema. PPSSPP: 60 FPS. Simulador 505/505. **Falta la PSP real.**

## Los árboles rompibles de Kami's Lookout en una sola textura (25-12-2026, escrito por Claude a petición del usuario; área: escenario)

- Los 26 árboles son el mismo modelo girado, y tenían 24 imágenes de 4 + 4 vistas (504 KB). `Scripts/extraccion/export_psp_arboles_giro.py` busca el giro de cada uno y
  los pasa (`exportar_todo.py` lo llama) a una textura de 256 x 256 y 16 colores con 8 + 8 vistas, cada 45 grados: 462 KB menos.
- `impostor::Vistas`: la última palabra de la parte (`grupo`) lleva 8 | giro << 16; con 0, las 4 + 4 de siempre. **Los datos nuevos necesitan este EBOOT**: con uno
  anterior los árboles salen dobles y estrechos.
- La luz es la media por altura: la de cada cara no vale al girar. PPSSPP: 60 FPS, mismo GE. Simulador 505/505. **Falta la PSP real.**

## Impostores 3D de los edificios de Kami's Lookout (25-12-2026, escrito por Claude a petición del usuario; área: escenario)

No es del juego. Los pone `Scripts/extraccion/export_psp_impostores.py` (lo llama `exportar_todo.py`) con lo horneado en
`BT3Assets/impostores/templo/`; sin esa carpeta se quedan los carteles.

- En lugar de un cartel por segmento, un modelo sencillo con una textura de 256 x 256 sustituye a los cuatro (objetos 0 a 3, 4 540 triángulos y unas 30 texturas)
  con la cámara a más de 45 m. Se dibujan 702 triángulos con el edificio entero; en total tiene 762.
- **Roturas**: la malla va en trozos con la misma línea de rotura que el original. El trozo del objeto roto se desvanece en 0,7 s (`impostor::Caidas`) y deja
  ver el interior (tambor, suelo y bóveda, 60 triángulos), que solo se dibuja con algo roto. Los suelos de los pórticos se quedan.
- `escenario.rs`: parte de `e<NN>_obj.bin` con `rota` = 2 (`DE_LEJOS`), `ancho` = distancia y la última palabra = los objetos que sustituye; sus 7 lotes son los
  trozos (`impostor::trozo`). Un EBOOT anterior la ignora.
- Guiones en `Scripts/laboratorio_ps2/impostor_templo/` (Blender 5.3 y WSL): sacan el edificio, hornean la textura con rayos desde sus mipmaps de 64 px o menos y la
  meten en los archivos. La luz va en los vértices, y las cúpulas repiten un cuarto de vuelta. Las rutas son las de la sesión: hay que ajustarlas.
- No se imita: el trozo de toldo que queda junto al portal derecho, el murete del fondo y los cascotes del borde.
- **Torres y cúpulas pequeñas** (objetos 4 a 9): igual, cada una con su modelo y una textura común de 256 x 128. Cúpula: 262 triángulos (el juego, 992), a más
  de 35 m; torre: 152 (450), a más de 40 m. Rotas dejan la base con el mosaico (34) y una marca en el suelo (2).
- PPSSPP, cámara en alto, con todo frente a los carteles: triángulos 4 702 -> 3 297, GE 4 026 -> 3 775 us, RAM +95 KB (ya sin los nueve carteles viejos), 60 FPS
  también con roturas. Simulador 504/504. **Falta la PSP real.**

## Cúpulas del cielo con menos texturas: escenarios 5, 7, 16 y 24 (25-12-2026, escrito por Claude a petición del usuario; área: escenario)

`Scripts/extraccion/export_psp_cupula.py`, detrás de `export_psp_cielo.py` (lo llama `exportar_todo.py`; `BT3Extractor.exe` no). El programa no cambia.
Las texturas de la cúpula quedan en 256 x 256, elegido por el usuario tras ver la comparación: el cielo sale algo más suave, sobre todo en el 5.

- **5, Kami's Lookout** (870 160 -> 441 184 bytes): cielo, mar y anillo de nubes fijo en dos franjas y dos tapas, sobre una malla con el perfil de la del juego.
  El sol, que está cerca, y las nubes que se mueven siguen aparte.
- **7, Supreme Kai's World** (611 984 -> 378 480): la capa de nubes fija, pintada en la cúpula. **24, Wasteland - Night** (602 592 -> 352 912): igual, y la luna a 128 x 128.
  En los dos la malla de la cúpula es la del juego; su color de vértice pasa a la textura, y se quita la raya vertical donde se juntan las dos mitades.
- **16, Outer Space** (343 520 -> 146 912): solo la textura, de 512 x 512.
- Se probó un cubemap de caras planas: al moverse la cámara doblaba el horizonte. Descartado.
- PPSSPP: 60 FPS en los cuatro. **Falta la PSP real** para saber si gana GE.

## Contorno completo: líneas del pelo, la cara y la ropa (25-12-2026, escrito por Claude a petición del usuario; área: gráficos)

Menú «Contorno: No / Silueta / Completo» (por defecto Completo). En `pruebas.txt`, `contorno_completo = no` deja la silueta.

- **Por qué faltaban**: en el juego el número del alfa es la casilla de la textura + fila del peleador × 15 (`BtlObjMdl_InitAlphaSlots`,
  sys/gfxm_e_b.c) y `ObjOutline_Draw` traza la línea donde cambia. El port dejaba un solo número por peleador.
- **Alfa del cuadro** (`graficos/brillo.rs`): bits 6-7 el peleador, 1-5 el código de la textura, 0 la marca de la línea. Las del mismo peso de brillo
  comparten el principio del código, así el brillo sigue con una prueba por peso. El traje que más pide usa 24 códigos de 32.
- **Pasada** (`celshading_ge::contorno`): una por código y solo en su rectángulo, que sale de una caja por hueso y textura (`modelo::cajas`, 16 B cada
  una al final de la arena). Sin sitio para ellas, con la cámara dentro del cuerpo o con menos de 56 px de alto, solo silueta.
- El color y el orden son los del juego (resta 0x64, y el brillo después). Se probó en negro y después del brillo; al usuario no le gustó.
- Dato nuevo (opcional): `casillas.bin` (41 232 B, `export_psp_casillas.py`, del AFS; `exportar_todo.py`, no `BT3Extractor.exe`). Sin él, una casilla por textura.
- «Medir GE» tiene la variante «contorno completo».
- PPSSPP, dos Goku en reposo: CPU +266 us; GE +9 us, que no vale como medida. Simulador 503/503. **Falta la PSP real**, que es donde cuenta el GE:
  se estiman de 0,3 a 0,8 ms.

## Cubo de la transformación a 256 x 256 (24-12-2026, escrito por Claude a petición del usuario; área: escenario)

- Caras de 256 x 256 en vez de 128 x 128. El fondo pide 640 KB (antes 320): la imagen se desenfoca sobre sí misma, sin segunda copia. En el World
  Tournament el suelo nítido baja de 32 a 16 m por la memoria.
- Se dibujan en la página de pantalla del cuadro que aún no ha empezado, tras esperar a que deje de verse: en la del brillo del sol no caben.
- `desenfocar` suma los tres colores en una palabra y las caras quedan reordenadas para el GE. En PPSSPP la transformación dura lo mismo que con 128.
- **El cubo del Dragon Fist queda apagado** (`decorado_tec = si` en `pruebas.txt` lo enciende). En la PSP real, en Namek: 40 FPS con el mapa y 39-40 con
  el cubo; CPU 14,9 / 13,1 ms y GE 23,9 / 24,3 ms. Manda el GE, y lo que pesa son el dragón y los efectos.
- Simulador 501/501. Falta la PSP real.

## Decorado en el Dragon Fist de Goku SSJ3 (24-12-2026, escrito por Claude a petición del usuario; área: escenario, técnicas)

No es del juego. Mientras está a la vista el dragón de la 0x2BC, el cubo del decorado de la transformación y su trozo de suelo se dibujan en lugar del mapa.

- El mapa **sigue en memoria**: solo deja de dibujarse. El dragón ya tenía su sitio (`ARENA_PARTNER`); aquí lo que sobra es dibujo, no memoria.
- Se captura en el paso anterior de la secuencia, desde donde `lugar_paso` va a colocar a la pareja, y se cambia en el corte de cámara, sin fundido.
- `decorado::mitades`: el horizonte del cubo va a la altura de la cámara y la base no se mueve. Antes, al subir la cámara, asomaba una franja de cielo.
  También vale para la transformación.
- Sin memoria para el fondo (576 KB libres contando el margen), con el mapa, como antes.
- Más técnicas: añadir su id a `decorado::TECNICAS`; solo sirve para las que traen un modelo (partner). La Genkidama no lo trae y necesita otra señal.
- `pruebas.txt`: `decorado_tec = no` la deja con el mapa. `registro.txt` da FPS, CPU y GE del tramo en los dos casos.
- PPSSPP, media del tramo (6,7 s), con el mapa y con el cubo: CPU 4009 / 3609, 4542 / 3526 y 4581 / 3605 us, y GE 3052 / 2885, 3425 / 2842 y 3670 / 2975 us
  (mapas 0, 2 y 4). Simulador 500/500. **Falta la PSP real**, que es donde cuenta el GE.

## Tras la DBZ BT3 62: carga de mapas, personajes y transformaciones (24-12-2026, escrito por Claude a petición del usuario; área: datos)

La PSP recorre la lista entera de una carpeta en cada apertura, y `assets/` tiene 5317 archivos: ~125 ms por archivo. La 61 y la 62 tienen el mismo
`lector.rs`. El `ordenar_assets.bat` de entonces no servía: en FAT la lista de una carpeta no encoge al sacarle archivos y `p/` quedaba dentro de ella.
La misma forma (3077 KB) tardó en la PSP real 6764 ms sin ordenar y 6831 ms ordenada.

- `datos/orden.rs`: `p/<N>/` personajes con sus voces, `e/<NN>/` escenarios, `m/` música, `o/` objetos de las técnicas. En `assets/` quedan 39 archivos.
- `lector::abrir_disco` busca ahí y, si no está, suelto. Ahora también abren con ella los mapas, el sonido y los caminos de la IA.
- `ordenar_assets.bat` crea una carpeta `assets` nueva y pasa todo a ella. `generar_todo.sh juntar` ya la deja repartida (`ordenar_assets.py`).
- `mezclador::contar_pistas` busca por mitades: abría las 178 músicas en cada arranque, también en el de cada combate desde el menú.
- `registro.txt` dice `assets en carpetas: si` y `mapa cargado en N ms`.
- Simulador 497/497; en PPSSPP, igual con carpetas y sin ellas. **Falta medir el tiempo en la PSP real.**

## Tras la DBZ BT3 62: suavizado, limitador y reverb (24-12-2026, escrito por Claude a petición del usuario; área: sonido)

- **Suavizado** (`suavizar_banco.py`, `suavizar_vag.c`): la SPU2 redondea los agudos al cambiar de frecuencia. Va puesto ya en los bancos, al
  exportarlos, y no gasta CPU en la PSP. La curva es una aproximación. `export_psp_sonido.py --sin-suavizar` los deja como en el disco. Necesita gcc.
  Las frases, los efectos largos y la música (ADX) no se tocan.
- **Limitador** (`sonido/salida.rs`): lo que pasaba del máximo se recortaba en seco; ahora baja el volumen un instante. Retrasa el sonido 1,5 ms.
- **Reverb** de golpes y voces, sin la música ni el fondo. **No es del juego.** Se elige en Musica > Reverb: No, Ligero (al arrancar) o Medio.

## Tras la DBZ BT3 62: voces en inglés (24-12-2026, escrito por Claude a petición del usuario; área: sonido)

El exportador tenía los idiomas al revés. En el juego, el bit 0 de `gSaveData->flags`, puesto de fábrica, elige las voces inglesas: frases `0xCC32`,
bancos `0xC7B` y locutores `0x10B6C`. Sin él salen las japonesas (`0x8D4E`, `0xBDA`, `0x10B34`), que es lo que se exportaba. Ahora
`export_psp_sonido.py --combate` saca las inglesas, también los bancos de gritos, y `--japones` las otras. Las pistas de labios ya eran las inglesas.

## Tras la DBZ BT3 62: archivos abiertos del sonido (24-12-2026, escrito por Claude a petición del usuario; área: sonido)

La PSP real admite 10 archivos abiertos en todo el programa, y PPSSPP no lo imita. El sonido de la 62 dejaba 8 abiertos y no los cerraba al salir
del combate; la carga de un mapa abre otros 7 a la vez. Con eso, el segundo combate sin cerrar el programa podía quedarse sin parte del mapa.

- `mezclador::soltar_archivos` y `main.rs::soltar_sonido_combate`: antes de cargar un mapa se cierran las frases, los efectos largos, los bancos de
  voz y el fondo. La siguiente actualización del combate los vuelve a abrir.
- Los dos reproductores de efectos largos comparten un solo archivo: durante la pelea quedan 7 abiertos en vez de 8.
- Sin probar en la PSP real.

## DBZ BT3 66 (25-12-2026, escrito por Claude; área: combate y sus efectos)

- **Objetos Z** (`combate/objetos.rs`, nuevo; `BtlMember.ability` y `bonus`): las 128 habilidades y los siete niveles, en vida, ki, Blast, Max Power, daño, defensa, ki blasts,
  velocidades, carga, relevos, esquivas y lo que da cada segundo. El menú los pasa de cada miembro del equipo (`MenuPSP/Logic/combate/traspaso.rs`); en un guion, `objetos1` y
  `objetos2`. Contra la PS2 (t70 a t72, con los mismos bits puestos en la memoria): el combo con siete objetos y niveles, el ki y el daño quitados iguales en todas; quedan la fase del
  contador de un segundo y el tercer ki blast, que se dispersa al azar.
- **Lo que dejan puesto las habilidades de Blast 1** (`combate/puestas.rs`, nuevo; chr + 0xE00..0xE3F): esquivar golpes o técnicas, no inmutarse, dureza, el medidor sostenido, los
  aumentos con tiempo. `BtlChar_BindObject` lo quita todo al cargar un modelo.
- **Esquivas de técnicas y de carreras** (+0x106C y +0x107C, `BtlColl_TryDodge`, `BtlHit_CheckRush`): una carrera puede fallar y el que la hace se queda como en el juego.
- **Flag 0xBA**: con el escenario entre las dos cabezas no hay golpes, ni aparecer detrás o delante, ni búsqueda.
- **Los que esperan en el equipo** recuperan 100 de vida y 1000 de ki por segundo.
- **Fusiones en mitad de la pelea** (`combate/formas.rs`, nuevo; `BtlAct_Fusion`, `BtlAct_CanFuse`): el baile (0xF1) y los pendientes (0xF2), con R3 mantenido doce
  actualizaciones y ←, ↑ o →, las barras de cada una y un compañero vivo en el equipo. Los dos se juntan: vida, vida máxima, objetos y niveles; el compañero sale del equipo.
  La consola también se fusiona (`BtlAiSense_CheckBit57`, acción 0x59). Vistas en PPSSPP cinco de las siete:
  Super Gogeta (también de la consola), Vegito, Super Vegito, Gotenks y Gogeta SSJ4; las otras dos usan las mismas escenas.
- **Transformaciones con escena**: los monos gigantes (0xEE, en el centro del escenario, con su cámara y la luna o la bola de luz), Cell (0xEF, con el androide que absorbe)
  y la Pilaf Machine (0xF0). Antes todas eran la 0xEC. Los que miran la luna solo pueden en los seis escenarios que la tienen (`CON_LUNA`).
- **A qué se puede cambiar** (`formas::cambios_de`): las ranuras del personaje (← ↑ → ↓ y la de siempre) y nada más. Se podía llegar a Vegito, Gogeta o Gotenks
  transformándose y sin pagar, y ↓ volvía a la base a quien no puede. Lo que da la forma nueva (parámetro +0xAD): 5000 o 10000 de vida, el ki entero, la ropa entera.
- **Efectos, cámara y voces de la CPU al transformarse**: solo los tenía el jugador.
- **Archivos nuevos** (`export_psp_fusion.py`; no se comparten): `c<N>_camtr.bin` de 34 personajes, `c<N>_n<traje>_pmov.bin` de 25 y `comun_luna.bin`. Sin ellos la escena
  dura lo mismo, sin sus animaciones ni sus cámaras.
- **Esquivas**: el paso de desvanecimiento de una esquiva (a tiempo, con objetos o con una habilidad) no se movía del sitio; ahora rodea al rival como el otro (t72/09).
- **Objetos que miran el escenario**: tomaban el número del menú por el del juego.
- **Sonido 2 del escenario al salir de 0xD4**: solo si acaba tumbado; un golpe que la corta no lo pide (t70).
- **«CPU Level» Hard y Extreme, más listas y no más fuertes** (`ia::A_TIEMPO`, `Cpu::defensor_cpu`; no son del juego): sin niveles de estadística de más. Piensan como en el 29,
  reaccionan más veces (`Ia::reaccion`, también en la condición 20) y al 25 % / 55 % de los golpes que ven venir aciertan a tiempo el botón: desvanecimiento si el golpe lo admite,
  Z Counter si no. Lo que se puede hacer lo deciden las reglas de siempre (libre, animación, primer golpe). No va en red.
- **Sacudidas de la cámara** (`ChrCam_AddShake` y `BtlCharApi_ShakeCamsNear`): la de cada golpe que recibe el jugador se tiraba (`self.jug.temblor = None`). Faltaban las de los ki
  blasts (3, 0.1), las habilidades (3, 0.2), la guardia ante una técnica (5, 0.3), cada golpe de una técnica (5, 0.3 a los cercanos), el rayo contra el escenario (3, 0.5), el
  evento 46 de la animación (3, 0.3) y las técnicas de varios disparos (10, 0.1 en cada uno). Las cercanas van ya según la distancia. El giro de la sacudida se queda en
  `cam->rot` y se suma al siguiente; antes se tiraba en cada paso. Los flagsA de las técnicas del oponente eran los del jugador (`Tec::flags_a`).
- **Genocide Blast de Super Buu (0x155) y las ráfagas que suben y caen** (tipos de apuntado 7 y 8): no salía nada hacia el rival. `gEftVolleyAimScripts` está a cero en el volcado de la
  descompilación, pero no en la memoria del juego (0x2C46B0 -> 0x2C4620 / 0x2C4660): `EftVolleyAim_Update` portado entero (`efectos/volea.rs`).
- **Patada desde el dash (0x58)**: va derecha al rival en rumbo y en altura (`BtlMove_SteerAtOpponent`); giraba a 9° por actualización y no subía ni bajaba.
- **El «Ready»** (`Entrada::de_ready`, btl_input.h:82): en los 2 s antes del «Fight!» los dos solo se mueven, hacen el dash, se cubren, suben y bajan. Antes ya se podía pegar.
- **Teletransportación (0xFF / 0x100)**: su sonido (0x20) al 80 % de la animación (`btl_act_h_b.c:2059`).
- **La CPU perdía sus objetos Z al empezar** (`Cpu::empezar`): las habilidades y los niveles del equipo de la consola se borraban y peleaba sin ellos.
- **Fusiones y escenas contra la PS2** (t68 y t68b, RESULTADO_68 de Claude Code): Super Gogeta, Vegito, Super Vegito, Cell con el 17, Raditz de noche y Vegeta (Scouter)
  empiezan y devuelven el mando en la misma actualización (437, 519, 519, 514, 361 y 356). Las Potara acababan una más tarde (`btl_act_h_b.c:1180`). El compañero lleva ya
  los sonidos de su animación (`BtlFxObj_PlayEventSounds`), unas dos actualizaciones tarde por la cola de sonidos. Falta el efecto largo 0xD9DC de las Potara (t286).
- **Desvanecerse no para los efectos** (`main.rs`): con el jugador 1 desvanecido se saltaba el bloque entero de los efectos, y los rayos, los ki blasts, las auras y los
  impactos de los dos se quedaban quietos y sin dibujar. Ahora solo no se dibuja él (`modelo::OCULTO`), como ya hacía el rival (t74/03 y 04, iguales a la PS2).
- **Una técnica esquivada no deja resultado** (`BtlColl_TryDodge`): el rayo sigue su camino en vez de pararse en el sitio. Con la frase 0x1F del que se libra.
- **Las carreras tocan cuando toca** (`BtlHit_CheckRush`): solo con el empuje entre los cuerpos (`BtlMove_IsBlockedByOpponent`); la distancia de más que había las adelantaba una
  actualización. La esquiva entra en la misma (t74/06 a 08).
- **Órbita y separación** (etapa 7: `BtlMove_PushOut` y `BtlMove_ApplyOrbit`): la órbita se rehace con los dos ya separados, contando la raíz de la animación del jugador que
  aún falta. La acción ve al rival donde acabó la actualización anterior. En t73/02 y 04 los dos siguen el camino de la PS2 a unas 0,2 unidades; antes, de 10 a 25.
- **Al empezar un paso** ya no se mira el progreso de la animación anterior: resbalaba 0,9 unidades.
- **Tras una esquiva el combo sigue en su dirección**: el flag 0x8A solo lo baja un golpe que llega (`BtlHit_ApplyHit`) o una guardia.
- **Derribos**: 0xDA..0xDD frena desde la primera actualización, y tumbado no cambia de animación durante el fundido (flag 0x34; btl_act_a.c:3402). Resbalaba de 2 a 4 de más.
- **Ki blasts que no inmutan**: sin quejido (`BtlColl_HitByBlast`).
- **La CPU cambia de compañero** (`BtlAiSense_CheckBit58`, `BtlAiPick_SwitchMember`): con poca vida y poco ki llama a otro. Solo lo hacía al caer uno. Visto en PPSSPP.
- **Transformarse y fusionarse también en la frenada del dash** (btl_act_d.c:842).

## DBZ BT3 65 (25-12-2026, escrito por Claude; áreas: combate, cámara y red)

- **Cámara 1:1** (`camara/camara_juego.rs`). El yaw, el lado y el suavizado se calculan una vez por actualización, desde el valor de la anterior, como
  `ChrCam_UpdateInput` y `ChrCam_Update`; el primer paso de 60 Hz solo enseña un punto intermedio. Con el flag 0xCD el yaw gira de golpe. Contra el bloque
  chr + 0x400 de la PS2 (`Scripts/laboratorio_ps2/comparar_camara_tanda.py`, 48 peleas): mediana por debajo de 0,6 unidades en casi todas; antes, hasta 40.
- **Fijar al rival** (`Batalla::se_pierde_de_vista`): solo lo quita la habilidad de teletransporte (flag 0x26), no cualquier desvanecimiento.
- **0x24, aparecer detrás**: flag 0x3F; el empuje fuera del rival lo devolvía al lado de delante. La habilidad de teletransporte aparece detrás de donde mira.
- **Teletransportes en una ladera** (`combate/colision.rs`, `Cuerpo::barre`): se barren enteros contra el escenario, como `StgCol_UpdateFighter`. Antes los de más de
  5 m se tomaban por una colocación y el luchador subía a la altura del suelo en vez de quedar ladera abajo.
- **Paso 0x20..0x23 empezado en el segundo paso**: anda la actualización entera; acababa 3 unidades antes.
- **Dos consolas por ad hoc** (`red/`, nuevo): `protocolo.rs` (sin PSP, con pruebas), `adhoc.rs` (la capa de `RedPrueba`, de Claude Code) y `red.rs`. Solo viajan los
  mandos; la pelea espera si falta el del otro. Se activa con `red_sesion.bin` (una vez) o `red_fija.bin` (pruebas) junto al programa; sin ellos no cambia nada.
  El luchador 2 ve la pelea desde el suyo y con su vida a la izquierda. **Falta la sala del menú**; en consolas de verdad está sin probar.

## DBZ BT3 64 (24 y 25-12-2026, escrito por Claude; área: combate)

**Archivos nuevos**: `remate_0..7.bin`, `remates.bin` (`export_psp_remate.py`) y `escenarios_caminos.bin` (`export_psp_caminos.py`). Sin ellos el combate va igual, sin
esos efectos y con los caminos aproximados de antes.

- **Cámaras de los choques** (`combate/choque.rs`, `btl_char_flag_clash.c`). El choque de golpes pide el corte común 6 en el jugador 1 (`ChrCam_RequestCut(chr0, 1, 6)`)
  hasta que se decide (`ChrCam_EndCut`): antes seguía la cámara normal. El de golpes seguidos usa los caminos del escenario (`combate/caminos.rs`, nuevo): cámara fija en
  el punto 0 (`BtlClash_SetPathCut`) y la pareja a los lados de los demás (`BtlChar_PlaceOnPath`), con la elección de camino y punto del juego. Ese choque solo lo
  empiezan los guiones de la historia (`BtlFacade_ForceBoth111`). El de rayos ya estaba.
- **Desvanecerse** (`efectos/lineas_desv.rs`, nuevo; `EftShotFx`): el luchador, jugador o CPU, desaparece 7 actualizaciones y salen las líneas negras. Las capturas de la
  PS2 (Claude Code, `capturas63`) enseñan lo mismo: líneas en t26-29 y nadie en t30.
- **Guardia rota**: el sonido 0x46 del que defiende, con cualquier golpe. Comparado con la PS2 (t63g y t63h): en la misma actualización.
- **Remate de golpes seguidos** (acción 0x66, `efectos/remate.rs`, nuevo): faltaba el efecto en los 161 personajes. Visto con Super Janemba.
- **Carga**: las pistas de música se cuentan por mitades, se cargan de entrada los dos que pelean y el registro se escribe de una vez. De 7,8 a 3,9 s en PPSSPP.
- **La consola se duerme en mitad de una pelea** (`datos/dormir.rs`, nuevo): no había nada. Ahora el aviso del sistema para el sonido y las lecturas, y al despertar se
  pone otra vez la velocidad y se reabren los archivos del sonido. Se prueba con `Z n` en un guion; dormirse de verdad, solo en la consola.
- **Recuperarse y volver contra el rival** (`Rival::sigue`, `Batalla::seguir`): saliendo volando, las recuperaciones con ↑ mantenida acaban en el dash 0x19 contra el rival, sin
  arranque: 0xD7 (machacando ○, ×, □ o △), 0x28 y 0x2A (al dar contra el suelo o una pared, con el objetivo fijado). La 0x26 sigue con el dash 0xF. Antes se quedaba quieto.
- **Efectos del agua** (`efectos/agua_fx.rs` y su dibujo, nuevos; `EftWater`, `eft_e.c`): la salpicadura al hundirse, al salir y de los ki blasts, y la estela, los anillos y el
  rocío de quien va deprisa por la superficie. **Archivos nuevos: `e<NN>_agua.bin`** de los siete escenarios con agua (`export_psp_agua_fx.py`, 29 KB cada uno, y 29 KB de RAM).
  Faltan el rastro de una técnica que roza el agua, su salpicadura y las burbujas (`EftWaterTrail`, `EftBubble`).
- **Cámara del combate** (`camara/camara_juego.rs`, `Batalla::actualizar_camara`), comparada cuadro a cuadro con las capturas de la PS2 (t63v/02): el lado de la cámara
  (`cam->side += yawStep`) se sumaba y, con la z del port invertida, hay que restarlo: al rodearse o desvanecerse la cámara daba media vuelta en vez de quedarse quieta. Y la
  inclinación hacia el rival (`BtlOpp_GetHalfHeightDiff`) usaba la altura propia por la del rival: contra uno más bajo no miraba hacia abajo. Nuevo en los guiones: `C lado yaw s`
  y la línea `# c` de la traza (ojo, rumbo, cabeceo y lado).
- **Efectos «FRONT»** (`ptcl::poner_vista`, `BtlScene_IsCharInView`): las partículas, sprites, cuadros, cadenas y animaciones con esa flag solo se dibujan en la vista de su dueño,
  y en los choques no se dibujan; las ráfagas de rayos (`EftRay`) se ocultan en el choque de rayos y las de pantalla mueren con la cámara de una técnica. Antes las manchas negras
  del disparo y las líneas blancas se quedaban todo el choque.
- **Corte del choque de rayos sobre el rival** (`lucha::orbita`): la distancia lleva la escala del cuerpo (altura / 19,35, `BtlScene_GetCharScale`).
- **Cortes de cámara sobre el rival y sobre los dos** (`CHRCUTDEF_OPP`, `C_OPP`, `C2_OPP`, `MID`, `C_MID`, `C2_MID`, `BLEND` y `CHRCUT_F_SET_SIDE`, `ChrCam_StartCut`,
  `ChrCam_CalcCut`, `ChrCam_BlendToCut`): los cortes tomaban siempre los nodos, el rumbo y la altura del propio luchador. Los que dependen del lado (0x11 / 0x12, 0x18 / 0x19 y
  0x1A / 0x1B) eligen por `camSide`. El rumbo de un corte es el de desplazamiento (`pose->yaw`), no el del modelo. Con la PS2 en el choque de golpes (t64c/02): de 7 unidades de
  diferencia media a la del temblor, que es al azar.
- **Flags de la cámara por acción**, contra las trazas de la PS2: 0xD5 en las reacciones y en 0x39, 0x3A, 0x3F, 0x41, 0x45 y 0x53..0x57; 0xD2 (lado quieto) en los choques; 0xD1 al
  salir en los dashes 0x19 / 0x33 y la carrera 0x31. El lado empieza en el negativo.
- **Polvo al salir** en el dash dragón (petición 0x35) y al aterrizar los gigantes.
- **Datos por carpetas** (`datos/rutas.rs`, `mods::abrir`, `Scripts/organizar_datos.py`; en el menú, `psp/rutas.c`): `assets/` pasa a `data/` con `characters`, `shaders`,
  `stages`, `music`, `sound`, `voices`, `effects`, `hud`, `objects`, `movies`, `menu` y `common`. **El código sigue nombrando `assets/<archivo>`** y los exportadores escribiendo ahí:
  después de exportar, `organizar_datos.py <carpeta del juego>`. Una carpeta `assets/` de antes también vale. Abrir un archivo cuesta mucho menos: la tarjeta recorre la carpeta
  entera, y tenía 5328 archivos. Quien abra un archivo nuevo, con `mods::abrir`, no con `sceIoOpen`.
- **Barra «Debug Info»** (`interfaz/barra_depuracion.rs`, bit 8 de `reservado` en el traspaso): FPS, milisegundos, RAM y lo pedido al sistema. Arriba a la izquierda, medida
  en la captura de ps2rc (11 píxeles, negro al 69 %, letra msx de pspsdk). Los FPS, en verde; amarillo desde 25 para abajo y rojo por debajo de 15 (menú: 55 y 30).
- **«Frame Rate: 30 FPS»** del menú (`poner_30`, main.rs, bit 9 de `reservado`): el cambio de búfer espera dos vblanks en vez de uno, así que todos los cuadros llevan dos
  pasos. La lógica no cambia. Sirve también para probar a 30.
- **Pilaf Machine fusionada (c153) con sombreado**: modelo y sombra son 1,3 MB y se leía 1 MB como mucho; ahora se lee entero y lo que queda (761 KB) va a un
  bloque aparte (`graficos/modelo.rs`, `pedir_aparte`) si con él aún cabe el escenario elegido (`memoria_por_pedir`, main.rs). Con 32 MB se queda sin sombreado en
  los tres escenarios mayores (e04, e08, e27) y, en espejo, el segundo también en e02, e05 y e22.
- **Equipos**: relevo, K.O. con reserva y panel del equipo (`combate/equipo.rs`, `relevo.rs`, `interfaz/hud_equipo.rs`). Falta empezarlos desde el menú.
- **Ajustes de la PSP** (los elige el menú, en `reservado` del traspaso; ninguno es del juego):
  - `combate/choque_boton.rs`: los choques también con □.
  - `datos/mods.rs`: `mods/<nombre>/…` sustituye archivos de `assets/`.
  - `ia::NIVEL_EXTREMO`: CPU en 40, por encima de los 29 del juego; las tasas siguen en la misma recta.
  - `graficos/filtro.rs`: CRT y PS2, encima de todo. Lo que cuestan en el GE de verdad está sin medir.
  - `datos/velocidad.rs`: 222, 333 o 443 MHz. Los 443 los da ARK-5 (`sctrlHENSetSpeed`); por encima de 333 la consola no se deja dormir, porque ARK no baja antes.
- En los guiones: `H n mixto` fuerza un choque y `Z n` simula que la consola se duerme.
- `MenuPSP/Scripts/parche_combate.py`: la línea del hilo del sonido, que ha cambiado.

Probado: simulador 519 / 519; en PPSSPP, t63d, t63e, t63g y t63h (dash dragón a 150 y a 300, y guardia rota), 32 de 32 iguales a la PS2, sonidos incluidos salvo uno que
sale una vez más tarde. Sin comprobar: la PSP real, 30 FPS, y las cámaras de los choques contra una grabación.

## DBZ BT3 63 (24-12-2026, escrito por Claude; área: combate)

Las opciones del menú que el combate no miraba.

- **Límite de tiempo** (`combate/reglas.rs`, nuevo): 45, 60, 90, 180 o 240 segundos (`gBattleTimeLimitTbl`), con el reloj del juego (`BtlClock_Tick`:
  34, 32 y 34 ms por actualización). Al acabarse gana quien tenga más vida **en proporción a la suya**; con la misma, quien dio el primer golpe, y si no lo
  hubo, empate (`BtlSeq_JudgeByHealth`). Comparado con las seis grabaciones de t58: ganador igual en las seis, y la pose, en el mismo momento.
- **El reloj del HUD** (`interfaz/reloj.rs`, nuevo; `HudTimer`, `hud_e_c.c`): en (256, 37), con el infinito si no hay límite, otro color por debajo de 10
  segundos y el latido por debajo de 4. Usa texturas que ya estaban en `hud_tex.bin`: **no hay datos nuevos**.
- **"Time Up!"** (`HudNotice_Show(5)`) con su locutor, y el **empate**, que pasa al resultado sin pose.
- **Doble K.O. y doble Ring Out**: decidía un cuadro dibujado par o impar. Ahora, como el juego: el primer golpe y, solo si no hubo, el azar.
- **Botones** (○, ×, □ y △ a elegir), **distancia de la cámara** (A, B y C, `ChrCam_GetOffset`), **temblor** (también quita el balanceo en vuelo), **mono**, los
  **ocho locutores** y el **nivel exacto** de la consola (antes se redondeaba a uno de cinco).
- **El HUD del rival** no enseñaba su Max Power ni sus chispas: iban a 0 fijo.
- **Los niveles de las estadísticas** (`combate/estadisticas.rs`, `Params::escalar`): las habilidades de Blast 1 que suben algo solo encendían su icono. Ahora la
  curva del juego (`gBtlStatCurve`, trece filas) cambia el daño, la defensa, el ki, el blast, la velocidad y el Max Power. Sin comparar aún con una grabación.
- **El menú de pausa y el del resultado, los originales** (`interfaz/menu_batalla.rs`, `letra.rs` y sus `_ge.rs`, nuevos; `PauseMenu_*`, `BtlMenu_*`): START ya no
  sale del combate. Con la lista de técnicas de cada personaje, los botones de la PSP (L2 es L y R3 es SELECT, como en `Docs/controles_psp.md`) y el fundido a
  negro. **Archivos nuevos: `menu_batalla.bin` y `listas.bin`** (`export_psp_menu_batalla.py`). Faltan guardar y ver la repetición: esas dos opciones no salen.
- **Las voces y las caras en las entradas y al final** (`combate/charlas.rs`, nuevo; `BtlSeqIntroTalk`, `BtlSeqWinTalk`): cada uno dice su frase y mueve la boca, con el
  diálogo propio de las 2744 parejas que lo tienen. **Archivo nuevo: `charlas.bin`** (`export_psp_charlas.py`).
- **Voces en inglés.** `export_psp_sonido.py` sacaba las japonesas: el juego trae puesto el segundo juego de voces (0xCC32, 0xC7B y 0x10B6C). Los dos idiomas caben a la
  vez (`voces_c`, `vocesj_c`), y manda la opción del menú. `se_largos.bin` lleva los dos locutores: **hay que volver a exportarlo**.
- **Mensajes del HUD que faltaban**: «Counter!», «Lock on», «First Attack!» y «BOOST!», y el nombre de la técnica al usarla.
- **El aviso de botones de las técnicas y el «BOOST!»** (`Batalla::paso_aviso`, `interfaz/fila_botones.rs`, nuevo; `BtlInput_TestSwitch`, `HudPrompt_SetCommand`, nodo 26):
  mientras la técnica carga sale abajo la dirección con □ (o △ en las cargables y en las de disparos repetidos); hacerlo da +1/10 de daño y los sonidos 0x14, 0x15 y 0x1C. La
  consola también lo hace (situación 27 y elección 12 de su IA). **Hay que volver a exportar `hud_boton_tex.bin`** (`export_psp_hud_boton.py`: cinco dibujos más, 32112 bytes).
- `Scripts/extraccion/comprobar_assets.py` (nuevo) dice qué falta en `assets/`. Al paquete de la 62 le faltaban las caras, las voces de 152 personajes y los
  objetos de las técnicas: `exportar_todo.py` no los sacaba todos. Ahora sí.
- `export_psp_labios.py`: una frase sin pista cogía la de la siguiente.
- `graficos/texpack.rs`: un paquete puede tener 96 entradas (eran 64).
- En `pruebas.txt`: `tecla` (pulsa un botón a una hora), `japones`, `tiempo`, `queda`, `camara`, `temblor`, `mono`, `locutor` y `botones`.
- `MenuPSP`: `traspaso.rs` lee todo eso y devuelve también el empate, el motivo y la opción del menú con la que se sale; `parche_combate.py`, con sus líneas.

Probado: simulador 507 / 507; PPSSPP con 32 MB, t58, y una pelea abierta con los datos del menú (45 segundos, cámara C, botones cambiados) hasta el final. Sin
comprobar: qué hace el mono con los sonidos que no están en el centro (aquí, la media de los dos lados) y la PSP real.

## DBZ BT3 62: la _58, la _60 y el menú de la _61 en un solo paquete (24-12-2026, escrito por Claude; área: combate y sonido)

Base: `RemakePSPAlpha` de la DBZ BT3 61, que es la _60 sin cambios, más el combate y el sonido de la _58. `MenuPSP` va tal cual llegó.
Los 15 sitios de `MenuPSP/Scripts/parche_combate.py` encajan en este combate y `COMBATE.PBP` compila.

**Fusión** (efectos, escenarios y memoria, de la _60; combate y sonido, de la _58)
- Las clases de efecto 3 a 8 son las de la _60 (`efectos/clases.rs`), con los tiempos medidos en la PS2 para el combate.
- El banco de cada escenario se carga una sola vez, con el escenario.
- Las pruebas ven el escenario cargado solo en el hilo que lo cargó: `rival_con_el_limite_del_escenario` ya no falla con varios hilos.

**Sonido**: cabe en 1 MB (`Docs/port/SONIDO_MEMORIA.md`). El de un objeto que se rompe va en la lista de sonidos de la pelea.

**Movimiento** (`combate/batalla.rs`, `combate/rival.rs`)
- El stick se mide contra el yaw de cámara de la actualización, que se calcula antes de la acción. Andando y con el dash alrededor del rival,
  tras 190 actualizaciones la posición es la de la PS2 (3 mm de diferencia).
- El dash de lado junto al borde del escenario ya no se curva de más.
- `atan2` exacto: las animaciones de andar cerca cambian en las mismas actualizaciones que en la PS2.
- Quien pasa rozando al rival ya no lo empuja. Tras un paso lateral con DASH mantenido se anda; el dash solo sale con abajo.

**Golpes y técnicas**
- Lanzamientos y rush que drenan: vida, tiempos y sitio iguales a la PS2 (t47).
- Remate con técnica en Max Power: la forma rápida del rayo dura lo mismo y el golpe desvanecido sigue al rival (t55).
- El que recibe un tambaleo se para en seco, también si venía volando.
- Lanzado hacia arriba y cayendo contra una pared: 0xE7, 0xE8, 0xDC o 0x29.
- Una pared elástica es la que tiene el flag 0x40 del triángulo. Romper un objeto no da reacción de pared: se sigue volando.
- Fuera del ring del Torneo ya no se quita vida.

**Tocado en archivos de otras áreas**: `camara/camara_juego.rs` (`yaw_juego` y `yaw_actualizacion`: lo que se dibuja no cambia), `efectos/clases.rs` y
`efectos/tecnicas.rs` (tiempos y sonidos), `combate/colision.rs` y `agua.rs`, `torneo.rs` (solo `MIA`, para las pruebas), `main.rs`.

**Para quien lleva las colisiones**: `Docs/port/PARA_COLISIONES.md`.

**Falta**: los efectos del agua, las fusiones y los equipos; que el combate use el límite de tiempo, los botones, el idioma de las voces y los objetos que
elige el menú; y probarlo en una PSP de verdad.

## RemakePSPAlpha_58: los sonidos del combate (24-12-2026, escrito por Claude; área: combate y sonido)

Base: RemakePSPAlpha_57 y las grabaciones con sonido de Claude Code (t2 a t21 y t39 a t42). Cada grabación apunta qué
sonido pide la PS2 en cada actualización; `Scripts/laboratorio_ps2/sonidos.py` lo compara con lo que pide el port.

**Sonido** (`combate/sonidos.rs`, `sonido/mezclador.rs`, `sonido/banco.rs`)
- Lo que piden las acciones, las animaciones, los golpes, los ki blasts, las técnicas y los choques, con su voz, su
  volumen y su lado según la cámara (BtlCharSnd_PlayRequests: cuatro por actualización).
- Voces de los 161 personajes, frases de las técnicas, sonidos de los 35 escenarios, locutor y música de combate.
- La variante de cada sonido sale del contador de cuadros del juego (BtlChar_FrameMod), que sigue con el luchador quieto.
- **Archivos nuevos** (datos del juego, no se comparten): `comun_voces.bin`, `se_largos.bin`, `snd_e00.bin` a
  `snd_e34.bin` y `voces_c0.bin` a `voces_c160.bin`. Los saca `export_psp_sonido.py --combate`, que ahora también llama
  `exportar_todo.sh`. Sin ellos el juego funciona, pero callado en el combate.

**Combate**
- **Absorber técnicas** (t42): la 0x3D se abre también con una técnica en camino (BtlMove_IsBlastIncoming(1, 1, 1)) y el
  rayo absorbido acaba ahí (EFT_TASK_ABSORBED).
- **Dos golpes a la vez** con la misma prioridad (BtlHit_ResolveTrades): chispa y sonido en los dos (t10/03).
- **Z Counter**: la chispa y el sonido de BtlHit_ApplyGuard, resultado 8 (t10/05).
- **Capturas** de Hercule y Guldo (t41/06, t41/07): el atrapado sale con el rumbo del que lo atrapa, y el lado por el que
  sale se decide al empezar la secuencia.
- **Barrido de Cooler** (clase 3, t41/08): empieza en 23,8° y gira 2,16° por paso; no acaba hasta la última marca. La
  explosión de las marcas no se dibuja todavía.
- Un golpe de técnica, habilidad o ki blast deja a 0 la fuerza de la reacción (+0xFC8).

**Combate, segunda parte** (grabaciones t43 a t46)
- **Transformaciones**: entran al soltar R3 antes de 13 actualizaciones, con la dirección que siga mantenida.
- **Armas**: con la espada o el bastón en la mano, los golpes llevan su chispa (9 y 0xA) y su sonido (0x4D y 0x36),
  salvo las patadas.
- **Lanzamientos**: el cabeceo del lanzado gira con su raíz. Trunks (Sword) y Great Ape lo mandan hacia donde toca.
- **Rush**: dejan el suelo desde el principio y conectan desde el bucle +3 (flag 0x49).
- **Androides**: solo cargan con el ki lleno y una barra de Blast.
- **Remate de técnica en Max Power** (BtlAct_QueueComboFinish, valores 3 a 5 de +0x8F: 150 personajes): agotada la cadena
  de desvanecidos, △ hace desaparecer al luchador (0x2B), sale en el camino del rival (0x2E) y dispara la forma rápida,
  sin gastar ki y con el 30 % del daño. También las de tipo 8 (0x127 / 0x128). Falta la de los rush con secuencia
  (personajes 55, 56, 57 y 110). Sin comparar con la PS2 todavía (t55).
- **Lanzamientos y rush que drenan** vida y ki (BtlMembers_UpdateQueuedDamage). Sin comparar con la PS2 todavía.

**Escenarios en el combate** (sale todo de la descompilación; sin comparar con la PS2 todavía)
- **Agua** en el 2, 10, 11, 12, 14, 22 y 33 (`combate/agua.rs`): hundido no se cae ni se salta, se va a las velocidades
  1, 3 y 5 del parámetro, el ki se carga con +0x34 y el tumbado flota (0xD7 / 0xD8) y sale con 0xE6. Sonidos 0x3A y 0x3B
  al entrar y salir, 0x38 al andar, 0x23 y 0x39 en el dash.
- **Ring Out** en el Torneo, 4 y 27 (`combate/torneo.rs`): fuera del ring el que puede moverse flota a 1 m; el que no,
  si toca el suelo o las gradas, pierde, con el anuncio «Ringout!» y su voz. El retroceso y el salir volando duran más
  cuanta menos vida queda.
- **Los que no vuelan** (parámetro, flags & 0x1000: 11 personajes): en el aire bajan despacio (0x18B), R sube a saltitos
  (0x16, animación 0x18C), ↓ los deja caer y se recuperan con 0x25.
- **Sonido de fondo** de cada escenario y truenos en el 3, 4, 10, 15 y 27 (`sonido/ambiente.rs`): `bgm_142.adx` a
  `bgm_176.adx`, que ya estaban en los assets.
- **El final del combate se quedaba congelado** la mitad de las veces, con la última imagen de la pelea encima de la pose:
  lo de 30 Hz (el fundido y los anuncios) no corría si la batalla se paraba en su segundo paso.
- En **pausa** callan los efectos del combate y las voces.

**Tocado en archivos de otras áreas, solo añadidos**: `combate/colision.rs` (`Cuerpo::despegar`; `suelo_con_flags`,
`mover_esfera_contacto`, `Cuerpo::suelo_flags` y `pared_flags`; en el Torneo, fuera del ring no hay margen de pegado),
`efectos/barrido.rs`, `efectos/tecnicas.rs` (sonido de la habilidad y flags con espera).

**Comparado con la PS2** (`BT3_COMBAT_QA.md`): 259 de 283 guiones iguales y 20 con una diferencia medida; los 4 que fallan
dependen del azar. De los sonidos, 2641 de 2717 (97 %). A 30 FPS, los mismos resultados que a 60.

**Falta**: la salpicadura, la estela y las burbujas del agua (efectos); comparar con la PS2 el agua, el Torneo, los que no
vuelan y los drenajes; y probarlo en una PSP de verdad.
## RemakePSPAlpha_60 — paquete (24-12-2026, escrito por Claude a petición del usuario; área: entrega)

Versión actual del proyecto: la RemakePSPAlpha_57 fusionada con el trabajo del usuario, documentado en las secciones de
abajo. No añade cambios de código.

- Dos archivos: `Remake_PSPAlpha_60.zip` (el proyecto, sin datos del juego ni binarios) y
  `Remake_PSPAlpha_60_EBOOT_assets.zip` (el juego completo para `PSP/GAME`: `BT3 Menu`, con las películas, y
  `BudokaiTenkaichi 3 Dev`, con el combate y el `COMBATE.PBP` que abre el menú; lleva datos del juego).
- Comprobado: EBOOT compilado sin errores (22 avisos), simulador 472/472 con datos, marco de `psp_main_inner`
  122 880 B (< 256 KB). Sin probar en la PSP real.

## Fusión de la RemakePSPAlpha_57 (24-12-2026, escrito por Claude a petición del usuario; área: todas)

Base común: RemakePSPAlpha_54. De la _57 (con la _55 y la _56) viene el combate medido contra la PS2; de esta rama, los efectos, el escenario, los
objetos rompibles, las caras, la RAM y las optimizaciones.

- **Técnicas de las clases 3 a 8:** se quedan las de esta rama (`efectos/clases.rs`, con sus modelos y la clase 7). `anillo.rs`, `multiple.rs`,
  `barrido.rs` y `lanzado.rs` de la _57 hacían lo mismo sin modelos y no entran; los nombran sus secciones de más abajo.
- **De la _57 en esos efectos:** el rumbo del golpe (`RegDisparo::vel`), apuntar por delante del rival (`emisor::MOV_RIVAL`), la espera de las flags
  0xA7 a 0xA9 (`EfeTec::espera`) y varios golpes en la misma actualización.
- **Técnica que atrapa** (0x1D / 0x1E): la de la _57 (`Rival::empezar_captura`), que también atrapa al jugador y reparte el daño. Fuera
  `Evento::Atrapa` y `Rival::atrapar`.
- **Rayo en dos fases:** `Fase::Rayo2` de la _57; `Fase::Segunda` desaparece.
- **Colisión:** el exportador de esta rama ya incluye los objetos enteros y los rotos; no hay que volver a exportar los `e<NN>_col.bin`.
- **`MOV_RIVAL` es negativo** y lleva el bit `clases::RIVAL`: main.rs mira antes el signo.
- `rayo_cortado_en_roca` vuelve a esperar el radio entero (0,22): `probar_disparo` ya no lo escala.
- **Comprobado:** simulador y PPSSPP a 60 FPS. Sin probar en la PSP real.

## Objetos rompibles e impostores en todos los mapas (24-12-2026, escrito por Claude a petición del usuario; área: escenario y combate)

Toca archivos de escenario y efectos, a petición de su equipo. Diseño y pendientes: `Docs/escenarios/DESTRUCTIBLES_DISENO.md`.

- **Exportadores**: los objetos rompibles (enteros, rotos y trozos) salen del terreno a `e<NN>_obj.bin` y `e<NN>_esc.bin`, y entran en la
  colisión (`export_psp_mapa.py`, `export_psp_colision.py`, `objetos_mapa.py`). Hay que reexportar los 35 escenarios.
- **Juego**: colisión según el estado, rotura en cadena, daño al despedido, temblor, polvo y trozos (`combate/destructibles.rs`).
- **Sonido de rotura**: banco de cada escenario (`snd_e<NN>.bin`, hasta 80 KB), con volumen y panorama según la cámara.
- **Suelo bajo los impostores**: tapas donde el terreno del juego tiene agujeros (`tapas_mapa.py`); se veía el cielo al volar.
- **Vistas desde arriba** en los impostores y fundido de medio segundo entre vistas (`graficos/impostor.rs`). Los `e<NN>_*.bin` y el EBOOT van
  juntos: `e<NN>_obj.bin` pasa a la versión 2. Memoria libre mínima en PPSSPP: 2 270 KB (World Tournament).
- **Impostores**: árboles de 16 escenarios más que el Yermo de día (`arboles_auto.py`) y objetos rompibles lejanos en todos.
- **Medido en PPSSPP, sin tocar nada, antes -> ahora**:

| Mapa | CPU del mapa (µs) | GE (µs) | Triángulos | Memoria libre (KB) |
|---|---|---|---|---|
| Wasteland | 666 -> 673 | 4 108 -> 3 903 | 4 613 -> 3 475 | 5 881 -> 5 289 |
| City Ruins | 1 352 -> 1 020 | 5 074 -> 4 415 | 9 776 -> 6 074 | 5 905 -> 4 458 |
| Kame House | 1 776 -> 1 622 | 5 001 -> 4 727 | 9 341 -> 7 821 | 4 758 -> 4 151 |
| Glacier | 2 066 -> 2 116 | 4 322 -> 4 316 | 5 536 -> 5 515 | 5 752 -> 5 235 |
| Outer Space | 4 813 -> 3 071 | 4 551 -> 4 592 | 7 129 -> 7 428 | 5 406 -> 4 535 |
| King's Castle | 1 133 -> 1 065 | 5 478 -> 4 941 | 12 199 -> 9 221 | 5 736 -> 4 728 |

- Los 35 cargan. Falta la PSP real.

## Cuadrado alrededor del impacto del ki blast (23-12-2026, escrito por Claude a petición del usuario; área: efectos)

- **Contorno cuadrado de las llamas** (`efectos/impacto.rs`, `limpiar_celdas`): la hoja de la explosión (entrada 137 de `comun_eft.bin`, 4 x 4
  celdas de 16 texeles) trae hasta 26 / 255 de color en el borde de las celdas; con la mezcla aditiva se veía el contorno de la imagen. Al cargar
  el archivo, el marco de 1 texel de cada celda de las hojas de fotogramas de los impactos pasa a un color que no aporta nada. Es una diferencia
  con el juego, que tiene ese color. El archivo de `assets/` no cambia.
- **Medio cuadro en la explosión del ki cargado** (`dibujo/sprite.rs`, `partes/sprite.rs`, `dibujo/ptcl.rs`): los sprites se dibujaban
  perpendiculares a la línea del ojo a su centro; de cerca, una esquina quedaba detrás de la cámara y el GE quitaba uno de los dos triángulos. Ahora
  van paralelos a la pantalla (`ptcl::ejes_pantalla`), como `EftGfx_DrawSprite` (eft_a.c) y `EftPrim_DrawQuadDepth` (eft_b.c), y un sprite que
  no cabe se descarta entero o se recorta (flag 2), como en el juego. Afecta a todos los sprites y partículas de formas 1 y 2.
- El corte recto donde la explosión toca el suelo sigue: sale de la prueba de profundidad, que el juego también hace (sys/gfx_ot.c).
- Pruebas nuevas en el simulador: `llamas_sin_borde_de_celda` y `sprite_paralelo_a_la_pantalla`. Visto en PPSSPP; falta la PSP real.

## Menos RAM: unos 3 MB libres más en pelea (23-12-2026, escrito por Claude a petición del usuario; área: todas)

Ningún archivo de `assets/` cambia. Toca archivos de efectos y escenario, a petición de su equipo.

| Mapa | RAM usada antes (KB) | Ahora (KB) | Libre ahora (KB) |
|---|---|---|---|
| Wasteland | 21 691 | 18 692 | 5 883 |
| Planet Namek | 22 664 | 19 591 | 4 985 |
| King's Castle | 21 938 | 18 837 | 5 739 |
| Wasteland de noche | 22 109 | 18 866 | 5 709 |
| Hyperbolic Time Chamber | 23 966 | 21 002 | 3 573 |
| World Tournament Stage | no cargaba (faltaba memoria) | 21 611 | 2 964 |

- **Modelos** (`graficos/modelo.rs`, `celshading.rs` módulo `compactar`): un luchador se carga en la arena del partner y pasa a la suya, de 640 KB
  (eran 1024), sin los huecos que dejan las tiras y los vértices de 16 bits. El partner que hubiera se pierde y se vuelve a leer si hace falta.
- **Caché de movimientos** (`animacion/cache_anim.rs`): páginas de 1 KB, 542 KB en vez de 768. Caben siempre, al menos, los 16 últimos movimientos.
- **Efectos** (`efectos/arena.rs`): la carga, las técnicas y los ki blasts de cada luchador van seguidos en 736 KB; antes, un búfer por ranura
  al tamaño del mayor. Un archivo que no quepa no se carga y `registro.txt` dice «NO CABE».
- **Escenario** (`escenario.rs`, `cielo.rs`, `escena.rs`): topes ajustados a los 35 escenarios; sin los índices de lo que nunca pasa por la CPU; las
  capas mezcladas solo se cargan con «Transparentes: Si» (al cambiarlo se recarga el mapa); «Cielo: CPU» pide su memoria al elegirlo.
- **Estructuras y holguras:** tipos más estrechos en `emisor.rs` y `cinta.rs`, y búferes del HUD y los efectos a la medida de su archivo.
- **Hilo de lectura** (`datos/lector.rs`): se crea al arrancar, para que su pila no quede junto al bloque del escenario.

Fallos que ya existían, corregidos de paso:

- La sombra de la costura leía datos de otro sitio en 38 de los 73 modelos con costura.
- Al cambiar de personaje o de forma, un cuadro podía repetir la lista grabada de efectos con texturas ya cambiadas.
- Los disparos sustitutos del jugador y del rival con la misma ranura se pisaban los vértices.

Efecto en el rendimiento: la forma nueva se lee entera por adelantado (2 660 KB de Goku a Super Saiyan); antes, en Namek solo 1 546 KB y en la
Hyperbolic Time Chamber 274 KB, y el resto se leía con la pelea parada.

## Fusión de la RemakePSPAlpha_54 (23-12-2026, escrito por Claude a petición del usuario; área: todas)

Base común: RemakePSPAlpha_52. De la _54 viene el combate medido contra la PS2 (sus secciones están más abajo), las entradas y el
final del combate, los avisos y la lectura por adelantado; de esta rama, los efectos, las caras y las optimizaciones del GE y la CPU.

- **Técnicas de las clases 3 a 8:** se quedan las de esta rama; `Docs/port/EFECTOS_PENDIENTES.md` las da por pendientes y ya no lo están.
  Sus registros propios (`efectos/clases.rs`) no entran todavía en los choques de disparos (`combate/lucha.rs`); los de las clases
  0, 1, 2, 4 y 6, sí.
- **Transformación** (hasta el 29-12-2026): el bucle dura lo medido (`CARGA_FORMA`) y además espera a que la forma esté leída (`datos/lector.rs`).
- **Técnica que atrapa** (0x1D / 0x1E): el daño entra entero al atrapar, porque la _54 lo reparte por eventos que aquí no hay.
- **Aura de las entradas:** el evento de carga de la pose se suma a la petición de carga de esta rama.
- **Proyectiles contra el escenario:** la escala del radio sale de los datos de la técnica (+0x48) en vez de una constante; la prueba
  `rayo_cortado_en_roca` esperaba el radio sin escalar y se ha corregido.
- **Assets nuevos:** `alturas`, `comun_vida`, `lucha_eft`, `hud_boton_tex`, `comun_camesc` y `comun_camposes` (`.bin`). Los hace
  `Scripts/extraccion/exportar_todo.py`; `BT3Extractor.exe` y `huellas.txt`, todavía no.
- **Comprobado:** simulador y PPSSPP a 60 FPS. Sin probar en la PSP real; memoria, CPU y GE sin medir a propósito.

## Aura de carga de ki a baja resolución, opcional (23-12-2026, escrito por Claude a petición del usuario; área: efectos)

Menú «Aura de ki: Rapida / Detallada»; por defecto Rapida, medida y vista bien en la PSP real. Toca archivos de la zona de efectos.

- **Rápida** (`graficos/aura_media.rs`, cuentas en `aura_corte.rs`): lo aditivo del aura (partículas, cuadros y sprites de los conjuntos de carga) se
  dibuja en una página de 256 x 128 y se suma ampliado al cuadro, en dos capas: detrás y delante del cuerpo. Cada cuadro se corta en la CPU con
  el suelo y con el plano del cuerpo; los peleadores la tapan con su número en el alfa, que se borra después de los efectos.
- **Una sola suma grande por aura:** la capa de delante se suma primero solo sobre su dueño y luego las dos juntas sobre lo demás; la imagen
  queda igual que sumándolas por separado, salvo redondeos (casi todos de 1 o 2 niveles de 255).
- **A resolución completa:** los trazos finos, lo que no es aditivo, las técnicas y golpes, y toda el aura si el suelo no es llano alrededor
  (0,4 m en 4 m) o el peleador mide menos de 90 px en pantalla.
- **Memoria:** sin VRAM nueva (las páginas del brillo del sol, el desenfoque y las ondas, que van seguidas); unos 250 KB de RAM para vértices y
  listas, dobles y alineados a líneas de caché enteras.
- **Diferencias:** el escenario entre la cámara y el aura no la tapa, y cambia algo la luz del aura sobre el cuerpo.
- **Medir CPU** compara la carga detallada y la rápida.

Comprobado: simulador 391/391; en PPSSPP por software, escenarios 0, 2 y 20: imagen idéntica sin cargar ki, y muy parecida cargando.
En la PSP real la rápida ahorra de 2,4 a 2,7 ms de GE y cuesta de 1,1 a 1,4 ms de CPU (`Docs/escenarios/RENDIMIENTO_ESCENARIOS.md`).

## Carga de ki: medida, y recorte descartado (22-12-2026, escrito por Claude a petición del usuario; área: efectos)

- **Descartado: recortar los cuadros a lo que se ve de su textura.** Quitaba un 16-18 % de píxeles, casi todos de los que tira la prueba de alfa. En la
  PSP real el GE no bajó (de −0,2 a +0,1 ms) y la CPU subió de 1,1 a 1,8 ms: esos píxeles casi no cuestan. Quitado del código.
- **Medido** (`Docs/escenarios/RENDIMIENTO_ESCENARIOS.md`): la carga añade 5,5-6,2 ms de GE; las partículas son 3,5-3,8 y los cuadros y sprites 1,9-2,8.
- **Medir CPU** da la media del GE de cada tramo, y el de cargar ki empieza la carga de cero y espera a que el aura esté entera.
- Aviso en el registro si la lista de los efectos pasa de 3/4 de su sitio; `#[inline(never)]` en los dibujos de efectos (alcance de los saltos).

## Menos CPU por cuadro: peleadores, terreno y silueta (22-12-2026, escrito por Claude a petición del usuario; área: gráficos, escenario)

Tras la medida de la CPU por partes en la PSP real (`Docs/escenarios/RENDIMIENTO_ESCENARIOS.md`). La imagen no cambia.

- **Peleadores** (`graficos/huesos_ge.rs`, `modelo.rs`): las matrices de hueso de cada lote se escriben una vez por cuadro y las tres pasadas
  (sombra en el suelo, base y sombra cel) las llaman. Las esferas de la pose también se calculan una vez.
- **Terreno** (`escenario.rs`, `agrupar`): cada grupo de teselas de 128 m tiene sus propias sublistas; entero a la vista y lejos, se dibuja con
  ellas en vez de tesela a tesela, en el mismo orden. Las capas mezcladas apagadas ya no se ordenan. Solo con el terreno normal.
- **Silueta con la cámara dentro del cuerpo** (`main.rs`): los volúmenes de los dos cuerpos se colocaban en cada cuadro aunque el resultado solo
  cuenta con la cámara chocando con el escenario. Era casi todo lo que la medida llamaba «efectos» en reposo.

Comprobado: simulador 383/383; con el dibujo por software de PPSSPP y los peleadores, los escenarios 0, 2, 9, 14 y 20 salen iguales
píxel a píxel. En PPSSPP (que mide la CPU a su manera) el cuerpo baja de 659 a 395 µs, la sombra cel de 347 a 165, los efectos de 698 a 100 y el
terreno de Namek de 1447 a 1237. En la PSP real la CPU ocupada baja de 2,0 a 2,6 ms por cuadro (`RENDIMIENTO_ESCENARIOS.md`).

## Medida de la CPU por partes (22-12-2026, escrito por Claude a petición del usuario; área: herramientas)

Menú «Medir CPU» o clave `medir_cpu` de `pruebas.txt`: µs de CPU de cada parte del cuadro (`graficos/medida_cpu.rs`; `medida_cpu_marca` en `main.rs`
y `modelo.rs`), media de 120 cuadros, en los escenarios 0, 2 y 20: en reposo, con el GE parado mientras trabaja la CPU y cargando ki. Las partes
suman el cuadro entero. Resultados en `medida_ge.txt`. Sin medida en marcha las marcas no miran el reloj. Simulador 381/381; completa en PPSSPP
(39 s) y en la PSP real (`Docs/escenarios/RENDIMIENTO_ESCENARIOS.md`).

## Terreno sin índices y sombra del suelo ligera (22-12-2026, escrito por Claude a petición del usuario; área: gráficos, escenario)

Fase 2 de `GE_OPTIMIZACION_DISENO.md` (plan: `GE_OPTIMIZACION_FASE2_PLAN.md`). La medida en la PSP real
(`Docs/escenarios/RENDIMIENTO_ESCENARIOS.md`) dio que leer el terreno por índices costaba de 3,3 a 12 ms de GE por cuadro.

- **Terreno** (`escenario.rs`, `terreno_seguido.rs`): al cargar, cada lote queda como vértices seguidos; los índices solo los usa la CPU
  para transformar cada vértice una vez. El camino de la CPU dibuja por rachas de triángulos seguidos (fuera `INDICES`, 128 KB) y los
  árboles van igual. Los archivos de `assets` no cambian: se leen por ventanas (`leer_malla`). Fuera la prueba `SIN_LOD1`, que
  estaba apagada.
- **Menú «Terreno: normal / 16 bits»** (pedido del usuario): una copia compacta del terreno opaco. Gana hasta 0,4 ms más, cambia
  píxeles sueltos en los bordes y pide memoria aparte; donde no cabe (Glacier y los dos World Tournament en PPSSPP) sigue el normal.
- **Sombra del suelo ligera** (`graficos/sombra_simple.rs`, menú «Sombra suelo: Ligera / Detallada / No», por defecto Ligera): malla con los
  vértices al centro de celdas de 8 cm. Goku (Early): 7347 -> 3618 vértices y 10 B en vez de 14 por vértice. Sin memoria nueva.
- **Quitado por no ganar nada:** terreno sin mezcla y cielo después del terreno.
- **Medir GE:** variantes nuevas (16 bits, sombra ligera, sin sombra, sin brillo del sol, con texto, 16 bits + ligera). La referencia es
  ahora el terreno sin índices con la sombra detallada.

Comprobado: simulador 377/377; en PPSSPP por software, el terreno es idéntico píxel a píxel al de antes en los escenarios 0, 2, 9, 14
y 20; cargan los 35 escenarios. PSP real: G 15,9 / 17,2 / 18,2 ms en los escenarios 0 / 2 / 20 (antes 20,2 / 27,9 / 31,2).

## Medida automática del GE con variantes del dibujo (22-12-2026, escrito por Claude a petición del usuario; área: gráficos, escenario)

El GE marca unos 20 000 µs en la PSP real. Fase 1 de `GE_OPTIMIZACION_DISENO.md` (plan en `GE_OPTIMIZACION_PLAN.md`): el juego mide
solo qué ahorra cada mejora. **Por defecto el dibujo es el de antes**; ninguna mejora queda activada.

- **Terreno seguido** (`graficos/terreno_seguido.rs`, `escenario.rs`): el grupo 2 se copia al cargar en el orden de dibujo, sin
  índices, con el vértice de siempre (24 B) o de 16 B. En el de 16 B la rejilla es la misma para todo el escenario y el origen
  de cada tesela va a metros enteros. Pide memoria solo si se activa; si no hay, sigue el terreno de siempre.
- **Terreno sin mezcla** (`Diag::sin_mezcla`) y **cielo después del terreno** (`cielo.rs`, `detras`: profundidad 0 con prueba).
- **Medida** (`graficos/medida_ge.rs`, `Midiendo` en `main.rs`): 9 variantes, cada una entre dos bases, en los escenarios 0, 2 y
  20. Clave `medir_ge` de `pruebas.txt` y página «Medir GE» del menú. Resultados en `registro.txt` y `medida_ge.txt` (este no se
  borra al arrancar). Mientras mide, la consola no se duerme (`scePowerTick`).

Comprobado: simulador 369/369. En PPSSPP con el dibujo por software y sin peleadores, comparado con el dibujo de antes en los
escenarios 0, 2, 9, 14 y 20: el terreno seguido no cambia ningún píxel; sin mezcla, 8 / 255 de diferencia como mucho; cielo
después, 2 / 255; con 16 B, píxeles sueltos en los bordes (492 como mucho con más de 8 / 255). El escenario 14 no cabe en 16 B. Con
todo por defecto, G igual que antes (4592 y 5956 µs en los escenarios 0 y 20). La medida completa dura 3,5 minutos.
**Falta la PSP real**: PPSSPP no dice nada de las ganancias.

## Técnicas a dos manos y clases de efecto 3 a 8 (22-12-2026)

Quita el cilindro de prueba de todas las técnicas que lo dibujaban. Fuente: `Source/repo/src/battle`.

- **Segundo nodo** (Vegeta 0x180 y las demás técnicas a dos manos): un evento con dos nodos (`EftShot_GetAttrPair`,
  eft_g.c:1584) crea cada emisor dos veces (`EftEmit_Spawn`, eft_i.c). `emisor.rs` (`nodo2`, `handle2`), `tecnicas.rs`.
- **`efectos/clases.rs`** (nuevo): 3 barrido, 4 anillo / lluvia / estallido fijo, 5 discos, 7 carga corporal, 8 objeto que se
  queda en el rival. La 6 (roca de Arale 0x1F7, puño del Androide 16...) es el rayo de `tecnicas.rs` con un modelo.
- **`graficos/objetos_tec.rs`** (nuevo) dibuja modelos y mallas; los exporta `Scripts/extraccion/export_psp_clases.py`
  (`p<pers>_r<n>*.bin`, `p<pers>_m<n>.bin`, `disco_eft.bin`). Aún no está en `exportar_todo` ni en `BT3Extractor.cs`.
- **Combate**: rayos en dos fases (tipo 1, flag 0xA9); reacciones 0x1D / 0x1E (acciones 0x12A del atacante y 0x133 de la
  víctima, `Rival::atrapar`); contra el escenario el radio del golpe se multiplica por 0.05 (técnicas) o 0.1 (ki blasts)
  (`EftHit_GetScale`); un proyectil de ráfaga que choca con el escenario acaba (`EftHit_CalcResult`).
- **Sin portar**: el jugador no queda atrapado por estas técnicas de la IA (recibe un golpe), corte de cámara 9 del cierre,
  sonido 0x12 de la víctima, tinte de la flag 0x200 y destrucción de objetos del escenario al barrer.
- **Comprobado**: PPSSPP a 60 FPS con unas 33 técnicas de estas clases; 0x180, 0x1F7, 0x26D y 0x157 comparadas con el
  original en PCSX2. No probado en una PSP real.

## Golpe cargado, romper la defensa y Máximo Poder frente al original (22-12-2026, escrito por Claude a petición del usuario; área: efectos)

Medido en PCSX2 (copia aparte, estado de la ranura 1), leyendo en memoria los impactos vivos y las peticiones de efecto de los
dos luchadores, con una foto en cada actualización. Para romper la defensa se forzaron en la copia la guardia del rival (acción
0x38) y el resultado de guardia de los golpes cargados. Toca archivos de la zona de efectos.

- **Golpe cargado** (impactos 2 a media carga y 3 a carga completa; BtlChar_SpawnHitFx): el port ya lo pedía, pero
  `comun_eft.bin` venía del AFS del disco de PSP, con las texturas reducidas. Exportado del AFS original pasa de 186 352 a 662 320
  bytes, dentro de su búfer (656 KB). Cambian igual los demás golpes y las explosiones.
- **Romper la defensa** (petición 0x20 del defensor, BtlFx_SpawnFlashReq20): faltaba. Impacto 0xE (destello cian y cristales) en su
  nodo 0x2E, con el resultado de guardia 5 y al romper la guardia con un rush (`chispa::guardia_rota`, `pedir_guardia_rota`).
- **Máximo Poder** (petición 8 al llenarse la barra; EftCharge_Burst y EftAura_PeakBurst): faltaba. Emisores de fase 1 de la carga
  (anillo, rayos, fogonazo), onda de pantalla (0,8 s) y pico del aura (`Batalla::estallido_mp`). Los círculos nacen en la pelvis
  (6,57 unidades sobre los pies) y no siguen al cuerpo; la animación 0x36 entra un paso después del estallido (`mp_pide_36`).
  Sin ese paso el cuerpo subía antes que en el original y los círculos se veían bajos.
- **Aura de carga**: solo dibujaba las partículas (tipo 5). Ahora todos sus tipos (9, 14, 16 y 18), y solo en la animación 0x35
  (`Batalla::pide_carga`, petición 7).
- **Capas de mezcla 2 y 3** en partículas y sprites (`ptcl::color_capa`, `capa_ge`): restan o multiplican, como en `animado.rs`; antes
  se mezclaban o sumaban. La que resta da el tinte azulado del cuerpo al cargar.
- **La capa 3 de `animado.rs` multiplicaba al doble**: BT3T guarda el alfa doblado. Afecta también al blanco de la transformación.
- **Recorte de cuadros grandes** (`recortar_cuadro`): cortaba en el borde de la pantalla, y al repetirse la lista en el cuadro
  siguiente (efectos a 30 FPS) el corte asomaba como una línea recta. Ahora corta a 2 veces la pantalla.

Datos: solo cambia `comun_eft.bin` (`export_psp_efectos.py --comun`, AFS original); hay que copiarlo a la PSP junto con el EBOOT. Su
huella en `huellas.txt` no se ha tocado: el extractor dirá DISTINTO con el bueno.

Comprobado en PPSSPP, jugador Goku (End): los tres efectos frente a las fotos del original; el fogonazo de Máximo Poder dura
unas 8 actualizaciones en los dos; 60 FPS, y la CPU media de la carga igual que antes (4850 y 4933 µs). Simulador 341/341, con
la referencia de `carga_igual_que_antes` renovada (los cuadros comparten el generador de azar con las partículas).
Sin probar: la PSP real (el fogonazo llena la pantalla de transparencias), el rival rompiendo la guardia del jugador o entrando en
Máximo Poder, y la transformación tras el cambio de la capa 3. No portado: el empuje al rival cercano al entrar en Máximo Poder
(flag 0x4A, BtlHit_CheckNear) ni los sonidos 0x46 y de Máximo Poder: cómo recrearlos, en `Docs/POR_HACER.md`, «Elementos no
portados».

## Resplandor del movimiento rápido, EftGlow (22-12-2026, escrito por Claude a petición del usuario; área: efectos)

Se pidió como «el resplandor de Max Power», que es lo que decían los documentos. No lo es: lo enciende la petición de efecto 4
(BtlFx_UpdatePowerUpLook), que ponen las acciones de movimiento rápido. Comprobado en PCSX2 (copia aparte, estado de la ranura
1): con Max Power lleno, quieto o en el dash normal (0xF) no aparece y el aura sigue; en el dash con L2 (0x1A) aparece en el primer
cuadro del bucle, sustituye al aura y se va en 10 pasos.

- **Resplandor** (`efectos/resplandor.rs` y `efectos/dibujo/resplandor.rs`; `battle/eft_p_b.c` y `eft_q.c`): hasta 65 cuadros
  alrededor de diez nodos, con el color del tipo de aura. Las llamas mezclan, de lejos a cerca, y sus parejas suman.
- **Cuándo** (`Batalla::resplandor`): dash dragón 0x19 / 0x1A, dash circular, subida y bajada rápidas, carrera 0x31, golpe desde el
  dash, ataque 0x99, lanzamiento en picado 0xBB y la embestida de las técnicas. No con el flag 0x10 del parámetro +0x10.
- **Max Power**: el port ocultaba el aura en ese modo; ya no.
- **Brillo del modelo** (`graficos/brillo.rs`): el peso 65 en todas las texturas va con esta petición, no con Max Power. Los
  rayos del cuerpo salen más a menudo con el resplandor, también antes atado a Max Power.

Dato nuevo (opcional; `exportar_todo.py`, no `BT3Extractor.exe`): `resplandor.bin` (27 600 B, `export_psp_resplandor.py`, del AFS).

Comprobado: en los mismos pasos del dash, 45 llamas y 16 parejas de media frente a 45 y 15 en PCSX2, con el mismo color, tamaño
1,45 frente a 1,49 y alfa 0,21 frente a 0,22. En PPSSPP, el dash va a 60 FPS, con unos 300 µs más de CPU por cuadro que
quieto. Simulador 338/338. Solo se ha visto en el dash dragón del jugador: las demás acciones y el rival, sin ver. Sin probar
en la PSP real.

## Brillo dorado del Super Saiyan y rayos del Super Saiyan 2 (22-12-2026, escrito por Claude a petición del usuario; área: gráficos, efectos)

Medido en PCSX2 (copia aparte, estado de la ranura 1), leyendo la memoria con el SSJ y con el SSJ2 de Goku (End), que se
cargó cambiando en la copia el destino de la transformación. Toca `graficos/aura.rs` (zona de efectos).

- **Brillo** (`graficos/brillo.rs`, `brillo_ge.rs`; ObjGlow_Draw y GfxPost_DrawGlow, `sys/gfxm_a.c`): faltaba. Cada textura
  del modelo tiene un peso (60 o 30 de 128 en el SSJ; 0 en Goku base) con el que el cuadro, difuminado, se suma alrededor del
  peleador. Con esos pesos a 0 en la copia de PCSX2, el SSJ se veía como en el port. El índice del peso va en los bits 3 a 5
  del alfa del cuadro, junto al número del contorno; `celshading_ge::contorno` los ignora y ya no borra el alfa: lo hace
  `borrar_alfa` después del brillo. Con el resplandor del movimiento rápido, peso 65 en todo. Sin VRAM nueva: usa las páginas de las ondas y del
  desenfoque.
- **Rayos del cuerpo** (`efectos/rayos_cuerpo.rs` y `efectos/dibujo/rayos_cuerpo.rs`; EftBolt, `battle/eft_n.c` y `eft_o.c`):
  faltaban. Salen en las formas cuyo parámetro +0x00 tiene el bit 4 u 8. EftBolt_Shape y EftBolt_Draw, sin cuadrar en la
  descompilación, están comprobadas con el ensamblador.
- **Color del aura** (`graficos/aura.rs`): se dibujaba sin `Fragment2X` y salía a la mitad de luz (llamas pardas). Afecta a
  todas las auras.
- `#[inline(never)]` en varias funciones de dibujo: `psp_main_inner` pasaba el alcance de los saltos («out of range PC16
  fixup»). No cambia lo que hacen.

Datos nuevos (opcionales; `exportar_todo.py`, no `BT3Extractor.exe`): `brillos.bin` (41 232 B, `export_psp_brillos.py`; 243
trajes con brillo) y `rayos_cuerpo.bin` (10 544 B, `export_psp_rayos_cuerpo.py`), del AFS. Sin ellos no hay brillo o no hay rayos.

Comprobado: número, tamaño, alfa y color de las llamas del SSJ iguales que en PCSX2; color junto al torso (116, 129, 42)
frente a (123, 136, 50); la fórmula del brillo, aplicada a una captura sin él, da el aumento medido con él; 3,4 rayos
vivos de media frente a 3,8 en 40 muestras. En PPSSPP, 60 FPS y unos 230 µs más de CPU por cuadro. Simulador 337/337.
Sin probar: la PSP real y los rayos en el rival.

## Transformación de Goku a SSJ frente al original (22-12-2026, escrito por Claude a petición del usuario; área: transformación, efectos)

Medido en PCSX2 (copia aparte, estado de la ranura 1): memoria leída y foto en cada actualización de la acción 0xEC
(BtlAct_TransformA), comparada con la misma transformación en PPSSPP. Toca archivos de la zona de efectos
(`graficos/ptcl.rs`, `texpack.rs`, `efectos/`).

Diferencias encontradas y corregidas:
- **Texturas**: `tr_eft.bin` se había exportado del AFS del disco de PSP, que las trae reducidas (16×16, 16 colores). Desde el
  AFS original son de 64×64 y 256 colores: de ahí las vetas finas de los rayos. El archivo pasa de 125 264 a 347 024 bytes
  y su búfer (`TR_LARGO`) a 344 KB. `comun_eft.bin` (impactos) tiene el mismo defecto y no se ha tocado. La huella de
  `tr_eft.bin` en `huellas.txt` es la del archivo reducido: el extractor dirá DISTINTO con el bueno.
- **Rayos que faltaban**: EftPtcl_Draw recorta contra la vista las partículas con la flag 2 (EftPtcl_DrawAxisPolys); el port las
  descartaba enteras si asomaban tras la cámara. `ptcl::recortar_cuadro` (ClipPoly_ClipPlane), también en `animado.rs`.
- **Estallido tras el blanco**: 4 de sus 6 capas multiplican el fondo (capa 3, Cd × (1 + As)) y el port las sumaba. Ahora
  la 3 multiplica y la 2 resta, solo en `animado.rs`.
- **Ondas de pantalla** (ScrWarp_Spawn): nuevas, `efectos/onda_pantalla.rs` y `graficos/onda_ge.rs`.
- **Tiempos**: la espera 0x178 dura 32 actualizaciones, como en la medida (`CARGA_FORMA`; en el juego depende de la carga
  del disco). 0x177 y 0x179 siguen en 39 y 51.
- **Cámara**: los cortes 4 y 6 empiezan con los nodos de la animación nueva, y el 6 salta sin transición.
- **Cara**: grito al empezar y frase 0x22 al cambiar de forma, con su pista de labios.
- **Pelo y aura**: el empuje del pelo (BtlActChange_PushBack) y el aura apagada durante la transformación.

Dato nuevo (opcional; `exportar_todo.py`, no `BT3Extractor.exe`): `formas.bin` (25 776 B, `export_psp_formas.py`, del AFS): altura
de cada traje y pistas de labios de la frase 0x22.

Comprobado en PPSSPP: cámara a menos de 0,07 unidades del original en 0x177; 39, 32 y 51 actualizaciones; el fogonazo se
apaga en la misma actualización; misma duración a 60 y a 30 FPS; simulador 335/335; EBOOT compilado. CPU media del cuadro en
PPSSPP, antes y ahora: 0x177, 4867 y 5263 µs; 0x178, 4861 y 4862; 0x179, 4251 y 4270. GE igual.
Sin probar en la PSP real, ni la pausa durante la transformación, ni otras transformaciones frente al original.
Diferencias que quedan: el orden y el ángulo de rayos y relámpagos son al azar en los dos; al empezar 0x179 el port se
detiene unos 40 vblanks (0,7 s en PPSSPP) mientras carga el modelo, igual que antes de este cambio.

## Expresiones faciales por estado y quejas de los golpes (22-12-2026, escrito por Claude a petición del usuario; área: cara)

Porta los cuatro elementos que dejó sin portar la sección siguiente. Medido en PCSX2 (copia aparte, estado de la ranura 4),
cambiando en la memoria de la copia la vida de los luchadores y el bit 0x10000 de los flags del personaje.

- **Ojos cerrados** (flag 0x137, BtlFx_UpdateObjCmdFlag137; `Cara::ojos_cerrados`): tumbado sin vida, en neutral con poca
  vida si el personaje tiene el bit 0x10000 en sus flags (en los datos, solo el 157) y en la postura de la habilidad 1.
- **Boca de dolor con poca vida**: `unk28` del medidor es «poca vida» (BtlChar_PostScene: menos de 10000, sin el bit 0x80
  del parámetro +0x00 ni Max Power; `Params::poca_vida`). Con ella hay flag 0x96 tumbado, en neutral, al andar, dash, salto,
  subir, bajar y pasos. También en el perdedor de un choque (0x176) y durante 30 actualizaciones tras cada golpe de la cola
  de daño del atacante (evento 0x200000000, chr + 0xFE4); esa cuenta espera a que acabe la secuencia de la técnica.
- **Espera entre dos quejas** (BtlChar_PlayVoice, BtlCharVoice.timer): una por tipo de voz, 0,5 s en los tipos 0..4. Un
  luchador sin vida no se queja.
- **Quejas de los golpes** (`Rival::voces`): golpe recibido según la reacción (BtlHit_GetVoiceKind; no con el flag de
  ataque 0x400), ki blast, técnica según su sonido de golpe (tabla +0x153), final de un lanzamiento, pared, rebotes y
  suelo. Los eventos de impacto del partner también cuentan, y el flag 0x13B del atacante los calla.

Dato nuevo (opcional; `exportar_todo.py`, no `BT3Extractor.exe`): `voces.bin` (464 B, `export_psp_voces.py`, del AFS). Sin
él no hay espera entre quejas. `huellas.txt` no cambia.

Comprobado: en PPSSPP, la víctima de la 0x2E8 con 5000 de vida queda en neutral con la boca de dolor, y el jugador sin vida
en el suelo (0xD2 / 0xD5), con la boca de dolor y los ojos cerrados, como en PCSX2; un combate agresivo sin fallos; simulador
329/329; EBOOT compilado. El neutral con el bit 0x10000 y la postura de la habilidad 1 solo tienen prueba unitaria en el port
(la postura no se midió en PCSX2). Sin probar en la PSP real.
Sin portar: las voces de esfuerzo y las frases de combate (tipos 5 en adelante), los contadores +0xE14 / +0xE18 de las
habilidades, que anulan la poca vida, y la cuenta chr + 0xFF8 (ceguera).

## Expresiones faciales frente al original, ultimate 0x2E8 de Goku (End) (22-12-2026, escrito por Claude a petición del usuario; área: cara)

Medido en el juego original: estado guardado de la ranura 4 de PCSX2 (copia aparte del emulador), con la memoria leída
durante toda la técnica (BobjFace de los tres objetos: modo, forma, ojos y tiempos). Sustituye la simplificación de la
boca al hablar («se sortean») de la sección de la cara animada.

Diferencias encontradas y corregidas:
- **Boca al hablar** (`animacion/cara.rs`): el port sorteaba formas 1..4 cada tres pasos, y la 1 son los dientes apretados
  del dolor. El juego usa uno de dos patrones fijos (D_002C6C20 / D_002C6C40), que empiezan y acaban cerrados y no pasan por
  la 1. Ahora se portan BtlObj_SetSubState, BtlObjFace_Step, BtlObjFace_PickJawKeys, BObjFace_StepLipData y
  BtlObjFace_CanStart (`bobj_a.c`), también el giro de la mandíbula de los modelos con hueso.
- **Pistas de labios**: BtlObj_BindTables liga las del segundo idioma de voces con gSaveData->flags & 1, activo en esa
  partida; el port tenía las del primero, con los cierres en otros fotogramas. Ahora usa las del segundo.
- **Boca de dolor** (flag 0x96, BtlFx_UpdateSubStateFlag96, forma 1 fija): faltaba. `Rival::flag_dolor` dice en qué
  acciones; no en la víctima de una secuencia, tumbado, al levantarse ni en las recuperaciones.
- **Queja de la víctima**: salía en cada animación nueva de reacción. En el port sale ahora con los eventos de impacto
  0x80 / 0x100 del atacante (BtlFx_HandleImpactEvents).

Datos nuevos (opcionales; `exportar_todo.py`, no `BT3Extractor.exe`): `caras.bin` (576 B, `export_psp_caras.py`, del
ejecutable, con `--slus`) y `labios.bin` (62 KB, `export_psp_labios.py`, del AFS). Sin `caras.bin` la boca no se mueve al
hablar; sin `labios.bin` se usan las pistas del primer idioma. Los `_boca.bin` y `huellas.txt` no cambian.

Comprobado: en la 0x2E8 en PPSSPP, los modos de la boca del partner y de la víctima cambian como en el original, con 1 o 2
fotogramas de diferencia (el patrón es al azar en los dos); simulador 325/325; EBOOT compilado. Sin probar en la PSP real.
Sin portar: flag 0x137 (ojos cerrados), la espera entre dos quejas (BtlCharVoice.timer), la forma 1 tumbado con el
medidor unk28 y las quejas de los golpes que no pasan por esos eventos.

## RemakePSPAlpha_57: una cuenta por actualización y otros tamaños (23-12-2026, escrito por Claude; área: combate)

Base: RemakePSPAlpha_56 y las grabaciones t30 a t38 de Claude Code (personajes pequeños, grandes y gigantes). Hasta
ahora, solo en el simulador y en PPSSPP: 225 de 239 guiones iguales a la PS2. El resto, en `BT3_COMBAT_QA.md`.

**Lo que fallaba contra la PS2**
- **Lanzado contra el límite del escenario** (t31/02, t31/05, t33/06, t35/08): rebota (0xE8 libre, 0xE7 si no).
  BtlMove_DeflectAtStageLimit gira el rumbo en la actualización siguiente al tope; el port lo giraba en la misma, así
  que nunca chocaba y resbalaba por el borde hasta una roca.
- **Agarre normal a un gigante** (t33/09): falla (0x9D). Con el rival pasivo no se miraba BtlHit_CheckThrowBreak.
- **La pausa del combo** (t35/06): son 7 actualizaciones y vuelve a neutral. Duraba 9, y el botón siguiente salía como
  remate en vez de ki blast.
- **Lanzamientos** (t31/04, t32/04, t34/04): cerca del borde el que lanza se gira hacia el centro (BtlAct_Throw fase
  0); BtlActThrow_SetReleaseHeading completo, con react.back, los ángulos A y B y el giro de la raíz. Los personajes
  55, 119 y 139 empiezan el lanzamiento sin fundido (react.unk10).
- **Z-Burst Dash 0x35** (t37/02 a 05): 0xC dura dos actualizaciones, la primera frena, y se para al topar con el rival
  (también con un gigante).
- **Dash contra el rival** (t9/06): frena en la actualización siguiente al choque, no dos después.
- **Andar de lado cerca** (t30/07, t31/07, t32/07, t34/07): el cambio de 8 a 9 mira la dirección ya girada por la
  órbita.

**Una cuenta por actualización de 30 Hz**
- El port parte cada actualización en dos pasos de 60 Hz. Los giros, la órbita (BtlMove_ApplyOrbit), la separación de
  los cuerpos (BtlMove_PushOut), la raíz de la animación y el choque con el escenario se calculaban dos veces, cada
  una con medio movimiento, y el resultado se desviaba. Ahora el primer paso adelanta la mitad y el segundo rehace la
  cuenta de la actualización entera. Las posiciones de t2, t3, t5 y t18 pasan de 5 a 40 unidades de error a 0 a 6.
- **El golpe es lo último de la actualización**: los dos acaban de moverse antes de que se note. Se perdía medio paso,
  9 unidades a 2000 km/h.
- **Resbalar por una ladera** (t3/06, t18/03, 07 y 08): la gravedad corre también en el suelo y el margen para seguir
  en él sale del movimiento propio, no de lo que avanzó tras el choque.

**Nuevo**
- **Absorber técnicas** (BtlColl_TryAbsorb, técnicas con el flag 4) y la **absorción a tiempo** desde un tambaleo. La
  tienen tres personajes: 103, 104 y 144.
- **Técnicas que no hacían daño**: las nueve del anillo (clase de efecto 4: Piccolo, Krilin, Frieza 2.ª forma, Nappa,
  Janemba, Fasha, Syn, Omega y Nuova Shenron). Ahora crean sus disparos y golpean como en el juego
  (`efectos/anillo.rs`).
- **Discos** (clase 5, `efectos/multiple.rs`): salen todos, cada uno con su parte del daño. Antes, uno con todo.
- **El rayo que barre** (clase 3, `efectos/barrido.rs`): recorre su arco y llega al rival a los 11 pasos. Antes salía
  recto.
- **Técnicas que atrapan** (reacciones 0x1D y 0x1E, 7 técnicas: Hercule, Guldo, General Blue, Frieza, Gotenks SSJ,
  Super Buu y Super Garlic Jr.): el que atrapa pasa a 0x12A..0x12C (BtlAct_SuperRushFinishHandler) y el atrapado a
  0x133..0x135 (BtlAct_SuperRushCaughtHandler), con el daño repartido en los eventos de la animación. Eran un golpe
  normal (`efectos/lanzado.rs`, `RAccion::Capturado`, `Fase::Cierre`).
- **Las que atrapan o agarran no hacen nada a un gigante** (BtlColl_GuardRush), salvo con el bit 0x8000000.
- **Dos disparos de una ráfaga en la misma actualización** son dos golpes. Antes el segundo se perdía.
- **Técnicas de tipo 1, 3, 8 y 9** (BtlAct_SuperLongBeam, SuperRepeat, SuperRushFly y SuperWarpBeam), que iban
  simplificadas: el disparo de dos etapas, el que se repite a cambio de vida, el vuelo que lleva el jugador y el rayo
  tras teletransportarse delante del rival.
- **La autodestrucción** deja al que la usa con 1 de vida, y las técnicas con el flag 0x4000 acaban cayendo (0xD9).

**Más fallos medidos**
- **Chocar contra paredes que no lo eran** (t2/06): la normal de la pared es la del último triángulo que empujó al
  luchador (StgCol_PushCb), no una sonda aproximada. `Cuerpo::normal` y `colision::mover_esfera_normal`.
- **La esfera del cuerpo** (t2/08): empuja triángulo a triángulo en el orden de la malla (ColMesh_WalkNode) y el
  barrido siguiente sale de donde quedó antes de ponerlo en el suelo (BtlColl_UpdateGround va después). Rozando una
  ladera, el último triángulo decide si es choque contra pared o contra suelo.
- **Técnica con el rival cerca** (t39/04): antes va el paso atrás 0x1B (BtlAct_CheckTechniqueInput), salvo con el flag
  0x200 o en las de tipo 10.
- **Tiempos de las técnicas** (t12, t13, t39/02, t39/04): los flags 0xA7, 0xA8 y 0xA9 que levanta el efecto los ve el
  manejador dos actualizaciones después (`EfeTec::espera`). La carga acababa antes y el bucle de disparo (+3) se
  saltaba si el efecto ya había terminado. EftShot_GetLeadTime da 38 y 20, no 39 y 21: la FPU de la PS2 trunca.
- **Rayos y ráfagas pegaban una o dos actualizaciones tarde, y no siempre las mismas** (t12, t39): en el juego los
  efectos se mueven y prueban sus golpes al final de la actualización (EftDet_FighterPass). Aquí el paso de los efectos
  caía en el primer o en el segundo paso de 60 Hz según cuándo empezaba el combate. Ahora corre siempre tras el segundo
  y los golpes se miran antes de que nadie se mueva (`golpes_de_efectos`, main.rs). Los tiempos de t12/05, 06 y 09,
  t39/03 y 09, t13/09 y t41/02 son los de la PS2 golpe a golpe.
- **Los ki blasts, igual** (t21/05, t21/06, t11, t16): pegaban, se desviaban o se absorbían una actualización tarde.
  `golpe_de_kiblast` y `golpes_de_kiblasts`; `Cpu::refrescar_blancos` pone a los dos luchadores como quedaron.
- **A 30 FPS** un cuadro lleva una actualización entera: si empezaba a mitad de una, ese cuadro da un solo paso.
- **Golpes por la espalda** (t41/02): las técnicas, las habilidades y los ki blasts no guardaban react.back, y el
  golpeado hacía siempre las animaciones de frente (0x9E..0xA1 en vez de 0xA2..0xA5).
- **Volúmenes sin velocidad** (t41/02, variante 3 del anillo): BtlColl_GetHitDir empuja desde el volumen hacia el nodo
  3 del golpeado. Antes, en el rumbo del atacante: la técnica de Frieza 2.ª forma daba 4 de sus 6 golpes.
- **Los disparos que agarran** (Genkidama, t13/09) salen a la segunda actualización del evento, no en la misma.
- **El jugador, al salir volando, no chocaba como el rival** (t40/02): su reacción se movía por un lado y el choque con
  el escenario iba por otro, así que no sabía qué suelo pisaba ni qué pared tocaba, y su caída no volvía a cero
  (acababa resbalando cuesta abajo). `Cpu::colisionar_jugador`.
- **Anillos de disparos a la medida del personaje** (t39/02): BtlScene_GetCharScale = altura / 19.35. Alrededor de un
  gigante quedan más lejos, tardan una actualización más y golpean distinto. En los demás efectos sigue siendo 1.
- **Choque de golpes 0xFA** (t12/07): 5.8° de vuelta por actualización, ya sin compensar los dos medios pasos.

**Archivos de otras áreas**
- `combate/colision.rs` (escenario): `Cuerpo::segundo`, `medio` y `normal`; `Cuerpo::paso` rehace el barrido en el
  segundo paso. Sin poner `segundo`, se comporta como antes, salvo el margen del suelo.
- `efectos/volea.rs` y `efectos/tecnicas.rs` (efectos): `Rafagas` lleva también las clases 3, 4, 5 y 8, `crear_objeto`
  sale de `disparar`, y la clase 6 usa el código de la 0. Cuatro archivos nuevos: `anillo.rs`, `multiple.rs`,
  `barrido.rs` y `lanzado.rs`. Dibujan sus emisores; faltan los modelos (ver `EFECTOS_PENDIENTES.md`).

**Aviso para quien fusione `main.rs`**: varias funciones llevan `#[inline(never)]` para que el bucle principal no pase
de 128 KB (ver la _56).

**Laboratorio**: la traza de la PS2 lleva también los sonidos pedidos (`LEEME.md`). `t41.py`: las técnicas
nuevas con sus personajes (grabados el 02 y el 03; los otros seis, pendientes). `t39.py` y `t40.py` son de Claude
Code. `probar_disparo` crea los rayos con su radio entero (`rayo_cortado_en_roca` fallaba al tener la malla de e00
cargada).

**Falta**
- Comparar con la PS2 las técnicas de Piccolo, Krilin, Guldo, Hercule, Cooler y Tapion (`t41.py`): solo están sacadas
  de la descompilación. Las de Frieza 2.ª forma y Janemba ya coinciden.
- Las animaciones de andar de lado cambian unas actualizaciones antes o después que en la PS2 cuando la cámara gira
  (t9/06, t30/07, t32/07, t34/07): depende de la cámara.

<!-- La sección siguiente llegó con la rama claude-code-5. El código que quedó es el de la _57 (ver arriba). -->

## Claude Code (rama claude-code-5): absorción completa y grabaciones t39 / t40 (23-12-2026, escrito por Claude; área: combate, laboratorio)

Base: pelea56. Sin cambios de las diferencias de t30..t38 (las lleva la otra sesión: `Claude_Code_kit/nota_t30_t38.txt`).

- **Absorción decidida por el que dispara** (BtlColl_TryAbsorb, btl_char_coll_b.c:1359, tras TryReflect en
  `Batalla::respuesta_kb`): el blanco (el rival o, con un disparo `ajeno`, él mismo) absorbe de frente lo absorbible
  (`Proyectil::absorbible` / `abs_ki`) con el flag 0x54 (su 0x3D) o con la absorción a tiempo. El disparo acaba sin
  golpe y el ki va a `absorbido`, que cobra el rival con `cobrar_absorcion` (BtlMember_AddKi y la barra de Max Power
  si no está en ella). Ya no se absorbe al recibir el impacto (main.rs y `Cpu::impacto_jugador` /
  `devuelto_al_oponente`); `absorber_kiblast` queda para la prueba del simulador.
- **Técnicas con BtlSuper_GetFlags & 4**: también se absorben (también los golpes de un rayo, en `golpe_rayo`). Cada
  golpe da BtlSuper_GetKiCost / (disparos × hitsB); un disparo que no es rayo, todos sus golpes a la vez como en el
  port. Disparos × hitsB = BtlSuper_GetHitCount / (hitsC + 1), de los campos que ya había (`golpes`, `max_golpes`).
  Los proyectiles de las ráfagas (clase 1, `proyectiles_rafaga`) no pasan por aquí: sin absorción.
- **Absorción a tiempo** (BtlColl_TryAbsorb `alt`: flag 0x41 con la ventana +0x1074 y BtlParam_GetFlags & 2): en una
  reacción, como el desvío a tiempo (`ventana_absorcion` con `Rival::desvio_a_tiempo`). El ki entra ya en la reacción
  y la acción forzada por el flag 0x6B es la 0x3D con BtlParam_GetFlags & 2 (BtlAct_CheckForced; `forzar_desvio`).
- Prueba nueva del simulador: `absorcion_desde_el_que_dispara`.
- **Grabaciones nuevas** con base_recoome_janemba.p2s (Recoome contra Janemba gigante): t39 (las entradas de t12:
  rayos, rush, choques, cargas a tope) y t40 (las de t13: agarre roto, remates, habilidad, transformación, Ultimate).
  Las dos con guion para los dos lados. Trazas en el kit (`ps2_trazas_nuevas/t39_t40.tgz`).

## RemakePSPAlpha_56: ki blasts que vuelven y entradas de más (23-12-2026, escrito por Claude; área: combate)

Base: RemakePSPAlpha_55 (3d763e1). Salen de tres tandas nuevas grabadas en la PS2: t19, t20 y t21
(`Scripts/laboratorio_ps2`). Hasta ahora, solo en el simulador y en PPSSPP.

- **Un ki blast desviado, rebotado o devuelto cambia de dueño y puede dar a quien lo disparó** (EftKiBlast_Turn,
  eft_r.c:1070; t20/03, t21/05, 06 y 09). Antes se acababa al tocar. Sale en la dirección de BtlCharApi_GetDeflectDir
  (btl_capi_a.c:992): lo que mira el que lo desvía girado al azar según su animación, o un cono de 0.3 radianes hacia
  quien lo disparó. El daño es el del ki blast del nuevo dueño (BtlKiBlast_GetOfHit). El desviado deja de perseguir y
  no se gira más; el devuelto (0x3C) empieza otra vez su vida y persigue al otro. También choca contra los ki blasts de
  quien lo disparó.
- **El oponente hacía cosas que nadie había pedido al recuperarse** (t20/09, t21/06). Mientras reaccionaba no se leía
  su mando, y al recuperarse un botón pulsado antes del golpe contaba como un toque nuevo.
- **Los disparos del oponente se paraban en el aire mientras reaccionaba.** Ahora siguen, como los del jugador.
- **La segunda mano de los ki blasts** (t16/08, t19/07): con el flag 0x100 del parámetro (64 personajes), la primera
  sale con la 0x71 y todas las demás con la 0x72. Antes se alternaban siempre.
- **□ al final de un ki blast** (t19/02 a 04): el reposo de la 0xAE decide con BtlDecide_Main(0x81CEA) y
  BtlDecide_Attack(0xC). Ni combo, ni golpe cargado, ni técnicas, ni pasos, ni andar.
- **La guardia tras un tambaleo** empieza ya en su postura, 0xF1 con ↑ y 0xF3 con ↓ (t19/06, t21/03).
- **Sonic Sway contra el combo automático** (t7/07): el segundo golpe ya no llega. La prueba de contacto posaba a los
  dos
  con el fundido de la animación un paso atrasado; el juego los posa con el de esa actualización. Vale para todos los
  golpes que llegan mientras uno de los dos cambia de animación (`anim::adelantar_fundidos`).
- **Lanzamiento en picado** (t20/08): el agarre de un atacante con el flag 0x200 pasa a la reacción 0x25
  (btl_char_hit.c:1218). Lo llevan cinco personajes: 82, 83, 87, 119 y 160. En la prueba el flag está forzado en Goku.
- **Una animación sin datos** deja puesta la anterior (BtlObjAnim_Load da NULL), con su longitud. Antes duraba un
  fotograma.
- **Bajar andando cuesta abajo**: `Batalla` ya no usa el suelo de donde estaba (como `rival.rs`).
- **BtlAct_GetHeightRatio** usa el techo del escenario: elige entre 0x7B y 0x7C, y entre 0x8B y 0x8C. Daba siempre 0.
- **Ki blasts con varios disparos por animación del oponente**: cada uno en su evento y con su parte del daño.

**Laboratorio**
- Orden `Q lado n valor` del guion (1 a 3: flags, flags2 y flags3) y `param=[(lado, offset, valor)]` en las pruebas:
  cambian los parámetros de un personaje en los dos juegos.
- Orden `S lado a b c`: por qué variante va cada tambaleo. El juego no las reinicia entre combates, y de la postura
  depende si el golpe siguiente llega una actualización antes. `comparar.py` las saca de la grabación. Con eso t19/07,
  t21/05 y t21/06 coinciden al cuadro.
- La burla 0x43 sale una vez por combate; en las partidas base ya había salido, así que los guiones empiezan con ella
  hecha.

**Archivos de otras áreas** (efectos)
- `efectos/kiblast.rs`: `ResKb`, `girar` y el giro en `Kb::post`. Los disparos girados llevan `RegistroKb::ajeno`.
- `combate/lucha.rs`: `Quien::KbAjeno`.
- `animacion/anim.rs`: `sigue`, `adelantar_fundidos` y `volver_fundidos`.

**Aviso para quien fusione `main.rs`**
- El bucle principal está al límite de lo que salta una rama del MIPS (128 KB): con unas líneas más, el compilador da
  `out of range PC16 fixup`. Se arregla sacando un bloque a una función `#[inline(never)]`, como `preparar_guion`,
  `contacto_jugador` y `esferas_propias` en esta versión.

**A 30 FPS**
- El paso de los efectos va detrás de los dos pasos de lógica del cuadro, no entre ellos: un ki blast puede llegar una
  actualización (1/30 s) más tarde que a 60 FPS (t21/05 y 06). El resto de t2, t4, t11, t12, t14 y t21, igual.

**Falta**
- El ki blast devuelto por un luchador en plena reacción no mira su desvío a tiempo.
- El devuelto que persigue no cuenta con lo que se mueve su blanco (EftAim_Home, `lead`).

## Claude Code (rama claude-code-4): absorción de ki blasts 0x3D y grabaciones t30..t38 (23-12-2026, escrito por Claude; área: combate, laboratorio)

Base: pelea55. No toca `mover_proyectiles`, `kiblast.rs` ni `retomar` (los lleva la otra sesión).

- **0x3D, absorción de ki blasts** (BtlAct_Action3D, btl_act_c.c:1030; BtlColl_TryAbsorb, btl_char_coll_b.c:1359): en
  la guardia, con flags2 & 0x20 y BtlParam_GetFlags & 2 (`Defensa::absorbe`), un ki blast llegando y ○ + ← / → (entrada
  43) dan la 0x3D en vez de la 0x3B: 0xF9 y luego 0xFA en bucle hasta soltar ○. Mientras dura (flag 0x54), un ki blast
  de frente que no sea de los tipos 2 / 3 no golpea: su coste × 3 entra como ki y, si entró algo y no está en Max
  Power, × 30000 / 100000 en la barra (`Batalla::absorber_kiblast`, llamada al recibir el impacto en main.rs y en
  `Cpu::impacto_jugador`; el efecto del disparo estalla como en un golpe). Falta: las técnicas con BtlSuper_GetFlags & 4
  que el juego también absorbe y la absorción a tiempo (flag 0x41 con la ventana +0x1074). Solo la tienen Android #19,
  Dr. Gero y Super 17 (los tres con flags2 & 0x20); sin savestate con ellos no está medida contra la PS2.
- **Savestates nuevos** (no van en git: `*.p2s` en `.git/info/exclude`; copias en el kit, `ps2_savestates_NO_COMPARTIR`):
  `base_svegeta_frieza2.p2s` (base_vegeta_frieza tras transformarse los dos con R3: Super Vegeta contra Frieza 2.a forma,
  grande y con flags3 0x40) y `base_recoome_janemba.p2s` (Recoome contra Janemba gigante, escenario 0, hecho por los menús
  del juego en PCSX2). En las dos el lado sin guion lo puede mover la IA: las pruebas dan guion a los dos (`p0=[]`).
- **Grabaciones nuevas** (`Scripts/laboratorio_ps2`, trazas en el kit): t30 (entradas de t2 / t3 / t8 / t9 hechas por
  Gohan niño, diminuto), t31 (por Frieza 2.a, grande), t32 (por Janemba, gigante), t33 (guardia rota por el cargado de
  nivel 2 en Max Power, 0x51, cinco veces: el defensor sale volando aunque guarde; y agarres a Janemba), t34 (Super
  Vegeta contra Frieza 2.a), t35 / t36 (guardias, Power Guard y agarre fuerte, grabadas antes de saber que la otra
  sesión hacía t19..t21), t37 (dash desvanecido 0x35 de Janemba en Max Power; Power Guard de Janemba y de Recoome) y t38
  (agarre fuerte 0xB6 acercándose). Medido: el agarre fuerte 0xB6 no conecta nunca (contra diminuto, normal, grande y
  gigante; quieto, andando, tras un dash y en el aire): 0x186 -> 0x187 sin avanzar y neutral. El lanzamiento de un
  gigante (Janemba, agarre normal 0xB4 a Recoome, t32/04) sí conecta.

## RemakePSPAlpha_55: los fallos medidos contra la PS2 (23-12-2026, escrito por Claude; área: combate)

Base: RemakePSPAlpha_54 (e700bd7). Cada arreglo se ha comprobado con la misma prueba grabada en la PS2
(`Scripts/laboratorio_ps2`). Resultados completos en `BT3_COMBAT_QA.md`.

**Los cinco fallos de la _54**
- **Lanzamiento junto a una pared** (t2/08, t13/02, t7/09): el rival va sujeto por su nodo a la mano del que lanza y
  sale antes de acabar 0x97, a 1000 km/h (BtlChars_UpdateHold, btl_act_h_b.c).
- **Recuperación con abajo** (t14/07): 0xE6 decide con las órdenes del juego y conserva la subida.
- **Cadena de desvanecimientos en Max Power** (t5/04): tiempos exactos. Lo que queda son ki blasts, que el juego
  reparte al azar.
- **Golpe a tope** (t12/08): los tiempos y el daño son los del juego.
- **Rayo en ráfaga** (t12/02): el rumbo del golpe es el de creación del disparo. Cuántos disparos dan depende del azar
  del juego.

**Fallos nuevos encontrados y arreglados**
- **La parálisis del jugador no acababa nunca** (t15/05 y 06). Las reacciones del jugador no llevaban
  BtlAct_UpdateGauges / UpdateTimers: tampoco el ki ni las pulsaciones que debe derribado.
- **Caer de un borde** (BtlDecide_Common bit 0): sin vuelo ni suelo dos actualizaciones, pasa a 0x11. Antes caía de
  pie, en reposo.
- **Salto y caída**: aceptan el dash dragón, la subida y la bajada rápidas, bajar y el dash con X sin dirección
  (btl_act_d.c:895 y 954).
- **Aterrizar cuesta abajo** no levantaba el flag 0xF, ni en el rival ni en el jugador (t15/09).
- **Guardia**: el retroceso empieza en la actualización siguiente y conserva el rumbo (t11/07 y 09). Con ○ mantenido,
  las reacciones acaban directamente en guardia (BtlAct_GetIdleFollowUp; t14/04).
- **Onda 0x42** desde una reacción: una actualización antes (t14/05 y 06).
- **Dash contra el rival**: la parada 0xE se pide en la fase de decisión (t7/02 y 03).
- **Choque de golpes 0xFA**: los dos giran uno alrededor del otro y el daño es el de la PS2, 2710 (t12/07). Se paran
  a la misma distancia (BtlMove_PushOut también para el oponente con el jugador ya movido) y giran 5.8° por actualización.
- **Choque de rayos perdido 0x104**: espera la recarga del modelo roto y vuelve a donde empezó (t12/05 y 06).
- **Recuperación junto al suelo 0x27**: la raíz sube al luchador 2 m y sigue en vuelo.
- **Andar de lado cerca**, **golpes cargados de lado**, **ki blasts** (serie, cola y apuntado de pecho a pecho):
  t8/03, t2/05, t2/06, t3/05.
- **Persecuciones tras un golpe (Lightning Attack)**, t18: con □ a la vez que L2 + X gana el combo, y la media vuelta
  0x3A mira el modelo y no el rumbo. Las ocho pruebas dan los mismos golpes y daño que la PS2.
- **Búsqueda 0x36**: la ventana de la primera del combate empieza de cero (leído de la memoria de la PS2; t16/02 y 03).
- **Golpe contra el suelo 0xCD**: en vuelo acaba en 0xE6, y con una dirección mantenida se recupera o rueda (t17/02).
- **La IA usa las Ultimates de agarre** sobre el jugador (t13/09 con los lados cambiados: 14040 de daño, como la PS2).

**Fallos vistos por el usuario (23-12-2026)**
- **El luchador se salía del mapa.** La malla de colisión de la zona tiene un agujero donde está cada objeto que se
  rompe (rocas, columnas, casas): en el juego lo tapan las mallas de los objetos (StgColRec, StgCol_QueryZone,
  eft_det_b.c:110). Sin ellas se entraba por el agujero y se acababa debajo del suelo. Ahora `e<NN>_col.bin` lleva
  también el suelo que queda bajo cada objeto roto (la malla del juego con roto != 0). **Hay que copiar los 35
  `e<NN>_col.bin` nuevos** (`export_psp_colision.py` y `BT3Extractor.cs`, sin compilar aquí). 35 escenarios, 60000
  pasos al azar en cada uno (`sim salirse`): de 34791 pasos bajo el suelo y unos 1700 agujeros pisados a 0 y 3
  (bordes de un paso).
- **La cámara de las vistas y las entradas saltaba al final** de cada una: en el paso entre dos estados volvía al
  primer fotograma de la que acababa, y ese cuadro era el que se fundía durante 1 s. `Asalto::t_cam`.

**Guardias (BtlHit_CheckGuard)**
- **Flag 0x40**: el combo 0x44 para los golpes de combo que le llegan de frente (daño de guardia y empuje) y sigue
  (t4/04, igual que la PS2).
- **Guardias a tiempo, flag 0x41**: con GUARD mantenido, un golpe normal se para desde los tambaleos, el aturdido,
  contra el suelo, al levantarse, en 0xE6 y en el retroceso de la guardia (↑ / ↓ / nada según la altura).
- **Desvío a tiempo**: un ki blast con la ventana +0x1074 abierta se desvía desde una reacción y sale la 0x3B.
- **Power Guard** y las demás habilidades de Max Power sobre la dureza: 0x40 (no se inmuta), 0x100 (la anula) y 0x80
  (los ki blasts rebotan), y los flags 4 / 8 de cada personaje (`rival::dureza`).
- De estas, solo la primera está comparada con la PS2; las otras salen de la descompilación y del simulador.

**Laboratorio**
- El guion acepta `E lado 0/1` (held flag 0xE al empezar), y `comparar.py` lo saca de la grabación. Con eso valen las
  pruebas de t15 que empiezan en el aire.
- La traza anota la reacción a un golpe desde la actualización en que empieza, como la de la PS2.
- Orden `A n`: la semilla del azar, para buscar si alguna tirada da los golpes grabados en la PS2.
- Órdenes `F lado 0` (sin objetivo fijado) y `E lado 1` (flotando, como Frieza). `nota.py` marca VACIA la prueba en la que no
  pasa nada: t16/02 y 03 salían PASS sin comparar nada, porque la búsqueda 0x17E cortaba la comparación.
- t15 es ahora la repetida por Claude Code, con las entradas después del aterrizaje de Vegeta.

**Archivos de otras áreas** (cambios pequeños, para el equipo de escenario y efectos)
- `combate/colision.rs`: `MAX_TRI` 10240 (el escenario 3 pasa a 10010 triángulos), `suelo_encima` y una red de
  seguridad en `Cuerpo::paso`: sin suelo debajo pero con uno encima, sube a él. `export_psp_colision.py` y
  `BT3Extractor.cs`: las mallas de los objetos rotos. Falta dibujar los objetos enteros y su rotura
  (`Docs/escenarios/DESTRUCTIBLES_DISENO.md`); el dato de su colisión ya se sabe leer (roto == 0).
- `camara/camara_juego.rs`: `control_yaw`, `descansar(&Entorno)` conserva el rumbo de la cámara de la IA, y `girar_a`
  borra `saltar`.
- `efectos/emisor.rs`: `MOV_RIVAL`. `efectos/tecnicas.rs` (`perseguir`) y `efectos/volea.rs` (`guiar`): apuntan por
  delante del rival según se mueve. `efectos/volea.rs`: `RegDisparo.vel`.
- `animacion/anim.rs`: `yaw_raiz` y `yaw_de`. `main.rs`: `pecho_rival` y las llamadas del agarre.

**Unión con Claude Code** (rama `claude-code-3`, su sección es la siguiente): 0x24 y 0x3B. La 0x24 desde un tambaleo vale
ahora también para el jugador (`Cpu::jugador_detras_desde_tambaleo`).

**Sin portar**: la absorción 0x3D y el giro del efecto de un ki blast desviado (`EftKiBlast_Turn`, de `efectos/`).

## Claude Code (rama claude-code-3): desvanecerse detrás 0x24, desvío de ki blasts 0x3B y pruebas t15..t18 (22-12-2026, escrito por Claude; área: combate, defensas)

Base: e700bd7 (RemakePSPAlpha_54). Reparto con la otra sesión: aquí solo las defensas (0x24, 0x3B, Power Guard y
guardias justas); no se tocan t2/08, t14/07, t12/02, las persecuciones, los agarres gigantes ni la IA.

- **0x24, desvanecerse detrás del rival** (BtlAct_VanishBehindHandler, btl_act_e.c:590): nuevo. Sale con GUARD
  pulsado si el rival tiene el flag 0x85 (su paso de desvanecimiento 0x20..0x23 salió del combo 0x44: held flag
  0x83), con objetivo fijado y cerca, ki para 20000, flags2 & 8 y la ventana +0x1080 > 0 (sin pulsar GUARD en las 15
  actualizaciones anteriores; el valor de antes de la actualización, porque el juego decide antes que las ventanas).
  Desde neutral y andar cerca (BtlDecide_Main 0x40000) y también tambaleándose (BtlAct_HitStaggerHandler, 0x840000):
  `Cpu::detras_desde_tambaleo` devuelve el rival a su batalla y la 0x24 entra en la actualización siguiente. Anim
  0xF6, contador 7, aparece detrás en el 1 (como `AparecerDetras`), intocable (0x42..0x46). Medido en PCSX2: t16/05..07
  (Goku contra Gohan niño) y t17/07, t17/08 (Vegeta contra Frieza): el rival desaparece detrás en la actualización
  siguiente a su ○ (25, 28, 31; 45, 48).
- **0x3B, desvío de ki blasts en la guardia** (BtlAct_Action3B, btl_act_c.c:964): nuevo. En la guardia, con flags2 &
  0x20 (y sin BtlParam_GetFlags & 2: esos absorben con 0x3D, sin portar), un ki blast del rival llegando en 90
  actualizaciones o menos y ○ mantenido + ← / → pulsado (entrada 43). Contador 4 que la entrada 43 rellena y soltar ○
  deja a 0; cada final de 0xF9 / 0xFA (evento 0x31; 12 fotogramas, medido en t16/08) quita uno y cambia de animación.
  Con los flags 0x50 / 0x51 los ki blasts que le llegan de frente salen desviados (BtlColl_TryDeflect) como en
  EftKiBlast_Turn (eft_r.c:1070): atrás al 70 % hacia su posición anterior, dirección contraria (sin las dos tiradas
  del generador que el juego le suma), sin perseguir, sin golpear ni volver a desviarse; el que desvía cobra 5000 de
  Blast (medido: +5000 por disparo en t16/08). Los ki blasts con efecto chocan en `kb_del_efecto`: allí el desviado
  no golpea y cobra igual, pero el efecto acaba en el punto (el giro del efecto, EftKiBlast_Turn, es de efectos/, sin
  portar). El devuelto del 0x3C tampoco está en ese camino (sin cambiar: no es de esta rama tocarlo sin medirlo).
- **Resultados** (`nota.py`, 136 pruebas t2..t18): las 112 de la base e700bd7 dan lo mismo que en ella (65 PASS, 34
  PARTIAL, 13 FAIL; ninguna peor). Nuevas: t16/02..07 PASS (dash sin fijar y 0x24), t16/08 PARTIAL (el jugador igual
  que la PS2; el rival lanza el tercer ki blast con la otra mano, 0x71 / 0x72), t17 PARTIAL / FAIL sobre todo porque
  el port no hace el aterrizaje de Vegeta al empezar (como t15), t18 para la otra sesión. Simulador: 336 de 337; la que
  falla (`rayo_cortado_en_roca`) falla igual en e700bd7 en este PC: diferencia de los archivos del mapa e00, no de
  código.
- **Pruebas nuevas en PCSX2** (`Scripts/laboratorio_ps2`): t15 repetida con las entradas tras el aterrizaje de Vegeta
  (válida: onda explosiva a la 26), t16 (dash sin objetivo fijado: flag 5 quitado en el savestate con
  `poke=[(0, 0x1085, 'B', 0x08)]`; cadena de desvanecimientos; ○ + lado contra ki blasts), t17 (lo básico con Vegeta
  contra Frieza) y t18 (persecuciones: golpe cargado, L2 + X con el rival en 0xD5 da el dash dirigido 0x19 y □ el
  golpe 0x57). Las trazas de PS2 no van en git: en el kit (`ps2_trazas_nuevas`).

## RemakePSPAlpha_54: golpes de las habilidades y unión con Claude Code (22-12-2026, escrito por Claude; área: combate)

Base: RemakePSPAlpha_53 más la rama `claude-code` (5582a13; su sección está más abajo). Las 96 pruebas de
`Scripts/laboratorio_ps2` se han repetido con este EBOOT: resultados en `BT3_COMBAT_QA.md`.

**Habilidades (Blast 1) que golpean**: antes solo se veía la animación.
- Las ranuras 0 y 1 cargan su efecto (`c<pers>_r0.bin` / `_r1.bin`, que ya existían) y su definición
  (`DefRanura::de_skill`, EftShot_BuildParam, eft_h.c:182). Los eventos salen en los fotogramas fijos de la habilidad.
- El golpe sale del registro del efecto (`Batalla::golpe_habilidad`) y lo recibe `Rival::impacto_habilidad`
  (BtlColl_HitByStrike / GuardStrike, btl_char_coll_b.c:695 y 435), también cuando la IA golpea al jugador. Vale para
  las ondas explosivas, las que paralizan y las demás del mismo tipo.
- La habilidad de id 1 asusta al rival a menos de 100 unidades: tambaleo y pierde el objetivo (BtlHit_CheckGrab,
  btl_char_hit.c:350). Medido en t13/07.
- Las paralizantes coinciden con la PS2 (t15/05 y 06, Frieza a Vegeta). Las ondas no se han medido. Sin portar: las
  habilidades pasivas 0x3A / 0x3B y la inmunidad por forma.
- Memoria: 548 KB más de búferes estáticos (`HAB_BUF`). En modo de 32 MB quedan unos 4.7 MB libres con el escenario 0.

**Arreglos**
- **Ki blasts y rayos contra el cuerpo**: prueban las esferas de las partes del cuerpo del rival
  (`contacto::esferas_cuerpo`, radio en +0x30 de cada parte), no un cilindro fijo de pie. Ahora dan a un rival
  tumbado.
- **Daño de las técnicas sin la rebaja del combo**: BtlColl_HitByRush llama a BtlMember_Damage con 0x100
  (BTL_DMG_NO_SCALING, btl_char_coll_b.c:816 y 879). El rayo cargado quita 11220, como la PS2.
- **Fin de la carga (0xA7) con cualquier clase de efecto**: EftTechEvtTask_Draw (eft_k.c:771) no mira la clase; el
  port solo lo hacía con las clases 0 y 1 (`EfeTec::cuenta`).
- **Ráfagas contra el escenario**: el disparo acaba al tocarlo (EftHit_CalcResult da 5 en una técnica), y la ráfaga
  levanta la 0xA8 a tiempo (`efectos/volea.rs`).

- **Estallido de Max Power y onda 0x42**: pegaban en cada actualización y el rival temblaba. En la PS2 pegan una vez
  (t14/02, 05 y 06), ahora también aquí.
- **Pruebas nuevas**: `t14.py` (lo anterior y machacar, con BTLB_ANY_FACE) y `t15.py` (Vegeta SSJ contra Frieza; hay
  que repetir en la PS2 las de Vegeta). `comparar.py` acepta `cam` y `port` por prueba.

**Unión**
- De Claude Code: recuperaciones 0xE6 / 0x25 / 0x26 / 0x27, vuelo en el combo, dirección única del desvanecimiento,
  líneas `# kb` de la traza y BTLB_ANY_FACE en `lab.py`.
- De la _53: parada del dash, final de los pasos, caminar 8 / 9 y entrada en la carga de ki. Los dos lados los habían
  arreglado; estos coinciden en t8 y t9.
- De Claude Code también, el radio real del cuerpo contra el escenario con la normal del triángulo tocado: chocar
  contra la pared o el suelo sale como en la PS2 en t2/02, t3/02..07 y t4/07.

**Archivos de otras áreas**: `efectos/tecnicas.rs` (`de_skill`, `cuenta`), `efectos/volea.rs` (resultado 5) y la carga
de las ranuras en `main.rs` (`cargar_tecnicas_lado`, `hoja_efecto`).

## RemakePSPAlpha_53: movimiento, técnicas del oponente y choques (22-12-2026, escrito por Claude; área: combate)

Sigue a la sección de abajo ("_53 en curso"). Todo se midió contra la PS2 con `Scripts/laboratorio_ps2` (96 pruebas, t2..t13); el
resultado de cada una está en `BT3_COMBAT_QA.md`.

**Movimiento** (`combate/batalla.rs`)
- Las acciones deciden su final en la fase de decisión y la animación siguiente entra en la misma actualización que en la
  PS2 (dash y sus paradas, dash dragón, salto, subida y bajada, pasos, caminar cerca y lejos).
- Los pasos giran alrededor del rival; caminar hacia atrás, el rumbo guardado al desvanecerse y al tirar ki blasts, y la
  prueba de alturas del empuje (flags 0x1A / 0xAD) salen de `btl_act_d.c` y `btl_char_move.c`.
- **Tamaño de los cuerpos**: `alturas.bin` (nuevo, `export_psp_alturas.py`) lleva BtlObj + 0xFF4, lo que devuelve
  `BtlCharApi_GetHeight`. Antes se usaba la altura de la malla (Goku Early: 19.3 contra 20.65). La distancia de cerca
  es una sola, sin los 40 de histéresis (`BtlChar_UpdateLockOn` baja el flag antes de medir).

**Técnicas**
- **Rush del oponente con IA**: antes no hacía nada al jugador y la IA lo tenía prohibido. Ahora el jugador es la víctima de
  la secuencia (`Cpu::empezar_secuencia`), con las animaciones y las cámaras del atacante, el daño por golpes y la colocación.
  Medido con `espejo.py` (la prueba t12/04 con los lados cambiados): mismas actualizaciones y mismo daño que la PS2.
- **Colocación de las secuencias** (`combate/lugar.rs`): la tabla se perdía al empezar cada combate (`Batalla::nuevo`) y el
  rumbo salía girado media vuelta (el del port es π − el del juego). Ahora coincide con la PS2 en posición y rumbo.
- El rush ya se mueve en su primera actualización y conecta con `BtlMove_IsBlockedByOpponent` (`BtlHit_CheckRush`).
- **Rayos** (`efectos/tecnicas.rs`, `EfeTec`): `EftHit_CalcResult` los acaba al tocar el escenario, salir de su radio o agotar
  los golpes; el golpe es una cápsula de la boca a la cabeza, cada 3 actualizaciones.
- Daño de los rush repartido por golpes, ángulos de lanzamiento al acabar, y contador de golpes en los choques.

**Golpes y defensa**
- Onda 0x42 (`BtlAct_Action42`): LOCKON dos veces en una reacción, con 5000 de vida o más; cuesta 5000 y aparta al rival.
- Estallido de Max Power (flag 0x4A, registro 0x66). Estos dos no se han medido contra la PS2.
- Ki blasts con varios disparos (0xB2 tira tres, con el daño repartido), Z counter, guardias y golpes cruzados.

**Cambios pequeños en archivos de otras áreas** (solo añaden)
- `camara/camara_juego.rs`: `girar_a` (los guiones de prueba colocan la cámara). `cargar_camtec` se llama también al empezar
  y al acabar el rush del oponente, para usar sus cámaras.
- `interfaz/hud_combo.rs`: `Combo::choque` (golpes de los choques).
- `efectos/tecnicas.rs`: el final de los rayos y la boca del disparo. `animacion/anim.rs`: `evento_disparo`.
- `Scripts/extraccion/exportar_todo.py`: también saca `alturas.bin` y los archivos comunes del combate que se hacían a mano.

**Sin portar o distinto todavía**: ver "Known bugs" en `BT3_COMBAT_QA.md`. Sin probar en la PSP real ni a 30 FPS.

## Claude Code (rama claude-code): combate 1:1 con PCSX2 automatizado (21/22-12-2026, escrito por Claude; área: combate)

Base: r52 (0f8b3be). Cada cambio se midió con el laboratorio (`Scripts/laboratorio_ps2`) contra el juego de PS2. PCSX2 se
maneja ahora sin teclado: una copia portátil con PINE (lectura de memoria, cargar y guardar ranuras) pasa las ocho pruebas
de un guion en ~1 min; la ranura 1 del usuario no se toca. Pruebas nuevas: `t6.py` (objetivo fijado), `t7.py`
(movimientos que faltaban y el agarre del rival), `t8.py` (andar, pasos, subir / bajar, guardia, remates, ki cargado).

- **Laboratorio**: `lab.py` pone BTLB_ANY_FACE (0x100000) en los botones de cara inyectados; sin él el juego no veía
  machacar (las pruebas de machacar de antes no machacaban). Descomprime los .p2s con el zstd de Python 3.14.
- **Objetivo fijado** (btl_char_flag.c:153): R ya no lo quita; cerca vuelve siempre; el golpe recibido lo fija
  (btl_char_coll_b.c:689). Medido: L1 nunca quita el flag 5 en la PS2 (t6).
- **Agarre**: quietos durante el fundido de 0.3 s (0x96 de 27 a 68, 0x98 hasta 75, como la PS2); cola de daño por los
  eventos 0x200000000 y el resto al acabar el lanzamiento (btl_act_f.c:3217, btl_char_member.c:755); el lanzado usa la
  animación del atacante (flag 0x20000000, también el jugador lanzado por la IA) y sale girado por la raíz de 0x97.
- **Contraataque del Sonic Sway**: escala de daño del defensor también con la IA (1380 como la PS2); fuerza de la
  reacción = carga del atacante × parámetro +0x60 del defensor (F18) y el bucle de 0xD4 acaba su vuelta.
- **Paso de desvanecimiento**: el contador empieza en la actualización en que acaba la animación (el combo vuelve a
  empezar como en la PS2) y la dirección ya no se rehace en cada paso: rodea al rival (BtlMove_ApplyOrbit). Lo mismo en
  los pasos 0x1B..0x1D. Órbita pedida también en saltos, subir / bajar, dashes dirigido / dragón y ki blasts del dash.
- **Nuevos**: media vuelta 0x3A, pasos de desvío 0x3E / 0x3F, recuperación en el aire 0xE6 (desde 0xCE, 0xD4, 0xD9 y el
  final de 0xCF..0xD1), recuperación al aterrizar 0x27 y 0x25 / 0x26.
- **Dash**: la parada acaba en la actualización en que llega al final y sigue andando si hay dirección.
- **Combo**: el ascenso hacia el rival pone el vuelo siempre (reposo 0x26 como la PS2) y neutral lo quita a ras de suelo.
- **esfera_real.patch** (radio real del cuerpo contra el escenario) con la normal del triángulo tocado en vez de la del
  empuje: con ella t2/02 choca contra la pared como la PS2.
- **Choque contra la pared saliendo volando** (22-12): t3/02..07 daban suelo 0xDD (anim 0xCE) donde la PS2 da pared
  0xE7 (anim 0xC8). Dos causas, medidas con los flags de la traza de PS2 y la malla de e00: (1) a ras de una ladera
  que sube, el port daba al rival por aterrizado (flag 0xF) aunque el juego solo aterriza si el avance vertical es hacia
  abajo, y la normal del suelo decidía el choque; (2) la normal de la esfera salía del triángulo bajo el punto de
  contacto (2659, n.y 0.77) en vez del último que la empujó (2658, n.y 0.681, pared). Ahora una sonda de 10 cm por el
  rumbo del vuelo y 10 cm hacia abajo da el punto de contacto y la normal es la del triángulo que pasa por él
  (`Rival::colisionar`, sin tocar `colision.rs`; el empuje solo mezclaba dos caras en los bordes). t3/02 choca contra
  la pared y t4/07 contra el suelo (triángulo 2665, n.y 0.83), los dos como la PS2.
- **Andar cerca**: al empezar, anim 8 solo con el stick hacia arriba y si no 9 (btl_act_d.c:587); luego la velocidad
  respecto a la cámara (BtlAct_GetVelDirRelCam). Carga de ki: 0x34 quieto el fundido de 0.15 s (t8/09 igual).
- Traza: los ki blasts del jugador salen como comentarios (`# kb`) en `traza.txt`.
- Comprobado: simulador (ver `BT3_COMBAT_QA.md`), EBOOT compilado, t2..t8 en PPSSPP contra PCSX2. Sin probar en la PSP real.

## RemakePSPAlpha_53 en curso: combate medido contra el juego de PS2 (21-12-2026, escrito por Claude; área: combate)

Base: RemakePSPAlpha_52. Los mismos guiones de entradas en PCSX2 (SLUS-21678) y en el port (PPSSPP), comparados
actualización a actualización con `Scripts/laboratorio_ps2` (nuevo; `LEEME.md` explica cómo). Resultado de cada mecánica,
con lo que falla y lo que no se ha probado, en `BT3_COMBAT_QA.md` (raíz). Las auditorías contra la descompilación, en
`Docs/port/auditoria_combate/`.

- **Actualizaciones de 30 Hz**: el mando, las decisiones, el fin de las animaciones y la prueba de golpe van una vez por
  actualización del juego (dos pasos de 60 Hz), con la fase compartida por los dos luchadores.
- **Cuerpos y empuje**: cada lado usa las partes de su personaje y los dos se separan por la suma de sus radios reales
  (antes 0.9 fijo); el empujón del golpe va aparte de la velocidad; los fundidos salen de la pose guardada.
- **Volúmenes de ataque**: BtlObj + 0xCB8 (`BtlAnim_SetObjRate`) es la escala de sus radios (bobj_a.c:657), no una
  velocidad: `Batalla::escala_volumen`.
- **Ataque desvanecido, golpe del dash, dash circular y sus seguimientos**: btl_act_a.c:1395 / 1007 / 2430 y
  btl_act_e.c:1040, con los contadores de cadena (+0xD68 / +0xD70) y lo que se ve del rival.
- **Reacciones**: rebote, caída 0xD9, derrape 0xD2 / 0xD3 y choques contra suelo o pared (BtlMove_TestContact).
- **Daño por partes** en las animaciones de varios golpes, dirección de los lanzamientos ← / → y registros de último golpe.
- **Tres cambios de la _48** sin sección hasta ahora: X desde lejos y el cabeceo del dash hacia el rival, el techo del
  escenario para el rival, y la velocidad de las animaciones con el golpe del desvanecido por detrás.
- **Asset nuevo**: `comun_vida.bin` (`Scripts/extraccion/export_psp_vida.py`), vida y ki de cada personaje. Falta en
  `exportar_todo.py`; sin el archivo, los valores de antes.
- **Guiones de prueba**: con un `guion.txt` junto al EBOOT (`combate/guion.rs`) el combate se juega solo y deja
  `traza.txt`. Sin él no cambia nada.
- Comprobado: simulador 324/324 y EBOOT compilado. Sin probar en la PSP real ni a 30 FPS.

## RemakePSPAlpha_52 — paquete (18-12-2026, escrito por Claude a petición del usuario; área: entrega)

Base: RemakePSPAlpha_51 más el trabajo posterior documentado en las secciones de abajo: nodos `c[]` de los efectos de
técnica (EftEmitNodes.c; `efectos/emisor.rs`, `tecnicas.rs`, `rush.rs`, `volea.rs`) y cambios en la herramienta
`Logic/herramientas/probar_pcsx2.ps1`.

- Mismo formato que la _51: carpeta `RemakePSPAlpha_52/`, `EBOOT.PBP` y `assets/` solo con los datos de IA y caminos
  (`c<pers>_ia.bin`, `comun_ia.bin`, `e<NN>_nav.bin`). Sin assets nuevos ni regenerados respecto de la _51.
- Comprobado: EBOOT compilado (4 avisos de código sin usar, ya existentes), simulador 323/323 con datos, marco de
  `psp_main_inner` 114 144 B (< 256 KB). Sin probar en la PSP real.

## RemakePSPAlpha_51 — paquete (18-12-2026, escrito por Claude a petición del usuario; área: entrega)

Base: RemakePSPAlpha_50 más el trabajo posterior documentado en las secciones de abajo: 0x2E8 frente al original
(oscurecimiento del escenario y línea de tiempo de rush), trazos (EftStreak, `efectos/partes/trazos.rs`,
`export_psp_trazos.py`) y anillos (tipo de parte 10, `efectos/partes/anillos.rs`), y sin precarga de la
transformación con el terreno a un solo LOD.

- Mismo formato que la _50: carpeta `RemakePSPAlpha_51/`, `EBOOT.PBP` y `assets/` solo con los datos de IA y caminos
  (`c<pers>_ia.bin`, `comun_ia.bin`, `e<NN>_nav.bin`). Los archivos regenerados o nuevos de esta versión
  (`trazos_eft.bin` y los 35 `e<NN>_mapa.bin`) no van en el paquete: `trazos_eft.bin` sale de `BT3Extractor.exe`
  (huella incluida) y los `e<NN>_mapa.bin` de la cadena de scripts del mapa (`exportar_todo.py`).
- Comprobado: EBOOT compilado (4 avisos de código sin usar, ya existentes), simulador 323/323 con datos, marco de
  `psp_main_inner` 114 144 B (< 256 KB). Sin probar en la PSP real.

## Sin precarga de la transformación y terreno con un solo LOD (18-12-2026, escrito por Claude a petición del usuario; área: carga de modelos, escenario)

Precarga quitada (vuelve al estado anterior a «Precarga de la forma siguiente durante la transformación»):
- `datos/precarga.rs` borrado; `main.rs` ya no la pide ni la adopta: el cambio de forma lee modelo y animaciones de
  golpe en el hilo principal, como antes. `bat.tr_listo` queda siempre true (el bucle 0x178 / 0x190 dura una vuelta).
- `modelo.rs` / `anim.rs`: una arena de modelo y un archivo de animaciones por luchador (0 jugador, 1 rival); fuera
  `cargar_precarga`, `adoptar_precarga`, `ARENA_USADA_PRECARGA`, `ANIM_USADA_PRECARGA`, `ruta_boca`, `ruta_sombra`.
  Los cargadores (`modelo.rs`, `anim.rs`, `partner.rs`) abren con `sceIoOpen` directamente.
- Ahorro: −2,2 MB de estáticos (1 MB de arena de modelo + 1,2 MB de animaciones). OSD: Heap …/5360 (era /7584).

Terreno (`Scripts/extraccion/export_psp_mapa.py`): un solo nivel, el LOD 0, que cubre todo el escenario. Teselas de
32 m con los trozos sin simplificar, todas raíces sin hijas (nivel 0, error 0); ya no hay LOD 1 de 128 m ni
simplificación (`presupuesto`, `simplificar_piezas` fuera). El formato no cambia (BT3M v3; cabecera +16 =
raíces, +20 = teselas del LOD 0). Nuevo límite `limites_psp.MAX_TESELAS_MAPA` (= `escenario.rs` MAX_TESELAS, test de paridad).
- Grupos de descarte (no son un LOD): las teselas van en grupos de 512 m y dentro de 128 m (`CULL_LADOS`, por
  defecto 16,4), sin lotes, con la esfera de sus hijas y `prueba` = 1e6: escenario.rs los prueba contra la vista y,
  si se ven, siempre baja a sus hijas (sin cambios en el port). Máximo 16 hijas por nodo (pila de 160). e14 en
  PPSSPP, `Mr` (recorrido): 1423 µs sin grupos, 910 con 128 m, 793 con 256 m, 884 con 256 + 64 m, 685 con 512 + 128 m.
- 35 escenarios: e*_mapa.bin 51,0 → 37,6 MB en total; e14 crece (1,28 → 1,57 MB). Teselas: de 16 (e05) a 4060
  (e14). Copiados a BT3Assets/psp/assets (los anteriores en `BT3 PSP/respaldo_antes_sin_precarga_lod0/assets_mapa`).
- `escenario.rs`: `SIN_LOD1 = false` (no hay nada que quitar y `sin_lod1` lee las tablas en LISTAS, donde las de e14
  no caben: «escenario: cabecera»); `MAX_VIS` 2048 → 4096.
- `BT3Extractor.cs` (ExportarMapa) no se tocó: ya generaba un terreno distinto que no carga (ver «_35 + cámara»).

Probado en PPSSPP (prueba rápida `transformar_rapida`, Goku (Mid) → SSJ), 60 FPS: e14 Glacier (listas 208 KB,
`Mr` 685, `Map` 2030 µs), e02 Namek (listas 131 KB, `Mr` 504, `Map` 1337 µs), e00 Yermo (`Mr` 201, `Map` 776 µs). Sin
probar en la PSP real.

## Nodos c[] de los efectos de técnica (EftEmitNodes.c) (18-12-2026, escrito por Claude a petición del usuario; área: efectos de técnica)

El aura dorada y los círculos blancos de la transformación de la 0x2E8 (Goku (End), ultimate) no se veían. Las partes
nacían en el nodo 0x36, que en la animación 0x162 queda a unos 9 m del cuerpo, detrás de la cámara.

- **Causa.** `EftEmit_UpdateNodes` (eft_i.c:1214) tiene una segunda tabla de huecos, `EftEmitNodes.c[]`. Con
  `param->flags & 8`, cada hueco c[i] se liga a `param->nodes[i]` la primera vez que sale su evento. En las supers ese
  nodo es `EftShot_BuildParam` → super `+0xA8 + k × 3 + ranura`. `EftEmit_Spawn` (eft_i.c:722) coloca las partes con
  `def->flags & 8` en c[slot], no en n[slot]. El port no tenía c[].
- **Prueba en el original.** RAM de PCSX2 (estado guardado a mitad de la 0x162): `EftEmitNodes` del atacante con n[]
  = 0x36 y c[] = nodo 3 (`flagsC` 0x1B), `curSlot` 4. Las posiciones de los nodos y de la cámara coinciden con el port
  (0x36 a 37 detrás de la cámara en el original y a 34 en el port). Las 483 ranuras super de los parámetros tienen la
  flag 8. Ninguna tiene la 4.
- **Cambio.**
  - `emisor::Instancia`: `nodo_c`, `nodo_c_pos` y `ligado_c`, y el método `ligar_c`. `refrescar_nodos` lee c[i], o el
    nodo de c[0] si c[i] no está ligado. `copiar_nodos` e `iniciar` incluyen c[]. El spawn usa c[slot] con
    `FLAGS & 8`.
  - `tecnicas::DefRanura.nodos_c` sale de super +0xA8. Con `flags & 4`, los n[] toman esos nodos y `poner_nodo` no los
    cambia (eft_i.c:1172).
  - `ligar_c` se llama en las tres copias de EftEmit_UpdateNodesReq: `tecnicas::Blast::nodos`, `rush::nodos` y
    `volea::ligar_nodos`.
- **Probado** en PPSSPP con Goku (End), 10 FPS de captura. En la 0x2E8 salen el destello con círculos de la
  transformación, el aura dorada sobre el SSJ y la bola blanca final, como en las capturas del original. La 0x12C y
  la 0x1E4 siguen bien. Simulador 323/323. Sin probar a 30 FPS ni en la PSP real.

## Trazos (EftStreak) y anillos (tipo de parte 10) (18-12-2026, escrito por Claude a petición del usuario; área: efectos de técnica, extracción)

- **Trazos** (las líneas diagonales del final de la 0x2E8): módulo EftStreak (src/battle/eft_t_b.c). EftRushShot_UpdateStageFx
  (eft_k.c:2104) arranca con el bit 0x80 de la víctima el campo de la etapa siguiente (tipo, ángulo y color de la
  técnica: super +0xBA[k][i], +0xD4[k][i], +0x134[i]; la 0x2E8: tipo 3, −25°, color 0) y lo para con el 0x100.
  - Extracción: `Scripts/extraccion/export_psp_trazos.py` (nuevo) escribe `trazos_eft.bin` (19 952 bytes): el archivo
    común 3 con solo las entradas 0x24D (texturas, a BT3T), 0x24E (colores) y 0x24F..0x258 (los 10 EftStreakDef).
    `exportar_todo.py` lo llama; `BT3Extractor.cs`: `ExportarTrazosEft` (nuevo, recompilado), idéntico byte a byte al de
    Python y con su huella añadida a `huellas.txt` (las demás sin cambios).
  - Port: `efectos/partes/trazos.rs` (nuevo: 3 campos, 360 trazos, SpawnAll / Roll / Step / Stop, fin por técnica) y
    `efectos/dibujo/trazos.rs` (EftStreak_Draw en el mundo: el marco de la cámara a la distancia del dueño más media
    altura; vista con y hacia abajo). `efectos/rush.rs` (`trazos_etapa`, `Eventos::lado`), `efectos/tecnicas.rs`
    (`DefRanura::trazos / trazos_ang / trazo_color`, `Ranuras::lado`), `main.rs` (carga, paso a 30 Hz, dibujo tras las
    partes, vaciado al empezar el combate).
  - No portado: los campos sobre la pantalla (space 2 / 3), el fin por corte de cámara (endMode 2), la textura animada
    y los trazos de la clase 2 (eft_j.c).
- **Anillos** (tipo de parte 10, EftPart10: eft_w.c + eft_x.c; las dos vistas de la descompilación nombran distinto
  los mismos campos: se siguen los desplazamientos de eft_x.h): `efectos/partes/anillos.rs` (nuevo: 12 emisores, 150
  anillos, 150 partículas; claves, giro del emisor, anillos entre ringFrom / ringTo, paso, esquinas) y
  `efectos/dibujo/anillos.rs`; `efectos/emisor.rs`: `Partes::anillos` y `spawn10` (EftEmit_SpawnType10, eft_i.c:393). En
  la 0x2E8 las partes 0 y 1 del grupo 10 de c3_r4.bin (fases START / FIRE) forman la cúpula de la Genkidama mientras se
  carga. Diferencias: generador propio; el modo 1 (de cara a la cámara) se orienta hacia el ojo; capa impar aditiva.
- Comprobado: EBOOT compila (marco de `psp_main_inner` 133 104 B), simulador 323/323; PPSSPP solo la 0x2E8 a 10 fps
  (los trazos al final del grito, subiendo hacia la derecha; 90 y luego 150 partículas de anillo vivas en la carga de
  la Genkidama). Los círculos blancos de la transformación del original no salen de estas partes (su fuente sigue sin
  encontrar), ni el aura naranja. Sin probar a 30 FPS ni en la PSP real.

## 0x2E8 frente al original: oscurecimiento y línea de tiempo de rush (18-12-2026, escrito por Claude a petición del usuario; área: efectos de técnica)

Comparación con capturas del juego de la Ultimate 0x2E8 de Goku (End):

- **Escenario oscuro en la secuencia**: EftRushShot enciende el tinte 0 del escenario al conectar (StgTint_Start(0, 0,
  0.2), eft_k.c:2317) y lo apaga en su Term (eft_k.c:2292). `efectos/rush.rs` `Rush::oscurece` (clase 9 enganchada) →
  `Ranuras::oscurece` → `main.rs` lo suma a la petición de graficos/tinte.rs. El color sigue siendo el negro por defecto:
  el azul del original sale de la sección de tinte del escenario (BtlStage_GetList80), que no se exporta.
- **Línea de tiempo de rush**: EftTechEvtTask_Update usa EftTechEvtTask_UpdateRush (eft_k.c:907) cuando
  EftTechEvt_IsRushTech (kind != 0 y sub 5 o el luchador en la secuencia): sin temporizador de fin, los eventos de la
  animación (START, FIRE, 0x10..0x200) salen hasta el END (0x800) o hasta dejar la técnica o, ya conectado, la
  secuencia. El port usaba siempre UpdateNormal. `efectos/linea_tiempo.rs`: `es_rush`, `paso_rush` (flag 8 =
  conectado); `efectos/tecnicas.rs` elige. En la 0x2E8 los eventos 0x10 / 0x20 / 0x40 del atacante llegan en la
  secuencia y piden las partes de las fases 3 / 4 / 5 del paquete.
- Sin portar (siguen distintos del original): los anillos (tipo de parte 10, `EftPart10`, eft_w.c + eft_x.c: los
  círculos blancos de la transformación), los trazos (EftStreak, eft_t_b.c, que EftRushShot_UpdateStageFx arranca con el
  0x200000 de la víctima: las líneas diagonales del final; sus parámetros y texturas son las entradas comunes 0x24F..0x258,
  sin exportar), el aura naranja alrededor del Goku SSJ (las partes de la fase 4 nacen, pero apenas se ven: sin
  averiguar) y la expresión de un fotograma.
- Comprobado: EBOOT compila, simulador 323/323; PPSSPP solo la 0x2E8 (escenario oscuro desde que conecta la Genkidama
  hasta el final de la secuencia).

## RemakePSPAlpha_50 — paquete (17-12-2026, escrito por Claude a petición del usuario; área: entrega)

Base: RemakePSPAlpha_49 más el trabajo posterior documentado en las secciones de abajo: rayo con flag 0x2000 y
partes del modelo al cambiar de animación, clase de efecto 1 (ráfaga, `efectos/volea.rs`), partner de las técnicas
(`graficos/partner.rs`, `export_psp_partner.py`), luchador oculto por su animación y Genkidama de la 0x2E8
(`TEC_BUF` 226 KB) y sombra cel / boca del partner con `bateria_ranura`.

- Mismo formato que la _49: carpeta `RemakePSPAlpha_50/`, `EBOOT.PBP` y `assets/` solo con los datos de IA y caminos
  (`c<pers>_ia.bin`, `comun_ia.bin`, `e<NN>_nav.bin`). Los archivos nuevos de esta versión (`o<id>.bin`,
  `o<id>_sombra.bin`, `o<id>_anim.bin`, `c<id>_n<t>_pmov.bin`, `c3_r4.bin`, `c11_r4.bin`, `c13_r4.bin`) no van en
  el paquete: se generan con `BT3Extractor.exe` (huellas incluidas; las sombras de los objetos solo con la cadena de
  Python, `exportar_todo.py`).
- Comprobado: EBOOT compilado (4 avisos de código sin usar, ya existentes), simulador 323/323 con datos, marco de
  `psp_main_inner` 133 088 B (< 256 KB). Sin probar en la PSP real.

## Sombra cel y boca del partner; batería de una sola habilidad (17-12-2026, escrito por Claude a petición del usuario; área: técnicas, modelo, pruebas)

- **Sombra cel**: el partner se dibujaba con la luz de su dueño (`LUZ[lado]`); los modelos con el flag 0x1000000 de su
  sombra (los SSJ, como el Goku SSJ de la 0x2E8) se sombrean con la luz de la cámara (ObjDraw_SetLight,
  `celshading::luz_camara`) y con la otra la rampa quedaba en la zona sin sombra (pelo pálido, sin sombras).
  `graficos/modelo.rs`: `LUZ_PARTNER`, que usa `sombra_inicio` en el dibujo del partner; `main.rs` la pone antes de
  dibujarlo: la de la cámara si su sombra lo pide, si no la del dueño (en el juego, hacia su propia pelvis; está en la
  posición del dueño).
- **Boca y ojos**: el partner tiene su cara, la 2 de `animacion/cara.rs` (`CARAS` pasa a 3; `Cara::soltar_boca`). La
  pone `Partner::cargar` (`poner_cara(2)`) y la usa el dibujo (`dibujar_huesos`: malla de la boca y textura de la cara)
  y `anim::huesos_modelo` (giro de la mandíbula, nodo 0x31, nuevo argumento `mandibula`). En el paso de 30 Hz
  (`main.rs`, con los eventos que `Partner::paso` junta y `tomar_eventos` entrega): BtlPartner_PlayAnim suelta la boca
  fija (btl_char_fx_c.c:757), sus eventos 56..60 (BtlFxObj_HandleSubStateEvents, que BtlPartner_Update llama,
  btl_char_fx_c.c:720) y las frases de la técnica del dueño en sus eventos 0x8000 / 0x8000000000 (BtlPartner_HandleEvents:
  líneas 0x57 / 0x59 / 0x5B (+1) por la clase 2..4) con su pista de labios; en la 0x2E8 la del dueño
  (BtlPartner_LinkToOwner copia las tablas de labios). No portado: el sonido de esas frases y las líneas 0x5F..0x62 de
  los flags 0x130 / 0x131.
- **Pruebas**: `bateria_ranura = N` (interfaz/pruebas.rs, `Bateria::solo`; interfaz/menu.rs) y `-Ranura N` en
  `herramientas/test_habilidades.ps1`: solo esa habilidad en cada forma. Prueba del simulador en
  `recorre_ranuras_formas_y_personajes`.
- Comprobado: EBOOT compila (marco de `psp_main_inner` 133 088 B), simulador 323/323; PPSSPP solo con la 0x2E8 de Goku
  (End) base (`-Desde 14 -Hasta 14 -SoloBase -Ranura 4`): el Goku SSJ del partner con su sombra cel (pelo dorado, zonas
  en sombra) y la boca abriéndose al gritar. Sin probar a 30 FPS ni en la PSP real.

## Luchador oculto por su animación y la Genkidama de la 0x2E8 (17-12-2026, escrito por Claude a petición del usuario; área: técnicas, modelo, extracción)

Dos errores de la Ultimate 0x2E8 de Goku (End) (y de otras técnicas de secuencia):

- **Ocultar al luchador**: el Goku base se veía superpuesto al Goku SSJ del partner y en la 0x27F de Goten SSJ3 (frame
  41) se veía al rival. Los eventos 0x2000000 / 0x4000000 de la animación del luchador ponen / quitan su flag 0x30
  (BtlFx_HandleFlag30Events, btl_char_fx_c.c:186, flag retenido) y cada animación nueva lo limpia (BtlAnim_Play,
  btl_char_status_anim.c:123, BTL_ANIM_FLAG_30); con él BtlChars_UpdateObjFlag2 (btl_char_mgr.c:639) apaga el bit 2
  (`BTL_OBJ_FLAG_VISIBLE`) del objeto. Lo lleva cada luchador con los eventos de su animación, también la de víctima
  que sale del archivo del atacante. `main.rs`: `flag_oculto` y `oculto_anim` (a cero en cada combate) →
  `modelo::OCULTO`. `graficos/modelo.rs`: `OCULTO[lado]` calcula la pose (los efectos siguen leyendo sus nodos) y no
  dibuja modelo ni sombra; sin silueta (`CERCA`). El partner ya lo hacía (graficos/partner.rs). No portado: el flag
  0x12A (solo un luchador visible, la carga de las súper y el cambio de personaje) ni la excepción de BtlAnim_PlayKeep
  (que no limpia el flag; el port lo limpia en cualquier animación nueva).
- **Genkidama**: la 0x2E8 tiene efecto de clase 9 (EftRushShot, ya portado en efectos/rush.rs), pero su paquete
  `c3_r4.bin` (230 432 bytes) no cabía en `TEC_BUF` (208 KB) y no se exportaba (Docs/port/INFORME_EXPORTACION.md);
  igual `c11_r4.bin` (229 696) y `c13_r4.bin` (224 144), los únicos del plantel por encima. `TEC_LARGO` (main.rs),
  `TEC_BUF` (`limites_psp.py`, `BT3Extractor.cs`; recompilado) pasan a 226 KB (+108 KB de RAM fija: 6 búferes). Los tres
  paquetes salen idénticos de Python y de BT3Extractor; sus huellas se añaden a `huellas.txt` (las demás sin cambios).
  `combate/batalla.rs`: `EfeTec::proyectil` (ranuras con efecto de clase 9 cargado, `Ranuras::hay_proyectil`) quita el
  cilindro sustituto, que el efecto ya dibuja el proyectil (la clase 2 no: sus disparos sueltos no se portan). Sigue sin
  portar el modelo de la clase 9 (`mgr->modelPack`).
- Comprobado: EBOOT compila (marco de `psp_main_inner` 133 072 B), simulador 323/323, test de límites; PPSSPP con
  `test_habilidades.ps1`: Goku (End) base (0x2E8: la Genkidama se forma, vuela y golpea; el Goku base no se ve con el
  SSJ y los dos reaparecen al final; 0x1E4: el rival se oculta y reaparece) y Goten (0x27F de SSJ3: sin el rival en el
  frame 41). Sin probar a 30 FPS ni en la PSP real.

## El partner de las técnicas: dragón de la 0x2BC y unas 30 técnicas más (17-12-2026, escrito por Claude a petición del usuario; área: técnicas, modelo, extracción)

El modelo que una técnica de rush trae a su secuencia (el dragón de la Ultimate 0x2BC de Goku SSJ3, el Goku SSJ de la
0x2B1 de Gohan SSJ...) no es un efecto: es el **partner** del luchador. BtlSuperData +0x208 `throwChara` / +0x20E
`throwCharaAlt` (BtlSuper_GetThrowChara / GetThrowCostume, btl_tech_b.c:1282); BtlAct_SuperRushSequenceHandler
(btl_act_f.c:2173) lo pide al entrar (BtlChange_RequestObject -> BtlLoad_StepObject, battle_load.c:360: id >= 0x100 el
archivo 0xC1C + id, si no el personaje 0x590 + id × 10 + traje), espera su carga en el paso +0x220 (thr.unk18) y desde
el siguiente reproduce la animación del modelo `paso − unk18 − 1` (BtlPartner_PlayAnim / StepAnim, btl_char_fx_c.c;
mdl->modelAnims = entradas 0x1D..0x24 sin comprimir, BtlObj_BindTables bobj_a.c:2313), en la posición y el giro del
objeto del luchador; lo suelta al acabar (BtlPartner_Release).

- **Extracción**: `Scripts/extraccion/export_psp_partner.py` (nuevo) lee los `c<N>_param.bin` y escribe `o<id>.bin` +
  `o<id>_sombra.bin` + `o<id>_anim.bin` (objetos, 18 en el plantel) y `c<id>_n<t>_pmov.bin` (personajes; formato "BT3P":
  las 8 animaciones del modelo). `export_psp_model.py` y `export_psp_sombra.py`: opción `--archivo <id>` (sin ella la
  salida no cambia). `exportar_todo.py` lo llama tras el plantel. `limites_psp.py`: `ARENA_PARTNER` (y su test).
  `BT3Extractor.cs`: `ExportarModelo(..., archivo)`, `ExportarPartnerAnims`, `ReferenciasPartner` y el bucle "Partners
  de técnicas" (sin sombras, como el resto del extractor); 90 archivos nuevos idénticos byte a byte a los de Python,
  añadidos a `huellas.txt` (los demás sin cambios; siguen distintos solo comun_eft.bin y tr_eft.bin, como antes).
- **Port**: `graficos/partner.rs` (nuevo): `resolver` (id y traje), `Partner::cargar` (síncrona; el juego también
  espera), `paso` (PlayAnim: oculto si la animación no existe o mide 0, partes 2 y 3 apagadas; eventos 0x2000000 /
  0x4000000 ocultar / mostrar y partes) y `dibujar`. `graficos/modelo.rs`: arena propia de 1,25 MB (`ARENA_PARTNER`,
  `cargar_partner`, rutas con `con_sufijo`), `Cargado::dibujar_partner` (dibujo de una pose ya calculada, con la luz y
  el contorno del dueño, sin sombra en el suelo, silueta, tinte ni cara). `animacion/anim.rs`: `huesos_modelo` (raíz
  entera, sin fundidos) y `atributos_bytes`. `combate/batalla.rs`: `Tec::partner`; la secuencia pide el partner, espera
  en el paso unk18 a `partner_cargado`, lleva la animación y el fotograma y lo suelta al acabar. `main.rs`: carga
  (tras esperar al GE y a la precarga), paso y dibujo tras el luchador, antes del contorno; jugador y rival.
- No portado: la variante dañada del personaje (archivo +4), los golpes / sonidos / voces de sus eventos, las cadenas
  (pelo, bigotes del dragón), la cara del partner y su sombra en el suelo; la fusión (que también usa el partner).
- Memoria: +1,25 MB de arena del modelo + 64 KB de animaciones. Comprobado: EBOOT compila (marco de `psp_main_inner`
  133 040 B), simulador 323/323, test de límites; PPSSPP con `test_habilidades.ps1`: 0x2BC de Goku SSJ3 (el dragón
  aparece, anima y se va) y 0x2B1 de Gohan SSJ (entra Goku SSJ). Sin probar a 30 FPS ni en la PSP real (CPU y carga
  desde el Memory Stick sin medir).

## Clase de efecto 1: la ráfaga de disparos (17-12-2026, escrito por Claude a petición del usuario; área: efectos de técnica, combate)

Las 61 técnicas con efecto de clase 1 (Vegeta 0x180, Gohan 0x17F / 0x15D / 0x15A / 0x184, Kid Gohan 0x17F…) salían
como el cilindro azul sustituto: el port solo tenía las clases 0, 2 y 9.

- `efectos/volea.rs` (nuevo): EftVolley (eft_h.c:462-900), EftBlastObj (eft_o_b.c) y EftVolleyAim_Spread / Steer
  (eft_det_a.c:262-651). La ráfaga apunta en el START, dispara en cada evento cuya fase tiene emisores (cabecera +0x27):
  en el FIRE `rafaga` proyectiles (super +0x96) abiertos en abanico (tipo de apuntado, cabecera +0x06) que persiguen el
  nodo 0x11 del rival a `giro` por paso; en las otras fases uno quieto y sin golpe. Cada proyectil deja un registro de
  golpe por paso (radio = escala × anchura de estela) y mueve sus emisores (fase y nodo de su evento o el 5); la ráfaga
  mueve los suyos (no los diferidos, EftEmit_IsPartDeferred). Al morir la ráfaga, flag 0xA8. Reservas: 2 ráfagas y 30
  proyectiles por luchador (en `Ranuras::rafagas`).
- `efectos/tecnicas.rs`: `DefRanura::rafaga`; la clase 1 arranca su ráfaga, avanza en `paso`, se vacía con lo demás;
  `hay()` incluye la clase 1 (la carga y el bucle de disparo siguen 0xA7 / 0xA8) y `hay_rafaga()`; `paso_con_batalla`
  pasa los registros a `EfeTec::vol_reg` y devuelve `vol_res` con `resultado_disparo`. `rampa` pasa a pub(crate).
- `efectos/emisor.rs`: `Instancia::crear_partes_si` (emisores filtrados), `copiar_nodos`, `nodo_hueco`.
- `combate/batalla.rs`: `EfeTec::{rafaga, vol_reg, vol_res}` y `RegVol`. Con ranura de clase 1 la técnica no dispara su
  proyectil (`disparo_rafaga`, guarda el daño de un golpe); `proyectiles_rafaga` prueba cada registro contra el
  escenario y el muñeco: golpe = un ImpactoTec (el fuerte con EFT_HIT_FLAG_LAST), un golpe por paso como máximo.
- `main.rs`: módulo `volea` y altitud del luchador para el abanico (BtlCharApi_GetAltitude). El simulador incluye el módulo.
- No portado: modelos de los proyectiles (flag 0x20000; 0x26E / 0x26F quedan quietas), EftBlastObj_SetSel,
  movimiento del rival en la persecución, BtlCharApi_ObjQuery24D610 (el último disparo es el que completa `disparos`);
  sin rival fijado el disparo va recto. Los guiones de apuntado de los tipos 7 / 8 son ceros en el volcado de datos.
- Comprobado: EBOOT compila (marco de `psp_main_inner` 132 816 B), simulador 323/323, PPSSPP con `test_habilidades.ps1`:
  Vegeta 0x180 (5 golpes, 2500) y Teen Gohan 0x17F (9 golpes, 4630), disparos desde las manos con sus emisores.
  Sin probar a 30 FPS ni en la PSP real (coste de CPU sin medir).

## Origen del rayo con flag 0x2000 y partes del modelo al cambiar de animación (17-12-2026, escrito por Claude a petición del usuario; área: efectos de técnica, modelo)

- **Rayo desde los pies** (Vegeta 0x134, Baby Vegeta 0x135 y toda técnica con la flag 0x2000 en `BtlSuperData`
  +0x00): el nodo de cada hueco se elegía solo con `BtlObjAnim_MaskToNode` del evento; sin argumento daba el nodo 0
  (los pies). Ahora `Ranuras::nodo_evento` (`efectos/tecnicas.rs`) sigue EftEmit_UpdateNodesReq (eft_i.c:1194) y
  EftShot_GetAttrKind (eft_g.c:1529): dos de los bits 0x10000 / 0x20000 / 0x40000 → primer nodo del par de
  EftShot_GetAttrPair (0x2D, o 0x36); flag 0x2000 de la definición → 0x36; si no, MaskToNode. `main.rs` le pasa el
  argumento sin convertir (`anim::evento_arg`) en el jugador y en la CPU. No portado: el segundo nodo del par.
- **Partes que no vuelven a ocultarse** (pie de Kid Buu en 0x1C5, armas): BtlAnim_Play / BtlAnim_SubToMain
  (btl_char_status_anim.c:114 / 162) apagan las partes 2 y 3 (`obj->flags &= ~0x20 / ~0x40`) en cada animación
  nueva; el port solo aplicaba los eventos. `main.rs`: al cambiar el id de la animación se apagan PARTE2 | PARTE3
  antes de sus eventos (BtlAnim_PlayKeep no las apaga; el port no lo distingue).
- Comprobado: EBOOT compila, simulador 323/323, PPSSPP con `test_habilidades.ps1` (Vegeta (Scouter) 0x134: el rayo
  sale de las manos; Kid Buu 0x1C5: el pie se ve en el ataque y desaparece al acabar). Sin probar en la PSP real.

## RemakePSPAlpha_49 — paquete (17-12-2026, escrito por Claude a petición del usuario; área: entrega)

Base: RemakePSPAlpha_48 fusionada sobre la versión del usuario (la _47; la _48 descendía de ella sin conflictos: se
copiaron sus archivos tal cual, sin tocar zonas protegidas). Encima, el trabajo posterior a la fusión documentado en
las secciones de abajo: pruebas rápidas (`pruebas.txt` / `auto.txt`), habilidades de ki desde `pruebas.txt` sin
Ready / Fight, carteles ocultos y señal de fin (`fin_prueba.txt`) y `test_habilidades.ps1`.

- Contenido del paquete igual que el de la _48: carpeta `RemakePSPAlpha_49/` (sin `BT3Assets/`, `UPDATE */`, zips,
  `target/`, `.superpowers/`, `Errores actuales/` ni `BT3Extractor.exe`), `EBOOT.PBP` y `assets/` solo con los datos
  de IA y caminos (`c<pers>_ia.bin`, `comun_ia.bin`, `e<NN>_nav.bin`).
- Comprobado: EBOOT compilado (4 avisos de código sin usar, ya existentes), simulador 323/323 con datos, marco de
  `psp_main_inner` 127 008 B (< 256 KB). Sin probar en la PSP real.

## Pruebas rápidas: entrar a un combate configurado sin menús (17-12-2026, escrito por Claude a petición del usuario; área: interfaz, herramientas)

Herramienta de depuración del port (no existe en el juego original, no sale de la descompilación). Configuraciones de
combate guardadas en `pruebas.txt` junto al EBOOT; formato y claves en `Docs/port/pruebas_ejemplo.txt`.

- `interfaz/pruebas.rs` (nuevo): lee `pruebas.txt` (hasta 16 secciones `[nombre]`; p1/p2, forma, traje, dañado, modo
  pasivo/guardia/agresivo, dificultad, mapa, cielo, debug, auto) y `auto.txt`. Personajes, formas, mapas, cielos y
  dificultad por número o por nombre (exacto o parte, sin mayúsculas). Lista y búfer del archivo (8 KB) en `static`.
- `menu.rs`: Test de batalla > Pruebas rapidas (lista, "Recargar pruebas.txt"); `lanzar_prueba` aplica la prueba
  como lo harían los menús y deja el modo en `App::prueba_pendiente`; `recargar_pruebas` anota en registro.txt las
  líneas que no entiende. Si un nombre o número no existe, no lanza nada y lo dice en el aviso y en el registro.
- `main.rs`: al arrancar, la prueba de `auto.txt` o la primera con `auto = si` se lanza sola. En el bucle de 60 Hz el
  modo pendiente pasa a `app.modo` cuando ya no hay recargas de P1 / P2 y el mapa y el cielo elegidos están cargados
  (así el combate empieza con los modelos, parámetros y lugar de inicio correctos). SELECT en los menús repite la
  última prueba (o la automática, o la primera).
- `Logic/herramientas/probar_ppsspp.ps1 -Prueba <nombre>`: escribe `BT3Assets/psp/auto.txt`, lanza y lo borra al
  cerrar. Las `-Teclas` empiezan ya dentro del combate.
- Simulador: 4 pruebas nuevas del lector (`pruebas_rapidas::*`): 313/313.

Sin coste por cuadro (solo una comprobación del modo pendiente). Marco de `psp_main_inner` sin cambio (126 736 B).
Probado en PPSSPP: `-Prueba espejo_agresivo` (Yermo, IA agresiva) entra sola al combate; menú Pruebas rapidas >
`saco_guardia` (llanura, rival en guardia); START y SELECT la repite. Sin probar en la PSP real. En PPSSPP el primer
arranque puede tardar más de 14 s (con `-Segundos 14` la captura salió negra; con 20, bien).

### Habilidades de ki desde pruebas.txt, sin Ready / Fight (17-12-2026, a petición del usuario)

- Claves nuevas (`interfaz/pruebas.rs`, `Combate` / `Recursos` / `Tecnica`; detalle en `pruebas_ejemplo.txt`):
  `ready = no` (empieza con `demo_t = 24 + 60`: sin la espera ni el "Ready" / "Fight!"), `p1_ki` / `p2_ki`,
  `p1_blast` / `p2_blast` (max o número), `p1_max_power`, `p1_infinito` (ki y barras al máximo cada paso),
  `p1_tecnica` (blast1_1, blast1_2, blast2_1, blast2_2, ultimate, kiblast, transformar). Las del P2 solo en agresivo
  (`cpu.b`).
- La técnica automática no llama a la batalla por dentro: `pruebas::entrada_tecnica` da la `Entrada` del mando paso a
  paso (L; L + [↑ / ↓] + △ u ○; △ solo; SELECT) en cuanto `bat.pelea`, así pasa por las mismas comprobaciones y costes
  que el jugador (BtlAct_CheckTechniqueInput / CheckSkillInput).
- `p1_tecnica = ultimate` empieza en Max Power salvo `p1_max_power = no` (la Ultimate lo pide: "la Ultimate necesita
  Max Power"). `App::combate` guarda lo de la prueba; los tests del menú Test de batalla vuelven a `Combate::NORMAL`.
- `batalla.rs`: `KI_MAX` pasa a `pub` (nada más). `main.rs`: el motivo de `Evento::TecnicaNo` también va a registro.txt.
- Simulador: 5 pruebas nuevas (`pruebas_rapidas_combate::*`: claves, recursos, ranuras 2..4 lanzadas de verdad con
  gasto de ki, habilidades 0 / 1 pedidas, ki blast): 318/318. Marco de `psp_main_inner` 126 816 B (+80).
- Probado en PPSSPP: `ultimate_directa` (la Ultimate sale sola: rival 50000 → 37270, Max Power consumido; con el ki
  inicial de 40000 no salía) y `blast2_infinito` (Blast 2 contra la guardia, ki 100000 y Blast 6/6 se mantienen). Sin
  probar: habilidades Blast 1, kiblast y transformar en PPSSPP (sí en el simulador las dos primeras), PSP real.

### Carteles ocultos y señal de fin de los ataques (17-12-2026, a petición del usuario)

- Carteles "Ready" / "Fight!" (HudNotice_Show 0 / 1): en los combates lanzados desde pruebas.txt no salen
  (`inicio_avisos = -1` al empezar); `carteles = si` los muestra. `Combate::prueba` distingue esos combates de los del
  menú Test de batalla, que no cambian.
- Señal de fin (`pruebas::Fin`, solo en combates de una prueba y tras el "Fight!"): la arma la técnica automática o
  una acción no libre del P1 (no la burla por espera, 0x43); cuando el P1 está libre sin proyectiles y el rival quieto,
  en guardia o derribado durante `PASOS_CALMA` (60 pasos = 1 s), escribe `fin_prueba.txt` ("fin N"; `registro::archivo`),
  lo anota en registro.txt (también qué acción armó la señal) y lo avisa en pantalla. Se borra al empezar cada combate.
- `probar_ppsspp.ps1 -Prueba`: borra la señal anterior, tras las `-Teclas` espera `fin_prueba.txt` como mucho
  `-Maximo` s (90; 0 = no esperar) y entonces captura y cierra PPSSPP; sin `-Teclas` no espera `-Segundos`.
- Simulador: 2 pruebas nuevas (`pruebas_rapidas_fin::*`): 320/320. Marco de `psp_main_inner` +32 B.
- Probado en PPSSPP: `ultimate_directa` (el script acaba solo a los ~21 s con "fin 1"), `saco_guardia` sin pulsar
  nada (sin señal hasta el máximo; antes de excluir la burla la daba por error) y con `-Teclas "a a a a"` (combo,
  señal tras él). Sin probar en la PSP real.

### Test de habilidades: todas las habilidades de cada personaje con capturas (17-12-2026, a petición del usuario)

- `Logic/herramientas/test_habilidades.ps1` (nuevo): escribe `auto.txt` con una prueba `bateria = si` (no toca
  pruebas.txt), lanza PPSSPP y, mientras dura cada habilidad, captura el área de juego a `-Fps` (5) imágenes por
  segundo en `<Escritorio>\Test de Habilidades\<Personaje[ - Forma]>\<habilidad> (<id>)\frame_NNNN.jpg`, con
  `tipo.txt` (rayo, rayo cargable, rush, agarre, habilidad normal...) y `resultado.txt`; `registro_test.txt` en la
  raíz. Si el juego deja de dar señales `-SinRespuesta` s (90), cierra PPSSPP y sigue por el personaje siguiente.
  Opciones: `-Desde`, `-Hasta`, `-SoloBase`, `-Fps`, `-Destino`, `-Rival`, `-Mapa`, `-Calidad`, `-Png`.
- `pruebas.rs`: claves `bateria`, `bateria_hasta`, `bateria_formas`; `Bateria::avanzar` (ranura 0..4 → forma →
  personaje), `tipo_tecnica` (BtlSuper_GetType) y `tipo_habilidad` (BtlSkill_GetSequence), `hex`; `Lista::anadir` y
  secciones propias en `auto.txt`. `menu.rs`: `bateria_siguiente` (combate nuevo con la ranura siguiente; solo recarga
  el P1 si cambia de forma o personaje). `main.rs`: cada habilidad acaba con la señal de fin o a los 20 s
  (`PASOS_TOPE_BATERIA`); `estado_prueba.txt` recibe una línea por evento (`registro::anadir_a`: al ir encadenados,
  sobrescribir perdía el "fin" entre dos lecturas del script); al aplicar una prueba pendiente el combate siempre
  empieza de nuevo (`en_batalla_antes = false`).
- Simulador: 3 pruebas nuevas (`pruebas_rapidas_bateria::*`): 323/323. Marco de `psp_main_inner` 126 912 B.
- Ejecutado: `test_habilidades.ps1 -Desde 0 -Hasta 1` (Goku (Early) y Kid Gohan): 10 habilidades, 360 capturas
  (20 MB), todas "ok", 1,3 min. El plantel entero (156 formas) tardaría ~1,5-2 h y ocuparía ~1,5 GB. Las capturas no
  se revisaron (pedido del usuario).

## Precarga de la forma siguiente durante la transformación (17-12-2026, escrito por Claude a petición del usuario; área: combate, carga de modelos)

En el juego, BtlAct_TransformA / TransformB (btl_act_h_b.c) piden la forma nueva al empezar y se quedan en el bucle
0x178 / 0x190 hasta que BtlChange_IsLoadedFor dice que está en memoria. El port lo leía todo de golpe al final del
bucle, en el hilo principal, y el cuadro se paraba. Ahora:

- `datos/precarga.rs` (nuevo): en cuanto empieza 0xEC / 0xED (`bat.accion == Transformacion`, destino
  `bat.tr_forma`), un hilo de prioridad 0x30 (más baja que el principal, 0x20) lee el modelo con su sombra y su boca y
  el archivo de animaciones de la forma destino. Los hilos creados no tienen directorio actual (NOCWD, como el
  mezclador): el principal abre los archivos y el hilo lee de esos descriptores (`precarga::abrir`).
- `modelo.rs` / `anim.rs`: el jugador tiene dos arenas de modelo y dos de animaciones (0 y 2) que se turnan
  (`cargar_precarga`, `adoptar_precarga`); la caché de movimientos solo se vacía en el hilo principal.
- `batalla.rs`: `tr_listo` (BtlChange_IsLoadedFor): el bucle dura una vuelta y, si la precarga no terminó, lo que
  tarde.
- `main.rs`: el cambio de forma adopta lo precargado (`precarga::tomar`); sin precarga (menú) se carga como antes.
  `recargar_p2` espera al hilo (el cargador de modelos no puede correr en los dos hilos a la vez).
  `desactivar_excepciones_fpu` usa registros fijos ($t0, $t1): al usarla también en el hilo el compilador eligió $at.

Siguen en el hilo principal al cambiar de forma: parámetros, plazos (`calcular_plazos`, usa el búfer 2), carga,
técnicas y ki blasts (~650 KB: sus búferes los usan los efectos vivos), cámaras de técnica, cuerpo y cara del HUD.

Coste: +2,2 MB de estáticos (1 MB de arena de modelo + 1,2 MB de animaciones): RAM usada en el menú 16,6 → 18,9 MB.
Marco de `psp_main_inner` ~104 → ~123 KB. Probado en PPSSPP: Goku (Mid) → SSJ en modo pasivo, "precargado: si" en el
registro. Sin probar: PSP real (tiempos de la tarjeta, RAM libre en el peor mapa) y una segunda transformación seguida
(la arena alterna otra vez).

## Agarre de la IA, efectos del rival y menú Personaje P1/P2 (17-12-2026, escrito por Claude a petición del usuario; área: combate, efectos, interfaz)

**Agarre IA → jugador.** Causa: `Cpu::preparar` (`combate/cpu.rs`) ponía siempre `b.rival_agarrado = false` y
`b.rival_pelvis = None`, así la batalla de la CPU nunca pasaba de 0x94/0x95 al lanzamiento 0x96. Ahora toma
`reaccionando && jug.accion == RAccion::Agarrado` y la pelvis del jugador (`cpu.pelvis_jug`, puesta por `main.rs`
tras dibujar). El jugador agarrado se coloca con `rival::pose_agarre` (misma regla que el agarre jugador → IA: pies
0xB/0xF en las manos 0x1F/0x2D del que agarra, cuerpo a lo largo de los brazos desde la pelvis 3), con los nodos
del rival que `main.rs` deja en `cpu.nodos_agarre`. La CPU usa ahora su propia altura (`cpu.altura`) y no la del
jugador; `intercambio` usa los parámetros de cada atacante.

**Efectos del rival.** El rival tiene sus propios búferes estáticos (`CARGA_BUF_R`, `RANURAS_R`, `TEC_BUF_R`,
`KIBLASTS_R`, `KB_BUF_R`, `PARAM_BUF_R`, `PARAMS_RIV`; conjuntos 30, 31.., 40..), aura, carga, técnicas y ki blasts
con la misma ruta que el jugador (`paso_con_batalla`, vuelta por `efe_sal_r`), solo en el modo agresivo. Las
técnicas y la aura se cargan de su personaje. Los efectos de transformación, ráfaga y desenfoque del rival aún no.
Unos 800 KB más de estáticos.

**Menú.** "Personaje" abre: Cambiar personaje (Player 1 / Player 2), Opciones P1, Opciones P2 (Estado, Animación,
Transformación, Personalización, Color, Volver al menu), Dificultad COM (5 niveles de `ia::NIVELES_CPU`, por defecto
Muy difícil = nivel 29 como antes) y Volver a menu. P2 es independiente de P1 (`menu::Jugador2`, `recargar_p2`); el
rival ya no copia al jugador.

**Visor P1 / P2.** Dos instancias: P1 (`cargado`, búfer `mov`) y P2 (`cargado_riv`, búfer 2 `rmov`). El P2 solo se
ve dentro de sus menús (`menu::visor_p2`: su lista de personajes y Opciones P2 con sus submenús); en los demás, el
P1. Cada lado guarda su animación (`app.anim_otro`) y su fotograma (`fotograma_otro`) y la reabre al volver a verse.
Arreglo: al elegir otro personaje P2, `rmov` quedaba vacío y el modelo salía en la pose de enlace (deformado); ahora
se reabre su animación del archivo nuevo. La barra inferior muestra los datos del lado visible ("P2 ...").

Probado: compila (`build.sh`), marco de `psp_main_inner` ~104 KB, PPSSPP: menú, visor P2 y batalla agresiva con ki
blast del rival. Sin probar: agarre de la IA en partida, tiempo de CPU y RAM libre en PSP real.

## Fusión de RemakePSPAlpha_46 con la versión del usuario (17-12-2026, escrito por Claude a petición del usuario; área: combate, gráficos, efectos)

Carpeta de prueba `RemakePSPAlpha_fusion46_prueba`. Base de la fusión: `RemakePSPAlpha_5` (UPDATE 4), de la que salen las
dos ramas. Se parte de la versión del usuario y se añade lo de `_46` (sus secciones están más abajo, sin cambiar).

- **Chispas de los golpes**: una sola vía, la de `_46` (`combate/chispa.rs`, BtlChar_SpawnHitFx; cola `CHISPAS`). Se
  quita la de la versión del usuario (`CombateFx::golpe`, `tinte_cuerpo::chispa`, `CHISPA_GUARDIA`,
  `anim::mascara_golpe`), que sacaba otra chispa del mismo golpe. Siguen las chispas de los eventos de la animación
  (`CombateFx::evento`), las líneas y el polvo.
- **Color del cuerpo**: una sola vía, el tinte de las paletas del usuario (`modelo::TINTE`, `efectos/tinte_cuerpo.rs`).
  El destello se calcula con la máquina de `_46` (`graficos/destello.rs`, BtlObjFlash): amarillo al recibir un golpe
  (0x1D) y blanco con la carga completa (0x1E, `CombateFx::brillo`). `Destello::suma` da ahora (R, G, B) para la paleta.
  Se quita `modelo::SUMA` y su segunda pasada, y los `destellos` / `destello_acum` de `main.rs`. Orden: primero el rojo
  del Kaioken y después la suma del destello.
- **Antes**: el destello amarillo del usuario duraba 0,2 s con alfa fijo 32/128 y solo tocaba rojo y verde. Ahora dura
  6 pasos de 30 Hz con el fundido de BtlObjFlash.
- **Se mantienen de la versión del usuario**: la sombra pegada al suelo (`sombra_suelo` con `borrar_marcas`), `INCLINA`,
  el pelo vivo (`montar_vivo`), `atributos_alto` con su filtro de límites. **Se añaden de `_46`**: la IA, la esquiva y la
  armadura, el arma y las partes (`PARTES`, `lote_visible`, también en la sombra del suelo), la pose congelada y
  `con_clase`.
- `combate/batalla.rs`: los campos `lanz_a` y `chispa` de `AtkRec` estaban dos veces tras la fusión. Queda uno de cada
  (`chispa: u8`, el tipo de `_46`). `cpu.empezar` lleva los cuatro argumentos de `_46` también al cambiar de mapa.
- **Extractor**: `BT3Extractor.cs` y `huellas.txt` son la unión de los dos lados. `BT3Extractor.exe` está recompilado.
  Assets nuevos de `_46` instalados solo en la carpeta de prueba: `c<N>_ia.bin`, `comun_ia.bin`, `clases_modelo.bin`.
- **Comprobado**: el EBOOT compila. Simulador con los datos de la IA: 287 de 289 pruebas. Fallan
  `la_transformacion_gasta_sus_barras` y `el_golpe_del_jugador_pasa_el_rival_a_sus_reacciones`, con los mismos valores
  que en `_46` sin fusionar; la segunda también falla en la versión del usuario sin fusionar. En PPSSPP, a 60 FPS: menú,
  oponente en guardia, pasivo y agresivo; chispas de golpe y de guardia, polvo y sombra en el suelo.
- **Sin comprobar**: 30 FPS, el Kaioken con destello y el coste de CPU frente a la versión anterior.
- **Aplicada al proyecto** el 17-12-2026, tras probarla el usuario en la PSP real ("funciona bien"). Respaldo previo:
  `BT3 PSP/respaldo_RemakePSPAlpha_antes_fusion46.zip` (código, documentos, scripts y EBOOT).

## Agua, lava y texturas en movimiento; fondo del templo de Kami (16-12-2026, escrito por Claude a petición del usuario; área: escenario)

- **Agua, lava y cascadas** (`graficos/superficies.rs`, `Scripts/extraccion/export_psp_superficies.py`; gEftSurf,
  eft_c.c): 16 escenarios. La textura se desplaza a 30 Hz. El agua de Planet Namek, Islands, Kame House y Glacier lleva 30
  cuadros de oleaje con la luz y un brillo que depende de la cámara. Archivos nuevos: `e<NN>_sup.bin`, `e<NN>_sup_tex.bin`.
- **Texturas que cambian de cuadro** (`escenario::animada`, `export_psp_mapa.animaciones`; StgMTexAnim,
  BtlStage_UpdateTimers): el público del torneo (4 y 27) y un material de la Habitación del Tiempo (8), 7,5 cuadros por
  segundo. Archivo nuevo: `e<NN>_anim.bin`; los cuadros van al final de `e<NN>_mapa_tex2.bin`.
- **Fondo del templo de Kami (5) y de la Habitación del Tiempo (8)**: no tenían cielo porque `export_psp_cielo.py` se
  detenía con dos texturas de nubes. Ahora las admite, y la segunda mitad de una textura de 1024 lleva su propia paleta.
- **Carga**: las superficies se sueltan y se piden con el resto del mapa. `escenarios.bin` lleva los bytes al día.
- **Simplificaciones**: el orden entre superficies es fijo por malla; el brillo se apaga con la niebla del GE; las mallas
  grandes van partidas. StgModel_DrawAnims sigue sin hacerse.
- **Comprobado en PPSSPP**: fotos de 14 de los 16 escenarios con superficies (no 33, variante del 10), y de 4, 5 y 8; la
  misma velocidad a 60 y a 30 FPS; 258 pruebas del simulador.
- **Coste**: CPU de las superficies, 12 a 390 µs por cuadro según la cámara. Algunos mapas ya pasaban solos de 1000 µs
  (Dying Namek, Ruined Earth, Glacier) y ahora pasan más. Memoria: hasta 0,9 MB más con agua que refleja y 1,7 MB más en
  el torneo.
- **Sin comprobar**: la PSP real y la pausa.

## Sombra de los peleadores: sin sumarse y pegada al suelo (16-12-2026, escrito por Claude a petición del usuario; área: gráficos)

Sustituye a la sombra sobre un plano. Sigue a ObjShadow_BeginRender / ObjShadow_Draw (sys/gfxm_e_b.c) y StgShadow_Collect
(eft_det_b.c).

- **Forma del suelo** (`modelo::sombra_suelo`, `graficos/sombra_suelo.rs`): la silueta del modelo se dibuja en una página
  y la página se proyecta en vertical sobre los triángulos del suelo que hay debajo (`colision::triangulos_sombra`, la
  misma malla que el terreno del LOD 0). Sin colisiones se usa un plano, como antes.
- **Sin suma**: el stencil marca los píxeles oscurecidos hasta que están las dos sombras (`borrar_marcas`). Donde se cruzan
  queda la más oscura. El juego original sí las suma; aquí no, por petición del usuario.
- **Simplificaciones**: página de 128 x 128 (256 x 256 en el juego), la misma memoria de vídeo que la página A del brillo
  del sol. Las sombras ya pintadas en el mapa (árboles) no entran en la regla: sobre ellas la del peleador sí oscurece.
- **Comprobado**: 258 pruebas del simulador. En PPSSPP, a 60 FPS: cruce de las dos sombras en Wasteland, pendiente suave en
  Desert y suelo casi llano en Ruined Earth.
- **Sin comprobar**: escalones y pendientes fuertes, un peleador en el aire sobre la sombra del otro, 30 FPS, la PSP real y
  el coste de CPU frente a la versión anterior.

## Arreglo: el juego se colgaba al cargar City Ruins - Evening y otros mapas (16-12-2026, escrito por Claude; área: combate)

Al cargar el mapa se precalcula dónde se coloca cada paso de los rush (`llenar_lugar`, `combate/lugar.rs`). En
`c<N>_lugar.bin`, las ranuras cuya técnica no es un rush llevan otros datos en el sitio de la tabla. Para Goku (c0) en el
escenario 29 el rumbo leído era -1,69e38, y `batalla::ang` sumaba 2π sin fin: con un número tan grande la suma no lo
cambia. La música seguía porque va en otro hilo.

- `Tabla::registro` descarta un registro con algún valor imposible (NaN o mayor de 10000; las tablas buenas no pasan de
  160): ese paso queda sin colocación propia, como una ranura sin tabla.
- `ang` devuelve 0 con un ángulo imposible en vez de no terminar.
- Según los datos, le pasaba a 158 de los 161 archivos de personaje, sobre todo en los escenarios 14 a 35. Con Goku, en
  los escenarios 19 a 35.
- Prueba nueva: `lugar::pruebas::registro_imposible_se_descarta`.

## PRUEBA TEMPORAL: terreno sin el LOD 1 duplicado (16-12-2026, escrito por Claude a petición del usuario; área: escenario)

Para medir la memoria en la PSP. `SIN_LOD1` en `graficos/escenario.rs`; para volver a lo normal, ponerlo en `false` y
compilar. Los archivos de `BT3Assets` no cambian.

- Las teselas del LOD 1 con hijas (su zona está entera en el LOD 0) no se cargan (`leer_sin_lod1`) ni se dibujan. Las
  raíces sin hijas, el terreno lejano que solo existe en el LOD 1, se quedan.
- Medido en PPSSPP, memoria libre con el mapa cargado: Wasteland 8899 -> 9156 KB; Planet Namek 9187 -> 9723 KB. CPU del
  mapa con la cámara quieta: 522 -> 566 µs y 845 -> 874 µs. Solo se han probado esos dos mapas.
- `registro.txt`: la línea "escenario <nombre>: ok" añade la memoria libre tras la carga (`main.rs`).

## RemakePSPAlpha_44 + técnicas, cara y cambio de mapa (16-12-2026, escrito por Claude; área: efectos, animación, escenario)

Los efectos y animaciones de las dos imágenes del usuario, y el cambio de mapa sin cuelgues.

- **Cambio de mapa** (`escenario::vaciar`, `cielo::vaciar`, `colision::quitar`, `graficos/reserva_esc.rs`): se espera al
  GE, se suelta todo el mapa actual (terreno, texturas, árboles, cielo, pared y colisiones) y se mide la memoria libre. El
  mapa nuevo solo se lee si la memoria volvió. `registro.txt` lo dice: "escenario: memoria libre ... liberado".
- **Huecos del terreno**: `simplificar_mapa.py` quitaba triángulos del borde entre piezas; corregido también en el
  extractor, con los 35 `eNN_mapa.bin` exportados de nuevo.
- **Posición inicial** (`combate/lugar.rs`; StgPlace): cada luchador empieza donde lo pone el escenario.
- **Rival**: no gira solo hacia el jugador cuando no actúa (`combate/rival.rs`).
- **Cabeza, pelo y tela** (`animacion/vivo.rs`, `nodo_cadena.rs`): la cabeza sigue al oponente; el pelo y la ropa
  cuelgan, vuelan con el viento y retroceden con los disparos.
- **Rush y Meteor Smash** (`efectos/rush.rs`, `efectos/partes/rafaga.rs`; EftShotTech, EftRushShot, EftRay): los efectos
  de cada golpe de la secuencia, con sus rayos radiales.
- **Pantalla** (`efectos/pantalla.rs`, `graficos/desenfoque_ge.rs`): fundido a blanco (0,5 s de subida y 1 s de bajada) y
  distorsión radial al volar rápido y en los rushes.
- **Retrato rojo** del HUD con el Kaioken (`interfaz/hud.rs`).
- **Cara** (`animacion/cara.rs`, lógica pura; dibujo en `graficos/modelo.rs`; BobjFace, `src/battle/bobj_a.c`): parpadeo;
  boca que habla en las frases de las técnicas siguiendo su pista de labios; bocas y ojos fijos por los eventos 56..60
  de la animación; queja al recibir un golpe. La boca es una malla alternativa de la cabeza (nodo 0x30) o, en los modelos
  con ese hueso, el giro de la mandíbula (nodo 0x31).

Datos nuevos, con los mismos bytes desde Python y desde `BT3Extractor.cs`: `escenarios_inicio.bin`, `cadenas.bin`,
`rayos.bin` y `c<N>_n<T>_boca.bin` (`export_psp_boca.py`; 698 archivos, 171 MB en total). Todos son opcionales: sin el
archivo falta solo su efecto. `huellas.txt`: 701 líneas nuevas y una cambiada (`e00_mapa.bin`).

Simplificaciones y límites:
- Rush: no están los disparos sueltos (7 de 127 técnicas), el modelo que se lleva en la mano, las estelas ni el rastro de
  orbes.
- La distorsión trabaja a un cuarto de resolución (120 x 68).
- Al hablar, la forma de la boca y el giro de la mandíbula se sortean; el juego usa tablas del ejecutable. No hay voces de
  combate en el port: la boca se mueve sin sonido.
- 54 trajes sin mandíbula no tienen mallas de boca exportadas: 12 no tienen lotes en el nodo 0x30, 16 tienen más de
  cuatro (c106..c109) y en 26 no salió ninguna malla válida (c58, c66, c82, c111, c144, c154 y c159). Solo parpadean.
- c150 y c157 no caben enteros en la arena del modelo (1 MB): les faltan 2 formas y se ve la boca normal.

Pruebas: `cargo test` 254. PPSSPP a 60 y a 30 FPS en el Yermo (30: compilación temporal con dos vblank por cuadro); las
cinco bocas de Goku y los ojos cerrados, vistos de cerca con una cámara temporal. CPU en PPSSPP, versión del 11-12 y
ahora (un cuadro de cada una, no una media): `P` 701 y 736 en reposo, 703 y 729 en el Kamehameha. No medido en la PSP
real. Sin probar: las posiciones iniciales de los demás escenarios y la mandíbula en pantalla.

El borde recto del suelo durante el Kamehameha ya estaba en la versión del 11-12; no se ha tocado.

## RemakePSPAlpha_44 + efectos de combate (16-12-2026, escrito por Claude; área: efectos)

Los efectos del cuerpo a cuerpo y del movimiento, para los dos peleadores.

- **Reparto** (`efectos/combate_fx.rs`): la batalla (`Batalla::fx`) y las reacciones (`Rival::fx`) dicen en cada paso de
  60 Hz qué piden (BtlChar_SetFxBit); se acumula y se gasta en el paso de 30 Hz. Lógica pura, también en el simulador.
- **Líneas blancas al moverse y trazos negros al golpear** (`efectos/lineas_vel.rs`; EftSpdLine, eft_l_d.c y eft_m.c):
  estelas en dash, dash dragón, persecución, subida y bajada rápidas y patada de dash, solo si el cuerpo se mueve de
  verdad; 15 rachas por cada nodo del evento 8 de la animación (BtlFx_SpawnPartFxEvent8).
- **Polvo** (`efectos/polvo.rs`; EftGndDust, eft_z.c y eft_aa.c): carrera por el suelo, pies al aterrizar y al
  retroceder, arrastre y choque del cuerpo con el suelo, con los colores de luz de cada escenario.
- **Destello del golpe y color del cuerpo** (`efectos/tinte_cuerpo.rs`): chispa según el byte +0x23 del registro de
  ataque en el nodo que pega (BtlChar_SpawnHitFx; con la guardia, la 6) y tinte del cuerpo del golpeado durante seis
  actualizaciones. El tinte se aplica a la paleta de cada textura al dibujar (`modelo::TINTE`).
- **Kaioken**: cuerpo rojo y aura roja (tipo 6) mientras dura una técnica con el bit 0x8000 de flagsB (en los datos,
  solo el Kamehameha x20 de Goku (Mid)) o la habilidad 0x18 gasta ki. El aura roja se ve también durante la técnica.
- **Técnica alineada con el rival** (`Batalla::apuntar_tecnica`; BtlAct_SetPitchMotion, btl_char_action.c:383): no gira
  el modelo entero: mezcla la animación de la técnica con la misma apuntando hacia arriba (+7) o hacia abajo (+0xE), con
  peso = cabeceo / 45 grados. El dash normal, el dirigido, la patada de dash y la embestida de los rushes sí inclinan el
  cuerpo (BtlMove_SetLeanX; `Batalla::inclinacion`, `anim::INCLINA`, en el nodo 2, así que los volúmenes de golpe y los
  efectos lo siguen).
- **Barrera del límite**: estaba solo en el Yermo; ahora `eNN_pared.bin` se exporta para todos los escenarios que la
  tienen (todos menos el 4 y el 27).
- **Datos**: nuevo `combate_fx.bin` (12 800 bytes; `Scripts/extraccion/export_psp_combate_fx.py` y `ExportarCombateFx`
  en `BT3Extractor.cs`, mismos bytes). Sin él no hay líneas ni polvo, y el resto funciona. `huellas.txt`: 33 líneas
  nuevas, ninguna cambiada. `exportar_todo.py` exporta las paredes (esa parte no se ha ejecutado) pero no
  `combate_fx.bin`, que sale de su propio script o del extractor.
- **Dibujo** (`efectos/dibujo/combate_ge.rs`): una llamada al GE por textura, tres como mucho.

Simplificaciones y deducciones:
- El polvo del choque del cuerpo contra el suelo (animación 0xDC) es una deducción: en lo descompilado la petición 0x35
  solo se ha visto en las llegadas en picado.
- Los personajes que usan el polvo fuerte al aterrizar (BtlParam unk2 = 4) usan el normal.
- El tamaño de las rachas usa siempre el mínimo del juego (altura * 0.04), no el tamaño de cada parte.
- En la secuencia de un rush el cuerpo destella en cada evento de golpe del atacante; no salen chispas.
- El aura roja es solo del jugador: el rival no tiene aura en el port.
- Con menos de 1 grado de desvío no se mezcla la animación de apuntar (la segunda pista cuesta unos 200 µs).

Pruebas: `cargo test` 241. PPSSPP a 60 y a 30 FPS (30: compilación temporal con dos vblank por cuadro), contra el rival
pasivo y contra la IA, y la barrera en Namek. CPU en PPSSPP, antes y ahora: `Ef` en reposo 41 y 49 µs; golpeando, 42 y
65 (hasta 214 en un cuadro); `P` igual (unos 710), salvo en los rayos inclinados: 700 y 900. No medido en la PSP real.

Aviso: al extraer todo con `BT3Extractor.exe` a una carpeta aparte, `comun_eft.bin` y `tr_eft.bin` no coinciden con
`huellas.txt`. Ya pasaba con el ejecutable anterior; no se ha tocado.
## RemakePSPAlpha_45 + armas en la mano (16-12-2026, escrito por Claude; área: modelos, combate)

Sobre el `_45` (bundle `fusion`). `cargo test -p sim --release`: 261. EBOOT compila.

- **Armas siempre fuera** (Trunks (Sword) y los demás con arma): BtlObj_IsNodeShown (bobj_a.c:2683) decide qué nodos se
  ven con las partes encendidas del objeto, y el port dibujaba todos. Regla general (todos los modelos sin clase de
  partes, p. ej. Trunks (Sword), c39): el nodo 0x40 (la espada en la mano, colgada de 0x15) solo con la parte 2
  (0x20), el 0x42 (la guardada en la espalda) solo sin ella; 0x41 / 0x43 igual con la parte 3; 0x6F con la parte 4;
  0x76 sin NODE76. Clases A / B / C (Androide 16, Super 17, Janemba, Cyborg Tao) con sus propias reglas. Las partes 2
  / 3 las encienden y apagan los eventos de la animación (BtlFxObj_HandleFlagEvents, btl_char_fx_c.c:322: atributo
  0x20 / 0x40, bits 43 / 44); empiezan apagadas (0x16). Comprobado en los datos: las animaciones de ataque de c39
  ponen 0x20 al empezar y 0x40 al acabar; las de espera no tienen ninguno.
  - Código: `graficos/partes.rs` (nuevo: reglas, eventos, lectura de las clases; 4 pruebas), `modelo.rs`
    (`Cargado::clase`, `PARTES`, `lote_visible` en el dibujo, la pasada de sombra y la sombra en el suelo),
    `anim::atributos_alto` (palabra alta de los eventos), `main.rs` (eventos de las dos animaciones entre el cuadro
    anterior y este, solo en batalla; partes a 0x16 al cargar un modelo).
  - Datos: `clases_modelo.bin` nuevo ("CLMD" v1, un u32 por personaje con los bits 0x70000 de la cabecera "pmdl"):
    `Scripts/extraccion/export_psp_clase_modelo.py` y `ExportarClasesModelo` en `BT3Extractor.cs`, mismos bytes
    (SHA-256 d4783e09…); en `exportar_todo.py` / `exportar_todo.sh`; `huellas.txt` con una línea nueva y ninguna
    cambiada. Sin el archivo solo falta la regla de las cuatro clases.
  - El cambio del `_6` (movimiento vacío = la pose de antes) es correcto pero no era la causa.
  - No portados: parte 4 (habilidad 0x79), HIDE_A (técnica, eft_j.c:963), NODE76 (miembro +0x20).
- **IA a saltos**: con la IA del juego del `_45` y sus datos (`comun_ia.bin` y los `c<N>_ia.bin`, exportados con
  `export_psp_ia.py`), 25 s en el simulador: 33 acciones, 8 de menos de 6 cuadros, los saltos de velocidad son
  arranques y paradas de dash (instantáneos también en el juego). La lógica no explica los tirones; queda pendiente
  verlo en pantalla (ver abajo).
- PPSSPP: el mapeo de teclas cambió (cruceta WASD, □ C, △ V, × Z, ○ X; R comparte la W con arriba) y con
  `GamepadOnlyFocused = False`; las pruebas con pulsaciones automáticas recibieron entradas ajenas (el peleador
  atacaba solo). Sin comprobaciones en pantalla en esta ronda.
## RemakePSPAlpha_46 — choques (escrito por Claude; área: combate)

Los choques (clash) del juego entre el jugador y el oponente del modo agresivo, desde la descompilación. El port no
tenía ninguno (`cpu::intercambio` decía "el port no tiene choques").

- **Entrada** (`combate/choque.rs`, `Choque::probar`): BtlHit_CheckClash (btl_char_hit.c:824), antes del resto de la
  prueba de golpes: los dos con el flag 0x47 (o 0x47 / 0x48 mezclados) y uno topando con el otro
  (BtlMove_IsBlockedByOpponent = `Batalla::topa_rival`, el empuje del paso) -> flags 0x61 / 0x62 -> BtlAct_CheckForced
  (btl_char_action.c:752) los pasa a 0xFA / 0xFB en su paso siguiente, y los golpes cuerpo a cuerpo de ese paso se
  tiran. `Batalla::marca_choque` da el 0x47 de los dashes que lo levantan en el juego: dash dirigido 0x19
  (BtlAct_HomingDashHandler), dash circular 0x33, Z-Burst Dash 0x35, Dragon Smash 0x53..0x57 y el dash de las técnicas
  de rush (+2 / +3, no el tipo 10). Las acciones 5 / 6 (BtlAct_Action05, las únicas con 0x48) no las pide nada del
  port, así que jugando solo sale el choque B. Al saltar, la batalla del oponente toma la fase de 30 Hz del jugador
  (`Batalla::igualar_tick`): en el juego la pareja actualiza en el mismo cuadro.
- **Choque B, intercambio de golpes** (`batalla.rs`, `Accion::ChoqueGolpes`, BtlAct_ClashBlowsHandler
  btl_act_e.c:1338): 0x173 (jugador) / 0x174 (oponente) en bucle; cada actualización con una dirección nueva
  (condición 0x33 = BTLC_DIR_P, BtlInput_BuildCommands: una dirección recién pulsada; en la PSP, **girar o mover el
  stick**) suma 1 a clashCountB (`choque.cuenta`), si no, 1 cada 4 actualizaciones; viniendo de una técnica, 1 más
  cada 15 y el bono de ki del ganador (coste / 2 o 100000, +30000 de Max Power en el modo potenciado). Secuencia
  (`Choque`, BtlClash_UpdateB btl_char_flag_clash.c:387): 0x4C actualizaciones (2.5 s) y gana la cuenta mayor
  (empate: BtlChar_FrameMod(2)); flags 0xBF / 0xC0 -> 0x175 (+1, -> 0xB) / 0x176. El perdedor recibe a mitad de 0x176
  BtlMember_Damage(cuenta del rival × 60, 8) (`Rival::dano_choque`: no cuenta como golpe del combo) y al acabarla sale
  volando 0xD5 con la máquina de reacciones (`Rival::salir_volando_choque`; el jugador con `Cpu::jugador_pierde_choque`,
  el oponente lo suelta la IA en `Cpu::vigilar`). Movimiento: hacia el rival a 100 km/h, sin el giro de pose->facing.
  BtlClash_EndActionFA (un luchador solo en 0xFA gana) también.
- **Choque C, desvanecido y botones** (`Accion::ChoqueDesv` 0xFB / `ChoqueIntercambio` 0xFC, btl_act_e.c:1466 / 1502;
  BtlClash_UpdateC btl_char_flag_clash.c:450): 0xF6 y 7 actualizaciones después 0xFC; cada intercambio, anim 0x4C /
  0x3B / 0x4F / 0x40 por turno, espera de 15 actualizaciones y golpe de 0.4 s (nivel 1: fuera del modo historia; los
  niveles 0 / 2 están), a 2000 km/h desde el 10 %, flag 0xC4 desde el 70 %. Se pide un botón al azar (c->pick, flags
  0xE9 + pick; 0x8000000 << pick: 0 ○, 1 ✕, 2 △, 3 □ = BTLB_CIRCLE..SQUARE, los botones físicos) desde la segunda
  actualización: el pedido -> +0xE58 = actualización; otro (salvo el del intercambio anterior aún pulsado) -> -2. Con
  los dos en 0xC4, **el punto es del jugador 0 si pulsó el bueno; si no (equivocado o sin pulsar), del oponente** (la
  respuesta del oponente no se mira, btl_char_flag_clash.c:483). A partir de 7 intercambios y con las cuentas
  distintas: 0xC7 / 0xC8 -> 0x175 / 0x176 (daño cuenta × 600) y 0xD5 como en el B; si no, 0xC5 y otro intercambio.
  **Aproximación**: el juego coloca a la pareja en puntos al azar de los caminos del escenario (BtlStage_GetPath,
  BtlChar_RequestPlaceOnPath / BtlChar_PlaceOnPath); el port no tiene caminos: cada "camino" es una recta por un punto
  al azar a menos de 15 del centro de la pareja al empezar, con rumbo al azar (1 o 2 intercambios por camino, 70 / 30
  como el juego), y cada punto, uno al azar de sus primeros 20; los dos a cada lado (radio + 3.0) mirándose, a la
  altura media de la pareja, dentro de `batalla::radio_limite()`.
- **Choque A (técnicas)**: no se alcanza (ver FALTANTES).
- **Acciones de choque**: intocables (flags 0x42..0x46, `Batalla::intocable`), sin barras (flags 0xBB / 0x128:
  BtlAct_UpdateGauges no corre) y vistas por la IA con su id (`vista_ia`).
- **Avisos de botón**: el HUD es de otro equipo; `Choque::aviso` da el aviso del jugador (`Aviso::GirarStick`, flag
  0xE6 en 0x173 / icono 12; `Aviso::Boton(n)`, flags 0xE9..0xEC / iconos 0x1B..0x1E) para que lo dibuje el HUD
  (hud_a.c:459, BtlCtrl_GetChangePrompt btl_tech_a.c:529). Mientras, main.rs lo da con el aviso de texto ("Choque: gira
  el stick!", "Choque: pulsa O"), además del inicio, el resultado y el daño.
- **Oponente**: lo lleva la IA del juego. En 0xFA (clase 0x20) su paso 14 (BtlAiStep_Unk14, btl_ai_seq.c:1162)
  compara su clashCountB con el del rival (`Luchador::choques_b` = `LuchadorChoque::cuenta`) y, con la tasa del tipo de
  IA que toca (la primera si va ganando), gira las direcciones de la cruceta: con el nivel 29 machaca más que el reloj
  solo. Primero hubo un mando provisional en `cpu.rs` (`entrada_choque`); quitado al unir la rama de la IA. En 0xFC
  lo que pulse el oponente no decide (solo cuenta el jugador 0, como en el juego). El choque A (clashCountA,
  IsInClashA) sigue a 0: no está en el port.
- **Sin portar** (comentado con la llamada del juego): cortes de cámara (ChrCam_RequestCut(chr0, 1, 6),
  ChrCam_EndCut, BtlClash_SetPathCut), voces, sonidos, efectos (bit 0x2C, 0xC, 0x2D, EftClashSpark), vibración, el
  hit-stop del choque (stopLen 6 / 2: el port no tiene hit-stop por golpe), el modelo oculto (flag 0xB: el `oculto` del
  port también quitaría el objetivo al otro), BtlChar_RaiseFirstClash, los objetos Z (BtlMember_HasAbility 0x12..0x14 /
  0x68..0x6A) y el +0xD4C que marca BtlAct_CountAndMarkOpponent.
- **Cómo verlo**: modo agresivo, objetivo fijado (R) y dash dirigido (L + ✕ sin dirección) mientras el oponente hace
  lo mismo (o un Dragon Smash / dash circular / dash de rush contra el suyo); entonces girar el stick. El choque C no
  se puede provocar jugando (falta 0x48).
- **Pruebas** (simulador, `pruebas_choque`, con la entrada del oponente fija `Cpu::prueba_entrada`, solo en pruebas):
  los dashes dirigidos que se topan empiezan el B; machacando gana el jugador (0x175 / 0x176, daño, 0xD5, el oponente
  machaca más que la cuenta sola); sin machacar pierde el jugador (reacción, vida); C forzado: el botón pedido cuenta
  y 7 seguidos deciden (7 / 0, 7 × 600 de daño), el equivocado da el punto al oponente (4 / 3 alternando, 0 / 7 todo
  mal); el oponente pulsa en el C. 264 pasan sin datos; con los datos fallan solo las dos de siempre
  (`la_transformacion_gasta_sus_barras`, `el_golpe_del_jugador_pasa_el_rival_a_sus_reacciones`). EBOOT compilado sin
  avisos nuevos; PPSSPP: combate agresivo a 60 FPS, y con un choque B y uno C forzados (cambio local, sin subir) sin
  fallos y con los avisos.

## RemakePSPAlpha_45 — IA del oponente (16-12-2026, escrito por Claude; área: combate, IA)

El oponente del modo agresivo usa la IA de la CPU del juego, portada de la descompilación, en vez de la provisional
(planes fijos con xorshift). La IA sigue sin tocar al luchador: escribe su mando virtual y la batalla del oponente lo
lee como la entrada de un jugador (BtlCharApi_SetInjectedInput).

- **Código** (`Logic/src/ia/`, módulo nuevo declarado en `main.rs` y en el simulador):
  - `ia.rs`: BtlAiMgr_Update (btl_ai_mgr.c:249), los datos de `comun_ia.bin` (las secciones con los 41 tamaños de la
    cabecera en vez de los punteros de AiThink_BindData), Rand_Range con el MT19937 del juego y su recarga incompleta
    (semilla fija 5489: partidas deterministas; el juego siembra con el reloj), BtlAi_ScaleByLevel, AiThink_ResetSide
    y `Mundo` / `Luchador`: la foto de los dos luchadores que leen las BtlCharApi_*, en unidades del juego (posición ×
    10, +Y hacia abajo).
  - `sentido.rs`: BtlAiSense_Update y sus pruebas de bits (btl_ai_act.c:823..1725), la palabra de situación de 64 bits.
  - `reglas.rs`: las 118 funciones de condición (tabla D_002C4768 del ejecutable, comprobada), las tasas por nivel, por
    Max Power (BtlAi_ScaleByGauge) y por poco ki, los totales de las tablas de pesos, AiThink_EvalRules (8 tiradas por
    grupo, la primera regla que pasa ejecuta), AiThink_Think (listas 7, 4, 0 y la elegida) y BtlAiSeq_PushRule.
  - `secuencia.rs`: BtlAi_RunSeq: las cuatro fases de las acciones guionizadas de los datos, las 16 funciones de
    elección, los 24 manejadores de paso, la acción de moverse 7 (BtlAiMove_*), las de ataque 0x19 (combo), 0x1A
    (continuación) y 0x36 (ki blasts) y el mando virtual (BtlAiPad_Set: mantener, pulsar en cuadros alternos, una vez,
    especiales; el stick sale a la mitad por el acumulador, como en el juego).
- **Nivel 29** (`ia::NIVEL_CPU`): el test no tiene menú de dificultad (el del juego da 0, 6, 13, 21, 29). Tipo de IA:
  el de la entrada 0 de la tabla de personajes (BtlMember_Init lo busca con chara a 0, docs/known_bugs.md:12).
- **Ritmo**: la IA corre una vez por actualización de 30 Hz de la batalla del oponente (`Batalla::tick`) y su mando se
  mantiene los dos pasos de 60 Hz. Corre también mientras el oponente reacciona a un golpe (BtlAiMgr_Update no mira el
  estado): su mando va a la máquina de reacciones del rival (`Rival::mando`: BTLB_ANY_FACE de la entrada inyectada es
  la copia de GUARD, así machaca para recuperarse) y a sus ventanas de defensa (`Batalla::solo_defensa`).
- **`combate/cpu.rs`**: arma el `Mundo` (de `Batalla::vista_ia` / `disparos_ia` o de la máquina de reacciones mientras
  reacciona), lee el kit de `c<pers>_param.bin` y convierte el mando en `Entrada` (BtlInput_BuildRecord: byte del
  stick, bits de dirección al extremo de su eje, pulsaciones por cambio). `empezar` recibe el personaje del rival y
  `recargar_ia` cambia los datos si el rival cambia; `paso` y `defensa_sin_control` reciben el rival.
- **`combate/batalla.rs`**: fighter + 0x1288 (`marcas`, BtlColl_AddActionBit) puesto en los grupos de decisión portados
  (neutral / andar / búsqueda, ki blast en curso, combo, paso adelante 0x1F, ataques de tabla de
  BtlDecide_QueueAttack, persecución 0x19, desvanecidos 0x5C); `vista_ia` (acción 0x1F, carga, CheckUnkCAC, sitio
  para ki blasts, técnica / habilidad en curso, bloqueo, flags 0x13 / 0xF / 0x98); `disparos_ia`
  (FindIncomingBlast / IsBlastPassing). Para la entrada inyectada (`cpu`): el umbral de dirección de
  BtlInput_MergeStick (2 pasos del byte, no 0.5) y el dash con X sola (el jugador sigue con X + dirección,
  decisión del usuario). `tick()` ya no es solo de pruebas.
- **Datos**: `Scripts/extraccion/export_psp_ia.py` escribe `comun_ia.bin` (cabecera, D_002EDA70 y las tablas de
  columnas D_002EDC70..D_002EDEE8 de SLUS_216.78, y los datos de la IA del archivo común 2) y `c<pers>_ia.bin` (los
  0x200 bytes de parámetros de IA del personaje, entrada 0x1B del archivo de modelo). `exportar_todo.py` exporta
  `c<N>_ia.bin` con cada forma y `comun_ia.bin` con `--slus <SLUS_216.78>`. Sin los archivos la IA no corre y el
  oponente se queda quieto (aviso en `registro.txt`). No está en BT3Extractor.exe (ver FALTANTES).
- **Pruebas**: las del simulador que necesitan que la IA ataque se saltan sin `assets/comun_ia.bin`; con los datos, la
  de la esquiva pulsa ○ justo antes del golpe de la IA (la del juego encadena el combo desde el paso adelante y la
  ventana abierta al empezar el ataque ya había caído). 255 pasan sin datos; con datos fallan las dos que ya fallaban
  en la base (`la_transformacion_gasta_sus_barras`, `el_golpe_del_jugador_pasa_el_rival_a_sus_reacciones`).
- Probado en el simulador (`agresivo`: se acerca con el paso adelante, combos con remate, agarres, salto y golpe en
  picado, carga de ki con el jugador en el suelo, ki blasts y dash dragón) y en PPSSPP (combate agresivo de 55 s).
- **Kit de la CPU** (habilidades Blast 1, técnicas Blast 2 y Ultimate; antes el kit estaba vacío):
  - `ia.rs`: `Kit` / `KitHab` / `KitTec` (lo que leen BtlCharApi_GetMoveTable / GetSkillTable: AiThChrMoves y
    AiThChrSkills de btl_ai_think.h:208 / 218) en `Luchador::kit`, con `hab_activa` (BtlCharApi_IsMoveSlotActive)
    y `param8f` (BtlCharApi_GetParamByte8F); AiThink_ReadKit (btl_ai_cond.c:2274): los bits de las condiciones
    14..16 y los costes menor / mayor de las dos primeras técnicas.
  - `reglas.rs`: AiThink_IsCodeUsable con AiThink_HasMoveKind / HasSkillKind (los totales de las tablas de pesos ya
    cuentan las columnas de habilidades y técnicas), AiThink_TestMove (condiciones 92..100: tipo, plan.cooldown,
    Wild Sense con el rival fijado, efecto activo del tipo 5, Max Power del tipo 6, 0x17 con poca vida, barras de
    Blast), AiThink_TestSkill (101..107, 113 vencer a la técnica del rival por potencia / rango, 114 tipo 1 / 2; la
    Ultimate solo en Max Power; las de desesperación 0x2000 / 0x280 con menos de 10000 de vida; el ki del coste) y
    en AiThink_TestWeighted la mitad para 0x5F / 0x60 sin skills->flags[slot] & 0x8000000.
  - `secuencia.rs`: BtlAiPick_KiTarget 2 / 3 (cargar hasta el coste mayor / menor), BtlAiStep_Unk15 (paso de la
    acción 0x3D: flag 0x400 del tipo 4, 0xC / 0x33 / 0x37 con el efecto activo, espera de 300), BtlAiStep_FireSkill
    (paso 17 de las acciones 0x3E / 0x3F: repulsar con el ki del coste, la Ultimate acaba al entrar, la cargable
    mantiene △ hasta la carga +0xE44 del parámetro del paso según la clase del rival) y BtlAiStep_Unk23 (escenarios
    4 / 27; seq->unk7C no lo escribe nadie en el juego).
  - El mando de los datos ya da las entradas del port: 0x3D mantiene L (0x200) [+ ↑] y pulsa ○ → L+○ / L+↑+○;
    0x3E mantiene L+△ [+ ↑] → L+△ / L+↑+△; 0x3F mantiene L+↓ y pulsa △ → L+↓+△ (cpu.rs `entrada_ia`: 0x200 carga,
    4 △, 1 ○, 0x10 / 0x20 stick arriba / abajo). `cpu.rs` lee el kit una vez (`kit_de`) y pone la carga de la
    técnica (`tec_carga`) y el efecto activo de las habilidades (`Estadisticas::ranura_activa`, nuevo: aproxima
    chr->slotOn con los modificadores no fijos de la ranura).
  - **Restricción del port**: las técnicas de rush (`Tec::es_rush`) y de agarre (`Tec::es_agarre`) son ranuras vacías
    para la IA (`KitTec::usable` = false: no cuentan en IsCodeUsable ni las elige TestSkill), porque el port aún no
    puede poner al jugador de víctima en la secuencia de un rush o un agarre de la CPU. El código del juego sigue
    entero; al portar la víctima basta con quitar la marca en `cpu.rs::kit_de`. Los costes de AiThink_ReadKit son
    los de los datos aunque la ranura no se use.
  - Pruebas: `el_kit_marca_rush_y_agarre_como_vacios` (sin datos) y `la_ia_usa_su_kit` (con datos: c0, c14, c30,
    100000 pasos con el jugador al azar: usa Blast 2, habilidades y la Ultimate si no es de rush / agarre, nunca una
    de rush / agarre, paga el ki y las barras). `agresivo` del simulador cuenta los usos por ranura; en 200000 pasos:
    c0 [47, 16, 97, 0, 0] (ranura 3 rush y Ultimate de agarre sin usar), c1 [34, 35, 76, 0, 19], c14 [24, 68, 140, 53,
    18], c30 [51, 21, 41, 30, 31]. Los golpes de las técnicas de la CPU al jugador los lleva `main.rs`
    (`Cpu::impacto_tecnica_jugador`, `Evento::ImpactoTec` del oponente; se dibujan con el sustituto, como sus ki
    blasts).
- **Línea de vista y caminos** (`ia/camino.rs`; grafo exportado por `Scripts/extraccion/export_psp_nav.py` a
  `e<NN>_nav.bin`, los 35 escenarios tienen grafo de 17..232 nodos):
  - StgNav_Bind / FindNearest / SortEntries / FindPath (eft_det_b_b.c): búsqueda por menos enlaces, 16 puntos como
    mucho con el destino primero, listas de 256. StgCol_TraceSegment sobre `colision::barrer_esfera` (sin los ids de
    StgCol_GetHit: el flag 0x10 / bit 1 de "cortado por algo con id" nunca se pone).
  - BtlAiMgr_UpdateSight (`Mundo::vista` bit 0), BtlAiMove_CalcTarget (flags 0x08 hacia el objetivo y 0x04 hacia un
    punto delante), BtlAiMove_BuildPath, BtlAiMove_Check (estados 0..4: recalcular, llegó, recto, seguir el camino
    saltando el punto cuando ya se ve el siguiente y rehaciéndolo cada 60 cuadros si el rival se alejó más de 50,
    esperar) y BtlAiMove_Run con los casos 0, 3 y 4. Sin grafo o sin colisiones, en línea recta (como el juego sin
    grafo). `Cpu::escenario` da BtlChar_IsStage4Or27 (los escenarios 4 y 27, los del grafo de 17 nodos).
  - Pruebas: `camino_con_menos_enlaces` (sin datos), `grafos_del_juego` y `caminos_rodean_el_escenario` (con
    `e00_nav.bin` y `e00_col.bin`: entre nodos cuya línea corta el escenario hay camino y sus tramos se ven).
- **Transformación de la CPU** (`_46`, rama `transformar`; antes `cpu.rs` forzaba `formas = 1`, `forma = 0` y
  BtlCharApi_CanTransform era 0):
  - Decisión (`ia/sentido.rs`): BtlAiSense_CheckBit56 entera (btl_ai_act.c:842): 600 actualizaciones sin
    transformarse tras un cambio de forma (BtlCharApi_IsChangingForm = acciones 0xEC..0xF2: `Luchador::cambia_forma`,
    la transformación de su `Batalla`), vida en o por debajo del límite del nivel (bytes 0xF / 0x107 de
    `c<pers>_ia.bin`: 40 % en los Goku / Gohan exportados), BtlCharApi_CanTransform (btl_capi_b.c:491: la ranura por
    defecto +0xAC y BtlAct_CanTransform, btl_act_j.c:194), coste != 0 (BtlCharApi_GetTransformCost, btl_capi_b.c:562)
    y las barras. `ia.rs::Formas` (en `Luchador::formas`) lleva las cuatro ranuras: BtlParam_GetSlotCost /
    GetUnkAC / CountSlots (btl_tech_a.c:1349..1393) y si el destino es posible (+0x98 != 0xFF y
    BattleSide_IsCharaUsable: una de las formas del personaje). BtlAiSense_CheckBit57 (fusión) sigue a 0: el port no
    tiene fusiones ni equipos (solo corre su contador).
  - Acción (`ia/secuencia.rs`): la regla del grupo de situación 56 (lista 7, condición 33 con argumento 0: tasa propia
    8, pone el contador +0x18 a 90) empuja la acción 0x58, que elige con BtlAiPick_TransformSlot (btl_ai_seq.c:632) ->
    BtlCharApi_PickTransformSlot (btl_capi_b.c:618, portada con sus tiradas: Rand_Range(100) siempre, Rand_Range(2)
    con dos candidatas sin la 3; la ranura 3 cuenta con coste 0 y sale con el 2 %) uno de sus cuatro pasos: mantener ←
    / ↑ / → / ↓ y pulsar R3 (0x2000) hasta llegar a la clase 33 (0x177..0x179 / 0x18F..0x191). La 0x59 (fusión,
    elección 8) no la empuja nadie.
  - Entrada (`cpu.rs::entrada_transformacion`): BtlAct_CheckTransformInput (btl_act_j.c:236) con esa entrada: R3 solo
    = ranura por defecto, dirección = ranura 0..3, con una sola ranura siempre la de por defecto; si BtlAct_CanTransform
    no pasa, R3 no hace nada (como en el juego; la pick no mira el destino: ← de c4 / c5, sin destino, se pierde); si
    pasa, la dirección se cambia por la que lleva la `Batalla` (← forma 1, ↑ 2, → 3, ↓ base del plantel) a la forma de
    ese destino. Su `Batalla` hace entonces la transformación del jugador (0xEC / 0xED, coste al cambiar de modelo).
  - `cpu.rs`: `poner_formas` (las formas del personaje del rival, en cuál está y la altura de su modelo) y `preparar`
    pone `formas` / `forma` / `tr_costes` (con `costes_transformacion` y los parámetros del rival) y `blast_max` (sus
    stocks) en vez de 1 / 0; `cpu.b.altura` es la de su propio modelo (`Cargado::altura`; antes la del jugador) y
    GetCloseRange suma las dos alturas. Mientras se transforma el rival no se puede golpear (BtlActChange_SetFlags,
    btl_act_h_b.c:516: flags 0x42..0x46). `recargar_ia` se llama también al cambiar de forma (BtlAiMgr_ResetSide tras
    cargar el modelo, battle_load.c:471: AiThink_ResetSide borra el trabajo de la IA; el contador +0x18 vuelve a 600
    en la actualización siguiente porque el cierre 0x179 sigue siendo cambio de forma).
  - `main.rs`: `riv_pers` / `riv_forma` / `riv_recargar`. El `ev_cpu` trata `Evento::Transformar` / `FormaBase` del
    oponente con la regla del jugador (solo si su batalla tenía destino) y pide la recarga, que se hace en el bloque
    nuevo del rival tras el del jugador (en el paso, con `esperar_ge`): modelo, animaciones, altura, parámetros +
    `calcular_plazos`, cara, `rmov = None`, `riv.f = 0` y la IA. La recarga del jugador ya no deshace la forma del
    rival salvo al cambiar de personaje; cada combate empieza con el rival en la forma base. Aviso "Rival:
    transformacion <forma>" (120 cuadros); sin efectos, aura ni cámara propios (otros equipos). Cada recarga del rival
    escribe en `registro.txt` la RAM antes / después.
  - Pruebas (simulador): `bit56_con_poca_vida_y_barras`, `bit56_no_con_la_vida_alta`,
    `bit56_no_hasta_600_tras_cambiar_de_forma`, `bit56_no_sin_barras_ni_ranura`, `eleccion_de_ranura` (sin datos) y
    `la_cpu_se_transforma_y_paga_sus_barras` (con datos: Goku (End) c3..c6 desde c3 y desde c4, vida al 30 %,
    60000 pasos: c3 -> c5 en el paso 3642 (600000 -> 400000) y c5 -> c6 en el 5630 (-> 500000); c4 -> c5 en el 3504
    y c5 -> c6 en el 10716; siempre a un destino de sus ranuras, pagando la ranura y a más de 600 actualizaciones de la
    anterior; c6 no tiene ranura por defecto, +0xAC = −1, y ya no se transforma). El simulador lleva `pr` (los
    parámetros del rival) y la recarga de la CPU como `main.rs`. 269 pasan sin datos; con datos fallan las dos de
    antes.
  - PPSSPP (Goku (End), vida del rival al 30 % con un cambio temporal sin subir): c3 -> c4 entre los 25 y los 40 s
    y c4 -> c5 entre los 60 y los 120 s; 60 FPS, sin cuelgues en 180 s; RAM 15722 KB antes y después de cada
    transformación (las cargas del rival reescriben sus arenas fijas); Heap (arenas usadas) 4402 -> 4369 -> 4307 KB
    según el tamaño de cada forma.
- Sin portar o aproximado: ver "IA del oponente" en `FALTANTES_COMBATE.md`.

## RemakePSPAlpha_45 — combate (16-12-2026, escrito por Claude; área: combate)

Lo que mofazz encontró jugando y lo que faltaba de la defensa, todo desde el decomp (Tenkaichi3Decomp). Sobre
la sección siguiente (chispas, destellos, barras y movimiento fijado). Max Power sin carga, el coste
de las habilidades y la altura del dash los hicieron las dos sesiones a la vez; queda la versión de la sección
siguiente y aquí solo lo que añade esta.

- **Ventanas de defensa** (`BtlMove_UpdateDefenseTimers`, btl_char_move.c): `batalla::Defensa` (+0x1068..+0x1080) se
  cuenta cada actualización, también en las reacciones. ○ pulsado con el objetivo fijado abre +0x1068 (2 / 3 / 4
  actualizaciones con menos del 30 % / 70 % / más de vida) y +0x1078; ↑ + □ a la vez abren +0x1070 (1 actualización).
  Pulsar con la ventana abierta o en la espera de 30 la deja en −1.
- **Esquiva de desvanecimiento** (`BtlHit_CheckDodge`, btl_char_hit.c:499; `rival::Rival::esquiva`): con +0x1068
  abierta, el primer golpe (`BtlHit_GetHitNo`, nuevo `Golpe::n_golpe`) de un ataque con el flag 1 se esquiva: paso
  0x21 / 0x22 / 0x20 por ← / → / ↓ (sin dirección, `BtlChar_FrameMod`), flag 0x78 (no sigue al rival). Con el flag de
  ataque 0x100000 y 20000 de ki, la esquiva pagada: el ataque de `BtlAct_GetEvasionAttack` (0x89..0x8C).
- **Z Counter** (guardia 8 de `BtlHit_CheckGuard`): ↑ + □ justo antes del golpe → 0x39 (anim 0xEC) y el ataque de
  esquiva; el atacante queda repelido (0xCA).
- **Sonic Sway** (flag 0x4E): ○ mantenido + △ (postura 0x67) y el combo del rival en sus 10 primeros cuadros: el
  defensor pasa a 0x41 (`BtlAct_Action41`, anims 0x193..0x195), el atacante al combo automático 0x45
  (`BtlAct_RushAutoHandler`: resto del rush a triple velocidad); al acabar, el defensor contraataca con 0x6A.
- **Armadura** (`BtlHit_CheckArmor`): animación con el flag 0x200 y ataque con el flag 2: el golpe no hace nada.
- Las esquivas salen también de una reacción (el luchador vuelve a su batalla: `cpu.rs`). `BtlAct_CheckForced` va
  tras la decisión (`Batalla::forzado`). Consumidores: `main.rs` (IA de defensor) y `cpu::golpear_jugador` (jugador).
- **Paso de desvanecimiento** (`BtlAct_VanishStepHandler`): se mueve en el mismo cuadro en que acaba la animación y,
  con el objetivo fijado y sin el flag 0x78, sigue al rival sumando su velocidad.
- **Recuperación rápida** (`BtlAct_BlowAwayHandler` / `BlowRecoverHandler`): saliendo volando, con flags2 & 0x40,
  machacar cualquier botón de cara (1 − vida) × 12 + 4 veces → 0xD7 (anim 0x18D / 0x18E) y neutral. El mando del
  jugador llega a su reacción (`rival::MandoVictima`, `cpu::paso_reaccion`).
- **Llegar al suelo saliendo volando** (`BtlAct_BlowAwayHandler` fase 2 con `BtlMove_IsHeadingIntoFloor(70°)`;
  `BtlAct_RecoverHandler`, btl_act_e.c:647): moviéndose contra el suelo más de 20° hacia abajo, libre, pasados 8
  cuadros y con el ki de +0x48 (`Params::coste_recuperar`): ↓ mantenido → 0x27 (anim 0xFF) y ↑ con el objetivo
  fijado → 0x28 (0x101), que gastan ese ki; si no, 500 de daño, sacudida y 0xDD. Contra una pared
  (`BtlMove_IsHeadingIntoWall(70°)`, `BtlAct_QueueFlag21ActionB`): ↓ → 0x29 (0x100), ↑ fijado → 0x2A (0x102), con
  media vuelta; si no, 500 de daño y 0xE7 (`BtlAct_ActionE7`: anim 0xC9 / 0xC8 → 0xDB o cae). Contra el límite
  del escenario (flag 0x14 de `BtlMove_ClampToStage`, posición · rumbo > 0.7) → 0xE8 libre (anim 0xD1 / 0xD0, de
  cara o de espaldas al centro y a 700 km/h; `BtlAct_ActionE8E9`), si no 0xE7; empujado por el rival con las
  alturas solapadas (`BtlMove_IsBlockedByOpponent`) → 0xE9 parado, si no 0xE7; sin daño. La acción nueva ya no
  recupera la velocidad del vuelo en ese paso. Faltan los objetos rompibles (0xE8 / 0xE7 con unk18060 & 0x40).
- **Max Power**: ya no se carga ki en el modo (fila de la máscara 0x80 de `BtlDecide_Main`, btl_act_i.h:95).
- **Habilidades (Blast 1)**: piden y gastan las barras de Blast (`BtlAct_CanUseSkill`, `BtlSkill_Apply`
  btl_act_h_b.c:1916).
- **Golpe hacia arriba**: los ataques con el flag 0x100 lanzan con el ángulo A / B del registro (flag 0x94,
  `BtlMove_SetDirection` modo 5): el golpe cargado ↑ manda al rival en diagonal hacia arriba (`AtkRec::lanz_a`).
- **Dash dragón**: `BtlMove_IsBlockedByOpponent` con la mitad de la altura (antes 1.8: se paraba casi un cuerpo por
  encima); el Dragon Homing no se para contra un rival que sale volando y la parada por lentitud mide el movimiento
  real.
- **Ataque desvanecido**: teletransporte solo fijado, mínimo de 500 km/h hacia atrás del rival, dentro del escenario,
  oculto hasta el 70 % del golpe y golpe a triple velocidad.
- **Perfect Smash**: oculto e invulnerable desde el 2.º cuadro hasta el golpe (el destello blanco de la carga llena
  está en la sección siguiente).
- Pruebas nuevas del simulador: `ventana_de_esquiva`, `sonic_sway_contra_el_combo`, `esquiva_contra_la_ia` y
  `z_counter_contra_la_ia` (las dos últimas con `assets/comun_animflags.bin`; sin él se saltan).
- PPSSPP: la PPSSPP local acepta el stick analógico en `--press` (SEG:MÁSCARA:DUR:X:Y) para probar direcciones.
- **Parámetros del rival** (arreglo, `_46`): el rival es siempre la forma base, pero recibía los parámetros del
  jugador (su forma); tras transformarse el jugador, la batalla del oponente, sus golpes, ki blasts, técnicas, barras
  y defensa leían los de la forma transformada. `main.rs` carga `params_riv` con el rival (y `calcular_plazos` con sus
  animaciones); `cpu.rs` recibe los dos (`pj` y los del oponente) y arma cada lado con los suyos; `intercambio`
  compara cada golpe con los registros de su atacante; `Rival::esquiva` separa atacante (registros, +0x02) y defensor
  (flags2 & 0x80 del Sonic Sway; +0x02 y flags & 0x4000 del agarre inmune) como BtlHit_CheckDodge /
  BtlHit_CheckThrowBreak.
- **Técnicas del oponente** (`_46`): su `Evento::ImpactoTec` va al jugador (`Cpu::impacto_tecnica_jugador`, la misma
  `Rival::impacto_tecnica`), con aviso en pantalla para sus `Evento::Tecnica`; se dibujan con el sustituto.
- Pruebas con datos (`_46`): `el_golpe_del_jugador_pasa_el_rival_a_sus_reacciones` deja neutro el mando de la IA
  hasta que conecta el golpe (la IA del juego gana el cuerpo a cuerpo a un jugador que solo pulsa □) y
  `la_transformacion_gasta_sus_barras` busca la bajada de 100000 (la barra se rellena con el tiempo). 263 pruebas
  pasan con y sin datos.

## RemakePSPAlpha_5 + chispas, destellos, barras y movimiento fijado (16-12-2026, escrito por Claude; área: combate)

Sobre el `RemakePSPAlpha_5` recibido tal cual. Fuente: la descompilación de Tenkaichi3Decomp (las dos versiones del
zip tienen el mismo `src/`). `cargo test -p sim --release`: 250. EBOOT compila.

- **Chispa de los golpes cuerpo a cuerpo** (`combate/chispa.rs`, nuevo): BtlHit_ApplyHit levanta el bit 0x1B en el
  atacante (no con el flag de ataque 0x80000) y BtlHit_ApplyGuard 0x1C / 0x21 / 0x22 / 0x24 según el resultado
  (btl_char_hit.c:193 / 1277); BtlChar_SpawnHitFx (btl_char_fx.c:258) elige el impacto por el registro +0x23, su
  dirección (+0x15 / +0x16) y su punto (el nodo del evento de golpe 1 con la lista de prioridad, sin quedar detrás del
  plano a 5 unidades delante del atacante; o delante del defensor con los flags 0x10000 / 0x20000 / 0x40000).
  `Rival::efecto_golpe` dice si se llegó a ApplyHit o ApplyGuard; `main.rs` (`pedir_chispa`) deja la petición en
  `CHISPAS` y el paso de 30 Hz de los impactos la lanza en `efectos/impacto.rs` (grupo 0, ya portado). Jugador y rival
  con IA. Nuevos en `AtkRec`: `lanz_a` (+0x15), `chispa` (+0x23), `sonido` (+0x24). `anim::evento_arg`,
  `contacto::al_mundo`. Sin portar: el arma (impactos 9 / 10) y el sonido (calculado, el port no reproduce los comunes).
  PPSSPP: chispas en cada golpe del combo, 60 FPS, Ef de 42 a 81 µs.
- **Destello del peleador** (`graficos/destello.rs`, nuevo; BtlObjFlash, bobj_a.c:1431): blanco cada 4 actualizaciones
  con la carga del golpe cargado completa (bit 0x1E, `Batalla::fx_brillo` en BtlAct_SmashChargeHandler) y amarillo en
  quien recibe un golpe con +0x23 distinto de 0 (bit 0x1D). Se dibuja como el original (ALPHA 0x68 sobre la paleta):
  TexFunc ADD con el color (`modelo::SUMA`), sin pasada extra. Es la señal de soltar para la carga perfecta (flag 0x84,
  ya portada). Sin portar: el golpe cargado del dash (depende de +0xD68, sin identificar), EftShotFx 0xC.
- **Sin carga de ki en Max Power** ni con el gasto de ki de la habilidad 0x18 (BtlDecide_Main, btl_act_h_b.c:2277).
- **Barras de Blast**: las habilidades cuestan max(+0x94, 1) barras (BtlAct_CanUseSkill / BtlSkill_Apply,
  `coste_habilidad`) y las transformaciones las de la ranura (+0x9C, BtlAct_CanTransform; se pagan al pasar del bucle al
  cierre, btl_act_h_b.c:692; `costes_transformacion`, `Batalla::tr_costes` que pone `main.rs`).
- **Iconos de estado bajo la vida** (`combate/estadisticas.rs`, nuevo; BtlStat_*): niveles de las habilidades por tipo
  (+0x66: 0 fijos, 1 temporales, 2 hasta salir de una técnica, 3 hasta acabar el Max Power, 4 hasta acabar el gasto
  0x18), penalización del atributo 0x800000; `hud.rs` porta HudGauge_SetStatIcons / UpdateStatIcons (iconos 43..46,
  marcos 39..42, sombras 49..52, nodo 9). Sin portar: el efecto de los niveles (la curva gBtlStatCurve) y los Z-Items.
  No comprobado en pantalla (las pulsaciones de PPSSPP no llegaron a tiempo).
- **Órbita con el objetivo fijado** (BtlMove_RequestOrbit / ApplyOrbit, btl_char_move.c:1224): andar lejos (20, 50),
  andar cerca (10, 20), dash y Z-Burst Dash (50, 100), en la etapa 7 tras BtlMove_PushOut. Sin ella, andar de lado
  lejos se iba en línea recta (de 16 a 17.36 en la prueba).
- **Dash**: se para solo con BtlMove_IsBlockedByOpponent (empujado y a menos de media altura); antes, a menos de 1 en
  horizontal aunque estuviera muy por encima, y se quedaba encima del rival. **Paso adelante** (X cerca): también
  cabecea hacia el rival (BtlMove_Step(2, 1, 3)), así que baja o sube hasta él.
- **IA agresiva a saltos**: el rival no se fundía nunca entre animaciones (el fundido era un estado único del jugador).
  `anim.rs` lleva ahora el estado por lado (BtlObjAnim de cada luchador); la batalla del oponente con IA pide sus
  tiempos (`pedir_fundido_lado(1, …)`) y el rival se funde mientras la IA lo mueve (`anim::rival_funde`); el rival
  pasivo y la víctima de un rush siguen en seco (el juego los pone con 0.0). La IA en sí cambia poco de acción (9
  rachas de menos de 4 cuadros en 25 s en el simulador).
- **Movimiento vacío = la pose de antes**: BtlObjAnim_Load da NULL para un movimiento vacío del archivo del personaje
  y BtlObjAnim_SamplePose (bobj_a.c:522) no toca los nodos. El port dibujaba la pose de enlace: Trunks (Sword), c39,
  tiene vacías 63 animaciones, entre ellas la de la habilidad 0x103, y la espada (nodo 0x40, colgado de la mano 0x15)
  salía en la mano, que es su sitio en reposo; todas sus animaciones con datos tienen pista del nodo 0x40. Ahora
  `modelo::dibujar` / `posar` conservan la pose (y el fundido sigue con el movimiento anterior). No comprobado en
  pantalla.
- Revisado sin cambios: el neutral no se gira hacia el rival (BtlMove_Step(6, 6, 7) y la cabeza; el giro 0x3A solo
  al atacar / cubrirse / disparar con el rival a más de 1.7 rad). Trunks (Sword), c39: la cabecera del modelo es 0x1
  (sin clase de partes de BtlObj_IsNodeShown): la espada la colocan sus animaciones (ver arriba). Simulado: soltar el
  stick tras girarse hacia un rival que pasó detrás deja el rumbo (fijado o no), sin volver de frente.

## RemakePSPAlpha_44 + límite del escenario (11-12-2026, escrito por Claude; área: combate, escenario)

El límite del mapa es el cilindro del juego y se dibuja la pared de rombos que lo marca cuando un luchador se acerca.

- **Límite (BtlMove_ClampToStage, btl_char_move.c:1171)**: el juego deja a los dos luchadores dentro de un cilindro de
  radio `BtlStage_GetInnerRadius()` (radio del escenario − 100 del juego = − 10 m, stg_a.c:269) menos el radio del
  luchador; en el Yermo, 110 m. El jugador ya lo usaba; el rival tenía un círculo propio de 15 m
  (`rival.rs`, `RADIO_ESCENARIO = 15.0`) y la raíz de las reacciones y del rival recibían el valor fijo de 55 m
  (`batalla::RADIO_ESCENARIO`). Ahora los tres usan `batalla::radio_limite()` (nueva: radio de las colisiones cargadas
  − 10 m − radio del cuerpo; sin colisiones, 55 m). El recorte del punto de destino de la persecución
  (BtlMove_ClipToRadius con BtlStage_GetInnerRadius, btl_char_move.c:967) usa también el radio interior real.
  Prueba: `rival::pruebas::rival_con_el_limite_del_escenario` (antes acababa en 15 m).
- **Pared de mosaico (EftBound, src/battle/eft_g.c:1093-1475)**: por luchador, una malla de 6 x 4 vértices sobre el
  cilindro (radio interior + radiusAdd), centrada en el rumbo de su nodo 3 y de `arc` radianes de ancho y `height` de
  alto. Se ve cuando el luchador está a menos de `range` (15 m) del borde: `fade = (range − distancia) / range`; el
  alfa de cada vértice cae con su distancia al centro de la malla (`fadeDist`) y late con `|cos(fase)|`
  (fase += phaseRate · 2π por actualización). Apagada en una técnica o con un rush conectado; no se dibuja con el
  luchador oculto ni, fijado, con un rush conectado. Solo los quads que miran a la cámara; por triángulo se quita la
  parte entera de las coordenadas de textura del primer vértice (la textura se repite).
  - Datos: nuevo `e<NN>_pared.bin` (`Scripts/extraccion/export_psp_pared.py` y `ExportarPared` en `BT3Extractor.cs`,
    mismos bytes): entradas 21 (textura, como paquete BT3T con `export_psp_interfaz.paquete` sin cambiarlo), 22
    (color) y 23 (EftBoundParam) del paquete del escenario (archivo 0x171 + escenario). Los escenarios 4 y 27 no
    tienen pared. Solo se exporta el Yermo (los escenarios de `CIELOS`); `huellas.txt` tiene una línea nueva
    (`e00_pared.bin`) y ninguna cambiada.
  - Código: `Logic/src/graficos/pared.rs` (estado y geometría, también en el simulador, 6 pruebas) y
    `Logic/src/graficos/pared_ge.rs` (dibujo en el GE). `main.rs` la carga con las colisiones (`cargar_pared`, búfer y
    mallas en `static`), avanza el estado a 30 Hz (`paso30`, como los demás efectos) y la dibuja tras los efectos.
  - Diferencia: la capa de la tabla de orden (`otZ` = 1) se aproxima como en las partículas (impar = aditiva, el
    alfa por encima de 0x80 en una segunda pasada). El tiempo detenido (BtlScene_IsTimeStopped) no está portado: la
    fase y el desplazamiento de la textura siempre avanzan.
- Probado en PPSSPP a 60 FPS: Goku sin fijar el objetivo y en dash hasta el borde del Yermo; la pared sale delante y el
  luchador se queda en el límite.
- **Silueta del peleador junto a la cámara (comparada con el original en PCSX2)**: el port la ponía (`modelo::CERCA`,
  translúcida azul con contorno) siempre que la cámara entraba en la caja del cuerpo × 2.2. En el original
  BtlObj_UpdateView (btl_obj.c:817) solo hace esa prueba con BTL_OBJ_FLAG_CHECK_NEAR, que BtlFx_UpdateOccludedFlag
  (btl_char_fx.c:1253) pone solo cuando la cámara del luchador choca con el escenario (cam->hit de BtlCam_TraceStage
  en ChrCam_Update, btl_char_cam_modes.c:532) y el luchador no tiene la bandera 0x12D (BtlSuper_SetRushFlags en la
  secuencia del rush, el remate y el atrapado, btl_act_f.c:223; la transformación, BtlAct_TransformC / D,
  btl_act_h_b.c:867 y 982). Ahora `celshading::silueta(dentro, choca, bandera_12d)` (prueba
  `silueta_solo_con_la_camara_chocando_y_sin_la_bandera_12d`), `CamaraJuego::choque` guarda el choque de
  `trazar_suelo` del cuadro y `main.rs` la usa para los dos peleadores (la excepción de la transformación, que antes
  era solo observada, sale ahora de la bandera 0x12D). Diferencia: la cámara propia del rival no se calcula; el rival
  usa el choque de la cámara del jugador.
- **Comparación del Meteor Smash con PCSX2**: `Logic/herramientas/probar_pcsx2.ps1` (nuevo) abre el juego de PS2
  con un estado guardado, envía teclas a su propia ventana (comprueba el foco, cierra el aviso de la Memory Card si
  hay otra instancia abierta), captura con PrintWindow y pausa y avanza cuadros (F11, `fotos:N:C`); `combo:a+b:c`
  mantiene a+b y toca c (L2 + ↑ + △ = `combo:g+w:v`). El mapeo del mando (R2, L2, cruceta, Start, Select) y la tecla
  de avance de cuadro se añadieron a `Documents/PCSX2/inis/PCSX2.ini` (copia en `PCSX2.ini.bak_claude_pared`); el
  estado de Goku SSJ es la ranura 2 (la 1 es del usuario y no se toca). Referencia: 61 capturas cada 8 cuadros de
  60 Hz (8 s, `BT3Assets/capturas/ps2_ms_*.png`); el port en PPSSPP (`port_ms2_*.png`) sigue los mismos planos
  (pose, embestida, golpe al cielo, persecución, patadas, golpe al suelo, patada final) en unos 8.5 s; la única
  diferencia grande era la silueta de arriba.
- **Posición de la víctima en la secuencia de un rush** (comparada con PCSX2 en el Meteor Smash de Goku SSJ; el
  rival salía lejos del atacante, fuera de cuadro o en el suelo en los planos de las patadas):
  - **Sujeción** (`combate/rival.rs` `Rival::sujetar`, `animacion/anim.rs` `nodo_sujecion`, `main.rs`): en la
    secuencia el atacante lleva el flag 0x8B y la víctima el 0x97 (BtlSuper_SetRushFlags, btl_act_f.c:2353 / 2370), y
    cada cuadro BtlChars_UpdateHold (btl_char_ctl_d.c:372, llamado en btl_char_mgr.c:1462 entre la etapa 6 y el
    contacto con el escenario de la etapa 8) desplaza a la víctima para que su nodo `holdNode` coincida con el nodo
    0x34 del atacante. `holdNode` es el nodo del último evento BOBJ_EV_NODE de su animación (atributo bit 34,
    BtlObjAnim_MaskToNode; 3 al empezarla): las cinco animaciones de víctima del Meteor Smash (0x143..0x147 del archivo
    de Goku SSJ) lo ponen en el fotograma 0 con la máscara 0x1000 = nodo 0x2E. Era lo que faltaba: la cadera de esas
    animaciones no se mueve y la raíz del atacante avanza unos 16 m en 0x13F, así que sin sujeción la víctima se
    quedaba en la colocación mientras el atacante se iba. En el port, después del movimiento de raíz del rival y antes
    de `colisionar`. Los dos nodos se leen en el fotograma de este paso con `anim::nodo_en` (solo la cadena de
    antepasados del nodo, `animacion/nodo_cadena.rs`, prueba `origen_del_nodo_por_su_cadena`), no de la pose del
    último dibujo: esa va a 30 Hz (graficos/ritmo_pose.rs) y en el paso en que cambia la animación es la de la
    anterior, así que la víctima llegaba a la posición nueva con uno o dos cuadros de acomodo en cada corte de cámara
    (el original no mezcla: BtlAnim_Play / Request con 0.0 en btl_act_f.c:2147 / 2193 / 2330, y UpdateHold lee las
    matrices recién calculadas en la etapa 6). Sin portar: el flag 0x9B del atacante (técnicas con el bit 0x200000: entonces se mueve el atacante)
    y el 0x34 de la víctima (acerca solo 1 − unkC84). Prueba `sujetar_lleva_el_nodo_de_la_victima_al_del_atacante`.
  - **Adaptación con la tabla de referencia** (`animacion/retarget.rs` `REFERENCIA`, `origen_y_escala`;
    `combate/batalla.rs` `Tec::adapta_con_tabla`, `Victima::tabla`): `chr->unkEE4` es `thr.unk54` (chr + 0xE90 +
    0x54), el bit 0x10000 de la técnica (btl_char_coll_b.c:213 / 965); BtlAnim_Play lo pasa a BtlObjAnim_PlayFrom como
    `useTable`. Con él, BtlObjAnim_Retarget toma como origen la tabla D_002F2420 del ELF (71 × xyz,
    `referenceSkeleton` de extract_battle_data.py; copiada como constante, como `NODO_HUECO` de efectos/emisor.rs) y
    escala la y por la altura de la víctima. El Meteor Smash de Goku SSJ (id 483, flags 0x410000) lo tiene; antes se
    usaba siempre el esqueleto del atacante. Prueba `origen_de_la_tabla_con_el_bit_10000` y
    `victima_con_la_tabla_de_referencia_con_el_bit_10000`.
  - **Altura de la raíz de la víctima contada dos veces**: `Rival::mover_raiz` pone en `pos` la raíz entera de la
    animación de la víctima y el dibujo conserva la traslación vertical del nodo 0 (`anim::huesos` solo anula x / z);
    el jugador ya la restaba (`bat.pos[1] - raiz_y`), el rival no. `Rival` guarda esa altura y `pos_dibujo()` la quita
    en el dibujo, la pelvis (`bat.rival_pelvis`) y la caja de la silueta. En el Meteor Smash no cambia nada (la raíz
    de sus animaciones de víctima es solo de rotación); sí en las técnicas cuya víctima sube con la raíz. Prueba
    `victima_se_dibuja_sin_la_altura_de_la_raiz_dos_veces`.
  - Comparación (`BT3Assets/capturas/port_ms5_*.png` frente a `ps2_ms_*.png`): la víctima vuelve a ir pegada al
    atacante en la embestida, las patadas en el cielo, el puñetazo y la patada final. Queda distinto el encuadre de la
    cámara en la pose inicial y en el paso 0.
- Sin probar: 30 FPS (la herramienta de PPSSPP no lo fuerza).

## RemakePSPAlpha_44 + secuencia de rush (11-12-2026, escrito por Claude; área: combate, técnicas)

Pedido: con Goku (Mid) SSJ, L + ↑ + △ (rush de la ranura 3) se rompía la escena al conectar (cámara descuadrada,
atacante fuera de plano, rival en pose T); arreglar la interpretación de la secuencia para todos los personajes.
Diseño `Docs/port/SECUENCIA_RUSH_DISENO.md`, plan `Docs/port/SECUENCIA_RUSH_PLAN.md`.

- **Tarea 1, adaptación al esqueleto** (`animacion/retarget.rs`, nuevo; también en el simulador):
  `retarget::adaptar` es BtlObjAnim_Retarget (`bobj_a.c:109`, rama `useTable = 0`): en cada nodo con pista de
  traslación y reposo en los dos esqueletos, clave − reposo del atacante, y × (altura víctima / altura atacante),
  + reposo de la víctima. `anim::adaptar_capa` lo aplica al búfer de reproducción (no a la caché);
  `modelo::Cargado::reposos` da BobjBone.rest por id; `batalla::leer_altura_param` lee BobjParam.height
  (`c<pers>_param.bin` +0x04: 1.0 Goku, 0.73 c14, 1.12 c100). Pruebas: `retarget::pruebas::*` (4). `cargo test`: 200.
- **Tarea 2, víctima sobre el origen común** (`combate/batalla.rs`, `combate/rival.rs`, `main.rs`, simulador):
  `Batalla::victima` devuelve `batalla::Victima { anim, f, origen, yaw }` (la colocación común `seq_base` /
  `seq_yaw`). `Rival::paso` en la secuencia toma ese rumbo (antes miraba al jugador) y guarda el origen;
  `Rival::mover_raiz` en `Victima` coloca origen + raíz entera girada, (x, −y, −z) × 0.1, sin bajar de su suelo, sin la
  separación de 0.9 ni el radio (BtlChar_PlaceRelative + BtlChar_ObjToPose con el flag 0x40). `colocar_secuencia` ya no
  arrastra al rival (fuera `seq_opp`) ni recorta el radio del atacante; `main.rs` ya no copia `riv.pos = bat.opp` en
  la secuencia. Pruebas: `rival::pruebas::*` (4), `secuencia_no_mueve_opp`, `secuencia_sin_limite_de_radio`,
  `victima_a_30_fps`. `cargo test`: 206.
- **Tarea 3, la víctima reproduce la animación del atacante** (`main.rs`): con el rival en `Victima` y el flag
  0x20000000 de la animación (BtlAnim_Play, `btl_char_status_anim.c:96`), `rmov` se abre del archivo del **jugador**
  y se adapta al esqueleto del rival (`adaptar_capa` con los reposos de los dos y BobjParam.height rival / jugador,
  leídos al cargar cada personaje). `rmov_atacante` marca de qué archivo salió el búfer: con el mismo id en los dos
  archivos se vuelve a abrir al cambiar de archivo (también en el camino de la IA). PPSSPP (fotos en
  `BT3Assets/capturas/rush_t3_*.png` y `rush_t3b_*.png`, no se comparten): Goku (Mid) SSJ contra Goku (Mid) y
  Goku (GT) SSJ4 (altura 0.85) contra Goku (GT) (0.48), L + ↑ + △: el rival ya no sale en pose T, hace la pose de
  víctima de cada paso a su escala, y en los pasos 0 y 3 los cuerpos encajan. El encuadre de la cámara aún se va en
  los pasos 1 y 2 (falta la colocación del escenario: etapa 2). OSD `C` como antes del rush. Paso 0: sin salto
  visible al conectar, se deja con la colocación común. Una corrección de paso: la prueba `la_tecnica_oscurece_el_escenario`
  había quedado dentro de un comentario al añadir las de la tarea 2; vuelve a ser prueba (`cargo test`: 207).
- **Tarea 4, con «Oponente agresivo» la IA suelta al rival** (`rival.rs`, `main.rs`, simulador): `empezar_victima`
  recibe la ranura y, en el mismo paso del evento, pone `Victima` con la animación del paso 0 de la víctima
  (0x105 + (ranura − 2) × 0x22 + 0x1C, BtlAct_SuperRushSequenceHandler), velocidad a cero y la cuenta de animaciones
  subida (BtlAnim_Play); `Cpu::vigilar` ve el cambio y deja de mover al rival, y `Cpu::recuperar` lo retoma al volver a
  neutral (no si murió). Pruebas: `la_ia_suelta_al_rival_en_la_secuencia`, `la_ia_recupera_al_acabar_la_secuencia`,
  `rival_muerto_en_la_secuencia_no_vuelve_a_la_ia` (`cargo test`: 210). En PPSSPP contra la IA el rush no llegó a
  conectar en tres intentos (la IA encadena combos); pendiente repetir la foto a mano. `LANZAMIENTO_HABILIDADES.md`
  §6 actualizado.
- **Tarea 5, investigación de `place[]`** (`Scripts/extraccion/ver_lugar.py`, solo lectura; hallazgos en
  `SECUENCIA_RUSH_DISENO.md` §11): la tabla de colocación de la ranura r es la entrada r + 1 del archivo de técnicas
  del personaje (`0x590 + chara × 10 + 9`), palabra 3; el punto del escenario es el primer `StgPlace` del archivo
  `0x171 + escenario`. Hay desplazamientos distintos de cero y las coordenadas siguen la convención que el port ya usa.
- **Tarea 6, exportador nuevo de lugares** (`export_psp_lugar.py` y `ExportarLugar` / `ExportarEscenariosLugar` nuevas
  en `BT3Extractor.cs`; las demás funciones no cambian): `c<pers>_lugar.bin` ("LUGR" v1, 8660 bytes) y
  `escenarios_lugar.bin` ("ESLG" v1, 884 bytes; los 36 escenarios tienen lugar). Python y C# dan el mismo SHA-256.
  Se llaman desde `exportar_todo.py`, `exportar_todo.sh` y `exportar_personajes.sh`. `huellas.txt`: 162 líneas nuevas
  añadidas al final, ninguna existente cambia. Ojo, ya pasaba antes de este cambio: `comun_eft.bin` y `tr_eft.bin` no
  coinciden con su huella con el extractor anterior ni con el nuevo, con el mismo AFS (aviso para quien lleve los
  efectos; no se tocan).
- **Tarea 7, colocación de cada paso** (`Logic/src/combate/lugar.rs` nuevo; `batalla.rs`: `lugar_paso`, `seq_unk50`,
  `colocar_secuencia`; `main.rs`: `llenar_lugar`; `ang` de `batalla.rs` pasa a `pub`): al empezar cada paso con
  nivel != 0 o la flag 0x800 de la técnica (thr.unk50), la pareja se coloca en el punto del escenario caído al suelo
  más el desplazamiento de place[] del atacante, con el rumbo del punto hacia su target más el de la tabla
  (BtlChar_RequestPlaceRelative / BtlChar_PlaceRelative, BtlStage_GetPlace, Stg_CalcYaw). Rumbo del port = −rumbo del
  juego. Se precalcula al cargar el escenario (con colisiones) o al cambiar la forma del jugador; sin los archivos o
  sin escenario, todo sigue como en la etapa 1. 7 pruebas nuevas (217 en total); EBOOT compila. PPSSPP 60 FPS, Goku
  (Mid) SSJ en Wasteland (`rush_t7d_*.png`) y Goku (GT) SSJ4 (`rush_t7_*.png`, `rush_t7b_*.png`): los cinco pasos sin
  pose T, la pareja en cuadro casi todo el tiempo. Sin probar en PPSSPP: un segundo escenario, 30 FPS y contra la IA.
- **Revisión final**: al colocar un paso, el atacante también gira (`yaw` y `rumbo` = rumbo de la colocación, como
  rot.y en BtlChar_Place); antes el cuerpo seguía mirando hacia donde conectó. Prueba `colocar_gira_al_atacante`
  (218 en total); `rush_t7e_*.png`. Pendientes menores: con IA la víctima tarda un paso en sincronizarse al conectar;
  la cámara de lucha puede apuntar un paso a la posición vieja de la víctima; suelo no encontrado bajo el punto = 0.

## RemakePSPAlpha_44 + escenarios: exportar todo (09-12-2026, escrito por Claude; área: escenarios)

Pedido: exportar al juego todos los mapas y todos los personajes, sin que se vean rotos; los efectos de técnicas que
aún no se exportan se registran (no se toca el exportador de efectos). Diseño `Docs/port/EXPORTAR_TODO_DISENO.md`,
plan `Docs/port/EXPORTAR_TODO_PLAN.md`.

- **Índices en la Memory Stick** (en vez de listas fijas en el código): `assets/roster.bin` ("BT3R": personajes,
  formas, máscara de trajes) y `assets/escenarios.bin` ("BT3E": número, banderas cielo / terreno / colisión, bytes de
  la reserva, nombre del disco). `modelo::cargar_indice`, `escenario::cargar_indice` y `cielo::cargar_indice` los leen
  al arrancar; si faltan o están mal, se usan las listas de antes (`*_RESPALDO`). Lo que falló al exportar no entra.
- **Menú paginado** (`interfaz/indices.rs`: `pagina` / `linea`, 26 por página, "< Anterior" / "Siguiente >") en
  Personaje, Elegir mapa y Cielo. Elegir un escenario del juego pone su cielo.
- **Reserva del escenario al cargarlo** (`graficos/reserva_esc.rs`, nuevo): un bloque de la partición de usuario a la
  medida del escenario (terreno + árboles + cielo + colisión), repartido en trozos; se libera tras `esperar_ge()` al
  cambiar. Sustituye los `static` fijos de `escenario.rs`, `cielo.rs` y `colision.rs` (~3,5 MB siempre ocupados): sin
  escenario la RAM baja de ~12,3 MB a 9465 KB. Tope `TOPE_ESCENARIO` = 12 MB (24 MB de la PSP-1000 − 9465 KB − peor
  par de voces − 1 MB). Probado: 20 cambios seguidos vuelven a la RAM del principio.
- **Seam** (vértices de dos huesos, 73 modelos): BT3M v3 en `export_psp_model.py` y en `BT3Extractor.exe`; el port
  ya los dibujaba (`graficos/seam.rs`).
- **Exportadores**: `Scripts/extraccion/exportar_todo.py` + `Scripts/exportar_psp/exportar_todo.sh` (todo el plantel
  del selector del juego y los escenarios 0–34, con su banco de voz; quita lo que no cabe en la memoria del port,
  `limites_psp.py`); `informe_efectos.py` → `Docs/port/EFECTOS_FALTANTES.md`; informe en
  `Docs/port/INFORME_EXPORTACION.md`. `BT3Extractor.exe` exporta ahora todo el plantel (2509 archivos, huellas nuevas
  añadidas sin cambiar ninguna de las 124 de antes); sus funciones `Exportar*` protegidas no cambian.
- **Arreglos de la cadena del mapa** (nuestra zona): `export_psp_mapa.vertice` acota el color también por debajo de 0
  (9 escenarios fallaban); `bt3tex.texture(rellenar=True)`, solo como segundo intento desde `export_psp_cielo.textura`,
  rellena los texeles que la subida no cubre (una textura 16×16 de e13 y e34) y avisa. e00 sale igual que antes.
- **Más de 64 texturas** (e04, e08, e12, e17, e27: 71..100): `texpack.rs` (zona de efectos) no carga más de 64 por
  paquete, así que `export_psp_mapa.paquetes` parte el paquete en `e<NN>_mapa_tex.bin` (las 64 primeras) y
  `e<NN>_mapa_tex2.bin` (el resto), y `escenario.rs` (`Texturas`, `MAX_TEX_PAQUETE`) carga los dos y traduce la
  entrada i a la i % 64 del paquete i / 64. Con 64 o menos sale el mismo archivo de antes (e00 = huella).
  `MAX_CLAVES` (pares grupo–textura) sube de 64 a 128 (e08 usa 100); el exportador comprueba los dos límites.
- **Medida**: `main.rs` escribe en `registro.txt` una línea "rendimiento <escenario>: FPS .. Map .. C .. RAM .." 360
  cuadros después de cargar un escenario; `Logic/herramientas/probar_escenarios.ps1` la recoge para cada escenario →
  `Docs/escenarios/RENDIMIENTO_ESCENARIOS.md`; `probar_formas.ps1` carga cada forma y traje y lanza sus técnicas
  (resistencia). Guion de la PSP real: `Docs/port/GUION_PSP_REAL.md`.
- Fuera por memoria (no por fallo): 5 formas con animaciones > `ARENA_ANIM` (c69, c70, c139, c154, c158; ver el informe).
- **Prueba: ritmo de la pose** (`graficos/ritmo_pose.rs`, `main.rs` `RITMO_POSE`, por defecto `Siempre` = como antes): la pose
  de cada peleador para el dibujo se recalcula a 30 FPS hasta 50 m de la cámara y a 20 FPS más lejos (`Dinamico`) o
  a 20 siempre (`Fijo20`); el tiempo de la animación sigue en los pasos de 60 Hz y el fundido del jugador avanza en
  los cuadros saltados (`anim::avanzar_fundido`). La línea "rendimiento" da ahora la media de 120 cuadros. e08 en
  PPSSPP: P 738 → 371 µs (Dinamico) / 245 µs (Fijo20); C 8142 → 7768 / 7650 µs.
- **Opciones del menú principal (activas por defecto)**: "Animacion PJ: 30 - 20 dinamico" (jugador a 30 FPS fijos, rival
  a 30 / 20 según la distancia a la cámara, `ritmo_pose::intervalos_pj`) y "Animacion efectos: 30 FPS" (los efectos ya
  avanzaban a 30 Hz con `paso30`; ahora el cuadro sin paso de 30 Hz repite con `sceGuCallList` la lista de llamada
  grabada en el anterior, dos listas alternas `LISTAS_EF` de 256 KB, `ritmo_pose::Efectos`). RAM +512 KB. Línea nueva
  "rendimiento carga" (media de los 120 primeros cuadros de carga de ki). e08 cargando ki en PPSSPP: C 8675 (las dos
  apagadas) → 8298 (solo PJ) → 8193 µs (las dos).
- **Pose a 30 Hz en fase con el juego** (2026-12-10, `Docs/port/POSE_30HZ_DISENO.md`): "Animacion PJ" ya no usa el reloj;
  la pose se recalcula en los cuadros con paso de 30 Hz (`paso30`, como BtlAnim_Advance del original) y el rival a
  más de 50 m cada 3 pasos de 60 Hz (`ritmo_pose::{Ritmo, ritmos_pj, Pose}`, `modelo::RECALCULAR`); a 30 FPS, cada
  cuadro; al cambiar de modelo o entrar en batalla, ya. e08: P 375 µs, C 7773 (reposo) / 8197 (carga), como antes.
- **Cel shading de los peleadores** (2026-12-10, diseño `Docs/port/CELSHADING_DISENO.md`, plan
  `Docs/port/CELSHADING_PLAN.md`; opciones del menú "Sombra cel" y "Contorno", por defecto Sí):
  - Archivo nuevo por modelo `c<N>_n<T>_sombra.bin` ("BT3S", `Scripts/extraccion/export_psp_sombra.py`, llamado por
    `exportar_todo.py` y `exportar_personajes.sh`): normales por vértice, paletas de sombra del modelo (entradas
    `clutFirst..+clutCount`, la de cada lote por `tbpOfs` = `cbp` de su `tex0b`) y la rampa común (textura 0 del
    archivo de luz, archivo común 2). Los `c<N>_n<T>.bin` no cambian (huellas). Se carga en la arena tras el BT3M; si
    falta o no corresponde, el modelo se dibuja como antes.
  - Sombra (`graficos/modelo.rs` `sombra_*`, ObjDraw_SetLight de `sys/gfxm_d_c.c`): segunda pasada de cada lote con
    la rampa por mapeo de entorno del GE (u = (1 + N·(−L)) / 2) y la paleta del lote, restada (Cd − Cs), sin escribir
    profundidad ni alfa. Luz de batalla desde la pelvis hacia la cámara desviada 0.7 (al lado izquierdo de la pantalla
    del port, comprobado contra la captura de PS2); fuera de batalla la luz fija del juego. Seam con normales con piel
    en la CPU (`celshading::piel_normal`).
  - Contorno (`graficos/celshading_ge.rs`, ObjOutline_Draw de `sys/gfxm_a.c`): cada peleador deja su número en el
    alfa del cuadro (stencil; jugador 0x40, rival 0x80, nada 0, ordenados como la tabla del original); la pasada,
    tras los dos peleadores, dibuja el cuadro sobre sí mismo como textura 8888 desplazado ±1 px y resta 0x64 donde el
    vecino tiene menos valor. Al final el alfa vuelve a 0 (el HUD lo usa). La lectura T8 del alfa del plan no la
    reproduce PPSSPP; la de 8888 sí.
  - e08 en PPSSPP (`probar_escenarios.ps1 -Desde 8 -Hasta 8`), No → Sí: reposo FPS 60 / 60, C 7781 → 7983 µs,
    G 2411 → 4860 µs; carga de ki FPS 60 / 60, C 8187 → 8410 µs, G 2429 → 4878 µs. El GE casi dobla su tiempo (la
    pasada de la sombra repite los vértices con piel); falta medirlo en la PSP real.
  - PSP real (foto del usuario, escenario de la ciudad, los dos al lado): FPS 14, G 75134 µs (antes del cel shading
    el GE iba a ~17,7 ms). El contorno recorría los 480 x 272 enteros 8 veces leyendo el cuadro como textura sin
    tiras. Ahora (mismo día): cada peleador guarda al cargar una esfera de vértices por pareja de huesos de sus lotes
    (`modelo::esferas`); al dibujarlo se proyectan con la pose y las matrices del GE (`celshading::rect_pantalla`,
    probada) y el contorno solo recorre ese rectángulo (`modelo::RECT`), en tiras de 64 px (caché de texturas, como
    el ejemplo "blit" del pspsdk); el alfa se limpia en la misma limpieza del cuadro y, al final, solo en esos
    rectángulos. En PPSSPP (Yermo) los rectángulos son 132 x 180 y 48 x 65 px (~1/5 de la pantalla) y el contorno
    sale igual. Falta la medida en la PSP real.
  - Menú: "Cel shading" se separa en "Sombra cel" y "Contorno" (los dos Sí por defecto), para medir cada uno.
- **Peleadores en tiras de triángulos al cargar** (`Docs/port/TIRAS_DISENO.md`, `TIRAS_PLAN.md`; etapa 1, pedido del
  usuario del 10-12-2026): en la PSP real el GE tarda ~17 ms solo con los dos peleadores (fotos del usuario: sin
  escenario G 17381 µs, 58 FPS). El exportador desenrolla las tiras del PS2 en triángulos sueltos;
  `graficos/tiras.rs` (nuevo, probado en el simulador, 9 pruebas) las rehace y `modelo::a_tiras` lo aplica al cargar
  a los vértices del lote y, con el mismo orden, a los de su sombra (BT3S), y corrige las dos tablas; `dibujar` y
  `sombra_lote` usan `TriangleStrip` en esos lotes y el peleador se dibuja siempre sin culling (las tiras cambian el
  giro). Mismos triángulos, mismos vértices: ningún cambio en pantalla (PPSSPP: Goku (Early) en pelea y Goku (Mid)
  dañado, con sombra y contorno, iguales).
  - Ahorro medido menor del esperado: c0_n0 10113 -> 7347 vértices (−27 %), Goku (Mid) dañado 10737 -> 7905. Las
    tiras del PS2 son cortas (la mitad de un solo triángulo) y la malla está muy cortada (3515 vértices distintos
    para 3371 triángulos): ni rehaciéndolas por vecindad se baja de ~0.72. Lotes de más de 2048 vértices quedan en
    lista.
  - Medido en la PSP real (fotos del usuario, Goku (Early)): sin escenario G 17384 µs y 58 FPS, igual que antes con
    27 % más vértices: el GE de los peleadores no está limitado por los vértices; la etapa 2 no se hace. La
    conversión se queda (no cuesta por cuadro); su búfer de trabajo ya no es estático: es la parte libre de la
    arena del modelo (el "Heap" del debug) solo durante la carga; un lote que no cabe queda en lista.
- **Opción "Diag GE" del menú principal** (`interfaz/menu.rs` `DIAG_GE`, pedido del usuario del 10-12-2026): Todo /
  Sin peleadores / Sin cielo / Sin HUD / Sin efectos / Solo peleadores (sin cielo, HUD ni efectos), para ver en la
  PSP real qué parte se lleva el tiempo G del OSD (el escenario se quita en el menú Mapa). Solo quita llamadas de
  dibujo en `main.rs` y `modelo::dibujar` (`modelo::DIBUJAR`; la pose y las manos del agarre se siguen calculando);
  la lógica y los pasos de 30 Hz no cambian (el HUD congela su animación mientras no se dibuja). PPSSPP: en pelea sin
  peleadores G 3407 -> 818 µs.
  - PSP real (Goku Early contra Goku Early, sin escenario): Todo G ~17800 µs a 57 FPS; sin peleadores 8080; sin cielo
    14207; sin HUD 15252; solo peleadores 12179. Los peleadores se llevan ~9.7 ms, el cielo ~3.5 ms, el HUD ~2.5 ms.
  - Séptimo valor "Peleadores recortados": los peleadores se dibujan con el recorte del GE en 1 píxel (transforma los
    vértices pero casi no rellena); la diferencia con "Todo" es el coste de rellenar sus píxeles. rust-psp guarda el
    recorte por contexto y la lista del cuadro (Send) no lo tenía activado: se activa con `sceGuEnable(ScissorTest)`
    antes de usarlo (si no, `sceGuScissor` no manda nada). PPSSPP: peleadores invisibles, el resto igual.
  - PSP real con "Peleadores recortados": G 17220 -> 13033 µs. Los peleadores (~9.1 ms) se reparten en ~4.2 ms de
    relleno (base + sombra), ~1.4 ms de contorno y ~3.6 ms de leer y transformar vértices.
- **Vértices de los peleadores a 16 bits al cargar** (`graficos/vertices16.rs`, `modelo::a_16`, pedido del usuario del
  10-12-2026; optimización del port, no del juego). Tras `a_tiras` y `esferas` (que leen los de 28 B), cada lote pasa
  en su sitio de 28 B (pesos, uv, posición en f32) a 14 B (pesos y uv u16, posición s16) y su sombra de 32 B a 16 B
  (pesos u16, normal y posición s16). Los parámetros del lote (5 f32) van en el hueco que queda tras sus vértices: `k`
  (la posición más lejana del lote, mínimo 1) se multiplica en las dos matrices de hueso del lote (`escalada`) y el
  uv lleva `sceGuTexScale` / `sceGuTexOffset` por lote (los uv del disco van de -1 a 3 y el u16 solo cubre [0, 2)). La
  normal de la sombra se guarda dividida por `k`, así vuelve a la original con las matrices escaladas, normalice el GE
  o no. Lotes de menos de 2 vértices quedan con 0 en las dos tablas. Error: posición ≤ k/65536 (en los 698 modelos la
  posición más lejana es 109), uv ≤ 1/14000 de su rango. Goku (Early): 440820 -> 220410 bytes de vértices.
  PPSSPP: igual a la vista. Pruebas: `vertices16::pruebas` (ida y vuelta de base y sombra, uv fuera de [0, 2),
  lote sin sitio).
  - PSP real (misma pelea, sin escenario, Diag GE "Todo"): G 17220 -> 16064 µs (-1.16 ms), 57 -> 60 FPS; igual a
    la vista.
- **Menos trabajo del GE en peleadores, cielo y HUD** (`Docs/port/RELLENO_PLAN.md`, pedido del usuario del 10-12-2026;
  optimización del port, no del juego; la imagen es la misma). Piezas puras en `graficos/estado_ge.rs` (con pruebas):
  `Cache` (última textura / paleta puesta en el GE), `reordenable` / `reordenar` (swizzle de 16 B × 8 filas, como
  `texpack`) y `Caja` (rectángulo de pantalla del HUD).
  - Peleadores (`modelo.rs`): las texturas T4 del BT3M se reordenan al cargar (`a_swizzle`, bit por textura en `swz`,
    indicador en `sceGuTexMode` de los lotes y de la seam; una textura cuyos píxeles se solapan con los de otra queda
    lineal, `estado_ge::reordenables`; Goku: 13 de 13); la pasada base solo carga paleta /
    textura y vacía la caché de texturas cuando cambia la textura del lote, y la sombra solo carga su paleta de 256
    colores cuando cambia.
  - Cielo (`cielo.rs`): `tex.usar` solo cuando cambia (entrada, paleta) entre tramos; la capa de nubes lleva prueba de
    alfa > 0 (antes ninguna): con SrcAlpha / 1 - SrcAlpha un texel de alfa 0 no cambia el píxel y el alfa de la
    pantalla no se escribe (PixelMask de main.rs).
  - HUD (`hud.rs`): la limpieza de la máscara de cada lado (HudGfx_ClearAlpha, antes de pantalla entera) se hace en el
    rectángulo que cubrió ese lado el cuadro anterior + 10 px; sin rectángulo (primer cuadro, lado que vuelve a verse)
    o con el contorno apagado (el 3D escribe entonces su alfa en toda la pantalla), pantalla entera. Los sprites solo recargan textura / paleta cuando cambian.
  - PPSSPP (misma pelea, Diag GE "Todo", 3 capturas): G 3512 / 3512 / 3512 -> 3502 / 3501 / 3498 µs, "Lis" del OSD
    73 -> 64; igual a la vista. PPSSPP casi no cuenta el relleno de píxeles.
  - PSP real (misma pelea, sin escenario, Diag GE "Todo"): G 16064 -> ~13000 µs (-3 ms), 60 FPS; igual a la vista
    (HUD, blast con máscara, cielo, peleadores). Con escenario: G ~17400, 59 FPS (sin medida anterior con la que
    comparar).
- **Cel shading en todos los personajes y en los SSJ** (pedido del usuario del 10-12-2026: "solo funciona con goku en
  fase base"). Dos causas:
  - Solo había 42 archivos `c<N>_n<T>_sombra.bin` (Goku Early / Mid / SSJ y Gohan Mid / SSJ / SSJ2): la exportación
    completa (`exportar_todo.py`, 09-12) es anterior al paso de la sombra. Se exportaron los BT3S de los 698 modelos
    con `export_psp_sombra.py` (206 MB). No caben en la arena de 1 MB con su modelo solo los 4 trajes de c153
    (678752 + 613312 B): el port los dibuja sin sombra ("sombra: no cabe en la arena").
  - Los SSJ (flag 0x1000000 del pmdl +0x0C, ObjDrawModel.flags: c2, c4, c5, c15, c16…) en batalla no usan la luz de
    la pelvis hacia la cámara sino la de la cámara (`ObjDraw_SetLight`, sys/gfxm_d_c.c: columna 2 de world2view2 =
    hacia donde mira, view2clip +[2][2] > 0). Sus paletas solo restan en los índices bajos de la rampa (u > ~0.7), así
    que con la otra luz solo se oscurecía la espalda y no se veía nada. El exportador guarda ahora los flags del
    modelo en +0x28 de la cabecera BT3S (antes relleno a 0, sigue siendo la versión 1; archivos viejos = 0);
    `Sombra::luz_camara`, `Cargado::luz_camara` y `celshading::luz_camara(ojo, mira)` (con pruebas); main.rs elige
    esa luz en batalla para esos modelos. Fuera de batalla (visor del menú) sigue la luz fija.
  - PPSSPP: Goku (Mid) -> SSJ en batalla: antes sin sombra, ahora centro oscurecido y borde claro; Kid Gohan (c13,
    antes sin BT3S) con sombra.
- **Silueta translúcida con la cámara dentro del peleador** (pedido del usuario del 10-12-2026, `Errores actuales/1.png`:
  "al estar muy cerca del peleador el juego lo reemplaza por un color plano manteniendo las outlines"). Original:
  `BtlObj_UpdateView` (battle/btl_obj.c:818) pone `BTL_OBJ_FLAG_PASS2` si la cámara está dentro de la caja del cuerpo
  (`body->box`) con los semiejes × 2.2; con ese flag `ObjDraw_SetLight` cae en la rama final (FRAME con máscara
  0xFFFFFF, ZBUF sin escritura: solo alfa), `ObjDraw_AddClutPass` deja el alfa 0xF4 + param[3] y `GfxAlphaKey_Draw`
  (sys/gfxm_b.c) pinta encima la entrada de su CLUT (0x3F 0x3F 0xFF, alfa 0x30) antes del contorno. Port:
  - `Caja::camara_dentro` (combate/colision_golpe.rs) y `celshading::color_silueta` (tabla de GfxAlphaKey_BuildClut),
    con pruebas.
  - main.rs: tras dibujar los dos peleadores, `contacto::cuerpo_de` de cada uno y el ojo de la cámara × 10 dan
    `modelo::CERCA` para el cuadro siguiente (un cuadro de retraso); fuera de batalla, false.
  - `modelo::dibujar` con CERCA: sin la rampa, máscara de píxel 0x00FFFFFF (solo stencil) y sin escribir profundidad.
  - `celshading_ge::contorno` recibe CERCA: antes del contorno, sprite del color de la silueta sobre el rectángulo del
    peleador con el stencil igual a su número. Se llama también con el contorno apagado si hay silueta.
  - Comprobado en PPSSPP forzando CERCA del jugador (compilación temporal, quitada): silueta azul translúcida con el
    contorno, fondo visible detrás. No se pudo provocar la cámara dentro del cuerpo solo con teclas.
  - Punto 1 de la misma lista (alternancia de brillo de las barras de ki y del número del blast): el port ya lo hace
    (HudGauge_UpdateKiLamps / UpdateBlast, rampas de 1 s); solo se ve con el ki lleno y la reserva de blast llena
    (~95 s de espera en PPSSPP desde el inicio). Sin cambios.
- **Andar cerca (0xE) deja el rumbo hacia el rival** (pedido del usuario del 10-12-2026, `Errores actuales/3.txt`:
  al volver del modo lejano al cercano el peleador seguía mirando hacia donde miraba en el modo lejano). Original:
  `BtlAct_CloseMoveHandler` (battle/btl_act_d.c:584) llama a `BtlMove_Step(chr, 2, 2, ...)`; `BtlMove_TurnYaw` modo 2
  con tope π (battle/btl_char_move.c:397) pone el rumbo hacia el rival al instante si hay objetivo (flag 5), y el
  neutral (`BtlMove_Step(6, 6, 7)`, modo 6 = mantener) conserva ese rumbo. El port solo giraba el modelo hacia el rival
  y dejaba `rumbo` con el valor del modo lejano, así que al soltar el stick el neutral volvía a esa dirección vieja.
  - batalla.rs, `Accion::AndarCerca`: con `fijado`, `rumbo = yaw_rival` y el modelo gira hacia `rumbo`.
  - Prueba `batalla::pruebas::andar_cerca_deja_el_rumbo_hacia_el_rival` (primer módulo de pruebas de batalla.rs).
  - Comprobado en PPSSPP: alejarse, volver, paso lateral a cada lado y soltar; en 0xE y en neutral mira al rival.
- **Efectos encima de los dos peleadores y de su contorno** (pedido del usuario del 10-12-2026,
  `Errores actuales/2.png`, punto 4: "el oponente se dibuja por encima del resplandor de la habilidad"). Original:
  `BtlObjDraw_Draw` (sys/gfxm_d_b.c) dibuja los modelos de todos los objetos y luego `BtlObj_BeginDraw`
  (battle/btl_obj.c:1041: GfxAlphaKey, contorno, brillo); los efectos se dibujan después, desde `Battle_Draw`. El
  port dibujaba los efectos (rayo, resplandor, aura, partículas) dentro del bloque del jugador, antes del rival y del
  contorno; el resplandor no escribe profundidad, así que el rival y los contornos quedaban encima.
  - main.rs: el rival se dibuja antes que el jugador; el contorno (`celshading_ge::contorno`) va justo tras el modelo
    del jugador, antes de los efectos (`contorno_hecho`; si el jugador no se dibuja, se hace en el sitio de antes).
    Los nodos de cada lado se guardan aparte (`anim::nodo_pos` / `nodo_pos_rival`), así que el orden no cambia los
    datos del aura ni de los golpes.
  - El cálculo de `modelo::CERCA` y el registro DIAG_CONTACTO salen del bloque del rival a un bloque propio tras los
    dos dibujos (siguen usando las poses de este cuadro).
  - Comprobado en PPSSPP (L cargado + △, ranura 2): el rival y su contorno quedan bajo el resplandor; FPS 60, G sin
    cambio apreciable (~3.5 ms).
- **Oscurecimiento del escenario en las técnicas** (pedido del usuario del 10-12-2026, `Errores actuales/2.png`,
  punto 1: "falta el oscurecimiento"). Original: los manejadores de técnica de battle/btl_act_f.c levantan el bit de
  efecto 0x10 en cada actualización (la secuencia de un rush, el 0x11 con el atributo de animación 0x200);
  `BtlFx_UpdateStageFxRequest` lo pasa a 0x12 si la técnica no tiene el bit 31 de flagsA, y `BtlFx_UpdateStageFx`
  (battle/btl_char_fx_c.c:533) enciende / apaga la ranura 0 de StgTint con 0.2 s (`StgTint_Start`, battle/stg_c.c):
  negro de alfa 0 a 100 / 128, rampa lineal de 6 actualizaciones de 30 Hz (sys/ramp.c) que al darse la vuelta sale
  del color actual. `StgTint_DrawBack` lo pinta en `StgFx_DrawPre`, tras el escenario y antes de los peleadores
  (battle/battle.c:252), así que solo se oscurece el escenario.
  - graficos/tinte.rs (nuevo): `Tinte` (rampa y color), con pruebas; en el simulador.
  - batalla.rs: `Batalla::oscurece_escena` (bit 0x12), con prueba.
  - main.rs: `tinte_esc.paso` en cada paso de 30 Hz con el jugador o el oponente con IA (no avanza en pausa) y el
    rectángulo negro tras el escenario.
  - Sin la sección de tinte del escenario (`BtlStage_GetList80`, no exportada): siempre los colores por defecto.
  - Comprobado en PPSSPP (L + △): el escenario se oscurece durante la técnica y vuelve al acabar; FPS 60.
- **Las técnicas cargables no mueven la cámara** (pedido del usuario del 10-12-2026, `Errores actuales/2.png`,
  punto 2: "en ciertas habilidades … no mueve la cámara en absoluto quedándose donde estaba antes"). Original:
  `BtlAct_SuperChargeHandler` (acciones 0x10F..0x111, tipo 2; battle/btl_act_f.c:1067) no llama a
  `BtlSuper_RequestCut`, a diferencia de SuperBeam / WarpBeam / LongBeam / Repeat y los rush, así que no hay corte y
  la cámara de seguimiento sigue. El port pedía el corte de la ranura en todas.
  - batalla.rs: `Batalla::corte_tecnica` (qué corte pide la técnica al empezar; ninguno en las cargables), con
    prueba; en la Ultimate cargable, tras la pose (corte 3) no se pide el corte 2.
  - Comprobado en PPSSPP (Goku, L + △, ranura 2 cargable): la cámara se queda detrás del luchador durante la carga
    y el disparo; FPS 60.
- **El rayo pega por golpes y vuelve a avanzar si el rival sale** (pedido del usuario del 10-12-2026,
  `Errores actuales/2.png`, punto 3). Original: `EftDet_FighterPass` (battle/eft_det_a.c:936) prueba el registro
  del rayo contra el rival en cada actualización; con `EftHitDef.maxHits` > 0 (super +0x9C, `EftShot_BuildParam`)
  `EftDet_HitFighterMulti` cuenta las actualizaciones en contacto y da un golpe al tocar y otro cada `+0x0B`
  (super +0x9F) actualizaciones, hasta maxHits + 1; después solo contacto. `EftHit_MarkLastHit` marca el último
  (hit flag 0x10: reacción alt y empuje en `BtlColl_HitByRush` / `BtlColl_ApplyRushHit`); los demás llevan la
  reacción normal. El daño de cada golpe es el total entre `BtlSuper_GetHitCount`. `EftBlast_PostUpdate`
  (battle/eft_j.c:1435): con contacto la cabeza se queda en el punto (flag 0x20); sin él la flag se borra y la
  cabeza sigue avanzando desde ahí. Antes el port aplicaba todos los golpes al tocar y dejaba el rayo clavado.
  - batalla.rs: `Tec::max_golpes` / `Tec::intervalo`; `Proyectil` cuenta golpes y contacto; `rayo_del_efecto`
    vuelve a probar el contacto en cada actualización de 30 Hz y suelta el rayo si el rival ya no está;
    `golpe_rayo` (los golpes) y `toca_rival`. `Evento::ImpactoTec` lleva cuántos golpes (0 = todos, en los disparos
    sin efecto y el dash) y si es el fuerte. Dos pruebas.
  - rival.rs: `impacto_tecnica` con `veces` y `fuerte` (sin el flag 0x10: reacción +0x141 y sin empuje).
  - main.rs y el simulador: los llamadores.
  - No portado: el flag 0x20 de la definición (cada golpe fuerte).
  - Comprobado en PPSSPP (Goku, ranura 2: 5 / 3): el daño sube golpe a golpe (1150 cada uno) mientras dura el
    contacto; FPS 60.
- **Sombra de los peleadores en el suelo** (pedido del usuario del 10-12-2026, `Errores actuales/1.png`, "Sombra").
  Original: `ObjShadow_*` (sys/gfxm_e_b.c). El modelo se dibuja visto desde arriba en una página de 256 x 256,
  aplastado a lo largo del vector medio de la luz (`ObjShadow_MakePlaneMtx`; `BtlObjLight_SetDir`:
  normalizar(dir + (0, -1.6, 0))). La página se proyecta sobre los triángulos del suelo bajo el peleador
  (`StgShadow_Collect`). Color y alfa salen de la luz del escenario (`BtlObj_UpdateAll`:
  `BtlStage_GetLightVecB` = StgDataA +0x1C, segundo vector; colores = StgDataA +0x7C, bytes 8..11) × la fuerza
  por altura (`StgShadow_CalcAlpha`: 1 hasta 20 unidades, 0 a 50). Mezcla `ObjGs_AddShadowTexEnv`, ALPHA 0x44:
  suelo × (1 − a) + color × a. Datos de e00 (PZS3US1.AFS id 0x171): dir (-0.287, 0.094, -0.953) y color
  (0, 0, 32, α 32), así que el suelo queda al 75 % con un poco de azul.
  - Port: la variante plana del propio juego (`ObjShadow_BeginFlat`, flag 0x20000000) con el color y la mezcla
    del camino con página. Los lotes del modelo con la misma pose, la matriz del modelo aplastada sobre el plano
    del suelo bajo el peleador (+3 cm, por la profundidad de 16 bits) y sin textura. Mezcla fija (Fix, Fix).
    El stencil (alfa del cuadro) hace de página: solo pinta donde el alfa es 0, cada píxel se oscurece una vez
    y nunca sobre un peleador ya dibujado. Después la marca vuelve a 0 en su rectángulo de pantalla.
  - Archivos:
    - `graficos/sombra_suelo.rs` (nuevo): datos de e00, `medio`, `fuerza`, `aplastar`, `mezcla`, con 5 pruebas.
    - `modelo.rs`: `SUELO`, `MARCA_SOMBRA`, `Modelo::sombra_suelo` (antes de la pasada base).
    - `celshading_ge::sprites`: pasa a ser `pub(crate)`.
    - main.rs: el suelo (`cuerpo.suelo`) y la fuerza de cada peleador. La máscara de alfa también se pone sin
      contorno si hay sombra, y se quita antes del HUD.
    - Menú: opción "Sombra suelo" (Diag GE pasa a la línea 11).
  - Simplificación: un plano a la altura del suelo bajo el peleador, no los triángulos del escenario; en
    pendientes puede cortarse o flotar un poco. Solo hay datos de luz de e00 (el único mapa del port).
  - Comprobado en PPSSPP: sombra uniforme bajo los pies, desplazada según la luz. 60 FPS con y sin ella. Falta
    medirla en la PSP real (una pasada más del modelo por peleador en el GE).
- **Brillo del sol (glare) según hacia dónde mira la cámara** (pedido del usuario del 10-12-2026,
  `Errores actuales/1.png`). Original: `StgGlare_*` + `GfxPost_DrawGlow` (sys/gfxm_a.c). Lo llama `StgFx_DrawPre`
  (battle/stg_c.c) tras el escenario y antes de los peleadores (battle/battle.c `Battle_Draw`).
  - El cuadro, pesado con el alfa de una CLUT de profundidad, se reduce y difumina. Después se suma al cuadro × nivel /
    0x80 (ALPHA 0x68).
  - `StgGlare_Update` mueve el nivel cada cuadro. Con el punto de la luz (`BtlStage_GetLightVecA`) en pantalla, sube
    `step` hasta `max` y luego baja hasta `hold`. Fuera de la pantalla baja 1 por cuadro hasta `min`.
  - Datos de e00 (`StgGlareParam`, StgDataA +0x48 / +0x4C): flags 3 (activo, sigue la luz), step 3, max 120, hold 65,
    min 10, alpha 90. Punto de la luz: StgDataA +0x1C, primer vector = (-288.3, 94.8, -957.7) m del port.
  - Port:
    - `graficos/glare.rs` (nuevo): datos, `Glare::paso` y `en_pantalla`, con 4 pruebas.
    - `graficos/glare_ge.rs` (nuevo): la pasada del GE. Dos páginas de 16 bits en la VRAM libre (128 x 128 y 64 x 64,
      40 KB). Cuadro → 120 x 68 con el peso, → 60 x 34, difuminado de 4 muestras, estirado y sumado a la pantalla
      sin tocar el alfa (stencil).
    - main.rs: las páginas; el nivel avanza dentro del bucle de 60 Hz con la prueba "sol en pantalla" del último
      cuadro dibujado; la pasada tras el escenario y antes del tinte de fondo.
    - Menú: opción "Brillo sol" (Diag GE pasa a la línea 12).
  - Simplificaciones: peso `alpha` en todo el cuadro (el juego da 0x80 al byte de profundidad 0xFF). Un difuminado
    de 4 muestras en vez de 10 pasadas sobre 64 x 64.
  - Comprobado en PPSSPP: girando alrededor del rival, el cuadro se ilumina de cara al sol y se apaga de espaldas.
    60 FPS. Falta medir el GE en la PSP real (4 sprites de pantalla de bajo coste).
- **Efectos de la secuencia de transformación** (pedido del usuario del 10-12-2026, `Errores actuales/1.png`: destello,
  pantalla blanca, rayos, fondo oscuro). Original: `BtlAct_TransformA` (battle/btl_act_h_b.c:651, bits de efecto 0 / 1 /
  2 / 0x10), `BtlChar_SpawnFxBits0` (tabla de tipos), `EftTransform_*` (battle/eft_ab_b.c), `StgTint_Start`
  (battle/stg_c.c:824, tinte 1 blanco con alfa 128 y 0 s: instantáneo) y el tinte oscuro 0x12 de
  `BtlFx_UpdateStageFxRequest` (battle/btl_char_fx_c.c:509).
  - Exportador nuevo: `export_psp_efectos.py --transformacion` y `ExportarTrEft` en `BT3Extractor.cs` (añadido, los
    `Exportar*` existentes sin tocar) → `tr_eft.bin` (conjuntos 0x192, 0x1AA, 0x1C0, 0x1C1, 0x1CB, 0x1E6, 0x1FC, 0x217
    del común 3); huella nueva en `huellas.txt`. Nota: `comun_eft.bin` ya no coincide con su huella (el exportador
    actual da 178 704 bytes y la huella es de una versión anterior de 662 320); no viene de este cambio.
  - Port:
    - `efectos/transformacion.rs` (nuevo, 5 pruebas): tareas EftTransform (pasos, destello, blanco 10 actualizaciones,
      grupos de emisores), tabla de tipos y tipo por forma destino (+0x98 / +0xA4 del parámetro).
    - `combate/batalla.rs`: `tr_fx` (bits 0 / 1 / 2 en `ejecutar_transformacion`), `tr_forma`; el oscurecimiento del
      escenario durante la transformación de subida.
    - main.rs: carga de `tr_eft.bin`, peticiones a 30 Hz, rectángulo blanco tras el tinte 0, luchador oculto mientras
      dura el blanco. El bloque del jugador se sigue recorriendo oculto (modelo recortado a 1 píxel): ahí avanzan sus
      efectos, y sin él el blanco no se apagaba nunca.
    - Silueta de cámara cercana (`modelo::CERCA`) apagada durante la transformación (pedido del usuario: la cámara se
      acerca mucho). En el juego `BtlObj_UpdateView` la salta con el bit 61 de la batalla o sin
      `BTL_OBJ_FLAG_CHECK_NEAR`; quién los pone en la transformación no está localizado.
    - `efectos/dibujo/ptcl.rs`: prueba de `Vu0Cur_ProjectPoints` (src/sys/vu0_b_c.c). Un cuadro de partículas con
      algún vértice detrás de la cámara o fuera de ±2048 px se descarta entero, como en el juego. El GE recortaba
      cada triángulo y quedaban cuñas sueltas de bordes duros con la cámara pegada (rayos de la transformación).
  - Simplificaciones: atributos de los tipos 2 / 3 / 6 y el sprite del tipo 5 no portados; `ScrWarp` contado pero no
    dibujado; sin equivalente de `EftStage_SetDrawOn`; partes tipo 9 (EftQuad) no existen en el port (el conjunto de
    Goku, 0x1AA, no las usa).
  - Comprobado en PPSSPP con Goku (Mid) → SSJ: fondo oscuro, rayos, blanco ~1/3 s con fundido, sin silueta. 60 FPS.
    185 pruebas del simulador. Falta la PSP real.
- **Animación de los peleadores a 60 por defecto** (pedido del usuario del 10-12-2026): `anim_pj: false` en main.rs; el
  menú sigue permitiendo "30 - 20 dinamico".
- **Sobrebrillo de las partículas aditivas** (comparación de la transformación PS2 / PSP, Docs/port/TRANSFORMACION_DISENO.md,
  diferencia D1): en el GS el alfa de la mezcla es alfa de la textura × alfa del vértice / 128 y en la mezcla aditiva no
  se recorta a 1, así que un vértice por encima de 0x80 suma hasta casi 2× la textura. El GE recorta el alfa a 1 y los
  rayos y el resplandor salían más apagados y anaranjados. `graficos/ptcl.rs::alfa_aditiva` reparte el alfa en dos
  pasadas (la primera hasta 0x80, la segunda con lo que sobra); `efectos/dibujo/ptcl.rs` añade el segundo cuadro solo a
  las partículas aditivas que lo necesitan, en la misma llamada de dibujo (la suma no depende del orden). Prueba
  `alfa_aditiva_reparte_el_sobrebrillo_del_gs_en_dos_pasadas`; 186 pruebas. Comprobado en PPSSPP: el centro sale
  blanco como en PS2. Coste: un cuadro más por partícula aditiva con alfa > 0x80, en todos los efectos (no solo la
  transformación); falta medirlo en la PSP real.
  - Descartado tras leer el original: la textura de los rayos es la correcta (`EftEmit_SpawnType5`, eft_h.c:1936: el
    índice es `part->unk2` sobre el paquete cargado 1:1 por `EftTexSet_Load16`; `pairAt .a/.b` son def / def2, no
    texturas), igual que la hoja animada (eft_u_b.c:1211) y el tinte del escenario (lista 0x80 de Llanura = negro,
    alfa 100, el mismo que el port por defecto).
- **Luchador negro durante el blanco de la transformación** (diferencia D2): el port ocultaba al luchador (recorte de
  1×1) y luego se veía el SSJ a todo color sobre el blanco. En el original `BtlCharApi_ObjSetMaskBit3`
  (battle/btl_char_api.c:311) no oculta: es `BtlObj_SetColorMode(obj, 3, 1)` = `BTL_OBJ_FLAG_COLOR_BLACK`
  (bobj_a.c:2512), que dibuja el modelo con color 0,0,0,128 y la fila de alfa a 0xFF (btl_obj.c:711 y 1000). En la
  captura de PS2 se ve esa silueta negra sobre el blanco. `Transformacion::oculto()` pasa a `negro()`;
  `modelo::NEGRO` dibuja al peleador con `TexFunc Modulate` y `sceGuColor(0xFF000000)` (la prueba de alfa sigue
  recortando con el alfa de la textura) y sin la pasada de sombra; main.rs quita el recorte y calcula la pose también
  durante el blanco (la figura se ve). Pruebas de transformacion.rs adaptadas a `negro()`; 186 pruebas. Comprobado
  en PPSSPP: silueta negra sobre blanco, como en PS2.
  - Rayos sobre la silueta: en PS2 se ven las partículas aditivas de la transformación sobre la silueta negra; en
    el port desaparecían todas. Causa: el cambio de modelo a la nueva forma llega en mitad del blanco y la recarga
    del port (`cargar_carga` y `cargar_tecnicas` de main.rs) vaciaba todas las partes, incluidas las de la
    transformación, y reiniciaba sus emisores (`Transformacion::soltar_partes`). Goku (Mid) a SSJ es el tipo 0
    (c3_param +0xA4 = 2), sin `EftEmit_KillAll` en `EftTransform_OnFlash`: en el juego esas partes siguen vivas.
    Nuevo `vaciar_salvo(conj)` en las seis reservas (ptcl, cinta, cadena, rayos, sprite, animado) y en `Partes`:
    libera solo lo que no es del conjunto dado (`hoja >> 16`), con los mismos liberadores que su muerte normal.
    `cargar_carga` y `Ranuras::cambiar_personaje` (nuevo parámetro `conservar`) conservan `CONJ_TR` (tr_eft.bin,
    búfer fijo); `soltar_partes` se quita. Prueba nueva `vaciar_salvo_conserva_las_partes_del_conjunto`
    (RED → GREEN); 187 pruebas. Comprobado en PPSSPP: silueta negra con rayos encima, como en PS2.
- Rayos eléctricos (D4 de `TRANSFORMACION_DISENO.md`): en PS2 son relámpagos de núcleo casi blanco con halo violeta;
  en el port salían violetas y apagados. Son las dos cadenas (tipo 18, EftChain) del conjunto 0x192, capa 1
  (aditiva), textura 16×16 violeta de la hoja 0x1a5 y color de nodo hasta (106, 141, 255, 255). Geometría, ancho,
  nodos (3 por tira), textura y capa ya coincidían con `EftChain_DrawStrand` (eft_s.c:818). Faltaba el sobrebrillo
  del GS: el alfa del vértice llega a 255 (= 2× con 0x80 = 1) y el dibujo de la cadena lo recortaba a 1×, como las
  partículas antes de D1. Nueva `alfas_tramo(aditiva, a)` en efectos/partes/cadena.rs (usa `ptcl::alfa_aditiva`);
  efectos/dibujo/cadena.rs dibuja cada tramo aditivo en dos pasadas (la segunda solo si su alfa no es 0). Prueba
  nueva `alfas_del_tramo_de_cadena_reparten_el_sobrebrillo_solo_si_es_aditiva` (RED → GREEN); 188 pruebas.
  Comprobado en PPSSPP (`capturas/psp_transformacion/cadena`): picos del rayo (238, 218, 251) frente a
  (227, 229, 255) en PS2; antes, violeta. Coste: hasta el doble de triángulos de cadena solo mientras hay sobrebrillo.
- El rival ya no se transforma con el jugador. Antes, en el combate espejo el rival se dibujaba con el modelo y las
  animaciones del jugador (`cargado`, `anims`). Al recargar la forma (SELECT), la arena pasaba a tener el SSJ y el rival
  se volvía SSJ. En PS2 el rival sigue en su forma, porque cada luchador tiene su modelo. Ahora el rival tiene arena
  propia de modelo (`modelo::cargar_rival`, segunda arena de 1 MB, `ARENA_USADA_RIVAL`) y de animaciones
  (`anim::cargar_rival`, segundo archivo de 1200 KB, `ANIM_USADA_RIVAL`). Carga la forma base del personaje elegido,
  con el traje del jugador si esa forma lo tiene, y solo se recarga si cambia ese (chara, archivo). La caché de
  movimientos ya descomprimidos usa la clave (archivo, id), en el nuevo `animacion/cache_anim.rs`. Cargar un archivo
  vacía solo las entradas de ese archivo. main.rs posa y dibuja el rival con `cargado_riv` y abre sus movimientos con
  `anims_riv`. La línea Heap del HUD suma las dos arenas; la RAM usada sube unos 2,2 MB (15,3 MB de 24 MB). Siguen
  siendo del jugador los parámetros de combate del rival (`params`) y su cuerpo de contacto. Prueba nueva
  `la_cache_de_movimientos_distingue_el_archivo_del_jugador_y_el_del_rival` (RED → GREEN); 189 pruebas. Comprobado en
  PPSSPP: después de SELECT, el jugador queda SSJ y el rival sigue con el pelo negro.
- La cara del rival en el HUD también se queda en su forma base. Antes, el HUD dibujaba los dos lados con la cara del
  jugador (`cara`), así que tras la transformación el lado del rival salía SSJ. Ahora tiene su propia hoja
  (`CARA_TEX_RIVAL`, 12 KB, `cargar_cara_rival` en main.rs). Se carga con la chara base del rival, junto a sus
  animaciones, y `hud.dibujar` recibe `[cara, cara_riv]`. Es solo cableado de main.rs (el simulador no lo incluye), así
  que no hay prueba nueva; 189 pruebas. Comprobado en PPSSPP: tras SELECT, la cara del jugador sale SSJ y la del rival
  con el pelo negro.
- Regresión del cambio anterior: en modo pasivo, tras la transformación el rival daba patadas al aire y la cámara
  fijada se movía con ellas. Al recargar la forma, `calcular_plazos` (main.rs) descomprime en el búfer 2, que es el del
  rival, los ataques de la forma nueva para medir sus plazos. Antes la recarga ponía `rmov = None`. Esa línea se quitó
  porque el rival ya no cambia de archivo. Sin ella, `rmov.id` seguía marcando neutral, el búfer tenía la última patada
  medida y no se reabría. La cámara lock-on apunta a la pelvis del rival (`bat.rival_pelvis`), así que seguía la
  patada. Ahora, tras `calcular_plazos`, la recarga vuelve a poner `rmov = None`. El rival reabre su movimiento desde
  la caché y `riv.f` no se reinicia. 189 pruebas. Comprobado en PPSSPP: tras SELECT, el rival sigue en neutral y la
  cámara queda quieta.
- Con Debug = No ya no sale en combate ningún texto de prueba. Estaba siempre a la vista: la línea "Accion:",
  "Objetivo / Camara", "Rival <vida> <acción>", el "K.O." y los "N golpes" en texto (el juego ya los muestra con su HUD
  propio), la barra inferior con su ayuda y los avisos como "Transformacion: ...". En main.rs todo eso queda dentro de
  `if app.debug`. En los menús, la barra inferior y los avisos siguen saliendo, porque son la ayuda del menú. Comprobado
  en PPSSPP: con Debug = No, el combate solo muestra el HUD del juego.
- Revisión de dos cambios anteriores, a petición del usuario:
  - Vuelve el fundido de 0.15 s de la transformación a neutral, como en el original (`BtlAct_NeutralHandler`,
    `BtlAnim_Play(idle, 0.15f)`). Se quita el `fundido(0.0)`. La prueba pasa a ser
    `el_final_de_la_transformacion_funde_hacia_neutral`.
  - Se quita el `reposo_quieto` de `Batalla` y de `Rival`: el reposo vuelve a avanzar desde el principio.
- Lo que no coincidía con PS2 al final de la transformación era el giro. Si el modelo estaba girando hacia su rumbo al
  pulsar SELECT, al acabar la transformación seguía girando hacia el rumbo de antes. El original lo corta:
  `BtlAct_TransformA`, fase 0, hace `BtlMove_SetHeading(chr, pose->rot.y, 0.0f)` (btl_act_h_b.c). Ahora
  `empezar_transformacion` (batalla.rs) pone `rumbo = yaw`, `cabeceo = 0` y `mdir` según ese rumbo. `rumbo` pasa a ser
  `pub` para la prueba `la_transformacion_corta_el_giro_en_curso` (RED → GREEN).
- La burla por espera (0x43, "sacudirse" tras 3 s sin tocar el mando) ya no cuenta antes del "Fight!". Antes salía justo
  tras el Fight, porque el contador corría desde el principio. `BtlAct_NeutralHandler` solo suma con el held flag 3, que
  `BtlChar_UpdateSeqFlags` pone en el estado 3 de la secuencia, el combate tras `BtlSeqReady_Exit`. Campo nuevo
  `Batalla::pelea`: `neutral_t` solo avanza con él. main.rs lo pone al jugador y al rival de la IA (`cpu.b`) desde el
  Fight, a los 24 + 60 pasos de 30 Hz de `demo_t`. En el simulador vale `true`. Prueba
  `la_burla_por_espera_no_cuenta_antes_del_fight` (RED → GREEN).
- Línea Heap del modo debug: el máximo no contaba las arenas del rival, y lo usado salía por encima del límite. Ahora es `2 · (ARENA_SIZE + ARENA_ANIM) + BUFERES_BYTES`, y se ve 4382/5360.
- 192 pruebas. Comprobado en PPSSPP: el reposo se mueve durante el "Ready!", la burla sale una vez ya en combate y el
  Heap queda por debajo de su límite.
- SELECT con el stick a la derecha (o arriba) no transformaba a los personajes con una sola transformación, como
  Goku (Mid). Con dirección, el port pide la ranura 0, 1 o 2 (izquierda, arriba, derecha), y esas ranuras no existían.
  El original (`BtlAct_CheckTransformInput`, btl_act_j.c) usa siempre la ranura por defecto cuando
  `BtlParam_CountSlots == 1`. batalla.rs hace ahora lo mismo: con `formas == 2`, cualquier `Transformar(Some(_))` pasa a
  `Transformar(Some(0))`. Prueba nueva `con_una_sola_transformacion_cualquier_direccion_la_usa` (RED → GREEN);
  193 pruebas. Falta comprobarlo en PPSSPP: la herramienta no puede mantener dos teclas a la vez.
- Texturas de la transformación (y de los impactos de `comun_eft.bin`). Las hojas, la hoja de cada parte y la
  imagen de cada partícula eran ya las del original: se comprobaron contra `EftEmit_LoadSet` / `EftEmit_Spawn*`
  (eft_h.c) y `EftPtcl_PickTexture` (eft_u_b.c). El fallo estaba en cómo las leía el GE. Todas son de 4 bits y
  estrechas (16 x 16 = 8 bytes por fila, 8 x 8 = 4), y `texpack.usar` daba su ancho como paso entre filas. El GE lee
  las filas de una textura de 16 en 16 bytes como mínimo, así que cada imagen salía aplastada y con lo que la sigue
  en memoria (paleta e imagen siguiente) en lugar de sus filas de abajo. Eso causaba los picos de ki deformes, los
  rayos anchos y el cuadro plano bajo Goku.
  - `export_psp_interfaz.filas16` y `PaqueteBT3T` (BT3Extractor.cs) rellenan a 16 bytes cada fila de una imagen
    más estrecha y la marcan con el bit 2 del byte +5 de su entrada (antes siempre 0).
  - `texpack.rs` da al GE ese ancho de búfer (`Entrada::tbw`, constante `FILA16`), y el bit 0 sigue siendo el de
    `swizzlear`.
  - Solo cambian `comun_eft.bin` y `tr_eft.bin`, con huellas nuevas. `tr_eft.bin` pasa a 125 264 bytes y
    `TR_LARGO` (main.rs) sube de 120 a 124 KB.
  - Prueba nueva `Scripts/extraccion/test_paquete_filas.py` (RED → GREEN). 193 pruebas del simulador y todas las de
    Python en verde.
  - En PPSSPP, los rayos ya salen finos como en PS2 (antes eran una franja ancha).
  - Siguen sin portar los halos circulares que salen de Goku: son las partes de tipo 9 (EftQuad, hoja 0x19e del
    conjunto 0x192).
- **Partes de tipo 9 (EftQuad): los halos circulares de la transformación** (11-12-2026). El emisor del port no
  creaba las partes de tipo 9, que son las que dibujan los halos semitransparentes alrededor de Goku. Ahora sí.
  - Fuente: src/battle/eft_x_c.c (EftQuad_Init / Update / InitQuad), src/battle/eft_y.c (StepAll, BuildCorners,
    Emit, listas, CalcKeyDeltas, Animate, SetLastKey, SetSheet, Draw*, Stop / SetFade / Kill / Warp y el resto de
    setters), include/battle/eft_y.h (nombres de los campos) y EftEmit_SpawnType9 (src/battle/eft_i.c).
  - Módulo nuevo `Logic/src/efectos/partes/quads.rs`: 200 quads compartidos por 30 emisores, como EftQuadMgr. Cada
    emisor suelta `count` quads cada `interval` actualizaciones. Cada quad tiene su vida, curvas de tamaño y
    velocidad en dos tramos, pulso de tamaño, giro, rampa y pulso de color, fundidos y hoja de fotogramas. Las
    tres claves de la definición se interpolan con la flag 0x10 (se mantiene el error del original en la `d`).
  - Dibujo en `Logic/src/efectos/dibujo/quads.rs`: dos triángulos por quad, o cuatro cuadros con la flag de
    cruz 0x40. La capa impar es aditiva y la par normal, como en los sprites. "Solo en la vista" se dibuja sin
    prueba de profundidad.
  - `emisor.rs`: `Partes.quads`, `spawn9` y el tipo 9 en `vivas`. Módulo registrado en `main.rs` y en el
    simulador. Actualizada la nota de cabecera de `transformacion.rs`.
  - Diferencias: generador aleatorio propio. Un intervalo o un paso de fotogramas 0 cuentan como 1 (en el
    original, división entera por cero). Las técnicas, el ki blast y los impactos que tienen partes de tipo 9
    ahora también las crean, igual que el juego.
  - El EBOOT crece unos 125 KB (la reserva de quads va en `.data`).
  - 3 pruebas nuevas en el simulador (RED → GREEN): retraso y ritmo de emisión del conjunto 0x192, parada sin
    espera, y esquinas de un quad. Total: 196 pruebas en verde.
  - En PPSSPP se ve la transformación de Goku (Mid) a SSJ con el resplandor nuevo, a 60 FPS.
  - **Arreglo: la PSP real se apagaba al arrancar** (pantalla negra y reinicio; PPSSPP no lo notaba). `registro.txt`
    acababa en la primera carga del modelo. Causa: `quads::Modulo::vaciar` hacía `*self = Modulo::nuevo()`, un
    temporal de todo el módulo en la pila; al estar en línea dentro de `main`, el marco de `psp_main_inner` pasó a
    249 024 bytes, y con los 21 064 de `modelo::cargar_en` desbordaba la pila del hilo principal (256 KB,
    `DEFAULT_MAIN_STACK_SIZE` de rust-psp). Ahora vacía quad a quad y emisor a emisor, como los otros módulos, y el
    marco de `main` queda en 83 360 bytes. Los marcos se miden con un script que busca en el `.prx` las reservas de
    pila de cada función (`subu sp, sp` / `addiu sp, sp, -n`). Regla: nada de `*x = Grande::nuevo()` con estructuras
    de efectos; se vacían elemento a elemento.

## RemakePSPAlpha_44 (08-12-2026, escrito por Claude; área: sonido)

Base: el `_43 + cámara` del amigo (`1c496b8`, los anuncios Ready / Fight). Empieza el sonido (pedido: después del
combate, música y sonidos). Módulo nuevo `Logic/src/sonido/` (no toca archivos protegidos ni la parte visual); en
`main.rs` solo el arranque y en el menú los sonidos y la música.

- **Motor de audio** (`sonido/mezclador.rs`): un hilo propio (prioridad 0x12) mezcla bloques de 1024 muestras
  estéreo a 44100 Hz y los saca por un canal de sceAudio. Sustituye los dos caminos del juego
  (docs/systems/audio.md de la descompilación):
  - **efectos de muestras** (`src/sys/snd.c`, el driver SOUNDS.IRX): ocho ranuras de banco por máscara, el archivo de
    banco del juego tal cual (`sonido/banco.rs`: SndBankFile, el bloque Vagi del HD en su palabra 0xC, los
    SndVagParam detrás de la tabla, como `SndHd_GetLoopFlags`), voces PS-ADPCM (`sonido/vag.rs`) con remuestreo
    lineal desde la frecuencia de la muestra y el tono, repetición y fin por los flags de los marcos como la SPU2.
    `tocar_ex` es `Snd_PlaySeEx`: las mismas escalas (volumen · gSndBankVolume · opción / 0x480, panorama + 0x40,
    tono · 18.75 centésimas), los mismos rechazos y la misma asa de 16 bits; cola de órdenes de 64. Inferido (el
    driver no está leído): ganancia lineal volumen / 127 y panorama lineal; sin envolventes ADSR.
  - **música** (`src/sys/adx.c`, reproductor 0 de CRI ADXT): ADX (`sonido/adx.rs`) leído del Memory Stick a trozos de
    16 KB por el hilo de audio, con el bucle de la cabecera (versión 3 / 4: vuelve al bloque del inicio con la
    historia del predictor de entonces y salta hasta la muestra exacta) y el volumen de `Adx_CalcOutVol` (volumen
    0x40 del BGM · ganancia 0x3C · opción / 0x480 → sin² · 0.28 · −960 décimas de dB). El archivo lo abre el hilo
    principal (un hilo creado no tiene directorio actual: SCE_KERNEL_ERROR_NOCWD con rutas relativas).
- **Menú**: los sonidos del menú principal del juego (`src/menu/menu_a.c`): mover `Snd_PlaySe(1, 0)`, aceptar
  (1, 1), volver (1, 2), del banco común 0x14B; al arrancar suena la música del título (`MENU_BGM_TITLE` = 0x10B16,
  pista 0). "Musica": la pista con ← / → (las que haya desde `bgm_000.adx`), X la pone, y el volumen 0..9 (la
  opción del juego, 9 por defecto). `registro.txt` dice si cargó el banco y cuántas pistas hay.
- **Exportador** `Scripts/extraccion/export_psp_sonido.py` (nuevo): `snd_14b.bin` (común), `snd_14a.bin` (combate),
  `snd_e00.bin` (escenario 0), `snd_voz_c<N>.bin` (voces de los personajes exportados) y `bgm_NNN.adx` (música
  0x10B16 + n hasta 0x10BC8 o `--max`), copiados tal cual de PZS3US1 / PZS3US2.AFS con la comprobación de banco y
  de ADX. Probado con AFS falsos (los ids caen donde deben); **falta probarlo con los AFS de verdad**.
- **Pruebas**: el simulador compila `adx.rs`, `vag.rs` y `banco.rs` y los compara con ffmpeg
  (`pruebas_sonido/`: tonos sintéticos, sin datos del juego; `generar.py` / `generar_recursos.py`): ADX y PS-ADPCM
  idénticos muestra a muestra, coeficientes del filtro, cabeceras con bucle, banco (`cargo test`: 100). En PPSSPP,
  con un banco y una música sintéticos y `--dump-audio`: la música sale idéntica a la decodificación de ffmpeg por
  la ganancia del BGM, con el bucle exacto (inicio y fin a mitad de bloque) tres vueltas, y los tres sonidos del
  menú salen en cada pulsación idénticos a lo esperado (decodificación, remuestreo, volumen, panorama) y acaban en el
  flag de fin. Menús y combate a 60 FPS con la música sonando.
- **Combate: los luchadores quietos antes del Ready** (lo que el amigo dejó al área de combate): `BtlSeqReady_Enter`
  levanta `BATTLE_FLAG_DEMO` (= `BTL_INPUT_FLAG_BLOCK`, `src/battle/btl_input.c`: la entrada de todos los luchadores
  es neutra) durante la espera de 0.8 s y `BtlSeqReady_Update` lo quita al mostrar el Ready. En `main.rs` la entrada
  del jugador es neutra los primeros 24 pasos de 30 Hz de cada combate (START sigue saliendo) y la IA no decide
  (`Cpu::bloqueo`). Probado en PPSSPP (modo agresivo): el oponente se queda quieto hasta el Ready y luego ataca.
- Pendiente: los sonidos y voces del combate (las peticiones de `src/battle/btl_char_flag_snd.c`: posición, distancia
  y panorama respecto a la cámara, bancos 4 / 8 / 0x10 / 0x20 y voces ADX `chara · 100 + línea + 0x8D4E`), la música
  de cada escenario y los efectos en streaming (0x10BC8 en adelante).
## RemakePSPAlpha_43 + cámara: los anuncios "Ready!" y "Fight!" del HUD (08-12-2026, escrito por Claude)

Sobre el `_43` tal cual.

- **Parte de avisos del HUD** (`Logic/src/interfaz/hud_aviso.rs`): los dos anuncios de la entrada al combate de
  `BtlSeqReady_Update` / `BtlSeqReady_Exit` (src/battle/btl_seq.c): "Ready!" (`HudNotice_UpdateReady` /
  `DrawReady`: la banda que crece de una línea de 32 × 4 a 512 de ancho y luego a 128 de alto mientras gira media
  vuelta hacia atrás, la palabra que se ve solo dentro de ella, y al final la palabra y la banda que se hinchan y
  se desvanecen mientras los doce fragmentos salen volando) a los 0.8 s de empezar el combate, y "Fight!"
  (`HudNotice_UpdateFight` / `DrawFight`) 2 s después, con las rampas, escalas, alfas y estados del juego. Salen
  al empezar cada combate (y cada asalto nuevo del port, al volver a estar los dos en pie).
  Diferencias (en la cabecera del módulo): las mismas que los del K.O.; además, los luchadores no se quedan quietos
  los 0.8 s antes del Ready (`BATTLE_FLAG_DEMO`, del área de combate).
- Sin archivos exportados nuevos: **124 archivos, 0 distintos**, como el `_43`.
- Probado: compilado con los mismos 3 avisos del UPDATE 3; simulador 95 / 95 y salida idéntica a la del `_43`; en
  PPSSPP, el Ready y el Fight con su animación completa al empezar el combate, el resto sin cambios. 60 FPS.

## RemakePSPAlpha_43 (08-12-2026, escrito por Claude; área: combate)

Base: el `_42` (sobre el `_41 + cámara` del amigo, `ab5d264`).

- **Objetivo perdido y Z-Search 0x36** (`BtlChar_UpdateLockOn`, `src/battle/btl_char_flag.c`;
  `BtlAct_SearchHandler` / `BtlAct_GrowSearchWindow` / `BtlAct_IsOppInSearchWindow`, `src/battle/btl_act_c.c`):
  `Batalla::perdido` marca el objetivo que quitó el juego (flag 5 abajo) y `Batalla::rival_oculto` el flag 0xB2 (el
  rival en el desvanecimiento de su habilidad de teletransporte, su flag 0x26: `Batalla::oculto` del otro). Con 0xB2
  se pierde; sin él y cerca (flag 0x13) vuelve solo. La IA lo pierde además al ser agarrada (`BtlHit_CheckGrab`:
  `RAccion::Agarrado`, en cpu.rs al recuperar el control) y deja de tenerlo forzado mientras está perdido. Lejos y en
  neutral, la máscara 0x200000 de `BtlDecide_Main` pide `Accion::Buscar`: 0x17F (tipos 2..4) o 0x17E en bucle,
  quieto frenando; la ventana empieza en 0.5 rad / 500 y crece en cada actualización (en 0x17F pasado su 50 %) con
  las tablas por tipo de búsqueda (`Params::tipo_busqueda`, parámetro +0x58: `BtlParam_GetTypeValueA` / `B`, hasta pi
  y 1000000); con el rival dentro (medio ángulo y alcance × (0.15 + 0.85 × (1 − ángulo / pi)), nunca con 0xB2) fija
  el objetivo, gira hacia él al instante (`BtlMove_TurnYaw(2, pi)`) y pasa a 0xB. Durante la búsqueda decide con
  `BtlDecide_Main(0x481FEB)` (andar, dash, salto, carga, guardia, subir / bajar, dash dragón, transformación; sin
  técnicas, habilidades, pasos ni dash Z) y `BtlDecide_Attack(3)` (combo y golpe cargado). R sigue siendo el fijar /
  soltar a mano del test y no busca. Probado en PPSSPP (versión de prueba con el objetivo perdido al empezar y el
  muñeco detrás): 0x17E durante 3.9 s (las 117 actualizaciones del tipo 0) y luego neutral con el objetivo fijado y
  la cámara en lock-on, a 60 FPS. Sin portar: la habilidad 0x6B, el bit 7 del rival, la línea de vista (0xBA), los
  tipos 7 / 8 de las formas con medidor, voces / sonido / efecto 0x15 y la pérdida del objetivo de la víctima de una
  Ultimate de rush lejos (`BtlColl_ApplyRushHit`).
- **Lanzamiento en picado 0xBB / 0xBC** (`BtlAct_SlamThrow` / `BtlAct_SlamThrown`, `src/battle/btl_act_h_b.c`): el
  agarre 0xB4 / 0xB5 que conecta con el flag 0x200 del parámetro (+0x10, `BtlAct_GrabDash` fase 2) pasa a 0xBB: 0x96
  (fundido 0.3, corte propio 7, en vuelo) → 0x99 en bucle (corte 8 en su primera actualización) bajando a 1500 km/h
  (aceleración 100 km/h; también pasado el 90 % de 0x96); en 0x99, al tocar el suelo, con el rival fuera de 0xBC o en
  la actualización 91, 0x98 con la vertical a 0 y al acabar 0xB. El rival con la reacción 37 (registro del agarre,
  0x55) queda en `RAccion::Agarrado` con `Rival::estampa` (0xBC): 0x97 → 0x9A pegado a las manos del que lanza
  mientras este lo sostiene (flag 0x8B en 0x96 / 0x99, `BtlChars_UpdateHold`: `Batalla::estampa`,
  `Rival::estampa_sostiene` / `estampa_sigue`); suelto, cae a 1500 km/h y en el suelo 0x9B; al acabar, sacudida de las
  cámaras (3, 0.4 s) y 0xDE. Ningún personaje exportado tiene el flag (ni las animaciones 0x99..0x9B): probado en el
  simulador forzándolo y en PPSSPP con una versión de prueba (el flujo completo a 60 FPS, con Goku sin esas
  animaciones). Sin portar: el reparto del daño por eventos (`BtlActThrow_SetupDamage(1)`; se quita al agarrar como
  en el lanzamiento normal), los límites del escenario y el agua, la acción 0xE6 del rival (cae, 0xD9) y el giro de
  entrada por la primera clave de la raíz.
- **Simulador**: como main.rs, pasa `rival_agarrado` a la batalla (antes el agarre del simulador no lanzaba: acababa
  en 0x95 y el rival se soltaba solo; ahora 0x96 → 0x98 como en la PSP, lo que cambia el caso 8 y los modos al azar /
  reacciones / agresivo). Pruebas `la_busqueda_vuelve_a_fijar_al_rival`,
  `el_teletransporte_del_rival_quita_el_objetivo`, `la_busqueda_se_deja_con_la_tabla_de_0x481feb` y
  `el_lanzamiento_en_picado_baja_con_el_rival` (`cargo test`: 95).
- EBOOT: el contenedor de esta sesión ya no tenía el nightly fijado en `rust-toolchain.toml` (y sin red para
  descargarlo); el EBOOT de este paquete está compilado con el `stable` 1.97 y `RUSTC_BOOTSTRAP=1` y probado en
  PPSSPP. El código no depende de eso: `build.sh` sigue usando el nightly de siempre.

## RemakePSPAlpha_42 (08-12-2026, escrito por Claude; área: combate)

Base: el `_41 + cámara` del amigo (`ab5d264`, el anuncio del K.O.), justo debajo.

- **Ki blasts del oponente con IA**: su batalla abre el evento de disparo de su animación (4, como el jugador) y sus
  ki blasts salen desde los nodos del modelo del rival (`anim::nodo_pos_rival`); sin efectos propios vuelan sin
  efecto y se dibujan con el sustituto de siempre (`escena::dibujar_disparo`, la misma llamada que los del jugador sin
  efecto; no se toca código de efectos). Al alcanzar al jugador, `Cpu::impacto_jugador` -> `Rival::impacto_ki` sobre
  la copia del jugador (reacción o guardia, `BtlColl_HitByBlast`). La IA provisional los usa de lejos (a más de 5,
  un 30 % de las veces que elige plan): 1..3 toques de △ o uno cargado (△ mantenido 40 pasos).
- **Desvío 0x3C** (`BtlAct_Action3C`, `src/battle/btl_act_c.c`): `Accion::Desviar3C`, anim 0xFD con el flag 0x52, al
  acabar 0xB. Lo pide la decisión del paso adelante 0x1F (`BtlDecide_Attack(0x2000030)`, su primer grupo de
  0x2000000): flags2 & 0x20, un ki blast cargado del rival (tipos distintos de 0 / 4 / 8) que llega en 5
  actualizaciones o menos (`BtlMove_IsBlastIncoming(0, 1, 0, 5)`, `Batalla::blast_llega`) y ○ pulsado (condición 39).
  `BtlColl_TryReflect`: el ki blast que alcanza a un rival con el flag 0x52 sin llegarle por la espalda sale devuelto
  recto en la dirección contraria y ya no golpea (`Proyectil::reflejado`), para los dos luchadores. Sin portar: la
  decisión `BtlDecide_Main(0x1C6A)` durante el desvío y los ki blasts que no se pueden desviar (flag 2 del golpe).
- **Z-Burst Dash 0x35** (`BtlAct_VanishDashHandler`, `src/battle/btl_act_e.c`): `Accion::DashZ`. Lo piden las
  decisiones de neutral, andar, andar cerca y el dash (`BtlDecide_Main` 0x22FCBFEB / 0x22981FEB / 0x229CBFE3 /
  0x20001C64, grupo 0x20000000, antes de la carga y la guardia) y él mismo desde su actualización 7, con
  `BtlAct_TestPoweredSkill(8)` (Max Power y flags3 & 8) y la condición 49 (dirección, sin CHARGE, ○ pulsado). Entrada:
  0xC, en vuelo, el rumbo del stick, el modelo a él y el cabeceo hacia el rival al instante. 0xC dura 0.05 s y pasa a
  0xD en bucle; salvo el primer cuadro y en 0xE, a 2000 km/h (aceleración 10000) por el rumbo y el cabeceo con los
  flags 9 y 0x42..0x47 (invulnerable, `intocable`). A la actualización 13, o topando de frente (a menos de 45°) con el
  rival, 0xE a 1000 km/h frenando (a 0 si topa); en 0xE, combo / golpe cargado (`BtlDecide_Attack(3)`) y al acabar
  0xB. Ningún personaje exportado tiene flags3 & 8: con sus datos no sale (probado en el simulador forzando el bit).
  Sin `BtlMove_RequestOrbit(50, 100)`, efectos ni sonido.
- **Arrastre hacia abajo 0xBE / 0xBF** (`BtlAct_DragDown` / `BtlAct_DraggedDown`, `src/battle/btl_act_h_b.c`): el
  golpe con la reacción 49 (el registro 0x93 del ataque de tabla 0x9B, el dash de ataque de la persecución, en los seis
  personajes) deja al rival en `RAccion::Arrastrado` (0xC3, o 0xC4 en el aire o viniendo de 0xD5) y, con el flag 0x7F
  (`Rival::arrastre`), fuerza al que golpea a `Accion::Arrastre`: 0x197 en bucle bajando a 2000 km/h con el corte común
  0x18 (el port no lleva el lado de la cámara que elige 0x18 / 0x19); el rival va pegado a él (su posición + 0.3 de
  su altura, sin el desplazamiento entre nodos del modelo) mientras siga en 0xBE y baja a 2000 km/h
  (`BtlMove_MoveVertical`). Al tocar el suelo o una pared: 500 de daño, sacudida de la cámara (5, 0.5 s) y 0xDE; el
  que arrastra pasa a 0x198 -> 0x28 (con la velocidad del parámetro 0xB hacia atrás hasta el 60 %) -> 0xB. Los dos
  sin empuje entre ellos (flag 0x3F) ni golpeables. Vale para el jugador y para el oponente con IA. Antes la reacción
  49 era un retroceso aproximado. Sin portar: los límites del escenario (0x16 / 0xB6 -> 0xE6) y la inclinación
  (SetLeanX) en el dibujo.
- Sigue sin portar del punto 6: el Z-Search 0x36 (el port no pierde el objetivo de vista: le faltan las fuentes del
  flag 0xB2 —la teletransportación de las habilidades 0xFF / 0x100, la Ultimate que no agarra lejos— y la búsqueda)
  y el lanzamiento en picado 0xBB / 0xBC (solo con el flag 0x200 del parámetro, que no tiene ningún personaje
  exportado).
- **Simulador**: pruebas `desvio_3c_desde_el_paso_adelante`, `el_desvio_devuelve_el_ki_blast`, `z_burst_dash` y
  `arrastre_hacia_abajo` (`cargo test`: 91); el modo `agresivo` cuenta los ki blasts del oponente.
## RemakePSPAlpha_41 + cámara: el anuncio del K.O. del HUD (08-12-2026, escrito por Claude)

Sobre el `_41` tal cual (que ya trae el `_35 + cámara`).

- **Parte de avisos del HUD** (`Logic/src/interfaz/hud_aviso.rs`, de src/battle/hud_d_b.c y hud_e.c): los dos
  anuncios del final por K.O. de `BtlSeqFinish_Enter` (src/battle/btl_seq.c): "K.O.!" (`HudNotice_UpdateKo` /
  `DrawKo`: la palabra que salta con sus tres estelas, el rayo rojo que la cruza y la banda que se cierra) y
  "Perfect!" (`HudNotice_UpdateBandA` / `DrawBandA`: la banda que se abre, la copia que se hincha y se desvanece),
  con las rampas, escalas, alfas y estados del juego (también su fallo: la espera de 0.6 s del Perfect no ocurre).
  Sale al caer el rival (o el jugador, en el modo agresivo): "Perfect!" si el ganador no perdió vida en el asalto
  (`BattleResult_IsWinnerEvent59Clear`: el evento 0x59 de cada pérdida de vida en `BtlMember_Damage`) y "K.O.!" si
  la perdió; en el modo pasivo el jugador nunca pierde vida, así que sale "Perfect!". El port no cierra el asalto
  (área de combate): cuando los dos vuelven a estar en pie empieza otro.
  Diferencias (en la cabecera del módulo): centrado como el puerto de PC; las máscaras del alfa del cuadro, con el
  stencil; el rayo se suma entero donde la palabra no es transparente (el juego lo pondera con su alfa); sin voz
  del locutor ni congelación de los luchadores; los otros anuncios (Ready, Fight, Ringout, Time Up, Winner, Loser)
  esperan al resto de la secuencia del combate.
- **Exportado** `hud_aviso_tex.bin` (la hoja de la palabra 4 de la cabecera del HUD, gHud->res[1]: 9 texturas) con
  `export_psp_hud_aviso.py` (nuevo, usa las funciones de `export_psp_interfaz.py` sin cambiarlo), su línea en
  `exportar_personajes.sh` y `ExportarHudAvisoTex` añadida en `BT3Extractor.cs`: los mismos bytes. `huellas.txt`:
  una línea nueva; **124 archivos, 0 distintos**.
- Probado: compilado con los mismos 3 avisos del UPDATE 3; simulador 87 / 87 y salida idéntica a la del `_41`; en
  PPSSPP, con una compilación de prueba con el rival a 2000 de vida (no incluida): el "Perfect!" en el modo pasivo
  y, forzado, el "K.O.!", los dos con su animación completa; con la vida normal, un combate sin cambios. 60 FPS.

## RemakePSPAlpha_41 (08-12-2026, escrito por Claude; área: combate)

Base: el `_40` de abajo.

- **Violent Rush** (`BtlAct_RushHandler` con `BtlAct_TestPoweredSkill(0x10)`, `src/battle/btl_act_a.c`): en Max Power
  con flags3 & 0x10 (todos los personajes exportados) el paso del combo 4 pasa a 5 y el 9 a 0 al empezar cada golpe:
  el combo no tiene los golpes 0x3B / 0x40 (el quinto y el décimo, que acaban cada mitad) y sigue mientras se pulse
  □. `BtlAtk_GetGuardDamage`: −30 % del daño a la guardia de los registros 0..10 con esa habilidad (nuevo
  `Golpe::violento`, lo aplica `Rival::parar`).
- **Remate de técnica del combo en Max Power** (`BtlAct_QueueComboFinish`, `src/battle/btl_act_j.c`): con el flag 6
  (Max Power) y △ pulsado (condición 80), desde los flags 0x100 / 0x200 de los ataques de tabla
  (`BtlAct_DecideAttackFollow`, filas 0xA5..0xAD) y desde `BtlDecide_Attack(0x100000)` con la cadena de desvanecidos
  agotada (+0xD70 >= +0xD74) y flags3 & 0x1000. La columna de +0x8F (nuevo `Params::remate_tec`) sale del último
  ataque (`atk_id`, el `chr->attackId` que ponen `BtlAct_PrepareAttack` y los desvanecidos 0x5A..0x5D); 0 la ranura 2,
  1 la 3, 2 la 0x115.
- **Formas rápidas de las técnicas** (`BtlAct_SuperQuickBeamHandler`, `src/battle/btl_act_f.c`): `Pedido::TecnicaRapida`
  -> `empezar_tecnica_rapida` (sin las comprobaciones ni el coste de `BtlAct_CheckTechniqueInput`, `BtlSuper_Begin`
  sin el corte de cámara), el inicio dura 0.1 s y pasa al disparo sin carga, y el daño de `BtlSuper_GetDamage` lleva
  el ×3/10 del flag 0xA4 antes del +1/5 del Max Power (`tec_rapida`). Los efectos salen como los de la técnica normal
  (`Evento::Tecnica`).
- Sin portar (detalle en `FALTANTES_COMBATE.md`): los valores 3..5 de +0x8F (0x2B y 0x2E delante y
  `BtlAct_ResetAttack`), las ranuras de tipo 8 (0x127 / 0x128), las técnicas que no disparan como forma rápida,
  `BtlSuper_FitAnimToEvent`; Z-Burst Dash 0x35 (ningún personaje exportado tiene flags3 & 8); Z-Search 0x36 (el port
  no pierde el objetivo de vista); desviar 0x3C (el oponente no dispara proyectiles); los lanzamientos 0xBB / 0xBC
  (flag 0x200 del parámetro, ningún personaje exportado) y 0xBE / 0xBF. La 0xBA (anim 0x189) ya estaba.
- Corrección: el `_38` daba como pendiente «la entrada de técnica de la máscara 0x100000»; esa entrada es la de
  `BtlDecide_Main` (otra función), y la máscara 0x100000 de `BtlDecide_Attack`, la que piden los ataques de tabla, ya
  está entera con el remate de técnica.
- **Simulador**: pruebas `violent_rush_sin_golpes_finales` y `remate_de_tecnica_rapido_en_max_power` (`cargo test`:
  87). Diferencias con el `_40`: en los modos al azar del c15 y el c16 el rival visita una reacción más (el Max
  Power del jugador ahora hace Violent Rush); el resto, igual.
- **PPSSPP** (datos del juego solo en local, borrados después): Goku Mid carga hasta Max Power y el combo sigue
  pasado el quinto golpe sin derribar (8 y 9 golpes con el rival en tambaleo); 60 FPS. El modo pasivo sigue igual
  (rival en 47170).

## RemakePSPAlpha_40 (08-12-2026, escrito por Claude; área: rival y combate)

Base: el `_39` de abajo. La postura de contraataque completa (0x67..0x69, 0x6A, los ataques 0x9E..0xA1), ahora que
el oponente ataca.

- **Guardia por la animación** (`BtlHit_CheckGuard` + `BtlColl_GetGuardKind`, `src/battle/btl_char_hit.c`):
  `Rival::parar` mira el tipo de guardia de la animación del defensor (0xEF / 0xF0 -> 1, 0xF1 / 0xF2 -> 2, 0xF3 /
  0xF4 -> 3, 0xEC / 0xF5 -> 4, la postura 0xF7 -> 5) y el resultado del registro de cada una (+0x29 A, +0x27 B,
  +0x28 C, el mejor, y el nuevo `AtkRec::guardia_e` +0x2A contra la postura). Antes solo había A y el mejor (las
  posturas por arriba / abajo del oponente con IA usaban A). Resultado 6: +50000 de blast al defensor
  (`BtlMember_AddBlast`). La postura no hace el retroceso de los flags 0x66 / 0x67 (`BtlAct_Action67to69` no los
  mira). Resultado 7: flag 0x70 en el defensor (`Rival::contra`) y el atacante repelido (0xCA), como antes.
- **Contraataque de la postura** (`BtlAct_Action67to69` fase 2 con el flag 0x70): `Batalla::contra_70` (lo pone
  `cpu.rs` desde la guardia del defensor, para el jugador y para el oponente) -> `BtlAct_GetChainAction` con la
  entrada 0 de +0x88 (0x67 / 0x68) o la 1 (0x69), nuevo `Params::cadena67`: 1..4 los ataques de tabla 0x9E..0xA1 si
  `BtlDecide_QueueAttack` los acepta, si no (y con 0 / 5) la acción 0x6A. En los datos: c0 0x9F, c1 0x9E, c2 / c14 /
  c15 / c16 0x6A.
- **Acción 0x6A** (`Accion::Contra6A`, `BtlAct_Action6A`, `src/battle/btl_act_a.c`): anim 0xF8 saliendo a 1000 km/h
  hacia el rival y frenando (`BtlMove_Step(2, 5, 2, 0, 100 km/h)`), golpe con el registro 0x57 (animación 0xF8,
  `BtlAtk_GetId`); con el golpe conectado pone en cola el ataque de tabla 0xA2 (rival en 0xD4 y △, sus condiciones),
  que sale pasado el 60 %; al acabar, 0xB.
- **Posturas 0x68 / 0x69**: ○ pulsado sin dirección (condición 96), el último grupo de `BtlDecide_Attack`: en el combo
  (máscara 0x1000 de 0x201073) la 0x68 y en el paso adelante 0x1E (máscara 0x800 de 0x1C00803) la 0x69, o la acción
  0x40 (`BtlAct_Action40`, ya portada como previa del remate) si la entrada 1 de +0x88 es 5 (c0, c14, c15, c16).
- **Flag 0x42** (sin contacto posible: `BtlHit_IsUntouchable`): la acción 0x40 y los pasos de desvanecimiento
  0x20..0x23 (`Batalla::intocable`) no se pueden golpear, para el jugador (contra el oponente) y para el oponente
  (`Rival::intocable`).
- **Oponente con IA**: la postura del oponente (entra en la 0x68 si su IA pulsa ○ al acabar un combo) también
  contraataca los golpes del jugador. Aviso «contraataque» con su traducción; faltaba la de «Golpes cruzados».
- Sin portar: el empuje de la guardia sobre la postura (`BtlMove_SetImpulseYaw` del defensor), la entrada a 0x68
  desde el lanzamiento 0xCE (condición 48), la reducción del gasto de la habilidad 0x28.
- **Simulador**: guion de la postura en el modo `agresivo`, golpe inventado de 0xF8; pruebas
  `pruebas_cpu::la_postura_67_contraataca_el_combo` y `guardia_en_el_combo_es_la_postura_68` (`cargo test`: 85).
  Diferencias con el `_39`: el nombre «Postura (0x67..0x69)», y en los modos al azar ○ durante el combo ya es la
  postura 0x68 (otras trayectorias: el c0 visita una acción menos). Casos y reacciones, iguales.
- **PPSSPP** (datos del juego solo en local, borrados después): Goku Mid en la postura (○ + △) contra el combo del
  oponente: contraataque con el ataque de tabla 0x9E (-1340, rival aturdido); la postura gasta ki; 60 FPS.

## RemakePSPAlpha_39 (08-12-2026, escrito por Claude; área: rival y combate)

Base: el `_38` de abajo (encima del `_35 + cámara` del amigo, `29627c6`). Sin tocar efectos, escenario, colisiones
del escenario, cielo, aura, carga, texturas ni el bucle de paso fijo de 60 Hz (todo lo nuevo corre dentro de él).

- **Modo «Oponente agresivo»** (Test de batalla, tercera opción; antes decía «IA pendiente» y no entraba en combate):
  el rival lucha. Nuevo `Logic/src/combate/cpu.rs`:
  - El oponente usa **la misma `Batalla` que el jugador** (combate espejo: mismas acciones, tablas de ataque,
    registros, ventanas de golpe de sus animaciones, empuje y choque con el escenario) movida por una entrada
    virtual, como el juego: la IA escribe la entrada de su mando virtual (`BtlAi_SendInput`, chr + 0x1278,
    `src/battle/btl_ai_*.c`) y el luchador la lee como la de un jugador. Su batalla lleva `cpu = true`: no pide
    fundidos a la animación del jugador, no escribe en el registro y no calcula su cámara (que no se ve; así no hace
    otra prueba de cámara contra el escenario por cuadro).
  - **La IA es provisional, no la del juego**: la del juego (`BtlAiMgr_Update` -> `BtlAiSense_Update`,
    `AiThink_Think`, `BtlAi_RunSeq`, `BtlAi_SendInput`) es una máquina de reglas con tablas de `gCommonRes` que el
    decomp no tiene descompiladas (rodata). Esta se acerca (andando; lejos, con el dash, que suelta para frenar y
    girar si el jugador queda a más de ~30° del frente), hace combos de □ con o sin remate de △ (solo dentro del
    combo, donde △ es el remate), se cubre a ratos y cuando el jugador empieza un golpe cerca, espera, algún golpe
    cargado, y no machaca al jugador en el suelo. Generador pseudoaleatorio fijo.
  - **Golpes al rival**: como en el modo pasivo (`Rival::recibir`, ki blasts, técnicas, agarres). Cualquier cosa que
    cambie su estado o empiece otra animación lo saca de la IA (`Cpu::vigilar`) y lo mueve su máquina de reacciones
    hasta que queda libre (neutral, o quieto en la guardia 0xEF tras el retroceso) y con vida (`Cpu::recuperar`):
    entonces la IA sigue desde donde quedó. Mientras lo mueve la IA el rival está en `RAccion::Luchando` (o en
    `Guardia` si su batalla está en guardia, para `parar` y `guarda_de_frente`) y copia posición, animación y barras
    (`Rival::luchar`).
  - **Golpes al jugador** (antes el jugador no recibía daño): `BtlHit_ApplyHit` / `BtlHit_ApplyGuard` con el jugador
    de defensor sobre otra máquina de reacciones de `rival::Rival` (`Cpu::jug`, con la vida del jugador): las mismas
    reacciones del juego que ya hace el rival (tambaleos, aturdido, retrocesos, sale volando, derribos, tumbado,
    levantarse, K.O. con la recuperación del test) y la guardia (retroceso 0xF0, rotura, daño a la guardia, el
    oponente repelido 0xCA, el rush contra la guardia). El jugador queda en `Accion::Reaccion` (nueva: la batalla no
    decide ni se mueve; los ki blasts ya disparados siguen) copiando posición, rumbo y animación de esa máquina, con
    la raíz de la animación (`Rival::mover_raiz`) y su cámara; al quedar libre vuelve a neutral (o a la guardia si
    ○ sigue mantenido).
  - **Golpes cruzados** (`BtlHit_ResolveTrades`, `src/battle/btl_char_hit.c`): si los dos se golpean en el mismo paso
    gana la prioridad mayor del registro de ataque (+0x26, `BtlAtk_GetPriority`; nuevo campo `AtkRec::prioridad`) y
    el otro golpe se pierde; con la misma se pierden los dos con la sacudida de cámara 2 / 0.3 s (sin la chispa 0x22,
    la vibración ni el held flag 0x5D). Para eso el oponente se mueve antes de aplicar los golpes del paso, como
    `BtlColl_Update` (prueba los dos, resuelve y aplica).
  - HUD: la vida del jugador baja (lado 0) y el combo que recibe el jugador sale en el lado 1. Avisos «Rival, golpe»,
    «Rival, guardia», «Golpes cruzados» (con su traducción en `idioma.rs`). Cambiar de modo en el menú empieza el
    combate otra vez.
  - Sin portar: el choque de rushes (`BtlHit_CheckClash`, flags 0x47 / 0x48 -> 0x61 / 0x62, acción 0xFA de machacar
    botones), Z counters y esquivas a tiempo (no están en el port para nadie), técnicas, ki blasts con proyectil y
    transformaciones del oponente (su batalla no tiene efectos propios: el disparo se anima sin proyectil y la IA no
    los pide).
- **Simulador**: modo `agresivo` (el oponente contra el jugador quieto, en guardia y con toques de □, y 200000
  cuadros con la entrada del jugador al azar: estados finitos, el rival donde está la batalla de la IA, vidas en su
  rango); `Sim` lleva el oponente opcional con el mismo orden que `main.rs`. Pruebas nuevas
  `pruebas_cpu::la_ia_golpea_y_el_jugador_reacciona` y `el_golpe_del_jugador_pasa_el_rival_a_sus_reacciones`
  (`cargo test`: 83). Los modos de siempre (casos, azar y reacciones de c0, c1, c2, c14, c15 y c16) dan la misma salida
  que en el `_38`.
- **PPSSPP** (datos del juego solo en local, borrados después): en Yermo, el oponente se acerca, encadena el combo y
  los ataques de tabla, el jugador reacciona (tambaleo, derribo, tumbado, sale volando) y pierde vida en el HUD; el
  combo del jugador lo saca de la IA (retroceso, sale volando, tumbado) y vuelve a luchar; 60 FPS. El modo pasivo sigue
  igual (combo □ con los ataques de tabla 0x7B -> 0x2B -> 0x7D, rival en 47170).

## RemakePSPAlpha_38 (08-12-2026, escrito por Claude; área: rival y combate)

Base: el `_36` de arriba, rehecho encima del `_35 + cámara` del amigo (`29627c6`). El `_37` que hice sobre su otra
fusión (`RemakePSPAlpha_34_fusion_update3`) queda sustituido por este: el contenido de combate es el mismo (en el
simulador, salida idéntica) y el idioma ya venía en el `_35`.

- **Filas con manejador propio** (`poner_ataque` ya no las rechaza; entran como `AtaqueTabla` con su `id`):
  - 0x92 / 0xAB (tras 0x2B y el deslizamiento 0x2F) y 0x9B (tras 0x2B y 0x30), `BtlAct_AttackDashHandler`
    (`src/battle/btl_act_a.c`): anim 0x197 en bucle a la velocidad del ataque (aceleración 10000) con
    `BtlMove_Step(6, 6, 3)`: el rumbo y el cabeceo que dejó `BtlMove_TurnToPoint` en el deslizamiento (el port pone
    `dy` a 0 en cada cuadro: lo guarda en `desliz_dy`); a las 20 actualizaciones (a media velocidad) o al conectar,
    golpe 0x198 en 0.3 s sin empuje, y la decisión de los ataques de tabla. El 0x9B lo pone en cola la máscara
    0x100000 de la persecución (○ con el rival en 0xD5), antes de los desvanecidos.
  - 0x99 (tras el salto atrás 0x32), `BtlAct_AttackVolleyDashHandler`: 0x2D -> 0x19 en bucle hacia el rival
    (`BtlMove_Step(2, 1, 3)`) -> golpe 0x1A en 0.3 s (a 0 si topa con el rival) a las 23 actualizaciones, con el
    golpe parado o la cuarta vez que encuentra bajado el flag 0x4F (se vuelve a armar a las 2 actualizaciones).
  - 0x95, `BtlAct_KiVolley95` (`src/battle/btl_act_d.c`): diez ki blasts 0x71 / 0x72 de 0.1 s (0x72 siempre con el
    flag 0x100 del parámetro), cada uno pagando el ki del ki blast (no en Max Power) y disparando en el evento de su
    animación; luego 0xB. Sin las variantes de cabeceo, como el ki blast del port.
- **Ataque por contacto del cuerpo** (`BtlHit_CheckTouch`, `src/battle/btl_char_hit.c`): con el flag 0x4F del
  atacante (`toque`, lo arman los dos dashes), topar con el rival (`BtlMove_IsBlockedByOpponent`) o los cuerpos
  solapados (a menos de 1.2 × los dos radios en horizontal, dentro de 1.2 × las alturas en vertical) vale por el
  contacto de los volúmenes (flag 0x65) en `BtlHit_TestHit` y baja el 0x4F; dejar la acción también lo baja.
- **Flags 1 y 2 de los ataques de tabla** (`BtlAct_DecideAttackFollow`): con el golpe conectado, el 1 pide
  `BtlDecide_Attack(0x80000)` (dash dirigido 0x19: DASH, ki >= 5000, cadena +0xD68 por debajo del límite) y el 2
  `BtlDecide_Attack(0x100000)` (0x9B y los desvanecidos), en el orden del juego (siguientes, 1, 2, 4, 8: la última
  escrita gana). Filas con ellos: 0x81, 0x89..0x8C. La persecución usa las mismas dos funciones (`ataque_80000`,
  `ataque_100000`). Sin portar: la entrada de técnica de la máscara 0x100000 y los flags 0x100 / 0x200
  (`BtlAct_QueueComboFinish`: en Max Power, BLAST pone una técnica como remate del combo, las formas rápidas
  0x115..0x128, que el port todavía no tiene).
- **Rival en el aire** (`BtlHit_ApplyHit` + `BtlMove_ApplyGravity`): el golpe con el flag 0x40 del registro le pone
  el held flag 0xE (vuelo) y con él los tambaleos 0xBD / 0xC0..0xCA y el aturdido 0xCB / 0xCC frenan la vertical en
  vez de caer (antes caía siempre y se salía del alcance a mitad de combo); en neutral, en el aire y con el 0xE,
  flota (0x26) y aterriza a menos de 50 km/h del suelo. Lo bajan el retroceso 0xD4, el empujado 0xCF..0xD1, el
  lanzado 0xCE, la caída 0xD9 y el tumbado (sus `BtlChar_ClearFlag(chr, 0xE)`). Variantes de aire de los tambaleos
  y del aturdido (0xA2.., 0xAA.., 0xB1, 0xAF) con el tipo de movimiento guardado al recibir el golpe (`chr + 0xFBC`:
  el flag 0x8000 de su animación).
- **Empuje del rival** (`BtlMove_PushOut`, `Rival::empujar_fuera`, llamado después de su paso en `main.rs` y en el
  simulador): el mismo plano que el del jugador, desde el rival, con la base en el jugador al empezar el cuadro si se
  acercaba (si no, donde está) y la profundidad repartida entre los dos avances; sin la prueba de alturas (la CPU
  fija el objetivo); no con el rival en una secuencia o agarrado (0x3F) ni con el jugador con el 0x3F.
- **Simulador**: le da a la batalla la velocidad del rival (`rival_vel`, como `main.rs`); casos 11 (cuatro golpes,
  △ y ↓ + △: 0x32 -> 0x2D -> 0x19, el contacto conecta -> 0x1A y su siguiente) y 12 (dash circular, 0x90 -> 0x91 y
  □: 0x2B -> 0x2F -> 0x197 -> 0x198; en el simulador el rival que retrocede frena antes de lo que predice el plazo y
  el dash pasa de largo: sin probar contra el juego). Diferencias con el `_36`: esos casos, el rival a 0.9 del
  jugador en vez de solapado unos centímetros (su empuje) en los casos de reacciones, y una acción más visitada en
  los modos al azar del c0 y el c14. `cargo test`: 81.
- **PPSSPP** (datos del juego solo en local, borrados después): Yermo con colisiones, cara y combo del HUD; el
  combo □ con los ataques de tabla 0x7B -> 0x2B -> 0x7D deja al rival en 47170 como antes; 60 FPS.

## RemakePSPAlpha_36 (08-12-2026, escrito por Claude; área: rival y combate)

Base: el `_35 + cámara` del amigo (`29627c6`, encima de mi `_35`). Las acciones previas de los ataques de tabla que
faltaban y su plazo.

- **Plazo del ataque** (`BtlAct_PlayAttackPart`, `src/battle/btl_act_e.c`): en cada actualización de la previa
  0x2B / 0x31 suma la parte de su `actionFrame`: antes de la última, la longitud de su animación (`BtlObj + 0xBDC`, la
  capa 1, en sesentavos) × 30 / 60 / ritmo; en la última, el primer HIT_BEGIN más el primer HIT_END (-1 si no hay) ×
  0.5 × 30 / 60, y redondea (`floorf(t + 0.5)`). Las animaciones de las partes son la de la fila y la +2. Como depende
  de las animaciones, `main.rs` lo calcula al cargar el personaje (`calcular_plazos`, capa 2, solo las filas de las
  previas 3 y 6, las que lo leen) en `TablaAtaques::plazo`, y lo escribe en `registro.txt` (Goku (Mid): 0x86 6.0 + 6.5,
  0x96 4.5...). En el simulador, sin animaciones, 0.
- **0x2E** (`BtlAct_WarpAheadAttackHandler`, previa 3 tras la 0x2B): `BtlMove_WarpAheadOfOpponent(plazo)`: la velocidad
  del rival de una actualización (por debajo de 500 km/h, 500 km/h hacia su espalda, -sin / -cos de su rot.y, tal cual
  el juego) por el plazo, más esa dirección en horizontal por los dos radios; dentro del radio interior del escenario
  menos el propio (`radio_lim`, el de las colisiones de UPDATE 3); de cara al rival, oculto, cámara sostenida, sin
  empuje (flag 0x3F).
- **0x2F / 0x30** (`BtlAct_SlideToAttackHandler`, previas 5 / 8): `BtlMove_CalcApproachPoint` (`punto_llegada`: la
  posición prevista del rival subida al suelo con el reparto horizontal del juego, sin el corte contra el escenario
  ni el techo; a -35° y 11 velocidades del ataque + radios la 0x2F, -70° y 8 la 0x30), un cuarto del camino por
  actualización y `BtlMove_TurnToPoint` hacia la posición prevista. Hoy solo las usan filas con manejador propio
  (0x92, 0xAB, 0x9B), que todavía no salen.
- **0x31** (`BtlAct_RushToAttackHandler`, previa 6): anim 0xD en bucle a la velocidad del ataque (aceleración 10000),
  `BtlMove_Step(2, 1, 3)`; llega cuando `BtlOpp_GetClosingTime` (`tiempo_encuentro`) baja del plazo, al topar con el
  rival o sin fijar; atascado tras 8 actualizaciones por debajo de 100 km/h → 0xE y neutral.
- **0x32** (`BtlAct_HopBackAttackHandler`, previa 7): anim 0x28, hacia atrás a la velocidad 0xB del parámetro, de cara
  al rival; pasado el 50 %, el ataque. Hoy solo la usa la fila 0x99 (manejador propio).
- **`BtlMove_IsBlockedByOpponent`** (`bloqueado_empuje`): los flags 0x5E / 0x5F que deja `BtlMove_PushOut` (el
  empuje del `_34`) y la prueba de alturas. Lo usa la 0x31; las acciones anteriores siguen con su aproximación.
- **Remate 0x63, anim 0x19C** (`BtlAct_RushFinishHandler`): con el golpe conectado, 0x93 si el cabeceo de lanzamiento
  del registro 0x86 (`+0x16`, nuevo `AtkRec::lanz_b`) es de 10° o más, si no 0xA3 (las dos tras la 0x31), corte 0.9;
  fuera de 0xD5, □ / □ mantenido (combo / golpe cargado), corte 0.6.
- **Corrección**: la carga de los remates cargables (`BtlAct_SetChargeFromAnim` tras `BtlAnim_AdvanceThen`) era el
  progreso de la actualización anterior al acabar la animación (0.986); en el juego la petición de la siguiente se
  aplica después y `BtlAnim_Advance` deja el fotograma en su longitud: 1.0. Con eso el remate 0x61 cargado del todo
  vuelve a dar sus ataques 0x73 / 0x96.
- **Simulador**: caso 10 de `reacciones`: tres golpes y △ (0x63) y □ mantenido; dos golpes, △ cargado y □: 0x96
  tras 0x2B y 0x2E (el jugador aparece delante del rival que retrocede y le pega). El 0x19B (el golpe del 0x63) tiene
  ahora fotograma de golpe en el simulador. Diferencias con el `_35`: las del caso 10 y del 0x19B, y una acción del
  rival menos visitada en el modo al azar del c2 (el remate cargado con su carga llena).
- **PPSSPP**: los plazos se calculan al arrancar (registro); combate en el Yermo como en el `_35`.

## RemakePSPAlpha_35 + cámara: cara del HUD, cámara contra el escenario, CLAUDE.md (08-12-2026, escrito por Claude)

Sobre el `_35` tal cual (la fusión del combate con el UPDATE 3); las zonas protegidas del UPDATE 3 siguen byte a byte.

- **Cara del personaje en el HUD** (nodo 11 del panel, `HudGauge_DrawFace`; el commit de la cara del `_34 + cámara`,
  que el `_35` no traía): `hud.rs`, la carga en `main.rs` (al arrancar y en cada cambio de forma),
  `Scripts/extraccion/export_psp_cara.py`, su línea en `exportar_personajes.sh` y `ExportarCara` en `BT3Extractor.cs`
  (añadida, sin tocar las del UPDATE 3). `huellas.txt`: 6 líneas nuevas; **123 archivos, 0 distintos** con el disco
  de referencia (los mismos 123 que da mi fusión paralela del UPDATE 3).
- **Cámara contra el escenario**: el `_35` hacía dos `BtlCam_TraceStage` por cuadro, y el primero (el nuestro) seguía
  contra el plano y = 0, que en el Yermo no es el suelo. Ahora el nuestro (arranque dos radios por detrás de
  `StgCol_TraceSphere` y la fracción para `ChrCam_TurnToOpponent`) barre la malla del escenario
  (`colision::barrer_esfera`) cuando hay colisiones, y el plano solo sin ellas; el segundo barrido se quita. El ojo
  no sale del radio de `colision::limites()` (antes, el de la llanura de prueba). La cámara de técnica, sin cambios.
- **Rival en el aire** (`empezar_hacia_rival`): su altura sobre **su** suelo (`rival_alto`, de
  `Rival::altura_sobre_suelo`), no sobre el suelo del jugador; sin escenario (simulador), su y como antes.
- **`CLAUDE.md`** en la raíz: las reglas para cualquier agente (zonas protegidas, optimización del mapa, paso fijo de
  60 Hz y dos listas del GE, nombres `colision.rs` / `colision_golpe.rs`).
- `BT3Extractor.exe` vuelve al repositorio, compilado desde el `.cs` actual (el `_35` lo había quitado al quitarlo
  del zip).
- **Para el equipo de escenario (no se tocó)**: el extractor da un `e00_mapa.bin` de 2 075 168 bytes que no cabe en
  `MALLAS` (1056 KB) de `escenario.rs`: con él el terreno no carga ("escenario: lote"). El que carga es el de su
  carpeta (`e00_mapa.bin` de 728 144, `e00_mapa_tex.bin` con mipmaps y `e00_arboles.bin`, que no están en las huellas
  ni en el extractor): sale de su cadena de scripts del mapa. Y `exportar_personajes.sh` no llama a
  `export_psp_colision.py`.
- Probado: simulador 81 / 81 y salida idéntica a la del `_35`; EBOOT con los mismos 3 avisos del UPDATE 3; en
  PPSSPP, el `_35` y este, lado a lado en el Yermo (con los archivos del mapa de su carpeta): mismo terreno, cámara,
  aura de carga, Kamehameha, golpes y contador de combo; lo nuevo es la cara en los dos paneles. 60 FPS.

## RemakePSPAlpha_35 (08-12-2026, escrito por Claude; área: fusión con UPDATE 3, idioma de la interfaz)

Fusión de dos líneas que salían del `_16`: la de efectos y escenario del amigo (**UPDATE 3**, su `RemakePSPAlpha_26`,
secciones `_20`..`_26` de arriba, con sus reglas en `00_IMPORTANTE_LEER_ANTES_DE_FUSIONAR.md`) y la de combate y cámara
(`_20`..`_34` de abajo, la mía y el `+ cámara` del amigo). Los números `_20`..`_26` están repetidos: las secciones de
arriba (áreas efectos / escenario) son de UPDATE 3; las de abajo, de la línea de combate.

- **Base**: el árbol de UPDATE 3 tal cual, encima del `_19` común (7dce4e18), y encima los cambios de la línea de
  combate desde ese `_19`, con una fusión de tres vías. **Ningún archivo protegido de su sección 1 cambia**: efectos,
  aura, carga, partículas, texpack, escenario, cielo, `combate/colision.rs`, sus exportadores y `Docs/escenarios/`
  quedan byte a byte como en UPDATE 3 (comprobado con `git diff` contra su árbol).
- **`main.rs`**: el suyo (framerate variable, paso fijo de 60 Hz con `MAX_PASOS`, dos listas del GE, Peek del mando,
  bloques de cielo, terreno, aura, carga, ranuras, ki blasts e impactos, menú Mapa / Cielo / diagnóstico) sin tocar, y
  dentro del bucle de pasos lo de combate que faltaba: `avanzar_anim` y la prueba de contacto por volúmenes antes de
  `paso` (`_34`), las ventanas de golpe, `rival_ko` / `rival_id` / `rival_yaw`, ki y medidor por golpe, `golpe_parado`,
  el impacto de técnica con sus golpes y su daño de guardia, las barras del rival (`riv.barras`), los cuerpos
  (`cuerpo::cargar`) y las cámaras de técnica desde el arranque. La parte de combo del HUD se dibuja fuera del bucle,
  como su HUD, y avanza con `paso30` (una vez por actualización de 30 Hz).
- **`batalla.rs`**: se conservan `EfeTec`, los disparos de ki blast para el efecto, `dibujar_sustituto`, las flags 0xA7
  / 0xA8 y su colisión con el escenario. El rayo con efecto (`rayo_del_efecto`) lleva ahora también el daño de guardia
  de la técnica (`Evento::ImpactoTec` tiene cuatro campos desde el `_2x` de combate). La prueba "el rival está en el
  aire" de `empezar_hacia_rival` compara con el suelo (`cuerpo.suelo`) en vez de con 0, como el resto de su código.
- **Choque de nombres**: las dos líneas tenían un `combate/colision.rs`. El suyo (escenario, protegido) se queda; el de
  la línea de combate (pruebas de colisión del golpe, `ColBox_Overlaps` / `ColSphere_ContactObb` / `ColObb_Overlaps`)
  pasa a `combate/colision_golpe.rs` sin cambios, y `contacto.rs` y el simulador lo usan con ese nombre.
- **Exportadores**: `BT3Extractor.cs` lleva sus funciones y las de combate (`ExportarCuerpo`, `ExportarAtaques`,
  `ExportarHudComboTex`, la cabecera +0x24 del modelo) sin cambiar ninguna de las suyas. `export_psp_interfaz.py` es
  suyo (protegido): `hud_combo_tex.bin` sale ahora de `export_psp_hud_combo.py`, que importa sus funciones sin tocarlo.
  `huellas.txt`: fusión de tres vías por archivo, **117** (sus 109 + `c<p>_cuerpo.bin` × 6 + `comun_ataques.bin` +
  `hud_combo_tex.bin`); los modelos `c<p>_n<k>.bin` llevan la huella de la línea de combate (la suya no los cambió desde
  el `_19`). Sin el AFS aquí no se pudo regenerar: hay que pasar el extractor y comprobar 117 OK. El `BT3Extractor.exe`
  del repositorio era el de la línea de combate (sin sus exportadores): se quita; se compila con el comando de su
  sección 5. `compilar.bat` y `Logic/herramientas/probar_ppsspp.ps1` siguen en el repositorio (solo faltaban en su zip).
- **Idioma** (`Logic/src/interfaz/idioma.rs`, nuevo; no es del juego): fila "Idioma: Espanol / Language: English" en el
  menú principal (X o izquierda / derecha). `menu::texto` y `menu::anadir` traducen cada texto con una tabla español ->
  inglés: menús, valores, avisos del combate y las ayudas. Lo que no está en la tabla (nombres de personajes, siglas del
  diagnóstico) sale igual; `registro.txt` sigue en español. Arranca en español.
- **Simulador**: `cargo test -p sim --release`: 81 pruebas OK (las suyas y las de combate). Recorrido de combate (13
  modos) contra el `_34`: el de reacciones igual; los demás cambian solo por cambios suyos del rival y del vuelo (su
  caída del rival en retroceso por encima de 1.8 m, `btl_act_a.c:3115`; su aterrizaje del neutral en vuelo a menos de 50
  km/h del suelo): un aterrizaje al final del modo 17 y las acciones del rival visitadas en tres modos al azar.
- **PPSSPP** (con los assets del juego solo en local, borrados después): el Yermo (juego) con cielo, terreno y
  colisiones carga ("colisiones: ok"); andar hasta el rival y el combo □ con sus ataques de tabla y la previa 0x2B dejan
  al rival en 47170, lo mismo que en el `_34`; 60 FPS. El menú en inglés se ve bien. No probado en la PSP real.

## RemakePSPAlpha_26 (03-12-2026, escrito por Claude; área: efectos de habilidades) — en curso

Base: el `_25`. Diseño `Docs/habilidades/EFECTOS_DISENO.md`, plan `Docs/habilidades/EFECTOS_PLAN.md`.

- **Tarea 1 (exportador)**: `Scripts/extraccion/export_psp_efectos.py` (nuevo) → `c<pers>_r<n>.bin` (paquete de
  efectos de cada ranura del archivo de técnicas `0x599 + pers × 10`, cabecera del conjunto en la entrada 4; no se
  escribe si la ranura no tiene efecto: c2 r0 / r3, c14 r0, c15 r3), `c<pers>_kb.bin` (r5[3] y r5[4], ki blasts, como
  BT3C anidados: tipo de entrada 2) y `comun_eft.bin` (archivo común 3 con solo los 14 conjuntos de `EftImpactMgr_Init`).
  Formato BT3C v1 de la carga (bytes del juego; recursos convertidos a BT3T). `test_export_psp_efectos.py`: 7 pruebas
  (formato, recorrido como `EftEmit_LoadSet`, ranuras sin efecto, texturas, ki blasts anidados, 14 conjuntos,
  tamaños). Tamaños: mayor personaje c16 673 184 B (5 ranuras + kb), `comun_eft.bin` 662 304 B. Añadido a
  `exportar_personajes.sh`. Solo Python: el C# y `huellas.txt` tras la foto del punto de control 1.
- **Tarea 2 (biblioteca de emisores)**: `Logic/src/efectos/emisor.rs` (nuevo): lo genérico de `carga.rs` (`Archivo` con
  BT3C anidados, `Conjunto::leer(arch, cabecera, id)`, `Instancia` = EftEmitState + huecos de nodos, `crear_partes`,
  `escala_paso`, el tipo 5) y la reserva común de partes `Partes` (una para todo, como el juego; `static PARTES` en
  `main.rs`, que la avanza a 30 Hz y la dibuja). Cada parte guarda su hoja como `(id del conjunto << 16) | entrada`.
  `carga.rs` queda como la tarea `EftCharge` sobre la biblioteca. El dibujo de las partículas pasa a
  `efectos/dibujo/ptcl.rs` (solo en la PSP, `cfg(target_os = "psp")`), así el simulador compila `ptcl.rs`, `carga.rs`
  y `emisor.rs`. Prueba de referencia `carga_igual_que_antes` (carga de Goku Mid, 300 pasos, fijada con el código de
  antes): mismos números después. Nuevas: `conjunto_tecnica_c1_r2` (28 emisores en 7 grupos), `reserva_llena_no_rompe`,
  `escala_tiempo_cero`. 30 pruebas; el EBOOT compila.
- **Tarea 3 (línea de tiempo)**: `Logic/src/efectos/linea_tiempo.rs` (nuevo): `EftTechEvt` (eft_k.c) y los
  temporizadores de `EftShot_Start` / `EftShot_GetLeadTime` (eft_h.c): eventos START / FIRE / END / 0x10..0x200 /
  ABORT desde los atributos de la animación (o la tabla de fotogramas de las skills), flag 0xA7 al acabar el adelanto
  (25 pasos; 24 con sub 5; Ultimate 39, 24 con sub 5, 21 la 0x268, 0 la 0x290), END cuando acaba la vida − 1 tras el
  FIRE, STOP / RESTART / EXPIRE. Diferencia: el juego avanza los temporizadores en el dibujo; aquí en el mismo paso de
  30 Hz, después de los eventos. `anim::atributos(mov, f0, f1)` = eventos con fotograma en (f0, f1]
  (`BtlObjAnim_UpdateEvents`). 10 pruebas nuevas (adelantos, A7, fin, abortar, borrado, parado, tabla de fotogramas,
  skills, parar, atributos cruzados). 40 pruebas; EBOOT compila.
- **Tarea 4 (cinta, tipo 17)**: `Logic/src/efectos/partes/cinta.rs` (nuevo): `EftRibbon` (eft_ab_c.c, las dos mitades):
  40 cintas y reserva común de 500 nodos (por turno), claves de la definición (`EftRibbon_LoadKey`; `UpdateKeys`
  desde su versión no idéntica, con el divisor de la segunda mitad guardado), pulsos de anchura y de color, fundido
  de entrada y de salida, vida, retrasos de `EftSetDef` unk5 / unk6 / unk7, tope de nodos unk3; clase 0 (tira entre
  dos puntos, nodos = distancia / 60 + 4 hasta 32), 1 y 2 (estelas). `Logic/src/efectos/dibujo/cinta.rs` (nuevo):
  `DrawStrip` / `DrawKind1` / `DrawKind2` en el GE, un dibujo por textura y cinta. Aproximaciones: los sprites de los
  codos de la clase 2 como cuadros de cara a la cámara en el mundo; mezcla impar aditiva / par normal (como las
  partículas); no se manda una cinta sin anchura o sin alfa; la textura se repite en u. `emisor.rs`:
  `EftEmit_SpawnType17` (primer punto = hueco + unk10 × dir, segundo = el punto del emisor + unk14 × dir;
  RESTART) y la cinta en `Partes` (paso y dibujo, antes que las partículas). Simulador: `sceIoOpen` con un
  descriptor por archivo (las pruebas en paralelo compartían uno y alguna salía antes de tiempo dando un aprobado
  falso). Pruebas `cinta_nace_en_su_nodo`, `cinta_dura_lo_del_juego` (8 pasos tras el STOP), `cinta_sigue_la_cabeza`
  con la cinta del Kamehameha de Goku (Mid). 43 pruebas; EBOOT compila.
- **Tarea 5 (sprites, tipo 16)**: `Logic/src/efectos/partes/sprite.rs` (nuevo): `EftBill` (eft_z.c; es el mismo
  módulo que `EftLine`): 40 sprites, claves de la definición (`EftLine_SetKey` / `EftLine_Animate` escritas sobre
  `EftBillKey`: u / v / q = pulso de color, ancho / largo = w / h, b / c = pulsos de ancho y alto), giro, hoja de
  fotogramas (columnas o filas 0 cuentan como 1), fundidos, vida, retrasos unk5 / unk6, "delante".
  `Modulo::esquinas`: forma 0 = cuadro de cara a la cámara de semilado w / 16 × h / 16 en el mundo (EftGfx_DrawSprite
  pasa el tamaño a 1/16 de píxel; EftPrim_DrawQuadDepth recibe w · 0,0625), girado; forma 1 = de pos ± lado · w a lo
  largo de dir · h. `Logic/src/efectos/dibujo/sprite.rs` (nuevo): un dibujo por sprite; mezcla impar aditiva / par
  normal; "delante" sin prueba de profundidad. `emisor.rs`: `EftEmit_SpawnType16`; `crear_partes` recibe los tipos
  de parte que crea (el aura de carga sigue solo con partículas hasta la tarea 20: su conjunto también tiene tipo 16 y
  cambiaba el aura ya confirmada en la PSP); `Instancia::handle` para las pruebas. Arreglo de la tarea 4: los sprites
  de los codos de la cinta de clase 2 son 1/16 del tamaño (mismo `EftGfx_DrawSprite`). Pruebas
  `billboard_nace_en_su_nodo`, `billboard_dura_lo_del_juego` (4 pasos tras el STOP), `billboard_mira_al_ojo`. 46
  pruebas; EBOOT compila.
- **Tarea 6 (partes animadas, tipo 14)**: `Logic/src/efectos/partes/animado.rs` (nuevo): `EftAnimPart` (eft_aa.c) y
  su objeto `EftSprAnim` / paquete "V000" (eft_ae.c): 32 partes, hasta 16 capas por paquete; cada capa interpola
  entre claves posición, giro, escala y color (`FindKey` / `GetKeyT`, `Vec3_Lerp` / `Vec4_Lerp` = a · t + b · (1 − t)),
  avanza 2 · speed por paso, bucle solo con `EFT_SPR_LAYER_LOOP` (sin la bandera el loopCount no cuenta), fundido
  de la capa, giro acumulado, temblor, parpadeo y rejilla de fotogramas con las tablas UV del ejecutable
  (gEftSprGridUv*, 0x2C4390: por filas; la 3x3 con paso 0,33); la parte: retraso unk5, vida, espera unk6, fundido
  unk7 y modo de dibujo unk4 (banderas de EftAnimPart_Draw). Cuadro de 10 x 10 (esquinas ±5) escalado y girado por la
  capa y por el tamaño del objeto, de cara a la cámara o en el marco de `EftSprAnim_BuildDirMtx`.
  `Logic/src/efectos/dibujo/animado.rs` (nuevo): dos triángulos por capa, o cuatro cuartos con la textura en espejo
  (gEftSprSubdivCorner) con `EFT_SPR_LAYER_SUBDIV`; CLAMP en s y t; mezcla impar aditiva / par normal; modos 1 / 2
  sin prueba de profundidad. `emisor.rs`: `EftEmit_SpawnType14` (MOVE siempre al punto desplazado) y la reserva en
  `Partes`. Aproximaciones: generador aleatorio propio; base de la vista sacada del ojo; giro X, luego Y, luego Z.
  Pruebas `v000_fotograma_en_su_paso`, `animparte_nace_en_su_nodo`, `animparte_dura_lo_del_juego`. 49 pruebas;
  EBOOT compila.
- **Tarea 7 (rayos tipo 2 y cadenas tipo 18)**: `Logic/src/efectos/partes/rayos.rs` (nuevo): `EftRays` (eft_o.c): 3
  partes, reserva de 20 rayos (10 por parte); cada rayo interpola sus claves de alto / ancho / color, parpadea su
  longitud entre lenA y lenB en flickTime, gira, aparece con su retraso y se dibuja como un cuadro de cara a la cámara
  que sale del punto de la parte. `Logic/src/efectos/partes/cadena.rs` (nuevo): `EftChain` / `EftArc` (eft_s.c, las
  dos mitades): 10 partes, hasta 16 tiras por parte, reserva común de 500 nodos repartida por turno
  (`EftChain_AllocNodes`); claves (`SetKey`, `BlendKeys` con sus rarezas: filas 2 / 4 / 6 con la diferencia de la
  anterior, la 20 con la de la 9, pasos sin π), crecer / encoger, pulso, multiplicador de color, fundidos, temblor,
  reptado (clase 1) o deriva, ráfagas cada spawnWait, espera del final y muerte cuando no queda tira. Dibujo en
  `Logic/src/efectos/dibujo/rayos.rs` y `dibujo/cadena.rs` (nuevos): cinta de cara a la cámara por pares de nodos,
  uv (0,0) (0,1) (1,0) (1,1), color de cada nodo en su lado; capa impar aditiva / par normal; `EFT_ARC_WHITE` sin
  prueba de profundidad. `emisor.rs`: `EftEmit_SpawnType2` y `SpawnType18` y las dos reservas en `Partes`.
  `export_psp_efectos.py`: arreglado, se dejaba la última entrada de cada paquete (las claves b del emisor 27);
  re-exportados los 6 personajes y `comun_eft.bin`. Pruebas `rayos_nacen_en_su_nodo`, `rayos_duran_lo_del_juego`,
  `rayos_parpadean_en_su_periodo`, `cadena_nace_en_su_nodo`, `cadena_une_sus_extremos`, `cadena_dura_lo_del_juego`,
  `test_ultima_entrada_hasta_el_final`. 55 pruebas; EBOOT compila.
- **Tarea 8 (ranuras y clase 0)**: `Logic/src/efectos/tecnicas.rs` (nuevo): `DefRanura` (EftShotParam / EftJDef;
  `de_super` lee BtlSuperData de `c<pers>_param.bin` +0x600: id, vida, velocidad ×10 km/h → por paso, giro, escala,
  flagsA, forma +0x99, clase +0x138), `Ranuras` (EftShotChar: 5 ranuras con su conjunto, hasta 2 instancias cada
  una, una línea de tiempo por luchador como EftTechEvt) con `cargar`, `empezar` (EftShot_Start), `paso`,
  `registros`, `resultado`, `a7`, `a8`. Clase 0 = `EftBlast` (eft_j.c): START apunta, FIRE pone la cabeza en la boca
  (hueco 1 = n[1][0]) y la cola en el nodo 0x11, un paso quieta y luego cabeza += dir × velocidad (persecución con
  `EftAim_Home` si giro > 0), END / ABORT empiezan el final, muere tras los cuadros de final del conjunto (0 en el
  Kamehameha: el paso siguiente) y pone 0xA8; registro de golpe por paso con radio = radio × anchura de estela
  (`EftEmit_UpdateTrailWidth`), cápsulas desde la boca con la forma 1; tamaño con la carga; huecos de nodos ligados
  la primera vez que sale su evento y congelados con el ABORT (`EftEmit_UpdateNodes`); los emisores con la cabeza,
  la dirección y drawScale. Pruebas `ranura_de_super_kame`, `cabeza_nace_en_la_boca`, `avanza_shotspeed` (la cinta
  acaba en la cabeza), `radio_por_anchura_de_estela`, `a8_al_terminar`, `abortar_empieza_el_final`,
  `efectos_parados_en_hitstop`. 62 pruebas; EBOOT compila.
- **Tarea 9 (enganche con la batalla)**: `batalla.rs`: `EfeTec` (hay por ranura, 0xA7, 0xA8, rayo cabeza / cola /
  radio, resultado del golpe); con efecto, la carga acaba con 0xA7 y el rayo con 0xA8 (BtlAct_SuperHandler) en vez
  de los tiempos aproximados, y el proyectil del rayo toma cabeza, cola y radio del EftBlast (barrido contra el
  escenario y cilindro del rival con el radio del efecto); `dibujar_sustituto`: el cilindro sustituto de
  `escena::dibujar_disparo` ya no se dibuja para un rayo con efecto. `main.rs`: carga de `c<pers>_r2..4.bin` y de
  BtlSuperData al empezar y al cambiar de personaje (`cargar_tecnicas`), eventos de nodo de la animación →
  `poner_nodo`, atributos de la animación → línea de tiempo, paso de 30 Hz con apuntado y pecho del rival
  (persecución) → `paso_con_batalla`; contador `Ef` en el OSD (último paso de 30 Hz). Sin paquete de efectos todo
  queda como antes (salidas del simulador idénticas en los personajes 0, 1, 2, 14 y 16). Pruebas
  `kamehameha_carga_hasta_a7`, `kamehameha_golpe_con_radio_del_efecto`, `cambio_de_personaje_mata_efectos`,
  `rayo_con_efecto_sin_sustituto`. 66 pruebas; EBOOT compila. PPSSPP (capturas `efe_kame_c_*`): esfera y
  relámpagos en las manos en la carga, rayo azul y blanco del paquete, golpe 7270 y rival derribado, sin cuelgues,
  60 FPS. Coste: Ef 53–56 µs; `Car` (carga + técnicas + simulación y dibujo de todas las partes) ~270 µs en los
  cuadros sin paso y ~1 900–2 200 µs en los cuadros con paso de 30 Hz durante el rayo (38 µs en reposo): por encima
  del margen de 1000 µs en PPSSPP; falta medirlo en la PSP real.
- **Punto de control 1 (foto de la PSP real)**: el Kamehameha se ve bien ("Es perfecto"); durante el rayo, FPS 36
  (GE 30,8 ms, CPU 12,8 ms, Car ~6 800 µs, Ef 260 µs). El usuario lo acepta: criterio para los efectos de
  habilidades = al menos 30 FPS mientras se lanzan. Aparte: el rival (réplica del modelo del jugador) se dibuja
  delante del rayo; el usuario pide un rival con su propia lógica (fuera de este cambio).
- **Tarea 10 (extractor en C#)**: `BT3Extractor.cs` exporta `c<pers>_r0..4.bin` (borra el de una ranura sin grupos),
  `c<pers>_kb.bin` y `comun_eft.bin` (`ExportarRanuraEft`, `ExportarKbEft`, `ExportarComunEft`, con `RecorrerEft`,
  `ConvertirEft` y `Bt3c`), mismos bytes que `export_psp_efectos.py`: los 33 archivos idénticos con el AFS original.
  `huellas.txt` regenerado: 109 archivos, 0 distintos, 0 sin huella.
- **Tarea 11 (ki blasts, `EftKiBlast`, eft_r.c)**: `efectos/kiblast.rs`: dos listas (20 / 10 huecos, tipo de registro
  0 → lista 1, si no lista 2) con `c<pers>_kb.bin`; nace en el nodo del evento con prev en el nodo 0x11, persigue
  solo fijado (y no a 90° o más), avanza velocidad × 10 × 1000/3600/30 por paso de 30 Hz, crea sus partes con
  escala = radio, vida = tiempo × 30; al acabar la vida o al golpear: punto de golpe, reinicio de las partes
  (`crear_partes_reinicio`, GetResetFlags) y fin de la estela (`acabar_estela`, grupo 17). Registro de golpe con
  esferas en pos y prev, radio = radio × anchura0 de la cabecera. `batalla.rs`: el disparo de ki blast, si el
  personaje tiene su lista, pide el efecto (`EfeTec.kb_lanz`) y el proyectil toma la posición del efecto
  (`kb_del_efecto`: barrido contra escenario y cilindro del rival); el resultado vuelve al efecto (`kb_res`).
  `main.rs`: carga de `_kb.bin`, hojas 11 / 12, paso de 30 Hz tras las ranuras. No portado: desvío / reflejo,
  TestMemberUnk70, UpdateAlive. Pruebas `kiblast_sale_del_nodo_del_evento`, `kiblast_persigue_solo_si_fijado`,
  `kiblast_parado_en_hitstop`, `kiblast_crea_partes_en_su_primer_paso`, `veinte_como_maximo`,
  `kiblast_golpea_con_el_efecto`. 72 pruebas; EBOOT compila. PPSSPP (capturas `efe_kb_r_*`): destello en la mano,
  estela hasta el rival, golpe de 220, 60 FPS.
- **Tarea 12 (impactos, `EftImpact`, eft_v_b.c)**: `efectos/impacto.rs`: lista de 30 tareas con los 14 conjuntos de
  `EftImpactMgr_Init` leídos de `comun_eft.bin` (6 de golpe: 0xC, 0x20, 0x25, 0x4C, 0x66, 0x73; 8 de explosión: 0x88,
  0x91, 0xA4, 0xB9, 0xF2, 0x11A, 0x137, 0x158); id → conjunto (`EftImpact_GetSet`) y huecos de nodos en el punto
  (`EftImpact_GetNodeMask`, también las peticiones del primer paso); la explosión sube `subida` por paso; acaba cuando
  no le queda ninguna parte viva (`emisor::Instancia::vivas` = EftEmit_UpdateAlive) y pasan sus frames de final.
  Quién lo pide: el ki blast al acabar en un luchador o en el escenario (EftHit_SpawnBlastImpact: explosión 0 con
  escala 1, o la 1 con 0.6 si el tipo del registro es 1; sube 0.2 sobre un luchador y 1.0 en el escenario; `kb_res`
  lleva ahora si golpeó a un luchador) y la técnica (EftHit_SpawnTechImpact: impactFx / impactScale de BtlSuperData
  +0xA5 / +0x84 sobre un luchador con subida 0.5, groundFx / groundScale +0xA2 / +0x78 en el escenario con 1.0; una
  vez por instancia). `main.rs`: `comun_eft.bin` se lee una vez al arrancar (búfer de 656 KB), hojas con el id 20, paso
  de 30 Hz tras los ki blasts; los ki blasts y los impactos se vacían también al cambiar de forma (`cargar_carga`
  vacía las partes de las que tienen asas). Arreglo: 123 líneas de `main.rs` se habían guardado con doble
  codificación (UTF-8 leído como ANSI) durante la tarea 11; restauradas. Sin portar: las chispas de golpe de los
  ataques cuerpo a cuerpo (grupo 0, `btl_char_fx.c`: el módulo las admite, nadie las pide aún), el polvo de suelo
  (EftGndDust), el impacto del golpe de rush en el nodo 0x11 del rival. Pruebas `impacto_en_el_punto`,
  `treinta_como_maximo`, `impacto_no_toca_el_combate`, `rayo_deja_su_impacto`. 76 pruebas; EBOOT compila. PPSSPP
  (capturas `efe_kb_imp_*`, `efe_kame_imp_*`): explosión anaranjada en el rival al golpear el ki blast (se apaga en
  ~0,5 s); destello blanco grande del Kamehameha de Goku Mid (impactFx 3, escala 1) tras el golpe; 60 FPS.

## RemakePSPAlpha_25 (03-12-2026, escrito por Claude; área: escenario, colisiones) — en curso

Base: el `_24`. Diseño `Docs/escenarios/COLISIONES_DISENO.md`, plan `Docs/escenarios/COLISIONES_PLAN.md`.

- **Tarea 1 (exportador)**: `Scripts/extraccion/export_psp_colision.py` (nuevo) → `e<NN>_col.bin` ("BT3C" v1): los
  triángulos sólidos de la malla de colisión del juego (zonas en `m+0x38/0x3C`, límites en `m+0x40`), recortados al
  círculo de radio + 10 m, en coordenadas del port, sin repetir, con su plano y una rejilla de celdas de 8 m. Modelo de
  referencia de las consultas en `colision_ref.py` (suelo, mover esfera, barrer esfera, como `StgGround_TestTri`,
  `StgCol_PushSphere` y `ColSweep_TestTri`). `test_export_psp_colision.py`: 13 pruebas (formato, celdas, recorte,
  conversión, suelo frente a fuerza bruta, pared, paso rápido, barrido de cara / arista / cámara, fuera de la
  rejilla, los 40 escenarios ≤ 512 KB con suelo en las salidas). Yermo: 188 068 bytes, 3 982 triángulos (de 8 457),
  2 426 vértices, 33 × 33 celdas, radio 120 m, techo 35 m; peor escenario (3) 340 468 bytes. El suelo de colisión
  coincide con el terreno dibujado del LOD 0 (300 puntos al azar: diferencia 0,000 m).
- **Tarea 2 (consultas en el port)**: `Logic/src/combate/colision.rs` (nuevo): carga `assets/e<NN>_col.bin` en un
  búfer estático de 512 KB, valida la cabecera y las secciones, y da `suelo`, `mover_esfera` (pasos de radio/2, como
  `StgCol_SplitStep`) y `barrer_esfera` (cara / esquina / arista, solo caras de frente; la cámara ignora 0x04000000).
  Sin reservas de memoria; cada triángulo se prueba una vez por consulta (marca por sello). 7 pruebas en el
  simulador (pared, paso rápido, barrido, esquina, arista del suelo, fuera de la rejilla, cabecera mala); 4
  mutaciones a mano (empuje al revés, sin esquinas, suelo flojo) hacen fallar al menos una prueba cada una.
  `test_colision_cruce.py`: el suelo de 41 × 41 puntos del Yermo da lo mismo en Rust y en Python (< 1e-3, mismos
  huecos). Orden `colision` del simulador. EBOOT compila (aún sin usar).
- **Tarea 3 (luchadores: suelo, paredes, límites)**: `colision::Cuerpo` (suelo, flag 0xF `en_suelo`, flag 0x1F
  `contra_pared`) en `Batalla` y `Rival`; `colisionar()` en cada paso de 60 Hz tras `paso` y el movimiento de raíz
  (`main.rs` y simulador): esfera del cuerpo barrida (nodo 0x11 + 0,12 m, radio 0,41 m), sonda del suelo desde su
  centro y `actualizar_suelo` (port de `BtlColl_UpdateGround`, margen de pegado). Las comprobaciones de suelo = 0
  de `batalla.rs` y `rival.rs` pasan a la altura sobre `cuerpo.suelo`; radio `radio − 10 − 0,41` y techo del mapa.
  Al cambiar de mapa se cargan `e<NN>_col.bin` y se reinicia el contacto. Menú Mapa: fila «Colisiones: Si/No»
  (índice 11). OSD línea 1: `Col` (µs de colisiones del cuadro; la RAM sin su máximo para que quepa).
  Pruebas del simulador con el Yermo real: `subir_ladera`, `bajar_ladera_pegado`, `andar_contra_roca` (en vuelo
  contra un saliente: en el suelo jugable no hay paredes verticales), `sin_suelo_conserva`, `limite_radio`,
  `sin_colisiones_igual_que_antes`; 3 mutaciones detectadas; las 5 salidas del simulador sin mapa, idénticas a las
  de antes. PPSSPP (`col_andar_*`, `col_ladera_*`): 60 FPS, `Col` 16–25 µs (emulado). Nuevo
  `Docs/escenarios/COLISIONES.md`. PSP real: `Col` 80 µs quieto, 140 µs en dash; los FPS (57 quieto) los limita el GE (17,7 ms), como antes.
- **Tarea 4 (reacciones a la altura, caída fiel)**: tabla de las llamadas del original en `COLISIONES.md` (11
  portadas, el resto pendientes porque el port no tiene esas acciones o efectos). Nuevo: el margen de pegado se anula
  con el vuelo (flag 0xE); neutral deja el vuelo a menos de 0,046 m (`btl_act_d.c:388`); el rival cae (0xD9) desde
  el retroceso alto (`:3115`) y desde tumbado sin suelo (`:3454`), frena la vertical empujado a más de 1 m (`:2980`)
  y aterriza contra una pared (`:3531`). Pruebas: `andar_por_un_desnivel` y `aterrizar_en_roca` (meseta del Yermo
  en (-63, 61): 27 m arriba, 13 abajo), una por umbral (`neutral_deja_vuelo_umbral`, `retroceso_cae_umbral`,
  `tumbado_cae_umbral`, `empujado_frena_umbral`, `cayendo_aterriza_en_pared`); 5 mutaciones detectadas; salidas del
  simulador sin mapa idénticas. 20 pruebas.
- **Tarea 5 (cámara)**: `camara_juego.rs`: barrido de 0,2 m de la mira al ojo (`BtlCam_TraceStage`); si toca, la
  cámara se dibuja en el contacto (el ojo suavizado no cambia). También la cámara de demostración de técnicas
  (`btl_demo_cam.c:276`). Prueba `camara_contra_ladera` (cara de 62° del tri 2343): antes el ojo quedaba 0,7 m dentro
  de la roca; ahora a 0,20 m fuera.
- **Tarea 6 (ki blasts y técnicas)**: `mover_proyectiles`: cápsula de la cabeza anterior a la nueva contra el
  escenario (`EftDet_TestStage`, radio ≥ 0,008 m); el avance se corta en el contacto; el blast desaparece y el rayo
  queda cortado (`parado`); vida hasta 1,5 radios del mapa. Pruebas `blast_contra_suelo` (desaparece justo en el paso
  del contacto), `rayo_cortado_en_roca` (cabeza a 0,22 ± 0,01 m de la malla), `blast_limite_del_mapa`; 3 mutaciones
  detectadas; 24 pruebas; salidas del simulador sin mapa idénticas. PPSSPP (`col_blast_*`): 60 FPS, Col 19–32 µs.
  `batalla.rs` vuelve a CRLF (las ediciones con sed lo habían pasado a LF).
- **Tarea 7 (documentación)**: `COLISIONES.md` completo (cómo exportar otro mapa, formato, consultas, luchadores,
  reacciones, cámara, disparos, lo que no es del juego, pendientes); `MAPA.md` ya no dice «sin colisiones». Solo el
  escenario 0 tiene terreno en el port; los 40 se exportan y pasan `test_escenarios_reales`.
- **Tarea 8 (extractor en C#)**: `BT3Extractor.cs` tiene `ExportarColision` (mismo algoritmo que
  `export_psp_colision.py`) y escribe `e<NN>_col.bin` junto al cielo y al mapa de cada escenario. Da los mismos bytes
  que Python (188 068 B, mismo SHA-256). La primera versión difería en 4 bytes: el signo de un 0 en la «y mínima» de
  4 triángulos, porque `Math.Min` de .NET se queda con el segundo valor en un empate y `min()` de Python con el
  primero. Ahora hace la comparación a mano. `huellas.txt` tiene 76 líneas (la nueva es `e00_col.bin`; las otras 75
  no cambian). Con el AFS original, el extractor da 0 distintos y 0 sin huella (6 s).
- **Revisión final (revisor nuevo, modelo más capaz)**: 3 problemas importantes, corregidos con pruebas que antes
  fallaban y ahora pasan:
  - El luchador podía quedar enterrado al cambiar de mapa o activar las colisiones si el suelo nuevo estaba más de
    1,2 m por encima. Ahora, en el primer paso tras reiniciar el `Cuerpo` y sin suelo bajo la esfera, se busca el
    suelo desde arriba y el luchador sube a él (prueba `reinicio_bajo_ladera`).
  - Una colocación de más de 5 m contaba como avance para el margen de pegado (6 m daban 12,1 m de margen). Ahora el
    margen no cuenta ese avance (prueba `colocacion_sin_margen`).
  - Los exportadores quitaban la otra cara de un triángulo de dos caras (la clave de repetidos no tenía en cuenta el
    giro). Ahora la clave conserva el giro, empezando por el vértice menor (prueba `test_repetidos_y_dos_caras`).
    `e00_col.bin` no cambia; el escenario 3 pasa de 7664 a 7665 triángulos, con los mismos bytes en C# y en Python.
  - Resultados: 26 pruebas del simulador, 15 de Python, 76 huellas con 0 distintos, y el EBOOT compila.

## RemakePSPAlpha_24 (03-12-2026, escrito por Claude; área: escenario, rendimiento del GE) — en curso

Base: el `_23`. Diseño `Docs/escenarios/LOD_DISENO.md`, plan `Docs/escenarios/LOD_PLAN.md`.

- **Tarea 1 (diagnóstico)**: fuera las medidas temporales de `escenario.rs`; línea de depuración con los contadores
  del terreno (`Tm`, `Lm`, `T`, `G`, `C`, `R`) y menú Mapa con Terreno / Transparentes / Caras traseras / Filtro
  (`escenario::Diag`). PPSSPP: todo se ve como antes; el terreno es antihorario. Fotos en la PSP (menú): terreno ~34 ms
  de GE, de ellos ~21 ms leyendo texturas; caras traseras ahorran ~7 ms. Opciones Texturas y Mipmaps añadidas.
- **Tarea 6 adelantada (mipmaps)**: `e00_mapa_tex.bin` BT3T v2 con mipmaps (`mipmaps_psp.py` + pruebas, `comprobar_mapa.py`,
  `MipmapsPsp` en C#, mismos bytes, `huellas.txt` regenerado: 75 archivos, 0 distintos; antes ya fallaba
  `e00_mapa.bin` por no haberse regenerado tras la versión 2), `texpack.rs` con niveles, caras traseras por defecto.
  Fotos PSP: GE 37,9 → 18,5 ms en el menú (30 FPS); en batalla GE 17,8 ms. Opción Pixeles (recorte 1 x 1): el coste
  que queda es por triángulo, no por píxel.
- **Tareas 3–5 (dos niveles, sin simplificar aún)**: `e00_mapa.bin` versión 3 (128 m + 32 m con trozos de 8 m, sin el
  nivel de 2 m, campo `error`), 7,4 → 2,9 MB; recorte ajustado a la pantalla; listas 576 KB. PPSSPP: triángulos
  −47 % en el menú, −30 % en batalla, sin huecos. Pendiente: fotos en la PSP real y la simplificación (tarea 2).
- **CPU y GE a la vez** (fuera del plan): dos listas del GE de 256 KB en contexto Send; el GE dibuja el cuadro k−1
  mientras la CPU hace la lógica y arma el k (el cuadro dura max(CPU, GE)). Búferes por cuadro duplicados por paridad
  (escenario, cielo, disparos), espera al GE antes de cada carga, OSD `Lis`, `C`/`G`/`E`. PPSSPP bien; fotos PSP pendientes.
- **Tarea 2 (simplificación)**: `simplificar_mapa.py` (+7 pruebas) y su copia en `BT3Extractor.cs` (mismos bytes),
  LOD 1 simplificado por raíz con error de 1 px donde se usa, LOD 0 partido a 8 m solo cerca del centro.
  `e00_mapa.bin` 2,95 → 2,08 MB; `huellas.txt` regenerado (75/0). PSP: menú **60 FPS** (GE 16,7 → 15,7 ms); batalla
  30 FPS (GE 22,3 ms, la diferencia con el menú no es del terreno). OSD `Tm<total>/<raíces>`.

- **Batalla, coste del terreno**: ~9,8 ms de GE (Terreno No → 60 FPS), proporcional a los triángulos. Tiras de
  triángulos (`tiras_mapa.py` + 9 pruebas) **aparcadas**: los lotes son diminutos (5 371; 1 719 de un solo
  triángulo) y la tira solo baja de 3 a 2,78 índices por triángulo. Ahora se mide si el coste es por lote: OSD
  `Lm` = lotes dibujados y `X` = cambios de textura (en lugar de `T`), opción **Estados: Uno** (mismas llamadas sin
  cambiar de textura, ya quitada). PPSSPP menú: 864 lotes, 501 cambios de textura, 8 353 triángulos.
- **Dibujo por textura**: fotos PSP con la opción de medida «Estados: Uno» (ya quitada): cada cambio de textura
  costaba ~3,9 µs de GE (515 en batalla, ~2 ms) y ~0,7 ms de CPU. Ahora `escenario.rs` hace al cargar sublistas por
  tesela y (grupo, textura) y dibuja lo visible ordenado por (grupo, textura): una textura cada vez para todas las
  teselas; los grupos 3, 4 y 5 quedan en el orden del juego. Listas 576 → 256 KB. PPSSPP: imagen igual, cambios de
  textura 501 → 20 (menú), RAM 11 861 → 11 414 KB. Fotos PSP pendientes.
- Foto PSP del dibujo por textura (batalla): X 20, GE 22,1 → 20,5 ms; la CPU del mapa apenas baja (1 581 → 1 470 µs).
- **Tarea 7 (vértices de 16 bytes)**: `e00_mapa.bin` **versión 4**: lote de 56 bytes con `tipo` y la escala de u v,
  tesela con `escala`; vértice de tipo 1 = u16 u v, color, s16 x y z relativos a la tesela (`compactar`: ≤ 1 cm,
  ≤ 1/16 de texel; los 5 371 lotes del Yermo caben). 2,08 → 1,63 MB. `comprobar_mapa.py --mapa` (FALTA con la v3,
  OK con la v4). Port: cada sublista pone la matriz de modelo de su tesela y la escala de u v de cada lote; el camino
  de la CPU decodifica a flotante (las piezas recortadas siguen en el mundo); al terminar, modelo identidad.
  Listas 384 KB, `MALLAS` 1 664 KB. PPSSPP: misma imagen, RAM 11 414 → 10 454 KB. Solo en Python: el C# y
  `huellas.txt` después de la foto en la PSP. Tiras (`tiras_mapa.py`) descartadas por ahora: con las piezas del
  terreno solo bajan a 2,66 índices por triángulo.
- Foto PSP de los vértices de 16 bytes: GE igual (20 494 µs), CPU del mapa +340 µs y grietas: **deshecho** (formato
  v3; el código queda en el historial de esta entrada, no en el proyecto).
- **Lotes por tesela y textura**: `SUB0` 8 → 32 m, 5 371 → 1 092 lotes, `e00_mapa.bin` 1,56 MB. PPSSPP: misma
  imagen, batalla 876 → 208 dibujos. Fotos PSP pendientes; el C# y `huellas.txt` después.
- **Menos triángulos en el terreno (A, B y C)**, tras medir que el GE cobra ~1 µs por triángulo:
  - A: el LOD 0 son los mismos trozos que el LOD 1 (sin partirlos a 8 m: `lim1` quitado), en teselas de 32 m. Lo
    cercano que el GE no dibuja bien sigue yendo a la CPU.
  - Las teselas del LOD 0 también se simplifican, cada una con el error del peor caso de la cámara de combate y con
    fijas las posiciones de los bordes de las raíces y las que comparten dos teselas: sin grietas ni uniones en T.
  - B: `UMBRAL_PX` 1 → 2 px (exportador y `escenario.rs`).
  - C: capas mezcladas (grupos 3 a 5) solo a menos de `R_MEZCLA` = 80 m del centro (23 821 → 20 051 triángulos del
    juego; 21 → 20 texturas).
  - Port: una tesela sin hijas ya no pasa a la CPU por su error (no hay nada más fino); `MALLAS` 2 948 → 1 056 KB.
  - `e00_mapa.bin` 1,56 → 1,04 MB (LOD1 12 262, LOD0 12 090 triángulos). Simulación del recorrido (cámaras de
    combate): medio 9 715 → 5 193 triángulos, peor 17 474 → 9 339. PPSSPP: menú Tm 8 353 → 4 351, batalla
    8 654 → ~4 300, misma imagen salvo las capas lejanas. Fotos PSP pendientes; el C# y `huellas.txt` después.
  - Medido y descartado: raíces de 64 m y el LOD 1 simplificado para una cámara más cercana al centro (< 1 %). Con
    error fijo de 8 m el LOD 1 solo baja a 7 189: el simplificador está limitado por las costuras de textura y los
    bordes, no por el presupuesto.
- Foto PSP de A+B+C (batalla): Tm 4 330, G 20 500 → 17 100 µs (~0,8 µs por triángulo quitado), sigue a 30 FPS
  (hace falta G < 16 667). Map (CPU) 1 600 → 2 100 µs.
- **Descarte por lote en el borde de la vista**: el 34 % de lo que se dibujaba caía fuera de la vista (simulación).
  `SUB0` 32 → 16 m y en los dos niveles (3 955 lotes, `e00_mapa.bin` 1,41 MB, `MALLAS` 1 392 KB). Una tesela que el
  GE dibuja tal cual y corta el borde de la vista se dibuja lote a lote, cada uno probado con su esfera; las que están
  enteras dentro siguen con sus sublistas. OSD: `Mr` µs del recorrido del árbol y `Mc` µs del camino de la CPU (en vez
  de los triángulos de las raíces). PPSSPP: batalla Tm 4 330 → 3 833, Lm 143 → 728, Map 538 → 830, misma imagen.
  Foto PSP pendiente.
- Foto PSP de los lotes de 16 m (con el mapa nuevo): Tm 4 330 → 3 833 pero Lm 143 → 728, G 17 108 → 17 409 µs y Map
  1 909 → 3 146 µs (Mr 173, Mc 804, el resto 690 → 2 170: ~2,5 µs de CPU y ~1 µs de GE por cada dibujo suelto más).
  **Deshecho**: `SUB0` otra vez 32 m solo en el LOD 0, sin el camino lote a lote (`MALLAS` 1 056 KB). Se quedan `Mr` y
  `Mc` en el OSD. Lo que queda de la CPU del mapa en combate: ~170 µs el recorrido, ~800–1 050 µs el camino de la CPU,
  ~700 µs ordenar y mandar las sublistas.
- **Árboles aparte** (petición: aclarar las copas y un solo árbol de verdad en pantalla). Los 22 árboles del Yermo
  (copa: textura 19, alfa recortado en el grupo 2; tronco: 18) eran ~6 500 triángulos del juego y ~37 % de lo que
  dibujaba el terreno. `arboles_mapa.py` (nuevo, con `test_arboles_mapa.py`) los separa por tronco, aclara la copa
  (quedan el 60 % de las tarjetas, las de fuera) y hace la silueta (128 x 128, 8 bits, del árbol más cercano al
  centro, vista de lado). Salida nueva `e00_arboles.bin` ("BT3A", 195 920 bytes); la silueta es la última entrada de
  `e00_mapa_tex.bin`. `e00_mapa.bin` 1,04 → 0,62 MB (LOD1 8 252, LOD0 7 897). Port: solo el árbol visible más cercano
  a la cámara se dibuja de verdad (~229 triángulos; lo pegado a la cámara por la CPU); los demás, como un rectángulo
  que gira para mirar a la cámara con su color medio (2 triángulos). Simulación: terreno medio 5 193 → 3 624
  (peor 9 339 → 5 698). PPSSPP: batalla Tm 4 330 → 3 213. Fotos PSP pendientes; el C# y `huellas.txt` después.
- Fotos PSP de los árboles (batalla): G 16 050–16 518 µs, 49–60 FPS; las siluetas bien, pero el terreno con huecos y
  la textura deformada, y un hueco en la copa del árbol de verdad. Cambios:
  - **Terreno a más calidad**: el LOD 0 vuelve a ir sin simplificar (el colapso de media arista conserva las s, t del
    vértice que queda y deformaba la textura de lo cercano) y `UMBRAL_PX` 2 → 1 px (exportador y `escenario.rs`).
    `e00_mapa.bin` 0,62 → 0,73 MB (LOD1 9 618, LOD0 11 752). Simulación: medio 3 624 → 4 979, peor 5 698 → 7 783
    (con el LOD 0 entero, 2 px solo ahorraban ~140). PPSSPP batalla Tm 3 213 → 4 184.
  - **Árbol de verdad con la copa entera** (`FRACCION_COPA` 0,6 → 1,0: ~229 → ~293 triángulos). `e00_arboles.bin`
    273 280 bytes; `ARBOLES` 208 → 288 KB.
  - **Cielo** (`cielo.rs`, sin cambiar el archivo): al cargar, los triángulos de la cúpula, la franja y las nubes se
    reordenan en cubos por dirección (12 rumbos x 6 alturas) y solo se mandan los cubos que tocan la vista (los
    seguidos, en un dibujo); las montañas, enteras y en su orden. Fuera los triángulos de las nubes con los tres alfas
    a 0. La cúpula y la franja son opacas (vértices y paleta con alfa 255): sin mezcla ni prueba de alfa (misma imagen,
    el GE no lee la pantalla). PPSSPP batalla: 1 189 → 507 triángulos, misma imagen; OSD `S<µs>/<triángulos>` (en vez
    de `Cie`) y `P` (en vez de `Pos`).
  - **Efectos del ki**: las partículas (`ptcl.rs`) van en un dibujo por emisor y las llamas del aura (`aura.rs`) en
    uno por textura seguida, en el mismo orden (antes, un dibujo por cuadro). Prueba de alfa > 4 de 255 en los dos (no
    es del juego: fuera lo que aporta < 2 %, para que el GE no mezcle los bordes casi transparentes). PPSSPP: misma
    imagen al cargar ki y con el ki blast. El aura dejaba el estado del GE puesto si no tenía textura; ya no.
  - Fotos PSP pendientes (batalla quieto y cargando ki); el C# y `huellas.txt` después.
- Fotos PSP (terreno a más calidad, cielo por cubos, ki en lotes): quieto 60 FPS (G 16 209, C 6 069, S 177 µs / 507);
  con más de la mitad de ki (aura) 30 FPS (G 18 204, C 9 199); cargando ki 35 FPS (G 21 195, C 10 297, Car 2 037).
  Oclusión medida con un z-buffer por software (8 cámaras de combate): ~40 % de las teselas dibujadas no tienen ni un
  píxel visible (~1 000–1 900 triángulos); sin hacer todavía.
- **Capas horneadas** (petición: las dos opciones para comparar desde el menú). `horneado_mapa.py` (nuevo, con
  `test_horneado_mapa.py`, 8 pruebas): para cada hija del LOD 0 con suelo llano (|n_y| >= 0,6) bajo alguna capa llana,
  una imagen de 256 x 256 vista desde arriba con el suelo y las capas ya mezcladas (3 x 3 muestras por píxel, paleta
  por corte de la mediana) y una tesela gemela que la usa. `e00_mapa.bin` 898 512 bytes (33 gemelas; campo de la
  tesela = gemela + 1, cabecera +24 = gemelas), `e00_mapa_tex.bin` 4 087 408 bytes (las 33 imágenes con mipmaps tras
  la silueta). Port: `TEXTURAS` 1 152 → 4 096 KB (RAM 9 868 → 12 813 KB), `MAX_CLAVES` 64 → 128; menú Mapa →
  **Mezcla: Capas / Horneado / Mixto** (Horneado: siempre la gemela; Mixto: la gemela si la cámara está a más de
  20 m de la tesela). PPSSPP batalla: Tm 4 184 / 3 879 / 3 943 (inicio), 5 028 / 4 663 (andando); X 22 → 34; Map
  488 → 671 µs. Las capas empinadas o sobre suelo empinado siguen de verdad. En Mixto, en el borde de los 20 m una capa
  puede verse doble o faltar en la franja de la tesela vecina. Fotos PSP pendientes; el C# y `huellas.txt` después.
- **Horneado descartado** (fotos PSP: Horneado G 16 794, 30 FPS, frente a Capas G 16 014, 60 FPS; cerca del rival G
  17 570, 30 FPS). Vuelven `export_psp_mapa.py`, `escenario.rs` y el menú de antes; `horneado_mapa.py` y su prueba
  fuera del proyecto; `e00_mapa.bin` 728 144 y `e00_mapa_tex.bin` 1 171 264 bytes otra vez (RAM 9 868 KB).
- **Por defecto** (`DIAG` en `escenario.rs`, decisión tras las fotos): **Transparentes: No** (las capas mezcladas casi
  no se ven y cuestan GE) y **Caras: No** (recortarlas no ganaba FPS y abría la mayor parte de los agujeros del
  terreno). Se pueden volver a encender desde el menú Mapa. PPSSPP batalla quieto: FPS 60, Tm 4 620, G 2 217.
- **Triple búfer** (`main.rs`, petición: FPS entre 30 y 60). Antes, cada cuadro esperaba a que el GE acabara el
  anterior y después siempre al vblank siguiente: un GE de 17 ms (cerca del rival, aura) se quedaba en 30 FPS. Ahora
  hay un tercer búfer de pantalla (VRAM 1 360 → 1 917 KB de 2 048) y el cuadro acabado se pide para el próximo vblank
  (`sceDisplaySetFrameBuf` NextFrame) sin esperarlo; solo se espera si aún no ha pasado un vblank desde el último
  cambio (su búfer, el de hace tres cuadros, seguiría en pantalla; además limita a 60). Con GE de 17,5 ms deberían
  salir ~57 FPS con algún cuadro de 2 vblanks. La lógica sigue a un paso por cuadro: por debajo de 60 FPS el juego va
  más lento en proporción (siguiente paso: lógica a paso fijo de 60 Hz contando vblanks). Copia de antes:
  scratchpad `main.rs.antes_triple`. PPSSPP: 60 FPS, imagen bien (menú, batalla, carga de ki). Fotos PSP pendientes.
- **Lógica a paso fijo de 60 Hz** (`main.rs`, petición: que el juego y las animaciones no vayan distinto con otros FPS).
  Al principio de cada cuadro se cuentan los vblanks pasados desde el anterior (`sceDisplayGetVcount`) y la lógica
  (entrada, cámara, batalla, rival, nubes, animación del menú) se ejecuta esas veces, de 1 a `MAX_PASOS` = 2: la
  velocidad del juego es la misma entre 30 y 60 FPS; por debajo de 30 se ralentiza. Se dibuja una vez por cuadro; los
  efectos de 30 Hz (aura, carga, HUD) avanzan si hubo un paso de 30 Hz entre los del cuadro (con 2 pasos, exactamente
  uno). Sin delta: `batalla.rs` sigue contando en fotogramas como el juego original. Nuevo en el OSD: **L** = µs de la
  lógica del cuadro (PPSSPP ~20–25).
- **Mando sin espera**: `sceCtrlReadBufferPositive` → `sceCtrlPeekBufferPositive`. Read se bloqueaba hasta la muestra
  siguiente del mando (en el vblank): una espera al vblank escondida en cada cuadro, que quitaba parte de lo ganado con
  el triple búfer (y con 2 pasos habría esperado 2). Medido antes del cambio: L ~14 400 µs en PPSSPP. Copia de antes:
  scratchpad `main.rs.antes_pasofijo`. PPSSPP: 60 FPS, controles y carga de ki bien. Fotos PSP pendientes.
## RemakePSPAlpha_23 (02-12-2026, escrito por Claude; área: escenario, terreno del Yermo)

Base: el `_22`. Detalle en `Docs/escenarios/MAPA.md`.

- **Extracción**: `Scripts/extraccion/export_psp_mapa.py` (= `ExportarMapa` de `BT3Extractor.cs`, mismos bytes) →
  `e00_mapa.bin` ("BT3M" de escenario: grupos 2–5 de `StgModel_Draw`, subdivididos para el GE, en celdas de 32 m) y
  `e00_mapa_tex.bin` (21 texturas). 23 821 → 40 467 triángulos. `exportar_personajes.sh` lo llama también.
  `huellas.txt` regenerado: 75 archivos, 0 distintos.
- **Port** (`Logic/src/graficos/escenario.rs`): recorte por celdas; cada lote va entero al GE (indexado, desde
  memoria) si la cámara está lejos y, si no, por la CPU, que solo recorta los triángulos que cruzan el plano cercano o
  la banda de guarda. Estados de `StgModel_Draw` (grupo 2 con prueba de alfa y profundidad; 3–5 sin escribirla).
- **Menú**: Mapa → Mapa → "Yermo (juego)" (por defecto) además de "Mapa básico". Plano lejano 2000 m con el escenario.
- **Depuración**: segunda línea `G/C/R` (lotes GE, lotes CPU, triángulos recortados); tercera, `Map` en µs.
- Medido en PPSSPP: ~19 000 triángulos, mapa 1,6–1,7 ms de CPU en el menú (2,6 ms antes de optimizar) y ~2,0 ms en
  batalla; 60 FPS; sin huecos. No probado en la PSP real. Sin colisiones, objetos animados ni escombros.

## RemakePSPAlpha_22 (02-12-2026, escrito por Claude; área: escenario, rendimiento del cielo)

Base: el `_21`. Detalle en `Docs/escenarios/CIELO.md`.

- **Extracción**: `e00_cielo.bin` pasa a "BT3C" versión 3: los triángulos se subdividen (punto medio del lado de mayor
  ángulo) hasta que ningún lado pasa de 20° vistos desde el centro de la cúpula. 258 → 1189 triángulos, 85 760 bytes.
  Python y C# dan los mismos bytes; `huellas.txt` regenerado (73 archivos, 0 distintos).
- **Port** (`cielo.rs`): con la versión 3 el GE dibuja la malla directamente desde memoria (la escala `k` va en la
  matriz de vista); la CPU ya no transforma ni recorta. El camino anterior queda en Mapa → Cielo → "Dibujo del cielo:
  CPU" para comparar.
- **Depuración**: la tercera línea muestra los tiempos en µs con el nuevo campo "Cielo" (CPU de `Cielo::dibujar`).
- Medido en PPSSPP (menú): cielo 1850–2250 µs → **28 µs**; CPU del cuadro ~2600 → ~740 µs. Sin huecos con la cámara
  girada 90/180° en los dos ejes; 60 FPS. No probado en la PSP real.

## RemakePSPAlpha_21 (02-12-2026, escrito por Claude; área: escenario, nubes)

Base: el `_20`. Detalle en `Docs/escenarios/CIELO.md` (sección "Nubes").

- **Extracción**: `e00_cielo.bin` pasa a la versión 2 de "BT3C": añade la malla de `EftStageScroll` (grupo 3, UV sin
  escalar) y sus 4 parámetros (tamaño 4, sin uso, velocidad 20, ángulo -1 = al azar); `e00_cielo_tex.bin` añade su
  textura como última entrada. Python y C# dan los mismos bytes; `huellas.txt` regenerado (73 archivos, 0 distintos).
- **Port** (`cielo.rs`): la capa se dibuja entre la cúpula y la franja, sin prueba de alfa, con mezcla, UV × tamaño +
  desplazamiento (sceGuTexScale / sceGuTexOffset) y textura repetida; `Cielo::paso` avanza el desplazamiento a 30 Hz
  como `EftStageScroll_Update`. El port lee también la versión 1 (sin nubes).
- Probado en PPSSPP: las nubes se ven y se desplazan (dos capturas a 5 s); 60 FPS. No probado en la PSP real.

## RemakePSPAlpha_20 (02-12-2026, escrito por Claude; área: escenario, cielo)

Base: el `_19`. Investigación en `Docs/escenarios/CIELO.md`.

- **Menú**: Mapa → Mapa / **Cielo** / Volver. Cielo → "Yermo (mediodía)" (por defecto), "Sin cielo", "Montañas
  lejanas: Sí/No", Volver.
- **Extracción**: `Scripts/extraccion/export_psp_cielo.py` (= `ExportarCielo` de `BT3Extractor.cs`, mismos bytes)
  → `e00_cielo.bin` y `e00_cielo_tex.bin`: la cúpula (grupo 0), el fondo lejano (grupo 1) y la franja baja (grupo 2)
  del escenario 0, con la textura de 1024 partida en dos de 512. `bt3tex.texture` admite `max_w` (por defecto 512:
  los demás archivos no cambian). `huellas.txt` regenerado: 73 archivos (los 71 anteriores, OK).
- **Port** (`Logic/src/graficos/cielo.rs`): dibujo como `StgModel_Draw` (primero, sin profundidad, quieto en el
  mundo, mezcla por alfa, alfa >= 1, bilineal, repetida), con recorte en la CPU contra el plano cercano y una banda de
  guarda (el GE no recorta) y una escala uniforme hacia el ojo para caber en el plano lejano.
- Probado en PPSSPP: menú, cámara girada en los dos ejes, test de batalla; 60 FPS. No probado en la PSP real.
- Pendiente: nubes que se desplazan (`EftStageScroll_Draw`), Yermo de tarde / noche y demás escenarios.

## RemakePSPAlpha_34 (07-12-2026, escrito por Claude; área: rival y combate)

Base: el `_33 + cámara` del amigo (la parte del combo del HUD), que es mi `_33` con su commit encima.

- **El golpe cuerpo a cuerpo conecta por contacto de volúmenes** (paso 4 de `VOLUMENES_GOLPE.md`), con las piezas del
  amigo (`contacto.rs`, `colision.rs`): el juego posa en la fase 4 (`BtlChar_UpdateCamera`) y prueba el contacto
  después (`BtlChars_UpdateCollision`) en el mismo cuadro, así que el avance de la animación sale de `paso`:
  - `Batalla::avanzar_anim` (la actualización de 30 Hz, el flag del golpe recién conectado y el avance de la
    animación); si el bucle principal no la llama, `paso` la hace (el simulador sigue igual).
  - `main.rs`, entre `avanzar_anim` y `paso`, solo cuando `Batalla::quiere_contacto` (acción de ataque con una ventana
    abierta que aún no tocó): posa al jugador en el fotograma nuevo (con su capa) y al rival en el suyo
    (`Cargado::posar`, nuevo en `modelo.rs`: la pose de `dibujar` sin dibujar), los coloca como el diagnóstico del
    amigo (en la secuencia, sin la altura de la raíz) y pone `bat.contacto` = `contacto::toca` (sin volumen abierto,
    no toca; sin cuerpo cargado, None).
  - El bloque del golpe usa ese contacto; sin él, la aproximación de antes (`ALCANCE` = 1.4 y la altura). Los
    tiempos no cambian: mismo cuadro, mismas posiciones (las de antes de moverse en `paso`) y el rival en su último
    cuadro, como veía `ALCANCE`.
  - `DIAG_PASO_CONTACTO` en `main.rs` (apagado) escribe cada prueba en el registro.
- **Condición de `BtlHit_TestHit`**: el rival a menos de 90° del frente del modelo (`BtlOpp_GetYawFromFacing`, con el
  `rot.y` que gira `BtlMove_TurnModelYaw`) o el flag 8 del registro del ataque; en los dos caminos.
- **Arreglo: `BtlMove_PushOut`** (src/battle/btl_char_move.c) en vez de la separación radial. El juego empuja con un
  plano vertical cuya normal sale de las posiciones al empezar el cuadro, a los dos radios delante del rival, por la
  profundidad repartida según lo que cada uno se acercó; el port empujaba con la posición final, y un paso más largo
  que la separación (el combo rápido sale a 2000 km/h, 1.85 por actualización) dejaba al jugador al otro lado del
  rival. Lo destapó la condición de 90°: el primer golpe del combo rápido tras el dash de persecución atravesaba al
  rival y golpeaba "de espaldas". Sin empuje con el flag 0x3F (secuencia de los rush `BtlSuper_SetRushFlags`,
  transformación, lanzamiento, 0x2D, el pegarse de la 0x2B) y con el 0xAE (el rival agarrado). Sin el objetivo
  fijado, solo con las alturas solapadas. Sin portar: los flags 0x1A / 0xAD y el empuje propio del rival (con los dos
  quietos el jugador hace su mitad y el solape se reduce a la mitad en cada cuadro).
- Probado:
  - compilado (sin avisos nuevos);
  - simulador (camino sin cuerpo): el avance separado, idéntico al `_33`; con la condición de 90° y el empuje nuevo,
    cambios solo donde el jugador atravesaba al rival: el combo rápido tras el dash vuelve a dar los cinco golpes, de
    frente (algo menos de daño: ya no lleva el +20 % por la espalda); el dash hacia el rival se para en él; la ida de
    la técnica de rush 3 de c0 se queda delante del rival (−2.10) en vez de detrás (−3.90); tras el lanzamiento, el
    jugador hace su mitad del empuje; c14 se queda en x 0.00 en vez de 0.03; `azar` sin problemas;
  - **PPSSPP** (EBOOT real con los datos, en local), con el diagnóstico encendido y luego apagado:
    - cinco golpes y □ → 0x7B → 0x2B → 0x7D: los golpes conectan por contacto (uno de la 0x3A en el cuadro 9 de su
      ventana, no en el 8) y la vida final del rival es la de antes (47170);
    - remate y △ (0x74 → 0x75), agarre (contacto en el cuadro 35 de la 0x94, lanza), dash de persecución y □ (dos
      golpes del combo rápido) y ✕ (0xB5 agarra y lanza): como antes;
    - Gohan (Mid) SSJ2: 0x2B → 0x2D → 0x7E, "ataque de tabla −910", vida final 47240 como antes;
    - ninguna prueba sin cuerpo; 60 FPS; con el diagnóstico apagado, nada nuevo en el registro.

## RemakePSPAlpha_33 + cámara: contador de golpes y daño del combo del HUD (07-12-2026, escrito por Claude)

Sobre el `_33` tal cual (que ya trae los tres commits del `_32 + cámara`).

- **Parte de combo del HUD** (`Logic/src/interfaz/hud_combo.rs`, de src/battle/hud_c_b.c): el contador de golpes
  ("N Hits!", tres cifras que saltan con cada golpe nuevo), el daño del combo (cinco cifras que cuentan hasta el
  total en 0.6 .. 1.5 s con la última cifra al azar) y los mensajes, con las texturas, posiciones, UV, rampas y
  estados de HudCombo_*. Lo alimenta, como Hud_PreUpdate, `hud_combo::Combo`: los contadores BtlMemberCombo del rival
  (golpes, daño, temporizador de 30 + daño × 0.003 actualizaciones hasta 90, golpe nuevo, total cambiado) sacados
  de su contador de golpes y su vida, sin tocar `rival.rs`. El mensaje 1 sale al entrar en el modo potenciado.
  No incluido (dicho en la cabecera del módulo): la línea de texto de las habilidades, el temblor de la vida que
  pide el daño, los mensajes 0 / 2 / 3 / 4 (sus flags no están en el port) y la cuenta de los choques.
- **Exportado** `hud_combo_tex.bin` (la hoja de la palabra 5 de la cabecera del HUD, gHud->res[2]: 8 texturas) en
  `export_psp_interfaz.py` y en `BT3Extractor.cs`; los dos dan los mismos bytes. `huellas.txt` regenerada con el
  disco de referencia: una línea nueva, las otras 78 iguales. **Hay que volver a extraer** (79 archivos).
- **Arreglo del extractor**: con la entrada redirigida (lanzado desde un script) acababa con una excepción en la
  pausa final ("Pulsa una tecla"); ahora no espera si no hay consola.
- Probado: compilado sin avisos; en PPSSPP, un combo de c1 muestra 6 y luego 7 golpes y un daño de 2900 que es
  exactamente la vida perdida (50000 − 47100); el contador sigue mientras el rival está derribado y sale unos 1.3 s
  después de que vuelva a neutral (temporizador 30 + 2900 × 0.003 = 38). Simulador igual que el `_33`; el
  diagnóstico de contacto, igual que antes (16 de 16).

## RemakePSPAlpha_33 (07-12-2026, escrito por Claude; área: rival y combate)

Base: el `_32 + cámara` del amigo (las pruebas de colisión, los volúmenes colocados cada cuadro y sus notas), que es
el `_32` con sus tres commits encima. Desde aquí cada versión sale de la última del otro lado.

- **Acciones previas de los ataques de tabla** (`BtlDecide_QueueAttack`, src/battle/btl_act_h_b.c), nuevo
  `Pedido::Previa(previa, segunda, ataque)` que encadena previa → segunda previa → ataque (`BtlAct_HasQueued` /
  `BtlAct_GetQueued`):
  - previa 1: 0x2B (como hasta ahora); previa 2: 0x2B y luego **0x2D**; previa 4: el paso de desvanecimiento **0x21 /
    0x22** por la paridad del cuadro (`BtlChar_FrameMod(2)`), que paga `BtlParam_GetAmountA` solo si la acción
    anterior era el combo 0x44, como siempre.
  - **0x2D** (`BtlAct_WarpBehindAttackHandler`, src/battle/btl_act_e.c, nueva `Accion::AparecerDetras`): en su
    primera actualización, velocidad a 0, `BtlMove_WarpBehindOpponent(0)` con el objetivo fijado (detrás del rival:
    su posición siguiente, con su velocidad de una actualización, menos su frente por los dos radios, 0.9 en el
    port), rumbo y modelo hacia el rival, oculto (flag 0xB), cámara sostenida (0xCC); y sale el ataque.
  - Sin portar todavía: las previas 3 (0x2B y 0x2E, aparecer delante con el plazo del golpe), 5 / 8 (0x2B y 0x2F /
    0x30, deslizarse al punto de ataque), 6 (0x31, embestida hasta el plazo), 7 (0x32, salto atrás) y 9 (0x2C y 0x2D,
    sin filas en los datos): con ellas el ataque sigue sin salir.
  - Las filas con manejador propio no pasan por el ataque genérico: 0x92, 0x9B y 0xAB (`BtlAct_AttackDashHandler`),
    0x99 (`BtlAct_AttackVolleyDashHandler`) y 0x95; `poner_ataque` las rechaza hasta portarlos (antes solo las
    paraba su previa, y la 0x95 no tiene previa).
  - Filas que se abren: 0x7E, 0x89..0x8C (previa 2) y 0x79 / 0x7A (previa 4). De las entradas portadas, la lista del
    remate 0x60 (0x7E con ↑ + △ y el rival aturdido, habilidad 28: c14, c15 y c16; c0, c1 y c2 no la tienen y siguen
    con la 0x74). 0x79 / 0x7A / 0x89..0x8C solo llegan como siguientes de filas que aún no salen.
- **Arreglo: la 0x2B aparecía una actualización antes.** El juego pasa 6 actualizaciones en el paso 0 y se pega al
  rival (`BtlMove_SnapToOpponent`) en la 7.ª, oculto también en esa; el port lo hacía en la 6.ª.
- **Corte del lanzamiento**: no se pide si el registro del ataque (el 0x55 de `BtlAtk_GetId`) lleva el flag 0x8000
  (`BtlAct_Throw`), como apuntó el amigo; ningún registro de los seis personajes lo lleva, así que hoy no cambia nada.
- El registro escribe el número de cada ataque de tabla ("ataque de tabla 126") y de cada previa ("previa 43 del
  ataque 126"); el simulador tiene un `registro::num` vacío para compilarlo.
- Probado:
  - compilado (sin avisos nuevos);
  - simulador frente al `_32`: en los seis personajes, el ataque 0x7D tras la 0x2B empieza 2 cuadros más tarde (el
    arreglo) y nada más; `azar` idéntico; en `reacciones`, ese mismo desplazamiento y un caso nuevo: un golpe, △
    (remate 0x60) y ↑ + △ → 0x2B (pegado delante, oculto) → 0x2D (aparece detrás) → 0x7E, que conecta y saca volando
    al rival (0xD6);
  - **PPSSPP** (EBOOT real con los datos, en local): Gohan (Mid) SSJ2 (c16), un golpe, △ y ↑ + △: "previa 43 del
    ataque 126", "previa 45 del ataque 126", "ataque de tabla 126" y su siguiente 127; "ataque de tabla −910", el
    rival sale volando. Goku (Mid): lo mismo da la 0x74 (116 → 117), porque no tiene la habilidad 28; cinco golpes y
    □ → 0x7B → 0x2B → 0x7D con la misma vida final del rival que antes (47170); agarre normal: lanza con su corte.

## RemakePSPAlpha_32 + cámara: volúmenes del golpe colocados cada cuadro (07-12-2026, escrito por Claude)

- **Comprobado, sin cambios** (para no buscarlo otra vez):
  - `gBtlStatCurve` (0x2EE7C0 de SLUS_216.78, 13 filas; `BtlStat_EvalCurve`): a nivel 0 todas las filas que
    multiplican valen 1 y las que suman valen 0. Sin objetos Z ni habilidades con estadísticas el nivel es siempre 0,
    así que el daño, el coste de la guardia, la velocidad, el ki y el Max Power del port ya son los del juego. La
    tabla solo hará falta al portar los efectos de estadística de las habilidades (`BtlStat_SetBase` y siguientes).
  - Corte del lanzamiento (`BtlAct_Throw`): el juego no lo pide si el registro de ataque tiene el flag 0x8000; el
    port no lo mira (`batalla.rs`, área de combate), pero ningún registro de los 6 personajes lleva ese flag, así que
    no cambia nada hoy.

- **`Logic/src/combate/contacto.rs`** (nuevo): el cuerpo del rival y los volúmenes de ataque del jugador en el mismo
  espacio (mundo del port × 10 = unidades del juego, con la misma traslación, rumbo e inclinación que el dibujo) y la
  prueba `BtlBodyHit_Test` entre ellos:
  - `cuerpo_de` = `BtlObjBody_UpdateParts`: por parte, matriz del nodo × (desplazamiento − `origin` del hueso, con la
    w del desplazamiento, que `Vec3_Sub` conserva), caja orientada con esa matriz y caja de todas las esquinas;
  - `ataques` = `BtlObjHit_BuildVolumes` sobre `anim::volumenes_ataque`, con la caja de los volúmenes;
  - `toca` = `colision::golpe_toca`.
- `anim.rs` guarda también las matrices del rival y el origen de cada nodo (`anim::nodo_mtx`); `cuerpo.rs` lee la w
  del desplazamiento (+0x1C, 1 en todos los datos). Comprobado en los datos: las 129 partes de los 6 personajes
  tienen las esquinas locales simétricas (± semiejes, w = 1), así que `Obb::nueva` reproduce `BtlObjObb_SetMtx`; y
  el origen del nodo del port (+0x10 del registro del esqueleto) es el `BobjBone.origin` del juego.
- **Arreglo**: el primer personaje no cargaba su bloque de cuerpo ni las cámaras de sus técnicas (`cargar_camtec`)
  hasta cambiar de personaje: solo se cargaban en la recarga de otra forma. Ahora también al arrancar.
- Diagnóstico `DIAG_CONTACTO` en `main.rs` (apagado; con `true`, una línea por animación de ataque en
  `registro.txt`). El combate sigue con `ALCANCE`.
- Probado: compilado sin avisos; en PPSSPP con un guion de botones (dash dirigido + combos de c1 contra el oponente
  pasivo): volúmenes y `ALCANCE` coinciden en las 30 animaciones de ataque de dos pruebas (22 que conectan, 8 que fallan;
  con esferas y con cajas orientadas).

## RemakePSPAlpha_32 + cámara: las tres pruebas de colisión (07-12-2026, escrito por Claude)

Sobre el `_32` tal cual (historial del bundle); el commit es el del `_27 + cámara`, reaplicado. Punto 3 de
`VOLUMENES_GOLPE.md`; todavía sin enganchar al combate (`paso` sigue con `ALCANCE`; las ventanas del punto 4 ya
están desde el `_29`), así que el juego no cambia.

- **`Logic/src/combate/colision.rs`** (nuevo, geometría pura, sin estado; también lo compila el simulador):
  - `caja_solapa` = `ColBox_Overlaps` (col_a.c, 0x231148): caja contra caja, cerrada, un NaN no separa.
  - `esfera_contacto_obb` = `ColSphere_ContactObb` (col_b.c, 0x236B10): esfera contra caja orientada, con su normal,
    punto y profundidad. Conserva el fallo del juego en las caras y / z (componentes equivocadas de la normal); no
    afecta al sí / no, que es lo único que mira el combate.
  - `obb_solapa` = `ColObb_Overlaps` (col_a.c, 0x231930): los quince ejes separadores en el orden del juego.
  - Lo que las prepara y las usa: `Obb::nueva` (`ColObb_Init` + `ColObb_Update`), `caja_de_esfera` / `caja_de_obb`
    (`ColBounds_OfSphere` / `ColBounds_OfObb`), `volumenes_tocan` (`BtlBodyHit_TestVolumes`) y `golpe_toca`
    (`BtlBodyHit_Test` sin las flags `hitFlags`).
  - El orden de las operaciones es el del juego (`Vec3_Dot` de la VU0 = (x·x' + y·y') + z·z', `Mtx_MulVec4`), para
    dar los mismos bits.
- Probado:
  - compilado sin avisos (EBOOT);
  - 5 pruebas unitarias (`cargo test colision` en `Scripts/simulador_batalla`): tocar cuenta, cajas giradas,
    aristas y esquinas, los fallos de la normal, la caja de los ataques como filtro previo;
  - contra el C del decomp (las funciones de col_a.c / col_b.c compiladas en el PC con los ayudantes VU0 en su
    orden): 200 000 casos aleatorios de cada prueba (cajas giradas, con escala, alineadas, caras que se tocan),
    **0 distintos bit a bit** en el resultado, la normal, el punto, la profundidad y las esquinas;
  - simulador igual que antes (el módulo no se llama desde el combate).
## RemakePSPAlpha_32 (07-12-2026, escrito por Claude; área: rival y combate)

Base: el `_31`.

- **Paso adelante 0x1F** (`BtlAct_StepInHandler`, src/battle/btl_act_e.c): en el 5.º golpe del combo (anim 0x3B) con
  el golpe conectado, flags2 & 2 y la condición 42 (✕ pulsado) lo ponen en cola con corte 0.5 (`BtlAct_RushHandler`,
  después del 0x7B: la última escrita gana). Se mueve como la 0x1E (`Accion::PasoAdelante` con `id` = 0x1F). Decide:
  - `BtlDecide_Attack(0x2000030)`, el primer grupo que se cumple: ↑ + △ (condición 77) con flags2 & 0x800 → remate
    0x5E; ↓ + △ (78) con flags2 & 0x1000 → 0x5F; △ sin dirección (66) → el remate de la lista de
    `BtlParam_GetUnk8A(3)`;
  - luego los ataques de tabla 0x8F (□), 0x8D (↑ + □) y 0x8E (↓ + □), cada uno encima del anterior;
  - pasado el 30 %, sale lo que haya en cola.
- **Remates del paso adelante 0x1E**, que faltaban: su `BtlDecide_Attack(0x1C00803)` también tiene los grupos de △
  (↑ + △ → lista de `Unk8A(1)`, ↓ + △ → la de `Unk8A(2)`, △ → la de `Unk8A(0)`), detrás del combo y el golpe cargado y
  saliendo pasado el 50 % como ellos. Sin portar: el grupo 0x800 (○ → postura 0x68 del Auto-Heavy Counter).
- **Listas de remate por `BtlParam_GetUnk8A`** (parámetro +0x8A, 5 bytes, nuevo `Params::remate_8a`): tipos 0 / 3 / 4:
  0 / 1 → 0x60, 2 / 3 → 0x61, 4 / 5 → 0x62, 6 / 7 → 0x63, 8 / 9 → 0x66, 10 / 11 → 0x64 / 0x65 (flag 0x8F); tipos 1 / 2:
  0 / 1 → 0x5E / 0x5F. Los impares ponen delante la **acción 0x40** (`BtlAct_Action40`, nueva `Accion::PrevioRemate`):
  anim 0xDE, quieto de cara a su rumbo frenando a 100 km/h, flag 0xD5; pasado el 60 % sale el remate de la cola; al
  acabar, 0xB. En los datos: c1 [0, 0, 0, 0, 0], c0 y c16 [1, 1, 1, 1, 0], c2 [2, 0, 0, 2, 0], c14 y c15
  [7, 1, 1, 7, 0].
- El nombre en pantalla de la acción pasa a "Paso adelante (0x1E / 0x1F)".
- Probado:
  - compilado (sin avisos nuevos);
  - simulador frente al `_31` (con el nombre nuevo normalizado): idéntico en los seis personajes y en `reacciones` salvo
    el caso nuevo; en `azar` aparecen acciones nuevas (ataques de tabla desde la 0x1F, la 0x40), sin problemas. Caso
    nuevo con los datos de c0 (Unk8A [1, 1, 1, 1, 0]): cinco golpes y ✕ → 0x1F, y □ → 0x8F, ↑ + □ → 0x8D, ↓ + □ → 0x8E
    (conectan), △ → 0x40 → 0x60 (aturdido); ✕ cerca → 0x1E, y △ → 0x40 → 0x60, ↑ + △ → 0x40 → 0x5E (lanzado);
  - **PPSSPP** (EBOOT real con los datos, en local), Goku (Mid): cinco golpes y ✕ en el 5.º → "paso adelante 0x1F"; con
    □, "ataque de tabla −590"; con △, el remate 0x60 ("remate −510", aturdido). Con ✕ antes de que el 5.º golpe
    conecte no sale (y □ da la 0x7B, como debe). ✕ cerca → 0x1E y △ → remate 0x60 ("remate −510").

## RemakePSPAlpha_31 (07-12-2026, escrito por Claude; área: rival y combate)

Base: el `_30`.

- **Agarre 0xB5 desde el dash de persecución** (`BtlAct_GrabDash`, src/battle/btl_act_h.c): la condición 93 (✕
  pulsado, `BTLC_DASH_P4`) durante el 0x34 pide la 0xB5, la última petición del dash (gana a la 0x46 y al 0x9C). Es el
  agarre de la 0xB4 (0x94 → 0x95, lanzamiento 0xB7 si agarra) pero con el modo de rumbo 2: con el objetivo fijado gira
  hacia el rival en cada actualización. En el port, `Accion::Agarre` con `id` = 0xB5 (0xB4 / 0xB6 para los otros).
  La fila de `FALTANTES_COMBATE.md` que lo daba por un lanzamiento con dirección estaba mal.
- **Arreglo: el agarre que no llega ya no pasa a 0x9D.** `BtlAct_GrabDash` solo pone 0x9D con el flag 0x7A, que
  levanta `BtlHit_CheckThrowBreak` cuando el agarre toca y el defensor lo rompe o es inmune; un fallo por distancia
  sigue 0x94 → 0x95 → 0xB. El port ponía 0x9D en el primer cuadro sin contacto, y desde el `_29` (ventana entera) eso
  además cortaba la ventana: un agarre no podía conectar en los cuadros 36..42 de la 0x94. El muñeco no rompe agarres,
  así que el port ya no pone 0x9D.
- Probado:
  - compilado (sin avisos nuevos);
  - simulador: idéntico al `_30` en los seis personajes y en `reacciones` salvo el modo nuevo (✕ en el dash → 0xB5,
    agarra); en `azar`, c1, c2 y c16 visitan menos estados del rival (la secuencia al azar cambia cuando un agarre
    falla y ya no hace 0x9D), sin problemas;
  - **PPSSPP** (EBOOT real con los datos, en local), Goku (Mid):
    - ventana de la 0x94: cuadros 35..42;
    - remate ↑ + △, ✕ y otra vez ✕: "agarre 0xB5"; si el rival lanzado está a la altura del jugador en la ventana,
      agarra y lanza ("agarre −1560", corte del lanzamiento); si está por encima o ya ha caído, falla (el agarre no
      cabecea, como en el juego);
    - con el rival 1.75 por encima al abrirse la ventana y bajando: antes fallaba (0x9D en el primer cuadro), ahora
      agarra dentro de la ventana;
    - agarre normal (doble toque de ✕ cerca): lanza, como antes.

## RemakePSPAlpha_30 (07-12-2026, escrito por Claude; área: rival y combate)

Base: el `_29`.

- **Combo rápido 0x46** (`BtlAct_RushRapidHandler`, src/battle/btl_act_a.c; `Accion::RushRapido`):
  - Entrada: contador +0xD64 a 0 si la acción anterior no era la 0x46; anim 0x3C + contador (0..4, fundido 0.1) y +1,
    así que cada □ es el golpe siguiente hasta el 5.º (0x40). `BtlMove_BeginRiseToOpponent`, held flag 0xE (siempre en
    vuelo) y velocidad de salida de los registros 0x4E..0x52 (`BtlAtk_GetId`, anims 0x3C..0x40). Cerca (flag 0x13),
    corte común 0x1A / 0x1B por el lado de la cámara (`camSide`); el port no lleva ese lado y pide 0x1A, como hace con
    el +0x11 de los ataques de tabla.
  - Animación: 0x3C..0x3F a triple velocidad (`SetStep(3)` + `SetObjRate(2)`) y, al acabar, el reposo 0x26 con
    fundido 0.3; el reposo dura lo que el fundido (flag 0x34, 18 cuadros) y luego 0xB. 0x40 a 1.5 hasta su evento de
    golpe y desde ahí `ChrCam_EndCut`; con el golpe conectado, velocidad 0; al acabar, 0xB.
  - Movimiento (`BtlMove_Step(2, 5, 2, 0, 100 km/h)`): con el objetivo fijado, rumbo y dirección hacia el rival en cada
    actualización, en horizontal, frenando a 100 km/h. Flag 0xD5 (la cámara fija mantiene su lado).
  - Siguientes, en 0x3C..0x3F y en el reposo: en Max Power (flag 6) con la habilidad del 0xAC (bit 52), el ataque de
    tabla 0xAC; si no, el 0x9D (los dos con △). La condición 52 (□ en toque) pone en cola otra 0x46 (la última escrita
    gana). Lo pedido sale solo con el golpe conectado (flag 0x5B): en el reposo en el acto, en los golpes al acabar la
    animación. En 0x40, nada. El flag de miembro +0x30 (`BtlChar_TestMemberUnk70`) no existe en el port: nunca.
  - Entradas: □ en el dash de persecución 0x34 (gana al 0x9C si salen los dos, la última petición) y el flag 8 de los
    siguientes de un ataque de tabla (en los datos, solo la 0x9C): 0x5E → ✕ → △ (0x9C) → □ (0x46).
  - Sin portar: el sonido del dash y la voz 7.
- Probado:
  - compilado (sin avisos nuevos);
  - simulador: idéntico al `_29` en los seis personajes, `azar` y `reacciones`, más un caso nuevo con cuatro modos:
    - □ al llegar el dash: los cinco golpes 0x3C → 0x40, todos conectan (el último deja al rival en 0xC6);
    - dos golpes y △: ataque de tabla 0x9D (anims 0x53 → 0x55), el rival sale volando (0xD5);
    - △ en el dash (0x9C) y □: 0x46 por el flag 8;
    - en Max Power con la habilidad 52: 0xAC (anims 0x4A → 0x4C);
  - **PPSSPP** (EBOOT real con los datos, en local), Goku (Mid):
    - remate ↑ + △, ✕ y □ al llegar: cuatro golpes del combo rápido ("combo rapido −520"), con el corte de cámara;
    - □ cuando el dash ya ha acabado: el combo normal 0x44, como debe;
    - △ a mitad del dash (0x9C) y □: dos golpes del combo rápido;
    - dos golpes y △: "ataque de tabla −880", el rival sale volando.
  - Observado: contra un rival lanzado, los golpes que lo dejan tambaleándose en el aire lo hacen caer (gravedad de
    su reacción) mientras el jugador sigue a su altura (la 0x46 no cabecea), y los últimos golpes acaban fallando.
    Es el comportamiento de la reacción del rival en el aire, no de la 0x46; queda para la parte del rival.

## RemakePSPAlpha_29 (07-12-2026, escrito por Claude; área: rival y combate)

Base: el `_28`.

- **El golpe cuerpo a cuerpo se prueba en toda la ventana de golpe de la animación**, no solo en el cuadro en que se
  abre (paso 4 de `VOLUMENES_GOLPE.md`, la parte de las ventanas):
  - `anim::ventanas_golpe` lee las ventanas del movimiento: cada HIT_BEGIN (atributo 1) abre una y el HIT_END
    (atributo 2) que deja abiertas == cerradas la cierra (`BtlObjAnim_UpdateEvents`, src/battle/bobj_a.c). El bucle
    principal las pasa a la batalla (`Batalla::ventanas`) junto al primer evento de golpe de siempre.
  - Ventana abierta de cada cuadro (`hitIndex`) como el juego: fotograma actual y anterior + 1/60 (si son iguales, el
    anterior − 1), abierta si `!(actual < inicio)` y `anterior < fin`; si no hay ninguna, −1 − las ya empezadas.
  - `BtlHit_BeginFrame` (src/battle/btl_char_hit.c): el flag 0x60 ("golpe atendido") cae cuando cambia la ventana o
    no hay ninguna abierta. Si la que se cierra era la última de la animación (`hitNo == ~hitCount`) y no tocó, held
    flag 0x5C (el `parado` del port): el ataque de tabla deja de seguir al rival y frena, como en el juego.
  - `BtlHit_TestHit`: en cada cuadro con una ventana abierta sin el flag 0x60, el contacto (todavía `ALCANCE` = 1.4
    hasta las pruebas de colisión); al tocar, flag 0x60. Una animación con varias ventanas puede acertar una vez en
    cada una.
  - Sin las ventanas (el simulador, que no tiene las animaciones), solo el cuadro del primer evento de golpe, como
    antes, y sin el 0x5C del fallo.
- Probado:
  - compilado (sin avisos nuevos);
  - simulador: idéntico al `_28` en los seis personajes, `azar` y `reacciones`;
  - **PPSSPP** (EBOOT real con los datos, en local), Goku (Mid):
    - ventanas leídas de los datos: combo 0x37 4..9, 0x38 2..8, remate 0x43 9..17, ataque 0x9C (anim 0x49) 5..9;
    - cinco golpes y □ (0x7B → 0x7D) y cuatro golpes, △ y △: dos ataques de tabla cada uno y la misma vida del rival
      que el `_28` al final (47170 y 46630);
    - dash de persecución con △ a mitad: la ventana se abre a 1.8 del rival y el jugador llega dentro de ella; ahora
      acierta ("ataque de tabla −500", rival aturdido) y en el `_28` fallaba;
    - △ en cuanto empieza el dash: la ventana (5..9) pasa a 3..5 del rival y falla; con el 0x5C, el jugador deja de
      perseguir (lo que hace el juego con esa ventana; el alcance real lo darán los volúmenes).

## RemakePSPAlpha_28 (07-12-2026, escrito por Claude; área: rival y combate)

Base: el `_26 + cámara` del amigo (el mismo que el `_27`), con el `_27` encima.

- **Dash de persecución 0x34** (`BtlAct_RushDashHandler`, src/battle/btl_act_e.c):
  - Entrada: el remate 0x5E (anim 0x43) con el golpe conectado y el rival lanzado (visto en 0xCE): la condición 42
    (✕ pulsado) lo pone en cola con corte en (fotograma del golpe + 20) / largo, entre 0.2 y 0.8
    (`BtlAct_RushFinishHandler`, caso 0x43). Es la única salida del 0x5E (nada de combo, como en el `_27`).
  - Animaciones 0x23 (0.15) → 0x24 en bucle → 0x25 (0.1 s) al topar con el rival (`BtlMove_IsBlockedByOpponent`);
    al acabar la 0x25, neutral.
  - Hacia el rival en rumbo y cabeceo (`BtlMove_Step(2, 1, 3)`) a 1800 km/h sin límite de aceleración. Con el bit 20
    de los flags del parámetro (en los datos: c2, c15 y c16), oculto e invulnerable (flags 0xB, 0x42..0x46) y a
    2200 km/h desde la segunda actualización (`actionFrame`, a 30 Hz). En la 0x25, parado (frena a 100 km/h).
  - △ durante el dash: el ataque de tabla 0x9C en el acto (`BtlDecide_QueueAttack(0x9C)`), sin condición de
    distancia, como el juego.
  - Sin portar: □ → 0x46 (combo rápido, condición 52) y la condición 93 → 0xB5, el sonido, los efectos y la vibración.
- **Movimiento de los ataques de tabla** reescrito según `BtlAct_AttackHandler` fase 1 (src/battle/btl_act_a.c):
  - con velocidad en el registro, hacia el rival también en cabeceo (antes solo en rumbo), sin límite de aceleración;
  - sin ella, sin girar y frenando a 100 km/h;
  - al conectar (flag 0x5B), velocidad a 0;
  - parado (flag 0x5C), sin seguir al rival, frenando a 100 km/h, y a 0 si topa con él.
- **Subida hacia el rival** (`BtlMove_BeginRiseToOpponent` / `BtlMove_AimVerticalAtOpponent`): el luchador también
  pasa a vuelo si el que está en el aire es el rival. Antes, un ataque desde el suelo no podía alcanzar a un rival
  lanzado.
- Probado:
  - compilado (sin avisos nuevos);
  - simulador frente al `_27`: idéntico en los seis personajes, en `azar` y en `reacciones`, salvo el caso nuevo:
    - 0x5E → rival 0xCE → ✕ → 0x34 (0x23 → 0x24 → 0x25 al llegar) → neutral;
    - lo mismo con △ en el dash → 0x9C conecta (rival aturdido);
  - **PPSSPP** (EBOOT real con los datos, en local), Goku (Mid): dos golpes, ↑ + △ (remate 0x5E) y ✕: el registro
    muestra "dash de persecucion 0x34"; el dash sube hasta el rival lanzado. Con △ a mitad del dash, "ataque de tabla"
    y "ataque de tabla −500" en pantalla (rival aturdido).
  - **Limitación conocida**: con △ en cuanto empieza el dash, el 0x9C falla. La ventana de golpe de su animación 0x49
    se abre en el fotograma 6 de 49, cuando aún está a 5 del rival, y el port solo comprueba el contacto en el cuadro
    en que la ventana se abre. El juego lo comprueba en cada cuadro hasta `BOBJ_EV_HIT_END`
    (`BtlObjAnim_UpdateEvents`). Es el punto 4 de `VOLUMENES_GOLPE.md` (hecho en el `_29`).

## RemakePSPAlpha_27 (03-12-2026, escrito por Claude; área: rival y combate)

Base: el `_26 + cámara` del amigo (cortes de cámara de los ataques de tabla), tal cual (el zip es idéntico al historial).

- **Más entradas a los ataques de la tabla del roster** (todas con el golpe conectado y no parado, por
  `BtlDecide_QueueAttack`, así que cada ataque pide su bit de habilidad, su estado del rival y su entrada):
  - **Remates** (`BtlAct_RushFinishHandler`, golpe de las animaciones 0x46 / 0x49 / 0x58 / 0x5B / 0x92): las listas
    del juego, por orden:
    - 0x5F: 0x80 / 0x70;
    - 0x60: 0x7E / 0x74;
    - 0x61: 0x73 / 0x96, solo con la carga llena (+0xD78 > 0.99, `carga_n`);
    - 0x62: 0x82;
    - 0x64: 0x99 / 0x85;
    - 0x65: 0x99 / 0x84.

    Corte 0.4; `BtlDecide_Attack(3)` (combo / golpe cargado) va detrás y lo sustituye con corte 0.6, como antes. Sin
    lista: 0x5E, 0x66 y la 0x93 de la 0x63.
  - **Patada del dash** (`BtlAct_FlyingKickHandler`, anim 0x6D): 0x87 / 0x77 (los dos piden al rival en 0xC6), corte
    0.4; luego el combo con corte 0.6.
  - **Dash circular** (`BtlAct_CircleDashHandler`): cerca y dentro de la ventana del rumbo de base, el ataque 0x90 (△)
    sale en el acto, antes que los golpes 0x6B..0x6E (□). Su siguiente 0x91 no pide entrada y encadena solo.
- **Arreglo: el remate 0x5E** (anim 0x43) encadenaba el combo o el golpe cargado. En el juego ese caso solo pone en
  cola el dash de persecución 0x34 (rival lanzado 0xCE y condición 42; sin portar). Ahora acaba en neutral.
- Probado:
  - compilado sin avisos;
  - simulador sin la tabla: idéntico al `_26` (ninguna prueba encadenaba el 0x5E);
  - con la tabla y los datos de c1, casos nuevos:
    - remate 0x60 (rival 0xCB) + △ → 0x74, su siguiente 0x75 con △;
    - remate 0x65 (rival 0xC7) + △ → 0x84;
    - 0x61 sin la carga llena, 0x62 con el rival en 0xC6 y 0x66: nada;
    - patada del dash + △ → 0x77 y + ↓△ → 0x87 (rival en 0xC6);
    - dash circular + △ al llegar → 0x90 → 0x91 (aturdido, luego retroceso);
  - **PPSSPP** (EBOOT real con los datos, en local), Goku (Mid): cuatro golpes, △ y △ seguidos: dos ataques de tabla
    en el registro ("ataque de tabla −320" en pantalla).

## RemakePSPAlpha_26 + cámara: cortes de cámara de los ataques de tabla (03-12-2026, escrito por Claude)

Sobre el `_26` tal cual (historial del bundle). El enganche que dejó el área de combate (`corte_ataque_tabla`).

- **Corte al empezar** (`BtlAct_AttackHandler`, fase 0, src/battle/btl_act_a.c): con el flag 0x80 del registro la
  cámara salta (flag 0xCD); si el registro tiene corte, `ChrCam_RequestCut(chr, 1, corte)` — la tabla 1 es la común
  (`ChrCam_RequestCut`: 0 la del personaje, 1 la común), así que `camara_juego::corte_comun(corte)` — salvo que el
  rival esté en un ataque de tabla que empezó antes (el muñeco del port nunca lo está). `entrar()` termina el corte
  anterior antes, como el juego en cada cambio de acción.
- **Fin con el flag 0x40**: el corte termina en el cuadro en que el golpe conecta (flag 0x5B recién levantado: el
  `golpe_nuevo` del port).
- En los datos, los ataques que el port ya alcanza (0x7B, 0x7D) no tienen corte: llevan corte 0x74..0x76, 0x89..0x8C,
  0x92, 0x97, 0x9B, 0xAB y 0xAD, que irán saliendo según se enganchen las demás entradas a la tabla.
- Probado: compilado sin avisos; simulador igual que antes en los seis personajes.

## RemakePSPAlpha_26 (03-12-2026, escrito por Claude; área: rival y combate)

Base: el `_25 + cámara` del amigo con sus dos commits (bloque de cuerpo exportado y volúmenes de ataque leídos de las
animaciones), tal cual (el zip es idéntico al historial).

- **Motor de los ataques de la tabla del roster** (acciones 0x70..0xAD; `comun_ataques.bin`, que `cargar_params` lee
  con los parámetros: `Params::ataques`):
  - `BtlDecide_QueueAttack` (`Batalla::poner_ataque`, btl_act_h_b.c):
    - bit de habilidad del registro (`BtlAct_TestAttackSkill`: flags2 / flags3);
    - el tipo 1..8 pide la acción del rival (0xD4, 0xD5, 0xD0, 0xCD, 0xCB, 0xC6, 0xC7 / 0xC8, 0xCE: `Rival::id_juego`,
      nuevo) y no en el cuadro en que el golpe conecta;
    - la entrada 1..9 (condiciones 79..87: □ / △ / ○ pulsado, solo, con ↑ o con ↓);
    - las previas: ninguna o 0x2B (las demás, 0x2C..0x32 y 0x21 / 0x22, no están: ese ataque no sale).
  - `BtlAct_PrepareAttack` / `BtlAct_LatchAttack`:
    - partes (anim y anim + 2), ritmo +0x0C × 0.1, velocidad +0x00 × 10 km/h, `cancelAt` +0x08 y registro +0x03;
    - en el modo potenciado, los siguientes +0x0F / +0x10 disponibles;
    - el corte de cámara se elige y se guarda (`Batalla::corte_ataque_tabla`, para la cámara), pero todavía no se pide.
  - `BtlAct_AttackHandler` (`Accion::AtaqueTabla`):
    - primera animación con fundido 0.15, `BtlMove_BeginRiseToOpponent` y velocidad de salida del registro de ataque;
    - las partes que no son la última, a ritmo × 2 (`SetStep`), con el `SetObjRate(2)` de siempre;
    - con velocidad, hacia el rival sin límite de aceleración; al conectar, parado o sin velocidad, frena a 100 km/h;
    - flag 0xD5 para la cámara;
    - al acabar, 0xB (`BtlAct_RequestAttackEnd`).
  - `BtlAct_DecideAttackFollow`: con el golpe conectado, los siguientes del registro y el combo (flag 4); pasado
    `cancelAt`, sale lo que haya en cola. Sin los flags 1 / 2 / 8 / 0x100 / 0x200 ni la parada por choque.
  - `BtlAct_VanishAttackHandler` (0x2B, `Accion::DesvAtaque`): anim 0x26, 6 actualizaciones (oculto desde la 4.ª),
    `BtlMove_SnapToOpponent` (pegado al rival a la distancia de separación) con la cámara sostenida (0xCC), y el ataque.
- **Entrada desde el combo** (`BtlAct_RushHandler`, anim 0x3B con el golpe conectado y no parado, pasado el 40 %): □ →
  0x7B, o 0x7C con `BtlAct_GetHeightRatio` >= 0.5. Ese ratio necesita el techo del escenario (`BtlStage_GetTop`), que
  la llanura de prueba no tiene: por ahora siempre 0x7B. Sin portar: flags2 & 2 con la condición 42 → 0x1F.
- **Flag 0x86 de los registros** (`BtlHit_ApplyHit`): un golpe que conecta con el flag 0x200 de su registro deja que
  el siguiente combo empiece en la segunda mitad (en los datos: el 5.º golpe, los golpes cargados débiles, los
  remates 0x5F..0x65 y los ataques de tabla 0x8D..0x8F, 0x9E y 0xA1). Se borra al salir de las acciones del combo
  salvo con el flag de animación 2 (`BtlAct_UpdateTimers`). Sustituye a la aproximación anterior (□ tras el 40 % del 5.º
  golpe → segunda mitad), que solo queda sin la tabla.
- **Golpe parado** (`Batalla::golpe_parado`, flag 0x5C): el bucle principal y el simulador lo avisan cuando el rival
  para el golpe; con él no salen 0x7B / 0x7C ni los siguientes. Los demás encadenamientos siguen sin mirarlo.
- Probado:
  - compilado sin avisos;
  - simulador sin la tabla: idéntico al `_25 + cámara`;
  - simulador con la tabla y los datos de c1, casos nuevos de `reacciones`:
    - □ seguido: cinco golpes, 0x7B (0x50 → 0x52, el rival retrocede), 0x2B y 0x7D (0x4D → 0x4F, sale volando),
      neutral;
    - golpe cargado débil y □ durante su golpe: el combo sigue en el 6.º golpe (0x3C..0x40);
    - contra la guardia, el 5.º golpe parado ya no da 0x7B;
  - **PPSSPP** (EBOOT real con los datos, en local), Goku (Mid) con □ seguido: el registro da dos "ataque de tabla"
    (0x7B y 0x7D), el rival sale volando y el HUD muestra "ataque de tabla -590".

## RemakePSPAlpha_25 + cámara: volúmenes del cuerpo exportados y volúmenes de ataque leídos (03-12-2026, escrito por Claude)

Sobre el `_25` reconstruido (historial del bundle). Primer punto de la lista acordada con el área de combate
(`VOLUMENES_GOLPE.md`): datos y cargador, sin tocar el combate.

- **Bloque de cuerpo exportado**: nuevo `c<pers>_cuerpo.bin` por personaje, el `mdl->body` del modelo tal cual
  (BobjBodyData / BobjBodyPart, include/battle/bobj_a.h). El decomp no muestra dónde se carga ese puntero, así que se
  buscó en los datos: es el **miembro 1** del archivo del modelo (0x590 + personaje × 10), una cabecera de 0x10 bytes y
  partes de 0x1D0 hasta la del bit 0; los nodos y centros tienen sentido (caderas, piernas, tronco, brazos, cabeza a
  ~15 unidades) y las esquinas locales de cada caja son simétricas (semiejes). 22 partes en Goku (Mid) / Gohan
  (10240 bytes) y 21 en Goku (Early) (9792); el bloque es igual en todos los trajes, por eso uno por personaje.
  `export_psp_cuerpo.py` y BT3Extractor.cs por igual (idénticos byte a byte en los seis), `huellas.txt` con las seis
  líneas: **78 archivos** OK. **Hay que volver a extraer.**
- **Cargador**: `Logic/src/datos/cuerpo.rs` (`cuerpo::cargar` al cargar el personaje, junto a las animaciones de
  cámara; `cuerpo::partes()` da nodo, centro en el espacio del modelo y semiejes, en unidades del juego). El combate
  todavía no lo usa; siguen los puntos 2 y 3 de `VOLUMENES_GOLPE.md` (formas de ataque de las animaciones y las
  pruebas de colisión).
- **Volúmenes de ataque de las animaciones** (punto 2 de `VOLUMENES_GOLPE.md`): `anim::volumenes_ataque(mov, f,
  f_anterior, &mut out)` hace lo de `BtlObjAnim_UpdateEvents` + `BtlObjHit_BuildVolumes`: la primera ventana de golpe
  abierta (eventos HIT_BEGIN / HIT_END emparejados, con el +1/60 del juego), su forma (`BobjAnimShape`: centro y
  r0..r2; `hit->scale` siempre es 1) y un volumen por cada bit de la máscara, con la matriz completa del nodo (nueva
  `NODO_MTX`, guardada junto a `NODO_POS`) en el espacio del modelo y en unidades del juego. `anim::codigo_a_nodo` es
  `BtlObj_GetNodeByCode`, que **no** es la tabla de `mascara_a_nodo`: el código 1 es el nodo 7 (allí el bit 2 es el 4).
  Datos reales: el primer golpe del combo (0x37) abre del fotograma 4 al 9 una esfera de radio 4 en los nodos 0x14,
  0x15 y 0x2E; el golpe cargado 0x4C, radio 7. El combate todavía no lo usa.
- Probado: compilado sin avisos; simulador igual que antes en los seis personajes (el simulador no carga el cuerpo).

## RemakePSPAlpha_25 (03-12-2026, escrito por Claude; área: rival y combate)

Base: el `_24 + cámara` del amigo (rotación de la cámara suavizada aparte y `comun_ataques.bin` exportado), tal cual
(sus tres commits van sobre el `_24`; el zip es idéntico al historial).

- **Postura 0x67** (○ mantenido + △ pulsado; condición 95 = `GUARD_H` mantenido + `BLAST2` pulsado;
  `BtlAct_Action67to69`, btl_act_a.c):
  - Desde neutral (`BtlDecide_Attack` 0x0800054F incluye 0x400) y desde la guardia (`BtlAct_GuardHandler`:
    `BtlDecide_Attack(0x400)`).
  - Anim 0xF7 (fundido 0.15); quieto mirando al rival (`BtlMove_Step(6, 6, 7, 0, 100 km/h)`); flag 0xD5 para la
    cámara.
  - Ki: `BtlMember_SpendKi(BtlParam_GetKiDrain67, 0)` por actualización = parámetro +0x4C / 30 (en Max Power no gasta).
    Datos: 9000 por segundo en los seis personajes.
  - Al acabar la animación: sin ki → 0x38; sin ○ mantenido (condición 34 falsa) → 0xB (la última petición gana).
  - Las guías la llaman Sonic Sway. Su contraataque no está: el flag 0x70 (el golpe del rival durante la postura) encadena
    `BtlAct_GetChainAction(+0x88)`, y el rival no ataca.
- **Burla 0x43** (`BtlAct_NeutralHandler` / `BtlAct_Action43`, btl_act_d.c / btl_act_c.c): en neutral, más de 90
  actualizaciones seguidas (work[2], a 0 en cada cambio de acción) con el miembro sin burla (+0xA0 <= 0) y sin el rival
  K.O. (flag 0xB1) → 0x43. Lo que decidan las tablas con una entrada pasa por encima. Anim **0x185**
  entera (sin fase de decisión) y vuelta a 0xB; +0xA0 del miembro + 1, así que una vez por miembro. `Batalla::rival_ko`
  lo pone el bucle principal (y el simulador) con `Rival::ko`.
- Probado:
  - compilado sin avisos;
  - simulador `reacciones`, casos nuevos:
    - postura con 30000 de ki: 300 por actualización; soltando ○ en el cuadro 200 → neutral con 4500;
    - mantenida: sin ki → guardia;
    - desde la guardia, igual;
    - burla a los 180 cuadros, una sola vez en 900;
  - el resto, idéntico al `_24 + cámara` salvo las burlas que ahora aparecen tras 3 s quieto en las pruebas largas y
    0x67 entre las acciones visitadas de `azar`;
  - **PPSSPP** (EBOOT real con los datos, en local), Goku (Mid):
    - quieto 3 s: el registro da "burla 0x43" y se ve la anim 0x185 (190 cuadros);
    - ○ + △: postura 0xF7 con el ki bajando (40000 → 37300 → 18700 en ~2.4 s) y neutral al soltar ○.

## RemakePSPAlpha_24 + cámara: rotación de la cámara y tabla de ataques del roster exportada (03-12-2026, escrito por Claude)

Sobre el `_24` tal cual (historial del bundle; ya trae el sostenido en los teletransportes y el suelo).

- **Rotación suavizada por ángulos** (`ChrCam_Update`, btl_char_cam_modes.c): el juego suaviza el ojo
  (`Vec4_Lerp` con el ritmo) y, aparte, la rotación pedida: la diferencia de ángulos con la vuelta
  (`BtlUtil_WrapAngles`) por el mismo ritmo, y después suma el giro del temblor. El port suavizaba un punto mirado a 10
  unidades: igual en giros pequeños, pero en los grandes el punto cortaba por dentro (la mirada se acortaba y el giro
  no seguía el ángulo). Ahora `CamaraJuego` guarda `liso_yaw` / `liso_pitch` y el punto mirado se rehace a 10
  unidades del ojo suavizado; el sostenido (0xCC), `ChrCam_KeepBehindHead`, el suelo y el temblor siguen igual.
- **Tabla de ataques del roster exportada** (para el área de combate; el port todavía no la usa): nuevo
  `comun_ataques.bin`, los 62 registros de 0x18 bytes de las acciones 0x70..0xAD tal cual. Origen: `BtlChar_AllocAll`
  (btl_char_mgr.c) pone en gBtlChars->tbl[0..5] las palabras 3, 5, 6, 7, 8 y 9 de la cabecera de común 2, así que
  roster + 0x2C (tbl[3]) es la **palabra 7** (la "tabla 7 de comun 2" de `FALTANTES_COMBATE.md`; la palabra 11 no:
  apunta al mismo sitio que la 10 y la 12). Comprobado con los datos: el registro de ataque (+0x03) va de 14 a 162
  (menos de `BTL_ATK_COUNT` 163), el tipo (+0x05) de 0 a 8, los siguientes (+0x0D..+0x10) son índices de la misma
  tabla, y detrás quedan dos registros vacíos (0xAE / 0xAF). Es común a todos: lo de cada personaje es el bit de
  habilidad (+0x13). `export_psp_ataques.py` y BT3Extractor.cs por igual (idénticos byte a byte), `huellas.txt` con
  su línea: **72 archivos** OK. **Hay que volver a extraer.** Sirve para el ataque de tabla tras el dash circular
  (0x90), los combos de seguimiento (Dragon Tornado, Heavy Crush...) y 0x7B / 0x7C del combo.
- Probado: compilado sin avisos; simulador igual que antes en los seis personajes. Prueba aparte (cámara fijada, el
  rival pasa de delante a detrás): la mirada gira de +0.51 a −2.83 rad pasando por ±pi con la vuelta, y su largo se
  queda en 10.00 en todos los cuadros. En PPSSPP no se pudo comprobar (la entrada simulada choca con el foco de las
  ventanas).

## RemakePSPAlpha_24 (03-12-2026, escrito por Claude; área: rival y combate)

Base: el `_23 + cámara` del amigo (la cámara no atraviesa el suelo), tal cual: su historial es el `_23` más su commit.

- **Técnicas cargables** (tipo 2 → acciones 0x10F..0x111, `BtlAct_SuperChargeHandler`, btl_act_f.c). Antes el port las
  hacía como un rayo normal; en los datos de los seis personajes son la ranura 2 de c0 y c2.
  - Carga: en el bucle de la animación +1, por actualización de 30 Hz, el contador sube; la carga (luchador +0xE44)
    es contador × 2 / (`chargeLimit` +0x1CC × 30), llena (1) a la mitad del límite.
  - Soltar △ (entrada 0x6F: `BTLC_SWITCH` con el flag 0xA2 de la carga) pide el disparo para la actualización
    siguiente y, si la carga está llena, levanta el flag mantenido 0x9C. Al llegar al límite dispara sola.
  - Daño (`BtlSuper_GetDamage`): +1/10 con el flag 0x9C (redondeado a 10) y al final daño + daño × carga ×
    (`chargeScale` +0x1D8 − 1), en coma flotante y truncado. Datos: 2 s y ×1.5 en todas las ranuras.
  - `BtlSuper_Begin` borra la carga y los flags 0x9B..0xA0 al empezar cada técnica (también la Ultimate, por el
    `Begin` forzado de la 0x105).
  - No portado: la habilidad 0x4A (carga × 1.5) y los efectos y sonidos de la carga llena.
- Probado:
  - compilado sin avisos;
  - simulador `reacciones`, técnica cargable de 6000 en 6 golpes:
    - △ pulsado un cuadro: dispara al empezar el bucle, carga 0.067, 1033 por golpe;
    - 40 cuadros: carga 0.367, 1183;
    - soltada con la carga llena: flag 0x9C, 1650 (1000 → 1100 → ×1.5);
    - mantenida: dispara sola al límite, 1500;
  - todo lo demás (`reacciones`, `azar`, recorrido por defecto, `ultimate`, y `azar` / recorrido con los datos de
    c0 y c2) idéntico al `_23 + cámara`;
  - **PPSSPP** (EBOOT real con los datos, en local):
    - Goku (Early), c0, carga de ki y L + △ mantenido 1.75 s: el registro da "disparo con la carga llena (0x9C)" y
      el rival pasa de 50000 a 38780: 11220 en 6 golpes, lo que da la fórmula (6730 / 6 → 1130, +1/10 → 1250, ×1.5
      → 1875; cinco golpes de 1880 y el 6.º al 97 %, 1820);
    - comprobación del `_23` en el mismo EBOOT: Goku (Mid), c1, en Max Power: Kamehameha de 8780 en 6 golpes (6 ×
      1470 con el 6.º al 97 %) y el registro da "max power: fin" al acabar la técnica.

## RemakePSPAlpha_23 + cámara: la cámara no atraviesa el suelo (02-12-2026, escrito por Claude)

Sobre el `_23` tal cual (historial del bundle; trae el sostenido de la cámara del `_22 + cámara`, pero no esta segunda
parte, que salió después en el mismo paquete).

- **La cámara no atraviesa el suelo** (`BtlCam_TraceStage` + `StgCol_TraceSphere`, btl_cam.c / eft_det_b.c): una
  esfera de radio 2 (unidades del juego) barre del punto seguido (empezando dos radios por detrás) hacia el ojo
  suavizado; si toca el escenario, la cámara se dibuja donde toca (cam->pos; cam->eye no cambia) y la mirada conserva
  su dirección. En la llanura de prueba el escenario es el suelo: el centro se para a 0.2 sobre y = 0
  (`camara_juego::trazar_suelo`). Con choque en los modos fijado y fija, `ChrCam_TurnToOpponent` gira el rumbo de la
  mirada hacia el rival: t = curva(1 hasta 50 unidades de distancia, 0 a 1000) × (1 − fracción del choque).
  Aproximaciones: el giro se aplica sin el suavizado de la rotación (el port suaviza puntos, no la rotación); paredes
  y techos esperan a los escenarios de verdad. En la llanura casi nunca salta: la propia cámara fijada deja el ojo a
  ~0.5 sobre el suelo aunque el rival esté muy alto; sirve para los cortes y las alturas bajas.
- Con la flag 0xCC el juego tampoco aplica `ChrCam_KeepBehindHead` (keepBehind = 0); el port ahora tampoco.
- Probado: compilado sin avisos; simulador igual que antes en los seis personajes. Pruebas aparte: `trazar_suelo` con
  punto seguido a 1.2 y ojo a −0.8 dos unidades detrás: se para en (0, 0.2, −1) con fracción 0.562 (comprobado a
  mano); con el ojo por encima de 0.2, sin choque; cámara fijada con el rival a 0.9 / 3 / 6 / 12 / 25 de altura: el
  ojo nunca baja de 0.5.

## RemakePSPAlpha_23 (02-12-2026, escrito por Claude; área: rival y combate)

Base: el `_22 + cámara` del amigo (la cámara se sostiene en los teletransportes, flag 0xCC), unido tal cual (avance
rápido: su commit va directamente sobre el `_22`; el zip es idéntico al historial del bundle).

- **Golpes de las técnicas** (`BtlSuper_GetHitCount`, btl_tech_b.c): disparos (+0x93, al menos 1) × hitsB (+0x96, al
  menos 1) × (hitsC (+0x9C) + 1); un producto de 0 o menos cuenta como 1. En los datos de los seis personajes: los
  rayos tienen de 5 a 8 golpes, la ranura 3 de c14 / c16 10 disparos, y los rush y las ultimates de tipo 7, 1 (leído en
  local y borrado). Antes el port daba todo el daño de la técnica en un golpe.
- **Daño de la técnica según `BtlSuper_GetDamage`**, en su orden (`Batalla::dano_tecnica`):
  1. daño base (+0x184) o a la guardia (+0x190) entre los golpes;
  2. redondeo hacia arriba a 10;
  3. en Max Power (flag 6) y fuera de la Ultimate, +1/5;
  4. con el flag 0x8000 de la técnica y el flag 0x98 (habilidad 0x18), +3/10;
  5. cada paso redondeado a 10.

  Cada golpe pasa por `BtlMember_Damage` (escala del combo desde el 5.º, redondeo; en la guardia, sin matar ni contar
  en el combo); la reacción del rival se pide una vez. Los rush con secuencia usan el total (`BtlSuper_SetupRushDamage`).
  El aviso muestra el daño aplicado y el número de golpes.
- Simplificaciones (documentadas en el código):
  - los golpes llegan todos juntos al alcanzar (en el juego, repartidos en el tiempo);
  - el daño se calcula al disparar (el juego, al alcanzar);
  - la escala de la base por las curvas de stats (filas 9 / 10 de `gBtlStatCurve`) se toma como 1, nivel 0.

  No portado: las formas rápidas 0x115..0x11A (×3/10), el flag 0x9C (+1/10), la carga de las cargables, los casos de
  los ids 0x268 / 0x2CD / 0x2D5 y las habilidades de objetos 0x37 / 0x6F / 0x77.
- **Arreglo: el Max Power no acababa después de una técnica.** El gasto de ki de la técnica, pagado con la barra de
  Max Power, la deja a 0. El port solo comprobaba el final dentro de "barra > 0", así que el modo potenciado se quedaba
  para siempre. `BtlAct_UpdateGauges` corre `BtlMember_SubMaxPower` y `BtlMember_IsMaxPowerEmpty` sin el flag 0xBB
  aunque la barra ya esté a 0: ahora el modo acaba en cuanto termina la técnica.
- Probado:
  - compilado sin avisos;
  - simulador `reacciones` con casos nuevos:
    - técnica en Max Power: el modo acaba 2 cuadros después de la técnica;
    - 6 golpes de 500: el 6.º al 97 % (490), total 2990;
    - contra la guardia: 6 × 80 = 480;
    - en Max Power: 6 × 600 = 3590;
  - todo lo demás (`reacciones`, `azar`, recorrido por defecto, `ultimate`) idéntico al `_22 + cámara`.

  **Sin probar en pantalla.**

## RemakePSPAlpha_22 + cámara: la cámara se sostiene en los teletransportes (02-12-2026, escrito por Claude)

Sobre el `_22` tal cual (historial del bundle).

- **Flag 0xCC** (`ChrCam_Update`, btl_char_cam_modes.c): la actualización en que un luchador se teletransporta, la
  cámara se queda con el ojo y el punto seguido del cuadro anterior (antes que los cortes), y después siguen el
  temblor, el radio del escenario y el suavizado; al soltarla la cámara va suavizando hasta el sitio nuevo. El port no
  lo hacía: la cámara empezaba a moverse hacia el luchador teletransportado en el mismo cuadro. Ahora: `Entorno::sostener`
  (`CamaraJuego::actualizar`) y `Batalla::sostener_cam` (2 cuadros por actualización de 30 Hz).
  - **Ataque de desvanecimiento** 0x5A..0x5D (`BtlAct_SmashVanishHandler`): el juego la levanta en sus pasos 1
    (`BtlMove_SnapToOpponent`) y 2 (el teletransporte); el port hace los dos en uno, así que la cámara se sostiene
    las dos actualizaciones desde el teletransporte.
  - **Habilidad de teletransporte** 0xFF / 0x100 (`BtlAct_SkillTeleport`): actualizaciones 5 y 6 con el objetivo
    fijado (la 7 ya hacía el salto de cámara 0xCD). Ninguno de los seis personajes de prueba tiene una habilidad de
    este tipo en sus datos, así que no se ve todavía.
  - Los demás que la levantan no están en el port: 0x24 (`BtlAct_VanishBehindHandler`), 0x2B, 0x2E, los rayos con
    teletransporte (`BtlAct_SuperWarpBeamHandler`) y la llegada de otro miembro del equipo (0xF4 / 0xF7).
- Probado: compilado sin avisos; simulador igual que antes en los seis personajes; prueba aparte de la cámara (el
  luchador salta 8 unidades): sin la flag el ojo se mueve 3.3, 6.0, 8.3 y 10.3 en cuatro cuadros, con ella 0 en los
  cuatro y luego sigue.

## RemakePSPAlpha_22 (02-12-2026, escrito por Claude; área: rival y combate)

Base: el `_21 + cámara` del amigo (el ojo de la cámara no sale del escenario).

- **Dash circular** (acción 0x33, `BtlAct_CircleDashHandler` + `BtlMove_CircleOpponent`): durante el dash dirigido,
  otra vez L + X sin dirección (ki ≥ 10000, objetivo fijado, lejos o con el rival saliendo volando). Rodea al rival
  hasta su espalda: va hacia un punto a 200 unidades del juego (20 en el mundo) a mitad del giro que falta, que se
  cierra al acercarse a la espalda, a la velocidad tipo 0x13 (3500 km/h) gastando ki tipo 3 (48000 / s); frena al
  llegar, al chocar, sin ki o sin objetivo (0x1A, 0.3 s). Corte común 4.
- **Golpe del dash circular** (0x6B..0x6F, `BtlAct_Action6Bto6F`): ya a la espalda y cerca, □ + dirección: un golpe
  guiado a 1500 km/h con los registros 0x34.. (0x3E.. en una persecución), corte común 0x20 en persecución; al
  conectar, persecución si sale volando o □ = combo. Los seis personajes lo tienen (flags2 bit 0x10000).
- Valores comprobados con los datos reales de los seis personajes (leídos en local y borrados); los mismos como
  valores por defecto sin el archivo.
- Corregido en `CONTROL_BATALLA.md`: la lista de "sin implementar" estaba vieja (golpe cargado a tope, Dragon Smash,
  ataques de desvanecimiento, Giant Throw, lanzamiento y Max Power ya están).
- Simulador: dash dirigido + L + X → rodea al rival 165° desde la línea inicial (a su espalda), 12 actualizaciones de
  ki a 1600; con □ en la parada sale el golpe 0x6E y el rival retrocede.
- Probado: compilado sin avisos; simulador `reacciones` (63 grupos; los anteriores sin cambios), prueba al azar de
  200000 cuadros y recorrido por defecto sin problemas. **Sin probar en pantalla.**

## RemakePSPAlpha_21 + cámara: el ojo no sale del escenario (02-12-2026, escrito por Claude)

Sobre el `_21` tal cual (historial del bundle; ya trae el límite del lado del `_20 + cámara`).

- **Confirmado en pantalla** (lo comprobó el dueño del proyecto con el `_20 + cámara`): con el objetivo fijado y el
  rival cerca, se le ve al lado de Goku en vez de tapado detrás.
- **Radio del escenario en la cámara** (`ChrCam_Update`, btl_char_cam_modes.c): después del temblor y antes de suavizar,
  el ojo (y el punto seguido) se recortan en x / z al radio del escenario (`BtlStage_GetRadius`), en todos los modos y
  en los cortes. El port no lo hacía: con el luchador en el borde el ojo quedaba fuera. Ahora usa el radio de la
  llanura de prueba (`RADIO_ESCENARIO`, el mismo que limita a los luchadores); la mirada se desplaza con el ojo porque
  el juego guarda la rotación aparte. Aproximación: el ritmo de suavizado se sigue calculando antes del temblor, como
  ya hacía el port.
- Probado: compilado sin avisos; simulador igual que antes en los seis personajes; prueba aparte (jugador en x = 54 de
  espaldas al borde, rival en x = 50, 240 cuadros con el objetivo fijado): el ojo se queda en 55.000, el límite.

## RemakePSPAlpha_21 (02-12-2026, escrito por Claude; área: rival y combate)

Base: el `_20 + cámara` del amigo (límite del lado de la cámara fijada; ese mismo cambio ya lo había unido desde su
`_19 + cámara`: el código es idéntico y queda su versión).

- **Daño que recibe el rival según `BtlMember_Damage`** (btl_char_member.c), en su orden:
  - mitad si la animación del rival lleva el flag 0x800 (cayendo, en el suelo);
  - **escala del combo**: desde el 6.º golpe seguido, −3 % por golpe hasta un mínimo del 50 % (la cuenta se borra
    al salir del estado de daño, flag 0x95; en el port, al volver a neutral);
  - defensa del personaje: parámetro +0x7C (`BtlParam_GetDamageTakenScale`; 1.0 en c0 / c1 / c2 y 1.1 en
    c14 / c15 / c16 en los datos);
  - redondeo hacia arriba a múltiplo de 10.
- **La guardia no mata ni cuenta en el combo** (flags 0xC de `BtlColl_Guard*` / `BtlHit_ApplyGuard`): el daño a la
  guardia deja al menos 1 de vida. Antes el rival podía caer K.O. por el daño a la guardia.
- El aviso del golpe muestra el daño aplicado.
- Simulador: 12 golpes seguidos (1210 × 5, luego 1170, 1130, 1100, 1060, 1030, 990, 950) y la guardia contra un rival
  con 150 de vida (queda en 1).
- Probado: compilado sin avisos; simulador `reacciones` (61 grupos; los 59 anteriores sin cambios), prueba al azar de
  200000 cuadros y recorrido por defecto sin problemas. **Sin probar en pantalla.**

## RemakePSPAlpha_20 + cámara: límite del lado de la cámara fijada (02-12-2026, escrito por Claude)

Sobre el `_20` tal cual (historial del bundle).

- **Límite del lado** (`ChrCam_GetSideLimit`, btl_char_cam_modes.c): `max(pi/4, atan(obj + 0x1000))`, y obj + 0x1000
  es la cabecera +0x24 del pmdl (`btl_capi_a.h`). El port usaba pi/4 fijo; el disco tiene 3.066 en Goku (Mid),
  Gohan (Mid) y sus formas (límite 1.255 rad = 72°) y 2.406 en Goku (Early) (1.177 rad = 67°). Con el límite del juego
  la cámara fijada se abre más hacia el lado (el giro del offset y la corrección de la mirada de
  `ChrCam_CalcLockOn` escalan con él), así que el rival deja de quedar tapado detrás del jugador a corta distancia.
- Datos: el valor va en el relleno de la cabecera BT3M (+0x20, f32 tal cual; `export_psp_model.py` y BT3Extractor.cs
  por igual, idénticos byte a byte en los 42 modelos; frente a los anteriores solo cambian esos 4 bytes).
  `huellas.txt` regenerado con el disco de referencia: cambian las 42 líneas de `c*_n*.bin`, **71 archivos, 0
  distintos**. **Hay que volver a extraer**; con modelos antiguos (0 en +0x20) queda pi/4 como antes. En el port:
  `Cargado::cuerpo_24` y `CamaraJuego::fijar_cuerpo`.
- FALTANTES: el Giant Throw sin corte de cámara es lo que hace el juego (`BtlAct_Throw` no lo pide en 0xB9).
- Probado: compilado sin avisos; simulador igual que antes en los seis personajes. En PPSSPP arranca la batalla con el
  EBOOT nuevo (sobre el `_19`); la vista fijada no se llegó a capturar (la entrada simulada no es fiable), así que el
  encuadre está por confirmar en pantalla.

## RemakePSPAlpha_20 (02-12-2026, escrito por Claude; área: rival y combate)

Base: el `_19` del amigo (aura, HUD, partículas de la carga), importado tal cual.

- **Lo que gana el atacante con cada golpe que conecta** (`BtlHit_ApplyHit`): el ki del registro (+0x0A,
  `BtlAtk_GetKiGain`; no con el flag 0x98) y el medidor +0xD80 (+0x10, tope 100000). El medidor baja 400 por
  actualización (`BtlAct_UpdateGauges`) y **acelera la carga de los golpes cargados** (`BtlAct_GetChargeRate`:
  (1 − t) × +0x74 + t × +0x78); antes el port usaba solo +0x74. Con la guardia no se gana nada; el resultado de
  guardia 5 suma 50000 al medidor del atacante.
- **Habilidad 0x18**: además del ki lleno, el flag 0x98: gasta kiMax / duración por actualización (no el primer
  cuadro ni en una técnica; en Max Power no gasta) y mientras dura no hay regeneración ni ki por golpe; sin ki, se
  acaba. **Atributo 0x200**: ki lleno, +30000 de Max Power y modo potenciado (antes solo el ki).
- **Barras del rival** (`Rival::barras`): ki y blast como el jugador (40000 y un stock al empezar), con los flags de
  animación 0x10000 / 0x20000 de su estado. La guardia con el resultado 5 le cuesta +0x08 del registro (20000 en los
  datos) y el rush parado 20000 (`BtlHit_CheckRush`). Sin ki (flag 0xBE) pasa a **0xEA** (0xD4 en bucle) en vez de a
  la guardia, y vuelve al recuperar +0x2C a +0x3C por segundo. Su ki y su blast salen en el HUD del amigo (lado 1).
- **Corrección en `FALTANTES_COMBATE.md`**: la barra de blast no sube por golpe en el juego (solo el flag de animación
  0x20000, el resultado de guardia 6, desviar un ki blast y las esquivas con habilidades); lo que sube por golpe es el
  ki.
- Simulador: casos de ki y medidor por golpe (y con guardia), habilidad 0x18, atributo 0x200 y el ki del rival contra
  la guardia (dos resultados 5 lo dejan sin ki).
- Probado: compilado sin avisos; simulador `reacciones` (59 grupos), prueba al azar de 200000 cuadros y recorrido por
  defecto sin problemas; valores comprobados con los datos reales de los seis personajes (leídos en local y
  borrados). **Sin probar en pantalla.**

## RemakePSPAlpha_19 (02-12-2026, escrito por Claude; área: aura de carga, etapa 1)

Base: el `_18`.

- **Qué es la carga del original** (`EftCharge`, `src/battle/eft_r.c`): mientras el luchador carga ki (petición 7)
  pone en su nodo 3 el conjunto de emisores de la entrada 2 de su paquete de efectos (miembro 5 del archivo de
  técnicas). En los 6 personajes del port son 16–17 emisores de 5 tipos: 5 partículas (`EftPtcl`), 9 cuadros, 14
  sprites animados, 16 sprites de cara a la cámara y 18 rayos en cadena. Fases: inicio (al empezar a cargar), ráfaga
  (petición 8 a ki lleno: nodo 1 y onda `ScrWarp`) y fin (al soltar).
- **Extracción**: `Scripts/extraccion/export_psp_carga.py` (= `ExportarCarga` de `BT3Extractor.cs`, mismos bytes)
  → `c<pers>_carga.bin` ("BT3C": las entradas del paquete del juego tal cual, con sus hojas de textura en "BT3T").
  `huellas.txt` regenerado: 71 archivos. Las formas base comparten conjunto; SSJ y SSJ2 traen el suyo.
- **Port** (`Logic/src/graficos/carga.rs`, `ptcl.rs`): la biblioteca de conjuntos de emisores (`EftEmit_LoadSet`,
  `InitState`, `GetFlags`, `Spawn`: fases, huecos de nodos con `gEftEmitNodeSlot` = (0, 1, 3, 4, 5, −1, −1, 0) del
  ejecutable, dirección, desplazamiento, escala animada) y el módulo de partículas `EftPtcl` entero (claves y su
  mezcla, reserva de 500, emisión, las tres etapas de velocidad / ancho / alto, pulsos, deriva, fundidos, dibujo en
  cuadros a lo largo del eje y sprites). Se pide con la acción de carga (0x37) y se suelta al dejar de cargar.
- Probado en PPSSPP (60 FPS): chorro azul-blanco en Goku base, dorado en SSJ; sale también con poco ki (el original
  no lo condiciona al ki) y se apaga al soltar, quedando el aura normal. No probado en la PSP real.
- Pendiente (etapas 2–4): tipos 9 y 16, tipo 18 (rayos), tipo 14 (sprites animados) y la ráfaga a ki lleno con
  `ScrWarp`. Las formas 1 / 2 de partícula se dibujan como cuadros en el mundo (el juego, como sprites en pantalla del
  mismo tamaño) y las capas 2 / 3 se aproximan.

## RemakePSPAlpha_18 (02-12-2026, escrito por Claude; área: HUD y aura)

Base: el `_17`. Investigación en `Docs/habilidades/KI_REPRESENTACION_VISUAL.md`.

- **Extracción**: `Scripts/extraccion/export_psp_interfaz.py` (y lo mismo en `BT3Extractor.cs`, salida idéntica) saca
  `hud_tex.bin` (hoja 0 del archivo de HUD, id 6), `aura_tex.bin` (llamas del aura: común 3, entrada 3) y
  `aura_prm.bin` (parámetros del aura: común 3, entrada 1). `huellas.txt` regenerado: 65 archivos.
- **HUD del juego** (`Logic/src/interfaz/hud.rs`, de `hud_b.c` / `hud_a_d.c`): marco, vida en barras de 10000 con su
  estela y marcas, ki en 5 barras de 20000 con la capa de estela (400 / 606 / 800 por actualización), la de reserva y
  las luces (latido con el ki lleno), Max Power en barras de 6000 con sus luces, dígito del stock de blast con su
  destello y barrita, y las chispas azules del modo potenciado dentro de la silueta del panel. Lado 0 el jugador, lado
  1 el rival en espejo. Máscaras del GS (alfa de destino) con el stencil de la PSP. Sustituye a las barras de debug.
- **Aura** (`Logic/src/graficos/aura.rs`, de `eft_m.c` / `eft_n.c` y `BtlFx_UpdateAura`): llamas por las 10 partes del
  cuerpo con la textura y la paleta del tipo de aura del personaje (byte +3 del parámetro: Goku / Gohan base 5,
  SSJ 8 = dos colores), visible desde el 50 % de ki, fuerza = ki / kiMax, ráfaga al cargar, oculta en técnicas,
  secuencias de rush y Max Power.
- `Logic/src/graficos/texpack.rs`: cargador del formato "BT3T" (imagen de 4 / 8 bits con la paleta de otra entrada).
- Corrección (mismo día): el panel del rival salía con la textura sin reflejar. El lado 1 ya se refleja al llevar
  x a 480 − x; ahora solo se invierten las UV de los sprites con espejo propio (dígitos e iconos, como
  `HudGauge_SelectSide`), así que el panel encaja en espejo y los números se leen derechos.
- Aura más fiel en brillo: el GS modula textura × color / 0x80 (un color por encima de 0x80 aclara); el port lo
  recortaba a 255. Ahora usa el modo ×2 de la PSP (`Fragment2X`) con el byte del juego tal cual. El aura sigue
  visible fuera de la carga mientras el ki esté por encima de la mitad, con fuerza ki / kiMax (`BtlFx_UpdateAura`);
  sin la ráfaga de la carga las llamas son más cortas y quedan pegadas al cuerpo.
- Probado en PPSSPP (60 FPS): HUD con ki 40000 → 100000, Max Power (barras azules y chispas en el panel), aura azul en
  Goku base y dorada en SSJ. No probado en la PSP real. Pendiente: brillo del modo potenciado (EftGlow), rayos del
  cuerpo (EftBolt), cara del personaje en el panel, iconos de estado, vida del jugador (el port aún no le hace daño)
  y ki / stocks del rival.

## RemakePSPAlpha_17 (02-12-2026, escrito por Claude; área: cámara, movimiento y rendimiento)

Base: el `_16`.

- **Cámara que no volvía tras el golpe cargado**: `BtlAct_Update` termina el corte de cámara en cada cambio de acción
  (`ChrCam_EndCut`, salvo el flag 0xDD), pero el port solo lo hacía en algunas acciones. El corte común 0x1C..0x1F del
  golpe cargado a tope (`BtlAct_SmashFullHandler`) es HOLD, así que seguía activo para siempre al volver a neutral.
  Ahora `entrar()` termina el corte en todo cambio de acción (también el 7 / 8 del lanzamiento).
- **Auto posicionamiento al volver al rango del rival**: la fila 1 de `BtlDecide_Main` (0xE si está cerca, flag 0x13;
  si no 0xD) se evalúa en cada decisión de 0xD y 0xE. El port solo elegía al empezar a moverse: al alejarse y volver
  con la dirección mantenida seguía en 0xD (movimiento libre, sin encarar al rival). Ahora cambia de 0xD a 0xE y al
  revés al cruzar el rango (con la histéresis de 30 / 40 del port).
- **Suelo más barato**: los 9600 vértices sueltos con normal y luz por vértice (270 KB que el GE lee cada cuadro
  mientras la CPU arma la lista en modo directo) pasan a 40 tiras de 82 vértices compartidos con una textura de
  cuadros 8 × 8 (66 KB, sin luz). La luz del suelo es constante y se precalcula en los dos colores con la fórmula del
  GE (`iluminar_suelo`). Mismas baldosas de 3 m (más grandes podrían desaparecer al cruzar el plano cercano).
- **CPU a 333 MHz** (`scePowerSetClockFrequency(333, 333, 166)` al arrancar; el sistema deja los homebrew a 222).
- Probado en PPSSPP: menú y batalla dibujan el suelo igual que antes; alejarse (0xD) y volver con ↑ mantenido pasa a
  0xE de cara al rival. El golpe cargado a tope (Max Power + habilidad 0x200) no se ha probado en pantalla. Los
  tiempos de CPU hay que medirlos en la PSP (PPSSPP no los refleja).

## RemakePSPAlpha_16 (01-12-2026, escrito por Claude; área: rival y combate)

Base: el `_15` con el `_14 + cámara` del amigo encima (movimiento de raíz del jugador; unido sin conflictos de código).

- **Movimiento de raíz del amigo, revisado** con `btl_char_ctl_d.c`: `BtlChar_PoseToObj` resta R × la raíz anterior
  salvo con la flag 0x2B (o keepRoot = 0) y `BtlChar_ObjToPose` lee la nueva, así que la posición avanza R × (raíz
  ahora − antes), o R × raíz al empezar una animación; los ejes son los de `colocar_secuencia` / `nodo_mundo`. Dar la
  vuelta a una animación en bucle no levanta 0x2B en el juego (`BtlAnim_AdvanceLoop`), igual que en su versión.
- **Corrección**: cinco sitios empezaban una animación sin pasar por `anim()` (el ki blast que repite 0x71 / 0x72, los
  ki blasts 0xAF..0xB3 del `_15` y la animación de cierre de la transformación) y no contaban como animación nueva,
  así que el primer cuadro de raíz se medía contra la animación anterior. Ahora usan `reiniciar_anim()`.
- **Movimiento de raíz del rival** (`Rival::mover_raiz`, la misma regla): casi todas sus reacciones están rebasadas
  en la tabla de flags y se mueven con su animación (tambaleos 0xA0..0xBA, aterrizajes, levantarse; a cero solo
  0xBB..0xC2, 0xC5, 0xCA y 0xCB). Fuera durante la secuencia; separación del port (0.9) y radio del escenario.
- **Sin comprobar en pantalla**: ni el amigo pudo comparar en PPSSPP ni esta sesión tiene emulador, y el simulador no
  tiene animaciones (no ejecuta ninguno de los dos movimientos de raíz). Hay que probar en PPSSPP o en la PSP: combo
  y agarre del jugador (avanzan lo que marca la animación) y tambaleos / levantarse del rival. Si algo se ve mal,
  los dos commits a revertir son el del amigo (e5f7c95) y la parte del rival de este.
- Probado: compilado sin avisos; simulador `reacciones` igual que antes de la unión (54 grupos) y prueba al azar de
  200000 cuadros sin problemas.

## RemakePSPAlpha_15 (01-12-2026, escrito por Claude; área: rival y combate)

Base: el `_14`.

- **Ki blast cargado** (acción 0xAF, `BtlAct_ChargedKiBlastHandler`): △ mantenido exactamente 6 actualizaciones
  (condición 90; también queda en cola durante un ki blast normal). 0x7B -> 0x7C mientras △ siga -> 0x7D al soltar o al
  acabarse 0x7C. La carga es el progreso de 0x7C: < 0.3 registro 1, < 0.9 registro 2, si no 3
  (`BtlKiBlast_GetCurrentKind`); paga el ki de ese registro al empezar 0x7D. Goku (Mid): daño 500 / 900 / 1300,
  reacción 4 / 7 / 15 (tambaleo, tambaleo largo, sale volando).
- **Ki blasts del dash** (0xB0 / 0xB1) y **del salto** (0xB2 / 0xB3), que tienen los seis personajes (flags2 bit 0x10):
  - En el dash, la animación sale de hacia dónde mira respecto a la cámara (de frente 0x77, a los lados 0x78 / 0x79,
    que disparan a 90° del avance) y el personaje sigue moviéndose como en el dash. De frente con objetivo fijado
    se guía hacia el rival (`BtlMove_SteerAtOpponent` con sus topes de 54°). Al acabar vuelve al dash.
  - En el despegue, en el aire y subiendo: se queda quieto en el aire y dispara hacia abajo (al rival entre 18° y
    45° bajo el horizonte con objetivo fijado, 45° sin él). Al acabar cae si no estaba en vuelo.
- **Los 12 registros de ki blast** del personaje (`c<pers>_param.bin` +0x100): cada disparo usa el de su tipo
  (velocidad, persecución, vida, daño, dispersión, coste, reacciones y guardia) y su **radio** (+0x28, el
  `EftRArg.radius` del juego; antes todos medían 0.12). Límites de `BtlMove_CanFireBlast`: normales vivos < +0x80,
  cargados vivos < +0x82 (1 en los datos). Sin el archivo, los valores de referencia de Goku (Mid) en vez de los
  inventados de antes.
- **Golpe en picado desde el salto** (0x59): □ en el despegue o en el aire, como en el juego (antes solo subiendo).
- `BtlMove_SteerAtOpponent` completo (con su paso máximo); el dash dirigido y los rush de técnica lo usan como antes.
- Controles nuevos en `Docs/controles_psp.md` y `CONTROL_BATALLA.md`: △ mantenido (cargado), △ durante el dash, △ en
  el salto.
- Simulador: casos de los tres niveles de carga, guardia, límite de vivos, dash (de frente, a los lados, con objetivo)
  y salto; disparo de sustitución en las animaciones de disparo (el simulador no tiene sus eventos).
- Probado: compilado sin avisos; simulador `reacciones` (54 grupos), prueba al azar de 200000 cuadros (pasa por
  0xAF..0xB3) y recorrido por defecto sin problemas; registros comprobados con los datos reales de los seis
  personajes (leídos en local y borrados).
- Pendiente: los efectos (los cargados se dibujan como esferas de su radio; los del salto de Goku son discos en el
  juego, tipo 4), el flag 0x31 que adelanta la cola de 0xB0 (sale al acabar), las variantes de cabeceo de 0xAE
  (`BtlAct_SetPitchMotion`).
## RemakePSPAlpha_14 + cámara: movimiento de raíz de las animaciones (01-12-2026, escrito por Claude)

Sobre el `_14` tal cual (historial del bundle). Mi versión de los rayos que agarran no va: el `_14` ya la trae.

- **Movimiento de raíz** (`Batalla::mover_raiz`, `anim::raiz_tabla`), de `BtlChar_UpdateMotion` (btl_char_mgr.c): la
  acción, después `BtlChar_PoseToObj(chr, 1)` (objeto = posición − R × raíz del cuadro anterior), se muestrea la
  animación y `BtlChar_ObjToPose` lee la posición del nodo 0 (`xf.rootPos`, BtlObj + 0x970, `bobj_a.h`). La posición
  avanza R × (raíz ahora − raíz antes); el cuadro en que empieza una animación (flag 0x2B, `BTL_ANIM_FLAG_NEW`)
  PoseToObj no resta la raíz anterior, así que lo recorrido se queda. `BtlObjAnim_Play` no toca el nodo 0 y
  `BtlObjAnim_SamplePose` no lo funde. La raíz va con las flags de la tabla (`BtlAnim_ApplyTableFlags`: 0x40000000 a
  cero, 0x80000000 rebasada, 2 sin x). Con eso los golpes del combo, el agarre (0x94, 0.69) y los demás avanzan lo que
  marca su animación (0x37 0.62, 0x3B 1.69, 0x4C 2.0...). La arremetida aproximada del agarre solo queda sin movimiento
  de raíz (sin la tabla o en el simulador).
- Aproximaciones: solo x / z (la altura de la raíz sigue en el dibujo), solo el rumbo (sin rot.x / rot.z), solo el
  jugador (el rival, para el área de combate), y la separación con el rival es la del port (0.9; el juego usa
  `BtlMove_PushOut`, btl_char_move.c, con los radios y lo que se movió cada uno).
- Probado: compilado sin avisos; simulador (sin animaciones, así que sin raíz) igual que antes en los seis personajes.
  En PPSSPP arranca, el combo, el remate y el golpe cargado conectan (290, 570, 920); la comparación con el EBOOT del
  `_14` sin el cambio no se pudo hacer (PPSSPP se cerró), así que el aspecto en pantalla está por confirmar.

## RemakePSPAlpha_14 (01-12-2026, escrito por Claude; área: rival y combate)

Base: el `_13 + cámara` del amigo (registros de ataque y flags de animación exportados; **hay que volver a extraer**
con el `BT3Extractor.exe` nuevo: 62 archivos).

- **Reacciones según los flags de animación** (`comun_animflags.bin`, `anim::flags_anim`), en el orden del juego:
  - Golpes (`BtlHit_ApplyHit`): flag 0x1000 del estado del rival -> columna D (lanzado 0xDA / 0xDB), 0x2000 -> E
    (rebote 0xDC / 0xDD), 0x4000 o la acción 0xDF -> C (empujado, sale volando), 0xAE / 0xAF o 0x200 -> G
    (tambaleo largo, levantándose), armadura (−armorIgnore +0x2C > 0 con el flag 4 del ataque) -> 2, 0x800 -> B
    (cayendo / en el suelo: 14 = derribo 0xDA en los datos), 0x100 de frente -> F (de espaldas A), si no A. B / D /
    E / F valen A cuando son 0 (`BtlAtk_GetReactionB..F`). Sin el +20 % de espalda contra un estado 0x800.
  - Ki blasts (`BtlColl_HitByBlast`): 0x4000 / 0xDF -> +0x26, 0x800 -> +0x25 (14 en los datos), 0x200 -> +0x27,
    0x100 con el flag 0x10 del disparo -> sin reacción, si no +0x24.
  - Técnicas (`BtlColl_HitByRush`): contra un estado 0x800, las columnas S800 (+0x147 / +0x14A).
  - Sin la tabla quedan las aproximaciones por acción de antes (0xDF -> C, 0xAE / 0xAF -> G).
- **El rival derribado se puede golpear**: ninguna acción de daño, caída, tumbado o levantarse pone el flag 0x42 (el que
  mira `BtlHit_IsVoid`); solo la víctima de una secuencia queda fuera. Antes el port lo hacía intocable en el suelo y la
  columna B nunca salía.
- **Los rayos que agarran hacen la secuencia** (nota del amigo; `BtlSuper_IsThrow`, `BtlColl_StartThrow`,
  `BtlAct_SuperBeamHandler` fase 2): una técnica con reacción 0x22 en alguna de sus cuatro columnas (+0x141..+0x14A), al
  alcanzar al rival sin que la guardia la pare (de frente y sin el bit 1 de sus flags), no da el golpe: el disparo
  desaparece (flag 0x72) y en la siguiente actualización la técnica pasa a la secuencia (`cls + 0x12B`), con la
  víctima +0x1C.., su aterrizaje y la animación de cámara de la ranura que ya tenía la parte del amigo. En los datos:
  las Ultimate de Goku (Early) (1 paso) y de Gohan SSJ2 (2 pasos), aterrizaje 4 (sale volando). El rayo paga su ki
  entero al empezar: la otra mitad de la secuencia solo se paga viniendo de un rush
  (`BtlAct_SuperRushSequenceHandler`: `BtlMember_SpendKi(coste / 2)` con la acción anterior 0x11B..0x123).
- Simulador: casos de rayos que agarran en `reacciones` y un modo nuevo `ultimate` (la Ultimate del personaje con sus
  datos: `sim <carpeta con assets/> <pers> ultimate`).
- Probado: compilado sin avisos; simulador `reacciones` (41 grupos) y prueba al azar de 200000 cuadros sin problemas;
  con los datos reales (leídos en local y borrados): combo de Goku (Mid) 290 / 290 / 290 / 410 / 570, Ultimate de
  Goku (Early) -> secuencia de 1 paso (víctima 0x165) y sale volando, Gohan SSJ2 -> 2 pasos, Goku (Mid) sin cambios
  (empujado, derribado), ki gastado una sola vez.

## RemakePSPAlpha_10 (01-12-2026, escrito por Claude; área: rival y combate)

Base: el `_09` con la cámara del amigo encima (`_09 + cámara`, unido sin conflictos).

- **Repelido por la guardia** (acción 0xCA del jugador, flag 0x6F -> `BtlAct_CheckForced`, `BtlAct_HitStaggerHandler`):
  animación 0xDF sin fundido, quieto, y al acabar neutral (en el suelo o en vuelo). Sale cuando la guardia del rival
  da los resultados 6 / 7 del registro de ataque y cuando un rush de técnica choca contra ella.
- **Rush de técnica contra la guardia** (`BtlHit_CheckRush`): con el rival en guardia y de frente, y la técnica sin el
  bit 1 de sus flags (BtlSuperData +0x0C, ya en `c<pers>_param.bin`: se lee en `Tec.flags`), el rush no conecta: el
  jugador queda repelido (0xCA) y el rival con la guardia aplastada (0xC9, tambaleo 0xB8). Las técnicas con el bit 1
  (imparables) siguen conectando. Falta: el ki que pierde el rival (−20000; el rival aún no tiene ki).
- Simulador: la prueba al azar pone y quita la guardia del rival y usa resultados de guardia al azar; casos nuevos en
  el modo `reacciones` (resultado 2 -> repelido; rush contra la guardia con y sin el bit 1).

## RemakePSPAlpha_11 (01-12-2026, escrito por Claude; área: rival y combate)

Base: el `_10` con la cámara del amigo encima (`_10 + cámara`, unido sin conflictos; en la unión, el repelido 0xCA
se añade a las acciones que fijan el lado de la cámara, porque toda acción de daño levanta el flag 0xD5).

- **K.O. del rival** (`BtlChar_IsDead`): sin vida no está libre (`BtlChar_IsFree`), así que ni se defiende
  (`BtlHit_CheckGuard` / `BtlHit_CheckRush`) ni se levanta (`BtlAct_LieDownHandler` solo pide 0xE1 a un luchador
  libre); si se queda de pie o en guardia sin vida, cae. El juego cierra entonces el asalto
  (`BtlActB_TickMemberChange` -> 0xF6, sin portar); en el test aparece "K.O." y el rival vuelve con la vida llena a los
  5 s. Ya no se rellena la vida al volver a neutral.
- **Tumbado como el juego** (`BtlAct_LieDownHandler`): la animación va en bucle y se elige en cada actualización con
  `BtlActB_PickDownAnim` (0xD2 deslizando a más de 300 km/h, luego 0xD5); 0xD2 frena 500 km/h ÷ 30 por actualización,
  0xD5 100 km/h; se levanta pasadas 90 actualizaciones. Antes se congelaba la primera animación en su último cuadro.
- **Borde del escenario** (`BtlMove_DeflectAtStageLimit`, en el retroceso 0xD4 y al salir volando 0xD5 / 0xD6 /
  0xDF): en el límite el rumbo pasa a la tangente del círculo en el sentido del movimiento y el rival desliza por el
  borde en vez de quedarse empujando contra él.
- HUD: la línea de memoria cuenta los búferes de movimientos y la caché.

### Pendiente (rival / combate)

- Al salir volando contra el borde, el paso a 0xE8 / 0xE7 cuando el movimiento apunta hacia fuera (el orden de la
  prueba del flag 0x14 respecto al movimiento no está claro).
- El ki del rival y el estado sin ki 0xBE: la regeneración depende de los flags de animación (0x10000), sin exportar.
- Lo de la lista del `_09`: lanzamiento del agarre, registros de ataque, flags de animación.

## RemakePSPAlpha_13 (01-12-2026, escrito por Claude; área: rival y combate)

Base: el `_12`.

- **Ki blasts con su registro** (`BtlColl_HitByBlast` / `BtlColl_GuardBlast`, BtlKiBlastData del tipo 0, ya en
  `c<pers>_param.bin` +0x100): reacción +0x24 (3, tambaleo, en los tres Goku), +0x26 en la acción 0xDF y +0x27 en
  0xAE / 0xAF (2, sin reacción, en los datos), empuje +0x1C (200 km/h) en la dirección del disparo, sin girar al
  rival; contra la guardia (de frente y sin el flag 1): retroceso, daño a la guardia +0x08 (40 / 50) y empuje +0x20.
  Antes un ki blast solo hacía tambalear (o derribaba con 1000 de daño o más) y la guardia no recibía daño.
- Los eventos de golpe quedan separados: `Impacto` (ki blast, con la dirección del disparo), `ImpactoTec` (técnicas) y
  `Secuencia` (inicio de la secuencia de un rush).
- Pendiente: los ki blasts cargados (tipos 1..3: reacciones 4, 7 y 15 en los datos) no están portados; la variante
  contra el flag de animación 0x800 (+0x25) espera a los flags de animación.

## RemakePSPAlpha_12 (01-12-2026, escrito por Claude; área: rival y combate)

Base: el `_11` con la cámara del amigo encima (`_11 + cámara`, unido sin conflictos).

- **Golpes de técnica con la tabla de la técnica** (`BtlColl_HitByRush` / `BtlColl_GuardRush`, datos que ya están en
  `c<pers>_param.bin`): rayos, disparos y el dash que golpea al pasar ya no usan el impacto genérico. El port da un
  golpe por técnica con el daño total, así que cuenta como el golpe fuerte (el del flag 0x10): reacción +0x144
  (+0x141 si no es positiva) y empuje +0x16C en la dirección del disparo; el rival se gira hacia el golpe. En los datos
  de los tres Goku: 3 (tambaleo) por golpe y 15 (empujado 0xCF) en el fuerte, empuje 80 (800 km/h): un Kamehameha ya
  lo aparta en vez de solo tambalearlo. Contra la guardia (de frente y técnica sin el bit 1): +0x150 0 / 1 ->
  retroceso / rotura, daño a la guardia +0x190.
- **Fin de la secuencia de un rush** (`BtlAct_GetLandingAction` con +0x14D): la víctima acaba en la acción de la
  técnica en vez de tumbarse siempre. En los datos: un Meteor Smash termina en empujado (0xCF) y los otros dos en
  "sale volando" (0xD5). Con el flag 0x400 de la técnica vuelve a neutral la mitad de las veces.
- Las reacciones del rival se separan en las reglas de `BtlAct_QueueReaction` y la tabla de acciones (las acciones
  pedidas directamente, como el aterrizaje, no pasan por las reglas).
- Simulador: casos de rayo (reacciones de la tabla y guardia) y de fin de secuencia.

### Pendiente (rival / combate)

- Golpes múltiples de las técnicas (shots × hitsB × hitsC con el daño repartido y las curvas de stats), variantes del
  flag de animación 0x800, giro con throwAngleA / B al acabar la secuencia (el rival no se inclina), reacciones de
  agarre 0x1D / 0x1E / 0x22 (Ultimate de Goku (Mid)), acción 0xEB de una víctima muerta.

## RemakePSPAlpha_13 + cámara: registros de ataque y flags de animación exportados (01-12-2026, escrito por Claude)

Sobre el `_13` tal cual (historial del bundle; la misma exportación que el amigo hizo primero sobre el `_12`).

- **Registros de ataque aplicados** (el punto 1 de `ESTADO.md`): el parche de `Scripts/propuestas/` aplicado tal cual
  (`export_psp_params.py` y `BT3Extractor.cs` por igual: miembro 0x12 detrás del 0x18, 0xA3 × 0x30 = 7824 bytes, el
  `BTL_ATK_COUNT` de `include/battle/btl_tech_a.h`; el miembro mide 8512 con el relleno). `c<pers>_param.bin` pasa a
  10256 bytes; los 2432 primeros no cambian. Python y C# idénticos byte a byte en los 6 personajes, `BT3Extractor.exe`
  recompilado y `huellas.txt` regenerado con el disco de referencia: solo cambian las 6 líneas de `c*_param.bin`,
  **61 archivos, 0 distintos**. **Hay que volver a extraer.** Con ellos el port usa lo que ya estaba escrito para los
  registros: velocidades de salida de los golpes, reacciones, daño, empujes, sacudidas y guardia del rival.
- **Flags de animación exportados** (punto 3 de `ESTADO.md`): nuevo `comun_animflags.bin` (común 2, palabra 3: las
  0x19E palabras que lee `BtlAnim_GetFlags`; `export_psp_animflags.py` y BT3Extractor.cs por igual, idénticos byte a
  byte), `huellas.txt` con su línea: **62 archivos** OK. En el port: `anim::cargar_flags_anim` al arrancar y
  `anim::flags_anim(id)` (0 sin el archivo) para quien los use: las reacciones B / D / E / F del rival y el trato de la
  raíz de cada animación (0x80000000 rebasar, 0x40000000 quitar la raíz, 2 quitar la x). Todavía no los usa nada.
- Probado: compilado sin avisos; simulador con los parámetros nuevos: prueba al azar de 200000 cuadros sin problemas
  en los seis personajes, modo `reacciones` en Goku (Early) y Goku (Mid); el combo da el daño de cada registro
  (290, 290, 410, 570... con Goku (Mid)).
- Nota para el área de combate (también en la sección del `_11 + cámara`): los rayos que agarran (reacción 0x22) hacen
  la secuencia en el juego; la cámara ya está lista.

## RemakePSPAlpha_11 + cámara (01-12-2026, escrito por Claude; área: cámara y transformaciones)

Sobre el `_11` tal cual (historial del bundle). Solo cámara: `camara_juego.rs`, el `Entorno` de la cámara y dos
llamadas a la cámara en la habilidad de `batalla.rs`.

- **Ritmo del dash**: el flag 0xD0 (ritmo 0.25) lo levanta solo la entrada del dash (`BtlAct_DashMoveHandler`, fase 0)
  y el primer cuadro del arranque del dash de un rush; el port lo ponía durante todo el dash (cámara más rígida).
- **Stick de la cámara libre en andar cerca**: `BtlAct_CloseMoveHandler` no levanta 0xC9; ya no gira la cámara.
- Corrección de una nota anterior: el "empuje hacia atrás" de la transformación (`BtlActChange_PushBack`) no mueve
  al luchador: `BtlObj_AddPush` (bobj_b_b.c) empuja las cadenas de movimiento secundario (pelo y ropa al viento),
  que el port aún no tiene. No falta nada de posición ni de cámara en la transformación.
- **Habilidades cinemáticas** (atributo 0x40000, p. ej. Wild Sense de Goku (Early)): ahora piden su corte, el 5 de
  la tabla común (`BtlAct_SkillBasic`: `ChrCam_RequestCut(chr, 1, 5)`), que se sostiene hasta que acaba la acción.
- **Salto de cámara (0xCD) en la cámara fija**: `ChrCam_UpdateLockOnYaw` gira el yaw entero hacia el rival en vez
  de un cuarto.
- Probado: compilado sin avisos; simulador (prueba al azar sin problemas); L + O de Goku (Early) con los datos
  reales: corte común 5 con el tiempo parado mientras dura la habilidad y fin al volver a neutral.
- **Para el área de combate** (no tocado aquí para no editar las mismas líneas): los rayos que agarran también
  hacen la secuencia. Las Ultimate de Goku (Early) (ranura 4, tipo 7, 1 paso) y de Gohan SSJ2 (ranura 4, tipo 7,
  2 pasos) tienen reacción 0x22 en las cuatro reacciones (`BtlSuper_IsThrow`, BtlSuperData +0x141..+0x14A). En el
  juego, al alcanzar al rival, el rayo conecta como un rush (flag 0x72) y `BtlAct_SuperBeamHandler` pide la
  secuencia (fase 2: `BtlAct_Request(chr, cls + 0x12B)`), con la víctima +0x1C.. y la animación de cámara de la
  ranura (`EftShotTech_StartCam`, eft_k.c, mismo paquete que la de los rush). En el port el rayo solo da el aviso
  de impacto. La cámara ya está lista: si la técnica entra en `Fase::Secuencia`, `tiempo_camara_rush` y
  `demo_tecnica` reproducen su animación (las dos tienen una en `c0_camtec.bin` / `c16_camtec.bin`: 270 y 370
  fotogramas).

## RemakePSPAlpha_10 + cámara (01-12-2026, escrito por Claude; área: cámara y transformaciones)

Sobre el `_10` tal cual (historial del bundle). Solo `camara_juego.rs` y el `Entorno` de la cámara en `batalla.rs`
(con dos funciones pequeñas que dicen a la cámara qué flags del juego levanta la acción en curso).

- **Cámara fija (lock-on) revisada contra `ChrCam_CalcLockOn` / `ChrCam_UpdateLockOnYaw` / `ChrCam_GetRate`**; el
  port tenía cuatro diferencias:
  - la altura relativa del rival se medía del centro del rival a los **pies** del jugador (el juego: de centro a
    centro, `BtlOpp_GetHalfHeightDiff`): con los dos en el suelo la cámara creía al rival más alto, miraba hacia arriba
    y se acercaba. Ahora, a la misma altura, el pitch es el del preset (−0.069 rad con Goku);
  - la dirección de la mirada usaba `turn − turn2` en vez de `yawOfs` (rot.y = yaw − yawOfs): unos 0.15 rad de más
    hacia el rival;
  - al pitch le faltaba el factor `base × (1 − b)` (el pitch del preset se pierde cuando el rival está más alto);
  - el ritmo de suavizado (`ChrCam_CalcRate`) medía la mirada fija de 10 unidades y daba siempre ~0.8; el juego mide
    del ojo al punto que sigue (el luchador a 0.7 de su altura; en los cortes, el centro de la esfera del cuerpo,
    aquí el centro del cuerpo): ~0.4 en la cámara fija normal, más suave;
  - el lado de la cámara se arrastraba el doble de lo que giraba el yaw (`cam->side += yawStep`) y no se fijaba con
    el flag 0xD5: ahora se queda en su límite durante golpes del combo, golpes cargados, remates, patada del dash,
    golpe en picado, agarre, guardia, ki blasts, paso adelante, rayos y la secuencia de los rush.
- **Cámara libre** (`ChrCam_UpdateFreeYaw`): el stick giraba la cámara hacia el lado contrario al del juego (en el
  juego gira hacia donde el stick lleva al luchador; en el mundo del port los ángulos van al revés).
- **Cámara fija del remate 0x66** (`ChrCam_CalcFixed`, flag 0xDC: golpe 0x19B estando cerca): más cerca y de lado
  (35 unidades, girada ±0.4 pi según el lado, mirada corregida hacia el rival), sin `ChrCam_KeepBehindHead`.
- Probado: compilado sin avisos; simulador (prueba al azar sin problemas); con los dos luchadores en el suelo la
  cámara fija mira con el pitch del preset.

## RemakePSPAlpha_09 + cámara (01-12-2026, escrito por Claude; área: cámara y transformaciones)

Sobre el `_09` tal cual (historial del bundle). Solo cámara: `camara_juego.rs` y una línea de cámara en cada fase de
técnica de `batalla.rs`; nada de combate ni del rival.

- **Cortes de las técnicas de rayo y de la Ultimate como el juego**: el corte de la técnica (HOLD) ya no se suelta a
  los 1,2 s. Lo termina el primer cuadro de la animación de disparo (`ChrCam_EndCut` en `BtlAnim_IsNew` de +2, en
  `BtlAct_SuperBeamHandler` y en los demás manejadores de rayo). La Ultimate: corte 3 durante la pose (acción 0x105,
  `BtlAct_UltimateStartHandler`) y, al pasar a la técnica, el cambio de acción lo termina y la técnica pide el corte 2
  (`BtlSuper_RequestCut`); también acaba al disparar. Las técnicas de rush ya lo terminaban al arrancar el dash.
- **Temblor al disparar** (`BtlSuper_ShakeOnEvent`): con el flagsA 0x4000000 de la técnica, (10, 0.2) cuatro
  fotogramas antes del evento de disparo 0x400; con 0x8000000, (3, 0.1) en cada actualización del bucle de disparo.
  flagsA se lee de `c<pers>_param.bin` +0x600 (`camara_juego::flags_a_tecnica`).
- **`ChrCam_KeepBehindHead`** en las cámaras que siguen al luchador (lock-on y libre): el ojo se queda al menos
  altura × 0.15 × (cos(pitch) + 1) + 10 unidades del juego por detrás de la cabeza (nodo 0x30) en la dirección de la
  mirada; si no, se empuja hacia atrás (la mirada conserva su dirección).
- `BT3Extractor.exe` recompilado desde el `.cs` unido del `_09`: **61 archivos, 0 distintos** de `huellas.txt` con el
  disco de referencia (sin cambiar el exportador).
- Probado: compilado sin avisos; simulador (prueba al azar de 200000 cuadros sin problemas); en el `_07` de pruebas,
  rayo y Ultimate de Goku (Mid) con los datos reales: corte durante el arranque y la carga, fin al disparar.

## RemakePSPAlpha_09 (01-12-2026, escrito por Claude; área: rival y combate)

Base: el `_08` con la cámara del amigo encima (`_07_camara` y `_07_camara_v2`, que él hizo sobre el `_07`; unidos sin
perder lo del `_06_errores02`: ver las dos entradas de cámara de abajo y los mensajes de los commits).

- **Más reacciones del rival** (todas de la descompilación, `rival.rs`): lanzado hacia arriba 0xCE (reacción 10,
  `BtlAct_LaunchedHandler`: sube a (fuerza × 0.3 + 0.7) × 1200 km/h con la gravedad del juego, 0xDA / 0xDB, se aleja
  a 1000 km/h y cae en 0xDC), contra el suelo 0xCD (11, `BtlAct_GroundBounceHandler`: 0xDC -> 0xDD al ritmo de
  machacar, desliza a 50 km/h), aturdido largo 0xCB / 0xCC (12 / 39, 13, `BtlAct_ActionCBtoCC`: 0xAE, ritmo de
  machacar `BtlActB_UpdateMashRate`; 0xCC se echa hacia atrás y se endereza), derribos 0xDA..0xDD (14, 31..33,
  `BtlAct_DownHandler`), empujado en el sitio 0xD1 (38) y sale volando 0xDF (40: 32 actualizaciones a 2000 km/h).
  0xCF..0xD1 aceleran a 100 km/h y acaban en 0xDB o cayendo; la caída 0xD9 termina en 0xDC; regla de "sin vida".
- **Resolución del golpe** (`BtlHit_ApplyHit`) con los registros: reacción según el estado del rival (G contra
  0xAE / 0xAF, C en 0xDF), 1 = sin efecto, 0 / 2 = daño sin reacción, empuje del registro hacia donde mira el atacante
  (salvo los lanzamientos), +20 % por la espalda, sacudida de la cámara del jugador con el flag 0x800. El agarre pasa
  directamente a la reacción que lo sigue (+0x20) hasta portar el lanzamiento.
- **Guardia del rival** como muñeco de entrenamiento: nueva opción del menú de test "Oponente en guardia".
  `BtlHit_CheckGuard` / `BtlHit_ApplyGuard`: nunca por la espalda, resultado del registro contra la guardia de la
  animación (0xEF -> A, 0xF5 -> el mejor), retroceso 0xF0 / rotura 0xF5, guardia aplastada 0xC9 (resultado 1), empuje
  y daño a la guardia, sacudida B. Sin registros: guardia normal sin daño.
- **Rendimiento**: caché de 16 movimientos descomprimidos (los picos de ~20 ms en Meteor Smash coincidían con dos BPE
  en el mismo cuadro, atacante y víctima) y "Desc" en la línea de rendimiento: el peor tiempo de abrir movimientos del
  último segundo.
- **Registros de ataque**: el parche de `Scripts/propuestas/` rehecho para los exportadores actuales (miembro 0x12
  detrás del 0x18; archivo de 10256 bytes). Ver `PROPUESTA_REGISTROS_ATAQUE.md`.
- Simulador: modo `reacciones` (cada cadena de reacciones y la guardia con registros inventados); la prueba al azar
  recorre reacciones al azar y comprueba también al rival.

### Pendiente (rival / combate)

- Lanzamiento del agarre (0xB7 / 0xB8 unidos por el nodo 0x34 del que agarra y el `holdNode` del agarrado, sin
  exportar), repelido del jugador 0xCA, guardia contra las técnicas de rush (`BtlHit_CheckRush`), paredes y suelo al
  salir volando, K.O., flags de animación para las reacciones B / D / E / F.
- `BT3Extractor.exe` sin recompilar: el `.cs` unido exporta habilidades, `comun_cortes.bin` y `c*_camtec.bin`, pero el
  `.exe` de este paquete es el anterior (solo habilidades). Hay que recompilarlo con `compilar.bat`.
- Probado con el simulador y compilado sin avisos; sin capturas de PPSSPP en esta sesión.

## RemakePSPAlpha_07 + cámara y transformaciones (01-12-2026, escrito por Claude; área: cámara y transformaciones) — unido sobre el _08

Trabajo repartido por áreas: este cambio solo toca la cámara (`Logic/src/camara/camara_juego.rs`), las funciones de
la transformación de `batalla.rs` (`empezar_transformacion`, `ejecutar_transformacion`, `reloj_parado`), las llamadas a
la cámara de las técnicas de rush (`terminar_corte` / `saltar`, una línea cada una), el `Entorno` de la cámara, la carga
de la tabla común en `main.rs` y el exportador de esa tabla. Combate y rival quedan para el otro desarrollador.

- **Cortes de cámara como el juego** (`ChrCam_SetCut` / `ChrCam_CalcCut` / `ChrCam_EndCut` / `ChrCam_GetRate`): HOLD
  (el corte sigue con su último encuadre hasta que la acción lo termina), SNAP / SNAP_RUN / SNAP_END (sin interpolar;
  con SNAP_END también el cuadro siguiente, flag 0xCE), RATE / RATE_RUN / RATE_END (ritmo 0.2), nodos leídos una vez
  al empezar o en cada cuadro (*_TRACK), yaw tomado al empezar, y ritmo 1 sin balanceo con el reloj parado
  (`BtlChars_IsTimeStopped`). `CamaraJuego::terminar_corte` = `ChrCam_EndCut`; `CamaraJuego::saltar` = flag 0xCD.
- **Transformación**: el reloj se para de la 2.ª actualización de 0xEC / 0xED al primer cuadro del cierre (la cámara va
  a la pose del corte sin interpolar); los cortes 4 y 6 de Goku (HOLD + SNAP + SNAP_END) ya no acaban por tiempo en
  mitad del cierre: los termina el cambio de acción y la cámara vuelve sin interpolar. Temblor del cierre de 0xEC
  (`ChrCam_AddShake(chr, 5.0, 0.4)` en la actualización siguiente a la animación nueva). **Volver a la forma base**
  (0xED) tiene ahora su corte: el 0 de la tabla común (antes la cámara se quedaba como estaba).
- **Temblor de cámara** (`CamShake_Add` / `CamShake_Calc` / `CamShake_Tick`, btl_cam.c): cuatro peticiones, manda la
  más fuerte, amplitud tiempo × 0.05 × fuerza (como mucho 0.1), desplazamiento del ojo antes de suavizar y giro
  después. `CamaraJuego::temblor(fuerza, segundos)` queda para las acciones de combate que lo piden
  (`BtlSuper_ShakeOnEvent`, golpes con sacudida en su registro de ataque, etc.).
- **Tabla común de cortes** (`gBtlChars->cutDefs`: común 2, palabra 5; `ChrCam_RequestCut(chr, 1, n)`): nuevo archivo
  `assets/comun_cortes.bin` (40 cortes de 0x24 bytes, 1440 bytes), exportado por `Scripts/extraccion/export_psp_comun.py`
  y por BT3Extractor.cs por igual (idénticos byte a byte); `huellas.txt` regenerado con el disco de referencia: solo
  se añade su línea, **55 archivos** OK. `camara_juego::corte_comun(n)` para las acciones que piden cortes comunes
  (habilidades cinemáticas = 5, agarres 0x11 / 0x12 / 0x18..0x1B, choques 0x21 / 0x22...). Sin el archivo nuevo todo
  sigue igual salvo el corte de 0xED. **Hay que volver a extraer** para tenerlo.
- Técnicas de rush: el corte de la técnica (HOLD + SNAP_END) acaba al arrancar el dash (+2, `ChrCam_EndCut` en
  `BtlAct_SuperRushDashHandler`) en vez de a los 1.2 s; cada paso de la secuencia salta la cámara (`BtlChar_Place`,
  flag 0xCD) y al salir también (fase 3).
- **Cámara propia de las secuencias de rush (Meteor Smash...)**: ya no es la aproximación que seguía al pecho. En el
  juego, cuando el rush conecta, el efecto de la técnica (`EftRushShot_StartCam`, eft_k.c) pone en la cámara de
  demostración (`EftCam_Start` / `EftCam_Update`, eft_a.c; `DemoCam_Update`, btl_demo_cam.c) una animación de
  cámara "CMAn" del personaje: entrada 8 del paquete del personaje (archivo 0x590 + pers × 10 + 9, entrada 6, que
  `BtlObj_BindTables` enlaza en el objeto + 0x58), subentradas 1..3 = ranuras 2..4. El tiempo es el de la secuencia
  (`BtlCharApi_GetChargedUnkC78`: fotograma actual + cada paso anterior, su último fotograma + 1); la de Meteor
  Smash (Goku (Early), ranura 3) dura 386 = la secuencia entera. La pose es relativa al objeto del atacante
  (posición sin la raíz de la animación, mira a -Z): base × T(pos) × Rz × Ry × Rx, con giro (rot.z) incluido. Pasada
  su longitud vuelve la cámara del luchador. Nuevo archivo `c<pers>_camtec.bin` (`export_psp_camtec.py` y
  BT3Extractor.cs por igual, idénticos byte a byte), `huellas.txt` regenerado: **61 archivos** OK. Sin el archivo,
  la secuencia usa la cámara de antes. La colocación por escenario de cada paso (`place[]`) sigue sin exportar, así
  que la animación se ancla donde el port coloca al atacante en cada paso.

### Pendiente (cámara / transformación)

- Empuje hacia atrás de la transformación (`BtlActChange_PushBack` -> `BtlAct_PushAngle(rumbo + 180°, 0.4, 3.0)`):
  **corregido en el `_10 + cámara`**: `BtlObj_AddPush` (bobj_b_b.c) empuja las cadenas de movimiento secundario
  (pelo, ropa), no la posición; el port no tiene movimiento secundario.
- Cortes con el rival (OPP / MID: 7 / 8 de los lanzamientos, 9 del final de rush): falta la tabla de nodos del rival en
  `anim.rs` (el rival no la guarda) y las acciones que los piden son de combate.
- Colocación de la secuencia por escenario (`place[]`): sin exportar. Colisión de la cámara de demostración con el
  escenario (`BtlCam_TraceStage`): el test no tiene escenarios. Las animaciones de cámara de los miembros 0x13..0x15
  del modelo (`DemoCam_PlayCharAnim0..2`, fusiones) no hacen falta todavía.
- Probado con el simulador y compilado sin avisos; sin capturas de PPSSPP en esta sesión.

## RemakePSPAlpha_08 (01-12-2026, escrito por Claude): unión con el _06_errores02 del amigo de mofazz

Base: el `_06_errores02` del amigo (cámara de cortes del juego, fundidos de 0 s, cola del combo, raíz de las
secuencias de rush con colocación por paso, umbral de "cerca" del ELF, habilidades con datos, exportador con las
habilidades y huellas regeneradas). Encima, lo que Claude hizo en paralelo (rama `mio`) y no estaba en esa base:

- **Rival espejo con reacciones** (`Logic/src/combate/rival.rs`): el muñeco pasa a ser el mismo personaje con sus
  reacciones del juego (tambaleos 0xC0..0xCA, empujado 0xCF / 0xD0, sale volando 0xD5 / 0xD6 + caída 0xD9,
  retroceso 0xD4, tumbado 0xD8, levantarse 0xE1, regla de la segunda vez), daño / empuje / reacción del registro de
  ataque si está exportado, vida y contador de golpes. En la secuencia de un rush hace la cadena de la víctima en la
  posición donde la coloca la batalla. Búfer de animación 2 y `secundario` en `anim::huesos` / `modelo::dibujar`.
- `Batalla`: `Evento::Golpe(Golpe)` con registro, fuerza y rumbo; `rival_golpeable`; `victima()`; `en_secuencia()`;
  registros de ataque como `AtkRec` (lanzamiento, daño, empuje, reacción) en la posición del exportador del amigo
  (+0x980).
- **Arreglo**: en la secuencia la altura de la raíz se sumaba dos veces (a `bat.pos` y otra vez en el dibujo, que
  conserva la traslación vertical del nodo 0). Ahora el dibujo resta la del cuadro.
- Dash en vuelo con objetivo fijado: cabeceo hacia la altura del rival (`BtlMove_TurnPitch` modo 2). Bono del dash
  (pose +0xAC) en el salto desde el dash y el golpe en picado.
- Las habilidades y la propuesta del exportador de Claude (_07) se descartan: las del amigo usan los datos reales.

## RemakePSPAlpha_06 (30-11-2026, escrito por Claude): lista de errores 02

Fuentes: la descompilación (`Source/repo`), la tabla de animaciones de común 2 (AFS archivo 2, palabra 3), el ELF
(`SLUS_216.78`, funciones sin descompilar) y los datos del disco.

- **Transformación sin interpolación de entrada / salida.** Había dos causas:
  - `anim::pedir_fundido(0.0)` daba el fundido por defecto de 0.15 s (0 se tomaba como "no pedido"). El juego pide
    0.0 en 0x177 / 0x178 / 0x179 (`BtlAnim_Play(…, 0.0)`: `if (blend > 0.0f)`), así que la pose de la forma vieja se
    mezclaba con la nueva. Ahora 0 es un cambio seco.
  - La cámara: los cortes 4 y 6 de Goku son HOLD + SNAP + SNAP_END (0xC5). En el port acababan por tiempo, la cámara
    volvía a la normal en mitad del cierre y además se interpolaba. Ahora `camara_juego.rs` sigue a `ChrCam_SetCut` /
    `ChrCam_CalcCut` / `ChrCam_EndCut` / `ChrCam_GetRate`: HOLD (el corte sigue hasta que la acción lo termina),
    SNAP / SNAP_RUN / SNAP_END (sin interpolar; con SNAP_END también el cuadro siguiente, flag 0xCE), RATE / RATE_RUN /
    RATE_END (ritmo 0.2), nodos leídos una vez al empezar o en cada cuadro (*_TRACK), yaw tomado al empezar y ritmo 1
    con el reloj parado (`BtlChars_IsTimeStopped`: de la 2.ª actualización de 0xEC / 0xED al primer cuadro del
    cierre). Al acabar la transformación el cambio de acción termina el corte (`BtlAct_Update` -> `ChrCam_EndCut`) y
    con SNAP_END la cámara vuelve sin interpolar.
- **Combo de □ que no siempre encadena.** Tras cada golpe el juego se queda en la acción 0x44, en la cola de reposo
  (0 / 0x26), mientras dura el fundido de 0.3 s de `BtlAnim_AdvanceThen(idle, 0.3)` (flag 0x34 =
  `BTL_ANIM_FLAG_BLENDING`), y ahí acepta el siguiente □ sin perder el paso del combo. El port salía a neutral en el
  primer cuadro y el □ siguiente volvía a empezar por el primer golpe. Ahora la cola dura 18 cuadros (0.3 s).
- **Técnicas de rush con secuencia (Meteor Smash).** Las animaciones de la secuencia (+0x17.., 0x13E..0x142) tienen el
  flag 0x40 en la tabla de animaciones: el juego no les quita la raíz y el personaje se mueve con ella
  (`BtlChar_PoseToObj` / `BtlChar_ObjToPose`) y acaba donde lo deja la última animación. Ahora:
  - la posición sigue a la raíz del nodo 0 (`anim::raiz`, `Batalla::aplicar_raiz`) y no vuelve a la del principio;
  - cada paso se coloca con salto de cámara (`BtlChar_Place`, flag 0xCD) y sin fundido (`BtlAnim_Request(+1, 0.0)`);
  - el corte de la técnica (HOLD + SNAP_END) acaba al arrancar el dash (+2, `ChrCam_EndCut`), como en el juego, y los
    arranques +0 -> +1 -> +2 -> +3 van sin fundido (`BtlAnim_AdvanceThen(…, 0.0)`);
  - al salir queda en vuelo donde terminó, con salto de cámara (fase 3: held 0xE, flag 0xCD);
  - el muñeco conserva la separación con el atacante (el juego coloca a los dos en cada paso).
  Aproximación: la colocación de cada paso es el punto donde conectó el rush; en el juego es el punto del escenario
  (`BtlStage_GetPlace`) más la tabla `place[]` del personaje por escenario y paso (`BtlSuper_GetStagePlacement`), que
  no se exporta (el test no tiene escenarios). La cámara sigue al pecho dibujado, como antes.
- **X solo daba un dash inmediato.** El umbral de "cerca" (flag 0x13) estaba inventado (3.0). Es el de
  `BtlChar_UpdateLockOn` (0x1DAD98, leído del ELF): distancia < `BtlChar_GetSpacing` = altura propia + la del rival +
  30 (+ 40 si ya estaba cerca): unos 6.7 del mundo con Goku y el muñeco (la distancia de inicio es 6.0). Cerca del
  rival X ya no hace dash (la condición 3 exige "no cerca"): con dirección da los pasos y sin dirección el paso adelante
  (`BtlInput_BuildCommands` pone DIR_UP cuando se pulsa X sin dirección; condición 28, si el personaje lo tiene). Lejos,
  X solo sigue siendo dash: la condición 3 es "X mantenido", sin dirección, también en el juego.
- **L + O / L + arriba + O: habilidades (Blast 1).** Acciones 0xFD..0x102 (`BtlAct_SkillBasic`, `BtlAct_SkillTeleport`,
  `BtlAct_SkillInstant`) con los datos del juego. Goku (Early), ranura 0 = habilidad 1 (Wild Sense, la postura de
  contraataque): animación 0x103, cinemática (el resto se para). Sin barras de Blast, estadísticas, vida ni el
  contraataque en sí (necesita un rival que ataque); el corte común (1, 5) no se exporta.
- **Exportador**: `c<pers>_param.bin` lleva ahora las habilidades (miembro 0x18, 256 bytes) en +0x880: 2432 bytes.
  Cambiados por igual `export_psp_params.py` y `BT3Extractor.cs` (los 6 archivos idénticos byte a byte), `huellas.txt`
  regenerado con el disco de referencia (solo cambian las 6 líneas de `c*_param.bin`; 54 OK). **Hay que volver a
  extraer** (BT3Extractor.exe): con los `c*_param.bin` antiguos L + O avisa de que faltan datos y lo demás sigue igual.
  Los registros de ataque de la propuesta pasan a ir detrás (+0x980; ver `PROPUESTA_REGISTROS_ATAQUE.md`).
- Simulador: escenarios 26..31 (combo con toques tardíos, X cerca / lejos, L + O, transformación, rush del archivo).

### Sin probar

- En PPSSPP solo se comprobó que el EBOOT arranca y va a 60 FPS: la entrada automática de teclas dejó de llegar a la
  ventana y no se pudieron hacer capturas en batalla. La lógica se probó con el simulador (con los parámetros reales
  de Goku (Early)) y con 200000 cuadros de entradas al azar.

## RemakePSPAlpha_05 (30-11-2026, escrito por Claude)

- **Transformación como en el juego** (acciones 0xEC / 0xED, `BtlAct_TransformA` / `BtlAct_TransformB`,
  btl_act_h_b.c). Antes SELECT cambiaba el modelo al instante. Ahora:
  - subir de forma (secuencia 0 en los parámetros +0xA0 de Goku y Gohan) = 0xEC: arranque 0x177 (corte propio 4),
    bucle 0x178 (corte 5 si no hay corte activo), cambio de modelo, cierre 0x179 con la forma nueva (corte 6);
  - volver a la base (secuencia 1) = 0xED: 0x18F, 0x190, cambio, 0x191 (su corte es de la tabla común, que no se
    exporta: la cámara se queda como estaba);
  - **tiempo parado** mientras dura (`BtlActChange_SetFlags`: hit-stop de nivel 2, flag 0x125): los ki blasts en
    vuelo se detienen, no corren el enfriamiento de técnicas ni la serie de ki blasts, no se aceptan entradas.
  - El juego espera en el bucle a que el modelo esté cargado; el port lo carga al momento, así que el bucle dura
    una vuelta (0x178: 40 fotogramas).
- `Scripts/extraccion/ver_transformaciones.py`: destinos, coste y secuencia de las transformaciones de cada forma.

## RemakePSPAlpha_04 (30-11-2026, escrito por Claude)

- **Cuelgue al volver a la forma base (en investigación)**: no se ha encontrado la causa exacta leyendo el código.
  Se añadió lo que puede colgar la PSP sin aviso y un registro para encontrarlo:
  - `registro.txt` junto al EBOOT: arranque, cada recarga (personaje, archivo, modelo / animaciones / parámetros),
    los eventos de transformación, cortes de cámara ignorados y cámaras no válidas. Se escribe línea a línea, así que
    queda en la tarjeta aunque la PSP se apague.
  - El modelo se valida antes de dibujarlo (tablas, texturas, paletas y vértices dentro del archivo, alineaciones,
    padres de los nodos): un desplazamiento malo hace que el GE lea memoria cualquiera, lo que en la consola puede
    apagarla. Un modelo no válido no se dibuja y queda en el registro.
  - Cortes de cámara con valores no finitos o absurdos se ignoran; una vista con NaN (ojo encima del punto mirado)
    se cambia por una de reserva detrás del personaje.
  - Al cambiar de archivo de animaciones el fotograma vuelve a 0 (era de la animación del archivo anterior).
  - Hueso con padre no calculado todavía: se toma como raíz en vez de leer una matriz sin calcular.
- **Golpe en picado** (0x59): □ mientras sube.

## RemakePSPAlpha_03 (30-11-2026, escrito por Claude)

- **Compilado**: el EBOOT se compiló con rustc 1.97.0 estable (`RUSTC_BOOTSTRAP=1`, rust-src de la etiqueta 1.97.0)
  y cargo-psp del fork de AndrewAltimit en e4cc06f. Sin errores ni avisos del código (solo el aviso habitual del
  enlazador sobre secciones `.pdr` descartadas). La versión fijada del proyecto sigue siendo nightly-2026-04-13.
- **Cámara en la secuencia de rush**: seguía los pies lógicos mientras las animaciones +0x17.. llevan el cuerpo lejos,
  y quedaba dentro del modelo. Ahora sigue al pecho dibujado (aproximación, ver `CONTROL_BATALLA.md`).
- **Registros de ataque**: si `c<pers>_param.bin` trae los registros (10000 bytes), las velocidades de lanzamiento del
  combo, golpes cargados y remates son las del juego (`BtlAtk_GetLaunchSpeed`, ids de `BtlAtk_GetId`). Con el archivo
  actual (2176 bytes) no cambia nada.
- **Propuesta (sin aplicar)**: `Scripts/propuestas/exportar_registros_ataque.patch` añade los registros al exportador
  de Python y a BT3Extractor.cs por igual; pasos en `PROPUESTA_REGISTROS_ATAQUE.md`.

## RemakePSPAlpha_02 (30-11-2026, escrito por Claude)

Control del personaje según la descompilación (detalle y fuentes en `CONTROL_BATALLA.md`; cada valor lleva su
función de origen en `Logic/src/combate/batalla.rs`).

### Corregido

- **Velocidad de animación**: las animaciones iban a la mitad. El juego avanza 2 fotogramas por actualización de
  30 Hz (`BtlMove_ResetAnimStep`), uno por cuadro de 60 Hz: `RITMO` y `RITMO_JUEGO` pasan de 0.5 a 1.0. Afecta a la
  batalla y al visor de animaciones (x1 = velocidad del juego).
- **Duraciones inventadas**: el arranque del dash (0xC) no dura 0.05 s (eso es del dash de desvanecimiento 0x35) y el
  ki blast (0x71 / 0x72) no dura 0.1 s (era el tiempo de fundido). Ahora van al paso normal.
- **Aceleración**: andar y andar cerca aceleran 100 km/h por actualización hasta su velocidad (antes, al instante);
  todas las acciones frenan y aceleran con `BtlMove_Advance`.
- **Dash**: sigue mientras haya dirección; solo frena con X suelto 6 actualizaciones y sin dirección. Rumbo con el
  giro del parámetro (+0x74) y bono de las medias vueltas.
- **Stick relativo a la cámara** también con objetivo fijado (como `BtlMove_TurnYaw` modo 0).
- **Carga de ki**: solo carga en el bucle 0x35, por actualización (max(+0x30 / 30, 200)); soltar L vuelve a neutral
  (0x36 era la animación de Max Power, no la de soltar).
- **Ki blast**: sale con el toque de △ al soltar (condición 89), como en el original.
- **Subir / bajar**: aceleración vertical del parámetro (+0x50 / +0x54), horizontal con el stick, aterrizaje 0x2D.
- **Subida / bajada rápida**: frenan en el arranque y la parada, velocidad tipo 9 solo en el bucle, gastan ki.

### Añadido

- Salto (↑ en el suelo; mantener = vuelo), pasos atrás / laterales (X + dirección cerca), paso adelante, agarre
  (doble toque de X cerca), paso de desvanecimiento (O + dirección en el combo), golpe cargado (□ mantenido, con la
  carga perfecta), remates (△ en el combo, ↑ / ↓ + △), patada del dash (□ en el dash), posturas de guardia.
- Dash dragón (L + X con dirección) y dash dirigido al rival (L + X sin dirección).
- Subida / bajada rápida también con doble toque de ↑ / ↓ (como R1 / R2 del original).
- Técnicas de rush con secuencia (p. ej. Meteor Smash): arranque, dash guiado hacia el rival y, si conecta, la
  cadena de animaciones del atacante (+0x17... con los pasos del registro).
- Aviso en pantalla cuando un golpe llega al muñeco (aproximado por distancia).
- `Scripts/simulador_batalla`: simulador en el PC de la lógica de batalla (pruebas guionizadas sin PSP).

### Quitado

- Órdenes al compañero (cruceta ← / →): venían de Tag Team; Budokai Tenkaichi 3 no tiene combates por parejas.

### Sin probar

- No se pudo compilar el EBOOT ni probar en PPSSPP en el entorno donde se hizo este cambio (sin el nightly de Rust
  ni rust-psp). La lógica se compiló y se simuló en el PC con `Scripts/simulador_batalla`.
