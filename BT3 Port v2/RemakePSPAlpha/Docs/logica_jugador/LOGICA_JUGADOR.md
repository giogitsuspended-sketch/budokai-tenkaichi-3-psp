# Lógica del jugador en batalla — Dragon Ball Z: Budokai Tenkaichi 3 (SLUS-21678)

Información para reconstruir el comportamiento en batalla de un personaje controlado por el jugador. No es una
implementación: es lo que hace el juego, con su fuente.

**Fuentes.** Todo sale de la descompilación del proyecto (`Source/repo`, copiada en
[`fuente_descompilacion/`](fuente_descompilacion/)) y de los datos del disco extraídos en
[`../datos_combate/`](../datos_combate/). "Verificado" = C que compila a los mismos bytes que el original o datos leídos
del disco; "inferido" = lectura de desensamblado o interpretación del significado (los nombres de juego como
"guardia", "rush", "blast" son inferidos; la mecánica sí está verificada). Siete funciones del núcleo de combate siguen
en ensamblador (`fuente_descompilacion/docs/open_questions.md`), con su comportamiento descrito.

Referencias rápidas a las tablas completas (no se repiten aquí):

| Tema | Fichero |
|---|---|
| 114 condiciones de entrada | `include/battle/btl_char_ctl.h` (comentario "Action input ids") |
| Bits de botón y de comando | `include/battle/btl_input.h` (`BTLB_*`, `BTLC_*`) |
| Tablas de decisión entrada → acción | `include/battle/btl_act_i.h` (comentario "Decision functions") |
| Acciones forzadas y familias de ids | `include/battle/btl_char_action.h`, `docs/combat.md` |
| Reacciones a golpes → acción | `include/battle/btl_act_j.h` |
| Registro de ataque (0x30 bytes) e ids de ataque | `include/battle/btl_tech_a.h` |
| Ki blasts, movimiento, técnicas, habilidades | `include/battle/btl_tech_b.h` |
| Formato y reproducción de animaciones | `include/battle/bobj_a.h`, `src/battle/bobj_a.c` |

---

## 1. Tiempo y orden de un fotograma (verificado)

- Simulación a **30 Hz**. No hay paso de tiempo: una llamada = un fotograma; todas las velocidades son "por fotograma".
- Orden por fotograma (`docs/fighter.md`), luchador 0 primero en cada pasada:
  1. `BtlChars_CheckStart` — al llegar a Ready/Fight, reinicio completo del luchador una vez.
  2. `BtlChars_SampleInput` — `BtlInput_Sample` por luchador (no en pausa ni carga).
  3. `BtlChars_UpdateInput` — contador de fotogramas, hit-stop, guardar pose anterior, `BtlInput_Update`.
  4. `BtlChars_UpdateMain` — 7 pasadas: máquina de acciones (incluye movimiento y barras dentro de cada acción),
     agarres, empuje entre luchadores (`BtlMove_PushOut`, etapa 7), suelo/escenario, cámara, golpes y daño
     (`BtlColl_Update`), efectos.
  5. Escena de efectos (ki blasts y técnicas viven aquí; sus golpes llaman a `BtlColl_*`).
  6. `BtlChars_PostScene` — pose de la cámara del luchador.
  7. `BtlChars_EndFrame` — flags de objeto, sonidos, eventos de batalla, vibración.
- **Flags del luchador**: 317 flags; "held" (se quedan) y "plain" (duran un fotograma). Cada flag guarda la etapa
  (1..12) en la que se escribió y se "promueve" cuando esa etapa vuelve a empezar, así las lecturas entre luchadores
  no dependen del orden (`docs/combat.md` §Fighter flags). Los más usados: 5 lock-on, 6 modo potenciado,
  0xE en vuelo, 0xF en el suelo, 0x11 en el agua, 0x13 cerca del rival, 0xBE ki agotado, 0x125/0x126 hit-stop.

## 2. Entrada (verificado, `src/battle/btl_input.c`)

