# n58.sh SALIDA t..: nota del combate de una carpeta /tmp/so/SALIDA
O=/tmp/so/$1; shift; P=$(mktemp -d /tmp/up.XXXX); for t in "$@"; do mkdir $P/$t; for d in $O/sonido_$t/*/; do ln -s $d $P/$t/; done; done; PS2_TRAZAS=/tmp/lab/ps2 python3 /tmp/w60/Scripts/laboratorio_ps2/nota.py $P | cut -c1-400
