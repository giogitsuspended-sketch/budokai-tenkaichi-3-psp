/* Pruebas de la lógica original del título y del menú principal, con los datos exportados y sin dibujar. Las del guardado y las de las
 * opciones están en prueba_flujo y prueba_opciones; aquí, de ellas, solo dónde queda cada cosa en la pantalla («anclajes»).
 *
 * Los bucles del original no tienen salida: cada escenario va en su propio proceso (fork), que comprueba y acaba dentro
 * de Anota_CuadroTerminado. Así tampoco queda nada de un escenario para el siguiente, y se ejecutan a la vez.
 * Uso: prueba_logica [escenario]
 *      prueba_logica suena <archivo.wav>: guarda además lo que suena, hasta pasar la vuelta de la música, y dice cuándo se
 *      pidió cada sonido
 *      prueba_logica --clips: los clips de primer nivel del título y del menú, con el rectángulo que ocupan (512 x 448)
 *      prueba_logica --clips <modo> <guion> <cuadro>: lo mismo de todas las pantallas por las que pasa ese guion hasta ese cuadro
 *      prueba_logica --dibujos <modo> <guion> <cuadro>: los dibujos de ese cuadro, con lo que cuestan
 *      prueba_logica --estado <modo> <guion> <hasta>: en qué cuadro de su película está cada cuadro, y qué opción y qué guía
 *      hay, para emparejarlos con los del original (Scripts/comparar_pcsx2.ps1)
 *      prueba_logica --pinta <carpeta> <modo> <guion> <desde> <hasta> <paso> [original]: esos cuadros, en PPM
 * <modo>: 0 (el primer arranque), 1 (título), 4 (menú) o 62 (opciones), con una «b» detrás si hay partida guardada con las siete bolas
 * de dragón. <guion>: qué botón se pulsa en qué cuadro, contados desde el arranque: 360S,420S,480X (S START, X, T triángulo, U arriba,
 * D abajo, L izquierda, R derecha) o «-». */
#include <assert.h>
#include <math.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>

#include "../../psp/bordes.h"
#include "../../psp/consola.h"
#include "../../psp/programa.h"
#include "../../psp/sonido.h"
#include "../dib_anota.h"
#include "../pintor.h"
#include "menu/menu_i.h"
#include "menu/menu_x.h"
#include "sys/pad.h"
#include "sys/save.h"

/* archivos.h choca con menu_a.h: declaran File_Request con otros argumentos */
void Error_Archivo(const char *nombre) __attribute__((noreturn));
s32 LipSync_IsOpen(void);       /* battle/view_b.h choca también */
s32 Heap_GetFreeSize(void);
u32 Heap_GetLargestFree(void);

typedef enum { NINGUNA, TITULO, MENU, OPCIONES, TARJETA, LOGOTIPO, PANTALLAS } Pantalla;

/* La pantalla abierta, cuántas veces se ha entrado en cada una y los cuadros que lleva esta visita (el primero es 1) */
static Pantalla pantalla;
static s32 visitas[PANTALLAS];
static s32 cuadro;

static char registro[65536];    /* cada línea empieza y acaba en \n */

static FILE *wav;
static s32 mezcladas;           /* muestras de salida, desde el principio */

void Registro(const char *formato, ...)
{
    size_t usado = strlen(registro);
    va_list args;

    if (usado == 0)
        registro[usado++] = '\n';
    va_start(args, formato);
    usado += vsnprintf(registro + usado, sizeof registro - usado, formato, args);
    va_end(args);
    if (wav != NULL)
        printf("%9d %s\n", mezcladas, strrchr(registro, '\n') + 1);
    assert(usado + 1 < sizeof registro);
    registro[usado] = '\n';
}

/* Veces que está esa línea en el registro. */
static s32 anotado(const char *linea)
{
    char buscada[64];
    const char *p = registro;
    s32 n = 0;

    snprintf(buscada, sizeof buscada, "\n%s\n", linea);
    while ((p = strstr(p, buscada)) != NULL) {
        n++;
        p++;
    }
    return n;
}

void Error_Archivo(const char *nombre)
{
    fprintf(stderr, "Error_Archivo: %s\n", nombre);
    exit(1);
}

/* ---- Escenarios ---- */

typedef struct {
    const char *nombre;
    s32 modo;               /* con el que empieza Progress_Main */
    u32 (*botones)(void);   /* guion: los botones de este cuadro */
    void (*tras_cuadro)(void);
} Escenario;

static const Escenario *actual;

static void fin(void)
{
    exit(0);
}

/* Del título al menú: saltar la presentación, abrir el menú del título y confirmar «New Game»; a crear la partida, que no, y a
 * empezar sin ella, que sí (los flujos del guardado se prueban en prueba_flujo). Las dos preguntas empiezan en «No». */
#define CUADRO_CONFIRMAR 480
static u32 guion_titulo(void)
{
    switch (cuadro) {
    case 360:
    case 420:
        return PAD_START;
    case CUADRO_CONFIRMAR:
    case 540:
    case 640:
        return PAD_CROSS;
    case 620:
        return PAD_LEFT;
    }
    return 0;
}

static u32 nada(void)
{
    return 0;
}

