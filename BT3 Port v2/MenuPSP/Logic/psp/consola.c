/* Lo que el código del juego pide al hardware de la PS2, sobre dib.h y programa.h. Es igual en la PSP y en el PC. */
#include <string.h>

#include "archivos.h"
#include "consola.h"
#include "dib.h"
#include "memoria.h"
#include "programa.h"
#include "sala.h"
#include "sonido.h"
#include "sys/common.h"
#include "sys/fade.h"
#include "sys/game_pad.h"
#include "sys/heap.h"
#include "sys/save.h"

/* Funciones del juego que no están en ninguna cabecera o cuya cabecera choca con las de arriba */
void Progress_Init(void);
void Font_Init(s32 unused);
void FontIcon_Init(void);
void FontIcon_Tick(s32 vsyncs);
void Job_Init(void);
void Rand_Init(void);
#ifdef __PSP__
int sceRtcGetCurrentTick(u64 *tick);
s64 sceKernelGetSystemTimeWide(void);   /* las cabeceras del SDK definen u32 como otro tipo que el del juego */
#endif

void Juego_Iniciar(const char *datos)
{
    Heap_Init();
    Memoria_Recuperar();
    Archivos_Iniciar(datos);
    Sonido_Datos(datos);
    Common_Init();
    Common_LoadBoot();
    Progress_Init();
    Save_Init();
    Rand_Init();        /* en el original, dentro de Vu0_Init */
    Pad_Init();
    Font_Init(1);
    FontIcon_Init();
    Job_Init();
    Fade_Init();
}

/* ---- Cuadro (sys/gfx.c) ---- */

void Gfx_BeginFrame(void)
{
    Dib_EmpezarCuadro();
    Fade_UpdateAll();
}

void Gfx_EndFrame(s32 vsyncs)
{
    Fade_DrawScreen();
    Dib_TerminarCuadro(vsyncs);
    FontIcon_Tick(vsyncs);
}

/* Del estado 2D común solo queda el recorte: la mezcla, el filtro y el resto van en cada llamada de dib.h. */
void Gfx_AddDefaultEnv(void)
{
    Dib_Recorte(0, 0, DIB_ANCHO, DIB_ALTO);
}

/* ---- Cola de dibujo (sys/dma.c): dib.h dibuja sin ella ---- */

void Dma_Flush(void)
{
}

void Dma_ResetBuffers(void)
{
}

/* Las pantallas la llaman justo antes de liberar sus texturas. */
s32 sceGsSyncPath(s32 mode, u16 timeout)
{
    (void)mode;
    (void)timeout;
    Dib_Esperar();
    return 0;
}

/* ---- Mando (sys/pad.c) ---- */

void Pad_Init(void)
{
    s32 i;

    memset(gPad, 0, sizeof gPad);
    for (i = 0; i < PAD_COUNT; i++) {
        gPad[i].repeatDelay = 20;
        gPad[i].repeatInterval = 1;
    }
    gPad[1].status = PAD_STATUS_NONE;       /* no hay segundo mando */
}

/* Las dos palabras de botones, como el Pad_Update del original. Los sticks se quedan en el centro. */
static void poner_botones(s32 n, u32 btn)
{
    Pad *pad = &gPad[n];

    pad->status = 0;
    pad->held = btn;
    pad->pressed = btn & ~pad->prev;
    pad->prev = btn;
    pad->repeat = Pad_CalcRepeat(btn, pad->pressed, &pad->repeatTimer, &pad->repeatLast, pad->repeatDelay,
                                 pad->repeatInterval);
    Pad_UpdateGameButtons(n);
}

void Pad_Update(void)
{
    u32 btn = Mando_LeerBotones(), par[2];

    if (Sala_Activa()) {                /* los de las dos consolas (sala.h) */
        if (Sala_Cuadro(btn, par)) {
            poner_botones(0, par[0]);
            poner_botones(1, par[1]);
            return;
        }
        memset(&gPad[1], 0, sizeof gPad[1]);
        gPad[1].status = PAD_STATUS_NONE;
    }
    par[0] = Sala_Salir();
    if (par[0] != 0) {
        par[0] &= PAD_TRIANGLE;
        poner_botones(0, par[0]);
        poner_botones(1, par[0]);
        return;
    }
    poner_botones(0, btn);
}

s32 Pad_IsHeld(s32 pad, u32 mask)
{
    return (gPad[pad].held & mask) != 0;
}

void Pad_GetSticks(s32 pad, f32 *left, f32 *right)
{
    left[0] = gPad[pad].left[0];
    left[1] = gPad[pad].left[1];
    right[0] = gPad[pad].right[0];
    right[1] = gPad[pad].right[1];
}

/* El aviso de mando desconectado: en la PSP no se puede desconectar. */
void PadWatch_SetEnabled(s32 enable)
{
    (void)enable;
}

/* ---- Varios ---- */

/* Se llama una vez por cuadro; en el original está vacía. */
void File_Stub264D90(void)
{
}

/* Semilla de Rand_Init: en la PS2, el temporizador. Ninguno de los relojes de la PSP vale solo: sceRtc devuelve siempre lo mismo en la
 * PSP del dueño, y el tiempo desde el arranque es siempre el mismo en PPSSPP (en el título hablaba siempre Goten). Van mezclados. En el
 * PC es fija, para que las pruebas se repitan. */
long func_002BB390(void)
{
#ifdef __PSP__
    u64 rtc = 0, mezcla;

    sceRtcGetCurrentTick(&rtc);
    mezcla = (rtc ^ (u64)sceKernelGetSystemTimeWide()) * 0x9E3779B97F4A7C15ULL;
    return (long)(mezcla >> 33);
#else
    return 1;
#endif
}

/* Vectores (en la PS2, instrucciones de la VU0). dst puede ser uno de los operandos. */
void Vec4_Copy(f32 *dst, f32 *src)
{
    s32 i;

    for (i = 0; i < 4; i++)
        dst[i] = src[i];
}

void Vec4_Add(f32 *dst, f32 *a, f32 *b)
{
    s32 i;

    for (i = 0; i < 4; i++)
        dst[i] = a[i] + b[i];
}

void Vec4_Sub(f32 *dst, f32 *a, f32 *b)
{
    s32 i;

    for (i = 0; i < 4; i++)
        dst[i] = a[i] - b[i];
}

void Vec4_Scale(f32 *dst, f32 *src, f32 scale)
{
    s32 i;

    for (i = 0; i < 4; i++)
        dst[i] = src[i] * scale;
}
