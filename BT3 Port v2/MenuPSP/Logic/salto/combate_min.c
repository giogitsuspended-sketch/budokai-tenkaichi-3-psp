/* Fase 0: combate mínimo. Lee el traspaso, comprueba los datos, pone el resultado y vuelve al menú. */
#include <pspkernel.h>
#include <pspdebug.h>
#include <psprtc.h>

#include <stdio.h>
#include <string.h>

#include "salto.h"

PSP_MODULE_INFO("BT3COMBATE_MIN", PSP_MODULE_USER, 1, 0);
PSP_MAIN_THREAD_ATTR(PSP_THREAD_ATTR_USER);
PSP_HEAP_SIZE_KB(1024);

#define GRANATE 0xFF301040
#define ROJO 0xFF101070

static Traspaso sTraspaso;
static EstadoSerie sEstado;
static char sAviso[96] = "";
static u32 sColor = GRANATE;

static void dibujar(void)
{
    Pantalla_Empezar(sColor);
    pspDebugScreenPrintf("  BT3 - PRUEBA DE SALTO (FASE 0) - COMBATE\n\n\n");
    pspDebugScreenPrintf("  Vuelta:         %u de %d\n\n", (unsigned)sTraspaso.vuelta, SALTO_VUELTAS);
    pspDebugScreenPrintf("  Ultimo salto:   %d ms\n\n", (int)sEstado.ultimo_ms);
    pspDebugScreenPrintf("  Salto maximo:   %d ms\n\n", (int)sEstado.maximo_ms);
    pspDebugScreenPrintf("  Memoria libre:  %d KB\n\n\n", (int)(sceKernelTotalFreeMemSize() / 1024));
    pspDebugScreenPrintf("  %s\n\n", sAviso);
    if (gRegistroMal)
        pspDebugScreenPrintf("  NO SE PUEDE ESCRIBIR registro.txt. Haz una foto.\n");
    Pantalla_Mostrar();
}

/* No hay a dónde volver: el aviso se queda en pantalla hasta que se salga con HOME. */
static void parar(const char *aviso)
{
    sColor = ROJO;
    snprintf(sAviso, sizeof sAviso, "%s", aviso);
    Registro_Anotar("%s", sAviso);
    for (;;)
        dibujar();
}

int main(int argc, char **argv)
{
    static char aviso[96];
    u64 primer_cuadro;
    s32 ms, mal, r;
    u32 i;

    Salto_Iniciar(argc, argv);
    Pantalla_Iniciar();
    dibujar();
    sceRtcGetCurrentTick(&primer_cuadro);

    r = Salto_Recibir(&sTraspaso, TR_A_COMBATE, primer_cuadro, &ms);
    if (r != TR_OK) {
        Registro_Anotar("combate: lectura del traspaso %d, argumentos %d", (int)r, argc);
        memset(&sTraspaso, 0, sizeof sTraspaso);
        if (argc < 2)
            parar("Este programa no se abre solo. Sal con HOME y abre BT3 menu.");
        snprintf(aviso, sizeof aviso, "FALLO: no llegaron los datos del menu, lectura %d", (int)r);
        parar(aviso);
    }
    memcpy(&sEstado, sTraspaso.eventos, sizeof sEstado);
    sEstado.ultimo_ms = ms;
    if (ms > sEstado.maximo_ms)
        sEstado.maximo_ms = ms;
    mal = Patron_Comprobar(&sTraspaso);
    sEstado.fallo = mal >= 0;
    Registro_Anotar("vuelta %u: menu a combate %d ms, maximo %d ms, lectura 0, patron %d, libre %d KB, argumentos %d, ruta %s",
                    (unsigned)sTraspaso.vuelta, (int)ms, (int)sEstado.maximo_ms, (int)mal,
                    (int)(sceKernelTotalFreeMemSize() / 1024), argc, argc > 0 ? argv[0] : "(ninguna)");

    for (i = 0; i < SALTO_PAUSA; i++)
        dibujar();

    for (i = 0; i < sizeof sTraspaso.resultado; i++)
        sTraspaso.resultado[i] = (u8)(sTraspaso.vuelta + i);
    memcpy(sTraspaso.eventos, &sEstado, sizeof sEstado);
    r = Salto_Enviar(&sTraspaso, TR_A_MENU, SALTO_CARPETA_MENU);
    Pantalla_Iniciar();
    snprintf(aviso, sizeof aviso, "FALLO en la vuelta %u: no se pudo volver, codigo 0x%08X", (unsigned)sTraspaso.vuelta, (unsigned)r);
    parar(aviso);
    return 0;
}
