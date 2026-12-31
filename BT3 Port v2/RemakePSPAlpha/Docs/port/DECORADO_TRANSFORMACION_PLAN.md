# Decorado de la transformación: plan

> **Quitado el 30-12-2026** a petición del usuario (CAMBIOS.md). Queda como historia.

> **Para agentes:** SUB-SKILL OBLIGATORIA: superpowers:executing-plans (en esta sesión) o superpowers:subagent-driven-development. Los
> pasos usan casillas (`- [ ]`).

**Objetivo:** que ninguna transformación pare la pelea por falta de memoria: el mapa se cambia por un cubemap borroso y un trozo de su suelo
mientras se carga la forma, y vuelve después de fondo.

**Arquitectura:** la lógica sin GE (decidir, fases, caras, suelo, preparar por partes) va en módulos puros que compila el simulador; el dibujo, en
un módulo `_ge` aparte, como `glare.rs` / `glare_ge.rs`. `main.rs` solo enlaza. El bloque del escenario se parte en fijo y soltable, y el
soltable vuelve a la misma dirección, así que las listas del GE ya hechas siguen valiendo.

**Tecnología:** Rust no_std (rust-psp `e4cc06f`), simulador `Scripts/simulador_batalla`, PPSSPP para imagen y memoria, PSP real para tiempos.

**Diseño:** `Docs/port/DECORADO_TRANSFORMACION_DISENO.md` (aprobado el 24-12-2026).

## Restricciones globales

- El decorado se usa solo si la forma no cabe. Donde cabe, imagen, memoria y tiempos son los de hoy.
- El cielo no se toca ni se descarga.
- Cubemap: 5 caras de 128 x 128 a 5551, 160 KB. Suelo: 32 m de radio, 640 KB como mucho. Margen del lector: 256 KB.
- CPU del cuadro ≤ 1000 µs en la PSP real con la pelea en marcha. Durante la transformación se admite más.
- Lo que cambia de fase va en el bucle de pasos de 60 Hz; dibujar y preparar el mapa, fuera.
- `escenario.rs` y `texpack.rs` son zona protegida: los cambia el usuario, que es su equipo, y solo en lo que dice cada tarea. No cambian LOD,
  lotes, árboles, las dos listas del GE, `esperar_ge()`, el paso fijo ni la lectura del mando.
- Ningún exportador ni archivo de `BT3Assets/psp/assets` cambia. `BT3Assets/` no se comparte.
- Búferes grandes en `static` o en la partición de usuario; sin `Vec` / `Box`; marco de `psp_main_inner` < 256 KB.
- La carpeta no usa git: cada tarea acaba con PRUEBAS en verde, COMPILAR sin errores y una copia de `Logic/src` en
  `BT3 PSP/respaldo_decorado/tarea_N/`.
- Sección propia en `Docs/port/CAMBIOS.md` (tarea 10).
- **PRUEBAS** = `MSYS_NO_PATHCONV=1 wsl -e bash -lc 'cd "/mnt/c/Users/mofaz/Desktop/MofaZ/BT3 PSP/RemakePSPAlpha/Scripts/simulador_batalla" && PATH=$HOME/.cargo/bin:$PATH cargo test -p sim --release'`
- **COMPILAR** = `MSYS_NO_PATHCONV=1 wsl -e bash -lc 'cd "/mnt/c/Users/mofaz/Desktop/MofaZ/BT3 PSP/RemakePSPAlpha" && sh Logic/build.sh'`

## Foco de revisión

1. **La CPU y el jugador se transforman seguidos**, con el mapa a medio volver: se cancela la vuelta y se queda el decorado (tareas 4 y 9).
2. **Salir con START o cambiar de mapa** en cualquier fase: no queda memoria pedida ni hilo leyendo (tareas 4 y 9).
3. **Quitar la Memory Stick o suspender la consola** durante la vuelta: un reintento y, si falla, carga completa con pausa (tarea 9).
4. **Transformarse muy alto, fuera del mapa o sobre agua:** sin suelo cercano, solo el cubo; nunca un agujero (tareas 5 y 6).
5. **Opciones distintas de las normales** (transparentes, 16 bits, terreno apagado): la vuelta reproduce la misma opción con la que se
   cargó (tarea 8).

