#include "sala.h"
#include "rutas.h"
#include "sala_interna.h"

#include <stdio.h>
#include <string.h>

#include "ajustes.h"
#include "dib.h"
#include "idioma.h"
#include "memoria.h"
#include "programa.h"
#include "recoloca.h"
#include "red_adhoc.h"
#include "versus.h"
#include "battle/battle_setup.h"
#include "battle/col_c.h"
#include "battle/view_a.h"
#include "sys/pad.h"
#include "sys/rand.h"
#include "sys/save.h"

extern ViewProgress *gProgress;
extern u32 gRandState[RAND_N];
extern s32 gRandIndex;

void Gfx_BeginFrame(void);
void Gfx_EndFrame(s32 vsyncs);
void Pad_Update(void);
void Snd_Update(void);
void Snd_PlaySe(s32 banco, s32 n);
void Font_FlushAll(void);
extern FontStyle gFontStyle;
void Font_PrintAsciiAt(s32 x, s32 y, char *texto);
s32 Font_GetWidthAscii(char *texto);
s32 sceGsSyncPath(s32 mode, u16 timeout);

/* DuelProgress (menu/menu_g.h, que choca con view_a.h) */
#define VERSUS (*(s32 *)((u8 *)gProgress + 0x620))
#define TIPO (*(s32 *)((u8 *)gProgress + 0x624))
#define LIMITE (*(s32 *)((u8 *)gProgress + 0x630))

#define VERSION 4
#define SALAS 8
#define TROZO 1024
#define PERDIDO_MS 12000
#define ANILLO 64
#define POR_PAQUETE 16
#define RETARDO_MAX 12
#define CADA_SUMA 32
#define SUMAS 8
/* Cada cuánto se repiten los mandos mientras se espera a los del otro. Los repetidores de internet van por TCP, que ya repite lo perdido:
 * insistir más solo llena la cola. */
#define REPITE_MS (sOnline ? 33u : 8u)
/* Lo que se busca antes de explicar qué puede faltar */
#define SIN_SERVIDOR_MS 10000
#define SIN_NADIE_MS 20000
#define PING_ALTO 300

enum { P_HOLA = 1, P_TROZO, P_MANDOS, P_ADIOS, P_LLENA };

/* Por qué no se puede jugar (sDistinto) */
enum { D_NADA, D_VERSION, D_PAPEL, D_RED, D_WLAN, D_LLENA };

typedef struct {
    char magia[4];                      /* "BT3S" */
    u8 version, tipo, rol, retardo;
    u16 hora, eco;                      /* ms: la de aquí, y la última del otro más lo que se ha tenido */
    u32 con_eco;
} Cabecera;

typedef struct {
    Cabecera c;
    u32 programa;                       /* el mismo menú y el mismo combate */
    u32 tengo;                          /* los trozos que ya han llegado, un bit por cada uno */
    u32 pase;                           /* 0, o a la vuelta de una pelea, la semilla de esa pelea: solo la saben los dos que la jugaron */
    u8 listo, clase, limite;
    s8 mapa;
    char nombre[NOMBRE_TAM];
} Hola;

typedef struct {
    Cabecera c;
    u32 n;
    u8 datos[TROZO];
} Trozo;

typedef struct {
    Cabecera c;
    u32 de, cuantos, tengo;             /* desde qué cuadro, cuántos, y hasta cuál se tienen los del otro */
    u32 suma_de, suma;                  /* la última comprobación: su número (cuadro / CADA_SUMA) y lo que da */
    u32 mandos[POR_PAQUETE];
} Mandos;

/* Lo que decide los menús: el del anfitrión, en las dos. */
typedef struct {
    u8 progreso[sizeof(ViewProgress)];
    u8 partida[sizeof(SaveData)];
    u32 azar[RAND_N];
    s32 azar_indice;
    s32 mapa;
    u32 semilla;
} Foto;

#define TROZOS ((s32)((sizeof(Foto) + TROZO - 1) / TROZO))
#define TODOS ((1u << TROZOS) - 1)
_Static_assert(sizeof(Foto) <= 31 * TROZO, "Foto");

/* Lo que se lleva por la pelea y a la vuelta (red_sala.bin). */
typedef struct {
    char magia[4];                      /* "BT3V" */
    s32 rol, sala, online, mapa;
    u32 pase;
    char grupo[12];
    char nombres[2][NOMBRE_TAM];
    u8 progreso[sizeof(ViewProgress)];
    u8 partida[sizeof(SaveData)];
} Vuelta;

static char sBase[200], sJuego[200];     /* donde se escribe, y donde está el juego */
static s32 sActiva, sRol, sSala, sOnline;
static char sGrupo[12];                 /* "BT3SALA" y el número, o los de linea.c */
static s32 sMapa = SALA_SIN_MAPA, sTiempo = -1;
static u32 sPase, sAbierta;
static u32 sTrozoEn[31];                /* cuándo se envió cada trozo de la foto; 0, nunca */
static Vuelta sMia;                     /* la partida de esta consola */
static Foto sFoto __attribute__((aligned(16)));
static u32 sTengo, sTieneOtro, sPrograma;
static s32 sListo, sOtroListo, sHayOtro, sDistinto, sSeFue, sClase, sLimite;
static char sNombreOtro[NOMBRE_TAM];
static u32 sOido, sEnviado, sEcoEn, sVistoEn;
static u16 sEcoHora;
static s32 sHayEco, sIdaVuelta, sRetardo, sRetardoOtro;

/* La comprobación de cada CADA_SUMA cuadros, la de aquí y la del otro; el número, más 1 (0: ninguna) */
static u32 sSumaDe[2][SUMAS], sSuma[2][SUMAS], sUltima, sIguales;

