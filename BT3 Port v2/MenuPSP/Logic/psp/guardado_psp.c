/* guardado.h con la utilidad de guardado de la PSP, en los modos que no enseñan ventana (AUTOSAVE y AUTOLOAD): los mensajes son
 * los del juego. La partida queda en ms0:/PSP/SAVEDATA/BT3MENU0000/ y se ve en el menú de la consola, con su icono.
 *
 * Cada operación va por etapas, que avanzan una vez por cuadro en paso(), con el GE parado (Dib_Utilidad): la utilidad es del hilo
 * del juego; lo que lee y escribe archivos por su cuenta va en un hilo aparte, para que la imagen no se pare.
 *
 *   existe:    ¿está la carpeta?; si no, cuánto cabe
 *   leer:      ¿está la carpeta?; utilidad; si lo leído no vale, la copia (respaldo.h)
 *   escribir:  leer el icono; esperar a que la música tenga de sobra; utilidad; escribir la copia
 *
 * La carpeta puede estar con la partida a medias, si se cortó la corriente al escribir. Por eso, si existe la carpeta, que falten
 * archivos es una partida dañada y no una que no hay. Si quien juega borra la partida desde el menú de la consola, la carpeta
 * desaparece y la copia no se mira. */
#define PSP_LEGACY_TYPES_DEFINED        /* los tipos u8, s32... son los del juego (port_compat.h) */
#include <pspiofilemgr.h>
#include <pspkernel.h>
#include <psppower.h>
#include <pspsdk.h>
#include <psputility.h>
#include <psputility_savedata.h>

#include <stdio.h>
#include <string.h>

#include "dib_ge.h"
#include "guardado.h"
#include "programa.h"
#include "respaldo.h"
#include "sonido.h"

/* guardado-prueba no lleva el sonido */
#pragma weak Sonido_MusicaLlena

#define JUEGO "BT3MENU"
#define ARCHIVO "PARTIDA.BIN"
#define TITULO "Dragon Ball Z: Budokai Tenkaichi 3 Definitive"
/* Cifra el archivo. Cambiarla deja sin leer las partidas ya guardadas. */
static const char CLAVE[16] = { 'B', 'T', '3', 'M', 'E', 'N', 'U', '-', 'P', 'A', 'R', 'T', 'I', 'D', 'A', 1 };

#define LIMITE_US 15000000              /* una operación que no acaba */
#define ESPERA_MUSICA_US 1500000        /* lo más que se espera a la música antes de escribir: la tarjeta es de uno solo */
#define ESPERA_TARJETA_US 4000000       /* lo que puede tardar en responder al despertar, como en archivos.c */
#define ICONO_MAX (48 * 1024)
/* Una partida nueva ocupa bastante más que los 61 KB que pide el juego: tres archivos y la carpeta, la copia y su .tmp, cada uno en
 * bloques de 32 KB. Lo que falta hasta 256 KB se descuenta de lo libre, y el aviso de tarjeta llena sale a tiempo. */
#define SITIO_DE_MAS (256 - 61)

#define NO_EXISTE ((s32)0x80010002)     /* ENOENT de sceIo */

#define PRIORIDAD_HILO 0x28             /* detrás del juego, como el lector del sonido */
/* El hilo de la utilidad que cifra y escribe. Al leer, por delante del juego (0x20), como en los ejemplos; al escribir, detrás: le quitaba
 * la CPU al cuadro en mitad de una pantalla. */
#define PRIORIDAD_LEER 0x13
#define PRIORIDAD_ESCRIBIR PRIORIDAD_HILO
#define PILA_HILO 0x4000                /* fopen y fwrite de la copia */

enum { REPOSO, HILO_ANTES, UTILIDAD, HILO_DESPUES, ESPERAR_TARJETA, ESPERAR_MUSICA, OTRA_VEZ };

static char sCarpeta[64], sCopia[256], sIcono[256], sNombre[20];

