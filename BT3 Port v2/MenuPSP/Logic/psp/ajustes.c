/* La página se dibuja con dib.h encima de la película de las opciones, con sus filas escondidas: ocho cápsulas que se desplazan y «Back», con las letras del propio
 * juego (ajustes_letras.h, en una textura propia con su paleta). */
#include "ajustes.h"
#include "rutas.h"

#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdlib.h>
#include <string.h>

#include "menu/menu_x.h"
#include "sys/pad.h"
#include "sys/save.h"

#include "ajustes_letras.h"
#include "ajustes_letras_mapa.h"
#include "ajustes_letras_video.h"
#include "ajustes_titulo.h"
#include "bordes.h"
#include "idioma.h"
#include "dib.h"
#include "memoria64.h"
#include "mods.h"
#include "programa.h"
#include "recoloca.h"
#include "sala.h"
#include "battle/col_c.h"
#include "teclado.h"

#define ARCHIVO "ajustes_psp.txt"
#define COPIA "partida_sin_todo.bin"

/* De fábrica: Fidelity con el filtro PS2, y el mapa según la memoria, con los 64 MB pedidos donde los haya. */
Ajustes gAjustes = { .preset = 1, .fps30 = 1, .contorno = 1, .sombra = 1, .aura = 1, .brillo = 1, .desenfoque = 1, .efectos = 1, .calidad = 1, .mapa = MAPA_AUTO, .mem64 = 1, .filtro = 2,
                     .mods = 1, .autoguardar = 1, .subtitulos = 1, .pelis43 = 1, .cancion = -1 };

extern void Font_PrintAsciiAt(s32 x, s32 y, char *str);
extern FontStyle gFontStyle;
extern void Font_FlushAll(void);
extern s32 Font_GetGlyphHeight(void);
extern s32 Font_GetWidthAscii(char *str);

enum { FILA_NOMBRE, FILA_IDIOMA, FILA_VIDEO, FILA_SUBTITULOS, FILA_CHOQUES, FILA_CPU, FILA_RELOJ, FILA_64, FILA_AUTO, FILA_TODO, FILA_MODS, FILA_DEPURA, FILA_VOLVER, FILAS };
enum { VID_PRESET, VID_FPS, VID_CONTORNO, VID_SOMBRA, VID_AURA, VID_BRILLO, VID_DESENFOQUE, VID_EFECTOS, VID_CALIDAD, VID_MAPA, VID_FILTRO, VID_MENUS, VID_INTRO, VID_VOLVER, VID_FILAS };     /* las de la página «Video» */
enum { L_AJUSTES, L_MENUS, L_CHOQUES, L_TODO, L_MODS, L_169, L_43, L_STICK, L_CUADRADO, L_SI, L_NO, L_VOLVER, L_CPU, L_NORMAL, L_DIFICIL, L_EXTREMO,
       L_FILTRO, L_CRT, L_PS2, L_RELOJ, L_222, L_333, L_443, L_DEPURA, L_64, L_NOMBRE, L_FPS, L_AUTO, L_30, L_GUARDAR, L_DESENFOQUE, L_IDIOMA, L_LLENA, L_SUBTITULOS, L_GRANDES, L_CUANTOS };
/* los de ajustes_letras_video.h: van en su propia textura */
enum { LV_VIDEO = 100, LV_PRESET, LV_FPS, LV_INTRO, LV_FIDELIDAD, LV_RENDIMIENTO, LV_60, LV_PROPIO, LV_CONTORNO, LV_SOMBRA, LV_AURA, LV_BRILLO,
       LV_EFECTOS, LV_CALIDAD, LV_ALTO, LV_BAJO, LV_FIN };
#define LV_CUANTOS (LV_FIN - LV_VIDEO)

static const struct { const char *nombre; s32 *valor; s32 tope; } CLAVES[] = {
    { "menus43", &gAjustes.menus43, 2 }, { "choque_boton", &gAjustes.choque_boton, 1 }, { "cpu", &gAjustes.cpu, 2 }, { "filtro", &gAjustes.filtro, 2 },
    { "reloj", &gAjustes.reloj, 2 }, { "depura", &gAjustes.depura, 1 }, { "mem64", &gAjustes.mem64, 1 }, { "fps30", &gAjustes.fps30, 1 }, { "preset", &gAjustes.preset, 3 }, { "contorno", &gAjustes.contorno, 1 },
    { "sombra", &gAjustes.sombra, 2 }, { "aura", &gAjustes.aura, 1 }, { "brillo", &gAjustes.brillo, 1 }, { "efectos", &gAjustes.efectos, 1 }, { "calidad", &gAjustes.calidad, 1 }, { "mapa", &gAjustes.mapa, 2 }, { "autoguardar", &gAjustes.autoguardar, 1 },
    { "desenfoque", &gAjustes.desenfoque, 2 }, { "pelis43", &gAjustes.pelis43, 1 }, { "subtitulos", &gAjustes.subtitulos, 2 },
    { "todo", &gAjustes.todo, 1 }, { "mods", &gAjustes.mods, 1 }, { "idioma", &gAjustes.idioma, IDIOMAS - 1 },
};
#define CLAVES_N (s32)(sizeof CLAVES / sizeof CLAVES[0])

/* «Map», que va delante del «Quality» de siempre: su sitio en la textura de los letreros, detrás de «443 MHz» */
#define MAPA_X 432
#define MAPA_Y 128
#define MAPA_ANCHO 80

static const int MHZ[3] = { 333, 222, 443 };
static const u8 SIGUE_RELOJ[2][3] = { { 2, 0, 1 }, { 1, 2, 0 } };

static char sBase[200];
static s32 sHayBase;
static s32 sAbierta;
static s32 sFila;
static s32 sVideo;                      /* la página «Video» está abierta, encima de la otra */
static s32 sFilaVideo, sTopeVideo;
static s32 sTope;                       /* la primera que se ve, contando solo las que hay */
static s32 sEscribiendo;                /* el teclado está abierto */
static s32 sAviso;                      /* de «Unlock All»: 1, hecho; 2, deshecho; 3, sin la copia no se puede; 4, la copia no se pudo escribir */
static u8 *sEntradas;                   /* las de la textura de las letras, o NULL si no es la que se espera */
static u8 sPropias[2][0x60 + 512 * 256] __attribute__((aligned(16)));      /* las de los letreros, sin marcar y marcados */
static u8 sPropia[2][0x40] __attribute__((aligned(16)));
static u8 sPropiasVideo[2][0x60 + 512 * 128] __attribute__((aligned(16)));
static u8 sPropiaVideo[2][0x40] __attribute__((aligned(16)));
static u8 sTituloPix[0x60 + 512 * 64] __attribute__((aligned(16))), sTituloPal[0x60 + 1024] __attribute__((aligned(16)));
static u8 *sTituloEnt;                  /* la TexEntry del título, y lo que tenía */
static void *sTituloAntes[2];
static u32 *sTabla;
static u16 sTextos[2][160] __attribute__((aligned(16)));        /* las líneas 39 y 40 del guía, por turno: así se nota el cambio */
static u16 sFijo[160] __attribute__((aligned(16)));             /* la 24 */
static s32 sTurno;