1. **Mando → palabra de botones** (`BTLB_*`). Asignación por defecto (configurable por jugador en la partida
   guardada, `key[player][i]`):

   | Bit | Nombre (inferido) | Botón por defecto |
   |---|---|---|
   | 0x1 | GUARD | Círculo |
   | 0x2 | DASH | Cruz |
   | 0x4 | BLAST | Triángulo |
   | 0x8 | RUSH | Cuadrado |
   | 0x10..0x80 | arriba / abajo / izquierda / derecha | cruceta, o eje dominante del stick izquierdo |
   | 0x200 | CHARGE | L2 |
   | 0x800 | ASCEND | R1 |
   | 0x1000 | DESCEND | R2 |
   | 0x4000 | LOCKON | L1 |
   | 0x2000 / 0x8000 | R3 / L3+R3 | |
   | 0x100, 0x400, 0x10000.. | stick derecho | |
   | 0x200000 / 0x400000 | doble toque de ASCEND / DESCEND en < 7 fotogramas | |

   Stick: `raw − 127.5`, zona muerta 50, dividido por 77.5, normalizado al círculo unidad; bits digitales con umbral
   0.5 en el eje dominante. La cruceta fuerza el stick a 0 / 0xFF.
2. **Palabra de comandos** (`BTLC_*`, `BtlInput_BuildCommands`): combinaciones con historial — p. ej. RUSH soltado
   < 7 fotogramas tras pulsarlo (toque), RUSH mantenido exactamente 6 fotogramas, CHARGE+BLAST con/sin arriba/abajo,
   DASH doble toque, GUARD+lado. Se recalcula cada fotograma (depende también de estado del luchador).
3. **Filtro**: entrada neutra con flag de batalla 0x200 o flags del luchador 0x11E/0x11F/0xB1; en el estado Ready
   solo movimiento y guardia (máscaras `0x008F18F3` / `0x3C010011`).
4. **114 condiciones** (`BtlInput_TestAction(chr, id, want)`): única consulta "¿ocurre la entrada N?" que usan las
   acciones. Tabla completa en `btl_char_ctl.h`. Las 108..114 también se pueden forzar por flags (guion).
5. **CPU**: misma ruta; la IA escribe botones y stick en `+0x127C..0x1284` (sin configuración de botones ni doble
   toque). `docs/ai.md`.
6. **Repeticiones**: se graban solo `{stick, botones}` por fotograma (9000 fotogramas máx.); los comandos se
   recalculan.

## 3. Máquina de acciones (verificado, `src/battle/btl_char_action.c`)

- Estado en luchador `+0x948`: `{actual, pedida (−1 = ninguna), prev (nunca se escribe: siempre 0), cola[4]}`;
  `+0x964` fotogramas en la acción; `+0x3D0` 0x50 bytes de memoria por acción (se ponen a 0 al cambiar).
- 0x13C acciones servidas por 115 handlers `handler(chr, fase)`: 0 entrar, 1 ejecutar, 2 decidir, 3 salir.
- Un fotograma (`BtlAct_Update`): decidir → acciones forzadas → si hay petición: salir, cambiar, sacar de la cola,
  limpiar, entrar → ejecutar (una acción que entra también se ejecuta ese fotograma) → barras y temporizadores.
- **Forzadas** (solo por flags, prioridad fija): pasos laterales (0x74..0x76), reacciones de guardia (0x68..0x6B),
  reacciones a golpes (id pendiente en `+0xFB0`), choques (0x61/0x62), víctima de remate (0xAB), guion (0xEF/0xF1/0xF2).
- **Familias de ids de acción**: 1..6 guion; 0xB neutral; 0xC..0x35 movimiento; 0x36..0x46 guardia y afines;
  0x47..0x6F golpes; 0x70..0xAD ataques por tabla; 0xAE..0xB3 ki blasts; 0xB4..0xBF agarres; 0xB8..0xE0 reacciones;
  0xE1..0xEA levantarse/recuperarse; 0xEC..0xF0 transformación; 0xF1/0xF2 fusión; 0xF3..0xF8 relevo; 0xF9 reinicio de
  ronda; 0xFA..0xFC choques; 0xFD..0x102 habilidades (Blast 1); 0x105..0x132 técnicas (Blast 2 / Ultimate) en
  tríos (posición = ranura 2/3/4); 0x12D..0x12F / 0x139..0x13B secuencias de rush.