/* Sin tocar nada: la presentación, y tras 1800 cuadros la demostración, la demostración y el vídeo, por ese orden. Las
 * tres veces se vuelve al título. */
/* battle/battle_setup.h choca con menu/menu_i.h */
s32 Battle_GetMode(void);
#define BTL_MODE_DEMO 7
static s32 sDemos;

static void titulo_sin_tocar(void)
{
    assert(gProgress->mode == 1 || gProgress->mode == 2);
    if (gAnotaCuadros == 320) {
        assert(gProgress->mode == 1 && gTitle != NULL);
        assert(visitas[TITULO] == 1 && gTitle->idle == 0);
    }
    if (pantalla == TITULO && cuadro == 10) {
        s32 v = visitas[TITULO];

        /* las dos primeras veces, la demostración (Progress_Main vuelve con ella preparada); la tercera, el vídeo */
        assert(gProgress->demoCount == (v < 4 ? v - 1 : 0));
        assert(sDemos == (v < 3 ? v - 1 : 2));
        assert(anotado("Movie_PlayOpening") == (v < 4 ? 0 : 1));
        if (v == 4)
            fin();
    }
}

static u32 botones_titulo_a_menu(void)
{
    return pantalla == TITULO ? guion_titulo() : 0;
}

static void titulo_a_menu(void)
{
    if (pantalla == TITULO && cuadro == CUADRO_CONFIRMAR - 1)
        assert(gTitle->state == 2 && gTitle->itemCount == 1);
    if (pantalla == MENU && cuadro == 100) {
        assert(gProgress->mode == 4 && gMainMenu != NULL && gTitle == NULL);
        assert(gProgress->flags & MPROG_SAVE_LOADED);
        assert(!(gProgress->flags & MPROG_FIRST_RUN));
        fin();
    }
}

/* El cursor baja hasta la última fila y ahí es el anillo el que gira: una vuelta son itemCount pulsaciones más. */
#define ANILLO_INICIO 100
#define ANILLO_PASO 20
static u32 botones_anillo(void)
{
    return cuadro >= ANILLO_INICIO && (cuadro - ANILLO_INICIO) % ANILLO_PASO == 0 ? PAD_DOWN : 0;
}

static s32 opcion(void)
{
    return gMainMenu->items[(gMainMenu->top + gMainMenu->cursor + 1) % gMainMenu->itemCount];
}

static void menu_recorre_anillo(void)
{
    static s32 inicio_top, inicio_opcion, vistas;
    s32 pulsadas = (cuadro - ANILLO_INICIO + ANILLO_PASO) / ANILLO_PASO;
    s32 total = gMainMenu->itemCount;

    if (cuadro == ANILLO_INICIO - 1) {
        assert(gMainMenu->flash[0].flags & MFLASH_PAD);
        assert(total == 10 && gMainMenu->top == total - 1 && gMainMenu->cursor == 0);
        inicio_opcion = opcion();
    }
    if (cuadro < ANILLO_INICIO || (cuadro - ANILLO_INICIO) % ANILLO_PASO != ANILLO_PASO - 1)
        return;
    assert(anotado("Snd_PlaySe 1 0") == pulsadas);
    if (pulsadas <= total)
        vistas |= 1 << opcion();
    if (pulsadas == MAINMENU_ROWS - 1) {
        assert(gMainMenu->cursor == MAINMENU_ROWS - 1 && gMainMenu->top == total - 1);
        inicio_top = gMainMenu->top;
    }
    if (pulsadas == total) {        /* una vuelta entera desde el principio: la misma opción, y se han visto todas */
        assert(opcion() == inicio_opcion);
        assert(__builtin_popcount(vistas) == total);
    }
    if (pulsadas == MAINMENU_ROWS - 1 + total) {
        assert(gMainMenu->top == inicio_top && gMainMenu->cursor == MAINMENU_ROWS - 1);
        fin();
    }
}

static u32 botones_cancelar(void)
{
    return pantalla == MENU && cuadro == 100 ? PAD_TRIANGLE : 0;
}

static void menu_cancelar(void)
{
    if (pantalla == TITULO && cuadro == 10) {
        assert(gProgress->mode == 1 && gTitle != NULL && gMainMenu == NULL);
        assert(visitas[MENU] == 1);
        fin();
    }
}

static u32 botones_confirmar(void)
{
    return visitas[MENU] == 1 && cuadro == 100 ? PAD_CROSS : 0;
}

/* Empieza además con un modo que no existe, que en el original se queda en un bucle sin dibujar. */
static void modo_sin_portar(void)
{
    if (visitas[MENU] == 1 && cuadro == 99) {
        assert(anotado("modo 3 sin portar") == 1);
        assert(opcion() == 0);
    }
    if (visitas[MENU] == 1 && gMainMenu == NULL) {      /* y la primera opción lleva a su pantalla */
        assert(gProgress->mode == 6 && anotado("modo 6 sin portar") == 0);
        fin();
    }
}

static u32 botones_ida_y_vuelta(void)
{
    return pantalla == TITULO ? guion_titulo() : cuadro == 100 ? PAD_TRIANGLE : 0;
}

