#include "pintor.h"

#include <assert.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "battle/col_c.h"
#include "sys/gfxm_b_b.h"
#include "sys/gfxm_c.h"
#include "trozos.h"

#define DATOS 0x60
#define PSMT8 0x13

typedef struct {
    const u8 *pixeles, *paleta;
    s32 t8, ancho, alto, repetir;
} Textura;

Lienzo *Pintor_Crear(PintaModo modo)
{
    Lienzo *l = malloc(sizeof *l);

    assert(l != NULL);
    l->ancho = modo == PINTA_PSP ? REC_ANCHO : DIB_ANCHO;
    l->alto = modo == PINTA_PSP ? REC_ALTO : DIB_ALTO;
    l->rgb = calloc(l->ancho * l->alto, 3);
    l->mascara = calloc(l->ancho * l->alto, 1);
    assert(l->rgb != NULL && l->mascara != NULL);
    return l;
}

void Pintor_Guardar(const Lienzo *l, const char *ruta)
{
    FILE *f = fopen(ruta, "wb");

    if (f == NULL) {
        perror(ruta);
        exit(1);
    }
    fprintf(f, "P6\n%d %d\n255\n", l->ancho, l->alto);
    fwrite(l->rgb, 3, l->ancho * l->alto, f);
    fclose(f);
}

static s32 coord(s32 i, s32 n, s32 repetir)
{
    return repetir ? i & (n - 1) : i < 0 ? 0 : i >= n ? n - 1 : i;
}

static const u8 *texel(const Textura *t, s32 x, s32 y)
{
    s32 fila = t->t8 ? t->ancho : t->ancho / 2, bx, v;

    x = coord(x, t->ancho, t->repetir);
    y = coord(y, t->alto, t->repetir);
    bx = t->t8 ? x : x / 2;
    v = t->pixeles[(y >> 3) * fila * 8 + (bx >> 4) * 128 + (y & 7) * 16 + (bx & 15)];
    if (!t->t8)
        v = x & 1 ? v >> 4 : v & 15;
    return t->paleta + 4 * v;
}

static void muestrear(const Textura *t, f32 u, f32 v, f32 sal[4])
{
    s32 x, y, i;
    f32 fx, fy;

    u -= 0.5f;
    v -= 0.5f;
    x = (s32)floorf(u);
    y = (s32)floorf(v);
    fx = u - x;
    fy = v - y;
    for (i = 0; i < 4; i++)
        sal[i] = (texel(t, x, y)[i] * (1 - fx) + texel(t, x + 1, y)[i] * fx) * (1 - fy)
                 + (texel(t, x, y + 1)[i] * (1 - fx) + texel(t, x + 1, y + 1)[i] * fx) * fy;
}

s32 Pintor_Colocar(const Lienzo *l, PintaModo modo, const Anota *a, DibVert v[REC_PIEZAS][4], s32 caja[4])
{
    s32 i, n = 1;

    if (a->tipo == ANOTA_VELO) {
        for (i = 0; i < 4; i++) {
            v[0][i].x = i & 1 ? l->ancho : 0;
            v[0][i].y = i & 2 ? l->alto : 0;
            v[0][i].u = v[0][i].v = 0;
        }
        caja[0] = caja[1] = 0;
        caja[2] = l->ancho;
        caja[3] = l->alto;
        return 1;
    }
    if (modo == PINTA_ORIGINAL) {
        memcpy(v[0], a->v, sizeof a->v);
        memcpy(caja, a->recorte, sizeof a->recorte);
    } else {
        Rec_PonerReposo(a->reposo);
        if (a->tipo == ANOTA_TEXTURA)
            n = Rec_Piezas(a->anclaje, a->flags, a->v, v);
        else
            Rec_Vertices(a->anclaje, a->flags, a->v, v[0]);
        Rec_Caja(a->anclaje, a->recorte[0], a->recorte[1], a->recorte[2], a->recorte[3], &caja[0], &caja[1], &caja[2], &caja[3]);
    }
    if (a->tipo == ANOTA_LETRA)
        for (i = 0; i < 4; i++) {
            v[0][i].u -= 0.5f;
            v[0][i].v -= 0.5f;
        }
    return n;
}

static u8 a_byte(f32 v)
{
    return v <= 0 ? 0 : v >= 255 ? 255 : (u8)(v + 0.5f);
}

