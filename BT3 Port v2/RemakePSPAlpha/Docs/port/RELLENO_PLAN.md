# Plan: menos trabajo del GE en peleadores, cielo y HUD

> **Para agentes:** SUB-SKILL OBLIGATORIA: superpowers:executing-plans (en esta sesión) o
> superpowers:subagent-driven-development. Los pasos usan casillas (`- [ ]`).

**Objetivo:** bajar el tiempo G del GE en batalla sin ningún cambio visible, en las tres zonas que midió la PSP real
(peleadores ~9.1 ms, cielo ~3.5 ms, HUD ~2.5 ms; `Docs/port/CAMBIOS.md`, "Opción Diag GE"); primero se mide en PPSSPP
y, solo si allí hay diferencia con las tres aplicadas, en la PSP.

**Arquitectura:** un módulo puro nuevo, `graficos/estado_ge.rs` (probado en el simulador), con tres piezas: una caché
de "qué textura / paleta tiene puesta el GE" para no volver a cargarla, el reordenado "swizzle" de una imagen y la caja
de pantalla del HUD. `modelo.rs`, `cielo.rs` y `hud.rs` las usan.

**Tecnología:** Rust no_std (rust-psp), simulador `Scripts/simulador_batalla` para las pruebas, PPSSPP
(`Logic/herramientas/probar_ppsspp.ps1`) para medir.

**Diseño (no hay documento aparte; el usuario pidió el plan directamente el 10-12-2026):**

| Zona | Cambio | Por qué no se ve |
|---|---|---|
| Peleadores | Pasada base: `sceGuClutLoad` / `TexMode` / `TexImage` / `TexFlush` solo si la textura del lote cambia (418 lotes por cuadro, el `TexFlush` vacía la caché de texturas en cada uno) | el GE ya tiene esa textura puesta |
| Peleadores | Sombra: `sceGuClutLoad` de 256 colores (1 KB) solo si cambia la paleta del lote | idem |
| Peleadores | Texturas T4 del BT3M reordenadas ("swizzle") al cargar, como ya hace `texpack` con el cielo, el HUD y los efectos | misma imagen; solo cambia el orden en memoria |
| Cielo | `tex.usar` solo si cambia (entrada, paleta) respecto al tramo anterior | idem |
| Cielo | Capa de nubes con prueba de alfa `> 0` (ahora sin prueba) | con SrcAlpha / 1 - SrcAlpha un texel de alfa 0 no cambia el píxel |
| HUD | Las 2 limpiezas de stencil de pantalla entera por cuadro (`hud.rs` 866-867, una por lado) pasan a la caja del lado del cuadro anterior + 8 px | el HUD solo mira el stencil dentro de sus sprites |
| HUD | `tex.usar` solo si cambia (paquete, imagen, paleta) respecto al sprite anterior | idem |

**Riesgo de la medición:** el reloj G de PPSSPP cuenta sobre todo comandos y vértices, no píxeles. Las cargas de
paleta / textura y las limpiezas sí deberían notarse; el swizzle y la prueba de alfa de las nubes seguramente no. La
puerta "hay diferencia en PPSSPP" se juzga con las tres zonas juntas (como pidió el usuario).

## Restricciones globales

- `BT3Assets/` nunca se comparte, sube ni adjunta.
- No se tocan el paso fijo de 60 Hz, `crate::par()`, `sceGuSync` / `esperar_ge()`, el LOD / lotes / recorte del mapa ni
  `sceCtrlPeekBufferPositive`.
- `texpack.rs` no se cambia (su `reordenar` es privado): `estado_ge.rs` lleva su propia versión probada. `cielo.rs` y
  `hud.rs` sí (el usuario levantó la protección de su propio código); cada cambio queda anotado en el código.
- Todo se apunta en la sección propia de `Docs/port/CAMBIOS.md` ("RemakePSPAlpha_44 + escenarios"), con la medición.
- Build: `MSYS_NO_PATHCONV=1 wsl -e bash -lc 'cd "/mnt/c/Users/mofaz/Desktop/MofaZ/BT3 PSP/RemakePSPAlpha" && sh Logic/build.sh'` → solo los 2 avisos de `emisor.rs`.
- Pruebas: `cd Scripts/simulador_batalla && MSYS_NO_PATHCONV=1 wsl -e bash -lc 'PATH=$HOME/.cargo/bin:$PATH cargo test -p sim --release'` → 154 + las nuevas, 0 fallos.

## Foco de revisión

