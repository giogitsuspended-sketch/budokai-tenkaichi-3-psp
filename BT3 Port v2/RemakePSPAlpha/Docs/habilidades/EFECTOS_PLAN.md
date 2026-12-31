# Efectos de las habilidades: plan de implementación

> **Para quien lo ejecute:** usar superpowers:executing-plans (o subagent-driven-development) tarea por tarea. Los
> pasos llevan casillas (`- [ ]`). El progreso se apunta en `RemakePSPAlpha/.superpowers/efectos/progress.md`.

**Objetivo:** que ki blasts, técnicas, Ultimates y skills de los 6 personajes del port se dibujen con los efectos del
juego original, en su sitio y con sus tiempos, y que la línea de tiempo de efectos gobierne 0xA7 / 0xA8 / radio.

**Arquitectura:** el exportador saca los paquetes de efectos del juego (bytes tal cual + texturas BT3T). El port
traduce del C descompilado la biblioteca de emisores, los tipos de parte, la línea de tiempo y las clases de técnica
en `Logic/src/efectos/`, con la simulación (30 Hz, compilable en el simulador del PC) separada del dibujo (GE).

**Tecnología:** Rust (rust-psp; `cargo` en WSL), Python 3 en WSL (solo desde archivos), C# (.NET 4, `compilar.bat`).

**Diseño:** `Docs/habilidades/EFECTOS_DISENO.md` (leerlo antes; este plan argumenta desde él).

## Restricciones globales

- Python solo en WSL y desde archivos de script (nunca `python -c` desde PowerShell); `cargo` también en WSL
  (`wsl.exe -e bash -lc ...`).
- Nada del juego sale de `BT3Assets`. Usar el AFS original `Source/respaldos/PZS3US1.AFS.original`.
- CPU del cuadro ≤ 1000 µs de más en la PSP real (`REGLAS_DEL_PROYECTO.md` §7); el GE ya va a ~17,7 ms en el Yermo.
  Si una técnica no cabe: parar y preguntar al usuario con las medidas, sin recortar emisores.
- Estructuras grandes en `static`, nunca locales de `psp_main_inner` (pila de 256 KB).
- Nunca dividir por cero (la PSP real cuelga aunque PPSSPP no): guardar todo divisor que venga de datos.
- Todo búfer que la CPU escriba cada cuadro y lea el GE va duplicado por `crate::par()`; `esperar_ge()` antes de
  recargar memoria que lea el GE.
- Los efectos usan su propio generador (`ptcl::Azar`), nunca el de la lógica.
- Cada valor traducido lleva en un comentario su función de origen (`eft_x.c`, nombre), como `aura.rs` / `ptcl.rs`.
- No hay git: cada tarea termina con su línea en `Docs/port/CAMBIOS.md`, sección `RemakePSPAlpha_26 (…; área:
  efectos de habilidades) — en curso`, base el `_25`.
- `BT3Extractor.cs` y `huellas.txt` se tocan solo después de la foto de la PSP del punto de control. Al portar
  Python → C#: `Math.Min` / `Math.Max` de .NET devuelven el segundo valor en empates (0 / −0), `min()` de Python el
  primero; comparar a mano.
- Archivos de Rust con CRLF como el resto (`batalla.rs` lo es); no editar con `sed` sin conservarlo.
- En cada punto de control: **parar y esperar las fotos del usuario** antes de seguir.

## Foco de revisión

1. Reserva llena (500 partículas, cintas, sprites…): el juego descarta en silencio; el port no debe caerse ni
   escribir fuera. Prueba `reserva_llena_no_rompe` (tarea 2).
2. Transformación o cambio de personaje con efectos vivos: hay que matar los efectos y esperar al GE antes de recargar
   los paquetes. Prueba `cambio_de_personaje_mata_efectos` (tarea 9).
3. Falta el archivo de una ranura (assets viejos o el simulador sin assets): la técnica funciona como hoy, sin
   efectos. Prueba `sin_paquete_como_antes` (tarea 9).
