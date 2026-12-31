# Bajar el tiempo del GE: plan de la fase 1 (medir)

> **Para agentes:** SUB-SKILL OBLIGATORIA: superpowers:executing-plans (en esta sesión) o
> superpowers:subagent-driven-development. Los pasos usan casillas (`- [ ]`).

**Objetivo:** un EBOOT que mide solo, en la PSP real, cuánto GE ahorra cada mejora del diseño.

**Arquitectura:** dos módulos puros nuevos, probados en el simulador: `terreno_seguido.rs` (convierte la malla con índices
en vértices seguidos) y `medida_ge.rs` (qué variante toca y cuánto gana). `escenario.rs`, `cielo.rs` y `main.rs` dibujan
según las opciones; una clave de `pruebas.txt` lanza la medida.

**Tecnología:** Rust no_std (rust-psp), simulador `Scripts/simulador_batalla`, PPSSPP solo para la imagen.

**Diseño:** `Docs/port/GE_OPTIMIZACION_DISENO.md`.

**Alcance:** acaba al recibir el `registro.txt` de la PSP. La fase 2 (fijar, borrar, exportador, sombra simplificada)
tendrá su propio plan: qué tareas existen depende de los números.

## Restricciones globales

- Con las opciones por defecto, el dibujo y la lista del GE son los de hoy.
- Ningún exportador ni archivo de `BT3Assets/psp/assets` cambia en esta fase.
- No se tocan las dos listas del GE, `crate::par()`, `esperar_ge()`, el paso fijo de 60 Hz ni la lectura del mando.
- Búferes grandes en `static` o en la reserva del escenario; marco de `psp_main_inner` < 256 KB.
- PPSSPP no decide ninguna ganancia.
- `BT3Assets/` no se comparte. Sección propia en `Docs/port/CAMBIOS.md`.
- La carpeta no usa git: en lugar de un commit, cada tarea acaba con el simulador en verde.
- **PRUEBAS** = `MSYS_NO_PATHCONV=1 wsl -e bash -lc 'cd "/mnt/c/Users/mofaz/Desktop/MofaZ/BT3 PSP/RemakePSPAlpha/Scripts/simulador_batalla" && PATH=$HOME/.cargo/bin:$PATH cargo test -p sim --release'`
- **COMPILAR** = `MSYS_NO_PATHCONV=1 wsl -e bash -lc 'cd "/mnt/c/Users/mofaz/Desktop/MofaZ/BT3 PSP/RemakePSPAlpha" && sh Logic/build.sh'`

## Foco de revisión

1. Grietas en `Seguido16`: el GE guarda las matrices en flotantes de 24 bits, así que solo pueden verse en la consola. El
   origen de cada tesela va a metros enteros para que sea exacto (tarea 1), y el usuario mira el suelo (tarea 6).
2. Sin memoria para la variante: sigue el terreno de hoy, la medida la marca como «sin memoria» y continúa (tareas 2 y 3).
3. Un lote cuya textura se repite demasiado para 16 bits: ese lote se queda en flotante (tarea 1).
4. Salir con START a mitad de la medida: vuelven las opciones del usuario (tarea 5).
5. Falta un escenario de los tres: se salta con una línea en el registro (tarea 5).

---

### Tarea 1: `terreno_seguido.rs`

**Archivos:**
- Copia previa: `Logic/`, `Scripts/`, `Docs/` y `BT3Assets/psp/EBOOT.PBP` a `BT3 PSP/respaldo_antes_ge/` (sin `target/`)
- Crear: `Logic/src/graficos/terreno_seguido.rs`
- Modificar: `Logic/src/main.rs` y `Scripts/simulador_batalla/sim/src/main.rs` (`#[path]` tras `estado_ge`)

**Interfaces que produce** (`P` = posición `[f32; 3]`; sin depender de `psp`):

