#include "trozos.h"

#include <stddef.h>

#define RECTO 0.01f     /* píxeles: lo que puede torcerse un lado por el redondeo de las matrices */

static f32 absoluto(f32 v)
{
    return v < 0 ? -v : v;
}

/* Hacia abajo también con negativos */
static s32 suelo(f32 v)
{
    s32 n = (s32)v;

    return n - (n > v);
}

/* La parte que se ve de las columnas de téxeles [a, b) y las filas [c, d), todas dentro de la textura: la estrecha. 0 si nada. */
static s32 estrechar(const Ocupacion *o, s32 columnas, s32 repetir, f32 *a, f32 *b, f32 *c, f32 *d)
{
    s32 col0 = suelo(*a) >> o->log_ancho, col1 = suelo(*b - 0.001f) >> o->log_ancho;
    s32 fil0 = suelo(*c) >> o->log_alto, fil1 = suelo(*d - 0.001f) >> o->log_alto;
    u32 mascara = (2u << col1) - (1u << col0), junta = 0;
    s32 primera = -1, ultima = 0, i;
    f32 n;

    for (i = fil0; i <= fil1; i++) {
        u32 f = o->fila[i];

        if (repetir)        /* el filtro junta la primera columna con la última */
            f |= f >> (columnas - 1) | (f & 1) << (columnas - 1);
        f &= mascara;
        if (f == 0)
            continue;
        junta |= f;
        primera = primera < 0 ? i : primera;
        ultima = i;
    }
    if (primera < 0)
        return 0;
    for (i = col0; !(junta >> i & 1); i++)
        ;
    n = i << o->log_ancho;
    *a = n > *a ? n : *a;
    for (i = col1; !(junta >> i & 1); i--)
        ;
    n = (i + 1) << o->log_ancho;
    *b = n < *b ? n : *b;
    n = primera << o->log_alto;
    *c = n > *c ? n : *c;
    n = (ultima + 1) << o->log_alto;
    *d = n < *d ? n : *d;
    return 1;
}

/* El GE coloca los vértices en dieciseisavos de píxel. Partiendo ya de ahí, u y v avanzan igual en los trozos que en el dibujo
 * entero.
 *
 * El 0,375 es el que mejor casa con PPSSPP: con él, menos del 0,6 % de los canales cambia en más de 1 entre un dibujo entero y
 * el mismo cortado; con 0,25 o con 0,5, varias veces más. No está comprobado en la consola, que puede redondear de otra forma:
 * entonces la textura de lo cortado quedaría hasta un dieciseisavo de píxel desplazada respecto a la del dibujo entero. */
static f32 ajustar(f32 v)
{
    return suelo(v * 16.0f + 0.375f) / 16.0f;
}

static f32 menor(f32 a, f32 b)
{
    return a < b ? a : b;
}

static f32 mayor(f32 a, f32 b)
{
    return a > b ? a : b;
}

