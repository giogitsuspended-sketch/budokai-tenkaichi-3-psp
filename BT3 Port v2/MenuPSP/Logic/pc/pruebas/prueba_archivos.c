/* Pruebas de la carga de archivos. Leen BT3Assets/psp/assets/menu (sin tocarlo) y hacen las copias cortadas o
 * dañadas en una carpeta junto al ejecutable.
 *
 * archivos.c se incluye aquí, con la apertura, la lectura y el cierre cambiados por los de abajo, que hacen de tarjeta que no
 * responde. */
#include <assert.h>
#include <errno.h>
#include <setjmp.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>

#include "../../comun/traspaso.h"    /* junto a las cabeceras del juego: los tipos no deben chocar */
#include "sys/heap.h"

void Registro(const char *formato, ...)      /* la pide idioma.c */
{
    (void)formato;
}

static s32 fallan_abrir, error_abrir;       /* cuántas aperturas fallan aún, y con qué errno */
static s32 lecturas_buenas, fallan_leer;    /* cuántas lecturas van bien antes de que fallen las siguientes */
static s32 abiertos;

static FILE *abrir_tarjeta(const char *ruta, const char *modo)
{
    FILE *f = NULL;

    if (fallan_abrir > 0) {
        fallan_abrir--;
        errno = error_abrir;
    } else {
        f = fopen(ruta, modo);
    }
    abiertos += f != NULL;
    return f;
}

static size_t leer_tarjeta(void *p, size_t tam, size_t n, FILE *f)
{
    if (fallan_leer > 0 && lecturas_buenas-- <= 0) {
        fallan_leer--;
        return 0;
    }
    return fread(p, tam, n, f);
}

static int cerrar_tarjeta(FILE *f)
{
    abiertos--;
    return fclose(f);
}

#define fopen abrir_tarjeta
#define fread leer_tarjeta
#define fclose cerrar_tarjeta
#define palabra palabra_archivos
#include "../../psp/archivos.c"
#undef fopen
#undef fread
#undef fclose
#undef palabra

s32 Heap_GetFreeSize(void);

#define TAM_S01 1709376
#define TAM_S02 2714752
#define TAM_A0005 140416

static char datos[512];     /* BT3Assets/psp/assets/menu */
static char copias[512];    /* carpeta de pruebas */

static jmp_buf salto;
static char ultimo_error[64];
static int esperando_error;
static u32 sin_memoria;                     /* lo pedido, si el último error fue de memoria */

static s32 esperado;                        /* µs que se han esperado */
static s32 despierta_en;                    /* µs que faltan para que la tarjeta deje de estar despertando */
static void (*al_despertar)(void);

s32 Archivos_Esperar(s32 us)
{
    esperado += us;
    if (despierta_en > 0) {
        despierta_en -= us;
        if (despierta_en <= 0 && al_despertar != NULL)
            al_despertar();
    }
    return despierta_en > 0;
}

void Error_Memoria(const char *que, u32 pedidos)
{
    sin_memoria = pedidos;
    Error_Archivo(que);
}

void Error_Archivo(const char *nombre)
{
    if (!esperando_error) {
        fprintf(stderr, "Error_Archivo inesperado: %s\n", nombre);
        exit(1);
    }
    snprintf(ultimo_error, sizeof ultimo_error, "%s", nombre);
    longjmp(salto, 1);
}

/* La orden tiene que acabar en Error_Archivo(nombre) sin dejar memoria del heap reservada. */
#define ESPERA_ERROR(orden, nombre)                                                 \
    do {                                                                            \
        s32 libre_ = Heap_GetFreeSize();                                            \
        ultimo_error[0] = 0;                                                        \
        sin_memoria = 0;                                                            \
        esperando_error = 1;                                                        \
        if (!setjmp(salto)) {                                                       \
            orden;                                                                  \
            assert(!"no se llamó a Error_Archivo");                                 \
        }                                                                           \
        esperando_error = 0;                                                        \
        if (strcmp(ultimo_error, nombre) != 0) {                                    \
            fprintf(stderr, "línea %d: se esperaba %s y llegó %s\n", __LINE__, nombre, ultimo_error); \
            exit(1);                                                                \
        }                                                                           \
        assert(Heap_GetFreeSize() == libre_ && abiertos == 0);                      \
    } while (0)

static u32 palabra(const void *p, int n)
{
    u32 v;

    memcpy(&v, (const u8 *)p + 4 * n, 4);
    return v;
}

