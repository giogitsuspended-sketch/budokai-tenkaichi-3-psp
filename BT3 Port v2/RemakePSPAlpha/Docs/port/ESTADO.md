# Estado del port (RemakePSPAlpha_43, 08-12-2026: combate fusionado con UPDATE 3, efectos y escenario; oponente con IA)

Objetivo: lo más cerca posible de un port 1:1 de Budokai Tenkaichi 3 (SLUS-21678). Detalle de cada acción y sus
fuentes en `CONTROL_BATALLA.md`; inventario de movimientos con su fidelidad y lo que falta en `FALTANTES_COMBATE.md`.

## Hecho

- **Visor**: personajes (Goku Mid con SSJ, Gohan con SSJ / SSJ2, Goku Early), trajes, variante dañada, todas las
  animaciones a la velocidad del juego, cámara orbital.
- **Batalla contra un rival espejo** (el mismo personaje, sin IA) con la cámara del juego (lock-on, libre, cortes del
  personaje y comunes, temblor, animaciones de cámara de las secuencias de rush):
  - Movimiento: andar, andar cerca, dash (con medias vueltas y bono), salto, subir / bajar, subida / bajada rápida,
    dash dragón, dash dirigido, dash circular 0x33 (con su golpe 0x6B..0x6F), guardia y posturas, carga de ki con **Max Power** (barra, modo potenciado, gasto de un
    stock, desgaste). Velocidades, aceleraciones, giros, alturas y gastos de ki del parámetro de cada forma.
  - Ataques: combo de 10 golpes en dos mitades, golpe cargado (5 direcciones, carga perfecta), golpe cargado a tope
    0x4D..0x52 (sin probar en pantalla), Dragon Smash 0x53..0x57, dash de persecución 0x34 y combo rápido 0x46 (`_28`,
    `_30`), persecución del rival que sale volando (dash
    dirigido y Vanishing Attack 0x5A..0x5D), remates (por paso, ↑ / ↓), patada del dash, golpe en picado, agarre con
    lanzamiento 0xB7 y Giant Throw 0xB6 / 0xB9, pasos, paso adelante, pasos de desvanecimiento, ki blasts con los 12 registros del personaje: normal (series, manos alternas, dispersión,
    persecución), cargado (0xAF), en el dash (0xB0 / 0xB1) y en el salto (0xB2 / 0xB3), con su radio y sus límites.
  - Técnicas: rayos (inicio, carga, disparo, bucle, final, enfriamiento; los que agarran pasan a la secuencia), Ultimate con pose previa, rush con dash
    guiado y secuencia de golpes del atacante. Daño de `BtlSuper_GetDamage` repartido en sus golpes (`BtlSuper_GetHitCount`;
    llegan todos juntos al alcanzar), con el +1/5 del Max Power; el modo potenciado acaba al terminar la técnica.
    Cargables (tipo 2, 0x10F..0x111): △ mantenido carga (llena en 1 s), al soltar dispara; daño × hasta 1.5 y +1/10
    soltando con la carga llena.
  - Transformación en combate (secuencial, a un destino, volver a la base), con el tiempo parado y la cámara del juego.
  - Habilidades (L + O / L + arriba + O, acciones 0xFD..0x102) con los datos del juego (sin barras de Blast ni stats).
  - Rival: reacciones del juego (tambaleos 0xC0..0xCA, aturdido 0xCB / 0xCC, contra el suelo 0xCD, lanzado hacia
    arriba 0xCE, empujado 0xCF..0xD1, retroceso 0xD4, sale volando 0xD5 / 0xD6 / 0xDF, cae 0xD9, derribos
    0xDA..0xDD, tumbado 0xD8, levantarse 0xE1), regla de la segunda vez, resolución del golpe de BtlHit_ApplyHit
    (reacción según el estado, empuje, espalda, sacudida), guardia como muñeco de entrenamiento (opción "Oponente
    en guardia": retroceso, rotura, guardia aplastada, daño a la guardia, el jugador repelido 0xCA, los rush de
    técnica parados por la guardia), víctima de las secuencias de rush (con su acción de aterrizaje, también la de los rayos que agarran), golpes de
    técnica con la tabla de la técnica, ki blasts con su registro, vida, K.O., deslizar por el borde y contador de golpes; la reacción sale de los flags de animación de su estado
    (se le puede golpear derribado); su ki y su blast (guardia que cuesta ki, estado sin ki 0xEA) en el HUD; el daño
    que recibe pasa por `BtlMember_Damage` (escala del combo, mitad derribado, defensa, la guardia no mata). El
    jugador gana ki y el medidor de carga con cada golpe que conecta. Jugador y rival se mueven con la raíz de sus animaciones (sin comprobar en
    pantalla todavía). Casi todo depende de los **registros de ataque** (exportados desde el `_12 + cámara`: hay que volver a
    extraer).
