# Terreno de los escenarios (Yermo)

Escrito por Claude, 02-12-2026 (RemakePSPAlpha_23). Complementa `CIELO.md` (cúpula, fondo lejano, franja y nubes).

## Cómo lo dibuja el juego

`StgModel_Draw` (`src/battle/stgm_a.c`) recorre los grupos de dibujo del modelo del escenario en este orden:

| Grupo | Qué es | Estado (`StgModel_SetDrawEnv` + el del grupo) |
|---|---|---|
| 0 | cúpula del cielo | sin escritura de profundidad (ver `CIELO.md`) |
| — | `EftStageScroll` (nubes) | ver `CIELO.md` |
| 1 | BACK2 (fondo lejano) | ver `CIELO.md` |
| 2 | MAIN: el terreno | `StgModel_SetTestOpaque`: TEST 0x507FB = alfa ≥ 0x7F y profundidad ≥; solo mallas con `prog` 0; animaciones de textura |
| — | `StgModel_DrawAnims` | objetos animados |
| 3, 4, 5 | transparentes | `StgModel_SetBlendEnv`: ZMSK 1 (no escribe profundidad), TEST 0x54000 (sin prueba de alfa, profundidad ≥), DATE + FBA 1 tras un FillRect |
| 6 | escombros | `prog` 7; solo cuando el escenario se rompe |

Comunes (`StgModel_SetDrawEnv`): ALPHA 0x44 (mezcla por alfa), TEX1 0x60 (bilineal), CLAMP 0 (repetida), COLCLAMP 1.

Estructuras: `StgMMesh` (16 bytes): u16 índice de visibilidad, u8, u8 `prog` @+3, u8 alfa, relleno, u32 cadena @+8,
matriz @+12. `StgMMat`: u16 textura, u16 cantidad, mallas, animación @+8.

### Datos del Yermo (escenario 0, id 0x171)

- 25 texturas; la 0 es la del cielo (1024 × 256).
- Grupo 2: 18 materiales, ~25 700 triángulos en tiras. Grupo 3: vacío. Grupo 4: 5 materiales. Grupo 5: 2.
  Grupo 6: escombros.
- Extensión ±450 m, con un anillo de mallas hasta ~980 m.
- Color de vértice hasta 206 (sobrebrillo de la PS2, 128 = 1.0).
- Sin animaciones de textura.

## Extracción

`Scripts/extraccion/export_psp_mapa.py <AFS> <salida> [escenario]` (= `ExportarMapa` de `BT3Extractor.cs`, mismos
bytes) → `e<NN>_mapa.bin` ("BT3M" de escenario, versión 1) y `e<NN>_mapa_tex.bin` ("BT3T"). Formato completo en la
cabecera del script. Lo que hace:

- Toma los grupos 2, 3, 4 y 5. Del grupo 2 salta los materiales con la textura del cielo (ya están en
  `e00_cielo.bin`, franja baja) y las mallas con `prog` ≠ 0 (como `StgModel_Draw`). No toma el grupo 6.
- Tiras → listas de triángulos; posiciones × 0,1 en (x, −y, −z). Color: el byte RGB del juego tal cual (el port
  dibuja con Fragment2X, que dobla RGB: 128 = 1.0 y el sobrebrillo se conserva); alfa = floor(a·255/128 + 0,5).
- **Subdivisión para el GE** (no es del juego): un lado se parte por su punto medio si mide más que
  `max(8 m, 0,3 · (ρmin − 150 m))`, con ρmin la distancia mínima de sus extremos al centro del escenario. Se parte
  primero el peor lado (mayor longitud / límite) y se repite. Como en el cielo, la decisión depende solo del lado: dos
  vecinos parten igual su lado común, sin grietas. Cerca del centro (donde está la cámara) los lados quedan de ≤ 8 m;
  lejos pueden ser más largos porque la cámara nunca está cerca.
- **Celdas** de 32 m en X/Z (por el centroide del triángulo), ordenadas por (z, x). Cada celda guarda su esfera
  (centro = punto medio de la caja, radio + 0,01). Lotes ordenados por (grupo, textura, celda); cada lote guarda su lado
  más largo. Vértices sin duplicar por sus 24 bytes; índices u16.
