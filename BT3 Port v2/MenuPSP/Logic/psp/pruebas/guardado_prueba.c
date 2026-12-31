/* Prueba de guardado_psp.c en la PSP o en PPSSPP, sin botones y sin datos del juego. Guarda, lee, guarda encima, busca una partida
 * que no existe, estropea la guardada y la recupera de la copia. La primera vez que se abre deja una partida; las siguientes
 * comprueba que la de la vez anterior sigue ahí. Deja el resultado en resultado.txt, junto al EBOOT, detrás de los anteriores.
 *
 * Usa su propia partida (BT3MENU9999), no la del menú. Ocupa memoria hasta dejar libre lo mismo que el menú, para que la utilidad
 * se encuentre con lo que se encontrará allí. */
#define PSP_LEGACY_TYPES_DEFINED
#include <pspdebug.h>
#include <pspdisplay.h>
#include <pspiofilemgr.h>
#include <pspkernel.h>
#include <psppower.h>
#include <pspsdk.h>

#include <stdarg.h>
#include <stdio.h>
#include <string.h>

#include "dib.h"
#include "dib_ge.h"
#include "guardado.h"
#include "programa.h"
#include "respaldo.h"

PSP_MODULE_INFO("BT3GUARDADO", 0, 1, 0);
PSP_MAIN_THREAD_ATTR(PSP_THREAD_ATTR_USER | PSP_THREAD_ATTR_VFPU);
PSP_HEAP_SIZE_KB(1024);

#define NOMBRE "9999"
#define PARTIDA "ms0:/PSP/SAVEDATA/BT3MENU" NOMBRE "/PARTIDA.BIN"
#define LIBRE_MENU 5500         /* KB libres en el menú, medidos en la consola: 5 575 */
#define LIBRE_MINIMO 3072       /* KB que tienen que quedar mientras tanto */
#define ESPERA 1500             /* cuadros */

static FILE *sSalida;
static s32 sFallos, sHechas, sMinima = 0x7FFFFFFF;
static char sBase[200];
static u8 sDatos[PARTIDA_TAM] __attribute__((aligned(64))), sLeidos[PARTIDA_TAM] __attribute__((aligned(64)));
static volatile s32 sSalir;

static void escribir(const char *formato, ...)
{
    va_list args;

    if (sSalida == NULL)
        return;
    va_start(args, formato);
    vfprintf(sSalida, formato, args);
    va_end(args);
    fputs("\r\n", sSalida);
}

static void anotar(const char *nombre, s32 bien, const char *formato, ...)
{
    char detalle[200];
    va_list args;

    va_start(args, formato);
    vsnprintf(detalle, sizeof detalle, formato, args);
    va_end(args);
    escribir("%s %-34s %s", bien ? "PASS" : "FAIL", nombre, detalle);
    sHechas++;
    sFallos += !bien;
}

void Registro(const char *formato, ...)
{
    char linea[300];
    va_list args;

    va_start(args, formato);
    vsnprintf(linea, sizeof linea, formato, args);
    va_end(args);
    escribir("     registro: %s", linea);
}

static s32 libre(void)
{
    return sceKernelTotalFreeMemSize() / 1024;
}

/* Una barra que va y viene: si se para, la operación para el cuadro. */
static void cuadro(void)
{
    static s32 n;
    const f32 x = 40 + (n % 240 < 120 ? n % 120 : 120 - n % 120) * 3;
    const f32 pt[4][2] = { { x, 180 }, { x + 72, 180 }, { x, 268 }, { x + 72, 268 } };
    static const s32 color[4] = { 0xFF, 0x90, 0x20, 0x80 };

    n++;
    Dib_EmpezarCuadro();
    Dib_Plano(pt, color, 0);
    Dib_TerminarCuadro(1);
}

static s32 operar(const char *nombre, s32 op, void *datos, s32 esperado)
{
    u32 inicio = sceKernelGetSystemTimeLow(), antes = Dib_Medida()->cuadros_perdidos, us;
    s32 r, i, libre_antes = libre();

    if (!Guardado_Pedir(op, datos, PARTIDA_TAM)) {
        anotar(nombre, 0, "ocupado");
        return GUA_FALLO;
    }
    for (i = 0; (r = Guardado_Paso()) == GUA_EN_CURSO && i < ESPERA; i++)
        cuadro();
    us = sceKernelGetSystemTimeLow() - inicio;
    if (Guardado_MemoriaMinima() < sMinima)
        sMinima = Guardado_MemoriaMinima();
    anotar(nombre, r == esperado && Dib_Medida()->cuadros_perdidos - antes <= 1, "resultado %d (esperado %d), %u ms, %d cuadros, %u perdidos, utilidad 0x%08X", (int)r,
           (int)esperado, (unsigned)(us / 1000), (int)i, (unsigned)(Dib_Medida()->cuadros_perdidos - antes),
           (unsigned)Guardado_Codigo());
    escribir("     memoria libre: %d KB antes, %d durante, %d despues", (int)libre_antes, (int)Guardado_MemoriaMinima(), (int)libre());
    Guardado_Anotar();
    for (i = 0; i < 30; i++)
        cuadro();
    return r;
}

