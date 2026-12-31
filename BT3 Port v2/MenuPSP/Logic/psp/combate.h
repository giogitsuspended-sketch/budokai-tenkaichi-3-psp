/* El combate de verdad: otro programa (Logic/combate/, Scripts/construir_combate.sh), que se abre con la pelea ya elegida. */
#ifndef COMBATE_H
#define COMBATE_H

#include "types.h"

/* base: la carpeta de este programa, con la barra final. Si la pelea preparada es de las que el combate sabe hacer y está instalado al
 * lado con esos personajes y ese escenario, deja en eboot la ruta de su programa y devuelve NULL. Si no, el motivo. */
const char *Combate_Buscar(const char *base, char *eboot, s32 tam);

/* salto_psp.c: abre eboot y le dice dónde está el menú. Solo vuelve si falla. Con el sonido y el GE ya cerrados. */
s32 Salto_Lanzar(const char *eboot, const char *base);

#endif
