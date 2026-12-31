#!/bin/sh
# Extrae un personaje completo de SLUS-21678 y lo verifica.
#   sh extraer_personaje.sh <PZS3US1.AFS original> <SLUS_216.78> <carpeta salida> <indice> <nombre> [AFS del disco PSP]
# Ejemplo: sh extraer_personaje.sh ../../Source/respaldos/PZS3US1.AFS.original \
#            ../../Source/pruebas/BT3PSP_test/disc/SLUS_216.78 ../prueba 0 goku_early
set -e
AFS="$1"; SLUS="$2"; OUT="$3"; CH="$4"; NAME="$5"; PSP="${6:--}"
D="$(cd "$(dirname "$0")" && pwd)"
MODEL=$(printf '0x%X' $((0x590 + CH * 10)))
mkdir -p "$OUT/verificacion"
python3 "$D/chara_names.py" "$AFS" "$CH" "$((CH + 1))"
python3 "$D/extract_model.py" "$AFS" "$MODEL" "$OUT/modelos/$NAME" "$NAME"
python3 "$D/render_check.py" "$OUT/modelos/$NAME" "$NAME"
python3 "$D/extract_battle_data.py" "$AFS" "$SLUS" "$OUT/datos_combate" "$CH:$NAME"
python3 "$D/extract_anims.py" "$AFS" "$CH" "$OUT/animaciones/$NAME" "$NAME" "$OUT/datos_combate/comun2_flags.json"
python3 "$D/render_pose.py" "$OUT/modelos/$NAME" "$NAME" "$OUT/animaciones/$NAME" "$OUT/verificacion/${NAME}_poses.png" \
    0:0 0x37:6 0x39:6 0x71:10 0xEF:5 0x26:0 0x47:10 0x10:10
mkdir -p "$OUT/logica_jugador"; [ -f "$OUT/Docs/logica_jugador/LOGICA_JUGADOR.md" ] || echo "(ver RemakePSPAlpha/logica_jugador)" > "$OUT/Docs/logica_jugador/LOGICA_JUGADOR.md"
python3 "$D/verify_all.py" "$OUT" "$AFS" "$PSP" "$CH:$NAME"