/* Lee un archivo entero con la biblioteca de C, para comparar. */
static u8 *leer(const char *carpeta, const char *nombre, size_t *tam)
{
    char ruta[1024];
    FILE *f;
    u8 *p;

    snprintf(ruta, sizeof ruta, "%s/%s", carpeta, nombre);
    f = fopen(ruta, "rb");
    if (f == NULL) {
        fprintf(stderr, "falta %s: genere los datos con Scripts/exportar_menu.py\n", ruta);
        exit(1);
    }
    assert(fseek(f, 0, SEEK_END) == 0);
    *tam = (size_t)ftell(f);
    rewind(f);
    p = malloc(*tam ? *tam : 1);
    assert(p != NULL && fread(p, 1, *tam, f) == *tam);
    fclose(f);
    return p;
}

static void escribir(const char *nombre, const void *p, size_t n)
{
    char ruta[1024];
    FILE *f;

    snprintf(ruta, sizeof ruta, "%s/%s", copias, nombre);
    f = fopen(ruta, "wb");
    assert(f != NULL && fwrite(p, 1, n, f) == n && fclose(f) == 0);
}

static void borrar(const char *nombre)
{
    char ruta[1024];

    snprintf(ruta, sizeof ruta, "%s/%s", copias, nombre);
    remove(ruta);
}

static void prueba_tabla(void)
{
    static u8 propio[0x800];
    size_t tam;
    u8 *original, *a, *b, *comun;

    Archivos_Iniciar(datos);
    original = leer(datos, "a01c2.bin", &tam);
    assert(tam == 0x30);

    a = File_LoadSync(0x1C2, NULL, 0);
    assert((u32)a % 64 == 0 && memcmp(a, original, tam) == 0);
    assert(palabra(a, 0) == 2 && palabra(a, 1) == 0x10 && palabra(a, 2) == 0x20 && palabra(a, 3) == 0x30);
    assert(memcmp(a + 0x10, "SEC0", 4) == 0 && palabra(a + 0x10, 2) == TAM_S01);

    memset(propio, 0xAA, sizeof propio);
    b = File_LoadSync(0x1C2, propio, 0);
    assert(b == propio && memcmp(b, original, tam) == 0 && b[tam] == 0xAA);

    b = File_Request(0x1C2, NULL);
    assert(b != a && memcmp(b, original, tam) == 0);
    Heap_Free(b);

    /* archivo sin comprimir, con tabla: entero y alineado */
    free(original);
    original = leer(datos, "a0005.bin", &tam);
    assert(tam == TAM_A0005);
    comun = File_LoadSync(5, NULL, 0);
    assert((u32)comun % 64 == 0 && memcmp(comun, original, tam) == 0);
    Heap_Free(comun);
    Heap_Free(a);
    free(original);
}

static void prueba_seccion(void)
{
    /* "abc" en BPE: tamaño 3, 8 bytes de datos, tabla de pares vacía y un bloque de 3 */
    static u32 bpe[4] = { 3, 8 };
    static const u8 bloque[8] = { 0xFF, 0x80, 0xFE, 0x00, 0x03, 'a', 'b', 'c' };
    u8 *tabla, *s1, *s2, *propio, *r, *original;
    size_t tam;
    s32 bruto = 0;

    Archivos_Iniciar(datos);
    tabla = File_LoadSync(0x1C2, NULL, 0);

    s1 = Sprite_Unpack(tabla + palabra(tabla, 1), NULL, &bruto);
    assert(bruto == TAM_S01 && (u32)s1 % 64 == 0);
    original = leer(datos, "a01c2_s01.bin", &tam);
    assert(tam == TAM_S01 && memcmp(s1, original, tam) == 0);
    free(original);

    s2 = Sprite_Unpack(tabla + palabra(tabla, 2), NULL, NULL);
    assert((u32)s2 % 64 == 0);
    original = leer(datos, "a01c2_s02.bin", &tam);
    assert(tam == TAM_S02 && memcmp(s2, original, tam) == 0);

    Heap_Free(s2);
    propio = Heap_Alloc(TAM_S02, 0x40, 0, HEAP_ANY);
    r = Sprite_Unpack(tabla + palabra(tabla, 2), propio, &bruto);
    assert(r == propio && bruto == TAM_S02 && memcmp(r, original, tam) == 0);
    free(original);

    memcpy(&bpe[2], bloque, sizeof bloque);
    bruto = 0;
    r = Sprite_Unpack(bpe, NULL, &bruto);
    assert(bruto == 3 && (u32)r % 64 == 0 && memcmp(r, "abc", 3) == 0);

    Heap_Free(r);
    Heap_Free(propio);
    Heap_Free(s1);
    Heap_Free(tabla);
}

