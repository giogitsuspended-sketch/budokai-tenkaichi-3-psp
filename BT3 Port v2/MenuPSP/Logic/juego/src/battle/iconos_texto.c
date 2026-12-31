/* Las tablas de los iconos que van dentro de los textos (<PAD=...>), con los valores del ELF original: 0x2C6428..0x2C6B28 y
 * 0x2FEBB8..0x2FEBC8. */
#include "common.h"
#include "battle/col_c.h"

extern void FontTag_PadSequence(FontTagDef *def, u64 **pkt, FontCmd *cmd, FontCmd *saved, s32 *x, s32 *y, u16 **str, s32 vramBase, s32 draw);
extern void FontTag_Pad(FontTagDef *def, u64 **pkt, FontCmd *cmd, FontCmd *saved, s32 *x, s32 *y, u16 **str, s32 vramBase, s32 draw);
extern void FontTag_Color(FontTagDef *def, u64 **pkt, FontCmd *cmd, FontCmd *saved, s32 *x, s32 *y, u16 **str, s32 vramBase, s32 draw);
extern void FontTag_Ub0(FontTagDef *def, u64 **pkt, FontCmd *cmd, FontCmd *saved, s32 *x, s32 *y, u16 **str, s32 vramBase, s32 draw);
u16 D_002C6428[] = { 'D', 'E', 'F', 0 };
static u16 sPad[] = { 'P', 'A', 'D', 0 }, sPads[] = { 'P', 'A', 'D', 'S' }, sCol[] = { 'C', 'O', 'L', 0 }, sUb0[] = { 'U', 'B', '0', 0 };

/* PORT_PSP: L3 (16 y 26) es L y R3 (19 y 27) es SELECT, el dibujo 8; las demás teclas cambian al exportar (Scripts/exportar_menu.py,
 * TECLAS_TEXTO) */
FontIconDef D_002C6838[] = {
    { 0, 0x20, 17, 1, 1, { 0, 0, 0, 0, 0, 0 } },
    { 1, 0x20, 12, 1, 1, { 0, 0, 0, 0, 0, 0 } },
    { 2, 0x20, 10, 1, 1, { 0, 0, 0, 0, 0, 0 } },
    { 3, 0x20, 10, 1, 1, { 0, 0, 0, 0, 0, 0 } },
    { 4, 0x20, 16, 1, 1, { 0, 0, 0, 0, 0, 0 } },
    { 5, 0x20, 16, 1, 1, { 0, 0, 0, 0, 0, 0 } },
    { 6, 0x20, 16, 1, 1, { 0, 0, 0, 0, 0, 0 } },
    { 7, 0x20, 16, 1, 1, { 0, 0, 0, 0, 0, 0 } },
    { 8, 0x20, 24, 1, 1, { 0, 0, 0, 0, 0, 0 } },
    { 9, 0x20, 24, 1, 1, { 0, 0, 0, 0, 0, 0 } },
    { 10, 0x20, 20, 1, 1, { 0, 0, 0, 0, 0, 0 } },
    { 11, 0x20, 20, 1, 1, { 0, 0, 0, 0, 0, 0 } },
    { 12, 0x20, 20, 1, 1, { 0, 0, 0, 0, 0, 0 } },
    { 13, 0x20, 20, 1, 1, { 0, 0, 0, 0, 0, 0 } },
    { 14, 0x20, 29, 1, 1, { 0, 0, 0, 0, 0, 0 } },
    { 15, 0x20, 29, 1, 1, { 0, 0, 0, 0, 0, 0 } },
    { 15, 0x20, 29, 1, 1, { 0, 0, 0, 0, 0, 0 } },
    { 17, 0x20, 29, 1, 1, { 0, 0, 0, 0, 0, 0 } },
    { 18, 0x20, 29, 1, 1, { 0, 0, 0, 0, 0, 0 } },
    { 8, 0x20, 24, 1, 1, { 0, 0, 0, 0, 0, 0 } },
    { 20, 0x20, 20, 2, 2, { 3, 3, 0, 0, 0, 0 } },
    { 21, 0x20, 20, 2, 2, { 3, 3, 0, 0, 0, 0 } },
    { 22, 0x20, 20, 2, 2, { 3, 3, 0, 0, 0, 0 } },
    { 23, 0x20, 20, 2, 2, { 3, 3, 0, 0, 0, 0 } },
    { 24, 0x20, 20, 1, 1, { 0, 0, 0, 0, 0, 0 } },
    { 25, 0x20, 20, 1, 1, { 0, 0, 0, 0, 0, 0 } },
    { 15, 0x20, 29, 1, 1, { 0, 0, 0, 0, 0, 0 } },
    { 8, 0x20, 24, 1, 1, { 0, 0, 0, 0, 0, 0 } },
};

