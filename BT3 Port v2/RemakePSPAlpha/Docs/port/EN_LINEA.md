# Dos jugadores: ad hoc e internet (estudio de viabilidad)

Escrito por Claude, 24-12-2026, como estudio antes de tocar el combate. **Desde el 30-12-2026 está programado**, ad hoc y Online («Online» en `CAMBIOS.md`); y ese
día se jugó entre una PSP-1000 y PPSSPP por internet. aemu va incluido en el proyecto (`Online/`).

## Resumen

Se puede, **sin pagar ningún servidor** (decisión del usuario, 24-12-2026). Se programa solo el modo ad hoc normal de la PSP, y con él hay tres formas:

1. **Ad hoc**, dos PSP cerca.
2. **Por internet con el complemento aemu** y uno de los servidores públicos y gratuitos con repetidor. Es la vía principal: cada jugador necesita su PSP con
   CFW, el complemento y wifi, y nada más.
3. **Por internet con XLink Kai**, también gratis, pero con un PC en cada lado. Queda de reserva.

El servidor propio (`sceNetApctl`, `sceNetInet`) **queda descartado**: cuesta dinero y la vía 2 da lo mismo.

Solo viajan los botones de cada jugador; cada consola calcula la pelea entera. La pelea habla con una capa de transporte de cuatro funciones (abrir,
enviar, recibir sin esperar, cerrar).

## Por qué funciona: la pelea se repite exacta

El port de PC del juego ya tiene partidas por internet, y su método es ese (`docs/netplay_notes.md` y `port/src/gs/net.c` de la descompilación): de cada
jugador se envían los botones y el stick de cada actualización, y las dos copias van al mismo paso. La repetición del propio juego guarda lo mismo
(`btl_replay.c`). El port de Vita que tenemos no trae código de red aparte.

Medido en este port (PPSSPP, sin tocar el código; guiones t2, golpes y agarre, y t9, dashes: 16 pruebas de 300 actualizaciones):

| Pregunta | Resultado |
|---|---|
| ¿Los mismos botones dan la misma pelea? | Sí: las trazas de dos ejecuciones son iguales byte a byte en las 16 |
| ¿El luchador 2 hace con botones lo mismo que el 1? | Sí: mismo daño en las 16, y las mismas animaciones salvo la de la primera actualización. La posición se separa 5 unidades como mucho |

Sin comprobar: a 30 FPS contra 60, con transformaciones, y entre dos consolas de verdad.

## La sala del menú (28-12-2026, escrita por Claude)

«1P VS 2P» abre una sala ad hoc (`MenuPSP/Logic/psp/sala.c`, `red_adhoc.c`): uno la crea, el otro entra en la del mismo número. Al aceptar los
dos, el anfitrión envía el progreso, la partida y el azar, y desde ese cuadro los dos menús corren a la vez: solo viajan botones. Cada 32 cuadros se
compara una suma del progreso, el azar y los mandos. Al empezar la pelea se deja `red_sesion.bin`, con el que el combate se vuelve a conectar, y al
volver a la elección de personaje la sala se abre otra vez.

Comprobado entre dos PPSSPP en el mismo PC: menús iguales 20.000 cuadros seguidos (625 sumas), duelo y pelea por equipos, segunda pelea seguida,
final por tiempo con el mismo resultado en las dos, vuelta juntos a la elección de personaje, y perder al otro en la elección de escenario y en
plena pelea (se vuelve a «Versus Menu» con el aviso). Sin comprobar: PSP de verdad, pelea por DP y con mala cobertura.

## Cómo se juega en Online (30-12-2026, escrito por Claude)

0. En la PSP, una vez: `WIFI=<tu wifi> sh generar_todo.sh aemu E:` instala aemu en la tarjeta. La consola necesita una conexión de Modo Infraestructura a ese wifi.
1. En la PSP el juego elige el servidor con menos ping de su lista; con R se elige otro a mano, y se queda guardado (31-12-2026). En PPSSPP (1.20.1 o posterior) lo elige el jugador en los ajustes de red, y para verse tiene que ser el mismo.
2. «1P VS 2P», Online, y una de las cuatro: Quick Match, Create Match, Find a Match o Private Room («Online» en `CAMBIOS.md`). En la privada sale un código de seis; el otro lo escribe en «Join with a code».

