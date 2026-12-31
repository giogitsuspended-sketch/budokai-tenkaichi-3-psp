# Secuencia de las técnicas de rush: colocación y animación de la pareja (diseño)

Fecha: 2026-12-11. Estado: aprobado por el usuario (2026-12-11).

## 1. Por qué

Con Goku (Mid) SSJ (`c1`), L + ↑ + △ (ranura 3, técnica de rush) rompe casi toda la escena cuando el rush conecta:
la cámara se descuadra, el atacante se sale del plano y el rival se queda en pose T. El objetivo es que la secuencia
se interprete como en el juego original **para todos los personajes**, no solo para Goku: el fallo no depende de los
datos de un personaje, sino de cómo el port reproduce cualquier secuencia de rush (acciones 0x12D..0x12F del atacante
y 0x139..0x13B de la víctima, `BtlAct_SuperRushSequenceHandler`, `src/battle/btl_act_f.c`).

## 2. Cómo lo hace el juego

Las fuentes son de la descompilación (`Source/repo`).

1. **Mismas animaciones, del atacante.** El atacante reproduce la cadena `0x105 + (ranura − 2) × 0x22 + 0x17 + paso`.
   La víctima reproduce `… + 0x1C + paso`. Las animaciones de la víctima tienen en la tabla común
   (`comun_animflags.bin`) el flag **0x20000000**. Comprobado en `c0` y `c1`, ranuras 2..4: 0x121..0x125,
   0x143..0x147 y 0x165..0x169 valen `0x20000050`. Con ese flag, `BtlAnim_Play` (`btl_char_status_anim.c:96`) llama a
   `BtlObjAnim_PlayFrom(obj, BtlOpp_GetObj(chr), anim, arg)` (`bobj_a.c:769`): la víctima reproduce, desde el
   fotograma 0, la animación **del archivo del atacante**, y `BtlObjAnim_Retarget(data, obj, otro, arg, 0)`
   (`bobj_a.c:109`) la **adapta a su esqueleto**. En cada nodo con traslación: resta el reposo de origen, multiplica
   y por la proporción de alturas y suma el reposo del nodo de la víctima. La raíz también se adapta. `arg` es
   `chr->unkEE4` en una secuencia (0 fuera). Con `arg = 0`, el origen es el esqueleto del atacante
   (`BtlObj_FindBound(otro, id)`, escala = altura víctima / altura atacante). Con `arg != 0`, el origen es la tabla
   de reposo `D_002F2420` del ELF (sin descompilar), con escala = altura de la víctima. En la descompilación nada
   escribe `unkEE4`. Las animaciones de víctima ya vienen en el archivo `c<pers>_anim.bin` del atacante.
2. **Mismo origen y rumbo para los dos.** Al empezar cada paso (`BtlAnim_IsNew`), si `paso != 0` o `thr.unk50`, cada
   luchador llama a `BtlChar_RequestPlaceRelative(chr, ranura, paso, soyAtacante)`
   (`btl_char_ctl_d.c:458`). Los dos leen la tabla **del atacante** (`BtlSuper_GetStagePlacement`,
   `btl_tech_b.c:1464`: `place[ranura−2]->rec[escenario × 5 + paso]`, con x, y, z y rumbo en grados).
   `BtlChar_PlaceRelative` suma ese desplazamiento al punto de cinemáticas del escenario (`BtlStage_GetPlace`,
   `stg_a_b.c:849`: primer `StgPlace` de StgDataA +0x3C, caído al suelo, con rumbo hacia su `target`).
   `BtlChar_Place` deja a los dos **en la misma posición y con la misma rotación**.
3. **La raíz separa los cuerpos.** Las animaciones de la secuencia tienen el flag 0x40 (raíz completa, sin
   `ZeroRootAxes` ni `RebaseRoot`). La traslación de la raíz de cada animación, girada por la rotación de la
   colocación, lleva a cada cuerpo a su sitio. Las animaciones del atacante y de la víctima están hechas en pareja
   sobre el mismo origen.
