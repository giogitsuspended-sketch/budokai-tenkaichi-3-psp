# Movimientos de combate: incorporados, fidelidad y faltantes (batalla 1 contra 1) — 02-12-2026

> **Aviso (25-12-2026, Claude): esta lista es del 02-12-2026 y gran parte ya está hecha.** Lo comparado con la PS2 está en `BT3_COMBAT_QA.md` y lo hecho después, en
> `CAMBIOS.md`. Lo que falta de verdad: habilidades de los Z-Items, fusión (0xF1 / 0xF2), guiones de la historia, repeticiones, y el rastro de las técnicas
> sobre el agua. Se conserva por sus notas de la descompilación.

Revisión contra el código actual (`Logic/src/combate/batalla.rs`, `rival.rs`, `main.rs`, RemakePSPAlpha_19), no contra
la documentación anterior (la versión del 01-12-2026 daba como pendientes cosas ya hechas: Max Power, golpe cargado a
tope, Dragon Smash, Vanishing Attack, Giant Throw y el lanzamiento del agarre).

Fuentes del juego: tabla de decisión entrada → acción (`include/battle/btl_act_i.h`), handlers `src/battle/btl_act_*.c`
y la lista de comandos del propio juego (`BT3Assets/listas_comandos`, 52/52 comandos confirmados contra el código).

Fidelidad: **Alta** = sale de la descompilación con los datos del disco; **Media** = funciona, con aproximaciones o
sin comprobar en pantalla.

## Limitaciones que afectan a todos los ataques cuerpo a cuerpo

1. **El golpe acierta por contacto de volúmenes desde el `_34`** (`BtlBodyHit_Test` con la pose del fotograma, en cada
   cuadro de las ventanas de golpe, flags 0x60 / 0x5C, 90° del frente o flag 8; `ALCANCE` = 1.4 solo sin cuerpo
   cargado). Falta el resto de `BtlHit_TestHit` (esquivas, armadura, repeler y guardia por volumen: hoy el rival las
   decide por su estado) y el flag 0x65. Cadena completa: `VOLUMENES_GOLPE.md`.
2. **El rival del modo pasivo es un muñeco sin IA**: reacciona a los golpes o se queda en guardia (opción del menú de
   test). El del modo agresivo usa la IA del juego desde el `_45` (abajo, "IA del oponente").
3. **El jugador no recibe daño**: su vida en el HUD va siempre llena (`main.rs`, `hud::Valores` del lado 0).
4. **Movimiento de raíz solo en x / z**, separación fija de 0.9 con el rival (el juego: `BtlMove_PushOut`) y sin la
   escala de la estadística de velocidad (`BtlStat_GetSpeedScale`).

## Incorporados

