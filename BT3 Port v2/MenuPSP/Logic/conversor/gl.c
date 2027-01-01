#include "gl.h"

#include <GL/gl.h>
#include <string.h>

#include "escena.h"
#include "sys/gfxm_c.h"

#ifndef GL_COMBINE
#define GL_COMBINE 0x8570
#define GL_COMBINE_RGB 0x8571
#define GL_COMBINE_ALPHA 0x8572
#define GL_RGB_SCALE 0x8573
#define GL_SOURCE0_RGB 0x8580
#define GL_SOURCE1_RGB 0x8581
#define GL_PRIMARY_COLOR 0x8577
#endif
#ifndef GL_CLAMP_TO_EDGE
#define GL_CLAMP_TO_EDGE 0x812F
#endif
#ifndef GL_FUNC_ADD
#define GL_FUNC_ADD 0x8006
#define GL_FUNC_REVERSE_SUBTRACT 0x800B
#endif

typedef void(APIENTRY *Ecuacion)(GLenum);
typedef BOOL(WINAPI *Intervalo)(int);

static HWND sVentana;
static HDC sDc;
static HGLRC sGl;
static Ecuacion sEcuacion;
static GLuint sTex[2048];
static u32 sSerie[2048];               /* la imagen que hay en cada una */

static s32 formato(void)
{
    PIXELFORMATDESCRIPTOR p = { sizeof p, 1, PFD_DRAW_TO_WINDOW | PFD_SUPPORT_OPENGL | PFD_DOUBLEBUFFER, PFD_TYPE_RGBA, 32 };
    int n;

    p.cStencilBits = 8;
    n = ChoosePixelFormat(sDc, &p);
    return n != 0 && SetPixelFormat(sDc, n, &p);
}

s32 Gl_Abrir(HWND v)
{
    const char *version;
    Intervalo intervalo;

    sVentana = v;
    sDc = GetDC(v);
    if (sDc == NULL || !formato() || (sGl = wglCreateContext(sDc)) == NULL || !wglMakeCurrent(sDc, sGl))
        return 0;
    version = (const char *)glGetString(GL_VERSION);
    /* la que trae Windows sin controlador es la 1.1, que no sabe aclarar una textura */
    if (version == NULL || (version[0] == '1' && version[2] < '3'))
        return 0;
    sEcuacion = (Ecuacion)(void *)wglGetProcAddress("glBlendEquation");
    intervalo = (Intervalo)(void *)wglGetProcAddress("wglSwapIntervalEXT");
    if (intervalo != NULL)
        intervalo(1);
    return 1;
}

void Gl_Cerrar(void)
{
    if (sGl != NULL) {
        wglMakeCurrent(NULL, NULL);
        wglDeleteContext(sGl);
        sGl = NULL;
    }
}

static void textura(const Imagen *im, s32 repetir)
{
    GLuint *t = &sTex[im->serie % 2048];
    s32 borde = repetir ? GL_REPEAT : GL_CLAMP_TO_EDGE;

    if (*t == 0 || sSerie[im->serie % 2048] != im->serie) {
        if (*t == 0)
            glGenTextures(1, t);
        sSerie[im->serie % 2048] = im->serie;
        glBindTexture(GL_TEXTURE_2D, *t);
        glPixelStorei(GL_UNPACK_ALIGNMENT, 4);
        glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA, im->ancho, im->alto, 0, GL_RGBA, GL_UNSIGNED_BYTE, im->px);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
    }
    glBindTexture(GL_TEXTURE_2D, *t);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, borde);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, borde);
}

