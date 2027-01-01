/* La sala de «1P VS 2P» (psp/sala.c) y las pantallas de Online (psp/linea.c) entre tres consolas simuladas: un proceso cada una, con UDP en este
 * PC, retraso, varios servidores que no se hablan, y un tercero que quiere entrar. No necesita los datos del juego. El transporte de aquí se porta como psp/red_adhoc.c, que solo se puede probar en la PSP o en PPSSPP.
 * El tiempo va diez veces más deprisa. Escrito por Claude. */
#define _GNU_SOURCE
#include "../../psp/sala.c"
#include "../../psp/linea.c"

#include <arpa/inet.h>
#include <fcntl.h>
#include <netinet/in.h>
#include <signal.h>
#include <stddef.h>
#include <sys/mman.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

#define CONSOLAS 3
#define IDA_MS 40

#define EXIGE(x) do { if (!(x)) { fprintf(stderr, "consola %d, linea %d: %s\n", sSoy, __LINE__, #x); _exit(1); } } while (0)

/* ---- Lo que hay entre las consolas ---- */

static struct {
    volatile char grupo[CONSOLAS][16];  /* en qué grupo está cada una; vacío, en ninguno */
    volatile s32 servidor[CONSOLAS];    /* y en qué servidor; los grupos de uno no se ven en los otros */
    volatile char codigo[8];
    volatile s32 fase[CONSOLAS];
    volatile s32 enviados[CONSOLAS];
    volatile u32 semilla[CONSOLAS], resumen[CONSOLAS];
} *sComun;

static s32 sSoy, sSock, sSinServidor;
static s32 sCerca = 0, sCambia = 1;     /* el servidor más cercano a esta consola; y si puede cambiar */
static u32 sHasta_;                      /* el trabajo del otro hilo acaba a esta hora */
static s32 sBuscando, sPrestada;
static struct sockaddr_in sDir[CONSOLAS];

u32 Red_Ms(void)
{
    struct timespec t;

    clock_gettime(CLOCK_MONOTONIC, &t);
    return (u32)((u64)t.tv_sec * 10000 + t.tv_nsec / 100000);
}
void Red_Dormir(u32 us) { usleep(us / 10); }
u32 Red_Azar(void) { return (Red_Ms() * 1000 + sSoy) * 2654435761u >> 7; }
s32 Red_HayWifi(void) { return 1; }

static s32 sEstadoRed, sOtroEs = -1, sDeQuien = -1;

static s32 vecino(s32 i)
{
    return i != sSoy && sComun->grupo[i][0] != 0 && sComun->servidor[i] == sComun->servidor[sSoy] && strcmp((char *)sComun->grupo[i], (char *)sComun->grupo[sSoy]) == 0;
}

typedef struct { u32 hora; s32 de, tam; u8 datos[1200]; } Sobre;
static Sobre sCola[256];
static s32 sLee, sEscribe;