| Movimiento | Acción | Fidelidad | Qué le falta / qué se aproxima |
|---|---|---|---|
| Andar, andar cerca, dash con media vuelta y bono | 0xD, 0xE, 0xF | Alta | En el original X sin dirección ya hace el dash (el port pide X + dirección, decisión del usuario); estar cerca no fija el objetivo solo |
| Salto, subir / bajar, subida / bajada rápida | 0x10..0x18 | Alta | — |
| Dragon Dash y dash dirigido | 0x1A / 0x19 | Alta | Sin las habilidades que reducen el gasto de ki (0x25..0x27) |
| Pasos, Step-In, pasos de desvanecimiento | 0x1B..0x23 | Alta | Desde el `_32`, la 0x1F y los remates del Step-In (listas de `BtlParam_GetUnk8A`, con la previa 0x40); sin el ○ → postura 0x68 |
| Guardia y posturas | 0x38 | Media | El jugador no recibe golpes: su guardia nunca se pone a prueba |
| Carga de ki y **Max Power** (barra, modo, gasto de un stock, desgaste por `+0x54`) | 0x37 / 0x36 | Alta | Sin el empuje hacia abajo de `BtlAct_PushDir` |
| Combo de 10 golpes | 0x44 | Alta | Con `comun_ataques.bin` (desde el `_26`): □ en el 5.º golpe → ataque de tabla 0x7B (0x7C arriba: sin el techo del escenario, siempre 0x7B) y sus siguientes; la segunda mitad sale del flag 0x86 (registros con 0x200, p. ej. el golpe cargado débil). Sin la tabla, la aproximación anterior |
| Golpe cargado y carga perfecta | 0x47..0x4C | Alta | Acierto por distancia |
| Golpe cargado a tope (Full Power Smash / Hyper Smash) | 0x4D..0x52 | Media | Implementado (Max Power + habilidad flags3 0x200 + cerca), **sin probar en pantalla** |
| Dragon Smash (golpe cargado desde el dash dirigido) | 0x53..0x57 | Media | Parada contra el rival aproximada (distancia < 1.0) |
| Vanishing Attack (persecución con △ tras mandar al rival volando) | 0x5A..0x5D | Media | Reaparición aproximada: 10 actualizaciones por delante en la trayectoria del rival + radio 0.9 (`BtlMove_WarpAheadOfOpponent`) |
| Persecución con dash dirigido (X con el rival volando) | 0x19 | Alta | Límites +0x70 / +0x72 en Max Power |
| Dash circular y su golpe | 0x33 / 0x6B..0x6F | Media | Desde el dash dirigido (L + X otra vez sin dirección); `BtlMove_CircleOpponent` portado; el ataque de tabla 0x90 (△ al llegar) desde el `_27`; sin la inclinación del modelo; **sin probar en pantalla** (desde el `_22`) |
| Remates (Heavy Finish, Kiai Cannon, Lift Strike...) | 0x5E..0x66 | Alta | — |
| Dash de persecución (✕ tras el remate ↑ + △ con el rival lanzado) y su ataque 0x9C (△) | 0x34 | Alta | Desde el `_28`, probado en PPSSPP; □ → combo rápido 0x46 desde el `_30`; ✕ → agarre 0xB5 desde el `_31`; sin sonido, efectos ni vibración |
| Combo rápido (□ en el dash de persecución o tras el 0x9C) y sus ataques 0xAC / 0x9D (△) | 0x46 | Alta | Desde el `_30`, probado en PPSSPP; corte de cámara siempre 0x1A (sin el lado de la cámara); sin sonido ni voz |
| Patada del dash, golpe en picado | 0x58 / 0x59 | Alta | — |
| Ki blasts: normal, cargado, del dash, del salto | 0xAE..0xB3 | Alta | Dibujados como esferas; sin las variantes de cabeceo de 0xAE (`BtlAct_SetPitchMotion`) ni el flag 0x31 |
| Agarre y lanzamiento normal | 0xB4 / 0xB7 | Media | La pareja unida por los nodos de agarre se aproxima (rival delante del que lanza) |
| Giant Throw (↑ + △ cerca) | 0xB6 / 0xB9 | Media | Igual que el agarre; sin corte de cámara, como el juego (`BtlAct_Throw` solo pide el 7 / 8 en 0xB7) |
| Técnicas: rayos, Ultimate, rush con secuencia, rayos que agarran | 0x105..0x126 | Media | Todos sus golpes (`BtlSuper_GetHitCount`) con el daño de `BtlSuper_GetDamage` (desde el `_23`), pero aplicados juntos al alcanzar en vez de repartidos en el tiempo; la técnica sale como un proyectil; colocación `place[]` sin exportar; técnica de agarre tipo 8 (0x124) simplificada |
| Transformación | 0xEC / 0xED | Alta | También la del oponente con IA desde el `_46`. La entrada del jugador lleva ← / ↑ / → a la forma 1 / 2 / 3 del plantel sin mirar el destino de la ranura (+0x98) de la forma actual: desde c5, ← va a c4 sin coste (en el juego no hace nada); con Gohan (3 formas), → desde la base pide una forma que no existe y `main.rs` da la última sin pagar (`min(formas − 1)`). La CPU ya filtra su entrada (`cpu.rs::entrada_transformacion`) |
| Habilidades (Blast 1) | 0xFD..0x102 | Media | Sin estadísticas ni el contraataque de Wild Sense |
| Repelido por la guardia del rival | 0xCA | Alta | — |
| Reacciones del rival (tambaleos, lanzado, empujado, tumbado, levantarse, K.O.) | 0xC0..0xE1 | Alta | El K.O. no cierra el asalto (el rival vuelve a los 5 s) |
| Daño que recibe el rival (`BtlMember_Damage`) | — | Alta | Mitad con el flag de animación 0x800, escala del combo (desde el 6.º golpe seguido −3 % por golpe, mínimo 50 %), parámetro +0x7C (1.0 / 1.1), redondeo a múltiplo de 10; la guardia no cuenta en el combo y no puede matar. Sin la curva de la estadística 7 ni habilidades (desde el `_21`) |
| Barras del rival y estado sin ki | 0xEA | Alta | Ki y blast con los flags de animación 0x10000 / 0x20000; la guardia con el resultado 5 cuesta +0x08 del registro y el rush parado 20000; sin ki pasa a 0xEA (0xD4) hasta recuperar +0x2C. En el HUD (desde el `_20`) |
| Regeneración de ki / barra de blast por flags de animación | — | Alta | Flags 0x10000 / 0x20000 (sin las habilidades de regeneración) |
| Ki y medidor de carga por golpe (`BtlHit_ApplyHit`) | — | Alta | +0x0A ki y +0x10 medidor +0xD80 del registro por golpe que conecta (no en guardia); el medidor baja 400 por actualización y acelera los golpes cargados (`BtlAct_GetChargeRate`). Sin el suelo de 50000 de la habilidad potenciada 1 (desde el `_20`) |
| Habilidad 0x18 (flag 0x98) y atributo 0x200 | 0xFD..0x102 | Alta | 0x18: ki lleno y gasto de kiMax / duración por actualización sin regeneración ni ki por golpe; 0x200: ki lleno, Max Power 30000 y modo potenciado (desde el `_20`) |