4. **Quietos e intocables.** Velocidad 0, vertical frenada, flags 0x42..0x46 y 0x136: nada más les afecta.
5. **Cámara.** `EftRushShot_StartCam` (`eft_k.c:2049`) arranca la cámara de demostración de la ranura
   (`c<pers>_camtec.bin`) sobre el objeto del atacante, que es el que se coloca en cada paso.

## 3. Qué hace hoy el port y por qué falla

| Síntoma | Causa en el port |
|---|---|
| Rival en pose T (o con una animación que no toca) | `main.rs:1540` abre `riv.anim` de `anims_riv`, el archivo del **rival**. Los ids 0x143.. no existen en él, o son de su propia técnica. |
| Rival desplazado o mirando a otro lado | `rival.rs:1145`: la víctima queda a la separación que tenía al conectar (`colocar_secuencia` mueve `opp` con el atacante) y con `yaw = hacia` (mira al atacante). `rival.rs:1073` (`mover_raiz`) no aplica su raíz en `Victima`. |
| Rival empujado durante la escena | `riv.empujar_fuera` ya sale en `Victima`. Lo que mueve a la pareja es la copia de `opp` en `colocar_secuencia` y `riv.colisionar`. |
| Miembros de la víctima mal colocados si mide distinto | El port no adapta la animación al esqueleto (no hay `Retarget`). |
| Atacante fuera de plano, cámara descuadrada | Sin las tablas `place[]` ni el punto del escenario, todos los pasos parten del punto donde conectó el rush. Si la tabla mueve un paso, su raíz queda desplazada respecto a la cámara, anclada en `seq_base` (`batalla.rs:4576`). |

## 4. Objetivos

- **Etapa 1 (sin exportar nada):** que cualquier secuencia de rush se vea en pareja: víctima con la animación
  correcta, los dos sobre el mismo origen, cada uno con su raíz y sin empujes ni colisiones entre ellos durante la
  secuencia. Comprobado con Goku (Mid) SSJ, ranura 3, en PPSSPP, a 60 y a 30 FPS.
- **Etapa 2 (exportador nuevo):** colocar cada paso como el juego, con la tabla `place[]` del atacante y el punto de
  cinemáticas del escenario, para que la escena salga donde la pone el original y la cámara cuadre en todos los
  pasos.

## 5. No objetivos (para más adelante)

- Avanzar los pasos con el flag 0x31 en vez de al acabar la animación.
- Repartir el daño en los eventos de golpe (`BtlSuper_SetupRushDamage`). Hoy entra entero al empezar.
- Cambios de modelo durante la secuencia (`thr.unk1C` / `unk48` / técnica 0x280), objeto compañero (`thr.unk18`,
  animaciones 0x19D+) y giro final de la víctima (`thr.unk30/60/64`).
- El oponente con IA como **atacante** y el jugador como víctima. El oponente con IA como **víctima** sí entra en la
  etapa 1 (decisión del usuario, 2026-12-11).
- Rayos, agarres (tipo 8) y el resto de lo de `Errores actuales/` (oscurecimiento, cámara de rayos, orden Z).

## 6. Antiobjetivos

- Que el arreglo sirva solo para Goku: nada de ids de animación, personajes ni escenarios escritos a mano. Todo sale
  de la ranura, del paso, de la tabla de flags y de los datos del atacante.
- Tocar zonas protegidas (`CLAUDE.md`): `Logic/src/efectos/`, los exportadores de escenario/mapa/efectos, las dos
  listas del GE y el paso fijo de 60 Hz. El exportador de la etapa 2 se **añade**; los existentes no cambian.
- Superar la regla de CPU de 1000 µs por cuadro en pelea. Abrir la animación de la víctima desde otro archivo no
  debe descomprimir más que hoy: usa la misma caché.

## 7. Enfoques considerados

- **A. Mínimo, sin exportar.** Etapa 1 sola. Rápido, pero queda el desfase entre pasos y la escena no va al punto de
  cinemáticas.
