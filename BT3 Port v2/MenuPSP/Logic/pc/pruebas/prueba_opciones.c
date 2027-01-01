/* Pruebas de la pantalla de opciones original, con guiones de botones, el guardado de PC y el mezclador de verdad. Cada escenario va en
 * su propio proceso y con su propia carpeta, y se ejecutan a la vez.
 * Uso: prueba_opciones [escenario] */
#define _GNU_SOURCE
#include <assert.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/wait.h>
#include <unistd.h>

#include "../../psp/ajustes.h"
#include "../../psp/consola.h"
#include "../../psp/guardado.h"
#include "../../psp/programa.h"
#include "../../psp/respaldo.h"
#include "../../psp/sonido.h"
#include "../dib_anota.h"
#include "guion.h"
#include "menu/menu_x.h"
#include "sys/pad.h"
#include "sys/save.h"

typedef struct {
    s32 a[8];
    s32 mode, state, choice, timer, msg;
} FlujoVisto;
extern FlujoVisto *gMcFlow;
s32 Dialog_IsOpen(void);
void Voice_Play(s32 voice, s32 id, s32 vol, s32 pan);
s32 Heap_GetFreeSize(void);
s32 McCard_Checksum(u32 *buf, s32 size, s32 write);

static char carpeta[64], ruta_partida[96], datos_juego[512];
static SaveData guardada;
static u32 ultima_voz, ultima_musica;
static s32 flujos, cancelaciones;

/* Lo que pide el juego al sonido lo anota sonido.c. */
void Registro(const char *formato, ...)
{
    char linea[200];
    va_list args;
    s32 voz;
    u32 id;

    va_start(args, formato);
    vsnprintf(linea, sizeof linea, formato, args);
    va_end(args);
    if (sscanf(linea, "Voice_Play %d 0x%X", &voz, &id) == 2 && voz == 0)
        ultima_voz = id;
    else if (sscanf(linea, "Bgm_Play 0x%X", &id) == 1)
        ultima_musica = id;
    else if (strcmp(linea, "Snd_PlaySe 1 2") == 0)
        cancelaciones++;
}

void Error_Archivo(const char *nombre)
{
    fprintf(stderr, "Error_Archivo: %s\n", nombre);
    exit(1);
}

/* ---- Lo que suena en cada cuadro ---- */

static s32 dibujos;                 /* del último cuadro */
static s32 fuerza, desiguales;      /* el mayor valor, y cuántas muestras no son iguales en los dos lados */

static void sonar_cuadro(void)
{
    static s16 bloque[2 * SONIDO_BLOQUE];
    static s32 mezcladas;
    s32 i;

    while (mezcladas < (s64)gAnotaCuadros * SONIDO_HZ * 1001 / 60000) {
        Sonido_Leer();
        Sonido_Leer();
        Sonido_Mezclar(bloque, SONIDO_BLOQUE);
        for (i = 0; i < SONIDO_BLOQUE; i++) {
            fuerza = abs(bloque[2 * i]) > fuerza ? abs(bloque[2 * i]) : fuerza;
            desiguales += bloque[2 * i] != bloque[2 * i + 1];
        }
        mezcladas += SONIDO_BLOQUE;
    }
}

/* Una voz a la derecha del todo: en mono suena igual en los dos lados. */
static void voz_a_un_lado(void)
{
    Voice_Play(1, 0x873A, 0x80, 0x40);
    desiguales = fuerza = 0;
}

/* ---- Moverse ---- */

#define FLUJO (gMcFlow != NULL && gMcFlow->state != 0)
#define PREGUNTA(n) (FLUJO && gMcFlow->msg == (n) && Dialog_IsOpen() && gMcFlow->choice == 0)
#define LISTA (gOption != NULL && (gOption->flash[0].flags & MFLASH_PAD) && !gOption->mcBusy && gOption->started)
#define TOCA(boton) ESPERA(LISTA); CUADROS(2); PULSA(boton); CUADROS(2)
#define BAJA_A(fila) while (gOption->cursor != (fila)) { TOCA(PAD_DOWN); }
#define ABRE_PAGINA(fila) BAJA_A(fila); TOCA(PAD_CROSS); assert(gOption->state == (fila)); ESPERA(LISTA)
#define ABRE(fila) BAJA_A(fila); TOCA(PAD_CROSS); assert(gOption->state == (fila)); ESPERA(LISTA)
#define SIN_VOZ ESPERA(Voice_GetStat(0) == SONIDO_TERMINADO)
/* Desde la primera página: cancelar lleva a EXIT, y otra vez, fuera */
#define SALIR() TOCA(PAD_TRIANGLE); assert(gOption->cursor == OPT_ITEM_EXIT); TOCA(PAD_TRIANGLE)
#define DI_SI(n) ESPERA(PREGUNTA(n)); CUADROS(3); PULSA(PAD_LEFT); CUADROS(3); PULSA(PAD_CROSS)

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