4. Pausa y hit-stop: los efectos se congelan y no avanzan sus temporizadores. Prueba `efectos_parados_en_hitstop`
   (tarea 8).
5. Datos con divisores 0 (intervalo de `EftQuad`, tiempo de escala 0): el original se atasca; el port no. Pruebas
   `intervalo_cero` (tarea 14) y `escala_tiempo_cero` (tarea 2).

---

## Punto de control 1: Kamehameha de Goku Mid (c1 r2)

### Tarea 1: exportador de los paquetes de efectos

**Archivos:**
- Crear: `Scripts/extraccion/export_psp_efectos.py`, `Scripts/extraccion/test_export_psp_efectos.py`
- Modificar: el `.sh` de `Scripts/exportar_psp/` que llama a `export_psp_carga.py` (añadir la llamada al lado)

**Interfaces:**
- Produce: `assets/c<pers>_r<n>.bin` (n = 0..4), `assets/c<pers>_kb.bin`, `assets/comun_eft.bin`, todos "BT3C"
  versión 1 como `export_psp_carga.py` (reutilizar su escritor y `export_psp_interfaz.paquete`).
  - `c<pers>_r<n>.bin`: entradas del miembro n del archivo `0x599 + pers × 10`, misma numeración; no se escribe si
    la cabecera (entrada 4) no tiene grupos (c2 r0 / r3, c14 r0, c15 r3).
  - `c<pers>_kb.bin`: un BT3C de 2 entradas de primer nivel (1 = r5[3], 2 = r5[4]), cada una un BT3C anidado con la
    numeración de su paquete.
  - `comun_eft.bin`: entradas del archivo común 3 con su numeración; solo con datos las de los 14 conjuntos de
    `EftImpactMgr_Init` (0xC, 0x20, 0x25, 0x4C, 0x66, 0x73, 0x88, 0x91, 0xA4, 0xB9, 0xF2, 0x11A, 0x137, 0x158) y sus
    recursos y definiciones (recorrido de `EftEmit_LoadSet` con `common = 1`); las demás vacías.
  - Función `recorrer(paq, cabecera) -> (recursos: set, definiciones: list)` = el recorrido de `EftEmit_LoadSet`.

- [ ] **Paso 1: pruebas que fallan** en `test_export_psp_efectos.py`:
  - `test_formato`: "BT3C", versión 1, tabla de 16 bytes por entrada, datos alineados a 16.
  - `test_recorrido_como_loadset`: para c1 r2, `recorrer(.., 4)` da los grupos `[(0,1,0),(2,1,1),(5,17,5),(14,2,1),
    (16,4,1),(17,1,1),(18,2,1)]` y la última entrada recorrida = 65 (las entradas del paquete).
  - `test_sin_efecto_no_escribe`: c2 r0 y r3 no producen archivo.
  - `test_texturas_bt3t`: toda entrada que es recurso tiene tipo 1 y se relee con `bt3tex`; las demás, tipo 0 e
    iguales byte a byte al juego.
  - `test_comun_14_conjuntos`: los 14 índices tienen cabecera con `nGroups` > 0.
  - `test_tamanos`: imprime el mayor `c<pers>_r*` + `kb` de los 6 personajes (para dimensionar el búfer del port).
- [ ] **Paso 2:** `wsl.exe -e bash -lc "cd .../Scripts/extraccion && python3 -m pytest test_export_psp_efectos.py -q"`
  → FALLA (no existe el módulo).
- [ ] **Paso 3:** implementar `export_psp_efectos.py` (uso: `<AFS original> <pers> <carpeta assets>` y
  `--comun <AFS> <carpeta>`).
- [ ] **Paso 4:** pytest → PASA; exportar los 6 personajes y el común a `BT3Assets/psp/assets/`.
- [ ] **Paso 5:** línea en `CAMBIOS.md` (tamaños medidos).

