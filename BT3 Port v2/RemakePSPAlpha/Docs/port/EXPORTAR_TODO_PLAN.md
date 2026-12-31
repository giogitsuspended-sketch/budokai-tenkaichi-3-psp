# Exportar todos los escenarios y todo el plantel — plan de implementación

> **Para agentes:** SUB-SKILL OBLIGATORIA: superpowers:subagent-driven-development (recomendada) o
> superpowers:executing-plans, tarea a tarea. Los pasos usan casillas (`- [ ]`).

**Objetivo:** que todo el plantel y los escenarios 0..34 estén exportados a la Memory Stick y se elijan en el menú
del port, leídos de un índice en tiempo de ejecución.

**Arquitectura:** un orquestador Python (WSL) recorre el disco, exporta con los scripts existentes (más la sección
seam nueva) y escribe `roster.bin` / `escenarios.bin` + informes. El port lee los índices al arrancar, arma menús
paginados, dibuja el seam con skinning de 2 huesos del GE y reserva el escenario al cargarlo. BT3Extractor añade lo
mismo (salvo terreno / `escenarios.bin`).

**Tecnología:** Python 3 + numpy/Pillow (WSL), Rust nightly + rust-psp (`sh Logic/build.sh`), C# .NET 4
(`compilar.bat`), PPSSPP.

**Diseño:** `Docs/port/EXPORTAR_TODO_DISENO.md` (aprobado 2026-12-09). Léelo junto con este plan.

## Restricciones globales

- Zonas del equipo de efectos intocables: `Logic/src/efectos/`, `graficos/aura.rs`, `carga.rs`, `ptcl.rs`,
  `texpack.rs`, `export_psp_efectos.py`, `export_psp_carga.py`, `export_psp_interfaz.py`, `Docs/habilidades/EFECTOS_*`.
- Zonas del equipo de escenarios (este trabajo) se pueden tocar: `escenario.rs`, `cielo.rs`, `colision.rs`, sus
  exportadores, `Docs/escenarios/`, menú Mapa / Cielo / diagnóstico.
- No tocar: LOD / lotes / recorte / árboles del terreno (solo cambia de dónde sale la memoria), dos listas del GE
  (`crate::par()`, `sceGuSync`, `esperar_ge()`), paso fijo de 60 Hz (`MAX_PASOS`, `RITMO_JUEGO`,
  `sceDisplayGetVcount`, `paso_juego` / `paso30`), `sceCtrlPeekBufferPositive`, `desactivar_excepciones_fpu()`.
- Nada grande como local de `psp_main_inner` (pila 256 KB): todo en `static` o en la reserva del escenario.
- CPU del cuadro ≤ 1000 µs fuera de técnicas; ≥ 30 FPS lanzando técnicas.
- Huellas: los archivos que ya existen dan el mismo SHA-256; solo se añaden huellas de archivos nuevos.
- `BT3Assets/` nunca se sube, comprime ni adjunta. Python solo en WSL; AFS original
  `../Source/respaldos/PZS3US1.AFS.original`.
- Cada lógica nueva con su fuente anotada (función / archivo de la descompilación). Cambios en `Docs/port/CAMBIOS.md`,
  sección propia "Exportar todo (equipo de escenarios)".
- Consola mínima PSP-1000 (32 MB).
- No hay git en esta carpeta: el paso "cerrar" de cada tarea es anotar en `CAMBIOS.md` y, si cambia un exportador,
  regenerar/verificar huellas.

## Foco de revisión

1. **Cambiar de escenario varias veces seguidas** (Yermo → otro → Yermo): la reserva se libera solo después de
   `esperar_ge()`, sin fugas; la RAM libre vuelve al mismo valor. Prueba en la Tarea 7.
2. **Assets viejos con EBOOT nuevo** (sin `roster.bin` / `escenarios.bin`): arranca con la lista de respaldo actual y
   el Yermo funciona. Prueba en la Tarea 5.