static void hay_partida(void)
{
    FILE *f;

    guardada = *gSaveData;
    guardada.bgmVolume = 0;
    guardada.seVolume = 3;
    guardada.soundMode = 1;
    guardada.money = 4321;
    McCard_Checksum((u32 *)&guardada, sizeof guardada, 1);
    f = fopen(ruta_partida, "wb");
    assert(f != NULL && fwrite(&guardada, sizeof guardada, 1, f) == 1);
    fclose(f);
}

/* ---- Escenarios ---- */

static u32 recorrer(void)
{
    static const s32 FILAS[3] = { OPT_ITEM_SCREEN, OPT_ITEM_SOUND, OPT_ITEM_CTRL };
    static s32 i;

    GUION;
    ESPERA(LISTA);
    assert(gProgress->mode == 62 && gOption->page == 0 && gOption->cursor == OPT_ITEM_SAVE);
    assert(ultima_musica == 0x10B18 && ultima_voz == 0x873A + 0x55C);
    for (i = 0; i < 3; i++) {
        ABRE_PAGINA(FILAS[i]);
        assert(gOption->page == i + 1);
        CUADROS(60);
        assert(dibujos > 40);
        TOCA(PAD_TRIANGLE);
        assert(gOption->page == 0 && gOption->state == OPT_ST_TOP && gOption->cursor == FILAS[i]);
    }
    /* guardar y cargar, y cancelar */
    BAJA_A(OPT_ITEM_SAVE);
    TOCA(PAD_CROSS);
    assert(gOption->state == OPT_ITEM_SAVE);
    TOCA(PAD_TRIANGLE);
    assert(gOption->state == OPT_ST_TOP);
    SALIR();
    ESPERA(gMainMenu != NULL);
    assert(gOption == NULL && gMenuArc10 == NULL && gProgress->mode == 4);
    FIN_GUION;
}

static u32 volumen(void)
{
    static s32 i, musica;

    GUION;
    ABRE_PAGINA(OPT_ITEM_SOUND);
    ABRE(OPT_ITEM_VOLUME);
    SIN_VOZ;
    CUADROS(20);
    fuerza = 0;
    CUADROS(60);
    musica = fuerza;
    assert(musica > 500);
    for (i = 8; i >= 0; i--) {
        TOCA(PAD_LEFT);
        assert(gSaveData->bgmVolume == i);
    }
    CUADROS(60);        /* que acabe el efecto del cursor */
    fuerza = 0;
    CUADROS(60);
    assert(gSaveData->bgmVolume == 0 && fuerza == 0);
    TOCA(PAD_RIGHT);
    CUADROS(60);
    fuerza = 0;
    CUADROS(60);
    assert(gSaveData->bgmVolume == 1 && fuerza > 0 && fuerza < musica * 2 / 3);
    /* los efectos, a 0: el cursor no suena */
    TOCA(PAD_CROSS);
    assert(gOption->dirty && gOption->bgmVolume == 1);
    TOCA(PAD_LEFT);
    TOCA(PAD_DOWN);
    TOCA(PAD_RIGHT);
    assert(gSaveData->seVolume == 0);
    CUADROS(60);
    fuerza = 0;
    TOCA(PAD_CROSS);
    CUADROS(30);
    assert(fuerza == 0 && gOption->seVolume == 0);
    /* cancelar deja lo último confirmado, no lo que se estaba probando */
    TOCA(PAD_TRIANGLE);
    assert(gOption->state == OPT_ITEM_SOUND && gSaveData->bgmVolume == 1 && gSaveData->seVolume == 0);
    FIN_GUION;
}

