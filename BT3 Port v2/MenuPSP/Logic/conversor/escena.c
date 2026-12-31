#include "escena.h"
#include "dibujos.h"

#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "../psp/consola.h"
#include "../psp/sonido.h"
#include "../psp/programa.h"
#include "menu/menu_a.h"
#include "sys/pad.h"
#include "sys/save.h"

#define SECCION 2                       /* la del menú principal en el archivo 1 (menu_a_b.c) */
#define FILAS 5
#define EFECTO_FANFARRIA 0x10BC7

void MainMenu_StartBallLoops(void);
void MainMenu_PlateGoto(s32 idx, char *label);
void MainMenu_Init(s32 section);
void MainMenu_Draw(void);
void MainMenu_Update(void);
void Pad_Update(void);
void Snd_Update(void);
void Gfx_BeginFrame(void);
void Gfx_EndFrame(s32 vsyncs);
void ColorFade_Update(void);
void ColorFade_Draw(void);
void ColorFade_StartIn(s32 r, s32 g, s32 b, s32 t);
void MsgWin_SetText(void *texto);
void Dma_Flush(void);

static struct {
    volatile s32 fanfarria;
    s32 sin_musica, salir, opcion, ocupado, ok, brillan;
    f32 progreso, visto;
    char texto[2][400];                 /* el que se ve y el que han pedido */
    volatile s32 texto_nuevo;
    u32 pad;
    f32 raton[2];
    s32 raton_movido, raton_pulsado;
    u8 bloque[8 + 2 + 2 * 400 + 2] __attribute__((aligned(16)));
    u32 *titulo;                        /* la sección del título: el logotipo */
} s;

/* En qué subsección del paquete del menú está una textura, y qué entrada es. */
s32 Escena_Subseccion(const void *t, s32 *cual)
{
    s32 n;

    for (n = 1; n <= (s32)gMainMenu->res[0]; n++) {
        const u8 *a = (const u8 *)MPACK_AT(gMainMenu->res, n);
        const u8 *b = n < (s32)gMainMenu->res[0] ? (const u8 *)MPACK_AT(gMainMenu->res, n + 1) : a + 0x100000;

        if ((const u8 *)t >= a && (const u8 *)t < b) {
            const u8 *tabla = (const u8 *)MTEX((MTexRes *)a, 0);

            *cual = ((const u8 *)t - tabla) / 0x40;
            return n;
        }
    }
    return 0;
}

/* ---- El texto de la ventana ---- */

void Escena_Texto(const char *texto)
{
    strncpy(s.texto[1], texto, sizeof s.texto[1] - 1);
    __sync_synchronize();
    s.texto_nuevo = 1;
}

/* Un bloque de textos del juego con uno solo (Scripts/textos_psp.py): cuántos, dónde, y el texto en UTF-16 con su marca. */
static void poner_texto(void)
{
    u16 *d = (u16 *)(s.bloque + 8);
    s32 i;

    s.texto_nuevo = 0;
    memcpy(s.texto[0], s.texto[1], sizeof s.texto[0]);
    ((u32 *)s.bloque)[0] = 1;
    ((u32 *)s.bloque)[1] = 8;
    *d++ = 0xFEFF;
    for (i = 0; s.texto[0][i] != 0; i++)
        *d++ = (u8)s.texto[0][i];
    *d = 0;
}

/* ---- Entrada ---- */

void Escena_Botones(u32 pad)
{
    s.pad = pad;
}

u32 Mando_LeerBotones(void)
{
    return s.pad;
}

void Escena_Raton(f32 x, f32 y, s32 pulsado)
{
    s.raton_movido |= x != s.raton[0] || y != s.raton[1];
    s.raton[0] = x;
    s.raton[1] = y;
    s.raton_pulsado |= pulsado;
}

void Escena_Progreso(f32 parte)
{
    s.progreso = parte;
}

f32 Escena_Visto(void)
{
    return s.visto;
}

void Escena_Ocupado(s32 si)
{
    s.ocupado = si;
}

s32 Escena_Opcion(void)
{
    return s.opcion;
}

void Escena_Salir(void)
{
    s.salir = 1;
}

/* La fila que hay bajo el ratón: 0..4; -1, ninguna. */
static s32 fila(void)
{
    static const f32 LIMITES[FILAS + 1] = { 55, 79, 102, 125, 146, 163 };
    s32 i;

    if (s.raton[0] < 0 || s.raton[0] > 235)
        return -1;
    for (i = 0; i < FILAS; i++)
        if (s.raton[1] >= LIMITES[i] && s.raton[1] < LIMITES[i + 1])
            return i;
    return -1;
}