- **B. Fiel completo.** Etapa 1 + exportador + flag 0x31 + daño por eventos, todo junto. Es más trabajo antes de ver
  nada, y la parte de extracción solo se puede validar en el PC del usuario.
- **C. (elegido por el usuario)** A primero, comprobado con Goku SSJ, y después el exportador de `place[]` y del
  punto del escenario como segunda etapa. El flag 0x31 y el daño por eventos quedan fuera (sección 5).

## 8. Diseño

### Etapa 1

1. **Animación de la víctima desde el archivo del atacante** (`main.rs`, donde se abre `rmov`). Si el rival está en
   `RAccion::Victima` y `anim::flags_anim(riv.anim) & 0x20000000 != 0`, el movimiento se abre con
   `anims` (el archivo del jugador) en la capa 2 (`abrir_capa(riv.anim, 2)`), no con `anims_riv`. Hay que
   distinguir en la caché qué archivo dio el movimiento de la capa 2: la comprobación `rmov.id != riv.anim` no basta
   si el rival es el mismo personaje (mismo id, otro archivo). Fuera de la secuencia todo sigue igual. El dibujo
   (`main.rs:1835`, `cr.posar`) ya usa `rmov`: la víctima se dibuja con su propio modelo y la animación del atacante.
1b. **Adaptación al esqueleto** (`BtlObjAnim_Retarget` con `arg = 0`). Al abrir el movimiento desde el archivo del
   atacante, en cada nodo con traslación: `clave − reposo del atacante`, `y × (altura víctima / altura atacante)` y
   `+ reposo de la víctima`. Los datos están en el port: `Nodo::reposo` y `altura` de `graficos/modelo.rs`. Se hace
   sobre la copia del búfer de reproducción de la capa 2, nunca sobre la caché compartida. La raíz que usa el punto 2
   es la ya adaptada. Mi decisión: `unkEE4` se toma como 0, porque nada en la descompilación lo escribe. Si aparece
   un caso que lo necesite, la tabla `D_002F2420` requeriría un exportador, y eso se anotaría para la etapa 2.
2. **Origen común.** Durante la secuencia, el rival toma la **posición y el rumbo de la colocación del atacante**
   (`seq_base` / `seq_yaw` en la etapa 1), más **su propia raíz**: la de su animación en el fotograma actual,
   `(x, −y, −z) × 0.1` girada por `seq_yaw`, como hace `colocar_secuencia` con el atacante. Se elimina la
   separación conservada (`seq_opp`) y el `yaw = hacia` de `rival.rs:1145`. El rumbo del rival durante la secuencia
   es `seq_yaw`: la rotación que mete la animación va en el dibujo, igual que en el atacante.
3. **Fotograma.** La víctima sigue con el mismo fotograma que el atacante (`Batalla::victima`), como hoy.
4. **Sin empujes entre ellos.** En la secuencia nada aparta a uno del otro: ni la copia de `opp`, ni la separación de
   0.9 ni el límite del escenario (`radio_lim` / `RADIO_ESCENARIO`). La colisión de cada uno con el escenario sigue
   igual. La altura del rival respeta su propio suelo (`riv.cuerpo.suelo`), no el del atacante.
5. **Paso 0.** El juego no coloca en el paso 0 (salvo `thr.unk50`). En la etapa 1 el origen común es el del atacante
   al conectar, también para la víctima en el paso 0. Si en PPSSPP se ve un salto de la víctima al conectar, el paso 0
   la deja en su posición con el rumbo de `seq_yaw` y solo aplica la diferencia de raíz (decisión del constructor,
   con la captura como prueba).
6. **Final.** Al acabar (`terminar_secuencia`), el rival sale desde donde lo dejó su raíz, no desde la posición de
   antes.
