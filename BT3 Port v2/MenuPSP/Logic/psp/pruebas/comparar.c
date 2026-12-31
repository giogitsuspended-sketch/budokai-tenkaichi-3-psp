/* El título y el menú de verdad, dibujados cuadro a cuadro de dos maneras: sin técnicas y con todas (dib_ge.h). Compara las dos
 * imágenes píxel a píxel. Para PPSSPP con el dibujo por software: en la consola no dice nada de la velocidad.
 *
 * El juego dibuja en el anotador de las pruebas de PC (dib_anota.c), y lo anotado se repite con dib_ge.c, cuyas funciones de dib.h
 * se llaman aquí Ge_* (construir.sh). Los datos se buscan en assets/menu, junto al EBOOT.
 *
 * Junto al EBOOT puede haber comparar.txt (con modo 0, desde el primer arranque): «<modo> <cuadro>:<botones de la PS2 en hexadecimal>... <cada cuántos> <hasta> [foto...]».
 * Deja comparar_resultado.txt y, de cada foto, sin_<cuadro>.ppm y con_<cuadro>.ppm. */
#define PSP_LEGACY_TYPES_DEFINED
#include <pspkernel.h>
#include <pspsdk.h>

#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "archivos.h"
#include "consola.h"
#include "dib_ge.h"
#include "programa.h"
#include "sonido.h"
#include "../../pc/dib_anota.h"

PSP_MODULE_INFO("BT3COMPARAR", 0, 1, 0);
PSP_MAIN_THREAD_ATTR(PSP_THREAD_ATTR_USER | PSP_THREAD_ATTR_VFPU);
PSP_MAIN_THREAD_STACK_SIZE_KB(256);
PSP_HEAP_SIZE_KB(18 * 1024);

s32 Progress_Main(s32 arg);
extern u8 *gProgress;           /* su cabecera choca con otras */
#define PROGRESS_FLAGS 0x14
#define PROGRESS_MODE 0x18

void Ge_Textura(const struct TexEntry *pix, const struct TexEntry *clut, const DibVert v[4], const s32 rgba[4], u32 flags);
void Ge_Plano(const f32 pt[4][2], const s32 rgba[4], u32 flags);
void Ge_Letra(const struct FontTex *tex, s32 subpaleta, const DibVert v[4], const s32 rgba[4]);
void Ge_Recorte(s32 x0, s32 y0, s32 x1, s32 y1);
void Ge_Velo(u32 rgba);
void Ge_EmpezarCuadro(void);
void Ge_TerminarCuadro(s32 vsyncs);
const u32 *Ge_Esperar(void);

#define PULSACIONES 64
static char sBase[200];
static struct { s32 cuadro; u32 boton; } sGuion[PULSACIONES];
static s32 sNGuion, sModo = 1, sCada = 10, sHasta = 700, sFotos[32], sNFotos;
static s32 sComparados, sPeor, sPeorCuadro, sMalos, sPeorMalos;
static FILE *sSalida;

static FILE *abrir(const char *nombre, const char *modo)
{
    char ruta[256];

    snprintf(ruta, sizeof ruta, "%s%s", sBase, nombre);
    return fopen(ruta, modo);
}

static void escribir(const char *formato, ...)
{
    va_list args;

    va_start(args, formato);
    vfprintf(sSalida, formato, args);
    va_end(args);
    fflush(sSalida);
}

static void acabar(const char *por_que)
{
    escribir("%s: %d cuadros comparados; mayor diferencia %d por canal, en el cuadro %d; canales con mas de 1: %d de %d "
             "(peor cuadro, %d)\nFIN\n", por_que, (int)sComparados, (int)sPeor, (int)sPeorCuadro, (int)sMalos,
             (int)(sComparados * REC_ANCHO * REC_ALTO * 3), (int)sPeorMalos);
    fclose(sSalida);
    Dib_Cerrar();
    sceKernelExitGame();
    for (;;)
        sceKernelSleepThread();
}

/* ---- Lo que da sistema.c en el programa ---- */

void Registro(const char *formato, ...)
{
    (void)formato;
}

void Error_Archivo(const char *nombre)
{
    escribir("ERROR: %s\n", nombre);
    acabar("error");
    abort();
}

void Error_Memoria(const char *que, u32 pedidos)
{
    escribir("SIN MEMORIA: %s, %u bytes\n", que, (unsigned)pedidos);
    acabar("error");
    abort();
}

s32 Archivos_Esperar(s32 us)
{
    (void)us;
    return 0;
}

u32 Mando_LeerBotones(void)
{
    s32 i;

    for (i = 0; i < sNGuion; i++)
        if (sGuion[i].cuadro == gAnotaCuadros + 1)
            return sGuion[i].boton;
    return 0;
}

volatile u32 gSonidoTarjeta;

u32 Sonido_Bloquear(void)
{
    return 0;
}

void Sonido_Soltar(u32 antes)
{
    (void)antes;
}

s32 Sonido_ArchivoAbrir(const char *ruta, s32 *tam)
{
    (void)ruta;
    (void)tam;
    return SONIDO_NO_EXISTE;
}

s32 Sonido_ArchivoLeer(s32 archivo, s32 pos, void *destino, s32 bytes)
{
    (void)archivo;
    (void)pos;
    (void)destino;
    (void)bytes;
    return -1;
}

void Sonido_ArchivoCerrar(s32 archivo)
{
    (void)archivo;
}

