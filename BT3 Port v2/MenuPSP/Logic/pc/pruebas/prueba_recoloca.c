/* Pruebas de la recolocación: las fórmulas, los recortes y qué anclaje lleva lo que dibujan Flash y los textos. */
#include <assert.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "../../psp/archivos.h"
#include "../../psp/consola.h"
#include "../../psp/programa.h"
#include "../../psp/recoloca.h"
#include "../dib_anota.h"
#include "battle/col_c.h"
#include "sys/gfxm_c.h"

void Font_Flush(s32 first);
void Font_FlushAll(void);
s32 Font_GetCmdCount(void);
void Font_PrintAsciiAt(s32 x, s32 y, char *str);
void Font_InitEx(s32 unused, s32 maxCmds);
void Font_SetShadowMode(s32 mode);
s32 Font_GetLineHeight(void);
void Font_Term(void);

void Registro(const char *formato, ...)
{
    (void)formato;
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

/* ---- Fórmulas ---- */

static void cerca(f32 v, f32 esperado)
{
    if (!(fabsf(v - esperado) <= 0.01f)) {
        fprintf(stderr, "%g y no %g\n", v, esperado);
        abort();
    }
}

static void comprobar_punto(Anclaje a, f32 x, f32 y, f32 px, f32 py)
{
    f32 rx, ry;

    Rec_Punto(a, x, y, &rx, &ry);
    cerca(rx, px);
    cerca(ry, py);
}

static void centro(void)
{
    comprobar_punto(ANC_CENTRO, 0, 0, 58.67f, 0);
    comprobar_punto(ANC_CENTRO, 512, 448, 421.33f, 272);
    comprobar_punto(ANC_CENTRO, 256, 224, 240, 136);
}

static void izquierda(void)
{
    comprobar_punto(ANC_IZQUIERDA, 0, 0, 0, 0);
    comprobar_punto(ANC_IZQUIERDA, 512, 448, 362.67f, 272);
}

static void derecha(void)
{
    comprobar_punto(ANC_DERECHA, 0, 0, 117.33f, 0);
    comprobar_punto(ANC_DERECHA, 512, 448, 480, 272);
}

static void llenar(void)
{
    comprobar_punto(ANC_LLENAR, 0, 0, 0, -44);
    comprobar_punto(ANC_LLENAR, 512, 448, 480, 316);
}

static void repetir(void)
{
    comprobar_punto(ANC_REPETIR, 0, 0, 0, 0);
    comprobar_punto(ANC_REPETIR, 512, 448, 480, 272);
}

static void repartir(void)
{
    /* el centro de cada dibujo, de 512 a 480; la forma, como en los demás */
    static const struct { f32 x0, x1, px0, px1; } CASOS[] = {
        { 0, 512, 58.67f, 421.33f },            /* de lado a lado: igual que en el centro */
        { 384, 512, 374.67f, 465.33f },
        { -128, 0, -105.33f, -14.67f },         /* fuera sigue fuera */
        { 512, 640, 494.67f, 585.33f },
        { 200, 100, 176.04f, 105.21f },         /* volteado */
    };
    DibVert ent[4], sal[4];
    u32 k;
    s32 i;

    for (k = 0; k < sizeof CASOS / sizeof CASOS[0]; k++) {
        for (i = 0; i < 4; i++)
            ent[i] = (DibVert){ i & 1 ? CASOS[k].x1 : CASOS[k].x0, i & 2 ? 448 : 224, i, 9 };
        Rec_Vertices(ANC_REPARTIR, 0, ent, sal);
        for (i = 0; i < 4; i++) {
            cerca(sal[i].x, i & 1 ? CASOS[k].px1 : CASOS[k].px0);
            cerca(sal[i].y, i & 2 ? 272 : 136);
            assert(sal[i].u == i);
        }
    }
}

static void rectangulo(DibVert v[4], f32 x0, f32 x1, f32 u0, f32 u1)
{
    s32 i;

    for (i = 0; i < 4; i++)
        v[i] = (DibVert){ i & 1 ? x1 : x0, i & 2 ? 448 : 224, i & 1 ? u1 : u0, i & 2 ? 127 : 1 };
}

static void comprobar_pieza(const DibVert v[4], f32 x0, f32 x1, f32 u0, f32 u1)
{
    s32 i;

    for (i = 0; i < 4; i++) {
        cerca(v[i].x, i & 1 ? x1 : x0);
        cerca(v[i].u, i & 1 ? u1 : u0);
        cerca(v[i].y, i & 2 ? 272 : 136);
        cerca(v[i].v, i & 2 ? 127 : 1);
    }
}

static void piezas(void)
{
    DibVert ent[4], sal[REC_PIEZAS][4], solo[4];
    s32 a;

    /* la ventana: 128 al lado del guía, donde empieza la textura, y 32 al otro, con sus proporciones; en medio, el resto. Del derecho
     * (las opciones) y del revés (el menú principal) */
    rectangulo(ent, 0, 512, 0, 512);
    assert(Rec_Piezas(ANC_VENTANA, 0, ent, sal) == 3);
    comprobar_pieza(sal[0], 0, 90.67f, 0, 128);
    comprobar_pieza(sal[1], 90.67f, 457.33f, 128, 480);
    comprobar_pieza(sal[2], 457.33f, 480, 480, 512);
    rectangulo(ent, 512, 0, 0, 512);
    assert(Rec_Piezas(ANC_VENTANA, 0, ent, sal) == 3);
    comprobar_pieza(sal[0], 480, 389.33f, 0, 128);
    comprobar_pieza(sal[1], 389.33f, 22.67f, 128, 480);
    comprobar_pieza(sal[2], 22.67f, 0, 480, 512);
    /* lo que no va de lado a lado, y las letras, a la izquierda */
    rectangulo(ent, 26, 100, 0, 74);
    assert(Rec_Piezas(ANC_VENTANA, 0, ent, sal) == 1);
    comprobar_pieza(sal[0], 18.42f, 70.83f, 0, 74);
    Rec_Vertices(ANC_VENTANA, 0, ent, solo);
    assert(memcmp(solo, sal[0], sizeof solo) == 0);

    /* con los demás, una pieza igual que la de Rec_Vertices */
    rectangulo(ent, 0, 512, 5, 517);
    for (a = 0; a < ANC_CUANTOS; a++) {
        if (a == ANC_VENTANA || a == ANC_BANDA || a == ANC_MEDIO)       /* tienen su prueba */
            continue;
        assert(Rec_Piezas(a, FLASH_QUAD_REPEAT, ent, sal) == 1);
        Rec_Vertices(a, FLASH_QUAD_REPEAT, ent, solo);
        assert(memcmp(solo, sal[0], sizeof solo) == 0);
    }
}

/* Las ventanas de elección: al centro mientras están en la pantalla; aparcadas fuera, siguen fuera. */
static void medio(void)
{
    DibVert ent[4], sal[REC_PIEZAS][4];
    s32 a;

    rectangulo(ent, 136, 392, 0, 256);          /* quieta */
    assert(Rec_Piezas(ANC_MEDIO, 0, ent, sal) == 1);
    comprobar_pieza(sal[0], 155, 336.33f, 0, 256);
    rectangulo(ent, 0, 512, 0, 512);
    Rec_Piezas(ANC_MEDIO, 0, ent, sal);
    comprobar_pieza(sal[0], 58.67f, 421.33f, 0, 512);
    rectangulo(ent, -172, 84, 0, 256);          /* aparcada a la izquierda: como si fuera de la izquierda */
    Rec_Piezas(ANC_MEDIO, 0, ent, sal);
    comprobar_pieza(sal[0], -121.83f, 59.5f, 0, 256);
    rectangulo(ent, 518, 774, 0, 256);          /* y a la derecha */
    Rec_Piezas(ANC_MEDIO, 0, ent, sal);
    comprobar_pieza(sal[0], 484.25f, 665.58f, 0, 256);
    /* con su sitio en la tabla, todas las piezas de una ventana se corren lo mismo mientras entra */
    Rec_PonerReposo(166);
    rectangulo(ent, 134 + 125, 198 + 125, 0, 64);
    Rec_Piezas(ANC_MEDIO, 0, ent, sal);
    comprobar_pieza(sal[0], 259 * 17 / 24.0f + 88, 323 * 17 / 24.0f + 88, 0, 64);
    Rec_PonerReposo(481);
    rectangulo(ent, 449 + 125, 513 + 125, 0, 64);
    Rec_Piezas(ANC_MEDIO, 0, ent, sal);
    comprobar_pieza(sal[0], 574 * 17 / 24.0f + 88, 638 * 17 / 24.0f + 88, 0, 64);
    Rec_PonerReposo(0);
    /* lo que ocupa casi todo el alto (el velo, el panel de las canciones) es fondo: de lado a lado */
    rectangulo(ent, 256, 512, 0, 256);
    ent[0].y = ent[1].y = 0;
    ent[2].y = ent[3].y = 448;
    Rec_Piezas(ANC_MEDIO, 0, ent, sal);
    cerca(sal[0][0].x, 240);
    cerca(sal[0][3].x, 480);
    cerca(sal[0][3].y, 272);
    comprobar_punto(ANC_MEDIO, 256, 224, 240, 136);
    rectangulo(ent, 20, 30, 0, 10);             /* una letra al principio de una línea larga */
    Rec_Vertices(ANC_MEDIO, 0, ent, sal[0]);
    comprobar_pieza(sal[0], 72.83f, 79.92f, 0, 10);
    for (a = 0; a < ANC_CUANTOS; a++) {         /* el camino corto de las letras (Dib_Letra) da lo mismo que Rec_Vertices */
        f32 x, y;

        if (!Rec_Simple(a))
            continue;
        Rec_Vertices(a, 0, ent, sal[0]);
        Rec_Punto(a, ent[3].x, ent[3].y, &x, &y);
        cerca(sal[0][3].x, x);
        cerca(sal[0][3].y, y);
    }
    assert(Rec_Simple(ANC_MEDIO) && Rec_Simple(ANC_VENTANA) && !Rec_Simple(ANC_REPARTIR));
}

/* Las placas de las opciones: a la izquierda, y las bandas se estiran hasta donde tocaban por la derecha. */
static void banda(void)
{
    DibVert ent[4], sal[REC_PIEZAS][4];

    rectangulo(ent, 80, 592, 0, 512);           /* el principio, con sus proporciones; el final, fuera de la pantalla */
    assert(Rec_Piezas(ANC_BANDA, 0, ent, sal) == 3);
    comprobar_pieza(sal[0], 56.67f, 90.67f, 0, 48);
    comprobar_pieza(sal[1], 90.67f, 502.67f, 48, 464);
    comprobar_pieza(sal[2], 502.67f, 536.67f, 464, 512);
    rectangulo(ent, -82, 430, 0, 512);          /* las canciones: al revés */
    assert(Rec_Piezas(ANC_BANDA, 0, ent, sal) == 3);
    cerca(sal[0][0].x, -58.08f);
    cerca(sal[2][1].x, 421.92f);
    rectangulo(ent, -450, 62, 0, 512);          /* aparcadas: fuera se quedan */
    assert(Rec_Piezas(ANC_BANDA, 0, ent, sal) == 3);
    cerca(sal[2][1].x, 43.92f);
    rectangulo(ent, 566, 1078, 0, 512);
    assert(Rec_Piezas(ANC_BANDA, 0, ent, sal) == 3);
    assert(sal[0][0].x > 480);
    rectangulo(ent, 75, 139, 0, 64);            /* el cascabel, que no es una banda */
    assert(Rec_Piezas(ANC_BANDA, 0, ent, sal) == 1);
    comprobar_pieza(sal[0], 53.13f, 98.46f, 0, 64);
    rectangulo(ent, 140, 652, 0, 512);          /* el texto, tan largo como la banda, no se estira */
    assert(Rec_Piezas(ANC_PLACA, 0, ent, sal) == 1);
    comprobar_pieza(sal[0], 99.17f, 461.83f, 0, 512);
}

/* Dentro de una banda, un hijo puede tener su propia fila. Dentro de lo demás, no: una ventana lleva dentro clips que se llaman como
 * los de la pantalla. */
static void hijo_de_banda(void)
{
    static const AnclajeClip TABLA[] = {
        { "placa", ANC_BANDA, 0 }, { "texto", ANC_PLACA, 0 }, { "ventana", ANC_MEDIO, 0 }, { "otra", ANC_DERECHA, 0 },
    };

    Rec_Pantalla(TABLA, 4);
    Rec_EntrarClip("placa");
    assert(Rec_Actual() == ANC_BANDA);
    Rec_EntrarClip("sin fila");
    assert(Rec_Actual() == ANC_BANDA);
    Rec_EntrarClip("texto");
    assert(Rec_Actual() == ANC_PLACA && strcmp(Rec_Clip(), "placa") == 0);
    Rec_EntrarClip("nieto");
    assert(Rec_Actual() == ANC_PLACA);
    Rec_SalirClip();
    Rec_SalirClip();
    assert(Rec_Actual() == ANC_BANDA);
    Rec_SalirClip();
    Rec_SalirClip();
    Rec_EntrarClip("ventana");
    Rec_EntrarClip("placa");
    assert(Rec_Actual() == ANC_MEDIO);
    Rec_SalirClip();
    Rec_SalirClip();
    assert(Rec_Equilibrado());
    Rec_Pantalla(NULL, 0);
}

static void vertices(void)
{
    /* no es un rectángulo: cada esquina va a su sitio */
    static const DibVert ENT[4] = { { 0, 0, 1, 5 }, { 512, 10, 65, 6 }, { -8, 448, 1, 7 }, { 500, 440, 65, 8 } };
    static const DibVert VOLTEADO[4] = { { 0, 0, 64, 0 }, { 512, 0, 0, 0 }, { 0, 448, 64, 9 }, { 512, 448, 0, 9 } };
    DibVert sal[4];
    s32 a, i;

    for (a = ANC_CENTRO; a <= ANC_REPETIR; a++) {
        u32 flags = a == ANC_REPETIR ? FLASH_QUAD_ADD | FLASH_QUAD_FLIPX : FLASH_QUAD_REPEAT;

        /* sin la marca o con otro anclaje, u no cambia */
        Rec_Vertices(a, flags, ENT, sal);
        for (i = 0; i < 4; i++) {
            comprobar_punto(a, ENT[i].x, ENT[i].y, sal[i].x, sal[i].y);
            assert(sal[i].u == ENT[i].u && sal[i].v == ENT[i].v);
        }
    }
    /* de 64 téxeles a 64 * 480 / 362,667 = 84,706, con el centro en 33 */
    Rec_Vertices(ANC_REPETIR, FLASH_QUAD_REPEAT | FLASH_QUAD_ADD, ENT, sal);
    for (i = 0; i < 4; i++) {
        comprobar_punto(ANC_REPETIR, ENT[i].x, ENT[i].y, sal[i].x, sal[i].y);
        cerca(sal[i].u, i & 1 ? 33 + 42.353f : 33 - 42.353f);
        assert(sal[i].v == ENT[i].v);
    }
    /* volteado, y sobre los mismos vértices */
    memcpy(sal, VOLTEADO, sizeof sal);
    Rec_Vertices(ANC_REPETIR, FLASH_QUAD_REPEAT, sal, sal);
    for (i = 0; i < 4; i++) {
        cerca(sal[i].x, i & 1 ? 480 : 0);
        cerca(sal[i].u, i & 1 ? 32 - 42.353f : 32 + 42.353f);
    }
}

static void comprobar_caja(Anclaje a, s32 x0, s32 y0, s32 x1, s32 y1, s32 px0, s32 py0, s32 px1, s32 py1)
{
    s32 r[4];

    Rec_Caja(a, x0, y0, x1, y1, &r[0], &r[1], &r[2], &r[3]);
    if (r[0] != px0 || r[1] != py0 || r[2] != px1 || r[3] != py1) {
        fprintf(stderr, "anclaje %d, caja (%d, %d, %d, %d): (%d, %d, %d, %d) y no (%d, %d, %d, %d)\n", a, x0, y0, x1, y1,
                r[0], r[1], r[2], r[3], px0, py0, px1, py1);
        abort();
    }
}

static void cajas(void)
{
    s32 a;

    /* en y: 28 * 17/28 = 17 justo; 101 * 17/28 = 61,3 */
    comprobar_caja(ANC_CENTRO, 10, 28, 101, 101, 65, 17, 131, 62);          /* 65,75 y 130,2 */
    comprobar_caja(ANC_IZQUIERDA, 10, 28, 101, 101, 7, 17, 72, 62);         /* 7,08 y 71,5 */
    comprobar_caja(ANC_DERECHA, 10, 28, 101, 101, 124, 17, 189, 62);        /* 124,4 y 188,9 */
    comprobar_caja(ANC_LLENAR, 10, 28, 101, 101, 9, 0, 95, 38);             /* 9,4 y 94,7; -21,5 y 37,2 */
    comprobar_caja(ANC_REPETIR, 10, 28, 101, 101, 9, 17, 95, 62);
    /* las que caen en un píxel justo no crecen */
    comprobar_caja(ANC_CENTRO, 256, 224, 280, 448, 240, 136, 257, 272);
    comprobar_caja(ANC_LLENAR, 256, 224, 512, 280, 240, 136, 480, 181);
    comprobar_caja(ANC_DERECHA, 488, 0, 512, 224, 463, 0, 480, 136);

    for (a = ANC_CENTRO; a <= ANC_REPETIR; a++) {
        comprobar_caja(a, 0, 0, 512, 448, 0, 0, 480, 272);
        comprobar_caja(a, 0, 0, 511, 447, 0, 0, 480, 272);      /* el de los textos si nadie lo cambia */
        comprobar_caja(a, -5, -5, 600, 500, 0, 0, 480, 272);
        comprobar_caja(a, 11, 20, 11, 60, 0, 0, 0, 0);          /* vacías */
        comprobar_caja(a, 11, 20, 50, 20, 0, 0, 0, 0);
    }
    /* un lado que no llega: ya no es toda la pantalla */
    comprobar_caja(ANC_CENTRO, 1, 0, 512, 448, 59, 0, 422, 272);
    comprobar_caja(ANC_CENTRO, 0, 0, 510, 448, 58, 0, 420, 272);
    comprobar_caja(ANC_CENTRO, 0, 0, 512, 446, 58, 0, 422, 271);
    /* fuera de la pantalla de la PSP */
    comprobar_caja(ANC_LLENAR, 0, 0, 512, 28, 0, 0, 480, 0);
    comprobar_caja(ANC_DERECHA, -400, 0, 600, 56, 0, 0, 480, 34);
}

/* ---- Qué anclaje vale ---- */

static const AnclajeClip TABLA[] = {
    { "", ANC_REPETIR, 0 },          /* un clip sin nombre no se busca */
    { "a", ANC_IZQUIERDA, 0 },
    { "b", ANC_DERECHA, 0 },
    { "fondo", ANC_LLENAR, 0 },
};
#define N_TABLA ((s32)(sizeof TABLA / sizeof TABLA[0]))

static const AnclajeClip CON_SUELTOS[] = { { REC_SUELTO, ANC_REPARTIR, 0 }, { "b", ANC_DERECHA, 0 } };

static void anidar(void)
{
    s32 i;

    Rec_Pantalla(TABLA, N_TABLA);
    assert(Rec_Actual() == ANC_CENTRO && Rec_Equilibrado());
    Rec_Fijar(ANC_LLENAR);
    assert(Rec_Actual() == ANC_LLENAR && !Rec_Equilibrado());
    Rec_EntrarClip("a");                        /* lo fijado gana al clip */
    assert(Rec_Actual() == ANC_LLENAR);
    Rec_Fijar(ANC_CENTRO);
    assert(Rec_Actual() == ANC_CENTRO);
    Rec_Quitar();
    assert(Rec_Actual() == ANC_LLENAR);
    Rec_Quitar();
    assert(Rec_Actual() == ANC_IZQUIERDA && !Rec_Equilibrado());
    Rec_SalirClip();
    assert(Rec_Actual() == ANC_CENTRO && Rec_Equilibrado());

    /* más de los que se guardan: no escribe fuera y se deshace bien */
    Rec_Fijar(ANC_DERECHA);
    for (i = 0; i < 20; i++)
        Rec_Fijar(ANC_LLENAR);
    assert(Rec_Actual() == ANC_LLENAR);
    for (i = 0; i < 20; i++)
        Rec_Quitar();
    assert(Rec_Actual() == ANC_DERECHA);
    Rec_Quitar();
    assert(Rec_Equilibrado());

    Rec_Pantalla(NULL, 0);
    Rec_EntrarClip("a");
    assert(Rec_Actual() == ANC_CENTRO);
    Rec_SalirClip();
}

/* ---- Películas de Flash hechas a mano ---- */

/* Un archivo con una sola forma: un cuadrilátero sin textura. */
static struct __attribute__((packed)) {
    struct __attribute__((packed)) {
        u8 codigo, cero;
        u16 cuantos;
        u32 tamano;
    } formas, forma;
    u16 cuadros;
    FlashShapeQuad q;
    u8 fin[8];
} archivo = {
    { 4, 0, 1, 8 + 2 + sizeof(FlashShapeQuad) },
    { 0, 0, 0, 2 + sizeof(FlashShapeQuad) },
    1,
    { -1, 0, 0x10203080, 0, 100, 0, 50 },
    { 0 },
};

#define HUECOS 8
typedef struct {
    Flash flash;
    FlashTl raiz;
    FlashSlot huecos[HUECOS];
} Pelicula;

static FlashShape forma;

static void preparar_forma(void)
{
    forma.used = 1;
    Flash_MtxIdentity(&forma.mtx);
    Flash_CxformIdentity(&forma.cx);
}

static void preparar_pelicula(Pelicula *p)
{
    memset(p, 0, sizeof *p);
    p->flash.data = (u8 *)&archivo;
    p->flash.root = &p->raiz;
    p->raiz.owner = &p->flash;
    p->raiz.slots = p->huecos;
    p->raiz.depths = HUECOS;
}

/* Un clip visible con una forma en su profundidad 1 y, si lo hay, un hijo en la 2. */
typedef struct {
    FlashClip clip;
    FlashSlot huecos[2];
} Clip;

static FlashClip *preparar_clip(Clip *c, Pelicula *p, const char *nombre, FlashClip *hijo)
{
    memset(c, 0, sizeof *c);
    strcpy(c->clip.name, nombre);
    c->clip.flags = FLASH_CLIP_USED | FLASH_CLIP_VISIBLE;
    c->clip.prop.alpha = 1.0f;
    Flash_MtxIdentity(&c->clip.prop.mtx);
    Flash_CxformIdentity(&c->clip.prop.cx);
    c->clip.tl.owner = &p->flash;
    c->clip.tl.slots = c->huecos;
    c->clip.tl.depths = 2;
    c->huecos[0].shape = &forma;
    c->huecos[1].clip = hijo;
    return &c->clip;
}

/* Lo dibujado en el cuadro, por orden: estos anclajes y nada más. */
static void comprobar_anclajes(const Anclaje *esperados, s32 n)
{
    s32 i;

    for (i = 0; i < gAnotaN && i < n; i++)
        if (gAnota[i].anclaje != esperados[i]) {
            fprintf(stderr, "dibujo %d: anclaje %d y no %d\n", i, gAnota[i].anclaje, esperados[i]);
            abort();
        }
    if (gAnotaN != n) {
        fprintf(stderr, "%d dibujos y no %d\n", gAnotaN, n);
        abort();
    }
}
#define ANCLAJES(...) \
    comprobar_anclajes((const Anclaje[]){ __VA_ARGS__ }, sizeof (Anclaje[]){ __VA_ARGS__ } / sizeof(Anclaje))

static void dibujar_plano(void *arg)
{
    static const f32 PT[4][2] = { { 0, 0 }, { 10, 0 }, { 0, 10 }, { 10, 10 } };
    static const s32 COLOR[4] = { 1, 2, 3, 0x80 };

    (void)arg;
    Dib_Plano(PT, COLOR, 0);
}

static void dibujar_plano_encima(void *arg, FlashProp *prop)
{
    assert(prop != NULL);
    dibujar_plano(arg);
}

static void dibujar_pelicula(void *arg)
{
    Flash_Draw(arg);
}

static void hijo_hereda(void)
{
    static Pelicula p, otra;
    static Clip a, b, bb, oculto, en_otra;

    Rec_Pantalla(TABLA, N_TABLA);
    Rec_EntrarClip("a");
    Rec_EntrarClip("b");
    assert(Rec_Actual() == ANC_IZQUIERDA);
    Rec_SalirClip();
    assert(Rec_Actual() == ANC_IZQUIERDA);
    Rec_SalirClip();
    assert(Rec_Actual() == ANC_CENTRO && Rec_Equilibrado());

    /* lo mismo con Flash: forma suelta, «a» con «b» dentro, «b» suelto, un clip oculto y otra forma suelta */
    preparar_pelicula(&p);
    p.huecos[0].shape = &forma;
    p.huecos[1].clip = preparar_clip(&a, &p, "a", preparar_clip(&b, &p, "b", NULL));
    p.huecos[2].clip = preparar_clip(&bb, &p, "b", NULL);
    p.huecos[3].clip = preparar_clip(&oculto, &p, "a", NULL);
    oculto.clip.flags &= ~FLASH_CLIP_VISIBLE;
    p.huecos[4].shape = &forma;
    Dib_EmpezarCuadro();
    Flash_Draw(&p.flash);
    ANCLAJES(ANC_CENTRO, ANC_IZQUIERDA, ANC_IZQUIERDA, ANC_DERECHA, ANC_CENTRO);
    assert(Rec_Equilibrado());

    /* las tres funciones que llama un clip también van con él, y las de su hijo con el de primer nivel */
    a.clip.preDraw = dibujar_plano;
    a.clip.drawOver = dibujar_plano_encima;
    a.clip.postDraw = dibujar_plano;
    b.clip.preDraw = dibujar_plano;
    b.clip.drawOver = dibujar_plano_encima;
    b.clip.postDraw = dibujar_plano;
    oculto.clip.preDraw = dibujar_plano;        /* oculto: no se la llama */
    Dib_EmpezarCuadro();
    Flash_Draw(&p.flash);
    ANCLAJES(ANC_CENTRO,
             ANC_IZQUIERDA, ANC_IZQUIERDA,                                      /* a: antes y forma */
             ANC_IZQUIERDA, ANC_IZQUIERDA, ANC_IZQUIERDA, ANC_IZQUIERDA,        /* b dentro de a */
             ANC_IZQUIERDA, ANC_IZQUIERDA,                                      /* a: encima y después */
             ANC_DERECHA, ANC_CENTRO);

    /* otra película dibujada desde «b»: todo a la derecha, también su forma suelta y su clip «a» */
    preparar_pelicula(&otra);
    otra.huecos[0].shape = &forma;
    otra.huecos[1].clip = preparar_clip(&en_otra, &otra, "a", NULL);
    p.huecos[1].clip = NULL;
    bb.clip.postDraw = dibujar_pelicula;
    bb.clip.postArg = &otra.flash;
    Dib_EmpezarCuadro();
    Flash_Draw(&p.flash);
    ANCLAJES(ANC_CENTRO, ANC_DERECHA, ANC_DERECHA, ANC_DERECHA, ANC_CENTRO);
    Dib_EmpezarCuadro();        /* suelta, cada cosa al suyo */
    Flash_Draw(&otra.flash);
    ANCLAJES(ANC_CENTRO, ANC_IZQUIERDA);

    /* las formas sueltas tienen su fila en la tabla; las de dentro de un clip van con él */
    Rec_Pantalla(CON_SUELTOS, 2);
    Dib_EmpezarCuadro();
    Flash_Draw(&p.flash);
    ANCLAJES(ANC_REPARTIR, ANC_DERECHA, ANC_DERECHA, ANC_DERECHA, ANC_REPARTIR);
}

static void nombre_ausente(void)
{
    static Pelicula p;
    static Clip x, sin_nombre, hijo;

    Rec_Pantalla(TABLA, N_TABLA);
    Rec_EntrarClip("no está");
    assert(Rec_Actual() == ANC_CENTRO);
    Rec_SalirClip();
    Rec_EntrarClip(NULL);
    assert(Rec_Actual() == ANC_CENTRO);
    Rec_SalirClip();

    /* el hijo «b» sigue sin decidir */
    preparar_pelicula(&p);
    p.huecos[0].clip = preparar_clip(&x, &p, "x", NULL);
    p.huecos[1].clip = preparar_clip(&sin_nombre, &p, "", preparar_clip(&hijo, &p, "b", NULL));
    Dib_EmpezarCuadro();
    Flash_Draw(&p.flash);
    ANCLAJES(ANC_CENTRO, ANC_CENTRO, ANC_CENTRO);
}

static void escribir(void *arg, FlashProp *prop)
{
    (void)prop;
    Font_PrintAsciiAt(50, 60, arg);
}

/* Cada línea empieza en un píxel entero de la PSP, a menos de medio de su sitio, y las letras y sus sombras se mueven con ella. */
static void lineas_en_su_pixel(void)
{
    static char DOS[] = "Ai\nB";
    s32 y, i;

    Rec_Pantalla(NULL, 0);
    Font_FlushAll();            /* lo que quede de otra prueba */
    for (y = -10; y < 440; y += 7) {
        Dib_EmpezarCuadro();
        Font_SetShadowMode(FONT_SHADOW_DROP);       /* antes de cada letra, su sombra, en (+1, +2) */
        Font_PrintAsciiAt(50, y, DOS);
        Font_SetShadowMode(FONT_SHADOW_NONE);
        Font_FlushAll();
        for (i = 0; i < gAnotaN; i += 2) {
            const DibVert *sombra = gAnota[i].v, *letra = gAnota[i + 1].v;
            f32 px, py, antes;
            s32 linea = y + (letra[0].x == 50 && i > 0 ? Font_GetLineHeight() : 0);

            Rec_Punto(ANC_CENTRO, 0, letra[0].y, &px, &py);
            Rec_Punto(ANC_CENTRO, 0, linea, &px, &antes);
            cerca(py, floorf(py + 0.5f));
            if (!(fabsf(py - antes) <= 0.51f)) {
                fprintf(stderr, "y %d, dibujo %d: %g y no %g\n", y, i, py, antes);
                abort();
            }
            cerca(sombra[0].y - letra[0].y, 2);
            cerca(letra[2].y - letra[0].y, floorf(letra[2].y - letra[0].y + 0.5f));      /* la altura no cambia */
        }
    }
    assert(gAnotaN > 0);
}

static void texto_en_cola(void)
{
    static Pelicula p;
    static Clip a, b;

    Rec_Pantalla(TABLA, N_TABLA);
    preparar_pelicula(&p);
    p.huecos[0].clip = preparar_clip(&b, &p, "b", NULL);
    p.huecos[1].clip = preparar_clip(&a, &p, "a", NULL);
    b.huecos[0].shape = a.huecos[0].shape = NULL;
    b.clip.drawOver = escribir;
    b.clip.overArg = "AB";
    a.clip.drawOver = escribir;
    a.clip.overArg = "C";

    Dib_EmpezarCuadro();
    Flash_Draw(&p.flash);
    Font_PrintAsciiAt(50, 60, "D");
    assert(gAnotaN == 0 && Font_GetCmdCount() == 3);
    Font_FlushAll();
    assert(gAnota[0].tipo == ANOTA_LETRA);
    ANCLAJES(ANC_DERECHA, ANC_DERECHA, ANC_IZQUIERDA, ANC_CENTRO);
    assert(Rec_Equilibrado());

    /* los mismos sitios de la cola con otros anclajes; se vacía desde el 1 y se vuelve a llenar */
    Dib_EmpezarCuadro();
    Font_PrintAsciiAt(50, 60, "D");
    Flash_Draw(&p.flash);
    Font_Flush(1);
    ANCLAJES(ANC_DERECHA, ANC_DERECHA, ANC_IZQUIERDA);
    assert(Font_GetCmdCount() == 1);
    Rec_Fijar(ANC_LLENAR);
    Font_PrintAsciiAt(50, 60, "E");
    Rec_Quitar();
    Font_PrintAsciiAt(50, 60, "F");
    Dib_EmpezarCuadro();
    Rec_EntrarClip("a");        /* al volcarlos ya no cuenta dónde se está */
    Font_FlushAll();
    dibujar_plano(NULL);
    Rec_SalirClip();
    ANCLAJES(ANC_CENTRO, ANC_LLENAR, ANC_CENTRO, ANC_IZQUIERDA);

    /* la tabla tiene el tamaño de la cola, sea cual sea */
    Font_Term();
    Font_InitEx(1, 300);
    Dib_EmpezarCuadro();
    Rec_Fijar(ANC_DERECHA);
    while (Font_GetCmdCount() < 300)
        Font_PrintAsciiAt(50, 60, "A");
    Rec_Quitar();
    Font_Flush(299);
    ANCLAJES(ANC_DERECHA);
}

static void quitar_de_mas(void)
{
    /* de más, sin nada abierto: el siguiente Rec_Fijar escribiría delante de la tabla */
    Rec_Quitar();
    Rec_Quitar();
    assert(!Rec_Equilibrado() && Rec_Actual() == ANC_CENTRO);
    Rec_Fijar(ANC_DERECHA);
    assert(Rec_Actual() == ANC_DERECHA);
    Rec_Quitar();
    assert(Rec_Actual() == ANC_CENTRO && !Rec_Equilibrado());
    Rec_Reiniciar();
    assert(Rec_Equilibrado());

    Rec_Pantalla(TABLA, N_TABLA);
    Rec_SalirClip();
    assert(!Rec_Equilibrado());
    Rec_EntrarClip("a");        /* sigue siendo el primer nivel */
    assert(Rec_Actual() == ANC_IZQUIERDA);
    Rec_SalirClip();
    assert(!Rec_Equilibrado());
    Rec_Reiniciar();
    assert(Rec_Equilibrado());

    Rec_EntrarClip("a");
    Rec_Fijar(ANC_LLENAR);
    Rec_Reiniciar();
    assert(Rec_Equilibrado() && Rec_Actual() == ANC_CENTRO);
    Rec_Pantalla(NULL, 0);
}

int main(int argc, char **argv)
{
    char datos[512];
    const char *barra = strrchr(argv[0], '/');

    (void)argc;
    /* el ejecutable está en Logic/salida/pc/ */
    snprintf(datos, sizeof datos, "%.*s/../../../BT3Assets/psp/assets/menu", barra ? (int)(barra - argv[0]) : 1,
             barra ? argv[0] : ".");
    centro();
    izquierda();
    derecha();
    llenar();
    repetir();
    repartir();
    piezas();
    medio();
    banda();
    hijo_de_banda();
    vertices();
    cajas();
    anidar();
    quitar_de_mas();
    Juego_Iniciar(datos);
    preparar_forma();
    hijo_hereda();
    nombre_ausente();
    texto_en_cola();
    lineas_en_su_pixel();
    puts("18 pruebas OK");
    return 0;
}
