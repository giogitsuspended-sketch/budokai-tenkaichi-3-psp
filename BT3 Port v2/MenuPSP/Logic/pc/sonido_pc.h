/* Los archivos del sonido en el PC, con fallos a voluntad. */
#ifndef SONIDO_PC_H
#define SONIDO_PC_H

#include "types.h"

extern s32 gSonidoPcFalla;          /* no se puede abrir ni leer nada, como sin tarjeta */
extern s32 gSonidoPcAbiertos;       /* archivos abiertos ahora */
extern s32 gSonidoPcAperturas;      /* veces que se ha abierto uno */

extern void (*gSonidoPcAntes)(void);        /* se llama antes de abrir y de leer; NULL: nada */
extern void (*gSonidoPcInterrumpe)(void);   /* antes de cada sección crítica, como si ahí entrara otro hilo */

/* Los archivos ya abiertos dejan de valer, como al dormir la consola. */
void SonidoPc_Invalidar(void);

#endif
