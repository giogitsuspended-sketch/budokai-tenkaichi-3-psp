/* The packs of data/packs (RemakePSPAlpha/Scripts/pack_data.py makes them and explains the format): the pictures of the menu in m_a02.bin to m_a05.bin, and
 * everything of a character in cN.bin. Written by Claude at the user's request. */
#ifndef PAQUETE_H
#define PAQUETE_H

#include "types.h"

/* A piece of a file. tam = 0: all of it. */
typedef struct {
    u32 desde, tam;
} Trozo;

/* Reads what's in the packs of the menu. raiz: the data folder. Without packs, nothing. */
void Paquete_Iniciar(const char *raiz);
/* Where the file `nombre` of the menu (aXXXX.bin, aXXXX_sNN.bin) is: its pack in ruta and the piece. 0 if it isn't in any. */
s32 Paquete_Menu(char *ruta, u32 tam_ruta, const char *nombre, Trozo *t);
/* The same with a file of a character, by its place in data (characters/c0/c0_n0.bin). */
s32 Paquete_Personaje(char *ruta, u32 tam_ruta, const char *raiz, const char *nombre, Trozo *t);

#endif