### Tarea 2: biblioteca de emisores en `efectos/emisor.rs`

**Archivos:**
- Crear: `Logic/src/efectos/emisor.rs`, `Logic/src/efectos/mod.rs` (incluido desde `main.rs` con `#[path]` como el
  resto)
- Modificar: `Logic/src/graficos/carga.rs` (usa la biblioteca), `Logic/src/graficos/ptcl.rs` (dibujo a
  `Logic/src/efectos/dibujo/ptcl.rs`; la simulación se queda, sin `psp::sys`), `Scripts/simulador_batalla/sim/src/main.rs`
  (incluye `emisor.rs` y `ptcl.rs`)

**Interfaces:**
- Produce:
  - `pub struct Archivo` (movido de `carga.rs`) + `pub unsafe fn cargar_archivo(ruta: &[u8], buf: &'static mut [u8])
    -> Option<Archivo>` y `pub fn Archivo::anidado(&self, i: usize) -> Option<Archivo>` (para `kb`).
  - `pub struct Conjunto` + `pub fn Conjunto::leer(arch: Archivo, cabecera: usize) -> Option<Conjunto>` (1 en la carga
    y los ki blasts, 4 en las técnicas), `pub fn end_frames(&self) -> f32`.
  - `pub struct Partes { pub ptcl: ptcl::Modulo, … }`: las reservas comunes de todos los tipos de parte (una sola, en
    `static`, como las reservas del juego compartidas por los dos luchadores); cada tarea de tipo de parte añade su
    campo.
  - `pub struct Ctx<'a> { pub nodo: &'a dyn Fn(i32) -> Option<V3>, pub nodo_rival: &'a dyn Fn(i32) -> Option<V3>,
    pub escala: f32, pub dir: V3 }`.
  - `pub struct Instancia` (EftSetState + huecos de nodos + máscara) con `pub fn iniciar(&mut self, c: &Conjunto)`
    (EftEmit_InitState), `pub fn fijar_nodo(&mut self, hueco: usize, nodo: i32)` (EftEmit_SetNode),
    `pub fn refrescar_nodos(&mut self, ctx: &Ctx)`, `pub fn congelar_nodos(&mut self)` (evento 0x400),
    `pub fn crear_partes(&mut self, c: &Conjunto, p: &mut Partes, ctx: &Ctx, ending: bool, kill: bool)` (GetFlags +
    Spawn por tipo; despacha a cada tipo de parte), `pub fn anchura_estela(&mut self, c: &Conjunto) -> f32`
    (`EftEmit_UpdateTrailWidth`, eft_i.c).
- Coordenadas del juego (y abajo), pasos de 1/30 s, como hoy en `ptcl.rs`.

- [ ] **Paso 1: prueba de referencia antes de tocar nada:** prueba del simulador `carga_igual_que_antes` que carga
  `assets/c1_carga.bin` (si existe; si no, sale), hace 300 pasos de `Carga::paso(true, nodo fijo, 19.35)` con
  `Azar(1)` y compara un resumen (suma de posiciones y tamaños de las partículas vivas en los pasos 50/150/300) con
  los valores escritos en la prueba, obtenidos con el código actual. Necesita incluir `carga.rs` / `ptcl.rs` en el
  simulador: hacer primero la separación del dibujo de `ptcl.rs` (sin cambiar la simulación) y apuntar los valores.
- [ ] **Paso 2:** `cargo test -p sim --release carga_igual_que_antes` (WSL) → PASA con el código actual.
- [ ] **Paso 3: pruebas que fallan:** `conjunto_tecnica_c1_r2` (lee `c1_r2.bin` con cabecera 4: 39 emisores, grupos de
  la tarea 1), `reserva_llena_no_rompe` (1 000 `crear` seguidos sobre `Partes`: ninguna caída, la reserva no pasa de
  su máximo), `escala_tiempo_cero` (un emisor con `SCALE_TIME` 0 y `SCALE_STEP` 0 no da NaN ni infinito).
