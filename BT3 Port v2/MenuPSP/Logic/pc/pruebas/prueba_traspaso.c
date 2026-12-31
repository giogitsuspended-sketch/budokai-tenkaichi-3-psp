/* Pruebas del archivo de traspaso. Escribe sus archivos junto al ejecutable, y comprueba que Docs/TRASPASO.md dice lo mismo que la
 * cabecera. Con --tabla escribe la tabla de campos de ese documento. */
#include <assert.h>
#include <stdio.h>
#include <string.h>

#include "../../comun/traspaso.h"

/* tamaños: los del original */
_Static_assert(sizeof(((Traspaso *)0)->configuracion) == 0x5A8, "");
_Static_assert(sizeof(((Traspaso *)0)->cola) == 0x1390, "");
_Static_assert(sizeof(((Traspaso *)0)->progreso) == 0x7FC, "");
_Static_assert(sizeof(((Traspaso *)0)->partida) == 0x4000, "");
_Static_assert(sizeof(((Traspaso *)0)->azar) == 624 * 4, "");
_Static_assert(sizeof(((Traspaso *)0)->resultado) == 0x48, "");
_Static_assert(sizeof(((Traspaso *)0)->eventos) == 0x70, "");

static Traspaso a, b;           /* 27 KB cada uno: fuera de la pila */
static char r[512];             /* archivo de pruebas */

static void rellenar(Traspaso *t)
{
    uint8_t *p = (uint8_t *)t;
    size_t i;

    for (i = 0; i < sizeof *t; i++)
        p[i] = (uint8_t)(i * 7 + (i >> 8));
    t->repeticion_tam = 0;
}

/* Deja en r un traspaso válido. */
static void escribir_valido(void)
{
    rellenar(&a);
    assert(Traspaso_Escribir(r, &a) == TR_OK);
}

/* Sustituye el contenido de r por los primeros n bytes de t. */
static void volcar(const Traspaso *t, size_t n)
{
    FILE *f = fopen(r, "wb");

    assert(f);
    assert(fwrite(t, 1, n, f) == n);
    assert(!fclose(f));
}

static void ida_y_vuelta(void)
{
    char tmp[520];

    remove(r);
    /* suma es el CRC-32 habitual (valor de zlib.crc32 sobre 27592 ceros) */
    memset(&a, 0, sizeof a);
    assert(Traspaso_Escribir(r, &a) == TR_OK);
    assert(!memcmp(a.magia, "BT3T", 4) && a.version == TRASPASO_VERSION && a.tam == sizeof a);
    assert(a.suma == 0xa4b685bcu);

    /* la segunda escritura sustituye a la anterior y no deja el temporal */
    escribir_valido();
    memset(&b, 0, sizeof b);
    assert(Traspaso_Leer(r, &b) == TR_OK && !memcmp(&a, &b, sizeof a));
    snprintf(tmp, sizeof tmp, "%s.tmp", r);
    assert(!fopen(tmp, "rb"));

    assert(Traspaso_Escribir("no_hay_carpeta/t.bin", &a) == TR_ESCRITURA);
}

static void no_existe(void)
{
    assert(Traspaso_Leer("no_hay.bin", &b) == TR_NO_EXISTE);
}

static void truncado_a_100(void)
{
    escribir_valido();
    volcar(&a, 100);
    assert(Traspaso_Leer(r, &b) == TR_CORTO);
    volcar(&a, sizeof a - 1);
    assert(Traspaso_Leer(r, &b) == TR_CORTO);
    volcar(&a, 0);
    assert(Traspaso_Leer(r, &b) == TR_CORTO);
}

static void byte_cambiado(void)
{
    /* primer y último byte cubiertos por la suma, y uno de en medio */
    static const size_t donde[] = { offsetof(Traspaso, sentido), offsetof(Traspaso, partida), offsetof(Traspaso, repeticion_tam),
                                    sizeof(Traspaso) - 1 };
    size_t i;

    for (i = 0; i < sizeof donde / sizeof donde[0]; i++) {
        escribir_valido();
        ((uint8_t *)&a)[donde[i]] ^= 1;
        volcar(&a, sizeof a);
        assert(Traspaso_Leer(r, &b) == TR_SUMA);
    }
    escribir_valido();
    a.magia[0] = 'X';
    volcar(&a, sizeof a);
    assert(Traspaso_Leer(r, &b) == TR_MAGIA);
}

static void version_2(void)
{
    escribir_valido();
    a.version = 2;
    volcar(&a, sizeof a);
    assert(Traspaso_Leer(r, &b) == TR_VERSION);
    /* otra versión puede medir menos: sigue siendo TR_VERSION */
    volcar(&a, 100);
    assert(Traspaso_Leer(r, &b) == TR_VERSION);
}

/* Aún no hay repeticiones: un traspaso que diga traer una no se acepta, aunque su suma esté bien. */
static void repeticion(void)
{
    static const uint32_t tamanos[] = { 2, 0x1ABA8, 0xFFFFFFFFu };
    size_t i;

    for (i = 0; i < sizeof tamanos / sizeof tamanos[0]; i++) {
        rellenar(&a);
        a.repeticion_tam = tamanos[i];
        assert(Traspaso_Escribir(r, &a) == TR_OK);
        assert(Traspaso_Leer(r, &b) == TR_REPETICION);
    }
}

