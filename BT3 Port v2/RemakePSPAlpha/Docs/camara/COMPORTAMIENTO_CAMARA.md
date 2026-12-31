# Cámara de batalla respecto al personaje — investigación (SLUS-21678)

Fuentes: descompilación (`src/battle/btl_char_cam.c`, `btl_char_cam_modes.c`, `btl_char_cam_cut.c`,
`btl_demo_cam.c`, `include/battle/btl_char_cam.h`, `btl_demo_cam.h`, `btl_char_action.h`) y datos del disco extraídos
con `Scripts/extraccion/extract_camara.py`, `mapa_cortes_codigo.py`, `mapa_flags_camara.py`, `render_cortes.py`.
Los datos y las comprobaciones están en [`camara_datos.md`](camara_datos.md); los JSON al lado.

## 1. Estructura

Cada luchador tiene **su propia cámara** (luchador + 0x420) y un bloque de **corte** (+0x4C0). Las vistas de la batalla
copian su posición y rotación. Cada fotograma:

1. **Control** (`ChrCam_UpdateInput`, fase de control): SELECT (PS2) cambia el preset de distancia; luego el yaw:
   - con objetivo fijado (flag 5): el yaw gira **un 25 % por fotograma hacia el rival** (100 % con flag 0xCD); el
     **lado** (side) de la cámara lo elige el stick derecho izq/der o se arrastra con el giro, limitado a
     `max(45°, atan(obj+0x1000))`;
   - sin fijar: con flag **0xC9** el stick x gira el yaw (stickX/30 rad por fotograma); con flag **0xCA** el yaw sigue
     el rumbo del luchador (paso `min(sin|d|·0.05, 1/30)`).
2. **Pose** (`ChrCam_Update`, tras la escena), prioridad: flag 0xCC congelada > **corte** > **fija** (0xDC / 0xB8) >
   **lock-on** (flag 5) > **libre**. Después: temblor, límite del escenario, **suavizado**, plano tras la cabeza,
   colisión con el escenario y giro hacia el rival si el escenario tapa.

## 2. Valores del código (verificados: C que compila igual que el original)

| Elemento | Valor |
|---|---|
| Objetivo | el luchador a altura `-altura·0.7` (pecho; el juego usa -Y arriba) |
| Presets de distancia (SELECT), `d = max(10, altura/2 + 1)` | 0: (0, −1.2d, −2.4d), pitch −0.05; 1: (0, −1.5d, −2.8d), −0.06; 2: (0, −2.0d, −3.3d), −0.10 (− altura·0.001). Inicial: opción del lado en el menú |
| Lock-on | offset del preset × `u ∈ 0.8..1.0` (distancia al rival 0..100); pitch `0.35π·a·0.4` según la altura relativa del rival (`0.99π` con flag 0xD6); giro lateral según `side` y el FOV (512 px a 433 px) |
| Suavizado | `rate → min(1, 0.2 + 0.2·distancia/altura)` a 0.4/30 por fotograma; flags 0xCF/0xD0/0xD1 = 0.3/0.25/0.2; tiempo detenido = 1; 0xCD/0xCE = salto sin suavizar |
| Balanceo en vuelo | fase += π/75 por fotograma con flag 0xE (vuelo); se apaga a π/30 |
| Tras la cabeza | el ojo no cruza el plano del nodo 0x30 + `altura·0.15·(cos pitch + 1) + 10` |
| Obstáculo | gira hacia el rival con peso 1 (a 50) .. 0 (a 1000) × (1 − fracción del choque) |
| Fija | offset (0, −altura·0.4 − 10, −35) girado 0.4π hacia el lado |
| Temblor | `rand()` × 5 por fotograma mientras dura (golpes, aterrizajes, cargas) |

## 3. Qué hace la cámara según lo que hace el jugador (banderas que levanta cada acción)

| El jugador… | Acciones | Cámara |
|---|---|---|
| está quieto, anda, sube/baja, carga ki, se cubre, busca | 0xB, 0xD, 0xE, 0x14, 0x15, 0x37, 0x38, 0x36… | **0xC9**: sin fijar, el stick gira la cámara; con objetivo fijado, lock-on |
| hace dash (X) o dispara mientras corre | 0xF, 0x3E, 0xB0, 0xB1 | **0xCA**: la cámara sigue el rumbo; **0xD0**: seguimiento 0.25 |
| dash dirigido / se lanza al ataque | 0x19, 0x31 | **0xD1**: seguimiento 0.2 |
| ataca (tabla de ataques), ráfaga de ki | 0x70..0xAD, 0x95 | **corte común** de la fila (`+0x11/+0x12`), **0xCD** salto de cámara, **0xD5** lado fijo |
| se desvanece / teletransporta / golpe desvanecido | 0x24, 0x2B..0x2F, 0x5A..0x5D | **0xCC**: la cámara se queda quieta mientras desaparece |
| smash completo (□ mantenido) | 0x4D..0x52 | corte común **0x1C..0x1F** (según dirección, acercándose) |
| combo automático / rápido | 0x45 / 0x46 | corte común **0x11/0x12** / **0x1A/0x1B** (por el lado de la cámara) |
| dash circular | 0x33 | corte común **4** |
| remate del combo | — | **0xDC**: cámara fija |
| técnica (Blast 2 / Ultimate) | 0x106..0x126 | **corte propio 0 / 1 / 2** del personaje; inicio de Ultimate (0x105): corte propio **3**; formas rápidas: 0xCD |
| técnica de rush que conecta | 0x12A.. | corte propio **9** |
| agarre / lanzamiento | 0xB7, 0xBB | corte propio **7 u 8** (por paridad de fotograma) |
| lanza hacia abajo | 0xBE | corte común **0x18/0x19** + **0xD3** pantalla completa |
| se transforma | 0xEC..0xF0 | cortes propios **4 → 6 → 5**, corte común 0; algunas: **animación de cámara** (flags 0xD7/0xD9 → CMAn 36/38) |
| se fusiona | 0xF1, 0xF2 | corte común 1 + **animaciones de cámara** 0xD7/0xD8/0xD9 |
| relevo | 0xF3.., 0xF5 | corte común 2 / 3 |
| habilidad con cinemática | 0xFD/0xFE | corte común 5 |
| choque de golpes | 0xFA..0xFC | corte común 6, **0xD2** lado congelado; perdedor: corte 0x21 + jugador |
| es golpeado (reacciones) | 0xB8.. | **0xD5** lado fijo |
| rival en estado concreto | — | 0xB8 / 0xD6 se copian del rival (`BtlOpp_MirrorFlags`) |

