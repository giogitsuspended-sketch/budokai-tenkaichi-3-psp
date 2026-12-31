/* Pruebas de trozos.c: los trozos cubren justo lo que se veía, una sola vez y con los mismos téxeles. */
#include <assert.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "../../psp/trozos.h"

static const s32 PANTALLA[4] = { 0, 0, 480, 272 };

static void poner(DibVert v[4], f32 x0, f32 y0, f32 x1, f32 y1, f32 u0, f32 v0, f32 u1, f32 v1)
{
    s32 i;

    for (i = 0; i < 4; i++) {
        v[i].x = i & 1 ? x1 : x0;
        v[i].y = i & 2 ? y1 : y0;
        v[i].u = i & 1 ? u1 : u0;
        v[i].v = i & 2 ? v1 : v0;
    }
}

static f32 azar(f32 a, f32 b)
{
    return a + (b - a) * (rand() / (f32)RAND_MAX);
}

static s32 se_ve(const Ocupacion *o, s32 ancho, s32 alto, f32 u, f32 v)
{
    s32 c = (s32)floorf(u) & (ancho - 1), f = (s32)floorf(v) & (alto - 1);

    return o->fila[f >> o->log_alto] >> (c >> o->log_ancho) & 1;
}

/* Píxel a píxel, con textura, medidas, espejos, repetición y recorte al azar */
static void cubren_lo_mismo(void)
{
    s32 vez, i, n, x, y, cortados = 0, saltados = 0;

    srand(3);
    for (vez = 0; vez < 4000; vez++) {
        s32 la = 5 + rand() % 5, lh = 5 + rand() % 5, ancho = 1 << la, alto = 1 << lh, repetir = rand() % 3 == 0;
        s32 columna = rand() % 2 ? TROZO_COLUMNA : 0, con_ocu = rand() % 3 != 0;
        s32 caja[4] = { rand() % 200, rand() % 100, 200 + rand() % 281, 100 + rand() % 173 };
        Ocupacion o = { OCUPACION_MARCA, 0, la > 7 ? la - 4 : 3, lh > 8 ? lh - 5 : 3, 0, { 0 } };
        f32 x0 = azar(-200, 400), y0 = azar(-150, 250), x1 = x0 + azar(2, 500), y1 = y0 + azar(2, 300);
        f32 u0 = repetir ? rand() % ancho : 1, u1 = u0 + ancho - 2, v0 = 1, v1 = alto - 1, t;
        DibVert v[4];
        Trozo tr[TROZOS_MAX];

        for (i = 0; i < 32; i++)
            o.fila[i] = rand() % 3 == 0 ? 1 << rand() % 16 | 1 << rand() % 16 : 0;
        if (rand() % 3 == 0)
            t = u0, u0 = u1, u1 = t;
        if (rand() % 3 == 0)
            t = x0, x0 = x1, x1 = t;
        if (rand() % 4 == 0)
            t = v0, v0 = v1, v1 = t;
        poner(v, x0, y0, x1, y1, u0, v0, u1, v1);
        n = Trozos_Cortar(v, caja, ancho, alto, repetir, columna, con_ocu ? &o : NULL, tr);
        assert(n >= 0 && n <= TROZOS_MAX);
        cortados += n > 1;
        for (i = 0; i < n; i++) {
            assert(tr[i].x0 < tr[i].x1 && tr[i].y0 < tr[i].y1);
            if (columna)
                assert(fabsf(tr[i].u1 - tr[i].u0) <= TROZO_COLUMNA + 2 * fabsf((u1 - u0) / (x1 - x0)) + 0.01f);
        }
        for (y = caja[1]; y < caja[3]; y += 3)
            for (x = caja[0]; x < caja[2]; x++) {
                f32 cx = x + 0.5f, cy = y + 0.5f, u, w;
                s32 veces = 0;

                /* el borde se redondea a dieciseisavos: ahí no se mira */
                if (fabsf(cx - x0) < 0.07f || fabsf(cx - x1) < 0.07f || fabsf(cy - y0) < 0.07f || fabsf(cy - y1) < 0.07f)
                    continue;
                u = u0 + (cx - x0) * (u1 - u0) / (x1 - x0);
                w = v0 + (cy - y0) * (v1 - v0) / (y1 - y0);
                for (i = 0; i < n; i++)
                    if (cx > tr[i].x0 && cx < tr[i].x1 && cy > tr[i].y0 && cy < tr[i].y1) {
                        f32 tu = tr[i].u0 + (cx - tr[i].x0) * (tr[i].u1 - tr[i].u0) / (tr[i].x1 - tr[i].x0);
                        f32 tw = tr[i].v0 + (cy - tr[i].y0) * (tr[i].v1 - tr[i].v0) / (tr[i].y1 - tr[i].y0);

                        veces++;
                        /* un dieciseisavo de píxel, en téxeles */
                        assert(fabsf(tu - u) < 0.14f * fabsf((u1 - u0) / (x1 - x0)) + 0.01f);
                        assert(fabsf(tw - w) < 0.14f * fabsf((v1 - v0) / (y1 - y0)) + 0.01f);
                    }
                if ((cx < x0) == (cx < x1) || (cy < y0) == (cy < y1)) {
                    assert(veces == 0);
                } else if (!con_ocu) {
                    assert(veces == 1);
                } else {
                    assert(veces <= 1);
                    /* junto al borde de una celda el redondeo puede caer a cualquier lado */
                    if (veces == 0) {
                        f32 mu = 0.14f * fabsf((u1 - u0) / (x1 - x0)) + 0.01f, mw = 0.14f * fabsf((v1 - v0) / (y1 - y0)) + 0.01f;

                        saltados++;
                        assert(!se_ve(&o, ancho, alto, u - mu, w) || !se_ve(&o, ancho, alto, u + mu, w)
                               || !se_ve(&o, ancho, alto, u, w - mw) || !se_ve(&o, ancho, alto, u, w + mw));
                    }
                }
            }
    }
    if (cortados < 200 || saltados < 1000) {       /* si no, no se ha probado casi nada */
        fprintf(stderr, "cortados %d, saltados %d\n", cortados, saltados);
        abort();
    }
}

