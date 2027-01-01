/* La intro y el final (sys/movie.c): cuadros JPEG, que decodifica sceJpeg como los de la cámara. Los hace Scripts/exportar_videos.py.
 *
 * Como el original: un cuadro cada dos retrazos, la música en su archivo aparte, y START los salta con un fundido. Un hilo va leyendo por
 * delante. Si algo falla se anota y se sigue sin vídeo: el menú no depende de él. */
#include "video_psp.h"
#include "rutas.h"

#define PSP_LEGACY_TYPES_DEFINED        /* los tipos u8, s32... son los del juego (port_compat.h) */
#include <pspiofilemgr.h>
#include <pspjpeg.h>
#include <pspkernel.h>
#include <pspsdk.h>
#include <psputility.h>
#include <psputility_modules.h>

#include <stdio.h>
#include <string.h>

#include "ajustes.h"
#include "archivos.h"
#include "dib_ge.h"
#include "programa.h"
#include "sonido.h"
#include "sys/adx.h"
#include "sys/fade.h"
#include "sys/heap.h"
#include "sys/pad.h"

#define FPS 30
#define MARGEN 16               /* columnas grises, a la izquierda de lo que se ve (Scripts/exportar_videos.py) */
#define ANCHO (MARGEN + 480)
#define IMAGEN 364              /* lo que ocupa la película, en el centro; a los lados, su luz (exportar_videos.py) */
#define ALTO 272
/* En la consola, sceJpegDecodeMJpeg hace la imagen en dos mitades y escribe 64 bytes de ceros de más detrás de cada una (2026-12-24). Los
 * de la primera son una raya al principio de la fila 136; los de la segunda caen fuera de la imagen, y sin este sitio de sobra rompían
 * el bloque siguiente del heap: la consola se colgaba al liberarlo. */
#define IMAGEN_BYTES (ANCHO * ALTO * 4)
#define DE_SOBRA (16 * 1024)
#define SIN_TOCAR 0xA5
#define SECTOR 512
#define HUECOS 16               /* cuadros leídos por delante: medio segundo */
#define PRIORIDAD_LECTOR 0x29   /* detrás del juego y del lector del sonido */
#define ESPERA_LECTOR 2000      /* µs */
#define MALOS 5                 /* cuadros seguidos que no se decodifican: se deja */

void Gfx_BeginFrame(void);
void Gfx_EndFrame(s32 vsyncs);
void Pad_Update(void);
s32 sceGsSyncPath(s32 mode, u16 timeout);
s32 Heap_GetFreeSize(void);

typedef struct {
    u8 marca[4];
    u32 cuadros;
    u16 ancho, alto;
    u32 mayor;
} Cabecera;

static struct {
    Cabecera cab;
    u32 *tabla;                 /* la cabecera y, desde la palabra 4, el tamaño de cada cuadro */
    u8 *hueco[HUECOS];
    u32 *imagen[2];
    SceUID archivo, hilo;
    volatile s32 leidos;        /* cuadros enteros en los huecos, desde el primero */
    volatile s32 usados;        /* de esos, los que ya no hacen falta */
    volatile s32 parar, fallo;
} v;

/* El módulo y el decodificador se quedan puestos: el final los vuelve a usar, y no quitan memoria que haga falta. */
static s32 sDecodificador;      /* 0, sin módulo; 1, con él; 2, listo */

/* ---- El seguro ----
 *
 * Un archivo que existe mientras se hace algo que podría colgar la consola: el primer segundo y el cierre. Si está al ir a poner un
 * vídeo, la vez anterior se colgó: no se intenta más, o el menú no volvería a arrancar. Para probar otra vez, se borra. */
#define EN_MARCHA "video_en_marcha.txt"
#define SEGUROS 30

static s32 sMarcado;
#ifdef MENU_AZAR
s32 gVideoCorto;                /* para las pruebas: solo tres segundos */
#endif

static void ruta_marca(char *ruta, u32 tam)
{
    Archivos_Ruta(ruta, tam, EN_MARCHA);
    if (Rutas_EnDisco(ruta))
        snprintf(ruta, tam, "%s" EN_MARCHA, RUTAS_TARJETA);
}

static void poner_marca(s32 si)
{
    char ruta[300];
    SceUID f;

    if (sMarcado == si)
        return;
    sMarcado = si;
    ruta_marca(ruta, sizeof ruta);
    if (!si) {
        sceIoRemove(ruta);
        return;
    }
    f = sceIoOpen(ruta, PSP_O_WRONLY | PSP_O_CREAT | PSP_O_TRUNC, 0777);
    if (f >= 0)
        sceIoClose(f);
}

