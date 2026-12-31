/* Lo que cambia en Windows para el código del menú (Logic/psp, Logic/pc). */
#include <direct.h>
#include <sys/stat.h>
#define mkdir(ruta, permisos) _mkdir(ruta)
