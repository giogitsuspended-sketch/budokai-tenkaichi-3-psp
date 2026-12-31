#include <stdio.h>
#include <string.h>

#include "guardado.h"
#include "respaldo.h"

s32 Partida_Valida(const void *datos, s32 tam)
{
    const u8 *p = datos;
    u32 suma = 0, guardada[2];
    s32 i;

    if (tam != PARTIDA_TAM)
        return 0;
    memcpy(guardada, p, sizeof guardada);
    for (i = 8; i < tam; i += 2)
        suma += p[i] + (p[i + 1] << 8);     /* 0x1FFC sumandos de 16 bits: no se desborda */
    suma &= 0xFFFF;
    return guardada[0] == suma >> 8 && guardada[1] == (suma & 0xFF);
}

static s32 nombre_tmp(char *tmp, size_t cabe, const char *ruta)
{
    return (size_t)snprintf(tmp, cabe, "%s.tmp", ruta) < cabe;
}

s32 Respaldo_Escribir(const char *ruta, const void *datos, s32 tam)
{
    char tmp[256];
    FILE *f;
    s32 bien;

    if (!nombre_tmp(tmp, sizeof tmp, ruta) || (f = fopen(tmp, "wb")) == NULL)
        return 0;
    setvbuf(f, NULL, _IONBF, 0);
    bien = fwrite(datos, 1, tam, f) == (size_t)tam;
    if (fclose(f) != 0 || !bien) {
        remove(tmp);
        return 0;
    }
    remove(ruta);       /* en la consola, cambiar el nombre a uno que existe falla */
    return rename(tmp, ruta) == 0;
}

static s32 leer(const char *ruta, void *datos, s32 tam)
{
    static u8 b[PARTIDA_TAM + 1] __attribute__((aligned(64)));     /* uno más, para notar si el archivo es más largo */
    FILE *f;
    size_t n;

    if (tam != PARTIDA_TAM || (f = fopen(ruta, "rb")) == NULL)
        return 0;
    setvbuf(f, NULL, _IONBF, 0);
    n = fread(b, 1, sizeof b, f);
    fclose(f);
    if (n != PARTIDA_TAM || !Partida_Valida(b, n))
        return 0;
    memcpy(datos, b, n);
    return 1;
}

s32 Respaldo_Leer(const char *ruta, void *datos, s32 tam)
{
    char tmp[256];

    /* si hay una .tmp entera, es más nueva: el corte llegó antes de cambiarle el nombre */
    if (nombre_tmp(tmp, sizeof tmp, ruta) && leer(tmp, datos, tam))
        return 1;
    return leer(ruta, datos, tam);
}
