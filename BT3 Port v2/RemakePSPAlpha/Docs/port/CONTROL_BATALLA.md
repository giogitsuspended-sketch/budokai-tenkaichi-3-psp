# Control del personaje en batalla — investigación e implementación (test de batalla, oponente pasivo)

Menú TEST DE BATALLA: "Oponente pasivo" (el rival reacciona a los golpes pero no se defiende) y, desde
RemakePSPAlpha_09, "Oponente en guardia" (el mismo test con el rival en guardia, como el muñeco de entrenamiento:
`BtlAct_GuardHandler` y `BtlHit_CheckGuard` en `Logic/src/combate/rival.rs`). START vuelve al menú en los dos.

## 1. Cómo lo hace el juego (SLUS-21678, descompilación en `Source/repo`)

Fuentes: `src/battle/btl_act_d.c` (neutral, andar, dash, salto, subir/bajar, subida/bajada rápida, dash dirigido),
`btl_act_e.c` (dash dragón, pasos, paso adelante, desvanecimientos), `btl_act_c.c` (guardia, carga de ki, ki blasts),
`btl_act_a.c` (combo, golpe cargado, patada del dash, remates), `btl_act_h.c` (agarre), `btl_char_move.c` (avance,
giros, gravedad, guiado), `btl_char_status_anim.c` (paso de animación), `include/battle/btl_act_i.h` (tablas entrada →
acción), `btl_input.h` / `btl_char_ctl.h` (botones y 114 condiciones), `btl_tech_b.h` (tabla de movimiento).
Resumen general: `Docs/logica_jugador/LOGICA_JUGADOR.md`.

### 1.1 Tiempo (verificado)

- La batalla se actualiza a **30 Hz** (`Battle_Main`: `Gfx_EndFrame(2)`), una actualización por fotograma de juego.
- La animación avanza **2 fotogramas por actualización** (`BtlMove_ResetAnimStep`: `BtlAnim_SetStep(chr, 2.0)` antes
  de cada acción; `BtlAnim_Advance`: `frame += step`), es decir **60 fotogramas de animación por segundo**: uno por
  cuadro de 60 Hz del port. `BtlAnim_SetDuration(s)`: paso = longitud / (s · 30) por actualización.
- **Corregido en esta versión**: el port reproducía las animaciones a la mitad (`RITMO` = 0.5 en `batalla.rs`,
  `RITMO_JUEGO` = 0.5 en `main.rs`). Ahora 1.0.
- Reparto de la actualización de 30 Hz en los dos cuadros de 60 Hz del port: la velocidad, la gravedad, el ki y los
  contadores cambian en uno de cada dos cuadros (`tick`); la posición avanza la mitad de la velocidad en cada cuadro
  (en los cuadros pares la trayectoria es exactamente la del juego); los giros del modelo se reparten con
  `por_cuadro(f) = 1 - sqrt(1 - f)`; los umbrales en actualizaciones se doblan en cuadros (toque < 7 → < 14).

### 1.2 Movimiento (verificado)

- **Avance** (`BtlMove_Advance`): la velocidad escalar se acerca al objetivo como mucho `accel` por actualización
  (`BtlUtil_ApproachF`) y la posición suma `dirección × velocidad`. Unidades: `BTL_KMH(x)` = x · 1000 / 3600 / 30
  unidades del juego por actualización; las tablas están en 10 km/h. Mundo del port = juego × 0.1.
- **Rumbo**: `atan2(stickX, -stickY) + yaw de la cámara` (`BtlMove_TurnYaw` / `BtlMove_SetDirection` modo 0), con o
  sin objetivo fijado. El modelo gira hacia el rumbo `max(1.8°, 0.3 · diferencia)` con tope 36° por actualización
  (`BtlMove_TurnModelYaw`).
- **Gravedad** (`BtlMove_ApplyGravity`): en vuelo (flag 0xE) la velocidad vertical se frena 100 km/h por
  actualización; fuera de él cae +50 km/h por actualización hasta 3000 km/h. `BtlMove_MoveVertical(v, a)`: la
  vertical se acerca a `v` como mucho `a`.
- **Andar** (0xD): 2 → 3 en bucle; capas 4/6 y 5/7. Velocidad tipo 0, aceleración **100 km/h por actualización**.
- **Andar cerca** (0xE, flag 0x13): mirando al rival; 8 hacia él, 9 alejándose, capas 0xA / 0xB. Velocidad tipo 2,
  reducida por `BtlAct_ScaleSpeedByApproach` a menos de 30 (3.0 del mundo). Sale a neutral tras 3 actualizaciones
  sin dirección.
- **Dash** (0xF, X mantenido, no cerca): 0xC arranque → 0xD bucle; velocidad tipo 4 × bono al instante; el rumbo
  sigue al stick con el giro tipo 0 (+0x74) × bono. **Sigue mientras haya dirección**: solo frena (0xE) cuando X
  lleva 6 actualizaciones suelto y no hay dirección. Media vuelta 0x15 (stick a más de 45° recién pulsado o girado
  más de 90° - 0.1); pasada la mitad, con X mantenido y la dirección fuera de 45°, otro dash con bono +0.1 (hasta
  1.5). Capas 0xF/0x12, 0x10/0x13, 0x11/0x14, 0x16/0x17.
