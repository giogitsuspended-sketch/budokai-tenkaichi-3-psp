# Efectos ligeros para la preferencia «Rendimiento» (29-12-2026, escrito por Claude a petición del usuario)

Una versión aparte de los efectos, hecha a partir de los archivos fieles a la PS2, que no se tocan. Prototipo con Goku (End): la carga de ki
(`c3_carga.bin`) y la Genkidama (`c3_r4.bin`, Ultimate 0x2E8).

- `aligerar.py <fieles> <salida>`: aplica las recetas y escribe los archivos ligeros, con el mismo formato, largo y texturas.
- `recetas.py`: qué emisores se quitan o sueltan menos cuadros en cada archivo.
- `medir_relleno.py <archivo> <cabecera> <fase> <metros>`: qué emisor cubre más pantalla (estimación, sin compilar).
- `test_aligerar.py`: `python3 -m unittest test_aligerar`.

## Relleno estimado (pantallas de transparencias por cuadro, media)

| Momento | Fiel | Ligera |
|---|---|---|
| Genkidama formándose | 30,4 | 4,4 |
| Genkidama lanzada | 36,3 | 5,6 |
| Aura de Goku Super Saiyan | 7,5 | 3,2 |
| Empuje y explosión | 2,6 (pico 9,8) | 1,5 (pico 6,4) |

El peso de la Genkidama son los discos de filamentos de la esfera (tipo 10): 90 y 72 cuadros enormes, 20 y 24 pantallas, que casi no se ven.
60 de las 672 técnicas exportadas usan el tipo 10, y 55 llevan 30 discos o más: son las primeras que conviene aligerar.

## La carga de ki: el freno es la CPU

Con la primera receta, en su PSP (registro.txt, Wasteland, una sola medida): 49 FPS en reposo y 39 cargando; GE 17,4 -> 18,8 ms, CPU 12,7 ->
16,8 ms, de ellos 3,3 de efectos (Car). El aura ya va a baja resolución (aura_media.rs), así que aquí cuentan los emisores y las partículas, no
el relleno. Car en PPSSPP, misma escena con guion (solo vale para comparar):

| | Car (µs) |
|---|---|
| Fiel | 1926 |
| Primera receta | 1147 |
| Segunda receta | 698 |
| Tercera, la de ahora: los colores del original | 752 |
| Sin ninguna partícula | 223 |

En su PSP, la segunda: 56 FPS cargando, Car 1,6 ms. La tercera, sin medir.

Lo demás que sube al cargar no sale de estos archivos: hay que mirarlo en el programa. Las llamas del aura con medio ki (`aura_prm.bin`) van en `llamas`: unos 90 µs menos de CPU en PPSSPP y poca GPU, porque cubren 0,2 pantallas.

## Pelea y Kamehameha

`COMBATE` (recetas.py) no va a mano sino por `regla` (aligerar.py): cuantos más cuadros vivos tiene un emisor, menos se quedan, y su luz se
reparte entre ellos hasta donde les cabe. Lleva golpes, remates, ki blasts, estela del dash, la carga de los demás personajes, el Kamehameha de
diez archivos iguales (c0, c3, c5, c7, c11, c25, c26, c63, c68 y c105, `_r2`) y la explosión 0xA4, que usan 128 técnicas. Relleno estimado: el
Kamehameha, de 10,1 a 5,0 pantallas; la explosión, de 4,6 a 3,0. La CPU del Kamehameha no se pudo medir bien. Las líneas de velocidad, el polvo
y las rayas de desvanecerse no están aquí: sus cantidades van en el programa.

El juego trunca `cantidad + margen x azar`: al reducirlas, la media se calcula con `sueltas`; si no, se pierde luz (pasó con Zarbon).

## Todas las técnicas

Las 672 técnicas de los 161 personajes y las explosiones de los especiales van por `regla(..., fuerte=True)`: quita más donde hay montones de
partículas (en su PSP, una técnica llegó a 20,8 ms de CPU y 20,5 de GE solo en efectos, 23 FPS) y alcanza a las cúpulas de discos (73) y a los
rayos en cadena. Calculado sobre las definiciones: de 156 a 69 partículas vivas de media por técnica y casi todos los emisores entre 0,8 y 1,2
veces su luz. Vistas en PPSSPP solo ocho (Vegeta, Krillin, Yamcha y Ultimate Gohan); en la PSP real, sin medir.

- La cadencia de un emisor de partículas no es su intervalo (`cadencia`): el paso en que suelta no descuenta tiempo.
- Con los cielos, la ciudad y el humo son 1050 archivos y `datos/mods.rs` admite 1200 (1024 en los programas anteriores al 29-12 por la tarde): con otro mod grande a la vez no caben. La versión definitiva, en paquetes.

## Rayos y ki blasts, más ligeros aún (29-12-2026)

