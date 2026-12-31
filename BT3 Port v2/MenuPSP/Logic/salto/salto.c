/* Fase 0: salto entre programas y lo que necesitan los dos para dejar constancia de él. */
#include <pspkernel.h>
#include <pspaudio.h>
#include <pspctrl.h>
#include <pspdebug.h>
#include <pspdisplay.h>
#include <pspgu.h>
#include <psploadexec_kernel.h>
#include <psppower.h>
#include <psprtc.h>
#include <pspsdk.h>
#include <systemctrl.h>

#include <errno.h>
#include <stdarg.h>
#include <stdio.h>
#include <string.h>

#include "salto.h"

#define EDAD_MAXIMA_MS 60000        /* un traspaso más viejo es de una prueba anterior que no terminó */
#define ESPERA_TRAS_ACEPTAR 3000000 /* µs que se dan al firmware si acepta el salto y aun así devuelve el control */
#define CUADROS_SUELTO 10
#define BUFER 0x88000               /* 512 x 272 x 4 */

char gRutaTraspaso[256];
int gRegistroMal;

static char sBase[256];             /* carpeta que contiene la de este programa, con la barra final */
static char sRutaRegistro[256];
static char sRutaRegistroAnterior[256];
static u32 sLista[256] __attribute__((aligned(64)));
static u32 sBufer;

static int al_salir(int a, int b, void *c)
{
    (void)a; (void)b; (void)c;
    sceKernelExitGame();
    return 0;
}

static int hilo_home(SceSize args, void *argp)
{
    (void)args; (void)argp;
    pspSdkDisableFPUExceptions();
    sceKernelRegisterExitCallback(sceKernelCreateCallback("salir", al_salir, NULL));
    sceKernelSleepThreadCB();
    return 0;
}

void Salto_Ruta(char *ruta, int tam, const char *carpeta, const char *archivo)
{
    snprintf(ruta, tam, "%s%s/%s", sBase, carpeta, archivo);
}

void Salto_Iniciar(int argc, char **argv)
{
    char *barra;
    SceUID hilo;
    int i;

    /* en la PSP real una división entre cero detiene el programa si no se desactivan */
    pspSdkDisableFPUExceptions();
    scePowerSetClockFrequency(333, 333, 166);

    hilo = sceKernelCreateThread("home", hilo_home, 0x11, 0x1000, PSP_THREAD_ATTR_USER, NULL);
    if (hilo >= 0)
        sceKernelStartThread(hilo, 0, NULL);
    sceCtrlSetSamplingCycle(0);
    sceCtrlSetSamplingMode(PSP_CTRL_MODE_DIGITAL);

    /* de "ms0:/PSP/GAME/BT3MENU/EBOOT.PBP" se quitan el archivo y la carpeta propia */
    if (argc > 0)
        snprintf(sBase, sizeof sBase, "%s", argv[0]);
    for (i = 0; i < 2; i++) {
        barra = strrchr(sBase, '/');
        if (barra)
            *barra = 0;
    }
    strncat(sBase, "/", sizeof sBase - strlen(sBase) - 1);

    Salto_Ruta(gRutaTraspaso, sizeof gRutaTraspaso, SALTO_CARPETA_MENU, "traspaso.bin");
    Salto_Ruta(sRutaRegistro, sizeof sRutaRegistro, SALTO_CARPETA_MENU, "registro.txt");
    Salto_Ruta(sRutaRegistroAnterior, sizeof sRutaRegistroAnterior, SALTO_CARPETA_MENU, "registro_anterior.txt");
}

void Registro_Nuevo(void)
{
    remove(sRutaRegistroAnterior);
    /* si no se puede renombrar, se sigue escribiendo en el mismo: nunca se borra la prueba de un cuelgue */
    rename(sRutaRegistro, sRutaRegistroAnterior);
}

