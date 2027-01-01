#include "rotulos.h"

#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <math.h>
#include <stdlib.h>
#include <string.h>

#include "lengua.h"

#define E ROTULOS_E
#define SERIES 2048             /* los sitios de gl.c: la serie dice el sitio y cuántas veces ha cambiado */
#define SITIO 1600              /* detrás de las texturas del juego */

typedef struct { Imagen im; s32 vuelta, vale; u32 *px; } Hueco;
static Hueco sEtiqueta[32][2], sBoton[16][2], sMensaje, sPagina;

/* ---- Letra ---- */

void Rotulo_Iniciar(const wchar_t *app)
{
    wchar_t t[1300];

    swprintf(t, 1300, L"%ls\\DejaVuSansCondensed-Bold.ttf", app);
    AddFontResourceExW(t, FR_PRIVATE, NULL);
}

static HFONT fuente(s32 tam, s32 titular)
{
    const s32 i = Lengua_Cual();
    const wchar_t *cara = i == ID_JA ? L"Yu Gothic UI" : i == ID_HI ? L"Nirmala UI" : titular ? L"DejaVu Sans Condensed" : L"Segoe UI";

    return CreateFontW(-tam, 0, 0, 0, titular ? FW_BOLD : FW_SEMIBOLD, 0, 0, 0, DEFAULT_CHARSET, 0, 0, ANTIALIASED_QUALITY, 0, cara);
}

/* Un lienzo negro donde escribir en blanco: lo claro es cuánto tapa la letra. */
typedef struct { HDC d; HBITMAP m; HGDIOBJ antes; u32 *px; s32 w, h; } Lienzo1;

static s32 abrir(Lienzo1 *l, s32 w, s32 h)
{
    BITMAPINFO b = { { sizeof b.bmiHeader, w, -h, 1, 32, BI_RGB } };

    l->w = w;
    l->h = h;
    l->d = CreateCompatibleDC(NULL);
    l->m = CreateDIBSection(l->d, &b, DIB_RGB_COLORS, (void **)&l->px, NULL, 0);
    if (l->m == NULL) {
        DeleteDC(l->d);
        return 0;
    }
    l->antes = SelectObject(l->d, l->m);
    memset(l->px, 0, w * h * 4);
    SetBkMode(l->d, TRANSPARENT);
    SetTextColor(l->d, RGB(255, 255, 255));
    return 1;
}

static void cerrar(Lienzo1 *l)
{
    SelectObject(l->d, l->antes);
    DeleteObject(l->m);
    DeleteDC(l->d);
}

static f32 *mascara(Lienzo1 *l)
{
    f32 *a = malloc(l->w * l->h * sizeof *a);
    s32 i;

    GdiFlush();
    for (i = 0; a != NULL && i < l->w * l->h; i++)
        a[i] = (l->px[i] >> 8 & 0xFF) / 255.0f;
    return a;
}

/* La letra engordada `r` píxeles, para su borde. */
static f32 *engordar(const f32 *a, s32 w, s32 h, f32 r)
{
    f32 *b = calloc(w * h, sizeof *b);
    const s32 n = (s32)ceilf(r);
    s32 x, y, i, j;

    for (y = 0; b != NULL && y < h; y++)
        for (x = 0; x < w; x++) {
            const f32 v = a[y * w + x];

            if (v <= 0.02f)
                continue;
            for (j = -n; j <= n; j++)
                for (i = -n; i <= n; i++) {
                    const f32 k = v * fmaxf(0, fminf(1, r + 0.5f - sqrtf(i * i + j * j)));

                    if (x + i >= 0 && x + i < w && y + j >= 0 && y + j < h && b[(y + j) * w + x + i] < k)
                        b[(y + j) * w + x + i] = k;
                }
        }
    return b;
}

static u32 rgba(const f32 c[3], f32 a)
{
    const s32 r = (s32)(c[0] + 0.5f), g = (s32)(c[1] + 0.5f), b = (s32)(c[2] + 0.5f), t = (s32)(fmaxf(0, fminf(1, a)) * 255 + 0.5f);

    return (u32)t << 24 | (u32)b << 16 | (u32)g << 8 | (u32)r;
}

/* `encima`, con su color, sobre lo que hay en q (alfa sin premultiplicar). */
static void sobre(u32 *q, const f32 c[3], f32 a)
{
    const f32 antes = (*q >> 24) / 255.0f, queda = a + antes * (1 - a);
    f32 s[3];
    s32 i;

    if (a <= 0 || queda <= 0)
        return;
    for (i = 0; i < 3; i++)
        s[i] = (c[i] * a + (*q >> 8 * i & 0xFF) * antes * (1 - a)) / queda;
    *q = rgba(s, queda);
}