- **Salto** (0x10 / 0x12 desde el dash): ↑ (R1) pulsado en el suelo. Despegue 0x1F; al 30 % sale con la velocidad
  de `BtlMove_CalcJumpSpeed` (sube la altura +0x5C / +0x60 contra la gravedad); 0x20 subiendo, 0x21 cayendo, 0x22
  aterrizaje. ↑ mantenido pasa a subir en vuelo. Velocidad horizontal tipo 0xD (4 desde el dash) × stick.
- **Subir / bajar** (0x14 / 0x15): anim 0x2B / 0x2C; horizontal tipo 0 × stick con 50 km/h; vertical tipo 0x10 /
  0x11 con la aceleración **+0x50 / +0x54** (`BtlMoveParam_GetAccel`). Al bajar, a menos de una actualización del
  suelo: aterrizaje 0x2D (sale del vuelo) y luego neutral o andar.
- **Subida / bajada rápida** (0x17 / 0x18): 0x2E / 0x31 frenando → bucle 0x2F / 0x32 a la velocidad tipo 9 al
  instante → 0x30 / 0x33 frenando. Gasta ki tipo 2 (+0x64[2] / 30 por actualización); la bajada para a 0.3 s del
  suelo.
- **Dash dragón** (0x1A, L2 + X con dirección, ki ≥ 1000): arranque 0x2D → bucle 0x19; velocidad tipo 7 al
  instante, rumbo con el giro tipo 2, ↑ / ↓ suben / bajan a la velocidad tipo 8; gasta ki tipo 1. Para (0x1A, mitad
  de velocidad) contra el rival, sin ki o 16 actualizaciones por debajo de 100 km/h. X durante el bucle: 0x15; con L,
  pasada la mitad enlaza otro dash.
- **Dash dirigido** (0x19, L2 + X sin dirección, objetivo fijado, ki ≥ 1000): arranque 0x18 (0x2D desde la subida
  / bajada rápida, directo al bucle desde un golpe cargado) → bucle 0x19 guiado hacia el rival en 3D
  (`BtlMove_SteerAtOpponent`: el stick abre un desvío de hasta el tope +0x90 × cercanía con la aceleración +0x80, y
  se cierra al llegar) a la velocidad tipo 6; gasta ki tipo 0. En la parada, □ = combo / golpe cargado.
- **Dash circular** (0x33, `BtlAct_CircleDashHandler`): durante el dash dirigido (bucle 0x19 o media vuelta 0x15),
  otra vez L2 + X sin dirección con ki ≥ 10000, objetivo fijado y lejos (o el rival saliendo volando, 0xD5;
  `BtlDecide_Main` 0x8000000). 0x2D → bucle 0x19 rodeando al rival hasta su espalda (`BtlMove_CircleOpponent`: punto
  a 200 unidades del juego a mitad del giro que falta, velocidad tipo 0x13 = 3500 km/h, gasta ki tipo 3 = 48000 / s)
  → 0x1A (0.3 s) al llegar, chocar, quedarse sin ki o sin objetivo. Corte común 4 al empezar el bucle.
- **Golpe del dash circular** (0x6B..0x6E, `BtlAct_Action6Bto6F`; flags2 bit 0x10000, los seis personajes): cerca y
  ya a la espalda del rival (dentro de pi/4 del rumbo de base, pi/2 en la parada), □ + ↑ / ↓ / ← / → / nada →
  0x6D / 0x6E / 0x6B / 0x6C / 0x6E: un golpe guiado a 1500 km/h (registros 0x34.., 0x3E.. en una persecución); al
  conectar, persecución si sale volando o □ = combo.
- **Guardia** (0x38, O mantenido): 0xEF; posturas 0xF1 / 0xF3 con arriba / abajo.
- **Postura 0x67** (O mantenido + △ pulsado, condición 95; desde neutral y desde la guardia, `BtlDecide_Attack` 0x400;
  `BtlAct_Action67to69`): anim 0xF7, quieto mirando al rival, gasta parámetro +0x4C / 30 de ki por actualización (9000
  por segundo en los datos; en Max Power no gasta). Al acabar la animación: sin O → neutral; sin ki → guardia. Las guías
  la llaman Sonic Sway; su contraataque (flag 0x70) necesita que el rival ataque.