static const char *sCortada;            /* la pelea se cortó y falta decir esto */
static s32 sSaliendo;                   /* cuadros que lleva volviendo solo al menú de los duelos */
static u32 sMandos[2][ANILLO], sHasta[2], sVisto, sCuadro;

static void ruta_de(char *ruta, size_t tam, const char *archivo)
{
    snprintf(ruta, tam, "%s%s", sBase, archivo);
}

static u32 mezcla(u32 s, const void *datos, s32 tam)
{
    const u8 *p = datos;

    while (tam-- > 0)
        s = (s ^ *p++) * 0x01000193;
    return s;
}

/* El mismo programa en las dos: cuándo se compiló el menú y lo que mide el combate, que además se mira entero al empezar la pelea. */
static u32 programa(void)
{
    static const char FECHA[] = __DATE__ __TIME__;
    char ruta[256];
    u32 s = mezcla(0x811C9DC5u, FECHA, sizeof FECHA);
    FILE *f;
    long n = 0;

    snprintf(ruta, sizeof ruta, "%sCOMBATE.PBP", sJuego);
    f = fopen(ruta, "rb");
    if (f != NULL) {
        fseek(f, 0, SEEK_END);
        n = ftell(f);
        fclose(f);
    }
    return mezcla(s, &n, sizeof n);
}

void Sala_Iniciar(const char *base)
{
    snprintf(sJuego, sizeof sJuego, "%s", base);
    snprintf(sBase, sizeof sBase, "%s", Rutas_Escribible(base));
}

s32 Sala_Activa(void)
{
    return sActiva;
}

s32 Sala_Yo(void)
{
    return sRol;
}

const void *Sala_Botones(void)
{
    return ((const SaveData *)sMia.partida)->key;
}

/* ---- Paquetes ---- */

static void cabecera(Cabecera *c, s32 tipo)
{
    const u32 ahora = Red_Ms();

    memcpy(c->magia, "BT3S", 4);
    c->version = VERSION;
    c->tipo = tipo;
    c->rol = sRol;
    c->retardo = sRetardo;
    c->hora = ahora;
    c->eco = sEcoHora + (ahora - sEcoEn);
    c->con_eco = sHayEco;
}

static void enviar_hola(void)
{
    Hola h;

    memset(&h, 0, sizeof h);
    cabecera(&h.c, P_HOLA);
    h.programa = sPrograma;
    h.tengo = sTengo;
    h.pase = sPase;
    h.listo = sListo;
    h.clase = sClase;
    h.limite = sLimite;
    h.mapa = sMapa;
    memcpy(h.nombre, sMia.nombres[sRol], NOMBRE_TAM);
    Red_Enviar(&h, sizeof h);
    sEnviado = Red_Ms();
}

static void enviar_adios(void)
{
    Cabecera c;
    s32 i;

    cabecera(&c, P_ADIOS);
    for (i = 0; i < 3; i++) {
        Red_Enviar(&c, sizeof c);
        Red_Dormir(10000);
    }
}

static void enviar_mandos(void)
{
    Mandos m;
    u32 i;

    cabecera(&m.c, P_MANDOS);
    /* los que el otro no ha dicho que tiene, desde el más viejo; siempre alguno: así sabe que se sigue aquí */
    m.de = sVisto < sHasta[sRol] ? sVisto : sHasta[sRol] - 1;
    m.cuantos = sHasta[sRol] - m.de < POR_PAQUETE ? sHasta[sRol] - m.de : POR_PAQUETE;
    m.tengo = sHasta[sRol ^ 1];
    m.suma_de = sUltima;
    m.suma = sSuma[0][sUltima % SUMAS];
    for (i = 0; i < m.cuantos; i++)
        m.mandos[i] = sMandos[sRol][(m.de + i) % ANILLO];
    Red_Enviar(&m, sizeof m - (POR_PAQUETE - m.cuantos) * 4);
    sEnviado = Red_Ms();
}

/* Se queda libre el sitio del otro jugador. */
static void soltar(void)
{
    Red_Soltar();
    sHayOtro = sOtroListo = sSeFue = sListo = 0;
    sTengo = sTieneOtro = 0;
    sHayEco = sIdaVuelta = sRetardo = sRetardoOtro = 0;
}

/* Un paquete de alguien que no es el otro jugador. 1 si pasa a serlo: el primero que saluda con el papel contrario. A los demás, el anfitrión
 * les dice que la sala está llena. */
static s32 admite(const Hola *h, s32 n)
{
    const s32 libre = !Red_Fijado();

    if (h->c.version != VERSION) {
        if (libre)
            sDistinto = D_VERSION;
        return 0;
    }
    if (h->c.tipo == P_LLENA) {
        if (libre && sRol == 1 && h->c.rol == 0)
            sDistinto = D_LLENA;
        return 0;
    }
    if (h->c.tipo != P_HOLA || n < (s32)sizeof(Hola))
        return 0;
    if (h->c.rol == sRol) {
        if (libre && sDistinto == D_NADA)
            sDistinto = D_PAPEL;        /* los dos han creado la sala, o los dos se han unido */
        return 0;
    }
    if (!libre || h->pase != sPase) {
        if (sRol == 0) {
            Cabecera c;

            cabecera(&c, P_LLENA);
            Red_Responder(&c, sizeof c);
        }
        return 0;
    }
    Red_Fijar();
    return 1;
}