7. **Con «Oponente agresivo» (IA).** Debe funcionar igual que con el rival sin IA. Hoy, con la IA activa
   (`riv_ia`, `main.rs:1208`), el rival lo mueve `cpu.b` y no pasa por `riv.paso`. `cpu.vigilar` (`cpu.rs:172`)
   suelta el control solo si cambian la acción o la cuenta de animaciones del rival, o si lo bloquearon.
   `Rival::empezar_victima` (llamado en `Evento::Secuencia`, `main.rs:1361`) solo aplica el daño y no cambia nada de
   eso, así que la IA sigue con el control y el rival nunca hace de víctima. El arreglo: `empezar_victima` pone ya
   `RAccion::Victima` (con la primera animación de víctima y la cuenta de animaciones subida). Así `vigilar`, que
   corre después de los eventos en el mismo paso, suelta la IA, y desde el paso siguiente el rival pasa por
   `riv.paso` con los puntos 1–6. Al acabar, `cpu.recuperar` devuelve el control cuando el rival vuelve a neutral,
   como en cualquier reacción. Durante la secuencia la IA no decide nada ni mueve `cpu.b`.

### Etapa 2

1. **Investigar antes de exportar.** Localizar en la descompilación dónde se enlaza `BtlTechBChr::place[3]` (+0x15E8,
   "tablas dentro de los tres archivos del objeto") y de qué archivo del AFS sale. Volcar las tablas de `c0` y `c1`
   para las tres ranuras y algunos escenarios y comprobar si traen desplazamientos distintos de cero entre pasos. Si
   todas valen 0 en los personajes probados, informar al usuario antes de seguir: el beneficio sería solo llevar la
   escena al punto de cinemáticas del escenario.
   Comprobar también que el mundo del port es el del juego × 0.1 con (x, −y, −z), sin recentrar, y cómo se pasa del
   id de escenario del port al de `Battle_GetStage()` (0..35). Si hiciera falta una conversión dentro del código del
   mapa (zona protegida), no se cambia: se escribe una nota para su equipo.
2. **Exportador nuevo** (Python en `Scripts/extraccion/` y su función equivalente **nueva** en `BT3Extractor.cs`;
   las existentes no cambian). Un archivo por personaje, por ejemplo `c<pers>_lugar.bin`: 3 ranuras × 36 escenarios ×
   5 pasos × (x, y, z, rumbo°), tal cual. Un archivo común, por ejemplo `escenarios_lugar.bin`: para cada escenario,
   la posición y el `target` del primer `StgPlace` de StgDataA +0x3C. Huellas nuevas solo para estos archivos.
   `EXPORTAR_TODO` los incluye.
3. **Port.** En cada paso nuevo (`paso != 0` o `unk50`), la colocación de los dos es el punto del escenario caído al
   suelo (rumbo hacia `target`) más `place[ranura][escenario × 5 + paso]`. Así se sustituye `seq_base` / `seq_yaw`, y
   la cámara de la técnica se ancla ahí con salto (flag 0xCD, `cam.saltar()`). Sin los archivos, se sigue con la
   etapa 1.

### Dónde se anota

Cada etapa añade su propia sección en `Docs/port/CAMBIOS.md` y actualiza §6 de
`Docs/habilidades/LANZAMIENTO_HABILIDADES.md`.

## 9. Pruebas

- Pruebas de `batalla.rs` / `rival.rs` (`#[cfg(test)]`): en la secuencia la víctima y el atacante comparten origen y
  rumbo; la víctima elige el archivo del atacante cuando su animación tiene 0x20000000; el rival no se empuja en la
  secuencia.
- PPSSPP: Goku (Mid) SSJ, ranura 3, contra Goku (Mid) y contra otro personaje (para que el archivo del rival no tenga
  los ids), con el rival sin IA y con «Oponente agresivo». Capturas por paso a 60 y a 30 FPS. La OSD `C` no debe
  subir respecto a un rush de hoy. Con IA, al acabar la secuencia la IA vuelve a mover al rival.
- Repetir con las ranuras de rush de otro personaje del plantel exportado, para comprobar que no depende de Goku.

## 10. Lo que queda al constructor