```rust
#[repr(C, align(4))] pub struct Vf { pub u: f32, pub v: f32, pub color: u32, pub p: [f32; 3] }           // 24 B, = escenario::V
#[repr(C, align(4))] pub struct V16 { pub u: u16, pub v: u16, pub color: u32, pub p: [i16; 3], pub _r: i16 } // 16 B
pub struct Uv { pub escala: [f32; 2], pub desp: [f32; 2] }      // para sceGuTexScale / sceGuTexOffset
pub const PASO: f32 = 1.0 / 256.0;
pub const UV_MAX: f32 = 32.0;
pub fn redondear(p: [f32; 3], paso: f32) -> [f32; 3];
pub fn origen(c: [f32; 3]) -> [f32; 3];                          // centro de la tesela a metros enteros
pub fn cabe(p: [f32; 3], origen: [f32; 3], paso: f32) -> bool;   // |p - origen| / paso <= 32767 en los tres ejes
pub fn seguido(v: &[Vf], ix: &[u16], out: &mut [Vf]) -> usize;   // vértices escritos (ix.len())
pub fn uv_de(v: &[Vf]) -> Option<Uv>;                            // None si el rango de u o v pasa de UV_MAX
pub fn seguido16(v: &[Vf], ix: &[u16], origen: [f32; 3], paso: f32, uv: &Uv, out: &mut [V16]) -> usize;
pub fn escala_modelo(paso: f32) -> f32;                          // 32768 * paso (el GE lee s16 / 32768)
```

El GE lee u16 / 32768: `u = q / 32768 * escala + desp`, con `escala = rango / 1.99`.

- [ ] **Paso 1: hacer la copia previa** y comprobar que contiene `Logic/src/main.rs`.
- [ ] **Paso 2: escribir las pruebas** (en el propio archivo, `mod pruebas`):

```rust
#[test] fn seguido_da_los_mismos_triangulos_en_orden()      // ix [0,1,2, 2,1,3]: out[k] == v[ix[k]] byte a byte, devuelve 6
#[test] fn el_vertice_compartido_por_dos_teselas_coincide() // p = [63.9987, 1.2345, -32.0011], orígenes [48,0,-16] y [80,0,-48]:
                                                            // origen + q * PASO idéntico (==) en las dos y == redondear(p, PASO)
#[test] fn el_origen_va_a_metros_enteros()                  // origen([12.6, -3.4, 0.2]) == [13.0, -3.0, 0.0]
#[test] fn cabe_hasta_el_limite()                           // a 127.9 m: true; a 128.1 m: false; con 2 * PASO: true
#[test] fn uv16_vuelve_al_valor()                           // u en -7.25..20.5: error <= rango / 60000
#[test] fn uv_muy_repetida_no_se_convierte()                // rango 33.0 -> None; rango 0.0 -> Some, sin dividir por cero
#[test] fn el_color_no_cambia()                             // 0xFF123456 y 0x80ABCDEF iguales en V16
#[test] fn tamanos()                                        // size_of Vf == 24, V16 == 16
```

- [ ] **Paso 3: PRUEBAS** → fallan por funciones inexistentes.
- [ ] **Paso 4: implementar** las funciones con las firmas de arriba.
- [ ] **Paso 5: PRUEBAS** → todas pasan, 0 fallos.

### Tarea 2: el terreno seguido en `escenario.rs`

**Archivos:** modificar `Logic/src/graficos/escenario.rs` y `Logic/src/main.rs` (solo la carga del escenario).

**Interfaces:**
- Consume: tarea 1.
- Produce: `pub enum Lectura { Indices, Seguido, Seguido16 }` en `terreno_seguido.rs` (`Copy`, `PartialEq`);
  `escenario::LECTURA: static mut Lectura` (la pedida); `Escenario::lectura(&self) -> Lectura` (la que de verdad se cargó).
