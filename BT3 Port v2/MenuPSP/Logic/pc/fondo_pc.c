#include <stdio.h>

#include "../psp/fondo.h"

static s32 sEstado = FONDO_FALLO, sPedidos;

void Fondo_Pedir(const char *ruta, Trozo t, void *buf, u32 cabe)
{
    FILE *f = fopen(ruta, "rb");
    size_t n;

    sPedidos = 3;               /* consultas que tarda, para que el juego pase por sus esperas */
    sEstado = FONDO_FALLO;
    if (f == NULL)
        return;
    fseek(f, t.desde, SEEK_SET);
    n = fread(buf, 1, t.tam != 0 && t.tam < cabe ? t.tam : cabe, f);
    if (n > 0 && (t.tam != 0 ? n == t.tam : fgetc(f) == EOF))
        sEstado = n;
    fclose(f);
}

s32 Fondo_Estado(void)
{
    return sPedidos > 0 && --sPedidos > 0 ? FONDO_LEYENDO : sEstado;
}
