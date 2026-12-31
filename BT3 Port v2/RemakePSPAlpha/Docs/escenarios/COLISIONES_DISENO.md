# Colisiones del escenario: diseño

Fecha: 03-12-2026. Autor: Claude, con el usuario. Estado: revisado; pendiente de la aprobación del usuario.

## Intención

Que los personajes, la cámara y los ki blasts choquen con el mapa como en el juego original, con las colisiones
originales del archivo del escenario. Debe costar poco en la PSP y ser replicable: un exportador y un formato que
valgan igual para cualquier escenario (hoy solo el Yermo, e00, tiene terreno en el port).

- **Objetivos**:
  - suelo real bajo los personajes (subir colinas, caer a hondonadas, aterrizar sobre rocas);
  - paredes y rocas que los empujan;
  - límites reales del espacio jugable (radio y techo de cada mapa);
  - la cámara no atraviesa el terreno;
  - los ki blasts y las técnicas se paran al tocar el terreno.
- **No objetivos (para más adelante)**:
  - objetos destructibles (el port no los dibuja);
  - agua;
  - cuerpos rígidos de escombros;
  - efectos de impacto contra el escenario (polvo, explosión: el blast simplemente desaparece);
  - IA que use el escenario.
- **Anti-objetivos**:
  - que el cuadro pase del presupuesto (regla del port: CPU del cuadro ≤ 1000 µs de más, 60 FPS en batalla);
  - inventar geometría o límites que no estén en el juego;
  - romper el combate cuando no hay mapa cargado (el mapa de prueba plano del menú).

## Lo que hay en el juego (comprobado en `Source/repo` y con una sonda sobre el AFS original)

### Datos

- Todo va en el archivo del escenario (AFS id `0x171 + escenario`), en el bloque del modelo `m = d[u32(d,4) & ~3:]`,
  el mismo que ya lee `export_psp_mapa.py`. Los desplazamientos cuentan palabras de 4 bytes desde `m` (`BtlStage_Relocate`,
  `ColMesh_SetBase`).
- **Zonas**: `u32 m+0x38` = número, `m+0x3C` = desplazamiento de la tabla (0x40 bytes por zona, `StgColZone`):
  - +0x04: la malla de colisión de la zona;
  - +0x08 / +0x0C: las zonas vecinas;
  - +0x14 / +0x18: los registros de objetos;
  - +0x20: el centro (x, z);
  - +0x30: la mitad del tamaño (x, z).
  En el Yermo son 10 × 10 rectángulos de 300 unidades (30 m).
- **Límites**: `m+0x40` → `StgBounds` {radio, techo (y mínima), suelo (y máxima)}, en unidades del juego (+Y abajo).
  - Yermo: radio 1200 (120 m), techo −350 (35 m de altura), suelo 1000.
  - Los personajes se quedan dentro de `radio − 100` (`BtlStage_GetInnerRadius`) menos su propio radio
    (`btl_char_move.c:838`).
  - Arriba se quedan bajo `techo + media altura` (`btl_char_action.c:293`).
- **Malla** (`ColMesh`):
  - `nodeCount`; +0x0C nodos (`ColNode` 0x20: caja, izquierda, derecha; las hojas llevan el índice del polígono);
  - +0x10 polígonos (`ColPoly` 0x20: flags, 3 índices de vértice, plano nx ny nz w);
  - +0x14 vértices (Vec4).
- **Flags de polígono** (`eft_det_b.h`):
  - `0x08000000` no sólido (ninguna consulta);
  - `0x04000000` invisible para la cámara;
  - `0x02000000` / `0x01000000` solo sombras.
  - El Yermo usa 0x10 y 0x10000002.
- **Sonda de los 40 escenarios**: todos tienen el mismo formato.
  - Escenarios grandes: entre 734 y 15 941 triángulos (Yermo 8 457).
  - Escenarios pequeños: unos 30–190 triángulos y 9 zonas.

### Consultas (las que hay que replicar)

| Consulta | Original | Qué hace |
|---|---|---|
| Cuerpo | `StgCol_UpdateFighter` / `StgCol_MoveFighter` / `StgCol_PushCb` (`eft_det_b.c`) | Esfera del cuerpo (radio `param->radius`, o 2 × `size[3]`, o 4,1; nunca menos de 4) movida de la posición del cuadro anterior a la actual en pasos de radio / 2 (`StgCol_SplitStep`); tras cada paso, para cada triángulo sólido que toca, se empuja la esfera hasta dejar el punto de contacto en su superficie (`StgCol_PushSphere`). La corrección se resta a la posición del luchador. |
| Suelo | `StgGround_Probe` / `StgGround_TestTri` (`eft_det_a.c`) | Bajo el punto (x, z), de los triángulos sólidos que miran hacia arriba, el más cercano por debajo de la altura del cuerpo. Se guarda por luchador y cuadro y lo leen las acciones (`BtlAct_GetGroundY`). |
| Cámara | `BtlCam_TraceStage` (`btl_cam.c`, llamada en `btl_char_cam_modes.c:532`) | Esfera de radio 2 (0,2 m) barrida de la mira al ojo; si toca, el ojo se queda en el punto de contacto. Ignora los polígonos 0x04000000. |
| Ki blasts | `EftDet_TestStage` (`eft_det_a.c:1246`) | Cápsula del disparo (radio ≥ 0,08) barrida contra el escenario. |

