# Información Historia

Estado de Dragon History en el port de PSP a 28-12-2026. Las 48 peleas (0 a 47) están portadas y en `RESULTADO/`.

## Resumen

- Las 48 llegan de la primera escena al resultado en PPSSPP.
- **Ninguna se ha probado en una PSP real ni jugado a mano.** Se vieron con una versión de prueba que juega sola, fija la vida y acelera el reloj.
- Las fusiones funcionan: Vegito y Super Vegito (16), Super Gogeta (33) y Gogeta Super Saiyajin 4 (38).
- El simulador pasa las 576 pruebas.

## Falta por comprobar

### En la PSP real

- [ ] Todas las peleas. Para empezar, la 40 (deja 648 KB libres, la que menos de las 27 últimas) y la 16 (fusión y transformación).
- [ ] FPS y tiempo de CPU en escenas, relevos, fusiones y transformaciones. No se han medido.
- [ ] Que las voces, leídas de la tarjeta, no se corten.
- [ ] Que los subtítulos se lean bien con el tamaño nuevo, y que se entienda el dibujo de SELECT.

### Jugando a mano

- [ ] Que cada pelea se pueda ganar y tenga la dificultad del original.
- [ ] SELECT para pedir lo que sigue, y START para saltar escenas. Solo se han probado en la 0.
- [ ] Elegir las peleas desde el propio menú, los desbloqueos entre sagas y la vuelta con el resultado y los puntos Z. Comprobado en la 0. De las 45 que van de la 3 a la 47 solo se ha comprobado que arrancan con los datos que envía el menú.

### Caminos sin ver

- [ ] **Derrotas:** vistas 2 de 179 (sin contar la 0 y la 1).
- [ ] **Otros finales con victoria:** vistos 62 de 147. Suelen ser ganar antes de tiempo.
- [ ] **Escenas intermedias:** vistas 293 de 303. Faltan:
  - Pelea 8: sucesos 3, 6
  - Pelea 9: suceso 7
  - Pelea 10: suceso 5
  - Pelea 11: suceso 8
  - Pelea 15: sucesos 3, 4
  - Pelea 24: suceso 5
  - Pelea 35: suceso 8
  - Pelea 47: suceso 9

El suceso 8 de la 11 sale al ganar el choque de rayos.

### Repetir con los últimos arreglos

Estas se vieron enteras, pero antes de corregir las animaciones de entrada y el sitio del rival en la primera escena: 0, 1, 3, 15, 19, 21, 27, 31, 39, 43, 44 y 47.

- [ ] Volver a verlas en PPSSPP.

## Límites conocidos

- Spopovich contra Tambourine en World Tournament Stage pelea sin los sonidos comunes del combate, por memoria. No es una pelea de la historia.
- El estallido de ki de las escenas (orden 810) no tiene su sonido.
- Voces y textos, solo en inglés.

## Fallos encontrados y corregidos

- Las animaciones de entrada se saltaban en las escenas.
- El rival podía salir fuera de cuadro en la primera escena (pelea 42).
- Los luchadores quedaban debajo del ring en la 40. El Ringout no contaba en la historia.
- La CPU y el jugador podían transformarse sin que lo mandara la pelea.
- El resultado del choque de golpes no decidía el camino de la 10.
- La CPU no sabía que peleaba en el ring de World Tournament Stage y se salía sola. Afectaba a todos los modos.
- El Vegeta de la saga de Buu desapareció de la lista de personajes al añadir los cinco que faltaban. Las copias de `RESULTADO/` hechas el 28-12-2026 antes del arreglo no lo tienen.
- Al acabar una escena, el rival se fundía de la pose de la escena a la de pelea a la vista. Ahora el cambio es seco.
- El aura seguía a la vista en los choques mientras el luchador no estaba.
- Los subtítulos eran demasiado pequeños para la PSP. SELECT salía como texto y ahora es el dibujo del botón.

## Pelea por pelea

«Escenas», «Victorias» y «Derrotas»: cuántas se han visto de las que se pueden alcanzar en el guion. «Repetida»: vista ya con las animaciones de entrada y el sitio del rival corregidos.