## 4. Control: de la entrada a la acción (verificado, `btl_act_i.c`, `btl_act_j.c`)

Tres funciones de decisión; cada acción que acepta entrada las llama en su fase "decidir" con una máscara de grupos
activos. Cada una llena la cola (gana la primera fila que se cumple) y la acción pide `cola[0]`. En neutral (0xB):
`BtlDecide_Main(0x22FCBFEB)`, luego `BtlDecide_Attack(0x0800054F)`, luego `BtlDecide_Common(0xF)`: **forzadas > ataques
> movimiento**. Solo actúan si `BtlChar_IsFree`.

Resumen (tabla exacta con máscaras en `btl_act_i.h`):

| Entrada (condición) | Requisito | Acción |
|---|---|---|
| DASH mantenido (3) | | 0xF dash |
| DASH+CHARGE con / sin dirección (21 / 20) | ki ≥ 1000; lock-on para el dirigido | 0x1A dash libre / 0x19 dash dirigido |
| DASH+CHARGE (20) | ki ≥ 10000, lock-on, lejos | 0x33 dash circular a la espalda |
| ASCEND / DESCEND doble toque (15 / 17) | | 0x17 / 0x18 vertical rápido (gasta ki) |
| ASCEND pulsado en el suelo (8) | | 0x10 / 0x12 salto |
| DASH + dirección (25..28) | lock-on y cerca | 0x1B..0x1E pasos |
| GUARD pulsado + dirección (29..32) | ki ≥ coste (10000) | 0x20..0x23 paso de desvanecimiento (invulnerable 7 f) |
| GUARD pulsado (33) | cerca, ki, flag 0xB3 | 0x24 aparecer a la espalda (20000 ki) |
| CHARGE+BLAST neutro / arriba / abajo (108..110) | ki; lock-on; ranura 4 necesita flag 6 | técnicas ranura 2 / 3 / 4 |
| CHARGE+GUARD neutro / arriba (113, 114) | stocks de blast | habilidades ranura 0 / 1 (0xFD..0x102) |
| CHARGE mantenido (19) | no potenciado | 0x37 cargar ki |
| GUARD mantenido (34) | | 0x38 guardia (gira primero con 0x3A si el rival está a > 1.7 rad) |
| dirección (1) | | 0xE andar cerca / 0xD andar |
| R3 toque ± dirección (99..103) | stocks; destino válido | 0xEC..0xF0 transformación |
| R3 mantenido 12 f + dir (104..106) | stocks; compañero en el equipo | 0xF1/0xF2 fusión |
| L3+R3 (107) | barra +0x99C llena, 2+ miembros vivos | 0xF3 relevo |
| RUSH toque (52) | | 0x44 combo de golpes (10 pasos en dos mitades de 5) |
| RUSH mantenido 6 f + dir / neutro (53..57) | | 0x47..0x4C smash cargado |
| BLAST toque / mantenido 6 f (89 / 90) | ki ≥ coste, disparos < `blastLimitA` | 0xAE / 0xAF ki blast (0xB0..0xB3 desde el dash) |
| DASH doble toque (92) | cerca | 0xB4 agarre |
| BLAST tras el combo (66) | | remates 0x60..0x66 según `param.unk84` |
| no hay entrada y se perdió el lock-on | | 0x36 buscar |

Comunes (`BtlDecide_Common`): aturdido `+0xFE0 > 0` → 0xD3; ki agotado (0xBE) → 0xEA; sin suelo ni vuelo → 0x11 caer;
muerto → 0xD2.

Ataques por tabla 0x70..0xAD (`BtlDecide_QueueAttack`): cada fila (comun 2, tabla 7, extraída en
`datos_combate/comun_tablas_combate.json → attackActions`) pide un estado del rival (reacción en la que debe estar),
una entrada (79..87) y una entrada previa (desvanecer, teletransporte detrás/delante, deslizar, rush, salto atrás:
acciones 0x2B..0x32).

## 5. Movimiento (verificado, `btl_char_move.c`, `btl_act_d.c`, `btl_act_e.c`)

