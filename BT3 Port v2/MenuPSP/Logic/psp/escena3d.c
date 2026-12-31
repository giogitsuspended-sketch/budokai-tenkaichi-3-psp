/* El dragón de los deseos (battle/view_b_d.c) y el visor de personajes de la enciclopedia (battle/view_a_d.c), con el GE.
 *
 * En la PS2 son el combate sin combate: sus objetos, su escenario y su cámara. Aquí, un dibujante pequeño con los mismos datos que la pelea
 * del port: modelos BT3M (export_psp_model.py) y fondos BT3F (exportar_escenas3d.py). Unidades y ejes: los del port en el dibujo (juego x 0,1,
 * con y y z cambiadas de signo); los del juego en las cámaras y las animaciones.
 *
 * Escrito por Claude. */
#define PSP_LEGACY_TYPES_DEFINED        /* los tipos son los del juego (port_compat.h) */
#include "common.h"
#include <math.h>
#include <pspctrl.h>
#include <pspgu.h>
#include <pspkernel.h>
#include <stdio.h>
#include <string.h>
#include "battle/view_a.h"
#include "dib.h"
#include "dib_ge.h"
#include "paquete.h"
#include "escena3d.h"
#include "programa.h"
#include "sys/adx.h"
#include "sys/fade.h"
#include "sys/heap.h"
#include "sys/snd.h"

#define PI 3.14159265f
#define ESCALA 0.1f
#define MAX_NODOS 96
#define NODOS_ANIM 71
#define ANCHO 480
#define ALTO 272
/* View_InitLayout: focal de 433 en 512 x 448 con píxeles de 1,1667. La altura que se ve es la de la PS2; lo ancho, lo que da la PSP. */
#define TAN_MEDIO (224.0f / (433.0f * 1.1666667f))

typedef f32 M4[4][4];                   /* por filas, vectores fila: como el juego */

typedef struct {
    u16 ancho, alto;
    u8 bits, bloques;
    u16 colores;
    u32 pixeles, paleta;
} FondoTex;

typedef struct {
    u8 capa, textura;
    u16 nada;
    u32 n, vertices;
    f32 du, dv;
} FondoLote;

typedef struct {
    u32 id;
    s32 padre;
    f32 reposo[3], origen[3];
} Nodo;

typedef struct {
    u16 ancho, alto;
    u32 paleta, pixeles, nada;
} ModeloTex;

typedef struct {
    u32 textura, n, vertices;
    s16 nodo, padre;
} ModeloLote;

typedef struct {
    u8 *b;                              /* BT3M; NULL: no hay */
    u8 *sombra;                         /* BT3S; NULL: sin cel shading */
    const u8 *anim;                     /* movimiento sin comprimir; NULL: la pose de enlace */
    f32 f, largo;
    s32 repite, visible;
    s32 de_cara;                        /* media vuelta: los luchadores se crean mirando a la cámara y a la luz */
    f32 brillo;                         /* 0..127 (BtlObj_SetUnkB30) */
    ScePspFMatrix4 huesos[MAX_NODOS];
} Modelo;

/* La cámara, en unidades del juego: los tres ejes (derecha, abajo, adelante) y el sitio. */
typedef struct {
    M4 m;
} Camara;

s32 Heap_GetFreeSize(void);

static char sBase[200];

void Escena3D_Iniciar(const char *base)
{
    snprintf(sBase, sizeof sBase, "%s", base);
}

/* ---- Archivos ---- */

static u8 *leer(const char *nombre, const char *magia)
{
    char ruta[280];
    u8 *b = NULL;
    char datos[210];
    FILE *f;
    long n;
    Trozo t = { 0, 0 };

    snprintf(datos, sizeof datos, "%sdata", sBase);
    if (!Paquete_Personaje(ruta, sizeof ruta, datos, nombre, &t))
        snprintf(ruta, sizeof ruta, "%sdata/%s", sBase, nombre);
    f = fopen(ruta, "rb");
    if (f == NULL) {
        Registro("escena3d: falta %s", nombre);
        return NULL;
    }
    fseek(f, 0, SEEK_END);
    n = t.tam != 0 ? (long)t.tam : ftell(f);
    fseek(f, t.desde, SEEK_SET);
    if (n > 16 && Heap_GetFreeSize() > (s32)n + 256 * 1024) {
        b = Heap_Alloc(n, 0x40, 0, HEAP_ANY);
        if (b != NULL && (fread(b, 1, n, f) != (size_t)n || (magia != NULL && memcmp(b, magia, 4) != 0))) {
            Heap_Free(b);
            b = NULL;
        }
    }
    fclose(f);
    if (b == NULL)
        Registro("escena3d: no se pudo leer %s (%ld bytes)", nombre, n);
    return b;
}

static void soltar(u8 **b)
{
    if (*b != NULL)
        Heap_Free(*b);
    *b = NULL;
}

static const u8 *parte(const u8 *paquete, s32 i)
{
    const u32 *w = (const u32 *)paquete;

    return paquete != NULL && i < (s32)w[1] && w[2 + i * 2] != 0 ? paquete + w[2 + i * 2] : NULL;
}

/* ---- Movimientos (bobj_a.c, math3d.c) ---- */

static u16 u16_en(const u8 *b, u32 o)
{
    return b[o] | b[o + 1] << 8;
}

static void cuaternion(const u8 *b, f32 q[4])
{
    u64 p;
    s32 mayor, i, k = 0;
    f32 s = 0.0f;

    memcpy(&p, b, 8);
    mayor = (p >> 60) & 3;
    for (i = 0; i < 4; i++) {
        if (i == mayor)
            continue;
        q[i] = ((f32)(u32)((p >> (k * 20)) & 0xFFFFF) * (1.0f / 1048575.0f) - 0.5f) * 1.41421356f;
        s += q[i] * q[i];
        k++;
    }
    q[mayor] = s < 1.0f ? sqrtf(1.0f - s) : 0.0f;
}

static void entre_giros(const f32 a[4], f32 b[4], f32 t, f32 q[4])
{
    f32 c = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3], ka = 1.0f - t, kb = t, s, ang;
    s32 i;

    if (c < 0.0f) {
        c = -c;
        for (i = 0; i < 4; i++)
            b[i] = -b[i];
    }
    if (c < 0.9999f) {
        ang = acosf(c);
        s = sinf(ang);
        ka = sinf(ang * (1.0f - t)) / s;
        kb = sinf(ang * t) / s;
    }
    for (i = 0; i < 4; i++)
        q[i] = a[i] * ka + b[i] * kb;
}

/* BtlObjAnim_SamplePose, una pista. Devuelve si trae también el sitio. */
static s32 muestrear(const u8 *p, f32 f, f32 t[3], f32 q[4])
{
    const s32 giro = p[0] & 1, n = u16_en(p, 2), paso = giro ? 8 : 0x18;
    const u8 *claves = p + 4;
    f32 a[4], b[4], fa = 0.0f, fb = 0.0f, w, x[3], y[3];
    s32 k, i;

    for (k = 0; k < n; k++) {
        u32 v = giro ? u16_en(claves, n * 8 + k * 2) : 0;

        if (!giro)
            memcpy(&v, claves + k * paso + 12, 4);
        fa = fb;
        fb = (f32)v;
        if (f <= fb)
            break;
    }
    if (k == 0 || k == n) {
        const u8 *c = claves + (k == 0 ? 0 : n - 1) * paso;

        cuaternion(giro ? c : c + 16, q);
        if (!giro)
            memcpy(t, c, 12);
        return !giro;
    }
    w = (f - fa) / (fb - fa);
    cuaternion(claves + (k - 1) * paso + (giro ? 0 : 16), a);
    cuaternion(claves + k * paso + (giro ? 0 : 16), b);
    entre_giros(a, b, w, q);
    if (!giro) {
        memcpy(x, claves + (k - 1) * paso, 12);
        memcpy(y, claves + k * paso, 12);
        for (i = 0; i < 3; i++)
            t[i] = x[i] + (y[i] - x[i]) * w;
    }
    return !giro;
}