3. **Índice corrupto o truncado** (versión desconocida, tamaño corto, nombre sin cero): se ignora y se usa el
   respaldo, sin cuelgue. Prueba en la Tarea 5.
4. **Transformación en batalla hacia una forma que no se exportó**: no se ofrece (`bat.formas` = formas presentes).
   Prueba en la Tarea 5.
5. **Modelo con seam y traje dañado (n4..n7)**: la sección seam también sale en las variantes. Prueba en la Tarea 3.

---

### Tarea 1: formatos de índice (Python)

**Archivos:**
- Crear: `Scripts/extraccion/indices_psp.py`
- Prueba: `Scripts/extraccion/test_indices_psp.py`

**Interfaces:**
- Produce:
  - `escribir_roster(personajes: list[dict]) -> bytes`, con
    `personaje = {"nombre": str, "formas": [{"nombre": str, "chara": int, "trajes": int(máscara bits 0..7), "stocks": int}]}`
  - `escribir_escenarios(escenarios: list[dict]) -> bytes`, con
    `escenario = {"esc": int, "nombre": str, "cielo": bool, "terreno": bool, "col": bool, "bytes": int}`
  - `leer_roster(b: bytes) -> list[dict]` y `leer_escenarios(b: bytes) -> list[dict]` (inversas, para pruebas e informe)

Formatos (little endian, nombres ASCII terminados en 0 y rellenos con 0; un nombre más largo se corta):
- `roster.bin` "BT3R" v1: `'BT3R', u32 versión=1, u32 npers, u32 nformas`; `npers ×
  {u16 primera_forma, u8 nformas, u8 0, char nombre[44]}` (48 B); `nformas × {u16 chara, u8 máscara_trajes,
  u8 stocks, char nombre[44]}` (48 B).
- `escenarios.bin` "BT3E" v1: `'BT3E', u32 versión=1, u32 n, u32 0`; `n × {u8 esc, u8 banderas (bit0 cielo,
  bit1 terreno, bit2 colisión), u16 0, u32 bytes_reserva, char nombre[40]}` (48 B).

- [ ] **Paso 1: pruebas que fallan**: `test_roster_ida_vuelta` (2 personajes, 3 formas: `leer_roster(escribir_roster(x)) == x`;
  `len == 16 + 48*2 + 48*3`), `test_nombre_largo_se_corta` (nombre de 60 caracteres → 43 + 0),
  `test_escenarios_ida_vuelta` (escenario 0 con las 3 banderas y `bytes=2_500_000`), `test_cabeceras`
  (`b[:4] == b"BT3R"`, `u32(b,4) == 1`).
- [ ] **Paso 2:** `cd Scripts/extraccion && python3 -m unittest test_indices_psp -v` → FALLA (módulo no existe).
- [ ] **Paso 3:** implementar `indices_psp.py`.
- [ ] **Paso 4:** misma orden → PASA.

### Tarea 2: descubrir el plantel (Python)

**Archivos:**
- Crear: `Scripts/extraccion/plantel.py`
- Prueba: `Scripts/extraccion/test_plantel.py`

**Interfaces:**
- Consume: `afs_list.toc/read_id`, `extract_model.members`, `inventario_personaje.inventario(afs, chara, ents)`
  (devuelve `(inventario, trans, costes)`).
- Produce: `plantel(afs: str) -> list[dict]` con la forma de `escribir_roster` (sin filtrar por fallos) y
  `nombre_personaje(afs: str, chara: int) -> str`.

Reglas: personaje = índice `chara` (0..169) con archivo `0x590 + chara*10` de ≥ 4096 bytes (como
`analisis_selector.py`). Una forma es **transformación** si aparece en `transTarget` (parámetro, miembro 0x11, +0x98)
de otra; las bases son las que no lo son. Formas de una base = `[base] + trans` en ese orden, recursivo sin repetir;
`stocks` = `costes` del inventario (0 para la base). Nombre: texto en inglés del miembro 44 (`chara_names.py`); si no
se lee, `"Personaje <chara>"`. Orden de personajes: el de la lista del selector del juego si se localiza en el
ejecutable (lista de personajes, byte +0x30, ver `batalla.rs:361`); si no, por `chara` (anotar cuál se usó).
`trajes` = bits de los archivos `n0..n7` que existan.