static void casos(void)
{
    Ocupacion o = { OCUPACION_MARCA, 0, 5, 3, 0, { 0 } };
    DibVert v[4];
    Trozo t[TROZOS_MAX];

    /* 512 téxeles en 8 columnas; las que no llegan al recorte, fuera */
    poner(v, 0, 0, 256, 100, 0, 0, 512, 256);
    assert(Trozos_Cortar(v, PANTALLA, 512, 256, 0, 64, NULL, t) == 8);
    assert(t[3].x0 == 96 && t[3].x1 == 128 && t[3].u0 == 192 && t[3].u1 == 256 && t[3].v0 == 0 && t[3].v1 == 256);
    assert(Trozos_Cortar(v, (const s32[4]){ 40, 0, 70, 272 }, 512, 256, 0, 64, NULL, t) == 2);
    /* nada que ver */
    assert(Trozos_Cortar(v, PANTALLA, 512, 256, 0, 64, &o, t) == 0);
    /* solo la celda (3, 5): x de 48 a 64, y de 40 a 48 de 256 -> 15,6 a 18,75: 16 a 19 */
    o.fila[5] = 1 << 3;
    assert(Trozos_Cortar(v, PANTALLA, 512, 256, 0, 0, &o, t) == 1);
    assert(t[0].x0 == 48 && t[0].x1 == 64 && t[0].y0 == 16 && t[0].y1 == 19 && t[0].u0 == 96 && t[0].u1 == 128);
    /* sin la marca del exportador, o con u fuera de la textura, no se recorta */
    o.marca = 0;
    assert(Trozos_Cortar(v, PANTALLA, 512, 256, 0, 0, &o, t) == 1 && t[0].x0 == 0 && t[0].x1 == 256);
    o.marca = OCUPACION_MARCA;
    poner(v, 0, 0, 256, 100, -10, 0, 512, 256);
    assert(Trozos_Cortar(v, PANTALLA, 512, 256, 0, 0, &o, t) == 1 && t[0].x0 == 0 && t[0].x1 == 256);
    /* girado, vacío y demasiado largo */
    poner(v, 0, 0, 256, 100, 0, 0, 512, 256);
    v[1].y = 1;
    assert(Trozos_Cortar(v, PANTALLA, 512, 256, 0, 64, NULL, t) == -1);
    poner(v, 10, 0, 10, 100, 0, 0, 512, 256);
    assert(Trozos_Cortar(v, PANTALLA, 512, 256, 0, 64, NULL, t) == 0);
    poner(v, 0, 0, 480, 100, 0, 0, 64 * 40, 256);
    assert(Trozos_Cortar(v, PANTALLA, 512, 256, 1, 64, NULL, t) == -1);
    /* un solo téxel estirado */
    poner(v, 5, 0, 100, 100, 7, 3, 7, 3);
    assert(Trozos_Cortar(v, PANTALLA, 512, 256, 0, 64, &o, t) == 1 && t[0].u0 == 7 && t[0].x1 == 100);
}

int main(void)
{
    casos();
    cubren_lo_mismo();
    printf("2 pruebas OK\n");
    return 0;
}
