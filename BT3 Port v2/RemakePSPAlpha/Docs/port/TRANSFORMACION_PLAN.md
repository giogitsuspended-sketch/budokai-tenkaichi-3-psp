# Transformación SSJ igual a PS2 — plan de implementación

> **Para agentes:** usar superpowers:executing-plans (en esta sesión) o superpowers:subagent-driven-development.
> Pasos con casillas (`- [ ]`).

**Objetivo:** que la secuencia de transformación Goku (Mid) → SSJ del port se vea como en PS2, corrigiendo cada
diferencia visible en ≥20 fotogramas comparados.

**Arquitectura:** primero se captura (PCSX2 y PPSSPP) y se hace la tabla de diferencias; después, una tarea por
diferencia, cada una portada desde su función original y comprobada con nueva captura. La lógica va en módulos que
compila el simulador (con pruebas); el dibujo, en `efectos/dibujo/` (solo PSP).

**Tecnología:** Rust (psp crate, GU), simulador `Scripts/simulador_batalla` (cargo test), PCSX2 por control del
escritorio, PPSSPP con `Logic/herramientas/probar_ppsspp.ps1`.

**Diseño:** `Docs/port/TRANSFORMACION_DISENO.md`.

## Restricciones globales

- Durante la transformación se admite más coste de CPU / GE y bajar de 60 FPS; fuera de ella, CPU ≤ 1000 µs por cuadro
  y ningún coste nuevo.
- No se toca: paso fijo de 60 Hz (`MAX_PASOS`, `paso_juego` / `paso30`), las dos listas del GE, LOD del mapa, cielo,
  `sceCtrlPeekBufferPositive`. Estado del juego dentro del bucle de 60 Hz; efectos a 30 Hz.
- Toda lógica sale del original (`BT3_2026-11-30/repo/src`) con la fuente anotada en comentario.
- `BT3Assets/` no se comparte, sube ni adjunta. En `BT3Extractor.cs` los `Exportar*` existentes no cambian.
- No se cambia la configuración de PCSX2 sin preguntar.
- Sin git: el "commit" de cada tarea es su entrada en la sección de Claude de `Docs/port/CAMBIOS.md`.
- Compilar: `MSYS_NO_PATHCONV=1 wsl -e bash -lc 'cd "/mnt/c/Users/mofaz/Desktop/MofaZ/BT3 PSP/RemakePSPAlpha" && sh Logic/build.sh'`.
- Pruebas: en `Scripts/simulador_batalla`,
  `MSYS_NO_PATHCONV=1 wsl -e bash -lc 'PATH=$HOME/.cargo/bin:$PATH cargo test -p sim --release'` (hoy 185).

## Foco de revisión

- Pausa (START) en mitad de la transformación: el blanco, la onda y el escenario oculto deben congelarse y seguir, no
  quedarse puestos al salir.
- Transformación del rival (CPU) en vez del jugador: mismos efectos sobre el rival.
- Juego a 30 FPS (opción del menú): mismos tiempos (efectos por `paso30`, no por cuadro).
- Transformación interrumpida (golpe o fin de combate): escenario visible y sin onda al terminar.
- Rendimiento después de la transformación: CPU por cuadro igual que antes (onda y copias del cuadro apagadas).

---

### Tarea 1: Capturas de referencia PCSX2

**Archivos:** crear `BT3Assets/capturas/ps2_transformacion/01..NN.png` (NN ≥ 20).

- [ ] Abrir PCSX2 (`C:\Program Files\PCSX2`) con control del escritorio; batalla Goku (Mid) vs cualquiera en Llanura.
- [ ] Iniciar la transformación a SSJ y capturar ≥20 fotogramas repartidos en sus ~5 s (cada ~0,25 s; usar pausa /
  avance de cuadro del emulador si existe sin cambiar su configuración).
- [ ] Anotar en `TRANSFORMACION_DISENO.md` el tiempo de cada fotograma desde la pulsación.

Esperado: ≥20 PNG que cubren del inicio (cámara cerca) al final (SSJ revelado, escenario normal).

### Tarea 2: Capturas PPSSPP y tabla de diferencias

**Archivos:** crear `BT3Assets/capturas/psp_transformacion/01..NN.png`; modificar `Docs/port/TRANSFORMACION_DISENO.md`
(sección "Diferencias").

- [ ] Capturar los mismos tiempos con `probar_ppsspp.ps1` (secuencia Goku (Mid) + `v` = SELECT, una `foto` por tiempo).
- [ ] Montaje lado a lado PS2 / PSP por fotograma (`scratchpad/lado.py`).
- [ ] Tabla: fotograma, diferencia, efecto original responsable (función y archivo), tarea que la corrige. Ordenar por
  visibilidad.

