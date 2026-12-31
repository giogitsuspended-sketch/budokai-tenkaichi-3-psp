#include "common.h"
#include "sys/bpe.h"
#include "sys/dma.h"
#include "sys/gfx.h"
#include "sys/sprite.h"
#ifdef MENU_PSP /* se dibuja con dib.h */
#include "recoloca.h"
#include "sys/gfxm_b_b.h"
#endif

#ifndef MENU_PSP /* choca con gfxm_b_b.h; las texturas no se suben */
extern void TexFile_UploadOne(SpriteRes *res, s32 index, s32 tbp, s32 cbp); /* uploads one texture and its palette */
#endif

#ifndef MENU_PSP /* las secciones llegan sin comprimir en archivos sueltos: Logic/psp/archivos.c */
/* Unpacks a BPE-compressed sprite sheet. */
void *Sprite_Unpack(void *src, void *dst, s32 *rawSize) {
    return Bpe_Decode(src, dst, rawSize);
}
#endif

/* Converts a screen Y; the identity in this build. */
s32 Sprite_ConvY(s32 y) {
    return y;
}

#ifdef MENU_PSP
/* Los mismos rectángulos que el código de la PS2 de abajo, en coordenadas de pantalla y por dib.h. */
static void Sprite_Put(SpriteRes *res, s32 tex, s32 x0, s32 y0, s32 x1, s32 y1, s32 u0, s32 v0, s32 u1, s32 v1,
                       s32 *rgba) {
    TexEntry *e = (TexEntry *)&res->tex[tex];
    DibVert v[4];

    v[0].x = v[2].x = x0;
    v[1].x = v[3].x = x1;
    v[0].y = v[1].y = y0;
    v[2].y = v[3].y = y1;
    v[0].u = v[2].u = u0;
    v[1].u = v[3].u = u1;
    v[0].v = v[1].v = v0;
    v[2].v = v[3].v = v1;
    Dib_Textura(e, e, v, rgba, 0);
}

void Sprite_DrawPicture(SpriteRes *res, s32 x, s32 y, s32 alpha) {
    s32 rgba[4];
    s32 row;
    s32 col;

    if (alpha == 0) {
        return;
    }
    Rec_Fijar(Rec_Fondo()); /* son los fondos: ocupan toda la pantalla de la PSP, menos los logotipos */
    Gfx_AddDefaultEnv();
    rgba[0] = rgba[1] = rgba[2] = 0x80;
    rgba[3] = alpha;
    for (row = 0; row < 2; row++) {
        for (col = 0; col < 4; col++) {
            Sprite_Put(res, col + row * 4, x + col * 0x80, y + row * 0xE0, x + col * 0x80 + 0x80, y + row * 0xE0 + 0xE0,
                       0, 0, 0x80, 0x100, rgba);
        }
    }
    Rec_Quitar();
}

void Sprite_DrawList(SpriteRes *res, s32 x, s32 y, LoadSprite *list) {
    s32 rgba[4];
    f32 pt[4][2];
    s32 i;

    if (list->a == 0) {
        return;
    }
    Gfx_AddDefaultEnv();
    for (i = 0; !(list[i].flags & LOAD_SPR_END); i++) {
        LoadSprite *spr = &list[i];
        s32 x0 = spr->x0 + x;
        s32 y0 = Sprite_ConvY(spr->y0 + y);
        s32 x1 = spr->x1 + x;
        s32 y1 = Sprite_ConvY(spr->y1 + y);

        if (spr->flags & LOAD_SPR_DRAW) {
            rgba[0] = spr->r;
            rgba[1] = spr->g;
            rgba[2] = spr->b;
            rgba[3] = spr->a;
            if ((spr->flags & 4) || res == NULL) {
                pt[0][0] = pt[2][0] = x0;
                pt[1][0] = pt[3][0] = x1;
                pt[0][1] = pt[1][1] = y0;
                pt[2][1] = pt[3][1] = y1;
                Dib_Plano(pt, rgba, 0);
            } else {
                Sprite_Put(res, spr->tex, x0, y0, x1, y1, spr->u0, spr->v0, spr->u1, spr->v1, rgba);
            }
        }
    }
}
#else
/* Draws textures 0..7 of a sheet as a 512x448 picture (4 x 2 tiles of 128x256 texels shown 128x224). */
/* The tile's GIF tag is written in two statements, tag word first (`p[0] = ...; p[0] |= ...; p[1] = regs;`): the
   compiler folds them into one constant but emits the stores in the original's order (both words loaded, then
   `sd regs,8 / sd tag,0`), and the instruction count in front of the stores also settles the scheduling at the
   top of the row loop. One statement per word gives the same operations with 12 of 150 instructions in another
   order / register (either store order). WHICH bits the second statement adds cannot be told: every split of
   the four fields matches (found by decomp-permuter as `p[0] = 1 << 15; p[0] = 1 | p[0] | ...`); the packed tag
   plus the REGLIST flag is the reading chosen here. */
