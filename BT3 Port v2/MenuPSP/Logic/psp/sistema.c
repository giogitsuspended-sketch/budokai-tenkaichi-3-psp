/* El programa del menú en la PSP: arranque, lectura del mando, registro, errores y salida. Lo que el juego pide en cada
 * cuadro está en consola.c, y el dibujo, en dib_ge.c.
 *
 * Todo cuelga de la carpeta del EBOOT (argv[0]): assets/menu/, traspaso.bin, registro.txt y registro_anterior.txt. En una ISO, los datos
 * están en su USRDIR y lo que se escribe va a la tarjeta (rutas.h). */
#define PSP_LEGACY_TYPES_DEFINED        /* los tipos u8, s32... son los del juego (port_compat.h) */
#include <pspctrl.h>
#include <pspdebug.h>
#include <pspdisplay.h>
#include <pspiofilemgr.h>
#include <pspkernel.h>
#include <psppower.h>
#include <pspsdk.h>

#include <stdarg.h>
#include <stdio.h>
#include <string.h>

#include "ajustes.h"
#include "archivos.h"
#include "autoguardado.h"
#include "combate.h"
#include "consola.h"
#include "depura.h"
#include "dib.h"
#include "dib_ge.h"
#include "escena3d.h"
#include "guardado.h"
#include "simulado.h"
#include "mando.h"
#include "medidas.h"
#include "memoria64.h"
#include "programa.h"
#include "repeticiones.h"
#include "retorno.h"
#include "sala.h"
#include "rutas.h"
#include "sonido.h"
#include "video_psp.h"
#include "battle/battle_setup.h"

PSP_MODULE_INFO("BT3MENU", PSP_MODULE_USER, 1, 0);
PSP_MAIN_THREAD_ATTR(PSP_THREAD_ATTR_USER | PSP_THREAD_ATTR_VFPU);
PSP_MAIN_THREAD_STACK_SIZE_KB(256);
/* Los 13 MB del primer trozo del heap del juego (memoria.c) y 768 KB más para la biblioteca de C, que lo reserva todo antes de main. Lo demás
 * queda para el sonido. Con 512, los textos de un idioma (unos 400 KB, idioma.c) no dejaban sitio a los 16 MB y el juego no arrancaba. */
#define HEAP_KB (13 * 1024 + 768)
PSP_HEAP_SIZE_KB(HEAP_KB);

#define ESPERA_SALIDA 2000000           /* µs que tiene el programa para cerrar en orden tras HOME */
#define ESPERA_GUARDADO 20000000        /* y los que se espera antes a la partida que se esté guardando, como mucho */
#define CUADROS_SIN_MEDIR 4             /* los primeros de cada pantalla llevan dentro la carga */
#define CUADROS_AL_DESPERTAR 10         /* el que se quedó a medias al dormir, y los que vuelven a copiar las texturas */

#define COMPROBAR(nuestro, suyo) _Static_assert((nuestro) == (suyo), #suyo)
COMPROBAR(MANDO_PSP_SELECT, PSP_CTRL_SELECT);
COMPROBAR(MANDO_PSP_START, PSP_CTRL_START);
COMPROBAR(MANDO_PSP_ARRIBA, PSP_CTRL_UP);
COMPROBAR(MANDO_PSP_DERECHA, PSP_CTRL_RIGHT);
COMPROBAR(MANDO_PSP_ABAJO, PSP_CTRL_DOWN);
COMPROBAR(MANDO_PSP_IZQUIERDA, PSP_CTRL_LEFT);
COMPROBAR(MANDO_PSP_L, PSP_CTRL_LTRIGGER);
COMPROBAR(MANDO_PSP_R, PSP_CTRL_RTRIGGER);
COMPROBAR(MANDO_PSP_TRIANGULO, PSP_CTRL_TRIANGLE);
COMPROBAR(MANDO_PSP_CIRCULO, PSP_CTRL_CIRCLE);
COMPROBAR(MANDO_PSP_EQUIS, PSP_CTRL_CROSS);
COMPROBAR(MANDO_PSP_CUADRADO, PSP_CTRL_SQUARE);