/* ---- Archivo ---- */

static void ruta_de(char *ruta, u32 tam, const char *archivo)
{
    snprintf(ruta, tam, "%s%s", sBase, archivo);
}

s32 Ajustes_Mhz(void)
{
    return gAjustes.reloj == 1 ? 222 : 333;
}

static void aplicar(void)
{
    gRec43 = gAjustes.menus43;
    gBordesApagado = gAjustes.menus43;
    Mods_Usar(gAjustes.mods);
    Idioma_Poner(gAjustes.idioma);
}

/* Lo que pone cada preset. Custom deja lo que haya, menos «Quality: Auto», que solo viene puesto con Performance: en Custom decide el usuario.
 * PS2 es Fidelity con el filtro PS2 y los menús y los vídeos en 4:3; al pasar a otro preset vuelven los que había. */
static void poner_preset(s32 preset)
{
    static s32 antes[3] = { 2, 0, 1 };  /* filtro, menús e intro: los de fábrica, si se arranca ya en PS2 */
    const s32 fiel = preset == 1 || preset == 3;

    if (gAjustes.preset == 3 && preset != 3) {
        gAjustes.filtro = antes[0];
        gAjustes.menus43 = antes[1];
        gAjustes.pelis43 = antes[2];
    } else if (gAjustes.preset != 3 && preset == 3) {
        antes[0] = gAjustes.filtro;
        antes[1] = gAjustes.menus43;
        antes[2] = gAjustes.pelis43;
        gAjustes.filtro = 2;
        gAjustes.menus43 = gAjustes.pelis43 = 1;
    }
    gAjustes.preset = preset;
    if (preset == 2) {
        gAjustes.calidad = 1;
        return;
    }
    gAjustes.fps30 = gAjustes.sombra = gAjustes.aura = gAjustes.efectos = gAjustes.calidad = fiel;
    gAjustes.contorno = gAjustes.brillo = 1;
    gAjustes.desenfoque = preset == 1 ? 1 : fiel ? 2 : 0;
}

/* El mapa que vale en esta consola: en una PSP-1000, siempre el ligero, diga lo que diga el archivo. */
static s32 el_mapa(void)
{
    return Memoria64_Hay() ? gAjustes.mapa : 1;
}

/* Un archivo de antes de haber estas opciones: las de su preset, sin perder los cuadros por segundo ni el desenfoque que tuviera. */
static void completar(s32 hay_preset)
{
    const s32 fps30 = gAjustes.fps30, borroso = gAjustes.desenfoque == 1, preset = hay_preset ? gAjustes.preset : fps30;

    poner_preset(preset);
    if (fps30 != gAjustes.fps30 || (borroso && preset == 0)) {
        gAjustes.fps30 = fps30;
        if (preset == 0)
            gAjustes.desenfoque = borroso;
        gAjustes.preset = 2;
    }
}

void Ajustes_Iniciar(const char *base)
{
    char linea[80], ruta[256];
    FILE *f;
    s32 i, mods, archivos, hay_preset = 0, completo = 0, leido = 0, con_version = 0;

    snprintf(sBase, sizeof sBase, "%s", Rutas_Escribible(base));
    sHayBase = 1;
    ruta_de(ruta, sizeof ruta, ARCHIVO);
    f = fopen(ruta, "r");
    if (f != NULL) {
        gAjustes.fps30 = gAjustes.desenfoque = 0;       /* un archivo de antes de haberlos: apagados, como entonces */
        while (fgets(linea, sizeof linea, f) != NULL) {
            char *igual = strchr(linea, '=');

            if (igual == NULL)
                continue;
            *igual = 0;
            if (strcmp(linea, "nombre") == 0) {
                igual[1 + strcspn(igual + 1, "\r\n")] = 0;
                snprintf(gAjustes.nombre, sizeof gAjustes.nombre, "%s", igual + 1);
            }
            if (strcmp(linea, "servidor") == 0)
                gAjustes.servidor = igual[1] >= 'A' && igual[1] <= 'Z' ? igual[1] : 0;
            if (strcmp(linea, "cancion") == 0) {
                gAjustes.cancion = atoi(igual + 1);
                if (gAjustes.cancion < -1 || gAjustes.cancion > 0x18)
                    gAjustes.cancion = -1;
            }
            hay_preset |= strcmp(linea, "preset") == 0;
            completo |= strcmp(linea, "contorno") == 0;
            con_version |= strcmp(linea, "version") == 0;
            for (i = 0; i < CLAVES_N; i++)
                if (strcmp(linea, CLAVES[i].nombre) == 0)
                    *CLAVES[i].valor = igual[1] >= '0' && igual[1] <= CLAVES[i].tope + '0' ? igual[1] - '0' : 0;
        }
        fclose(f);
        leido = 1;
    }
    if (leido && !completo)
        completar(hay_preset);
    if (leido && !con_version && gAjustes.preset == 2)
        gAjustes.calidad = 1;           /* de cuando Custom heredaba el Auto de Performance sin que nadie lo eligiera */
    if (gAjustes.nombre[0] == 0)
        Teclado_Apodo(gAjustes.nombre, sizeof gAjustes.nombre);
    if (gAjustes.nombre[0] == 0)
        strcpy(gAjustes.nombre, "Player");
    Mods_Iniciar(base);
    Idioma_Iniciar(base);
    aplicar();
    mods = Mods_Cuantos(&archivos);
    Registro("ajustes: menus %s, choques con %s, CPU %d, filtro %d, %d MHz, todo desbloqueado %s, mods %s (%d, con %d archivos)", gAjustes.menus43 == 1 ? "4:3" : gAjustes.menus43 ? "stretched" : "16:9",
             gAjustes.choque_boton ? "cuadrado" : "el stick", (int)gAjustes.cpu, (int)gAjustes.filtro, MHZ[gAjustes.reloj], gAjustes.todo ? "si" : "no", gAjustes.mods ? "si" : "no", (int)mods,
             (int)archivos);
}

