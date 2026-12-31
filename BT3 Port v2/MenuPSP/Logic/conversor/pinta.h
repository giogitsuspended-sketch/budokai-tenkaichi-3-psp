/* Dibuja la escena en memoria, para cuando no hay OpenGL y para las pruebas. */
#ifndef PINTA_H
#define PINTA_H

#include "types.h"

/* px: ancho x alto, 0xFFRRGGBB (el orden de un mapa de bits de Windows). La escena es de 480 x 272 y se estira */
void Pinta_Escena(u32 *px, s32 ancho, s32 alto);

#endif
