#!/bin/sh
# Compila la fase 0 y deja en BT3Assets/psp_salto/ las dos carpetas que se copian a ms0:/PSP/GAME/.
# Uso (en WSL): sh Scripts/preparar_psp.sh
set -eu
cd "$(dirname "$0")/.."

sh Logic/construir.sh salto
for carpeta in BT3MENU BT3COMBATE; do
    mkdir -p "BT3Assets/psp_salto/$carpeta"
    cp "Logic/salida/salto/$carpeta/EBOOT.PBP" "BT3Assets/psp_salto/$carpeta/EBOOT.PBP"
done
ls -l BT3Assets/psp_salto/*/EBOOT.PBP
