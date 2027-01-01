/* Recorre los menús. Sin argumentos, pulsa botones al azar en cada modo, con la partida nueva y con todo abierto, y comprueba que nada
 * se rompe: cada recorrido va en su propio proceso.
 *
 * Con argumentos, para mirar una pantalla: prueba_menus <modo> <carpeta> <guion> [todo]. En el guion, una letra por botón (U D L R; X
 * confirmar, T cancelar, C círculo, Q cuadrado, S START, l y r), un número son cuadros de espera, y P guarda la imagen de la PSP.
 * Con BT3_IDIOMA=<carpeta con data/idiomas/> y BT3_CUAL=<número> (idioma.h), en otro idioma. */
#define _GNU_SOURCE
#include <assert.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <sys/wait.h>
#include <unistd.h>

#include "../../psp/bordes.h"
#include "../../psp/consola.h"
#include "../../psp/guardado.h"
#include "../../psp/idioma.h"
#include "../../psp/mods.h"
#include "../../psp/programa.h"
#include "../../psp/simulado.h"
#include "../../psp/sonido.h"
#include "../dib_anota.h"
#include "../pintor.h"
#include "menu/menu_x.h"
#include "sys/pad.h"
#include "sys/save.h"

s32 Heap_GetFreeSize(void);

#define CUADROS_AZAR 6000

static const s32 MODOS[] = { 6, 13, 14, 17, 20, 24, 25, 28, 33, 38, 39, 40, 44, 45, 48, 53, 60, 70 };
#define N_MODOS ((s32)(sizeof MODOS / sizeof MODOS[0]))

static char carpeta[64], datos_juego[512];
#define N_VISTOS 80
static s32 *vistos;             /* por modo: si algún recorrido ha pasado por él. Lo comparten los procesos */
static const char *guion, *destino;
static s32 espera, foto, fotos, semilla, hablar;

void Registro(const char *formato, ...)
{
    va_list args;

    if (!hablar)
        return;
    va_start(args, formato);
    vprintf(formato, args);
    va_end(args);
    putchar('\n');
}

void Error_Archivo(const char *nombre)
{
    fprintf(stderr, "Error_Archivo: %s (modo %d)\n", nombre, gProgress->mode);
    exit(1);
}

u32 Mando_LeerBotones(void)
{
    static const char LETRAS[] = "UDLRXTCQSlr";
    static const u32 BOTONES[] = { PAD_UP, PAD_DOWN, PAD_LEFT, PAD_RIGHT, PAD_CROSS, PAD_TRIANGLE, PAD_CIRCLE, PAD_SQUARE,
                                   PAD_START, PAD_L1, PAD_R1 };
    static const char AZAR[] = "UDLRUDLRXXXXXXTCQSlr";
    const char *donde;

    if (espera > 0) {
        espera--;
        return 0;
    }
    if (guion == NULL) {
        espera = 2 + rand_r((unsigned *)&semilla) % 24;
        return BOTONES[strchr(LETRAS, AZAR[rand_r((unsigned *)&semilla) % 20]) - LETRAS];
    }
    while (*guion == ' ')
        guion++;
    if (*guion == 0)
        exit(0);
    if (*guion >= '0' && *guion <= '9') {
        espera = strtol(guion, (char **)&guion, 10) - 1;
        return 0;
    }
    if (*guion == 'P') {
        guion++;
        foto = 1;
        return 0;
    }
    donde = strchr(LETRAS, *guion++);
    assert(donde != NULL);
    espera = 3;
    return BOTONES[donde - LETRAS];
}

