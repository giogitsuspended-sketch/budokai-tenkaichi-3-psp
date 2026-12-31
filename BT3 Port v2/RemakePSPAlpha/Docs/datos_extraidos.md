# Datos extraídos (en BT3Assets/) de SLUS-21678 (Dragon Ball Z: Budokai Tenkaichi 3, PS2 USA)

Extracción de **Goku (Mid)** y **Gohan (Mid)**: modelos con texturas, animaciones, datos de combate y la lógica de
control del jugador en batalla. Solo información: no se ha armado nada.

Origen de los datos: `Source/respaldos/PZS3US1.AFS.original` (el AFS original del disco; el del disco PSP tiene
reducidas las texturas de efectos) y `SLUS_216.78`. Formatos y lógica: la descompilación de `Source/repo`.
Todo se regenera con los scripts de [`Scripts/extraccion/`](../Scripts/extraccion/) (WSL, Python 3 + numpy + Pillow).

## Identificación de los personajes

El juego no guarda nombres en los datos; se identificaron por el texto de comandos (inglés) de cada modelo:

| Personaje | Índice | Texto que lo identifica | Archivos (id de juego = índice AFS + 1) |
|---|---|---|---|
| Goku (Mid) | 1 | x20 Kaio-ken Kamehameha, Meteor Combination, Spirit Bomb, transforma a Super Saiyan | modelo 0x59A (trajes 0x59A..0x59D, variantes dañadas 0x59E..0x5A1), animaciones 0x5A2, técnicas 0x5A3 |
| Gohan (Mid) = Gohan adolescente (saga de Cell) | 14 | Super Masenko, Gekiretsu Madan, Super Kamehameha, transforma a SSJ / SSJ2 | modelo 0x61C (0x61C..0x623), animaciones 0x624, técnicas 0x625 |

"Gohan Mid" = Gohan adolescente, personaje 14 (confirmado por el usuario). El 13 es Gohan niño y el 17 Gohan adulto.

## Lista de la información obtenida

### 1. Modelos — [`modelos/`](../BT3Assets/modelos/)
Traje 0 (normal), forma base. Por personaje:

| Fichero | Contenido |
|---|---|
| `<nombre>.obj` / `.mtl` | malla en pose de enlace, UV y normales, un objeto por nodo, material por textura. Ejes: el juego usa −Y arriba; el OBJ está girado 180° en X (x, −y, −z) para Y arriba |
| `texturas/<nombre>_texNN.png` | las texturas de material (CLUT de 4 bits decodificadas a RGBA; alfa del juego 0..0x80) |
| `texturas/<nombre>_mMM_tNN.png` | resto de texturas del archivo (ojos, cara, rampas de sombreado) |
| `<nombre>_esqueleto.json` | cabecera pmdl, nodos (id, padre, origen, reposo, caja), materiales, avisos |
| `<nombre>_pesos.json` | por vértice del OBJ: `[nodo, peso, nodo padre, peso del padre]` (piel de 2 huesos del VU1) |
| `<nombre>_crudo.json` | lotes tal cual (coordenadas del juego) para herramientas |
| `<nombre>_verificacion.png` | render de frente, espalda y perfil con texturas |

| | Goku (Mid) | Gohan (Mid) |
|---|---|---|
| Vértices / triángulos | 5629 / 3435 | 5058 / 3075 |
| Mallas / registros de nodo | 53 / 69 | 45 / 61 |
| Texturas de material | 13 | 10 |

Notas: Goku trae el **halo** (nodo aparte) que el juego oculta según el estado; en el OBJ está visible. La cara usa
una textura que en el juego se sustituye por la de ojos/boca animados (miembros 4–17 del archivo de modelo).

### 2. Animaciones — [`animaciones/`](../BT3Assets/animaciones/)
| Fichero | Contenido |
|---|---|
| `lista_animaciones_<nombre>.md` / `.csv` | **la lista**: id, nombre (cuando la descompilación lo identifica), longitud, pistas, pistas con traslación, eventos, ventanas de golpe, flags por animación (común 2) |
| `movimientos/mov_XXX.json` | cada movimiento decodificado: por nodo (0..70) claves `{fotograma, cuaternión xyzw, traslación}`, eventos (golpe: nodos de ataque, esfera/caja, desplazamiento, radios) |