- Yermo: 23 821 triángulos del juego → 40 467; 1115 celdas; 1837 lotes; 21 texturas. `e00_mapa.bin` 1 382 800 bytes,
  `e00_mapa_tex.bin` 874 336 bytes.

## En el port

`Logic/src/graficos/escenario.rs`; se elige en **Mapa → Mapa → "Yermo (juego)"** (por defecto). Con un escenario
cargado el plano lejano pasa a 2000 m (`escenario::LEJOS`; 200 con los mapas propios).

1. **Recorte por celdas**: cada esfera se prueba contra los planos de la vista; una celda fuera no se mira más.
2. **Estado**: como `StgModel_SetDrawEnv` (mezcla por alfa, bilineal, repetida, Fragment2X, modulación RGBA,
   profundidad ≥). Grupo 2: prueba de alfa ≥ 254 (= 0x7F del juego, en la escala de la PSP) y escritura de
   profundidad. Grupos 3–5: sin prueba de alfa y sin escritura de profundidad.
3. **Por lote, GE o CPU**: el GE de la PSP no recorta: descarta el triángulo entero si cruza el plano cercano o si un
   vértice sale de la banda de guarda (se usan 4 pantallas). Si la cámara está a más de `lado × 2,75` de la esfera de
   la celda (tan 20°: ningún triángulo del lote puede salirse de la banda) el lote va entero al GE con
   `sceGumDrawArray` indexado, desde memoria. Si no, va por la CPU:
   - profundidad de vista por vértice; triángulos con los tres vértices lejos → índices al búfer original;
   - los tres detrás del plano cercano → fuera;
   - si no, x/y en pantalla (perezoso) y rechazo por el plano de la pantalla (1,5 × ancho, 1,1 × alto);
   - dentro de los 5 planos de guarda → índices; los tres fuera del mismo plano → fuera;
   - el resto se recorta solo contra los planos que viola y sale en coordenadas del mundo (el GE los transforma
     como al resto).

Depuración (segunda línea): `G` = lotes por el GE, `C` = lotes por la CPU, `R` = triángulos recortados; tercera
línea: `Map` = µs de CPU de `Escenario::dibujar`.

### Medido en PPSSPP

| Vista | Triángulos | Llamadas | Lotes GE / CPU | Recortados | CPU del mapa |
|---|---|---|---|---|---|
| Menú (cámara inicial) | 19 111 | 736 | 635 / 19 | 8 | 1,65 ms |
| Menú (girada) | 16 734 | 545 | 439 / 19 | 8 | 1,61 ms |
| Menú (mirando al suelo) | 4 576 | 96 | 0 / 19 | 0 | 1,29 ms |
| Test de batalla | — | — | — | — | ~2,0 ms |

Antes de optimizar el camino de la CPU el mapa costaba 2,6 ms. 60 FPS en todos los casos. **No probado en la PSP
real.**

## Simplificaciones (pendiente)

- Sin `StgModel_DrawAnims` (objetos animados), sin escombros (grupo 6) ni rotura del escenario, sin animaciones de
  textura (el Yermo no tiene).
- Colisiones: la malla de colisión del juego (`e<NN>_col.bin`, ver `COLISIONES.md`): suelo, paredes, límites, cámara y disparos.
- No se replica la mezcla de un solo paso de los grupos 3–5 (DATE / FBA tras el FillRect): se dibujan con mezcla
  normal y sin escritura de profundidad.
- El recorte es por celdas de 32 m, no con el árbol de visibilidad del juego (`visIdx`).
- La franja baja del cielo sigue sin profundidad (`CIELO.md`).
- Con el plano lejano en 2000 m la precisión de profundidad es menor cerca de la cámara; no se ha visto parpadeo.
- Coste restante: ~1 µs por llamada al GE (~500–800 llamadas); se podría bajar juntando lotes lejanos o con la VFPU.
- Todos los escenarios (0–34) se exportan con `Scripts/exportar_psp/exportar_todo.sh` (desde 2026-12-09, EXPORTAR_TODO):
  el índice `escenarios.bin` lista los que tienen terreno y el menú Mapa los ofrece; cada uno se carga en un bloque
  pedido al elegirlo (`graficos/reserva_esc.rs`, tope 12 MB). Rendimiento por escenario: `RENDIMIENTO_ESCENARIOS.md`.

