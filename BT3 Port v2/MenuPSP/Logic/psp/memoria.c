/* Lo que el heap del juego (juego/src/sys/heap.c) pide al puerto. */
#include <stdlib.h>

#include "archivos.h"

/* Tamaño del heap. En la PS2 son 28 914 KB, pero una PSP-3000 tiene unos 23 000 KB libres al arrancar para el programa, este
 * heap y el sonido. El título y el menú principal usan menos de 3 MB. */
s32 Port_GameHeapSize(void)
{
    return 16 * 1024 * 1024;
}

/* El único bloque que Heap_Create pide. Sin él no se puede seguir. */
void *Port_GameHeapAlloc(u32 tam)
{
    void *p = malloc(tam);

    if (p == NULL)
        Error_Memoria("memoria del juego", tam);
    return p;
}

/* Heap_Free pregunta si el bloque es de fuera del heap; en el menú no hay ninguno. */
int Port_GameBigFree(unsigned addr)
{
    (void)addr;
    return 0;
}
