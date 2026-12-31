# Cielo de los escenarios

Primer escenario: **Yermo a mediodía** ("Wasteland - Noon", escenario 0 del juego). Los demás escenarios usan el
mismo formato; para añadir uno basta con exportarlo y ponerlo en `CIELOS` (`Logic/src/graficos/cielo.rs`) y en
`CIELOS` de `BT3Extractor.cs` / el bucle de `exportar_personajes.sh`.

## Dónde está en el juego

- **Archivo del escenario**: id de juego `0x171 + escenario` (entrada `0x170 + escenario` del AFS). El orden de los
  escenarios es el de `kStageNames` (`Source/repo/port/vita/vita_namefont.c`): 0 Yermo (mediodía), 23 Yermo (tarde),
  24 Yermo (noche), 1 Zona rocosa (mediodía)...
- Es un contenedor (palabra 0 = miembros, después el desplazamiento de cada uno). El **miembro 0 es el modelo**
  (`BtlStage`): todos sus punteros son desplazamientos **en palabras** desde la base del modelo (`BtlStage_Relocate`,
  `src/sys/gfxm_e_d.c`).
  - `+0x1C`: los 7 grupos de dibujo (`include/battle/stgm_a.h`), 8 bytes cada uno: u16 número, u16 materiales,
    u32 materiales. Material (16 bytes): u16 textura, u16 mallas, u32 mallas. Malla (16 bytes): `+8` su cadena DMA.
  - `+0x54`: el archivo de texturas (formato de los menús, `bt3tex.py`); la tabla (`+4`) y los píxeles / paletas de
    cada entrada son desplazamientos en palabras desde la base del **modelo** (`Res_RelocateOffsets`).
- **Cadena de una malla** (programa 4 de VU1, `src/vu1/prog4.vsm`): etiquetas DMA `cnt` con códigos VIF. Cada lote son
  dos `UNPACK V4-32`: 3 quadwords de cabecera (A+D, TEX0, tag GIF con NLOOP = vértices) en la dirección 0 y 3
  quadwords por vértice en la 3: posición xyzw, color rgba (128 = 1.0), s t q.

## Cómo lo dibuja el juego

`StgModel_Draw` (`src/battle/stgm_a.c`):

1. **Grupo 0, la cúpula del cielo**, sin escribir profundidad (`Dma_AddZbuf(0xE0, 1)`).
2. El efecto de escenario que se desplaza (`EftStageScroll_Draw`), también sin profundidad.
3. **Grupo 1, el fondo lejano** (las montañas que rodean el mapa), con profundidad.
4. Grupo 2, el escenario. Uno de sus materiales usa la textura del cielo: **la franja baja de la cúpula**.

Todo con la misma matriz de vista que el escenario: el cielo está **quieto en el mundo** (no sigue a la cámara; con
un radio de ~32 000 unidades del juego, la cámara apenas cambia la vista). Estado (`StgModel_SetDrawEnv`): mezcla
normal por alfa (ALPHA_1 0x44), alfa >= 1 (TEST_1 0x5001B), filtro bilineal (TEX1 0x60), textura repetida (CLAMP 0).
El tag GIF de los lotes: PRIM 0x5C = tira de triángulos, Gouraud, textura, mezcla; sin niebla.

### Yermo (mediodía)

| Pieza | Grupo | Textura | Mallas | Triángulos |
|---|---|---|---|---|
| Cúpula (cielo azul con nubes) | 0 | 0 (1024 × 256, 8 bits) | 1 | 110 |
| Montañas lejanas (con alfa) | 1 | 1 (512 × 256, 8 bits) | 2 | 32 |
| Franja baja de la cúpula | 2 (material 0) | 0 | 1 | 22 |

Color de vértice de la cúpula: 110–120 de 128 (el cielo se ve algo más oscuro que la textura).

## Extracción

`Scripts/extraccion/export_psp_cielo.py <AFS> <salida> [escenario]` (= `ExportarCielo` de `BT3Extractor.cs`, mismos
bytes) → `e<NN>_cielo.bin` (mallas, "BT3C") y `e<NN>_cielo_tex.bin` (texturas, "BT3T"). Formatos en la cabecera del
script. Lo que hace:

- Las tiras pasan a listas de triángulos (sin los degenerados de unión) y las posiciones a unidades del port
  (× 0,1, Y arriba). El color pasa de "128 = 1.0" (PS2) a "255 = 1.0" (PSP).
- **La PSP no admite texturas de más de 512**: la textura del cielo se parte en dos mitades de 512 (la segunda usa la
  paleta de la primera) y cada triángulo se corta por las rectas `s = k / 2`; cada trozo va a su mitad. El corte es
  exacto (s varía linealmente en el triángulo) y la imagen es la original, sin reducir.
- **Subdivisión para el GE** (no es del juego; versión 3 del "BT3C"): cada triángulo se parte por el punto medio de su
  lado de mayor ángulo (visto desde el origen del escenario, el centro de la cúpula) hasta que ningún lado pasa de
  20°. La decisión depende solo del lado y el punto medio es simétrico: dos vecinos parten igual su lado común, sin
  grietas. Todo se interpola lineal: la imagen no cambia. Yermo: de 258 a 1189 triángulos (85 760 bytes).
  Por qué 20°: un triángulo que toca la pantalla (media apertura horizontal ~43°) tiene todos sus vértices a menos de
  ~63° del eje de la vista, dentro de la banda de guarda de 4 pantallas (~75°); los que cruzan el plano cercano
  (a 90°) no se ven.