static u32 mono(void)
{
    GUION;
    ABRE_PAGINA(OPT_ITEM_SOUND);
    voz_a_un_lado();
    CUADROS(60);
    assert(fuerza > 0 && desiguales > 0);
    ABRE(OPT_ITEM_STEREO);
    assert(gOption->value == 0);
    TOCA(PAD_RIGHT);
    TOCA(PAD_CROSS);
    assert(gSaveData->soundMode == 1 && gOption->dirty);
    CUADROS(10);
    voz_a_un_lado();
    CUADROS(60);
    assert(fuerza > 0 && desiguales == 0);
    FIN_GUION;
}

static u32 idioma(void)
{
    GUION;
    ABRE_PAGINA(OPT_ITEM_SOUND);
    assert(gSaveData->flags & SAVE_FLAG_VOICE);
    assert(ultima_voz == 0x873A + 0x55C + 11);
    ABRE(OPT_ITEM_VOICE);
    assert(ultima_voz == 0x873A + 0x55C + 18 && gOption->value == 0);
    TOCA(PAD_RIGHT);
    TOCA(PAD_CROSS);                                    /* Japanese */
    assert(!(gSaveData->flags & SAVE_FLAG_VOICE));
    TOCA(PAD_DOWN);
    assert(gOption->cursor == OPT_ITEM_SND_RESET && ultima_voz == 0x873A + 10);
    CUADROS(30);
    assert(Voice_GetStat(0) == SONIDO_SONANDO);         /* la voz está en voces.bin */
    ABRE(OPT_ITEM_VOICE);
    TOCA(PAD_LEFT);
    TOCA(PAD_CROSS);                                    /* English */
    assert(gSaveData->flags & SAVE_FLAG_VOICE);
    TOCA(PAD_UP);
    assert(ultima_voz == 0x873A + 0x55C + 17);
    FIN_GUION;
}

static u32 cancion(void)
{
    static s32 i;

    GUION;
    ABRE_PAGINA(OPT_ITEM_SOUND);
    ABRE(OPT_ITEM_BGM);
    assert(gOption->bgmCount == 20 && gOption->bgmIds[2] == 2);     /* las que enseña el original, todas abiertas */
    SIN_VOZ;
    CUADROS(60);
    fuerza = 0;
    CUADROS(30);
    assert(fuerza == 0);                                /* la música de la pantalla se ha parado */
    TOCA(PAD_DOWN);
    TOCA(PAD_DOWN);
    TOCA(PAD_CROSS);
    assert(gOption->bgmCursor == 2 && ultima_musica == 0x10B16u + gOption->bgmIds[2]);
    CUADROS(90);
    fuerza = 0;
    CUADROS(60);
    assert(fuerza > 500);
    for (i = 3; i < 20; i++) {
        TOCA(PAD_DOWN);
    }
    TOCA(PAD_DOWN);                                     /* la última no da la vuelta */
    TOCA(PAD_CROSS);
    assert(gOption->bgmCursor == 19 && gOption->bgmTop == 14 && ultima_musica == 0x10B16 + 19);
    assert(gAjustes.cancion == 19 && Ajustes_Cancion(0) == 19);     /* la última que se ha puesto es la de las peleas */
    TOCA(PAD_TRIANGLE);
    assert(gOption->state == OPT_ITEM_SOUND && ultima_musica == 0x10B18);
    FIN_GUION;
}

/* Hasta la pregunta Normal / Custom del mando 1 */
#define ABRE_CONTROLES()                                    \
    ABRE_PAGINA(OPT_ITEM_CTRL);                             \
    ABRE(OPT_ITEM_KEYS);                                    \
    TOCA(PAD_DOWN);                                         \
    assert(gOption->state == OPT_ST_KEYS_PAD)

