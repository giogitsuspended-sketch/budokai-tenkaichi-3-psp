# Optimización para la PSP real: contexto e instrucciones

Estado al 29-12-2026 por la noche. Sirve para que otra persona, u otra sesión de Claude, siga donde se quedó.
Los detalles y todas las cifras están en `RemakePSPAlpha/Scripts/efectos_rendimiento/LEEME.md`.

## Objetivo

Llegar a 60 FPS en una PSP-1000 real con una versión ligera de los efectos y los mapas, que algún día se elegirá en el menú como «Rendimiento».
La versión fiel no se toca. Decisiones del usuario:

- Los archivos ligeros ocuparán la misma memoria que los originales, según el ajuste del menú. Hoy se prueban como mod.
- El brillo de los efectos se compensa entero, aunque algún cuadro salga casi blanco. La Genkidama ya está aprobada: no tocarla.
- Lo lejano de los mapas se simplifica en Blender (5.3, en `C:\Program Files\Blender Foundation`).
- El desenfoque de lo lejano va apagado.

## Dónde estamos

Prueba fija: 30 segundos de CPU contra CPU en City Ruins - Evening, en la PSP del usuario y con los archivos ligeros puestos.

| Pasada | FPS | Peor segundo | GPU | CPU + lógica | Qué cambió antes de ella |
|---|---|---|---|---|---|
| 1 | 40,0 | 23 | 16,4 ms | sin medir | Punto de partida: humo, cielo y terreno ya ligeros |
| 2 | 38,7 | 23 | 16,4 ms | 25,5 ms | Solo medidas |
| 3 | 40,3 | 24 | 16,3 ms | 24,5 ms | Escombros más baratos, registro en un hilo (aún fallaba) |
| 4 | 39,3 | 24 | 16,4 ms | 25,2 ms | Sonido por tramos, registro arreglado |
| 5, 6 y 7 | 35,0 | 24 | 21,9 ms | 28,0 ms | **Versión fiel** (sin los archivos ligeros) y con las poses nuevas |
| 8, 9 y 10 | **44,1** | 26–27 | 16,3 ms | 22,2 ms | Archivos ligeros y poses nuevas |
| 11, 12 y 13 | **45,4** | 27 | 16,4 ms | 21,6 ms | Lo mismo y el terreno cercano recortado |

**Las poses nuevas dan unos 4 FPS y los archivos ligeros, unos 9** (pasadas 4, 7 y 10). Lo hecho entre las pasadas 1 y 4 no los subió. Las diferencias entre pasadas son ruido: un cambio de menos de unos 2 FPS no se puede dar
por bueno con una sola pasada.

**Manda la CPU.** Un cuadro dura unos 22 ms, casi lo mismo que la CPU con la lógica. La GPU (16,4 ms) está justo en el límite de 60 FPS (16,7).

Reparto de la CPU en la pasada 4, en ms por cuadro:

| Parte | ms |
|---|---|
| Lógica de la pelea | 9,5 |
| Dibujar el terreno | 4,2 |
| Efectos | 3,7 |
| Pose de los luchadores | 2,9 |
| Sombras en el suelo | 1,8 |
| Lo demás | 3,0 |

Dentro de la lógica: pose entre pasos 1,9; colisiones con el escenario 1,2; las dos IA 1,1; mover al rival 0,8; golpes de técnicas 0,7; animaciones
0,7; cámara 0,6. Los hilos de sonido se llevan 3,7 ms, repartidos entre todas las partes: ya están incluidos en ellas.

**La lentitud se alimenta sola.** Por debajo de 60 FPS muchos cuadros dan dos pasos de lógica y calculan una pose más. Con un paso por cuadro la
lógica bajaría a unos 5 ms (estimado), así que para 60 FPS de media faltaría recortar unos 4 ms de CPU, no 8,5.

## Qué se ha hecho