- Pose en luchador `+0x10`: posición, rotación (y = yaw del modelo), impulso `+0x70`, dirección `+0x80`,
  pitch `+0x90`, yaw de rumbo `+0x94`, velocidad `+0x98`, velocidad vertical `+0x9C` (positiva = hacia abajo).
- **Unidades**: velocidades en km/h en el código → unidades por fotograma `= v · 1000 / 3600 / 30`. En los datos del
  personaje están en **10 km/h**. Ángulos en grados.
- `BtlMove_Advance`: la velocidad se acerca a la objetivo con una aceleración; `pos += dir · velocidad`.
- `BtlMove_Step`: gira el rumbo; el yaw del modelo lo sigue a `max(1.8°, 0.3 · diferencia)` con tope 36°/fotograma.
- Stick → rumbo: `WrapAngle(atan2f(stickX, −stickY) + yawCámara)` (solo con dirección pulsada). **La única lectura de
  cámara es su yaw** (luchador `+0x4A0`); en lock-on el yaw sigue al rival al 25 %/fotograma.
- Gravedad (sin flag 0xE): vertical += 50 km/h por fotograma hasta 3000 km/h. En vuelo (0xE) se frena a 0.
- Impulso (retroceso): se suma a la posición; su longitud baja una cantidad fija por fotograma; uno nuevo solo
  reemplaza si es más largo.
- Límites del escenario: radio horizontal y alturas; escenarios 4 y 27 (ring) con límites ±185.
- Suelo: se ajusta cuando está cerca y se mueve hacia él; aterrizar pone la vertical a 0 y el flag 0xF.
- Empuje entre luchadores: plano entre ambos desplazado por sus radios; la corrección se reparte según cuánto avanzó
  cada uno hacia el otro (50/50 si ninguno).
- Velocidad de movimiento = `tabla[tipo] · 10 km/h · curva fila 8`, tope 4000 km/h; los dash multiplicados por el
  bono de giro (hasta 1.5). Ki por fotograma = valor de tabla / 30. Tipos: 0/1 andar, 2/3 andar cerca, 4/5 dash,
  6 dash dirigido, 9 vertical rápido, 0xD salto, 0x10/0x11 subir/bajar (impar = en el agua).
- Velocidades fijas del código: rush dash 0x34 1800 km/h; dash desvanecido 0x35 2000 km/h (≤ 13 f); smash cargado
  3500 km/h 4 f; llegada de relevo 2500 km/h; lanzado 0xCE `(0.7 + 0.3·fuerza)·1200`; empujado 500/700; volado
  0xD5/0xD6/0xDF 50/15/32 f a 1000/2000/2000 km/h (500 de daño al chocar con el suelo).

## 6. Animación dirigida por la acción (verificado, `bobj_a.c`)

- Luchador `+0x974` animación actual, `+0x978` pedida, `+0x980` segunda capa. Cada acción avanza el fotograma
  (`BtlAnim_Advance` / `AdvanceThen` / `AdvanceLoop`): **`step = longitud / (segundos · 30)`**, el reproductor no va
  solo. Un cambio inmediato levanta el flag 0x2B; uno pedido el 0x2D.
- Pose (`BtlObjAnim_SamplePose`): por nodo `0..70`: pista completa → traslación y rotación de la clave; pista solo
  rotación → rotación de la clave y traslación de reposo del hueso; sin pista → reposo e identidad. Capa 1 mezclada
  por `mix`; mezcla desde la pose anterior con `w = 3b² − 2b³` (excepto nodo 0). Entre claves: traslación lineal,
  rotación slerp. Matrices: `mundo = local · mundo(padre)` (filas; `Quat_ToMtx`).
- **Retarget**: las traslaciones se crearon sobre un esqueleto de referencia (`D_002F2420`, extraído en
  `comun_tablas_combate.json → referenceSkeleton`); al reproducir en otro personaje se resta la referencia, se
  escala `y` por la altura (`param.height` del objeto) y se suma el reposo propio.
