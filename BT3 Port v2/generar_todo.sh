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
#   mapas-ligeros  los mapas de «Map Quality: Low» (necesita el disco, los datos de datos-pelea y Blender en Windows: BLENDER=<ruta de blender.exe>)
#   lejanos      los edificios, rocas y vehículos de lejos, rehechos con Blender, y las sombras de los objetos y los árboles (después de datos-pelea; antes de mapas-ligeros o detrás, da igual)
#   sombras      las sombras ligeras del suelo («Low»), rehechas con Blender (después de datos-pelea)
#   roturas      deja hechas las caídas de los objetos rompibles, para no calcularlas en la consola (después de datos-pelea). Hace falta un COMBATE.PBP
#                compilado con esto (después de las 4:10 del 31-12-2026): uno anterior no lee esos archivos y se queda sin objetos rompibles
#   idiomas      los textos y letreros de «Text» (PSP Settings), de MenuPSP/Idiomas/ a data/idiomas/. Con numpy, scipy y Pillow (PY=<python que los
#                tenga>); los letreros de PSP Settings, además con MenuPSP/Scripts/labelart/labelart.py (PROCEDENCIA.md)
#   pelea        compila solo la pelea
#   menu         compila solo el menú
#   union        compila el combate que abre el menú (COMBATE.PBP)
#   juntar       deja en RESULTADO/PSP/GAME/ la carpeta para la PSP, con los datos en data/
#   aemu         instala aemu en la tarjeta de una PSP, para jugar en Online:  WIFI=<tu wifi> sh generar_todo.sh aemu E:
#                (juntar ya lo deja preparado en RESULTADO/aemu_para_la_tarjeta; créditos y licencia, en Online/aemu/CREDITOS.md)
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

uso() { sed -n '2,37p' "$RAIZ/generar_todo.sh" | sed 's/^# \{0,1\}//'; exit 2; }
falta() { echo "ERROR: $*" >&2; exit 1; }

buscar() {
    encontrado=$(find "$disco" -type f -iname "$1" | head -n 1)
    [ -n "$encontrado" ] || falta "no está $1 en $disco"
    echo "$encontrado"
}

# Un disco modificado (otros trajes, otro doblaje), como lo leen los exportadores: RemakePSPAlpha/Scripts/extraccion/normalizar_disco.py.
# Dice qué archivo usar: el mismo, si ya está como el original
como_el_original() {
    d="$RAIZ/RemakePSPAlpha/BT3Assets/disco_normalizado"
    n="$RAIZ/RemakePSPAlpha/Scripts/extraccion/normalizar_disco.py"
    huella="$(stat -c '%s %Y' "$1") $(cksum < "$n")"
    mkdir -p "$d"
    if [ "$(cat "$d/$2.huella" 2>/dev/null)" != "$huella" ]; then
        rm -f "$d/$2" "$d/$2.huella"
        cod=0
        python3 -B "$n" "$1" "$d/$2" >&2 || cod=$?
        [ $cod = 0 ] || [ $cod = 3 ] || falta "no se puede leer $2"
        echo "$huella" > "$d/$2.huella"
    fi
    if [ -e "$d/$2" ]; then echo "$d/$2"; else echo "$1"; fi
}

