/* Pruebas del guardado dentro del juego: el primer arranque, el título y los flujos de sys/mcflow_a.c, con guiones de botones y el
 * guardado de PC. Cada escenario va en su propio proceso y con su propia carpeta, y se ejecutan a la vez.
 * Uso: prueba_flujo [escenario] */
#define _GNU_SOURCE
#include <assert.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/wait.h>
#include <unistd.h>

#include "../../comun/traspaso.h"
#include "../../psp/consola.h"
#include "../../psp/guardado.h"
#include "../../psp/programa.h"
#include "../../psp/respaldo.h"
#include "../../psp/retorno.h"
#include "../dib_anota.h"
#include "guion.h"
#include "menu/menu_i.h"
#include "sys/pad.h"
#include "sys/save.h"

/* sys/mcflow_a.h choca con menu_a.h: solo lo que se mira */
typedef struct {
    s32 a[8];
    s32 mode, state, choice, timer, msg;
} FlujoVisto;
extern FlujoVisto *gMcFlow;
s32 Dialog_IsOpen(void);
void Dialog_SetCursor(s32 cursor);
s32 Heap_GetFreeSize(void);
u32 Heap_GetLargestFree(void);
s32 McCard_Checksum(u32 *buf, s32 size, s32 write);

static char carpeta[64], ruta_partida[96];
static SaveData guardada;       /* la que hay en la carpeta antes de empezar */

void Registro(const char *formato, ...)
{
    (void)formato;
}

void Error_Archivo(const char *nombre)
{
    fprintf(stderr, "Error_Archivo: %s\n", nombre);
    exit(1);
}

/* ---- Archivos ---- */

static s32 leer_archivo(SaveData *s)
{
    FILE *f = fopen(ruta_partida, "rb");
    size_t n;

    if (f == NULL)
        return 0;
    n = fread(s, 1, sizeof *s, f);
    fclose(f);
    return n == sizeof *s;
}

static void escribir_archivo(const void *datos, size_t tam)
{
    FILE *f = fopen(ruta_partida, "wb");

    assert(f != NULL && fwrite(datos, 1, tam, f) == tam);
    fclose(f);
}

static s32 archivo_igual(void)
{
    static SaveData s;

    return leer_archivo(&s) && memcmp(&s, &guardada, sizeof s) == 0;
}

/* Una partida que no se confunde con una nueva, en gSaveData y en la carpeta. */
static void hay_partida(void)
{
    guardada = *gSaveData;
    guardada.money = 123456;
    guardada.bgmVolume = 4;
    guardada.soundMode = 1;
    McCard_Checksum((u32 *)&guardada, sizeof guardada, 1);
    assert(Partida_Valida(&guardada, sizeof guardada));
    escribir_archivo(&guardada, sizeof guardada);
}

/* ---- Lo que se ve ---- */

#define FLUJO (gMcFlow != NULL && gMcFlow->state != 0)
#define MENSAJE(n) (FLUJO && gMcFlow->msg == (n) && Dialog_IsOpen())
#define PREGUNTA(n) (MENSAJE(n) && gMcFlow->choice == 0)
/* Las preguntas empiezan en «No» */
#define DI_NO(n) ESPERA(PREGUNTA(n)); CUADROS(3); PULSA(PAD_CROSS)
#define DI_SI(n) ESPERA(PREGUNTA(n)); CUADROS(3); PULSA(PAD_LEFT); CUADROS(3); PULSA(PAD_CROSS)
#define ACEPTA(n) ESPERA(MENSAJE(n)); CUADROS(3); PULSA(PAD_CROSS)

#define TITULO_LISTO (gTitle != NULL && gTitle->state == 1 && (gTitle->flags & TITLE_STARTED))
#define MENU_TITULO (gTitle != NULL && gTitle->state == 2 && (gTitle->flash[0].flags & MFLASH_PAD) && !FLUJO)
#define ABRE_TITULO()                                                                  \
    ESPERA(gTitle != NULL);                                                            \
    ESPERA(TITULO_LISTO);                                                              \
    PULSA(PAD_START);                                                                  \
    ESPERA(MENU_TITULO);                                                               \
    CUADROS(30)