1. Una textura de peleador no reordenable (fila < 16 B o alto no múltiplo de 8) debe seguir dibujándose lineal.
2. La seam (`dibujar_seam`) usa las mismas texturas que los lotes: con swizzle tiene que pasar el mismo indicador.
3. La caché de textura no puede sobrevivir a otro dibujo entre medias (efectos, cielo, otro peleador): se vacía al
   empezar cada `dibujar` y tras cualquier carga ajena (seam, rampa de la sombra, cara del HUD).
4. El primer cuadro del HUD (o tras volver del menú) no tiene caja anterior: limpieza de pantalla entera.
5. Con el HUD entrando desde arriba (`dy` cambia cada cuadro) la caja se guarda sin `dy` y se le suma el `dy` actual.

---

### Tarea 1: `graficos/estado_ge.rs` (piezas puras)

**Archivos:**
- Crear: `Logic/src/graficos/estado_ge.rs`
- Modificar: `Logic/src/main.rs` y `Scripts/simulador_batalla/sim/src/main.rs` (`#[path] mod estado_ge;` tras `vertices16`)

**Interfaces (produce):**
- `pub struct Cache { ultima: Option<(usize, usize, usize)> }` con `pub const fn nueva() -> Cache`,
  `pub fn cambia(&mut self, clave: (usize, usize, usize)) -> bool` (true y la guarda si es distinta de la última) y
  `pub fn olvidar(&mut self)`.
- `pub fn reordenable(w: usize, h: usize, bits: usize) -> bool` (mismas reglas que `texpack::reordenable`).
- `pub fn reordenar(img: &mut [u8], fila: usize, h: usize, banda: &mut [u8])`: lineal → bloques de 16 B × 8 filas
  (mismo orden que `texpack::reordenar`); `banda.len() >= fila * 8`.
- `pub struct Caja { r: Option<[i32; 4]> }` con `pub const fn vacia() -> Caja`, `pub fn sumar(&mut self, x0: f32,
  y0: f32, x1: f32, y1: f32)` (en coordenadas sin `dy`) y `pub fn borrado(&self, dy: f32, margen: i32) -> Option<[i32; 4]>`
  (`[x0, y0, x1, y1)` con margen, recortado a 480 × 272; None si vacía).

- [ ] **Paso 0: línea base** (antes de tocar nada): copiar `BT3Assets/psp/EBOOT.PBP` a la mesa de trabajo como
  `EBOOT_base.PBP`; 3 capturas en PPSSPP en batalla (`{DOWN} {DOWN} {DOWN} z espera:300 z espera:7500 foto`,
  `Diag GE: Todo`); anotar G, C y FPS del OSD de cada una.
- [ ] **Paso 1: pruebas** en `mod pruebas`:
  - `cache_solo_cambia_la_primera_vez`: `cambia((1,2,3))` true, otra vez false, `(1,2,4)` true, tras `olvidar()` true.
  - `reordenar_bloques`: imagen de fila 32 B × 8 filas con byte = índice lineal; tras `reordenar`, `img[0..16] == 0..16`,
    `img[16..32] == 32..48` (fila 1 del bloque 0), `img[128..144] == 16..32` (bloque 1, fila 0).
  - `reordenable_reglas`: (32, 8, 4) true; (16, 8, 4) false (fila 8 B); (32, 4, 4) false; (2048, 8, 4) false (fila > 512).
  - `caja_con_dy_y_margen`: `sumar(10.0, 5.0, 100.0, 40.0)`, `sumar(90.0, 0.0, 120.0, 20.0)` → `borrado(3.0, 8) ==
    Some([2, 0, 128, 51])` (y0 = 0 + 3 - 8 recortado a 0); `Caja::vacia().borrado(0.0, 8) == None`; una caja de 470..500
    da x1 = 480.
- [ ] **Paso 2:** correr pruebas → fallan (funciones vacías).
- [ ] **Paso 3:** implementar.
- [ ] **Paso 4:** pruebas → todas pasan (154 + las 4 nuevas).

### Tarea 2: peleadores

**Archivos:** modificar `Logic/src/graficos/modelo.rs` (`cargar`, `Cargado`, `dibujar`, `sombra_lote`, `dibujar_seam`).

**Interfaces (consume):** `estado_ge::{Cache, reordenable, reordenar}`.

