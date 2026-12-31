/* Los 64 MB de las PSP-2000 y posteriores, para el combate. */
#ifndef MEMORIA64_H
#define MEMORIA64_H

#include "types.h"

/* 1 si la consola los tiene (todas menos la PSP-1000). Sin CFW que lo diga, 0. */
s32 Memoria64_Hay(void);
/* Pide (o deja de pedir) toda la memoria para `eboot`: MEMSIZE en su PARAM.SFO, que es lo que mira el firmware al abrirlo. 1 si ya queda
 * como se quiere; 0 si no tiene esa clave (la pone Scripts/poner_memsize.py al compilarlo) o no se puede escribir. */
s32 Memoria64_Poner(const char *eboot, s32 si);

#endif