s32 Red_Abrir(s32 anfitrion, const char *grupo)
{
    (void)anfitrion;
    EXIGE(sPrestada);
    if (!sSinServidor)
        strcpy((char *)sComun->grupo[sSoy], grupo);
    return sEstadoRed = RED_BUSCANDO;
}
s32 Red_Avanzar(void)
{
    s32 i;

    if (sEstadoRed == RED_BUSCANDO)
        for (i = 0; i < CONSOLAS; i++)
            if (vecino(i))
                sEstadoRed = RED_CONECTADA;
    return sEstadoRed;
}
s32 Red_Estado(void) { return sEstadoRed; }
s32 Red_EnGrupo(void) { return sComun->grupo[sSoy][0] != 0; }
static void a(s32 quien, const void *datos, s32 tam)
{
    Sobre s;

    s.hora = Red_Ms();
    s.de = sSoy;
    s.tam = tam;
    EXIGE(tam <= (s32)sizeof s.datos);
    memcpy(s.datos, datos, tam);
    sComun->enviados[sSoy]++;
    sendto(sSock, &s, offsetof(Sobre, datos) + tam, 0, (struct sockaddr *)&sDir[quien], sizeof sDir[0]);
}
void Red_Enviar(const void *datos, s32 tam)
{
    s32 i;

    for (i = 0; i < CONSOLAS && sEstadoRed == RED_CONECTADA; i++)
        if (sOtroEs >= 0 ? i == sOtroEs : vecino(i))
            a(i, datos, tam);
}
void Red_Responder(const void *datos, s32 tam) { a(sDeQuien, datos, tam); }
s32 Red_Recibir(void *datos, s32 tam)
{
    Sobre *s;

    while (sEscribe - sLee < 256 && recv(sSock, &sCola[sEscribe % 256], sizeof(Sobre), MSG_DONTWAIT) > 0)
        sEscribe++;
    if (sEstadoRed != RED_CONECTADA || sLee == sEscribe || Red_Ms() - sCola[sLee % 256].hora < IDA_MS)
        return -1;
    s = &sCola[sLee++ % 256];
    sDeQuien = s->de;
    memcpy(datos, s->datos, s->tam < tam ? s->tam : tam);
    return s->tam;
}
void Red_Fijar(void) { sOtroEs = sDeQuien; }
void Red_Soltar(void) { sOtroEs = -1; }
s32 Red_Fijado(void) { return sOtroEs >= 0; }
s32 Red_DelOtro(void) { return sOtroEs >= 0 && sDeQuien == sOtroEs; }
void Red_Salir(void)
{
    sComun->grupo[sSoy][0] = 0;
    sEstadoRed = RED_CERRADA;
    sOtroEs = -1;
}
s32 Red_Cambia(void) { return sCambia; }
void Red_Servidor(char *nombre, s32 tam) { snprintf(nombre, tam, "%s", sCambia ? SERVIDORES[sComun->servidor[sSoy]].nombre : ""); }
s32 Red_Trabajando(void) { return sHasta_ != 0 && (s32)(Red_Ms() - sHasta_) < 0; }
void Red_Medir(RedServidor *s, s32 n)
{
    s32 i;

    EXIGE(!Red_Trabajando());
    for (i = 0; i < n; i++)             /* el último no contesta, y uno queda lejos */
        s[i].ping = i == n - 1 || sSinServidor ? -1 : i == sCerca ? 50 : i == 5 ? 900 : 100 + 10 * i;
    sHasta_ = Red_Ms() + 1500;
    if (sSinServidor)
        sEstadoRed = RED_ERROR;
}
void Red_Cambiar(const char *servidor)
{
    s32 i;

    EXIGE(sCambia && !Red_Trabajando());
    Red_Salir();
    for (i = 0; i < SERVIDORES_N && strcmp(servidor, SERVIDORES[i].nombre) != 0; i++)
        ;
    EXIGE(i < SERVIDORES_N && i != 5);
    sComun->servidor[sSoy] = i;
    sHasta_ = Red_Ms() + 4000;
}
void Red_Buscar(void)
{
    EXIGE(!Red_Trabajando());
    Red_Salir();
    sBuscando = 1;
}
s32 Red_Grupos(char (*g)[9], s32 cuantos)
{
    s32 i, j, n = 0;

    if (sBuscando++ < 5)
        return -1;
    strcpy(g[n++], "BT3SALA1");         /* otros grupos que no son de aquí, o de otra versión */
    strcpy(g[n++], "DQ0Z9AAA");
    for (i = 0; i < CONSOLAS && n < cuantos; i++) {
        if (i == sSoy || sComun->grupo[i][0] == 0 || sComun->servidor[i] != sComun->servidor[sSoy])
            continue;
        for (j = 0; j < n && strcmp(g[j], (char *)sComun->grupo[i]) != 0; j++)
            ;
        if (j == n)
            strcpy(g[n++], (char *)sComun->grupo[i]);
    }
    return n;
}
s32 Red_Libre(void) { return 2000; }
void Red_Cerrar(void)
{
    sComun->grupo[sSoy][0] = 0;
    sEstadoRed = RED_CERRADA;
    sOtroEs = -1;
}
const char *Red_Fallo(s32 *codigo) { *codigo = 0; return "prueba"; }

/* ---- El resto del menú ---- */

static ViewProgress sProgreso;
ViewProgress *gProgress = &sProgreso;
static SaveData sPartida;
SaveData *gSaveData = &sPartida;
u32 gRandState[RAND_N];
s32 gRandIndex;
Pad gPad[2];
FontStyle gFontStyle;
Ajustes gAjustes;
static s32 sElige = -1;                 /* el servidor que se elige a mano con R */