static void guardar(void)
{
    char ruta[256];
    FILE *f;
    s32 i;

    aplicar();
    if (!sHayBase)
        return;
    ruta_de(ruta, sizeof ruta, ARCHIVO);
    f = fopen(ruta, "w");
    if (f == NULL) {
        Registro("ajustes: no se pudo escribir %s", ARCHIVO);
        return;
    }
    fprintf(f, "version=2\nnombre=%s\ncancion=%d\n", gAjustes.nombre, (int)gAjustes.cancion);
    if (gAjustes.servidor != 0)
        fprintf(f, "servidor=%c\n", (char)gAjustes.servidor);
    for (i = 0; i < CLAVES_N; i++)
        fprintf(f, "%s=%d\n", CLAVES[i].nombre, (int)*CLAVES[i].valor);
    fclose(f);
}

void Ajustes_PonerCancion(s32 id)
{
    if (Sala_Activa() || id < 0 || id > 0x18 || id == gAjustes.cancion)
        return;
    gAjustes.cancion = id;
    guardar();
}

void Ajustes_PonerServidor(s32 clave)
{
    if (clave == gAjustes.servidor)
        return;
    gAjustes.servidor = clave;
    guardar();
}

void Ajustes_PonerMods(s32 si)
{
    gAjustes.mods = si;
    guardar();
}

s32 Ajustes_Cancion(s32 puesta)
{
    return Sala_Activa() || gAjustes.cancion < 0 ? puesta : gAjustes.cancion;
}

u32 Ajustes_Bits(void)
{
    return (gAjustes.choque_boton ? 1u : 0) | (gAjustes.mods ? 0 : 2u) | (u32)gAjustes.cpu << 2 | (u32)gAjustes.filtro << 4 | (u32)gAjustes.reloj << 6 | (u32)gAjustes.depura << 8 | (u32)gAjustes.fps30 << 9 |
           (gAjustes.desenfoque == 1 ? 1u << 10 : 0) | (u32)gAjustes.subtitulos << 11 | (gAjustes.desenfoque == 2 ? 1u << 13 : 0) | (u32)gAjustes.calidad << 14 |
           (u32)gAjustes.aura << 15 | (u32)gAjustes.sombra << 16 | (gAjustes.brillo ? 0 : 1u << 18) | (gAjustes.contorno ? 0 : 1u << 19) | (u32)gAjustes.efectos << 20 | (el_mapa() == 1 ? 1u << 21 : 0) | (el_mapa() == MAPA_AUTO ? 1u << 25 : 0) | (u32)Idioma_Actual() << 22;
}

/* ---- Todo desbloqueado ---- */

/* 1 si se ha leído o escrito entera. Escribir no pisa una copia que ya hubiera: es la de antes de desbloquear. */
static s32 copia(void *datos, s32 escribir)
{
    char ruta[256];
    FILE *f;
    s32 bien;

    if (!sHayBase)
        return 0;
    ruta_de(ruta, sizeof ruta, COPIA);
    f = fopen(ruta, escribir ? "wb" : "rb");
    if (f == NULL)
        return 0;
    bien = (escribir ? fwrite(datos, 1, SAVE_SIZE, f) : fread(datos, 1, SAVE_SIZE, f)) == SAVE_SIZE;
    return fclose(f) == 0 && bien;
}

/* Save_UnlockAll está en el juego y no lo llama nadie. Vacía además la lista de récords, y aquí se conserva; el dinero, el máximo. */
static void desbloquear(void)
{
    SaveRec records[SAVE_REC_COUNT];

    memcpy(records, gSaveData->rec, sizeof records);
    Save_UnlockAll(gSaveData);
    memcpy(gSaveData->rec, records, sizeof records);
    gSaveData->money = SAVE_MONEY_MAX;
}

/* Devuelve a la partida solo lo que cambia desbloquear: lo jugado entretanto se queda. */
static void bloquear(const SaveData *antes)
{
    SaveData *s = gSaveData;

    s->unlockFlags = antes->unlockFlags;
    memcpy(s->slot, antes->slot, sizeof s->slot);
    s->unk208 = antes->unk208;
    s->unk20C = antes->unk20C;
    memcpy(s->charaBits, antes->charaBits, sizeof s->charaBits);
    s->stageBits = antes->stageBits;
    s->bgmBits = antes->bgmBits;
    memcpy(s->item, antes->item, sizeof s->item);
    s->money = antes->money;
}

static s32 cambiar_todo(void)
{
    static SaveData antes;

    if (!gAjustes.todo) {
        if (!copia(gSaveData, 1)) {
            sAviso = 4;
            return 0;
        }
        desbloquear();
        sAviso = 1;
    } else {
        if (!copia(&antes, 0)) {
            sAviso = 3;
            return 0;
        }
        bloquear(&antes);
        sAviso = 2;
    }
    gAjustes.todo = !gAjustes.todo;
    gOption->dirty = 1;                 /* la partida se guarda al salir de las opciones */
    return 1;
}

/* ---- Título ---- */

void Ajustes_Titulo(void *ent)
{
    const u8 *paleta = TITULO_PALETA, *pix = TITULO;
    s32 ancho = TITULO_ANCHO, alto = TITULO_ALTO;
    Letras *otro;
    u32 marca, tex0[2];
    s32 x, y;

    sTituloEnt = ent;
    memcpy(&marca, sTituloEnt + 0x28, 4);
    memcpy(tex0, sTituloEnt + 0x30, 8);
    if (marca != DIB_MARCA || (tex0[0] >> 20 & 63) != 0x13 || (tex0[0] >> 26 & 15) != 9 || ((tex0[0] >> 30) | (tex0[1] & 3) << 2) != 6) {
        Registro("ajustes: la textura del título no es la esperada");
        sTituloEnt = NULL;
        return;
    }
    otro = Ajustes_Letras();
    if (otro != NULL && otro->titulo_ancho > 0) {
        ancho = otro->titulo_ancho;
        alto = otro->titulo_alto;
        paleta = Letras_Datos(otro) + otro->bytes;
        pix = paleta + 1024;
    }
    memset(sTituloPix, 0, sizeof sTituloPix);
    memset(sTituloPal, 0, 0x60);
    for (x = 0; x < 1024; x++)          /* en el archivo del menú el alfa ya va de 0 a 255 */
        sTituloPal[0x60 + x] = x % 4 != 3 ? paleta[x] : paleta[x] >= 128 ? 255 : paleta[x] * 2;
    for (y = 0; y < alto; y++)
        for (x = 0; x < ancho; x++)
            sTituloPix[0x60 + (y / 8 * 32 + x / 16) * 128 + y % 8 * 16 + x % 16] = pix[y * ancho + x];
    free(otro);
}

static void cambiar_titulo(s32 nuestro)
{
    void *p[2] = { sTituloPix, sTituloPal };

    if (sTituloEnt == NULL)
        return;
    if (nuestro)
        memcpy(sTituloAntes, sTituloEnt + 0x38, sizeof sTituloAntes);
    memcpy(sTituloEnt + 0x38, nuestro ? p : sTituloAntes, sizeof p);
}

