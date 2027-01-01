/* Las pantallas de Online de «1P VS 2P», dentro de Versus Menu: el servidor más cercano, y Quick Match, Create Match, Find Match y Private
 * Room. Llevan hasta la sala (sala.c).
 *
 * No hay servidor propio: una partida pública es un grupo ad hoc con las reglas en el nombre, y los grupos de este juego los da cualquier
 * servidor a quien los pide. Los servidores no se hablan entre ellos, así que se mira primero en el más cercano y, si no hay nada, en los
 * siguientes. En PPSSPP el servidor lo pone el jugador, y solo se mira en ese. Con R se elige uno a mano (gAjustes.servidor): entonces todo es
 * en ese, menos entrar con un código, que va al suyo.
 *
 * Todo lo de aquí está en un bloque del heap del juego, que se devuelve al salir: la memoria de fuera es para el wifi. Escrito por Claude. */
#include <stdio.h>
#include <string.h>

#include "ajustes.h"
#include "idioma.h"
#include "programa.h"
#include "recoloca.h"
#include "red_adhoc.h"
#include "sala.h"
#include "sala_interna.h"
#include "teclado.h"
#include "versus.h"
#include "battle/view_a.h"
#include "sys/heap.h"
#include "sys/pad.h"
#include "sys/save.h"

extern ViewProgress *gProgress;

void Gfx_BeginFrame(void);
void Gfx_EndFrame(s32 vsyncs);
void Pad_Update(void);
void Snd_Update(void);
void Snd_PlaySe(s32 banco, s32 n);
void Font_FlushAll(void);
void StgGrid_ApplyUnlocks(s32 *count, s32 *ids);
s32 Heap_GetFreeSize(void);

/* Con repetidor y para cualquier juego, de la lista pública de PPSSPP (metadata.ppsspp.org/adhoc-servers.json) y de la de aemu; los que
 * contestaban el 30-12-2026. La letra va en los códigos: no se cambia ni se vuelve a usar. */
static const RedServidor SERVIDORES[] = {
    { 'B', "brazil-01.sprawl-relay.link", "Brazil", -1 },
    { 'R', "jpa36a7.glddns.com", "Brazil 2", -1 },
    { 'M', "psi-hate.com", "USA", -1 },
    { 'A', "psp.mgn.pub", "Alaska", -1 },
    { 'U', "relay-usa.arenaanywhere.site", "USA 2", -1 },
    { 'F', "socom.cc", "France", -1 },
    { 'G', "adhoc.gamesnexus.ovh", "Italy", -1 },
    { 'J', "cat.wjg.jp", "Japan", -1 },
    { 'N', "psp.andexplaystream.online", "Indonesia", -1 },
    { 'D', "jeddah-relay.ddns.net", "Saudi Arabia", -1 },
    { 'K', "132.226.189.224", "India", -1 },
    { 'C', "cvn-play.top", "China", -1 },
};
#define SERVIDORES_N ((s32)(sizeof SERVIDORES / sizeof SERVIDORES[0]))
#define SIN_SERVIDOR 'X'                /* en el código, cuando no se sabe (PPSSPP) */

#define ESCENARIOS 35
/* En el orden de los números del juego; están traducidos con los textos del menú */
static const char *const MAPAS[ESCENARIOS + 1] = {
    "Wasteland - Noon", "Rocky Area - Noon", "Planet Namek", "Dying Namek", "World Tournament Stage - Noon", "Kami's Lookout", "Cell Games Arena - Evening",
    "Supreme Kai's World", "Hyperbolic Time Chamber", "City Ruins - Noon", "Mountain Road", "Islands", "Kame House", "Planet - Night", "Glacier", "Ruined Earth",
    "Outer Space", "Penguin Village", "Hell", "Desert - Noon", "King's Castle", "Muscle Tower", "Mount Paozu", "Wasteland - Evening", "Wasteland - Night",
    "Rocky Area - Evening", "Rocky Area - Night", "World Tournament Stage - Evening", "Cell Game - Noon", "City Ruins - Evening", "City Ruins - Night",
    "Desert - Evening", "Desert - Night", "Mountain Road - Evening", "Planet - Evening", "Random",
};
/* La regla del tiempo de la partida (gSaveData->rule[0]); 4, sin límite */
static const s32 SEGUNDOS[] = { 60, 90, 180, 240, 0, 45 };
static const u8 TIEMPOS[] = { 5, 0, 1, 2, 3, 4 };       /* de menos a más */
#define TIEMPO_RAPIDA 2                                 /* 180 s */

