# Colisiones del escenario — Plan de implementación

> **Para agentes:** SUB-SKILL OBLIGATORIA: superpowers:subagent-driven-development (recomendada) o
> superpowers:executing-plans para ejecutar este plan tarea a tarea. Los pasos usan casillas (`- [ ]`).

**Meta:** que los personajes, la cámara y los ki blasts choquen con el escenario usando la malla de colisión
original. Debe ser fiel al juego en suelo, paredes, límites y caída, y costar ≤ 200 µs por cuadro en la PSP.

**Arquitectura:**
- Un exportador nuevo (`export_psp_colision.py`) saca de cada escenario `e<NN>_col.bin` ("BT3C"), con:
  - los triángulos sólidos del juego (recortados a radio + 10 m, coordenadas del port);
  - una rejilla propia de búsqueda;
  - los límites.
- `colision.rs` lo carga y responde a tres consultas: suelo, mover esfera y barrer esfera. Compila igual en la PSP y
  en el simulador de PC.
- El combate las usa como el juego:
  - esfera del cuerpo y luego sonda del suelo en cada paso de 60 Hz;
  - `BtlColl_UpdateGround` decide si está en el suelo;
  - las reacciones originales a la altura;
  - la cámara (`BtlCam_TraceStage`);
  - los blasts (`EftDet_TestStage`).

**Tecnología:** Rust (rust-psp, no_std; EBOOT con `Logic/build.sh` en WSL; simulador de PC en
`Scripts/simulador_batalla` con Rust estable), Python 3 en WSL, C# (.NET 4) al final.

**Diseño:** `Docs/escenarios/COLISIONES_DISENO.md`. Leerlo antes de empezar: este plan argumenta desde él.

## Restricciones globales

- CPU del cuadro ≤ 1000 µs de más (REGLAS §7); colisiones (`Col`) ≤ 200 µs por cuadro en la PSP real; 60 FPS en
  batalla quieta.
- RAM: `e<NN>_col.bin` ≤ 512 KB (búfer `static`), en todos los escenarios 0–39.
- Python solo en WSL, con scripts en archivo; nunca `python -c` desde PowerShell. AFS de origen:
  `Source/respaldos/PZS3US1.AFS.original`.
- Nada del juego fuera de `BT3Assets/` (ni en pruebas ni en capturas).
- Estructuras grandes en `static`. No dividir por un valor que pueda ser 0 (normales, longitudes, `ny` del plano).
- Lo que no es del juego (rejilla, recorte, conversión) se dice en el código y en `Docs/escenarios/COLISIONES.md`.
- Cada consulta y reacción portada cita su función original (archivo y línea de `Source/repo`).
- `colision.rs` y los cambios de `batalla.rs`, `rival.rs` y `camara_juego.rs` compilan también en
  `Scripts/simulador_batalla` (sin `psp::` fuera de la carga del archivo).
- Sin git: cada tarea termina con su entrada en `Docs/port/CAMBIOS.md` (nueva versión `RemakePSPAlpha_25`).
- C# (`BT3Extractor.cs`, mismos bytes) y `huellas.txt` solo después de la foto de la PSP que confirme (tarea 8).
- Sin colisiones (no hay archivo, mapa de prueba plano o menú «Colisiones: No»), todo se comporta exactamente como
  hoy: suelo 0, `RADIO_ESCENARIO`, techo 12 m.

## Puntos a vigilar en la revisión

1. **Esfera que atraviesa una pared fina a mucha velocidad** (dash, salir volando a 3000 km/h). Los pasos de
   radio / 2 lo impiden como en el juego. Prueba: tarea 2, `mover_rapido_no_atraviesa`.
2. **Punto exactamente en la arista común de dos triángulos del suelo, o en un hueco de la malla.** Se espera el
   suelo de uno de los dos, nunca «sin suelo», y si no hay suelo se conserva el anterior (como `groundPos`). Prueba:
   tarea 2, `suelo_en_arista`, y tarea 3, `sin_suelo_conserva`.