void Ajustes_PonerServidor(s32 clave) { gAjustes.servidor = clave; }
static BattleResult sResultado;
BattleResult *Battle_GetResult(void) { return &sResultado; }

static char sLinea[200], sAvisoDado[100], sEscribira[16];
static s32 sFilaVista, sEscribiendo;

void Gfx_BeginFrame(void) { }
void Gfx_EndFrame(s32 v) { (void)v; usleep(1600); }
void Snd_Update(void) { }
void Snd_PlaySe(s32 b, s32 n) { (void)b; (void)n; }
void Font_FlushAll(void) { }
void Font_PrintAsciiAt(s32 x, s32 y, char *t) { (void)x; (void)y; (void)t; }
s32 sceGsSyncPath(s32 m, u16 t) { (void)m; (void)t; return 0; }
void Dib_Plano(const f32 pt[4][2], const s32 color[4], u32 flags) { (void)pt; (void)color; (void)flags; }
void Dib_Recorte(s32 x, s32 y, s32 w, s32 h) { (void)x; (void)y; (void)w; (void)h; }
void Rec_Fijar(Anclaje a_) { (void)a_; }
void Rec_Quitar(void) { }
s32 Font_GetWidthAscii(char *t) { return 10 * (s32)strlen(t); }
const char *Idioma_Formato(const char *t) { return t; }
static u8 sHeap[sizeof(Linea) + 64] __attribute__((aligned(64)));
static s32 sPedidos;
void *Heap_Alloc(s32 n, u32 al, s32 fin, s32 cual) { (void)al; (void)fin; (void)cual; EXIGE(n <= (s32)sizeof sHeap && sPedidos++ == 0); return sHeap; }
void Heap_Free(void *p) { EXIGE(p == sHeap && --sPedidos == 0 && !Red_Trabajando()); }
s32 Heap_GetFreeSize(void) { return 0; }
s32 Memoria_Prestar(void) { return sPrestada = 1; }
void Memoria_Recuperar(void) { EXIGE(sEstadoRed == RED_CERRADA); sPrestada = 0; }
void StgGrid_ApplyUnlocks(s32 *n, s32 *ids) { EXIGE(*n == ESCENARIOS); ids[3] = 0x24; }       /* uno sin abrir */
void Registro(const char *f, ...) { (void)f; }
void Programa_Aviso(const char *t, s32 n) { (void)n; snprintf(sAvisoDado, sizeof sAvisoDado, "%s", t); }
void Duel_SalaFase(s32 fase, s32 placa) { (void)fase; sFilaVista = placa; }
void Duel_SalaMover(s32 placa) { sFilaVista = placa; }
void Duel_SalaCuadro(const char *t)
{
    s32 n = 0, i;

    snprintf(sLinea, sizeof sLinea, "%s", t);
    EXIGE(strlen(t) < 157);             /* lo que cabe en Versus_Texto */
    for (i = 0; t[i] != 0; i++) {
        n = t[i] == '\n' ? 0 : n + 1;
        EXIGE(n <= 41);
    }
}
static char *sDonde;
static s32 sCabe;
s32 Teclado_Abrir(const char *titulo, char *texto, s32 tam)
{
    (void)titulo;
    sDonde = texto;
    sCabe = tam;
    sEscribiendo = 5;
    return 1;
}
s32 Teclado_Paso(void)
{
    if (--sEscribiendo > 0)
        return 1;
    snprintf(sDonde, sCabe, "%s", sEscribira);
    return 2;
}

/* ---- Lo que pulsa cada una ---- */

enum { JUGAR, MAL_CODIGO, SOLO, LLENA, RAPIDA, CREAR, EXPLORAR };
static s32 sPlan, sCuadros, sVistoLlena, sTipoPrueba;

static void esperar_fase(s32 quien, s32 fase)
{
    const u32 t = Red_Ms();

    while (sComun->fase[quien] < fase) {
        EXIGE(Red_Ms() - t < 200000);
        usleep(1000);
    }
}