/* BtlObjPose_CalcMatrices, y T(-origen) x mundo x ejes del port, para el GE (como anim.rs, huesos_modelo) */
static void posar(Modelo *o)
{
    static M4 mundo[MAX_NODOS];
    const s32 n = *(const s32 *)(o->b + 0x14);
    const Nodo *nodos = (const Nodo *)(o->b + *(const u32 *)(o->b + 0x18));
    s32 k, i, j;

    for (k = 0; k < n && k < MAX_NODOS; k++) {
        const Nodo *nd = &nodos[k];
        f32 t[3] = { nd->reposo[0], nd->reposo[1], nd->reposo[2] }, q[4] = { 0, 0, 0, 1 };
        const u32 pista = o->anim != NULL && nd->id < NODOS_ANIM ? u16_en(o->anim, 6 + nd->id * 2) * 4 : 0;
        f32 (*m)[4] = mundo[k];
        ScePspFVector4 *c = &o->huesos[k].x;
        M4 l;

        if (pista != 0)
            muestrear(o->anim + pista, o->f, t, q);
        l[0][0] = 1 - 2 * q[1] * q[1] - 2 * q[2] * q[2];
        l[0][1] = 2 * q[0] * q[1] + 2 * q[3] * q[2];
        l[0][2] = 2 * q[0] * q[2] - 2 * q[3] * q[1];
        l[1][0] = 2 * q[0] * q[1] - 2 * q[3] * q[2];
        l[1][1] = 1 - 2 * q[0] * q[0] - 2 * q[2] * q[2];
        l[1][2] = 2 * q[1] * q[2] + 2 * q[3] * q[0];
        l[2][0] = 2 * q[0] * q[2] + 2 * q[3] * q[1];
        l[2][1] = 2 * q[1] * q[2] - 2 * q[3] * q[0];
        l[2][2] = 1 - 2 * q[0] * q[0] - 2 * q[1] * q[1];
        for (j = 0; j < 3; j++)
            l[3][j] = t[j];
        if (nd->padre >= 0 && nd->padre < k) {
            f32 (*p)[4] = mundo[nd->padre];

            for (i = 0; i < 4; i++)
                for (j = 0; j < 3; j++)
                    m[i][j] = l[i][0] * p[0][j] + l[i][1] * p[1][j] + l[i][2] * p[2][j] + (i == 3 ? p[3][j] : 0.0f);
        } else {
            memcpy(m, l, sizeof l);
        }
        for (i = 0; i < 4; i++) {
            f32 v[3];

            for (j = 0; j < 3; j++)
                v[j] = i < 3 ? m[i][j]
                             : m[3][j] - (nd->origen[0] * m[0][j] + nd->origen[1] * m[1][j] + nd->origen[2] * m[2][j]);
            c[i].x = v[0] * ESCALA;
            c[i].y = -v[1] * ESCALA;
            c[i].z = -v[2] * ESCALA;
            c[i].w = i == 3 ? 1.0f : 0.0f;
        }
    }
}

static void animar(Modelo *o, const u8 *anim, s32 repite)
{
    o->anim = anim;
    o->f = 0.0f;
    o->largo = anim != NULL ? u16_en(anim, 2) : 0.0f;
    o->repite = repite;
}

static void avanzar(Modelo *o, f32 cuanto)
{
    o->f += cuanto;
    if (o->f > o->largo)
        o->f = o->repite && o->largo > 0.0f ? fmodf(o->f, o->largo) : o->largo;
}

/* ---- Cámara ---- */

/* El giro X, Y, Z de DemoCam_Update y de View_SetTransform, y el sitio */
static void poner_camara(Camara *c, const f32 pos[3], const f32 r[3])
{
    const f32 sx = sinf(r[0]), cx = cosf(r[0]), sy = sinf(r[1]), cy = cosf(r[1]), sz = sinf(r[2]), cz = cosf(r[2]);
    const M4 x = { { 1, 0, 0 }, { 0, cx, sx }, { 0, -sx, cx } }, y = { { cy, 0, -sy }, { 0, 1, 0 }, { sy, 0, cy } },
        z = { { cz, sz, 0 }, { -sz, cz, 0 }, { 0, 0, 1 } };
    M4 a;
    s32 i, j;

    for (i = 0; i < 3; i++)
        for (j = 0; j < 3; j++)
            a[i][j] = x[i][0] * y[0][j] + x[i][1] * y[1][j] + x[i][2] * y[2][j];
    for (i = 0; i < 3; i++)
        for (j = 0; j < 3; j++)
            c->m[i][j] = a[i][0] * z[0][j] + a[i][1] * z[1][j] + a[i][2] * z[2][j];
    for (j = 0; j < 3; j++)
        c->m[3][j] = pos[j];
}

static void matrices(const Camara *c)
{
    static const f32 EJE[3] = { 1, -1, -1 };
    const f32 cerca = 0.3f, lejos = 6000.0f, fy = 1.0f / TAN_MEDIO;
    ScePspFMatrix4 p, v, uno;
    f32 e[3], filas[3][3];
    s32 i, j;

    memset(&p, 0, sizeof p);
    p.x.x = fy * ALTO / ANCHO;
    p.y.y = fy;
    p.z.z = (lejos + cerca) / (cerca - lejos);
    p.z.w = -1.0f;
    p.w.z = 2.0f * lejos * cerca / (cerca - lejos);
    for (j = 0; j < 3; j++) {
        filas[0][j] = c->m[0][j] * EJE[j];
        filas[1][j] = -c->m[1][j] * EJE[j];
        filas[2][j] = -c->m[2][j] * EJE[j];
        e[j] = c->m[3][j] * EJE[j] * ESCALA;
    }
    memset(&v, 0, sizeof v);
    for (i = 0; i < 3; i++) {
        (&v.x.x)[i] = filas[i][0];
        (&v.y.x)[i] = filas[i][1];
        (&v.z.x)[i] = filas[i][2];
        (&v.w.x)[i] = -(filas[i][0] * e[0] + filas[i][1] * e[1] + filas[i][2] * e[2]);
    }
    v.w.w = 1.0f;
    memset(&uno, 0, sizeof uno);
    uno.x.x = uno.y.y = uno.z.z = uno.w.w = 1.0f;
    sceGuSetMatrix(GU_PROJECTION, &p);
    sceGuSetMatrix(GU_VIEW, &v);
    sceGuSetMatrix(GU_MODEL, &uno);
}

/* ---- Dibujo ---- */

static void textura(s32 ancho, s32 alto, s32 bits, s32 bloques, s32 colores, const u8 *pixeles, const u8 *paleta)
{
    const s32 fila = ancho * bits / 8 < 16 ? 16 * 8 / bits : ancho;

    sceGuClutMode(GU_PSM_8888, 0, bits == 4 ? 0x0F : 0xFF, 0);
    sceGuClutLoad(colores / 8, paleta);
    sceGuTexMode(bits == 4 ? GU_PSM_T4 : GU_PSM_T8, 0, 0, bloques);
    sceGuTexImage(0, ancho, alto, fila, pixeles);
}

