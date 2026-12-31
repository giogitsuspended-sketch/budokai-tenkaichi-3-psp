#include "dib_anota.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "battle/col_c.h"
#include "sys/gfxm_b_b.h"

#define MAXIMO 4096

Anota gAnota[MAXIMO];
s32 gAnotaN;
s32 gAnotaCuadros;
s32 gAnotaEnviado;

static s32 sRecorte[4];

/* Un dibujo mal hecho para la prueba en el acto, sea cual sea lo que estuviera comprobando. */
static void comprobar(s32 bien, const char *que)
{
    if (!bien) {
        fprintf(stderr, "dib_anota: cuadro %d, dibujo %d: %s\n", gAnotaCuadros, gAnotaN, que);
        abort();
    }
}

static s32 tiene_marca(const void *entrada)
{
    u32 marca;

    memcpy(&marca, (const u8 *)entrada + 0x28, 4);
    return marca == DIB_MARCA;
}

static Anota *nueva(AnotaTipo tipo, const s32 rgba[4], u32 flags)
{
    Anota *a = &gAnota[gAnotaN];
    s32 i;

    comprobar(gAnotaN < MAXIMO, "demasiados dibujos en un cuadro");
    memset(a, 0, sizeof *a);
    a->tipo = tipo;
    a->flags = flags;
    for (i = 0; i < 4; i++) {
        comprobar(rgba[i] >= 0 && rgba[i] <= 0xFF, "color fuera de 0..0xFF");
        a->rgba[i] = rgba[i];
    }
    memcpy(a->recorte, sRecorte, sizeof sRecorte);
    a->clip = Rec_Clip();
    a->anclaje = Rec_Actual();
    a->reposo = Rec_Reposo();
    return a;
}

void Dib_Textura(const struct TexEntry *pix, const struct TexEntry *clut, const DibVert v[4], const s32 rgba[4],
                 u32 flags)
{
    Anota *a;

    comprobar(pix != NULL && clut != NULL, "textura nula");
    comprobar(tiene_marca(pix) && tiene_marca(clut), "textura sin la marca PSP1");
    comprobar(pix->pix != NULL && pix->pixSize != 0 && clut->clut != NULL, "textura sin píxeles o sin paleta");
    a = nueva(ANOTA_TEXTURA, rgba, flags);
    a->pix = pix;
    a->clut = clut;
    memcpy(a->v, v, sizeof a->v);
    gAnotaN++;
}

void Dib_Plano(const f32 pt[4][2], const s32 rgba[4], u32 flags)
{
    Anota *a = nueva(ANOTA_PLANO, rgba, flags);
    s32 i;

    for (i = 0; i < 4; i++) {
        a->v[i].x = pt[i][0];
        a->v[i].y = pt[i][1];
    }
    gAnotaN++;
}

void Dib_Letra(const struct FontTex *tex, s32 subpaleta, const DibVert v[4], const s32 rgba[4])
{
    Anota *a;

    comprobar(tex != NULL && tiene_marca(tex), "fuente nula o sin la marca PSP1");
    comprobar(tex->pixelsPtr != 0 && tex->clutPtr != 0, "fuente sin enlazar");
    comprobar(subpaleta >= 0 && subpaleta < 4, "subpaleta fuera de 0..3");
    a = nueva(ANOTA_LETRA, rgba, 0);
    a->fuente = tex;
    a->subpaleta = subpaleta;
    memcpy(a->v, v, sizeof a->v);
    gAnotaN++;
}

/* Aquí se anota todo, cada vez. */
s32 Dib_TextoEmpezar(const void *clave, s32 tam)
{
    comprobar(clave != NULL && tam > 0 && tam <= DIB_CLAVE, "la clave de un texto no cabe");
    return 0;
}

void Dib_TextoAcabar(void)
{
}

void Dib_Recorte(s32 x0, s32 y0, s32 x1, s32 y1)
{
    comprobar(x0 >= 0 && y0 >= 0 && x0 <= x1 && y0 <= y1 && x1 <= DIB_ANCHO && y1 <= DIB_ALTO,
              "recorte fuera de la pantalla");
    sRecorte[0] = x0;
    sRecorte[1] = y0;
    sRecorte[2] = x1;
    sRecorte[3] = y1;
}

void Dib_Velo(u32 rgba)
{
    s32 color[4] = { rgba & 0xFF, rgba >> 8 & 0xFF, rgba >> 16 & 0xFF, rgba >> 24 };

    nueva(ANOTA_VELO, color, 0);
    gAnotaN++;
}

void Dib_EmpezarCuadro(void)
{
    comprobar(Rec_Equilibrado(), "el cuadro anterior dejó un clip o un anclaje abierto");
    gAnotaN = 0;
    Dib_Recorte(0, 0, DIB_ANCHO, DIB_ALTO);
}

void Dib_TerminarCuadro(s32 vsyncs)
{
    comprobar(vsyncs == 1 || vsyncs == 2, "un cuadro dura uno o dos retrazos (los deseos del dragón, dos)");
    gAnotaCuadros++;
    gAnotaEnviado = 1;
    Anota_CuadroTerminado();
}

const u32 *Dib_Esperar(void)
{
    gAnotaEnviado = 0;
    return NULL;
}
