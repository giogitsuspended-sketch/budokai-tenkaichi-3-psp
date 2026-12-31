# Diseño: terreno del escenario a 60 FPS (LOD 0 / LOD 1 con malla simplificada)

Escrito por Claude, 03-12-2026, a partir de la conversación con el usuario. Complementa `MAPA.md` (estado actual) y
`CIELO.md`. Estado: **aprobado por el usuario el 03-12-2026**.

## 1. Por qué

En la PSP real, con el Yermo cargado y la vista de batalla (Goku contra Goku), la línea de depuración marca
**15 FPS, CPU 6702 µs, GE 50 131 µs** (el GE sigue trabajando 50 ms después de que la CPU termina el cuadro). La CPU
del mapa es solo 534 µs: **el cuello de botella es el GE**. Antes del escenario, con la carga de ki, el cuadro ya iba
por CPU 5,9 ms + GE 9,6 ms.

El terreno actual (`escenario.rs`, `export_psp_mapa.py` versión 2) guarda tres "LOD" que **no simplifican**: son los
mismos ~23 800 triángulos del juego partidos por puntos medios con lados de 32 m, 8 m y 2 m, solo para que el GE (que
no recorta) no pierda los triángulos que cruzan el plano cercano. Resultado: `e00_mapa.bin` de 7,2 MB (la versión 1,
con celdas, ocupaba 1,35 MB), muchos triángulos cerca de la cámara, y el GE desbordado.

El usuario quiere que el escenario tenga un impacto imperceptible en CPU y GE, con recorte agresivo y solo dos
niveles de detalle para no gastar RAM.

## 2. Metas, no-metas y anti-metas

**Metas** (medidas en la PSP real, vista de inicio de batalla y vistas del menú de `MAPA.md`):
- **60 FPS** con el escenario cargado.
- GE del terreno ≤ ~5 ms (≈ 8 000–10 000 triángulos del escenario en pantalla; cifra a confirmar en la fase 0).
- CPU del mapa ≤ 250 µs (regla del proyecto: la CPU del cuadro entero ≤ 1000 µs; las poses ya gastan bastante).
- RAM del terreno (mallas + listas + texturas) ≤ ~2,5 MB (hoy ~9,5 MB: 7,2 + 1,15 de listas + 0,9).
- A distancia de combate (cámara a ≤ 80 m del centro) la imagen cercana es **la del juego**; la lejana, muy parecida.

**No-metas**: colisiones, `StgModel_DrawAnims`, escombros (grupo 6), DATE/FBA de los grupos 3–5, otros escenarios
(el exportador acepta el número, pero solo se prueba el Yermo).

**Anti-metas** (sería un fracaso aunque funcione):
- Saltos visibles al cambiar de nivel (siluetas de colinas o árboles que "saltan") a distancia de combate.
- Grietas entre teselas de distinto nivel (se ve el cielo a través del suelo).
- Triángulos que desaparecen cerca de la cámara (el problema que el esquema actual resuelve).
- Romper la regla de 1000 µs de CPU, o que `BT3Extractor.exe` y el script den bytes distintos.

## 3. Restricciones

- El GE no recorta: un triángulo que cruza el plano cercano o con un vértice fuera de la banda de guarda desaparece
  entero. Lo dibuja bien si la cámara está a más de `K_LADO × lado + C_LADO` (2 × lado + 1 m) de él.
- PPSSPP no refleja los tiempos del GE de la PSP real: toda medida que decida algo se toma en la PSP (el usuario hace
  la foto de la línea de depuración).
- Reglas del proyecto: exportador en Python **y** en `BT3Extractor.cs`, misma salida byte a byte, huellas regeneradas;
  lo que no es del juego se dice en el código y en `Docs/`; estructuras grandes en `static`, nunca locales de
  `psp_main_inner`; FPU con excepciones desactivadas (no dividir por 0 igualmente).

## 4. Enfoques considerados