- **Eventos** (0x10 bytes) en el intervalo `(fotograma anterior, actual]` con `+1/60`; bit 0 abre ventana de golpe
  (arg = máscara de nodos de ataque 0..18, bit 32 esfera/caja, volumen en el fichero), bit 1 la cierra. Otros
  atributos (máscara de 64 bits): 0x80 / 0x100 impacto fuerte / ligero (temblor de cámara 10 durante 0.2 s / 5
  durante 0.1 s), 0x4 chispas de daño, 0x400 fin del hit-stop del disparo de una técnica, bit 34 (0x400000000) elige
  el nodo, bit 45 vibración, bit 46 temblor de cámara. **Los eventos son entrada de simulación**: el daño se divide entre el número de golpes de la
  animación y varios ids de ataque dependen del fotograma del último golpe.
- Flags por id de animación (comun 2, tabla 3; extraídos en las listas de animaciones): 0x10000 carga de ki, 0x8000
  en el aire, 0x800 daño a la mitad, 0x100/0x200/0x1000/0x2000/0x4000 eligen la reacción del registro de ataque;
  ids 0xEC..0xF7 dan el tipo de guardia.

## 7. Barras (verificado)

| Barra | Unidad | Notas |
|---|---|---|
| Vida | 10000 por barra | máx. y vida inicial: comun 2 tabla 8 (Goku Mid / Gohan Mid: 40000 = 4 barras) |
| Ki | 0..100000 | carga `(kiCharge/30 + curva + bono/30)·escala`, mín. 200/fotograma; ×4 al machacar en un estado |
| Blast (stocks) | 100000 por stock | Goku Mid 6, Gohan Mid 5 (comun 2); ganancia `blastGain`/s |
| Max power | 0..30000 | con ki lleno y un stock, la carga llena esta barra; llena → gasta un stock y entra el modo potenciado (flag 6) |

- Regeneración pasiva de ki solo por debajo de `kiRegenLimit`; en ki agotado (0xBE) se recupera a `kiRecover`/s
  (×4 con botón) hasta `kiRecoverGoal`.
- Costes fijos: paso de desvanecimiento 10000 ki, aparecer detrás 20000.
- Miembros en el banquillo: +100 vida/s (hasta el tope de su barra actual) y +1000 ki/s.
- Barras y temporizadores se congelan con el tiempo detenido (carga de modelo) y durante el hit-stop.

## 8. Golpes y daño (verificado, `btl_char_hit.c`, `btl_char_coll_b.c`, `btl_char_member.c`)

- No hay "objeto golpe": un golpe es el id de ataque actual del atacante (`BtlAtk_GetId`, función pura de acción,
  animación, carga, contadores de golpes del objeto y fotograma del último evento de golpe), su registro de 0x30
  bytes (por personaje, extraído en `*_datos_combate.json → attacks`), el objetivo pendiente y el bloque de
  reacción del defensor (`+0xFB0`).
- `BtlColl_Update`: inicio de fotograma → choques/rush → proximidad → `TestHit` (volúmenes activos y rival a ≤ 90°
  del frente; invulnerable / esquiva / armadura / rechazo, guardia, rotura de agarre) → resolver intercambios (gana
  la prioridad más alta; empate cancela ambos) → `ApplyHit` (reacción por flags de la animación del defensor, empuje,
  temblor, vibración, daño). Luchador 0 primero.
- **Guardia**: tipo por animación del defensor (0xEC..0xF7); falla por la espalda (90° del yaw del modelo); cuesta
  ki (fila 5 de la curva) o da barra de blast; daño de guardia aparte.
- **Armadura**: nivel sumado; si absorbe, no hay retroceso y el defensor paga 2000 ki.
- **Daño cuerpo a cuerpo** = `registro.damage · curva fila 4` (×0.5 a −20, ×1 a 0, ×3 a 80), ±10 % por habilidades,
  dividido entre los golpes de la animación si son ≥ 2; aritmética entera.
- **`BtlMember_Damage`**, en orden: ×0.5 si la animación del defensor tiene 0x800; escalado de combo desde el 5.º
  golpe (−3 %/golpe, suelo 50 %); × `param.damageTaken` y × curva de defensa; drenajes; solo en estado de pelea;
  ≥ 10 se redondea hacia arriba a múltiplo de 10; contadores de combo (temporizador `30 + total·0.003` f, máx. 90);
  KO.
