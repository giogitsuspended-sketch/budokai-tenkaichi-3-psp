# Fases 0 y 1: decisiones tomadas durante la construcción

Las tomó Claude mientras ejecutaba el plan, salvo las marcadas como del dueño. Van copiadas tal como se anotaron, en orden:
decisión, motivo y, cuando se anotó, qué cuesta si está equivocada. «T1» a «T10» son las tareas del plan.

## Decisiones del dueño

- Lista de opciones del menú principal a la izquierda, como en la PS2.
- Volumen de efectos y voces frente a la música: «se oyen bien».
- La pantalla en negro al saltar de programa dura alrededor de un segundo.

## Decisiones de Claude

- T1 añade `u32 reservado` al final de Traspaso y _Static_assert(sizeof == 27608) — mismo archivo en PC y PSP — si falla, solo cambia el formato antes de usarse.
- T4 copia ya heap.c, align.c, bpe.c y cabeceras a Logic/juego; T5 los reutiliza — evita dobles de prueba — coste nulo.
- la Sprite_Unpack de sprite.c se anula con MENU_PSP; vale la de archivos.c — una sola definición.
- git init, .gitignore, rama y gcc-multilib los hizo el controlador; T1 no los repite.
- identidad git local mofazz@users.noreply.github.com — no había ninguna configurada y evita exponer el correo personal — se cambia con git config.
- Task 1: la interfaz de traspaso.h usa stdint (uint8_t, uint32_t, int32_t, uint64_t), no u32/s32 — los tipos del juego chocan — sin coste; el formato no cambia.
- PPSSPP se usa desde una copia portátil en MenuPSP/BT3Assets/herramientas/ppsspp — no tocar la configuración ni la memstick del dueño — coste: espacio en disco.
- se aceptan argv[1]="salto" y registro_anterior.txt — ayudan a diagnosticar una sola pasada del dueño — sin coste.
- el umbral de 3000 ms se juzga con máximo, media y serie total, porque el reloj de la PSP puede resincronizarse en segundos enteros tras el salto — si el máximo pasa por <1 s pero la media no, se repite midiendo con vídeo.
- Task 2: los 6 Minor se arreglan ya, no se aplazan — la prueba del dueño es de una sola pasada y protegen su registro — coste: una ronda corta.
- Task 3: los datos convertidos se quedan en +0x60 (no +0x80); plan corregido — el 0x80 era 0x60 delante + 0x20 detrás — las hojas PNG lo confirman o lo desmienten.
- Task 3: se convierten también Dialog (s1/12, partes 1-4), MsgWin (s2/21, 1), IconWin (s2/22, 1) e iconos (arranque, 8), por rutas explícitas del Init — las usan estas pantallas.
- Task 3: subpaletas de fuente reunidas en datos + k*0x40, resto a cero — la PSP las carga como 4 paletas de 16.
- Task 3: el KeyError de medidas T4 (Minor) entra en la ronda 1 — una línea, y las pantallas futuras lo alcanzarán.
- Error_Archivo no vuelve (PSP: mensaje y salida; prueba: longjmp) — evita que el juego siga con datos nulos.
- se acepta Logic/psp/memoria.c (ganchos Port_* del heap) — hace falta y no cabe en archivos.c — sin coste.
- Task 4: entran en la ronda 1 dos Minor (globales.c con avisos activos; writeback de todo lo reservado) — la T5 amplía globales.c.
- menu_recorre_anillo comprueba una vuelta completa desde la fila 3 — así se comporta el original; el plan suponía otra cosa.
- se aceptan consola.{h,c} y programa.h; T8 parte de ellos en vez de crear lo mismo en sistema.c.
- Task 5: dos Minor pasan a la T6, que ya toca esa capa — dib.h debe decir que Dib_EmpezarCuadro restablece el recorte; Fade_DrawRect restablece el recorte antes de Dib_Velo.
- Task 6: conversión de vértices y recortes en recoloca.c (Rec_Vertices, Rec_Caja), no en dib_ge.c — así se prueba en PC; dib_anota apunta Rec_Actual(). Un recorte que cubre toda la pantalla original (>= 511x447) pasa a 480x272.
- Task 6: la guarda de Rec_Quitar/Rec_SalirClip por debajo de cero (Minor) pasa a la T7, que usa ese módulo en la PSP — escribe fuera de la tabla si alguien se equivoca.
- Task 7: vértices en coma flotante por la tubería 3D con proyección ortográfica, no en modo 2D — conserva fracciones de píxel en la consola real sin depender de cómo redondee el modo directo — coste: transformar unos cientos de vértices.
- el tiempo se acepta por la observación del dueño — margen de 3x — si molesta, se mide con sceKernelGetSystemTime o vídeo.
- prohibido sceRtc* para medir, esperar o sembrar azar; sceKernelGetSystemTimeWide. La caducidad de 60 s del traspaso (fase 0) no vale con reloj parado: T8 no la usa.
- libres ~23 MB en la PSP real aun con MEMSIZE=1: el heap del juego no puede ser de 32 MB (Global/T8). T8: 16 MB, comprobado, y registra lo libre. Coste si es poco: subirlo; título 1,7 MB y menú 2,7 MB.
- Task 7: los 5 Minor (estado de Dib_Iniciar y ritmo sin GE, limpieza sin probar, dirección de textura reutilizada, regla de vida en dib_ge.h, fopen ignorado) los hace la T8 — son del arranque en consola y menu-prueba irá a la PSP con ella.
- Task 8: los 5 Minor entran en la ronda 1 — falsean lo que mide la PSP del dueño.
- Task 9: cuatro Minor (Sonido_Anotar, Snd_LoadBankFile, tocar, aviso de despertar) y el aviso POWER_SWITCH entran en la ronda 1 — la próxima prueba del dueño los ejercita.
- Task 9: voz que no se puede reabrir da 0 y el menú espera un 5: la guía se queda en el saludo hasta mover el cursor; se acepta, no cuelga.
- Task 10: empieza bajando el GE (17,2 ms medidos) y se permite optimizar dib_ge.c, con comparación A/B automática en consola (medir.txt) — PPSSPP no mide el GE.
- Task 10: los pasos 4 y 6 (opinión y PSP del dueño) y el 7 (plan de la fase 2) los lleva el controlador.
- (Dueño) efectos y voces «se oyen bien» frente a la música. el factor 0,5 queda fijado.
- (Dueño) la lista de opciones (anillo) va a la IZQUIERDA, como en la PS2. Task 10: sustituye al «centro» del brief; se aplica en la ronda de correcciones junto a lo que diga la revisión.
- Task 10: se acepta la desviación de «1 por canal» (≤34 en bordes sueltos, un píxel estable de 115; hasta 2,5 % de canales en el peor cuadro del título) — no se ve — si DIB_COLUMNAS o DIB_RECORTAR no ganan nada en consola, se quitan.
- Task 10: los 7 Minor entran en la ronda 1 — afectan a la única pasada del dueño.
- columnas y recorte se quedan (ganan 5.850 y 2.790 us): desviación de bordes aceptada definitivamente. «Opaco sin mezclar» no gana nada: candidato a quitarse en la ola de correcciones final — menos código — sin coste medible.
- una sola ola con I1, I2, I4, I5, I6, M1-M4 y quitar «opaco sin mezclar»; I3 solo se anota como pendiente antes de la fase 3 — no hay combate al que saltar todavía — coste: trabajo de la fase 3.
- I6 — la lógica avanza un paso por cuadro mostrado (0 cuadros perdidos en consola) y la falta de un archivo cierra el programa en estas dos pantallas; la vuelta al menú principal se hace antes de la fase 3. Se anota en el diseño como decisión del controlador, a la vista del dueño.

