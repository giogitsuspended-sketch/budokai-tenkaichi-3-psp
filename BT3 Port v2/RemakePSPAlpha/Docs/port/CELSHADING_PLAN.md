# Cel shading de los peleadores — plan de implementación

> **Para agentes:** SUB-SKILL OBLIGATORIA: superpowers:subagent-driven-development o superpowers:executing-plans.
> Pasos con casillas (`- [ ]`).

**Objetivo:** sombra de 2 tonos (rampa restada) y contorno por número de objeto en los peleadores, como el BT3 de PS2.

**Arquitectura:** un archivo nuevo por modelo (`c<N>_n<T>_sombra.bin`, "BT3S") lleva normales, paletas de sombra y la
rampa común; `graficos/celshading.rs` (puro, probado en el simulador) da la tabla del contorno, la luz y la `u` de
sombra; `modelo.rs` añade la segunda pasada (mapeo de sombra del GE + resta) y main.rs la pasada del contorno al final
del 3D. Opción del menú "Cel shading".

**Tecnología:** Rust no_std (rust-psp), Python 3 (exportadores), simulador `Scripts/simulador_batalla` (cargo test).

**Spec:** `Docs/port/CELSHADING_DISENO.md`

## Restricciones globales

- Proyecto sin git: no hay commits; el registro es `.superpowers/sdd/CELSHADING_PLAN/progress.md`.
- Los `c<N>_n<T>.bin` (BT3M) que ya existen no cambian ni un byte (`Scripts/extraccion/huellas.txt`); solo hay
  archivos nuevos.
- `BT3Assets/` nunca se comparte, sube ni adjunta.
- Todo lo que cambia el estado va en el bucle de 60 Hz; esto solo dibuja (fuera del bucle). Probar a 60 y a 30 FPS.
- Fuente del original anotada en cada función (rutas de `Source/repo/src/...` del spec).
- Valores fijos del original: oscurecido del contorno 0x64 por canal; tabla `(id << 3) & 0xFF`, 0 → 0x80, 255 → 0;
  luz fija `(0.34, -0.006, 0.941)`; luz de batalla = normalizar(ojo − pelvis) con `x += 0.7·derecha.x`,
  `z += 0.7·derecha.z`, `y = derecha.y`, normalizada; `u = 0.5 + 0.5·(N·L)`; mezcla de la rampa `Cd − Cs`.
- Compilar: `MSYS_NO_PATHCONV=1 wsl -e bash -lc 'cd "/mnt/c/Users/mofaz/Desktop/MofaZ/BT3 PSP/RemakePSPAlpha" && sh Logic/build.sh'`
  sin avisos nuevos. Simulador: en WSL `cd Scripts/simulador_batalla && PATH=$HOME/.cargo/bin:$PATH cargo test -p sim --release`.
- Cada cambio, en la sección propia de `Docs/port/CAMBIOS.md`.

## Puntos a revisar (Review Focus)

1. Modelo sin `_sombra.bin` (no exportado, traje que falla): se dibuja como hoy, sin sombra ni contorno raro.
2. `_sombra.bin` que no corresponde al BT3M cargado (nlotes o nvert distintos): se ignora entero, sin leer fuera.
3. Cambio de personaje / transformación en batalla: la sombra usa el `_sombra.bin` del modelo nuevo.
4. Efectos, aura y HUD que escriben alfa: no dejan líneas de contorno sobre el escenario ni sobre sí mismos.
5. Peleador oculto (desvanecido) o fuera de pantalla: sin contorno fantasma en su sitio.

Cada punto tiene su prueba o comprobación en la tarea que lo posee (1, 2: Tarea 2; 3: Tarea 3; 4, 5: Tarea 4).

---

### Tarea 1: exportador de la sombra (`BT3S`)

**Archivos:**
- Crear: `Scripts/extraccion/export_psp_sombra.py`, `Scripts/extraccion/test_export_psp_sombra.py`
- Modificar: `Scripts/exportar_psp/exportar_personajes.sh` (tras `export_psp_model.py`, mismo bucle),
  `Scripts/extraccion/exportar_todo.py` (donde llama a `export_psp_model.py`)