#define NUEVA_PARTIDA() ABRE_TITULO(); if (gTitle->cursor != 0) { PULSA(PAD_UP); } CUADROS(3); PULSA(PAD_CROSS)

static s32 logotipos, cuadros_logo, duracion[8];
static u64 fondos;

/* Cuenta los logotipos y lo que dura cada uno. */
static void contar_logotipos(void)
{
    static void *anterior;      /* la imagen: de un logotipo al siguiente no hay ningún cuadro sin él */

    if (gLogo != NULL && gLogo->pic != anterior) {
        cuadros_logo = 0;
        logotipos++;
    }
    if (gLogo != NULL) {
        duracion[logotipos - 1] = ++cuadros_logo;
        fondos |= gAnotaN > 0;
    }
    anterior = gLogo != NULL ? gLogo->pic : NULL;
}

/* ---- Escenarios ---- */

static s32 visto_aviso;

static u32 primer_arranque(void)
{
    if (gMcFlow != NULL && gMcFlow->mode == 2 && gMcFlow->msg == 5)
        visto_aviso = 1;
    assert(gTitle == NULL || (visto_aviso && logotipos == 6));
    GUION;
    assert(gProgress->flags & MPROG_FIRST_RUN);
    ESPERA(gBootCard != NULL);
    ESPERA(gLogo != NULL);
    assert(gBootCard == NULL && visto_aviso);
    ABRE_TITULO();
    assert(gTitle->itemCount == 1 && gTitle->cursor == 0);
    assert(!(gProgress->flags & (MPROG_FIRST_RUN | MPROG_SAVE_LOADED | MPROG_NO_SAVE)));
    assert(logotipos == 6 && fondos);
    assert(access(ruta_partida, F_OK) != 0);        /* mirar no crea nada */
    FIN_GUION;
}

static u32 arranque_con_partida(void)
{
    GUION;
    ESPERA(FLUJO && gMcFlow->msg == 0x15);          /* «Load successful» */
    ABRE_TITULO();
    assert(memcmp(gSaveData, &guardada, sizeof guardada) == 0);
    assert(gProgress->flags & MPROG_SAVE_LOADED);
    assert(gTitle->itemCount == 2 && gTitle->cursor == 1);
    PULSA(PAD_CROSS);                               /* Continue */
    ESPERA(gMainMenu != NULL);
    assert(memcmp(gSaveData, &guardada, sizeof guardada) == 0 && archivo_igual());
    FIN_GUION;
}

/* Los objetos iniciales son los que tienen el bit 1 (ITEM_INFO_INITIAL) en la tabla del archivo 4, leída aquí sin las estructuras del
 * juego. En el disco USA no lo tiene ninguno: una partida nueva empieza sin objetos. Para que se note que la tabla se lee de verdad,
 * dar_objetos() se lo pone a dos en la memoria. */
#define DADO_A 3
#define DADO_B 349

static void dar_objetos(void)
{
    u8 *tabla = (u8 *)gCommonRes->data[2] + 9728;

    tabla[DADO_A * 0x28 + 0x14] |= 2;
    tabla[DADO_B * 0x28 + 0x14] |= 2;
    gProgress->flags &= ~MPROG_FIRST_RUN;
}

static void comprobar_objetos(const SaveData *s, const char *datos)
{
    static u8 b[23744];
    char ruta[600];
    FILE *f;
    u32 seccion, tabla, marcas;
    s32 i, dados = 0;

    snprintf(ruta, sizeof ruta, "%s/a0004.bin", datos);
    f = fopen(ruta, "rb");
    assert(f != NULL && fread(b, 1, sizeof b, f) == sizeof b);
    fclose(f);
    memcpy(&seccion, b + 8, 4);     /* la palabra 2: la sección de los objetos */
    tabla = seccion & ~3u;
    for (i = 0; i < SAVE_ITEM_COUNT; i++) {
        memcpy(&marcas, b + tabla + i * 0x28 + 0x14, 4);
        assert((marcas & 2) == 0);
        assert(((s->item[i] & 1) != 0) == (i == DADO_A || i == DADO_B));
        dados += s->item[i] & 1;
    }
    assert(dados == 2);
}

static char datos_juego[512];