static struct {
    volatile s32 etapa;
    s32 op;                             /* 0: nada pedido, o ya entregado */
    void *datos;
    s32 resultado;                      /* con la etapa en REPOSO y op distinta de 0 */
    s32 cerrando;                       /* ya se ha llamado a sceUtilitySavedataShutdownStart */
    s32 atascada;                       /* se dio por perdida, y la utilidad sigue sin acabar */
    s32 repetida;
    s32 delante;                        /* ha fallado al escribir con la prioridad baja: otra vez, con la de leer */
    u32 suenos;                         /* sSuenos al empezar */
    u32 inicio, desde;                  /* de toda la operación; de este intento */
    s32 minima;                         /* memoria libre, KB */
    u32 codigo;
    u32 perdidos;                       /* cuadros_perdidos al empezar */
} sOp;
static volatile u32 sSuenos;            /* veces que la consola se ha dormido */
static volatile s32 sDormida;
static volatile u32 sDespertada;        /* a qué hora; 0, nunca */

static u32 sCodigo;                     /* de la última acabada */
static s32 sMinima;

static SceUtilitySavedataParam sParam;
static u8 sBufer[PARTIDA_TAM] __attribute__((aligned(64)));     /* de la utilidad */
static u8 sEscrita[PARTIDA_TAM] __attribute__((aligned(64)));   /* lo que se va a guardar, para poder repetir */
static u8 sImagen[ICONO_MAX] __attribute__((aligned(64)));
static s32 sImagenTam;

/* Una línea por operación, hasta que se pueda escribir en la tarjeta sin que se note. */
#define APUNTES 12
static struct {
    s32 op, resultado, ms, minima, repetida, copia, perdidos, delante;
    u32 codigo;
} sApuntes[APUNTES];
static s32 sNApuntes, sPerdidos;
static s32 sDeLaCopia;                  /* la lectura ha salido de la copia, o la copia no se ha podido escribir */

static u32 ahora(void)
{
    return sceKernelGetSystemTimeLow();
}

void Guardado_Iniciar(const char *base, const char *icono, const char *nombre)
{
    snprintf(sNombre, sizeof sNombre, "%s", nombre);
    snprintf(sCarpeta, sizeof sCarpeta, "ms0:/PSP/SAVEDATA/" JUEGO "%s", nombre);
    snprintf(sCopia, sizeof sCopia, "%spartida.bak", base);
    snprintf(sIcono, sizeof sIcono, "%s", icono);
}

/* ---- La tarjeta ---- */

static s32 hay_tarjeta(void)
{
    s32 dentro = 0, montada = 0;

    if (sceIoDevctl("mscmhc0:", 0x02025806, NULL, 0, &dentro, sizeof dentro) >= 0 && dentro != 1)
        return 0;
    return sceIoDevctl("fatms0:", 0x02425823, NULL, 0, &montada, sizeof montada) < 0 || montada == 1;
}

s32 Guardado_HayTarjeta(void)
{
    /* recién despertada, la tarjeta tarda en aparecer: aún no es que falte */
    return hay_tarjeta() || sDormida || (sDespertada != 0 && ahora() - sDespertada < ESPERA_TARJETA_US);
}

static s32 sLibre;

s32 Guardado_LibreKB(void)
{
    return sLibre;
}

/* En la consola del dueño, con 32 GB, la primera vez tarda 1,7 s. */
static s32 medir_libre(void)
{
    struct {
        u32 bloques, libres, sectores_max, bytes_sector, sectores_bloque;
    } info = { 0 }, *donde = &info;
    u64 kb;

    if (sceIoDevctl("ms0:", 0x02425818, &donde, sizeof donde, NULL, 0) < 0)
        return 0;
    kb = (u64)info.libres * info.sectores_bloque * info.bytes_sector / 1024;
    return kb <= SITIO_DE_MAS ? 0 : kb > 0x7FFFFFFF ? 0x7FFFFFFF : (s32)(kb - SITIO_DE_MAS);
}

