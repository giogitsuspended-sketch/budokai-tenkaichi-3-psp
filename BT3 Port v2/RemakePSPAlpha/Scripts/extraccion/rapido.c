/* Las dos cuentas más lentas de los exportadores de escenarios, en C: objetos_mapa._pintar y tapas_mapa.cubre. Mismas operaciones y en el mismo
   orden que la versión de numpy: el resultado es el mismo hasta el último bit (compilar sin -ffast-math y con -ffp-contract=off).
   Escrito por Claude. */
#include <math.h>
#include <stdint.h>

static int64_t resto(int64_t a, int64_t n) { a %= n; return a < 0 ? a + n : a; }

/* v: 3 vértices de (px, py, profundidad, s, t, r, g, b) */
void pintar(const double *v, const uint8_t *ix, const uint8_t *pal, int64_t w, int64_t h, int64_t i0, int64_t i1, int64_t j0, int64_t j1,
            double area, int64_t tam_x, double *prof, double *col) {
    const double *a = v, *b = v + 8, *q = v + 16;
    for (int64_t j = j0; j <= j1; j++) {
        double py = (double)j + 0.5;
        for (int64_t i = i0; i <= i1; i++) {
            double px = (double)i + 0.5;
            double wa = ((b[0] - px) * (q[1] - py) - (b[1] - py) * (q[0] - px)) / area;
            double wb = ((q[0] - px) * (a[1] - py) - (q[1] - py) * (a[0] - px)) / area;
            double wc = 1.0 - wa - wb;
            if (!(wa >= 0 && wb >= 0 && wc >= 0)) continue;
            double z = wa * a[2] + wb * b[2] + wc * q[2], *pp = prof + j * tam_x + i;
            if (!(z > *pp)) continue;
            double s = wa * a[3] + wb * b[3] + wc * q[3], t = wa * a[4] + wb * b[4] + wc * q[4];
            int64_t y = resto((int64_t)floor(t * (double)h), h), x = resto((int64_t)floor(s * (double)w), w);
            const uint8_t *c = pal + 4 * ix[y * w + x];
            if (c[3] < 254) continue;
            *pp = z;
            double *o = col + 4 * (j * tam_x + i);
            for (int k = 0; k < 3; k++) {
                double lum = (wa * a[5 + k] + wb * b[5 + k] + wc * q[5 + k]) / 128.0, l = (double)c[k] * lum;
                o[k] = l < 255.0 ? l : 255.0;
            }
            o[3] = 255.0;
        }
    }
}

/* t: seis números por triángulo (ax az bx bz cx cz) */
void cubre(const double *t, int64_t n, const double *x, const double *z, int64_t m, double lo_x, double hi_x, double lo_z, double hi_z, uint8_t *r) {
    for (int64_t k = 0; k < n; k++, t += 6) {
        double ax = t[0], az = t[1], bx = t[2], bz = t[3], cx = t[4], cz = t[5];
        if (fmax(fmax(ax, bx), cx) < lo_x || fmin(fmin(ax, bx), cx) > hi_x || fmax(fmax(az, bz), cz) < lo_z || fmin(fmin(az, bz), cz) > hi_z) continue;
        double ar = (bx - ax) * (cz - az) - (bz - az) * (cx - ax);
        if (fabs(ar) < 1e-6) continue;
        for (int64_t i = 0; i < m; i++) {
            if (r[i]) continue;
            double wa = ((bx - x[i]) * (cz - z[i]) - (bz - z[i]) * (cx - x[i])) / ar;
            double wb = ((cx - x[i]) * (az - z[i]) - (cz - z[i]) * (ax - x[i])) / ar;
            r[i] = wa >= -1e-9 && wb >= -1e-9 && 1.0 - wa - wb >= -1e-9;
        }
    }
}

/* Rayos contra triángulos (export_psp_impostores_ciudad.Malla): u, v y t de cada par, con t = infinito si no lo toca.
   e1, e2, p0: triángulos; o, d: rayos; m triángulos, n rayos */
