/* Fase 0: menú mínimo. X hace una ida y vuelta al combate; START encadena 20. */
#include <pspkernel.h>
#include <pspctrl.h>
#include <pspdebug.h>
#include <psprtc.h>

#include <errno.h>
#include <stdio.h>
#include <string.h>

#include "salto.h"

PSP_MODULE_INFO("BT3MENU_MIN", PSP_MODULE_USER, 1, 0);
PSP_MAIN_THREAD_ATTR(PSP_THREAD_ATTR_USER);
PSP_HEAP_SIZE_KB(1024);

#define AZUL 0xFF402010
#define VERDE 0xFF205010
#define ROJO 0xFF101070

static Traspaso sTraspaso;
static EstadoSerie sEstado;
static char sAviso[96] = "";
static u32 sColor = AZUL;

static void dibujar(void)
{
    Pantalla_Empezar(sColor);
    pspDebugScreenPrintf("  BT3 - PRUEBA DE SALTO (FASE 0) - MENU\n\n\n");
    pspDebugScreenPrintf("  Vuelta:         %u de %d\n\n", (unsigned)sTraspaso.vuelta, SALTO_VUELTAS);
    pspDebugScreenPrintf("  Ultimo salto:   %d ms\n\n", (int)sEstado.ultimo_ms);
    pspDebugScreenPrintf("  Salto maximo:   %d ms\n\n", (int)sEstado.maximo_ms);
    pspDebugScreenPrintf("  Memoria libre:  %d KB\n\n\n", (int)(sceKernelTotalFreeMemSize() / 1024));
    if (sEstado.en_serie)
        pspDebugScreenPrintf("  Prueba en marcha. No toques nada.\n\n");
    else
        pspDebugScreenPrintf("  START: prueba completa (20 vueltas)\n\n  X: una sola vuelta      HOME: salir\n\n");
    pspDebugScreenPrintf("\n  %s\n\n", sAviso);
    if (gRegistroMal)
        pspDebugScreenPrintf("  NO SE PUEDE ESCRIBIR registro.txt. Haz una foto.\n");
    Pantalla_Mostrar();
}

static void fallo(const char *motivo, s32 codigo)
{
    sEstado.en_serie = 0;
    sColor = ROJO;
    snprintf(sAviso, sizeof sAviso, "FALLO en la vuelta %u: %s 0x%08X", (unsigned)sTraspaso.vuelta, motivo, (unsigned)codigo);
    Registro_Anotar("%s, maximo %d ms", sAviso, (int)sEstado.maximo_ms);
}

static void saltar(void)
{
    s32 r;

    sColor = AZUL;
    sAviso[0] = 0;
    sTraspaso.vuelta++;
    sEstado.fallo = 0;
    Patron_Poner(&sTraspaso);
    memset(sTraspaso.resultado, 0, sizeof sTraspaso.resultado);
    memcpy(sTraspaso.eventos, &sEstado, sizeof sEstado);
    r = Salto_Enviar(&sTraspaso, TR_A_COMBATE, SALTO_CARPETA_COMBATE);
    fallo("no se pudo saltar, codigo", r);
    Pantalla_Iniciar();
}

static void volver_del_combate(s32 ms, int argc)
{
    u32 i, malos = 0;
    s32 mal;
    u64 ahora;

    memcpy(&sEstado, sTraspaso.eventos, sizeof sEstado);
    sEstado.ultimo_ms = ms;
    if (ms > sEstado.maximo_ms)
        sEstado.maximo_ms = ms;
    mal = Patron_Comprobar(&sTraspaso);
    for (i = 0; i < sizeof sTraspaso.resultado; i++)
        malos += sTraspaso.resultado[i] != (u8)(sTraspaso.vuelta + i);
    Registro_Anotar("vuelta %u: combate a menu %d ms, maximo %d ms, lectura 0, patron %d, resultado %s, libre %d KB, argumentos %d",
                    (unsigned)sTraspaso.vuelta, (int)ms, (int)sEstado.maximo_ms, (int)mal,
                    malos ? "MAL" : "bien", (int)(sceKernelTotalFreeMemSize() / 1024), argc);

    if (sEstado.fallo) {
        fallo("datos danados al llegar al combate", TR_SUMA);
    } else if (mal >= 0) {
        fallo("datos danados al volver, posicion", mal);
    } else if (malos) {
        fallo("resultado danado, bytes", (s32)malos);
    } else if (sEstado.en_serie && sTraspaso.vuelta >= SALTO_VUELTAS) {
        sEstado.en_serie = 0;
        sColor = VERDE;
        /* tras cada salto el firmware reinicia el reloj: la media de la serie sirve para contrastar */
        sceRtcGetCurrentTick(&ahora);
        Registro_Anotar("serie completa en %d ms, media por salto con sus pantallas %d ms",
                        (int)((ahora - sEstado.inicio) / 1000),
                        (int)((ahora - sEstado.inicio) / 1000 / (2 * SALTO_VUELTAS)));
        snprintf(sAviso, sizeof sAviso, "%d de %d, maximo %d ms", SALTO_VUELTAS, SALTO_VUELTAS, (int)sEstado.maximo_ms);
        Registro_Anotar("%s", sAviso);
    }
}