3. **Personaje fuera de la rejilla** (empujado más allá de radio + 10 m, o rival lanzado). Las consultas devuelven
   «nada» sin leer fuera del búfer. Prueba: tarea 2, `fuera_de_rejilla`.
4. **Cambio de mapa o de forma con colisiones a medias** (recarga, `esperar_ge`). No debe quedar `suelo` viejo de
   otro mapa: al cargar se reinicia el estado de suelo de los dos luchadores. Prueba: tarea 3, a mano en PPSSPP
   (Mapa → otro → Yermo).
5. **Archivo corrupto o de otra versión.** `cargar` lo rechaza (sin colisiones), como `escenario::cargar`. Prueba:
   tarea 2, `cabecera_mala`.

---

### Tarea 1: Exportador `export_psp_colision.py` y modelo de referencia

**Archivos:**
- Crear: `Scripts/extraccion/export_psp_colision.py`, `Scripts/extraccion/colision_ref.py`,
  `Scripts/extraccion/test_export_psp_colision.py`.
- Instalar: `BT3Assets/psp/assets/e00_col.bin`.

**Interfaces:**
- Produce el formato de `e<NN>_col.bin` (little endian), que la tarea 2 lee tal cual:
  - cabecera de 64 bytes:
    - `"BT3C"`, u32 versión = 1;
    - u32 vértices, u32 triángulos, u32 celdas_x, u32 celdas_z, u32 índices;
    - f32 celda (m), f32 origen_x, f32 origen_z;
    - f32 radio (m), f32 techo (m, positivo hacia arriba), f32 suelo (m);
    - u32 ×3 a 0;
  - vértices 12 B (f32 x, y, z);
  - triángulos 32 B: u16 v0, v1, v2, u16 0, u32 flags del juego, f32 nx, ny, nz, d (plano n·p = d, normal
    unitaria en coordenadas del port), f32 y_min (8 + 4 + 16 + 4 = 32 bytes).
  - celdas 8 B: u32 primer índice, u16 cuántos, u16 0;
  - índices u16.
  - Cada sección alineada a 4.
- `colision_ref.py`:
  - `cargar(bytes) -> Col`;
  - `suelo(col, x, z, y_desde) -> (y, n) | None`;
  - `mover_esfera(col, desde, hasta, radio) -> (centro, toco)`;
  - `barrer_esfera(col, a, b, radio, camara) -> (frac, punto) | None`;
  - más versiones `*_fuerza_bruta` que prueban todos los triángulos.

- [ ] **Paso 1: pruebas que fallan** (`unittest`, como `test_simplificar_mapa.py`). Todas sobre mallas sintéticas
  creadas en la prueba, más una sobre el AFS si existe (`skipUnless`):
  - `test_cabecera_y_tamanos`: escribir y leer una malla de 2 triángulos. Comprobar magic, versión, tamaños,
    alineaciones e índices < triángulos.
  - `test_cada_triangulo_en_sus_celdas`: cada triángulo aparece en todas las celdas que toca su caja (x, z) y solo
    en esas.
  - `test_recorte`: un triángulo a radio + 9 m se queda; uno a radio + 11 m se va; los de flag 0x08000000 se van
    siempre.
  - `test_conversion`: el vértice del juego (100, −50, 200) da (10, 5, −20) en el port; la normal (0, −1, 0) del
    juego da (0, 1, 0).
  - `test_suelo_rejilla_igual_fuerza_bruta`: en una ladera sintética de 200 triángulos, 1 000 puntos al azar
    (semilla fija). `suelo` = `suelo_fuerza_bruta` (diferencia < 1e-4).
  - `test_pared`: una esfera de 0,41 m que va de (0, 1, 0) a (2, 1, 0) contra la pared x = 1 acaba con centro x =
    0,59 ± 1e-3 y `toco`.
  - `test_barrido`: el barrido (0, 1, −5) → (0, 1, 5), radio 0,2, contra el plano z = 0 da frac 0,48 ± 1e-3; contra
    un triángulo con flag 0x04000000 y `camara` = True, None.
  - `test_escenarios_reales` (si existe el AFS): los escenarios 0–39 se exportan sin error, cada uno ≤ 512 KB. En
    el 0, el suelo de las dos posiciones de salida (`StgDataA.starts`, `+0x28`/`+0x2C`) existe y está entre −5 y
    5 m.