/* Del juego: su cabecera choca con las de arriba */
s32 Progress_Main(s32 arg);
#ifdef MENU_AZAR
u32 Azar_Botones(void);                 /* azar.c */
void Azar_Empezar(const char *ruta);
#endif
s32 Heap_GetFreeSize(void);
s32 Heap_GetTotalSize(void);
u32 Heap_GetLargestFree(void);
extern struct Title *gTitle;
extern struct MainMenu *gMainMenu;
extern struct BootCard *gBootCard;
extern struct Logo *gLogo;
extern const u8 *gProgress;
#define PROGRESS_MODE 0x18              /* ViewProgress.mode (battle/view_a.h) */

static char sBase[200];                 /* carpeta del EBOOT, con la barra final, o vacía */
static const char *sEscribe = "";      /* donde se escribe: sBase, o la tarjeta si el juego es una ISO */
static char sRutaRegistro[256];
static s32 sRegistroMal;
static SceUID sRegistroAbierto = -1;     /* entre registro_seguido(1) y registro_seguido(0) */
static s32 sSinMedir;                   /* lecturas del mando en las que lo medido no vale: lleva dentro el registro, o dormir */
static volatile s32 sDurmiendo;         /* del aviso de que la consola se va a dormir al de que ha despertado */
static volatile s32 sSalir;
static volatile s32 sSaltando;           /* se está abriendo el combate: HOME ya no hace nada */
static volatile s32 sReloj;             /* la consola ha despertado: hay que volver a poner la velocidad */
static s32 sDespertada;                 /* y falta anotarlo */
static u32 sInicioJuego;

/* ---- Registro ---- */

static void ruta_de(char *ruta, s32 tam, const char *archivo)
{
    snprintf(ruta, tam, "%s%s", sEscribe, archivo);
}

/* Se abre y se cierra en cada línea: si el programa se cuelga, lo anotado ya está en la tarjeta, y al salir no queda nada
 * abierto. Con sceIo y no con stdio, que pide memoria: así también se puede anotar que no la hay. */
void Registro(const char *formato, ...)
{
    char linea[300];
    u32 ms = (u32)(sceKernelGetSystemTimeWide() / 1000);
    va_list args;
    s32 n;
    SceUID f;

    if (sSinMedir < 2)
        sSinMedir = 2;  /* el cuadro en marcha, o el siguiente si el de ahora ya se envió */
    n = snprintf(linea, sizeof linea, "[%u.%03u] ", (unsigned)(ms / 1000), (unsigned)(ms % 1000));
    va_start(args, formato);
    vsnprintf(linea + n, sizeof linea - 2 - n, formato, args);
    va_end(args);
    strcat(linea, "\r\n");
    n = strlen(linea);

    f = sRegistroAbierto >= 0 ? sRegistroAbierto : sceIoOpen(sRutaRegistro, PSP_O_WRONLY | PSP_O_CREAT | PSP_O_APPEND, 0777);
    if (f < 0) {
        sRegistroMal = 1;
        return;
    }
    if (sceIoWrite(f, linea, n) != n)
        sRegistroMal = 1;
    if (f != sRegistroAbierto && sceIoClose(f) < 0)
        sRegistroMal = 1;
}

/* Los resúmenes son muchas líneas juntas, y lo que más tarda es abrir y cerrar. */
static void registro_seguido(s32 empieza)
{
    if (empieza) {
        sRegistroAbierto = sceIoOpen(sRutaRegistro, PSP_O_WRONLY | PSP_O_CREAT | PSP_O_APPEND, 0777);
    } else if (sRegistroAbierto >= 0) {
        if (sceIoClose(sRegistroAbierto) < 0)
            sRegistroMal = 1;
        sRegistroAbierto = -1;
    }
}