- [ ] **Paso 1: pruebas que fallan** (se saltan sin AFS): `test_goku_mid_tiene_ssj` (base con chara 1 tiene formas
  `[1, 2, …]`), `test_gohan_mid` (formas empiezan `[14, 15, 16]`), `test_ssj_no_es_base` (ningún personaje tiene
  formas[0].chara == 2), `test_sin_repetidos` (cada chara aparece como forma base una vez como mucho),
  `test_goku_early_trajes` (máscara de chara 0 = `0xFF`, igual que los 8 `c0_n*.bin` actuales).
- [ ] **Paso 2:** `python3 -m unittest test_plantel -v` → FALLA.
- [ ] **Paso 3:** implementar.
- [ ] **Paso 4:** → PASA; anotar en el informe cuántos personajes y formas salen.

### Tarea 3: sección seam en el exportador de modelos (BT3M v3)

**Archivos:**
- Modificar: `Scripts/extraccion/export_psp_model.py` (cabecera del docstring incluida), `extract_model.py` (leer la
  sección: `ObjSeamSec` en pmdl + `seamOfs` (+0x70))
- Prueba: `Scripts/extraccion/test_export_psp_model.py` (nuevo)

**Interfaces:**
- Produce: `BT3M` v3 = v2 + en la cabecera (relleno de +0x24..+0x2F) `u32 nseam_v` (+0x24), `u32 nseam_t` (+0x28),
  `u32 offset_seam` (+0x2C); en `offset_seam`: `nseam_v × {i16 nodo (índice en la tabla de nodos), i16 0, f32 peso,
  f32 u, f32 v, f32 x, f32 y, f32 z, f32 nx, f32 ny, f32 nz}` (40 B), luego `nseam_t × u16[3]` (alineado a 16), luego
  `u32 textura_base` (índice en la tabla de texturas, de `tex0Base` del primer triángulo) y la rampa de sombreado
  como entrada de textura más (`u32 textura_rampa`). Ejes y escala como los lotes (`(x, -y, -z) * escala`).
- Un modelo **sin** seam se escribe en v2, byte a byte igual que hoy.

Fuente: `Source/repo/src/sys/gfxm_d_c.c` (`ObjSeam_Transform`, `ObjSeam_Draw`), `gfxm_d_c.h` (`ObjSeamVtx` 0x70 B:
pos+0x00 con w = peso del primer nodo, normal +0x10, nodo +0x1C, uv +0x20; `ObjSeamTri` 0x20 B; `ObjSeamSec`).
Antes de escribir: leer en `gfxm_d_b.c` / `btl_obj.h` qué es la segunda matriz (`mtx[1]` tras `node->mtxA`) y el
segundo desfase (part +0x20), y anotarlo en el docstring. Si la rampa de sombreado (bloque 0x3D40) no está en el
archivo del modelo, documentar de dónde sale (común) antes de seguir.

- [ ] **Paso 1: pruebas que fallan**: `test_sin_seam_igual` (SHA-256 de `export(1, traje 0)` == la línea de
  `c1_n0.bin` en `huellas.txt`), `test_con_seam_v3` (primer `chara` con `seamOfs != 0` según un barrido de
  `0x590 + c*10 + t`: versión 3, `nseam_v` == `vtxCount` del disco, índices < `nseam_v`, todos los floats finitos),
  `test_variante_danada_con_seam` (si un traje 4..7 de ese personaje tiene seam, también sale v3).
- [ ] **Paso 2:** `python3 -m unittest test_export_psp_model -v` → FALLA.
- [ ] **Paso 3:** implementar.
- [ ] **Paso 4:** → PASA. `sh comparar_extracciones.sh` sobre c1 sin cambios.
- [ ] **Paso 5:** `Docs/reglas_de_extraccion.md` §7: quitar el seam de "lo que no hace".

