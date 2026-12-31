#include "recoloca.h"

#include <stddef.h>
#include <math.h>
#include <string.h>

#include "sys/gfxm_c.h"

/* ---- Qué anclaje vale ---- */

#define FIJADOS_MAX 8

static const AnclajeClip *sTabla;
static s32 sTablaN;
static s32 sNivel;                      /* clips abiertos */
static const char *sNombre;             /* el del clip de primer nivel, con sNivel > 0 */
static Anclaje sClip;                   /* el del clip de primer nivel, con sNivel > 0 */
static s32 sHijo;                       /* el nivel de un hijo con su propia fila, dentro de un ANC_BANDA; 0, ninguno */
static Anclaje sClipHijo;
static s32 sReposo;
static Anclaje sFondo = ANC_LLENAR;
static Anclaje sFijados[FIJADOS_MAX];
static s32 sFijadosN;                   /* puede pasar del máximo: los que no caben repiten el último */
static s32 sSobran;                     /* se salió o se quitó más de lo abierto */

void Rec_Pantalla(const AnclajeClip *tabla, s32 n)
{
    sTabla = tabla;
    sTablaN = tabla != NULL ? n : 0;
}

static const AnclajeClip *buscar(const char *nombre)
{
    static const AnclajeClip NADA = { "", ANC_CENTRO, 0 };
    s32 i;

    if (nombre == NULL || nombre[0] == 0)
        return &NADA;
    for (i = 0; i < sTablaN; i++)
        if (strcmp(sTabla[i].clip, nombre) == 0)
            return &sTabla[i];
    return &NADA;
}

void Rec_EntrarClip(const char *nombre)
{
    if (sNivel == 0) {
        const AnclajeClip *c = buscar(nombre);

        if (c->clip[0] == 0 && nombre != NULL && strncmp(nombre, "mc_guide", 8) == 0)
            c = buscar(REC_GUIAS);
        if (c->clip[0] == 0)
            c = buscar(REC_RESTO);
        sNombre = nombre;
        sClip = c->a;
        sReposo = c->reposo;
        sHijo = 0;
    } else if (sClip == ANC_BANDA && sHijo == 0 && (sClipHijo = buscar(nombre)->a) != ANC_CENTRO) {
        sHijo = sNivel;
    }
    sNivel++;
}

void Rec_Lado(const f32 pt[4][2])
{
    if (sClip == ANC_LADO && sNivel > 0)
        sClip = pt[0][0] + pt[1][0] + pt[2][0] + pt[3][0] < 4 * DIB_ANCHO / 2 ? ANC_IZQUIERDA : ANC_DERECHA;
}

void Rec_SalirClip(void)
{
    if (sNivel > 0)
        sNivel--;
    else
        sSobran = 1;
    if (sNivel <= sHijo)
        sHijo = 0;
}

s32 Rec_Reposo(void)
{
    return sNivel > 0 ? sReposo : 0;
}

void Rec_PonerReposo(s32 x)
{
    sReposo = x;
}

void Rec_PonerFondo(Anclaje a)
{
    sFondo = a;
}

Anclaje Rec_Fondo(void)
{
    return sFondo;
}

const char *Rec_Clip(void)
{
    return sNivel > 0 ? sNombre : NULL;
}

s32 gRec43;

Anclaje Rec_Actual(void)
{
    if (gRec43)
        return gRec43 == 2 ? ANC_ESTIRADO : ANC_CENTRO;
    if (sFijadosN > 0)
        return sFijados[(sFijadosN < FIJADOS_MAX ? sFijadosN : FIJADOS_MAX) - 1];
    return sNivel == 0 ? ANC_CENTRO : sHijo > 0 ? sClipHijo : sClip == ANC_LADO ? ANC_CENTRO : sClip;
}

void Rec_Fijar(Anclaje a)
{
    if (sFijadosN < FIJADOS_MAX)
        sFijados[sFijadosN] = a;
    sFijadosN++;
}

void Rec_Quitar(void)
{
    if (sFijadosN > 0)
        sFijadosN--;
    else
        sSobran = 1;
}

s32 Rec_Equilibrado(void)
{
    return sNivel == 0 && sFijadosN == 0 && !sSobran;
}

void Rec_Reiniciar(void)
{
    sNivel = sHijo = sFijadosN = sSobran = 0;
}

/* ---- Conversión ---- */

/* x' = (x * xn + xo) / xd, y lo mismo con y. En fracciones exactas (17/24 = 0,7083333; 17/28 = 0,6071429; 15/16 =
 * 0,9375; 45/56 = 0,8035714), para que los recortes no crezcan un píxel por el redondeo de la coma flotante. */