static FontIconName sNombres[] = {
    { { 0xFF0B, 0x0000, 0x0000, 0x0000 }, 1 },
    { { 0xFF0F, 0x0000, 0x0000, 0x0000 }, 1 },
    { { 0xFF08, 0x0000, 0x0000, 0x0000 }, 1 },
    { { 0xFF09, 0x0000, 0x0000, 0x0000 }, 1 },
    { { 0x2191, 0x0000, 0x0000, 0x0000 }, 1 },
    { { 0x2193, 0x0000, 0x0000, 0x0000 }, 1 },
    { { 0x2192, 0x0000, 0x0000, 0x0000 }, 1 },
    { { 0x2190, 0x0000, 0x0000, 0x0000 }, 1 },
    { { 0xFF26, 0x32A7, 0x0000, 0x0000 }, 2 },
    { { 0xFF26, 0x32A8, 0x0000, 0x0000 }, 2 },
    { { 0x25CB, 0x0000, 0x0000, 0x0000 }, 1 },
    { { 0x25A1, 0x0000, 0x0000, 0x0000 }, 1 },
    { { 0x25B3, 0x0000, 0x0000, 0x0000 }, 1 },
    { { 0x00D7, 0x0000, 0x0000, 0x0000 }, 1 },
    { { 0xFF2C, 0xFF11, 0x0000, 0x0000 }, 2 },
    { { 0xFF2C, 0xFF12, 0x0000, 0x0000 }, 2 },
    { { 0xFF2C, 0xFF13, 0x0000, 0x0000 }, 2 },
    { { 0xFF32, 0xFF11, 0x0000, 0x0000 }, 2 },
    { { 0xFF32, 0xFF12, 0x0000, 0x0000 }, 2 },
    { { 0xFF32, 0xFF13, 0x0000, 0x0000 }, 2 },
    { { 0x25CB, 0xFF0A, 0x0000, 0x0000 }, 2 },
    { { 0x25A1, 0xFF0A, 0x0000, 0x0000 }, 2 },
    { { 0x25B3, 0xFF0A, 0x0000, 0x0000 }, 2 },
    { { 0x00D7, 0xFF0A, 0x0000, 0x0000 }, 2 },
    { { 0x25A1, 0x2642, 0x0000, 0x0000 }, 2 },
    { { 0x25B3, 0x2642, 0x0000, 0x0000 }, 2 },
    { { 0xFF2C, 0xFF13, 0x2642, 0x0000 }, 3 },
    { { 0xFF32, 0xFF13, 0x2642, 0x0000 }, 3 },
};

#define FILA(n, icono) { &sNombres[n], &D_002C6838[icono], 1.0f }
static FontIconEntry sIconos[] = {
    FILA(0, 0),
    FILA(1, 1),
    FILA(2, 2),
    FILA(3, 3),
    FILA(4, 4),
    FILA(5, 5),
    FILA(6, 6),
    FILA(7, 7),
    FILA(8, 8),
    FILA(9, 9),
    FILA(10, 10),
    FILA(11, 11),
    FILA(12, 12),
    FILA(13, 13),
    FILA(14, 14),
    FILA(15, 15),
    FILA(16, 16),
    FILA(17, 17),
    FILA(18, 18),
    FILA(19, 19),
    FILA(20, 20),
    FILA(21, 21),
    FILA(22, 22),
    FILA(23, 23),
    FILA(24, 24),
    FILA(25, 25),
    FILA(26, 26),
    FILA(27, 27),
    { NULL, NULL, 0.0f },
};
static FontIconEntry sNinguno[1];
FontIconEntry *gFontIconTables[FONT_ICON_PAD_TYPES] = { sIconos, sNinguno, sNinguno, sNinguno };

FontIconRes *gFontIconRes;
s32 gFontIconUploaded, gFontIconPadType, gFontIconFrame, gFontIconTick;

FontTagDef gFontTags[4] = {
    { sPads, 4, FontTag_PadSequence, 1 },
    { sPad, 3, FontTag_Pad, 1 },
    { sCol, 3, FontTag_Color, 1 },
    { sUb0, 3, FontTag_Ub0, 0 },
};
