#!/bin/sh
# Compila el menú. Uso (en WSL): sh Logic/construir.sh menu|pc|salto|menu-prueba|guardado-prueba|comparar
#   menu:  el menú, en BT3Assets/psp/EBOOT.PBP, junto a los datos exportados (assets/menu/)
#   pc:    pruebas en C de 32 bits, en Logic/salida/pc/ (necesitan los datos exportados)
#   salto: los dos EBOOT de la fase 0, en Logic/salida/salto/<carpeta>/EBOOT.PBP
#   menu-prueba: prueba del dibujo con el GE, sin datos del juego, en Logic/salida/menu-prueba/EBOOT.PBP
#   guardado-prueba: prueba de la partida guardada; necesita el icono exportado. En Logic/salida/guardado-prueba/
#   comparar: el título y el menú dibujados con y sin las técnicas de dib_ge.h, para PPSSPP, en Logic/salida/comparar/EBOOT.PBP
set -eu
cd "$(dirname "$0")/.."

# esperar <procesos...>: falla si falla alguno
esperar() {
    fallos=0
    for pid in "$@"; do
        wait "$pid" || fallos=1
    done
    return $fallos
}

pc() {
    salida=Logic/salida/pc
    mkdir -p "$salida/obj"
    rm -f "$salida/libmenu.a" "$salida/obj/"*.o
    # SSE: con la coma flotante del x87 los cálculos intermedios llevan más precisión que en la PSP
    san="-m32 -msse2 -mfpmath=sse -g -O1 -fsanitize=address,undefined -fno-sanitize-recover=all"
    # port_compat.h da los tipos del juego a todo, también al código nuevo
    cab="-DPORT=1 -DMENU_PSP=1 -iquote Logic/juego/include -iquote Logic/psp -include port_compat.h"
    nuevo="-std=gnu99 -Wall -Wextra"
    # el código del juego, como en el port original (port/psp/build.py): gnu89 y sin avisos
    juego="-std=gnu89 -w -fcommon -fno-strict-aliasing -ffp-contract=off -fsigned-char -fsigned-bitfields -fno-short-enums -fno-builtin"
    # biblioteca: cada prueba enlaza solo lo que usa
    # globales.c está en juego/ pero es código nuevo: no entra aquí
    pids=
    for fuente in Logic/juego/src/*/*.c; do
        gcc $san $juego $cab -c "$fuente" -o "$salida/obj/$(echo "$fuente" | tr / _).o" &
        pids="$pids $!"
    done
    for fuente in Logic/juego/src/globales.c Logic/psp/ajustes.c Logic/psp/anclajes.c Logic/psp/archivos.c Logic/psp/bordes.c Logic/psp/combate.c Logic/psp/consola.c Logic/psp/faltantes.c Logic/psp/idioma.c \
        Logic/psp/mando.c Logic/psp/medidas.c Logic/psp/memoria.c Logic/psp/memoria64.c Logic/psp/autoguardado.c Logic/psp/mods.c Logic/psp/menu_mods.c Logic/psp/paquete.c Logic/psp/rutas.c Logic/psp/recoloca.c Logic/psp/repeticiones.c Logic/psp/sala.c Logic/psp/linea.c Logic/psp/respaldo.c Logic/psp/retorno.c Logic/psp/simulado.c Logic/psp/sonido.c Logic/psp/tarjeta.c Logic/psp/trozos.c Logic/psp/versus.c \
        Logic/pc/dib_anota.c Logic/pc/escena_pc.c Logic/pc/fondo_pc.c Logic/pc/guardado_pc.c Logic/pc/pintor.c Logic/pc/programa_pc.c Logic/pc/red_pc.c Logic/pc/sonido_pc.c Logic/pc/teclado_pc.c Logic/pc/video_pc.c; do
        gcc $san $nuevo $cab -c "$fuente" -o "$salida/obj/$(echo "$fuente" | tr / _).o" &
        pids="$pids $!"
    done
    esperar $pids || return 1
    ar rcs "$salida/libmenu.a" "$salida/obj/"*.o
    pids=
    # cada prueba es un programa independiente: se compilan a la vez
    for prueba in Logic/pc/pruebas/prueba_*.c; do
        nombre=$(basename "$prueba" .c)
        rm -f "$salida/$nombre"
        gcc $san $nuevo $cab -o "$salida/$nombre" "$prueba" Logic/comun/*.c "$salida/libmenu.a" -lm &
        pids="$pids $!"
    done
    esperar $pids
}

# eboot <carpeta de salida> <título> <fuentes y opciones de gcc...>
# (sceUtilityGetSystemParamInt la pide la biblioteca de C, que va la última: así entra con las demás de sceUtility. Si no, psp-fixup-imports
# avisa «stubs out of order» y la consola enlaza esa función en el sitio de la primera de la biblioteca siguiente. Con el pspdev de diciembre de 2026 pasa también con tres de sceNetInet)
eboot() {
    destino=$1
    titulo=$2
    shift 2
    mkdir -p "$destino"
    rm -f "$destino/EBOOT.PBP"
    psp-gcc -std=gnu99 -Os -G0 -Wall -Wextra -D_PSP_FW_VERSION=600 \
        -I"$PSPDEV/psp/include" -I"$PSPSDK/include" -L"$PSPDEV/psp/lib" -L"$PSPSDK/lib" \
        -specs="$PSPSDK/lib/prxspecs" -Wl,-q,-T"$PSPSDK/lib/linkfile.prx" -Wl,-zmax-page-size=128 \
        "$@" "$PSPSDK/lib/prxexports.o" -o "$destino/programa.elf" -Wl,-u,sceUtilityGetSystemParamInt,-u,sceNetInetRecv,-u,sceNetInetSend,-u,sceNetInetGetErrno \
        -lpspsystemctrl_user -lpspkubridge -lpspgu -lpspaudio -lpsppower -lpsprtc -lpspdebug -lpspdisplay -lpspge -lpspctrl -lpsputility -lpspjpeg -lpspnet_adhocctl -lpspnet_adhoc -lpspnet_inet -lpspnet_resolver -lpspnet -lpspwlan -lpspsdk
    psp-fixup-imports "$destino/programa.elf"
    psp-prxgen "$destino/programa.elf" "$destino/programa.prx"
    # sin MEMSIZE=1: el menú cabe en los 24 MB de siempre (en la PSP real quedaban los mismos 23 libres con él, DECISIONES_FASES_0_Y_1), y
    # con toda la memoria abierta el firmware no garantiza que la consola se duerma y despierte bien
    mksfoex "$titulo" "$destino/PARAM.SFO"
    pack-pbp "$destino/EBOOT.PBP" "$destino/PARAM.SFO" NULL NULL NULL NULL NULL "$destino/programa.prx" NULL >/dev/null
}

salto() {
    . /etc/profile.d/pspdev.sh
    PSPSDK=$(psp-config --pspsdk-path)
    salida=Logic/salida/salto
    comunes="Logic/salto/salto.c Logic/comun/traspaso.c"
    eboot "$salida/BT3MENU" "BT3 menu (prueba de salto)" Logic/salto/menu_min.c $comunes &
    menu=$!
    eboot "$salida/BT3COMBATE" "BT3 combate (no abrir)" Logic/salto/combate_min.c $comunes &
    combate=$!
    wait "$menu"
    wait "$combate"
}

menu_prueba() {
    . /etc/profile.d/pspdev.sh
    PSPSDK=$(psp-config --pspsdk-path)
    eboot Logic/salida/menu-prueba "BT3 menu (prueba de dibujo)" -DPORT=1 -DMENU_PSP=1 -iquote Logic/juego/include \
        -iquote Logic/psp -include port_compat.h -Wl,--wrap=sceGuSendList Logic/psp/pruebas/menu_prueba.c \
        Logic/psp/dib_ge.c Logic/psp/filtro.c Logic/psp/depura.c Logic/psp/recoloca.c Logic/psp/trozos.c
}

guardado_prueba() {
    . /etc/profile.d/pspdev.sh
    PSPSDK=$(psp-config --pspsdk-path)
    eboot Logic/salida/guardado-prueba "BT3 menu (prueba de guardado)" -DPORT=1 -DMENU_PSP=1 -iquote Logic/juego/include \
        -iquote Logic/psp -include port_compat.h Logic/psp/pruebas/guardado_prueba.c Logic/psp/guardado_psp.c \
        Logic/psp/respaldo.c Logic/psp/dib_ge.c Logic/psp/filtro.c Logic/psp/depura.c Logic/psp/recoloca.c Logic/psp/trozos.c
    cp BT3Assets/psp/assets/menu/icono_partida.png Logic/salida/guardado-prueba/
}

# compilar_juego <carpeta> <fuentes nuevas...>: la lógica del juego y lo de alrededor, en <carpeta>/obj
compilar_juego() {
    salida=$1
    shift
    mkdir -p "$salida/obj"
    rm -f "$salida/obj/"*.o
    comunes="-O2 -G0 -D_PSP_FW_VERSION=600 -DPORT=1 -DMENU_PSP=1 -iquote Logic/juego/include -iquote Logic/psp -include port_compat.h"
    # el código del juego, con las opciones del port original (port/psp/build.py). Sin comprobar las divisiones enteras entre
    # cero: la PS2 tampoco se paraba
    juego="-std=gnu89 -w -fcommon -fno-strict-aliasing -ffp-contract=off -fsigned-char -fsigned-bitfields -fno-short-enums \
        -fno-builtin -mno-check-zero-division -Wno-error=incompatible-pointer-types -Wno-error=int-conversion \
        -Wno-error=implicit-function-declaration -Wno-error=implicit-int -Wno-error=return-mismatch"
    pids=
    for fuente in Logic/juego/src/*/*.c; do
        psp-gcc $juego $comunes -c "$fuente" -o "$salida/obj/$(echo "$fuente" | tr / _).o" &
        pids="$pids $!"
    done
    for fuente in Logic/juego/src/globales.c Logic/comun/traspaso.c "$@"; do
        psp-gcc -std=gnu99 -Wall -Wextra $comunes -I"$PSPSDK/include" -c "$fuente" \
            -o "$salida/obj/$(echo "$fuente" | tr / _).o" &
        pids="$pids $!"
    done
    esperar $pids
}

