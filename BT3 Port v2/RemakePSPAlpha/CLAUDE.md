# Instrucciones para Claude (y cualquier agente) en este proyecto

Antes de tocar nada, lee **`00_IMPORTANTE_LEER_ANTES_DE_FUSIONAR.md`** (del equipo de efectos y escenario, UPDATE 3) y
`REGLAS_DEL_PROYECTO.md`. Son obligatorias. Lo esencial:

1. **Zonas protegidas (no se editan, no se reformatean, no se mueven, no se "limpian")**: `Logic/src/efectos/`
   entera; `Logic/src/graficos/aura.rs`, `carga.rs`, `ptcl.rs`, `texpack.rs`, `escenario.rs`, `cielo.rs`;
   `Logic/src/combate/colision.rs` (colisiones con el escenario); sus exportadores de `Scripts/extraccion/` (efectos,
   carga, interfaz, mapa, cielo, colisión, simplificar / tiras / árboles / mipmaps del mapa, `colision_ref.py` y sus
   `test_*.py`); `Docs/escenarios/`; `Docs/habilidades/EFECTOS_*.md` y `KI_REPRESENTACION_VISUAL.md`. En
   `BT3Extractor.cs` sus funciones `Exportar*` (HudTex, AuraTex, AuraPrm, Mapa, Cielo, Colision, Carga, RanuraEft,
   KbEft, ComunEft) no se cambian: un exportador nuevo se **añade** y las huellas solo cambian para archivos nuevos.
   Si hace falta cambiar algo de esto, no se cambia: se escribe una nota para su equipo.
2. **Optimización del mapa y framerate**: no se toca el LOD / lotes / recorte / árboles del terreno, ni el cielo, ni
   las dos listas del GE (`crate::par()`, `sceGuSync`, `esperar_ge()`), ni el **paso fijo de 60 Hz** de `main.rs`
   (`MAX_PASOS`, `RITMO_JUEGO`, `sceDisplayGetVcount`, `paso_juego` / `paso30`), ni la lectura del mando con
   `sceCtrlPeekBufferPositive`.
3. **Todo lo que cambia el estado del juego va dentro del bucle de pasos de 60 Hz** (una unidad por paso, nunca por
   cuadro dibujado ni con `dt`); lo que solo dibuja va fuera; efectos / HUD / nubes a 30 Hz con `paso_juego` /
   `paso30`. Probar a 60 y a 30 FPS.
4. Los nombres que existen en los dos equipos: `combate/colision.rs` = escenario (protegido);
   `combate/colision_golpe.rs` = pruebas de colisión de los golpes (combate); `combate/contacto.rs` = volúmenes del
   golpe cada cuadro.
5. `BT3Assets/` nunca se comparte, sube ni adjunta. El terreno que usa el juego (`e00_mapa.bin`, `e00_mapa_tex.bin`,
   `e00_arboles.bin`) sale de la cadena de scripts del mapa del equipo de escenario, no de `BT3Extractor.exe` (ver
   la sección "_35 + cámara" de `Docs/port/CAMBIOS.md`).
6. Toda lógica sale del juego original (descompilación + datos del disco) con la fuente anotada; cada cambio va en
   tu propia sección de `Docs/port/CAMBIOS.md` (no se editan las de otros).
