# Plan: errores de "Errores actuales" (10-12-2026)

Fuente: `Errores actuales/1.png`, `2.png`, `3.txt` (del usuario). Referencia visual: PCSX2 (`C:\Program Files\PCSX2`),
capturas en instantes parecidos a las del port en PPSSPP. Toda lógica sale de la descompilación
(`BT3_2026-11-30/repo/src`) con la fuente anotada; cada bloque va en su propia entrada de `Docs/port/CAMBIOS.md`.
Cada bloque se mide en PPSSPP (G / FPS del OSD) y, si toca el dibujo, en la PSP real (regla de CPU ≤ 1000 µs).

## Orden propuesto (de menor a mayor coste, y los de lógica de combate antes que los visuales grandes)

| # | Error | Dónde está en el juego (primera pista) | Tamaño |
|---|-------|-----------------------------------------|--------|
| 1 | Alternancia de brillo de las barras de ki y el número del HUD | `battle/hud_e_b.c` (parpadeo) | pequeño |
| 2 | Cerca de la cámara el peleador pasa a color plano translúcido con contorno | `ObjDraw_AddClutPass` (dim / fade de distancia, sys/gfxm_d_c.c), `BtlObjFade_*` (battle/bobj_a.c) | medio |
| 3 | Al volver de modo lejano a cercano, el objetivo cercano usa la última dirección vieja (desalineado) | combate/cámara del port; modo lejano / cercano del juego | medio |
| 4 | Habilidad de rayo: el rival se dibuja encima del resplandor (orden z) | orden de dibujo de efectos vs peleadores (main.rs) | pequeño |
| 5 | Habilidad: falta el oscurecimiento de la pantalla | luz / color de escena durante la técnica | medio |
| 6 | Habilidad: el port mueve la cámara al frente; el juego, en algunas técnicas, la deja quieta | flags de la técnica (BtlSuper_GetFlags) y cámara de técnica | medio |
| 7 | Rayo con golpes múltiples y largo recalculado (puede atravesar si el rival ya no está) | lógica del rayo (battle/btl_act_*, efectos/tecnicas.rs) | grande |
| 8 | Sombra en el suelo | `ObjShadow_*` (sys/gfxm_e_b.c): en el juego, modelo visto desde arriba en página 256x256 proyectado en el escenario. En la PSP: proyección plana del modelo en color plano con stencil (o un modelo de pocos polígonos) | medio-grande |
| 9 | Brillo (glare / bloom) según hacia dónde mira la cámara respecto al sol | `gStgGlare` (sys/gfxm_a.c, battle/stg_c.c) | medio-grande |
| 10 | Efectos de la secuencia de transformación (destello, pantalla blanca, rayos) | secuencia de transformación (btl_seq.c / efectos) | grande |
| 11 | Efectos y técnicas que faltan (líneas de velocidad, ki al desplazarse, rayos, carga completa, distorsión de Max Power, Genkidama, Makankosappo…) | `Docs/habilidades/EFECTOS_PLAN.md` tareas 13-21 | muy grande: plan propio |

## Cómo se trabaja cada bloque

1. Capturar en PCSX2 y en PPSSPP el mismo momento.
2. Leer la función del juego y anotar la fuente.
3. Prueba de la pieza pura (simulador `cargo test -p sim --release`), luego el cambio.
4. Comparar capturas y medir G / FPS; anotar en `CAMBIOS.md`.

El 11 es otro proyecto: se planifica aparte cuando acaben los 1-10.