/* Un patrón distinto cada vez, con su suma: vuelta va en los bytes 8 a 11. */
static void patron(u32 vuelta, u32 cual)
{
    u32 suma = 0;
    s32 i;

    for (i = 8; i < PARTIDA_TAM; i++)
        sDatos[i] = i * 13 + (i >> 7) + vuelta * 31 + cual * 101;
    memcpy(sDatos + 8, &vuelta, 4);
    for (i = 8; i < PARTIDA_TAM; i += 2)
        suma += sDatos[i] + (sDatos[i + 1] << 8);
    suma &= 0xFFFF;
    ((u32 *)sDatos)[0] = suma >> 8;
    ((u32 *)sDatos)[1] = suma & 0xFF;
}

static void iguales(const char *nombre)
{
    s32 i;

    for (i = 0; i < PARTIDA_TAM && sDatos[i] == sLeidos[i]; i++)
        ;
    anotar(nombre, i == PARTIDA_TAM, i == PARTIDA_TAM ? "16384 bytes iguales" : "distintos desde el byte %d", (int)i);
}

/* Como si se hubiera cortado la corriente: la mitad de atrás no vale. */
static void estropear(void)
{
    static u8 basura[64];
    SceUID f = sceIoOpen(PARTIDA, PSP_O_WRONLY, 0);
    s32 bien = 0;

    memset(basura, 0xA5, sizeof basura);
    if (f >= 0) {
        bien = sceIoLseek32(f, 0x2000, PSP_SEEK_SET) == 0x2000 && sceIoWrite(f, basura, sizeof basura) == sizeof basura;
        sceIoClose(f);
    }
    anotar("estropear el archivo", bien, "0x%08X", (unsigned)f);
}

static s32 hay(const char *archivo)
{
    SceIoStat estado;

    return sceIoGetstat(archivo, &estado) >= 0;
}

static int al_salir(int a, int b, void *c)
{
    (void)a;
    (void)b;
    (void)c;
    sSalir = 1;
    return 0;
}

static int al_dormir(int a, int estado, void *c)
{
    (void)a;
    (void)c;
    if (estado & (PSP_POWER_CB_SUSPENDING | PSP_POWER_CB_STANDBY))
        Guardado_Suspendido();
    if (estado & (PSP_POWER_CB_RESUMING | PSP_POWER_CB_RESUME_COMPLETE))
        Guardado_Reanudado();
    return 0;
}

static int hilo_home(SceSize args, void *argp)
{
    (void)args;
    (void)argp;
    pspSdkDisableFPUExceptions();
    sceKernelRegisterExitCallback(sceKernelCreateCallback("salir", al_salir, NULL));
    scePowerRegisterCallback(0, sceKernelCreateCallback("dormir", al_dormir, NULL));
    sceKernelSleepThreadCB();
    return 0;
}