/* ---- Trabajos del hilo ---- */

static s32 (*sTrabajo)(void);
static volatile s32 sTrabajoHecho, sTrabajoResultado;
static SceUID sHilo = -1;

/* 1, 0 o -1 si la tarjeta no contesta */
static s32 existe(void)
{
    SceIoStat estado;
    s32 r;

    memset(&estado, 0, sizeof estado);
    r = sceIoGetstat(sCarpeta, &estado);
    if (r >= 0)
        return 1;
    if (r != NO_EXISTE)
        return -1;
    if (sOp.op == GUA_EXISTE)
        sLibre = medir_libre();
    return 0;
}

static s32 leer_icono(void)
{
    SceUID f;
    s32 n;

    if (sImagenTam != 0)
        return 1;
    f = sceIoOpen(sIcono, PSP_O_RDONLY, 0);
    if (f < 0)
        return 0;
    n = sceIoRead(f, sImagen, sizeof sImagen);
    sceIoClose(f);
    sImagenTam = n > 8 && n < (s32)sizeof sImagen ? n : 0;
    return sImagenTam != 0;
}

static s32 leer_copia(void)
{
    return Respaldo_Leer(sCopia, sBufer, PARTIDA_TAM);
}

static s32 escribir_copia(void)
{
    return Respaldo_Escribir(sCopia, sEscrita, PARTIDA_TAM);
}

static int hilo_tarjeta(SceSize args, void *argp)
{
    (void)args;
    (void)argp;
    pspSdkDisableFPUExceptions();
    sTrabajoResultado = sTrabajo();
    sTrabajoHecho = 1;
    return 0;
}

static void trabajar(s32 etapa, s32 (*trabajo)(void))
{
    sOp.etapa = etapa;
    sTrabajo = trabajo;
    sTrabajoHecho = 0;
    sHilo = sceKernelCreateThread("tarjeta", hilo_tarjeta, PRIORIDAD_HILO, PILA_HILO, PSP_THREAD_ATTR_USER, NULL);
    if (sHilo >= 0 && sceKernelStartThread(sHilo, 0, NULL) >= 0)
        return;
    if (sHilo >= 0)
        sceKernelDeleteThread(sHilo);
    sHilo = -1;
    sTrabajoResultado = trabajo();
    sTrabajoHecho = 1;
}

/* ---- Etapas ---- */

static void paso(void);

static void acabar(s32 resultado)
{
    if (sOp.suenos != sSuenos && !sOp.repetida && resultado != GUA_BIEN) {     /* se ha dormido a medias: otra vez, desde el principio */
        sOp.repetida = 1;
        sOp.desde = ahora();
        sOp.etapa = ESPERAR_TARJETA;
        return;
    }
    sOp.resultado = resultado;
    sCodigo = sOp.codigo;
    sMinima = sOp.minima;
    if (sNApuntes < APUNTES) {
        sApuntes[sNApuntes].op = sOp.op;
        sApuntes[sNApuntes].resultado = resultado;
        sApuntes[sNApuntes].ms = (ahora() - sOp.inicio) / 1000;
        sApuntes[sNApuntes].minima = sOp.minima;
        sApuntes[sNApuntes].repetida = sOp.repetida;
        sApuntes[sNApuntes].delante = sOp.delante;
        sApuntes[sNApuntes].copia = sDeLaCopia;
        sApuntes[sNApuntes].codigo = sOp.codigo;
        sApuntes[sNApuntes].perdidos = Dib_Medida()->cuadros_perdidos - sOp.perdidos;
        sNApuntes++;
    } else {
        sPerdidos++;
    }
    sOp.etapa = REPOSO;
    scePowerUnlock(0);
    if (!sOp.atascada)
        Dib_Utilidad(NULL, 0);
}

static void empezar(void)
{
    sOp.suenos = sSuenos;
    sOp.desde = ahora();
    sOp.codigo = 0;
    sDeLaCopia = 0;
    trabajar(HILO_ANTES, sOp.op == GUA_ESCRIBIR ? leer_icono : existe);
}