- [ ] **Paso 4:** mover a `emisor.rs` lo genérico de `carga.rs` (`Archivo`, `Grupo`, `Conjunto`, `p::*`, `Estado`,
  `flags_de`, `spawn`, `spawn5`); `Carga` queda como la tarea `EftCharge` encima de `Instancia`.
- [ ] **Paso 5:** `cargo test -p sim --release` → todas PASAN (incluida `carga_igual_que_antes`, mismos números);
  el EBOOT compila (`Logic/build.sh` en WSL).
- [ ] **Paso 6:** línea en `CAMBIOS.md`.

### Tarea 3: línea de tiempo de las técnicas

**Archivos:**
- Crear: `Logic/src/efectos/linea_tiempo.rs`
- Modificar: `Logic/src/animacion/anim.rs` (atributos cruzados), simulador (incluye el archivo)

**Interfaces:**
- Consume: nada de las tareas anteriores.
- Produce:
  - `anim::atributos(mov: &Movimiento, f0: f32, f1: f32) -> u32`: OR de los atributos de los eventos con fotograma en
    (f0, f1] (como el bucle de eventos actual).
  - `pub struct LineaTiempo` (`EftTechEvt` de un luchador + temporizadores de `EftShot_Start`, eft_k.c / eft_h.c):
    `pub fn empezar(&mut self, id_tecnica: i16, ranura: u8, vida_seg: f32, seis_fotogramas: Option<[u8; 6]>)`;
    `pub fn paso(&mut self, atributos: u32, abortado: bool) -> u32` (eventos del paso: 2 START, 4 FIRE, 8 END,
    0x10..0x200, 0x400 abortado); `pub fn a7(&self) -> bool`; `pub fn parar(&mut self)`, `reanudar`, `expirar`
    (STOP / RESTART / EXPIRE de los módulos).
  - Se avanza en la actualización (una vez por paso de 30 Hz), no en el dibujo (diferencia con el original anotada).
- Adelantos de `EftShot_Start`: 0.85 s; 0.8 s y los valores por id de la Ultimate se leen del desensamblado citado
  en `effects_stage.md` (eft_h, "read from disassembly") y se escriben como tabla con la dirección de origen.

- [ ] **Paso 1: pruebas que fallan** (en el simulador, sin assets): `a7_tras_adelanto` (START en el paso 10 →
  `a7()` falso hasta el paso 10 + 0.85 × 30 redondeado como el C, verdadero después), `fin_tras_vida` (FIRE en el
  paso 20 con vida 3 s → END en cada paso desde 20 + 3 × 30 − 1), `abortar` (`abortado` → evento 0x400 y nada más),
  `eventos_se_borran` (un paso sin atributos → 0 salvo END sostenido), `fotogramas_de_definicion` (con
  `seis_fotogramas` los eventos salen de esos pasos y no de los atributos), `atributos_cruzados` (anim sintética:
  evento 0x400 en f15 → `atributos(m, 14.0, 15.0)` = 0x400, `(15.0, 16.0)` = 0).
- [ ] **Paso 2:** `cargo test -p sim --release linea_tiempo` → FALLA.
- [ ] **Paso 3:** implementar.
- [ ] **Paso 4:** → PASA. **Paso 5:** `CAMBIOS.md`.

### Tareas 4–7: tipos de parte del Kamehameha

Una tarea por tipo, misma forma. **Archivos** de cada una: crear `Logic/src/efectos/partes/<tipo>.rs` (simulación) y
`Logic/src/efectos/dibujo/<tipo>.rs` (GE); modificar `emisor.rs` (campo en `Partes`, rama en `crear_partes`).
**Interfaces:** cada una produce `pub struct <Modulo>` con `const fn nuevo()`, `vaciar()`, `crear(&Arg<tipo>) ->
Option<usize>`, `vivo`, `poner_pos`, `poner_tamano`, `poner_dir`, `parar`, `matar`, `paso()` (1/30 s) y, en dibujo,
`unsafe fn dibujar(&self, hojas: &dyn Fn(usize) -> Option<Paquete>, ojo: V3, st: &mut Stats)`, con los mismos nombres
que `ptcl::Modulo`. Cada `EftEmit_SpawnTypeN` (eft_h.c / eft_i.c) se traduce en `emisor.rs`.

