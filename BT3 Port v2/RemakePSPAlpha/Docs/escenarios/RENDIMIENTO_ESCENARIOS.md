# Rendimiento por escenario

Generado por `Logic/herramientas/probar_escenarios.ps1` (PPSSPP, 2026-12-09). Cada escenario:
elegido en Mapa > Elegir mapa, luego Test de batalla > Oponente pasivo (cámara de la pelea, Goku (Early) contra Goku,
quietos); la línea "rendimiento" del registro 360 cuadros después de cargarlo. Campos del OSD (main.rs): Map = µs del
terreno, S = µs del cielo, P = µs de las poses, **C = µs de CPU del cuadro** (regla: ≤ 1000 en la PSP real,
REGLAS_DEL_PROYECTO.md §7), G = µs del GE, Tm = triángulos del terreno, RAM = KB ocupados. Δ e00 = (Map + S) menos
el del Yermo (e00, el escenario ya medido en la PSP real): lo que cada escenario cuesta de más o de menos.

PPSSPP no mide la CPU igual que la PSP real (en PPSSPP la pelea sola ya pasa de 1000 µs): la columna "C ≤ 1000" de
PPSSPP no decide; decide la medida en la PSP real (Docs/port/GUION_PSP_REAL.md), que se añade abajo.

| Esc | Nombre | Reserva (B) | FPS | Map | S | P | C | G | Tm | RAM KB | Δ e00 (µs) | C ≤ 1000 (PPSSPP) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | Wasteland - Noon | 2908528 | 60 | 430 | 76 | 729 | 1947 | 2056 | 3664 | 12309 | 0 | ✘ |
| 1 | Rocky Area - Noon | 2005744 | 60 | 669 | 52 | 727 | 2103 | 2425 | 5747 | 11428 | 215 | ✘ |
| 2 | Planet Namek | 2568640 | 60 | 841 | 46 | 1329 | 2936 | 2829 | 7870 | 11977 | 381 | ✘ |
| 3 | Dying Namek | 3060032 | 60 | 1187 | 48 | 727 | 2681 | 2784 | 7755 | 12457 | 729 | ✘ |
| 4 | World Tournament Stage - Noon | 4652032 | 60 | 894 | 48 | 702 | 2357 | 2585 | 6657 | 14012 | 436 | ✘ |
| 5 | Kami's Lookout | 2578720 | 60 | 1078 | 0 | 725 | 2456 | 2734 | 7835 | 11987 | 572 | ✘ |
| 6 | Cell Games Arena - Evening | 2483408 | 60 | 1616 | 48 | 737 | 3059 | 2440 | 5905 | 11894 | 1158 | ✘ |
| 7 | Supreme Kai's World | 2579680 | 60 | 402 | 87 | 728 | 1874 | 2125 | 3950 | 11988 | -17 | ✘ |
| 8 | Hyperbolic Time Chamber | 5309984 | 60 | 6433 | 0 | 729 | 7872 | 2431 | 6159 | 14655 | 5927 | ✘ |
| 9 | City Ruins - Noon | 2820416 | 60 | 1263 | 45 | 728 | 2694 | 2894 | 8223 | 12223 | 802 | ✘ |
| 10 | Mountain Road - Noon | 3414944 | 60 | 771 | 48 | 730 | 2205 | 3165 | 9862 | 12804 | 313 | ✘ |
| 11 | Islands | 2519968 | 60 | 563 | 59 | 702 | 2036 | 2760 | 7488 | 11930 | 116 | ✘ |
| 12 | Kame House | 2970256 | 60 | 1739 | 69 | 703 | 3175 | 2882 | 8026 | 12370 | 1302 | ✘ |
| 13 | Planet - Night | 2554992 | 60 | 528 | 42 | 729 | 2011 | 2690 | 7090 | 11964 | 64 | ✘ |
| 14 | Glacier | 2077344 | 60 | 1230 | 42 | 729 | 2667 | 2444 | 5713 | 11498 | 766 | ✘ |
| 15 | Ruined Earth | 1825888 | 60 | 1055 | 54 | 730 | 2503 | 2539 | 6330 | 11252 | 603 | ✘ |
| 16 | Outer Space | 3466592 | 60 | 4556 | 40 | 730 | 6040 | 2322 | 5192 | 12854 | 4090 | ✘ |
| 17 | Penguin Village | 3317376 | 60 | 767 | 61 | 728 | 2214 | 3300 | 10661 | 12709 | 322 | ✘ |
| 18 | Hell | 3030384 | 60 | 951 | 44 | 729 | 2381 | 2697 | 7261 | 12428 | 489 | ✘ |
| 19 | Desert - Noon | 3048912 | 60 | 458 | 49 | 729 | 1948 | 2611 | 6753 | 12447 | 1 | ✘ |
| 20 | King's Castle | 3309488 | 60 | 1021 | 47 | 702 | 2429 | 3755 | 13180 | 12701 | 562 | ✘ |
| 21 | Muscle Tower | 3239600 | 60 | 662 | 64 | 730 | 2169 | 3734 | 12795 | 12633 | 220 | ✘ |
| 22 | Mount Paozu | 3338704 | 60 | 640 | 63 | 702 | 2063 | 3273 | 9803 | 12730 | 197 | ✘ |
| 23 | Wasteland - Evening | 3000944 | 60 | 413 | 58 | 730 | 1857 | 2371 | 5467 | 12400 | -35 | ✘ |
| 24 | Wasteland - Night | 3439728 | 60 | 773 | 55 | 729 | 2270 | 2665 | 7041 | 12828 | 322 | ✘ |
| 25 | Rocky Area - Evening | 1960800 | 60 | 667 | 51 | 728 | 2102 | 2422 | 5742 | 11384 | 212 | ✘ |
| 26 | Rocky Area - Night | 1994016 | 60 | 668 | 51 | 730 | 2160 | 2424 | 5747 | 11416 | 213 | ✘ |
| 27 | World Tournament Stage - Evening | 4648848 | 60 | 899 | 56 | 702 | 2314 | 2570 | 6655 | 14009 | 449 | ✘ |
| 28 | Cell Game - Noon | 2424336 | 60 | 1625 | 41 | 735 | 3057 | 2434 | 5925 | 11837 | 1160 | ✘ |
| 29 | City Ruins - Evening | 2753136 | 60 | 1253 | 57 | 703 | 2668 | 2891 | 8178 | 12158 | 804 | ✘ |
| 30 | City Ruins - Night | 2676688 | 60 | 1253 | 53 | 730 | 2691 | 2888 | 8184 | 12083 | 800 | ✘ |
| 31 | Desert - Evening | 3154848 | 60 | 458 | 56 | 1329 | 2563 | 2612 | 6717 | 12550 | 8 | ✘ |
| 32 | Desert - Night | 3064128 | 60 | 457 | 57 | 729 | 1955 | 2586 | 6719 | 12461 | 8 | ✘ |
| 33 | Mountain Road - Evening | 3411584 | 60 | 774 | 47 | 730 | 2265 | 3161 | 9866 | 12801 | 315 | ✘ |
| 34 | Planet - Evening | 2474272 | 60 | 527 | 39 | 728 | 1950 | 2896 | 7089 | 11885 | 60 | ✘ |