static void recibir(void)
{
    static union { Cabecera c; Hola h; Trozo t; Mandos m; } p;
    s32 n, k;
    u32 i;

    for (k = 0; k < 32 && (n = Red_Recibir(&p, sizeof p)) >= 0; k++) {
        const u32 ahora = Red_Ms();

        if (n < (s32)sizeof(Cabecera) || memcmp(p.c.magia, "BT3S", 4) != 0)
            continue;
        if (!Red_DelOtro() && !admite(&p.h, n))
            continue;
        sOido = ahora;
        sEcoHora = p.c.hora;
        sEcoEn = ahora;
        sHayEco = 1;
        sRetardoOtro = p.c.retardo;
        if (p.c.con_eco) {
            const s32 v = (s16)((u16)ahora - p.c.eco);

            if (v >= 0 && v < 5000)     /* sube enseguida y baja despacio */
                sIdaVuelta = v > sIdaVuelta - (sIdaVuelta + 15) / 16 ? v : sIdaVuelta - (sIdaVuelta + 15) / 16;
        }
        switch (p.c.tipo) {
        case P_HOLA:
            if (n < (s32)sizeof(Hola))
                break;
            if (!sHayOtro)
                Registro("sala: conectada con %.15s", p.h.nombre), sVistoEn = ahora;
            sHayOtro = 1;
            sDistinto = p.h.programa != sPrograma ? D_VERSION : D_NADA;
            sOtroListo = p.h.listo;
            sTieneOtro = p.h.tengo;
            memcpy(sNombreOtro, p.h.nombre, NOMBRE_TAM);
            sNombreOtro[NOMBRE_TAM - 1] = 0;
            if (sRol == 1) {
                sClase = p.h.clase % 3;
                sLimite = p.h.limite % 3;
                sMapa = p.h.mapa;
            }
            break;
        case P_TROZO:
            if (sRol == 1 && n == (s32)sizeof(Trozo) && p.t.n < (u32)TROZOS && !sActiva) {
                const s32 en = p.t.n * TROZO, cabe = (s32)sizeof sFoto - en;

                memcpy((u8 *)&sFoto + en, p.t.datos, cabe < TROZO ? cabe : TROZO);
                sTengo |= 1u << p.t.n;
            }
            break;
        case P_MANDOS:
            if (p.m.cuantos > POR_PAQUETE || n < (s32)(sizeof(Mandos) - (POR_PAQUETE - p.m.cuantos) * 4))
                break;
            for (i = 0; i < p.m.cuantos; i++) {
                const u32 c = p.m.de + i;

                /* solo el siguiente a los que hay: los viejos ya se usaron y los que dejan un hueco volverán */
                if (c == sHasta[sRol ^ 1] && c < sCuadro + ANILLO) {
                    sMandos[sRol ^ 1][c % ANILLO] = p.m.mandos[i];
                    sHasta[sRol ^ 1]++;
                }
            }
            if (p.m.tengo > sVisto && p.m.tengo <= sHasta[sRol])
                sVisto = p.m.tengo;
            sSumaDe[1][p.m.suma_de % SUMAS] = p.m.suma_de;
            sSuma[1][p.m.suma_de % SUMAS] = p.m.suma;
            break;
        case P_ADIOS:
            sSeFue = 1;
            break;
        case P_LLENA:                   /* otro se unió a la vez y llegó antes */
            if (sRol == 1 && !sActiva) {
                soltar();
                sDistinto = D_LLENA;
            }
            break;
        }
    }
}

/* ---- Los menús a la vez ---- */

static void copiar_progreso(const u8 *de)
{
    ViewProgress p;

    memcpy(&p, de, sizeof p);
    /* los búferes de la pantalla de carga son los de cada una */
    p.loadPack = gProgress->loadPack;
    p.loadRes = gProgress->loadRes;
    p.loadSprites = gProgress->loadSprites;
    *gProgress = p;
}

/* Desde el cuadro que viene, los menús son los mismos en las dos. */
static void empezar(void)
{
    s32 i, delay[2], cada[2];

    copiar_progreso(sFoto.progreso);
    memcpy(gSaveData, sFoto.partida, sizeof sFoto.partida);
    memcpy(gRandState, sFoto.azar, sizeof sFoto.azar);
    gRandIndex = sFoto.azar_indice;
    VERSUS = 1;
    TIPO = sClase;
    LIMITE = sLimite;
    sMapa = sFoto.mapa;
    for (i = 0; i < 2; i++) {
        delay[i] = gPad[i].repeatDelay;
        cada[i] = gPad[i].repeatInterval;
    }
    memset(gPad, 0, sizeof(Pad) * 2);
    for (i = 0; i < 2; i++) {
        gPad[i].repeatDelay = delay[i];
        gPad[i].repeatInterval = cada[i];
    }
    /* los primeros cuadros, sin mando: los botones se usan `retardo` cuadros después de pulsarlos */
    memset(sMandos, 0, sizeof sMandos);
    sHasta[0] = sHasta[1] = sVisto = sRol == 0 ? sRetardo : sRetardoOtro;
    sRetardo = sHasta[0];
    sCuadro = 0;
    memset(sSumaDe, 0, sizeof sSumaDe);
    sUltima = sIguales = 0;
    sSeFue = 0;
    sActiva = 1;
    sOido = Red_Ms();
    Registro("sala: los dos menus a la vez, retardo %d cuadros, ida y vuelta %d ms", (int)sRetardo, (int)sIdaVuelta);
}

static void perder(const char *aviso)
{
    Registro("sala: %s en el cuadro %u", aviso, (unsigned)sCuadro);
    Programa_Aviso(aviso, 300);
    Sala_Acabar();
    sSaliendo = 1;
}

