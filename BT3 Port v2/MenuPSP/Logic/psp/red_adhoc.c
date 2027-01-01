#define PSP_LEGACY_TYPES_DEFINED        /* los tipos u8, s32... son los del juego (port_compat.h) */
#include <pspkernel.h>
#include <pspnet.h>
#include <pspnet_adhoc.h>
#include <pspnet_adhocctl.h>
#include <pspnet_inet.h>
#include <pspnet_resolver.h>
#include <pspiofilemgr.h>
#include <psppower.h>
#include <psputility_sysparam.h>
#include <netinet/in.h>
#include <sys/select.h>
#include <sys/socket.h>
#include <psputility_netmodules.h>
#include <pspwlan.h>
#include <stdio.h>
#include <string.h>

#include "programa.h"
#include "red_adhoc.h"

#define PUERTO 3657
#define VECINOS 8

static s32 sEstado, sPdp = -1, sCodigo;
static const char *sQue = "";
static struct { u8 comun, adhoc, red, iniciado, ctl, grupo; } sHay;
static u8 sMac[8], sOtro[8], sDe[8];    /* la de aquí, la del otro jugador y la del último paquete */
static u8 sVecinos[VECINOS][8];         /* los demás del grupo, mientras no se sabe cuál es el otro */
static s32 sCuantos, sFijado, sEnGrupo, sTurno;
static char sPorEntrar[12];             /* el grupo en el que se entra en cuanto se pueda */
static s32 sPorEntrarCrea;

static s32 falla(const char *que, s32 codigo)
{
    sQue = que;
    sCodigo = codigo;
    return sEstado = RED_ERROR;
}

/* Los módulos y, con aemu, el wifi y el servidor. */
static s32 encender(void)
{
    struct productStruct producto;
    s32 r;

    if ((r = sceUtilityLoadNetModule(PSP_NET_MODULE_COMMON)) < 0)
        return falla("net common", r);
    sHay.comun = 1;
    if ((r = sceUtilityLoadNetModule(PSP_NET_MODULE_ADHOC)) < 0)
        return falla("net adhoc", r);
    sHay.adhoc = 1;
    if ((r = sceNetInit(128 * 1024, 42, 4 * 1024, 42, 4 * 1024)) < 0)
        return falla("sceNetInit", r);
    sHay.red = 1;
    if ((r = sceNetAdhocInit()) < 0)
        return falla("sceNetAdhocInit", r);
    sHay.iniciado = 1;
    memset(&producto, 0, sizeof producto);
    memcpy(producto.product, "BT3PSP001", 9);
    if ((r = sceNetAdhocctlInit(32 * 1024, 0x20, &producto)) < 0)
        return falla("sceNetAdhocctlInit", r);
    sHay.ctl = 1;
    return RED_BUSCANDO;
}

static s32 entrar(s32 anfitrion, const char *g)
{
    const s32 r = anfitrion ? sceNetAdhocctlCreate(g) : sceNetAdhocctlConnect(g);

    if (r < 0)
        return falla(anfitrion ? "sceNetAdhocctlCreate" : "sceNetAdhocctlConnect", r);
    sHay.grupo = 1;
    return sEstado = RED_BUSCANDO;
}

s32 Red_Abrir(s32 anfitrion, const char *grupo)
{
    memset(sPorEntrar, 0, sizeof sPorEntrar);
    if (sHay.ctl && sEstado != RED_ERROR) {
        Red_Salir();
        strncpy(sPorEntrar, grupo, 8);
        sPorEntrarCrea = anfitrion;
        return sEstado = RED_BUSCANDO;
    }
    Red_Cerrar();
    if (encender() == RED_ERROR)
        return RED_ERROR;
    {
        char g[12] = "";

        strncpy(g, grupo, 8);
        return entrar(anfitrion, g);
    }
}