- [ ] **Paso 2:** `wsl -e sh -c "cd '/mnt/c/.../Scripts/extraccion' && python3 -m unittest test_export_psp_colision -v"`
  → FALLA (no existe el módulo).
- [ ] **Paso 3:** implementar `export_psp_colision.py` (`main` como `export_psp_mapa.py`: `<AFS> <salida> [esc]`)
  y `colision_ref.py`.
  - **Lectura** (diseño, «Datos»): zonas en `m+0x38/0x3C`, límites en `m+0x40`, malla por zona en zona+0x04.
    Solo se recorren las hojas del árbol (`right == -1`, `left >= 0`), y una malla con `nodeCount <= 0` se salta.
  - **Vértices**: se comparten (dedupe por posición exacta).
  - **Límites**: radio = `radio_juego × 0,1`, techo = `−techo_juego × 0,1`, suelo = `−suelo_juego × 0,1`.
  - **Celdas**: celda = 8 m. La rejilla cubre el cuadrado de lado 2 × (radio + 10 m) centrado en 0.
  - **Consultas de referencia** (algoritmos del diseño):
    - suelo como `StgGround_TestTri`, con el signo del port;
    - mover como `StgCol_SplitStep` + `StgCol_PushSphere` (punto más cercano del triángulo a la esfera);
    - barrido: primer contacto de la esfera contra cada triángulo, por cara, aristas y vértices.
- [ ] **Paso 4:** la misma orden → PASAN todas.
- [ ] **Paso 5:** exportar el Yermo a `BT3Assets/psp/assets/e00_col.bin` e imprimir tamaño, triángulos y celdas.
  Añadir el formato a la cabecera del script y una entrada en `CAMBIOS.md`.

### Tarea 2: `colision.rs` (datos y consultas) con pruebas en el PC

**Archivos:**
- Crear: `Logic/src/combate/colision.rs`.
- Modificar: `Logic/src/main.rs` (`mod colision`), `Scripts/simulador_batalla/sim/src/main.rs` (`#[path]` del
  módulo y orden `colision <carpeta>`).
- Crear: `Scripts/extraccion/test_colision_cruce.py`.

**Interfaces:**
- Consume: el formato de la tarea 1.
- Produce (todo `pub`, unidades del port, Y arriba):
  - `pub unsafe fn cargar(esc: u8) -> bool`: lee `assets/e<NN>_col.bin` en `static COL: Align16<[u8; 512 * 1024]>`,
    lo valida (como `escenario::cargar`) y devuelve si hay colisiones;
  - `pub fn cargar_de(bytes: &[u8]) -> bool`: lo mismo desde memoria, para el simulador y las pruebas;
  - `pub fn quitar()`;
  - `pub fn activa() -> bool`, que también es falso con el menú «Colisiones: No»: `pub static mut USAR: bool`;
  - `pub fn limites() -> Option<(f32 /*radio*/, f32 /*techo*/)>`;
  - `pub fn suelo(x: f32, z: f32, y_desde: f32) -> Option<(f32, [f32; 3])>`;
  - `pub fn mover_esfera(desde: [f32; 3], hasta: [f32; 3], radio: f32) -> ([f32; 3], bool)`;
  - `pub fn barrer_esfera(a: [f32; 3], b: [f32; 3], radio: f32, camara: bool) -> Option<(f32, [f32; 3])>`;
  - `pub fn tomar_us() -> u32`: µs acumulados en consultas desde la última llamada (para el OSD `Col`). En el PC
    vale 0.
  - Marca por consulta: `static mut MARCA: [u16; MAX_TRI]` + contador. `MAX_TRI` = el máximo de los 40
    escenarios redondeado (≥ 16 000).