typedef struct { f32 arriba[3], abajo[3], borde[3], grosor; } Estilo;
static const Estilo NORMAL = { { 232, 214, 240 }, { 196, 166, 214 }, { 112, 44, 122 }, 2.0f }, ENCENDIDA = { { 255, 240, 170 }, { 240, 150, 70 }, { 74, 30, 28 }, 2.4f };
static const Estilo BLANCA = { { 255, 255, 255 }, { 238, 244, 248 }, { 10, 40, 60 }, 0.9f }, DORADA = { { 255, 240, 170 }, { 250, 190, 90 }, { 60, 26, 20 }, 1.4f };

/* Lo escrito en el lienzo, a la imagen: sombra, borde y relleno de arriba (y0) abajo (y1). */
static void pintar(u32 *px, Lienzo1 *l, const Estilo *e, s32 y0, s32 y1)
{
    f32 *a = mascara(l), *b = a != NULL ? engordar(a, l->w, l->h, e->grosor * E) : NULL;
    s32 x, y, i;

    for (y = 0; b != NULL && y < l->h; y++)
        for (x = 0; x < l->w; x++) {
            const f32 t = fmaxf(0, fminf(1, (f32)(y - y0) / (y1 > y0 ? y1 - y0 : 1)));
            f32 c[3], negro[3];

            for (i = 0; i < 3; i++) {
                c[i] = e->arriba[i] + (e->abajo[i] - e->arriba[i]) * t;
                negro[i] = e->borde[i] * 0.6f;
            }
            if (x >= E && y >= E)
                sobre(&px[y * l->w + x], negro, b[(y - E) * l->w + x - E] * 0.5f);
            sobre(&px[y * l->w + x], e->borde, b[y * l->w + x]);
            sobre(&px[y * l->w + x], c, a[y * l->w + x]);
        }
    free(a);
    free(b);
}

static const Imagen *listo(Hueco *h, s32 sitio, u32 *px, s32 w, s32 alto)
{
    free(h->px);
    h->px = px;
    h->vuelta++;
    h->vale = 1;
    h->im = (Imagen){ w, alto, px, SITIO + sitio + (u32)h->vuelta * SERIES };
    return &h->im;
}

void Rotulo_Olvidar(void)
{
    s32 i;

    for (i = 0; i < 32; i++)
        sEtiqueta[i][0].vale = sEtiqueta[i][1].vale = 0;
    for (i = 0; i < 16; i++)
        sBoton[i][0].vale = sBoton[i][1].vale = 0;
    sMensaje.vale = sPagina.vale = 0;
}

/* ---- Lo que se pide ---- */

const Imagen *Rotulo_Etiqueta(s32 clave, const wchar_t *texto, s32 encendida)
{
    const s32 w = 512 * E, h = 32 * E, tope = 232 * E;      /* lo que cabe en la barra */
    Hueco *u = &sEtiqueta[clave & 31][encendida != 0];
    Lienzo1 l;
    HFONT f;
    TEXTMETRICW m;
    SIZE s;
    s32 tam = (encendida ? 22 : 19) * E;
    u32 *px;

    if (u->vale)
        return &u->im;
    px = calloc(w * h, 4);
    if (px == NULL || !abrir(&l, w, h)) {
        free(px);
        return NULL;
    }
    for (;;) {
        f = fuente(tam, 1);
        SelectObject(l.d, f);
        GetTextExtentPoint32W(l.d, texto, wcslen(texto), &s);
        if (s.cx <= tope || tam <= 10 * E)
            break;
        SelectObject(l.d, GetStockObject(SYSTEM_FONT));
        DeleteObject(f);
        tam -= 1;
    }
    GetTextMetricsW(l.d, &m);
    TextOutW(l.d, 7 * E, (h - m.tmHeight) / 2, texto, wcslen(texto));
    pintar(px, &l, encendida ? &ENCENDIDA : &NORMAL, (h - m.tmHeight) / 2 + m.tmAscent / 5, (h - m.tmHeight) / 2 + m.tmAscent);
    SelectObject(l.d, GetStockObject(SYSTEM_FONT));
    DeleteObject(f);
    cerrar(&l);
    return listo(u, (clave & 31) * 2 + (encendida != 0), px, w, h);
}

/* Cuánto tapa un rectángulo redondeado en el píxel x, y. */
static f32 redondo(f32 x, f32 y, f32 x0, f32 y0, f32 x1, f32 y1, f32 r)
{
    const f32 cx = fmaxf(x0 + r, fminf(x1 - r, x)), cy = fmaxf(y0 + r, fminf(y1 - r, y));

    return fmaxf(0, fminf(1, r + 0.5f - hypotf(x - cx, y - cy)));
}