## Enfoque

Se consideraron tres:
1. **Malla original con los algoritmos originales** (elegido por el usuario).
2. **Mapa de alturas y paredes simplificadas**: más barato, pero pierde salientes y la cámara y los blasts quedan
   aproximados; ya no son las colisiones originales.
3. **Híbrido**: alturas para el suelo y la malla para el resto. Queda como plan B si la medición en la PSP del
   enfoque 1 sale cara; el exportador no cambiaría.

## Diseño

### Exportador: `Scripts/extraccion/export_psp_colision.py` (nuevo)

`python3 export_psp_colision.py <PZS3US1.AFS original> <carpeta salida> [escenario]` → `e<NN>_col.bin`.

- **Lectura**: lee las zonas, los límites y las mallas del juego tal cual (sin heurísticas propias).
- **Recorte**: guarda solo los triángulos sólidos para alguna consulta (sin 0x08000000) cuya caja en (x, z) toque el
  círculo de `radio + 10 m`. Fuera de ahí nada puede llegar: los personajes se quedan a `radio − 10 m`, y la cámara
  y los blasts que salgan no necesitan suelo.
- **Coordenadas del port**:
  - x × 0,1, y y z cambiadas de signo × 0,1 (como `vert()` de `export_psp_cielo.py`), con Y hacia arriba;
  - los planos se recalculan desde los vértices (normal unitaria y d), con la orientación del juego conservada.
- **Búsqueda propia, no la del juego**:
  - en vez de los árboles de cajas por zona, una rejilla uniforme en (x, z) de celdas de `CELDA` m (8 m, ajustable
    tras medir) que lista los triángulos cuya caja toca cada celda;
  - los resultados no cambian (se prueban los mismos triángulos que podrían tocarse); es más compacto y más
    sencillo de recorrer en la PSP.
- **Formato** ("BT3C", little endian, versión 1):
  - cabecera: magic, versión, nº de vértices, triángulos, celdas x / z, índices;
  - f32: tamaño de celda, origen x / z, radio (m), techo (m, altura positiva), suelo (m);
  - vértices: 3 × f32;
  - triángulos 32 bytes: 3 × u16 vértice, u16 0, u32 flags del juego, f32 nx ny nz d, f32 y mínima del triángulo
    (para descartar rápido en la sonda del suelo);
  - celdas: u32 primer índice, u16 cuántos, u16 0;
  - índices: u16 triángulo.
  - Se describe en la cabecera del script, como los otros exportadores.
- **Sin duplicar**: los vértices se comparten (dedupe por posición exacta).
- **Tamaño esperado**: Yermo unos 200–300 KB. Peor escenario medido (15 941 triángulos sin recortar): < 512 KB.
- **Replicable**: el mismo script con otro número de escenario. `exportar_mapas.sh` (o el que ya exista para mapas)
  lo llama junto a `export_psp_mapa.py`.
- **C#**: `BT3Extractor.cs` recibe el mismo exportador (bytes idénticos) y `huellas.txt` se regenera, después de la
  foto de la PSP que confirme el cambio (regla del proyecto).

### Port: `Logic/src/combate/colision.rs` (nuevo)

- **Datos**:
  - `static COLISION: Align16<[u8; 512 * 1024]>` (los grandes en `static`);
  - se carga con el terreno (`escenario::cargar`); si falta el archivo o no hay mapa, no hay colisiones y todo
    sigue como hoy (plano y = 0, `RADIO_ESCENARIO`).