static s32 hay_marca(void)
{
    char ruta[300];
    SceIoStat estado;

    ruta_marca(ruta, sizeof ruta);
    memset(&estado, 0, sizeof estado);
    return sceIoGetstat(ruta, &estado) >= 0;
}

void Video_Salir(void)
{
    poner_marca(0);
}

/* ---- Lectura ---- */

static u32 en_sectores(u32 n)
{
    return (n + SECTOR - 1) & ~(u32)(SECTOR - 1);
}

static int hilo_video(SceSize args, void *argp)
{
    u32 tam;

    (void)args;
    (void)argp;
    pspSdkDisableFPUExceptions();
    while (!v.parar && v.leidos < (s32)v.cab.cuadros) {
        if (v.leidos - v.usados >= HUECOS) {
            sceKernelDelayThread(ESPERA_LECTOR);
            continue;
        }
        tam = en_sectores(v.tabla[4 + v.leidos]);
        if (tam > v.cab.mayor || sceIoRead(v.archivo, v.hueco[v.leidos % HUECOS], tam) != (s32)tam) {
            v.fallo = 1;
            break;
        }
        v.leidos++;
    }
    return 0;
}

/* ---- Abrir y cerrar ---- */

/* Una línea por paso, ya en la tarjeta antes de dar el siguiente: si se cuelga, se sabe dónde. */
#define PASO_CIERRE(que) Registro("  cierre: %s", que)

static void cerrar(void)
{
    s32 i;

    if (v.hilo >= 0) {
        v.parar = 1;
        sceKernelWaitThreadEnd(v.hilo, NULL);
        sceKernelDeleteThread(v.hilo);
    }
    PASO_CIERRE("hilo");
    if (v.archivo >= 0)
        sceIoClose(v.archivo);
    PASO_CIERRE("archivo");
    for (i = 0; i < 2; i++)
        if (v.imagen[i] != NULL)
            Heap_Free(v.imagen[i]);
    for (i = 0; i < HUECOS; i++)
        if (v.hueco[i] != NULL)
            Heap_Free(v.hueco[i]);
    if (v.tabla != NULL)
        Heap_Free(v.tabla);
    PASO_CIERRE("memoria");
}

static void *memoria(u32 bytes)
{
    return Heap_Alloc((bytes + 63) & ~63u, 0x40, 0, HEAP_ANY);
}

/* 1, o 0 con el motivo en el registro. */
static s32 abrir(const char *nombre)
{
    const char *paso = "abrir el archivo";
    char ruta[300];
    s32 r, i;
    u32 tam;

    memset(&v, 0, sizeof v);
    v.archivo = v.hilo = -1;
    if (sDecodificador == 0) {
        r = sceUtilityLoadModule(PSP_MODULE_AV_AVCODEC);
        Registro("video: modulo 0x%08X, memoria libre %d KB", (unsigned)r, (int)(sceKernelTotalFreeMemSize() / 1024));
        sDecodificador = 1;
    }
    Archivos_Ruta(ruta, sizeof ruta, nombre);
    r = v.archivo = sceIoOpen(ruta, PSP_O_RDONLY, 0);
    if (r < 0)
        goto mal;
    paso = "la cabecera";
    r = sceIoRead(v.archivo, &v.cab, sizeof v.cab);
    if (r != sizeof v.cab || memcmp(v.cab.marca, "VID1", 4) != 0 || v.cab.cuadros == 0 || v.cab.cuadros > 20000 || v.cab.ancho != ANCHO
        || v.cab.alto != ALTO || v.cab.mayor > 256 * 1024)
        goto mal;
    tam = en_sectores(sizeof v.cab + 4 * v.cab.cuadros);
    paso = "la memoria";
    r = tam;
    v.tabla = memoria(tam);
    for (i = 0; i < HUECOS; i++)
        v.hueco[i] = memoria(v.cab.mayor);
    for (i = 0; i < 2; i++)
        v.imagen[i] = memoria(IMAGEN_BYTES + DE_SOBRA);
    for (i = 0; i < HUECOS; i++)
        if (v.hueco[i] == NULL)
            goto mal;
    if (v.tabla == NULL || v.imagen[0] == NULL || v.imagen[1] == NULL)
        goto mal;
    for (i = 0; i < 2; i++)
        memset((u8 *)v.imagen[i] + IMAGEN_BYTES, SIN_TOCAR, DE_SOBRA);
    sceKernelDcacheWritebackInvalidateAll();
    paso = "la tabla";
    sceIoLseek32(v.archivo, 0, PSP_SEEK_SET);
    r = sceIoRead(v.archivo, v.tabla, tam);
    if (r != (s32)tam)
        goto mal;
    if (sDecodificador == 1) {
        paso = "sceJpegInitMJpeg";
        r = sceJpegInitMJpeg();
        if (r < 0)
            goto mal;
        paso = "sceJpegCreateMJpeg";
        r = sceJpegCreateMJpeg(ANCHO, ALTO);
        if (r < 0)
            goto mal;
        sDecodificador = 2;
    }
    paso = "el hilo";
    r = v.hilo = sceKernelCreateThread("video", hilo_video, PRIORIDAD_LECTOR, 0x2000, PSP_THREAD_ATTR_USER, NULL);
    if (r < 0 || (r = sceKernelStartThread(v.hilo, 0, NULL)) < 0)
        goto mal;
    return 1;
mal:
    Registro("video %s: falla %s, 0x%08X; heap libre %d KB", nombre, paso, (unsigned)r, (int)(Heap_GetFreeSize() / 1024));
    if (v.hilo >= 0) {          /* creado y sin empezar */
        sceKernelDeleteThread(v.hilo);
        v.hilo = -1;
    }
    cerrar();
    return 0;
}