## Diagnóstico del GE (fase 0 de `LOD_PLAN.md`, 03-12-2026)

En la PSP real el terreno dejaba el juego a 15 FPS (GE 50 ms). Para saber qué lo causa, el menú **Mapa** tiene
cuatro opciones (`escenario::Diag`; no son del juego): **Terreno** sí/no, **Transparentes** (grupos 3–5) sí/no,
**Caras traseras** no / antihorario / horario (recorte de caras del GE solo en el grupo 2) y **Filtro** bilineal /
cercano.

Línea de depuración con un escenario cargado: `FPS`, `Tm` triángulos del terreno enviados al GE, `Lm` llamadas del
terreno, `T<niveles 1 y 2>/<nivel 0>` teselas dibujadas, `G`/`C` lotes por el GE / por la CPU, `R` triángulos
recortados; tercera línea `Map` = µs de CPU de `Escenario::dibujar`. Ya no hay medidas temporales.

En PPSSPP (menú, cámara inicial): Tm 18 714, Lm 207, T 71/47, Map ~290 µs. Caras traseras "horario" borra el suelo
visible y "antihorario" deja la imagen igual: el terreno del Yermo está en sentido antihorario visto de frente.

### Medido en la PSP real (03-12-2026, vista del menú con la cámara inicial)

| Opción | FPS | CPU | GE | Tm | Lm | Map |
|---|---|---|---|---|---|---|
| Todo por defecto | 20 | 3049 | ~39 300 | 18 714 | 207 | 737 |
| Terreno: No | 60 | 2559 | 4894 | 0 | 0 | 1 |
| Transparentes: No | 20 | 3462 | 30 255 | 14 049 | 128 | 664 |
| Caras traseras: Antihorario | 20 | 3471 | 32 594 | 18 714 | 207 | 722 |
| Filtro: Cercano | 20 | 3453 | 30 930 o 38 930 (foto borrosa) | 18 714 | 207 | 728 |
| Texturas: No | 30 | 3445 | 17 981 | 18 714 | 207 | 705 |
| Filtro: Cercano (repetida) | 20 | 3452 | 35 866 | 18 714 | 207 | 708 |

Lectura: el terreno cuesta ~34 ms de GE para ~18 700 triángulos (~1,8 µs por triángulo, muy por encima de lo
normal en el GE). Los transparentes (4 700 triángulos) ~9 ms y las caras traseras ahorran ~7 ms: pesa el
relleno y la lectura de texturas, no solo el número de triángulos. Sospecha principal: texturas repetidas y sin
mipmaps en el terreno lejano (cada píxel cae en otra zona de la textura y la caché de texturas del GE falla; el
filtro cercano no lo evita). Confirmado: sin texturas el GE baja de ~39 a 18 ms. Las texturas cuestan ~21 ms; el resto del terreno ~13 ms.

## Mipmaps y caras traseras (tarea 6 de `LOD_PLAN.md`, 03-12-2026)

Por las medidas de arriba se adelantó la tarea 6. No son del juego (el GS de la PS2 dibujaba sin mipmaps).
- `e00_mapa_tex.bin` pasa a BT3T **versión 2**: cada textura con sus mipmaps (regla en
  `Scripts/extraccion/mipmaps_psp.py`, con pruebas en `test_mipmaps_psp.py`; el mismo cálculo en `MipmapsPsp` de
  `BT3Extractor.cs`, mismos bytes). 874 336 → 1 159 296 bytes (+284 288 de mipmaps). `comprobar_mapa.py --tex`
  comprueba el archivo. HUD, aura y cielo siguen en la versión 1.
- `texpack.rs` lee las dos versiones, reordena para el GE también los niveles y los pone con `sceGuTexImage`.
- `escenario.rs`: filtro bilineal dentro del nivel y el nivel más cercano (`LinearMipmapNearest`), nivel automático
  del GE. Opción **Mipmaps** sí/no en el menú Mapa para comparar.
- **Caras traseras antihorario por defecto** (el terreno es antihorario; la imagen no cambia).
- Las listas del GE crecen de 586 768 a 968 384 bytes (cada cambio de textura pone sus niveles); se reducen con los
  dos niveles de la tarea 5.