- **Consultas** (unidades del port, Y arriba). Cada una visita las celdas de su caja y prueba cada triángulo una vez
  por consulta, con una marca por consulta (u16 por triángulo):
  - `suelo(x, z, y_desde) -> Option<(f32, [f32; 3])>`: altura y normal del triángulo que mira hacia arriba
    (ny > 0), sólido, más alto que no pase de `y_desde`. Prueba de punto en el triángulo visto desde arriba como
    `StgGround_TestTri` (tolerancia 0,001 en unidades del juego).
  - `mover_esfera(desde, hasta, radio) -> ([f32; 3], bool)`: lo de `StgCol_MoveFighter`. Pasos de radio / 2;
    en cada uno, para cada triángulo sólido que toque la esfera, el punto más cercano del triángulo y el empuje de
    `StgCol_PushSphere`. Devuelve el centro final y si hubo contacto.
  - `barrer_esfera(a, b, radio, camara: bool) -> Option<(f32, [f32; 3])>`: el primer contacto de una esfera que va
    de a a b (fracción y punto), saltando los no-cámara si `camara`. Lo usan la cámara (radio 0,2) y los blasts
    (su radio, ≥ 0,008 m).
  - `limites() -> (radio, techo)`.
- **Coste por cuadro objetivo**: ≤ 200 µs en la PSP con dos luchadores, la cámara y los blasts. Se mide con un nuevo
  contador del OSD (`Col <µs>`). Si pasa, primero se baja `CELDA` o se limita el número de pasos; el plan B es el
  híbrido.

### Uso en el combate

- **Luchadores** (`batalla.rs` y `rival.rs`):
  - campo nuevo `suelo: f32`, actualizado una vez por paso de lógica *después* de mover al personaje (como el juego:
    `StgCol_UpdateFighter` y luego `StgGround_UpdateFighter`, que las acciones leen en el cuadro siguiente);
  - todas las comparaciones y recortes con 0 que hoy significan «el suelo» (`pos[1] <= 0.0`, `> 0.0`, `.max(0.0)`,
    `clamp(0.0, 12.0)`, las posiciones de secuencias de rush, el rival `opp[1]`) pasan a usar ese `suelo`;
  - la esfera del cuerpo va centrada donde la pone el juego para su cuerpo (`BtlObjBody_Update`; el constructor lo
    comprueba en el código), con el radio del parámetro del personaje si el port ya lo tiene o 0,41 m si no;
  - el radio del escenario pasa a `radio − 10 m − radio del luchador`, y el techo a `techo − media altura` (signo
    del port);
  - sin colisiones cargadas: suelo 0, `RADIO_ESCENARIO` y techo 12 m, como hoy.
- **Caída fiel al original** (decisión del usuario, opción B). Se porta `BtlColl_UpdateGround`
  (`btl_char_coll_b.c:1557`), que convierte la sonda del suelo en el estado del luchador:
  - `pose.groundY` es el suelo de la sonda (se conserva el anterior si no hay ninguno);
  - margen de pegado = velocidad horizontal del cuadro + 1 unidad (0,1 m) si estaba en el suelo (flag 0xF), y 0 si
    no; también 0 con los flags 0xE, 0x58 y 0x24, si el port los tiene;
  - si `pos.y` queda a menos de ese margen del suelo, se coloca en el suelo y, si caía, aterriza (velocidad
    vertical 0, «landed»);
  - flag 0xF (en el suelo) = landed; flag 0x1F = contacto con pared en este cuadro (bit 0x20 de la esfera);
  - flag 0x10 fuerza el suelo;
  - así, bajando una cuesta se queda pegado y saliendo de un desnivel mayor que el margen pasa a estar en el aire.
  - **En el port**:
    - campos `suelo`, `en_suelo` (0xF) y `contra_pared` (0x1F) en `Batalla` y `Rival`, con las funciones
      `altura_sobre_suelo()` (`BtlAct_GetHeight`), `cuadros_al_suelo()` (`BtlAct_GetFramesToGround`) y
      `proporcion_altura()` (`BtlAct_GetHeightRatio`, con techo y suelo del mapa);
    - las comprobaciones de hoy con 0 pasan a `en_suelo` o a `altura_sobre_suelo()`, según lo que pregunte el
      original en ese sitio (`pos.y` frente a `groundY`).
  - **Reacciones a la altura que hay que portar**: las 18 llamadas del original a esas funciones
    (`btl_act_a.c` 121, 151, 416, 2864, 2980, 3115, 3454, 3531; `btl_act_d.c` 388, 988, 1145, 1365, 1476;
    `btl_act_e.c:300`; `btl_act_f.c` 2441, 2802–2807; `btl_act_h_b.c:1072`; `btl_act_j.c:1204`;
    `btl_char_action.c:1414`; `btl_char_fx.c:1422`).
    - Se portan las de las acciones que el port ya tiene (neutral/andar → en el aire, caída, aterrizaje 0x2D,
      rebote en el suelo 0xCD, reacciones de golpe en el aire, elección de ataque por altura), con la cita de cada
      una en el código.
    - Las de acciones que el port aún no tiene se apuntan en el documento de cambios como pendientes, no se inventan.
  - **Fuera**: agua (flags 0x11 / 0x12) y los escenarios 4 y 27 (`BtlChar_IsStage4Or27`, el vacío del Infierno /
    espacio); el Yermo no los usa.
