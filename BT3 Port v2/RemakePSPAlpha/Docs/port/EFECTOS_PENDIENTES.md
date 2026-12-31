# Efectos pendientes (RemakePSPAlpha_58, 24-12-2026)

Escrito por Claude para el compañero de efectos. Sustituye a la lista de `EFECTOS_FALTANTES.md` (16-12), que ya no vale: los
tipos de parte 9 y 10 y las clases 1, 2 y 9 están hechos. Contado sobre los datos de los 161 personajes.

## Al día el 28-12-2026

Escrito por Claude. Lo de abajo es la lista del 24-12; de ella ya está hecho:

| Qué | Dónde | Comparado con la PS2 |
|---|---|---|
| Tipo de parte 15 (33 paquetes) | `partes/enlace.rs`, `dibujo/enlace.rs`, `emisor.rs::spawn15` | No |
| Ki blasts de objeto, bomba y disco, y el brillo de la mano | `kb_sueltos.rs`, `kiblast.rs` | Los tiempos de Hercule, sí; los discos y el brillo, no |
| Absorber ki | `absorber.rs` | No |
| Tiempo de los escenarios y burbujas | `aire.rs`, `dibujo/aire.rs` | No |
| Técnicas en el agua: salpicadura y rastro | `agua_fx.rs` | No |
| Técnicas de golpes: disparos sueltos, dirección, emisores que faltaban, tamaño del luchador | `rush.rs`, `emisor.rs` | No |
| Color del aura por objetos Z | `graficos/aura.rs` | No |
| Impactos y polvo con el tamaño del personaje | `impacto.rs`, `polvo.rs` | No |

Sigue pendiente, además de lo que diga la lista de abajo:

- El efecto del cuerpo aturdido (petición 0x1A) y los detalles de `EftShock` (petición 6): no se ha comprobado si el port los cubre.

Hecho el 29-12-2026: el modelo de la 0x290, la estela del orbe, los trazos de la clase 2 y sus sonidos (`rush.rs`, `partes/orbe.rs`); la onda y el brillo del dragón; tormenta, humo y géiseres (`humo.rs`).

## Cómo verlos

Copia `pruebas_efectos.txt` junto al EBOOT con el nombre `pruebas.txt` y crea `auto.txt` con el nombre de una prueba, por
ejemplo `clase5_multiple`. El combate arranca solo y lanza la técnica. Está en `Docs/port/pruebas_efectos.txt`.

## 1. Clases de técnica: qué falta en cada una (57 técnicas)

Desde la _57 las clases 3, 4, 5, 6 y 8 ya vuelan, golpean y dibujan sus emisores, sacadas de la descompilación. Falta lo que lleva
modelo. La clase está en `DefRanura::clase` (BtlSuperData + 0x138).

| Clase | Qué es | Técnicas | Archivo | Qué falta |
|---|---|---|---|---|
| 4 | anillo de disparos | 9 | `efectos/anillo.rs` | nada que se sepa: compáralo de cerca |
| 3 | rayo que barre | 11 | `efectos/barrido.rs` | el rastro de explosiones del suelo (`EftSweep_AddMark`, eft_i.c:1355) |
| 5 | varias piezas | 8 | `efectos/multiple.rs` | el modelo del disco (`EftMesh`, paquete común; `Multiple::discos` da sitio, dirección y tamaño). Sale el sustituto |
| 6 | disparo con modelo | 12 | `efectos/tecnicas.rs` (`Blast`) | el modelo (`EftPropShot_InitProp`, eft_j.c:640). Sale el sustituto |
| 8 | objeto lanzado | 6 | `efectos/lanzado.rs` | el modelo y los anillos (flags 0x20000 y 0x40000, eft_k.c:1106-1210) |
| 7 | sigue al rival | 11 | ninguno | todo el efecto (eft_i.c y eft_j.c:171). El golpe va aparte y funciona |

Orden propuesto: 7, el disco de la 5, y al final los modelos de la 6 y la 8.

## 2. Tipo de parte 15, "enlace" (33 paquetes)

`EftEmit_SpawnType15` (eft_i.c:454) y `EftLink_Create`. Es el único tipo de parte que falta en los paquetes de técnica. Lo usan
la ranura 2 de los Great Ape, Kid Gohan, Teen Gohan, Goku SSJ4, Piccolo, Zarbon, Dodoria, Recoome, Cell Jr., Janemba y
Meta-Cooler, y la 3 de Cell 1st Form (prueba `parte15_enlace`).

