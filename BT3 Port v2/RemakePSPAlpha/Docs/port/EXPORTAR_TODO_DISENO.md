# Exportar todos los escenarios y todo el plantel — diseño

Fecha: 2026-12-09. Autor: equipo de escenarios (con Claude). Estado: aprobado por el equipo (2026-12-09).

## 1. Intención

Hoy el port solo trae 3 personajes (6 formas: Goku Early, Goku Mid / SSJ, Gohan Mid / SSJ / SSJ2) y 1 escenario
(Yermo de mediodía). El objetivo es que **todos los escenarios jugables del juego y todo el plantel** estén exportados
a la Memory Stick y se puedan elegir en el menú del port, con lo que ya existe (scripts de extracción, render, combate),
y medir después en PPSSPP y en la PSP real qué escenarios cumplen el presupuesto de CPU.

Lo pide el equipo de escenarios, dueño de `escenario.rs`, `cielo.rs`, `colision.rs`, sus exportadores,
`Docs/escenarios/` y el menú Mapa / Cielo / diagnóstico (confirmado por el equipo el 2026-12-09). Son zonas
protegidas *para los demás equipos*; este trabajo sí puede tocarlas, incluidos `ESCENARIOS` y `CIELOS`. Las zonas del
equipo de efectos siguen intocables.

## 2. Objetivos

1. Un solo orquestador que exporta, para **cada personaje** del disco (forma base + transformaciones de `transTarget`):
   modelo de cada traje y variante dañada (0..7), animaciones, parámetros, cámara de técnicas, cuerpo, carga, efectos
   (lo que el exportador actual sepa), cara del HUD y voces; y para **cada escenario jugable (0..34)**: cielo, terreno
   (cadena completa del mapa: LOD, tiras, árboles, mipmaps) y colisiones.
2. El port **no tiene listas fijas**: lee al arrancar un índice (`assets/roster.bin`, `assets/escenarios.bin`) y arma
   los menús de Personaje y Mapa con lo que hay. Lo que no se exportó o falló no aparece (o aparece marcado, ver 6.3).
3. **Sección "seam"** de los modelos (73 de 742 archivos de modelo, 23 personajes): exportada y dibujada, para que esos
   personajes no se vean rotos.
4. **Informe de efectos faltantes**: por personaje y ranura de técnica, qué clases / tipos de parte no se exportan o no
   se dibujan todavía. Los efectos **no** se tocan (decisión: el exportador de efectos no se modifica aún).
5. Informe de exportación (`BT3Assets/psp/assets/informe_exportacion.md` y copia en `Docs/port/`, sin datos del juego):
   qué se exportó, tamaños, fallos con su motivo.
6. Prueba de rendimiento de cada escenario (PPSSPP automática + guion para la PSP real) contra la regla de CPU ≤ 1000 µs.

## 3. No objetivos

- No se portan efectos nuevos (tareas 13–21 de `Docs/habilidades/EFECTOS_PLAN.md`); los personajes sin efecto usan el
  sustituto actual (`dibujar_sustituto`) o nada.
- No se optimizan los escenarios que salgan lentos: se miden y se anotan; arreglarlos es trabajo posterior.
- No se cambian combate, IA, cámara ni el bucle de 60 Hz.
- No se añaden objetos animados de escenario (`StgModel_DrawAnims`), escombros ni roturas.
- Escenario 35 (cuelga PPSSPP, no jugable): fuera.

## 4. Anti-objetivos (sería un fracaso aunque "funcione")

- Que cambie la salida de un exportador existente para los archivos que ya existen (SHA-256 de `huellas.txt` igual,
  salvo los archivos nuevos y los que cambien de versión a propósito, ver 6.2).
- Que el Yermo o los personajes actuales se vean o rindan peor que hoy.
- Que el EBOOT dependa de los datos exportados (recompilar para añadir un personaje).
- Que se suba, comprima o adjunte algo de `BT3Assets/`.
- Que algo grande pase a ser local de `psp_main_inner` (pila 256 KB) o que se quite `desactivar_excepciones_fpu()`.

## 5. Enfoques considerados

| Enfoque | Qué es | A favor | En contra |
|---|---|---|---|
| **1. Índice en la Memory Stick (elegido)** | El exportador escribe `roster.bin` / `escenarios.bin`; el port los lee al arrancar | Sin recompilar; lo fallido no aparece; mismo EBOOT para cualquier subconjunto | `PERSONAJES` / `ESCENARIOS` dejan de ser `const`; cambio moderado en menú y carga |
| 2. Rust generado | El exportador genera `roster.rs` / `escenarios.rs` | Cambio mínimo de código | Recompilar por cada exportación; EBOOT ligado a los datos |
| 3. Listas a mano | Ampliar los `static` actuales | Ninguno a esta escala | ~160 formas a mano; errores seguros |

Elegido el 1 por el equipo (2026-12-09).

## 6. Diseño

### 6.1 Orquestador de exportación

