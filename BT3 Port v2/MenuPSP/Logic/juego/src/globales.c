/* Variables globales del juego que ningún archivo C define: en el original las coloca el enlazador en las direcciones
 * de config/symbols, y de ahí salen los tamaños. Aquí solo están las que usa lo ya copiado. */
#include "common.h"
#include "battle/col_c.h"
#include "battle/view_b.h"
#include "sys/color_fade.h"
#include "sys/common.h"
#include "sys/fade.h"
#include "sys/heap.h"
#include "sys/pad.h"
#include "sys/rand.h"
#include "sys/save.h"

/* sys/heap.c (config/symbols/game.txt). Los valores iniciales de gHeapUnk70 y gHeapUnk78 son los del ELF original
 * (SLUS_216.78, dirección 0x2FF070): las palabras en little endian. */
s32 gHeapUnk70[HEAP_COUNT] = { 0, 0 };
s32 gHeapUnk78[HEAP_COUNT] = { 0x02000000, 0 };
HeapBlock *gHeapStart[HEAP_COUNT];
HeapBlock *gHeapEnd[HEAP_COUNT];
s32 gHeapSize[HEAP_COUNT];
s32 gHeapDebugValue;
u8 gHeapDebugFlag;
s32 gHeapDebugUnused;

/* Las del título y el menú principal. Las que tienen valor inicial (.data y .sdata) llevan el del ELF original; las
 * demás son .bss. El tamaño comprobado es el de config/symbols. */
#define TAMANO(objeto, bytes) _Static_assert(sizeof(objeto) == (bytes), #objeto)

/* sys/rand.c */
u32 gRandState[RAND_N];
s32 gRandIndex = RAND_N + 1;    /* 0x2FF060: sin semilla; Rand_Next pone la suya la primera vez */
u32 gRandMag01[2] = { 0, RAND_MATRIX_A };   /* 0x2FF068 */
TAMANO(gRandState, 0x9C0);

/* sys/fade.c y sys/color_fade.c */
Fade gFade[FADE_COUNT];
FadeColors gFadeColors[FADE_COUNT] = {      /* 0x2C6E60 */
    { { 0, 0, 0, 0 }, { 0, 0, 0, 128 } },
    { { 255, 255, 255, 0 }, { 255, 255, 255, 128 } },
    { { 255, 255, 255, 0 }, { 255, 255, 255, 128 } },
};
ColorFade gColorFade;
TAMANO(gFadeColors, 0x60);
TAMANO(gColorFade, 0x10);

/* sys/pad.c, sys/save.c y sys/common.c */
Pad gPad[PAD_COUNT];
SaveData *gSaveData;
CommonRes *gCommonRes;      /* 0x2FF11C: NULL también en el ELF */
TAMANO(gPad, 0x380);
TAMANO(SaveData, SAVE_SIZE);

/* battle/view_b_c.c */
LipSync gLipSync;
TAMANO(gLipSync, 0x14);

/* battle/col_c.c */
FontCursor gFontCursor;
FontStyle gFontStyle;
s32 gFontReady;             /* 0x2FEBB0 y 0x2FEBB4: .sdata con valor 0 */
s32 gFontEnabled;
s32 gFontGlyphGap;
s32 gFontLineHeight;
FontSlot *gFontSlots;
FontCursor *gFontCursorStack;
FontStyle *gFontStyleStack;
FontCmd *gFontCmds;
s32 gFontCursorDepth;
s32 gFontStyleDepth;
s32 gFontCmdCount;
s32 gFontCmdMax;
TAMANO(gFontCursor, 0x10);
TAMANO(gFontStyle, 0x48);
