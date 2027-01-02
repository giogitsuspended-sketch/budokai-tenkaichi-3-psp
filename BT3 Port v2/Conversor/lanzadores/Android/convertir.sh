#!/data/data/com.termux/files/usr/bin/bash
# El conversor en Android, dentro de Termux (https://f-droid.org/packages/com.termux). SIN PROBAR en un teléfono. No es una aplicación (APK).
#   1. termux-setup-storage        2. unzip en la carpeta de Termux, no en Descargas        3. bash convertir.sh
AQUI="$(cd "$(dirname "$0")" && pwd)" || exit 1
case "${PREFIX:-}" in *com.termux*) ;; *) echo "Esto es para Termux / This is for Termux"; exit 1 ;; esac
case "$AQUI" in "$HOME"/*) ;; *) echo "Descomprímelo en la carpeta de Termux / Extract it in Termux's own folder: $HOME"; exit 1 ;; esac
case "$AQUI" in "$HOME"/storage/*) echo "Descomprímelo fuera de storage / Extract it outside storage"; exit 1 ;; esac

falta=
command -v python >/dev/null || falta="$falta python"
command -v ffmpeg >/dev/null || falta="$falta ffmpeg"
command -v clang >/dev/null || falta="$falta clang"
python -c "import numpy" 2>/dev/null || falta="$falta python-numpy"
python -c "import PIL" 2>/dev/null || falta="$falta python-pillow"
if [ -n "$falta" ]; then
    echo "Falta / Missing. Instálalo y repite / Install and run again:"
    echo "  pkg install$falta"
    exit 1
fi
python -c "import scipy" 2>/dev/null || echo "Aviso: sin SciPy (python-scipy) el juego sale solo en inglés. / Without SciPy the game is only in English."
# convierte con varios procesos, y algunos Python de Android no saben
python -c "import concurrent.futures as c; c.ProcessPoolExecutor(1).shutdown()" || { echo "Este Python no sirve / This Python can't be used: multiprocessing"; exit 1; }
E="$AQUI/app/RemakePSPAlpha/Scripts/extraccion"
for n in rapido suavizar_vag; do
    [ -e "$E/lib$n.so" ] || clang -O2 -ffp-contract=off -shared -fPIC -o "$E/lib$n.so" "$E/$n.c" -lm || { echo "No compila / Can't compile: $n.c"; exit 1; }
done
termux-wake-lock 2>/dev/null
python -B "$AQUI/app/Conversor/lanzador.py" "$@"
r=$?
termux-wake-unlock 2>/dev/null
exit $r
