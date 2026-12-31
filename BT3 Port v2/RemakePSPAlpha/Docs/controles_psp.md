# Controles PSP — reasignación desde PS2 (especificación del proyecto)

Esta es la asignación oficial del proyecto. La aplican el test de batalla (`Logic/src/main.rs`, bloque
`en_batalla`, y `Logic/src/combate/batalla.rs`) y la columna "PSP" de `listas_comandos/` (`extract_comandos.py`).

| PS2 | PSP | Función |
|---|---|---|
| L2 | **L** | cargar ki (mantener) y modificador de técnicas: `L2 + [dir] + botón` → `L + [dir] + botón` (`L + ○` / `L + ↑ + ○` habilidades Blast 1, entradas 113 / 114) |
| R1 / R2 | **Cruceta ↑ / ↓** | ↑ en el suelo = salto; en vuelo subir / bajar; `L` + pulsar ↑ / ↓ = subida / bajada rápida (en PS2, doble toque de R1 / R2) |
| L1 (+ stick derecho) | **R** | fijar / alternar objetivo; la cámara pasa a ser automática (sin control manual) |
| R3 | **SELECT** | transformaciones y fusiones: `SELECT` solo = transformación secuencial; `[dir] + SELECT` = una concreta o fusión; `↓ + SELECT` = volver a la forma base |
| SELECT | **SELECT + cruceta ← / →** | distancia de la cámara: tres, y vuelta a la primera (`ChrCam_UpdateInput`). SELECT solo es R3: con la cruceta de lado, esa pulsación no transforma |
| L3 | — | sin uso en PSP. **Descartado**: las órdenes al compañero (cruceta ← / →) venían de Tag Team; Budokai Tenkaichi 3 no tiene combates por parejas |
| □ △ ○ × | **□ △ ○ ×** | sin cambios: ataque físico, ki / remates, guardia / evasión, impulso / dash, con la misma lógica de combos (toques, mantener 6 actualizaciones —□ golpe cargado, △ ki blast cargado—, dobles toques: ver `port/CONTROL_BATALLA.md`) |
| girar el stick en un choque | **girar el stick**, o **□** seguido si se elige en los ajustes de la PSP | choques de golpes y de rayos |
| L2 + × | **L + ×** | dash dragón (con dirección) / dash dirigido al rival (sin dirección, objetivo fijado); otra vez sin dirección durante el dirigido: dash circular a su espalda |
| Stick izquierdo | **Stick** | movimiento |
| START | **START** | (test_1) volver al menú |

## Equivalencias del código del juego (para reconstruir el comportamiento)

| Entrada del juego (`btl_input.h`) | PS2 | PSP |
|---|---|---|
| `BTLB_CHARGE` (0x200) | L2 | L |
| `BTLB_ASCEND` (0x800), doble toque = subida rápida (cond. 15) | R1 | Cruceta ↑; `L + ↑` = subida rápida (acción 0x17) |
| `BTLB_DESCEND` (0x1000), doble toque = bajada rápida (cond. 17) | R2 | Cruceta ↓; `L + ↓` = bajada rápida (acción 0x18) |
| `BTLB_LOCKON` (0x4000) | L1 | R |
| `BTLB_R3` (0x2000), condiciones 99..106 | R3 | SELECT |
| `BTLB_L3R3` (0x8000), condición 107 (relevo) | L3 + R3 | sin asignar (el relevo no está en el test) |
| `BTLC_DASH_CHARGE_P` (DASH pulsado con CHARGE), condiciones 20 / 21 | L2 + × | L + × |
| `BTLB_GUARD` / `DASH` / `BLAST` / `RUSH` | ○ / × / △ / □ | igual |

Nota: en PSP la cruceta ↑ / ↓ queda para salto y vuelo y ← / → sin uso; el movimiento es solo con el stick.
