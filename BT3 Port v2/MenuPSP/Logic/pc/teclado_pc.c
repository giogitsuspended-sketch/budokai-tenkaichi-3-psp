/* En las pruebas del PC no hay teclado: escribe un nombre fijo a los diez cuadros. */
#include "teclado.h"

#include <stdio.h>

static char *sTexto;
static s32 sTam, sQuedan;

s32 Teclado_Abrir(const char *titulo, char *texto, s32 tam)
{
    (void)titulo;
    sTexto = texto;
    sTam = tam;
    sQuedan = 10;
    return 1;
}

s32 Teclado_Paso(void)
{
    if (sQuedan == 0)
        return 0;
    if (--sQuedan > 0)
        return 1;
    snprintf(sTexto, sTam, "%s", "Kakarot_9000 WW");
    return 2;
}

void Teclado_Apodo(char *texto, s32 tam)
{
    snprintf(texto, tam, "%s", "PSP");
}