/* Los clips de primer nivel del cuadro, con lo que ocupan en coordenadas del original. */
static void listar(void)
{
    const char *nombre;
    f32 c[4];
    s32 i, j, k, visto;

    for (i = 0; i < gAnotaN; i++) {
        nombre = gAnota[i].clip != NULL ? gAnota[i].clip : "(suelto)";
        for (visto = j = 0; j < i && !visto; j++)
            visto = strcmp(nombre, gAnota[j].clip != NULL ? gAnota[j].clip : "(suelto)") == 0;
        if (visto)
            continue;
        c[0] = c[1] = 9999;
        c[2] = c[3] = -9999;
        for (j = i; j < gAnotaN; j++)
            if (gAnota[j].tipo != ANOTA_VELO && strcmp(nombre, gAnota[j].clip != NULL ? gAnota[j].clip : "(suelto)") == 0)
                for (k = 0; k < 4; k++) {
                    c[0] = gAnota[j].v[k].x < c[0] ? gAnota[j].v[k].x : c[0];
                    c[1] = gAnota[j].v[k].y < c[1] ? gAnota[j].v[k].y : c[1];
                    c[2] = gAnota[j].v[k].x > c[2] ? gAnota[j].v[k].x : c[2];
                    c[3] = gAnota[j].v[k].y > c[3] ? gAnota[j].v[k].y : c[3];
                }
        printf("  %s: %d,%d a %d,%d anclaje %d\n", nombre, (int)c[0], (int)c[1], (int)c[2], (int)c[3], (int)gAnota[i].anclaje);
    }
}

/* Con BT3_CORTES, los clips que llevan un segundo quietos y se ven cortados en el borde del original. */
static void anotar_cortes(void)
{
    static struct {
        char nombre[40];
        s32 modo, lado, x, y, cuadros;
    } c[400];
    static s32 n;
    s32 i, j;
    f32 px;

    if (getenv("BT3_CORTES") == NULL)
        return;
    for (i = 0; i < gAnotaN; i++) {
        s32 lado = Pintor_Corte(&gAnota[i], &px);
        const char *nombre = gAnota[i].clip != NULL ? gAnota[i].clip : "(suelto)";

        for (j = 0; j < gAnotaN && lado; j++)       /* sigue en otro tramo (bordes.c) */
            if (j != i && gAnota[j].pix == gAnota[i].pix && gAnota[j].v[0].y == gAnota[i].v[0].y
                && (gAnota[j].v[0].x == gAnota[i].v[1].x || gAnota[j].v[1].x == gAnota[i].v[0].x))
                lado = 0;
        if (!lado)
            continue;
        for (j = 0; j < n && (c[j].modo != gProgress->mode || c[j].lado != lado || c[j].x != (s32)gAnota[i].v[0].x
                              || c[j].y != (s32)gAnota[i].v[0].y || strncmp(c[j].nombre, nombre, 39) != 0); j++)
            ;
        if (j == n && n < 400) {
            snprintf(c[n].nombre, sizeof c[n].nombre, "%s", nombre);
            c[n].modo = gProgress->mode;
            c[n].lado = lado;
            c[n].x = gAnota[i].v[0].x;
            c[n].y = gAnota[i].v[0].y;
            c[n++].cuadros = 0;
        }
        if (j < n && ++c[j].cuadros == 60)
            printf("CORTE modo %d %s lado %d: x %d..%d y %d..%d, en la PSP en %d\n", (int)gProgress->mode, nombre, (int)lado,
                   (int)gAnota[i].v[0].x, (int)gAnota[i].v[1].x, (int)gAnota[i].v[0].y, (int)gAnota[i].v[2].y, (int)px);
    }
}

void Anota_CuadroTerminado(void)
{
    static s16 bloque[2 * SONIDO_BLOQUE];
    static s32 mezcladas;
    char ruta[256];
    Lienzo *l;

    while (mezcladas < (s64)gAnotaCuadros * SONIDO_HZ * 1001 / 60000) {
        Sonido_Leer();
        Sonido_Mezclar(bloque, SONIDO_BLOQUE);
        mezcladas += SONIDO_BLOQUE;
    }
    if (foto) {
        PintaModo pinta = gBordesApagado ? PINTA_ORIGINAL : PINTA_PSP;

        l = Pintor_Crear(pinta);
        Pintor_Cuadro(l, pinta);
        snprintf(ruta, sizeof ruta, "%s/m%02d_%02d.ppm", destino, (int)gProgress->mode, (int)fotos++);
        Pintor_Guardar(l, ruta);
        printf("%s: %d dibujos, heap libre %d KB\n", ruta, (int)gAnotaN, (int)(Heap_GetFreeSize() / 1024));
        listar();
        free(l->rgb);
        free(l->mascara);
        free(l);
        foto = 0;
    }
    anotar_cortes();
    if (guion == NULL && gProgress->mode >= 0 && gProgress->mode < N_VISTOS)
        vistos[gProgress->mode] = 1;
    if (guion == NULL && gAnotaCuadros >= CUADROS_AZAR)
        exit(0);
}