Petición del usuario: los Blast 2 de Vegeta de la saga de Cell (Galick Gun, Super Energy Wave Volley, Maximum Flasher, Big Bang Attack), el Gekiretsu Madan de Teen Gohan y los ki
blasts de todos. Van con `extra=True` en `regla` y con retoques en `recetas.py` (`rayo`, `ki_blast`). Los que comparten archivo con ellos cambian igual: 11 archivos de técnicas y 159 de ki blasts.

| | Pantallas al disparar (`medir_relleno.py`) | Peor rato de los efectos, CPU en PPSSPP (µs) |
|---|---|---|
| Galick Gun | 14,6 -> 7,2 | 896 -> 721 |
| Maximum Flasher | 10,2 -> 4,4 | 907 -> 687 |
| Big Bang Attack | 16,4 -> 11,9 | 983 -> 753 |
| Gekiretsu Madan | 7,4 -> 4,3 | 1055 -> 897 |
| Ki blasts seguidos, Vegeta | sin calcular | 840 -> 790 |

Aprobados por el usuario tras ver `comparacion_rayos_y_ki_blasts.png`: ya están en `mods/Rendimiento`, en el PC y en su PSP. Los de antes, en `PRUEBA_CITY_PSP/antes_de_rayos_y_ki_blasts`. Sin medir en la PSP real.
Para probar una técnica suelta: `LIBRE=150 sh prueba_city.sh ...` y `medir_tecnicas.ps1`.

## Cielos

`cielos.py <assets> <salida>` (pruebas: test_cielos.py) deja a la mitad las texturas del cielo que tienen más resolución que la pantalla: 34 de
los 35 escenarios, 8,2 -> 5,4 MB en total; Wasteland, 451 -> 163 KB. En su PSP el cielo de Wasteland costaba 4,0 ms de GE de media (hasta 5,6)
y el de City Ruins 1,9 cubriendo más pantalla: pesan los texeles leídos, no lo que cubre. El coste con las ligeras, sin medir en la PSP real.
Vistos en PPSSPP: Wasteland, Penguin Village, Supreme Kai's World y Rocky Area de noche.

El cielo desapareció una vez en plena pelea (29-12) y el juego subió a 60 FPS. No fue la RAM: al recargar el mapa, el cielo se abría con los 7
archivos del mapa abiertos y se llegaba al tope de 10 de la PSP (faltan también las líneas del registro de ese rato). Corregido en main.rs: el
cielo se carga después de cerrarlos.

## Terreno de City Ruins (e09, e29, e30)

`ciudad_lejos.py` y `ciudad_blender.py` (órdenes en su cabecera; Blender 5.3 a petición del usuario) rehacen solo `e<NN>_mapa.bin`. Lo que está a más de
150 m del centro pasa de unas 1080 teselas de 32 m a sectores grandes (12 rumbos x 3 anillos) que el GE dibuja siempre tal cual; a menos de 150 m no cambia nada.

| | Antes | Ahora |
|---|---|---|
| Listas del GE por cuadro (simulado, 400 cámaras) | 526 | 254 |
| Triángulos por cuadro (simulado) | 3699 | 4254 |
| `e29_mapa.bin` | 802 KB | 564 KB |
| CPU del mapa, media de una misma pelea en PPSSPP (µs) | 1902 | 1702 |

- Blender solo quita un 6 % de los triángulos lejanos con un error de 1 píxel (9 % con 1,5): los edificios del juego ya son cajas sencillas.
- Partir a 20 o 14 m los triángulos cercanos (`LADO_CERCA`) ahorra 20 a 35 µs en PPSSPP: descartado.
- En su PSP, antes: City Ruins - Evening gastaba 5,5 ms de CPU y 3,9 de GE en el terreno; Wasteland, 2,9 y 2,2. Ahora, 4,3 y 3,9: casi no se nota al jugar.

## Humo de los escenarios

Lo señaló el usuario. e03, e06, e09, e28, e29 y e30 tienen de 4 a 8 columnas de humo siempre encendidas (e03, además, el de sus géiseres) con hasta
40 nubes cada una, y una textura de 128 x 128 que en pantalla se queda en unos 30 píxeles. En su PSP, los efectos sin técnicas ni carga de ki: 7,3 ms de
GE de mediana en City Ruins - Evening y 2,8 en Wasteland (muestras lentas, peleas distintas).

- `humos.py`: 14 nubes por columna, más opacas para tapar lo mismo, y textura de 32 x 32.
- En el programa (`efectos/humo.rs` y `efectos/dibujo/humo.rs`), para todos: se descartan las nubes fuera de la pantalla antes de calcular su color.
  Antes se preparaban las 240 dos veces por cuadro. CPU en PPSSPP: 6184 -> 5864 µs; sin nada de humo, 5807.
- Se ve igual en City Ruins - Evening. Los demás mapas, sin mirar; el ahorro de GE, sin medir en la PSP real.

## Prueba de 30 segundos

