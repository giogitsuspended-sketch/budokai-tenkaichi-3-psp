/* sceUtilityOsk. Se avanza y se dibuja en el mismo sitio del cuadro que la utilidad de guardar (Dib_Utilidad, dib_ge.h). */
#include "teclado.h"

#define PSP_LEGACY_TYPES_DEFINED        /* los tipos u8, s32... son los del juego (port_compat.h) */
#include <pspkernel.h>
#include <psputility.h>
#include <psputility_osk.h>
#include <string.h>

#include "dib_ge.h"
#include "guardado.h"
#include "programa.h"

#define LARGO 32

static SceUtilityOskParams sParam;
static SceUtilityOskData sDato;
static unsigned short sTitulo[48], sAntes[LARGO], sEscrito[LARGO];
static char *sTexto;
static s32 sTam, sEstado, sCerrando;    /* sEstado: 0, cerrado; 1, abierto; 2, acabado */
static s32 sCambiado;

static void a_ucs2(unsigned short *sal, s32 tam, const char *s)
{
    s32 i;

    for (i = 0; s[i] != 0 && i < tam - 1; i++)
        sal[i] = (u8)s[i];
    sal[i] = 0;
}

/* Solo ASCII visible y sin espacios a los lados. */
static s32 a_ascii(char *sal, s32 tam, const unsigned short *s)
{
    s32 n = 0;

    for (; *s != 0 && n < tam - 1; s++)
        if (*s > 32 && *s < 127)
            sal[n++] = (char)*s;
        else if (*s == 32 && n > 0)
            sal[n++] = ' ';
    while (n > 0 && sal[n - 1] == ' ')
        n--;
    sal[n] = 0;
    return n;
}

static void acabado(void)
{
    char nuevo[LARGO];

    sCambiado = sParam.base.result == 0 && sDato.result == PSP_UTILITY_OSK_RESULT_CHANGED && a_ascii(nuevo, sTam < LARGO ? sTam : LARGO, sEscrito) > 0 &&
                strcmp(nuevo, sTexto) != 0;
    if (sCambiado)
        strcpy(sTexto, nuevo);
    sEstado = 2;
    Dib_Utilidad(NULL, 0);
}

static void avanzar(void)
{
    switch (sceUtilityOskGetStatus()) {
    case PSP_UTILITY_DIALOG_VISIBLE:
        sceUtilityOskUpdate(1);
        break;
    case PSP_UTILITY_DIALOG_QUIT:
        if (!sCerrando)
            sceUtilityOskShutdownStart();
        sCerrando = 1;
        break;
    case PSP_UTILITY_DIALOG_FINISHED:
    case PSP_UTILITY_DIALOG_NONE:
        acabado();
        break;
    }
}

s32 Teclado_Abrir(const char *titulo, char *texto, s32 tam)
{
    s32 r;

    if (sEstado != 0 || Guardado_Ocupado())
        return 0;
    sTexto = texto;
    sTam = tam;
    a_ucs2(sTitulo, 48, titulo);
    a_ucs2(sAntes, LARGO, texto);
    memset(sEscrito, 0, sizeof sEscrito);
    memset(&sDato, 0, sizeof sDato);
    sDato.language = PSP_UTILITY_OSK_LANGUAGE_DEFAULT;
    sDato.inputtype = PSP_UTILITY_OSK_INPUTTYPE_LATIN_DIGIT | PSP_UTILITY_OSK_INPUTTYPE_LATIN_SYMBOL | PSP_UTILITY_OSK_INPUTTYPE_LATIN_LOWERCASE |
                      PSP_UTILITY_OSK_INPUTTYPE_LATIN_UPPERCASE;
    sDato.lines = 1;
    sDato.unk_24 = 1;
    sDato.desc = sTitulo;
    sDato.intext = sAntes;
    sDato.outtextlength = LARGO;
    sDato.outtextlimit = (tam < LARGO ? tam : LARGO) - 1;
    sDato.outtext = sEscrito;
    memset(&sParam, 0, sizeof sParam);
    sParam.base.size = sizeof sParam;
    sParam.base.language = PSP_SYSTEMPARAM_LANGUAGE_ENGLISH;
    sParam.base.buttonSwap = PSP_UTILITY_ACCEPT_CROSS;
    sParam.base.graphicsThread = 0x11;
    sParam.base.accessThread = 0x13;
    sParam.base.fontThread = 0x12;
    sParam.base.soundThread = 0x10;
    sParam.datacount = 1;
    sParam.data = &sDato;
    sceKernelDcacheWritebackInvalidateAll();
    r = sceUtilityOskInitStart(&sParam);
    if (r < 0) {
        Registro("teclado: no se abre (0x%08X)", (unsigned)r);
        return 0;
    }
    sCerrando = 0;
    sCambiado = 0;
    sEstado = 1;
    Dib_Utilidad(avanzar, 1);
    return 1;
}

s32 Teclado_Paso(void)
{
    if (sEstado != 2)
        return sEstado;
    sEstado = 0;
    return sCambiado ? 2 : 0;
}

void Teclado_Apodo(char *texto, s32 tam)
{
    char apodo[128];
    unsigned short w[128];

    apodo[0] = 0;
    if (sceUtilityGetSystemParamString(PSP_SYSTEMPARAM_ID_STRING_NICKNAME, apodo, sizeof apodo) != 0)
        apodo[0] = 0;
    apodo[sizeof apodo - 1] = 0;
    a_ucs2(w, 128, apodo);              /* de UTF-8 solo quedan las letras ASCII */
    a_ascii(texto, tam, w);
}