| Cambio | Resultado en la PSP real |
|---|---|
| Efectos ligeros (carga de ki, técnicas, golpes, llamas) | Carga de ki, de 39 a 47–56 FPS |
| Cielos a media resolución (34 mapas) | Wasteland «muchísimo mejor»: cielo de 4,0 a 2,3 ms de GPU |
| Humo de escenario ligero (6 mapas) | Efectos de 7,3 a 1,6 ms de GPU, en peleas distintas |
| Terreno lejano de City Ruins en sectores | Casi nada al jugar |
| Escombros: miran menos el suelo | De 8–16 a 2–3 ms mientras caen |
| Registro escrito por un hilo | Ya no sale entre los peores cuadros |
| Mezcla del sonido por tramos | Suena igual (aprobada por el usuario el 29-12-2026). Solo de 159 a 144 ms por segundo: el gasto está en otro sitio |
| El cielo se carga tras cerrar los archivos del mapa | Evitaba que desapareciera en plena pelea; falta verlo en una recarga real |

## Cómo medir

1. Compilar la prueba, en WSL:

   ```sh
   cd "/mnt/c/Users/mofaz/Desktop/BT3 Port v2/RemakePSPAlpha/Scripts/efectos_rendimiento"
   sh prueba_city.sh /tmp/CITY.PBP
   ```

   Trabaja en una copia (`~/bt3city`), no en el proyecto. Tarda unos 2 minutos.
2. Copiarla a `PSP/GAME/BT3CITY/EBOOT.PBP`. Usa los datos y los mods de `PSP/GAME/BudokaiTenkaichi 3`.
3. El usuario la abre, espera a «PRUEBA TERMINADA» y conecta la PSP. Mejor tres pasadas por versión.
4. Leer el resultado. El archivo acumula las pasadas:

   ```sh
   python3 leer_prueba.py "<PSP>/PSP/GAME/BudokaiTenkaichi 3/prueba_city.txt"
   ```

Las cuatro pasadas de hoy están en `PRUEBA_CITY_PSP/resultados/prueba_city_29-12.txt`. Las marcas de tiempo se añaden en `prueba_city.py`.

## Cómo compilar el juego

En una copia en WSL, para no mezclar compilaciones (la de hoy es `~/bt3medidor`): `sh Logic/construir.sh menu` y
`COPIA_COMBATE=<carpeta> sh Scripts/construir_combate.sh`, las dos desde `MenuPSP/`. Salen `EBOOT.PBP` (menú) y `COMBATE.PBP` (pelea), que
van a `PSP/GAME/BudokaiTenkaichi 3/`.

Antes de entregar, el simulador, en `RemakePSPAlpha/Scripts/simulador_batalla` (hoy, 602 de 602):

```sh
RUSTC_BOOTSTRAP=1 cargo test --release -- --test-threads=1
```

Y comprobar en PPSSPP que la pelea de la prueba no cambia: tienen que salir las mismas líneas «rotos:» en `prueba_registro.txt`.

## Trampas

- **El contador CPU del juego no incluye la lógica.** Hay que sumar «CPU» y «lógica»; `leer_prueba.py` ya lo hace.
- **PPSSPP no sirve para medir.** No imita la caché, ni la GPU, ni las copias grandes de memoria, y casi nunca da dos pasos por cuadro. Úsalo para
  ver la imagen y que nada se rompa.
- **La PSP real solo abre 10 archivos a la vez**, y al empezar una pelea parece que ya los tiene todos. Al pasarse, los archivos no se abren sin avisar.
  Pasó el 29-12-2026 al transformarse; para reproducirlo en PPSSPP, `prueba_tope.sh`. Quien abra un archivo que pueda quedarse abierto, que cuente: el sonido tiene 7.
- **La memoria se parte durante la pelea.** No sueltes un bloque grande para pedir otro mayor en mitad del combate: puede no haberlo. Reserva antes de empezar lo que
  pidan todas las formas. Pasó el 29-12-2026 con los efectos de Teen Gohan; para reproducirlo, `HUECO=560 sh prueba_tope.sh`.
- **La IA del rival ya piensa 30 veces por segundo.** Lo que va a 60 es su movimiento, sus golpes y sus colisiones, en dos mitades de la misma actualización (`tick`). Pasarlo entero a 30
  ahorraría como mucho 0,8 ms por cuadro (unos 2 FPS, estimado con las pasadas 8 a 10), pero cambiaría la pelea y las repeticiones.