- +20 % por la espalda (salvo exclusión). Hit-stop: nivel 2 (0x125) congela al otro, nivel 1 (0x126) idem salvo
  exentos (0x127).
- **Ki blasts / técnicas** (golpes desde la escena de efectos): esquivar → desviar (+5000 blast) → reflejar →
  absorber → guardia → `BtlColl_Hit` (blast / golpe / rush). Daño técnica: `base · curva (fila 9 Blast 2, 10
  Ultimate)`, forma rápida ×0.3, potenciado +20 % (no ranura 4), carga completa × `chargeScale`; redondeo a 10.
- Reacciones → acciones: tabla en `btl_act_j.h`; reacciones 23..25 / 26..28 aturden 15/30/45 f; una reacción ligera
  dos veces seguidas se vuelve retroceso (0x10).

## 9. Técnicas, habilidades, transformaciones (verificado)

- Técnicas (ranuras 2/3/4), acciones 0x106..0x126: animaciones en bloques de 0x22 desde 0x105 (+0 inicio, +1 bucle
  de carga, +2 disparo, +3 bucle de disparo, +4/+5 segunda fase, +6 final, +7/+0x14 variantes arriba/abajo, +0x17..
  pasos de rush). Bucles terminan por flags 0xA7/0xA8/0xA9 (o a los 150 f). Al salir, `+0xE40` = enfriamiento.
- Habilidades (0, 1): niveles de stat, duración, vida/ki; tres formas (con animación, teletransporte, instantánea).
- Transformación: R3 → 0xEC..0xF0; empuja una petición de cambio, **el tiempo se detiene hasta que el modelo está
  cargado**, el coste se paga al estar cargado, la vida mantiene su proporción. Goku Mid → personaje 2 (1 stock);
  Gohan Mid → 15 (1 stock) o 16 (2 stocks). Ver `transTarget` / `transCost` en los datos.

## 10. Stats (verificado)

Cuatro stats (ataque, defensa, ki/velocidad, blast). Nivel efectivo =
`clamp(bono objeto + clamp(modificadores + extras, −20, 20), −20, 80)`. 13 magnitudes derivadas por la curva
`gBtlStatCurve` (extraída: `comun_tablas_combate.json → statCurve`), lineal entre los valores a −20, 0 y 80.

## 11. Determinismo (verificado)

Sin `rand()` en el núcleo. Solo `BtlChar_FrameMod(n)` (contador de fotogramas % n: dirección del paso sin
dirección, variante de lanzamiento, cortes de cámara, choques) y `BtlChar_Rand` (`(s·714025 + 4096) % 150889`,
solo choque C). El temblor de cámara y la cara (parpadeo) usan `rand()` pero no afectan a la simulación salvo la
mandíbula.

## 12. Datos por personaje extraídos

| | Goku (Mid), personaje 1 | Gohan (Mid/Teen), personaje 14 |
|---|---|---|
| Vida / ki inicial / stocks | 40000 / 40000 / 6 | 40000 / 40000 / 5 |
| Carga de ki /s · regeneración /s | 25500 · 2400 | 28500 · 3150 |
| Daño recibido | ×1.0 | ×1.1 |
| Transformaciones (destino:stocks) | 2:1 | 15:1, 16:2 |
| Detalle completo | `../datos_combate/goku_mid_datos_combate.{md,json}` | `../datos_combate/gohan_mid_datos_combate.{md,json}` |

## 13. Lo que no está cerrado

- Funciones aún en ensamblador (comportamiento descrito, no C exacto): `BtlInput_Update`, `BtlAct_GuardHandler`,
  `BtlAct_GrabDash`, `BtlAct_SuperRushDashHandler`, `BtlFx_FireKiBlast`, `BtlFx_SpawnSpeedLines`, `ChrCam_CalcCut`.
- Significado de juego de muchos campos `unk*` de los parámetros y de los bits de flags (los offsets y su uso en el
  código sí están).
- La IA (`docs/ai.md`) no forma parte del jugador, pero usa la misma ruta de entrada.
