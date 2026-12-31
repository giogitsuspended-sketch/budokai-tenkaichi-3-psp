# Lanzamiento de habilidades: ki blasts, técnicas y Ultimate (SLUS-21678)

Investigación sobre la descompilación (`Source/repo`). Los ficheros citados son de `src/battle/` e `include/battle/`.
Lo que está aquí sale del C que compila igual que el original. Los nombres de juego ("rayo", "carga") son una lectura
del código; los números, las secuencias y las condiciones son exactos.

Unidades del juego: 1 actualización = 1/30 s; ki 0..100000 (barra llena); vida 10000 por barra; velocidades del
archivo en 10 km/h; tiempos en segundos (× 30 = actualizaciones).

## 1. Las tres familias

| Familia | Botones PS2 (PSP, ver `controles_psp.md`) | Cuesta | Datos del personaje (archivo de modelo) | Acciones |
|---|---|---|---|---|
| **Ki blast** | △ (△) | ki | miembro **0x13**: 13 registros de 0x34 (`BtlKiBlastData`) | 0xAE..0xB3 |
| **Skill** ("Blast 1") | L2 + ○ / L2 + ↑ + ○ (L + ○) | stocks de blast | miembro **0x18**: 2 ranuras (`BtlSkillData`) | 0xFD..0x102 |
| **Técnica** ("Blast 2": Kamehameha, etc.) | L2 + △ / L2 + ↑ + △ (L + △) | ki | miembro **0x17**: 3 ranuras (`BtlSuperData`) | 0x106..0x126 |
| **Ultimate** | L2 + ↓ + △ (L + ↓ + △) | ki, y estar en Max Power | ranura 4 del miembro 0x17 | 0x105, luego la de su tipo |

## 2. Entrada y condiciones

Cada actualización, la fase de decisión de la acción actual llama a `BtlDecide_Main` con una máscara de lo que
admite (tabla en `btl_act_i.h`). Si la máscara incluye la condición, se mira la entrada:

**Técnicas** — `BtlAct_CheckTechniqueInput` (`btl_act_j.c:561`):
- entradas 108 / 109 / 110 = L2 mantenido + △ (neutral / con ↑ / con ↓) → **ranura 2 / 3 / 4**;
- `techDelay` (+0xE40) > 0 → nada (enfriamiento tras la anterior, `cooldown` del registro);
- `BtlAct_CanUseTechnique`: **objetivo fijado** (flag 5) obligatorio; ranura 4 solo en **Max Power** (flag 6);
  ki ≥ coste; con flag de técnica 0x2000, un contador de bloqueo propio;
- `BtlChar_IsFree`: no estar en una acción que lo impida;
- cola de acciones: [0x1B (giro para encarar) si el flag 0x13 está y la técnica no tiene 0x200],
  [**0x105** inicio de Ultimate si ranura 4], la acción de la técnica.

La acción depende del **tipo** de la técnica (`BtlSuper_GetType`, byte +0x13E) — `BtlAct_GetTechniqueAction`:

| Tipo | Acción (ranura 2/3/4 = +0/+1/+2) | Comportamiento (`btl_act_f.c`) |
|---|---|---|
| 0, 7 | 0x106 | **Rayo**: inicio → carga → disparo → bucle de disparo → final (Kamehameha) |
| 9 | 0x109 | Rayo con **teletransporte** delante del rival antes de disparar |
| 1 | 0x10C | Rayo con **segunda fase** de disparo |
| 2 | 0x10F | **Cargable**: se mantiene el botón, al soltar dispara |
| 3 | 0x112 | **Disparos repetidos**, cada uno pagado con vida |
| 4, 5 | 0x11B | Técnicas de **rush** (golpes cinemáticos) |
| 6 | 0x11E | rush (variante) |
| 10 | 0x121 | rush (variante) |
| 8 | 0x124 | lanzamiento / agarre |
| — | 0x115 / 0x118 | formas rápidas sin carga (30 % de daño, flag 0xA4) |