/* ---- Letras y textos ---- */

/* En el idioma puesto. Un texto con huecos ($1, $2) se traduce antes de llenarlos con `huecos`. */
static const s32 *sHuecos;
static void texto_a(u16 *sal, const char *s)
{
    char numero[12];
    s32 i = 1, k = 0, clase = 1;
    const void *t = Idioma_Texto((void *)s, &clase);

    sal[0] = 0xFEFF;
    for (;; k++) {
        const u16 c = clase == 0 ? ((const u16 *)t)[k] : ((const u8 *)t)[k];
        const u16 d = c != '$' ? 0 : clase == 0 ? ((const u16 *)t)[k + 1] : ((const u8 *)t)[k + 1];

        if (c == 0 || i >= 159)
            break;
        if (sHuecos != NULL && d >= '1' && d <= '9') {
            const char *n = numero;

            snprintf(numero, sizeof numero, "%d", (int)sHuecos[d - '1']);
            while (*n && i < 159)
                sal[i++] = (u8)*n++;
            k++;
        } else {
            sal[i++] = c;
        }
    }
    sal[i] = 0;
}

/* ---- Letreros ---- */

static s32 sPropios;                    /* los de letras.bin: «Map Quality» es uno solo, en el sitio de L_FPS */
static Letrero sLetreros[2 * L_CUANTOS], sLetrerosVideo[2 * LV_CUANTOS];

Letras *Ajustes_Letras(void)
{
    static const s32 CUANTOS[LETRAS_GRUPOS] = { 2 * L_CUANTOS, 2 * LV_CUANTOS, 10 };

    return Letras_Cargar(CUANTOS);
}

static void poner_linea(s32 linea, u16 *texto)
{
    if (sTabla != NULL && (u32)linea + 1 < sTabla[0])
        sTabla[linea + 1] = (u32)((u8 *)texto - (u8 *)sTabla);
}

/* Las entradas miden 0x40 y sus campos son los de TexEntry (sys/gfxm_b_b.h): aquí hacen falta la marca, TEX0 y los píxeles. */
static u8 *entrada(s32 n)
{
    return sEntradas + n * 0x40;
}

static void volcar(u8 *pix, s32 x0, s32 y0, s32 ancho, const u8 *letras)
{
    s32 x, y;

    for (y = 0; y < 32; y++)
        for (x = 0; x < ancho; x++) {
            const s32 tx = x0 + x, ty = y0 + y;

            pix[0x60 + (ty / 8 * 32 + tx / 16) * 128 + ty % 8 * 16 + tx % 16] = letras[y * ancho + x];
        }
}

/* La textura de «Video»: la misma entrada que la otra, con 128 de alto (TH, los bits 30 a 33 de TEX0). */
static void preparar_video(const u8 *letras)
{
    s32 i;

    for (i = 0; i < (s32)(sizeof sLetrerosVideo / sizeof sLetrerosVideo[0]); i++) {
        const s32 marcado = sLetrerosVideo[i].textura == 3;
        u8 *pix = sPropiasVideo[marcado];

        if (i % LV_CUANTOS == 0) {
            u32 tex0[2];

            memcpy(sPropiaVideo[marcado], entrada(sLetrerosVideo[i].textura), 0x40);
            memcpy(tex0, sPropiaVideo[marcado] + 0x30, 8);
            tex0[0] = (tex0[0] & 0x3FFFFFFF) | (7u & 3) << 30;
            tex0[1] = (tex0[1] & ~3u) | 7u >> 2;
            memcpy(sPropiaVideo[marcado] + 0x30, tex0, 8);
            memcpy(sPropiaVideo[marcado] + 0x38, &pix, sizeof pix);
            memset(pix, 0, 0x60);
            memset(pix + 0x60, sLetrerosVideo[i].vacio, sizeof sPropiasVideo[marcado] - 0x60);
        }
        volcar(pix, sLetrerosVideo[i].x, sLetrerosVideo[i].y, sLetrerosVideo[i].ancho, letras + sLetrerosVideo[i].datos);
    }
}

void Ajustes_Preparar(void *ent, u32 *tabla)
{
    const u8 *letras = LETRAS, *letras_video = LETRAS_VIDEO;
    Letras *otro = NULL;
    s32 i;

    _Static_assert(sizeof LETREROS == sizeof sLetreros && sizeof LETREROS_VIDEO == sizeof sLetrerosVideo, "letreros");

    sAbierta = sVideo = 0;
    sTabla = tabla;
    sEntradas = ent;
    for (i = 1; i <= 3 && sEntradas != NULL; i += 2) {
        u32 marca, tex0[2];

        memcpy(&marca, entrada(i) + 0x28, 4);
        memcpy(tex0, entrada(i) + 0x30, 8);
        if (marca != DIB_MARCA || (tex0[0] >> 20 & 63) != 0x13 || (tex0[0] >> 26 & 15) != 9 || ((tex0[0] >> 30) | (tex0[1] & 3) << 2) != 8)
            sEntradas = NULL;
    }
    if (sEntradas == NULL) {
        Registro("ajustes: la textura de las filas no es la esperada");
    } else {
        memcpy(sLetreros, LETREROS, sizeof sLetreros);
        memcpy(sLetrerosVideo, LETREROS_VIDEO, sizeof sLetrerosVideo);
        otro = Ajustes_Letras();
        if (otro != NULL) {
            memcpy(sLetreros, Letras_Grupo(otro, LETRAS_AJUSTES), sizeof sLetreros);
            memcpy(sLetrerosVideo, Letras_Grupo(otro, LETRAS_VIDEO_), sizeof sLetrerosVideo);
            letras = letras_video = Letras_Datos(otro);
        }
        sPropios = otro != NULL;
        for (i = 0; i < (s32)(sizeof sLetreros / sizeof sLetreros[0]); i++) {
            const s32 marcado = sLetreros[i].textura == 3;
            u8 *pix = sPropias[marcado];

            if (i % L_CUANTOS == L_AJUSTES) {
                memcpy(sPropia[marcado], entrada(sLetreros[i].textura), 0x40);
                memset(sPropias[marcado], 0, 0x60);
                memset(sPropias[marcado] + 0x60, sLetreros[i].vacio, sizeof sPropias[marcado] - 0x60);
                memcpy(sPropia[marcado] + 0x38, &pix, sizeof pix);
                memcpy(&pix, entrada(sLetreros[i].textura) + 0x38, sizeof pix);
                memset(pix, 0, 4);      /* la marca de «qué partes se ven»: ahora se ven más */
            }
            volcar(pix, sLetreros[i].x, sLetreros[i].y, sLetreros[i].ancho, letras + sLetreros[i].datos);
        }
        for (i = 0; i < 2 && !sPropios; i++)    /* en otro idioma no se usa, y ahí cae otro letrero */
            volcar(sPropias[i], MAPA_X, MAPA_Y, MAPA_ANCHO, LETRAS_MAPA[i]);
        preparar_video(letras_video);
    }
    free(otro);
    texto_a(sFijo, "Settings of the PSP version: your\nname, picture, clashes, CPU, speed\nand mods.");
    poner_linea(AJUSTES_LINEA, sFijo);
    poner_linea(39, sTextos[0]);
    poner_linea(40, sTextos[1]);
}

