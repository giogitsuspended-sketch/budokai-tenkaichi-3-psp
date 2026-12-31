# Pose de los peleadores a 30 Hz en fase con el juego (diseño corto)

2026-12-10. Petición del usuario: que las animaciones de combate se vean como en el original, a 30 cuadros por segundo
y a la velocidad real. Aprobado el enfoque A.

## Intención

Con la opción "Animacion PJ" (activa por defecto) la pose se recalcula a 30 FPS **por reloj**
(`ritmo_pose::toca`, tolerancia de 4 ms). Esa cadencia no va en fase con la actualización de 30 Hz del juego
(`paso30`): la pose cambia unas veces en el cuadro de la actualización y otras en el siguiente. Además, el cuerpo se
desplaza a 60 Hz mientras las extremidades se quedan quietas. En el mapa de pruebas (60 FPS reales) se ve como si la
animación hubiera perdido su movimiento.

El juego original actualiza la batalla a 30 Hz y avanza 2 fotogramas por actualización (`BtlAnim_SetStep(2.0)`):
30 poses por segundo, en la misma actualización que mueve la lógica. Las animaciones ya se copian del disco byte a
byte (`0x590 + chara*10 + 8`): no hay nada que reimportar.

## Objetivos

- Pose del jugador recalculada solo en los cuadros con paso de 30 Hz (`paso30`), como el original.
- Rival a menos de 50 m: igual que el jugador. Rival a más de 50 m: 20 FPS, cada 3 pasos de 60 Hz, con cadencia fija.
- Velocidad real sin cambios: el fotograma sigue avanzando 1 por paso de 60 Hz.
- A 30 FPS (2 pasos por cuadro) la pose se calcula en todos los cuadros.
- Opción apagada: la pose se calcula en cada cuadro, como antes.

## Fuera del alcance

- Desplazamiento, cámara y lógica: siguen a 60 Hz. El usuario eligió "solo pose a 30".
- `posar` (la pose de la lógica, para contactos y colisiones): sin cambios.
- El retraso de un cuadro de las partículas con la cámara en el cuadro repetido.

## Lo que no puede pasar

- Que la cadencia dependa del reloj o salte (2 y 3 cuadros alternados).
- Que la animación cambie de velocidad.

## Enfoques

- **A (elegido)**: decidir por `paso30` y un contador de pasos de 60 Hz. Determinista y en fase con la lógica y los
  efectos.
- B: mantener el reloj y corregir la tolerancia. Cambia menos código, pero la fase sigue siendo arbitraria.
- Volver a 60 interpolado (opción apagada): descartado, no es lo pedido.

## Diseño

- `ritmo_pose.rs`: una decisión pura por peleador. Entradas: `paso30` del cuadro, pasos de 60 Hz del cuadro, si es el
  jugador o el rival, distancia del rival, opción activa y estado (pasos desde el último cálculo, modelo). Salida:
  recalcular o no. Sustituye a `toca` / `intervalos_pj` por reloj. Pruebas en el simulador: a 60 FPS recalcula en
  los cuadros con paso30 (30 de 60); rival lejano 20 de 60 a cadencia fija; a 30 FPS en todos; la primera vez y al
  cambiar de modelo, siempre.
- `modelo.rs` / `main.rs`: `dibujar` recibe la decisión del cuadro en lugar del intervalo en µs. El fundido del
  jugador sigue avanzando en los cuadros saltados (`anim::avanzar_fundido`).
- Medida: e08, "rendimiento" y "rendimiento carga", para confirmar que el ahorro (~370 µs) se mantiene. Capturas en la
  Llanura.

## Lo que decide quien lo construya

- Nombres internos. El fotograma muestreado es el del cuadro (no se redondea a par: desplazarlo 1/60 s cambiaría la
  sincronía con la lógica).