const Imagen *Rotulo_Boton(s32 clave, const wchar_t *texto, s32 ancho, s32 alto, s32 encendido)
{
    const s32 w = ancho * E, h = alto * E;
    static const f32 FONDO[2][2][3] = { { { 60, 110, 190 }, { 20, 50, 120 } }, { { 255, 236, 150 }, { 240, 170, 60 } } };
    static const f32 LINEA[2][3] = { { 200, 225, 255 }, { 255, 255, 240 } };
    Hueco *u = &sBoton[clave & 15][encendido != 0];
    Lienzo1 l;
    HFONT f;
    TEXTMETRICW m;
    SIZE s;
    s32 tam = alto * E * 6 / 10, x, y, i;
    u32 *px;

    if (u->vale)
        return &u->im;
    px = calloc(w * h, 4);
    if (px == NULL || !abrir(&l, w, h)) {
        free(px);
        return NULL;
    }
    for (y = 0; y < h; y++)
        for (x = 0; x < w; x++) {
            const f32 r = h * 0.5f - 1, fuera = redondo(x, y, 1, 1, w - 2, h - 2, r), dentro = redondo(x, y, 1 + E, 1 + E, w - 2 - E, h - 2 - E, r - E);
            f32 c[3];

            for (i = 0; i < 3; i++)
                c[i] = FONDO[encendido != 0][0][i] + (FONDO[encendido != 0][1][i] - FONDO[encendido != 0][0][i]) * y / h;
            sobre(&px[y * w + x], LINEA[encendido != 0], fuera * 0.95f);
            sobre(&px[y * w + x], c, dentro);
        }
    for (;;) {
        f = fuente(tam, 1);
        SelectObject(l.d, f);
        GetTextExtentPoint32W(l.d, texto, wcslen(texto), &s);
        if (s.cx <= w - h * 3 / 4 || tam <= 6 * E)
            break;
        SelectObject(l.d, GetStockObject(SYSTEM_FONT));
        DeleteObject(f);
        tam -= 1;
    }
    GetTextMetricsW(l.d, &m);
    TextOutW(l.d, (w - s.cx) / 2, (h - m.tmHeight) / 2, texto, wcslen(texto));
    pintar(px, &l, encendido ? &(Estilo){ { 90, 30, 20 }, { 60, 16, 10 }, { 255, 240, 190 }, 0.8f } : &BLANCA, 0, h);
    SelectObject(l.d, GetStockObject(SYSTEM_FONT));
    DeleteObject(f);
    cerrar(&l);
    return listo(u, 100 + (clave & 15) * 2 + (encendido != 0), px, w, h);
}

const Imagen *Rotulo_Mensaje(const wchar_t *texto, s32 ancho, s32 alto)
{
    static wchar_t puesto[1300];
    const s32 w = ancho * E, h = alto * E, margen = 3 * E;
    Lienzo1 l;
    HFONT f;
    RECT r;
    s32 tam;
    u32 *px;

    if (sMensaje.vale && wcscmp(texto, puesto) == 0)
        return &sMensaje.im;
    wcsncpy(puesto, texto, 1299);
    px = calloc(w * h, 4);
    if (px == NULL || !abrir(&l, w, h)) {
        free(px);
        return NULL;
    }
    for (tam = 13 * E;; tam -= 1) {
        f = fuente(tam, 0);
        SelectObject(l.d, f);
        SetRect(&r, margen, 0, w - margen, 0);
        DrawTextW(l.d, puesto, -1, &r, DT_WORDBREAK | DT_NOPREFIX | DT_CALCRECT);
        if ((r.bottom <= h - margen && r.right <= w - margen) || tam <= 7 * E)
            break;
        SelectObject(l.d, GetStockObject(SYSTEM_FONT));
        DeleteObject(f);
    }
    OffsetRect(&r, 0, (h - r.bottom) / 2 > 0 ? (h - r.bottom) / 2 : 0);
    r.right = w - margen;
    DrawTextW(l.d, puesto, -1, &r, DT_WORDBREAK | DT_NOPREFIX);
    pintar(px, &l, &BLANCA, 0, h);
    SelectObject(l.d, GetStockObject(SYSTEM_FONT));
    DeleteObject(f);
    cerrar(&l);
    return listo(&sMensaje, 140, px, w, h);
}