- Produce, en `terreno_seguido.rs`: `pub fn bytes_extra(l: Lectura, tris: usize, lotes: usize) -> usize`: 0 / 72 / 48 B
  por triángulo, más 192 B por lote en las dos variantes para sublistas y alineación.

- [ ] **Paso 1: prueba** `bytes_extra_por_variante`: `(Indices, 100, 10) == 0`, `(Seguido, 100, 10) == 9120`,
  `(Seguido16, 100, 10) == 6720`. PRUEBAS → falla.
- [ ] **Paso 2: implementar `bytes_extra`** → pasa.
- [ ] **Paso 3: reservar.** `escenario::bytes(esc)` suma `bytes_extra`, con los triángulos del grupo 2 y los lotes leídos de la
  cabecera y la tabla del archivo. Si `reserva_esc::reservar` falla con una variante, `main.rs` repite la petición con
  `Indices` y escribe `terreno: sin memoria para la variante`. Trozo nuevo `SEGUIDO`, que `vaciar` también suelta.
- [ ] **Paso 4: construir al cargar**, solo el grupo 2. Los grupos 3 a 5, los árboles y el camino de la CPU siguen con índices.
  - `Seguido`: la sublista dibuja `Triangles` sin índices desde `SEGUIDO`.
  - `Seguido16`: antes, `redondear` en su sitio todas las posiciones de `MALLAS`, para que el camino de la CPU coincida. Paso
    `PASO`; si alguna tesela no `cabe`, se dobla para todo el escenario hasta que quepan. La sublista pone la matriz de
    modelo (escala `escala_modelo`, traslación `origen`), `TexScale` / `TexOffset` por lote, y acaba dejando identidad,
    1 y 0. Un lote con `uv_de` = `None` va en flotante, con la matriz identidad.
  - Las sublistas de las variantes van en `SEGUIDO`: en `LISTAS` no caben. `sceKernelDcacheWritebackRange` al final.
- [ ] **Paso 5: COMPILAR** → sin errores ni avisos nuevos.
- [ ] **Paso 6: PPSSPP.** Capturas con `LECTURA` fijada a cada valor (temporal), escenarios 0, 2, 9, 14 y 20, misma cámara:
  iguales a la vista y mismos `Tm`. Volver a `Indices`.

### Tarea 3: `medida_ge.rs`

**Archivos:** crear `Logic/src/graficos/medida_ge.rs`; `#[path]` en los dos `main.rs`.

**Interfaces que produce:**

```rust
#[derive(Clone, Copy, PartialEq)]
pub struct Opciones { pub lectura: Lectura, pub sin_mezcla: bool, pub cielo_despues: bool,
                      pub sombra: bool, pub brillo: bool, pub texto: bool }
pub const BASE: Opciones; // Indices, false, false, true, true, false
pub const VARIANTES: [(&str, Opciones); 9];
pub const ESCENARIOS: [u8; 3] = [0, 2, 20];
pub const ESPERA: u32 = 30;  pub const CUADROS: u32 = 120;  pub const DUDA_US: u32 = 150;
#[derive(Clone, Copy)] pub struct Muestra { pub g: u32, pub c: u32, pub tris: u32, pub cuadro_us: u32 }
pub struct Tramo { pub g: u32, pub g_max: u32, pub c: u32, pub tris: u32, pub fps10: u32 } // medias; fps10 = FPS x 10
pub struct Resultado { pub variante: usize, pub t: Tramo, pub antes: u32, pub despues: u32,
                       pub ganancia: i32, pub dudosa: bool }
pub enum Orden { Nada, Poner(Opciones), Escribir(Resultado), SinMemoria(usize), FinEscenario }
impl Medidor { pub const fn nuevo() -> Self; pub fn cuadro(&mut self, m: Muestra) -> Orden; pub fn sin_memoria(&mut self);
               pub fn actual(&self) -> Opciones }
```

