/* Sustitutos temporales de lo que llega en fases posteriores, agrupados por la tarea o la fase que los quita.
 * Cada uno anota su llamada con Registro, o con TRAZA si se llama con la pantalla en movimiento. */
#include "common.h"
#include "autoguardado.h"
#include "programa.h"
#include "battle/view_a.h"
#include "sys/common.h"
#include "sys/adx.h"
#include "sys/fade.h"
#include "sys/file.h"
#include "sys/heap.h"
#include "sys/save.h"
#include "sys/snd.h"

extern ViewProgress *gProgress;
extern int rand(void);
extern int strcmp(const char *a, const char *b);
extern void *memset(void *dst, s32 value, u32 size);

/* ==== Guardado (sys/mcflow_a.c) ==== */

/* El guardado rápido, sin ventanas, de los ports de PC y de Vita: con «Auto Save» (autoguardado.h). Sin él, el flujo del original, con sus mensajes. */
int Port_Setting(const char *name, int def)
{
    (void)def;
    return strcmp(name, "save_quick") == 0 && Autoguardado_Vale();
}

int Port_NetActive(void)
{
    return 0;
}

/* 1, guardando; 0, guardado; -1, sale la ventana del juego */
void Port_UiSaving(int state)
{
    Autoguardado_Avisar(state > 0 ? "Saving..." : state == 0 ? "Saved" : NULL, state > 0 ? 600 : 60);
}

/* ==== Particiones del disco (sys/file.c) y pantalla de carga (sys/loading.c), que piden el primer arranque ====
 *
 * En la PSP no hay particiones que leer: están cargadas desde el principio, y la pantalla de carga no sale. */
s32 File_LoadPartitionNw(s32 pt)
{
    (void)pt;
    return 1;
}

s32 File_IsPartitionLoaded(s32 pt)
{
    (void)pt;
    return 1;
}

void File_WaitPartitionTimeout(s32 pt)
{
    (void)pt;
}

void Load_InitScreen(void)
{
    Registro("Load_InitScreen");
}

void Load_UpdateScreen(void)
{
}

void Load_DrawScreen(void)
{
}

void Load_ReadInput(void)
{
}

/* ==== Archivos comunes 2 y 3 (sys/common.c): sin exportar ==== */

void Common_Init(void)
{
    gCommonRes = Heap_Alloc(sizeof(CommonRes), 0x20, 0, HEAP_ANY);
    memset(gCommonRes, 0, sizeof(CommonRes));
}

/* El 4 lleva las tablas de personajes y de objetos: de ahí salen los objetos con que empieza una partida (Save_SetDefaults). */
void Common_LoadBoot(void)
{
    gCommonRes->boot = File_LoadSync(COMMON_FILE_BOOT, NULL, 0);
    gCommonRes->data[2] = File_LoadSync(4, NULL, 0);
    Snd_LoadBankFile(SND_BANK_COMMON, COMMON_FILE_SND_BANK);
}

/* ==== Pantallas sin portar: al portar una se quita su línea ==== */

/* La llama Progress_Main con un modo que no existe. */
s32 Modo_SinPortar(void)
{
    Registro("modo %d sin portar", gProgress->mode);
    gProgress->mode = 4;
    return 0;       /* no empieza un combate */
}

s32 Rand_Libc(void)
{
    return rand();
}

/* ==== Disc Fusion: siempre abierto (decisión del dueño) ==== */

s32 Disc_Identify(void)
{
    return 0;
}

s32 Disc_GetDriveState(void)
{
    return 0;
}

/* ==== El visor de la enciclopedia y el dragón: en escena3d.c ==== */

/* La tabla de personajes del archivo 4. */
ChrViewInfo *ChrView_GetCharaInfo(u32 chara)
{
    ChrViewInfo *tabla = PACK_AT(gCommonRes->data[2], 1);

    return chara < CHRVIEW_CHARA_COUNT ? &tabla[chara] : NULL;
}

/* ==== Escenarios y canciones añadidos de fuera del disco (ports de PC y de Vita): ninguno ==== */

#include "plat_songs.h"
#include "plat_stages.h"

char gPortStageNames[PORT_STAGE_MAX][64];
int gPortExtraStageCount, gPortExtraStages[PORT_STAGE_MAX];
char gPortSongNames[PORT_SONG_MAX][64];
int gPortSongCount, gPortSongOffsets[PORT_SONG_MAX];

int gPortStageReplaceCount, gPortReplaceOld[16], gPortReplaceNew[16];

int Port_NetSession(void)
{
    return 0;
}

int Port_NetLobbyOwnerSide(void)
{
    return 0;
}

void Port_NameFontSheets(int stage, int song, int song_lit)
{
    (void)stage;
    (void)song;
    (void)song_lit;
}

int Port_AddedStageLook(int stage)
{
    (void)stage;
    return 0x23;
}

void PortSongs_Refresh(void)
{
}

int Port_NameRow(int kind, int idx, int *sheet, int *row)
{
    (void)kind;
    (void)idx;
    (void)sheet;
    (void)row;
    return 0;
}

void Port_NameRowDisc(int kind, int id)
{
    (void)kind;
    (void)id;
}
