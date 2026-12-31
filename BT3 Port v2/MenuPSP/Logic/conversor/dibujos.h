/* Lo que va entre la escena y quien la dibuja: las texturas del juego en RGBA y lo que se cambia de cada dibujo. */
#ifndef DIBUJOS_H
#define DIBUJOS_H
#include "types.h"
void Dibujos_Logo(const void *textura);             /* la del logotipo, que va en lugar del título del menú */
s32 Escena_Subseccion(const void *textura, s32 *cual);
f32 Escena_Visto(void);                             /* el progreso que se ve, 0..1 */
#endif