/* En la elección de personaje o de escenario no hay quien lleve al 2P: triángulo cada medio segundo, que es «atrás» en todas. */
u32 Sala_Salir(void)
{
    if (sSaliendo == 0)
        return 0;
    if (++sSaliendo > 60 * 60) {
        sSaliendo = 0;
        return 0;
    }
    return sSaliendo % 30 < 2 ? PAD_TRIANGLE : 0x80000000;
}

/* Lo que tiene que ser igual en las dos: el progreso, la partida y el azar. 0 si se han separado. */
static s32 comprobar(void)
{
    s32 i;

    if (sCuadro % CADA_SUMA == 0) {
        ViewProgress p = *gProgress;
        u32 s = 0x811C9DC5u;

        p.loadPack = NULL;
        p.loadRes = NULL;
        p.loadSprites = NULL;
        s = mezcla(s, &p, sizeof p);
        s = mezcla(s, &gRandIndex, sizeof gRandIndex);
        s = mezcla(s, gRandState, 64);
        s = mezcla(s, (u8 *)gPad, sizeof(Pad) * 2);
        sUltima = sCuadro / CADA_SUMA + 1;
        sSumaDe[0][sUltima % SUMAS] = sUltima;
        sSuma[0][sUltima % SUMAS] = s;
    }
    for (i = 0; i < SUMAS; i++)
        if (sSumaDe[0][i] != 0 && sSumaDe[0][i] == sSumaDe[1][i]) {
            if (sSuma[0][i] != sSuma[1][i])
                return 0;
            sSumaDe[0][i] = 0;
            if (++sIguales % 8 == 1)
                Registro("sala: cuadro %u, %u comprobaciones iguales", (unsigned)sCuadro, (unsigned)sIguales);
        }
    return 1;
}

s32 Sala_Cuadro(u32 mio, u32 par[2])
{
    if (!comprobar()) {
        perder("The two menus no longer match");
        return 0;
    }
    if (sHasta[sRol] <= sCuadro + sRetardo) {
        sMandos[sRol][sHasta[sRol] % ANILLO] = mio;
        sHasta[sRol]++;
    }
    enviar_mandos();
    for (;;) {
        recibir();
        if (sHasta[0] > sCuadro && sHasta[1] > sCuadro)
            break;
        if (sSeFue || Red_Ms() - sOido > PERDIDO_MS) {
            perder(sSeFue ? "The other player left" : "Connection lost");
            return 0;
        }
        if (Red_Ms() - sEnviado >= REPITE_MS)
            enviar_mandos();
        Red_Dormir(500);
    }
    par[0] = sMandos[0][sCuadro % ANILLO];
    par[1] = sMandos[1][sCuadro % ANILLO];
    sCuadro++;
    return 1;
}

/* Que el otro tenga todos los botones de aquí hasta este cuadro: si no, se quedaría esperándolos. */
static void despedir(void)
{
    const u32 desde = Red_Ms();

    while (sVisto < sCuadro && !sSeFue && Red_Ms() - desde < 3000) {
        recibir();
        if (Red_Ms() - sEnviado >= REPITE_MS)
            enviar_mandos();
        Red_Dormir(4000);
    }
    /* y la última noticia de lo que se tiene de los suyos, por lo mismo */
    enviar_mandos();
    enviar_mandos();
}

void Sala_Acabar(void)
{
    sSaliendo = 0;
    if (sCortada != NULL) { /* ya en el menú de los duelos: antes lo taparía la carga */
        Programa_Aviso(sCortada, 300);
        sCortada = NULL;
    }
    if (!sActiva)
        return;
    sActiva = 0;
    Registro("sala: %u cuadros, %u comprobaciones iguales", (unsigned)sCuadro, (unsigned)sIguales);
    if (Red_Estado() == RED_CONECTADA) {
        if (!sSeFue)
            despedir();
        enviar_adios();
    }
    Red_Cerrar();
    Memoria_Recuperar();
    {
        const s32 modo = gProgress->mode;

        copiar_progreso(sMia.progreso);
        gProgress->mode = modo;
    }
    memcpy(gSaveData, sMia.partida, sizeof sMia.partida);
    Registro("sala: cerrada, la partida de aqui en su sitio");
}

void Sala_Lanzar(void)
{
    char ruta[256];
    u8 s[56];
    FILE *f;
    s32 i;

    if (!sActiva)
        return;
    despedir();
    Registro("sala: %u cuadros, %u comprobaciones iguales", (unsigned)sCuadro, (unsigned)sIguales);
    Red_Cerrar();
    if (sOnline) {                      /* la pelea y la vuelta, en un grupo que solo saben los dos: el de la sala está en la lista de todos */
        memcpy(sGrupo, "DF", 2);
        Sala_Letras(sGrupo + 2, sFoto.semilla, 6);
    }
    /* red_sesion.bin (RemakePSPAlpha/Logic/src/red/red.rs, `iniciar`) */
    memset(s, 0, sizeof s);
    memcpy(s, "BT3R", 4);
    s[4] = 2;                           /* protocolo.rs, VERSION */
    s[5] = sRol;
    /* la sesión, distinta en cada pelea: la pelea no hace caso a los paquetes de otra */
    s[8] = sFoto.semilla ^ sFoto.semilla >> 16;
    s[9] = sFoto.semilla >> 8 ^ sFoto.semilla >> 24;
    s[11] = sOnline;
    memcpy(s + 12, &sFoto.semilla, 4);
    memcpy(s + 16, sGrupo, 8);
    for (i = 0; i < 2; i++)
        memcpy(s + 24 + 16 * i, sMia.nombres[i], NOMBRE_TAM);
    ruta_de(ruta, sizeof ruta, "red_sesion.bin");
    f = fopen(ruta, "wb");
    if (f != NULL) {
        fwrite(s, 1, sizeof s, f);
        fclose(f);
    }
    ruta_de(ruta, sizeof ruta, "red_fin.txt");
    remove(ruta);
    memcpy(sMia.magia, "BT3V", 4);
    sMia.rol = sRol;
    sMia.sala = sSala;
    sMia.online = sOnline;
    sMia.mapa = sMapa;
    sMia.pase = sFoto.semilla;
    memcpy(sMia.grupo, sGrupo, sizeof sMia.grupo);
    ruta_de(ruta, sizeof ruta, "red_sala.bin");
    f = fopen(ruta, "wb");
    if (f != NULL) {
        fwrite(&sMia, 1, sizeof sMia, f);
        fclose(f);
    }
}

