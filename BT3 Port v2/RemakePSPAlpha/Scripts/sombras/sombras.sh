#!/bin/sh
# Rehace con Blender las sombras ligeras del suelo (ajuste «Low») de todos los luchadores, compañeros y objetos ya exportados. En WSL:
#   sh sombras.sh <assets> <trabajo> <a la vez> [modelo...]        (sin modelos: todos; c0_n0, p100_r2t0...)
# Dos vueltas (VUELTAS): la segunda protege lo que tapaba los agujeros de la primera. De cada modelo queda la de menos agujeros y, si empatan, la que menos
# se aparta del modelo entero (comprobar.rs). Los trajes con la misma forma se hacen una vez.
# Deja <modelo>_suelo.bin en <assets> y el resumen en <trabajo>/resumen.txt. Acaba con error si alguna no vale; esa no se instala.
set -e
aqui=$(cd "$(dirname "$0")" && pwd)
assets=$(cd "$1" && pwd) hilos="$3"
mkdir -p "$2/base"
trabajo=$(cd "$2" && pwd)
shift 3
[ $# -gt 0 ] || set -- $(cd "$assets" && ls | grep -E '^(c[0-9]+_n[0-9]|o[0-9]+|p[0-9]+_[rkm][0-9]+(t[0-9]*)?)\.bin$' | sed 's/\.bin$//')
B="${BLENDER:-/mnt/c/Program Files/Blender Foundation/Blender 5.3/blender.exe}"
c="$(mktemp -d)"
trap 'rm -rf "$c"' EXIT
"$HOME/.cargo/bin/rustc" --edition 2024 -O -o "$c/comprobar" "$aqui/comprobar.rs"
# los que no tienen triángulos no llevan sombra. todos.txt: modelo, triángulos, los de ahora, suma de la forma
printf '%s\n' "$@" | xargs -P "$hilos" -n 12 "$c/comprobar" base "$assets" "$trabajo/base" 2>/dev/null | awk '$3 > 0' | sort > "$trabajo/todos.txt"
sort -s -k4,4 -u "$trabajo/todos.txt" | sort -k3,3nr | cut -d' ' -f1 > "$trabajo/lista"
rm -f "$trabajo"/parte.*
split -n "r/$hilos" "$trabajo/lista" "$trabajo/parte."
export WSLENV="${WSLENV:+$WSLENV:}VUELTA" HUECOS="$trabajo/base"
: > "$trabajo/vueltas.txt"
v=0
while [ "$v" -lt "${VUELTAS:-2}" ]; do
    rm -rf "$trabajo/vuelta$v"
    mkdir -p "$trabajo/vuelta$v"
    for p in "$trabajo"/parte.*; do
        (VUELTA=$v "$B" -b --factory-startup -P "$(wslpath -m "$aqui/sombras_blender.py")" -- "$(wslpath -m "$assets")" "$(wslpath -m "$trabajo/base")" \
            "$(wslpath -m "$trabajo/vuelta$v")" "$(wslpath -m "$p")" 2>&1 | tr -d '\r' | grep -E 'FALLA|Error|line ' || true) &
    done
    wait
    xargs -P "$hilos" -n 8 "$c/comprobar" mirar "$assets" "$trabajo/vuelta$v" < "$trabajo/lista" 2>/dev/null | grep -E ' (ok|MAL) ' | sed "s/\$/ $v/" >> "$trabajo/vueltas.txt" || true
    v=$((v + 1))
done
python3 -B "$aqui/elegir.py" "$assets" "$trabajo"
