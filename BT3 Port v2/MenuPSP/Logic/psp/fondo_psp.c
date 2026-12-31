/* El hilo que lee en segundo plano los retratos y los escenarios. Detrás del juego, como el lector del sonido: mover el cursor no
 * espera a la tarjeta. */
#include "fondo.h"

#define PSP_LEGACY_TYPES_DEFINED        /* los tipos u8, s32... son los del juego (port_compat.h) */
#include <pspiofilemgr.h>
#include <pspkernel.h>
#include <pspsdk.h>
#include <string.h>

#define PRIORIDAD 0x29
#define TROZO 0x8000            /* entre uno y otro, el lector del sonido puede pedir lo suyo */
#define REINTENTOS 40           /* cada 100 ms: los cuatro segundos de archivos.c */

static char sRuta[300];
static u8 *sBuf;
static u32 sCabe;
static Trozo sTrozo;
static volatile s32 sEstado = FONDO_FALLO;
static SceUID sSemaforo = -1;

static s32 leer(void)
{
    SceUID f = sceIoOpen(sRuta, PSP_O_RDONLY, 0);
    s32 n = 0, r;
    u32 total = sTrozo.tam != 0 && sTrozo.tam < sCabe ? sTrozo.tam : sCabe;

    if (f < 0)
        return FONDO_FALLO;
    if (sTrozo.desde != 0 && sceIoLseek32(f, sTrozo.desde, PSP_SEEK_SET) != (int)sTrozo.desde) {
        sceIoClose(f);
        return FONDO_FALLO;
    }
    while ((u32)n < total) {
        r = sceIoRead(f, sBuf + n, total - n < TROZO ? total - n : TROZO);
        if (r < 0) {
            sceIoClose(f);
            return FONDO_FALLO;
        }
        if (r == 0)
            break;
        n += r;
    }
    sceIoClose(f);
    return n > 0 ? n : FONDO_FALLO;
}

static int hilo_fondo(SceSize args, void *argp)
{
    s32 i, n;

    (void)args;
    (void)argp;
    pspSdkDisableFPUExceptions();
    for (;;) {
        sceKernelWaitSema(sSemaforo, 1, NULL);
        n = leer();
        for (i = 0; n < 0 && i < REINTENTOS; i++) {
            sceKernelDelayThread(100000);
            n = leer();
        }
        sEstado = n;
    }
    return 0;
}

void Fondo_Pedir(const char *ruta, Trozo t, void *buf, u32 cabe)
{
    SceUID hilo;

    if (sSemaforo < 0) {
        sSemaforo = sceKernelCreateSema("fondo", 0, 0, 1, NULL);
        hilo = sceKernelCreateThread("fondo", hilo_fondo, PRIORIDAD, 0x2000, PSP_THREAD_ATTR_USER, NULL);
        if (sSemaforo < 0 || hilo < 0 || sceKernelStartThread(hilo, 0, NULL) < 0) {
            sEstado = FONDO_FALLO;
            return;
        }
    }
    strncpy(sRuta, ruta, sizeof sRuta - 1);
    sTrozo = t;
    sBuf = buf;
    sCabe = cabe;
    sEstado = FONDO_LEYENDO;
    sceKernelSignalSema(sSemaforo, 1);
}

s32 Fondo_Estado(void)
{
    return sEstado;
}
