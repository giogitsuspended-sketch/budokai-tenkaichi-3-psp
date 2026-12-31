/* En el PC no hay GE: las escenas en 3D (psp/escena3d.c), sin modelos. Las pantallas funcionan enteras sin ellos. */
#include "common.h"
#include "programa.h"
#include "battle/view_a.h"
#include "sys/adx.h"
#include "sys/fade.h"

static s32 sVisor, sEscena;

void ChrView_Init(void)
{
    sVisor = 0;
}

void ChrView_Term(void)
{
}

s32 ChrView_Show(s32 chara, s32 costume, s32 damaged)
{
    TRAZA("ChrView_Show %d %d %d: sin modelo", chara, costume, damaged);
    sVisor = 1;
    return 1;
}

s32 ChrView_Hide(void)
{
    sVisor = 0;
    return 1;
}

s32 ChrView_IsVisible(void)
{
    return sVisor;
}

void ChrView_Update(void)
{
}

void ShenScene_Init(s32 dragon)
{
    Registro("ShenScene_Init %d: sin el dragon", dragon);
    sEscena = 1;
    Fade_Start(0, 1, 1.0f);
}

void ShenScene_Term(void)
{
    Adx_StopAll();
    Fade_ResetAll();
}

/* 1, a la espera; 2, acabada. */
s32 ShenScene_GetState(void)
{
    return sEscena;
}

void ShenScene_SetState(s32 estado)
{
    if (estado == 3)
        sEscena = 2;
}

void ShenScene_Update(void)
{
}