- **Ataques de tabla** (acciones 0x70..0xAD, `comun_ataques.bin`; `BtlAct_AttackHandler`): en el 5.º golpe del
  combo (anim 0x3B) con el golpe conectado (no parado), pasado el 40 %: □ → 0x7B (0x7C si el luchador está en la mitad
  alta del escenario; la llanura de prueba no tiene techo: siempre 0x7B). Tras conectar el ataque de tabla, sus
  siguientes con su entrada (0x7B / 0x7C → □ → 0x7D, que va detrás de la 0x2B: desaparece 6 actualizaciones y aparece
  pegado al rival en la 7.ª). Previas (`_33`, `_36`): 1 → 0x2B; 2 → 0x2B y 0x2D (aparece detrás del rival); 3 → 0x2B
  y 0x2E (aparece en el camino del rival, el plazo del ataque por delante); 4 → paso de desvanecimiento 0x21 / 0x22;
  5 / 8 → 0x2B y 0x2F / 0x30 (se desliza en 4 actualizaciones a un punto a -35° / -70° sobre la posición prevista del
  rival); 6 → carrera 0x31 (anim 0xD hasta que el encuentro está más cerca que el plazo); 7 → salto atrás 0x32 (anim
  0x28, a media animación). El plazo (`BtlAct_PlayAttackPart`): la longitud de la primera parte a su ritmo más la
  mitad de la primera ventana de golpe de la última, en actualizaciones, calculado al cargar el personaje. La previa 9
  (0x2C) no la usa ninguna fila. Las filas con manejador propio (`_38`): 0x92 / 0xAB / 0x9B, dash 0x197 con el
  ataque por contacto del cuerpo (flag 0x4F) y golpe 0x198; 0x99, dash 0x19 hacia el rival y golpe 0x1A; 0x95,
  diez ki blasts. El remate 0x63 (anim 0x19C) con el golpe conectado pone en cola 0x93 (cabeceo de
  lanzamiento del registro 0x86 de 10° o más) o 0xA3, las dos tras la carrera 0x31, corte 0.9. El combo vuelve a
  la segunda mitad (6.º golpe) cuando el último golpe tenía el flag 0x200 del
  registro (golpe cargado débil, remates...) y □ llega antes de volver a neutral.
  Otras entradas (`_27`), todas con el golpe conectado y no parado, y cada ataque con su estado del rival y su entrada:
  - remates (`BtlAct_RushFinishHandler`, animaciones 0x46 / 0x49 / 0x58 / 0x5B / 0x92): 0x5F → 0x80 / 0x70; 0x60 →
    0x7E / 0x74; 0x61 (con la carga llena) → 0x73 / 0x96; 0x62 → 0x82; 0x64 → 0x99 / 0x85; 0x65 → 0x99 / 0x84; corte
    0.4 (□ / □ mantenido para el combo / golpe cargado lo sustituyen, corte 0.6). El remate 0x5E (anim 0x43) no
    encadena el combo: con el rival lanzado (0xCE), ✕ (condición 42) pone en cola el dash de persecución 0x34, con
    corte en (fotograma del golpe + 20) / largo entre 0.2 y 0.8 (`_28`);
  - patada del dash (`BtlAct_FlyingKickHandler`, anim 0x6D): 0x87 (↓ + △) / 0x77 (△) con el rival en 0xC6, corte 0.4;
  - dash circular (`BtlAct_CircleDashHandler`): cerca y detrás, △ → 0x90 en el acto (y su siguiente 0x91, sin entrada);
  - dash de persecución 0x34 (`_28`): △ → 0x9C en el acto, sin condición de distancia;
  - combo rápido 0x46 (`_30`): △ → 0xAC en Max Power con la habilidad 52, si no 0x9D;
  - siguientes con el flag 8 de la fila (en los datos, la 0x9C): □ → combo rápido 0x46.
  Movimiento (`BtlAct_AttackHandler` fase 1, `_28`): con velocidad en el registro, hacia el rival en rumbo y cabeceo
  sin límite de aceleración; sin ella, sin girar frenando a 100 km/h; al conectar, a 0; parado, frenando y a 0 si topa.
- **Dash de persecución 0x34** (`BtlAct_RushDashHandler`, `_28`): anims 0x23 (0.15) → 0x24 en bucle → 0x25 (0.1 s)
  al topar con el rival → neutral. Hacia el rival en rumbo y cabeceo a 1800 km/h; con el bit 20 de los flags del
  parámetro (c2, c15, c16), oculto e invulnerable a 2200 km/h desde la segunda actualización. □ → combo rápido 0x46
  (`_30`); ✕ otra vez (condición 93) → agarre 0xB5 (`_31`), la última petición.
- **Combo rápido 0x46** (`BtlAct_RushRapidHandler`, `_30`): cada □ (condición 52) es el golpe siguiente, anims
  0x3C..0x40 (contador +0xD64, a 0 al entrar desde otra acción), con la velocidad de salida de los registros
  0x4E..0x52; 0x3C..0x3F a triple velocidad y reposo 0x26 (fundido 0.3, luego 0xB); 0x40 a 1.5 hasta su golpe. Siempre
  en vuelo, hacia el rival en horizontal frenando a 100 km/h. Cerca, corte común 0x1A (el juego elige 0x1A / 0x1B por
  el lado de la cámara). Lo pedido (otra 0x46, o △ → 0xAC / 0x9D) sale solo con el golpe conectado.
