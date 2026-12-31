# Efectos de las habilidades: diseño

Fecha: 03-12-2026. Autor: Claude, con el usuario. Estado: pendiente de la aprobación del usuario.

## Intención

Que en la PSP se vean las animaciones de efectos **del juego original** en todas las habilidades: ki blasts, técnicas
(Blast 2: Kamehameha, Masenko…), Ultimates y skills (Blast 1), con sus texturas, sus emisores y sus tiempos, **en su
sitio** (nodo de la mano, dirección al rival, tamaño según la carga). Criterio del usuario: **máxima fidelidad** con el
original. Hoy el port dibuja los disparos como dos cajas de color (`escena::dibujar_disparo`).

- **Objetivos**:
  - los 6 personajes del port (c0 Goku Early, c1 Goku Mid, c2 Gohan Mid, c14, c15, c16 sus transformaciones): sus
    5 ranuras (skills r0 / r1, técnicas r2 / r3, Ultimate r4) y sus ki blasts;
  - los impactos y explosiones al golpear (paquete común);
  - la línea de tiempo de efectos del juego decide lo que hoy el port aproxima: fin de la carga (flag 0xA7), fin del
    rayo (0xA8) y radio de golpe (anchura de la estela), para que lo que se ve y lo que golpea coincidan;
  - de paso, el aura de carga (`carga.rs`) queda completa: usa los mismos tipos de parte (9, 14, 16, 18).
- **No objetivos (para más adelante)**: choque y lucha de rayos (el port no tiene la mecánica), destrucción del
  escenario, agua, efectos de transformación / fusión, brillo de Max Power (`EftGlow`), desvío / reflejo de ki blasts,
  personajes que el port aún no carga.
- **Anti-objetivos**:
  - efectos inventados, recolocados a ojo o simplificados sin decirlo (si algo no cabe en el presupuesto, se pregunta
    al usuario, no se recorta en silencio);
  - que el cuadro pase del presupuesto (CPU ≤ 1000 µs de más, `REGLAS_DEL_PROYECTO.md` §7; el GE ya va a ~17,7 ms
    en el Yermo);
  - que algo del juego salga de `BT3Assets`.

## Lo que hay en el juego (comprobado en `Source/repo` y con sondas sobre el AFS original)

### Datos

- **Archivo de técnicas** de cada personaje: id `0x599 + pers × 10` (el +9; usar el AFS original, en el de la PSP está
  reducido). Es un paquete de 6 miembros, ya volcados por `extract_tecnicas.py` (`BT3Assets/tecnicas/`):
  - r0..r4 = el paquete de efectos de cada ranura (fighter obj `+0x9C[ranura]`, `EftShot_GetCharPack`);
  - r5 = paquete común del personaje (obj `+0x58`, `BtlScene_GetCharPackEntry`): entrada 2 aura de carga (ya
    exportada como `c<pers>_carga.bin`), 3 ki blasts de la clase 1 (20 tareas), 4 ki blasts de las demás (10),
    7 power-up.
- **Paquete de una técnica**: la entrada 4 (base 1) es la cabecera del conjunto de emisores
  (`EftEmit_LoadSet(src, set, 0, pack, 0, 4)`, `eft_j.c` / `eft_k.c`); las siguientes, en orden, los recursos de cada
  grupo (paquetes de texturas) y las definiciones de cada emisor (a, y b salvo en los tipos 2 y 14). La entrada 1 es,
  según el id de la técnica, un modelo, una hoja de texturas propia o nada.
- **Paquete común** (archivo común 3, `BtlScene_GetCommonEntry`, el mismo del que ya salen `aura_tex.bin` /
  `aura_prm.bin`): impactos `EftImpactMgr_Init` = conjuntos 0xC, 0x20, 0x25, 0x4C, 0x66, 0x73 (golpe) y 0x88, 0x91,
  0xA4, 0xB9, 0xF2, 0x11A, 0x137, 0x158 (explosión).
- **Tipos de parte** que usan los 6 personajes (sonda `tipos_packs.py`): 2 rayos (`EftRays`, eft_o.c), 5 partículas
  (`EftPtcl`, ya en `ptcl.rs`), 9 cuadros (`EftQuad`, eft_x_c / eft_y), 10 anillos (`EftPart10`, eft_w / eft_x),
  14 sprites animados "V000" (`EftAnimPart` + `EftSprAnim`, eft_aa / eft_ae), 15 cadena de sprites (`EftLink`,
  eft_v_c / eft_w), 16 sprites de cara a la cámara (`EftLine` / `EftBill`, eft_y / eft_z), 17 cinta (`EftRibbon`,
  eft_ab_c / eft_ac: el cuerpo del rayo), 18 rayos en cadena (`EftChain`, eft_s / eft_t).
  Ejemplo: Kamehameha de Goku Mid (r2) = 2, 5 (17 emisores), 14, 16, 17, 18.