Pasos de cada una:
- [ ] **Paso 1: pruebas que fallan** (simulador, datos de `c1_r2.bin`; salir si no está):
  - `<tipo>_nace_en_su_nodo`: tras el START, la primera pieza está en el nodo del hueco + `OFFSET` × dir;
  - `<tipo>_dura_lo_del_juego`: con su definición, la pieza muere en el paso que dicta el C (calcularlo a mano del
    bloque de la definición y escribir el número en la prueba con el cálculo en comentario);
  - la propia de cada tipo (abajo).
- [ ] **Paso 2:** → FALLA. **Paso 3:** traducir el módulo. **Paso 4:** → PASA; EBOOT compila.
- [ ] **Paso 5:** `CAMBIOS.md` (con las aproximaciones de mezcla del GS que haya).

- **Tarea 4, tipo 17 cinta** (`EftRibbon`, eft_ab_c.c + eft_ac.c, 40 tareas): `cinta_sigue_la_cabeza` (con la cabeza
  moviéndose en línea recta, los puntos de la cinta quedan en esa recta y el primero es la cabeza).
- **Tarea 5, tipo 16 sprites de cara a la cámara** (`EftLine` / `EftBill`, eft_y.c + eft_z.c):
  `billboard_mira_al_ojo` (los cuatro vértices dibujados equidistan del centro y su normal apunta al ojo).
- **Tarea 6, tipo 14 sprites animados** (`EftAnimPart` eft_aa.c + `EftSprAnim` / "V000" eft_ae.c):
  `v000_fotograma_en_su_paso` (el fotograma mostrado en los pasos 0, n, 2n coincide con las claves del paquete V000
  de la definición).
- **Tarea 7, tipos 2 rayos y 18 cadena** (`EftRays` eft_o.c; `EftChain` eft_s.c + eft_t.c, reserva de 500 nodos):
  `rayos_parpadean_en_su_periodo`, `cadena_une_sus_extremos`.

### Tarea 8: clase 0 (`EftBlast`) y ranuras de técnica

**Archivos:**
- Crear: `Logic/src/efectos/tecnicas.rs`
- Modificar: `Logic/src/efectos/mod.rs`, simulador

**Interfaces:**
- Consume: `Conjunto`, `Instancia`, `Partes`, `Ctx` (tarea 2), `LineaTiempo` (tarea 3).
- Produce:
  - `pub struct DefRanura` (`EftShotParam`, eft_h.h; de `c<pers>_param.bin` +0x600 y del modelo: id, clase, disparos,
    vida, velocidad, giro, radio) y `pub struct Ranuras` (`EftShotChar`: 5 ranuras con su `Conjunto` y su
    `LineaTiempo`) con `pub fn empezar(&mut self, ranura: u8, def: &DefRanura)`;
  - `pub fn paso(&mut self, atributos: u32, abortado: bool, parado: bool, ctx: &Ctx, p: &mut Partes)` (`parado` =
    pausa o hit-stop: no avanza nada);
  - `pub fn registros(&self) -> impl Iterator<Item = Registro>` con `pub struct Registro { pub ranura: u8, pub cabeza:
    V3, pub cola: V3, pub boca: V3, pub radio: f32, pub rayo: bool }` (un registro de golpe por paso);
  - `pub fn resultado(&mut self, ranura: u8, r: Resultado)` con `pub enum Resultado { Golpe(V3), Escenario(V3),
    Parar }` (vuelta de la pasada de golpes);
  - `pub fn a7(&self) -> bool`, `pub fn a8(&mut self) -> bool` (se consume al leerlo).