- **Burla 0x43** (`BtlAct_NeutralHandler` / `BtlAct_Action43`): más de 90 actualizaciones (3 s) en neutral sin
  entrada, una vez por miembro (+0xA0) y no con el rival K.O.: anim 0x185 entera, sin poder cancelarla.
- **Carga de ki** (0x37, L2 mantenido): 0x34 → 0x35 en bucle; **solo en el bucle** suma por actualización
  `BtlParam_GetRateA` = max(parámetro +0x30 / 30, 200). Soltar L2 = neutral directamente. **Corregido**: el port ponía
  0x36 al soltar; 0x36 es la animación de Max Power lleno (no hay Max Power en el test). Rumbo quieto.
- **Objetivo y Z-Search 0x36** (`BtlChar_UpdateLockOn`, `src/battle/btl_char_flag.c`; `BtlAct_SearchHandler`,
  `src/battle/btl_act_c.c`; `_43`): el juego quita el flag 5 (objetivo fijado) con el flag 0xB2 (el rival en el
  desvanecimiento de su habilidad de teletransporte, su flag 0x26) y al agarrado (`BtlHit_CheckGrab`; también a la
  víctima de una Ultimate de rush lejos, `BtlColl_ApplyRushHit`, sin portar); cerca (flag 0x13) lo vuelve a poner
  solo. Lejos, en neutral,
  la máscara 0x200000 de `BtlDecide_Main` pide 0x36: 0x17F (tipos de búsqueda 2..4) o 0x17E en bucle, quieto; la
  ventana (medio ángulo y alcance, desde 0.5 rad / 500) crece en cada actualización según el tipo del parámetro
  (+0x58: `BtlParam_GetTypeValueA` / `B`, hasta pi y 1000000) y, con el rival dentro (a menos del medio ángulo del
  frente y más cerca que alcance × (0.15 + 0.85 × (1 − ángulo / pi)); nunca con 0xB2), fija el objetivo, gira hacia
  él al instante y pasa a 0xB. Mientras busca decide con `BtlDecide_Main(0x481FEB)` (andar, dash, salto, carga,
  guardia, subir / bajar, dash dragón, transformación) y `BtlDecide_Attack(3)` (combo, golpe cargado). Con el tipo 0
  (c0, c1, c2, c14 y c15; c16 es tipo 1) y el rival justo detrás llega a pi en 117 actualizaciones (3.9 s). En el
  test, R sigue fijando y soltando a mano (soltarlo con R no busca).

### 1.3 Ataques (verificado salvo lo marcado)

- **Bits de comando** (`BtlInput_BuildCommands`): toque de □ = soltado < 7 actualizaciones tras pulsar (52);
  mantener □ exactamente 6 (53..57); doble toque de X sin dirección < 7 (92). **Ki blast = toque de △ al soltar**
  (89: < 7 actualizaciones, sin L2 ni □ mantenidos); **ki blast cargado = △ mantenido exactamente 6** (90, igual
  sin L2 ni □); los remates usan △ pulsado (66, 77, 78).
- **Combo** (0x44, □ toque): 0x37 + paso, 10 pasos en dos mitades de 5 (+0xD60, flag 0x86); la acción pedida
  durante un golpe sale al acabar su animación; tras el golpe, cola de reposo (0 / 0x26). El quinto y el décimo
  solo encadenan si conectaron. El paso vuelve a 0 cuando la acción no levanta el flag 0x88.
- **Golpe cargado** (0x47..0x4C, □ mantenido 6): ↑ 0x47, ↓ 0x48, ← 0x49, → 0x4A, sin dirección 0x4B (primera mitad
  del combo) / 0x4C. Preparación (paso = ritmo de carga × 2) → carga (`max(1.5 / ritmo, 0.75)` s) → golpe. Carga
  +ritmo / 22.5 por actualización; soltar justo al completarse (+0xD84 == 1) = **carga perfecta**: desaparece y va
  al rival a 3500 km/h (2.ª a 6.ª actualización). Se acerca a 50 km/h girando 1.8° con objetivo fijado.
- **Remates** (△ durante el combo): sin dirección, el del paso (`BtlParam_GetUnk84((+0xD60 + 4) % 5)`: 0x60, 0x61,
  0x62, 0x63, 0x66, 0x64/0x65 alternos); ↑ + △ 0x5E y ↓ + △ 0x5F si el personaje los tiene (flags2 0x800 / 0x1000).
  Preparación → carga mientras △ siga mantenido → golpe.
- **Golpe en picado** (0x59, □ mientras sube: `BtlAct_LiftStrikeHandler`): 0x6E → 0x6F (mientras □ siga) → 0x70;
  sale del vuelo; con objetivo fijado y el rival dentro del ángulo +0x58, rumbo y cabeceo hacia él (entre -81° y
  -27°), si no -36°; velocidad tipo 4 con 100 km/h de aceleración; el golpe frena y cae. Si conecta: combo pasado el
  60 % o remate 0x5F pasado el 30 % (flags2 0x400000 + △).