/* StgModel_Draw: el cielo sin profundidad, el escenario, y lo mezclado sin escribirla. `n`: actualizaciones que lleva la escena. */
static void dibujar_fondo(const u8 *b, u32 n)
{
    const u32 nt = *(const u32 *)(b + 8), nl = *(const u32 *)(b + 12);
    const FondoTex *tex = (const FondoTex *)(b + 16);
    const FondoLote *l = (const FondoLote *)(tex + nt);
    s32 puesta = -1;
    u32 i;

    sceGuTexFunc(GU_TFX_MODULATE, GU_TCC_RGBA);
    sceGuTexFilter(GU_LINEAR, GU_LINEAR);
    sceGuTexWrap(GU_REPEAT, GU_REPEAT);
    sceGuTexScale(1.0f, 1.0f);
    sceGuBlendFunc(GU_ADD, GU_SRC_ALPHA, GU_ONE_MINUS_SRC_ALPHA, 0, 0);
    sceGuEnable(GU_ALPHA_TEST);
    sceGuDisable(GU_CULL_FACE);
    sceGuEnable(GU_CLIP_PLANES);
    for (i = 0; i < nl; i++, l++) {
        const FondoTex *t = &tex[l->textura];

        sceGuSetStatus(GU_BLEND, l->capa != 4);
        sceGuDepthMask(l->capa < 4 || l->capa > 4 ? GU_TRUE : GU_FALSE);
        sceGuSetStatus(GU_DEPTH_TEST, l->capa >= 4);
        sceGuSetStatus(GU_FRAGMENT_2X, l->capa >= 4);
        sceGuAlphaFunc(GU_GREATER, l->capa == 4 ? 0x3F : 0, 0xFF);
        sceGuTexOffset(fmodf(l->du * n, 1.0f), fmodf(l->dv * n, 1.0f));
        if (puesta != l->textura) {
            textura(t->ancho, t->alto, t->bits, t->bloques, t->colores, b + t->pixeles, b + t->paleta);
            puesta = l->textura;
        }
        sceGuDrawArray(GU_TRIANGLES, GU_TEXTURE_32BITF | GU_COLOR_8888 | GU_VERTEX_32BITF | GU_TRANSFORM_3D, l->n, NULL, b + l->vertices);
    }
    sceGuTexOffset(0.0f, 0.0f);
    sceGuDisable(GU_FRAGMENT_2X);
}

/* La rampa del cel shading (ObjDraw_SetLight, ALPHA 0x62: lo que hay menos la rampa), con la luz de la cámara. La u de la rampa sale de la
 * normal con el mapa de entorno del GE, como en la pelea (modelo.rs, sombra_inicio y sombra_lote). */
static void sombrear(const Modelo *o, const ScePspFVector3 *luz)
{
    const u8 *s = o->sombra;
    const u32 nl = *(const u32 *)(s + 8), *l = (const u32 *)(s + 0x30);
    const ModeloLote *m = (const ModeloLote *)(o->b + 0x30 + *(const u32 *)(o->b + 8) * 16);
    u32 puesta = ~0u, i;

    if (nl != *(const u32 *)(o->b + 12))
        return;
    sceGuLight(0, GU_DIRECTIONAL, GU_DIFFUSE, luz);
    sceGuLight(1, GU_DIRECTIONAL, GU_DIFFUSE, luz);
    sceGuTexMapMode(GU_ENVIRONMENT_MAP, 0, 1);
    sceGuDisable(GU_ALPHA_TEST);
    sceGuEnable(GU_BLEND);
    sceGuBlendFunc(GU_REVERSE_SUBTRACT, GU_FIX, GU_FIX, 0xFFFFFF, 0xFFFFFF);
    sceGuDepthMask(GU_TRUE);
    sceGuPixelMask(0xFF000000);
    sceGuTexFunc(GU_TFX_REPLACE, GU_TCC_RGB);
    sceGuTexWrap(GU_CLAMP, GU_CLAMP);
    sceGuTexMode(*(const u32 *)(s + 0x1C) == 1 ? GU_PSM_T8 : GU_PSM_T4, 0, 0, GU_FALSE);
    sceGuTexImage(0, u16_en(s, 0x18), u16_en(s, 0x1A), u16_en(s, 0x18), s + *(const u32 *)(s + 0x20));
    sceGuClutMode(GU_PSM_8888, 0, 0xFF, 0);
    for (i = 0; i < nl; i++, l += 3, m++) {
        if (puesta != l[0]) {
            sceGuClutLoad(32, s + *(const u32 *)(s + 0x24) + l[0] * 1024);
            puesta = l[0];
        }
        sceGuBoneMatrix(0, &o->huesos[m->nodo]);
        sceGuBoneMatrix(1, &o->huesos[m->padre]);
        sceGuDrawArray(GU_TRIANGLES, GU_WEIGHTS(2) | GU_WEIGHT_32BITF | GU_NORMAL_32BITF | GU_VERTEX_32BITF | GU_TRANSFORM_3D, l[1], NULL, s + l[2]);
    }
    sceGuTexMapMode(GU_TEXTURE_COORDS, 0, 0);
}

static void lotes(const Modelo *o)
{
    const u32 nt = *(const u32 *)(o->b + 8), nl = *(const u32 *)(o->b + 12);
    const ModeloTex *tex = (const ModeloTex *)(o->b + 0x30);
    const ModeloLote *l = (const ModeloLote *)(tex + nt);
    u32 puesta = ~0u, i;

    for (i = 0; i < nl; i++, l++) {
        const ModeloTex *t = &tex[l->textura];

        if (puesta != l->textura) {
            textura(t->ancho, t->alto, 4, 0, 16, o->b + t->pixeles, o->b + t->paleta);
            puesta = l->textura;
        }
        sceGuBoneMatrix(0, &o->huesos[l->nodo]);
        sceGuBoneMatrix(1, &o->huesos[l->padre]);
        sceGuDrawArray(GU_TRIANGLES, GU_WEIGHTS(2) | GU_WEIGHT_32BITF | GU_TEXTURE_32BITF | GU_VERTEX_32BITF | GU_TRANSFORM_3D, l->n, NULL,
                       o->b + l->vertices);
    }
}