## Faltan

### P1 — imprescindible para que se juegue como el original

| Mecánica | Entrada PS2 | Qué se necesita para que sea fiel |
|---|---|---|
| **Golpes contra el volumen** | — | Hecho en el `_34` (contacto de volúmenes con la pose del fotograma, 90° del frente, `BtlMove_PushOut`). Falta el flag 0x65 y el resto de `BtlHit_TestHit` (esquivas, armadura, repeler) |
| **Daño y reacciones del jugador** | — | Llevar al jugador lo que ya hace `rival.rs` (`BtlHit_ApplyHit`, 0xB8..0xE1, `BtlMember_Damage`) y su vida al HUD |
| **IA del rival** | — | Hecha en el `_45` (modo agresivo, `Logic/src/ia/`); lo que le falta, abajo en "IA del oponente" |
| **Max Power del rival** | — | Ki y blast del rival hechos en el `_20` (regeneración, coste de la guardia con el resultado 5 y del rush parado, estado sin ki 0xEA); falta su Max Power, que sale de cargar (necesita IA) |
| **Barra de blast por guardia / esquiva** | — | En el juego la barra de blast no sube por golpe (corregido en el `_20`): solo el flag de animación 0x20000 (ya hecho), el resultado de guardia 6 (+50000 al que para, `BtlHit_ApplyGuard`), desviar un ki blast (+5000, `BtlColl_TryDeflect`) y las esquivas con las habilidades 0x21 / 0x22. Necesita que el rival ataque |

### P2 — técnicas avanzadas (casi todas necesitan que el rival ataque)