**Skills** — `BtlAct_CheckSkillInput` (`btl_act_j.c:685`): entradas 113 / 114 (L2 + ○ / con ↑) → ranura 0 / 1;
`BtlAct_CanUseSkill`: fijado si el skill lo pide (flag 1), **stocks de blast** suficientes, bloqueo por flag 0x10,
y límites de algunos skills (esquivas hasta 3…). La acción es 0xFD / 0xFF / 0x101 + ranura según `sequence`:
básico (animación 0x103/0x104, aplica el efecto), teletransporte, instantáneo.

**Ki blast** — tabla de `BtlDecide_Attack` (`btl_act_i.h`):
- 89 (△ **pulsado y soltado** en < 7 actualizaciones) → **0xAE** ki blast; 90 (△ **mantenido 6**) → **0xAF**
  cargado; en dash: 0xB0 / 0xB1;
- requisitos: ki ≥ coste del tipo 0, disparos en serie (+0xDE0) < `BtlParam_GetCount80` (parámetro +0x80, menos
  por habilidades), `BtlMove_CanFireBlast`.

## 3. Secuencia de una técnica (rayo, acción 0x106, `BtlAct_SuperBeamHandler`)

Animaciones de la ranura: `0x105 + (ranura − 2) × 0x22 + n` (`SUPER_ANIM`), con n:
`+0 inicio, +1 carga (bucle), +2 disparo, +3 disparo (bucle), +4/+5 segunda fase, +6 final`; `+7..+13` y
`+14..+20` las mismas apuntando arriba y abajo (se mezclan con `BtlAct_SetPitchMotion` según la altura del rival).

1. **Entrada**: anim +0 sin fundido; `BtlSuper_Begin` (para la velocidad vertical, cuenta el uso, vuelo);
   sonido 0x2B; gira yaw, pitch y modelo **hacia el rival al instante** (π); efecto de inicio (0x3E/0x3F/0x40);
   **corte de cámara propio 0/1/2** (ver `Docs/camara/COMPORTAMIENTO_CAMARA.md`); **paga el ki** (forzado).
2. **Inicio** (+0) → al acabar, +1. Hit-stop del juego (nivel 2: el tiempo del resto se para).
3. **Carga** (+1, bucle): vibración 0.8; espera a que **el efecto** levante el flag **0xA7** (el temporizador del
   efecto de la técnica, `eft_k.c`) o **150 actualizaciones** (5 s) como seguro → pide +2.
4. **Disparo** (+2): hasta el evento de animación **0x400** sigue apuntando y con hit-stop ligero; termina el corte
   de cámara; temblor en el evento 0x400; **retroceso** (empuja hacia atrás según `hitDirKind`). → +3.
5. **Bucle de disparo** (+3): temblor continuo y retroceso; espera **0xA8**, que pone el efecto al terminar el rayo
   (el proyectil desaparece, choca o acaba su tiempo), o 150 actualizaciones → +6.
6. **Final** (+6) → `BtlSuper_Finish`: vuelve a neutral (0xB) o a 0xD9 con flag 0x4000.
7. **Salida**: `BtlSuper_Leave` arranca el enfriamiento (`techDelay`), limpia flags.

Durante toda la técnica: `BtlMove_Step` sin velocidad (quieto, solo gira), gravedad; machacar botones (entrada 111)
da flags 0x9C..0x9E (empuje en un choque de rayos). Flags 0x73 / 0x72 del choque → acciones 0x128+ranura (lucha de
rayos, `BtlAct_ClashStruggleHandler`) o 0x12B+ranura (perdedor).

**Cargable (0x10F)**: igual, pero la carga dura mientras el botón siga pulsado (con `chargeLimit` segundos de
tope); la proporción cargada multiplica el daño hasta `chargeScale`. **Repetidos (0x112)**: cada disparo cuesta
vida, hasta `shots` o hasta quedar con 1. **Ultimate**: primero 0x105 (`BtlAct_UltimateStartHandler`, corte de
cámara 3) y luego la acción de su tipo.

## 4. Quién crea el proyectil: los eventos de la animación

La acción **no crea** el proyectil. Lo hace la escena de efectos leyendo los **eventos de la animación** del
luchador (`EftTechEvt_GetEvents`, `eft_k.h`):

