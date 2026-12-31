# Cámara de batalla — datos extraídos y comprobados (SLUS-21678)

Generado por `Scripts/extraccion/extract_camara.py`. Comportamiento completo y fuentes: `COMPORTAMIENTO_CAMARA.md`.

## Comprobaciones

- **Errores: 0**
- Tabla común: 40 cortes; el código pide 32 índices distintos (máximo 34).
- Cortes comunes pedidos por el código sin duración (válido: el corte se sostiene con HOLD o lo termina la acción): [1, 5, 7, 8, 9, 10, 11, 17, 18, 19, 20, 23, 24, 25, 26, 27, 33, 34]
- Pares elegidos por el lado de la cámara o por jugador: en lados opuestos 7/7; espejo exacto 6/7 (0x08/0x09 -70/70 (encuadre distinto), 0x11/0x12 50/-50, 0x13/0x14 50/-50, 0x18/0x19 80/-80, 0x19/0x18 -80/80, 0x1A/0x1B 120/-120, 0x21/0x22 -140/140).
- Pares de ataque elegidos por paridad de fotograma (variantes, sin requisito de lado): 0x07/0x0A, 0x0D/0x0E.
- Nodos de todos los cortes propios presentes en el esqueleto del personaje; claves de las animaciones CMAn en orden y dentro de su longitud (ver errores).

## Tabla común (tabla 1)

