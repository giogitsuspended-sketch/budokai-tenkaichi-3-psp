# Colisiones del escenario

Diseño: `COLISIONES_DISENO.md`. Plan: `COLISIONES_PLAN.md`. Estado: luchadores (suelo, paredes, límites, caída),
cámara y disparos hechos y confirmados en la PSP real (Col 50–140 µs); `BT3Extractor.exe` también escribe
`e<NN>_col.bin`, con los mismos bytes que el script de Python.

## Cómo se hace para un mapa

1. `BT3Extractor.exe` (con los demás datos) o
   `python3 Scripts/extraccion/export_psp_colision.py <PZS3US1.AFS original> BT3Assets/psp/assets <escenario>`
   escriben `e<NN>_col.bin`, con los mismos bytes. El extractor escribe los escenarios que están en su lista `CIELOS`. (los 40 escenarios caben en 512 KB; el peor, el 3, ocupa 340 468 bytes).
2. Añadir el escenario a `escenario::ESCENARIOS` (`Logic/src/graficos/escenario.rs`): al elegirlo en el menú Mapa,
   `main.rs` carga el terreno y `colision::cargar(esc)`.
3. Comprobar: `python3 -m unittest test_export_psp_colision test_colision_cruce` (en `Scripts/extraccion`) y
   `cargo test -p sim --release` (en `Scripts/simulador_batalla`).

Sin el archivo, o con «Colisiones: No» en el menú Mapa, todo va como antes: suelo a 0, radio 55 m, techo 12 m.

## Formato `e<NN>_col.bin` ("BT3C" v1, little endian)

| Sección | Tamaño | Contenido |
|---|---|---|
| cabecera | 64 B | "BT3C", versión, vértices, triángulos, celdas x, celdas z, índices; f32 celda (8 m), origen x, origen z, radio, techo, suelo; 12 B a 0 |
| vértices | 12 B | f32 x, y, z (m, Y arriba) |
| triángulos | 32 B | 3 × u16 vértice, u16 0, u32 flags del juego, f32 nx, ny, nz, d, y mínima |
| celdas | 8 B | u32 primer índice, u16 cuántos, u16 0 |
| índices | 2 B | u16 triángulo |

Viene de la malla de colisión del juego (zonas en `m+0x38/0x3C`, límites en `m+0x40`; ver la cabecera de
`export_psp_colision.py`). Se quitan los triángulos no sólidos (0x08000000), los repetidos y los degenerados, y los
que quedan fuera del círculo de radio + 10 m.

## Consultas (`Logic/src/combate/colision.rs`; referencia en Python: `colision_ref.py`)

- `suelo(x, z, y_desde)`: StgGround_TestTri. El triángulo sólido que mira hacia arriba más alto bajo `y_desde`.
- `mover_esfera(desde, hasta, radio)`: StgCol_SplitStep + StgCol_PushSphere. Pasos de radio / 2; tras cada paso
  cada triángulo que toca la esfera la empuja.
- `barrer_esfera(a, b, radio, camara)`: ColSweep_TestTri. Solo caras de frente; cara, esquinas, aristas; la cámara
  ignora 0x04000000.

## Luchadores (`colision::Cuerpo`, en `Batalla` y `Rival`)

Cada paso de 60 Hz, después de `paso` y del movimiento de raíz (`main.rs`, también en el simulador):

1. esfera del cuerpo (radio 0,41 m; centro sobre los pies a la altura del nodo 0x11, el pecho, + 0,12 m, y al
   menos radio + 0,12 m), barrida desde la del paso anterior (`BtlObjBody_UpdateSphere`, `StgCol_UpdateFighter`);
2. sonda del suelo desde el centro de la esfera (`StgGround_UpdateFighter`);
3. `actualizar_suelo` (`BtlColl_UpdateGround`): margen de pegado = avance horizontal de una actualización + 0,1 m
   si estaba en el suelo; dentro del margen se pega al suelo y aterriza.

Las comprobaciones de «en el suelo» del port (antes `pos[1] <= 0`) usan la altura sobre `cuerpo.suelo`. El radio
del escenario es `radio − 10 m − radio del cuerpo` y el techo `techo − media altura` (`BtlMove_ClampToStage`).

## Lo que no es del juego

- La rejilla de 8 m en vez del árbol de cajas de cada zona (mismos triángulos candidatos).
- Las aristas del barrido como cilindro en 3D; en un empate, otro orden de triángulos.
- El margen de pegado se anula cuando la velocidad vertical es hacia arriba (el original lo hace con los flags
  0xE / 0x58 / 0x24, que el port no tiene). El port aterriza si no sube (el original, si su avance vertical es hacia
  abajo: su gravedad actúa también en el suelo). Sin el flag 0x10 (forzar el suelo).
- El radio del cuerpo es siempre 0,41 m (el port no exporta el parámetro del modelo; el original lo hace crecer
  desde 0,4 m, diferencia de 1 cm). Más de 5 m en un paso es una colocación: sin barrido.
- El rival (muñeco) no tiene nodos: su pecho está a 0,6 × 1,8 m. Conserva su radio propio de 15 m.
- En las secuencias de rush, la altura mínima del rival colocado es el suelo del atacante.
- Al empezar, al cambiar de mapa o al activar las colisiones (primer paso tras `Cuerpo::reiniciar`), si la sonda no
  encuentra suelo bajo la esfera, se busca desde arriba y el luchador sube a él (el original coloca a los luchadores
  en el suelo con Action04, que el port no tiene).
- Los repetidos son los mismos vértices con el mismo giro y los mismos flags; las dos caras de una plataforma se
  quedan.

## Lo que se ha visto en el Yermo