static u32 controles(void)
{
    static const s32 ESPERADAS[8] = { 1, 2, 3, 0, 4, 5, 6, 7 };
    static s32 mando2[8];

    GUION;
    ESPERA(LISTA);
    memcpy(mando2, gSaveData->key[1], sizeof mando2);
    ABRE_CONTROLES();
    assert(gOption->value == 0);
    TOCA(PAD_RIGHT);                                    /* Custom */
    assert((gSaveData->flags & SAVE_FLAG_PAD_B(0)) && gOption->value == 1);
    TOCA(PAD_CROSS);
    assert(gOption->state == OPT_ST_KEYS_EDIT && gOption->keyRow == 3);
    CUADROS(5);
    PULSA_CON(PAD_CROSS, PAD_CROSS);                    /* primero se mantiene ×, y después la dirección */
    PULSA_CON(PAD_CROSS, PAD_RIGHT);                    /* △: de 3 a 0, y quien tenía 0 (□) se queda con 3 */
    CUADROS(5);
    assert(gSaveData->keyEdit[0][3] == 0 && gSaveData->keyEdit[0][2] == 3);
    TOCA(PAD_RIGHT);                                    /* a la otra columna: ○ */
    assert(gOption->keyRow == 0);
    PULSA_CON(PAD_CROSS, PAD_CROSS);
    PULSA_CON(PAD_CROSS, PAD_LEFT);                     /* de 2 a 1, y × se queda con 2 */
    CUADROS(5);
    TOCA(PAD_TRIANGLE);
    TOCA(PAD_UP);
    assert(gOption->state == OPT_ITEM_KEYS && gOption->dirty);
    assert(memcmp(gSaveData->key[0], ESPERADAS, sizeof ESPERADAS) == 0);
    assert(memcmp(gSaveData->key[0], gSaveData->keyEdit[0], sizeof ESPERADAS) == 0);
    assert(memcmp(gSaveData->key[1], mando2, sizeof mando2) == 0);
    FIN_GUION;
}

static void con_controles_cambiados(void)
{
    static const s32 OTRAS[8] = { 3, 0, 1, 2, 4, 5, 6, 7 };

    memcpy(gSaveData->key[0], OTRAS, sizeof OTRAS);
    memcpy(gSaveData->keyEdit[0], OTRAS, sizeof OTRAS);
    gSaveData->flags |= SAVE_FLAG_PAD_B(0);
}

static u32 controles_normal(void)
{
    static const s32 NORMAL[8] = { 2, 1, 0, 3, 4, 5, 6, 7 };

    GUION;
    ABRE_CONTROLES();
    assert(gOption->value == 1);
    TOCA(PAD_LEFT);
    assert(!(gSaveData->flags & SAVE_FLAG_PAD_B(0)));
    TOCA(PAD_UP);
    assert(memcmp(gSaveData->key[0], NORMAL, sizeof NORMAL) == 0);
    FIN_GUION;
}

static u32 filas_desactivadas(void)
{
    static SaveData antes;
    static s32 antes_se;

    GUION;
    ESPERA(LISTA);
    antes = *gSaveData;
    ABRE_PAGINA(OPT_ITEM_SCREEN);
    BAJA_A(OPT_ITEM_ADJUST);
    assert(ultima_voz == 0x873A + 0x55C + 9);           /* el guía la explica */
    antes_se = cancelaciones;
    TOCA(PAD_CROSS);
    assert(gOption->state == OPT_ITEM_SCREEN && cancelaciones == antes_se + 1);
    TOCA(PAD_TRIANGLE);
    ABRE_PAGINA(OPT_ITEM_CTRL);
    assert(gOption->cursor == OPT_ITEM_KEYS);
    TOCA(PAD_DOWN);                                     /* la vibración no sale: solo queda Default */
    assert(gOption->cursor == OPT_ITEM_CTRL_RESET);
    TOCA(PAD_UP);
    assert(gOption->cursor == OPT_ITEM_KEYS);
    ABRE(OPT_ITEM_KEYS);
    antes_se = cancelaciones;
    TOCA(PAD_RIGHT);
    TOCA(PAD_LEFT);
    assert(gOption->state == OPT_ITEM_KEYS && gOption->pad == 0 && gOption->value == 0 && cancelaciones == antes_se + 2);
    TOCA(PAD_TRIANGLE);
    TOCA(PAD_TRIANGLE);
    assert(memcmp(gSaveData, &antes, sizeof antes) == 0 && !gOption->dirty);
    FIN_GUION;
}

static u32 salir_sin_cambios(void)
{
    GUION;
    ABRE_PAGINA(OPT_ITEM_SOUND);
    ABRE(OPT_ITEM_STEREO);
    TOCA(PAD_CROSS);                                    /* confirmar lo que ya estaba no es un cambio */
    TOCA(PAD_TRIANGLE);
    SALIR();
    ESPERA(gMainMenu != NULL);
    assert(flujos == 0 && access(ruta_partida, F_OK) != 0);
    FIN_GUION;
}