| | Enfoque | A favor | En contra |
|---|---|---|---|
| **1 (elegido)** | Malla simplificada por tesela en el exportador (LOD 1), malla del juego cerca (LOD 0), + mipmaps, recorte ajustado y vértices compactos | Baja el GE sin cambiar lo cercano; RAM de ~9,5 a ~2,5 MB | Exportador más trabajoso (Python + C#); posible salto al cambiar de nivel |
| 2 | Fondo lejano (> ~400 m) como un cilindro con textura, como el cielo | Casi gratis para el GE | Sin paralaje al volar (hasta ~55 m de altura); no sirve para la zona media |
| 3 | Rejilla de alturas con color horneado para lo lejano | Muy barato y simple | Pierde árboles, rocas y detalle de texturas lejos |

El usuario eligió el **1**. El 2 queda como añadido posible solo para el anillo de ~1000 m si la fase 3 no llega a
la meta.

## 5. Diseño

### 5.1 Fase 0 — diagnóstico (antes de construir)

El GE de 50 ms es demasiado para ~20 000 triángulos; hay que saber qué lo causa antes de fijar el presupuesto.
- Quitar las medidas temporales (`MEDIDA TEMPORAL` en `escenario.rs`) y dejar en la línea de depuración: triángulos
  del mapa enviados al GE, llamadas, teselas por nivel, µs de CPU del mapa.
- Opciones de menú (Mapa) para la prueba en la PSP: terreno sí/no, grupos 3–5 sí/no, recorte de caras traseras sí/no
  (ver 5.6), filtro bilineal/más cercano (mide el coste del muestreo sin mipmaps).
- El usuario fotografía la vista de inicio de batalla con cada opción. Con eso se fija el reparto real: triángulos,
  muestreo de texturas o transparencias.

### 5.2 Niveles y teselas

- **Dos niveles en un árbol de dos pisos**: teselas de **128 m (LOD 1)** con hijas de **32 m (LOD 0)**. Las raíces
  siguen ordenadas por (z, x) como ahora.
- **LOD 0** = los triángulos del juego partidos por puntos medios hasta lados de 8 m (el LOD1 actual). Se elimina el
  nivel de 2 m: los lotes de LOD 0 pegados a la cámara pasan por el camino de la CPU que ya existe (`por_cpu`:
  recorte solo de lo que cruza el plano cercano o la banda de guarda). Lotes por cuadrados de 8 m dentro de la tesela
  (para que la CPU solo mire lo pegado a la cámara).
- **LOD 1** = malla simplificada de la tesela de 128 m (5.3). Cada tesela guarda su **error geométrico** (distancia
  máxima, en metros, entre la superficie simplificada y la original) y su lado más largo.
- Las teselas lejanas cuyo LOD 0 ya es seguro y barato (anillo de ~1000 m, pocas piezas) pueden no tener hijas, como
  ahora (`prueba` = 0).

### 5.3 Simplificación (exportador)

- **Colapso de media arista** (un vértice se funde en un vecino existente; no se crean posiciones nuevas) guiado por
  cuádricas de error (Garland–Heckbert) con atributos (u, v, color). Sin posiciones nuevas, el resultado es exacto y
  determinista: Python y C# usan doble precisión IEEE con el mismo orden de operaciones y el mismo desempate (menor
  coste, luego menor índice), para salir byte a byte iguales.
- **Bloqueados** (no se mueven ni desaparecen): vértices del borde de la tesela de 128 m (así el LOD 1 casa con las
  teselas vecinas sin grietas; las uniones en T como hoy son aceptables), costuras de textura/material y bordes de
  malla abiertos (siluetas de rocas y árboles).
- **Grupos 3–5** (transparentes: follaje, etc.): simplificación más suave o ninguna (decisión del constructor según
  lo que pesen en la fase 0); su silueta es lo que más se nota.
- **Límites**: un colapso se rechaza si invierte un triángulo, si supera el error máximo de la tesela o si crea un
  lado más largo que el límite seguro para el GE a la distancia mínima a la que esa tesela usa el LOD 1 (misma regla
  `K_LADO × lado + C_LADO` que hoy). Si un lado supera ese límite, ese colapso no se hace.
- Error máximo objetivo: el que se vea como ≤ 1 píxel a la distancia de cambio (5.4). El exportador imprime por nivel
  triángulos, error máximo y bytes.

### 5.4 Elección de nivel en el port