### Tarea 4: dibujar el seam en el port

**Archivos:**
- Modificar: `Logic/src/graficos/modelo.rs` (`cargar` acepta v2 y v3; `Cargado` gana la sección seam; dibujo)

**Interfaces:**
- Consume: BT3M v3 (Tarea 3); `anim::huesos` (matrices por nodo, ya existente).
- Produce: nada nuevo hacia fuera; `Cargado::dibujar` dibuja también el seam.

Dibujo: tras los lotes, por cada nodo con seam dos matrices de hueso del GE: `M0 · T(−ofs0)` y `M1 · T(−ofs1)`
(lo que la Tarea 3 documentó), pesos `(peso, 1 − peso)`; dos pasadas como `ObjSeam_Draw`: textura base y rampa con
`u = 0.5 + 0.5·N·L` calculada en CPU (12..120 vértices) a un búfer duplicado por `crate::par()`. Medir `C` del OSD
con y sin seam: el aumento debe ser < 20 µs.

- [ ] **Paso 1:** exportar el personaje con seam de la Tarea 3 a `BT3Assets/psp/assets/` y añadirlo a mano a la
  lista de respaldo (temporal, se quita en la Tarea 5).
- [ ] **Paso 2:** `sh Logic/build.sh`; captura con `Logic/herramientas/probar_ppsspp.ps1` → hoy se ve roto o sin
  esas partes (anotar).
- [ ] **Paso 3:** implementar.
- [ ] **Paso 4:** captura de nuevo + render de referencia (`render_check.py` del mismo traje) en `montaje.py`: sin
  huecos ni triángulos estirados en las uniones; Goku Mid igual que antes (captura comparada).

### Tarea 5: índices en tiempo de ejecución

**Archivos:**
- Crear: `Logic/src/interfaz/indices.rs` (con `#[path]` en `main.rs`, junto a los de `interfaz/`)
- Modificar: `graficos/modelo.rs` (`PERSONAJES` pasa a respaldo `PERSONAJES_RESPALDO`), `graficos/escenario.rs`
  (`ESCENARIOS` → respaldo), `graficos/cielo.rs` (`CIELOS` → respaldo), `main.rs` (solo los usos de
  `modelo::PERSONAJES`, `ESCENARIOS`, `CIELOS` y la carga inicial), `interfaz/menu.rs`, `interfaz/idioma.rs`

**Interfaces:**
- Produce:
  - `pub struct FormaR { pub nombre: [u8; 44], pub chara: u32, pub trajes: u8, pub stocks: u8 }`
  - `pub struct PersonajeR { pub nombre: [u8; 44], pub forma0: u16, pub nformas: u8 }`
  - `pub struct EscenarioR { pub nombre: [u8; 40], pub esc: u8, pub banderas: u8, pub bytes: u32 }`
  - `pub unsafe fn cargar_indices()` (al arrancar, antes de la primera carga de personaje)
  - `pub fn personajes() -> &'static [PersonajeR]`, `pub fn formas(p: &PersonajeR) -> &'static [FormaR]`,
    `pub fn escenarios() -> &'static [EscenarioR]`, `pub fn nombre(b: &[u8]) -> &str`
  - Límites estáticos: `MAX_PERS = 192`, `MAX_FORMAS = 256`, `MAX_ESC = 40`.
- Si falta un índice o no valida (magia, versión 1, tamaños, `forma0 + nformas ≤ nformas_total`, nombre con 0), se
  llenan los `static` desde los respaldos actuales. `bat.formas` = formas del personaje presentes en el índice.
  "Traje n" en el menú solo para bits presentes de la máscara.

- [ ] **Paso 1:** pruebas de host en `indices.rs` (`#[cfg(test)]`, como las de `colision.rs`) que fallan:
  `valida_roster_bueno`, `rechaza_version_2`, `rechaza_truncado`, `rechaza_forma_fuera`, `rechaza_nombre_sin_cero`
  (bytes hechos a mano en la prueba con el formato de la Tarea 1).
