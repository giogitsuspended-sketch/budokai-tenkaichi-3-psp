# Habilidades por ki y su representación visual (SLUS-21678)

Investigación sobre la descompilación (`Source/repo`). Complementa `LANZAMIENTO_HABILIDADES.md` (entrada, costes y
secuencia de las técnicas). Ficheros citados en `src/battle/`. "(inferido)" = lectura del código, no comprobado.

Unidades: 1 actualización = 1/30 s; ki 0..100000; Max Power 0..30000; blast 100000 por stock.

## 1. Qué gasta ki y cuándo se paga

| Habilidad | Coste | Cuándo se paga |
|---|---|---|
| Ki blast (△) | coste del tipo (registro del miembro 0x13); ×2 con habilidad 0x2A, ÷2 con 0x29 | al entrar en la acción 0xAE/0xAF |
| Blast 2 (L + △ / L + ↑ + △) | `ki` del registro (+0x19C); ÷2 con habilidad 0x2B | al inicio de la técnica, de golpe |
| Ultimate (L + ↓ + △) | `ki` del registro, y exige Max Power | igual |
| Dash libre / dash dirigido / subida-bajada rápida | por actualización (tabla de movimiento / 30); mínimo 1000 para empezar | continuo |
| Paso de esquiva / vanish detrás | 10000 / 20000 (habilidad 0x23 ÷2, 0x24 gratis) | al hacerlo |
| Guardia | ki del defensor por golpe (curva fila 5) | al recibir |
| Skills (Blast 1) | **stocks de blast**, no ki; algunos llevan un cambio de ki como efecto | — |

Recuperación: carga (acción 0x37) = (parámetro/30 + curva + bonus/30) × escala de habilidad, mínimo 200 por
actualización; regeneración pasiva solo por debajo de un nivel por personaje; en el estado **sin ki** (flag 0xBE) se
recupera más rápido y ×4 al machacar botones. A ki lleno con al menos un stock, seguir cargando llena el Max Power
(+0x1C, 30000); al llenarse gasta un stock y empieza el modo potenciado (flag 6).

## 2. Representación en el HUD (`hud_b.c`, nodo 4 en adelante)

Todo lo lee `Hud_PreUpdate` (`hud_a.c`) del estado del luchador; el HUD no escribe nada en la simulación.

- **Barra de ki**: 5 barras de 20000 (14 × 17 px, separadas 8 px). Una barra a medio llenar se recorta desde arriba:
  `filas = (ki % 20000) × 17 / 20000`.
- **Tres capas** por barra:
  1. **ki mostrado con retraso** (sprites 20..24): baja 400 por actualización (606 si el hueco > 20000, 800 si
     > 40000) hasta alcanzar el ki real; si el ki sube, salta al instante. La velocidad elegida se queda (es un máximo) hasta alcanzar el
     ki real. Es lo que se ve "vaciarse" tras pagar una técnica: 60000 de ki → 800 por actualización → 2,5 s.
  2. **ki real** (25..29).
  3. **reserva roja** (15..19): solo en el estado **sin ki** (flag 0xBE); muestra el valor `BtlSide_GetParamUnk2C`
     (inferido: el nivel de ki que hay que recuperar para salir del estado) en rojo latiendo (0,3 s, rojo 0..192,
     alfa 0x40).
- **Luces** sobre las barras (65..69): al completar una barra su luz se enciende y se apaga; con ki > 99999 las
  cinco laten juntas (1 s arriba, 1 s abajo).
- **Max Power**: el mismo dibujo con 5 barras de 6000 (sprites 30..34) y luces propias (70..74, a 0,8 de la
  intensidad del latido) que tapan las de ki. Al entrar: el panel de ki tiembla 8 actualizaciones (amplitud 2) y
  sale el mensaje 1 del panel de combo.
- **Aura del panel** (nodo 10, solo en Max Power y vivo): 10 chispas animadas (rejilla 5 × 2, 46 × 20 px, fotograma
  aleatorio distinto cada actualización y temblor ±5 px) y un destello azul; aparece/desaparece a ±0x10 de alfa por
  actualización. Peculiaridad original: el sprite 62 es a la vez la décima chispa y el destello, así que solo se ven
  nueve.