Esperado: cada diferencia asignada a una tarea 3-6 o a una tarea nueva añadida a este plan (misma forma).

### Tarea 3: Onda de pantalla (ScrWarp)

**Archivos:**
- Crear: `Logic/src/efectos/onda_pantalla.rs` (lógica: `ScrWarp_Alloc` / `ScrWarp_Step` / `ScrWarp_IsOnScreen`,
  battle/stg_b.c:1270-1390).
- Crear: `Logic/src/efectos/dibujo/onda_pantalla.rs` (dibujo: `ScrWarp_Draw`, stg_b.c:1390).
- Modificar: `Logic/src/efectos/transformacion.rs` (las dos `ScrWarp_Spawn` que hoy solo cuentan `ondas` crean ondas).
- Modificar: `main.rs` (llamar al dibujo tras la escena, antes del HUD) y el `mod` del simulador.

**Interfaces:**
- Produce: `pub struct Ondas { .. }`, `Ondas::lanzar(&mut self, centro: V3, ..)`, `Ondas::paso(&mut self)` (30 Hz),
  `Ondas::activas(&self) -> bool`; dibujo `Ondas::dibujar(&self, st: &mut Stats)` (solo PSP).

- [ ] Prueba `onda_avanza_y_termina`: tras `lanzar`, `activas()` es true y, tras los pasos de vida del original, false;
  radio / amplitud por paso con los valores de `ScrWarp_Step`.
- [ ] Ejecutarla: falla (no existe `Ondas`).
- [ ] Implementar la lógica de `ScrWarp_Step` / `ScrWarp_IsOnScreen`.
- [ ] Ejecutar pruebas: pasan todas.
- [ ] Dibujo: copiar el búfer de cuadro a una textura (`sceGuCopyImage`) solo si `activas()`, y redibujarla en una malla
  con las UV desplazadas como `ScrWarp_PutVertex`. Sin onda activa, cero coste.
- [ ] Compilar, capturar los fotogramas de la Tarea 2 donde aparece la onda, comparar; entrada en CAMBIOS.md.

### Tarea 4: Escenario oculto (EftStage_SetDrawOn)

**Archivos:** modificar `Logic/src/efectos/transformacion.rs` (estado `escenario_visible: bool` según las llamadas a
`EftStage_SetDrawOn` en battle/eft_ab_b.c) y `main.rs` (saltar mapa / cielo / árboles si es false, sin tocar su código).

- [ ] Prueba `transformacion_oculta_y_restaura_escenario`: false en el paso donde el original llama `SetDrawOn(0)`,
  true al terminar y al cancelar.
- [ ] Ejecutarla: falla. Implementar. Ejecutar todas: pasan.
- [ ] Compilar, capturar, comparar; entrada en CAMBIOS.md.

### Tarea 5: Atributos que faltan (tipos 2 / 3 / 6, sprite del tipo 5)

**Archivos:** modificar `Logic/src/efectos/transformacion.rs` y el emisor / dibujo del tipo correspondiente en
`Logic/src/efectos/` según `BtlChar_SpawnFxBits0` y `EftEmit_SpawnType*`.

- [ ] Solo los atributos que la tabla de la Tarea 2 señala como visibles. Por cada uno: prueba que falla con el valor
  del original, implementación, todas las pruebas pasan.
- [ ] Compilar, capturar, comparar; entrada en CAMBIOS.md.

### Tarea 6: Mezcla de la capa 3 (brillo central)

**Archivos:** modificar `Logic/src/efectos/dibujo/sprite.rs` / `animado.rs` / `ptcl.rs` (donde se dibujen partes con
capa 3).

- [ ] Sustituir la aproximación aditiva de la capa 3 (GS: Cd·(1+As)) por dos pasadas en el GE: la aditiva actual más
  una segunda con `BlendFactor::DstColor` y alfa de la fuente, solo para capa 3.
- [ ] Compilar, capturar los fotogramas con brillo central, comparar con PS2; entrada en CAMBIOS.md.

### Tarea 7: Verificación final

- [ ] Las 185 + nuevas pruebas pasan.
- [ ] Nueva serie completa de ≥20 fotogramas PPSSPP, montaje final con PS2 en `BT3Assets/capturas/`.
- [ ] Comprobar el foco de revisión (pausa, rival, 30 FPS, interrupción, CPU después) en PPSSPP.
- [ ] Copiar `EBOOT.PBP` y `assets` cambiados a `E:\PSP\GAME\BudokaiTenkaichi 3 Dev\` (robocopy /XO) si la Memory
  Stick está puesta.