void Sonido_Esperar(s32 us)
{
    (void)us;
}

/* ---- Repetir lo anotado ---- */

static const u32 *repetir(u32 tecnicas)
{
    s32 i, k;

    Dib_Tecnicas(tecnicas);
    Ge_EmpezarCuadro();
    for (i = 0; i < gAnotaN; i++) {
        const Anota *a = &gAnota[i];
        f32 pt[4][2];

        Rec_Fijar(a->anclaje);
        Rec_PonerReposo(a->reposo);
        Ge_Recorte(a->recorte[0], a->recorte[1], a->recorte[2], a->recorte[3]);
        switch (a->tipo) {
        case ANOTA_TEXTURA:
            Ge_Textura(a->pix, a->clut, a->v, a->rgba, a->flags);
            break;
        case ANOTA_LETRA:
            Ge_Letra(a->fuente, a->subpaleta, a->v, a->rgba);
            break;
        case ANOTA_PLANO:
            for (k = 0; k < 4; k++) {
                pt[k][0] = a->v[k].x;
                pt[k][1] = a->v[k].y;
            }
            Ge_Plano((const f32(*)[2])pt, a->rgba, a->flags);
            break;
        case ANOTA_VELO:
            Ge_Velo(a->rgba[0] | a->rgba[1] << 8 | a->rgba[2] << 16 | (u32)a->rgba[3] << 24);
            break;
        }
        Rec_Quitar();
    }
    Ge_TerminarCuadro(1);
    return Ge_Esperar();
}

static void foto(const char *cual, const u32 *p)
{
    static u8 fila[REC_ANCHO * 3];
    char nombre[40];
    s32 x, y;
    FILE *f;

    snprintf(nombre, sizeof nombre, "%s_%05d.ppm", cual, (int)gAnotaCuadros);
    f = abrir(nombre, "wb");
    if (f == NULL)
        return;
    fprintf(f, "P6\n%d %d\n255\n", REC_ANCHO, REC_ALTO);
    for (y = 0; y < REC_ALTO; y++) {
        for (x = 0; x < REC_ANCHO; x++) {
            fila[3 * x] = p[y * 512 + x];
            fila[3 * x + 1] = p[y * 512 + x] >> 8;
            fila[3 * x + 2] = p[y * 512 + x] >> 16;
        }
        fwrite(fila, 1, sizeof fila, f);
    }
    fclose(f);
}

void Anota_CuadroTerminado(void)
{
    static u32 antes[REC_ALTO * 512];
    s32 con_foto = 0, i, x, y, malos = 0;
    const u32 *p;

    for (i = 0; i < sNFotos; i++)
        con_foto |= sFotos[i] == gAnotaCuadros;
    if (con_foto || gAnotaCuadros % sCada == 0) {
        p = repetir(0);
        memcpy(antes, p, sizeof antes);
        if (con_foto)
            foto("sin", p);
        p = repetir(DIB_TODO);
        if (con_foto)
            foto("con", p);
        for (y = 0; y < REC_ALTO; y++)
            for (x = 0; x < REC_ANCHO; x++)
                for (i = 0; i < 24; i += 8) {
                    s32 d = abs((s32)(p[y * 512 + x] >> i & 0xFF) - (s32)(antes[y * 512 + x] >> i & 0xFF));

                    malos += d > 1;
                    if (d > sPeor) {
                        sPeor = d;
                        sPeorCuadro = gAnotaCuadros;
                        escribir("cuadro %d: diferencia %d en (%d, %d)\n", (int)gAnotaCuadros, (int)d, (int)x, (int)y);
                    }
                }
        sComparados++;
        sMalos += malos;
        sPeorMalos = malos > sPeorMalos ? malos : sPeorMalos;
    }
    if (gAnotaCuadros >= sHasta)
        acabar("hecho");
}

int main(int argc, char **argv)
{
    char datos[256], *barra;
    unsigned boton;
    int n;
    FILE *f;

    pspSdkDisableFPUExceptions();
    snprintf(sBase, sizeof sBase, "%s", argc > 0 ? argv[0] : "");
    barra = strrchr(sBase, '/');
    if (barra != NULL)
        barra[1] = 0;
    sSalida = abrir("comparar_resultado.txt", "w");
    f = abrir("comparar.txt", "r");
    if (f != NULL) {
        if (fscanf(f, "%d", &n) == 1)
            sModo = n;
        while (sNGuion < PULSACIONES && fscanf(f, "%d:%x", &n, &boton) == 2) {
            sGuion[sNGuion].cuadro = n;
            sGuion[sNGuion++].boton = boton;
        }
        sCada = n;      /* el primer número sin botones detrás */
        if (fscanf(f, "%d", &n) == 1)
            sHasta = n;
        while (sNFotos < 32 && fscanf(f, "%d", &n) == 1)
            sFotos[sNFotos++] = n;
        fclose(f);
    }
    if (Dib_Iniciar() != 0)
        Error_Archivo("GE");
    snprintf(datos, sizeof datos, "%sassets/menu", sBase);
    Juego_Iniciar(datos);
    if (sModo != 0) {
        *(s32 *)(gProgress + PROGRESS_FLAGS) &= ~0x40;      /* sin el primer arranque (MPROG_FIRST_RUN) */
        *(s32 *)(gProgress + PROGRESS_MODE) = sModo;
    }
    Progress_Main(0);
    acabar("Progress_Main ha vuelto");
}
