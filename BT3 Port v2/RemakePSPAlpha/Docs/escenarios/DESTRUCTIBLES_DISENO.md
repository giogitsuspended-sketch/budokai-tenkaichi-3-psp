# Objetos destructibles del escenario: diseño (16-12-2026, escrito por Claude)

Estado: **portado el 24-12-2026** (sección 4). Hasta entonces el exportador metía en el terreno, superpuestas, la versión
entera y la rota de cada objeto, y no tenían colisión ni trozos (este documento decía por error que no se dibujaban). Fuente: Tenkaichi3Decomp (`src/battle/stg_a_b.c`,
`stg_d.c`, `stgm_a.c`, `eft_det_b.c`, cabeceras `include/battle/stg_a.h`, `stg_d.h`).

## 1. Datos del juego

- **Definiciones** (`StgObjDef`, 0x40 B, bloque de parámetros del escenario `StgDataA` +0x08 cuenta / +0x0C lista):
  `hp` (+0x00), `type` (+0x04, bits abajo), `parent` (+0x0C: el objeto cuya rotura rompe también a este), `pos`
  (+0x20).
- **Bits de `type`**: material 0x1 / 0x2 / 0x4 (polvo y lanzamiento de los trozos), temblor de cámara y mando 0x10 S,
  0x20 M, 0x40 L, 0x80 salpica al caer bajo y = 0, 0x100 lo rompe un luchador al chocar (con
  BtlCharApi_TestStageBreakA), 0x200 polvo pequeño (× 0.7), 0x800 / 0x1000 / 0x2000 daño al luchador que lo rompe
  (200 / 1000 / 600, `STGCOL_HIT_DMG_*`), 0x20000000 puede guardar el objeto oculto del modo 1.
- **Objeto en ejecución** (`StgObj`, 0x50 B): `parts[6]` (partes del modelo del escenario: [0] [2] [4] el modelo
  entero, [1] [3] [5] el roto; [0] da posición y radio), `pieces` / `pieceCount` (los trozos), `animEnd` (largo de la
  caída en cuadros, 0x94 si es 0), `frame` (+2 por actualización), `hitPos`.
- **Partes** (`StgPart`): `flags` bit 0 = se dibuja; `node` (`StgNode`: matriz, claves `StgKey` {x, y, z, cuadro,
  rx, ry, rz en grados}, `body` = cuerpo rígido o −1); radio y centro de la esfera.
- Quién enlaza objetos y partes al cargar: el código del modelo del escenario de 0x114C60 (`stg_d_b.c`, delante de
  `stgm_a.c`). Es lo primero que hay que leer para exportar.

## 2. Lógica

- **Romper** (`BtlStage_BreakObj`, stg_a_b.c:243): ya roto → 0. Si no: apaga [0] [2] [4], enciende [1] [3] [5],
  hp 0, estado ROTO | CAYENDO, `frame` 0, guarda `hitPos`; temblor de cámaras y mando cerca según 0x10 / 0x20 / 0x40
  (fuerza 1 / 2 / 3, tiempo 0.3 / 0.5 / 0.7 s; mando 0.5 / 0.8 / 1.0 durante 0.1 / 0.2 / 0.3 s; de 100–300 a 1500 +
  radio); y rompe, recursivo, los objetos cuyo `parent` es este.
- **Destruir** (`BtlStage_DestroyObj`, :378): BreakObj + sonido de rotura en el centro (200 / 1500 + radio) + el
  objeto oculto del modo 1 (sin interés en el port).
- **Daño** (`BtlStage_DamageObj`, :423): resta `damage` al hp; ≤ 0 → quien llama lo destruye. Los ki blasts y rayos
  lo hacen desde `EftDet_TestStage` con objetos (eft_det_a.c), en modo `StgCol_SetModeObjects`.
- **Luchador contra objeto** (`StgCol_FighterBreakObj`, eft_det_b.c:441): al tocar un objeto entero con el tipo 0x100
  y BtlCharApi_TestStageBreakA (o con BtlCharApi_TestStageBreakB sin el 0x100: salir despedido por un golpe), lo
  destruye y el luchador recibe 200 / 600 / 1000 de daño según 0x800 / 0x2000 / 0x1000.
- **Caída** (`BtlStage_UpdateObjs`, :448, cada actualización fuera de la pausa): `frame` += 2 hasta `animEnd`; el primer
  cuadro calcula el centro de los trozos; cada trozo sigue sus claves (`StgPart_Animate`) o, si su nodo es rígido
  (`StgNode_IsRigid`), crea un cuerpo (`StgRigid_Create` con su radio) y lo lanza desde `hitPos` según el material
  (`StgRigid_Launch`); al acabar suelta los cuerpos. Polvo según `StgObj_GetDust`.
- **Cuerpos rígidos** (`stg_d.c`, 468 líneas): por actualización 10 subpasos de 1/60 con choque de esfera contra los
  triángulos cercanos del escenario, gravedad y rozamiento; sin choques entre trozos; límite del radio del escenario;
  agua.
