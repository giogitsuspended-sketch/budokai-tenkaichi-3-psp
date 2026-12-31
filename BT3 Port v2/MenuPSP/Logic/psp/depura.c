#define PSP_LEGACY_TYPES_DEFINED        /* los tipos u8, s32... son los del juego (port_compat.h) */
#include "depura.h"

#include <pspgu.h>
#include <pspkernel.h>
#include <stdio.h>
#include <string.h>

#include "depura_letra.h"

#define ALTO 272
#define MB24 (24 * 1024 * 1024)
#define MB52 (52 * 1024 * 1024)

typedef struct {
    short u, v;
    unsigned int color;
    short x, y, z, nada;
} Vertice;

static unsigned int sTextura[64 * 128] __attribute__((aligned(16)));
static int sHecha, sUsado, sTotal;
static unsigned int sDesde;
static int sCuadros, sFps;

void Depura_Heap(int usado, int total)
{
    sUsado = usado;
    sTotal = total;
}

static void hacer(void)
{
    int c, f, x;

    for (c = 0; c < 96; c++)
        for (f = 0; f < 8; f++)
            for (x = 0; x < 8; x++)
                if (LETRA[c * 8 + f] >> (7 - x) & 1)
                    sTextura[(c / 16 * 8 + f) * 128 + c % 16 * 8 + x] = 0xFFFFFFFF;
    sceKernelDcacheWritebackRange(sTextura, sizeof sTextura);
    sHecha = 1;
}

static int trozo_en(const char *t, int x, int y, unsigned int color)
{
    int n = strlen(t), i;
    Vertice *v = sceGuGetMemory(n * 2 * sizeof *v);

    for (i = 0; i < n; i++) {
        int c = (t[i] - 32) & 127, u = c % 16 * 8, w = c / 16 * 8;

        v[i * 2] = (Vertice){ u, w, color, x + i * 8, y, 0, 0 };
        v[i * 2 + 1] = (Vertice){ u + 8, w + 8, color, x + i * 8 + 8, y + 8, 0, 0 };
    }
    sceGuDrawArray(GU_SPRITES, GU_TEXTURE_16BIT | GU_COLOR_8888 | GU_VERTEX_16BIT | GU_TRANSFORM_2D, n * 2, NULL, v);
    return x + (n + 2) * 8;
}

static int trozo(const char *t, int x, unsigned int color)
{
    return trozo_en(t, x, 2, color);
}

static void fondo(int x0, int y0, int x1, int y1)
{
    Vertice *v = sceGuGetMemory(2 * sizeof *v);

    if (!sHecha)
        hacer();
    sceGuScissor(0, 0, 480, ALTO);
    sceGuDisable(GU_DEPTH_TEST);
    sceGuDisable(GU_ALPHA_TEST);
    sceGuDisable(GU_FRAGMENT_2X);
    sceGuDisable(GU_TEXTURE_2D);
    sceGuEnable(GU_BLEND);
    sceGuBlendFunc(GU_ADD, GU_SRC_ALPHA, GU_ONE_MINUS_SRC_ALPHA, 0, 0);
    v[0] = (Vertice){ 0, 0, 0xB0000000, x0, y0, 0, 0 };
    v[1] = (Vertice){ 0, 0, 0xB0000000, x1, y1, 0, 0 };
    sceGuDrawArray(GU_SPRITES, GU_TEXTURE_16BIT | GU_COLOR_8888 | GU_VERTEX_16BIT | GU_TRANSFORM_2D, 2, NULL, v);
    sceGuEnable(GU_TEXTURE_2D);
    sceGuTexMode(GU_PSM_8888, 0, 0, 0);
    sceGuTexFunc(GU_TFX_MODULATE, GU_TCC_RGBA);
    sceGuTexFilter(GU_NEAREST, GU_NEAREST);
    sceGuTexImage(0, 128, 64, 128, sTextura);
}

void Depura_Aviso(const char *t)
{
    const int ancho = (int)strlen(t) * 8 + 4;

    fondo(480 - ancho, ALTO - 11, 480, ALTO);
    trozo_en(t, 482 - ancho, ALTO - 9, 0xFFFFFFFF);
}

/* tres cifras y siempre cuatro letras (1.68, 16.8, " 168"), como `tres` en la pelea: al perder una cifra se corría toda la línea */
static const char *tres(char *t, unsigned int milesimas)
{
    if (milesimas < 9995)
        snprintf(t, 8, "%u.%02u", (milesimas + 5) / 1000, (milesimas + 5) / 10 % 100);
    else if (milesimas < 99950)
        snprintf(t, 8, "%u.%u", (milesimas + 50) / 1000, (milesimas + 50) / 100 % 10);
    else
        snprintf(t, 8, " %03u", milesimas < 999000 ? milesimas / 1000 : 999);
    return t;
}

/* KB a milésimas de MB */
static unsigned int mb(unsigned int kb)
{
    return (unsigned int)((unsigned long long)kb * 1000 / 1024);
}

void Depura_Dibujar(int us)
{
    /* el primer cuadro ya tiene cogido el heap: el total sale del modelo de memoria, no de lo libre al arrancar */
    const unsigned int ahora = sceKernelGetSystemTimeLow();
    const int libre = sceKernelTotalFreeMemSize(), total = libre > MB24 ? MB52 : MB24;
    char a[32], b[32], c[32], n[2][8];
    int x;

    sCuadros++;
    if (ahora - sDesde >= 1000000) {
        sFps = sCuadros;
        sCuadros = 0;
        sDesde = ahora;
    }
    snprintf(a, sizeof a, "FPS %03d (%s ms)", sFps < 999 ? sFps : 999, tres(n[0], us > 0 ? us : 0));
    snprintf(b, sizeof b, "RAM %s/%s MB", tres(n[0], mb((total - libre) / 1024)), tres(n[1], mb(total / 1024)));
    snprintf(c, sizeof c, "HEAP %s/%s MB", tres(n[0], mb(sUsado)), tres(n[1], mb(sTotal)));
    /* como la de ps2rc, medida en su captura: arriba a la izquierda, 11 píxeles de alto, negro al 69 % y la letra desde (2, 2) */
    fondo(0, 0, (int)(strlen(a) + strlen(b) + strlen(c) + 4) * 8 + 4, 11);
    /* verde, amarillo por debajo de 55 y rojo por debajo de 30 (0: aún no se ha medido) */
    x = trozo(a, 2, sFps >= 55 || !sFps ? 0xFF40FF40 : sFps >= 30 ? 0xFF40FFFF : 0xFF4040FF);
    x = trozo(b, x, 0xFFFFFFFF);
    trozo(c, x, 0xFFFFC040);
}