/* ---- La sala ---- */

/* Sin 0, O, 1 ni I, que se confunden al dictarlos. El 1 tampoco sale en los grupos de cerca (BT3SALA1), así que no coinciden. */
static const char LETRAS[] = "23456789ABCDEFGHJKLMNPQRSTUVWXYZ";

void Sala_PonerOnline(s32 online)
{
    sOnline = online;
}

void Sala_Letras(char *c, u32 x, s32 n)
{
    s32 i;

    /* que dos momentos cercanos no den códigos parecidos */
    x = (x ^ x >> 16) * 0x45D9F3Bu;
    x = (x ^ x >> 16) * 0x45D9F3Bu;
    x ^= x >> 16;
    for (i = 0; i < n; i++, x >>= 5)
        c[i] = LETRAS[x & 31];
    c[i] = 0;
}

s32 Sala_CodigoVale(char *c)
{
    s32 i;

    for (i = 0; c[i] != 0; i++) {
        if (c[i] >= 'a' && c[i] <= 'z')
            c[i] -= 'a' - 'A';
        if (strchr(LETRAS, c[i]) == NULL)
            return 0;
    }
    return i == LARGO_CODIGO;
}

/* En el grupo de sGrupo. */
static void abrir(s32 rol, u32 pase)
{
    sRol = rol;
    sPase = pase;
    soltar();
    sDistinto = D_NADA;
    if (sPrograma == 0)
        sPrograma = programa();
    sOido = sEnviado = sAbierta = Red_Ms();
    if (Red_Abrir(rol == 0, sGrupo) == RED_ERROR) {
        s32 codigo;
        const char *que = Red_Fallo(&codigo);

        Registro("sala: %s 0x%08X", que, (unsigned)codigo);
        Red_Cerrar();
        sDistinto = D_RED;
        return;
    }
    Registro("sala %s: %s; fuera del heap quedan %d KB", sGrupo, rol == 0 ? "creada" : "buscando", (int)Red_Libre());
}

/* Un cuadro de red en la sala. 1 cuando empieza. */
static s32 paso_de_red(void)
{
    const s32 estado = Red_Avanzar();

    if (estado != RED_CONECTADA)
        return 0;
    recibir();
    if (sHayOtro && (sSeFue || Red_Ms() - sOido > PERDIDO_MS))
        soltar();
    if (sListo && sOtroListo && sRol == 0) {
        s32 i, van = 0;

        if (sRetardo == 0) {
            /* el retardo, para la ida y vuelta que hay, con dos cuadros de margen; y la foto que se envía es la que valdrá */
            sRetardo = (sIdaVuelta * 60 / 1000 + 1) / 2 + 3;
            sRetardo = sRetardo > RETARDO_MAX ? RETARDO_MAX : sRetardo;
            memcpy(sFoto.progreso, gProgress, sizeof sFoto.progreso);
            memcpy(sFoto.partida, gSaveData, sizeof sFoto.partida);
            memcpy(sFoto.azar, gRandState, sizeof sFoto.azar);
            sFoto.azar_indice = gRandIndex;
            sFoto.mapa = sMapa;
            if (sTiempo >= 0)
                ((SaveData *)sFoto.partida)->rule[0] = sTiempo;
            sFoto.semilla = (Red_Azar() * 0x9E3779B9u) | 1;
            memset(sTrozoEn, 0, sizeof sTrozoEn);
        }
        for (i = 0; i < TROZOS && van < 4; i++)
            /* en línea no se repite un trozo hasta que ha tenido tiempo de llegar la respuesta */
            if (!(sTieneOtro >> i & 1) && (!sOnline || sTrozoEn[i] == 0 || Red_Ms() - sTrozoEn[i] >= 300u + 2 * sIdaVuelta)) {
                static Trozo t;
                const s32 en = i * TROZO, hay = (s32)sizeof sFoto - en;

                cabecera(&t.c, P_TROZO);
                t.n = i;
                memcpy(t.datos, (u8 *)&sFoto + en, hay < TROZO ? hay : TROZO);
                Red_Enviar(&t, sizeof t);
                sTrozoEn[i] = Red_Ms() | 1;
                van++;
            }
        if (sTieneOtro == TODOS)
            return 1;
    }
    if (Red_Ms() - sEnviado >= (sListo ? 30u : 100u))
        enviar_hola();
    if (sRol == 1 && sListo && sTengo == TODOS && sRetardoOtro > 0) {
        s32 i;

        for (i = 0; i < 3; i++)         /* que sepa que ya está todo: si se pierden, el anfitrión lo ve en los mandos */
            enviar_hola();
        return 1;
    }
    return 0;
}

