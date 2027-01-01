/* Dónde está cada archivo de los datos: en assets/ (instalación antigua) o por carpetas en data/. La misma regla que
 * Logic/src/datos/rutas.rs del combate y que Scripts/organizar_datos.py. */
#ifndef RUTAS_H
#define RUTAS_H

#include "types.h"

/* La carpeta de data/ de un archivo de assets/menu, con su barra. */
void Rutas_Menu(char *carpeta, u32 tam, const char *nombre);
/* La ruta de un archivo del menú. raiz: la de Rutas_Raiz; si acaba en data, los archivos están por carpetas. */
void Rutas_De(char *ruta, u32 tam, const char *raiz, const char *nombre);
/* La raíz de los datos del menú que hay en base: data (y devuelve 1) o assets/menu (0). */
s32 Rutas_Raiz(char *raiz, u32 tam, const char *base);

/* El juego en una ISO (Conversor/hacer_iso.py): el disco no se puede escribir, así que los ajustes, las repeticiones, el traspaso y el
 * registro van a una carpeta de la tarjeta. */
#define RUTAS_DISCO "disc0:/PSP_GAME/USRDIR/"
#define RUTAS_TARJETA "ms0:/BT3PSP/"
s32 Rutas_EnDisco(const char *ruta);
/* Donde se escribe: la propia carpeta del juego, o RUTAS_TARJETA si es una ISO. */
const char *Rutas_Escribible(const char *base);

#endif
