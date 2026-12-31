#!/bin/sh
# Genera el juego entero a partir de tu disco: datos, programas y la carpeta lista para la PSP. En WSL:
#
#   sh generar_todo.sh <orden> [carpeta del disco]
#
#   todo         todo lo de abajo, en orden
#   datos-pelea  los datos del combate            (necesita el disco)
#   datos-menu   los del menú, vídeos y cargas    (necesita el disco)
#   videos       solo los vídeos                  (necesita el disco)
#   escenas3d    solo los dragones de los deseos y el visor de personajes (necesita el disco)
#   pelea        compila solo la pelea
#   menu         compila solo el menú
#   union        compila el combate que abre el menú (COMBATE.PBP)
#   juntar       deja en RESULTADO/PSP/GAME/ la carpeta para la PSP, con los datos en data/
#   ordenar      solo los datos ya exportados, a su carpeta de data/, y los pequeños en paquetes (SUELTOS=1: sin paquetes)
#   requisitos   mira si están los programas que hacen falta
#   comprobar    mira si al juego de RESULTADO/ le falta algún archivo (con juego_completo.txt)
#
# datos-pelea usa todos los núcleos y apunta lo que va haciendo: si se corta, al repetirlo sigue por donde iba, y si solo han cambiado unos
# guiones, solo rehace lo suyo. Para hacerlo todo otra vez: BT3_DE_CERO=1 sh generar_todo.sh datos-pelea <carpeta del disco>
#
# datos-pelea, datos-menu y videos dejan los datos ya ordenados en data/ (characters, stages, voices...): no hay que ordenarlos después.
#
# Los vídeos salen en 4:3, con la imagen completa y luz a los lados. Para que llenen la pantalla, cortados por arriba y por abajo:
#   VIDEOS=16:9 sh generar_todo.sh videos <carpeta del disco>        (también con datos-menu y con todo)
# Con esos, la opción «Intro» de PSP Settings > Video tiene que quedarse en 4:3: «16:9» ensancha la imagen de los otros.
#
# La carpeta del disco es la del juego de PS2 (SLUS-21678) ya copiado: SLUS_216.78, PZS3US1.AFS, PZS3US2.AFS, ZS3USOP.* y ZS3USED.*,
# en cualquier subcarpeta. Nada de lo que sale de aquí (BT3Assets/ y RESULTADO/) se comparte: contiene datos del juego.
set -eu
RAIZ="$(cd "$(dirname "$0")" && pwd)"
PELEA="$RAIZ/RemakePSPAlpha"
MENU="$RAIZ/MenuPSP"
JUEGO="$RAIZ/RESULTADO/PSP/GAME/BudokaiTenkaichi 3"
orden="${1:-}"
disco="${2:-}"

uso() { sed -n '2,29p' "$RAIZ/generar_todo.sh" | sed 's/^# \{0,1\}//'; exit 2; }
falta() { echo "ERROR: $*" >&2; exit 1; }

buscar() {
    encontrado=$(find "$disco" -type f -iname "$1" | head -n 1)
    [ -n "$encontrado" ] || falta "no está $1 en $disco"
    echo "$encontrado"
}

leer_disco() {
    [ -n "$disco" ] && [ -d "$disco" ] || falta "di la carpeta del disco: sh generar_todo.sh $orden <carpeta>"
    disco="$(cd "$disco" && pwd)"
    AFS1=$(buscar PZS3US1.AFS)
    AFS2=$(buscar PZS3US2.AFS)
    SLUS=$(buscar SLUS_216.78)
    [ "$(stat -c %s "$AFS1")" = 1462016000 ] || falta "PZS3US1.AFS no mide 1462016000 bytes: no es el del disco de PS2 USA"
}

# Lo que hace falta, antes de empezar: así no se para a la media hora
requisitos() {
    mal=0
    for p in python3 rsync ffmpeg gcc; do
        command -v "$p" >/dev/null || { echo "FALTA $p"; mal=1; }
    done
    python3 -c 'import numpy, PIL' 2>/dev/null || { echo "FALTA python3-numpy o python3-pil"; mal=1; }
    [ ! -f /etc/profile.d/pspdev.sh ] || . /etc/profile.d/pspdev.sh
    command -v psp-gcc >/dev/null || { echo "FALTA pspdev (psp-gcc)"; mal=1; }
    [ -f /etc/profile.d/pspdev.sh ] || { echo "FALTA /etc/profile.d/pspdev.sh (LEEME_PRIMERO.md, apartado 1)"; mal=1; }
    [ -x "$HOME/.cargo/bin/cargo" ] || { echo "FALTA Rust (~/.cargo/bin/cargo)"; mal=1; }
    [ -x "${RUSTPSP:-$HOME/src/rust-psp}/cargo-psp/target/release/cargo-psp" ] || { echo "FALTA cargo-psp compilado en ${RUSTPSP:-$HOME/src/rust-psp}"; mal=1; }
    [ $mal = 0 ] || falta "instala lo que falta: LEEME_PRIMERO.md, apartado 1"
    echo "requisitos: todo está"
}