| # | órbita (nodo A→A2) | mira (C→C2) | yaw° | pitch° | dist | s | flags corte | flags |
|---|---|---|---|---|---|---|---|---|
| 0x00 | 17→17 | 17→17 | 180+0 | 0+0 | 0.8+0.4 | 2 | SNAP,SNAP_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK,MIN_SCALE |
| 0x01 | 3→3 | 3→3 | 60+0 | 0+0 | 2+0 | 0 | SNAP,SNAP_RUN,SNAP_END,PRIORITY,HOLD | C_TRACK,C2_TRACK,MIN_SCALE |
| 0x02 | 3→3 | 3→3 | 160+60 | 0+0 | 1.4+0 | 3 | SNAP,SNAP_RUN,SNAP_END,PRIORITY,HOLD | C_TRACK,C2_TRACK,MIN_SCALE |
| 0x03 | 3→3 | 0→3 | -150+0 | -20+0 | 1.5+0 | 0.5 | SNAP,SNAP_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK,MIN_SCALE |
| 0x04 | 0→0 | 0→3 | 0+0 | 0+0 | 0+0 | 0.8 | SNAP_END | C2_TRACK,BLEND,MIN_SCALE |
| 0x05 | 17→17 | 17→17 | 180+0 | 0+0 | 1.2+0 | 0 | SNAP,SNAP_RUN,SNAP_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK,MIN_SCALE |
| 0x06 | 3→3 | 3→3 | 90+360 | 0+0 | 1+0 | 5 | SNAP,SNAP_RUN,SNAP_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK,MID,C_MID,C2_MID,MIN_SCALE |
| 0x07 | 3→3 | 3→3 | 70+0 | 0+0 | 1+0 | 0 | HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,MID,C_MID,C2_MID,MIN_SCALE |
| 0x08 | 3→3 | 3→3 | -70+0 | 0+0 | 1+0 | 0 | HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,MID,C_MID,C2_MID,MIN_SCALE |
| 0x09 | 3→3 | 3→3 | 70+0 | -30+0 | 1.2+0 | 0 | HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,MID,C_MID,C2_MID,MIN_SCALE |
| 0x0A | 3→3 | 3→3 | -70+0 | -30+0 | 1.2+0 | 0 | HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,MID,C_MID,C2_MID,MIN_SCALE |
| 0x0B | 3→3 | 3→3 | 1+0 | -45+0 | 1.5+0 | 0 | HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,MID,C_MID,C2_MID,MIN_SCALE |
| 0x0C | 3→3 | 3→3 | -70+0 | 20+0 | 1+0 | 0 | HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,MID,C_MID,C2_MID,MIN_SCALE |
| 0x0D | 17→17 | 48→48 | 180+0 | 0-40 | 0.7+0.2 | 0.15 | SNAP,SNAP_END,PRIORITY,HOLD,SET_SIDE | A_TRACK,OPP,C_TRACK,C2_TRACK,C_MID,C2_MID,MIN_SCALE |
| 0x0E | 17→17 | 48→48 | -180+0 | 0-30 | 1.1+0.3 | 0.15 | SNAP,SNAP_END,PRIORITY,HOLD,SET_SIDE | A_TRACK,OPP,C_TRACK,C2_TRACK,C_MID,C2_MID,MIN_SCALE |
| 0x0F | 17→17 | 17→17 | -160+30 | 0-5 | 1+0.1 | 0.15 | SNAP,SNAP_END,PRIORITY,HOLD | A_TRACK,OPP,C_TRACK,C2_TRACK,MIN_SCALE |
| 0x10 | 17→17 | 17→17 | 160-30 | 0-5 | 1+0.1 | 0.15 | SNAP,SNAP_END,PRIORITY,HOLD | A_TRACK,OPP,C_TRACK,C2_TRACK,MIN_SCALE |
| 0x11 | 17→17 | 17→17 | 50+0 | 0+0 | 0.8+0 | 0 | HOLD | A_TRACK,C_TRACK,C2_TRACK,C_MID,C2_MID,MIN_SCALE |
| 0x12 | 17→17 | 17→17 | -50+0 | 0+0 | 0.8+0 | 0 | HOLD | A_TRACK,C_TRACK,C2_TRACK,C_MID,C2_MID,MIN_SCALE |
| 0x13 | 3→3 | 3→3 | 50+0 | -40+0 | 2+0 | 0 | SNAP,SNAP_RUN,HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,C_MID,C2_MID,MIN_SCALE |
| 0x14 | 3→3 | 3→3 | -50+0 | -40+0 | 2+0 | 0 | SNAP,SNAP_RUN,HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,C_MID,C2_MID,MIN_SCALE |
| 0x15 | 3→3 | 3→3 | 45+0 | -50+0 | 2+0 | 0 | RATE,HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,C_MID,C2_MID,MIN_SCALE |
| 0x16 | 3→3 | 3→3 | -45+0 | -50+0 | 2+0 | 0 | RATE,HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,C_MID,C2_MID,MIN_SCALE |
| 0x17 | 0→0 | 0→3 | 0+0 | 0+0 | 0+0 | 0 | SNAP_END,HOLD | C2_TRACK,C2_OPP,BLEND,MIN_SCALE |
| 0x18 | 3→3 | 3→3 | 80+0 | -45+0 | 2+0 | 0 | SNAP,SNAP_RUN,HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,C_MID,C2_MID,MIN_SCALE |
| 0x19 | 3→3 | 3→3 | -80+0 | -45+0 | 2+0 | 0 | SNAP,SNAP_RUN,HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,C_MID,C2_MID,MIN_SCALE |
| 0x1A | 3→3 | 3→3 | 120+0 | 0+0 | 1.2+0 | 0 | SNAP,SNAP_RUN,HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,MID,C_MID,C2_MID,MIN_SCALE |
| 0x1B | 3→3 | 3→3 | -120+0 | 0+0 | 1.2+0 | 0 | SNAP,SNAP_RUN,HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,MID,C_MID,C2_MID,MIN_SCALE |
| 0x1C | 17→17 | 17→17 | 140+40 | -10+10 | 1.2-0.4 | 0.2 | SNAP,SNAP_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK,MIN_SCALE |
| 0x1D | 17→17 | 17→17 | -140-40 | -10+10 | 1.2-0.4 | 0.2 | SNAP,SNAP_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK,MIN_SCALE |
| 0x1E | 17→17 | 17→17 | 180+0 | -20+20 | 1.2-0.4 | 0.2 | SNAP,SNAP_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK,MIN_SCALE |
| 0x1F | 17→17 | 17→17 | 180+0 | 20-20 | 1.2-0.4 | 0.2 | SNAP,SNAP_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK,MIN_SCALE |
| 0x20 | 0→0 | 0→3 | 0+0 | 0+0 | 0+0 | 0.6 | SNAP_END | C2_TRACK,BLEND,C2_MID,MIN_SCALE |
| 0x21 | 3→3 | 3→3 | -140+0 | 0+0 | 1.1+0 | 0 | SNAP,SNAP_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK,MIN_SCALE |
| 0x22 | 3→3 | 3→3 | 140+0 | 0+0 | 1.1+0 | 0 | SNAP,SNAP_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK,MIN_SCALE |
| 0x23 | 17→17 | 17→17 | 180+0 | 0+0 | 3-2 | 0.2 | SNAP,SNAP_END,RATE_RUN,HOLD | A_TRACK,OPP,C_TRACK,C_OPP,C2_TRACK,C2_OPP,MIN_SCALE |
| 0x24 | 0→0 | 0→0 | 0+0 | 0+0 | 0+0 | 0 | SNAP,SNAP_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK,MIN_SCALE |
| 0x25 | 0→0 | 0→0 | 0+0 | 0+0 | 0+0 | 0 | SNAP,SNAP_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK,MIN_SCALE |
| 0x26 | 0→0 | 0→0 | 0+0 | 0+0 | 0+0 | 0 | SNAP,SNAP_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK,MIN_SCALE |
| 0x27 | 0→0 | 0→0 | 0+0 | 0+0 | 0+0 | 0 | SNAP,SNAP_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK,MIN_SCALE |