static void correr(s32 modo, s32 todo)
{
    snprintf(carpeta, sizeof carpeta, "/tmp/bt3_menus_%d", (int)getpid());
    assert(mkdir(carpeta, 0777) == 0);
    GuardadoPc_Carpeta(carpeta);
    Juego_Iniciar(datos_juego);
    if (getenv("BT3_IDIOMA") != NULL) {
        Mods_Iniciar(getenv("BT3_IDIOMA"));
        Idioma_Iniciar(getenv("BT3_IDIOMA"));
        Idioma_Poner(getenv("BT3_CUAL") != NULL ? atoi(getenv("BT3_CUAL")) : 1);
    }
    gProgress->mode = modo;
    gProgress->flags &= ~MPROG_FIRST_RUN;
    if (todo) {
        Save_UnlockAll(gSaveData);
        gSaveData->money = 500000;
    }
    for (;;) {
        Progress_Main(0);
        Simulado_Correr(NULL);
    }
}

static void limpiar(pid_t quien)
{
    static const char *const RESTOS[] = { "PARTIDA.BIN", "partida.bak", "partida.bak.tmp" };
    char ruta[128];
    size_t i;

    for (i = 0; i < sizeof RESTOS / sizeof RESTOS[0]; i++) {
        snprintf(ruta, sizeof ruta, "/tmp/bt3_menus_%d/%s", (int)quien, RESTOS[i]);
        unlink(ruta);
    }
    snprintf(ruta, sizeof ruta, "/tmp/bt3_menus_%d", (int)quien);
    rmdir(ruta);
}

int main(int argc, char **argv)
{
    pid_t hijos[2 * N_MODOS];
    const char *barra = strrchr(argv[0], '/');
    s32 i, estado, mal = 0, solo = argc == 2 ? atoi(argv[1]) : 0;

    snprintf(datos_juego, sizeof datos_juego, "%s", getenv("BT3_DATOS") != NULL ? getenv("BT3_DATOS") : "");
    if (datos_juego[0] == 0)
        snprintf(datos_juego, sizeof datos_juego, "%.*s/../../../BT3Assets/psp/assets/menu", barra ? (int)(barra - argv[0]) : 1,
                 barra ? argv[0] : ".");
    if (argc >= 4) {
        guion = argv[3];
        destino = argv[2];
        hablar = 1;
        gSimuladoElige = getenv("BT3_ELIGE") != NULL ? atoi(getenv("BT3_ELIGE")) : -1;       /* cómo acaban las peleas */
        gBordesApagado = getenv("BT3_ORIGINAL") != NULL;        /* las imágenes, como en la PS2 */
        setvbuf(stdout, NULL, _IOLBF, 0);
        correr(atoi(argv[1]), argc > 4);
    }
    vistos = mmap(NULL, N_VISTOS * sizeof *vistos, PROT_READ | PROT_WRITE, MAP_SHARED | MAP_ANONYMOUS, -1, 0);
    assert(vistos != MAP_FAILED);
    for (i = 0; i < 2 * N_MODOS; i++) {
        hijos[i] = 0;
        if (solo != 0 && MODOS[i / 2] != solo)
            continue;
        hijos[i] = fork();
        assert(hijos[i] >= 0);
        if (hijos[i] == 0) {
            alarm(110);
            semilla = 1000 + i;
            correr(MODOS[i / 2], i & 1);
        }
    }
    for (i = 0; i < 2 * N_MODOS; i++) {
        if (hijos[i] == 0)
            continue;
        assert(waitpid(hijos[i], &estado, 0) == hijos[i]);
        limpiar(hijos[i]);
        if (!WIFEXITED(estado) || WEXITSTATUS(estado) != 0) {
            mal++;
            fprintf(stderr, "FALLA modo %d%s (estado 0x%X)\n", MODOS[i / 2], i & 1 ? " con todo" : "", estado);
        }
    }
    printf("modos vistos:");
    for (i = 0; i < N_VISTOS; i++)
        if (vistos[i])
            printf(" %d", (int)i);
    putchar('\n');
    if (mal != 0)
        return 1;
    printf("menus: recorridos OK\n");
    return 0;
}