- **En la GPU cuentan los texeles leídos.** Una textura mucho mayor que su tamaño en pantalla sale carísima: así eran el cielo y el humo.
- **`pose_entre_pasos` no se puede quitar.** Hace que la pelea sea igual a 30 y a 60 FPS; la necesitan las repeticiones y las dos consolas.
- **Las marcas de tiempo engañan.** Cada corte se apunta todo lo que va desde el anterior, y el hilo de sonido cae donde cae.
- `datos/mods.rs` admite 1200 archivos y `mods/Rendimiento` tiene 1050.

## Por dónde seguir

En este orden:

1. **Llevar las poses nuevas al juego.** Medidas: de 39,8 a 44,1 FPS (pasadas 3 y 4 contra 8 a 10), y las dos poses juntas, de 4,8 a 2,3 ms por cuadro. `COMBATE.PBP`
   compila con ellas, y ya está en la PSP; falta abrirlo desde el menú. El anterior, en `PRUEBA_CITY_PSP/COMBATE_antes_de_las_poses/`.
2. **La versión fiel**: medida, 35,0 FPS con las poses nuevas.
3. **El sonido**: medir la mezcla por dentro (lectura de la tarjeta, descodificar, reverb, limitador). Hay ráfagas de hasta 19 ms. Probar con la
   música y el reverb apagados dirá pronto dónde está el gasto.
4. **El terreno**: 4,2 ms de CPU. Recortado lo que se miraba de más en lo cercano, con la misma imagen: de 4,2 a 3,7 ms y de 44,1 a 45,4 FPS (pasadas 11 a 13). Ya está
   en el `COMBATE.PBP` de la PSP, sin probar desde el menú. Lo que queda, en µs: mirar lo cercano 1000, mandar unas 450 listas 830, sombras de objetos 335, objetos 290, superficies 285, ordenar 245, árbol de teselas 220.
5. **Los efectos**: 3,5 ms de CPU de media y hasta 15 con ataques grandes, que bajan la pelea a 28 FPS. Recortado con la misma imagen: en la PSP real, con los dos lanzando técnicas sin parar, de 4,6 a 3,7 ms y de 44,3 a 46,1 FPS (una pasada de cada:
   `BT3ATAQUE0` contra `BT3ATAQUE1`). No basta para los picos de 15 ms, que esa prueba no alcanza (8 como mucho). La causa de los picos era recortar los cuadros que se salen de la pantalla: arreglado (`recortar_cuadro`). Todo está ya en el `COMBATE.PBP` de la PSP, con los rayos de Vegeta, el Gekiretsu Madan y los ki blasts más ligeros. Falta que el usuario lo pruebe y leer `caida_fps.txt`. Si no basta, se pueden aligerar más recetas
   (`aligerar.py`): mirar antes la línea EFECTOS para saber qué tipo pesa en la consola.
6. **Colisiones con el escenario**: 1,5 ms sumando todas las partes. El resultado tiene que ser exacto.

## Pendiente de cerrar

- `RESULTADO/` tiene los programas anteriores a estos cambios. Los nuevos solo están en la PSP; se rehacen compilando.
- Sin mirar la imagen: el humo ligero de los mapas 3, 6 y 28, y la mayoría de las 672 técnicas (vistas ocho).
- Falta apuntar estos cambios en `RemakePSPAlpha/Docs/port/CAMBIOS.md`.
- La preferencia «Rendimiento» no existe todavía en el menú.

## Normas del proyecto

- Leer antes `RemakePSPAlpha/CLAUDE.md` y `REGLAS_DEL_PROYECTO.md`. Hay zonas protegidas (efectos, escenario, colisiones). Son del usuario, y se
  editan solo cuando la tarea lo pide.
- Los datos del juego (`BT3Assets/`, `disco/`, `RESULTADO/`, `mods/`) no se comparten ni se suben.
- La carpeta antigua, `MofaZ/BT3 PSP`, solo se lee.