void Gl_Escena(s32 ancho, s32 alto)
{
    static const s32 ORDEN[] = { 0, 1, 3, 2 };
    s32 i, j, k, n = Escena_Dibujos();
    Dibujo d;

    glViewport(0, 0, ancho, alto);
    glDisable(GL_SCISSOR_TEST);
    glClearColor(0, 0, 0, 1);
    glClear(GL_COLOR_BUFFER_BIT | GL_STENCIL_BUFFER_BIT);
    glMatrixMode(GL_PROJECTION);
    glLoadIdentity();
    glOrtho(0, REC_ANCHO, REC_ALTO, 0, -1, 1);
    glMatrixMode(GL_MODELVIEW);
    glLoadIdentity();
    glDisable(GL_DEPTH_TEST);
    glDisable(GL_CULL_FACE);
    glEnable(GL_BLEND);
    glEnable(GL_SCISSOR_TEST);
    glTexEnvi(GL_TEXTURE_ENV, GL_TEXTURE_ENV_MODE, GL_COMBINE);
    glTexEnvi(GL_TEXTURE_ENV, GL_COMBINE_RGB, GL_MODULATE);
    glTexEnvi(GL_TEXTURE_ENV, GL_COMBINE_ALPHA, GL_MODULATE);
    glTexEnvf(GL_TEXTURE_ENV, GL_RGB_SCALE, 2);
    for (i = 0; i < n; i++) {
        f32 izq, der, escala;

        Escena_Dibujo(i, &d);
        if (d.piezas == 0)
            continue;
        glScissor(d.caja[0] * ancho / REC_ANCHO, alto - (d.caja[3] * alto + REC_ALTO - 1) / REC_ALTO,
                  ((d.caja[2] - d.caja[0]) * ancho + REC_ANCHO - 1) / REC_ANCHO, ((d.caja[3] - d.caja[1]) * alto + REC_ALTO - 1) / REC_ALTO);
        if (d.im != NULL) {
            glEnable(GL_TEXTURE_2D);
            textura(d.im, d.repetir);
        } else {
            glDisable(GL_TEXTURE_2D);
        }
        escala = d.im != NULL ? 0.5f : 1;       /* la textura se aclara al doble: los colores del juego llegan a 2 */
        glBlendFunc(GL_SRC_ALPHA, d.flags & (FLASH_QUAD_ADD | FLASH_QUAD_SUB) ? GL_ONE : GL_ONE_MINUS_SRC_ALPHA);
        if (sEcuacion != NULL)
            sEcuacion(d.flags & FLASH_QUAD_SUB ? GL_FUNC_REVERSE_SUBTRACT : GL_FUNC_ADD);
        if (d.flags & (FLASH_QUAD_MASK | FLASH_QUAD_MASK_SET)) {
            glEnable(GL_STENCIL_TEST);
            glEnable(GL_ALPHA_TEST);
            glAlphaFunc(GL_GREATER, 0x78 / 255.0f);
            if (d.flags & FLASH_QUAD_MASK_SET) {
                glDisable(GL_SCISSOR_TEST);
                glClear(GL_STENCIL_BUFFER_BIT);
                glEnable(GL_SCISSOR_TEST);
                glColorMask(0, 0, 0, 0);
                glStencilFunc(GL_ALWAYS, 1, 1);
                glStencilOp(GL_KEEP, GL_KEEP, GL_REPLACE);
            } else {
                glStencilFunc(GL_EQUAL, 1, 1);
                glStencilOp(GL_KEEP, GL_KEEP, GL_KEEP);
            }
        }
        for (k = 0; k < d.piezas; k++) {
            izq = d.v[k][0].x < d.v[k][3].x ? d.v[k][0].x : d.v[k][3].x;
            der = d.v[k][0].x + d.v[k][3].x - izq;
            glBegin(GL_QUADS);
            for (j = 0; j < 4; j++) {
                const DibVert *v = &d.v[k][ORDEN[j]];
                f32 a = d.alfa2 == d.rgba[3] || der <= izq ? d.rgba[3] : d.rgba[3] + (d.alfa2 - d.rgba[3]) * (v->x - izq) / (der - izq);

                glColor4f(d.rgba[0] * escala, d.rgba[1] * escala, d.rgba[2] * escala, a);
                glTexCoord2f(v->u, v->v);
                glVertex2f(v->x, v->y);
            }
            glEnd();
        }
        if (d.flags & (FLASH_QUAD_MASK | FLASH_QUAD_MASK_SET)) {
            glColorMask(1, 1, 1, 1);
            glDisable(GL_STENCIL_TEST);
            glDisable(GL_ALPHA_TEST);
        }
    }
    SwapBuffers(sDc);
}
