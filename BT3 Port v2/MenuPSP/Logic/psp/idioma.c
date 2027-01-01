#include "idioma.h"

#include <stdio.h>
#include <malloc.h>
#include <stdlib.h>
#include <string.h>

#include "battle/col_c.h"
#include "letreros.h"
#include "mods.h"
#include "programa.h"

/* texto.bin: "TXT1", u32 cuántos, u32 bytes, u32 0; las sumas de los textos ingleses, de menor a mayor; dónde empieza cada uno, en bytes desde el
 * principio; y los textos, en UTF-16 y acabados en 0. */
typedef struct {
    char magia[4];
    u32 cuantos, tam, cero;
    u32 suma[];
} Textos;

#define TEXTOS_MAX (1024 * 1024)

static const struct { const char *carpeta, *nombre; } LISTA[IDIOMAS] = {
    { "", "English" }, { "es", "Espa\xF1ol" }, { "pt", "Portugu\xEAs" }, { "de", "Deutsch" }, { "fr", "Fran\xE7" "ais" }, { "ru", "Russian" }, { "ja", "Japanese" }, { "hi", "Hindi" },
};

static char sBase[200];
static s32 sHay[IDIOMAS] = { 1 }, sActual;
static Textos *sTextos;

/* fuente.bin: las letras que las dos fuentes del juego no tienen, en una hoja como las suyas (512 de ancho, 4 bits, dos letras en cada índice), con los
 * píxeles en el orden de la PSP y sin paleta: usa la de la segunda del juego. */
typedef struct {
    char magia[4];
    u32 tam, glifos, filas, donde_glifos, donde_pixeles, alto, cero;
    u16 letra[128];                     /* las de los bytes 0x80 a 0xFF */
} Fuente;

enum { HUECO_FUENTE = 2, DATOS = 0x60 };        /* de gFontSlots: las del juego son 0 y 1; y lo que va delante de los píxeles (dib_ge.c) */
static FontSlot *sHuecos;
static Fuente *sFuente;
static FontData sFuenteDatos;
static FontTex sFuenteTex;

static FILE *abrir(s32 idioma)
{
    char ruta[256];

    snprintf(ruta, sizeof ruta, "%sdata/idiomas/%s/texto.bin", sBase, LISTA[idioma].carpeta);
    return fopen(ruta, "rb");
}

void Idioma_Iniciar(const char *base)
{
    FILE *f;
    s32 i;

    snprintf(sBase, sizeof sBase, "%s", base);
    for (i = 1; i < IDIOMAS; i++) {
        f = abrir(i);
        sHay[i] = f != NULL;
        if (f != NULL)
            fclose(f);
    }
}

s32 Idioma_Hay(s32 idioma)
{
    return idioma >= 0 && idioma < IDIOMAS && sHay[idioma];
}

u16 Idioma_Letra(u8 c)
{
    return c >= 0x80 && sFuente != NULL ? sFuente->letra[c - 0x80] : c;
}

/* Los que no están en Latin-1 van en texto.bin, como un texto más: solo se ven con su idioma puesto. */
const char *Idioma_Nombre(s32 idioma)
{
    return idioma == sActual ? Idioma_Formato(LISTA[idioma].nombre) : LISTA[idioma].nombre;
}

s32 Idioma_Actual(void)
{
    return sActual;
}

static s32 valen(const Textos *t, u32 tam)
{
    const u32 *donde = t->suma + t->cuantos;
    u32 i;

    if (memcmp(t->magia, "TXT1", 4) != 0 || t->tam != tam || t->cuantos == 0 || t->cuantos > tam / 8 || 16 + 8 * t->cuantos >= tam)
        return 0;
    for (i = 0; i < t->cuantos; i++)
        if (donde[i] % 2 != 0 || donde[i] < 16 + 8 * t->cuantos || donde[i] >= tam || (i > 0 && t->suma[i] <= t->suma[i - 1]))
            return 0;
    return ((const u16 *)t)[tam / 2 - 1] == 0;      /* el último acaba, y los demás antes que él */
}

static void quitar_fuente(void)
{
    if (sHuecos != NULL)
        sHuecos[HUECO_FUENTE].data = NULL;
    free(sFuente);
    sFuente = NULL;
}

