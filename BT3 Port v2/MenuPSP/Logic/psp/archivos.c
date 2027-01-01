/* Los archivos del juego son ficheros sueltos en una carpeta: a<id>.bin y, para las secciones que el original guarda
 * comprimidas, a<id>_s<sección>.bin. Se comprueba que estén enteros antes de dar la memoria por buena.
 *
 * Antes de llamar a Error_Archivo o a Error_Memoria se cierra el fichero y se libera lo reservado: en las pruebas vuelven con
 * longjmp. */
#include <errno.h>
#include <stdio.h>
#include <string.h>

#include "archivos.h"
#include "fondo.h"
#include "idioma.h"
#include "mods.h"
#include "paquete.h"
#include "rutas.h"
#include "sys/bpe.h"
#include "sys/heap.h"

#ifdef __PSP__
/* Se declara aquí porque las cabeceras del SDK definen u32 como otro tipo que el del juego. */
void sceKernelDcacheWritebackRange(const void *p, unsigned int size);
#endif

#define TROZO 0x10000       /* bytes por lectura */
#define SECTOR 0x800        /* el original reserva y lee sectores enteros */

/* La tarjeta puede no responder un rato al dormir y despertar la consola. Lo mismo que espera el sonido (sonido.c): 4 s */
#define REINTENTOS 40
#define ENTRE_REINTENTOS 100000     /* µs */

static char sRaiz[256];

/* El GE lee la memoria sin pasar por la caché de la CPU. */
static void volcar_cache(const void *p, u32 tam)
{
#ifdef __PSP__
    sceKernelDcacheWritebackRange(p, tam);
#else
    (void)p;
    (void)tam;
#endif
}

void Archivos_Iniciar(const char *raiz)
{
    if ((size_t)snprintf(sRaiz, sizeof sRaiz, "%s", raiz) >= sizeof sRaiz)
        Error_Archivo(raiz);
    Paquete_Iniciar(sRaiz);
}

void Archivos_Ruta(char *ruta, u32 tam, const char *nombre)
{
    if (!Mods_Ruta(ruta, tam, nombre))
        Rutas_De(ruta, tam, sRaiz, nombre);
}

/* Lo mismo, y qué trozo de él es: puede estar en un paquete (paquete.h). 1 si es de un mod. */
static s32 sitio(char *ruta, u32 tam, const char *nombre, Trozo *t)
{
    t->desde = t->tam = 0;
    if (Mods_Ruta(ruta, tam, nombre))
        return 1;
    if (!Paquete_Menu(ruta, tam, nombre, t))
        Rutas_De(ruta, tam, sRaiz, nombre);
    return 0;
}

static u32 palabra(const u8 *p, u32 n)
{
    u32 v;

    memcpy(&v, p + 4 * n, 4);
    return v;
}

/* Si el archivo empieza por una tabla (número n, n + 1 desplazamientos y el primero justo detrás de la tabla,
 * redondeado a 16 o a 64), su última palabra tiene que ser el tamaño. Si alguna sección es un descriptor, lo son
 * todas y cada uno nombra este archivo y su sitio. Los archivos sin tabla se dan por buenos. */
static int entero(const u8 *p, u32 tam, u32 id)
{
    u32 n, cab, primero, i, desde;
    int descriptores = 0;

    if (tam < 8)        /* ningún archivo exportado ni del AFS es tan pequeño: está a medio copiar */
        return 0;
    n = palabra(p, 0);
    if (n < 1 || n >= 4096)
        return 1;
    cab = (n + 2) * 4;
    primero = palabra(p, 1);
    if (primero != ((cab + 15) & ~15u) && primero != ((cab + 63) & ~63u))
        return 1;
    if (cab > tam || palabra(p, n + 1) != tam)
        return 0;
    for (i = 1; i <= n; i++) {
        desde = palabra(p, i) & ~3u;
        if (desde <= tam - 4 && memcmp(p + desde, "SEC", 3) == 0)
            descriptores = 1;
    }
    for (i = 1; descriptores && i <= n; i++) {
        desde = palabra(p, i) & ~3u;
        if (tam < 16 || desde > tam - 16 || memcmp(p + desde, "SEC0", 4) != 0
            || palabra(p + desde, 1) != (id | i << 16) || palabra(p + desde, 2) == 0 || palabra(p + desde, 3) != 0)
            return 0;
    }
    return 1;
}

enum {
    LEIDO,
    NO_RESPONDE,            /* puede ser cosa de la tarjeta */
    NO_VALE,                /* no existe, o se sabe su tamaño y no es el que tiene que ser */
    SIN_MEMORIA             /* *tam es lo que se pidió */
};

