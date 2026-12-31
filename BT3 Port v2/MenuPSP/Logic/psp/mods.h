/* Archivos cambiados por el jugador: lo que haya en mods/<nombre>/ sustituye al de assets/ con la misma ruta (mods/MiMod/menu/a0004.bin por
 * assets/menu/a0004.bin). Por orden alfabético, gana el primero; los que empiezan por «_» no se usan. Lo mismo que hace el combate
 * (Logic/src/datos/mods.rs). Los prepara Scripts/crear_mod.py. */
#ifndef MODS_H
#define MODS_H

#include "types.h"

void Mods_Iniciar(const char *base);            /* mira las carpetas una vez */
void Mods_Usar(s32 si);
s32 Mods_Cuantos(s32 *archivos);                /* mods, y archivos de todos */
/* Si algún mod trae assets/menu/<nombre>, deja su ruta en ruta y devuelve 1. */
s32 Mods_Ruta(char *ruta, u32 tam, const char *nombre);

#endif
