/* La parte del sonido que habla con la consola: los hilos, el altavoz y los archivos. La mezcla está en sonido.c. */
#define PSP_LEGACY_TYPES_DEFINED        /* los tipos u8, s32... son los del juego (port_compat.h) */
#include <pspaudio.h>
#include <pspintrman.h>
#include <pspiofilemgr.h>
#include <pspkernel.h>
#include <pspsdk.h>

#include "programa.h"
#include "sonido.h"

/* El juego va a 0x20. El lector va detrás: abrir y leer de la tarjeta gasta CPU, y con más prioridad que el juego alargaba los
 * cuadros en que empieza una voz (medido en la consola: de 11 a 30 ms). Le llega con los ratos en que el juego espera al GE:
 * cada búfer dura medio segundo o más. */
#define PRIORIDAD_MEZCLADOR 0x12
#define PRIORIDAD_LECTOR 0x28
#define PILA_MEZCLADOR 0x1000
#define PILA_LECTOR 0x2000              /* cos y sqrt de la cabecera ADX, y snprintf de la ruta */
#define PAUSA_LECTOR 10000              /* µs entre pasadas; las esperas de sonido.c cuentan con ella */
#define ESPERA_MEZCLADOR 200000         /* µs que se da a cada hilo para acabar: el bloque en marcha, y una lectura */
#define ESPERA_LECTOR 500000

/* Impar mientras se usa la tarjeta, y distinto después: para saber si un cuadro ha coincidido con ella (Dib_Vigilar). */
volatile u32 gSonidoTarjeta;

static s16 sBloques[2][2 * SONIDO_BLOQUE] __attribute__((aligned(64)));
static SceUID sMezclador = -1, sLector = -1;
static s32 sCanal = -1;
static volatile s32 sFin;

#define NO_EXISTE ((int)0x80010002)     /* ENOENT de sceIoOpen */

/* Lo que tarda Sonido_Mezclar, desde el último resumen. «Tarde»: el altavoz se quedó sin nada que sonar. */
static struct {
    u32 bloques, suma, peor, tarde;
} sMedida;

/* ---- Lo que pide sonido.c ---- */

u32 Sonido_Bloquear(void)
{
    return sceKernelCpuSuspendIntr();
}

void Sonido_Soltar(u32 antes)
{
    sceKernelCpuResumeIntr(antes);
}

s32 Sonido_ArchivoAbrir(const char *ruta, s32 *tam)
{
    SceUID f;

    gSonidoTarjeta++;
    f = sceIoOpen(ruta, PSP_O_RDONLY, 0);
    if (f >= 0)
        *tam = sceIoLseek32(f, 0, PSP_SEEK_END);
    gSonidoTarjeta++;
    return f >= 0 ? f : f == NO_EXISTE ? SONIDO_NO_EXISTE : -1;
}

s32 Sonido_ArchivoLeer(s32 archivo, s32 pos, void *destino, s32 bytes)
{
    s32 r = -1;

    gSonidoTarjeta++;
    if (sceIoLseek32(archivo, pos, PSP_SEEK_SET) == pos)
        r = sceIoRead(archivo, destino, bytes);
    gSonidoTarjeta++;
    return r;
}

void Sonido_ArchivoCerrar(s32 archivo)
{
    sceIoClose(archivo);
}

void Sonido_Esperar(s32 us)
{
    sceKernelDelayThread(us);
}

/* ---- Hilos ---- */

static int hilo_mezclador(SceSize args, void *argp)
{
    s32 cual = 0, primero = 1;
    u32 us;
    s64 antes;

    (void)args;
    (void)argp;
    pspSdkDisableFPUExceptions();
    while (!sFin) {
        antes = sceKernelGetSystemTimeWide();
        Sonido_Mezclar(sBloques[cual], SONIDO_BLOQUE);
        us = (u32)(sceKernelGetSystemTimeWide() - antes);
        sMedida.bloques++;
        sMedida.suma += us;
        sMedida.peor = us > sMedida.peor ? us : sMedida.peor;
        if (!primero && sceAudioGetChannelRestLen(sCanal) == 0)
            sMedida.tarde++;
        primero = 0;
        sceKernelDcacheWritebackRange(sBloques[cual], sizeof sBloques[cual]);
        /* espera a que acabe el bloque anterior y deja este sonando */
        if (sceAudioOutputPannedBlocking(sCanal, PSP_AUDIO_VOLUME_MAX, PSP_AUDIO_VOLUME_MAX, sBloques[cual]) < 0)
            sceKernelDelayThread(1000000 * SONIDO_BLOQUE / SONIDO_HZ);      /* sin esto se quedaría toda la CPU */
        cual ^= 1;
    }
    return 0;
}

static int hilo_lector(SceSize args, void *argp)
{
    (void)args;
    (void)argp;
    pspSdkDisableFPUExceptions();
    while (!sFin) {
        Sonido_Leer();
        sceKernelDelayThread(PAUSA_LECTOR);
    }
    Sonido_CerrarArchivos();
    return 0;
}

void Sonido_Iniciar(void)
{
    sCanal = sceAudioChReserve(PSP_AUDIO_NEXT_CHANNEL, SONIDO_BLOQUE, PSP_AUDIO_FORMAT_STEREO);
    sMezclador = sceKernelCreateThread("mezclador", hilo_mezclador, PRIORIDAD_MEZCLADOR, PILA_MEZCLADOR, PSP_THREAD_ATTR_USER,
                                       NULL);
    sLector = sceKernelCreateThread("lector", hilo_lector, PRIORIDAD_LECTOR, PILA_LECTOR, PSP_THREAD_ATTR_USER, NULL);
    if (sCanal < 0 || sMezclador < 0 || sLector < 0 || sceKernelStartThread(sLector, 0, NULL) < 0
        || sceKernelStartThread(sMezclador, 0, NULL) < 0) {
        Registro("sin sonido: canal 0x%08X, hilos 0x%08X y 0x%08X", (unsigned)sCanal, (unsigned)sMezclador, (unsigned)sLector);
        Sonido_Cerrar();
    }
}

static void acabar_hilo(SceUID *hilo, SceUInt espera)
{
    if (*hilo < 0)
        return;
    if (sceKernelWaitThreadEnd(*hilo, &espera) < 0)     /* también si no llegó a empezar */
        sceKernelTerminateDeleteThread(*hilo);
    else
        sceKernelDeleteThread(*hilo);
    *hilo = -1;
}

void Sonido_Cerrar(void)
{
    sFin = 1;
    acabar_hilo(&sMezclador, ESPERA_MEZCLADOR);
    acabar_hilo(&sLector, ESPERA_LECTOR);
    if (sCanal >= 0)
        sceAudioChRelease(sCanal);
    sCanal = -1;
    Sonido_SinAltavoz();
}

void Sonido_Resumen(void)
{
    u32 antes = Sonido_Bloquear(), bloques = sMedida.bloques, suma = sMedida.suma, peor = sMedida.peor, tarde = sMedida.tarde;

    sMedida.bloques = sMedida.suma = sMedida.peor = sMedida.tarde = 0;
    Sonido_Soltar(antes);
    Sonido_Anotar();
    if (bloques > 0)
        Registro("mezclador: %u bloques de %u us, CPU media %u us, max %u us, tarde %u", bloques,
                 1000000 * SONIDO_BLOQUE / SONIDO_HZ, suma / bloques, peor, tarde);
}
