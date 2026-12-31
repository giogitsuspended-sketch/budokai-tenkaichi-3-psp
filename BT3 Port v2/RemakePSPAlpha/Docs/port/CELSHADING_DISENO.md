# Cel shading de los peleadores (diseño)

Aprobado por el usuario el 2026-12-10. Escrito por Claude (equipo de escenarios).

## Intención

Que los peleadores del port se vean como en la versión de PS2: sombreado de 2 tonos con corte duro y línea oscura de
1 px en los bordes. Referencia visual: `BT3Assets/capturas/ps2_celshading/01..10` (PCSX2, Llanura, Goku vs Goku).
Hoy el port dibuja el cuerpo solo con la textura base, sin luz y sin contorno (`graficos/seam.rs`, cabecera).

## Objetivos / no objetivos / antiobjetivos

- Objetivos: la sombra y el contorno del original, con la misma técnica y los datos del disco; opción del menú
  "Cel shading: Si/No", activa por defecto.
- No objetivos: escenario, efectos, HUD (sin cambios); los demás modos de luz de `ObjDraw_SetLight` (flash de golpe,
  desvanecido, etc.) más allá del de batalla normal y el de fuera de batalla (pueden ir en una segunda entrega).
- Antiobjetivos: una línea gruesa o negra pura (malla invertida); sombra suave por vértice (Gouraud); subir CPU del
  cuadro de forma apreciable (regla de los 1000 µs de CPU por encima del coste actual: medir en e08).

## Lo que hace el original (fuente)

- **Sombra** (`Source/repo/src/sys/gfxm_d_c.c`: cabecera, `ObjSeam_Draw`, `ObjDraw_SetLight`; `battle/btl_obj.c`
  `BtlObjLight_Init`, `BtlObjLight_FindRes0`): cada parte se dibuja dos veces. La segunda pasada usa la textura 0 del
  archivo de luz (archivo común 2, subida al bloque `0x3D40`) con la paleta del modelo (`tex0Shade` de cada triángulo:
  `tbp + 0x3D40`, `cbp + clutTbp`), coordenada `u = 0.5 + 0.5·(N·L)` en el espacio de la luz, `v = 0`, y mezcla GS
  `ALPHA = 0x8000000062` = `Cd − Cs` (resta). La paleta decide el tono de la sombra (rojiza en el naranja).
- **Luz** (`ObjDraw_SetLight`): en batalla (bandera de vista `0x400000`), dirección = normalizar(ojo − pelvis (nodo 3))
  + 0.7 · derecha de la cámara, y la `y` = la de la derecha de la cámara; con la bandera de modelo `0x1000000`, el eje
  z de la cámara. Fuera de batalla (`0x10000`), la luz fija `(0.34, −0.006, 0.941)`.
- **Contorno** (`sys/gfxm_a.c` `ObjOutline_BuildClut`, `ObjOutline_Draw`; versión nativa documentada en
  `Source/repo/port/src/gs/shaders/outline.frag`): cada objeto escribe su número en el alfa del cuadro (255 = nada:
  escenario, cielo). Una tabla de 256 entradas pasa el número a un valor (`(id << 3) & 0xFF`, 0 → 0x80, 255 → 0); se
  resta la misma imagen desplazada 1 px (derecha / abajo / izquierda / arriba) y donde queda diferencia positiva se
  oscurece el color en 0x64 (100/255) por canal. La línea cae del lado del número mayor.

## Enfoques

1. **Elegido: la técnica del original en el GE.**
   - Sombra: segunda pasada de cada lote con el mapeo de sombra del GE (`sceGuTexMapMode(GU_ENVIRONMENT_MAP, …)`, la
     luz como vector) para la `u`, y `sceGuBlendFunc(GU_REVERSE_SUBTRACT, …)` para `Cd − Cs`. El GE hace el `N·L` con
     el skinning: sin coste de CPU por vértice. Los vértices seam (CPU) calculan la `u` en `seam.rs` como el original.
   - Contorno: número de objeto al alfa al dibujar cada peleador; al final del dibujo 3D, el cuadro se lee como
     textura de 8 bits (`T8`, ancho ×4, solo el byte de alfa) con la tabla del original como CLUT, y se dibuja
     desplazado 1 px en las cuatro direcciones con resta, más el oscurecido de 0x64 donde hay borde.
2. Descartado: malla invertida (casco) — empuja vértices por la normal en CPU (con skinning) y da una línea de grosor
   distinto, sin las líneas entre partes del original.
3. Descartado: `N·L` en CPU por vértice para todos los lotes — coste de CPU alto y el GE ya lo hace.

## Decidido

- Datos: el exportador del modelo añade la rampa (textura 0 del archivo de luz) y la paleta de sombra de cada modelo
  (de `tex0Shade`); un exportador **nuevo** o una versión nueva del BT3M, sin cambiar las huellas de los archivos que
  ya existen (regla del proyecto).
- Opción del menú "Cel shading: Si/No" (por defecto Sí), en `interfaz/menu.rs` tras "Animacion efectos".
- La luz, por cuadro, en main.rs con la fórmula de `ObjDraw_SetLight` (batalla) o la fija (fuera).
- El contorno, una vez por cuadro tras los peleadores y antes de los efectos / HUD, como `BtlObj_BeginDraw`.
- Medir en e08 (reposo y carga de ki) con la opción en Sí y No, y capturas comparadas con las de PS2.

## Para el constructor

- El número de objeto exacto de cada peleador / parte (dónde lo escribe el juego en el alfa) y si los efectos
  escriben alfa que lo pise: leer en `gfxm_d_b.c` / `gfxm_d_c.c` antes de fijarlo, y documentarlo.
- Cómo leer el alfa del cuadro como `T8` en la PSP (ancho de textura ×4, `u = 4x + 3`), o la alternativa que dé el
  mismo resultado medido.
- La forma exacta de la rampa en la PSP (ancho, CLUT) y si el mapeo de sombra del GE da `0.5 + 0.5·N·L` o hace falta
  ajustar la luz / la matriz de textura para igualarlo.
- El sitio de la entrada en `Docs/port/CAMBIOS.md` (sección propia).