static void cargar_fuente(const char *carpeta)
{
    char ruta[256];
    long tam = 0;
    s32 bien;
    FILE *f;

    snprintf(ruta, sizeof ruta, "%sdata/idiomas/%s/fuente.bin", sBase, carpeta);
    f = fopen(ruta, "rb");
    if (f == NULL)
        return;
    if (fseek(f, 0, SEEK_END) == 0)
        tam = ftell(f);
    if (tam >= (long)sizeof *sFuente && tam <= TEXTOS_MAX && fseek(f, 0, SEEK_SET) == 0 && (sFuente = memalign(64, tam)) != NULL) {
        bien = fread(sFuente, 1, tam, f) == (size_t)tam && memcmp(sFuente->magia, "FNT1", 4) == 0 && sFuente->tam == (u32)tam && sFuente->glifos <= 6000
            && sFuente->filas <= 512 && sFuente->donde_glifos >= sizeof *sFuente && sFuente->donde_glifos % 2 == 0
            && sFuente->donde_glifos + sizeof(FontGlyph) * sFuente->glifos <= sFuente->donde_pixeles && sFuente->donde_pixeles % 16 == 0
            && sFuente->donde_pixeles + 256 * sFuente->filas == (u32)tam;
        if (!bien) {
            free(sFuente);
            sFuente = NULL;
        }
    }
    fclose(f);
    Registro("idioma: fuente.bin, %d letras", sFuente != NULL ? (int)sFuente->glifos : -1);
}

void Idioma_Fuente(FontSlot *huecos)
{
    s32 alto = 3;

    sHuecos = huecos;
    if (huecos == NULL)
        return;
    huecos[HUECO_FUENTE].data = NULL;
    if (sFuente == NULL || sFuente->glifos == 0 || huecos[1].data == NULL)
        return;
    while ((1u << alto) < sFuente->filas)
        alto++;
    sFuenteTex = *huecos[1].data->tex;
    sFuenteTex.tex0 = (sFuenteTex.tex0 & ~((u64)0xFF << 26)) | (u64)9 << 26 | (u64)alto << 30;
    sFuenteTex.pixelsPtr = (s32)((u8 *)sFuente + sFuente->donde_pixeles) - DATOS;
    sFuenteDatos = *huecos[1].data;
    sFuenteDatos.tex = &sFuenteTex;
    sFuenteDatos.glyphs = (FontGlyph *)((u8 *)sFuente + sFuente->donde_glifos);
    sFuenteDatos.glyphCount = sFuente->glifos;
    huecos[HUECO_FUENTE] = huecos[1];
    huecos[HUECO_FUENTE].data = &sFuenteDatos;
}

void Idioma_Poner(s32 idioma)
{
    char carpeta[40] = "";
    FILE *f;
    long tam = 0;

    if (!Idioma_Hay(idioma))
        idioma = 0;
    if (idioma == sActual)
        return;
    free(sTextos);
    sTextos = NULL;
    quitar_fuente();
    sActual = 0;
    if (idioma != 0 && (f = abrir(idioma)) != NULL) {
        if (fseek(f, 0, SEEK_END) == 0)
            tam = ftell(f);
        if (tam > 32 && tam <= TEXTOS_MAX && tam % 2 == 0 && fseek(f, 0, SEEK_SET) == 0 && (sTextos = malloc(tam)) != NULL
            && (fread(sTextos, 1, tam, f) != (size_t)tam || !valen(sTextos, tam))) {
            free(sTextos);
            sTextos = NULL;
        }
        fclose(f);
        if (sTextos != NULL) {
            sActual = idioma;
            snprintf(carpeta, sizeof carpeta, "data/idiomas/%s", LISTA[idioma].carpeta);
            cargar_fuente(LISTA[idioma].carpeta);
            Idioma_Fuente(sHuecos);
        }
        Registro("idioma: %s, %s", LISTA[idioma].carpeta, sTextos != NULL ? "puesto" : "texto.bin no vale o no cabe");
    }
    Mods_Idioma(carpeta);
}

void *Idioma_Texto(void *str, s32 *clase)
{
    const u16 *ancho = str;
    const u8 *corto = str;
    u32 h = 0x811C9DC5u, c, a, b, m;

    if (sTextos == NULL || str == NULL || *clase > 1)
        return str;
    if (*clase == 0) {
        if (*ancho == 0xFEFF)
            ancho++;
        while ((c = *ancho++) != 0)
            h = (h ^ c) * 0x01000193u;
    } else {
        while ((c = *corto++) != 0)
            h = (h ^ c) * 0x01000193u;
    }
    for (a = 0, b = sTextos->cuantos; a < b;) {
        m = (a + b) / 2;
        if (sTextos->suma[m] < h)
            a = m + 1;
        else
            b = m;
    }
    if (a >= sTextos->cuantos || sTextos->suma[a] != h)
        return str;
    *clase = 0;
    return (u8 *)sTextos + sTextos->suma[sTextos->cuantos + a];
}