/* Un intento: abre, lee y cierra. Si no sale bien no deja nada reservado. */
static s32 intentar(const char *ruta, const Trozo *t, u8 *buf, u32 esperado, u8 **leido, u32 *tam)
{
    u8 *destino = buf;
    FILE *f;
    long largo = -1;
    u32 hechos, trozo, reserva = 0;
    s32 r = NO_RESPONDE;

    errno = 0;
    f = fopen(ruta, "rb");
    if (f == NULL)
        return errno == ENOENT ? NO_VALE : NO_RESPONDE;
    setvbuf(f, NULL, _IONBF, 0);    /* directo a la memoria de destino */
    if (fseek(f, 0, SEEK_END) == 0)
        largo = ftell(f);
    if (largo >= 0 && t->tam != 0)
        largo = (u32)largo >= t->desde + t->tam ? (long)t->tam : 0;
    if (largo < 0 || fseek(f, t->desde, SEEK_SET) != 0)
        goto fin;
    if (largo == 0 || (esperado != 0 && (u32)largo != esperado)) {
        r = NO_VALE;
        goto fin;
    }
    if (destino == NULL) {
        reserva = ((u32)largo + SECTOR - 1) & ~(u32)(SECTOR - 1);
        destino = Heap_Alloc(reserva, 0x40, 0, HEAP_ANY);
        if (destino == NULL) {
            *tam = reserva;
            r = SIN_MEMORIA;
            goto fin;
        }
        memset(destino + largo, 0, reserva - (u32)largo);
    }
    for (hechos = 0; hechos < (u32)largo; hechos += trozo) {
        trozo = (u32)largo - hechos < TROZO ? (u32)largo - hechos : TROZO;
        if (fread(destino + hechos, 1, trozo, f) != trozo)
            goto fin;
    }
    volcar_cache(destino, buf == NULL ? reserva : (u32)largo);  /* también el relleno puesto a cero */
    *leido = destino;
    *tam = largo;
    r = LEIDO;
fin:
    fclose(f);
    if (r != LEIDO && buf == NULL && destino != NULL)
        Heap_Free(destino);
    return r;
}

/* Lee el fichero `nombre` en buf, o en memoria del heap si buf es NULL. esperado: su tamaño exacto, o 0 si no se sabe
 * de antemano. */
static u8 *cargar(const char *nombre, void *buf, u32 esperado, u32 *tam_leido)
{
    char ruta[sizeof sRaiz + 48];
    u8 *destino = NULL;
    s32 r, reintentos, de_mod;
    Trozo t;

    de_mod = sitio(ruta, sizeof ruta, nombre, &t);
    for (reintentos = 0;; reintentos++) {
        r = intentar(ruta, &t, buf, esperado, &destino, tam_leido);
        if (r == LEIDO) {
            if (!de_mod && Idioma_Dibujos(nombre, destino, *tam_leido))
                volcar_cache(destino, *tam_leido);
            return destino;
        }
        if (r == SIN_MEMORIA)
            Error_Memoria(nombre, *tam_leido);
        if (reintentos == REINTENTOS || (r == NO_VALE && !Archivos_Esperar(0)))
            Error_Archivo(nombre);
        Archivos_Esperar(ENTRE_REINTENTOS);
    }
}

void *File_LoadSync(s32 id, void *buf, s32 unused)
{
    char nombre[24];
    u8 *datos;
    u32 tam;

    (void)unused;
    snprintf(nombre, sizeof nombre, "a%04x.bin", (unsigned)id);
    datos = cargar(nombre, buf, 0, &tam);
    if (!entero(datos, tam, id)) {
        if (buf == NULL)
            Heap_Free(datos);
        Error_Archivo(nombre);
    }
    return datos;
}

/* ---- Lecturas en segundo plano ----
 *
 * Lo que se pide así mientras se mueve el cursor son ilustraciones: archivos de una sola sección. El original los leía comprimidos en buf
 * y los descomprimía después con Sprite_Unpack. Aquí se lee la sección entera en un búfer propio, en buf queda su descriptor, y
 * Sprite_Unpack solo la copia. */
#define PEDIDOS 3               /* los dos retratos de una pelea, y uno cancelado que aún se lee */
#define PEDIDO_MAX 0x43000      /* el mayor, un escenario: 272 928 bytes */

static struct {
    s32 id;                     /* 0, libre o sin nada que valga */
    s32 pendiente;              /* pedido y sin acabar */
    void *buf;
    u32 tam;
} sPedidos[PEDIDOS];
static u8 sPedidoDatos[PEDIDOS][PEDIDO_MAX] __attribute__((aligned(64)));
static s32 sLeyendo = -1;       /* el que tiene Fondo_*; sigue así aunque se cancele, hasta que acabe */
static s32 sCancelado;