/* Se abre y se cierra en cada línea: si el programa se cuelga, lo anotado ya está en la tarjeta. */
void Registro_Anotar(const char *formato, ...)
{
    ScePspDateTime h;
    va_list args;
    FILE *f = fopen(sRutaRegistro, "a");

    if (!f) {
        gRegistroMal = 1;
        return;
    }
    memset(&h, 0, sizeof h);
    sceRtcGetCurrentClockLocalTime(&h);
    fprintf(f, "[%02d:%02d:%02d.%03d] ", h.hour, h.minute, h.second, (int)(h.microsecond / 1000));
    va_start(args, formato);
    vfprintf(f, formato, args);
    va_end(args);
    fputs("\r\n", f);
    if (fclose(f) != 0)
        gRegistroMal = 1;
}

s32 Salto_Lanzar(const char *ruta_eboot)
{
    static SceKernelLoadExecVSHParam vsh;
    static SceKernelLoadExecParam normal;
    static char argumentos[256 + sizeof SALTO_ARGUMENTO];
    SceIoStat datos;
    int tam;
    s32 r;
    int canal;

    /* Traspaso y registro cierran sus archivos en cada uso: aquí solo quedan el sonido y el GE. */
    for (canal = 0; canal < PSP_AUDIO_CHANNEL_MAX; canal++)
        sceAudioChRelease(canal);
    sceGuTerm();

    r = sceIoGetstat(ruta_eboot, &datos);
    if (r < 0) {
        Registro_Anotar("no se encuentra %s: 0x%08X", ruta_eboot, (unsigned)r);
        return r;
    }
    /* dos cadenas seguidas: argv[0], la ruta, y argv[1], la señal de que no se abrió desde el XMB */
    tam = snprintf(argumentos, 256, "%s", ruta_eboot) + 1;
    if (tam > 256)
        return SCE_KERNEL_ERROR_ILLEGAL_ARGUMENT;
    memcpy(argumentos + tam, SALTO_ARGUMENTO, sizeof SALTO_ARGUMENTO);
    tam += sizeof SALTO_ARGUMENTO;

    memset(&vsh, 0, sizeof vsh);
    vsh.size = sizeof vsh;
    vsh.args = tam;
    vsh.argp = argumentos;
    vsh.key = "game";
    vsh.unk5 = 0x10000;
    /* se anota antes de llamar: si la pantalla se queda en negro, la última línea dice con qué método */
    Registro_Anotar("lanzando %s con sctrlKernelLoadExecVSHMs2", ruta_eboot);
    r = sctrlKernelLoadExecVSHMs2(ruta_eboot, &vsh);
    Registro_Anotar("sctrlKernelLoadExecVSHMs2 devolvio 0x%08X", (unsigned)r);
    if (r >= 0)
        sceKernelDelayThread(ESPERA_TRAS_ACEPTAR);

    normal.size = sizeof normal;
    normal.args = tam;
    normal.argp = argumentos;
    normal.key = NULL;
    Registro_Anotar("lanzando %s con sceKernelLoadExec", ruta_eboot);
    r = sceKernelLoadExec(ruta_eboot, &normal);
    Registro_Anotar("sceKernelLoadExec devolvio 0x%08X", (unsigned)r);
    if (r >= 0)
        sceKernelDelayThread(ESPERA_TRAS_ACEPTAR);
    return r;
}

s32 Salto_Enviar(Traspaso *t, u32 sentido, const char *carpeta)
{
    static char ruta[256];
    s32 r;

    t->sentido = sentido;
    sceRtcGetCurrentTick(&t->tic);
    errno = 0;
    r = Traspaso_Escribir(gRutaTraspaso, t);
    Registro_Anotar("vuelta %u: escribir traspaso devolvio %d (errno %d)", (unsigned)t->vuelta, (int)r, r == TR_OK ? 0 : errno);
    if (r != TR_OK) {
        sceGuTerm();
        return r;
    }
    Salto_Ruta(ruta, sizeof ruta, carpeta, "EBOOT.PBP");
    r = Salto_Lanzar(ruta);
    remove(gRutaTraspaso); /* si no, abrir el otro programa a mano poco después contaría como un salto bueno */
    return r;
}