- **Dibujo** (`stgm_a.c`): las partes enteras con el resto del escenario; los trozos en el grupo de escombros (grupo
  6) con el programa 7 del VU1 y un alfa que baja con la edad y la distancia a la cámara (`StgModel_FadeDebris`).

## 3. Plan propuesto (tareas)

1. **Exportador nuevo** (Python + `ExportarObjetos` en `BT3Extractor.cs`, mismos bytes; huella nueva, ninguna cambiada):
   por escenario, las definiciones, las mallas de las partes enteras y rotas (en el formato de lotes del terreno), los
   trozos con sus claves y su radio, y si cada nodo es rígido. Antes, leer el enlace de `stg_d_b.c`.
2. **Dibujo de los objetos enteros** (y de los rotos tras romperse) con el mismo camino del GE que el terreno.
3. **Colisión**: sus triángulos como un modo aparte de las zonas (`StgCol_SetModeObjects`), para el luchador, la cámara
   y los disparos.
4. **Rotura y daño**: BreakObj (con la recursión por `parent`), DamageObj desde los ki blasts / técnicas y
   FighterBreakObj; temblor y daño al luchador. Pruebas en el simulador.
5. **Trozos**: primero solo las claves (`StgPart_Animate`, barato); los cuerpos rígidos después, midiendo en la PSP
   real (10 subpasos × trozos por cuadro, con la regla de ≤ 1000 µs de CPU de `REGLAS_DEL_PROYECTO.md` §7).
6. **Polvo y sonido** (efectos comunes ya portados por el equipo de efectos).

Riesgo principal: la memoria (cada escenario ya reserva 2–5 MB, `RENDIMIENTO_ESCENARIOS.md`) y la CPU de los cuerpos
rígidos. Es trabajo del área de escenario: coordinar con su equipo antes de tocar la cadena del mapa.

## 4. Cómo quedó (24-12-2026)

- **Datos**: `objetos_mapa.py` (lo llaman `export_psp_mapa.py` y `export_psp_colision.py`) saca los objetos del terreno a
  `e<NN>_obj.bin` (versión entera y rota) y `e<NN>_esc.bin` (resistencia, tipo, padre y trozos). `e<NN>_col.bin` lleva en cada
  triángulo su dueño: siempre, solo con el objeto entero o solo roto. Formatos en las cabeceras de los scripts.
- **Lógica**: `combate/destructibles.rs`. Un ki blast resta 1 de resistencia; una técnica lo rompe; un luchador lo rompe con un
  movimiento rápido (flag 9, objetos con 0x100) o saliendo despedido (flag 0xA, cualquiera). El daño de 200 / 600 / 1000 es solo para
  el despedido. El dash normal por el suelo (acción 0xF) y los puñetazos no rompen nada, como en el juego.
- **Trozos**: física ligera, elegida por el usuario. Lanzamiento, giro, gravedad, rozamiento y reposo del original; un paso por
  actualización en vez de 10 y rebote contra la altura del suelo. Los que traen claves siguen su animación. No chocan con las paredes.
- **Impostores** (no son del juego): `arboles_auto.py` busca los árboles de cada escenario y los trata como los del Yermo, con una
  silueta por especie. Los objetos rompibles pasan a un rectángulo de 4 vistas cuando se ven con menos de 64 píxeles; los muros largos no.
  Con la cámara a más de unos 20 grados por encima entran otras 4 vistas (una en los árboles) hechas desde 40 grados. Al cambiar de vista,
  la nueva aparece sobre la vieja y luego la vieja se desvanece, en medio segundo (`graficos/impostor.rs`).
- **Tapas del suelo** (no son del juego, `tapas_mapa.py`): el terreno no tiene suelo bajo muchos objetos. Cada agujero se rellena con la
  textura y el color de su borde, y la tapa se dibuja solo mientras el objeto es impostor. En Dying Namek la tapa es la versión rota.
  `agujeros.sh` (`.superpowers/destructibles/`) mide lo que queda sin tapar: 0 m² salvo las grietas de lava de Dying Namek (101 m²).
- **Sonido** (`sonido/posicional.rs`): muestra 8 del banco del escenario (`snd_e<NN>.bin`, archivo 0x14E + escenario, máscara 8), una vez
  por golpe, con el volumen y el panorama de `BtlCharSnd_CalcVolPan`. En Rocky Area de día (1) esa muestra está vacía en el disco: no suena,
  como en el juego; en la de tarde y la de noche sí.
- **Pendiente**: la salpicadura en el agua, el color de polvo propio
  de cada escenario, los objetos animados (`StgModel_DrawAnims`), que `BT3Extractor.exe` genere estos archivos y la medida en la PSP real.
- **Probar**: claves `rompe = si` y `vuelta = si` (cámara que gira en alto) de `pruebas.txt`.