static void mezclar(u8 *d, const f32 color[3], f32 alfa, u32 flags)
{
    s32 i;

    for (i = 0; i < 3; i++) {
        f32 c = color[i] * alfa;

        d[i] = a_byte(flags & FLASH_QUAD_ADD ? d[i] + c : flags & FLASH_QUAD_SUB ? d[i] - c : d[i] * (1 - alfa) + c);
    }
}

/* Lado de la recta a-b; dentro del lado izquierdo o de arriba también cuenta el borde. */
static s32 dentro(double w, double dx, double dy)
{
    return w > 0 || (w == 0 && (dy < 0 || (dy == 0 && dx > 0)));
}

static void triangulo(Lienzo *l, const DibVert *p0, const DibVert *p1, const DibVert *p2, const s32 caja[4], const Textura *t,
                      const Anota *a)
{
    double area = (double)(p1->x - p0->x) * (p2->y - p0->y) - (double)(p1->y - p0->y) * (p2->x - p0->x);
    s32 x, y, i, x0, x1, y0, y1;
    f32 alfa = fminf(255, 2.0f * a->rgba[3]) / 255;

    if (area == 0)
        return;
    if (area < 0) {
        const DibVert *q = p1;

        p1 = p2;
        p2 = q;
        area = -area;
    }
    x0 = (s32)fmaxf(caja[0], floorf(fminf(p0->x, fminf(p1->x, p2->x))));
    x1 = (s32)fminf(caja[2], ceilf(fmaxf(p0->x, fmaxf(p1->x, p2->x))));
    y0 = (s32)fmaxf(caja[1], floorf(fminf(p0->y, fminf(p1->y, p2->y))));
    y1 = (s32)fminf(caja[3], ceilf(fmaxf(p0->y, fmaxf(p1->y, p2->y))));
    for (y = y0; y < y1; y++) {
        for (x = x0; x < x1; x++) {
            double cx = x + 0.5, cy = y + 0.5;
            double w0 = (double)(p2->x - p1->x) * (cy - p1->y) - (double)(p2->y - p1->y) * (cx - p1->x);
            double w1 = (double)(p0->x - p2->x) * (cy - p2->y) - (double)(p0->y - p2->y) * (cx - p2->x);
            double w2 = (double)(p1->x - p0->x) * (cy - p0->y) - (double)(p1->y - p0->y) * (cx - p0->x);
            f32 color[4];

            if (a->flags & DIB_ES_DEGRADADO) {      /* los tramos no se giran: basta con lo que lleva de ancho */
                f32 izq = fminf(p0->x, fminf(p1->x, p2->x)), der = fmaxf(p0->x, fmaxf(p1->x, p2->x));

                alfa = ((a->flags >> 8 & 0xFF) + ((a->flags >> 16 & 0xFF) - (f32)(a->flags >> 8 & 0xFF)) * (cx - izq) / (der - izq)) * 2 / 255;
                alfa = fminf(1, alfa);
            }
            if (!dentro(w0, p2->x - p1->x, p2->y - p1->y) || !dentro(w1, p0->x - p2->x, p0->y - p2->y)
                || !dentro(w2, p1->x - p0->x, p1->y - p0->y))
                continue;
            if (t != NULL) {
                muestrear(t, (w0 * p0->u + w1 * p1->u + w2 * p2->u) / area, (w0 * p0->v + w1 * p1->v + w2 * p2->v) / area, color);
                for (i = 0; i < 3; i++)
                    color[i] = fminf(255, color[i] * a->rgba[i] * 2 / 255);
                color[3] = color[3] / 255 * alfa;
            } else {
                for (i = 0; i < 3; i++)
                    color[i] = a->rgba[i];
                color[3] = alfa;
            }
            if (a->flags & (FLASH_QUAD_MASK | FLASH_QUAD_MASK_SET)) {
                if (color[3] * 255 <= 0x78)
                    continue;
                if (a->flags & FLASH_QUAD_MASK_SET) {
                    l->mascara[y * l->ancho + x] = 1;
                    continue;
                }
                if (!l->mascara[y * l->ancho + x])
                    continue;
            }
            mezclar(l->rgb + 3 * (y * l->ancho + x), color, color[3], a->flags);
        }
    }
}

