# ⚠️ MÁXIMA IMPORTANCIA — LEER ANTES DE TOCAR O FUSIONAR NADA ⚠️

**Versión entregada:** RemakePSPAlpha_26 (UPDATE 3, 08-12-2026). Base anterior compartida: RemakePSPAlpha_16 (UPDATE 2).
**EBOOT de referencia:** `RemakePSPAlpha_26_EBOOT.zip` → `EBOOT.PBP`
(SHA-256 `2e431a70da6ec4ff45dcd7cbeaf33ba68b83780a06b7e80e764fb4151dbe3745`).

Este paquete trae el trabajo de **efectos visuales** y **escenario (mapa)** hecho entre el `_17` y el `_26`.
Tu versión trae avances de **combate y técnicas**. La idea es **fusionar las dos sin romper ninguna**.
Las reglas de abajo son obligatorias para ti y para cualquier agente (Claude u otro) que trabaje en tu copia.

---

## 1. ZONAS PROTEGIDAS — NO MODIFICAR

Estas áreas son **nuestro trabajo** (siguen en curso). **No se editan, no se reescriben, no se "limpian", no se
reformatean, no se mueven y no se borran**, aunque parezca que tu versión las mejora o que hay conflicto. Al fusionar,
**de estos archivos se queda siempre la versión de UPDATE 3, tal cual**.

### 1.1 Efectos visuales (ki, aura, Kamehameha, ki blasts, impactos y todo el port de efectos de técnicas)

| Archivo / carpeta | Qué es |
|---|---|
| `Logic/src/efectos/` **(toda la carpeta)** | `emisor.rs`, `linea_tiempo.rs`, `tecnicas.rs`, `kiblast.rs`, `impacto.rs`, `partes/*` (cinta, sprite, animado, rayos, cadena), `dibujo/*` (ptcl, cinta, sprite, animado, rayos, cadena) |
| `Logic/src/graficos/aura.rs` | Aura de ki |
| `Logic/src/graficos/carga.rs` | Aura de carga de ki (EftCharge) |
| `Logic/src/graficos/ptcl.rs` | Partículas |
| `Logic/src/graficos/texpack.rs` | Texturas BT3T (swizzle al cargar) usadas por efectos, HUD y mapa |
| `Scripts/extraccion/export_psp_efectos.py`, `test_export_psp_efectos.py` | Exportador de paquetes de efectos (`c<p>_r<n>.bin`, `c<p>_kb.bin`, `comun_eft.bin`) |
| `Scripts/extraccion/export_psp_carga.py`, `export_psp_interfaz.py` | `c<p>_carga.bin`, `aura_tex.bin`, `aura_prm.bin`, `hud_tex.bin` |
| `Docs/habilidades/EFECTOS_DISENO.md`, `EFECTOS_PLAN.md`, `KI_REPRESENTACION_VISUAL.md` | Diseño y plan del port de efectos |

**Lo que falta por hacer dentro del port de efectos también es nuestro** (no lo empieces tú, aunque tu versión lo
necesite): tareas 13–21 de `Docs/habilidades/EFECTOS_PLAN.md` — tipos de parte 9, 10 y 15; todas las ranuras de
clase 0; clase 2 (`EftShotTech`) y objetos de blast; clase 1 (`EftVolley`) y su puntería; Ultimates de golpes
(clase 9, `EftRushShot`); aura de carga completa (tipos 9/16, 18, 14 y la ráfaga); chispas de golpe cuerpo a cuerpo
y polvo de suelo. Si tu técnica nueva necesita un efecto, **déjala sin efecto (o con el sustituto) y avísanos**.

### 1.2 Mapa / escenario y la forma en que se muestra

| Archivo / carpeta | Qué es |
|---|---|
| `Logic/src/graficos/escenario.rs` | Terreno del Yermo: LOD, lotes, recorte, árboles |
| `Logic/src/graficos/cielo.rs` | Cielo y nubes |
| `Logic/src/combate/colision.rs` | Colisiones con el escenario (suelo, paredes, límites) |
| `Scripts/extraccion/export_psp_mapa.py`, `export_psp_cielo.py`, `export_psp_colision.py`, `simplificar_mapa.py`, `tiras_mapa.py`, `arboles_mapa.py`, `mipmaps_psp.py`, `comprobar_mapa.py`, `colision_ref.py` y sus `test_*.py` | Exportadores del escenario |
| `Docs/escenarios/` **(toda la carpeta)** | MAPA, CIELO, LOD, COLISIONES |

### 1.3 Partes compartidas que NO se pueden alterar

- **`Scripts/extractor_windows/BT3Extractor.cs` / `.exe` y `huellas.txt`**: las funciones `ExportarHudTex`,
  `ExportarAuraTex`, `ExportarAuraPrm`, `ExportarMapa`, `ExportarCielo`, `ExportarColision`, `ExportarCarga`,
  `ExportarRanuraEft`, `ExportarKbEft`, `ExportarComunEft` no se tocan. Si tú añades un exportador, **añade** tu
  función sin cambiar las nuestras y regenera las huellas solo para tus archivos nuevos (la salida de los nuestros
  debe seguir dando el mismo SHA-256).