static u32 salir_con_cambios(void)
{
    static SaveData s;

    GUION;
    ABRE_PAGINA(OPT_ITEM_SOUND);
    ABRE(OPT_ITEM_STEREO);
    TOCA(PAD_RIGHT);
    TOCA(PAD_CROSS);
    TOCA(PAD_TRIANGLE);
    ABRE_PAGINA(OPT_ITEM_SCREEN);
    ABRE(OPT_ITEM_TYPE);                                /* cámara y temblor, que el combate leerá */
    TOCA(PAD_RIGHT);
    TOCA(PAD_CROSS);
    ABRE(OPT_ITEM_SCR2);
    TOCA(PAD_RIGHT);
    TOCA(PAD_CROSS);
    TOCA(PAD_TRIANGLE);
    SALIR();
    DI_SI(0x20);
    ESPERA(gMainMenu != NULL);
    assert(leer_archivo(&s) && Partida_Valida(&s, sizeof s));
    assert(s.soundMode == 1 && s.unk1694 == 1 && s.unk1698 == 1);
    assert(memcmp(&s, gSaveData, sizeof s) == 0);
    FIN_GUION;
}

static u32 cargar(void)
{
    GUION;
    ESPERA(LISTA);
    TOCA(PAD_CROSS);
    TOCA(PAD_RIGHT);
    TOCA(PAD_CROSS);                                    /* Load */
    DI_SI(4);
    ESPERA(FLUJO && gMcFlow->msg == 0x15);
    ESPERA(LISTA);
    assert(memcmp(gSaveData, &guardada, sizeof guardada) == 0);
    SIN_VOZ;
    CUADROS(60);
    fuerza = 0;
    CUADROS(60);
    assert(fuerza == 0);                                /* la música de la guardada está a 0 */
    voz_a_un_lado();
    CUADROS(60);
    assert(fuerza > 0 && desiguales == 0);              /* y es mono */
    FIN_GUION;
}

/* En la fila de restaurar: decir que no, y luego que sí */
#define RESTAURA(fila, sin_cambiar)                         \
    BAJA_A(fila);                                           \
    TOCA(PAD_CROSS);                                        \
    ESPERA(gOption->resetStep == 1 && Dialog_IsOpen());     \
    CUADROS(3);                                             \
    PULSA(PAD_CROSS);                                       \
    ESPERA(gOption->resetStep == 0);                        \
    assert(sin_cambiar);                                    \
    TOCA(PAD_CROSS);                                        \
    ESPERA(gOption->resetStep == 1 && Dialog_IsOpen());     \
    CUADROS(3);                                             \
    PULSA(PAD_LEFT);                                        \
    CUADROS(3);                                             \
    PULSA(PAD_CROSS);                                       \
    ESPERA(gOption->resetStep == 0)

static void todo_cambiado(void)
{
    con_controles_cambiados();
    gSaveData->unk1694 = 2;
    gSaveData->unk1698 = 1;
    gSaveData->soundMode = 1;
    gSaveData->bgmVolume = 2;
    gSaveData->seVolume = 5;
    gSaveData->flags &= ~SAVE_FLAG_VOICE;
}

static u32 restaurar(void)
{
    static const s32 NORMAL[8] = { 2, 1, 0, 3, 4, 5, 6, 7 };
    static s32 libre;

    GUION;
    ABRE_PAGINA(OPT_ITEM_SCREEN);
    RESTAURA(OPT_ITEM_SCR_RESET, gSaveData->unk1694 == 2 && gSaveData->unk1698 == 1);
    assert(gSaveData->unk1694 == 0 && gSaveData->unk1698 == 0 && gOption->dirty);
    TOCA(PAD_TRIANGLE);
    ABRE_PAGINA(OPT_ITEM_SOUND);
    libre = Heap_GetFreeSize();
    RESTAURA(OPT_ITEM_SND_RESET, gSaveData->soundMode == 1 && gSaveData->bgmVolume == 2);
    assert(gSaveData->soundMode == 0 && gSaveData->bgmVolume == 9 && gSaveData->seVolume == 9);
    assert(gSaveData->flags & SAVE_FLAG_VOICE);
    /* el original crea otra ventana en cada pregunta y no libera la anterior: 6 KB cada vez */
    assert(libre - Heap_GetFreeSize() < 2 * 6400);
    TOCA(PAD_TRIANGLE);
    ABRE_PAGINA(OPT_ITEM_CTRL);
    RESTAURA(OPT_ITEM_CTRL_RESET, gSaveData->flags & SAVE_FLAG_PAD_B(0));
    assert(!(gSaveData->flags & SAVE_FLAG_PAD_B(0)) && memcmp(gSaveData->keyEdit[0], NORMAL, sizeof NORMAL) == 0);
    TOCA(PAD_TRIANGLE);
    /* después de preguntar, el guardado sigue funcionando */
    SALIR();
    DI_SI(0x20);
    ESPERA(gMainMenu != NULL);
    FIN_GUION;
}