- [ ] **Paso 1:** `Cargado` gana `swz: [u64; 4]` (bit `t` = textura `t` reordenada). En `cargar`, tras `a_16`, cada
  textura distinta del BT3M (por desplazamiento de píxeles) con `reordenable(w, h, 4)` se reordena en su sitio
  (banda: el final libre de la arena, como `a_tiras`; si no cabe `fila * 8`, se queda lineal) y se marca. Línea de
  registro `swizzle: <n> de <ntex> texturas`.
- [ ] **Paso 2:** `sceGuTexMode(PsmT4, 0, 0, swz)` en la pasada base y en `dibujar_seam` según el bit.
- [ ] **Paso 3:** pasada base: `Cache::cambia((t, 0, 0))` decide si se emiten ClutMode/ClutLoad/TexMode/TexImage/
  TexFlush; la caché se crea al empezar `dibujar`. Sombra: otra `Cache` con `(p, 0, 0)` para el ClutLoad de la paleta
  (el resto del estado de la rampa se pone una vez en `sombra_inicio`).
- [ ] **Paso 4:** build limpio; PPSSPP en batalla (`{DOWN} {DOWN} {DOWN} z espera:300 z espera:7500 foto`): Goku igual
  que `BT3Assets/capturas/v16_1.png` a la vista (recorte 230,230-420,470 lado a lado); registro con la línea de swizzle.

### Tarea 3: cielo

**Archivos:** modificar `Logic/src/graficos/cielo.rs` (`dibujar_tramos`).

- [ ] **Paso 1:** `Cache` local en `dibujar_tramos`: `tex.usar(e, pal)` solo si `cambia((e, pal, 0))` (si `usar` da
  false, `olvidar()` y se salta el tramo como ahora).
- [ ] **Paso 2:** capa de nubes (`GRUPO_NUBES` con `nubes`): `sceGuEnable(AlphaTest)` + `sceGuAlphaFunc(Greater, 0, 0xff)`
  en lugar de desactivar la prueba; comentario: con la mezcla SrcAlpha / 1 - SrcAlpha un texel de alfa 0 no cambia
  el píxel, así que la imagen es la misma y el GE no lee ni escribe esos píxeles.
- [ ] **Paso 3:** build; PPSSPP: el cielo igual a la vista que `v16_1.png` (recorte 0,120-780,260 lado a lado).

### Tarea 4: HUD

**Archivos:** modificar `Logic/src/interfaz/hud.rs` (`sprite`, `dibujar`).

**Interfaces (consume):** `estado_ge::{Cache, Caja}`.

- [ ] **Paso 1:** el HUD guarda `cajas: [Caja; 2]` (cuadro anterior) y `nuevas: [Caja; 2]` (este cuadro). `sprite` y
  `borrar_mascara` suman su rectángulo (sin `dy`) a `nuevas[self.l]`.
- [ ] **Paso 2:** en `dibujar`, la limpieza de stencil de cada lado: si `cajas[lado].borrado(dy, 8)` da un rect, un
  sprite sin textura con `PixelMask(0x00ff_ffff)` y stencil Replace 0 (como `borrar_mascara`); si no, el
  `sceGuClear(STENCIL)` de ahora. Al acabar el lado, `cajas[lado] = nuevas[lado]` y `nuevas[lado] = vacia()`. Un lado
  no visible deja su caja vacía (vuelve con limpieza entera).
- [ ] **Paso 3:** `Cache` en `dibujar` (vaciada al empezar): `sprite` llama a `tex.usar` solo si
  `cambia((tex.base as usize, img, pal))`.
- [ ] **Paso 4:** build; PPSSPP: HUD de los dos lados igual a la vista que `v16_1.png` (recortes 0,120-280,190 y
  500,120-780,190), y con un golpe recibido (la vida baja: pasadas con máscara) igual que con el EBOOT anterior.

### Tarea 5: medir en PPSSPP

- [ ] **Paso 1:** las mismas 3 capturas de la línea base (Tarea 1, paso 0) con el EBOOT nuevo.
- [ ] **Paso 2:** puerta: si la media de G baja más que la diferencia entre las 3 capturas de la línea base, pasar a
  la Tarea 6. Si no, parar y contárselo al usuario con los números (no se copia a la PSP).

### Tarea 6: PSP real y documentación

- [ ] **Paso 1:** copiar el EBOOT a `E:\PSP\GAME\BudokaiTenkaichi 3 Dev\` y comprobar el hash; pedir al usuario la foto
  de la misma pelea, sin escenario y con `Diag GE: Todo` (antes: G 16064, 60 FPS).
- [ ] **Paso 2:** viñeta en `Docs/port/CAMBIOS.md` con lo hecho, las medidas de PPSSPP y las de la PSP.