## PSP real

(pendiente: Docs/port/GUION_PSP_REAL.md)

### Medida automática del GE (22-12-2026, PSP real del usuario, CPU 333 / bus 166 MHz)

Pelea pasiva en reposo, Goku (Early) contra Goku (Early), cámara fija, sin texto, brillo del sol siempre puesto. G = µs del GE;
entre paréntesis, lo que gana frente a la media de sus dos bases (ninguna dudosa: las bases difieren 46 µs como mucho).

| Variante | e00 Wasteland | e02 Namek | e20 King's Castle |
|---|---|---|---|
| Base | ~20 190 (49 FPS) | ~27 910 (36 FPS) | ~31 170 (32 FPS) |
| Terreno seguido, 24 B | 16 864 (3 318) 59 FPS | 17 951 (9 971) 55 FPS | 19 204 (11 989) 52 FPS |
| Terreno seguido, 16 B | 16 856 (3 338) | 17 748 (10 165) | 18 762 (12 413) |
| Terreno sin mezcla | 20 186 (11) | 27 876 (31) | 31 175 (−5) |
| Cielo después | 20 115 (80) | 28 019 (−104) | 31 503 (−339) |
| Sin sombra en el suelo | 18 097 (2 103) | 25 817 (2 083) | 29 221 (1 944) |
| Sin brillo del sol | 19 028 (1 173) | 26 653 (1 238) | 29 884 (1 289) |
| Con texto de depuración | 20 887 (−687) | 28 719 (−810) | 31 865 (−693) |
| Seguido + sin mezcla + cielo después | 16 827 (3 369) | 18 210 (9 702) | 19 295 (11 879) |