- [ ] **Paso 2:** ejecutarlas como se ejecutan hoy las de `colision.rs` (ver `Logic/build.sh` / `CAMBIOS.md`) → FALLAN.
- [ ] **Paso 3:** implementar.
- [ ] **Paso 4:** → PASAN. PPSSPP con los assets actuales **sin** índices: arranca, Goku/Gohan/Goku Early y Yermo
  como antes (Foco 2). Con un `roster.bin` corrupto a propósito: igual (Foco 3).

### Tarea 6: menú paginado y cielo ligado al escenario

**Archivos:**
- Modificar: `Logic/src/interfaz/menu.rs`, `interfaz/idioma.rs`, `main.rs` (bloque de carga de cielo/escenario,
  ~1423–1450)

**Interfaces:**
- Consume: `indices::personajes/formas/escenarios` (Tarea 5).
- `Items` sigue con 32 huecos: páginas de 30 entradas + "Siguiente" / "Anterior" (textos en `idioma.rs`, es/en).
- Elegir un escenario carga su cielo automáticamente (si bit0); Mapa > Cielo se llena desde `escenarios()` y sigue
  pudiendo forzar otro cielo o ninguno (diagnóstico).

- [ ] **Paso 1:** `escenarios.bin` y `roster.bin` de prueba con 70 entradas (con `indices_psp.py`, nombres
  "Prueba NN", apuntando a charas/escenarios ya exportados).
- [ ] **Paso 2:** implementar.
- [ ] **Paso 3:** PPSSPP: recorrer 3 páginas en los dos sentidos, elegir la entrada 65, el cielo cambia con el
  escenario; capturas en `BT3Assets/capturas/`.

### Tarea 7: reserva del escenario al cargar

**Archivos:**
- Crear: `Logic/src/graficos/reserva_esc.rs`
- Modificar: `graficos/escenario.rs`, `graficos/cielo.rs`, `combate/colision.rs` (solo de dónde sale la memoria:
  `MALLAS`, `TEXTURAS`, `COL`), `main.rs` (antes de cargar otro escenario: `esperar_ge()` y `reserva_esc::liberar()`)

**Interfaces:**
- Produce:
  - `pub const TOPE_ESCENARIO: usize` (valor de la Tarea 11, provisional 4 MB)
  - `pub unsafe fn reservar(bytes: usize) -> bool` (un solo bloque con `sceKernelAllocPartitionMemory`, partición
    de usuario, alineado a 64; falso si `bytes > TOPE_ESCENARIO` o no hay memoria)
  - `pub unsafe fn tomar(bytes: usize) -> Option<&'static mut [u8]>` (trozos alineados a 16 dentro del bloque)
  - `pub unsafe fn liberar()` (`sceKernelFreePartitionMemory`)
- El tamaño a reservar es la suma de los tamaños de `_mapa.bin`, `_mapa_tex.bin`, `_arboles.bin`, `_cielo.bin`,
  `_cielo_tex.bin`, `_col.bin` (`sceIoLseek`) más los búferes de trabajo que dependan del escenario. `MAX_TESELAS`,
  `MAX_LISTAS`, `MAX_LOTES`, `MAX_SALIDA`, `MAX_TRI` se dimensionan con el escenario más grande (Tarea 11), sin
  cambiar cómo se usan.

- [ ] **Paso 1:** medir RAM libre (OSD) con el Yermo antes del cambio; anotar.
- [ ] **Paso 2:** implementar.
- [ ] **Paso 3:** PPSSPP: Yermo igual que antes (captura + `Map`/`C` del OSD sin cambio > 5%); RAM libre en el menú
  sin escenario sube ≈ 3,2 MB (los `static` quitados).
- [ ] **Paso 4 (Foco 1):** cambiar 20 veces Yermo ↔ otro escenario en PPSSPP: RAM libre final == inicial, sin
  cuelgue ni basura en pantalla.