Entrada al combate: animaciones de cámara CMAn 40..42 (`DemoCam_PlayObjAnim`).

## 4. Datos del disco

- **Cortes** (registro de 0x24 bytes, `ChrCamCutDef`): nodo que orbita (A → A2), nodo al que mira (C → C2), yaw (°,
  relativo al rumbo del luchador), pitch (°), distancia (en alturas de cuerpo), cada uno con su delta a lo largo del
  corte; duración en segundos (× 30 fotogramas); flags de corte (SNAP, RATE, PRIORITY = pantalla completa, HOLD = se
  mantiene hasta que la acción lo termine, SET_SIDE) y de definición (seguir nodos, del rival, punto medio, escala
  mínima 15).
  - Tabla **común**: archivo 2, palabra 5 — 40 cortes.
  - Tabla **propia**: modelo, miembro 0x1B — 10 cortes por personaje (usos en la sección 3).
- **Animaciones de cámara `CMAn`** (`DemoCamAnim`): modelo, miembros 36..42; canales pos.x/y/z, rot.x/y/z con claves
  `{tiempo, valor}`, longitud ~140; se reproducen a 2.0 por actualización relativas a la matriz del luchador.
- **Corte por ataque**: tabla de ataques (archivo 2, palabra 7), bytes `+0x11` (corte), `+0x12` (alternativo),
  `+0x14 & 0x20` (elegir por el lado de la cámara; si no, por paridad de fotograma).

## 5. Comprobaciones (todas correctas)

- 0 errores en Goku (Mid), SSJ, Gohan (Mid), SSJ, SSJ2 y Goku (Early): todos los nodos de los cortes existen en el
  esqueleto de su personaje; claves de las 7 animaciones CMAn en orden y dentro de su longitud.
- La tabla común (40) cubre todos los índices que pide el código (32 distintos, máximo 0x22).
- Los 18 cortes comunes con duración 0 que pide el código tienen **HOLD** (los sostiene la acción).
- Pares que el código elige por el lado de la cámara o por jugador: **7/7 en lados opuestos**; 6/7 espejos exactos
  (0x08/0x09 cambia además el encuadre). Los pares por paridad (0x07/0x0A, 0x0D/0x0E) son variantes.
- Visual: [`cortes_goku_mid.png`](cortes_goku_mid.png) — cámara colocada como el juego al inicio y al final de cada
  corte propio: técnica 2 acaba en primer plano de la mano (donde se carga el Kamehameha), transformación empieza en la
  cara y se aleja, inicio de Ultimate en plano bajo que gira, agarres A/B en espejo.

## 6. En el port (test_1)

Aplicado en `Logic/src/camara/camara_juego.rs` (test de batalla):
- lock-on con el preset 0, objetivo a 0.7 de la altura, yaw al 25 % por actualización, escala por distancia al rival,
  subida/acercamiento por la altura relativa, **lado al límite al fijar el objetivo** y giro lateral con las
  fórmulas de `ChrCam_CalcLockOn` (el personaje queda a un lado y el rival hacia el centro);
- libre: el stick gira la cámara en neutral / andar / carga / guardia / vuelo (0xC9); en dash sigue el rumbo (0xCA) con
  seguimiento 0.25 (0xD0);
- suavizado `0.2 + 0.2·dist/altura` con aproximación 0.4/30; balanceo en vuelo;
- cortes propios del personaje leídos del disco (`c<pers>_param.bin`, +0x480): técnica L+△ → corte 0, L+↑+△ → 1,
  Ultimate L+↓+△ → 3 y luego 2; transformación (SELECT) → 4, 5 mientras espera y 6 al cerrar; volver a la base →
  corte común 0 (`assets/comun_cortes.bin`). Flags de los cortes como el juego: HOLD (lo termina la acción,
  `ChrCam_EndCut`; las técnicas de rayo, que en el port son una sola acción, lo sueltan a los 1,2 s), SNAP*, RATE*,
  nodos *_TRACK; ritmo 1 con el reloj parado; temblor (`CamShake_*`).
- secuencia de una técnica de rush: animación de cámara "CMAn" de la técnica (`c<pers>_camtec.bin`, cámara de
  demostración de `EftRushShot_StartCam`), relativa al atacante, con el tiempo de la secuencia.
- No incluido: colisión con el escenario, plano tras la cabeza, cortes con el rival (OPP/MID), cambio de
  lado con el stick derecho (no hay en PSP) y cambio de preset (SELECT es transformar).
Prueba: `BT3Assets/capturas/prueba_camara.png`, `prueba_camara_2.png`.