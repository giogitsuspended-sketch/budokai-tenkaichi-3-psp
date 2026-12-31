#!/bin/sh
# Compila el combate unido al menú, sin tocar RemakePSPAlpha: copia su Logic/, le pone los cambios de Scripts/parche_combate.py y deja el
# resultado en BT3Assets/psp_combate/COMBATE.PBP. Uso (en WSL): sh Scripts/construir_combate.sh
#
# COMBATE.PBP va en la carpeta del combate en la PSP, al lado de su EBOOT.PBP: usa sus mismos assets/.
set -eu
cd "$(dirname "$0")/.."
menu=$(pwd)
origen="$menu/../RemakePSPAlpha/Logic"
copia="${COPIA_COMBATE:-$HOME/bt3_combate}"
RUSTPSP="${RUSTPSP:-$HOME/src/rust-psp}"
export PATH="$RUSTPSP/cargo-psp/target/release:$HOME/.cargo/bin:$PATH"

[ -e BT3Assets/combate/carga.bin ] || python3 Scripts/exportar_carga.py
mkdir -p "$copia"
# target/ es solo de la copia: el de otra carpeta puede dar por bueno código que no es
rsync -a --delete --checksum --exclude /target "$origen/" "$copia/"
python3 "$menu/Scripts/parche_combate.py" "$copia"
cd "$copia"
cargo psp --release
mkdir -p "$menu/BT3Assets/psp_combate"
cp target/mipsel-sony-psp/release/EBOOT.PBP "$menu/BT3Assets/psp_combate/COMBATE.PBP"
python3 "$menu/Scripts/poner_memsize.py" "$menu/BT3Assets/psp_combate/COMBATE.PBP"
ls -l "$menu/BT3Assets/psp_combate/COMBATE.PBP"