### Tarea 8: orquestador y límites compartidos

**Archivos:**
- Crear: `Scripts/exportar_psp/exportar_todo.sh`, `Scripts/extraccion/exportar_todo.py`,
  `Scripts/extraccion/limites_psp.py`
- Prueba: `Scripts/extraccion/test_limites_psp.py`

**Interfaces:**
- Consume: `plantel()` (T2), `escribir_roster/escribir_escenarios` (T1), exportadores existentes por
  `subprocess` (los mismos argumentos que `exportar_personajes.sh`), `export_psp_sonido.py` con `PZS3US2.AFS`.
- Produce: `assets/roster.bin`, `assets/escenarios.bin`, `assets/informe_exportacion.md`; copia sin datos del juego
  en `Docs/port/INFORME_EXPORTACION.md` (nombres, tamaños, motivos; nada de bytes del juego).
- `limites_psp.py`: `ARENA_MODELO = 1024*1024`, `ARENA_ANIM = 1200*1024`, `TEC_BUF`, `KB_BUF`, `TOPE_ESCENARIO`
  con los valores del código Rust.

Reglas: un fallo (excepción o código ≠ 0) de una forma o escenario no para el resto: se anota y no entra al índice.
Forma base que falla → sale el personaje; transformación que falla o "no cabe" (modelo > `ARENA_MODELO` o anim >
`ARENA_ANIM`) → se quita solo esa forma. Paquete de efectos > `TEC_BUF` / `KB_BUF` o listado en
`Scripts/extraccion/efectos_omitidos.txt` → se borra ese paquete (la técnica usa el sustituto). Escenario cuya
reserva (suma de sus archivos) > `TOPE_ESCENARIO` → "no cabe". Escenarios 0..34; el 35 nunca.

- [ ] **Paso 1: prueba que falla**: `test_limites_igual_que_rust` lee `Logic/src/graficos/modelo.rs`,
  `animacion/anim.rs`, `main.rs` (TEC_BUF / KB_BUF) y `graficos/reserva_esc.rs` con una expresión regular y compara
  con `limites_psp.py`.
- [ ] **Paso 2:** `python3 -m unittest test_limites_psp -v` → FALLA.
- [ ] **Paso 3:** implementar `limites_psp.py` y el orquestador.
- [ ] **Paso 4:** → PASA. `sh Scripts/exportar_psp/exportar_todo.sh` completo (en segundo plano, largo); el
  informe lista cada personaje / escenario con estado. Los archivos de las 6 formas actuales y del Yermo dan el mismo
  SHA-256 que `huellas.txt` (salvo `e00_mapa*` del extractor, ver CLAUDE.md punto 5).

### Tarea 9: informe de efectos faltantes

**Archivos:**
- Crear: `Scripts/extraccion/informe_efectos.py`
- Prueba: `Scripts/extraccion/test_informe_efectos.py`

**Interfaces:**
- Consume: funciones de `export_psp_efectos.py` por `import` (sin modificarlo), `plantel()`.
- Produce: `Docs/port/EFECTOS_FALTANTES.md`: tabla forma × ranura (r0..r4, kb, carga) → `soportado` / `falta: <clase o
  tipos de parte>` / `omitido (no cabe | cuelga)`; resumen por clase (0, 1, 2, 9) y tipo de parte (9, 10, 15, …) con
  cuántas formas lo necesitan, para ordenar las tareas 13–21 de `EFECTOS_PLAN.md`.
- Soportado hoy = lo hecho en las tareas 1–12 de `EFECTOS_PLAN.md` (tabla `SOPORTADO` al principio del script, con
  la fuente).

- [ ] **Paso 1: pruebas que fallan**: `test_kamehameha_goku_soportado` (c1 r2 → soportado),
  `test_informe_tiene_todas_las_formas` (filas == formas de `plantel()`).