- **Orden en `main.rs`**, dentro de cada paso de lógica de 60 Hz:
  1. `bat.paso` y `riv.paso` (como hoy);
  2. `mover_esfera` de cada uno desde su posición del paso anterior, aplicando la corrección;
  3. `suelo` de cada uno.
- **Cámara** (`camara_juego.rs`): tras calcular ojo y mira del cuadro, `barrer_esfera(mira, ojo, 0,2, camara=true)`;
  si toca, el ojo se queda en el punto de contacto (como `cam->pos`). Las cámaras de demostración de técnicas
  también (`btl_demo_cam.c:276`).
- **Ki blasts y técnicas** (`batalla.rs`, bucle de `proyectiles`): cada paso, `barrer_esfera(cola_anterior →
  cabeza_nueva, radio, false)`.
  - Si toca: el blast desaparece (vida 0).
  - Si es un rayo: se corta en el punto de contacto mientras dure.
  - El radio de vida `RADIO_ESCENARIO * 1,5` pasa a `radio * 1,5`.
- **Menú Mapa**: «Colisiones: Sí / No» (por defecto Sí) para comparar el coste en la PSP.

## Pruebas

- **Python** (`Logic/herramientas/test_export_psp_colision.py`, como los otros `test_*`):
  - el formato: tamaños, desplazamientos, índices dentro de rango, cada triángulo en las celdas que toca su caja;
  - el recorte: ningún triángulo útil fuera de `radio + 10 m` se pierde;
  - el cambio de coordenadas: un triángulo conocido, de ida y vuelta;
  - un modelo de referencia de las consultas en Python (`colision_ref.py`), contra el que se prueba:
    - el suelo de las posiciones de salida del escenario (`StgDataA.starts`);
    - el suelo en una cuadrícula de puntos frente a la búsqueda por fuerza bruta (todos los triángulos);
    - una esfera empujada contra una pared vertical sintética;
    - un barrido que toca y otro que no;
  - los 40 escenarios se exportan sin error y por debajo de 512 KB.
- **Port**:
  - el mismo modelo se porta a Rust;
  - una comprobación de arranque (solo en depuración) compara 64 puntos de suelo con valores precalculados por el
    exportador en un archivo de prueba (`e00_col_prueba.bin`, no se instala en la versión normal).
- **PPSSPP** (`probar_ppsspp.ps1`):
  - andar hacia una roca (se para);
  - subir una colina (la altura sigue al terreno);
  - saltar y aterrizar en lo alto de una roca;
  - la cámara de espaldas contra una ladera;
  - un ki blast contra el suelo;
  - el borde del radio.
  - Capturas y OSD con `Col`.
- **PSP real**: fotos del usuario con FPS, G, C, L y Col en batalla quieta, cerca de una ladera y lanzando blasts.

## Lo que decide el constructor

- El tamaño de celda definitivo (8 m de partida) y el reparto exacto de la cabecera.
- Dónde exactamente está el centro de la esfera del cuerpo respecto a `pos`, leyendo `BtlObjBody_Update`.
- Cómo se cargan los datos al cambiar de mapa (junto a `escenario::cargar`, esperando al GE como hoy).
- El nombre y la forma del script de exportación de mapas si ya existe uno.

## Decisiones tras la revisión

- **Medir pronto** (decisión de Claude):
  - el plan para en un punto de control con fotos de la PSP real en cuanto funcionen el suelo y las paredes de los
    personajes, antes de la cámara, los ki blasts y las reacciones de caída;
  - si `Col` pasa de 200 µs o el cuadro deja de ir a 60 FPS en batalla quieta, se para y se pregunta al usuario antes
    de pasar al plan B (híbrido).
- **Terreno dibujado frente a malla de colisión** (decisión de Claude, comprobado en `export_psp_mapa.py`):
  - el LOD 0 (lo cercano) se dibuja con los triángulos del juego sin simplificar, solo partidos por puntos medios, así
    que donde se pelea coinciden;
  - el LOD 1 solo se simplifica lejos, con un error de 1 px en pantalla;
  - se acepta: no hace falta tocar el exportador del mapa.
- **Caída** (decisión del usuario): fiel al original, descrita en «Uso en el combate».
- **Simulador de PC**: `Scripts/simulador_batalla` compila `batalla.rs` tal cual, así que `colision.rs` y los
  campos nuevos tienen que compilar también en PC (sin `psp::`; las consultas no dependen de la plataforma).
- **Detalles del original** (radio de la esfera que crece desde 4 unidades, sin colisión con el luchador congelado o
  teletransportado): se leen en `StgCol_UpdateFighter` y `btl_char_mgr.c:1150-1170` y se portan tal cual.
