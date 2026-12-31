# Mapa del proyecto (para sesiones nuevas de Claude)

Escrito por Claude (Opus 5.5) para mofazz: léelo primero para no releer todo el proyecto. Dónde está cada cosa y qué
archivo tocar. Generado a partir de la primera línea `//!` de cada módulo más una guía a mano; si añades un módulo,
añade su línea.

## Reglas y estado

- `CLAUDE.md` e `INSTRUCCIONES.txt`: reglas del proyecto (áreas de cada uno, compilar y probar, nunca datos del juego
  en zips ni en el repositorio).
- `Docs/port/CAMBIOS.md` (la sección de arriba es la última versión), `Docs/port/FALTANTES_COMBATE.md` (qué falta del
  combate), `Docs/port/EFECTOS_PENDIENTES.md` (qué falta de efectos), `Docs/port/CONTROL_BATALLA.md` (controles).
- Referencia del juego: el decomp Tenkaichi3Decomp (`src/battle/*.c`, `docs/systems/*.md`); cada mecánica del port
  cita la función y el archivo que porta.

## Dónde está cada mecánica de combate

| Qué | Dónde |
|---|---|
| Acciones del jugador (entrar / decidir / ejecutar por acción, tablas de entrada) | `combate/batalla.rs`: `entrar`, `decidir_accion`, `ejecutar`, `historial` |
| Ventanas de defensa, esquivas, Z Counter, Sonic Sway | `batalla.rs` (`Defensa`, `entradas_defensa`, `esquivar`), `rival.rs` (`Rival::esquiva`) |
| Reacciones a golpes (tambaleo, volar, caer, tumbado, levantarse, recuperarse) | `combate/rival.rs` (`recibir`, `paso`) |
| IA del oponente del modo agresivo y el intercambio de golpes con el jugador | `combate/cpu.rs` (`paso`, `golpear_jugador`, `paso_reaccion`) |
| Prueba de golpes por volúmenes | `combate/contacto.rs`, `combate/colision_golpe.rs`, `Docs/port/VOLUMENES_GOLPE.md` |
| Secuencia del rush (colocación) | `combate/lugar.rs`, `Docs/port/SECUENCIA_RUSH_DISENO.md` |
| Bucle de 60 Hz (pasos de la batalla, golpes de un lado a otro, HUD) | `main.rs` (busca `bat.paso(` y `Evento::Golpe`) |
| Simulador y pruebas (sin PSP) | `Scripts/simulador_batalla/sim/src/main.rs` (`cargo test --release`) |

## Módulos