Nombres de campos y funciones nuevas, cómo marcar en la caché el archivo de origen de la capa 2, el formato exacto de
los dos archivos nuevos (con cabecera de versión) y el orden de los commits/entregas dentro de cada etapa.

## 11. Hallazgos de la etapa 2 (Tarea 5, 11-12-2026)

Volcado con `Scripts/extraccion/ver_lugar.py <AFS> <pers> [escenarios...]` (solo lectura).

1. **Dónde está `place[]`.** `BObj_Bind` (`bobj_a.c:2346`) guarda en `mdl.unk84[0..4]` las entradas 1..5 del
   archivo de animaciones 2 del objeto, que es el archivo de **técnicas** del personaje (`0x590 + chara × 10 + 9`).
   `mdl` empieza en objeto + 0x18, así que `BtlMgrObj.file[0..2]` (objeto + 0xA4, `btl_char_mgr.h:83`) son las
   entradas **3, 4 y 5**. `BtlChar_BindObject` (`btl_char_mgr.c:259`) toma de cada una `FILE_TABLE(entrada, 3)`: la
   palabra 3 de la entrada es el desplazamiento en bytes de la tabla dentro de la entrada. Por tanto
   `place[ranura − 2]` = tabla de la entrada `ranura + 1` del archivo de técnicas. `BObjFile_GetEntry` es base 1
   (entrada k = palabra k de la cabecera). Un primer intento con los archivos de traje y de animaciones daba
   valores sin sentido: descartado.
2. **Contenido.** 36 × 5 registros `{x, y, z, rumbo°}` por ranura, en coordenadas **del juego** (nadie les cambia
   el signo al cargar). Los 161 índices de personaje del disco tienen las tres tablas. Ejemplos:
   - `c0` ranura 3, escenarios 0 y 1: y = −160 en los cinco pasos (16 m por encima del punto del escenario en el
     port), x = z = 0, rumbo 0.
   - `c1` ranura 3, escenario 0: y = −160 en los pasos 0 y 4; los pasos 1..3 valen 0.
   - Ranura 2: casi todo 0 salvo el paso 0 (`c0`: z = 7; `c1`: z = 11). Ranura 4 de `c1`: paso 0 z = 80.

   Hay desplazamientos distintos de cero: la etapa 2 sigue (la puerta no se activa).
3. **Punto del escenario.** `BtlStage_GetPlace` (`stg_a_b.c:849`): primer `StgPlace` del bloque StgDataA (palabra 2
   del archivo `0x171 + escenario`, +0x38 n, +0x3C desplazamiento desde el bloque). Se usan la x y la z de `pos`,
   la y es la del suelo en ese punto (sonda desde −700), y el rumbo va de `pos` a `target` (`Stg_CalcYaw`). Todos
   los escenarios vistos tienen un lugar. Por ejemplo, escenario 0: pos (1, 0, 1), target (65, 0, −30). Escenarios
   1, 2 y 10: pos (0, 0, 0).
4. **Coordenadas.** El archivo del escenario guarda y y z ya cambiadas de signo respecto al juego
   (`BtlStage_BindData` vuelve a cambiarlas al cargar, `stg_a_b.c:723`). Así que el port = archivo × 0.1, la misma
   convención que `salidas()` de `export_psp_colision.py`, que el port ya usa para las salidas. La tabla `place[]`
   está en coordenadas del juego: port = (x, −y, −z) × 0.1. Ninguna de las dos necesita cambiar el código del mapa.
5. **Orden de los escenarios.** El archivo del escenario es `escenario + BTL_FILE_STAGE` (0x171,
   `battle_work.h:117`). El índice `esc` de `escenarios.bin` y de `e<esc>_*.bin` del port es el mismo número que
   `Battle_GetStage()`.
6. **Suma.** `BtlChar_PlaceRelative` (`btl_char_ctl_d.c:212`) suma el desplazamiento **sin girarlo** por el rumbo
   del escenario: pos = punto + (x, y, z), rot.y = rumbo del punto + rumbo° × π / 180, con el ángulo envuelto.