## Detalles menores aplazados

La revisión final los dio por no urgentes. Los números de línea son los de cuando se anotaron.

- Task 1: limpiar_punteros comprueba "nada más cambia" con un margen (60*12); mejor memcmp con copia esperada (prueba_traspaso.c:136)
- Task 1: sin prueba de tam != sizeof ni de rename fallido (traspaso.c:79)
- Task 1: remove antes de rename deja ventana sin archivo; probar rename primero (traspaso.c:51)
- Task 1: la comprobación de inclusión types.h + traspaso.h no está guardada como prueba
- Task 2: registro_anterior.txt guarda un solo nivel (dos reaperturas pierden el registro)
- Task 2: edad negativa no sube el máximo; al leer registro.txt buscar "retrocedio"
- Task 3: test_paleta_fuente_real se compara con la propia función (test:809)
- Task 3: hojas() fuera del try, error sin mensaje en español (exportar_menu.py:579)
- Task 3: validación de ids duplicada (exportar_menu.py:433,463)
- Task 4: magias dañadas en todos los descriptores llegan a Bpe_Decode (archivos.c:55,144)
- Task 4: stdint.h sin uso (memoria.c:2)
- Task 4: Error_Archivo("bpe") no es un nombre de archivo (archivos.c:147) -> T8 redacta el mensaje
- Task 4: leer dos veces la misma sección sin prueba directa
- Task 5: cuatro sustitutos de faltantes.c no registran y la cabecera dice que todos (faltantes.c:2,46,133,142,161)
- Task 5: grupos de faltantes.c sin la fase que los quita
- Task 5: assert de glifo nulo tarde (prueba_dibujo.c:234)
- Task 6: comentario de prueba_recoloca.c:450 promete más de lo que comprueba
- Task 6: anclaje alrededor de Font_PutScissor sin prueba (col_c.c:388)
- Task 9: solo se recuerdan 8 archivos con fallo (sonido.c:23,46)
- Task 9: sin prueba automática de ADX a 24000 Hz (prueba_sonido.c:104)
- Task 9: exportación a medias si falta PZS3US2.AFS (exportar_menu.py:604)
- Task 9: saludo perdido por tarjeta muda >4 s deja a la guía sin pasar a la descripción
- Task 9: comentario separado de su estructura (sonido_psp.c:27)