#define IDAS 20
static void sin_fugas(void)
{
    static s32 libre[3];
    static u32 mayor[3];
    s32 v = visitas[pantalla];

    if (cuadro != 60)
        return;
    if (v == 1) {
        libre[pantalla] = Heap_GetFreeSize();
        mayor[pantalla] = Heap_GetLargestFree();
        assert(libre[pantalla] > 0);
    }
    if (Heap_GetFreeSize() != libre[pantalla] || Heap_GetLargestFree() != mayor[pantalla]) {
        fprintf(stderr, "pantalla %d, visita %d: libres %d y no %d; hueco mayor %u y no %u\n", pantalla, v,
                Heap_GetFreeSize(), libre[pantalla], Heap_GetLargestFree(), mayor[pantalla]);
        exit(1);
    }
    if (pantalla == TITULO && v == IDAS + 1) {
        assert(visitas[MENU] == IDAS);
        fin();
    }
}

/* Que ninguna textura sea nula ni le falte la marca lo comprueba dib_anota.c en cada llamada. */
static void dibuja_algo(void)
{
    s32 i, texturas = 0, letras = 0;

    for (i = 0; i < gAnotaN; i++) {
        texturas += gAnota[i].tipo == ANOTA_TEXTURA;
        letras += gAnota[i].tipo == ANOTA_LETRA;
    }
    assert(texturas > 0);
    /* más que el fondo, que son ocho trozos */
    if (pantalla == MENU || cuadro == CUADRO_CONFIRMAR)
        assert(texturas > 8);
    if (pantalla == MENU && cuadro == 200) {
        assert(letras > 0);     /* el mensaje del guía */
        fin();
    }
}

/* ---- Un guion en texto: el de las herramientas y el de las opciones ---- */

static struct {
    const char *guion, *carpeta;
    s32 desde, hasta, paso, con_bolas;
    PintaModo modo;
} orden;

static u32 botones_guion(void)
{
    static const struct { char letra; u32 boton; } LETRAS[] = {
        { 'S', PAD_START }, { 'X', PAD_CROSS }, { 'T', PAD_TRIANGLE }, { 'U', PAD_UP }, { 'D', PAD_DOWN },
        { 'L', PAD_LEFT }, { 'R', PAD_RIGHT },
    };
    const char *p = orden.guion;
    char *q;
    u32 i;

    if (gAnotaCuadros == 0 && orden.con_bolas)
        gSaveData->unlockFlags |= 0x7F;
    while (*p >= '0' && *p <= '9') {
        s32 en = strtol(p, &q, 10);

        for (i = 0; i < sizeof LETRAS / sizeof LETRAS[0]; i++)
            if (LETRAS[i].letra == *q && en == gAnotaCuadros + 1)
                return LETRAS[i].boton;
        p = *q != 0 && q[1] == ',' ? q + 2 : q + (*q != 0);
    }
    return 0;
}

/* Las tablas de anclajes, en cada cuadro del título y del menú: nada se queda sin decidir, lo que en el original está fuera de la
 * pantalla lo está también en la PSP, y los fondos y la ventana van de lado a lado por mucho que se muevan. Lo de fuera, menos
 * los guías, que al irse cruzan la pantalla hasta el lado contrario mientras se funde a negro. El anillo se mueve de una pieza. */
static u32 botones_anclajes(void)
{
    if (gAnotaCuadros == 0)
        gSaveData->unlockFlags |= 0x7F;
    if (pantalla == TITULO)         /* con la presentación entera */
        return cuadro == 900 ? PAD_START : cuadro == 960 || cuadro == 980 ? PAD_UP : cuadro == 1000 ? PAD_CROSS : 0;
    if (cuadro == 900)
        return PAD_CROSS;
    return cuadro >= 100 && cuadro < 800 && cuadro % 25 == 0 ? (cuadro < 450 ? PAD_DOWN : PAD_UP) : 0;
}

static u32 vistos;      /* un bit por anclaje */