- **`Logic/src/main.rs`** (archivo compartido; ver sección 2): no se cambian los `static` de efectos y gráficos
  (`LISTAS_GE`, `PAR`, `GE_FIN_T`, `HUD_TEX`, `AURA_TEX`, `AURA_PRM`, `CARGA_BUF`, `CARGA_J`, `PARTES`, `RANURAS`,
  `TEC_BUF`, `KIBLASTS`, `KB_BUF`, `IMPACTOS`, `COMUN_BUF`), los `#[path]` de `efectos/` y `graficos/`, el bucle de
  cuadro con **dos listas del GE** (`crate::par()`, `sceGuSync`, `esperar_ge()`), el **paso fijo de 60 Hz**
  (`MAX_PASOS`, `sceDisplayGetVcount`, `paso_juego` / `paso30`), los bloques de cielo, terreno, aura, carga, ranuras,
  ki blasts e impactos, ni el menú Mapa / Cielo / diagnóstico.
- **`Logic/src/combate/batalla.rs`**: el enganche con los efectos se conserva íntegro: `pub struct EfeTec`
  (`Batalla::efe`), los disparos de ki blast para el efecto (`efecto`, `serie`), `dibujar_sustituto` y las flags
  0xA7 / 0xA8 (la cola de impactos `tomar_impacto` vive en `efectos/`, protegida). Tu lógica de combate puede cambiar alrededor, pero **estos campos y llamadas siguen
  existiendo y con el mismo significado**.
- **`Logic/src/animacion/anim.rs`**: `atributos(mov, f0, f1)`, `nodo_pos` y `nodo_pos_rival` los usan los efectos
  (línea de tiempo y huecos de nodos). No cambies su firma ni su significado.
- **`Scripts/simulador_batalla/`**: las pruebas de efectos (≈ 76) deben seguir pasando: `cargo test -p sim --release`.

> Si para tu trabajo **necesitas** cambiar algo de la lista anterior: **no lo hagas**. Escríbelo en una nota
> (archivo, motivo, cambio propuesto) y nos lo pasas; lo integramos nosotros.

---

## 2. CUIDADO CON LAS ANIMACIONES: FRAMERATE VARIABLE + TIEMPO REAL

Esta versión **ya no va "un paso por cuadro dibujado"**. Así debe seguir siendo en el futuro:

- El dibujo va a **framerate variable** (triple búfer, entre 30 y 60 FPS según la carga del GE).
- La **lógica** (entrada, batalla, rival, cámara, **animaciones**) va a **paso fijo de 60 Hz**: en cada cuadro se
  ejecutan `pasos = vblanks desde el cuadro anterior` (1 a 60 FPS, 2 a 30 FPS, tope `MAX_PASOS = 2`) dentro de
  `for _ in 0..pasos { ... }` en `main.rs`. Por eso el juego y las animaciones van a **velocidad real** aunque bajen
  los FPS.
- **Animación**: 1 fotograma de animación por paso de 60 Hz (`RITMO_JUEGO = 1.0`, `BtlMove_ResetAnimStep` del juego:
  2 fotogramas por actualización de 30 Hz). Entre fotogramas se interpola al dibujar.
- **Efectos / aura / nubes / HUD** van a **30 Hz** con `paso_juego` / `paso30` (exactamente un paso de 30 Hz cada
  dos de 60).

Reglas al fusionar tu código de combate y técnicas:

1. **Todo lo que avance el estado del juego** (fotograma de animación, temporizadores, velocidades, ki, vida,
   cooldowns, contadores de acción) va **dentro del bucle de pasos de 60 Hz** y avanza **una unidad por paso**.
   **Nunca** por cuadro dibujado, ni con un contador de cuadros, ni con `dt` medido del reloj.
2. Si tu versión avanzaba animaciones o temporizadores **una vez por cuadro dibujado** (fuera del bucle de pasos),
   **muévelo dentro del bucle**; si no, a 30 FPS irá a la mitad de velocidad.
3. Si tu versión usa `fotograma += 0.5`, `RITMO = 0.5` o similar: el valor correcto es **1.0 por paso de 60 Hz**
   (ver `Docs/port/CAMBIOS.md`, `_02`, "Velocidad de animación").
4. **No cambies `MAX_PASOS`, `RITMO_JUEGO` ni la forma de contar los pasos** (`sceDisplayGetVcount`), y no vuelvas a
   leer el mando con `sceCtrlReadBufferPositive` (bloquea hasta el vblank; se usa `sceCtrlPeekBufferPositive`).
5. Lo que solo **dibuja** (sin cambiar estado) va **fuera** del bucle de pasos, en la parte 3D / 2D del cuadro.
6. Los eventos de animación que disparan efectos se leen con `anim::atributos(mov, f0, f1)` sobre el intervalo
   (f0, f1] recorrido en el paso: si tu código salta fotogramas o los reinicia, **no se pierden ni se duplican
   eventos** solo si se respeta ese intervalo.
