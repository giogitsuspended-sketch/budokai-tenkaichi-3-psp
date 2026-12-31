/* Una pantalla propia, sin nada del original: los menús han dejado preparada una pelea y aquí se elige cómo acaba. Escribe en
 * BattleResult lo mismo que dejaría el combate (battle/battle_load.c, BattleResult_Finish), y Progress_Main sigue por la pantalla que
 * toque.
 *
 * Lo que se gana así no es de verdad, pero la partida se guarda igual: por eso el cursor empieza en salir. */
#include "simulado.h"

#include <stdio.h>
#include <string.h>

#include "consola.h"
#include "dib.h"
#include "programa.h"
#include "recoloca.h"
#include "battle/battle_setup.h"
#include "sys/pad.h"

extern u8 *gProgress;
#define MODO (*(s32 *)(gProgress + 0x18))       /* ViewProgress.mode: su cabecera choca con la de la pelea */

void Gfx_BeginFrame(void);
void Gfx_EndFrame(s32 vsyncs);
void Pad_Update(void);
void Snd_Update(void);
void Snd_PlaySe(s32 banco, s32 n);
void Font_FlushAll(void);
void Font_SetColor(u32 color);
void Font_SetScale(f32 escala);
void Font_SetAlign(s32 a);
void Font_PrintAsciiAt(s32 x, s32 y, char *texto);
s32 sceGsSyncPath(s32 mode, u16 timeout);

enum { VICTORIA, DERROTA, SALIR, CUANTAS };

static void escribir(s32 eleccion)
{
    BattleResult *r = Battle_GetResult();
    s32 modo = MODO;

    memset(r, 0, sizeof *r);
    r->clock.seconds = 45;
    r->frames = 1;
    if (eleccion == SALIR) {
        /* los motivos con que el menú de pausa sale a cada sitio (Progress_Main) */
        r->winner = BTL_RESULT_ABORT;
        r->unk8 = 1;
        r->reason = modo >= 38 && modo <= 45 ? 0x10 : modo >= 6 && modo <= 10 ? 0x800 : 8;
        return;
    }
    r->winner = eleccion == VICTORIA ? BTL_RESULT_WIN_P1 : BTL_RESULT_WIN_P2;
    r->reason = BTL_REASON_KO;
    r->health[eleccion == VICTORIA ? 0 : 1] = 75.0f;
}

s32 gSimuladoElige = -1;

void Simulado_Correr(const char *motivo)
{
    static char *const TEXTOS[CUANTAS] = { "Ganar", "Perder", "Salir de la pelea" };
    static char titulo[64], causa[64];
    static const f32 FONDO[4][2] = { { -200, 0 }, { 712, 0 }, { -200, 448 }, { 712, 448 } };
    static const s32 AZUL[4] = { 0x10, 0x18, 0x40, 0x80 };
    s32 cursor = SALIR, i, elegido = 0;

    Registro("pelea preparada: modo del menu %d, tipo %d, escenario %d, %d contra %d", (int)MODO, (int)Battle_GetMode(),
             (int)Battle_GetSetup()->rule.stage, (int)Battle_GetSetup()->sides[0].members[0].chara,
             (int)Battle_GetSetup()->sides[1].members[0].chara);
    snprintf(titulo, sizeof titulo, "Personaje %d contra %d, escenario %d", (int)Battle_GetSetup()->sides[0].members[0].chara,
             (int)Battle_GetSetup()->sides[1].members[0].chara, (int)Battle_GetSetup()->rule.stage);
    if (Battle_GetSetup()->sides[0].memberCount == 0)       /* las de la historia las prepara el guion del combate */
        snprintf(titulo, sizeof titulo, "Pelea de Dragon History");
    snprintf(causa, sizeof causa, "Motivo: %s.", motivo != NULL ? motivo : "sin combate");
    if (gSimuladoElige >= 0) {
        cursor = gSimuladoElige;
        elegido = 1;
    }
    while (!elegido) {
        Gfx_BeginFrame();
        Pad_Update();
        Snd_Update();
        if (gPad[0].gamePressed & PADG_UP)
            cursor = (cursor + CUANTAS - 1) % CUANTAS;
        if (gPad[0].gamePressed & PADG_DOWN)
            cursor = (cursor + 1) % CUANTAS;
        if (gPad[0].gamePressed & (PADG_UP | PADG_DOWN))
            Snd_PlaySe(1, 0);
        if (gPad[0].gamePressed & PADG_CROSS) {
            Snd_PlaySe(1, 1);
            elegido = 1;
        }
        Dib_Recorte(0, 0, DIB_ANCHO, DIB_ALTO);
        Dib_Plano(FONDO, AZUL, 0);
        Font_SetAlign(0);
        Font_SetScale(1.0f);
        Font_SetColor(0x80808080);
        Font_PrintAsciiAt(40, 60, "PELEA SIMULADA");
        Font_PrintAsciiAt(40, 100, causa);
        Font_PrintAsciiAt(40, 130, titulo);
        for (i = 0; i < CUANTAS; i++) {
            Font_SetColor(i == cursor ? 0x80008080 : 0x80505050);
            Font_PrintAsciiAt(80, 200 + 40 * i, TEXTOS[i]);
        }
        Font_FlushAll();
        Gfx_EndFrame(1);
    }
    sceGsSyncPath(0, 0);
    escribir(cursor);
    Registro("pelea simulada: %s", TEXTOS[cursor]);
}