void Pintor_Dibujo(Lienzo *l, PintaModo modo, const Anota *a)
{
    DibVert v[REC_PIEZAS][4];
    s32 caja[4], n = Pintor_Colocar(l, modo, a, v, caja), i;
    Textura t;
    u64 tex0 = 0;

    memset(&t, 0, sizeof t);
    if (a->tipo == ANOTA_TEXTURA) {
        tex0 = a->pix->tex0;
        t.pixeles = (const u8 *)a->pix->pix + DATOS;
        t.paleta = (const u8 *)a->clut->clut + DATOS;
        t.repetir = (a->flags & FLASH_QUAD_REPEAT) != 0;
    } else if (a->tipo == ANOTA_LETRA) {
        tex0 = a->fuente->tex0;
        t.pixeles = (const u8 *)a->fuente->pixelsPtr + DATOS;
        t.paleta = (const u8 *)a->fuente->clutPtr + DATOS + a->subpaleta * 0x40;
    }
    t.t8 = (tex0 >> 20 & 0x3F) == PSMT8;
    t.ancho = 1 << (tex0 >> 26 & 15);
    t.alto = 1 << (tex0 >> 30 & 15);
    if (a->flags & FLASH_QUAD_MASK_SET && a->tipo == ANOTA_TEXTURA)
        memset(l->mascara, 0, l->ancho * l->alto);
    for (i = 0; i < n; i++) {
        triangulo(l, &v[i][0], &v[i][1], &v[i][2], caja, t.pixeles != NULL ? &t : NULL, a);
        triangulo(l, &v[i][2], &v[i][1], &v[i][3], caja, t.pixeles != NULL ? &t : NULL, a);
    }
}

void Pintor_Cuadro(Lienzo *l, PintaModo modo)
{
    s32 i;

    memset(l->rgb, 0, l->ancho * l->alto * 3);
    for (i = 0; i < gAnotaN; i++)
        Pintor_Dibujo(l, modo, &gAnota[i]);
}

/* ---- Cortes ---- */

/* Cuánto se ve, de 0 a 1, de la columna u de la textura entre v0 y v1. */
static f32 columna(const Textura *t, f32 u, f32 v0, f32 v1)
{
    f32 c[4], total = 0;
    s32 i;

    for (i = 0; i < 16; i++) {
        muestrear(t, u, v0 + (v1 - v0) * (i + 0.5f) / 16, c);
        total += c[3] / 255;
    }
    return total / 16;
}

s32 Pintor_Corte(const Anota *a, f32 *px)
{
    const Lienzo l = { REC_ANCHO, REC_ALTO, NULL, NULL };
    DibVert v[REC_PIEZAS][4];
    s32 caja[4], n, lado, corte = 0, i;
    Textura t;

    if ((a->tipo != ANOTA_TEXTURA && a->tipo != ANOTA_PLANO) || a->rgba[3] < 0x18 || (a->flags & (FLASH_QUAD_MASK_SET | DIB_ES_DEGRADADO))
        || a->v[0].x != a->v[2].x || a->v[1].x != a->v[3].x)
        return 0;
    n = Pintor_Colocar(&l, PINTA_PSP, a, v, caja);
    if (n != 1 || v[0][2].y < 4 || v[0][0].y > REC_ALTO - 4)
        return 0;
    if (a->tipo == ANOTA_TEXTURA) {
        t.pixeles = (const u8 *)a->pix->pix + DATOS;
        t.paleta = (const u8 *)a->clut->clut + DATOS;
        t.repetir = 0;
        t.t8 = (a->pix->tex0 >> 20 & 0x3F) == PSMT8;
        t.ancho = 1 << (a->pix->tex0 >> 26 & 15);
        t.alto = 1 << (a->pix->tex0 >> 30 & 15);
    }
    for (lado = 0; lado < 2; lado++) {
        s32 menor = v[0][0].x < v[0][1].x;

        i = lado == 0 ? !menor : menor;         /* el vértice de ese lado */
        /* en el original, en el borde o fuera; en la PSP, a la vista */
        if (lado == 0 ? a->v[i].x > 2 || v[0][i].x < 3 : a->v[i].x < DIB_ANCHO - 2 || v[0][i].x > REC_ANCHO - 3)
            continue;
        if (lado == 0 ? v[0][!i].x < v[0][i].x + 4 || v[0][i].x > REC_ANCHO : v[0][!i].x > v[0][i].x - 4 || v[0][i].x < 0)
            continue;
        if (a->tipo == ANOTA_TEXTURA && columna(&t, a->v[i].u, a->v[0].v, a->v[2].v) * a->rgba[3] / 128 < 0.12f)
            continue;
        corte |= 1 << lado;
        *px = v[0][i].x;
    }
    return corte;
}

