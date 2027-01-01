/* Archivos cambiados por el jugador: lo que haya en mods/<nombre>/ sustituye al de assets/ con la misma ruta (mods/MiMod/menu/a0004.bin por
 * assets/menu/a0004.bin). Por orden alfabético, gana el primero; los que empiezan por «_» no se usan. Lo mismo que hace el combate
 * (Logic/src/datos/mods.rs). Los prepara Scripts/crear_mod.py. */
#ifndef MODS_H
#define MODS_H

#include "types.h"

void Mods_Iniciar(const char *base);            /* mira las carpetas una vez */
void Mods_Usar(s32 si);
void Mods_Idioma(const char *carpeta);         /* la del idioma, desde la del EBOOT («data/idiomas/es»), o «»: detrás de los mods, y también sin ellos */
s32 Mods_Cuantos(s32 *archivos);                /* mods, y archivos de todos */
/* La lista de «Mods», en el menú principal (menu_mods.h): lo que hay en mods/, por orden alfabético, sin lo que trae el propio juego (los efectos ligeros de
 * mods/Rendimiento, que se eligen en PSP Settings > Video). Los apagados están en mods_apagados.txt, junto al EBOOT, uno por línea; lo lee también el combate. */
#define MODS_LISTA 32
#define MODS_NOMBRE 40
enum { MODS_HECHO, MODS_MUCHOS, MODS_SIN_ESCRIBIR };
s32 Mods_Listar(void);                          /* mira la tarjeta otra vez; devuelve cuántos */
const char *Mods_Nombre(s32 i);
s32 Mods_Puesto(s32 i);
s32 Mods_Archivos(s32 i);                       /* cuántos archivos trae */
s32 Mods_Tope(void);                            /* cuántos pueden estar puestos a la vez */
s32 Mods_Cambiar(s32 i);                        /* lo enciende o lo apaga, y lo guarda */
/* Si algún mod trae assets/menu/<nombre>, deja su ruta en ruta y devuelve 1. */
s32 Mods_Ruta(char *ruta, u32 tam, const char *nombre);

#endif