typedef struct {
    s32 xn, xo, xd, yn, yo, yd;
    f32 ex, dx, ey, dy;                 /* lo mismo ya dividido, para los vértices */
} Conversion;

#define CONVERSION(xn, xo, xd, yn, yo, yd) \
    { xn, xo, xd, yn, yo, yd, (f32)(xn) / (xd), (f32)(xo) / (xd), (f32)(yn) / (yd), (f32)(yo) / (yd) }

static const Conversion CONVERSIONES[] = {
    [ANC_CENTRO] = CONVERSION(17, 240 * 24 - 256 * 17, 24, 17, 0, 28),
    [ANC_IZQUIERDA] = CONVERSION(17, 0, 24, 17, 0, 28),
    [ANC_DERECHA] = CONVERSION(17, 480 * 24 - 512 * 17, 24, 17, 0, 28),
    [ANC_LLENAR] = CONVERSION(15, 0, 16, 45, 136 * 56 - 224 * 45, 56),
    [ANC_REPETIR] = CONVERSION(15, 0, 16, 17, 0, 28),
    [ANC_LLENAR_ARRIBA] = CONVERSION(15, 0, 16, 45, 0, 56),
    [ANC_REPARTIR] = CONVERSION(15, 0, 16, 17, 0, 28),      /* un punto, o un recorte; los dibujos, en Rec_Vertices */
    [ANC_VENTANA] = CONVERSION(17, 0, 24, 17, 0, 28),
    [ANC_MEDIO] = CONVERSION(17, 240 * 24 - 256 * 17, 24, 17, 0, 28),
    [ANC_PLACA] = CONVERSION(17, 0, 24, 17, 0, 28),
    [ANC_ESTIRADO] = CONVERSION(15, 0, 16, 17, 0, 28),      /* the whole 512 x 448 picture pulled to 480 x 272 */
    [ANC_BANDA] = CONVERSION(15, 0, 16, 17, 0, 28),         /* un recorte: de lado a lado. Los dibujos, en Rec_Vertices */
};

#define ENSANCHE_U ((15.0f / 16.0f) / (17.0f / 24.0f))      /* 480 / 362,667 */

void Rec_Punto(Anclaje a, f32 x, f32 y, f32 *px, f32 *py)
{
    const Conversion *c = &CONVERSIONES[a];

    *px = x * c->ex + c->dx;
    *py = y * c->ey + c->dy;
}

s32 Rec_Simple(Anclaje a)
{
    return a != ANC_REPARTIR && a != ANC_PLACA && a != ANC_BANDA;
}

#define SOBRA (REC_ANCHO - 512.0f * 17.0f / 24.0f)         /* 117,33: lo que se corre a la derecha lo que va a la derecha */

/* De 0, con v en `desde` o antes, a 1, con v en `hasta` o después. */
static f32 parte(f32 v, f32 desde, f32 hasta)
{
    v = (v - desde) / (hasta - desde);
    return v < 0 ? 0 : v > 1 ? 1 : v;
}

static f32 menor_x(const DibVert v[4])
{
    f32 x = v[0].x;
    s32 i;

    for (i = 1; i < 4; i++)
        x = v[i].x < x ? v[i].x : x;
    return x;
}

/* Lo que se corre a la derecha un dibujo de ANC_MEDIO: la mitad de lo que sobra mientras está en su sitio y, por los lados, nada o todo
 * donde el original lo aparca. Sin reposo decide su centro: en las opciones, lo que está quieto queda de 80 a 480. Con él, lo que se ha
 * alejado; hasta 50 no cuenta, porque las piezas de un clip no tienen todas el mismo centro, y las placas se aparcan a 200 o más. */
static s32 sAmplio;

void Rec_Amplio(s32 si)
{
    sAmplio = si;
}

static f32 corre_medio(const DibVert v[4])
{
    f32 c = (v[0].x + v[1].x + v[2].x + v[3].x) * 0.25f;

    if (sAmplio) {
        f32 menor = menor_x(v), mayor = v[0].x, entra;
        s32 i;

        for (i = 1; i < 4; i++)
            mayor = v[i].x > mayor ? v[i].x : mayor;
        /* se corre mientras entra, en lo primero que asoma: lo aparcado fuera sigue fuera */
        entra = (mayor - menor) * 0.5f < 40 ? (mayor - menor) * 0.5f : 40;
        /* y lo que tiene el centro fuera, también: lo poco que entra suele ser la parte vacía de su textura */
        return SOBRA * 0.5f * (fminf(parte(mayor, 0, entra + 0.01f), parte(c, -20, 0))
                               + fmaxf(parte(menor, DIB_ANCHO - entra - 0.01f, DIB_ANCHO), parte(c, DIB_ANCHO, DIB_ANCHO + 20)));
    }
    if (sReposo != 0)
        return SOBRA * 0.5f * (1 - parte(sReposo - c, 50, 200) + parte(c - sReposo, 50, 200));
    return SOBRA * 0.5f * (parte(c, -44, 80) + parte(c, 480, 560));
}

