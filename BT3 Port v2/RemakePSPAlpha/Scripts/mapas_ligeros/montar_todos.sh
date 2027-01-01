#!/bin/sh
# Monta los mapas ligeros de los escenarios que ya han pasado por Blender (blender_todos.sh). En Linux o WSL:
#   sh montar_todos.sh <PZS3US1.AFS> <carpeta de trabajo> <data/stages del juego> <data/stages_low de salida> [a la vez]
aqui=$(cd "$(dirname "$0")" && pwd)
export aqui AFS="$1" TRABAJO="$2" STAGES="$3" SALIDA="$4"
for f in "$TRABAJO"/hecho_[0-9][0-9].json; do n=$(basename "$f" .json); echo "${n#hecho_}"; done | xargs -P "${5:-6}" -I{} sh -c \
    'python3 -B "$aqui/ligero.py" montar "$AFS" $((1{} - 100)) "$TRABAJO" "$STAGES" "$SALIDA" || echo "e{}: FALLA"' 2>&1 | grep -v rellenados | sort
python3 -B "$aqui/medir.py" "$STAGES" "$SALIDA"