Goku (Mid): 365 de 422 ids presentes; Gohan (Mid): 360 de 422 (0x000..0x19D del archivo de animaciones + 0x19E..0x1A5
propias del modelo). Ids vacíos = el personaje no tiene esa animación.

### 3. Datos de combate — [`datos_combate/`](../BT3Assets/datos_combate/)
| Fichero | Contenido |
|---|---|
| `<nombre>_datos_combate.md` / `.json` | parámetros generales (ki, blast, max power, transformaciones), movimiento (velocidades por tipo, giros, ki por segundo), 13 ki blasts, técnicas ranuras 2–4 (Blast 2 y Ultimate), habilidades ranuras 0–1 (Blast 1), 0xA3 registros de ataque cuerpo a cuerpo |
| `comun_tablas_combate.json` | flags por id de animación, filas de las acciones de ataque 0x70..0xAD, vida/ki/stocks base de los 164 personajes, voces, curva de stats (13 filas), esqueleto de referencia de las animaciones |
| `comun2_flags.json` | flags por animación (lista simple) |

### 4. Lógica del jugador — [`logica_jugador/`](logica_jugador/)
| Fichero | Contenido |
|---|---|
| `LOGICA_JUGADOR.md` | síntesis: orden del fotograma, entrada (mando → botones → comandos → 114 condiciones), máquina de acciones, tablas de decisión entrada → acción, movimiento y unidades, animación dirigida por la acción, barras, golpes y daño, técnicas, transformaciones, stats, determinismo, lo que falta |
| `fuente_descompilacion/` | las cabeceras (`include/battle`), el C (`src/battle`) y los documentos (`docs`) de la descompilación que definen ese comportamiento, copiados del repositorio |

### 5. Verificación — [`verificacion/`](../BT3Assets/verificacion/)
| Fichero | Contenido |
|---|---|
| `informe_verificacion.md` | lectura y corrección automática: 67 comprobaciones (OBJ ↔ JSON, texturas ↔ TEX0, jerarquía del esqueleto, cada movimiento vuelto a decodificar desde el disco ↔ su JSON, valores de combate releídos, curva de stats ↔ documentación, identificación por texto, referencias del documento) |
| `<nombre>_poses.png` | animaciones aplicadas al modelo extraído (esqueleto + pesos + movimiento): reposo, golpes, ki blast, guardia, vuelo |

### 6. Herramientas — [`Scripts/extraccion/`](../Scripts/extraccion/)
`extract_model.py`, `extract_anims.py`, `extract_battle_data.py`, `render_check.py`, `render_pose.py`,
`verify_all.py` y sondas (`probe_*.py`, `chara_names.py`, `afs_list.py`). Ejemplo (desde esta carpeta, en WSL):

```sh
python3 Scripts/extraccion/extract_model.py ../Source/respaldos/PZS3US1.AFS.original 0x59A modelos/goku_mid goku_mid
python3 Scripts/extraccion/extract_battle_data.py ../Source/respaldos/PZS3US1.AFS.original ../Source/pruebas/BT3PSP_test/disc/SLUS_216.78 datos_combate 1:goku_mid 14:gohan_mid
python3 Scripts/extraccion/extract_anims.py ../Source/respaldos/PZS3US1.AFS.original 1 animaciones/goku_mid goku_mid datos_combate/comun2_flags.json
python3 Scripts/extraccion/verify_all.py . ../Source/respaldos/PZS3US1.AFS.original ../Source/pruebas/BT3PSP_test/disc/DATA/PZS3US1.AFS
```

## No incluido / pendiente

- Trajes 1–3, variantes dañadas y las formas transformadas (SSJ = personajes 2, 15, 16): mismos scripts con otro id.
- El archivo de técnicas (+9: efectos, texturas y cámaras de las técnicas) no se extrajo; las animaciones de las
  técnicas sí están (están en el archivo de animaciones).
- Cadenas secundarias (pelo/ropa), cortes de cámara y la pose de referencia propia del personaje van en crudo (hex)
  en los JSON de combate.
- Contenido del juego: esta carpeta contiene datos extraídos del disco del usuario; no debe subirse a un
  repositorio público.