s32 Red_Avanzar(void)
{
    static struct SceNetAdhocctlPeerInfo lista[VECINOS];
    static const u8 NADIE[6];
    int e = 0, largo = sizeof lista, i;

    if (sPorEntrar[0] != 0) {
        char g[12];

        if (sceNetAdhocctlGetState(&e) < 0 || e != 0)
            return sEstado;
        memcpy(g, sPorEntrar, sizeof g);
        sPorEntrar[0] = 0;
        return entrar(sPorEntrarCrea, g);
    }
    /* ya conectada, solo mientras falte por saber quién es el otro, y cada cuarto de segundo */
    if (sEstado != RED_BUSCANDO && (sEstado != RED_CONECTADA || sFijado || ++sTurno % 15 != 0))
        return sEstado;
    sEnGrupo = sceNetAdhocctlGetState(&e) >= 0 && e == 1;
    if (!sEnGrupo)
        return sEstado;
    /* antes de estar en el grupo puede no darla */
    if (memcmp(sMac, NADIE, 6) == 0 && sceNetGetLocalEtherAddr(sMac) < 0) {
        memset(sMac, 0, sizeof sMac);
        return sEstado;
    }
    memset(lista, 0, sizeof lista);
    if (sceNetAdhocctlGetPeerList(&largo, lista) < 0)
        return sEstado;
    sCuantos = 0;
    for (i = 0; i < VECINOS && i < largo / (int)sizeof lista[0]; i++)
        if (memcmp(lista[i].mac, sMac, 6) != 0)
            memcpy(sVecinos[sCuantos++], lista[i].mac, 6);
    if (sCuantos > 0 && sPdp < 0) {
        sPdp = sceNetAdhocPdpCreate(sMac, PUERTO, 16 * 1024, 0);
        if (sPdp < 0)
            return falla("sceNetAdhocPdpCreate", sPdp);
        sEstado = RED_CONECTADA;
    }
    return sEstado;
}

s32 Red_EnGrupo(void)
{
    return sEnGrupo;
}

s32 Red_Estado(void)
{
    return sEstado;
}

/* Si no se puede enviar, se pierde: quien llama repite. */
void Red_Enviar(const void *datos, s32 tam)
{
    s32 i;

    if (sPdp < 0)
        return;
    if (sFijado)
        sceNetAdhocPdpSend(sPdp, sOtro, PUERTO, (void *)datos, tam, 0, 1);
    else
        for (i = 0; i < sCuantos; i++)
            sceNetAdhocPdpSend(sPdp, sVecinos[i], PUERTO, (void *)datos, tam, 0, 1);
}

void Red_Responder(const void *datos, s32 tam)
{
    if (sPdp >= 0)
        sceNetAdhocPdpSend(sPdp, sDe, PUERTO, (void *)datos, tam, 0, 1);
}

s32 Red_Recibir(void *datos, s32 tam)
{
    unsigned short puerto = 0;
    int largo = tam;

    if (sPdp < 0 || sceNetAdhocPdpRecv(sPdp, sDe, &puerto, datos, &largo, 0, 1) < 0)
        return -1;
    return largo > 0 ? largo < tam ? largo : tam : 0;
}

void Red_Fijar(void)
{
    memcpy(sOtro, sDe, 6);
    sFijado = 1;
}

void Red_Soltar(void)
{
    sFijado = 0;
}

s32 Red_Fijado(void)
{
    return sFijado;
}

s32 Red_DelOtro(void)
{
    return sFijado && memcmp(sDe, sOtro, 6) == 0;
}

void Red_Salir(void)
{
    if (sPdp >= 0)
        sceNetAdhocPdpDelete(sPdp, 0);
    if (sHay.grupo)
        sceNetAdhocctlDisconnect();
    sPdp = -1;
    sHay.grupo = 0;
    sPorEntrar[0] = 0;
    sCuantos = sFijado = sEnGrupo = 0;
    if (sEstado != RED_ERROR)
        sEstado = RED_CERRADA;
}

static void apagar(void)
{
    if (sPdp >= 0)
        sceNetAdhocPdpDelete(sPdp, 0);
    if (sHay.grupo)
        sceNetAdhocctlDisconnect();
    if (sHay.ctl)
        sceNetAdhocctlTerm();
    if (sHay.iniciado)
        sceNetAdhocTerm();
    if (sHay.red)
        sceNetTerm();
    if (sHay.adhoc)
        sceUtilityUnloadNetModule(PSP_NET_MODULE_ADHOC);
    if (sHay.comun)
        sceUtilityUnloadNetModule(PSP_NET_MODULE_COMMON);
    memset(&sHay, 0, sizeof sHay);
    memset(sMac, 0, sizeof sMac);
    sPdp = -1;
    sPorEntrar[0] = 0;
    sCuantos = sFijado = sEnGrupo = 0;
    sEstado = RED_CERRADA;
}

/* ---- Los trabajos largos, en otro hilo ---- */

#define SERVIDOR_TXT "ms0:/seplugins/server.txt"
#define PUERTO_SERVIDOR 27312
#define SIN_ESPERA 0x1009               /* SO_NONBLOCK de la PSP */
#define MEDIR_MS 1500
#define MEDIDOS 16

void aemu_OlvidarServidor(void);        /* red_aemu.S */

static SceUID sHilo = -1;
static RedServidor *sMedir;
static s32 sMedirCuantos;
static char sCambiar[64];