static u32 partida_nueva_guarda(void)
{
    static SaveData s;

    GUION;
    gSaveData->money = 777;                         /* lo que hubiera en memoria no pasa a la nueva */
    NUEVA_PARTIDA();
    DI_SI(9);                                       /* «create a save file?» */
    ESPERA(FLUJO && gMcFlow->msg == 0x11);          /* «Save successful» */
    ESPERA(gMainMenu != NULL);
    assert(leer_archivo(&s) && Partida_Valida(&s, sizeof s));
    assert(s.money == 0 && s.bgmVolume == 9 && s.key[0][0] == 2);
    comprobar_objetos(&s, datos_juego);
    assert(memcmp(&s, gSaveData, sizeof s) == 0);
    assert(gProgress->flags & MPROG_SAVE_LOADED);
    FIN_GUION;
}

static u32 nueva_sobre_otra(void)
{
    GUION;
    NUEVA_PARTIDA();
    DI_SI(3);                                       /* «current settings will be lost» */
    DI_SI(9);
    DI_NO(0xE);                                     /* «already exists. Overwrite?» */
    DI_NO(8);                                       /* «start without saving?» */
    ESPERA(MENU_TITULO);
    CUADROS(60);
    assert(gTitle != NULL && gMainMenu == NULL && archivo_igual());
    assert(memcmp(gSaveData, &guardada, sizeof guardada) == 0);
    /* y ahora que sí */
    PULSA(PAD_CROSS);
    DI_SI(3);
    DI_SI(9);
    DI_SI(0xE);
    ESPERA(gMainMenu != NULL);
    assert(!archivo_igual() && gSaveData->money == 0);
    FIN_GUION;
}

static u32 danada_al_arrancar(void)
{
    GUION;
    ACEPTA(0x1E);                                   /* «Data may be corrupt» */
    DI_SI(0x17);                                    /* «Exit loading?» */
    ABRE_TITULO();
    assert(gTitle->itemCount == 1);
    assert(!(gProgress->flags & MPROG_SAVE_LOADED));
    assert(archivo_igual());                        /* sigue como estaba: nada se borra sin preguntar */
    CUADROS(3);
    PULSA(PAD_CROSS);
    DI_NO(9);
    DI_SI(8);
    ESPERA(gMainMenu != NULL);
    assert(archivo_igual());
    FIN_GUION;
}

static u32 llena_al_guardar(void)
{
    GUION;
    GuardadoPc_Fallar(0, GUA_LLENA, 0);
    NUEVA_PARTIDA();
    DI_SI(9);
    ACEPTA(0x1F);                                   /* «Not enough free space» */
    DI_NO(8);
    ESPERA(MENU_TITULO);
    assert(access(ruta_partida, F_OK) != 0);
    /* hay sitio y una partida, y se llena al escribir encima */
    GuardadoPc_Fallar(0, GUA_BIEN, 0);
    hay_partida();
    GuardadoPc_Fallar(GUA_ESCRIBIR, GUA_LLENA, 20);
    CUADROS(30);
    PULSA(PAD_CROSS);
    DI_SI(9);
    DI_SI(0xE);
    ACEPTA(0x12);                                   /* «Save failed» */
    DI_NO(8);
    ESPERA(MENU_TITULO);
    assert(archivo_igual());
    FIN_GUION;
}

static u32 sin_tarjeta(void)
{
    GUION;
    ESPERA(MENSAJE(6));                             /* «No Memory Stick inserted» */
    CUADROS(300);
    assert(MENSAJE(6) && gLogo == NULL);
    GuardadoPc_Fallar(0, GUA_BIEN, 0);              /* vuelve, y con ella la partida */
    ESPERA(FLUJO && gMcFlow->msg == 0x15);
    ABRE_TITULO();
    assert(gTitle->itemCount == 2 && memcmp(gSaveData, &guardada, sizeof guardada) == 0);
    /* y si falta al guardar: aviso, y se puede repetir */
    GuardadoPc_Fallar(0, GUA_SIN_TARJETA, 0);
    PULSA(PAD_UP);
    CUADROS(3);
    PULSA(PAD_CROSS);
    DI_SI(3);
    DI_SI(9);
    ACEPTA(0x1C);
    GuardadoPc_Fallar(0, GUA_BIEN, 0);
    DI_NO(8);
    ESPERA(MENU_TITULO);
    CUADROS(30);
    PULSA(PAD_CROSS);
    DI_SI(3);
    DI_SI(9);
    DI_SI(0xE);
    ESPERA(gMainMenu != NULL);
    assert(!archivo_igual() && gSaveData->money == 0);
    FIN_GUION;
}