**Interfaces:**
- Produce: `c<N>_n<T>_sombra.bin`, formato "BT3S" v1, little endian, alineado a 16:
  - `0x00 'BT3S', u32 version=1, u32 nlotes, u32 npaletas, u32 nseam_v, u32 paleta_seam, u16 rampa_ancho,
    u16 rampa_alto, u32 rampa_psm (0 = T4, 1 = T8), u32 offset_rampa, u32 offset_paletas` (cabecera 48 B);
  - `nlotes × {u32 paleta, u32 nvert, u32 offset}` (mismo orden y mismo `nvert` que los lotes del BT3M);
  - vértices del lote: `f32 {peso nodo, peso padre, nx, ny, nz, x, y, z}` (32 B) en coordenadas del JUEGO, como el BT3M;
  - normales seam: `nseam_v × f32 {nx, ny, nz}` (12 B) en el orden de los vértices seam del BT3M v3;
  - paletas: `npaletas × 256 × ABGR8888` (alfa 0..0x80 → 0..0xFF como el BT3M); rampa: píxeles lineales.
- Fuente: `extract_model.parse_pmdl` (lotes con `n` y `tex0b`), `leer_seam`; la rampa = textura 0 del archivo de luz
  (archivo común 2, `BtlObjLight_Init` / `BtlObjLight_FindRes0` de `battle/btl_obj.c`); la paleta de cada lote, del
  `cbp` de `tex0b` (relativo al `clutTbp` del modelo, `ObjSeam_Draw` de `sys/gfxm_d_c.c`).

- [ ] **Paso 1: pruebas que fallan** en `test_export_psp_sombra.py` (unittest, AFS de `$BT3_AFS` o
  `../Source/respaldos/PZS3US1.AFS.original`, salen con skip si no está):
  - `test_lotes_como_el_bt3m`: `export(1, traje 0)` → `nlotes` y cada `nvert` iguales a los del BT3M de
    `export_psp_model.py` del mismo modelo.
  - `test_normales_unitarias`: toda normal con `abs(|n| − 1) < 0.05`.
  - `test_paletas_y_rampa`: cada `paleta < npaletas`, `paleta_seam < npaletas` (o 0 sin seam), `rampa_ancho > 0`,
    `rampa_alto > 0`, offsets dentro del archivo.
  - `test_seam_normales`: para el primer `chara` con seam, `nseam_v` == el del BT3M v3.
  - `test_bt3m_sin_cambios`: SHA-256 de `export_psp_model.py (1, traje 0)` == su línea de `huellas.txt`.
- [ ] **Paso 2:** `cd Scripts/extraccion && python3 -m unittest test_export_psp_sombra -v` → FALLA (no existe el módulo).
- [ ] **Paso 3:** escribir `export_psp_sombra.py` (`python3 export_psp_sombra.py <AFS> <chara> <salida> [--traje 0..7]`,
  función `exportar(afs, chara, traje) -> bytes`); docstring con el formato y las fuentes.
- [ ] **Paso 4:** el mismo comando → PASA. Añadir la llamada a los dos scripts de exportación; exportar los 6
  personajes de `exportar_personajes.sh` a `BT3Assets/psp/assets/`.
- [ ] **Paso 5:** registro: `Task 1: complete (tests: python3 -m unittest test_export_psp_sombra → N passed)`.

### Tarea 2: lógica pura (`graficos/celshading.rs`) y carga del `BT3S`

**Archivos:**
- Crear: `Logic/src/graficos/celshading.rs`
- Modificar: `Logic/src/main.rs` (`mod`), `Scripts/simulador_batalla/sim/src/main.rs`
  (`#[path = "../../../../Logic/src/graficos/celshading.rs"] mod celshading;`, como `ritmo_pose`)

