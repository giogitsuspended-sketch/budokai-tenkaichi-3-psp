#!/bin/sh
# Compila el EBOOT (WSL). Requiere rustup con nightly-2026-04-13 + rust-src y las herramientas de cargo-psp
# compiladas desde el repo rust-psp (por defecto en ~/src/rust-psp/cargo-psp/target/release).
# El EBOOT se copia a BT3Assets/psp/ (la carpeta del juego, junto a los assets extraídos; no se comparte).
set -e
RUSTPSP="${RUSTPSP:-$HOME/src/rust-psp}"
export PATH="$RUSTPSP/cargo-psp/target/release:$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")"
cargo psp --release "$@"
mkdir -p ../BT3Assets/psp
cp target/mipsel-sony-psp/release/EBOOT.PBP ../BT3Assets/psp/EBOOT.PBP
ls -l ../BT3Assets/psp/EBOOT.PBP
