#define PSP_LEGACY_TYPES_DEFINED        /* los tipos u8, s32... son los del juego (port_compat.h) */
#include <pspkernel.h>
#include <pspnet.h>
#include <pspnet_adhoc.h>
#include <pspnet_adhocctl.h>
#include <psputility_netmodules.h>
#include <pspwlan.h>
#include <string.h>

#include "red_adhoc.h"

#define PUERTO 3657
#define VECINOS 8

static s32 sEstado, sPdp = -1, sCodigo;
static const char *sQue = "";
static struct { u8 comun, adhoc, red, iniciado, ctl, grupo; } sHay;
static u8 sMac[8], sOtro[8], sDe[8];    /* la de aquí, la del otro jugador y la del último paquete */
static u8 sVecinos[VECINOS][8];         /* los demás del grupo, mientras no se sabe cuál es el otro */
static s32 sCuantos, sFijado, sEnGrupo, sTurno;

static s32 falla(const char *que, s32 codigo)
{
    sQue = que;
    sCodigo = codigo;
    return sEstado = RED_ERROR;
}

s32 Red_Abrir(s32 anfitrion, const char *grupo)
{
    struct productStruct producto;
    char g[12];
    s32 r;

    Red_Cerrar();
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
    memset(g, 0, sizeof g);
    strncpy(g, grupo, 8);
    r = anfitrion ? sceNetAdhocctlCreate(g) : sceNetAdhocctlConnect(g);
    if (r < 0)
        return falla(anfitrion ? "sceNetAdhocctlCreate" : "sceNetAdhocctlConnect", r);
    sHay.grupo = 1;
    return sEstado = RED_BUSCANDO;
}

s32 Red_Avanzar(void)
{
    static struct SceNetAdhocctlPeerInfo lista[VECINOS];
    static const u8 NADIE[6];
    int e = 0, largo = sizeof lista, i;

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

void Red_Cerrar(void)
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
    sCuantos = sFijado = sEnGrupo = 0;
    sEstado = RED_CERRADA;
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
