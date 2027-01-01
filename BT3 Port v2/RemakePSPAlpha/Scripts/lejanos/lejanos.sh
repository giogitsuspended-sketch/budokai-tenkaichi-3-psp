#!/bin/sh
# Rehace los modelos de lejos de los escenarios ya exportados (lejanos.py), con un Blender por modelo. En WSL:
#   sh lejanos.sh <data/stages> <trabajo> <salida> <a la vez> [escenario...]          (sin escenarios: todos)
# Las formas ya hechas se guardan en <trabajo>/formas: al repetir, o con el mismo mapa a otra hora, no se vuelven a hacer.
set -e
aqui=$(cd "$(dirname "$0")" && pwd)
stages="$1" trabajo="$2" salida="$3" hilos="$4"
shift 4
[ $# -gt 0 ] || set -- $(seq 0 34)
export B="${BLENDER:-/mnt/c/Program Files/Blender Foundation/Blender 5.3/blender.exe}" G="$(wslpath -m "$aqui/objetos_blender.py")" aqui stages trabajo salida
export WSLENV="${WSLENV:+$WSLENV:}FORMA:JUNTAS"
mkdir -p "$trabajo/formas" "$salida"
export F="$(wslpath -m "$trabajo/formas")"
printf '%s\n' "$@" | xargs -P "$hilos" -I{} python3 -B "$aqui/lejanos.py" extraer "$stages" {} "$trabajo"
for f in "$trabajo"/formas/*.ent.json; do n=$(basename "$f" .ent.json); [ -s "$trabajo/formas/$n.json" ] || echo "$n"; done | xargs -P "$hilos" -I{} sh -c \
    '"$B" -b --factory-startup -P "$G" -- "$F/{}.ent.json" "$F/{}.json" 2>&1 | grep -E "RESULTADO|Error|line " || true'
printf '%s\n' "$@" | xargs -P "$hilos" -I{} sh -c 'python3 -B "$aqui/lejanos.py" montar "$stages" {} "$trabajo" "$salida" || echo "escenario {}: FALLA"'