| Pelea | Tu equipo | Rival | Escenario | Escenas | Victorias | Derrotas | Repetida |
|---|---|---|---|---|---|---|---|
| 0 | Goku (Early) + Piccolo (Early) | Raditz | Wasteland - Noon | ver nota | ver nota | ver nota | no |
| 1 | Tien + Chiaotzu + Piccolo (Early) + Kid Gohan + Goku (Early) | Nappa | Wasteland - Noon | ver nota | ver nota | ver nota | no |
| 2 | Goku (Early) | Vegeta (Scouter) | Rocky Area - Noon | 5/5 | 1/2 | 0/3 | sí |
| 3 | Goku (Mid) + Nail | Recoome + Jeice + Burter | Planet Namek | 6/6 | 2/2 | 0/5 | no |
| 4 | Frieza | Vegeta (Scouter) + Krillin + Kid Gohan + Piccolo (Early) | Planet Namek | 18/18 | 3/4 | 0/10 | sí |
| 5 | Goku (Mid) + Vegeta (Scouter) + Piccolo (Early) | Frieza (Final Form) | Planet Namek | 10/10 | 1/6 | 0/6 | sí |
| 6 | Goku (Mid) | Frieza (Final Form) | Dying Namek | 6/6 | 1/3 | 0/3 | sí |
| 7 | Goku (Mid) (Super Saiyan) + Vegeta | Android #19 | Rocky Area - Noon | 7/7 | 2/3 | 0/2 | sí |
| 8 | Cell (2nd Form) + Vegeta (Super Vegeta) | Android #16 + Trunks (Super Saiyan) + Android #18 + Krillin | Islands | 8/10 | 1/3 | 0/5 | sí |
| 9 | Cell (Perfect Form) | Vegeta (Super Vegeta) + Trunks (Super Trunks) | Islands | 7/8 | 1/1 | 0/2 | sí |
| 10 | Goku (End) (Super Saiyan) + Teen Gohan (Super Saiyan) + Hercule | Cell (Perfect Form) | Cell Game - Noon | 9/10 | 2/4 | 0/1 | sí |
| 11 | Teen Gohan (Super Saiyan 2) | Cell Jr. + Cell Jr. + Cell Jr. + Cell Jr. + Cell (Perfect Form) | Cell Games Arena - Evening | 8/9 | 1/1 | 1/2 | sí |
| 12 | Teen Gohan (Super Saiyan 2) | Cell (Perfect) | Cell Games Arena - Evening | 5/5 | 1/2 | 0/1 | sí |
| 13 | Trunks | Cell | City Ruins - Evening | 3/3 | 1/2 | 0/2 | sí |
| 14 | Goku (End) (Super Saiyan 2) | Vegeta (End) + Demon King Dabura | Rocky Area - Noon | 4/4 | 2/2 | 0/3 | sí |
| 15 | Vegeta (End) | Majin Buu + Babidi | Rocky Area - Noon | 4/6 | 1/3 | 0/4 | no |
| 16 | Goku (End) + Vegeta (second form) + Goku (End) (Vegito) | Super Buu (Gohan Absorbed) | Rocky Area - Evening | 6/6 | 2/5 | 0/6 | sí |
| 17 | Goku (End) (Super Saiyan 3) | Kid Buu | Supreme Kai's World | 2/2 | 1/1 | 0/1 | sí |
| 18 | Goku (End) + Majin Buu + Hercule + Vegeta (second form) | Kid Buu | Supreme Kai's World | 9/9 | 2/6 | 0/5 | sí |
| 19 | Bardock | Frieza Soldier + Appule + Cui + Frieza | Outer Space | 5/5 | 1/1 | 0/5 | no |
| 20 | Piccolo (Early) + Kid Gohan + Krillin | Garlic Jr. | Kami's Lookout | 7/7 | 1/5 | 0/6 | sí |
| 21 | Piccolo (Early) + Kid Gohan + Goku (Early) | Dr. Wheelo | Glacier | 3/3 | 1/3 | 0/5 | no |
| 22 | Goku (Early) | Turles | Rocky Area - Evening | 3/3 | 1/3 | 0/3 | sí |
| 23 | Goku (Early) | Slug | City Ruins - Noon | 4/4 | 1/3 | 0/4 | sí |
| 24 | Goku (Mid) | Cooler | Wasteland - Evening | 5/6 | 1/3 | 0/4 | sí |
| 25 | Goku (Mid) + Vegeta (Super Saiyan) | Meta-Cooler + Meta-Cooler | Planet Namek | 8/8 | 1/4 | 0/5 | sí |
| 26 | Goku (Mid) + Vegeta (Super Saiyan) + Trunks (Sword) (Super Saiyan) | Android 13 | Glacier | 8/8 | 1/5 | 0/5 | sí |
| 27 | Broly (Legendary Super Saiyan) | Goku (Mid) (Super Saiyan) + Piccolo (End) + Vegeta (Super Saiyan) + Trunks (Super Saiyan) | City Ruins - Noon | 9/9 | 2/3 | 0/6 | no |
| 28 | Goku (Mid) (Super Saiyan) + Master Roshi (Max Power) | Broly (Legendary Super Saiyan) | City Ruins - Noon | 4/4 | 2/3 | 0/3 | sí |
| 29 | Zangya + Bojack | Krillin + Teen Gohan (Super Saiyan) + Piccolo (End) + Trunks (Sword) (Super Saiyan) + Vegeta (Super Saiyan) | City Ruins - Noon | 19/19 | 2/4 | 0/10 | sí |
| 30 | Teen Gohan (Super Saiyan) | Bojack (Full Power) | City Ruins - Noon | 4/4 | 1/3 | 0/3 | sí |
| 31 | Goten (Super Saiyan) + Kid Trunks (Super Saiyan) + Gohan (Super Saiyan) | Broly (Legendary Super Saiyan) | Rocky Area - Noon | 6/6 | 1/5 | 0/5 | no |
| 32 | Goku (End) (Super Saiyan) | Janemba | Hell | 4/4 | 1/3 | 0/2 | sí |
| 33 | Goku (End) (Super Saiyan 3) + Vegeta (second form) | Janemba (Super Janemba) | Hell | 5/5 | 1/3 | 0/3 | sí |
| 34 | Goku (End) (Super Saiyan 3) | Hirudegarn | City Ruins - Noon | 3/3 | 1/2 | 0/2 | sí |
| 35 | Goku (GT) + Uub (Majuub) + Pan | Baby Vegeta | City Ruins - Evening | 12/13 | 2/7 | 0/8 | sí |
| 36 | Goku (GT) (Super Saiyan) | Super 17 | Rocky Area - Night | 2/2 | 1/2 | 0/2 | sí |
| 37 | Goku (GT) | Nuova Shenron | City Ruins - Noon | 3/3 | 1/2 | 0/2 | sí |
| 38 | Vegeta (second form) + Goku (GT) (Super Saiyan 4) | Syn Shenron (Omega Shenron) | City Ruins - Evening | 4/4 | 1/3 | 0/3 | sí |
| 39 | Goku (GT) | Syn Shenron (Omega Shenron) | City Ruins - Evening | 4/4 | 1/5 | 0/4 | no |
| 40 | Kid Goku | Nam | World Tournament Stage - Noon | 3/3 | 1/3 | 1/3 | sí |
| 41 | Kid Goku | General Tao | Wasteland - Evening | 3/3 | 1/1 | 0/2 | sí |
| 42 | Kid Goku + Chi-Chi | Demon King Piccolo + Tambourine | King's Castle | 6/6 | 2/2 | 0/3 | sí |
| 43 | Kid Goku + Arale | General Blue | Penguin Village | 3/3 | 1/2 | 0/2 | no |
| 44 | Kid Goku | Arale | Penguin Village | 1/1 | 1/1 | 0/1 | no |
| 45 | Android #8 + Kid Goku | Android #16 | Muscle Tower | 8/8 | 3/4 | 0/4 | sí |
| 46 | Vegeta (Scouter) + Bardock + Fasha + King Vegeta | Cui + Dodoria + Zarbon + Frieza | Outer Space | 20/20 | 2/8 | 0/8 | sí |
| 47 | Devilman | Mecha Frieza + Frieza Soldier + Appule + King Cold | Rocky Area - Night | 10/11 | 1/4 | 0/5 | no |

Nota: de la 0 y la 1 no se guardó el registro. La 0 se vio desde el menú, con sus dos victorias, la derrota y los relevos. La 1 se vio en PPSSPP, sin detalle de sus caminos.

Para probar una pelea sin el menú: `historia = <número>` en `pruebas.txt`. Los detalles técnicos están en `RemakePSPAlpha/Docs/port/CAMBIOS.md`.