- **Patada del dash** (0x58, □ durante el dash): 0x6B → 0x6C (mientras □ siga) → 0x6D; persigue al rival si
  empezó dentro del ángulo +0x58.
- **Agarre** (0xB4, doble toque de X cerca; 0xB5 desde el dash de persecución, girando hacia el rival): 0x94 → 0x95
  → 0xB; agarra en la ventana de golpe de la 0x94. 0x9D solo si el defensor rompe el agarre (flag 0x7A,
  `BtlHit_CheckThrowBreak`), que el muñeco no hace (`_31`; antes, 0x9D si no llegaba). Con el flag 0x200 del
  parámetro (+0x10) el agarre que conecta pasa al **lanzamiento en picado 0xBB** (`BtlAct_SlamThrow`,
  `src/battle/btl_act_h_b.c`; `_43`): 0x96 (corte propio 7) → 0x99 en bucle (corte 8) bajando a 1500 km/h con el
  rival pegado (0xBC, `BtlAct_SlamThrown`: 0x97 → 0x9A), hasta el suelo, la actualización 91 o el rival suelto →
  0x98 → 0xB; el rival, suelto, cae a 1500 km/h, 0x9B en el suelo y 0xDE con la sacudida (3, 0.4 s). Necesita la
  reacción 37 en el registro del agarre (0x55). Ningún personaje exportado lleva el flag (ni sus animaciones
  0x99 / 0x9A / 0x9B).
- **Pasos** (cerca y con objetivo fijado, X pulsado + ↓ / ← / →: 0x1B / 0x1C / 0x1D): 0x1C..0x1E (0x28..0x2A en el
  aire); se mueven del 10 % al 60 % (tipo 0xB atrás, 0xC a los lados limitado a un cuarto de vuelta). **Paso
  adelante** (X + ↑, flags2 bit 0): 0x1B a la velocidad tipo 0xA hasta el 70 %; □ / □ mantenido / △ (↑ + △, ↓ + △:
  remates de las listas de `BtlParam_GetUnk8A`, con la acción 0x40 delante si el valor es impar) salen pasado el 50 %
  (`_32`). **Paso adelante 0x1F** (`_32`): ✕ en el 5.º golpe conectado con flags2 & 2; △ → remate (↑ 0x5E, ↓ 0x5F,
  sin dirección la lista de `Unk8A(3)`) y □ / ↑ + □ / ↓ + □ → ataques de tabla 0x8F / 0x8D / 0x8E, pasado el 30 %.
- **Previa del remate 0x40** (`BtlAct_Action40`, `_32`): anim 0xDE, quieta; pasado el 60 % sale el remate en cola.
- **Paso de desvanecimiento** (durante el combo, O pulsado + dirección, flags2 bit 3, ki ≥ 10000): 0x20..0x23,
  anim 0xF6, cuesta 10000 de ki; 5 actualizaciones rápidas (tipo 0x12) alrededor del rival.
- **Ki blast** (0xAE): 0x71 / 0x72 alternas; coste del registro 0; sale en el evento 4 de la animación; serie
  limitada por +0x80 y reiniciada tras 30 actualizaciones; dispersión, persecución y radio (+0x28) del registro;
  como mucho +0x80 ki blasts normales vivos (`BtlMove_CanFireBlast(0)`).
- **Ki blast cargado** (0xAF, `BtlAct_ChargedKiBlastHandler`; △ mantenido 6 actualizaciones, también en cola durante
  un 0xAE): 0x7B (fundido 0.15) -> 0x7C mientras △ siga mantenido -> 0x7D al soltar o al acabarse 0x7C, sin fundido.
  La carga es el progreso de 0x7C al soltar (+0xDEC): < 0.3 registro 1, < 0.9 registro 2, si no 3
  (`BtlKiBlast_GetCurrentKind`); paga el ki de ese registro al empezar 0x7D y dispara en su evento 4. Requisitos
  (`BtlDecide_Attack` 0x8): ki para el registro 3, serie por debajo de +0x80 y menos cargados vivos que +0x82 (1 en
  los datos). Al golpear usa su registro (Goku: reacción 4 / 7 / 15, daño 500 / 900 / 1300).
- **Ki blasts del dash** (0xB0 / 0xB1, `BtlAct_DashKiBlastHandler` / `DashChargedKiBlastHandler`; flags2 bit 0x10, los
  seis personajes): △ toque / △ mantenido 6 durante el dash (no en su frenada 0xE). Animación por hacia dónde mira
  respecto a la cámara (`BtlUtil_AngleToSector`): de frente o de espaldas 0x77 / 0x84, a la izquierda 0x78 / 0x87,
  a la derecha 0x79 / 0x8A (las laterales disparan a 90° del avance). Sigue moviéndose: de frente y con objetivo
  fijado guía hacia el rival (`BtlMove_SteerAtOpponent`(tipo 4, 9°, 0, 54° × cercanía, 0, 54°), 200 km/h de
  aceleración, pasa a vuelo); si no, como el dash. Registros 4 / 5..7 (Goku: ki 4560; cargados 3000 / 4000 / 5000).
  0xB0 paga al entrar, 0xB1 al disparar; pasado el 50 % de 0xB0 otro △ queda en cola; al acabar, otra vez el dash.