/* argv[1] solo lo hay cuando el programa se abre desde el combate: entonces es la misma partida y se sigue en el mismo. */
static void iniciar_registro(s32 desde_el_xmb)
{
    static char anterior[256];

    ruta_de(sRutaRegistro, sizeof sRutaRegistro, "registro.txt");
    if (!desde_el_xmb)
        return;
    ruta_de(anterior, sizeof anterior, "registro_anterior.txt");
    remove(anterior);           /* en la PSP rename no sustituye un archivo que ya existe */
    rename(sRutaRegistro, anterior);
}

/* ---- Salida ---- */

/* Con HOME solo se avisa: el GE lo cierra el hilo que dibuja, que puede estar a medio cuadro. Si ese hilo está atascado y no
 * lo hace a tiempo, se sale igualmente. Una partida a medio guardar se acaba antes. */
static int al_salir(int a, int b, void *c)
{
    s32 esperado;

    (void)a;
    (void)b;
    (void)c;
    if (sSaltando)
        return 0;
    sSalir = 1;
    for (esperado = 0; Guardado_Ocupado() && esperado < ESPERA_GUARDADO; esperado += 100000)
        sceKernelDelayThread(100000);
    sceKernelDelayThread(ESPERA_SALIDA);
    sceKernelExitGame();
    return 0;
}

/* La consola se duerme o despierta. Aquí solo se avisa: los archivos los reabre el hilo que lee el sonido.
 *
 * El aviso del botón llega antes que el de dormir, pero no siempre acaba en eso (al mantenerlo se apaga del todo, y un
 * programa puede impedir que se duerma), y entonces no hay aviso de despertar. Por eso no vale como el de dormir, que para
 * las lecturas hasta que se despierte: solo las aplaza 400 ms, y lo que suena sigue de los búferes. */