static void comprobar_anclajes(void)
{
    static const char *const ANCHOS[] = { "mc_kumo_1", "mc_kumo_2", "mc_bg_cloud", "mc_bg_cloud_a", "mc_bg_road", "MsgWin" };
    enum { N_ANCHOS = sizeof ANCHOS / sizeof ANCHOS[0] };
    const Lienzo l = { REC_ANCHO, REC_ALTO, NULL, NULL };
    /* dónde estaba cada dibujo en el cuadro anterior. Una ventana de elección que está entrando asoma antes que en el original, porque
     * va a un sitio más centrado; aparcada, no puede verse */
    static f32 antes[2048];
    f32 izq[N_ANCHOS], der[N_ANCHOS];
    s32 i, j, k, n, quieto;

    for (j = 0; j < N_ANCHOS; j++) {
        izq[j] = 1e9f;
        der[j] = -1e9f;
    }
    for (i = 0; i < gAnotaN; i++) {
        const Anota *a = &gAnota[i];
        f32 x0 = 1e9f, x1 = -1e9f, px0 = 1e9f, px1 = -1e9f;
        DibVert v[REC_PIEZAS][4];
        s32 c[4];

        if (a->tipo == ANOTA_VELO)
            continue;
        vistos |= 1u << a->anclaje;
        if (pantalla != OPCIONES && a->clip != NULL && (strncmp(a->clip, "mc_menu_plate_", 14) == 0 || strcmp(a->clip, "mc_menu_yajirusi") == 0))
            assert(a->anclaje == (pantalla == MENU ? ANC_IZQUIERDA : ANC_REPARTIR));
        /* la consola de Controller: bordes.c la pone píxel a píxel, contando desde el centro */
        if (a->anclaje == ANC_CENTRO && a->tipo == ANOTA_TEXTURA && a->pix == gBordesConsola && gBordesConsola != NULL)
            continue;
        if (a->anclaje == ANC_CENTRO && pantalla != LOGOTIPO) {
            fprintf(stderr, "cuadro %d: %s no esta en la tabla\n", gAnotaCuadros, a->clip != NULL ? a->clip : "(sin clip)");
            abort();
        }
        n = Pintor_Colocar(&l, PINTA_PSP, a, v, c);
        for (k = 0; k < 4 * n; k++) {
            px0 = fminf(px0, v[k / 4][k % 4].x);
            px1 = fmaxf(px1, v[k / 4][k % 4].x);
        }
        for (k = 0; k < 4; k++) {
            x0 = fminf(x0, a->v[k].x);
            x1 = fmaxf(x1, a->v[k].x);
        }
        /* una banda que en el original corta el borde derecho, aquí también */
        if (a->anclaje == ANC_BANDA && x1 - x0 >= 400 && x1 >= DIB_ANCHO)
            assert(px1 >= REC_ANCHO - 0.01f);
        assert(i < 2048);
        quieto = antes[i] == x0;
        antes[i] = x0;
        if (a->anclaje == ANC_MEDIO && !quieto)
            continue;
        if ((x1 <= 0 && px1 > 0.01f && a->anclaje != ANC_DERECHA) || (x0 >= DIB_ANCHO && px0 < REC_ANCHO - 0.01f)) {
            fprintf(stderr, "cuadro %d: %s se ve de %g a %g, y en el original esta fuera (%g a %g)\n", gAnotaCuadros, a->clip,
                    px0, px1, x0, x1);
            abort();
        }
        for (j = 0; j < N_ANCHOS; j++)
            if (a->clip != NULL && strcmp(a->clip, ANCHOS[j]) == 0) {
                izq[j] = fminf(izq[j], px0);
                der[j] = fmaxf(der[j], px1);
            }
    }
    for (j = 0; j < N_ANCHOS; j++)
        if (der[j] > izq[j] && (izq[j] > 0.01f || der[j] < REC_ANCHO - 0.01f)) {
            fprintf(stderr, "cuadro %d: %s solo llega de %g a %g\n", gAnotaCuadros, ANCHOS[j], izq[j], der[j]);
            abort();
        }
}

static void anclajes(void)
{
    if (visitas[MENU] == 0 || gProgress->mode == 4)
        comprobar_anclajes();
    else if (gMainMenu == NULL) {       /* ha entrado en Dragon History */
        /* se han usado todos menos los de las opciones, el de los retratos de Duel y el centro */
        assert(vistos == ((1u << ANC_MEDIO) - 1) - (1u << ANC_CENTRO) - (1u << ANC_LLENAR_ARRIBA));
        fin();
    }
}

/* Las opciones, pasando por todas las páginas y ventanas (GUION_OPCIONES), y las preguntas al salir. */
#define GUION_OPCIONES "100D,130X,200X,240R,280X,320D,350X,390T,440T,500D,530X,600X,650T,700D,730X,770R,800T,850D,880X,900D,910D," \
    "920D,930D,940D,950D,960D,970T,1050T,1100D,1130X,1200X,1260D,1300R,1340X,1400T,1450U,1500T,1560T,1650T,1700T,1850X"
static u32 botones_opciones(void)
{
    orden.guion = GUION_OPCIONES;
    return botones_guion();
}

/* El centro, en la PSP, de lo primero que dibuja un clip. */
static f32 centro_psp(const char *clip)
{
    const Lienzo l = { REC_ANCHO, REC_ALTO, NULL, NULL };
    DibVert v[REC_PIEZAS][4];
    s32 c[4], i;

    for (i = 0; i < gAnotaN; i++)
        if (gAnota[i].clip != NULL && strcmp(gAnota[i].clip, clip) == 0) {
            Pintor_Colocar(&l, PINTA_PSP, &gAnota[i], v, c);
            return (v[0][0].x + v[0][3].x) / 2;
        }
    fprintf(stderr, "no se dibuja %s\n", clip);
    abort();
}