static void pedir_siguiente(void)
{
    char ruta[sizeof sRaiz + 48], nombre[24];
    s32 i;
    Trozo t;

    for (i = 0; i < PEDIDOS && sLeyendo < 0; i++)
        if (sPedidos[i].pendiente) {
            snprintf(nombre, sizeof nombre, "a%04x_s01.bin", (unsigned)sPedidos[i].id);
            sitio(ruta, sizeof ruta, nombre, &t);
            sLeyendo = i;
            sCancelado = 0;
            Fondo_Pedir(ruta, t, sPedidoDatos[i], PEDIDO_MAX);
        }
}

/* Recoge lo que haya acabado. */
static void recoger(void)
{
    s32 n, i = sLeyendo;
    char nombre[24];
    u32 ficha[4];

    if (i < 0 || (n = Fondo_Estado()) == FONDO_LEYENDO)
        return;
    sLeyendo = -1;
    if (sCancelado)
        return;
    if (n < 0) {
        snprintf(nombre, sizeof nombre, "a%04x_s01.bin", (unsigned)sPedidos[i].id);
        Error_Archivo(nombre);
    }
    volcar_cache(sPedidoDatos[i], n);
    memcpy(ficha, "SEC0", 4);
    ficha[1] = sPedidos[i].id | 1 << 16;
    ficha[2] = sPedidos[i].tam = n;
    ficha[3] = 0;
    memcpy(sPedidos[i].buf, ficha, sizeof ficha);
    sPedidos[i].pendiente = 0;
}

void *File_Request(s32 id, void *buf)
{
    s32 i;

    recoger();
    for (i = 0; i < PEDIDOS && (sPedidos[i].pendiente || i == sLeyendo); i++)
        ;
    if (buf == NULL || i == PEDIDOS)    /* sin sitio: como siempre */
        return File_LoadSync(id, buf, 0);
    sPedidos[i].id = id;
    sPedidos[i].buf = buf;
    sPedidos[i].pendiente = 1;
    pedir_siguiente();
    return buf;
}

s32 File_UpdateRequests(void)
{
    s32 i;

    recoger();
    pedir_siguiente();
    for (i = 0; i < PEDIDOS; i++)
        if (sPedidos[i].pendiente)
            return 0;
    return 1;
}

void File_CancelRequests(void)
{
    s32 i;

    recoger();
    for (i = 0; i < PEDIDOS; i++) {
        if (sPedidos[i].pendiente)
            sPedidos[i].id = 0;
        sPedidos[i].pendiente = 0;
    }
    sCancelado = 1;
}

/* La sección, si es la última que se leyó así. */
static const u8 *ya_leida(u32 id, u32 tam)
{
    s32 i;

    for (i = 0; i < PEDIDOS; i++)
        if (sPedidos[i].id == (s32)id && !sPedidos[i].pendiente && i != sLeyendo && sPedidos[i].tam == tam)
            return sPedidoDatos[i];
    return NULL;
}

void *Sprite_Unpack(void *src, void *dst, s32 *rawSize)
{
    const u8 *d = src;
    char nombre[32];
    u32 id, seccion, tam, leido;
    void *salida;
    s32 bruto;

    /* "SEC" como tamaño de un BPE serían más de 800 MB: no se confunde */
    if (memcmp(d, "SEC", 3) != 0) {
        /* Bpe_Decode reserva a 32: se le da la memoria ya alineada a 64 */
        if (dst == NULL && (dst = Heap_Alloc(palabra(d, 0), 0x40, 0, HEAP_ANY)) == NULL)
            Error_Memoria("bpe", palabra(d, 0));
        salida = Bpe_Decode(src, dst, &bruto);
        volcar_cache(salida, bruto);
    } else {
        id = palabra(d, 1) & 0xFFFF;
        seccion = palabra(d, 1) >> 16;
        tam = palabra(d, 2);
        snprintf(nombre, sizeof nombre, "a%04x.bin", (unsigned)id);
        if (d[3] != '0' || seccion < 1 || seccion > 99 || tam == 0 || palabra(d, 3) != 0)
            Error_Archivo(nombre);
        if (dst != NULL && seccion == 1 && ya_leida(id, tam) != NULL) {
            memcpy(dst, ya_leida(id, tam), tam);
            volcar_cache(dst, tam);
            if (rawSize != NULL)
                *rawSize = tam;
            return dst;
        }
        snprintf(nombre, sizeof nombre, "a%04x_s%02u.bin", (unsigned)id, (unsigned)seccion);
        salida = cargar(nombre, dst, tam, &leido);
        bruto = tam;
    }
    if (rawSize != NULL)
        *rawSize = bruto;
    return salida;
}