## Quién pide cada corte (código)

| fichero | función | tabla | índice |
|---|---|---|---|
| btl_act_a.c:449 | BtlAct_RushAutoHandler | 1 | `chr->camSide < 0.0f ? 0x11 : 0x12` |
| btl_act_a.c:511 | BtlAct_RushRapidHandler | 1 | `chr->camSide < 0.0f ? 0x1A : 0x1B` |
| btl_act_a.c:883 | BtlAct_SmashFullHandler | 1 | `cut` |
| btl_act_a.c:2065 | BtlAct_AttackHandler | 1 | `atk->cut` |
| btl_act_a.c:2237 | BtlAct_AttackDashHandler | 1 | `atk->cut` |
| btl_act_a.c:2337 | BtlAct_AttackVolleyDashHandler | 1 | `atk->cut` |
| btl_act_a.c:2462 | BtlAct_Action6Bto6F | 1 | `0x20` |
| btl_act_c.c:1205 | BtlAct_Action41 | 1 | `chr->camSide < 0.0f ? 0x11 : 0x12` |
| btl_act_d.c:264 | BtlAct_KiVolley95 | 1 | `atk->cut` |
| btl_act_e.c:1076 | BtlAct_CircleDashHandler | 1 | `4` |
| btl_act_f.c:146 | BtlSuper_RequestCut | 0 | `cut` |
| btl_act_f.c:2785 | BtlAct_SuperRushFinishHandler | 0 | `9` |
| btl_act_f.c:2929 | BtlAct_UltimateStartHandler | 0 | `3` |
| btl_act_f.c:3075 | BtlAct_ClashLostHandler | 1 | `chr->player + 0x21` |
| btl_act_h_b.c:33 | BtlAct_Throw | 0 | `BtlChar_FrameMod(2) ? 7 : 8` |
| btl_act_h_b.c:168 | BtlAct_SlamThrow | 0 | `7` |
| btl_act_h_b.c:185 | BtlAct_SlamThrow | 0 | `8` |
| btl_act_h_b.c:369 | BtlAct_DragDown | 1 | `chr->camSide < 0.0f ? 0x18 : 0x19` |
| btl_act_h_b.c:664 | BtlAct_TransformA | 0 | `4` |
| btl_act_h_b.c:703 | BtlAct_TransformA | 0 | `6` |
| btl_act_h_b.c:727 | BtlAct_TransformA | 0 | `5` |
| btl_act_h_b.c:757 | BtlAct_TransformB | 1 | `0` |
| btl_act_h_b.c:908 | BtlAct_TransformD | 0 | `4` |
| btl_act_h_b.c:930 | BtlAct_TransformD | 0 | `5` |
| btl_act_h_b.c:1019 | BtlAct_TransformE | 0 | `4` |
| btl_act_h_b.c:1064 | BtlAct_TransformE | 0 | `6` |
| btl_act_h_b.c:1100 | BtlAct_TransformE | 0 | `5` |
| btl_act_h_b.c:1127 | BtlAct_Fusion | 1 | `1` |
| btl_act_h_b.c:1258 | BtlAct_SwitchLeave | 1 | `2` |
| btl_act_h_b.c:1510 | BtlAct_SwitchArriveLand | 1 | `3` |
| btl_act_h_b.c:1977 | BtlAct_SkillBasic | 1 | `5` |
| btl_char_flag_clash.c:396 | BtlClash_UpdateB | 1 | `6` |

Acciones de ataque con corte (tabla de ataques del archivo 2, `+0x11 / +0x12`):

| acción | corte | alternativo | elección |
|---|---|---|---|
| 0x74 | 0x07 | 0x0A | paridad de fotograma |
| 0x75 | 0x08 | 0x09 | lado de la camara |
| 0x76 | 0x0B | - | - |
| 0x89 | 0x0F | - | - |
| 0x8A | 0x10 | - | - |
| 0x8B | 0x0D | 0x0E | paridad de fotograma |
| 0x8C | 0x0D | 0x0E | paridad de fotograma |
| 0x92 | 0x13 | 0x14 | lado de la camara |
| 0x97 | 0x17 | - | - |
| 0x9B | 0x19 | 0x18 | lado de la camara |
| 0xAB | 0x13 | 0x14 | lado de la camara |
| 0xAD | 0x0B | - | - |

## goku_mid (personaje 1): cortes propios (tabla 0)

