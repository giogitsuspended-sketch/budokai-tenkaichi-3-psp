# Bajar el tiempo del GE: medir con interruptores (diseño)

22-12-2026, escrito por Claude a petición del usuario. Estado: **aprobado por el usuario (22-12-2026)**.

## Objetivo y porqué

El GE marca unos 20 000 µs en la PSP real, unos 50 FPS. Se busca bajarlo lo máximo posible; se entiende que para tener
60 FPS estables, lo que exige menos de 16 700 µs. Meta: **G ≤ 15 000 µs** en una pelea en reposo con escenario, para
dejar margen a los efectos. La cifra de 15 000 es propuesta de Claude, no una petición del usuario.

- **Decidido por el usuario:** la imagen puede cambiar «casi nada» y se trabaja midiendo con interruptores.
- **No se hace:** pantalla de 16 bits, quitar triángulos o simplificar el terreno, LOD 1, cambiar peleadores o colores.
- **Sería un fracaso:** ganar GE perdiendo CPU (el cuadro tarda lo que tarde el más lento de los dos), que vuelvan las
  grietas del terreno, o dejar en el código variantes que no ganan.

## Lo que se sabe

Medidas en la PSP real (`Docs/escenarios/MAPA.md`, `CAMBIOS.md`):

| Medida | Valor |
|---|---|
| Sin escenario, tras `RELLENO_PLAN` | ~13 000 µs |
| Con escenario, mismo día | ~17 400 µs |
| Cielo, antes de `RELLENO_PLAN` | ~3 500 µs |
| Peleadores, base + sombra cel, solo vértices (28 B) | ~3 600 µs, unos 29 000 vértices: ~0,12 µs cada uno |
| Terreno | ~7 600 µs, unos 26 000 índices: ~0,29 µs cada uno |

Después se añadieron la sombra en el suelo, el brillo del sol y el terreno sin LOD 1. No hay medida del GE en la PSP real
de ninguno.

Ya descartado para el terreno: píxeles, número de dibujos, planos de recorte, nivel de mipmap y área fuera de la
pantalla. El vértice de 16 bytes no bajó el GE, pero **seguía leyéndose por índices**.

**Hipótesis principal, sin probar:** cada índice obliga al GE a un acceso suelto a la RAM, y ese acceso es lo caro. Los
peleadores se leen seguidos. La hipótesis explicaría que cambiar el formato no sirviera.

## Enfoques

- **A. Un EBOOT con interruptores, medir y quedarse con lo que gane (elegido por el usuario).** Cuesta dos sesiones en la PSP.
- **B. Hacerlo todo y medir al final.** Una sesión, pero no se sabría qué empeora.
- **C. Solo el terreno.** El cambio más pequeño, pero todo depende de una hipótesis.

## Fase 1: medir

### Interruptores

Por defecto todos dan el dibujo de hoy. Van en una página nueva, «Medir GE», del menú principal.

1. **Lectura del terreno** (`escenario.rs`), se elige al cargar el escenario:
   - `Indices`: la de hoy.
   - `Seguido`: triángulos sueltos sin índices, vértice de hoy (24 B). Solo cambia la forma de leer: prueba la hipótesis.
   - `Seguido16`: sin índices, 16 B por vértice (u, v u16; color 8888; posición s16).

   Se construye en memoria al cargar, desde el `e<NN>_mapa.bin` actual: en esta fase no cambia ningún exportador. El camino
   de la CPU (lo cercano a la cámara) sigue usando la malla original.

   Posición de `Seguido16`: la misma rejilla para todo el escenario, con el origen de cada tesela en un múltiplo del
   paso. Así un vértice compartido por dos teselas redondea igual y no hay grietas. Paso de partida, 1/256 m. Si una
   tesela no cabe en ±32 767 pasos, el escenario entero usa un paso doble. Los triángulos por CPU y los del GE tienen
   que coincidir en los bordes: la CPU usa posiciones redondeadas a la misma rejilla.

   Si no hay memoria, se queda en `Indices` y lo dice `registro.txt`. Coste añadido como mucho: 72 B por triángulo en
   `Seguido` (unos 2,5 MB en el escenario 20) y 48 B en `Seguido16`.