static void anclajes_opciones(void)
{
    static s32 dialogo;
    s32 i;

    comprobar_anclajes();
    /* la marca del volumen guardado, encima de su número: no está siempre en el mismo sitio, como lo demás de la ventana */
    if (gAnotaCuadros == 1)
        gSaveData->bgmVolume = 1;
    if (gAnotaCuadros == 795) {
        assert(gOption->state == OPT_ITEM_VOLUME && gOption->bgmVolume == 1 && gOption->seVolume == 9);
        assert(fabsf(centro_psp("mc_vol_now_bgm") - centro_psp("mc_vol_plate_bgm_1")) < 12);       /* entre dos números hay 25 */
        assert(fabsf(centro_psp("mc_vol_now_se") - centro_psp("mc_vol_plate_se_9")) < 12);
    }
    for (i = 0; i < gAnotaN; i++)
        dialogo += gAnota[i].clip != NULL && strcmp(gAnota[i].clip, "Dialog") == 0;
    if (gAnotaCuadros == 1950) {
        assert(pantalla == OPCIONES && dialogo > 1000);
        assert(vistos & 1u << ANC_BANDA && vistos & 1u << ANC_PLACA && vistos & 1u << ANC_MEDIO);
        fin();
    }
}

/* Los saltos de la película apuntan los movimientos en vez de hacerlos todos (gfxm_c.c): cada dibujo de cada cuadro tiene que ser el
 * mismo que haciéndolos, como el original. Se dibuja todo dos veces, en dos procesos, y se comparan las sumas de cada cuadro. */
extern s32 gFlashSaltoLento, gFlashSaltados;
#define SALTOS_CUADROS 1950
static s32 sSaltosTubo = -1;

static void saltos_iguales(void)
{
    static s32 tubo[2];
    static pid_t hijo;
    u32 suma = 2166136261u, otra;
    s32 i, k;

    if (gAnotaCuadros == 1) {
        assert(pipe(tubo) == 0);
        hijo = fork();                  /* hasta aquí no ha habido ningún salto */
        assert(hijo >= 0);
        gFlashSaltoLento = hijo == 0;
        gFlashSaltados = 0;
        sSaltosTubo = tubo[hijo == 0];
        close(tubo[hijo != 0]);
    }
    for (i = 0; i < gAnotaN; i++) {
        const Anota *a = &gAnota[i];
        const u8 *b[2] = { (const u8 *)a->v, (const u8 *)a->rgba };
        const size_t n[2] = { sizeof a->v, sizeof a->rgba };
        size_t j;

        for (k = 0; k < 2; k++)
            for (j = 0; j < n[k]; j++)
                suma = (suma ^ b[k][j]) * 16777619u;
        suma = (suma ^ a->flags ^ (u32)a->pix) * 16777619u;
    }
    if (gFlashSaltoLento) {
        assert(write(sSaltosTubo, &suma, sizeof suma) == sizeof suma);
    } else {
        assert(read(sSaltosTubo, &otra, sizeof otra) == sizeof otra);
        if (suma != otra) {
            fprintf(stderr, "cuadro %d: los dibujos no son los mismos (%d)\n", gAnotaCuadros, gAnotaN);
            abort();
        }
    }
    if (gAnotaCuadros == SALTOS_CUADROS) {
        /* que de verdad se haya ido por un camino en un proceso y por el otro en el otro */
        assert(gFlashSaltoLento ? gFlashSaltados == 0 : gFlashSaltados > (pantalla == OPCIONES ? 3000 : 20));
        assert(gFlashSaltoLento || (waitpid(hijo, &i, 0) == hijo && i == 0));
        fin();
    }
}

/* El arranque: el aviso de la tarjeta, los seis logotipos, enteros y sobre blanco, y las preguntas de «New Game» en el título. */
static u32 botones_arranque(void)
{
    return pantalla == TITULO ? guion_titulo() : 0;
}

static void anclajes_arranque(void)
{
    s32 i, blanco = 0;

    comprobar_anclajes();
    for (i = 0; i < gAnotaN && pantalla == LOGOTIPO; i++) {
        blanco |= gAnota[i].tipo == ANOTA_PLANO && gAnota[i].anclaje == ANC_REPETIR && gAnota[i].v[3].x == DIB_ANCHO;
        assert(gAnota[i].tipo != ANOTA_TEXTURA || (blanco && gAnota[i].anclaje == ANC_CENTRO));
    }
    assert(pantalla != LOGOTIPO || blanco);
    if (visitas[MENU] == 1 && cuadro == 60) {
        assert(visitas[TARJETA] == 1 && visitas[LOGOTIPO] == 1 && visitas[TITULO] == 1);
        fin();
    }
}

/* El sonido con los datos del juego: las voces y los efectos del título, el saludo del guía, que al terminar deja paso a la
 * descripción de la opción, y la boca, que se mueve mientras habla. */
static u32 botones_suena(void)
{
    if (pantalla == TITULO)     /* con la presentación entera, que tiene su sonido */
        return cuadro == 1000 ? PAD_START : cuadro == 1100 ? PAD_CROSS : 0;
    return cuadro == 900 || cuadro == 920 ? PAD_DOWN : 0;
}

static void guardar_wav(void)
{
    u32 bytes = mezcladas * 4;
    const u32 cab[11] = { 0x46464952, 36 + bytes, 0x45564157, 0x20746D66, 16, 0x00020001, SONIDO_HZ, SONIDO_HZ * 4,
                          0x00100004, 0x61746164, bytes };

    if (wav == NULL)
        return;
    rewind(wav);
    assert(fwrite(cab, sizeof cab, 1, wav) == 1);
    fclose(wav);
    wav = NULL;
}