| Archivo | Líneas | Qué es |
|---|---|---|
| `Logic/src/animacion/anim.rs` | 857 | (include/battle/bobj_a.h, src/battle/bobj_a.c, src/sys/math3d.c, src/sys/bpe.c): |
| `Logic/src/animacion/cache_anim.rs` | 18 | Clave de la caché de movimientos (animacion/anim.rs) por archivo de animaciones. Solo del port: el j |
| `Logic/src/animacion/nodo_cadena.rs` | 64 | Posición de un nodo del esqueleto en el espacio del modelo sin calcular la pose entera: solo la cade |
| `Logic/src/animacion/retarget.rs` | 188 | Adaptación de un movimiento hecho para otro esqueleto (BtlObjAnim_Retarget, src/battle/bobj_a.c:109) |
| `Logic/src/camara/camara_juego.rs` | 988 | Cámara del luchador según el juego (src/battle/btl_char_cam.c, btl_char_cam_modes.c, btl_char_cam_cu |
| `Logic/src/combate/batalla.rs` | 9429 | Test de batalla con oponente pasivo: control del personaje jugable según el juego original |
| `Logic/src/combate/colision.rs` | 846 | Colisiones del escenario con la malla de colisión del juego (Docs/escenarios/COLISIONES_DISENO.md). |
| `Logic/src/combate/colision_golpe.rs` | 511 | Pruebas de colisión del juego (punto 3 de `Docs/port/VOLUMENES_GOLPE.md`): caja contra caja (`ColBox |
| `Logic/src/combate/contacto.rs` | 165 | Volúmenes del golpe cuerpo a cuerpo colocados en el mundo, cada cuadro, para las pruebas de `colisio |
| `Logic/src/combate/cpu.rs` | 624 | Oponente con IA del modo agresivo del test de batalla («Oponente agresivo»). |
| `Logic/src/combate/lugar.rs` | 129 | Colocación de cada paso de la secuencia de un rush (etapa 2, `Docs/port/SECUENCIA_RUSH_DISENO.md` §1 |
| `Logic/src/combate/rival.rs` | 1922 | Rival del test de batalla: el mismo personaje que el jugador (combate espejo: comparte modelo y anim |
| `Logic/src/datos/cuerpo.rs` | 108 | Bloque de cuerpo del personaje (`assets/c<pers>_cuerpo.bin`, export_psp_cuerpo.py): las partes con l |
| `Logic/src/efectos/dibujo/animado.rs` | 140 | Dibujo de las partes animadas (EftAnimPart_Draw → EftSprAnim_Draw / DrawLayerAt / DrawQuad / DrawQua |
| `Logic/src/efectos/dibujo/cadena.rs` | 132 | Dibujo de las cadenas (EftChain_DrawStrands → EftChain_DrawStrand / DrawStrandClipped, src/battle/ef |
| `Logic/src/efectos/dibujo/cinta.rs` | 302 | Dibujo de las cintas (EftRibbon_Draw y sus tres clases: EftRibbon_DrawStrip, DrawKind1, DrawKind2, |
| `Logic/src/efectos/dibujo/ptcl.rs` | 228 | Dibujo de las partículas (EftPtcl_Draw, src/battle/eft_v.c) en el GE; la simulación está en graficos |
| `Logic/src/efectos/dibujo/quads.rs` | 125 | Dibujo de los quads (EftQuad_Draw / DrawAllFacing / DrawAllSprite / DrawFacing / DrawSprite, src/bat |
| `Logic/src/efectos/dibujo/rayos.rs` | 105 | Dibujo de los rayos (EftRays_Draw → EftRays_DrawRay, src/battle/eft_o.c) en el GE; la simulación y l |
| `Logic/src/efectos/dibujo/sprite.rs` | 105 | Dibujo de los sprites (EftBill_Draw, src/battle/eft_z.c) en el GE; la simulación y la geometría |
| `Logic/src/efectos/emisor.rs` | 1081 | Biblioteca de conjuntos de emisores del juego (EftEmit_*, src/battle/eft_h.c y eft_i.c): lectura de  |
| `Logic/src/efectos/impacto.rs` | 227 | Impactos (EftImpact, src/battle/eft_v_b.c): las chispas de golpe (grupo 0) y la explosión que deja u |
| `Logic/src/efectos/kiblast.rs` | 360 | Ki blasts con los efectos del juego (EftKiBlast, src/battle/eft_r.c): dos listas por luchador, la 1  |
| `Logic/src/efectos/linea_tiempo.rs` | 251 | Línea de tiempo de una técnica (EftTechEvt, src/battle/eft_k.c) con los temporizadores que arranca E |
| `Logic/src/efectos/partes/animado.rs` | 613 | Partes animadas: tipo 14 de los paquetes de efectos (EftAnimPart, src/battle/eft_aa.c) y su objeto,  |
| `Logic/src/efectos/partes/cadena.rs` | 1052 | Cadenas: tipo 18 de los paquetes de efectos (EftChain / EftArc, src/battle/eft_s.c, las dos mitades; |
| `Logic/src/efectos/partes/cinta.rs` | 647 | Cinta: tipo 17 de los paquetes de efectos (módulo EftRibbon, src/battle/eft_ab_c.c, las dos partes:  |
| `Logic/src/efectos/partes/quads.rs` | 945 | Quads: tipo 9 de los paquetes de efectos (módulo EftQuad: emisor en src/battle/eft_x_c.c, quads, cla |
| `Logic/src/efectos/partes/rayos.rs` | 419 | Rayos: tipo 2 de los paquetes de efectos (EftRays, src/battle/eft_o.c; tipos en include/battle/eft_o |
| `Logic/src/efectos/partes/sprite.rs` | 532 | Sprites: tipo 16 de los paquetes de efectos (módulo EftBill, src/battle/eft_z.c, el mismo módulo que |
| `Logic/src/efectos/tecnicas.rs` | 667 | Ranuras de técnica de un luchador (EftShotChar / EftShotSlot, src/battle/eft_g.c y eft_h.c) y los mó |
| `Logic/src/efectos/transformacion.rs` | 418 | Efecto de la transformación (EftTransform, battle/eft_ab_b.c): las partículas del "antes" y del "des |
| `Logic/src/graficos/aura.rs` | 1005 | Aura del luchador: las llamas de src/battle/eft_m.c (EftAura_SpawnFlame(s), StepFlames, UpdateState) |
| `Logic/src/graficos/carga.rs` | 141 | Aura de carga del juego (EftCharge, src/battle/eft_r.c): el conjunto de emisores del paquete de efec |
| `Logic/src/graficos/celshading.rs` | 441 | Cel shading de los peleadores (Docs/port/CELSHADING_DISENO.md): lógica pura, probada en el simulador |
| `Logic/src/graficos/celshading_ge.rs` | 158 | Cel shading: la parte del GE del contorno (Docs/port/CELSHADING_DISENO.md, tarea 4 del plan). |
| `Logic/src/graficos/cielo.rs` | 703 | Cielo de los escenarios del juego: la cúpula (grupo de dibujo 0), el fondo lejano (grupo 1, montañas |
| `Logic/src/graficos/escena.rs` | 303 | Geometría fija: el mapa básico (suelo + bloques) y el muñeco de prueba (cilindro). |
| `Logic/src/graficos/escenario.rs` | 1174 | Terreno de los escenarios del juego (el escenario sin el cielo): grupo de dibujo 2 y los mezclados 3 |
| `Logic/src/graficos/estado_ge.rs` | 162 | Piezas puras para ahorrar trabajo al GE sin cambiar la imagen (optimización del port, no del juego; |
| `Logic/src/graficos/glare.rs` | 150 | Brillo del sol (glare) del escenario (Errores actuales/1.png: "el bloom brilla más o menos según hac |
| `Logic/src/graficos/glare_ge.rs` | 140 | Brillo del sol (glare): la pasada del GE (la lógica y los datos están en `glare.rs`). |
| `Logic/src/graficos/modelo.rs` | 1107 | Personajes en formato BT3M (generados por `Scripts/extraccion/export_psp_model.py`, `exportar_person |
| `Logic/src/graficos/pared.rs` | 246 | Pared de mosaico del límite del escenario (EftBound, src/battle/eft_g.c:1093-1475): por cada luchado |
| `Logic/src/graficos/pared_ge.rs` | 108 | Dibujo de la pared de mosaico del límite (EftBound_Draw → EftBound_DrawMeshCulled → EftBound_DrawTri |
| `Logic/src/graficos/ptcl.rs` | 1151 | Emisor de partículas del juego: tipo 5 de los paquetes de efectos (módulo EftPtcl, src/battle/eft_u_ |
| `Logic/src/graficos/reserva_esc.rs` | 182 | Reserva del escenario (Docs/port/EXPORTAR_TODO_DISENO.md §6.4b): un solo bloque de la partición de u |
| `Logic/src/graficos/ritmo_pose.rs` | 225 | Ritmo del cálculo de la pose de los peleadores para el dibujo (opción del menú "Animacion PJ") y del |
| `Logic/src/graficos/seam.rs` | 128 | Piel de los vértices "seam" de un modelo BT3M v3 (Scripts/extraccion/export_psp_model.py). |
| `Logic/src/graficos/sombra_suelo.rs` | 137 | Sombra de los peleadores en el suelo (Errores actuales/1.png, "Sombra"). |
| `Logic/src/graficos/texpack.rs` | 274 | Paquetes de texturas "BT3T" (Scripts/extraccion/export_psp_interfaz.py): una entrada por entrada del |
| `Logic/src/graficos/texto.rs` | 80 | Texto con el GE: la fuente 8x8 de rust-psp (`assets/debugfont.bin`, 96 caracteres ASCII desde el esp |
| `Logic/src/graficos/tinte.rs` | 101 | Oscurecimiento del escenario durante las técnicas: ranura 0 de StgTint (battle/stg_c.c). |
| `Logic/src/graficos/tiras.rs` | 227 | Lotes de los peleadores en tiras de triángulos (Docs/port/TIRAS_DISENO.md, etapa 1): el PS2 guarda c |
| `Logic/src/graficos/vertices16.rs` | 208 | Vértices de los peleadores a 16 bits al cargar (optimización del port, no del juego: el VU1 de PS2 l |
| `Logic/src/interfaz/hud.rs` | 1014 | HUD de combate: la parte de indicadores del juego (vida, ki, Max Power, stock de blast, chispas del  |
| `Logic/src/interfaz/hud_aviso.rs` | 828 | HUD de combate, la parte de avisos (src/battle/hud_d_b.c y hud_e.c, HudNotice_*): los anuncios a pan |
| `Logic/src/interfaz/hud_combo.rs` | 701 | HUD de combate, la parte de combo (src/battle/hud_c_b.c, HudCombo_*): el contador de golpes, el daño |
| `Logic/src/interfaz/idioma.rs` | 232 | Idioma de la interfaz: español (el de siempre) o inglés. No es del juego original: es una opción del |
| `Logic/src/interfaz/indices.rs` | 290 | Índices de la Memory Stick (Docs/port/EXPORTAR_TODO_DISENO.md §6.3; formato en Scripts/extraccion/in |
| `Logic/src/interfaz/menu.rs` | 693 | Controles: arriba/abajo mover, X aceptar, O volver, izquierda/derecha cambiar valores (volumen, debu |
| `Logic/src/interfaz/registro.rs` | 52 | Registro de diagnóstico: añade líneas a `registro.txt` junto al EBOOT (abre, escribe y cierra en cad |
| `Logic/src/main.rs` | 2642 | Test 1: visor/banco de pruebas para PSP en Rust (rust-psp). |
| `Logic/src/sonido/adx.rs` | 175 | CRI ADX (el audio en streaming del juego: música, voces y efectos largos; src/sys/adx.c, docs/system |
| `Logic/src/sonido/banco.rs` | 78 | Archivo de banco de sonido del juego (src/sys/snd.c, include/sys/snd.h: SndBankFile, SndVagInfoChunk |
| `Logic/src/sonido/mezclador.rs` | 787 | Mezclador de audio de la PSP: reemplaza los dos caminos de sonido del juego (docs/systems/audio.md)  |
| `Logic/src/sonido/vag.rs` | 50 | PS-ADPCM (VAG), el formato de las muestras de los bancos de sonido (el cuerpo que el juego sube a la |

## Compilar y probar

- PSP: `cd Logic && cargo psp --release` (EBOOT en `target/mipsel-sony-psp/release/`).
- Simulador: `cd Scripts/simulador_batalla && cargo test --release`; las pruebas que necesitan datos del juego
  buscan `assets/` en `sim/` y se saltan sin él.
- PPSSPP: el EBOOT junto a una carpeta `assets/`; menú: ↓ ×3, ✕ (test de batalla), ✕ (pasivo) o ↓ ↓ ✕ (agresivo).
