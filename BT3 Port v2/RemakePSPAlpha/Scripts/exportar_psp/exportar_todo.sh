#!/bin/sh
# Exporta TODO el plantel, los escenarios 0..34 y los archivos comunes al formato del port de PSP, con los índices roster.bin y
# escenarios.bin y el informe de exportación (Docs/port/EXPORTAR_TODO_DISENO.md).
#   sh Scripts/exportar_psp/exportar_todo.sh [PZS3US1.AFS original] [PZS3US2.AFS original] [SLUS_216.78]
# El AFS por defecto es $BT3_AFS o ../Source/respaldos/PZS3US1.AFS.original. El segundo ($BT3_AFS2) hace falta para la música, las voces y
# la historia; el ejecutable, para las tablas de la IA, las caras y los menús de la batalla. Sin ellos, esos se quedan como estén.
# Salida: BT3Assets/psp/assets (junto al EBOOT); informe también en Docs/port/INFORME_EXPORTACION.md (sin datos).
# Un fallo de una forma o un escenario no para el resto: queda en el informe y fuera del índice.
# Si se corta, al repetirlo sigue por donde iba: lo hecho se apunta en BT3Assets/psp/hecho. BT3_DE_CERO=1 lo hace todo otra vez.
set -e
RAIZ="$(cd "$(dirname "$0")/../.." && pwd)"
AFS="${1:-${BT3_AFS:-$RAIZ/../Source/respaldos/PZS3US1.AFS.original}}"
AFS2="${2:-${BT3_AFS2:-}}"
SLUS="${3:-}"
X="$RAIZ/Scripts/extraccion"
OUT="$RAIZ/BT3Assets/psp/assets"
mkdir -p "$OUT"
set -- "$AFS" "$OUT" --informe-docs "$RAIZ/Docs/port/INFORME_EXPORTACION.md"
[ -z "$AFS2" ] || set -- "$@" --afs2 "$AFS2"
[ -z "$SLUS" ] || set -- "$@" --slus "$SLUS"
python3 -B "$X/exportar_todo.py" "$@"
# informe de efectos que faltan
python3 -B "$X/informe_efectos.py" "$AFS" "$OUT" "$RAIZ/Docs/port/EFECTOS_FALTANTES.md"
ls "$OUT" | wc -l
