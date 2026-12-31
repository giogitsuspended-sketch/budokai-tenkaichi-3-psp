# Peleadores en tiras de triángulos: diseño (etapa 1, al cargar)

Escrito por Claude (equipo de escenarios), pedido del usuario del 2026-12-10.

## Por qué

En la PSP real el GE tarda ~17 ms por cuadro solo con los dos peleadores (fotos del usuario: sin escenario G 17381 µs,
58 FPS; todo activo G 22077 µs, 45 FPS). El PS2 guarda cada peleador en tiras (cada vértice nuevo = un triángulo);
`Scripts/extraccion/export_psp_model.py` (líneas 116-127, y su copia en `BT3Extractor.cs`) las desenrolla en
triángulos sueltos: 3 vértices de 28 B (2 pesos f32, uv f32, posición f32) por triángulo, más la pasada de la sombra
(BT3S, 32 B por vértice) con los mismos. Volver a tiras da los mismos triángulos con ~1 vértice por triángulo.

## Objetivo

- Bajar el tiempo del GE de los peleadores (base + sombra) sin ningún cambio visible: mismos triángulos, mismos
  vértices, misma piel.
- No-objetivos: vértices de 16 bits y pesos de 8 bits (paso siguiente, tras medir); escenario, efectos, HUD, CPU.
- Anti-objetivo: cualquier diferencia en pantalla, o un modelo que deje de cargar.

## Enfoques

1. **Convertir al cargar, en la PSP (elegido para esta etapa).** Sin reexportar ni cambiar huellas; sirve para medir.
2. **Exportador (Python + C#) con BT3M v4 en tiras.** Elegido como destino: el usuario quiere, si la etapa 1 funciona
   en la PSP, pasar a este y **quitar** la conversión al cargar (hacen lo mismo; mejor desde el exportador).

## Diseño de la etapa 1

- Función pura `tiras::de_lista` (archivo nuevo `Logic/src/graficos/tiras.rs`, probada en el simulador): recibe los
  vértices de un lote (lista de triángulos, tamaño de vértice como parámetro) y devuelve los índices de los vértices de
  una tira única: reconstruye cada tira del exportador (el triángulo i+1 comparte dos vértices con el i; los impares
  van con los dos primeros cambiados) y une tiras seguidas repitiendo el último y el primer vértice (triángulos
  degenerados, que el GE no pinta). El culling está apagado (`main.rs` 633), así que el sentido de giro no importa.
- Al cargar (`modelo::cargar`, tras validar y tras cargar el BT3S): por cada lote, si la tira tiene menos vértices que
  la lista y cabe en el búfer de trabajo, se reescriben en su sitio los vértices del lote (28 B) y los de su sombra
  (32 B, mismo orden de índices), y su número en las dos tablas (BT3M y BT3S); un bit por lote dice "tira". Si no,
  el lote queda como lista. Las esferas del contorno se calculan antes (mismo conjunto de vértices).
- Dibujo: `GuPrimitive::TriangleStrip` en los lotes con el bit, `Triangles` en el resto; igual en la pasada de la
  sombra. La seam no cambia (ya va indexada).
- Coste: unos ms más al cargar un personaje; nada por cuadro.

## Comprobación

- Simulador: la tira reconstruida da exactamente el mismo conjunto de triángulos que la lista (como conjuntos de
  vértices), con uniones degeneradas; lista sin tiras (triángulos sueltos) no crece.
- PPSSPP: capturas iguales a las de antes (jugador y rival, sombra y contorno); registro con vértices antes / después.
- PSP real (el usuario): G y FPS en la misma pelea que las fotos de hoy.

## Lo que queda al constructor

Tamaño del búfer de trabajo, dónde guardar el bit por lote, y el formato exacto del BT3M v4 de la etapa 2.