/* Los 12 bytes de punteros del miembro a cero y el resto intacto. */
static void comprobar_miembro(const uint8_t *antes, const uint8_t *despues, size_t base)
{
    static const uint8_t cero[12];

    assert(!memcmp(despues + base + 0x58, cero, 12));
    assert(despues[base + 0x57] == antes[base + 0x57]);
    assert(despues[base + 0x64] == antes[base + 0x64]);
}

static void limpiar_punteros(void)
{
    static const uint8_t cero[12];
    size_t lado, m, i, cambiados = 0;

    rellenar(&a);
    b = a;
    Traspaso_LimpiarPunteros(&b);
    /* miembros en configuracion + 0xC0 + lado*0x270 + 4 + m*0x64; en cola + 8 + m*0x64 */
    for (lado = 0; lado < 2; lado++)
        for (m = 0; m < 5; m++)
            comprobar_miembro(a.configuracion, b.configuracion, 0xC0 + lado * 0x270 + 4 + m * 0x64);
    for (m = 0; m < 50; m++)
        comprobar_miembro(a.cola, b.cola, 8 + m * 0x64);
    /* gProgress: los búferes de la pantalla de carga; BattleEvents: el guion cargado */
    assert(!memcmp(b.progreso + 0x08, cero, 12) && b.progreso[0x07] == a.progreso[0x07] && b.progreso[0x14] == a.progreso[0x14]);
    assert(!memcmp(b.eventos, cero, 8) && b.eventos[0x08] == a.eventos[0x08]);
    /* nada más cambia: como mucho 12 bytes en cada uno de los 60 miembros, 12 en gProgress y 8 en BattleEvents */
    for (i = 0; i < sizeof a; i++)
        cambiados += ((uint8_t *)&a)[i] != ((uint8_t *)&b)[i];
    assert(cambiados <= 60 * 12 + 12 + 8);
}

/* ---- Docs/TRASPASO.md ---- */

#define CAMPO(nombre) { #nombre, offsetof(Traspaso, nombre), sizeof(((Traspaso *)0)->nombre) }
static const struct { const char *nombre; size_t pos, tam; } CAMPOS[] = {
    CAMPO(magia), CAMPO(version), CAMPO(tam), CAMPO(suma), CAMPO(sentido), CAMPO(vuelta), CAMPO(tic), CAMPO(configuracion),
    CAMPO(cola), CAMPO(progreso), CAMPO(partida), CAMPO(azar), CAMPO(azar_indice), CAMPO(resultado), CAMPO(eventos),
    CAMPO(repeticion_tam), CAMPO(reservado),
};
#define N_CAMPOS (sizeof CAMPOS / sizeof CAMPOS[0])

/* El principio de la fila de un campo: lo que sigue, para qué sirve, se escribe a mano. */
static void fila(char *s, size_t cabe, size_t i)
{
    snprintf(s, cabe, "| `%s` | 0x%04X | 0x%X | %u |", CAMPOS[i].nombre, (unsigned)CAMPOS[i].pos, (unsigned)CAMPOS[i].tam,
             (unsigned)CAMPOS[i].tam);
}

static void documento(const char *programa)
{
    static char texto[40000];
    const char *barra = strrchr(programa, '/'), *antes = texto, *sitio;
    char s[600];
    size_t i, fin = 0;
    FILE *f;

    /* el ejecutable está en Logic/salida/pc/ */
    snprintf(s, sizeof s, "%.*s/../../../Docs/TRASPASO.md", barra ? (int)(barra - programa) : 1, barra ? programa : ".");
    f = fopen(s, "rb");
    assert(f);
    assert(fread(texto, 1, sizeof texto - 1, f) > 0 && feof(f));
    fclose(f);

    for (i = 0; i < N_CAMPOS; i++) {
        assert(CAMPOS[i].pos == fin);       /* sin huecos ni campos olvidados */
        fin += CAMPOS[i].tam;
        fila(s, sizeof s, i);
        sitio = strstr(antes, s);
        if (sitio == NULL) {
            fprintf(stderr, "Docs/TRASPASO.md: falta, o no está en su orden: %s\n", s);
            assert(!"documento");
        }
        antes = sitio;
    }
    assert(fin == sizeof(Traspaso));
    snprintf(s, sizeof s, "%u bytes (0x%X)", (unsigned)sizeof(Traspaso), (unsigned)sizeof(Traspaso));
    assert(strstr(texto, s));
    snprintf(s, sizeof s, "`version` = %d", TRASPASO_VERSION);
    assert(strstr(texto, s));
    /* el ejemplo de la suma es el de ida_y_vuelta */
    snprintf(s, sizeof s, "%u bytes a cero", (unsigned)(sizeof(Traspaso) - offsetof(Traspaso, sentido)));
    assert(strstr(texto, s) && strstr(texto, "0xA4B685BC"));
}

int main(int argc, char **argv)
{
    char s[200];
    size_t i;

    if (argc > 1 && strcmp(argv[1], "--tabla") == 0) {
        for (i = 0; i < N_CAMPOS; i++) {
            fila(s, sizeof s, i);
            puts(s);
        }
        return 0;
    }
    snprintf(r, sizeof r, "%s.bin", argv[0]);

    ida_y_vuelta();
    no_existe();
    truncado_a_100();
    byte_cambiado();
    version_2();
    repeticion();
    limpiar_punteros();
    documento(argv[0]);

    remove(r);
    puts("8 pruebas OK");
    return 0;
}
