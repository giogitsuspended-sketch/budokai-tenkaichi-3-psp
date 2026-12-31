# Terreno a 60 FPS (LOD 0 / LOD 1) — Plan de implementación

> **Para agentes:** SUB-SKILL OBLIGATORIA: superpowers:subagent-driven-development (recomendada) o
> superpowers:executing-plans para ejecutar este plan tarea a tarea. Los pasos usan casillas (`- [ ]`).

**Meta:** que el terreno del Yermo deje el juego a 60 FPS en la PSP real (GE del terreno ≤ ~5 ms, CPU del mapa
≤ 250 µs, RAM del terreno ≤ ~2,5 MB) con dos niveles de detalle: malla del juego cerca, malla simplificada lejos.

**Arquitectura:** el exportador (Python + `BT3Extractor.cs`, mismos bytes) genera un árbol de dos pisos (teselas de
128 m con malla simplificada → hijas de 32 m con la malla del juego partida a 8 m) y mipmaps de las texturas. El port
(`escenario.rs`) elige por tesela el nivel cuyo error proyectado cabe en el umbral en píxeles, con recorte ajustado a
la pantalla, y sigue recortando en CPU solo lo pegado a la cámara.

**Tecnología:** Rust (rust-psp, no_std, EBOOT por `Logic/build.sh` en WSL), Python 3 en WSL, C# (.NET 4, `csc`).

**Diseño:** `Docs/escenarios/LOD_DISENO.md` (leerlo antes de empezar; este plan argumenta desde él).

## Restricciones globales

- La CPU del cuadro no pasa de 1000 µs (REGLAS §7); CPU del mapa ≤ 250 µs.
- 60 FPS en la PSP real; GE del terreno ≤ ~5 ms (se confirma en la tarea 1).
- RAM del terreno ≤ ~2,5 MB: `e00_mapa.bin` ≤ 2 MB, listas del GE ≤ 300 KB, texturas con mipmaps ≤ ~1,2 MB.
- `export_psp_mapa.py` y `ExportarMapa` de `BT3Extractor.cs` dan los mismos bytes; `huellas.txt` regenerado
  (`BT3Extractor.exe --afs <AFS> --salida <tmp> --generar-huellas`), 75 archivos, 0 distintos.
- Python solo en WSL; nunca `python -c` desde PowerShell. AFS de origen: `Source/respaldos/PZS3US1.AFS.original`.
- Nada del juego fuera de `BT3Assets/`; capturas a `BT3Assets/capturas/`.
- Estructuras grandes en `static`, nunca locales de `psp_main_inner`. No dividir por un valor que pueda ser 0 (la
  PSP real cuelga con excepciones de FPU; están desactivadas, pero el resultado sería basura).
- Lo que no es del juego se dice en el código y en `Docs/escenarios/MAPA.md` ("Simplificaciones").
- PPSSPP no mide el GE de la PSP real: las decisiones de rendimiento se toman con la foto del usuario.
- El proyecto no usa git: en vez de commits, cada tarea termina con su entrada en `Docs/port/CAMBIOS.md` (versión
  `RemakePSPAlpha_24`, ampliada por tarea) y el usuario guarda su copia cuando quiera.

## Puntos a vigilar en la revisión

1. **Cámara fuera del radio supuesto** (RC = 80 m del centro, o volando alto): ningún triángulo debe desaparecer;
   si una tesela no es segura para la posición real de la cámara, se baja a sus hijas. Prueba en la tarea 5.
2. **Grietas entre una tesela LOD 1 y sus vecinas en LOD 0**: los bordes de 128 m deben coincidir vértice a
   vértice (bloqueados). Prueba en la tarea 3 (`comprobar_mapa.py`).
3. **Muchos lotes por la CPU a la vez** (cámara rozando el suelo): `SALIDA`/`INDICES` no se desbordan, se recorta
   lo que no quepa sin colgar. Prueba en la tarea 5.
4. **Error proyectado con la cámara dentro de la esfera de la tesela** (distancia ≈ 0): sin división; se compara
   `error × K_PX > umbral × distancia`. Prueba en la tarea 5.