/* La costura (ObjSeam_Transform, BT3M v3): cada vértice con sus dos huesos, así que la piel la hace la CPU; después, su sombra. */
static void costura(const Modelo *o, const ScePspFVector3 *luz)
{
    const u32 *w = (const u32 *)o->b;
    const s32 nv = w[9], nt = w[10], n = nt * 3;
    const u8 *v = o->b + w[11], *s = o->sombra;
    const u16 *tri = (const u16 *)(v + nv * 32);
    const u32 tex = *(const u32 *)(((u32)(tri + n) + 15) & ~15u);
    const ModeloTex *t = (const ModeloTex *)(o->b + 0x30) + tex;
    const f32 *normales = NULL;
    typedef struct { f32 u, v, x, y, z; } Punto;
    Punto *p;
    s32 i, k;

    if (w[1] != 3 || nv <= 0 || n <= 0 || n > 4096)
        return;
    if (s != NULL && *(const s32 *)(s + 0x10) == nv) {  /* tras los vértices del último lote */
        const u32 *l = (const u32 *)(s + 0x30) + (*(const u32 *)(s + 8) - 1) * 3;

        normales = (const f32 *)(s + ((l[2] + l[1] * 32 + 15) & ~15u));
    }
    p = sceGuGetMemory(n * 2 * sizeof *p);
    for (i = 0; i < n; i++) {
        const u8 *a = v + tri[i] * 32;
        const ScePspFMatrix4 *h[2] = { &o->huesos[*(const s16 *)a], &o->huesos[*(const s16 *)(a + 2)] };
        const f32 *q = (const f32 *)(a + 4), peso[2] = { q[0], 1.0f - q[0] };
        const f32 *nn = normales != NULL ? normales + tri[i] * 3 : NULL;
        f32 r[3] = { 0, 0, 0 }, m[3] = { 0, 0, 0 }, largo;

        for (k = 0; k < 2; k++) {
            const ScePspFMatrix4 *b = h[k];

            r[0] += peso[k] * (b->x.x * q[3] + b->y.x * q[4] + b->z.x * q[5] + b->w.x);
            r[1] += peso[k] * (b->x.y * q[3] + b->y.y * q[4] + b->z.y * q[5] + b->w.y);
            r[2] += peso[k] * (b->x.z * q[3] + b->y.z * q[4] + b->z.z * q[5] + b->w.z);
            if (nn != NULL) {
                m[0] += peso[k] * (b->x.x * nn[0] + b->y.x * nn[1] + b->z.x * nn[2]);
                m[1] += peso[k] * (b->x.y * nn[0] + b->y.y * nn[1] + b->z.y * nn[2]);
                m[2] += peso[k] * (b->x.z * nn[0] + b->y.z * nn[1] + b->z.z * nn[2]);
            }
        }
        p[i] = (Punto){ q[1], q[2], r[0], r[1], r[2] };
        largo = sqrtf(m[0] * m[0] + m[1] * m[1] + m[2] * m[2]);
        if (o->de_cara) {
            m[0] = -m[0];
            m[2] = -m[2];
        }
        p[n + i] = p[i];
        p[n + i].u = largo > 0.0f ? 0.5f + 0.5f * (m[0] * luz->x + m[1] * luz->y + m[2] * luz->z) / largo : 0.0f;
        p[n + i].v = 0.0f;
    }
    sceGuDisable(GU_BLEND);
    sceGuDepthMask(GU_FALSE);
    sceGuPixelMask(0);
    sceGuTexFunc(GU_TFX_REPLACE, GU_TCC_RGBA);
    sceGuTexWrap(GU_REPEAT, GU_REPEAT);
    sceGuEnable(GU_ALPHA_TEST);
    sceGuEnable(GU_STENCIL_TEST);
    textura(t->ancho, t->alto, 4, 0, 16, o->b + t->pixeles, o->b + t->paleta);
    sceGuDrawArray(GU_TRIANGLES, GU_TEXTURE_32BITF | GU_VERTEX_32BITF | GU_TRANSFORM_3D, n, NULL, p);
    sceGuDisable(GU_STENCIL_TEST);
    sceGuPixelMask(0xFF000000);
    if (normales == NULL)
        return;
    sceGuEnable(GU_BLEND);
    sceGuDisable(GU_ALPHA_TEST);
    sceGuBlendFunc(GU_REVERSE_SUBTRACT, GU_FIX, GU_FIX, 0xFFFFFF, 0xFFFFFF);
    sceGuDepthMask(GU_TRUE);
    sceGuTexFunc(GU_TFX_REPLACE, GU_TCC_RGB);
    sceGuTexWrap(GU_CLAMP, GU_CLAMP);
    sceGuClutLoad(32, s + *(const u32 *)(s + 0x24) + *(const u32 *)(s + 0x14) * 1024);
    sceGuClutMode(GU_PSM_8888, 0, 0xFF, 0);
    sceGuTexMode(GU_PSM_T8, 0, 0, GU_FALSE);
    sceGuTexImage(0, u16_en(s, 0x18), u16_en(s, 0x1A), u16_en(s, 0x18), s + *(const u32 *)(s + 0x20));
    sceGuDrawArray(GU_TRIANGLES, GU_TEXTURE_32BITF | GU_VERTEX_32BITF | GU_TRANSFORM_3D, n, NULL, p + n);
}

#define ALFA_MODELO 0x40                /* lo que deja en el alfa, para el contorno y el resplandor: 0x40 el primero, 0x80 el segundo */

static void dibujar_modelo(Modelo *o, const Camara *c, s32 marca)
{
    /* BtlObj: con la marca 0x1000000 del modelo, el eje de la cámara (lo de frente, oscuro; el borde, claro); los demás, la luz fija de
     * BtlObjLight_Init. Aquí ya negada (Mtx_MakeNormalLight). */
    const s32 de_camara = o->sombra != NULL && (*(const u32 *)(o->sombra + 0x28) & 0x1000000);
    const ScePspFVector3 luz = { de_camara ? -c->m[2][0] : -0.3398f, de_camara ? c->m[2][1] : -0.006f, de_camara ? c->m[2][2] : 0.9404f };
    ScePspFMatrix4 sitio;

    if (o->b == NULL || !o->visible)
        return;
    posar(o);
    memset(&sitio, 0, sizeof sitio);
    sitio.x.x = sitio.z.z = o->de_cara ? -1.0f : 1.0f;
    sitio.y.y = sitio.w.w = 1.0f;
    sceGuSetMatrix(GU_MODEL, &sitio);
    sceGuEnable(GU_DEPTH_TEST);
    sceGuDepthMask(GU_FALSE);
    sceGuDisable(GU_BLEND);
    sceGuDisable(GU_CULL_FACE);
    sceGuEnable(GU_ALPHA_TEST);
    sceGuAlphaFunc(GU_GREATER, 0x20, 0xFF);
    sceGuTexFunc(GU_TFX_REPLACE, GU_TCC_RGBA);
    sceGuTexFilter(GU_LINEAR, GU_LINEAR);
    sceGuTexWrap(GU_REPEAT, GU_REPEAT);
    sceGuTexScale(1.0f, 1.0f);
    sceGuPixelMask(0);
    sceGuEnable(GU_STENCIL_TEST);
    sceGuStencilFunc(GU_ALWAYS, marca, 0xFF);
    sceGuStencilOp(GU_KEEP, GU_KEEP, GU_REPLACE);
    lotes(o);
    sceGuDisable(GU_STENCIL_TEST);
    sceGuPixelMask(0xFF000000);
    if (o->sombra != NULL)
        sombrear(o, &luz);
    costura(o, &luz);
}

typedef struct {
    f32 u, v;
    u32 color;
    f32 x, y, z;
} Punto2D;

static void imagen_entera(const void *pixeles, u32 alfa)
{
    sceGuDisable(GU_DEPTH_TEST);
    sceGuDisable(GU_ALPHA_TEST);
    sceGuDisable(GU_CLIP_PLANES);
    sceGuEnable(GU_BLEND);
    sceGuBlendFunc(GU_ADD, GU_SRC_ALPHA, GU_ONE_MINUS_SRC_ALPHA, 0, 0);
    sceGuTexFunc(GU_TFX_MODULATE, GU_TCC_RGB);
    sceGuTexMode(GU_PSM_8888, 0, 0, GU_FALSE);
    sceGuTexImage(0, 512, 512, 512, pixeles);
    sceGuTexWrap(GU_CLAMP, GU_CLAMP);
    sceGuColor(alfa << 24 | 0xFFFFFF);
}

/* ObjOutline_Draw: 0x64 menos donde el vecino de al lado no es del modelo (graficos/celshading_ge.rs) */
static void contornear(s32 marca)
{
    static const s8 LADOS[4][2] = { { 1, 0 }, { -1, 0 }, { 0, 1 }, { 0, -1 } };
    s32 i, k;

    imagen_entera(Dib_3DAhora(), 0xFF);
    sceGuTexFunc(GU_TFX_ADD, GU_TCC_RGBA);
    sceGuTexFilter(GU_NEAREST, GU_NEAREST);
    sceGuBlendFunc(GU_REVERSE_SUBTRACT, GU_FIX, GU_FIX, 0x646464, 0xFFFFFF);
    sceGuEnable(GU_ALPHA_TEST);
    sceGuAlphaFunc(GU_LESS, ALFA_MODELO, 0xFF);
    sceGuEnable(GU_STENCIL_TEST);
    sceGuStencilFunc(GU_EQUAL, marca, 0xFF);
    sceGuStencilOp(GU_KEEP, GU_KEEP, GU_INCR);
    sceGuPixelMask(0);
    for (k = 0; k < 4; k++) {
        const f32 dx = LADOS[k][0], dy = LADOS[k][1];
        Punto2D *p = sceGuGetMemory(16 * sizeof *p);

        for (i = 0; i < 8; i++) {
            const f32 a = i == 0 ? 1.0f : i * 64.0f, b = i == 7 ? ANCHO - 1.0f : i * 64.0f + 64.0f;

            p[i * 2] = (Punto2D){ a + dx, 1 + dy, 0xFFFFFFFF, a, 1, 0 };
            p[i * 2 + 1] = (Punto2D){ b + dx, ALTO - 1 + dy, 0xFFFFFFFF, b, ALTO - 1, 0 };
        }
        sceGuDrawArray(GU_SPRITES, GU_TEXTURE_32BITF | GU_COLOR_8888 | GU_VERTEX_32BITF | GU_TRANSFORM_2D, 16, NULL, p);
    }
    sceGuDisable(GU_STENCIL_TEST);
    sceGuPixelMask(0xFF000000);
    sceGuTexFilter(GU_LINEAR, GU_LINEAR);
}