- [ ] **Paso 2:** → FALLA. **Paso 3:** implementar. **Paso 4:** → PASA; el orquestador (T8) lo llama al final.

### Tarea 10: BT3Extractor

**Archivos:**
- Modificar: `Scripts/extractor_windows/BT3Extractor.cs` (añadir; no cambiar `ExportarHudTex`, `AuraTex`, `AuraPrm`,
  `Mapa`, `Cielo`, `Colision`, `Carga`, `RanuraEft`, `KbEft`, `ComunEft`), `huellas.txt`, `INSTRUCCIONES.txt`

**Interfaces:**
- `PERSONAJES` fijo → `Plantel(Afs)` (mismas reglas que T2), `ExportarModelo` con seam v3 (misma salida que T3),
  `EscribirRoster` (T1), mismos límites que `limites_psp.py`.
- `escenarios.bin` y terreno **no** salen del extractor.

- [ ] **Paso 1:** `BT3Extractor.exe --afs <AFS>` antes del cambio → "0 distintos" (línea base).
- [ ] **Paso 2:** implementar; `compilar.bat`.
- [ ] **Paso 3:** salida del extractor vs. la de T8 para todos los archivos que ambos producen: idénticos (script de
  comparación por SHA-256). Los archivos que ya tenían huella: 0 distintos.
- [ ] **Paso 4:** `--generar-huellas` solo añade líneas nuevas (diff de `huellas.txt`: ninguna línea existente
  cambia). Actualizar `INSTRUCCIONES.txt` (número de archivos y tamaño aproximado).

### Tarea 11: pruebas de rendimiento y resistencia

**Archivos:**
- Crear: `Logic/herramientas/probar_escenarios.ps1`, `Logic/herramientas/probar_formas.ps1`,
  `Docs/escenarios/RENDIMIENTO_ESCENARIOS.md`, `Docs/port/GUION_PSP_REAL.md`
- Modificar: `Scripts/extraccion/efectos_omitidos.txt`, `graficos/reserva_esc.rs` (`TOPE_ESCENARIO` definitivo),
  `limites_psp.py`

- [ ] **Paso 1:** `TOPE_ESCENARIO` = RAM libre mínima en pelea con el par de formas más pesado (del informe de T8)
  menos 1 MB de margen, en PSP-1000 (heap del port). Volver a correr T8 si cambia.
- [ ] **Paso 2:** `probar_escenarios.ps1`: por cada escenario del índice, PPSSPP con cámara inicial y pelea corta;
  guarda captura y la línea del OSD (FPS, CPU, `Map`, GE, RAM). Tabla en `RENDIMIENTO_ESCENARIOS.md` con
  ✔ / ✘ contra 1000 µs.
- [ ] **Paso 3:** `probar_formas.ps1`: por cada forma, cargar, cada traje presente, un ciclo de animación y cada
  técnica (estilo `correr_resistencia.ps1`). Una forma que cuelga por un paquete de efectos → su paquete a
  `efectos_omitidos.txt`, repetir T8 para esa forma, anotarlo en `EFECTOS_FALTANTES.md` para el equipo de efectos.
- [ ] **Paso 4:** `GUION_PSP_REAL.md`: qué copiar a `PSP\GAME\BudokaiTenkaichi 3 Dev\`, qué escenarios medir y qué
  línea del OSD apuntar. Lo ejecuta el equipo en la PSP real; los resultados se añaden a `RENDIMIENTO_ESCENARIOS.md`.

### Tarea 12: documentación

**Archivos:**
- Modificar: `Docs/port/CAMBIOS.md` (sección propia), `Scripts/extraccion/LEEME.md` (scripts nuevos, seam ya no es
  límite), `Docs/escenarios/MAPA.md` (todos los escenarios exportados; reserva al cargar), `INSTRUCCIONES.txt`
  (exportar todo), memoria del proyecto si cambia algo no obvio.

- [ ] **Paso 1:** escribir; comprobar que ningún documento cita aún "solo se exporta el 0" ni `PERSONAJES` fijo.