- [ ] **Paso 1: pruebas que fallan** en `#[cfg(test)] mod pruebas` de `colision.rs`, con mallas sintéticas que
  construye un ayudante de prueba en el formato BT3C. Son las mismas que la tarea 1:
  - `pared` (centro x = 0,59);
  - `barrido` (0,48 y el caso de cámara);
  - `suelo_en_arista` (un punto en la arista común de dos triángulos da suelo);
  - `mover_rapido_no_atraviesa`: de x = 0 a x = 3 en un paso contra una pared de grosor 0 en x = 1,5; acaba con
    x ≤ 1,09;
  - `fuera_de_rejilla`: consultas en (1000, 0, 1000) devuelven None, o el mismo punto sin contacto;
  - `cabecera_mala`: magic o versión distinta, o tamaños que no caben, dan `cargar_de` = false.
- [ ] **Paso 2:** `cd Scripts/simulador_batalla && cargo test -p sim` (en WSL o Windows con Rust estable) →
  FALLAN.
- [ ] **Paso 3:** implementar `colision.rs`.
  - Recorrer las celdas de la caja de la consulta y probar cada triángulo una vez (marca).
  - Los mismos algoritmos que `colision_ref.py`.
  - Saltar `0x08000000` siempre y `0x04000000` con `camara`.
  - La carga con `psp::sys` va bajo `#[cfg(not(test))]`, o detrás de la función de lectura que ya usa el simulador.
- [ ] **Paso 4:** `cargo test -p sim` → PASAN. `wsl -e sh .../Logic/build.sh` → compila.
- [ ] **Paso 5:** prueba cruzada con datos reales.
  - La orden del simulador `cargo run --release -- <BT3Assets/psp> 0 colision` imprime el suelo de una rejilla de
    41 × 41 puntos (paso 5 m, desde −100 m) con `y_desde` = 50.
  - `test_colision_cruce.py` lo compara con `colision_ref.py` sobre el mismo `e00_col.bin`: todas las alturas
    coinciden (< 1e-3) y los «sin suelo» también.
  - Orden: `python3 -m unittest test_colision_cruce -v` → PASA. Entrada en `CAMBIOS.md`.

### Tarea 3: personajes (suelo, paredes, límites) y medición

**Archivos:**
- Modificar: `Logic/src/combate/batalla.rs`, `Logic/src/combate/rival.rs`, `Logic/src/main.rs`,
  `Logic/src/graficos/escenario.rs` (llamar a `colision::cargar` al cargar el terreno), `Logic/src/interfaz/menu.rs`
  (fila «Colisiones»).

**Interfaces:**
- Consume: `colision::{suelo, mover_esfera, limites, activa, tomar_us}`.
- Produce en `Batalla` y `Rival`:
  - `pub suelo: f32`, `pub en_suelo: bool` (flag 0xF), `pub contra_pared: bool` (flag 0x1F);
  - `pub fn altura_sobre_suelo(&self) -> f32`, `pub fn cuadros_al_suelo(&self) -> f32`,
    `pub fn proporcion_altura(&self) -> f32`;
  - `pub fn actualizar_suelo(&mut self, sonda: Option<f32>, vel_xz: f32)`: el port de `BtlColl_UpdateGround`
    (`btl_char_coll_b.c:1557`), con el margen de pegado, «landed», 0xF, 0x10 y 0x1F;
  - `pub fn radio_cuerpo(&self) -> f32` y `pub fn centro_cuerpo(&self) -> [f32; 3]`, según `BtlObjBody_Init`
    (`bobj_a.c:1141`) y `BtlObjBody_Update`. Si el port no tiene el parámetro, 0,41 m. Radio mínimo 0,4 m que crece
    como `StgCol_UpdateFighter`.
- Fuera de las colisiones:
  - `Stats.col_us` y `Col<µs>` en la línea 1 del OSD;
  - fila del menú Mapa `Colisiones: Si/No` (índice 11; los rangos `2..=10` pasan a `2..=11`).