/* El nombre de una partida pública, de ocho caracteres: "D", Q (rápida) o C (creada), el tipo con los puntos (0 a 4), el escenario, el tiempo, y
 * tres al azar. */
static const char CIFRAS[] = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";

#define PARTIDAS 32
#define DESCARTES 16
#define VISTAS 4
#define LEJOS_MS 400                    /* con más ping no se va a mirar a otro servidor: la pelea no se podría jugar */
#define JUNTARSE_MS 6000
#define EMPEZAR_MS 25000
/* Quien espera en una rápida vuelve a mirar por si otro espera también: pronto la primera vez, que es cuando dos han buscado a la vez */
#define REMIRAR_MS (L->vueltas == 0 ? 4000 : 10000)
#define CERCANOS 5                      /* en cuántos servidores se mira */

enum { E_SERVIDOR, E_MENU, E_TIPO, E_CREAR, E_PRIVADA, E_BUSCA, E_LISTA, E_SALA, E_SERVIDORES };
enum { Q_RAPIDA, Q_CREAR, Q_EXPLORAR, Q_PRIVADA };
enum { B_IR, B_YENDO, B_PREGUNTA, B_VUELVE };

typedef struct {
    char grupo[9];
    s8 servidor;
} Partida;

typedef struct {
    RedServidor servidores[SERVIDORES_N];
    s32 orden[SERVIDORES_N], cuantos;   /* los que contestan, por ping */
    s32 actual;                         /* en cuál se está, o -1 */
    s32 cambia, estado, fila, que, busca, turno, espera, escribe, fallo;
    s32 cambiando;                      /* el que se espera es el elegido a mano */
    s32 solo_aqui;                      /* la búsqueda se queda en el primer servidor */
    s32 mapas[ESCENARIOS + 1], mapas_n, mapa, tiempo;
    SalaReglas reglas;
    s32 rol, vueltas;                   /* en la sala; y cuántas veces se ha vuelto a mirar */
    char mia[9];                        /* la rápida de esta consola: siempre la misma, que la puedan encontrar al volver */
    u32 desde, remira;
    Partida partidas[PARTIDAS];
    s32 partidas_n, tope;
    char descartes[DESCARTES][9];
    s32 descartes_n;
    char grupos[PARTIDAS][9];
    char codigo[LARGO_CODIGO + 1], grupo[12];
    char aviso[160];
} Linea;

static Linea *L;

/* ---- Los nombres de los grupos ---- */

static s32 cifra(char c)
{
    const char *p = c != 0 ? strchr(CIFRAS, c) : NULL;

    return p != NULL ? (s32)(p - CIFRAS) : -1;
}

static void poner_nombre(char *g, char clase, const SalaReglas *r)
{
    g[0] = 'D';
    g[1] = clase;
    g[2] = CIFRAS[r->clase == 2 ? 2 + r->limite : r->clase];
    g[3] = CIFRAS[r->mapa];
    g[4] = CIFRAS[r->tiempo];
    Sala_Letras(g + 5, Red_Azar(), 3);
}

/* 0 si no es una partida pública de este juego. */
static s32 leer_nombre(const char *g, char *clase, SalaReglas *r)
{
    const s32 tipo = cifra(g[2]);

    if (strlen(g) != 8 || g[0] != 'D' || (g[1] != 'Q' && g[1] != 'C') || tipo < 0 || tipo > 4)
        return 0;
    *clase = g[1];
    r->clase = tipo > 2 ? 2 : tipo;
    r->limite = tipo > 2 ? tipo - 2 : 0;
    r->mapa = cifra(g[3]);
    r->tiempo = cifra(g[4]);
    return r->mapa >= 0 && r->mapa <= SALA_AL_AZAR && r->tiempo >= 0 && r->tiempo <= 5;
}

/* Dos veces: una puede ser que su dueño estuviera mirando en ese momento. */
static s32 descartada(const char *g)
{
    s32 i, n = 0;

    for (i = 0; i < DESCARTES && i < L->descartes_n; i++)
        n += strcmp(L->descartes[i], g) == 0;
    return n >= 2;
}