- El suelo de colisión coincide con el terreno dibujado del LOD 0 (300 puntos al azar: diferencia 0,000 m).
- En el suelo jugable no hay paredes verticales: las caras de más de 60° son acantilados a 6–25 m de altura y los
  salientes del borde (`colision_ref.py <archivo> buscar`). Andando se suben las laderas; las paredes se tocan
  volando.
- Las rocas que se rompen son objetos del escenario (`StgCol_FighterBreakObj`), no están en la malla de las zonas:
  quedan fuera de este trabajo.
- En un rincón cóncavo, empujando 10 cm por paso, la esfera queda hasta 4 cm dentro (empuje de un triángulo tras
  otro, como el original); no atraviesa.

## Reacciones del original a la altura sobre el suelo (tarea 4)

Las llamadas a `BtlAct_GetHeight`, `BtlAct_GetFramesToGround` y `BtlAct_GetHeightRatio` (unidades del juego: 10 = 1 m;
`BTL_KMH(50)` = 0,046 m). En el port, «altura» es `pos[1] − cuerpo.suelo`.

| Original | Qué decide | En el port |
|---|---|---|
| `btl_act_a.c:121` WaitHandler | animación de espera en el aire (> 0,5 m) | no portada (el port no tiene la acción de espera) |
| `btl_act_a.c:151` WaitHandler | efecto 0x3A / 0x3B según > 0,5 m | no portada (sin esos efectos) |
| `btl_act_a.c:416` RushHandler | ataque de tabla 0x7B / 0x7C por proporción de altura < 0,5 | no portada: el port aproxima la cadena sin la tabla 7 |
| `btl_act_a.c:2864` LaunchedHandler | 0xDB a < 2 actualizaciones del suelo → 0xDC | `rival.rs` Lanzado (altura + 2·vy ≤ 0) |
| `btl_act_a.c:2980` ActionCFtoD1 | > 1 m: frena la vertical; si no, cae | `rival.rs` Empujado |
| `btl_act_a.c:3115` KnockBackHandler | 0xBF a más de una altura del luchador y > 60 % → caída 0xD9 | `rival.rs` Retroceso |
| `btl_act_a.c:3454` LieDownHandler | sin 0xF (ahora y antes), sin 0x1F, > 0,3 alturas → 0xD9 | `rival.rs` Tumbado |
| `btl_act_a.c:3531` FallHandler | < 2 actualizaciones, 0xF o 0x1F → aterriza | `rival.rs` Cayendo (con la pared) |
| `btl_act_d.c:388` NeutralHandler | < BTL_KMH(50) → deja el vuelo (0xE) | `batalla.rs` Neutral |
| `btl_act_d.c:988` JumpAirHandler | 0x21 a < 3 actualizaciones → 0x22 | `batalla.rs` caída del salto (altura < −3·vy) |
| `btl_act_d.c:1145` DescendHandler | < 1 actualización → 0x2D | `batalla.rs` bajar (altura < −vy) |
| `btl_act_d.c:1365` FastDescendHandler | < 0,3 s → parar | `batalla.rs` bajada rápida |
| `btl_act_d.c:1476` HomingDashHandler | < 2 m: efecto de polvo 0x35 | no portada (sin el efecto) |
| `btl_act_e.c:300` StepHandler | < 0,5 m → deja el vuelo | `batalla.rs` Paso |
| `btl_act_f.c:2441` SuperRushSequenceHandler | pega la pareja al suelo al colocarla | aproximada: la secuencia no baja del suelo del atacante |
| `btl_act_f.c:2802` SuperRushFinishHandler | < 0,5 m al acabar → en el suelo (0xF) | no portada (el final de la secuencia del port no la tiene) |
| `btl_act_h_b.c:1072` TransformE | < 0,5 m: sonido y temblor | no portada (sin sonido de la transformación) |
| `btl_act_j.c:1204` GetEvasionAttack | 0x8C / 0x8B por proporción > 0,5 | no portada (sin el ataque de evasión) |
| `btl_char_action.c:1414` Action04 | coloca en el suelo al empezar | no portada (posiciones de salida pendientes) |
| `btl_char_fx.c:1422` FireKiBlast | > 3 alturas: sin dispersión vertical | `batalla.rs` disparo del ki blast |

Además, el margen de pegado se anula con el vuelo (flag 0xE), como en `BtlColl_UpdateGround`.

## Cámara y disparos (tareas 5 y 6)

- Cámara del luchador (`camara_juego.rs`, `BtlCam_TraceStage`): esfera de 0,2 m de la mira al ojo; si toca, se
  dibuja en el contacto. El ojo suavizado no cambia (como `cam->eye` frente a `cam->pos`). Las caras 0x04000000 no
  cuentan. La cámara de demostración de las técnicas barre desde la base del atacante a 1 m de altura (el original,
  desde `BtlCharApi_GetCamUnk460`, que el port no tiene).
- Ki blasts y técnicas (`batalla.rs`, `EftDet_TestStage`): cada paso, la cabeza barre del punto anterior al nuevo con
  el radio del disparo (al menos 0,008 m). Si toca el escenario antes que al rival, el blast desaparece y el rayo se
  queda cortado en el contacto. Los disparos viven hasta 1,5 radios del mapa.

## Pendientes

- Agua (flags 0x11 / 0x12) y los escenarios 4 y 27 (vacío: `BtlChar_IsStage4Or27`).
- Objetos destructibles del escenario (rocas que se rompen, `StgCol_FighterBreakObj`, `EftDet_TestStage` con objetos):
  no están en la malla de las zonas.
- Las reacciones de la tabla marcadas «no portada» y sus efectos (polvo del dash, efectos de espera, sonido de la
  transformación).
- Solo el Yermo (escenario 0) tiene terreno en el port; los otros 39 se exportan igual cuando lo tengan.