/* El desenfoque hacia fuera de StgBlur: el cuadro anterior, un poco más grande, sobre todo por los bordes. fuerza: 0..1 */
static void desenfocar(f32 fuerza)
{
    enum { NX = 8, NY = 6 };
    const f32 cx = ANCHO / 2.0f, cy = ALTO / 2.0f, k = 0.94f;
    s32 i, j, e;

    imagen_entera(Dib_3DAnterior(), 0xFF);
    for (j = 0; j < NY; j++) {
        Punto2D *p = sceGuGetMemory((NX + 1) * 2 * sizeof *p);

        for (i = 0; i <= NX; i++)
            for (e = 0; e < 2; e++) {
                const f32 x = (f32)ANCHO * i / NX, y = (f32)ALTO * (j + e) / NY, dx = (x - cx) / cx, dy = (y - cy) / cy;
                f32 a = sqrtf(dx * dx + dy * dy) * fuerza;

                a = a > 0.85f ? 0.85f : a;
                p[i * 2 + e] = (Punto2D){ cx + (x - cx) * k, cy + (y - cy) * k, (u32)(a * 255.0f) << 24 | 0xFFFFFF, x, y, 0 };
            }
        sceGuDrawArray(GU_TRIANGLE_STRIP, GU_TEXTURE_32BITF | GU_COLOR_8888 | GU_VERTEX_32BITF | GU_TRANSFORM_2D, (NX + 1) * 2, NULL, p);
    }
}

/* ---- El dragón (ShenScene) ---- */

enum { DRAGON, BOLAS, ACTORES };
enum { ESPERA, LISTA, ACABADA, SE_VA };  /* SHENSCENE_STATE_* */

typedef struct {
    f32 v, a, b, t, dura;
} Rampa;

static struct {
    s32 hay, dragon, estado;
    s32 paso, sonido;                   /* ShenSeq.step y seStep */
    u32 n;
    u8 *fondo, *mov[ACTORES];
    Modelo actor[ACTORES];
    Rampa rampa[ACTORES];
    const u8 *cam;                      /* la animación de cámara de ahora */
    s32 cam_i, fija;
    f32 cam_t, temblor;
    f32 fija_pos[3], fija_giro[3];
    f32 desenfoque;
    u32 *foto;                          /* ScrXfade: el cuadro que se va */
    f32 foto_a, foto_paso;
    u32 azar;
} sD;

static s32 rampa(Rampa *r)               /* Ramp_Step, a 30 Hz. 1 al llegar */
{
    r->t += 1.0f / 30.0f;
    if (r->t >= r->dura) {
        r->v = r->b;
        return 1;
    }
    r->v = r->a + (r->b - r->a) * r->t / r->dura;
    return 0;
}

static void empieza_rampa(Rampa *r, f32 dura, f32 a, f32 b)
{
    *r = (Rampa){ a, a, b, 0.0f, dura };
}

static void va_y_viene(Rampa *r, f32 dura, f32 alto)
{
    if (rampa(r))
        empieza_rampa(r, dura, r->v == 0.0f ? 0.0f : alto, r->v == 0.0f ? alto : 0.0f);
}

/* ScrXfade_RequestCapture y Start: el último cuadro se queda encima y se va */
static void fundir(f32 segundos)
{
    if (sD.foto == NULL && Heap_GetFreeSize() > 512 * ALTO * 4 + 256 * 1024)
        sD.foto = Heap_Alloc(512 * ALTO * 4, 0x40, 0, HEAP_ANY);
    if (sD.foto == NULL)
        return;
    memcpy(sD.foto, Dib_Esperar(), 512 * ALTO * 4);
    sD.foto_a = 1.0f;
    sD.foto_paso = 1.0f / (30.0f * segundos);
}

static void siguiente_camara(void)       /* ShenScene_NextCam */
{
    sD.cam = parte(sD.mov[DRAGON], 2 + sD.cam_i++);
    sD.cam_t = 0.0f;
}

static f32 largo_camara(void)
{
    f32 l = 0.0f;

    if (sD.cam != NULL)
        memcpy(&l, sD.cam + 0x14, 4);
    return l;
}

/* DemoCam_EvalAnim */
static void evaluar_camara(const u8 *a, f32 t, f32 v[8])
{
    const u32 *w = (const u32 *)a;
    const u32 *canal = (const u32 *)(a + w[2]);
    s32 i, j;

    memcpy(v, a + w[6], 32);
    for (i = 0; i < (s32)w[3]; i++, canal += 4) {
        const u8 *antes = NULL, *despues = NULL, *k = a + canal[1];

        for (j = 0; j < (s32)canal[2]; j++, k += 0x20) {
            const f32 kt = ((const f32 *)k)[1];

            if (kt <= t)
                antes = k;
            if (kt == t)
                break;
            if (t < kt) {
                despues = k;
                break;
            }
        }
        if (antes == NULL)
            antes = despues;
        if (antes == NULL || canal[0] >= 8)
            continue;
        v[canal[0]] = ((const f32 *)antes)[2];
        if (despues != NULL && despues != antes && !(*(const u32 *)antes & 0x10)) {
            const f32 ta = ((const f32 *)antes)[1], tb = ((const f32 *)despues)[1];

            v[canal[0]] += (((const f32 *)despues)[2] - v[canal[0]]) * (t - ta) / (tb - ta);
        }
    }
}

static f32 al_azar(void)                 /* ((rand() & 0xFF) - 0x7F) */
{
    sD.azar = sD.azar * 1664525u + 1013904223u;
    return (f32)(s32)(sD.azar >> 24) - 127.0f;
}

static void camara_del_dragon(Camara *c)
{
    f32 v[8] = { 0 }, amplitud = 0.0f;
    s32 i;

    if (sD.fija) {
        memcpy(v, sD.fija_pos, 12);
        memcpy(v + 3, sD.fija_giro, 12);
    } else if (sD.cam != NULL) {
        evaluar_camara(sD.cam, sD.cam_t, v);
    }
    if (sD.temblor > 0.0f) {            /* CamShake_Calc */
        amplitud = sD.temblor * 0.05f;   /* DemoCam_AddShake: fuerza 1 */
        amplitud = amplitud > 0.1f ? 0.1f : amplitud;
        v[3] += al_azar() * 0.0078125f * amplitud;
        v[4] += al_azar() * 0.0078125f * amplitud;
        for (i = 0; i < 3; i++)
            v[i] += al_azar() * 0.5f * amplitud;
        sD.temblor -= 1.0f / 30.0f;
    }
    poner_camara(c, v, v + 3);
}

/* La onda del dragón al aparecer: ScrWarp_Spawn, ScrWarp_Step y ScrWarp_Draw (src/battle/stg_b.c), un paso por cuadro de 30 Hz. Un anillo
 * que vuelve a pintar el cuadro, copiado en pequeño, con la fila del medio corrida. En píxeles del juego (512 x 448, a 4:3), como en la pelea
 * (graficos/onda_ge.rs); la página es de 256 x 128 y no de 256 x 224. */
#define ONDA_LADOS 20
static struct {
    s32 colocada;
    f32 vida, radio, ancho, rapidez, frena, ensancha, alfa;     /* vida: 0, no hay */
    f32 sitio[3], x, y, medio[ONDA_LADOS];
} sOnda;

static void nace_onda(const f32 sitio[3], f32 segundos, f32 radio, f32 ancho, f32 rapidez, f32 azar)
{
    s32 i;

    memset(&sOnda, 0, sizeof sOnda);
    memcpy(sOnda.sitio, sitio, sizeof sOnda.sitio);
    sOnda.vida = segundos * 30.0f;
    sOnda.radio = radio;
    sOnda.ancho = ancho;
    sOnda.rapidez = rapidez;
    sOnda.frena = -(rapidez * 0.3f / sOnda.vida);
    sOnda.ensancha = ancho * 3.2f / sOnda.vida;
    sOnda.alfa = 128.0f / 255.0f;
    for (i = 0; i < ONDA_LADOS; i++)
        sOnda.medio[i] = 0.5f - azar * 0.5f + (al_azar() + 127.0f) / 255.0f * azar;
}

