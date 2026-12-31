# Transformación SSJ igual a la de PS2 — diseño

Pedido del usuario (10-12-2026): analizar la secuencia de transformación a SSJ en PCSX2 y corregir los efectos visuales
del port que no se ven iguales, capturando al menos 20 fotogramas de la animación (~5 s).

## Intención

La transformación es una secuencia cinemática, no juego en tiempo real: se prioriza el parecido con el original sobre
el coste. El rendimiento solo importa antes y después (regla de 1000 µs de CPU por cuadro); durante los ~5 s de la
transformación se admite más coste de CPU / GE y bajar de 60 FPS.

## Objetivos

- Los mismos efectos que en PS2, en los mismos momentos, con color, tamaño, mezcla y duración parecidos.
- Cada corrección con su fuente del original anotada (descompilación + datos del disco).

## No objetivos

- La animación del cuerpo, la cámara y el cambio de modelo (ya portados).
- Otras transformaciones distintas de Goku (Mid) → SSJ, salvo lo que se corrija de paso en código común.
- Copia exacta al píxel: la PSP no tiene la mezcla de la capa 3 del GS ni la misma resolución.

## Antiobjetivos

- Que algo de esto cueste rendimiento fuera de la transformación (antes / después).
- Tocar el paso fijo de 60 Hz, las dos listas del GE, el LOD del mapa, el cielo o la lectura del mando.

## Enfoques

- **A. Capturar primero y corregir por diferencias** (elegido por el usuario): ≥20 fotogramas en PCSX2 y los mismos
  momentos en PPSSPP; tabla de diferencias por fotograma; corrección de cada una desde su código original, de mayor a
  menor diferencia visible; nueva captura y comparación tras cada corrección.
- B. Portar entero `EftTransform_*` y lo que llama, y comparar al final. Descartado: mucho código a ciegas y los fallos
  aparecen todos juntos.

## Cómo

1. Captura PCSX2 (`C:\Program Files\PCSX2`, control del escritorio): batalla con Goku (Mid), transformación a SSJ,
   ≥20 fotogramas repartidos en ~5 s → `BT3Assets/capturas/ps2_transformacion/NN.png`. Sin cambiar la configuración
   de PCSX2 sin preguntar.
2. Captura PPSSPP de los mismos momentos con `probar_ppsspp.ps1` → `BT3Assets/capturas/psp_transformacion/NN.png`.
3. Tabla de diferencias en este documento (fotograma, qué difiere, fuente probable).
4. Correcciones candidatas (se confirman con la tabla):
   - `ScrWarp`: distorsión de pantalla (copia del cuadro a textura + malla deformada en el GE).
   - `EftStage_SetDrawOn(0)`: ocultar el escenario cuando el original lo oculta.
   - Atributos de los tipos 2 / 3 / 6 y sprite del tipo 5 que faltan.
   - Capa 3 (GS Cd·(1+As)) aproximada en dos pasadas en vez de aditiva simple.
5. Cada corrección: pruebas del simulador (185 + las nuevas donde haya lógica), compilación, captura y entrada en
   `Docs/port/CAMBIOS.md`.

## Queda al constructor

- El orden exacto de las correcciones (según la tabla).
- Cómo aproximar en el GE lo que la PSP no tiene, siempre que solo cueste durante la transformación.

## Diferencias medidas (10-12-2026)

Capturas: `BT3Assets/capturas/ps2_transformacion/crudo/` (PCSX2, 84 fotogramas cada 120 ms desde R3) y
`BT3Assets/capturas/psp_transformacion/` (PPSSPP, desde SELECT). La duración total coincide (~3,6 s).

| Id | PS2 | PSP | Estado |
|----|-----|-----|--------|
| D1 | Rayos finos y suaves, blanco-amarillo, centro muy brillante | Cuñas anaranjadas, centro apagado | Corregido en parte: sobrebrillo del alfa aditivo (CAMBIOS.md). Completado el 22-12-2026: la textura era la reducida del AFS de PSP y faltaba el recorte de los rayos (CAMBIOS.md). |
| D2 | En el blanco, silueta negra del luchador con rayos aditivos encima | Se ve el SSJ a todo color | Corregido: el luchador se dibuja negro (BTL_OBJ_FLAG_COLOR_BLACK), no oculto; las partes de la transformación sobreviven a la recarga de forma. |
| D3 | Escenario casi negro antes del blanco | Escenario verdoso | Resuelto sin cambio propio: medido tras D1 y D2 (fotogramas 5, 8, 11 y 14), el suelo del port queda en RGB 17-43 frente a 24-80 en PS2 y el cielo en 58 frente a 66-79; antes de transformarse, el suelo del port está en 207. El verdoso venía del resplandor débil de D1. Lo que queda más claro en PS2 es el abanico del resplandor, más ancho (D1). |
| D4 | Rayos eléctricos finos blanco-azulados sobre la cara | Barras azules gruesas abajo a la izquierda | Corregido: las barras eran las cadenas (tipo 18); tras los arreglos anteriores ya salían como relámpagos finos, pero violetas. Faltaba el sobrebrillo del GS en su dibujo aditivo (dos pasadas, `alfas_tramo`). Núcleo medido (238, 218, 251) frente a (227, 229, 255) en PS2. |
| D5 | Parpadeo del aura amarilla tras volver | Poca o ninguna | Resuelto sin cambio propio: es el aura de reposo de `BtlFx_UpdateAura` (btl_char_fx.c:608), que solo se enciende con ki ≥ 50 % del máximo. La partida de PS2 tiene la barra de ki llena (5 segmentos); la prueba del port empieza con Ki 40000 de 100000 (0.4). Con el ki cargado a 100000 el port muestra el mismo halo dorado parpadeante en reposo, también tras acabar el modo potenciado (`capturas/psp_transformacion/d5_killeno`). |
| D6 | Fondo verde-amarillo brillante tras el blanco | Parecido, más blanco | Corregido el 22-12-2026: capa 3 multiplicativa y ondas de pantalla (CAMBIOS.md). |
