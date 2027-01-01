/* Lo que cambia en Windows para el código del menú (Logic/psp, Logic/pc). */
#include <direct.h>
#include <sys/stat.h>
#define mkdir(ruta, permisos) _mkdir(ruta)
/* La alineación solo le hace falta al GE de la consola, y así vale el free de siempre. */
#define memalign(alineado, n) malloc(n)