## Archivos

| Archivo | Qué hace |
|---|---|
| `Logic/src/datos/medida_lectura.rs` (nuevo, temporal) | Medida de la tarea 1; se borra en la 10 |
| `Logic/src/graficos/decorado.rs` (nuevo, puro) | Decidir, fases, caras y suelo |
| `Logic/src/graficos/decorado_ge.rs` (nuevo) | Capturar y dibujar cubo y suelo |
| `Logic/src/graficos/recarga_esc.rs` (nuevo, puro) | Preparar malla y texturas por partes |
| `Logic/src/datos/lector_esc.rs` (nuevo) | Hilo que lee el mapa por trozos |
| `Logic/src/graficos/reserva_esc.rs` | Bloques fijo y soltable |
| `Logic/src/datos/lector.rs` | Medir la forma antes de pedir memoria |
| `Logic/src/graficos/escenario.rs`, `texpack.rs`, `superficies.rs` | Otra proyección y carga por partes |
| `Logic/src/interfaz/pruebas.rs` | Claves `medir_lectura`, `decorado`, `reserva_kb` |
| `Logic/src/main.rs`, `Scripts/simulador_batalla/sim/src/main.rs` | Enlace y `#[path]` |

---

### Tarea 1: medir la lectura en la PSP real

**Archivos:** crear `datos/medida_lectura.rs`; modificar `interfaz/pruebas.rs` y `main.rs`. Copia previa de `Logic/`, `Scripts/`, `Docs/` y el
EBOOT en `BT3 PSP/respaldo_antes_decorado/` (sin `target/`).

**Produce:** `pub fn empezar()`, `pub fn paso() -> bool` (true al acabar), `Combate::medir_lectura: bool`.

- [x] Prueba `clave_medir_lectura` en el simulador: `medir_lectura = si` da `true`; sin la clave, `false`. PRUEBAS: falla.
- [x] Añadir la clave a `pruebas.rs` como `medir_cpu`. PRUEBAS: pasa.
- [x] `medida_lectura.rs`: un hilo de prioridad 0x28 (la del lector de formas) lee enteros, en trozos de 64 KB a un búfer estático, los
  archivos `_mapa_tex`, `_mapa_tex2`, `_mapa`, `_arboles`, `_obj`, `_sup` y `_sup_tex` de los mapas 15 (el menor) y 4 (el mayor). Los que no
  existan se saltan. Tres vueltas de cada uno, con el combate pasivo y la música en marcha.
- [x] Cada vuelta escribe en `registro.txt` y `medida_ge.txt`:
  `lectura e04 vuelta 1: 6500 KB en 9000 ms, 722 KB/s, trozo peor 120 ms, cuadro peor 17 ms`. Al final, `lectura: fin`.
- [x] COMPILAR. En PPSSPP salen las 6 líneas y `lectura: fin`; los KB coinciden con la suma de los archivos.
- [x] Dejar en `BT3 PSP/MEDIR_LECTURA_PSP/` el EBOOT, `pruebas.txt` con `[lectura]`, `medir_lectura = si` y `auto = si`, y un `LEEME.txt` con qué
  copiar y qué archivo devolver.
- [x] **PARADA. El usuario la ejecuta en su PSP** y devuelve `medida_ge.txt`. Se anota en el diseño.

**Resultado:** mapa 15, 1,5 s; mapa 4, 2,5 s. Puerta pasada.

**Puerta:** si el mapa 4 tarda más de 10 s, se habla con el usuario antes de la tarea 2.

---

### Tarea 2: partir el bloque del escenario

**Archivos:** `reserva_esc.rs`, `cielo.rs` (solo de qué bloque toma), `colision.rs` (ídem), `combate/destructibles.rs`, `main.rs` (carga del mapa).

**Produce:**

```rust
pub enum Parte { Fijo, Soltable }
pub unsafe fn reservar(p: Parte, bytes: usize) -> bool;
pub unsafe fn tomar_en(p: Parte, t: *mut Trozo, n: usize) -> bool;
pub unsafe fn liberar(p: Parte) -> bool;
pub unsafe fn direccion(p: Parte) -> Option<usize>;
pub unsafe fn reservar_en(p: Parte, dir: usize, bytes: usize) -> bool;   // SceSysMemBlockTypes::Addr; false si no está libre
```