static void ondular(const Camara *c)
{
    enum { N = (ONDA_LADOS + 1) * 2 };
    const f32 kx = ALTO * 4.0f / 3.0f / 512.0f, ky = ALTO / 448.0f;
    const f32 ku = (f32)DIB_PAGINA_ANCHO / ANCHO, kv = (f32)DIB_PAGINA_ALTO / ALTO;
    f32 r[3], t[3];                     /* de dónde se lee y dónde se pinta */
    Punto2D *p;
    s32 i, j, k;

    if (sOnda.vida <= 0.0f)
        return;
    if (!sOnda.colocada) {              /* solo la primera vez: después se queda donde nació */
        f32 v[3] = { 0, 0, 0 };

        for (i = 0; i < 3; i++)
            for (j = 0; j < 3; j++)
                v[i] += c->m[i][j] * (sOnda.sitio[j] - c->m[3][j]);
        sOnda.x = v[2] > 0.0f ? ANCHO / 2.0f + v[0] / v[2] * (ALTO / 2.0f / TAN_MEDIO) : -1.0f;
        sOnda.y = v[2] > 0.0f ? ALTO / 2.0f + v[1] / v[2] * (ALTO / 2.0f / TAN_MEDIO) : -1.0f;
        sOnda.colocada = 1;
        if (sOnda.x <= 0.0f || sOnda.x >= ANCHO || sOnda.y <= 0.0f || sOnda.y >= ALTO)
            sOnda.vida = 0.0f;
    }
    sOnda.vida -= 1.0f;
    if (sOnda.vida <= 0.0f || sOnda.radio > 600.0f) {
        sOnda.vida = 0.0f;
        return;
    }
    sOnda.radio += sOnda.rapidez;
    r[0] = sOnda.radio;
    r[1] = sOnda.radio + sOnda.ancho * 0.5f;
    r[2] = sOnda.radio + sOnda.ancho;
    /* la copia del cuadro */
    imagen_entera(Dib_3DAhora(), 0xFF);
    sceGuDisable(GU_BLEND);
    sceGuPixelMask(0);
    sceGuTexFilter(GU_LINEAR, GU_LINEAR);
    Dib_3DEnPagina(16);
    p = sceGuGetMemory(16 * sizeof *p);
    for (i = 0; i < 16; i++) {
        const f32 x = (i / 2 + i % 2) * 60.0f, y = i % 2 ? ALTO : 0;

        p[i] = (Punto2D){ x, y, 0xFFFFFFFF, x * ku, y * kv, 0 };
    }
    sceGuDrawArray(GU_SPRITES, GU_TEXTURE_32BITF | GU_COLOR_8888 | GU_VERTEX_32BITF | GU_TRANSFORM_2D, 16, NULL, p);
    /* y el anillo, sin tocar el alfa del cuadro */
    Dib_3DEnPagina(0);
    sceGuPixelMask(0xFF000000);
    sceGuTexMode(GU_PSM_5650, 0, 0, GU_FALSE);
    sceGuTexImage(0, DIB_PAGINA_ANCHO, DIB_PAGINA_ALTO, DIB_PAGINA_ANCHO, Dib_3DPagina());
    sceGuTexFlush();
    sceGuTexFunc(GU_TFX_MODULATE, GU_TCC_RGBA);
    sceGuEnable(GU_BLEND);
    for (j = 0; j < 2; j++) {
        p = sceGuGetMemory(N * sizeof *p);
        for (k = 0; k <= ONDA_LADOS; k++) {
            const s32 m = k % ONDA_LADOS;
            const f32 a = -PI + m * PI / 10.0f, sx = sinf(a), cy = cosf(a);

            t[0] = r[0];
            t[1] = sOnda.radio + sOnda.ancho * sOnda.medio[m];
            t[2] = r[2];
            for (i = 0; i < 2; i++) {
                const s32 q = j + i, alfa = (s32)(sOnda.alfa * 255.0f) / (q == 1 ? 1 : 8) * 2;  /* GS: 0x80 = 1 */
                f32 u = (sOnda.x + sx * r[q] * kx) * ku, v = (sOnda.y + cy * r[q] * ky) * kv;

                u = u < 0.0f ? 0.0f : u > DIB_PAGINA_ANCHO ? DIB_PAGINA_ANCHO : u;
                v = v < 0.0f ? 0.0f : v > DIB_PAGINA_ALTO ? DIB_PAGINA_ALTO : v;
                p[k * 2 + i] = (Punto2D){ u, v, (u32)(alfa > 255 ? 255 : alfa) << 24 | 0xFFFFFF, sOnda.x + sx * t[q] * kx, sOnda.y + cy * t[q] * ky, 0 };
            }
        }
        sceGuDrawArray(GU_TRIANGLE_STRIP, GU_TEXTURE_32BITF | GU_COLOR_8888 | GU_VERTEX_32BITF | GU_TRANSFORM_2D, N, NULL, p);
    }
    sOnda.rapidez += sOnda.frena;
    sOnda.ancho += sOnda.ensancha;
    if (sOnda.vida <= 6.0f) {
        sOnda.alfa -= 128.0f / 255.0f / 6.0f;
        if (sOnda.alfa < 0.0f)
            sOnda.alfa = 0.0f;
    }
}

/* ObjGlow_Draw y GfxPost_DrawGlow (src/sys/gfxm_a.c): cada modelo por su brillo (0x80, entero), reducido hasta 64 puntos de ancho, desenfocado
 * diez veces con medio punto de corrimiento y sumado al cuadro. Aquí 64 x 32 y no 64 x 64, y de una vez a 128 x 64 en vez de a 256 x 256. */
static void trozo(f32 u0, f32 v0, f32 u1, f32 v1, f32 x0, f32 y0, f32 x1, f32 y1, u32 color)
{
    Punto2D *p = sceGuGetMemory(2 * sizeof *p);

    p[0] = (Punto2D){ u0, v0, color, x0, y0, 0 };
    p[1] = (Punto2D){ u1, v1, color, x1, y1, 0 };
    sceGuDrawArray(GU_SPRITES, GU_TEXTURE_32BITF | GU_COLOR_8888 | GU_VERTEX_32BITF | GU_TRANSFORM_2D, 2, NULL, p);
}