- **Clase de efecto de cada ranura** (`EftShotParam.type`: skill `+0x60[i]`, técnica `+0x138[i]` del modelo;
  `gEftShotClass`), leída del disco (a confirmar al portar cada una):

  | Pers | r0 | r1 | r2 | r3 | r4 |
  |---|---|---|---|---|---|
  | c0 | 0 | 0 | 0 | 2 | 9 |
  | c1 | 0 | 0 | 0 | 2 | 0 |
  | c2 | −1 | 0 | 0 | 2 | 0 |
  | c14 | −1 | 0 | 0 | 1 | 0 |
  | c15 | 0 | 0 | 0 | 2 | 0 |
  | c16 | 0 | 0 | 0 | 1 | 9 |

  −1 sin efecto; 0 `EftBlast` (rayo / blast simple, eft_j.c); 1 `EftVolley` (ráfaga de hasta 30, eft_h.c);
  2 `EftShotTech` (hasta 14 objetos de blast, eft_j / eft_k + `EftBlastObj` eft_o_b.c); 9 `EftRushShot` (proyectil de
  técnica de golpes, eft_k / eft_l, con modelos).

### Comportamiento que hay que replicar

- **Línea de tiempo** (`EftTechEvt`, eft_k.c): los eventos de cada cuadro salen de los atributos de la animación del
  luchador (0x200 START → 2, 0x400 FIRE → 4, 0x800 END → 8, 0x1000.. → 0x10..; 0x400 = abortado) o de seis
  fotogramas de la definición. Al START arranca el temporizador de disparo (adelanto 0.85 s, 0.8 en algunas, por id en
  la Ultimate, `EftShot_Start`); al acabar pone **0xA7** (fin de la carga). Al FIRE arranca el de fin (vida de la
  definición − 1); a 0, END cada cuadro. Ojo: el juego los avanza en el **dibujo**; el port lo hará en la
  actualización, una vez por paso de 30 Hz.
- **Rayo / blast (clase 0)**: START apunta; FIRE pone la cabeza en el nodo de la boca con velocidad = dirección ×
  `shotSpeed`; cada paso cola = cabeza, persecución opcional (`EftAim_Home`), cabeza += velocidad; END o ABORT empieza
  el final; la tarea muere tras los cuadros de final del conjunto. Un registro de golpe por paso: **radio = radio del
  objeto × la pista de anchura de estela** (`EftEmit_UpdateTrailWidth`); el tamaño sigue la carga (`+0xE44`). Al
  terminar, **0xA8** al luchador.
- **Biblioteca de emisores** (eft_h / eft_i): seis huecos de nodos ligados a los nodos del modelo la primera vez que
  se ve cada evento y muestreados cada paso (el evento 0x400 los congela), banderas por emisor (`EftEmit_GetFlags`),
  creación por tipo (`EftEmit_Spawn`). El port ya tiene `LoadSet`, `InitState`, `GetFlags` y `Spawn` del tipo 5 en
  `carga.rs`.
- **Ki blast** (`EftKiBlast`, eft_r.c): sale en el evento de animación 4 (`BtlFx_FireKiBlast`) desde el nodo del
  evento, "anterior" en el nodo 0x11; conjunto r5[3] o r5[4] según la clase; al golpear, impacto del paquete común.
- Los efectos avanzan a pasos fijos de 1/30 s y no hacen nada en pausa ni en hit-stop. Usan `rand()`; el port usa su
  propio generador (como `ptcl.rs`).

## Enfoques considerados

- **A. Portar el sistema de efectos del juego tal cual** (elegido por el usuario): biblioteca de emisores, los 9 tipos
  de parte, los módulos de cada clase y la línea de tiempo, que pasa a gobernar 0xA7 / 0xA8 / radio. Lo más largo;
  única opción que hace coincidir lo que se ve con lo que golpea.
- B. Solo lo visual sobre los tiempos aproximados actuales: más rápido, pero rayo dibujado y rayo que golpea se
  separan. Descartado (contra la fidelidad).
- C. Pre-renderizar secuencias de sprites en el exportador: casi gratis en CPU, pero los efectos dependen de nodos,
  distancia al rival, cámara y azar; no quedarían en su sitio. Descartado.

## Diseño

### Exportador (Python en WSL; C# después de la foto)

- `Scripts/extraccion/export_psp_efectos.py` (nuevo), con el formato "BT3C" v1 de `export_psp_carga.py` (entradas del
  paquete del juego con la misma numeración, bytes tal cual; los paquetes de texturas convertidos a "BT3T"; modelos
  de efecto convertidos con `export_psp_model.py` si una técnica los usa):
  - `c<pers>_r<n>.bin`, n = 0..4: el paquete de efectos de cada ranura (no se escribe si la ranura no tiene efecto);
  - `c<pers>_kb.bin`: r5[3] y r5[4] (ki blasts) en un solo archivo;
  - `comun_eft.bin`: las entradas del archivo común 3 que usan los impactos (los 14 conjuntos y sus recursos).
