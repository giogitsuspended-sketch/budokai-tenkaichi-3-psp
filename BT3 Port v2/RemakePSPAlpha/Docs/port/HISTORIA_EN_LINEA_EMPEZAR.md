# Modo historia y juego en línea: por dónde empezar

Escrito por Claude el 25-12-2026 para el compañero que lleva estas dos partes. Lo de Z-Items y fusiones lo hago yo: lo que cada uno toca está
al final, para no pisarnos.

## 1. Modo historia (Dragon History)

> **27-12-2026**: las 48 peleas (guiones 0 a 47) ya funcionan en PPSSPP (28-12-2026), hechas por Claude a petición del usuario: ver `CAMBIOS.md`. Los puntos 1 a 4 de «Orden que propongo» tienen su base en
> `combate/historia.rs` y `combate/guia.rs`. Para la siguiente: exportarla (`export_psp_historia.py <afs> <afs2> <assets> <n>`, y su número en `generar_todo.sh`) y mirar qué le falta; una orden que
> no se conoce se salta y queda en `Historia::rara`. Hablad antes de seguir los dos por aquí.

### Qué hay ya

- **Los menús de la historia están enteros** (`MenuPSP`, el código del juego): sagas, episodios, el texto de entrada, la pantalla de resultado y los
  desbloqueos. Visto en PPSSPP: Dragon History → Saiyan Saga → «Common Enemy» llega hasta la pelea.
- **La pelea sale simulada** («PELEA SIMULADA»): `Combate_Buscar` (`MenuPSP/Logic/psp/combate.c`) solo deja pasar `BTL_MODE_VERSUS`, uno contra uno, mando
  contra CPU. Es lo primero que hay que abrir.
- **En el combate**: entradas con frase y boca (`charlas.rs`), relevo de miembro y panel de equipo (`equipo.rs`, `relevo.rs`, `hud_equipo.rs`), cámaras de
  corte (`camara_juego.rs`), caminos y sitios de cada escenario (`caminos.rs`, `lugar.rs`), choque forzado (`Batalla` + `H n mixto` en los guiones), límite de
  tiempo, menú de pausa y resultado.
- **Las recompensas**: el menú ya las lee de `progreso` +0x40..+0x7B y de `resultado` +0x44 (`MenuPSP/Docs/TRASPASO.md`); el combate las deja a cero.

### Qué falta

Las peleas de la historia las dirige un guion: el archivo `0x1FF + setup.script - 1` (`BTL_FILE_SCRIPT`), que ejecuta el motor GSC.

| Pieza | En la descompilación | En el port |
|---|---|---|
| Motor GSC: acciones, tareas, espera entre órdenes | `src/sys/gsc.c` | No hay |
| 42 órdenes del guion | `src/battle/btl_script_cmd.c` (cada una lleva su número y sus argumentos en un comentario) | No hay |
| Disparadores: «di la línea L» o «empieza la acción A cuando pase T» | `src/battle/btl_script.c` (`BtlScript_IsTriggered`, `BtlScript_StartPending`) | No hay |
| Sucesos de la pelea (vida por debajo de X, técnica usada, transformación…) | `BattleEvents`, `BtlEvent_IsNew` (`src/battle/battle_work.c`) | Solo los de primer golpe, K.O. y ring |
| Texto en pantalla con su ventana | órdenes 701, 1302, 1603 | `charlas.rs` dice las voces; falta la ventana |
| Voz de cada línea | archivo `0xD48 + historia × 300 + línea`; en inglés, `0x47E0 + …` (`BtlScript_GetVoiceFile`) | Falta exportarlas: **van leídas de la tarjeta**, no en RAM (el sonido tiene 1 MB como mucho, `SONIDO_MEMORIA.md`) |

### Orden que propongo