comparar() {
    . /etc/profile.d/pspdev.sh
    PSPSDK=$(psp-config --pspsdk-path)
    ge=
    for f in Textura Plano Letra TextoEmpezar TextoAcabar Recorte Velo EmpezarCuadro TerminarCuadro Esperar; do
        ge="$ge -DDib_$f=Ge_$f"
    done
    compilar_juego Logic/salida/comparar Logic/psp/ajustes.c Logic/psp/idioma.c Logic/psp/mods.c Logic/psp/menu_mods.c Logic/psp/paquete.c Logic/psp/rutas.c Logic/psp/anclajes.c Logic/psp/archivos.c Logic/psp/bordes.c Logic/psp/consola.c Logic/psp/faltantes.c Logic/psp/memoria.c Logic/psp/memoria64.c Logic/psp/autoguardado.c \
        Logic/psp/recoloca.c Logic/psp/respaldo.c Logic/psp/sonido.c Logic/psp/tarjeta.c Logic/psp/trozos.c Logic/psp/versus.c Logic/psp/repeticiones.c Logic/psp/sala.c Logic/psp/linea.c Logic/psp/retorno.c Logic/pc/dib_anota.c Logic/pc/escena_pc.c \
        Logic/pc/guardado_pc.c Logic/pc/red_pc.c Logic/pc/teclado_pc.c Logic/pc/video_pc.c Logic/psp/fondo_psp.c Logic/psp/simulado.c \
        Logic/psp/pruebas/comparar.c || return 1
    psp-gcc -std=gnu99 -Wall -Wextra $comunes $ge -I"$PSPSDK/include" -c Logic/psp/dib_ge.c Logic/psp/filtro.c Logic/psp/depura.c -o "$salida/obj/ge.o" || return 1
    eboot "$salida" "BT3 comparar" "$salida/obj/"*.o
}