| Mecánica | Entrada PS2 | Qué se necesita |
|---|---|---|
| **Z Counter** y **Counter-Z Counter** | ○ justo antes del golpe; ↑ + □ | **Hechos en el `_45`**: ventanas de `BtlMove_UpdateDefenseTimers` (+0x1068 con ○, +0x1070 con ↑ + □, +0x1078 con ○), `BtlHit_CheckDodge` (paso de desvanecimiento 0x20..0x22 por la dirección mantenida, esquiva pagada → 0x89..0x8C), guardia 8 de `BtlHit_CheckGuard` (0x39 y el ataque de esquiva; el atacante repelido) y `BtlHit_CheckArmor`, en los dos sentidos. Faltan: los contadores de esquivas de las habilidades (+0x1060 / +0x1064), los flags 0x56 / 0x57 y el camino de las animaciones con el flag 0x200000 de `BtlHit_CheckDodge`, `BtlHit_CheckRepel`, el flag 0x138 (ventanas de 4) y el adelanto real de 0x24 / 0x2B..0x2F |
| **Sonic Sway** (según las guías: ○ mantenido + △) | ○ + △ | La entrada de las guías es la condición 95 → 0x67 (postura `BtlAct_Action67to69`, hecha en el `_25`: anim 0xF7, gasta +0x4C / 30 por actualización). **Contraataque hecho en el `_40`** (con el oponente del modo agresivo): el golpe contra la postura (guardia de tipo 5, resultado +0x2A del registro a 4 → resultado 7 de `BtlHit_ApplyGuard`) levanta el flag 0x70 y la postura sigue con `BtlAct_GetChainAction(+0x88)` → 0x6A (`BtlAct_Action6A`) o el ataque 0x9E..0xA1; el atacante, repelido 0xCA. Los desvíos 0x3B / 0x3D (○ + lado con un ki blast llegando) son otra cosa. **Esquiva hecha en el `_45`**: con el flag 0x4E (10 primeros cuadros de 0x67 o la acción 0x41) y flags2 & 0x80, el golpe del combo de frente pasa al defensor a 0x41 (anims 0x193..0x195) y al atacante al combo automático 0x45 (resto del rush a triple velocidad, 2000 de ki en el primer golpe de cada animación); al acabar, 0x6A. Sin el sonido 0x1F ni el lado de la cámara (corte 0x11 siempre) |
| **Auto-Heavy Counter** | ○ durante el combo | **Hecho en el `_40`**: 0x68 (○ pulsado sin dirección, condición 96, en el combo: máscara 0x1000 de `BtlDecide_Attack`) y 0x69 (lo mismo en el paso adelante 0x1E, máscara 0x800) / la acción 0x40 si +0x89 == 5; la postura es la misma que la de 0x67 (contraataque con la entrada 1 de +0x88 para la 0x69). Falta la entrada desde el lanzamiento 0xCE (condición 48, ↑ + botón tras 8 actualizaciones: `BtlAct_LaunchedHandler`), que necesita el mando del que reacciona |
| **Desviar ki blasts** | ○ al llegar el blast | **0x3C hecho en el `_42`** (desde el paso adelante 0x1F con un ki blast cargado llegando; el ki blast sale devuelto). Faltan los desvíos 0x3B / 0x3D (flag 0x6B de `BtlColl_TryDeflect`, con la habilidad potenciada 0x80 o las guardias a tiempo) |
| **Guardias a tiempo** | ○ en el momento justo | 0x40 / 0x41 de `BtlHit_CheckGuard` |
| **Combos de seguimiento**: Dragon Tornado, Heavy Crush, Aerial Barrage, Tri-Attack, Sonic Impact, Raging Impact, Spiral Slash, Burst Meteo | lista del personaje | **Motor hecho en el `_26`** (`BtlDecide_QueueAttack`, `BtlAct_PrepareAttack`, `BtlAct_AttackHandler`, siguientes de `BtlAct_DecideAttackFollow` con el flag 4, la 0x2B delante): salen 0x7B / 0x7C → 0x7D, y desde el `_27` las listas de los remates (0x5F..0x65), la patada del dash (0x87 / 0x77) y el dash circular (0x90 → 0x91), y desde el `_28` la 0x9C del dash de persecución 0x34, y desde el `_30` la 0xAC / 0x9D del combo rápido 0x46 y el flag 8 de los siguientes, y desde el `_32` la 0x8F / 0x8D / 0x8E del paso adelante 0x1F, y desde el `_33` las previas 2 (0x2B y 0x2D) y 4 (0x21 / 0x22): 0x7E de la lista del 0x60. Faltan sus otras entradas (postura 0x67 → 0x9E..0xA1 con el flag 0x70, 0x93 / 0xA3 del 0x66), las previas 3 / 5 / 6 / 7 / 8 / 9 (0x2E, 0x2F, 0x30, 0x31, 0x32, 0x2C), los manejadores propios de 0x92 / 0x9B / 0xAB, 0x99 y 0x95, los flags 1 / 2 / 0x100 / 0x200 de los siguientes |
| **Lanzamientos con dirección** | dirección durante el agarre | La 0xBA (anim 0x189) ya estaba; **0xBE / 0xBF (arrastre hacia abajo) hechos en el `_42`** (reacción 49 del registro 0x93, el ataque 0x9B). **0xBB / 0xBC (lanzamiento en picado, `BtlAct_SlamThrow` / `SlamThrown`) hechos en el `_43`**: solo con el flag 0x200 del parámetro +0x10 y la reacción 37 en el registro 0x55, que no tiene ningún personaje exportado (probado en el simulador forzándolos). Sin portar: el reparto del daño por los eventos (`BtlActThrow_SetupDamage(1)`: el port lo quita al agarrar, como el lanzamiento normal), los límites del escenario y el agua, la acción 0xE6 del rival (cae, 0xD9) y el giro de entrada por la primera clave de la raíz |
| **Rush Clash** y **Beam Struggle** | girar el stick / botón pedido | **Choques B y C hechos en el `_46`** (`combate/choque.rs`, 0xFA..0xFC; ver CAMBIOS). Faltan: la entrada del C jugando (el flag 0x48 solo lo levanta la acción 6, `BtlAct_Action05`, que nada pide), los caminos del escenario del C (`BtlStage_GetPath`: aproximados con rectas al azar), cámara, voces, sonidos, efectos, hit-stop, el modelo oculto (flag 0xB), objetos Z, el nivel del modo historia (siempre 1) y el choque de golpes que empiece con el rush de una técnica ya conectado (el port arranca la secuencia en el mismo paso). **Choque A (Beam Struggle, 0x130..0x132)** sin portar: necesita el choque entre registros de efectos de técnica (`EftDet_ClashPass` + `EftHit_Clash`, eft_det_a.c:1135, que levanta el flag 0xAA en los dos), que el port no tiene (sus proyectiles solo prueban contra el rival), el efecto `EftStruggle`, `BtlAct_ClashStruggleHandler` / `ClashLostHandler` (btl_act_f.c:2975 / 3076, acción 0x104 con recarga del modelo dañado), `BtlClash_UpdateA` (btl_char_flag_clash.c:236) y el final con `BtlColl_StartThrow` para las técnicas que agarran |
| **Golpes de las técnicas en el tiempo** | — | Desde el `_23` se cuentan (shots × hitsB × hitsC) y cada uno pasa por `BtlMember_Damage`, pero llegan juntos: falta repartirlos por los eventos del rayo / disparos y la escala de las curvas de stats (filas 9 / 10 de `gBtlStatCurve`, hoy 1) |
| **Formas rápidas de las técnicas** | △ en el combo en Max Power | **Hechas en el `_41`** como remate de técnica (`BtlAct_QueueComboFinish`, flags 0x100 / 0x200 de los ataques de tabla y la máscara 0x100000 con la cadena de desvanecidos agotada): 0x115 / 0x116 (`BtlAct_SuperQuickBeamHandler`: inicio de 0.1 s directo al disparo, sin carga ni coste, 30 % del daño con el flag 0xA4, sin el corte de cámara). Faltan: los valores 3..5 de +0x8F (con 0x2B y 0x2E delante), las ranuras de tipo 8 (0x127 / 0x128), el ajuste del disparo a 0.1 s (`BtlSuper_FitAnimToEvent`) y el flag 0x9C de los rayos normales (+10 %, entrada 0x6F con el aviso de botones de `promptRows`, sin exportar). Las cargables 0x10F..0x111 están desde el `_24` |

