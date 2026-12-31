# s1.sh SALIDA EBOOT NC set guion... : guiones sueltos
O=/tmp/so/$1; mkdir -p $O; cp $2 $O/EBOOT.PBP; N=$3; t=$4; shift 4; cd /tmp/lab
NC=$N MADRE=/tmp/pp60 PORT_EBOOT=$O/EBOOT.PBP LAB_SALIDA=$O python3 comparar58.py $t.py sonps2/sonido_$t "$@" > $O/$t.largo 2>&1
