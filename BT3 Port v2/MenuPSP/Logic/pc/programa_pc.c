/* Lo de archivos.h para las pruebas a las que les da igual: en el PC la tarjeta no se duerme y la memoria no se acaba. Débiles:
 * una prueba puede poner las suyas. */
#include <stdio.h>
#include <stdlib.h>

#include "../psp/archivos.h"
#include "../psp/programa.h"

__attribute__((weak)) void Programa_Aviso(const char *texto, s32 cuadros)
{
    (void)texto;
    (void)cuadros;
}

__attribute__((weak)) void Error_Memoria(const char *que, u32 pedidos)
{
    fprintf(stderr, "Error_Memoria: %s, %u bytes\n", que, pedidos);
    exit(1);
}

__attribute__((weak)) s32 Archivos_Esperar(s32 us)
{
    (void)us;
    return 0;
}