static void abrir_utilidad(void)
{
    s32 r;

    memset(&sParam, 0, sizeof sParam);
    sParam.base.size = sizeof sParam;
    sParam.base.language = PSP_SYSTEMPARAM_LANGUAGE_ENGLISH;
    sParam.base.buttonSwap = PSP_UTILITY_ACCEPT_CROSS;
    sParam.base.graphicsThread = 0x11;
    sParam.base.accessThread = sOp.op == GUA_ESCRIBIR && !sOp.delante ? PRIORIDAD_ESCRIBIR : PRIORIDAD_LEER;
    sParam.base.fontThread = 0x12;
    sParam.base.soundThread = 0x10;
    sParam.mode = sOp.op == GUA_ESCRIBIR ? PSP_UTILITY_SAVEDATA_AUTOSAVE : PSP_UTILITY_SAVEDATA_AUTOLOAD;
    sParam.overwrite = 1;
    strcpy(sParam.gameName, JUEGO);
    strcpy(sParam.saveName, sNombre);
    strcpy(sParam.fileName, ARCHIVO);
    memcpy(sParam.key, CLAVE, sizeof CLAVE);
    sParam.dataBuf = sBufer;
    sParam.dataBufSize = PARTIDA_TAM;
    sParam.dataSize = PARTIDA_TAM;
    if (sOp.op == GUA_ESCRIBIR) {
        memcpy(sBufer, sEscrita, sizeof sBufer);
        strcpy(sParam.sfoParam.title, TITULO);
        strcpy(sParam.sfoParam.savedataTitle, "Partida guardada");
        strcpy(sParam.sfoParam.detail, "Menu de BT3 para PSP");
        sParam.sfoParam.parentalLevel = 1;
        if (sImagenTam != 0) {
            sParam.icon0FileData.buf = sImagen;
            sParam.icon0FileData.bufSize = sizeof sImagen;
            sParam.icon0FileData.size = sImagenTam;
        }
    } else {
        memset(sBufer, 0, sizeof sBufer);
    }
    sceKernelDcacheWritebackInvalidateAll();
    sOp.cerrando = 0;
    sOp.etapa = UTILIDAD;
    r = sceUtilitySavedataInitStart(&sParam);
    if (r < 0 && sParam.base.accessThread != PRIORIDAD_LEER) {      /* por si el firmware no admite esa prioridad */
        sParam.base.accessThread = PRIORIDAD_LEER;
        sceKernelDcacheWritebackInvalidateAll();
        r = sceUtilitySavedataInitStart(&sParam);
    }
    if (r < 0) {
        sOp.codigo = r;
        acabar(GUA_FALLO);
    }
}

/* Los códigos de la utilidad (0x801103xx). De leer: 01 sin tarjeta, 02 sacada a mitad, 05 no se puede leer, 06 dañada, 07 sin datos,
 * 09 falta un archivo. De escribir: 81, 82, 83 sin sitio, 85. */
static s32 traducir(u32 codigo)
{
    switch (codigo) {
    case 0:
        return GUA_BIEN;
    case 0x80110301:
    case 0x80110302:
    case 0x80110381:
    case 0x80110382:
        return GUA_SIN_TARJETA;
    case 0x80110383:
        return GUA_LLENA;
    case 0x80110306:
    case 0x80110307:                    /* la carpeta sí está: se quedó a medias */
    case 0x80110309:
        return GUA_DANADA;
    }
    return GUA_FALLO;
}