void rayos(const double *o, const double *d, int64_t n, const double *p0, const double *e1, const double *e2, int64_t m, double *u, double *v, double *t) {
    for (int64_t i = 0; i < n; i++, o += 3, d += 3)
        for (int64_t k = 0; k < m; k++, u++, v++, t++) {
            const double *a = e1 + 3 * k, *b = e2 + 3 * k, *c = p0 + 3 * k;
            double p[3] = {d[1] * b[2] - d[2] * b[1], d[2] * b[0] - d[0] * b[2], d[0] * b[1] - d[1] * b[0]};
            double det = a[0] * p[0] + a[1] * p[1] + a[2] * p[2];
            if (fabs(det) < 1e-9) det = 1e-9;
            double s[3] = {o[0] - c[0], o[1] - c[1], o[2] - c[2]};
            *u = (s[0] * p[0] + s[1] * p[1] + s[2] * p[2]) / det;
            double q[3] = {s[1] * a[2] - s[2] * a[1], s[2] * a[0] - s[0] * a[2], s[0] * a[1] - s[1] * a[0]};
            *v = (d[0] * q[0] + d[1] * q[1] + d[2] * q[2]) / det;
            double w = (b[0] * q[0] + b[1] * q[1] + b[2] * q[2]) / det;
            *t = *u >= -1e-6 && *v >= -1e-6 && *u + *v <= 1 + 1e-6 && w > 0 ? w : INFINITY;
        }
}

/* El más cercano de m puntos b a cada uno de los n puntos a (de 3 números): su número y la distancia al cuadrado. A igualdad, el primero */
void cercano(const double *a, int64_t n, const double *b, int64_t m, int64_t *cual, double *dist) {
    for (int64_t i = 0; i < n; i++, a += 3) {
        double mejor = INFINITY;
        int64_t k = 0;
        for (int64_t j = 0; j < m; j++) {
            double x = a[0] - b[3 * j], y = a[1] - b[3 * j + 1], z = a[2] - b[3 * j + 2], s = x * x + y * y + z * z;
            if (s < mejor) mejor = s, k = j;
        }
        if (cual) cual[i] = k;
        if (dist) dist[i] = mejor;
    }
}

/* Lo mismo con colores RGBA enteros (mipmaps_psp.mipmaps) */
void cercano4(const int64_t *a, int64_t n, const int64_t *b, int64_t m, int64_t *cual) {
    for (int64_t i = 0; i < n; i++, a += 4) {
        int64_t mejor = INT64_MAX, k = 0;
        for (int64_t j = 0; j < m; j++) {
            int64_t s = 0;
            for (int c = 0; c < 4; c++) { int64_t x = a[c] - b[4 * j + c]; s += x * x; }
            if (s < mejor) mejor = s, k = j;
        }
        cual[i] = k;
    }
}

/* Una vista de reducir_malla.visibles: q, n triángulos de 3 vértices ya proyectados (x, y, profundidad); z y quien, de lado x lado */
void vista(const double *q, int64_t n, int64_t lado, double margen, double *z, int64_t *quien) {
    for (int64_t t = 0; t < n; t++, q += 9) {
        const double *a = q, *b = q + 3, *e = q + 6;
        double ar = (b[0] - a[0]) * (e[1] - a[1]) - (b[1] - a[1]) * (e[0] - a[0]);
        if (fabs(ar) < 1e-9) continue;
        int64_t i0 = (int64_t)fmin(fmin(a[0], b[0]), e[0]), i1 = (int64_t)fmax(fmax(a[0], b[0]), e[0]);
        int64_t j0 = (int64_t)fmin(fmin(a[1], b[1]), e[1]), j1 = (int64_t)fmax(fmax(a[1], b[1]), e[1]);
        if (i0 < 0) i0 = 0;
        if (j0 < 0) j0 = 0;
        if (i1 > lado - 1) i1 = lado - 1;
        if (j1 > lado - 1) j1 = lado - 1;
        for (int64_t j = j0; j <= j1; j++)
            for (int64_t i = i0; i <= i1; i++) {
                double px = (double)i + 0.5, py = (double)j + 0.5, *v = z + j * lado + i;
                double wa = ((b[0] - px) * (e[1] - py) - (b[1] - py) * (e[0] - px)) / ar;
                double wb = ((e[0] - px) * (a[1] - py) - (e[1] - py) * (a[0] - px)) / ar;
                double wc = 1.0 - wa - wb, pz = wa * a[2] + wb * b[2] + wc * e[2];
                if (wa >= -.02 && wb >= -.02 && wc >= -.02 && pz > *v + margen) *v = pz, quien[j * lado + i] = t;
            }
    }
}

