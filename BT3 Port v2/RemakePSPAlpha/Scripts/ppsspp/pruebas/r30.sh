# r30.sh ESTADO : guarda en el hueco 1 lo grabado en ESTADO (menu de resultado) y lo ve a 30 FPS desde Data Center
cd $HOME; G=$HOME/menu; python3 repv.py $1 z.png .abajo:15 .abajo:15 .abajo:15 .abajo:15 .abajo:15 .x:40 .arriba:15 .x:30 .nada:900 .x:200 .izquierda:20 .x:300 .izquierda:20 .x:300 >/dev/null 2>&1
ls -la --time-sort $G/repeticiones 2>/dev/null | tail -1; : > $G/traspaso.bin; : > $G/registro.txt
P="pulsa abajo 6
espera 60"
{ echo "dibuja 0
carga $HOME/e/principal.ppst
espera 20"; for i in 1 2 3 4 5 6; do echo "$P"; done; echo "pulsa x 6
espera 200"; echo "$P"; echo "$P"; echo "pulsa x 6
espera 300
pulsa x 6
espera 120
pulsa izquierda 6
espera 20
pulsa x 6
hasta 20 traspaso.bin BT3T"; } > g_30.txt
cp g_30.txt g_30a.txt; echo "copia $G/traspaso.bin $HOME/e/tr3.bin" >> g_30a.txt; sh corre.sh BT3 $HOME/g_30a.txt 60 3 | tail -1
python3 - <<'X'
import os,struct,zlib
H=os.environ['HOME']; d=bytearray(open(H+'/e/tr3.bin','rb').read()); v=struct.unpack_from('<I',d,0x6BD4)[0]; print('ajustes %x, repeticion %x'%(v,struct.unpack_from('<I',d,0x6BD0)[0]))
struct.pack_into('<I',d,0x6BD4,v^0x200); struct.pack_into('<I',d,0xC,zlib.crc32(bytes(d[0x10:]))); open(H+'/e/tr4.bin','wb').write(d)
X
: > $G/traspaso.bin; : > $G/registro.txt; { cat g_30.txt; echo "copia $HOME/e/tr4.bin $G/traspaso.bin
hasta 200 registro.txt vista
dibuja 1
espera 3
dibuja 0"; } > g_30b.txt; sh corre.sh BT3 $HOME/g_30b.txt 120 3; grep -E "repet|rendim" $G/registro.txt