- [ ] **Paso 1: pruebas que fallan en el simulador**, con el `e00_col.bin` real (se saltan si no está la carpeta).
  Dos lugares que elige `colision_ref.py --buscar` y que se apuntan en la prueba con un comentario de cómo se
  encontraron:
  - `andar_contra_roca`: andar 3 s hacia una pared vertical del Yermo. La distancia al plano de la pared nunca baja
    del radio del cuerpo − 0,01, y `contra_pared` se activa.
  - `subir_ladera`: andar 3 s cuesta arriba por una ladera. `pos[1]` sigue a `suelo` (diferencia ≤ 0,01) y
    `en_suelo` sigue activo.
  - `bajar_ladera_pegado`: andar cuesta abajo. `en_suelo` no se desactiva (margen de pegado).
  - `sin_suelo_conserva`: con la sonda sin resultado, `suelo` no cambia.
  - `limite_radio`: andar 20 s hacia fuera. r ≤ radio − 10 − radio del cuerpo + 0,01.
  - `sin_colisiones_igual_que_antes`: con `USAR = false`, la secuencia de salto del simulador da las mismas
    posiciones que antes del cambio (se guarda la salida de antes en el scratchpad y se compara).
- [ ] **Paso 2:** `cargo test -p sim` → FALLAN.
- [ ] **Paso 3:** implementar.
  - Sustituir las comprobaciones de suelo = 0 de `batalla.rs` y `rival.rs` (lista en el diseño) por `en_suelo` /
    `altura_sobre_suelo()`, según lo que pregunte el original en ese sitio.
  - Límites con `limites()`.
  - En `main.rs`, dentro de cada paso de 60 Hz:
    1. `paso` de los dos luchadores;
    2. `mover_esfera` desde el centro del paso anterior, aplicando la corrección a `pos`;
    3. `suelo` en (x, z) con `y_desde` = centro del cuerpo;
    4. `actualizar_suelo`.
  - Al cargar un mapa se reinicia el estado de suelo.
- [ ] **Paso 4:** `cargo test -p sim` → PASAN; el EBOOT compila.
  - PPSSPP: `probar_ppsspp.ps1` con andar contra una roca, subir la colina y el borde del radio, más el menú con
    «Colisiones: No». Capturas en `BT3Assets/capturas/col_*`.
  - Entrada en `CAMBIOS.md` y `Docs/escenarios/COLISIONES.md` (nuevo: formato, consultas, simplificaciones).
- [ ] **Paso 5: PUNTO DE CONTROL (parar).** Pedir al usuario fotos en la PSP real: FPS, C, G, L y Col en batalla
  quieta, cerca de una roca y en una ladera, con Colisiones Sí y No.
  - Si `Col` ≤ 200 µs y la batalla quieta sigue a 60 FPS, seguir.
  - Si no, parar y preguntar (plan B, híbrido).

### Tarea 4: reacciones originales a la altura (caída fiel)

**Archivos:**
- Modificar: `Logic/src/combate/batalla.rs`, `Logic/src/combate/rival.rs`.

**Interfaces:**
- Consume: `altura_sobre_suelo`, `cuadros_al_suelo`, `proporcion_altura`, `en_suelo` (tarea 3).

- [ ] **Paso 1:** tabla en `Docs/escenarios/COLISIONES.md` con las 18 llamadas del original (lista en el diseño).
  Para cada una:
  - función y línea;
  - qué decide;
  - la acción del port que le corresponde, o «no portada» y por qué.
- [ ] **Paso 2: pruebas que fallan en el simulador** para las reacciones portadas que dependen de la altura sobre el
  suelo y no del 0:
  - `andar_por_un_desnivel`: andar desde lo alto de una roca (lugar de `--buscar`). Pasa a estar en el aire
    (`en_suelo` falso), cae y aterriza con la acción de aterrizaje del port (0x2D) sobre el suelo bajo.
  - `aterrizar_en_roca`: saltar junto a una roca y moverse encima. Aterriza a la altura de la roca, no a 0.
  - Una prueba por cada reacción portada con umbral (5, 10, 20 unidades, `< 2` / `< 3` / `< 1` cuadros), con la
    altura justo por encima y por debajo del umbral.
