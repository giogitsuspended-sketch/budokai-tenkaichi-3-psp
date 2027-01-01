#!/bin/sh
# Monta el conversor de Windows, listo para abrir o para comprimir y compartir. En WSL:
#
#   sh Conversor/empaquetar.sh [carpeta con EBOOT.PBP y COMBATE.PBP] [salida]
#
# Sin decir nada, los programas son los últimos que ha compilado generar_todo.sh (menu y union), y la salida, RESULTADO/Dragon Ball Z - Budokai Tenkaichi 3 Definitive Converter.
# A COMBATE.PBP se le quitan las imágenes de carga, que salen del disco: convertir.py pone las de cada uno en el hueco. El paquete no lleva ningún dato
# del juego. Dos consolas solo juegan juntas con los mismos programas: comparte un solo paquete.
#
# Hace falta: apt install gcc-mingw-w64-i686 gcc-mingw-w64-x86-64 fonts-dejavu-extra python3-numpy python3-pil curl unzip
# Y Blender 5.0 para Windows, entero: BLENDER_DIR=<carpeta>. De él solo entra lo que hace falta (reducir_blender.py), con sus licencias. Y rustc con el destino
# x86_64-pc-windows-gnu, para comprobar.exe (Scripts/sombras/comprobar.rs), o COMPROBAR=<comprobar.exe> ya hecho.
# La primera vez baja Python, NumPy, Pillow y FFmpeg de sus sitios oficiales, a ~/.cache/bt3_conversor. Claude para mofazz.
set -eu
cd "$(dirname "$0")/.."
R=$(pwd)
falta() { echo "ERROR: $*" >&2; exit 1; }
PROG="${1:-}"
SAL="${2:-$R/RESULTADO/Dragon Ball Z - Budokai Tenkaichi 3 Definitive Converter}"
CC=i686-w64-mingw32-gcc         # el código del juego guarda punteros en 32 bits
OBRA="${OBRA:-$HOME/bt3_conversor}"
BAJA="${BAJA:-$HOME/.cache/bt3_conversor}"
PY=3.12.10 NUMPY=2.2.6 PILLOW=11.3.0 SCIPY=1.15.3
for p in $CC i686-w64-mingw32-windres x86_64-w64-mingw32-gcc python3 curl unzip; do command -v $p >/dev/null || falta "no está $p (mira la cabecera de este guion)"; done
LETRA=/usr/share/fonts/truetype/dejavu/DejaVuSansCondensed-Bold.ttf
[ -e $LETRA ] || falta "no está $LETRA: apt install fonts-dejavu-extra"
python3 -B Conversor/idiomas/comprobar.py || falta "hay textos sin traducir"
if [ -n "$PROG" ]; then EB="$PROG/EBOOT.PBP" CO="$PROG/COMBATE.PBP"; else EB=MenuPSP/BT3Assets/psp/EBOOT.PBP CO=MenuPSP/BT3Assets/psp_combate/COMBATE.PBP; fi
for f in "$EB" "$CO" MenuPSP/BT3Assets/combate/carga.bin; do [ -e "$f" ] || falta "falta $f: antes, sh generar_todo.sh menu y union"; done