/* El cursor va a la fila f, 0..4. La quinta es la de abajo, que en el juego solo asoma: aquí también se elige. */
static void mover(s32 f)
{
    f = f < 0 ? 0 : f >= FILAS ? FILAS - 1 : f;
    if (f == gMainMenu->cursor)
        return;
    MainMenu_PlateGoto(0, "fl_off_start");
    gMainMenu->iconTimer = gMainMenu->iconFrame = 0;
    gMainMenu->cursor = f;
    MainMenu_PlateGoto(0, "fl_on_start");
    Snd_PlaySe(1, 0);
}

/* Como MainMenu_Input, con las opciones del conversor y el ratón. */
static void entrada(void)
{
    s32 f, elegir = 0;

    if (s.ok > 0 && --s.ok == 0)
        MainMenu_PlateGoto(0, "fl_on_start");
    if (!(gMainMenu->flash[0].flags & MFLASH_PAD))
        return;
    if (!(gMainMenu->flags & MAINMENU_STARTED)) {
        MainMenu_PlateGoto(0, "fl_on_start");
        gMainMenu->flags |= MAINMENU_STARTED;
    }
    f = fila();
    if (gPad[0].gameRepeat & 8)
        mover(gMainMenu->cursor - 1);
    else if (gPad[0].gameRepeat & 4)
        mover(gMainMenu->cursor + 1);
    else if ((s.raton_movido || s.raton_pulsado) && f >= 0)
        mover(f);
    s.raton_movido = 0;
    elegir = (gPad[0].gamePressed & 0x200) || (s.raton_pulsado && f >= 0);
    s.raton_pulsado = 0;
    s.opcion = gMainMenu->items[(gMainMenu->top + gMainMenu->cursor + 1) % gMainMenu->itemCount];
    if (elegir) {
        MainMenu_PlateGoto(0, "fl_ok");
        s.ok = 24;
        Snd_PlaySe(1, 1);
        Programa_Opcion(s.opcion);
    }
}

void Escena_Fanfarria(void)
{
    s.fanfarria = 1;
}

void Escena_SinMusica(s32 si)
{
    s.sin_musica = si;
}

/* ---- El bucle ---- */

static void preparar_logo(void)
{
    MTexRes *res;

    s.titulo = Sprite_Unpack((u32 *)MPACK_AT(gMenuArc1, 1), NULL, NULL);
    if (s.titulo == NULL)
        return;
    res = (MTexRes *)MPACK_AT(s.titulo, 5);
    Res_RelocateOffsets(&res, res, res);
    Dibujos_Logo(MTEX(res, 0));
}

void Escena_Correr(const char *datos)
{
    static const s32 ORDEN[] = { OPC_ABRIR, OPC_SALIDA, OPC_DISCO, OPC_PSP, OPC_CONVERTIR, OPC_ABRIR };
    s32 i;

    Juego_Iniciar(datos);
    gSaveData->unlockFlags &= ~0x7F;
    MainMenu_Init(SECCION);
    for (i = 0; i < 6; i++)
        gMainMenu->items[i] = ORDEN[i];
    gMainMenu->itemCount = 6;
    gMainMenu->top = 0;
    gMainMenu->guide = -1;
    gMainMenu->voiceLine = 0;
    preparar_logo();
    poner_texto();
    MsgWin_SetText(s.bloque);
    ColorFade_StartIn(0, 0, 0, 0x14);
    if (!s.sin_musica)
        Bgm_Play(0x10B16);
    while (!s.salir) {
        s32 bolas;

        Gfx_BeginFrame();
        Pad_Update();
        Snd_Update();
        ColorFade_Update();
        if (s.texto_nuevo)
            poner_texto();
        if (s.fanfarria && s.visto >= 1) {
            s.fanfarria = 0;
            StreamSe_PlayDefault(0, EFECTO_FANFARRIA);
        }
        s.visto = s.progreso < s.visto ? s.progreso : fminf(s.progreso, s.visto + 0.004f);
        bolas = s.visto <= 0 ? 0 : fminf(7, floorf(s.visto * 7) + 1);
        gSaveData->unlockFlags = (gSaveData->unlockFlags & ~0x7F) | ((1 << bolas) - 1);
        MainMenu_Update();
        MainMenu_Draw();
        ColorFade_Draw();
        Gfx_EndFrame(1);
        Dma_Flush();
        entrada();
        if (s.visto >= 1 && !s.brillan)
            MainMenu_StartBallLoops();
        s.brillan = s.visto >= 1;
    }
}

void Anota_CuadroTerminado(void)
{
    Programa_Cuadro();
}