- PPSSPP: el suelo lejano se ve más suave, sin huecos; los árboles (prueba de alfa) siguen enteros; HUD igual.

Medido en la PSP real con mipmaps y caras traseras (03-12-2026):

| Vista / opción | FPS | CPU | GE | Tm | Map |
|---|---|---|---|---|---|
| Menú, por defecto | 30 | 3945 | 18 530 | 18 714 | 854 |
| Menú, Mipmaps: No | 20 | 3907 | 37 913 | 18 714 | 862 |
| Test de batalla, por defecto | 30 | 7297 | 17 838 | 14 501 | 847 |

Los mipmaps quitan casi todo el coste de las texturas (~19 ms; el GE queda como con "Texturas: No"). Queda ~13 ms
de GE del terreno. Nueva opción **Pixeles: Solo 1** (recorte de pantalla de 1 x 1 mientras se dibuja el terreno: el
GE procesa todo menos el relleno) para separar el coste de triángulos y estados del de píxeles.
Ojo: el GE empieza al acabar la CPU (`sceGuFinish`), así que el cuadro dura CPU + GE: en batalla 7,3 + 17,8 ms.

| Vista / opción (con mipmaps) | FPS | GE | Tm |
|---|---|---|---|
| Menú, Pixeles: Solo 1 | 30 | 17 534 | 18 714 |
| Menú, Transparentes: No | 30 | 14 868 | 14 049 |

Sin rellenar píxeles el GE baja solo ~1 ms: los ~12 ms que quedan del terreno son de procesar triángulos y vértices
(~0,7 µs por triángulo, unos 0,25 µs por vértice: el GE transforma los 3 vértices de cada triángulo de la lista).
Lo que lo baja: menos triángulos (sin el nivel de 2 m y con LOD 1 simplificado) y vértices más pequeños.

## Dos niveles (versión 3) y recorte ajustado (tareas 3–5 de `LOD_PLAN.md`, 03-12-2026, aún sin simplificar)