/* ---- Lo que el decodificador escribe de más (DE_SOBRA) ----
 *
 * El margen es de un solo gris: lo que no lo sea es la raya. Se mira la memoria, no la caché, que es lo que verá el GE. */
static struct {
    s32 cuantas, cuadro, y;
    u32 color;
} sRaya;

static void buscar_raya(const u32 *imagen, s32 cuadro)
{
    const volatile u32 *p = (const u32 *)((u32)imagen | 0x40000000);
    s32 y;

    for (y = 0; y < ALTO; y++) {
        u32 c = p[y * ANCHO + 6];

        if ((c & 0xFF) < 0x60 || (c & 0xFF) > 0xA0) {
            if (sRaya.cuantas++ == 0) {
                sRaya.cuadro = cuadro;
                sRaya.y = y;
                sRaya.color = c;
            }
        }
    }
}

/* Hasta dónde se ha salido por detrás de las imágenes, en bytes. */
static s32 de_mas(void)
{
    s32 i, k, mayor = 0;

    for (i = 0; i < 2; i++) {
        const volatile u8 *p = (const u8 *)((u32)v.imagen[i] | 0x40000000) + IMAGEN_BYTES;

        for (k = DE_SOBRA; k > mayor && p[k - 1] == SIN_TOCAR; k--)
            ;
        mayor = k > mayor ? k : mayor;
    }
    return mayor;
}

/* ---- Ver ---- */

