/* El teclado en pantalla de la consola, para el nombre de usuario. */
#ifndef TECLADO_H
#define TECLADO_H

#include "types.h"

/* Lo abre encima del menú, con `titulo` y el texto de `texto` (ASCII), que se queda con lo escrito: `tam` bytes con el cero. 0 si no se puede
 * abrir ahora. Mientras Teclado_Paso devuelve 1 el menú no debe mirar el mando; después da 0 (cancelado o igual) o 2 (cambiado). */
s32 Teclado_Abrir(const char *titulo, char *texto, s32 tam);
s32 Teclado_Paso(void);
/* El apodo de la consola, en ASCII; vacío si no tiene ninguna letra que valga. */
void Teclado_Apodo(char *texto, s32 tam);

#endif