# El juego entero: el menú, el combate y cada archivo de datos de la lista
comprobar() {
    python3 -B "$RAIZ/comprobar_juego.py" "$JUEGO"
}

datos_pelea() {
    leer_disco
    sh "$PELEA/Scripts/exportar_psp/exportar_todo.sh" "$AFS1" "$AFS2" "$SLUS"
}

videos() {
    leer_disco
    carpeta=$(dirname "$(buscar ZS3USOP.PSS)")
    (cd "$MENU" && python3 -B Scripts/exportar_videos.py --disco "$carpeta" --formato "${VIDEOS:-4:3}")
}

datos_menu() {
    leer_disco
    cd "$MENU"
    python3 -B Scripts/exportar_menu.py --afs "$AFS1" --afs2 "$AFS2"
    python3 -B Scripts/exportar_carga.py --afs "$AFS1"
    cd "$RAIZ"
    videos
}

# Van directas a data/menu/escenas3d/ (12 MB). El visor usa además los modelos de datos-pelea
escenas3d() {
    leer_disco
    mkdir -p "$JUEGO/data"
    python3 -B "$MENU/Scripts/exportar_escenas3d.py" "$AFS1" "$JUEGO/data"
}

pelea() { sh "$PELEA/Logic/build.sh"; }
menu() { (cd "$MENU" && sh Logic/construir.sh menu); }

union() {
    [ -e "$MENU/BT3Assets/combate/carga.bin" ] || falta "faltan las pantallas de carga: ejecuta antes datos-menu"
    sh "$MENU/Scripts/construir_combate.sh"
}

# Los datos exportados, en su carpeta de data/ dentro del juego. Los exportadores escriben en BT3Assets/psp/assets/, sin carpetas, porque
# unos leen lo que dejan otros; de ahí pasan directos a su sitio, sin una carpeta assets/ en el juego
ordenar() {
    set --
    for a in "$PELEA/BT3Assets/psp/assets" "$MENU/BT3Assets/psp/assets"; do
        [ ! -d "$a" ] || set -- "$@" "$a"
    done
    [ $# -gt 0 ] || falta "no hay datos exportados: ejecuta antes datos-pelea y datos-menu"
    mkdir -p "$JUEGO"
    python3 -B "$PELEA/Scripts/organizar_datos.py" "$JUEGO" --desde "$@"
    # Los archivos pequeños, en paquetes (data/packs): a la tarjeta le cuesta más abrirlos que leerlos. Con SUELTOS=1 se quedan sueltos
    if [ -z "${SUELTOS:-}" ]; then
        python3 -B "$PELEA/Scripts/pack_data.py" "$JUEGO"
    else
        rm -rf "$JUEGO/data/packs"      # el juego mira antes en los paquetes: los viejos taparían a los sueltos
    fi
}

# Todo en una carpeta: el menú (EBOOT.PBP), el combate (COMBATE.PBP) y los datos de los dos, ordenados en data/
juntar() {
    for f in "$MENU/BT3Assets/psp/EBOOT.PBP" "$MENU/BT3Assets/psp_combate/COMBATE.PBP"; do
        [ -e "$f" ] || falta "falta $f"
    done
    ordenar
    cp "$MENU/BT3Assets/psp/EBOOT.PBP" "$MENU/BT3Assets/psp_combate/COMBATE.PBP" "$JUEGO/"
    # restos de una prueba: con este archivo el menú se salta la intro
    rm -f "$JUEGO/data/menu/video_en_marcha.txt"
    echo "Listo: copia la carpeta $JUEGO a PSP/GAME/ de la tarjeta"
}

case "$orden" in
    todo) requisitos; datos_pelea; datos_menu; escenas3d; pelea; menu; union; juntar; comprobar ;;
    requisitos) requisitos ;;
    comprobar) comprobar ;;
    datos-pelea) datos_pelea; ordenar ;;
    datos-menu) datos_menu; ordenar; escenas3d ;;
    escenas3d) escenas3d ;;
    videos) videos; ordenar ;;
    ordenar) ordenar ;;
    pelea) pelea ;;
    menu) menu ;;
    union) union ;;
    juntar) juntar ;;
    *) uso ;;
esac