| # | uso | órbita | mira | yaw° | pitch° | dist | s | flags corte | flags |
|---|---|---|---|---|---|---|---|---|---|
| 0 | tecnica ranura 2 (BtlSuper_RequestCut) | 17→17 | 17→31 | -158+31 | 10-23 | 2.1-1.6 | 0.4 | SNAP,SNAP_END,RATE_RUN,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 1 | tecnica ranura 3 | 14→17 | 18→46 | 172+1 | 5-4 | 0.7+0.2 | 0.5 | SNAP,SNAP_END,RATE_RUN,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 2 | Ultimate ranura 4 | 18→18 | 32→21 | 151-20 | -14+35 | 0.5+1.5 | 0.5 | SNAP_END,RATE,RATE_RUN,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 3 | inicio de Ultimate (0x105) | 18→18 | 3→46 | -36-201 | 29-59 | 1.2-0.6 | 0.5 | SNAP,RATE_RUN,RATE_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 4 | transformacion: inicio | 50→3 | 49→18 | 180+330 | 0-12 | 0.4+1.4 | 0.6 | SNAP,RATE_RUN,RATE_END,PRIORITY |  |
| 5 | transformacion: final | 3→3 | 18→18 | 150+0 | -12+0 | 1.4-0.6 | 3 | RATE,RATE_RUN,RATE_END,PRIORITY,HOLD |  |
| 6 | transformacion: espera de carga | 17→17 | 17→17 | 180+0 | 0+0 | 1.2-0.5 | 0.3 | SNAP,SNAP_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 7 | agarre / lanzamiento A | 3→3 | 3→3 | 50+0 | -20-20 | 1.2+0.6 | 0.3 | SNAP,PRIORITY,HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,C_MID,C2_MID |
| 8 | agarre / lanzamiento B | 3→3 | 3→3 | -50+0 | -20-20 | 1.2+0.6 | 0.3 | SNAP,PRIORITY,HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,C_MID,C2_MID |
| 9 | remate de tecnica de rush | 17→17 | 17→17 | 180+0 | 0+0 | 3-2 | 0.2 | SNAP,SNAP_END,RATE_RUN,PRIORITY,HOLD | A_TRACK,OPP,C_TRACK,C_OPP,C2_TRACK,C2_OPP,MIN_SCALE |

Animaciones de cámara (CMAn):

| miembro | uso | longitud | canales | claves |
|---|---|---|---|---|
| 36 | DemoCam_PlayCharAnim0 (flag 0xD7) | 140 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 139 |
| 37 | DemoCam_PlayCharAnim1 (flag 0xD8) | 140 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 139 |
| 38 | DemoCam_PlayCharAnim2 (flag 0xD9) | 140 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 139 |
| 39 | obj + 0x914 (sin uso encontrado) | 140 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 139 |
| 40 | DemoCam_PlayObjAnim 0 (entrada) | 140 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 139 |
| 41 | DemoCam_PlayObjAnim 1 | 181 | pos.x, pos.y, pos.z, rot.x, rot.y, rot.z | 228 |
| 42 | DemoCam_PlayObjAnim 2 | 300 | pos.x, pos.y, pos.z, rot.x, rot.y, rot.z | 18 |

## gohan_mid (personaje 14): cortes propios (tabla 0)

| # | uso | órbita | mira | yaw° | pitch° | dist | s | flags corte | flags |
|---|---|---|---|---|---|---|---|---|---|
| 0 | tecnica ranura 2 (BtlSuper_RequestCut) | 17→17 | 3→31 | -110-141 | -40+55 | 2-0.8 | 0.4 | SNAP,SNAP_END,RATE_RUN,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 1 | tecnica ranura 3 | 17→17 | 46→21 | -30-180 | -15+1 | 1-0.3 | 0.3 | SNAP_END,RATE,RATE_RUN,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 2 | Ultimate ranura 4 | 17→17 | 32→31 | 170+34 | -12+3 | 0.6+0.2 | 0.3 | SNAP_END,RATE,RATE_RUN,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 3 | inicio de Ultimate (0x105) | 17→17 | 46→32 | 160+10 | -31+14 | 0.3+0.5 | 0.2 | SNAP,RATE_RUN,RATE_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 4 | transformacion: inicio | 17→17 | 46→17 | 180+0 | -3-10 | 0.8+0.2 | 0.3 | RATE,RATE_RUN,RATE_END,PRIORITY | A_TRACK,C_TRACK,C2_TRACK |
| 5 | transformacion: final | 17→17 | 17→46 | 180+0 | 0-19 | 1+0.5 | 2 | RATE,RATE_RUN,RATE_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 6 | transformacion: espera de carga | 17→17 | 17→17 | 180+0 | 0+0 | 1.2-0.5 | 0.3 | SNAP,SNAP_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 7 | agarre / lanzamiento A | 3→3 | 3→3 | 50+0 | -20+0 | 1.2+0 | 0.3 | SNAP,PRIORITY,HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,C_MID,C2_MID |
| 8 | agarre / lanzamiento B | 3→3 | 3→3 | -50+0 | -20+0 | 1.2+0 | 0.3 | SNAP,PRIORITY,HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,C_MID,C2_MID |
| 9 | remate de tecnica de rush | 17→17 | 17→17 | 180+0 | 0+0 | 3-2 | 0.2 | SNAP,SNAP_END,RATE_RUN,PRIORITY,HOLD | A_TRACK,OPP,C_TRACK,C_OPP,C2_TRACK,C2_OPP,MIN_SCALE |