/* Los textos de la página «Video». */
static void explicar_video(char *t)
{
    switch (sFilaVideo) {
    case VID_PRESET:
        strcpy(t, gAjustes.preset == 3 ? "PS2: as close as it gets to the\noriginal. Every effect at 30 FPS, the\nPS2 filter, and 4:3 menus and movies."
                : gAjustes.preset == 1 ? "Fidelity: 30 FPS, with every effect in\nfull detail. Big attacks may be\nslower."
                : gAjustes.preset == 0 ? "Performance: up to 60 FPS, with\nlighter effects."
                                       : "Custom: your own choice of the\noptions below.");
        break;
    case VID_FPS:
        strcpy(t, gAjustes.fps30 ? "30 FPS: fights always run at a steady\n30, like the original on the PS2."
                                 : "60 FPS: fights run as fast as the PSP\ncan, up to 60.");
        break;
    case VID_CONTORNO:
        strcpy(t, gAjustes.contorno ? "ON: the fighters have a dark outline,\nas on the PS2."
                                    : "OFF: the fighters have no outline.");
        break;
    case VID_SOMBRA:
        strcpy(t, gAjustes.sombra == 1 ? "High: the shadow on the ground has\nthe exact shape of the fighter."
                : gAjustes.sombra == 0 ? "Low: a simpler shadow on the ground.\nIt is faster."
                                       : "OFF: no shadow on the ground.");
        break;
    case VID_AURA:
        strcpy(t, gAjustes.aura ? "High: the aura when charging ki, in\nfull resolution."
                                : "Low: the aura when charging ki, in\nlow resolution. It is faster.");
        break;
    case VID_BRILLO:
        strcpy(t, gAjustes.brillo ? "ON: the sun dazzles in the stages\nthat have one."
                                  : "OFF: the sun does not dazzle.");
        break;
    case VID_DESENFOQUE:
        strcpy(t, gAjustes.desenfoque == 0 ? "OFF: the whole stage is sharp."
                : gAjustes.desenfoque == 1 ? "ON: the far part of the stage is\nblurred. The fighters stay sharp."
                                           : "Low: the far part of the stage is\nblurred very lightly.");
        break;
    case VID_EFECTOS:
        strcpy(t, gAjustes.efectos ? "High: attacks, skies and smoke as on\nthe PS2."
                                   : "Low: lighter attacks, skies and smoke,\nif the mod Rendimiento is there.");
        break;
    case VID_CALIDAD:
        strcpy(t, gAjustes.calidad ? "High: no effect is ever left out, even\nif the fight gets slower."
                                   : "Auto: some effects are left out while\nthe PSP can't keep up.");
        break;
    case VID_MAPA:
        strcpy(t, el_mapa() == MAPA_AUTO ? "Auto: full detail with 64 MB Mode on,\nlighter stages without it."
                : el_mapa() ? "Low: lighter stages, with smaller\ntextures. They leave more memory free,\nfor Online on a PSP-1000."
                                : "High: the stages in full detail.");
        break;
    case VID_FILTRO:
        strcpy(t, gAjustes.filtro == 0 ? "OFF: the clean picture of the PSP."
                : gAjustes.filtro == 1 ? "CRT: the lines, phosphors and dark\ncorners of an old TV. Fights may be\na little slower."
                                       : "PS2: the slightly soft picture of a\nPS2 on a TV. Fights may be a little\nslower.");
        break;
    case VID_MENUS:
        strcpy(t, gAjustes.menus43 == 2 ? "Stretched: the PS2 menus pulled wide\nto fill the whole screen."
                                 : gAjustes.menus43 ? "4:3: the menus as on the PS2, with\nblack bars at the sides."
                                   : "16:9: the menus fill the screen of\nthe PSP.");
        break;
    case VID_INTRO:
        strcpy(t, gAjustes.pelis43 ? "4:3: the movies as on the PS2, with\nlight at the sides."
                                   : "16:9: the 4:3 movies are stretched to\nfill the screen. Nothing is cut.");
        break;
    default:
        strcpy(t, "Go back to PSP Settings.");
        break;
    }
}

static void explicar(void)
{
    s32 huecos[2];
    char t[160];
    s32 mods, archivos;

    if (sVideo) {
        explicar_video(t);
        goto poner;
    }
    switch (sFila) {
    case FILA_NOMBRE:
        strcpy(t, "Username: the name other players see\nonline and in ad hoc. Up to 15\nletters.");
        break;
    case FILA_IDIOMA:
        strcpy(t, "Text: the language of the texts. The\npictures with words change from the\nnext screen. The voices stay.");
        break;
    case FILA_SUBTITULOS:
        strcpy(t, gAjustes.subtitulos == 0 ? "PS2: the subtitles of the story\nfights, as in the original game."
                : gAjustes.subtitulos == 1 ? "Big: larger subtitles in the story\nfights, easier to read."
                                           : "OFF: no subtitles in the story\nfights. The voices are still heard.");
        break;
    case FILA_VIDEO:
        strcpy(t, "Video: the frame rate, the effects of\nthe fights and the screen.");
        break;
    case FILA_AUTO:
        strcpy(t, gAjustes.autoguardar ? "ON: the game saves by itself after\nfights and changes, once you have\na save."
                                       : "OFF: the game asks before saving,\nas on the PS2.");
        break;
    case FILA_CHOQUES:
        strcpy(t, gAjustes.choque_boton ? "Square: press it fast to win beam\nand rush clashes."
                                        : "Stick: turn it round to win beam\nand rush clashes, as on the PS2.");
        break;
    case FILA_CPU:
        strcpy(t, gAjustes.cpu == 0 ? "Normal: the CPU level is the one set\nin the game's own menus."
                : gAjustes.cpu == 1 ? "Hard: smarter than Very Strong.\nMore Z-Counters and vanishing."
                                    : "Extreme: smarter still. The CPU\ncounters about half your hits.");
        break;
    case FILA_RELOJ:
        strcpy(t, gAjustes.reloj == 0 ? "333 MHz: the normal full speed of\nthe PSP."
                : gAjustes.reloj == 1 ? "222 MHz: the battery lasts longer,\nbut fights are slower."
                                      : "443 MHz: overclock, only in fights\nand with ARK-5. It may crash, and\nthe PSP can't sleep in the fight.");
        break;
    case FILA_64:
        strcpy(t, gAjustes.mem64 ? "ON: fights use all 64 MB: the stage\nand the shading always stay. The PSP\ncan't sleep in the fight."
                                 : "OFF: fights use the memory of a\nPSP-1000. The PSP can sleep.");
        break;
    case FILA_TODO:
        strcpy(t, sAviso == 1 ? "Done: every fighter, stage, song\nand item, and 9,999,999 Zenni."
                : sAviso == 2 ? "Done: your own unlocks and Zenni\nare back."
                : sAviso == 3 ? "The copy of your save from before\nis missing: nothing was changed."
                : sAviso == 4 ? "Your save could not be copied, so\nnothing was changed."
                : gAjustes.todo ? "ON: everything is unlocked. OFF\ngives back your own unlocks."
                                : "OFF: your own unlocks. ON unlocks\neverything and keeps a copy of\nyour save to undo it.");
        break;
    case FILA_MODS:
        mods = Mods_Cuantos(&archivos);
        if (mods == 0)
            strcpy(t, "Mods: put them in the folder mods,\nnext to the game. None found.");
        else
            strcpy(t, gAjustes.mods ? "Mods: ON. Found: $1 (files: $2).\nThe change is used from the next\nscreen or fight."
                                    : "Mods: OFF. Found: $1 (files: $2).\nThe change is used from the next\nscreen or fight.");
        huecos[0] = mods;
        huecos[1] = archivos;
        sHuecos = huecos;
        break;
    case FILA_DEPURA:
        strcpy(t, gAjustes.depura ? "ON: shows the speed and the memory\nin use, in the menus and in fights."
                                  : "OFF: the speed and the memory in\nuse are not shown.");
        break;
    default:
        strcpy(t, "Go back to the options.");
        break;
    }
poner:
    sTurno ^= 1;
    texto_a(sTextos[sTurno], t);
    sHuecos = NULL;
    gOption->voiceLine = 39 + sTurno;
}