Por dentro es el mismo ad hoc que Local. Cambian el nombre del grupo (`BT3` y el código), la cadencia de los reenvíos y los textos.

## Los caminos por internet

| Camino | Qué necesita cada jugador | Estado |
|---|---|---|
| **Ad hoc + aemu y su repetidor** (recomendado) | PSP con CFW, el complemento aemu y wifi de 2,4 GHz. Sin PC | Mantenido en 2026; el mismo servidor vale para PSP, Vita y PPSSPP. ARK-5 trae WPA2 |
| Ad hoc + XLink Kai (XLHA) | PSP con CFW y su complemento, un PC con un adaptador wifi compatible | Funciona, pero pide un PC a cada lado |
| Internet propio con un servidor nuestro | PSP con wifi | Descartado: cuesta dinero |

El código del port de PC tiene licencia AGPL: sirve de referencia, y si se copia hay que respetarla.

### Qué se envía

Los botones, y nada de golpes, vida ni técnicas. Enviar «ha empezado un Kamehameha» o corregir la vida del otro parece más seguro y es peor: serían dos
versiones de la misma pelea que hay que casar. Con los botones, el combo, el desvanecido o el choque salen solos, iguales en las dos. La vida, la
posición y el azar se envían una vez por segundo, solo para **comprobar**.

Paquete, en little-endian y de menos de 64 bytes: versión (u8), tipo (u8), sesión (u16), actualización (u32), última recibida del otro (u32), hora de envío y
eco (u16 y u16), y los botones de las últimas 8 actualizaciones (u16, i8 y i8 de cada una). Repetir las 8 hace que perder paquetes sueltos no importe. (Desde el 30-12-2026 son hasta 16,
y va también lo que sobra o falta en cada consola: `Holgura`, en `red/protocolo.rs`.)

### Qué tiene que cumplir el juego para que aemu sirva

aemu sustituye las funciones ad hoc del sistema y lleva sus paquetes por el wifi de casa. No se le programa nada, pero hay que respetar lo que supone:

- Cargar los módulos de red con `sceUtilityLoadNetModule` (`COMMON` y `ADHOC`), como un juego comercial.
- Un código de producto fijo de 9 caracteres (A-Z y 0-9): es lo que agrupa a los jugadores en el servidor.
- Solo `sceNetAdhocctl*`, PDP y, si acaso, PTP. Nada de `sceNetAdhocMatching*` al principio: es otra pieza que puede fallar.
- Paquetes pequeños y a 30 por segundo; aguantar que lleguen en grupo o tarde, porque el repetidor va por TCP.
- El servidor está en el archivo de configuración del complemento. Desde el 30-12-2026 lo cambia el juego, con una lista de servidores públicos (`linea.c`).

Los servidores son de voluntarios: pueden cerrar o cambiar. Cualquiera puede poner otro (el programa es libre), también en su propio PC.

## Riesgos, de mayor a menor

1. **Velocidad.** Sony limitaba la CPU a 222 MHz con el wifi encendido, y el bus del GE va con ella; aquí se usan 333/166, y en la consola real el GE ya
   llega a unos 17 ms sin escenario. Lo primero es medir en una PSP-3000 con el wifi puesto. Si no da, en línea se juega a 30 FPS: la lógica no cambia.
2. **Retardo.** Se empieza con los botones aplicados 2 o 3 actualizaciones después (66 a 100 ms), sin rebobinar. Con más de unos 120 ms de ida y vuelta la
   pelea se pararía a ratos. Rebobinar, como el port de PC, sería una segunda fase.