- `Scripts/exportar_psp/exportar_todo.sh` (nuevo; `exportar_personajes.sh` se queda como está para el subconjunto
  actual). Python en WSL, AFS original (`Source/respaldos/PZS3US1.AFS.original`), voces con `PZS3US2.AFS`.
- Recorrido de personajes: todos los índices `chara` cuyo archivo de modelo traje 0 (`0x590 + chara*10`) exista
  (`inventario_personaje.py`). Cada forma se exporta una vez aunque sea transformación de varias.
- Un fallo en un personaje o escenario **no para** el resto: se anota en el informe con el mensaje de error y esa
  entrada no entra en el índice.
- Escenarios 0..34: `export_psp_cielo.py`, `export_psp_mapa.py` (con su cadena: simplificar, tiras, árboles,
  mipmaps) y `export_psp_colision.py`, igual que para el 0. Los escenarios 13, 32 y 34 dieron problemas de texturas en
  pruebas anteriores (`Source/escenarios/deteccion.txt`): se espera que alguno falle y quede en el informe.
- Al final: `roster.bin`, `escenarios.bin`, informe de exportación e informe de efectos faltantes.

### 6.2 Seam (vértices de dos huesos)

Fuente: `Source/repo/src/sys/gfxm_d_c.c` (`ObjSeam_Transform`, `ObjSeam_Draw`, cabecera con la matemática de la rutina
VU0 `ObjSeam_TransformVtx`) y `gfxm_d_c.h` (`ObjSeamSec`, `ObjSeamVtx` 0x70 bytes, `ObjSeamTri` 0x20 bytes;
`seamOfs` en pmdl +0x70).

- Por vértice: `p = lerp(M1·(pos − ofs1), M0·(pos − ofs0), pos.w)`, con `M0, M1` = las dos matrices del nodo
  `vtx.node` (`node->mtxA` y la siguiente) y `ofs0, ofs1` = los dos desfases de enlace del part
  (`BtlObj_FindBound(node)`, part +0x10 / +0x20). Normal igual con la luz; sombreado `u = 0.5 + 0.5·N·L`.
- Exportación: `export_psp_model.py` gana una sección seam en el BT3M (**versión 3**; un modelo sin seam se sigue
  escribiendo en versión 2, byte a byte igual, para no cambiar huellas). Por vértice: nodo, peso, uv, posición, normal;
  por triángulo: índices; textura base y rampa (TEX0 del primer triángulo).
- Dibujo: en `modelo.rs`, con skinning de 2 huesos del GE como los lotes actuales: matrices de hueso
  `M0·T(−ofs0)` y `M1·T(−ofs1)` calculadas por nodo con seam (pocas por modelo), pesos `(w, 1−w)`. Dos pasadas como el
  juego: base y rampa de sombreado (la rampa con `N·L` calculada en CPU para 12..120 vértices, coste despreciable, o
  aproximada con la luz del GE: decide el constructor midiendo).
- Comprobación: un personaje con seam renderizado contra `render_check.py` / la referencia por software del repo.
- `extract_model.py` deja de "avisar y seguir" con seam: ya no es un límite conocido (`reglas_de_extraccion.md` §7 se
  actualiza).

### 6.3 Índices y menú

- `roster.bin` ("BT3R" v1): lista de personajes, cada uno con nombre (texto del juego, `chara_names.py`), y formas
  (nombre, `chara`, máscara de trajes 0..7 presentes, coste en stocks). Orden: el del plantel del juego (lista de
  personajes del selector).
- `escenarios.bin` ("BT3E" v1): número, nombre (texto del juego), y qué hay (cielo / terreno / colisión).
- Port: `modelo::PERSONAJES` y `escenario::ESCENARIOS` pasan a leerse de esos archivos al arrancar a `static`
  (tamaño fijo, sin reservas dinámicas grandes en pila). Si falta el índice, se usa la lista actual como respaldo
  (así un EBOOT nuevo sigue arrancando con los assets de hoy).
- Menú: con ~100 entradas la lista de Personaje necesita desplazamiento / páginas en `interfaz/menu.rs`.

### 6.4 Memoria y tamaños

- Cada forma ~5 MB en la Memory Stick → plantel completo ~0,7–0,9 GB; escenarios ~35 × 3–4 MB. Aceptado.
- Formas cuyo modelo o animaciones no quepan en la arena (`ARENA_SIZE` 1 MB) o en los huecos de efectos
  (`TEC_BUF`, `KB_BUF`): el exportador lo detecta con los límites del port, la forma se marca "no cabe" en el informe
  y no entra en el índice. No se agrandan búferes en este trabajo (decisión a tomar con los datos del informe).

### 6.4 b Búfer del escenario (decidido por el equipo, 2026-12-09)

- Terreno, texturas del terreno, cielo y colisiones dejan de tener `static` dimensionados para el Yermo: se reservan
  **al cargar el escenario**, al tamaño de los archivos del elegido (como `battle_load.c` del port anterior), en un
  único bloque con **tope fijo**; al cambiar de escenario se libera y se vuelve a reservar.
