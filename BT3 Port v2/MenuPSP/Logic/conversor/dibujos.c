#include "dibujos.h"

#include <math.h>
#include <stdlib.h>
#include <string.h>

#include "../pc/pintor.h"
#include "battle/col_c.h"
#include "escena.h"
#include "etiquetas.h"
#include "sys/gfxm_b_b.h"
#include "sys/gfxm_c.h"

#define DATOS 0x60
#define PSMT8 0x13

static const Imagen *sLogo;
static f32 sLogoUv[4];

/* ---- Texturas ---- */

#define MAX_IM 512
static struct {
    const void *pix, *pal;
    s32 sub;
    Imagen im;
} sIm[MAX_IM];
static s32 sImN;

static const Imagen *decodifica(const void *pix, const void *pal, s32 sub, u64 tex0)
{
    const u8 *p = (const u8 *)pix + DATOS, *c = (const u8 *)pal + DATOS + sub * 0x40;
    s32 t8 = (tex0 >> 20 & 0x3F) == PSMT8, w = 1 << (tex0 >> 26 & 15), h = 1 << (tex0 >> 30 & 15), fila = t8 ? w : w / 2, i, x, y;
    u32 *d;

    for (i = 0; i < sImN; i++)
        if (sIm[i].pix == pix && sIm[i].pal == pal && sIm[i].sub == sub)
            return &sIm[i].im;
    if (sImN == MAX_IM)
        return NULL;
    d = malloc(w * h * 4);
    if (d == NULL)
        return NULL;
    for (y = 0; y < h; y++)
        for (x = 0; x < w; x++) {
            s32 bx = t8 ? x : x / 2, v = p[(y >> 3) * fila * 8 + (bx >> 4) * 128 + (y & 7) * 16 + (bx & 15)];

            if (!t8)
                v = x & 1 ? v >> 4 : v & 15;
            memcpy(&d[y * w + x], c + 4 * v, 4);
        }
    sIm[i].pix = pix;
    sIm[i].pal = pal;
    sIm[i].sub = sub;
    sIm[i].im = (Imagen){ w, h, d, 1000 + i };
    sImN++;
    return &sIm[i].im;
}

/* ---- Lo que se dibuja ---- */

static s32 sHayLogo;

s32 Escena_Dibujos(void)
{
    sHayLogo = 0;
    return gAnotaN + 1 + Programa_Extras();
}

static void logotipo(Dibujo *d)
{
    f32 alto = 50, ancho, x = 42, y = 2;
    s32 i;

    d->piezas = 0;
    if (sLogo == NULL || !sHayLogo)
        return;
    ancho = alto * (sLogoUv[2] - sLogoUv[0]) * sLogo->ancho / ((sLogoUv[3] - sLogoUv[1]) * sLogo->alto);
    d->piezas = 1;
    for (i = 0; i < 4; i++) {
        d->v[0][i].x = x + (i & 1 ? ancho : 0);
        d->v[0][i].y = y + (i & 2 ? alto : 0);
        d->v[0][i].u = sLogoUv[i & 1 ? 2 : 0];
        d->v[0][i].v = sLogoUv[i & 2 ? 3 : 1];
    }
    d->caja[0] = d->caja[1] = 0;
    d->caja[2] = REC_ANCHO;
    d->caja[3] = REC_ALTO;
    d->im = sLogo;
}