static void suena(void)
{
    static s32 saludo, cuadros_saludo, abierta, descripcion;

    if (pantalla != MENU)
        return;
    if (cuadro == 1)
        assert(anotado("Snd_PlaySe 2 55") >= 1 && anotado("Snd_PlaySe 2 56") == 1 && anotado("Snd_PlaySe 1 1") == 1);
    if (!descripcion && gMainMenu->voiceLine >= 0xC && gMainMenu->voiceLine < 0x10) {
        saludo = gMainMenu->voiceLine;
        cuadros_saludo++;
        abierta += LipSync_IsOpen();
        assert(cuadro < 500 && Voice_GetStat(0) != SONIDO_PARADO);
    } else if (!descripcion && saludo) {
        descripcion = cuadro;
        assert(gMainMenu->voiceLine == gMainMenu->guide + 0x10 && Voice_GetStat(0) == SONIDO_PREPARADO);
        /* el más corto de los cuatro saludos dura 2 s y el más largo 3 */
        assert(cuadros_saludo > 100 && cuadros_saludo < 200 && abierta > 20);
    }
    if (cuadro == 890)          /* la descripción más larga no llega a 7 s */
        assert(descripcion > 0 && Voice_GetStat(0) == SONIDO_TERMINADO && !LipSync_IsOpen());
    if (cuadro == 925)
        assert(Voice_GetStat(0) == SONIDO_SONANDO && anotado("Snd_PlaySe 1 0") == 2);
    if (cuadro == (wav != NULL ? 9000 : 1000)) {
        Sonido_Anotar();
        assert(strstr(registro, "sonido: a") == NULL && strstr(registro, "huecos 0\n") != NULL);
        guardar_wav();
        fin();
    }
}

/* ---- Herramientas: lo mismo que los escenarios, para mirar en vez de comprobar ---- */

static void pintar(void)
{
    static Lienzo *l;
    char ruta[512];

    if (gAnotaCuadros >= orden.desde && (gAnotaCuadros - orden.desde) % orden.paso == 0) {
        if (l == NULL)
            l = Pintor_Crear(orden.modo);
        Pintor_Cuadro(l, orden.modo);
        snprintf(ruta, sizeof ruta, "%s/%05d.ppm", orden.carpeta, gAnotaCuadros);
        Pintor_Guardar(l, ruta);
    }
    if (gAnotaCuadros >= orden.hasta)
        fin();
}

static void listar_dibujos(void)
{
    if (gAnotaCuadros < orden.desde)
        return;
    Pintor_Listar();
    fin();
}

static void listar_estado(void)
{
    /* MFlash.unk14[3] es la línea de tiempo principal, y su cuarta palabra, el cuadro (FlashTl, sys/gfxm_c.h) */
    const MFlash *f = pantalla == TITULO ? &gTitle->flash[0] : pantalla == MENU ? &gMainMenu->flash[0] : &gOption->flash[0];
    s32 pelicula = ((s32 *)f->unk14[3])[3];

    if (pantalla == OPCIONES)
        printf("%d opciones pelicula %d pagina %d fila %d estado %d linea %d\n", gAnotaCuadros, pelicula, gOption->page, gOption->cursor,
               gOption->state, gOption->voiceLine);
    else if (pantalla == TITULO)
        printf("%d titulo pelicula %d estado %d nube %.2f\n", gAnotaCuadros, pelicula, gTitle->state, gTitle->cloud[0]);
    else
        printf("%d menu pelicula %d opcion %d guia %d linea %d nube %.2f\n", gAnotaCuadros, pelicula, opcion(), gMainMenu->guide,
               gMainMenu->voiceLine, gMainMenu->cloud[0]);
    if (gAnotaCuadros >= orden.hasta)
        fin();
}

/* Lo que ocupa cada clip de primer nivel, del primer cuadro en que se ve al último, y cuando la pantalla está quieta. */
#define CLIPS_MAX 160
typedef struct {
    char nombre[64];
    f32 todo[4], quieto[4];
    s32 dibujos, primero, ultimo;
} ClipVisto;

static void ampliar(f32 r[4], const DibVert v[4])
{
    s32 i;

    for (i = 0; i < 4; i++) {
        r[0] = v[i].x < r[0] ? v[i].x : r[0];
        r[1] = v[i].y < r[1] ? v[i].y : r[1];
        r[2] = v[i].x > r[2] ? v[i].x : r[2];
        r[3] = v[i].y > r[3] ? v[i].y : r[3];
    }
}

static void vaciar_rect(f32 r[4])
{
    r[0] = r[1] = 1e9f;
    r[2] = r[3] = -1e9f;
}

