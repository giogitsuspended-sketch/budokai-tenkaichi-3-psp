# test_1 — banco de pruebas para PSP en Rust (rust-psp)

Menú a la izquierda, personaje extraído del juego en el centro, mapa básico con luz ambiente + sol, muñeco
cilíndrico como oponente de prueba y barra de debug arriba.

## Controles

| Botón | Acción |
|---|---|
| Arriba / abajo | moverse por el menú (mantener = repetir) |
| X | aceptar |
| O | volver al menú anterior |
| Izquierda / derecha | cambiar valores (Volumen, Mostrar Debug) |
| L | gira la cámara 90° en horizontal alrededor del personaje |
| R | gira la cámara 90° en vertical alrededor del personaje |

## Menú

- **Personaje** → lista de personajes extraídos (Goku (Mid), Gohan (Mid), Goku (Early)). Al elegir uno se carga su
  modelo y se abre encima: Estado (30 estados), Animación, Transformación (las del personaje, según sus datos
  extraídos), Personalización, Color (trajes 1–4), Volver al menú.
- **Mapa** → Mapa (lista de mapas: "Mapa básico" y "Yermo (juego)", el terreno extraído del juego, por defecto;
  detalles en [../escenarios/MAPA.md](../escenarios/MAPA.md)), Cielo, Volver a menú.
  - **Cielo** → los cielos del juego ya extraídos ("Yermo (mediodía)", por defecto), "Sin cielo", "Montañas lejanas:
    Sí/No" (el fondo lejano del escenario; también con izquierda/derecha), "Dibujo del cielo: GE/CPU" (GE por
    defecto; CPU = el recorte anterior, para comparar), Volver. Detalles en
    [../escenarios/CIELO.md](../escenarios/CIELO.md).
- **Música** → Canción, Volumen (0–10), Volver al menú.
- **Test de batalla** → Oponente pasivo, Oponente agresivo (los dos muestran el muñeco), Cámara libre, Volver a menú.
- **Mostrar Debug: Sí/No** (por defecto Sí).
- **Salir a XMB**.

**Animaciones**: se reproducen las del juego (archivo original de cada forma, descomprimido y muestreado como lo hace
el juego, piel por hardware con dos huesos por vértice). **Estado** pone la animación de ese estado (ids sacados de
`src/battle/btl_act_*.c`; las direcciones laterales y hacia atrás son inferidas y se confirman a la vista).
**Animación** recorre todos los ids que existen con izquierda/derecha (mantener = rápido), pausa, velocidad
(x0.25..x4) y reiniciar. La barra inferior muestra `mov <id> f<fotograma>/<longitud>`.

**Test de batalla → Oponente pasivo**: control del personaje como en el juego (andar, andar cerca, dash, salto,
subir/bajar, subida/bajada rápida, dash dragón y dirigido, pasos, desvanecimientos, guardia, carga de ki, combo, golpe
cargado, remates, patada del dash, agarre, ki blast, técnicas, transformación en combate) con la asignación PSP de
`../controles_psp.md` (L = L2, cruceta ↑/↓ = R1/R2, R = fijar objetivo, SELECT = R3); START vuelve al menú. Controles e investigación en
[CONTROL_BATALLA.md](CONTROL_BATALLA.md).

Funcionan también: cambio de personaje, **Transformación** (Goku → SSJ; Gohan → SSJ, SSJ2), **Color** (los trajes que existen
de la forma actual: 4 para Goku, 3 para Gohan) y **Personalización → Variante dañada**. Pendiente (el botón avisa en
pantalla): accesorios, música, control del jugador, IA del
oponente y cámara libre.

## Debug (arriba)

- **RAM**: memoria de usuario usada respecto a la de una PSP-1000 (24576 KB), `24 MB − sceKernelTotalFreeMemSize`.
- **Heap**: arenas propias de los dos luchadores (modelo 640 KB y animaciones 1200 KB cada uno, más un bloque aparte para los cinco que no caben) y búferes de animación. rust-psp no expone el uso de su heap interno.
- **CPU**: `scePowerGetCpuClockFrequency` en MHz.
- **Tris / Llamadas**: triángulos y llamadas de dibujo del cuadro anterior (3D + 2D).
- **FPS**: se actualiza cada segundo.
- **Pose / CPU / GE** (µs del cuadro anterior): cálculo de la pose del personaje, CPU armando el cuadro, espera al GE.
  Presupuesto a 60 FPS: 16667 µs. En PPSSPP el GE sale casi 0 (dibuja aparte) y la CPU va más rápida que una PSP.

Animaciones a la velocidad del juego (`RITMO_JUEGO` = 1 fotograma por cuadro de 60 Hz: el juego avanza 2 por
actualización de 30 Hz, `BtlMove_ResetAnimStep`; interpolando) y personaje
centrado entre el menú y el borde derecho (`ENCUADRE_X`), ambos en `src/main.rs`.

## Ficheros

| Fichero | Contenido |
|---|---|
| `src/main.rs` | bucle, cámara orbital, paneles del menú, barra de debug |
| `src/menu.rs` | árbol de menús, navegación y estado |
| `src/modelo.rs` | carga (a la arena) y dibujo de personajes BT3M v2 (esqueleto, piel por GU), texturas de 4 bits con paleta |
| `src/batalla.rs` | test de batalla: acciones, velocidades del personaje, cámara de lock-on |
| `src/anim.rs` | animaciones del juego: BPE, pistas, cuaterniones empaquetados, pose y matrices de hueso |
| `src/escena.rs` | suelo, bloques, cilindro, luces |
| `src/texto.rs` | texto dibujado con el GE (fuente 8×8 de rust-psp, `assets/debugfont.bin`) |
| `src/graficos/texpack.rs` | paquetes de texturas "BT3T" (`hud_tex.bin`, `aura_tex.bin`): imagen de 4 / 8 bits con la paleta de otra entrada |
| `src/interfaz/hud.rs` | HUD de combate del juego (vida, ki, Max Power, stock de blast), de `hud_b.c` / `hud_a_d.c` |
| `src/graficos/aura.rs` | aura del luchador (llamas de `eft_m.c` / `eft_n.c`), con `aura_tex.bin` y `aura_prm.bin` |
| `src/graficos/carga.rs` | aura de carga (`EftCharge`) y biblioteca de conjuntos de emisores (`EftEmit_*`), con `c<pers>_carga.bin` |
| `src/graficos/ptcl.rs` | partículas del juego (tipo 5, `EftPtcl` de `eft_u_b.c`) |
| `salida/assets/c<pers>_n<archivo>.bin` | 42 modelos BT3M v2 + `c<pers>_anim.bin` (archivo de animaciones original de cada forma), de `exportar_personajes.sh`; se leen en tiempo de ejecución |

## Compilar y probar

```sh
sh exportar_personajes.sh   # (WSL) solo si cambian los modelos
sh build.sh                 # (WSL) -> salida/EBOOT.PBP  (copiar EBOOT.PBP y la carpeta assets juntos)
```
```powershell
.\probar_ppsspp.ps1                                              # captura del arranque
.\probar_ppsspp.ps1 -Teclas "z {DOWN} z" -Salida "gohan.png"     # con pulsaciones (z = X, x = O, q = L, w = R)
```

## Notas sobre rust-psp (commit e4cc06f)

- `sceGumLookAt` descarta su resultado; la cámara se arma con `look_at()` propio y `sceGumLoadMatrix`.
- `sceGuDebugPrint`/`sceGuDebugFlush` escriben con la CPU en la VRAM; en PPSSPP no se ve. El texto se dibuja con
  el GE (`src/texto.rs`).