- `e00_mapa.bin` **versión 3** (formato en la cabecera de `export_psp_mapa.py`; Python y C# dan los mismos bytes):
  raíces de 128 m (LOD 1, trozos de hasta 32 m) e hijas de 32 m (LOD 0, trozos de 8 m, lotes por cuadrados de 8 m).
  Ya no hay nivel de 2 m. Cada tesela lleva su `error` (0 hasta que llegue la simplificación). 7 383 008 → 2 948 736
  bytes; listas del GE 506 272 bytes (búfer de 576 KB). RAM del OSD en PPSSPP 16 565 → 12 090 KB.
- `escenario.rs`: una tesela se usa tal cual solo si es segura para el GE y su error se ve como `UMBRAL_PX` (1 px) o
  menos. Pirámide de recorte ajustada a la pantalla (margen 5 %) y asimétrica en el menú (la imagen va desplazada
  `ENCUADRE_X`); antes era un 25 % más ancha.
- PPSSPP: triángulos del terreno en el menú 18 714 → 9 956, en batalla 14 501 → 10 165; sin huecos (menú, cámara
  girada mirando al suelo, batalla). CPU del mapa 360 → ~570–700 µs: con trozos de 8 m pasa por la CPU más superficie
  cerca de la cámara.

Medido en la PSP real (versión 3, 03-12-2026):

| Vista | FPS | CPU | Map | Pose | GE | Tm |
|---|---|---|---|---|---|---|
| Menú | 30 | 4202 | 1500 | 1050 | 12 553 | 9 956 |
| Test de batalla | 30 | ~7 795 | 1446 | 1955 | ~15 105 (foto borrosa: 13 105 o 15 105) | 10 165 |

El GE del terreno en el menú baja de ~13,6 a ~7,6 ms (~0,77 µs por triángulo: el coste sigue siendo por vértice). La
CPU del mapa sube a ~1,5 ms (antes 0,85): el camino de la CPU con trozos de 8 m mira más vértices. El cuadro sigue
siendo CPU + GE (en batalla ~7,8 + ~14 ms = 30 FPS).

## CPU y GE a la vez (03-12-2026, fuera del plan, pedido antes de la simplificación)

Antes, cada cuadro era lógica + armado de la lista + espera al GE (`sceGuSync`), y el GE solo adelantaba trabajo
mientras se armaba la lista (en modo Direct, rust-psp mueve la dirección de parada en cada dibujo). En batalla, CPU
~7,8 ms + cola del GE ~15 ms > 16,7 ms → 30 FPS.

Ahora (`main.rs`):

- Dos listas del GE de 256 KB (`LISTAS_GE`, una por paridad de cuadro, `crate::par()`), armadas en contexto **Send**:
  el GE no las toca mientras la CPU escribe.
- Al acabar de armar el cuadro k: `sceGuSync(Send)` espera la lista k−1, en el vblank se muestra su búfer
  (`sceDisplaySetFrameBuf`) y se envía la k (`sceGuSendList`), que el GE dibuja mientras la CPU hace la lógica y arma
  el k+1. El cuadro dura max(CPU, GE) en vez de la suma; la imagen sale un cuadro más tarde.
- El búfer de dibujo de cada cuadro va explícito en su lista (`sceGuDrawBufferList(fb[par])`); ya no se usa
  `sceGuSwapBuffers`.
- Lo que la CPU escribe cada cuadro y el GE lee después va duplicado por paridad: `SALIDA`/`INDICES` de `escenario.rs`,
  `SALIDA` de `cielo.rs`, `DISPARO` de `escena.rs`. Lo de `sceGuGetMemory` (aura, partículas, texto, HUD) y las matrices
  de hueso ya van dentro de la lista.
- `esperar_ge()` antes de cada carga que reescribe memoria que el GE puede estar leyendo (personaje / forma y su carga,
  cielo, terreno).
- OSD: línea 1 `Lis` = KB usados de la lista (peor caso medido 62 KB, con el aura de carga; aviso en el registro si
  pasa de 192 KB); línea 3 `C` = CPU armando la lista, `G` = GE dibujando el cuadro anterior (callback de fin),
  `E` = CPU esperando al GE (0 = el GE va sobrado).

PPSSPP: imagen, cambio de personaje y aura de carga bien, 60 FPS, RAM 13 042 → 11 507 KB (las dos listas de 256 KB
ocupan menos que la de 1 MB). Sus tiempos de GE no valen; faltan fotos de la PSP real (menú y batalla).

Fotos en la PSP real (03-12-2026), con CPU y GE a la vez:

| Vista | FPS | C (CPU arma) | G (GE) | E (espera) | Lis |
|---|---|---|---|---|---|
| Menú | 30 | 4 166 | 16 723 | 12 462 | 31 KB |
| Batalla, cargando ki (Car 2 380) | 30 | 12 179 | 28 189 | 15 872 | 64 KB |

La CPU ya no limita: espera al GE 12–16 ms por cuadro. Ahora manda solo el GE. En el menú tarda 16,72 ms, se pasa
del vblank por ~0,06 ms y cae a 30 FPS. Para 60 hace falta GE ≤ ~15,5 ms en el menú. En batalla con la carga
(28 ms) hay que recortar además el relleno del aura.

## Simplificación del LOD 1 y LOD 0 partido según la distancia (tarea 2, 03-12-2026)

- `Scripts/extraccion/simplificar_mapa.py` (+ `test_simplificar_mapa.py`, 7 pruebas): colapso de media arista con
  cuádricas; el error de cada vértice quitado se comprueba de verdad (distancia a los triángulos que lo cubren). Las
  costuras entre texturas/grupos se pueden deslizar por sí mismas (si no, el 78 % de las posiciones del Yermo quedaba
  fijo); solo quedan fijas las posiciones que comparte la raíz con otra (sin grietas) y las costuras de uv/color dentro
  de una textura. **No es del juego.**
- Error de cada raíz (`export_psp_mapa.presupuesto`): el que se ve como 1 px a la distancia mínima a la que el port la
  dibuja tal cual (2 x prueba + 1 m de su esfera, o la distancia desde el radio de 80 m), como mucho 2 m. El port mide
  ese error con la distancia a la esfera (antes, profundidad): en las esquinas de la pantalla puede verse ~1,7 px.
- LOD 0: `lim1` como `lim2` con mínimo de 8 m (antes 8 m en todo el mapa): más allá de ~108 m del centro los trozos ya
  son seguros para el GE con lados mayores.
- Resultado: LOD 1 24 576 → 16 822 triángulos (error máx. 1,82 m), LOD 0 46 233 → 26 311, `e00_mapa.bin` 2,95 → 2,08 MB.
  PPSSPP: terreno dibujado 9 956 → 8 353 en el menú y ~9 850 → 8 654 en batalla, sin huecos ni cambios visibles. El
  OSD muestra `Tm<total>/<raíces>`: en el menú 8 353/2 952, en batalla 8 654/3 009. Dos tercios son las hijas
  cercanas (malla del juego sin simplificar, densa en la zona de combate).

Fotos en la PSP real con la simplificación (03-12-2026):

| Vista | FPS | Tm (total/raíces) | C | G | E |
|---|---|---|---|---|---|
| Menú | **60** | 8 353 / 2 952 | 4 182 | 15 668 | 11 398 |
| Batalla (neutral) | 30 | 8 654 / 3 009 | 8 508 | 22 275 | 13 536 |

Menú: GE −1,06 ms con −1 600 triángulos (~0,66 µs por triángulo) → 60 FPS. Batalla: el GE pasa de 16,7 ms en 6,6 ms
con casi los mismos triángulos de terreno; esa diferencia es del rival, el HUD y la cámara cerca del suelo, no del
terreno.

Batalla en la PSP con Terreno: No (03-12-2026): **60 FPS**, C 5 479, G 12 479, E 6 808. El terreno cuesta en batalla
22,3 − 12,5 ≈ 9,8 ms de GE con 8 654 triángulos (~1,13 µs por triángulo, más que en el menú: la cámara va pegada al
suelo y los triángulos cercanos llenan media pantalla, con las capas transparentes encima). Para 60 FPS en batalla el
terreno tiene que bajar a ~4 ms.

Batalla en la PSP, más diagnóstico (03-12-2026):

| Ajuste | Tm (total/raíces) | G (µs) |
|---|---|---|
| Normal | 8 654 / 3 009 | 22 275–22 312 |
| Transparentes: No | 6 543 / 2 397 | 19 866 |
| Terreno: No | 0 | 12 479 |

Las capas transparentes: −2 111 triángulos → −2,4 ms (~1,15 µs por triángulo, lo mismo que el terreno entero). El
coste va con los triángulos, no con su tamaño en pantalla (en el menú, Pixeles Solo 1 solo quitaba 1 ms). La foto con
Pixeles: Solo 1 en batalla salió igual que la normal (el ajuste no llegó a aplicarse).

¿Coste por lote? (03-12-2026). Los lotes son diminutos: 5 371 en el Yermo, 1 719 de un solo triángulo, 59 850
posiciones distintas por lote para 43 133 triángulos (casi no comparten vértices). En el menú se dibujan 864 lotes con
501 cambios de textura (cada uno: CLUT de 1 KB, hasta 8 niveles y TexFlush) para 8 353 triángulos. Por eso unas tiras
de triángulos apenas ayudan (2,78 índices por triángulo frente a 3; `tiras_mapa.py` queda para cuando los lotes
crezcan). OSD: `Lm` lotes, `X` cambios de textura. Opción de diagnóstico **Estados: Uno**: las mismas llamadas de
dibujo con una sola textura para todo el terreno (sin CLUT, niveles ni TexFlush por lote).

Fotos PSP, batalla: Por lote → Lm 876, X 515, G 22 056, Map 1 581 µs; Estados: Uno → X 1, G 20 052, Map 879 µs. Cada
cambio de textura cuesta ~3,9 µs de GE (~2 ms) y la CPU de `tex.usar` en el camino de la CPU ~0,7 ms. El resto del
terreno (~7,6 ms por ~26 000 vértices, ~3,4 M vértices/s) es por vértice: hay que bajar vértices (tiras con lotes
grandes, vértices compactos).

Dibujo por textura (03-12-2026): al cargar, una sublista por tesela y clave (grupo, textura) con solo los dibujos; en
cada cuadro lo visible (sublistas de las teselas del GE y lotes de las de la CPU) se ordena por clave y la textura se
pone una vez por clave. Los grupos 3, 4 y 5 van ahora en el orden del juego (todo el 3, luego el 4, luego el 5).
Listas 256 KB (antes 576 KB). PPSSPP: misma imagen; menú X 501 → 20, Map 660 → 535 µs; batalla X 20, Map ~430 µs.
Se quita la opción de medida «Estados». OSD: `X` = texturas puestas en el cuadro.

Foto PSP (batalla) del dibujo por textura: X 20, G 20 505 (−1,55 ms), Map 1 470 µs.

Vértices de 16 bytes (tarea 7, 03-12-2026): incluso juntando los lotes por tesela y clave, el terreno solo comparte el
57 % de las aristas (piezas pequeñas): 1,18 vértices por triángulo y tiras de 2,66 índices por triángulo. Así que en
vez de tiras se compacta el vértice: `e00_mapa.bin` v4, u v en u16 con escala y desplazamiento por lote
(`TexScale`/`TexOffset`), posición en s16 relativa al centro de la tesela (la matriz de modelo, que pone cada
sublista). 24 → 16 bytes por vértice, y formatos de 16 bits (el GE los lee y convierte más rápido que los flotantes).
2,08 → 1,63 MB. PPSSPP: misma imagen; listas 279 040 bytes (búfer de 384 KB).

Foto PSP de los vértices de 16 bytes (batalla): G 20 494 (igual que con 24 bytes), Map 1 806 µs (+340 µs de
decodificar y matrices) y puntitos del cielo en el suelo (grietas: cada tesela redondea sus posiciones por su cuenta).
**Deshecho**: el GE no está limitado por leer o convertir vértices. Formato v3 de nuevo.

Lotes por tesela y textura (03-12-2026): `SUB0` 8 → 32 m (un lote por grupo y textura en cada tesela del LOD 0):
5 371 → 1 092 lotes, 1,56 MB (los vértices se comparten más). PPSSPP: misma imagen; menú Lm 864 → 207, batalla
876 → 208 con los mismos triángulos; Map en PPSSPP ~460 → ~550 µs (los lotes cercanos que van por la CPU son más
grandes). Mide el coste fijo de cada dibujo en el GE.

Foto PSP de los lotes de 32 m (batalla): Lm 208, G 20 589: igual que con 876 dibujos (el coste no es por dibujo);
Map 1 613 µs. Descartados: formato de vértice, número de dibujos, píxeles visibles. Hipótesis: el GE recorre el área
entera de los triángulos cercanos, también la que cae fuera de la pantalla (la banda de guarda deja pasar enteros
los triángulos de hasta 6 veces la pantalla). Opción de diagnóstico **Banda: Ajustada** (`Diag::banda_ajustada`): el
camino de la CPU recorta a 1,05 veces la pantalla. PPSSPP batalla: misma imagen, R 1 → 32, Map ~+300 µs (en el menú,
que desplaza la imagen, deja un hueco a la izquierda: solo para medir en batalla).

Fotos PSP de la opción Banda (batalla): Normal G 20 939 (R 1), Ajustada G 20 812 (R 32): el área de los triángulos
fuera de la pantalla no cuesta. Opción quitada. Pero las caras traseras ahorraban ~7 ms (eso es rasterizar) y el
recorte de 1 x 1 solo 1 ms: el recorte de pantalla quizá no le ahorra al GE el recorrido de los triángulos. **Píxeles:
Solo 1** encoge ahora el viewport a 4 x 4 (mismos triángulos y vértices, casi sin rellenar). PPSSPP: Tm 8 674 igual,
el terreno queda en un punto del centro.

Fotos PSP del viewport de 4 x 4 (batalla): Todos G 20 625, Solo 1 G 20 579: el coste del terreno **no es de relleno**;
está antes de rasterizar (transformar o preparar cada triángulo; las caras traseras, que el GE descarta justo antes de
prepararlo, ahorraban ~7 ms). Sospechosos por triángulo: el recorte por planos del GE (`ClipPlanes`, activado en
`main.rs` para todo) y el cálculo del nivel de mipmap (`TexLevelMode Auto`). Opciones **Planos GE: Sí/No** y **Nivel
mip: Auto/Fijo** (nivel 2). PPSSPP: sin defectos con Planos No; con Fijo, más borroso.

Fotos PSP Planos GE / Nivel mip (batalla): normal 20 304, Planos No 20 328, Fijo 19 991: tampoco.

> **Corregido el 22-12-2026:** el coste «por triángulo» de abajo era leer los vértices por índices. Sin índices baja de 3,3 a 12 ms
> (`RENDIMIENTO_ESCENARIOS.md`, medida automática del GE).

**Conclusión de las medidas (03-12-2026).** El GE de la PSP gasta ~1–1,2 µs por triángulo de toda la escena, sin
depender del formato de vértice, del número de dibujos, de los píxeles, del área fuera de la pantalla, del recorte por
planos ni del nivel de mipmap. Batalla: terreno 8 674 + dos personajes (~3 400 cada uno, PPSSPP) + HUD y textos ≈
16 600 triángulos → ~20,4 ms; menú ≈ 12 900 → 14,3 ms (60 FPS); batalla sin terreno ≈ 7 900 → 12,5 ms. Para 60 FPS
en batalla la escena tiene que quedar en ~12 000–13 000 triángulos: el terreno en ~4 500 (hoy 8 674, dos tercios del
LOD 0 cercano).

**A, B y C (03-12-2026).** LOD 0 con los trozos del LOD 1 sin partir y simplificado (error del peor caso de la cámara,
bordes fijos), umbral 2 px y capas mezcladas solo a menos de 80 m del centro. Simulación del recorrido del port sobre
64 cámaras de combate: terreno medio 9 715 → 5 193 triángulos (peor 17 474 → 9 339); con 3 px, 4 889. Por separado:
A 8 177, B 9 484, C 8 226, A+B+C sin simplificar el LOD 0 6 782: lo que más pesaba era el LOD 0 sin simplificar a
50–250 m. PPSSPP batalla: Tm ~4 300 (antes 8 654).

**Calidad otra vez (03-12-2026).** En la PSP el LOD 0 simplificado se veía con la textura deformada y huecos: el
colapso de media arista conserva las s, t del vértice que queda, y el error que mide es de forma, no de textura. El
LOD 0 vuelve a ir sin simplificar y el umbral a 1 px; quedan los trozos sin partir (A), las capas mezcladas cercanas
(C) y los árboles aparte. Simulación: medio 4 979 triángulos (peor 7 783); con el LOD 0 entero, 2 px solo bajan ~140.

**Capas horneadas (03-12-2026, DESCARTADO: en la PSP Horneado G 16 794 a 30 FPS frente a Capas G 16 014 a 60 FPS; el código está fuera del proyecto).** Era la opción del menú Mapa → Mezcla. Cada hija del LOD 0 con suelo llano
bajo alguna capa llana tiene una gemela: su suelo llano con una imagen de 256 x 256 vista desde arriba (el suelo y las
capas ya mezcladas; ~8 téxeles por metro frente a los ~19 del césped) y sin esas capas. Horneado: siempre la gemela;
Mixto: la gemela si la cámara está a más de 20 m de la tesela. 33 gemelas, +2,9 MB de texturas. PPSSPP batalla: −300 a
−370 triángulos y 12 cambios de textura más. Lo empinado (visto desde arriba quedaría estirado) sigue con sus capas.

**Por defecto tras las fotos (03-12-2026).** Transparentes (grupos 3–5) en No: casi no se aprecian y cuestan GE.
Caras traseras en No: recortarlas no ganaba FPS y abría la mayor parte de los agujeros del terreno.

## Superficies animadas y texturas por cuadros (16-12-2026)

Agua, lava y cascadas no son parte del modelo del escenario: son gEftSurf (src/battle/eft_c.c), miembro 0xD del archivo
del escenario, y las texturas del agua que refleja, miembro 0xA. En el port, `graficos/superficies.rs`; formato, en la
cabecera de `Scripts/extraccion/export_psp_superficies.py`.

- Bit 8 de la malla: capa 1 de la tabla de orden, mezcla aditiva (no es "sin profundidad").
- Bit 0x200: solo cerca (se apaga de 20 a 40 m). Bit 0x800: refleja (dos pasadas: luz y brillo).
- Avance (du, dv) por actualización de 30 Hz.

Las texturas por cuadros son del material del grupo 2 (StgMTexAnim): la tabla de `e<NN>_anim.bin` cambia la entrada de
textura al dibujar, sin tocar lotes ni niveles.