`sh prueba_city.sh <EBOOT.PBP>` (WSL) compila en una copia un programa que abre directo Goku (End) contra Vegeta (Scouter), los dos con la IA, 30 segundos en
City Ruins - Evening. Va en `PSP/GAME/BT3CITY` y usa los datos y los mods de `PSP/GAME/BudokaiTenkaichi 3`; allí añade a `prueba_city.txt` los FPS, el GE
y la CPU de toda la pelea, la lógica por partes con sus peores cuadros y unas muestras del cuadro. La CPU que marca el juego no incluye la lógica: hay que sumarlas. Dos pasadas en PPSSPP dieron la misma pelea y las mismas cifras: sirve para comparar versiones
(para la fiel, cambiar `mods/Rendimiento` por `mods/_Rendimiento`).

`sh prueba_city.sh <EBOOT.PBP> poses` pone la etiqueta «poses» en el título del programa y en cada pasada, para medir dos versiones en la misma tanda.

`PELEA="8 83 1" sh prueba_city.sh <EBOOT.PBP> ataques` cambia la pelea (personajes y mapa de `pruebas.txt`) y da ki y barras sin fin: los dos lanzan técnicas sin parar. La línea
EFECTOS reparte la CPU de los efectos por tipo. La línea TERRENO reparte su CPU por partes; «cerca» son los lotes, vértices y triángulos que se miran uno a uno (x10).

`IMAGENES=1 COPIA_CITY=~/bt3img sh prueba_city.sh <EBOOT.PBP>` hace una versión que guarda 30 fotos en `imagenes.bin`, y `prueba_imagenes.py comparar` cuenta los píxeles
distintos de dos versiones. Solo en PPSSPP, con «Software Rendering». Va a un paso por cuadro y con las nubes y el humo quietos: dependen del reloj y de lo que tarde la carga.

## Poses

`animacion/pista.rs` y `anim::huesos` (29-12-2026): misma pose bit a bit con menos CPU. En PPSSPP, de 979 a 506 µs por cuadro; en su PSP, con los archivos
ligeros, de 4,8 a 2,3 ms las dos poses juntas y de 39,8 a 44,1 FPS. Versión fiel con las poses nuevas: 35,0 FPS.
`sh comprobar_pistas.sh` lo compara con el algoritmo anterior en todas las animaciones de los 161 personajes, en unos 10 segundos. Hay que pasarlo al tocar ese
archivo: 608 pistas del juego tienen las claves desordenadas y no se pueden buscar por mitades.

## Instalar en la consola

`python3 empaquetar_ligeros.py <mods/Rendimiento suelto> <salida>` junta los de cada personaje en `packs/cN.bin`; esa salida es la que se copia a `mods/Rendimiento` de la PSP. Hay que
quitar los `c*_*.bin` sueltos que hubiera: mandan sobre los paquetes y abrirlos es lo que frenaba las transformaciones. Hace falta el programa del 29-12-2026 o posterior.

## Memoria de los efectos

El juego aparta antes de la pelea lo que piden todas las formas, según `assets/tamanos.bin`, y se fía de que los ligeros no pasan de ahí. Después de hacer
efectos nuevos: `python3 comprobar_tamanos.py <assets> <mods/Rendimiento>` (tiene que decir «no caben: 0»).
`HUECO=560 sh prueba_tope.sh <EBOOT.PBP>` imita la memoria partida de la consola en plena pelea; `DE_MAS=104` pide además de más, para probar la red de seguridad.
`LIBRE=2700 sh prueba_tope.sh <EBOOT.PBP>` deja solo esa memoria (KB) al transformarse, como en los mapas justos.
`LENTA=60 sh prueba_tope.sh <EBOOT.PBP>` retrasa esos ms cada trozo de 64 KB que lee el hilo, como una tarjeta lenta; con `tope/pruebas_dragon.txt` y `guion_dragon.txt`, el Dragon Fist.

## Al escribir una receta

- Quitar cuadros y subir el alfa de los que quedan, sin pasar de 0x7F: por encima, lo aditivo se dibuja dos veces.
- Aunque algún cuadro salga casi blanco, el brillo se compensa entero: con menos, el aura de Super Saiyan se ve demasiado oscura (lo decidió
  el usuario tras verla en su PSP, 29-12-2026).

- El color de un vértice llega a 0xFF y 0x80 es el de la textura: subirlo da más luz sin dibujar más (`color`).
- Para acercar el color, comparar la imagen media de muchos cuadros de las dos versiones, no cuadros sueltos.

## Sin hacer

- Medir en la PSP real la tercera receta de la carga. La Genkidama «mejora mucho», según el usuario; sin cifras.
- Enganchado a la preferencia (29-12-2026): con «Preset: Fidelity» el juego no usa `mods/Rendimiento` (`mods::sin_ligeros`); con Performance, sí. Sigue siendo un mod. Con cualquier mod puesto, `medir_efectos` (main.rs) aparta más memoria para los
  efectos (hasta unos 160 KB por luchador); para la versión definitiva, archivos propios que elija el cargador, no un mod.
- Mirar las técnicas que no se han visto, y las líneas, el polvo y las rayas, que van en el programa.