static s32 en_ajustes(const char *linea)
{
    char ruta[96], leida[80];
    s32 esta = 0;
    FILE *f;

    snprintf(ruta, sizeof ruta, "%s/ajustes_psp.txt", carpeta);
    f = fopen(ruta, "r");
    assert(f != NULL);
    while (fgets(leida, sizeof leida, f) != NULL)
        esta |= strcmp(leida, linea) == 0;
    fclose(f);
    return esta;
}

/* Abre los ajustes con este archivo. */
static void con_archivo(const char *lineas)
{
    char ruta[96];
    FILE *f;

    snprintf(ruta, sizeof ruta, "%s/ajustes_psp.txt", carpeta);
    f = fopen(ruta, "w");
    assert(f != NULL);
    fputs(lineas, f);
    fclose(f);
    snprintf(ruta, sizeof ruta, "%s/", carpeta);
    Ajustes_Iniciar(ruta);
}

/* Un idioma con un solo texto, que no es de ninguna pantalla: solo para que «Text» lo ofrezca (idioma.c). */
static void hay_espanol(void)
{
    static const char *const PARTES[] = { "data", "data/idiomas", "data/idiomas/es" };
    u32 b[12] = { 0, 1, sizeof b, 0, 1, 24, 'x' };
    char ruta[96];
    FILE *f;
    s32 i;

    for (i = 0; i < 3; i++) {
        snprintf(ruta, sizeof ruta, "%s/%s", carpeta, PARTES[i]);
        mkdir(ruta, 0755);
    }
    memcpy(b, "TXT1", 4);
    snprintf(ruta, sizeof ruta, "%s/data/idiomas/es/texto.bin", carpeta);
    f = fopen(ruta, "wb");
    assert(f != NULL && fwrite(b, 1, sizeof b, f) == sizeof b);
    fclose(f);
}

#define FIEL 0x11C600u          /* los bits de Fidelity: 30 FPS, desenfoque, y todo entero */
#define COMO_PS2 0x11E200u      /* y los del preset PS2, con el desenfoque leve */
#define VIDEO(bits) ((bits) & 0x1FE600u)       /* sin el mapa, que va aparte */
#define MAPA_BITS(bits) ((bits) & (1u << 21 | 1u << 25))
extern s32 gPc1000;

/* Los archivos de antes de haber estas opciones, y al final uno a 30 y con los vídeos a pantalla completa. */
static void ajustes_de_antes(void)
{
    assert(gAjustes.pelis43 == 1 && gAjustes.preset == 1 && VIDEO(Ajustes_Bits()) == FIEL && gAjustes.filtro == 2);        /* de fábrica */
    assert(gAjustes.mem64 == 1 && gAjustes.mapa == MAPA_AUTO && MAPA_BITS(Ajustes_Bits()) == 1u << 25);
    gPc1000 = 1;                                                    /* en una PSP-1000, los ligeros elija lo que elija */
    assert(MAPA_BITS(Ajustes_Bits()) == 1u << 21);
    gAjustes.mapa = 0;
    assert(MAPA_BITS(Ajustes_Bits()) == 1u << 21);
    gPc1000 = 0;
    assert(MAPA_BITS(Ajustes_Bits()) == 0);
    gAjustes.mapa = MAPA_AUTO;
    con_archivo("nombre=Prueba\npreset=1\nfps30=0\n");              /* Fidelity, pero a 60 */
    assert(gAjustes.preset == 2 && VIDEO(Ajustes_Bits()) == (FIEL & ~(1u << 9)));
    con_archivo("nombre=Prueba\npreset=0\nfps30=0\ndesenfoque=1\n");    /* Performance con Blur */
    assert(gAjustes.preset == 2 && VIDEO(Ajustes_Bits()) == (1u << 10 | 1u << 14));
    con_archivo("nombre=Prueba\npreset=2\ncontorno=1\ncalidad=0\n");   /* un Custom de antes: su Auto no lo eligió nadie */
    assert(gAjustes.preset == 2 && gAjustes.calidad == 1);
    con_archivo("version=2\nnombre=Prueba\ncancion=17\npreset=2\ncontorno=1\ncalidad=0\n");  /* este sí */
    assert(gAjustes.cancion == 17);
    assert(gAjustes.preset == 2 && gAjustes.calidad == 0);
    con_archivo("nombre=Prueba\nfps30=0\ndesenfoque=0\n");
    assert(gAjustes.preset == 0 && VIDEO(Ajustes_Bits()) == 0);
    hay_espanol();
    con_archivo("nombre=Prueba\nfps30=1\npelis43=0\n");
    assert(gAjustes.preset == 1 && VIDEO(Ajustes_Bits()) == FIEL && gAjustes.pelis43 == 0);
}

