/* Pruebas del idioma (idioma.c): textos, formatos y trozos de letreros, con una carpeta data/idiomas/ inventada, sin nada del juego.
 * Uso: prueba_idioma */
#include <assert.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>

#include "battle/col_c.h"
#include "../../psp/idioma.h"
#include "../../psp/mods.h"

static char base[64];

void Registro(const char *formato, ...)
{
    (void)formato;
}

static u32 suma(const char *s)
{
    u32 h = 0x811C9DC5u;

    while (*s != 0)
        h = (h ^ (u8)*s++) * 0x01000193u;
    return h;
}

static void escribir(const char *nombre, const void *datos, u32 tam)
{
    char ruta[128];
    FILE *f;

    snprintf(ruta, sizeof ruta, "%sdata/idiomas/%s", base, nombre);
    f = fopen(ruta, "wb");
    assert(f != NULL && fwrite(datos, 1, tam, f) == tam);
    fclose(f);
}

/* texto.bin con `n` parejas inglés, español (Latin-1) */
static u32 textos(u8 *b, const char *const p[][2], u32 n)
{
    u32 *c = (u32 *)b, orden[16], i, j, o = 16 + 8 * n;

    for (i = 0; i < n; i++) {
        for (j = i; j > 0 && suma(p[orden[j - 1]][0]) > suma(p[i][0]); j--)
            orden[j] = orden[j - 1];
        orden[j] = i;
    }
    memcpy(b, "TXT1", 4);
    c[1] = n;
    c[3] = 0;
    for (i = 0; i < n; i++) {
        const u8 *t = (const u8 *)p[orden[i]][1];

        c[4 + i] = suma(p[orden[i]][0]);
        c[4 + n + i] = o;
        do {
            b[o] = *t;
            b[o + 1] = 0;
            o += 2;
        } while (*t++ != 0);
    }
    return c[2] = o;
}

static s32 dice(const u16 *t, const char *s)
{
    while (*t == (u8)*s && *s != 0)
        t++, s++;
    return *t == (u8)*s;
}

/* fuente.bin: dos letras nuevas, y el byte 0x80 es la segunda */
static void fuente(void)
{
    static u32 f[(320 + 256 * 24) / 4];
    static FontGlyph deljuego[] = { { 'A', 10 << 10, 20 << 10 } };
    static FontTex tex = { .tex0 = (u64)0x14 << 20 | (u64)9 << 26 | (u64)8 << 30 };
    static FontData datos = { .tex = &tex, .glyphs = deljuego, .glyphCount = 1, .lineHeight = 20 };
    static FontSlot huecos[FONT_SLOT_COUNT];
    const char *const t[][2] = { { "Hindi", "\xE9" }, { "Year", "A\xF1o" } };
    FontGlyph *g = (FontGlyph *)((u8 *)f + 288);
    u32 b[64], tam = textos((u8 *)b, t, 2);

    ((u16 *)b)[(b[4 + 2 + (suma("Hindi") > suma("Year"))]) / 2] = 0x928;
    escribir("es/texto.bin", b, tam);
    memcpy(f, "FNT1", 4);
    f[1] = sizeof f;
    f[2] = 2;
    f[3] = 24;
    f[4] = 288;
    f[5] = 320;
    f[6] = 20;
    ((u16 *)f)[16] = 0x928;
    g[0] = (FontGlyph){ 0x416, 5 | 12 << 10, 20 << 10 };
    g[1] = (FontGlyph){ 0x928, 17 | 13 << 10 | 0x8000, 20 << 10 };
    escribir("es/fuente.bin", f, sizeof f);
    huecos[0].data = huecos[1].data = &datos;
    Idioma_Fuente(huecos);
    Idioma_Poner(0);
    assert(huecos[2].data == NULL);
    Idioma_Poner(1);
    assert(huecos[2].data != NULL && huecos[2].data->lineHeight == 20 && huecos[2].data->glyphCount == 2);
    assert(huecos[2].data->glyphs[0].code == 0x416 && huecos[2].data->glyphs[1].u == g[1].u && huecos[1].data == &datos && datos.glyphCount == 1);
    assert(((u32)huecos[2].data->tex->pixelsPtr + 0x60) % 16 == 0 && (huecos[2].data->tex->tex0 >> 30 & 15) == 5 && (tex.tex0 >> 30 & 15) == 8);
    assert(Idioma_Letra(0x80) == 0x928 && Idioma_Letra('A') == 'A');
    assert(strcmp(Idioma_Formato("Hindi"), "\x80") == 0 && strcmp(Idioma_Formato("Year"), "Year") == 0);    /* la ñ no está en la tabla: el inglés */
    f[3] = 32;                                              /* más filas que bytes: no vale */
    escribir("es/fuente.bin", f, sizeof f);
    Idioma_Poner(0);
    Idioma_Poner(1);
    assert(Idioma_Actual() == 1 && huecos[2].data == NULL && Idioma_Letra(0x80) == 0x80);
    Idioma_Fuente(NULL);
}