`VARIANTES`, en orden y cada una sobre `BASE`: `Seguido`; `Seguido16`; `sin mezcla`; `cielo despues`; `sin sombra suelo`;
`sin brillo sol`; `con texto`; `juntas` (Seguido + sin mezcla + cielo después); `juntas16` (igual con Seguido16).

Orden de tramos: base, v0, base, v1, ... v8, base: cada base sirve a sus dos vecinas. Ganancia = media de las dos bases − G de la
variante. `Escribir` sale al acabar la base posterior.

- [ ] **Paso 1: escribir las pruebas:**

```rust
#[test] fn la_espera_no_cuenta()             // 30 cuadros con g = 99999 y 120 con g = 20000 -> Tramo.g == 20000
#[test] fn ganancia_contra_las_dos_bases()   // 20000, 18000, 20100 -> ganancia == 2050, dudosa == false
#[test] fn bases_distintas_es_dudosa()       // 20000 y 20151 -> true; 20000 y 20150 -> false
#[test] fn recorre_las_nueve_y_acaba()       // 9 Escribir con variante 0..=8 y después FinEscenario; 19 tramos
#[test] fn vuelve_a_la_base_entre_variantes()// los Poner alternan BASE y VARIANTES[k].1
#[test] fn sin_memoria_salta_la_variante()   // sin_memoria() en v0 -> SinMemoria(0) y sigue con v1
#[test] fn fps_del_tramo()                   // cuadro_us = 20000 -> fps10 == 500
#[test] fn cada_variante_cambia_lo_suyo()    // v0..v6 difieren de BASE en un solo campo
```

- [ ] **Paso 2: PRUEBAS** → fallan. **Paso 3: implementar** `Medidor` (sin reservar memoria). **Paso 4: PRUEBAS** → 0 fallos.

### Tarea 4: mezcla y cielo

**Archivos:** modificar `escenario.rs`, `cielo.rs` y `main.rs`.

**Interfaces:** `escenario::Diag` gana `sin_mezcla: bool` (false en `DIAG`); `Cielo::dibujar` gana el último parámetro
`detras: bool`; `App` gana `cielo_despues: bool` (false).

- [ ] **Paso 1: mezcla.** Con `sin_mezcla`, `Blend` apagado en el grupo 2 y los árboles; encendido otra vez antes de los grupos
  3 a 5. La silueta de los árboles usa la misma prueba de alfa, así que tampoco la necesita.
- [ ] **Paso 2: cielo detrás.** Con `detras`: `DepthTest` activo, `sceGuDepthRange(0, 0)`, sin escribir profundidad; al
  acabar, `sceGuDepthRange(65535, 0)`.
- [ ] **Paso 3: orden en `main.rs`.** Si `cielo_despues`, hay escenario y `!diag.mezclados`: terreno, cielo, superficies. Si no,
  el orden de hoy. `cielo_us` y `mapa_us` siguen midiendo cada uno lo suyo.
- [ ] **Paso 4: COMPILAR y PPSSPP.** Capturas de cada opción y de las dos juntas en 0, 2, 9, 14 y 20: horizonte, árboles y
  agua iguales. Si PPSSPP y el diseño discrepan en la profundidad 0, parar y revisarlo; no maquillarlo.

### Tarea 5: la medida automática

**Archivos:** modificar `interfaz/pruebas.rs`, `interfaz/menu.rs`, `main.rs`, `Docs/port/pruebas_ejemplo.txt`.

**Interfaces:** consume `Medidor`, `Opciones`, `escenario::LECTURA`. Produce `Combate::medir_ge: bool` (clave `medir_ge = si`) y
`Id::MedirGe` (página «Medir GE»: Empezar, Lectura terreno, Terreno sin mezcla, Cielo despues).

- [ ] **Paso 1: prueba** en `pruebas.rs`, `lee_medir_ge`: `medir_ge = si` → true; sin la clave → false; valor inválido → el error
  habitual del archivo. PRUEBAS → falla. Implementar → pasa.