#define TECLA(boton) PULSA(boton); CUADROS(4)

/* PSP Settings > Video */
static u32 ajustes_video(void)
{
    static s32 i;
    static u32 bits;

    GUION;
    BAJA_A(OPT_ITEM_VIB);                               /* en la primera página, entre Controller y EXIT */
    TOCA(PAD_DOWN);
    assert(gOption->cursor == OPT_ITEM_EXIT);
    TOCA(PAD_UP);
    assert(gOption->cursor == OPT_ITEM_VIB && gOption->page == 0);
    TOCA(PAD_CROSS);
    ESPERA(Ajustes_Abierta());
    CUADROS(30);
    TECLA(PAD_DOWN);                                    /* Text: solo salta por los idiomas que están */
    TECLA(PAD_RIGHT);
    assert(gAjustes.idioma == 1 && (Ajustes_Bits() >> 22 & 7) == 1 && en_ajustes("idioma=1\n"));
    TECLA(PAD_RIGHT);
    assert(gAjustes.idioma == 0 && (Ajustes_Bits() >> 22 & 7) == 0 && en_ajustes("idioma=0\n"));
    TECLA(PAD_LEFT);
    assert(gAjustes.idioma == 1);
    TECLA(PAD_LEFT);
    assert(gAjustes.idioma == 0);
    TECLA(PAD_DOWN);                                    /* Video */
    TECLA(PAD_RIGHT);                                   /* no es un valor: no cambia nada */
    assert(gAjustes.subtitulos == 1);
    TECLA(PAD_CROSS);
    TECLA(PAD_RIGHT);                                   /* Performance */
    assert(gAjustes.preset == 0 && VIDEO(Ajustes_Bits()) == 0 && en_ajustes("preset=0\n") && en_ajustes("fps30=0\n"));
    TECLA(PAD_RIGHT);                                   /* Custom: solo quita el Auto */
    assert(gAjustes.preset == 2 && VIDEO(Ajustes_Bits()) == 1u << 14 && en_ajustes("version=2\n"));
    bits = gAjustes.menus43 | gAjustes.pelis43 << 2 | gAjustes.filtro << 4;
    TECLA(PAD_RIGHT);                                   /* PS2: Fidelity, con su filtro y los menús y los vídeos en 4:3 */
    assert(gAjustes.preset == 3 && VIDEO(Ajustes_Bits()) == COMO_PS2 && en_ajustes("preset=3\n"));
    assert(gAjustes.filtro == 2 && (Ajustes_Bits() >> 4 & 3) == 2 && gAjustes.menus43 == 1 && gAjustes.pelis43 == 1);
    TECLA(PAD_RIGHT);                                   /* Fidelity: lo de PS2 vuelve a como estaba */
    assert(bits == (u32)(gAjustes.menus43 | gAjustes.pelis43 << 2 | gAjustes.filtro << 4));
    assert(gAjustes.preset == 1 && VIDEO(Ajustes_Bits()) == FIEL && en_ajustes("sombra=1\n") && en_ajustes("desenfoque=1\n"));
    for (i = 1; i < 13; i++) {                          /* cada fila cambia algo y deja el preset en Custom; al volver a él, como estaba */
        TECLA(PAD_DOWN);
        gAjustes.preset = 1;
        bits = Ajustes_Bits() ^ (u32)gAjustes.menus43 << 24 ^ (u32)gAjustes.pelis43 << 26;
        TECLA(PAD_RIGHT);
        assert(gAjustes.preset == (i == 9 ? 1 : 2) && en_ajustes(i == 9 ? "mapa=0\n" : "preset=2\n"));    /* Map Quality no toca el preset */
        assert(bits != (Ajustes_Bits() ^ (u32)gAjustes.menus43 << 24 ^ (u32)gAjustes.pelis43 << 26));
        if (i == 2)
            assert(gAjustes.contorno == 0 && (Ajustes_Bits() & 1u << 19) && en_ajustes("contorno=0\n"));
        if (i == 9)
            assert(gAjustes.mapa == 0 && MAPA_BITS(Ajustes_Bits()) == 0);
        TECLA(PAD_LEFT);
        assert(bits == (Ajustes_Bits() ^ (u32)gAjustes.menus43 << 24 ^ (u32)gAjustes.pelis43 << 26));
    }
    TECLA(PAD_DOWN);
    TECLA(PAD_CROSS);                                   /* Back: a la otra página, en la fila de Video */
    assert(Ajustes_Abierta());
    TECLA(PAD_CROSS);
    TECLA(PAD_TRIANGLE);
    assert(Ajustes_Abierta());
    TECLA(PAD_TRIANGLE);
    assert(!Ajustes_Abierta() && gOption->state == OPT_ST_TOP && gOption->cursor == OPT_ITEM_VIB);
    FIN_GUION;
}