Animaciones de cámara (CMAn):

| miembro | uso | longitud | canales | claves |
|---|---|---|---|---|
| 36 | DemoCam_PlayCharAnim0 (flag 0xD7) | 130 | pos.x, pos.y, pos.z, rot.x, rot.y, rot.z | 24 |
| 37 | DemoCam_PlayCharAnim1 (flag 0xD8) | 130 | pos.x, pos.y, pos.z, rot.x, rot.y, rot.z | 24 |
| 38 | DemoCam_PlayCharAnim2 (flag 0xD9) | 130 | pos.x, pos.y, pos.z, rot.x, rot.y, rot.z | 24 |
| 39 | obj + 0x914 (sin uso encontrado) | 130 | pos.x, pos.y, pos.z, rot.x, rot.y, rot.z | 24 |
| 40 | DemoCam_PlayObjAnim 0 (entrada) | 130 | pos.x, pos.y, pos.z, rot.x, rot.y, rot.z | 24 |
| 41 | DemoCam_PlayObjAnim 1 | 181 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 18 |
| 42 | DemoCam_PlayObjAnim 2 | 120 | pos.x, pos.y, pos.z, rot.x, rot.y, rot.z | 18 |

## goku_early (personaje 0): cortes propios (tabla 0)

| # | uso | órbita | mira | yaw° | pitch° | dist | s | flags corte | flags |
|---|---|---|---|---|---|---|---|---|---|
| 0 | tecnica ranura 2 (BtlSuper_RequestCut) | 17→17 | 18→18 | -104+9 | 0-5 | 0.9-0.3 | 1.2 | SNAP,SNAP_RUN,SNAP_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 1 | tecnica ranura 3 | 17→17 | 46→18 | -180+3 | -18+9 | 1.5-0.9 | 0.5 | SNAP_END,RATE,RATE_RUN,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 2 | Ultimate ranura 4 | 35→35 | 18→18 | -165-25 | -90+90 | 0.3+0.5 | 0.5 | SNAP,SNAP_END,RATE_RUN,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 3 | inicio de Ultimate (0x105) | 18→18 | 8→46 | 0+139 | -11+40 | 0.9-0.2 | 0.3 | SNAP_END,RATE,RATE_RUN,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 4 | transformacion: inicio | 17→17 | 17→17 | 180+0 | 17-21 | 0.8+0.4 | 1 | SNAP,SNAP_END,PRIORITY,HOLD |  |
| 5 | transformacion: final | 0→0 | 0→0 | 0+0 | 0+0 | 0+0 | 0 | SNAP,SNAP_END,PRIORITY,HOLD |  |
| 6 | transformacion: espera de carga | 17→17 | 17→17 | 180+0 | 0+0 | 1.2-0.5 | 0.3 | SNAP,SNAP_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 7 | agarre / lanzamiento A | 3→3 | 3→3 | 50+0 | -20-20 | 1.2+0.6 | 0.3 | SNAP,PRIORITY,HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,C_MID,C2_MID |
| 8 | agarre / lanzamiento B | 3→3 | 3→3 | -50+0 | -20-20 | 1.2+0.6 | 0.3 | SNAP,PRIORITY,HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,C_MID,C2_MID |
| 9 | remate de tecnica de rush | 17→17 | 17→17 | 180+0 | 0+0 | 3-2 | 0.2 | SNAP,SNAP_END,RATE_RUN,PRIORITY,HOLD | A_TRACK,OPP,C_TRACK,C_OPP,C2_TRACK,C2_OPP,MIN_SCALE |

Animaciones de cámara (CMAn):