static s32 emulador(void)
{
    static s32 es = -1;
    u32 v = 0;

    if (es < 0)
        es = sceIoDevctl("kemulator:", 3, NULL, 0, &v, sizeof v) == 0;
    return es;
}

s32 Red_Cambia(void)
{
    SceIoStat s;

    return !emulador() && sceIoGetstat(SERVIDOR_TXT, &s) >= 0;
}

void Red_Servidor(char *nombre, s32 tam)
{
    SceUID f = Red_Cambia() ? sceIoOpen(SERVIDOR_TXT, PSP_O_RDONLY, 0) : -1;
    s32 n = 0;

    if (f >= 0) {
        n = sceIoRead(f, nombre, tam - 1);
        sceIoClose(f);
    }
    nombre[n > 0 ? n : 0] = 0;
    nombre[strcspn(nombre, "\r\n")] = 0;
}

static u32 direccion(int rid, const char *nombre)
{
    struct in_addr a;
    unsigned int n[4];

    if (sscanf(nombre, "%u.%u.%u.%u", &n[0], &n[1], &n[2], &n[3]) == 4)
        return n[0] | n[1] << 8 | n[2] << 16 | n[3] << 24;
    memset(&a, 0, sizeof a);
    return rid >= 0 && sceNetResolverStartNtoA(rid, nombre, &a, 1000000, 1) >= 0 ? a.s_addr : 0;
}

/* Lo que tarda cada uno en aceptar una conexión, que es una ida y vuelta: a todos a la vez, y dos veces. */
static void medir(void)
{
    static u8 bufer[1024];
    u32 ip[MEDIDOS], desde[MEDIDOS];
    s32 s[MEDIDOS], i, vez, n = sMedirCuantos < MEDIDOS ? sMedirCuantos : MEDIDOS, rid = -1;

    Registro("red: medir, encendida; libre %d KB", (int)Red_Libre());
    sceNetResolverInit();
    if (sceNetResolverCreate(&rid, bufer, sizeof bufer) < 0)
        rid = -1;
    for (i = 0; i < n; i++)
        ip[i] = direccion(rid, sMedir[i].nombre);
    Registro("red: medir, %d nombres vistos", (int)n);
    if (rid >= 0)
        sceNetResolverDelete(rid);
    sceNetResolverTerm();
    for (vez = 0; vez < 2; vez++) {
        const u32 empieza = Red_Ms();
        s32 quedan = 0;

        for (i = 0; i < n; i++) {
            struct sockaddr_in a;
            int uno = 1;

            s[i] = ip[i] != 0 ? sceNetInetSocket(AF_INET, SOCK_STREAM, 0) : -1;
            if (s[i] < 0)
                continue;
            sceNetInetSetsockopt(s[i], SOL_SOCKET, SIN_ESPERA, &uno, sizeof uno);
            memset(&a, 0, sizeof a);
            a.sin_len = sizeof a;
            a.sin_family = AF_INET;
            a.sin_port = (u16)(PUERTO_SERVIDOR >> 8 | (PUERTO_SERVIDOR & 255) << 8);
            a.sin_addr.s_addr = ip[i];
            desde[i] = Red_Ms();
            sceNetInetConnect(s[i], (struct sockaddr *)&a, sizeof a);
            quedan++;
        }
        Registro("red: medir, vez %d, %d conexiones", (int)vez + 1, (int)quedan);
        while (quedan > 0 && Red_Ms() - empieza < MEDIR_MS) {
            /* hecha: se puede escribir en ella (también si ha fallado) y tiene a alguien al otro lado */
            fd_set listos;
            SceNetInetTimeval t = { 0, 3000 };
            s32 mayor = 0;

            FD_ZERO(&listos);
            for (i = 0; i < n; i++)
                if (s[i] >= 0) {
                    FD_SET(s[i], &listos);
                    mayor = s[i] > mayor ? s[i] : mayor;
                }
            if (sceNetInetSelect(mayor + 1, NULL, &listos, NULL, &t) <= 0)
                FD_ZERO(&listos);
            for (i = 0; i < n; i++) {
                struct sockaddr_in quien;
                socklen_t largo = sizeof quien;
                s32 ms;

                if (s[i] < 0 || !FD_ISSET(s[i], &listos) || sceNetInetGetpeername(s[i], (struct sockaddr *)&quien, &largo) < 0)
                    continue;
                ms = (s32)(Red_Ms() - desde[i]);
                if (sMedir[i].ping < 0 || ms < sMedir[i].ping)
                    sMedir[i].ping = ms;
                sceNetInetClose(s[i]);
                s[i] = -1;
                quedan--;
            }
            sceKernelDelayThread(3000);
        }
        for (i = 0; i < n; i++)
            if (s[i] >= 0)
                sceNetInetClose(s[i]);
    }
}