static void prueba_ausente(void)
{
    size_t tam;
    u8 *original = leer(datos, "a01c2.bin", &tam);
    u8 *tabla;
    static char larga[400];
    char principio[sizeof ultimo_error];

    borrar("a01c2_s01.bin");
    borrar("a0005.bin");
    escribir("a01c2.bin", original, tam);
    Archivos_Iniciar(copias);
    tabla = File_LoadSync(0x1C2, NULL, 0);
    ESPERA_ERROR(Sprite_Unpack(tabla + palabra(tabla, 1), NULL, NULL), "a01c2_s01.bin");
    ESPERA_ERROR(File_LoadSync(5, NULL, 0), "a0005.bin");
    ESPERA_ERROR(File_Request(0xABCD, NULL), "aabcd.bin");

    /* una carpeta que no cabe no desborda nada */
    memset(larga, 'x', sizeof larga - 1);
    memcpy(principio, larga, sizeof principio - 1);     /* lo que cabe en ultimo_error */
    principio[sizeof principio - 1] = 0;
    ESPERA_ERROR(Archivos_Iniciar(larga), principio);
    Archivos_Iniciar(copias);
    Heap_Free(tabla);
    free(original);
}

static void prueba_incompleto(void)
{
    size_t tam, tam_s01, tam_s02, tam_comun;
    u8 *original = leer(datos, "a01c2.bin", &tam);
    u8 *s01 = leer(datos, "a01c2_s01.bin", &tam_s01);
    u8 *s02 = leer(datos, "a01c2_s02.bin", &tam_s02);
    u8 *comun = leer(datos, "a0005.bin", &tam_comun);
    u8 mala[0x40];
    u8 *tabla, *grande;
    u32 descriptor[4];
    static const int cortes[] = { 0, 1, 5, 7, 8, 0x20, 0x2F };
    static const int danos[] = { 0x10, 0x14, 0x16, 0x1C, 0x20 };   /* magia, id, sección, reserva, magia de la 2 */
    static u32 bpe_grande[4] = { 0x100000 };
    volatile unsigned i;    /* se usa después de un longjmp */

    Archivos_Iniciar(copias);
    escribir("a01c2.bin", original, tam);
    tabla = File_LoadSync(0x1C2, NULL, 0);

    /* sección cortada, vacía o más larga que lo que dice el descriptor */
    escribir("a01c2_s01.bin", s01, tam_s01 - 1);
    ESPERA_ERROR(Sprite_Unpack(tabla + palabra(tabla, 1), NULL, NULL), "a01c2_s01.bin");
    escribir("a01c2_s01.bin", s01, 0);
    ESPERA_ERROR(Sprite_Unpack(tabla + palabra(tabla, 1), NULL, NULL), "a01c2_s01.bin");
    escribir("a01c2_s01.bin", s02, tam_s02);
    ESPERA_ERROR(Sprite_Unpack(tabla + palabra(tabla, 1), NULL, NULL), "a01c2_s01.bin");
    Heap_Free(tabla);

    /* tabla cortada */
    for (i = 0; i < sizeof cortes / sizeof *cortes; i++) {
        escribir("a01c2.bin", original, cortes[i]);
        ESPERA_ERROR(File_LoadSync(0x1C2, NULL, 0), "a01c2.bin");
    }
    escribir("a0005.bin", comun, tam_comun - 16);
    ESPERA_ERROR(File_LoadSync(5, NULL, 0), "a0005.bin");

    /* descriptor dañado */
    assert(tam <= sizeof mala);
    for (i = 0; i < sizeof danos / sizeof *danos; i++) {
        memcpy(mala, original, tam);
        mala[danos[i]] ^= 1;
        escribir("a01c2.bin", mala, tam);
        ESPERA_ERROR(File_LoadSync(0x1C2, NULL, 0), "a01c2.bin");
    }

    /* descriptor que no es la versión 0, o con una sección imposible */
    memcpy(descriptor, original + 0x10, sizeof descriptor);
    ((u8 *)descriptor)[3] = '1';
    ESPERA_ERROR(Sprite_Unpack(descriptor, NULL, NULL), "a01c2.bin");
    memcpy(descriptor, original + 0x10, sizeof descriptor);
    descriptor[1] = 0x1C2 | 100u << 16;
    ESPERA_ERROR(Sprite_Unpack(descriptor, NULL, NULL), "a01c2.bin");

    /* nada de lo anterior es cosa de la tarjeta: se dice en el momento */
    assert(esperado == 0 && sin_memoria == 0);

    /* no cabe en el heap: no es un archivo que falte */
    escribir("a01c2_s01.bin", s01, tam_s01);
    grande = Heap_Alloc(Heap_GetFreeSize() - 0x10000, 0x40, 0, HEAP_ANY);
    assert(grande != NULL);
    ESPERA_ERROR(Sprite_Unpack(original + 0x10, NULL, NULL), "a01c2_s01.bin");
    assert(sin_memoria == (TAM_S01 + 0x7FF) / 0x800 * 0x800 && esperado == 0);
    ESPERA_ERROR(Sprite_Unpack(bpe_grande, NULL, NULL), "bpe");
    assert(sin_memoria == bpe_grande[0]);
    Heap_Free(grande);

    borrar("a01c2.bin");
    borrar("a01c2_s01.bin");
    borrar("a0005.bin");
    free(original);
    free(s01);
    free(s02);
    free(comun);
}