El coste «por triángulo» del terreno de `MAPA.md` era la lectura por índices. También baja la CPU (C, −1,6 a −5,7 ms). La memoria libre
con 24 B baja a 1 104 KB en e02 mientras convivan las dos copias de la malla.

### Segunda medida (22-12-2026, misma PSP): terreno sin índices, 16 bits opcional y sombra ligera

Mismas condiciones. La base es ahora el terreno sin índices con la sombra detallada; el juego sale con la sombra ligera.

| Variante: G (ganancia), FPS | e00 Wasteland | e02 Namek | e20 King's Castle |
|---|---|---|---|
| Base | ~16 620 | ~17 920 | ~19 000 |
| **Sombra ligera (por defecto)** | 15 859 (760) 59,9 | 17 244 (681) 56,2 | 18 234 (769) 54,5 |
| Terreno de 16 bits | 16 586 (26) 60,0 | 17 672 (248) 55,8 | 18 538 (463) 53,8 |
| 16 bits + sombra ligera | 15 855 (776) 59,9 | 16 957 (943) 57,5 | 17 782 (1 222) 56,0 |
| Sin sombra en el suelo | 14 549 (2 076) 59,9 | 15 814 (2 108) 59,9 | 16 959 (2 044) 58,8 |
| Sin brillo del sol | 15 308 (1 312) 59,4 | 16 720 (1 196) 56,1 | 17 670 (1 332) 55,9 |
| Con texto de depuración | 17 384 (−756) 57,3 | 18 801 (−890) 52,4 | 19 760 (−758) 50,4 |

En e02 el cuadro ya lo limita la CPU: con la sombra ligera dura 17,8 ms, G es 17,2 y C (armar la lista, sin la lógica) 16,7; sin el brillo
del sol, G baja 1,2 ms y los FPS no pasan de 56,1. Quitar la sombra baja C 2 ms y ahí sí llega a 59,9.

### CPU por partes (22-12-2026, misma PSP, «Medir CPU»)

µs por cuadro, media de 120; Goku (Early) contra Goku (Early), sombra ligera, brillo del sol puesto. R = reposo, P = GE parado, K = cargando ki.

| Parte | e00 R | e00 P | e00 K | e02 R | e02 P | e02 K | e20 R | e20 P | e20 K |
|---|---|---|---|---|---|---|---|---|---|
| Cuadro | 16 670 | 24 911 | 21 494 | 17 929 | 27 853 | 23 238 | 18 524 | 28 301 | 23 732 |
| GE | 15 649 | 13 894 | 21 969 | 17 354 | 15 312 | 23 133 | 18 596 | 16 364 | 23 482 |
| CPU ocupada (cuadro − espera) | 15 398 | 11 048 | 17 457 | 17 707 | 12 519 | 19 974 | 17 424 | 11 874 | 19 586 |
| lógica | 635 | 843 | 864 | 638 | 871 | 851 | 697 | 964 | 915 |
| terreno | 2 608 | 1 737 | 2 679 | 6 005 | 3 095 | 5 895 | 4 618 | 2 258 | 4 700 |
| pose | 2 985 | 2 135 | 3 129 | 2 490 | 2 274 | 2 672 | 3 060 | 2 200 | 3 198 |
| sombra del suelo | 2 267 | 1 480 | 2 269 | 2 297 | 1 383 | 2 258 | 2 111 | 1 459 | 1 999 |
| peleadores | 1 759 | 1 319 | 1 908 | 1 958 | 1 317 | 1 988 | 2 046 | 1 340 | 2 020 |
| sombra cel | 986 | 571 | 914 | 844 | 570 | 782 | 896 | 607 | 927 |
| efectos | 2 062 | 1 753 | 3 251 | 1 882 | 1 861 | 3 435 | 1 852 | 1 824 | 3 369 |
| HUD | 885 | 596 | 784 | 770 | 588 | 762 | 871 | 632 | 781 |
| espera | 1 272 | 13 863 | 4 037 | 222 | 15 334 | 3 264 | 1 100 | 16 427 | 4 146 |

El resto de partes suma menos de 1,3 ms (cielo, sol, preparar...). Con el GE trabajando a la vez, la CPU tarda un 39-47 % más.

### Tras la optimización de la CPU (22-12-2026, misma PSP)

µs por cuadro; antes -> ahora. CPU ocupada = cuadro − espera.

