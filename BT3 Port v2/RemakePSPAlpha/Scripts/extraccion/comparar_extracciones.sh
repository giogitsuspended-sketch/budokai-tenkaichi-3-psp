#!/bin/sh
# Compara byte a byte dos extracciones del mismo personaje (replicabilidad).
#   sh comparar_extracciones.sh <carpeta A> <carpeta B> <nombre>
A="$1"; B="$2"; N="$3"; bad=0
for f in modelos/$N/$N.obj modelos/$N/$N.mtl modelos/$N/${N}_pesos.json modelos/$N/${N}_esqueleto.json \
         modelos/$N/${N}_crudo.json datos_combate/${N}_datos_combate.json animaciones/$N/lista_animaciones_$N.csv; do
  if cmp -s "$A/$f" "$B/$f"; then echo "IGUAL     $f"; else echo "DISTINTO  $f"; bad=1; fi
done
for dir in modelos/$N/texturas animaciones/$N/movimientos; do
  n=$(ls "$A/$dir" | wc -l)
  if diff -rq "$A/$dir" "$B/$dir" >/dev/null; then echo "IGUAL     $dir ($n ficheros)"; else echo "DISTINTO  $dir"; bad=1; fi
done
exit $bad
