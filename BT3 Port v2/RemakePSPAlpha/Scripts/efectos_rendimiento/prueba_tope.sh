#!/bin/sh
# Compila el combate con el tope de 10 archivos abiertos de la PSP real (prueba_tope.py), en una copia. Uso (en WSL):
#   sh prueba_tope.sh <EBOOT.PBP de salida>
# Va en la carpeta del juego de PPSSPP, con pruebas.txt y guion.txt de tope/. No tienen que salir líneas «tope:» repetidas, «: no» ni «modelo del rival: no»
# en registro.txt.
set -eu
cd "$(dirname "$0")/../.."
raiz=$(pwd)
copia="${COPIA_TOPE:-$HOME/bt3tope}"
export PATH="${RUSTPSP:-$HOME/src/rust-psp}/cargo-psp/target/release:$HOME/.cargo/bin:$PATH"
mkdir -p "$copia"
rsync -a --delete --checksum --exclude /target Logic/ "$copia/"
python3 "$raiz/Scripts/efectos_rendimiento/prueba_tope.py" "$copia"
cd "$copia"
cargo psp --release
cp target/mipsel-sony-psp/release/EBOOT.PBP "$1"
python3 "$raiz/../MenuPSP/Scripts/poner_memsize.py" "$1"