- **Stock de blast**: dígito 0..7 y barrita de 25 px hacia el siguiente stock; destello al ganar un stock y latido
  con el máximo (entonces la barrita se oculta).
- **Nombre de la técnica**: el panel de combo muestra una línea de texto del guion de técnicas del luchador
  (inferido: el nombre de la técnica que lanza).

## 3. Aura en el personaje (`btl_char_fx.c` → `eft_n.c` / `eft_m.c`)

`BtlFx_UpdateAura` se ejecuta cada actualización:

- **nivel = ki / kiMax; si < 0,5 → 0**. Con nivel > 0 manda "iniciar" y fija el nivel; con 0 manda "parar" (fundido
  de salida que acaba la tarea). O sea: **el aura aparece al tener al menos 2,5 barras de ki** y crece hasta la barra
  llena.
- Fuerzan el nivel: flag de objeto 0x40000 o petición de efecto 0x13 → 1; petición 0x14 → 0 y matar el aura.
  Personajes con el flag de parámetro 0x10 no tienen aura salvo con alguna habilidad de una lista (inferido: los
  androides).
- Petición 7 (cargando ki): inicio de la ráfaga del aura al empezar y fin al terminar; petición 8: pico de la ráfaga
  (vida de las llamas ×1,2). Además 7 mantiene vivo el **efecto de carga** (`EftCharge`, `eft_r.c`) y 8 lo hace
  estallar.
- Qué escala el nivel: velocidad de las llamas `(velocidad del luchador × p2 + p0) × nivel`, **tamaño** `escala ×
  nivel`, y **alfa** de llamas y chispas × nivel. La escala es `altura / 19,35` (mínimo 0,7).
- **Forma**: 50 llamas por personaje que nacen en 10 partes del cuerpo (nodos del modelo) y 18 chispas en 12
  emisores. Las chispas se actualizan pero **nunca se dibujan** (su función de dibujo no tiene llamador: fallo
  original).
- **Color**: el tipo de aura es el byte +3 del parámetro del personaje (habilidades 0x4D.. lo sustituyen; 3 mientras
  el flag 0x40000). Tipos 0..7: una textura y una tabla de colores; **8..10: dos texturas y la segunda tabla
  (aura multicolor)**. Colores 0..255 en el archivo común 1 (inicio, fin con alfa 0, 4 alternativos, 4 de chispa ×2);
  texturas en los archivos comunes 3 (llamas) y 2 (chispas). El mismo tipo fija el preajuste de color del modelo
  (`BtlObj_SetColorPreset`).
- **Rayos en el cuerpo** (`EftBolt`, tipo SSJ2): si las flags de parámetro tienen 4 u 8, siempre activos.
- **Cuándo no se dibuja**: personaje oculto, aura oculta, **durante una técnica o una secuencia de rush**, con el
  brillo de Max Power activo, o la variante 1. Al 30 % de alfa cuando el personaje es el que la cámara hace
  transparente delante.

## 4. Max Power (`BtlFx_UpdatePowerUpLook`, peticiones 4 / 5)

Al empezar (4 nuevo): brillo de power-up (`EftGlow`, partículas de `eft_p_b.c` / `eft_q.c`), **fundido de salida del
aura normal** y modo de color 6 del modelo (tinte). Al terminar (4 acaba) o con 5: brillo apagado, aura vuelve con
fundido de entrada, tinte fuera. Las Blast 2 hacen +20 % de daño en este modo.

## 5. Técnicas y ki blasts en pantalla

- **Al lanzar** una Blast 2 / Ultimate: el ki se descuenta entero (la capa con retraso lo muestra bajando), el aura
  deja de dibujarse, corte de cámara propio y efecto de inicio. El proyectil y su aspecto los crea la escena de
  efectos con los eventos de la animación (START 0x200 esfera en la mano, FIRE 0x400 sale, END 0x800); ver
  `LANZAMIENTO_HABILIDADES.md` §4.
