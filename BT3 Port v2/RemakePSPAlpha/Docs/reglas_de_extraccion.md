# Reglas de extracción de personajes — SLUS-21678 (BT3, PS2 USA)

Este es **el** procedimiento. Está probado en 6 personajes (Goku Early / Mid / SSJ, Gohan Mid / SSJ / SSJ2) con
resultados correctos y reproducibles byte a byte. En revisiones posteriores **no se cambia el método**: si algo
falla, se corrige el script dentro de este esquema y se documenta aquí (sección 9).

## 1. Reglas obligatorias

1. **Fuente de datos**: siempre `Source/respaldos/PZS3US1.AFS.original` (el AFS original del disco) y
   `Source/pruebas/BT3PSP_test/disc/SLUS_216.78`. Nunca el `PZS3US1.AFS` del disco PSP: tiene el archivo de
   técnicas (+9) de cada personaje reducido por el port.
2. **Herramientas**: solo los scripts de `RemakePSPAlpha/Scripts/extraccion/`, en WSL (Ubuntu), con Python 3 + numpy +
   Pillow. No usar `python -c` ni comillas anidadas desde PowerShell: escribir scripts. Para los datos que usa el
   port basta `Scripts/extractor_windows/BT3Extractor.exe` (sin Python), que da exactamente la misma salida que
   `export_psp_*.py` y la comprueba con `huellas.txt`.
   **Toda la salida va a `BT3Assets/`** (las carpetas de la tabla de la sección 2 son relativas a ella).
3. **Formato de los ids**: id de juego = índice del AFS + 1. Las entradas del juego dentro de un contenedor son
   **base 1** (`BObjFile_GetEntry(file, n)` = miembro `n - 1`).
4. **Archivos de un personaje** `c` (índice de personaje del juego): `0x590 + c*10 + n`
   - `n = 0..3` trajes 1–4; `n = 4..7` sus variantes dañadas; un archivo de 64 bytes = el traje no existe.
   - `n = 8` animaciones (contenedor, miembro `i` = movimiento `i`, comprimido BPE).
   - `n = 9` técnicas (6 ranuras: habilidades 0/1, Blast 2 ranuras 2/3, Ultimate 4, común 5).
5. **Identificación del personaje**: por el texto de comandos en inglés (miembro 44 del modelo), con
   `chara_names.py`. Nunca suponer el índice por el orden del roster sin comprobarlo.
   Índices confirmados: 0 Goku (Early), 1 Goku (Mid), 2 Goku (Mid) SSJ, 14 Gohan (Mid) = adolescente (confirmado
   por el usuario), 15 Gohan (Mid) SSJ, 16 Gohan (Mid) SSJ2, 13 Gohan niño, 17 Gohan adulto.
6. **Datos de combate**: miembros 0x11..0x1B del archivo de modelo (`extract_battle_data.py`). Las transformaciones
   salen de `transTarget` (+0x98 de los parámetros); se extraen como personajes completos, con nombre
   `<nombre>_t<índice>`.
7. **No reinterpretar formatos a mano**: cada formato está fijado en el script que lo lee (cabecera de cada script) y
   sale de la descompilación (`Source/repo`). Un cambio de formato exige volver a pasar todas las pruebas de la
   sección 5 sobre los personajes ya extraídos.
8. **Nada del juego se sube a un repositorio público** (modelos, texturas, animaciones, datos).

## 2. Comando estándar

Desde `RemakePSPAlpha/`, en WSL:

```sh
python3 "Scripts/extraccion/extraer_completo.py" ../Source/respaldos/PZS3US1.AFS.original \
    ../Source/pruebas/BT3PSP_test/disc/SLUS_216.78 BT3Assets <índice> <nombre> \
    --psp ../Source/pruebas/BT3PSP_test/disc/DATA/PZS3US1.AFS
```

Hace, para el personaje y recursivamente para cada transformación:

| Paso | Script | Salida |
|---|---|---|
| Identificación | `chara_names.py` | texto de comandos en el registro |
| Modelo traje 1 | `extract_model.py` | `modelos/<nombre>/` OBJ, MTL, PNG, esqueleto, pesos, crudo |
| Render de comprobación | `render_check.py` | `<nombre>_verificacion.png` (frente, espalda, perfil) |
| Datos de combate | `extract_battle_data.py` | `datos_combate/<nombre>_datos_combate.{md,json}` + tablas comunes |
| Animaciones | `extract_anims.py` | `animaciones/<nombre>/` lista CSV/MD + un JSON por movimiento |
| Poses | `render_pose.py` | `verificacion/<nombre>_poses.png` |
| Trajes 2–4 y variantes | `inventario_personaje.py` + `extract_model.py` | `modelos/<nombre>/<traje>/` |
| Técnicas | `extract_tecnicas.py` | `tecnicas/<nombre>/` PNG + crudos + índice |
| Hoja de trajes | `montaje.py` | `verificacion/<nombre>_trajes.png` |
| Verificación | `verify_all.py` | `verificacion/informe_verificacion.md` |
| Resumen | — | `verificacion/resumen_extraccion.md` |