## En el port

`Logic/src/graficos/cielo.rs`; se elige en **Mapa → Cielo**.

- Se dibuja antes que el mapa, sin prueba ni escritura de profundidad, con la vista del escenario.
- La cúpula está a ~3200 unidades del port y el plano lejano en 200: se acerca al ojo con una escala uniforme en
  espacio de vista (la matriz de vista con x, y, z multiplicadas por `k`), que no cambia lo que se ve.
- **Por el GE** (por defecto, versión 3): la malla subdividida se dibuja tal cual está en memoria; el GE transforma
  los vértices y descarta los triángulos que cruzan el plano cercano o salen de la banda de guarda, que con la
  subdivisión quedan siempre fuera de la pantalla. Medido en PPSSPP (menú, Yermo): **28 µs de CPU por cuadro**
  (antes 1850–2250 µs; la CPU total del cuadro bajó de ~2600 a ~740 µs).
- **Por la CPU** (Mapa → Cielo → "Dibujo del cielo: CPU", o archivos de versión 1 y 2): el camino anterior, cada
  vértice a espacio de vista y recorte contra el plano cercano y una banda de guarda de 4 pantallas. Con la malla
  subdividida cuesta ~3400 µs; queda para comparar en la PSP real.
- Orden: cúpula, nubes, franja, montañas (sin profundidad no hay otro orden; el resultado es el del juego porque las
  montañas tapan la franja).

## Nubes que se desplazan (EftStageScroll)

`src/battle/eft_b.c`. Usa el archivo entero del escenario (no el modelo):

- Palabra `+0x1C` (÷ 4 × 4): 4 enteros `{tamaño, sin uso, velocidad, ángulo}` y a continuación una malla `EftMesh`
  ("DBES": grupos, triángulos con 3 índices + textura, vértices posición / color / uv; `src/battle/eft_ad_b.c`).
  Palabra `+0x18`: su paquete de texturas.
- `EftStageScroll_Update` (cada paso de juego, 30 Hz): `off += dir × velocidad × 1e-5 × tamaño`, y al pasar de
  ±tamaño se resta / suma una vuelta. `dir = (cos, sin)` del ángulo; un ángulo negativo es uno al azar de 0 a 360.
- `EftStageScroll_Draw`: entre el grupo 0 y el 1 de `StgModel_Draw`, matriz identidad (la malla ya está en el mundo),
  sin escribir profundidad, sin prueba de alfa (TEST_1 0x50000), con mezcla y textura repetida; UV = uv × tamaño + off.
- Yermo (mediodía): tamaño 4, velocidad 20, ángulo -1 (dirección al azar en cada carga); 84 triángulos.

En el port: grupo 3 del "BT3C" versión 2 (UV sin escalar; color convertido como el resto: `EftMesh_SendTri` trunca a
entero) y los 4 parámetros al final del archivo; la textura es la última entrada del "BT3T". La escala y el
desplazamiento los aplica el GE (sceGuTexScale / sceGuTexOffset), y `Cielo::paso` los avanza a 30 Hz. Se recorta
igual que la cúpula.

## Pendiente / no incluido

- Yermo de tarde y de noche (escenarios 23 y 24) y los demás escenarios: mismo exportador, falta añadirlos.
- Entre el borde del suelo del port (120 m) y las montañas se ve el color de fondo: en el juego lo tapa el terreno
  del escenario, que aún no está portado.
- Probado en PPSSPP (menú, cámara girada, test de batalla: 60 FPS). No probado en la PSP real: el margen de 20° se
  calculó con la banda de guarda de 4 pantallas; si en la PSP salen huecos en los bordes, bajar `COS_MAX` en los dos
  exportadores (o usar "Dibujo del cielo: CPU").
- La vista justo al cenit no se pudo probar (la cámara del port no mira hacia arriba sin que el suelo tape el cielo).

## Cubos y cúpula opaca (03-12-2026)

`cielo.rs` reordena al cargar los triángulos de la cúpula, la franja y las nubes en cubos por dirección desde el
centro de la cúpula (12 rumbos x 6 alturas) y en cada cuadro solo manda al GE los cubos cuya esfera toca la vista
(los seguidos, en un solo dibujo). Las montañas se tapan entre ellas: van enteras y en su orden. Los triángulos de
las nubes con los tres alfas a 0 se quitan. La cúpula y la franja son opacas (alfa 255 en vértices y paleta): se
dibujan sin mezcla ni prueba de alfa, con el mismo resultado. Batalla en PPSSPP: 1 189 → 507 triángulos, misma
imagen. OSD: `S<µs de CPU>/<triángulos>`.

## Dos texturas de nubes (16-12-2026)

Los escenarios 5 (templo de Kami) y 8 (Habitación del Tiempo) tienen dos capas de nubes con texturas distintas. El
exportador escribe un lote del grupo 3 por textura; `cielo.rs` ya recorría todos los lotes y no cambia.