static void descartar(const char *g)
{
    strcpy(L->descartes[L->descartes_n++ % DESCARTES], g);
}

/* ---- Los servidores ---- */

static void ordenar(void)
{
    s32 i, j, k;

    L->cuantos = 0;
    for (i = 0; i < SERVIDORES_N; i++) {
        if (L->servidores[i].ping < 0)
            continue;
        Registro("online: %s, %d ms", L->servidores[i].nombre, (int)L->servidores[i].ping);
        for (j = 0; j < L->cuantos && L->servidores[L->orden[j]].ping <= L->servidores[i].ping; j++)
            ;
        for (k = L->cuantos++; k > j; k--)
            L->orden[k] = L->orden[k - 1];
        L->orden[j] = i;
    }
}

static void averiguar_actual(void)
{
    char nombre[64];
    s32 i;

    L->actual = -1;
    Red_Servidor(nombre, sizeof nombre);
    for (i = 0; i < SERVIDORES_N; i++)
        if (strcmp(nombre, L->servidores[i].nombre) == 0)
            L->actual = i;
}

/* El elegido a mano, o -1: ninguno, o no contesta. */
static s32 a_mano(void)
{
    s32 i;

    for (i = 0; i < SERVIDORES_N && gAjustes.servidor != 0; i++)
        if (L->servidores[i].clave == gAjustes.servidor)
            return L->cambia && L->servidores[i].ping >= 0 ? i : -1;
    return -1;
}

/* A qué servidor va el turno `k` de la búsqueda, o -1 si ya no hay más. Sin poder cambiar, solo el que hay. */
static s32 servidor_de(s32 k)
{
    if (!L->cambia || L->cuantos == 0)
        return k == 0 ? L->actual : -1;
    if (L->que != Q_PRIVADA && a_mano() >= 0)       /* entrar con un código sí mira en los demás */
        return k == 0 ? a_mano() : -1;
    if (k >= L->cuantos || k >= CERCANOS || (k > 0 && L->servidores[L->orden[k]].ping > LEJOS_MS))
        return -1;
    return L->orden[k];
}

/* 1 si hay que esperar a que cambie. */
static s32 ir_a(s32 servidor)
{
    if (!L->cambia || servidor < 0 || servidor == L->actual)
        return 0;
    Red_Cambiar(L->servidores[servidor].nombre);
    L->actual = servidor;
    return 1;
}

/* ---- Cambiar de pantalla ---- */

static void a_pantalla(s32 estado, s32 fila)
{
    L->estado = estado;
    L->fila = fila;
    L->tope = 0;
}

static void a_menu(void)
{
    a_pantalla(E_MENU, L->que);
}

/* La lista de servidores, con el puesto ya marcado. En PPSSPP no se puede. */
static void a_servidores(void)
{
    s32 i, cual = 0;

    if (!L->cambia || L->cuantos == 0) {
        snprintf(L->aviso, sizeof L->aviso, L->cambia ? "No answer from the server."
            : "On PPSSPP the server is changed in\nits settings, in Networking.");
        return;
    }
    ordenar();                          /* un código deja el suyo delante */
    for (i = 0; i < L->cuantos; i++)
        if (L->orden[i] == a_mano())
            cual = i + 1;
    a_pantalla(E_SERVIDORES, cual);
    L->tope = cual >= VISTAS ? cual - VISTAS + 1 : 0;
}

static void a_buscar(void)
{
    L->estado = E_BUSCA;
    L->busca = B_IR;
    L->turno = 0;
    L->solo_aqui = 0;
    L->partidas_n = 0;
}

static void a_sala(s32 rol, const char *grupo)
{
    L->estado = E_SALA;
    L->rol = rol;
    L->desde = Red_Ms();
    L->remira = REMIRAR_MS + Red_Azar() % REMIRAR_MS;    /* dos que se esperan el uno al otro no vuelven a mirar a la vez */
    snprintf(L->grupo, sizeof L->grupo, "%s", grupo);
    Sala_Entrar(rol, L->grupo, &L->reglas);
}

static void crear_rapida(void)
{
    L->reglas.mapa = SALA_AL_AZAR;
    L->reglas.tiempo = TIEMPO_RAPIDA;
    if (L->mia[0] == 0)
        poner_nombre(L->mia, 'Q', &L->reglas);
    a_sala(0, L->mia);
}

