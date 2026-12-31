# Peleadores en tiras (etapa 1, al cargar) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** al cargar un peleador, rehacer sus lotes de triángulos sueltos en tiras (mismos triángulos, ~3 veces menos
vértices) y dibujarlos con `TriangleStrip`, en la pasada base y en la de la sombra.

**Architecture:** función pura `tiras::de_lista` (índices de la tira a partir de la lista) probada en el simulador;
`modelo::cargar` la aplica en su sitio a los vértices del lote (28 B) y a los de su sombra (32 B) y marca el lote;
`modelo::dibujar` elige la primitiva por lote.

**Tech Stack:** Rust no_std (rust-psp), simulador `Scripts/simulador_batalla` (cargo test en WSL), PPSSPP.

**Spec:** `Docs/port/TIRAS_DISENO.md`

## Global Constraints

- Sin ningún cambio visible: mismos triángulos, mismos vértices, misma piel; un lote que no gana o no cabe queda como
  lista (dibujo de antes).
- No se reexporta nada; `huellas.txt` y `BT3Extractor.cs` no cambian; los BT3M v2 / v3 y los BT3S actuales cargan.
- Zonas protegidas de `CLAUDE.md` intactas; nada de esto cambia el estado del juego (solo carga y dibujo).
- Sin git en el proyecto: los pasos "Commit" se sustituyen por la línea del registro de ejecución.
- Build: `MSYS_NO_PATHCONV=1 wsl -e bash -lc 'cd "/mnt/c/Users/mofaz/Desktop/MofaZ/BT3 PSP/RemakePSPAlpha" && sh Logic/build.sh'`
  (solo los avisos ya existentes de `efectos/emisor.rs`). Tests: `cd Scripts/simulador_batalla && MSYS_NO_PATHCONV=1
  wsl -e bash -lc 'PATH=$HOME/.cargo/bin:$PATH cargo test -p sim --release'` (141 antes de empezar).
- CAMBIOS: viñeta propia en `Docs/port/CAMBIOS.md`, sección "RemakePSPAlpha_44 + escenarios", tras la del cel shading.

## Review Focus

1. Tira que empieza en posición impar (el exportador saltó un degenerado al principio): debe reconstruirse igual.
2. El mismo vértice (mismos bytes) repetido en sitios no contiguos de la lista: no debe unir triángulos que no eran
   de la misma tira de forma que cambie el conjunto de triángulos.
3. Lote mayor que el búfer de trabajo o con más de 65535 vértices: queda como lista, sin leer ni escribir fuera.
4. BT3S que no corresponde o falta: la base se convierte igual; la sombra queda desactivada como hoy (no se toca).
5. `CullFace` activo al dibujar un peleador (el escenario lo enciende y apaga): las tiras invierten el giro de los
   triángulos impares, así que el peleador debe dibujarse con el culling apagado.

---

### Task 1: `tiras::de_lista` (lógica pura)

**Files:**
- Create: `Logic/src/graficos/tiras.rs`
- Modify: `Scripts/simulador_batalla/sim/src/main.rs` (junto al `#[path = ".../celshading.rs"] mod celshading;`)
- Modify: `Logic/src/main.rs` (`#[path = "graficos/tiras.rs"] mod tiras;` junto al de celshading)

**Interfaces:**
- Produces: `pub fn de_lista(v: &[u8], tam: usize, idx: &mut [u16]) -> Option<usize>` — `v` = `n` vértices de `tam`
  bytes (lista de triángulos, `n % 3 == 0`); escribe en `idx[..k]` el índice del vértice de entrada de cada vértice
  de la tira y devuelve `Some(k)` solo si `k < n` y `idx.len() >= k`; `None` si no gana, si `n > 65535` o si no cabe.
- Produces: `pub fn aplicar(v: &mut [u8], tam: usize, idx: &[u16], tmp: &mut [u8])` — copia los `n` vértices a `tmp`
  y escribe el vértice `k` = el `idx[k]` de entrada (requiere `tmp.len() >= v.len()`).

- [ ] **Step 1: Write the failing tests** (en `tiras.rs`, `#[cfg(test)] mod pruebas`). Ayudas de prueba: vértices de
  `tam = 4` (un `u32` con su id); `desenrollar(tira, inicio_impar)` = lo que hace el exportador
  (`export_psp_model.py` 116-127: triángulo `i` = `(v[i], v[i+1], v[i+2])`, con los dos primeros cambiados si `i` es
  impar, contando `i` desde 1 si `inicio_impar`; salta los que repiten vértice); `conjunto(tris)` = multiconjunto de
  triángulos como tríos ordenados de ids, sin degenerados.