- Clases −1 (nada) y 0 en esta tarea; las demás en sus tareas.

- [ ] **Paso 1: pruebas que fallan** (simulador; datos de `c1_r2.bin` y `c1_param.bin`):
  - `cabeza_nace_en_la_boca`: con FIRE, la cabeza está en el nodo de la boca (nodo sintético de `Ctx`);
  - `avanza_shotspeed`: cada paso la cabeza avanza `shotSpeed` (400 × 10 km/h → unidades por paso como hoy en
    `batalla.rs`) en la dirección de apuntado;
  - `radio_por_anchura_de_estela`: `radio == radio_del_objeto × anchura_estela()` en cada paso;
  - `a8_al_terminar`: tras END y los cuadros de final del conjunto, `a8()` verdadero una vez;
  - `abortar_empieza_el_final`; `efectos_parados_en_hitstop`: con `parado`, ni la cabeza ni los temporizadores
    cambian.
- [ ] **Paso 2:** → FALLA. **Paso 3:** implementar (eft_g.c / eft_h.c ranuras, eft_j.c clase 0, `EftAim_Home`
  eft_a.c). **Paso 4:** → PASA. **Paso 5:** `CAMBIOS.md`.

### Tarea 9: unión con el combate

**Archivos:**
- Modificar: `Logic/src/combate/batalla.rs` (acción `Tecnica`, `disparar`, `mover_proyectiles`), `Logic/src/main.rs`
  (carga de los `c<pers>_r<n>.bin` en un búfer `static` del tamaño medido en la tarea 1; paso a 30 Hz; dibujo
  después de los luchadores; OSD `Ef`), simulador.

**Interfaces:**
- Consume: `Ranuras`, `Registro`, `Resultado` (tarea 8); `anim::atributos` (tarea 3).
- Produce: en `Batalla`, `pub efectos: Option<&'static mut Ranuras>`… (o un campo equivalente; con `None` todo va
  como hoy). La carga en bucle 0x106 termina con `a7()`; el bucle de disparo con `a8()`; los proyectiles de técnica
  se construyen desde los `Registro` (cabeza, cola, radio) y la pasada de golpes / escenario actual devuelve
  `Resultado`.

- [ ] **Paso 1: pruebas que fallan:** `kamehameha_carga_hasta_a7` (con `c1_r2.bin`: la animación +2 empieza en el
  paso en que `a7()` se hace verdadero, no tras una vuelta de +1), `kamehameha_golpe_con_radio_del_efecto` (el
  muñeco a una distancia que solo alcanza el radio con la anchura de estela recibe el golpe), `sin_paquete_como_antes`
  (sin `c1_r2.bin`: las 5 salidas del simulador sin mapa idénticas a las de antes), `cambio_de_personaje_mata_efectos`
  (transformación con un rayo vivo: después, `Partes` vacía y ninguna ranura activa).
- [ ] **Paso 2:** → FALLA. **Paso 3:** implementar. **Paso 4:** → PASA; las pruebas previas siguen pasando.
- [ ] **Paso 5:** EBOOT, PPSSPP (`Logic/herramientas/probar_ppsspp.ps1`, capturas `efe_kame_*` a `BT3Assets/capturas/`):
  esfera en las manos, rayo, final, sin caídas; anotar `Ef`, CPU, GE, RAM y FPS.
- [ ] **Paso 6:** `CAMBIOS.md`. **PUNTO DE CONTROL 1: parar y pedir al usuario fotos en la PSP real** (Kamehameha de
  Goku Mid: carga, disparo, golpe, final; OSD visible). Si pasa del presupuesto, preguntar con las medidas.

### Tarea 10: extractor en C# (tras la foto 1)