static void crear_privada(void)
{
    char g[9] = "DP";

    L->reglas.mapa = SALA_SIN_MAPA;
    L->reglas.tiempo = -1;
    g[2] = L->actual >= 0 ? L->servidores[L->actual].clave : SIN_SERVIDOR;
    Sala_Letras(g + 3, Red_Azar(), LARGO_CODIGO - 1);
    a_sala(0, g);
}

/* Los escenarios que tiene esta partida; con un solo jugador por equipo o con varios, como en la elección del juego. */
static void preparar_mapas(void)
{
    const s32 modo = gProgress->mode;
    s32 ids[ESCENARIOS], n = ESCENARIOS, i;

    for (i = 0; i < ESCENARIOS; i++)
        ids[i] = i;
    gProgress->mode = L->reglas.clase ? 40 : 39;
    StgGrid_ApplyUnlocks(&n, ids);
    gProgress->mode = modo;
    L->mapas[0] = SALA_AL_AZAR;
    L->mapas_n = 1;
    for (i = 0; i < n; i++)
        if (ids[i] >= 0 && ids[i] < ESCENARIOS)
            L->mapas[L->mapas_n++] = ids[i];
    L->mapa = 0;
    L->tiempo = 3;
}

/* ---- La búsqueda por los servidores ---- */

static void ordenar_codigo(void)
{
    s32 i, k;

    /* el del código, el primero */
    for (k = 0; k < L->cuantos; k++)
        if (L->servidores[L->orden[k]].clave == L->codigo[0]) {
            const s32 el = L->orden[k];

            for (i = k; i > 0; i--)
                L->orden[i] = L->orden[i - 1];
            L->orden[0] = el;
            return;
        }
}

/* Lo que ha dado un servidor. 1 si la búsqueda se acaba aquí. */
static s32 mirar_grupos(s32 n)
{
    char clase, privada[12];
    SalaReglas r;
    s32 i;

    snprintf(privada, sizeof privada, "DP%s", L->codigo);
    for (i = 0; i < n; i++) {
        const char *g = L->grupos[i];

        if (L->que == Q_PRIVADA) {
            if (strcmp(g, privada) == 0) {
                a_sala(1, privada);
                return 1;
            }
        } else if (leer_nombre(g, &clase, &r) && r.clase == L->reglas.clase && !descartada(g)) {
            /* de dos que esperan, entra siempre el mismo en la del otro: si no, los dos se irían a la vez */
            if (L->que == Q_RAPIDA && clase == 'Q' && (L->mia[0] == 0 || strcmp(g, L->mia) < 0)) {
                L->reglas = r;
                a_sala(1, g);
                return 1;
            }
            if (L->que == Q_EXPLORAR && L->partidas_n < PARTIDAS) {
                strcpy(L->partidas[L->partidas_n].grupo, g);
                L->partidas[L->partidas_n++].servidor = L->actual;
            }
        }
    }
    if (L->que == Q_EXPLORAR && L->partidas_n > 0) {
        a_pantalla(E_LISTA, 0);
        return 1;
    }
    return 0;
}

static void buscar_paso(void)
{
    s32 n;

    if (Red_Trabajando())
        return;
    if (L->espera) {                    /* se ha pulsado triángulo mientras cambiaba */
        L->espera = 0;
        Red_Salir();
        a_menu();
        return;
    }
    switch (L->busca) {
    case B_IR:
        L->busca = B_YENDO;
        ir_a(servidor_de(L->turno));
        break;
    case B_YENDO:
        L->busca = B_PREGUNTA;
        Red_Buscar();
        break;
    case B_PREGUNTA:
        n = Red_Grupos(L->grupos, PARTIDAS);
        if (n == -1)
            return;
        L->fallo = n == -2 && L->turno == 0;
        if (n > 0 && mirar_grupos(n))
            return;
        if (!L->solo_aqui && servidor_de(L->turno + 1) >= 0) {
            L->turno++;
            L->busca = B_IR;
        } else if (L->que == Q_PRIVADA) {
            snprintf(L->aviso, sizeof L->aviso, "There is no room with that code on\nany nearby server.");
            a_pantalla(E_PRIVADA, 1);
        } else if (L->que == Q_EXPLORAR) {
            a_pantalla(E_LISTA, 0);
        } else {
            L->busca = B_VUELVE;        /* a esperar en el más cercano */
            ir_a(servidor_de(0));
        }
        break;
    case B_VUELVE:
        crear_rapida();
        break;
    }
}

