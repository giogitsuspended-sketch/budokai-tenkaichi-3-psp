# Dragon Ball Z: Budokai Tenkaichi 3 Definitive: proyecto completo para seguir desarrollando

El port de PSP, a 31-12-2026 (antes, «BT3 Port v2»). Sustituye a la 70 y a las anteriores: parte de esta carpeta, no de un parche.

**Por dónde empezar**

1. Apartado 1 de este archivo: los programas que hacen falta.
2. `sh generar_todo.sh todo <carpeta del disco>`: genera el juego entero (menú, combate, historia, vídeos, música, voces y mapas) y comprueba que no falte nada.
3. `Porcentaje de elementos portados.md`: qué hay, qué falta y el plan de trabajo por fases.
4. `Información Historia.md`: estado de las 48 peleas de la historia y lo que queda por probar.
5. `RemakePSPAlpha/Docs/port/CAMBIOS.md`: qué ha cambiado, lo más nuevo arriba.

**Lo nuevo respecto a la 70**: Dragon History entera (48 peleas, con escenas, voces y subtítulos), el plantel completo (161 formas), ropa que se rompe, poses finales en su sitio, cámara sin temblor, desenfoque de lo lejano, y arreglos de la IA, los agarres y los rayos.

**Sin probar en una PSP real**: casi todo lo anterior. Está visto en PPSSPP y en el simulador (612 de 612).

**El nombre**: es el título que se ve en la consola, en la ISO y en el conversor. La carpeta de la tarjeta sigue siendo `PSP/GAME/BudokaiTenkaichi 3/`, para que una versión nueva
vaya encima de la anterior y conserve los ajustes.

Port de *Dragon Ball Z: Budokai Tenkaichi 3* para PSP, en dos proyectos que se unen al compilar.

| Qué | Dónde está el código | Orden | Qué sale |
|---|---|---|---|
| Solo la pelea | `RemakePSPAlpha/` (Rust) | `pelea` | `EBOOT.PBP` del combate, con su menú de pruebas |
| Solo el menú | `MenuPSP/` (C) | `menu` | `EBOOT.PBP` del menú, con vídeos y música; las peleas, simuladas |
| Los dos unidos | los dos | `union` | `COMBATE.PBP`: el combate que abre el menú, con las pantallas de carga |

**Este paquete no lleva los datos del juego.** Las reglas del proyecto (`RemakePSPAlpha/REGLAS_DEL_PROYECTO.md`, sección 2) no permiten
compartirlos: cada uno los saca de su copia legal del disco, y los scripts lo hacen solos.

## 1. Qué hace falta

- Tu copia del disco de PS2 USA (**SLUS-21678**), con sus archivos en una carpeta: `SLUS_216.78`, `PZS3US1.AFS`,
  `PZS3US2.AFS`, `ZS3USOP.PSS`, `ZS3USOP.ADX`, `ZS3USED.PSS` y `ZS3USED.ADX`.