/* Y uno de ANC_PLACA, según su izquierda: nada en su sitio (hasta 160) y todo al entrar por el borde derecho. */
static f32 corre_placa(f32 x0)
{
    return SOBRA * parte(x0, 160, DIB_ANCHO);
}

void Rec_Vertices(Anclaje a, u32 flags, const DibVert ent[4], DibVert sal[4])
{
    s32 ensanchar = a == ANC_REPETIR && (flags & FLASH_QUAD_REPEAT);
    f32 centro = 0.0f, dx = 0.0f;
    s32 i;

    if (a == ANC_REPARTIR) {        /* como a la izquierda, y desplazado lo que le toca a su centro */
        dx = (ent[0].x + ent[1].x + ent[2].x + ent[3].x) * 0.25f * (15.0f / 16.0f - 17.0f / 24.0f);
        a = ANC_IZQUIERDA;
    } else if (a == ANC_PLACA || a == ANC_BANDA) {
        dx = corre_placa(menor_x(ent));
        a = ANC_IZQUIERDA;
    }
    if (ensanchar)
        centro = (ent[0].u + ent[1].u + ent[2].u + ent[3].u) * 0.25f;
    for (i = 0; i < 4; i++) {
        f32 u = ent[i].u;

        Rec_Punto(a, ent[i].x, ent[i].y, &sal[i].x, &sal[i].y);
        sal[i].x += dx;
        sal[i].u = ensanchar ? centro + (u - centro) * ENSANCHE_U : u;
        sal[i].v = ent[i].v;
    }
}

/* La ventana de los mensajes (MsgWin) tiene los adornos a menos de 128 del lado del guía, donde empieza la textura, y de 32 del otro;
 * en medio, cada fila es de un solo color. En las opciones el guía está a la izquierda; en el menú principal, a la derecha, y la textura va
 * al revés. */
#define ADORNO_GUIA 128.0f
#define ADORNO_OTRO 32.0f

/* La parte del dibujo entre x0 y x1 del original. Los lados de arriba y de abajo, horizontales. */
static void entre(const DibVert ent[4], f32 x0, f32 x1, DibVert sal[4])
{
    f32 du = (ent[1].u - ent[0].u) / (ent[1].x - ent[0].x);
    s32 i;

    for (i = 0; i < 4; i++) {
        sal[i] = ent[i];
        sal[i].x = i & 1 ? x1 : x0;
        sal[i].u = ent[0].u + (sal[i].x - ent[0].x) * du;
    }
}

static s32 piezas_ventana(const DibVert ent[4], DibVert sal[REC_PIEZAS][4])
{
    f32 x0 = ent[0].x, x1 = ent[1].x;
    f32 izquierda = x0 < x1 ? ADORNO_GUIA : ADORNO_OTRO, derecha = DIB_ANCHO - (x0 < x1 ? ADORNO_OTRO : ADORNO_GUIA);
    f32 corte0 = x0 < x1 ? izquierda : derecha, corte1 = x0 < x1 ? derecha : izquierda;
    f32 fin0, fin1, y;
    s32 i;

    entre(ent, x0, corte0, sal[0]);
    entre(ent, corte0, corte1, sal[1]);
    entre(ent, corte1, x1, sal[2]);
    Rec_Punto(ANC_IZQUIERDA, izquierda, 0, &fin0, &y);
    Rec_Punto(ANC_DERECHA, derecha, 0, &fin1, &y);
    Rec_Vertices(x0 < x1 ? ANC_IZQUIERDA : ANC_DERECHA, 0, sal[0], sal[0]);
    Rec_Vertices(x0 < x1 ? ANC_DERECHA : ANC_IZQUIERDA, 0, sal[2], sal[2]);
    for (i = 0; i < 4; i++) {
        Rec_Punto(ANC_CENTRO, 0, ent[i].y, &y, &sal[1][i].y);
        sal[1][i].x = sal[1][i].x == izquierda ? fin0 : fin1;
    }
    return 3;
}

/* Las bandas de las opciones: las puntas miden menos de 48, y en medio la trama se repite y puede estirarse. La punta derecha se corre
 * todo lo que sobra en cuanto está en la pantalla; las que esperan aparcadas a la izquierda (hasta 62), nada. */