/* Traspaso y tarjeta distintos: manda el traspaso, y la tarjeta ni se toca. */
static Traspaso t;
static u32 vuelta_de_combate(void)
{
    assert(gBootCard == NULL && gLogo == NULL && gTitle == NULL);
    GUION;
    ESPERA(gMainMenu != NULL);
    CUADROS(200);
    assert(memcmp(gSaveData, t.partida, sizeof t.partida) == 0 && gSaveData->money == 999);
    assert(!(gProgress->flags & MPROG_FIRST_RUN) && archivo_igual());
    FIN_GUION;
}

static void hacer_vuelta(void)
{
    char ruta[96];
    MenuProgress *p = (MenuProgress *)t.progreso;
    SaveData *s = (SaveData *)t.partida;

    memcpy(p, gProgress, sizeof t.progreso);        /* con MPROG_FIRST_RUN: aunque lo trajera, no vale */
    p->mode = 13;
    p->flags |= MPROG_SAVE_LOADED;
    *s = guardada;
    s->money = 999;
    ((s32 *)t.resultado)[0] = 8;
    ((s32 *)t.resultado)[1] = 8;
    t.sentido = TR_A_MENU;
    t.azar_indice = 624;
    snprintf(ruta, sizeof ruta, "%s/traspaso.bin", carpeta);
    assert(Traspaso_Escribir(ruta, &t) == TR_OK && Retorno_Cargar(ruta) == 1);
}

/* START en cada uno: los cinco primeros se acortan, el último no. Sin tocar nada duran 60 de entrada, 122 y 60 de salida. */
static u32 saltar_logotipos(void)
{
    static s32 i;

    GUION;
    for (i = 1; i <= 6; i++) {
        ESPERA(logotipos == i && cuadros_logo > 70);
        PULSA(i & 1 ? PAD_START : PAD_CROSS);
    }
    ESPERA(gTitle != NULL);
    for (i = 0; i < 5; i++)
        assert(duracion[i] < 110);
    assert(duracion[5] > 235 && logotipos == 6);
    FIN_GUION;
}

static u32 sin_fugas(void)
{
    static s32 i, libre[2];
    static u32 mayor[2];

    GUION;
    for (i = 0; i <= 20; i++) {
        ABRE_TITULO();
        if (i == 1) {                               /* la primera vez aún no están los búferes que se quedan */
            libre[0] = Heap_GetFreeSize();
            mayor[0] = Heap_GetLargestFree();
        }
        if (i > 1)
            assert(Heap_GetFreeSize() == libre[0] && Heap_GetLargestFree() == mayor[0]);
        PULSA(PAD_UP);
        CUADROS(3);
        PULSA(PAD_CROSS);                           /* New Game, y guardar encima */
        DI_SI(3);
        DI_SI(9);
        DI_SI(0xE);
        ESPERA(gMainMenu != NULL && (gMainMenu->flash[0].flags & MFLASH_PAD));
        CUADROS(30);
        if (i == 1) {
            libre[1] = Heap_GetFreeSize();
            mayor[1] = Heap_GetLargestFree();
        }
        if (i > 1)
            assert(Heap_GetFreeSize() == libre[1] && Heap_GetLargestFree() == mayor[1]);
        PULSA(PAD_TRIANGLE);
        ESPERA(gMainMenu == NULL);
    }
    FIN_GUION;
}

/* ---- Programa ---- */

/* Lo que se prepara antes de Progress_Main */
static void nada(void)
{
}

static void sin_primer_arranque(void)
{
    gProgress->flags &= ~MPROG_FIRST_RUN;
}

/* Como si el arranque la hubiera cargado */
static void ya_cargada(void)
{
    hay_partida();
    *gSaveData = guardada;
    gProgress->flags &= ~MPROG_FIRST_RUN;
    gProgress->flags |= MPROG_SAVE_LOADED;
}

static void estropeada(void)
{
    hay_partida();
    ((u8 *)&guardada)[0x2000] ^= 0xFF;
    escribir_archivo(&guardada, sizeof guardada);
}