- **Ki blasts del salto** (0xB2 / 0xB3, `BtlAct_KiBlastB2` / `KiBlastChargeB3`): △ toque / mantenido en el despegue,
  en el aire (no al aterrizar) y subiendo. 0x7A / 0x8D -> 0x8E -> 0x8F; se queda quieto en el aire
  (`BtlMove_BrakeVertical`) y apunta hacia abajo: con objetivo fijado al rival entre 18° y 45° bajo el horizonte,
  sin él 45° por delante. Registros 8 / 9..11. Al acabar: en vuelo a neutral, si no cae (0x11).
- **Golpe en picado desde el salto** (0x59): □ pulsado en el despegue o en el aire (condición 64, `BtlDecide_Attack`
  0x10000 de `BtlAct_JumpStartHandler` / `JumpAirHandler`), como ya salía subiendo.
- **Técnicas** (ranuras 2..4): ver `Docs/habilidades/LANZAMIENTO_HABILIDADES.md`.
- **Técnicas cargables** (tipo 2 → 0x10F..0x111, `BtlAct_SuperChargeHandler`; en los datos, la ranura 2 de c0 y c2):
  L + △ empieza la técnica; mientras △ siga mantenido, carga (llena en la mitad de `chargeLimit`, 1 s en los datos).
  Soltar △ dispara en la actualización siguiente; al llegar a `chargeLimit` (2 s) dispara sola. Daño × (1 + carga ×
  (`chargeScale` − 1)) y +1/10 si se suelta con la carga llena (flag 0x9C).
- **Técnicas de rush con secuencia** (tipo 4 / 5 → acciones 0x11B..0x11D, 6 recto → 0x11E..0x120, 10 en el sitio →
  0x121..0x123; p. ej. Meteor Smash; `btl_act_f.c`): animaciones del bloque de la ranura (0x105 + (ranura - 2) ·
  0x22): +0 → +1 quietos (hit-stop de nivel 2) → +2 arranque → +3 bucle guiado hacia el rival
  (`BtlMove_SteerAtOpponent` con los giros +0x80[2..3] / +0x90[2..3] × cercanía) a la velocidad `rushSpeed` (+0x1FC).
  El bucle acaba (+6) tras 16 actualizaciones por debajo de 100 km/h, tras `shotTime` × 30 actualizaciones o sin
  objetivo fijado. Paga la mitad del ki al empezar. **Si conecta** (flag 0x72): secuencia
  (`BtlAct_SuperRushSequenceHandler`): el atacante encadena +0x17, +0x18... (`steps`, +0x159, como mucho 5) quieto
  y el rival +0x1C... colocados uno respecto al otro (`BtlChar_RequestPlaceRelative`); paga la otra mitad del ki; al
  acabar, neutral (`BtlSuper_Finish`). Tipo 10: +2 avanzando a 100 km/h con el golpe en su segunda mitad, luego +6.

## 2. Qué hace el test (Logic/src/combate/batalla.rs)

Una versión reducida de esa máquina de acciones con las mismas acciones, animaciones, capas, velocidades,
aceleraciones, giros, alturas, gastos de ki y ventanas de entrada, leídos del parámetro de cada forma
(`assets/c<pers>_param.bin`: parámetros +0x000, ki blasts +0x100, movimiento +0x3C0). La cámara es la del juego
(`camara_juego.rs`). El oponente es un muñeco quieto: no recibe daño ni reacciona.

### Controles (PSP)

Asignación oficial del proyecto: [`../controles_psp.md`](../controles_psp.md).