| miembro | uso | longitud | canales | claves |
|---|---|---|---|---|
| 36 | DemoCam_PlayCharAnim0 (flag 0xD7) | 120 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 66 |
| 37 | DemoCam_PlayCharAnim1 (flag 0xD8) | 120 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 66 |
| 38 | DemoCam_PlayCharAnim2 (flag 0xD9) | 120 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 66 |
| 39 | obj + 0x914 (sin uso encontrado) | 120 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 66 |
| 40 | DemoCam_PlayObjAnim 0 (entrada) | 120 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 66 |
| 41 | DemoCam_PlayObjAnim 1 | 181 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 228 |
| 42 | DemoCam_PlayObjAnim 2 | 300 | pos.x, pos.y, pos.z, rot.x, rot.y, rot.z | 18 |

## goku_mid_t2 (personaje 2): cortes propios (tabla 0)

| # | uso | órbita | mira | yaw° | pitch° | dist | s | flags corte | flags |
|---|---|---|---|---|---|---|---|---|---|
| 0 | tecnica ranura 2 (BtlSuper_RequestCut) | 17→17 | 18→18 | -104+9 | 0-5 | 0.9-0.3 | 1.2 | SNAP,SNAP_RUN,SNAP_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 1 | tecnica ranura 3 | 17→17 | 17→46 | 0-180 | -22+10 | 1-0.5 | 0.2 | SNAP_END,RATE,RATE_RUN,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 2 | Ultimate ranura 4 | 18→18 | 32→32 | -150+25 | 45-24 | 0.7-0.3 | 0.8 | SNAP_END,RATE,RATE_RUN,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 3 | inicio de Ultimate (0x105) | 10→32 | 17→46 | 0+181 | -29+24 | 1.3-1 | 0.3 | RATE,RATE_RUN,RATE_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 4 | transformacion: inicio | 17→17 | 17→17 | 180+0 | 17-21 | 0.8+0.4 | 1 | SNAP,SNAP_END,PRIORITY,HOLD |  |
| 5 | transformacion: final | 0→0 | 0→0 | 0+0 | 0+0 | 0+0 | 0 | SNAP,SNAP_END,PRIORITY,HOLD |  |
| 6 | transformacion: espera de carga | 17→32 | 17→46 | 97+52 | -30-15 | 1.4-1.1 | 0.7 | SNAP_END,RATE,RATE_RUN,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 7 | agarre / lanzamiento A | 3→3 | 3→3 | 50+0 | -20-20 | 1.2+0.6 | 0.3 | SNAP,PRIORITY,HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,C_MID,C2_MID |
| 8 | agarre / lanzamiento B | 3→3 | 3→3 | -50+0 | -20-20 | 1.2+0.6 | 0.3 | SNAP,PRIORITY,HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,C_MID,C2_MID |
| 9 | remate de tecnica de rush | 17→17 | 17→17 | 180+0 | 0+0 | 3-2 | 0.2 | SNAP,SNAP_END,RATE_RUN,PRIORITY,HOLD | A_TRACK,OPP,C_TRACK,C_OPP,C2_TRACK,C2_OPP,MIN_SCALE |

Animaciones de cámara (CMAn):

| miembro | uso | longitud | canales | claves |
|---|---|---|---|---|
| 36 | DemoCam_PlayCharAnim0 (flag 0xD7) | 120 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 108 |
| 37 | DemoCam_PlayCharAnim1 (flag 0xD8) | 120 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 108 |
| 38 | DemoCam_PlayCharAnim2 (flag 0xD9) | 120 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 108 |
| 39 | obj + 0x914 (sin uso encontrado) | 120 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 108 |
| 40 | DemoCam_PlayObjAnim 0 (entrada) | 120 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 108 |
| 41 | DemoCam_PlayObjAnim 1 | 181 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 192 |
| 42 | DemoCam_PlayObjAnim 2 | 300 | pos.x, pos.y, pos.z, rot.x, rot.y, rot.z | 18 |

## gohan_mid_t15 (personaje 15): cortes propios (tabla 0)

