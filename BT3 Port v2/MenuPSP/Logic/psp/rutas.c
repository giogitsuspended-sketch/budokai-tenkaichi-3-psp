#include "rutas.h"

#include <stdio.h>
#include <string.h>

void Rutas_Menu(char *carpeta, u32 tam, const char *nombre)
{
    size_t n = strlen(nombre);
    const char *punto = strrchr(nombre, '.');
    size_t i;

    if (punto != NULL && strcmp(punto, ".vid") == 0) {
        snprintf(carpeta, tam, "movies/");
        return;
    }
    if (punto != NULL && strcmp(punto, ".adx") == 0) {
        snprintf(carpeta, tam, "music/");
        return;
    }
    if (strcmp(nombre, "voces.bin") == 0) {
        snprintf(carpeta, tam, "sound/menu/");
        return;
    }
    /* aXXXX...: por las tres primeras letras, para que ninguna carpeta tenga muchos (la tarjeta la recorre entera) */
    for (i = 1; i < 5 && i < n && ((nombre[i] >= '0' && nombre[i] <= '9') || (nombre[i] >= 'a' && nombre[i] <= 'f')); i++)
        ;
    if (nombre[0] == 'a' && i == 5)
        snprintf(carpeta, tam, "menu/%.3s/", nombre);
    else
        snprintf(carpeta, tam, "menu/");
}

void Rutas_De(char *ruta, u32 tam, const char *raiz, const char *nombre)
{
    char carpeta[32] = "";
    size_t n = strlen(raiz);

    if (n >= 4 && strcmp(raiz + n - 4, "data") == 0)
        Rutas_Menu(carpeta, sizeof carpeta, nombre);
    snprintf(ruta, tam, "%s/%s%s", raiz, carpeta, nombre);
}

s32 Rutas_EnDisco(const char *ruta)
{
    return strncmp(ruta, "disc0:", 6) == 0;
}

const char *Rutas_Escribible(const char *base)
{
    return Rutas_EnDisco(base) ? RUTAS_TARJETA : base;
}

s32 Rutas_Raiz(char *raiz, u32 tam, const char *base)
{
    FILE *f;

    snprintf(raiz, tam, "%sdata/common/roster.bin", base);
    f = fopen(raiz, "rb");
    if (f == NULL) {
        snprintf(raiz, tam, "%sdata/menu/icono_partida.png", base);
        f = fopen(raiz, "rb");
    }
    if (f != NULL) {
        fclose(f);
        snprintf(raiz, tam, "%sdata", base);
        return 1;
    }
    snprintf(raiz, tam, "%sassets/menu", base);
    return 0;
}