static void listar_clips(void)
{
    static const char *const PANTALLA[PANTALLAS] = { "", "titulo", "menu principal", "opciones", "comprobar la tarjeta", "logotipos" };
    static ClipVisto vistos[PANTALLAS][CLIPS_MAX];
    static s32 n[PANTALLAS];
    /* con el menú del título abierto y ya parado, y con el menú principal parado */
    s32 quieto = cuadro == (pantalla == TITULO ? CUADRO_CONFIRMAR - 1 : 200);
    s32 i, j, p;

    for (i = 0; i < gAnotaN; i++) {
        const char *nombre = gAnota[i].clip != NULL ? gAnota[i].clip : gAnota[i].tipo == ANOTA_LETRA ? "(texto en cola)"
                             : gAnota[i].tipo == ANOTA_VELO ? "(velo)" : "(sin clip)";
        ClipVisto *c;

        for (j = 0; j < n[pantalla] && strcmp(vistos[pantalla][j].nombre, nombre) != 0; j++)
            ;
        c = &vistos[pantalla][j];
        if (j == n[pantalla]) {
            assert(j < CLIPS_MAX);
            n[pantalla]++;
            snprintf(c->nombre, sizeof c->nombre, "%s", nombre);
            vaciar_rect(c->todo);
            vaciar_rect(c->quieto);
            c->primero = cuadro;
        }
        ampliar(c->todo, gAnota[i].v);
        if (quieto)
            ampliar(c->quieto, gAnota[i].v);
        c->dibujos++;
        c->ultimo = cuadro;
    }
    if (orden.hasta > 0 ? gAnotaCuadros < orden.hasta : visitas[MENU] < 2 || cuadro != 60)
        return;
    for (p = TITULO; p < PANTALLAS; p++) {
        if (n[p] > 0)
            printf("== %s\n%-28s %-31s %-31s %s\n", PANTALLA[p], "clip",
               "en reposo: x0 x1 y0 y1", "en movimiento: x0 x1 y0 y1", "cuadros");
        for (i = 0; i < n[p]; i++) {
            const ClipVisto *c = &vistos[p][i];

            printf("%-28s ", c->nombre);
            if (c->quieto[0] <= c->quieto[2])
                printf("%7.1f %7.1f %7.1f %7.1f ", c->quieto[0], c->quieto[2], c->quieto[1], c->quieto[3]);
            else
                printf("%-31s ", "   no se ve");
            printf("%7.1f %7.1f %7.1f %7.1f  %d a %d\n", c->todo[0], c->todo[2], c->todo[1], c->todo[3], c->primero, c->ultimo);
        }
    }
    fin();
}

/* Título entero, y en el menú, una vuelta de cursor, otra del anillo y la salida. */
static u32 botones_clips(void)
{
    if (pantalla == TITULO)
        return guion_titulo();
    if (cuadro == 640)
        return PAD_CROSS;
    return cuadro >= 210 && cuadro < 520 && cuadro % 30 == 0 ? (cuadro < 420 ? PAD_DOWN : PAD_UP) : 0;
}

static const Escenario CLIPS = { "--clips", 1, botones_clips, listar_clips };
static Escenario herramienta = { "herramienta", 1, botones_guion, NULL };

static const Escenario ESCENARIOS[] = {
    { "titulo_sin_tocar", 1, nada, titulo_sin_tocar },
    { "titulo_a_menu", 1, botones_titulo_a_menu, titulo_a_menu },
    { "menu_recorre_anillo", 4, botones_anillo, menu_recorre_anillo },
    { "menu_cancelar", 4, botones_cancelar, menu_cancelar },
    { "modo_sin_portar", 3, botones_confirmar, modo_sin_portar },
    { "sin_fugas", 1, botones_ida_y_vuelta, sin_fugas },
    { "dibuja_algo", 1, botones_titulo_a_menu, dibuja_algo },
    { "suena", 1, botones_suena, suena },
    { "anclajes", 1, botones_anclajes, anclajes },
    { "anclajes_opciones", 62, botones_opciones, anclajes_opciones },
    { "anclajes_arranque", 0, botones_arranque, anclajes_arranque },
    { "saltos_iguales", 62, botones_opciones, saltos_iguales },
    { "saltos_iguales_menu", 1, botones_clips, saltos_iguales },
};
#define N_ESCENARIOS ((s32)(sizeof ESCENARIOS / sizeof ESCENARIOS[0]))

/* ---- Lo que llama el juego ---- */

/* Es lo primero de cada cuadro, con la pantalla ya iniciada: aquí se ve si es otra. Del menú se puede volver al menú:
 * se nota en que ya no está la marca de haber elegido. */
u32 Mando_LeerBotones(void)
{
    static s32 elegido_antes;
    Pantalla ahora = gTitle != NULL ? TITULO : gOption != NULL ? OPCIONES : gBootCard != NULL ? TARJETA : gLogo != NULL ? LOGOTIPO
                     : gMainMenu != NULL ? MENU : NINGUNA;
    s32 elegido;

    assert((gTitle != NULL) + (gMainMenu != NULL) + (gOption != NULL) + (gBootCard != NULL) + (gLogo != NULL) <= 1);
    elegido = ahora == TITULO ? gTitle->flags & TITLE_CHOSEN : ahora == MENU ? gMainMenu->flags & MAINMENU_CHOSEN : 0;
    if (ahora != pantalla || (elegido_antes && !elegido)) {
        /* la pantalla anterior liberó sus texturas: antes tuvo que esperar a que se acabara de dibujar */
        assert(!gAnotaEnviado);
        pantalla = ahora;
        visitas[ahora]++;
        cuadro = 0;
    }
    elegido_antes = elegido;
    cuadro++;
    return actual->botones();
}