/* ---- El dibujo ---- */

#define X0 24
#define X1 366
#define Y0 146
#define ALTO 34
#define PIE (Y0 + 4 * ALTO)              /* bajo las cuatro filas; encima de ellas está la barra de 1P VS 2P */

static void fila(s32 n, const char *nombre, const char *valor, s32 marcada)
{
    const s32 y = Y0 + n * ALTO;
    const u32 color = marcada ? SALA_AMARILLO : SALA_BLANCO;

    Sala_Caja(X0 - 2, y - 2, X1 + 2, y + 30, 8, 32, 40, 0x70);
    if (marcada)
        Sala_Caja(X0, y, X1, y + 28, 24, 120, 128, 0x80);
    else
        Sala_Caja(X0, y, X1, y + 28, 4, 56, 64, 0x70);
    Sala_Escribir(X0 + 12, y + 4, 1.0f, 0, color, nombre, valor != NULL ? 210 : X1 - X0 - 24);
    if (valor != NULL)
        Sala_Escribir(X1 - 12, y + 4, 1.0f, 2, color, valor, valor[0] == '<' ? 220 : 100);
}

static const char *tiempo_de(s32 regla, char *t, s32 tam)
{
    if (SEGUNDOS[regla] == 0)
        return "No limit";
    snprintf(t, tam, "%d s", (int)SEGUNDOS[regla]);
    return t;
}

static void elegible(char *t, s32 tam, const char *que, s32 marcada)
{
    snprintf(t, tam, marcada ? "< %s >" : "%s", Idioma_Formato(que));
}

static void dibujar(void)
{
    static const char *const MENU[] = { "Quick Match", "Create Match", "Find a Match", "Private Room" };
    static const char *const TIPOS[] = { "Single Battle", "Team Battle", "DP Battle" };
    char t[64], u[24];
    s32 i;

    Rec_Fijar(ANC_IZQUIERDA);
    switch (L->estado) {
    case E_MENU:
        for (i = 0; i < 4; i++)
            fila(i, MENU[i], NULL, i == L->fila);
        break;
    case E_TIPO:
        for (i = 0; i < 3; i++) {
            if (i == 2 && L->que != Q_EXPLORAR)
                snprintf(t, sizeof t, i == L->fila ? "< %d >" : "%d", 10 + 5 * (int)L->reglas.limite);
            fila(i, TIPOS[i], i == 2 && L->que != Q_EXPLORAR ? t : NULL, i == L->fila);
        }
        break;
    case E_CREAR:
        elegible(t, sizeof t, MAPAS[L->mapas[L->mapa]], L->fila == 0);
        fila(0, "Map", t, L->fila == 0);
        elegible(t, sizeof t, tiempo_de(TIEMPOS[L->tiempo], u, sizeof u), L->fila == 1);
        fila(1, "Time", t, L->fila == 1);
        fila(2, "Create", NULL, L->fila == 2);
        break;
    case E_PRIVADA:
        fila(0, "Create a room", NULL, L->fila == 0);
        fila(1, "Join with a code", NULL, L->fila == 1);
        break;
    case E_SERVIDORES:
        for (i = L->tope; i < L->tope + VISTAS && i <= L->cuantos; i++) {
            const RedServidor *s = &L->servidores[L->orden[i > 0 ? i - 1 : 0]];

            snprintf(t, sizeof t, "%d ms", (int)s->ping);
            fila(i - L->tope, i > 0 ? s->lugar : "Automatic", i > 0 ? t : NULL, i == L->fila);
        }
        break;
    case E_LISTA:
        for (i = L->tope; i < L->tope + VISTAS && i <= L->partidas_n; i++) {
            char clase;
            SalaReglas r;

            if (i == L->partidas_n) {
                fila(i - L->tope, "Search again", NULL, i == L->fila);
            } else if (leer_nombre(L->partidas[i].grupo, &clase, &r)) {
                if (r.clase == 2)       /* el tiempo y los puntos */
                    snprintf(t, sizeof t, "%s  %d", Idioma_Formato(tiempo_de(r.tiempo, u, sizeof u)), 10 + 5 * (int)r.limite);
                else
                    snprintf(t, sizeof t, "%s", Idioma_Formato(tiempo_de(r.tiempo, u, sizeof u)));
                fila(i - L->tope, MAPAS[r.mapa], t, i == L->fila);
            }
        }
        break;
    }
    if (L->estado != E_SERVIDOR && L->actual >= 0 && L->servidores[L->actual].ping >= 0) {
        snprintf(t, sizeof t, "%s  %d ms", Idioma_Formato(L->servidores[L->actual].lugar), (int)L->servidores[L->actual].ping);
        Sala_Escribir(X1, PIE, 0.8f, 2, SALA_GRIS, t, 160);
    }
    if (L->estado == E_MENU || L->estado == E_LISTA)
        Sala_Escribir(X0, PIE, 0.8f, 0, SALA_AMARILLO, "Change server (R)", 175);
    Font_FlushAll();
    Rec_Quitar();
}