**Interfaces:**
- Produce (todas `pub`):
  - `const OSCURO: u8 = 0x64`, `const LUZ_FIJA: [f32; 3] = [0.34, -0.006, 0.941]` (sin normalizar; `luz_fija()` la
    normaliza);
  - `fn tabla_contorno(id: u8) -> u8`;
  - `fn luz_fija() -> [f32; 3]`;
  - `fn luz_batalla(ojo: [f32; 3], pelvis: [f32; 3], derecha: [f32; 3]) -> [f32; 3]` (unitaria);
  - `fn u_sombra(n: [f32; 3], l: [f32; 3]) -> f32` (`0.5 + 0.5·dot`, sujeta a 0..1);
  - `struct Sombra<'a> { .. }` con `fn leer(b: &'a [u8], nlotes: usize, nvert: &dyn Fn(usize) -> usize, nseam_v: usize) -> Option<Sombra<'a>>`,
    `fn lote(&self, i: usize) -> (usize /*paleta*/, &'a [u8] /*vértices 32 B*/)`, `fn normal_seam(&self, i: usize) -> [f32; 3]`,
    `fn paleta(&self, i: usize) -> &'a [u8]`, `fn rampa(&self) -> (u16, u16, u32, &'a [u8])`.

- [ ] **Paso 1: pruebas que fallan** (en `celshading.rs`, `#[cfg(test)]`):
  - `tabla_como_el_original`: `tabla_contorno(0) == 0x80`, `(1) == 8`, `(3) == 24`, `(32) == 0x80`, `(255) == 0`.
  - `luz_batalla_lado_de_la_camara`: `luz_batalla([0.,1.6,5.], [0.,1.,0.], [1.,0.,0.])` ≈ `[0.5762, 0.0, 0.8173]` (±1e-3).
  - `luz_fija_unitaria`: `|luz_fija()| ≈ 1` y `luz_fija()[2] > 0.9`.
  - `u_sombra_extremos`: `u_sombra([0,0,1],[0,0,1]) == 1.0`, `([0,0,-1],[0,0,1]) == 0.0`, `([1,0,0],[0,0,1]) == 0.5`.
  - `leer_rechaza_lotes_distintos` (Review Focus 2): un BT3S sintético con 2 lotes y `nlotes = 3`, o `nvert` distinto
    → `None`; con offsets fuera del búfer → `None`.
  - `leer_acepta_el_bueno`: el sintético bien formado → `Some`, `lote(1).0` y la rampa como se escribieron.
- [ ] **Paso 2:** `cargo test -p sim --release celshading` → FALLA (no existe).
- [ ] **Paso 3:** implementar `celshading.rs` (docstrings con la fuente del spec).
- [ ] **Paso 4:** simulador completo → todo verde (los 130 de antes + los nuevos).
- [ ] **Paso 5:** registro de la tarea.

### Tarea 3: pasada de la sombra y opción del menú

**Archivos:**
- Modificar: `Logic/src/graficos/modelo.rs` (`Cargado`, `cargar`, `dibujar`, `dibujar_seam`),
  `Logic/src/interfaz/menu.rs` (App `cel: bool`, elemento "Cel shading: " tras "Animacion efectos", "Salir a XMB" pasa
  al índice 9), `Logic/src/main.rs` (luz por cuadro, `cel: true` al iniciar)

**Interfaces:**
- Consume: `celshading::{Sombra, luz_batalla, luz_fija, u_sombra}` (Tarea 2); `c<N>_n<T>_sombra.bin` (Tarea 1).
- Produce: `pub static mut modelo::LUZ: [f32; 3]` (la pone main.rs antes de dibujar los peleadores),
  `pub static mut modelo::CEL: bool` (opción), `Cargado::sombra: Option<..>` (cargado junto al BT3M en la misma arena,
  tras él; `None` si falta o `Sombra::leer` falla — Review Focus 1, 2).

- [ ] **Paso 1:** en `cargar`, leer `c<N>_n<T>_sombra.bin` tras el BT3M (mismo nombre + `_sombra`); validar con
  `Sombra::leer`. Al recargar (cambio de personaje), se lee el del modelo nuevo (Review Focus 3).
- [ ] **Paso 2:** en `dibujar`, tras cada lote y si `CEL && sombra.is_some()`: segunda llamada con los vértices de la
  sombra (`WEIGHT_32BITF | WEIGHTS2 | NORMAL_32BITF | VERTEX_32BITF | TRANSFORM_3D`, mismas matrices de hueso),
  textura = rampa con la paleta del lote, `sceGuTexMapMode(TextureMapMode::EnvironmentMap, 0, 1)` con la luz 0 = `LUZ`
  en el espacio del modelo, `sceGuBlendFunc(BlendOp::ReverseSubtract, Fix, Fix, 0xFFFFFF, 0xFFFFFF)`,
  `sceGuDepthFunc` igual (≤) y sin escribir profundidad; al acabar, el estado de antes. Comprobar con una captura que
  la `u` del GE sigue `0.5 + 0.5·N·L` (si no, ajustar la matriz de textura y anotarlo).
