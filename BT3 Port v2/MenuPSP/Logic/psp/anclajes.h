/* Dónde va cada clip de primer nivel en la pantalla de la PSP (recoloca.h). Una función por pantalla: la llama su Init, y su Term,
 * Anclajes_Ninguno, que además devuelve los fondos a su sitio. `prueba_logica --clips` lista los clips con lo que ocupan. */
#ifndef ANCLAJES_H
#define ANCLAJES_H

#include "types.h"

void Anclajes_Titulo(void);
void Anclajes_MenuPrincipal(void);
void Anclajes_Arranque(void);
void Anclajes_Logotipos(void);
void Anclajes_Opciones(void);
void Anclajes_Modo(s32 modo);      /* las demás pantallas, por gProgress->mode */
void Anclajes_Ninguno(void);

#endif
