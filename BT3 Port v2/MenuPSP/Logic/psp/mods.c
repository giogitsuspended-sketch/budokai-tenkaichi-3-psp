#include "mods.h"

#include <dirent.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>

#define MAX_MODS 8
#define MAX_ARCHIVOS 1024
#define HONDO 3

static char sBase[200];
static char sNombres[MAX_MODS][40];
static s32 sN;
static struct { u32 suma; u8 mod; } sArchivos[MAX_ARCHIVOS];
static s32 sCuantos;
static s32 sUsar = 1;

/* FNV-1a, sin distinguir mayúsculas, como la tarjeta */
static u32 suma(const char *s)
{
    u32 h = 0x811C9DC5u;

    for (; *s; s++)
        h = (h ^ (u8)(*s >= 'A' && *s <= 'Z' ? *s + 32 : *s)) * 0x01000193u;
    return h;
}

static int en(const char *dentro, const char *carpeta)
{
    return strncasecmp(dentro, carpeta, strlen(carpeta)) == 0;
}

/* Un archivo vale como estaba en assets (menu/a0004.bin) o en su carpeta de data (menu/a00/a0004.bin, movies/intro.vid...). Los del
 * menú llevan delante menu/. Lo mismo que `clave` de Logic/src/datos/mods.rs. */
static u32 clave(const char *dentro, const char *nombre)
{
    static const char *const CARPETAS[] = { "characters/", "shaders/", "stages/", "objects/", "music/", "voices/", "sound/", "hud/",
                                            "effects/", "common/" };
    char todo[100];
    u32 i;

    if (en(dentro, "menu/") || en(dentro, "movies/") || en(dentro, "sound/menu/") || (en(dentro, "music/") && (nombre[0] | 32) == 'a')) {
        snprintf(todo, sizeof todo, "menu/%s", nombre);
        return suma(todo);
    }
    for (i = 0; i < sizeof CARPETAS / sizeof CARPETAS[0]; i++)
        if (en(dentro, CARPETAS[i]))
            return suma(nombre);
    snprintf(todo, sizeof todo, "%s%s", dentro, nombre);
    return suma(todo);
}

static void mirar(s32 mod, const char *dentro, s32 hondo)
{
    char ruta[320], otra[100];
    struct dirent *e;
    DIR *d;

    snprintf(ruta, sizeof ruta, "%smods/%s/%s", sBase, sNombres[mod], dentro);
    if (ruta[strlen(ruta) - 1] == '/')
        ruta[strlen(ruta) - 1] = 0;
    d = opendir(ruta);
    if (d == NULL)
        return;
    while ((e = readdir(d)) != NULL) {
        DIR *hijo;

        if (e->d_name[0] == '.' || snprintf(otra, sizeof otra, "%s%s", dentro, e->d_name) >= (int)sizeof otra - 1)
            continue;
        if (strchr(e->d_name, '.') == NULL && snprintf(ruta, sizeof ruta, "%smods/%s/%s", sBase, sNombres[mod], otra) < (int)sizeof ruta
            && (hijo = opendir(ruta)) != NULL) {
            closedir(hijo);
            strcat(otra, "/");
            if (hondo > 1)
                mirar(mod, otra, hondo - 1);
        } else if (sCuantos < MAX_ARCHIVOS) {
            sArchivos[sCuantos].suma = clave(dentro, e->d_name);
            sArchivos[sCuantos++].mod = mod;
        }
    }
    closedir(d);
}

static int comparar(const void *a, const void *b)
{
    return strcmp(a, b);
}

void Mods_Iniciar(const char *base)
{
    char ruta[256];
    struct dirent *e;
    DIR *d;
    s32 i;

    snprintf(sBase, sizeof sBase, "%s", base);
    sN = sCuantos = 0;
    snprintf(ruta, sizeof ruta, "%smods", base);
    d = opendir(ruta);
    if (d == NULL)
        return;
    while ((e = readdir(d)) != NULL && sN < MAX_MODS)
        if (e->d_name[0] != '.' && e->d_name[0] != '_' && strlen(e->d_name) < sizeof sNombres[0])
            strcpy(sNombres[sN++], e->d_name);
    closedir(d);
    qsort(sNombres, sN, sizeof sNombres[0], comparar);
    for (i = 0; i < sN; i++)
        mirar(i, "", HONDO);
}

void Mods_Usar(s32 si)
{
    sUsar = si;
}

s32 Mods_Cuantos(s32 *archivos)
{
    *archivos = sCuantos;
    return sN;
}

s32 Mods_Ruta(char *ruta, u32 tam, const char *nombre)
{
    char dentro[100];
    u32 h;
    s32 i;

    if (!sUsar || sCuantos == 0 || snprintf(dentro, sizeof dentro, "menu/%s", nombre) >= (int)sizeof dentro)
        return 0;
    h = suma(dentro);
    for (i = 0; i < sCuantos; i++)
        if (sArchivos[i].suma == h)
            return snprintf(ruta, tam, "%smods/%s/%s", sBase, sNombres[sArchivos[i].mod], dentro) < (int)tam;
    return 0;
}