Listas de comandos (habilidades), todos los personajes de una vez:

```sh
python3 "Scripts/extraccion/extract_comandos.py" ../Source/respaldos/PZS3US1.AFS.original listas_comandos   # [índices...]
```
Sale `listas_comandos/cNNN.{md,json}` por personaje e `INDICE.md`. Fuente: textos del modelo (miembro 44 inglés,
47 español). Criterio de aceptación: **todas** las entradas con regla y ninguna sin regla; la única discrepancia admitida es la
registrada en `DISCREPANCIAS` (Ten Shin Han, Hyper Smash). Qué se confirma:
- ataques especiales, transformaciones, fusiones: comando → condición de entrada → ranura; coste (ki, stocks, MAX,
  técnica cargable) contra el parámetro;
- remates del combo: parámetro `+0x84[(pulsaciones + 4) % 5]` (fórmula del código), y `+0x8A` (remate tras paso),
  `+0x8B` (Step-In / Sway), `+0x88` / `+0x89` (contras), `+0x72` (golpe desvanecido del Blast Combo 1);
- cada mecánica de combo por el bit de habilidad del parámetro que la habilita (`MECANICAS`); fuente *codigo* si
  `btl_act_i.h` nombra el bit, *datos* si la regla se cumple en los 161 personajes.
Si aparece una mecánica nueva sin regla, se analiza con `analisis_combos.py`, `analisis_remates.py` y
`analisis_selector.py` antes de añadirla. Formato y códigos en la cabecera del script.

Cámara (cortes propios y comunes, animaciones CMAn, qué acción pide cada cosa), por personaje:

```sh
python3 "Scripts/extraccion/extract_camara.py" ../Source/respaldos/PZS3US1.AFS.original ../Source/repo/src/battle camara 1:goku_mid ...
python3 "Scripts/extraccion/render_cortes.py" modelos/<nombre> <nombre> camara/camara_<nombre>.json camara/cortes_<nombre>.png
```
Criterio de aceptación: **0 errores** (nodos de cortes en el esqueleto, claves CMAn válidas, tabla común suficiente,
cortes sin duración con HOLD, pares por lado de la cámara en lados opuestos) y la hoja de cortes encuadra al
personaje. Comportamiento: `Docs/camara/COMPORTAMIENTO_CAMARA.md`.

Nombres: `<personaje>_<etapa>` en minúsculas sin acentos (`goku_mid`, `gohan_mid`, `goku_early`).

Para el programa de PSP (`test_1`): `sh Scripts/exportar_psp/exportar_personajes.sh` (modelos BT3M v2 con esqueleto por forma y
traje, y el archivo de animaciones original de cada forma con `export_psp_anims.py`) — ver
`Docs/port/LEEME.md`.

## 3. Lo que debe salir (criterios de aceptación)

- Modelo: vértices de cada registro = los de su cabecera; textura de material = la del archivo de texturas cuyos
  tamaños coinciden por CBP (lo detecta solo `find_texfile`; el miembro varía: 8 o 9).
- Esqueleto: `origen(nodo) = origen(padre) + reposo(nodo)` con error 0.
- Animaciones: claves con fotogramas crecientes y dentro de la longitud, cuaterniones unitarios, `problemas_*.txt`
  = "sin problemas".
- Datos de combate: cada tabla cubre su estructura; la curva de stats fila 4 = 3.0 / 1.0 / 0.5.
- Transformaciones del parámetro = las del texto del personaje.
- `verify_all.py`: **0 fallidas**.

## 4. Pruebas automáticas (obligatorias)

```sh
python3 "Scripts/extraccion/verify_all.py" . ../Source/respaldos/PZS3US1.AFS.original \
    ../Source/pruebas/BT3PSP_test/disc/DATA/PZS3US1.AFS 1:goku_mid 14:gohan_mid ...
```
Relee cada salida y la contrasta con el disco: OBJ ↔ JSON, PNG ↔ TEX0, jerarquía, **cada movimiento vuelto a
decodificar desde el AFS ↔ su JSON**, valores de combate releídos, curva de stats, identificación por texto,
transformaciones, referencias de la documentación. Para personajes nuevos, añadir su texto esperado en
`EXPECT_TEXT` / `EXPECT_TRANS` de `verify_all.py`.