static void con_la_tarjeta_fuera(void)
{
    hay_partida();
    GuardadoPc_Fallar(0, GUA_SIN_TARJETA, 0);
}

static void tras_un_combate(void)
{
    hay_partida();
    hacer_vuelta();
}

typedef struct {
    const char *nombre;
    void (*preparar)(void);
    u32 (*guion)(void);
} Escenario;

static const Escenario ESCENARIOS[] = {
    { "primer_arranque", nada, primer_arranque },
    { "arranque_con_partida", hay_partida, arranque_con_partida },
    { "partida_nueva_guarda", dar_objetos, partida_nueva_guarda },
    { "nueva_sobre_otra", ya_cargada, nueva_sobre_otra },
    { "danada_al_arrancar", estropeada, danada_al_arrancar },
    { "llena_al_guardar", sin_primer_arranque, llena_al_guardar },
    { "sin_tarjeta", con_la_tarjeta_fuera, sin_tarjeta },
    { "vuelta_de_combate", tras_un_combate, vuelta_de_combate },
    { "saltar_logotipos", nada, saltar_logotipos },
    { "sin_fugas", ya_cargada, sin_fugas },
};
#define N_ESCENARIOS ((s32)(sizeof ESCENARIOS / sizeof ESCENARIOS[0]))
static const Escenario *actual;

u32 Mando_LeerBotones(void)
{
    return actual->guion();
}

void Anota_CuadroTerminado(void)
{
    contar_logotipos();
}

static void ejecutar(const Escenario *e)
{
    actual = e;
    alarm(120);
    GuardadoPc_Carpeta(carpeta);
    Juego_Iniciar(datos_juego);
    e->preparar();
    Progress_Main(0);
    fprintf(stderr, "%s: Progress_Main ha vuelto\n", e->nombre);
    exit(1);
}

static void nombrar(pid_t quien)
{
    snprintf(carpeta, sizeof carpeta, "/tmp/bt3_flujo_%d", (int)quien);
    snprintf(ruta_partida, sizeof ruta_partida, "%s/PARTIDA.BIN", carpeta);
}

static void limpiar(pid_t quien)
{
    static const char *const RESTOS[] = { "PARTIDA.BIN", "partida.bak", "partida.bak.tmp", "traspaso.bin", "traspaso.malo", "." };
    char ruta[96];
    size_t i;

    nombrar(quien);
    for (i = 0; i < sizeof RESTOS / sizeof RESTOS[0]; i++) {
        snprintf(ruta, sizeof ruta, "%s/%s", carpeta, RESTOS[i]);
        if (i + 1 < sizeof RESTOS / sizeof RESTOS[0])
            unlink(ruta);
        else
            rmdir(carpeta);
    }
}

int main(int argc, char **argv)
{
    pid_t hijos[N_ESCENARIOS];
    const char *barra = strrchr(argv[0], '/');
    s32 i, estado, bien = 0, total = 0;

    snprintf(datos_juego, sizeof datos_juego, "%.*s/../../../BT3Assets/psp/assets/menu", barra ? (int)(barra - argv[0]) : 1,
             barra ? argv[0] : ".");
    for (i = 0; i < N_ESCENARIOS; i++) {
        hijos[i] = 0;
        if (argc > 1 && strcmp(argv[1], ESCENARIOS[i].nombre) != 0)
            continue;
        total++;
        hijos[i] = fork();
        assert(hijos[i] >= 0);
        if (hijos[i] == 0) {
            nombrar(getpid());
            assert(mkdir(carpeta, 0777) == 0);
            ejecutar(&ESCENARIOS[i]);
        }
    }
    for (i = 0; i < N_ESCENARIOS; i++) {
        if (hijos[i] == 0)
            continue;
        assert(waitpid(hijos[i], &estado, 0) == hijos[i]);
        limpiar(hijos[i]);
        if (WIFEXITED(estado) && WEXITSTATUS(estado) == 0)
            bien++;
        else
            fprintf(stderr, "FALLA %s (estado 0x%X)\n", ESCENARIOS[i].nombre, estado);
    }
    if (total == 0 || bien != total)
        return 1;
    printf("%d pruebas OK\n", bien);
    return 0;
}
