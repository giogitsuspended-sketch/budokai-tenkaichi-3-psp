/* Pruebas de lo que el código del juego manda a dib.h: coordenadas, téxeles, colores, recortes y orden. */
#include <assert.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "../../psp/archivos.h"
#include "../../psp/consola.h"
#include "../../psp/programa.h"
#include "../dib_anota.h"
#include "battle/col_c.h"
#include "sys/color_fade.h"
#include "sys/fade.h"
#include "sys/gfxm_c.h"
#include "sys/sprite.h"

void FlashDraw_Quad(FlashTex *tex, FlashQuad *q);
FontGlyph *Font_FindGlyph(u16 ch, FontSlot **slotOut);
void Font_FlushAll(void);
void Font_PrintAsciiAt(s32 x, s32 y, char *str);
void Font_SetClip(s32 x0, s32 y0, s32 x1, s32 y1);
void Font_SetShadowMode(s32 mode);
void Font_SetShadowColor(u32 color);

static s32 lineas_registro;

void Registro(const char *formato, ...)
{
    (void)formato;
    lineas_registro++;
}

u32 Mando_LeerBotones(void)
{
    return 0;
}

void Anota_CuadroTerminado(void)
{
}

void Error_Archivo(const char *nombre)
{
    fprintf(stderr, "Error_Archivo: %s\n", nombre);
    exit(1);
}

static void comprobar_vertices(const Anota *a, const DibVert v[4])
{
    s32 i;

    for (i = 0; i < 4; i++) {
        if (a->v[i].x != v[i].x || fabsf(a->v[i].y - v[i].y) > 0.001f || a->v[i].u != v[i].u || a->v[i].v != v[i].v) {
            fprintf(stderr, "vértice %d: (%g, %g, %g, %g) y no (%g, %g, %g, %g)\n", i, a->v[i].x, a->v[i].y, a->v[i].u,
                    a->v[i].v, v[i].x, v[i].y, v[i].u, v[i].v);
            abort();
        }
    }
}

/* Rectángulo recto con esas esquinas, en pantalla y en la textura. */
static void comprobar_rect(const Anota *a, f32 x0, f32 y0, f32 x1, f32 y1, f32 u0, f32 v0, f32 u1, f32 v1)
{
    DibVert v[4] = { { x0, y0, u0, v0 }, { x1, y0, u1, v0 }, { x0, y1, u0, v1 }, { x1, y1, u1, v1 } };

    comprobar_vertices(a, v);
}

static void comprobar_color(const Anota *a, s32 r, s32 g, s32 b, s32 alfa)
{
    assert(a->rgba[0] == r && a->rgba[1] == g && a->rgba[2] == b && a->rgba[3] == alfa);
}

static void comprobar_recorte(const Anota *a, s32 x0, s32 y0, s32 x1, s32 y1)
{
    assert(a->recorte[0] == x0 && a->recorte[1] == y0 && a->recorte[2] == x1 && a->recorte[3] == y1);
}

static TexEntry entradas[8];

static void preparar_entradas(void)
{
    static u8 datos[16];
    const u32 marca = DIB_MARCA;
    s32 i;

    for (i = 0; i < 8; i++) {
        memcpy(entradas[i].unk28, &marca, 4);
        entradas[i].pix = entradas[i].clut = datos;
        entradas[i].pixSize = 0x100;
    }
}

/* Las esquinas no forman un rectángulo: así se ve que cada una va a su sitio. */
static FlashQuad quad(u32 flags)
{
    FlashQuad q = {
        .flags = flags,
        .pt = { { 10.25f, 20.5f }, { 110, 22 }, { 8, 90 }, { 107.75f, 91.5f } },
        .uv = { 32, 64, 96, 128, 1 },
        .rgba = { 1, 2, 3, 0x80 },
    };

    return q;
}