s32 Trozos_Cortar(const DibVert v[4], const s32 caja[4], s32 ancho, s32 alto, s32 repetir, s32 columna, const Ocupacion *ocu,
                  Trozo sal[TROZOS_MAX])
{
    f32 x0 = v[0].x, x1 = v[3].x, y0 = v[0].y, y1 = v[3].y, u0 = v[0].u, u1 = v[1].u, v0 = v[0].v, v1 = v[2].v;
    f32 umin, umax, vmin, vmax, du, dv, base_v = 0, a, b, t;
    s32 n = 0, paso;

    if (absoluto(v[1].y - y0) > RECTO || absoluto(v[2].y - y1) > RECTO || absoluto(v[2].x - x0) > RECTO
        || absoluto(v[1].x - x1) > RECTO || v[2].u != u0 || v[3].u != u1 || v[1].v != v0 || v[3].v != v1)
        return -1;
    /* al derecho */
    if (x0 > x1) {
        t = x0, x0 = x1, x1 = t;
        t = u0, u0 = u1, u1 = t;
    }
    if (y0 > y1) {
        t = y0, y0 = y1, y1 = t;
        t = v0, v0 = v1, v1 = t;
    }
    x0 = ajustar(x0);
    x1 = ajustar(x1);
    y0 = ajustar(y0);
    y1 = ajustar(y1);
    if (x0 == x1 || y0 == y1 || x0 >= caja[2] || x1 <= caja[0] || y0 >= caja[3] || y1 <= caja[1])
        return 0;
    umin = menor(u0, u1);
    umax = mayor(u0, u1);
    vmin = menor(v0, v1);
    vmax = mayor(v0, v1);
    if (ocu != NULL && (ocu->marca != OCUPACION_MARCA || umin == umax || vmin == vmax))
        ocu = NULL;
    if (ocu != NULL && repetir) {       /* en vertical, sin tocar la unión; en horizontal se va por columnas */
        base_v = suelo(vmin / alto) * alto;
        if (vmin < base_v + 0.5f || vmax > base_v + alto - 0.5f)
            ocu = NULL;
    } else if (umin < 0 || vmin < 0 || umax > ancho || vmax > alto) {
        ocu = NULL;
    }
    if (umin == umax || (columna == 0 && ocu == NULL)) {
        sal[0] = (Trozo){ u0, v0, x0, y0, u1, v1, x1, y1 };
        return 1;
    }

    /* De izquierda a derecha en la pantalla, columna a columna de la textura. Los cortes van en píxeles enteros. */
    paso = columna > 0 && columna < ancho ? columna : ancho;
    du = (u1 - u0) / (x1 - x0);
    dv = (v1 - v0) / (y1 - y0);
    for (a = u0; a != u1; a = b) {
        f32 ta, tb, tc = vmin, td = vmax, cx0, cx1, cy0 = y0, cy1 = y1;

        b = u1 > u0 ? menor((suelo(a / paso) + 1) * paso, u1) : mayor(-(suelo(-a / paso) + 1) * paso, u1);
        ta = menor(a, b);
        tb = mayor(a, b);
        if (ocu != NULL) {
            f32 base = repetir ? suelo(ta / ancho) * ancho : 0;

            ta -= base;
            tb -= base;
            tc -= base_v;
            td -= base_v;
            if (!estrechar(ocu, ancho >> ocu->log_ancho, repetir, &ta, &tb, &tc, &td))
                continue;
            ta += base;
            tb += base;
            tc += base_v;
            td += base_v;
        }
        /* cada píxel es del trozo en el que cae su centro */
        cx0 = (u1 > u0 ? ta : tb) == u0 ? x0 : suelo(x0 + ((u1 > u0 ? ta : tb) - u0) / du + 0.5f);
        cx1 = (u1 > u0 ? tb : ta) == u1 ? x1 : suelo(x0 + ((u1 > u0 ? tb : ta) - u0) / du + 0.5f);
        if (dv != 0) {
            cy0 = (v1 > v0 ? tc : td) == v0 ? y0 : suelo(y0 + ((v1 > v0 ? tc : td) - v0) / dv + 0.5f);
            cy1 = (v1 > v0 ? td : tc) == v1 ? y1 : suelo(y0 + ((v1 > v0 ? td : tc) - v0) / dv + 0.5f);
        }
        cx0 = mayor(cx0, x0);
        cx1 = menor(cx1, x1);
        cy0 = mayor(cy0, y0);
        cy1 = menor(cy1, y1);
        if (cx0 >= cx1 || cy0 >= cy1 || cx0 >= caja[2] || cx1 <= caja[0] || cy0 >= caja[3] || cy1 <= caja[1])
            continue;
        if (n == TROZOS_MAX)
            return -1;
        sal[n].x0 = cx0;
        sal[n].x1 = cx1;
        sal[n].y0 = cy0;
        sal[n].y1 = cy1;
        sal[n].u0 = cx0 == x0 ? u0 : u0 + (cx0 - x0) * du;
        sal[n].u1 = cx1 == x1 ? u1 : u0 + (cx1 - x0) * du;
        sal[n].v0 = cy0 == y0 ? v0 : v0 + (cy0 - y0) * dv;
        sal[n].v1 = cy1 == y1 ? v1 : v0 + (cy1 - y0) * dv;
        n++;
    }
    return n;
}
