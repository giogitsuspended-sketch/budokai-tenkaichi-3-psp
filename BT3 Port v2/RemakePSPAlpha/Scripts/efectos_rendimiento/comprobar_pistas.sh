#!/bin/sh
# Comprueba en el PC, con las animaciones de todos los personajes, que animacion/pista.rs da lo mismo, bit a bit, que el algoritmo anterior.
# Uso (en WSL): sh comprobar_pistas.sh [carpeta assets]. Tarda unos 10 segundos.
set -eu
cd "$(dirname "$0")"
sal=$(mktemp -d)
trap 'rm -rf "$sal"' EXIT
rustc --edition 2024 -O --crate-name psp --crate-type rlib -o "$sal/libpsp.rlib" ../simulador_batalla/psp/src/lib.rs 2>/dev/null
rustc --edition 2024 -O --cfg test -A warnings --extern psp="$sal/libpsp.rlib" -o "$sal/comprobar" comprobar_pistas.rs
"$sal/comprobar" "${1:-../../BT3Assets/psp/assets}"