- Unos 10 GB libres.
- Windows con WSL (Ubuntu), y dentro:
  - `sudo apt install git curl build-essential gcc-multilib python3-numpy python3-pil ffmpeg rsync`
  - **pspdev** (https://github.com/pspdev/pspdev) en `/opt/pspdev`, y un archivo `/etc/profile.d/pspdev.sh` con estas dos líneas:

    ```sh
    export PSPDEV=/opt/pspdev
    export PATH=$PATH:$PSPDEV/bin
    ```

  - **Rust** (https://rustup.rs) con la versión que usa el proyecto:

    ```sh
    rustup toolchain install nightly-2026-04-13 --component rust-src
    ```

  - **cargo-psp**, compilado en `~/src/rust-psp` y en el commit probado:

    ```sh
    git clone https://github.com/AndrewAltimit/rust-psp ~/src/rust-psp
    cd ~/src/rust-psp && git checkout e4cc06f
    cd cargo-psp && cargo build --release
    ```

## 2. Generarlo todo

En WSL, desde esta carpeta:

```sh
sh generar_todo.sh todo "/mnt/c/ruta/a/la/carpeta/del/disco"
```

La exportación y la compilación tardan cerca de una hora en un PC de 8 hilos; van más rápidas si el proyecto y el disco están dentro de WSL (`~`) y no en `/mnt/c`. Al acabar,
`RESULTADO/PSP/GAME/BudokaiTenkaichi 3/` es el juego entero: `EBOOT.PBP` (el menú), `COMBATE.PBP` (la pelea) y `data/`. Se copia a `PSP/GAME/` de la tarjeta.

**Los datos salen ya ordenados**: `datos-pelea`, `datos-menu` y `videos` los dejan en su carpeta de `RESULTADO/PSP/GAME/BudokaiTenkaichi 3/data/` (`characters`, `stages`,
`voices`...), sin ningún paso más. Con más de 5000 archivos en una sola carpeta, abrir cada uno cuesta ~125 ms en la PSP. `BT3Assets/psp/assets/` es la carpeta de trabajo de los
exportadores, sin carpetas dentro: no se copia a la tarjeta. Si exportas algo suelto con un script de `Scripts/extraccion/`, ejecuta después `sh generar_todo.sh ordenar`.

Si la tarjeta tiene una carpeta `assets/` de una versión anterior, bórrala antes de copiar.

Al empezar mira que estén todos los programas del apartado 1, y al acabar compara el resultado con `juego_completo.txt` (`comprobar_juego.py`): si falta un archivo, lo dice y acaba con error. Las dos cosas se
pueden pedir sueltas: `sh generar_todo.sh requisitos` y `sh generar_todo.sh comprobar`. Si añades archivos nuevos al juego, rehaz la lista con `python3 comprobar_juego.py <carpeta del juego> --anotar`.

Tras cambiar código no hay que exportar otra vez: basta `pelea`, `menu` o `union`, y después `juntar`. **Si cambias la pelea, ejecuta también
`union`**: `COMBATE.PBP` es una copia de `RemakePSPAlpha/Logic` con los cambios de `MenuPSP/Scripts/parche_combate.py`.

No uses `BT3Extractor.exe` encima de lo exportado: cambia el terreno del escenario 0 por una versión que el juego no carga.

### El programa de Windows

`sh Conversor/empaquetar.sh` (WSL) monta en `RESULTADO/Dragon Ball Z - Budokai Tenkaichi 3 Definitive Converter` un programa con ventana que hace el juego desde el disco de cada uno, sin instalar nada: ocho idiomas y una página «Online» con los
pasos. No lleva datos del juego y se puede compartir. Sus textos están en `Conversor/idiomas/`.

También hace las sombras y los mapas ligeros («Low») con un Blender reducido que va dentro (`Conversor/ligeros.py` y `Conversor/reducir_blender.py`): 465 MB en vez de 920.

Además de la carpeta y del ZIP, hace una ISO de PSP (`Conversor/hacer_iso.py`) y deja elegir el icono, el splash art, el fondo, la música y el vídeo del menú de
la consola (`Conversor/presentacion.py`; la música, con `Conversor/atrac3.py`). Sin elegir nada, salen del propio disco. La ISO lee de `disc0:/PSP_GAME/USRDIR/` y
escribe en `ms0:/BT3PSP/` (`MenuPSP/Logic/psp/rutas.h`). De una carpeta ya hecha: `python3 Conversor/hacer_iso.py <carpeta del juego> <salida.iso>`.

### Jugar en Online

Una PSP necesita [aemu](Online/aemu/CREDITOS.md), de Coldbird, Kethen y colaboradores (GPL-3.0 o posterior), que va incluido en `Online/`. `juntar` lo deja en `RESULTADO/aemu_para_la_tarjeta`. Para
instalarlo, con la tarjeta de la PSP conectada:

```sh
WIFI="nombre de tu wifi" sh generar_todo.sh aemu E:
```

Los dos jugadores usan el mismo servidor (`Online/servidor.txt`, o `SERVIDOR=<otro>`); en PPSSPP se elige en Ajustes > Red. El resto, en `RemakePSPAlpha/Docs/port/EN_LINEA.md`.
Si compartes el proyecto, `Online/aemu/` va entero: su licencia pide que las fuentes y los créditos acompañen a los programas.

## 3. Dónde incorporar tu parte

- **Combate, efectos, sonido, escenarios**: `RemakePSPAlpha/Logic/src/`. Antes, lee `00_IMPORTANTE_LEER_ANTES_DE_FUSIONAR.md` y
  `REGLAS_DEL_PROYECTO.md`. Los cambios se anotan en `Docs/port/CAMBIOS.md`.
- **Menús, vídeos, guardado**: `MenuPSP/Logic/psp/` y `MenuPSP/Logic/juego/`. El estado está en `MenuPSP/Docs/ESTADO.md`.
- **Lo que se pasan menú y combate**: `MenuPSP/Docs/TRASPASO.md`, `MenuPSP/Logic/comun/` y `MenuPSP/Logic/combate/`.
- Deja las dos carpetas una al lado de la otra: la unión busca `../RemakePSPAlpha`.

Para devolver tu trabajo, comprime el proyecto sin `BT3Assets/`, `RESULTADO/`, `disco/`, `target/` ni `Logic/salida/`. Al terminar algo de la lista, cambia su estado en `Porcentaje de elementos portados.md` y ejecuta `python3 recalcular_porcentaje.py`.

## 4. Pruebas

```sh
cd RemakePSPAlpha/Scripts/simulador_batalla && cargo test                        # combate: 576 pruebas; con `-- --test-threads=1`
cd MenuPSP && sh Logic/construir.sh pc                           # pruebas del menú, en Logic/salida/pc/
```

En PPSSPP se abre `RESULTADO/PSP/GAME/BudokaiTenkaichi 3/EBOOT.PBP`, dentro del `PSP/GAME` de su tarjeta y con el modelo en PSP-1000 (32 MB). El modo de 64 MB solo se
nota en la consola: PPSSPP no lo mira al pasar del menú a la pelea.