**Archivos:** modificar `Scripts/extractor_windows/BT3Extractor.cs` (`ExportarEfectos`), `huellas.txt`.
- [ ] **Paso 1:** traducir `export_psp_efectos.py` (todas las salidas, los 6 personajes y `comun_eft.bin`).
- [ ] **Paso 2:** `compilar.bat`; ejecutar con el AFS original; comparar SHA-256 con la salida de Python → iguales.
- [ ] **Paso 3:** regenerar `huellas.txt`; el extractor da 0 distintos y 0 sin huella. **Paso 4:** `CAMBIOS.md`.

## Punto de control 2: ki blasts e impactos

### Tarea 11: ki blasts (`EftKiBlast`, eft_r.c)
**Archivos:** crear `Logic/src/efectos/kiblast.rs`; modificar `batalla.rs` (el disparo del evento 4 crea el ki blast
de efectos; `Proyectil` de ki blast desde su registro), `main.rs` (carga `c<pers>_kb.bin`).
**Interfaces:** `pub struct KiBlasts` (listas de 20 de la clase 1 y 10 de las demás, `Conjunto` de `kb` 1 o 2) con
`pub fn disparar(&mut self, bloque: &Lanzamiento)` (`Lanzamiento` = el bloque de 0x50 bytes: dirección, nodo, tipo,
nivel, vida, velocidad, giro, radio), `paso`, `registros`, `resultado` como en la tarea 8.
- [ ] Pruebas: `kiblast_sale_del_nodo_del_evento` (cola en el nodo 0x11, cabeza en el del evento),
  `kiblast_persigue_solo_si_fijado`, `kiblast_parado_en_hitstop`, `veinte_como_maximo` (el 21.º se descarta).
- [ ] FALLA → implementar (solo la clase de blast normal y las que tengan los 6 personajes; mirar el tipo de su
  registro 0x13 y, si alguno usa bomba / objeto / disco, añadir su módulo aquí) → PASA → `CAMBIOS.md`.

### Tarea 12: impactos (`EftImpact`, eft_v_b.c)
**Archivos:** crear `Logic/src/efectos/impacto.rs`; modificar `main.rs` (carga `comun_eft.bin` al entrar en batalla),
`tecnicas.rs` / `kiblast.rs` (al recibir `Resultado::Golpe` / `Escenario`, impacto).
**Interfaces:** `pub struct Impactos` (30 tareas, 6 conjuntos de golpe y 8 de explosión) con `pub fn lanzar(&mut self,
tipo: u8, pos: V3, dir: V3)` y `paso`.
- [ ] Pruebas: `impacto_en_el_punto` (el conjunto nace en `pos`), `impacto_no_toca_el_combate` (vida del muñeco
  igual con y sin impactos), `treinta_como_maximo`.
- [ ] FALLA → implementar → PASA → PPSSPP (`efe_kb_*`) → `CAMBIOS.md` → **PUNTO DE CONTROL 2: fotos** → C# y
  `huellas.txt` si el exportador cambió.

## Punto de control 3: el resto de la clase 0

### Tareas 13–15: tipos de parte 9, 10 y 15
Misma forma que las tareas 4–7.
- **13, tipo 9 cuadros** (`EftQuad`, eft_x_c.c + eft_y.c; c1 r1 / r4, c2 r1 / r2, …): `cuadro_en_su_nodo`,
  `intervalo_cero` (una definición con intervalo 0 no cuelga: el original hace `age % 0`; el port no emite).
- **14, tipo 10 anillos** (`EftPart10`, eft_w.c + eft_x.c; c1 r4, c14 / c16 r3): `anillo_crece_como_su_pista`.
- **15, tipo 15 cadena de sprites** (`EftLink`, eft_v_c.c + eft_w.c; c14 / c15 r2): `eslabones_siguen_los_nodos`.

