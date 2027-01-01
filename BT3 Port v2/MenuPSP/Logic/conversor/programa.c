/* Lo de programa.h y archivos.h que en el conversor no hace falta. */
#include <stdio.h>
#include <windows.h>

#include "../psp/archivos.h"
#include "../psp/programa.h"

void Programa_Aviso(const char *texto, s32 cuadros)
{
    (void)texto;
    (void)cuadros;
}

void Error_Memoria(const char *que, u32 pedidos)
{
    char t[200];

    snprintf(t, sizeof t, "Out of memory: %s, %u bytes", que, (unsigned)pedidos);
    MessageBoxA(NULL, t, "Dragon Ball Z: Budokai Tenkaichi 3 Definitive", MB_ICONERROR);
    ExitProcess(1);
}

s32 Archivos_Esperar(s32 us)
{
    (void)us;
    return 0;
}