## 3. Discos y ki blasts especiales

| Tipo de ki blast | Original | Personajes |
|---|---|---|
| 4 y 5, disco | `EftDisc_Throw`, `EftDisc_SpawnFromNode` (eft_p.c) | 4: Goku (Early, Mid, End), Krillin, Frieza Full Power, Android 18. 5: Trunks con espada, Yajirobe, Tapion, Dabura, Super Janemba |
| 2, objeto | `EftKiObj_Create` | Kid Goku Great Ape, Hercule, Yajirobe |
| 3, bomba | `EftKiBomb_Fire` | Hercule |

Ahora salen como un ki blast normal. El tipo se elige en `BtlFx_FireKiBlast` (btl_char_fx.c:1328).

## 4. Detalles sueltos

- **Modelos en los disparos** (flag 0x20000): 0x26E y 0x26F (los fantasmas de Gotenks y Super Buu), 0x290, 0x19D y tres de la
  clase 8. Prueba `bola_con_modelo`.
- **Tamaño según el personaje** (`BtlScene_GetCharScale` = altura / 19.35, btl_scene.c:721): el port usa 1. Afecta a los emisores con
  los bits de escala (eft_i.c:660), los impactos (eft_o_c.c:154), el aura (eft_z.c:1033) y las estelas de los rushes (eft_k.c:1383). En un
  gigante o en un niño se nota. Hecho solo en la clase 4 (`Rafagas::alto` y `alto_rival`).
- **Desenfoque del escenario** en la clase 0 (flag 0x200, `EftBlast_UpdateBlur`, eft_j.c:1160): solo la 0x153 de Trunks.
- **Disparos sueltos de la clase 2**: `EftShotTech_FireShots` (eft_j.c:1611).
- **Ondas de pantalla** (`ScrWarp_Spawn`) en la carga llena y en la transformación: se cuentan, no se dibujan.
- **Resplandor al absorber** (`EftAbsorb`, eft_l_c.c), para las técnicas que roban ki.
- **Fin del choque de rayos**: pantalla blanca de unos 2 segundos y el modelo dañado del que pierde.
- **Transformación**: los atributos de los tipos 2, 3 y 6 y el sprite del tipo 5 (`efectos/transformacion.rs`, `EftStage_DrawSprite`).
- **Agua** (nuevo en la _58): el combate ya sabe quién está hundido (`Batalla::agua` y `Rival::agua`: `hundido` y
  `superficie`, en `combate/agua.rs`; `agua::del_escenario()` da la altura). Faltan los efectos, que en el juego pide
  `BtlFx_UpdateWaterFx` (btl_char_fx.c:1012): la salpicadura al entrar y salir (`EftWater_AddSplashFor`), la estela al ir
  rápido por la superficie (`EftWater_SetWake`), las burbujas (`EftBubble_StartBurst`) y el polvo bajo el agua
  (`efectos/polvo.rs`).
- **Escenario**: tiempo, tormenta, humo, vapor, géiseres y muro del límite (capa 0, eft_c.c y eft_g.c).

## Nuevo en la _55 que toca efectos

- Los disparos de las técnicas y las ráfagas apuntan por delante del rival cuando se mueve (`EftBeam` / `EftVolley` lo
  hacen en la PS2): `efectos/tecnicas.rs`, `efectos/volea.rs`.
- En el choque de golpes 0xFA los dos luchadores giran uno alrededor del otro; las chispas y las ondas de ese choque
  siguen sin portar.
- Al recuperarse junto al suelo (0x27) el luchador sube 2 m: dibuja sus efectos desde `pos_dibujo`.

## Nuevo en la _54 que toca efectos

- **Las habilidades (Blast 1, ranuras 0 y 1) ya dibujan su efecto y golpean.** Usan la clase 0. Revisa el aspecto de la onda
  explosiva (Vegeta SSJ), del rayo de Frieza 1st Form y del de Piccolo (Early).
- La carga de una técnica acaba con la flag 0xA7 en cualquier clase (`EfeTec::cuenta`): el tiempo ya es el del original.
- El bucle principal de `main.rs` está al límite del salto de MIPS (±128 KB): si sale `out of range PC16 fixup`, pasa el
  código nuevo a una función con `#[inline(never)]`.

## Lista completa

Técnicas de las clases 3 a 8. Ranura 2 = Blast 2 (1), 3 = Blast 2 (2), 4 = Ultimate.

