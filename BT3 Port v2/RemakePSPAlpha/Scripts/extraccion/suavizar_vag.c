/* Suavizado de una muestra PS-ADPCM, para suavizar_banco.py: la decodifica, le pasa un filtro simétrico y la codifica otra vez en el mismo
 * sitio, con el mismo tamaño y los mismos flags. Lo compila suavizar_banco.py. */
#include <math.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

static const int F[5][2] = { { 0, 0 }, { 60, 0 }, { 115, -52 }, { 98, -55 }, { 122, -60 } };

static int recortar(int x) { return x < -32768 ? -32768 : x > 32767 ? 32767 : x; }

/* Como Logic/src/sonido/vag.rs: la historia guarda la muestra sin recortar. Devuelve el error al cuadrado contra `quiere`. */
static double probar(const float *quiere, int f, int d, int *s1, int *s2, uint8_t *nib, double tope)
{
    int a = *s1, b = *s2, i;
    double e = 0;
    const float inv = 1.0f / (4096 >> d);

    for (i = 0; i < 28; i++) {
        int p = (a * F[f][0] + b * F[f][1]) / 64, n, m;
        float q = (quiere[i] - p) * inv;       /* the step is a power of two: the same as dividing */

        n = (int)(q + (q < 0 ? -0.5f : 0.5f));
        n = n < -8 ? -8 : n > 7 ? 7 : n;
        m = ((n * 4096) >> d) + p;
        e += (double)(recortar(m) - quiere[i]) * (recortar(m) - quiere[i]);
        if (e >= tope || m > 60000 || m < -60000)
            return 1e30;
        nib[i] = n & 15;
        b = a;
        a = m;
    }
    *s1 = a;
    *s2 = b;
    return e;
}

/* Filtra `largo` bytes desde `v` con los `n` coeficientes (impar) de `h`. Devuelve cuántos marcos ha cambiado. `ruido` y `senal` suman el
 * error de la codificación y la energía, para comprobar la calidad. */
int suavizar(uint8_t *v, int largo, const float *h, int n, double *ruido, double *senal)
{
    int marcos = 0, bucle = -1, repite = 0, i, k, d, f, s1 = 0, s2 = 0, total, lado = n / 2;
    float *x, *y;

    for (i = 0; i + 16 <= largo; i += 16) {
        int fl = v[i + 1] & 7;

        if (fl == 7 || (v[i] >> 4) > 4)
            break;
        if (fl & 4)
            bucle = marcos;
        marcos++;
        if (fl & 1) {
            repite = fl >> 1 & 1;
            break;
        }
    }
    if (marcos == 0)
        return 0;
    if (repite && bucle < 0)
        bucle = 0;
    total = marcos * 28;
    x = malloc(total * sizeof *x);
    y = malloc(total * sizeof *y);
    for (i = 0; i < marcos; i++) {
        const uint8_t *m = v + i * 16;

        for (k = 0; k < 28; k++) {
            int c = k & 1 ? m[2 + k / 2] >> 4 : m[2 + k / 2] & 15, s;

            c = c > 7 ? c - 16 : c;
            s = ((c * 4096) >> (m[0] & 15)) + (s1 * F[m[0] >> 4][0] + s2 * F[m[0] >> 4][1]) / 64;
            x[i * 28 + k] = recortar(s);
            s2 = s1;
            s1 = s;
        }
    }
    for (i = 0; i < total; i++) {
        float s = 0;

        for (k = -lado; k <= lado; k++) {
            int j = i + k;

            /* tras el final, el bucle; fuera de la muestra, silencio */
            if (j >= total)
                j = repite ? bucle * 28 + (j - total) % (total - bucle * 28) : -1;
            if (j >= 0)
                s += h[k + lado] * x[j];
        }
        y[i] = s;
    }
    s1 = s2 = 0;
    for (i = 0; i < marcos; i++) {
        uint8_t *m = v + i * 16, nib[28], mejor[28] = { 0 };
        double e = 1e30;
        int mf = 0, md = 12, m1 = 0, m2 = 0, a, b, antes_f = m[0] >> 4, antes_d = m[0] & 15, tapa = repite && i == bucle ? 1 : 5;

        /* What the frame had before the filter is nearly always close to the best. Its error is only a ceiling (one step above, so that the first of
         * several equal ones still wins, as when starting from nothing): the others are given up sooner. The result is the same. */
        for (d = antes_d - 1; d <= antes_d + 1; d++)
            if (d >= 0 && d <= 12 && antes_f < tapa) {
                double t;

                a = s1;
                b = s2;
                t = probar(y + i * 28, antes_f, d, &a, &b, nib, e);
                if (t < e)
                    e = t;
            }
        if (e < 1e30)
            e = nextafter(e, 1e30);

        /* el principio del bucle se oye también viniendo del final: sin historia, para que salga igual las dos veces */
        for (f = 0; f < tapa; f++)
            for (d = 0; d <= 12; d++) {
                double t;

                a = s1;
                b = s2;
                t = probar(y + i * 28, f, d, &a, &b, nib, e);
                if (t < e) {
                    e = t;
                    mf = f;
                    md = d;
                    m1 = a;
                    m2 = b;
                    memcpy(mejor, nib, 28);
                }
            }
        m[0] = mf << 4 | md;
        for (k = 0; k < 14; k++)
            m[2 + k] = mejor[2 * k] | mejor[2 * k + 1] << 4;
        s1 = m1;
        s2 = m2;
        for (k = 0; k < 28; k++)
            *senal += (double)y[i * 28 + k] * y[i * 28 + k];
        *ruido += e < 1e30 ? e : 0;
    }
    free(x);
    free(y);
    return marcos;
}