s32 Idioma_Dibujos(const char *nombre, u8 *datos, u32 tam)
{
    static u32 trozos[512][2];
    char ruta[256];
    u32 cab[4], i;
    s32 n = 0;
    FILE *f;

    if (sActual == 0 || strncmp(nombre, "a01", 3) != 0)
        return 0;
    snprintf(ruta, sizeof ruta, "%sdata/idiomas/%s/menu/%.*s.dib", sBase, LISTA[sActual].carpeta, (int)strcspn(nombre, "."), nombre);
    f = fopen(ruta, "rb");
    if (f == NULL)
        return 0;
    /* si el archivo no es el del disco (de otro tamaño), se queda como está */
    if (fread(cab, 1, sizeof cab, f) == sizeof cab && memcmp(cab, "DIB1", 4) == 0 && cab[1] == tam && cab[2] <= 512
        && fread(trozos, 8, cab[2], f) == cab[2])
        for (i = 0; i < cab[2]; i++, n = 1)
            if (trozos[i][0] > tam || trozos[i][1] > tam - trozos[i][0] || fread(datos + trozos[i][0], 1, trozos[i][1], f) != trozos[i][1])
                break;
    fclose(f);
    return n;
}

/* El hueco siguiente de un formato: su letra, 0 si no quedan. */
static char hueco(const char **p)
{
    while (**p != 0)
        if (*(*p)++ == '%') {
            if (**p == '%') {
                (*p)++;
                continue;
            }
            *p += strspn(*p, "0123456789.-+ ");
            return **p;
        }
    return 0;
}

const char *Idioma_Formato(const char *ingles)
{
    static char copia[8][64];
    static s32 turno;
    s32 clase = 1, n = 0, k;
    const u16 *t = Idioma_Texto((void *)ingles, &clase);
    const char *a = ingles, *b;
    char *r, c;

    if (clase != 0)
        return ingles;
    turno = (turno + 1) % 8;
    b = r = copia[turno];
    for (; *t != 0; t++) {
        for (k = *t < 0x80 ? *t : 0x80; k < 0x100 && Idioma_Letra(k) != *t; k++)
            ;
        if (k == 0x100 || n >= (s32)sizeof copia[0] - 1)
            return ingles;
        r[n++] = k;
    }
    r[n] = 0;
    do {
        c = hueco(&a);
        if (hueco(&b) != c)
            return ingles;
    } while (c != 0);
    return r;
}

/* ---- letras.bin (letreros.h) ---- */

const Letrero *Letras_Grupo(const Letras *l, s32 grupo)
{
    const Letrero *p = l->letrero;
    s32 i;

    for (i = 0; i < grupo; i++)
        p += l->cuantos[i];
    return p;
}

const u8 *Letras_Datos(const Letras *l)
{
    return (const u8 *)Letras_Grupo(l, LETRAS_GRUPOS);
}

Letras *Letras_Cargar(const s32 cuantos[LETRAS_GRUPOS])
{
    char ruta[256];
    Letras *l = NULL;
    FILE *f;
    long tam = 0;
    u32 n = 0;
    s32 i, bien;

    if (sActual == 0)
        return NULL;
    snprintf(ruta, sizeof ruta, "%sdata/idiomas/%s/letras.bin", sBase, LISTA[sActual].carpeta);
    f = fopen(ruta, "rb");
    if (f != NULL) {
        if (fseek(f, 0, SEEK_END) == 0)
            tam = ftell(f);
        if (tam > (long)sizeof *l && tam < TEXTOS_MAX && fseek(f, 0, SEEK_SET) == 0 && (l = malloc(tam)) != NULL) {
            bien = fread(l, 1, tam, f) == (size_t)tam && memcmp(l->magia, "LTR1", 4) == 0;
            for (i = 0; bien && i < LETRAS_GRUPOS; i++) {
                bien = l->cuantos[i] == (u32)cuantos[i];
                n += cuantos[i];
            }
            bien = bien && sizeof *l + n * sizeof(Letrero) + l->bytes + 1024 + (u32)l->titulo_ancho * l->titulo_alto == (u32)tam && l->titulo_ancho <= 512
                && l->titulo_alto <= 64;
            for (i = 0; bien && i < (s32)n; i++) {
                const Letrero *p = &l->letrero[i];

                bien = (p->textura == 1 || p->textura == 3) && p->ancho > 0 && p->x >= 0 && p->x + p->ancho <= 512 && p->y >= 0 && p->y <= 224 && p->datos >= 0
                    && (u32)p->datos + 32 * p->ancho <= l->bytes;
            }
            if (!bien) {
                free(l);
                l = NULL;
            }
        }
        fclose(f);
    }
    if (l == NULL)
        Registro("idioma: sin letras.bin, o no es de esta version");
    return l;
}