| Clase | Id | Personaje (ranura) |
|---|---|---|
| 3 | 0x199 | Syn Shenron (3) |
| 3 | 0x19e | Slug (3), Slug / Giant (2) |
| 3 | 0x19f | Dr. Gero (3) |
| 3 | 0x1a0 | Garlic Jr. (2), Cooler (3) |
| 3 | 0x1a1 | Hirudegarn (2) |
| 3 | 0x201 | Nappa (3) |
| 3 | 0x203 | Chi-Chi (3) |
| 3 | 0x2ab | Raditz / Great Ape Raditz (4) |
| 3 | 0x2ac | Turles / Great Ape Turles (4) |
| 4 | 0x156 | Krillin (3) |
| 4 | 0x18d | Janemba (3) |
| 4 | 0x197 | Syn Shenron / Omega Shenron (2) |
| 4 | 0x198 | Frieza / 2nd Form (3) |
| 4 | 0x1dc | Fasha (3) |
| 4 | 0x200 | Nappa (2) |
| 4 | 0x26d | Piccolo (End) (4) |
| 4 | 0x2a4 | Syn Shenron (4) |
| 4 | 0x2ec | Nuova Shenron (4) |
| 5 | 0x157 | Krillin (4) |
| 5 | 0x158 | Mecha Frieza (3) |
| 5 | 0x188 | Frieza / Full Power (2) |
| 5 | 0x18c | Tapion (3) |
| 5 | 0x194 | Android #18 (3) |
| 5 | 0x1a3 | Yajirobe (2) |
| 5 | 0x202 | Chi-Chi (2) |
| 5 | 0x2eb | Trunks (Sword) (4) |
| 6 | 0x165 | Chiaotzu (3), Guldo (2) |
| 6 | 0x166 | Kid Goku / Great Ape (3), Fasha / Great Ape Fasha (3), Raditz / Great Ape Raditz (3), Nappa / Great Ape Nappa (2), Pilaf Machine (2) |
| 6 | 0x19a | Android #16 (2) |
| 6 | 0x1f7 | Arale (2) |
| 6 | 0x1f8 | Devilman (2) |
| 6 | 0x1f9 | General Blue (2) |
| 6 | 0x2c1 | Pilaf Machine / Fusion (4) |
| 7 | 0x171 | Pikkon (2) |
| 7 | 0x1b4 | Frieza / Full Power (3) |
| 7 | 0x1c9 | Pilaf Machine (3) |
| 7 | 0x1f4 | Dr. Wheelo (3) |
| 7 | 0x1fa | Arale (3) |
| 7 | 0x1fb | Android #8 (2) |
| 7 | 0x1fc | Nuova Shenron (3) |
| 7 | 0x1fd | Dodoria (3) |
| 7 | 0x1fe | Nam (3) |
| 7 | 0x204 | Spopovich (2) |
| 7 | 0x2c0 | Frieza Soldier (4) |
| 8 | 0x162 | Hercule (3) |
| 8 | 0x167 | Goten / Super Saiyan (3) |
| 8 | 0x168 | Super Buu / Gotenks Absorbed (2) |
| 8 | 0x1f3 | General Blue (3) |
| 8 | 0x282 | Guldo (4) |
| 8 | 0x2a8 | Garlic Jr. / Super Garlic Jr. (4) |

Paquetes con el tipo de parte 15, en el mismo formato (ranura 0 = Blast 1):

Goku (GT) / Super Saiyan 4 (2), Kid Goku / Great Ape (2), Kid Gohan (2), Teen Gohan (2), Teen Gohan / Super Saiyan
(2), Piccolo (Early) (4), Piccolo (End) (2), Vegeta (Scouter) / Great Ape Vegeta (2), Vegeta (Scouter) / Great Ape
Vegeta (4), Goten / Super Saiyan 3 (0), Master Roshi (4), King Vegeta / Great Ape King Vegeta (2), Bardock / Great Ape
Bardock (2), Raditz / Great Ape Raditz (2), Nappa (4), Nappa / Great Ape Nappa (4), Zarbon (4), Zarbon / Post-
Transformation (2), Dodoria (2), Recoome (2), Cell / 1st Form (3), Cell Jr. (2), Super Buu (0), Super Buu / Gotenks
Absorbed (3), Turles / Great Ape Turles (2), Meta-Cooler (2), Janemba (2), Janemba / Super Janemba (2), Baby Vegeta /
Great Ape Baby (2), Devilman (4), Tambourine (2), Future Gohan (2), Future Gohan / Super Saiyan (3).
