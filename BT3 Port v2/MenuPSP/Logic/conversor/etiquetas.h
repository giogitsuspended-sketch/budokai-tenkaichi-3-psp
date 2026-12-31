#ifndef ETIQUETAS_H
#define ETIQUETAS_H
#include <stdio.h>
#include "escena.h"
#define ETI_TITULO 200          /* el dibujo del título */
#define ETI_ELEGIR 101          /* el botón de la primera pantalla */
#define ETI_CANCELAR 100        /* la de «Convert» mientras convierte */
s32 Etiquetas_Abrir(FILE *f);
const Imagen *Etiquetas_Buscar(s32 opcion, s32 encendida);
#endif
