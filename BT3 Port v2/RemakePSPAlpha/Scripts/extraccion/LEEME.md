# Scripts/extraccion — scripts de extracción de personajes (SLUS-21678)

Todos los scripts del proyecto RemakePSPAlpha, autocontenidos (incluyen `bt3tex.py`, copiado del repositorio).
Requisitos: Python 3 con numpy y Pillow (en WSL).

## Uso: un personaje completo

```sh
sh extraer_personaje.sh <PZS3US1.AFS original> <SLUS_216.78> <carpeta salida> <índice> <nombre> [AFS del disco PSP | -]
```
Hace, en orden: identificación por texto, modelo + texturas + render, datos de combate, animaciones, render de poses
y verificación (`verificacion` + informe dentro de la salida). Usar el AFS **original**: en el del disco PSP el archivo
+9 de cada personaje está reducido.

`sh comparar_extracciones.sh <A> <B> <nombre>`: compara byte a byte dos extracciones del mismo personaje.

## Uso: personaje completo (trajes, variantes dañadas, técnicas y transformaciones)

```sh
python3 extraer_completo.py <PZS3US1.AFS original> <SLUS_216.78> <salida> <índice> <nombre> [--psp <AFS PSP>]
```
Para el personaje y, recursivamente, cada transformación (`<nombre>_t<índice>`): todo lo de `extraer_personaje.sh`,
los trajes 2–4 y las variantes dañadas 1–4 que existan (`modelos/<nombre>/<traje>/`), el archivo de técnicas
(`tecnicas/<nombre>/`, texturas de efectos en PNG + datos en crudo con índice), una hoja con todos los renders
(`verificacion/<nombre>_trajes.png`) y `verificacion/resumen_extraccion.md`.

## Scripts

| Script | Qué hace |
|---|---|
| `afs_list.py` | tabla del AFS, lectura de un archivo por id de juego |
| `chara_names.py`, `chara_strings.py` | identificar el personaje de un índice (texto de comandos) |
| `extract_model.py` | modelo → OBJ/MTL/PNG/JSON (esqueleto, pesos) |
| `extract_anims.py` + `anim_names.py` | animaciones → JSON por movimiento + lista CSV/MD |
| `extract_battle_data.py` | parámetros de combate del personaje + tablas comunes + tablas del ejecutable |
| `render_check.py`, `render_pose.py` | verificación visual de texturas y de animaciones |
| `extraer_completo.py` | orquestador completo (trajes, variantes, técnicas, transformaciones) |
| `inventario_personaje.py` | qué trajes/variantes existen y a qué transforma un personaje |
| `extract_tecnicas.py` | archivo de técnicas (+9) → PNG + crudos + índice |
| `export_psp_model.py` | modelo (cualquier traje/variante, `--traje 0..7`) → formato BT3M para test_1 |
| `export_psp_caras.py` | tablas de la boca y la mandíbula al hablar → `caras.bin` (`<SLUS_216.78> <salida>`) |
| `export_psp_labios.py` | pistas de labios del segundo idioma de voces → `labios.bin` (`<PZS3US1.AFS> <salida>`) |
| `export_psp_voces.py` | espera entre dos voces de combate → `voces.bin` (`<PZS3US1.AFS> <salida>`) |
| `export_psp_formas.py` | altura por traje y labios de la frase de la transformación → `formas.bin` (`<PZS3US1.AFS> <salida>`) |
| `export_psp_brillos.py` | peso del brillo de cada textura de los modelos → `brillos.bin` (`<PZS3US1.AFS> <salida>`) |
| `export_psp_rayos_cuerpo.py` | rayos del cuerpo (SSJ2) → `rayos_cuerpo.bin` (`<PZS3US1.AFS> <salida>`) |
| `export_psp_resplandor.py` | resplandor del movimiento rápido → `resplandor.bin` (`<PZS3US1.AFS> <salida>`) |
| `export_psp_sonido.py` | sonido para la PSP (`_44`): bancos de efectos (común 0x14B, combate 0x14A, escenario 0, voces de los personajes exportados) y música ADX 0x10B16 + n → `snd_*.bin` / `bgm_NNN.adx`, tal cual (`... <PZS3US1.AFS> <PZS3US2.AFS> <assets> [--max N]`) |
| `export_psp_superficies.py` | superficies animadas del escenario: agua, lava y cascadas (`e<NN>_sup.bin`, `e<NN>_sup_tex.bin`; gEftSurf). Los escenarios sin ellas no escriben nada (`... <PZS3US1.AFS> <assets> <escenario>`) |
| `exportar_todo.py` | todo el plantel y todos los escenarios al port (EXPORTAR_TODO, 2026-12-09): cada forma con los exportadores de `exportar_personajes.sh` + su banco de voz, cada escenario con cielo / mapa / colisión; quita lo que no cabe (`limites_psp.py`), escribe `roster.bin`, `escenarios.bin` e `informe_exportacion.md` (`... <PZS3US1.AFS> <assets> [--hilos N] [--charas ..] [--escenarios ..] [--sin-personajes] [--sin-escenarios] [--informe-docs ruta]`). Lo llama `Scripts/exportar_psp/exportar_todo.sh` |
| `plantel.py` | el plantel del selector de personajes del juego (archivo 0x1C1): personajes, formas y nombres |
| `indices_psp.py` | formato de `roster.bin` ("BT3R") y `escenarios.bin` ("BT3E") que lee el port |
| `limites_psp.py` | los límites de memoria del port (`ARENA_*`, `TEC_BUF`, `KB_BUF`, `TOPE_ESCENARIO`) y la reserva de un escenario, iguales a los de `Logic/src` (`test_limites_psp.py` lo comprueba) |
| `informe_efectos.py` | qué efectos de técnicas faltan por exportar por forma → `Docs/port/EFECTOS_FALTANTES.md` (solo lee; no cambia el exportador de efectos) |
| `montaje.py` | junta capturas/renders en una sola imagen (acepta patrones `*`) |
| `verify_all.py` | relectura y contraste con el disco (`... <raíz> <AFS> <AFS PSP o -> <índice>:<nombre> ...`) |
| `probe_*.py` | sondas usadas para descubrir los formatos |

## Prueba de replicabilidad (2026-11-30)

- **Personaje nuevo, índice 0 (Goku Early)**, nunca procesado antes: proceso completo sin cambios en el código de
  formato. 5620 vértices, 3435 triángulos, texturas correctas (símbolo de Kame), 369 animaciones sin problemas,
  verificación 37/37. El archivo de texturas se detectó solo en otro miembro (8 en vez de 9).
- **Índice 1 (Goku Mid) repetido desde esta carpeta**: idéntico byte a byte a la extracción original (OBJ, pesos,
  esqueleto, 44 texturas, 365 movimientos, datos de combate).
- Defecto encontrado y corregido: `extract_battle_data.py` escribía `comun2_flags.json` en la carpeta superior de la
  salida; ahora lo escribe dentro.
- Sección "seam" (vértices de 2 huesos calculados en la CPU, 73 modelos del disco): `export_psp_model.py` la exporta
  desde 2026-12-09 (BT3M v3), y `BT3Extractor.exe` igual; ya no es un límite para el port. El OBJ de
  `extract_model.py` todavía no la lleva (`Docs/reglas_de_extraccion.md` §7).