/* ---- La tarjeta que no responde ---- */

static u8 *bueno;
static size_t tam_bueno;

static void poner_bueno(void)
{
    escribir("a0005.bin", bueno, tam_bueno);
}

/* Se lee entero aunque la tarjeta tarde, sin dejar nada abierto ni memoria de los intentos malos. */
static void se_lee(s32 minimo)
{
    s32 libre = Heap_GetFreeSize();
    u8 *p;

    esperado = 0;
    p = File_LoadSync(5, NULL, 0);
    assert(memcmp(p, bueno, tam_bueno) == 0 && abiertos == 0);
    Heap_Free(p);
    assert(Heap_GetFreeSize() == libre);
    assert(esperado >= minimo && esperado <= 5000000);
}

static void prueba_despierta(void)
{
    bueno = leer(datos, "a0005.bin", &tam_bueno);
    Archivos_Iniciar(copias);
    poner_bueno();

    fallan_abrir = 3;
    error_abrir = ENODEV;
    se_lee(1);
    assert(fallan_abrir == 0);

    /* se para a medio archivo, dos veces */
    lecturas_buenas = 1;
    fallan_leer = 2;
    se_lee(1);
    assert(fallan_leer == 0);

    /* mientras despierta, que falte o que mida otra cosa no quiere decir nada */
    borrar("a0005.bin");
    al_despertar = poner_bueno;
    despierta_en = 2000000;
    se_lee(2000000);
    escribir("a0005.bin", bueno, 0);
    despierta_en = 2000000;
    se_lee(2000000);

    /* despierta y sigue sin estar */
    borrar("a0005.bin");
    al_despertar = NULL;
    despierta_en = 1000000;
    esperado = 0;
    ESPERA_ERROR(File_LoadSync(5, NULL, 0), "a0005.bin");
    assert(esperado == 1000000);
}

/* Se rinde, y con el nombre del archivo, aunque no acabe nunca de despertar. */
static void prueba_no_responde(void)
{
    static u8 propio[TAM_A0005];

    poner_bueno();
    fallan_abrir = 1000000;
    error_abrir = EIO;
    esperado = 0;
    ESPERA_ERROR(File_LoadSync(5, NULL, 0), "a0005.bin");
    assert(esperado >= 3000000 && esperado <= 5000000);
    fallan_abrir = 0;

    lecturas_buenas = 0;
    fallan_leer = 1000000;
    esperado = 0;
    ESPERA_ERROR(File_LoadSync(5, propio, 0), "a0005.bin");
    assert(esperado >= 3000000 && esperado <= 5000000);
    fallan_leer = 0;

    borrar("a0005.bin");
    despierta_en = 0x7FFFFFFF;
    esperado = 0;
    ESPERA_ERROR(File_LoadSync(5, NULL, 0), "a0005.bin");
    assert(esperado >= 3000000 && esperado <= 5000000);
    despierta_en = 0;
    free(bueno);
}

int main(int argc, char **argv)
{
    const char *barra;
    int base;

    assert(argc > 0);
    barra = strrchr(argv[0], '/');
    base = barra ? (int)(barra - argv[0]) : 1;
    /* el ejecutable está en Logic/salida/pc/ */
    snprintf(datos, sizeof datos, "%.*s/../../../BT3Assets/psp/assets/menu", base, barra ? argv[0] : ".");
    snprintf(copias, sizeof copias, "%.*s/copias_archivos", base, barra ? argv[0] : ".");
    mkdir(copias, 0777);

    Heap_Init();
    prueba_tabla();
    prueba_seccion();
    prueba_ausente();
    prueba_incompleto();
    prueba_despierta();
    prueba_no_responde();
    puts("6 pruebas OK");
    return 0;
}