void Pad_Update(void)
{
    u32 p = 0;

    sCuadros++;
    memset(gPad, 0, sizeof gPad);
    if (sCuadros % 6 != 0 || sEscribiendo > 0)
        return;
    if (L != NULL && L->estado != E_SALA) {
        const s32 quiere = sPlan == RAPIDA ? Q_RAPIDA : sPlan == CREAR ? Q_CREAR : sPlan == EXPLORAR ? Q_EXPLORAR : Q_PRIVADA;

        switch (L->estado) {
        case E_SERVIDORES:
            p = L->fila > 0 && L->orden[L->fila - 1] == sElige ? PADG_CROSS : PADG_DOWN;
            break;
        case E_MENU:
            EXIGE(sElige < 0 || gAjustes.servidor == 0 || L->actual == sElige);
            if (sElige >= 0 && gAjustes.servidor == 0)
                p = PADG_R1;
            else if (sPlan == MAL_CODIGO && sVistoLlena)
                p = PADG_TRIANGLE;
            else
                p = L->fila == quiere ? PADG_CROSS : PADG_DOWN;
            break;
        case E_TIPO:
            p = L->fila != sTipoPrueba ? PADG_DOWN : sTipoPrueba == 2 && quiere != Q_EXPLORAR && L->reglas.limite != 1 ? PADG_RIGHT : PADG_CROSS;
            break;
        case E_CREAR:                   /* el escenario 4 (el 3 está sin abrir) y 45 segundos */
            if (L->mapas[L->mapa] != 4)
                p = L->fila == 0 ? PADG_RIGHT : PADG_DOWN;
            else if (TIEMPOS[L->tiempo] != 5)
                p = L->fila == 1 ? PADG_LEFT : PADG_DOWN;
            else
                p = L->fila == 2 ? PADG_CROSS : PADG_DOWN;
            break;
        case E_PRIVADA:
            if (sPlan == MAL_CODIGO && L->aviso[0] != 0) {
                sVistoLlena++;
                p = PADG_TRIANGLE;
            } else {
                p = L->fila == (sSoy != 0 || sPlan == MAL_CODIGO) ? PADG_CROSS : PADG_DOWN;
            }
            break;
        case E_LISTA:
            if (L->partidas_n > 0) {
                EXIGE(L->partidas_n == 1 && L->partidas[0].servidor == sComun->servidor[0]);
                p = PADG_CROSS;
            } else {
                p = PADG_CROSS;         /* se vuelve a buscar */
            }
            break;
        }
    } else if (L == NULL && sEstadoRed == RED_CERRADA) {
        p = sSoy == 0 || sFilaVista != 0 ? PADG_CROSS : PADG_DOWN;
    } else if (sPlan == SOLO) {
        if (strstr(sLinea, "Nobody") != NULL)
            _exit(0);
        EXIGE(Red_Ms() - sAbierta < 25000);
    } else if (sPlan == LLENA) {
        if (sDistinto == D_LLENA)
            sVistoLlena = 1;
        EXIGE(!sHayOtro && !sListo);
    } else if (sPlan != RAPIDA) {
        if (sSoy == 0 && L != NULL)
            strcpy((char *)sComun->codigo, sGrupo + 2);
        /* los dos jugadores, listos cuando el tercero ya lo ha intentado */
        if (sSoy == 0 && sHayOtro && sComun->fase[0] < 1)
            sComun->fase[0] = 1;
        if (sHayOtro && !sListo && !sDistinto && (sPlan != JUGAR || sComun->fase[2] >= 1))
            p = PADG_CROSS;
    }
    gPad[0].gamePressed = gPad[0].gameRepeat = p;
}

static void a_la_vez(s32 cuadros)
{
    u32 s = 1;
    s32 i;

    for (i = 0; i < cuadros; i++) {
        u32 par[2];

        EXIGE(Sala_Cuadro((sRol + 1) * 1000 + i, par));
        if (i > 12) {
            EXIGE(par[0] == (u32)(1000 + i - sRetardo) && par[1] == (u32)(2000 + i - sRetardo));
        }
        s = mezcla(s, par, sizeof par);
        usleep(1600);
    }
    sComun->resumen[sSoy] = s;
}