void Sala_Caja(f32 x0, f32 y0, f32 x1, f32 y1, s32 r, s32 g, s32 b, s32 a)
{
    const f32 pt[4][2] = { { x0, y0 }, { x1, y0 }, { x0, y1 }, { x1, y1 } };
    const s32 color[4] = { r, g, b, a };

    Dib_Plano(pt, color, 0);
}

void Sala_Escribir(s32 x, s32 y, f32 escala, s32 alinea, u32 color, const char *texto, s32 cabe)
{
    static char copia[16][64];          /* la fuente guarda el puntero hasta Font_FlushAll */
    static s32 turno;
    FontStyle antes;

    turno = (turno + 1) % 16;
    snprintf(copia[turno], sizeof copia[turno], "%s", texto);
    antes = gFontStyle;
    if (cabe > 0) {
        const s32 w = Font_GetWidthAscii(copia[turno]);

        if (w * escala > cabe)
            escala = (f32)cabe / w;
    }
    gFontStyle.scale = escala;
    gFontStyle.align = alinea;
    gFontStyle.color = color;
    gFontStyle.shadowMode = FONT_SHADOW_OUTLINE8;
    gFontStyle.shadowColor = 0x80301808;
    gFontStyle.shadowDx = gFontStyle.shadowDy = 1;
    Font_PrintAsciiAt(x, y, copia[turno]);
    gFontStyle = antes;
}

#define caja Sala_Caja
#define letras(x, y, escala, alinea, color, texto) Sala_Escribir(x, y, escala, alinea, color, texto, 0)
/* r en el byte bajo */
#define BLANCO SALA_BLANCO
#define GRIS SALA_GRIS
#define AMARILLO SALA_AMARILLO
#define VERDE 0x8070F078u

static const char *const CLASES[] = { "Single Battle", "Team Battle", "DP Battle" };

/* Un panel como el de los tipos de pelea de Versus Menu: verde azulado con el borde claro. */
static void panel(f32 x0, f32 y0, f32 x1, f32 y1)
{
    caja(x0 - 3, y0 - 3, x1 + 3, y1 + 3, 8, 32, 40, 0x80);
    caja(x0 - 1, y0 - 1, x1 + 1, y1 + 1, 176, 216, 208, 0x80);
    caja(x0 + 1, y0 + 1, x1 - 1, y1 - 1, 8, 88, 88, 0x80);
}

/* Un jugador: su lado, su nombre y si está listo. */
static void ficha(s32 lado, s32 x0, s32 x1, s32 y, const char *nombre, s32 listo)
{
    caja(x0, y, x1, y + 38, 4, 40, 48, 0x60);
    caja(x0, y, x0 + 40, y + 38, lado ? 176 : 32, 48, lado ? 40 : 168, 0x80);
    letras(x0 + 20, y + 9, 1.1f, 1, BLANCO, lado ? "2P" : "1P");
    letras(x0 + 52, y + 9, 1.1f, 0, nombre[0] ? BLANCO : GRIS, nombre[0] ? nombre : "...");
    if (listo)
        letras(x1 - 8, y + 10, 1.0f, 2, VERDE, "READY");
}

/* A la vuelta de una pelea no está Versus Menu detrás: un fondo del mismo color. */
static void dibujar_vuelta(void)
{
    s32 i;

    Dib_Recorte(0, 0, DIB_ANCHO, DIB_ALTO);
    for (i = 0; i < 28; i++)
        caja(-200, i * 16, 712, i * 16 + 16, 10 + i * 2, 40 + i * 4, 96 + i * 4, 0x80);
    letras(256, 44, 1.5f, 1, AMARILLO, "1P VS 2P");
    panel(64, 108, 448, 226);
    ficha(0, 76, 436, 120, sMia.nombres[0], 0);
    ficha(1, 76, 436, 172, sMia.nombres[1], 0);
    caja(-200, 320, 712, 448, 16, 56, 120, 0x60);
    letras(256, 344, 1.0f, 1, BLANCO, "Waiting for the other PSP...");
    letras(256, 380, 0.9f, 1, GRIS, "Triangle: leave");
}

/* Encima de las placas de Versus Menu, con el anclaje de su panel. */
static void dibujar_sala(s32 dentro, s32 fila)
{
    char t[64];

    Rec_Fijar(ANC_IZQUIERDA);
    if (!dentro) {
        snprintf(t, sizeof t, fila == 2 ? "<  %d  >" : "%d", (int)sSala + 1);
        letras(300, 266, 1.2f, 1, fila == 2 ? AMARILLO : BLANCO, t);
    } else {
        char sala[12];

        snprintf(sala, sizeof sala, "%s", sGrupo + (sOnline ? 2 : 7));
        ficha(0, 24, 366, 150, sMia.nombres[0], sRol == 0 ? sListo : sOtroListo);
        ficha(1, 24, 366, 194, sMia.nombres[1], sRol == 1 ? sListo : sOtroListo);
        if (sOnline && sMapa != SALA_SIN_MAPA)  /* una partida pública: su código no se escribe en ningún sitio */
            snprintf(t, sizeof t, "%s", Idioma_Formato(CLASES[sClase % 3]));
        else if (sClase == 2)
            snprintf(t, sizeof t, Idioma_Formato("Room %s  -  %s, %d points"), sala, Idioma_Formato(CLASES[2]), 10 + 5 * (int)sLimite);
        else
            snprintf(t, sizeof t, Idioma_Formato("Room %s  -  %s"), sala, Idioma_Formato(CLASES[sClase % 3]));
        letras(30, 244, 1.0f, 0, BLANCO, sRol == 0 || sHayOtro ? t : "");
        if (sHayOtro && sHayEco) {
            if (sOnline)
                snprintf(t, sizeof t, "Ping: %d ms%s", (int)sIdaVuelta, sIdaVuelta > PING_ALTO ? Idioma_Formato("  (high: the fight may stop)") : "");
            else
                snprintf(t, sizeof t, Idioma_Formato("Delay: %d ms"), (int)sIdaVuelta / 2);
            letras(30, 270, 0.9f, 0, GRIS, t);
        }
    }
    Font_FlushAll();
    Rec_Quitar();
}