| | e00 | e02 | e20 |
|---|---|---|---|
| CPU ocupada en reposo | 15 398 -> 13 024 | 17 707 -> 15 148 | 17 424 -> 15 400 |
| peleadores (cuerpo) | 1 759 -> 1 136 | 1 958 -> 1 305 | 2 046 -> 1 156 |
| sombra cel | 986 -> 358 | 844 -> 442 | 896 -> 449 |
| efectos | 2 062 -> 949 | 1 882 -> 657 | 1 852 -> 937 |
| terreno | 2 608 -> 2 225 | 6 005 -> 5 004 | 4 618 -> 4 266 |
| sombra del suelo (ahora lleva también las matrices de las tres pasadas) | 2 267 -> 2 645 | 2 297 -> 2 221 | 2 111 -> 2 380 |
| Medir GE, sombra ligera: G / FPS | 15 779 / 59,9 | 17 066 / 58,3 | 18 256 / 54,5 |
| Cargando ki: CPU ocupada | 17 457 -> 15 289 | 19 974 -> 17 493 | 19 586 -> 17 832 |
| Cargando ki: G / cuadro | 21 452 / 21 342 | 23 160 / 22 718 | 24 155 / 23 627 |

En reposo y cargando ki, el que limita ahora es el GE.

### Carga de ki (22-12-2026, misma PSP)

µs del GE, media de 120 cuadros con el aura entera; entre paréntesis, lo que pasa del reposo.

| | e00 | e02 | e20 |
|---|---|---|---|
| Reposo | 15 749 | 16 983 | 18 201 |
| Cargando ki, cuadros recortados | 21 589 | 23 201 | 23 679 |
| Cargando ki, como siempre | 21 558 (5 809) | 23 131 (6 148) | 23 909 (5 708) |
| Descartando hasta alfa 8 de 255 | 20 912 | 22 639 | 23 178 |
| Solo partículas | 19 495 (3 746) | 20 760 (3 777) | 21 750 (3 549) |
| Sin partículas (cuadros y sprites) | 17 873 (2 124) | 19 764 (2 781) | 20 147 (1 946) |

CPU de los efectos: 3,7-4,2 ms recortando y 2,4-2,9 sin recortar. El recorte se quitó.

### Aura de ki a baja resolución (23-12-2026, misma PSP)

Dos medidas seguidas, casi iguales (µs, primera / segunda). Detallada = como siempre.

| | e00 | e02 | e20 |
|---|---|---|---|
| GE en reposo | 15 790 / 15 760 | 17 031 / 17 025 | 18 290 / 18 283 |
| GE, ki detallada | 21 718 / 21 735 | 23 181 / 23 123 | 23 791 / 23 913 |
| GE, ki rápida | 19 815 / 19 811 | 21 244 / 21 234 | 22 187 / 22 166 |
| Cuadro, detallada | 21 774 / 21 799 | 23 209 / 23 148 | 23 829 / 23 955 |
| Cuadro, rápida | 19 883 / 19 869 | 21 285 / 21 272 | 22 240 / 22 250 |
| CPU de los efectos, detallada | 2 502 / 2 532 | 3 032 / 2 188 | 2 699 / 2 691 |
| CPU de los efectos, rápida | 3 824 / 3 856 | 3 810 / 3 825 | 4 293 / 4 179 |

La rápida ahorra de 1,6 a 1,9 ms de GE (se esperaban 3-4) y sigue mandando el GE.

### Aura de ki rápida con una sola suma grande (23-12-2026, misma PSP, una medida)

µs. «Dos sumas» = la versión anterior de la rápida (tabla de arriba, primera medida).

| | e00 | e02 | e20 |
|---|---|---|---|
| GE, ki detallada | 21 648 | 23 140 | 23 836 |
| GE, ki rápida, dos sumas | 19 815 | 21 244 | 22 187 |
| GE, ki rápida, una suma | 18 982 | 20 589 | 21 393 |
| Cuadro, ki detallada | 21 700 | 23 168 | 23 879 |
| Cuadro, ki rápida, una suma | 19 037 | 20 644 | 21 448 |
| CPU de los efectos, detallada / rápida | 2 596 / 3 707 | 2 715 / 3 795 | 2 801 / 4 169 |

Juntar las sumas ahorra de 0,65 a 0,83 ms de GE. Frente a la detallada, la rápida ahorra de 2,4 a 2,7 ms.