/* Lo que dice la ventana: hasta tres líneas de 41 letras */
static const char *linea(void)
{
    if (L->aviso[0] != 0)
        return L->aviso;
    switch (L->estado) {
    case E_SERVIDOR:
        return L->cambiando ? "Changing server..." : "Looking for the nearest server...";
    case E_SERVIDORES:
        return L->fila == 0 ? "Automatic: the nearest server, and if\nthere is nobody, the next ones."
            : "Play only on this server. The other\nplayer has to choose it too.";
    case E_MENU:
        return L->fila == Q_RAPIDA ? "Fight now against anyone who is\nwaiting: random map, 180 seconds."
            : L->fila == Q_CREAR ? "Choose the map and the time, and wait\nfor someone to join."
            : L->fila == Q_EXPLORAR ? "See the matches that other players\nhave created." : "Play with a friend: the room has a\ncode and nobody else sees it.";
    case E_TIPO:
        return L->que != Q_EXPLORAR && L->fila == 2 ? "Choose the kind of fight.\nLeft and Right: points" : "Choose the kind of fight.";
    case E_CREAR:
        return L->fila == 2 ? "Create the match and wait for a rival." : "Left and Right: change";
    case E_PRIVADA:
        return L->fila == 0 ? "Create a room. Tell its code to the\nother player." : "Join a room: write the code that the\nother player gives you.";
    case E_BUSCA:
        if (L->espera)
            return "Leaving...";
        return L->busca == B_VUELVE || L->turno == 0 ? "Looking for matches...\nTriangle: back" : "Nothing here. Looking on other\nservers... Triangle: back";
    case E_LISTA:
        if (L->partidas_n == 0)
            return L->fallo ? "No answer from the server." : L->cambia ? "There are no matches now. You can\ncreate one."
                : "There are no matches on this server.\nPPSSPP only looks on the one in its\nsettings.";
        return L->fila < L->partidas_n ? "Cross: join this match" : "Cross: search again";
    }
    return "";
}

/* ---- Los botones ---- */

static s32 mover(s32 cuantas)
{
    if (!(gPad[0].gameRepeat & (PADG_UP | PADG_DOWN)))
        return 0;
    L->fila = (L->fila + (gPad[0].gameRepeat & PADG_DOWN ? 1 : cuantas - 1)) % cuantas;
    L->aviso[0] = 0;
    Snd_PlaySe(1, 0);
    return 1;
}

/* La fila marcada, siempre a la vista en una lista más larga que la pantalla. */
static void rodar(void)
{
    L->tope = L->fila < L->tope ? L->fila : L->fila >= L->tope + VISTAS ? L->fila - VISTAS + 1 : L->tope;
}

static void girar(s32 *valor, s32 cuantos)
{
    if (gPad[0].gameRepeat & (PADG_LEFT | PADG_RIGHT)) {
        *valor = (*valor + (gPad[0].gameRepeat & PADG_RIGHT ? 1 : cuantos - 1)) % cuantos;
        Snd_PlaySe(1, 0);
    }
}

static s32 pulsada(u32 cual)
{
    if (!(gPad[0].gamePressed & cual))
        return 0;
    L->aviso[0] = 0;
    Snd_PlaySe(1, cual == PADG_CROSS ? 1 : 2);
    return 1;
}

