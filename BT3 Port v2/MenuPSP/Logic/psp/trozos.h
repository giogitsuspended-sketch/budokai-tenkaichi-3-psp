/* Corta un dibujo con textura en rectángulos más baratos para el GE, sin que cambie lo que se ve. No llama a la consola: se
 * prueba en el PC.
 *
 * - En columnas de 64 téxeles como mucho: el GE dibuja por filas y su caché de texturas es de 8 KB, 16 filas de una textura de 512
 *   a 8 bits. Con columnas, los téxeles leídos para una fila siguen ahí en la siguiente.
 * - Sin las partes transparentes, que no cambian la pantalla pero cuestan lo mismo que las demás. Qué celdas de la textura se
 *   ven lo deja calculado el exportador delante de los píxeles. */
#ifndef TROZOS_H
#define TROZOS_H

#include "dib.h"

#define OCUPACION_MARCA 0x3155434Fu     /* "OCU1" */

/* En los primeros bytes del paquete de píxeles (Scripts/exportar_menu.py) */
typedef struct {
    u32 marca;
    u8 cero;
    u8 log_ancho, log_alto;     /* de la celda */
    u8 cero2;
    u16 fila[32];               /* bit n: en la columna n hay algo que se ve */
} Ocupacion;

typedef struct {
    f32 u0, v0, x0, y0, u1, v1, x1, y1;     /* x0 < x1, y0 < y1; u y v pueden ir al revés */
} Trozo;

#define TROZOS_MAX 24
#define TROZO_COLUMNA 64

/* v, en píxeles de la PSP; caja, el recorte: x0, y0, x1, y1. `columna`: ancho máximo en téxeles, potencia de dos; con 0 no se corta.
 * ocu puede ser NULL. Devuelve cuántos trozos, 0 si no hay nada que ver, o -1 si no es un rectángulo derecho o saldrían demasiados:
 * entonces hay que dibujarlo entero. */
s32 Trozos_Cortar(const DibVert v[4], const s32 caja[4], s32 ancho, s32 alto, s32 repetir, s32 columna, const Ocupacion *ocu,
                  Trozo sal[TROZOS_MAX]);

#endif
