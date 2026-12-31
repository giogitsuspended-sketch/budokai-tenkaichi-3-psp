#!/bin/sh
# Solo los parámetros (movimiento, ki blasts, cortes de cámara propios, técnicas, habilidades) de cada forma:
# BT3Assets/psp/assets/c<pers>_param.bin
#   sh Scripts/exportar_psp/exportar_params.sh [PZS3US1.AFS original]
set -e
RAIZ="$(cd "$(dirname "$0")/../.." && pwd)"
AFS="${1:-${BT3_AFS:-$RAIZ/../Source/respaldos/PZS3US1.AFS.original}}"
X="$RAIZ/Scripts/extraccion"
mkdir -p "$RAIZ/BT3Assets/psp/assets"
for c in 1 2 14 15 16 0; do
  python3 "$X/export_psp_params.py" "$AFS" "$c" "$RAIZ/BT3Assets/psp/assets/c${c}_param.bin"
done
rm -rf "$X/__pycache__"
