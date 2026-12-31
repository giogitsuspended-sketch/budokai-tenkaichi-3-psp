#include "mando.h"
#include "sys/pad.h"

static const u32 PARES[][2] = {
    { MANDO_PSP_SELECT, PAD_SELECT }, { MANDO_PSP_START, PAD_START }, { MANDO_PSP_ARRIBA, PAD_UP },
    { MANDO_PSP_DERECHA, PAD_RIGHT }, { MANDO_PSP_ABAJO, PAD_DOWN }, { MANDO_PSP_IZQUIERDA, PAD_LEFT },
    { MANDO_PSP_L, PAD_L1 }, { MANDO_PSP_R, PAD_R1 }, { MANDO_PSP_TRIANGULO, PAD_TRIANGLE },
    { MANDO_PSP_CIRCULO, PAD_CIRCLE }, { MANDO_PSP_EQUIS, PAD_CROSS }, { MANDO_PSP_CUADRADO, PAD_SQUARE },
};

/* Solo el eje mayor, como el Pad_Update original con sus sticks. */
static u32 direccion(s32 x, s32 y)
{
    s32 ax, ay;

    x -= MANDO_CENTRO;
    y -= MANDO_CENTRO;
    ax = x < 0 ? -x : x;
    ay = y < 0 ? -y : y;
    if (ax < MANDO_UMBRAL && ay < MANDO_UMBRAL)
        return 0;
    if (ax >= ay)
        return x < 0 ? PAD_LEFT : PAD_RIGHT;
    return y < 0 ? PAD_UP : PAD_DOWN;
}

u32 Mando_Procesar(u32 botones, s32 stick_x, s32 stick_y)
{
    static s32 lecturas;
    static u32 retenidos;       /* pulsados desde el arranque y sin soltar todavía */
    u32 pad = direccion(stick_x, stick_y);
    u32 i;

    for (i = 0; i < sizeof PARES / sizeof PARES[0]; i++)
        if (botones & PARES[i][0])
            pad |= PARES[i][1];
    if (lecturas < MANDO_CUADROS_ARRANQUE) {
        lecturas++;
        retenidos |= pad;
    }
    retenidos &= pad;
    return pad & ~retenidos;
}
