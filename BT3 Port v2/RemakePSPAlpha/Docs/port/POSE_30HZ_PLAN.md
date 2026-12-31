# Pose a 30 Hz en fase con el juego — plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Con la opción "Animacion PJ", la pose de los peleadores se recalcula en los cuadros con paso de 30 Hz (`paso30`) en
vez de por reloj; el rival lejano, cada 3 pasos de 60 Hz.

**Architecture:** Una decisión pura por peleador en `graficos/ritmo_pose.rs` (probada en el simulador). `main.rs` la
evalúa una vez por cuadro y por lado y deja el resultado en `modelo::RECALCULAR`. `modelo::dibujar` usa ese resultado
en lugar del reloj, y fuerza el cálculo si cambió el modelo.

**Tech Stack:** Rust no_std (PSP), simulador `Scripts/simulador_batalla` (`cargo test -p sim --release`), PPSSPP.

**Spec:** `Docs/port/POSE_30HZ_DISENO.md`

## Global Constraints

- Velocidad de la animación sin cambios: el fotograma avanza 1 por paso de 60 Hz.
- Desplazamiento, cámara, lógica y `posar` sin cambios (siguen a 60 Hz).
- Opción apagada o fuera de batalla: la pose se calcula en cada cuadro.
- A 30 FPS (2 pasos por cuadro) se calcula en todos los cuadros, en los dos ritmos.
- Compilar: `MSYS_NO_PATHCONV=1 wsl -e bash -lc 'cd ".../RemakePSPAlpha" && sh Logic/build.sh'`; el proyecto no es un repositorio git (no hay commits).

## Review Focus

- Cambio de personaje en mitad de la pelea: la primera pose del modelo nuevo se calcula ya (no se dibuja la pose del anterior).
- Cuadro de 0 pasos (no ocurre hoy, `pasos` se fija a 1..2): se trata como 1.
- El rival no dibujado (modo sin rival): la decisión del rival se sigue evaluando sin efectos.
- Fundido del jugador: sigue avanzando en los cuadros sin cálculo (`anim::avanzar_fundido`).
- Entrar en batalla desde el menú: la primera pose se calcula aunque ese cuadro no tenga paso30.

---

### Task 1: Decisión del ritmo en `ritmo_pose.rs`

**Files:**
- Modify: `Logic/src/graficos/ritmo_pose.rs` (sustituye `Modo`, `intervalo_us`, `intervalos_pj`, `toca`, `MARGEN_US`, `LEJOS_M` se queda; `Accion` / `Efectos` no se tocan)
- Test: sus pruebas en el mismo archivo (entra en el simulador por `#[path]`, ya está)

**Interfaces:**
- Produces:
  - `pub enum Ritmo { Siempre, Paso30, Cada3 }` (`Clone, Copy, PartialEq, Eq, Debug`)
  - `pub fn ritmos_pj(activa: bool, dist_r: f32) -> (Ritmo, Ritmo)` — activa: `(Paso30, Paso30)` si `dist_r <= LEJOS_M`, si no `(Paso30, Cada3)`; apagada: `(Siempre, Siempre)`
  - `#[derive(Default)] pub struct Pose` con `pub fn decidir(&mut self, pasos: u32, paso30: bool, ritmo: Ritmo) -> bool` y `pub fn olvidar(&mut self)` (el próximo `decidir` devuelve true)

- [ ] **Step 1: Escribir las pruebas (fallan: no existen los tipos)**

```rust
// n cuadros a 60 FPS (1 paso, paso30 alterno empezando en true) o a 30 FPS (2 pasos, paso30 siempre)
fn cuadros(ritmo: Ritmo, n: usize, a30: bool) -> Vec<bool> { /* Pose::default(), decidir por cuadro */ }

#[test] fn paso30_a_60_fps_calcula_en_los_cuadros_con_paso30()   // == [true,false,true,false,...], 30 de 60
#[test] fn cada3_a_60_fps_cadencia_fija()                        // true en 0,3,6,...: 20 de 60
#[test] fn a_30_fps_calcula_siempre()                            // Paso30 y Cada3: 30 de 30
#[test] fn siempre_calcula_cada_cuadro()                         // 60 de 60
#[test] fn la_primera_vez_y_tras_olvidar_calcula()               // decidir(1, false, Paso30) == true la 1.ª vez;
                                                                // olvidar(); decidir(1, false, Cada3) == true
#[test] fn opcion_pj_jugador_paso30_rival_segun_distancia()      // ritmos_pj(true, 10.0) == (Paso30, Paso30);
                                                                // ritmos_pj(true, 80.0) == (Paso30, Cada3);
                                                                // ritmos_pj(false, 80.0) == (Siempre, Siempre)
```
Las pruebas viejas de `toca` / `intervalo_us` / `intervalos_pj` se borran con su código.

- [ ] **Step 2: Ejecutar y ver el fallo**

Run: `cd Scripts/simulador_batalla && cargo test -p sim --release ritmo_pose` (en WSL)
Expected: error de compilación `cannot find type Ritmo` / `Pose`.

- [ ] **Step 3: Implementar**

`Pose { pasos: u32, listo: bool }`: `pasos` = pasos de 60 Hz acumulados desde el último cálculo (`pasos.max(1)` por
cuadro). `decidir`: si `!listo` → calcula; `Siempre` → calcula; con `pasos >= 2` en el cuadro → calcula (30 FPS);
`Paso30` → calcula si `paso30`; `Cada3` → calcula si el acumulado llega a 3. Al calcular, acumulado = 0 y `listo` = true.

- [ ] **Step 4: Ejecutar todo el simulador**

Run: `cargo test -p sim --release`
Expected: todas pasan (126 − 5 viejas + 6 nuevas = 127).

### Task 2: Conectar en `modelo.rs` y `main.rs`, medir, documentar

**Files:**
- Modify: `Logic/src/graficos/modelo.rs` (`INTERVALO_POSE` → `pub static mut RECALCULAR: [bool; 2]`; `POSE_ULT` guarda solo la clave del modelo; `dibujar` calcula si `RECALCULAR[lado]` o la clave cambió)
- Modify: `Logic/src/main.rs` (`intervalos_pose` → evaluación de `ritmo_pose::Pose` por lado una vez por cuadro, antes del dibujo del jugador; fuera de batalla `Ritmo::Siempre`; al salir de batalla `olvidar()` los dos)
- Modify: `Docs/port/CAMBIOS.md` (nuestra sección: la línea del ritmo de la pose)

**Interfaces:**
- Consumes: `ritmo_pose::{Ritmo, ritmos_pj, Pose}` de la tarea 1; `pasos` y `paso30` del bucle de `main.rs`.

- [ ] **Step 1:** Cambiar `modelo.rs` y `main.rs` como arriba; compilar sin avisos nuevos.
- [ ] **Step 2: Medir e08** con las dos opciones activas: `probar_escenarios.ps1 -Desde 8 -Hasta 8 -SinTabla` (×2) y la carga de ki (secuencia de la sesión anterior).
  Expected: FPS 60; P ≈ 370 µs (como con el reloj); C sin subir.
- [ ] **Step 3: Capturas en la Llanura** en pelea, con el jugador moviéndose: el modelo se dibuja entero y sin poses ajenas.
- [ ] **Step 4:** Anotar en `Docs/port/CAMBIOS.md`; `cargo test -p sim --release` en verde.