static int al_dormir(int a, int estado, void *c)
{
    (void)a;
    (void)c;
    if (estado & (PSP_POWER_CB_SUSPENDING | PSP_POWER_CB_STANDBY)) {
        sDurmiendo = 1;
        Sonido_Suspendido();
        Guardado_Suspendido();
    }
    if (estado & (PSP_POWER_CB_RESUMING | PSP_POWER_CB_RESUME_COMPLETE)) {
        Sonido_Reanudado();
        Guardado_Reanudado();
        sReloj = 1;                     /* antes que lo siguiente: el hilo del juego no puede ver las dos cosas a cero */
        sDurmiendo = 0;
    } else if (estado & PSP_POWER_CB_POWER_SWITCH) {
        Sonido_BotonApagado();
    }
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

/* Al dejar una pantalla y al salir. El despertar se anota aquí y no al momento: la tarjeta puede no estar lista aún, y
 * Error_Archivo diría que no se puede escribir. */
static void anotar_sonido(void)
{
    if (sDespertada)
        Registro("la consola se ha dormido y ha despertado");
    sDespertada = 0;
    Guardado_Anotar();
    Sonido_Resumen();
}

/* Los archivos se cierran en cada uso, y los del sonido, con sus hilos. */
static void anotar_medidas(s32 con_comparacion);
static void salir(void) __attribute__((noreturn));
static void salir(void)
{
    Video_Salir();
    Dib_Cerrar();
    Sonido_Cerrar();
    anotar_sonido();
    Registro("salida");
    sceKernelExitGame();
    for (;;)
        sceKernelSleepThread();
}

/* ---- Errores ---- */

s32 Archivos_Esperar(s32 us)
{
    if (us > 0)
        sceKernelDelayThread(us);
    return Sonido_Despertando();
}

/* La pantalla en la que se está o que se está cargando. */
static const char *pantalla(void)
{
    static char otra[16];
    s32 modo;

    if (gProgress == NULL)
        return "arranque";
    if (gBootCard != NULL)
        return "comprobar la tarjeta";
    if (gLogo != NULL)
        return "logotipo";
    modo = *(const s32 *)(gProgress + PROGRESS_MODE);
    if (modo == 1 || modo == 4)
        return modo == 1 ? "titulo" : "menu principal";
    if (modo == 62)
        return "opciones";
    snprintf(otra, sizeof otra, "modo %d", (int)modo);
    return otra;
}

/* Valen en cualquier momento, también antes de Dib_Iniciar y sin memoria libre. El dibujo es de la CPU. */
static void empezar_error(void)
{
    Dib_Cerrar();
    Sonido_Cerrar();
}

static void pantalla_error(void)
{
    pspDebugScreenInit();
    pspDebugScreenPrintf("\n\n  BT3 Menu: no se puede seguir\n\n\n");
}

static void acabar_error(void) __attribute__((noreturn));
static void acabar_error(void)
{
    SceCtrlData mando;
    s32 suelto = 0;

    pspDebugScreenPrintf("  %s\n\n\n  X: salir\n", sRegistroMal ? "Ademas, NO SE PUEDE ESCRIBIR registro.txt."
                                                              : "Los detalles estan en registro.txt.");
    /* X tiene que soltarse antes: podía venir pulsada del menú */
    while (!sSalir) {
        sceDisplayWaitVblankStart();
        memset(&mando, 0, sizeof mando);
        sceCtrlPeekBufferPositive(&mando, 1);
        if (!(mando.Buttons & PSP_CTRL_CROSS))
            suelto = 1;
        else if (suelto)
            break;
    }
    salir();
}

void Error_Archivo(const char *nombre)
{
    empezar_error();
    Registro("ERROR: no se pudo cargar '%s'; pantalla: %s; memoria libre %d KB", nombre, pantalla(),
             (int)(sceKernelTotalFreeMemSize() / 1024));
    pantalla_error();
    pspDebugScreenPrintf("  No se pudo cargar:  %s\n\n\n", nombre);
    pspDebugScreenPrintf("  Si es un archivo (.bin), falta, esta incompleto o la\n  tarjeta no responde: vuelve a copiar la carpeta data.\n\n");
    pspDebugScreenPrintf("  Si no lo es, fallo la consola:\n  apagala del todo y prueba otra vez.\n\n\n");
    acabar_error();
}

void Error_Memoria(const char *que, u32 pedidos)
{
    s32 libres = Heap_GetFreeSize(), mayor = (s32)Heap_GetLargestFree();

    empezar_error();
    Registro("ERROR: sin memoria para '%s': pedidos %u bytes; pantalla: %s; heap del juego: libre %d de %d bytes, bloque mayor %d; "
             "memoria libre %d KB", que, (unsigned)pedidos, pantalla(), (int)libres, (int)Heap_GetTotalSize(), (int)mayor,
             (int)(sceKernelTotalFreeMemSize() / 1024));
    pantalla_error();
    pspDebugScreenPrintf("  No hay memoria para:  %s\n\n", que);
    pspDebugScreenPrintf("  Hacen falta %u KB. Libres: %d KB.\n  El bloque mayor: %d KB.\n\n\n", (unsigned)((pedidos + 1023) / 1024),
                         (int)(libres / 1024), (int)(mayor / 1024));
    pspDebugScreenPrintf("  No falta ningun archivo.\n  Apaga la consola del todo y prueba otra vez.\n\n\n");
    acabar_error();
}

static void error_salto(void) __attribute__((noreturn));
static void error_salto(void)
{
    sSaltando = 0;
    pantalla_error();
    pspDebugScreenPrintf("  No se pudo abrir el combate.\n\n  Vuelve a abrir el menu desde el XMB.\n\n\n");
    acabar_error();
}

/* ---- Combate ---- */

/* La pelea preparada: en el combate, si puede ser, y si no, simulada. Al combate se va cerrando este programa: cuando acaba lo abre
 * otra vez, y Retorno_Cargar sigue donde estaba. */
static void pelear(const char *traspaso)
{
    static char eboot[256];
#ifdef MENU_AZAR
    const char *no = "pulsando al azar";
#else
    const char *no = Combate_Buscar(sBase, eboot, sizeof eboot);
#endif
    s32 esperado;

    if (no != NULL && Battle_GetMode() == BTL_MODE_DEMO) {
        /* sin el combate, la demostración se salta y se sigue en el título */
        Registro("demostracion saltada: %s", no);
        return;
    }
    if (no != NULL) {
        Registro("pelea simulada: %s", no);
        Simulado_Correr(no);
        return;
    }
    if (!Rutas_EnDisco(eboot) && !Memoria64_Poner(eboot, gAjustes.mem64 && Memoria64_Hay()) && gAjustes.mem64)
        Registro("64 MB: el programa del combate no los puede pedir");
    sSaltando = 1;
    if (sSalir)                 /* HOME justo antes: gana HOME */
        salir();
    for (esperado = 0; Guardado_Ocupado() && esperado < ESPERA_GUARDADO; esperado += 100000)
        sceKernelDelayThread(100000);
    anotar_medidas(0);
    Video_Salir();
    empezar_error();            /* cierra el GE y el sonido */
    anotar_sonido();
    Sala_Lanzar();
    if (!Retorno_Enviar(traspaso)) {
        Registro("ERROR: no se pudo escribir el traspaso");
        error_salto();
    }
    Salto_Lanzar(eboot, sEscribe);
    remove(traspaso);
    error_salto();
}

/* ---- Cuadro ---- */

extern int sctrlHENGetSpeed(void);     /* SystemCtrlForUser, ARK; donde no está, devuelve un error */

static s32 sMhz;

/* La de los ajustes (222 o 333; los 443 son solo de la pelea). Si ARK ya la tiene por encima de 333 no hace caso, y tampoco baja al
 * dormirse la consola, que se puede apagar de golpe: entonces no se la deja dormir, como en Logic/src/datos/velocidad.rs. */
static void poner_reloj(void)
{
    static s32 pasada;
    int hay = sctrlHENGetSpeed();

    sMhz = Ajustes_Mhz();
    scePowerSetClockFrequency(sMhz, sMhz, sMhz / 2);
    if (hay > 340 && hay < 1000 && !pasada) {
        pasada = 1;
        scePowerLock(0);
        Registro("reloj: el firmware lo tiene a %d MHz; la consola no se duerme", hay);
    }
}

/* medir.txt junto al EBOOT: con el menú quieto se dibuja de cada una de estas maneras, dos rondas de COMPARAR_CUADROS cuadros, una sola
 * vez. Después se sigue con la última, que es la normal, y las medidas empiezan de cero: esas son las que dicen si va a 60. La
 * imagen es la misma con todas. Un cuadradito en la esquina dice cómo va. */
static const ManeraDibujo MANERAS[] = {
    { "antes", 0 },
    { "letras juntas", DIB_LETRAS },
    { "columnas", DIB_COLUMNAS },
    { "sin lo transparente", DIB_RECORTAR },
    { "texturas en VRAM", DIB_VRAM },
    { "todo", DIB_TODO },
};
#define N_MANERAS ((s32)(sizeof MANERAS / sizeof MANERAS[0]))
static s32 sComparar;
static s32 sQuieto;                     /* cuadros seguidos sin tocar nada, desde que se entró en la pantalla */
#define MARCA_COMPARANDO 0x800090FFu    /* naranja; r en el byte bajo */
#define MARCA_ACABADO 0x8000FF00u       /* verde */

/* Al dejar una pantalla, al salir y al acabar de comparar */
static void anotar_medidas(s32 con_comparacion)
{
    registro_seguido(1);
    Medidas_Anotar();
    if (sComparar && con_comparacion)
        Comparar_Anotar(MANERAS, N_MANERAS);
    registro_seguido(0);
}

static void empezar_medidas(u32 carga)
{
    const char *nombre = gMainMenu == NULL || !sComparar ? pantalla()
                         : Comparar_Acabado() ? "menu principal, USO NORMAL (estas valen)"
                                              : "menu principal, COMPARANDO (estas no valen)";

    Medidas_Pantalla(nombre, carga, Heap_GetFreeSize() / 1024, sceKernelTotalFreeMemSize() / 1024);
}

/* Una pantalla nueva por cada Dib_Esperar, porque del menú se puede volver al propio menú. */
static void medir(void)
{
    static u32 espera = ~0u, perdidos_vistos, cuadros;
    const DibMedida *m = Dib_Medida();
    MedidaCuadro c;
    s32 vale;

    if (m->esperas != espera) {
        u32 carga = sceKernelGetSystemTimeLow() - (m->esperas > 0 ? m->espera_en : sInicioJuego);

        if (cuadros > CUADROS_SIN_MEDIR) {
            anotar_medidas(0);
            anotar_sonido();
        }
        empezar_medidas(carga);
        espera = m->esperas;
        cuadros = 0;
        sQuieto = 0;
    }
    vale = sSinMedir == 0 && !sDurmiendo && ++cuadros > CUADROS_SIN_MEDIR;
    if (sSinMedir > 0)
        sSinMedir--;
    c = (MedidaCuadro){
        .cpu = { m->cpu_us, m->cpu_vigilado, m->velo },
        .ge = { m->ge_us, m->ge_vigilado, m->ge_velo },
        .cpu_vale = vale,
        .ge_vale = vale,
        .dibujos = m->quads,
        .perdidos = m->cuadros_perdidos - perdidos_vistos,
        .envio = m->envio_us,
    };
    perdidos_vistos = m->cuadros_perdidos;
    Medidas_Cuadro(&c);
    Depura_Heap((Heap_GetTotalSize() - Heap_GetFreeSize()) / 1024, Heap_GetTotalSize() / 1024);
    if (!sComparar)
        return;
    if (gMainMenu == NULL) {
        Dib_Tecnicas(DIB_TODO);
        Dib_Marca(0);
        return;
    }
    if (!Comparar_Acabado()) {
        Dib_Tecnicas(Comparar_Cuadro(MANERAS, N_MANERAS, sQuieto, &c));
        if (Comparar_Acabado()) {       /* escribir cuesta algún cuadro, que no se cuenta */
            anotar_medidas(1);
            anotar_sonido();
            empezar_medidas(0);
            cuadros = 0;
        }
    }
    Dib_Marca(Comparar_Acabado() ? MARCA_ACABADO : MARCA_COMPARANDO);
}

/* Todas las pantallas la llaman una vez por cuadro. */
u32 Mando_LeerBotones(void)
{
    SceCtrlData mando;
    u32 botones;

    if (sSalir && !Guardado_Ocupado()) {
        anotar_medidas(1);
        salir();
    }
    if (sMhz != Ajustes_Mhz())
        poner_reloj();
    if (sReloj) {
        sReloj = 0;
        sDespertada = 1;
        poner_reloj();
        Dib_Despertar();
        sSinMedir = CUADROS_AL_DESPERTAR;
        sQuieto = 0;
    }
    medir();
    Autoguardado_Cuadro(Dib_Medida()->esperas);
    memset(&mando, 0, sizeof mando);
    mando.Lx = mando.Ly = MANDO_CENTRO;
    sceCtrlPeekBufferPositive(&mando, 1);
    botones = Mando_Procesar(mando.Buttons, mando.Lx, mando.Ly);
#ifdef MENU_AZAR
    botones = Azar_Botones();
#endif
    sQuieto = botones != 0 ? 0 : sQuieto + 1;
    return botones;
}

/* ---- Arranque ---- */

static void iniciar_base(const char *eboot)
{
    char *barra;

    if ((size_t)snprintf(sBase, sizeof sBase, "%s", eboot) >= sizeof sBase)
        sBase[0] = 0;
    barra = strrchr(sBase, '/');
    if (barra != NULL)
        barra[1] = 0;
    else
        sBase[0] = 0;
    if (Rutas_EnDisco(sBase))
        strcpy(sBase, RUTAS_DISCO);     /* el programa está en SYSDIR y los datos, en USRDIR */
    sEscribe = Rutas_Escribible(sBase);
    if (sEscribe != sBase)
        sceIoMkdir("ms0:/BT3PSP", 0777);
}

static void anotar_memoria(const char *cuando)
{
    Registro("%s: libre %d KB, bloque mayor %d KB", cuando, (int)(sceKernelTotalFreeMemSize() / 1024),
             (int)(sceKernelMaxFreeMemSize() / 1024));
}

int main(int argc, char **argv)
{
    static char datos[256], traspaso[256], icono[256];
    SceIoStat estado;
    SceUID hilo;

    /* en la PSP real una división entre cero detiene el programa si no se desactivan */
    pspSdkDisableFPUExceptions();
    poner_reloj();
    iniciar_base(argc > 0 ? argv[0] : "");
    iniciar_registro(argc <= 1);
    Registro("arranque del menu, compilado %s %s, firmware 0x%08X, argumentos %d, ruta %s", __DATE__, __TIME__,
             (unsigned)sceKernelDevkitVersion(), argc, argc > 0 ? argv[0] : "(ninguna)");
    Registro("memoria: %d KB libres antes de reservar el heap", HEAP_KB + (int)(sceKernelTotalFreeMemSize() / 1024));
    anotar_memoria("con el heap reservado");

    hilo = sceKernelCreateThread("home", hilo_home, 0x11, 0x1000, PSP_THREAD_ATTR_USER, NULL);
    if (hilo >= 0)
        sceKernelStartThread(hilo, 0, NULL);
    sceCtrlSetSamplingCycle(0);
    sceCtrlSetSamplingMode(PSP_CTRL_MODE_ANALOG);

    if (Dib_Iniciar() != 0)
        Error_Archivo("pantalla (GE)");
    Dib_Vigilar(&gSonidoTarjeta);
    Sonido_Iniciar();
    if (Rutas_Raiz(datos, sizeof datos, sBase))
        Registro("datos: carpeta data");
    Rutas_De(icono, sizeof icono, datos, "icono_partida.png");
    Guardado_Iniciar(sEscribe, icono, "0000");
    Repeticiones_Iniciar(sEscribe);
    Sala_Iniciar(sBase);
    Escena3D_Iniciar(sBase);
    Ajustes_Iniciar(sBase);
    Juego_Iniciar(datos);
    anotar_memoria("con el juego iniciado");
    Registro("heap del juego: libre %d de %d KB", (int)(Heap_GetFreeSize() / 1024), (int)(Heap_GetTotalSize() / 1024));
    ruta_de(traspaso, sizeof traspaso, "traspaso.bin");
    if (Retorno_Cargar(traspaso))
        Sala_Volver();
    ruta_de(datos, sizeof datos, "medir.txt");
    sComparar = sceIoGetstat(datos, &estado) >= 0;
    if (sComparar)
        Registro("medir.txt: con el menu quieto, %d rondas de %d maneras de dibujar, %d cuadros cada una", COMPARAR_RONDAS,
                 (int)N_MANERAS, COMPARAR_CUADROS);
    sInicioJuego = sceKernelGetSystemTimeLow();

#ifdef MENU_AZAR
    ruta_de(datos, sizeof datos, "modo.txt");
    Azar_Empezar(datos);
#endif
    for (;;) {
        Progress_Main(0);       /* vuelve con una pelea preparada */
        pelear(traspaso);
    }
}