Fijo: cielo, colisiones y `_esc.bin`. Soltable: texturas, malla, árboles, objetos y superficies. El fijo se pide primero; los dos, arriba (`High`).

- [ ] Pruebas del reparto: `los_dos_bloques_no_se_pisan`, `soltar_uno_no_vacia_el_otro`. PRUEBAS: fallan.
- [ ] Implementar y pasar los llamadores. PRUEBAS: pasan. COMPILAR.
- [ ] PPSSPP: los 35 mapas cargan; memoria libre igual a la medida del 24-12-2026 (mapa 0: 4999 KB; mapa 4: 2270 KB), ± 2 KB.

---

### Tarea 3: saber si la forma cabe antes de pedir memoria

**Archivos:** `datos/lector.rs`, `graficos/decorado.rs` (nuevo), simulador.

**Produce:**

```rust
// lector.rs: abrir y medir va separado de pedir memoria
pub fn medir(chara: u32, n: u32) -> Option<usize>;   // un archivo por llamada; Some(bytes) con todos abiertos
pub fn leer_ya();                                    // desde aquí pide memoria y lee, como hoy
// decorado.rs
pub const MARGEN: usize = 256 * 1024;
pub const FONDO: usize = 5 * 128 * 128 * 2;          // 163 840
pub const SUELO_MAX: usize = 640 * 1024;
pub enum Decision { Cabe, Decorado { suelo_max: usize }, NoSePuede }
pub fn decidir(forma: usize, libre: usize, soltable: usize, forzado: bool) -> Decision;
```

`suelo_max` = lo que queda antes de soltar nada, menos `FONDO` y `MARGEN`, con tope `SUELO_MAX`. `NoSePuede` = no hay ni para `FONDO` + `MARGEN`, o
la forma tampoco cabe tras soltar el mapa.

- [ ] Pruebas de `decidir`, en KB:

| Prueba | forma | libre | soltable | Resultado |
|---|---|---|---|---|
| `cabe_en_namek` | 2968 | 3703 | 4319 | `Cabe` |
| `torneo_pide_decorado` | 2968 | 2270 | 6449 | `Decorado`, 640 |
| `torneo_con_voces` | 2968 | 1126 | 6449 | `Decorado`, 640 |
| `poca_memoria_recorta_el_suelo` | 2968 | 700 | 6449 | `Decorado`, 284 |
| `sin_sitio_para_el_fondo` | 2968 | 400 | 6449 | `NoSePuede` |
| `ni_soltando` | 2968 | 1000 | 500 | `NoSePuede` |

  Y `forzado`: el primer caso con `forzado = true` da `Decorado`.
- [ ] Implementar. El límite de «cabe» es forma + `MARGEN` ≤ libre.
- [ ] Mientras el decorado no exista, `main.rs` llama a `leer_ya` siempre y anota la decisión: `decorado: cabe` / `decorado: haria falta`.
- [ ] PPSSPP con Goku (GT) SSJ a SSJ3: «haria falta» solo en los mapas 4, 8 y 27; la forma se lee como antes en los demás.

---

### Tarea 4: fases

**Archivos:** `decorado.rs`, simulador.

**Produce:**

```rust
pub enum Fase { Nada, Midiendo, Capturando(u8), Entrando(u8), Soltar, LeyendoForma, Volviendo, Saliendo(u8) }
pub struct Entradas { pub pide_forma: bool, pub medida: Option<usize>, pub libre: usize, pub soltable: usize, pub forma_puesta: bool,
                      pub mapa_soltado: bool, pub mapa_listo: bool, pub forzado: bool }
pub enum Orden { Nada, Capturar(u8), CopiarSuelo(usize), SoltarMapa, LeerForma, EmpezarVuelta, CancelarVuelta, Liberar }
impl Fases { pub const fn nuevo() -> Self; pub fn paso(&mut self, e: &Entradas) -> Orden; pub fn cancelar(&mut self) -> Orden;
             pub fn fase(&self) -> Fase; pub fn alfa(&self) -> f32; pub fn hay_mapa(&self) -> bool; }
```