int main(void)
{
    static const char *const P[][2] = { { "Sound", "Sonido" }, { "Room %s  -  %s", "Sala %s  -  %s" }, { "Delay: %d ms", "Retraso: %s ms" }, { "Year", "A\xF1o" } };
    static u32 memoria[256];
    u8 *b = (u8 *)memoria, a[64];
    u16 sonido[] = { 0xFEFF, 'S', 'o', 'u', 'n', 'd', 0 }, otro[] = { 'X', 'Y', 0 };
    u32 tam, dib[] = { 0, 64, 2, 0, 0, 3, 60, 4, 0, 0 };
    s32 clase, i;

    snprintf(base, sizeof base, "/tmp/bt3_idioma_XXXXXX");
    assert(mkdtemp(base) != NULL);
    strcat(base, "/");
    for (i = 0; i < 4; i++) {
        char ruta[128];

        snprintf(ruta, sizeof ruta, "%s%s", base, (const char *[]){ "data", "data/idiomas", "data/idiomas/es", "data/idiomas/es/menu" }[i]);
        assert(mkdir(ruta, 0755) == 0);
    }
    tam = textos(b, P, 4);
    escribir("es/texto.bin", b, tam);
    Mods_Iniciar(base);
    Idioma_Iniciar(base);
    assert(Idioma_Hay(0) && Idioma_Hay(1) && !Idioma_Hay(2) && !Idioma_Hay(-1) && !Idioma_Hay(IDIOMAS));

    /* en inglés, todo como está */
    clase = 0;
    assert(Idioma_Texto(sonido, &clase) == sonido && Idioma_Formato("Sound")[1] == 'o' && !Idioma_Dibujos("a01c1_s01.bin", a, 64));
    Idioma_Poner(2);                                        /* no está */
    assert(Idioma_Actual() == 0);

    Idioma_Poner(1);
    assert(Idioma_Actual() == 1);
    assert(dice(Idioma_Texto(sonido, &clase), "Sonido") && clase == 0);     /* con marca */
    assert(dice(Idioma_Texto(sonido + 1, &clase), "Sonido"));               /* y sin ella */
    clase = 1;
    assert(dice(Idioma_Texto("Year", &clase), "A\xF1o") && clase == 0);     /* de 8 bits a 16 */
    assert(Idioma_Texto(otro, &clase) == otro);
    clase = 2;                                              /* lo que no es un texto no se mira */
    assert(Idioma_Texto(sonido, &clase) == sonido && clase == 2);
    assert(strcmp(Idioma_Formato("Room %s  -  %s"), "Sala %s  -  %s") == 0 && strcmp(Idioma_Formato("Year"), "A\xF1o") == 0);
    assert(strcmp(Idioma_Formato("Delay: %d ms"), "Delay: %d ms") == 0);    /* huecos distintos: el inglés */

    /* sin fuente.bin, los bytes son Latin-1 */
    assert(Idioma_Letra(0xF1) == 0xF1 && Idioma_Letra('A') == 'A');
    fuente();

    /* letreros: dos trozos, y nada si el archivo no mide lo mismo */
    memcpy(dib, "DIB1", 4);
    memcpy(dib + 8, "abcdefg", 7);
    escribir("es/menu/a01c1_s01.dib", dib, 39);
    memset(a, '.', sizeof a);
    assert(Idioma_Dibujos("a01c1_s01.bin", a, 64) == 1 && memcmp(a, "abc.", 4) == 0 && memcmp(a + 59, ".defg", 5) == 0);
    memset(a, '.', sizeof a);
    assert(!Idioma_Dibujos("a01c1_s01.bin", a, 63) && a[0] == '.' && !Idioma_Dibujos("a01c2_s01.bin", a, 64) && !Idioma_Dibujos("a0004.bin", a, 64));
    dib[7] = 5;                                             /* se sale del archivo */
    escribir("es/menu/a01c1_s01.dib", dib, 39);
    memset(a, '.', sizeof a);
    Idioma_Dibujos("a01c1_s01.bin", a, 64);
    assert(a[60] == '.' && a[63] == '.');

    /* un texto.bin cortado o de otra cosa: el inglés */
    Idioma_Poner(0);
    escribir("es/texto.bin", b, tam - 2);
    Idioma_Poner(1);
    assert(Idioma_Actual() == 0);
    b[0] = 'X';
    escribir("es/texto.bin", b, tam);
    Idioma_Poner(1);
    clase = 0;
    assert(Idioma_Actual() == 0 && Idioma_Texto(sonido, &clase) == sonido);

    remove(strcat(strcpy((char *)b, base), "data/idiomas/es/menu/a01c1_s01.dib"));
    remove(strcat(strcpy((char *)b, base), "data/idiomas/es/texto.bin"));
    remove(strcat(strcpy((char *)b, base), "data/idiomas/es/fuente.bin"));
    for (i = 3; i >= 0; i--)
        remove(strcat(strcpy((char *)b, base), (const char *[]){ "data", "data/idiomas", "data/idiomas/es", "data/idiomas/es/menu" }[i]));
    remove(base);
    puts("idioma: bien");
    return 0;
}