/* ---- Página ---- */

void Ajustes_Abrir(void)
{
    sAbierta = 1;
    sFila = sTope = sVideo = 0;
    sAviso = 0;
    cambiar_titulo(1);
    Snd_PlaySe(1, 1);
    explicar();
}

/* La página «Video»: al cerrarla se vuelve a la otra, en su fila. */
static void paso_video(u32 pulsado, u32 repite)
{
    if ((pulsado & (PADG_TRIANGLE | PADG_CIRCLE)) || ((pulsado & PADG_CROSS) && sFilaVideo == VID_VOLVER)) {
        sVideo = 0;
        Snd_PlaySe(1, 2);
        explicar();
    } else if (repite & (PADG_UP | PADG_DOWN)) {
        sFilaVideo = (sFilaVideo + (repite & PADG_DOWN ? 1 : VID_FILAS - 1)) % VID_FILAS;
        Snd_PlaySe(1, 0);
        explicar();
    } else if ((pulsado & (PADG_LEFT | PADG_RIGHT | PADG_CROSS)) && sFilaVideo != VID_VOLVER) {
        static s32 *const VALOR[VID_VOLVER] = { NULL, &gAjustes.fps30, &gAjustes.contorno, &gAjustes.sombra, &gAjustes.aura, &gAjustes.brillo, &gAjustes.desenfoque,
                                                &gAjustes.efectos, &gAjustes.calidad, &gAjustes.mapa, &gAjustes.filtro, &gAjustes.menus43, &gAjustes.pelis43 };
        const s32 atras = (pulsado & PADG_LEFT) != 0;

        if (sFilaVideo == VID_MAPA && !Memoria64_Hay())
            return;                     /* en una PSP-1000 no se cambia */
        if (sFilaVideo == VID_PRESET) {
            static const u8 SIGUE[2][4] = { { 2, 0, 3, 1 }, { 1, 3, 0, 2 } };   /* Fidelity, Performance, Custom, PS2 */

            poner_preset(SIGUE[atras][gAjustes.preset]);
        } else {
            const s32 tres = sFilaVideo == VID_SOMBRA || sFilaVideo == VID_DESENFOQUE || sFilaVideo == VID_FILTRO || sFilaVideo == VID_MENUS || sFilaVideo == VID_MAPA;
            s32 *v = VALOR[sFilaVideo];

            if (gAjustes.preset == 0 && sFilaVideo != VID_CALIDAD && sFilaVideo != VID_MAPA)
                gAjustes.calidad = 1;   /* el Auto era del preset */
            *v = !tres ? !*v : (*v + (atras ? 2 : 1)) % 3;
            if (sFilaVideo != VID_MAPA)     /* los mapas van aparte de los presets */
                gAjustes.preset = 2;        /* Custom */
        }
        guardar();
        Snd_PlaySe(1, 1);
        explicar();
    }
}

s32 Ajustes_Paso(void)
{
    u32 pulsado = gPad[0].gamePressed, repite = gPad[0].gameRepeat;

    if (sEscribiendo) {
        const s32 r = Teclado_Paso();

        if (r == 1)
            return 1;
        sEscribiendo = 0;
        if (r == 2)
            guardar();
        explicar();
        return 1;                       /* el botón que ha cerrado el teclado no es para el menú */
    }

    if (sVideo) {
        paso_video(pulsado, repite);
        return 1;
    }
    if ((pulsado & (PADG_TRIANGLE | PADG_CIRCLE)) || ((pulsado & PADG_CROSS) && sFila == FILA_VOLVER)) {
        sAbierta = 0;
        cambiar_titulo(0);
        Snd_PlaySe(1, 2);
        return 0;
    }
    if (repite & (PADG_UP | PADG_DOWN)) {
        do
            sFila = (sFila + (repite & PADG_DOWN ? 1 : FILAS - 1)) % FILAS;
        while (sFila == FILA_64 && !Memoria64_Hay());
        sAviso = 0;
        Snd_PlaySe(1, 0);
        explicar();
    } else if (sFila == FILA_NOMBRE) {
        if (pulsado & PADG_CROSS) {
            sEscribiendo = Teclado_Abrir("Username", gAjustes.nombre, sizeof gAjustes.nombre);
            Snd_PlaySe(1, sEscribiendo ? 1 : 2);
        }
    } else if (sFila == FILA_VIDEO) {
        if (pulsado & PADG_CROSS) {
            sVideo = 1;
            sFilaVideo = sTopeVideo = 0;
            Snd_PlaySe(1, 1);
            explicar();
        }
    } else if ((pulsado & (PADG_LEFT | PADG_RIGHT | PADG_CROSS)) && sFila != FILA_VOLVER) {
        s32 bien = 1;

        if (sFila == FILA_TODO) {
            bien = cambiar_todo();
        } else if (sFila == FILA_IDIOMA) {
            const s32 antes = gAjustes.idioma;

            do
                gAjustes.idioma = (gAjustes.idioma + (pulsado & PADG_LEFT ? IDIOMAS - 1 : 1)) % IDIOMAS;
            while (!Idioma_Hay(gAjustes.idioma));
            bien = gAjustes.idioma != antes;
        }
        else if (sFila == FILA_SUBTITULOS)
            gAjustes.subtitulos = (gAjustes.subtitulos + (pulsado & PADG_LEFT ? 2 : 1)) % 3;
        else if (sFila == FILA_AUTO)
            gAjustes.autoguardar = !gAjustes.autoguardar;
        else if (sFila == FILA_CHOQUES)
            gAjustes.choque_boton = !gAjustes.choque_boton;
        else if (sFila == FILA_CPU)
            gAjustes.cpu = (gAjustes.cpu + (pulsado & PADG_LEFT ? 2 : 1)) % 3;
        else if (sFila == FILA_RELOJ)      /* 222, 333, 443 */
            gAjustes.reloj = SIGUE_RELOJ[(pulsado & PADG_LEFT) != 0][gAjustes.reloj];
        else if (sFila == FILA_DEPURA)
            gAjustes.depura = !gAjustes.depura;
        else if (sFila == FILA_64)
            gAjustes.mem64 = !gAjustes.mem64;
        else
            gAjustes.mods = !gAjustes.mods;
        if (bien)
            guardar();
        Snd_PlaySe(1, bien ? 1 : 2);
        explicar();
    }
    return 1;
}