7. Prueba siempre **a 60 y a 30 FPS** (en PPSSPP se fuerza bajada activando la carga de ki / el Kamehameha): la misma
   animación debe durar lo mismo en segundos en los dos casos.

---

## 3. OTRAS REGLAS QUE SIGUEN VIGENTES (resumen; detalle en `REGLAS_DEL_PROYECTO.md`)

- **`BT3Assets/` nunca se comparte** (ni se sube, ni se comprime, ni se adjunta). Por eso este paquete **no** trae
  la carpeta `assets/`: genérala tú con `Scripts/extractor_windows/BT3Extractor.exe` y tu `PZS3US1.AFS`.
  Esta versión exporta **109 archivos** (antes 54 / 73 / 75; los textos antiguos de `INSTRUCCIONES.txt` y de
  `REGLAS_DEL_PROYECTO.md` aún dicen 73 / 75) y deben salir **0 distintos de las huellas**.
- **Rendimiento**: CPU del cuadro ≤ 1000 µs fuera de técnicas. Mientras se lanza una habilidad se acepta un mínimo
  de **30 FPS** (decisión del dueño del proyecto). Lo grande va en `static`, nunca como local de `psp_main_inner`
  (pila de 256 KB: un marco grande da pantalla negra en la PSP real aunque PPSSPP vaya bien).
- **FPU**: no quites `desactivar_excepciones_fpu()`; en la PSP real una división flotante por 0 cuelga la consola.
- Toda lógica nueva sale del juego original (descompilación + datos del disco) con la fuente anotada en el código.
- Cambios documentados en `Docs/port/CAMBIOS.md` (añade **tu** sección; no edites las nuestras).

---

## 4. CÓMO FUSIONAR (pasos recomendados)

1. Haz una copia de seguridad completa de tu versión antes de empezar.
2. Parte de **esta** carpeta (UPDATE 3) como base.
3. Copia encima **solo tus archivos de combate y técnicas** (`combate/batalla.rs`, `combate/rival.rs`,
   `camara/`, `interfaz/menu.rs`, tus scripts y docs nuevos...). **Nunca** copies encima los archivos de la
   sección 1.
4. En los archivos compartidos (`main.rs`, `batalla.rs`, `anim.rs`, `menu.rs`, `BT3Extractor.cs`) fusiona **a mano**,
   bloque por bloque, conservando todo lo listado en 1.3 y aplicando las reglas de la sección 2.
5. Compila (`sh Logic/build.sh` en WSL), pasa el simulador (`cargo test -p sim --release` en
   `Scripts/simulador_batalla`) y, si cambiaste exportadores, el extractor (109 archivos, 0 distintos + los tuyos).
6. Prueba en PPSSPP **y** en la PSP real: carga de ki, aura, Kamehameha de Goku (Mid), ki blasts con su impacto,
   el Yermo (cielo, terreno, colisiones) y tus técnicas nuevas, a 60 y a 30 FPS.
7. Si algo de efectos o del mapa se ve distinto al EBOOT de referencia de UPDATE 3, **es un fallo de la fusión**:
   no lo arregles tocando nuestros archivos; revisa tu parte o avísanos.

Contenido de UPDATE 3:
- `RemakePSPAlpha_26_EBOOT.zip` → solo `EBOOT.PBP` (necesita la carpeta `assets/` generada por ti al lado).
- `RemakePSPAlpha_26.zip` → código (`Logic/`), scripts (`Scripts/`), documentación (`Docs/`) y reglas; sin
  `BT3Assets/` ni carpetas de compilación.

---

## 5. ARCHIVOS EJECUTABLES QUITADOS DE ESTE PAQUETE

Para que el navegador y el correo no marquen el zip como sospechoso, **no se incluyen** ejecutables ni scripts de
Windows. Se quitaron:

- `Scripts/extractor_windows/BT3Extractor.exe`: el extractor. **Su código sí viene** (`BT3Extractor.cs`).
- `Scripts/extractor_windows/compilar.bat`: el script que compila el extractor.
- `Logic/herramientas/probar_ppsspp.ps1`: la prueba automática en PPSSPP. Si ya la tienes en tu versión, sigue
  valiendo; si no, pídenosla.

Cómo obtener `BT3Extractor.exe` (usa el compilador de C# que ya trae Windows; no hay que instalar nada). En
PowerShell, dentro de `Scripts\extractor_windows\`:

```
& "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /optimize+ /target:exe /platform:x64 /out:BT3Extractor.exe /r:System.Windows.Forms.dll BT3Extractor.cs
```

Después: `BT3Extractor.exe --afs "C:\ruta\PZS3US1.AFS"` → 109 archivos, **0 distintos de `huellas.txt`**.
Donde la documentación diga `compilar.bat`, usa este comando.