static void resplandor(void)
{
    enum { PASO_P = DIB_PAGINA_ANCHO / 2, W = 64, H = 32 };
    const u32 *pagina = Dib_3DPagina();
    const u32 *dos[2] = { pagina + 64 * PASO_P, pagina + 64 * PASO_P + W };
    s32 i, hay = 0;

    for (i = 0; i < ACTORES; i++)
        hay |= sD.actor[i].b != NULL && sD.actor[i].visible && sD.actor[i].brillo >= 1.0f;
    if (!hay)
        return;
    imagen_entera(Dib_3DAhora(), 0xFF);
    sceGuDisable(GU_BLEND);
    sceGuPixelMask(0);
    Dib_3DEnPagina(32);
    sceGuDisable(GU_TEXTURE_2D);
    trozo(0, 0, 0, 0, 0, 0, PASO_P, DIB_PAGINA_ALTO, 0xFF000000);
    sceGuEnable(GU_TEXTURE_2D);
    /* de cada modelo, lo suyo: se sabe por el alfa del cuadro */
    sceGuTexFunc(GU_TFX_MODULATE, GU_TCC_RGBA);
    sceGuTexFilter(GU_NEAREST, GU_NEAREST);
    sceGuEnable(GU_ALPHA_TEST);
    for (i = 0; i < ACTORES; i++) {
        const u32 k = (u32)(sD.actor[i].brillo * 2.0f);

        if (sD.actor[i].b == NULL || !sD.actor[i].visible)
            continue;
        sceGuAlphaFunc(GU_GEQUAL, i == DRAGON ? ALFA_MODELO : ALFA_MODELO * 2, 0xFF);
        trozo(0, 0, ANCHO, ALTO, 0, 0, PASO_P, 64, 0xFF000000 | (k > 255 ? 255 : k) * 0x010101);
    }
    sceGuDisable(GU_ALPHA_TEST);
    sceGuTexFunc(GU_TFX_REPLACE, GU_TCC_RGB);
    sceGuTexFilter(GU_LINEAR, GU_LINEAR);
    sceGuTexImage(0, PASO_P, 64, PASO_P, pagina);
    sceGuTexFlush();
    trozo(0, 0, PASO_P, 64, 0, 64, W, 64 + H, 0xFFFFFFFF);
    for (i = 0; i < 10; i++) {
        const f32 d = i & 1 ? -0.5f : 0.5f;
        const s32 a = i & 1 ? 0 : W;    /* a dónde va */

        sceGuTexImage(0, W, H, PASO_P, dos[i & 1]);
        sceGuTexFlush();
        trozo(d, d, W + d, H + d, a, 64, a + W, 64 + H, 0xFFFFFFFF);
    }
    Dib_3DEnPagina(0);
    sceGuPixelMask(0xFF000000);
    sceGuTexImage(0, W, H, PASO_P, dos[0]);
    sceGuTexFlush();
    sceGuEnable(GU_BLEND);
    sceGuBlendFunc(GU_ADD, GU_FIX, GU_FIX, 0xFFFFFF, 0xFFFFFF);
    trozo(0, 0, W, H, 0, 0, ANCHO, ALTO, 0xFFFFFFFF);
    sceGuBlendFunc(GU_ADD, GU_SRC_ALPHA, GU_ONE_MINUS_SRC_ALPHA, 0, 0);
}

static void suena(s32 id, s32 volumen)
{
    Snd_PlaySeEx(2, id, volumen, 0, 0);
    Snd_PlaySeEx(2, id, volumen, 0, 0);
}

/* ShenScene_StepSeq. 1 cuando acaba. */
static s32 secuencia(void)
{
    Modelo *dragon = &sD.actor[DRAGON], *bolas = &sD.actor[BOLAS];

    sD.desenfoque = 0.0f;
    switch (sD.paso) {
    case 0:
        siguiente_camara();
        animar(dragon, parte(sD.mov[DRAGON], 0), 1);
        dragon->brillo = 0x40;
        animar(bolas, parte(sD.mov[BOLAS], 0), 1);
        empieza_rampa(&sD.rampa[BOLAS], 0.5f, 0.0f, 127.0f);
        bolas->brillo = 0.0f;
        sD.paso++;
        break;
    case 1:
        va_y_viene(&sD.rampa[BOLAS], 0.5f, 127.0f);
        bolas->brillo = sD.rampa[BOLAS].v;
        if (sD.cam_t >= 354.0f)
            sD.desenfoque = 0.75f;
        if (sD.cam_t < largo_camara())
            break;
        sD.paso++;
        /* fall through */
    case 2: {
        static const f32 P[3][3] = { { 0.86f, -90.9870f, -19.1110f }, { -0.891f, -169.7360f, -33.2710f }, { -0.399f, -2.547f, -10.358f } };
        static const f32 R[3][3] = { { 10.72f, 0.0f, 0.0f }, { 16.778f, -0.823f, 0.0f }, { 5.142f, 3.569f, 0.0f } };
        s32 i;

        animar(dragon, parte(sD.mov[DRAGON], 1), 1);
        empieza_rampa(&sD.rampa[DRAGON], 2.0f, 64.0f, 0.0f);
        bolas->visible = 0;
        for (i = 0; i < 3; i++) {
            sD.fija_pos[i] = P[sD.dragon][i];
            sD.fija_giro[i] = R[sD.dragon][i] * PI / 180.0f;
        }
        sD.fija = 1;
        sD.temblor = 1.0f;
        nace_onda((const f32[3]){ 0.0f, P[sD.dragon][1], 0.0f }, 3.8f, 10.0f, 50.0f, 10.0f, 0.5f);
        fundir(0.5f);
        sD.estado = LISTA;
        sD.paso++;
    }
        /* fall through */
    case 3:
        va_y_viene(&sD.rampa[DRAGON], 2.0f, 64.0f);
        dragon->brillo = sD.rampa[DRAGON].v;
        sD.desenfoque = sD.temblor > 0.0f ? sD.temblor * 0.75f : 0.0f;
        if (sD.estado != SE_VA)
            break;
        sD.estado = ESPERA;
        fundir(1.0f);
        sD.paso++;
        break;
    case 4:
        sD.fija = 0;
        siguiente_camara();
        dragon->visible = 0;
        bolas->visible = 1;
        animar(bolas, parte(sD.mov[BOLAS], 1), 0);
        bolas->brillo = 0x7F;
        sD.paso++;
        /* fall through */
    case 5:
        if (sD.cam_t >= largo_camara()) {
            Fade_Start(0, 0, 1.0f);
            sD.paso++;
        }
        break;
    case 6:
        if (Fade_IsDone(0))
            return 1;
        break;
    }
    switch (sD.sonido) {
    case 0:
        if (sD.paso >= 2)
            break;
        if (sD.cam_t < 354.0f) {
            if (sD.n % 27 == 0)
                suena(0x3D, (s32)((1.0f - sD.cam_t / 420.0f) * 127.0f));
        } else {
            suena(0x3E, 0x7F);
            sD.sonido++;
        }
        break;
    case 1:
        if (sD.paso == 4) {
            suena(0x3F, 0x7F);
            sD.sonido++;
        }
        break;
    case 2:
        if (sD.cam_t >= 322.0f) {
            suena(0x40, 0x7F);
            sD.sonido++;
        }
        break;
    }
    return 0;
}

void ShenScene_Init(s32 dragon)
{
    char nombre[64];
    s32 i;

    memset(&sD, 0, sizeof sD);
    sOnda.vida = 0.0f;
    sD.dragon = dragon;
    sD.azar = 0x2545F491;
    Dib_Esperar();
    for (i = 0; i < ACTORES; i++) {
        const char *quien = i == DRAGON ? "dragon" : "bolas";
        const s32 cual = i == DRAGON ? dragon : dragon / 2;

        snprintf(nombre, sizeof nombre, "menu/escenas3d/%s%d.bin", quien, (int)cual);
        sD.actor[i].b = leer(nombre, "BT3M");
        snprintf(nombre, sizeof nombre, "menu/escenas3d/%s%d_sombra.bin", quien, (int)cual);
        sD.actor[i].sombra = leer(nombre, "BT3S");
        snprintf(nombre, sizeof nombre, "menu/escenas3d/%s%d_mov.bin", quien, (int)cual);
        sD.mov[i] = leer(nombre, "BT3P");
        sD.actor[i].visible = 1;
    }
    snprintf(nombre, sizeof nombre, "menu/escenas3d/fondo%d.bin", (int)dragon);
    sD.fondo = leer(nombre, "BT3F");
    sD.hay = sD.actor[DRAGON].b != NULL && sD.actor[BOLAS].b != NULL && sD.mov[DRAGON] != NULL && sD.mov[BOLAS] != NULL && sD.fondo != NULL;
    Registro("ShenScene_Init %d: %s", (int)dragon, sD.hay ? "completa" : "sin el dragon");
    if (sD.hay)
        Dib_3DReservar(1);
    else
        sD.estado = LISTA;
    Fade_Start(0, 1, 1.0f);
}