#define PUNTA 48.0f
#define BANDA_MINIMA 400.0f

static s32 piezas_banda(const DibVert ent[4], DibVert sal[REC_PIEZAS][4])
{
    f32 x0 = ent[0].x, x1 = ent[1].x;
    f32 dx0 = corre_placa(x0), dx1 = SOBRA * parte(x1, 100, 400);
    s32 i;

    entre(ent, x0, x0 + PUNTA, sal[0]);
    entre(ent, x0 + PUNTA, x1 - PUNTA, sal[1]);
    entre(ent, x1 - PUNTA, x1, sal[2]);
    for (i = 0; i < REC_PIEZAS; i++)
        Rec_Vertices(ANC_IZQUIERDA, 0, sal[i], sal[i]);
    for (i = 0; i < 4; i++) {
        sal[0][i].x += dx0;
        sal[1][i].x += i & 1 ? dx1 : dx0;
        sal[2][i].x += dx1;
    }
    return 3;
}

f32 Rec_CorreMedio(const DibVert v[4])
{
    return corre_medio(v) * 24 / 17;
}

s32 Rec_Piezas(Anclaje a, u32 flags, const DibVert ent[4], DibVert sal[REC_PIEZAS][4])
{
    if (a == ANC_BANDA && ent[0].y == ent[1].y && ent[0].x == ent[2].x && ent[1].x == ent[3].x
        && ent[1].x - ent[0].x >= BANDA_MINIMA)
        return piezas_banda(ent, sal);
    if (a == ANC_MEDIO) {
        s32 i, fondo = !sAmplio && ent[2].y - ent[0].y >= DIB_ALTO * 0.9f;

        Rec_Vertices(fondo ? ANC_REPETIR : ANC_IZQUIERDA, 0, ent, sal[0]);
        for (i = 0; i < 4 && !fondo; i++)
            sal[0][i].x += corre_medio(ent);
        return 1;
    }
    if (a == ANC_VENTANA && ent[0].y == ent[1].y && ent[0].x == ent[2].x && ent[1].x == ent[3].x
        && ((ent[0].x <= 1 && ent[1].x >= DIB_ANCHO - 1) || (ent[1].x <= 1 && ent[0].x >= DIB_ANCHO - 1)))
        return piezas_ventana(ent, sal);
    Rec_Vertices(a, flags, ent, sal[0]);
    return 1;
}

/* n / d hacia abajo, también con n negativo */
static s32 abajo(s32 n, s32 d)
{
    return n / d - (n % d < 0);
}

static s32 arriba(s32 n, s32 d)
{
    return -abajo(-n, d);
}

static s32 limitar(s32 v, s32 maximo)
{
    return v < 0 ? 0 : v > maximo ? maximo : v;
}

void Rec_Caja(Anclaje a, s32 x0, s32 y0, s32 x1, s32 y1, s32 *px0, s32 *py0, s32 *px1, s32 *py1)
{
    const Conversion *c = &CONVERSIONES[a];

    if (x0 >= x1 || y0 >= y1) {
        *px0 = *py0 = *px1 = *py1 = 0;
        return;
    }
    /* el recorte normal de los textos es 511 x 447 */
    if (x0 <= 0 && y0 <= 0 && x1 >= DIB_ANCHO - 1 && y1 >= DIB_ALTO - 1) {
        *px0 = *py0 = 0;
        *px1 = REC_ANCHO;
        *py1 = REC_ALTO;
        return;
    }
    /* un recorte que en el original llega al borde de la pantalla no corta nada por ese lado */
    if (sAmplio && (a == ANC_CENTRO || a == ANC_MEDIO)) {
        s32 r0 = x0 <= 0 ? 0 : limitar(abajo(x0 * c->xn + c->xo, c->xd), REC_ANCHO);
        s32 r1 = x1 >= DIB_ANCHO - 1 ? REC_ANCHO : limitar(arriba(x1 * c->xn + c->xo, c->xd), REC_ANCHO);

        *px0 = r0;
        *px1 = r1;
        *py0 = limitar(abajo(y0 * c->yn + c->yo, c->yd), REC_ALTO);
        *py1 = limitar(arriba(y1 * c->yn + c->yo, c->yd), REC_ALTO);
        return;
    }
    *px0 = limitar(abajo(x0 * c->xn + c->xo, c->xd), REC_ANCHO);
    *py0 = limitar(abajo(y0 * c->yn + c->yo, c->yd), REC_ALTO);
    *px1 = limitar(arriba(x1 * c->xn + c->xo, c->xd), REC_ANCHO);
    *py1 = limitar(arriba(y1 * c->yn + c->yo, c->yd), REC_ALTO);
}
