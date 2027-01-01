> ⚠️ **ANTES DE NADA lee [00_IMPORTANTE_LEER_ANTES_DE_FUSIONAR.md](00_IMPORTANTE_LEER_ANTES_DE_FUSIONAR.md)**: efectos visuales (ki, aura,
> Kamehameha, port de efectos de técnicas) y el mapa **no se modifican**; reglas de animación a 60 Hz fijo.

# Dragon Ball Z: Budokai Tenkaichi 3 Definitive — RemakePSPAlpha, el combate (port nativo en desarrollo)

Port nativo para PSP (Rust + rust-psp) de la lógica de combate de *Dragon Ball Z: Budokai Tenkaichi 3* (PS2 USA,
SLUS-21678), reconstruida a partir de la descompilación del juego y de los datos del disco original del jugador.
En la PSP se instala como **BudokaiTenkaichi 3 Dev** (`ms0:/PSP/GAME/BudokaiTenkaichi 3 Dev/`).

**Antes de empezar lee [REGLAS_DEL_PROYECTO.md](REGLAS_DEL_PROYECTO.md)** e
[INSTRUCCIONES.txt](INSTRUCCIONES.txt) (paso a paso en texto plano).

| Carpeta | Contenido |
|---|---|
| [`Logic/`](Logic/) | El código del port. `src/combate`, `src/camara`, `src/animacion`, `src/graficos`, `src/interfaz`; `build.sh`; `herramientas/probar_ppsspp.ps1` |
| [`Scripts/`](Scripts/) | Extracción: `extraccion/` (Python, WSL), `exportar_psp/`, `extractor_windows/BT3Extractor.exe` |
| `BT3Assets/` | Lo extraído del juego (local, **no se comparte**; lo genera cada desarrollador) |
| [`Docs/`](Docs/) | Reglas de extracción, controles PSP, investigación del juego, notas del port |

Arranque rápido:
1. `Scripts/extractor_windows/BT3Extractor.exe` → elige tu `PZS3US1.AFS` → 124 archivos OK en `BT3Assets/psp/assets`.
2. `sh Logic/build.sh` (WSL) → `BT3Assets/psp/EBOOT.PBP`.
3. Copia `BT3Assets/psp/` a la PSP o pruébalo en PPSSPP.

Documentos principales: [controles](Docs/controles_psp.md), [control de batalla](Docs/port/CONTROL_BATALLA.md),
[reglas de extracción](Docs/reglas_de_extraccion.md), [datos extraídos](Docs/datos_extraidos.md),
[cámara](Docs/camara/COMPORTAMIENTO_CAMARA.md), [habilidades](Docs/habilidades/LANZAMIENTO_HABILIDADES.md),
[lógica del jugador](Docs/logica_jugador/LOGICA_JUGADOR.md), [posibles implementaciones](Docs/Posibles%20Implementaciones.md).