- Tope: el exportador lo comprueba con el mismo valor que el port; un escenario que lo supere se marca "no cabe" en
  el informe y no entra en `escenarios.bin`.
- Consola mínima: **PSP-1000 (32 MB)** (decisión de Claude, sin respuesta del equipo). El tope se fija con la RAM libre
  medida en pelea con el peor par de personajes, dejando margen; si el equipo elige 2000+ (64 MB), solo cambia el tope.
- Los límites de recuento (`MAX_TESELAS`, `MAX_LISTAS`, `MAX_LOTES`, `MAX_SALIDA`, `MAX_TRI`) se revisan con el
  escenario más grande y se dimensionan con él, dentro del mismo presupuesto.

### 6.5 Informe de efectos faltantes

Script de solo lectura nuevo (`Scripts/extraccion/informe_efectos.py`) que **importa** las funciones de
`export_psp_efectos.py` sin modificarlo y recorre las ranuras de técnica de cada forma: clase de la técnica (0 blast,
1 volley, 2 shot, 9 rush…), tipos de parte usados, y si el port los soporta hoy (tabla de soporte tomada de
`EFECTOS_PLAN.md`: hechos tareas 1–12). Salida: `Docs/port/EFECTOS_FALTANTES.md` (tabla personaje × ranura →
falta / sustituto / soportado) y un resumen por clase y tipo, para priorizar las tareas 13–21.

### 6.6 BT3Extractor (Windows)

Regla del proyecto: si cambia un exportador, cambia `BT3Extractor.cs` y se regeneran las huellas. Este trabajo añade
funciones nuevas (seam, índices, recorrido de todo el plantel y escenarios) sin cambiar las `Exportar*` existentes;
las huellas existentes no cambian (modelos sin seam en v2), solo se añaden las de los archivos nuevos. El terreno sigue
saliendo de la cadena de scripts del mapa, no del extractor (CLAUDE.md, punto 5).

### 6.7 Pruebas

- Exportación: 0 diferencias con las huellas para los archivos existentes; informe sin fallos inesperados.
- PPSSPP automático (`Logic/herramientas/probar_ppsspp.ps1` extendido): cada escenario cargado con la cámara inicial y
  una pelea corta; captura + línea del OSD (FPS, CPU, `Map`, GE). Tabla por escenario en `Docs/escenarios/`.
- Cada forma: carga, pose y un ciclo de animación sin cuelgue (prueba de resistencia tipo soak).
- PSP real: guion para el equipo con la lista de escenarios a medir; se anota CPU del cuadro contra 1000 µs.
- Un personaje con seam y otro sin seam en captura, comparados con la referencia.

## 7. Restricciones

- Zonas de efectos protegidas (`efectos/`, `aura.rs`, `carga.rs`, `ptcl.rs`, `texpack.rs`, exportador de efectos):
  no se tocan.
- `main.rs`: no se tocan los `static` de efectos/gráficos, las dos listas del GE ni el paso de 60 Hz; solo la carga de
  personaje / escenario elegido.
- Todo lo nuevo con su fuente anotada (descompilación o datos del disco). Cambios en `Docs/port/CAMBIOS.md`, sección
  propia.
- CPU del cuadro ≤ 1000 µs fuera de técnicas (medido, no supuesto).

## 8. Decisiones tomadas en la revisión (decisión de Claude; el equipo puede corregirlas)

- **Cielo**: sigue al escenario elegido automáticamente. El menú Mapa > Cielo se mantiene como diagnóstico y se
  llena desde `escenarios.bin`. Cada número de escenario del juego (incluidas variantes de hora) es su propia entrada,
  porque cada uno es su propio archivo en el disco.
- **Plantel**: una entrada por personaje seleccionable en el juego; sus transformaciones son formas bajo él (Goku SSJ
  no es entrada propia). Si falla la forma base, sale toda la entrada; si falla una transformación, se quita solo esa
  forma y el coste en stocks de las demás sigue siendo el del juego.
- **Efectos**: nunca se descarta una forma por sus efectos. Un paquete de efectos que no quepa en `TEC_BUF` / `KB_BUF`
  se omite (la técnica usa el sustituto) y va al informe. Los paquetes con clases o tipos no soportados se copian
  solo si la prueba de resistencia de esa forma no cuelga; si cuelga, se omiten y se anota para el equipo de efectos.
- **Seam y huellas**: ninguno de los 73 modelos con seam está exportado hoy, así que pasar a BT3M v3 no cambia
  ninguna huella existente.
- **BT3Extractor**: lleva la exportación del plantel completo, la sección seam y `roster.bin` con salida idéntica a
  Python (regla del proyecto). `escenarios.bin` y el terreno salen solo de la cadena de scripts del mapa.

## 9. Para el constructor

- Orden del trabajo, partición en tareas y formato exacto de los índices.
- Cómo se obtiene la segunda matriz del nodo para el seam y el formato del bloque seam en BT3M v3.
- Paginación del menú.
- Qué hacer con nombres del juego que no estén en texto plano (respaldo: "Personaje <chara>").
