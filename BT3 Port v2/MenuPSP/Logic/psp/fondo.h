/* Una lectura de archivo en segundo plano: en la PSP, con un hilo (fondo_psp.c); en el PC, al pedirla (fondo_pc.c). */
#ifndef FONDO_H
#define FONDO_H

#include "paquete.h"
#include "types.h"

/* Empieza a leer el archivo, o su trozo `t`, entero en buf, de `cabe` bytes y alineado a 64. Solo una a la vez: antes, Fondo_Estado tiene que ser
 * distinto de FONDO_LEYENDO. */
void Fondo_Pedir(const char *ruta, Trozo t, void *buf, u32 cabe);

enum { FONDO_LEYENDO = -1, FONDO_FALLO = -2 };
/* Los bytes leídos, o uno de los dos de arriba. */
s32 Fondo_Estado(void);

#endif
