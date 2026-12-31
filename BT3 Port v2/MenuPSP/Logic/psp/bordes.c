#include "bordes.h"

#include <math.h>
#include <string.h>

#include "recoloca.h"
#include "sys/gfxm_c.h"

s32 gBordesApagado;
s32 gBordesPaisaje;
BordesCaso gBordesCaso;
const struct TexEntry *gBordesConsola;

#define FUERA (58.5f * 24 / 17)         /* lo que hay desde el borde del original hasta el de la PSP, en sus unidades */
#define DENTRO 90                       /* y lo que sigue desvaneciéndose ya dentro */
#define MINIMO 0.12f                    /* cuánto se ve en el borde de la PSP */
#define PUNTA 44                        /* la punta de las tiras de retratos */

/* De x0 a x1, con la parte de la textura que va de t0 a t1 (0, el lado que se desvanece; 1, el otro) y el alfa de cada extremo. */
static void tramo(const struct TexEntry *pix, const struct TexEntry *clut, const DibVert v[4], const s32 rgba[4], u32 flags,
                  s32 derecha, f32 x0, f32 x1, f32 a0, f32 a1)
{
    const f32 borde = v[derecha].x, ancho = v[!derecha].x - borde, u = v[derecha].u, du = v[!derecha].u - u;
    f32 t0 = (x0 - borde) / ancho, t1 = (x1 - borde) / ancho;
    DibVert s[4];
    s32 i;

    t0 = t0 < 0 ? 0 : t0;               /* fuera del dibujo se repite su última columna */
    t1 = t1 < 0 ? 0 : t1;
    memcpy(s, v, sizeof s);
    for (i = 0; i < 4; i++) {
        s32 cerca = (i & 1) == derecha;

        s[i].x = cerca ? x0 : x1;
        s[i].u = u + du * (cerca ? t0 : t1);
    }
    if (a0 < 1)
        flags |= DIB_DEGRADADO((s32)(rgba[3] * (derecha ? a1 : a0)), (s32)(rgba[3] * (derecha ? a0 : a1)));
    Dib_Textura(pix, clut, s, rgba, flags);
}

/* La máscara de los retratos: su textura es igual en todas las filas, y a lo ancho opaca hasta el téxel 432 de 512, y desde ahí baja
 * hasta 0 pasando por 91 de 255. Con eso basta para dibujar el retrato en tramos con el alfa ya puesto. */
#define NUDOS 3
static const f32 NUDO_U[NUDOS] = { 432, 464, 496 }, NUDO_ALFA[NUDOS] = { 1, 91 / 255.0f, 0 };
static struct {
    s32 vale;
    f32 x[NUDOS];
    s32 alfa;
} sSuave;

static f32 alfa_suave(f32 x)
{
    const f32 *n = sSuave.x;
    f32 signo = n[1] > n[0] ? 1 : -1;
    s32 i;

    if ((x - n[0]) * signo <= 0)
        return sSuave.alfa;
    for (i = 1; i < NUDOS; i++)
        if ((x - n[i]) * signo <= 0)
            return sSuave.alfa * (NUDO_ALFA[i - 1] + (NUDO_ALFA[i] - NUDO_ALFA[i - 1]) * (x - n[i - 1]) / (n[i] - n[i - 1]));
    return 0;
}