- El aspecto viene del **paquete de efectos del personaje** (conjuntos de emisores con pistas de 3 claves: colores,
  tamaños, anchura de estela). **El radio de golpe del rayo = radio × la pista de anchura de estela**, así que esa
  animación "visual" afecta a la simulación y no se puede saltar.
- El tamaño del rayo sigue la carga (+0xE44; técnicas cargables).
- **Ki blasts**: 4 clases visuales según el tipo del personaje: esfera normal, objeto lanzado con gravedad (tipo 2),
  bomba que rebota (tipo 3, dos por disparo), discos (4 / 5). Mientras se carga uno, brillo de carga en la mano
  (`eft_r.c`). El nivel de carga (0..3, por < 0,3 / < 0,9 / más) elige el registro cargado y la clase de choque.
- Los impactos y explosiones (`EftImpact`, polvo del suelo) son **solo visuales**: no hacen daño propio.

## 6. Dónde están las texturas (comprobado en el disco)

| Qué | Archivo del juego | Contenido |
|---|---|---|
| HUD de indicadores | id 6 (`6 + gProgress->unk0[0]`, `gCommonRes->hudFile`), hoja 0 (palabra 1 de la cabecera) | 25 entradas: 0 dígitos del temporizador, 3/4/5 marcos, 6 panel, 7 su silueta (máscara), 8 barras con 6 paletas (`tex + sub`: 9..13), 14 dígitos del stock, 15 marcos pequeños, 16 chispas (4 × 3 celdas), 17 luces, 18 dígitos brillantes, 19..22 iconos de estado |
| Llamas del aura | común 3 (id 3), entrada 3 | imagen 0 (64 × 64, 8 bits) con las paletas 0..7, una por tipo de aura (azul, morado, amarillo, rojo, verde, cian, rosa, violeta); imagen 8 con las paletas 8..13 (tipos 8..10, de dos colores) |
| Chispas del aura | común 3, entrada 2 | una imagen 64 × 64 (el juego no las llega a dibujar) |
| Parámetros del aura | común 3, entrada 1 (0x1080 bytes) | `EftAuraPrm` + `EftAuraData`: tiempos, velocidades y tamaños de llama, esquinas y UV del cuadro, nodos de las 10 partes, colores por tipo |

Formato de las hojas: el de las texturas de modelo (`bt3tex.texture`): cuenta, tabla de entradas de 64 bytes (palabra
de píxeles, de paleta, BITBLTBUF +24, TEX0 +48), imágenes en el orden de la memoria del GS. Tipo de aura de los
personajes del port (byte +3 del parámetro): Goku Early / Mid y Gohan Mid 5, sus SSJ / SSJ2 8.

## 7. En el port (RemakePSPAlpha_18)

- Extracción: `Scripts/extraccion/export_psp_interfaz.py` (= `BT3Extractor.cs`) → `hud_tex.bin`, `aura_tex.bin`,
  `aura_prm.bin`.
- HUD: `Logic/src/interfaz/hud.rs`, traducción de `HudGauge_*` (§2) con las mismas posiciones, UV, paletas, rampas
  y velocidades. Adaptaciones: escala a 480 × 272 con la proporción de píxel del PS2 (lado 1 pegado a la derecha),
  stencil de la PSP en lugar del alfa de destino del GS, avance a 30 por segundo en un port de 60, generador
  aleatorio propio.
- Aura: `Logic/src/graficos/aura.rs`, traducción de las llamas (§3) simulada en coordenadas del juego. Mezcla
  normal (capa 0 de la tabla de orden) sin escribir profundidad; sin ordenar por profundidad.
- No incluido todavía: resplandor `EftGlow` (portado el
  22-12-2026; es del movimiento rápido, no de Max Power: CAMBIOS.md), rayos del cuerpo
  (`EftBolt`; portados el 22-12-2026, CAMBIOS.md), efecto de carga (`EftCharge`), pico de ráfaga (petición 8), cara del personaje e iconos de estado en
  el panel, estado sin ki (la capa roja de reserva queda a 0) y nombre de la técnica.
