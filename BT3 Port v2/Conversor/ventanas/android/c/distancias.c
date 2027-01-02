/* El punto apagado más cercano a cada punto de una imagen (distancia euclídea exacta) y las manchas unidas, para el scipy/ndimage.py del APK.
 *
 * `voronoi` y `cercanos` son _VoronoiFT, _ComputeFT y NI_EuclideanFeatureTransform de SciPy 1.15.3 (scipy/ndimage/src/ni_morphology.c) para dos
 * dimensiones, sin NumPy: a igual distancia eligen el mismo punto.
 *
 * Copyright (c) 2001-2002 Enthought, Inc. 2003-2024, SciPy Developers. All rights reserved.
 * Redistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are met:
 * 1. Redistributions of source code must retain the above copyright notice, this list of conditions and the following disclaimer.
 * 2. Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following disclaimer in the
 *    documentation and/or other materials provided with the distribution.
 * 3. Neither the name of the copyright holder nor the names of its contributors may be used to endorse or promote products derived from this software
 *    without specific prior written permission.
 * THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
 * IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE
 * LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE
 * GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT,
 * STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
 * POSSIBILITY OF SUCH DAMAGE. */
#include <stdint.h>
#include <stdlib.h>

#ifdef _WIN32
#define FUERA __declspec(dllexport)
#else
#define FUERA __attribute__((visibility("default")))
#endif

typedef struct { int64_t d, o; } Punto;     /* en el eje que se recorre, y en el otro */

/* Una línea: d y o, las coordenadas de lo más cercano (d < 0 en los dos: nada todavía); aqui, la de la línea en el otro eje. */
static void voronoi(int32_t *d, int32_t *o, int64_t n, int64_t paso, int64_t aqui, Punto *f, int64_t *g)
{
    int64_t l = -1, i, ultimo;

    for (i = 0; i < n; i++) {
        f[i].d = d[i * paso];
        f[i].o = o[i * paso];
    }
    for (i = 0; i < n; i++) {
        double fd, wR;

        if (f[i].d < 0 || f[i].o < 0)
            continue;
        fd = (double)f[i].d;
        wR = (double)(f[i].o - aqui) * (double)(f[i].o - aqui);
        while (l >= 1) {
            const Punto *p1 = &f[g[l]], *p2 = &f[g[l - 1]];
            double a = (double)(p1->d - p2->d), b = fd - p1->d, c = a + b;
            double uR = (double)(p2->o - aqui) * (double)(p2->o - aqui), vR = (double)(p1->o - aqui) * (double)(p1->o - aqui);

            if (c * vR - b * uR - a * wR - a * b * c <= 0.0)
                break;
            --l;
        }
        g[++l] = i;
    }
    ultimo = l;
    if (ultimo < 0)
        return;
    l = 0;
    for (i = 0; i < n; i++) {
        const Punto *p = &f[g[l]];
        double d1 = (double)(p->d - i) * (double)(p->d - i) + (double)(p->o - aqui) * (double)(p->o - aqui);

        while (l < ultimo) {
            const Punto *q = &f[g[l + 1]];
            double d2 = (double)(q->d - i) * (double)(q->d - i) + (double)(q->o - aqui) * (double)(q->o - aqui);

            if (d1 <= d2)
                break;
            d1 = d2;
            ++l;
        }
        d[i * paso] = (int32_t)f[g[l]].d;
        o[i * paso] = (int32_t)f[g[l]].o;
    }
}

/* fy, fx: para cada punto, dónde está el cero más cercano de m (h x w). Sin ceros, lo mismo que SciPy no define: -1. 0 si falta memoria. */
FUERA int64_t cercanos(const uint8_t *m, int64_t h, int64_t w, int32_t *fy, int32_t *fx)
{
    const int64_t mayor = h > w ? h : w;
    Punto *f = malloc(mayor * sizeof *f);
    int64_t *g = malloc(mayor * sizeof *g), x, y;

    if (f == NULL || g == NULL) {
        free(f);
        free(g);
        return 0;
    }
    for (y = 0; y < h; y++)
        for (x = 0; x < w; x++) {
            fy[y * w + x] = m[y * w + x] ? -1 : (int32_t)y;
            fx[y * w + x] = m[y * w + x] ? -1 : (int32_t)x;
        }
    for (x = 0; x < w; x++)
        voronoi(fy + x, fx + x, h, w, x, f, g);
    for (y = 0; y < h; y++)
        voronoi(fx + y * w, fy + y * w, w, 1, y, f, g);
    free(f);
    free(g);
    return 1;
}

/* Las manchas de m unidas por los lados, numeradas desde 1 según aparecen de arriba abajo y de izquierda a derecha. Devuelve cuántas; -1 sin memoria. */
FUERA int64_t etiquetas(const uint8_t *m, int64_t h, int64_t w, int32_t *lab)
{
    int64_t *pila = malloc((h * w + 1) * sizeof *pila), i, n = 0;

    if (pila == NULL)
        return -1;
    for (i = 0; i < h * w; i++) {
        int64_t k = 0;

        if (!m[i] || lab[i])
            continue;
        lab[i] = (int32_t)++n;
        pila[k++] = i;
        while (k) {
            const int64_t p = pila[--k], x = p % w;
#define MIRA(si, q) if ((si) && m[q] && !lab[q]) { lab[q] = (int32_t)n; pila[k++] = q; }
            MIRA(x > 0, p - 1)
            MIRA(x < w - 1, p + 1)
            MIRA(p >= w, p - w)
            MIRA(p < (h - 1) * w, p + w)
        }
    }
    free(pila);
    return n;
}