/* La cruz y el triángulo de la fuente del juego no están en ASCII: se nombran. */
static const char *linea_fuera(s32 fila)
{
    switch (sDistinto) {
    case D_WLAN:
        return "Turn on the WLAN switch of the PSP.";
    case D_RED:
        return "The wireless connection could not\nbe opened.";
    }
    if (fila == 0)
        return "Create a room and wait for the other\nplayer.";
    if (fila == 1)
        return "Join the room of the other player.";
    return "Left and Right: change the room. Both\nplayers must use the same number.";
}

static const char *linea_dentro(void)
{
    const u32 lleva = Red_Ms() - sAbierta;

    switch (sDistinto) {
    case D_VERSION:
        return "The two PSPs do not have the same\nversion of the game.";
    case D_PAPEL:
        return "One player has to create the room and\nthe other to join it.";
    case D_LLENA:
        return "That room already has two players.\nTriangle: back";
    }
    if (!sHayOtro) {
        if (Red_Estado() == RED_ERROR)
            return "The wireless connection failed.\nTriangle: back";
        if (sOnline && !Red_EnGrupo() && lleva > SIN_SERVIDOR_MS)
            return "No answer from the server. Choose one\nin PPSSPP, or in the aemu plugin on\na PSP. Triangle: back";
        if (sOnline && Red_EnGrupo() && lleva > SIN_NADIE_MS)
            return "Nobody else here yet. The other player\nhas to use the same server.\nTriangle: back";
        return sRol == 0 ? "Waiting for the other player...\nTriangle: back" : "Looking for the room...\nTriangle: back";
    }
    if (sListo && sOtroListo)
        return "Starting...";
    if (sListo)
        return "Waiting for the other player to be\nready... Triangle: not ready";
    return "Are you ready?\nCross: ready     Triangle: leave";
}

/* Uno solo de los dos papeles sabe su nombre hasta que el otro saluda. */
static void nombres(void)
{
    memset(sMia.nombres, 0, sizeof sMia.nombres);
    memcpy(sMia.nombres[sRol], gAjustes.nombre, NOMBRE_TAM);
}

void Sala_Dejar(void)
{
    if (Red_Estado() == RED_CONECTADA)
        enviar_adios();
    if (sOnline)
        Red_Salir();
    else
        Red_Cerrar();
    soltar();
    sDistinto = D_NADA;
}

void Sala_Entrar(s32 rol, const char *grupo, const SalaReglas *reglas)
{
    snprintf(sGrupo, sizeof sGrupo, "%s", grupo);
    sClase = reglas->clase;
    sLimite = reglas->limite;
    sMapa = reglas->mapa;
    sTiempo = reglas->tiempo;
    abrir(rol, 0);
    nombres();
}

s32 Sala_HayOtro(void)
{
    return sHayOtro;
}

s32 Sala_NoVale(void)
{
    return sDistinto != D_NADA;
}

s32 Sala_Mapa(void)
{
    return sActiva ? sMapa : SALA_SIN_MAPA;
}

/* Lo que se hace con los botones y la red dentro de la sala: 0, sigue; 1, empieza; 2, se deja. */
static s32 dentro_paso(s32 solo)
{
    s32 r = 0;

    /* sin preguntar, pero con la ida y vuelta ya medida: de ella sale el retardo */
    if (solo && sHayOtro && !sDistinto && !sListo && sIdaVuelta > 0 && Red_Ms() - sVistoEn > 1000) {
        sListo = 1;
        enviar_hola();
    }
    if (paso_de_red()) {
        r = 1;
    } else if (gPad[0].gamePressed & PADG_TRIANGLE) {
        Snd_PlaySe(1, 2);
        if (!solo && sListo && sTengo == 0 && sRetardo == 0) {
            sListo = 0;
            enviar_hola();
        } else {
            Sala_Dejar();
            return 2;
        }
    } else if ((gPad[0].gamePressed & PADG_CROSS) && sHayOtro && !sDistinto && !sListo) {
        Snd_PlaySe(1, 1);
        sListo = 1;
        enviar_hola();
    }
    if (sHayOtro)
        memcpy(sMia.nombres[sRol ^ 1], sNombreOtro, NOMBRE_TAM);
    else
        memset(sMia.nombres[sRol ^ 1], 0, NOMBRE_TAM);
    return r;
}

s32 Sala_Dentro(s32 solo)
{
    const s32 r = dentro_paso(solo);

    if (r != 2) {
        Duel_SalaCuadro(linea_dentro());
        dibujar_sala(1, 0);
    }
    return r;
}