3. **Memoria.** En la PSP-1000 quedan 1 754 KB en el escenario del Torneo. Lo que ocupan los módulos de red está sin medir.
4. **Cargas.** Una transformación para el tiempo mientras se lee el modelo, y cada tarjeta tarda distinto: las dos tienen que esperar a la más lenta.

## Lo que hay que quitar del combate para que dos consolas no se separen

- El doble K.O. y el doble Ring Out con la misma vida se deciden con `n_cuadro % 2`, que son cuadros dibujados: tiene que salir del azar de la pelea.
- La cámara decide hacia dónde se anda (`yaw_juego`): hace falta una por jugador en las dos consolas, y enseñar solo la propia.
- El lado 2 tiene que verse desde atrás, con su HUD y su mando.
- La pausa, salir de la pelea y perder la conexión.
- Comprobación: cada segundo se envía un resumen (vida, posición, azar) y, si no coincide, se avisa y se guarda el registro.

## Orden de trabajo

1. Programa aparte y pequeño, con la capa de transporte definitiva: dos PSP se encuentran, se envían botones a 30 Hz y miden retardo, pérdidas, memoria
   y reloj de la CPU. **No toca el combate.** Lo hace Claude Code (`HANDOFF_V62.md`, tarea 3).
2. Lo mismo a través de aemu, y después XLink Kai, entre dos redes.
3. La pelea con dos mandos en una sola consola: jugar como luchador 2, con su cámara.
4. Unir las dos cosas, con el resumen de comprobación desde el primer día.
5. Sala: anfitrión o invitado, personajes, escenario y «listo». El hueco del menú ya existe en el juego («Dragon Net Battle», la entrada 4, oculta en PS2).
6. Transformaciones, desconexiones y, si hace falta, rebobinar.

Las funciones necesarias ya están en la biblioteca que se usa (`psp::sys::net`: `sceNetAdhocctl*`, `sceNetAdhocPdp*`, `sceNetAdhocPtp*`,
`sceNetAdhocMatching*`). Los dos juegos necesitan el mismo código de producto de 9 caracteres (A-Z y 0-9) y la misma versión.

## Fuentes

- Descompilación: `docs/netplay_notes.md`, `port/src/gs/net.c`, `src/battle/btl_replay.c`, `src/battle/btl_input.c`.
- Servidor ad hoc: https://www.ppsspp.org/docs/development/adhoc/adhoc-server/
- Repetidor y complemento: https://github.com/Kethen/aemu_postoffice y https://github.com/Kethen/aemu (leído solo lo que enseña el buscador)
- XLink Kai en PSP: https://teamxlink.co.uk/wiki/PlayStation_Portable_XLink_Kai_Setup
- WPA2 en ARK-5: https://github.com/PSP-Arkfive/ARK-5/wiki/Custom-Firmware-Settings
- 222 MHz con wifi: https://www.pocketgamer.com/news/multiplayer-restricts-333mhz-psp-cpu-back-down-to-222mhz

## Jugar contra el port de PC (revisado el 24-12-2026)

Se miró si la PSP podría entrar en las partidas del port de PC (Tenkaichi3Decomp), como pedía el dueño del proyecto. No, por ahora:

- Su servicio (`port/matchmaking/`) solo presenta a los dos jugadores (código, versión y direcciones); la pelea va de un PC al otro y solo viajan
  botones (`port/src/gs/net.c`). Los dos programas tienen que calcular lo mismo en cada cuadro: comparan una suma de comprobación de la pelea.
- El port de PC ejecuta el código del juego con las operaciones de coma flotante de la PS2 imitadas bit a bit. Este port es una reescritura en Rust que
  coincide con la PS2 en lo que se mide, no en cada bit: las dos peleas se separarían a los pocos segundos.
- Rebobina hasta varios cuadros por cada cuadro dibujado. La PSP no tiene tiempo para eso.
- Usar solo su servicio para presentar a dos PSP sería posible, pero es de otra persona (haría falta su permiso) y pide HTTPS moderno. aemu ya da lo mismo.