static void ver(const char *nombre, s32 musica)
{
    s32 total, cuadro = 0, vistos = 0, saltados = 0, esperas = 0, malos = 0, seguidos = 0, saltar = 0, fundido = 0, cual = 0, hay = 0;
    s32 r, toca, estado;
    u32 inicio, t, peor = 0, suma = 0, error = 0;

    if (hay_marca()) {
        Registro("video %s: no se pone, la vez anterior se quedo colgado (" EN_MARCHA ", con los datos del menu)", nombre);
        return;
    }
    poner_marca(1);
    if (!abrir(nombre)) {
        poner_marca(0);
        return;
    }
    total = v.cab.cuadros;
#ifdef MENU_AZAR
    if (gVideoCorto)
        total = 90;
#endif
    memset(&sRaya, 0, sizeof sRaya);
    Registro("video %s: %d cuadros de %d x %d; heap libre %d KB", nombre, (int)total, v.cab.ancho, v.cab.alto,
             (int)(Heap_GetFreeSize() / 1024));
    Adx_PlayPaused(ADX_CH_BGM, musica, 0x40, 0);
    for (r = 0; r < 300 && !v.fallo && ((v.leidos < HUECOS && v.leidos < total) || Bgm_GetStat() == SONIDO_CABECERA); r++)
        sceKernelDelayThread(10000);
    Adx_Resume(ADX_CH_BGM);
    inicio = sceKernelGetSystemTimeLow();
    while (cuadro < total && seguidos < MALOS && !Sonido_Despertando()) {
        Gfx_BeginFrame();
        Pad_Update();
        if (saltar) {
            if (Fade_IsDone(0) && ++fundido > 3) {
                Gfx_EndFrame(2);
                break;
            }
        } else if (gPad[0].gamePressed & PADG_START) {
            Fade_Start(0, FADE_OUT, 0.5f);
            saltar = 1;
        }
        /* si se ha quedado atrás de la música, se saltan los que hagan falta */
        toca = (u32)(sceKernelGetSystemTimeLow() - inicio) / 1000 * FPS / 1000;
        while (cuadro + 2 < toca && cuadro + 1 < v.leidos) {
            cuadro++;
            saltados++;
        }
        v.usados = cuadro;
        if (cuadro < v.leidos) {
            t = sceKernelGetSystemTimeLow();
            /* escribe parte con la CPU y parte sin pasar por su caché: que no quede en ella nada viejo que caiga después encima */
            sceKernelDcacheWritebackInvalidateRange(v.imagen[cual], IMAGEN_BYTES + DE_SOBRA);
            r = sceJpegDecodeMJpeg(v.hueco[cuadro % HUECOS], v.tabla[4 + cuadro], (u8 *)v.imagen[cual], 0);
#ifdef MENU_AZAR        /* PPSSPP no lo hace: lo que la consola escribe de más */
            memset((u8 *)v.imagen[cual] + IMAGEN_BYTES / 2, 0, 64);
            memset((u8 *)v.imagen[cual] + IMAGEN_BYTES, 0, 64);
#endif
            sceKernelDcacheWritebackInvalidateRange(v.imagen[cual], IMAGEN_BYTES + DE_SOBRA);
            t = sceKernelGetSystemTimeLow() - t;
            if (r >= 0)
                buscar_raya(v.imagen[cual], cuadro);
            peor = t > peor ? t : peor;
            suma += t;
            if (r < 0) {
                error = r;
                malos++;
                seguidos++;
            } else {
                vistos++;
                seguidos = 0;
                hay = 1;
                cual ^= 1;      /* el GE lee la recién hecha mientras se decodifica en la otra */
            }
            cuadro++;
        } else if (v.fallo) {
            Gfx_EndFrame(2);
            break;
        } else {
            esperas++;
        }
        if (vistos >= SEGUROS || saltar)
            poner_marca(0);
        if (hay && gAjustes.pelis43)
            Dib_Imagen(v.imagen[cual ^ 1], ANCHO, MARGEN);
        else if (hay)
            Dib_ImagenLlena(v.imagen[cual ^ 1], ANCHO, MARGEN + (480 - IMAGEN) / 2, IMAGEN);
        Gfx_EndFrame(2);
    }
    t = sceKernelGetSystemTimeLow() - inicio;
    estado = Bgm_GetStat();
    Bgm_Stop();
    Fade_Start(0, FADE_OUT, 0.0f);
    for (r = 0; r < 2; r++) {
        Gfx_BeginFrame();
        Gfx_EndFrame(1);
    }
    sceGsSyncPath(0, 0);
    Fade_Reset(0);
    poner_marca(1);
    Registro("video %s: %d vistos y %d saltados de %d, %u ms, musica %d%s%s", nombre, (int)vistos, (int)saltados, (int)total,
             (unsigned)(t / 1000), (int)estado, saltar ? ", saltado con START" : "", v.fallo ? ", fallo de lectura" : "");
    Registro("  decodificar: media %u us, max %u us; esperas a la tarjeta %d; errores %d (0x%08X)",
             (unsigned)(vistos + malos > 0 ? suma / (vistos + malos) : 0), (unsigned)peor, (int)esperas, (int)malos, (unsigned)error);
    Registro("  rayas en el margen: %d; la primera, cuadro %d, fila %d, color 0x%08X; escrito de mas: %d bytes de %d", (int)sRaya.cuantas,
             (int)sRaya.cuadro, (int)sRaya.y, (unsigned)sRaya.color, (int)de_mas(), DE_SOBRA);
    cerrar();
    Registro("  cerrado; memoria libre %d KB, heap libre %d KB", (int)(sceKernelTotalFreeMemSize() / 1024),
             (int)(Heap_GetFreeSize() / 1024));
    poner_marca(0);
}

void Movie_PlayOpening(void)
{
    ver("intro.vid", 0xF001);
}

void Movie_PlayEnding(void)
{
    ver("final.vid", 0xF002);
}
