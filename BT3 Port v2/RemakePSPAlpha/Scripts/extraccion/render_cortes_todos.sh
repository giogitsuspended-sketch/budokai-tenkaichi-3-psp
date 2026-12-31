#!/bin/sh
# Hojas de cortes de cámara de los personajes con modelo extraído (lee y escribe en BT3Assets).
#   sh Scripts/extraccion/render_cortes_todos.sh goku_mid gohan_mid ...
D="$(cd "$(dirname "$0")" && pwd)"
A="$D/../../BT3Assets"
for n in "$@"; do
  python3 "$D/render_cortes.py" "$A/modelos/$n" "$n" "$A/camara/camara_$n.json" "$A/camara/cortes_$n.png"
done
rm -rf "$D/__pycache__"