static void cuadrilatero(void)
{
    static const struct {
        u32 flags;
        f32 u0, v0, u1, v1;
    } CASOS[] = {
        { 0, 33, 65, 95, 127 },     /* un téxel menos por cada lado */
        { FLASH_QUAD_ADD | FLASH_QUAD_REPEAT, 33, 65, 95, 127 },
        { FLASH_QUAD_FLIPX, 96, 65, 32, 127 },      /* al voltear no se recorta */
        { FLASH_QUAD_FLIPY | FLASH_QUAD_SUB, 33, 128, 95, 64 },
        { FLASH_QUAD_FLIPX | FLASH_QUAD_FLIPY, 96, 128, 32, 64 },
    };
    FlashTex *tex = (FlashTex *)entradas;
    FlashQuad q;
    u32 i, j;

    Dib_EmpezarCuadro();
    for (i = 0; i < sizeof CASOS / sizeof CASOS[0]; i++) {
        DibVert v[4];

        q = quad(CASOS[i].flags);
        for (j = 0; j < 4; j++) {
            v[j].x = q.pt[j][0];
            v[j].y = q.pt[j][1];
            v[j].u = j & 1 ? CASOS[i].u1 : CASOS[i].u0;
            v[j].v = j & 2 ? CASOS[i].v1 : CASOS[i].v0;
        }
        FlashDraw_Quad(tex, &q);
        assert(gAnotaN == (s32)i + 1 && gAnota[i].tipo == ANOTA_TEXTURA && gAnota[i].flags == CASOS[i].flags);
        comprobar_vertices(&gAnota[i], v);
        comprobar_color(&gAnota[i], 1, 2, 3, 0x80);
        assert(gAnota[i].pix == &entradas[1] && gAnota[i].clut == &entradas[1]);
    }

    /* otra paleta para el mismo dibujo: los píxeles son los de la entrada 0 */
    entradas[1].pixSize = 0;
    entradas[1].pix = NULL;
    Dib_EmpezarCuadro();
    q = quad(0);
    FlashDraw_Quad(tex, &q);
    assert(gAnotaN == 1 && gAnota[0].pix == &entradas[0] && gAnota[0].clut == &entradas[1]);
    preparar_entradas();

    /* sin textura */
    Dib_EmpezarCuadro();
    q = quad(FLASH_QUAD_ADD);
    FlashDraw_Quad(NULL, &q);
    assert(gAnotaN == 1 && gAnota[0].tipo == ANOTA_PLANO && gAnota[0].flags == FLASH_QUAD_ADD);
    assert(gAnota[0].v[3].x == 107.75f && gAnota[0].v[3].y == 91.5f && gAnota[0].v[1].x == 110);

    /* transparente: nada */
    Dib_EmpezarCuadro();
    q.rgba[3] = 0;
    FlashDraw_Quad(NULL, &q);
    FlashDraw_Quad(tex, &q);
    assert(gAnotaN == 0);
}

static void mascaras(void)
{
    FlashQuad q = quad(FLASH_QUAD_MASK), p = quad(FLASH_QUAD_MASK_SET);

    /* primero la silueta y después lo que va dentro: lo distingue quien dibuja, por las marcas */
    Dib_EmpezarCuadro();
    FlashDraw_Quad((FlashTex *)entradas, &p);
    FlashDraw_Quad((FlashTex *)entradas, &q);
    assert(gAnotaN == 2 && gAnota[0].flags == FLASH_QUAD_MASK_SET && gAnota[1].flags == FLASH_QUAD_MASK);
}

static void imagen(void)
{
    SpriteRes res = { .tex = (SpriteTex *)entradas };
    s32 i;

    Dib_EmpezarCuadro();
    Dib_Recorte(1, 2, 3, 4);        /* se quita solo */
    Sprite_DrawPicture(&res, 0, 0, 0x40);
    assert(gAnotaN == 8);
    for (i = 0; i < 8; i++) {
        s32 x = i % 4 * 128, y = i / 4 * 224;

        assert(gAnota[i].pix == &entradas[i] && gAnota[i].clut == &entradas[i] && gAnota[i].flags == 0);
        comprobar_rect(&gAnota[i], x, y, x + 128, y + 224, 0, 0, 128, 256);
        comprobar_color(&gAnota[i], 0x80, 0x80, 0x80, 0x40);
        comprobar_recorte(&gAnota[i], 0, 0, 512, 448);
        assert(gAnota[i].anclaje == ANC_LLENAR);
    }
    assert(Rec_Equilibrado());
    Sprite_DrawPicture(&res, 0, 0, 0);
    assert(gAnotaN == 8);
    Sprite_DrawPicture(&res, 5, 7, 0x80);
    comprobar_rect(&gAnota[15], 5 + 384, 7 + 224, 5 + 512, 7 + 448, 0, 0, 128, 256);
}

static void lista(void)
{
    SpriteRes res = { .tex = (SpriteTex *)entradas };
    LoadSprite sprites[] = {
        { LOAD_SPR_DRAW, 10, 20, 42, 52, 1, 2, 33, 34, 3, 4, 5, 6, 0x70 },
        { 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 },       /* se salta */
        { LOAD_SPR_CLEAR, 0, 0, 512, 448, 0, 0, 0, 0, 0, 9, 8, 7, 0x60 },
        { LOAD_SPR_END, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 },
    };

    Dib_EmpezarCuadro();
    Sprite_DrawList(&res, 100, 200, sprites);
    assert(gAnotaN == 2);
    assert(gAnota[0].tipo == ANOTA_TEXTURA && gAnota[0].pix == &entradas[3]);
    comprobar_rect(&gAnota[0], 110, 220, 142, 252, 1, 2, 33, 34);
    comprobar_color(&gAnota[0], 4, 5, 6, 0x70);
    assert(gAnota[1].tipo == ANOTA_PLANO);
    comprobar_rect(&gAnota[1], 100, 200, 612, 648, 0, 0, 0, 0);
    comprobar_color(&gAnota[1], 9, 8, 7, 0x60);
    /* va con el anclaje que haya */
    assert(gAnota[0].anclaje == ANC_CENTRO && gAnota[1].anclaje == ANC_CENTRO);
    Rec_Fijar(ANC_DERECHA);
    Sprite_DrawList(&res, 100, 200, sprites);
    Rec_Quitar();
    assert(gAnotaN == 4 && gAnota[2].anclaje == ANC_DERECHA && gAnota[3].anclaje == ANC_DERECHA);

    /* Sprite_SetScissor(x0, x1, y0, y1): el borde entra, salvo que sea el de la pantalla */
    Sprite_SetScissor(10, 100, 20, 200);
    Sprite_DrawList(NULL, 0, 0, sprites);       /* vuelve a la pantalla entera antes de dibujar */
    comprobar_recorte(&gAnota[4], 0, 0, 512, 448);
    Sprite_SetScissor(10, 100, 20, 200);
    Dib_Velo(0);
    comprobar_recorte(&gAnota[gAnotaN - 1], 10, 20, 101, 201);
    Sprite_SetScissor(0, 512, 0, 448);
    Dib_Velo(0);
    comprobar_recorte(&gAnota[gAnotaN - 1], 0, 0, 512, 448);
}

