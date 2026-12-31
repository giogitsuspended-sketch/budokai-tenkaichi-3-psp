# Reglas del proyecto (RemakePSPAlpha)

Léelas antes de tocar nada. Son obligatorias para cualquier desarrollador (persona o agente).

**Antes, `00_IMPORTANTE_LEER_ANTES_DE_FUSIONAR.md`** (raíz): las zonas protegidas del amigo (efectos, aura, carga,
escenario, cielo, colisiones con el escenario y sus exportadores) no se tocan, y todo lo que avance el estado del juego
va dentro del bucle de pasos de 60 Hz de `main.rs` (framerate variable). Si algo de eso hace falta cambiarlo, se le
pasa una nota en vez de cambiarlo.

## 1. Estructura: cada cosa en su carpeta

| Carpeta | Qué va | ¿Se comparte? |
|---|---|---|
| `Logic/` | **Todo el código del port** (Rust, rust-psp). `Logic/src/` separado por elemento del juego: `combate/`, `camara/`, `animacion/`, `graficos/`, `interfaz/`, y `main.rs`. Herramientas de desarrollo en `Logic/herramientas/` | Sí |
| `Scripts/` | **Todos los scripts de extracción** necesarios para reproducir el proceso: `extraccion/` (Python, WSL), `exportar_psp/` (genera los datos que carga el port), `extractor_windows/` (BT3Extractor.exe y su código), `historico/` (versiones antiguas, solo consulta) | Sí |
| `BT3Assets/` | **Todo lo extraído del juego original**: modelos, texturas, animaciones, datos de combate, listas, cámaras, técnicas, verificaciones, capturas, la copia de la descompilación y `psp/` (la carpeta del juego para la PSP: EBOOT + assets) | **NUNCA** |
| `Docs/` | Documentación propia: reglas de extracción, controles, investigación (cámara, habilidades, lógica del jugador), notas del port | Sí |

Reglas de estructura:
- Código nuevo del port → `Logic/src/<elemento>/`. Si es un elemento nuevo del juego (p. ej. IA, efectos, sonido),
  se crea su subcarpeta y se declara en `main.rs` con `#[path = "<carpeta>/<archivo>.rs"]`.
- Script nuevo que lee el disco → `Scripts/extraccion/` (o `exportar_psp/` si produce datos para el port), con su uso
  y formato documentados en la cabecera.
- Ningún script ni el build escriben fuera de `BT3Assets/` lo que sale del juego. El build deja el EBOOT en
  `BT3Assets/psp/` (junto a los assets que necesita).
- Nada del juego en `Logic/`, `Scripts/` ni `Docs/`: ni bytes del disco, ni texturas, ni tablas copiadas. Las
  huellas SHA-256 (`Scripts/extractor_windows/huellas.txt`) sí pueden compartirse: no contienen datos del juego.

## 2. BT3Assets es del propietario del juego

- `BT3Assets/` contiene datos de *Dragon Ball Z: Budokai Tenkaichi 3*. **No se sube a ningún repositorio, ni se
  comprime para compartir, ni se adjunta.** El `.gitignore` de la raíz la excluye; no lo cambies.
- Cada desarrollador genera su propia `BT3Assets/` desde **su copia legal** del juego (sección 3).
- Lo mismo vale para capturas y vídeos del port con modelos del juego: van a `BT3Assets/capturas/`.

## 3. Primer arranque para un desarrollador nuevo

1. Ten tu volcado de **SLUS-21678** (PS2 USA) y su `PZS3US1.AFS` (1 462 016 000 bytes, 3399 entradas).
2. Ejecuta `Scripts/extractor_windows/BT3Extractor.exe` (doble clic), elige el `PZS3US1.AFS`. Escribe
   `BT3Assets/psp/assets/` (124 archivos) y comprueba cada uno con `huellas.txt`: deben salir **124 OK, 0 distintos**.
   Si sale algo distinto, tu disco no es el de referencia: no sigas.
   (Para recompilar el exe: `Scripts/extractor_windows/compilar.bat`; usa el csc de .NET Framework 4 de Windows.)
3. Compila el port (WSL): `sh Logic/build.sh` (requisitos en `Docs/port/LEEME.md`). El EBOOT queda en
   `BT3Assets/psp/EBOOT.PBP`.
4. Pruébalo en PPSSPP (`Logic/herramientas/probar_ppsspp.ps1`) o copia `BT3Assets/psp/` a
   `ms0:/PSP/GAME/BudokaiTenkaichi 3 Dev/` en la PSP.
5. Para la investigación completa (modelos OBJ/PNG, animaciones JSON, datos de combate...): scripts de
   `Scripts/extraccion/` en WSL, según `Docs/reglas_de_extraccion.md`.

## 4. Método fijo de extracción

- El procedimiento de `Docs/reglas_de_extraccion.md` **no se cambia**: probado en 6 personajes y reproducible byte a
  byte. Si algo falla, se corrige el script dentro del mismo esquema, se documenta en su sección 9 y se repiten sus
  pruebas (automáticas, visuales y en PPSSPP).
- Fuente única: el `PZS3US1.AFS` original del disco de PS2 (nunca el del port de PSP, que tiene datos reducidos) y
  `SLUS_216.78`. Formatos y lógica: la descompilación (`Source/repo`, fuera de este proyecto).
- `BT3Extractor.exe` y `Scripts/exportar_psp/*.sh` deben dar **la misma salida byte a byte**. Si cambias un
  exportador, cambia los dos, compáralos (los 124 archivos idénticos) y regenera `huellas.txt` con
  `BT3Extractor.exe --afs <AFS> --salida <tmp> --generar-huellas`, explicando el motivo en el registro de cambios.

## 5. Fidelidad al juego original

- La lógica del port se toma del juego (descompilación + datos del disco), no se inventa. Cada valor o regla lleva en
  un comentario la función o el dato del que sale (p. ej. `BtlAct_KiBlastHandler`, parámetro +0x80).
- Si algo se simplifica o se supone, se dice en el código y en `Docs/` (sección "No incluido" / "Pendiente").
- Antes de dar algo por hecho: compilar, probar en PPSSPP y mirar las capturas.

## 6. Documentación

- Toda investigación del juego se documenta en `Docs/` (en español, con las fuentes: archivo y función).
- Los cambios de controles se reflejan en `Docs/controles_psp.md` y `Docs/port/CONTROL_BATALLA.md`.

## 7. Rendimiento

- **La CPU del cuadro no pasa de 1000 µs** (campo "CPU" de la tercera línea de depuración). Por encima, los FPS caen
  mucho en la PSP real. Todo lo nuevo se diseña con ese presupuesto, contando lo que ya hay (poses, cielo, HUD...).
  Lo que sea estático se prepara en el exportador o al cargar, no en cada cuadro.
