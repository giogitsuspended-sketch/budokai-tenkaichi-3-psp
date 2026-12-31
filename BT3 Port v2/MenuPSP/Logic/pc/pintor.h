/* Pinta en el PC lo que ha anotado dib_anota.c, con las fórmulas que usa el GE en dib_ge.c. Sirve para mirar cualquier cuadro de
 * una animación sin emulador y para comparar imágenes en las pruebas; la referencia de lo que hace la consola es dib_ge.c. */
#ifndef PINTOR_H
#define PINTOR_H

#include "dib_anota.h"

typedef struct {
    s32 ancho, alto;
    u8 *rgb;            /* ancho * alto * 3 */
    u8 *mascara;        /* ancho * alto: FLASH_QUAD_MASK_SET */
} Lienzo;

typedef enum {
    PINTA_PSP,          /* 480 x 272, cada dibujo con su anclaje */
    PINTA_ORIGINAL      /* 512 x 448, como la PS2 */
} PintaModo;

Lienzo *Pintor_Crear(PintaModo modo);
void Pintor_Cuadro(Lienzo *l, PintaModo modo);          /* de negro, y encima todo gAnota */
void Pintor_Dibujo(Lienzo *l, PintaModo modo, const Anota *a);
void Pintor_Guardar(const Lienzo *l, const char *ruta); /* PPM */

/* Dónde queda en la salida, por piezas: vértices y recorte ya convertidos. Devuelve cuántas; las que no se ven, también. */
s32 Pintor_Colocar(const Lienzo *l, PintaModo modo, const Anota *a, DibVert v[REC_PIEZAS][4], s32 caja[4]);
/* Si un dibujo se ve cortado donde acababa la pantalla del original: llega hasta ese borde con la textura (o el color) todavía opaca, y
 * en la PSP ese borde queda a la vista. 0, no; 1, por la izquierda; 2, por la derecha; 3, por los dos lados. *px, dónde. */
s32 Pintor_Corte(const Anota *a, f32 *px);
void Pintor_Listar(void);                               /* gAnota por la salida, con lo que ocupa en la PSP */

#endif