static void retrato_suave(const struct TexEntry *pix, const struct TexEntry *clut, const DibVert v[4], const s32 rgba[4], u32 flags)
{
    f32 corte[NUDOS + 2], ancho = v[1].x - v[0].x;
    s32 creciente = sSuave.x[1] > sSuave.x[0], i, k;

    corte[0] = v[0].x;
    corte[NUDOS + 1] = v[1].x;
    for (i = 0; i < NUDOS; i++) {
        f32 x = sSuave.x[creciente ? i : NUDOS - 1 - i];

        corte[i + 1] = x < v[0].x ? v[0].x : x > v[1].x ? v[1].x : x;
    }
    Rec_Fijar(ANC_LLENAR_ARRIBA);       /* de lado a lado, como los retratos cuando no llevan máscara */
    for (i = 0; i <= NUDOS; i++) {
        const f32 a0 = alfa_suave(corte[i]), a1 = alfa_suave(corte[i + 1]);
        const s32 color[4] = { rgba[0], rgba[1], rgba[2], a0 > a1 ? a0 : a1 };
        DibVert s[4];

        if (corte[i + 1] - corte[i] < 0.01f || color[3] <= 0)
            continue;
        memcpy(s, v, sizeof s);
        for (k = 0; k < 4; k++) {
            s[k].x = corte[i + (k & 1)];
            s[k].u = v[0].u + (v[1].u - v[0].u) * (s[k].x - v[0].x) / ancho;
        }
        Dib_Textura(pix, clut, s, color, a0 == a1 ? flags : flags | DIB_DEGRADADO((s32)a0, (s32)a1));
    }
    Rec_Quitar();
}

/* Los paneles y placas que en el original salen del borde de la pantalla: siguen hasta el de la PSP, repitiendo una columna de cerca de su
 * borde. Los primeros téxeles son un reborde más claro, que en un televisor no se veía: se quitan. Si la columna es transparente no se
 * nota. Cerca: lo que falta para que ANC_CENTRO ponga cada cosa donde la pondría ANC_MEDIO. 0 si no es uno de esos. */
#define REBORDE 5.0f
static s32 alargar(const struct TexEntry *pix, const struct TexEntry *clut, const DibVert v[4], const s32 rgba[4], u32 flags)
{
    const s32 iz = v[0].x < v[1].x ? 0 : 1;         /* el vértice de la izquierda: los volteados lo llevan al revés */
    s32 toca[2], i, lado;
    DibVert s[4], t[4];
    f32 dx, paso, sobra = 0;

    s32 suelto = strcmp(Rec_Clip(), REC_SUELTO) == 0;

    if ((gBordesCaso == BORDES_COMPLETOS && strcmp(Rec_Clip(), "Dialog") != 0) || strcmp(Rec_Clip(), "mc_map_plate") == 0
        || (gBordesCaso == BORDES_ENCICLOPEDIA && suelto && v[0].y > 200))
        return 0;
    if (v[!iz].x - v[iz].x < 60 || (flags & (FLASH_QUAD_REPEAT | FLASH_QUAD_MASK)))
        return 0;
    toca[0] = v[iz].x <= 2 && v[!iz].x > 0;
    toca[1] = v[!iz].x >= DIB_ANCHO - 2 && v[iz].x < DIB_ANCHO;
    if ((gBordesCaso == BORDES_CATALOGO || gBordesCaso == BORDES_HISTORIA) && suelto && toca[1] && v[!iz].x > DIB_ANCHO + 100)
        sobra = v[!iz].x - DIB_ANCHO;
    if (!toca[0] && !toca[1])
        return 0;
    dx = Rec_CorreMedio(v) - FUERA;
    paso = (v[!iz].u - v[iz].u) / (v[!iz].x - v[iz].x);         /* téxeles por unidad, hacia la derecha */
    if (paso == 0)
        return 0;
    memcpy(s, v, sizeof s);
    for (i = 0; i < 4; i++)
        s[i].x += dx;
    for (i = 0; i < 4 && sobra > 0; i++)
        if ((i & 1) != iz) {
            s[i].x -= sobra;
            s[i].u -= sobra * paso;
        }
    Rec_Fijar(ANC_CENTRO);
    for (lado = 0; lado < 2; lado++) {
        const s32 borde = lado == 0 ? iz : !iz;
        const f32 signo = lado == 0 ? 1 : -1, ancho = REBORDE / (paso < 0 ? -paso : paso);
        const f32 hasta = lado == 0 ? -FUERA : DIB_ANCHO + FUERA;

        if (!toca[lado] || (s[borde].x - hasta) * signo <= 0)
            continue;
        for (i = 0; i < 4; i++)
            if ((i & 1) == borde) {
                s[i].x += signo * ancho;
                s[i].u += signo * ancho * paso;
            }
        memcpy(t, s, sizeof t);
        for (i = 0; i < 4; i++) {
            t[i].u = s[borde].u;
            t[i].x = (i & 1) == borde ? hasta : s[borde].x;
        }
        Dib_Textura(pix, clut, t, rgba, flags);
    }
    Dib_Textura(pix, clut, s, rgba, flags);
    Rec_Quitar();
    return 1;
}

