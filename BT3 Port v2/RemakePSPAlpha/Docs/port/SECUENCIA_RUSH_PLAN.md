# Secuencia de las técnicas de rush — plan de implementación

> **Para agentes:** usar superpowers:subagent-driven-development (recomendado) o superpowers:executing-plans.
> Pasos con casillas (`- [ ]`).

**Objetivo:** que la secuencia de cualquier rush (atacante 0x12D..0x12F, víctima 0x139..0x13B) se vea en pareja como en
el juego: la víctima con la animación del atacante adaptada a su esqueleto, los dos sobre el mismo origen, y, en la
etapa 2, colocados en cada paso con la tabla `place[]` y el punto de cinemáticas del escenario.

**Arquitectura:** la lógica pura (adaptación de pistas, colocación de la víctima, conversión de la tabla de lugares)
va en módulos que compila el simulador, con pruebas. `main.rs` solo conecta: qué archivo de animaciones abre la capa 2
y qué datos pasa al rival. La etapa 2 añade un exportador nuevo y no toca los existentes.

**Tecnología:** Rust (crate psp, GU), simulador `Scripts/simulador_batalla` (cargo test), Python en WSL y
`BT3Extractor.cs` (C#), PPSSPP con `Logic/herramientas/probar_ppsspp.ps1`.

**Diseño:** `Docs/port/SECUENCIA_RUSH_DISENO.md` (aprobado el 2026-12-11). Léelo antes de cada tarea.

## Restricciones globales

- No se toca: `Logic/src/efectos/`, `graficos/aura.rs`, `carga.rs`, `ptcl.rs`, `texpack.rs`, `escenario.rs`, `cielo.rs`,
  `combate/colision.rs` (se pueden **llamar** sus funciones públicas, pero no editarlas); exportadores de efectos / mapa /
  cielo / colisión; `Exportar*` existentes de `BT3Extractor.cs`; paso fijo de 60 Hz; las dos listas del GE;
  `sceCtrlPeekBufferPositive`.
- Estado del juego dentro del bucle de 60 Hz; probar a 60 y a 30 FPS.
- CPU de pelea ≤ 1000 µs por cuadro: abrir la animación de la víctima usa la misma caché; la adaptación recorre una vez
  las pistas al abrir, no en cada cuadro.
- Nada de ids de personaje, de escenario ni de animación concreta escritos a mano: todo sale de ranura, paso, tabla de
  flags y datos del atacante.
- Toda lógica sale del original (`Source/repo/src`) con la fuente anotada en un comentario.
- `BT3Assets/` no se comparte, sube ni adjunta.
- Sin git: el "commit" de cada tarea es su entrada en la sección de Claude de `Docs/port/CAMBIOS.md` (sin editar las de
  otros).
- Compilar: `MSYS_NO_PATHCONV=1 wsl -e bash -lc 'cd "/mnt/c/Users/mofaz/Desktop/MofaZ/BT3 PSP/RemakePSPAlpha" && sh Logic/build.sh'`.
- Pruebas: en `Scripts/simulador_batalla`,
  `MSYS_NO_PATHCONV=1 wsl -e bash -lc 'PATH=$HOME/.cargo/bin:$PATH cargo test -p sim --release'`. Anota el total de antes
  de empezar; ninguna prueba existente puede romperse.

## Foco de revisión

1. **Rival del mismo personaje que el atacante** (Goku Mid contra Goku Mid SSJ, o espejo): los ids 0x143.. existen en
   los dos archivos. La víctima debe usar el del atacante y su versión adaptada, nunca una copia de la caché del rival
   con el mismo id. Prueba en la Tarea 3.
2. **Rival de otra altura** (uno alto y uno bajo): las traslaciones se escalan en y por altura víctima / altura
   atacante. La raíz que coloca a la víctima también va adaptada. Prueba en la Tarea 1.
3. **Juego a 30 FPS:** la víctima sigue en el mismo fotograma que el atacante y no se queda un paso atrás. Prueba en la
   Tarea 2.
4. **Rival que muere con el daño de la secuencia, con IA:** al acabar no debe volver a la IA (`cpu.recuperar` ya mira
   `riv.ko()`) y debe salir de `Victima`. Prueba en la Tarea 4.
5. **Secuencia cerca del borde del escenario:** durante la secuencia no hay límite de radio. Al acabar, el primer paso
   normal no debe teletransportar al luchador; el límite de siempre lo trae de vuelta. Prueba en la Tarea 2.

---

## Etapa 1

### Tarea 1: Adaptación de un movimiento a otro esqueleto

**Archivos:**
- Crear: `Logic/src/animacion/retarget.rs` (puro, sin `psp`).
- Modificar: `Scripts/simulador_batalla/sim/src/main.rs` (añadir `#[path = "../../../../Logic/src/animacion/retarget.rs"] mod retarget;`).
- Modificar: `Logic/src/main.rs` (declarar el módulo como los demás `#[path]`).
- Modificar: `Logic/src/animacion/anim.rs` (envoltorio sobre el búfer de reproducción).
- Modificar: `Logic/src/graficos/modelo.rs` (reposos por id de nodo).

**Interfaces:**
- Produce `retarget::NODOS: usize = 71` (BOBJ_NODE_MAX).
- Produce `pub fn retarget::adaptar(mov: &mut [u8], origen: &[Option<[f32; 3]>; 71], destino: &[Option<[f32; 3]>; 71], escala_y: f32)`.
  `mov` es el movimiento descomprimido (formato `BobjAnim`: `track[id]` = u16 en `6 + id × 2`; la pista está en
  `track[id] × 4`; `BobjTrack { u16 flags; u16 count; BobjKey key[count] }`, con `BobjKey` de 0x18 bytes y x, y, z
  f32 en +0, +4, +8). Para cada id < 71 con `track[id] != 0`, con pista sin el bit 0 de `flags` (no solo rotación) y
  con `origen[id]` **y** `destino[id]` presentes: cada clave `k = (k − origen) ; k.y *= escala_y ; k += destino`
  (`BtlObjAnim_Retarget`, `bobj_a.c:109`, rama `useTable = 0, useOwn = 0`; `BtlObj_FindBound` nulo → nodo sin tocar).
- Produce `pub fn anim::adaptar_capa(mov: &Movimiento, origen: &[Option<[f32; 3]>; 71], destino: &[Option<[f32; 3]>; 71], escala_y: f32)`:
  llama a `retarget::adaptar` sobre `MOV[mov.capa]`, nunca sobre la caché.
- Produce `pub fn modelo::Cargado::reposos(&self) -> [Option<[f32; 3]>; 71]` (por `Nodo::id`) y usa `altura`.

- [ ] **Paso 1: Comprobar los datos.** En el exportador del modelo, confirma que `Nodo::reposo` es `bone->rest` y que
  `Cargado::altura` es `mdl.param->height` del juego. Si alguno no lo es, para y anota qué campo es el correcto en la
  sección de la tarea en `CAMBIOS.md` antes de seguir.
- [ ] **Paso 2: Escribir las pruebas que fallan** (`retarget.rs`, `#[cfg(test)]`, con un búfer construido en la prueba):
  - `adapta_traslacion_con_reposos_y_escala`: nodo 3, clave (10, 20, 30), origen (1, 2, 3), destino (4, 5, 6), escala
    0.5 → (13, 14, 33).
  - `no_toca_pistas_de_solo_rotacion`: pista con `flags & 1` → bytes iguales.
  - `no_toca_nodos_sin_reposo`: `origen[id] = None` o `destino[id] = None` → bytes iguales.
  - `adapta_la_raiz`: nodo 0 también se adapta (la víctima se coloca con la raíz adaptada).
- [ ] **Paso 3: Ejecutar las pruebas.** Esperado: FALLAN (función sin definir).
- [ ] **Paso 4: Implementar** `retarget::adaptar`, `anim::adaptar_capa` y `Cargado::reposos`.
- [ ] **Paso 5: Ejecutar las pruebas y compilar el EBOOT.** Esperado: todas pasan y el EBOOT compila.
- [ ] **Paso 6: Anotar en `CAMBIOS.md`.**

### Tarea 2: Víctima sobre el origen común

**Archivos:**
- Modificar: `Logic/src/combate/batalla.rs` (`victima`, `colocar_secuencia:8484`, campo `seq_opp`).
- Modificar: `Logic/src/combate/rival.rs` (`paso:1145`, `mover_raiz:1073`).
- Modificar: `Logic/src/main.rs:1489-1491` (quitar `riv.pos = bat.opp` en la secuencia; pasar la víctima nueva).

**Interfaces:**
- Produce `pub struct batalla::Victima { pub anim: usize, pub f: f32, pub origen: [f32; 3], pub yaw: f32 }`.
- Cambia `Batalla::victima(&self) -> Option<Victima>`: `anim` = `base + 0x1C + nivel` (como hoy), `f = self.f`,
  `origen = seq_base`, `yaw = seq_yaw`. En la etapa 2, `origen` / `yaw` serán los de la colocación del paso.
- Cambia `Rival::paso(&mut self, jugador: [f32; 3], victima: Option<&Victima>)`: en la secuencia pone `accion = Victima`,
  `anim`, `f`, `yaw = victima.yaw` (no `hacia`), v = vy = 0, y guarda `origen`.
- Cambia `Rival::mover_raiz`: en `Victima`, `pos = origen + R(yaw) · raiz` con `raiz` la traslación completa del nodo 0
  en el fotograma actual (la que pasa `main.rs`, ya adaptada), `(x, −y, −z) × 0.1` como `colocar_secuencia`;
  `pos.y = max(pos.y, cuerpo.suelo)`; sin la separación de 0.9 ni el límite de radio.
- `colocar_secuencia` deja de mover `opp` (se borra `seq_opp`) y no aplica `radio_lim` en la secuencia.

- [ ] **Paso 1: Escribir las pruebas que fallan** (sim, en `rival.rs` o `batalla.rs`):
  - `victima_comparte_origen_y_rumbo`: `Victima { origen: (2, 0, 3), yaw: π/2 }` y raíz (10, 0, 0) → `riv.pos ≈
    (2 + R(π/2)·(1, 0, 0))` y `riv.yaw == π/2`.
  - `victima_sin_separacion_minima`: con origen a 0.2 del atacante, la posición no se aparta a 0.9.
  - `victima_respeta_su_suelo`: raíz con y por debajo del suelo → `pos.y == cuerpo.suelo`.
  - `secuencia_no_mueve_opp`: tras varios pasos de `Fase::Secuencia`, `bat.opp` no cambia por la raíz del atacante.
  - `victima_a_30_fps`: con `paso` de 60 Hz y dos pasos por cuadro, `riv.f == bat.f` en cada cuadro.
  - `sale_donde_la_dejo_la_raiz`: al terminar, `riv.pos` es la última colocada; el primer paso normal fuera del radio
    la acerca con el límite de siempre (sin salto mayor que ese límite por paso).
- [ ] **Paso 2: Ejecutar las pruebas.** Esperado: FALLAN.
- [ ] **Paso 3: Implementar** los cambios de las Interfaces y ajustar `main.rs` (cálculo de `victima` antes de
  `riv.paso`; la raíz del rival se lee con `anim::raiz_tabla` de su movimiento ya adaptado).
- [ ] **Paso 4: Ejecutar las pruebas y compilar el EBOOT.** Esperado: todas pasan, incluidas las antiguas.
- [ ] **Paso 5: Anotar en `CAMBIOS.md`.**

### Tarea 3: La víctima reproduce la animación del atacante

**Archivos:**
- Modificar: `Logic/src/main.rs` (apertura de `rmov`, alrededor de las líneas 1540 y 1213; la recarga de 1080 / 1095).

**Interfaces:**
- Consume `anim::adaptar_capa`, `Cargado::reposos`, `Cargado::altura` (Tarea 1) y `Victima` (Tarea 2).
- Regla (`BtlAnim_Play`, `btl_char_status_anim.c:96`): si `riv.accion == RAccion::Victima` y
  `anim::flags_anim(riv.anim) & 0x2000_0000 != 0`, `rmov = anims.abrir_capa(riv.anim, 2)` (archivo del **jugador**) y
  luego `anim::adaptar_capa(&rmov, &reposos_jugador, &reposos_rival, altura_rival / altura_jugador)`. Si no,
  `anims_riv` como hoy.
- `main.rs` guarda junto a `rmov` de qué archivo salió (`rmov_atacante: bool`). Se vuelve a abrir si cambia el id
  **o** el archivo: con el mismo id en los dos archivos no se reutiliza el búfer equivocado.

- [ ] **Paso 1: Implementar** la regla y la marca de archivo.
- [ ] **Paso 2: Compilar el EBOOT.** Esperado: compila sin avisos nuevos.
- [ ] **Paso 3: Probar en PPSSPP** con `probar_ppsspp.ps1`: Goku (Mid) SSJ, L + ↑ + △, contra Goku (Mid) y contra un
  personaje de otra altura. Una foto por paso de la secuencia (5 pasos). Esperado: el rival nunca en pose T, cada paso
  con su pose de víctima y los dos cuerpos encajados (golpes que tocan). OSD `C` no mayor que en un rush de antes.
- [ ] **Paso 4: Decidir el paso 0** (diseño §8.5). Si en la foto del paso 0 la víctima salta al conectar, cambiar a "en
  el paso 0 se queda en su sitio con `yaw = seq_yaw` y solo se aplica la diferencia de raíz"; anotarlo con la foto.
- [ ] **Paso 5: Anotar en `CAMBIOS.md`** con las fotos (en `BT3Assets/capturas/`, que no se comparten).

### Tarea 4: Con «Oponente agresivo» la IA suelta al rival

**Archivos:**
- Modificar: `Logic/src/combate/rival.rs` (`empezar_victima:987`).
- Modificar: `Logic/src/main.rs:1361` (pasar la ranura).

**Interfaces:**
- Cambia `Rival::empezar_victima(&mut self, t: &Tec, dano: i32, ranura: usize)`: además del daño pone
  `RAccion::Victima` con la animación `0x105 + (ranura − 2) × 0x22 + 0x1C`, `f = 0`, sube `anim_n` (con `poner`). Así
  `Cpu::vigilar` (`cpu.rs:172`), que corre después de los eventos en el mismo paso, ve el cambio y suelta el control.

- [ ] **Paso 1: Escribir las pruebas que fallan** (sim, `pruebas_cpu`):
  - `la_ia_suelta_al_rival_en_la_secuencia`: con `cpu.controla = true`, `riv.empezar_victima(..)` y `cpu.vigilar(&mut riv)`
    → `cpu.controla == false` y `riv.accion == RAccion::Victima`.
  - `la_ia_recupera_al_acabar_la_secuencia`: tras la secuencia y vuelta a neutral, `cpu.recuperar` → `controla == true`.
  - `rival_muerto_en_la_secuencia_no_vuelve_a_la_ia`: daño mayor que la vida → al acabar, `controla == false` y el rival
    fuera de `Victima`.
- [ ] **Paso 2: Ejecutar las pruebas.** Esperado: FALLAN.
- [ ] **Paso 3: Implementar.**
- [ ] **Paso 4: Ejecutar las pruebas y compilar el EBOOT.** Esperado: todas pasan.
- [ ] **Paso 5: Probar en PPSSPP** con «Oponente agresivo»: Goku (Mid) SSJ, L + ↑ + △, a 60 y a 30 FPS. Esperado: las
  mismas fotos que en la Tarea 3 y, al acabar, la IA vuelve a mover al rival.
- [ ] **Paso 6: Anotar en `CAMBIOS.md`** y actualizar §6 de `Docs/habilidades/LANZAMIENTO_HABILIDADES.md` (víctima con la
  animación del atacante adaptada, origen común, IA). Repetir la foto de la Tarea 3 con el rush de otro personaje del
  plantel exportado.

---

## Etapa 2

### Tarea 5: Investigar `place[]`, el punto del escenario y las coordenadas

**Archivos:**
- Modificar: `Docs/port/SECUENCIA_RUSH_DISENO.md` (sección nueva "Hallazgos de la etapa 2").
- Crear: `Scripts/extraccion/ver_lugar.py` (solo lectura del AFS; volcado).

- [ ] **Paso 1:** Localizar en `Source/repo` quién escribe `BtlTechBChr::place[3]` (+0x15E8): archivo del AFS, entrada y
  desplazamiento ("tablas dentro de los tres archivos del objeto"). Anotar función y línea.
- [ ] **Paso 2:** Localizar cómo llega StgDataA +0x3C (`places`, `StgPlace { pos, target }`) del archivo de escenario
  (id 0x171 + n) y el orden de `Battle_GetStage()` (0..35) frente al id de escenario del port (`escenarios.bin`).
- [ ] **Paso 3:** `ver_lugar.py <AFS> <pers>`: volcar `place[ranura][escenario × 5 + paso]` de `c0` y `c1` (3 ranuras,
  escenarios 0..35) y el primer `StgPlace` de 3 escenarios.
- [ ] **Paso 4:** Comprobar las coordenadas: un punto conocido del mapa del port (`Docs/escenarios/MAPA.md`) debe ser el
  del juego × 0.1 con (x, −y, −z), sin recentrar.
- [ ] **Paso 5:** Escribir los hallazgos. **Puerta:** si todos los desplazamientos de los pasos 1..4 valen 0 en `c0` y
  `c1`, o si las coordenadas necesitan una conversión dentro del código del mapa, parar y avisar al usuario antes de la
  Tarea 6 (en el segundo caso, con una nota para el equipo de escenario).

### Tarea 6: Exportador nuevo de lugares

**Archivos:**
- Crear: `Scripts/extraccion/export_psp_lugar.py`.
- Modificar: `Scripts/extractor_windows/BT3Extractor.cs` (función **nueva** `ExportarLugar`; las demás no cambian).
- Modificar: `Scripts/exportar_psp/exportar_todo.sh` (llamarlo).
- Modificar: `huellas.txt` (solo líneas nuevas).

**Interfaces (formato, little endian):**
- `c<pers>_lugar.bin`: `"LUGR"`, u32 versión = 1, u32 ranuras = 3, u32 escenarios = 36; después
  `3 × 36 × 5 × { f32 x, f32 y, f32 z, f32 rumbo_grados }` tal cual del juego (ranura sin tabla = ceros y bit en una
  máscara u32 tras la cabecera: bit r−2 = hay tabla).
- `escenarios_lugar.bin`: `"ESLG"`, u32 versión = 1, u32 n = 36; después `n × { f32 pos[3], f32 target[3] }` del primer
  `StgPlace`, en coordenadas del juego.

- [ ] **Paso 1:** Escribir `export_psp_lugar.py` (WSL) a partir de lo hallado en la Tarea 5.
- [ ] **Paso 2:** Escribir `ExportarLugar` en C# con la misma salida byte a byte.
- [ ] **Paso 3:** Compilar el extractor (`Scripts\extractor_windows\compilar.bat`), generar con los dos y comparar el
  SHA-256 de `c0_lugar.bin`, `c1_lugar.bin` y `escenarios_lugar.bin`. Esperado: iguales.
- [ ] **Paso 4:** Regenerar huellas con el disco de referencia. Esperado: solo líneas nuevas; ninguna existente cambia.
- [ ] **Paso 5:** Anotar en `CAMBIOS.md`.

### Tarea 7: Colocación de cada paso en el port

**Archivos:**
- Crear: `Logic/src/combate/lugar.rs` (puro; en el sim con `#[path]`).
- Modificar: `Logic/src/combate/batalla.rs` (`empezar_secuencia`, `colocar_secuencia`, `base_camara_rush`).
- Modificar: `Logic/src/main.rs` (cargar los dos archivos con el personaje / escenario; suelo del punto con la función
  pública de suelo de `combate/colision.rs`, sin editarla).

**Interfaces:**
- Produce `pub fn lugar::colocacion(punto: [f32; 3], target: [f32; 3], suelo_y: f32, rec: [f32; 4]) -> ([f32; 3], f32)`:
  posición del port = `(punto.x, suelo, punto.z)` del juego pasado al port (× 0.1, (x, −y, −z)) más `rec.xyz` pasado
  igual; rumbo = `Stg_CalcYaw(punto → target)` + `rec[3]` en radianes, envuelto (`BtlChar_PlaceRelative`,
  `btl_char_ctl_d.c`; `BtlStage_GetPlace`, `stg_a_b.c:849`). Comprueba el signo del rumbo con `Stg_CalcYaw`.
- `Batalla` en cada paso nuevo con `nivel != 0` o `thr.unk50` (flag 0x800 de la técnica): `seq_base` / `seq_yaw` =
  `colocacion(..)` y `cam.saltar()` (flag 0xCD). Sin los archivos, la etapa 1 sin cambios.

- [ ] **Paso 1: Escribir las pruebas que fallan** (`lugar.rs`):
  - `colocacion_suma_desplazamiento_y_rumbo`: punto (100, −700, 200), target (100, −700, 300), suelo 0, rec (10, 0, 0, 90)
    → posición y rumbo esperados a mano con la conversión del port.
  - `sin_tabla_sigue_la_etapa_1`: sin datos → `seq_base` = posición al conectar.
  - `paso_0_sin_unk50_no_coloca`: nivel 0 y sin flag 0x800 → no cambia `seq_base`.
- [ ] **Paso 2: Ejecutar las pruebas.** Esperado: FALLAN.
- [ ] **Paso 3: Implementar.**
- [ ] **Paso 4: Ejecutar las pruebas y compilar el EBOOT.** Esperado: todas pasan.
- [ ] **Paso 5: Probar en PPSSPP** Goku (Mid) SSJ, L + ↑ + △, en dos escenarios, con y sin IA, a 60 y a 30 FPS. Esperado:
  la escena sale en el mismo sitio del escenario en cada intento y la cámara encuadra a los dos en los 5 pasos.
- [ ] **Paso 6: Anotar en `CAMBIOS.md`** y actualizar §6 de `LANZAMIENTO_HABILIDADES.md`.
