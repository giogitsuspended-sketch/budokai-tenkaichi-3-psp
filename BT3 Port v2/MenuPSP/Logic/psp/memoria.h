/* El heap del juego va en dos trozos. El segundo se presta: mientras se juega contra otra consola su memoria es para el wifi y aemu, que la
 * buscan fuera del heap (en una PSP-1000 quedaban 2 253 KB). Escrito por Claude. */
#ifndef MEMORIA_H
#define MEMORIA_H

#include "types.h"

/* Antes de encender el wifi. Devuelve si está prestado: con algo dentro del segundo trozo no se puede. Se puede llamar dos veces. */
s32 Memoria_Prestar(void);
/* Al arrancar y con el wifi ya apagado. Si no cupiera, el juego sigue solo con el primero. */
void Memoria_Recuperar(void);

#endif
