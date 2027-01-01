#!/bin/sh
# Pasa por Blender los triángulos de todos los escenarios. En Git Bash o WSL: sh blender_todos.sh <blender.exe> <carpeta de trabajo> [a la vez]
# Se puede repetir: los que ya están hechos no se tocan. Tolerancias: 3 px de forma, 8 de textura y 40 (de 128) de color, vistos desde la zona de pelea.
aqui=$(cd "$(dirname "$0")" && pwd)
# el Blender de Windows quiere rutas de Windows
if command -v wslpath >/dev/null; then aqui=$(wslpath -m "$aqui"); elif command -v cygpath >/dev/null; then aqui=$(cygpath -m "$aqui"); fi
export BLENDER="$1" GUION="$aqui/../efectos_rendimiento/ciudad_blender.py" FORMA="${FORMA:-3}" TEXTURA="${TEXTURA:-8}" COLOR="${COLOR:-40}"
# desde WSL, las variables solo llegan a un programa de Windows si van en WSLENV
export WSLENV="${WSLENV:+$WSLENV:}FORMA:TEXTURA:COLOR"
cd "$2" || exit 1
for f in crudo_*.json; do n=${f#crudo_}; [ -s "hecho_$n" ] || echo "${n%.json}"; done | xargs -P "${3:-6}" -I{} sh -c \
    '"$BLENDER" -b --factory-startup -P "$GUION" -- crudo_{}.json tmp_{}.json 2>&1 | grep -E "RESULTADO|Error" && mv tmp_{}.json hecho_{}.json'
