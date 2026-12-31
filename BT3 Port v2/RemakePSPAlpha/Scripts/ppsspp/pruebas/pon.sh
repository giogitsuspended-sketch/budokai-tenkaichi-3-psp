# pon.sh N: instala combate_tN y menu_tN (si estan) y rehace los estados titulo, principal, ultimate, disc
cd $HOME; P=mnt/ppsspp_lab/claude_pruebas
[ -f $P/combate_t$1.pbp.gz ] && gunzip -c $P/combate_t$1.pbp.gz > menu/COMBATE.PBP
[ -f $P/menu_t$1.pbp.gz ] && gunzip -c $P/menu_t$1.pbp.gz > menu/EBOOT.PBP
python3 nav.py - z.png .nada:600 .start:200 .start:200 .start:200 .x:200 .x:200 .x:200 .x:200 .start:200 .start:300 =titulo .nada:200 .start:80 .x:300 =principal nada:10 | tail -1