int main(int argc, char **argv)
{
    static char ruta[256], icono[256], marca[256], copia[256];
    s32 sobra, no_escrito, primera;
    u32 vuelta = 0;
    SceUID hilo, f;
    char *barra;

    pspSdkDisableFPUExceptions();
    scePowerSetClockFrequency(333, 333, 166);
    hilo = sceKernelCreateThread("home", hilo_home, 0x11, 0x1000, PSP_THREAD_ATTR_USER, NULL);
    if (hilo >= 0)
        sceKernelStartThread(hilo, 0, NULL);
    snprintf(sBase, sizeof sBase, "%s", argc > 0 ? argv[0] : "");
    barra = strrchr(sBase, '/');
    *(barra != NULL ? barra + 1 : sBase) = 0;
    snprintf(ruta, sizeof ruta, "%sresultado.txt", sBase);
    snprintf(icono, sizeof icono, "%sicono_partida.png", sBase);
    snprintf(marca, sizeof marca, "%sya_se_ha_abierto.txt", sBase);
    snprintf(copia, sizeof copia, "%spartida.bak", sBase);
    sSalida = fopen(ruta, "a");

    escribir("======== Prueba del guardado, compilada %s %s, firmware 0x%08X", __DATE__, __TIME__, (unsigned)sceKernelDevkitVersion());
    escribir("     memoria libre: %d KB", (int)libre());
    sobra = libre() - LIBRE_MENU;
    if (sobra > 0) {
        f = sceKernelAllocPartitionMemory(PSP_MEMORY_PARTITION_USER, "relleno", PSP_SMEM_Low, sobra * 1024, NULL);
        anotar("ocupar la memoria del menu", f >= 0 && libre() <= LIBRE_MENU + 64, "quedan %d KB", (int)libre());
    }
    anotar("Dib_Iniciar", Dib_Iniciar() == 0, "-");
    Guardado_Iniciar(sBase, icono, NOMBRE);
    {
        u32 antes = sceKernelGetSystemTimeLow();
        s32 r = Guardado_HayTarjeta();

        antes = sceKernelGetSystemTimeLow() - antes;    /* se llama desde el hilo que dibuja */
        anotar("hay tarjeta", r == 1 && antes < 3000, "%u us", (unsigned)antes);
    }
    anotar("icono", hay(icono), "%s", icono);

    primera = !hay(marca);
    if (primera) {
        escribir("     primera vez: no se busca una partida anterior");
        f = sceIoOpen(marca, PSP_O_WRONLY | PSP_O_CREAT, 0777);
        if (f >= 0)
            sceIoClose(f);
    } else {
        operar("la partida de la vez anterior", GUA_LEER, sLeidos, GUA_BIEN);
        memcpy(&vuelta, sLeidos + 8, 4);
        patron(vuelta, 3);
        iguales("y es la que se dejo");
        escribir("     era la vez numero %u", (unsigned)vuelta);
    }
    vuelta++;

    patron(vuelta, 1);
    operar("guardar", GUA_ESCRIBIR, sDatos, GUA_BIEN);
    operar("buscarla", GUA_EXISTE, NULL, GUA_BIEN);
    operar("leer", GUA_LEER, sLeidos, GUA_BIEN);
    iguales("lo leido es lo guardado");
    patron(vuelta, 2);
    operar("guardar encima", GUA_ESCRIBIR, sDatos, GUA_BIEN);
    operar("leer otra vez", GUA_LEER, sLeidos, GUA_BIEN);
    iguales("lo leido es lo nuevo");

    Guardado_Iniciar(sBase, icono, "9998");
    operar("buscar una que no existe", GUA_EXISTE, NULL, GUA_NO_HAY);
    anotar("sitio libre", Guardado_LibreKB() > 61, "%d KB, ya descontado lo que ocupa la primera vez", (int)Guardado_LibreKB());
    operar("leer una que no existe", GUA_LEER, sLeidos, GUA_NO_HAY);
    Guardado_Iniciar(sBase, icono, NOMBRE);

    memset(sLeidos, 0, sizeof sLeidos);
    estropear();
    operar("leerla estropeada: de la copia", GUA_LEER, sLeidos, GUA_BIEN);
    iguales("y la copia esta entera");
    estropear();
    remove(copia);
    operar("estropeada y sin copia", GUA_LEER, sLeidos, GUA_DANADA);
    operar("sigue en su sitio", GUA_EXISTE, NULL, GUA_BIEN);

    patron(vuelta, 3);
    operar("guardar la de la proxima vez", GUA_ESCRIBIR, sDatos, GUA_BIEN);
    operar("y leerla", GUA_LEER, sLeidos, GUA_BIEN);
    iguales("es la misma");
    anotar("memoria durante las operaciones", sMinima >= LIBRE_MINIMO, "minimo %d KB (hacen falta %d)", (int)sMinima, LIBRE_MINIMO);
    escribir("%d comprobaciones, %d fallos, vez numero %u", (int)sHechas, (int)sFallos, (unsigned)vuelta);
    escribir("FIN");
    no_escrito = sSalida == NULL || ferror(sSalida);
    if (sSalida != NULL && fclose(sSalida) != 0)
        no_escrito = 1;

    Dib_Cerrar();
    pspDebugScreenInit();
    pspDebugScreenPrintf("\n  Prueba del guardado: vez numero %u\n\n  %d comprobaciones, %d fallos\n\n  %s\n\n", (unsigned)vuelta,
                         (int)sHechas, (int)sFallos, sFallos == 0 ? "TODO BIEN" : "HAY FALLOS");
    pspDebugScreenPrintf("  Memoria libre minima: %d KB\n\n  Pulsa HOME para salir\n", (int)sMinima);
    if (no_escrito)
        pspDebugScreenPrintf("\n  NO SE PUDO ESCRIBIR resultado.txt: haz una foto de esta pantalla\n");
    while (!sSalir)
        sceDisplayWaitVblankStart();
    sceKernelExitGame();
    return 0;
}