void Escena_Dibujo(s32 i, Dibujo *d)
{
    static const Lienzo lienzo = { REC_ANCHO, REC_ALTO, NULL, NULL };
    const Anota *a;
    s32 j, k, n, entrada, w = 1, h = 1;

    memset(d, 0, sizeof *d);
    for (j = 0; j < 4; j++)
        d->rgba[j] = 1;
    d->alfa2 = 1;
    /* el logotipo va detrás de lo del título, antes que lo que venga después: se da en el sitio del último */
    if (i == gAnotaN) {
        logotipo(d);
        return;
    }
    if (i > gAnotaN) {
        Programa_Extra(i - gAnotaN - 1, d);
        return;
    }
    a = &gAnota[i];
    d->piezas = Pintor_Colocar(&lienzo, PINTA_PSP, a, d->v, d->caja);
    d->flags = a->flags;
    d->repetir = (a->flags & FLASH_QUAD_REPEAT) != 0;
    for (j = 0; j < 3; j++)
        d->rgba[j] = a->tipo == ANOTA_TEXTURA || a->tipo == ANOTA_LETRA ? a->rgba[j] * 2 / 255.0f : a->rgba[j] / 255.0f;
    d->rgba[3] = fminf(1, a->rgba[3] * 2 / 255.0f);
    d->alfa2 = d->rgba[3];
    if (a->flags & DIB_ES_DEGRADADO) {
        d->rgba[3] = fminf(1, (a->flags >> 8 & 0xFF) * 2 / 255.0f);
        d->alfa2 = fminf(1, (a->flags >> 16 & 0xFF) * 2 / 255.0f);
        d->flags &= 0xFF;
    }
    /* la lista no da vueltas: ni las flechas ni la fila de arriba, que además queda detrás del logotipo */
    if (a->clip != NULL && (strcmp(a->clip, "mc_menu_plate_1") == 0 || strcmp(a->clip, "mc_menu_yajirusi") == 0)) {
        d->piezas = 0;
        return;
    }
    if (a->clip != NULL && strcmp(a->clip, "mc_menu_plate_6") == 0) {       /* en el juego asoma medio transparente */
        d->rgba[3] = fminf(1, d->rgba[3] * 1.6f);
        d->alfa2 = fminf(1, d->alfa2 * 1.6f);
    }
    if (a->tipo == ANOTA_TEXTURA) {
        w = 1 << (a->pix->tex0 >> 26 & 15);
        h = 1 << (a->pix->tex0 >> 30 & 15);
        d->im = decodifica(a->pix->pix, a->clut->clut, 0, a->pix->tex0);
        n = Escena_Subseccion(a->pix, &entrada);
        if ((n == 5 || n == 6) && w == 512) {
            /* el texto de una opción: 8 por textura, de 32 de alto */
            s32 fila = (s32)(fminf(a->v[0].v, a->v[3].v) + 1) / 32;
            const Imagen *im = Programa_Etiqueta(entrada * 8 + fila, n == 6);

            if (im == NULL) {
                d->piezas = 0;
                return;
            }
            d->im = im;
            for (k = 0; k < d->piezas; k++)
                for (j = 0; j < 4; j++)
                    d->v[k][j].v -= fila * 32;
            h = 32;
        } else if (a->clip != NULL && strcmp(a->clip, "mc_title") == 0 && w >= 256) {
            sHayLogo = 1;
            d->piezas = 0;
        } else if (a->clip != NULL && strncmp(a->clip, "mc_ch_a_db_", 11) == 0) {
            /* la bola que se está ganando aparece poco a poco */
            f32 falta = Escena_Visto() * 7 - (a->clip[11] - '1');

            if (falta < 1) {
                d->rgba[3] *= fmaxf(0, falta);
                d->alfa2 = d->rgba[3];
            }
        }
    } else if (a->tipo == ANOTA_LETRA) {
        w = 1 << (a->fuente->tex0 >> 26 & 15);
        h = 1 << (a->fuente->tex0 >> 30 & 15);
        d->im = decodifica((const void *)a->fuente->pixelsPtr, (const void *)a->fuente->clutPtr, a->subpaleta, a->fuente->tex0);
    }
    for (k = 0; k < d->piezas; k++)
        for (j = 0; j < 4; j++) {
            d->v[k][j].u /= w;
            d->v[k][j].v /= h;
        }
}

/* El dibujo del título que trae el conversor; si no trae ninguno, el logotipo del disco, sin el margen transparente. */
void Dibujos_Logo(const void *textura)
{
    const TexEntry *t = textura;
    s32 x, y, x0 = 9999, y0 = 9999, x1 = 0, y1 = 0;

    sLogo = Programa_Etiqueta(ETI_TITULO, 0);
    if (sLogo != NULL) {
        sLogoUv[2] = sLogoUv[3] = 1;
        return;
    }
    sLogo = decodifica(t->pix, t->clut, 0, t->tex0);
    if (sLogo == NULL)
        return;
    for (y = 0; y < sLogo->alto; y++)
        for (x = 0; x < sLogo->ancho; x++)
            if (sLogo->px[y * sLogo->ancho + x] >> 24 > 40) {
                x0 = x < x0 ? x : x0;
                x1 = x > x1 ? x : x1;
                y0 = y < y0 ? y : y0;
                y1 = y > y1 ? y : y1;
            }
    sLogoUv[0] = (f32)x0 / sLogo->ancho;
    sLogoUv[1] = (f32)y0 / sLogo->alto;
    sLogoUv[2] = (x1 + 1.0f) / sLogo->ancho;
    sLogoUv[3] = (y1 + 1.0f) / sLogo->alto;
}