static void letras(void)
{
    FontSlot *ranura;
    FontGlyph *g = Font_FindGlyph('A', &ranura);
    s32 u = g->u & 0x3FF, v = g->v & 0x3FF, w = g->u >> 10 & 0x1F, h = g->v >> 10 & 0x1F;
    s32 i;

    assert(g != NULL && w > 0 && h > 0);
    Dib_EmpezarCuadro();
    Font_SetShadowMode(FONT_SHADOW_DROP);       /* (+1, +2) */
    Font_SetShadowColor(0x40302010);
    Font_SetClip(10, 20, 300, 200);
    Font_PrintAsciiAt(50, 56, "A");             /* 56 * 17 / 28 = 34: la línea ya está en un píxel entero */
    Font_PrintAsciiAt(400, 60, "A");            /* fuera del recorte */
    Font_FlushAll();
    assert(gAnotaN == 2);
    for (i = 0; i < 2; i++) {
        assert(gAnota[i].tipo == ANOTA_LETRA && gAnota[i].fuente == ranura->data->tex);
        assert(gAnota[i].subpaleta == ((g->v >> 15) << 1) + (g->u >> 15));
        comprobar_recorte(&gAnota[i], 10, 20, 300, 200);
    }
    /* medio téxel, como los UV del original */
    comprobar_rect(&gAnota[0], 51, 58, 51 + w, 58 + h, u + 0.5f, v + 0.5f, u + w + 0.5f, v + h + 0.5f);
    comprobar_color(&gAnota[0], 0x10, 0x20, 0x30, 0x40);
    comprobar_rect(&gAnota[1], 50, 56, 50 + w, 56 + h, u + 0.5f, v + 0.5f, u + w + 0.5f, v + h + 0.5f);
    comprobar_color(&gAnota[1], 0xFF, 0xFF, 0xFF, 0x80);
}

static void fundidos(void)
{
    s32 i;

    Dib_EmpezarCuadro();
    ColorFade_StartIn(1, 2, 3, 0x14);
    ColorFade_Draw();
    ColorFade_Update();
    ColorFade_Draw();
    assert(gAnotaN == 2 && gAnota[0].tipo == ANOTA_VELO);
    comprobar_color(&gAnota[0], 1, 2, 3, 0x80);
    comprobar_color(&gAnota[1], 1, 2, 3, 0x80 - 6);     /* 0x80 / 0x14 */
    for (i = 0; i < 30; i++)
        ColorFade_Update();
    ColorFade_Draw();
    assert(ColorFade_IsInDone() && gAnotaN == 2);       /* transparente: nada */

    Dib_EmpezarCuadro();
    Fade_Start(1, FADE_IN, 1.0f);       /* el blanco, de opaco a transparente en 30 cuadros */
    Dib_Recorte(1, 2, 3, 4);        /* se quita solo */
    Fade_DrawScreen();
    comprobar_recorte(&gAnota[0], 0, 0, 512, 448);
    assert(gAnotaN == 1 && gAnota[0].tipo == ANOTA_VELO);
    comprobar_color(&gAnota[0], 0xFF, 0xFF, 0xFF, 0x80);
    for (i = 0; i < 15; i++)
        Fade_UpdateAll();
    Fade_DrawScreen();
    comprobar_color(&gAnota[1], 0xFF, 0xFF, 0xFF, 0x40);
    for (i = 0; i < 30; i++)
        Fade_UpdateAll();
    assert(!Fade_IsActive(1));
}

int main(int argc, char **argv)
{
    char datos[512];
    const char *barra = strrchr(argv[0], '/');

    (void)argc;
    /* el ejecutable está en Logic/salida/pc/ */
    snprintf(datos, sizeof datos, "%.*s/../../../BT3Assets/psp/assets/menu", barra ? (int)(barra - argv[0]) : 1,
             barra ? argv[0] : ".");
    Juego_Iniciar(datos);
    preparar_entradas();
    cuadrilatero();
    mascaras();
    imagen();
    lista();
    letras();
    fundidos();
    puts("6 pruebas OK");
    return 0;
}