### P3 — completar

| Mecánica | Entrada PS2 | Qué se necesita |
|---|---|---|
| Z-Burst Dash | ○ + dirección en Max Power | **Hecho en el `_42`** (0x35, `BtlAct_VanishDashHandler`); necesita flags3 & 8, que no tiene ningún personaje exportado |
| Z-Search | — | **Hecho en el `_43`** (0x36, `BtlAct_SearchHandler`, y la parte del objetivo de `BtlChar_UpdateLockOn`, `btl_char_flag.c`): se pierde con el flag 0xB2 (teletransporte de la habilidad del rival) y al agarrado; cerca vuelve solo; lejos, en neutral, la búsqueda con la ventana por tipo (+0x58). R sigue siendo el fijar / soltar a mano del test. Sin portar: la habilidad 0x6B (dobla la ventana), el bit 7 del rival (×0.6), la línea de vista 0xBA (escenario), los tipos 7 / 8 de las formas con medidor, voces, sonido y efecto 0x15; la pérdida del objetivo de la víctima de una Ultimate de rush lejos (`BtlColl_ApplyRushHit`, ranura 4) |
| Doble toque de fijar (5000 de vida) | R × 2 | 0x42 |
| Violent Rush | □ repetido en Max Power | **Hecho en el `_41`** (`BtlAct_RushHandler` con `BtlAct_TestPoweredSkill(0x10)`: el paso 4 pasa a 5 y el 9 a 0, sin los golpes 0x3B / 0x40; −30 % del daño a la guardia de los registros 0..10, `BtlAtk_GetGuardDamage`) |
| Fin del asalto, cambio de miembro, fusión | — | 0xF3..0xF8; 0xF1 / 0xF2 (`BtlActB_TickMemberChange`) |
| Paredes / suelo al salir volando | — | Paso a 0xE7 / 0xE8; necesita escenarios |
| Colocación de la secuencia de rush y su cámara | — | Exportar `place[]`; flags de cámara 0xD7..0xD9 |

