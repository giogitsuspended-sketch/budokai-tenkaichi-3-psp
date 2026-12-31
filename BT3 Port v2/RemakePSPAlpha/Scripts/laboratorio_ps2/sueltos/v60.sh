# v58.sh SALIDA sets: enseña la comparacion
O=$1; shift; for t in "$@"; do echo "## $t"; python3 /tmp/w60/Scripts/laboratorio_ps2/sonidos.py /tmp/lab/sonps2/sonido_$t /tmp/so/$O/sonido_$t; done
