/* Interfaz de dibujo: lo único que el código del juego sabe de la pantalla. La implementan psp/dib_ge.c (GE de la PSP)
 * y pc/dib_anota.c (anota las llamadas, para las pruebas).
 *
 * - Coordenadas: las del original, 512 x 448, con el origen arriba a la izquierda. Pueden salirse de la pantalla.
 *   Quien dibuja las pasa a las de la PSP con recoloca.h, según el anclaje de cada momento.
 * - u, v en téxeles. Vértices: sup. izq., sup. der., inf. izq., inf. der. (tira de dos triángulos).
 * - rgba en la escala de la PS2: 0x80 = 1,0 en el alfa y, con textura, también en el color. Sin textura, el color
 *   va de 0 a 0xFF.
 * - Se dibuja en el orden de las llamadas; no hay profundidad.
 * - Las texturas son las exportadas: marca "PSP1", píxeles en pix->pix + 0x60 y paleta en clut->clut + 0x60. */
#ifndef DIB_H
#define DIB_H

#include "types.h"

/* Solo se nombran: las cabeceras del juego que los definen chocan entre sí. */
struct TexEntry;    /* sys/gfxm_b_b.h */
struct FontTex;     /* battle/col_c.h */

#define DIB_ANCHO 512
#define DIB_ALTO 448
#define DIB_MARCA 0x50535031u       /* en +0x28 de TexEntry y de FontTex */

typedef struct DibVert {
    f32 x, y, u, v;
} DibVert;

/* pix y clut son la misma entrada, salvo cuando la de la paleta no tiene píxeles propios (son los de la entrada 0).
 * flags (sys/gfxm_c.h): FLASH_QUAD_ADD, FLASH_QUAD_SUB y FLASH_QUAD_REPEAT; los volteos ya están en las coordenadas u, v.
 * Con FLASH_QUAD_MASK_SET no se ve: borra la máscara y deja en ella su silueta. Con FLASH_QUAD_MASK solo se dibuja dentro de la
 * silueta. En la PS2 la máscara tiene los bordes suaves (es el alfa de la pantalla); el GE solo sabe escribirla entera, y aquí es
 * dentro o fuera. */
/* En flags, además: el alfa no es el de rgba, sino que va del de un lado (v[0] y v[2]) al del otro (v[1] y v[3]), de 0 a 0x80. */
#define DIB_DEGRADADO(izq, der) (0x80u | (u32)(izq) << 8 | (u32)(der) << 16)
#define DIB_ES_DEGRADADO 0x80u
void Dib_Textura(const struct TexEntry *pix, const struct TexEntry *clut, const DibVert v[4], const s32 rgba[4],
                 u32 flags);
void Dib_Plano(const f32 pt[4][2], const s32 rgba[4], u32 flags);
/* Una letra: textura de una fuente ya enlazada (pixelsPtr y clutPtr), con una de sus cuatro paletas de 16 colores. */
void Dib_Letra(const struct FontTex *tex, s32 subpaleta, const DibVert v[4], const s32 rgba[4]);

/* Un texto que no cambia de un cuadro a otro se puede repetir tal como quedó. clave: todo lo que decide cómo se dibuja, hasta
 * DIB_CLAVE bytes. Si devuelve 1, ya está dibujado; si 0, hay que dibujarlo con Dib_Letra, sin nada más en medio, y llamar a
 * Dib_TextoAcabar. Se olvidan con Dib_Esperar. */
#define DIB_CLAVE 128
s32 Dib_TextoEmpezar(const void *clave, s32 tam);
void Dib_TextoAcabar(void);

void Dib_Recorte(s32 x0, s32 y0, s32 x1, s32 y1);   /* x1, y1 fuera; vale hasta la siguiente llamada */
void Dib_Velo(u32 rgba);    /* fundidos: cubre la pantalla de salida entera, sin recorte. r en el byte bajo */
void Dib_EmpezarCuadro(void);    /* además, el recorte vuelve a ser la pantalla entera */
void Dib_TerminarCuadro(s32 vsyncs);
/* El último cuadro terminado puede estar dibujándose todavía: vuelve cuando ya no, y hasta entonces no se liberan ni se
 * sobrescriben las texturas, paletas y fuentes que usa. En la PSP pide además que se muestre y devuelve sus píxeles (8888,
 * 512 de paso); en el PC, NULL. */
const u32 *Dib_Esperar(void);

#endif