static void con_tipo(void)
{
    L->reglas.clase = L->fila;
    if (L->fila != 2)
        L->reglas.limite = 0;
    L->descartes_n = L->vueltas = 0;
    L->mia[0] = 0;
    if (L->que == Q_CREAR) {
        preparar_mapas();
        a_pantalla(E_CREAR, 2);
    } else if (L->que == Q_PRIVADA) {
        crear_privada();
    } else {
        a_buscar();
    }
}

/* Dentro de la sala: 1 cuando se empieza. */
static s32 en_sala(void)
{
    const s32 rapida = L->que == Q_RAPIDA, r = Sala_Dentro(rapida);
    const u32 lleva = Red_Ms() - L->desde;

    if (r == 1)
        return 1;
    if (r == 2) {
        a_menu();
        return 0;
    }
    if (!rapida)
        return 0;
    if (L->rol == 1 && (Sala_NoVale() || (!Sala_HayOtro() && lleva > JUNTARSE_MS) || lleva > EMPEZAR_MS)) {
        /* llena, vacía o de otra versión: a por la siguiente */
        if (Sala_NoVale())
            descartar(L->grupo);
        descartar(L->grupo);
        Sala_Dejar();
        a_buscar();
    } else if (L->rol == 0 && !Sala_HayOtro() && lleva > L->remira) {
        /* puede que otro espere también, aquí o en otro servidor. Al azar: si los dos fueran siempre a mirar a la vez no se verían */
        Sala_Dejar();
        a_buscar();
        L->solo_aqui = ++L->vueltas < 3 || (Red_Azar() >> 4 & 1);
    }
    return 0;
}

static void escribir_codigo(void)
{
    const s32 r = Teclado_Paso();

    if (r == 1)
        return;
    L->escribe = 0;                     /* el botón que ha cerrado el teclado no es para el menú */
    if (r != 2)
        return;
    if (!Sala_CodigoVale(L->codigo)) {
        L->codigo[0] = 0;
        snprintf(L->aviso, sizeof L->aviso, "That is not a room code: it has 6\nletters or numbers, without 0, 1, I or O.");
        return;
    }
    ordenar();
    ordenar_codigo();
    L->reglas.clase = L->reglas.limite = 0;
    L->reglas.mapa = SALA_SIN_MAPA;
    L->reglas.tiempo = -1;
    a_buscar();
}

