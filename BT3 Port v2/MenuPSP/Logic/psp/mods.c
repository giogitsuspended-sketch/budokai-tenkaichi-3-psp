#include "mods.h"

#include <dirent.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>

#define MAX_MODS 8
#define MAX_ARCHIVOS 1024
#define HONDO 3
#define APAGADOS "mods_apagados.txt"
#define DEL_JUEGO "Rendimiento"         /* no es un mod del jugador: los efectos ligeros del port, y aquí no trae nada para el menú */

static char sBase[200];
static char sNombres[MAX_MODS][MODS_NOMBRE];
static s32 sN;
typedef struct { u32 suma; u8 mod; } Archivo;
static Archivo sArchivos[MAX_ARCHIVOS];
#define MAX_IDIOMA 512
static Archivo sDelIdioma[MAX_IDIOMA];
static char sIdioma[40];
static s32 sCuantosIdioma;
static s32 sCuantos;
static s32 sUsar = 1;
static s32 sDelJuego;                   /* está mods/Rendimiento: en el combate ocupa uno de los MAX_MODS */
static struct { char nombre[MODS_NOMBRE]; s32 puesto, archivos; } sLista[MODS_LISTA];
static s32 sEnLista;
static char sApagados[MODS_LISTA][MODS_NOMBRE];
static s32 sCuantosApagados;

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

/* En `raiz` (mods/<nombre>, o la del idioma), desde la del EBOOT. */
static void mirar(const char *raiz, s32 mod, const char *dentro, s32 hondo, Archivo *lista, s32 *cuantos, s32 max)
{
    char ruta[320], otra[100];
    struct dirent *e;
    DIR *d;

    snprintf(ruta, sizeof ruta, "%s%s/%s", sBase, raiz, dentro);
    if (ruta[strlen(ruta) - 1] == '/')
        ruta[strlen(ruta) - 1] = 0;
    d = opendir(ruta);
    if (d == NULL)
        return;
    while ((e = readdir(d)) != NULL) {
        DIR *hijo;

        if (e->d_name[0] == '.' || snprintf(otra, sizeof otra, "%s%s", dentro, e->d_name) >= (int)sizeof otra - 1)
            continue;
        if (strchr(e->d_name, '.') == NULL && snprintf(ruta, sizeof ruta, "%s%s/%s", sBase, raiz, otra) < (int)sizeof ruta
            && (hijo = opendir(ruta)) != NULL) {
            closedir(hijo);
            strcat(otra, "/");
            if (hondo > 1)
                mirar(raiz, mod, otra, hondo - 1, lista, cuantos, max);
        } else if (*cuantos < max) {
            if (lista != NULL) {        /* si no, solo se cuentan */
                lista[*cuantos].suma = clave(dentro, e->d_name);
                lista[*cuantos].mod = mod;
            }
            (*cuantos)++;
        }
    }
    closedir(d);
}

static int comparar(const void *a, const void *b)
{
    return strcmp(a, b);
}

static void leer_apagados(void)
{
    char ruta[256], linea[80];
    FILE *f;

    sCuantosApagados = 0;
    snprintf(ruta, sizeof ruta, "%s" APAGADOS, sBase);
    f = fopen(ruta, "r");
    if (f == NULL)
        return;
    while (sCuantosApagados < MODS_LISTA && fgets(linea, sizeof linea, f) != NULL) {
        linea[strcspn(linea, "\r\n")] = 0;
        if (linea[0] != 0 && strlen(linea) < MODS_NOMBRE)
            strcpy(sApagados[sCuantosApagados++], linea);
    }
    fclose(f);
}

static s32 apagado(const char *nombre)
{
    s32 i;

    for (i = 0; i < sCuantosApagados; i++)
        if (strcasecmp(sApagados[i], nombre) == 0)
            return 1;
    return 0;
}

static s32 es_carpeta(const char *nombre)
{
    char ruta[320];
    DIR *d;

    snprintf(ruta, sizeof ruta, "%smods/%s", sBase, nombre);
    d = opendir(ruta);
    if (d == NULL)
        return 0;
    closedir(d);
    return 1;
}

/* Vuelve a mirar mods/, con lo que diga mods_apagados.txt. */
static void mirar_mods(void)
{
    char ruta[256];
    struct dirent *e;
    DIR *d;
    s32 i;

    sN = sCuantos = sDelJuego = 0;
    leer_apagados();
    snprintf(ruta, sizeof ruta, "%smods", sBase);
    d = opendir(ruta);
    if (d == NULL)
        return;
    while ((e = readdir(d)) != NULL) {
        if (strcasecmp(e->d_name, DEL_JUEGO) == 0)
            sDelJuego = 1;
        else if (sN < MAX_MODS && e->d_name[0] != '.' && e->d_name[0] != '_' && strlen(e->d_name) < sizeof sNombres[0] && !apagado(e->d_name) && es_carpeta(e->d_name))
            strcpy(sNombres[sN++], e->d_name);
    }
    closedir(d);
    if (sN > Mods_Tope())
        sN = Mods_Tope();       /* en el combate, el del juego también cuenta */
    qsort(sNombres, sN, sizeof sNombres[0], comparar);
    for (i = 0; i < sN; i++) {
        snprintf(ruta, sizeof ruta, "mods/%s", sNombres[i]);
        mirar(ruta, i, "", HONDO, sArchivos, &sCuantos, MAX_ARCHIVOS);
    }
}