/* El altavoz y el lector, al paso de los cuadros: 60000 / 1001 por segundo. */
static void sonar_cuadro(void)
{
    static s16 bloque[2 * SONIDO_BLOQUE];

    while (mezcladas < (s64)gAnotaCuadros * SONIDO_HZ * 1001 / 60000) {
        Sonido_Leer();
        Sonido_Leer();
        Sonido_Mezclar(bloque, SONIDO_BLOQUE);
        if (wav != NULL)
            assert(fwrite(bloque, sizeof bloque, 1, wav) == 1);
        mezcladas += SONIDO_BLOQUE;
    }
}

void Anota_CuadroTerminado(void)
{
    sonar_cuadro();
    if (gAnotaCuadros > 20000) {     /* el más largo, sin_fugas, no llega a 15000 */
        fprintf(stderr, "%s: no acaba (pantalla %d, visita %d)\n", actual->nombre, pantalla, visitas[pantalla]);
        exit(1);
    }
    actual->tras_cuadro();
}

static void ejecutar(const Escenario *e, const char *datos)
{
    actual = e;
    if (e != &herramienta)
        alarm(120);     /* por si algo se queda en un bucle sin dibujar */
    Juego_Iniciar(datos);
    assert(gProgress->mode == 1 && gProgress->baseFile == 0x1C1);
    if (e->modo != 0) {
        gProgress->mode = e->modo;
        gProgress->flags &= ~MPROG_FIRST_RUN;   /* el primer arranque es de prueba_flujo */
    }
    if (e->botones == botones_suena || e->botones == botones_anclajes || orden.con_bolas)
        gProgress->flags |= MPROG_SAVE_LOADED;  /* con partida, para salir por «Continue» sin preguntas */
    Progress_Main(0);
    while (e->tras_cuadro == titulo_sin_tocar && Battle_GetMode() == BTL_MODE_DEMO) {      /* como pelear() y main() sin el combate */
        sDemos++;
        Progress_Main(0);
    }
    fprintf(stderr, "%s: Progress_Main ha vuelto\n", e->nombre);
    exit(1);
}

int main(int argc, char **argv)
{
    char datos[512];
    pid_t hijos[N_ESCENARIOS];
    const char *barra = strrchr(argv[0], '/');
    s32 i, estado, bien = 0;

    /* el ejecutable está en Logic/salida/pc/ */
    snprintf(datos, sizeof datos, "%.*s/../../../BT3Assets/psp/assets/menu", barra ? (int)(barra - argv[0]) : 1,
             barra ? argv[0] : ".");
    if (argc == 2 && strcmp(argv[1], "--clips") == 0)
        ejecutar(&CLIPS, datos);
    if ((argc == 5 && (strcmp(argv[1], "--dibujos") == 0 || strcmp(argv[1], "--estado") == 0 || strcmp(argv[1], "--clips") == 0)) || (argc >= 8 && strcmp(argv[1], "--pinta") == 0)) {
        char **a = argv + (argc == 5 ? 2 : 3);

        herramienta.modo = atoi(a[0]);
        orden.con_bolas = strchr(a[0], 'b') != NULL;
        orden.guion = a[1];
        orden.desde = orden.hasta = atoi(a[2]);
        orden.paso = 1;
        orden.modo = PINTA_PSP;
        herramienta.tras_cuadro = strcmp(argv[1], "--estado") == 0 ? listar_estado
                                  : strcmp(argv[1], "--clips") == 0 ? listar_clips : listar_dibujos;
        if (argc > 5) {
            orden.carpeta = argv[2];
            orden.hasta = atoi(a[3]);
            orden.paso = atoi(a[4]);
            orden.modo = argc > 8 && strcmp(argv[8], "original") == 0 ? PINTA_ORIGINAL : PINTA_PSP;
            herramienta.tras_cuadro = pintar;
        }
        ejecutar(&herramienta, datos);
    }
    if (argc > 2) {
        static const u8 hueco[44];

        wav = fopen(argv[2], "wb");
        setvbuf(stdout, NULL, _IOLBF, 0);
        assert(wav != NULL && fwrite(hueco, sizeof hueco, 1, wav) == 1);
    }
    if (argc > 1) {
        for (i = 0; i < N_ESCENARIOS; i++)
            if (strcmp(argv[1], ESCENARIOS[i].nombre) == 0)
                ejecutar(&ESCENARIOS[i], datos);
        fprintf(stderr, "no hay un escenario %s\n", argv[1]);
        return 2;
    }
    for (i = 0; i < N_ESCENARIOS; i++) {
        hijos[i] = fork();
        assert(hijos[i] >= 0);
        if (hijos[i] == 0)
            ejecutar(&ESCENARIOS[i], datos);
    }
    for (i = 0; i < N_ESCENARIOS; i++) {
        assert(waitpid(hijos[i], &estado, 0) == hijos[i]);
        if (WIFEXITED(estado) && WEXITSTATUS(estado) == 0)
            bien++;
        else
            fprintf(stderr, "FALLA %s (estado 0x%X)\n", ESCENARIOS[i].nombre, estado);
    }
    if (bien != N_ESCENARIOS)
        return 1;
    printf("%d pruebas OK\n", bien);
    return 0;
}