static void jugador(s32 online)
{
    char ruta[300];
    u8 s[56];
    FILE *f;
    u32 t;

    sPlan = JUGAR;
    Sala_PonerOnline(online);
    if (sSoy == 1) {
        esperar_fase(0, 0);
        while (sComun->grupo[0][0] == 0 || (online && sComun->codigo[0] == 0))
            usleep(1000);
        for (t = 0; sComun->codigo[t] != 0; t++)        /* en minúsculas, como puede salir del teclado */
            sEscribira[t] = sComun->codigo[t] >= 'A' ? sComun->codigo[t] + 32 : sComun->codigo[t];
    }
    EXIGE(Sala_Correr() == 1);
    EXIGE(strlen(sGrupo) == 8 && strcmp(sGrupo, (char *)sComun->grupo[sSoy ^ 1]) == 0);
    EXIGE(sPedidos == 0 && L == NULL && Sala_Mapa() == -1);
    EXIGE(sIdaVuelta >= 2 * IDA_MS && sIdaVuelta < 4 * IDA_MS + 60);
    Sala_Empezar();
    EXIGE(Sala_Mapa() == -1);            /* se elige después de los personajes */
    a_la_vez(300);
    Sala_Lanzar();
    EXIGE(!online || memcmp(sGrupo, "DF", 2) == 0);
    sComun->semilla[sSoy] = sFoto.semilla;

    /* lo que lee la pelea (red.rs, `iniciar`) */
    snprintf(ruta, sizeof ruta, "%sred_sesion.bin", sBase);
    f = fopen(ruta, "rb");
    EXIGE(f != NULL && fread(s, 1, sizeof s, f) == sizeof s);
    fclose(f);
    EXIGE(memcmp(s, "BT3R", 4) == 0 && s[5] == sSoy && s[11] == online && memcmp(s + 16, sGrupo, 8) == 0);
    EXIGE((s[8] | s[9] << 8) == (u16)(sFoto.semilla ^ sFoto.semilla >> 16));

    /* a la vuelta entra primero el tercero, y no se le hace caso */
    sComun->fase[sSoy] = 2;
    esperar_fase(2, 2);
    sActiva = 0;                        /* el programa vuelve a arrancar */
    memset(sGrupo, 0, sizeof sGrupo);
    sOnline = 0;
    sResultado.reason = 0x10;
    if (sSoy == 1) {                    /* el anfitrión llega antes y se queda a solas con el tercero */
        const u32 desde = Red_Ms();

        while (Red_Ms() - desde < 3000)
            usleep(1000);
    }
    Sala_Volver();
    EXIGE(sActiva && sOnline == online);
    a_la_vez(100);
    sComun->fase[sSoy] = 3;
    esperar_fase(sSoy ^ 1, 3);

    /* la pelea dice que se han separado */
    Sala_Lanzar();
    snprintf(ruta, sizeof ruta, "%sred_fin.txt", sBase);
    f = fopen(ruta, "wb");
    fputs("separadas 0\n", f);
    fclose(f);
    Sala_Volver();
    sActiva = 0;
    Sala_Acabar();
    EXIGE(strcmp(sAvisoDado, "The two fights no longer match") == 0);
    _exit(0);
}

static void tercero(s32 online)
{
    u32 t;

    sPlan = LLENA;
    Sala_PonerOnline(online);
    esperar_fase(0, 1);
    strcpy(sEscribira, (char *)sComun->codigo);
    sComun->servidor[2] = sComun->servidor[0];
    Memoria_Prestar();
    if (online)
        snprintf(sGrupo, sizeof sGrupo, "DP%s", sEscribira);
    else
        strcpy(sGrupo, "BT3SALA1");
    abrir(1, 0);
    for (t = Red_Ms(); sDistinto != D_LLENA; usleep(1600)) {
        EXIGE(Red_Ms() - t < 5000);
        EXIGE(paso_de_red() == 0 && !sHayOtro);
    }
    EXIGE(strstr(linea_dentro(), "already has two") != NULL);
    sComun->fase[2] = 1;
    for (; sComun->fase[0] < 2 || sComun->fase[1] < 2; usleep(1600))    /* insiste con los menús ya en marcha */
        EXIGE(paso_de_red() == 0 && !sHayOtro);
    sComun->fase[2] = 2;
    if (online) {                       /* el grupo de la pelea sale de su semilla: quien lo adivinara tampoco entraría */
        Red_Cerrar();
        memcpy(sGrupo, "DF", 2);
        Sala_Letras(sGrupo + 2, sComun->semilla[0], 6);
        abrir(1, 0);
    }
    for (; sComun->fase[0] < 3 || sComun->fase[1] < 3; usleep(1600))    /* y a la vuelta de la pelea */
        EXIGE(paso_de_red() == 0 && !sHayOtro);
    _exit(0);
}