echo "== La ventana"
mkdir -p "$OBRA/obj"
rm -f "$OBRA/obj/"* "$OBRA/mal"
rsync -a --delete --exclude /salida MenuPSP/Logic "$OBRA/"
cd "$OBRA"
C="-O2 -w -msse2 -mfpmath=sse -mno-ms-bitfields -DPORT=1 -DMENU_PSP=1 -iquote Logic/juego/include -iquote Logic/psp -include port_compat.h -include Logic/conversor/compat.h"
JUEGO="-std=gnu89 -fcommon -fno-strict-aliasing -ffp-contract=off -fsigned-char -fsigned-bitfields -fno-short-enums -fno-builtin"
NUEVO="-std=gnu99 -D__USE_MINGW_ANSI_STDIO=1"
compila() { # opciones, archivos
    op=$1; shift
    printf '%s\n' "$@" | xargs -P 8 -I{} sh -c "$CC $op $C -c {} -o obj/\$(echo {} | tr / _).o || touch mal"
    [ ! -e mal ] || falta "no compila"
}
compila "$JUEGO" Logic/juego/src/*/*.c
compila "$NUEVO" Logic/juego/src/globales.c Logic/comun/traspaso.c \
    $(for n in ajustes idioma anclajes archivos bordes combate consola faltantes linea mando medidas memoria memoria64 menu_mods autoguardado mods paquete rutas recoloca repeticiones sala respaldo \
        retorno simulado sonido tarjeta trozos versus; do echo Logic/psp/$n.c; done) \
    $(for n in dib_anota escena_pc fondo_pc guardado_pc pintor red_pc teclado_pc video_pc; do echo Logic/pc/$n.c; done)
# de aquí para arriba, a una biblioteca: así solo entra lo que se usa
i686-w64-mingw32-ar rcs obj/lib.a obj/*.o
compila "$NUEVO" $(ls Logic/conversor/*.c | grep -v prueba_)
i686-w64-mingw32-windres Logic/conversor/conversor.rc -I Logic/conversor -O coff obj/rc.res
# tres funciones se llaman en el juego por su nombre en ensamblador, y Windows les pone delante un guion bajo
$CC -s -mwindows -static -Wl,--defsym,Snd_PlaySe=_Snd_PlaySe,--defsym,MsgWin_Init=_MsgWin_Init,--defsym,Num_Draw=_Num_Draw -o conversor.exe obj/Logic_conversor_*.o obj/rc.res \
    obj/lib.a -lopengl32 -lgdi32 -lwinmm -lole32 -luuid -lshell32 -lshlwapi -lwlanapi -lm
cd "$R"

echo "== Python y FFmpeg"
mkdir -p "$BAJA"
baja() { [ -s "$BAJA/$1" ] || { curl -fL --retry 3 -sS -o "$BAJA/$1.parte" "$2" && mv "$BAJA/$1.parte" "$BAJA/$1"; } || falta "no se puede bajar $2"; }
baja python.zip https://www.python.org/ftp/python/$PY/python-$PY-embed-amd64.zip
for x in numpy==$NUMPY pillow==$PILLOW scipy==$SCIPY; do
    ls "$BAJA"/$(echo $x | sed 's/==/-/')-*.whl >/dev/null 2>&1 || python3 - "$x" "$BAJA" <<'P'
import json, os, sys, urllib.request, hashlib
n, v = sys.argv[1].split("==")
for f in json.load(urllib.request.urlopen("https://pypi.org/pypi/%s/%s/json" % (n, v)))["urls"]:
    if f["filename"].endswith("-cp312-cp312-win_amd64.whl"):
        b = urllib.request.urlopen(f["url"]).read()
        assert hashlib.sha256(b).hexdigest() == f["digests"]["sha256"]
        open(os.path.join(sys.argv[2], f["filename"]), "wb").write(b)
        break
else:
    sys.exit("no hay " + sys.argv[1])
P
done
baja ffmpeg.zip https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip

echo "== La carpeta"
rm -rf "$OBRA/paquete"
A="$OBRA/paquete/app"
mkdir -p "$A/python/Lib/site-packages" "$A/Conversor/programas" "$A/RemakePSPAlpha/Scripts" "$A/MenuPSP" "$A/licencias"
unzip -q "$BAJA/python.zip" -d "$A/python"
rm -f "$A/python/"python*._pth          # con él, Python no mira la carpeta de cada guion
for w in "$BAJA"/*.whl; do unzip -q "$w" -d "$A/python/Lib/site-packages"; done
rm -rf "$A/python/Lib/site-packages/numpy/"*/tests "$A/python/Lib/site-packages/numpy/tests"
# numpy.testing, que carga SciPy, usa este
for w in "$BAJA"/numpy-*.whl; do unzip -q -o "$w" "numpy/_core/tests/_natype.py" -d "$A/python/Lib/site-packages"; done
find "$A/python/Lib/site-packages/scipy" -type d -name tests -prune -exec rm -rf {} +
unzip -q -j "$BAJA/ffmpeg.zip" '*/bin/ffmpeg.exe' -d "$A/python"
unzip -q -j -o "$BAJA/ffmpeg.zip" '*/LICENSE' -d "$A/licencias" && mv "$A/licencias/LICENSE" "$A/licencias/ffmpeg.txt"
cp $LETRA "$A/"
mkdir -p "$A/letra"          # con las que se dibujan los letreros de los otros idiomas
cp /usr/share/fonts/truetype/dejavu/DejaVuSans.ttf /usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf /usr/share/fonts/truetype/dejavu/DejaVuSansCondensed.ttf /usr/share/fonts/truetype/dejavu/DejaVuSansCondensed-BoldOblique.ttf "$A/letra/"
cp Conversor/README.txt "$OBRA/paquete/"
cp Conversor/convertir.py Conversor/ligeros.py Conversor/reducir_blender.py Conversor/hacer_iso.py Conversor/presentacion.py Conversor/atrac3.py "$A/Conversor/"
cp -r Conversor/idiomas "$A/Conversor/"
cp -r Online "$A/"
cp comprobar_juego.py juego_completo.txt "$A/"
rsync -a --exclude 'test_*' --exclude __pycache__ RemakePSPAlpha/Scripts/extraccion RemakePSPAlpha/Scripts/*.py "$A/RemakePSPAlpha/Scripts/"
# las sombras y los mapas ligeros (ligeros.py)
rsync -a --exclude __pycache__ RemakePSPAlpha/Scripts/sombras RemakePSPAlpha/Scripts/mapas_ligeros "$A/RemakePSPAlpha/Scripts/"
mkdir -p "$A/RemakePSPAlpha/Scripts/efectos_rendimiento"
cp RemakePSPAlpha/Scripts/efectos_rendimiento/ciudad_blender.py RemakePSPAlpha/Scripts/efectos_rendimiento/ciudad_lejos.py "$A/RemakePSPAlpha/Scripts/efectos_rendimiento/"
BLENDER_DIR="${BLENDER_DIR:-/mnt/c/Program Files/Blender Foundation/Blender 5.0}"
[ -e "$BLENDER_DIR/blender.exe" ] || falta "no está Blender: di dónde con BLENDER_DIR=<carpeta>"
if [ ! -e "$BAJA/blender/LEEME.txt" ]; then        # el guion prueba los dos Blender: su carpeta temporal tiene que estar donde Windows la vea
    rm -rf "$BAJA/blender"
    TMPDIR="${TEMP_WINDOWS:-$OBRA}" python3 -B Conversor/reducir_blender.py "$BLENDER_DIR" "$BAJA/blender"
fi
cp -r "$BAJA/blender" "$A/blender"
if [ -n "${COMPROBAR:-}" ]; then cp "$COMPROBAR" "$A/blender/comprobar.exe"; else
    "$HOME/.cargo/bin/rustc" --edition 2024 -O --target x86_64-pc-windows-gnu --remap-path-prefix="$HOME=/root" -o "$A/blender/comprobar.exe" RemakePSPAlpha/Scripts/sombras/comprobar.rs
fi
# los guiones que hornean los edificios de Kami's Lookout (hornear_templo.py)
mkdir -p "$A/RemakePSPAlpha/Scripts/laboratorio_ps2"
rsync -a --exclude __pycache__ RemakePSPAlpha/Scripts/laboratorio_ps2/impostor_templo "$A/RemakePSPAlpha/Scripts/laboratorio_ps2/"
rsync -a --exclude __pycache__ MenuPSP/Scripts MenuPSP/Idiomas "$A/MenuPSP/"
for n in rapido suavizar_vag; do
    x86_64-w64-mingw32-gcc -O2 -ffp-contract=off -shared -static -Wl,--export-all-symbols -o "$A/RemakePSPAlpha/Scripts/extraccion/$n.dll" RemakePSPAlpha/Scripts/extraccion/$n.c -lm
done
python3 -B MenuPSP/Scripts/etiquetas_conversor.py "$A/etiquetas.bin" MenuPSP/Logic/conversor/titulo.png --solo-titulo
cp "$OBRA/conversor.exe" "$OBRA/paquete/Dragon Ball Z - Budokai Tenkaichi 3 Definitive Converter.exe"
python3 -B - "$EB" "$CO" MenuPSP/BT3Assets/combate/carga.bin "$A/Conversor/programas" <<'P'
import os, shutil, struct, sys
sys.path.insert(0, "Conversor")
from convertir import MARCA_CARGA
eb, co, carga, sal = sys.argv[1:]
b, im = open(co, "rb").read(), open(carga, "rb").read()
hueco = (MARCA_CARGA + struct.pack("<I", len(im))).ljust(len(im), b"\0")
if b.count(im) == 1:
    b = b.replace(im, hueco)
elif b.count(MARCA_CARGA) != 1:
    sys.exit("COMBATE.PBP no lleva dentro MenuPSP/BT3Assets/combate/carga.bin: vuelve a compilarlo (generar_todo.sh union)")
open(os.path.join(sal, "COMBATE.PBP"), "wb").write(b)
shutil.copyfile(eb, os.path.join(sal, "EBOOT.PBP"))
print("programas: COMBATE.PBP sin las imágenes de carga (%d bytes de hueco)" % len(im))
P
mkdir -p "$SAL"
rsync -rt --delete --exclude '/Finished game' "$OBRA/paquete/" "$SAL/"
du -sh "$SAL"
echo "Listo: $SAL/Dragon Ball Z - Budokai Tenkaichi 3 Definitive Converter.exe"