- Por tesela de 128 m visible: si su error proyectado en pantalla (`error × F_Y × 136 / distancia`, en píxeles) es
  ≤ **1 px** y está a distancia segura para su lado más largo → LOD 1 tal cual, con su lista del GE. Si no → sus hijas
  LOD 0 (lista del GE si están lejos para su lado; si no, lote a lote, `por_cpu` para lo pegado a la cámara).
- El umbral en píxeles es una opción del menú (1 / 2 / 4 px) para buscar el punto en la PSP.
- Sin mezcla gradual entre niveles (cuesta GE); el error de 1 px hace el salto invisible.

### 5.5 Recorte agresivo

- Pirámide de vista **ajustada a la pantalla** (hoy `F_X_CULL = F_X × 0,8` la ensancha un 25 %) con un margen
  calculado a partir del desplazamiento del menú (`ENCUADRE_X`), no a ojo.
- Recorte por tesela (esfera) y, en LOD 0 cercano, por lote (como ahora).
- Distancia máxima: el plano lejano sigue en 2000 m (el anillo de ~1000 m se ve).
- Oclusión (colinas que tapan teselas detrás): **no** en la primera versión; solo si la fase 3 no llega.

### 5.6 GE más barato por triángulo

- **Mipmaps** en las texturas del terreno (exportador): niveles hasta 8 px por el lado menor, misma paleta (cada
  texel del nivel siguiente = color de la paleta más cercano al promedio RGBA de sus 4 texels; desempate por menor
  índice). Filtro bilineal dentro del nivel, nivel más cercano entre niveles. ~+33 % de las texturas (~300 KB).
  La franja baja del cielo y el cielo no cambian.
- **Vértices de 16 bits**: posición s16 relativa al centro de la tesela (la escala y el centro van en la matriz de
  modelo que la lista de la tesela carga al empezar), u v en 16 bits si el rango de la tesela cabe (`sceGuTexScale` /
  `TexOffset` por lote); si no cabe, ese lote se queda en flotante (el tipo de vértice va por lote). Color 8888.
  De 24 a 16 bytes por vértice. El camino de la CPU (`por_cpu`) decodifica con la misma escala. Las piezas recortadas
  siguen saliendo en flotante y en coordenadas del mundo.
- **Caras traseras**: probar en la fase 0 si el terreno del juego tiene el sentido de los triángulos coherente; si sí,
  activar el recorte de caras traseras del GE en el grupo 2 (las colinas vistas desde atrás no se rasterizan). Si no
  es coherente, no se activa (no se corrige el orden a mano).

### 5.7 Formato y carga

- `e<NN>_mapa.bin` pasa a la **versión 3** (dos niveles, error por tesela, tipo de vértice y escala por lote); el
  formato completo, en la cabecera de `export_psp_mapa.py`. `e<NN>_mapa_tex.bin` con mipmaps (cabecera BT3T
  ampliada; `texpack.rs` los reordena para el GE igual que el nivel 0).
- `static` dimensionados al nuevo tamaño (hoy `MALLAS` 7,25 MB, `LISTAS` 1,15 MB): objetivo ≤ 2 MB y ≤ 300 KB.
- La carga sigue comprobando que cada tesela, lote, índice y entrada de textura caben en lo leído.

### 5.8 Orden de trabajo y medida

1. Fase 0 (diagnóstico) → foto del usuario → presupuesto confirmado.
2. Dos niveles + simplificación + recorte ajustado → medir.
3. Mipmaps y vértices de 16 bits → medir.
4. Si no se llega a 60 FPS: oclusión simple o el anillo lejano como cilindro (enfoque 2), a decidir con el usuario.

En cada paso: compilar, PPSSPP con capturas de las vistas de `MAPA.md`, y foto de la línea de depuración en la PSP
real. Actualizar `MAPA.md` (formato, tabla de medidas, "Simplificaciones"), `BT3Extractor.cs` y `huellas.txt`.

## 6. Qué queda al constructor

- Error máximo de LOD 1 exacto, peso de los atributos en las cuádricas, cuánto simplificar los grupos 3–5.
- Número de niveles de mipmap y cómo se elige el nivel (`sceGuTexLevelMode`).
- Si u v en 16 bits merecen la pena tras medir (se puede dejar u v en flotante y compactar solo la posición).
- Detalles de la línea de depuración y de las opciones del menú.