/* 1 si ya está hecho. */
static s32 con_mascara(const struct TexEntry *pix, const struct TexEntry *clut, const DibVert v[4], const s32 rgba[4], u32 flags)
{
    const char *clip = Rec_Clip();
    s32 i;

    if (flags & FLASH_QUAD_MASK_SET) {
        sSuave.vale = clip != NULL && strncmp(clip, "mc_face_mask_", 13) == 0 && v[0].x == v[2].x && v[0].x != v[1].x;
        for (i = 0; i < NUDOS && sSuave.vale; i++)
            sSuave.x[i] = v[0].x + (v[1].x - v[0].x) * NUDO_U[i] / 512;
        sSuave.alfa = rgba[3];
        return sSuave.vale;
    }
    if (!sSuave.vale || v[0].y != v[1].y || v[0].x != v[2].x || v[1].x != v[3].x || v[0].x >= v[1].x)
        return 0;
    if (rgba[3] > 0x3C)                 /* en la PS2 su alfa solo decide si se dibuja */
        retrato_suave(pix, clut, v, rgba, flags & ~(u32)FLASH_QUAD_MASK);
    return 1;
}

/* La textura entera, de 128 x 128, en 128 x 128 píxeles enteros. El mando quieto tiene el téxel (0, 0) en el píxel (70, 53); la consola lo
 * lleva a (20, 25), entre el título y el guía y a 10 píxeles de los botones. Si el clip se mueve, se mueve con él. */
#define CONSOLA 128
#define CONSOLA_DX (20 - 70)
#define CONSOLA_DY (25 - 53)
static void consola(const struct TexEntry *pix, const struct TexEntry *clut, const DibVert v[4], const s32 rgba[4], u32 flags)
{
    DibVert p[4], s[4];
    f32 x, y, x0, y0, x1, y1;
    s32 i;

    Rec_Vertices(Rec_Actual(), 0, v, p);
    x = p[0].x - (p[1].x - p[0].x) / (v[1].u - v[0].u) * v[0].u;
    y = p[0].y - (p[2].y - p[0].y) / (v[2].v - v[0].v) * v[0].v;
    x = floorf(x + CONSOLA_DX + 0.5f);
    y = floorf(y + CONSOLA_DY + 0.5f);
    Rec_Punto(ANC_CENTRO, 0, 0, &x0, &y0);          /* de píxeles de la PSP a coordenadas del original */
    Rec_Punto(ANC_CENTRO, DIB_ANCHO, DIB_ALTO, &x1, &y1);
    memcpy(s, v, sizeof s);
    for (i = 0; i < 4; i++) {
        s[i].u = i & 1 ? CONSOLA : 0;
        s[i].v = i & 2 ? CONSOLA : 0;
        s[i].x = (x + s[i].u - x0) * DIB_ANCHO / (x1 - x0);
        s[i].y = (y + s[i].v - y0) * DIB_ALTO / (y1 - y0);
    }
    Rec_Fijar(ANC_CENTRO);
    Dib_Textura(pix, clut, s, rgba, flags);
    Rec_Quitar();
}

