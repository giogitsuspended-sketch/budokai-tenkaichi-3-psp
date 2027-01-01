/* En ARK-5, MEMSIZE = 1 da unos 51 MB a la partición de usuario y a cambio la consola no se duerme mientras dure ese programa
 * (SystemControl/src/settings.c y Compat/PSP/src/high_mem.c); en una PSP-1000 no hace nada. Se cambian cuatro bytes del COMBATE.PBP en
 * vez de llevar dos programas iguales de 5 MB. */
#include "memoria64.h"

#include <stdio.h>
#include <string.h>

#ifdef __psp__
extern int kuKernelGetModel(void);      /* KUBridge; donde no está, devuelve un error */

s32 Memoria64_Hay(void)
{
    const int modelo = kuKernelGetModel();

    return modelo >= 1 && modelo < 100;
}
#else
s32 gPc1000;                            /* 1: las pruebas, como en una PSP-1000 */

s32 Memoria64_Hay(void)
{
    return !gPc1000;
}
#endif

static u32 n32(const u8 *p)
{
    return p[0] | p[1] << 8 | p[2] << 16 | (u32)p[3] << 24;
}

s32 Memoria64_Poner(const char *eboot, s32 si)
{
    u8 pbp[16], sfo[2048];
    const u8 quiero[4] = { si != 0, 0, 0, 0 };
    FILE *f = fopen(eboot, "r+b");
    s32 bien = 0;
    u32 n, i, claves, datos;

    if (f == NULL)
        return 0;
    if (fread(pbp, 1, sizeof pbp, f) == sizeof pbp && memcmp(pbp, "\0PBP", 4) == 0 && n32(pbp + 12) - n32(pbp + 8) <= sizeof sfo &&
        fseek(f, n32(pbp + 8), SEEK_SET) == 0) {
        n = fread(sfo, 1, n32(pbp + 12) - n32(pbp + 8), f);
        if (n >= 20 && memcmp(sfo, "\0PSF", 4) == 0) {
            claves = n32(sfo + 8);
            datos = n32(sfo + 12);
            for (i = 0; i < n32(sfo + 16) && 20 + i * 16 + 16 <= n; i++) {
                const u8 *e = sfo + 20 + i * 16;
                const u32 k = claves + (e[0] | e[1] << 8), d = datos + n32(e + 12);

                if (k + 8 > n || d + 4 > n || memcmp(sfo + k, "MEMSIZE", 8) != 0)
                    continue;
                /* solo si cambia: escribir en la tarjeta cada vez no hace falta */
                bien = memcmp(sfo + d, quiero, 4) == 0 ||
                       (fseek(f, n32(pbp + 8) + d, SEEK_SET) == 0 && fwrite(quiero, 1, 4, f) == 4 && fflush(f) == 0);
                break;
            }
        }
    }
    return fclose(f) == 0 && bien;
}