- Pruebas en Python (`test_export_psp_efectos.py`): formato, que cada conjunto se pueda volver a recorrer como en
  `EftEmit_LoadSet`, tamaños de los 6 personajes.
- `BT3Extractor.cs` (`ExportarEfectos`) con los mismos bytes y `huellas.txt` regenerado **después** de que la foto de la
  PSP confirme cada punto de control (cuidado con `Math.Min` / `min()` en empates).

### Port (`Logic/src/efectos/`, nuevo)

- `emisor.rs`: la biblioteca de emisores sacada de `carga.rs` (LoadSet, InitState, GetFlags, Spawn, huecos de nodos,
  anchura de estela). `carga.rs` pasa a usarla.
- `partes/`: un archivo por tipo de parte (2, 5 movido de `ptcl.rs`, 9, 10, 14, 15, 16, 17, 18), traducción del C con
  la función de origen en cada valor, como en `aura.rs` / `ptcl.rs`. Cada uno separa la simulación (pura, compilable
  en el simulador del PC) del dibujo (GE).
- `linea_tiempo.rs`: `EftTechEvt` y los temporizadores de `EftShot_Start`.
- `tecnicas.rs`: ranuras (`EftShot`) y los módulos de las clases −1, 0, 1, 2 (+ objetos de blast) y 9.
- `kiblast.rs` y `impacto.rs`.
- Reservas fijas en `static` (nunca locales de `psp_main_inner`); nada de dividir por cero (la PSP real cuelga).
- Los paquetes de un personaje (5 ranuras + ki blasts) se cargan con el personaje en un búfer estático dimensionado
  con el mayor de los 6 medido por el exportador (y el rival, que hoy es el mismo personaje, los comparte);
  `comun_eft.bin` una vez al entrar en batalla. La RAM se mide en el OSD en cada punto de control.
- Simulación a 30 Hz (un paso cada dos cuadros de 60, como el aura), dibujo cada cuadro. Búferes que el GE lee,
  duplicados por `crate::par()`; esperar al GE antes de recargar texturas.

### Unión con el combate (`batalla.rs`, `rival.rs`, `main.rs`)

- `batalla.rs` sigue con la máquina de acciones; la línea de tiempo le da 0xA7 / 0xA8 en lugar de "una vuelta de la
  animación +1" y `shotTime`.
- Los `Proyectil` de técnicas pasan a ser los objetos de los módulos de efectos; cada paso publican cabeza, cola y
  radio (con la anchura de estela) y la detección de golpes y de escenario actual (`mover_proyectiles`,
  `colision.rs`) los consume; el resultado vuelve al módulo (golpe → impacto y final).
- Ki blasts: misma idea con `EftKiBlast`.
- OSD: `Ef` = µs de CPU de los efectos del cuadro y número de partes vivas.

### Puntos de control (foto en la PSP real; parar y esperar)

1. Kamehameha de Goku Mid (c1 r2): esfera en las manos, rayo, final, impacto en el muñeco. Trae la línea de tiempo, la
   clase 0 y los tipos 2, 5, 14, 16, 17, 18.
2. Ki blasts de los 6 personajes e impactos.
3. El resto de las ranuras de clase 0 (técnicas, Ultimates, skills).
4. Clase 2 (objetos de blast) y clase 1 (ráfaga).
5. Clase 9 (Ultimates de golpes de c0 / c16, con modelos).
6. Aura de carga completa (tipos 9, 14, 16, 18 y la ráfaga a ki lleno).

En cada uno: pruebas del simulador (tiempos de 0xA7 / 0xA8 por técnica, radio con la anchura de estela, posición de la
cabeza respecto al nodo), PPSSPP (`probar_ppsspp.ps1`), y la foto en la PSP con el OSD. El usuario compara con el
original. Entrada en `Docs/port/CAMBIOS.md` (`RemakePSPAlpha_26`) en cada paso.

## Qué queda al constructor

- El orden interno de las tareas de cada punto de control y los nombres de tipos y funciones.
- Detalles de los formatos que no cambien lo de arriba (alineación, orden de las entradas dentro de `comun_eft.bin`).
- **Decisión mía, corregible**: las capas de mezcla del GS que la PSP no tiene (contexto 2: resta, `Cd · (1 + As)`) se
  aproximan como en `ptcl.rs` (normal / aditiva) y se anotan en cada parte; si en la foto se nota, se pregunta.
- **Decisión mía**: si una técnica pasa del presupuesto, se para y se pregunta al usuario con las medidas, sin recortar
  emisores por cuenta propia.
- **Decisión mía**: sin orden de profundidad entre efectos (como el original con su capa y como `aura.rs`).