/* ---- Programa ---- */

static void nada(void)
{
}

typedef struct {
    const char *nombre;
    void (*preparar)(void);
    u32 (*guion)(void);
} Escenario;

static const Escenario ESCENARIOS[] = {
    { "recorrer", nada, recorrer },
    { "volumen", nada, volumen },
    { "mono", nada, mono },
    { "idioma", nada, idioma },
    { "cancion", nada, cancion },
    { "controles", nada, controles },
    { "controles_normal", con_controles_cambiados, controles_normal },
    { "filas_desactivadas", nada, filas_desactivadas },
    { "salir_sin_cambios", nada, salir_sin_cambios },
    { "salir_con_cambios", nada, salir_con_cambios },
    { "cargar", hay_partida, cargar },
    { "restaurar", todo_cambiado, restaurar },
    { "ajustes_video", ajustes_de_antes, ajustes_video },
};
#define N_ESCENARIOS ((s32)(sizeof ESCENARIOS / sizeof ESCENARIOS[0]))
static const Escenario *actual;

u32 Mando_LeerBotones(void)
{
    return actual->guion();
}

void Anota_CuadroTerminado(void)
{
    static s32 antes;

    sonar_cuadro();
    dibujos = gAnotaN;
    flujos += FLUJO && !antes;
    antes = FLUJO;
}

static void nombrar(pid_t quien)
{
    snprintf(carpeta, sizeof carpeta, "/tmp/bt3_opciones_%d", (int)quien);
    snprintf(ruta_partida, sizeof ruta_partida, "%s/PARTIDA.BIN", carpeta);
}

static void ejecutar(const Escenario *e)
{
    nombrar(getpid());
    assert(mkdir(carpeta, 0777) == 0);
    actual = e;
    alarm(120);
    GuardadoPc_Carpeta(carpeta);
    Juego_Iniciar(datos_juego);
    gProgress->mode = 62;
    gProgress->flags &= ~MPROG_FIRST_RUN;
    e->preparar();
    Progress_Main(0);
    fprintf(stderr, "%s: Progress_Main ha vuelto\n", e->nombre);
    exit(1);
}

static void limpiar(pid_t quien)
{
    static const char *const RESTOS[] = { "PARTIDA.BIN", "partida.bak", "partida.bak.tmp", "ajustes_psp.txt",
                                          "data/idiomas/es/texto.bin", "data/idiomas/es", "data/idiomas", "data" };
    char ruta[96];
    size_t i;

    nombrar(quien);
    for (i = 0; i < sizeof RESTOS / sizeof RESTOS[0]; i++) {
        snprintf(ruta, sizeof ruta, "%s/%s", carpeta, RESTOS[i]);
        remove(ruta);
    }
    rmdir(carpeta);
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
        if (hijos[i] == 0)
            ejecutar(&ESCENARIOS[i]);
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
