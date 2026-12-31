# Optimizar sin cambiar la pelea (28-12-2026, escrito por Claude)

Para quien se ponga a optimizar. Las repeticiones y la partida de dos consolas funcionan volviendo a pelear con los mismos botones: si una sola cuenta de la pelea sale distinta, se separan.

## 1. Lo que se puede cambiar sin miedo

Lo que solo se ve o se oye:

- El dibujo del escenario, el cielo, las sombras y los objetos: distancias, LOD, lotes y recorte.
- Las partículas y demás partes de los efectos (`efectos/partes/`, `efectos/dibujo/`, `graficos/ptcl.rs`): menos cantidad o más simples. Su azar ya va aparte del de los disparos.
- Los efectos que solo adornan: impactos, polvo, aura, agua, tiempo, líneas, tinte y resplandor.
- El HUD, las letras y las texturas.
- El contorno y el cel shading, el orden de dibujo y las listas del GE.
- El sonido y las lecturas de la tarjeta. La espera de un modelo ya se graba, así que leer antes o después no rompe nada.
- La memoria y dónde está cada cosa.

## 2. Lo que tiene que dar exactamente lo mismo

Todo lo que corre dentro del paso de 60 Hz:

- `combate/batalla.rs`, `rival.rs`, `cpu.rs`, `colision.rs`, `agua.rs`, `cola.rs` e `ia/`.
- **Los disparos, aunque estén en `efectos/`**: `tecnicas.rs`, `volea.rs`, `clases.rs`, `kiblast.rs` y `kb_sueltos.rs` llevan los proyectiles que golpean. También `linea_tiempo.rs` y los emisores (`emisor.rs`) de los
  que salen: el emisor tiene que seguir dando su paso, aunque no se dibuje.
- Las posiciones de los huesos que miran los golpes, los agarres y los disparos.
- El orden de las llamadas al azar de la pelea y al de los disparos (`Partes::azar_tiro`).
- La cámara del jugador, porque la palanca se lee respecto a ella.

Se puede hacer más rápido si el resultado sale igual hasta el último bit. Tres trampas:

- Cambiar una cuenta por su versión del VFPU, o reordenar sumas, cambia el último bit.
- Calcular la pose menos veces cambia dónde están los puños cuando se mira el golpe.
- El resultado no puede depender de los FPS, del reloj ni de lo que se vea en pantalla.

## 3. Cómo saber si se ha roto algo

1. Graba una pelea con la compilación de antes y guárdala desde el menú de resultado.
2. Cambia solo `COMBATE.PBP` por el nuevo y mira la misma repetición.
3. Al acabar, `registro.txt` dice «igual» o «SEPARADA». Se compara cada 32 pasos.
4. Hazlo con una pelea larga y con más de un personaje, y también a 30 FPS.
5. El simulador tiene que seguir en 593 de 593: en `Scripts/simulador_batalla`, `RUSTC_BOOTSTRAP=1 cargo test --release -- --test-threads=1`.

Si el cambio altera la pelea a propósito, las repeticiones viejas saldrán separadas y es normal.

## 4. Dónde se va el tiempo

Medias en µs, en **PPSSPP**. No son los tiempos de una PSP: sirven para comparar unas con otras. Un cuadro a 60 FPS son 16 667 µs.

| Escenario | Dibujar el mapa | Poses | CPU, total | GE | Triángulos del mapa | Memoria libre |
|---|---|---|---|---|---|---|
| Wasteland | 874 | 1046 | 4987 | 3831 | 4413 | 3161 KB |
| City Ruins | 1582 | 962 | 5295 | 3891 | 4240 | 2469 KB |
| Kami's Lookout | 1008 | 895 | 4875 | 3861 | 5253 | 2541 KB |
| King's Castle | 1499 | 927 | 5222 | 4896 | 10505 | 2550 KB |
| **Glacier** | **2530** | 978 | **6543** | 4336 | 7005 | 3138 KB |

- Cargar ki en Wasteland: 684 µs más de efectos.
- Android #19 contra Super Buu en City Ruins: 7078 µs de CPU, el peor caso medido aquí.

## 5. Por dónde empezar

1. **Medir en la PSP real.** Lo primero, con «Mostrar Debug» y la tabla de `GUION_PSP_REAL.md`. Sin eso no se sabe si manda la CPU, el GE o la memoria.
2. **Glacier**: es donde más cuesta el mapa.
3. **Las poses**, cerca de 1 ms en todos. Está dentro de lo que no puede cambiar de resultado (punto 2).
4. **Los efectos nuevos**: tipo de parte 15, técnicas de golpes, nieve y burbujas. No se ha medido lo que cuesta cada uno.
5. **La memoria**: quedan entre 2,4 y 3,1 MB en un duelo de uno contra uno. Falta medir cinco contra cinco.
6. **En el menú**, el visor de personajes y el dragón: usan un búfer de profundidad que quita sitio a la caché de texturas.

`main.rs`: el bucle principal está al límite del salto de MIPS. Lo nuevo va en funciones con `#[inline(never)]`.