Replicabilidad (cuando se toque un script): extraer de nuevo un personaje ya hecho en otra carpeta y comparar:
```sh
sh "Scripts/extraccion/comparar_extracciones.sh" . <otra carpeta> <nombre>    # todo debe salir IGUAL
```

## 5. Pruebas visuales (obligatorias, se miran una por una)

| Qué | Imagen | Correcto si |
|---|---|---|
| Texturizado | `modelos/<nombre>/<nombre>_verificacion.png` | cara, símbolo del gi, ropa y pelo en su sitio, sin texturas cruzadas |
| Trajes y variantes | `verificacion/<nombre>_trajes.png` | cada traje distinto y completo; variantes con daño |
| Animaciones | `verificacion/<nombre>_poses.png` | poses naturales (reposo, golpe, patada, guardia, vuelo, ki blast) sin miembros rotos |
| Técnicas | `montaje.py ... 'tecnicas/<nombre>/*.png'` | efectos reconocibles (haces, auras, esferas) |
| En PSP | `Logic/herramientas/probar_ppsspp.ps1` | el personaje carga, se ve igual que el render y a 60 FPS |

**Para ahorrar: juntar siempre las capturas en una sola imagen** con `montaje.py` (`--ancho` 112–384,
`--columnas`, `--recorte` para quitar el marco de la ventana de PPSSPP: `9,63,777,503`).

## 6. Pruebas en PPSSPP (test_1)

```sh
sh Scripts/exportar_psp/exportar_personajes.sh && sh Logic/build.sh      # WSL
```
```powershell
.\test_1\probar_ppsspp.ps1 -Segundos 9 -Teclas "z z {DOWN} {DOWN} z {DOWN} z" -Salida "caso.png"
```
- Teclas de PPSSPP por defecto: flechas = cruceta, `z` = X, `x` = O, `q` = L, `w` = R. Las pulsaciones se mantienen
  120 ms (con menos, el juego no las ve). Esperar al menos 9 s antes de la primera tecla (si no, se pierde).
- Cada caso deja una captura; se juntan con `montaje.py` y se revisa la hoja.
- Animaciones en PSP: Personaje → Estado / Animación; comprobar en la barra inferior `mov <id> f<n>/<largo>` que el
  fotograma avanza y que la pose coincide con `verificacion/<nombre>_poses.png`.
- Las capturas se juntan con `montaje.py --marco 9,63,9,17` (quita el marco de la ventana aunque cambie de tamaño).
- Cerrar siempre PPSSPP después (`Stop-Process`), o la siguiente prueba abre una segunda instancia.

## 7. Lo que no hace este procedimiento (todavía)

- Sección "seam" (vértices de dos huesos calculados en la CPU): 73 modelos del disco la tienen (personajes 3–9,
  17–20, 26, 55–57, 60, 61, 69, 101, 102, 110, 118, 134). `export_psp_model.py` la exporta desde 2026-12-09 (BT3M
  versión 3, `test_export_psp_model.py`); `extract_model.py` (OBJ) todavía no.
- Cadenas secundarias (pelo/ropa), cortes de cámara y pose de referencia propia: en crudo (hex) en el JSON de combate.
- Significado de los datos en crudo del archivo de técnicas.

## 8. Errores ya resueltos (no repetir)

- `comun2_flags.json` se escribía fuera de la carpeta de salida → ahora dentro de `datos_combate/`.
- Alfa de la paleta como byte de numpy desbordaba → convertir a `int` antes de multiplicar.
- `python3 -I` impide importar los módulos de la carpeta de scripts → no usar `-I` con estos scripts.
- `informe_verificacion.md` lo sobrescribe cada extracción → al final, correr `verify_all.py` con todos los
  personajes.
- En PSP: `sceGumLookAt` y `sceGuDebugPrint` de rust-psp (e4cc06f) no sirven (ver `Docs/port/LEEME.md`).
- BT3M v2 tiene cabecera de 48 bytes (v1: 32): leer las tablas con la constante `CABECERA`, nunca con un número fijo.

## 9. Registro de cambios del procedimiento