| Evento | Atributo de la animación | Uso |
|---|---|---|
| START | 0x200 | aparece la esfera de energía en la mano (nodo del evento) |
| FIRE | 0x400 | sale el rayo / proyectil |
| END | 0x800 (o fin de tiempo) | se apaga |
| 0x10 / 0x20 / 0x40 | 0x1000 / 0x2000 / 0x4000 | pasos extra (lanzar discos, ráfagas…) |
| ABORT | — | el luchador salió de la técnica (golpeado) |

Cada luchador tiene "ranuras de disparo"; al disparar crean la tarea del **tipo de efecto** de la definición
(`gEftShotClass`): 0 rayo / blast simple, 2 ráfaga de hasta 14 objetos, 5 hasta 10 piezas (discos), 6 proyectil con
modelo, 7 seguimiento… (`eft_j.c`). El proyectil:
- mueve su cabeza `pos += dir · velocidad` (`shotSpeed`, 10 km/h) y **persigue** al rival si `shotTurn` > 0
  (grados/s, `EftAim_Home`);
- añade **un registro de golpe por actualización** (dos esferas o cajas, cabeza y cola);
- la pasada de golpes de la escena prueba, en orden: esquivar, desviar (+5000 de blast), reflejar, absorber,
  guardia y luego `BtlColl_Hit` (daño, reacción, empuje) — ver `docs/systems/combat.md`;
- al terminar avisa al luchador con el flag **0xA8**.

**Ki blast**: la acción 0xAE alterna las animaciones **0x71 / 0x72** (mano derecha / izquierda), paga el ki al
entrar, voz 0xC, suma disparos y arranca un temporizador de 30 actualizaciones; la animación dura **0.1 s**
(`BtlAnim_SetDuration`). La dirección (+0xDD0) es hacia el rival desde el nodo 0x11 dentro de ±36° si está fijado,
si no el frente. El disparo sale en el **evento de animación 4** (`BtlFx_FireKiBlast`, `btl_char_fx.c`): nodo del
evento, tipo, nivel (0..12 según carga), tiempo de vida, velocidad, giro, número de impactos. Pulsaciones seguidas
encadenan 0xAE mientras quede ki y no se pase el límite de disparos.

## 5. Datos por personaje (para el port)

Ya los exporta `Scripts/extraccion/export_psp_params.py` (ki blasts en `c<pers>_param.bin` +0x100). Faltan en el
port, y habría que añadirlos para implementar técnicas:
- miembro **0x17** `BtlSuperData` (técnicas, arrays de 3): `type` +0x13E, `ki` +0x19C, `damage` +0x184,
  `shotSpeed` +0x54, `shotTurn` +0x60, `shotTime` +0x24, `cooldown` +0x1C0, `chargeLimit` +0x1CC,
  `chargeScale` +0x1D8, `flags` +0x0C (0x2000 bloqueo, 0x4000 final en 0xD9, 0x1000 sin apuntar arriba/abajo…);
- miembro **0x18** `BtlSkillData` (skills, arrays de 2): `stocks` +0x94, `sequence` +0x64, niveles de stats, tiempo;
- animaciones 0x105.. de la técnica (ya están en el archivo de animaciones `+8`) con sus **eventos** 0x200/0x400/0x800,
  que dicen cuándo aparece y sale el rayo.

### Comprobación con el disco (`Scripts/extraccion/ver_tecnicas.py <AFS> <pers>`)

| Personaje | Ranura | Tipo → acción | Ki | Daño | Velocidad (10 km/h) | Persecución (°/s) |
|---|---|---|---|---|---|---|
| Goku (Mid) | Blast 2 a | 0 rayo → 0x106 | 60000 | 7270 | 400 | 0 |
| | Blast 2 b | 4 rush → 0x11B | 60000 | 6820 | 22 | 0 |
| | Ultimate (id 0x268) | 0 rayo → 0x105, 0x108 | 100000 | 14550 | 400 | 0 |
| Gohan (Mid) | Blast 2 a | 0 rayo | 40000 | 6180 | 400 | 0 |
| | Blast 2 b | 0 rayo | 60000 | 5270 | 400 | 45 |
| | Ultimate | 0 rayo | 80000 | 12730 | 500 | 0 |

