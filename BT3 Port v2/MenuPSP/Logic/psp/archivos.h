/* Carga de los archivos del juego, exportados por Scripts/exportar_menu.py (ver allí el formato).
 *
 * Las funciones no devuelven NULL: si un archivo falta, está incompleto o no es coherente llaman a Error_Archivo, y si no cabe
 * en el heap, a Error_Memoria. Si la tarjeta no responde lo intentan durante 4 s antes de rendirse. Antes hay que llamar a
 * Heap_Init y a Archivos_Iniciar.
 *
 * La memoria que reservan sale del heap del juego, alineada a 64, y se libera con Heap_Free. Con un búfer propio
 * (buf o dst != NULL) se escriben solo los bytes del archivo y el búfer tiene que dar para ellos. */
#ifndef ARCHIVOS_H
#define ARCHIVOS_H

#include "types.h"

/* Las del original */
void *File_LoadSync(s32 id, void *buf, s32 unused);
/* En segundo plano, si buf no es NULL: un archivo de una sola sección. File_UpdateRequests, en cada cuadro, da 1 cuando está todo. */
void *File_Request(s32 id, void *buf);
s32 File_UpdateRequests(void);
void File_CancelRequests(void);
/* Si src es un descriptor "SEC0", lee la sección de su archivo; si no, Bpe_Decode. rawSize puede ser NULL. */
void *Sprite_Unpack(void *src, void *dst, s32 *rawSize);

void Archivos_Iniciar(const char *raiz);    /* carpeta de los datos */
void Archivos_Ruta(char *ruta, u32 tam, const char *nombre);    /* la de un archivo de esa carpeta */

/* ---- Lo que define cada programa ---- */

/* No vuelven. nombre es el archivo, sin la carpeta. que: el archivo o lo que se quería reservar; pedidos: bytes. */
void Error_Archivo(const char *nombre) __attribute__((noreturn));
void Error_Memoria(const char *que, u32 pedidos) __attribute__((noreturn));
/* Espera us microsegundos; con 0 solo contesta. Devuelve 1 si la consola se está despertando: entonces un archivo que no aparece
 * puede estar. */
s32 Archivos_Esperar(s32 us);

#endif