Entrada: 8 pasos de fundido. Salida: 30 pasos. `alfa` es la del cubo; `hay_mapa` es falso de `Soltar` a `Volviendo`.

- [ ] Pruebas: `recorrido_entero` (las órdenes en el orden del diseño, cada una una sola vez), `si_cabe_no_hay_decorado`,
  `otra_forma_en_plena_vuelta` (`CancelarVuelta` y luego `LeerForma`, sin capturar de nuevo), `otra_forma_en_la_salida` (el mapa está
  entero: empieza de cero), `cancelar_en_cada_fase` (siempre acaba en `Nada` con `Liberar`), `no_se_suelta_antes_de_opacar` (`SoltarMapa`
  solo con `alfa` = 1).
- [ ] Implementar. PRUEBAS en verde.

---

### Tarea 5: elegir y copiar el suelo

**Archivos:** `decorado.rs`, `escenario.rs` (dar acceso a teselas, lotes y texturas), `decorado_ge.rs` (nuevo: copiar), simulador.

**Produce:**

```rust
pub struct LoteS { pub c: [f32; 3], pub r: f32, pub ni: u32, pub textura: u8 }
pub struct TexS { pub bytes: [u32; 8], pub niveles: u8 }     // bytes desde cada mipmap; el 0, completa
pub struct Suelo { pub radio: f32, pub mip: u8, pub bytes: usize }
pub fn elegir_suelo(centro: [f32; 3], altura: f32, lotes: &[LoteS], tex: &[TexS], tope: usize) -> Option<Suelo>;
pub unsafe fn copiar_suelo(e: &Escenario, s: &Suelo, centro: [f32; 3]) -> bool;   // decorado_ge.rs
```

Solo lotes del grupo 2 cuya esfera toca el cilindro. Se prueba en este orden: 32 m con mip 0, 32 m con mip 1, 16 m con mip 0, 16 m con mip 1.
Cada textura cuenta una vez. A más de 32 m de altura, o sin lotes, `None`.

- [ ] Pruebas: `cabe_entero`, `baja_el_mip_antes_que_el_radio`, `ultimo_recurso_16_m`, `textura_repetida_cuenta_una_vez`, `muy_alto_sin_suelo`,
  `sin_lotes_sin_suelo`, `nunca_pasa_del_tope`.
- [ ] Implementar las dos. La copia va en un bloque propio; vértices y texturas alineados a 16 y `Dcache` vaciada.
- [ ] Con `decorado = si` (clave nueva, `Combate::decorado: bool`), anotar en cada mapa: `suelo: 32 m, mip 0, 126 KB`. PPSSPP en los 35: ninguno pasa
  de 640 KB.

---

### Tarea 6: capturar y dibujar el decorado

**Archivos:** `decorado.rs`, `decorado_ge.rs`, `escenario.rs`, `main.rs`, simulador.

**Produce:**

```rust
pub fn vista_cara(k: u8, centro: [f32; 3]) -> [[f32; 4]; 4];             // 0..3 lados (norte, este, sur, oeste), 4 abajo
pub fn cubo(k: u8, centro: [f32; 3], medio: f32, out: &mut [Vu]) -> usize; // rejilla de 8 x 8; Vu = u, v, color, x, y, z
pub fn centro_cubo(captura: [f32; 3], ojo: [f32; 3]) -> [f32; 3];         // sigue al ojo si se aleja más de 16 m
pub unsafe fn capturar(k: u8, e: &Escenario, centro: [f32; 3]);           // decorado_ge.rs
pub unsafe fn dibujar(alfa: f32, vista: &ScePspFMatrix4, ojo: [f32; 3], con_suelo: bool, st: &mut Stats);
// escenario.rs
pub enum Proyeccion { Pantalla, Cara }
pub unsafe fn dibujar_en(&self, p: Proyeccion, vista: &ScePspFMatrix4, encuadre: f32, diag: &Diag, st: &mut Stats);
```