## Orden recomendado

1. Volúmenes de golpe. 2. Daño y reacciones del jugador. 3. Ki / blast del rival. 4. IA. 5. Lo que usa la IA:
Z Counter, Sonic Sway, guardias a tiempo, choques. En paralelo, la tabla del roster (+0x2C), que es solo extracción y
desbloquea los combos de seguimiento. Pendiente aparte: probar en pantalla el golpe cargado a tope (0x4D..0x52).

## IA del oponente (RemakePSPAlpha_45): aproximado o sin portar

La lógica de `src/battle/btl_ai_*.c` está entera; lo que falta es lo que el port no tiene del luchador o del escenario:

| Qué | En el juego | En el port |
|---|---|---|
| Técnicas de rush y de agarre de la CPU | AiThink_TestSkill las elige como las demás | Ranuras vacías para la IA (`KitTec::usable`, `cpu.rs::kit_de`): el port aún no pone al jugador de víctima en la secuencia de un rush / agarre de la CPU. Las de rayo / disparo, la Ultimate que no agarra y las habilidades sí se usan (desde el kit del `_45`) |
| Efecto activo de una habilidad (chr->slotOn) y esquivas automáticas | BtlCharApi_IsMoveSlotActive | `Estadisticas::ranura_activa`: algún modificador no fijo de la ranura; sin los contadores de esquivas automáticas |
| Transformación | bit 56, elección 9, acción 0x58 | **Hecha en el `_46`** (CheckBit56, CanTransform, GetTransformCost, PickTransformSlot; la `Batalla` del oponente se transforma y `main.rs` recarga el rival). Aproximado: form.allowed, la habilidad 0x5E, el flag 0xAF, el miembro +0x70 y la luna del tipo 3 no se miran (como en la del jugador); BattleSide_IsCharaUsable = una de las formas del personaje del plantel; la dirección lleva a la forma del destino solo si está entre las cuatro primeras del plantel. Sin congelar al jugador mientras se transforma (hit-stop 0x125, tampoco con la del jugador) ni efectos, aura o cámara de la transformación del rival (otros equipos) |
| Fusión, cambio de miembro | bits 57 / 58, elecciones 8 / 10, pasos 13 | No hay: el port no tiene fusiones ni equipos (BtlCharApi_CanFuse / CanSwitch = 0); el contador del bit 57 sí corre |
| Choques (clash) y avisos de botón | IsInClashA, contadores de choque, GetPromptButtons, paso 14, elección 12 | Desde el `_46` hay choques B / C (`combate/choque.rs`) y la IA juega el B con su paso 14 (clashCountB de los dos, `Luchador::choques_b`). Siguen a 0: IsInClashA y clashCountA (el choque A no está en el port) y GetPromptButtons (avisos de las secuencias de técnica, no de los choques) |
| Línea de vista y caminos | StgCol_TraceSegment, StgNav_FindPath en la acción 7 | **Hechos en el `_46`** (`ia/camino.rs`, grafo `e<NN>_nav.bin`). Falta el id del objeto que corta la línea (flag 0x10 / bit 1 de la vista: objetos rompibles) y StgNav_BlockObj / UnblockObj (no los lee la búsqueda del juego) |
| Límites del escenario | BtlStage_GetRadius / GetTop / GetStartPlace | Radio del límite del port + 10 m; sin techo; el sitio de salida del tipo 4 a la altura del suelo |
| fighter + 0x1288 (marcas) | Cada grupo de BtlDecide_* alcanzado | Solo los grupos portados de `batalla.rs` (lista en CAMBIOS `_45`); faltan 0x24 (flag 0xB3), 0x42, 0x55 (dash dirigido), 0x6D (dash circular), 0x34 (RushFinish), 0x5F del golpe de subida y las recuperaciones 0x25 / 0x26 / 0x2A / 0xD7 de las reacciones del rival (rival.rs aún no las tiene) |
| Progreso de la técnica del rival | +0x1294 o el fotograma del evento de la técnica | Por la fase de `Batalla` (0.5 / 1.5 / 2 / 3.5) |
| Atributo del ataque del rival, flag 0x60, +0xE40, aturdido +0xFE0, flags 0x66 / 0xBE de la batalla | BtlCharApi_* | 0 (0xBE sí, desde la máquina de reacciones: 0xEA) |
| Ki blast visto (MarkIncomingBlast) y clase del modo 1 | rec->seen, bit 0 de los flags del golpe | Por hueco del disparo; la clase de los cargados siempre 1 |
| Escenarios 4 / 27 | pose +0xE0 bit 0x80, pasos y abortos propios | Siempre "no" (el test no los carga) |
| Azar | MT compartido con el menú, sembrado con el reloj | Propio de la IA, semilla fija |
| Exportador en BT3Extractor.exe | — | `export_psp_ia.py` no está en el extractor de Windows: los datos de la IA se exportan con el script (o `exportar_todo.py --slus`) |