s32 Sala_Correr(void)
{
    s32 fila = 0, dentro = 0, sale = -1;

    sClase = TIPO;
    sLimite = LIMITE;
    memcpy(sMia.progreso, gProgress, sizeof sMia.progreso);
    memcpy(sMia.partida, gSaveData, sizeof sMia.partida);
    sDistinto = D_NADA;
    sMapa = SALA_SIN_MAPA;
    sTiempo = -1;
    Memoria_Prestar();
    if (sOnline) {
        sale = Linea_Correr();
        if (sale == 0) {
            Red_Cerrar();
            Memoria_Recuperar();
        }
        sceGsSyncPath(0, 0);
        return sale;
    }
    Duel_SalaFase(VS_SALA, 0);
    while (sale < 0) {
        const char *linea;

        Gfx_BeginFrame();
        Pad_Update();
        Snd_Update();
        if (!dentro) {
            if (gPad[0].gameRepeat & (PADG_UP | PADG_DOWN)) {
                fila = (fila + (gPad[0].gameRepeat & PADG_DOWN ? 1 : 2)) % 3;
                sDistinto = D_NADA;
                Duel_SalaMover(fila);
                Snd_PlaySe(1, 0);
            }
            if (fila == 2 && (gPad[0].gameRepeat & (PADG_LEFT | PADG_RIGHT))) {
                sSala = (sSala + (gPad[0].gameRepeat & PADG_RIGHT ? 1 : SALAS - 1)) % SALAS;
                Snd_PlaySe(1, 0);
            }
            if (gPad[0].gamePressed & PADG_TRIANGLE) {
                Snd_PlaySe(1, 2);
                sale = 0;
            } else if ((gPad[0].gamePressed & PADG_CROSS) && fila < 2) {
                if (!Red_HayWifi()) {
                    Snd_PlaySe(1, 7);
                    sDistinto = D_WLAN;
                } else {
                    Snd_PlaySe(1, 1);
                    snprintf(sGrupo, sizeof sGrupo, "BT3SALA%d", (int)(sSala % SALAS) + 1);
                    abrir(fila, 0);
                    dentro = sDistinto == D_NADA;
                    if (dentro)
                        Duel_SalaFase(VS_ESPERA, 0);
                    nombres();
                }
            }
            linea = linea_fuera(fila);
        } else {
            const s32 r = dentro_paso(0);

            if (r == 1) {
                sale = 1;
            } else if (r == 2) {
                dentro = 0;
                Duel_SalaFase(VS_SALA, fila);
            }
            linea = dentro ? linea_dentro() : linea_fuera(fila);
        }
        Duel_SalaCuadro(linea);
        dibujar_sala(dentro, fila);
        Gfx_EndFrame(1);
    }
    if (sale == 0)
        Memoria_Recuperar();
    sceGsSyncPath(0, 0);
    return sale;
}

void Sala_Empezar(void)
{
    empezar();
}

void Sala_Volver(void)
{
    char ruta[256], fin[256];
    const u32 motivo = Battle_GetResult()->reason;
    FILE *f;
    s32 bien, sale = -1;

    ruta_de(ruta, sizeof ruta, "red_sala.bin");
    f = fopen(ruta, "rb");
    if (f == NULL)
        return;
    bien = fread(&sMia, 1, sizeof sMia, f) == sizeof sMia && memcmp(sMia.magia, "BT3V", 4) == 0;
    fclose(f);
    remove(ruta);
    ruta_de(ruta, sizeof ruta, "red_sesion.bin");
    remove(ruta);
    if (!bien)
        return;
    sRol = sMia.rol & 1;
    sSala = sMia.sala % SALAS;
    sOnline = sMia.online != 0;
    sMapa = sMia.mapa;
    memcpy(sGrupo, sMia.grupo, sizeof sGrupo);
    sGrupo[8] = 0;
    /* la pelea dice en red_fin.txt si se cortó */
    ruta_de(fin, sizeof fin, "red_fin.txt");
    f = fopen(fin, "rb");
    if (f != NULL) {
        char porque[48] = "";

        fgets(porque, sizeof porque, f);
        porque[strcspn(porque, "\r\n")] = 0;
        fclose(f);
        remove(fin);
        Registro("sala: la pelea se corto (%s)", porque);
        sCortada = strncmp(porque, "separadas", 9) == 0 ? "The two fights no longer match"
            : strncmp(porque, "se fue", 6) == 0 ? "The other player left"
            : strncmp(porque, "distintas", 9) == 0 ? "The two PSPs do not have the same version" : "Connection lost";
        gProgress->mode = 38;           /* sin el otro, al menú de los duelos */
        Battle_GetResult()->winner = 0;
        Battle_GetResult()->reason = 0;
        bien = 0;
    }
    /* solo se sigue juntos si se vuelve a elegir personaje */
    if (bien && motivo == 0x10) {
        sClase = TIPO;
        sLimite = LIMITE;
        Memoria_Prestar();
        abrir(sRol, sMia.pase);
        sListo = 1;
        while (sale < 0 && sDistinto != D_RED) {
            Gfx_BeginFrame();
            Pad_Update();
            Snd_Update();
            if (paso_de_red())
                sale = 1;
            else if (gPad[0].gamePressed & PADG_TRIANGLE)
                sale = 0;
            else if (!sHayOtro && Red_Ms() - sOido > 60000)
                sale = 0;
            sListo = 1;
            dibujar_vuelta();
            Font_FlushAll();
            Gfx_EndFrame(1);
        }
        sceGsSyncPath(0, 0);
        if (sale == 1) {
            empezar();
            return;
        }
        if (Red_Estado() == RED_CONECTADA)
            enviar_adios();
        Red_Cerrar();
        Memoria_Recuperar();
        gProgress->mode = 38;
        Battle_GetResult()->winner = 0;
        Battle_GetResult()->reason = 0;
    }
    {
        const s32 modo = gProgress->mode;

        copiar_progreso(sMia.progreso);
        gProgress->mode = modo;
    }
    memcpy(gSaveData, sMia.partida, sizeof sMia.partida);
}
