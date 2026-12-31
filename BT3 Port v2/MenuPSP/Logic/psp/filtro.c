/* CRT: una trama de 2 x 2 píxeles (una línea clara y otra oscura; una columna tira a magenta y la otra a verde) multiplica el cuadro por dos,
 * y el color de los vértices oscurece las esquinas. PS2: el cuadro se mezcla consigo mismo corrido medio píxel y lleva la trama muy suave.
 * Los números, los de Logic/src/graficos/filtro.rs. Claude para mofazz. */
#define PSP_LEGACY_TYPES_DEFINED        /* los tipos u8, s32... son los del juego (port_compat.h) */
#include "filtro.h"

#include <pspgu.h>
#include <pspkernel.h>

#define ANCHO 480
#define ALTO 272
#define TIRAS 15
#define NX 12
#define NY 8
#define FORMATO (GU_TEXTURE_32BITF | GU_COLOR_8888 | GU_VERTEX_32BITF | GU_TRANSFORM_2D)

typedef struct {
    float u, v;
    unsigned int color;
    float x, y, z;
} Vertice;

/* 0x80 deja el color como está. Pares, claras; impares, oscuras */
#define COLOR(rb, g) (0xFF000000u | (unsigned)(rb) << 16 | (unsigned)(g) << 8 | (unsigned)(rb))
#define FILA(v, t) COLOR((v) + (t), (v) - (t)), COLOR((v) - (t), (v) + (t)), COLOR((v) + (t), (v) - (t)), COLOR((v) - (t), (v) + (t))
#define TRAMA(clara, oscura, t) { FILA(clara, t), FILA(oscura, t), FILA(clara, t), FILA(oscura, t) }
static const unsigned int TRAMAS[2][16] __attribute__((aligned(16))) = { TRAMA(0x98, 0x5C, 9), TRAMA(0x84, 0x76, 2) };

void Filtro_Dibujar(int cual, const void *cuadro)
{
    Vertice *v;
    int i, j, k;

    if (cual != 1 && cual != 2)
        return;
    sceGuScissor(0, 0, ANCHO, ALTO);
    sceGuPixelMask(0xFF000000);
    sceGuEnable(GU_TEXTURE_2D);
    sceGuEnable(GU_BLEND);
    sceGuDisable(GU_FRAGMENT_2X);       /* el menú multiplica al doble, como la PS2 */
    sceGuTexFunc(GU_TFX_MODULATE, GU_TCC_RGB);
    sceGuTexMode(GU_PSM_8888, 0, 0, 0);
    if (cual == 2) {
        sceGuTexFilter(GU_LINEAR, GU_LINEAR);
        sceGuTexWrap(GU_CLAMP, GU_CLAMP);
        sceGuTexImage(0, 512, 512, 512, cuadro);
        sceGuTexFlush();
        sceGuBlendFunc(GU_ADD, GU_FIX, GU_FIX, 0x9E9E9E, 0x616161);
        v = sceGuGetMemory(TIRAS * 4 * sizeof *v);
        for (i = 0; i < TIRAS; i++) {   /* en tiras, por la caché de texturas del GE */
            const float a = i * 32, b = a + 32, u = b < ANCHO ? b + 0.5f : ANCHO;  /* sin leer fuera del cuadro */

            v[i * 4] = (Vertice){ a + 0.5f, 0.5f, 0xFFFFFFFF, a, 0, 0 };
            v[i * 4 + 1] = (Vertice){ u, ALTO - 15.5f, 0xFFFFFFFF, b, ALTO - 16, 0 };
            v[i * 4 + 2] = (Vertice){ a + 0.5f, ALTO - 15.5f, 0xFFFFFFFF, a, ALTO - 16, 0 };
            v[i * 4 + 3] = (Vertice){ u, ALTO, 0xFFFFFFFF, b, ALTO, 0 };
        }
        sceGuDrawArray(GU_SPRITES, FORMATO, TIRAS * 4, NULL, v);
    }
    /* cuadro x trama x 2 */
    sceGuTexFilter(GU_NEAREST, GU_NEAREST);
    sceGuTexWrap(GU_REPEAT, GU_REPEAT);
    sceGuTexImage(0, 4, 4, 4, TRAMAS[cual - 1]);
    sceGuTexFlush();
    sceGuBlendFunc(GU_ADD, GU_DST_COLOR, GU_SRC_COLOR, 0, 0);
    for (j = 0; j < NY; j++) {
        v = sceGuGetMemory((NX + 1) * 2 * sizeof *v);
        for (i = 0; i <= NX; i++)
            for (k = 0; k < 2; k++) {
                const float x = i / (float)NX, y = (j + k) / (float)NY, dx = x * 2 - 1, dy = y * 2 - 1, r = (dx * dx + dy * dy) * 0.5f;
                const unsigned int l = (unsigned int)(255.0f * (1.0f - r * r * r * (cual == 1 ? 0.55f : 0.12f)));

                v[i * 2 + k] = (Vertice){ x * ANCHO, y * ALTO, 0xFF000000u | l * 0x010101u, x * ANCHO, y * ALTO, 0 };
            }
        sceGuDrawArray(GU_TRIANGLE_STRIP, FORMATO, (NX + 1) * 2, NULL, v);
    }
}