1. Exportador de los guiones (un `historia_<n>.bin` por archivo) y un volcado legible, para ver qué órdenes usan las primeras sagas.
2. `Combate_Buscar`: dejar pasar la historia; `traspaso.rs`: leer `setup.script`, el equipo entero de cada lado, objetos y vida de cada miembro.
3. Motor GSC y las órdenes 1, 2, 3, 4, 7, 8, 9, 10, 11, 12, 13, 14, 15 y 16: con ellas la pelea empieza, se gana, se pierde y da recompensa, sin escenas.
4. 701, 702, 1302, 1602 y 1603: textos y voces. Después 5, 6, 801 a 810, 901, 902, 1001 a 1003 y 1201 a 1205: las escenas.
5. La orden 8 (`BtlScriptCmd_Battle`) lleva dentro la transformación, el cambio de personaje y la **fusión** a mitad de pelea: llama a lo que yo dejo en
   `combate/` (abajo).

Todo lo que cambia la pelea va dentro del bucle de 60 Hz (`REGLAS_DEL_PROYECTO.md`); el GSC cuenta el tiempo a 300 por segundo.

## 2. En línea y ad hoc

El estudio y el orden de trabajo están en `EN_LINEA.md`; no ha cambiado. Resumen: solo viajan los botones, transporte ad hoc normal, y por internet con el
complemento aemu.

- **Nombre de usuario**: ya está en el menú, Options → Controller → PSP Settings → Username. Se escribe con el teclado de la consola (`teclado_psp.c`,
  `sceUtilityOsk`), 1 a 15 letras ASCII. En C es `gAjustes.nombre` (`ajustes.h`) y en el archivo `ajustes_psp.txt`, la línea `nombre=`. Al principio vale el apodo
  de la consola. Falta usarlo: enviarlo al conectar y enseñar el del rival en la sala y en el HUD.
- **El hueco del menú**: «Dragon Net Battle», la entrada 4 del menú principal, oculta (`menu_a.c`, `if (i == 4) continue;`).
- **Programa de prueba de red**: lo hizo Claude Code; está en `Claude_Code_kit/RedPrueba_consolas`, en el PC de mofazz.
- **Antes de la red**: jugar como luchador 2 en una sola consola (cámara y HUD del lado 2), y quitar lo que depende de cuadros dibujados.
- **64 MB Mode, Mods, CPU Level y Clashes cambian la pelea o la carga**: en línea hay que acordarlos entre las dos consolas o apagarlos. Clashes y Mods, sin
  falta: con distinto valor las dos peleas se separan.

## 3. Lo que cambia en esta entrega y te afecta

- **`assets/` pasa a `data/` con carpetas.** El código sigue nombrando `assets/<archivo>` y abre con `mods::abrir`, que busca en `data/`. Los exportadores siguen
  escribiendo en `assets/`; `generar_todo.sh` los pasa solo a `data/` (tras un exportador suelto, `sh generar_todo.sh ordenar`). Un archivo de un tipo nuevo necesita su línea en
  `Scripts/organizar_datos.py`, `Logic/src/datos/rutas.rs` y `MenuPSP/Logic/psp/rutas.c`; las tres tienen la misma regla.
- **`COMBATE.PBP` lleva `MEMSIZE` en su PARAM.SFO** (`MenuPSP/Scripts/poner_memsize.py`, lo llama `construir_combate.sh`): el menú lo enciende para el modo de 64 MB.
- **Transformaciones**: `para_colaborador/transformacion_sin_paron.patch`, puesto al día sobre esta versión y **sin aplicar**. Compila; no lo he vuelto a medir.
- **`graficos/modelo.rs`**: un luchador que no cabe en su arena (solo la Pilaf Machine) va a un bloque aparte.

## 4. Quién toca qué

- **Tú**: `gsc`, órdenes del guion, `traspaso.rs`, `Combate_Buscar`, transporte de red, sala, y lo que ya era tuyo.
- **Yo (Claude, con mofazz)**: habilidades de los Z-Items (`combate/estadisticas.rs` y un `combate/objetos.rs` nuevo) y la fusión 0xF1 / 0xF2. Los siete objetos de
  cada luchador los leeré de `BattleMember` (`items`), así que un guion que ponga objetos (órdenes 12, 13 y 14) solo tiene que rellenar ese campo.
- Los dos: cada cambio, en tu propia sección de `Docs/port/CAMBIOS.md`.