/* ---- Lista ---- */

/* Área dentro del recorte, en píxeles de la PSP; exacta si no está girado. */
static f32 area_visible(const DibVert v[4], const s32 c[4])
{
    f32 x0 = v[0].x < v[3].x ? v[0].x : v[3].x, x1 = v[0].x + v[3].x - x0;
    f32 y0 = v[0].y < v[3].y ? v[0].y : v[3].y, y1 = v[0].y + v[3].y - y0;

    x0 = x0 < c[0] ? c[0] : x0;
    y0 = y0 < c[1] ? c[1] : y0;
    x1 = x1 > c[2] ? c[2] : x1;
    y1 = y1 > c[3] ? c[3] : y1;
    return x1 > x0 && y1 > y0 ? (x1 - x0) * (y1 - y0) : 0;
}

void Pintor_Listar(void)
{
    static const char *const TIPOS[] = { "textura", "plano", "letra", "velo" };
    Lienzo l = { REC_ANCHO, REC_ALTO, NULL, NULL };
    f32 total = 0, letras = 0, recortado = 0;
    s32 i, n = 0;

    for (i = 0; i < gAnotaN; i++) {
        const Anota *a = &gAnota[i];
        DibVert v[REC_PIEZAS][4];
        s32 c[4], k, m, piezas = Pintor_Colocar(&l, PINTA_PSP, a, v, c);
        f32 area = 0;

        for (k = 0; k < piezas; k++)
            total += area_visible(v[k], c);
        if (a->tipo == ANOTA_LETRA) {
            n++;
            letras += area_visible(v[0], c);
            continue;
        }
        for (k = 0; k < piezas; k++) {
            Trozo t[TROZOS_MAX];

            m = -1;
            if (a->tipo == ANOTA_TEXTURA)
                m = Trozos_Cortar(v[k], c, 1 << (a->pix->tex0 >> 26 & 15), 1 << (a->pix->tex0 >> 30 & 15),
                                  (a->flags & FLASH_QUAD_REPEAT) != 0, TROZO_COLUMNA, a->pix->pix, t);
            if (m < 0)
                area += area_visible(v[k], c);
            while (m-- > 0) {
                const DibVert e[4] = { { t[m].x0, t[m].y0, 0, 0 }, { 0, 0, 0, 0 }, { 0, 0, 0, 0 }, { t[m].x1, t[m].y1, 0, 0 } };

                area += area_visible(e, c);
            }
        }
        recortado += area;
        printf("%4d %-8s %-26s a%d x %6.1f..%6.1f y %6.1f..%6.1f area %6.0f rgba %3d %3d %3d %3d %s%s%s", i, TIPOS[a->tipo],
               a->clip ? a->clip : "-", a->anclaje, v[0][0].x, v[0][3].x, v[0][0].y, v[0][3].y, area, a->rgba[0], a->rgba[1], a->rgba[2],
               a->rgba[3], a->flags & FLASH_QUAD_ADD ? "suma " : "", a->flags & FLASH_QUAD_SUB ? "resta " : "",
               a->flags & FLASH_QUAD_REPEAT ? "repite " : "");
        if (a->tipo == ANOTA_TEXTURA)
            printf("T%d %dx%d uv %.0f..%.0f %.0f..%.0f %p", (a->pix->tex0 >> 20 & 0x3F) == 0x13 ? 8 : 4,
                   1 << (a->pix->tex0 >> 26 & 15), 1 << (a->pix->tex0 >> 30 & 15), v[0][0].u, v[0][3].u, v[0][0].v, v[0][3].v,
                   (void *)a->pix->pix);
        printf("\n");
    }
    printf("cuadro %d: %d dibujos, %.0f pixeles (%.2f pantallas), sin lo transparente %.0f; letras %d, %.0f pixeles\n",
           gAnotaCuadros, gAnotaN, total, total / (REC_ANCHO * REC_ALTO), recortado + letras, n, letras);
}
