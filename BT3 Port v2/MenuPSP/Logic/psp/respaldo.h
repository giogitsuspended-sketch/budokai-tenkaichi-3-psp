/* La copia de respaldo de la partida, `partida.bak`: para cuando un corte deja a medias la de verdad. */
#ifndef RESPALDO_H
#define RESPALDO_H

#include "types.h"

/* 1 si mide lo que una partida y su suma es la suya. Más estricta que McCard_Checksum, que acepta un bloque con una de las dos
 * palabras de la suma mal. */
s32 Partida_Valida(const void *datos, s32 tam);

/* Pone en `ruta` los datos: escribe `ruta`.tmp, borra la anterior y le cambia el nombre. 1 si ha salido bien; si no, la anterior
 * sigue o, si el corte es entre los dos últimos pasos, queda entera la .tmp, que Respaldo_Leer también mira. */
s32 Respaldo_Escribir(const char *ruta, const void *datos, s32 tam);
/* 1 si hay una copia válida, ya en `datos`. Si no, no los toca. */
s32 Respaldo_Leer(const char *ruta, void *datos, s32 tam);

#endif