void ShenScene_Term(void)
{
    s32 i;

    Dib_Esperar();
    if (sD.hay)
        Dib_3DReservar(0);
    for (i = 0; i < ACTORES; i++) {
        soltar(&sD.actor[i].b);
        soltar(&sD.actor[i].sombra);
        soltar(&sD.mov[i]);
    }
    soltar(&sD.fondo);
    soltar((u8 **)&sD.foto);
    sD.hay = 0;
    Adx_StopAll();
    Fade_ResetAll();
}

s32 ShenScene_GetState(void)
{
    return sD.estado;
}

void ShenScene_SetState(s32 estado)
{
    if (estado == SE_VA && sD.estado != LISTA)
        return;
    sD.estado = estado == SE_VA && !sD.hay ? ACABADA : estado;
}

/* A 30 Hz: la pantalla de los deseos cierra cada cuadro con Gfx_EndFrame(2) */
s32 ShenScene_Update(void)
{
    Camara c;

    if (!sD.hay)
        return 0;
    if (secuencia())
        sD.estado = ACABADA;
    if (!sD.fija) {
        sD.cam_t += 2.0f;
        if (sD.cam_t > largo_camara())
            sD.cam_t = largo_camara();
    }
    camara_del_dragon(&c);
    avanzar(&sD.actor[DRAGON], 2.0f);
    avanzar(&sD.actor[BOLAS], 2.0f);
    sD.n++;
    if (!Dib_3DEmpezar())
        return 0;
    matrices(&c);
    dibujar_fondo(sD.fondo, sD.n);
    dibujar_modelo(&sD.actor[DRAGON], &c, ALFA_MODELO);
    dibujar_modelo(&sD.actor[BOLAS], &c, ALFA_MODELO * 2);
    if (sD.actor[DRAGON].visible)
        contornear(ALFA_MODELO);
    if (sD.actor[BOLAS].visible)
        contornear(ALFA_MODELO * 2);
    resplandor();
    if (sD.desenfoque > 0.0f)
        desenfocar(sD.desenfoque);
    ondular(&c);
    if (sD.foto_a > 0.0f) {
        Punto2D *p = sceGuGetMemory(30 * sizeof *p);
        s32 i;

        imagen_entera(sD.foto, 0xFF);
        for (i = 0; i < 30; i++) {
            const f32 x = (i + 1) / 2 * 32.0f, y = i % 2 ? ALTO : 0;

            p[i] = (Punto2D){ x, y, (u32)(sD.foto_a * 255.0f) << 24 | 0xFFFFFF, x, y, 0 };
        }
        for (i = 0; i < 15; i++) {
            p[i * 2].x = p[i * 2].u = i * 32.0f;
            p[i * 2 + 1].x = p[i * 2 + 1].u = i * 32.0f + 32.0f;
        }
        sceGuDrawArray(GU_SPRITES, GU_TEXTURE_32BITF | GU_COLOR_8888 | GU_VERTEX_32BITF | GU_TRANSFORM_2D, 30, NULL, p);
        sD.foto_a -= sD.foto_paso;
    }
    Dib_3DAcabar();
    return 0;
}

/* ---- El visor (ChrView) ---- */

static struct {
    s32 iniciado, visible, reservado;
    u8 *fondo, *pose;
    Modelo m;
    f32 giro[2], blanco, dist;          /* OrbitCam: cabeceo y rumbo */
    u32 n;
} sV;

void ChrView_Init(void)
{
    memset(&sV, 0, sizeof sV);
    sV.iniciado = 1;
}

static void quitar_personaje(void)
{
    sV.visible = 0;
    Dib_Esperar();
    soltar(&sV.m.b);
    soltar(&sV.m.sombra);
    soltar(&sV.pose);
}

void ChrView_Term(void)
{
    quitar_personaje();
    soltar(&sV.fondo);
    if (sV.reservado)
        Dib_3DReservar(0);
    sV.reservado = sV.iniciado = 0;
}

/* La carga es de una vez y no por trabajos: la pantalla ya espera (CharRef_StateViewWait) */
s32 ChrView_Show(s32 chara, s32 costume, s32 damaged)
{
    const ChrViewInfo *info = ChrView_GetCharaInfo(chara);
    char nombre[64];

    quitar_personaje();
    if (sV.fondo == NULL)
        sV.fondo = leer("menu/escenas3d/fondo3.bin", "BT3F");
    snprintf(nombre, sizeof nombre, "characters/c%d/c%d_n%d.bin", (int)chara, (int)chara, (int)(costume + (damaged ? 4 : 0)));
    sV.m.b = leer(nombre, "BT3M");
    snprintf(nombre, sizeof nombre, "shaders/c%d/c%d_n%d_sombra.bin", (int)chara, (int)chara, (int)(costume + (damaged ? 4 : 0)));
    sV.m.sombra = leer(nombre, "BT3S");
    snprintf(nombre, sizeof nombre, "menu/escenas3d/pose%d.bin", (int)chara);
    sV.pose = leer(nombre, NULL);
    sV.m.visible = 1;
    sV.m.de_cara = 1;
    sV.m.brillo = 0.0f;
    animar(&sV.m, sV.pose, 1);
    if (sV.fondo != NULL && !sV.reservado) {
        Dib_3DReservar(1);
        sV.reservado = 1;
    }
    /* ChrView_SetupCamera */
    sV.giro[0] = 0.0f;
    sV.giro[1] = PI;
    sV.blanco = info != NULL ? info->targetY : -8.29f;
    sV.dist = info != NULL ? info->dist : 21.0f;
    sV.visible = 1;
    Registro("ChrView_Show %d %d %d: %s", (int)chara, (int)costume, (int)damaged, sV.m.b != NULL ? "con modelo" : "sin modelo");
    return 1;
}

s32 ChrView_Hide(void)
{
    quitar_personaje();
    return 1;
}

s32 ChrView_IsVisible(void)
{
    return sV.visible;
}

/* OrbitCam_Update, con el stick de la PSP o la cruceta */
static void girar(void)
{
    SceCtrlData d;
    f32 x, y;

    sceCtrlPeekBufferPositive(&d, 1);
    x = ((s32)d.Lx - 128) / 127.0f;
    y = ((s32)d.Ly - 128) / 127.0f;
    if (d.Buttons & (PSP_CTRL_LEFT | PSP_CTRL_RIGHT))
        x = d.Buttons & PSP_CTRL_LEFT ? -1.0f : 1.0f;
    if (d.Buttons & (PSP_CTRL_UP | PSP_CTRL_DOWN))
        y = d.Buttons & PSP_CTRL_UP ? -1.0f : 1.0f;
    if (fabsf(x) > 0.25f)
        sV.giro[1] += x * 0.1f;
    if (fabsf(y) > 0.25f)
        sV.giro[0] -= y * 0.1f;
    if (sV.giro[1] > PI)
        sV.giro[1] -= 2.0f * PI;
    if (sV.giro[1] < -PI)
        sV.giro[1] += 2.0f * PI;
    if (sV.giro[0] < -PI / 4.0f)        /* SetPitchLimit(45 grados) y SetFloorClamp */
        sV.giro[0] = -PI / 4.0f;
    if (sV.giro[0] > 0.0f)
        sV.giro[0] = 0.0f;
}

void ChrView_Update(void)
{
    const f32 giro[3] = { sV.giro[0], sV.giro[1], 0.0f };
    f32 ojo[3];
    Camara c;

    if (!sV.visible)
        return;
    girar();
    ojo[0] = -cosf(giro[0]) * sinf(giro[1]) * sV.dist;
    ojo[1] = sV.blanco + sinf(giro[0]) * sV.dist;
    ojo[2] = -cosf(giro[0]) * cosf(giro[1]) * sV.dist;
    avanzar(&sV.m, 1.0f);
    sV.n++;
    if (sV.fondo == NULL || !Dib_3DEmpezar())
        return;
    poner_camara(&c, ojo, giro);
    matrices(&c);
    dibujar_fondo(sV.fondo, sV.n / 2);
    dibujar_modelo(&sV.m, &c, ALFA_MODELO);
    contornear(ALFA_MODELO);
    Dib_3DAcabar();
}