```rust
#[test] fn una_tira() // tira de 6 ids → lista de 12 vértices; Some(6); conjunto igual
#[test] fn tira_impar() // la misma desenrollada con inicio_impar → Some(6); conjunto igual
#[test] fn dos_tiras_unidas() // tiras de 5 y 4 ids (ids distintos) seguidas → Some(5 + 4 + 2); conjunto igual
#[test] fn sueltos_no_ganan() // 3 triángulos sin vértices comunes → None
#[test] fn vertice_repetido_lejos() // tira A = [1,2,3,4], tira B = [3,9,8,7] (el 3 se repite) → conjunto igual
#[test] fn azar_mismo_conjunto() // 200 listas de tiras pseudoaleatorias (LCG fijo, 1..6 tiras de 3..12 ids, ids
                                 // repetidos posibles, inicio par o impar) → si Some, conjunto igual; nunca k >= n
#[test] fn limites() // n > 65535 → None; idx corto → None sin escribir fuera
#[test] fn aplicar_reordena() // aplicar con idx [2,0,1] sobre 3 vértices de 4 B → [v2, v0, v1]
```

- [ ] **Step 2: Run the tests** — Expected: FAIL (`cannot find function de_lista`).

- [ ] **Step 3: Implement `de_lista` y `aplicar`.** Algoritmo de `de_lista` (por triángulo `j`, vértices
  `a, b, c` = `3j, 3j+1, 3j+2`, iguales si sus `tam` bytes son iguales): estado = los dos últimos vértices de la tira
  en curso en el orden de la tira `(x, y)` y la paridad de la posición siguiente. Sigue la tira si (par) `a == x &&
  b == y` o (impar) `a == y && b == x`: se añade `c`, `(x, y) = (y, c)`, cambia la paridad. Si no, empieza una tira:
  si la salida no está vacía añade su último índice y `a` o `b` según el orden elegido (unión degenerada, +2); orden
  `(a, b, c)` con siguiente impar, salvo que el triángulo `j + 1` empiece por `(a, c)`, y entonces orden `(b, a, c)` con
  siguiente par. El sentido de giro no importa (culling apagado, Task 2).

- [ ] **Step 4: Run the tests** — Expected: `test result: ok. 149 passed`.

- [ ] **Step 5:** registro: `Task 1: complete (...)`.

### Task 2: conversión al cargar y dibujo en tiras

**Files:**
- Modify: `Logic/src/graficos/modelo.rs` (`Cargado`, `cargar`, `dibujar`, `sombra_lote`)
- Modify: `Docs/port/CAMBIOS.md`

**Interfaces:**
- Consumes: `tiras::de_lista`, `tiras::aplicar` (Task 1); `celshading::Sombra::leer` (existente) para validar el BT3S.
- Produces: campo `Cargado::tiras: [u64; 64]` (bit `l` = el lote `l` es tira; 4096 lotes como máximo, `validar`);
  `fn es_tira(&self, l: usize) -> bool`.

- [ ] **Step 1:** en `cargar`, tras `cargar_sombra` y antes del `sceKernelDcacheWritebackAll` siguiente: búferes
  estáticos `MAX_V_LOTE = 2048` (`[u16; 2048]` de índices y `Align16<[u8; 2048 * 32]>` de trabajo); si el BT3S es
  válido (`Sombra::leer` con las cuentas del BT3M), por cada lote con `nv <= MAX_V_LOTE`: `de_lista` sobre sus
  vértices de 28 B; si `Some(k)`, `aplicar` a la base (28 B) y a su sombra (32 B, offset de la tabla del BT3S en
  `48 + l * 12 + 8`), escribir `k` en las dos tablas (`lotes + l * 16 + 4` y `48 + l * 12 + 4` del BT3S) y poner el
  bit. Sin BT3S válido, solo la base. Las esferas del contorno (`esferas`) se calculan sobre los mismos vértices: da
  igual antes o después. Una línea en el registro: `tiras: <vértices antes> -> <después>, <lotes en lista> en lista`.
- [ ] **Step 2:** en `dibujar`: `sceGuDisable(GuState::CullFace)` al empezar; primitiva `TriangleStrip` si
  `es_tira(l)` (base y `sombra_lote`), `Triangles` si no; `st.triangulos` suma `nv - 2` en las tiras.
- [ ] **Step 3: Build y tests** — Expected: compila solo con los avisos de `emisor.rs`; `149 passed`.
- [ ] **Step 4: PPSSPP** — `probar_ppsspp.ps1 -Segundos 9 -Teclas "espera:500 foto {DOWN} {DOWN} {DOWN} z espera:300
  z espera:7500 foto" -Salida "tiras.png"` y lo mismo con Goku (Mid) SSJ (índice 7, `SEL` transforma). Expected:
  jugador y rival iguales a `cel_rect_1/2.png` ampliados (sombra, contorno, sin huecos ni triángulos sueltos); el
  registro muestra la línea `tiras:` con "después" < "antes"; el OSD `Tris` / `Llam` no cambia en el menú.
- [ ] **Step 5:** viñeta en `CAMBIOS.md` (qué, por qué con las fotos del usuario, cifras del registro, falta la PSP
  real; etapa 2 = exportador y quitar esta conversión). Registro: `Task 2: complete (...)`.