- [ ] **Paso 3:** `dibujar_seam`: segunda pasada igual con `u = u_sombra(normal piel, LUZ)` calculada en la CPU
  (`v = 0`).
- [ ] **Paso 4:** main.rs: `modelo::LUZ = if en_batalla { luz_batalla(cam.ojo, pelvis, derecha de la cámara) } else { luz_fija() }`
  (pelvis = nodo 3 del peleador; por peleador: la del rival con su pelvis), `modelo::CEL = app.cel`. Menú: alternar
  con izquierda / derecha / aceptar, muestra "Si" / "No".
- [ ] **Paso 5:** compilar sin avisos nuevos; PPSSPP (`Logic/herramientas/probar_ppsspp.ps1`) en la Llanura: capturas
  de frente y de espaldas junto a `BT3Assets/capturas/ps2_celshading/03` y `01`; con "Cel shading: No" igual que hoy.
  Cambiar de transformación en batalla (Review Focus 3) y capturar.
- [ ] **Paso 6:** registro de la tarea.

### Tarea 4: contorno, medida y documentación

**Archivos:**
- Modificar: `Logic/src/graficos/modelo.rs` (número de objeto al alfa), `Logic/src/main.rs` (pasada del contorno),
  `Docs/port/CAMBIOS.md`

**Interfaces:**
- Consume: `celshading::{tabla_contorno, OSCURO}`, `modelo::CEL`.
- Produce: `pub static mut modelo::ID_OBJETO: u8` (lo pone main.rs antes de cada peleador: el número que use el juego
  — leer `gfxm_d_b.c` / `gfxm_d_c.c` `ObjDraw_SetLight` (máscara del FRAME, `0xFF000000`) y anotarlo; 255 = nada);
  `fn contorno()` en main.rs (o `graficos/celshading_ge.rs` si pasa de ~60 líneas).

- [ ] **Paso 1:** al dibujar un peleador con `CEL`: escribir `ID_OBJETO` en el alfa (`sceGuPixelMask` sin tocar el
  color al limpiar; limpiar el alfa del cuadro a 255 al inicio del 3D). Todo lo demás (escenario, cielo, efectos,
  aura, HUD) no escribe alfa (`sceGuPixelMask(0xFF000000)`) o lo deja en 255 — Review Focus 4.
- [ ] **Paso 2:** `contorno()` tras los peleadores y antes de efectos / HUD: el cuadro como textura `T8` (ancho ×4,
  texel `4x + 3` = alfa) con CLUT = `tabla_contorno`, dibujado desplazado ±1 px en x e y con resta, de modo que donde
  el valor propio supera al del vecino se resta `OSCURO` del color (spec, `outline.frag`); sin tocar el alfa. Si el
  GE no permite esa lectura, la alternativa medida que dé lo mismo, con su razón en el registro.
- [ ] **Paso 3:** peleador oculto (`bat.oculto`) o fuera del recorte: no escribe alfa, sin contorno fantasma
  (Review Focus 5). Captura de un desvanecimiento.
- [ ] **Paso 4:** PPSSPP en la Llanura: capturas de frente, espaldas y los dos de cerca junto a las de PS2 (`01`,
  `03`, `06`); el aura y los efectos de la carga de ki sin líneas encima (Review Focus 4).
- [ ] **Paso 5:** medir e08 (`Logic/herramientas/probar_escenarios.ps1 -Desde 8 -Hasta 8 -SinTabla` y la carga de ki)
  con "Cel shading" Sí y No; anotar FPS, C, G en el registro y en CAMBIOS.md. FPS 60 en reposo, como hoy.
- [ ] **Paso 6:** entrada en la sección propia de `Docs/port/CAMBIOS.md` (qué, fuentes, medidas); simulador verde;
  registro de la tarea.