static void atascada(int s)
{
    (void)s;
    fprintf(stderr, "consola %d atascada: fases %d %d %d, estado %d, otro %d, distinto %d, listo %d %d, tengo %x %x de %x, activa %d, cuadro %u, hasta %u %u\n", sSoy,
            sComun->fase[0], sComun->fase[1], sComun->fase[2], L != NULL ? 100 + L->estado : sEstadoRed, sHayOtro, sDistinto, sListo, sOtroListo, sTengo, sTieneOtro, TODOS, sActiva,
            sCuadro, sHasta[0], sHasta[1]);
    _exit(1);
}

static s32 correr(const char *nombre, void (*que[CONSOLAS])(s32), s32 online)
{
    pid_t p[CONSOLAS];
    s32 i, socks[CONSOLAS], mal = 0;

    memset(sComun, 0, sizeof *sComun);
    for (i = 0; i < CONSOLAS; i++) {
        socklen_t n = sizeof sDir[0];

        socks[i] = socket(AF_INET, SOCK_DGRAM, 0);
        memset(&sDir[i], 0, sizeof sDir[i]);
        sDir[i].sin_family = AF_INET;
        sDir[i].sin_addr.s_addr = htonl(INADDR_LOOPBACK);
        bind(socks[i], (struct sockaddr *)&sDir[i], n);
        getsockname(socks[i], (struct sockaddr *)&sDir[i], &n);
    }
    for (i = 0; i < CONSOLAS; i++) {
        p[i] = 0;
        if (que[i] != NULL && (p[i] = fork()) == 0) {
            char base[100];

            signal(SIGALRM, atascada);
            alarm(40);
            sSoy = i;
            sSock = socks[i];
            snprintf(base, sizeof base, "/tmp/prueba_sala_%d_%d/", (int)getppid(), (int)i);
            mkdir(base, 0700);
            Sala_Iniciar(base);
            snprintf(gAjustes.nombre, NOMBRE_TAM, "PSP%d", (int)i);
            que[i](online);
            _exit(1);
        }
    }
    for (i = 0; i < CONSOLAS; i++) {
        int r = 0;

        if (p[i] != 0) {
            waitpid(p[i], &r, 0);
            if (r != 0)
                mal = 1;
        }
        close(socks[i]);
    }
    if (que[1] != NULL && !mal && (sComun->resumen[0] != sComun->resumen[1] || sComun->semilla[0] != sComun->semilla[1]))
        mal = 1;
    printf("%s: %s (paquetes %d, %d, %d)\n", nombre, mal ? "FALLA" : "bien", (int)sComun->enviados[0], (int)sComun->enviados[1],
           (int)sComun->enviados[2]);
    return mal;
}

static void mal_codigo(s32 online)
{
    sPlan = MAL_CODIGO;
    Sala_PonerOnline(online);
    strcpy(sEscribira, "ab1");
    EXIGE(Sala_Correr() == 0 && sVistoLlena == 1 && sPedidos == 0);
    /* uno bien escrito, de una sala que no hay: se mira en todos los que están cerca */
    sVistoLlena = 0;
    strcpy(sEscribira, "buvwxy");
    EXIGE(Sala_Correr() == 0 && sVistoLlena == 1 && sPedidos == 0);
    _exit(0);
}

static void solo(s32 online)
{
    sPlan = SOLO;
    Sala_PonerOnline(online);
    Sala_Correr();
}

static void sin_servidor(s32 online)
{
    sSinServidor = 1;
    sPlan = SOLO;
    Sala_PonerOnline(online);
    EXIGE(Sala_Correr() == 0 && strstr(sAvisoDado, "WiFi") != NULL && sPedidos == 0);
    _exit(0);
}

/* ---- Las partidas públicas ---- */

