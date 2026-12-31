#include "pinta.h"

#include <math.h>
#include <stdlib.h>
#include <string.h>

#include "escena.h"
#include "sys/gfxm_c.h"

static u8 *sMascara;
static s32 sTam;

static s32 pliega(s32 i, s32 n, s32 repetir)
{
    return repetir ? ((i % n) + n) % n : i < 0 ? 0 : i >= n ? n - 1 : i;
}

static void muestra(const Imagen *im, s32 repetir, f32 u, f32 v, f32 c[4])
{
    f32 x = u * im->ancho - 0.5f, y = v * im->alto - 0.5f, fx, fy;
    s32 x0 = (s32)floorf(x), y0 = (s32)floorf(y), x1, i;
    const u32 *a, *b;

    fx = x - x0;
    fy = y - y0;
    x1 = pliega(x0 + 1, im->ancho, repetir);
    x0 = pliega(x0, im->ancho, repetir);
    a = im->px + pliega(y0, im->alto, repetir) * im->ancho;
    b = im->px + pliega(y0 + 1, im->alto, repetir) * im->ancho;
    for (i = 0; i < 4; i++)
        c[i] = ((a[x0] >> 8 * i & 0xFF) * (1 - fx) + (a[x1] >> 8 * i & 0xFF) * fx) * (1 - fy)
               + ((b[x0] >> 8 * i & 0xFF) * (1 - fx) + (b[x1] >> 8 * i & 0xFF) * fx) * fy;
}

static s32 dentro(f32 w, f32 dx, f32 dy)
{
    return w > 0 || (w == 0 && (dy < 0 || (dy == 0 && dx > 0)));
}

static void triangulo(u32 *px, s32 ancho, s32 alto, const Dibujo *d, DibVert a, DibVert b, DibVert c, f32 izq, f32 der)
{
    f32 ex = ancho / 480.0f, ey = alto / 272.0f, area;
    s32 x, y, x0, x1, y0, y1, i;

    a.x *= ex; b.x *= ex; c.x *= ex;
    a.y *= ey; b.y *= ey; c.y *= ey;
    area = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
    if (area == 0)
        return;
    if (area < 0) {
        DibVert t = b;

        b = c;
        c = t;
        area = -area;
    }
    x0 = (s32)fmaxf(d->caja[0] * ex, floorf(fminf(a.x, fminf(b.x, c.x))));
    x1 = (s32)fminf(d->caja[2] * ex, ceilf(fmaxf(a.x, fmaxf(b.x, c.x))));
    y0 = (s32)fmaxf(d->caja[1] * ey, floorf(fminf(a.y, fminf(b.y, c.y))));
    y1 = (s32)fminf(d->caja[3] * ey, ceilf(fmaxf(a.y, fmaxf(b.y, c.y))));
    for (y = y0; y < y1; y++)
        for (x = x0; x < x1; x++) {
            f32 cx = x + 0.5f, cy = y + 0.5f, t[4] = { 255, 255, 255, 255 }, alfa = d->rgba[3];
            f32 w0 = (c.x - b.x) * (cy - b.y) - (c.y - b.y) * (cx - b.x);
            f32 w1 = (a.x - c.x) * (cy - c.y) - (a.y - c.y) * (cx - c.x);
            f32 w2 = (b.x - a.x) * (cy - a.y) - (b.y - a.y) * (cx - a.x);
            u32 *q = &px[y * ancho + x], sale = 0xFF000000;

            if (!dentro(w0, c.x - b.x, c.y - b.y) || !dentro(w1, a.x - c.x, a.y - c.y) || !dentro(w2, b.x - a.x, b.y - a.y))
                continue;
            if (d->im != NULL)
                muestra(d->im, d->repetir, (w0 * a.u + w1 * b.u + w2 * c.u) / area, (w0 * a.v + w1 * b.v + w2 * c.v) / area, t);
            if (d->alfa2 != alfa)
                alfa += (d->alfa2 - alfa) * fmaxf(0, fminf(1, (cx - izq * ex) / ((der - izq) * ex)));
            alfa *= t[3] / 255;
            if (d->flags & (FLASH_QUAD_MASK | FLASH_QUAD_MASK_SET)) {
                if (alfa * 255 <= 0x78)
                    continue;
                if (d->flags & FLASH_QUAD_MASK_SET) {
                    sMascara[y * ancho + x] = 1;
                    continue;
                }
                if (!sMascara[y * ancho + x])
                    continue;
            }
            for (i = 0; i < 3; i++) {
                f32 v = fminf(255, t[i] * d->rgba[i]) * alfa, h = *q >> 8 * (2 - i) & 0xFF;

                h = d->flags & FLASH_QUAD_ADD ? h + v : d->flags & FLASH_QUAD_SUB ? h - v : h * (1 - alfa) + v;
                sale |= (u32)fmaxf(0, fminf(255, h + 0.5f)) << 8 * (2 - i);
            }
            *q = sale;
        }
}

void Pinta_Escena(u32 *px, s32 ancho, s32 alto)
{
    s32 i, k, n = Escena_Dibujos();
    Dibujo d;

    if (sTam != ancho * alto) {
        free(sMascara);
        sTam = ancho * alto;
        sMascara = calloc(sTam, 1);
    }
    if (sMascara == NULL)
        return;
    for (i = 0; i < ancho * alto; i++)
        px[i] = 0xFF000000;
    for (i = 0; i < n; i++) {
        Escena_Dibujo(i, &d);
        if (d.flags & FLASH_QUAD_MASK_SET)
            memset(sMascara, 0, sTam);
        for (k = 0; k < d.piezas; k++) {
            f32 izq = fminf(d.v[k][0].x, d.v[k][3].x), der = fmaxf(d.v[k][0].x, d.v[k][3].x);

            triangulo(px, ancho, alto, &d, d.v[k][0], d.v[k][1], d.v[k][2], izq, der);
            triangulo(px, ancho, alto, &d, d.v[k][2], d.v[k][1], d.v[k][3], izq, der);
        }
    }
}
