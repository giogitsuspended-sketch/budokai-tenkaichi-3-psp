/* Abrir el combate. Es el salto de la fase 0 (Logic/salto/salto.c), que en la consola funcionó 40 veces de 40: con el SystemControl del
 * firmware y, si no puede, con la llamada normal, que es la que vale en PPSSPP. En una ISO, solo la normal: la otra es para la tarjeta. */
#define PSP_LEGACY_TYPES_DEFINED        /* los tipos u8, s32... son los del juego (port_compat.h) */
#include <pspkernel.h>
#include <psploadexec_kernel.h>
#include <systemctrl.h>

#include <stdio.h>
#include <string.h>

#include "combate.h"
#include "programa.h"
#include "rutas.h"

#define ESPERA_TRAS_ACEPTAR 3000000     /* µs que se dan al firmware si acepta el salto y aun así devuelve el control */

s32 Salto_Lanzar(const char *eboot, const char *base)
{
    static SceKernelLoadExecVSHParam vsh;
    static SceKernelLoadExecParam normal;
    static char argumentos[512];
    static char disco[256];
    s32 tam, r;

    /* en la ISO el combate va además sin su envoltorio de PBP, que el firmware solo abre desde la tarjeta */
    if (Rutas_EnDisco(eboot)) {
        char *punto;

        snprintf(disco, sizeof disco, "%s", eboot);
        punto = strrchr(disco, '.');
        if (punto != NULL)
            strcpy(punto, ".BIN");
        eboot = disco;
    }

    /* dos cadenas seguidas: argv[0], su ruta, y argv[1], la carpeta del menú */
    tam = snprintf(argumentos, 256, "%s", eboot) + 1;
    if (tam > 256)
        return -1;
    r = snprintf(argumentos + tam, sizeof argumentos - tam, "BT3T=%s", base) + 1;
    if (r > (s32)sizeof argumentos - tam)
        return -1;
    tam += r;

    memset(&vsh, 0, sizeof vsh);
    vsh.size = sizeof vsh;
    vsh.args = tam;
    vsh.argp = argumentos;
    vsh.key = "game";
    vsh.unk5 = 0x10000;
    /* se anota antes: si la pantalla se queda en negro, la última línea dice con qué método */
    Registro("salto a %s", eboot);
    if (!Rutas_EnDisco(eboot)) {
        r = sctrlKernelLoadExecVSHMs2(eboot, &vsh);
        if (r >= 0)
            sceKernelDelayThread(ESPERA_TRAS_ACEPTAR);
        Registro("el primer salto devolvio 0x%08X: con la llamada normal", (unsigned)r);
    }

    normal.size = sizeof normal;
    normal.args = tam;
    normal.argp = argumentos;
    normal.key = NULL;
    r = sceKernelLoadExec(eboot, &normal);
    if (r >= 0)
        sceKernelDelayThread(ESPERA_TRAS_ACEPTAR);
    Registro("el segundo salto devolvio 0x%08X", (unsigned)r);
    return r;
}
