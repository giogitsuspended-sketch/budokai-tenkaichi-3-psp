# Simulador de la lógica de batalla (PC)

Compila `Logic/src/combate/batalla.rs` y `Logic/src/camara/camara_juego.rs` **tal cual** para el PC (con un
sustituto mínimo de rust-psp en `psp/`) y ejecuta secuencias de botones guionizadas: combo, golpe cargado, andar,
dash, salto, subir / bajar, subida rápida, pasos, agarre, desvanecimiento, remates, patada del dash, ki blast, carga
de ki, dash dragón, dash dirigido y técnicas de rush. Imprime cada cambio de acción o animación con el cuadro, el
fotograma y la posición.

Sirve para comprobar transiciones, ventanas de entrada (toques, mantener 6, dobles toques), velocidades,
aceleraciones y gastos de ki **sin la PSP ni PPSSPP**. No sustituye a la prueba en PPSSPP: aquí no hay animaciones
(las longitudes y los eventos de golpe del simulador son inventados), ni modelo, ni dibujo.

## Uso

Necesita Rust estable (no hace falta el nightly ni rust-psp):

```
cd Scripts/simulador_batalla
cargo run --release                                   # parámetros por defecto (sin archivo)
cargo run --release -- <carpeta con assets/> <pers>   # con assets/c<pers>_param.bin de verdad
cargo run --release -- <carpeta> <pers> salto         # altura del salto cuadro a cuadro
```

`<carpeta con assets/>` es la que contiene la carpeta `assets` del port (por ejemplo `BT3Assets/psp`) y `<pers>` el
número de personaje (`chara`) de una forma del plantel (`assets/roster.bin`, ver `Docs/port/INFORME_EXPORTACION.md`;
sin índice, `PERSONAJES_RESPALDO` de `Logic/src/graficos/modelo.rs`). El simulador solo lee
ese archivo: no copia ni guarda nada de los datos del juego.

## Archivos

| Archivo | Contenido |
|---|---|
| `psp/src/lib.rs` | sustituto de `psp::sys` (sceIoOpen / sceIoRead leen el archivo del disco) y `psp::math` |
| `sim/src/main.rs` | stubs de `anim` y `modelo`, el bucle del simulador y las pruebas guionizadas |