- [ ] **Paso 2: menú.** «Medir GE» se añade **detrás** de «Diag GE» y antes de «Salir a XMB»; revisar los índices fijos de
  `entrada`. «Empezar» lanza la misma medida que la clave.
- [ ] **Paso 3: unirlo en `main.rs`.** `static mut MEDIDOR`. Al empezar: guardar las opciones del usuario, forzar modo pasivo,
  poner el primer escenario con su cielo y escribir la cabecera con `scePowerGetCpuClockFrequencyInt` y
  `scePowerGetBusClockFrequencyInt`. Cada cuadro en pelea, tras el Ready: pasar la `Muestra` y cumplir la `Orden`.
  - `Poner` con otra lectura: cambiar `LECTURA` y recargar con `app.mapa_cargado = usize::MAX`. Si el escenario cargado
    devuelve otra lectura, `sin_memoria()`.
  - Mientras mide no avanzan `glare_est`, las nubes, las superficies ni las texturas animadas. El brillo del sol se lleva
    antes a su nivel estable (`MANTIENE`) con `paso(true)` repetido, para que su coste se vea en los tres escenarios.
  - La cámara queda fija en la posición del primer cuadro medido, también tras recargar.
  - El texto de depuración depende solo de `Opciones::texto`; un rótulo de progreso rompería la medida: no se dibuja.
- [ ] **Paso 4: registro.** Una línea por variante, solo entre tramos:
  `medir e20 Seguido16: G 17950 max 18400 C 3610 FPS 55.7 T 21840 RAM 5120 | base 20010 20090 | gana 2100` y ` DUDOSA` al
  final si toca. Sin memoria: `medir e20 Seguido16: sin memoria`. Escenario ausente: `medir e20: no esta`, y sigue.
- [ ] **Paso 5: final.** Tras los tres escenarios: línea `medir: terminado`, aviso en pantalla y opciones del usuario
  restauradas. START a mitad hace lo mismo con `medir: cancelado`.
- [ ] **Paso 6: documentar** la clave en `pruebas_ejemplo.txt`, con la sección `[medir_ge]` lista para copiar (`p1 = 0`, `p2 = 0`,
  `modo = pasivo`, `ready = no`, `medir_ge = si`, `auto = si`).
- [ ] **Paso 7: COMPILAR y PPSSPP**, medida completa: 27 líneas `medir e`, 0 «sin memoria», `terminado`, y RAM libre
  igual al volver a la base. Repetir pulsando START a mitad y quitando el archivo del escenario 20 de una **copia** de la
  carpeta de juego. Los tiempos de PPSSPP no se comentan como ganancia.

### Tarea 6: entrega y sesión en la PSP

**Archivos:** `Docs/port/CAMBIOS.md` (sección propia), `BT3Assets/psp/` (EBOOT y `pruebas.txt`, guardando antes el que hay).

- [ ] **Paso 1: PRUEBAS** completas, 0 fallos, y marco de `psp_main_inner` < 256 KB.
- [ ] **Paso 2: imagen por defecto.** Capturas del EBOOT nuevo contra el de la copia previa, escenarios 0 y 20: iguales.
- [ ] **Paso 3: escribir la sección de `CAMBIOS.md`**, diciendo que falta la PSP real.
- [ ] **Paso 4: entregar al usuario** los dos archivos y estos pasos: copiarlos a la carpeta del juego, abrirlo, no tocar nada
  hasta el aviso y devolver `registro.txt`. Mientras miden `Seguido16` y `juntas16`, mirar si salen grietas en el suelo.
- [ ] **Paso 5: con el `registro.txt`,** pasar la tabla a `Docs/escenarios/RENDIMIENTO_ESCENARIOS.md`, sección «PSP real», y
  escribir el plan de la fase 2 con las reglas del diseño (≥ 200 µs en los tres escenarios, C ≤ +100 µs).