/* 1, empieza; 0, se vuelve; -1, sigue. */
static s32 paso(void)
{
    switch (L->estado) {
    case E_SERVIDOR:
        if (Red_Trabajando())
            break;
        if (L->espera == 1) {
            L->espera = 0;
            ordenar();
            averiguar_actual();
            if (Red_Estado() == RED_ERROR) {
                s32 codigo;
                const char *que = Red_Fallo(&codigo);

                Registro("online: %s 0x%08X", que, (unsigned)codigo);
                Programa_Aviso(L->cambia ? "No connection. Check the WiFi" : "No answer from the server", 300);
                return 0;
            }
            if (ir_a(servidor_de(0)))
                break;
        }
        if (L->cambiando && Red_Estado() == RED_ERROR)
            snprintf(L->aviso, sizeof L->aviso, "No answer from the server.");
        L->cambiando = 0;
        Registro("online: fuera del heap quedan %d KB", (int)Red_Libre());
        a_menu();
        break;
    case E_MENU:
        if (a_mano() >= 0 && ir_a(a_mano())) {      /* un código había llevado a otro */
            L->cambiando = 1;
            a_pantalla(E_SERVIDOR, 0);
            break;
        }
        if (pulsada(PADG_TRIANGLE))
            return 0;
        if (pulsada(PADG_R1)) {
            a_servidores();
            break;
        }
        if (pulsada(PADG_CROSS)) {
            L->que = L->fila;
            if (L->cambia && L->que != Q_PRIVADA)
                ordenar();              /* un código deja el suyo delante */
            a_pantalla(L->que == Q_PRIVADA ? E_PRIVADA : E_TIPO, 0);
            break;
        }
        mover(4);
        break;
    case E_TIPO:
        if (pulsada(PADG_TRIANGLE)) {
            if (L->que == Q_PRIVADA)
                a_pantalla(E_PRIVADA, 0);
            else
                a_menu();
        } else if (pulsada(PADG_CROSS)) {
            con_tipo();
        } else if (!mover(3) && L->fila == 2 && L->que != Q_EXPLORAR) {
            girar(&L->reglas.limite, 3);
        }
        break;
    case E_CREAR:
        if (pulsada(PADG_TRIANGLE)) {
            a_pantalla(E_TIPO, L->reglas.clase);
        } else if (L->fila == 2 && pulsada(PADG_CROSS)) {
            char g[9] = "";

            L->reglas.mapa = L->mapas[L->mapa];
            L->reglas.tiempo = TIEMPOS[L->tiempo];
            poner_nombre(g, 'C', &L->reglas);
            a_sala(0, g);
        } else if (!mover(3)) {
            if (L->fila == 0)
                girar(&L->mapa, L->mapas_n);
            else if (L->fila == 1)
                girar(&L->tiempo, 6);
        }
        break;
    case E_PRIVADA:
        if (L->escribe) {
            escribir_codigo();
        } else if (pulsada(PADG_TRIANGLE)) {
            a_menu();
        } else if (gPad[0].gamePressed & PADG_CROSS) {
            L->aviso[0] = 0;
            if (L->fila == 0) {
                Snd_PlaySe(1, 1);
                a_pantalla(E_TIPO, 0);
            } else {
                L->escribe = Teclado_Abrir("Room code", L->codigo, sizeof L->codigo);
                Snd_PlaySe(1, L->escribe ? 1 : 7);
            }
        } else {
            mover(2);
        }
        break;
    case E_BUSCA:
        if (pulsada(PADG_TRIANGLE))
            L->espera = 1;
        buscar_paso();
        break;
    case E_SERVIDORES:
        if (pulsada(PADG_TRIANGLE)) {
            a_menu();
        } else if (pulsada(PADG_CROSS)) {
            const s32 cual = L->orden[L->fila > 0 ? L->fila - 1 : 0];

            Ajustes_PonerServidor(L->fila > 0 ? L->servidores[cual].clave : 0);
            Registro("online: a mano, %s", L->fila > 0 ? L->servidores[cual].nombre : "no");
            if (ir_a(cual)) {
                L->cambiando = 1;
                a_pantalla(E_SERVIDOR, 0);
            } else {
                a_menu();
            }
        } else if (mover(L->cuantos + 1)) {
            rodar();
        }
        break;
    case E_LISTA:
        if (pulsada(PADG_TRIANGLE)) {
            a_menu();
        } else if (pulsada(PADG_R1)) {
            a_servidores();
        } else if (pulsada(PADG_CROSS)) {
            if (L->fila == L->partidas_n) {
                a_buscar();
            } else {
                char clase;

                leer_nombre(L->partidas[L->fila].grupo, &clase, &L->reglas);
                a_sala(1, L->partidas[L->fila].grupo);
            }
        } else if (mover(L->partidas_n + 1)) {
            rodar();
        }
        break;
    }
    return -1;
}

s32 Linea_Correr(void)
{
    s32 sale = -1;

    if (!Red_HayWifi()) {
        Programa_Aviso("Turn on the WLAN switch of the PSP.", 300);
        return 0;
    }
    L = Heap_Alloc(sizeof *L, 0x40, 0, HEAP_ANY);
    if (L == NULL)
        return 0;
    memset(L, 0, sizeof *L);
    memcpy(L->servidores, SERVIDORES, sizeof SERVIDORES);
    L->cambia = Red_Cambia();
    L->actual = -1;
    L->espera = 1;                      /* aún hay que ordenarlos */
    Registro("online: antes del wifi quedan %d KB fuera del heap; el del juego, %d KB", (int)Red_Libre(), (int)(Heap_GetFreeSize() / 1024));
    Red_Medir(L->servidores, SERVIDORES_N);
    Duel_SalaFase(VS_ESPERA, 0);
    while (sale < 0) {
        Gfx_BeginFrame();
        Pad_Update();
        Snd_Update();
        if (L->estado == E_SALA) {
            if (en_sala())
                sale = 1;
            else if (L->estado != E_SALA)
                Duel_SalaCuadro(linea());
        } else {
            sale = paso();
            if (L->estado != E_SALA) {
                Duel_SalaCuadro(linea());
                dibujar();
            } else {
                Duel_SalaCuadro("Looking for matches...\nTriangle: back");
            }
        }
        Gfx_EndFrame(1);
    }
    while (Red_Trabajando())            /* escribe en este bloque */
        Red_Dormir(10000);
    Heap_Free(L);
    L = NULL;
    return sale;
}