static int trabajo(SceSize args, void *argp)
{
    (void)args;
    (void)argp;
    if (sCambiar[0] != 0) {
        const s32 estaba = sHay.adhoc;
        SceUID f;

        apagar();
        f = sceIoOpen(SERVIDOR_TXT, PSP_O_WRONLY | PSP_O_CREAT | PSP_O_TRUNC, 0777);
        if (f >= 0) {
            sceIoWrite(f, sCambiar, strlen(sCambiar));
            sceIoWrite(f, "\n", 1);
            sceIoClose(f);
        }
        if (estaba)                     /* aemu no se descarga, y guarda la dirección del primero */
            aemu_OlvidarServidor();
        sCambiar[0] = 0;
    }
    if (!sHay.ctl || sEstado == RED_ERROR) {
        apagar();
        if (encender() == RED_ERROR)
            return 0;
    }
    if (sMedir != NULL && Red_Cambia())     /* en PPSSPP no serviría de nada: contesta a todo, y sus DNS paran la emulación */
        medir();
    Registro("red: trabajo hecho");
    return 0;
}

s32 Red_Trabajando(void)
{
    SceUInt nada = 0;

    if (sHilo < 0)
        return 0;
    if (sceKernelWaitThreadEnd(sHilo, &nada) < 0)
        return 1;
    sceKernelDeleteThread(sHilo);
    sHilo = -1;
    sMedir = NULL;
    return 0;
}

static void empezar(void)
{
    if (sEstado != RED_ERROR)
        Red_Salir();
    /* con menos prioridad que el menú: se sigue dibujando */
    sHilo = sceKernelCreateThread("red", trabajo, 0x28, 0x8000, PSP_THREAD_ATTR_USER, NULL);
    if (sHilo < 0) {
        falla("hilo", sHilo);
        return;
    }
    sceKernelStartThread(sHilo, 0, NULL);
}

void Red_Medir(RedServidor *s, s32 n)
{
    s32 i;

    for (i = 0; i < n; i++)
        s[i].ping = -1;
    sMedir = s;
    sMedirCuantos = n;
    empezar();
}

void Red_Cambiar(const char *servidor)
{
    snprintf(sCambiar, sizeof sCambiar, "%s", servidor);
    empezar();
}

void Red_Cerrar(void)
{
    while (Red_Trabajando())
        sceKernelDelayThread(10000);
    apagar();
}

/* ---- Los grupos del servidor ---- */

#define BUSCAR_MS 6000

static s32 sBusca;                      /* 1: por salir del grupo; 2: preguntando */
static u32 sBuscaDesde;

void Red_Buscar(void)
{
    Red_Salir();
    sBusca = 1;
    sBuscaDesde = Red_Ms();
}

s32 Red_Grupos(char (*grupos)[9], s32 cuantos)
{
    static SceNetAdhocctlScanInfo lista[32];
    int e = 0, largo = sizeof lista;
    s32 i, n;

    if (sBusca == 0 || !sHay.ctl || Red_Ms() - sBuscaDesde > BUSCAR_MS) {
        sBusca = 0;
        return -2;
    }
    if (sceNetAdhocctlGetState(&e) < 0 || e != 0)
        return -1;
    if (sBusca == 1) {
        if (sceNetAdhocctlScan() >= 0) {
            sBusca = 2;
            sceKernelDelayThread(1000);
        }
        return -1;
    }
    sBusca = 0;
    memset(lista, 0, sizeof lista);
    if (sceNetAdhocctlGetScanInfo(&largo, lista) < 0)
        return 0;
    n = largo / (int)sizeof lista[0];
    n = n < cuantos ? n : cuantos;
    for (i = 0; i < n; i++) {
        memcpy(grupos[i], lista[i].name, 8);
        grupos[i][8] = 0;
    }
    return n;
}

s32 Red_Libre(void)
{
    return (s32)(sceKernelTotalFreeMemSize() / 1024);
}

const char *Red_Fallo(s32 *codigo)
{
    *codigo = sCodigo;
    return sQue;
}

s32 Red_HayWifi(void)
{
    return sceWlanGetSwitchState() != 0;
}

u32 Red_Ms(void)
{
    return (u32)(sceKernelGetSystemTimeWide() / 1000);
}

u32 Red_Azar(void)
{
    return sceKernelGetSystemTimeLow();
}

void Red_Dormir(u32 us)
{
    sceKernelDelayThread(us);
}