# el menú pulsando botones al azar, para medir en PPSSPP; usa los datos de BT3Assets/psp por un enlace
azar() {
    . /etc/profile.d/pspdev.sh
    PSPSDK=$(psp-config --pspsdk-path)
    compilar_juego Logic/salida/azar Logic/psp/*.c || return 1
    for f in sistema azar video_psp; do
        psp-gcc -std=gnu99 -Wall -Wextra $comunes -DMENU_AZAR -I"$PSPSDK/include" -c Logic/psp/$f.c \
            -o "$salida/obj/Logic_psp_$f.c.o" || return 1
    done
    eboot "$salida" "BT3 Menu (azar)" "$salida/obj/"*.o Logic/psp/red_aemu.S
}

menu() {
    . /etc/profile.d/pspdev.sh
    PSPSDK=$(psp-config --pspsdk-path)
    mkdir -p BT3Assets/psp
    rm -f BT3Assets/psp/EBOOT.PBP
    compilar_juego Logic/salida/menu Logic/psp/*.c || return 1
    eboot "$salida" "Dragon Ball Z: Budokai Tenkaichi 3 Definitive" "$salida/obj/"*.o Logic/psp/red_aemu.S
    cp "$salida/EBOOT.PBP" BT3Assets/psp/EBOOT.PBP
    psp-size "$salida/programa.elf"
}

case "${1:-}" in
    menu) menu ;;
    azar) azar ;;
    pc) pc ;;
    salto) salto ;;
    menu-prueba) menu_prueba ;;
    guardado-prueba) guardado_prueba ;;
    comparar) comparar ;;
    *)
        echo "Modo desconocido: '${1:-}'. Uso: sh Logic/construir.sh menu|pc|salto|menu-prueba|guardado-prueba|comparar" >&2
        exit 2
        ;;
esac
