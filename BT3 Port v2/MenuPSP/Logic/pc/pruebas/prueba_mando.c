/* Pruebas del mando: de los botones de la PSP a las palabras gamePressed y gameRepeat que leen los menús, pasando por el
 * Pad_Update de consola.c y el game_pad.c original. Cada prueba va en su proceso: mando.c recuerda el arranque. */
#undef NDEBUG
#include <assert.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/wait.h>
#include <unistd.h>

#include "dib.h"
#include "mando.h"
#include "programa.h"
#include "sys/game_pad.h"

static u32 botones;
static s32 stick_x = MANDO_CENTRO, stick_y = MANDO_CENTRO;

u32 Mando_LeerBotones(void)
{
    return Mando_Procesar(botones, stick_x, stick_y);
}

void Registro(const char *formato, ...)
{
    (void)formato;
}

void Error_Archivo(const char *nombre)
{
    (void)nombre;
    abort();
}

void Anota_CuadroTerminado(void)
{
}

/* Un cuadro: lo que los menús ven como recién pulsado. */
static u32 cuadro(u32 b)
{
    botones = b;
    Pad_Update();
    return gPad[0].gamePressed;
}

static void soltar(s32 cuadros)
{
    while (cuadros-- > 0)
        assert(cuadro(0) == 0);
}

static void iniciar(void)
{
    Pad_Init();
    Pad_SetRepeat(0x28, 3);     /* como Progress_Main */
}

static void mantenido_al_arrancar(void)
{
    s32 i;

    iniciar();
    for (i = 0; i < 200; i++) {
        assert(cuadro(MANDO_PSP_EQUIS) == 0);
        assert(gPad[0].gameHeld == 0 && gPad[0].gameRepeat == 0);
    }
    soltar(1);
    assert(cuadro(MANDO_PSP_EQUIS) == PADG_CROSS);
    assert(cuadro(MANDO_PSP_EQUIS) == 0 && gPad[0].gameHeld == PADG_CROSS);
}

/* La primera lectura sale vacía, y mientras tanto otro botón se puede usar. */
static void mantenido_con_lectura_vacia(void)
{
    s32 i;

    iniciar();
    soltar(2);
    for (i = 0; i < 50; i++)
        assert(cuadro(MANDO_PSP_EQUIS) == 0);
    assert(cuadro(MANDO_PSP_EQUIS | MANDO_PSP_ABAJO) == (PADG_DOWN | PADG_DOWN2));
    assert(cuadro(MANDO_PSP_EQUIS) == 0);
    soltar(1);
    assert(cuadro(MANDO_PSP_EQUIS) == PADG_CROSS);
}

/* El primer aviso, al pulsar; después los da Pad_CalcRepeat: a los D + 1 cuadros y cada I + 1. */
static void repeticion(void)
{
    s32 i;

    iniciar();
    soltar(MANDO_CUADROS_ARRANQUE);
    for (i = 0; i < 120; i++) {
        s32 toca = i == 0 || (i >= 0x29 && (i - 0x29) % 4 == 0);

        cuadro(MANDO_PSP_ABAJO);
        assert(gPad[0].gameRepeat == (toca ? PADG_DOWN | PADG_DOWN2 : 0u));
    }
}

static u32 con_stick(s32 x, s32 y)
{
    u32 r;

    stick_x = x;
    stick_y = y;
    r = cuadro(0);
    stick_x = stick_y = MANDO_CENTRO;
    soltar(1);
    return r;
}

static void stick(void)
{
    iniciar();
    soltar(MANDO_CUADROS_ARRANQUE);
    assert(con_stick(128 + 63, 128) == 0 && con_stick(128 - 63, 128) == 0);
    assert(con_stick(128, 128 + 63) == 0 && con_stick(128, 128 - 63) == 0);
    assert(con_stick(128 + 64, 128) == (PADG_RIGHT | PADG_RIGHT2));
    assert(con_stick(128 - 64, 128) == (PADG_LEFT | PADG_LEFT2));
    assert(con_stick(128, 128 + 64) == (PADG_DOWN | PADG_DOWN2));
    assert(con_stick(128, 128 - 64) == (PADG_UP | PADG_UP2));
    assert(con_stick(0, 128) == (PADG_LEFT | PADG_LEFT2) && con_stick(255, 128) == (PADG_RIGHT | PADG_RIGHT2));
    /* en diagonal, solo el eje mayor */
    assert(con_stick(128 + 70, 128 + 100) == (PADG_DOWN | PADG_DOWN2));
    assert(con_stick(128 - 100, 128 + 70) == (PADG_LEFT | PADG_LEFT2));
}

static void botones_de_la_psp(void)
{
    static const u32 PARES[][2] = {
        { MANDO_PSP_EQUIS, PADG_CROSS }, { MANDO_PSP_CIRCULO, PADG_CIRCLE }, { MANDO_PSP_CUADRADO, PADG_SQUARE },
        { MANDO_PSP_TRIANGULO, PADG_TRIANGLE }, { MANDO_PSP_START, PADG_START }, { MANDO_PSP_SELECT, PADG_SELECT },
        { MANDO_PSP_L, PADG_L1 }, { MANDO_PSP_R, PADG_R1 }, { MANDO_PSP_ARRIBA, PADG_UP | PADG_UP2 },
        { MANDO_PSP_ABAJO, PADG_DOWN | PADG_DOWN2 }, { MANDO_PSP_IZQUIERDA, PADG_LEFT | PADG_LEFT2 },
        { MANDO_PSP_DERECHA, PADG_RIGHT | PADG_RIGHT2 },
        { 0xFF0000, 0 },        /* HOME, HOLD, volumen... */
    };
    u32 i;

    iniciar();
    soltar(MANDO_CUADROS_ARRANQUE);
    for (i = 0; i < sizeof PARES / sizeof PARES[0]; i++) {
        assert(cuadro(PARES[i][0]) == PARES[i][1]);
        soltar(1);
    }
}

int main(void)
{
    static void (*const PRUEBAS[])(void) = {
        mantenido_al_arrancar, mantenido_con_lectura_vacia, repeticion, stick, botones_de_la_psp,
    };
    s32 total = sizeof PRUEBAS / sizeof PRUEBAS[0];
    s32 i, estado, bien = 0;

    for (i = 0; i < total; i++) {
        pid_t hijo = fork();

        assert(hijo >= 0);
        if (hijo == 0) {
            PRUEBAS[i]();
            exit(0);
        }
        assert(waitpid(hijo, &estado, 0) == hijo);
        bien += estado == 0;
    }
    if (bien != total)
        return 1;
    printf("%d pruebas OK\n", bien);
    return 0;
}