| PSP | Original (PS2) | En el test |
|---|---|---|
| Stick | stick izquierdo | moverse (relativo a la cámara) |
| X mantenido | X | dash (lejos del rival) |
| X + ↓ / ← / → (cerca) | X + dirección | pasos atrás / izquierda / derecha; X + ↑ o X solo = paso adelante (si el personaje lo tiene) |
| X X (doble toque, cerca) | X X | agarre |
| L + X (con / sin dirección) | L2 + X | dash dragón / dash dirigido al rival (ki ≥ 1000) |
| L + X sin dirección durante el dash dirigido | L2 + X | dash circular hasta la espalda del rival (ki ≥ 10000, lejos) |
| □ (+ dirección) a la espalda tras el dash circular | □ | golpe del dash circular 0x6B..0x6E |
| O mantenido | O | guardia (↑ / ↓: posturas) |
| O mantenido + △ | O + △ | postura de contraataque 0x67 (anim 0xF7, gasta ki); el combo del oponente contra ella (resultado 4 de +0x2A) da su contraataque: 0x6A o un ataque 0x9E..0xA1 según +0x88 |
| O (sin dirección) durante el combo / el paso adelante 0x1E | O | postura 0x68 / 0x69 (la misma postura; con +0x89 a 5, la 0x69 es la acción 0x40) |
| O + dirección durante el combo | O + dirección | paso de desvanecimiento (si el personaje lo tiene, 10000 de ki) |
| □ toque | □ | combo |
| □ mantenido | □ mantenido | golpe cargado (dirección elige el golpe; soltar justo al cargarse = carga perfecta) |
| □ durante el dash | □ | patada del dash |
| □ en el salto o mientras sube (cruceta ↑) | □ (con R1 al subir) | golpe en picado (0x59): sale del vuelo hacia el rival |
| △ toque | △ | ki blast (sale al soltar, como el original) |
| △ mantenido | △ mantenido | ki blast cargado (soltar dispara; más tiempo = más carga) |
| △ (toque / mantenido) durante el dash | △ | ki blast del dash (normal / cargado); sigue el dash |
| △ (toque / mantenido) en el salto o subiendo | △ | ki blast hacia abajo (normal / cargado) |
| △ durante el combo | △ | remate (↑ / ↓ + △: remates especiales si el personaje los tiene) |
| L mantenido | L2 | cargar ki; **L + botón** = técnicas: L+O / L+↑+O habilidades (Blast 1, acciones 0xFD..0x102), L+△ / L+↑+△ Blast 2, L+↓+△ Ultimate |
| Cruceta ↑ | R1 | en el suelo: salto (mantener: pasa a vuelo); en vuelo: subir |
| Cruceta ↓ | R2 | en vuelo: bajar |
| L + pulsar ↑ / ↓ | R1 / R2 doble toque | subida / bajada rápida (gasta ki) |
| R | L1 | fijar / soltar objetivo |
| SELECT | R3 | transformación secuencial; stick ←/↑/→ + SELECT = destino 0/1/2; stick ↓ + SELECT = forma base. Acción 0xEC / 0xED con el tiempo del resto parado (ver CAMBIOS.md, _05) |
| Cruceta ← / → | — | **sin uso**: las órdenes al compañero eran de Tag Team; este juego no tiene combates por parejas |
| START | — | volver al menú |
| Stick (girarlo) en el choque de golpes 0xFA | stick izquierdo (BTLC_DIR_P) | cada dirección nueva suma un golpe al choque (modo agresivo, `_46`) |
| O / X / △ / □ en el choque C 0xFC | el botón pedido (botones físicos) | el botón del aviso da el punto; otro o ninguno, al oponente (`_46`) |

### No incluido / pendiente (aproximaciones marcadas en el código)

- **Cámara de la secuencia de rush**: sigue al pecho dibujado (aproximación). En el juego la pareja se coloca en un
  punto del escenario más el desplazamiento de cada paso (`BtlChar_RequestPlaceRelative`, tablas `place[]` de los
  archivos del personaje, no exportadas) y la cámara probablemente es una animación de cámara del personaje
  (`ChrCam_UpdateDemo`, flags 0xD7..0xD9); falta encontrar quién levanta esos flags.
- **Secuencia de rush**: solo el lado del atacante (el muñeco no tiene modelo ni animaciones +0x1C...); sin la
  colocación relativa de la pareja, sin cambio de modelo de algunas técnicas (objeto compañero, variante dañada), sin
  el reparto del daño por eventos (aviso con el daño total al conectar). Conecta si el muñeco está a menos de 1.3.
  Técnica de agarre dirigida por el jugador (tipo 8, 0x124) y choque de rushes: pendientes.

- **Golpes contra el rival**: un golpe conecta si, en un cuadro con una ventana de golpe abierta (`BOBJ_EV_HIT_BEGIN`
  .. `BOBJ_EV_HIT_END`) que aún no tocó (flag 0x60), los volúmenes de ataque de la pose de ese fotograma tocan el
  cuerpo del rival (`BtlBodyHit_Test`, `_34`; sin cuerpo cargado, a menos de 1.4 del mundo) y el rival está a menos
  de 90° del frente (o el registro lleva el flag 8). La última ventana cerrada sin tocar levanta el 0x5C
  (`BtlHit_BeginFrame`). El jugador no atraviesa al rival: `BtlMove_PushOut` (`_34`).
- **Lanzamiento de los golpes**: `BtlAtk_GetLaunchSpeed` sale del registro de ataque (objeto + 0x920, miembro 0x12).
  Con un `c<pers>_param.bin` de 10000 bytes (exportador de `Scripts/propuestas/`, ver
  `PROPUESTA_REGISTROS_ATAQUE.md`) se usa el del juego: combo (registros 0, 2..10), golpe cargado (0x13..0x21,
  0x67..0x6B con la carga perfecta) y remates, con la frenada de 100 km/h por actualización; sin la escala de la
  estadística de velocidad (`BtlStat_GetSpeedScale`). Con el archivo de 2176 bytes sigue la aproximación (velocidad del
  dash, sin pasar de 1.3 del rival).