static void utilidad_acabada(void)
{
    s32 r;

    sceKernelDcacheWritebackInvalidateAll();
    sOp.codigo = sParam.base.result;
    r = traducir(sOp.codigo);
    if (sOp.op == GUA_ESCRIBIR) {
        if (r == GUA_BIEN)
            trabajar(HILO_DESPUES, escribir_copia);
        else if (r == GUA_FALLO && !sOp.delante) {
            sOp.delante = 1;
            sOp.etapa = OTRA_VEZ;
        } else
            acabar(r);
        return;
    }
    if (r == GUA_BIEN && !Partida_Valida(sBufer, sParam.dataSize))
        r = GUA_DANADA;
    if (r == GUA_BIEN)
        memcpy(sOp.datos, sBufer, PARTIDA_TAM);
    if (r == GUA_DANADA || r == GUA_FALLO)      /* también si no se deja leer: la copia está en otro sitio */
        trabajar(HILO_DESPUES, leer_copia);
    else
        acabar(r);
}

static void avanzar_utilidad(void)
{
    switch (sceUtilitySavedataGetStatus()) {
    case PSP_UTILITY_DIALOG_VISIBLE:
        sceUtilitySavedataUpdate(1);
        break;
    case PSP_UTILITY_DIALOG_QUIT:
        if (!sOp.cerrando)
            sceUtilitySavedataShutdownStart();
        sOp.cerrando = 1;
        break;
    case PSP_UTILITY_DIALOG_FINISHED:
    case PSP_UTILITY_DIALOG_NONE:
        if (sOp.atascada) {             /* nadie la espera ya */
            sOp.atascada = 0;
            Dib_Utilidad(NULL, 0);
        } else {
            utilidad_acabada();
        }
        break;
    }
}

static void hilo_acabado(void)
{
    s32 bien = sTrabajoResultado, etapa = sOp.etapa;

    if (sHilo >= 0) {
        sceKernelWaitThreadEnd(sHilo, NULL);
        sceKernelDeleteThread(sHilo);
        sHilo = -1;
    }
    if (etapa == HILO_ANTES) {
        if (sOp.op == GUA_ESCRIBIR) {    /* sin icono también vale */
            sOp.desde = ahora();
            sOp.etapa = ESPERAR_MUSICA;
        } else if (bien < 0)
            acabar(hay_tarjeta() ? GUA_FALLO : GUA_SIN_TARJETA);
        else if (!bien)
            acabar(hay_tarjeta() ? GUA_NO_HAY : GUA_SIN_TARJETA);
        else if (sOp.op == GUA_EXISTE)
            acabar(GUA_BIEN);
        else
            abrir_utilidad();
    } else if (sOp.op == GUA_ESCRIBIR) {
        sDeLaCopia = !bien;             /* sin copia, pero la partida está guardada */
        acabar(GUA_BIEN);
    } else if (bien) {
        sDeLaCopia = 1;
        memcpy(sOp.datos, sBufer, PARTIDA_TAM);
        acabar(GUA_BIEN);
    } else {
        acabar(sOp.codigo == 0 ? GUA_DANADA : traducir(sOp.codigo));
    }
}

static void paso(void)
{
    s32 libre = sceKernelTotalFreeMemSize() / 1024;

    if (libre < sOp.minima)
        sOp.minima = libre;
    if (sOp.atascada) {
        avanzar_utilidad();
        return;
    }
    switch (sOp.etapa) {
    case HILO_ANTES:
    case HILO_DESPUES:
        if (sTrabajoHecho)
            hilo_acabado();             /* un hilo no se abandona: sus llamadas a la tarjeta acaban, bien o con un error */
        return;
    case ESPERAR_TARJETA:
        if (sDormida)
            sOp.desde = ahora();
        else if (hay_tarjeta() || ahora() - sOp.desde > ESPERA_TARJETA_US)
            empezar();
        return;
    case ESPERAR_MUSICA:
        if (Sonido_MusicaLlena == NULL || Sonido_MusicaLlena() || ahora() - sOp.desde > ESPERA_MUSICA_US) {
            sOp.desde = ahora();
            abrir_utilidad();
        }
        return;
    case OTRA_VEZ:                      /* la utilidad tiene que haber acabado del todo */
        if (sceUtilitySavedataGetStatus() == PSP_UTILITY_DIALOG_NONE || ahora() - sOp.desde > LIMITE_US) {
            sOp.desde = ahora();
            abrir_utilidad();
        }
        return;
    case UTILIDAD:
        if (sDormida || (sOp.suenos != sSuenos && sDespertada != 0 && sDespertada - sOp.desde < 0x80000000u))
            sOp.desde = ahora();        /* el tiempo dormida no cuenta */
        if (ahora() - sOp.desde > LIMITE_US) {
            sOp.atascada = 1;
            sOp.repetida = 1;
            sOp.codigo = 0xFFFFFFFF;
            acabar(GUA_FALLO);
            return;
        }
        avanzar_utilidad();
        return;
    }
}

