/* La escena con OpenGL 1.x, el que hay en cualquier Windows. */
#ifndef GL_ESCENA_H
#define GL_ESCENA_H
#include <windows.h>
#include "types.h"
s32 Gl_Abrir(HWND v);                   /* 0 si no puede ser: entonces, pinta.c */
void Gl_Escena(s32 ancho, s32 alto);
void Gl_Cerrar(void);
#endif
