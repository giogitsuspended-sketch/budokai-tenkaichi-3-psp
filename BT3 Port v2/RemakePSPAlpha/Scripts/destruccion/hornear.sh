#!/bin/sh
# Deja hechas las caídas de los trozos de los objetos rompibles (Logic/src/combate/destructibles.rs, versión 2 de e<NN>_esc.bin). En WSL:
#   sh hornear.sh <data/stages> <salida>          -> <salida>/e<NN>/e<NN>_esc.bin
# Usa el mismo código del juego, en el simulador. Los que ya lo están se saltan.
set -e
mkdir -p "$2"
export BT3_STAGES="$(cd "$1" && pwd)" BT3_HECHAS="$(cd "$2" && pwd)" PATH="$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/../simulador_batalla"
CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/sim_target}" cargo test --release -p "${SIM:-sim}" destructibles::pruebas::hornear -- --nocapture --test-threads=1 2>&1 | grep -E "^test .*ok|^e[0-9]+:|panicked|error|FAILED|test result|warning: unused"