- `dibujar` de hoy llama a `dibujar_en(Pantalla, ..)`. `Cara` usa f = 1 en los dos ejes en `Piramide::lateral` y en las pruebas de `PANT_X` / `PANT_Y`.
  La banda de guarda no cambia: ya cubre 90°.
- La captura va al principio del cuadro, antes de `sceGuClear`: página A del brillo del sol (128 x 128, a 5551), profundidad del cuadro,
  limpieza con stencil 0, stencil a 1 donde se dibuja, terreno y superficies, y `sceGuCopyImage` a la RAM. Después se devuelve todo el estado.
- Cubo: tras el cielo, sin escribir profundidad, bilineal, prueba de alfa, 32 m de medio lado. Suelo detrás, con profundidad.

- [ ] Pruebas: `caras_miran_a_su_eje`, `caras_sin_huecos` (las aristas de dos caras vecinas dan los mismos puntos del mundo),
  `uv_vuelve_al_pixel` (un punto proyectado con `vista_cara` cae en el uv que `cubo` da a ese punto), `el_ojo_nunca_sale_del_cubo`.
- [ ] Implementar. PRUEBAS y COMPILAR.
- [ ] Medir el máximo de `SALIDA` con cara y vista en el mismo cuadro, en los 35 mapas. Si pasa de 8192 vértices, ese cuadro no dibuja la vista
  normal y se sigue mostrando la anterior.
- [ ] PPSSPP por software: **sin** decorado, los mapas 0, 2, 4, 5, 8, 14 y 20 salen idénticos píxel a píxel a los de antes. **Con** `decorado = si`,
  capturas de esos 7 mapas en el suelo y volando: sin agujeros, costuras ni caras giradas.
- [ ] Enseñar esas capturas al usuario antes de seguir.

---

### Tarea 7: soltar el mapa y volver con carga completa

**Archivos:** `main.rs`, `escenario.rs`, `superficies.rs`.

**Consume:** tareas 2 a 6. **Produce:** `escenario::soltar()`, `escenario::volver_entero(esc) -> bool`, y lo mismo en `superficies`: ni uno ni otro toca
los contadores vivos (`PASOS`, `UV`, `VISTAS`, `VISTAS_ARBOLES`) ni los objetos rotos.

- [ ] Enlazar `Fases` en el bucle de 60 Hz, para `bat` y `cpu.b`. `tr_listo` es falso hasta que la forma esté leída.
- [ ] `SoltarMapa`: `esperar_ge()`, `soltar()`, `liberar(Soltable)`. `escenario_act` sigue siendo `Some`; con `hay_mapa()` falso no se dibuja terreno,
  árboles, objetos ni superficies, y plano lejano y brillo del sol siguen igual.
- [ ] `EmpezarVuelta`: tras `lector::soltar()`, `reservar_en` con la dirección de antes y carga entera, con pausa por ahora. Si la dirección no
  está libre, carga completa de cambio de mapa y línea `decorado: el mapa no volvio a su sitio`.
- [ ] Con `decorado = si`, huella FNV-1a del bloque soltable antes de soltar y después de volver: `decorado: bloque igual` / `bloque DISTINTO`.
  `Tesela::lim` lo escribe `agrupar` dentro del bloque: al volver hay que recalcularlo.
- [ ] PPSSPP: SSJ a SSJ3 en los 35 mapas con `decorado = si`: «bloque igual» en todos y ninguna línea «algo sin memoria».
- [ ] PPSSPP sin forzar: los mapas 4, 8 y 27 usan el decorado; los demás, no.
- [ ] Objeto roto antes, y otro roto sobre el decorado: los dos salen rotos al volver.

---

### Tarea 8: preparar el mapa por partes

**Archivos:** `recarga_esc.rs` (nuevo), `escenario.rs` (`leer_malla` pasa a usarlo), `texpack.rs` (`swizzlear` pasa a usarlo), simulador.

**Produce:**

```rust
pub struct Malla;   impl Malla   { pub fn nueva(marca: [u8; 4], version: u32, ob: usize, mezclados: bool) -> Self;
                                   pub fn paso(&mut self, archivo: &[u8], desde: usize, destino: &mut [u8], max: usize) -> Avance; }
pub struct Swizzle; impl Swizzle { pub fn nuevo() -> Self; pub fn paso(&mut self, buf: &mut [u8], max: usize) -> Avance; }
pub enum Avance { Falta { desde: usize, bytes: usize }, Sigue, Fin(usize), Mal }
```