5. **Archivo viejo con EBOOT nuevo** (`e00_mapa.bin` versión 2 o BT3T sin mipmaps): aviso "Mapa: ..." y sin
   escenario, nunca cuelgue; BT3T versión 1 sigue valiendo para HUD, aura y cielo. Pruebas en las tareas 5 y 6.

---

### Tarea 1: Fase 0 — contadores reales y opciones de diagnóstico

**Archivos:**
- Modificar: `Logic/src/graficos/escenario.rs` (quitar todo lo marcado `MEDIDA TEMPORAL`, líneas ~425–559)
- Modificar: `Logic/src/main.rs` (`Stats`, línea de depuración ~990–1025, llamada a `e.dibujar` ~878)
- Modificar: `Logic/src/interfaz/menu.rs` (`App`, `Id::Mapa`, sus `items` y su `entrada`)
- Modificar: `Docs/escenarios/MAPA.md`, `Docs/port/CAMBIOS.md`

**Interfaces:**
- Produce: `pub struct Diag { pub terreno: bool, pub mezclados: bool, pub caras: bool, pub bilineal: bool }` en
  `escenario.rs` (por defecto `true, true, false, true`); `App.diag: escenario::Diag`;
  `Escenario::dibujar(&self, vista: &ScePspFMatrix4, diag: &Diag, st: &mut Stats)`.
- Produce en `Stats`: `mapa_tris: u32` (triángulos del mapa enviados al GE), `mapa_llam: u32`, `mapa_t: [u16; 2]`
  (teselas dibujadas por nivel: [LOD 0, LOD 1]; en esta tarea, con el árbol actual, [nivel 0, niveles 1+2]).
  `mapa_ge`, `mapa_cpu`, `mapa_rec` vuelven a su significado (lotes GE, lotes CPU, triángulos recortados) y
  `mapa_us` a µs de CPU de `dibujar`.

- [ ] **Paso 1:** quitar las medidas temporales y contar `mapa_tris`/`mapa_llam`/`mapa_t` donde hoy se cuentan
  `triangulos`/`llamadas` del mapa (siguen sumándose también a los totales).
- [ ] **Paso 2:** aplicar `Diag` en `dibujar`: `terreno = false` → no dibuja nada (sale tras medir); `mezclados =
  false` → se salta la pasada 1; `caras = true` → `sceGuEnable(CullFace)` con `sceGuFrontFace(Clockwise)` solo en la
  pasada 0 (y se desactiva al acabar); `bilineal = false` → `TexFilter(Nearest, Nearest)`.
- [ ] **Paso 3:** menú Mapa: tras "Mapa" y "Cielo", cuatro conmutadores con el patrón de `app.montanas`
  ("Terreno: sí/no", "Transparentes: sí/no", "Caras traseras: no/sí", "Filtro: bilineal/cercano").
- [ ] **Paso 4:** línea de depuración 2 con escenario: `Tm<mapa_tris> Lm<mapa_llam> T<mapa_t[1]>/<mapa_t[0]>
  G<mapa_ge> C<mapa_cpu> R<mapa_rec>` (cabe en 48 caracteres junto a FPS; si no, se quita `Tris`/`Llam` totales).
- [ ] **Paso 5:** compilar: `wsl -e sh -c "cd '/mnt/c/Users/mofaz/Desktop/MofaZ/BT3 PSP/RemakePSPAlpha/Logic' &&
  sh build.sh"` → termina mostrando `BT3Assets/psp/EBOOT.PBP`, sin avisos nuevos.
- [ ] **Paso 6:** PPSSPP: `Logic/herramientas/probar_ppsspp.ps1 -Salida fase0.png` y una captura con cada opción
  cambiada. Esperado: terreno no = solo cielo; transparentes no = sin follaje; caras traseras sí = el suelo visible
  sigue entero (si salen huecos, el sentido no es coherente: anotarlo); los contadores cambian.
- [ ] **Paso 7: PUNTO DE CONTROL (usuario).** Pedirle fotos en la PSP real, vista de inicio de batalla, con:
  todo por defecto; terreno no; transparentes no; caras traseras sí; filtro cercano. Anotar en `MAPA.md` la tabla
  (FPS, CPU, GE, Tm, Lm) y la conclusión: ¿cuánto GE es del terreno, de los transparentes y del muestreo? Si el
  terreno pesa < 5 ms de GE, **parar y hablar con el usuario** antes de seguir (el problema estaría en otra parte).