static void crear(const char *ruta)
{
    FILE *f = fopen(ruta, "wb");

    if (f) {
        fputc('x', f);
        fclose(f);
    }
}

/* Traspaso_Escribir solo dice si pudo o no: aquí se ve qué hace cada llamada en esta tarjeta. */
static void probar_archivos(void)
{
    static char tmp[256], bin[256];
    int libre, ocupado, borrar, tras_borrar, e_libre, e_ocupado, e_tras;

    Salto_Ruta(tmp, sizeof tmp, SALTO_CARPETA_MENU, "prueba.tmp");
    Salto_Ruta(bin, sizeof bin, SALTO_CARPETA_MENU, "prueba.bin");
    remove(bin);
    errno = 0;
    crear(tmp);
    libre = rename(tmp, bin);
    e_libre = errno;
    crear(bin);
    crear(tmp);
    errno = 0;
    ocupado = rename(tmp, bin);
    e_ocupado = errno;
    crear(tmp);
    errno = 0;
    borrar = remove(bin);
    tras_borrar = rename(tmp, bin);
    e_tras = errno;
    remove(tmp);
    remove(bin);
    Registro_Anotar("archivos: rename a nombre libre %d (errno %d), sobre uno existente %d (errno %d), "
                    "remove %d y rename %d (errno %d)",
                    libre, e_libre, ocupado, e_ocupado, borrar, tras_borrar, e_tras);
}

int main(int argc, char **argv)
{
    u64 primer_cuadro;
    s32 ms, r;
    int cuadros = 0;
    u32 pulsados;

    Salto_Iniciar(argc, argv);
    Pantalla_Iniciar();
    dibujar();
    sceRtcGetCurrentTick(&primer_cuadro);

    r = Salto_Recibir(&sTraspaso, TR_A_MENU, primer_cuadro, &ms);
    remove(gRutaTraspaso); /* así el próximo arranque desde el XMB empieza de cero */
    if (r == TR_OK) {
        volver_del_combate(ms, argc);
    } else if (argc > 1 || (r != TR_NO_EXISTE && r != SALTO_IGNORADO)) {
        /* el menú borra el traspaso al arrancar: uno dañado solo puede venir de un salto que salió mal,
         * aunque el firmware no haya pasado argv[1] */
        memset(&sTraspaso, 0, sizeof sTraspaso);
        sColor = ROJO;
        snprintf(sAviso, sizeof sAviso, "FALLO: no llegaron los datos del combate, lectura %d", (int)r);
        Registro_Anotar("%s, argumentos %d", sAviso, argc);
    } else {
        memset(&sTraspaso, 0, sizeof sTraspaso);
        Registro_Nuevo();
        Registro_Anotar("arranque del menu, compilado %s %s, firmware 0x%08X, libre %d KB, argumentos %d, ruta %s",
                        __DATE__, __TIME__, (unsigned)sceKernelDevkitVersion(),
                        (int)(sceKernelTotalFreeMemSize() / 1024), argc, argc > 0 ? argv[0] : "(ninguna)");
        Registro_Anotar("lectura del traspaso al arrancar: %d (lo normal es %d)", (int)r, TR_NO_EXISTE);
        probar_archivos();
    }

    for (;;) {
        dibujar();
        if (sEstado.en_serie) {
            if (++cuadros >= SALTO_PAUSA)
                saltar();
            continue;
        }
        pulsados = Salto_Pulsados();
        if (pulsados & PSP_CTRL_START) {
            memset(&sEstado, 0, sizeof sEstado);
            sTraspaso.vuelta = 0;
            sEstado.en_serie = 1;
            cuadros = 0;
            sColor = AZUL;
            sAviso[0] = 0;
            sceRtcGetCurrentTick(&sEstado.inicio);
            Registro_Anotar("START: serie de %d vueltas", SALTO_VUELTAS);
        } else if (pulsados & PSP_CTRL_CROSS) {
            Registro_Anotar("X: una vuelta");
            saltar();
        }
    }
}