static void publica(s32 plan, s32 tipo, s32 mapa, s32 tiempo)
{
    sPlan = plan;
    sTipoPrueba = tipo;
    gSaveData->rule[0] = 3;
    Sala_PonerOnline(1);
    EXIGE(Sala_Correr() == 1);
    Sala_Empezar();
    EXIGE(Sala_Mapa() == mapa && TIPO == tipo && gSaveData->rule[0] == tiempo && VERSUS == 1);
    if (tipo == 2 && plan != RAPIDA) {
        EXIGE(LIMITE == 1);
    }
    a_la_vez(100);
    sComun->semilla[sSoy] = sFoto.semilla;
    Sala_Acabar();
    EXIGE(!sPrestada && gSaveData->rule[0] == 3 && Sala_Mapa() == -1);     /* su partida, como estaba */
    _exit(0);
}

/* Los dos a la vez y con otro servidor cerca: cada uno crea la suya, y al volver a mirar se encuentran. */
static void rapida(s32 tipo)
{
    sCerca = sSoy * 2;
    publica(RAPIDA, tipo, SALA_AL_AZAR, TIEMPO_RAPIDA);
}

/* Los dos en el mismo y a la vez */
static void rapida_junta(s32 tipo) { publica(RAPIDA, tipo, SALA_AL_AZAR, TIEMPO_RAPIDA); }

/* En PPSSPP no se cambia de servidor */
static void rapida_fija(s32 tipo)
{
    sCambia = 0;
    publica(RAPIDA, tipo, SALA_AL_AZAR, TIEMPO_RAPIDA);
}

static void creador(s32 tipo) { sCerca = 4; publica(CREAR, tipo, 4, 5); }
static void explorador(s32 tipo) { publica(EXPLORAR, tipo, 4, 5); }

/* Cada uno cerca de uno distinto, y los dos eligen a mano un tercero, de los de abajo de la lista: se encuentran allí. */
static void creador_a_mano(s32 tipo) { sElige = 8; creador(tipo); }
static void explorador_a_mano(s32 tipo) { sElige = 8; explorador(tipo); }

int main(void)
{
    void (*tres[CONSOLAS])(s32) = { jugador, jugador, tercero };
    void (*uno[CONSOLAS])(s32) = { mal_codigo, NULL, NULL };
    s32 mal = 0, i, j;
    void (*dos[CONSOLAS])(s32) = { rapida_junta, rapida_junta, NULL };
    char c[2][LARGO_CODIGO + 1];

    setbuf(stdout, NULL);
    sComun = mmap(NULL, sizeof *sComun, PROT_READ | PROT_WRITE, MAP_SHARED | MAP_ANONYMOUS, -1, 0);
    for (i = 0; i < 1000; i++) {
        for (j = 0; j < 2; j++) {
            usleep(j ? 100 : 0);
            Sala_Letras(c[j], Red_Azar(), LARGO_CODIGO);
            if (!Sala_CodigoVale(c[j]))
                mal = 1;
        }
        if (strcmp(c[0], c[1]) == 0)
            mal = 1;
    }
    for (i = 0; i < SERVIDORES_N; i++)      /* la letra de cada servidor vale en un código y no se repite */
        for (j = 0; j < SERVIDORES_N; j++)
            if (strchr(LETRAS, SERVIDORES[i].clave) == NULL || SERVIDORES[i].clave == SIN_SERVIDOR || (i != j && SERVIDORES[i].clave == SERVIDORES[j].clave))
                mal = 1;
    printf("codigos: %s (%s)\n", mal ? "FALLA" : "bien", c[0]);
    mal |= correr("codigo mal escrito", uno, 1);
    uno[0] = solo;
    mal |= correr("nadie en la sala", uno, 1);
    uno[0] = sin_servidor;
    mal |= correr("sin servidor", uno, 1);
    mal |= correr("en linea, con un tercero", tres, 1);
    mal |= correr("cerca, con un tercero", tres, 0);
    mal |= correr("rapida, los dos a la vez", dos, 0);
    dos[0] = dos[1] = rapida_fija;
    mal |= correr("rapida, sin poder cambiar de servidor", dos, 1);
    dos[0] = dos[1] = rapida;
    mal |= correr("rapida, cada uno cerca de un servidor", dos, 2);
    dos[0] = creador;
    dos[1] = explorador;
    mal |= correr("crear y explorar, en otro servidor", dos, 2);
    dos[0] = creador_a_mano;
    dos[1] = explorador_a_mano;
    mal |= correr("crear y explorar, en un servidor elegido a mano", dos, 2);
    return mal;
}
