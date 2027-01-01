/* Lo que el heap del juego (juego/src/sys/heap.c) pide al puerto. */
#include <stdlib.h>
#ifdef __psp__
#define PSP_LEGACY_TYPES_DEFINED        /* los tipos u8, s32... son los del juego (port_compat.h) */
#include <pspsysmem.h>
#endif

#include "archivos.h"
#include "memoria.h"
#include "programa.h"
#include "sys/heap.h"

/* Tamaño del heap. En la PS2 son 28 914 KB, pero una PSP-3000 tiene unos 23 000 KB libres al arrancar para el programa, este
 * heap y el sonido. El título y el menú principal usan menos de 3 MB; el que más, 9,1 (medido en el PC, sin las escenas de Shenron, que
 * piden otros 4). Los 16 van en dos trozos (memoria.h). */
#define SEGUNDO (3 * 1024 * 1024)

s32 Port_GameHeapSize(void)
{
    return 16 * 1024 * 1024 - SEGUNDO;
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

/* ---- El segundo trozo ---- */

extern HeapBlock *gHeapStart[HEAP_COUNT], *gHeapEnd[HEAP_COUNT];
extern s32 gHeapSize[HEAP_COUNT];
void Heap_InitFreeBlock(HeapBlock *block, s32 size);

#ifdef __psp__
static SceUID sBloque = -1;

static void *pedir(void)
{
    sBloque = sceKernelAllocPartitionMemory(2,     /* la de los programas */ "heap 2", PSP_SMEM_High, SEGUNDO, NULL);
    return sBloque >= 0 ? sceKernelGetBlockHeadAddr(sBloque) : NULL;
}

static void devolver(void)
{
    sceKernelFreePartitionMemory(sBloque);
    sBloque = -1;
}
#else
static void *sBloque;

static void *pedir(void) { return sBloque = malloc(SEGUNDO); }
static void devolver(void) { free(sBloque); }
#endif

void Memoria_Recuperar(void)
{
    if (gHeapStart[1] != NULL)
        return;
    gHeapStart[1] = pedir();
    if (gHeapStart[1] == NULL) {
        Registro("memoria: sin sitio para el segundo trozo del heap");
        return;
    }
    gHeapEnd[1] = (HeapBlock *)((u8 *)gHeapStart[1] + SEGUNDO);
    gHeapSize[1] = SEGUNDO;
    Heap_InitFreeBlock(gHeapStart[1], SEGUNDO);
}

s32 Memoria_Prestar(void)
{
    if (gHeapStart[1] == NULL)
        return 1;
    if (gHeapStart[1]->used || gHeapStart[1]->size != SEGUNDO) {
        Registro("memoria: el segundo trozo del heap esta en uso, no se presta");
        return 0;
    }
    devolver();
    gHeapStart[1] = gHeapEnd[1] = NULL;
    gHeapSize[1] = 0;
    return 1;
}