/* Una fila como las del juego: una cápsula con su borde claro, de arriba a abajo en franjas de dos líneas para que el color cambie poco a
 * poco. Los extremos son medias circunferencias en la pantalla, donde la x mide 17/24 y la y 17/28 de lo que aquí. */
#define FRANJA 2

static f32 hueco(f32 y, f32 radio)
{
    f32 d = radio - y;                  /* al centro */

    return (radio - sqrtf(d * d < radio * radio ? radio * radio - d * d : 0.0f)) * (24.0f / 28.0f);
}

static void capa(f32 x0, f32 y0, f32 x1, f32 alto, const u8 arriba[3], const u8 abajo[3], s32 a)
{
    const f32 r = alto * 0.5f;
    f32 y;

    for (y = 0; y < alto; y += FRANJA) {
        const f32 y2 = y + FRANJA < alto ? y + FRANJA : alto, h = hueco(y, r), h2 = hueco(y2, r), k = (y + y2) * 0.5f / alto;
        const f32 pt[4][2] = { { x0 + h, y0 + y }, { x1 - h, y0 + y }, { x0 + h2, y0 + y2 }, { x1 - h2, y0 + y2 } };
        const s32 color[4] = { arriba[0] + (abajo[0] - arriba[0]) * k, arriba[1] + (abajo[1] - arriba[1]) * k,
                               arriba[2] + (abajo[2] - arriba[2]) * k, a };

        Dib_Plano(pt, color, 0);
    }
}

static void capsula(f32 x0, f32 y0, f32 x1, f32 alto, s32 marcada)
{
    static const u8 COLORES[2][4][3] = {
        { { 150, 176, 232 }, { 92, 120, 196 }, { 58, 82, 164 }, { 26, 40, 104 } },
        { { 255, 255, 255 }, { 255, 232, 150 }, { 255, 252, 206 }, { 240, 200, 64 } },
    };
    const u8 (*c)[3] = COLORES[marcada];

    capa(x0, y0, x1, alto, c[0], c[1], 0x80);
    capa(x0 + 3, y0 + 3, x1 - 3, alto - 6, c[2], c[3], 0x80);
}

static void pintar_letrero(const void *ent, s32 tx, s32 ty, s32 ancho, f32 x, f32 y)
{
    static const s32 BLANCO[4] = { 0x80, 0x80, 0x80, 0x80 };
    s32 i;
    DibVert v[4];

    for (i = 0; i < 4; i++) {
        v[i].x = x + (i & 1 ? ancho : 0);
        v[i].y = y + (i & 2 ? 32 : 0);
        v[i].u = tx + (i & 1 ? ancho : 0);
        v[i].v = ty + (i & 2 ? 32 : 0);
    }
    Dib_Textura(ent, ent, v, BLANCO, 0);
}

/* centrado: x es el centro */
static void letrero(s32 cual, s32 marcado, f32 x, f32 y, s32 centrado)
{
    const s32 video = cual >= LV_VIDEO, n = video ? cual - LV_VIDEO + (marcado ? LV_CUANTOS : 0) : cual + (marcado ? L_CUANTOS : 0);
    const s32 ancho = video ? sLetrerosVideo[n].ancho : sLetreros[n].ancho;
    const s32 tx = video ? sLetrerosVideo[n].x : sLetreros[n].x, ty = video ? sLetrerosVideo[n].y : sLetreros[n].y;

    pintar_letrero((video ? sPropiaVideo : sPropia)[marcado != 0], tx, ty, ancho, centrado ? x - ancho * 0.5f : x, y);
}

#define ALTO_CAPSULA 28
#define ALTO_FILA 29
#define VISTAS 8                /* las filas que caben; debajo, siempre, «Back» */

s32 Ajustes_Abierta(void)
{
    return sAbierta;
}

/* Un nombre no se puede llevar dibujado: va con la fuente de los textos del juego, con los colores de los letreros. */
static void escribir(char *texto, s32 marcado, f32 x, f32 y)
{
    const FontStyle antes = gFontStyle;
    const s32 w = Font_GetWidthAscii(texto);
    const f32 escala = w * 1.15f > 170 ? 170.0f / w : 1.15f;

    gFontStyle.scale = escala;
    gFontStyle.shadowMode = FONT_SHADOW_OUTLINE8;
    gFontStyle.shadowColor = marcado ? 0x80102050 : 0x80601848;
    gFontStyle.shadowDx = gFontStyle.shadowDy = 1;
    gFontStyle.align = FONT_ALIGN_CENTER;
    gFontStyle.color = marcado ? 0x8060C8FF : 0x80F0E0F0;
    Font_PrintAsciiAt(x, y + (ALTO_CAPSULA - (s32)(Font_GetGlyphHeight() * escala)) / 2, texto);
    gFontStyle = antes;
    Font_FlushAll();
}