| # | uso | órbita | mira | yaw° | pitch° | dist | s | flags corte | flags |
|---|---|---|---|---|---|---|---|---|---|
| 0 | tecnica ranura 2 (BtlSuper_RequestCut) | 17→17 | 3→31 | -110-141 | -40+55 | 2-0.8 | 0.4 | SNAP,SNAP_END,RATE_RUN,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 1 | tecnica ranura 3 | 17→3 | 17→18 | -20+187 | -42+19 | 1.7-1 | 0.3 | SNAP_END,RATE,RATE_RUN,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 2 | Ultimate ranura 4 | 17→17 | 32→31 | 170+34 | -12+3 | 0.6+0.2 | 0.3 | SNAP_END,RATE,RATE_RUN,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 3 | inicio de Ultimate (0x105) | 17→17 | 46→32 | 160+10 | -31+14 | 0.3+0.5 | 0.2 | SNAP,RATE_RUN,RATE_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 4 | transformacion: inicio | 17→17 | 17→19 | -20-210 | -23+31 | 1.7-0.3 | 0.5 | SNAP,RATE_RUN,RATE_END,PRIORITY | A_TRACK,C_TRACK,C2_TRACK |
| 5 | transformacion: final | 17→17 | 19→46 | 140+0 | 10+0 | 1.2-0.7 | 2 | RATE,RATE_RUN,RATE_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 6 | transformacion: espera de carga | 17→17 | 46→46 | 180+0 | -30+26 | 0.4+0.3 | 0.3 | SNAP_END,RATE,RATE_RUN,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 7 | agarre / lanzamiento A | 3→3 | 3→3 | 50+0 | -20+0 | 1.2+0 | 0.3 | SNAP,PRIORITY,HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,C_MID,C2_MID |
| 8 | agarre / lanzamiento B | 3→3 | 3→3 | -50+0 | -20+0 | 1.2+0 | 0.3 | SNAP,PRIORITY,HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,C_MID,C2_MID |
| 9 | remate de tecnica de rush | 17→17 | 17→17 | 180+0 | 0+0 | 3-2 | 0.2 | SNAP,SNAP_END,RATE_RUN,PRIORITY,HOLD | A_TRACK,OPP,C_TRACK,C_OPP,C2_TRACK,C2_OPP,MIN_SCALE |

Animaciones de cámara (CMAn):

| miembro | uso | longitud | canales | claves |
|---|---|---|---|---|
| 36 | DemoCam_PlayCharAnim0 (flag 0xD7) | 130 | pos.x, pos.y, pos.z, rot.x, rot.y, rot.z | 12 |
| 37 | DemoCam_PlayCharAnim1 (flag 0xD8) | 130 | pos.x, pos.y, pos.z, rot.x, rot.y, rot.z | 12 |
| 38 | DemoCam_PlayCharAnim2 (flag 0xD9) | 130 | pos.x, pos.y, pos.z, rot.x, rot.y, rot.z | 12 |
| 39 | obj + 0x914 (sin uso encontrado) | 130 | pos.x, pos.y, pos.z, rot.x, rot.y, rot.z | 12 |
| 40 | DemoCam_PlayObjAnim 0 (entrada) | 130 | pos.x, pos.y, pos.z, rot.x, rot.y, rot.z | 12 |
| 41 | DemoCam_PlayObjAnim 1 | 181 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 18 |
| 42 | DemoCam_PlayObjAnim 2 | 120 | pos.x, pos.y, pos.z, rot.x, rot.y, rot.z | 18 |

## gohan_mid_t16 (personaje 16): cortes propios (tabla 0)

| # | uso | órbita | mira | yaw° | pitch° | dist | s | flags corte | flags |
|---|---|---|---|---|---|---|---|---|---|
| 0 | tecnica ranura 2 (BtlSuper_RequestCut) | 3→49 | 3→19 | 140+9 | -40+45 | 0.9-0.4 | 1.5 | SNAP_END,RATE,RATE_RUN,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 1 | tecnica ranura 3 | 17→17 | 46→21 | -30-180 | -15+1 | 1-0.3 | 0.3 | SNAP_END,RATE,RATE_RUN,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 2 | Ultimate ranura 4 | 18→18 | 32→32 | 175+0 | -8+0 | 0.8+0.7 | 1.3 | SNAP_END,RATE,RATE_RUN,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 3 | inicio de Ultimate (0x105) | 17→17 | 46→32 | 160+10 | -31+14 | 0.3+0.5 | 0.2 | RATE,RATE_RUN,RATE_END,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 4 | transformacion: inicio | 17→17 | 17→17 | 180+0 | 17-21 | 0.8+0.4 | 1 | SNAP,SNAP_END,PRIORITY,HOLD |  |
| 5 | transformacion: final | 0→0 | 0→0 | 0+0 | 0+0 | 0+0 | 0 | SNAP,SNAP_END,PRIORITY,HOLD |  |
| 6 | transformacion: espera de carga | 17→17 | 17→18 | -40-150 | 3-27 | 1.3-0.8 | 0.3 | SNAP,SNAP_END,RATE_RUN,PRIORITY,HOLD | A_TRACK,C_TRACK,C2_TRACK |
| 7 | agarre / lanzamiento A | 3→3 | 3→3 | 50+60 | -20+10 | 1.2+0.8 | 1 | SNAP,RATE_RUN,PRIORITY,HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,C_MID,C2_MID |
| 8 | agarre / lanzamiento B | 3→3 | 3→3 | -50-60 | -20+10 | 1.2+0.8 | 1 | SNAP,RATE_RUN,PRIORITY,HOLD,SET_SIDE | A_TRACK,C_TRACK,C2_TRACK,C_MID,C2_MID |
| 9 | remate de tecnica de rush | 17→17 | 17→17 | 180+0 | 0+0 | 3-2 | 0.2 | SNAP,SNAP_END,RATE_RUN,PRIORITY,HOLD | A_TRACK,OPP,C_TRACK,C_OPP,C2_TRACK,C2_OPP,MIN_SCALE |