const Imagen *Rotulo_Pagina(const wchar_t *titulo, const wchar_t *const *pasos, s32 n, const wchar_t *pie, s32 ancho, s32 alto, s32 alto_util)
{
    static const f32 ARRIBA[3] = { 14, 74, 104 }, ABAJO[3] = { 6, 30, 58 }, CLARO[3] = { 176, 216, 208 };
    const s32 w = ancho * E, h = alto * E, izq = 34 * E, der = w - 14 * E, y0 = 36 * E, util = alto_util * E;
    Lienzo1 l;
    HFONT f = NULL, g;
    RECT r;
    s32 tam, x, y, i, dibuja, total = 0, hueco = 0;
    u32 *px;

    if (sPagina.vale)
        return &sPagina.im;
    px = calloc(w * h, 4);
    if (px == NULL)
        return NULL;
    for (y = 0; y < h; y++)
        for (x = 0; x < w; x++) {
            f32 c[3];

            for (i = 0; i < 3; i++)
                c[i] = ARRIBA[i] + (ABAJO[i] - ARRIBA[i]) * y / h;
            sobre(&px[y * w + x], CLARO, redondo(x, y, 1, 1, w - 2, h - 2, 9 * E));
            sobre(&px[y * w + x], c, redondo(x, y, 1 + E, 1 + E, w - 2 - E, h - 2 - E, 8 * E));
            if (px[y * w + x] >> 24 > 246)
                px[y * w + x] = (px[y * w + x] & 0xFFFFFF) | 0xF6000000;
        }
    /* el título */
    if (abrir(&l, w, h)) {
        SIZE s;

        for (tam = 19 * E;; tam -= 1) {
            g = fuente(tam, 1);
            SelectObject(l.d, g);
            GetTextExtentPoint32W(l.d, titulo, wcslen(titulo), &s);
            if (s.cx <= w - 28 * E || tam <= 10 * E)
                break;
            SelectObject(l.d, GetStockObject(SYSTEM_FONT));
            DeleteObject(g);
        }
        TextOutW(l.d, 14 * E, 7 * E, titulo, wcslen(titulo));
        pintar(px, &l, &DORADA, 9 * E, 27 * E);
        SelectObject(l.d, GetStockObject(SYSTEM_FONT));
        DeleteObject(g);
        cerrar(&l);
    }
    /* los pasos, del tamaño mayor con el que caben todos */
    if (!abrir(&l, w, h))
        return listo(&sPagina, 141, px, w, h);
    for (tam = 13 * E, dibuja = 0;;) {
        if (!dibuja) {
            f = fuente(tam, 0);
            total = 0;
        }
        SelectObject(l.d, f);
        for (i = 0, y = y0; i < n; i++) {
            wchar_t num[4] = { (wchar_t)(L'1' + i), 0 };

            SetRect(&r, izq, y, der, y);
            DrawTextW(l.d, pasos[i], -1, &r, DT_WORDBREAK | DT_NOPREFIX | DT_CALCRECT);
            r.right = der;
            if (dibuja) {
                DrawTextW(l.d, pasos[i], -1, &r, DT_WORDBREAK | DT_NOPREFIX);
                TextOutW(l.d, 17 * E, y, num, 1);
            }
            total += r.bottom - r.top;
            y = r.bottom + hueco;
        }
        if (dibuja)
            break;
        if (total + (n - 1) * 3 * E <= util - y0 || tam <= 6 * E) {
            dibuja = 1;
            hueco = (util - y0 - total) / (n > 1 ? n - 1 : 1);
            hueco = hueco > 9 * E ? 9 * E : hueco < E ? E : hueco;
        } else {
            SelectObject(l.d, GetStockObject(SYSTEM_FONT));
            DeleteObject(f);
            tam -= 1;
        }
    }
    SelectObject(l.d, GetStockObject(SYSTEM_FONT));
    DeleteObject(f);
    /* el pie, pequeño */
    for (tam = 8 * E;; tam -= 1) {
        f = fuente(tam, 0);
        SelectObject(l.d, f);
        SetRect(&r, 14 * E, 0, der, 0);
        DrawTextW(l.d, pie, -1, &r, DT_SINGLELINE | DT_NOPREFIX | DT_CALCRECT);
        if (r.right <= der || tam <= 5 * E)
            break;
        SelectObject(l.d, GetStockObject(SYSTEM_FONT));
        DeleteObject(f);
    }
    TextOutW(l.d, 14 * E, h - 6 * E - r.bottom, pie, wcslen(pie));
    pintar(px, &l, &BLANCA, 0, h);
    SelectObject(l.d, GetStockObject(SYSTEM_FONT));
    DeleteObject(f);
    cerrar(&l);
    return listo(&sPagina, 141, px, w, h);
}