### Tarea 2: Simplificación (Python) con pruebas

**Archivos:**
- Crear: `Scripts/extraccion/simplificar_mapa.py`
- Crear: `Scripts/extraccion/test_simplificar_mapa.py` (unittest; sin datos del juego: mallas sintéticas)

**Interfaces:**
- Produce: `simplificar(vs, tris, bloqueados, err_max, lado_max) -> (tris_nuevos, err)` donde `vs` es una lista de
  vértices de 9 doubles (x, y, z del juego, r, g, b, a, s, t; el formato de `subdividir` en `export_psp_mapa.py`),
  `tris` lista de tuplas `(i0, i1, i2, g, t)` (grupo, textura), `bloqueados` un `set` de índices, `err_max` y
  `lado_max` en unidades del juego. Devuelve los triángulos que quedan (índices a `vs`, mismo orden de vértices
  dentro de cada uno) y el error máximo alcanzado (double).

Algoritmo (fijo, porque C# debe dar lo mismo):
- Cuádrica por vértice (10 coeficientes, solo posición) = suma de los planos de sus triángulos con peso = área.
- Atributos: un colapso `a → b` solo si `a` y `b` tienen el mismo (u, v, color) en todos los triángulos que
  comparten, o si el atributo de `a` se puede tomar de `b` sin cambiar la textura (mismo `t`); costuras = una arista
  usada por triángulos de distinto `(g, t)` o con atributos distintos a cada lado → sus dos vértices bloqueados.
- Bordes abiertos (arista con un solo triángulo) → vértices bloqueados.
- Candidatos: cada media arista `a → b` (a no bloqueado). Coste = `Q_a + Q_b` evaluada en `b`. Se rechaza si algún
  triángulo que queda invierte su normal (producto escalar < 0 con la anterior) o degenera, si algún lado nuevo pasa
  de `lado_max`, o si `sqrt(coste / área total de a)` pasa de `err_max`.
- Bucle: el candidato de menor `(coste, a, b)` (orden total, sin depender del hash); tras cada colapso se recalculan
  los candidatos de los vecinos. Para cuando no queda ninguno válido.
- `err` = la mayor distancia de los vértices quitados al plano de algún triángulo final que los cubre (se acota por
  `sqrt(coste)` aceptado; se devuelve el máximo de esas cotas).

- [ ] **Paso 1:** escribir las pruebas:
  - `test_plano_se_reduce`: rejilla plana 16 × 16 (borde bloqueado) → menos del 20 % de los triángulos, `err < 1e-9`.
  - `test_borde_intacto`: los vértices de `bloqueados` siguen todos usados y las aristas del borde, iguales.
  - `test_colina_respeta_error`: rejilla 16 × 16 con altura `100·sin` → todo vértice quitado a ≤ `err_max` de la
    malla final; `err <= err_max`.
  - `test_lado_max`: ningún triángulo final tiene un lado > `lado_max`.
  - `test_costura_textura`: dos mitades con `t` distinto → la arista de la costura no cambia.
  - `test_determinista`: misma entrada barajada en otro orden de `tris` → mismos triángulos (como conjunto ordenado).
- [ ] **Paso 2:** `wsl -e sh -c "cd '.../Scripts/extraccion' && python3 -m unittest test_simplificar_mapa -v"` →
  FALLA (no existe el módulo).
- [ ] **Paso 3:** implementar `simplificar` en `simplificar_mapa.py` (cabecera con el algoritmo de arriba).
- [ ] **Paso 4:** repetir el paso 2 → 6 pruebas OK.

### Tarea 3: Exportador versión 3 (Python) y comprobador

**Archivos:**
- Modificar: `Scripts/extraccion/export_psp_mapa.py` (cabecera de formato, `L0`/`L1`/`L2`, `TESELA`, `tesela`,
  `main`)
- Crear: `Scripts/extraccion/comprobar_mapa.py`

**Interfaces:**
- Consume: `simplificar` (tarea 2).
- Produce `e<NN>_mapa.bin` versión 3:
  - cabecera 32 B: `"BT3M"`, u32 3, u32 teselas, u32 lotes, u32 raíces (LOD 1), u32 hijas (LOD 0), u32 0, u32 0.
  - tesela 48 B: f32 x, y, z, r; f32 lado; u32 primera hija; u16 hijas; u16 lotes; u32 primer lote; u16 opacos;
    u16 nivel (1 o 0); f32 prueba (0 = segura siempre); **f32 error** (m, del LOD 1; 0 en LOD 0); u32 0.
  - lote 40 B: igual que la versión 2.
  - Raíces = teselas de 128 m con la malla del juego partida con `lim2` y luego simplificada (`err_max` =
    `ERR_MAX = 2.0` m = 20 unidades del juego; `lado_max` = `lim2` del lado, la regla segura actual); bloqueados =
    vértices sobre el borde de su cuadrado de 128 m, costuras y bordes abiertos. Grupos 3–5 con `ERR_MAX_MZ = 0.5` m.
  - Hijas = teselas de 32 m con la malla partida a 8 m (`lim1`), lotes por cuadrados de 8 m (`SUB0 = 80.0`).
  - Sin nivel de 2 m.
- `comprobar_mapa.py <e00_mapa.bin>`: sale con código 0 e imprime `OK` si se cumple todo; si no, la primera falta.

- [ ] **Paso 1:** escribir `comprobar_mapa.py` con estas comprobaciones: versión 3; tablas e índices dentro del
  archivo; toda hija dentro de la esfera de su madre; **sin grietas**: para cada raíz, el multiconjunto de aristas de
  borde (las que caen sobre el borde del cuadrado de 128 m) de su LOD 1 es igual al de la unión de sus hijas una vez
  quitados los puntos medios colineales (uniones en T permitidas); `error` ≤ 2,0 en raíces; lado de cada lote
  ≤ su límite seguro; tamaño ≤ 2 097 152 bytes. Imprime triángulos por nivel y bytes.
- [ ] **Paso 2:** ejecutarlo sobre el `e00_mapa.bin` actual (versión 2) → FALLA "versión 2".
- [ ] **Paso 3:** cambiar el exportador a la versión 3 (cabecera de formato actualizada) y exportar:
  `wsl -e sh -c "cd '.../Scripts/extraccion' && python3 export_psp_mapa.py '<AFS>' /tmp/mapa3 0"` → imprime bytes y
  triángulos por nivel.
- [ ] **Paso 4:** `python3 comprobar_mapa.py /tmp/mapa3/e00_mapa.bin` → `OK`, archivo ≤ 2 MB. Si la reducción del
  LOD 1 es < 50 % de los triángulos del LOD 0 lejano, anotarlo para la tarea 5 (no cambiar `ERR_MAX` aún).

### Tarea 4: ExportarMapa versión 3 en C#, mismos bytes

**Archivos:**
- Modificar: `Scripts/extractor_windows/BT3Extractor.cs` (`SubdividirMapa` ~698, `TeselaMapa` ~745,
  `ExportarMapa` ~852; nueva `SimplificarMapa`), `Scripts/extractor_windows/huellas.txt`

**Interfaces:**
- Consume: el formato de la tarea 3 y el algoritmo de la tarea 2 (mismo orden de operaciones en `double`, mismo
  desempate `(coste, a, b)`; `SortedSet`/listas ordenadas, nunca el orden de un `Dictionary`).

- [ ] **Paso 1:** `compilar.bat` → `BT3Extractor.exe` sin errores.
- [ ] **Paso 2:** `BT3Extractor.exe --afs <AFS> --salida <tmp_cs>` y comparar `e00_mapa.bin` con el de la tarea 3
  (`fc /b` o SHA-256) → idénticos. Si difieren: primer byte distinto → tesela/lote → corregir C#.
- [ ] **Paso 3:** regenerar huellas (`--generar-huellas`) → 75 archivos, 0 distintos; copiar la salida a
  `BT3Assets/psp/assets/`.

### Tarea 5: Port — dos niveles, error proyectado y recorte ajustado

**Archivos:**
- Modificar: `Logic/src/graficos/escenario.rs`, `Logic/src/interfaz/menu.rs`, `Logic/src/main.rs`
- Modificar: `Docs/escenarios/MAPA.md` (formato v3, en el port, medidas, simplificaciones), `Docs/port/CAMBIOS.md`

**Interfaces:**
- Consume: `e00_mapa.bin` versión 3 (tarea 3); `Diag` (tarea 1).
- Produce: `Diag.umbral_px: u8` (1, 2 o 4; por defecto 1) con su conmutador en el menú Mapa ("LOD: 1/2/4 px").
  `Tesela` gana `error: f32` (sustituye un `_p`). `MALLAS` = 2048 KB, `LISTAS` = 76 × 1024 palabras (304 KB).

- [ ] **Paso 1:** `cargar` acepta solo la versión 3 (con la 2: `falla(b"version")` → el bucle ya muestra
  "Mapa: faltan ..."; cambiar ese aviso a "Mapa: e00_mapa.bin viejo o falta") y comprueba `error.is_finite()`.
- [ ] **Paso 2:** elección por tesela en el recorrido: se usa la tesela tal cual si
  `t.error * K_PX <= umbral_px * w` (sin división; `K_PX = F_Y * 136.0`, `w` = profundidad de vista del centro menos
  el radio, mínimo 0) **y** es segura (regla actual con `t.prueba`); si no y tiene hijas, se baja; si no, lote a lote
  como hoy (`por_cpu` solo para lo cercano).
- [ ] **Paso 3:** pirámide de recorte ajustada: `F_X_CULL`/`F_Y_CULL` = la pantalla exacta más el desplazamiento
  `ENCUADRE_X` (0,42 en pantalla normalizada) por el lado que corresponda, en vez de `× 0,8`/`× 0,9`. Pasar
  `ENCUADRE_X` desde `main.rs` como `pub const`.
- [ ] **Paso 4:** desbordes: si `SALIDA` o `INDICES` se llenan, el resto de triángulos de ese cuadro se descarta
  (ya hay guardas por triángulo: comprobar que también el `por_cpu` de lotes con `nv > MAX_VISTA` va al GE entero y
  no lee fuera de `VISTA`).
- [ ] **Paso 5:** compilar (como en la tarea 1) y PPSSPP con capturas: vista de inicio de batalla, menú (cámara
  inicial, girada, mirando al suelo), cámara volando alto y lejos del centro (≥ 100 m), cámara rozando el suelo.
  Esperado: sin huecos ni grietas, sin triángulos que desaparezcan; `T<lod1>/<lod0>` cambia al alejarse; con
  umbral 4 px el cambio de nivel no se ve a distancia de combate.
- [ ] **Paso 6:** `registro.txt` de PPSSPP: `escenario: listas N bytes` con N ≤ 311 296; RAM del OSD ~7 MB menos
  que antes.
- [ ] **Paso 7: PUNTO DE CONTROL (usuario).** Foto en la PSP real (inicio de batalla; umbral 1, 2 y 4 px). Anotar
  en `MAPA.md`. Si ya hay 60 FPS con 1 px, la tarea 6 sigue (los mipmaps son también calidad) y la 7 se omite.

### Tarea 6: Mipmaps de las texturas del terreno

**Archivos:**
- Modificar: `Scripts/extraccion/export_psp_mapa.py` (paquete de texturas), `BT3Extractor.cs` (lo mismo),
  `huellas.txt`
- Modificar: `Logic/src/graficos/texpack.rs` (`cargar`, `swizzlear`, `desde_memoria`, `Entrada`, `usar`)
- Modificar: `Logic/src/graficos/escenario.rs` (filtro con mipmaps), `Scripts/extraccion/comprobar_mapa.py`
- Modificar: `Docs/escenarios/MAPA.md`, `Docs/port/CAMBIOS.md`; la cabecera de formato BT3T de
  `export_psp_interfaz.py` (documentar la versión 2)

**Interfaces:**
- BT3T versión 2 (solo `e<NN>_mapa_tex.bin`; HUD, aura y cielo siguen en la 1): cabecera +12 = desplazamiento de la
  tabla de mipmaps; por entrada, u32 niveles extra `n` y `n` × u32 desplazamiento de la imagen de cada nivel.
  Niveles: mientras ancho y alto ≥ 8 **y** el nivel se pueda reordenar para el GE (fila múltiplo de 16 bytes y alto
  múltiplo de 8; el modo "swizzled" vale para todos los niveles a la vez); máximo 7.
  Texel del nivel siguiente = índice de la paleta más cercano (distancia RGBA al cuadrado en enteros; empate → menor
  índice) al promedio entero `(suma + 2) >> 2` de los RGBA de sus 4 texels.
- `Entrada` gana `mips: u8` y `mip_pix: [u32; 7]`; `swizzlear` reordena también los niveles; `usar` hace
  `sceGuTexMode(fmt, mips, 0, swz)` y `sceGuTexImage(nivel, ...)` por nivel.
- `escenario.rs`: `TexFilter(LinearMipmapNearest, Linear)` y `sceGuTexLevelMode(Auto, 0.0)` si `Diag.bilineal`.

- [ ] **Paso 1:** ampliar `comprobar_mapa.py` con `<e00_mapa_tex.bin>`: versión 2, cada nivel dentro del archivo,
  tamaños mitad del anterior, índices < colores. Sobre el archivo actual → FALLA "versión 1".
- [ ] **Paso 2:** exportador Python con mipmaps → `comprobar_mapa.py` OK; texturas ≤ 1,2 MB.
- [ ] **Paso 3:** lo mismo en C#; mismos bytes; huellas regeneradas (75, 0 distintos).
- [ ] **Paso 4:** `texpack.rs` y `escenario.rs`; compilar; PPSSPP: el HUD, el aura y el cielo se ven igual (BT3T
  v1) y el terreno lejano sin parpadeo de texturas. Con el `e00_mapa_tex.bin` viejo (v1) el terreno se ve sin
  mipmaps (no falla).
- [ ] **Paso 5: PUNTO DE CONTROL (usuario).** Foto en la PSP real; anotar en `MAPA.md`. Si hay 60 FPS, fin (se omite
  la tarea 7); si no, la tarea 7 o, si la foto apunta a otra cosa, hablar con el usuario (oclusión o anillo como
  cilindro, diseño §5.8 punto 4).

### Tarea 7 (solo si la tarea 6 no llega a 60 FPS): vértices de 16 bytes

**Archivos:** `export_psp_mapa.py`, `BT3Extractor.cs`, `huellas.txt`, `comprobar_mapa.py`, `escenario.rs`, docs.

**Interfaces:**
- `e<NN>_mapa.bin` versión 4: el lote gana u8 `tipo` (0 = vértice de 24 B como hoy; 1 = 16 B: u16 u, v; u32 color;
  s16 x, y, z; u16 0) en el byte `_p` y su escala/desplazamiento de u v (`f32 su, sv, ou, ov`, el lote pasa a 56 B).
  Posición s16 = `round((p - centro de la tesela) / escala × 32767)`, `escala` = radio de la tesela (en la tesela:
  usa el campo libre `u32 0` como f32 escala). u v en 16 bits solo si el error de cuantizar es ≤ 1/16 de texel en
  la textura del lote; si no, ese lote va con `tipo` 0.
- Port: cada lista de tesela empieza con su matriz de modelo (centro + escala, `sceGuSetMatrix(Model)`) y cada lote
  tipo 1 con su `TexScale`/`TexOffset` (u16 se lee como `q / 32768`: `TexScale = su × 32768`); tras las listas,
  modelo identidad y `TexScale(1, 1)`/`TexOffset(0, 0)` antes del camino de la CPU, que decodifica con la misma
  escala; las piezas recortadas siguen en flotante y en coordenadas del mundo.

- [ ] **Paso 1:** `comprobar_mapa.py`: versión 4, error de cuantizar posición ≤ 1 cm y de u v ≤ 1/16 de texel → FALLA
  sobre la v3.
- [ ] **Paso 2:** Python → comprobador OK; `e00_mapa.bin` un ~30 % menor.
- [ ] **Paso 3:** C# → mismos bytes; huellas.
- [ ] **Paso 4:** port; compilar; PPSSPP con las capturas de la tarea 5 → misma imagen (comparar a ojo con las de
  la tarea 5).
- [ ] **Paso 5: PUNTO DE CONTROL (usuario).** Foto en la PSP real; anotar en `MAPA.md` y `CAMBIOS.md`.
