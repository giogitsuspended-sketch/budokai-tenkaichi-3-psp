#!/bin/sh
# Compila la prueba de 30 segundos de City Ruins (prueba_city.py) en una copia, ~/bt3city. Uso (en WSL): sh prueba_city.sh <EBOOT.PBP de salida> [etiqueta]
set -eu
cd "$(dirname "$0")/../.."
raiz=$(pwd)
copia="${COPIA_CITY:-$HOME/bt3city}"
export PATH="${RUSTPSP:-$HOME/src/rust-psp}/cargo-psp/target/release:$HOME/.cargo/bin:$PATH"
mkdir -p "$copia"
rsync -a --delete --checksum --exclude /target Logic/ "$copia/"
python3 "$raiz/Scripts/efectos_rendimiento/prueba_city.py" "$copia" "${2:-}"
[ -z "${ROTURA:-}" ] || python3 "$raiz/Scripts/destruccion/medir_rotura.py" "$copia"
[ -z "${IMAGENES:-}" ] || python3 "$raiz/Scripts/efectos_rendimiento/prueba_imagenes.py" poner "$copia"
sed -i "s/^title = .*/title = \"BT3 Prueba City Ruins 30s${2:+ ($2)}\"/" "$copia/Psp.toml"
cd "$copia"
cargo psp --release
cp target/mipsel-sony-psp/release/EBOOT.PBP "$1"
python3 "$raiz/../MenuPSP/Scripts/poner_memsize.py" "$1"
