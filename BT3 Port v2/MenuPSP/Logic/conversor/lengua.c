#include "lengua.h"

#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define MAXIMO 200

typedef struct { const char *en, *es; const wchar_t *w; } Texto;
/* una tabla por idioma; una vez leída no se suelta: otro hilo puede estar enseñando un texto suyo */
static struct { s32 n, leida; Texto t[MAXIMO]; } sTabla[IDIOMAS];
static volatile s32 sCual;
static wchar_t sCarpeta[1200];

static const struct { const wchar_t *codigo, *nombre; WORD windows; } LISTA[IDIOMAS] = {
    { L"en", L"English", LANG_ENGLISH }, { L"es", L"Español", LANG_SPANISH }, { L"pt", L"Português", LANG_PORTUGUESE },
    { L"ja", L"日本語", LANG_JAPANESE }, { L"de", L"Deutsch", LANG_GERMAN }, { L"fr", L"Français", LANG_FRENCH },
    { L"ru", L"Русский", LANG_RUSSIAN }, { L"hi", L"हिन्दी", LANG_HINDI },
};

static const wchar_t *ancho(const char *t)
{
    const int n = MultiByteToWideChar(CP_UTF8, 0, t, -1, NULL, 0);
    wchar_t *w = malloc((n + 1) * sizeof *w);

    if (w == NULL || MultiByteToWideChar(CP_UTF8, 0, t, -1, w, n) == 0)
        return L"";
    return w;
}

/* «\n» escrito pasa a ser un salto. En el sitio. */
static char *saltos(char *t)
{
    char *a = t, *b = t;

    for (; *a != 0; a++)
        if (a[0] == '\\' && a[1] == 'n') {
            *b++ = '\n';
            a++;
        } else {
            *b++ = *a;
        }
    *b = 0;
    return t;
}

/* Parejas de líneas: «> inglés» y «< traducción». */
static void leer(s32 cual)
{
    wchar_t ruta[1300];
    char *todo, *l, *sig, *en = NULL;
    FILE *f;
    long n;

    if (sTabla[cual].leida)
        return;
    sTabla[cual].leida = 1;
    if (cual == ID_EN)
        return;
    swprintf(ruta, 1300, L"%ls\\%ls.txt", sCarpeta, LISTA[cual].codigo);
    f = _wfopen(ruta, L"rb");
    if (f == NULL)
        return;
    fseek(f, 0, SEEK_END);
    n = ftell(f);
    fseek(f, 0, SEEK_SET);
    todo = calloc(n + 2, 1);
    if (todo != NULL)
        fread(todo, 1, n, f);
    fclose(f);
    for (l = todo; l != NULL && *l != 0; l = sig) {
        sig = strchr(l, '\n');
        if (sig != NULL)
            *sig++ = 0;
        l[strcspn(l, "\r")] = 0;
        if (strncmp(l, "> ", 2) == 0) {
            en = saltos(l + 2);
        } else if (strncmp(l, "< ", 2) == 0 && en != NULL && sTabla[cual].n < MAXIMO) {
            Texto *t = &sTabla[cual].t[sTabla[cual].n];

            t->en = en;
            t->es = saltos(l + 2);
            t->w = ancho(t->es);
            sTabla[cual].n++;
            en = NULL;
        }
    }
}

void Lengua_Poner(s32 cual)
{
    leer(cual);
    __sync_synchronize();
    sCual = cual;
}

void Lengua_Iniciar(const wchar_t *carpeta, const wchar_t *codigo)
{
    const WORD w = PRIMARYLANGID(GetUserDefaultUILanguage());
    s32 i, cual = ID_EN;

    wcsncpy(sCarpeta, carpeta, 1199);
    for (i = 0; i < IDIOMAS; i++)
        if (codigo[0] != 0 ? wcscmp(codigo, LISTA[i].codigo) == 0 : LISTA[i].windows == w)
            cual = i;
    Lengua_Poner(cual);
}

s32 Lengua_Cual(void)
{
    return sCual;
}

const wchar_t *Lengua_Codigo(s32 cual)
{
    return LISTA[cual].codigo;
}

const wchar_t *Lengua_Nombre(s32 cual)
{
    return LISTA[cual].nombre;
}

static const Texto *buscar(const char *en)
{
    const s32 c = sCual;
    s32 i;

    for (i = 0; i < sTabla[c].n; i++)
        if (strcmp(sTabla[c].t[i].en, en) == 0)
            return &sTabla[c].t[i];
    return NULL;
}

const char *T(const char *en)
{
    const Texto *t = buscar(en);

    return t != NULL ? t->es : en;
}

const wchar_t *TW(const char *en)
{
    static struct { const char *en; const wchar_t *w; } sIngles[MAXIMO];
    static volatile LONG n;
    const Texto *t = buscar(en);
    const wchar_t *w;
    LONG i;

    if (t != NULL)
        return t->w;
    for (i = 0; i < n && i < MAXIMO; i++)
        if (sIngles[i].en == en && sIngles[i].w != NULL)
            return sIngles[i].w;
    w = ancho(en);
    i = InterlockedIncrement(&n) - 1;
    if (i < MAXIMO) {
        sIngles[i].w = w;
        sIngles[i].en = en;
    } else {
        InterlockedDecrement(&n);
    }
    return w;
}