- [ ] **Paso 3:** `cargo test -p sim` → FALLAN. **Paso 4:** portar, citando cada original. → PASAN; el EBOOT
  compila.
- [ ] **Paso 5:** PPSSPP: saltar desde una roca y caer por una ladera, con capturas. Entrada en `CAMBIOS.md`. Las
  reacciones de acciones que el port no tiene quedan como pendientes en `COLISIONES.md`.

### Tarea 5: cámara

**Archivos:**
- Modificar: `Logic/src/camara/camara_juego.rs`, `Logic/src/main.rs` si hace falta pasarle la consulta.

**Interfaces:**
- Consume: `colision::barrer_esfera(mira, ojo, 0.2, true)`.

- [ ] **Paso 1: prueba que falla en el simulador.** `camara_contra_ladera`: con el luchador de espaldas a una ladera
  (lugar de `--buscar`), el ojo queda del lado del luchador (producto con la normal de la ladera > 0) y a ≥ 0,2 m de
  ella.
- [ ] **Paso 2:** → FALLA. **Paso 3:** implementar.
  - Tras calcular ojo y mira, como `btl_char_cam_modes.c:532` (`BtlCam_TraceStage`, `btl_cam.c:349`): si toca, el
    ojo pasa al punto de contacto.
  - Lo mismo en la cámara de demostración de técnicas (`btl_demo_cam.c:276`).
- [ ] **Paso 4:** → PASA; el EBOOT compila. PPSSPP con la cámara contra una ladera. Entrada en `CAMBIOS.md`.

### Tarea 6: ki blasts y técnicas

**Archivos:**
- Modificar: `Logic/src/combate/batalla.rs` (bucle de `proyectiles`).

**Interfaces:**
- Consume: `colision::barrer_esfera(cola_ant, cabeza, radio.max(0.008), false)`.

- [ ] **Paso 1: prueba que falla en el simulador.** `blast_contra_suelo`: un ki blast disparado hacia el suelo
  desaparece en el paso en que su barrido toca el terreno, y no después.
  - Un rayo contra una roca queda cortado en el punto de contacto (cabeza = punto ± 0,01).
  - El límite de vida pasa a `radio × 1,5` del mapa.
- [ ] **Paso 2:** → FALLA. **Paso 3:** implementar (como `EftDet_TestStage`, `eft_det_a.c:1246`). **Paso 4:** →
  PASA; el EBOOT compila. PPSSPP con un blast contra el suelo. Entrada en `CAMBIOS.md`.

### Tarea 7: todos los escenarios y documentación

- [ ] **Paso 1:** exportar `e<NN>_col.bin` de los escenarios que tengan terreno en el port (hoy el 0). Añadir la
  llamada al guion de exportación de mapas si existe, o documentar la orden en `COLISIONES.md`.
- [ ] **Paso 2:** `test_escenarios_reales` pasa para los 40 (tarea 1).
- [ ] **Paso 3:** `COLISIONES.md` completo:
  - formato;
  - consultas y su original;
  - lo que no es del juego;
  - pendientes (agua, escenarios 4 y 27, objetos destructibles, reacciones no portadas, efectos).
  Actualizar `MAPA.md` («Sin colisiones» deja de ser cierto).
- [ ] **Paso 4: PUNTO DE CONTROL.** Fotos de la PSP real con todo: batalla quieta, contra una roca, cámara contra
  una ladera y blasts al suelo.

### Tarea 8: C# y huellas (después de la foto que confirme)

- [x] **Paso 1:** `ExportarColision` en `BT3Extractor.cs`, mismo algoritmo y mismos bytes que
  `export_psp_colision.py` (orden de vértices, de triángulos y de celdas idéntico).
- [x] **Paso 2:** compilar `BT3Extractor.exe`, regenerar `huellas.txt` (`--generar-huellas`) y comparar: 0
  distintos, con `e00_col.bin` incluido.
- [x] **Paso 3:** entrada en `CAMBIOS.md`.