/* Hay más filas hacia arriba (-1) o hacia abajo (1). */
static void flecha(f32 x, f32 y, s32 hacia)
{
    static const s32 COLOR[2][4] = { { 26, 40, 104, 0x80 }, { 255, 232, 150, 0x80 } };
    s32 i;

    for (i = 0; i < 2; i++) {
        const f32 m = i ? 0 : 3, a = 11 + m, b = 6 + m;
        const f32 pt[4][2] = { { x - a, y - b * hacia }, { x + a, y - b * hacia }, { x, y + b * hacia }, { x, y + b * hacia } };

        Dib_Plano(pt, COLOR[i], 0);
    }
}

static s32 letra_del_valor(s32 fila)
{
    switch (fila) {
    case FILA_SUBTITULOS:
        return gAjustes.subtitulos == 0 ? L_PS2 : gAjustes.subtitulos == 1 ? L_GRANDES : L_NO;
    case FILA_CHOQUES:
        return gAjustes.choque_boton ? L_CUADRADO : L_STICK;
    case FILA_AUTO:
        return gAjustes.autoguardar ? L_SI : L_NO;
    case FILA_CPU:
        return L_NORMAL + gAjustes.cpu;
    case FILA_RELOJ:
        return gAjustes.reloj == 0 ? L_333 : gAjustes.reloj == 1 ? L_222 : L_443;
    case FILA_64:
        return gAjustes.mem64 ? L_SI : L_NO;
    case FILA_TODO:
        return gAjustes.todo ? L_SI : L_NO;
    case FILA_DEPURA:
        return gAjustes.depura ? L_SI : L_NO;
    default:
        return gAjustes.mods ? L_SI : L_NO;
    }
}

#define L_MAPA 250              /* un nombre de dos letreros: «Map» y «Quality» */
#define SIN_VALOR (-1)
#define EL_NOMBRE (-2)
#define EL_IDIOMA (-3)

/* Las `n` filas de una página, de ocho en ocho, y «Back», que es la que va detrás (`marcada` = n). */
static void dibujar_lista(const u8 *nombre, const s32 *valor, s32 n, s32 marcada, s32 *tope, f32 centro)
{
    const f32 abajo = 64 + VISTAS * ALTO_FILA;
    const s32 vista = marcada < n ? marcada : n - 1;    /* al bajar hasta «Back» se ven las últimas */
    s32 i;

    if (vista < *tope)
        *tope = vista;
    if (vista >= *tope + VISTAS)
        *tope = vista - VISTAS + 1;
    Rec_Fijar(ANC_CENTRO);
    for (i = *tope; i < n && i < *tope + VISTAS; i++) {
        const s32 marcado = i == marcada;
        const f32 y = 64 + (i - *tope) * ALTO_FILA;

        capsula(72 + (marcado ? 0 : 12), y, 488, ALTO_CAPSULA, marcado);
        if (nombre[i] == L_MAPA && sPropios) {
            letrero(L_FPS, marcado, 102, y, 0);
        } else if (nombre[i] == L_MAPA) {
            pintar_letrero(sPropia[marcado], MAPA_X, MAPA_Y, MAPA_ANCHO, 102, y);
            letrero(LV_CALIDAD, marcado, 102 + MAPA_ANCHO - 4, y, 0);
        } else {
            letrero(nombre[i], marcado, 102, y, 0);
        }
        if (valor[i] == EL_NOMBRE)
            escribir(gAjustes.nombre, marcado, 386, y);
        else if (valor[i] == EL_IDIOMA)
            escribir((char *)Idioma_Nombre(gAjustes.idioma), marcado, 386, y);
        else if (valor[i] != SIN_VALOR)
            letrero(valor[i], marcado, centro, y, 1);
    }
    capsula(180, abajo, 380, ALTO_CAPSULA, marcada == n);
    letrero(L_VOLVER, marcada == n, 280, abajo, 1);
    if (*tope > 0)
        flecha(280, 54, -1);
    if (*tope + VISTAS < n)
        flecha(440, abajo + 14, 1);
    Rec_Quitar();
}

static void dibujar_video(void)
{
    static const u8 NOMBRE[VID_VOLVER] = { LV_PRESET, LV_FPS, LV_CONTORNO, LV_SOMBRA, LV_AURA, LV_BRILLO, L_DESENFOQUE, LV_EFECTOS, LV_CALIDAD, L_MAPA, L_FILTRO, L_MENUS, LV_INTRO };
    static const u8 PRESET[4] = { LV_RENDIMIENTO, LV_FIDELIDAD, LV_PROPIO, L_PS2 }, SOMBRA[3] = { LV_BAJO, LV_ALTO, L_NO }, DESENFOQUE[3] = { L_NO, L_SI, LV_BAJO };
    static const u8 FILTRO[3] = { L_NO, L_CRT, L_PS2 }, MENUS[3] = { L_169, L_43, L_LLENA };
    const s32 valor[VID_VOLVER] = {
        PRESET[gAjustes.preset], gAjustes.fps30 ? L_30 : LV_60, gAjustes.contorno ? L_SI : L_NO, SOMBRA[gAjustes.sombra], gAjustes.aura ? LV_ALTO : LV_BAJO,
        gAjustes.brillo ? L_SI : L_NO, DESENFOQUE[gAjustes.desenfoque], gAjustes.efectos ? LV_ALTO : LV_BAJO, gAjustes.calidad ? LV_ALTO : L_AUTO, el_mapa() == MAPA_AUTO ? L_AUTO : el_mapa() ? LV_BAJO : LV_ALTO,
        FILTRO[gAjustes.filtro], MENUS[gAjustes.menus43], gAjustes.pelis43 ? L_43 : L_169,
    };

    dibujar_lista(NOMBRE, valor, VID_VOLVER, sFilaVideo, &sTopeVideo, 384);
}

void Ajustes_Dibujar(void)
{
    static const u8 NOMBRE[FILA_VOLVER] = { L_NOMBRE, L_IDIOMA, LV_VIDEO, L_SUBTITULOS, L_CHOQUES, L_CPU, L_RELOJ, L_64, L_GUARDAR, L_TODO, L_MODS, L_DEPURA };
    u8 nombre[FILA_VOLVER];
    s32 valor[FILA_VOLVER], i, n = 0, marcada = 0;

    if (!sAbierta || sEntradas == NULL || sEscribiendo)     /* debajo del teclado no se leería */
        return;
    if (sVideo) {
        dibujar_video();
        return;
    }
    for (i = 0; i < FILA_VOLVER; i++) {
        if (i == FILA_64 && !Memoria64_Hay())
            continue;
        if (i == sFila)
            marcada = n;
        nombre[n] = NOMBRE[i];
        valor[n++] = i == FILA_NOMBRE ? EL_NOMBRE : i == FILA_IDIOMA ? EL_IDIOMA : i == FILA_VIDEO ? SIN_VALOR : letra_del_valor(i);
    }
    dibujar_lista(nombre, valor, n, sFila == FILA_VOLVER ? n : marcada, &sTope, 396);
}