leer_disco() {
    [ -n "$disco" ] && [ -d "$disco" ] || falta "di la carpeta del disco: sh generar_todo.sh $orden <carpeta>"
    disco="$(cd "$disco" && pwd)"
    AFS1=$(buscar PZS3US1.AFS)
    AFS2=$(buscar PZS3US2.AFS)
    SLUS=$(buscar SLUS_216.78)
    [ "$(head -c 3 "$AFS1")" = AFS ] || falta "PZS3US1.AFS no es un archivo AFS: el disco está dañado"
    AFS1=$(como_el_original "$AFS1" PZS3US1.AFS)
    AFS2=$(como_el_original "$AFS2" PZS3US2.AFS)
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

# Van directos a data/stages_low/ (36 MB). Unos 5 minutos en 8 hilos. No están en «todo»: sin ellos, Low se ve como High
mapas_ligeros() {
    leer_disco
    blender="${BLENDER:-/mnt/c/Program Files/Blender Foundation/Blender 5.3/blender.exe}"
    [ -x "$blender" ] || falta "no está Blender: di dónde con BLENDER=<ruta de blender.exe>"
    l="$PELEA/Scripts/mapas_ligeros"
    t="$MENU/BT3Assets/mapas_ligeros"
    mkdir -p "$t"
    seq 0 34 | xargs -P 6 -I{} python3 -B "$l/ligero.py" extraer "$AFS1" {} "$t"
    sh "$l/blender_todos.sh" "$blender" "$t"
    sh "$l/montar_todos.sh" "$AFS1" "$t" "$JUEGO/data/stages" "$JUEGO/data/stages_low"
}

# Unos 12 minutos en 8 hilos la primera vez. No está en «todo»: sin él quedan los modelos de lejos de los exportadores. Hay que repetirlo tras datos-pelea
lejanos() {
    export BLENDER="${BLENDER:-/mnt/c/Program Files/Blender Foundation/Blender 5.3/blender.exe}"
    [ -x "$BLENDER" ] || falta "no está Blender: di dónde con BLENDER=<ruta de blender.exe>"
    l="$PELEA/Scripts/lejanos"
    t="$PELEA/BT3Assets/lejanos"
    rm -rf "$t/salida"
    mkdir -p "$t"
    sh "$l/lejanos.sh" "$JUEGO/data/stages" "$t" "$t/salida" "${HILOS:-6}"
    python3 -B "$l/lejanos.py" instalar "$t/salida" "$JUEGO/data/stages" "$t/antes"
    # las sombras, sobre lo anterior
    rm -rf "$t/sombras"
    seq 0 34 | xargs -P "${HILOS:-6}" -I{} python3 -B "$l/sombras.py" "$JUEGO/data/stages" {} "$t/sombras"
    python3 -B "$l/lejanos.py" instalar "$t/sombras" "$JUEGO/data/stages" "$t/antes"
}

# Unos minutos en 8 hilos. No está en «todo»: sin él, el juego calcula las sombras ligeras al cargar. Hay que repetirlo tras datos-pelea
sombras() {
    export BLENDER="${BLENDER:-/mnt/c/Program Files/Blender Foundation/Blender 5.3/blender.exe}"
    [ -x "$BLENDER" ] || falta "no está Blender: di dónde con BLENDER=<ruta de blender.exe>"
    l="$PELEA/Scripts/sombras"
    sh "$l/sombras.sh" "$PELEA/BT3Assets/psp/assets" "$PELEA/BT3Assets/sombras" "${HILOS:-6}"
    python3 -B "$l/instalar.py" "$PELEA/BT3Assets/psp/assets" "$JUEGO"
}

# Unos 5 minutos la primera vez (compila el simulador). Lo de antes queda en BT3Assets/destruccion/antes
roturas() {
    t="$PELEA/BT3Assets/destruccion"
    sh "$PELEA/Scripts/destruccion/hornear.sh" "$JUEGO/data/stages" "$t/salida"
    python3 -B "$PELEA/Scripts/lejanos/lejanos.py" instalar "$t/salida" "$JUEGO/data/stages" "$t/antes"
}

# De los datos ya exportados y de las traducciones (13 MB por idioma)
idiomas() {
    py="${PY:-python3}"
    labelart="${LABELART:-$MENU/Scripts/labelart}"
    "$py" -c "import numpy, scipy, PIL" 2>/dev/null || falta "a $py le falta numpy, scipy o Pillow: PY=<otro python>"
    sale="$MENU/BT3Assets/idiomas"
    [ -e "$sale/menus.json" ] || "$py" -B "$MENU/Scripts/idiomas_textos.py" extraer
    for d in "$MENU"/Idiomas/*/; do
        i=$(basename "$d")
        "$py" -B "$MENU/Scripts/idiomas_textos.py" hacer "$i"
        "$py" -B "$MENU/Scripts/dibujos_idioma.py" "$i"
        [ ! -e "$labelart/labelart.py" ] || "$py" -B "$MENU/Scripts/letreros_idioma.py" "$labelart" "$i"
        rm -rf "$JUEGO/data/idiomas/$i"
        mkdir -p "$JUEGO/data/idiomas"
        cp -r "$sale/$i" "$JUEGO/data/idiomas/"
    done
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

# aemu, de Kethen y Coldbird (Online/aemu/CREDITOS.md), en la tarjeta de la PSP: la letra de Windows (E:) o la carpeta donde esté montada
aemu() {
    [ -n "$disco" ] || falta "di la tarjeta de la PSP: WIFI=<tu wifi> sh generar_todo.sh aemu E:"
    t="$disco"
    case "$disco" in
        [A-Za-z]:|[A-Za-z]:/|[A-Za-z]:\\)
            l=$(printf %.1s "$disco" | tr A-Z a-z)
            t="/mnt/$l"
            if ! mountpoint -q "$t"; then
                s=; [ "$(id -u)" = 0 ] || s=sudo
                $s mkdir -p "$t" && $s mount -t drvfs "$l:" "$t" || falta "no se puede abrir la unidad $disco"
                montada=1
            fi ;;
    esac
    mal=0
    python3 -B "$RAIZ/Online/instalar_aemu.py" tarjeta "$t" || mal=1
    if [ -n "${montada:-}" ]; then sync; $s umount "$t"; fi     # si no, Windows no deja expulsarla
    return $mal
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
    python3 -B "$RAIZ/Online/instalar_aemu.py" preparar "$RAIZ/RESULTADO"
    echo "Listo: copia la carpeta $JUEGO a PSP/GAME/ de la tarjeta"
}

case "$orden" in
    todo) requisitos; datos_pelea; datos_menu; escenas3d; pelea; menu; union; juntar; comprobar ;;
    requisitos) requisitos ;;
    comprobar) comprobar ;;
    datos-pelea) datos_pelea; ordenar ;;
    datos-menu) datos_menu; ordenar; escenas3d ;;
    escenas3d) escenas3d ;;
    mapas-ligeros) mapas_ligeros ;;
    lejanos) lejanos ;;
    roturas) roturas ;;
    sombras) sombras ;;
    idiomas) idiomas ;;
    aemu) aemu ;;
    videos) videos; ordenar ;;
    ordenar) ordenar ;;
    pelea) pelea ;;
    menu) menu ;;
    union) union ;;
    juntar) juntar ;;
    *) uso ;;
esac