/* hornear_templo.BVHTree.ray_cast: de los n triángulos de la lista i, el primero que toca el rayo antes de `lejos`: su sitio en la lista, o -1 */
int64_t un_rayo(const double *o, const double *d, const double *p0, const double *e1, const double *e2, const int64_t *i, int64_t n, double lejos, double *cuanto) {
    double mejor = INFINITY;
    int64_t cual = -1;
    for (int64_t k = 0; k < n; k++) {
        const double *a = e1 + 3 * i[k], *b = e2 + 3 * i[k], *c = p0 + 3 * i[k];
        double s[3] = {o[0] - c[0], o[1] - c[1], o[2] - c[2]};
        double p[3] = {d[1] * b[2] - d[2] * b[1], d[2] * b[0] - d[0] * b[2], d[0] * b[1] - d[1] * b[0]};
        double det = a[0] * p[0] + a[1] * p[1] + a[2] * p[2];
        double u = (s[0] * p[0] + s[1] * p[1] + s[2] * p[2]) / det;
        double q[3] = {s[1] * a[2] - s[2] * a[1], s[2] * a[0] - s[0] * a[2], s[0] * a[1] - s[1] * a[0]};
        double v = (d[0] * q[0] + d[1] * q[1] + d[2] * q[2]) / det;
        double t = (b[0] * q[0] + b[1] * q[1] + b[2] * q[2]) / det;
        if (u >= -1e-7 && v >= -1e-7 && u + v <= 1 + 1e-7 && t >= 0 && t <= lejos && t < mejor) mejor = t, cual = k;
    }
    *cuanto = mejor;
    return cual;
}

/* export_psp_cupula.paleta_fina: Floyd-Steinberg error diffusion with the exact colour. im: h x w x 3 doubles; pal: m x 3 floats;
   e: (h + 1) x (w + 2) x 3 floats, zeroed; ix: h x w */
void tramar(const double *im, int64_t w, int64_t h, const float *pal, int64_t m, float *e, uint8_t *ix) {
    int64_t f = (w + 2) * 3;
    for (int64_t y = 0; y < h; y++)
        for (int64_t x = 0; x < w; x++) {
            const double *p = im + (y * w + x) * 3;
            float *a = e + y * f + x * 3, *b = a + f;
            double c[3], mejor = INFINITY;
            int64_t k = 0;
            for (int i = 0; i < 3; i++) c[i] = p[i] + (double)a[3 + i];
            for (int64_t j = 0; j < m; j++) {
                double d0 = (double)pal[3 * j] - c[0], d1 = (double)pal[3 * j + 1] - c[1], d2 = (double)pal[3 * j + 2] - c[2];
                double s = d0 * d0 + d1 * d1 + d2 * d2;
                if (s < mejor) mejor = s, k = j;
            }
            ix[y * w + x] = (uint8_t)k;
            for (int i = 0; i < 3; i++) {
                double q = ((double)pal[3 * k + i] - c[i]) * (-0.6 / 16);
                a[6 + i] = (float)((double)a[6 + i] + q * 7);
                b[i] = (float)((double)b[i] + q * 3);
                b[3 + i] = (float)((double)b[3 + i] + q * 5);
                b[6 + i] = (float)((double)b[6 + i] + q);
            }
        }
}