`max` = bytes de trabajo de esa llamada. `Falta` dice qué trozo del archivo hace falta en la ventana. Un lote o una banda de 8 filas no se parte.

- [ ] Pruebas con mallas y texturas sintéticas: `malla_por_partes_igual_que_entera` y `swizzle_por_partes_igual_que_entero`, con `max` de 1 byte,
  1 KB, 64 KB y sin límite; con y sin capas mezcladas; las tres marcas (`BT3M`, `BT3A`, `BT3O`). `archivo_cortado_da_mal`.
  `siempre_avanza` (con `max` = 1 acaba en un número finito de pasos).
- [ ] Implementar moviendo el código de `leer_malla_de` y `swizzlear`, sin cambiar lo que hacen. La carga normal los llama sin límite.
- [ ] PPSSPP: los 35 mapas cargan, «bloque igual» en todos y la carga normal no tarda más que antes (± 5 %).

---

### Tarea 9: vuelta de fondo

**Archivos:** `datos/lector_esc.rs` (nuevo), `main.rs`, `escenario.rs`, `superficies.rs`.

**Produce:**

```rust
pub unsafe fn empezar(esc: u8, dir: usize, bytes: usize) -> bool;
pub unsafe fn paso(max_us: u32) -> Vuelta;       // una vez por cuadro dibujado
pub unsafe fn cancelar();                        // espera al trozo en curso y devuelve ventana y bloque
pub enum Vuelta { Sigue, Lista, Fallo }
```

- **Los archivos del mapa se quedan abiertos desde que se carga** (como mucho 7): abrir uno cuesta unos 125 ms en la PSP real y para la imagen.
  Se cierran al cambiar de mapa. Si una lectura falla (consola suspendida), se reabren una vez.
- El hilo se crea al arrancar, como el del lector. Lee trozos de 64 KB: las texturas, a su sitio; las mallas, a una ventana propia pedida solo
  durante la vuelta y del tamaño de `SALIDA` (el lote mayor cabe en ella).
- `max_us` = 1000 menos la CPU del cuadro anterior, entre 200 y 1000. En la fase `LeyendoForma` y durante el cierre de la animación, 3000.
- Un reintento por archivo. `Fallo`: carga completa con pausa y línea en el registro.

- [ ] Sustituir la carga entera de la tarea 7. COMPILAR.
- [ ] PPSSPP, 35 mapas con `decorado = si`: «bloque igual», y la pelea sigue sobre el decorado mientras vuelve.
- [ ] Casos del foco: dos transformaciones seguidas; START y cambio de mapa en cada fase (la memoria libre vuelve a su valor, ± 2 KB); archivo que
  falta a propósito (sale por `Fallo` y el mapa vuelve).
- [ ] Fundido de salida de 30 pasos con el mapa debajo. Capturas del principio, la mitad y el final.

---

### Tarea 10: comprobación completa y entrega

- [ ] Clave `reserva_kb = 1144` en `pruebas.txt`: pide esa memoria al empezar el combate, para simular las dos voces mayores. PPSSPP con ella en los
  35 mapas, SSJ a SSJ3: sin «algo sin memoria».
- [ ] Prueba a 60 y a 30 FPS: la transformación dura lo mismo en segundos.
- [ ] Imagen antes y después de volver, misma cámara, por software: idéntica en los mapas 0, 2, 4, 5, 8, 14 y 20.
- [ ] Borrar `medida_lectura.rs` y su clave. Sección en `CAMBIOS.md`; claves nuevas en `pruebas_ejemplo.txt`; resultados en el diseño.
- [ ] Carpeta `BT3 PSP/DECORADO_PSP/` con el EBOOT y un `LEEME.txt`: mapas 4, 5 y 8, qué mirar y qué archivo devolver.
- [ ] **PARADA. El usuario la prueba en su PSP:** tiempo de vuelta, CPU ≤ 1000 µs durante la vuelta y aspecto del fondo.