void Sprite_DrawPicture(SpriteRes *res, s32 x, s32 y, s32 alpha) {
    u64 *p;
    s32 row;
    s32 col;
    s32 idx;
    s32 yy;
    s32 y0;
    s32 y1;

    if (alpha == 0) {
        return;
    }
    Gfx_AddDefaultEnv();
    yy = y;
    p = Dma_BeginDirect();
    p[0] = GIF_TAG(5, 1, 1);
    p[1] = GIF_REG_AD;
    p += 2;
    p[0] = 0x44; /* Cs * As + Cd * (1 - As) */
    p[1] = GS_ALPHA_1;
    p += 2;
    p[0] = 0;
    p[1] = GS_FBA_1;
    p += 2;
    p[0] = 0x30000; /* alpha and depth tests always pass */
    p[1] = GS_TEST_1;
    p += 2;
    p[0] = ((u64)alpha << 24) | 0x808080;
    p[1] = GS_RGBAQ;
    p += 2;
    p[0] = 5; /* clamp S and T */
    p[1] = GS_CLAMP_1;
    p += 2;
    Dma_EndDirect(p);
    for (row = 0; row < 2; row++) {
        for (col = 0; col < 4; col++) {
            idx = col + row * 4;
            TexFile_UploadOne(res, idx, SPRITE_TBP, res->tex[idx].cbpOfs + SPRITE_CBP_PICTURE);
            Dma_AddTexFlush();
            p = Dma_BeginDirect();
            y1 = row ? yy + 0xC0 : yy + 0xE0;
            y0 = row ? yy - 0x20 : yy;
            y0 = (y0 << 4) + SPRITE_OFS_Y;
            p[0] = GIF_TAG(1, 1, 6);
            p[0] |= (u64)GIF_FLG_REGLIST << 58;
            p[1] = 0x535306; /* TEX0_1, PRIM, UV, XYZ2, UV, XYZ2 */
            p += 2;
            p[0] = res->tex[idx].tex0 | ((u64)(res->tex[idx].cbpOfs + SPRITE_CBP_PICTURE) << 37) |
                   (((u64)4 << 32) | SPRITE_TBP);
            p[1] = 0x156; /* sprite, textured, alpha blended, UV coordinates */
            p += 2;
            p[0] = 0;
            p[1] = ((x + col * 0x80 + 0x700) << 4) | ((u64)y0 << 16);
            p += 2;
            p[0] = GS_SET_UV(0x80 << 4, 0x100 << 4);
            p[1] = ((x + col * 0x80 + 0x780) << 4) | ((u64)((y1 + 0x720) << 4) << 16);
            p += 2;
            Dma_EndDirect(p);
        }
        yy += 0x100;
    }
}

/* Draws a run of sprite records at an offset; the run ends at the first record with LOAD_SPR_END. */
void Sprite_DrawList(SpriteRes *res, s32 x, s32 y, LoadSprite *list) {
    u64 *p;
    s32 i;

    if (list->a == 0) {
        return;
    }
    Gfx_AddDefaultEnv();
    p = Dma_BeginDirect();
    p[0] = GIF_TAG(3, 1, 1);
    p[1] = GIF_REG_AD;
    p += 2;
    p[0] = 0x44; /* Cs * As + Cd * (1 - As) */
    p[1] = GS_ALPHA_1;
    p += 2;
    p[0] = 0x60; /* bilinear */
    p[1] = GS_TEX1_1;
    p += 2;
    p[0] = 0x30000;
    p[1] = GS_TEST_1;
    p += 2;
    Dma_EndDirect(p);
    for (i = 0; !(list[i].flags & LOAD_SPR_END); i++) {
        LoadSprite *spr = &list[i];

        if (spr->flags & LOAD_SPR_DRAW) {
            if (res != NULL) {
                TexFile_UploadOne(res, spr->tex, SPRITE_TBP, res->tex[spr->tex].cbpOfs + SPRITE_CBP_LIST);
                Dma_AddTexFlush();
            }
            p = Dma_BeginDirect();
            p[0] = GIF_TAG_EX(1, 1, GIF_FLG_REGLIST, 8);
            p[1] = 0x535306E1; /* RGBAQ, A+D (ignored), TEX0_1, PRIM, UV, XYZ2, UV, XYZ2 */
            p += 2;
            p[0] = (u64)spr->r | ((u64)spr->g << 8) | ((u64)spr->b << 16) | ((u64)spr->a << 24);
            p[1] = 0;
            p += 2;
            if ((spr->flags & 4) || res == NULL) {
                p[0] = 0;
                p[1] = 0x46;
            } else {
                p[0] = res->tex[spr->tex].tex0 | ((u64)(res->tex[spr->tex].cbpOfs + SPRITE_CBP_LIST) << 37) |
                       (((u64)4 << 32) | SPRITE_TBP);
                p[1] = 0x156;
            }
            p += 2;
            p[0] = (spr->u0 << 4) | ((u64)(spr->v0 << 4) << 16);
            p[1] = (((spr->x0 + x) << 4) + SPRITE_OFS_X) | ((u64)((Sprite_ConvY(spr->y0 + y) << 4) + SPRITE_OFS_Y) << 16);
            p += 2;
            p[0] = (spr->u1 << 4) | ((u64)(spr->v1 << 4) << 16);
            p[1] = (((spr->x1 + x) << 4) + SPRITE_OFS_X) | ((u64)((Sprite_ConvY(spr->y1 + y) << 4) + SPRITE_OFS_Y) << 16);
            p += 2;
            Dma_EndDirect(p);
        }
    }
}
#endif

/* Returns 0; no callers. */
s32 Sprite_Stub126B08(void) {
    return 0;
}

/* Sets the scissor rectangle from exclusive right/bottom edges at the screen border. */
void Sprite_SetScissor(s32 x0, s32 x1, s32 y0, s32 y1) {
    s32 bottom = (y1 == 0x1C0) ? 0x1BF : y1;
    s32 right = (x1 == 0x200) ? 0x1FF : x1;

#ifdef MENU_PSP /* dib.h: el borde derecho y el inferior quedan fuera; los del registro de la PS2, dentro */
    Dib_Recorte(x0, Sprite_ConvY(y0), right + 1, Sprite_ConvY(bottom) + 1);
#else
    Dma_AddScissor(x0, right, Sprite_ConvY(y0), Sprite_ConvY(bottom));
#endif
}