void Bordes_Textura(const struct TexEntry *pix, const struct TexEntry *clut, const DibVert v[4], const s32 rgba[4], u32 flags)
{
    const char *clip = Rec_Clip();
    s32 derecha, barra, i;
    f32 dx, signo, borde;
    DibVert s[4];

    if (pix == gBordesConsola && pix != NULL && !gBordesApagado && v[1].u != v[0].u && v[2].v != v[0].v) {
        consola(pix, clut, v, rgba, flags);
        return;
    }
    if (gBordesApagado || gBordesCaso == BORDES_NADA) {
        Dib_Textura(pix, clut, v, rgba, flags);
        return;
    }
    if ((flags & (FLASH_QUAD_MASK | FLASH_QUAD_MASK_SET)) && con_mascara(pix, clut, v, rgba, flags))
        return;
    if (clip == NULL || Rec_Actual() != ANC_MEDIO || v[0].y != v[1].y || v[0].x != v[2].x || v[1].x != v[3].x || v[0].x == v[1].x) {
        Dib_Textura(pix, clut, v, rgba, flags);
        return;
    }
    barra = strncmp(clip, "mc_name_plate_", 14) == 0 || strncmp(clip, "mc_form_plate_", 14) == 0;
    barra = barra && v[0].x < v[1].x;
    if (barra && v[1].x - v[0].x > 200) {
        derecha = clip[14] == 'r';
    } else if (strcmp(clip, "mc_plate") == 0 && v[1].x - v[0].x > 500 && v[2].y - v[0].y < 100) {
        derecha = v[0].y > DIB_ALTO / 2;        /* arriba, «1P» a la izquierda; abajo, «COM» a la derecha */
    } else if (v[2].y - v[0].y > 400
               && (strncmp(clip, "mc_single_chara", 15) == 0 || (gBordesCaso == BORDES_HISTORIA && strcmp(clip, REC_SUELTO) == 0))) {
        /* los retratos llenan cada uno su mitad sin ensancharse: antes salían un 32 % más anchos */
        Rec_Fijar(clip[0] == 'm' ? ANC_LLENAR_ARRIBA : ANC_LLENAR);
        Dib_Textura(pix, clut, v, rgba, flags);
        Rec_Quitar();
        return;
    } else if (strcmp(clip, REC_SUELTO) == 0
               && ((gBordesCaso == BORDES_DUELO && fabsf(v[1].x - v[0].x) > 500 && v[2].y - v[0].y > 250 && v[0].y > 190)
                   || (gBordesCaso == BORDES_SAGA && gBordesPaisaje))) {
        /* las rocas y la hierba del paisaje, sueltas encima del fondo: crecen con él. Alargadas se veían como rayas a los lados */
        Rec_Fijar(ANC_LLENAR);
        Dib_Textura(pix, clut, v, rgba, flags);
        Rec_Quitar();
        return;
    } else {
        if (!alargar(pix, clut, v, rgba, flags))
            Dib_Textura(pix, clut, v, rgba, flags);
        return;
    }
    /* todos los tramos se corren lo mismo, lo que le toca al dibujo entero */
    dx = Rec_CorreMedio(v);
    memcpy(s, v, sizeof s);
    for (i = 0; i < 4; i++)
        s[i].x += dx;
    signo = derecha ? -1 : 1;
    borde = s[derecha].x;
    Rec_Fijar(ANC_IZQUIERDA);
    if (barra) {
        f32 medio = MINIMO + (1 - MINIMO) * FUERA / (FUERA + DENTRO);

        tramo(pix, clut, s, rgba, flags, derecha, borde - signo * FUERA, borde, MINIMO, medio);
        tramo(pix, clut, s, rgba, flags, derecha, borde, borde + signo * DENTRO, medio, 1);
        tramo(pix, clut, s, rgba, flags, derecha, borde + signo * DENTRO, s[!derecha].x, 1, 1);
    } else {
        tramo(pix, clut, s, rgba, flags, derecha, borde, borde + signo * PUNTA, 0, 1);
        tramo(pix, clut, s, rgba, flags, derecha, borde + signo * PUNTA, s[!derecha].x, 1, 1);
    }
    Rec_Quitar();
}