- **Oponente con IA** (`_39`, «Oponente agresivo»): el rival lucha con la misma batalla que el jugador movida por
  una entrada virtual (como `BtlAi_SendInput`), con una IA **provisional** (la del juego son tablas de reglas sin
  descompilar); el jugador recibe sus golpes con las reacciones y la guardia del rival y pierde vida; golpes cruzados
  por prioridad (`BtlHit_ResolveTrades`). Ver `CONTROL_BATALLA.md`, «Modo agresivo».
- **Herramientas**: EBOOT compilable, simulador de la lógica en el PC, registro de diagnóstico.

## Falta (por orden de lo que más acerca al 1:1)

1. ~~**Registros de ataque**~~: exportados en el `_13 + cámara` (`c<pers>_param.bin` de 10256 bytes, huellas
   regeneradas). Hay que volver a extraer con el `BT3Extractor.exe` nuevo.
2. **Lo que falta del rival**: la unión exacta de la pareja por los nodos de agarre (hoy aproximada), golpes contra
   su volumen (por contacto de volúmenes desde el `_34`, falta el resto de `BtlHit_TestHit`: esquivas, guardia por volumen), el fin del asalto y el cambio de miembro, paredes / suelo al salir
   volando, el rival con otro personaje. Vida y reacciones del jugador e IA provisional: `_39` (modo agresivo).
3. **Otros datos por exportar**: ~~flags de animación~~ (exportados en el `_13 + cámara`: `comun_animflags.bin`,
   `anim::flags_anim`; ya eligen las reacciones del rival desde el `_14`),
   tabla de ataques del roster (+0x2C: acciones 0x70..0xAD, exportada en el `_24 + cámara` como `comun_ataques.bin`, ataques 0x7B / 0x7C tras el 5.º golpe), colocación de
   las secuencias de rush (`place[]`), volúmenes de golpe de las animaciones.
4. **Acciones que faltan** (lista completa y requisitos en `FALTANTES_COMBATE.md`): Z Counter 0x24 / 0x2B..0x2F,
   Sonic Sway 0x3B / 0x3D, desviar ki blasts 0x3C, guardias a tiempo 0x40 / 0x41,
   combos de seguimiento (tabla del roster +0x2C), choque de rushes y de rayos, 0x42, cambio de miembro y fusiones
   (Violent Rush y el remate de técnica en Max Power con las formas rápidas: `_41`). Hechos después: desvío 0x3C,
   Z-Burst 0x35 y arrastre 0xBE / 0xBF (`_42`), Z-Search 0x36 y lanzamiento en picado 0xBB / 0xBC (`_43`).
   También: Max Power del rival.
5. **IA del rival del juego**: la del `_39` es provisional; la del juego necesita las tablas de reglas de
   `gCommonRes` (rodata sin descompilar) que leen `AiThink_Think` / `BtlAi_RunSeq`.
6. **Escenarios** del juego (hoy un plano con cajas), **efectos** (auras, estelas, impactos, rayos de verdad),
   **sonido y voces** (motor de audio, música y sonidos del menú desde el `_44`; faltan los sonidos y voces del
   combate y la música de cada escenario), **HUD** del juego, **menús** originales.

## Lo que ayuda

- `registro.txt` y capturas de PPSSPP cuando algo falla (con el EBOOT de Claude se puede traducir la dirección del
  fallo a la línea del código).
- GitHub conectado a la sesión para subir los cambios.
- Regenerar las huellas cuando se acepte un exportador nuevo (solo con el disco de referencia).
- Ghidra en el PC (versión publicada, no el código fuente) para lo que la descompilación aún no cubre: quién levanta
  los flags de cámara 0xD7..0xD9, las tablas de decisión completas, `BtlInput_BuildCommands`.