s32 Salto_Recibir(Traspaso *t, u32 sentido, u64 primer_cuadro, s32 *ms)
{
    s32 r = Traspaso_Leer(gRutaTraspaso, t);
    s64 edad;

    *ms = 0;
    if (r != TR_OK)
        return r;
    edad = (s64)(primer_cuadro - t->tic) / 1000;
    if (edad < 0)
        Registro_Anotar("reloj retrocedio %lld ms: los tiempos de esta serie no son fiables", (long long)-edad);
    if (t->sentido != sentido || edad > EDAD_MAXIMA_MS || edad < -EDAD_MAXIMA_MS) {
        Registro_Anotar("traspaso ignorado: sentido %u, vuelta %u, edad %lld ms",
                        (unsigned)t->sentido, (unsigned)t->vuelta, (long long)edad);
        return SALTO_IGNORADO;
    }
    *ms = (s32)edad;
    return TR_OK;
}

u32 Salto_Pulsados(void)
{
    static int sueltos;
    static u32 previos;
    SceCtrlData mando;
    u32 botones, nuevos;

    memset(&mando, 0, sizeof mando);
    sceCtrlPeekBufferPositive(&mando, 1);
    botones = mando.Buttons & (PSP_CTRL_CROSS | PSP_CTRL_START);
    if (sueltos < CUADROS_SUELTO) {
        /* varios cuadros seguidos: la primera lectura tras arrancar puede salir vacía */
        sueltos = botones ? 0 : sueltos + 1;
        return 0;
    }
    nuevos = botones & ~previos;
    previos = botones;
    return nuevos;
}

static u8 patron(const Traspaso *t, u32 i)
{
    return (u8)(i * 31 + (i >> 8) + t->vuelta * 7 + 1);
}

void Patron_Poner(Traspaso *t)
{
    u32 i;

    for (i = offsetof(Traspaso, configuracion); i < offsetof(Traspaso, resultado); i++)
        ((u8 *)t)[i] = patron(t, i);
}

s32 Patron_Comprobar(const Traspaso *t)
{
    u32 i;

    for (i = offsetof(Traspaso, configuracion); i < offsetof(Traspaso, resultado); i++)
        if (((const u8 *)t)[i] != patron(t, i))
            return (s32)i;
    return -1;
}

/* El texto lo escribe la CPU en dos búferes propios. El GE limpia otro que no se ve: solo se usa para que
 * esté iniciado y trabajando antes de cada salto, como lo estará en el menú y el combate de verdad. */
void Pantalla_Iniciar(void)
{
    pspDebugScreenInit();
    sceKernelDcacheWritebackInvalidateAll();
    sceGuInit();
    sceGuStart(GU_DIRECT, sLista);
    sceGuDrawBuffer(GU_PSM_8888, (void *)(2 * BUFER), 512);
    sceGuDispBuffer(480, 272, (void *)(2 * BUFER), 512);
    sceGuOffset(2048 - 240, 2048 - 136);
    sceGuViewport(2048, 2048, 480, 272);
    sceGuScissor(0, 0, 480, 272);
    sceGuEnable(GU_SCISSOR_TEST);
    sceGuFinish();
    sceGuSync(GU_SYNC_FINISH, GU_SYNC_WHAT_DONE);
    sBufer = BUFER;
}

void Pantalla_Empezar(u32 color)
{
    scePowerTick(PSP_POWER_TICK_ALL); /* que no se apague la pantalla durante la prueba */
    sceGuStart(GU_DIRECT, sLista);
    sceGuClearColor(color);
    sceGuClear(GU_COLOR_BUFFER_BIT);
    sceGuFinish();
    sceGuSync(GU_SYNC_FINISH, GU_SYNC_WHAT_DONE);
    pspDebugScreenSetOffset((int)sBufer);
    pspDebugScreenSetBackColor(color);
    pspDebugScreenClear();
    pspDebugScreenSetXY(0, 2);
}

void Pantalla_Mostrar(void)
{
    sceDisplaySetFrameBuf((void *)(0x44000000 + sBufer), 512, PSP_DISPLAY_PIXEL_FORMAT_8888, PSP_DISPLAY_SETBUF_NEXTFRAME);
    sceDisplayWaitVblankStart();
    sBufer ^= BUFER;
}