### Tarea 16: todas las ranuras de clase 0
**Archivos:** modificar `tecnicas.rs` (adelantos 0.8 s y por id, tamaño por `+0xE44` / `+0xE5C` / `+0xE60`, Ultimate
con la pose 0x16B), `batalla.rs` (skills r0 / r1 de clase 0: su acción ya existe; enganchar la línea de tiempo).
- [ ] Prueba por ranura de clase 0 de la tabla del diseño: `<pers>_r<n>_secuencia` (con su `.bin`: START → A7 → FIRE
  → END → A8 en orden, sin caídas, registros con radio > 0 entre FIRE y END salvo en skills sin disparo).
- [ ] FALLA → implementar → PASA → PPSSPP (`efe_c<pers>_r<n>`) → `CAMBIOS.md` → **PUNTO DE CONTROL 3: fotos**.

## Punto de control 4: objetos de blast y ráfagas

### Tarea 17: clase 2 (`EftShotTech`, eft_j.c / eft_k.c) y objetos de blast (`EftBlastObj`, eft_o_b.c, 60)
Ranuras r3 de c0, c1, c2, c15. **Interfaces:** `tecnicas.rs` rama de clase 2; `pub struct ObjetosBlast` en
`efectos/objetos_blast.rs` con las entradas de la sección "Blast objects" del diseño (parar, objetivo, dirección,
congelar, sin golpe, retraso). Pruebas: `hasta_14_objetos`, `objeto_retrasado_un_paso`, `objeto_golpeado_se_queda`,
`a8_al_acabar_todos`.

### Tarea 18: clase 1 (`EftVolley`, eft_h.c) y su puntería (`EftVolleyAim`, eft_det_a.c)
Ranuras r3 de c14 y c16. Usa el generador de escena del port para el reparto (como el juego, en orden de creación).
Pruebas: `hasta_30_disparos`, `reparto_por_patron` (cono / abanico con semilla fija: direcciones escritas en la
prueba), `a8_tras_el_ultimo`.
- [ ] Ambas: FALLA → implementar → PASA → PPSSPP → `CAMBIOS.md` → **PUNTO DE CONTROL 4: fotos**.

## Punto de control 5: Ultimates de golpes (clase 9)

### Tarea 19: `EftRushShot` (eft_k.c + eft_l.c) con modelos de efecto (`EftObj`, eft_ad_b.c)
c0 r4 (0x2D2) y c16 r4 (0x2B0). **Archivos:** `efectos/rush.rs`; exportador: modelos de la entrada 1 del paquete con
`export_psp_model.py` (si la sonda lo confirma) y su C# tras la foto. Ids de modelo limitados a 10 con comprobación
(el original no comprueba el fallo de crear). Pruebas: `rush_persigue_hasta_conectar`, `tras_conectar_sigue_eventos_del_rival`,
`sin_id_libre_no_rompe`.
- [ ] FALLA → implementar → PASA → PPSSPP → `CAMBIOS.md` → **PUNTO DE CONTROL 5: fotos** → C# y huellas.

## Punto de control 6: aura de carga completa

### Tarea 20: `carga.rs` con todos sus tipos y la ráfaga
Con los tipos 9, 14, 16, 18 ya portados, `Carga` los crea (hoy solo el 5) y el port pide la petición 8 a ki lleno
(fase 1, nodo 1 y `ScrWarp_Spawn` si cabe; si no, preguntar). Pruebas: `carga_crea_todos_sus_tipos`,
`rafaga_a_ki_lleno`; `carga_igual_que_antes` se actualiza solo en la parte del tipo 5 si no cambia (debe seguir
igual).
- [ ] FALLA → implementar → PASA → PPSSPP → `CAMBIOS.md` → **PUNTO DE CONTROL 6: fotos**.

### Tarea 21: documentación y revisión final
- Crear `Docs/habilidades/EFECTOS.md` (cómo exportar otro personaje, formatos, módulos, diferencias con el original,
  pendientes); actualizar `KI_REPRESENTACION_VISUAL.md` §7 y `LANZAMIENTO_HABILIDADES.md` §6.
- Revisión final por un revisor nuevo sobre todo lo cambiado; corregir con pruebas; resultados en `CAMBIOS.md`.