/* ---- Lo que pide tarjeta.c ---- */

s32 Guardado_Pedir(s32 op, void *datos, s32 tam)
{
    if (sOp.op != 0 || sOp.etapa != REPOSO)
        return 0;
    sOp.op = op;
    sOp.datos = datos;
    sOp.resultado = GUA_EN_CURSO;
    if (sOp.atascada || (op != GUA_EXISTE && tam != PARTIDA_TAM)) {
        sOp.resultado = GUA_FALLO;
        return 1;
    }
    if (!Guardado_HayTarjeta()) {
        sOp.resultado = GUA_SIN_TARJETA;
        return 1;
    }
    if (op == GUA_ESCRIBIR)
        memcpy(sEscrita, datos, PARTIDA_TAM);
    sOp.repetida = sOp.delante = 0;
    sOp.inicio = ahora();
    sOp.minima = 0x7FFFFFFF;
    sOp.perdidos = Dib_Medida()->cuadros_perdidos;
    scePowerLock(0);                    /* si se puede, la consola espera a que acabe para dormirse */
    if (hay_tarjeta()) {
        empezar();
    } else {                            /* recién despertada: se espera a que aparezca */
        sOp.desde = ahora();
        sOp.etapa = ESPERAR_TARJETA;
    }
    Dib_Utilidad(paso, 0);
    return 1;
}

s32 Guardado_Paso(void)
{
    if (sOp.op == 0)
        return GUA_FALLO;
    if (sOp.etapa != REPOSO)
        return GUA_EN_CURSO;
    sOp.op = 0;
    return sOp.resultado;
}

s32 Guardado_Ocupado(void)
{
    return sOp.etapa != REPOSO;
}

void Guardado_Suspendido(void)
{
    sDormida = 1;
    sSuenos++;
}

void Guardado_Reanudado(void)
{
    sDespertada = ahora() | 1;
    sDormida = 0;
}

u32 Guardado_Codigo(void)
{
    return sCodigo;
}

s32 Guardado_MemoriaMinima(void)
{
    return sMinima;
}

void Guardado_Anotar(void)
{
    static const char *const OP[] = { "", "buscar", "leer", "escribir" };
    static const char *const RESULTADO[] = { "bien", "no hay partida", "sin tarjeta", "tarjeta llena", "danada", "fallo" };
    s32 i;

    for (i = 0; i < sNApuntes; i++)
        Registro("partida, %s: %s%s, %d ms, memoria libre minima %d KB, cuadros perdidos %d%s%s0x%08X", OP[sApuntes[i].op],
                 RESULTADO[sApuntes[i].resultado > 0 ? 0 : -sApuntes[i].resultado],
                 !sApuntes[i].copia ? "" : sApuntes[i].op == GUA_LEER ? ", DE LA COPIA" : ", SIN COPIA", (int)sApuntes[i].ms,
                 (int)sApuntes[i].minima, (int)sApuntes[i].perdidos, sApuntes[i].delante ? ", al segundo intento" : sApuntes[i].repetida ? ", repetida" : "", ", utilidad ", (unsigned)sApuntes[i].codigo);
    if (sPerdidos > 0)
        Registro("partida: y %d operaciones mas", (int)sPerdidos);
    sNApuntes = sPerdidos = 0;
}
