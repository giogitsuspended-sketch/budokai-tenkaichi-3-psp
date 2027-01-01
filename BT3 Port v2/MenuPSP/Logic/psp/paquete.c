#include "paquete.h"

#include <stdio.h>
#include <string.h>

/* 1326 files in the four packs */
#define MAX_MENU 1400
#define EN_PERSONAJE 64         /* DENTRO of Logic/src/datos/paquetes.rs */
#define FICHA 40                /* char name[32]; u32 where, size */

static char sRaiz[256];
static struct { u32 clave, desde, tam; } sMenu[MAX_MENU];
static s32 sN;

static u32 palabra(const u8 *p)
{
    return p[0] | p[1] << 8 | p[2] << 16 | (u32)p[3] << 24;
}

/* aXXXX.bin -> XXXX00; aXXXX_sNN.bin -> XXXXNN. 0 if it's something else. */
static u32 clave(const char *n)
{
    unsigned id, s = 0;
    char fin = 0;

    if (strlen(n) == 9 && sscanf(n, "a%4x.bi%c", &id, &fin) == 2 && fin == 'n')
        return id << 8;
    if (strlen(n) == 13 && sscanf(n, "a%4x_s%2u.bi%c", &id, &s, &fin) == 3 && fin == 'n')
        return id << 8 | s;
    return 0;
}

/* Opens a pack and gives how many files it has, with the cursor at the first; NULL if it isn't there or it's no good. */
static FILE *abrir(const char *ruta, u32 *n)
{
    FILE *f = fopen(ruta, "rb");
    u8 c[16];

    if (f == NULL)
        return NULL;
    if (fread(c, 1, 16, f) != 16 || memcmp(c, "BTPK", 4) != 0 || palabra(c + 4) != 1) {
        fclose(f);
        return NULL;
    }
    *n = palabra(c + 8);
    return f;
}

void Paquete_Iniciar(const char *raiz)
{
    u32 g, n, i, k;
    char ruta[300];
    u8 ficha[FICHA];
    FILE *f;

    sN = 0;
    snprintf(sRaiz, sizeof sRaiz, "%s", raiz);
    for (g = 2; g <= 5; g++) {
        snprintf(ruta, sizeof ruta, "%s/packs/m_a%02x.bin", sRaiz, (unsigned)g);
        f = abrir(ruta, &n);
        if (f == NULL)
            continue;
        for (i = 0; i < n && sN < MAX_MENU && fread(ficha, 1, FICHA, f) == FICHA; i++) {
            ficha[31] = 0;
            k = clave((const char *)ficha);
            if (k == 0)
                continue;
            sMenu[sN].clave = k;
            sMenu[sN].desde = palabra(ficha + 32);
            sMenu[sN++].tam = palabra(ficha + 36);
        }
        fclose(f);
    }
}

s32 Paquete_Menu(char *ruta, u32 tam_ruta, const char *nombre, Trozo *t)
{
    u32 k = sN > 0 ? clave(nombre) : 0;
    s32 i;

    for (i = 0; k != 0 && i < sN; i++)
        if (sMenu[i].clave == k) {
            snprintf(ruta, tam_ruta, "%s/packs/m_a%02x.bin", sRaiz, (unsigned)(k >> 16));
            t->desde = sMenu[i].desde;
            t->tam = sMenu[i].tam;
            return 1;
        }
    return 0;
}

s32 Paquete_Personaje(char *ruta, u32 tam_ruta, const char *raiz, const char *nombre, Trozo *t)
{
    const char *solo = strrchr(nombre, '/');
    static u8 fichas[EN_PERSONAJE * FICHA];
    u32 n, i;
    int c;
    FILE *f;
    s32 hay = 0;

    if (solo == NULL || sscanf(solo, "/c%d_", &c) != 1)
        return 0;
    snprintf(ruta, tam_ruta, "%s/packs/c%d.bin", raiz, c);
    f = abrir(ruta, &n);
    if (f == NULL)
        return 0;
    if (n <= EN_PERSONAJE && fread(fichas, FICHA, n, f) == n)
        for (i = 0; i < n && !hay; i++)
            if (strncmp((const char *)fichas + i * FICHA, solo + 1, 32) == 0) {
                t->desde = palabra(fichas + i * FICHA + 32);
                t->tam = palabra(fichas + i * FICHA + 36);
                hay = 1;
            }
    fclose(f);
    return hay;
}
