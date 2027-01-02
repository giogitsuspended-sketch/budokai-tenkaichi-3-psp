#!/bin/bash
# El conversor en Mac. SIN PROBAR en un Mac. Necesita las herramientas de Xcode, Python 3.10 a 3.13 y FFmpeg; no los instala: dice cómo.
# NumPy, SciPy y Pillow van en una carpeta propia, sin tocar el Python del sistema.
AQUI="$(cd "$(dirname "$0")" && pwd)" || exit 1
PATH="$PATH:/opt/homebrew/bin:/usr/local/bin"
SUYO="$HOME/Library/Application Support/BT3 PSP Converter/python"
fin() { echo "$1"; read -r -p "[Enter] "; exit "${2:-1}"; }

xcode-select -p >/dev/null 2>&1 || fin "Falta el compilador / Compiler missing:  xcode-select --install"
command -v ffmpeg >/dev/null || fin "Falta FFmpeg / FFmpeg missing (https://brew.sh):  brew install ffmpeg"
if ! "$SUYO/bin/python3" -c "import numpy, scipy, PIL" 2>/dev/null; then
    PY=
    for v in 3.12 3.13 3.11 3.10; do command -v "python$v" >/dev/null && PY="python$v" && break; done
    [ -n "$PY" ] || fin "Falta Python 3.10-3.13 / Python missing:  brew install python@3.12"
    read -r -p "¿Descargar NumPy, SciPy y Pillow de pypi.org? / Download them from pypi.org? [s/y, n] " r
    case "$r" in [sSyY]*) ;; *) fin "Sin ellos no puede convertir. / It can't convert without them." ;; esac
    "$PY" -m venv --clear "$SUYO" && "$SUYO/bin/python3" -m pip install --only-binary :all: numpy==2.2.6 scipy==1.15.3 pillow==11.3.0 ||
        fin "No se han podido instalar. / They couldn't be installed."
fi
# el sonido no sale sin estas dos bibliotecas: se compilan en cada Mac, que así son de su procesador
E="$AQUI/app/RemakePSPAlpha/Scripts/extraccion"
for n in rapido suavizar_vag; do
    [ -e "$E/lib$n.so" ] || cc -O2 -ffp-contract=off -shared -fPIC -o "$E/lib$n.so" "$E/$n.c" -lm || fin "No compila / Can't compile: $n.c"
done
# caffeinate: que el Mac no se duerma a medias
caffeinate -i "$SUYO/bin/python3" -B "$AQUI/app/Conversor/lanzador.py" "$@"
fin "" $?