void Mods_Iniciar(const char *base)
{
    snprintf(sBase, sizeof sBase, "%s", base);
    mirar_mods();
}

/* ---- La lista ---- */

s32 Mods_Listar(void)
{
    char ruta[256];
    struct dirent *e;
    DIR *d;
    s32 i, j;

    mirar_mods();
    sEnLista = 0;
    snprintf(ruta, sizeof ruta, "%smods", sBase);
    d = opendir(ruta);
    if (d == NULL)
        return 0;
    while ((e = readdir(d)) != NULL && sEnLista < MODS_LISTA)
        if (e->d_name[0] != '.' && e->d_name[0] != '_' && strlen(e->d_name) < MODS_NOMBRE && strcasecmp(e->d_name, DEL_JUEGO) != 0 && es_carpeta(e->d_name))
            strcpy(sLista[sEnLista++].nombre, e->d_name);
    closedir(d);
    qsort(sLista, sEnLista, sizeof sLista[0], comparar);        /* el nombre es lo primero de cada uno */
    for (i = 0; i < sEnLista; i++) {
        sLista[i].archivos = -1;
        sLista[i].puesto = 0;
        for (j = 0; j < sN; j++)        /* si hay más de los que caben, los que sobran salen apagados: es lo que son */
            sLista[i].puesto |= strcmp(sNombres[j], sLista[i].nombre) == 0;
    }
    return sEnLista;
}

const char *Mods_Nombre(s32 i)
{
    return sLista[i].nombre;
}

s32 Mods_Puesto(s32 i)
{
    return sLista[i].puesto;
}

s32 Mods_Archivos(s32 i)
{
    if (sLista[i].archivos < 0) {
        char raiz[MODS_NOMBRE + 8];

        sLista[i].archivos = 0;
        snprintf(raiz, sizeof raiz, "mods/%s", sLista[i].nombre);
        mirar(raiz, 0, "", HONDO, NULL, &sLista[i].archivos, MAX_ARCHIVOS);
    }
    return sLista[i].archivos;
}

s32 Mods_Tope(void)
{
    return MAX_MODS - sDelJuego;
}

s32 Mods_Cambiar(s32 i)
{
    char ruta[256];
    s32 j, puestos = 0, bien = 1;
    FILE *f;

    for (j = 0; j < sEnLista; j++)
        puestos += sLista[j].puesto;
    if (!sLista[i].puesto && puestos >= Mods_Tope())
        return MODS_MUCHOS;
    snprintf(ruta, sizeof ruta, "%s" APAGADOS, sBase);
    f = fopen(ruta, "w");
    if (f == NULL)
        return MODS_SIN_ESCRIBIR;
    for (j = 0; j < sEnLista; j++)
        if (sLista[j].puesto == (j == i))
            bien &= fprintf(f, "%s\n", sLista[j].nombre) > 0;
    bien &= fclose(f) == 0;
    mirar_mods();
    if (!bien)
        return MODS_SIN_ESCRIBIR;
    sLista[i].puesto = !sLista[i].puesto;
    return MODS_HECHO;
}

void Mods_Idioma(const char *carpeta)
{
    snprintf(sIdioma, sizeof sIdioma, "%s", carpeta);
    sCuantosIdioma = 0;
    if (sIdioma[0] != 0)
        mirar(sIdioma, 0, "", HONDO, sDelIdioma, &sCuantosIdioma, MAX_IDIOMA);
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

    if ((!sUsar || sCuantos == 0) && sCuantosIdioma == 0)
        return 0;
    if (snprintf(dentro, sizeof dentro, "menu/%s", nombre) >= (int)sizeof dentro)
        return 0;
    h = suma(dentro);
    for (i = 0; sUsar && i < sCuantos; i++)
        if (sArchivos[i].suma == h)
            return snprintf(ruta, tam, "%smods/%s/%s", sBase, sNombres[sArchivos[i].mod], dentro) < (int)tam;
    for (i = 0; i < sCuantosIdioma; i++)
        if (sDelIdioma[i].suma == h)
            return snprintf(ruta, tam, "%s%s/%s", sBase, sIdioma, dentro) < (int)tam;
    return 0;
}
