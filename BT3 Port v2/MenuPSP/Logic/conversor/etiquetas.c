/* Los textos de las opciones, ya dibujados (Scripts/etiquetas_conversor.py). «BT3E», cuántos, y por cada uno: opción, encendida, ancho y alto (u16) y sus RGBA. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "escena.h"
#include "etiquetas.h"

#define MAXIMO 32
static struct {
    s32 opcion, encendida;
    Imagen im;
} sEt[MAXIMO];
static s32 sN;

s32 Etiquetas_Abrir(FILE *f)
{
    char marca[4];
    u32 n, i;
    u16 c[4];

    if (f == NULL || fread(marca, 1, 4, f) != 4 || memcmp(marca, "BT3E", 4) != 0 || fread(&n, 4, 1, f) != 1 || n > MAXIMO)
        return 0;
    for (i = 0; i < n; i++) {
        u32 *px;

        if (fread(c, 2, 4, f) != 4 || (px = malloc(c[2] * c[3] * 4)) == NULL || fread(px, 4, c[2] * c[3], f) != (size_t)c[2] * c[3])
            return 0;
        sEt[i].opcion = c[0];
        sEt[i].encendida = c[1];
        sEt[i].im = (Imagen){ c[2], c[3], px, 1 + i };
    }
    sN = n;
    return 1;
}

const Imagen *Etiquetas_Buscar(s32 opcion, s32 encendida)
{
    s32 i;

    for (i = 0; i < sN; i++)
        if (sEt[i].opcion == opcion && sEt[i].encendida == encendida)
            return &sEt[i].im;
    return NULL;
}
