/* «Mods», en el menú principal, debajo de Options: la lista de los mods del jugador, para encenderlos y apagarlos (mods.h), y con L la ayuda para
 * instalarlos. Es una página encima del propio menú: no carga nada del disco. Escrito por Claude. */
#ifndef MENU_MODS_H
#define MENU_MODS_H

#include "types.h"

/* Al cargar el menú principal: pone «Mods» en la fila libre de la textura de las opciones (la TexEntry de la segunda mitad), la de sin marcar o la marcada. */
void MenuMods_Preparar(void *ent, s32 marcada);
/* La línea de la ventana de los mensajes que habla de esta opción. La escribe en la tabla de textos, en una que el juego no usa. */
s32 MenuMods_Linea(u32 *tabla);

void MenuMods_Abrir(void);
s32 MenuMods_Abierto(void);
void MenuMods_Paso(void);       /* una vez por cuadro, abierta */
void MenuMods_Dibujar(void);    /* encima del menú; nada si está cerrada */

#endif