| Fecha | Cambio |
|---|---|
| 2026-11-30 | Versión inicial: modelo, animaciones, datos de combate, trajes, variantes, técnicas, transformaciones. |
| 2026-11-30 | BT3M v2 (esqueleto y pesos) y archivo de animaciones para reproducir en PSP. |
| 2026-11-30 | Listas de comandos de los 161 personajes (`extract_comandos.py`), 926/926 confirmadas (incluye técnicas cargables). |
| 2026-11-30 | Cámara: cortes, CMAn y banderas por acción (`extract_camara.py`), 0 errores en 6 formas. |
| 2026-11-30 | Combos y técnicas de rush confirmados: 7843/7844 entradas (4707 por código, 3136 por datos), 1 discrepancia registrada. |
| 2026-12-02 | HUD de combate y aura para el port (`export_psp_interfaz.py` y lo mismo en `BT3Extractor.cs`): `hud_tex.bin` (hoja 0 del archivo de HUD, id 6), `aura_tex.bin` (común 3, entrada 3) en formato "BT3T" con la decodificación de `bt3tex.texture`, y `aura_prm.bin` (común 3, entrada 1, tal cual). Python y C# dan los mismos bytes; `huellas.txt` regenerado: 65 archivos, 0 distintos. |
| 2026-12-02 | Aura de carga (`export_psp_carga.py` y `ExportarCarga` en `BT3Extractor.cs`): `c<pers>_carga.bin` por forma ("BT3C": entrada 2 del paquete de efectos, miembro 5 del archivo de técnicas, con sus hojas de textura en "BT3T"). Python y C# dan los mismos bytes; `huellas.txt` regenerado: 71 archivos, 0 distintos. |
| 2026-12-02 | Cielo del Yermo a mediodía (`export_psp_cielo.py` y `ExportarCielo` en `BT3Extractor.cs`): del archivo del escenario 0 (id 0x171), la cúpula (grupo de dibujo 0), el fondo lejano (grupo 1) y la franja baja (material del grupo 2 con la textura del cielo) → `e00_cielo.bin` ("BT3C": listas de triángulos listas para el GE) y `e00_cielo_tex.bin` ("BT3T"; la textura de 1024 de ancho partida en dos de 512). `bt3tex.texture` admite `max_w` (por defecto 512: los demás exportadores no cambian). Python y C# dan los mismos bytes; `huellas.txt` regenerado: 73 archivos, 0 distintos (los 71 anteriores, sin cambios). |
| 2026-12-02 | Nubes del Yermo (`EftStageScroll`) en el mismo exportador del cielo: `e00_cielo.bin` pasa a "BT3C" versión 2 (cabecera con el desplazamiento de los 4 parámetros `{tamaño, sin uso, velocidad, ángulo}`, que van al final; lote de grupo 3 con la malla "DBES" de la palabra `+0x1C` del archivo, UV sin escalar) y `e00_cielo_tex.bin` añade la textura de la palabra `+0x18` como última entrada. Python y C# dan los mismos bytes; `huellas.txt` regenerado: 73 archivos, 0 distintos. |
| 2026-12-02 | Cielo subdividido para el GE (`subdividir` en `export_psp_cielo.py` = `SubdividirCielo` en `BT3Extractor.cs`, con la misma constante `COS_MAX` = cos 20°): `e00_cielo.bin` pasa a "BT3C" versión 3; cada triángulo (cúpula, fondo, franja y nubes) se parte por el punto medio de su lado de mayor ángulo hasta que ninguno pasa de 20° vistos desde el origen. Solo sumas, productos, divisiones y raíces en double (sin trigonometría en tiempo de ejecución) para que Python y C# den los mismos bytes. `huellas.txt` regenerado: 73 archivos, 0 distintos. |
| 2026-12-02 | Terreno del Yermo (`export_psp_mapa.py` y `ExportarMapa` en `BT3Extractor.cs`): del archivo del escenario 0, los grupos de dibujo 2–5 de `StgModel_Draw` (sin los materiales con la textura del cielo ni las mallas con `prog` ≠ 0) → `e00_mapa.bin` ("BT3M" de escenario, versión 1: celdas de 32 m con su esfera, lotes por grupo/textura/celda, vértices de 24 bytes, índices u16) y `e00_mapa_tex.bin` ("BT3T"). Los lados se parten por el punto medio mientras midan más de `max(8 m, 0,3·(ρmin − 150 m))`, el peor primero (solo aritmética en double, sin trigonometría). Python y C# dan los mismos bytes; `huellas.txt` regenerado: 75 archivos, 0 distintos. |
