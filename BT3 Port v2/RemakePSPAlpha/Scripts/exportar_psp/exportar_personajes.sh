#!/bin/sh
# Convierte personajes, trajes (0..3), variantes dañadas (4..7) y transformaciones al formato BT3M v2 (con esqueleto),
# copia el archivo de animaciones de cada forma y exporta sus parámetros.
# Salida: BT3Assets/psp/assets/c<indice>_n<archivo>.bin, c<indice>_anim.bin, c<indice>_param.bin (junto al EBOOT).
#   sh Scripts/exportar_psp/exportar_personajes.sh [PZS3US1.AFS original]
# El AFS por defecto es $BT3_AFS o ../Source/respaldos/PZS3US1.AFS.original (respecto a la raíz del proyecto).
set -e
RAIZ="$(cd "$(dirname "$0")/../.." && pwd)"
AFS="${1:-${BT3_AFS:-$RAIZ/../Source/respaldos/PZS3US1.AFS.original}}"
X="$RAIZ/Scripts/extraccion"
OUT="$RAIZ/BT3Assets/psp/assets"
mkdir -p "$OUT"
# 1 Goku (Mid) -> 2 SSJ; 14 Gohan (Mid) -> 15 SSJ, 16 SSJ2; 0 Goku (Early)
for c in 1 2 14 15 16 0; do
  python3 "$X/export_psp_anims.py" "$AFS" "$c" "$OUT/c${c}_anim.bin"
  python3 "$X/export_psp_params.py" "$AFS" "$c" "$OUT/c${c}_param.bin"
  python3 "$X/export_psp_camtec.py" "$AFS" "$c" "$OUT/c${c}_camtec.bin"
  # colocación de las secuencias de técnica (rush)
  python3 "$X/export_psp_lugar.py" "$AFS" "$c" "$OUT/c${c}_lugar.bin"
  # bloque de cuerpo (volúmenes del cuerpo para los golpes)
  python3 "$X/export_psp_cuerpo.py" "$AFS" "$c" "$OUT/c${c}_cuerpo.bin"
  python3 "$X/export_psp_carga.py" "$AFS" "$c" "$OUT/c${c}_carga.bin"
  python3 "$X/export_psp_efectos.py" "$AFS" "$c" "$OUT"
  # cara del HUD (hoja de la cara del archivo del modelo)
  python3 "$X/export_psp_cara.py" "$AFS" "$c" "$OUT/c${c}_cara.bin"
  for n in 0 1 2 3 4 5 6 7; do
    python3 "$X/export_psp_model.py" "$AFS" "$c" "$OUT/c${c}_n${n}.bin" --aureola --traje "$n" 2>/dev/null || true
    # pasada de sombra del cel shading (archivo nuevo, opcional)
    python3 "$X/export_psp_sombra.py" "$AFS" "$c" "$OUT/c${c}_n${n}_sombra.bin" --aureola --traje "$n" 2>/dev/null || true
    # cara animada: ojos, bocas y labios (opcional)
    python3 "$X/export_psp_boca.py" "$AFS" "$c" "$OUT/c${c}_n${n}_boca.bin" --traje "$n" 2>/dev/null || true
  done
done
# tabla común de cortes de cámara (comun_cortes.bin)
python3 "$X/export_psp_comun.py" "$AFS" "$OUT/comun_cortes.bin"
# flags de animación (comun_animflags.bin)
python3 "$X/export_psp_animflags.py" "$AFS" "$OUT/comun_animflags.bin"
# tabla de ataques del roster (comun_ataques.bin)
python3 "$X/export_psp_ataques.py" "$AFS" "$OUT/comun_ataques.bin"
# colocación de las secuencias de técnica en cada escenario
python3 "$X/export_psp_lugar.py" --escenarios "$AFS" "$OUT/escenarios_lugar.bin"
python3 "$X/export_psp_caminos.py" "$AFS" "$OUT/escenarios_caminos.bin"
python3 "$X/export_psp_remate.py" "$AFS" "$OUT"
python3 "$X/export_psp_agua_fx.py" "$AFS" "$OUT"
# HUD de combate y aura (hud_tex.bin, aura_tex.bin, aura_prm.bin)
python3 "$X/export_psp_interfaz.py" "$AFS" "$OUT"
# parte de combo del HUD (hud_combo_tex.bin)
python3 "$X/export_psp_hud_combo.py" "$AFS" "$OUT"
# parte de avisos del HUD (hud_aviso_tex.bin: K.O., Perfect...)
python3 "$X/export_psp_hud_aviso.py" "$AFS" "$OUT/hud_aviso_tex.bin"
# efectos comunes de las habilidades (comun_eft.bin: impactos)
python3 "$X/export_psp_efectos.py" --comun "$AFS" "$OUT"
# efectos de la transformación (tr_eft.bin: EftTransformMgr_Init)
python3 "$X/export_psp_efectos.py" --transformacion "$AFS" "$OUT"
# cielos y terreno de escenarios (e<NN>_cielo*.bin, e<NN>_mapa*.bin): 0 = Yermo (mediodía)
for e in 0; do
  python3 "$X/export_psp_cielo.py" "$AFS" "$OUT" "$e"
  python3 "$X/export_psp_mapa.py" "$AFS" "$OUT" "$e"
  python3 "$X/export_psp_superficies.py" "$AFS" "$OUT" "$e"  # agua, lava y cascadas (e<NN>_sup*.bin)
done
find "$X" -name __pycache__ -exec rm -rf {} +
ls "$OUT" | wc -l