Cuadra con el juego: rayos tipo 0 (Kamehameha), una técnica de golpes tipo rush (Goku), costes en 40 %..100 % de la
barra de ki, la Ultimate de Goku es el id que el código trata aparte (0x268). Enfriamiento 2 s y carga máxima 2 s
(×1.5 de daño) en todas. Skills: Goku 2 stocks cada uno (secuencia básica); Gohan ranura 0 instantánea.

## 6. Qué hace hoy el port (test_1)

Implementado (`Logic/src/combate/batalla.rs`, acción `Tecnica`; datos en `c<pers>_param.bin` +0x600):
- requisitos de §2 (fijado, ki, enfriamiento), pago del ki, giro instantáneo, cortes de cámara;
- Ultimate: pose 0x16B y luego la secuencia; rayos: secuencia de §3. La carga dura una vuelta de la animación +1
  (mínimo 0.5 s) en lugar del aviso del efecto; el bucle de disparo, mientras viva el rayo (`shotTime`);
- el proyectil nace en el **evento 0x400** (técnica) o **4** (ki blast) de la animación, en el nodo del evento,
  avanza con `shotSpeed`, persigue con `shotTurn` y al golpear al muñeco avisa con el daño del registro;
- técnicas de golpes: avance hacia el rival a `rushSpeed` y final; con secuencia de golpes si conecta. En la
  secuencia (`BtlAct_SuperRushSequenceHandler`) los dos parten del mismo origen y rumbo (`seq_base` / `seq_yaw`), cada
  uno con la raíz entera de su animación (flag 0x40); la víctima (`RAccion::Victima`) reproduce la animación del
  **atacante** (+0x1C + paso, flag 0x20000000) adaptada a su esqueleto (`BtlObjAnim_Retarget`, `retarget.rs`: pistas
  de traslación − reposo del atacante, y × BobjParam.height víctima / atacante, + reposo de la víctima). Con «Oponente
  agresivo», `empezar_victima` pone la acción en el mismo paso y la IA suelta al rival; lo recupera al acabar;
  al empezar cada paso con nivel != 0 o la flag 0x800 de la técnica, ese origen y rumbo pasan a ser el punto del
  escenario (primer `StgPlace`, caído al suelo) más place[ranura − 2][escenario][paso] del atacante
  (`BtlChar_PlaceRelative`, `combate/lugar.rs`; archivos `c<pers>_lugar.bin` y `escenarios_lugar.bin`);
- daño de `BtlSuper_GetDamage` repartido en sus golpes (`BtlSuper_GetHitCount`), con el +1/5 del Max Power (`_23`);
- **cargables** (tipo 2, `_24`): `BtlAct_SuperChargeHandler`. En la animación +1, por actualización de 30 Hz, el contador
  sube; la carga es contador × 2 / (`chargeLimit` × 30), llena a la mitad del límite. Soltar △ (entrada 0x6F:
  `BTLC_SWITCH` con el flag 0xA2) pide el disparo para la actualización siguiente y, con la carga llena, levanta el
  flag 0x9C (+1/10 de daño); al llegar al límite dispara sola. Daño + daño × carga × (`chargeScale` − 1), truncado.
  Datos: la ranura 2 de c0 y c2, 2 s y ×1.5.

Eventos comprobados en el disco (`Scripts/extraccion/ver_eventos.py <AFS> 1 0x107 0x14B 0x71`): Kamehameha 0x107 FIRE en
f15 nodo 0x1F; Ultimate 0x14B FIRE en f23; ki blast 0x71 evento 4 en f6 nodo 0x15.
Prueba (PPSSPP): Kamehameha de Goku (Mid) → impacto de 7270 (su daño), ki 100000 → 40000; Ultimate → pose,
inicio y carga, ki 100000 → 0.

Pendiente: Max Power (la Ultimate solo pide ki), choque de rayos, retroceso y temblor, apuntar arriba / abajo
(+7 / +14), cadena de golpes de los rush, skills (L + ○).