2. **Terreno opaco sin mezcla:** apaga `Blend` en el grupo 2. La prueba de alfa ya solo deja pasar 254 y 255.
3. **Cielo después:** terreno opaco y árboles, luego cielo, luego superficies (agua, lava). El cielo se dibuja con la
   profundidad fija en 0, la más lejana, con prueba y sin escribirla: solo pasa donde no hay nada. Con las capas
   mezcladas del terreno activas se usa el orden de hoy.
4. **Sombra en el suelo** y 5. **brillo del sol:** ya tienen opción; aquí solo se miden.

### Medida automática

Una prueba de `pruebas.txt` (clave nueva `medir_ge = si`), lanzable también desde «Medir GE»:

- Pelea pasiva en reposo, cámara quieta, efectos y HUD normales, **texto de depuración oculto**.
- Por cada variante: 30 cuadros de espera y 120 de medida, con el reloj del brillo del sol y las nubes parados.
- Orden: base, variante, base. La ganancia es la variante contra la media de sus dos bases; si estas difieren más de
  150 µs, la línea se marca como dudosa.
- Las lecturas del terreno exigen recargar el escenario: lo hace la propia prueba, esperando antes al GE.
- `registro.txt` recibe por variante: media y máximo de G, C, FPS, triángulos y RAM libre. También la base con el texto de
  depuración visible y la frecuencia real de CPU y bus (hoy nadie comprueba que el cambio a 333 / 166 MHz funcione).
- Se escribe al acabar cada variante, nunca durante sus 120 cuadros.
- Además de cada una por separado, se miden todas las mejoras juntas.

Escenarios: 0 (referencia), 2 y 20 (muchos triángulos). Duración prevista: unos 5 minutos, y termina con un aviso
en pantalla. El usuario copia el EBOOT y `pruebas.txt`, espera, y devuelve `registro.txt`.

## Fase 2: fijar

- Una mejora se queda si gana **≥ 200 µs de G** en los tres escenarios, C no sube más de 100 µs y la imagen es igual.
- Lo que no gane se borra, junto con su opción. Se conserva «Medir GE» para el futuro.
- Si gana la lectura seguida, el formato pasa a los exportadores: `export_psp_mapa.py` y su prueba. El archivo sustituye a
  la malla con índices donde se pueda, para no gastar las dos copias. `BT3Extractor.cs` no se toca: su terreno ya era
  distinto y no carga.
- Si aún falta para 15 000: sombra del suelo con una malla simplificada por peleador, hecha al exportar. Es el único
  cambio visible permitido y se enseña al usuario en capturas antes de fijarlo.
- Segunda sesión en la PSP: misma prueba más un combate normal. Si no se llega a la meta, se dice y se decide con los
  números delante.

## Comprobaciones

- **Simulador** (`Scripts/simulador_batalla`): conversión de índices a seguido (mismos triángulos y orden), rejilla (dos
  teselas vecinas dan la misma posición en el mundo), escenario que obliga al paso doble, falta de memoria, y el cálculo
  de base / variante / base. Las pruebas actuales siguen en verde.
- **PPSSPP:** capturas con la misma cámara, antes y después, en los escenarios 0, 2, 9, 14 y 20. Horizonte, bordes de los
  árboles, agua y suelo cercano, sin diferencias visibles. PPSSPP **no** decide ninguna ganancia.
- **PSP real:** las dos sesiones.
- Marco de `psp_main_inner` por debajo de 256 KB y búferes grandes en `static` o en la reserva del escenario.

## Reglas del proyecto

- Toca `escenario.rs` y `cielo.rs`, zonas protegidas: el equipo de esas zonas es el propio usuario y la tarea lo pide.
- No se tocan las dos listas del GE, el paso fijo de 60 Hz ni la lectura del mando.
- Copia de seguridad antes de empezar (la carpeta no usa git) y sección propia en `CAMBIOS.md`.

## Decisiones de Claude, a revisar

Meta de 15 000 µs, umbral de 200 µs, escenarios 0 / 2 / 20, 120 cuadros por variante, paso de 1/256 m y conservar
«Medir GE» al final.

## Queda para quien lo construya

Nombres internos, cómo repartir la memoria de las variantes dentro de la reserva del escenario y el aspecto de la página
del menú.