Animaciones de cámara (CMAn):

| miembro | uso | longitud | canales | claves |
|---|---|---|---|---|
| 36 | DemoCam_PlayCharAnim0 (flag 0xD7) | 130 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 30 |
| 37 | DemoCam_PlayCharAnim1 (flag 0xD8) | 130 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 30 |
| 38 | DemoCam_PlayCharAnim2 (flag 0xD9) | 130 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 30 |
| 39 | obj + 0x914 (sin uso encontrado) | 130 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 30 |
| 40 | DemoCam_PlayObjAnim 0 (entrada) | 130 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 30 |
| 41 | DemoCam_PlayObjAnim 1 | 181 | rot.x, rot.y, rot.z, pos.x, pos.y, pos.z | 18 |
| 42 | DemoCam_PlayObjAnim 2 | 120 | pos.x, pos.y, pos.z, rot.x, rot.y, rot.z | 18 |

## Constantes del código

- **presets_distancia (SELECT, ChrCam_GetOffset)**: {"d": "max(10, altura * 0.5 + 1)", "0 (por defecto: opción del lado)": {"y": "-d * 1.2", "z": "-d * 2.4", "pitch": "altura * -0.001 - 0.05"}, "1": {"y": "-d * 1.5", "z": "-d * 2.8", "pitch": "altura * -0.001 - 0.06"}, "2": {"y": "-d * 2.0", "z": "-d * 3.3", "pitch": "altura * -0.001 - 0.10"}}
- **suavizado (ChrCam_CalcRate / GetRate)**: rate -> min(1, 0.2 + 0.2 * distancia(ojo, objetivo) / altura) a 0.4/30 por fotograma; flags 0xCF / 0xD0 / 0xD1 fuerzan 0.3 / 0.25 / 0.2; tiempo detenido 1.0; flag 0xCD = sin suavizado
- **objetivo**: posición del luchador con y = -altura * 0.7 (a la altura del pecho; el juego usa -Y arriba)
- **lock-on (flag 5, ChrCam_CalcLockOn / UpdateLockOnYaw)**: yaw hacia el rival al 25 % por fotograma (100 % con flag 0xCD); offset del preset escalado por u = 0.8..1.0 según la distancia al rival (0..100); pitch = 0.35*pi * a * 0.4 según la altura relativa del rival (0.99*pi con flag 0xD6); lado de la cámara (side) limitado a max(pi/4, atan(obj + 0x1000)), con el stick derecho izq/der o arrastrado por el giro; FOV de 512 px a 433 px
- **libre (ChrCam_CalcFree / UpdateFreeYaw)**: detrás del luchador a cam->yaw y a la distancia del preset; con flag 0xC9 el stick x gira el yaw (stickX / 30 por fotograma) y las condiciones 0x61 / 0x62 +- pi/60; con flag 0xCA el yaw sigue al rumbo con paso min(sin|d| * 0.05, 1/30)
- **fija (flags 0xDC / 0xB8, ChrCam_CalcFixed)**: offset (0, -altura*0.4 - 10, -35) girado 0.4*pi hacia el lado de la cámara
- **tras la cabeza (ChrCam_KeepBehindHead)**: el ojo no pasa del plano del nodo 0x30 + altura*0.15*(cos(pitch)+1) + 10
- **balanceo en vuelo (ChrCam_GetBob)**: fase += pi/75 por fotograma con flag 0xE (en vuelo); se apaga a pi/30
- **obstáculos (BtlCam_TraceStage, ChrCam_TurnToOpponent)**: si el escenario tapa, gira hacia el rival con peso 1 a 50 unidades .. 0 a 1000, por (1 - fracción del choque)
- **corte (ChrCam_StartCut / CalcCut)**: ojo = punto(nodeA -> nodeA2) - dirección(yaw, pitch) * dist; yaw relativo al rumbo del luchador (o del rival con OPP); dist en escalas de cuerpo (altura; mínimo 15 con MIN_SCALE); dura seconds * 30 fotogramas; mira a nodeC -> nodeC2
- **temblor (CamShake)**: rand() x 5 por fotograma mientras dura; ChrCam_AddShake(fuerza, tiempo) desde golpes y efectos