- **Velocidad de animación de los ataques por tabla** (`atk->rate × 2`, acciones 0x70..0xAD) y la tasa de objeto
  (`BtlAnim_SetObjRate`): pendientes del registro de ataque.
- Ataques por tabla 0x7B / 0x7C tras el quinto golpe del combo: aproximados (□ tras el 40 % sigue a la segunda mitad).
- Sin implementar todavía (lista completa en `FALTANTES_COMBATE.md`): desaparecer detrás del rival 0x24, ataques
  0x67..0x6A, el ataque de tabla 0x90 del dash circular (necesita la tabla del roster), Z-Burst 0x35.
- Carga de ki: sin el empuje hacia abajo de `BtlAct_PushDir`.
- Gasto de ki de dashes y vuelo rápido sin las habilidades que lo reducen (0x25..0x27).
- `chr->unkFF0` (duración 0.35 / 0.5 s de algunos arranques de vuelo) sin identificar.
- Cerca (flag 0x13): `BtlChar_UpdateLockOn` / `BtlChar_GetSpacing` (alturas + 30, + 40 si ya estaba cerca). El juego
  además fija el objetivo al estar cerca; el test lo deja en R. `BtlMove_IsBlockedByOpponent` aproximado (a menos
  de 1.0 avanzando hacia el rival).
- Secuencia de rush: la colocación de cada paso es el punto donde conectó (faltan las tablas `place[]` por escenario).
- Habilidades: sin barras de Blast, estadísticas, vida, Max Power ni el contraataque de Wild Sense (necesita rival).

### Modo agresivo (oponente con IA, `Logic/src/combate/cpu.rs`, `_39`)

- **Cómo lucha**: con otra `Batalla` igual que la del jugador (combate espejo) y una entrada virtual por paso de
  60 Hz, como el juego (`BtlAi_SendInput` escribe el mando virtual del luchador, chr + 0x1278). Lo que su batalla sabe
  del jugador se lo da `Cpu::preparar` (como `bat.opp` / `bat.rival_*` en `main.rs`); su animación se abre en el
  búfer del rival (capa 2) con longitud, eventos de golpe, ventanas y raíz, y el rival copia de ella posición,
  animación y barras (`Rival::luchar`, `RAccion::Luchando`; `Guardia` si está en guardia).
- **IA provisional** (no es la del juego: `BtlAiMgr_Update` / `AiThink_Think` / `BtlAi_RunSeq` leen tablas de reglas
  de `gCommonRes` sin descompilar): planes acercarse (dash lejos de 8.0, que suelta para frenar si se desvía más de
  ~30°), combo de 2..5 toques de □ cada 20 pasos (5 pasos cada toque) con remate de △ el 45 % de las veces (solo en
  `Accion::Rush`), guardia de 40..80 pasos, esperar, golpe cargado; se cubre el 40 % de las veces que el jugador
  empieza un golpe a menos de 3.0; espera mientras el jugador está en el suelo o sin vida.
- **Golpes**: los del jugador al rival como en el pasivo; cualquier cambio de estado o animación nueva del rival lo
  pasa a su máquina de reacciones (`Cpu::vigilar`) hasta que queda libre (`Cpu::recuperar`). Los del oponente al
  jugador van a `Cpu::jug` (otra máquina de reacciones de `rival::Rival` con la vida del jugador): el jugador queda en
  `Accion::Reaccion` copiándola (`colocar_reaccion`, raíz con `raiz_reaccion`) y vuelve con `retomar`.
- **Orden en el paso** (`main.rs` y simulador): jugador (`bat.paso`) -> oponente (si lo mueve la IA) -> golpes
  cruzados (`BtlHit_ResolveTrades`: prioridad +0x26 del registro) -> golpes del jugador -> golpes del oponente ->
  reacción del jugador -> animación del jugador -> rival (`vigilar`; su máquina de reacciones si no lo movió la IA)
  -> escenario -> `recuperar`.
- **Falta**: choque de rushes (`BtlHit_CheckClash` / acción 0xFA), Z counters y esquivas a tiempo, técnicas, ki blasts
  con proyectil y transformaciones del oponente, el held flag 0x5D de los golpes cruzados.

## 3. Pruebas

```powershell
.\probar_ppsspp.ps1 -Teclas "{DOWN} {DOWN} {DOWN} z z espera:800 i:1200! l:1200! i+z:1500! w:2000! x:1200!" -Salida "b.png"
```
`i j k l` = stick, `a` = □, `s` = △, `w` = R, `{SPACE}` = START; `tecla:ms!` captura mientras se mantiene.
Resultados (PPSSPP, Goku (Mid)): `salida/prueba_batalla.png`, `salida/prueba_batalla_2.png`. 60 FPS; pose
~1 ms con una capa, ~1.9 ms con la capa lateral.
