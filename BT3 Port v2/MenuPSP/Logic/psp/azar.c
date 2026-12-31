/* Para medir en PPSSPP (construir.sh azar): botones al azar desde el modo que diga modo.txt, con todo abierto. No es para la consola:
 * guardaría la partida así. */
#ifdef MENU_AZAR
#include <stdio.h>
#include <stdlib.h>

#include "common.h"
#include "battle/view_a.h"
#include "sys/pad.h"
#include "sys/save.h"

extern ViewProgress *gProgress;

void Movie_PlayOpening(void);
void Movie_PlayEnding(void);
u32 Azar_Botones(void);
void Azar_Empezar(const char *ruta);

extern s32 gVideoCorto;         /* video_psp.c */
static s32 sVideo;

u32 Azar_Botones(void)
{
    static const u32 BOTONES[] = { PAD_UP, PAD_DOWN, PAD_LEFT, PAD_RIGHT, PAD_UP, PAD_DOWN, PAD_LEFT, PAD_RIGHT, PAD_CROSS, PAD_CROSS,
                                   PAD_CROSS, PAD_CROSS, PAD_CROSS, PAD_CROSS, PAD_TRIANGLE, PAD_CIRCLE, PAD_SQUARE, PAD_L1, PAD_R1,
                                   PAD_START };
    static u32 semilla = 12345;
    static s32 espera = 120;

    if (sVideo || --espera > 0)
        return 0;
    semilla = semilla * 1103515245 + 12345;
    espera = 3 + (semilla >> 16) % 24;
    semilla = semilla * 1103515245 + 12345;
    return BOTONES[(semilla >> 16) % (sizeof BOTONES / sizeof BOTONES[0])];
}

void Azar_Empezar(const char *ruta)
{
    char texto[8] = "38";
    FILE *f;

    f = fopen(ruta, "r");
    if (f != NULL) {
        fgets(texto, sizeof texto, f);
        fclose(f);
    }
    gProgress->mode = atoi(texto);
    if (gProgress->mode == 2 || gProgress->mode == 3 || gProgress->mode == 5 || gProgress->mode == 9) {
        /* un vídeo entero; con 5, los dos seguidos, y con 9, tres segundos de cada uno */
        gVideoCorto = gProgress->mode == 9;
        sVideo = 1;
        if (gProgress->mode != 3)
            Movie_PlayOpening();
        if (gProgress->mode != 2)
            Movie_PlayEnding();
        sVideo = 0;
        gProgress->mode = 38;
    }
    gProgress->flags &= ~PROGRESS_FLAG_40;
    Save_UnlockAll(gSaveData);
}
#endif
